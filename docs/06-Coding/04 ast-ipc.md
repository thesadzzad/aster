# 04 — `ast-ipc`

**The socket. How the parts of the desktop talk to each other.**

**Depends on:** `ast-core`, `serde`, `serde_json`, `smallvec`
**Used by:** `ast-wm`, `ast-settings`, `ast-notify`, `ast-clipboard`, `ast-portal`, `ast-shell`, `ast-greeter`, `astd`
**Contains `unsafe`:** no

## Files

| File | What lives there |
|---|---|
| `src/lib.rs` | Module declarations, re-exports |
| `src/frame.rs` | The wire framing: length, kind, payload |
| `src/codec.rs` | The two codecs: JSON and binary |
| `src/client.rs` | The client half |
| `src/server.rs` | The server half |
| `src/handshake.rs` | Hello and Welcome |
| `src/scope.rs` | The permission check |

## The wire format

```
┌────────────┬──────────────┬──────────────────┐
│ u32 length │ u16 kind     │  payload         │
└────────────┴──────────────┴──────────────────┘
   little        little          depends
   endian        endian         on the kind
```

- `length` covers the kind and the payload. Maximum 8 MiB.
- `kind` is the number from `MessageKind::id`. Frozen forever.
- The payload is JSON for control messages, and a fixed-size binary struct for hot-path messages.

## Public API

### `frame.rs`

```rust
pub const MAX_FRAME: usize = 8 * 1024 * 1024;

/// One message on the wire.
pub struct Frame {
    pub kind: u16,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn encode(&self) -> Vec<u8>;
    /// Read one frame from a reader. Returns None on a clean end of stream.
    pub fn decode(reader: &mut impl Read) -> Result<Option<Frame>, IpcError>;
}
```

**Internal notes:**
- The length is read first, then exactly that many bytes are read. A partial read is not an error; it loops.
- A frame longer than `MAX_FRAME` is a protocol violation: the connection is closed and logged.

### `codec.rs`

```rust
/// Turns a message into bytes and back.
pub trait Codec {
    fn encode(&self, message: &Message) -> Result<Vec<u8>, IpcError>;
    fn decode(&self, bytes: &[u8]) -> Result<Message, IpcError>;
}

/// JSON. Used for control messages. Readable when debugging.
pub struct JsonCodec;

/// A fixed-size binary struct. Used for hot-path messages.
pub struct BinaryCodec;

impl Codec for JsonCodec {
    fn encode(&self, message: &Message) -> Result<Vec<u8>, IpcError>;
    fn decode(&self, bytes: &[u8]) -> Result<Message, IpcError>;
}
```

**Internal notes:**
- The choice is made by `MessageKind::is_hot_path()`, not by the caller. One place decides.
- Binary messages are `#[repr(C)]` structs written straight into a byte buffer. `bytemuck` for the cast.
- Hot-path messages never allocate a `String`. The window id, the rect, and the flags are plain integers.

### `client.rs`

```rust
pub struct Client {
    socket: UnixStream,
    granted: HashSet<Scope>,
    version: u16,
}

impl Client {
    /// Connect to the daemon's socket.
    pub async fn connect(path: &Path) -> Result<Client, IpcError>;

    /// Do the handshake. Must be called before anything else.
    pub async fn handshake(&mut self, name: &str, wants: &[Scope]) -> Result<Handshake, IpcError>;

    /// Send a message.
    pub async fn send(&mut self, message: &Message) -> Result<(), IpcError>;

    /// Receive a message.
    pub async fn recv(&mut self) -> Result<Message, IpcError>;

    /// Whether we were granted a scope.
    pub fn can(&self, scope: Scope) -> bool;

    /// A request that expects one reply. Correlates by id.
    pub async fn request(&mut self, message: &Message) -> Result<Message, IpcError>;
}
```

### `server.rs`

```rust
pub struct Server {
    listener: UnixListener,
    clients: HashMap<ClientId, ClientHandle>,
}

impl Server {
    pub async fn bind(path: &Path) -> Result<Server, IpcError>;

    /// Accept one client and do the handshake.
    pub async fn accept(&mut self) -> Result<ClientHandle, IpcError>;

    /// Broadcast to every client holding this scope.
    pub fn broadcast(&mut self, message: &Message, scope: Scope);
}
```

**Internal notes:**
- The socket lives at `$XDG_RUNTIME_DIR/aster/aster.sock`. The directory is created with mode 0700.
- The socket file is removed on shutdown.
- **One task per client.** A slow client cannot block the others.

### `handshake.rs`

```rust
pub struct Handshake {
    pub version: u16,
    pub granted: Vec<Scope>,
    pub denied: Vec<Scope>,
    pub features: Vec<String>,
}

/// The protocol version this build speaks.
pub const PROTOCOL_VERSION: u16 = 1;

/// The oldest version this build can still talk to.
pub const MIN_PROTOCOL_VERSION: u16 = 1;

pub fn check_version(client_version: u16) -> Result<(), IpcError>;
```

**Internal notes:**
- A major version mismatch returns `UpgradeRequired { min_version }` and closes the connection. **Never a panic.**
- A minor version difference is fine. Minor versions only ever add messages.
- `features` lets a client ask "do you support the animation timeline?" before using it.

### `scope.rs`

```rust
/// Decides what a client may do.
pub trait ScopePolicy {
    fn grant(&self, client: &ClientIdentity, wants: &[Scope]) -> Vec<Scope>;
}

/// The default policy. Sandboxed clients get a reduced set.
pub struct DefaultPolicy;

impl DefaultPolicy {
    /// Sandboxed clients cannot write settings or read the full clipboard.
    pub fn scopes_for_sandboxed(&self, wants: &[Scope]) -> Vec<Scope>;
}
```

**Internal notes:**
- A scope that is not granted produces a `Denied` list, not silence. The client knows.
- Sandboxed clients (Flatpak) are identified by their D-Bus name.

## Errors

```rust
#[derive(Debug, thiserror::Error)]
pub enum IpcError {
    #[error("socket error: {0}")]
    Socket(#[from] std::io::Error),
    #[error("protocol violation: {0}")]
    Protocol(&'static str),
    #[error("frame too large: {0}")]
    TooLarge(usize),
    #[error("version {client} is too new; this build speaks up to {max}")]
    VersionTooNew { client: u16, max: u16 },
    #[error("version {client} is too old; this build needs at least {min}")]
    VersionTooOld { client: u16, min: u16 },
    #[error("scope not granted: {0:?}")]
    Denied(Scope),
    #[error("connection closed")]
    Closed,
}
```

## The tests that must exist

| Test | What it checks |
|---|---|
| `frame_roundtrip` | Encode then decode gives the same message |
| `frame_rejects_oversize` | A frame over 8 MiB is rejected |
| `frame_partial_read` | A frame split across reads still decodes |
| `handshake_grants_requested` | A client that asks for notify gets notify |
| `handshake_denies_unknown` | An unknown scope is denied, not ignored |
| `version_too_new_is_clean` | A future version gets UpgradeRequired, not a panic |
| `sandboxed_cannot_write_settings` | A sandboxed client is denied `SettingsWrite` |
| `hot_path_uses_binary` | A `WindowState` message encodes to binary, not JSON |
| `binary_message_does_not_allocate` | Encoding a window update allocates nothing on the heap |

## Next

- [09 Wire protocol](09%20Wire%20protocol.md) — every message and field
- [05 ast-wm and ast-compositor](05%20ast-wm%20and%20ast-compositor.md)
