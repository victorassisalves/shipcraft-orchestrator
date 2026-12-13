# Item 099: Entry crates reach orq only through the app layer

Lane: behavior
Area: app, arch
Branch: item/099-entry-layer-guard

A new rule of the architecture guard, not a fix of shipped behavior: no `Fixes release:` line, `shipcraft red` without `--fix`. `orq` prints the same bytes on the same streams and ends with the same exit codes for every command. ADR-012 decides that an entry point depends on `app` and the support layer only, that `orq-app` re-exports the core types an entry point names, and that "An entry point that reaches an adapter or the core directly fails `orq-arch`" (`docs/adr/adr-012.md`, Blueprint change). Item 097 made the blueprint hold `entry` to `app` and `support`, added the seven re-exports, and moved the entry's source guards to `crates/orq-arch/tests/entry_layer.rs`. That guard has gaps: it reads only `pub use` and `pub type` statements, finds an adapter only by the text `orq_adapter_`, and never reads a public signature or field, so `orq-app` can still hand an entry point an adapter value or a whole crate. At main 1719266 it does: `orq_app::rules::notify_program` returns `CommandNotifier` and `RunChecked.notifier` is an `Option<CommandNotifier>` (item 097's L6, item 100's choice 7), both named through a plain `use orq_adapter_notify::CommandNotifier;`. This item adds four pure judges to `orq-arch`, as items 074, 081, 084 and 091 did, with one new test file: in `orq-app` they refuse a `pub extern crate`; a `pub use` of an adapter item, of a whole crate, of a glob, of a renamed core item or of a core name beyond the seven; a `pub type` that aliases a core or adapter item; and an adapter item in a public function, field, struct, enum, constant, static or trait. They also hold each entry crate to `orq-app` and `orq-platform` among the workspace crates. The GREEN also wraps the notifier in an `orq-app` type, `orq_app::rules::NotifyProgram`, so the real tree passes. 17 new cases, 6 of them controls.

Status: draft by Claude, written on 2026-12-13 at 1719266 (main after items 098 and 118 merged). Its pre-RED gate ran there first (Measured, facts 5 and 6): the RED and GREEN states were built in a scratch clone and the whole workspace was run on both. A review of that draft found that a tuple field whose type follows `pub` with no space in code text (`pub &'a T`, `pub (A, B)`, `pub [T; 2]`, `pub ::orq_adapter_x::T`) escaped the scan. So the scan now reads those, criterion 11 gained four rows and criterion 13 two. The gate was then run again on that final state at 9d2be8f (item 119 merged), in the same clone (fact 7). The GREEN measured 488 added product lines with the docs (486 without), 702.72 at 1.44x, so no split. On 2026-12-11 the owner gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012): it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. A guard is a test of the repository, but its rules are new: four new public functions of `orq-arch` and one new public type of `orq-app`. The new cases fail against stubs that return no message. Not a fix of a shipped release.
- choice 2: no split. The gate's final GREEN added 488 product lines (486 without the docs) and removed 10, 702.72 at 1.44x, under the 1,000-line rule (the GREEN's size gate stops above 694 raw lines). There are 17 new cases, under 24. If a split were ever needed, the seam would be the source judges (criteria 1 to 13 and 17) against the dependency judge (criteria 14 to 16). The second part would take number 121: `docs/items` holds no `item-120-` or `item-121-` file at 9d2be8f, and an unmerged draft of item 101 names 120 as its own fallback.
- choice 3: a source scan over code text, with no parser, as today. `syn` is not a dependency of the workspace, and `orq-arch`'s other judges read item 074's code text: each line cut at its first `//`, whitespace dropped unless it stands between two word characters. Its limits are listed as L1 to L5.
- choice 4: pure judges in `crates/orq-arch/src/lib.rs`, as `core_purity_violations`, `exit_violations` and `os_specific_violations`. Each takes `(path, text)` pairs and returns one message per finding, in file order and then in source order. The RED fails them on synthetic fixtures; the real workspace is the control (criteria 16 and 17). The cases go in a new file, `crates/orq-arch/tests/app_surface.rs`, because item 097's `entry_layer.rs` is locked. It stays as it is: its re-export case (`the_app_layer_re_exports_only_the_seven_core_names`) still passes, and its list of seven is `APP_CORE_NAMES`. Where the two overlap, item 097's guard stays the stricter: it refuses any `pub use` holding ` as `, so a rename of `orq-app`'s own item (`pub use crate::rules::RunRequest as Request;`), which the new judge lets pass (criterion 8), still fails the real tree.
- choice 5: what counts as handing out. A `pub use` binding that comes from `orq_core` or an `orq_adapter_*` crate is refused when it is a glob, a whole crate (`pub use orq_core;`, `pub use orq_adapter_git::{self};`), an adapter item, a renamed core item, or a core name not in `APP_CORE_NAMES`, in that order. A `pub use` of `crate::…`, `self::…`, `serde_json` or `orq_platform` is not judged. A `pub type` is refused when its text names an `orq_core::` or `orq_adapter_` path, a name a `use` took from an adapter crate, or a name a `use` took from the core other than the seven. So `pub type Checked = Result<RunChecked, Refusal>;` passes, while `pub type Spec = QueueSpec;` and `pub type Git = GitCli;` are refused. Every `pub extern crate` is refused, whatever the crate. A `use` whose tree is a root group (`use {a::B, c::D};`, `pub use {…};`) is read like any other, and a path that starts with a crate alias (`use orq_adapter_notify as notify;`) is judged as the crate's real path (`pub use notify::CommandNotifier;` is `orq_adapter_notify::CommandNotifier`, an adapter item). Only an alias of an `orq_adapter_*` crate names adapter items (an alias of `orq_core` is read as `orq_core`), and an alias resolves through a chain of aliases in any line order (`use git as git2; use orq_adapter_git as git;` makes `git2::GitCli` the path `orq_adapter_git::GitCli`).
- choice 6: where an adapter item may not appear. The public text is checked: a `pub fn`'s signature up to its body (receivers, arguments, return and `where` clause, `const`, `async`, `unsafe` and `extern "…"` included); a `pub` named or tuple field (a tuple field's type may follow `pub` with no space in code text: `pub &'a T`, `pub (A, B)`, `pub [T; 2]`, `pub *const T` and `pub ::path` are read as fields, and `pub(crate)`, `pub(super)`, `pub(self)` and `pub(in …)` as restricted visibilities); a `pub struct` or `pub union` header (generics and their defaults, and a tuple struct's trailing `where` clause after its `)`, its fields judged as fields); a whole `pub enum` or `pub trait` body; and a `pub const` or `pub static` up to its `;`. An item counts as an adapter item by a local name that a `use` (of any visibility, groups, `self` and `as` read) binds from an `orq_adapter_*` crate, matched as a whole word, or by an `orq_adapter_…` path, reported as written up to its last segment. Only a bare `pub` counts; `pub(crate)`, `pub(super)`, `pub(self)` and `pub(in …)` are private to `orq-app`. A function body, a private field and a private item may name adapters freely: that is the wiring ADR-012 puts in `orq-app`. Root use groups, crate aliases and raw identifiers are read too: a path that starts with an alias of an adapter crate is reported from the alias to its last segment (`notify::CommandNotifier`), and a raw-identifier alias matches as written (`r#Git` for `use orq_adapter_git::GitCli as r#Git;`).
- choice 7: the fix in `orq-app` is a wrapper, not an exception. `notify_program` returns `Result<NotifyProgram, Refusal>`, and `RunChecked.notifier` is an `Option<NotifyProgram>`. `NotifyProgram` is a `Clone` tuple struct whose one field, the `CommandNotifier`, is `pub(crate)`. The locked cases keep compiling and passing unchanged: `rules.rs` reads `checked.notifier.is_none()` and matches `notify_program`'s result as `Err(r)` or `Ok(_)`, and `queue_use_case.rs` passes it to a generic `refused<T>`. `orq-cli` uses neither (fact 3). Inside `orq-app`, `queue.rs` and `run.rs` unwrap the field, and `notify_refusal` reads `notifier.0.program()`. Open decision (a).
- choice 8: the entry's dependencies, by name. `entry_dependency_violations` refuses an entry crate's normal or build dependency on a workspace crate other than `orq-app` and `orq-platform`. Crates from crates.io (`serde_json`, `signal-hook`) and dev-dependencies are not judged; the blueprint judge already covers them. This is narrower than the layer rule: a new crate in the `app` or `support` layer is refused for `orq-cli` until this list names it, as an architecture decision. An entry crate missing from the workspace map is skipped, since item 074's blueprint judge reports it. Open decision (c).
- choice 9: the messages are frozen (Frozen interface), each naming the file, the item and ADR-012 with this item, and each ending with its `Fix:`, as the other `orq-arch` judges do.
- choice 10: the order. The item touches `crates/orq-arch/src/lib.rs`, the new test file, `crates/orq-app/src/{rules,queue,run}.rs`, `docs/adr/adr-012.md` and `docs/architecture.md`, with Area `app, arch`. It shares `app` with item 119 (merged as 9d2be8f) and with any later `orq-app` item, so they never run side by side. Item 119 changed only `json.rs` in `orq-app`, and the GREEN diff applies to 9d2be8f unchanged (fact 7).

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 7: `notify_program` and `RunChecked.notifier` carry a new `orq_app::rules::NotifyProgram` wrapper, against a named exception in the guard that keeps `CommandNotifier` public (item 097's L6).
- (b) choice 6: a whole `pub enum` or `pub trait` body is judged, so a default method body of a public trait that names an adapter is refused, and a `pub` item of a private type or module counts as public. This is conservative; the real tree has neither case.
- (c) choice 8: entry crates are held to `orq-app` and `orq-platform` by name on top of the layer rule, against relying on the blueprint's layers alone.
- (d) choice 5: a `pub type` may name the seven re-exported core names (`Result<_, Refusal>`), but no other core name, against refusing any `pub type` that names the core at all.

The file is `docs/items/item-099-entry-layer-guard.md`, so the branch is `item/099-entry-layer-guard`. Run it with plain `orq run`, or a queue entry without `--draft`, from main at 9d2be8f or later.

Sources:
- AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` and `green.md`; `docs/README.md` (the items folder).
- ADR-012 (`docs/adr/adr-012.md`: Decision, Blueprint change, Consequences "`orq-arch` checks that it depends on no core or adapter crate") and its amendment `adr-012-amendment-orq-app.md` (item 097's part); ADR-004 and its amendment `adr-004-amendment-arch-guardrails.md` (the judges); ADR-011's support-layer amendment and `adr-011-amendment-command-runner.md` (why `orq-platform` is the entry's other dependency).
- Items 074 (the judges and `code_text`), 084 (`panic_block_violations`), 091 (`os_specific_violations`), 097 (`entry_layer.rs`, the seven re-exports, its L3 and L6), 100 (its choices 3, 7 and 8, the closest precedent: an `orq-arch` guard in a new file), 119 (the house format).
- Code read at 1719266: `crates/orq-arch/src/lib.rs` (whole), `crates/orq-arch/tests/entry_layer.rs`, `sources.rs`, `blueprint.rs` (`dependencies_from_metadata`, `workspace_crates`); `crates/orq-app/src/lib.rs`, `rules.rs`, `queue.rs`, `run.rs` (every `pub` item and every `use` of an adapter crate); `crates/orq-app/tests/rules.rs`, `queue_use_case.rs`, `run_checks_first.rs`; `crates/orq-cli/Cargo.toml` and `crates/orq-cli/src` (no use of `notify_program`, `RunChecked` or `notifier`); `architecture/blueprint.toml`; `docs/architecture.md`.

## Discovery card

- Problem:
  - `orq-arch` holds the entry crates to the `app` and `support` layers, but nothing holds `orq-app`'s public surface: a `pub extern crate`, an aliased or glob re-export written in a form item 097's guard does not read, or an adapter type in a public signature or field hands an entry point the core or an adapter through `orq-app`. Today `notify_program` and `RunChecked.notifier` hand out `CommandNotifier`.
- Success signal:
  - the extern crate judge refuses each `pub extern crate` and passes a private one (criteria 1 and 2);
  - the re-export judge refuses an adapter item, a whole crate, a glob, a renamed core item, a core name beyond the seven and a `pub type` of a core or adapter item, and passes the seven, `orq-app`'s own items and private imports (criteria 3 to 8);
  - the adapter-type judge refuses an adapter item in a public function, named or tuple field, struct, enum, constant, static or trait, by an imported, renamed or full-path name, and passes private items, function bodies and `pub(crate)` (criteria 9 to 13);
  - the dependency judge refuses an entry crate's workspace dependency other than `orq-app` and `orq-platform` and passes crates.io crates (criteria 14 and 15);
  - the real workspace passes all four judges (criteria 16 and 17), after the GREEN wraps the notifier, and every locked case passes unchanged.
- Out of this item:
  - a parser (`syn`) for the scans; `orq-cli`'s own sources (its dependencies bar the core and the adapters at compile time); `orq-app`'s other public core types in signatures (`QueueSpec`, `RunState`, `Refusal`), which ADR-012 allows; a stable public API for `orq-app` (ADR-012's open question); the desktop app and the MCP server, which are not in this workspace.
- Process:
  - Re-checks at the RED's main, by text (stop and report if one differs, or amend this file before the RED where an amendment can absorb it): `crates/orq-app/src/rules.rs` has `pub notifier: Option<CommandNotifier>` in `RunChecked` and `pub fn notify_program(command: &str, path: &str) -> Result<CommandNotifier, Refusal>`; `queue.rs` calls `notify_program("orq queue", path)` in `prepare`, and `run.rs`'s `check_and_prepare` moves `checked.notifier` into `PreparedRun`; no other bare `pub` item of `crates/orq-app/src` names an adapter item (the gate's GREEN judge found these two only, fact 4); `crates/orq-app/src/lib.rs` has one `pub use`, of the seven names; `crates/orq-arch/tests/entry_layer.rs` is as at 1719266; `crates/orq-arch/src/lib.rs` has `code_text`, `is_word`, `is_path_char` and `contains_bounded`, private, and no item named as in Frozen interface; `orq-cli`'s `[dependencies]` hold `orq-app`, `orq-platform`, `signal-hook` and `serde_json`; `docs/items` holds no other `item-099-` file.
  - Pre-RED gate (the orchestrating session, in a scratch clone with its own target folder, deleted afterwards). Done on 2026-12-13 at 1719266 on the first draft and, on the final state, at 9d2be8f: passed, with the results in facts 5 to 7. It built the RED and GREEN states as Behavior says and checked: `cargo fmt --check` clean on both; at 1719266 (facts 5 and 6), `cargo clippy --workspace --all-targets --locked -- -D warnings` clean on both and, at RED, `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` failed exactly criteria 1, 3 to 7, 9 to 12 and 14, with the controls (2, 8, 13, 15, 16 and 17) and every locked case passing; at 9d2be8f (fact 7), the RED ran clippy and the tests on `orq-arch` and `orq-app` only (the RED changes only `orq-arch`), with the same 11 failures; at GREEN, at both commits, clippy and the whole-workspace run passed (one-minute load below 10).
  - The RED adds the stubs to `crates/orq-arch/src/lib.rs`, after `exit_violations`: the two constants in their final form and the four functions in their final signatures, each returning `Vec::new()` with its parameters named with a leading `_` (the gate's stubs: 42 lines). It changes no other product code, so every locked case passes. It writes `crates/orq-arch/tests/app_surface.rs` (criteria 1 to 17), with the helpers of Acceptance criteria. It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`), and commits the tests, the stubs and the lock in one commit, `test: RED for item 099`.
  - The GREEN fills the four judges (Behavior), adds `NotifyProgram` and rewires its three uses in `orq-app`, and edits the docs. It runs `cargo fmt`, clippy and the affected tests with `--locked`: `cargo test -p orq-arch -p orq-app --locked`, and `cargo test -p orq-cli --locked` whole (`queue_notify.rs`, `run_merge_wait.rs` and the `run_*` cases drive `--notify` through the binary). Before committing it records `git diff --no-renames --numstat` without tests (for the PR body). If the added product lines times 1.44 exceed 1,000 (above 694 raw lines), it stops with no commit and reports. Otherwise it makes one commit.
  - After the merge, the orchestrating session records ADR-012's "Implementation at main" line in Hands-off, as for items 097 and 100, and drops item 097's L6 from the follow-ups, if listed there.

## Measured for this item

Facts 1 to 4 were read at 1719266 (main after items 098 and 118 merged) on 2026-12-13. Facts 5 to 7 are the pre-RED gate, run on 2026-12-13 in a scratch clone with its own target folder (deleted afterwards): facts 5 and 6 at 1719266 on the first draft, fact 7 at 9d2be8f (item 119 merged) on the final state this file describes.

1. Item 097's guard (`crates/orq-arch/tests/entry_layer.rs`, three cases) reads the `app` layer's `pub use` and `pub type` statements with whitespace folded. It refuses a `pub use` that holds `orq_adapter_`, `*` or ` as `, requires exactly one `pub use` that holds `orq_core`, grouped with exactly the seven names, and refuses a `pub type` that holds `orq_core` or `orq_adapter_`. It never reads `extern crate`, a `pub fn`, a field or another public item, and it does not know a name that a private `use` took from an adapter.
2. `orq-app`'s public items at 1719266: one `pub use` (the seven names, `lib.rs`); no `pub type`, `pub extern crate`, `pub const`, `pub static` or `pub trait`; two `pub enum` (`SessionCommand`, `RunEnd`) whose bodies name no adapter. Apart from the two items of fact 4, `rules.rs`, `queue.rs`, `read.rs`, `run.rs` and `evidence.rs` `use` adapter types (`GitCli`, `ItemFiles`, `QueueFile`, `ChildProcesses`, `ItemLockFiles`, `QueueLockFile`, `SystemClock`, `CommandNotifier`, `AgentCli`, `DraftCli`, `SESSION_MARKER`, `AnswerFiles`, `JournalFiles`, `SlotFiles`, `ShipcraftCli`, `GhCli`) in private fields, `pub(crate)` items and bodies.
3. The locked cases that touch the notifier: `crates/orq-app/tests/rules.rs` line 84 (`match notify_program(command, path) { Err(r) => r, Ok(_) => panic!(…) }`) and line 105 (`checked.notifier.is_none()`); `crates/orq-app/tests/queue_use_case.rs` line 67 (`refused(notify_program("orq queue", path))`, with `fn refused<T>(result: Result<T, Refusal>) -> Refusal`). No file of `crates/orq-cli` (source or test) calls `notify_program` or names `RunChecked` or `CommandNotifier`; two of its test names hold the words `notify_program` (`queue_notify.rs`, `run_merge_wait.rs`). `orq-cli`'s normal dependencies are `orq-app`, `orq-platform`, `signal-hook` and `serde_json`; it has no build-dependency.
4. The gate's GREEN judges, run on main's `orq-app` without the `NotifyProgram` change, gave exactly two messages: `CommandNotifier` in "the public field `notifier`" and in "the public function `notify_program`", both in `crates/orq-app/src/rules.rs`. So criterion 17 holds only with the GREEN's `orq-app` change.
5. The gate's first RED state at 1719266 (the 42 stub lines and the first `app_surface.rs`, 486 lines, without the six rows the review added): `cargo fmt --check` and clippy clean; `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast`: 1,388 passed and 11 failed over 342 test binaries, exactly criteria 1, 3 to 7, 9 to 12 and 14, each on its `assert_eq!` against an empty list. The six controls and `entry_layer.rs`'s three cases passed.
6. The gate's first GREEN state at 1719266: fmt and clippy clean; `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` (one-minute load about 8) passed 1,399 and failed 0 over 342 test binaries; 472 product lines added and 9 removed (without the `docs/architecture.md` line, added later).
7. The final state at 9d2be8f (item 119 merged; it changed only `crates/orq-app/src/json.rs` in `orq-app`, and the GREEN diff applied to it unchanged). RED (the same 42 stub lines, `app_surface.rs` at 494 lines): `cargo fmt --check` clean, clippy clean on `orq-arch` and `orq-app`, and `env -u ORQ_SESSION cargo test -p orq-arch -p orq-app --locked --no-fail-fast` passed 97 and failed 11, exactly criteria 1, 3 to 7, 9 to 12 and 14. GREEN: `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` clean; `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` (one-minute load about 5) passed 1,409 and failed 0 over 344 test binaries. `git diff --no-renames --numstat` against main without tests: 488 added and 10 removed with the docs; 486 added and 8 removed without them (`crates/orq-arch/src/lib.rs` 472 added; `crates/orq-app/src/rules.rs` 12 added and 6 removed; `queue.rs` and `run.rs` 1 and 1 each; `docs/adr/adr-012.md` and `docs/architecture.md` 1 changed line each). 488 x 1.44 = 702.72, under 1,000; 17 cases, under 24. Tests: 494 lines. With this file added to the clone's `docs/items`, `cargo test -p orq-adapter-item-files --locked` passed 84 and failed 0 (`repository_items_keep_loading_with_cards` among them).

## Behavior

### `orq-arch` (`crates/orq-arch/src/lib.rs`)

- The four judges of Frozen interface, over item 074's `code_text` of each file, with private helpers: the bare `pub` starts (`pub` with no word character before it, then a space, `&`, `[`, `*`, `:`, or a `(` that does not open `crate)`, `super)`, `self)` or `in `); the extent of a public item (choice 6), with brackets counted and `->` and `=>` not taken as closing; the bindings of a `use` tree (groups at any depth, `self`, `as` and globs, a leading `::` dropped); and bounded name matching (a name inside an `orq_adapter_…` path is that path's hit, not a second one). Each message names one finding; within a file the findings come in source order, and a `pub use` group gives one per binding.
- No other judge changes. `orq-arch`'s crate root keeps item 075's panic block, and the new code calls no `unwrap`, `expect` or `panic!`.

### `orq-app` (`crates/orq-app/src`)

- `rules.rs`: the new `NotifyProgram` (Frozen interface) above `notify_program`, which returns it around the `CommandNotifier` it built, with the same refusals; `notify_refusal` returns `Result<NotifyProgram, Refusal>` and reads `notifier.0.program()`; `RunChecked.notifier` is `Option<NotifyProgram>`.
- `queue.rs`: `prepare` maps each `notify_program("orq queue", path)` to `program.0` before `transpose()`. `PreparedQueue` and `QueueHandle` keep their private `CommandNotifier` fields.
- `run.rs`: `check_and_prepare` moves `checked.notifier.map(|program| program.0)` into `PreparedRun`.
- No text, refusal, order or exit code changes.

### Docs (in the GREEN commit)

Each is found by its words; if the words differ, the GREEN stops and reports.
- `docs/adr/adr-012.md`'s "Implementation at main" line gains, after "no crate calls `process::exit`, and `main` returns every exit code (see the cancel amendment).": "Item 099 widened `orq-arch`'s guard of `orq-app`'s public surface: no `pub extern crate`, no `pub use` of an adapter item, a whole crate, a glob, a renamed core item or a core name beyond the seven, no `pub type` of a core or adapter item, no adapter item in a public function, field or item, and an entry crate depends on no workspace crate but `orq-app` and `orq-platform`; `notify_program` and `RunChecked.notifier` carry `orq_app::rules::NotifyProgram`."
- `docs/architecture.md`, the rule that begins "An entry point adds no behavior.", after "(item 097); `orq-arch` checks it.": " `orq-app` hands an entry point no adapter item and no core name beyond its seven re-exports, and an entry crate depends on no workspace crate but `orq-app` and `orq-platform` (item 099)."

## Frozen interface

In `orq-arch` (library `orq_arch`, `crates/orq-arch/src/lib.rs`):

```rust
/// Item 099: the core names `orq-app` may re-export, each by its own name (item 097).
pub const APP_CORE_NAMES: [&str; 7] = [
    "PendingChoice",
    "QueueStop",
    "Refusal",
    "RefusalCode",
    "RunEvent",
    "merge_wait_minutes",
    "refusal_arg",
];

/// Item 099: the workspace crates an entry crate may depend on (ADR-012).
pub const ENTRY_WORKSPACE_DEPENDENCIES: [&str; 2] = ["orq-app", "orq-platform"];

/// Item 099: `(path, text)` of each source file of the app layer; one message per
/// `pub extern crate`.
pub fn app_extern_crate_violations(sources: &[(&str, &str)]) -> Vec<String>;

/// Item 099: `(path, text)` of each source file of the app layer; one message per binding a
/// `pub use` re-exports from the core or an adapter crate beyond `APP_CORE_NAMES` by their own
/// names, and per `pub type` that aliases a core or adapter item.
pub fn app_re_export_violations(sources: &[(&str, &str)]) -> Vec<String>;

/// Item 099: `(path, text)` of each source file of the app layer; one message per public
/// function, field, struct, enum, constant, static or trait and per adapter item it names.
pub fn app_adapter_type_violations(sources: &[(&str, &str)]) -> Vec<String>;

/// Item 099: the crates of the `entry` layer, and each workspace crate with its normal and
/// build dependencies; one message per entry crate and per workspace crate it depends on
/// other than `ENTRY_WORKSPACE_DEPENDENCIES`.
pub fn entry_dependency_violations(
    entry: &std::collections::BTreeSet<String>,
    crates: &std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
) -> Vec<String>;
```

The messages, one line each. `<path>` is the file's path as given; `<name>` is the text after `pub extern crate ` up to its `;` in code text (`orq_adapter_git as git`); `<alias>` is the `pub type`'s name. `<label>` is one of `the public function `<fn>``, `the public field `<field>``, `a public tuple field`, `the public struct `<n>``, `the public union `<n>``, `the public enum `<n>``, `the public constant `<n>``, `the public static `<n>`` or `the public trait `<n>``. `<item>` is the local name as written (`CommandNotifier`, or `Git` for `use orq_adapter_git::GitCli as Git;`), or the path from `orq_adapter_` to its last segment (`orq_adapter_git::GitCli`, a leading `::` dropped). A path that starts with a crate alias is given from the alias to its last segment (`notify::CommandNotifier` for `use orq_adapter_notify as notify;`), a raw-identifier alias as written (`r#Git`), and a name bound in a root group (`use {orq_adapter_notify::CommandNotifier};`) like any other.

```text
`<path>` has `pub extern crate <name>`, which hands an entry point a whole crate through orq-app (ADR-012, item 099). Fix: drop `pub`.
`<path>` has a `pub use` of <what>; orq-app re-exports only the core names of `APP_CORE_NAMES`, each by its own name (ADR-012, item 099). Fix: keep the item private to orq-app.
`<path>` has `pub type <alias>`, which aliases `<first>`, a core or adapter item orq-app does not re-export (ADR-012, item 099). Fix: keep the alias private to orq-app (`pub(crate)`).
`<path>` names the adapter item `<item>` in <label>, which an entry point reaches through orq-app (ADR-012, item 099). Fix: make it `pub(crate)`, or wrap the type in an orq-app type whose field is private.
`<crate>` (layer `entry`) depends on the workspace crate `<dependency>`; an entry crate depends on `orq-app` and `orq-platform` only (ADR-012, item 099). Fix: reach it through orq-app's use cases, or make it a dev-dependency if only tests use it.
```

`<what>` is the first that applies, in this order, with `<p>` the binding's full path (leading `::` dropped):
- `` `<p>::*`, a glob `` (a glob of the core or an adapter crate, `<p>` the path before `::*`);
- `` the whole crate `<p>` `` (a path of one segment: `orq_core`, `orq_adapter_git`, or `{self}` of one);
- `` `<p>`, an adapter item ``;
- `` `<p>` as `<local>` `` (a renamed core item);
- `` `<p>` `` (a core item whose last segment is not in `APP_CORE_NAMES`).

A root group (`pub use {…};`) is read like any other tree, and a `<p>` that starts with a crate alias (`use orq_adapter_notify as notify;`) is given with the crate's real name: `pub use notify::CommandNotifier;` gives `` `orq_adapter_notify::CommandNotifier`, an adapter item ``.

`<first>` is the first offending name in the alias's text: an `orq_core::` or `orq_adapter_` path (up to its last segment, generics cut), or a whole-word local name that a `use` took from an adapter crate, or from the core other than the seven.

In `orq-app` (`orq_app::rules`, `crates/orq-app/src/rules.rs`):

```rust
/// Item 099: a `--notify` program orq can run, as [`notify_program`] judged it. Its notifier
/// stays inside `orq-app`, so an entry point holds no adapter type.
#[derive(Clone)]
pub struct NotifyProgram(pub(crate) CommandNotifier);

pub fn notify_program(command: &str, path: &str) -> Result<NotifyProgram, Refusal>; // was Result<CommandNotifier, Refusal>

pub struct RunChecked {
    pub queue: Option<QueueSpec>,
    pub notifier: Option<NotifyProgram>, // was Option<CommandNotifier>
    pub item_lock: Option<ItemLockGuard>,
    // the private field of item 098 stays
}
```

Unchanged: every other public item of `orq-app` (`run_checks`, `session_refusal`, `Environment`, `RunRequest`, `check_and_prepare`, `PreparedRun`, `RunHandle`, `PreparedQueue`, `QueueHandle`, the read use cases, the documents and the seven re-exports); every other judge of `orq-arch` and its messages; `architecture/blueprint.toml`; every text, stream and exit code of `orq`. The tests call the four judges and the blueprint, read the app layer's sources and run `cargo metadata --no-deps`.

## Acceptance criteria (countable)

All 17 are `#[test]` functions in `crates/orq-arch/tests/app_surface.rs` (a new file), with the names given. Helpers: `repo_root()`, `layer_crates(root)` and `sources(root, crates)` as in `sources.rs`; `workspace_crates(root)`, the crate to normal and build dependencies map of `cargo metadata --no-deps` as `blueprint.rs` reads it; `LIB` = `crates/orq-app/src/lib.rs`, `RULES` = `crates/orq-app/src/rules.rs`; `extern_crate(path, name)`, `re_export(path, what)`, `type_alias(path, alias, first)`, `adapter_type(path, item, label)` and `dependency(crate, on)`, the five messages of Frozen interface; `set(names)`, a `BTreeSet<String>`. Each fixture is a Rust string, and each case compares the judge's whole result with `assert_eq!`.

1. `a_pub_extern_crate_is_refused`: `LIB` with `pub extern crate orq_core;`, `pub extern crate orq_adapter_git as git;` and `pub   extern\n  crate serde_json;` gives `extern_crate` for `orq_core`, `orq_adapter_git as git` and `serde_json`, in that order. Fails at RED: the stub gives none.
2. `a_private_extern_crate_passes` (control): `extern crate orq_core;`, `pub(crate) extern crate orq_adapter_git;` and `// pub extern crate orq_core;` give none.
3. `a_pub_use_of_an_adapter_item_is_refused`: `LIB` with `pub use orq_adapter_git::GitCli;` and `pub use ::orq_adapter_notify::{CommandNotifier, NOTIFY_TIMEOUT};`, and `RULES` with `pub use orq_adapter_journal::clock::SystemClock as Clock;`, give `re_export` for `` `orq_adapter_git::GitCli`, an adapter item ``, the two notify items, then `RULES`'s `` `orq_adapter_journal::clock::SystemClock`, an adapter item `` (an adapter item comes before a rename). Fails at RED.
4. `a_whole_crate_or_a_glob_re_export_is_refused`: `pub use orq_core;`, `pub use orq_adapter_git;`, `pub use orq_core::*;`, `pub use orq_core::status::*;`, `pub use orq_adapter_agent::{self};` and `pub use orq_core as core;` give, in order: the whole crate `orq_core`, the whole crate `orq_adapter_git`, `` `orq_core::*`, a glob ``, `` `orq_core::status::*`, a glob ``, the whole crate `orq_adapter_agent`, the whole crate `orq_core`. Fails at RED.
5. `a_renamed_core_re_export_is_refused`: `pub use orq_core::Refusal as AppRefusal;` and `pub use orq_core::{RunEvent, QueueStop as Stop};` give `` `orq_core::Refusal` as `AppRefusal` `` and `` `orq_core::QueueStop` as `Stop` ``. `RunEvent` passes. Fails at RED.
6. `a_core_name_beyond_the_seven_is_refused`: one multi-line `pub use orq_core::{…};` holding the seven, a `// the seven` comment, `QueueSpec,` and `status::StatusView,` gives `` `orq_core::QueueSpec` `` and `` `orq_core::status::StatusView` ``. Fails at RED.
7. `a_pub_type_alias_of_a_core_or_adapter_item_is_refused`: with `use orq_adapter_git::GitCli;` and `use orq_core::{QueueSpec, Refusal};`, the aliases `pub type Git = GitCli;`, `pub type Spec = QueueSpec;`, `pub type Ports = orq_core::RunPorts<'static>;` and `pub type Shipcraft = ::orq_adapter_shipcraft::ShipcraftCli;` give `type_alias` with `GitCli`, `QueueSpec`, `orq_core::RunPorts` and `orq_adapter_shipcraft::ShipcraftCli`. Fails at RED.
8. `the_seven_core_names_and_app_items_may_be_re_exported` (control): the seven in one group, `pub use crate::rules::{Environment, RunRequest as Request};`, `pub(crate) use orq_adapter_git::GitCli;`, `use orq_core::*;`, `pub use serde_json::Value;`, `use orq_core::Refusal;`, `pub type Checked = Result<RunChecked, Refusal>;`, `pub(crate) type Git = GitCli;` and `// pub use orq_core::QueueSpec;` give none.
9. `an_imported_adapter_type_in_a_pub_fn_is_refused` (today's `rules.rs` shape): with `use orq_adapter_notify::CommandNotifier;`, `pub fn notify_program(command: &str, path: &str) -> Result<CommandNotifier, Refusal> { CommandNotifier::new(path) }`, and in an `impl Holder` block a multi-line `pub fn notifier(&self, program: &CommandNotifier) -> Option<&CommandNotifier>`, gives `CommandNotifier` once for "the public function `notify_program`" and once for "the public function `notifier`". Fails at RED.
10. `an_adapter_path_or_renamed_import_in_a_pub_fn_is_refused`: with `use orq_adapter_git::GitCli as Git;`, `pub fn git() -> Git`, `pub fn shipcraft(cli: &orq_adapter_shipcraft::ShipcraftCli, git: &::orq_adapter_git::GitCli)` and `pub const fn draft(_: Option<Git>)` give, in order: `Git` (function `git`), `orq_adapter_shipcraft::ShipcraftCli` and `orq_adapter_git::GitCli` (function `shipcraft`), `Git` (function `draft`). Fails at RED.
11. `an_adapter_type_in_a_pub_field_is_refused` (today's `RunChecked` shape): with `CommandNotifier` and `ItemLockFiles` imported, `pub struct RunChecked { pub queue: Option<QueueSpec>, pub notifier: Option<CommandNotifier>, pub locks: std::collections::BTreeMap<String, ItemLockFiles> }` and `pub struct Wrapped(pub ItemLockFiles, pub(crate) CommandNotifier);` and `pub struct Refs<'a>(pub &'a CommandNotifier, pub (ItemLockFiles, u8), pub [ItemLockFiles; 2], pub ::orq_adapter_git::GitCli);` give, in order: `CommandNotifier` in "the public field `notifier`", `ItemLockFiles` in "the public field `locks`", then "a public tuple field" with `ItemLockFiles`, `CommandNotifier`, `ItemLockFiles`, `ItemLockFiles` and `orq_adapter_git::GitCli`. Fails at RED.
12. `an_adapter_type_in_a_pub_enum_const_static_trait_or_struct_is_refused`: with `use orq_adapter_agent::{AgentCli, SESSION_MARKER};`, the items `pub enum Runner { Agent(AgentCli), Nothing }`, `pub const MARKER: &str = SESSION_MARKER;`, `pub static DEFAULT_MARKER: &str = orq_adapter_agent::SESSION_MARKER;`, `pub trait Wiring { fn agents(&self) -> AgentCli; }` and `pub struct Generic<T = AgentCli> { inner: T }` give one message each, in order: `AgentCli` (enum `Runner`), `SESSION_MARKER` (constant `MARKER`), `orq_adapter_agent::SESSION_MARKER` (static `DEFAULT_MARKER`, once: the name inside the path is not a second hit), `AgentCli` (trait `Wiring`), `AgentCli` (struct `Generic`). Fails at RED.
13. `private_items_and_bodies_may_name_adapter_types` (control, today's `PreparedQueue` and `prepare` shape): a `pub struct` with a private `source: QueueFile` and a `pub(crate) notifier: Option<CommandNotifier>`, a `pub fn prepare` whose body calls `QueueFile::new()`, a `pub(crate) fn wire() -> CommandNotifier`, a private `fn private(_: QueueFile)`, `pub struct NotifyProgram(pub(crate) CommandNotifier);`, `pub struct Kept(pub(super) CommandNotifier, pub(in crate::rules) QueueFile);`, `pub(self) fn kept() -> QueueFile`, `pub fn named(_: MyQueueFile, _: QueueFileView)` (whole words only) and a commented `// pub fn old() -> CommandNotifier` give none.
14. `an_entry_crate_depends_on_orq_app_and_orq_platform_only`: entry `{orq-cli, orq-board}`; `orq-cli` depends on `orq-app`, `orq-platform`, `orq-core`, `orq-adapter-git`, `orq-app2` and `serde_json`, and `orq-board` on `orq-adapter-notify`, with every `orq-*` name a key of the map. The judge gives, in order: `orq-board` on `orq-adapter-notify`, then `orq-cli` on `orq-adapter-git`, `orq-app2` and `orq-core`. Fails at RED.
15. `an_entry_crate_may_use_crates_io_crates` (control): `orq-cli` on `orq-app`, `orq-platform`, `serde_json` and `signal-hook`, and an entry `orq-mcp` absent from the map, give none.
16. `the_workspace_entry_crates_depend_on_orq_app_and_orq_platform_only` (control): the blueprint's `entry` layer contains `orq-cli`, and `entry_dependency_violations(entry, &workspace_crates(root))` gives none.
17. `the_app_layer_sources_hand_out_no_adapter_and_no_other_core_name` (control): the `app` layer's sources include `RULES`; the three source judges together give none, the failure message listing every finding. At RED it passes vacuously on the stubs; at GREEN it passes only with `NotifyProgram` (fact 4).

At RED, criteria 1, 3 to 7, 9 to 12 and 14 fail (11); 2, 8, 13, 15, 16 and 17 are controls and pass (6).

### Locked cases changed in place

None.

### Locked cases removed

None.

### Locked cases the change could affect

None is expected to fail. The ones that hold this change:
- `crates/orq-app/tests/rules.rs` (item 093): `notify_program_names_a_relative_path` matches `Err(r)` or `Ok(_)` and `a_plain_run_takes_nothing` reads `checked.notifier.is_none()`, both unchanged with `NotifyProgram` (fact 3);
- `crates/orq-app/tests/queue_use_case.rs` (item 097): `an_unusable_notify_program_is_refused_for_orq_queue` compares two refusals through a generic `refused<T>`, and `a_queue_with_a_notify_program_gives_a_handle` and `the_prepared_queue_and_its_handle_can_move_to_a_thread` hold the handle and `Send`;
- `crates/orq-app/tests/run_checks_first.rs` (item 100) and every `orq-cli` case that passes `--notify` (`queue_notify.rs`, `run_merge_wait.rs`, the `run_*` cases): the same refusals in the same order, and the same notifier inside the run and the queue;
- `crates/orq-arch/tests/entry_layer.rs` (item 097): unchanged and passing, its list equal to `APP_CORE_NAMES`;
- `orq-arch` whole: item 074's layers (no new dependency), item 084's panic block (no `unwrap`, `expect` or `panic!` in the new code), item 091's OS-specific scan and item 081's exit scan (the fixtures are strings in `tests/`, which those scans do not read).

Which case covers which boundary: the extern crate form, with `as` and across lines, 1; private and commented forms, 2; an adapter item by path, in a group and renamed, across two files, 3; whole crates, globs and `{self}`, 4; a rename of an allowed name, 5; a name beyond the seven in a multi-line group with a comment, 6; `pub type` by imported name and by path, 7; what may be re-exported, 8; today's violation by an imported name, in a free function and a multi-line method, 9; a renamed import, full paths, `pub const fn`, 10; named and tuple fields, today's `RunChecked`, a reference, a tuple, an array and a full path after `pub` with no space, 11; the other public items, with a name inside a path counted once, 12; bodies, private, `pub(crate)`, `pub(super)`, `pub(self)` and `pub(in …)` items, whole-word names, 13; the dependency rule, 14 and 15; the real workspace, 16 and 17.

## Limits and open points for later items (not tested here)

- L1: the scans read code text, not Rust. A `/* … */` block comment, a string that holds `pub fn` or `use`, or a macro that expands to a public item can hide or fake a finding. Two tuple-field types also escape the bare `pub` starts: a qualified path (`pub <T as Tr>::X`, which code text folds to `pub<…`) and a function pointer (`pub fn(GitCli) -> X`, read as an unnamed `pub fn`). The real tree has none of these in `orq-app`. The scans resolve names within one file only: a name bound in another module and reached through `crate::`, `self::` or `super::` paths, a `use` inside a function or block, or a name brought in by a macro is not followed; these are limits of a code-text guard against accidental leaks, not an adversarial one, and the real `orq-app` tree has none of them.
- L2: an adapter item reached through a glob import (`use orq_adapter_git::*;`) has no local name the scan knows, so a public signature that names it bare passes. A later item could refuse adapter glob imports in `orq-app`.
- L3: a trait implementation (`impl From<CommandNotifier> for X`) or an inherent method of an adapter type is not a `pub` item in the text, so it is not judged. Neither exists in `orq-app`.
- L4: a public core type other than the seven in a signature (`QueueSpec`, `RunState`, `PendingView`) is allowed, as ADR-012 lets an entry point hold the values a use case returns; only its re-export by name is refused.
- L5: the dependency judge reads `cargo metadata --no-deps`, like the blueprint judge; a dependency hidden behind a feature that is off is not listed there either.

## Expected size

17 new test cases (criteria 1 to 17), 6 of them controls: under the caps of 24 and 40. At RED, 11 fail.

Product lines, measured by the pre-RED gate's final GREEN at 9d2be8f (fact 7): 486 added without the docs and 2 doc lines, 488, 702.72 at 1.44x. That is under the 1,000-line split rule, so no split (choice 2); the GREEN's size gate stops above 694 raw lines. Removed: 10. Tests: 494 lines, for information only.
