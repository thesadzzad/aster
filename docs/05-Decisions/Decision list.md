# Decision list

Every big choice, in one table. Click through for the full reasoning.

| # | Decision | Status |
|---|---|---|
| [ADR-0001 Rust for the userland, upstream kernel and glibc](ADR-0001%20Rust%20for%20the%20userland%2C%20upstream%20kernel%20and%20glibc.md) | Write the desktop in Rust; keep the kernel and glibc as they are | Accepted |
| [ADR-0002 Compositor on Smithay](ADR-0002%20Compositor%20on%20Smithay.md) | Build on Smithay, not from scratch, not by forking a C compositor | Accepted |
| [ADR-0003 Keep pacman, wrap libalpm](ADR-0003%20Keep%20pacman%2C%20wrap%20libalpm.md) | pacman stays; we write a Rust front-end | Accepted |
| [ADR-0004 Own the drawing engine](ADR-0004%20Own%20the%20drawing%20engine.md) | Build our own `ast-ui` on wgpu; study GPUI, do not depend on it | Accepted |
| [ADR-0005 Rust PID 1 is an opt-in edition](ADR-0005%20Rust%20PID%201%20is%20an%20opt-in%20edition.md) | systemd stays the default; our own init is a separate experiment | Accepted |
| [ADR-0006 Use Plymouth for the animated boot splash](ADR-0006%20Use%20Plymouth%20for%20the%20animated%20boot%20splash.md) | Keep Plymouth, write our own theme; a Rust UEFI splash is optional | Accepted |
| [ADR-0007 The greeter runs inside our compositor](ADR-0007%20The%20greeter%20runs%20inside%20our%20compositor.md) | No separate login program, no flash | Accepted |
| [ADR-0008 GPU only rendering, no software fallback](ADR-0008%20GPU%20only%20rendering%2C%20no%20software%20fallback.md) | The shell refuses to start rather than draw in software | Accepted |

For the short version of every choice, with my reasoning, see [Recommendations](../04-Plan/Recommendations.md).

## The short version of each

**1 — Rust for the userland.** Rust where the code is hot or privileged. Not the kernel, not glibc, not pacman's core.

**2 — Smithay.** Writing a Wayland compositor from scratch is too big. Forking a C one gives up the whole point of using Rust. Smithay is the middle path, and it is proven.

**3 — pacman stays.** Package corruption is the worst bug a distro can have. We write `ast-pkg` in Rust, but it talks to pacman's own library.

**4 — Own the drawing engine.** The Qt/QML shell is what makes Ryoku slow. GTK and Qt are the wrong look and too much memory. GPUI is good, but it is pre-1.0, published a year stale, mid-migration, and split across seven forks. We build our own — after spending two weeks learning from GPUI.

**5 — systemd stays.** Every Arch package assumes it. Our own init is an experiment, kept separate.

**6 — Plymouth stays.** It runs before the disk is mounted. Rewriting it in Rust buys nothing. We write the theme.

**7 — The greeter is inside the compositor.** No flash, and 1.2 seconds saved.

**8 — GPU only.** A software fallback is a 1fps bug waiting to happen. The shell fails loudly instead.

## The rule behind all of them

**Write Rust where it makes things faster or safer. Leave everything else alone.**

Every one of these decisions is that rule applied.
