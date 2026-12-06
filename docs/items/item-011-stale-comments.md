# Item 011: Fix two stale code comments left by items 009 and 010 (0.1 Pilot)

Lane: mechanical

The first item delivered through `orq run` on this repository (the dogfood run). It changes comments only, so no behavior changes.

## Change

1. In `crates/orq-cli/src/main.rs`, the doc comment on `SESSION_TIMEOUT` says `How long each session (the RED, then the GREEN) may run in 0.1.` Since item 010 a mechanical item runs one green session and no RED. Make it: `How long each agent session (the RED, the GREEN, or a mechanical item's one session) may run in 0.1.`
2. In `crates/orq-core/src/lib.rs`, inside `checkout()`, the comment `// 4 to 10. The checkout, read before any change.` names steps the function no longer holds: since item 010, `checkout()` holds item 006's steps 3 to 9. Make it: `// Item 006's steps 3 to 9. The checkout, read before any change.`

Nothing else changes. `cargo fmt --check` and the tests the change affects must pass.
