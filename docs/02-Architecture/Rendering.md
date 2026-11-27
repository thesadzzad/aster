# Rendering

**The rule: the GPU draws everything. There is no software drawing path, and no quiet fallback to one.**

## Why this rule exists

This is not a preference. COSMIC 1.0 shipped its launcher with software rendering, and the result was:

- Scrolling at about **1 frame per second**
- Typing getting **worse the longer you typed**

They fixed it in 1.10 by turning on GPU rendering. We are starting the other way round: GPU-only from day one.

If the GPU path cannot start, Aster's shell **refuses to start and tells you why**. It never limps along at 1fps pretending to work. CI enforces this: a test runs the shell with software rendering forced on and **fails if it starts anyway**.

## What "modern GPU renderer" means here

| Thing | Our choice |
|---|---|
| Graphics API | **wgpu** (the WebGPU API in Rust). Current stable: 30.x |
| Backend order | **Vulkan first** → **OpenGL ES second** → refuse to start |
| Drawing model | A retained scene graph — we remember what is on screen and only redraw what changed |
| Between shell and compositor | **GPU buffers passed by handle** (`linux-dmabuf`), never copied |
| Text | Shaped once, then drawn as **one batch** of glyph quads |
| Materials (blur, translucency) | Real GPU effects, not fake transparency |
| Timing | Explicit GPU fences, so nothing ever waits on the CPU unnecessarily |

## The one wrinkle: two GPU contexts

There is no production Vulkan backend for Smithay yet — the request is open since 2023 and the proposal was closed in October 2026. COSMIC's own tracker lists "Vulkan renderer" as a future release item.

So today:

| Part | Renderer | Why |
|---|---|---|
| **ast-shell** (menu bar, dock, island) | **wgpu, Vulkan first** | our code — we choose |
| **ast-compositor** (your windows) | Smithay's **OpenGL ES** | that is what exists today, and what niri and COSMIC both ship |

Two contexts is fine. They hand each other **file handles to GPU memory**, not copies of it. The pixels never travel through the CPU.

And when Smithay's Vulkan backend lands, the swap is small: the seam is a buffer handle, not a shared graphics context. We designed for it on purpose.

```mermaid
flowchart LR
    subgraph SHELL["ast-shell (wgpu, Vulkan)"]
        SCENE["scene graph"]
        DRAW["draw pass"]
        ATL["glyph atlas"]
        BLUR["blur pass"]
    end

    subgraph GPU["GPU memory"]
        BUF["buffer handle"]
    end

    subgraph COMP["ast-compositor (Smithay, GLES)"]
        IMPORT["import handle<br/>(no copy)"]
        COMP2["composite"]
        SCAN["direct scanout<br/>for fullscreen video"]
    end

    OUT["screen"]

    SCENE --> DRAW
    ATL --> DRAW
    DRAW --> BLUR
    BLUR --> BUF
    BUF -->|handle only| IMPORT
    IMPORT --> COMP2
    COMP2 --> OUT
    COMP2 -.->|single fullscreen window| SCAN
    SCAN --> OUT
```

## How one frame gets drawn

```mermaid
flowchart TD
    A["mouse / keyboard"] --> B["ast-core<br/>pure state update"]
    B --> C["damage tracking<br/>what changed?"]
    C --> D["layout<br/>only for changed parts"]
    D --> E["paint<br/>build the list of shapes"]
    E --> F["shape pass<br/>one batched draw"]
    E --> G["text pass<br/>one batched draw"]
    F --> H["blur pass<br/>small resolution, scaled up"]
    G --> I["merge"]
    H --> I
    I --> J["export as a GPU buffer"]
    J --> K["compositor draws it"]
```

Six rules that keep it fast:

1. **The CPU decides *what*; the GPU decides *how*.** No pixel-by-pixel work on the CPU.
2. **One draw call per kind of thing.** All the rectangles in a panel go in one batch. All the letters go in another. A full menu bar is under 8 draw calls, not hundreds.
3. **Blur is computed at low resolution.** Blur is the most expensive thing we draw. Doing it at quarter size and scaling up looks the same and costs a fraction.
4. **Animations run on the GPU.** The island expanding, the dock magnifying, menus sliding — these change numbers, not shapes. The GPU reads the numbers and moves the geometry. The CPU does not rebuild anything.
5. **Only the changed area is redrawn.** The island expanding touches the island's rectangle and nothing else.
6. **Text is shaped once and cached.** Shaping text is the classic 2–8ms stall. We cache the result, so the second time we draw a string it is a copy.

## The frame budget

At 144Hz, a frame has **4 milliseconds**. Here is where they go:

| Step | Budget |
|---|---|
| Read input and pass it on | 0.3 ms |
| Update state and lay out (only what changed) | 0.2 ms |
| Work out what needs redrawing | 0.1 ms |
| Build the list of shapes | 0.3 ms |
| **GPU: shapes and text** | 0.4 ms |
| **GPU: blur** | 0.5 ms |
| **GPU: composite to the screen** | 1.0 ms |
| Wait for the screen's refresh | the rest |

**Our own CPU work must stay under 1ms.** Blur is the line item that breaks it if we are careless, which is why it has its own low-resolution pass and its own budget.

## When things get tight

When the GPU or the system is under pressure, we make things **look plainer, not slower**. A late frame is the worst outcome.

1. **Everything on** — blur, shadows, translucency, all animation.
2. **No blur** — a solid translucent background instead. Triggered by the GPU running over budget or memory pressure.
3. **Flat** — no shadows, no translucency, no idle animation.
4. **Idle at 30Hz** — when nothing is moving and nothing is being touched, the shell updates half as often. The compositor keeps full speed.

**The island animation and window animations are never dropped.** They are the product. Only decoration degrades.

## How you build UI on top of this

Building a screen should feel easy, or nobody will build the screens.

**Three ways, best first:**

1. **A Rust builder.** `Button::new("Open").on_click(...)`. Ordinary Rust code — the compiler catches your mistakes and your editor can rename things.
2. **A small macro.** `ui! { column { text("Settings"); row { … } } }` — reads like the finished screen.
3. **`ast-sketch` — draw it, get the code.** A live canvas where you drag out a shape and it writes the WGSL shader and the Rust that draws it. This is how the island's shape, the logo, and the login screen's blur mask get made — visually, then converted to real code.

**The fast iteration loop:**

| You change | What happens |
|---|---|
| A shader | It reloads in **under 100ms**, keeping its state |
| A color or spacing value | The screen repaints instantly, no restart |
| Rust UI code | Only that one panel restarts, not the whole desktop |

**A frame debugger.** `ast-shell --gpu-debug` shows draw calls per panel, GPU time per pass, memory use, and a picture of the blur chain. GPU work is invisible without it, and a 4ms budget means nothing without it.

## Next

- [The desktop shell](../03-UI/The%20desktop%20shell.md)
- [Performance budget](../04-Plan/Performance%20budget.md)
