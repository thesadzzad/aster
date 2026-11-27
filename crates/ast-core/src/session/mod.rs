//! The session state: what is on screen right now.

pub mod focus;
pub mod output;
pub mod state;
pub mod window;
pub mod workspace;

pub use focus::{FocusOrder, FocusState};
pub use output::{OutputState, Transform};
pub use state::SessionState;
pub use window::{WindowGeometry, WindowKind, WindowState};
pub use workspace::{Tag, Workspace};
