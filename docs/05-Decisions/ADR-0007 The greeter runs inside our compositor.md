# ADR-0007: The greeter runs inside our compositor

**Status:** Accepted
**Date:** 2026-11-27

## The decision

The **login screen is a mode of our own compositor**, not a separate program with its own display server.

When you log in, the compositor does not restart. It switches from **login mode** to **desktop mode**.

## The problem this solves

Almost every Linux login screen works like this:

```
firmware → kernel → login screen starts its own mini display server
                      ↓
                   you type your password
                      ↓
        everything is torn down and thrown away
                      ↓
         the real desktop starts from scratch
```

Two startups. Two graphics contexts. Two sets of fonts loaded. And a visible **flash** in between, because the screen is cleared and rebuilt.

## What we do instead

```
firmware → kernel → our compositor starts, in LOGIN MODE
                      ↓
                   the greeter draws in it
                      ↓
                   you type your password
                      ↓
            the compositor switches to DESKTOP MODE
                (same process, same GPU context, same fonts)
```

**No restart. No flash. No second startup.**

## What it buys

| Measure | Normal approach | Ours |
|---|---|---|
| Login accepted → desktop usable | A full second startup | **under 1.2s** |
| Visible flash | Yes | **None** |
| Graphics contexts | 2 | 1 |
| Font atlases loaded | 2 | 1 |

## This is already proven

| Project | What it does |
|---|---|
| **COSMIC** | `cosmic-greeter` runs *inside* `cosmic-comp`. The same model. |
| **halmasuit** | Exists for exactly one reason: to kill the greeter→session flash by hosting both in one long-lived compositor. Its existence confirms this is the hard part and worth solving. |

## How the greeter is built

- It uses **our own** `ast-ui` and `ast-render` — the same design system and the same drawing code as the desktop. That is why the login screen and the desktop look identical, and why there is no visual jump.
- It is **Rust**, using the `pam` crate to talk to libpam.
- It draws your **wallpaper**, blurred a little so the text is readable. Video wallpapers are optional.
- Your **name is centred**, read from the system's accounts service.
- The **password field** is below it. Errors shake the field; no dialog boxes.
- **Accessibility from the first pixel:** keyboard navigation, screen reader labels, high contrast, larger text, reduced motion.

## The password never enters the greeter

```
greeter  ──password──▶  astd  ──▶  PAM (libpam)
   ▲                      │
   └── success/failure ───┘
```

The greeter is a client of the daemon. The daemon talks to PAM. The password never passes through the process that draws it.

That is a deliberate security boundary, not an implementation detail.

## The one risk

**If the compositor has a bug, you see it before you can log in.**

This is the cost of the approach, and it is real. Mitigations:

- Greeter mode is a **narrow, simple mode** of the compositor — no tiling, no workspaces, no apps. Less code, fewer paths to fail.
- We test greeter mode on **every driver we support**, in CI, on real hardware.
- If the compositor fails to start, the display manager falls back to a plain text login. We keep a working fallback.

## Consequences

- The login screen cannot be a separate program that a user could replace independently. That is a fair trade — the whole point is that it is the same system.
- The compositor becomes the first thing that runs, so it must be robust in a hostile environment (no user services, no settings loaded, no GPU yet warm).

## Next

- [The login screen](../03-UI/The%20login%20screen.md)
- [Boot chain](../02-Architecture/Boot%20chain.md)
