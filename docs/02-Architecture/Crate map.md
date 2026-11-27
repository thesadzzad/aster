# Crate map

Where the code lives. One repository, many small pieces, each with one job.

## The list

```
crates/
  ast-core/        pure logic: window layout, animation maths, settings, message types
  ast-render/      the GPU: wgpu device, drawing passes, glyph atlas, blur, buffer export
  ast-ui/          the design system: colours, text shaping, widgets, theming, accessibility
  ast-ipc/         the socket: typed messages, client and server
  ast-protocol/    generated Wayland protocol code and wire types
  ast-wm/          the window manager: tiling, focus, snapping, workspaces
  ast-compositor/  the compositor: draws your windows, owns the frame loop
  ast-shell/       the desktop shell: menu bar, dock, dynamic island, notifications
  ast-greeter/     the login screen
  ast-settings/    the settings store: schema, layers, live reload
  ast-notify/      notifications
  ast-clipboard/   clipboard history
  ast-portal/      the Flatpak/Snap portal glue
  ast-files/       the file manager
  astd/            the session helper daemon
  ast-pkg/         a Rust front-end for pacman (via libalpm)
  ast-splash/      optional UEFI boot splash
tools/
  ast-cfg/         the `aster` command: settings, diagnostics, doctor
  ast-theme/       turns theme files into code, and watches for changes
  ast-sketch/      draw a shape, get the code
  ast-bench/       the benchmark harness and the performance gate
```

## Why `ast-render` is separate from `ast-ui`

`ast-render` owns the **GPU** — the device, the pipelines, the glyph atlas, the blur, exporting buffers. It is the only crate that talks to the graphics card.

`ast-ui` owns the **design** — the colours, the spacing, the widgets, the accessibility tree.

Splitting them means:

- The login screen and the desktop can share **one** GPU device and **one** font atlas while having different widgets.
- We can benchmark the renderer on its own, without any UI in the way.
- The "no software fallback" rule is enforced in exactly one place.

## The dependency rule

```mermaid
flowchart LR
    A["ast-core"] --> B["ast-ui"]
    A --> C["ast-render"]
    A --> D["ast-wm"]
    A --> E["ast-ipc"]
    B --> F["ast-shell"]
    C --> F
    B --> G["ast-greeter"]
    C --> G
    D --> H["ast-compositor"]
    E --> I["astd"]
    I --> F
```

Arrows point upward only. **CI reads the dependency graph and fails the build** if a crate reaches sideways or downward.

## `ast-core` has almost no dependencies

`ast-core` may only use: `serde`, `serde_json`, `toml`, `smallvec`.

No graphics, no networking, no async runtime, no threads. That is what makes it possible to run the layout and animation maths every single frame without worrying.

## Which libraries are allowed

| Allowed | Why |
|---|---|
| `serde`, `serde_json`, `toml` | Data and messages |
| `smallvec` | Small lists without heap allocation |
| `zbus` | Talking to D-Bus (the system's messaging bus) |
| `atspi` | Accessibility — screen readers |
| `wgpu`, `naga` | The GPU and shader compilation |
| `smithay` | The Wayland server toolkit |
| `cosmic-text`, `fontdb`, `rustybuzz` | Text shaping and fonts |
| `alpm` | Talking to pacman's library |
| `pam` | Password checking |
| `uefi` | The optional boot splash |

**Not allowed:** heavy async runtimes inside the compositor, and anything resembling a CSS engine.

**All dependencies get copied into our repository.** The build must work even if crates.io disappears.

## Unsafe code

`unsafe` is allowed in only a few places, and only with a `// SAFETY:` comment explaining why it is correct:

- `ast-render` — GPU memory
- `ast-ui` — text rasterising
- `ast-compositor` — talking to the graphics driver directly
- `ast-protocol` — generated code
- `ast-splash` — UEFI

Everywhere else has `#![forbid(unsafe_code)]` at the top of the file, which makes the compiler reject it.

## Naming

| Thing | Name |
|---|---|
| Programs | `ast-shell`, `ast-greeter`, `astd`, … |
| Libraries | `ast-core`, `ast-ui`, … |
| Protocols | `org.aster.core.v1` |
| Your settings | `~/.config/aster/` |
| Running data | `$XDG_RUNTIME_DIR/aster/` |
| The socket | `$XDG_RUNTIME_DIR/aster/aster.sock` |

## Next

- [How Aster is built](How%20Aster%20is%20built.md)
- [Roadmap](../04-Plan/Roadmap.md)
