//! The Rust client of the CRUD API, generated from the server's `schema.cstack`: the `Link` model's
//! calls and the `shorten` procedure, with their input and output types. The only code written here
//! is the credential: an API key and a client id on every request.

use std::sync::Arc;

use async_trait::async_trait;
use cratestack::client_rust::{
    AuthorizationRequest, CborCodec, ClientConfig, ClientError, CratestackClient, RequestAuthorizer,
};
use url::Url;

cratestack::include_client_schema!("../vym-fyi-server-crud/schema.cstack");

pub use cratestack_schema as schema;

/// Sends the API key and the client id (the tenant) with every request.
struct ApiKeyAuthorizer {
    api_key: String,
    client_id: String,
}

#[async_trait]
impl RequestAuthorizer for ApiKeyAuthorizer {
    async fn authorize(
        &self,
        _request: &AuthorizationRequest,
    ) -> Result<Vec<(String, String)>, ClientError> {
        Ok(vec![
            ("x-api-key".to_owned(), self.api_key.clone()),
            ("x-client-id".to_owned(), self.client_id.clone()),
        ])
    }
}

/// The API root of a server: `<base>/api/`.
pub fn api_url(base_url: &str) -> Result<Url, url::ParseError> {
    Url::parse(&format!("{}/api/", base_url.trim_end_matches('/')))
}

/// The generated client for `base_url`, authenticated with an API key as the tenant `client_id`.
pub fn build_client(base_url: Url, api_key: &str, client_id: &str) -> schema::client::Client {
    let runtime = CratestackClient::new(ClientConfig::new(base_url), CborCodec)
        .with_request_authorizer(Arc::new(ApiKeyAuthorizer {
            api_key: api_key.to_owned(),
            client_id: client_id.to_owned(),
        }));
    schema::client::Client::new(runtime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_api_root_is_the_base_with_api_and_a_trailing_slash() {
        let want = "https://fyi.example/api/";
        assert_eq!(api_url("https://fyi.example").unwrap().as_str(), want);
        assert_eq!(api_url("https://fyi.example/").unwrap().as_str(), want);
    }
}
