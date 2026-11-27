//! Workspaces.

use crate::ids::WorkspaceId;

/// A tag: a short label attached to a window.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tag(String);

impl Tag {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A workspace: a set of windows the user switches between.
#[derive(Debug, Clone, PartialEq)]
pub struct Workspace {
    pub id: WorkspaceId,
    /// How many workspaces there are in total. The index of a workspace is
    /// its position in the list.
    pub count: usize,
    /// The windows on this workspace.
    pub windows: Vec<crate::ids::WindowId>,
    /// The tags assigned to this workspace.
    pub tags: Vec<Tag>,
}

impl Workspace {
    pub fn new(id: WorkspaceId, count: usize) -> Self {
        Self {
            id,
            count,
            windows: Vec::new(),
            tags: Vec::new(),
        }
    }

    /// The one-based number the user sees.
    pub fn number(&self) -> usize {
        self.id.raw() as usize + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_number_is_one_based() {
        assert_eq!(Workspace::new(WorkspaceId::new(0), 4).number(), 1);
        assert_eq!(Workspace::new(WorkspaceId::new(3), 4).number(), 4);
    }

    #[test]
    fn tags_display_their_name() {
        assert_eq!(Tag::new("web").to_string(), "web");
    }
}
