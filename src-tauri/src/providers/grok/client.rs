use std::time::Duration;

use reqwest::{blocking::Client, StatusCode};
use serde::Deserialize;

use super::GrokError;
use crate::providers::http::{self, HttpError};

pub use crate::providers::http::JsonResponse as GrokResponse;

const CREDITS_URL: &str = "https://cli-chat-proxy.grok.com/v1/billing?format=credits";
const SETTINGS_URL: &str = "https://cli-chat-proxy.grok.com/v1/settings";
const REFRESH_URL: &str = "https://auth.x.ai/oauth2/token";
const TOKEN_AUTH_HEADER: &str = "xai-grok-cli";

#[derive(Debug, Deserialize)]
pub struct TokenRefresh {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub id_token: Option<String>,
    pub expires_in: Option<f64>,
}

pub struct GrokClient {
    client: Client,
    credits_url: String,
    settings_url: String,
    refresh_url: String,
}

impl GrokClient {
    pub fn new() -> Result<Self, GrokError> {
        Self::with_endpoints(
            CREDITS_URL,
            SETTINGS_URL,
            REFRESH_URL,
            Duration::from_secs(15),
        )
    }

    fn with_endpoints(
        credits_url: &str,
        settings_url: &str,
        refresh_url: &str,
        timeout: Duration,
    ) -> Result<Self, GrokError> {
        Ok(Self {
            client: http::client(timeout).map_err(|_| GrokError::ConnectionFailed)?,
            credits_url: credits_url.to_owned(),
            settings_url: settings_url.to_owned(),
            refresh_url: refresh_url.to_owned(),
        })
    }

    pub fn fetch_credits(&self, access_token: &str) -> Result<GrokResponse, GrokError> {
        self.fetch_authenticated(&self.credits_url, access_token, "billing")
    }

    pub fn fetch_settings(&self, access_token: &str) -> Result<GrokResponse, GrokError> {
        self.fetch_authenticated(&self.settings_url, access_token, "settings")
    }

    fn fetch_authenticated(
        &self,
        url: &str,
        access_token: &str,
        endpoint: &str,
    ) -> Result<GrokResponse, GrokError> {
        let request = http::bearer_get(&self.client, url, access_token.trim())
            .header("X-XAI-Token-Auth", TOKEN_AUTH_HEADER);
        http::send(request, &format!("grok {endpoint}")).map_err(|error| match error {
            HttpError::Transport { .. } => GrokError::ConnectionFailed,
            HttpError::UnreadableBody(_) => GrokError::InvalidResponse,
        })
    }

    pub fn refresh_token(
        &self,
        refresh_token: &str,
        client_id: &str,
    ) -> Result<TokenRefresh, GrokError> {
        crate::app_info!("auth:grok", "token refresh attempt");
        let request = self.client.post(&self.refresh_url).form(&[
            ("grant_type", "refresh_token"),
            ("client_id", client_id),
            ("refresh_token", refresh_token),
        ]);
        let (status, body) = match http::send_with_headers(request, "grok token refresh", || {
            crate::app_warn!("auth:grok", "token refresh failed (transport)");
        }) {
            Ok((response, _)) => (response.status, Some(response.body)),
            // A rejected refresh is decided by its status, so the body does not matter.
            Err(HttpError::UnreadableBody(status)) => (status, None),
            Err(HttpError::Transport { .. }) => return Err(GrokError::ConnectionFailed),
        };
        if !status.is_success() {
            return Err(
                if matches!(
                    status,
                    StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
                ) {
                    GrokError::Expired
                } else {
                    GrokError::RequestFailed(status.as_u16())
                },
            );
        }
        let mut refreshed: TokenRefresh = body
            .and_then(|body| serde_json::from_value(body).ok())
            .ok_or(GrokError::InvalidResponse)?;
        refreshed.access_token = refreshed.access_token.trim().to_owned();
        if refreshed.access_token.is_empty() {
            return Err(GrokError::Expired);
        }
        crate::app_info!("auth:grok", "token refresh succeeded");
        Ok(refreshed)
    }

    #[cfg(test)]
    pub fn for_test(
        credits_url: &str,
        settings_url: &str,
        refresh_url: &str,
        timeout: Duration,
    ) -> Self {
        Self::with_endpoints(credits_url, settings_url, refresh_url, timeout).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::GrokClient;
    use crate::providers::{grok::GrokError, test_http};

    #[test]
    fn authenticated_fetch_uses_cli_headers_without_leaking_the_token() {
        let server = test_http::serve(1, |_| test_http::Response::new(200, r#"{"config":{}}"#));
        let url = server.url.clone();
        let client = GrokClient::for_test(&url, &url, &url, Duration::from_secs(1));

        let response = client.fetch_credits(" secret-token ").unwrap();

        assert!(response.body.get("config").is_some());
        let request = server.finish().remove(0);
        let request_lower = request.to_ascii_lowercase();
        assert!(request_lower.contains("authorization: bearer secret-token"));
        assert!(request_lower.contains("x-xai-token-auth: xai-grok-cli"));
        assert!(request_lower.contains("accept: application/json"));
    }

    #[test]
    fn refresh_form_encodes_reserved_characters() {
        let server = test_http::serve(1, |_| {
            test_http::Response::new(200, r#"{"access_token":"new","expires_in":3600}"#)
        });
        let url = server.url.clone();
        let client = GrokClient::for_test(&url, &url, &url, Duration::from_secs(1));

        let refreshed = client
            .refresh_token("refresh token&=+/?%", "client id&=+/?%")
            .unwrap();

        assert_eq!(refreshed.access_token, "new");
        let request = server.finish().remove(0);
        let (_, body) = request.split_once("\r\n\r\n").unwrap();
        assert!(body.contains("grant_type=refresh_token"));
        assert!(body.contains("client_id=client+id%26%3D%2B%2F%3F%25"));
        assert!(body.contains("refresh_token=refresh+token%26%3D%2B%2F%3F%25"));
    }

    #[test]
    fn a_rejected_refresh_with_an_unreadable_body_is_still_expired() {
        for (status, expired) in [(400, true), (401, true), (403, true), (500, false)] {
            // "zz" is not a chunk size, so the headers arrive but reading the body fails.
            let url = test_http::serve_once(status, &[("Transfer-Encoding", "chunked")], "zz\r\n");
            let client = GrokClient::for_test(&url, &url, &url, Duration::from_secs(1));
            assert!(matches!(
                client.fetch_credits("secret"),
                Err(GrokError::InvalidResponse)
            ));

            let url = test_http::serve_once(status, &[("Transfer-Encoding", "chunked")], "zz\r\n");
            let client = GrokClient::for_test(&url, &url, &url, Duration::from_secs(1));
            let error = client.refresh_token("refresh", "client").unwrap_err();
            assert_eq!(
                matches!(error, GrokError::Expired),
                expired,
                "{status}: {error}"
            );
        }
    }

    #[test]
    fn refresh_auth_failure_and_transport_timeout_are_typed() {
        let unauthorized = test_http::serve_once(401, &[], "{}");
        let client = GrokClient::for_test(
            &unauthorized,
            &unauthorized,
            &unauthorized,
            Duration::from_secs(1),
        );
        assert!(matches!(
            client.refresh_token("refresh", "client"),
            Err(GrokError::Expired)
        ));

        let delayed = test_http::serve_silent();
        let client = GrokClient::for_test(
            &delayed,
            &delayed,
            &delayed,
            test_http::TIMEOUT_TEST_CLIENT_LIMIT,
        );
        assert!(matches!(
            client.fetch_credits("secret"),
            Err(GrokError::ConnectionFailed)
        ));
    }
}
