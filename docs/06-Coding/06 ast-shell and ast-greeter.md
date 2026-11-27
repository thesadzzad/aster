# 06 — `ast-shell` and `ast-greeter`

**The visible parts. The panels on screen, and the login screen.**

**Depends on:** `ast-ui`, `ast-render`, `ast-core`, `ast-ipc`
**Used by:** nothing — these are the programs the user sees
**Contains `unsafe`:** no

## `ast-shell`

One process. Every panel is a layer-shell surface in it.

### Files

| File | What lives there |
|---|---|
| `src/main.rs` | Starts the shell, parses the flags, sets up the GPU |
| `src/app.rs` | `ShellApp` — owns every panel and the event loop |
| `src/surface.rs` | `ShellSurface` — one layer-shell surface and its panel |
| `src/island.rs` | The Dynamic Island |
| `src/menubar.rs` | The menu bar |
| `src/dock.rs` | The dock |
| `src/launcher.rs` | The app launcher |
| `src/panel/mod.rs` | The panel trait |
| `src/panel/control_center.rs` | The Control Centre |
| `src/panel/notification_center.rs` | The Notification Centre |
| `src/theme_watcher.rs` | Reloading the theme when it changes |
| `src/clock.rs` | The clock, without blocking on the wall clock |

### `app.rs`

```rust
pub struct ShellApp {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: AdapterInfo,
    pub theme: Theme,
    pub shaper: Shaper,
    pub cache: ShapingCache,
    pub atlas: GlyphAtlas,
    pub ipc: ipc::Client,
    /// The panels. Each is one surface.
    pub panels: Vec<ShellSurface>,
    /// The session state, from the compositor.
    pub session: SessionState,
    /// The animations currently running.
    pub animations: Vec<Animation>,
}

impl ShellApp {
    pub fn new() -> Result<Self, ShellError>;
    /// The main loop. Runs until the shell is told to stop.
    pub fn run(&mut self) -> Result<(), ShellError>;

    /// Handle one frame.
    fn frame(&mut self) -> FrameOutput;

    /// Advance every animation and paint the dirty panels.
    fn paint(&mut self, encoder: &mut wgpu::CommandEncoder);
}

pub enum FrameOutput {
    /// Nothing changed. The compositor skips the frame.
    Idle,
    /// Something was drawn.
    Drawn,
}
```

**Internal notes:**
- The event loop is driven by the compositor's frame clock. `calloop` gives us the loop; the compositor sends a tick when a frame is due.
- **All the panels share one device, one queue, one font atlas, one shaping cache.** That is the whole reason they can animate in lockstep.
- The animation list is a flat `Vec`. Each animation ticks, and the ones that changed mark their panel dirty.

### `surface.rs`

```rust
/// One panel on screen.
pub struct ShellSurface {
    pub name: String,
    /// The layer-shell role: top, bottom, or overlay.
    pub layer: Layer,
    pub anchor: Anchor,
    pub width: u32,
    pub height: u32,
    pub panel: Box<dyn Panel>,
    /// The render surface.
    pub render: ast_render::Surface,
    /// The state the compositor knows about.
    pub wayland_surface: WaylandSurface,
}

pub trait Panel {
    /// The name, for debugging.
    fn name(&self) -> &'static str;
    /// How big should this be?
    fn size(&self, available: Size) -> Size;
    /// Draw the contents.
    fn paint(&self, ctx: &mut PaintContext);
    /// Handle input.
    fn handle_event(&mut self, event: &InputEvent) -> bool;
    /// The accessibility tree for this panel.
    fn a11y(&self) -> Option<A11yNode>;
}
```

**Internal notes:**
- The `Box<dyn Panel>` is fine here — there are a handful of panels, and they are not in the per-frame hot path. The **widget** tree inside a panel avoids dynamic dispatch; the panel boundary does not.
- A panel that panics is caught by the watchdog, and only that panel is restarted.

### `island.rs` — the Dynamic Island

```rust
pub struct Island {
    /// The compact size.
    pub compact: Size,
    /// The expanded size.
    pub expanded: Size,
    /// The morph between them.
    pub morph: Spring,
    /// What the island is showing.
    pub content: IslandContent,
    pub hovered: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IslandContent {
    Idle,
    NowPlaying { title: String, artist: String, artwork: Option<TextureId>, position: f32, duration: f32, playing: bool },
    Notifications { items: Vec<Notification>, expanded: bool },
    Timer { label: String, remaining: f32, running: bool },
    Clipboard { text: String },
    Recording { elapsed: f32 },
    System { icon: IslandIcon, label: String },
}

impl Island {
    pub fn new() -> Self;
    /// Expand or collapse. The spring keeps its velocity so the animation
    /// continues from where it is if it is interrupted.
    pub fn set_expanded(&mut self, expanded: bool);
    pub fn tick(&mut self, dt: f32) -> bool;
    /// The current size, interpolated between compact and expanded.
    pub fn current_size(&self) -> Size;
    /// What the island shows when collapsed.
    pub fn collapsed_summary(&self) -> IslandContent;
}
```

**Internal notes:**
- **The morph is a critically damped spring** (`Spring::ISLAND`, ω = 18). Apple's island does not bounce, so the damping ratio is exactly 1.0.
- The size interpolates on both axes. The content cross-fades over 150ms.
- **The island is one surface with a real backdrop blur.** The blur is the most expensive thing we draw, so it has its own budget and it degrades first (see `RenderQuality`).
- The island anchors to the notch when the output has one. The notch is detected from the output's EDID.

### `menubar.rs`

```rust
pub struct MenuBar {
    /// The focused app's menus.
    pub app_menus: Vec<Menu>,
    /// The status items on the right.
    pub items: Vec<StatusItem>,
    /// An open menu.
    pub open: Option<MenuId>,
}

pub struct Menu {
    pub title: String,
    pub items: Vec<MenuItem>,
}

pub struct MenuItem {
    pub label: String,
    pub shortcut: Option<String>,
    pub action: Option<String>,
    pub separator: bool,
    pub checked: bool,
    pub enabled: bool,
}

pub enum StatusItem {
    Island,
    Volume(u8, bool),
    Network(NetworkState),
    Battery { percentage: u8, charging: bool },
    InputSource(String),
    ScreenRecording,
    Clock { time: String, date: String },
}
```

**Internal notes:**
- App menus come from the app's own D-Bus menu export. An app that exports nothing gets About and Quit.
- The shortcuts are shown the way a person says them: "Ctrl-Shift-N", not "ctrl+shift+n".
- The clock is updated by a timer that ticks the display, but the clock value itself is formatted without blocking.

### `dock.rs`

```rust
pub struct Dock {
    pub items: Vec<DockItem>,
    pub magnification: f32,
    /// The size of each icon.
    pub icon_size: f32,
}

pub struct DockItem {
    pub app_id: String,
    pub name: String,
    pub icon: TextureId,
    pub running: bool,
    /// The number of windows this app has open.
    pub windows: u32,
    pub pinned: bool,
}

impl Dock {
    /// The size of an icon at a given position, with magnification.
    pub fn icon_scale(&self, index: usize, pointer_x: Option<f32>) -> f32;
}
```

**Internal notes:**
- The magnification is computed on the GPU. The CPU sends the pointer position and the icon positions; the shader does the scaling. **No per-frame geometry rebuild.**
- When there are more than about twenty items, the magnification is reduced.

### `launcher.rs`

```rust
pub struct Launcher {
    pub query: String,
    pub results: Vec<LaunchResult>,
    pub selected: usize,
    pub mode: LauncherMode,
}

pub enum LauncherMode {
    Apps,
    Files,
    Calculator,
    Clipboard,
    Web,
}

pub struct LaunchResult {
    pub kind: ResultKind,
    pub title: String,
    pub subtitle: Option<String>,
    pub icon: Option<TextureId>,
    pub score: f32,
}

impl Launcher {
    /// Search everything. The order is apps, then files, then the calculator.
    pub fn search(&mut self, query: &str);
    /// Move the selection.
    pub fn move_selection(&mut self, delta: i32);
}
```

**Internal notes:**
- The search is fuzzy, and it is fast. A linear scan over a few thousand app entries is fine.
- The calculator is evaluated on a simple expression parser, not a full language.
- The launcher is opened with `Super+Space` and is one surface doing search, calculator, and clipboard history.

### `clock.rs`

```rust
/// A clock that does not block.
pub struct Clock {
    /// The time, updated by a timer.
    pub now: OffsetDateTime,
    /// Whether to show 24-hour time.
    pub hour_24: bool,
    /// Whether to show the date.
    pub show_date: bool,
    pub format: ClockFormat,
}

pub enum ClockFormat {
    /// Monday, 27 November
    DayMonth,
    /// 27 Nov
    MonthDay,
    Numeric,
    Relative,
}

impl Clock {
    pub fn format_time(&self) -> String;
    pub fn format_date(&self) -> String;
}
```

**Internal notes:**
- The clock must not call the system clock in the frame loop. It is updated once a minute by a timer and read from memory.
- `ClockFormat::Relative` needs "in 5 minutes", which means knowing the current time — again, read from memory, not from the clock.

### `theme_watcher.rs`

```rust
/// Reload the theme when the token file changes.
pub struct ThemeWatcher {
    path: PathBuf,
    last_modified: SystemTime,
    pub theme: Theme,
}

impl ThemeWatcher {
    pub fn new(path: PathBuf) -> Self;
    /// Check for a change. Cheap enough to call once a second.
    pub fn poll(&mut self) -> bool;
}
```

**Internal notes:**
- A theme change updates the tokens, rewrites the WGSL constants, and repaints every panel. **No restart, no pipeline rebuild.**
- The accent colour from the wallpaper follows the same path.

## `ast-greeter`

### Files

| File | What lives there |
|---|---|
| `src/main.rs` | Starts the greeter and connects to the compositor's socket |
| `src/ui.rs` | The login screen: wallpaper, name, password field |
| `src/auth.rs` | Talking to the daemon about the password |

### `ui.rs`

```rust
pub struct GreeterUi {
    pub wallpaper: Option<TextureId>,
    pub accounts: Vec<Account>,
    pub selected: usize,
    pub password: TextField,
    pub error: Option<String>,
    pub session: String,
    pub shaking: bool,
}

pub struct Account {
    pub username: String,
    pub display_name: String,
    pub avatar: Option<TextureId>,
}

impl GreeterUi {
    /// Read the accounts from the system's accounts service.
    pub fn load_accounts() -> Vec<Account>;
    /// The blur strength for the wallpaper.
    pub fn wallpaper_blur(&self) -> f32;
    /// The accent colour, taken from the wallpaper.
    pub fn accent(&self) -> [u8; 4];
}
```

**Internal notes:**
- The greeter draws the wallpaper with a blur and a darkening layer. The blur is a real GPU blur, not a pre-blurred image.
- The username is centred, large, and semibold.
- A wrong password shakes the field. It does not open a dialog.
- The greeter's accent colour comes from the wallpaper, the same way the desktop does.

### `auth.rs`

```rust
/// Talk to the daemon about the password.
pub struct Auth {
    ipc: ipc::Client,
}

impl Auth {
    pub fn new() -> Result<Self, AuthError>;
    /// Send the password. The daemon does the PAM conversation.
    pub async fn authenticate(&mut self, username: &str, password: &str) -> Result<(), AuthError>;
    /// Start the session once the password is accepted.
    pub async fn start_session(&mut self, username: &str, session: &str) -> Result<(), AuthError>;
}
```

**Internal notes:**
- **The password never enters the greeter's own memory beyond the call.** It is handed to the daemon, which passes it to PAM. This is a deliberate boundary.
- The error from PAM is translated into something a person can read: "Wrong password", not "Authentication failure".

## The tests that must exist

| Test | What it checks |
|---|---|
| `island_spring_no_overshoot` | The island never passes its target size |
| `island_interrupt_keeps_velocity` | Clicking again mid-animation does not restart it |
| `menubar_shortcuts_are_human` | A shortcut is formatted as "Ctrl-Shift-N" |
| `dock_magnification_falls_off` | The magnification is zero far from the pointer |
| `clock_does_not_read_system_clock` | Formatting the clock reads only cached values |
| `launcher_finds_apps` | Searching finds a known app |
| `launcher_calculator` | "2+2" gives 4 |
| `greeter_lists_accounts` | Accounts load from the accounts service |
| `greeter_password_not_stored` | The password is not kept in the greeter's state |

## Next

- [07 astd and services](07%20astd%20and%20services.md)
- [10 Build order](10%20Build%20order.md)
