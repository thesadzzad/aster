//! Tiling: master and stack, and equal columns.

use crate::geometry::Rect;

/// Which way the split goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitDirection {
    /// The stack is on the right of the master.
    #[default]
    Horizontal,
    /// The stack is below the master.
    Vertical,
}

/// The smallest and largest share the master may take.
const MIN_MASTER_RATIO: f32 = 0.15;
const MAX_MASTER_RATIO: f32 = 0.85;

/// Split an area into a master and a stack.
///
/// With one window it gets the whole area. With two, the second is the only
/// stack member. The master ratio is clamped, so a caller cannot ask for a
/// layout where the master is invisible.
pub fn split_master_stack(
    area: &Rect,
    count: usize,
    master_ratio: f32,
    direction: SplitDirection,
) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    if count == 1 {
        return vec![*area];
    }

    let ratio = if master_ratio.is_finite() {
        master_ratio.clamp(MIN_MASTER_RATIO, MAX_MASTER_RATIO)
    } else {
        0.5
    };

    let stack_count = (count - 1) as u32;

    match direction {
        SplitDirection::Horizontal => {
            let master_width = (area.width as f32 * ratio).round() as u32;
            let master_width = master_width.min(area.width);
            let master = Rect::new(area.x, area.y, master_width, area.height);
            let stack_area = Rect::new(
                area.x + master_width as i32,
                area.y,
                area.width - master_width,
                area.height,
            );
            let mut out = Vec::with_capacity(count);
            out.push(master);
            out.extend(stack_area.split_columns(stack_count));
            out
        }
        SplitDirection::Vertical => {
            let master_height = (area.height as f32 * ratio).round() as u32;
            let master_height = master_height.min(area.height);
            let master = Rect::new(area.x, area.y, area.width, master_height);
            let stack_area = Rect::new(
                area.x,
                area.y + master_height as i32,
                area.width,
                area.height - master_height,
            );
            let mut out = Vec::with_capacity(count);
            out.push(master);
            out.extend(stack_area.split_rows(stack_count));
            out
        }
    }
}

/// Split an area into equal columns, left to right.
pub fn split_columns(area: &Rect, count: usize) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    area.split_columns(count as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> Rect {
        Rect::sized(1000, 800)
    }

    #[test]
    fn zero_windows_gives_nothing() {
        assert!(split_master_stack(&area(), 0, 0.6, SplitDirection::Horizontal).is_empty());
    }

    #[test]
    fn one_window_gets_everything() {
        let rects = split_master_stack(&area(), 1, 0.6, SplitDirection::Horizontal);
        assert_eq!(rects, vec![area()]);
    }

    #[test]
    fn count_matches_requested() {
        for count in 0..=10 {
            let rects = split_master_stack(&area(), count, 0.6, SplitDirection::Horizontal);
            assert_eq!(rects.len(), count);
        }
    }

    #[test]
    fn master_ratio_is_clamped() {
        // A ratio of zero would hide the master entirely.
        let rects = split_master_stack(&area(), 2, 0.0, SplitDirection::Horizontal);
        assert!(rects[0].width > 0);
        // A ratio of one would hide the stack.
        let rects = split_master_stack(&area(), 2, 1.0, SplitDirection::Horizontal);
        assert!(rects[1].width > 0);
    }

    #[test]
    fn non_finite_ratio_is_treated_as_half() {
        let rects = split_master_stack(&area(), 2, f32::NAN, SplitDirection::Horizontal);
        assert_eq!(rects[0].width, 500);
    }

    #[test]
    fn areas_cover_the_whole_region() {
        let rects = split_master_stack(&area(), 3, 0.6, SplitDirection::Horizontal);
        let total: u64 = rects.iter().map(|r| r.area()).sum();
        assert_eq!(total, area().area());
    }

    #[test]
    fn vertical_split_stacks_downwards() {
        let rects = split_master_stack(&area(), 2, 0.5, SplitDirection::Vertical);
        assert_eq!(rects[0].height, 400);
        assert_eq!(rects[1].height, 400);
        assert_eq!(rects[1].y, 400);
    }

    #[test]
    fn layout_is_stable() {
        let first = split_master_stack(&area(), 5, 0.6, SplitDirection::Horizontal);
        let second = split_master_stack(&area(), 5, 0.6, SplitDirection::Horizontal);
        assert_eq!(first, second);
    }
}
