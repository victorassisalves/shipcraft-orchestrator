# Architecture

The blueprint is `architecture/blueprint.toml`. The tests in `crates/shipmaster-arch` read it, every crate manifest and the crates' sources, and CI fails when they disagree. This page explains it.

## Layers

| Layer | Crates | May depend on | Holds |
|---|---|---|---|
| core | `shipmaster-core` | nothing | Item state machine, scheduler, ports (traits) and the command interface |
| adapters | `shipmaster-adapter-<port or tool>` | core, support | The implementation of one outside system's ports (ADR-004) |
| app | `shipmaster-app` | core, adapters, support | The JSON documents the entry points print and the composition they share (ADR-012, item 080), the safety rules (item 093), the read use cases and the `shipmaster-report` document (item 094), the `shipmaster run` use case and its run state (item 095), which applies the write run's safety checks and holds its item lock (item 100), and the `shipmaster queue` use case and the re-exports of the core names the entry points use (item 097) |
| entry | `shipmaster-cli`; the board and the MCP server are not built | app, support | Translation from an outside request to a use case of `shipmaster-app` |
| support | `shipmaster-platform` | nothing | Every OS-specific operation, behind `cfg` (ADR-011, items 077 and 091), and the portable command runner for git, gh and shipcraft (item 078), and the run's cancel token (item 081) |
| tooling | `shipmaster-arch` | nothing | Build and test helpers |

Dependencies point inward: entry knows the application layer, which knows the core and the adapters; adapters know the core; the core knows none of them.

## Ports

The core reaches the outside world only through ports: version control and hosting, Shipcraft, agent runner, CI, notifications, store, clock and item source. A port is added to the core when the first behavior needs it, not before.

## Rules

- The core has no crates.io dependency unless the blueprint's `external` list names it.
- Every crate is in exactly one layer. A new crate is added to the blueprint in the PR that creates it.
- A crate uses a crate of its own layer only when its layer lists itself in `may_depend_on`. No layer does, so no adapter depends on another adapter (item 074, ADR-011, the ADR-004 amendment).
- The core's sources use no `std::env`, `std::fs`, `std::io`, `std::net`, `std::os`, `std::process` or `std::thread`, no `std::time::Instant` or `std::time::SystemTime`, and no print macro or `dbg!`: the core reaches the outside only through ports (item 074, ADR-012, the ADR-004 amendment).
- OS-specific code (`std::os`, `libc`, paths under `/bin` and `/tmp`) lives only in the support layer, behind `cfg(unix)` and `cfg(not(unix))`; `shipmaster-cli`'s signal watch is the one `cfg(unix)` outside it until ADR-011's stage 2 (items 077 and 091, ADR-011).
- No crate ends the process: `process::exit`, `process::abort`, `libc::exit` and `libc::_exit` appear in no crate outside the tooling layer, and `main` returns every exit code; `shipmaster queue`'s second signal ends the process from the signal handler, set up by `main` (item 081, ADR-012).
- Tests live in each crate's `tests/` folder, never in `src/`, where the Shipcraft lock would not see them (item 074, the ADR-004 amendment).
- Product code does not unwrap, expect or panic: each crate root of the blueprint (the product crates and `shipmaster-arch`) forbids clippy's `unwrap_used`, `expect_used`, `panic`, `unreachable`, `todo` and `unimplemented`, GitHub's lint job runs clippy, and `shipmaster-arch` checks that every crate root holds the block (items 075 and 084, spec-06 point 1). Tests may panic.
- The core joins path parts with `/` through `shipmaster_core::paths::join`, never `Path::join`, `PathBuf::push` or `with_file_name`, so the path text it builds is the same on every OS; text it receives keeps its separators. No scan checks this rule: the Windows CI job runs the core's tests (item 083, ADR-011), so it catches only the paths a core test compares.
- An entry point adds no behavior. If two entry points would need the same logic, it belongs in the core, or in `shipmaster-app` once it exists (ADR-012). An entry point depends on `shipmaster-app` and the support layer only, and its tests reach the core and the adapters as dev-dependencies (item 097); `shipmaster-arch` checks it. `shipmaster-app` hands an entry point no adapter item and no core name beyond its seven re-exports, and an entry crate depends on no workspace crate but `shipmaster-app` and `shipmaster-platform` (item 099).
- Sessions the pipeline starts never receive the control interface (command line with write commands, MCP server); enforced for the agent sessions by the agent adapter's argv since item 044.
- State changes only on a durable fact. An agent's message is not a fact.

## Changing the blueprint

A change to `architecture/blueprint.toml` is an architecture decision. The PR says which decision record covers it. Decision records are in `docs/adr/`; the planning tool is their source of truth (`docs/README.md`).
