# Coding plan

**This folder is the blueprint. Later, an AI turns it into real code.**

Everything here is written to be **executable**: exact file paths, exact module names, exact function signatures, exact dependency versions. Nothing is described in prose that could be interpreted two ways.

## How to read this

Each crate has one file. Inside it you find:

| Part | What it tells you |
|---|---|
| **Purpose** | One paragraph. What this crate is for. |
| **Depends on / used by** | The exact crate names, to check the layering rule. |
| **Files** | A table: the exact path of every file, and what lives in it. |
| **Public API** | Every public function and type, with its full signature. |
| **Internal notes** | The parts that are easy to get wrong. |

## The layering rule

```
ast-core      ← nothing. Pure logic.
ast-render    ← ast-core
ast-ui        ← ast-core
ast-ipc       ← ast-core
ast-wm        ← ast-core, ast-ipc
ast-settings  ← ast-core, ast-ipc
ast-notify    ← ast-core, ast-ipc
ast-clipboard ← ast-core, ast-ipc
ast-portal    ← ast-core, ast-ipc
ast-files     ← ast-core, ast-ui, ast-render, ast-ipc
ast-shell     ← ast-ui, ast-render, ast-core, ast-ipc
ast-greeter   ← ast-ui, ast-render, ast-core, ast-ipc
ast-compositor← ast-wm, ast-protocol
astd          ← ast-core, ast-ipc, ast-settings, ast-notify, ast-clipboard
ast-protocol  ← nothing
```

**An arrow points upward.** A crate may only use crates below it. A script in CI reads `cargo metadata` and fails the build if this breaks.

## The documents

| File | What it covers |
|---|---|
| [00 Overview](00%20Overview.md) | The workspace, the build order, how to hand this to an AI |
| [01 ast-core](01%20ast-core.md) | Pure logic: state, layout, animation, settings schema |
| [02 ast-render](02%20ast-render.md) | The GPU: device, passes, glyph atlas, buffer export |
| [03 ast-ui](03%20ast-ui.md) | The design system: tokens, widgets, accessibility |
| [04 ast-ipc](04%20ast-ipc.md) | The socket: framing, codecs, handshake, scopes |
| [05 ast-wm and ast-compositor](05%20ast-wm%20and%20ast-compositor.md) | Windows, tiling, the Wayland server, greeter mode |
| [06 ast-shell and ast-greeter](06%20ast-shell%20and%20ast-greeter.md) | The panels: menu bar, dock, island, launcher, login screen |
| [07 astd and services](07%20astd%20and%20services.md) | The daemon: settings, notifications, clipboard, PAM |
| [08 Packages](08%20Packages.md) | Every dependency, pinned, with the reason and the licence |
| [09 Wire protocol](09%20Wire%20protocol.md) | Every message, every field, every scope |
| [10 Build order](10%20Build%20order.md) | Task-by-task: what to build, in what order, with what done-when |

## The three rules the code follows

1. **`ast-core` is pure.** No files, no network, no threads, no clock reads, no GPU. Everything in it is a function you can call with fake inputs and get the same answer.
2. **`unsafe` only in five crates.** `ast-render`, `ast-ui`, `ast-compositor`, `ast-protocol`, `ast-splash`. Everything else has `#![forbid(unsafe_code)]`.
3. **Every budget is a test.** Performance claims live in `ast-bench`, not in a document.

## The package versions are pinned

See [08 Packages](08%20Packages.md). Every version there was checked against crates.io. **Do not float these.** A distribution that changes its dependency versions on every build is not reproducible.

## Next

- [00 Overview](00%20Overview.md) — start here
- [10 Build order](10%20Build%20order.md) — the task list
