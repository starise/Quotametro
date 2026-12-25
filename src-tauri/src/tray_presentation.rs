use chrono::{DateTime, Utc};
use tauri::{image::Image, AppHandle};

#[cfg(any(not(target_os = "macos"), test))]
use crate::pacing::{quota_status, QuotaStatus};
use crate::tray_icon;
use crate::{
    models::{
        AppSettings, MetricDefinition, MetricSource, MetricValue, MetricValueKind,
        ProviderSnapshot, QuotaFormat, UsageDisplay, UsagePeriod, UsagePeriodSelection,
    },
    providers::ProviderRegistry,
    service::UsageViewState,
};

const TRAY_ID: &str = "quotametro-tray";

#[derive(Debug, Clone, PartialEq)]
struct TrayMetric {
    value: String,
    detail: String,
    gauge: Option<TrayGauge>,
}

#[derive(Debug, Clone, PartialEq)]
struct TrayGroup {
    #[cfg(any(target_os = "macos", test))]
    provider_id: String,
    metrics: Vec<TrayMetric>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct TrayGauge {
    display_fraction: f64,
    #[cfg(any(not(target_os = "macos"), test))]
    status: QuotaStatus,
}

#[cfg(any(target_os = "macos", test))]
#[derive(Debug, Clone, PartialEq)]
enum MacMenuBarIcon {
    Mark,
    Text(Vec<crate::menu_bar::TextGroup>),
    Bars(Vec<f64>),
}

#[cfg(any(target_os = "macos", test))]
#[derive(Debug, Clone, PartialEq)]
struct MacMenuBarPresentation {
    icon: MacMenuBarIcon,
}

pub fn update(
    app: &AppHandle,
    state: &UsageViewState,
    settings: &AppSettings,
    registry: &ProviderRegistry,
) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let groups = resolved_groups(state, settings, registry, Utc::now());
    let tooltip = if groups.is_empty() {
        "Quotametro".to_owned()
    } else {
        format!(
            "Quotametro\n{}",
            groups
                .iter()
                .flat_map(|group| group.metrics.iter())
                .map(|metric| metric.detail.as_str())
                .collect::<Vec<_>>()
                .join(" · ")
        )
    };
    #[cfg(not(target_os = "linux"))]
    if tray.set_tooltip(Some(tooltip)).is_err() {
        crate::app_warn!("tray", "tray tooltip update failed");
    }
    #[cfg(target_os = "linux")]
    let _ = tooltip;

    #[cfg(not(target_os = "macos"))]
    {
        let theme = system_bar_theme(app, settings);
        let icon = primary_gauge(&groups)
            .map(|gauge| tray_icon::render_gauge(gauge.display_fraction, gauge.status, theme))
            .unwrap_or_else(fallback_icon);
        if tray.set_icon(Some(icon)).is_err() {
            crate::app_warn!("tray", "tray icon update failed");
        }
    }

    #[cfg(target_os = "macos")]
    apply_mac_menu_bar_presentation(
        &tray,
        mac_menu_bar_presentation(&groups, settings.menu_bar_style),
    );
}

#[cfg(any(target_os = "macos", test))]
fn mac_menu_bar_presentation(
    groups: &[TrayGroup],
    style: crate::models::MenuBarStyle,
) -> MacMenuBarPresentation {
    match style {
        crate::models::MenuBarStyle::Text => {
            let text_groups = text_groups(groups);
            MacMenuBarPresentation {
                icon: if text_groups.is_empty() {
                    MacMenuBarIcon::Mark
                } else {
                    MacMenuBarIcon::Text(text_groups)
                },
            }
        }
        crate::models::MenuBarStyle::Bars => {
            let fractions = bar_fractions(groups);
            MacMenuBarPresentation {
                icon: if fractions.is_empty() {
                    MacMenuBarIcon::Mark
                } else {
                    MacMenuBarIcon::Bars(fractions)
                },
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn apply_mac_menu_bar_presentation(
    tray: &tauri::tray::TrayIcon,
    presentation: MacMenuBarPresentation,
) {
    match presentation.icon {
        MacMenuBarIcon::Mark => {
            // An empty value explicitly clears stale native text before the fallback mark is shown.
            if tray.set_title(Some("")).is_err() {
                crate::app_warn!("tray", "macOS menu bar title clear failed");
            }
            if tray.set_icon_templated(Some(mac_mark_icon())).is_err() {
                crate::app_warn!("tray", "macOS menu bar icon update failed");
            }
        }
        MacMenuBarIcon::Text(groups) => {
            // Text is one template strip image (provider marks + values), matching the single native
            // status-item ownership model while allowing each provider to keep its visual identity.
            if tray.set_title(Some("")).is_err() {
                crate::app_warn!("tray", "macOS menu bar title clear failed");
            }
            let icon = crate::menu_bar::text_icon(&groups).unwrap_or_else(mac_mark_icon);
            if tray.set_icon_templated(Some(icon)).is_err() {
                crate::app_warn!("tray", "macOS menu bar icon update failed");
            }
        }
        MacMenuBarIcon::Bars(fractions) => {
            // Clear Text before installing Bars so no stale value can remain beside the compact glyph.
            if tray.set_title(Some("")).is_err() {
                crate::app_warn!("tray", "macOS menu bar title clear failed");
            }
            if tray
                .set_icon_templated(Some(crate::menu_bar::bar_icon(&fractions)))
                .is_err()
            {
                crate::app_warn!("tray", "macOS menu bar icon update failed");
            }
        }
    }
}

#[cfg(any(target_os = "macos", test))]
fn bar_fractions(groups: &[TrayGroup]) -> Vec<f64> {
    groups
        .iter()
        .flat_map(|group| group.metrics.iter())
        .filter_map(|metric| metric.gauge.map(|gauge| gauge.display_fraction))
        .take(crate::menu_bar::MAX_BARS)
        .collect()
}

#[cfg(any(not(target_os = "macos"), test))]
fn primary_gauge(groups: &[TrayGroup]) -> Option<TrayGauge> {
    groups
        .iter()
        .flat_map(|group| group.metrics.iter())
        .find_map(|metric| metric.gauge)
}

#[cfg(any(target_os = "macos", test))]
fn text_groups(groups: &[TrayGroup]) -> Vec<crate::menu_bar::TextGroup> {
    groups
        .iter()
        .map(|group| crate::menu_bar::TextGroup {
            provider_id: group.provider_id.clone(),
            values: group
                .metrics
                .iter()
                .take(crate::settings::MAX_PINS_PER_PROVIDER)
                .map(|metric| metric.value.clone())
                .collect(),
        })
        .filter(|group| !group.values.is_empty())
        .collect()
}

fn resolved_groups(
    state: &UsageViewState,
    settings: &AppSettings,
    registry: &ProviderRegistry,
    now: DateTime<Utc>,
) -> Vec<TrayGroup> {
    settings
        .providers
        .iter()
        .filter(|provider| provider.enabled)
        .filter_map(|provider| {
            let definition = registry.definition(&provider.id)?;
            let snapshot = state
                .providers
                .get(&provider.id)
                .and_then(|state| state.snapshot.as_ref())?;
            let metrics = provider
                .metrics
                .iter()
                .filter(|metric| metric.pinned)
                .filter_map(|metric| {
                    let metric_definition = registry.metric(&metric.id)?;
                    let mut resolved =
                        tray_metric(metric_definition, snapshot, settings.usage_display, now)?;
                    resolved.detail = format!(
                        "{} {}",
                        settings.provider_display_name(definition),
                        resolved.detail
                    );
                    Some(resolved)
                })
                .collect::<Vec<_>>();
            (!metrics.is_empty()).then_some(TrayGroup {
                #[cfg(any(target_os = "macos", test))]
                provider_id: definition.id.clone(),
                metrics,
            })
        })
        .collect()
}

fn tray_metric(
    definition: &MetricDefinition,
    snapshot: &ProviderSnapshot,
    display: UsageDisplay,
    now: DateTime<Utc>,
) -> Option<TrayMetric> {
    let tray = definition.tray.as_ref()?;
    #[cfg(all(target_os = "macos", not(test)))]
    let _ = now;
    let quota = |id: &str| {
        snapshot
            .quotas
            .iter()
            .find(|quota| quota.id == id)
            .map(|quota| {
                #[cfg(any(not(target_os = "macos"), test))]
                let status = quota_status(quota, now);
                if quota.format == QuotaFormat::Count {
                    if let (Some(used), Some(limit)) = (quota.used_value, quota.limit_value) {
                        let used_fraction = (limit > 0.0).then(|| (used / limit).clamp(0.0, 1.0));
                        let value = match display {
                            UsageDisplay::Used => used,
                            UsageDisplay::Left => (limit - used).max(0.0),
                        };
                        let word = match display {
                            UsageDisplay::Used => "used",
                            UsageDisplay::Left => "left",
                        };
                        let unit = quota.unit.as_deref().unwrap_or("requests");
                        return TrayMetric {
                            value: format!("{value:.0}"),
                            detail: format!("{} {value:.0} {unit} {word}", quota.label),
                            gauge: used_fraction.map(|used_fraction| TrayGauge {
                                display_fraction: match display {
                                    UsageDisplay::Used => used_fraction,
                                    UsageDisplay::Left => 1.0 - used_fraction,
                                },
                                #[cfg(any(not(target_os = "macos"), test))]
                                status,
                            }),
                        };
                    }
                }
                let used_fraction = (quota.used_percent / 100.0).clamp(0.0, 1.0);
                let display_fraction = match display {
                    UsageDisplay::Used => used_fraction,
                    UsageDisplay::Left => 1.0 - used_fraction,
                };
                let percent = display_fraction * 100.0;
                let word = match display {
                    UsageDisplay::Used => "used",
                    UsageDisplay::Left => "left",
                };
                TrayMetric {
                    value: format!("{percent:.0}%"),
                    detail: format!("{} {percent:.0}% {word}", quota.label),
                    gauge: Some(TrayGauge {
                        display_fraction,
                        #[cfg(any(not(target_os = "macos"), test))]
                        status,
                    }),
                }
            })
    };
    match &definition.source {
        MetricSource::Quota { source_id, .. } => quota(source_id),
        MetricSource::QuotaOrValue { source_id, .. } => {
            quota(source_id).or_else(|| value_metric(snapshot, source_id, tray.suffix.as_deref()))
        }
        MetricSource::Value { source_id } => {
            value_metric(snapshot, source_id, tray.suffix.as_deref())
        }
        MetricSource::Status { source_id } => status_metric(snapshot, source_id),
        MetricSource::Usage { period } => {
            usage_metric(&definition.label, usage_period(snapshot, *period))
        }
        MetricSource::Trend => None,
    }
}

fn usage_period(snapshot: &ProviderSnapshot, period: UsagePeriodSelection) -> Option<&UsagePeriod> {
    match period {
        UsagePeriodSelection::Today => snapshot.usage.today.as_ref(),
        UsagePeriodSelection::Yesterday => snapshot.usage.yesterday.as_ref(),
        UsagePeriodSelection::Last30Days => snapshot.usage.last_30_days.as_ref(),
    }
}

fn status_metric(snapshot: &ProviderSnapshot, source_id: &str) -> Option<TrayMetric> {
    let metric = snapshot
        .status_metrics
        .iter()
        .find(|metric| metric.id == source_id)?;
    Some(TrayMetric {
        value: metric.text.clone(),
        detail: format!("{} {}", metric.label, metric.text),
        gauge: None,
    })
}

fn value_metric(
    snapshot: &ProviderSnapshot,
    source_id: &str,
    tray_suffix: Option<&str>,
) -> Option<TrayMetric> {
    let metric = snapshot
        .value_metrics
        .iter()
        .find(|metric| metric.id == source_id)?;
    let value = metric
        .values
        .iter()
        .map(format_tray_value)
        .collect::<Vec<_>>()
        .join(" · ");
    let detail = metric
        .values
        .iter()
        .map(format_detail_value)
        .collect::<Vec<_>>()
        .join(" · ");
    let value = tray_suffix
        .map(|suffix| format!("{value} {suffix}"))
        .unwrap_or(value);
    Some(TrayMetric {
        value,
        detail: format!("{} {detail}", metric.label),
        gauge: None,
    })
}

/// Formats a provider-reported amount in its own currency, USD when none is given.
fn format_money(number: f64, decimals: usize, currency: Option<&str>) -> String {
    let symbol = match currency.unwrap_or("USD") {
        "USD" => "$".to_owned(),
        "EUR" => "€".to_owned(),
        "GBP" => "£".to_owned(),
        code => format!("{code} "),
    };
    let text = format!("{:.decimals$}", number.abs());
    if number < 0.0 && text.bytes().any(|byte| matches!(byte, b'1'..=b'9')) {
        format!("-{symbol}{text}")
    } else {
        format!("{symbol}{text}")
    }
}

fn format_tray_value(value: &MetricValue) -> String {
    let number = match value.kind {
        MetricValueKind::Dollars => format_money(value.number, 0, value.currency.as_deref()),
        MetricValueKind::Count => format_tokens(value.number.max(0.0) as u64),
    };
    value
        .label
        .as_deref()
        .map(|label| format!("{number} {label}"))
        .unwrap_or(number)
}

fn format_detail_value(value: &MetricValue) -> String {
    let number = match value.kind {
        MetricValueKind::Dollars => format_money(value.number, 2, value.currency.as_deref()),
        MetricValueKind::Count => format!("{:.0}", value.number),
    };
    value
        .label
        .as_deref()
        .map(|label| format!("{number} {label}"))
        .unwrap_or(number)
}

fn usage_metric(label: &str, period: Option<&UsagePeriod>) -> Option<TrayMetric> {
    let period = period?;
    let value = period
        .estimated_cost_usd
        .map(|value| format!("${value:.2}"))
        .unwrap_or_else(|| format_tokens(period.tokens));
    let detail = format!("{label} {value}");
    Some(TrayMetric {
        value,
        detail,
        gauge: None,
    })
}

fn format_tokens(tokens: u64) -> String {
    // From 999,950 on, one decimal of thousands would round up to "1000.0K".
    if tokens >= 999_950 {
        format!("{:.1}M", tokens as f64 / 1_000_000.0)
    } else if tokens >= 1_000 {
        format!("{:.1}K", tokens as f64 / 1_000.0)
    } else {
        tokens.to_string()
    }
}

/// The macOS menu bar mark: a monochrome template of the micro mark that follows the menu bar
/// appearance.
#[cfg(any(target_os = "macos", test))]
fn mac_mark_icon() -> Image<'static> {
    tray_icon::menu_bar_template()
}

/// The tray icon shown when no pinned metric has a gauge.
#[cfg(not(target_os = "macos"))]
fn fallback_icon() -> Image<'static> {
    Image::from_bytes(include_bytes!("../icons/32x32.png"))
        .expect("bundled tray fallback icon must be a valid PNG")
}

/// The appearance of the Windows taskbar, which can differ from the app appearance.
#[cfg(windows)]
fn system_bar_theme(_app: &AppHandle, _settings: &AppSettings) -> Option<tray_icon::BarTheme> {
    use windows_sys::Win32::{
        Foundation::ERROR_SUCCESS,
        System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD},
    };

    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let value = wide("SystemUsesLightTheme");
    let mut data = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: both names are NUL-terminated UTF-16 buffers that outlive the call, and the output
    // buffer is a u32 whose size is passed in `size`, as RRF_RT_REG_DWORD requires.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut data).cast(),
            &mut size,
        )
    };
    (status == ERROR_SUCCESS).then_some(if data == 0 {
        tray_icon::BarTheme::Dark
    } else {
        tray_icon::BarTheme::Light
    })
}

/// Desktop panels do not report their own appearance, so the system theme seen by the window
/// stands in for it while the app follows the system theme.
#[cfg(all(not(windows), not(target_os = "macos")))]
fn system_bar_theme(app: &AppHandle, settings: &AppSettings) -> Option<tray_icon::BarTheme> {
    use tauri::Manager;

    if settings.theme != crate::models::ThemePreference::System {
        return None;
    }
    match app
        .get_webview_window(crate::window::MAIN_WINDOW)?
        .theme()
        .ok()?
    {
        tauri::Theme::Light => Some(tray_icon::BarTheme::Light),
        tauri::Theme::Dark => Some(tray_icon::BarTheme::Dark),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use chrono::{Duration, TimeZone, Utc};

    use crate::{
        models::{
            MetricDefinition, MetricSection, MetricValue, MetricValueKind, ProviderSnapshot,
            ProviderViewState, QuotaWindow, SnapshotSource, StatusMetric, StatusTone, UsageHistory,
            ValueMetric,
        },
        providers::{codex, cursor, ProviderRegistry},
        settings::default_settings,
    };

    use super::{
        bar_fractions, format_tokens, mac_mark_icon, mac_menu_bar_presentation, primary_gauge,
        resolved_groups, text_groups, MacMenuBarIcon, MacMenuBarPresentation, TrayGauge, TrayGroup,
        TrayMetric,
    };
    use crate::{pacing::QuotaStatus, service::UsageViewState};

    #[test]
    fn negative_dollar_values_put_the_sign_before_the_currency_symbol() {
        let value = MetricValue {
            number: -2.0,
            kind: MetricValueKind::Dollars,
            label: None,
            estimated: false,
            currency: None,
        };
        assert_eq!(super::format_tray_value(&value), "-$2");
        assert_eq!(super::format_detail_value(&value), "-$2.00");
    }

    #[test]
    fn provider_amounts_use_their_reported_currency() {
        let value = |number: f64, currency: &str| MetricValue {
            number,
            kind: MetricValueKind::Dollars,
            label: Some("spent".into()),
            estimated: false,
            currency: Some(currency.into()),
        };
        assert_eq!(super::format_tray_value(&value(12.4, "EUR")), "€12 spent");
        assert_eq!(
            super::format_detail_value(&value(-12.5, "EUR")),
            "-€12.50 spent"
        );
        assert_eq!(
            super::format_detail_value(&value(3.0, "USD")),
            "$3.00 spent"
        );
        assert_eq!(
            super::format_detail_value(&value(3.0, "CHF")),
            "CHF 3.00 spent"
        );
    }

    #[test]
    fn bundled_tray_mark_decodes_at_the_expected_size() {
        let image = tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))
            .expect("bundled tray mark should decode");
        assert_eq!((image.width(), image.height()), (32, 32));
    }

    #[test]
    fn mac_menu_bar_mark_is_the_monochrome_micro_template() {
        assert_eq!(
            mac_menu_bar_presentation(&[], crate::models::MenuBarStyle::Bars).icon,
            MacMenuBarIcon::Mark
        );
        let image = mac_mark_icon();
        let size = image.width() as usize;
        assert_eq!((image.width(), image.height()), (36, 36));
        let pixels = image.rgba().as_chunks::<4>().0;
        assert!(pixels
            .iter()
            .all(|pixel| pixel[3] == 0 || pixel[..3] == [0, 0, 0]));
        // Sample the mark in its 240-unit source grid: tail, last tick and ring are opaque, the
        // ring centre and the corners stay clear.
        let alpha = |x: f32, y: f32| {
            let scale = size as f32 / 240.0;
            pixels[(y * scale) as usize * size + (x * scale) as usize][3]
        };
        assert_eq!(alpha(177.0, 191.0), 255);
        assert_eq!(alpha(204.0, 140.0), 255);
        assert_eq!(alpha(30.0, 120.0), 255);
        assert_eq!(alpha(117.0, 120.0), 0);
        assert_eq!(alpha(0.0, 0.0), 0);
        assert_eq!(alpha(239.0, 0.0), 0);
    }

    #[test]
    fn text_groups_keep_provider_identity_and_values_without_choosing_a_primary_metric() {
        let metric = |value: &str| TrayMetric {
            value: value.into(),
            detail: value.into(),
            gauge: None,
        };
        let groups = vec![
            TrayGroup {
                provider_id: "claude".into(),
                metrics: vec![metric("75%"), metric("40%")],
            },
            TrayGroup {
                provider_id: "codex".into(),
                metrics: vec![metric("90%")],
            },
        ];

        assert_eq!(
            text_groups(&groups),
            vec![
                crate::menu_bar::TextGroup {
                    provider_id: "claude".into(),
                    values: vec!["75%".into(), "40%".into()],
                },
                crate::menu_bar::TextGroup {
                    provider_id: "codex".into(),
                    values: vec!["90%".into()],
                },
            ]
        );
        assert!(text_groups(&[]).is_empty());
    }

    #[test]
    fn mac_text_to_bars_transition_explicitly_clears_the_native_title() {
        let groups = vec![TrayGroup {
            provider_id: "codex".into(),
            metrics: vec![TrayMetric {
                value: "75%".into(),
                detail: String::new(),
                gauge: Some(TrayGauge {
                    display_fraction: 0.75,
                    status: QuotaStatus::Healthy,
                }),
            }],
        }];

        assert_eq!(
            mac_menu_bar_presentation(&groups, crate::models::MenuBarStyle::Text),
            MacMenuBarPresentation {
                icon: MacMenuBarIcon::Text(vec![crate::menu_bar::TextGroup {
                    provider_id: "codex".into(),
                    values: vec!["75%".into()],
                }]),
            }
        );
        assert_eq!(
            mac_menu_bar_presentation(&groups, crate::models::MenuBarStyle::Bars),
            MacMenuBarPresentation {
                icon: MacMenuBarIcon::Bars(vec![0.75]),
            }
        );
    }

    #[test]
    fn mac_empty_and_unbounded_bar_states_fall_back_without_stale_text() {
        let unbounded = vec![TrayGroup {
            provider_id: "codex".into(),
            metrics: vec![TrayMetric {
                value: "$4".into(),
                detail: String::new(),
                gauge: None,
            }],
        }];
        let fallback = MacMenuBarPresentation {
            icon: MacMenuBarIcon::Mark,
        };

        assert_eq!(
            mac_menu_bar_presentation(&[], crate::models::MenuBarStyle::Text),
            fallback
        );
        assert_eq!(
            mac_menu_bar_presentation(&[], crate::models::MenuBarStyle::Bars),
            fallback
        );
        assert_eq!(
            mac_menu_bar_presentation(&unbounded, crate::models::MenuBarStyle::Bars),
            fallback
        );
    }

    #[test]
    fn bars_use_the_first_four_bounded_metrics_in_layout_order() {
        let metric = |value: f64| TrayMetric {
            value: format!("{value:.0}%"),
            detail: String::new(),
            gauge: Some(TrayGauge {
                display_fraction: value / 100.0,
                status: QuotaStatus::Healthy,
            }),
        };
        let groups = vec![
            TrayGroup {
                provider_id: "claude".into(),
                metrics: vec![
                    metric(10.0),
                    TrayMetric {
                        value: "$4".into(),
                        detail: String::new(),
                        gauge: None,
                    },
                    metric(20.0),
                ],
            },
            TrayGroup {
                provider_id: "codex".into(),
                metrics: vec![metric(30.0), metric(40.0), metric(50.0)],
            },
        ];

        assert_eq!(bar_fractions(&groups), vec![0.1, 0.2, 0.3, 0.4]);
    }

    #[test]
    fn pinned_quota_metrics_resolve_in_layout_order() {
        let snapshot = ProviderSnapshot {
            provider_id: "codex".into(),
            plan: None,
            quotas: vec![
                QuotaWindow {
                    id: "session".into(),
                    label: "Session".into(),
                    used_percent: 25.0,
                    resets_at: None,
                    period_seconds: 18_000,
                    format: crate::models::QuotaFormat::Percent,
                    used_value: None,
                    limit_value: None,
                    unit: None,
                    estimated: false,
                    source_note: None,
                    currency: None,
                },
                QuotaWindow {
                    id: "weekly".into(),
                    label: "Weekly".into(),
                    used_percent: 60.0,
                    resets_at: None,
                    period_seconds: 604_800,
                    format: crate::models::QuotaFormat::Percent,
                    used_value: None,
                    limit_value: None,
                    unit: None,
                    estimated: false,
                    source_note: None,
                    currency: None,
                },
            ],
            value_metrics: Vec::new(),
            status_metrics: Vec::new(),
            notices: Vec::new(),
            usage: UsageHistory::default(),
            warnings: Vec::new(),
            refreshed_at: Utc::now(),
        };
        let provider_state = ProviderViewState {
            snapshot: Some(snapshot),
            source: SnapshotSource::Live,
            ..ProviderViewState::default()
        };
        let state = UsageViewState {
            providers: [("codex".into(), provider_state)].into_iter().collect(),
            last_full_refresh_at: None,
        };
        let catalog = ProviderRegistry::from_definitions(vec![codex::definition()]).unwrap();
        let groups = resolved_groups(
            &state,
            &default_settings(&catalog, &HashSet::from(["codex".to_owned()])),
            &catalog,
            Utc::now(),
        );
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].provider_id, "codex");
        assert_eq!(groups[0].metrics.len(), 2);
        assert_eq!(groups[0].metrics[0].value, "75%");
        assert_eq!(groups[0].metrics[1].value, "40%");
        assert_eq!(
            text_groups(&groups),
            vec![crate::menu_bar::TextGroup {
                provider_id: "codex".into(),
                values: vec!["75%".into(), "40%".into()],
            }]
        );
        assert_eq!(
            groups[0].metrics[0].gauge,
            Some(TrayGauge {
                display_fraction: 0.75,
                status: QuotaStatus::Healthy,
            })
        );

        let mut dashboard_hidden = default_settings(&catalog, &HashSet::from(["codex".to_owned()]));
        dashboard_hidden.providers[0].metrics[0].enabled = false;
        let hidden_groups = resolved_groups(&state, &dashboard_hidden, &catalog, Utc::now());
        assert_eq!(hidden_groups[0].metrics[0].value, "75%");

        let mut used_settings = default_settings(&catalog, &HashSet::from(["codex".to_owned()]));
        used_settings.usage_display = crate::models::UsageDisplay::Used;
        let used_groups = resolved_groups(&state, &used_settings, &catalog, Utc::now());
        assert_eq!(
            used_groups[0].metrics[0].gauge,
            Some(TrayGauge {
                display_fraction: 0.25,
                status: QuotaStatus::Healthy,
            })
        );
        assert_eq!(used_groups[0].metrics[0].value, "25%");
        assert_eq!(bar_fractions(&groups), vec![0.75, 0.4]);
        assert_eq!(bar_fractions(&used_groups), vec![0.25, 0.6]);
    }

    #[test]
    fn count_quota_display_changes_text_and_fill_but_not_status_fraction() {
        let snapshot = ProviderSnapshot {
            provider_id: "cursor".into(),
            plan: None,
            quotas: vec![QuotaWindow {
                id: "requests".into(),
                label: "Requests".into(),
                used_percent: 25.0,
                resets_at: None,
                period_seconds: 2_592_000,
                format: crate::models::QuotaFormat::Count,
                used_value: Some(25.0),
                limit_value: Some(100.0),
                unit: Some("searches".into()),
                estimated: false,
                source_note: None,
                currency: None,
            }],
            value_metrics: Vec::new(),
            status_metrics: Vec::new(),
            notices: Vec::new(),
            usage: UsageHistory::default(),
            warnings: Vec::new(),
            refreshed_at: Utc::now(),
        };
        let catalog = ProviderRegistry::from_definitions(vec![cursor::definition()]).unwrap();
        let definition = catalog.metric("cursor.requests").unwrap();

        let left = super::tray_metric(
            definition,
            &snapshot,
            crate::models::UsageDisplay::Left,
            Utc::now(),
        )
        .unwrap();
        let used = super::tray_metric(
            definition,
            &snapshot,
            crate::models::UsageDisplay::Used,
            Utc::now(),
        )
        .unwrap();

        assert_eq!(left.value, "75");
        assert_eq!(left.detail, "Requests 75 searches left");
        assert_eq!(used.value, "25");
        assert_eq!(used.detail, "Requests 25 searches used");
        assert_eq!(
            left.gauge,
            Some(TrayGauge {
                display_fraction: 0.75,
                status: QuotaStatus::Healthy,
            })
        );
        assert_eq!(
            used.gauge,
            Some(TrayGauge {
                display_fraction: 0.25,
                status: QuotaStatus::Healthy,
            })
        );
    }

    fn session_quota(used_percent: f64, resets_in: Option<Duration>) -> QuotaWindow {
        let now = Utc.timestamp_opt(1_800_000_000, 0).unwrap();
        QuotaWindow {
            id: "session".into(),
            label: "Session".into(),
            used_percent,
            resets_at: resets_in.map(|delay| now + delay),
            period_seconds: 18_000,
            format: crate::models::QuotaFormat::Percent,
            used_value: None,
            limit_value: None,
            unit: None,
            estimated: false,
            source_note: None,
            currency: None,
        }
    }

    fn session_status(quota: QuotaWindow) -> Option<QuotaStatus> {
        let now = Utc.timestamp_opt(1_800_000_000, 0).unwrap();
        let snapshot = ProviderSnapshot {
            provider_id: "codex".into(),
            plan: None,
            quotas: vec![quota],
            value_metrics: Vec::new(),
            status_metrics: Vec::new(),
            notices: Vec::new(),
            usage: UsageHistory::default(),
            warnings: Vec::new(),
            refreshed_at: now,
        };
        let catalog = ProviderRegistry::from_definitions(vec![codex::definition()]).unwrap();
        let definition = catalog.metric("codex.session").unwrap();
        super::tray_metric(
            definition,
            &snapshot,
            crate::models::UsageDisplay::Left,
            now,
        )?
        .gauge
        .map(|gauge| gauge.status)
    }

    #[test]
    fn a_quota_on_pace_to_run_out_before_reset_is_critical_while_most_remains() {
        // 30% used a fifth of the way into the window projects to 150% at reset.
        let status = session_status(session_quota(30.0, Some(Duration::seconds(14_400))));
        assert_eq!(status, Some(QuotaStatus::Critical));
    }

    #[test]
    fn quota_status_follows_the_pace_projection_in_the_tray() {
        let halfway = Some(Duration::seconds(9_000));
        assert_eq!(
            session_status(session_quota(30.0, halfway)),
            Some(QuotaStatus::Healthy)
        );
        assert_eq!(
            session_status(session_quota(46.0, halfway)),
            Some(QuotaStatus::Caution)
        );
        assert_eq!(
            session_status(session_quota(100.0, halfway)),
            Some(QuotaStatus::Critical)
        );
    }

    #[test]
    fn a_quota_without_a_pace_projection_takes_its_status_from_usage_so_far() {
        assert_eq!(
            session_status(session_quota(79.0, None)),
            Some(QuotaStatus::Healthy)
        );
        assert_eq!(
            session_status(session_quota(80.0, None)),
            Some(QuotaStatus::Caution)
        );
        assert_eq!(
            session_status(session_quota(90.0, None)),
            Some(QuotaStatus::Critical)
        );
    }

    #[test]
    fn pinned_metrics_without_a_snapshot_do_not_leave_placeholder_content() {
        let catalog = ProviderRegistry::from_definitions(vec![codex::definition()]).unwrap();
        let settings = default_settings(&catalog, &HashSet::from(["codex".to_owned()]));
        assert!(
            resolved_groups(&UsageViewState::default(), &settings, &catalog, Utc::now()).is_empty()
        );
    }

    #[test]
    fn token_fallback_stays_compact() {
        assert_eq!(format_tokens(999), "999");
        assert_eq!(format_tokens(12_340), "12.3K");
        assert_eq!(format_tokens(999_949), "999.9K");
        assert_eq!(format_tokens(999_950), "1.0M");
        assert_eq!(format_tokens(2_500_000), "2.5M");
    }

    #[test]
    fn gauge_uses_the_first_pinned_quota_metric() {
        let groups = vec![TrayGroup {
            provider_id: "codex".into(),
            metrics: vec![
                TrayMetric {
                    value: "10".into(),
                    detail: "Credits 10".into(),
                    gauge: None,
                },
                TrayMetric {
                    value: "40%".into(),
                    detail: "Session 40% left".into(),
                    gauge: Some(TrayGauge {
                        display_fraction: 0.4,
                        status: QuotaStatus::Healthy,
                    }),
                },
                TrayMetric {
                    value: "80%".into(),
                    detail: "Weekly 80% left".into(),
                    gauge: Some(TrayGauge {
                        display_fraction: 0.8,
                        status: QuotaStatus::Healthy,
                    }),
                },
            ],
        }];
        assert_eq!(
            primary_gauge(&groups),
            Some(TrayGauge {
                display_fraction: 0.4,
                status: QuotaStatus::Healthy,
            })
        );
    }

    #[test]
    fn pinned_value_metrics_keep_numeric_values_outside_quota_bars() {
        let snapshot = ProviderSnapshot {
            provider_id: "codex".into(),
            plan: None,
            quotas: Vec::new(),
            value_metrics: vec![ValueMetric {
                id: "credits".into(),
                label: "Extra Usage".into(),
                values: vec![
                    MetricValue {
                        number: 32.84,
                        kind: MetricValueKind::Dollars,
                        label: None,
                        estimated: true,
                        currency: None,
                    },
                    MetricValue {
                        number: 821.0,
                        kind: MetricValueKind::Count,
                        label: Some("credits".into()),
                        estimated: false,
                        currency: None,
                    },
                ],
                expiries_at: Vec::new(),
                resets: Vec::new(),
            }],
            status_metrics: Vec::new(),
            notices: Vec::new(),
            usage: UsageHistory::default(),
            warnings: Vec::new(),
            refreshed_at: Utc::now(),
        };
        let catalog = ProviderRegistry::from_definitions(vec![codex::definition()]).unwrap();
        let metric = super::tray_metric(
            catalog.metric("codex.credits").unwrap(),
            &snapshot,
            crate::models::UsageDisplay::Left,
            Utc::now(),
        )
        .unwrap();
        assert_eq!(metric.value, "$33 · 821 credits");
        assert_eq!(metric.detail, "Extra Usage $32.84 · 821 credits");
        assert_eq!(metric.gauge, None);
    }

    #[test]
    fn pinned_status_metrics_keep_text_and_never_create_a_gauge() {
        let snapshot = ProviderSnapshot {
            provider_id: "grok".into(),
            plan: None,
            quotas: Vec::new(),
            value_metrics: Vec::new(),
            status_metrics: vec![StatusMetric {
                id: "payAsYouGo".into(),
                label: "Extra Usage".into(),
                text: "2500 cap".into(),
                tone: StatusTone::Positive,
                subtitle: None,
            }],
            notices: Vec::new(),
            usage: UsageHistory::default(),
            warnings: Vec::new(),
            refreshed_at: Utc::now(),
        };
        let definition = MetricDefinition::status(
            "grok.payAsYouGo",
            "Extra Usage",
            "payAsYouGo",
            true,
            MetricSection::AlwaysVisible,
            true,
            "E",
        );

        let metric = super::tray_metric(
            &definition,
            &snapshot,
            crate::models::UsageDisplay::Left,
            Utc::now(),
        )
        .unwrap();

        assert_eq!(metric.value, "2500 cap");
        assert_eq!(metric.detail, "Extra Usage 2500 cap");
        assert_eq!(metric.gauge, None);
        assert!(bar_fractions(&[TrayGroup {
            provider_id: "grok".into(),
            metrics: vec![metric],
        }])
        .is_empty());
    }
}
