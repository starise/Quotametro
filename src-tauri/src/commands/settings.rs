use std::{
    collections::HashSet,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use crate::{
    apply_shortcut_change, autostart_is_enabled, child_process,
    desktop_integration::DesktopIntegration,
    models::{AppSettings, SettingsViewState, WindowMode},
    notifications::{finish_refresh, permission as notification_permission},
    pacing::NotificationEvaluator,
    providers::{detect_local_credentials, CredentialProbeResults, ProviderRegistry},
    service::ProviderService,
    set_autostart,
    settings::{CredentialDetectionOutcome, CredentialDetectionPlan, SettingsService},
    tray_presentation,
    window::PanelResizeSession,
};

#[derive(Clone, Copy)]
enum SettingsSaveMode {
    Normal,
    ResetAll,
}

#[tauri::command]
pub fn get_app_settings(
    app: AppHandle,
    settings: State<'_, Arc<SettingsService>>,
) -> SettingsViewState {
    settings_view_state(&app, &settings)
}

#[tauri::command]
pub async fn save_app_settings(
    app: AppHandle,
    service: State<'_, Arc<ProviderService>>,
    settings_service: State<'_, Arc<SettingsService>>,
    notifications: State<'_, Arc<NotificationEvaluator>>,
    settings: AppSettings,
    expected_settings_revision: u64,
    expected_account_revision: u64,
) -> Result<SettingsViewState, String> {
    let (state, _, _) = save_app_settings_inner(
        app,
        service.inner().clone(),
        settings_service.inner().clone(),
        notifications.inner().clone(),
        settings,
        expected_settings_revision,
        expected_account_revision,
        SettingsSaveMode::Normal,
    )
    .await?;
    Ok(state)
}

#[allow(clippy::too_many_arguments)]
async fn save_app_settings_inner(
    app: AppHandle,
    service: Arc<ProviderService>,
    settings_service: Arc<SettingsService>,
    notifications: Arc<NotificationEvaluator>,
    settings: AppSettings,
    expected_settings_revision: u64,
    expected_account_revision: u64,
    mode: SettingsSaveMode,
) -> Result<(SettingsViewState, Vec<String>, CredentialDetectionPlan), String> {
    let command_guard = settings_service.lock_command_mutation().await;
    let previous = settings_service.get();
    // Launch at login is never stored: the OS entry is the only state. If it can't be read, the view showed `false`.
    let previous_autostart = autostart_is_enabled(&app).unwrap_or(false);
    let updated = save_with_os_changes(
        &app,
        &previous,
        previous_autostart,
        settings,
        |settings| match mode {
            SettingsSaveMode::Normal => settings_service.update_from_view(
                settings,
                expected_settings_revision,
                expected_account_revision,
            ),
            SettingsSaveMode::ResetAll => settings_service.reset_all_from_view(
                settings,
                expected_settings_revision,
                expected_account_revision,
            ),
        },
    )?;
    if previous.log_level != updated.log_level {
        crate::logging::set_level(updated.log_level);
        crate::app_info!(
            "config",
            "log level changed to {}",
            updated.log_level.log_label()
        );
    }
    if previous.theme != updated.theme {
        if let Some(window) = app.get_webview_window(crate::window::MAIN_WINDOW) {
            if crate::window::apply_panel_surface(&window, updated.theme).is_err() {
                crate::app_warn!("window", "panel surface theme could not be applied");
            }
        }
    }
    crate::app_debug!("config", "application settings persisted");
    tray_presentation::update(
        &app,
        &service.state(),
        &updated,
        settings_service.registry(),
    );
    let _ = app.emit(
        "settings-state",
        settings_view_state(&app, &settings_service),
    );

    let newly_enabled = newly_enabled_provider_ids(&previous, &updated);
    let credential_detection_plan = settings_service.reset_detection_plan();
    drop(command_guard);
    if matches!(mode, SettingsSaveMode::Normal) && !newly_enabled.is_empty() {
        refresh_and_publish(
            &app,
            &service,
            &settings_service,
            &notifications,
            &newly_enabled,
        )
        .await;
    }
    Ok((
        settings_view_state(&app, &settings_service),
        newly_enabled,
        credential_detection_plan,
    ))
}

/// The OS state a settings save changes before the settings are persisted.
trait SettingsOs {
    fn change_shortcut(&self, previous: Option<&str>, next: Option<&str>) -> Result<(), String>;
    fn set_autostart(&self, enabled: bool) -> Result<(), String>;
    fn apply_window_mode(&self, mode: WindowMode) -> Result<(), String>;
}

impl SettingsOs for AppHandle {
    fn change_shortcut(&self, previous: Option<&str>, next: Option<&str>) -> Result<(), String> {
        apply_shortcut_change(self, previous, next)
    }

    fn set_autostart(&self, enabled: bool) -> Result<(), String> {
        set_autostart(self, enabled)
    }

    fn apply_window_mode(&self, mode: WindowMode) -> Result<(), String> {
        crate::window::apply_window_mode(&crate::window::main_window(self)?, mode, false)
    }
}

fn save_with_os_changes(
    os: &impl SettingsOs,
    previous: &AppSettings,
    previous_autostart: bool,
    settings: AppSettings,
    persist: impl FnOnce(AppSettings) -> Result<AppSettings, String>,
) -> Result<AppSettings, String> {
    let next_shortcut = settings.global_shortcut.clone();
    let autostart_changed = previous_autostart != settings.launch_at_login;
    let window_mode_changed = previous.window_mode != settings.window_mode;
    os.change_shortcut(
        previous.global_shortcut.as_deref(),
        next_shortcut.as_deref(),
    )?;
    let rollback = |autostart_applied: bool, window_mode_applied: bool| {
        if autostart_applied {
            let _ = os.set_autostart(previous_autostart);
        }
        let _ = os.change_shortcut(
            next_shortcut.as_deref(),
            previous.global_shortcut.as_deref(),
        );
        if window_mode_applied {
            let _ = os.apply_window_mode(previous.window_mode);
        }
    };
    if autostart_changed {
        os.set_autostart(settings.launch_at_login)
            .inspect_err(|_| rollback(false, false))?;
    }
    if window_mode_changed {
        os.apply_window_mode(settings.window_mode)
            .inspect_err(|_| rollback(autostart_changed, false))?;
    }
    persist(settings).inspect_err(|_| {
        crate::app_error!("config", "settings could not be persisted");
        rollback(autostart_changed, window_mode_changed);
    })
}

#[tauri::command]
pub async fn reset_customization(
    app: AppHandle,
    registry: State<'_, Arc<ProviderRegistry>>,
    service: State<'_, Arc<ProviderService>>,
    settings: State<'_, Arc<SettingsService>>,
    notifications: State<'_, Arc<NotificationEvaluator>>,
    expected_settings_revision: u64,
    expected_account_revision: u64,
) -> Result<SettingsViewState, String> {
    crate::app_info!("config", "reset all customization requested");
    let command_guard = settings.lock_command_mutation().await;
    let previous = settings.get();
    let mut next = previous.clone();
    let detected_before_reset = next
        .providers
        .iter()
        .filter(|provider| provider.detected)
        .map(|provider| provider.id.clone())
        .collect::<HashSet<_>>();
    next.providers = settings.default_settings(&detected_before_reset).providers;
    next.detection_notice_dismissed = false;
    let next =
        settings.update_from_view(next, expected_settings_revision, expected_account_revision)?;
    let newly_enabled = newly_enabled_provider_ids(&previous, &next);
    let credential_detection_plan = settings.reset_detection_plan();
    tray_presentation::update(&app, &service.state(), &next, settings.registry());
    let state = settings_view_state(&app, &settings);
    let _ = app.emit("settings-state", &state);
    drop(command_guard);
    spawn_provider_reseed(
        app,
        registry.inner().clone(),
        service.inner().clone(),
        settings.inner().clone(),
        notifications.inner().clone(),
        credential_detection_plan,
        newly_enabled,
    );
    Ok(state)
}

#[tauri::command]
pub async fn reset_all_settings(
    app: AppHandle,
    registry: State<'_, Arc<ProviderRegistry>>,
    service: State<'_, Arc<ProviderService>>,
    settings: State<'_, Arc<SettingsService>>,
    notifications: State<'_, Arc<NotificationEvaluator>>,
    expected_settings_revision: u64,
    expected_account_revision: u64,
) -> Result<SettingsViewState, String> {
    crate::app_info!("config", "reset all settings requested");
    let panel = app.state::<Arc<PanelResizeSession>>().inner().clone();
    let panel_reset = panel.begin_automatic_reset()?;
    let defaults = settings.reset_defaults();

    let result = save_app_settings_inner(
        app.clone(),
        service.inner().clone(),
        settings.inner().clone(),
        notifications.inner().clone(),
        defaults,
        expected_settings_revision,
        expected_account_revision,
        SettingsSaveMode::ResetAll,
    )
    .await;
    let (state, newly_enabled, credential_detection_plan) = match result {
        Ok(result) => result,
        Err(error) => {
            if let Err(rollback_error) = panel.rollback_automatic_reset(panel_reset) {
                crate::app_error!(
                    "config",
                    "panel state could not be restored after reset failure"
                );
                return Err(format!("{error} {rollback_error}"));
            }
            return Err(error);
        }
    };

    spawn_provider_reseed(
        app,
        registry.inner().clone(),
        service.inner().clone(),
        settings.inner().clone(),
        notifications.inner().clone(),
        credential_detection_plan,
        newly_enabled,
    );
    Ok(state)
}

/// Probes local credentials, then applies and publishes the result under the command lock.
/// Returns the providers the probe newly enabled.
pub(crate) async fn detect_and_apply_credentials(
    app: &AppHandle,
    registry: Arc<ProviderRegistry>,
    service: &ProviderService,
    settings: &SettingsService,
    plan: &CredentialDetectionPlan,
    on_applied: impl FnOnce(&CredentialProbeResults, &CredentialDetectionOutcome),
) -> Result<Vec<String>, String> {
    let detected = detect_local_credentials(registry, plan.provider_ids()).await;
    let _command_guard = settings.lock_command_mutation().await;
    let outcome = settings.apply_credential_detection(plan, &detected)?;
    on_applied(&detected, &outcome);
    tray_presentation::update(
        app,
        &service.state(),
        &outcome.settings,
        settings.registry(),
    );
    let _ = app.emit("settings-state", settings_view_state(app, settings));
    Ok(outcome.newly_enabled_provider_ids)
}

/// Force-refreshes the providers, emitting usage state as each completes.
pub(crate) async fn refresh_and_publish(
    app: &AppHandle,
    service: &Arc<ProviderService>,
    settings: &SettingsService,
    notifications: &NotificationEvaluator,
    provider_ids: &[String],
) {
    let progress_app = app.clone();
    let state = service
        .refresh_enabled_with_progress(provider_ids, true, move |state| {
            let _ = progress_app.emit("usage-state", state);
        })
        .await;
    let _ = app.emit("usage-state", &state);
    finish_refresh(app, &state, settings, notifications);
}

fn spawn_provider_reseed(
    app: AppHandle,
    registry: Arc<ProviderRegistry>,
    service: Arc<ProviderService>,
    settings: Arc<SettingsService>,
    notifications: Arc<NotificationEvaluator>,
    plan: CredentialDetectionPlan,
    mut refresh_provider_ids: Vec<String>,
) {
    tauri::async_runtime::spawn(async move {
        match detect_and_apply_credentials(&app, registry, &service, &settings, &plan, |_, _| {})
            .await
        {
            Ok(newly_enabled) => {
                for provider_id in newly_enabled {
                    if !refresh_provider_ids.contains(&provider_id) {
                        refresh_provider_ids.push(provider_id);
                    }
                }
            }
            Err(_) => {
                crate::app_warn!(
                    "config",
                    "provider detection after reset could not be saved"
                );
            }
        }
        let enabled = settings
            .enabled_provider_ids()
            .into_iter()
            .collect::<HashSet<_>>();
        refresh_provider_ids.retain(|provider_id| enabled.contains(provider_id));
        if refresh_provider_ids.is_empty() {
            return;
        }
        refresh_and_publish(
            &app,
            &service,
            &settings,
            &notifications,
            &refresh_provider_ids,
        )
        .await;
        let _ = app.emit("settings-state", settings_view_state(&app, &settings));
    });
}

fn newly_enabled_provider_ids(previous: &AppSettings, next: &AppSettings) -> Vec<String> {
    next.providers
        .iter()
        .filter(|provider| {
            provider.enabled
                && !previous
                    .providers
                    .iter()
                    .any(|old| old.id == provider.id && old.enabled)
        })
        .map(|provider| provider.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::newly_enabled_provider_ids;
    use crate::models::{AppSettings, ProviderLayout};

    fn provider(id: &str, enabled: bool) -> ProviderLayout {
        ProviderLayout {
            id: id.to_owned(),
            enabled,
            detected: true,
            expanded: false,
            metrics: Vec::new(),
        }
    }

    #[test]
    fn newly_enabled_providers_exclude_unchanged_and_disabled_entries() {
        let previous = AppSettings {
            providers: vec![provider("codex", true), provider("cursor", false)],
            ..AppSettings::default()
        };
        let next = AppSettings {
            providers: vec![
                provider("codex", true),
                provider("cursor", true),
                provider("claude", true),
                provider("disabled", false),
            ],
            ..AppSettings::default()
        };

        assert_eq!(
            newly_enabled_provider_ids(&previous, &next),
            vec!["cursor".to_owned(), "claude".to_owned()]
        );
    }

    use super::{save_with_os_changes, SettingsOs};
    use crate::models::WindowMode;
    use std::cell::RefCell;

    #[derive(Default)]
    struct FakeOs {
        calls: RefCell<Vec<String>>,
        failing: Vec<&'static str>,
    }

    impl FakeOs {
        fn record(&self, call: String) -> Result<(), String> {
            let failed = self.failing.iter().any(|failing| *failing == call);
            self.calls.borrow_mut().push(call.clone());
            if failed {
                Err(call)
            } else {
                Ok(())
            }
        }
    }

    impl SettingsOs for FakeOs {
        fn change_shortcut(
            &self,
            previous: Option<&str>,
            next: Option<&str>,
        ) -> Result<(), String> {
            self.record(format!(
                "shortcut {}>{}",
                previous.unwrap_or("none"),
                next.unwrap_or("none")
            ))
        }

        fn set_autostart(&self, enabled: bool) -> Result<(), String> {
            self.record(format!("autostart {enabled}"))
        }

        fn apply_window_mode(&self, mode: WindowMode) -> Result<(), String> {
            self.record(format!("window {mode:?}"))
        }
    }

    /// Saves a change of shortcut, launch at login and window mode; `failing` calls return errors.
    fn save(failing: &[&'static str]) -> (Result<AppSettings, String>, Vec<String>) {
        let previous = AppSettings {
            global_shortcut: Some("A".to_owned()),
            window_mode: WindowMode::Popup,
            ..AppSettings::default()
        };
        let next = AppSettings {
            global_shortcut: Some("B".to_owned()),
            window_mode: WindowMode::Floating,
            launch_at_login: true,
            ..AppSettings::default()
        };
        let os = FakeOs {
            failing: failing.to_vec(),
            ..FakeOs::default()
        };
        let result = save_with_os_changes(&os, &previous, false, next, |settings| {
            os.record("persist".to_owned()).map(|()| settings)
        });
        (result, os.calls.into_inner())
    }

    const APPLY: [&str; 4] = [
        "shortcut A>B",
        "autostart true",
        "window Floating",
        "persist",
    ];

    #[test]
    fn a_successful_save_applies_the_os_changes_before_persisting() {
        let (result, calls) = save(&[]);

        assert!(result.is_ok());
        assert_eq!(calls, APPLY);
    }

    #[test]
    fn a_rejected_shortcut_stops_the_save() {
        let (result, calls) = save(&["shortcut A>B"]);

        assert_eq!(result.unwrap_err(), "shortcut A>B");
        assert_eq!(calls, APPLY[..1]);
    }

    #[test]
    fn each_failed_step_rolls_back_only_the_earlier_ones_in_order() {
        for (failing, rollback) in [
            (1, &["shortcut B>A"][..]),
            (2, &["autostart false", "shortcut B>A"][..]),
            (3, &["autostart false", "shortcut B>A", "window Popup"][..]),
        ] {
            let (result, calls) = save(&[APPLY[failing]]);

            assert_eq!(result.unwrap_err(), APPLY[failing]);
            assert_eq!(calls, [&APPLY[..=failing], rollback].concat());
        }
    }

    #[test]
    fn a_failed_rollback_step_keeps_the_later_ones_and_the_original_error() {
        let (result, calls) = save(&["persist", "autostart false", "shortcut B>A"]);

        assert_eq!(result.unwrap_err(), "persist");
        assert_eq!(
            calls[APPLY.len()..],
            ["autostart false", "shortcut B>A", "window Popup"]
        );
    }

    #[test]
    fn unchanged_launch_at_login_and_window_mode_are_left_alone() {
        let previous = AppSettings::default();
        let next = AppSettings {
            global_shortcut: Some("B".to_owned()),
            ..previous.clone()
        };
        let os = FakeOs::default();
        let result = save_with_os_changes(&os, &previous, next.launch_at_login, next, |_| {
            Err("persist".to_owned())
        });

        assert_eq!(result.unwrap_err(), "persist");
        assert_eq!(
            os.calls.into_inner(),
            ["shortcut none>B", "shortcut B>none"]
        );
    }
}

#[tauri::command]
pub async fn reset_provider_customization(
    app: AppHandle,
    service: State<'_, Arc<ProviderService>>,
    settings: State<'_, Arc<SettingsService>>,
    provider_id: String,
    expected_settings_revision: u64,
    expected_account_revision: u64,
) -> Result<SettingsViewState, String> {
    crate::app_info!("config", "provider customization reset for {provider_id}");
    let command_guard = settings.lock_command_mutation().await;
    let updated = settings.reset_provider(
        &provider_id,
        expected_settings_revision,
        expected_account_revision,
    )?;
    tray_presentation::update(&app, &service.state(), &updated, settings.registry());
    let state = settings_view_state(&app, &settings);
    let _ = app.emit("settings-state", &state);
    drop(command_guard);
    Ok(state)
}

#[tauri::command]
pub fn request_notification_permission(
    app: AppHandle,
    settings: State<'_, Arc<SettingsService>>,
) -> SettingsViewState {
    crate::app_info!("notifications", "notification permission requested");
    let error = app
        .notification()
        .request_permission()
        .err()
        .map(|_| "Notification permission could not be requested.".to_owned());
    if error.is_some() {
        crate::app_error!("notifications", "notification permission request failed");
    }
    settings.view_state(
        notification_permission(&app),
        error,
        app.state::<DesktopIntegration>().tray_available(),
        app.state::<DesktopIntegration>().platform_summary(),
    )
}

#[tauri::command]
pub fn open_notification_settings() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let result = child_process::background_command("explorer.exe")
        .arg("ms-settings:notifications")
        .spawn();
    #[cfg(target_os = "macos")]
    let result = child_process::background_command("open")
        .arg("x-apple.systempreferences:com.apple.Notifications-Settings.extension")
        .spawn();
    #[cfg(target_os = "linux")]
    let result = [
        ("gnome-control-center", "notifications"),
        ("systemsettings", "kcm_notifications"),
        ("systemsettings5", "kcm_notifications"),
    ]
    .into_iter()
    .find_map(|(program, argument)| {
        child_process::background_command(program)
            .arg(argument)
            .spawn()
            .ok()
    })
    .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "settings unavailable"));

    result
        .map(|_| ())
        .map_err(|_| "Notification settings could not be opened on this system.".to_owned())
}

#[tauri::command]
pub fn get_log_path() -> String {
    crate::logging::log_path().to_string_lossy().into_owned()
}

#[tauri::command]
pub fn open_log_folder(app: AppHandle) -> Result<(), String> {
    let path = crate::logging::log_path();
    let result = if path.is_file() {
        app.opener().reveal_item_in_dir(&path)
    } else if let Some(parent) = path.parent() {
        app.opener()
            .open_path(parent.to_string_lossy(), None::<&str>)
    } else {
        return Err("The Quotametro log folder is unavailable.".to_owned());
    };
    result
        .inspect(|_| crate::app_debug!("config", "log folder opened"))
        .map_err(|_| {
            crate::app_warn!("config", "log folder could not be opened");
            "The Quotametro log folder could not be opened.".to_owned()
        })
}

pub(crate) fn settings_view_state(app: &AppHandle, service: &SettingsService) -> SettingsViewState {
    let (autostart, mut integration_error) = match autostart_is_enabled(app) {
        Ok(enabled) => (Some(enabled), None),
        Err(_) => (
            None,
            Some("Launch at login status could not be read.".to_owned()),
        ),
    };
    if let Some(shortcut) = service.get().global_shortcut {
        if !app.global_shortcut().is_registered(shortcut.as_str()) {
            integration_error =
                Some("The saved global shortcut is currently unavailable.".to_owned());
        }
    }
    let mut state = service.view_state(
        notification_permission(app),
        integration_error,
        app.state::<DesktopIntegration>().tray_available(),
        app.state::<DesktopIntegration>().platform_summary(),
    );
    if let Some(enabled) = autostart {
        state.settings.launch_at_login = enabled;
    }
    state
}

pub(crate) fn emit_settings_if_account_changed(
    app: &AppHandle,
    service: &SettingsService,
    observed_revision: &AtomicU64,
) {
    let revision = service.account_revision();
    if observed_revision.swap(revision, Ordering::SeqCst) != revision {
        let _ = app.emit("settings-state", settings_view_state(app, service));
    }
}
