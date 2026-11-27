//! Windows.

use crate::geometry::{Rect, Size};
use crate::ids::WindowId;
use crate::ids::WorkspaceId;

/// What sort of thing this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowKind {
    /// Arranged by the window manager.
    #[default]
    Tiled,
    /// Moved around by the user.
    Floating,
    /// Not a window at all: the menu bar, the dock, the island.
    Panel,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowState {
    pub id: WindowId,
    /// The application's identifier, such as `org.mozilla.firefox`.
    pub app_id: String,
    pub title: String,
    pub kind: WindowKind,
    /// The size the application asked for.
    pub size: Size,
    pub workspace: WorkspaceId,
    pub focused: bool,
    pub fullscreen: bool,
    pub minimized: bool,
}

impl WindowState {
    /// Whether the window manager arranges this window.
    pub fn is_tiled(&self) -> bool {
        matches!(self.kind, WindowKind::Tiled)
    }

    /// Whether this is one of the shell's own panels.
    pub fn is_panel(&self) -> bool {
        matches!(self.kind, WindowKind::Panel)
    }
}

/// Where a window ended up, and at what scale.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WindowGeometry {
    pub rect: Rect,
    pub scale: f32,
}

impl WindowGeometry {
    pub fn new(rect: Rect, scale: f32) -> Self {
        Self { rect, scale }
    }
}
