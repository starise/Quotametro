mod client;
mod mapper;

use chrono::Utc;
use reqwest::StatusCode;
use thiserror::Error;

use crate::models::{
    MetricDefinition, MetricSection, ProviderDefinition, ProviderErrorKind, ProviderLink,
    ProviderSnapshot, UsageHistory,
};

use self::{
    client::{EndpointResponse, MiniMaxClient},
    mapper::map_usage,
};

use super::{api_key::ApiKeyStore, ProviderError, UsageProvider};

const ENVIRONMENT_NAMES: &[&str] = &["MINIMAX_API_KEY"];
const CONFIG_PATHS: &[&str] = &["~/.config/quotametro/minimax.json"];

pub(crate) fn definition() -> ProviderDefinition {
    ProviderDefinition {
        id: "minimax".into(),
        display_name: "MiniMax".into(),
        short_name: "M".into(),
        fallback_enabled: false,
        local_usage_source_note: None,
        links: vec![
            ProviderLink::new("Dashboard", "https://platform.minimax.io/console/plan"),
            ProviderLink::new("API Keys", "https://platform.minimax.io/console/access"),
        ],
        metrics: vec![
            MetricDefinition::quota(
                "minimax.session",
                "Session",
                "session",
                false,
                true,
                MetricSection::AlwaysVisible,
                true,
                "S",
            ),
            MetricDefinition::quota(
                "minimax.weekly",
                "Weekly",
                "weekly",
                false,
                true,
                MetricSection::AlwaysVisible,
                true,
                "W",
            ),
        ],
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub(super) enum MiniMaxError {
    #[error("Add a MiniMax API key in Customize or set MINIMAX_API_KEY.")]
    MissingKey,
    #[error("The MiniMax API key is invalid. Check it at minimax.io.")]
    InvalidKey,
    #[error("Could not reach MiniMax. Check your internet connection.")]
    ConnectionFailed,
    #[error("MiniMax usage data is temporarily unavailable.")]
    InvalidResponse,
    #[error("MiniMax request failed (HTTP {0}).")]
    RequestFailed(u16),
    #[error("No active MiniMax token plan. Subscribe at minimax.io to view usage.")]
    NoTokenPlan,
    #[error("The MiniMax API key could not be read or updated.")]
    CredentialStorage,
}

impl From<MiniMaxError> for ProviderError {
    fn from(error: MiniMaxError) -> Self {
        let kind = match error {
            MiniMaxError::MissingKey | MiniMaxError::InvalidKey => {
                ProviderErrorKind::Authentication
            }
            MiniMaxError::ConnectionFailed => ProviderErrorKind::Network,
            MiniMaxError::RequestFailed(429) => ProviderErrorKind::RateLimited,
            MiniMaxError::NoTokenPlan => ProviderErrorKind::Permission,
            MiniMaxError::RequestFailed(_) | MiniMaxError::InvalidResponse => {
                ProviderErrorKind::InvalidResponse
            }
            MiniMaxError::CredentialStorage => ProviderErrorKind::CredentialStorage,
        };
        ProviderError::new(kind, error.to_string())
    }
}

pub struct MiniMaxProvider {
    auth: ApiKeyStore,
    client: MiniMaxClient,
}

impl MiniMaxProvider {
    pub fn new() -> Result<Self, ProviderError> {
        Ok(Self {
            auth: ApiKeyStore::new_with_sources("minimax", ENVIRONMENT_NAMES, CONFIG_PATHS),
            client: MiniMaxClient::new().map_err(ProviderError::from)?,
        })
    }

    #[cfg(test)]
    fn with_dependencies(auth: ApiKeyStore, client: MiniMaxClient) -> Self {
        Self { auth, client }
    }

    fn refresh_snapshot(&self, api_key: &str) -> Result<ProviderSnapshot, ProviderError> {
        let response = required_response(self.client.fetch(api_key))?;
        let mapped = map_usage(&response.body)?;
        Ok(ProviderSnapshot {
            provider_id: "minimax".into(),
            plan: mapped.plan,
            quotas: mapped.quotas,
            value_metrics: Vec::new(),
            status_metrics: Vec::new(),
            notices: Vec::new(),
            usage: UsageHistory::default(),
            warnings: Vec::new(),
            refreshed_at: Utc::now(),
        })
    }
}

impl UsageProvider for MiniMaxProvider {
    fn definition(&self) -> ProviderDefinition {
        definition()
    }

    fn has_local_credentials(&self) -> bool {
        self.auth.load().is_ok_and(|key| key.is_some())
    }

    fn refresh(&self) -> Result<ProviderSnapshot, ProviderError> {
        let api_key = self
            .auth
            .load()
            .map_err(|_| ProviderError::from(MiniMaxError::CredentialStorage))?
            .ok_or_else(|| ProviderError::from(MiniMaxError::MissingKey))?;
        self.refresh_snapshot(api_key.as_str())
    }

    fn api_key(&self) -> Option<(&ApiKeyStore, ProviderError)> {
        Some((&self.auth, MiniMaxError::CredentialStorage.into()))
    }
}

fn required_response(
    response: Result<EndpointResponse, MiniMaxError>,
) -> Result<EndpointResponse, MiniMaxError> {
    let response = response?;
    if matches!(
        response.status,
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
    ) {
        return Err(MiniMaxError::InvalidKey);
    }
    if !response.status.is_success() {
        return Err(MiniMaxError::RequestFailed(response.status.as_u16()));
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::{
        models::ProviderErrorKind,
        providers::{
            api_key::{test_support::memory_store, ApiKeyStore},
            test_http, UsageProvider,
        },
    };

    use super::{client::MiniMaxClient, definition, MiniMaxProvider};

    fn auth(key: Option<&str>) -> ApiKeyStore {
        memory_store("minimax", "MINIMAX_API_KEY", key)
    }

    const REMAINS_BODY: &str = r#"{"model_remains":[{
        "start_time":1786060800000,"end_time":1786078800000,"remains_time":2185461,
        "current_interval_total_count":0,"current_interval_usage_count":0,"model_name":"general",
        "current_weekly_total_count":0,"current_weekly_usage_count":0,
        "weekly_start_time":1785715200000,"weekly_end_time":1786320000000,"weekly_remains_time":243385461,
        "current_interval_status":2,"current_interval_remaining_percent":0,
        "current_weekly_status":3,"current_weekly_remaining_percent":100}],
        "base_resp":{"status_code":0,"status_msg":"success"}}"#;

    #[test]
    fn refresh_maps_weekly_and_interval() {
        let url = test_http::serve_once(200, &[], REMAINS_BODY);
        let provider = MiniMaxProvider::with_dependencies(
            auth(Some("secret")),
            MiniMaxClient::for_test(&url, Duration::from_secs(1)),
        );

        let snapshot = provider.refresh().unwrap();
        assert_eq!(snapshot.provider_id, "minimax");
        assert_eq!(snapshot.plan.as_deref(), Some("Token Plan"));
        assert_eq!(
            snapshot
                .quotas
                .iter()
                .map(|quota| quota.id.as_str())
                .collect::<Vec<_>>(),
            ["session", "weekly"]
        );
        assert_eq!(snapshot.quotas[1].label, "Weekly (Unlimited)");
    }

    #[test]
    fn missing_invalid_and_rate_limited_keys_are_distinct() {
        let missing = MiniMaxProvider::with_dependencies(
            auth(None),
            MiniMaxClient::for_test(
                &test_http::serve_once(200, &[], REMAINS_BODY),
                Duration::from_secs(1),
            ),
        )
        .refresh()
        .unwrap_err();
        assert_eq!(missing.kind(), ProviderErrorKind::Authentication);

        for status in [401, 403] {
            let invalid = MiniMaxProvider::with_dependencies(
                auth(Some("bad-key")),
                MiniMaxClient::for_test(
                    &test_http::serve_once(status, &[], "{}"),
                    Duration::from_secs(1),
                ),
            )
            .refresh()
            .unwrap_err();
            assert_eq!(invalid.kind(), ProviderErrorKind::Authentication);
            assert!(!invalid.to_string().contains("bad-key"));
        }

        let rate_limited = MiniMaxProvider::with_dependencies(
            auth(Some("secret")),
            MiniMaxClient::for_test(
                &test_http::serve_once(429, &[], "{}"),
                Duration::from_secs(1),
            ),
        )
        .refresh()
        .unwrap_err();
        assert_eq!(rate_limited.kind(), ProviderErrorKind::RateLimited);
    }

    #[test]
    fn no_token_plan_is_a_permission_error() {
        let url = test_http::serve_once(
            200,
            &[],
            r#"{"base_resp":{"status_code":1001,"status_msg":"user has no token plan"}}"#,
        );
        let provider = MiniMaxProvider::with_dependencies(
            auth(Some("secret")),
            MiniMaxClient::for_test(&url, Duration::from_secs(1)),
        );
        let error = provider.refresh().unwrap_err();
        assert_eq!(error.kind(), ProviderErrorKind::Permission);
    }

    #[test]
    fn definition_exposes_expected_identity_and_metrics() {
        let definition = definition();
        assert_eq!(definition.id, "minimax");
        assert_eq!(definition.display_name, "MiniMax");
        assert_eq!(
            definition
                .links
                .iter()
                .map(|link| link.label.as_str())
                .collect::<Vec<_>>(),
            ["Dashboard", "API Keys"]
        );
    }
}
