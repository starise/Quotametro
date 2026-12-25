use std::{
    fs::{self, Metadata},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use chrono::{DateTime, Local, NaiveDate, TimeZone, Utc};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use walkdir::WalkDir;

use crate::{
    models::UsageHistory,
    storage::{Storage, StorageError},
};

/// Cross-platform metadata key for one local log file. Nanosecond precision avoids stale cache hits
/// when sync tools or fast writers replace a same-sized file more than once inside one millisecond.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogFileFingerprint {
    pub size: u64,
    pub modified_nanos: i64,
}

impl LogFileFingerprint {
    pub fn from_metadata(metadata: &Metadata) -> Option<Self> {
        Some(Self {
            size: metadata.len(),
            modified_nanos: system_time_nanos(metadata.modified().ok()?),
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LogCacheError {
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error("parsed local log events could not be cached")]
    Encode(#[from] serde_json::Error),
}

#[derive(Deserialize)]
struct CachedLogEvents<T> {
    schema_version: u8,
    events: Vec<T>,
}

#[derive(Serialize)]
struct CachedLogEventsRef<'a, T> {
    schema_version: u8,
    events: &'a [T],
}

pub struct LogWindow<T> {
    pub since: NaiveDate,
    pub timestamp: fn(&T) -> DateTime<Utc>,
}

/// Every `.jsonl` file under `root`, sorted. The root may be a link; links below it are not followed.
pub fn jsonl_files(root: &Path) -> Vec<PathBuf> {
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut paths = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str()) == Some("jsonl")
        })
        .map(walkdir::DirEntry::into_path)
        .collect::<Vec<_>>();
    paths.sort();
    paths
}

/// Loads the events of every file that fall inside the window, then drops the cache rows of files
/// no longer in `paths`.
pub fn scan_logs<T>(
    storage: &Storage,
    provider_id: &str,
    paths: Vec<PathBuf>,
    schema_version: u8,
    window: Option<&LogWindow<T>>,
    parse: fn(&str) -> Vec<T>,
) -> Result<Vec<T>, LogCacheError>
where
    T: Serialize + DeserializeOwned,
{
    let mut events = Vec::new();
    for path in &paths {
        let Some(parsed) =
            load_or_parse_log(storage, provider_id, path, schema_version, window, parse)?
        else {
            continue;
        };
        events.extend(parsed.into_iter().filter(|event| {
            window.is_none_or(|window| {
                (window.timestamp)(event).with_timezone(&Local).date_naive() >= window.since
            })
        }));
    }
    storage.prune_log_events(provider_id, &paths.into_iter().collect())?;
    Ok(events)
}

/// Loads one parsed log file from the persistent cache or refreshes it from disk. An unreadable file
/// is deliberately not an error for the whole provider and never becomes a cached empty result; its
/// stale cache row is removed so a later refresh retries the source file.
pub fn load_or_parse_log<T>(
    storage: &Storage,
    provider_id: &str,
    path: &Path,
    schema_version: u8,
    window: Option<&LogWindow<T>>,
    parse: impl FnOnce(&str) -> Vec<T>,
) -> Result<Option<Vec<T>>, LogCacheError>
where
    T: Serialize + DeserializeOwned,
{
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                crate::logging::local_usage_file_recovered(provider_id, path);
            } else {
                crate::logging::local_usage_file_failed(provider_id, path);
            }
            storage.remove_log_events(provider_id, path)?;
            return Ok(None);
        }
    };
    let Some(fingerprint) = LogFileFingerprint::from_metadata(&metadata) else {
        crate::logging::local_usage_file_failed(provider_id, path);
        storage.remove_log_events(provider_id, path)?;
        return Ok(None);
    };
    let cutoff = window.and_then(|window| {
        let midnight = window.since.and_hms_opt(0, 0, 0)?;
        let since = Local.from_local_datetime(&midnight).earliest()?;
        Some((schema_version, since.timestamp()))
    });
    let save_events = |events: &[T], json: &str| {
        let event_index = window.map(|window| {
            let latest = events
                .iter()
                .map(|event| (window.timestamp)(event).timestamp())
                .max();
            (schema_version, latest)
        });
        storage.save_log_events(
            provider_id,
            path,
            fingerprint.size,
            fingerprint.modified_nanos,
            json,
            event_index,
        )
    };
    if let Some(entry) = storage.load_log_events(
        provider_id,
        path,
        fingerprint.size,
        fingerprint.modified_nanos,
        cutoff,
    )? {
        let Some(json) = entry.events_json else {
            crate::logging::local_usage_file_recovered(provider_id, path);
            return Ok(Some(Vec::new()));
        };
        if let Ok(cached) = serde_json::from_str::<CachedLogEvents<T>>(&json) {
            if cached.schema_version == schema_version {
                if window.is_some() && entry.indexed_version != Some(schema_version) {
                    save_events(&cached.events, &json)?;
                }
                crate::logging::local_usage_file_recovered(provider_id, path);
                crate::app_debug!("cache", "local usage cache hit for {provider_id}");
                return Ok(Some(cached.events));
            }
        }
    }

    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(_) => {
            crate::logging::local_usage_file_failed(provider_id, path);
            storage.remove_log_events(provider_id, path)?;
            return Ok(None);
        }
    };
    crate::logging::local_usage_file_recovered(provider_id, path);
    crate::app_debug!("cache", "local usage cache miss for {provider_id}");
    // A partially written multi-byte character only breaks its own line, which the parsers skip.
    let events = parse(&String::from_utf8_lossy(&bytes));
    let json = serde_json::to_string(&CachedLogEventsRef {
        schema_version,
        events: &events,
    })?;
    save_events(&events, &json)?;
    Ok(Some(events))
}

/// Keeps provider quotas usable when supplementary local history cannot be refreshed. A prior
/// persisted history is reused when available; otherwise the provider still returns its live data
/// with an explicit warning instead of failing the entire refresh.
pub fn scan_or_cached_usage<E>(
    storage: &Storage,
    provider_id: &str,
    identity: super::CacheIdentity<'_>,
    provider_name: &str,
    scan: impl FnOnce() -> Result<UsageHistory, E>,
    warnings: &mut Vec<String>,
) -> UsageHistory {
    match scan() {
        Ok(usage) => usage,
        Err(_) => {
            let tag = format!("plugin:{provider_id}");
            crate::app_warn!(
                &tag,
                "local usage history could not be refreshed; keeping live provider data"
            );
            warnings.push(format!(
                "Local {provider_name} usage history could not be refreshed; cached history is shown when available."
            ));
            storage
                .load_snapshot_for_identity(provider_id, identity)
                .ok()
                .flatten()
                .map(|snapshot| snapshot.usage)
                .unwrap_or_default()
        }
    }
}

fn system_time_nanos(value: SystemTime) -> i64 {
    let (duration, sign) = match value.duration_since(UNIX_EPOCH) {
        Ok(duration) => (duration, 1),
        Err(error) => (error.duration(), -1),
    };
    (duration.as_secs() as i64)
        .saturating_mul(1_000_000_000)
        .saturating_add(i64::from(duration.subsec_nanos()))
        * sign
}

/// Parses the timestamp variants emitted by provider CLIs on different operating systems and sync
/// paths. Calendar bucketing remains device-local after this returns a single absolute UTC instant.
pub fn parse_log_timestamp(raw: &str) -> Option<DateTime<Utc>> {
    let mut value = raw.trim().to_owned();
    if value.is_empty() {
        return None;
    }
    if value.ends_with(" UTC") {
        value.truncate(value.len() - 4);
        value.push('Z');
    }
    if value.as_bytes().get(10) == Some(&b' ') {
        value.replace_range(10..11, "T");
    }
    normalize_fraction(&mut value);
    if value.len() >= 19 && !has_timezone(&value) {
        value.push('Z');
    }
    DateTime::parse_from_rfc3339(&value)
        .ok()
        .map(|timestamp| timestamp.to_utc())
}

fn normalize_fraction(value: &mut String) {
    if value.as_bytes().get(19) != Some(&b'.') {
        return;
    }
    let fraction_end = value[20..]
        .find(['Z', '+', '-'])
        .map(|index| index + 20)
        .unwrap_or(value.len());
    if fraction_end == 20
        || !value.as_bytes()[20..fraction_end]
            .iter()
            .all(u8::is_ascii_digit)
    {
        return;
    }
    let digits = fraction_end - 20;
    if digits > 3 {
        value.replace_range(23..fraction_end, "");
    } else if digits < 3 {
        value.insert_str(fraction_end, &"0".repeat(3 - digits));
    }
}

fn has_timezone(value: &str) -> bool {
    let suffix = value.get(19..).unwrap_or_default();
    suffix.ends_with('Z') || suffix.rfind(['+', '-']).is_some()
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::collections::HashMap;

    use chrono::{DateTime, Local, TimeZone, Utc};

    use crate::pricing::{ModelPricing, ModelRates, PricingCatalog, PricingSupplement};

    /// The first instant of the oldest day in the lookback window, and one second before it.
    pub(crate) fn lookback_edges(now: DateTime<Utc>) -> (DateTime<Utc>, DateTime<Utc>) {
        let midnight = now
            .with_timezone(&Local)
            .date_naive()
            .checked_sub_days(crate::policy::USAGE_HISTORY_LOOKBACK)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let first = Local.from_local_datetime(&midnight).earliest().unwrap();
        (
            first.to_utc(),
            first.to_utc() - chrono::Duration::seconds(1),
        )
    }

    /// One dollar per input token and two per output token, so expected costs are exact.
    pub(crate) fn exact_pricing(models: &[&str]) -> ModelPricing {
        ModelPricing::new(
            PricingSupplement::default(),
            PricingCatalog {
                entries: models
                    .iter()
                    .map(|model| ((*model).into(), ModelRates::new(1_000_000.0, 2_000_000.0)))
                    .collect::<HashMap<_, _>>(),
                retrieved_at: None,
            },
            PricingCatalog::default(),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, fs};

    use chrono::{TimeZone, Utc};
    use tempfile::tempdir;

    use super::{
        jsonl_files, load_or_parse_log, parse_log_timestamp, scan_logs, scan_or_cached_usage,
        LogFileFingerprint, LogWindow,
    };
    use crate::{
        models::{DailyUsage, ProviderSnapshot, UsageHistory},
        storage::Storage,
    };

    fn cached_usage() -> UsageHistory {
        UsageHistory {
            daily: vec![DailyUsage {
                date: "2026-07-18".into(),
                tokens: 42,
                estimated_cost_usd: Some(0.5),
                estimate_complete: true,
            }],
            ..UsageHistory::default()
        }
    }

    fn codex_snapshot(usage: UsageHistory) -> ProviderSnapshot {
        ProviderSnapshot {
            provider_id: "codex".into(),
            plan: None,
            quotas: Vec::new(),
            value_metrics: Vec::new(),
            status_metrics: Vec::new(),
            notices: Vec::new(),
            usage,
            warnings: Vec::new(),
            refreshed_at: Utc::now(),
        }
    }

    #[test]
    fn timestamp_variants_resolve_to_the_same_absolute_instant() {
        let expected = Utc.with_ymd_and_hms(2026, 7, 15, 9, 30, 45).unwrap()
            + chrono::Duration::milliseconds(123);
        for value in [
            "2026-07-15T09:30:45.123Z",
            " 2026-07-15 09:30:45.123456 UTC ",
            "2026-07-15T09:30:45.123",
            "2026-07-15T12:30:45.123+03:00",
            "2026-07-15T02:30:45.123-07:00",
        ] {
            assert_eq!(parse_log_timestamp(value), Some(expected), "value: {value}");
        }
    }

    #[test]
    fn timestamp_parser_rejects_non_timestamp_text() {
        assert_eq!(parse_log_timestamp(""), None);
        assert_eq!(parse_log_timestamp("tomorrow"), None);
    }

    #[test]
    fn unchanged_files_reuse_cache_and_schema_changes_reparse() {
        let directory = tempdir().unwrap();
        let storage = Storage::open(&directory.path().join("quotametro.db")).unwrap();
        let path = directory.path().join("session.jsonl");
        fs::write(&path, "first").unwrap();
        let parses = Cell::new(0);
        let parse = |content: &str| {
            parses.set(parses.get() + 1);
            vec![content.to_owned()]
        };

        assert_eq!(
            load_or_parse_log(&storage, "test", &path, 1, None, parse).unwrap(),
            Some(vec!["first".to_owned()])
        );
        assert_eq!(
            load_or_parse_log(&storage, "test", &path, 1, None, parse).unwrap(),
            Some(vec!["first".to_owned()])
        );
        assert_eq!(parses.get(), 1);
        load_or_parse_log(&storage, "test", &path, 2, None, parse).unwrap();
        assert_eq!(parses.get(), 2);
    }

    #[test]
    fn skips_old_cached_events_only_for_the_matching_parser_version() {
        let directory = tempdir().unwrap();
        let storage = Storage::open(&directory.path().join("quotametro.db")).unwrap();
        let path = directory.path().join("session.jsonl");
        fs::write(&path, "2026-10-01T12:00:00Z").unwrap();
        let window = |date| LogWindow {
            since: chrono::NaiveDate::from_ymd_opt(2026, 10, date).unwrap(),
            timestamp: |event: &chrono::DateTime<Utc>| *event,
        };
        let parse = |content: &str| vec![parse_log_timestamp(content).unwrap()];
        // An existing cache entry without an index is indexed on its first dated lookup.
        load_or_parse_log(&storage, "test", &path, 1, None, parse).unwrap();
        load_or_parse_log(&storage, "test", &path, 1, Some(&window(5)), parse).unwrap();

        let aged = load_or_parse_log(&storage, "test", &path, 1, Some(&window(5)), |_| {
            panic!("an unchanged file must not be reparsed")
        })
        .unwrap();
        assert_eq!(aged, Some(Vec::new()));
        let changed_parser = load_or_parse_log(&storage, "test", &path, 2, Some(&window(5)), parse)
            .unwrap()
            .unwrap();
        assert_eq!(changed_parser, parse("2026-10-01T12:00:00Z"));
    }

    #[test]
    fn scan_skips_unreadable_files_and_prunes_files_that_are_gone() {
        let directory = tempdir().unwrap();
        let storage = Storage::open(&directory.path().join("quotametro.db")).unwrap();
        let logs = directory.path().join("logs");
        fs::create_dir_all(logs.join("nested")).unwrap();
        fs::write(logs.join("nested/b.jsonl"), "b").unwrap();
        fs::write(logs.join("a.jsonl"), "a").unwrap();
        fs::write(logs.join("notes.txt"), "ignored").unwrap();
        let parse = |content: &str| vec![content.to_owned()];
        let paths = jsonl_files(&logs);

        let mut listed = paths.clone();
        listed.insert(1, logs.join("missing.jsonl"));
        assert_eq!(
            scan_logs(&storage, "test", listed, 1, None, parse).unwrap(),
            ["a", "b"]
        );

        let fingerprint =
            LogFileFingerprint::from_metadata(&fs::metadata(&paths[0]).unwrap()).unwrap();
        let cached = || {
            storage
                .load_log_events(
                    "test",
                    &paths[0],
                    fingerprint.size,
                    fingerprint.modified_nanos,
                    None,
                )
                .unwrap()
        };
        assert!(cached().is_some());
        scan_logs(&storage, "test", vec![paths[1].clone()], 1, None, parse).unwrap();
        assert!(cached().is_none());
    }

    #[test]
    fn unreadable_file_removes_stale_cache_and_retries_later() {
        let directory = tempdir().unwrap();
        let storage = Storage::open(&directory.path().join("quotametro.db")).unwrap();
        let path = directory.path().join("session.jsonl");
        fs::create_dir(&path).unwrap();
        let metadata = fs::metadata(&path).unwrap();
        let fingerprint = LogFileFingerprint::from_metadata(&metadata).unwrap();
        storage
            .save_log_events(
                "test",
                &path,
                fingerprint.size,
                fingerprint.modified_nanos.saturating_sub(1),
                r#"{"schema_version":1,"events":["stale"]}"#,
                None,
            )
            .unwrap();

        assert_eq!(
            load_or_parse_log::<String>(&storage, "test", &path, 1, None, |_| Vec::new()).unwrap(),
            None
        );
        assert_eq!(
            storage
                .load_log_events(
                    "test",
                    &path,
                    fingerprint.size,
                    fingerprint.modified_nanos.saturating_sub(1),
                    None,
                )
                .unwrap(),
            None
        );

        fs::remove_dir(&path).unwrap();
        fs::write(&path, "recovered").unwrap();
        assert_eq!(
            load_or_parse_log(&storage, "test", &path, 1, None, |content| {
                vec![content.to_owned()]
            })
            .unwrap(),
            Some(vec!["recovered".to_owned()])
        );
    }

    #[test]
    fn invalid_utf8_line_does_not_drop_the_valid_lines() {
        let directory = tempdir().unwrap();
        let storage = Storage::open(&directory.path().join("quotametro.db")).unwrap();
        let path = directory.path().join("session.jsonl");
        fs::write(&path, b"{\"n\":1}\n{\"n\":\"\xe2\x82\"}\n{\"n\":2}\n").unwrap();
        let parse = |content: &str| {
            content
                .lines()
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .filter_map(|value| value["n"].as_u64())
                .collect::<Vec<_>>()
        };

        assert_eq!(
            load_or_parse_log(&storage, "test", &path, 1, None, parse).unwrap(),
            Some(vec![1, 2])
        );
        let fingerprint = LogFileFingerprint::from_metadata(&fs::metadata(&path).unwrap()).unwrap();
        assert!(storage
            .load_log_events(
                "test",
                &path,
                fingerprint.size,
                fingerprint.modified_nanos,
                None
            )
            .unwrap()
            .is_some());
    }

    #[test]
    fn failed_scan_keeps_cached_history_without_hiding_live_provider_data() {
        let directory = tempdir().unwrap();
        let storage = Storage::open(&directory.path().join("quotametro.db")).unwrap();
        let cached_usage = cached_usage();
        storage
            .save_snapshot(&codex_snapshot(cached_usage.clone()))
            .unwrap();
        let mut warnings = Vec::new();

        let usage = scan_or_cached_usage(
            &storage,
            "codex",
            crate::providers::CacheIdentity::Unscoped,
            "Codex",
            || Err::<UsageHistory, ()>(()),
            &mut warnings,
        );

        assert_eq!(usage, cached_usage);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("Codex"));
    }

    #[test]
    fn failed_scan_does_not_reuse_history_from_a_different_account() {
        let directory = tempdir().unwrap();
        let storage = Storage::open(&directory.path().join("quotametro.db")).unwrap();
        let cached_usage = cached_usage();
        storage
            .save_snapshot_for_identity(&codex_snapshot(cached_usage.clone()), Some("account-a"))
            .unwrap();

        let mut warnings = Vec::new();
        let other_account = scan_or_cached_usage(
            &storage,
            "codex",
            crate::providers::CacheIdentity::Resolved("account-b"),
            "Codex",
            || Err::<UsageHistory, ()>(()),
            &mut warnings,
        );
        let same_account = scan_or_cached_usage(
            &storage,
            "codex",
            crate::providers::CacheIdentity::Resolved("account-a"),
            "Codex",
            || Err::<UsageHistory, ()>(()),
            &mut warnings,
        );
        let unresolved_account = scan_or_cached_usage(
            &storage,
            "codex",
            crate::providers::CacheIdentity::Unresolved,
            "Codex",
            || Err::<UsageHistory, ()>(()),
            &mut warnings,
        );

        assert_eq!(other_account, UsageHistory::default());
        assert_eq!(same_account, cached_usage);
        assert_eq!(unresolved_account, same_account);
    }
}
