<!-- prowl-agent -->
## Prowl project context

This repo has a Prowl index of its files, symbols, and how they connect. For any
semantic or structural question -- where code is, what it does, who calls it, or
what a change touches -- **run the read-only prowl CLI first**; do not grep or
read whole files just to locate things. Prowl reindexes what changed before each
query, so answers stay current and are cited to file:line, returned in one call
instead of a grep hit list you then open files to disambiguate.

| Question | First command |
|---|---|
| Map the repository | `prowl overview` |
| Locate a feature or concept | `prowl search "<question>"` |
| Locate a named symbol | `prowl find <name>` |
| Read one symbol's source | `prowl def <name-or-id>` |
| Inspect a file's structure | `prowl outline <path>` |
| Trace who uses a symbol | `prowl references <name-or-id>` |
| Size a change's blast radius | `prowl impact <path>` |
| Inspect uncommitted work | `prowl wip` / `prowl changed` |
| Read a located line range | `prowl peek <file:start-end>` |

Keep grep for exact literal or regex text and glob for filename patterns. CLI
output is token-lean TOON by default; add --format human|toon|json|markdown. If
your harness also wires Prowl as an MCP server, the same index is reachable
there; the CLI needs no server and is the first choice.
<!-- /prowl-agent -->

<!-- prowl-agent:map -->
## Prowl project map

Auto-generated from the Prowl index, refreshed on each `overview`/`init`. Prefer retrieving from Prowl (and reading the cited files) over grepping or relying on training memory; this is the current shape of the repo.

- size: 92 files, 1146 symbols, 146 edges (resolved 72, external deps 72, unresolved 2)
- languages: markdown:46 rust:32 toml:7 json:3 python:2 javascript:1 yaml:1
- subsystems: crates/ast-core(22,rust) · crates/ast-render(6,rust) · tools/ast-bench(2,rust)
- entrypoints: crates/ast-core/src/lib.rs · tools/ast-bench/benches/layout.rs · crates/ast-render/src/lib.rs · tools/ast-bench/benches/animation.rs · tools/ast-spike/src/main.rs
- central files (most depended-on): crates/ast-core/src/ids.rs · crates/ast-core/src/geometry.rs · crates/ast-core/src/anim/curve.rs · crates/ast-core/src/settings/value.rs · crates/ast-core/src/anim/spring.rs
- read these guides first: README.md · docs/02-Architecture/Boot chain.md · docs/02-Architecture/Crate map.md · docs/02-Architecture/How Aster is built.md · docs/02-Architecture/Rendering.md · docs/06-Coding/00 Overview.md

Depth on demand: `prowl find|def|outline|references <name>`, `search <text>`, `context search "<question>"`, `sketch <ui>`.
<!-- /prowl-agent:map -->
