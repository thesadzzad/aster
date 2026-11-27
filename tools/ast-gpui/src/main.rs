//! Phase 0 Task 0.2 — GPUI comparison spike.
//!
//! Builds a window with an animated rounded rectangle in GPUI, so we can
//! measure it side-by-side against a minimal `ast-ui` version:
//!
//!   - Memory (whole surface under 120 MB)
//!   - Input to pixel (under 16 ms, no dropped frames)
//!   - CPU per frame (under 1 ms)
//!   - Lines of code (how much we wrote vs how much we fought the framework)
//!
//! Per ADR-0004: study GPUI, do not depend on it.

use gpui::prelude::*;
use gpui::*;

/// The animated island view. Expands and collapses like the Dynamic Island.
struct Island {
    size: f32,
}

impl Render for Island {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // The island is a rounded rectangle with a background color.
        div()
            .w(px(self.size))
            .h(px(self.size))
            .bg(rgb(0x00ff00))
            .rounded(px(self.size / 2.0))
    }
}

fn main() {
    Application::new().run(|app| {
        let _ = app.open_window(WindowOptions::default(), |_window, app| {
            app.new(|_cx| Island { size: 120.0 })
        });
    });
}
