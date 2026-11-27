//! The messages that travel over the socket.

use crate::geometry::Rect;
use crate::ids::WindowId;
use crate::protocol::scope::Scope;
use crate::settings::value::Value;
use serde::{Deserialize, Serialize};

/// The kind of a message. The number is what goes on the wire, and it is
/// **frozen**: a number is never reused, so an old client can always be
/// understood.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageKind {
    Hello,
    Welcome,
    UpgradeRequired,
    Notify,
    NotificationClosed,
    GetSetting,
    SetSetting,
    SettingChanged,
    WindowState,
    Focused,
    PerformAction,
    PowerState,
    ClipboardChanged,
    PointerMove,
    Error,
}

impl MessageKind {
    /// The wire number. Frozen forever.
    pub const fn id(&self) -> u16 {
        match self {
            MessageKind::Hello => 1,
            MessageKind::Welcome => 2,
            MessageKind::UpgradeRequired => 3,
            MessageKind::Notify => 4,
            MessageKind::NotificationClosed => 5,
            MessageKind::GetSetting => 6,
            MessageKind::SetSetting => 7,
            MessageKind::SettingChanged => 8,
            MessageKind::WindowState => 9,
            MessageKind::Focused => 10,
            MessageKind::PerformAction => 11,
            MessageKind::PowerState => 12,
            MessageKind::ClipboardChanged => 13,
            MessageKind::PointerMove => 14,
            MessageKind::Error => 15,
        }
    }

    /// Read a wire number back.
    pub const fn from_id(id: u16) -> Option<MessageKind> {
        Some(match id {
            1 => MessageKind::Hello,
            2 => MessageKind::Welcome,
            3 => MessageKind::UpgradeRequired,
            4 => MessageKind::Notify,
            5 => MessageKind::NotificationClosed,
            6 => MessageKind::GetSetting,
            7 => MessageKind::SetSetting,
            8 => MessageKind::SettingChanged,
            9 => MessageKind::WindowState,
            10 => MessageKind::Focused,
            11 => MessageKind::PerformAction,
            12 => MessageKind::PowerState,
            13 => MessageKind::ClipboardChanged,
            14 => MessageKind::PointerMove,
            15 => MessageKind::Error,
            _ => return None,
        })
    }

    /// Every kind, in wire order.
    pub const fn all_ids() -> &'static [MessageKind] {
        &[
            MessageKind::Hello,
            MessageKind::Welcome,
            MessageKind::UpgradeRequired,
            MessageKind::Notify,
            MessageKind::NotificationClosed,
            MessageKind::GetSetting,
            MessageKind::SetSetting,
            MessageKind::SettingChanged,
            MessageKind::WindowState,
            MessageKind::Focused,
            MessageKind::PerformAction,
            MessageKind::PowerState,
            MessageKind::ClipboardChanged,
            MessageKind::PointerMove,
            MessageKind::Error,
        ]
    }

    /// Whether this message uses the fast binary encoding.
    ///
    /// Hot-path messages are sent many times a second, so they must not
    /// spend time turning a value into text.
    pub const fn is_hot_path(&self) -> bool {
        matches!(
            self,
            MessageKind::WindowState | MessageKind::Focused | MessageKind::PointerMove
        )
    }
}

/// A message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Message {
    /// The first message a client sends.
    Hello {
        version: u16,
        client: String,
        wants: Vec<Scope>,
    },
    /// The daemon's answer.
    Welcome {
        version: u16,
        granted: Vec<Scope>,
        denied: Vec<Scope>,
        features: Vec<String>,
    },
    /// The client speaks a version this build does not.
    UpgradeRequired {
        min_version: u16,
    },
    Notify {
        app: String,
        title: String,
        body: String,
        /// 0 low, 1 normal, 2 critical.
        urgency: u8,
        actions: Vec<(String, String)>,
    },
    NotificationClosed {
        id: u64,
        reason: u8,
    },
    GetSetting {
        key: String,
    },
    SetSetting {
        key: String,
        value: Value,
    },
    SettingChanged {
        key: String,
        value: Value,
    },
    /// The list of windows. Sent often during a drag.
    WindowState {
        windows: Vec<(WindowId, String, Rect, bool)>,
    },
    Focused {
        window: Option<WindowId>,
    },
    PerformAction {
        action: String,
    },
    PowerState {
        on_battery: bool,
        percentage: u8,
    },
    ClipboardChanged {
        text: String,
    },
    /// The pointer moved. Sent at the input rate.
    PointerMove {
        x: f32,
        y: f32,
    },
    Error {
        code: u16,
        message: String,
    },
}

impl Message {
    /// The kind of this message.
    pub const fn kind(&self) -> MessageKind {
        match self {
            Message::Hello { .. } => MessageKind::Hello,
            Message::Welcome { .. } => MessageKind::Welcome,
            Message::UpgradeRequired { .. } => MessageKind::UpgradeRequired,
            Message::Notify { .. } => MessageKind::Notify,
            Message::NotificationClosed { .. } => MessageKind::NotificationClosed,
            Message::GetSetting { .. } => MessageKind::GetSetting,
            Message::SetSetting { .. } => MessageKind::SetSetting,
            Message::SettingChanged { .. } => MessageKind::SettingChanged,
            Message::WindowState { .. } => MessageKind::WindowState,
            Message::Focused { .. } => MessageKind::Focused,
            Message::PerformAction { .. } => MessageKind::PerformAction,
            Message::PowerState { .. } => MessageKind::PowerState,
            Message::ClipboardChanged { .. } => MessageKind::ClipboardChanged,
            Message::PointerMove { .. } => MessageKind::PointerMove,
            Message::Error { .. } => MessageKind::Error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_unique_id() {
        let mut ids: Vec<u16> = MessageKind::all_ids().iter().map(|k| k.id()).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count, "two message kinds share a number");
    }

    #[test]
    fn ids_round_trip() {
        for kind in MessageKind::all_ids() {
            assert_eq!(MessageKind::from_id(kind.id()), Some(*kind));
        }
    }

    #[test]
    fn an_unknown_id_is_none() {
        assert_eq!(MessageKind::from_id(9999), None);
        assert_eq!(MessageKind::from_id(0), None);
    }

    #[test]
    fn hot_path_messages_are_the_ones_sent_often() {
        assert!(MessageKind::WindowState.is_hot_path());
        assert!(MessageKind::PointerMove.is_hot_path());
        assert!(!MessageKind::Hello.is_hot_path());
        assert!(!MessageKind::Notify.is_hot_path());
    }

    #[test]
    fn a_message_knows_its_kind() {
        let message = Message::PointerMove { x: 1.0, y: 2.0 };
        assert_eq!(message.kind(), MessageKind::PointerMove);
    }
}
