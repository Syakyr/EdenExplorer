//! Window-override facade. The platform-independent parts (caption metrics,
//! dialog clamping, the shared egui `Context` background workers repaint
//! through, the clipboard dirty flag) live here; everything that touches the
//! OS window lives in the `cfg`-selected backend.

use eframe::egui;
use egui::Context;
use std::sync::RwLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Title-bar caption button metrics in logical pixels (100% scale). Shared by
/// the drawing code, the layouts that reserve room for the buttons, and the
/// `WM_NCHITTEST` handling so they can never drift apart.
pub const CAPTION_BUTTON_WIDTH: f32 = 45.0;
pub const CAPTION_BUTTON_HEIGHT: f32 = 26.0;
pub const CAPTION_BUTTON_COUNT: f32 = 3.0;
pub const CAPTION_CONTROLS_WIDTH: f32 = CAPTION_BUTTON_WIDTH * CAPTION_BUTTON_COUNT;
pub const TITLE_BAR_HEIGHT: f32 = 32.0;

/// Smallest gap kept between a dialog and the edges of the window.
const DIALOG_WINDOW_MARGIN: f32 = 40.0;

/// Clamp a dialog's fixed size so it still fits inside a small window.
pub fn clamp_dialog_size(size: [f32; 2], available: egui::Vec2) -> [f32; 2] {
    [
        size[0].min((available.x - DIALOG_WINDOW_MARGIN).max(0.0)),
        size[1].min((available.y - DIALOG_WINDOW_MARGIN).max(0.0)),
    ]
}

lazy_static::lazy_static! {
    static ref EGUI_CTX: RwLock<Option<Context>> = RwLock::new(None);
}

static CLIPBOARD_DIRTY: AtomicBool = AtomicBool::new(true);

pub fn set_egui_ctx(ctx: &Context) {
    if let Ok(mut guard) = EGUI_CTX.write() {
        *guard = Some(ctx.clone());
    }
}

/// Run `f` with the shared `Context`, if `set_egui_ctx` has run.
pub fn with_egui_ctx(f: impl FnOnce(&Context)) {
    if let Ok(guard) = EGUI_CTX.read() {
        if let Some(ctx) = guard.as_ref() {
            f(ctx);
        }
    }
}

pub fn request_repaint() {
    with_egui_ctx(|ctx| ctx.request_repaint());
}

/// For workers that report progress many times a second: wait for the next
/// animation frame instead of repainting on every report.
pub fn request_animation_frame() {
    with_egui_ctx(|ctx| crate::core::utils::widgets::request_animation_frame(ctx));
}

pub fn consume_clipboard_dirty() -> bool {
    CLIPBOARD_DIRTY.swap(false, Ordering::AcqRel)
}

pub fn mark_clipboard_dirty() {
    CLIPBOARD_DIRTY.store(true, Ordering::Release);
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod win;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
pub use win::*;

#[cfg(test)]
mod tests {
    use super::clamp_dialog_size;

    #[test]
    fn dialog_size_is_clamped_to_window() {
        let small = eframe::egui::vec2(600.0, 400.0);
        assert_eq!(clamp_dialog_size([600.0, 550.0], small), [560.0, 360.0]);
        let big = eframe::egui::vec2(1920.0, 1080.0);
        assert_eq!(clamp_dialog_size([600.0, 550.0], big), [600.0, 550.0]);
    }
}
