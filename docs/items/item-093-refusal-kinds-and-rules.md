# Item 093: a refusal holds its code as the enum `RefusalCode` and its `why` and `next` as fields, and the safety rules of `orq run`, `orq queue` and `orq answer` move to `orq-app` (plan A2, part 2 of 4)

Lane: behavior
Area: refusal, app, cli, argv, item-files, report, pending, queue, notify, arch
Branch: item/093-refusal-kinds-and-rules

A new behavior of the core's and the application layer's interface, not a fix of shipped behavior; no command prints one byte more or less. Item 080 split ADR-012's move in four items (its choice 2); this is the second. Two changes, one per crate:
- In `orq-core`, item 082 gave a refusal a code as text (`code: &'static str` in `RefusalMeta`, `crates/orq-core/src/lib.rs:346-349` at e0e9b62) and reads its `why` and `next` back from its text each time they are asked (`Refusal::why` and `next`, `lib.rs:383-399`). The phase 1 evaluation recommended that "RefusalCode becomes an enum with why/next held as fields, not parsed back from text" (the architecture plan). This item adds `orq_core::RefusalCode`, a closed enum of the codes, which `Refusal` holds; every product site gives a kind; `why` and `next` are filled once when the refusal is built. `code()`, `with_code`, `why()`, `next()` and the `refusal_code` constants keep their signatures and values, so item 082's locked cases and the `orq-error` document do not change.
- In `orq-app`, ADR-012 puts "the safety rules that do not depend on the entry point" in the application layer: "the `ORQ_SESSION` refusals, the `--notify` and `--queue` checks, the item lock's areas" (`docs/adr/adr-012.md`, Decision). They are in `orq-cli` today (at e0e9b62): the three session checks (`crates/orq-cli/src/main.rs:766-769` and 1494-1497, `answer.rs:32-34`), `NOTIFY_NEXT`, `notify_program` and `notify_refusal` (`main.rs:490-548`), `queue_refusal` (`main.rs:561-624`), `item_lock` (`main.rs:626-665`), `card_gate_refusal` (`main.rs:667-688`) and `draft_refusal` (`main.rs:690-711`), called in a fixed order by `run` (`main.rs:764-812`). This item moves them into `orq_app::rules` with an `Environment` value that says whether the process runs inside an agent session, and `orq-cli` calls them. ADR-012's "filter that drops answers dated after the clock" goes with the status use case in item 094, which reads the answers.

Status: draft by Claude for the RED, written with item 080 at 1ce31c3 and re-anchored on 2026-12-12 at e0e9b62 (main after items 078, 079 and 080 merged; the commit after acabf44 changes only `docs/`). Its pre-RED gate ran there (Measured, facts 1 to 4): every anchor was re-read, the RED and GREEN states were built in a scratch clone, and the GREEN measured 525 product lines, 756.0 at 1.44x, so no split. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012): it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. `RefusalCode`, `Refusal::kind`, `with_kind` and `orq_app::rules` are new interface, and their cases fail against stubs (`kind()` always `Refused`, `as_str` empty, `from_name` `None`, rules that refuse nothing); two source guards fail against today's code. Not a fix.
- choice 2: the enum is added, not swapped in. Item 082's locked `crates/orq-core/tests/refusal_codes.rs` uses the `refusal_code` constants as `&str` in a list it shares with the argument keys (`refusal_codes_and_document_names_are_frozen`, lines 166-218), calls `with_code("queue_file_invalid")` with a string literal and compares `code()` with literals (lines 220-265), and `crates/orq-adapter-item-files/tests/queue_refusal_codes.rs:125` compares `code()` with a `&str`. So the constants stay `&str`, `code()` stays `-> &str` (now `self.kind().as_str()`), and `with_code(&'static str)` stays, now reading the name: a name `RefusalCode::from_name` knows sets that kind, any other name leaves the kind as it was (criterion 5). The tests call `with_code` with four names, all known, so the rule changes none of them (`grep -rn 'with_code(' crates/*/tests` at e0e9b62): `queue_file_invalid` and `git_failed` (item 082's `refusal_codes.rs:227` and 234), `command_deadline` (item 078's `crates/orq-core/tests/worktree_add_after_change.rs:266` and `switch_after_change.rs:228`, which compare a whole refusal built with it against the one `deadline_coded` returns, so `with_kind(CommandDeadline)` at that site and `with_code("command_deadline")` there must give equal refusals, and they do) and `refusal_code::QUEUE_FILE_MISSING` (item 080's `crates/orq-app/tests/documents.rs:55`). Every locked case passes unchanged; no product code calls `with_code` after this item (criterion 6), and its doc comment says it is kept for the locked cases. It is not `#[deprecated]`: the lint would fail clippy's `-D warnings` on those locked test files.
- choice 3: the variants are the codes `refusal_code` holds after item 078, in its order: `Refused`, `ArgumentNotUtf8`, `QueueFileMissing`, `QueueFileUnreadable`, `QueueFileInvalid`, `QueueFileInsideProject`, `GitMissing`, `GitFailed`, `JournalUnreadable`, `JournalMissing`, `ReportItemUnknown`, `AnswerInAgentSession`, `AnswersUnusable`, `AnswerIdUnknown`, `AnswerChoiceNotTaken` and `CommandDeadline` (item 078, `lib.rs:318` at e0e9b62). `usage` is not a variant: no `Refusal` carries it (item 082, choice 7), and `refusal_code::USAGE` stays the usage document's code. The enum is `#[non_exhaustive]`, so item 087 (codes for `orq run` and `orq queue`) adds variants without breaking a reader, and `ALL` lists every variant once.
- choice 4: `why` and `next` are fields of the boxed `RefusalMeta`, filled where the text is made: `Refusal::new` stores the `one_line` texts it already computes; `Refusal::verbatim` reads them once from the tool's text, by the rule `why()` and `next()` apply today (the first line after the first that starts with `Why: `, then the first after it that starts with `Next: `; empty when absent), which item 082's locked `why_and_next_are_the_texts_of_their_lines` pins on odd tool texts. So nothing is read back from a refusal's text after it is built. For a refusal `new` builds, the stored value and today's parsed value are always equal (its text is exactly three lines), so no case can tell them apart; the locked cases hold the values.
- choice 5: the session check takes an `Environment`. ADR-012 says every entry point gets the `ORQ_SESSION` refusals "by calling the use case". `Environment::read()` reads the variable once (`orq_adapter_agent::SESSION_MARKER`); each entry point calls it and passes the value, and a test passes `Environment { agent_session: true }` without touching the process environment, which `unsafe_code = "forbid"` (`Cargo.toml:10-11`) keeps tests from setting. The three refusal texts stay the core's (`run_session_refusal`, `queue_session_refusal`, `pending_answer_session_refusal`).
- choice 6: which checks move and which stay. Every check that refuses with a `Refusal` moves: the session checks, `--draft`, `--queue`, `--notify`, the discovery card gate and the item lock, in `run_checks`, in today's order (`main.rs:764-812`: session, draft, queue, notify, card gate, item lock), which locked cases pin (`run_session_refusal.rs`, `run_draft_queue.rs`, `run_queue.rs`, `queue_notify.rs`, `run_item_lock.rs`, the card cases of `queue_card.rs`). What reads argv stays in the entry point: the usage lines and exit 2 (the flags' shapes, `--queue` with an item id that is not one, `is_item_id`, `main.rs:550-559` and 758-760), and item 057's refusal of an argument that is not UTF-8 (`crates/orq-cli/src/argv.rs`), since another entry point has no argv. The signal handlers' installation and its refusal stay with the handlers (ADR-012; item 095 gives them a run handle).
- choice 7: the item lock's guard. Today `run` forgets it (`std::mem::forget(guard)`, `main.rs:806`) so the lock holds until the process exits. `run_checks` returns it in `RunChecked`, and `orq-cli` forgets it at the same place. A second entry point that runs in a long-lived process must not forget it; item 096 (a cancelled run that returns; item 081, choice 9) decides how a guard ends. (Pointer, after the merge: item 100 moved the guard into the `PreparedRun` and the forget out of `orq-cli`, item 081 moved the forget to the first statement of `PreparedRun::run_until_cancelled`, and item 096 decides the end: `RunOptions::lock_ends_with_run`, `false` by default and in `orq run`, keeps item 027's lifetime, and `true` drops the guard when the run returns; `docs/items/item-096-cancelled-run-returns.md`, choice 6.)
- choice 8: `notify_program` is public, because `orq queue` calls it for the queue file's `--notify` (`main.rs:1508-1520`, item 070) and its use case moves only in item 095. `clean` (`main.rs:255-259`) is copied into `rules.rs` as a private helper; `orq-cli` keeps its own for `worktree_kept` (`main.rs:270`) until item 095.
- choice 9: `orq-app` gains `orq-adapter-agent` (the marker's name), `orq-adapter-journal` (`ItemLockFiles`, `SystemClock`), `orq-adapter-notify`, `orq-adapter-shipcraft` and `orq-platform` (`create_private_dir`) as dependencies, beside item 080's `orq-adapter-git` and `orq-adapter-item-files`, which `item_lock` and `card_gate_refusal` also use; the `app` layer allows `adapters` and `support` (item 080, `architecture/blueprint.toml` `[layers.app]`), so the blueprint does not change. The RED adds the five entries, so `Cargo.lock` changes in the RED commit (5 lines) and `--locked` holds from then on. Item 094 counts on these dependencies (its choice 14). `orq-cli` keeps `orq-platform` (it still calls `hangup_ignored` and `unsupported`).
- choice 10: the guards. Criterion 6 reads every product source in `orq-arch`, where items 074, 084 and 091 keep the source rules that span crates. Criterion 13 reads `crates/orq-cli/src` beside item 080's criterion 11.
- choice 11: the order. After item 080 (the crate) and item 078 (`COMMAND_DEADLINE`, and the `with_code` site of its `deadline_coded`), both merged; before item 094. Item 082's locked files and item 085's golden files do not change.
- choice 12 (taken at the gate): what moves moves as it is. `rules.rs` keeps a private `const BASE: &str = orq_core::BASE_BRANCH;` as `orq-cli` has it, so the moved bodies keep `BASE`; `run_checks` builds its own `ShipcraftCli` for `draft_refusal`, and `orq-cli`'s `run` keeps the one it builds for the run (the dry run and `run_item`). `run_checks` returns the first refusal with `?` where `run` said it and returned 1; the order and the texts are `run`'s.
- choice 13 (taken at the gate): the Docs edit also updates `main.rs`'s and `orq-app`'s module comments and both rows of `docs/architecture.md` that name the rules (Docs below), so no text still says the rules are in `orq-cli` or planned. Items 094 and 095 find those texts by their words as this item leaves them; item 094's quotes of item 080's words for the `app` row and `main.rs`'s comment are re-recorded by its own pre-RED gate, as its Process says.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 2: `with_code` with an unknown name keeps the kind it had. The alternative keeps any text as today, through a variant that carries it, which leaves the set of codes open.
- (b) choice 5: the entry point reads the environment once and passes it, against `orq-app` reading `ORQ_SESSION` inside each rule.
- (c) choice 7: the item lock guard is returned and forgotten by `orq-cli`, until item 096 (item 081, choice 9). (Pointer: since item 100 the run use case holds and forgets it; item 096's choice 6 decides its end.)

The file is `docs/items/item-093-refusal-kinds-and-rules.md`, so the branch is `item/093-refusal-kinds-and-rules`. Run it with plain `orq run`, or a queue entry without `--draft`, from main: items 078 and 080 have merged and the pre-RED gate (Process) has passed with no split (Measured).

Sources:
- AGENTS.md, `.shipcraft/briefs/red.md` and `green.md`; ADR-012 and its amendments, the third of them committed with item 080 (`adr-012-amendment-orq-app.md`, item 080's Appendix A); item 080's doc (the split, choice 2).
- Items 082 (the codes, `why()` and `next()`, `refusal_codes.rs`, `queue_refusal_codes.rs`), 078 (`COMMAND_DEADLINE`), 073, 029 and 069 (the session refusals), 020 and 070 (`--notify`), 026 and 027 (`--queue` and the item lock), 049 and 050 (`--draft`), 052 (the card gate), 057 (argv), 074, 075, 084 and 091 (layers, panic block, OS-specific scan).
- Code read at e0e9b62 (its code is acabf44's): `crates/orq-core/src/lib.rs:299-470` and 640-680, every `.with_code(` in `crates/*/src` (15 sites: `orq-core`'s `pending.rs` 4 (876, 890, 911, 925) and `numbers.rs` 5 (637, 659, 672, 686, 712), `lib.rs` 1 (674, item 078's `deadline_coded`, which every deadline caller goes through: `lib.rs` 660, 1240 and 2587, `numbers.rs` 641, `draft.rs` 439, `worktree.rs` 434, `pr.rs` 228 and 1204, `repairs.rs` 161, 735 and 1022), `orq-adapter-item-files`'s `queue_file.rs` 4 (52, 62, 75, 172), `orq-cli`'s `argv.rs` 1 (54)), every `with_code(` in `crates/*/tests` (5 calls, choice 2), `crates/orq-cli/src/main.rs:1-60`, 250-262, 486-812 and 1475-1580, `answer.rs`, `crates/orq-app` whole, `crates/orq-adapter-notify/src/lib.rs:60-110`, `architecture/blueprint.toml`.

## Discovery card

- Problem:
  - A refusal's code is a free `&'static str` and its `why` and `next` are parsed back from its text on every call; and the rules that refuse a run, a queue or an answer live in `orq-cli`, so a second entry point would copy them.
- Success signal:
  - `RefusalCode` names every code once and reads its name back (criteria 1 and 2); a refusal's kind is `Refused` until a site sets one, and setting it changes nothing else (criteria 3 to 5); no product code calls `with_code` (criterion 6);
  - `orq_app::rules` refuses in an agent session for each command, checks a run in today's order and builds `--notify`'s program (criteria 7 to 12); `orq-cli` holds none of those rules (criterion 13);
  - every locked case passes unchanged, item 082's and item 085's included.
- Out of this item:
  - new codes for `orq run` and `orq queue` (item 087); the read use cases and the answer filter (item 094); the `run` and `queue` use cases and the final blueprint (item 095); how a long-lived process ends an item lock (item 096; item 081, choice 9).
- Process:
  - Pre-RED gate: done on 2026-12-12 at e0e9b62 by the orchestrating session (Measured, facts 1 to 4). Every anchor read as this file says: the 15 `with_code` sites, the six rule functions and their order in `run`, and the three session checks; item 079 changed none of them and item 080 moved none of them. The RED re-reads only what a commit after e0e9b62 changed in `crates/` (`git diff --stat e0e9b62 -- crates`); if it is empty, nothing is re-checked.
  - The RED adds the stubs: in `crates/orq-core/src/lib.rs`, `RefusalCode` with its variants and `ALL` in their final form, `as_str` returning `""`, `from_name` returning `None`, `Display` writing `as_str`, `Refusal::kind` returning `RefusalCode::Refused` and `with_kind` returning `self`; in `crates/orq-app/src/rules.rs` (new, `pub mod rules;`), the types of the Frozen interface, `Environment::read` reading the variable, `session_refusal` returning `None`, `run_checks` returning `Ok` with every field `None`, and `notify_program` returning `CommandNotifier::new`'s result with its error as a bare `Refusal::new("orq", "", "", "")`; and the manifest entries of choice 9 with the `Cargo.lock` lines they add. A stub's unused argument takes a leading `_` (`_name`, `_kind`, `_command`, `_env`, `_request`). The stub keeps today's `&str` code field, so `code()` and `with_code` behave as today and every locked case passes. It writes `crates/orq-core/tests/refusal_kinds.rs` (criteria 1 to 5), `crates/orq-arch/tests/refusal_kinds.rs` (criterion 6), `crates/orq-app/tests/rules.rs` (criteria 7 to 12) and `crates/orq-cli/tests/run_rules_source.rs` (criterion 13). `RunChecked` derives nothing (`ItemLockGuard` has no `Debug`), so criteria 8 to 12 read the `Result` with `match`, not `unwrap_err` or `assert_eq!` on it. At RED, criteria 3 and 12 pass (controls: a bare refusal is `Refused`; the stub refuses nothing on a plain run) and the other 11 fail; every locked case passes (fact 2). The RED runs `cargo fmt`, clippy, `shipcraft red` (no `--fix`) and commits `test: RED for item 093`.
  - The GREEN fills the enum and the fields, switches every `with_code(refusal_code::X)` in product code to `with_kind(RefusalCode::X)`, moves the rules, rewires `orq-cli`, runs `cargo fmt`, clippy and the affected tests (`orq-core` whole, item 078's deadline cases `worktree_add_after_change.rs` and `switch_after_change.rs` among them; `orq-app` whole, item 080's `documents.rs` among them; `orq-arch`; `orq-adapter-item-files`; and in `orq-cli` the `run_*`, `queue*`, `answer*`, `json_*`, `app_documents_source`, `argv_utf8` and `closed_streams` files), records the size gate (`git diff --no-renames --numstat` against e0e9b62, the RED commit's parent and the base fact 4 measured against, without tests; stop with no commit above 694 raw lines) and makes one commit.

## Measured for this item

Measured at e0e9b62 (main after items 078, 079 and 080 merged; its code is acabf44's) on 2026-12-12, in a scratch clone with its own target folder, deleted afterwards, with the pinned toolchain on macOS; nothing was committed there and no `shipcraft` command ran. These facts replace the estimate written at 1ce31c3 (about 505 to 555 product lines).

1. The RED state, built as Process says: `crates/orq-core/src/lib.rs` 64 added (the enum, `ALL`, the stubs of `as_str`, `from_name`, `Display`, `kind` and `with_kind`), `crates/orq-app/src/rules.rs` 71 (new), `crates/orq-app/src/lib.rs` 1, `crates/orq-app/Cargo.toml` 6, `Cargo.lock` 5: 147 product lines (the manifest's five entries of choice 9 are 5 of its 6 lines: the five entries alone, added in order at e0e9b62, measure 5 added lines, and `Cargo.lock`'s 5 confirm no sixth dependency; the sixth is not a dependency, and the counts here and in fact 4 keep the measured 6, at most one line high); the four test files 337 lines (`crates/orq-core/tests/refusal_kinds.rs` 92, `crates/orq-arch/tests/refusal_kinds.rs` 66, `crates/orq-app/tests/rules.rs` 121, `crates/orq-cli/tests/run_rules_source.rs` 58). `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` clean.
2. `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` on the RED state: 1,252 passed and 11 failed, exactly criteria 1, 2, 4 to 11 and 13; the controls 3 and 12 pass. Criterion 6 names the 15 sites of Sources; criterion 13 names 14 lines (`answer.rs` 10, 32 and 33; `main.rs` 57, 495, 517, 564, 629, 669, 692, 766, 767, 1494 and 1495); criteria 8 to 11 fail on the stub's `Ok` or its empty texts. So every locked case passes at RED, measured on the whole workspace.
3. The GREEN prototype, built on the RED state as Behavior says (the six functions and `NOTIFY_NEXT` cut whole from `main.rs` into `rules.rs`, `notify_program` made `pub`, the 15 sites switched by a script, the Docs edits), after `cargo fmt`: `cargo fmt --check` and clippy clean; `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast`: 1,263 passed, 0 failed, 0 ignored, among them item 085's five `json_snapshots` cases byte for byte, item 082's `refusal_codes.rs` and `queue_refusal_codes.rs`, item 078's deadline cases and item 080's `documents.rs` and `app_documents_source.rs`.
4. The size. `git diff --no-renames --numstat` of the GREEN prototype against e0e9b62 without tests: `crates/orq-app/src/rules.rs` 340 (new), `crates/orq-core/src/lib.rs` 114 added and 28 removed, `crates/orq-cli/src/main.rs` 32 and 269 (the module comment among them), `answer.rs` 4 and 5, `argv.rs` 2 and 2, `crates/orq-core/src/numbers.rs` 5 and 5, `pending.rs` 4 and 4, `crates/orq-adapter-item-files/src/queue_file.rs` 4 and 4, `crates/orq-app/src/lib.rs` 4 and 2, `crates/orq-app/Cargo.toml` 6, `Cargo.lock` 5, `docs/architecture.md` 3 and 3, `docs/adr/adr-012.md` 1 and 1, the amendment 1 and 1: 525 added, 324 removed; 520 without the docs. 525 x 1.44 = 756.0, under the 1,000-line split rule (694 raw lines), a margin of 169 raw lines, so no split. Tests: 337 lines (fact 1), for information only.

## Behavior

### `orq-core` (`crates/orq-core/src/lib.rs`)

- `RefusalCode::as_str` is the `refusal_code` constant of the same name (`Refused` → `refused`, `ArgumentNotUtf8` → `argument_not_utf8`, …, `CommandDeadline` → `command_deadline`); `from_name(name)` is the variant whose `as_str` equals `name` exactly, else `None`; `Display` writes `as_str`; `ALL` lists the variants in choice 3's order.
- `Refusal` holds a `RefusalCode` (default `Refused`) and `why` and `next` (choice 4) in `RefusalMeta`. `code()` is `kind().as_str()`. `with_kind(k)` sets the kind; `with_code(name)` sets `from_name(name)` when it is `Some`, else changes nothing. `why()` and `next()` return the fields. Text, `by`, `what`, `args`, `Display` and equality rules do not change (two refusals with different kinds are not equal, as with different codes today).
- Every `.with_code(refusal_code::X)` in `crates/*/src` (the 15 sites of Sources, `deadline_coded`'s among them) becomes `.with_kind(RefusalCode::X)`, with the path prefix the site had (`crate::`, `orq_core::` or none), and no other change; `argv.rs` imports `RefusalCode` in place of `refusal_code`.

### `orq-app` (`crates/orq-app/src/rules.rs`, new; `pub mod rules;` in `lib.rs`)

- `Environment::read()`: `agent_session` is whether `SESSION_MARKER` is set (`std::env::var_os(..).is_some()`, as the three checks read it today).
- `session_refusal(command, env)`: `None` unless `env.agent_session`; then `run_session_refusal(SESSION_MARKER)`, `queue_session_refusal(SESSION_MARKER)` or `pending_answer_session_refusal(SESSION_MARKER)` for `Run`, `Queue` and `Answer`.
- `run_checks(request, env)`: the body of `run` from `main.rs:765` to 812, in its order: the run session refusal; `draft_refusal`; `queue_refusal` when `queue` is set; `notify_refusal` when `notify` is set; `card_gate_refusal` when the queue check passed; `item_lock` when the queue check passed, its guard returned in `item_lock`. `RunChecked.queue` is the queue file's spec. The six functions move as they are (`notify_refusal`, `queue_refusal`, `item_lock`, `card_gate_refusal` and `draft_refusal` private, `notify_program` public), with `BASE` a private constant equal to `orq_core::BASE_BRANCH` (choice 12) and `SystemClock` as `orq_adapter_journal::SystemClock` (item 080). `NOTIFY_NEXT` moves with them.
- No text, order or code of any refusal changes.

### `orq-cli`

- `run` keeps its argv parsing and usage, then, for a write run, calls `orq_app::rules::run_checks(&RunRequest { … }, &Environment::read())`; on `Err(refusal)` it says the refusal and exits 1 as today; on `Ok`, it forgets `item_lock`'s guard, and uses `queue` and `notifier` where it used them. `queue` calls `session_refusal(SessionCommand::Queue, …)` where it checked the variable, and `notify_program` from `orq_app::rules`; `answer` calls `session_refusal(SessionCommand::Answer, …)` and refuses it through `refuse("answer", json, …)` as today.
- The six functions, `NOTIFY_NEXT`, the three variable reads and the three session refusal imports leave `orq-cli`, with the imports only they used (`Areas`, `ItemLockGuard`, `take_item_lock_now`). `SESSION_MARKER` stays imported in `main.rs` for `with_session_marker` in `run_item` (wiring, item 095); `answer.rs` no longer imports it. `clean`, `is_item_id`, `ItemLockFiles` and `QueueFile` stay (other callers).

### Docs (in the GREEN commit)

Each text is found by its words (read across line breaks and `//! ` prefixes) as e0e9b62 has it; if a text differs, the GREEN stops and reports.
- `crates/orq-cli/src/main.rs`'s module comment: "builds the `orq-report` document (`orq-app` builds the others, item 080), checks the `ORQ_SESSION`, `--notify` and `--queue` refusals, and watches SIGINT, SIGTERM and SIGHUP, keeping a run's state for the interrupt refusals by folding its typed events into `orq_core::RunState` (item 079). ADR-012 moves the wiring, the `orq-report` document and the rules to `orq-app` in items 093 to 095." becomes "builds the `orq-report` document (`orq-app` builds the others, item 080, and checks the safety rules, item 093), and watches SIGINT, SIGTERM and SIGHUP, keeping a run's state for the interrupt refusals by folding its typed events into `orq_core::RunState` (item 079). ADR-012 moves the wiring and the `orq-report` document to `orq-app` in items 094 and 095."
- `crates/orq-app/src/lib.rs`'s module comment: "pending evidence reader (item 080); items 093 to 095 add the use cases, the port wiring and the safety rules." becomes "pending evidence reader (item 080), and checks the safety rules of `orq run`, `orq queue` and `orq answer` (`rules`, item 093); items 094 and 095 add the use cases and the port wiring."
- `docs/architecture.md`, the `app` row of `## Layers`: "(ADR-012, item 080; the use cases, the wiring and the safety rules follow in items 093 to 095)" becomes "(ADR-012, item 080), and the safety rules (item 093); the use cases and the wiring follow in items 094 and 095". The row of `### Planned layers`: "| items 093, 094, 095 and 081 | The use cases (run, queue, status, pending, answer, report), the port wiring, the `orq-report` document and the safety rules move out of `orq-cli`." becomes "| items 094, 095 and 081 | The use cases (run, queue, status, pending, answer, report), the port wiring and the `orq-report` document move out of `orq-cli`." The paragraph after it: " builds the `orq-report` document and checks the `ORQ_SESSION`, `--notify` and `--queue` refusals." becomes " and builds the `orq-report` document."
- `docs/adr/adr-012.md`'s "Implementation at main" line: "items 093, 094, 095 and 081 are planned (`adr-012-amendment-orq-app.md`)." becomes "item 093 made the refusal code an enum and moved the safety rules, the `ORQ_SESSION` check among them, to `orq-app`; items 094, 095 and 081 are planned (`adr-012-amendment-orq-app.md`)."
- `docs/adr/adr-012-amendment-orq-app.md`: "Implementation at main: partly implemented by item 080; items 093, 094 and 095 are planned." becomes "Implementation at main: partly implemented by items 080 and 093; items 094 and 095 are planned." (Item 095's Appendix A expects item 094 to leave that line ending "item 095 is planned.")

## Frozen interface

In `orq-core` (`orq_core`'s top level):

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RefusalCode {
    Refused, ArgumentNotUtf8, QueueFileMissing, QueueFileUnreadable, QueueFileInvalid,
    QueueFileInsideProject, GitMissing, GitFailed, JournalUnreadable, JournalMissing,
    ReportItemUnknown, AnswerInAgentSession, AnswersUnusable, AnswerIdUnknown,
    AnswerChoiceNotTaken, CommandDeadline,
}
impl RefusalCode {
    /// Every code, in the order of `refusal_code`'s constants.
    pub const ALL: &'static [RefusalCode];
    /// The code's name: the `refusal_code` constant of the same name.
    pub fn as_str(self) -> &'static str;
    /// The code named exactly `name`; `None` for any other text, `usage` included.
    pub fn from_name(name: &str) -> Option<RefusalCode>;
}
impl std::fmt::Display for RefusalCode; // as_str

impl Refusal {
    /// Item 093: the refusal's code, `RefusalCode::Refused` unless a site gave one.
    pub fn kind(&self) -> RefusalCode;
    /// Item 093: the refusal with `kind` as its code; nothing else changes.
    pub fn with_kind(self, kind: RefusalCode) -> Refusal;
}
```

Unchanged signatures and values: `refusal_code::*` (`&str`), `Refusal::code(&self) -> &str`, `with_code(self, code: &'static str) -> Refusal` (choice 2's rule), `why(&self) -> &str`, `next(&self) -> &str`, `new`, `verbatim`, `with_arg`, `args`, `by`, `what`, `text`.

In `orq-app` (`orq_app::rules`):

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Environment {
    /// `ORQ_SESSION` is set: the process runs inside an agent session orq started.
    pub agent_session: bool,
}
impl Environment {
    pub fn read() -> Environment;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionCommand { Run, Queue, Answer }

/// The refusal of `command` inside an agent session (items 029, 069 and 073); `None` outside one.
pub fn session_refusal(command: SessionCommand, env: &Environment) -> Option<orq_core::Refusal>;

#[derive(Debug, Clone, Copy, Default)]
pub struct RunRequest<'a> {
    pub project: &'a str,
    pub item: &'a str,
    pub worktree: bool,
    pub draft: bool,
    /// `--queue=<file>`.
    pub queue: Option<&'a str>,
    /// `--notify=<absolute path>`.
    pub notify: Option<&'a str>,
}

pub struct RunChecked {
    pub queue: Option<orq_core::QueueSpec>,
    pub notifier: Option<orq_adapter_notify::CommandNotifier>,
    pub item_lock: Option<orq_core::ItemLockGuard>,
}

/// The checks of a write `orq run`, in order: the agent session, `--draft`, `--queue`,
/// `--notify`, the discovery card gate, then the item lock of a `--queue` run.
pub fn run_checks(request: &RunRequest<'_>, env: &Environment) -> Result<RunChecked, orq_core::Refusal>;

/// `--notify`'s program as `CommandNotifier::new` judges it (items 020 and 070); `command`
/// names the orq command in a `Missing` detail.
pub fn notify_program(command: &str, path: &str)
    -> Result<orq_adapter_notify::CommandNotifier, orq_core::Refusal>;
```

## Acceptance criteria (countable)

Criteria 1 to 5 are `#[test]` functions in `crates/orq-core/tests/refusal_kinds.rs` (a new file).

1. `every_kind_has_its_frozen_name`: `RefusalCode::ALL` has 16 kinds, and `ALL.iter().map(as_str)` equals, in order, `refusal_code::REFUSED`, `ARGUMENT_NOT_UTF8`, `QUEUE_FILE_MISSING`, `QUEUE_FILE_UNREADABLE`, `QUEUE_FILE_INVALID`, `QUEUE_FILE_INSIDE_PROJECT`, `GIT_MISSING`, `GIT_FAILED`, `JOURNAL_UNREADABLE`, `JOURNAL_MISSING`, `REPORT_ITEM_UNKNOWN`, `ANSWER_IN_AGENT_SESSION`, `ANSWERS_UNUSABLE`, `ANSWER_ID_UNKNOWN`, `ANSWER_CHOICE_NOT_TAKEN`, `COMMAND_DEADLINE`; each kind's `to_string()` equals its `as_str()`. Fails at RED: empty names.
2. `a_name_reads_back_its_kind`: `from_name(k.as_str()) == Some(k)` for each `k` of `ALL`; `from_name` of `usage`, the empty text, `Refused` and `refused ` is `None`. Fails at RED.
3. `a_refusal_is_refused_until_a_site_gives_a_kind` (control at RED): `Refusal::new("orq", "w", "y", "n")` and `Refusal::verbatim("git refused: x\nWhy: y\nNext: n")` have kind `Refused`.
4. `with_kind_sets_the_code_and_nothing_else`: with `bare` = `Refusal::new("orq", "w", "y", "n")`, `bare.clone().with_kind(GitFailed)` has kind `GitFailed`, `code()` `git_failed`, and the same `by`, `what`, `why`, `next`, `text` and `to_string()` as `bare`, and is not equal to it; `.with_arg("file", "q.toml")` after it keeps the kind. Fails at RED.
5. `with_code_takes_a_known_name_only`: `bare.clone().with_code("queue_file_invalid")` has kind `QueueFileInvalid`; `bare.clone().with_code("no_such_code")` has kind `Refused`; `bare.with_kind(GitFailed).with_code("no_such_code")` has kind `GitFailed`. Fails at RED.

Criterion 6 is a `#[test]` function in `crates/orq-arch/tests/refusal_kinds.rs` (a new file). Helper: every `.rs` file under each `crates/<name>/src`, found from the repository root (`env!("CARGO_MANIFEST_DIR")` and `../..`) and read recursively as text, with its path written with `/`; it asserts that `crates/orq-core/src/lib.rs` is among them.

6. `product_code_gives_a_kind_not_a_name`: each file is read as code, each line cut at its first `//` (as `orq-arch`'s private `code_text` does), so a comment or a doc comment, `with_code`'s own among them, never counts; no file is exempt. No line of any file contains `.with_code(`, and exactly one line of all the files contains `pub fn with_code(` (today in `crates/orq-core/src/lib.rs`; found by its text, not its path, so item 088's split of that file needs no change here). A failure message names each file and line. Fails at RED: the 15 sites of Sources, item 078's `deadline_coded` among them, in `crates/orq-core/src/lib.rs` itself, which an exemption of the file that defines `with_code` would have let pass.

Criteria 7 to 12 are `#[test]` functions in `crates/orq-app/tests/rules.rs` (a new file). Helpers: `inside` = `Environment { agent_session: true }`, `outside` = `Environment::default()`; `MISSING` = `/nonexistent-orq-093/q.toml`, `NOPROG` = `/nonexistent-orq-093/notify`; `req(queue, notify, draft)` = `RunRequest { project: "/nonexistent-orq-093/p", item: "002", worktree: false, draft, queue, notify }`.

7. `each_command_refuses_in_an_agent_session`: `session_refusal(Run, &inside)`, `(Queue, &inside)` and `(Answer, &inside)` equal `Some(run_session_refusal("ORQ_SESSION"))`, `Some(queue_session_refusal("ORQ_SESSION"))` and `Some(pending_answer_session_refusal("ORQ_SESSION"))`; each with `&outside` is `None`. Fails at RED.
8. `the_session_refusal_comes_before_every_other_check`: `run_checks(&req(Some(MISSING), Some(NOPROG), true), &inside)` is `Err(run_session_refusal("ORQ_SESSION"))`. Fails at RED: `Ok`.
9. `a_missing_queue_file_is_refused_before_notify`: `run_checks(&req(Some(MISSING), Some(NOPROG), false), &outside)` is an `Err` whose `kind()` is `QueueFileMissing`. Fails at RED.
10. `a_notify_program_that_cannot_run_is_refused`: `run_checks(&req(None, Some(NOPROG), false), &outside)` is an `Err` with `what()` `--notify names no program orq can run`, `why()` `/nonexistent-orq-093/notify is not an executable regular file` and `next()` `give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out`. Fails at RED.
11. `notify_program_names_a_relative_path`: `notify_program("orq queue", "bin/notify")` is an `Err` with `what()` `--notify names no program orq can run` and `why()` `bin/notify is not an absolute path`. Fails at RED (the stub's `what` is empty).
12. `a_plain_run_takes_nothing` (control at RED): `run_checks(&req(None, None, false), &outside)` is `Ok` with `queue`, `notifier` and `item_lock` all `None`.

Criterion 13 is a `#[test]` function in `crates/orq-cli/tests/run_rules_source.rs` (a new file), with item 080's helper (each `.rs` file under `crates/orq-cli/src`; `main.rs` among them; no count).

13. `orq_cli_holds_no_safety_rule`: no file contains `fn notify_program`, `fn notify_refusal`, `fn queue_refusal`, `fn item_lock(`, `fn card_gate_refusal`, `fn draft_refusal`, `run_session_refusal`, `queue_session_refusal`, `pending_answer_session_refusal` or `var_os(SESSION_MARKER)`. Fails at RED.

At RED, criteria 3 and 12 pass (controls); the other 11 fail.

### Locked cases changed in place

None (choice 2).

### Locked cases the change could affect

None fails (fact 3). The ones that hold this change: item 082's `crates/orq-core/tests/refusal_codes.rs` (the constants, `with_code` with literals, `code()`, `why()` and `next()` on odd tool texts, the report and answer refusals' codes) and `crates/orq-adapter-item-files/tests/queue_refusal_codes.rs`; item 078's deadline cases (`command_deadline`), among them `crates/orq-core/tests/worktree_add_after_change.rs` and `switch_after_change.rs`, which build their expected refusal with `with_code("command_deadline")` and compare it whole; item 080's `crates/orq-app/tests/documents.rs` (`with_code(refusal_code::QUEUE_FILE_MISSING)`); item 085's golden `orq-error.json` and item 082's `json_errors.rs`, `answer_json.rs` and `argv_utf8.rs`; the order and texts of `orq run`'s refusals in `run_session_refusal.rs`, `run_session_marker.rs`, `run_draft.rs`, `run_draft_queue.rs`, `run_queue.rs`, `run_item_lock.rs`, `run_item_lock_since.rs`, `run_start_areas.rs`, `queue_card.rs` and the `--notify` cases of `run_merge_wait.rs` and `queue_notify.rs`; `orq queue`'s and `orq answer`'s session refusals in `queue.rs` and `answer.rs`; item 080's `app_documents_source.rs`; `orq-arch` whole (the new dependencies of `orq-app` stay within its layer's rules; `rules.rs` uses `orq_platform::create_private_dir`, not `std::os`).

## Limits and open points for later items (not tested here)

- L1: `with_code` stays for the locked cases (choice 2); a later item that changes those files may retire it.
- L2: `RunChecked` carries adapter types (`CommandNotifier`) that the entry point names until item 095 wraps them.
- L3: the guard of criterion 13 reads names; item 095 moves the entry's source rules to `orq-arch`.
- L4: criteria 8 to 11 reach the checks that need no files; the draft, card gate and item lock checks are held by the locked binary cases above.
- L5: criterion 6 cuts each line at its first `//`, so a `.with_code(` call after a string literal holding `//` on the same line would pass it; no site at e0e9b62 has one, and review keeps it so.

## Expected size

13 new test cases (criteria 1 to 13) and no locked case changed: 13, under the caps of 24 and 40. At RED, 11 fail and 2 pass (controls).

Product lines, measured (fact 4, the GREEN prototype at e0e9b62 with its Docs edits, after `cargo fmt`): 525 added (`orq-app` 350: `rules.rs` 340, `lib.rs` 4, `Cargo.toml` 6; `orq-core` 123: `lib.rs` 114, `numbers.rs` 5, `pending.rs` 4; `orq-cli` 38: `main.rs` 32, `answer.rs` 4, `argv.rs` 2; `queue_file.rs` 4; `Cargo.lock` 5; the docs 5), 525 x 1.44 = 756.0, under the 1,000-line split rule, so no split; the GREEN's size gate (Process) stops above 694 raw lines, a margin of 169. Removed: 324 (`main.rs` 269). Tests: 337 lines (fact 1), for information only.
