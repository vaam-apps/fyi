use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Identifier for a tenant (logical client).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TenantId(pub String);

/// Identifier for a short link.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShortLinkId(pub String);

/// Identifier for an API key (database-level id, not the secret).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ApiKeyId(pub String);

/// Role associated with an API key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Url,
}

/// Tenant represents an isolated client of the system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tenant {
    pub id: TenantId,
    pub name: String,
    pub status: TenantStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TenantStatus {
    Active,
    Suspended,
}

/// ApiKey represents a hashed API key bound to a tenant and role.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub id: ApiKeyId,
    pub tenant_id: TenantId,
    /// Human-readable name for the key (e.g. "cli-prod").
    pub name: String,
    /// Hash of the API key secret.
    pub key_hash: String,
    pub role: Role,
}

/// ShortLink maps a slug to a target URL within a tenant.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortLink {
    pub id: ShortLinkId,
    pub tenant_id: TenantId,
    pub slug: String,
    pub target_url: String,
    pub is_active: bool,
}

/// CLI configuration file (config.yaml) structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientConfig {
    pub server: ServerSection,
    pub clients: HashMap<String, ClientEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerSection {
    pub base_url: String,
    /// Optional master API key for administrative operations.
    /// Can contain env placeholders like "$(MASTER_API_KEY)".
    pub master_api_key: Option<String>,
    /// Optional: accept a caller identity that an upstream proxy puts in a header, from the
    /// networks listed there, as an alternative to API keys. Only the CRUD server reads it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trusted_identity: Option<TrustedIdentitySection>,
}

/// The "trusted upstream identity header" mode of the CRUD server.
///
/// A gateway or proxy in front of the server authenticates the caller and writes its identity into
/// a header. The server believes that header only when the TCP peer is inside `trusted_networks`,
/// and maps the identity to a tenant (a key of `clients`). **Enable this only behind a proxy that
/// removes the header from outside traffic**: the peer check is the second line, not the first.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustedIdentitySection {
    /// Name of the header that carries the identity, for example `x-edge-sub`.
    pub header: String,
    /// CIDR blocks whose peers may set the header, for example `10.0.0.0/8`. Must not be empty.
    pub trusted_networks: Vec<String>,
    /// Header value to tenant: each value is the identity the proxy sets (for example
    /// `svc:downloads`), each tenant is a key of `clients`.
    pub identities: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientEntry {
    /// Display name for this client configuration.
    pub name: String,
    /// API key value, possibly containing env placeholders like "$(CLIENT_A_SECRET)".
    pub api_key: String,
    /// Optional role information (informational for the CLI).
    pub role: Option<Role>,
}
