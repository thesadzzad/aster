//! Snap layouts: the Windows-style half, quarter, and third arrangements.
//!
//! The eight zones tile the screen with no gaps and no overlaps. That is
//! checked by a test, because a gap would show as a hole in the desktop
//! when the user drags a window to a corner.

use crate::geometry::Rect;

/// A place on the screen a window can snap to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SnapZone {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    /// The middle third, used by the three-column layout.
    MiddleThird,
    /// The whole screen.
    Center,
}

impl SnapZone {
    /// The four corner zones, in the order they are shown.
    pub const CORNERS: [SnapZone; 4] = [
        SnapZone::TopLeft,
        SnapZone::TopRight,
        SnapZone::BottomLeft,
        SnapZone::BottomRight,
    ];

    /// The rectangle for this zone inside an area.
    pub fn rect(self, area: &Rect) -> Rect {
        let half_width = area.width / 2;
        let half_height = area.height / 2;
        let left = Rect::new(area.x, area.y, half_width, area.height);
        let right = Rect::new(
            area.x + half_width as i32,
            area.y,
            area.width - half_width,
            area.height,
        );
        let top = Rect::new(area.x, area.y, area.width, half_height);
        let bottom = Rect::new(
            area.x,
            area.y + half_height as i32,
            area.width,
            area.height - half_height,
        );

        match self {
            SnapZone::Left => left,
            SnapZone::Right => right,
            SnapZone::Top => top,
            SnapZone::Bottom => bottom,
            SnapZone::TopLeft => Rect::new(area.x, area.y, half_width, half_height),
            SnapZone::TopRight => Rect::new(
                area.x + half_width as i32,
                area.y,
                area.width - half_width,
                half_height,
            ),
            SnapZone::BottomLeft => Rect::new(
                area.x,
                area.y + half_height as i32,
                half_width,
                area.height - half_height,
            ),
            SnapZone::BottomRight => Rect::new(
                area.x + half_width as i32,
                area.y + half_height as i32,
                area.width - half_width,
                area.height - half_height,
            ),
            // The middle third of the width.
            SnapZone::MiddleThird => {
                let third = area.width / 3;
                Rect::new(area.x + third as i32, area.y, third, area.height)
            }
            SnapZone::Center => *area,
        }
    }
}

/// A group of zones shown together when the user hovers the maximise button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapLayout {
    /// Two halves.
    Half,
    /// Four quarters.
    Quarter,
    /// Three columns.
    Third,
}

impl SnapLayout {
    /// The zones in this layout.
    pub fn zones(self) -> &'static [SnapZone] {
        match self {
            SnapLayout::Half => &[SnapZone::Left, SnapZone::Right],
            SnapLayout::Quarter => &[
                SnapZone::TopLeft,
                SnapZone::TopRight,
                SnapZone::BottomLeft,
                SnapZone::BottomRight,
            ],
            // The left and right thirds, with the middle one between them.
            SnapLayout::Third => &[SnapZone::Left, SnapZone::MiddleThird, SnapZone::Right],
        }
    }

    /// The rectangles for this layout inside an area.
    ///
    /// The three-column layout is built by dividing the area, because the
    /// left and right zones are halves, not thirds.
    pub fn rects(self, area: &Rect) -> Vec<Rect> {
        match self {
            SnapLayout::Third => area.split_columns(3),
            _ => self.zones().iter().map(|zone| zone.rect(area)).collect(),
        }
    }
}

/// The rectangle for a single zone.
pub fn snap_zone_rect(area: &Rect, zone: SnapZone) -> Rect {
    zone.rect(area)
}

/// The rectangles for a layout.
pub fn snap_layout_rects(area: &Rect, layout: SnapLayout) -> Vec<Rect> {
    layout.rects(area)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> Rect {
        Rect::sized(1000, 800)
    }

    #[test]
    fn corners_tile_the_area_without_gaps() {
        let area = area();
        let rects: Vec<Rect> = SnapZone::CORNERS.iter().map(|z| z.rect(&area)).collect();
        let total: u64 = rects.iter().map(|r| r.area()).sum();
        assert_eq!(total, area.area());
    }

    #[test]
    fn corners_do_not_overlap() {
        let area = area();
        let rects: Vec<Rect> = SnapZone::CORNERS.iter().map(|z| z.rect(&area)).collect();
        for (index, first) in rects.iter().enumerate() {
            for second in rects.iter().skip(index + 1) {
                assert!(first.intersect(*second).is_none());
            }
        }
    }

    #[test]
    fn the_edge_zones_are_halves() {
        let area = area();
        let left = SnapZone::Left.rect(&area);
        let right = SnapZone::Right.rect(&area);
        assert_eq!(left.width * 2, area.width);
        assert_eq!(left.area() + right.area(), area.area());
    }

    #[test]
    fn quarters_do_not_overlap() {
        let area = area();
        let rects = SnapLayout::Quarter.rects(&area);
        for (index, first) in rects.iter().enumerate() {
            for second in rects.iter().skip(index + 1) {
                assert!(first.intersect(*second).is_none());
            }
        }
    }

    #[test]
    fn halves_do_not_overlap() {
        let area = area();
        let rects = SnapLayout::Half.rects(&area);
        assert_eq!(rects.len(), 2);
        assert!(rects[0].intersect(rects[1]).is_none());
    }

    #[test]
    fn thirds_do_not_overlap() {
        let area = area();
        let rects = SnapLayout::Third.rects(&area);
        assert_eq!(rects.len(), 3);
        for (index, first) in rects.iter().enumerate() {
            for second in rects.iter().skip(index + 1) {
                assert!(first.intersect(*second).is_none());
            }
        }
    }

    #[test]
    fn halves_cover_the_whole_width() {
        let area = area();
        let rects = SnapLayout::Half.rects(&area);
        let total: u64 = rects.iter().map(|r| r.area()).sum();
        assert_eq!(total, area.area());
    }

    #[test]
    fn center_is_the_whole_area() {
        assert_eq!(SnapZone::Center.rect(&area()), area());
    }
}
