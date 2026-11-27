# Recommendations

**My recommendation on every open question, in one place, with the reasoning short enough to argue with.**

Read this if you want the short version. Read the linked notes if you want the detail.

## The big one: do not build on GPUI

This is the most important recommendation here, and the research changed my mind since I first wrote the plan.

### What GPUI is

GPUI is the graphics framework behind **Zed**, the code editor. It is genuinely good: hybrid immediate and retained mode, GPU-accelerated, with `cosmic-text` for text shaping and a `layer_shell` primitive that is exactly what our menu bar and island need.

### Why we should not depend on it

| Problem | Detail |
|---|---|
| **The published crate is a year stale** | `gpui` 0.2.2 was published in **October 2025** and has not been updated. The code Zed actually uses has moved on through dozens of releases. Depending on crates.io gives you the old version; depending on the Zed git repo gives you a moving target inside someone else's monorepo. |
| **It is pre-1.0 with no release policy** | APIs change with Zed's needs. There is no stability promise and no stated cadence. |
| **Zed is splitting it out right now** | Announced **23 November 2026** — four days ago. GPUI is moving to its own repository with a new crates.io release "in the coming weeks", and Zed is *asking users for feedback* before finalising it. We would be building on something mid-migration. |
| **The fork situation is worse than I first thought** | I said four forks. It is **seven or more**: `gpui-ce`, `gpui-archipelago`, `gpui-fast`, `gpui-x`, `zui`, `gpui-standalone`, `xgpui`. Each has its own package names, version scheme, patches, and release policy. Moving between them means API changes and a fresh dependency audit. |
| **The forks disagree about scope** | `gpui-ce` says outright that it is "almost API-compatible now, but we will change that going forward". `gpui-fast` adds incremental rendering and native window composition. `xgpui` is a whole downstream reimplementation. There is no single thing called GPUI. |
| **Linux support is brand new** | Wayland support landed recently (Zed #7664). Native window composition for Wayland is still an open PR (#62379). |

### The verdict

**Do not put a distribution's desktop on this.** We would be building the shell on a framework that is pre-1.0, mid-migration, published stale, and whose ecosystem is a scatter of forks with different APIs.

**But — and this matters — GPUI is still worth two weeks of our time.** Read it. Study how it structures a retained scene, how its text pipeline works, how it does layer-shell surfaces, how its animation model fits. That is a free education in exactly the problems `ast-ui` has to solve. We will write our own code, but we should not write it blind.

### What we do instead

**Build `ast-ui` and `ast-render` ourselves, on wgpu.**

The reasons, in order of weight:

1. **The compositor and the shell must agree** on one GPU device, one font atlas, and one frame clock. Owning the renderer gives us that by construction. Adopting GPUI means fighting it for the device.
2. **We need exactly the widgets we need** — a menu bar, a dock, a pill that morphs, a launcher. GPUI's widget set is shaped for an editor: a tree view, a text buffer, a terminal. We would strip most of it and write the rest anyway.
3. **The a11y tree must come out of the scene graph**, not be bolted on. That means owning the scene graph.
4. **It is the difference between a product and a fork.** A distribution that ships a Zed fork is a derivative work with someone else's release cycle.

**The spike is still worth doing, but the goal changed.** It is no longer "might GPUI win?" — it is "learn from GPUI, then build ours."

See [ADR-0004 Own the drawing engine](../05-Decisions/ADR-0004%20Own%20the%20drawing%20engine.md).

## Every other recommendation

### Compositor: build on Smithay ✅

**Recommended.** Writing a Wayland compositor from scratch is years of work for a project with one developer. niri already ships one; COSMIC went stable in December 2025. Keep COSMIC's compositor as the escape hatch behind our socket boundary.

The one compromise: **Smithay's renderer is GLES**, because no Vulkan backend exists (Smithay #928 open, RFC #2234 closed, cosmic-comp#2055 is an Epoch 2 TODO). Our *shell* uses wgpu/Vulkan. The two exchange GPU buffer handles, so nothing is copied, and the compositor can switch to Vulkan later without an architecture change.

### Boot splash: Plymouth with our theme ✅

**Recommended.** Plymouth runs before the disk is mounted — exactly the window we need to cover. Rewriting it in Rust would put a Rust runtime in the earliest, most size-sensitive part of the boot for zero benefit. We write the artwork.

### Login screen: inside our own compositor ✅

**Recommended, and it is the highest-value-per-hour decision in the plan.** It removes the greeter→session flash and saves ~1.2s of the 24s boot, because the desktop does not start from scratch after you log in.

### Package manager: keep pacman, wrap libalpm ✅

**Recommended.** A package manager that corrupts a repository is the worst bug a distro can have. `ast-pkg` gives us a Rust front-end with zero risk to the database.

### Init system: systemd stays, Rust init is an optional edition ✅

**Recommended.** Every Arch package's service files assume systemd. The Rust init candidates are 2 stars and 41 commits. But the boot-time wins (945ms `ldconfig`, 184→60 services, UKI, trimmed kernel) are available *without* touching PID 1 — which is most of the value at a fraction of the risk.

### GPU rendering: GPU-only, no software fallback ✅

**Recommended.** COSMIC 1.0 shipped a software-rendered launcher and got ~1fps scrolling with progressively worse typing. A software fallback is not a safety net, it is a guaranteed bad experience on exactly the hardware that needs help. The shell refuses to start instead. CI enforces it.

### Rust coreutils: GNU by default, uutils selectively ⚠️

**Recommended, with a caveat.** Ubuntu 26.10's move to Rust coreutils surfaced real startup regressions (uutils #9081, #11340, #12251 — `true`, `ls`, `sha256sum` slower than GNU). Rust is not automatically faster. We keep GNU and use uutils only where a measurement shows a win.

### The kernel and glibc: never touch them ✅

**Recommended.** glibc *is* the ABI surface. Fork it and every prebuilt binary breaks, which kills promise #1. The kernel is upstream's job — Rust-for-Linux is already shipping in production (Android 6.12), so the work is being done; we just should not do it twice.

## The order I would actually build in

The plan says seven steps. Here is how I would sequence the *first month* specifically, because the riskiest thing is the drawing engine and everything else depends on it.

**Week 1 — the spike.**
Build the Dynamic Island's expand animation twice: once in GPUI, once in a minimal `ast-ui`. Measure memory and input-to-pixel latency. The purpose is not to pick GPUI — it is to **learn how a good retained-mode GPU UI is structured**, and to find out whether we can hit 120 MB and 16ms at all. If we cannot hit them in two weeks, the whole plan needs rethinking, and we find out now rather than in month four.

**Week 2 — the real `ast-ui`.**
Text pipeline first (shape, cache, draw), because text is where every UI project dies. Then rounded rectangles, then the glyph atlas. **No widgets yet.** The renderer must be able to draw a rounded rect with text in it in under 1ms.

**Week 3 — one surface.**
The menu bar. One surface, real content, real animations, real input, real accessibility. It is the least interesting panel and therefore the right first one. If the menu bar is smooth, the island will be too.

**Week 4 — the island.**
The morph is the hardest animation we have. Do it last, once the machinery is proven.

**Why this order:** the drawing engine is the project's biggest risk (see [Risks](Risks.md) #1). Everything else is comparatively known. Spend the first month on the unknown.

## What I would *not* do yet

| Not doing | Why |
|---|---|
| Write the compositor | The shell does not need it yet, and Step 2 depends on Step 1 being solid. |
| Write the installer | Nobody can use it until there is a desktop. |
| Decide the name | `Aster` is a placeholder. Cheap to change now, expensive later. |
| Write the file manager | Reuse `yazi` or `nautilus` for v1. |
| Write a Rust init | Measure the systemd baseline first. The optional edition comes after v1. |
| Publish anything | The project is not ready to be judged by strangers. |

## The three things that would make me change my mind

I would revisit these if the evidence changed:

1. **If GPUI hits 1.0 with a stable release policy, a clean Linux backend, and no fork fragmentation** — I would strongly consider adopting it for the shell, keeping our compositor. That would save months. Watch for the standalone repo's first release.
2. **If Smithay's Vulkan backend lands** — we switch the compositor over. No architecture change, just a renderer swap.
3. **If the memory target proves unreachable in the spike** — the whole "replace Qt/QML with 120 MB" premise weakens, and we would need to reconsider the shell architecture before writing it.

## Next

- [Decision list](../05-Decisions/Decision%20list.md) — every decision, short form
- [Risks](Risks.md) — what is most likely to go wrong
- [Roadmap](Roadmap.md) — the seven steps
