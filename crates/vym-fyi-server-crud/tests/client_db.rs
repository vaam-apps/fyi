//! The generated Rust client against the real server and a real Postgres, over a socket and in CBOR:
//! what the CLI does, with no hand-written API code on either side.
//!
//! `#[ignore]`d without a database; CI runs it with `cargo test -- --ignored` (see `api_db.rs`).

use std::net::SocketAddr;

use sqlx::{Pool, Postgres};
use uuid::Uuid;
use vym_fyi_client::schema::{self, procedures::shorten};
use vym_fyi_client::{api_url, build_client};
use vym_fyi_model::services::repos::TenantRepository;
use vym_fyi_server_crud::app::{ApiKeyBinding, ApiKeyStore, CrudApp};
use vym_fyi_server_crud::auth::FyiAuth;

async fn serve(pool: &Pool<Postgres>) -> (SocketAddr, Uuid) {
    let tenant = TenantRepository::new(pool.clone())
        .create("tenant-a")
        .await
        .unwrap();
    let keys = ApiKeyStore::new(vec![ApiKeyBinding {
        key: "key-a".into(),
        client_id: Some("tenant-a".into()),
        tenant_id: Some(tenant),
        is_master: false,
    }]);
    let router = CrudApp::new(pool, FyiAuth::new(keys, None)).router();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let service = router.into_make_service_with_connect_info::<SocketAddr>();
        axum::serve(listener, service).await.unwrap();
    });
    (addr, tenant)
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn the_generated_client_creates_lists_updates_and_deletes(pool: Pool<Postgres>) {
    let (addr, _) = serve(&pool).await;
    let client = build_client(
        api_url(&format!("http://{addr}")).unwrap(),
        "key-a",
        "tenant-a",
    );

    let args = shorten::Args {
        args: schema::ShortenInput {
            slug: Some("promo".into()),
            targetUrl: "https://example.com/1".into(),
            expiresAt: None,
            tag: Some("shared".into()),
        },
    };
    let created = client
        .procedures()
        .shorten(&args, &[])
        .await
        .expect("shorten");
    assert_eq!(created.slug, "promo");
    assert_eq!(created.tag.as_deref(), Some("shared"));

    let listed = client
        .links()
        .list(&[("tag", "shared")], &[])
        .await
        .expect("list");
    assert_eq!(listed.len(), 1);

    let update = schema::UpdateLinkInput {
        targetUrl: Some("https://example.com/2".into()),
        isActive: None,
        expiresAt: None,
        tag: Some(None),
    };
    let updated = client
        .links()
        .update(&"promo".to_string(), &update, &[])
        .await
        .expect("update");
    assert_eq!(updated.targetUrl, "https://example.com/2");
    assert_eq!(updated.tag, None, "null clears the tag");

    client
        .links()
        .delete(&"promo".to_string(), &[])
        .await
        .expect("delete");
    let left = client.links().list(&[], &[]).await.expect("list");
    assert!(left.is_empty(), "{left:?}");
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_wrong_key_is_refused_by_the_generated_client(pool: Pool<Postgres>) {
    let (addr, _) = serve(&pool).await;
    let client = build_client(
        api_url(&format!("http://{addr}")).unwrap(),
        "wrong",
        "tenant-a",
    );
    assert!(client.links().list(&[], &[]).await.is_err());
}
