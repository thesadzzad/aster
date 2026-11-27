//! Glyph atlas entry — a single glyph's location and metrics in the atlas texture.
//! Phase 2 Task 2.4.

/// A glyph's position and size within the atlas texture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphAtlasEntry {
    /// Texture x offset.
    pub x: u16,
    /// Texture y offset.
    pub y: u16,
    /// Glyph width in texture pixels.
    pub width: u16,
    /// Glyph height in texture pixels.
    pub height: u16,
    /// Advance width (for layout).
    pub advance: f32,
    /// Bearing x.
    pub bearing_x: f32,
    /// Bearing y.
    pub bearing_y: f32,
}

/// A unique id for a glyph in the atlas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlyphId(pub u64);
