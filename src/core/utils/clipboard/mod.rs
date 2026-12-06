//! Clipboard backend selection. The file-read result enum is shared; the
//! Win32 clipboard implementation is Windows-only and Linux gets stubs
//! until a portal/X11/Wayland backend lands.

use std::path::PathBuf;

pub enum ClipboardFileRead {
    Files(Vec<PathBuf>),
    Empty,
    Unavailable,
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod win;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
pub use win::*;
