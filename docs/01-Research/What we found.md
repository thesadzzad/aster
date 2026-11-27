# What we found

Everything here is either a **measurement we took ourselves** or a **fact from published sources**. Each item links to where it comes from.

## 1. The biggest problem is one process

We measured the running Ryoku desktop on this machine.

| Measurement | Result |
|---|---|
| The shell process (`qs -c shell`) | **1,173,796 kB** of memory (1.17 GB) |
| Its threads | 59 |
| CPU it used while idle | ~39% of one core, never stopping |
| The two render threads | never idle |

And it does not stay there. Ryoku's own issue tracker has this reproduced by two different users:

- Issue #383: the shell grew from 894 MB to 1.02 GB in **9 minutes**, and one long-running session reached **8.3 GB RSS** after 26 hours.
- The memory profile pointed at **retained Wayland/NVIDIA allocations** — objects that were never freed.
- The fix attempted upstream was a QML binding loop. The reporter then showed the growth continued *even with zero warnings in the log*, so there was more than one cause.

**What this tells us:** the shell was written with Qt/QML. That toolkit gives you easy animations, and Ryoku uses it well — but it also gives you a scene graph that holds onto things, and it is the reason Ryoku is slow. We are not going to patch that. We are going to use a different tool.

### The good news in the same measurement

Ryoku's **compositor** is `niri`, which is written in Rust. It uses **156 MB** and has no reported growth. So we already know the shape of a fast desktop — one half of Ryoku is proof of concept.

## 2. Boot time: what is actually slow

We ran `systemd-analyze` on this machine:

```
Startup finished in 7.665s (firmware) + 4.747s (loader) + 7.594s (kernel) + 4.016s (userspace) = 24.024s
```

| Stage | Time | Can we change it? |
|---|---|---|
| Firmware | 7.7s | **No.** That's the computer's own boot ROM. |
| Bootloader | 4.7s | **Yes.** Replace it with a UKI — one file that boots straight into the kernel. |
| Kernel | 7.6s | **Yes.** Fewer modules, less to probe, optional CPU mitigations. |
| Userspace | 4.0s | **Yes.** Fewer services, and kill the 945ms `ldconfig` stall. |

Then the slowest single thing in the whole boot:

```
945ms  ldconfig.service
```

`ldconfig` rebuilds the shared-library cache at every boot. We ship that cache inside the image instead, so the runtime only has to check what changed. That single change saves ~900ms.

## 3. GPU rendering: a real production failure, not a theory

This is the most important finding, because it is a mistake someone else already made and fixed.

**COSMIC 1.0** (the Rust desktop from System76) shipped its app launcher using Iced's **software** renderer. The result, from the COSMIC Epoch 1.10 release notes on 8 October 2026:

- Scrolling ran at about **1 frame per second**.
- Typing got **progressively more sluggish** the longer you typed.

The fix in 1.10 was to switch the launcher to **wgpu GPU rendering by default** — and that one change made 1.10 the most important release since COSMIC went stable.

**Lesson:** a software fallback is not a safety net, it is a 1fps bug waiting for a slow GPU. We therefore build **GPU-only**, with no software path at all. See [ADR-0008 GPU only rendering, no software fallback](../05-Decisions/ADR-0008%20GPU%20only%20rendering%2C%20no%20software%20fallback.md).

## 4. There is no Vulkan compositor to copy yet

We wanted the compositor to use Vulkan too. It can't, today:

| Fact | Source |
|---|---|
| Smithay's renderer is **OpenGL ES**. A wgpu/Vulkan backend is request #928, **open since 2023**, last touched Feb 2026. | Smithay #928 |
| The "Native Vulkan 1.3 & HDR Renderer" proposal was **closed** in Oct 2026. | Smithay #2234, niri #4721 |
| COSMIC's own tracker lists "Vulkan renderer" as an **Epoch 2 TODO** (Feb 2026). | cosmic-comp #2055 |

So today: the **compositor uses GLES** (like niri and COSMIC both do), and **our shell uses wgpu/Vulkan** (our code, our choice).

That is fine, and the fix later is cheap — see [Rendering](../02-Architecture/Rendering.md).

## 5. Rewriting coreutils in Rust has a cost, not just a benefit

Ubuntu 26.10 replaced `cp`, `mv` and `rm` with Rust versions (uutils). That project surfaced real problems:

- `true` starts **slower** than GNU's (uutils #11340)
- Command startup is **significantly slower** in general (uutils #9081)
- `sha1sum` / `sha256sum` are **slower** than GNU's (uutils #12251)

The cause is uutils' multi-call binary design: one big binary that has to find its subcommand at startup.

**Lesson:** we keep GNU coreutils. We use Rust coreutils only where a measurement says it wins.

## 6. The rest of the ecosystem, checked

| Question | Answer | Where it came from |
|---|---|---|
| Can we build a Wayland compositor in Rust? | **Yes** — `niri` ships one, and COSMIC went stable in Dec 2025. | LWN, Dec 2025 |
| Is there Rust for the login screen? | **Yes** — `cosmic-greeter` runs *inside* COSMIC's compositor. `ReGreet` is Rust+GTK4. | pop-os/cosmic-greeter |
| Is there Rust for PAM (password checking)? | **Yes** — the `pam` crate (MIT) wraps libpam. | crates.io |
| Is there Rust for accessibility (screen readers)? | **Yes** — `atspi` is a pure-Rust AT-SPI2 implementation over zbus. | odilia-app/atspi |
| Should we write our own Rust init (PID 1)? | **Not yet** — the candidates are very young (2 stars, 41 commits). | rinit-org/rinit |
| Should we replace systemd? | **No** — every Arch package's service files assume systemd. | — |
| Is a Rust Dynamic Island already done? | Several exist, but all are separate apps with their own toolkits. We want ours *inside* our shell. | dynisland, openNook |

## 7. Where we disagree with ourselves

Two things are still open. We wrote the plan so that a **two-week spike decides them with numbers**, not opinion:

1. **GPUI vs our own `ast-ui`.** GPUI is Zed's GPU framework, now with `layer_shell` support and `cosmic-text` shaping. But the published crate is a year stale, the project is pre-1.0 and mid-migration, and there are **seven or more forks** with different APIs. → [Recommendations](../04-Plan/Recommendations.md)
2. **Compositor GLES now, Vulkan later.** Not a choice — a fact of what exists. But the swap is cheap and we designed for it.

## 8. The decision we are most confident about

**Do not depend on GPUI.** The published `gpui` crate has been frozen at 0.2.2 since October 2025 — about a year behind the code Zed actually uses. Zed announced on **23 November 2026** that GPUI is moving out of the editor monorepo into its own repository, with a new crates.io release "in the coming weeks", and is asking fork maintainers for feedback before finalising it.

Building a distribution's desktop on a pre-1.0, mid-migration, published-stale framework is the wrong bet. We will still spend two weeks studying it, because it is the best available reference for how a good retained-mode GPU UI is built.

## All sources

Listed in [Sources](Sources.md).
