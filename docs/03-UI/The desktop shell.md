# The desktop shell

**What you want:** a macOS-style desktop — a menu bar, a floating dock, and a Dynamic Island.

## The layout

```svg
<svg viewBox="0 0 900 540" width="900" height="540" xmlns="http://www.w3.org/2000/svg" font-family="system-ui, sans-serif">
  <defs>
    <linearGradient id="wall2" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#1a2340"/><stop offset="55%" stop-color="#40305a"/><stop offset="100%" stop-color="#70505a"/>
    </linearGradient>
    <linearGradient id="isl" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#141418"/><stop offset="100%" stop-color="#050507"/>
    </linearGradient>
  </defs>
  <rect width="900" height="540" fill="url(#wall2)"/>

  <rect x="0" y="0" width="900" height="28" fill="#000" opacity="0.26"/>
  <text x="18" y="19" fill="#fff" font-size="13" font-weight="600">◈</text>
  <text x="96" y="19" fill="#fff" font-size="13" opacity="0.92">File</text>
  <text x="128" y="19" fill="#fff" font-size="13" opacity="0.92">Edit</text>
  <text x="164" y="19" fill="#fff" font-size="13" opacity="0.92">View</text>
  <text x="204" y="19" fill="#fff" font-size="13" opacity="0.92">Window</text>
  <text x="258" y="19" fill="#fff" font-size="13" opacity="0.92">Help</text>
  <text x="878" y="19" text-anchor="end" fill="#fff" font-size="12" opacity="0.9">◔  ▮▮▮  100%  14:32</text>

  <rect x="355" y="4" width="190" height="30" rx="15" fill="url(#isl)"/>
  <circle cx="377" cy="19" r="5" fill="#7ee787"/>
  <text x="391" y="24" fill="#fff" font-size="12">Now Playing</text>

  <rect x="130" y="78" width="430" height="340" rx="10" fill="#fff" opacity="0.97"/>
  <rect x="130" y="78" width="430" height="34" rx="10" fill="#eeeef0"/>
  <circle cx="152" cy="95" r="6" fill="#ff5f57"/><circle cx="172" cy="95" r="6" fill="#febc2e"/><circle cx="192" cy="95" r="6" fill="#28c840"/>
  <text x="152" y="142" fill="#111" font-size="17" font-weight="600">Document</text>
  <rect x="152" y="160" width="386" height="7" rx="3.5" fill="#d9d9de"/>
  <rect x="152" y="180" width="330" height="7" rx="3.5" fill="#d9d9de"/>
  <rect x="152" y="200" width="366" height="7" rx="3.5" fill="#d9d9de"/>

  <rect x="305" y="455" width="290" height="64" rx="16" fill="#fff" opacity="0.18"/>
  <rect x="322" y="472" width="40" height="40" rx="10" fill="#fff" opacity="0.82"/>
  <rect x="372" y="472" width="40" height="40" rx="10" fill="#fff" opacity="0.82"/>
  <rect x="422" y="472" width="40" height="40" rx="10" fill="#fff" opacity="0.82"/>
  <rect x="472" y="472" width="40" height="40" rx="10" fill="#fff" opacity="0.82"/>
  <rect x="522" y="472" width="40" height="40" rx="10" fill="#fff" opacity="0.82"/>
  <circle cx="342" cy="466" r="3" fill="#fff"/>
  <circle cx="542" cy="466" r="3" fill="#fff"/>
</svg>
```

## The menu bar

A single line across the top. Always there. Translucent, with a real blur behind it.

**Left side:** the current app's name in bold, then its menus — File, Edit, View, Window, Help. These are the app's *own* menus, provided by the app itself. Clicking the app name opens the app switcher.

**Right side:** the Dynamic Island, then the small status items — sound, network, battery, keyboard layout, screen recording.

Apps that do not provide menus still get sensible ones (About, Quit).

## The Dynamic Island

A small dark pill at the top centre of the screen. If your display has a notch, it sits in the notch; otherwise it floats centred.

**It has two shapes.** Small and round when there is nothing to say. Larger and wider when something is happening. It does not fade between the two — it **grows** from one into the other, like a piece of rubber stretching.

**What it shows:**

| | |
|---|---|
| Music | Song, album art, a scrubber, play/pause |
| Notifications | Grouped, stacked, with buttons and a reply box |
| Live things | A timer, a screen recording, a download, a meeting |
| Clipboard | What you last copied, expandable into history |
| System | Battery charging, a heat warning, the microphone-in-use dot |
| Focus mode | The "do not disturb" toggle, mirrored from the menu bar |

**How you use it:** click to expand, press Escape or click away to collapse, hover to peek. It is part of the desktop shell, not a separate app — so it can never lag behind or fight for the graphics card.

## The dock

Along the bottom, floating. Apps you have open show a small dot underneath. Hovering makes icons grow slightly, and the neighbours move aside.

There is a thin line separating your apps from the trash.

## Windows

We kept the parts of Windows that people know:

- **Overlapping, resizable windows** that you can drag around.
- **Snap layouts** — hover the green button for half-screen, quarters, and thirds.
- **A window switcher** (Alt+Tab) that shows a picture of each window.
- **Virtual desktops**, including across two monitors.
- **Tiling** for people who want it — master-and-stack by default, with a floating layer on top.

## Other surfaces

- **The launcher** — press `Super+Space`. Searches your apps and files, does sums, shows your clipboard. One surface for all of it.
- **Control Centre** — a panel with brightness, sound, network, display, focus, and accessibility sliders. No submenus.
- **Notification Centre** — the island grows into this.
- **Settings** — a flat, searchable list. Not a tree of folders.

## How it is put together

**One program, many panels.** A single `ast-shell` process creates the menu bar, the dock, the island, the launcher, the control centre, and the settings as separate panels on the screen. One process, one font atlas, one graphics device, one memory pool.

**Why this matters for smoothness:** the island expanding and a window sliding open must move **together**. If they were separate programs on separate clocks, you would see them drift apart. One process, one frame clock, one timeline — they cannot drift.

If a panel crashes, a watchdog restarts just that panel. The rest of the desktop keeps working.

## How the animation feels right

| Movement | Timing |
|---|---|
| The island growing and shrinking | A **spring** — fast, settles without bouncing |
| Windows opening | Scale from 92% to 100% plus a fade, 400ms |
| Windows closing | Scale down to 96% plus a fade, 250ms |
| Menus sliding out | 250ms, gentle |

Two details that make it feel native rather than "a web page in a window":

1. **Everything is driven by the screen's own clock.** Not by timers. The island and the windows are on the same timeline.
2. **Animations can be interrupted.** If you click the island again halfway through expanding, it continues from where it is instead of jumping back to the start.

## What could go wrong

- **The island feels heavy.** A live panel with a blur behind it is the most expensive thing we draw. It has its own budget, and it drops the blur rather than dropping a frame.
- **Menu bar apps fight over the same menu names.** When two apps claim the same menu, the bar shows the focused app's menus and keeps the others reachable.
- **The dock gets crowded.** It scrolls or shrinks the magnification when there are more than about twenty apps.

## Next

- [Rendering](../02-Architecture/Rendering.md) — how the drawing works
- [What it looks like](What%20it%20looks%20like.md) — the design rules
