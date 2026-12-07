use std::time::Duration;

use reqwest::blocking::Client;
use serde_json::Value;

use super::OpenCodeError;
pub(super) use crate::providers::http::JsonResponse as UsageResponse;
use crate::providers::http::{self, HttpError};

const GO_USAGE_URL: &str = "https://opencode.ai/zen/go/v1/usage";

pub(super) struct OpenCodeClient {
    client: Client,
    usage_url: String,
}

impl OpenCodeClient {
    pub(super) fn new() -> Result<Self, OpenCodeError> {
        Self::with_endpoint(GO_USAGE_URL, Duration::from_secs(15))
    }

    fn with_endpoint(usage_url: &str, timeout: Duration) -> Result<Self, OpenCodeError> {
        Ok(Self {
            client: http::client(timeout).map_err(|_| OpenCodeError::ConnectionFailed)?,
            usage_url: usage_url.into(),
        })
    }

    pub(super) fn fetch_go_usage(&self, api_key: &str) -> Result<UsageResponse, OpenCodeError> {
        let request = http::bearer_get(&self.client, &self.usage_url, api_key);
        match http::send(request, "opencode go usage") {
            Ok(response) => Ok(response),
            Err(HttpError::Transport { .. }) => Err(OpenCodeError::ConnectionFailed),
            // The mapper classifies the status, so an unreadable body is not an error here.
            Err(HttpError::UnreadableBody(status)) => Ok(UsageResponse {
                status,
                body: Value::Null,
            }),
        }
    }
}

#[cfg(test)]
impl OpenCodeClient {
    pub(super) fn for_test(url: &str, timeout: Duration) -> Self {
        Self::with_endpoint(url, timeout).expect("test OpenCode endpoint should be valid")
    }
}
