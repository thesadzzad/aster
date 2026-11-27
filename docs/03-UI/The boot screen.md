# The boot screen

**What you want:** a spinning loading circle while the machine starts.

## The tricky part

There are three places a splash can live, and they are not equally good:

| Where | How | Can it animate? | Verdict |
|---|---|---|---|
| Before the kernel | A tiny program the firmware runs | **Yes**, but slowly | See below |
| While the kernel starts | Plymouth (a small program in the initramfs) | **Yes** | ✅ **This is where ours goes** |
| After the kernel | Whatever we like | Yes | Too late — the splash has to cover the *waiting* |

### Why not the firmware stage?

UEFI programs can draw to the screen, and Rust has a good library for it (`uefi-rs` has a full drawing example). But the graphics interface available there — the Graphics Output Protocol — is slow: **no double buffering and no usable fast blitting**. Animating a circle there would burn precious milliseconds of firmware time, on hardware we do not control, for a few seconds of screen.

So: **the firmware stage gets branding only**, if we do it at all.

### Why not write Plymouth in Rust?

Because it would not help.

Plymouth is a small C program that runs from the initramfs, **before the root filesystem is even mounted**. That is exactly the job. Rewriting it in Rust means shipping a Rust runtime into the initramfs, adding bytes to the earliest boot stage, and gaining nothing.

**We write the artwork and the configuration. We keep the daemon.**

## What we actually do

| Stage | What you see |
|---|---|
| Firmware | Optional: our logo, still, courtesy of `systemd.show_splash=auto` — free, no extra boot time |
| Kernel starts | **Our Plymouth theme: a ring in the centre, spinning** |
| Root filesystem ready | The splash fades and the **login screen** appears |

The Plymouth theme is a small script plus SVG images, using the same colours as the rest of Aster. It is our artwork, running on a tool that already works.

## What the ring looks like

- Centred on the screen.
- One accent colour, one weight.
- It spins smoothly — a constant speed, no easing tricks. A loading spinner that pulses or bounces reads as *lag*.
- No text. No percentage. (A percentage would be a lie, since we cannot know how long boot takes.)
- If the machine is booting fast, it barely appears. That is a good thing.

## The optional Rust splash

There is a third option we keep on the shelf: a tiny Rust UEFI program (`ast-splash`) that draws a static ring and then hands over to the kernel.

We would only build it if the firmware-stage branding turns out to matter more than the milliseconds it costs. **Not in the first version.** We would measure the cost on real hardware first.

## What could go wrong

- **The splash flashes or flickers.** This is a known Plymouth problem. The fix is the initramfs handing over cleanly to the display driver. We test this on real boots, not just in a virtual machine.
- **The splash shows on a machine with no display.** It must detect that and get out of the way.
- **It is one more thing to break the boot.** Mitigated by keeping Plymouth (a known quantity) rather than writing our own earliest-boot code.

## Next

- [The login screen](The%20login%20screen.md)
- [Boot chain](../02-Architecture/Boot%20chain.md)
