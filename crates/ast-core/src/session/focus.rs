//! Which window has focus, and in what order the user visited them.

use crate::ids::WindowId;

/// The order the window switcher walks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusOrder {
    /// Most recently focused first.
    #[default]
    Recent,
    /// The order the windows were created.
    Creation,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FocusState {
    /// The window that has focus, if any.
    pub focused: Option<WindowId>,
    /// The windows the user interacted with, most recent first.
    pub order: Vec<WindowId>,
}

impl FocusState {
    /// Give focus to a window and move it to the front of the order.
    pub fn focus(&mut self, id: WindowId) {
        self.focused = Some(id);
        self.remove_from_order(id);
        self.order.insert(0, id);
    }

    /// Take focus away from a window.
    pub fn unfocus(&mut self, id: WindowId) {
        if self.focused == Some(id) {
            self.focused = None;
        }
        self.remove_from_order(id);
    }

    /// The next window in the switcher order.
    ///
    /// This is the window after the focused one in the order, so pressing
    /// the shortcut repeatedly walks through every window and comes back
    /// around.
    pub fn next_in_order(&self) -> Option<WindowId> {
        let current = self.focused?;
        let index = self.order.iter().position(|id| *id == current)?;
        let next = (index + 1) % self.order.len();
        self.order.get(next).copied()
    }

    /// The previous window in the switcher order.
    pub fn previous_in_order(&self) -> Option<WindowId> {
        let current = self.focused?;
        let index = self.order.iter().position(|id| *id == current)?;
        let previous = (index + self.order.len() - 1) % self.order.len();
        self.order.get(previous).copied()
    }

    /// Remove a window entirely, for when it closes.
    pub fn remove(&mut self, id: WindowId) {
        self.unfocus(id);
    }

    fn remove_from_order(&mut self, id: WindowId) {
        self.order.retain(|other| *other != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_moves_window_to_front() {
        let mut focus = FocusState::default();
        focus.focus(WindowId::new(1));
        focus.focus(WindowId::new(2));
        assert_eq!(focus.order, vec![WindowId::new(2), WindowId::new(1)]);
    }

    #[test]
    fn focus_does_not_duplicate() {
        let mut focus = FocusState::default();
        focus.focus(WindowId::new(1));
        focus.focus(WindowId::new(2));
        focus.focus(WindowId::new(1));
        assert_eq!(focus.order, vec![WindowId::new(1), WindowId::new(2)]);
    }

    #[test]
    fn next_walks_forward_and_wraps() {
        let mut focus = FocusState::default();
        focus.focus(WindowId::new(1));
        focus.focus(WindowId::new(2));
        focus.focus(WindowId::new(3));
        // Most recent first: 3, 2, 1. Focused is 3.
        assert_eq!(focus.next_in_order(), Some(WindowId::new(2)));
        focus.focus(WindowId::new(1));
        assert_eq!(focus.next_in_order(), Some(WindowId::new(3)));
    }

    #[test]
    fn previous_walks_backward_and_wraps() {
        let mut focus = FocusState::default();
        focus.focus(WindowId::new(1));
        focus.focus(WindowId::new(2));
        // Order is 2, 1. Focused is 2.
        assert_eq!(focus.previous_in_order(), Some(WindowId::new(1)));
    }

    #[test]
    fn removing_a_window_clears_focus() {
        let mut focus = FocusState::default();
        focus.focus(WindowId::new(1));
        focus.remove(WindowId::new(1));
        assert_eq!(focus.focused, None);
        assert!(focus.order.is_empty());
    }

    #[test]
    fn next_with_no_focus_is_none() {
        let focus = FocusState::default();
        assert_eq!(focus.next_in_order(), None);
    }
}
