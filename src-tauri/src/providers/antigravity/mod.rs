mod cli;
mod local_usage;
mod mapper;

use std::{fs, io::ErrorKind, path::Path, sync::Arc};

use chrono::{DateTime, Utc};
use thiserror::Error;

use crate::models::{
    MetricDefinition, MetricSection, ProviderDefinition, ProviderErrorKind, ProviderNotice,
    ProviderNoticeTone, ProviderSnapshot, QuotaWindow, UsageHistory, UsagePeriodSelection,
};
use crate::{
    pricing::{ModelPricing, PricingStore},
    providers::{log_usage::scan_or_cached_usage, CacheIdentity, ProviderError},
    storage::Storage,
};

pub(crate) fn definition() -> ProviderDefinition {
    ProviderDefinition {
        id: "antigravity".into(),
        display_name: "Antigravity".into(),
        short_name: "A".into(),
        fallback_enabled: false,
        local_usage_source_note: Some(local_usage::SOURCE_NOTE.into()),
        links: vec![],
        metrics: vec![
            MetricDefinition::quota(
                "antigravity.geminiPro",
                "Session",
                "geminiPro",
                true,
                true,
                MetricSection::AlwaysVisible,
                true,
                "S",
            ),
            MetricDefinition::quota(
                "antigravity.geminiWeekly",
                "Weekly",
                "geminiWeekly",
                false,
                true,
                MetricSection::AlwaysVisible,
                true,
                "W",
            ),
            MetricDefinition::quota(
                "antigravity.argonWeekly",
                "Gemini 4 Weekly",
                "argonWeekly",
                false,
                true,
                MetricSection::OnDemand,
                false,
                "G4",
            ),
            MetricDefinition::quota(
                "antigravity.claude",
                "Claude",
                "claude",
                true,
                true,
                MetricSection::OnDemand,
                false,
                "C",
            ),
            MetricDefinition::quota(
                "antigravity.claudeWeekly",
                "Claude Weekly",
                "claudeWeekly",
                false,
                true,
                MetricSection::OnDemand,
                false,
                "CW",
            ),
            MetricDefinition::trend("antigravity.trend"),
            MetricDefinition::usage(
                "antigravity.today",
                "Today",
                UsagePeriodSelection::Today,
                MetricSection::OnDemand,
                "T",
            ),
            MetricDefinition::usage(
                "antigravity.yesterday",
                "Yesterday",
                UsagePeriodSelection::Yesterday,
                MetricSection::OnDemand,
                "Y",
            ),
            MetricDefinition::usage(
                "antigravity.last30",
                "Last 30 Days",
                UsagePeriodSelection::Last30Days,
                MetricSection::OnDemand,
                "M",
            ),
        ],
    }
}

#[derive(Debug, Error)]
pub enum AntigravityError {
    #[error(
        "Antigravity quotas could not be read. Check that `agy` is signed in, then try again."
    )]
    Unavailable,
}

pub struct AntigravityProvider {
    storage: Arc<Storage>,
    pricing: Arc<PricingStore>,
}

impl AntigravityProvider {
    pub fn new(
        legacy_token_cache: &Path,
        storage: Arc<Storage>,
        pricing: Arc<PricingStore>,
    ) -> Self {
        remove_legacy_token_cache(legacy_token_cache);
        Self { storage, pricing }
    }

    fn refresh_with(
        &self,
        cli_result: Option<Result<Vec<QuotaWindow>, AntigravityError>>,
        scan: impl FnOnce(
            DateTime<Utc>,
            &ModelPricing,
            &mut Vec<String>,
        ) -> Result<UsageHistory, local_usage::Unavailable>,
    ) -> Result<ProviderSnapshot, ProviderError> {
        // A missing CLI is not an error, so that local usage history still shows.
        let (quotas, notices) = match cli_result {
            Some(Ok(quotas)) => (quotas, Vec::new()),
            Some(Err(error)) => {
                return Err(ProviderError::from_display(
                    ProviderErrorKind::Network,
                    error,
                ))
            }
            None => (Vec::new(), vec![cli_required_notice()]),
        };
        let mut snapshot = ProviderSnapshot {
            provider_id: "antigravity".into(),
            plan: None,
            quotas,
            value_metrics: Vec::new(),
            status_metrics: Vec::new(),
            notices,
            usage: UsageHistory::default(),
            warnings: Vec::new(),
            refreshed_at: Utc::now(),
        };
        let pricing = self.pricing.current();
        let mut scan_warnings = Vec::new();
        snapshot.usage = scan_or_cached_usage(
            &self.storage,
            "antigravity",
            CacheIdentity::Unscoped,
            "Antigravity",
            || scan(snapshot.refreshed_at, &pricing, &mut scan_warnings),
            &mut snapshot.warnings,
        );
        snapshot.warnings.extend(scan_warnings);
        Ok(snapshot)
    }
}

/// Earlier releases cached a Google access token in this file.
fn remove_legacy_token_cache(path: &Path) {
    if let Err(error) = fs::remove_file(path) {
        if error.kind() != ErrorKind::NotFound {
            crate::app_warn!(
                "auth:antigravity",
                "the old access token cache could not be deleted"
            );
        }
    }
}

fn cli_required_notice() -> ProviderNotice {
    ProviderNotice {
        id: "cliRequired".into(),
        title: "Quotas need the Antigravity CLI".into(),
        message: "Install or update `agy` to 1.1.11 or later, then refresh.".into(),
        tone: ProviderNoticeTone::Warning,
    }
}

impl crate::providers::UsageProvider for AntigravityProvider {
    fn definition(&self) -> ProviderDefinition {
        definition()
    }

    fn has_local_credentials(&self) -> bool {
        cli::find_binary().is_some() || local_usage::has_conversations()
    }

    fn refresh(&self) -> Result<ProviderSnapshot, ProviderError> {
        self.refresh_with(cli::fetch_quotas(), local_usage::scan)
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path, sync::Arc};

    use serde_json::json;

    use crate::{
        models::{ProviderErrorKind, UsageHistory, UsagePeriod},
        pricing::PricingStore,
        storage::Storage,
    };

    use super::{mapper::parse_quota_summary, AntigravityError, AntigravityProvider};

    fn provider_at(directory: &Path) -> AntigravityProvider {
        AntigravityProvider::new(
            &directory.join("auth.json"),
            Arc::new(Storage::open(&directory.join("quotametro.db")).unwrap()),
            Arc::new(PricingStore::new(directory.join("pricing")).unwrap()),
        )
    }

    fn history() -> UsageHistory {
        UsageHistory {
            today: Some(UsagePeriod {
                tokens: 42,
                estimated_cost_usd: None,
                cost_estimated: true,
                estimate_complete: false,
                model_breakdown: None,
                unknown_models: Vec::new(),
            }),
            ..UsageHistory::default()
        }
    }

    #[test]
    fn refresh_takes_its_quotas_from_the_cli_report() {
        let directory = tempfile::tempdir().unwrap();
        let quotas = parse_quota_summary(&json!({"groups": [{"buckets": [
            {"id": "gemini-weekly", "remaining_fraction": 0.5}
        ]}]}))
        .unwrap();

        let snapshot = provider_at(directory.path())
            .refresh_with(Some(Ok(quotas.clone())), |_, _, _| Ok(history()))
            .unwrap();

        assert_eq!(snapshot.quotas, quotas);
        assert!(snapshot.notices.is_empty());
        assert_eq!(snapshot.usage, history());
    }

    #[test]
    fn a_missing_cli_shows_a_notice_and_keeps_token_history() {
        let directory = tempfile::tempdir().unwrap();

        let snapshot = provider_at(directory.path())
            .refresh_with(None, |_, _, _| Ok(history()))
            .unwrap();

        assert!(snapshot.quotas.is_empty());
        assert_eq!(snapshot.notices.len(), 1);
        assert!(snapshot.notices[0].message.contains("1.1.11"));
        assert_eq!(snapshot.usage, history());
    }

    #[test]
    fn a_failed_cli_report_is_an_error() {
        let directory = tempfile::tempdir().unwrap();

        let error = provider_at(directory.path())
            .refresh_with(Some(Err(AntigravityError::Unavailable)), |_, _, _| {
                Ok(history())
            })
            .unwrap_err();

        assert_eq!(error.kind(), ProviderErrorKind::Network);
    }

    #[test]
    fn startup_deletes_the_old_access_token_cache() {
        let directory = tempfile::tempdir().unwrap();
        let cache = directory.path().join("auth.json");
        fs::write(&cache, br#"{"accessToken":"old"}"#).unwrap();

        provider_at(directory.path());
        assert!(!cache.exists());

        // Later launches find nothing to delete.
        provider_at(directory.path());
    }
}
