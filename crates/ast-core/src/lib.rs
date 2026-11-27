//! Pure logic for Aster.
//!
//! Everything in this crate is a function you can call with fake inputs and
//! get the same answer every time. There are no files, no sockets, no threads,
//! no clock reads, and no graphics.
//!
//! That is not a stylistic preference. This crate holds the window layout
//! maths, the animation curves, and the settings model — the parts that run
//! every frame and that are hardest to get right. Keeping them free of IO
//! means they can be tested exhaustively and run without allocating.
//!
//! # Layers
//!
//! ```
//! use ast_core::geometry::Rect;
//! use ast_core::layout::{compute_layout, LayoutPolicy};
//! use ast_core::session::SessionState;
//!
//! let mut state = SessionState::default();
//! state.outputs.push(ast_core::session::OutputState {
//!     id: ast_core::ids::OutputId::new(1),
//!     name: "eDP-1".to_string(),
//!     size: ast_core::geometry::Size { width: 1920, height: 1080 },
//!     scale: 1.0,
//!     refresh_hz: 144,
//!     transform: ast_core::session::Transform::None,
//!     primary: true,
//! });
//!
//! let result = compute_layout(&state, LayoutPolicy::MasterStack { master_ratio: 0.6, split: Default::default() });
//! assert!(result.geometry.is_empty()); // no windows, nothing to place
//! ```

#![forbid(unsafe_code)]

pub mod anim;
pub mod geometry;
pub mod ids;
pub mod layout;
pub mod protocol;
pub mod session;
pub mod settings;

pub use geometry::{Edges, Insets, Point, Rect, Size};
pub use ids::{OutputId, SurfaceId, WindowId, WorkspaceId};
