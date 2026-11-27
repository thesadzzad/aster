# Accessibility

**Aster is usable by everyone, or it is not finished.**

Accessibility is not a feature we add at the end. It is part of what "done" means for every screen.

## What we commit to

### Keyboard

- **Every** control is reachable with the keyboard.
- The focus ring is clearly visible — for keyboard users. It hides for mouse users, because a permanent ring on everything is noise.
- Tab order follows what you see, left to right, top to bottom.
- **Every shortcut is listed and changeable** in one place, written the way people say them ("Ctrl-Shift-N").
- No keyboard trap. You can always get out.

### Screen readers

The desktop talks to AT-SPI, the standard Linux accessibility interface, using the pure-Rust `atspi` crate.

- Every control has a **name** and a **role**.
- Changes are announced — "Notifications, 3 new".
- The Dynamic Island, the menu bar, the dock, and the launcher are all fully accessible.
- The **login screen** is accessible too, from the very first pixel. You can log in without seeing the screen.

### Vision

| Feature | What it does |
|---|---|
| **High contrast** | Stronger borders and text, so nothing relies on colour alone. |
| **Larger text** | Scales the type without breaking the layout. |
| **Reduce transparency** | Turns off the blur and translucency, so text is always readable. |
| **Colour filters** | Applied at the compositor level, so every app gets them. |

### Motion and sound

- **Reduce motion** — every animation drops to 50ms or less, and the island's morph becomes a simple fade.
- **Reduce transparency** — as above.
- **Screen reader announcements** are separate from visual alerts.

### Hearing

- Visual alerts for sound: a visual bell when a notification arrives with sound.
- Captions in the video player, if it is ours.

### Input

- **Remappable buttons**, for people who cannot use a particular switch.
- **Sticky keys** and **filter keys** — supported by the system, and we do not get in their way.
- Pointer acceleration and speed, in Settings → Accessibility.

## The rule we hold ourselves to

**A screen is not finished until someone who cannot use it in the obvious way can use it anyway.**

That means the checklist is part of the acceptance test for every screen, not a later pass:

- [ ] Every control reachable by keyboard
- [ ] Every control has a name and a role
- [ ] Focus ring visible and correct
- [ ] Works with a screen reader
- [ ] Works with high contrast
- [ ] Works with larger text
- [ ] Works with reduced motion
- [ ] Works with reduced transparency
- [ ] No information conveyed by colour alone

## Why this is in the plan, not in a corner

Two reasons:

1. **It is a lot of work.** The `atspi` bridge, IME support, focus handling, and the text engine are the hardest parts of the shell after the graphics. Planning for them is the difference between shipping them and never shipping them.
2. **An inaccessible desktop is a broken desktop.** Full stop. Not a lesser version of one.

## What could go wrong

- **The screen reader experience is worse than a native one.** This is common with custom-drawn interfaces, because the a11y tree is often an afterthought. We build it from the scene graph, not bolted on, so the information is always there.
- **IME (on-screen keyboards for Asian languages) is hard.** It is a separate protocol with its own edge cases. We use the standard `text-input-v3` protocol rather than inventing our own.
- **Every new widget can break accessibility.** The checklist is in the acceptance criteria, so this is caught at review time.

## Next

- [What it looks like](../03-UI/What%20it%20looks%20like.md)
- [Crate map](../02-Architecture/Crate%20map.md)
