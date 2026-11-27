# Decision list

Every big choice, in one table. Click through for the full reasoning.

| # | Decision | Status |
|---|---|---|
| [[05-Decisions/ADR-0001 Rust for the userland, upstream kernel and glibc]] | Write the desktop in Rust; keep the kernel and glibc as they are | Accepted |
| [[05-Decisions/ADR-0002 Compositor on Smithay]] | Build on Smithay, not from scratch, not by forking a C compositor | Accepted |
| [[05-Decisions/ADR-0003 Keep pacman, wrap libalpm]] | pacman stays; we write a Rust front-end | Accepted |
| [[05-Decisions/ADR-0004 Own the drawing engine]] | Build our own `ast-ui` on wgpu; study GPUI, do not depend on it | Accepted |
| [[05-Decisions/ADR-0005 Rust PID 1 is an opt-in edition]] | systemd stays the default; our own init is a separate experiment | Accepted |
| [[05-Decisions/ADR-0006 Use Plymouth for the animated boot splash]] | Keep Plymouth, write our own theme; a Rust UEFI splash is optional | Accepted |
| [[05-Decisions/ADR-0007 The greeter runs inside our compositor]] | No separate login program, no flash | Accepted |
| [[05-Decisions/ADR-0008 GPU only rendering, no software fallback]] | The shell refuses to start rather than draw in software | Accepted |

For the short version of every choice, with my reasoning, see [[04-Plan/Recommendations]].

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
