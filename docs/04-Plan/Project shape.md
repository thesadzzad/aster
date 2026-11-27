# Project shape

**The practical things: who owns what, how we work, and what Aster is made of.**

## The repository

**One repository.** Not a monorepo of separate projects — one repo where the desktop, the compositor, the daemon, and the packaging all live together and are versioned together.

**Why:** the shell and the compositor must agree on the wire format, the design tokens, and the timing. If they were separate projects, every change would need two releases and a compatibility window.

```
aster/
├── crates/        the Rust code
├── tools/         the CLI, the theme compiler, the sketch tool, the benchmarks
├── packages/      the PKGBUILDs for everything we ship
├── system/        the boot chain, the kernel config, the image definition
├── installation/  the installer
├── docs/          the user documentation
└── tests/         the test scripts CI runs
```

## The rules we do not bend

1. **Never modify an upstream Arch package.** We ship separate `aster-*` packages. This is what keeps promise #1 true.
2. **The dependency rule.** A crate may only use the ones below it. CI enforces it.
3. **`ast-core` stays pure.** No graphics, no network, no threads, no clock.
4. **`unsafe` is rare and explained.** `#![forbid(unsafe_code)]` everywhere except five named crates.
5. **Every budget is a test.** Performance is not a note in a document. It is a build that fails.

## How we work

| Practice | Why |
|---|---|
| **A benchmark before an optimisation** | Otherwise we are guessing. We have already seen this go wrong: uutils "optimised" and ended up slower. |
| **Performance regressions fail the build** | Same as a failing test. A slowdown is a bug. |
| **Every risky change needs a measurement** | "This will be faster" is not a measurement. |
| **Everything vendors its dependencies** | The build must work even if crates.io disappears. |

## Licences

Aster's own code is **GPL-3.0**, matching Arch.

We only use dependencies whose licences work for a distribution:

| Licence | Allowed | Examples |
|---|---|---|
| MIT, Apache-2.0, BSD | ✅ | Smithay, wgpu, zbus, the `atspi` crate, `pam` |
| MPL-2.0 | ✅ (file-level copyleft) | libcosmic, if we end up using it |
| GPL-3.0 | ✅ | Our own code |
| **GPL + commercial split** | ❌ | Slint — rejected |
| **Proprietary** | ❌ | Anything that is not open source |

## Who does what

Not a hierarchy — a map of the parts.

| Area | Owns | Talks to |
|---|---|---|
| **Compositor** | Drawing windows, the frame loop, input | `ast-core`, `ast-ipc` |
| **Shell** | The panels: menu bar, dock, island, launcher | `ast-ui`, `ast-render`, `ast-ipc` |
| **Drawing engine** | The GPU, the passes, the fonts | `ast-core` |
| **Design system** | Tokens, widgets, accessibility | `ast-core` |
| **Daemon** | Settings, notifications, clipboard, passwords | `ast-ipc` |
| **Core logic** | Layout maths, animation maths, settings model | nothing |

## What we build ourselves, and what we borrow

| We build | We borrow |
|---|---|
| The window manager policy | The Wayland protocol handling (Smithay) |
| The drawing engine and design system | Text shaping (cosmic-text), fonts (fontdb) |
| The daemon | The accessibility protocol (atspi) |
| The login screen | Password checking (libpam) |
| The socket protocol | The package database (libalpm) |
| The installer and packaging | The bootloader (systemd-boot), the splash (Plymouth) |

**The rule:** we build the parts that are *our product*, and we borrow the parts that are *already solved*. Writing our own Wayland implementation or our own password system would be months of work for no benefit.

## Documentation

| Who | What | Where |
|---|---|---|
| Someone new | "How do I change the accent colour?" | The wiki, in plain language |
| Someone new | "What is this button?" | Hover help in the app |
| A developer | "How does the compositor work?" | The architecture notes in this vault |
| A developer | "Why is it like this?" | The decision records in `05-Decisions/` |

We write the user documentation for someone who has never used Linux. If it needs a word we have to explain, we explain it.

## What could go wrong

- **One repository becomes too big.** It will. The answer is good boundaries, not many repositories.
- **Vendoring dependencies becomes a chore.** It is. But a distribution that cannot build when crates.io is down cannot be trusted.
- **GPL-3.0 limits what we can link.** Correctly so. It also means we cannot use a permissively-licensed library in a way that would force us to relicense.

## Next

- [Roadmap](Roadmap.md)
- [Risks](Risks.md)
