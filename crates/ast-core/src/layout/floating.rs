//! The floating layer.
//!
//! Floating windows are moved by the user, so the window manager only needs
//! to know where they are allowed to go: the area not taken by the tiled
//! windows.

use crate::geometry::Rect;
use crate::layout::LayoutPolicy;

/// The area a floating window may occupy.
pub fn floating_area(area: &Rect, policy: LayoutPolicy, tiled_count: usize) -> Rect {
    match policy {
        // With nothing tiled, the floating layer gets everything.
        LayoutPolicy::Freeform => *area,
        LayoutPolicy::MasterStack {
            master_ratio,
            split,
        } => {
            if tiled_count == 0 {
                return *area;
            }
            let ratio = master_ratio.clamp(0.15, 0.85);
            match split {
                super::tiling::SplitDirection::Horizontal => {
                    let master_width = (area.width as f32 * ratio).round() as u32;
                    Rect::new(
                        area.x + master_width as i32,
                        area.y,
                        area.width.saturating_sub(master_width),
                        area.height,
                    )
                }
                super::tiling::SplitDirection::Vertical => {
                    let master_height = (area.height as f32 * ratio).round() as u32;
                    Rect::new(
                        area.x,
                        area.y + master_height as i32,
                        area.width,
                        area.height.saturating_sub(master_height),
                    )
                }
            }
        }
        // Equal columns leave no room for a floating window on top.
        LayoutPolicy::Columns => Rect::sized(0, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::tiling::SplitDirection;

    #[test]
    fn freeform_gives_everything() {
        let area = Rect::sized(1000, 800);
        assert_eq!(floating_area(&area, LayoutPolicy::Freeform, 0), area);
    }

    #[test]
    fn no_tiled_windows_gives_everything() {
        let area = Rect::sized(1000, 800);
        let policy = LayoutPolicy::MasterStack {
            master_ratio: 0.6,
            split: SplitDirection::Horizontal,
        };
        assert_eq!(floating_area(&area, policy, 0), area);
    }

    #[test]
    fn columns_leave_no_room() {
        let area = Rect::sized(1000, 800);
        assert_eq!(floating_area(&area, LayoutPolicy::Columns, 2).area(), 0);
    }
}
