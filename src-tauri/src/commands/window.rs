use tauri::{AppHandle, Manager};

use crate::{
    desktop_integration::DesktopIntegration,
    window::{
        fit_panel_to_content as fit_native_panel_to_content, hide_main_window,
        lock_native_panel_resize_axis, main_window, panel_height_bounds, panel_resize_edge,
        prepare_native_panel_resize, quit, set_manual_panel_height, PanelHeightBounds,
        PanelHeightMode, PanelResizeEdge, PanelResizeSession, MAIN_WINDOW,
    },
};

#[tauri::command]
pub fn dismiss_main_window(app: AppHandle) {
    let integration = app.state::<DesktopIntegration>();
    if integration.exits_on_close() {
        quit(&app);
    } else if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        hide_main_window(&window);
    }
}

#[tauri::command]
pub fn get_panel_resize_edge(app: AppHandle) -> Result<PanelResizeEdge, String> {
    let window = main_window(&app)?;
    panel_resize_edge(&window)
}

#[tauri::command]
pub fn get_panel_height_mode(app: AppHandle) -> PanelHeightMode {
    app.state::<std::sync::Arc<PanelResizeSession>>().mode()
}

#[tauri::command]
pub fn fit_panel_to_content(app: AppHandle, height: u32) -> Result<bool, String> {
    let window = main_window(&app)?;
    fit_native_panel_to_content(&window, height.max(1))
}

#[tauri::command]
pub fn set_panel_height_automatic(app: AppHandle) -> Result<(), String> {
    app.state::<std::sync::Arc<PanelResizeSession>>()
        .set_automatic()
}

#[tauri::command]
pub fn get_panel_height_bounds(app: AppHandle) -> Result<PanelHeightBounds, String> {
    let window = main_window(&app)?;
    panel_height_bounds(&window)
}

#[tauri::command]
pub fn set_panel_height_manual(app: AppHandle, adjustment: Option<i32>) -> Result<(), String> {
    let window = main_window(&app)?;
    set_manual_panel_height(&window, adjustment)
}

#[tauri::command]
pub fn begin_panel_resize(app: AppHandle) -> Result<PanelResizeEdge, String> {
    let window = main_window(&app)?;
    prepare_native_panel_resize(&window)
}

#[tauri::command]
pub fn lock_panel_resize_axis(app: AppHandle) -> Result<(), String> {
    let window = main_window(&app)?;
    lock_native_panel_resize_axis(&window)
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    quit(&app);
}
