use std::fs;

use tempfile::tempdir;
use vym_fyi_model::models::errors::AppResult;
use vym_fyi_model::services::config::{load_client_config, resolve_client};

#[test]
fn loads_and_resolves_client_config() -> AppResult<()> {
    let dir = tempdir()?;
    let path = dir.path().join("config.yaml");

    let yaml = r#"
server:
  base_url: "https://example.test"
  master_api_key: "$(MASTER_KEY)"

clients:
  client-a:
    name: "Client A"
    api_key: "$(CLIENT_A)"
"#;

    fs::write(&path, yaml)?;

    unsafe {
        std::env::set_var("MASTER_KEY", "master-123");
        std::env::set_var("CLIENT_A", "client-a-key");
    }

    let config = load_client_config(&path)?;
    let resolved = resolve_client(&config, "client-a")?;

    assert_eq!(resolved.base_url, "https://example.test");
    assert_eq!(resolved.entry.api_key, "client-a-key");
    assert_eq!(resolved.master_api_key.as_deref(), Some("master-123"));
    assert_eq!(resolved.id, "client-a");

    Ok(())
}

#[test]
fn a_config_without_trusted_identity_still_loads_and_one_with_it_is_read() -> AppResult<()> {
    let dir = tempdir()?;
    let path = dir.path().join("config.yaml");

    fs::write(
        &path,
        "server:\n  base_url: \"https://example.test\"\nclients:\n  client-a:\n    name: A\n    api_key: k\n",
    )?;
    assert!(load_client_config(&path)?.server.trusted_identity.is_none());

    let yaml = r#"
server:
  base_url: "https://example.test"
  trusted_identity:
    header: x-edge-sub
    trusted_networks: ["10.0.0.0/8", "fd00::/8"]
    identities:
      "svc:downloads": client-a
clients:
  client-a:
    name: A
    api_key: k
"#;
    fs::write(&path, yaml)?;
    let section = load_client_config(&path)?
        .server
        .trusted_identity
        .expect("the section is read");
    assert_eq!(section.header, "x-edge-sub");
    assert_eq!(section.trusted_networks, ["10.0.0.0/8", "fd00::/8"]);
    assert_eq!(
        section.identities.get("svc:downloads").map(String::as_str),
        Some("client-a")
    );
    Ok(())
}
