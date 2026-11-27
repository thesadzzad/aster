# Aster

**A Linux distribution built on Arch, in Rust, for people who want their desktop to feel instant.**

Aster is the successor to **Ryoku**. It keeps Ryoku's idea — one coherent shell, taste applied by default, every choice behind a control you can find — and fixes the thing Ryoku could not: **speed.**

```mermaid
flowchart LR
    A["Power on"] --> B["Boot splash<br/>spinning ring"]
    B --> C["Login screen<br/>your wallpaper, your name"]
    C --> D["Desktop<br/>menu bar · dynamic island · dock"]
```

## What it promises

| | |
|---|---|
| **Every Arch app works** | Same `pacman`, same repos, same AUR, same Wine, same Flatpaks. Aster is a set of packages *on top of* Arch — never a fork of it. |
| **It stays fast** | Boot in 6.5 seconds. Under 120 MB for the whole desktop. And nothing is allowed to quietly eat your memory while you work. |
| **It looks considered** | An animated boot screen, a login screen with your own wallpaper, a universal menu bar, and a Dynamic Island that expands when something happens. |

## Why it exists

We measured Ryoku on a real machine:

| | Ryoku today | Aster |
|---|---|---|
| Desktop shell memory | **1.17 GB** | under 120 MB |
| Memory after a day | **8.3 GB** (Ryoku#383, reproduced by two users) | flat, forever |
| Shell CPU, idle | ~39% of a core, always | under 2% |
| Boot time | **24.0 seconds** | 6.5 seconds |

The shell was written in Qt/QML. That toolkit gives easy animations, and Ryoku uses it well — but it also gives a scene graph that holds onto things. **That is not a bug we can patch from the outside. It is the cost of the toolkit**, so Aster uses a different one.

## The rule everything rests on

> **Write Rust where it makes things faster or safer. Leave the compatibility surface alone.**

Rust for the shell, the compositor, the daemon, and the login screen — the parts that are hot or privileged.

Untouched: the **kernel**, **glibc**, **pacman's core**, **systemd**, **Plymouth**, the **X server**. glibc *is* the ABI surface; forking it would break every prebuilt binary and end promise #1.

## The plan

This repository is the plan, written to be read and to be built from.

| Folder | What it holds |
|---|---|
| [`00-Vision/`](docs/00-Vision) | What Aster is and why |
| [`01-Research/`](docs/01-Research) | The measurements and sources behind every decision |
| [`02-Architecture/`](docs/02-Architecture) | The layers, the GPU renderer, the boot chain, the crates |
| [`03-UI/`](docs/03-UI) | The boot screen, the login screen, the desktop shell |
| [`04-Plan/`](docs/04-Plan) | Roadmap, performance budget, install, security, risks |
| [`05-Decisions/`](docs/05-Decisions) | Eight decision records, each with its reasoning |
| [`06-Coding/`](docs/06-Coding) | The blueprint: exact files, signatures, and packages |

**Start here:** [`Start Here.md`](docs/Start%20Here.md) → [`04-Plan/Recommendations.md`](docs/04-Plan/Recommendations.md)

Every note answers three questions: **what is this**, **why**, and **what could go wrong**.

## Where the interesting decisions are

| Decision | Why |
|---|---|
| [Compositor on Smithay](docs/05-Decisions/ADR-0002%20Compositor%20on%20Smithay.md) | Writing one from scratch is a multi-year project. Smithay is proven — niri and COSMIC both ship on it. |
| [Own the drawing engine](docs/05-Decisions/ADR-0004%20Own%20the%20drawing%20engine.md) | GPU-only, no software fallback. COSMIC 1.0 shipped a software-rendered launcher and got ~1fps scrolling. |
| [The greeter runs inside our compositor](docs/05-Decisions/ADR-0007%20The%20greeter%20runs%20inside%20our%20compositor.md) | No flash on login, and 1.2 seconds saved. |
| [Keep pacman, wrap libalpm](docs/05-Decisions/ADR-0003%20Keep%20pacman,%20wrap%20libalpm.md) | A package manager that corrupts a repository is the worst bug a distribution can have. |
| [Plymouth for the boot splash](docs/05-Decisions/ADR-0006%20Use%20Plymouth%20for%20the%20animated%20boot%20splash.md) | It runs before the disk is mounted. Rewriting it in Rust buys nothing. |

## Status

**Planning.** The vault is complete and the blueprint is written; no code exists yet.

The first month is deliberately spent on the riskiest part — the drawing engine — with a two-week spike to prove the memory and latency targets are reachable before committing to the architecture.

## Licence

GPL-3.0-only, matching Arch. Built on Arch Linux.
