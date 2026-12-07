use std::time::Duration;

use reqwest::blocking::Client;

use super::MiniMaxError;
pub use crate::providers::http::JsonResponse as EndpointResponse;
use crate::providers::http::{self, HttpError};

const REMAINS_URL: &str = "https://www.minimax.io/v1/token_plan/remains";

pub struct MiniMaxClient {
    client: Client,
    url: String,
}

impl MiniMaxClient {
    pub fn new() -> Result<Self, MiniMaxError> {
        Self::with_endpoint(REMAINS_URL, Duration::from_secs(15))
    }

    fn with_endpoint(url: &str, timeout: Duration) -> Result<Self, MiniMaxError> {
        Ok(Self {
            client: http::client(timeout).map_err(|_| MiniMaxError::ConnectionFailed)?,
            url: url.to_owned(),
        })
    }

    pub fn fetch(&self, api_key: &str) -> Result<EndpointResponse, MiniMaxError> {
        let request = http::bearer_get(&self.client, &self.url, api_key)
            .header("Content-Type", "application/json");
        http::send(request, "minimax token_plan").map_err(|error| match error {
            HttpError::Transport { .. } => MiniMaxError::ConnectionFailed,
            HttpError::UnreadableBody(_) => MiniMaxError::InvalidResponse,
        })
    }
}

#[cfg(test)]
impl MiniMaxClient {
    pub fn for_test(url: &str, timeout: Duration) -> Self {
        Self::with_endpoint(url, timeout).unwrap()
    }
}
