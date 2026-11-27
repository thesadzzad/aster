# 03 — `ast-ui`

**The design system. Colours, spacing, type, widgets, and accessibility.**

This crate knows nothing about the GPU. It produces a `DrawList` and hands it to `ast-render`. That split is deliberate: the design system can be tested without a graphics card.

**Depends on:** `ast-core`, `serde`, `toml`, `smallvec`
**Used by:** `ast-shell`, `ast-greeter`, `ast-files`
**Contains `unsafe`:** no

## Files

| File | What lives there |
|---|---|
| `src/lib.rs` | Module declarations, re-exports |
| `src/token.rs` | `Tokens` — the design tokens: colour, spacing, radii, durations, type scale |
| `src/theme.rs` | `Theme` — a named set of tokens, light and dark |
| `src/scene.rs` | `Scene` — the retained tree of widgets |
| `src/layout.rs` | `Layout` — computing sizes and positions |
| `src/widget/mod.rs` | The `Widget` trait and the widget registry |
| `src/widget/button.rs` | `Button` |
| `src/widget/toggle.rs` | `Toggle` |
| `src/widget/slider.rs` | `Slider` |
| `src/widget/text_field.rs` | `TextField` |
| `src/widget/list.rs` | `List`, `ListRow` |
| `src/widget/menu.rs` | `Menu`, `MenuItem` |
| `src/widget/popover.rs` | `Popover` |
| `src/widget/scroll.rs` | `ScrollView` |
| `src/input.rs` | `InputEvent`, `InputState`, key and pointer handling |
| `src/a11y.rs` | `A11yNode`, `Role`, `A11yTree` |
| `src/style.rs` | `Style` — the resolved styling for one widget |

## Public API

### `token.rs`

```rust
/// Every design decision in one struct.
#[derive(Debug, Clone, PartialEq)]
pub struct Tokens {
    pub colors: Colors,
    pub spacing: Spacing,
    pub radii: Radii,
    pub durations: Durations,
    pub easing: Easing,
    pub typography: Typography,
}

impl Tokens {
    /// The light theme.
    pub fn light() -> Self;
    /// The dark theme.
    pub fn dark() -> Self;
    /// Parse a token file.
    pub fn from_toml(source: &str) -> Result<Self, ThemeError>;
    /// Write the tokens as WGSL constants, for the shader.
    pub fn to_wgsl(&self) -> String;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Colors {
    /// The window and panel backgrounds.
    pub surface: [f8; 4],
    /// Raised elements: menus, popovers.
    pub surface_raised: [f8; 4],
    /// The one accent colour.
    pub accent: [f8; 4],
    pub text: [f8; 4],
    pub text_secondary: [f8; 4],
    pub text_disabled: [f8; 4],
    pub separator: [f8; 4],
    pub shadow: [f8; 4],
    pub danger: [f8; 4],
    pub warning: [f8; 4],
    pub success: [f8; 4],
    /// The privacy indicator green.
    pub recording: [f8; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spacing {
    /// All spacing is a multiple of 8. 4 is only for optical corrections.
    pub xs: u32,  // 4
    pub sm: u32,  // 8
    pub md: u32,  // 16
    pub lg: u32,  // 24
    pub xl: u32,  // 32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Radii {
    pub small: f32,   // 4
    pub medium: f32,  // 8
    pub large: f32,   // 12
    pub pill: f32,    // 999
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Durations {
    pub state: f32,   // 150ms
    pub panel: f32,   // 250ms
    pub window: f32,  // 400ms
    pub reduced: f32, // 50ms
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Easing {
    pub standard: [f32; 4],   // cubic bezier control points
    pub emphasized: [f32; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Typography {
    pub font_family: String,
    pub font_fallbacks: Vec<String>,
    pub sizes: TypeScale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeScale {
    pub caption: f32,  // 11
    pub body: f32,     // 13
    pub callout: f32,  // 15
    pub title: f32,    // 20
    pub large: f32,    // 28
}
```

**Internal notes:**
- `to_wgsl` emits a `const` block. The shaders read these as uniforms, so a theme change is a uniform write, not a pipeline rebuild.
- The font stack is `Inter`, then `Cantarell`, then `Noto Sans`. `fontdb` picks the first that exists on the machine.

### `theme.rs`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub dark: bool,
    pub tokens: Tokens,
    /// Where the accent colour came from.
    pub accent_source: AccentSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccentSource {
    /// Extracted from the wallpaper.
    Wallpaper,
    /// Set by the user.
    Manual,
    /// The default calm blue.
    Default,
}

impl Theme {
    pub fn from_wallpaper(name: &str, wallpaper: &[u8]) -> Result<Self, ThemeError>;
    /// Apply the user's overrides from the settings store.
    pub fn apply_overrides(&mut self, overrides: &[(String, ast_core::settings::Value)]);
}
```

### `scene.rs`

```rust
/// One node in the retained widget tree.
pub struct Scene {
    pub nodes: Vec<Node>,
    pub root: NodeId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u32);

pub struct Node {
    pub id: NodeId,
    pub kind: WidgetKind,
    pub rect: Rect,
    pub style: Style,
    pub children: Vec<NodeId>,
    pub a11y: Option<A11yNode>,
    /// Set when this node needs redrawing.
    pub dirty: bool,
}

/// What kind of widget a node is. The renderer switches on this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetKind {
    Panel,
    Button,
    Toggle,
    Slider,
    TextField,
    ListRow,
    Menu,
    Popover,
    Tooltip,
    Icon,
    Text,
    Image,
    Separator,
    Progress,
    Badge,
    Tabs,
}
```

**Internal notes:**
- The tree is **retained**. A frame does not rebuild it; it walks it and paints what changed.
- `dirty` is set on a node and its ancestors when something changes. The paint pass only walks dirty subtrees.

### `layout.rs`

```rust
/// Compute sizes and positions for the tree.
pub fn layout(scene: &mut Scene, constraints: Constraints) -> LayoutResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Constraints {
    pub width: u32,
    pub height: u32,
    pub min_width: u32,
    pub min_height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LayoutResult {
    pub size: Size,
    /// The number of nodes visited. A benchmark target.
    pub visited: usize,
}
```

**Internal notes:**
- Layout uses `taffy` for flexbox and grid, so the layout engine is a well-tested library and not our code.
- The layout is only run for dirty subtrees.
- `visited` is measured by the benchmark. A layout that visits the whole tree every frame is a bug.

### `widget/mod.rs`

```rust
/// A piece of the interface.
pub trait Widget: Sized {
    /// The kind, for the renderer.
    fn kind(&self) -> WidgetKind;
    /// How big it wants to be.
    fn measure(&self, ctx: &MeasureContext) -> Size;
    /// Where its children go.
    fn place(&mut self, ctx: &mut PlaceContext, rect: Rect);
    /// Turn the node into shapes and text.
    fn paint(&self, ctx: &mut PaintContext);
    /// Handle input. Return true if it was consumed.
    fn handle_event(&mut self, event: &InputEvent, ctx: &mut EventContext) -> bool;
    /// The accessibility node, if any.
    fn a11y_node(&self) -> Option<A11yNode>;
}
```

**Internal notes:**
- `Widget` is a trait, but the tree stores `WidgetKind` not trait objects. The actual widget state lives in a `Vec` of concrete types, dispatched by an enum. **No `Box<dyn Widget>` in the hot path** — dynamic dispatch costs, and the enum dispatch is free.
- The scene graph and the widget tree are two views of the same thing: the widget tree owns the state, the scene is the flattened result of painting.

### `widget/button.rs`

```rust
pub struct Button {
    pub label: String,
    pub icon: Option<String>,
    pub on_click: Option<Box<dyn FnMut() + Send>>,
    pub style: ButtonStyle,
    pub enabled: bool,
    pub pressed: bool,
    pub hovered: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle { Primary, Secondary, Plain, Destructive }
```

### `widget/text_field.rs`

```rust
pub struct TextField {
    pub value: String,
    pub placeholder: String,
    pub focused: bool,
    pub cursor: usize,
    pub masked: bool,   // true for the password field
    pub error: Option<String>,
}

impl TextField {
    /// Insert text at the cursor.
    pub fn insert(&mut self, text: &str);
    pub fn backspace(&mut self);
    pub fn delete_forward(&mut self);
    pub fn move_cursor_left(&mut self);
    pub fn move_cursor_right(&mut self);
}
```

### `widget/scroll.rs`

```rust
pub struct ScrollView {
    pub offset: f32,
    pub content_height: f32,
    pub viewport_height: f32,
    pub velocity: f32,
}

impl ScrollView {
    pub fn scroll_by(&mut self, delta: f32);
    /// Advance the fling animation.
    pub fn tick(&mut self, dt: f32) -> bool;
    pub fn max_offset(&self) -> f32;
}
```

**Internal notes:**
- Fling uses a simple exponential decay, integrated on the frame clock so the speed does not depend on the refresh rate.

### `input.rs`

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum InputEvent {
    PointerMoved { x: f32, y: f32 },
    PointerPressed { x: f32, y: f32, button: u8 },
    PointerReleased { x: f32, y: f32, button: u8 },
    PointerScrolled { x: f32, y: f32, delta: f32 },
    KeyPressed { key: Key, text: Option<String>, modifiers: Modifiers },
    KeyReleased { key: Key, modifiers: Modifiers },
    /// Text from an input method. Separate from key events.
    TextCommitted { text: String },
    FocusChanged { target: Option<NodeId> },
    WindowResized { width: u32, height: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub super_key: bool,
}
```

**Internal notes:**
- `TextCommitted` is separate from key events because that is how `text-input-v3` works. An IME sends composed text; the key events are just the physical keys.
- Every key event also carries the produced text when there is one, so a normal keyboard does not need the IME path.

### `a11y.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Application,
    Window,
    Panel,
    Button,
    ToggleButton,
    Slider,
    TextField,
    List,
    ListItem,
    Menu,
    MenuItem,
    Label,
    Image,
    Separator,
    ProgressBar,
    Tab,
    TabList,
    Tooltip,
    StatusBar,
}

#[derive(Debug, Clone, PartialEq)]
pub struct A11yNode {
    pub role: Role,
    /// The name a screen reader announces.
    pub name: String,
    /// A longer description.
    pub description: String,
    pub value: Option<String>,
    pub enabled: bool,
    pub focused: bool,
    pub checked: Option<bool>,
    pub children: Vec<A11yNode>,
}

/// The whole tree, for the AT-SPI bridge.
pub struct A11yTree { pub root: A11yNode }

impl A11yTree {
    /// Walk the tree in order.
    pub fn visit(&self, f: &mut impl FnMut(&A11yNode));
}
```

**Internal notes:**
- The a11y tree is built **from the widget tree**, in the same walk that paints. It is never a separate thing that can drift out of sync.
- Every widget that draws something visible must produce an `A11yNode` with a name. The test `every_interactive_widget_has_a_name` enforces this.

### `style.rs`

```rust
/// The resolved styling for one widget instance.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub background: Option<[f8; 4]>,
    pub foreground: [f8; 4],
    pub border_radius: f32,
    pub border: Option<([f8; 4], f32)>,
    pub padding: Insets,
    pub font_size: f32,
    pub font_weight: u16,
    /// Whether this element blurs what is behind it.
    pub backdrop_blur: bool,
    pub shadow: Option<(f32, f32, f32)>,   // x, y, blur radius
}
```

## The tests that must exist

| Test | What it checks |
|---|---|
| `tokens_parse_toml` | A token file parses into the expected values |
| `tokens_to_wgsl_roundtrip` | The generated WGSL contains every colour |
| `spacing_is_multiple_of_eight` | Every spacing value is a multiple of 8 |
| `layout_flex_basics` | A row lays out children left to right at the right sizes |
| `layout_visited_is_bounded` | Laying out a static tree does not grow with the number of frames |
| `text_field_insert_and_delete` | Typing and backspacing behave correctly |
| `text_field_masked` | A masked field does not paint its value |
| `every_interactive_widget_has_a_name` | No widget is drawn without an accessibility name |
| `a11y_tree_matches_scene` | The a11y tree has the same node count as the scene |
| `scene_dirty_marks_ancestors` | Marking a node dirty marks its parents |
| `reduced_motion_durations` | The reduced-motion token set caps every duration at 50ms |

## Next

- [04 ast-ipc](04%20ast-ipc.md) — how the parts talk
- [06 ast-shell and ast-greeter](06%20ast-shell%20and%20ast-greeter.md) — what uses this
