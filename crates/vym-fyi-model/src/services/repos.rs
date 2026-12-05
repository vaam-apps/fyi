use sqlx::{Pool, Postgres, Row};
use uuid::Uuid;

use crate::models::errors::AppResult;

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

/// The redirect service's read side of `short_links`. Writes belong to the CRUD API (served by
/// CrateStack, see `crates/vym-fyi-server-crud/schema.cstack`), which owns the table's schema.
#[derive(Clone)]
pub struct ShortLinkRepository {
    pool: Pool<Postgres>,
}

impl ShortLinkRepository {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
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
