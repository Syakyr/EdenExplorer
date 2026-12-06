//! Linux drag & drop backend. Outbound native drags would need the
//! xdg-desktop-portal / wl_data_device machinery; until then Eden still
//! handles inbound drops through egui's raw input, and internal moves fall
//! back to the in-app drag state.

use crate::gui::dragdrop::{DragDropBackend, DropTargets, NativeDropCommand};
use std::path::PathBuf;

pub struct NullDragDropBackend;

impl DragDropBackend for NullDragDropBackend {
    fn begin_file_drag(&self, _paths: &[PathBuf]) -> bool {
        false
    }

    fn is_drag_active(&self) -> bool {
        false
    }

    fn is_inbound_drag_active(&self) -> bool {
        false
    }

    fn hovered_drop_target(&self) -> Option<PathBuf> {
        None
    }

    fn set_scale_factor(&self, _scale_factor: f32) {}

    fn update_drop_targets(&self, _targets: DropTargets) {}

    fn poll_command(&self) -> Option<NativeDropCommand> {
        None
    }
}
