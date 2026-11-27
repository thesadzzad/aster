# What it looks like

Three screens, in order. This is the whole visible product.

```mermaid
flowchart LR
    A["Boot screen<br/>spinning ring"] --> B["Login screen<br/>wallpaper · name · password"] --> C["Desktop<br/>menu bar · island · dock"]
```

| Screen | Doc |
|---|---|
| The boot screen | [The boot screen](The%20boot%20screen.md) |
| The login screen | [The login screen](The%20login%20screen.md) |
| The desktop | [The desktop shell](The%20desktop%20shell.md) |

## The design rules

These come from Apple's Human Interface Guidelines, adapted for a system where people like to change things.

### Colour and spacing

- **Everything on an 8-pixel grid.** Margins, gaps, icon boxes. Only tiny optical corrections inside controls use 4.
- **Two greys and one accent.** Surfaces use a neutral scale (near-white to near-black). There is exactly **one** accent colour — taken from your wallpaper, or a calm blue if you have none. Colour tells you the *state* of something. It is never decoration.
- **Depth comes from light, not heavy shadows.** A thin line (half a pixel, 8% black) plus a soft shadow.
- **One icon set.** One grid, one line weight, sizes 16/20/24/28/32. Never mix outline and filled icons in the same place.

### Type

Sizes 11, 13, 15, 20, 28. Weights 400, 500, 600. The font stack falls back Inter → Cantarell → Noto Sans, so it looks right on any machine.

### Motion

| Movement | How long |
|---|---|
| A state change (a toggle, a checkbox) | 150ms |
| A panel or the island | 250ms |
| A window opening or closing | 400ms |

Movement always shows **where something came from and where it went**. No looping animations that do nothing. If the system says "reduce motion", every transition drops to 50ms or less.

### The details that make it feel right

- The focus ring shows for keyboard users and hides for mouse users.
- Right-click menus appear in the same place every time.
- Deleting something shows an **Undo** button for 10 seconds, not a "Are you sure?" dialog.
- Notifications group and stack, and can be replied to inline.
- Settings is a **flat list you can search**, not a tree of folders.
- Every empty list explains what to do next.
- Error messages say what happened in plain words.
- Keyboard shortcuts are written the way a human says them ("Ctrl-Shift-N"), and every one can be changed in one place.

## Two shapes at once

Aster combines two things people already know:

- **The layout of Windows.** A taskbar. Overlapping, resizable windows. Snap layouts. A window switcher. Virtual desktops.
- **The craft of Apple.** Clean materials, one accent colour, careful motion, a menu bar, quiet chrome.

Neither one alone is a new idea. Together they are a desktop that feels familiar and considered.

## Next

- [The boot screen](The%20boot%20screen.md)
- [The login screen](The%20login%20screen.md)
- [The desktop shell](The%20desktop%20shell.md)
