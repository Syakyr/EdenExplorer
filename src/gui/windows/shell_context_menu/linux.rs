//! Linux shell context menu backend. Windows shell verbs come from COM
//! (`SHCreateDefaultContextMenu`) and have no counterpart here, so the menu
//! is empty and Eden's own actions carry the right-click menu.

use super::{ShellContextMenuItem, ShellMenuResult};
use crate::platform::WindowHandle;
use std::path::PathBuf;

pub struct ShellContextMenu {
    items: Vec<ShellContextMenuItem>,
}

impl ShellContextMenu {
    pub fn for_paths(_paths: &[PathBuf], _hwnd: WindowHandle) -> ShellMenuResult<Self> {
        Ok(Self { items: Vec::new() })
    }

    pub fn items(&self) -> &[ShellContextMenuItem] {
        &self.items
    }

    pub fn invoke(&self, _hwnd: WindowHandle, _id: u32) -> ShellMenuResult<()> {
        Ok(())
    }

    pub fn invoke_item(
        &self,
        _hwnd: WindowHandle,
        _item: &ShellContextMenuItem,
    ) -> ShellMenuResult<()> {
        Ok(())
    }

    /// No native menu to show; Eden draws its own popup.
    pub fn show_native(&self, _hwnd: WindowHandle) -> ShellMenuResult<()> {
        Ok(())
    }
}
