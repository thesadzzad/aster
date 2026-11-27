# ADR-0008: GPU only rendering, no software fallback

**Status:** Accepted
**Date:** 2026-11-27

## The decision

**Every pixel the shell draws is drawn by the GPU. There is no software drawing path, and no quiet fallback to one.**

If the GPU path cannot start, the shell **refuses to start and says why**.

## Why this is a rule and not a preference

Someone already made this mistake in production, and we can measure exactly what it cost.

**COSMIC 1.0** shipped its app launcher using Iced's **software** renderer. From the COSMIC Epoch 1.10 release notes, 8 October 2026:

> The software renderer caused scroll performance to drop to around **one frame per second**, and made text input **progressively more sluggish the longer you typed**.

The fix in 1.10 was to switch the launcher to **wgpu GPU rendering by default** — and that single change made 1.10 the most important point release since COSMIC went stable.

**A software fallback is not a safety net. It is a 1fps bug waiting for a slow GPU.**

If Aster had shipped a software fallback, users on old hardware — exactly the users who need help most — would have gotten a desktop that scrolls at 1fps. And they would have had no way to tell that the slow path was the problem, because it looked like "the system is just slow."

## What "GPU only" means in practice

| Rule | Detail |
|---|---|
| Backend order | **Vulkan first**, then **OpenGL ES**. That is the whole list. |
| No third option | No llvmpipe. No lavapipe. No CPU rasteriser. |
| On failure | The shell exits with a clear message naming the adapter and the reason. |
| In CI | A test runs the shell with `LIBGL_ALWAYS_SOFTWARE=1` and **fails if it starts anyway.** |

## But what about old hardware?

This is the obvious objection, and it deserves a straight answer.

**OpenGL ES is not a fallback in the sense we are forbidding.** It is a real GPU path, running on real hardware through a real driver. A 2014 laptop with Intel HD Graphics has a perfectly capable GPU — it just has an older Vulkan implementation, or a broken one, or none.

What we are refusing is **drawing on the CPU**. That is the difference between "your GPU driver is old" and "your desktop is broken."

## The related decision: GLES vs Vulkan

| Part | Renderer | Reason |
|---|---|---|
| **Our shell** | **wgpu, Vulkan first** | Our code, our choice. Vulkan is where HDR, `VK_KHR_present_wait`, and good compute live. |
| **The compositor** | Smithay's **OpenGL ES** | There is no production Smithay Vulkan backend yet (Smithay #928 is open, RFC #2234 closed, cosmic-comp#2055 is an Epoch 2 TODO). |

Two GPU contexts, but they pass **buffer handles**, not copies of pixels. And because the seam is a handle rather than a shared graphics context, when Smithay's Vulkan backend lands, the compositor swap is a renderer change — not an architecture change.

## How we stay fast under pressure

When the GPU or the system is under pressure, we make things **look plainer, not slower**. A late frame is the worst possible outcome.

1. Everything on — blur, shadows, translucency, animation.
2. **No blur** — a solid translucent background instead.
3. **Flat** — no shadows, no translucency, no idle animation.
4. **Idle at 30Hz** — when nothing moves and nothing is touched.

**The island animation and window animations are never dropped.** They are the product. Only decoration degrades.

## How we know

| Benchmark | What it proves |
|---|---|
| `no-software-fallback` | The shell fails to start when software rendering is forced. |
| `gpu-backend` | We selected Vulkan, not the slow path. |
| `render-pass` | GPU timing for shapes, text, and blur, measured separately. |
| `draw-calls` | Under 8 draw calls for a full menu bar. |
| `frame-time` | 99th percentile under 4ms at 144Hz. |

## Consequences

- Users on genuinely broken graphics drivers get a clear error instead of a broken desktop. **We consider that the better outcome.**
- We take on the work of making the GPU path good on old hardware, rather than hiding behind a slow fallback.
- The CI test is a nice guard against someone adding a "just in case" software path later.

## Next

- [Rendering](../02-Architecture/Rendering.md)
- [ADR-0004 Own the drawing engine](ADR-0004%20Own%20the%20drawing%20engine.md)
