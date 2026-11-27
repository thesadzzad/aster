# Start Here

This folder is the plan for **Aster** — a new Linux distribution built on Arch.

Aster's goal is simple: **be the fastest, smoothest Linux desktop, while still letting you run every app that works on Arch today.**

This page tells you what is here and where to go.

## The map

| Folder | What it holds |
|---|---|
| [[00-Vision/What is Aster]] | What Aster is and why we are building it |
| [[01-Research/What we found]] | The research and real numbers behind every decision |
| [[02-Architecture/How Aster is built]] | The layers of the system, from the kernel up to the apps |
| [[03-UI/What it looks like]] | The boot screen, login screen, and the desktop |
| [[04-Plan/Roadmap]] | What we build, in order, and how we know each step worked |
| [[05-Decisions/Decision list]] | Every big choice we made, and why |
| [[06-Coding/Coding plan]] | **The blueprint.** Every file, every function, every package |

## The coding folder

This is the part an AI turns into code. Each document gives exact file paths, exact module names, and exact function signatures.

| Note | What it covers |
|---|---|
| [[06-Coding/00 Overview]] | The workspace, the build order, how to hand this to an AI |
| [[06-Coding/01 ast-core]] | Pure logic: state, layout, animation, settings |
| [[06-Coding/02 ast-render]] | The GPU: device, passes, glyph atlas, buffer export |
| [[06-Coding/03 ast-ui]] | The design system: tokens, widgets, accessibility |
| [[06-Coding/04 ast-ipc]] | The socket: framing, codecs, handshake, scopes |
| [[06-Coding/05 ast-wm and ast-compositor]] | Windows, tiling, the Wayland server, greeter mode |
| [[06-Coding/06 ast-shell and ast-greeter]] | The panels: menu bar, dock, island, launcher, login screen |
| [[06-Coding/07 astd and services]] | The daemon: settings, notifications, clipboard, PAM |
| [[06-Coding/08 Packages]] | Every dependency, pinned, and how the packages are built |
| [[06-Coding/09 Wire protocol]] | Every message, every field, every scope |
| [[06-Coding/10 Build order]] | Task by task, with what "done" means |

## The plan folder

| Note | What it covers |
|---|---|
| [[04-Plan/Roadmap]] | The seven steps, and the finish line for each |
| [[04-Plan/Recommendations]] | **My recommendation on every open question** |
| [[04-Plan/Performance budget]] | Every number we hold ourselves to, and how it is checked |
| [[04-Plan/Installing]] | How someone gets Aster onto a machine |
| [[04-Plan/App support]] | How "every Arch app works" is kept true |
| [[04-Plan/Hardware]] | What Aster runs on |
| [[04-Plan/Security]] | Secure Boot, encryption, and what we leave to you |
| [[04-Plan/Updating and rolling back]] | Getting updates, and getting out of a bad one |
| [[04-Plan/Accessibility]] | What "done" means for every screen |
| [[04-Plan/Project shape]] | The repository, the rules, and who owns what |
| [[04-Plan/Risks]] | What is most likely to go wrong |

## The one-page version

If you read nothing else, read [[00-Vision/What is Aster]] and [[03-UI/What it looks like]].

**If you want one opinionated page instead of exploring:** read [[04-Plan/Recommendations]]. It gives my answer on every open question — including whether to use GPUI — with the reasoning.

## The three questions people ask first

| Question | Answer |
|---|---|
| Why not just use an existing desktop? | Because Ryoku's shell is 1.17 GB and grows to 8.3 GB. [[01-Research/What we found]] |
| Why write a compositor from scratch? | We don't. We build on Smithay. [[05-Decisions/ADR-0002 Compositor on Smithay]] |
| What about GPUI? | Study it for two weeks, do not depend on it. [[04-Plan/Recommendations]] |

## How to read these notes

Every note answers three questions:

1. **What is this?** — in plain words, no jargon.
2. **Why?** — the reason, with evidence where we have it.
3. **What could go wrong?** — the honest risks.

We write like this on purpose. A design document nobody can read is a design document nobody will follow.

## The one big rule

**We only write Rust where it actually makes things faster or safer.**

If a program is already solved, already fast, or is the thing that keeps old apps working, we leave it alone. The reasons are in [[05-Decisions/ADR-0001 Rust for the userland, upstream kernel and glibc]].
