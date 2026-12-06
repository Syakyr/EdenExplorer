//! Linux window-override backend. The compositor (COSMIC included) owns
//! decorations, sizing and theming, so the Win32 hooks here have no
//! counterpart. Most functions are deliberate no-ops; the ones that map to
//! egui viewport commands are implemented.

use crate::core::i18n::I18n;
use crate::core::indexer::WindowSizeMode;
use crate::gui::theme::ThemePalette;
use crate::platform::WindowHandle;
use eframe::egui;

/// No window subclassing: the compositor handles the frame, clipboard
/// watching and close handling.
pub unsafe fn install_wndproc(_hwnd: WindowHandle) -> Result<(), String> {
    Ok(())
}

/// Persisting the window rectangle needs the real window geometry, which
/// winit does not expose without an event hook. Nothing to save yet.
pub fn save_manual_window_size(_hwnd: WindowHandle) {}

/// Native decorations follow the system theme; there is no per-window DWM
/// color to set.
pub fn apply_window_theme(_hwnd: WindowHandle, _palette: &ThemePalette) {}

pub fn apply_window_override(_hwnd: WindowHandle, _palette: &ThemePalette) {}

/// Caption buttons come from the compositor with native decorations, so Eden
/// draws none of its own.
pub fn handle_draw_windows_buttons(
    _i18n: &I18n,
    _ui: &mut egui::Ui,
    _hwnd: Option<WindowHandle>,
    _palette: &ThemePalette,
) {
}

/// Maximise/restore through an egui viewport command. The current state is
/// not tracked, so this maximises; a real toggle needs the maximised state
/// fed back from a winit event.
pub fn toggle_window_fullscreen(_hwnd: WindowHandle) {
    super::with_egui_ctx(|ctx| {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
    });
}

/// winit owns the window; there is no Win32 handle to extract.
pub fn get_hwnd_from_frame(_frame: &eframe::Frame) -> Option<WindowHandle> {
    None
}

/// The compositor clamps windows to the output work area itself.
pub fn clamp_window_to_monitor_work_area(_hwnd: WindowHandle) {}

pub fn set_window_mode(hwnd: WindowHandle, mode: &WindowSizeMode) {
    match mode {
        WindowSizeMode::FullScreen => super::with_egui_ctx(|ctx| {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }),
        // Custom geometry is applied at startup from the saved settings;
        // live resizing needs a winit window hook.
        WindowSizeMode::Custom { .. } => {}
    }
    let _ = hwnd;
}

pub fn set_window_position(_hwnd: WindowHandle, _x: i32, _y: i32) {}

pub fn set_window_size_keep_origin(_hwnd: WindowHandle, _width: f32, _height: f32) {}
