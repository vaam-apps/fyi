//! The link repository against a real Postgres: what the SQL promises about tenants, expiry and tags.
//!
//! They need a database, so they are `#[ignore]`d in a plain `cargo test` and CI runs them with
//! `cargo test -- --ignored` against a Postgres service (`DATABASE_URL`). `#[sqlx::test]` gives each
//! test its own empty database and applies the crate's migrations to it.

use chrono::{Duration, Utc};
use sqlx::{Pool, Postgres};
use uuid::Uuid;
use vym_fyi_model::models::errors::AppError;
use vym_fyi_model::services::repos::{
    LinkFilter, LinkUpdate, NewLinkOptions, ShortLinkRepository, TenantRepository,
};

async fn two_tenants(pool: &Pool<Postgres>) -> (Uuid, Uuid) {
    let tenants = TenantRepository::new(pool.clone());
    (
        tenants.create("tenant-a").await.unwrap(),
        tenants.create("tenant-b").await.unwrap(),
    )
}

fn tagged(tag: &str) -> NewLinkOptions {
    NewLinkOptions {
        expires_at: None,
        tag: Some(tag.to_string()),
    }
}

fn filter_tag(tag: &str) -> LinkFilter {
    LinkFilter {
        tag: Some(tag.to_string()),
        ..LinkFilter::default()
    }
}

fn filter_target(text: &str) -> LinkFilter {
    LinkFilter {
        target_contains: Some(text.to_string()),
        ..LinkFilter::default()
    }
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_link_is_created_with_an_expiry_and_a_tag(pool: Pool<Postgres>) {
    let (a, _) = two_tenants(&pool).await;
    let repo = ShortLinkRepository::new(pool);
    let expires_at = Utc::now() + Duration::days(1);
    let options = NewLinkOptions {
        expires_at: Some(expires_at),
        tag: Some("shared".into()),
    };

    let created = repo
        .upsert("s1", "https://example.com/1", a, &options)
        .await
        .unwrap();
    assert_eq!(created.tag.as_deref(), Some("shared"));
    let kept = created.expires_at.expect("an expiry");
    assert!((kept - expires_at).num_milliseconds().abs() < 1);

    let generated = repo
        .create_with_generated_slug("https://example.com/2", 6, a, &tagged("batch"))
        .await
        .unwrap();
    assert_eq!(generated.tag.as_deref(), Some("batch"));
    assert_eq!(generated.slug.len(), 6);
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn an_upsert_replaces_target_expiry_and_tag_of_the_own_link(pool: Pool<Postgres>) {
    let (a, b) = two_tenants(&pool).await;
    let repo = ShortLinkRepository::new(pool);
    repo.upsert("s1", "https://example.com/old", a, &tagged("old"))
        .await
        .unwrap();

    let none = NewLinkOptions::default();
    let replaced = repo
        .upsert("s1", "https://example.com/new", a, &none)
        .await
        .unwrap();
    assert_eq!(replaced.target_url, "https://example.com/new");
    assert_eq!(replaced.tag, None, "an upsert replaces the tag");
    assert_eq!(replaced.expires_at, None);

    let stolen = repo.upsert("s1", "https://evil.example", b, &none).await;
    assert!(matches!(stolen, Err(AppError::Conflict(_))), "{stolen:?}");
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn an_update_changes_only_what_it_names_and_null_clears(pool: Pool<Postgres>) {
    let (a, _) = two_tenants(&pool).await;
    let repo = ShortLinkRepository::new(pool);
    let options = NewLinkOptions {
        expires_at: Some(Utc::now() + Duration::days(1)),
        tag: Some("keep".into()),
    };
    repo.upsert("s1", "https://example.com/1", a, &options)
        .await
        .unwrap();

    let target_only = LinkUpdate {
        target_url: Some("https://example.com/2".into()),
        ..LinkUpdate::default()
    };
    let updated = repo.update(a, "s1", &target_only).await.unwrap().unwrap();
    assert_eq!(updated.target_url, "https://example.com/2");
    assert_eq!(updated.tag.as_deref(), Some("keep"));
    assert!(updated.expires_at.is_some());

    let later = Utc::now() + Duration::days(3);
    let expiry_and_tag = LinkUpdate {
        expires_at: Some(Some(later)),
        tag: Some(None),
        ..LinkUpdate::default()
    };
    let updated = repo
        .update(a, "s1", &expiry_and_tag)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated.target_url, "https://example.com/2");
    assert_eq!(updated.tag, None);
    assert!(
        (updated.expires_at.unwrap() - later)
            .num_milliseconds()
            .abs()
            < 1
    );

    let no_expiry = LinkUpdate {
        expires_at: Some(None),
        ..LinkUpdate::default()
    };
    let updated = repo.update(a, "s1", &no_expiry).await.unwrap().unwrap();
    assert_eq!(updated.expires_at, None);
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_tenant_cannot_update_or_delete_another_tenants_link(pool: Pool<Postgres>) {
    let (a, b) = two_tenants(&pool).await;
    let repo = ShortLinkRepository::new(pool);
    repo.upsert("s1", "https://example.com/a", a, &tagged("mine"))
        .await
        .unwrap();

    let update = LinkUpdate {
        target_url: Some("https://evil.example".into()),
        ..LinkUpdate::default()
    };
    assert_eq!(repo.update(b, "s1", &update).await.unwrap(), None);
    assert!(!repo.delete(b, "s1").await.unwrap());
    assert_eq!(repo.update(b, "no-such-slug", &update).await.unwrap(), None);

    assert_eq!(
        repo.resolve("s1").await.unwrap().as_deref(),
        Some("https://example.com/a")
    );
    let own = repo
        .list(Some(a), &LinkFilter::default(), 10, 0)
        .await
        .unwrap();
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].tag.as_deref(), Some("mine"));
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_deleted_link_stops_redirecting_and_an_expired_one_too(pool: Pool<Postgres>) {
    let (a, _) = two_tenants(&pool).await;
    let repo = ShortLinkRepository::new(pool);
    let none = NewLinkOptions::default();
    repo.upsert("gone", "https://example.com/gone", a, &none)
        .await
        .unwrap();
    let past = NewLinkOptions {
        expires_at: Some(Utc::now() - Duration::seconds(5)),
        tag: None,
    };
    repo.upsert("stale", "https://example.com/stale", a, &past)
        .await
        .unwrap();
    assert!(repo.resolve("gone").await.unwrap().is_some());

    assert!(repo.delete(a, "gone").await.unwrap());
    assert_eq!(repo.resolve("gone").await.unwrap(), None);
    assert!(
        !repo.delete(a, "gone").await.unwrap(),
        "a second delete finds nothing"
    );
    assert_eq!(
        repo.resolve("stale").await.unwrap(),
        None,
        "expired: no redirect"
    );
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_tenants_listing_is_its_own_and_filters_by_tag(pool: Pool<Postgres>) {
    let (a, b) = two_tenants(&pool).await;
    let repo = ShortLinkRepository::new(pool);
    repo.upsert("a1", "https://example.com/100%_x", a, &tagged("shared"))
        .await
        .unwrap();
    repo.upsert("a2", "https://example.com/other", a, &tagged("internal"))
        .await
        .unwrap();
    repo.upsert("b1", "https://example.com/b", b, &tagged("shared"))
        .await
        .unwrap();

    let all_a = repo
        .list(Some(a), &LinkFilter::default(), 10, 0)
        .await
        .unwrap();
    assert_eq!(all_a.len(), 2, "tenant a sees only its own");
    assert!(all_a.iter().all(|l| l.slug.starts_with('a')));

    let shared = repo
        .list(Some(a), &filter_tag("shared"), 10, 0)
        .await
        .unwrap();
    let slugs: Vec<&str> = shared.iter().map(|l| l.slug.as_str()).collect();
    assert_eq!(slugs, ["a1"]);

    let everyone = repo
        .list(None, &LinkFilter::default(), 10, 0)
        .await
        .unwrap();
    assert_eq!(everyone.len(), 3, "the master scope sees every tenant");

    // LIKE wildcards in the filter are literal text.
    let literal = repo
        .list(Some(a), &filter_target("100%_x"), 10, 0)
        .await
        .unwrap();
    assert_eq!(literal.len(), 1);
    let percent = repo
        .list(Some(a), &filter_target("%"), 10, 0)
        .await
        .unwrap();
    assert_eq!(
        percent.len(),
        1,
        "a lone % matches only a target that contains a %"
    );
}
