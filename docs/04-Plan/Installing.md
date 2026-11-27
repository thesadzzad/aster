# Installing Aster

**How someone gets Aster onto a machine.**

## Two ways in

| Way | Who it is for | Time |
|---|---|---|
| **The installer** | New machines, or converting an existing Arch install | 10–20 minutes |
| **Convert an existing Arch install** | People who already have Arch and want to try Aster | 5 minutes |

Both end in the same place: the same set of packages, the same boot chain, the same desktop.

## The installer

A terminal program that walks through the basics. It is deliberately not a graphical wizard — a graphical wizard needs a working graphics stack, and a graphics stack is exactly what might be broken on the machine you are trying to install onto.

**What it asks:**

1. **Where to install** — pick a disk, and let it handle partitioning (or use your own layout).
2. **Encryption** — full disk encryption, and whether the key should be asked for at boot.
3. **Your account** — username, password, and whether to log in automatically.
4. **The graphics card** — detected automatically, and confirmed by you.
5. **Extra packages** — the things people actually want: a web browser, a video editor, Steam.

**What it does:**

- Sets up the partition table, the file system, and the bootloader.
- Builds the **UKI** — the single signed file that boots the machine.
- Installs the base packages plus the desktop.
- Writes the swap setup (`zram`).
- Sets up the microcode.
- Sets up Secure Boot if the machine has it (see below).

## Converting an existing Arch install

If you already run Arch, converting is the fastest way to try Aster:

```
aster install --convert
```

**What it does:**
- Installs the `aster-*` packages from our repository.
- Rebuilds the initramfs and the UKI.
- Adds our boot entry — **without touching your existing one**, so you can boot back into Arch at any time.
- Leaves your existing packages alone. Nothing is removed that you did not ask for.

**How to go back:** remove the Aster boot entry from the boot menu. Your Arch install is untouched.

## The boot chain we build

```
┌─ UEFI firmware ──────────────────────────────────┐
│  1. Our signed UKI (one file)                     │
│     · the kernel                                  │
│     · the initramfs (tiny, or none)               │
│     · the CPU microcode                           │
│     · the boot options                            │
│  2. astd starts                                   │
│  3. Our compositor starts in login mode            │
│  4. The login screen appears                      │
└───────────────────────────────────────────────────┘
```

Plus a **fallback entry** in the boot menu, so a broken update can always be undone.

## Secure Boot

We support it, and it is on by default.

- `sbctl` manages the keys — it is the standard tool on Arch.
- The UKI is signed as one unit, so there is nothing unsigned in the chain.
- The **TPM** can measure the boot, so the machine refuses to start if something changed. This is checked against systemd's own measurements, so it works with the tools people already use.

**Our rule:** Secure Boot is a security feature, so it is on by default. Turning it off is a choice, and the installer mentions it exists.

## Reproducible images

The installer image is built with `mkosi`, which supports pacman as a package manager.

**What reproducible means here:** building the same image twice produces the same bytes. That means:
- A build can be checked by anyone
- A compromised build server cannot quietly change what you install
- We can publish a hash and you can verify it

## What the installer does *not* do

| It does not | Why |
|---|---|
| Ship a graphical installer | It needs a working graphics stack, which is what may be broken |
| Install proprietary drivers without asking | You should know what you are getting |
| Partition without confirming | Data loss is not acceptable |
| Remove your existing setup when converting | You should always be able to go back |

## What could go wrong

- **The installer is the first thing users meet.** If it is confusing, the project is dead on arrival. It gets the most testing per line of code.
- **Too many disk layouts.** We support the common ones and let people use their own for the rest.
- **Old firmware.** Some machines have UEFI bugs that break the UKI path. The fallback boot entry exists for this.

## Next

- [Boot chain](../02-Architecture/Boot%20chain.md)
- [Roadmap](Roadmap.md)
