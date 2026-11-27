# 07 — `astd` and the services

**The background helper. One process per login session.**

It owns the settings, the notifications, the clipboard, the power state, and the password check. It draws nothing.

**Depends on:** `ast-core`, `ast-ipc`, `ast-settings`, `ast-notify`, `ast-clipboard`, `ast-portal`
**Used by:** the shell, the greeter, the compositor
**Contains `unsafe`:** no

## The crates

| Crate | What it does | Depends on |
|---|---|---|
| `ast-settings` | The settings store: schema, layers, hot reload | `ast-core`, `ast-ipc` |
| `ast-notify` | The notification daemon | `ast-core`, `ast-ipc` |
| `ast-clipboard` | Clipboard history | `ast-core`, `ast-ipc` |
| `ast-portal` | The desktop portals, for sandboxed apps | `ast-core`, `ast-ipc` |

## `ast-settings`

### Files

| File | What lives there |
|---|---|
| `src/lib.rs` | Module declarations |
| `src/store.rs` | `SettingsStore` — the layers and the file |
| `src/schema.rs` | The settings schema — every key, its type, its default |
| `src/watch.rs` | Watching the file for changes |
| `src/notify.rs` | Telling clients a setting changed |

### `store.rs`

```rust
pub struct SettingsStore {
    layers: ast_core::settings::SettingsLayers,
    path: PathBuf,
}

impl SettingsStore {
    /// Load from disk, layered over the schema defaults.
    pub fn load(path: &Path, schema: &Schema) -> Result<Self, SettingsError>;

    /// The effective value.
    pub fn get(&self, key: &str) -> Option<Value>;

    /// Set a user-level value. Validates first.
    pub fn set(&mut self, key: &str, value: Value) -> Result<(), SettingsError>;

    /// Write the user layer to disk.
    pub fn save(&self) -> Result<(), SettingsError>;

    /// Every value that differs from the default.
    pub fn overrides(&self) -> Vec<(String, Value)>;

    /// Called when the file changed on disk.
    pub fn reload(&mut self) -> Result<(), SettingsError>;
}
```

**Internal notes:**
- The file is TOML at `~/.config/aster/settings.toml`.
- **The settings file is written atomically** — write to a temporary file, then rename. A crash mid-write must not leave a broken file.
- Validation happens on write. A bad value is rejected with a clear error, not stored and ignored.

### `schema.rs`

```rust
/// Every setting Aster has. This is the contract.
pub const SCHEMA: Schema = Schema { fields: &[
    Field { key: "general.clock_format_24h", ty: FieldType::Bool, default: Value::Bool(false), options: &[] },
    Field { key: "general.locale", ty: FieldType::Str, default: Value::String("system".into()), options: &[] },
    Field { key: "appearance.theme", ty: FieldType::Str, default: Value::String("auto".into()), options: &[] },
    Field { key: "appearance.accent", ty: FieldType::Str, default: Value::String("wallpaper".into()), options: &[] },
    Field { key: "appearance.reduce_motion", ty: FieldType::Bool, default: Value::Bool(false), options: &[] },
    Field { key: "appearance.reduce_transparency", ty: FieldType::Bool, default: Value::Bool(false), options: &[] },
    Field { key: "appearance.high_contrast", ty: FieldType::Bool, default: Value::Bool(false), options: &[] },
    Field { key: "appearance.text_scale", ty: FieldType::Float, default: Value::Float(1.0), options: &[] },
    Field { key: "shell.island_position", ty: FieldType::Enum, default: Value::Enum("top-center".into()), options: &["top-center", "top-left", "top-right"] },
    Field { key: "shell.dock_position", ty: FieldType::Enum, default: Value::Enum("bottom".into()), options: &["bottom", "left", "right"] },
    Field { key: "shell.dock_magnification", ty: FieldType::Bool, default: Value::Bool(true), options: &[] },
    Field { key: "shell.menu_bar", ty: FieldType::Bool, default: Value::Bool(true), options: &[] },
    Field { key: "shell.blur", ty: FieldType::Bool, default: Value::Bool(true), options: &[] },
    Field { key: "shell.animations", ty: FieldType::Bool, default: Value::Bool(true), options: &[] },
    Field { key: "wm.tiling", ty: FieldType::Bool, default: Value::Bool(true), options: &[] },
    Field { key: "wm.master_ratio", ty: FieldType::Float, default: Value::Float(0.6), options: &[] },
    Field { key: "wm.keyboard", ty: FieldType::Enum, default: Value::Enum("vim".into()), options: &["vim", "windows"] },
    Field { key: "power.dim_screen", ty: FieldType::Int, default: Value::Int(300), options: &[] },
    Field { key: "power.suspend", ty: FieldType::Int, default: Value::Int(900), options: &[] },
    Field { key: "power.battery_notify", ty: FieldType::Bool, default: Value::Bool(true), options: &[] },
    Field { key: "privacy.clipboard_history", ty: FieldType::Bool, default: Value::Bool(false), options: &[] },
    Field { key: "privacy.screen_recording_indicator", ty: FieldType::Bool, default: Value::Bool(true), options: &[] },
    Field { key: "login.wallpaper", ty: FieldType::Str, default: Value::String("".into()), options: &[] },
    Field { key: "login.blur", ty: FieldType::Float, default: Value::Float(24.0), options: &[] },
    Field { key: "login.auto_login", ty: FieldType::Bool, default: Value::Bool(false), options: &[] },
]};
```

**Internal notes:**
- Every key the UI can change is here. **There are no hidden settings.**
- `general.clock_format_24h` matches the key Ryoku already uses, so migrating is painless.

### `watch.rs`

```rust
/// Watch the settings file and reload when it changes.
pub struct SettingsWatcher {
    path: PathBuf,
    last_modified: SystemTime,
}

impl SettingsWatcher {
    pub fn new(path: PathBuf) -> Self;
    /// Check for a change. Call once a second.
    pub fn poll(&mut self) -> bool;
}
```

**Internal notes:**
- The file is watched, not the directory, to avoid reacting to the temporary file the atomic write creates.
- A change while the daemon is writing is ignored.

## `ast-notify`

```rust
/// A notification.
pub struct Notification {
    pub id: u64,
    pub app: String,
    pub title: String,
    pub body: String,
    pub urgency: Urgency,
    pub actions: Vec<(String, String)>,
    pub created: u64,
    /// Has it been shown?
    pub transient: bool,
}

pub enum Urgency { Low, Normal, Critical }

/// The notification daemon.
pub struct NotifyDaemon {
    notifications: VecDeque<Notification>,
    next_id: u64,
    /// How long a notification stays. Critical ones do not expire.
    pub timeout: Duration,
}

impl NotifyDaemon {
    pub fn post(&mut self, notification: Notification) -> u64;
    pub fn close(&mut self, id: u64, reason: CloseReason);
    /// The notifications to show, newest first.
    pub fn visible(&self) -> Vec<&Notification>;
    /// Remove expired ones.
    pub fn expire(&mut self, now: u64);
}
```

**Internal notes:**
- Notifications group by app. The island stacks them.
- Critical notifications do not expire and do not go quiet.

## `ast-clipboard`

```rust
pub struct ClipboardManager {
    /// The history, newest first.
    history: VecDeque<ClipboardEntry>,
    /// How many to keep.
    pub capacity: usize,
    /// The current contents.
    pub current: Option<String>,
}

pub struct ClipboardEntry {
    pub text: String,
    pub timestamp: u64,
    /// True when the entry is secret — a password manager's copy.
    pub secret: bool,
}

impl ClipboardManager {
    pub fn new(capacity: usize) -> Self;
    pub fn set(&mut self, text: String);
    /// A secret entry is not kept in the history.
    pub fn set_secret(&mut self, text: String);
    pub fn history(&self) -> Vec<&ClipboardEntry>;
}
```

**Internal notes:**
- Secret entries are marked by the source app, and are never stored in the history.
- The history is **off by default** (`privacy.clipboard_history = false`). Turning it on is a choice.

## `ast-portal`

```rust
/// The desktop portals, so sandboxed apps work.
pub struct PortalService {
    bus: zbus::Connection,
}

impl PortalService {
    pub async fn start(bus_name: &str) -> Result<Self, PortalError>;

    /// org.freedesktop.portal.Notification
    pub async fn notify(&self, app: &str, summary: &str, body: &str) -> Result<u32, PortalError>;

    /// org.freedesktop.portal.ScreenCast
    pub async fn screencast(&self, app: &str) -> Result<StreamId, PortalError>;

    /// org.freedesktop.portal.RemoteDesktop
    pub async fn remote_desktop(&self, app: &str) -> Result<SessionId, PortalError>;

    /// org.freedesktop.portal.OpenURI
    pub async fn open_uri(&self, app: &str, uri: &str) -> Result<(), PortalError>;

    /// org.freedesktop.portal.Secret
    pub async fn store_secret(&self, app: &str, key: &str, value: &str) -> Result<(), PortalError>;
}
```

**Internal notes:**
- The implementation follows the `xdg-desktop-portal` interface exactly, so existing Flatpak apps work with no changes.
- The service is registered as `org.aster.Portal` and set as the preferred backend in `portals.conf`.

## `astd`

### Files

| File | What lives there |
|---|---|
| `src/main.rs` | Starts the daemon |
| `src/daemon.rs` | `Daemon` — the event loop and the client handling |
| `src/settings.rs` | The settings service |
| `src/notify.rs` | The notification service |
| `src/clipboard.rs` | The clipboard service |
| `src/power.rs` | Power, idle, and screen blanking |
| `src/pam.rs` | The PAM conversation |
| `src/portal.rs` | The portal service |

### `daemon.rs`

```rust
pub struct Daemon {
    pub settings: SettingsStore,
    pub notifications: NotifyDaemon,
    pub clipboard: ClipboardManager,
    pub power: PowerState,
    pub portals: PortalService,
    /// The clients connected right now.
    clients: HashMap<ClientId, ClientState>,
    /// The socket path.
    pub socket_path: PathBuf,
}

impl Daemon {
    pub async fn new() -> Result<Self, DaemonError>;

    /// The main loop.
    pub async fn run(&mut self) -> Result<(), DaemonError>;

    /// Handle one message from one client.
    pub async fn handle(&mut self, client: &mut ClientState, message: Message) -> Option<Message>;

    /// Tell every client a setting changed.
    pub fn broadcast_setting_changed(&mut self, key: &str, value: Value);
}
```

**Internal notes:**
- The daemon uses `tokio`. It is IO-bound, not latency-critical, so an async runtime is fine here — unlike in the compositor.
- **A client that sends garbage loses its connection, not the daemon.** A protocol violation closes that one connection and is logged.
- The daemon dying must not take the session with it. Clients reconnect with backoff, and the shell shows a non-modal notice.

### `pam.rs`

```rust
/// The PAM conversation. The password never leaves this module.
pub struct PamAuthenticator {
    handle: pam::PamHandle,
}

impl PamAuthenticator {
    /// Check a password against PAM.
    pub fn authenticate(username: &str, password: &str) -> Result<PamIdentity, PamError>;

    /// The user's real display name and avatar.
    pub fn identity(username: &str) -> Option<PamIdentity>;
}

pub struct PamIdentity {
    pub username: String,
    pub display_name: String,
    pub avatar: Option<PathBuf>,
}
```

**Internal notes:**
- The `pam` crate wraps libpam. We use PAM's own service name (`login`), so the system's rules apply — including `pam_faillock`, `pam_fprintd`, and anything else the administrator configured.
- **The password is zeroed after use.** It is written into a buffer that is cleared before it goes out of scope.

### `power.rs`

```rust
pub struct PowerState {
    pub on_battery: bool,
    pub percentage: u8,
    pub charging: bool,
    /// Seconds until the screen blanks.
    pub idle_until: u64,
}

impl PowerState {
    pub fn poll(&mut self) -> PowerState;
    pub fn should_dim(&self, now: u64) -> bool;
    pub fn should_suspend(&self, now: u64) -> bool;
}
```

**Internal notes:**
- The idle timer is driven by input activity, not by a poll of the whole system.
- The idle and suspend timeouts come from the settings, so they work even when the desktop is not running.

## The tests that must exist

| Test | What it checks |
|---|---|
| `settings_save_is_atomic` | An interrupted write leaves the old file intact |
| `settings_validate_rejects_bad_enum` | An unknown enum value is rejected |
| `settings_reload_picks_up_change` | A change on disk is picked up |
| `notifications_group_by_app` | Two notifications from the same app group together |
| `clipboard_secret_not_stored` | A secret entry is not kept in the history |
| `daemon_survives_bad_client` | A client sending garbage does not kill the daemon |
| `daemon_rejects_ungranted_scope` | A message outside the granted scope is refused |
| `pam_zeroes_password` | The password buffer is cleared after use |

## Next

- [08 Packages](08%20Packages.md)
- [10 Build order](10%20Build%20order.md)
