use async_trait::async_trait;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use tracing::{debug, error, info, warn};
use uuid::Uuid;
use vym_fyi_model::models::errors::{AppError, AppResult};
use vym_fyi_model::services::repos::{
    LinkFilter, LinkRecord, LinkUpdate, NewLinkOptions, ShortLinkRepository,
};

use crate::app::CrudApp;
use crate::auth::ApiKeyAuth;

/// The longest tag, in characters.
const MAX_TAG_CHARS: usize = 64;

#[derive(Deserialize)]
pub struct CreateLinkRequest {
    /// Optional slug. If omitted or empty, the server will generate a random slug.
    pub slug: Option<String>,
    pub target_url: String,
    /// Optional expiry (RFC 3339, in the future). After it the link answers 404. Omitted: never expires.
    pub expires_at: Option<DateTime<Utc>>,
    /// Optional caller-supplied label (at most 64 characters), to filter the caller's own links by.
    pub tag: Option<String>,
}

/// A partial update. A field that is absent stays as it is; `expires_at` and `tag` may be `null` to
/// clear them.
#[derive(Deserialize)]
pub struct UpdateLinkRequest {
    pub target_url: Option<String>,
    #[serde(default, deserialize_with = "present_or_null")]
    pub expires_at: Option<Option<DateTime<Utc>>>,
    #[serde(default, deserialize_with = "present_or_null")]
    pub tag: Option<Option<String>>,
}

/// Tell an absent field (`None`, leave it) from an explicit `null` (`Some(None)`, clear it).
fn present_or_null<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct LinkResponse {
    pub slug: String,
    pub target_url: String,
    pub active: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub tag: Option<String>,
}

impl From<LinkRecord> for LinkResponse {
    fn from(record: LinkRecord) -> Self {
        Self {
            slug: record.slug,
            target_url: record.target_url,
            active: record.is_active,
            expires_at: record.expires_at,
            tag: record.tag,
        }
    }
}

type LinkCreationResult = AppResult<LinkRecord>;

/// A tag is trimmed; an empty one is no tag. Too long or with control characters is a bad request.
fn clean_tag(tag: Option<String>) -> Result<Option<String>, StatusCode> {
    let Some(tag) = tag else { return Ok(None) };
    let tag = tag.trim();
    if tag.is_empty() {
        return Ok(None);
    }
    if tag.chars().count() > MAX_TAG_CHARS || tag.chars().any(char::is_control) {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(Some(tag.to_string()))
}

/// An expiry that is already past would make a dead link: refuse it.
fn check_expiry(expires_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Result<(), StatusCode> {
    match expires_at {
        Some(at) if at <= now => Err(StatusCode::BAD_REQUEST),
        _ => Ok(()),
    }
}

#[async_trait]
trait LinkRepository {
    async fn upsert(
        &self,
        slug: &str,
        target_url: &str,
        tenant_id: Uuid,
        options: &NewLinkOptions,
    ) -> LinkCreationResult;

    async fn create_with_generated_slug(
        &self,
        target_url: &str,
        min_len: usize,
        tenant_id: Uuid,
        options: &NewLinkOptions,
    ) -> LinkCreationResult;
}

#[async_trait]
impl LinkRepository for ShortLinkRepository {
    async fn upsert(
        &self,
        slug: &str,
        target_url: &str,
        tenant_id: Uuid,
        options: &NewLinkOptions,
    ) -> LinkCreationResult {
        ShortLinkRepository::upsert(self, slug, target_url, tenant_id, options).await
    }

    async fn create_with_generated_slug(
        &self,
        target_url: &str,
        min_len: usize,
        tenant_id: Uuid,
        options: &NewLinkOptions,
    ) -> LinkCreationResult {
        ShortLinkRepository::create_with_generated_slug(
            self, target_url, min_len, tenant_id, options,
        )
        .await
    }
}

#[async_trait]
trait LinkCreationStrategy: Send + Sync {
    fn label(&self) -> &'static str;

    async fn create(
        &self,
        repo: &(dyn LinkRepository + Send + Sync),
        target_url: &str,
        tenant_id: Uuid,
        options: &NewLinkOptions,
    ) -> LinkCreationResult;
}

struct ProvidedSlugStrategy {
    slug: String,
}

impl ProvidedSlugStrategy {
    fn new(slug: String) -> Self {
        Self { slug }
    }
}

#[async_trait]
impl LinkCreationStrategy for ProvidedSlugStrategy {
    fn label(&self) -> &'static str {
        "provided_slug"
    }

    async fn create(
        &self,
        repo: &(dyn LinkRepository + Send + Sync),
        target_url: &str,
        tenant_id: Uuid,
        options: &NewLinkOptions,
    ) -> LinkCreationResult {
        repo.upsert(&self.slug, target_url, tenant_id, options)
            .await
    }
}

struct GeneratedSlugStrategy {
    min_len: usize,
}

impl GeneratedSlugStrategy {
    fn new(min_len: usize) -> Self {
        Self { min_len }
    }
}

#[async_trait]
impl LinkCreationStrategy for GeneratedSlugStrategy {
    fn label(&self) -> &'static str {
        "generated_slug"
    }

    async fn create(
        &self,
        repo: &(dyn LinkRepository + Send + Sync),
        target_url: &str,
        tenant_id: Uuid,
        options: &NewLinkOptions,
    ) -> LinkCreationResult {
        repo.create_with_generated_slug(target_url, self.min_len, tenant_id, options)
            .await
    }
}

/// Query parameters for listing links.
#[derive(Deserialize)]
pub struct ListLinksQuery {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub slug: Option<String>,
    pub target_contains: Option<String>,
    pub active: Option<bool>,
    /// Exact match on the caller-supplied tag.
    pub tag: Option<String>,
    pub created_before: Option<String>,
    pub created_after: Option<String>,
    pub expires_before: Option<String>,
    pub expires_after: Option<String>,
}

fn trimmed(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn parse_rfc3339_opt(
    label: &str,
    value: &Option<String>,
) -> Result<Option<DateTime<Utc>>, StatusCode> {
    match trimmed(value) {
        None => Ok(None),
        Some(raw) => DateTime::parse_from_rfc3339(&raw)
            .map(|dt| dt.with_timezone(&Utc))
            .map(Some)
            .map_err(|e| {
                error!("Invalid {} timestamp '{}': {}", label, raw, e);
                StatusCode::BAD_REQUEST
            }),
    }
}

fn filter_from_query(query: &ListLinksQuery) -> Result<LinkFilter, StatusCode> {
    Ok(LinkFilter {
        slug: trimmed(&query.slug),
        target_contains: trimmed(&query.target_contains),
        active: query.active,
        tag: trimmed(&query.tag),
        created_before: parse_rfc3339_opt("created_before", &query.created_before)?,
        created_after: parse_rfc3339_opt("created_after", &query.created_after)?,
        expires_before: parse_rfc3339_opt("expires_before", &query.expires_before)?,
        expires_after: parse_rfc3339_opt("expires_after", &query.expires_after)?,
    })
}

/// List short links: the caller's own, or every tenant's for the master key.
pub async fn list_links(
    State(app): State<CrudApp>,
    auth: ApiKeyAuth,
    Query(query): Query<ListLinksQuery>,
) -> Result<Json<Vec<LinkResponse>>, StatusCode> {
    let filter = filter_from_query(&query)?;

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).clamp(1, 100);
    let limit = per_page as i64;
    let offset = ((page - 1) as i64) * (per_page as i64);

    debug!(
        "List links requested (page={}, per_page={}, is_master={}, tenant_id={:?})",
        page, per_page, auth.is_master, auth.tenant_id
    );

    let scope = if auth.is_master {
        None
    } else {
        Some(auth.tenant_id.ok_or(StatusCode::FORBIDDEN)?)
    };

    let links = app
        .short_link_repository()
        .list(scope, &filter, limit, offset)
        .await
        .map_err(|e| {
            error!("Database error listing short links: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(links.into_iter().map(LinkResponse::from).collect()))
}

/// Create a short link: with the given slug (replacing the tenant's own link of that slug), or with a
/// generated one.
pub async fn create_link(
    State(app): State<CrudApp>,
    auth: ApiKeyAuth,
    Json(req): Json<CreateLinkRequest>,
) -> Result<(StatusCode, Json<LinkResponse>), StatusCode> {
    let tenant_id = auth.tenant_id.ok_or(StatusCode::FORBIDDEN)?;
    check_expiry(req.expires_at, Utc::now())?;
    let options = NewLinkOptions {
        expires_at: req.expires_at,
        tag: clean_tag(req.tag.clone())?,
    };
    let repo = app.short_link_repository();
    let strategy: Box<dyn LinkCreationStrategy> = match req.slug.as_deref().map(str::trim) {
        Some(slug) if !slug.is_empty() => Box::new(ProvidedSlugStrategy::new(slug.to_string())),
        _ => Box::new(GeneratedSlugStrategy::new(6)),
    };

    let strategy_label = strategy.label();
    info!(
        "Create link using strategy={} target_url={} tenant_id={}",
        strategy_label, req.target_url, tenant_id
    );

    let record = strategy
        .create(&repo, &req.target_url, tenant_id, &options)
        .await
        .map_err(|e| match e {
            AppError::Conflict(msg) => {
                warn!(
                    "Slug conflict for tenant {:?} while creating/updating short link: {}",
                    tenant_id, msg
                );
                StatusCode::CONFLICT
            }
            other => {
                error!(
                    "Database error inserting/updating short link via {}: {}",
                    strategy_label, other
                );
                StatusCode::INTERNAL_SERVER_ERROR
            }
        })?;

    Ok((StatusCode::CREATED, Json(record.into())))
}

/// Change the target, expiry or tag of the caller's own link. A slug that is not the caller's is a 404,
/// the same as one that does not exist.
pub async fn update_link(
    State(app): State<CrudApp>,
    auth: ApiKeyAuth,
    Path(slug): Path<String>,
    Json(req): Json<UpdateLinkRequest>,
) -> Result<Json<LinkResponse>, StatusCode> {
    let tenant_id = auth.tenant_id.ok_or(StatusCode::FORBIDDEN)?;
    let update = build_update(req, Utc::now())?;

    let record = app
        .short_link_repository()
        .update(tenant_id, &slug, &update)
        .await
        .map_err(|e| {
            error!("Database error updating short link: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(record.into()))
}

/// Delete the caller's own link: it stops redirecting at once. A slug that is not the caller's is a 404.
pub async fn delete_link(
    State(app): State<CrudApp>,
    auth: ApiKeyAuth,
    Path(slug): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let tenant_id = auth.tenant_id.ok_or(StatusCode::FORBIDDEN)?;
    let existed = app
        .short_link_repository()
        .delete(tenant_id, &slug)
        .await
        .map_err(|e| {
            error!("Database error deleting short link: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    if existed {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// Turn a request into a repository update, refusing an empty one, a blank target, a past expiry and a
/// bad tag.
fn build_update(req: UpdateLinkRequest, now: DateTime<Utc>) -> Result<LinkUpdate, StatusCode> {
    let target_url = match req.target_url {
        None => None,
        Some(url) => {
            let url = url.trim().to_string();
            if url.is_empty() {
                return Err(StatusCode::BAD_REQUEST);
            }
            Some(url)
        }
    };
    if let Some(Some(at)) = req.expires_at {
        check_expiry(Some(at), now)?;
    }
    let tag = match req.tag {
        None => None,
        Some(tag) => Some(clean_tag(tag)?),
    };
    let update = LinkUpdate {
        target_url,
        expires_at: req.expires_at,
        tag,
    };
    if update.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(update)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    type Call = (String, String, Uuid, NewLinkOptions);
    type GeneratedCall = (String, usize, Uuid, NewLinkOptions);

    #[derive(Clone, Default)]
    struct StubRepo {
        upsert_calls: Arc<Mutex<Vec<Call>>>,
        generated_calls: Arc<Mutex<Vec<GeneratedCall>>>,
    }

    fn record(slug: &str, target_url: &str, options: &NewLinkOptions) -> LinkRecord {
        LinkRecord {
            slug: slug.to_string(),
            target_url: target_url.to_string(),
            is_active: true,
            expires_at: options.expires_at,
            tag: options.tag.clone(),
        }
    }

    #[async_trait]
    impl LinkRepository for StubRepo {
        async fn upsert(
            &self,
            slug: &str,
            target_url: &str,
            tenant_id: Uuid,
            options: &NewLinkOptions,
        ) -> LinkCreationResult {
            self.upsert_calls.lock().unwrap().push((
                slug.to_string(),
                target_url.to_string(),
                tenant_id,
                options.clone(),
            ));
            Ok(record(slug, target_url, options))
        }

        async fn create_with_generated_slug(
            &self,
            target_url: &str,
            min_len: usize,
            tenant_id: Uuid,
            options: &NewLinkOptions,
        ) -> LinkCreationResult {
            self.generated_calls.lock().unwrap().push((
                target_url.to_string(),
                min_len,
                tenant_id,
                options.clone(),
            ));
            Ok(record("generated", target_url, options))
        }
    }

    #[tokio::test]
    async fn provided_slug_strategy_uses_upsert() {
        let repo = StubRepo::default();
        let strategy = ProvidedSlugStrategy::new("custom".into());
        let options = NewLinkOptions {
            expires_at: None,
            tag: Some("t".into()),
        };

        let result = strategy
            .create(&repo, "https://example.com", Uuid::nil(), &options)
            .await
            .expect("strategy should succeed");

        assert_eq!(result.slug, "custom");
        assert_eq!(result.tag.as_deref(), Some("t"));
        assert_eq!(repo.upsert_calls.lock().unwrap().len(), 1);
        assert!(repo.generated_calls.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn generated_slug_strategy_requests_generation() {
        let repo = StubRepo::default();
        let strategy = GeneratedSlugStrategy::new(8);

        let result = strategy
            .create(
                &repo,
                "https://example.com",
                Uuid::nil(),
                &NewLinkOptions::default(),
            )
            .await
            .expect("strategy should succeed");

        assert_eq!(result.slug, "generated");
        assert_eq!(repo.generated_calls.lock().unwrap().len(), 1);
        assert!(repo.upsert_calls.lock().unwrap().is_empty());
    }

    fn at(rfc3339: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(rfc3339)
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn a_tag_is_trimmed_and_an_empty_one_is_no_tag() {
        assert_eq!(clean_tag(None), Ok(None));
        assert_eq!(clean_tag(Some("  ".into())), Ok(None));
        assert_eq!(
            clean_tag(Some(" shared ".into())),
            Ok(Some("shared".into()))
        );
    }

    #[test]
    fn a_tag_that_is_too_long_or_has_control_characters_is_refused() {
        assert_eq!(
            clean_tag(Some("a".repeat(65))),
            Err(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            clean_tag(Some("a".repeat(64))).map(|t| t.is_some()),
            Ok(true)
        );
        assert_eq!(clean_tag(Some("a\nb".into())), Err(StatusCode::BAD_REQUEST));
    }

    #[test]
    fn an_expiry_in_the_past_or_now_is_refused() {
        let now = at("2026-12-05T10:00:00Z");
        assert_eq!(check_expiry(None, now), Ok(()));
        assert_eq!(check_expiry(Some(at("2026-12-05T10:00:01Z")), now), Ok(()));
        assert_eq!(check_expiry(Some(now), now), Err(StatusCode::BAD_REQUEST));
        assert_eq!(
            check_expiry(Some(at("2026-12-05T09:00:00Z")), now),
            Err(StatusCode::BAD_REQUEST)
        );
    }

    fn update_from(json: &str) -> Result<LinkUpdate, StatusCode> {
        let req: UpdateLinkRequest = serde_json::from_str(json).expect("valid JSON");
        build_update(req, at("2026-12-05T10:00:00Z"))
    }

    #[test]
    fn an_absent_field_stays_and_a_null_clears() {
        let update = update_from(r#"{"target_url":"https://example.com/new"}"#).unwrap();
        assert_eq!(
            update.target_url.as_deref(),
            Some("https://example.com/new")
        );
        assert!(
            update.expires_at.is_none() && update.tag.is_none(),
            "absent: unchanged"
        );

        let update = update_from(r#"{"expires_at":null,"tag":null}"#).unwrap();
        assert_eq!(update.expires_at, Some(None), "null: clear the expiry");
        assert_eq!(update.tag, Some(None), "null: clear the tag");

        let update = update_from(r#"{"expires_at":"2026-12-06T00:00:00Z","tag":"x"}"#).unwrap();
        assert_eq!(update.expires_at, Some(Some(at("2026-12-06T00:00:00Z"))));
        assert_eq!(update.tag, Some(Some("x".into())));
    }

    #[test]
    fn an_update_that_changes_nothing_or_is_invalid_is_a_bad_request() {
        assert_eq!(update_from("{}").unwrap_err(), StatusCode::BAD_REQUEST);
        assert_eq!(
            update_from(r#"{"target_url":"   "}"#).unwrap_err(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            update_from(r#"{"expires_at":"2026-12-05T09:00:00Z"}"#).unwrap_err(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            update_from(&format!(r#"{{"tag":"{}"}}"#, "a".repeat(65))).unwrap_err(),
            StatusCode::BAD_REQUEST
        );
    }

    #[test]
    fn list_query_filters_are_trimmed_and_dates_checked() {
        let query = ListLinksQuery {
            page: None,
            per_page: None,
            slug: Some(" ".into()),
            target_contains: None,
            active: Some(true),
            tag: Some(" shared ".into()),
            created_before: None,
            created_after: None,
            expires_before: Some("2026-12-05T10:00:00Z".into()),
            expires_after: None,
        };
        let filter = filter_from_query(&query).unwrap();
        assert_eq!(filter.slug, None, "a blank filter is no filter");
        assert_eq!(filter.tag.as_deref(), Some("shared"));
        assert_eq!(filter.expires_before, Some(at("2026-12-05T10:00:00Z")));

        let bad = ListLinksQuery {
            expires_after: Some("tomorrow".into()),
            ..query
        };
        assert_eq!(
            filter_from_query(&bad).unwrap_err(),
            StatusCode::BAD_REQUEST
        );
    }
}
