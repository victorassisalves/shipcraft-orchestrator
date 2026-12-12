# Item 093: a refusal holds its code as the enum `RefusalCode` and its `why` and `next` as fields, and the safety rules of `orq run`, `orq queue` and `orq answer` move to `orq-app` (plan A2, part 2 of 4)

Lane: behavior
Area: refusal, app, cli, argv, item-files, report, pending, queue, notify
Branch: item/093-refusal-kinds-and-rules

A new behavior of the core's and the application layer's interface, not a fix of shipped behavior; no command prints one byte more or less. Item 080 split ADR-012's move in four items (its choice 2); this is the second. Two changes, one per crate:
- In `orq-core`, item 082 gave a refusal a code as text (`code: &'static str`, `crates/orq-core/src/lib.rs:344-347` at 1ce31c3) and reads its `why` and `next` back from its text each time they are asked (`Refusal::why` and `next`, `lib.rs:382-399`). The phase 1 evaluation recommended that "RefusalCode becomes an enum with why/next held as fields, not parsed back from text" (the architecture plan). This item adds `orq_core::RefusalCode`, a closed enum of the codes, which `Refusal` holds; every product site gives a kind; `why` and `next` are filled once when the refusal is built. `code()`, `with_code`, `why()`, `next()` and the `refusal_code` constants keep their signatures and values, so item 082's locked cases and the `orq-error` document do not change.
- In `orq-app`, ADR-012 puts "the safety rules that do not depend on the entry point" in the application layer: "the `ORQ_SESSION` refusals, the `--notify` and `--queue` checks, the item lock's areas" (`docs/adr/adr-012.md`, Decision). They are in `orq-cli` today: the three session checks (`crates/orq-cli/src/main.rs:928-930` and 1652-1654, `answer.rs:33-34`), `notify_program` and `notify_refusal` (`main.rs:653-712`), `queue_refusal` (`main.rs:726-789`), `item_lock` (`main.rs:791-829`), `card_gate_refusal` (`main.rs:831-852`) and `draft_refusal` (`main.rs:854-873`), called in a fixed order by `run` (`main.rs:925-972`). This item moves them into `orq_app::rules` with an `Environment` value that says whether the process runs inside an agent session, and `orq-cli` calls them. ADR-012's "filter that drops answers dated after the clock" goes with the status use case in item 094, which reads the answers.

Status: draft by Claude, written with item 080 at 1ce31c3, before items 078, 079 and 080 merge. Unlike item 080, its size is estimated, not prototyped (Measured): the pre-RED gate of Process builds it on main after item 080 and measures it before the RED, as item 077's gate did. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012): it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. `RefusalCode`, `Refusal::kind`, `with_kind` and `orq_app::rules` are new interface, and their cases fail against stubs (`kind()` always `Refused`, `as_str` empty, `from_name` `None`, rules that refuse nothing); two source guards fail against today's code. Not a fix.
- choice 2: the enum is added, not swapped in. Item 082's locked `crates/orq-core/tests/refusal_codes.rs` uses the `refusal_code` constants as `&str` in a list it shares with the argument keys (`refusal_codes_and_document_names_are_frozen`, lines 166-218), calls `with_code("queue_file_invalid")` with a string literal and compares `code()` with literals (lines 220-265), and `crates/orq-adapter-item-files/tests/queue_refusal_codes.rs:125` compares `code()` with a `&str`. So the constants stay `&str`, `code()` stays `-> &str` (now `self.kind().as_str()`), and `with_code(&'static str)` stays, now reading the name: a name `RefusalCode::from_name` knows sets that kind, any other name leaves the kind as it was (criterion 5). The locked tests call `with_code` with two names only, `queue_file_invalid` and `git_failed` (`grep -rh 'with_code(' crates/*/tests` at 1ce31c3), both known, so the rule changes none of them. Every locked case passes unchanged; no product code calls `with_code` after this item (criterion 6), and its doc comment says it is kept for the locked cases. It is not `#[deprecated]`: the lint would fail clippy's `-D warnings` on those locked test files.
- choice 3: the variants are the codes `refusal_code` holds after item 078, in its order: `Refused`, `ArgumentNotUtf8`, `QueueFileMissing`, `QueueFileUnreadable`, `QueueFileInvalid`, `QueueFileInsideProject`, `GitMissing`, `GitFailed`, `JournalUnreadable`, `JournalMissing`, `ReportItemUnknown`, `AnswerInAgentSession`, `AnswersUnusable`, `AnswerIdUnknown`, `AnswerChoiceNotTaken` and `CommandDeadline` (item 078). `usage` is not a variant: no `Refusal` carries it (item 082, choice 7), and `refusal_code::USAGE` stays the usage document's code. The enum is `#[non_exhaustive]`, so item 087 (codes for `orq run` and `orq queue`) adds variants without breaking a reader, and `ALL` lists every variant once.
- choice 4: `why` and `next` are fields of the boxed `RefusalMeta`, filled where the text is made: `Refusal::new` stores the `one_line` texts it already computes; `Refusal::verbatim` reads them once from the tool's text, by the rule `why()` and `next()` apply today (the first line after the first that starts with `Why: `, then the first after it that starts with `Next: `; empty when absent), which item 082's locked `why_and_next_are_the_texts_of_their_lines` pins on odd tool texts. So nothing is read back from a refusal's text after it is built. For a refusal `new` builds, the stored value and today's parsed value are always equal (its text is exactly three lines), so no case can tell them apart; the locked cases hold the values.
- choice 5: the session check takes an `Environment`. ADR-012 says every entry point gets the `ORQ_SESSION` refusals "by calling the use case". `Environment::read()` reads the variable once (`orq_adapter_agent::SESSION_MARKER`); each entry point calls it and passes the value, and a test passes `Environment { agent_session: true }` without touching the process environment, which `unsafe_code = "forbid"` (`Cargo.toml:10-11`) keeps tests from setting. The three refusal texts stay the core's (`run_session_refusal`, `queue_session_refusal`, `pending_answer_session_refusal`).
- choice 6: which checks move and which stay. Every check that refuses with a `Refusal` moves: the session checks, `--draft`, `--queue`, `--notify`, the discovery card gate and the item lock, in `run_checks`, in today's order (`main.rs:926-972`: session, draft, queue, notify, card gate, item lock), which locked cases pin (`run_session_refusal.rs`, `run_draft_queue.rs`, `run_queue.rs`, `queue_notify.rs`, `run_item_lock.rs`, the card cases of `queue_card.rs`). What reads argv stays in the entry point: the usage lines and exit 2 (the flags' shapes, `--queue` with an item id that is not one, `is_item_id`, `main.rs:714-724`), and item 057's refusal of an argument that is not UTF-8 (`crates/orq-cli/src/argv.rs`), since another entry point has no argv. The signal handlers' installation and its refusal stay with the handlers (ADR-012; item 095 gives them a run handle).
- choice 7: the item lock's guard. Today `run` forgets it (`std::mem::forget(guard)`, `main.rs:962`) so the lock holds until the process exits. `run_checks` returns it in `RunChecked`, and `orq-cli` forgets it at the same place. A second entry point that runs in a long-lived process must not forget it; item 081 (a cancellable run) decides how a guard ends.
- choice 8: `notify_program` is public, because `orq queue` calls it for the queue file's `--notify` (`main.rs:1661-1672`, item 070) and its use case moves only in item 095. `clean` (`main.rs:302`) is copied into `rules.rs` as a private helper; `orq-cli` keeps its own for `worktree_kept` until item 095.
- choice 9: `orq-app` gains `orq-adapter-agent` (the marker's name), `orq-adapter-journal` (`ItemLockFiles`), `orq-adapter-notify`, `orq-adapter-shipcraft` and `orq-platform` (`create_private_dir`) as dependencies; the `app` layer allows `adapters` and `support` (item 080).
- choice 10: the guards. Criterion 6 reads every product source in `orq-arch`, where items 074, 084 and 091 keep the source rules that span crates. Criterion 13 reads `crates/orq-cli/src` beside item 080's criterion 11.
- choice 11: the order. After item 080 (the crate) and item 078 (`COMMAND_DEADLINE`, and the `with_code` sites of its `deadline_coded`), before item 094. Item 082's locked files and item 085's golden files do not change.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 2: `with_code` with an unknown name keeps the kind it had. The alternative keeps any text as today, through a variant that carries it, which leaves the set of codes open.
- (b) choice 5: the entry point reads the environment once and passes it, against `orq-app` reading `ORQ_SESSION` inside each rule.
- (c) choice 7: the item lock guard is returned and forgotten by `orq-cli`, until item 081.

The file is `docs/items/item-093-refusal-kinds-and-rules.md`, so the branch is `item/093-refusal-kinds-and-rules`. Run it with plain `orq run`, or a queue entry without `--draft`, from main once items 078 and 080 have merged and the pre-RED gate (Process) has amended this file if it had to.

Sources:
- AGENTS.md, `.shipcraft/briefs/red.md` and `green.md`; ADR-012 and its amendments, the third of them committed with item 080 (`adr-012-amendment-app-split.md`, item 080's Appendix A); item 080's doc (the split, choice 2).
- Items 082 (the codes, `why()` and `next()`, `refusal_codes.rs`, `queue_refusal_codes.rs`), 078 (`COMMAND_DEADLINE`), 073, 029 and 069 (the session refusals), 020 and 070 (`--notify`), 026 and 027 (`--queue` and the item lock), 049 and 050 (`--draft`), 052 (the card gate), 057 (argv), 074, 075, 084 and 091 (layers, panic block, OS-specific scan).
- Code read at 1ce31c3: `crates/orq-core/src/lib.rs:295-470`, every `.with_code(` in `crates/*/src` (14 sites: `orq-core`'s `pending.rs` 4 and `numbers.rs` 5, `orq-adapter-item-files`'s `queue_file.rs` 4, `orq-cli`'s `argv.rs` 1), `crates/orq-cli/src/main.rs:628-975` and 1637-1680, `answer.rs`, `crates/orq-adapter-notify/src/lib.rs:82-99`.

## Discovery card

- Problem:
  - A refusal's code is a free `&'static str` and its `why` and `next` are parsed back from its text on every call; and the rules that refuse a run, a queue or an answer live in `orq-cli`, so a second entry point would copy them.
- Success signal:
  - `RefusalCode` names every code once and reads its name back (criteria 1 and 2); a refusal's kind is `Refused` until a site sets one, and setting it changes nothing else (criteria 3 to 5); no product code calls `with_code` (criterion 6);
  - `orq_app::rules` refuses in an agent session for each command, checks a run in today's order and builds `--notify`'s program (criteria 7 to 12); `orq-cli` holds none of those rules (criterion 13);
  - every locked case passes unchanged, item 082's and item 085's included.
- Out of this item:
  - new codes for `orq run` and `orq queue` (item 087); the read use cases and the answer filter (item 094); the `run` and `queue` use cases and the final blueprint (item 095); how a long-lived process ends an item lock (item 081).
- Process:
  - Pre-RED gate (the orchestrating session or the RED, before writing a test): on main after items 078 and 080, in a scratch clone with its own target folder, it builds this item's GREEN as Behavior says and measures `git diff --no-renames --numstat` without tests after `cargo fmt`. If the product lines times 1.44 exceed 1,000, the rules (criteria 7 to 13) move to the next free item number and this file is amended before the RED. It re-reads every anchor of this file by its text: the 14 `with_code` sites plus item 078's (`deadline_coded` and its callers), the six rule functions and their order in `run`, and the three session checks; item 079 changes none of them, and item 080 moves none of them. It stops and reports if one is gone or differs.
  - The RED adds the stubs: in `crates/orq-core/src/lib.rs`, `RefusalCode` with its variants and `ALL` in their final form, `as_str` returning `""`, `from_name` returning `None`, `Display` writing `as_str`, `Refusal::kind` returning `RefusalCode::Refused` and `with_kind` returning `self`; in `crates/orq-app/src/rules.rs` (new, `pub mod rules;`), the types of the Frozen interface, `Environment::read` reading the variable, `session_refusal` returning `None`, `run_checks` returning `Ok` with every field `None`, and `notify_program` returning `CommandNotifier::new`'s result with its error as a bare `Refusal::new("orq", "", "", "")`; and the manifest entries of choice 9. The stub keeps today's `&str` code field, so `code()` and `with_code` behave as today and every locked case passes. It writes `crates/orq-core/tests/refusal_kinds.rs` (criteria 1 to 5), `crates/orq-arch/tests/refusal_kinds.rs` (criterion 6), `crates/orq-app/tests/rules.rs` (criteria 7 to 12) and `crates/orq-cli/tests/run_rules_source.rs` (criterion 13). At RED, criteria 3 and 12 pass (controls: a bare refusal is `Refused`; the stub refuses nothing on a plain run) and the other 11 fail; every locked case passes. The RED runs `cargo fmt`, clippy, `shipcraft red` (no `--fix`) and commits `test: RED for item 093`.
  - The GREEN fills the enum and the fields, switches every `with_code(refusal_code::X)` in product code to `with_kind(RefusalCode::X)`, moves the rules, rewires `orq-cli`, runs `cargo fmt`, clippy and the affected tests (`orq-core`, `orq-app`, `orq-arch`, `orq-adapter-item-files`, and in `orq-cli` the `run_*`, `queue*`, `answer*`, `json_*`, `argv_utf8` and `closed_streams` files), records the size gate (stop above 694 raw lines) and makes one commit.

## Measured for this item

Estimated at 1ce31c3 from the code that moves (no prototype; the pre-RED gate measures):
1. The enum, its three functions, `Display`, `kind`, `with_kind`, the two fields and the changed `why`, `next`, `new` and `verbatim`: about 120 lines in `lib.rs`; the 14 sites (plus item 078's, about 6) change one line each: about 20 added, 20 removed. About 140.
2. The rules: the six functions of `main.rs:653-873` (about 220 lines), the three session checks, `run_checks` built from `main.rs:925-972` (about 50), the types and `Environment` (about 45), `clean` (6): about 320 in `orq-app`; `orq-cli` about 25 added (the calls) and about 280 removed; manifests about 7, `Cargo.lock` about 5; docs about 8 (ADR-012's line, `docs/architecture.md`'s paragraph). About 365.
3. In all about 505 to 555 product lines, about 730 to 800 at 1.44x.

## Behavior

### `orq-core` (`crates/orq-core/src/lib.rs`)

- `RefusalCode::as_str` is the `refusal_code` constant of the same name (`Refused` → `refused`, `ArgumentNotUtf8` → `argument_not_utf8`, …, `CommandDeadline` → `command_deadline`); `from_name(name)` is the variant whose `as_str` equals `name` exactly, else `None`; `Display` writes `as_str`; `ALL` lists the variants in choice 3's order.
- `Refusal` holds a `RefusalCode` (default `Refused`) and `why` and `next` (choice 4) in `RefusalMeta`. `code()` is `kind().as_str()`. `with_kind(k)` sets the kind; `with_code(name)` sets `from_name(name)` when it is `Some`, else changes nothing. `why()` and `next()` return the fields. Text, `by`, `what`, `args`, `Display` and equality rules do not change (two refusals with different kinds are not equal, as with different codes today).
- Every `.with_code(refusal_code::X)` in `crates/*/src` (outside `with_code`'s own definition) becomes `.with_kind(RefusalCode::X)`, with no other change.

### `orq-app` (`crates/orq-app/src/rules.rs`, new; `pub mod rules;` in `lib.rs`)

- `Environment::read()`: `agent_session` is whether `SESSION_MARKER` is set (`std::env::var_os(..).is_some()`, as the three checks read it today).
- `session_refusal(command, env)`: `None` unless `env.agent_session`; then `run_session_refusal(SESSION_MARKER)`, `queue_session_refusal(SESSION_MARKER)` or `pending_answer_session_refusal(SESSION_MARKER)` for `Run`, `Queue` and `Answer`.
- `run_checks(request, env)`: the body of `run` from `main.rs:927` to 972, in its order: the run session refusal; `draft_refusal`; `queue_refusal` when `queue` is set; `notify_refusal` when `notify` is set; `card_gate_refusal` when the queue check passed; `item_lock` when the queue check passed, its guard returned in `item_lock`. `RunChecked.queue` is the queue file's spec. The six functions move as they are (`notify_refusal`, `queue_refusal`, `item_lock`, `card_gate_refusal` and `draft_refusal` private, `notify_program` public), with `BASE` read as `orq_core::BASE_BRANCH` and `SystemClock` as `orq_adapter_journal::SystemClock` (item 080).
- No text, order or code of any refusal changes.

### `orq-cli`

- `run` keeps its argv parsing and usage, then, for a write run, calls `orq_app::rules::run_checks(&RunRequest { … }, &Environment::read())`; on `Err(refusal)` it says the refusal and exits 1 as today; on `Ok`, it forgets `item_lock`'s guard, and uses `queue` and `notifier` where it used them. `queue` calls `session_refusal(SessionCommand::Queue, …)` where it checked the variable, and `notify_program` from `orq_app::rules`; `answer` calls `session_refusal(SessionCommand::Answer, …)` and refuses it through `refuse("answer", json, …)` as today.
- The six functions, the three variable reads and the three session refusal imports leave `orq-cli`. `SESSION_MARKER` stays imported for `with_session_marker` in `run_item` (wiring, item 095).

### Docs (in the GREEN commit)

- `docs/adr/adr-012-amendment-app-split.md`'s "Implementation at main" line names item 093 as implemented; ADR-012's line gains "item 093 made the refusal code an enum and moved the safety rules". `docs/architecture.md`'s paragraph under Planned layers drops "and checks the `ORQ_SESSION`, `--notify` and `--queue` refusals". Each found by its text; if a text differs, the GREEN stops and reports.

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

6. `product_code_gives_a_kind_not_a_name`: each file is read as code, each line cut at its first `//` (as `orq-arch`'s private `code_text` does), so a comment or a doc comment, `with_code`'s own among them, never counts; no file is exempt. No line of any file contains `.with_code(`, and exactly one line of all the files contains `pub fn with_code(` (today in `crates/orq-core/src/lib.rs`; found by its text, not its path, so item 088's split of that file needs no change here). A failure message names each file and line. Fails at RED: the 14 sites of Sources plus item 078's, wherever 078 put them (its commit-stage deadline refusal and `deadline_coded` add `.with_code(refusal_code::COMMAND_DEADLINE)`, some in `crates/orq-core/src/lib.rs` itself, which an exemption of the file that defines `with_code` would have let pass).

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

None is expected to fail. The ones that hold this change: item 082's `crates/orq-core/tests/refusal_codes.rs` (the constants, `with_code` with literals, `code()`, `why()` and `next()` on odd tool texts, the report and answer refusals' codes) and `crates/orq-adapter-item-files/tests/queue_refusal_codes.rs`; item 078's deadline cases (`command_deadline`); item 085's golden `orq-error.json` and item 082's `json_errors.rs`, `answer_json.rs` and `argv_utf8.rs`; the order and texts of `orq run`'s refusals in `run_session_refusal.rs`, `run_session_marker.rs`, `run_draft.rs`, `run_draft_queue.rs`, `run_queue.rs`, `run_item_lock.rs`, `run_item_lock_since.rs`, `run_start_areas.rs`, `queue_card.rs` and the `--notify` cases of `run_merge_wait.rs` and `queue_notify.rs`; `orq queue`'s and `orq answer`'s session refusals in `queue.rs` and `answer.rs`; item 080's `app_documents_source.rs`; `orq-arch` whole (the new dependencies of `orq-app` stay within its layer's rules; `rules.rs` uses `orq_platform::create_private_dir`, not `std::os`).

## Limits and open points for later items (not tested here)

- L1: `with_code` stays for the locked cases (choice 2); a later item that changes those files may retire it.
- L2: `RunChecked` carries adapter types (`CommandNotifier`) that the entry point names until item 095 wraps them.
- L3: the guard of criterion 13 reads names; item 095 moves the entry's source rules to `orq-arch`.
- L4: criteria 8 to 11 reach the checks that need no files; the draft, card gate and item lock checks are held by the locked binary cases above.
- L5: criterion 6 cuts each line at its first `//`, so a `.with_code(` call after a string literal holding `//` on the same line would pass it; no site at 1ce31c3 has one, and review keeps it so.

## Expected size

13 new test cases (criteria 1 to 13) and no locked case changed: 13, under the caps of 24 and 40. At RED, 11 fail and 2 pass (controls).

Product lines, estimated (Measured): about 505 to 555, about 730 to 800 at 1.44x, under the 1,000-line split rule; the pre-RED gate measures it and the GREEN's gate stops above 694 raw lines. Tests: about 300 lines, for information only.
