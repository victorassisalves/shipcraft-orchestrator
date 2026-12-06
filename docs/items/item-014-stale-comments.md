# Item 014: Fix two stale doc comments left by items 012 and 013 (0.1 Pilot)

Lane: mechanical

A dogfood run of `orq run` on this repository, the first since the journal and resume landed. It changes comments only, so no behavior changes.

## Change

1. In `crates/orq-adapter-git/src/lib.rs`, the module doc says the adapter is `behind the core's `VcsRead`, `VcsWrite` and `VcsHistory` ports (ADR-004)`. Since item 012, `GitCli` also implements `VcsDirs`. Make the first two lines say: `behind the core's `VcsRead`, `VcsWrite`, `VcsHistory` and `VcsDirs` ports (ADR-004).` Rewrap the comment so no line passes 100 characters.
2. In `crates/orq-core/src/lib.rs`, the doc comment on `SessionEnd::new` says `No final message, no error, zero tokens, no cost.` Since item 012, `SessionEnd` also carries a session id, which `new` leaves out. Make it: `No final message, no error, no session id, zero tokens, no cost.`

Nothing else changes. `cargo fmt --check` and the tests the change affects must pass.
