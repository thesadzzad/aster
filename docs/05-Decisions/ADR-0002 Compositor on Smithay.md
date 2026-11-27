# ADR-0002: Compositor on Smithay

**Status:** Accepted
**Date:** 2026-11-27

## The decision

We build our window manager on top of **Smithay**, a Rust library for writing Wayland compositors.

We do not write a Wayland compositor from scratch, and we do not fork an existing C one.

## The three options

### Option A — Write it from scratch

A correct Wayland compositor is tens of thousands of lines. Every part is hard: surface lifecycles, buffer queueing, explicit sync with GPU fences, `xdg-shell` state machines, fractional scaling, multi-monitor hotplug, output rotation.

**Cost:** years, for one person.
**Verdict:** too risky. Every hour here is an hour not spent on the shell, which is the part people actually see.

### Option B — Fork a C compositor (Sway, Hyprland, Mutter)

**Cost:** a C codebase to maintain forever, memory-safety risk in the most privileged process on the system, and a visual language set by someone else's code.
**Verdict:** fast to ship, but it gives up the whole point of using Rust.

### Option C — Build on Smithay ✅

Smithay handles the Wayland protocol itself — surfaces, buffers, outputs, input, rendering plumbing — and leaves the *policy* (how windows are arranged and focused) to us.

**This is the middle path, and it is a proven one.**

## Why it is proven

| Project | What it shows |
|---|---|
| **niri** | A production Rust/Smithay compositor, used daily by many people |
| **COSMIC** | Went stable in December 2025. `cosmic-comp` is Smithay-based with fractional scaling and explicit sync on day one |
| **Smithay itself** | MIT licensed, active since 2017, 4,000+ commits |

## The honest problem: no Vulkan backend

Smithay's renderer is **OpenGL ES**. There is no production Vulkan/wgpu backend:

- Smithay #928 — "WGPU backend support", open since 2023, last activity February 2026
- Smithay #2234 and niri #4721 — the "Native Vulkan 1.3 & HDR Renderer" RFCs, **both closed** in October 2026
- cosmic-comp #2055 — "Vulkan renderer", listed as an Epoch 2 TODO

So the compositor uses GLES today, exactly like niri and COSMIC do. Our shell uses wgpu/Vulkan. The two pass GPU buffer handles to each other, so nothing is copied. See [Rendering](../02-Architecture/Rendering.md).

When Smithay's Vulkan backend lands, the swap is a renderer change inside the compositor — not an architecture change — because the seam is a buffer handle, not a shared graphics context.

## The escape hatch

**The shell is the product. The compositor is a means.** So we keep the means swappable.

Because the shell and the compositor meet only at:
- a socket (messages), and
- a GPU buffer handle (pixels)

...swapping in COSMIC's compositor later is a bounded job, not a rewrite.

## What we build ourselves

Smithay gives us the protocol. We write:

| Part | What it decides |
|---|---|
| **Tiling** | Master-and-stack by default, with a floating layer on top |
| **Snapping** | Windows-style halves, quarters, and thirds, from hovering the green button |
| **Focus** | Click-to-focus, with follow-the-mouse as an option. A Vim-style keyboard model by default, a Windows-style preset available |
| **Workspaces** | Per-screen sets, tags on monitors, plus a view across all screens |
| **Performance** | The frame loop, the layout maths, the damage tracking |

## The layout maths lives in `ast-core`

Pure functions, no GPU, no clock, no allocation. `(screens, windows, rules) → rectangles`. This is what makes the compositor both fast and testable — every arrangement can be checked against expected output in a unit test.

## Consequences

- We inherit Smithay's release cycle and its bugs.
- We get a renderer we did not choose (GLES) but which is what every serious Rust compositor uses.
- We must keep the compositor's protocol surface small enough that swapping remains possible.

## Next

- [ADR-0008 GPU only rendering, no software fallback](ADR-0008%20GPU%20only%20rendering%2C%20no%20software%20fallback.md)
- [How Aster is built](../02-Architecture/How%20Aster%20is%20built.md)
