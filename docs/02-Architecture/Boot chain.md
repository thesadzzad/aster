# Boot chain

**Goal: from pressing the power button to a usable desktop in 6.5 seconds.**

Right now, on the Ryoku machine, it takes **24 seconds**. Here is where that time goes and what we change.

## The journey

```mermaid
flowchart LR
    A["Power on"] --> B["Firmware<br/>7.7s — not ours"]
    B --> C["Bootloader<br/>4.7s → remove this stage"]
    C --> D["Kernel<br/>7.6s → trim it"]
    D --> E["Early userspace<br/>the boot splash appears here"]
    E --> F["Login screen<br/>our greeter, inside our compositor"]
    F --> G["Desktop<br/>our shell"]
```

## Stage by stage

### Firmware — 7.7s, we cannot touch it

That is the computer's own boot ROM. It is the same on every Linux. We do not count it against ourselves, but we do report it, because pretending otherwise would be dishonest.

### Bootloader — 4.7s → **0s**

Today: Limine loads, then loads the kernel, then loads the initramfs.

New: a **UKI** (Unified Kernel Image). One single file containing the kernel, the initramfs, the CPU microcode, and the boot options, all signed as one unit. The computer's firmware hands control to it and it goes straight to the kernel.

No second stage. No menu (unless you want one — `systemd-boot` can still show a menu if you ask for it).

Tooling: `ukify`.

### CPU microcode — earlier

Today the microcode is loaded from the initramfs, which means the kernel has to open a file and apply it partway through starting up.

New: the microcode goes **at the front of the UKI**, so the CPU has it before the kernel starts doing anything. Saves a stage and some CPU-detection time.

### Kernel — 7.6s → target ~2.5s

| Change | Why |
|---|---|
| Build the storage and GPU drivers **into** the kernel | Loading 40 modules from disk takes time; a few big built-in drivers do not. |
| Trim the module list | Anything rarely used stays a module. |
| Initramfs as small as possible — ideally none | The ArchWiki is blunt: running without an initramfs is the fastest path. Our storage drivers are built in, so we do not need one. |
| **CPU mitigations: on by default, `mitigations=off` available** | These cost real time on modern CPUs. We leave them **on** because security matters, and we ship the switch for people who know their threat model. This is a lever, not a default. |

### Early userspace — the boot splash

This is where our spinning loading circle appears. See [The boot screen](../03-UI/The%20boot%20screen.md).

### Userspace — 4.0s → target ~1.2s

| Change | Saves |
|---|---|
| **Ship the shared-library cache in the image** | `ldconfig` was taking **945ms** at every boot. Now it only checks what changed. |
| Fewer services: ~184 → ~60 | Fewer things to start. |
| Start things in parallel, on demand | A service starts when you first use it, not at boot. |
| `zram` instead of a disk swapfile | 16 GB of NVMe swap becomes compressed RAM. No disk writes when memory fills up. |
| Trim the package list: 1085 → ≤450 | Less to install, less to update, less to boot. |

## The login screen

After the splash, the **greeter** appears — inside our own compositor.

This is a deliberate choice, and it is worth 1.2 seconds on its own. Normally the login screen is a separate program that starts its own mini display server, and then that whole thing is thrown away and the real desktop starts from scratch. You see a flash, and you pay for two startups.

Ours does not restart. The compositor switches from "login mode" to "desktop mode" — no new process, no new GPU context, no flash.

## The numbers we hold ourselves to

| Measurement | Budget |
|---|---|
| Firmware → login screen visible | under 3.0s |
| Login accepted → desktop usable | under 1.2s |
| Firmware → usable desktop | under 3.5s |
| **Total, including firmware** | **under 6.5s** |
| Services running at login | 60 or fewer |
| Installed packages | 450 or fewer |

Every one of these is checked automatically. See [Performance budget](../04-Plan/Performance%20budget.md).

## What could go wrong

- **The firmware is 7.7s and we cannot touch it.** So the *total* will never look as good as the parts we control. We publish both numbers separately so nobody is misled.
- **A kernel change can break hardware support.** We build our own kernel, so we own the driver list. The CI boots a real virtual machine on every build to catch this.
- **`mitigations=off` is a footgun.** It stays off by default, and the installer mentions it exists.

## Next

- [The boot screen](../03-UI/The%20boot%20screen.md)
- [Performance budget](../04-Plan/Performance%20budget.md)
