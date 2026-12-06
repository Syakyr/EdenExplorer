//! Drag & drop backend selection. The `DragDropBackend` trait itself lives
//! in `crate::gui::dragdrop` and is platform-neutral; this module picks the
//! implementation. Inbound file drops work everywhere through egui's raw
//! input (`ui.ctx().input().dropped_files`); only the native outbound drag
//! needs a backend.

use crate::gui::dragdrop::DragDropBackend;
use crate::platform::WindowHandle;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod win;

/// Create the backend for the main window. `hwnd` is `Some` from the first
/// frame onward on Windows; on Linux it is always an opaque handle.
pub fn new_backend(hwnd: Option<WindowHandle>) -> Box<dyn DragDropBackend> {
    #[cfg(windows)]
    {
        Box::new(win::WindowsDragDropBackend::new(hwnd))
    }
    #[cfg(target_os = "linux")]
    {
        let _ = hwnd;
        Box::new(linux::NullDragDropBackend)
    }
}
