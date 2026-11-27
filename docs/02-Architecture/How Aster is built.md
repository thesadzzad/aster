# How Aster is built

## The big picture

Aster is a **stack of layers**. Each layer only knows about the layer directly below it. Nothing skips a level. That rule is checked automatically in CI, so the structure cannot rot.

```mermaid
flowchart TD
    subgraph BASE["Layer 0 — Arch (we do not touch this)"]
        PKG["pacman · repos · AUR"]
        LIBC["Linux kernel · glibc · systemd"]
        X11["X11 · Xwayland"]
        AUDIO["PipeWire · ALSA"]
        WIN["Wine / Proton"]
    end

    subgraph CORE["Layer 1 — ast-core (pure logic, no I/O)"]
        RC["window layout · animation maths · settings · types"]
    end

    subgraph TALK["Layer 2 — ast-ipc (how parts talk)"]
        IPC["one socket · typed messages · permissions"]
    end

    subgraph DAEMON["Layer 3 — astd (the session helper)"]
        DAEMON["settings · notifications · power · clipboard · password checking"]
    end

    subgraph DRAW["Layer 4 — the drawing layers"]
        COMP["ast-compositor<br/>draws your windows (Smithay)"]
        SHELL["ast-shell<br/>menu bar · dock · dynamic island"]
        GREET["ast-greeter<br/>the login screen"]
    end

    subgraph APPS["Layer 5 — the apps"]
        WAY["Wayland apps<br/>GTK4 · Qt6"]
        LEG["X11 apps<br/>through XWayland"]
        SB["Flatpak / Snap"]
    end

    PKG --> LIBC
    LIBC --> RC
    RC --> TALK
    RC --> COMP
    TALK <--> DAEMON
    TALK <--> SHELL
    TALK <--> GREET
    COMP --> APPS
    GREET --> COMP
    SHELL --> COMP
```

## What each layer actually does

### Layer 0 — Arch, untouched

**This is the whole "every Arch app works" promise.** We keep:

- `pacman`, the repositories, the AUR, `makepkg`
- The Linux kernel, glibc, systemd, udev
- D-Bus, polkit, seatd
- PipeWire for sound
- X11 and Xwayland for old apps
- Wine and Proton for Windows apps

Aster adds its own packages *on top*. We never modify an upstream package. That means a normal Arch user can switch to Aster and back without a reinstall.

**Where we trim:** the default install leaves out `gvfs`, `dirmngr`, `localsearch`, `upower` and `udisks2`. Those are the reason a normal Arch install carries ~600 more packages than it needs. In Aster they arrive only if you actually use the feature that needs them.

### Layer 1 — `ast-core`

Pure code. No files, no network, no threads. It holds:

- **The window layout maths.** Given the list of windows and the screens, work out where each one goes. Pure function in, rectangles out. Fast enough to run every frame, simple enough to test every case.
- **The animation maths.** Springs and easing curves. Also pure — no clock reads inside, so a test can feed it fake times and get the same answer every time.
- **The settings model.** What a setting looks like, what is valid, how the layers of settings (defaults → system → you) combine.
- **The message types.** The shapes that travel over the socket.

Why keep this separate? Because it is the part that is hardest to get right and easiest to check. No GPU, no sockets, no clock — just logic.

### Layer 2 — `ast-ipc`

One Unix socket at `$XDG_RUNTIME_DIR/aster/aster.sock`. Every part of the desktop talks over it.

- Messages are typed. A window-move message has a different number than a notification message.
- Two encodings: **JSON** for messages you read while debugging, **binary** for the hot path (mouse movement, geometry updates). A mouse drag sends hundreds of messages a second; that path must not spend time making JSON.
- **Permissions.** A program asks for what it needs — `notify`, `settings:write`, `clipboard`, `screenshot` — and the daemon says yes or no. Sandboxed apps get a limited view. A Flatpak app cannot read your whole clipboard history without asking.

### Layer 3 — `astd`

One helper program per login session. It holds:

- Your settings, and saves them
- Notifications
- Power and idle handling
- Clipboard history
- The screen-capture broker
- **Password checking** — it talks to PAM, so the actual password never enters our code

It deliberately does **not** draw anything. A background program that draws competes with the compositor for the GPU, and everything gets slower.

### Layer 4 — The drawing layers

This is where the pixels come from. See [What it looks like](../03-UI/What%20it%20looks%20like.md) for what these look like, and [Rendering](Rendering.md) for how the drawing works.

### Layer 5 — Apps

Unchanged. Every app that works on Arch works on Aster, because we did not change the platform under them.

## The rule that keeps this tidy

```mermaid
flowchart LR
    A["ast-core<br/>pure logic"] --> B["ast-ui"]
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
    H --> J["your apps"]
    F --> J
```

Arrows point **upward only**. A crate may use the ones below it, never the reverse. CI reads the dependency graph and fails the build if this breaks.

## Why this shape

- **Swapping the compositor later stays cheap.** The shell and the compositor only meet at the socket and at a GPU buffer handle. If COSMIC's compositor becomes better than ours, we can swap it in without touching the shell.
- **The login screen and the desktop look identical** because they share `ast-ui` and `ast-render` — the same design system and the same drawing code.
- **The hot path stays fast** because the frame loop only touches pure functions in `ast-core`, which are easy to keep allocation-free.

## Next

- [Rendering](Rendering.md) — the GPU pipeline
- [Boot chain](Boot%20chain.md) — how we get to 6.5 seconds
- [Crate map](Crate%20map.md) — the file layout of the code
