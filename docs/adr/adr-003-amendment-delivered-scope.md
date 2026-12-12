# ADR-003 amendment: what orq reads of Shipcraft outside its command line

Date: 2026-12-11. Status: records behavior already delivered by item 015; approved by the owner on 2026-12-12, as written (the owner delegated the open decisions; relayed by the planning session). It covers the reads of `runs.jsonl` and `ci.log`, with the exit condition kept: orq moves to Shipcraft commands once they exist. The other direct reads (locks, briefs, `green_start`) and the change in how cited refusals are shown are left to a later amendment.

Implementation at main: implemented by item 015.

## Change to the Decision section

Replace the item "The orchestrator talks to Shipcraft only through its command line." with the items below. Every other item of the Decision stays as it is.

- The orchestrator talks to Shipcraft through its command line.
- One exception exists, for fix rounds (item 015). Until Shipcraft shows a CI result and its test-glob matching through its command line, the Shipcraft adapter uses two of Shipcraft's private files and re-implements one of its rules:
  - It reads and parses `<common dir>/shipcraft/runs.jsonl`, Shipcraft's run record. It takes the last row with layer `ci` on the item's branch (`crates/orq-adapter-shipcraft/src/lib.rs:558`, `:576`). That row is the record only when its `commit` is the judged head, its `result` is not `passed` and its `at` is a number (`crates/orq-adapter-shipcraft/src/lib.rs:582-591`).
  - It checks that `<git dir>/shipcraft/output/ci.log` is a file and that its modification time is at most the row's `at` plus 2 seconds (`crates/orq-adapter-shipcraft/src/lib.rs:599`, `:608`). It never reads the log's bytes. The fix session gets the log's path (item 015 choice 5).
  - `protected` reads `test_globs`, `test_command` and `check` from `.shipcraft.toml` and matches the globs itself (`crates/orq-adapter-shipcraft/src/lib.rs:624`, `:631`; item 015 choice 8).
- `runs.jsonl` is in the common git dir, which every worktree shares. The adapter looks for `ci.log` in the git dir of the item's checkout (`crates/orq-core/src/pr/journaled/resumable/fixes.rs:143`).
- The reading is read-only and stays in the Shipcraft adapter, behind the core port `ShipcraftFix` (`crates/orq-core/src/fix.rs:70`). The core parses no Shipcraft file.
- When Shipcraft shows these through its command line, the adapter switches to it, and this exception ends. The port does not change.

Code references are as of commit f1e1664.

## Why

A fix round needs the failing case names and the CI log of the judged head. Shipcraft writes both, but its command line shows no CI result today (item 015 choice 5). `shipcraft pr` cuts its CI output at 4096 bytes (item 015 fact 5). Only a red suite record with failing cases opens a CI round (item 015 choice 4), so without the record a CI failure waits for a person. A fix may not change a path its `test_globs` match, nor the runner named by `test_command` or `check`, so `protected` answers which paths those are (item 015 choice 8). Item 015 names choices 5 and 8 together as this reading of ADR-003 (`docs/items/item-015-fix-sessions.md:7`). This amendment records it in the ADR.

## Also true in the code, outside this amendment

The same adapter reads other Shipcraft files directly. Each one is read-only. This amendment does not decide on them:

- `lock_files` reads a lock's JSON from `.shipcraft/locks/` (`crates/orq-adapter-shipcraft/src/lib.rs:1096`, `:1105`; item 049). This reverses item 006 choice 13, "orq parses no lock JSON, in the core or in an adapter", which read ADR-003 as forbidding it (`docs/items/item-006-run-red.md:43`).
- The briefs are read from `.shipcraft/briefs/` (`crates/orq-adapter-shipcraft/src/lib.rs:234`, `:237`).
- `draft_allowed` reads `[roles] green_start` from `.shipcraft.toml` (`crates/orq-adapter-shipcraft/src/lib.rs:1133`; item 049).

Reading roles from `.shipcraft.toml` is already in the Decision.

One delivered difference is about refusals, not reads. When a CI or review fact says no, orq's own refusal is the run's refusal, and Shipcraft's refusal is shown quoted on stdout after `orq: > `, with control characters dropped (item 009 choice 6, `docs/items/item-009-run-pr.md:57`). This narrows ADR-003's "A Shipcraft refusal is shown verbatim and stops the phase". It is left for another amendment.

## New open questions

- Which Shipcraft command will show a CI result? ADR-003's "Depends on" names issue 182 (`status --json`), but it is not known that 182 carries a CI run result.
- Can a Shipcraft command say which paths its test globs match, so `protected` stops matching them itself?
- Should the other direct reads listed above get their own amendment, or a Shipcraft command each?
