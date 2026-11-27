# ADR-0006: Use Plymouth for the animated boot splash

**Status:** Accepted
**Date:** 2026-11-27

## The decision

The **spinning loading circle** is a **Plymouth theme that we design**. Plymouth itself stays as it is.

We also keep a small optional Rust UEFI program in reserve, but only build it if measurement says the firmware-stage branding is worth it.

## Why Plymouth is the right tool

Plymouth is the freedesktop standard for an early boot splash, and it does exactly one thing:

> It runs from the **initramfs**, **before the root filesystem is mounted**, and drives the display directly.

That is precisely the window we need to cover. The disk is not mounted yet, the disk is not even *readable* yet, and there is nothing else to draw.

## Why not write it in Rust

Because it would not help.

| Cost of a Rust splash | Why it hurts |
|---|---|
| A Rust runtime in the initramfs | The initramfs is the earliest, most size-sensitive part of the boot. We are trying to make it *smaller*. |
| More to go wrong, earliest | The least forgiving moment in the whole boot. Plymouth is battle-tested across thousands of machines. |
| No benefit | The job is already done well. |

**We write the artwork and the configuration. We keep the daemon.** That is the right split: the part that is ours (the look) versus the part that is solved (the mechanism).

## The three stages, and what each gets

| Stage | What we do | Why |
|---|---|---|
| **Firmware** (before the kernel) | Optional: a **static** logo via `systemd.show_splash=auto` | Free — the systemd stub already supports it. Static, because the graphics interface there is slow. |
| **Kernel starting** | **Our Plymouth theme: a ring in the centre, spinning** | This is the window that lasts seconds. Plymouth is the right tool. |
| **Root filesystem ready** | The splash fades, the login screen appears | Handed over cleanly |

## Why the firmware stage cannot animate

UEFI programs *can* draw — Rust's `uefi-rs` has a complete Graphics Output Protocol example. But the GOP is a slow path:

- **No double buffering.** Drawing straight to the framebuffer flickers.
- **No usable fast blitter.** The OSDev wiki notes the efficient blit function cannot be used from an OS.

Animating a spinner there would cost real milliseconds in firmware, on hardware we do not control, for a few seconds of screen. We write a **static** logo there instead, and animate where the graphics are actually good.

## The optional Rust UEFI program

`ast-splash` would:
- Use `uefi-rs`
- Draw a static ring logo
- Chainload the UKI

**We build it only if:**
1. The firmware-stage branding turns out to matter to people, and
2. We measure the cost on real hardware and it is small.

It is explicitly not in the first version.

## What the ring looks like

- **Centred.**
- One accent colour, one weight.
- It spins at a **constant speed**. A spinner that pulses or eases looks like lag.
- **No text, no percentage.** We cannot know how long boot takes, so a percentage would be a lie.
- If the boot is fast, it barely appears. That is a good outcome.

## What could go wrong

| Problem | What we do about it |
|---|---|
| Flicker between the splash and the login screen | A known Plymouth issue with display driver handover. We test on real boots, not only in a virtual machine. |
| The splash on a machine with no display | It detects that and gets out of the way. |
| A driver that takes over the display late | The splash must notice and quit, not sit there forever. |
| It breaks the boot entirely | Mitigated by keeping Plymouth instead of writing our own earliest-boot code. |

## Next

- [The boot screen](../03-UI/The%20boot%20screen.md)
- [Boot chain](../02-Architecture/Boot%20chain.md)
