//! Linux clipboard backend. Putting file lists on the X11/Wayland clipboard
//! needs the `text/uri-list` selection protocol (or xdg-desktop-portal);
//! until then copy/paste of files reports failure and Eden's own drag & drop
//! plus in-app copy remain the file-moving paths. Text copy is a follow-up
//! (arboard or wl-copy/xclip shell-out).

use super::ClipboardFileRead;
use crate::platform::WindowHandle;
use std::path::PathBuf;

pub fn clear_clipboard_files(_hwnd: Option<WindowHandle>) {}

pub fn set_clipboard_files(_hwnd: Option<WindowHandle>, _paths: &[PathBuf], _cut: bool) -> bool {
    false
}

pub fn read_clipboard_files() -> ClipboardFileRead {
    ClipboardFileRead::Unavailable
}

pub fn is_clipboard_cut() -> bool {
    false
}

pub fn copy_text_to_clipboard(_hwnd: Option<WindowHandle>, _text: &str) -> bool {
    false
}
