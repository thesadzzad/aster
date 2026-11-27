//! Screens.

use crate::geometry::Size;
use crate::ids::OutputId;

/// How the screen is turned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Transform {
    #[default]
    None,
    Rotate90,
    Rotate180,
    Rotate270,
    Flipped,
    Flipped90,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutputState {
    pub id: OutputId,
    /// The connector name, such as `eDP-1` or `DP-2`.
    pub name: String,
    /// The mode size in physical pixels.
    pub size: Size,
    /// The scale factor. 1.0 is 1:1, 1.5 is 150%.
    pub scale: f32,
    pub refresh_hz: u32,
    pub transform: Transform,
    /// The main screen.
    pub primary: bool,
}

impl OutputState {
    /// The size in logical pixels, which is what the window manager works in.
    pub fn logical_size(&self) -> Size {
        let divisor = if self.scale > 0.0 { self.scale } else { 1.0 };
        Size::new(
            (self.size.width as f32 / divisor).round() as u32,
            (self.size.height as f32 / divisor).round() as u32,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_size_divides_by_scale() {
        let output = OutputState {
            id: OutputId::new(1),
            name: "eDP-1".into(),
            size: Size::new(1920, 1080),
            scale: 1.5,
            refresh_hz: 60,
            transform: Transform::None,
            primary: true,
        };
        assert_eq!(output.logical_size(), Size::new(1280, 720));
    }

    #[test]
    fn zero_scale_does_not_divide_by_zero() {
        let output = OutputState {
            id: OutputId::new(1),
            name: "eDP-1".into(),
            size: Size::new(1920, 1080),
            scale: 0.0,
            refresh_hz: 60,
            transform: Transform::None,
            primary: true,
        };
        assert_eq!(output.logical_size(), Size::new(1920, 1080));
    }
}
