//! The layout engine.
//!
//! This is the heart of the window manager: given the screens and the
//! windows, work out where each window goes.
//!
//! Every function here is pure. The same input always gives the same output,
//! byte for byte, because the maths is integer-only. That is what lets the
//! compositor run it every frame without worrying about drift.

pub mod floating;
pub mod snap;
pub mod tiling;

use crate::geometry::Rect;
use crate::ids::WindowId;
use crate::session::output::OutputState;
use crate::session::state::SessionState;
use crate::session::window::WindowGeometry;

pub use snap::{SnapLayout, SnapZone};
pub use tiling::SplitDirection;

/// How windows are arranged.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayoutPolicy {
    /// One master window, the rest stacked beside it.
    MasterStack {
        master_ratio: f32,
        split: SplitDirection,
    },
    /// Every window gets an equal share.
    Columns,
    /// Windows do not move. Floating only.
    Freeform,
}

impl Default for LayoutPolicy {
    fn default() -> Self {
        Self::MasterStack {
            master_ratio: 0.6,
            split: SplitDirection::Horizontal,
        }
    }
}

/// Where the windows ended up.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayoutResult {
    /// The geometry of each window.
    pub geometry: Vec<(WindowId, WindowGeometry)>,
    /// The area the floating layer may use.
    pub floating_area: Rect,
}

/// Arrange the windows.
///
/// The result lists only the windows that were placed. A window with no
/// room to live in — because the screen is too small, or the policy is
/// `Freeform` — is left out rather than given a degenerate rectangle.
pub fn compute_layout(state: &SessionState, policy: LayoutPolicy) -> LayoutResult {
    let mut result = LayoutResult::default();

    let Some(output) = state.primary_output() else {
        return result;
    };
    let area = output_area(output);

    let windows: Vec<_> = state.tiled_windows().collect();

    match policy {
        LayoutPolicy::MasterStack {
            master_ratio,
            split,
        } => {
            let rects = tiling::split_master_stack(&area, windows.len(), master_ratio, split);
            for (window, rect) in windows.iter().zip(rects) {
                result
                    .geometry
                    .push((window.id, WindowGeometry::new(rect, output.scale)));
            }
        }
        LayoutPolicy::Columns => {
            let rects = tiling::split_columns(&area, windows.len());
            for (window, rect) in windows.iter().zip(rects) {
                result
                    .geometry
                    .push((window.id, WindowGeometry::new(rect, output.scale)));
            }
        }
        LayoutPolicy::Freeform => {
            // Floating windows are placed by the user. Nothing is tiled.
        }
    }

    result.floating_area = floating::floating_area(&area, policy, windows.len());
    result
}

/// The area a screen's windows live in.
pub fn output_area(output: &OutputState) -> Rect {
    let size = output.logical_size();
    Rect::sized(size.width, size.height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Size;
    use crate::ids::OutputId;
    use crate::session::output::Transform;
    use crate::session::window::WindowKind;
    use crate::session::SessionState;

    fn state_with(output_size: Size, window_count: usize) -> SessionState {
        let mut state = SessionState::new();
        state.outputs.push(OutputState {
            id: OutputId::new(1),
            name: "eDP-1".into(),
            size: output_size,
            scale: 1.0,
            refresh_hz: 60,
            transform: Transform::None,
            primary: true,
        });
        for index in 0..window_count {
            state.windows.push(crate::session::window::WindowState {
                id: WindowId::new(index as u64 + 1),
                app_id: "app".into(),
                title: "window".into(),
                kind: WindowKind::Tiled,
                size: Size::new(100, 100),
                workspace: state.active_workspace,
                focused: false,
                fullscreen: false,
                minimized: false,
            });
        }
        state
    }

    #[test]
    fn no_output_gives_no_geometry() {
        let state = SessionState::new();
        let result = compute_layout(&state, LayoutPolicy::default());
        assert!(result.geometry.is_empty());
    }

    #[test]
    fn no_windows_gives_no_geometry() {
        let state = state_with(Size::new(1920, 1080), 0);
        let result = compute_layout(&state, LayoutPolicy::default());
        assert!(result.geometry.is_empty());
    }

    #[test]
    fn each_window_gets_a_slot() {
        let state = state_with(Size::new(1920, 1080), 3);
        let result = compute_layout(&state, LayoutPolicy::default());
        assert_eq!(result.geometry.len(), 3);
    }

    #[test]
    fn windows_do_not_overlap() {
        let state = state_with(Size::new(1920, 1080), 4);
        let result = compute_layout(&state, LayoutPolicy::default());
        for (index, (_, first)) in result.geometry.iter().enumerate() {
            for (_, second) in result.geometry.iter().skip(index + 1) {
                assert!(
                    first.rect.intersect(second.rect).is_none(),
                    "{:?} overlaps {:?}",
                    first.rect,
                    second.rect
                );
            }
        }
    }

    #[test]
    fn layout_is_stable() {
        let state = state_with(Size::new(1920, 1080), 4);
        let first = compute_layout(&state, LayoutPolicy::default());
        let second = compute_layout(&state, LayoutPolicy::default());
        assert_eq!(first, second);
    }

    #[test]
    fn freeform_places_nothing() {
        let state = state_with(Size::new(1920, 1080), 3);
        let result = compute_layout(&state, LayoutPolicy::Freeform);
        assert!(result.geometry.is_empty());
    }

    #[test]
    fn floating_windows_are_not_tiled() {
        let mut state = state_with(Size::new(1920, 1080), 2);
        state.windows[0].kind = WindowKind::Floating;
        let result = compute_layout(&state, LayoutPolicy::default());
        assert_eq!(result.geometry.len(), 1);
    }
}
