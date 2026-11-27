# 10 — Build order

**The task list. Each task is small enough to finish, and has a check.**

This is the order to build in. Each task says what to make, what "done" means, and what to check.

---

## Phase 0 — The spike (week 1)

### Task 0.1 — A window with a rounded rectangle in it

**Make:** a tiny Rust program that opens a window, draws a rounded rectangle with text in it, and animates it.

**Done when:** it runs at 144Hz with the frame time visible on screen.

**Check:** the number in the corner says under 4ms.

**This is the risk-reduction task.** If a rectangle and text cannot be drawn in under 1ms of CPU, the whole plan needs rethinking, and we find out now.

### Task 0.2 — The same thing in GPUI

**Make:** the same program using GPUI.

**Done when:** it runs and we can compare.

**Check:** memory and frame time, side by side with ours.

**The point is not to pick GPUI.** The point is to see how a good retained-mode GPU UI is put together — its scene structure, its text pipeline, its layer-shell integration, its animation model. We will write our own code, but not blind.

### Task 0.3 — Read GPUI's source

**Make:** notes on how GPUI does these five things:

1. Its scene graph and how it tracks damage.
2. Its text pipeline: shaping, caching, drawing.
3. Its layer-shell integration.
4. Its animation model.
5. Its accessibility tree.

**Done when:** we have five notes and we could explain each to someone else.

**Check:** the notes answer "how would we do this in `ast-ui`?"

---

## Phase 1 — `ast-core` (week 2)

Everything here is pure. No GPU, no clock, no files.

### Task 1.1 — The workspace skeleton

**Make:** the root `Cargo.toml`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, and an empty `ast-core` crate.

**Done when:** `cargo build` works and `cargo deny check` passes.

**Check:** the build is clean.

### Task 1.2 — Geometry and ids

**Make:** `geometry.rs` and `ids.rs`, exactly as in [01 ast-core](01%20ast-core.md).

**Done when:** the types compile and the doc tests pass.

**Check:** `cargo test -p ast-core geometry`.

### Task 1.3 — The settings model

**Make:** `settings/value.rs`, `settings/schema.rs`, `settings/mod.rs`.

**Done when:** the layers resolve correctly and bad values are rejected.

**Check:** `settings_layers_precedence`, `settings_validate_rejects_wrong_type`.

### Task 1.4 — The animation maths

**Make:** `anim/curve.rs`, `anim/spring.rs`, `anim/tween.rs`, `anim/mod.rs`.

**Done when:** a spring settles, never overshoots, and does not care about the frame rate.

**Check:** `spring_settles`, `spring_no_overshoot`, `spring_frame_rate_independent`, `spring_retarget_preserves_velocity`.

**The frame-rate test is the important one.** It catches Euler integration, which makes animations speed up on a fast monitor.

### Task 1.5 — The session state

**Make:** `session/state.rs`, `session/window.rs`, `session/output.rs`, `session/focus.rs`, `session/workspace.rs`.

**Done when:** the state can be created, mutated, and compared.

**Check:** `cargo test -p ast-core session`.

### Task 1.6 — The layout engine

**Make:** `layout/tiling.rs`, `layout/floating.rs`, `layout/snap.rs`, `layout/mod.rs`.

**Done when:** N windows get N non-overlapping rectangles, and the same input always gives the same output.

**Check:** `layout_tiling_counts`, `layout_integer_stable`, `snap_zones_cover_area`.

### Task 1.7 — The protocol types

**Make:** `protocol/message.rs`, `protocol/scope.rs`.

**Done when:** the message kinds have unique, frozen numbers.

**Check:** `message_kind_ids_unique`.

**Phase 1 is done when:** `cargo test -p ast-core` is green and `cargo bench -p ast-core` shows the layout and animation benchmarks.

---

## Phase 2 — `ast-render` (weeks 3–4)

### Task 2.1 — The device

**Make:** `device.rs`. Create the adapter and the device. **Refuse software adapters.**

**Done when:** it picks Vulkan when available, GLES otherwise, and refuses a CPU adapter.

**Check:** `adapter_rejects_software`. The test must fail to construct a device when software rendering is forced.

### Task 2.2 — The target and the surface

**Make:** `target.rs`, `surface.rs`.

**Done when:** a texture target can be created, resized, and exported.

**Check:** `blit_no_readback` — the export path never maps the buffer into the CPU.

### Task 2.3 — The shape pass

**Make:** `pass/shape.rs`, `shader/shape.wgsl`, `draw.rs`.

**Done when:** rounded rectangles with fills and strokes draw correctly, in **one** draw call.

**Check:** the draw call counter says 1 for a full menu bar's worth of shapes.

### Task 2.4 — Text

**Make:** `text/shaper.rs`, `text/cache.rs`, `atlas/glyph.rs`, `atlas/texture.rs`, `atlas/mod.rs`, `pass/text.rs`, `shader/text.wgsl`.

**Done when:** text draws, and the shaping cache hits on the second frame.

**Check:** `shaping_cache_hits`, `atlas_allocates_without_overlap`, `atlas_grows_when_full`.

**This is the hardest task in the project.** Text is where every UI project dies. Take the time.

### Task 2.5 — The blur pass

**Make:** `pass/blur.rs`, `shader/blur.wgsl`.

**Done when:** the blur looks right and costs under 0.8ms at 1440p.

**Check:** the `render-pass` benchmark. If it is over, the downsample factor goes up.

### Task 2.6 — The composite and the export

**Make:** `pass/composite.rs`, `shader/composite.wgsl`, `export.rs`.

**Done when:** a finished frame exports as a dma-buf handle with no CPU copy.

**Check:** `blit_no_readback`.

### Task 2.7 — The frame profiler

**Make:** timestamp queries per pass, exposed for the frame debugger.

**Done when:** we can see how long each pass took.

**Check:** the `render-pass` benchmark reports all four passes.

**Phase 2 is done when:** we can draw a rounded rectangle with text in it, in under 1ms of CPU and 4ms of GPU, at 1440p.

### Where Phase 2 landed

All seven tasks are done. The checks live in the code, not in a checklist:

| Task | The check | Where |
|------|-----------|-------|
| 2.1 | `adapter_rejects_software` | `crates/ast-render/src/device.rs` |
| 2.2 | `blit_no_readback` | `crates/ast-render/tests/gpu_smoke.rs` |
| 2.3 | one draw call for a whole menu bar | `crates/ast-render/src/pass/shape.rs` |
| 2.4 | `shaping_cache_hits`, `atlas_allocates_without_overlap`, `atlas_grows_when_full` | `crates/ast-render/src/text/`, `crates/ast-render/src/atlas/` |
| 2.5 | the blur costs under 0.8ms at 1440p | `tools/ast-bench/benches/render_pass.rs` |
| 2.6 | `blit_no_readback` | `crates/ast-render/src/export.rs` |
| 2.7 | the benchmark reports all four passes | `crates/ast-render/src/profiler.rs` |

Three things the build order did not say, which the code needed anyway:

- **The layers hold premultiplied alpha.** The composite adds them straight on
  top of each other. If a layer held straight alpha, the edges of every
  rounded rectangle would show a dark fringe.
- **The blur needs a scratch texture.** The horizontal pass writes to it and
  the vertical pass reads it. Reading and writing the same texture in one
  render pass is not allowed, and the horizontal pass cannot write to the
  backdrop it is reading.
- **The GPU time needs `TIMESTAMP_QUERY_INSIDE_PASSES`,** not just
  `TIMESTAMP_QUERY`. Without it, wgpu refuses to write a timestamp between
  two draws — which is the only way to time one pass.

The frame profiler reads its timings back without blocking the render loop:
`request_timings` starts the copy, and `timings` picks it up on a later
frame once the driver says it has landed.

---

## Phase 3 — `ast-ui` (weeks 5–6)

### Task 3.1 — Tokens and themes

**Make:** `token.rs`, `theme.rs`, `style.rs`.

**Done when:** the token file parses, and `to_wgsl` produces the constants.

**Check:** `tokens_parse_toml`, `tokens_to_wgsl_roundtrip`, `spacing_is_multiple_of_eight`.

### Task 3.2 — The scene and the layout

**Make:** `scene.rs`, `layout.rs`.

**Done when:** a tree lays out and marks damage.

**Check:** `layout_flex_basics`, `layout_visited_is_bounded`, `scene_dirty_marks_ancestors`.

### Task 3.3 — The widget trait and the first widgets

**Make:** `widget/mod.rs`, `widget/button.rs`, `widget/toggle.rs`, `widget/text_field.rs`.

**Done when:** a button and a text field work, with keyboard and mouse.

**Check:** `text_field_insert_and_delete`, `text_field_masked`.

### Task 3.4 — Input and accessibility

**Make:** `input.rs`, `a11y.rs`.

**Done when:** every widget produces an accessibility node, and the AT-SPI bridge publishes the tree.

**Check:** `every_interactive_widget_has_a_name`, `a11y_tree_matches_scene`.

**The accessibility test is a gate, not a nicety.** A screen without it is not finished.

### Task 3.5 — The rest of the widgets

**Make:** `widget/list.rs`, `widget/menu.rs`, `widget/popover.rs`, `widget/scroll.rs`, `widget/slider.rs`.

**Done when:** the set in the design doc is complete.

**Check:** every widget has a test.

---

## Phase 4 — The shell and the greeter (weeks 7–8)

### Task 4.1 — One panel

**Make:** `ast-shell` with the menu bar only. A real menu bar, real content, real animations, real input, real accessibility.

**Done when:** the menu bar opens, shows the clock, and animates.

**Check:** input to paint under 16ms.

**The menu bar first because it is the least interesting panel.** If it is smooth, the island will be.

### Task 4.2 — The island

**Make:** `island.rs` with the spring morph, the now-playing content, and the notifications stack.

**Done when:** it expands and collapses with no dropped frames.

**Check:** `island_spring_no_overshoot`, `island_interrupt_keeps_velocity`, and the `island-morph` benchmark.

### Task 4.3 — The dock and the launcher

**Make:** `dock.rs`, `launcher.rs`.

**Done when:** the dock magnifies on hover, and the launcher finds apps and does sums.

**Check:** `dock_magnification_falls_off`, `launcher_finds_apps`, `launcher_calculator`.

### Task 4.4 — The greeter

**Make:** `ast-greeter` with the wallpaper, the account list, and the password field.

**Done when:** it looks like the plan and the password goes to the daemon.

**Check:** `greeter_lists_accounts`, `greeter_password_not_stored`.

---

## Phase 5 — The compositor (weeks 9–12)

### Task 5.1 — A minimal Wayland server

**Make:** the Smithay setup, one output, one surface, XWayland started.

**Done when:** a test client appears on screen.

**Check:** it runs on real hardware and in a virtual machine.

### Task 5.2 — The frame loop

**Make:** `frame_loop.rs` with the 4ms budget and the ring buffer.

**Done when:** the frame time is measurable and the budget is enforced.

**Check:** `frame_loop_skips_when_not_dirty`, `frame_loop_counts_misses`, `frame_loop_p99`.

### Task 5.3 — The window manager

**Make:** `ast-wm` — tiling, focus, snapping, workspaces.

**Done when:** windows tile, snap, and switch focus.

**Check:** the `layout` benchmarks and the `frame-time` benchmark.

### Task 5.4 — The layer shell

**Make:** `layer.rs` so the shell's panels can be drawn.

**Done when:** the shell's surfaces appear as panels.

**Check:** the shell and the compositor agree on the buffer format.

### Task 5.5 — Greeter mode

**Make:** `greeter.rs` and `session.rs`.

**Done when:** the greeter appears, and logging in switches modes without a restart.

**Check:** `session_mode_transition`, and the `greeter-to-desktop` benchmark under 1.2s.

---

## Phase 6 — The daemon (weeks 13–14)

### Task 6.1 — The socket

**Make:** `ast-ipc` — the framing, the codecs, the handshake, the scopes.

**Done when:** two processes talk.

**Check:** every test in [04 ast-ipc](04%20ast-ipc.md).

### Task 6.2 — The daemon

**Make:** `astd` with the settings, the notifications, and the clipboard.

**Done when:** the shell reads and writes settings over the socket.

**Check:** `daemon_survives_bad_client`, `daemon_rejects_ungranted_scope`.

### Task 6.3 — PAM

**Make:** `pam.rs`.

**Done when:** the greeter can log in.

**Check:** `pam_zeroes_password`.

### Task 6.4 — The portals

**Make:** `ast-portal`.

**Done when:** a Flatpak app can show a notification and share a screen.

**Check:** a Flatpak test app.

---

## Phase 7 — Boot, packaging, install (weeks 15–18)

### Task 7.1 — The UKI

**Make:** `packages/aster-boot`, the `ukify.toml`, and the signing.

**Done when:** the machine boots from one signed file.

**Check:** the boot time on real hardware.

### Task 7.2 — The kernel

**Make:** `system/kernel/config` and the two builds.

**Done when:** the kernel boots on all our test hardware.

**Check:** the VM boot test.

### Task 7.3 — The packages

**Make:** every PKGBUILD.

**Done when:** `pacman -S aster-desktop` works on a clean Arch.

**Check:** the `compat-arch.sh` job.

### Task 7.4 — The installer

**Make:** `installation/`.

**Done when:** a person can install Aster with no instructions.

**Check:** install it on ten machines, with a person who has never installed Linux watching.

### Task 7.5 — The image

**Make:** the `mkosi` definition.

**Done when:** the image boots to a desktop in under 3.5 seconds after firmware.

**Check:** the `boot-total` benchmark.

---

## Every phase ends the same way

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo deny check
cargo test --workspace
cargo build --release --offline
cargo bench --workspace        # fails on a 5% regression
./tests/check-layering.sh
./tests/check-no-unsafe.sh
```

## The order in one line

**Spike → pure logic → the GPU → the design system → the shell → the compositor → the daemon → boot and packaging.**

The risky, unknown work is first. The known work is last.

## Next

- [Recommendations](../04-Plan/Recommendations.md) — the order, with the reasoning
- [Performance budget](../04-Plan/Performance%20budget.md) — what each task must hit
