use std::{collections::HashMap, path::Path};

use chrono::{DateTime, Local, Utc};

use crate::{
    models::UsageHistory, pricing::ModelPricing, providers::daily_usage::DailyUsageAccumulator,
};

use super::{
    database::{has_hosted_usage, read_database, DatabaseRead},
    paths::OpenCodePaths,
    record::{CostProvenance, UsageRecord},
    OpenCodeError,
};

const SCAN_DAYS: i64 = 33;
pub(crate) const USAGE_SOURCE_NOTE: &str =
    "From your OpenCode local database; missing costs use catalog estimates";

#[derive(Debug, Clone)]
pub(crate) struct OpenCodeUsageScanner {
    paths: OpenCodePaths,
}

impl OpenCodeUsageScanner {
    pub(crate) fn new(paths: OpenCodePaths) -> Self {
        Self { paths }
    }

    pub(crate) fn scan(
        &self,
        now: DateTime<Utc>,
        pricing: &ModelPricing,
    ) -> Result<Option<UsageHistory>, OpenCodeError> {
        match self.paths.database_file()? {
            Some(path) => scan_database(&path, now, pricing),
            None => Ok(None),
        }
    }

    pub(crate) fn has_hosted_usage(&self) -> bool {
        let path = match self.paths.database_file() {
            Ok(path) => path,
            Err(_) => {
                crate::app_warn!(
                    "plugin:opencode",
                    "usage probe could not enumerate the local data directory"
                );
                return true;
            }
        };
        path.is_some_and(|path| match has_hosted_usage(&path) {
            Ok(found) => found,
            Err(()) => {
                crate::app_warn!(
                    "plugin:opencode",
                    "usage probe could not read the local database"
                );
                false
            }
        })
    }
}

pub(crate) fn scan_database(
    path: &Path,
    now: DateTime<Utc>,
    pricing: &ModelPricing,
) -> Result<Option<UsageHistory>, OpenCodeError> {
    let cutoff_ms = (now - chrono::Duration::days(SCAN_DAYS)).timestamp_millis();
    match read_database(path, cutoff_ms, pricing) {
        Ok(DatabaseRead::Missing) => Ok(None),
        Ok(DatabaseRead::Usable(records)) => {
            Ok(Some(aggregate_history(&deduplicate(records), now)))
        }
        Err(()) => Err(OpenCodeError::DatabaseUnreadable),
    }
}

fn deduplicate(records: Vec<UsageRecord>) -> Vec<UsageRecord> {
    let mut deduplicated = HashMap::<(String, String), UsageRecord>::new();
    for candidate in records {
        match deduplicated.entry(candidate.key.clone()) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(candidate);
            }
            std::collections::hash_map::Entry::Occupied(mut entry) => {
                if better_record(&candidate, entry.get()) {
                    entry.insert(candidate);
                }
            }
        }
    }
    let mut records = deduplicated.into_values().collect::<Vec<_>>();
    records.sort_by(|left, right| {
        left.timestamp
            .cmp(&right.timestamp)
            .then_with(|| left.key.cmp(&right.key))
    });
    records
}

fn better_record(candidate: &UsageRecord, current: &UsageRecord) -> bool {
    let quality = |record: &UsageRecord| {
        (
            record.cost.is_some() && !record.incomplete_cost,
            record.cost.is_some(),
            record.tokens,
            record.cost_provenance == CostProvenance::Exact,
        )
    };
    quality(candidate) > quality(current)
        || (quality(candidate) == quality(current)
            && candidate.cost.unwrap_or_default() > current.cost.unwrap_or_default())
}

fn aggregate_history(records: &[UsageRecord], now: DateTime<Utc>) -> UsageHistory {
    let today = now.with_timezone(&Local).date_naive();
    let since = today
        .checked_sub_days(crate::policy::USAGE_HISTORY_LOOKBACK)
        .unwrap_or(today);
    let mut accumulator = DailyUsageAccumulator::default();
    for record in records {
        if record.timestamp > now {
            continue;
        }
        let date = record.timestamp.with_timezone(&Local).date_naive();
        if date < since {
            continue;
        }
        if let Some(cost) = record.cost {
            match record.cost_provenance {
                CostProvenance::Exact => {
                    accumulator.add_exact(date, record.tokens, cost, &record.model)
                }
                CostProvenance::Estimated => {
                    accumulator.add(date, record.tokens, cost, &record.model)
                }
            }
        }
        if record.cost.is_none() && record.tokens > 0 {
            accumulator.add_unpriced(date, record.tokens, &record.model);
        } else if record.incomplete_cost {
            accumulator.mark_incomplete(date, &record.model);
        }
    }
    accumulator.build(now, USAGE_SOURCE_NOTE)
}

#[cfg(test)]
mod unit_tests {
    use chrono::{TimeZone, Utc};

    use super::{aggregate_history, deduplicate};
    use crate::providers::opencode::record::{CostProvenance, UsageRecord};

    fn record(tokens: u64, cost: Option<f64>, exact: bool) -> UsageRecord {
        UsageRecord {
            key: ("session".into(), "message".into()),
            timestamp: Utc.with_ymd_and_hms(2026, 7, 18, 10, 0, 0).unwrap(),
            model: "model".into(),
            tokens,
            cost,
            cost_provenance: if exact {
                CostProvenance::Exact
            } else {
                CostProvenance::Estimated
            },
            incomplete_cost: cost.is_none(),
        }
    }

    #[test]
    fn duplicate_messages_choose_the_most_complete_deterministically() {
        let records = deduplicate(vec![
            record(100, Some(1.0), false),
            record(200, Some(2.0), true),
            record(300, None, false),
        ]);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].tokens, 200);
        assert_eq!(records[0].cost, Some(2.0));
        assert_eq!(records[0].cost_provenance, CostProvenance::Exact);
    }

    #[test]
    fn exact_and_estimated_costs_keep_their_period_provenance() {
        let now = Utc.with_ymd_and_hms(2026, 7, 18, 12, 0, 0).unwrap();
        let exact = aggregate_history(&[record(100, Some(1.0), true)], now);
        assert!(!exact.today.unwrap().cost_estimated);

        let estimated = aggregate_history(&[record(100, Some(1.0), false)], now);
        assert!(estimated.today.unwrap().cost_estimated);
    }
}
