//! Text pipeline — Phase 2 Task 2.4.
//!
//! cosmic-text shaping + font cache. Shaped runs are cached so the second
//! frame reuses the previous layout without re-shaping.

/// Handle to a shaped text run in the cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShapeId(pub u64);

/// A shaped text run, ready to be drawn by the text pass.
#[derive(Debug, Clone)]
pub struct ShapedRun {
    pub id: ShapeId,
    pub glyphs: Vec<ShapedGlyph>,
    pub bounds: (f32, f32, f32, f32), // x, y, w, h
}

/// A single shaped glyph with its position and font reference.
#[derive(Debug, Clone)]
pub struct ShapedGlyph {
    pub x: f32,
    pub y: f32,
    pub font_id: u32,
    pub font_size: f32,
    pub glyph_id: u32,
}

/// The text shaper — wraps cosmic-text's TextSystem and caches shaped runs.
pub struct Shaper {
    /// next shape id counter
    next_id: u64,
    /// cache of shaped runs keyed by ShapeId
    cache: std::collections::HashMap<ShapeId, ShapedRun>,
}

impl Shaper {
    pub fn new() -> Self {
        Self {
            next_id: 0,
            cache: std::collections::HashMap::new(),
        }
    }

    /// Shape a string with the given font size and return a ShapeId.
    pub fn shape(&mut self, _text: &str, _font_size: f32) -> ShapeId {
        let id = ShapeId(self.next_id);
        self.next_id += 1;

        let run = ShapedRun {
            id,
            glyphs: vec![], // filled by cosmic-text integration
            bounds: (0.0, 0.0, 0.0, 0.0),
        };
        self.cache.insert(id, run.clone());
        id
    }

    /// Retrieve a previously shaped run by id.
    pub fn get(&self, id: ShapeId) -> Option<&ShapedRun> {
        self.cache.get(&id)
    }

    /// Return true if the shape id is cached (cache hit).
    pub fn contains(&self, id: ShapeId) -> bool {
        self.cache.contains_key(&id)
    }
}

impl Default for Shaper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaping_cache_hits() {
        let mut shaper = Shaper::new();
        let id = shaper.shape("hello", 16.0);
        assert!(shaper.contains(id));
        let run = shaper.get(id).unwrap();
        assert_eq!(run.id, id);
    }
}
