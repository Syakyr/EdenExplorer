//! Shell context menu facade. The item tree is platform-neutral; the menu
//! source itself is the Windows COM shell backend, or an empty Linux
//! backend (shell verbs have no Linux counterpart; Eden's own actions cover
//! the menu).

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct ShellContextMenuItem {
    pub id: u32,
    pub label: String,
    pub disabled: bool,
    pub children: Vec<ShellContextMenuItem>,
    pub send_to_path: Option<PathBuf>,
}

/// Error type shared by the menu API so call sites compile on every target.
#[cfg(windows)]
#[derive(Debug)]
pub enum ShellMenuError {
    Win(windows::core::Error),
}

#[cfg(windows)]
impl From<windows::core::Error> for ShellMenuError {
    fn from(error: windows::core::Error) -> Self {
        Self::Win(error)
    }
}

#[cfg(windows)]
impl std::fmt::Display for ShellMenuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Win(error) => std::fmt::Display::fmt(error, f),
        }
    }
}

/// Linux never produces a menu error; the variants are empty on purpose.
#[cfg(target_os = "linux")]
#[derive(Debug)]
pub enum ShellMenuError {}

#[cfg(target_os = "linux")]
impl std::fmt::Display for ShellMenuError {
    fn fmt(&self, _f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {}
    }
}

pub type ShellMenuResult<T> = Result<T, ShellMenuError>;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod win;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
pub use win::*;
