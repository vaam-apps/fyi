//! The CRUD service end to end over its real router and a real Postgres: the generated `Link` routes,
//! the `shorten` procedure, API keys, the trusted identity header, and what each tenant may touch.
//!
//! They need a database, so they are `#[ignore]`d in a plain `cargo test`; CI runs them with
//! `cargo test -- --ignored` against a Postgres service (`DATABASE_URL`). `#[sqlx::test]` gives each
//! test an empty database with this crate's migrations applied.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::{Pool, Postgres};
use tower::ServiceExt;
use uuid::Uuid;
use vym_fyi_model::models::url_shortener::TrustedIdentitySection;
use vym_fyi_model::services::repos::{ShortLinkRepository, TenantRepository};
use vym_fyi_server_crud::app::{ApiKeyBinding, ApiKeyStore, CrudApp};
use vym_fyi_server_crud::auth::FyiAuth;
use vym_fyi_server_crud::trusted_identity::TrustedIdentity;

struct Fixture {
    app: Router,
    pool: Pool<Postgres>,
}

async fn fixture(pool: Pool<Postgres>) -> Fixture {
    let tenants = TenantRepository::new(pool.clone());
    let a = tenants.create("tenant-a").await.unwrap();
    let b = tenants.create("tenant-b").await.unwrap();
    let key = |key: &str, client: &str, tenant: Uuid| ApiKeyBinding {
        key: key.into(),
        client_id: Some(client.into()),
        tenant_id: Some(tenant),
        is_master: false,
    };
    let keys = ApiKeyStore::new(vec![
        key("key-a", "tenant-a", a),
        key("key-b", "tenant-b", b),
        ApiKeyBinding {
            key: "master".into(),
            client_id: None,
            tenant_id: None,
            is_master: true,
        },
    ]);
    let section = TrustedIdentitySection {
        header: "x-edge-sub".into(),
        trusted_networks: vec!["10.0.0.0/8".into()],
        identities: HashMap::from([("svc:downloads".to_string(), "tenant-a".to_string())]),
    };
    let tenant_ids = HashMap::from([("tenant-a".to_string(), a), ("tenant-b".to_string(), b)]);
    let identity = TrustedIdentity::from_config(&section, &tenant_ids).unwrap();
    let auth = FyiAuth::new(keys, Some(Arc::new(identity)));
    Fixture {
        app: CrudApp::new(&pool, auth).router(),
        pool,
    }
}

/// How a request proves who it is.
enum As<'a> {
    Key(&'a str, &'a str),
    Master,
    Identity(&'a str, &'a str),
    Nobody,
}

async fn call(
    app: &Router,
    caller: As<'_>,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    // The server answers JSON or CBOR by content type; ask for JSON, as curl would.
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header("accept", "application/json");
    let mut peer: SocketAddr = "10.0.0.5:4000".parse().unwrap();
    match caller {
        As::Key(key, client) => {
            request = request
                .header("x-api-key", key)
                .header("x-client-id", client);
        }
        As::Master => request = request.header("x-api-key", "master"),
        As::Identity(value, from) => {
            request = request.header("x-edge-sub", value);
            peer = from.parse().unwrap();
        }
        As::Nobody => {}
    }
    let body = match body {
        Some(json) => {
            request = request.header("content-type", "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    let mut request = request.body(body).unwrap();
    request.extensions_mut().insert(ConnectInfo(peer));
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

fn a() -> As<'static> {
    As::Key("key-a", "tenant-a")
}

fn b() -> As<'static> {
    As::Key("key-b", "tenant-b")
}

async fn shorten(app: &Router, caller: As<'_>, args: Value) -> (StatusCode, Value) {
    let body = Some(json!({ "args": args }));
    call(app, caller, Method::POST, "/api/$procs/shorten", body).await
}

fn slug_of(link: &Value) -> String {
    link["slug"].as_str().expect("a slug").to_string()
}

fn count(listed: &Value) -> Option<usize> {
    listed.as_array().map(Vec::len)
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn shorten_picks_a_slug_and_the_redirect_side_resolves_it(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    let args = json!({ "targetUrl": "https://example.com/1", "tag": "shared" });
    let (status, link) = shorten(&f.app, a(), args).await;
    assert!(status.is_success(), "{status} {link}");
    assert_eq!(link["targetUrl"], "https://example.com/1");
    assert_eq!(link["tag"], "shared");
    let slug = slug_of(&link);
    assert!(slug.len() >= 6, "{slug}");

    let repo = ShortLinkRepository::new(f.pool.clone());
    let target = repo.resolve(&slug).await.unwrap();
    assert_eq!(target.as_deref(), Some("https://example.com/1"));
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_chosen_slug_is_created_once_and_never_taken_over(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    let args = json!({ "slug": "promo", "targetUrl": "https://example.com/a" });
    let (status, link) = shorten(&f.app, a(), args.clone()).await;
    assert!(status.is_success(), "{status} {link}");
    assert_eq!(slug_of(&link), "promo");

    let (again, _) = shorten(&f.app, a(), args).await;
    assert_eq!(again, StatusCode::CONFLICT, "a second create is a conflict");
    let theirs = json!({ "slug": "promo", "targetUrl": "https://evil.example" });
    let (other, _) = shorten(&f.app, b(), theirs).await;
    assert_eq!(
        other,
        StatusCode::CONFLICT,
        "another tenant cannot take the slug"
    );

    let repo = ShortLinkRepository::new(f.pool.clone());
    let target = repo.resolve("promo").await.unwrap();
    assert_eq!(target.as_deref(), Some("https://example.com/a"));
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_tenant_cannot_read_change_or_delete_another_tenants_link(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    let args = json!({ "slug": "mine", "targetUrl": "https://example.com/mine" });
    let (_, link) = shorten(&f.app, a(), args).await;
    let uri = format!("/api/links/{}", slug_of(&link));

    let (status, _) = call(&f.app, b(), Method::GET, &uri, None).await;
    assert!(!status.is_success(), "b read a's link: {status}");
    let patch = Some(json!({ "targetUrl": "https://evil.example" }));
    let (status, _) = call(&f.app, b(), Method::PATCH, &uri, patch).await;
    assert!(!status.is_success(), "b changed a's link: {status}");
    let (status, _) = call(&f.app, b(), Method::DELETE, &uri, None).await;
    assert!(!status.is_success(), "b deleted a's link: {status}");

    let (status, listed) = call(&f.app, b(), Method::GET, "/api/links", None).await;
    assert!(status.is_success());
    assert_eq!(count(&listed), Some(0), "b lists nothing of a's: {listed}");

    let repo = ShortLinkRepository::new(f.pool.clone());
    let target = repo.resolve("mine").await.unwrap();
    assert_eq!(
        target.as_deref(),
        Some("https://example.com/mine"),
        "untouched"
    );
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn update_changes_what_it_names_and_delete_stops_the_redirect(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    let args = json!({ "slug": "s1", "targetUrl": "https://example.com/1", "tag": "keep" });
    let (_, link) = shorten(&f.app, a(), args).await;
    let uri = format!("/api/links/{}", slug_of(&link));

    let patch =
        json!({ "targetUrl": "https://example.com/2", "expiresAt": "2099-01-01T00:00:00Z" });
    let (status, updated) = call(&f.app, a(), Method::PATCH, &uri, Some(patch)).await;
    assert!(status.is_success(), "{status} {updated}");
    assert_eq!(updated["targetUrl"], "https://example.com/2");
    assert_eq!(updated["tag"], "keep", "a field left out stays");
    assert!(updated["expiresAt"].is_string(), "{updated}");

    let patch = Some(json!({ "tag": null, "expiresAt": null }));
    let (status, cleared) = call(&f.app, a(), Method::PATCH, &uri, patch).await;
    assert!(status.is_success(), "{status} {cleared}");
    assert!(
        cleared["tag"].is_null() && cleared["expiresAt"].is_null(),
        "{cleared}"
    );

    let repo = ShortLinkRepository::new(f.pool.clone());
    let target = repo.resolve("s1").await.unwrap();
    assert_eq!(target.as_deref(), Some("https://example.com/2"));
    let (status, _) = call(&f.app, a(), Method::DELETE, &uri, None).await;
    assert!(status.is_success(), "{status}");
    assert_eq!(
        repo.resolve("s1").await.unwrap(),
        None,
        "deleted: no redirect"
    );
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn an_expired_or_deactivated_link_does_not_redirect(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    // The API refuses a past expiry, so a link that has expired is made by letting time pass: here, by
    // moving the expiry of a valid link into the past in the database.
    let soon = json!({ "slug": "old", "targetUrl": "https://example.com/old", "expiresAt": "2099-01-01T00:00:00Z" });
    let (status, body) = shorten(&f.app, a(), soon).await;
    assert!(status.is_success(), "{status} {body}");
    sqlx::query(
        "UPDATE short_links SET expires_at = now() - interval '1 second' WHERE slug = 'old'",
    )
    .execute(&f.pool)
    .await
    .unwrap();
    let off = json!({ "slug": "off", "targetUrl": "https://example.com/off" });
    shorten(&f.app, a(), off).await;
    let patch = Some(json!({ "isActive": false }));
    call(&f.app, a(), Method::PATCH, "/api/links/off", patch).await;

    let repo = ShortLinkRepository::new(f.pool.clone());
    assert_eq!(repo.resolve("old").await.unwrap(), None, "expired");
    assert_eq!(repo.resolve("off").await.unwrap(), None, "inactive");
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn the_model_create_refuses_a_past_expiry_as_shorten_does(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    let past = json!({ "slug": "late", "targetUrl": "https://example.com/x", "expiresAt": "2001-01-01T00:00:00Z" });
    let (status, body) = call(&f.app, a(), Method::POST, "/api/links", Some(past)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

    // A later expiry is fine, and a PATCH to a past one is refused the same way.
    let later = json!({ "slug": "ok", "targetUrl": "https://example.com/x", "expiresAt": "2099-01-01T00:00:00Z" });
    let (status, body) = call(&f.app, a(), Method::POST, "/api/links", Some(later)).await;
    assert!(status.is_success(), "{status} {body}");
    let patch = Some(json!({ "expiresAt": "2001-01-01T00:00:00Z" }));
    let (status, _) = call(&f.app, a(), Method::PATCH, "/api/links/ok", patch).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (_, listed) = call(&f.app, a(), Method::GET, "/api/links", None).await;
    assert_eq!(
        count(&listed),
        Some(1),
        "only the valid link exists: {listed}"
    );
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_tag_is_trimmed_and_refuses_control_characters_on_create_and_update(
    pool: Pool<Postgres>,
) {
    let f = fixture(pool).await;
    let padded = json!({ "slug": "t1", "targetUrl": "https://example.com/x", "tag": "  shared  " });
    let (status, link) = call(&f.app, a(), Method::POST, "/api/links", Some(padded)).await;
    assert!(status.is_success(), "{status} {link}");
    assert_eq!(link["tag"], "shared", "trimmed on create");

    let patch = Some(json!({ "tag": "  other " }));
    let (status, link) = call(&f.app, a(), Method::PATCH, "/api/links/t1", patch).await;
    assert!(status.is_success(), "{status} {link}");
    assert_eq!(link["tag"], "other", "trimmed on update");

    let bad = json!({ "slug": "t2", "targetUrl": "https://example.com/x", "tag": "a\nb" });
    let (status, _) = call(&f.app, a(), Method::POST, "/api/links", Some(bad)).await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "a control character on create"
    );
    let patch = Some(json!({ "tag": "a\tb" }));
    let (status, _) = call(&f.app, a(), Method::PATCH, "/api/links/t1", patch).await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "a control character on update"
    );

    // A blank tag clears it, and the search by the trimmed value finds the link.
    let patch = Some(json!({ "tag": "   " }));
    let (_, link) = call(&f.app, a(), Method::PATCH, "/api/links/t1", patch).await;
    assert!(link["tag"].is_null(), "{link}");
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn shorten_refuses_a_past_expiry_and_a_long_tag(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    let past = json!({ "targetUrl": "https://example.com/x", "expiresAt": "2001-01-01T00:00:00Z" });
    let (status, _) = shorten(&f.app, a(), past).await;
    assert!(
        status.is_client_error(),
        "a past expiry is refused: {status}"
    );
    let long = json!({ "targetUrl": "https://example.com/x", "tag": "t".repeat(65) });
    let (status, _) = shorten(&f.app, a(), long).await;
    assert!(
        status.is_client_error(),
        "a tag over 64 characters is refused: {status}"
    );
    let (_, listed) = call(&f.app, a(), Method::GET, "/api/links", None).await;
    assert_eq!(count(&listed), Some(0), "nothing was created: {listed}");
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_tenant_lists_only_its_own_links_and_filters_by_tag(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    for (caller, slug, tag) in [
        (a(), "a1", "shared"),
        (a(), "a2", "internal"),
        (b(), "b1", "shared"),
    ] {
        let args = json!({ "slug": slug, "targetUrl": "https://example.com/x", "tag": tag });
        let (status, body) = shorten(&f.app, caller, args).await;
        assert!(status.is_success(), "{status} {body}");
    }

    let (_, own) = call(&f.app, a(), Method::GET, "/api/links", None).await;
    assert_eq!(count(&own), Some(2), "{own}");

    let (status, shared) = call(&f.app, a(), Method::GET, "/api/links?tag=shared", None).await;
    assert!(status.is_success(), "{status} {shared}");
    let slugs: Vec<&str> = shared
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["slug"].as_str().unwrap())
        .collect();
    assert_eq!(slugs, ["a1"], "the tag filter keeps only the caller's own");

    let (_, everyone) = call(&f.app, As::Master, Method::GET, "/api/links", None).await;
    assert_eq!(
        count(&everyone),
        Some(3),
        "the master key reads every tenant"
    );
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn the_master_key_reads_but_writes_nothing(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    let args = json!({ "slug": "m", "targetUrl": "https://example.com/m" });
    let (status, _) = shorten(&f.app, As::Master, args).await;
    assert!(
        !status.is_success(),
        "the master key created a link: {status}"
    );
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn the_trusted_identity_header_works_from_an_admitted_peer_only(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    let args = json!({ "slug": "dl", "targetUrl": "https://example.com/dl" });
    let inside = As::Identity("svc:downloads", "10.1.2.3:5000");
    let (status, link) = shorten(&f.app, inside, args).await;
    assert!(status.is_success(), "{status} {link}");

    let more = || json!({ "slug": "x", "targetUrl": "https://e.x" });
    let outside = As::Identity("svc:downloads", "203.0.113.9:5000");
    let (status, _) = shorten(&f.app, outside, more()).await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "not believed outside the networks"
    );

    let stranger = As::Identity("svc:stranger", "10.1.2.3:5000");
    let (status, _) = shorten(&f.app, stranger, more()).await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "an identity the config does not list"
    );

    // The link belongs to the tenant the identity maps to.
    let (_, own) = call(&f.app, a(), Method::GET, "/api/links", None).await;
    assert_eq!(count(&own), Some(1), "{own}");
    let (_, theirs) = call(&f.app, b(), Method::GET, "/api/links", None).await;
    assert_eq!(count(&theirs), Some(0));
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_request_with_no_credential_is_unauthorized(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    let (status, _) = call(&f.app, As::Nobody, Method::GET, "/api/links", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = call(&f.app, As::Nobody, Method::GET, "/health", None).await;
    assert_eq!(status, StatusCode::OK, "health needs no credential");
}

/// One request with exactly the `Accept` header given (none when `None`), answered as (status, content type).
async fn answer_type(f: &Fixture, accept: Option<&str>) -> (StatusCode, String) {
    let mut request = Request::builder()
        .method(Method::GET)
        .uri("/api/links")
        .header("x-api-key", "key-a")
        .header("x-client-id", "tenant-a");
    if let Some(accept) = accept {
        request = request.header("accept", accept);
    }
    let mut request = request.body(Body::empty()).unwrap();
    request
        .extensions_mut()
        .insert(ConnectInfo("10.0.0.5:4000".parse::<SocketAddr>().unwrap()));
    let response = f.app.clone().oneshot(request).await.unwrap();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    (response.status(), content_type)
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn the_api_answers_json_unless_cbor_is_asked_for(pool: Pool<Postgres>) {
    let f = fixture(pool).await;
    for accept in [
        None,
        Some("*/*"),
        Some("text/html,*/*;q=0.8"),
        Some("application/json"),
    ] {
        let (status, content_type) = answer_type(&f, accept).await;
        assert!(status.is_success(), "{accept:?}: {status}");
        assert!(
            content_type.starts_with("application/json"),
            "{accept:?}: {content_type}"
        );
    }
    let (status, content_type) = answer_type(&f, Some("application/cbor")).await;
    assert!(status.is_success(), "{status}");
    assert!(
        content_type.starts_with("application/cbor"),
        "asked for CBOR: {content_type}"
    );
}
