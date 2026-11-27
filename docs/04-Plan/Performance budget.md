# Performance budget

Every number here is **checked automatically**. If a change makes things slower, the build fails and someone has to look at why.

## The two lists

**What we measure (our fault, our budget):**

| Measurement | Budget | When |
|---|---|---|
| Loader + kernel + userspace boot | **under 6.5s** | nightly |
| Login screen visible | under 3.0s | nightly |
| Login accepted → desktop usable | under 1.2s | nightly |
| Shell memory | under 120 MB | every build |
| Shell memory after 72 hours | **flat** (under 1 MB per hour of growth) | nightly |
| Compositor memory (idle) | under 60 MB | every build |
| Compositor CPU (idle) | under 0.3% | every build |
| `astd` memory | under 15 MB | every build |
| Frame time, 4 windows at 144Hz | under 4.0 ms | every build |
| Frame time, fullscreen video | under 1.0 ms | every build |
| Frames that miss the budget in 60s | under 0.1% | every build |
| Mouse to pixels (compositor) | under 4 ms | every build |
| Island expand / collapse | under 16 ms, no dropped frames | every build |
| Menu bar open | under 16 ms | every build |
| Shell cold start to visible | under 120 ms | every build |
| Whole desktop, idle | under 2.0 GB | nightly |
| Installed packages | 450 or fewer | nightly |

**What we cannot control:**

| Measurement | Current | Note |
|---|---|---|
| Firmware time | 7.7s | The computer's own boot ROM. Same on every Linux. |

We report this separately. Pretending our 6.5 seconds includes firmware would be a lie — the real total on this machine would be about **14 seconds**, down from 24.

## The frame budget

At 144Hz, a frame has 4 milliseconds. Here is where they go:

| Step | Budget |
|---|---|
| Read input, pass it on | 0.3 ms |
| Update state, lay out what changed | 0.2 ms |
| Work out what to redraw | 0.1 ms |
| Build the list of shapes | 0.3 ms |
| **GPU: shapes and text** | 0.4 ms |
| **GPU: blur** | 0.5 ms |
| **GPU: composite to screen** | 1.0 ms |
| Wait for the refresh | the rest |

**Our CPU work must stay under 1 ms.** Blur is the line item that breaks it if we are careless.

## The benchmarks

Every budget needs a way to check it. These live in `tools/ast-bench`.

| Benchmark | What it does | Fails if |
|---|---|---|
| `boot-total` | Boots a virtual machine 10 times, takes the middle result | over 6.5s |
| `boot-to-greeter` | Times when the login screen's first frame lands | over 3.0s |
| `greeter-to-desktop` | Times from pressing Enter to a usable desktop | over 1.2s |
| `boot-userspace` | Dumps the ten slowest services | `ldconfig` over 100ms |
| `shell-rss` | Samples memory after 5 minutes idle | over 120 MB |
| `shell-soak` | Runs 72 hours, samples memory hourly | grows over 1 MB/hour |
| `frame-time` | Captures 60 seconds of frame times | 99th percentile over 4ms |
| `island-morph` | Records every frame of the island animation | any frame over 16ms |
| `cold-start` | Times from starting the shell to the first pixel | over 120 ms |
| `render-pass` | GPU timing for shapes, text, and blur separately | blur over 0.8ms, or total over 1ms |
| `draw-calls` | Counts draw calls per panel | over 8 for a full menu bar |
| `gpu-backend` | Checks we picked Vulkan, not the slow path | wrong adapter |
| **`no-software-fallback`** | Runs the shell with software rendering forced on | **the shell starts** |
| `layout` | Micro-benchmark of the window layout maths | 5% slower than last time |
| `animation` | Micro-benchmark of the spring maths | 5% slower |
| `ipc` | Sends 100,000 messages, measures encode and decode | 5% slower |
| `pkg-manifest` | Counts the packages in the image | over 450 |

**Every pull request** runs: `layout`, `animation`, `ipc`, `cold-start`, `shell-rss`, `frame-time`, `render-pass`, `no-software-fallback`.

**Every night** runs: `boot-total`, `boot-to-greeter`, `shell-soak`, `pkg-manifest`, `gpu-backend`.

## Why a 5% rule

A performance drop is a bug, not a note. Same as a failing test.

But 5% is not a magic number — it is chosen so that normal noise does not fail the build, while real regressions do. Anything bigger needs someone to say why.

## Next

- [Risks](Risks.md)
- [Rendering](../02-Architecture/Rendering.md)
