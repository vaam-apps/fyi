use chrono::{DateTime, Utc};
use sqlx::postgres::PgRow;
use sqlx::{Pool, Postgres, QueryBuilder, Row};
use uuid::Uuid;

use crate::models::errors::{AppError, AppResult};

/// Repository for tenant-related database operations.
#[derive(Clone)]
pub struct TenantRepository {
    pool: Pool<Postgres>,
}

impl TenantRepository {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }

    /// List all tenants as (id, name).
    pub async fn list_all(&self) -> AppResult<Vec<(Uuid, String)>> {
        let rows = sqlx::query("SELECT id, name FROM tenants")
            .fetch_all(&self.pool)
            .await?;

        Ok(rows
            .into_iter()
            .map(|row| {
                let id: Uuid = row.get("id");
                let name: String = row.get("name");
                (id, name)
            })
            .collect())
    }

    /// Create a new tenant with the given name and return its id.
    pub async fn create(&self, name: &str) -> AppResult<Uuid> {
        let id = Uuid::new_v4();
        sqlx::query(
            r#"
            INSERT INTO tenants (id, name, status)
            VALUES ($1, $2, 'active')
            "#,
        )
        .bind(id)
        .bind(name)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    /// Delete a tenant by name.
    pub async fn delete_by_name(&self, name: &str) -> AppResult<()> {
        sqlx::query("DELETE FROM tenants WHERE name = $1")
            .bind(name)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

/// A short link as the CRUD API shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkRecord {
    pub slug: String,
    pub target_url: String,
    pub is_active: bool,
    /// After this instant the link no longer redirects. `None`: it never expires.
    pub expires_at: Option<DateTime<Utc>>,
    /// A caller-supplied label, for the caller's own filtering. `None`: no label.
    pub tag: Option<String>,
}

impl LinkRecord {
    fn from_row(row: &PgRow) -> Self {
        Self {
            slug: row.get("slug"),
            target_url: row.get("target_url"),
            is_active: row.get("is_active"),
            expires_at: row.get("expires_at"),
            tag: row.get("tag"),
        }
    }
}

/// What a new link carries besides its target.
#[derive(Debug, Clone, Default)]
pub struct NewLinkOptions {
    pub expires_at: Option<DateTime<Utc>>,
    pub tag: Option<String>,
}

/// A partial update: a field left `None` stays as it is. For `expires_at` and `tag` the outer `Option`
/// says whether to change the field and the inner one the new value, so `Some(None)` clears it.
#[derive(Debug, Clone, Default)]
pub struct LinkUpdate {
    pub target_url: Option<String>,
    pub expires_at: Option<Option<DateTime<Utc>>>,
    pub tag: Option<Option<String>>,
}

impl LinkUpdate {
    /// True when the update would change nothing.
    pub fn is_empty(&self) -> bool {
        self.target_url.is_none() && self.expires_at.is_none() && self.tag.is_none()
    }
}

/// Filters of a link listing. Every field is optional and they combine with AND.
#[derive(Debug, Clone, Default)]
pub struct LinkFilter {
    pub slug: Option<String>,
    pub target_contains: Option<String>,
    pub active: Option<bool>,
    /// Exact match on the caller-supplied tag.
    pub tag: Option<String>,
    pub created_before: Option<DateTime<Utc>>,
    pub created_after: Option<DateTime<Utc>>,
    pub expires_before: Option<DateTime<Utc>>,
    pub expires_after: Option<DateTime<Utc>>,
}

const LINK_COLUMNS: &str = "slug, target_url, is_active, expires_at, tag";

/// Repository for short-link database operations.
///
/// Every write and every tenant-scoped read takes the tenant id and puts it in the SQL `WHERE`, so a
/// tenant cannot see, change or delete another tenant's link: a slug that belongs to someone else
/// looks exactly like a slug that does not exist.
#[derive(Clone)]
pub struct ShortLinkRepository {
    pool: Pool<Postgres>,
}

impl ShortLinkRepository {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }

    /// Create the link, or replace the target, expiry and tag of the tenant's own link with that slug.
    /// A slug owned by another tenant is a conflict.
    pub async fn upsert(
        &self,
        slug: &str,
        target_url: &str,
        tenant_id: Uuid,
        options: &NewLinkOptions,
    ) -> AppResult<LinkRecord> {
        let row = sqlx::query(&format!(
            r#"
            INSERT INTO short_links (slug, target_url, is_active, tenant_id, expires_at, tag)
            VALUES ($1, $2, TRUE, $3, $4, $5)
            ON CONFLICT (slug) DO UPDATE
                SET target_url = EXCLUDED.target_url,
                    is_active = TRUE,
                    expires_at = EXCLUDED.expires_at,
                    tag = EXCLUDED.tag
                WHERE short_links.tenant_id = EXCLUDED.tenant_id
            RETURNING {LINK_COLUMNS}
            "#
        ))
        .bind(slug)
        .bind(target_url)
        .bind(tenant_id)
        .bind(options.expires_at)
        .bind(options.tag.as_deref())
        .fetch_optional(&self.pool)
        .await?;

        row.map(|row| LinkRecord::from_row(&row))
            .ok_or_else(|| AppError::Conflict("slug already exists for a different tenant".into()))
    }

    /// List the links a caller may see: one tenant's (`Some`), or every tenant's (`None`, the master).
    pub async fn list(
        &self,
        tenant_id: Option<Uuid>,
        filter: &LinkFilter,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<LinkRecord>> {
        let mut qb =
            QueryBuilder::<Postgres>::new(format!("SELECT {LINK_COLUMNS} FROM short_links WHERE "));
        match tenant_id {
            Some(tenant_id) => {
                qb.push("tenant_id = ").push_bind(tenant_id);
            }
            None => {
                qb.push("TRUE");
            }
        }
        if let Some(slug) = &filter.slug {
            qb.push(" AND slug = ").push_bind(slug.clone());
        }
        if let Some(part) = &filter.target_contains {
            // Escape the LIKE wildcards: the caller asked for this text, not for a pattern.
            let escaped = part
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            qb.push(" AND target_url ILIKE ")
                .push_bind(format!("%{escaped}%"));
        }
        if let Some(active) = filter.active {
            qb.push(" AND is_active = ").push_bind(active);
        }
        if let Some(tag) = &filter.tag {
            qb.push(" AND tag = ").push_bind(tag.clone());
        }
        if let Some(dt) = filter.created_before {
            qb.push(" AND created_at < ").push_bind(dt);
        }
        if let Some(dt) = filter.created_after {
            qb.push(" AND created_at > ").push_bind(dt);
        }
        if let Some(dt) = filter.expires_before {
            qb.push(" AND expires_at < ").push_bind(dt);
        }
        if let Some(dt) = filter.expires_after {
            qb.push(" AND expires_at > ").push_bind(dt);
        }
        qb.push(" ORDER BY created_at DESC, slug LIMIT ")
            .push_bind(limit)
            .push(" OFFSET ")
            .push_bind(offset);

        let rows = qb.build().fetch_all(&self.pool).await?;
        Ok(rows.iter().map(LinkRecord::from_row).collect())
    }

    /// Change the tenant's own link. `None` when the tenant has no link with that slug (which is also
    /// what a slug owned by another tenant looks like).
    pub async fn update(
        &self,
        tenant_id: Uuid,
        slug: &str,
        update: &LinkUpdate,
    ) -> AppResult<Option<LinkRecord>> {
        let (set_expiry, expiry) = match &update.expires_at {
            Some(value) => (true, *value),
            None => (false, None),
        };
        let (set_tag, tag) = match &update.tag {
            Some(value) => (true, value.as_deref()),
            None => (false, None),
        };
        let row = sqlx::query(&format!(
            r#"
            UPDATE short_links
            SET target_url = COALESCE($3, target_url),
                expires_at = CASE WHEN $4 THEN $5 ELSE expires_at END,
                tag = CASE WHEN $6 THEN $7 ELSE tag END
            WHERE slug = $1 AND tenant_id = $2
            RETURNING {LINK_COLUMNS}
            "#
        ))
        .bind(slug)
        .bind(tenant_id)
        .bind(update.target_url.as_deref())
        .bind(set_expiry)
        .bind(expiry)
        .bind(set_tag)
        .bind(tag)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|row| LinkRecord::from_row(&row)))
    }

    /// Delete the tenant's own link: true when it existed. The slug redirects no more, at once.
    pub async fn delete(&self, tenant_id: Uuid, slug: &str) -> AppResult<bool> {
        let result = sqlx::query("DELETE FROM short_links WHERE slug = $1 AND tenant_id = $2")
            .bind(slug)
            .bind(tenant_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    /// Resolve a slug to a target URL, if any. Inactive and expired links resolve to nothing.
    pub async fn resolve(&self, slug: &str) -> AppResult<Option<String>> {
        let row = sqlx::query(
            r#"
            SELECT target_url
            FROM short_links
            WHERE slug = $1
              AND is_active = TRUE
              AND (expires_at IS NULL OR expires_at > NOW())
            "#,
        )
        .bind(slug)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.get("target_url")))
    }

    /// Create a short link with a generated slug (at least `min_len` characters).
    /// On rare collisions, this will retry a few times before failing.
    pub async fn create_with_generated_slug(
        &self,
        target_url: &str,
        min_len: usize,
        tenant_id: Uuid,
        options: &NewLinkOptions,
    ) -> AppResult<LinkRecord> {
        const MAX_ATTEMPTS: usize = 5;
        for _ in 0..MAX_ATTEMPTS {
            let slug = crate::services::slug::generate_slug(min_len);
            let row = sqlx::query(&format!(
                r#"
                INSERT INTO short_links (slug, target_url, is_active, tenant_id, expires_at, tag)
                VALUES ($1, $2, TRUE, $3, $4, $5)
                ON CONFLICT (slug) DO NOTHING
                RETURNING {LINK_COLUMNS}
                "#
            ))
            .bind(&slug)
            .bind(target_url)
            .bind(tenant_id)
            .bind(options.expires_at)
            .bind(options.tag.as_deref())
            .fetch_optional(&self.pool)
            .await?;

            if let Some(row) = row {
                return Ok(LinkRecord::from_row(&row));
            }
        }

        Err(AppError::Config(
            "Failed to generate unique slug after several attempts".into(),
        ))
    }
}

/// Abstract factory for repositories.
pub trait RepositoryFactory: Send + Sync {
    fn tenant_repo(&self) -> TenantRepository;
    fn short_link_repo(&self) -> ShortLinkRepository;
}

/// Concrete factory for Postgres-backed repositories.
#[derive(Clone)]
pub struct PgRepositoryFactory {
    pool: Pool<Postgres>,
}

impl PgRepositoryFactory {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }
}

impl RepositoryFactory for PgRepositoryFactory {
    fn tenant_repo(&self) -> TenantRepository {
        TenantRepository::new(self.pool.clone())
    }

    fn short_link_repo(&self) -> ShortLinkRepository {
        ShortLinkRepository::new(self.pool.clone())
    }
}
