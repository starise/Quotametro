use std::time::Duration;

use reqwest::blocking::Client;

use super::OpenRouterError;
pub use crate::providers::http::JsonResponse as EndpointResponse;
use crate::providers::http::{self, HttpError};

const CREDITS_URL: &str = "https://openrouter.ai/api/v1/credits";
const KEY_URL: &str = "https://openrouter.ai/api/v1/key";

pub struct OpenRouterClient {
    client: Client,
    credits_url: String,
    key_url: String,
}

impl OpenRouterClient {
    pub fn new() -> Result<Self, OpenRouterError> {
        Self::with_endpoints(CREDITS_URL, KEY_URL, Duration::from_secs(15))
    }

    fn with_endpoints(
        credits_url: &str,
        key_url: &str,
        timeout: Duration,
    ) -> Result<Self, OpenRouterError> {
        Ok(Self {
            client: http::client(timeout).map_err(|_| OpenRouterError::ConnectionFailed)?,
            credits_url: credits_url.to_owned(),
            key_url: key_url.to_owned(),
        })
    }

    pub fn fetch_credits(&self, api_key: &str) -> Result<EndpointResponse, OpenRouterError> {
        self.fetch(&self.credits_url, api_key, "credits")
    }

    pub fn fetch_key(&self, api_key: &str) -> Result<EndpointResponse, OpenRouterError> {
        self.fetch(&self.key_url, api_key, "key")
    }

    fn fetch(
        &self,
        url: &str,
        api_key: &str,
        endpoint: &str,
    ) -> Result<EndpointResponse, OpenRouterError> {
        let request = http::bearer_get(&self.client, url, api_key);
        http::send(request, &format!("openrouter {endpoint}")).map_err(|error| match error {
            HttpError::Transport { .. } => OpenRouterError::ConnectionFailed,
            HttpError::UnreadableBody(_) => OpenRouterError::InvalidResponse,
        })
    }
}

#[cfg(test)]
impl OpenRouterClient {
    pub fn for_test(credits_url: &str, key_url: &str, timeout: Duration) -> Self {
        Self::with_endpoints(credits_url, key_url, timeout).unwrap()
    }
}
