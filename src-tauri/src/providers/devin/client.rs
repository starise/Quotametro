use std::time::Duration;

use reqwest::{blocking::Client, Url};

use super::{auth::DevinAuth, DevinError};
pub(super) use crate::providers::http::JsonResponse as DevinResponse;
use crate::providers::http::{self, HttpError};

const CLOUD_SERVICE: &str = "exa.seat_management_pb.SeatManagementService";
pub(super) const CLOUD_COMPAT_VERSION: &str = "1.108.2";

pub(super) struct DevinClient {
    client: Client,
}

impl DevinClient {
    pub fn new() -> Result<Self, DevinError> {
        Self::with_timeout(Duration::from_secs(15))
    }

    fn with_timeout(timeout: Duration) -> Result<Self, DevinError> {
        Ok(Self {
            client: http::client(timeout).map_err(|_| DevinError::ConnectionFailed)?,
        })
    }

    pub fn fetch_user_status(&self, auth: &DevinAuth) -> Result<DevinResponse, DevinError> {
        let url = user_status_url(auth.effective_api_server_url())?;
        let request = self
            .client
            .post(url)
            .header("Content-Type", "application/json")
            .header("Connect-Protocol-Version", "1")
            .json(&serde_json::json!({
                "metadata": {
                    "apiKey": auth.api_key.as_str(),
                    "ideName": "devin",
                    "ideVersion": CLOUD_COMPAT_VERSION,
                    "extensionName": "devin",
                    "extensionVersion": CLOUD_COMPAT_VERSION,
                    "locale": "en"
                }
            }));
        http::send(request, "devin user-status").map_err(|error| match error {
            HttpError::Transport { .. } => DevinError::ConnectionFailed,
            HttpError::UnreadableBody(_) => DevinError::InvalidResponse,
        })
    }
}

fn user_status_url(api_server_url: &str) -> Result<Url, DevinError> {
    let base = api_server_url.trim_end_matches('/');
    Url::parse(&format!("{base}/{CLOUD_SERVICE}/GetUserStatus"))
        .map_err(|_| DevinError::InvalidResponse)
}

#[cfg(test)]
impl DevinClient {
    pub fn for_test(timeout: Duration) -> Self {
        Self::with_timeout(timeout).unwrap()
    }
}
