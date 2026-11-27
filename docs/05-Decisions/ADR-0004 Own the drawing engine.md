# ADR-0004: Own the drawing engine

**Status:** Accepted. Spike GPUI for two weeks first, but to learn from it rather than to adopt it.
**Date:** 2026-11-27

## The decision

We write our own drawing engine and widget set — `ast-render` and `ast-ui` — on top of **wgpu**.

We do not use GTK4, Qt6, or Qt/QML for the shell. We do not depend on GPUI either, though we will study it for two weeks first.

## Why: the measured reason

Ryoku's shell is written in Qt/QML. We measured it on a real machine:

| Measurement | Result |
|---|---|
| Memory | **1,173,796 kB** (1.17 GB) |
| Threads | 59 |
| CPU while idle | ~39% of one core, never stopping |
| Memory after 26 hours | **8.3 GB** (Ryoku issue #383, reproduced by two users) |

The jemalloc profile pointed at retained Wayland and NVIDIA allocations. The upstream fix attempt (a QML binding loop) was **not** the whole story — the reporter showed growth continuing with a completely clean log.

That is not a bug we can patch from the outside. It is the cost of the toolkit.

## Why not each option

| Option | Why not |
|---|---|
| **GTK4 / libadwaita** | The wrong look — it is GNOME. We are moving away from that. About 40 MB per process. |
| **Qt6 / Kirigami** | 60 MB+. The C++ core is a second language for the whole team. The Qt scene graph is exactly what leaks in Ryoku. |
| **Qt/QML** | The measured problem. This is what we are replacing. |
| **iced** | COSMIC's toolkit. Reasonable, and a fallback if our scope explodes — but note that iced's *software* renderer is what made COSMIC's launcher run at 1 fps. |
| **Dioxus** | A DOM-style tree. Wrong shape for a shell that must draw at 144Hz. |
| **Slint** | Licence splits into GPL and commercial. Not acceptable for a distribution. |
| **GPUI** | A real option — see below. |

## The GPUI question

GPUI is Zed's graphics framework: hybrid immediate and retained, GPU-accelerated, with `cosmic-text` for text shaping. And it now exposes **`gpui::layer_shell`** — exactly the primitive we need for the menu bar, the dock, and the island.

**It is genuinely good.** That is why it was on the shortlist, and why the research below matters.

### Why we do not depend on it

| Problem | Detail |
|---|---|
| **The published crate is a year stale** | `gpui` 0.2.2 was published in **October 2025** and has not been updated since. The code Zed actually uses has advanced through dozens of releases. crates.io gives you the old version; a git dependency gives you a moving target inside someone else's monorepo. |
| **It is pre-1.0 with no release policy** | APIs change with Zed's needs. There is no stability promise and no stated cadence. |
| **Zed is splitting it out right now** | Announced **23 November 2026**. GPUI is moving to its own repository with a new crates.io release "in the coming weeks", and Zed is *asking users for feedback* before finalising the shape of it. We would be building on something mid-migration. |
| **The fork situation is worse than it looked** | At least **seven** distributions: `gpui-ce`, `gpui-archipelago`, `gpui-fast`, `gpui-x`, `zui`, `gpui-standalone`, `xgpui`. Each has its own package names, version scheme, patches, and release policy. Moving between them means API changes and a fresh dependency audit. |
| **The forks disagree about scope** | `gpui-ce` states it is "almost API-compatible now, but we will change that going forward". `gpui-fast` adds incremental rendering and native window composition. `xgpui` is a downstream reimplementation with its own versions. There is no single thing called GPUI. |
| **Linux support is brand new** | Wayland support landed recently (Zed #7664). Native window composition for Wayland is still an open PR (#62379). |

**The verdict: do not put a distribution's desktop on this.** A pre-1.0, mid-migration, published-stale framework with a fractured fork ecosystem is a bad foundation for something people install on their machines.

### But study it anyway

**The spike is still worth two weeks — with a different goal.**

We are not spiking to see if GPUI wins. We are spiking to **learn** how a good retained-mode GPU UI is built: how it structures its scene, how its text pipeline works, how it does layer-shell surfaces, how its animation model fits. That is a free education in exactly the problems `ast-ui` has to solve.

We will write our own code. We should not write it blind.

## What we build instead

**`ast-render` (the GPU) and `ast-ui` (the design system), on wgpu.**

The reasons, in order of weight:

1. **The compositor and the shell must agree** on one GPU device, one font atlas, and one frame clock. Owning the renderer gives us that by construction. Adopting GPUI means fighting it for the device.
2. **We need exactly our widgets.** GPUI's set is shaped for an editor — tree views, text buffers, terminals. We would strip most of it and write the menu bar, the dock, the morphing island, the launcher, and the control centre anyway.
3. **The accessibility tree must come out of the scene graph**, not be bolted on. That means owning the scene graph.
4. **It is the difference between a product and a fork.** A distribution shipping a Zed fork is a derivative work on someone else's release cycle.

## The spike plan

**Two weeks. Build the Dynamic Island's expand animation twice — once in GPUI, once in a minimal `ast-ui` — and measure:**

| Measure | Target |
|---|---|
| Memory | the whole surface under 120 MB |
| Input to pixel | under 16 ms, no dropped frames |
| CPU per frame | under 1 ms |
| Lines of code | how much we wrote versus how much we had to fight |

**The real output is the fourth number.** If GPUI needs 200 lines to do what takes us 600, that is a signal. If it needs 600 and we fought the framework for two of them, that is a different signal.

**If GPUI turns out to fit cleanly** — and it may, once Zed publishes the standalone crate with a real release policy — we should take it for the shell and keep our own compositor. That would save months. We will know after two weeks.

## What we refuse to build

- **A general-purpose widget toolkit.** If a screen needs something we do not have, we build the simplest thing that works, and only promote it to `ast-ui` when a second screen needs it.
- **A CSS-like styling language.** It would need a parser, a cascade, specificity rules, and an invalidation system — a multi-year project that would still be slower than writing Rust. Themes are TOML token files, compiled to Rust and WGSL constants.

## The scope, kept small

| Piece | What it does |
|---|---|
| Design tokens | One TOML file for colours, spacing, radii, durations, easing, type scale |
| Text | Shaping, caching, fallback fonts, paragraph layout |
| Scene graph | Retained, tracks what changed, layered |
| Widgets | A small set: button, toggle, slider, text field, list row, checkbox, radio, segmented control, menu, popover, tooltip, progress, badge, scroll view, tabs, search field, icon view |
| Materials | Blur, translucency, hairlines — real GPU effects |
| Animation | Springs and tweens, driven by the compositor's clock |
| Accessibility | The `atspi` bridge. **Not optional.** |
| Input | Pointer, keyboard, IME, gestures |

## A note on uutils

Ubuntu 26.10 replaced `cp`, `mv` and `rm` with Rust versions. That surfaced real regressions: `true` starts slower than GNU's (uutils #11340), command startup is generally slower (#9081), and `sha1sum`/`sha256sum` are slower (#12251). The cause is uutils' multi-call binary design.

**So: we keep GNU coreutils.** We use Rust coreutils only where a measurement shows a win. Rust is not automatically faster, and a slower `ls` is felt every single day.

## Consequences

- We own a rendering engine. That is real work, and it is the main risk on the project.
- We get exactly the look we want, at exactly the memory cost we budgeted.
- We depend on wgpu, which is well maintained (the same code Firefox and Bevy ship).

## Next

- [ADR-0008 GPU only rendering, no software fallback](ADR-0008%20GPU%20only%20rendering%2C%20no%20software%20fallback.md)
- [Rendering](../02-Architecture/Rendering.md)
