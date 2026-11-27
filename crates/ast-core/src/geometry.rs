//! Plain geometry. Integer maths where integers suffice, so repeated layout
//! passes produce identical results and cannot drift.

use serde::{Deserialize, Serialize};

/// A point in surface coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// A width and a height.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// The area in square pixels.
    pub const fn area(&self) -> u64 {
        self.width as u64 * self.height as u64
    }

    /// True when either dimension is zero.
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }
}

/// A rectangle. The origin is the top-left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// A rectangle at the origin.
    pub const fn sized(width: u32, height: u32) -> Self {
        Self::new(0, 0, width, height)
    }

    /// The x coordinate just past the right edge.
    pub const fn right(&self) -> i32 {
        self.x + self.width as i32
    }

    /// The y coordinate just past the bottom edge.
    pub const fn bottom(&self) -> i32 {
        self.y + self.height as i32
    }

    /// The middle of the rectangle.
    pub const fn center(&self) -> Point {
        Point::new(
            self.x + (self.width / 2) as i32,
            self.y + (self.height / 2) as i32,
        )
    }

    /// Whether a point is inside the rectangle.
    pub const fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.right() && p.y < self.bottom()
    }

    /// The overlapping part of two rectangles, if any.
    pub fn intersect(&self, other: Rect) -> Option<Rect> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        if right <= x || bottom <= y {
            return None;
        }
        Some(Rect::new(x, y, (right - x) as u32, (bottom - y) as u32))
    }

    /// The smallest rectangle containing both.
    pub fn union(&self, other: Rect) -> Rect {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let right = self.right().max(other.right());
        let bottom = self.bottom().max(other.bottom());
        Rect::new(x, y, (right - x) as u32, (bottom - y) as u32)
    }

    /// The area in square pixels.
    pub const fn area(&self) -> u64 {
        self.width as u64 * self.height as u64
    }

    /// True when either dimension is zero.
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Shrink by the given amount on each side.
    ///
    /// The result is never smaller than nothing: if the insets are larger
    /// than the rectangle, the result is empty rather than wrapping around.
    pub fn inset(&self, insets: Insets) -> Rect {
        let left = insets.left.max(0) as u32;
        let top = insets.top.max(0) as u32;
        let right = insets.right.max(0) as u32;
        let bottom = insets.bottom.max(0) as u32;

        let width = self.width.saturating_sub(left).saturating_sub(right);
        let height = self.height.saturating_sub(top).saturating_sub(bottom);
        Rect::new(self.x + left as i32, self.y + top as i32, width, height)
    }

    /// Move the rectangle.
    pub const fn offset(&self, dx: i32, dy: i32) -> Rect {
        Rect::new(self.x + dx, self.y + dy, self.width, self.height)
    }

    /// Split into `count` equal columns, left to right.
    ///
    /// The remainder is given to the leftmost columns, so the columns always
    /// cover the area exactly with no gap and no overlap.
    pub fn split_columns(&self, count: u32) -> Vec<Rect> {
        if count == 0 {
            return Vec::new();
        }
        let base = self.width / count;
        let remainder = self.width % count;
        let mut out = Vec::with_capacity(count as usize);
        let mut x = self.x;
        for index in 0..count {
            let extra = u32::from(index < remainder);
            let width = base + extra;
            out.push(Rect::new(x, self.y, width, self.height));
            x += width as i32;
        }
        out
    }

    /// Split into `count` equal rows, top to bottom.
    ///
    /// The remainder is given to the topmost rows, so the rows always cover
    /// the area exactly with no gap and no overlap.
    pub fn split_rows(&self, count: u32) -> Vec<Rect> {
        if count == 0 {
            return Vec::new();
        }
        let base = self.height / count;
        let remainder = self.height % count;
        let mut out = Vec::with_capacity(count as usize);
        let mut y = self.y;
        for index in 0..count {
            let extra = u32::from(index < remainder);
            let height = base + extra;
            out.push(Rect::new(self.x, y, self.width, height));
            y += height as i32;
        }
        out
    }
}

/// Padding and margin on each side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Insets {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Insets {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub const fn all(v: i32) -> Self {
        Self::new(v, v, v, v)
    }

    pub const fn horizontal(v: i32) -> Self {
        Self::new(v, 0, v, 0)
    }

    pub const fn vertical(v: i32) -> Self {
        Self::new(0, v, 0, v)
    }

    /// The total horizontal space taken.
    pub const fn width(&self) -> i32 {
        self.left + self.right
    }

    /// The total vertical space taken.
    pub const fn height(&self) -> i32 {
        self.top + self.bottom
    }
}

/// Which edges a border is drawn on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Edges {
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
    pub left: bool,
}

impl Edges {
    pub const fn none() -> Self {
        Self {
            top: false,
            right: false,
            bottom: false,
            left: false,
        }
    }

    pub const fn all() -> Self {
        Self {
            top: true,
            right: true,
            bottom: true,
            left: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_edges() {
        let r = Rect::new(10, 20, 100, 50);
        assert_eq!(r.right(), 110);
        assert_eq!(r.bottom(), 70);
        assert_eq!(r.center(), Point::new(60, 45));
        assert_eq!(r.area(), 5000);
    }

    #[test]
    fn contains_is_half_open() {
        let r = Rect::new(0, 0, 10, 10);
        assert!(r.contains(Point::new(0, 0)));
        assert!(r.contains(Point::new(9, 9)));
        assert!(!r.contains(Point::new(10, 10)));
        assert!(!r.contains(Point::new(-1, 5)));
    }

    #[test]
    fn intersect_returns_none_when_disjoint() {
        let a = Rect::new(0, 0, 10, 10);
        let b = Rect::new(20, 20, 5, 5);
        assert_eq!(a.intersect(b), None);
    }

    #[test]
    fn intersect_overlap() {
        let a = Rect::new(0, 0, 10, 10);
        let b = Rect::new(5, 5, 10, 10);
        assert_eq!(a.intersect(b), Some(Rect::new(5, 5, 5, 5)));
    }

    #[test]
    fn union_covers_both() {
        let a = Rect::new(0, 0, 10, 10);
        let b = Rect::new(20, 20, 5, 5);
        assert_eq!(a.union(b), Rect::new(0, 0, 25, 25));
    }

    #[test]
    fn inset_never_wraps() {
        let r = Rect::new(0, 0, 10, 10);
        let inset = r.inset(Insets::all(20));
        assert_eq!(inset.width, 0);
        assert_eq!(inset.height, 0);
    }

    #[test]
    fn split_columns_covers_exactly() {
        let area = Rect::new(0, 0, 100, 50);
        let columns = area.split_columns(3);
        assert_eq!(columns.len(), 3);
        // 100 / 3 = 33 remainder 1, so the first column gets the extra.
        assert_eq!(columns[0].width, 34);
        assert_eq!(columns[1].width, 33);
        assert_eq!(columns[2].width, 33);
        // No gaps and no overlaps.
        for pair in columns.windows(2) {
            assert_eq!(pair[0].right(), pair[1].x);
        }
        assert_eq!(columns.last().unwrap().right(), area.right());
    }

    #[test]
    fn split_columns_of_zero_is_empty() {
        assert!(Rect::sized(100, 50).split_columns(0).is_empty());
    }

    #[test]
    fn offset_moves_without_resizing() {
        let r = Rect::new(5, 5, 10, 10).offset(3, -2);
        assert_eq!(r, Rect::new(8, 3, 10, 10));
    }
}
