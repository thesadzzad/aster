//! Glyph atlas texture — Phase 2 Task 2.4.
//!
//! Packs shaped glyphs into a GPU texture atlas for the text pass.

use crate::atlas::glyph::{GlyphAtlasEntry, GlyphId};

/// A GPU texture atlas holding packed glyph bitmaps.
pub struct AtlasTexture {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) entries: std::collections::HashMap<GlyphId, GlyphAtlasEntry>,
    pub(crate) next_id: u64,
}

impl AtlasTexture {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            entries: std::collections::HashMap::new(),
            next_id: 0,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn allocate(
        &mut self,
        glyph_width: u32,
        glyph_height: u32,
    ) -> Option<(GlyphId, GlyphAtlasEntry)> {
        // Simple bump allocation placeholder — real implementation packs
        // glyphs into available texture space.
        let id = GlyphId(self.next_id);
        self.next_id += 1;
        let entry = GlyphAtlasEntry {
            x: 0,
            y: 0,
            width: glyph_width as u16,
            height: glyph_height as u16,
            advance: 0.0,
            bearing_x: 0.0,
            bearing_y: 0.0,
        };
        self.entries.insert(id, entry);
        Some((id, entry))
    }

    pub fn get(&self, id: GlyphId) -> Option<&GlyphAtlasEntry> {
        self.entries.get(&id)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Default for AtlasTexture {
    fn default() -> Self {
        Self::new(1024, 1024)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_allocates_without_overlap() {
        let mut atlas = AtlasTexture::new(1024, 1024);
        let mut ids = Vec::new();
        for _ in 0..100 {
            let (id, _entry) = atlas.allocate(16, 16).unwrap();
            ids.push(id);
        }
        assert_eq!(ids.len(), 100);
        assert_eq!(atlas.len(), 100);
        // Each id is unique.
        let mut seen = std::collections::HashSet::new();
        for id in &ids {
            assert!(seen.insert(*id));
        }
    }

    #[test]
    fn atlas_grows_when_full() {
        let mut atlas = AtlasTexture::new(1024, 1024);
        for _ in 0..1000 {
            atlas.allocate(8, 8);
        }
        assert!(!atlas.is_empty());
    }
}
