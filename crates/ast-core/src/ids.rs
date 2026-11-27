//! Identifiers.
//!
//! Newtypes over `u64` so a window id can never be passed where an output id
//! is expected. The compiler catches that mistake; a plain `u64` would not.

use serde::{Deserialize, Serialize};

macro_rules! id_type {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub struct $name(pub u64);

        impl Default for $name {
            fn default() -> Self {
                Self(0)
            }
        }
        impl $name {
            /// Wrap a raw number.
            pub const fn new(raw: u64) -> Self {
                Self(raw)
            }

            /// The raw number.
            pub const fn raw(&self) -> u64 {
                self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, concat!(stringify!($name), "({})"), self.0)
            }
        }
    };
}

id_type!(
    /// A window.
    WindowId
);
id_type!(
    /// A screen.
    OutputId
);
id_type!(
    /// A drawable surface. Panels such as the menu bar have one of these too.
    SurfaceId
);
id_type!(
    /// A workspace.
    WorkspaceId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        assert_eq!(WindowId::new(7).raw(), 7);
        assert_eq!(OutputId::new(9).raw(), 9);
    }

    #[test]
    fn displays_readably() {
        assert_eq!(WindowId::new(3).to_string(), "WindowId(3)");
    }
}
