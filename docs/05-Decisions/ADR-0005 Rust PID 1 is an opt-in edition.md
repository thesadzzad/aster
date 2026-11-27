# ADR-0005: Rust PID 1 is an opt-in edition

**Status:** Accepted
**Date:** 2026-11-27

## The decision

**systemd is the default.** Aster also ships an **optional edition** with a Rust init system, for people who want to try it.

We do not replace systemd in the main edition. Ever, for now.

## Why systemd stays

This is not about Rust. It is about the ecosystem.

Every Arch package with a service ships a `.service` file. There are hundreds of thousands of them. They assume systemd's exact semantics:

- `Type=notify`, `Type=forking`, `Type=oneshot`
- Socket activation
- Timers and calendar events
- `ProtectSystem=`, `PrivateTmp=`, `ReadWritePaths=` sandboxing
- cgroup placement, resource limits, `Delegate=`
- `PartOf=`, `BindsTo=`, `Requires=`, `After=` ordering

Rewriting PID 1 means either running all of that exactly, or breaking a large part of the Arch package ecosystem. **That directly breaks promise #1: every Arch app works.**

And the payoff is unclear. systemd's own documentation notes it can reach under 1 second of userspace boot for a minimal system. Our measured userspace time is 4.0 seconds — and the biggest single item in it is `ldconfig` at 945 ms, which is a *cache* problem, not an init problem.

**We can get most of the win without replacing anything.**

## The optional edition

The hypothesis is still worth testing: a Rust PID 1 that starts services in parallel from a declarative dependency graph could be faster and use less memory than systemd.

**What exists:**

| Project | State |
|---|---|
| `rinit-org/rinit` | A next-gen init and service manager in Rust. Young. |
| `lijianqii/rinit` | A PID 1 program in Rust. 2 stars, 41 commits. Very young. |

Neither is ready to be depended on. Neither has the ecosystem compatibility.

## The hard gate

The experiment only counts if it can do this:

> **Boot a machine with the real Arch package set, unchanged, with every `.service` file working as written.**

If the Rust init cannot run systemd's own units and the full Arch package set, it is a toy, not a distribution. We would rather have no edition than a broken one.

## What a success looks like

- It boots the standard Arch install with nothing modified.
- It starts services in parallel from a dependency graph.
- It uses less memory than systemd (systemd's footprint is modest but not nothing).
- Services can be supervised, restarted, and logged as expected.
- Switching between systemd and the Rust init is a boot-time choice, not an install-time commitment.

## What we do *now* instead

All the boot-time wins are available without touching PID 1:

| Change | Saves |
|---|---|
| Ship the shared-library cache in the image | **~900ms** (`ldconfig`) |
| Fewer services: 184 → ~60 | Real time |
| Socket activation | Services start when used |
| UKI instead of a two-stage bootloader | The whole 4.7s loader stage |
| Trimmed kernel, smaller initramfs | ~5s of kernel time |
| zram instead of a disk swapfile | No disk writes under memory pressure |

## Consequences

- Two editions to maintain, but the second one is explicitly experimental and clearly labelled.
- We get to find out whether the hypothesis is real without betting the main distribution on it.
- If it works, it becomes a genuine differentiator: a fully Rust system from firmware to desktop, on Arch's package base.

## Next

- [ADR-0001 Rust for the userland, upstream kernel and glibc](ADR-0001%20Rust%20for%20the%20userland%2C%20upstream%20kernel%20and%20glibc.md)
- [Boot chain](../02-Architecture/Boot%20chain.md)
