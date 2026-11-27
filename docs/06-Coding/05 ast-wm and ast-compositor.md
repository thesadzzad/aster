# 05 — `ast-wm` and `ast-compositor`

**The compositor: the program that draws your windows and manages where they go.**

`ast-wm` is pure policy. `ast-compositor` is the Wayland server that puts it on screen.

**Depends on:** `ast-wm` → `ast-core`, `ast-ipc`. `ast-compositor` → `ast-wm`, `ast-protocol`, `smithay`, `calloop`
**Used by:** nothing else — the compositor is the top of the stack
**Contains `unsafe`:** `ast-compositor` only (DRI and GBM calls)

## `ast-wm` — the window manager

### Files

| File | What lives there |
|---|---|
| `src/lib.rs` | Module declarations |
| `src/window_map.rs` | `WindowMap` — which client surface is which window |
| `src/focus.rs` | `FocusManager` |
| `src/workspaces.rs` | `WorkspaceManager` |
| `src/snap.rs` | `SnapManager` — the snap layouts and the hover preview |
| `src/move_resize.rs` | `MoveResizeState` — the drag and resize in progress |
| `src/keybinds.rs` | `Keybinds` — the action table |
| `src/actions.rs` | `Action` — every thing a keybind or a menu item can do |

### `window_map.rs`

```rust
/// Connects Wayland surfaces to windows.
pub struct WindowMap {
    map: HashMap<SurfaceId, WindowId>,
    reverse: HashMap<WindowId, SurfaceId>,
}

impl WindowMap {
    pub fn insert(&mut self, surface: SurfaceId, window: WindowId);
    pub fn remove(&mut self, surface: SurfaceId) -> Option<WindowId>;
    pub fn window_for(&self, surface: SurfaceId) -> Option<WindowId>;
    pub fn surface_for(&self, window: WindowId) -> Option<SurfaceId>;
}
```

### `focus.rs`

```rust
pub struct FocusManager {
    focused: Option<WindowId>,
    /// The order the user interacted with windows. Alt+Tab walks this backwards.
    history: Vec<WindowId>,
}

impl FocusManager {
    pub fn focus(&mut self, window: WindowId);
    pub fn unfocus(&mut self, window: WindowId);
    /// The next window for the switcher.
    pub fn next(&self) -> Option<WindowId>;
    pub fn previous(&self) -> Option<WindowId>;
    /// Raise a window above the others.
    pub fn raise(&mut self, window: WindowId);
}
```

### `snap.rs`

```rust
pub enum SnapLayout { Half, Quarter, Third }

/// The window that is being dragged.
pub struct SnapState {
    pub window: WindowId,
    pub active_zone: Option<SnapZone>,
    pub active_layout: Option<SnapLayout>,
    /// The preview rectangle shown while dragging.
    pub preview: Option<Rect>,
}

impl SnapState {
    /// Which zone is the pointer over?
    pub fn zone_for_point(&self, area: Rect, pointer: Point) -> Option<SnapZone>;
    /// The preview rect for the current zone.
    pub fn preview_rect(&self, area: Rect) -> Option<Rect>;
    /// The zones in the layout, in the order they are shown.
    pub fn zones(layout: SnapLayout) -> &'static [SnapZone];
}
```

**Internal notes:**
- The eight snap zones and the two layouts (half = left/right; quarter = four corners; third = three columns) are a fixed table.
- The preview is drawn by the compositor itself, as a translucent rectangle, not by the shell. That is why it appears instantly, without a round trip over the socket.

### `actions.rs`

```rust
/// Everything a keybind or a menu item can do.
pub enum Action {
    FocusNext,
    FocusPrevious,
    MoveToWorkspace(u8),
    SwitchToWorkspace(u8),
    ToggleFullscreen,
    ToggleFloating,
    CloseWindow,
    Snap(SnapLayout),
    Quit,
}
```

### `keybinds.rs`

```rust
pub struct Keybinds {
    map: HashMap<Chord, Action>,
}

impl Keybinds {
    /// The default bindings, in the style people expect from Windows.
    pub fn defaults() -> Self;
    pub fn lookup(&self, chord: &Chord) -> Option<Action>;
    pub fn set(&mut self, chord: Chord, action: Action);
}
```

## `ast-compositor` — the Wayland server

### Files

| File | What lives there |
|---|---|
| `src/main.rs` | Starts the event loop |
| `src/compositor.rs` | `AsterCompositor` — the Smithay compositor state |
| `src/state.rs` | `State` — everything the compositor owns |
| `src/backend.rs` | The DRM backend, the GBM allocator, the outputs |
| `src/output.rs` | `OutputState` — one screen |
| `src/surface.rs` | `SurfaceData` — per-client surface state |
| `src/workspace.rs` | `WorkspaceSurface` — a window that can be tiled |
| `src/xdg.rs` | The `xdg-shell` handlers |
| `src/layer.rs` | The `wlr-layer-shell` handlers — the menu bar, the dock, the island |
| `src/input.rs` | Input handling: `libinput`, seat, cursor |
| `src/frame_loop.rs` | The frame loop: when to draw, and what to draw |
| `src/render.rs` | The GLES renderer, and the direct scanout path |
| `src/greeter.rs` | **Greeter mode** — the compositor before login |
| `src/session.rs` | Switching from greeter mode to desktop mode |
| `src/xwayland.rs` | Starting XWayland |

### `state.rs`

```rust
pub struct State {
    pub compositor: AsterCompositor,
    pub windows: WindowMap,
    pub focus: FocusManager,
    pub workspaces: WorkspaceManager,
    pub snap: SnapState,
    pub move_resize: Option<MoveResizeState>,
    pub mode: SessionMode,
    pub outputs: HashMap<OutputId, OutputState>,
    /// Set when a frame must be drawn.
    pub needs_redraw: bool,
}

pub enum SessionMode {
    /// Before login. No workspaces, no apps, just the greeter.
    Greeter,
    /// The user's session.
    Desktop,
}
```

### `frame_loop.rs` — the most important file in the compositor

```rust
pub struct FrameLoop {
    /// The frame budget in nanoseconds. 4ms at 144Hz.
    pub budget_ns: u64,
    /// The time the last frame took.
    pub last_frame_ns: u64,
    /// Frames that went over budget in this session.
    pub missed_frames: u64,
    frames: u64,
    /// A ring buffer of the last 120 frame durations, for the frame debugger.
    history: [u32; 120],
    history_pos: usize,
}

impl FrameLoop {
    /// Should we draw now?
    pub fn should_draw(&self, dirty: bool) -> bool;
    /// Record how long a frame took.
    pub fn record(&mut self, duration_ns: u64);
    /// The 99th percentile frame time in milliseconds.
    pub fn p99_ms(&self) -> f32;
    /// Did we blow the budget?
    pub fn exceeded_budget(&self) -> bool;
}
```

**Internal notes:**
- **The frame budget is 4ms at 144Hz.** If a frame takes longer, the next frame is skipped rather than queued. A late frame is worse than a missing one.
- `needs_redraw` is set by anything that changes what is on screen: a window moved, a surface damaged, the pointer moved over a client.
- The ring buffer is what the frame debugger shows. It is also what the `frame-time` benchmark reads.
- The rule from the architecture doc holds: **no business logic in the frame loop.** Input → state → layout → render → present. All the state work happens in `ast-wm` and `ast-core`.

### `render.rs`

```rust
pub struct Renderer {
    gles: smithay::backend::renderer::gles::GlesRenderer,
    /// The buffer we draw the frame into.
    framebuffer: Option<smithay::backend::renderer::gles::GlesTexture>,
    /// True when the last frame can be shown directly, without copying.
    can_scanout: bool,
}

impl Renderer {
    pub fn new(gles: GlesRenderer) -> Self;
    /// Draw the whole scene.
    pub fn draw(
        &mut self,
        state: &State,
        output: &OutputState,
        buffer_age: u32,
    ) -> bool;
    /// Can this frame go straight to the screen?
    pub fn try_direct_scanout(&self, state: &State) -> Option<SurfaceId>;
}
```

**Internal notes:**
- **Direct scanout** applies only when exactly one fullscreen surface covers the output and nothing else is visible. It skips the copy entirely. This is why a fullscreen video costs under 1ms.
- Otherwise the whole scene is drawn into a framebuffer and copied out.
- The renderer is Smithay's GLES renderer, because there is no Vulkan backend in Smithay yet. See [Rendering](../02-Architecture/Rendering.md).

### `greeter.rs` — greeter mode

```rust
/// The compositor running as a login screen.
pub struct GreeterMode {
    /// The wallpaper being drawn behind the login form.
    pub wallpaper: Option<wgpu::Texture>,
    /// The greeter's own surfaces, drawn the same way as any other client.
    pub greeter_surfaces: Vec<SurfaceId>,
    /// The wallpaper's accent colour, given to the greeter.
    pub accent: [u8; 4],
}

impl GreeterMode {
    pub fn new() -> Self;
    /// Draw the wallpaper and the greeter's surfaces.
    pub fn paint(&self, renderer: &mut Renderer, state: &State);
}
```

**Internal notes:**
- Greeter mode is a **mode of the same compositor**, not a separate program. See [ADR-0007 The greeter runs inside our compositor](../05-Decisions/ADR-0007%20The%20greeter%20runs%20inside%20our%20compositor.md).
- In greeter mode: no workspaces, no tiling, no window management. The greeter's surfaces are just drawn.
- The wallpaper is loaded by the compositor so it can be drawn before the user session exists.

### `session.rs` — the handover

```rust
/// Switch the compositor from greeter mode to the user's session.
pub fn enter_desktop(
    state: &mut State,
    display_server: &DisplayServer,
    session: &SessionEnv,
) -> Result<(), SessionError>;

/// What the session needs to start.
pub struct SessionEnv {
    pub user: String,
    pub uid: u32,
    pub display: String,
    pub wayland_socket: PathBuf,
    pub xdg_runtime_dir: PathBuf,
}
```

**Internal notes:**
- **The compositor process does not restart.** It changes mode, starts the session's services, and starts XWayland.
- The greeter's surfaces are destroyed and the session's surfaces appear. Because it is the same process and the same GPU context, there is no flash.
- The session is started through the display server (`greetd`), which execs the session with the right environment.

### `backend.rs`

```rust
pub struct Backend {
    pub drm: drm::Device,
    pub gbm: gbm::Device,
    pub outputs: Vec<OutputState>,
}

impl Backend {
    pub fn new() -> Result<Backend, BackendError>;
    /// Handle a hotplug event.
    pub fn handle_hotplug(&mut self, state: &mut State);
    /// The output's current mode and position.
    pub fn output_state(&self, id: OutputId) -> Option<&OutputState>;
}
```

**Internal notes:**
- The DRM backend is opened with `DRM_MASTER` when we are the only session, or without it when we are nested.
- Hotplug must be handled without blocking. A monitor that appears mid-session must not freeze the compositor.

### `input.rs`

```rust
pub struct InputState {
    pub pointer: Point,
    pub pointer_pressed: bool,
    pub modifiers: Modifiers,
    /// The compositor's own keyboard map, from xkbcommon.
    pub keyboard: xkbcommon::keyboard::Keyboard,
}

impl InputState {
    pub fn handle_input(&mut self, state: &mut State, event: &InputEvent);
}
```

**Internal notes:**
- The compositor gets keyboard events first. If no client has focus, the compositor handles the shortcut itself.
- A shortcut is only acted on when the key event was not sent to a client. This is the standard Wayland rule.

### `xwayland.rs`

```rust
/// Start XWayland.
pub fn start_xwayland(state: &mut State) -> Result<XWaylandHandle, XWaylandError>;
```

**Internal notes:**
- XWayland is **mandatory**. A large share of Arch apps are X11-only.
- It is started lazily but automatically. A user never has to enable it.

## The tests that must exist

| Test | What it checks |
|---|---|
| `window_map_roundtrip` | Surface to window and back |
| `focus_history_order` | Alt+Tab walks the history backwards |
| `snap_zones_cover_area` | The eight zones tile the area with no gaps |
| `snap_preview_matches_zone` | The preview rect equals the zone rect |
| `keybind_defaults` | The default bindings match the expected chords |
| `frame_loop_skips_when_not_dirty` | A clean frame does not draw |
| `frame_loop_counts_misses` | A frame over budget increments the miss counter |
| `frame_loop_p99` | The 99th percentile is computed from the ring buffer |
| `session_mode_transition` | Switching from greeter to desktop keeps the compositor alive |
| `direct_scanout_only_for_fullscreen` | Scanout is refused when more than one surface is visible |

## Next

- [06 ast-shell and ast-greeter](06%20ast-shell%20and%20ast-greeter.md)
- [10 Build order](10%20Build%20order.md)
