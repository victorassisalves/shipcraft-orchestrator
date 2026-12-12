# ADR-004 amendment: what orq-arch checks

Date: 2026-12-11. Status: approved by the owner on 2026-12-11 (the architecture plan, delegated to the orchestrating session).

Implementation at main: implemented by item 074.

## Change to the Decision section

Add the items below. Every other item of the Decision stays as it is.

- A crate uses a crate of its own layer only when that layer lists itself in its `may_depend_on` in `architecture/blueprint.toml`. No layer does today, so adapters never use other adapters, and code two adapters share goes to a layer of its own (ADR-011's support layer).
- The core reaches the outside only through ports. Its sources name none of `std::env`, `std::fs`, `std::io`, `std::net`, `std::os`, `std::process`, `std::thread`, `std::time::Instant` and `std::time::SystemTime`, and use none of the macros `dbg!`, `eprint!`, `eprintln!`, `print!` and `println!`. Values such as `std::time::Duration` and `std::path` stay allowed.
- Tests live in each crate's `tests/` folder, never in `src/`, outside the tooling layer. Shipcraft's lock sees only `crates/*/tests/**`, so a test in `src/` would run in the suite without being locked.
- `orq-arch` checks all three, in the suite and in the commit hook (item 074).

## Why

ADR-004 maps the architecture once and asks that it be followed without drift. The blueprint already holds the dependencies between layers and the core's external crates. Three rules lived only in review: dependencies inside a layer, what the core's code may reach, and where tests live. The architecture review of 0.39.0 found the first one open (`crates/orq-arch/tests/blueprint.rs` accepted a crate of the same layer). ADR-011 and ADR-012 rely on all three: the support layer exists because adapters must not share code by depending on each other, and `orq-app` needs a core that does no input or output.

## Limits

- The core check is a text scan of the sources, not a type check. A file system call reached only through a method on `Path` (such as `exists`) names no refused module and passes. Item 074 lists these limits.
- The layer names `core` and `tooling` are written in the check's code, not marked in the blueprint.
