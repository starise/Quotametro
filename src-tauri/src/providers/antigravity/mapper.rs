use chrono::DateTime;
use serde_json::Value;

use crate::models::{QuotaFormat, QuotaWindow};
use crate::providers::json::number;

const BUCKETS: [(&str, &str, &str, u64); 4] = [
    ("gemini-5h", "geminiPro", "Session", 5 * 60 * 60),
    ("gemini-weekly", "geminiWeekly", "Weekly", 7 * 24 * 60 * 60),
    ("3p-5h", "claude", "Claude", 5 * 60 * 60),
    (
        "3p-weekly",
        "claudeWeekly",
        "Claude Weekly",
        7 * 24 * 60 * 60,
    ),
];

const ARGON_GROUP: &str = "Gemini 4 Argon";

pub fn parse_quota_summary(value: &Value) -> Option<Vec<QuotaWindow>> {
    let groups = value
        .pointer("/response/groups")
        .or_else(|| value.get("groups"))?
        .as_array()?;
    let mut found = std::collections::HashMap::new();
    for bucket in groups
        .iter()
        .filter(|group| !is_argon_group(group))
        .filter_map(|group| group.get("buckets").and_then(Value::as_array))
        .flatten()
    {
        if bucket.get("disabled").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let Some(id) = bucket
            .get("bucketId")
            .or_else(|| bucket.get("id"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        if !BUCKETS.iter().any(|spec| spec.0 == id) || found.contains_key(id) {
            continue;
        }
        let Some(fraction) = bucket
            .get("remainingFraction")
            .or_else(|| bucket.get("remaining_fraction"))
            .and_then(number)
        else {
            continue;
        };
        found.insert(id.to_owned(), (fraction, reset_time(bucket)));
    }
    let argon = argon_weekly(groups);
    let mut quotas: Vec<QuotaWindow> = BUCKETS
        .iter()
        .filter_map(|(bucket_id, quota_id, label, period_seconds)| {
            let (remaining, resets_at) = found.get(*bucket_id)?;
            Some(quota_window(
                quota_id,
                label,
                *remaining,
                *resets_at,
                *period_seconds,
            ))
        })
        .collect();
    if let Some(argon) = argon {
        let index = quotas
            .iter()
            .position(|quota| quota.id.starts_with("claude"))
            .unwrap_or(quotas.len());
        quotas.insert(index, argon);
    }
    (!quotas.is_empty()).then_some(quotas)
}

fn is_argon_group(group: &Value) -> bool {
    group
        .get("displayName")
        .or_else(|| group.get("display_name"))
        .or_else(|| group.get("name"))
        .and_then(Value::as_str)
        == Some(ARGON_GROUP)
}

/// Gemini 4 Argon reports its own weekly bucket. It maps only when that
/// bucket is unambiguous, enabled, and distinct from the shared pool IDs.
fn argon_weekly(groups: &[Value]) -> Option<QuotaWindow> {
    let mut weekly = groups
        .iter()
        .filter(|group| is_argon_group(group))
        .filter_map(|group| group.get("buckets").and_then(Value::as_array))
        .flatten()
        .filter(|bucket| bucket.get("window").and_then(Value::as_str) == Some("weekly"));
    let bucket = weekly.next().filter(|_| weekly.next().is_none())?;
    let id = bucket
        .get("bucketId")
        .or_else(|| bucket.get("id"))
        .and_then(Value::as_str)
        .and_then(trimmed)?;
    if BUCKETS.iter().any(|spec| spec.0 == id)
        || bucket.get("disabled").and_then(Value::as_bool) == Some(true)
    {
        return None;
    }
    let fraction = bucket
        .get("remainingFraction")
        .or_else(|| bucket.get("remaining_fraction"))
        .and_then(number)?;
    Some(quota_window(
        "argonWeekly",
        "Gemini 4 Weekly",
        fraction,
        reset_time(bucket),
        7 * 24 * 60 * 60,
    ))
}

fn reset_time(bucket: &Value) -> Option<chrono::DateTime<chrono::Utc>> {
    bucket
        .get("resetTime")
        .or_else(|| bucket.get("reset_time"))
        .and_then(Value::as_str)
        .and_then(|text| DateTime::parse_from_rfc3339(text).ok())
        .map(|date| date.to_utc())
}

fn quota_window(
    id: &str,
    label: &str,
    remaining: f64,
    resets_at: Option<chrono::DateTime<chrono::Utc>>,
    period_seconds: u64,
) -> QuotaWindow {
    QuotaWindow {
        id: id.into(),
        label: label.into(),
        used_percent: ((1.0 - remaining.clamp(0.0, 1.0)) * 100.0).round(),
        resets_at,
        period_seconds,
        format: QuotaFormat::Percent,
        used_value: None,
        limit_value: None,
        unit: None,
        estimated: false,
        source_note: None,
        currency: None,
    }
}

fn trimmed(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty()).then_some(value)
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::parse_quota_summary;

    #[test]
    fn maps_authoritative_pool_summary_in_fixed_order() {
        let value: Value = serde_json::from_str(include_str!("fixtures/quota_summary.json"))
            .expect("valid fixture");
        let quotas = parse_quota_summary(&value).unwrap();
        assert_eq!(quotas.len(), 2);
        assert_eq!(quotas[0].id, "geminiPro");
        assert_eq!(quotas[0].used_percent, 20.0);
        assert_eq!(quotas[1].id, "claudeWeekly");
    }

    #[test]
    fn maps_weekly_usage_from_the_cli_without_a_session_quota() {
        let data = json!({"groups": [{"buckets": [
            {"id": "gemini-5h", "remaining_fraction": 1.0, "disabled": true},
            {"id": "gemini-weekly", "remaining_fraction": 0.9675, "reset_time": "2026-11-29T18:11:19Z"},
            {"id": "3p-weekly", "remaining_fraction": 1.0}
        ]}]});
        let quotas = parse_quota_summary(&data).unwrap();
        assert_eq!(quotas.len(), 2);
        assert_eq!(quotas[0].id, "geminiWeekly");
        assert_eq!(quotas[0].used_percent, 3.0);
        assert_eq!(quotas[0].resets_at, "2026-11-29T18:11:19Z".parse().ok());
        assert_eq!(quotas[1].id, "claudeWeekly");
        assert_eq!(quotas[1].used_percent, 0.0);
    }

    #[test]
    fn summaries_without_usable_buckets_are_no_data() {
        for data in [
            json!({"response": {"groups": []}}),
            json!({"groups": [{"buckets": [
                {"bucketId": "gemini-5h", "remainingFraction": 1.0, "disabled": true}
            ]}]}),
            json!({"groups": [{"buckets": [
                {"bucketId": "unknown", "remainingFraction": 0.5}
            ]}]}),
        ] {
            assert!(parse_quota_summary(&data).is_none(), "{data}");
        }
    }

    #[test]
    fn maps_the_separate_argon_weekly_limit_before_claude() {
        let data = json!({"response": {"groups": [
            {"displayName": "Gemini 4 Argon", "buckets": [
                {"bucketId": "argon-weekly", "window": "weekly", "remainingFraction": 0.75,
                 "resetTime": "2026-11-29T18:11:19Z"}
            ]},
            {"displayName": "Shared", "buckets": [
                {"bucketId": "gemini-5h", "remainingFraction": 0.8},
                {"bucketId": "3p-5h", "remainingFraction": 0.5}
            ]}
        ]}});
        let quotas = parse_quota_summary(&data).unwrap();
        assert_eq!(
            quotas.iter().map(|q| q.id.as_str()).collect::<Vec<_>>(),
            ["geminiPro", "argonWeekly", "claude"]
        );
        assert_eq!(quotas[1].label, "Gemini 4 Weekly");
        assert_eq!(quotas[1].used_percent, 25.0);
        assert_eq!(quotas[1].period_seconds, 7 * 24 * 60 * 60);
        assert_eq!(quotas[1].resets_at, "2026-11-29T18:11:19Z".parse().ok());
    }

    #[test]
    fn recognizes_the_argon_group_by_the_cli_group_name() {
        let data = json!({"groups": [{"name": "Gemini 4 Argon", "buckets": [
            {"id": "argon-weekly", "window": "weekly", "remaining_fraction": 0.5}
        ]}]});
        assert_eq!(parse_quota_summary(&data).unwrap()[0].id, "argonWeekly");
    }

    #[test]
    fn argon_alone_is_a_summary_and_ambiguous_or_disabled_argon_is_dropped() {
        let argon = |buckets: Value| json!({"groups": [{"displayName": "Gemini 4 Argon", "buckets": buckets}]});
        let quotas = parse_quota_summary(&argon(json!([
            {"bucketId": "argon-weekly", "window": "weekly", "remainingFraction": 0.0}
        ])))
        .unwrap();
        assert_eq!(quotas[0].used_percent, 100.0);

        for buckets in [
            json!([{"bucketId": "argon-weekly", "window": "weekly", "remainingFraction": 1.0, "disabled": true}]),
            json!([{"bucketId": "argon-5h", "window": "5h", "remainingFraction": 1.0}]),
            json!([
                {"bucketId": "a", "window": "weekly", "remainingFraction": 1.0},
                {"bucketId": "b", "window": "weekly", "remainingFraction": 0.5}
            ]),
            json!([{"bucketId": "gemini-weekly", "window": "weekly", "remainingFraction": 1.0}]),
        ] {
            assert!(parse_quota_summary(&argon(buckets)).is_none());
        }
    }
}
