use std::time::Duration;

use reqwest::blocking::Client;

use super::ZaiError;
pub use crate::providers::http::JsonResponse as ZaiResponse;
use crate::providers::http::{self, HttpError};

const SUBSCRIPTION_URL: &str = "https://api.z.ai/api/biz/subscription/list";
const QUOTA_URL: &str = "https://api.z.ai/api/monitor/usage/quota/limit";

pub struct ZaiClient {
    client: Client,
    subscription_url: String,
    quota_url: String,
}

impl ZaiClient {
    pub fn new() -> Result<Self, ZaiError> {
        Self::with_endpoints(SUBSCRIPTION_URL, QUOTA_URL, Duration::from_secs(15))
    }

    fn with_endpoints(
        subscription_url: &str,
        quota_url: &str,
        timeout: Duration,
    ) -> Result<Self, ZaiError> {
        Ok(Self {
            client: http::client(timeout).map_err(|_| ZaiError::ConnectionFailed)?,
            subscription_url: subscription_url.to_owned(),
            quota_url: quota_url.to_owned(),
        })
    }

    pub fn fetch_quota(&self, api_key: &str) -> Result<ZaiResponse, ZaiError> {
        self.fetch(&self.quota_url, api_key, "quota")
    }

    pub fn fetch_subscription(&self, api_key: &str) -> Result<ZaiResponse, ZaiError> {
        self.fetch(&self.subscription_url, api_key, "subscription")
    }

    fn fetch(&self, url: &str, api_key: &str, endpoint: &str) -> Result<ZaiResponse, ZaiError> {
        let request = http::bearer_get(&self.client, url, api_key);
        http::send(request, &format!("zai {endpoint}")).map_err(|error| match error {
            HttpError::Transport { .. } => ZaiError::ConnectionFailed,
            HttpError::UnreadableBody(_) => ZaiError::InvalidResponse,
        })
    }
}

#[cfg(test)]
impl ZaiClient {
    pub fn for_test(subscription_url: &str, quota_url: &str, timeout: Duration) -> Self {
        Self::with_endpoints(subscription_url, quota_url, timeout).unwrap()
    }
}
