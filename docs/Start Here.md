# Start Here

This folder is the plan for **Aster** — a new Linux distribution built on Arch.

Aster's goal is simple: **be the fastest, smoothest Linux desktop, while still letting you run every app that works on Arch today.**

This page tells you what is here and where to go.

## The map

| Folder | What it holds |
|---|---|
| [What is Aster](00-Vision/What%20is%20Aster.md) | What Aster is and why we are building it |
| [What we found](01-Research/What%20we%20found.md) | The research and real numbers behind every decision |
| [How Aster is built](02-Architecture/How%20Aster%20is%20built.md) | The layers of the system, from the kernel up to the apps |
| [What it looks like](03-UI/What%20it%20looks%20like.md) | The boot screen, login screen, and the desktop |
| [Roadmap](04-Plan/Roadmap.md) | What we build, in order, and how we know each step worked |
| [Decision list](05-Decisions/Decision%20list.md) | Every big choice we made, and why |
| [Coding plan](06-Coding/Coding%20plan.md) | **The blueprint.** Every file, every function, every package |

## The coding folder

This is the part an AI turns into code. Each document gives exact file paths, exact module names, and exact function signatures.

| Note | What it covers |
|---|---|
| [00 Overview](06-Coding/00%20Overview.md) | The workspace, the build order, how to hand this to an AI |
| [01 ast-core](06-Coding/01%20ast-core.md) | Pure logic: state, layout, animation, settings |
| [02 ast-render](06-Coding/02%20ast-render.md) | The GPU: device, passes, glyph atlas, buffer export |
| [03 ast-ui](06-Coding/03%20ast-ui.md) | The design system: tokens, widgets, accessibility |
| [04 ast-ipc](06-Coding/04%20ast-ipc.md) | The socket: framing, codecs, handshake, scopes |
| [05 ast-wm and ast-compositor](06-Coding/05%20ast-wm%20and%20ast-compositor.md) | Windows, tiling, the Wayland server, greeter mode |
| [06 ast-shell and ast-greeter](06-Coding/06%20ast-shell%20and%20ast-greeter.md) | The panels: menu bar, dock, island, launcher, login screen |
| [07 astd and services](06-Coding/07%20astd%20and%20services.md) | The daemon: settings, notifications, clipboard, PAM |
| [08 Packages](06-Coding/08%20Packages.md) | Every dependency, pinned, and how the packages are built |
| [09 Wire protocol](06-Coding/09%20Wire%20protocol.md) | Every message, every field, every scope |
| [10 Build order](06-Coding/10%20Build%20order.md) | Task by task, with what "done" means |

## The plan folder

| Note | What it covers |
|---|---|
| [Roadmap](04-Plan/Roadmap.md) | The seven steps, and the finish line for each |
| [Recommendations](04-Plan/Recommendations.md) | **My recommendation on every open question** |
| [Performance budget](04-Plan/Performance%20budget.md) | Every number we hold ourselves to, and how it is checked |
| [Installing](04-Plan/Installing.md) | How someone gets Aster onto a machine |
| [App support](04-Plan/App%20support.md) | How "every Arch app works" is kept true |
| [Hardware](04-Plan/Hardware.md) | What Aster runs on |
| [Security](04-Plan/Security.md) | Secure Boot, encryption, and what we leave to you |
| [Updating and rolling back](04-Plan/Updating%20and%20rolling%20back.md) | Getting updates, and getting out of a bad one |
| [Accessibility](04-Plan/Accessibility.md) | What "done" means for every screen |
| [Project shape](04-Plan/Project%20shape.md) | The repository, the rules, and who owns what |
| [Risks](04-Plan/Risks.md) | What is most likely to go wrong |

## The one-page version

If you read nothing else, read [What is Aster](00-Vision/What%20is%20Aster.md) and [What it looks like](03-UI/What%20it%20looks%20like.md).

**If you want one opinionated page instead of exploring:** read [Recommendations](04-Plan/Recommendations.md). It gives my answer on every open question — including whether to use GPUI — with the reasoning.

## The three questions people ask first

| Question | Answer |
|---|---|
| Why not just use an existing desktop? | Because Ryoku's shell is 1.17 GB and grows to 8.3 GB. [What we found](01-Research/What%20we%20found.md) |
| Why write a compositor from scratch? | We don't. We build on Smithay. [ADR-0002 Compositor on Smithay](05-Decisions/ADR-0002%20Compositor%20on%20Smithay.md) |
| What about GPUI? | Study it for two weeks, do not depend on it. [Recommendations](04-Plan/Recommendations.md) |

## How to read these notes

Every note answers three questions:

1. **What is this?** — in plain words, no jargon.
2. **Why?** — the reason, with evidence where we have it.
3. **What could go wrong?** — the honest risks.

We write like this on purpose. A design document nobody can read is a design document nobody will follow.

## The one big rule

**We only write Rust where it actually makes things faster or safer.**

If a program is already solved, already fast, or is the thing that keeps old apps working, we leave it alone. The reasons are in [ADR-0001 Rust for the userland, upstream kernel and glibc](05-Decisions/ADR-0001%20Rust%20for%20the%20userland%2C%20upstream%20kernel%20and%20glibc.md).
