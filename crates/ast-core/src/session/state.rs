//! The whole session in one struct.

use crate::geometry::Size;
use crate::ids::WorkspaceId;
use crate::session::focus::FocusState;
use crate::session::output::OutputState;
use crate::session::window::WindowState;
use crate::session::workspace::Workspace;

#[derive(Debug, Clone, Default)]
pub struct SessionState {
    /// Every window, in no particular order.
    pub windows: Vec<WindowState>,
    /// Every screen.
    pub outputs: Vec<OutputState>,
    /// Every workspace.
    pub workspaces: Vec<Workspace>,
    /// Which window has focus.
    pub focus: FocusState,
    /// The workspace the user is on.
    pub active_workspace: WorkspaceId,
}

impl SessionState {
    /// A session with one workspace and nothing in it.
    pub fn new() -> Self {
        Self {
            workspaces: vec![Workspace::new(WorkspaceId::new(0), 1)],
            ..Default::default()
        }
    }

    /// The windows on the active workspace.
    pub fn visible_windows(&self) -> impl Iterator<Item = &WindowState> {
        self.windows
            .iter()
            .filter(move |w| w.workspace == self.active_workspace && !w.minimized)
    }

    /// The windows that the window manager arranges. Floating windows are
    /// arranged by the user, so they are not part of the tiling.
    pub fn tiled_windows(&self) -> impl Iterator<Item = &WindowState> {
        self.visible_windows().filter(|w| w.is_tiled())
    }

    /// The primary screen, or the first one.
    pub fn primary_output(&self) -> Option<&OutputState> {
        self.outputs
            .iter()
            .find(|o| o.primary)
            .or_else(|| self.outputs.first())
    }

    /// The total size of every screen.
    pub fn total_output_area(&self) -> Size {
        let width = self.outputs.iter().map(|o| o.size.width).sum();
        let height = self.outputs.iter().map(|o| o.size.height).sum();
        Size::new(width, height)
    }

    /// Find a window by id.
    pub fn window(&self, id: crate::ids::WindowId) -> Option<&WindowState> {
        self.windows.iter().find(|w| w.id == id)
    }

    /// Find a window by id, for changing it.
    pub fn window_mut(&mut self, id: crate::ids::WindowId) -> Option<&mut WindowState> {
        self.windows.iter_mut().find(|w| w.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::WindowId;
    use crate::session::window::WindowKind;

    #[test]
    fn new_has_one_workspace() {
        let state = SessionState::new();
        assert_eq!(state.workspaces.len(), 1);
        assert_eq!(state.active_workspace, WorkspaceId::new(0));
    }

    #[test]
    fn visible_windows_follow_the_active_workspace() {
        let mut state = SessionState::new();
        state.windows.push(WindowState {
            id: WindowId::new(1),
            app_id: "a".into(),
            title: "A".into(),
            kind: WindowKind::Tiled,
            size: Size::new(100, 100),
            workspace: WorkspaceId::new(0),
            focused: false,
            fullscreen: false,
            minimized: false,
        });
        state.windows.push(WindowState {
            id: WindowId::new(2),
            app_id: "b".into(),
            title: "B".into(),
            kind: WindowKind::Tiled,
            size: Size::new(100, 100),
            workspace: WorkspaceId::new(1),
            focused: false,
            fullscreen: false,
            minimized: false,
        });
        assert_eq!(state.visible_windows().count(), 1);
    }

    #[test]
    fn minimized_windows_are_not_visible() {
        let mut state = SessionState::new();
        state.windows.push(WindowState {
            id: WindowId::new(1),
            app_id: "a".into(),
            title: "A".into(),
            kind: WindowKind::Tiled,
            size: Size::new(100, 100),
            workspace: WorkspaceId::new(0),
            focused: false,
            fullscreen: false,
            minimized: true,
        });
        assert_eq!(state.visible_windows().count(), 0);
    }
}
