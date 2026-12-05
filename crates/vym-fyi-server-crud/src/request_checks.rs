//! The two rules the generated `POST /api/links` and `PATCH /api/links/{slug}` cannot state: an expiry
//! must be in the future, and a tag is trimmed and holds no control character.
//!
//! CrateStack's validators (`@length`, `@regex`, ...) look at one value and cannot say "in the future" or
//! rewrite it, and a generated route has no hook, so a layer in front of the routes reads the JSON or CBOR
//! body, applies [`check_link_body`], and hands on the (possibly trimmed) body. The `shorten` procedure
//! applies the same expiry rule in its own code. The length (64) is the schema's `@length`.

use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use cratestack::{CborCodec, CratestackCodec, DateTime, JsonCodec};
use serde_json::{Value, json};

/// The most bytes of a body the layer reads (the API's own limit is the same).
const BODY_LIMIT_BYTES: usize = 1024 * 1024;

/// Apply the rules to a create or update body, in place.
///
/// A tag is trimmed, and an empty one becomes `null` (no tag); one with a control character is refused.
/// An `expiresAt` that is a timestamp at or before `now` is refused; anything that is not a timestamp is
/// left for the generated route to refuse with its own error.
pub fn check_link_body(body: &mut Value, now: DateTime) -> Result<(), String> {
    let Some(fields) = body.as_object_mut() else {
        return Ok(());
    };
    if let Some(Value::String(tag)) = fields.get("tag") {
        let trimmed = tag.trim();
        if trimmed.chars().any(char::is_control) {
            return Err("tag must not contain control characters".to_owned());
        }
        let trimmed = trimmed.to_owned();
        fields.insert(
            "tag".to_owned(),
            if trimmed.is_empty() {
                Value::Null
            } else {
                Value::String(trimmed)
            },
        );
    }
    if let Some(Value::String(raw)) = fields.get("expiresAt")
        && let Ok(at) = DateTime::parse_rfc3339(raw)
        && at <= now
    {
        return Err("expiresAt must be in the future".to_owned());
    }
    Ok(())
}

/// Make JSON the answer unless the client asks for CBOR.
///
/// The generated routes answer CBOR when a request has no `Accept` header (and break ties for `*/*`
/// the same way), but people and tools that reach the API with curl, a browser or `fetch` expect JSON.
/// A request is left alone when its `Accept` names `application/cbor` (or `application/cbor-seq`) or
/// `application/json`; any other, or none, becomes `application/json`.
pub fn default_to_json(headers: &mut axum::http::HeaderMap) {
    let names = |accept: &str, media: &str| accept.to_ascii_lowercase().contains(media);
    let leave_alone = headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|accept| {
            names(accept, "application/cbor") || names(accept, "application/json")
        });
    if !leave_alone {
        headers.insert(header::ACCEPT, HeaderValue::from_static("application/json"));
    }
}

/// The layer: JSON unless CBOR is asked for ([`default_to_json`]).
pub async fn json_by_default(mut request: Request, next: Next) -> Response {
    default_to_json(request.headers_mut());
    next.run(request).await
}

fn is_link_write(method: &Method, path: &str) -> bool {
    (method == Method::POST && path == "/links")
        || (method == Method::PATCH && path.starts_with("/links/"))
}

fn refused(message: &str) -> Response {
    let body = json!({ "code": "BAD_REQUEST", "message": message, "details": null });
    (StatusCode::BAD_REQUEST, axum::Json(body)).into_response()
}

fn decode(is_cbor: bool, bytes: &[u8]) -> Option<Value> {
    if is_cbor {
        CborCodec.decode(bytes).ok()
    } else {
        JsonCodec.decode(bytes).ok()
    }
}

fn encode(is_cbor: bool, value: &Value) -> Option<Vec<u8>> {
    if is_cbor {
        CborCodec.encode(value).ok()
    } else {
        JsonCodec.encode(value).ok()
    }
}

/// The layer: checks (and trims) the body of a link create or update, and passes everything else through.
pub async fn check_links_request(request: Request, next: Next) -> Response {
    if !is_link_write(request.method(), request.uri().path()) {
        return next.run(request).await;
    }
    let is_cbor = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("application/cbor"));
    let (mut parts, body) = request.into_parts();
    let Ok(bytes) = to_bytes(body, BODY_LIMIT_BYTES).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    // A body that does not decode is the generated route's to refuse, with its own error.
    let Some(mut value) = decode(is_cbor, &bytes) else {
        return next
            .run(Request::from_parts(parts, Body::from(bytes)))
            .await;
    };
    if let Err(message) = check_link_body(&mut value, DateTime::now()) {
        return refused(&message);
    }
    let Some(rewritten) = encode(is_cbor, &value) else {
        return refused("the request body cannot be read");
    };
    parts.headers.remove(header::CONTENT_LENGTH);
    next.run(Request::from_parts(parts, Body::from(rewritten)))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> DateTime {
        DateTime::parse_rfc3339("2026-12-05T10:00:00Z").unwrap()
    }

    fn checked(mut body: Value) -> Result<Value, String> {
        check_link_body(&mut body, now()).map(|()| body)
    }

    #[test]
    fn a_tag_is_trimmed_and_an_empty_one_is_no_tag() {
        let body = checked(json!({ "tag": "  shared " })).unwrap();
        assert_eq!(body["tag"], "shared");
        let body = checked(json!({ "tag": "   " })).unwrap();
        assert!(body["tag"].is_null());
    }

    #[test]
    fn a_tag_with_a_control_character_is_refused() {
        let error = checked(json!({ "tag": "a\nb" })).unwrap_err();
        assert!(error.contains("control"), "{error}");
        assert!(checked(json!({ "tag": "a\u{7f}" })).is_err());
    }

    #[test]
    fn an_expiry_at_or_before_now_is_refused_and_a_later_one_is_not() {
        let error = checked(json!({ "expiresAt": "2026-12-05T10:00:00Z" })).unwrap_err();
        assert!(error.contains("future"), "{error}");
        assert!(checked(json!({ "expiresAt": "2001-01-01T00:00:00Z" })).is_err());
        assert!(checked(json!({ "expiresAt": "2026-12-05T10:00:01Z" })).is_ok());
    }

    #[test]
    fn what_is_not_ours_to_judge_passes_through() {
        // Absent, null and non-timestamp values, and a body that is not an object, are left alone.
        assert!(checked(json!({ "targetUrl": "https://example.com" })).is_ok());
        assert!(checked(json!({ "expiresAt": null, "tag": null })).is_ok());
        assert!(checked(json!({ "expiresAt": "tomorrow" })).is_ok());
        assert!(checked(json!([1, 2])).is_ok());
    }

    fn accept_after(value: Option<&str>) -> Option<String> {
        let mut headers = axum::http::HeaderMap::new();
        if let Some(value) = value {
            headers.insert(header::ACCEPT, HeaderValue::from_str(value).unwrap());
        }
        default_to_json(&mut headers);
        headers
            .get(header::ACCEPT)
            .map(|v| v.to_str().unwrap().to_owned())
    }

    #[test]
    fn json_is_the_answer_unless_cbor_is_asked_for() {
        let json = Some("application/json".to_owned());
        assert_eq!(accept_after(None), json, "no Accept");
        assert_eq!(accept_after(Some("*/*")), json);
        assert_eq!(accept_after(Some("text/html,*/*;q=0.8")), json, "a browser");
        assert_eq!(accept_after(Some("application/*")), json);
        // Asked for explicitly: left as sent.
        assert_eq!(
            accept_after(Some("application/cbor")),
            Some("application/cbor".to_owned())
        );
        assert_eq!(
            accept_after(Some("application/cbor-seq, application/cbor")),
            Some("application/cbor-seq, application/cbor".to_owned())
        );
        assert_eq!(
            accept_after(Some("application/json, */*;q=0.1")),
            Some("application/json, */*;q=0.1".to_owned())
        );
    }

    #[test]
    fn only_a_link_create_or_update_is_checked() {
        assert!(is_link_write(&Method::POST, "/links"));
        assert!(is_link_write(&Method::PATCH, "/links/promo"));
        assert!(!is_link_write(&Method::GET, "/links"));
        assert!(!is_link_write(&Method::DELETE, "/links/promo"));
        assert!(!is_link_write(&Method::POST, "/$procs/shorten"));
    }
}
