# ADR-0001: Rust for the userland, upstream kernel and glibc

**Status:** Accepted
**Date:** 2026-11-27

## The decision

We write the desktop, the compositor, the daemon, and our tools in **Rust**.

We do **not** write the kernel, glibc, or pacman's core in Rust.

## Why Rust, at all

The desktop shell runs constantly and holds the whole screen. Two properties matter there:

- **No garbage collector.** No pauses, and no "why did it use 8 GB" questions.
- **No cycles.** Rust's ownership rules make it hard to write the kind of bug where two things hold each other and neither is ever freed. That is exactly the bug class that made Ryoku's shell grow to 8.3 GB.

The second point is not abstract. The jemalloc profile in Ryoku issue #383 showed the growth in `wl_proxy_add_listener` — retained Wayland objects. Rust's ownership model makes that specific shape of bug structurally hard to write.

Rust also matters for the parts that are **privileged**. A crash in the compositor loses your session. A bug in a background daemon runs all day. Memory-safety bugs there are real security problems.

## Why not the kernel

| Reason | Detail |
|---|---|
| It breaks every app | Arch ships prebuilt binaries against the system libc and kernel interfaces. A forked kernel is a different platform. |
| The drivers are the hard part | Graphics drivers, sound drivers, input drivers — thousands of lines each, per vendor. Writing them is a decade of work. |
| Rust is already in the kernel | Rust support landed in Linux 6.1 and is now permanent. Android 6.12 shipped the first production Rust driver. The kernel's maintainers own this work, not us. |
| It is not our product | Our product is the desktop. |

## Why not glibc

**glibc *is* the compatibility surface.** It is what defines what an "Arch app" is. Fork it and every prebuilt binary stops working — which kills promise #1, "every Arch app works."

We can add Rust alongside glibc perfectly well. Rust programs call glibc. They are not enemies.

## Why not pacman (in the first version)

A package manager that corrupts a repository is the worst bug a distribution can have, and it is the kind of bug that is discovered by users, at the worst moment.

So pacman stays. We write `ast-pkg`, a Rust front-end that talks to pacman's own library (`libalpm`) through the existing `alpm.rs` bindings. Users get a Rust program with the same correctness guarantees and the same database.

## Why not systemd (in the first version)

Every Arch package's `.service` files assume systemd's exact semantics — cgroup handling, socket activation, timers, sandboxing directives, `Type=` behaviour. There are hundreds of thousands of these.

Replacing PID 1 is not a Rust question. It is an ecosystem question. So systemd stays, and our own init is a **separate optional edition** ([ADR-0005 Rust PID 1 is an opt-in edition](ADR-0005%20Rust%20PID%201%20is%20an%20opt-in%20edition.md)).

## What we do write in Rust

| Part | Why |
|---|---|
| The drawing engine and the shell | The biggest win: 1.17 GB → under 120 MB |
| The compositor and window manager | Privileged, always running, proven path (niri, COSMIC) |
| The background daemon | Privileged, long-running |
| The login screen | Shares the drawing engine with the desktop |
| The socket protocol | Typed messages, no `unsafe` outside one crate |
| Some coreutils | **Only** where a measurement shows Rust wins — see [ADR-0004 Own the drawing engine](ADR-0004%20Own%20the%20drawing%20engine.md)'s note on uutils |

## The rule

**Write Rust where the code is hot or privileged. Leave the compatibility surface alone.**

## Consequences

- We take on a learning curve. Mitigated by borrowing from Smithay, wgpu, cosmic-text, and uutils.
- We must vendor every dependency, so the build works even if crates.io disappears.
- We accept that some Rust projects we depend on are young. That is why the compositor is built on Smithay rather than on our own Wayland implementation.
