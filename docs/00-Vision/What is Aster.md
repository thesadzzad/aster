# What is Aster?

**Aster is a new Linux distribution built on Arch Linux.** It is the successor to Ryoku.

## The short version

Ryoku proved the idea — a desktop that looks good, works out of the box, and doesn't make you edit config files. But it did not deliver on speed.

We measured Ryoku on a real machine. Here is what we found:

| Thing | Ryoku today | What we want |
|---|---|---|
| The desktop shell takes | **1.2 GB of memory** | under 120 MB |
| The desktop shell uses | ~39% of a CPU core, always | under 2% when idle |
| After one day running | the shell grows to **8.3 GB** of memory | stays flat forever |
| Time to boot | **24 seconds** | 6.5 seconds |

That 8.3 GB number is not a bug we can patch. It is the *kind* of bug that comes from using the wrong tool for the job — and that is the whole reason Aster exists.

## The three promises

**1. Every Arch app still works.**

You keep `pacman`. You keep the official repositories and the AUR. You keep your GTK apps, your Qt apps, your Steam library, your Wine games, your Flatpaks. Aster is not a new package manager or a new compatibility layer — it is Arch with a new desktop on top.

**2. It is fast, and it stays fast.**

Fast boot. Low memory. Smooth animations. And a hard promise: **nothing is allowed to slowly eat your memory while you work.** We test for this by running the desktop for 72 hours and checking that memory use stays flat.

**3. The interface looks and feels expensive.**

A spinning loading circle while the machine boots. A login screen with your own wallpaper, your name in the middle, and a password box. Then a desktop with a clean menu bar at the top, a floating dock at the bottom, and a small pill-shaped "Dynamic Island" that expands to show what's happening — music, notifications, a timer, your clipboard.

## Why Rust?

Rust is the tool for the parts that are **hot** (running constantly) or **privileged** (can break the whole system).

- **The desktop shell** — no garbage collector means no pauses and no mystery memory growth. This is where the 1.2 GB → 120 MB win comes from.
- **The compositor** (the thing that draws your windows) — a crash there loses your whole session.
- **The background daemon** — it runs all session, holding your settings and notifications.
- **The login screen** — shares the same drawing code as the desktop, so there is no flicker between them.

But Rust is **not** the answer everywhere, and this matters. Read [ADR-0001 Rust for the userland, upstream kernel and glibc](../05-Decisions/ADR-0001%20Rust%20for%20the%20userland%2C%20upstream%20kernel%20and%20glibc.md) for the four things we deliberately refuse to rewrite — including the kernel and glibc, where rewriting would break the "every Arch app works" promise.

## What Aster is not

- Not a new kernel. We use the normal Linux kernel.
- Not a new package manager. `pacman` stays exactly as it is.
- Not a Linux-for-beginners-only thing. It is opinionated by default, but every choice can be changed.
- Not a Windows clone. It uses the *familiar* parts of the Windows layout (taskbar, overlapping windows, snapping) with the *craft* of Apple's design guides.

## Where to go next

- [What we found](../01-Research/What%20we%20found.md) — the evidence behind all of this
- [What it looks like](../03-UI/What%20it%20looks%20like.md) — the actual screens
- [Roadmap](../04-Plan/Roadmap.md) — the build order
- [Installing](../04-Plan/Installing.md) — how someone gets it onto a machine
- [App support](../04-Plan/App%20support.md) — how "every Arch app works" is kept true
- [Performance budget](../04-Plan/Performance%20budget.md) — the numbers we hold ourselves to
