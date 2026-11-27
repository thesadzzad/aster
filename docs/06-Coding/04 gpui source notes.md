# GPUI source notes — Task 0.3

Source read: `gpui-0.2.2` from crates.io (October 2025 release), at
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/gpui-0.2.2/`.

These notes answer Task 0.3's five questions, and each one asks: how would we
do this in `ast-ui`?

---

## 1. Scene graph and damage tracking

GPUI does not expose a traditional retained scene graph to user code. Instead:

- `Entity<T>` (`src/app/entity_map.rs:376`) is a typed, strong reference to a value owned by GPUI's `EntityMap`. Entities live in an arena-backed map (`EntityMap` in the same file), keyed by `EntityId` (`u64`), with ref counts. `Entity::new` reserves a slot, builds the value via a closure, then pushes an `Effect::EntityCreated`.
- The actual rendering tree is `Scene` (`src/scene.rs`), which is **imperative and per-frame**. `Scene::clear()` wipes all paint operations at the start of each frame, then `push_layer`, `pop_layer`, `insert_primitive` rebuild it from scratch. It holds flat Vecs: `paint_operations`, `quads`, `paths`, `shadows`, `underlines`, sprites, surfaces. Damage is "tracked" by rebuilding the entire scene every frame — there is no incremental damage list. `BoundsTree<ScaledPixels>` tracks primitive bounds for clipping/layer ordering, not for damage.
- Each window root view implements `Render` and its `render()` is called every frame; the returned `IntoElement` tree is walked and painted into the `Scene`.

**How would we do this in `ast-ui`?** Our `Scene` (`docs/06-Coding/03 ast-ui.md`) is explicitly retained: nodes have a `dirty` flag, damage propagates to ancestors, and the paint pass only walks dirty subtrees. GPUI's full-rebuild approach is simpler to implement but does less damage tracking; `ast-ui` should keep its retained, dirty-subtree model because we need fine invalidation for the 1ms CPU budget.

---

## 2. Text pipeline: shaping, caching, drawing

GPUI uses `cosmic-text` via `TextSystem` (`src/text_system.rs`):

- `TextSystem::new(platform.text_system())` wraps a platform text system (fontdb on Linux, CoreText on macOS, DirectWrite on Windows).
- Fonts are identified by `FontId` (`usize`) and `FontFamilyId` (`usize`). `FontId` is `#[repr(C)]` — an opaque integer handle.
- Shaping happens per-text-run via `cosmic-text`. There is per-subpixel-antialiasing support: `SUBPIXEL_VARIANTS_X = 4`, `SUBPIXEL_VARIANTS_Y = 1` on Linux.
- Text is laid out into lines (`line_layout.rs`), wrapped (`line_wrapper.rs`), then painted into the `Scene` as `Underline`, `MonochromeSprite`, or `PolychromeSprite` primitives via `paint_glyph` / `paint_emoji` on `Window`.
- `WindowTextSystem` holds per-window text state; `Window::text_system()` returns it.

**How would we do this in `ast-ui`?** `ast-render` owns text: `cosmic-text` for shaping, a glyph atlas texture (`atlas/glyph.rs`, `atlas/texture.rs`), and a `text/shaper.rs` + `pass/text.rs`. GPUI's approach — shaping to sprites uploaded into the scene — is essentially what we planned. The difference: GPUI couples text to its windowing system; we keep text in `ast-render` so the compositor and shell share one font atlas.

---

## 3. Layer-shell integration

**GPUI 0.2.2 does NOT have `gpui::layer_shell`.** ADR-0004 says:

> And it now exposes `gpui::layer_shell` — exactly the primitive we need for the menu bar, the dock, and the island.

That statement refers to a **later, unpublished** GPUI (the standalone repo Zed was moving to). In 0.2.2 there is no layer-shell module at all. `Window` on Linux is created via winit's platform window handle; GPUI abstracts over `AnyWindowHandle` but does not negotiate Wayland layer-shell surfaces (`zwlr_layer_surface_v1`) itself.

- `Window::open_window` takes `WindowOptions` which has decoration, appearance, titlebar, etc. — but no `layer` or `anchor` or `exclusive_zone` fields.
- On Linux, GPUI uses winit's `Window` + `raw-window-handle`; layer-shell would have to be negotiated outside GPUI or in a platform-specific extension that does not exist in 0.2.2.

**How would we do this in `ast-ui`?** We own the compositor and the shell, so layer-shell is our problem: `ast-compositor` implements `zwlr_layer_surface_v1` for the panel, dock, and island surfaces. `ast-ui` just paints into whatever surface it is given. GPUI's lack of layer-shell in 0.2.2 is exactly why we cannot adopt it: the menu bar and dock need layer-shell, and GPUI does not expose it.

---

## 4. Animation model

GPUI animations are element-level, not scene-level:

- `Animation` (`src/elements/animation.rs`): `{ duration: Duration, oneshot: bool, easing: Rc<dyn Fn(f32) -> f32> }`. Default: linear, oneshot.
- `AnimationExt::with_animation(id, animation, animator)` wraps an element in an `AnimationElement`. The `animator` closure receives `(element, animation_index, value: f32)` where `value` is 0–1 after easing, and returns a new element.
- There is **no spring physics** in 0.2.2 — only timed easing curves (linear, ease-in, ease-out, ease-in-out, and custom). Springs/tweens as a first-class model do not exist; you'd build them by driving `value` from an external clock.
- Animation is driven by GPUI's frame loop: each frame, in-flight animations advance their `value`, invalidating the element.

**How would we do this in `ast-ui`?** `ast-core` already has `anim/spring.rs`, `anim/tween.rs`, `anim/curve.rs` — springs and tweens driven by the compositor's clock. GPUI's model is simpler (timed easing only) but lacks the spring physics our island morph needs. `ast-ui` should keep springs/tweens in `ast-core` and drive them from the frame clock, not from element-level `Animation` structs.

---

## 5. Accessibility tree

**GPUI 0.2.2 has no accessibility tree.** A search for `a11y`, `accessibility`, `atspi`, `Accessible`, `Accessibility` across the entire source tree returns zero hits. There is no `A11yNode`, `Role`, or `A11yTree` concept, no screen-reader bridge, and no AT-SPI integration.

**How would we do this in `ast-ui`?** `ast-ui` has `src/a11y.rs` with `A11yNode`, `Role`, `A11yTree`, and every widget implements `a11y_node()`. The `atspi` bridge publishes the tree. GPUI's silence here is a real gap for a desktop product — screen readers require it. `ast-ui`'s a11y-first design is a deliberate advantage over GPUI.

---

## Evidence ADR-0004 was right: the xattr staleness

Building `gpui 0.2.2` on this machine failed at compile time:

```
error[E0428]: the name `ENOATTR` is defined multiple times
```

in `xattr 0.2.3` (pulled in by `gpui_http_client` → `gpui_util`):

```rust
// xattr-0.2.3/src/sys/mod.rs:12
pub const ENOATTR: ::libc::c_int = ::libc::ENOATTR;
```

`libc::ENOATTR` does not exist on this glibc (the constant was only added to `libc` for Linux in a later release), so the published crate does not compile against the system glibc without a local patch (hardcoding `ENOATTR = 94`, Linux's value). This patch is **not committed** — it is a local workaround only.

This is exactly the "published crate is a year stale" problem ADR-0004 names: `gpui 0.2.2` was published October 2025, pulls `xattr 0.2.3` which assumes a newer glibc, and there is no newer `gpui` on crates.io to move to. A git dependency would track Zed's monorepo, which is mid-migration to its own repository (announced 23 November 2026) with no release policy.

**Verdict confirmed:** GPUI is worth studying, not depending on. `ast-render` + `ast-ui` on wgpu is the right call.

---

## Checklist against Task 0.3's acceptance

| Question | Answered? |
|---|---|
| Scene graph and damage tracking | Yes — `Entity` arena + per-frame `Scene` rebuild |
| Text pipeline: shaping, caching, drawing | Yes — `cosmic-text` via `TextSystem`, sprite primitives |
| Layer-shell integration | Yes — not present in 0.2.2; our problem in `ast-compositor` |
| Animation model | Yes — timed easing only, no springs |
| Accessibility tree | Yes — absent entirely in 0.2.2 |
| xattr staleness as evidence | Yes — local patch required, not committed |

Each answer ends with "how would we do this in `ast-ui`?" — retained dirty scene, text in `ast-render`, layer-shell in `ast-compositor`, springs in `ast-core`, a11y tree in `ast-ui`.
