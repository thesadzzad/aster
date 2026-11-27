# Risks

The things most likely to go wrong, and what we do about each.

```mermaid
flowchart TD
    R1["Building the drawing engine is bigger<br/>than it looks"] --> M1["Timebox it.<br/>Start with 3 panels."]
    R2["Boot gains do not show up<br/>because firmware dominates"] --> M2["Report firmware<br/>separately. Promise only<br/>what we control."]
    R3["No designer available"] --> M3["Write the design rules down.<br/>Use them as the test."]
    R4["GPU drivers vary wildly"] --> M4["Two backends.<br/>Test Mesa, AMD,<br/>NVIDIA, Intel."]
    R5["Aster drifts from Arch"] --> M5["Daily check against<br/>upstream's package list."]
    R6["Scope creep into rewriting<br/>systemd or pacman"] --> M6["They are written down<br/>as non-goals."]
    R7["Rust is a steep learning curve"] --> M7["One skill set for the<br/>whole team. Borrow<br/>existing Rust projects."]
```

## 1. The drawing engine is bigger than it looks — **Critical**

Making text look right, making screen readers work, and handling input methods (needed for Chinese, Japanese, Korean, and Indic languages) are all genuinely hard. Each is a project by itself.

**What we do:**
- Timebox it. Step 1 ships the menu bar, the dock, and the island. Nothing else.
- Use existing libraries for the hard parts: `cosmic-text` for text shaping, `atspi` for accessibility, `rustybuzz` for complex scripts.
- The design system is written down as rules, not as code, so it can be checked by eye.

## 2. Building a compositor is a multi-year project — **Critical**

Writing a Wayland compositor from scratch is how projects die. It is tens of thousands of lines and every part is a hard problem.

**What we do:**
- Build on **Smithay**, which already handles the Wayland protocol.
- `niri` already ships a Rust compositor. COSMIC went stable in December 2025. The path is proven.
- Keep the **COSMIC compositor as an escape hatch**. Because the shell and the compositor only meet at a socket and a GPU buffer handle, swapping one in later is not a rewrite.

## 3. Boot gains do not show up — **High**

Firmware takes 7.7 seconds on this machine and we cannot touch it.

**What we do:**
- Measure firmware separately and publish both numbers.
- Promise only what we control: loader + kernel + userspace.
- Be honest in the marketing. "6.5 seconds" would be a lie without the firmware number next to it.

## 4. The interface is not good enough without a designer — **High**

Apple's polish comes from thousands of small decisions. One person writing code will not get there by intuition.

**What we do:**
- Write the design rules as a **specification** with a checklist, not as code.
- Use that checklist as the acceptance test for every screen.
- Build `ast-sketch` so shapes and effects get made visually instead of by guessing at numbers.

## 5. Graphics drivers vary too much — **Medium**

Every GPU driver has its own bugs. NVIDIA in particular behaves differently from Mesa.

**What we do:**
- Two backends (Vulkan and OpenGL ES) so a broken one has a fallback.
- Test on Mesa, AMD, NVIDIA, and Intel.
- OpenGL ES is the safe default until Vulkan is proven on the target hardware.

## 6. Aster drifts away from Arch — **Medium**

If Arch changes and we do not follow, "every Arch app works" quietly stops being true.

**What we do:**
- Never modify an upstream package. We ship separate `aster-*` packages.
- A daily job installs upstream Arch's `base`, `gnome` and `kde` packages into a clean machine and compares the file list against ours. Any difference in a file we do not own fails the build.

## 7. Scope creep — **Medium**

It is tempting to rewrite everything in Rust. That would be a mistake and would take years.

**What we do:**
- The things we refuse to rewrite are written down as decisions, with reasons.
- `ast-init` (our own PID 1) is a **separate optional edition** for people who want it — never the default.

## 8. Rust is a steep learning curve — **Medium**

**What we do:**
- The compositor and the shell need the **same** skills, so we learn once.
- Borrow what already exists: Smithay, wgpu, cosmic-text, uutils, the `atspi` crate.
- Read the code of projects that already did this: niri, COSMIC, Zed.

## Next

- [Decision list](../05-Decisions/Decision%20list.md)
- [Roadmap](Roadmap.md)
