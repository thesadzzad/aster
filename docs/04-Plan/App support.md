# App support

**The promise: every app that works on Arch works on Aster.**

This is promise #1, and it is the one that matters most. A fast desktop that cannot run your apps is not a good desktop.

## What "every Arch app works" actually means

| Kind of app | How Aster supports it |
|---|---|
| **Arch repository packages** | Unchanged. Same repos, same `pacman`. |
| **AUR packages** | Unchanged. Same build process, same helpers. |
| **Wayland apps** | First class. GTK4, Qt6, and anything else that speaks Wayland. |
| **X11 apps** | Through **XWayland**, exactly as on Arch. Not going away. |
| **Windows apps** | Through **Wine** and **Proton**, exactly as on Arch. |
| **Flatpak and Snap** | Through the standard desktop portals. |
| **AppImages** | They are just programs. They work. |
| **Games** | Steam, Proton, and native Linux games. |
| **Your own scripts and tools** | Unchanged. It is still a normal Linux system. |

## How we check this, automatically

**Every day**, a job:

1. Creates a clean virtual machine.
2. Installs upstream Arch's `base` package set.
3. Installs the `gnome` and `kde` meta packages — these pull in hundreds of apps.
4. Installs Aster on top.
5. Compares the **file list** of every upstream-owned file against Aster's.

**Any difference in a file we do not own fails the build.**

This is the check that keeps the promise honest. It catches:
- A package we renamed that something else depended on
- A library we removed that an app links against
- A path we moved that an AUR helper looks for

## Why XWayland stays

A large share of Arch apps are still X11-only, and more are X11-first. Replacing Xwayland would break them.

XWayland runs inside our compositor, so X11 apps appear as normal windows, in the same compositor, with the same snapping and the same animations as Wayland apps. You cannot tell them apart.

## Sandboxed apps (Flatpak, Snap)

Sandboxed apps talk to the system through **portals** — the standard way to ask for access to something without giving everything away.

Aster implements the portals it needs:

| Portal | What it allows |
|---|---|
| Screen capture | Sharing a window or the screen |
| Remote desktop | Control of the machine |
| Notifications | Showing notifications |
| OpenURI | Opening a link in your browser |
| Secret | Storing a password safely |

The implementation lives in `ast-portal` and follows the same `xdg-desktop-portal` interface everyone else uses, so **existing sandboxed apps work with no changes**.

## What a sandboxed app can and cannot do

A Flatpak app cannot read your files unless you say so. It asks; the portal asks you; you say yes or no.

This is why `ast-ipc` has **scopes**: a program asks for `notify` or `clipboard` or `settings:write`, and the daemon decides. Sandboxed apps get a filtered view of the system.

## The one rule that makes this work

**We never modify an upstream package.**

We ship separate `aster-*` packages. Arch's packages stay byte-for-byte identical. That is what makes the daily check above pass, and it is why rolling from Arch to Aster works in both directions.

## What could go wrong

- **An app depends on a desktop-specific file we removed.** The daily check catches this before release, not after.
- **A portal is missing.** Then a Flatpak app cannot do one thing. We implement the ones apps actually use.
- **An app is broken by something in our compositor.** Any compositor has bugs with unusual apps. We test with a wide range and keep the list of known-broken apps honest.
- **XWayland performance.** X11 apps are slower than native Wayland ones. That is a property of X11, not of Aster.

## Next

- [Roadmap](Roadmap.md)
- [How Aster is built](../02-Architecture/How%20Aster%20is%20built.md)
