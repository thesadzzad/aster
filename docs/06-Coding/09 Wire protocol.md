# 09 — Wire protocol

**Every message, every field, every permission.**

The protocol version is `org.aster.core.v1`. It lives on a Unix socket at `$XDG_RUNTIME_DIR/aster/aster.sock`.

## The shape

```
┌────────────┬──────────────┬──────────────────┐
│ u32 length │ u16 kind     │  payload         │
└────────────┴──────────────┴──────────────────┘
```

- `length` covers the kind and the payload. Maximum 8 MiB.
- `kind` is a frozen number. **A removed message never reuses its number.**
- The payload format depends on the message: JSON for control, binary for hot path.

## The message table

| # | Message | Direction | Codec | What it does |
|---|---|---|---|---|
| 1 | `Hello` | client → daemon | JSON | Say who you are and what you want |
| 2 | `Welcome` | daemon → client | JSON | Say what you got |
| 3 | `UpgradeRequired` | daemon → client | JSON | You are too new or too old |
| 4 | `Notify` | client → daemon | JSON | Post a notification |
| 5 | `NotificationClosed` | daemon → client | JSON | A notification went away |
| 6 | `GetSetting` | client → daemon | JSON | Ask for a setting |
| 7 | `SetSetting` | client → daemon | JSON | Change a setting |
| 8 | `SettingChanged` | daemon → client | JSON | A setting changed |
| 9 | `WindowState` | compositor → daemon | binary | The list of windows |
| 10 | `Focused` | compositor → daemon | binary | The focused window changed |
| 11 | `PerformAction` | client → compositor | JSON | Do a named thing |
| 12 | `PowerState` | daemon → client | JSON | Battery state |
| 13 | `ClipboardChanged` | daemon → client | JSON | The clipboard changed |
| 14 | `PointerMove` | shell → compositor | binary | The pointer moved |
| 15 | `Error` | daemon → client | JSON | Something went wrong |

**Numbers 1–15 are frozen.** New messages start at 16.

## The handshake

```mermaid
sequenceDiagram
    participant C as Client
    participant D as Daemon
    C->>D: Hello { version, client, wants }
    D->>D: Check version, check scopes
    alt version too new or too old
        D-->>C: UpgradeRequired { min_version }
        D--xC: close
    else granted
        D-->>C: Welcome { version, granted, denied, features }
        Note over C,D: normal operation starts
    end
```

**`Hello`**

```json
{
  "version": 1,
  "client": "ast-shell",
  "wants": ["notify", "settings:read", "settings:write", "clipboard", "windows:read"]
}
```

**`Welcome`**

```json
{
  "version": 1,
  "granted": ["notify", "settings:read", "settings:write", "clipboard", "windows:read"],
  "denied": [],
  "features": ["animation-timeline", "hot-reload", "portal-v2"]
}
```

**Rules:**

1. **A denied scope is stated, not silent.** The client knows exactly what it does not have.
2. **A version mismatch closes the connection cleanly.** Never a panic, never a half-open socket.
3. **Minor versions only add.** A client that speaks version 1 works with a daemon that speaks version 1.4.
4. **`features` lets a client ask before using something.** The shell checks for `animation-timeline` before requesting a shared clock.

## The scopes

| Scope | Grants | Who gets it |
|---|---|---|
| `notify` | Post notifications | Everyone |
| `settings:read` | Read the settings | Everyone |
| `settings:write` | Change the settings | Trusted clients, not sandboxed |
| `clipboard` | Read the clipboard history | Trusted clients only |
| `windows:read` | List the windows | Everyone |
| `screenshot` | Capture the screen | Asked for, with a prompt |
| `power` | Read the power state | Everyone |
| `portal` | Act as a portal | The portal service only |
| `auth` | Run a PAM conversation | The greeter only |

**Sandboxed clients get a reduced set.** A Flatpak app asking for `settings:write` or `clipboard` is denied. It can still use the standard portals, which ask the user.

## The messages in detail

### 4 — `Notify`

```json
{
  "app": "Firefox",
  "title": "Download finished",
  "body": "aster-0.1.0-x86_64.pkg.tar.zst — 4.2 MB",
  "urgency": 1,
  "actions": [
    ["open", "Open"]
  ]
}
```

`urgency`: 0 low, 1 normal, 2 critical. A critical notification does not expire.

### 7 — `SetSetting`

```json
{ "key": "appearance.theme", "value": "dark" }
```

The daemon validates the key against the schema. An unknown key is refused with an `Error`.

### 9 — `WindowState` (binary)

```rust
#[repr(C)]
pub struct WindowStateWire {
    pub count: u32,
    pub windows: [WindowWire; MAX_WINDOWS],
}

#[repr(C)]
pub struct WindowWire {
    pub id: u64,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub flags: u32,      // bit 0: focused, bit 1: fullscreen, bit 2: tiled
    pub title_len: u16,
    pub app_id_len: u16,
    // followed by the title and app id bytes
}
```

**Internal notes:**
- The strings are variable length and follow the fixed part.
- `MAX_WINDOWS` is 256. A desktop with more windows than that is not a thing.
- **This message is sent at 60Hz during a drag.** It must not allocate. The buffer is reused.

### 11 — `PerformAction`

```json
{ "action": "workspace.next" }
```

Actions are named, not numbered, so a new client can use an action an old daemon does not know. An unknown action is ignored.

**The action names:**

| Action | What it does |
|---|---|
| `focus.next` | The next window |
| `focus.previous` | The previous window |
| `workspace.next` | The next workspace |
| `workspace.previous` | The previous workspace |
| `workspace.N` | Workspace number N |
| `window.close` | Close the focused window |
| `window.fullscreen` | Toggle fullscreen |
| `window.float` | Toggle floating |
| `snap.half` | Snap to the left or right half |
| `snap.quarter` | Snap to a quarter |
| `snap.third` | Snap to a third |
| `shell.launcher` | Open the launcher |
| `shell.control_center` | Open the Control Centre |
| `shell.island.toggle` | Expand or collapse the island |

## The versioning rules

| Change | Version bump |
|---|---|
| A new message | Minor. 1.3 → 1.4 |
| A new optional field | Minor |
| A new scope | Minor |
| A removed message | Major |
| A changed field type | Major |
| A changed meaning | Major |

**A major bump means the old client is refused with `UpgradeRequired`, not silently broken.**

## What is deliberately not in the protocol

| Not included | Why |
|---|---|
| Drawing commands | The compositor and the shell are separate processes with separate GPUs. The socket carries state, not pixels. Pixels go through a buffer handle. |
| File contents | Too big for a control socket, and a security risk. Files go through the portal. |
| A general RPC | Every message is a known type with a known meaning. |
| Compression | The volume is hundreds of messages a second, not millions. JSON is readable and fast enough. The hot path is binary. |

## The tests that must exist

| Test | What it checks |
|---|---|
| `every_kind_has_a_unique_id` | No two messages share a number |
| `kind_ids_never_reused` | The frozen list matches a checked-in file |
| `handshake_rejects_future_version` | A version 2 client gets `UpgradeRequired` |
| `handshake_accepts_minor_versions` | A version 1.0 client works with a 1.4 daemon |
| `binary_window_state_roundtrip` | Encode then decode gives the same windows |
| `binary_window_state_is_fixed_size` | The message does not allocate |
| `unknown_action_is_ignored` | An unknown action does not error |
| `sandboxed_denied_settings_write` | A sandboxed client cannot write settings |
| `denied_scope_is_reported` | The `Welcome` lists the denied scopes |
| `frame_over_max_is_rejected` | A frame over 8 MiB closes the connection |

## Next

- [10 Build order](10%20Build%20order.md)
- [How Aster is built](../02-Architecture/How%20Aster%20is%20built.md)
