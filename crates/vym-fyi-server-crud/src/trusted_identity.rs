//! The "trusted upstream identity header" mode: a proxy in front of the server authenticates the
//! caller and writes its identity into a header; the server believes it only from admitted peers.

use std::collections::HashMap;
use std::net::IpAddr;

use axum::http::HeaderName;
use ipnet::IpNet;
use uuid::Uuid;
use vym_fyi_model::models::errors::{AppError, AppResult};
use vym_fyi_model::models::url_shortener::TrustedIdentitySection;

/// Headers that already carry a credential of their own and so cannot carry an identity.
const RESERVED_HEADERS: [&str; 3] = ["authorization", "x-api-key", "x-client-id"];

/// The validated runtime form of [`TrustedIdentitySection`].
#[derive(Clone, Debug)]
pub struct TrustedIdentity {
    header: HeaderName,
    networks: Vec<IpNet>,
    identities: HashMap<String, Uuid>,
}

/// What a request's identity header and peer address amount to.
#[derive(Debug, PartialEq, Eq)]
pub enum IdentityOutcome {
    /// The peer is admitted and the value maps to this tenant.
    Tenant(Uuid),
    /// The peer is admitted but the value maps to no tenant.
    UnknownIdentity,
    /// The peer is not inside a trusted network: the header is not believed.
    UntrustedPeer,
}

impl TrustedIdentity {
    /// Validate the config section against the tenants known to the server.
    ///
    /// Fails (a hard start-up error) on an unusable header name, an empty or unparsable network
    /// list, an empty identity map, or an identity whose tenant is not a key of `clients`.
    pub fn from_config(
        section: &TrustedIdentitySection,
        tenant_ids: &HashMap<String, Uuid>,
    ) -> AppResult<Self> {
        let header = HeaderName::from_bytes(section.header.trim().to_ascii_lowercase().as_bytes())
            .map_err(|e| {
                AppError::Config(format!(
                    "trusted_identity.header {:?} is not a header name: {e}",
                    section.header
                ))
            })?;
        if RESERVED_HEADERS.contains(&header.as_str()) {
            return Err(AppError::Config(format!(
                "trusted_identity.header must not be {}: it already carries a credential",
                header
            )));
        }

        if section.trusted_networks.is_empty() {
            return Err(AppError::Config(
                "trusted_identity.trusted_networks must list at least one CIDR block".into(),
            ));
        }
        let networks = section
            .trusted_networks
            .iter()
            .map(|raw| {
                raw.trim().parse::<IpNet>().map_err(|e| {
                    AppError::Config(format!(
                        "trusted_identity.trusted_networks entry {raw:?} is not a CIDR block: {e}"
                    ))
                })
            })
            .collect::<AppResult<Vec<_>>>()?;

        if section.identities.is_empty() {
            return Err(AppError::Config(
                "trusted_identity.identities must map at least one identity to a tenant".into(),
            ));
        }
        let mut identities = HashMap::new();
        for (value, client_id) in &section.identities {
            let tenant_id = tenant_ids.get(client_id).copied().ok_or_else(|| {
                AppError::Config(format!(
                    "trusted_identity.identities maps {value:?} to {client_id:?}, which is not a key of `clients`"
                ))
            })?;
            identities.insert(value.clone(), tenant_id);
        }

        Ok(Self {
            header,
            networks,
            identities,
        })
    }

    /// The header the identity is read from.
    pub fn header(&self) -> &HeaderName {
        &self.header
    }

    /// Resolve a header value sent by `peer`.
    pub fn resolve(&self, peer: IpAddr, value: &str) -> IdentityOutcome {
        // An IPv4 peer that arrives mapped into IPv6 (`::ffff:a.b.c.d`) is matched as IPv4.
        let peer = match peer {
            IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(peer, IpAddr::V4),
            v4 => v4,
        };
        if !self.networks.iter().any(|net| net.contains(&peer)) {
            return IdentityOutcome::UntrustedPeer;
        }
        match self.identities.get(value) {
            Some(tenant_id) => IdentityOutcome::Tenant(*tenant_id),
            None => IdentityOutcome::UnknownIdentity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tenants() -> HashMap<String, Uuid> {
        HashMap::from([
            ("client-a".to_string(), Uuid::from_u128(1)),
            ("client-b".to_string(), Uuid::from_u128(2)),
        ])
    }

    fn section() -> TrustedIdentitySection {
        TrustedIdentitySection {
            header: "X-Edge-Sub".into(),
            trusted_networks: vec!["10.0.0.0/8".into(), "fd00::/8".into()],
            identities: HashMap::from([
                ("svc:downloads".to_string(), "client-a".to_string()),
                ("svc:staff".to_string(), "client-b".to_string()),
            ]),
        }
    }

    fn identity() -> TrustedIdentity {
        TrustedIdentity::from_config(&section(), &tenants()).expect("valid section")
    }

    #[test]
    fn the_header_name_is_lowercased() {
        assert_eq!(identity().header().as_str(), "x-edge-sub");
    }

    #[test]
    fn an_admitted_peer_with_a_known_identity_gets_its_tenant() {
        let outcome = identity().resolve("10.1.2.3".parse().unwrap(), "svc:downloads");
        assert_eq!(outcome, IdentityOutcome::Tenant(Uuid::from_u128(1)));
        let outcome = identity().resolve("fd00::7".parse().unwrap(), "svc:staff");
        assert_eq!(outcome, IdentityOutcome::Tenant(Uuid::from_u128(2)));
    }

    #[test]
    fn an_admitted_peer_with_an_unknown_identity_is_refused_by_name() {
        let outcome = identity().resolve("10.1.2.3".parse().unwrap(), "svc:stranger");
        assert_eq!(outcome, IdentityOutcome::UnknownIdentity);
    }

    #[test]
    fn a_peer_outside_the_networks_is_not_believed_whatever_it_claims() {
        let outcome = identity().resolve("203.0.113.9".parse().unwrap(), "svc:downloads");
        assert_eq!(outcome, IdentityOutcome::UntrustedPeer);
    }

    #[test]
    fn an_ipv4_peer_mapped_into_ipv6_is_matched_as_ipv4() {
        let admitted = identity().resolve("::ffff:10.1.2.3".parse().unwrap(), "svc:downloads");
        assert_eq!(admitted, IdentityOutcome::Tenant(Uuid::from_u128(1)));
        let outside = identity().resolve("::ffff:203.0.113.9".parse().unwrap(), "svc:downloads");
        assert_eq!(outside, IdentityOutcome::UntrustedPeer);
    }

    #[test]
    fn the_identity_value_is_matched_exactly() {
        let outcome = identity().resolve("10.1.2.3".parse().unwrap(), "SVC:DOWNLOADS");
        assert_eq!(outcome, IdentityOutcome::UnknownIdentity);
    }

    fn rejected(edit: impl FnOnce(&mut TrustedIdentitySection)) -> String {
        let mut section = section();
        edit(&mut section);
        TrustedIdentity::from_config(&section, &tenants())
            .expect_err("section must be refused")
            .to_string()
    }

    #[test]
    fn a_section_that_could_trust_everyone_or_no_one_is_refused() {
        assert!(rejected(|s| s.trusted_networks.clear()).contains("trusted_networks"));
        assert!(rejected(|s| s.trusted_networks = vec!["not-a-cidr".into()]).contains("CIDR"));
        assert!(rejected(|s| s.identities.clear()).contains("identities"));
    }

    #[test]
    fn a_header_that_already_carries_a_credential_is_refused() {
        for reserved in ["Authorization", "x-api-key", "X-Client-Id"] {
            assert!(
                rejected(|s| s.header = reserved.into()).contains("must not be"),
                "{reserved}"
            );
        }
        assert!(rejected(|s| s.header = "bad header".into()).contains("not a header name"));
    }

    #[test]
    fn an_identity_for_a_tenant_that_does_not_exist_is_refused() {
        let message = rejected(|s| {
            s.identities.insert("svc:ghost".into(), "client-zzz".into());
        });
        assert!(message.contains("client-zzz"), "{message}");
    }
}
