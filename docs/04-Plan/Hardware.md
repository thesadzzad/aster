# Hardware support

**What Aster runs on, and what we do when a machine is unusual.**

## The rule

Aster ships as a **generic** system. It detects your hardware and configures it. You should not have to edit a file to make your graphics card work.

## The support list

We test on these, in CI and on real hardware:

| Part | What we support |
|---|---|
| **CPU** | x86-64 (Intel, AMD), and aarch64 (ARM) |
| **Graphics** | Mesa for AMD, Intel, and NVIDIA open drivers; the proprietary NVIDIA driver |
| **Chipset** | Anything the upstream kernel supports. We do not patch the kernel. |
| **Storage** | NVMe, SATA, and USB. The storage driver is built into the kernel so the disk works before the disk-based system starts. |
| **Network** | Whatever NetworkManager supports — Ethernet, Wi-Fi, and the usual chipsets |
| **Audio** | PipeWire for everything, including Bluetooth audio |
| **Input** | Keyboards, mice, touchpads, tablets, touchscreens, and drawing tablets |
| **Laptops** | Lid switches, sleep, battery and power limits, external displays, hot-plugged GPUs |
| **Fingerprint** | `fprintd`, for logging in without a password |
| **Multi-GPU** | Hybrid graphics: the integrated GPU runs the desktop, the dedicated one runs the demanding apps |

## How hardware detection works

At first boot, `astd` looks at what is there and writes down the answers:

- Which graphics driver to load
- Whether the machine has a discrete GPU and how the two should be split
- What the display arrangement is
- Whether the laptop needs special power handling

You can see what it decided, and change it, in **Settings → Hardware**. Nothing is hidden in a config file.

## The unusual cases

| Case | What we do |
|---|---|
| **NVIDIA** | The proprietary driver is supported. It needs explicit sync, which we use. We keep an OpenGL ES path because the NVIDIA driver's Vulkan support has historically lagged. |
| **Hybrid graphics** | The desktop runs on the integrated GPU. The dedicated GPU is used for games and heavy apps. |
| **Very old hardware** | The old OpenGL ES path handles it. But we do not promise a good experience — the desktop was designed for a GPU from the last decade. |
| **No hardware acceleration** | **The shell refuses to start.** See [ADR-0008 GPU only rendering, no software fallback](../05-Decisions/ADR-0008%20GPU%20only%20rendering%2C%20no%20software%20fallback.md). You get a clear message, not a 1fps desktop. |
| **A laptop with a discrete GPU** | We follow the pattern the desktop already uses: the compositor does not hold the dedicated GPU awake when nothing needs it. |

## The NVIDIA problem, honestly

NVIDIA's Wayland support has been the roughest part of the ecosystem. Their driver documentation still lists "known issues" around Wayland features that X11 has.

**What we do:**
- Test on NVIDIA every release, with the proprietary driver and with the open one.
- Use explicit sync, which is what removes the flicker and tearing that NVIDIA's Wayland path is known for.
- Keep the OpenGL ES path working as a fallback.
- Report NVIDIA bugs clearly rather than working around them silently.

## Performance on different hardware

The frame budget in [Performance budget](Performance%20budget.md) is written for a modern GPU. On older hardware the same 4 milliseconds is harder, so we use the degradation steps: blur goes first, then shadows, then idle animation.

**The island animation and window movements always keep their full speed.** They are the product.

## What we do not support

- **Very old 32-bit hardware.** Gone from Arch anyway.
- **Proprietary hardware without Linux drivers.** No amount of Rust fixes that.
- **Anything requiring a kernel patch.** We do not patch the kernel.

## Next

- [Performance budget](Performance%20budget.md)
- [Boot chain](../02-Architecture/Boot%20chain.md)
