# Sources

Everything we leaned on, with where it came from.

## Our own measurements

Taken on the Ryoku machine this plan was written on (Arch Linux, kernel 7.2.15-arch1-1, Radeon RX 580, 16 GB RAM):

| Command | What it measured |
|---|---|
| `systemd-analyze` | total boot: 24.024s |
| `systemd-analyze blame` | `ldconfig.service` at 945ms |
| `ps -eo pid,rss,comm --sort=-rss` | `qs` at 1,173,796 kB |
| `cat /proc/<pid>/status` | `VmHWM`, thread count (59) |
| `pacman -Qq` | 1,088 installed packages |
| `systemctl --user list-units` | 121 running user units |
| `swapon --show` | 16 GB NVMe swapfile, no zram |

## The shell problem

- **Ryoku issue #383** — "Quickshell memory usage grows continuously, reaching 8+ GB RSS". Reproduced by two users on different hardware (5900X + RTX 5070 Ti; 1660 SUPER). Includes a differential jemalloc profile: 73% of growth in `wl_proxy_add_listener`, 29% in `_glDeterministicTPCModeDistParams`.
- **Caelestia Shell issue #1927** — same class of bug in another Quickshell-based shell.
- **Quickshell issue #537** — "IpcHandler: Memory leak".
- **Omarchy issue #9897** — runaway Quickshell leak causing system-wide OOM.

## The GPU rendering lesson

- **COSMIC Epoch 1.10 release notes** (8 Oct 2026) — launcher switched to wgpu GPU rendering by default. Prior software renderer: ~1fps scrolling, progressively degraded text input.
- **byteiota: "COSMIC Desktop 1.10: GPU Rendering Is Now Default"** (9 Oct 2026).
- **Phoronix: "COSMIC Epoch 1.10 Released With Launcher Now Using GPU Accelerated Rendering"**.

## The compositor and its renderer

- **Smithay #928** — "WGPU backend support", open since 2023, last activity 5 Feb 2026.
- **Smithay #2234** — "RFC: Native Vulkan 1.3 & HDR10/scRGB Renderer Backend", **closed** Oct 2026.
- **niri #4721** — the matching RFC in the compositor, **closed**.
- **cosmic-comp #2055** — "Vulkan renderer", moved to Epoch 2 TODO on 2 Feb 2026.
- **LWN: "Going boldly into the COSMIC desktop environment"** (17 Dec 2025) — Epoch 1 stable.
- **wgpu** — stable 30.x; the same implementation Firefox and Bevy ship.

## Text rendering

- **glyphon** — a 1,775-line wgpu middleware that turns `cosmic-text` layout into **one instanced draw call** over two GPU glyph atlases (rasterized + vector). This is the technique for our text pass.
- **Matthew Berger: "Build your own retained UI (part 3), rendering with wgpu"** — the text-pass anatomy.

## Shell toolkits

- **GPUI / GPUI-CE** — Apache-2.0 / MIT. Hybrid immediate+retained, GPU-accelerated, `cosmic-text` shaping, and it now exposes `gpui::layer_shell`.
- **AlphaSignal, 23 Nov 2026: "Zed Breaks GPUI Out of Its Editor Monorepo Into a Standalone Rust Package"** — the published `gpui` crate is **0.2.2, frozen since October 2025**, about a year behind the code Zed actually uses. GPUI is moving to its own repository with a new crates.io release "in the coming weeks"; Zed is soliciting feedback from fork maintainers and downstream users before finalising it. GPUI remains **pre-1.0** with no stated release policy.
- **The GPUI fork ecosystem** — at least seven distributions, each with its own package names, version scheme, patches, and release policy: `gpui-ce`, `gpui-archipelago` (GPUI-lago), `gpui-fast` (adds incremental rendering and native window composition), `gpui-x` (path-rendering perf patches), `zui`, `gpui-standalone`, `xgpui`. Moving between them means API changes and a fresh dependency audit.
- **gpui-ce's own README** — says it is "almost API-compatible" with upstream now but "will change that going forward".
- **Zed #7664** — "gpui: Add Wayland support" (landed recently).
- **Zed #62379** — "Add native window composition support" (open PR; AppKit, DirectComposition, and Wayland subsurfaces).
- **iced** — COSMIC's toolkit. Note that iced's *software* renderer is what caused the 1fps launcher.

## Boot

- **rust-osdev/uefi-rs** — the book has a full Graphics Output Protocol drawing example.
- **OSDev wiki: GOP** — GOP has no usable blitter and no double buffering, so UEFI drawing is slow.
- **freedesktop.org: systemd-stub** — supports `systemd.show_splash=auto` for a UEFI-phase splash bitmap.
- **freedesktop.org: Plymouth** — the userspace early-boot splash that runs before the root filesystem mounts.
- **ArchWiki: Improving performance/Boot process** — running without an initramfs is the fastest path.
- **ArchWiki: Unified kernel image** — `ukify` builds one signed file containing kernel, initrd, microcode and cmdline.
- **systemd.io/OPTIMIZATIONS** — systemd can reach <1s userspace boot for a Core OS.
- **freedesktop.org: ukify** — the tool that builds UKIs.

## Login and security

- **cosmic-greeter** — a greeter that runs *inside* COSMIC's own compositor.
- **halmasuit** — exists specifically to kill the greeter→session flash by hosting both in one long-lived compositor.
- **rust-pam / `pam` crate** — MIT bindings to libpam.
- **odilia-app/atspi** — "A fast AT-SPI protocol implementation written in pure Rust".
- **ReGreet** — Rust + GTK4 greeter for greetd, a useful comparison point.

## Performance science

- **uutils #9081, #11340, #12251** — startup and checksum regressions vs GNU coreutils.
- **efraingaray.com: "Rust Coreutils vs GNU coreutils"** (20 Sep 2026) — measured comparison, uutils 0.12.
- **Linux kernel: PREEMPT_RT** — fully mainline in 6.12.
- **Linux kernel: EEVDF scheduler** — replaced CFS in 6.6.
- **blog.iodev.org: "Fixing desktop stutter during Nix builds with sched_ext"** (1 Sep 2026).
- **Xaver's blog: "Fixing Multi-GPU performance, part 1"** (31 Jul 2026) — dma-buf import cost across GPUs.
- **richardorilla.website: "Optimizing a Typical Linux Distro for Desktop Responsiveness"**.
- **zfz.org / linuxstans.com** — comparisons of init systems and bootloaders in 2026.
