# orq's v1 JSON documents (item 085)

These five files are what `orq` prints on stdout under `--json` for the fixed inputs of `crates/orq-cli/tests/json_snapshots.rs`: `orq-status`, `orq-pending`, `orq-report`, `orq-error` and `orq-answer`, each version 1. The desktop app reads these documents, so each file is a contract.

The rule (ADR-012): a v1 document only gains keys. A key is never renamed, removed or given another type, and a value keeps its meaning. Any other change is a new version of the document.

- The test compares bytes, after three replacements: `<root>` for the case's folder, `<orq>` for the path of the `orq` binary, and `<now>` for `orq answer`'s `answer.at`, which is the clock. The test checks that value before it replaces it.
- Only the RED of a behavior item edits these files, by hand, in the files of the documents that print what it changes: a key it adds, or a value it changes (a text or a wording, such as a refusal's `why` or `next`). It changes nothing else, so the lock holds the new bytes and the case fails until the GREEN. Never a rename, a removal or a type change. A GREEN, a mechanical item, and item 080 (which moves the builders to `orq-app`) never edit them. An item that changes a v1 document declares the area `json`.
- When a case fails, it writes what orq printed to `<schema>.seen.json` in the target's temporary folder and names that path. If the difference is a new key or a changed value, the change belongs to a behavior item as above. A renamed or removed key, or a key of another type, breaks v1.
- Key order and indentation are `serde_json`'s pretty form with sorted keys. A reader must not depend on them. The test does, so a change of form fails here too and is the owner's decision.

Item 117 adds five `orq-watch` v1 golden files for live, finished, dead, no-run and paged views, pinned by `watch_snapshots.rs` with fixed event times and lock holder `since`.
