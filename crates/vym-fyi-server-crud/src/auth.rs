use crate::app::ApiKeyStore;
use crate::trusted_identity::{IdentityOutcome, TrustedIdentity};
use axum::extract::ConnectInfo;
use cratestack::{AuthProvider, CratestackContext, CratestackError, RequestContext, Value};
use http::{HeaderMap, StatusCode};
use std::future::{Future, ready};
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use tracing::{debug, warn};

/// Extracted information about the caller: who they are, from an API key or from the identity a
/// trusted upstream proxy put in a header.
#[derive(Clone, Debug)]
pub struct ApiKeyAuth {
    pub tenant_id: Option<uuid::Uuid>,
    pub is_master: bool,
}

/// Decide who a request is. An API key, when the request carries one, is the explicit credential and
/// is the only thing looked at. Without one, and only when the trusted identity mode is configured,
/// the identity header counts, and only from a peer inside the trusted networks.
pub fn authenticate(
    headers: &HeaderMap,
    peer: Option<IpAddr>,
    api_keys: &ApiKeyStore,
    trusted_identity: Option<&TrustedIdentity>,
) -> Result<ApiKeyAuth, StatusCode> {
    let client_id = headers
        .get("X-Client-Id")
        .and_then(|h| h.to_str().ok())
        .map(str::to_owned);
    debug!("auth client_id={:?}", client_id);

    let api_key = headers
        .get("X-API-Key")
        .and_then(|h| h.to_str().ok())
        .map(str::to_owned)
        .or_else(|| {
            headers
                .get("Authorization")
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.strip_prefix("ApiKey "))
                .map(str::to_owned)
        });

    if let Some(api_key) = api_key {
        return api_keys
            .authenticate(&api_key, client_id.as_deref())
            .map(|binding| ApiKeyAuth {
                tenant_id: binding.tenant_id,
                is_master: binding.is_master,
            })
            .ok_or(StatusCode::FORBIDDEN);
    }

    let Some(trusted) = trusted_identity else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    let Some(value) = headers
        .get(trusted.header())
        .and_then(|h| h.to_str().ok())
        .filter(|v| !v.is_empty())
    else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    // No peer address means no way to tell where the header came from: do not believe it.
    let Some(peer) = peer else {
        warn!("identity header present but the peer address is unknown; refused");
        return Err(StatusCode::UNAUTHORIZED);
    };
    match trusted.resolve(peer, value) {
        IdentityOutcome::Tenant(tenant_id) => Ok(ApiKeyAuth {
            tenant_id: Some(tenant_id),
            is_master: false,
        }),
        IdentityOutcome::UnknownIdentity => Err(StatusCode::FORBIDDEN),
        IdentityOutcome::UntrustedPeer => {
            warn!("identity header from a peer outside trusted_networks: {peer}; refused");
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

/// The auth provider handed to the generated routes: API keys, and the trusted identity header when
/// it is configured.
#[derive(Clone)]
pub struct FyiAuth {
    api_keys: ApiKeyStore,
    trusted_identity: Option<Arc<TrustedIdentity>>,
}

impl FyiAuth {
    pub fn new(api_keys: ApiKeyStore, trusted_identity: Option<Arc<TrustedIdentity>>) -> Self {
        Self {
            api_keys,
            trusted_identity,
        }
    }
}

/// The `auth()` fields the schema's policies read: `tenantId` (absent for the master key) and `isMaster`.
fn context_of(auth: &ApiKeyAuth) -> CratestackContext {
    let mut fields = vec![("isMaster".to_string(), Value::Bool(auth.is_master))];
    if let Some(tenant_id) = auth.tenant_id {
        fields.push(("tenantId".to_string(), Value::String(tenant_id.to_string())));
    }
    CratestackContext::authenticated(fields)
}

impl AuthProvider for FyiAuth {
    type Error = CratestackError;

    fn authenticate(
        &self,
        request: &RequestContext<'_>,
    ) -> impl Future<Output = Result<CratestackContext, Self::Error>> + Send {
        let peer = request
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(addr)| addr.ip());
        let result = authenticate(
            request.headers,
            peer,
            &self.api_keys,
            self.trusted_identity.as_deref(),
        )
        .map(|auth| context_of(&auth))
        .map_err(|status| match status {
            StatusCode::FORBIDDEN => CratestackError::Forbidden("not allowed".into()),
            _ => CratestackError::Unauthorized("no valid credential".into()),
        });
        ready(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::ApiKeyBinding;
    use axum::http::HeaderValue;
    use std::collections::HashMap;
    use uuid::Uuid;
    use vym_fyi_model::models::url_shortener::TrustedIdentitySection;

    const TENANT_A: u128 = 1;
    const TENANT_B: u128 = 2;

    fn keys() -> ApiKeyStore {
        ApiKeyStore::new(vec![
            ApiKeyBinding {
                key: "a-key".into(),
                client_id: Some("client-a".into()),
                tenant_id: Some(Uuid::from_u128(TENANT_A)),
                is_master: false,
            },
            ApiKeyBinding {
                key: "master".into(),
                client_id: None,
                tenant_id: None,
                is_master: true,
            },
        ])
    }

    fn trusted() -> TrustedIdentity {
        let tenants = HashMap::from([
            ("client-a".to_string(), Uuid::from_u128(TENANT_A)),
            ("client-b".to_string(), Uuid::from_u128(TENANT_B)),
        ]);
        let section = TrustedIdentitySection {
            header: "x-edge-sub".into(),
            trusted_networks: vec!["10.0.0.0/8".into()],
            identities: HashMap::from([("svc:downloads".to_string(), "client-b".to_string())]),
        };
        TrustedIdentity::from_config(&section, &tenants).unwrap()
    }

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(*name, HeaderValue::from_static(value));
        }
        map
    }

    fn inside() -> Option<IpAddr> {
        Some("10.1.2.3".parse().unwrap())
    }

    #[test]
    fn api_keys_work_as_before_with_the_mode_off() {
        let h = headers(&[("x-api-key", "a-key"), ("x-client-id", "client-a")]);
        let auth = authenticate(&h, inside(), &keys(), None).unwrap();
        assert_eq!(auth.tenant_id, Some(Uuid::from_u128(TENANT_A)));
        assert!(!auth.is_master);
        let h = headers(&[("authorization", "ApiKey master")]);
        assert!(authenticate(&h, inside(), &keys(), None).unwrap().is_master);
        assert_eq!(
            authenticate(&headers(&[("x-api-key", "wrong")]), inside(), &keys(), None).unwrap_err(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            authenticate(&headers(&[]), inside(), &keys(), None).unwrap_err(),
            StatusCode::UNAUTHORIZED
        );
    }

    #[test]
    fn with_the_mode_off_the_identity_header_is_just_a_header() {
        let h = headers(&[("x-edge-sub", "svc:downloads")]);
        assert_eq!(
            authenticate(&h, inside(), &keys(), None).unwrap_err(),
            StatusCode::UNAUTHORIZED
        );
    }

    #[test]
    fn an_admitted_peer_with_a_known_identity_is_its_tenant() {
        let h = headers(&[("x-edge-sub", "svc:downloads")]);
        let auth = authenticate(&h, inside(), &keys(), Some(&trusted())).unwrap();
        assert_eq!(auth.tenant_id, Some(Uuid::from_u128(TENANT_B)));
        assert!(!auth.is_master, "an identity never gets the master scope");
    }

    #[test]
    fn an_unknown_identity_from_an_admitted_peer_is_forbidden() {
        let h = headers(&[("x-edge-sub", "svc:stranger")]);
        assert_eq!(
            authenticate(&h, inside(), &keys(), Some(&trusted())).unwrap_err(),
            StatusCode::FORBIDDEN
        );
    }

    #[test]
    fn the_header_from_outside_the_networks_is_not_believed() {
        let h = headers(&[("x-edge-sub", "svc:downloads")]);
        let outside = Some("203.0.113.9".parse().unwrap());
        assert_eq!(
            authenticate(&h, outside, &keys(), Some(&trusted())).unwrap_err(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            authenticate(&h, None, &keys(), Some(&trusted())).unwrap_err(),
            StatusCode::UNAUTHORIZED,
            "no peer address, no trust"
        );
    }

    #[test]
    fn a_missing_or_empty_identity_header_is_unauthorized() {
        assert_eq!(
            authenticate(&headers(&[]), inside(), &keys(), Some(&trusted())).unwrap_err(),
            StatusCode::UNAUTHORIZED
        );
        let h = headers(&[("x-edge-sub", "")]);
        assert_eq!(
            authenticate(&h, inside(), &keys(), Some(&trusted())).unwrap_err(),
            StatusCode::UNAUTHORIZED
        );
    }

    #[test]
    fn an_api_key_wins_over_the_identity_header() {
        // The key is the explicit credential: a wrong one is refused, not rescued by the header.
        let h = headers(&[("x-api-key", "wrong"), ("x-edge-sub", "svc:downloads")]);
        assert_eq!(
            authenticate(&h, inside(), &keys(), Some(&trusted())).unwrap_err(),
            StatusCode::FORBIDDEN
        );
        let h = headers(&[
            ("x-api-key", "a-key"),
            ("x-client-id", "client-a"),
            ("x-edge-sub", "svc:downloads"),
        ]);
        let auth = authenticate(&h, inside(), &keys(), Some(&trusted())).unwrap();
        assert_eq!(auth.tenant_id, Some(Uuid::from_u128(TENANT_A)));
    }
}
