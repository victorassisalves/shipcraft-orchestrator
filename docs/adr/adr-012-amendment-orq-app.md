# ADR-012 amendment: orq-app lands in four items, with the blueprint in two steps

Date: 2026-12-12. Status: approved by the owner on 2026-12-12 (the architecture plan, delegated to the orchestrating session).

Implementation at main: partly implemented by items 080, 093 and 094; items 095 and 097 are planned.

## Change to the Decision section

These sentences are replaced by the items below:

- in the Decision, "From item 080, `orq-app` holds that state for a run and picks the interrupt refusal from it.";
- in the Decision, "`SystemClock` and `EvidenceFiles` leave `orq-cli`. Each goes to an adapter crate; item 080 names which.";
- in the Decision, "The move is planned items 079 (typed events), 080 (the crate, with the wiring, views and rules) and 081 (a cancellable run with no `process::exit` outside `main`). Each keeps the size split of the process.";
- in the Blueprint change, the item "The layer `entry` changes from `may_depend_on = ["core", "adapters"]` to `may_depend_on = ["app"]` plus ADR-011's support layer …", as to when it is done, and its sentence "`orq-app` re-exports the core types an entry point names, such as `Refusal`.", as to which item adds them;
- in `adr-012-amendment-json-errors.md`, "Item 080 moves `refuse`, the usage document and the two document builders into `orq-app` without changing their output, and re-exports what the entry points need.";
- in `adr-012-amendment-json-snapshots.md`, "Item 080 moves the builders into `orq-app` with that test passing and the golden files unchanged.", as to which item moves which builder.

Every other item of the Decision, of its Blueprint change and of the two earlier amendments stays as it is.

- The move is items 079 (typed events), 080, 093, 094 and 095, then 081. Each keeps the size split of the process. Item 080 creates the crate and the `app` layer, and moves the `orq-status`, `orq-pending`, `orq-error` and `orq-answer` documents and the pending evidence reader. Item 093 makes the refusal code an enum that `Refusal` holds, with `why` and `next` held as fields, and moves the safety rules. Item 094 moves the read use cases (status, pending, answer, report) and the `orq-report` document. Item 095 moves the `run` and `queue` use cases and their wiring, and gives the signal watcher a run handle.
- The run state of item 079 moves to `orq-app` in item 095, not 080: from item 095, `orq-app` holds that state for a run and picks the interrupt refusal from it. What item 079 hands to "item 080" goes with it to item 095: the choice of the interrupt refusal (item 079, choice 7), keeping the `&str` `run` beside `run_events` when `Checkout` moves (its L7), and the rule "no run-state statics, no progress-line parsing" carried to the `app` layer or to `orq-arch` (its L8).
- Item 080 moves the builders of the `orq-status`, `orq-pending`, `orq-error` and `orq-answer` documents; item 094 moves the `orq-report` builder. Both move them with item 085's snapshot test passing and the golden files unchanged.
- The filter that drops answers dated after the clock goes with the read use cases in item 094, which read the answers, not with the safety rules of item 093.
- The blueprint changes in two steps. Item 080 adds the `app` layer as the Blueprint change says and adds `app` to `entry`'s `may_depend_on`, which keeps `core`, `adapters` and `support`. Item 095 leaves `entry` with `app` and `support` only, adds the re-exports, and moves `orq-cli`'s uses of the core and the adapters in its tests to dev-dependencies.
- `EvidenceFiles` goes to `orq-app`, not to an adapter crate: it composes the git and item file adapters, and no adapter uses another (item 074). `SystemClock` goes to `orq-adapter-journal`, which already held the same clock in private.
- `refuse` and the usage error keep printing and choosing the exit code in the entry point; `orq-app` builds their `orq-error` document, because a use case never prints or exits. Item 095 adds the re-exports, when `entry` loses the core.

## Why

The whole move is about 2,000 product lines, about 2,900 at the 1.44 overrun the process plans for, against its 1,000-line split rule (item 080, Measured). Each part leaves the workspace working and the five v1 documents byte for byte, so the desktop app notices none of them.

## Change of 2026-12-12: item 095 splits in two

Item 095's size count before its RED came to about 750 product lines, about 1,085 at the 1.44 overrun the process plans for, over its 1,000-line split rule (item 095, Measured). So it splits by use case. Where the items above say "item 095", read:

- Item 095 moves the `run` use case and its wiring to `orq-app`, holds the run state there, picks the interrupt refusal from it through a run handle the signal watcher calls, and takes what item 079 handed on (its choice 7, L7 and L8).
- Item 097 moves the `queue` use case and its wiring, adds the re-exports of the core types the entry points name (the sentence of the item above that begins "The blueprint changes in two steps.", "Item 095 leaves `entry` with `app` and `support` only, adds the re-exports, …", and of the last, "Item 095 adds the re-exports, when `entry` loses the core.", now read item 097), leaves `entry` with `app` and `support` only, moves `orq-cli`'s uses of the core and the adapters in its tests to dev-dependencies, and moves the entry's source guards to `orq-arch` or drops them as redundant once the blueprint holds `entry` to `app` and `support`. `SignalStop` and the queue's signal flags stay in the entry point, as the Decision says.
- The move is items 079, 080, 093, 094, 095 and 097, then 081.
