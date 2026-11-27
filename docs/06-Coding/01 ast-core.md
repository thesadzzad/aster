# 01 — `ast-core`

**Pure logic. No files, no network, no threads, no clock, no GPU.**

This crate is where the correctness lives. Everything hard about Aster's behaviour — where windows go, how the island animates, what a setting means — is decided here, in functions you can call with fake inputs and get the same answer every time.

**Depends on:** `serde`, `serde_json`, `toml`, `smallvec`
**Used by:** everything
**Contains `unsafe`:** no

## Files

| File | What lives there |
|---|---|
| `src/lib.rs` | Module declarations, crate-level `#![forbid(unsafe_code)]`, re-exports |
| `src/geometry.rs` | `Rect`, `Size`, `Point`, `Insets`, `Edges` — plain maths, no floats where integers suffice |
| `src/ids.rs` | `WindowId`, `OutputId`, `SurfaceId`, `SurfaceId` — newtypes over `u64` |
| `src/session/mod.rs` | `SessionState` and the update functions that mutate it |
| `src/session/state.rs` | `SessionState` struct |
| `src/session/window.rs` | `WindowState`, `WindowKind`, `WindowGeometry` |
| `src/session/output.rs` | `OutputState`, `ScaleFactor`, `Transform` |
| `src/session/focus.rs` | `FocusState`, `FocusOrder` |
| `src/session/workspace.rs` | `Workspace`, `WorkspaceId`, `Tag` |
| `src/layout/mod.rs` | `LayoutPolicy`, `LayoutResult`, the entry point |
| `src/layout/tiling.rs` | Master–stack tiling |
| `src/layout/floating.rs` | The floating layer |
| `src/layout/snap.rs` | Snap layouts: halves, quarters, thirds |
| `src/anim/mod.rs` | `Animation`, `Clock`, `Tick` |
| `src/anim/spring.rs` | `Spring` — the critically damped spring |
| `src/anim/tween.rs` | `Tween` — duration + curve |
| `src/anim/curve.rs` | `Curve` — the easing functions |
| `src/settings/mod.rs` | The settings model |
| `src/settings/schema.rs` | `Schema`, `Field`, `FieldType` |
| `src/settings/value.rs` | `Value` — a settings value, typed |
| `src/protocol/mod.rs` | Message and scope types |
| `src/protocol/message.rs` | `Message`, `MessageKind` |
| `src/protocol/scope.rs` | `Scope` |

## Public API

### `geometry.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Point { pub x: i32, pub y: i32 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Size { pub width: u32, pub height: u32 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self;
    pub const fn right(&self) -> i32;
    pub const fn bottom(&self) -> i32;
    pub const fn center(&self) -> Point;
    pub const fn contains(&self, p: Point) -> bool;
    pub fn intersect(&self, other: Rect) -> Option<Rect>;
    pub fn union(&self, other: Rect) -> Rect;
    pub const fn area(&self) -> u64;
    pub fn inset(&self, insets: Insets) -> Rect;
    pub fn offset(&self, dx: i32, dy: i32) -> Rect;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Insets { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }

impl Insets {
    pub const fn all(v: i32) -> Self;
    pub const fn horizontal(v: i32) -> Self;
    pub const fn vertical(v: i32) -> Self;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edges { pub top: bool, pub right: bool, pub bottom: bool, pub left: bool }
```

### `ids.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(pub u64);
impl WindowId { pub const fn new(raw: u64) -> Self; pub const fn raw(&self) -> u64; }
```

`OutputId`, `SurfaceId`, `WorkspaceId` follow the same shape.

### `session/state.rs`

```rust
#[derive(Debug, Clone, Default)]
pub struct SessionState {
    pub windows: Vec<WindowState>,
    pub outputs: Vec<OutputState>,
    pub workspaces: Vec<Workspace>,
    pub focus: FocusState,
    pub active_workspace: WorkspaceId,
}
```

### `session/window.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowKind {
    Tiled,
    Floating,
    /// A surface that is not a normal window: the menu bar, the dock, the island.
    Panel,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowState {
    pub id: WindowId,
    pub app_id: String,
    pub title: String,
    pub kind: WindowKind,
    pub size: Size,
    pub workspace: WorkspaceId,
    pub focused: bool,
    pub fullscreen: bool,
    pub minimized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WindowGeometry {
    pub rect: Rect,
    pub scale: f32,
}
```

### `session/output.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transform { None, Rotate90, Rotate180, Rotate270, Flipped, Flipped90 }

#[derive(Debug, Clone, PartialEq)]
pub struct OutputState {
    pub id: OutputId,
    pub name: String,
    pub size: Size,
    pub scale: f32,
    pub refresh_hz: u32,
    pub transform: Transform,
    pub primary: bool,
}
```

### `session/focus.rs`

```rust
#[derive(Debug, Clone, Default)]
pub struct FocusState {
    pub focused: Option<WindowId>,
    /// The order the user last interacted with windows. Used for Alt+Tab.
    pub order: Vec<WindowId>,
}

impl FocusState {
    pub fn focus(&mut self, id: WindowId);
    pub fn unfocus(&mut self, id: WindowId);
    /// The next window in the switcher order, wrapping around.
    pub fn next_in_order(&self) -> Option<WindowId>;
    pub fn previous_in_order(&self) -> Option<WindowId>;
}
```

### `layout/mod.rs` — the entry point

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection { Horizontal, Vertical }

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayoutPolicy {
    /// Windows fill the output, master on the left.
    MasterStack { master_ratio: f32, split: SplitDirection },
    /// Every window gets an equal share.
    Columns,
    /// Windows do not move. Floating only.
    Freeform,
}

#[derive(Debug, Clone, Default)]
pub struct LayoutResult {
    /// Window id to its geometry.
    pub geometry: Vec<(WindowId, WindowGeometry)>,
    /// The region the floating layer may use.
    pub floating_area: Rect,
}

pub fn compute_layout(
    state: &SessionState,
    policy: LayoutPolicy,
) -> LayoutResult;
```

### `layout/tiling.rs`

```rust
/// Split the area into a master and a stack.
pub fn split_master_stack(
    area: Rect,
    count: usize,
    master_ratio: f32,
    direction: SplitDirection,
) -> Vec<Rect>;

/// Equal columns.
pub fn split_columns(area: Rect, count: usize) -> Vec<Rect>;
```

**Internal notes:**
- `master_ratio` is clamped to `0.15..=0.85`.
- With one window it gets the whole area.
- With two, the second is the only stack member.
- Integer maths only. No floating-point rounding drift between frames.

### `layout/snap.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapZone { Left, Right, Top, Bottom, TopLeft, TopRight, BottomLeft, BottomRight, Center }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapLayout { Half, Quarter, Third }

pub fn snap_zone_rect(area: Rect, zone: SnapZone) -> Rect;
pub fn snap_layout_rects(area: Rect, layout: SnapLayout) -> Vec<Rect>;
```

### `anim/curve.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Curve {
    /// Apple's standard ease-out. The default for entrances.
    Standard,
    /// Ease-in-out. The default for morphs.
    Emphasized,
    Linear,
}

impl Curve {
    pub fn apply(&self, t: f32) -> f32;
}
```

### `anim/spring.rs`

```rust
/// A critically damped spring. No overshoot — Apple's island does not bounce.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    /// Angular frequency. Higher is faster.
    pub omega: f32,
}

impl Spring {
    /// The island's morph: ω = 18, critically damped.
    pub const ISLAND: fn() -> Spring;
    pub fn new(value: f32, omega: f32) -> Self;
    /// Move the target. Velocity is preserved so an interrupted animation continues.
    pub fn retarget(&mut self, target: f32);
    /// Advance by `dt` seconds. Returns true while still moving.
    pub fn tick(&mut self, dt: f32) -> bool;
    pub fn is_settled(&self) -> bool;
}
```

**Internal notes:**
- `tick` integrates the critically damped spring analytically, not with Euler steps. A fixed 60Hz assumption would make the animation speed depend on the refresh rate.
- Settled when `|value - target| < 0.001` and `|velocity| < 0.01`.

### `anim/tween.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    pub from: f32,
    pub to: f32,
    pub elapsed: f32,
    pub duration: f32,
    pub curve: Curve,
}

impl Tween {
    pub const DURATION_STATE: f32 = 0.150;
    pub const DURATION_PANEL: f32 = 0.250;
    pub const DURATION_WINDOW: f32 = 0.400;
    pub const DURATION_REDUCED: f32 = 0.050;

    pub fn new(from: f32, to: f32, duration: f32, curve: Curve) -> Self;
    pub fn tick(&mut self, dt: f32) -> bool;
    pub fn value(&self) -> f32;
}
```

### `anim/mod.rs`

```rust
/// What the shell is currently animating. One per animated thing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Animation {
    /// The Dynamic Island's size.
    IslandSize(Spring),
    /// A window's open/close progress, 0..1.
    Window(Spring),
    /// A generic opacity or offset.
    Value(Tween),
}

impl Animation {
    pub fn tick(&mut self, dt: f32) -> bool;
    pub fn is_settled(&self) -> bool;
}
```

### `settings/value.rs`

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Enum(String),
    Color([u8; 4]),
    List(Vec<Value>),
}

impl Value {
    pub fn as_bool(&self) -> Option<bool>;
    pub fn as_int(&self) -> Option<i64>;
    pub fn as_str(&self) -> Option<&str>;
    pub fn type_name(&self) -> &'static str;
}
```

### `settings/schema.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType { Bool, Int, Float, Str, Enum, Color, List }

#[derive(Debug, Clone)]
pub struct Field {
    pub key: &'static str,
    pub ty: FieldType,
    pub default: Value,
    /// The values allowed, for `FieldType::Enum`.
    pub options: &'static [&'static str],
}

#[derive(Debug, Clone)]
pub struct Schema { pub fields: &'static [Field] }

impl Schema {
    pub fn field(&self, key: &str) -> Option<&Field>;
    pub fn validate(&self, key: &str, value: &Value) -> Result<(), SettingsError>;
}
```

### `settings/mod.rs`

```rust
/// The three layers. Later layers win.
#[derive(Debug, Clone, Default)]
pub struct SettingsLayers {
    pub defaults: HashMap<String, Value>,
    pub system: HashMap<String, Value>,
    pub user: HashMap<String, Value>,
}

impl SettingsLayers {
    /// The effective value: user, else system, else default.
    pub fn effective(&self, schema: &Schema, key: &str) -> Option<Value>;
    /// Every key that differs from the default. This is what the UI shows as "changed".
    pub fn overrides(&self, schema: &Schema) -> Vec<(String, Value)>;
    pub fn validate(&self, schema: &Schema) -> Result<(), SettingsError>;
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("unknown setting: {0}")]
    Unknown(String),
    #[error("wrong type for {key}: expected {expected}")]
    WrongType { key: String, expected: &'static str },
    #[error("{0} is not a valid value for {1}")]
    NotAllowed(String, String),
}
```

### `protocol/scope.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scope {
    Notify,
    SettingsRead,
    SettingsWrite,
    Clipboard,
    WindowsRead,
    Screenshot,
    Power,
    Portal,
    Auth,
}

impl Scope {
    pub fn as_str(&self) -> &'static str;
    pub fn parse(s: &str) -> Option<Scope>;
    pub fn all() -> &'static [Scope];
}
```

### `protocol/message.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    Error,
}

impl MessageKind {
    /// The wire number. Never reused. Never reordered.
    pub const fn id(&self) -> u16;
    pub const fn from_id(id: u16) -> Option<MessageKind>;
    /// Hot-path messages use the binary codec.
    pub const fn is_hot_path(&self) -> bool;
}

#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    Hello { version: u16, client: String, wants: Vec<Scope> },
    Welcome { version: u16, granted: Vec<Scope>, denied: Vec<Scope>, features: Vec<String> },
    UpgradeRequired { min_version: u16 },
    Notify { app: String, title: String, body: String, urgency: u8, actions: Vec<(String, String)> },
    NotificationClosed { id: u64, reason: u8 },
    GetSetting { key: String },
    SetSetting { key: String, value: Value },
    SettingChanged { key: String, value: Value },
    WindowState { windows: Vec<(WindowId, String, Rect, bool)> },
    Focused { window: Option<WindowId> },
    PerformAction { action: String },
    PowerState { on_battery: bool, percentage: u8 },
    ClipboardChanged { text: String },
    Error { code: u16, message: String },
}
```

**Internal notes:**
- `MessageKind::id` values are frozen. A removed message never reuses its number.
- `is_hot_path` is true for `WindowState`, `Focused`, `PointerMove`. Those use the binary codec.

## The tests that must exist

| Test | What it checks |
|---|---|
| `layout_tiling_counts` | N windows get N non-overlapping rects |
| `layout_tiling_single` | One window gets the whole area |
| `layout_tiling_ratio_clamped` | A ratio of 0.0 or 1.0 is clamped, not honoured |
| `layout_integer_stable` | Layout twice on the same input gives identical bytes |
| `snap_zones_cover_area` | The eight zones tile the area with no gaps or overlaps |
| `spring_settles` | A spring reaches its target in under 2 seconds |
| `spring_no_overshoot` | A critically damped spring never passes its target |
| `spring_retarget_preserves_velocity` | Interrupting does not reset the animation |
| `spring_frame_rate_independent` | Ticking 16 times at 60Hz equals ticking once at 1/60th — within epsilon |
| `curve_endpoints` | Every curve maps 0→0 and 1→1 |
| `settings_layers_precedence` | User beats system beats default |
| `settings_validate_rejects_wrong_type` | A string for an int field is rejected |
| `message_kind_ids_unique` | No two message kinds share a wire number |

## Next

- [02 ast-render](02%20ast-render.md) — the GPU
- [03 ast-ui](03%20ast-ui.md) — the design system
