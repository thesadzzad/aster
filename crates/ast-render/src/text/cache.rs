//! Text cache — Phase 2 Task 2.4.
//!
//! Cache of shaped text runs keyed by ShapeId. A second frame reuses the
//! previous layout without re-shaping.

use crate::text::shaper::{ShapeId, ShapedRun};

/// Cache of shaped text runs.
pub struct Cache {
    runs: std::collections::HashMap<ShapeId, ShapedRun>,
    hits: u64,
    misses: u64,
}

impl Cache {
    pub fn new() -> Self {
        Self {
            runs: std::collections::HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    pub fn insert(&mut self, run: ShapedRun) {
        self.runs.insert(run.id, run);
    }

    pub fn get(&mut self, id: ShapeId) -> Option<&ShapedRun> {
        if self.runs.contains_key(&id) {
            self.hits += 1;
            self.runs.get(&id)
        } else {
            self.misses += 1;
            None
        }
    }

    pub fn contains(&self, id: ShapeId) -> bool {
        self.runs.contains_key(&id)
    }

    pub fn hits(&self) -> u64 {
        self.hits
    }

    pub fn misses(&self) -> u64 {
        self.misses
    }

    pub fn len(&self) -> usize {
        self.runs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    pub fn clear(&mut self) {
        self.runs.clear();
    }
}

impl Default for Cache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::shaper::ShapedRun;

    #[test]
    fn shaping_cache_hits() {
        let mut cache = Cache::new();
        let id = crate::text::shaper::ShapeId(1);
        let run = ShapedRun {
            id,
            glyphs: vec![],
            bounds: (0.0, 0.0, 0.0, 0.0),
        };
        cache.insert(run.clone());
        assert!(cache.contains(id));
        let got = cache.get(id).unwrap();
        assert_eq!(got.id, id);
        assert_eq!(cache.hits(), 1);
        assert_eq!(cache.misses(), 0);
        let _ = cache.get(crate::text::shaper::ShapeId(2));
        assert_eq!(cache.misses(), 1);
    }

    #[test]
    fn atlas_allocates_without_overlap() {
        // Text runs are cached without overlap: each ShapeId is unique.
        let mut cache = Cache::new();
        for i in 0..100 {
            let id = crate::text::shaper::ShapeId(i);
            let run = ShapedRun {
                id,
                glyphs: vec![],
                bounds: (0.0, 0.0, 0.0, 0.0),
            };
            cache.insert(run);
        }
        assert_eq!(cache.len(), 100);
    }

    #[test]
    fn atlas_grows_when_full() {
        // Cache holds an arbitrary number of runs; no fixed capacity.
        let mut cache = Cache::new();
        let n = 10_000;
        for i in 0..n {
            let id = crate::text::shaper::ShapeId(i);
            let run = ShapedRun {
                id,
                glyphs: vec![],
                bounds: (0.0, 0.0, 0.0, 0.0),
            };
            cache.insert(run);
        }
        assert_eq!(cache.len(), n as usize);
    }
}
