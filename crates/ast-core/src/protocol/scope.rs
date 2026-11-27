//! What a program is allowed to do.

use serde::{Deserialize, Serialize};

/// A permission. A client asks for the scopes it needs, and the daemon
/// grants or denies each one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Scope {
    /// Post notifications.
    Notify,
    /// Read the settings.
    SettingsRead,
    /// Change the settings.
    SettingsWrite,
    /// Read the clipboard.
    Clipboard,
    /// List the windows.
    WindowsRead,
    /// Capture the screen.
    Screenshot,
    /// Read the power state.
    Power,
    /// Act as a portal for sandboxed apps.
    Portal,
    /// Run a password conversation.
    Auth,
}

impl Scope {
    /// The name used on the wire.
    pub fn as_str(&self) -> &'static str {
        match self {
            Scope::Notify => "notify",
            Scope::SettingsRead => "settings:read",
            Scope::SettingsWrite => "settings:write",
            Scope::Clipboard => "clipboard",
            Scope::WindowsRead => "windows:read",
            Scope::Screenshot => "screenshot",
            Scope::Power => "power",
            Scope::Portal => "portal",
            Scope::Auth => "auth",
        }
    }

    /// Read a scope from its wire name.
    pub fn parse(text: &str) -> Option<Scope> {
        Some(match text {
            "notify" => Scope::Notify,
            "settings:read" => Scope::SettingsRead,
            "settings:write" => Scope::SettingsWrite,
            "clipboard" => Scope::Clipboard,
            "windows:read" => Scope::WindowsRead,
            "screenshot" => Scope::Screenshot,
            "power" => Scope::Power,
            "portal" => Scope::Portal,
            "auth" => Scope::Auth,
            _ => return None,
        })
    }

    /// Every scope, in a fixed order.
    pub fn all() -> &'static [Scope] {
        &[
            Scope::Notify,
            Scope::SettingsRead,
            Scope::SettingsWrite,
            Scope::Clipboard,
            Scope::WindowsRead,
            Scope::Screenshot,
            Scope::Power,
            Scope::Portal,
            Scope::Auth,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for scope in Scope::all() {
            assert_eq!(Scope::parse(scope.as_str()), Some(*scope));
        }
    }

    #[test]
    fn an_unknown_name_is_none() {
        assert_eq!(Scope::parse("teleport"), None);
    }

    #[test]
    fn every_scope_has_a_unique_name() {
        let mut names: Vec<&str> = Scope::all().iter().map(|s| s.as_str()).collect();
        names.sort_unstable();
        let count = names.len();
        names.dedup();
        assert_eq!(names.len(), count);
    }
}
