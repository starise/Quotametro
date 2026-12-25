//! Builders and helpers shared by the backend tests.

use std::{io, path::Path};

use chrono::Utc;

use crate::models::{
    MetricDefinition, MetricSection, ProviderDefinition, ProviderSnapshot, UsageHistory,
};

/// A successful refresh that returned no data.
pub fn empty_snapshot(provider_id: &str) -> ProviderSnapshot {
    ProviderSnapshot {
        provider_id: provider_id.into(),
        plan: None,
        quotas: Vec::new(),
        value_metrics: Vec::new(),
        status_metrics: Vec::new(),
        notices: Vec::new(),
        usage: UsageHistory::default(),
        warnings: Vec::new(),
        refreshed_at: Utc::now(),
    }
}

/// A fallback-enabled provider without links, named after its id.
pub fn definition(id: &str, metrics: Vec<MetricDefinition>) -> ProviderDefinition {
    ProviderDefinition {
        id: id.into(),
        display_name: id.into(),
        short_name: id.into(),
        fallback_enabled: true,
        local_usage_source_note: None,
        links: Vec::new(),
        metrics,
    }
}

/// The pinned, always visible `<provider>.session` Quota metric.
pub fn session_metric(provider_id: &str) -> MetricDefinition {
    MetricDefinition::quota(
        &format!("{provider_id}.session"),
        "Session",
        "session",
        true,
        true,
        MetricSection::AlwaysVisible,
        true,
        "S",
    )
}

#[cfg(unix)]
pub fn create_directory_symlink(target: &Path, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
pub fn create_directory_symlink(target: &Path, link: &Path) -> io::Result<()> {
    std::os::windows::fs::symlink_dir(target, link)
}
