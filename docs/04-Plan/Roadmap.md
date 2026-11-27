# Roadmap

Seven steps. Each one has a **finish line we can measure**, not a vague goal.

```mermaid
flowchart LR
    P0["0<br/>Baseline"] --> P1["1<br/>Drawing + shell"]
    P1 --> P2["2<br/>Windows"]
    P2 --> P3["3<br/>Background helper"]
    P3 --> P4["4<br/>Login screen"]
    P4 --> P5["5<br/>Fast boot"]
    P5 --> P6["6<br/>Ship it"]
```

## Step 0 — Measure everything (done)

Before writing code, measure what we are trying to beat.

- Boot time, broken into its four parts
- Memory and CPU of the current shell
- The list of packages and services we could remove

**Done.** The numbers are in [What we found](../01-Research/What%20we%20found.md).

## Step 1 — The drawing engine and the desktop shell

Build the GPU renderer (`ast-render`), the design system (`ast-ui`), and the shell panels: menu bar, dock, Dynamic Island.

**Done when:**
- All the panels live in one process
- The shell uses **under 120 MB**
- Memory stays **flat over 72 hours** (this is the Ryoku bug, and it must not come back)
- The island expands and collapses with **no dropped frames**
- Someone who did not write it can follow the HIG checklist

## Step 2 — The compositor and window manager

Build on Smithay: tiling, floating, focus, snapping, workspaces.

**Done when:**
- A frame takes **under 4 ms** at 144Hz with four windows
- The keyboard model is complete
- Every app in the Arch repository launches

## Step 3 — The background helper and the socket

`astd` and `ast-ipc`: settings, notifications, clipboard, permissions.

**Done when:**
- The helper survives being killed and restarts cleanly
- A program that asks for `settings:write` without permission is refused
- Old and new versions of a program can talk to the same socket

## Step 4 — The login screen

The greeter, running inside the compositor, with the seamless switch into the desktop.

**Done when:**
- Logging in takes **under 1.2 seconds** from pressing Enter to a usable desktop
- **No flash** between the login screen and the desktop
- The password never enters the login screen's own process

## Step 5 — The fast boot

UKI, trimmed kernel, smaller initramfs, the boot splash, zram, fewer packages.

**Done when:**
- Total boot **under 6.5 seconds**
- **450 packages or fewer**
- The boot splash appears on real hardware without flickering

## Step 6 — Ship it

Packaging, installer, documentation.

**Done when:**
- A daily job confirms Aster still matches upstream Arch's package list
- A new user can install it and get a working desktop in one go
- The AUR still works

## The details we still owe an answer to

Some things are part of shipping but not part of the seven steps. They have their own notes:

| Question | Note |
|---|---|
| How does someone install it? | [Installing](Installing.md) |
| How do we keep every Arch app working? | [App support](App%20support.md) |
| What hardware does it run on? | [Hardware](Hardware.md) |
| What keeps it safe? | [Security](Security.md) |
| How do updates and rollbacks work? | [Updating and rolling back](Updating%20and%20rolling%20back.md) |
| What does "accessible" mean here? | [Accessibility](Accessibility.md) |
| How is the code organised? | [Project shape](Project%20shape.md) |

## What we deliberately are not doing

| Not doing | Why |
|---|---|
| Writing our own kernel | Breaks every Arch app. See [ADR-0001 Rust for the userland, upstream kernel and glibc](../05-Decisions/ADR-0001%20Rust%20for%20the%20userland%2C%20upstream%20kernel%20and%20glibc.md) |
| Replacing pacman | Silent package corruption is the worst possible bug. See [ADR-0003 Keep pacman, wrap libalpm](../05-Decisions/ADR-0003%20Keep%20pacman%2C%20wrap%20libalpm.md) |
| Replacing systemd | Every Arch package's service files assume it. See [ADR-0005 Rust PID 1 is an opt-in edition](../05-Decisions/ADR-0005%20Rust%20PID%201%20is%20an%20opt-in%20edition.md) |
| Rewriting the X server | Xwayland stays. Old apps need it. |
| A full app store or bundled paid apps | Not our business. See the Ryoku philosophy. |

## Next

- [Performance budget](Performance%20budget.md)
- [Risks](Risks.md)
