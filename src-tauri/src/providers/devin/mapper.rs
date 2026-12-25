use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::models::{QuotaWindow, ValueMetric};
use crate::providers::json::{bool_value, millis_time, non_empty, number};

use super::DevinError;

pub(super) const DAY_PERIOD_SECONDS: u64 = 24 * 60 * 60;
pub(super) const WEEK_PERIOD_SECONDS: u64 = 7 * DAY_PERIOD_SECONDS;

#[derive(Debug, PartialEq)]
pub(super) struct DevinMappedUsage {
    pub plan: Option<String>,
    pub quotas: Vec<QuotaWindow>,
    pub value_metrics: Vec<ValueMetric>,
}

pub(super) fn map_user_status_response(body: &Value) -> Result<DevinMappedUsage, DevinError> {
    let user_status = body
        .get("userStatus")
        .and_then(Value::as_object)
        .ok_or(DevinError::InvalidResponse)?;
    map_user_status(user_status)
}

fn map_user_status(
    user_status: &serde_json::Map<String, Value>,
) -> Result<DevinMappedUsage, DevinError> {
    let plan_status = user_status.get("planStatus").and_then(Value::as_object);
    let plan_info = plan_status
        .and_then(|status| status.get("planInfo"))
        .and_then(Value::as_object);
    let plan = plan_info
        .and_then(|info| info.get("planName"))
        .and_then(Value::as_str)
        .and_then(non_empty)
        .unwrap_or_else(|| "Unknown".into());
    let hide_daily = plan_info
        .and_then(|info| info.get("hideDailyQuota"))
        .and_then(bool_value)
        == Some(true);

    let daily_reset = plan_status
        .and_then(|status| status.get("dailyQuotaResetAtUnix"))
        .and_then(unix_seconds);
    let weekly_reset = plan_status
        .and_then(|status| status.get("weeklyQuotaResetAtUnix"))
        .and_then(unix_seconds);
    let daily_remaining = remaining_percent(
        plan_status,
        "dailyQuotaRemainingPercent",
        "dailyQuotaResetAtUnix",
        hide_daily,
    );
    let weekly_remaining = remaining_percent(
        plan_status,
        "weeklyQuotaRemainingPercent",
        "weeklyQuotaResetAtUnix",
        hide_daily && daily_remaining.is_some(),
    );

    let mut quotas = Vec::new();
    if !hide_daily {
        if let Some(remaining) = daily_remaining {
            quotas.push(quota(
                "daily",
                "Daily",
                remaining,
                daily_reset,
                DAY_PERIOD_SECONDS,
            ));
        }
    }
    if let Some(remaining) = weekly_remaining {
        quotas.push(quota(
            "weekly",
            "Weekly",
            remaining,
            weekly_reset,
            WEEK_PERIOD_SECONDS,
        ));
    } else if hide_daily {
        if let Some(remaining) = daily_remaining {
            quotas.push(quota(
                "weekly",
                "Weekly",
                remaining,
                weekly_reset,
                WEEK_PERIOD_SECONDS,
            ));
        }
    }

    let balance = plan_status
        .and_then(|status| status.get("overageBalanceMicros"))
        .and_then(number)
        .map(|micros| micros.max(0.0) / 1_000_000.0);
    let value_metrics = balance
        .map(|balance| {
            vec![ValueMetric::dollars(
                "extraUsageBalance",
                "Extra Usage Balance",
                balance,
            )]
        })
        .unwrap_or_default();

    if quotas.is_empty() && value_metrics.is_empty() {
        return Err(DevinError::QuotaUnavailable);
    }
    Ok(DevinMappedUsage {
        plan: Some(plan),
        quotas,
        value_metrics,
    })
}

/// Reads a remaining percentage. Proto3 JSON may omit a zero value, so a missing
/// percentage next to a valid reset means the window is exhausted. A present but
/// unreadable percentage stays absent.
fn remaining_percent(
    plan_status: Option<&serde_json::Map<String, Value>>,
    percent_key: &str,
    reset_key: &str,
    ignore_omitted: bool,
) -> Option<f64> {
    let status = plan_status?;
    match status.get(percent_key) {
        Some(value) => number(value),
        None => (!ignore_omitted && status.get(reset_key).and_then(unix_seconds).is_some())
            .then_some(0.0),
    }
}

fn quota(
    id: &str,
    label: &str,
    remaining: f64,
    resets_at: Option<DateTime<Utc>>,
    period_seconds: u64,
) -> QuotaWindow {
    QuotaWindow::percent(
        id,
        label,
        (100.0 - remaining).clamp(0.0, 100.0),
        resets_at,
        period_seconds,
    )
}

fn unix_seconds(value: &Value) -> Option<DateTime<Utc>> {
    millis_time(number(value)? * 1_000.0)
}
