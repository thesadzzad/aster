# ADR-0003: Keep pacman, wrap libalpm

**Status:** Accepted
**Date:** 2026-11-27

## The decision

**pacman stays exactly as it is.** We write `ast-pkg`, a Rust program that talks to pacman's own library (`libalpm`) rather than shelling out to `pacman`.

## Why not rewrite pacman in Rust

**Because a broken package manager is the worst bug a distribution can have.**

A package manager that corrupts a repository does not fail loudly and obviously. It fails silently, weeks later, on someone else's machine, and the fix is "re-sync everything and hope." That is a different class of problem from "the shell uses 1.2 GB of memory."

There is also a compatibility surface here. Every Arch tool, every third-party installer, every AUR helper, every build script calls pacman's command-line interface and its library. Rewriting the implementation behind that interface means:

- Reimplementing every flag and every edge case exactly
- Reimplementing signature verification and the trust chain
- Reimplementing conflict resolution, upgrade order, and the `.pacsave` dance
- Doing all of it correctly, with a database that millions of users depend on

That is a large amount of correctness work for a benefit we cannot even name. What would pacman-in-Rust be faster at? Installing a package? The bottleneck is the download and the disk, not the C code.

## What we do instead

```
ast-pkg (Rust)
    ↓  libalpm (C, unchanged)
pacman's own database, hooks, signatures, repos
```

`ast-pkg` gives us:

- **A Rust interface** — memory-safe, type-checked, and easy to embed in our settings app and our launcher.
- **A fast UI** — a graphical package manager written with our own drawing engine, showing the same information `pacman -Si` shows.
- **Zero risk to the database** — the exact same library that has been shipping for twenty years does the work.

The Rust bindings already exist: `alpm.rs`, maintained in the Arch organisation, published as the `alpm` crate.

## Where we go further

Two separate things, deliberately:

| Thing | Status |
|---|---|
| `ast-pkg` — a front-end over libalpm | **In scope.** Safe, useful. |
| A Rust reimplementation of pacman's internals | **Out of scope.** See above. |

## The packages we ship

The Arch repositories and the AUR are **untouched**. Aster adds its own packages in a separate repository, layered on top:

```
┌─────────────────────────────────┐
│  Aster's own repo               │  ast-shell, ast-ui, ast-core, …
├─────────────────────────────────┤
│  Arch's repos (untouched)       │  base, extra, multilib, … the AUR
├─────────────────────────────────┤
│  Your Arch install              │  rolling upgrade in both directions
└─────────────────────────────────┘
```

Because we never modify an upstream package, a rolling upgrade from Arch to Aster works — and back again.

## Consequences

- We do not get to rewrite the download or database layer in Rust. We accept that.
- `ast-pkg` is a thin wrapper, so it is small and easy to keep correct.
- The AUR keeps working, which is most of what "every Arch app works" means in practice.

## Next

- [ADR-0001 Rust for the userland, upstream kernel and glibc](ADR-0001%20Rust%20for%20the%20userland%2C%20upstream%20kernel%20and%20glibc.md)
