use std::{collections::HashMap, time::Duration};

use reqwest::{
    blocking::{Client, RequestBuilder},
    header::HeaderMap,
    StatusCode,
};
use serde_json::Value;

use super::CodexError;
use crate::providers::http::{self, HttpError};

const USAGE_URL: &str = "https://chatgpt.com/backend-api/wham/usage";
const RESET_CREDITS_URL: &str = "https://chatgpt.com/backend-api/wham/rate-limit-reset-credits";
const CONSUME_RESET_CREDIT_URL: &str =
    "https://chatgpt.com/backend-api/wham/rate-limit-reset-credits/consume";

#[derive(Debug, Clone)]
pub struct UsageResponse {
    pub status: StatusCode,
    pub headers: HashMap<String, String>,
    pub body: Value,
}

pub struct CodexClient {
    client: Client,
    usage_url: String,
    reset_credits_url: String,
    consume_reset_credit_url: String,
}

impl CodexClient {
    pub fn new() -> Result<Self, CodexError> {
        Self::with_endpoints(
            USAGE_URL,
            RESET_CREDITS_URL,
            CONSUME_RESET_CREDIT_URL,
            Duration::from_secs(15),
        )
    }

    pub(super) fn with_endpoints(
        usage_url: &str,
        reset_credits_url: &str,
        consume_reset_credit_url: &str,
        timeout: Duration,
    ) -> Result<Self, CodexError> {
        Ok(Self {
            client: http::client(timeout).map_err(|_| CodexError::ConnectionFailed)?,
            usage_url: usage_url.to_owned(),
            reset_credits_url: reset_credits_url.to_owned(),
            consume_reset_credit_url: consume_reset_credit_url.to_owned(),
        })
    }

    pub fn fetch_usage(
        &self,
        access_token: &str,
        account_id: Option<&str>,
    ) -> Result<UsageResponse, CodexError> {
        let request = http::bearer_get(&self.client, &self.usage_url, access_token);
        let response = send(request, account_id, "codex usage", "request failed")?;
        require_json_on_success(response)
    }

    pub fn fetch_reset_credits(
        &self,
        access_token: &str,
        account_id: Option<&str>,
    ) -> Result<UsageResponse, CodexError> {
        let request = http::bearer_get(&self.client, &self.reset_credits_url, access_token)
            .header("OpenAI-Beta", "codex-1")
            .header("originator", "Codex Desktop");
        let response = send(request, account_id, "codex reset-credit", "request failed")?;
        require_json_on_success(response)
    }

    pub fn consume_reset_credit(
        &self,
        access_token: &str,
        account_id: Option<&str>,
        credit_id: &str,
        redeem_request_id: &str,
    ) -> Result<UsageResponse, CodexError> {
        let request = self
            .client
            .post(&self.consume_reset_credit_url)
            .bearer_auth(access_token)
            .header("Accept", "application/json")
            .header("OpenAI-Beta", "codex-1")
            .header("originator", "Codex Desktop")
            .json(&serde_json::json!({
                "credit_id": credit_id,
                "redeem_request_id": redeem_request_id,
            }));
        send(request, account_id, "codex reset-credit consume", "failed")
    }
}

fn send(
    mut request: RequestBuilder,
    account_id: Option<&str>,
    label: &str,
    transport_failure: &str,
) -> Result<UsageResponse, CodexError> {
    if let Some(account_id) = account_id.filter(|value| !value.is_empty()) {
        request = request.header("ChatGPT-Account-Id", account_id);
    }
    let (response, headers) = http::send_with_headers(request, label, || {
        crate::app_warn!("http", "{label} {transport_failure} (transport)");
    })
    .map_err(|error| match error {
        HttpError::Transport { .. } => CodexError::ConnectionFailed,
        HttpError::UnreadableBody(_) => CodexError::InvalidResponse,
    })?;
    Ok(UsageResponse {
        status: response.status,
        headers: normalized_headers(&headers),
        body: response.body,
    })
}

fn require_json_on_success(response: UsageResponse) -> Result<UsageResponse, CodexError> {
    if response.status.is_success() && response.body.is_null() {
        return Err(CodexError::InvalidResponse);
    }
    Ok(response)
}

fn normalized_headers(headers: &HeaderMap) -> HashMap<String, String> {
    headers
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_ascii_lowercase(), value.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use reqwest::StatusCode;

    use super::CodexClient;
    use crate::providers::{codex::CodexError, test_http};

    fn client(base: &str) -> CodexClient {
        CodexClient::with_endpoints(
            &format!("{base}/usage"),
            &format!("{base}/reset-credits"),
            &format!("{base}/reset-credits/consume"),
            Duration::from_secs(1),
        )
        .unwrap()
    }

    #[test]
    fn usage_success_preserves_status_headers_and_json() {
        let base = test_http::serve_once(200, &[("x-test-quota", "42")], r#"{"plan":"plus"}"#);
        let response = client(&base)
            .fetch_usage("secret-token", Some("account-id"))
            .unwrap();

        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(
            response.headers.get("x-test-quota").map(String::as_str),
            Some("42")
        );
        assert_eq!(response.body["plan"], "plus");
    }

    #[test]
    fn malformed_success_body_is_rejected_without_exposing_it() {
        let base = test_http::serve_once(200, &[], "secret-token: not-json");
        let error = client(&base).fetch_usage("secret-token", None).unwrap_err();

        assert!(matches!(error, CodexError::InvalidResponse));
        assert!(!error.to_string().contains("secret-token"));
    }

    #[test]
    fn reset_credit_consume_targets_one_credit_with_an_idempotency_key() {
        let server = test_http::serve(1, |_| test_http::Response::new(200, r#"{"code":"reset"}"#));
        let response = client(&server.url)
            .consume_reset_credit("secret-token", Some("account-id"), "credit-1", "redeem-1")
            .unwrap();
        assert_eq!(response.body["code"], "reset");

        let request = server.finish().remove(0);
        assert!(request.starts_with("POST /reset-credits/consume HTTP/1.1"));
        assert!(request.contains("\"credit_id\":\"credit-1\""));
        assert!(request.contains("\"redeem_request_id\":\"redeem-1\""));
        assert!(request
            .to_ascii_lowercase()
            .contains("openai-beta: codex-1"));
        assert!(request
            .to_ascii_lowercase()
            .contains("chatgpt-account-id: account-id"));
    }

    #[test]
    fn consume_accepts_a_success_body_that_is_not_json() {
        let base = test_http::serve_once(200, &[], "OK");
        let response = client(&base)
            .consume_reset_credit("secret-token", None, "credit-1", "redeem-1")
            .unwrap();

        assert_eq!(response.status, StatusCode::OK);
        assert!(response.body.is_null());
    }

    #[test]
    fn reset_credits_reject_a_success_body_that_is_not_json() {
        let base = test_http::serve_once(200, &[], "OK");
        let error = client(&base)
            .fetch_reset_credits("secret-token", None)
            .unwrap_err();

        assert!(matches!(error, CodexError::InvalidResponse));
    }

    #[test]
    fn request_timeout_becomes_a_safe_connection_error() {
        let base = test_http::serve_silent();
        let client = CodexClient::with_endpoints(
            &format!("{base}/usage"),
            &format!("{base}/reset-credits"),
            &format!("{base}/reset-credits/consume"),
            test_http::TIMEOUT_TEST_CLIENT_LIMIT,
        )
        .unwrap();
        let error = client.fetch_usage("secret-token", None).unwrap_err();

        assert!(matches!(error, CodexError::ConnectionFailed));
        assert!(!error.to_string().contains("secret-token"));
    }
}
