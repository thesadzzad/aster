# 00 Overview

## The workspace

One Cargo workspace at the repository root.

```
Cargo.toml                  # [workspace] + [workspace.package] + [workspace.dependencies]
rust-toolchain.toml         # pinned toolchain
rustfmt.toml
clippy.toml
deny.toml                   # cargo-deny: licences, bans, advisories
crates/                     # the libraries
tools/                      # the binaries that are not part of the desktop
packages/                   # PKGBUILDs
system/                     # boot chain, kernel config, image definition
installation/               # the installer
tests/                      # CI scripts
```

### Root `Cargo.toml`

```toml
[workspace]
resolver = "2"
members = [
  "crates/ast-core",
  "crates/ast-render",
  "crates/ast-ui",
  "crates/ast-ipc",
  "crates/ast-protocol",
  "crates/ast-wm",
  "crates/ast-compositor",
  "crates/ast-shell",
  "crates/ast-greeter",
  "crates/ast-settings",
  "crates/ast-notify",
  "crates/ast-clipboard",
  "crates/ast-portal",
  "crates/ast-files",
  "crates/astd",
  "crates/ast-pkg",
  "tools/ast-cfg",
  "tools/ast-theme",
  "tools/ast-sketch",
  "tools/ast-bench",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.85"
license = "GPL-3.0-only"
repository = "https://github.com/aster-linux/aster"
edition2024 = false

[workspace.dependencies]
# internal
ast-core = { path = "crates/ast-core" }
ast-render = { path = "crates/ast-render" }
ast-ui = { path = "crates/ast-ui" }
ast-ipc = { path = "crates/ast-ipc" }
ast-protocol = { path = "crates/ast-protocol" }
ast-wm = { path = "crates/ast-wm" }
ast-settings = { path = "crates/ast-settings" }
ast-notify = { path = "crates/ast-notify" }
ast-clipboard = { path = "crates/ast-clipboard" }
ast-portal = { path = "crates/ast-portal" }
ast-files = { path = "crates/ast-files" }

# external — versions pinned in 08 Packages
serde = { version = "1.0.229", features = ["derive"] }
serde_json = "1.0.154"
toml = "1.2.3"
smallvec = { version = "1.16.6", features = ["union"] }
tracing = "0.1.44"
thiserror = "2.0.21"
anyhow = "1.0.105"
parking_lot = "0.13.0"
crossbeam-channel = "0.5.17"
once_cell = "1.21.4"
slotmap = "1.1.1"
glam = { version = "0.34.3", features = ["serde"] }
bytemuck = { version = "1.25.2", features = ["derive"] }
wgpu = { version = "30.0.2", features = ["vulkan", "gl", "wgsl"] }
naga = "30.0.2"
cosmic-text = "0.19.0"
fontdb = "0.24.0"
rustybuzz = "0.20.1"
swash = "0.2.10"
zbus = { version = "6.5.0", default-features = false, features = ["tokio"] }
atspi = { version = "0.30.0", features = ["proxies", "connection"] }
smithay = { version = "0.7.0", features = ["wayland-server", "renderer_gl", "backend_drm", "backend_winit"] }
calloop = "0.14.5"
ash = "0.38.0"
alpm = "5.0.2"
pam = "0.8.0"
uefi = { version = "0.41.0", features = ["alloc", "gop"] }
taffy = "0.16.0"
zune-jpeg = "0.5.15"
zune-core = "0.5.3"
blake3 = "1.8.8"
uuid = { version = "1.29.3", features = ["v4", "serde"] }
notify-rust = "4.19.0"
ashpd = "0.14.3"

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true

[profile.release-rt]
inherits = "release"
panic = "unwind"
debug = true
```

> `panic = "abort"` only in the release profile. The compositor ships a `release-rt` build with unwinding and debug info, so crash reports have usable stacks. Libraries always keep unwind.

### `rust-toolchain.toml`

```toml
[toolchain]
channel = "1.85.0"
components = ["rustfmt", "clippy"]
profile = "minimal"
```

## The repository layout

```
aster/
├── Cargo.toml
├── Cargo.lock                    # committed, never regenerated casually
├── rust-toolchain.toml
├── clippy.toml
├── deny.toml
├── crates/
│   ├── ast-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── geometry.rs
│   │       ├── ids.rs
│   │       ├── session/
│   │       │   ├── mod.rs
│   │       │   ├── state.rs
│   │       │   ├── window.rs
│   │       │   ├── output.rs
│   │       │   ├── focus.rs
│   │       │   └── workspace.rs
│   │       ├── layout/
│   │       │   ├── mod.rs
│   │       │   ├── tiling.rs
│   │       │   ├── floating.rs
│   │       │   └── snap.rs
│   │       ├── anim/
│   │       │   ├── mod.rs
│   │       │   ├── spring.rs
│   │       │   ├── tween.rs
│   │       │   └── curve.rs
│   │       ├── settings/
│   │       │   ├── mod.rs
│   │       │   ├── schema.rs
│   │       │   └── value.rs
│   │       └── protocol/
│   │           ├── mod.rs
│   │           ├── message.rs
│   │           └── scope.rs
│   ├── ast-render/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── device.rs
│   │       ├── surface.rs
│   │       ├── target.rs
│   │       ├── atlas/
│   │       │   ├── mod.rs
│   │       │   ├── glyph.rs
│   │       │   └── texture.rs
│   │       ├── text/
│   │       │   ├── mod.rs
│   │       │   ├── shaper.rs
│   │       │   └── cache.rs
│   │       ├── draw.rs
│   │       ├── pass/
│   │       │   ├── mod.rs
│   │       │   ├── shape.rs
│   │       │   ├── text.rs
│   │       │   ├── blur.rs
│   │       │   └── composite.rs
│   │       ├── shader/
│   │       │   ├── shape.wgsl
│   │       │   ├── text.wgsl
│   │       │   ├── blur.wgsl
│   │       │   └── composite.wgsl
│   │       └── export.rs
│   ├── ast-ui/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── token.rs
│   │       ├── theme.rs
│   │       ├── scene.rs
│   │       ├── layout.rs
│   │       ├── widget/
│   │       │   ├── mod.rs
│   │       │   ├── button.rs
│   │       │   ├── toggle.rs
│   │       │   ├── slider.rs
│   │       │   ├── text_field.rs
│   │       │   ├── list.rs
│   │       │   ├── menu.rs
│   │       │   ├── popover.rs
│   │       │   └── scroll.rs
│   │       ├── input.rs
│   │       ├── a11y.rs
│   │       └── style.rs
│   ├── ast-ipc/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── frame.rs
│   │       ├── codec.rs
│   │       ├── client.rs
│   │       ├── server.rs
│   │       ├── handshake.rs
│   │       └── scope.rs
│   ├── ast-protocol/
│   ├── ast-wm/
│   ├── ast-compositor/
│   ├── ast-shell/
│   │   └── src/
│   │       ├── main.rs
│   │       ├── app.rs
│   │       ├── surface.rs
│   │       ├── island.rs
│   │       ├── menubar.rs
│   │       ├── dock.rs
│   │       ├── launcher.rs
│   │       └── panel/
│   │           ├── mod.rs
│   │           ├── control_center.rs
│   │           └── notification_center.rs
│   ├── ast-greeter/
│   │   └── src/
│   │       ├── main.rs
│   │       ├── ui.rs
│   │       └── auth.rs
│   ├── ast-settings/
│   ├── ast-notify/
│   ├── ast-clipboard/
│   ├── ast-portal/
│   ├── ast-files/
│   ├── astd/
│   │   └── src/
│   │       ├── main.rs
│   │       ├── daemon.rs
│   │       ├── settings.rs
│   │       ├── notify.rs
│   │       ├── clipboard.rs
│   │       ├── power.rs
│   │       ├── pam.rs
│   │       └── portal.rs
│   └── ast-pkg/
├── tools/
│   ├── ast-cfg/
│   ├── ast-theme/
│   ├── ast-sketch/
│   └── ast-bench/
├── packages/
│   └── PKGBUILDs
├── system/
│   ├── kernel/
│   │   └── config
│   ├── boot/
│   │   └── cmdline
│   ├── mkosi/
│   │   └── image.md
│   └── plymouth/
│       └── aster.theme
├── installation/
│   └── src/
├── tests/
│   ├── check-layering.sh
│   ├── check-no-unsafe.sh
│   └── compat-arch.sh
└── docs/
```

## How an AI should read this folder

Each crate document gives exact paths and signatures. The conversion order is in [10 Build order](10%20Build%20order.md).

**Rules for whoever writes the code (human or AI):**

1. **Create the file paths exactly as written.** No renaming.
2. **Implement the signatures exactly.** If a signature is wrong, change the document first, then the code — never both differently.
3. **One crate at a time.** Do not start `ast-ui` before `ast-core` compiles and its tests pass.
4. **Write the test the document names.** Each crate document lists the tests that must exist.
5. **Do not add dependencies** without adding them to [08 Packages](08%20Packages.md) first.
6. **Do not add `unsafe`.** If you need it, the crate is in the allowed list, and the block needs a `// SAFETY:` comment explaining why it is correct.

## The CI scripts

### `tests/check-layering.sh`

```bash
#!/usr/bin/env bash
# Fails if any crate depends on a crate above it in the layer list.
set -euo pipefail
LAYERS=(ast-core ast-render ast-ui ast-ipc ast-protocol ast-wm
        ast-settings ast-notify ast-clipboard ast-portal ast-files
        ast-shell ast-greeter ast-compositor astd)
cargo metadata --format-version 1 --no-deps \
  | jq -r '.packages[] | .name as $pkg | .dependencies[].name as $dep | "\($pkg) \($dep)"' \
  | while read -r pkg dep; do
      p=$(index_of "$pkg" "${LAYERS[@]}") || continue
      d=$(index_of "$dep" "${LAYERS[@]}") || continue
      if [ "$d" -gt "$p" ]; then
        echo "LAYERING VIOLATION: $pkg (layer $p) depends on $dep (layer $d)"
        exit 1
      fi
    done
echo "layering ok"
```

### `tests/check-no-unsafe.sh`

```bash
#!/usr/bin/env bash
# Fails if unsafe appears in a crate that forbids it.
set -euo pipefail
ALLOWED=(ast-render ast-ui ast-compositor ast-protocol ast-splash)
for crate in crates/*/ tools/*/; do
  name=$(basename "$crate")
  case " ${ALLOWED[*]} " in
    *" $name "*) continue ;;
  esac
  if grep -rq '\bunsafe\b' "$crate/src"; then
    echo "UNSAFE in forbidden crate: $name"
    exit 1
  fi
  grep -q '#!\[forbid(unsafe_code)\]' "$crate/src/lib.rs" \
    || { echo "missing forbid(unsafe_code) in $name"; exit 1; }
done
echo "unsafe policy ok"
```

## Next

- [01 ast-core](01%20ast-core.md) — the first crate to build
- [10 Build order](10%20Build%20order.md) — the task list
