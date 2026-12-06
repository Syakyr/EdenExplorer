//! Windows backend. Thin wrappers around the Win32 calls Eden needs before
//! and around window creation; anything shell-level stays in `core` until it
//! earns a facade entry.

use std::os::windows::ffi::OsStrExt;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, MB_ICONERROR, MB_OK, MessageBoxW, SM_CXSCREEN, SM_CYSCREEN,
};
use windows::core::PCWSTR;

/// Initialize COM on the main thread. The shell APIs Eden uses (thumbnail
/// cache, drag-drop, context menus) require it before any window exists.
pub fn init_os_services() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

/// Eden draws its own caption buttons and drops native decorations on
/// Windows (see `gui::windows::windowsoverrides`). Other platforms keep the
/// compositor's decorations.
pub fn custom_chrome() -> bool {
    true
}

/// Primary monitor size in physical pixels, queried before the window
/// exists, for centering and fullscreen sizing.
pub fn screen_size() -> (f32, f32) {
    let w = unsafe { GetSystemMetrics(SM_CXSCREEN) } as f32;
    let h = unsafe { GetSystemMetrics(SM_CYSCREEN) } as f32;
    (w, h)
}

/// Modal error before the window loop exists.
pub fn show_fatal_error(message: &str) {
    let text: Vec<u16> = std::ffi::OsStr::new(message)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let title: Vec<u16> = std::ffi::OsStr::new("EdenExplorer")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}
