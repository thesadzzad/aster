# The login screen

**What you want:** your own wallpaper, your name in the middle, a password box.

## The key idea

**The login screen runs inside our own compositor.**

Usually a login screen is a separate program that starts its own tiny display server, and then that whole thing is thrown away when you log in and the real desktop starts from scratch. You get a flash, and you pay for two startups.

Ours does not restart. The compositor switches from **login mode** to **desktop mode**. Same process, same GPU context, same fonts. Nothing is torn down and rebuilt.

This is worth **1.2 seconds** on its own, and it removes the flash entirely.

We know this works because COSMIC does the same thing — `cosmic-greeter` runs inside `cosmic-comp`. Another project, `halmasuit`, exists purely to solve that same flash problem, which confirms it is the hard part and worth solving properly.

## What is on screen

```svg
<svg viewBox="0 0 800 500" width="800" height="500" xmlns="http://www.w3.org/2000/svg" font-family="system-ui, sans-serif">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#2b3a55"/><stop offset="60%" stop-color="#5c4a63"/><stop offset="100%" stop-color="#8a5f5a"/>
    </linearGradient>
  </defs>
  <rect width="800" height="500" fill="url(#bg)"/>
  <rect width="800" height="500" fill="#000" opacity="0.28"/>

  <text x="400" y="215" text-anchor="middle" fill="#fff" font-size="34" font-weight="600">Thesadzzad</text>
  <rect x="290" y="248" width="220" height="40" rx="20" fill="#fff" opacity="0.92"/>
  <text x="308" y="273" fill="#8a8a8e" font-size="14">Password</text>
  <circle cx="480" cy="268" r="3" fill="#8a8a8e"/>

  <text x="24" y="474" fill="#fff" font-size="13" opacity="0.85">aster</text>
  <text x="776" y="474" text-anchor="end" fill="#fff" font-size="13" opacity="0.85">14:32 · Wed 27 Nov</text>
</svg>
```

- **The wallpaper** — yours, chosen by you. Blurred and darkened a little so the text is readable (Apple does exactly this). There is an option to turn the blur off, and an option for a **moving video wallpaper**.
- **Your name** — large, in the middle. It is your real account name, read from the system's accounts service, the same way every other login screen does it.
- **The password box** — one rounded field, centred below your name. A small eye icon shows or hides what you typed.
- **Bottom left** — which session to start.
- **Bottom right** — the clock and date, network, accessibility options, and the power buttons.

## Errors, not popups

If the password is wrong, the field **shakes** and shows a plain message. No dialog box. No "Authentication failure" in a system font at a random position.

## Checking the password safely

The login screen never sees your password.

1. You type into the field.
2. The screen sends it to `astd` over the local socket.
3. `astd` hands it to **PAM** — the system's standard password system — which does the actual checking.
4. Only a success or failure comes back.

We use the `pam` crate (MIT licensed) to talk to the same libpam that everything else on Linux uses. We are not writing our own password system, and the password never enters our code.

## Accessibility, from the very first pixel

- Full keyboard navigation, with the focus ring visible.
- Every control has a proper label, so screen readers announce it.
- A high-contrast mode and a larger-text mode, togglable from the login screen itself.
- "Reduce motion" is respected.
- Fingerprint login works where the hardware supports it.

## Making it yours

| What | Where |
|---|---|
| Wallpapers | `~/.config/aster/wallpapers/` — any image or video the system can play |
| Blur strength | Settings → Login screen |
| Accent colour | Follows the wallpaper automatically, or set it by hand |
| Which account to show | Settings → Login screen |

## What could go wrong

- **The compositor starts before the disk is ready.** The greeter needs the settings and the wallpaper from disk. If the disk is slow, the login screen appears late. This is a real risk on cold drives and is why the boot splash covers the gap.
- **A graphics driver bug in greeter mode.** The greeter runs the compositor, so a compositor bug shows up before you can log in. We test greeter mode on every driver we support.
- **Talking to PAM wrongly.** The password check must happen in a process the user cannot inspect. `astd` is a separate process for this reason.

## Next

- [The desktop shell](The%20desktop%20shell.md)
- [How Aster is built](../02-Architecture/How%20Aster%20is%20built.md)
