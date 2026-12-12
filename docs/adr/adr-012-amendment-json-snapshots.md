# ADR-012 amendment: the snapshot of the five JSON documents comes before orq-app

Date: 2026-12-12. Status: approved by the owner on 2026-12-12 (the architecture plan, delegated to the orchestrating session).

Implementation at main: implemented by item 085.

## Change to the Decision section

The Decision item "The JSON v1 documents only gain keys" ends with "a snapshot test of the three documents guards this when they move", and the amendment `adr-012-amendment-json-errors.md` says item 080's snapshot test covers five documents. Both are replaced by the items below. Every other item of the Decision and of that amendment stays as it is.

- Item 085 adds the snapshot test before item 080. `crates/orq-cli/tests/json_snapshots.rs` runs the `orq` binary on fixed inputs and compares what it prints for `orq-status`, `orq-pending`, `orq-report`, `orq-error` and `orq-answer` v1 with the golden files in `crates/orq-cli/tests/fixtures/json-v1/`, byte for byte.
- Item 080 moves the builders into `orq-app` with that test passing and the golden files unchanged. It writes no snapshot test of its own.
- An item that adds a key to a v1 document, or changes a value one prints (a text or a wording), edits the golden file in its RED. No item renames or removes a key or changes its type.

## Why

The desktop app reads the five documents now, before item 080 exists. A test that runs the binary does not depend on where the builders live, so the same test guards the move.
