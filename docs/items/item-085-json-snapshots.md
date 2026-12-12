# Item 085: a snapshot test pins the bytes of the five v1 JSON documents (`orq-status`, `orq-pending`, `orq-report`, `orq-error`, `orq-answer`)

Lane: mechanical
Area: json, status, pending, report
Branch: item/085-json-snapshots

A mechanical change to the tests and docs only. The desktop app reads the five v1 documents orq prints under `--json` today, and ADR-012 says a v1 document only gains keys (`docs/adr/adr-012.md:33`). Nothing checks that rule as a whole: each existing test checks some values or a schema table of one document (fact 5), so a renamed key outside those tables, a changed type of a key that is null in every fixture, or a changed text, passes. This item adds one test file, `crates/orq-cli/tests/json_snapshots.rs`, with five cases. Each runs the real `orq` binary on fixed inputs and compares what it prints on stdout, byte for byte, with one golden file per document under `crates/orq-cli/tests/fixtures/json-v1/`, after three fixed replacements (the case's folder, the binary's path, and the clock time `orq answer` records). A `README.md` beside the golden files states the rule. A dated ADR-012 amendment says item 085 creates the snapshot now and item 080 keeps it passing; spec-04 names it. No product code changes, so there is no RED, no lock and no new interface: the five cases pass on main as it is (fact 6).

Status: draft by Claude. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012): it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is mechanical. AGENTS.md puts a change that "changes no behavior" on the mechanical lane. This item adds tests that pass on main as it is (fact 6) and changes no file under `crates/*/src`. A RED needs a failing test, and nothing here fails before the change, so the behavior lane has no RED to write. Shipcraft's hook judges a commit against open locks only (Shipcraft's spec, "What the hook judges"; tests added outside a lock "become contract at the next RED"), so a commit that adds a test file with no lock open passes it. The repository has no earlier commit that adds a new test file without a lock (fact 8); item 067 L6's tests-only commit (2447167) changed existing test files on this lane. Open decision (a).
- choice 2: no seam for the clock, so no product change. Only one value of the five documents comes from orq's clock: `orq answer`'s `answer.at` (`crates/orq-cli/src/answer.rs:46`, `crate::SystemClock.now()`). The other times come from the fixed journal, answers and lock files (fact 3). The test checks that `answer.at` parses as a `Timestamp` not earlier than the time the case read before it ran `orq`, then replaces that one value with `<now>` before the comparison. A seam (an environment variable or a flag that fixes the clock) would be new product behavior, a RED and a GREEN, and an input a person could set by mistake in the shipped binary. Open decision (b).
- choice 3: the test runs the binary. `orq-cli` has no library target (`crates/orq-cli/Cargo.toml:9-11`, one `[[bin]]`), so a test cannot call `status_json`, `view_json`, `report_json`, `error_json` or the `orq-answer` builder, which are private to the binary (fact 1). Every existing `orq-cli` test runs the binary too. It also makes the test independent of where the builders live, which is what item 080 needs (choice 9).
- choice 4: three replacements, no other normalization. In stdout, a command's `text` first drops the shell quoting orq gives an argument that holds the binary's path or the case's folder (a path with a space or an apostrophe), then the canonical path of the binary becomes `<orq>`, then the case's canonical folder becomes `<root>`, then (for `orq-answer` only) the quoted `answer.at` value becomes `"<now>"`. Every other byte is compared as printed: indentation, key order, the final newline. A case first asserts that the folder holds no `"`, `\` or control character, so its JSON form equals its text form and a plain text replacement is exact (Limits, L4).
- choice 5: one golden file per document, five cases, one fixture per case. `orq-status`, `orq-pending`, `orq-error` and `orq-answer` share one queue fixture (`mixed`: one project, five items in four reasons, one answer on file); `orq-status` adds a held item lock and a held run lock; `orq-report` uses the two journals and the Shipcraft rows the locked report tests already use (`journal-numbers.jsonl`, `journal-real.jsonl`, `shipcraft-report.jsonl`, `shipcraft.toml`, read with `include_str!` and never changed). The fixtures fill every object a document has, as far as a fixed fixture can without a live process, GitHub or a second session (the Coverage map lists what stays null and which locked test pins it).
- choice 6: `orq-error` is snapshotted once, as a refusal with four `args` (`orq answer q.toml p1/903/branch_exists hold --json`, code `answer_choice_not_taken`). The usage form (code `usage`) has the same keys with the same types (`why` and `next` are empty strings, `args` is `{}`; item 082, choice 7), and `crates/orq-cli/tests/json_errors.rs` pins it by value. One golden file per document, as the plan asked.
- choice 7: no write mode in the test. A test that writes its own golden files when a variable is set never fails for a session that sets it. On a mismatch, the case writes what orq printed to `<CARGO_TARGET_TMPDIR>/<schema>.seen.json` and its failure names that path and the README. A person or a RED compares the two and edits the golden file by hand. The first golden files are made once by the session of this item (Change, step 2) and checked against the SHA-256 sums of fact 6.
- choice 8: the rule lives in three places that agree: the README beside the golden files (the full text, Change step 3), the test's module comment, and spec-04's line on JSON output (Change, step 5). The README says who may edit a golden file: only the RED of a behavior item, by hand, in the files of the documents that print what it changes, for a key it adds or a value it changes (a text or a wording, for example a refusal's `why` or `next`, or `orq-answer`'s `text`), so the lock then holds the new bytes and the case fails until the GREEN. ADR-012 freezes keys and types, not wording (`docs/adr/adr-012.md:33`), and the golden files also pin text values (`orq-error`'s `what`, `why`, `next`, `text` and `lines`, `orq-answer`'s `text`, pending's `command.text`, status's `stale_base_detail`), so a rewording is ordinary behavior work. Never a rename, a removal or a type change: those break v1. A GREEN, a mechanical item and item 080 never edit a golden file.
- choice 9: the ADR text. ADR-012 is not edited, as the 082 amendment did not edit it. A new dated amendment, `docs/adr/adr-012-amendment-json-snapshots.md` (Change, step 4), says: item 085 adds the snapshot of the five documents before item 080; item 080 moves the builders with this test passing and the golden files unchanged, and writes no snapshot test of its own; this replaces "a snapshot test of the three documents guards this when they move" (`docs/adr/adr-012.md:33`) and "Its snapshot test covers five documents, not three" (`docs/adr/adr-012-amendment-json-errors.md:14`). `docs/README.md` lists it (Change, step 6). The amendment goes in this item's commit, not before it, so it never names a test that is not on main yet.
- choice 10: the Area line is `json, status, pending, report`: `json`, the name item 082 gave the documents (item 082, choice 13), and the three area names earlier items that changed these documents declared (028 `cli, queue`; 041 and 054 `report, shipcraft, cli`; 051 `report`; 053 and 066 `pending`; 064 `status, pending, cli`; 069 `pending, queue, status, journal, cli`), the document-related subset of item 082's list. The item adds files only: a test file, a folder of golden files, an ADR amendment, and changes one line of spec-04 and one table row of `docs/README.md`. An item that changes a v1 document must change a golden file here, so it must not run beside this one; those area names keep it apart whether a later item declares `json` or the older names, and the README asks an item that changes a v1 document to declare `json`. It does not need `cli`: no file under `crates/orq-cli/src` changes. Items 083 (`Area: *`) and 077 and 091 (`cli`, `arch`, ...) touch no file of this item; item 083's `Area: *` already keeps it from running beside any item. Item 086 (fixtures) changes `crates/orq-cli/tests/fixtures/run_support.rs`'s `init_at`, which these cases call; it turns off git's maintenance and changes no byte these cases print (fact 7).
- choice 11: the order. It depends on nothing and can run from main now. It must merge before item 080, which keeps it passing (choice 9), and before any item that changes a v1 document. Item 086 may run before or after it; its change applies either way, because `init_at` covers this item's test with no edit, but its draft counts 99 test files that include `run_support.rs`, and if this item merges first `json_snapshots.rs` makes it 100, so item 086 counts again at its base.
- choice 12: not a fix of shipped behavior: no `Fixes release:` line (the mechanical lane refuses it anyway, `crates/orq-adapter-item-files/src/lib.rs:353-357`).

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR and can be reversed by a later item):
- (a) choice 1: the lane. These tests and golden files are not in a lock when they land, so until a RED touches them only review and the README keep a later GREEN from editing a golden file. The alternative, a behavior item, has no failing test to lock. Recommended: as taken; a later behavior item that adds a key brings the files it changes into its lock.
- (b) choice 2: no clock seam. `<now>` hides the value of `answer.at`, not its key or its form, which the case checks. The alternative, an `ORQ_NOW`-style input, is product behavior for a test's sake.
- (c) choice 4: key order and indentation are part of the bytes. A reader must not depend on them (they are `serde_json`'s pretty form with sorted keys, fact 4), but turning on `serde_json`'s `preserve_order` feature anywhere in the workspace would reorder every document and fail all five cases. Recommended: as taken; such a change is the owner's call and rewrites the five files in its own PR.
- (d) choice 6: one `orq-error` golden file. A sixth file for the usage form would pin the empty `why`, `next` and `args` of exit 2 by bytes.
- (e) a key-floor check: a case could hold the list of every v1 key path and type and refuse a golden file that loses one, so a hand edit that drops a key from a golden file fails too. Not taken: the list would repeat the golden files, and review plus the README cover it.

The file is `docs/items/item-085-json-snapshots.md`, so the branch is `item/085-json-snapshots`. Run it with plain `orq run`, or a queue entry without `--draft`, from main.

Sources:
- AGENTS.md (the Shipcraft block: the lanes; format and lint), `.shipcraft.toml` (`test_globs = ["crates/*/tests/**"]`), Shipcraft's spec ("GREEN may add tests", "What the hook judges").
- ADR-012 (`docs/adr/adr-012.md:33`: v1 documents only gain keys; the snapshot of three documents) and its amendment (`docs/adr/adr-012-amendment-json-errors.md:14`: item 080's snapshot covers five).
- spec-04 (`docs/specs/spec-04-cli.md:26-27`: JSON output and the `orq-error` document; 20, 22-24: the four commands).
- Items 019 (`orq report --json`), 028 (`orq status --json` and its schema table), 053 (`orq pending --json`), 064 (held item locks in status), 069 (answers), 082 (`orq-error`, `orq-answer`, `answers`; its Area name `json`), 075 (the form of a mechanical item).
- Code read at cc7d87c:
  - `crates/orq-cli/src/main.rs`: `SystemClock` 85-91, `report` 1045 (prints at 1076), `delivery_json` 1257, `report_json` 1277, `outside_waits_json` 1294, `status` 1385 (prints at 1406), `item_status_json` 1763, `slot_json` 1807, `status_json` 1820, `refuse` 1914, `usage_error` 1938, `error_json` 1957, `show_json` 1982, `show` 1988;
  - `crates/orq-cli/src/pending.rs`: the program path 105, prints at 110, `entry_json` 129, `answer_json` 174, `view_json` 183;
  - `crates/orq-cli/src/answer.rs`: the clock 46, the program path 48, the `orq-answer` document 61-67;
  - `crates/orq-core/src/status.rs:5-6`, `crates/orq-core/src/pending.rs:7-10`, `crates/orq-core/src/lib.rs:331-332` (the schema names and versions);
  - `crates/orq-cli/Cargo.toml:9-11` and 30.
- Tests read at cc7d87c: `crates/orq-cli/tests/fixtures/run_support.rs` (`Case`, `clean_command`, `init_at`, `child_path`), `status.rs` (`table` 593), `pending.rs` (`check_schema` 728), `pending_evidence.rs` (`check_schema` 222), `status_held_locks.rs` (the held item lock, 80-93), `report.rs` and `report_outside_waits.rs` (the journal and Shipcraft fixtures), `answer_json.rs` and `json_errors.rs` (item 082).

## Discovery card

- Problem:
  - The desktop app reads `orq status`, `orq pending`, `orq report`, `orq answer --json` and the `orq-error` document now, and builds against their v1 keys. ADR-012 says a v1 document only gains keys, but no test holds a whole document: a renamed key that no schema table lists, a key whose type changes where every fixture has it null, or a changed text passes the suite (fact 5).
  - Item 080 will move the five builders into `orq-app`. ADR-012 asks for a snapshot test to guard that move, and none exists.
- Success signal, with the real binary and real files:
  - `cargo test -p orq-cli --locked --test json_snapshots` passes on main with this item, five cases (criterion 1);
  - a key added to, renamed in or retyped in any of the five builders fails the case of each document that prints it, and only those (`crate::pending::answer_json`, `pending.rs:174`, is shared: it feeds `orq-pending`'s entry `answer` and `orq-answer`, `answer.rs:65`), and names the file of what orq printed (fact 6); a one-byte edit of a golden file fails exactly its case (criterion 4);
  - three runs in a row give the same bytes (criterion 2).
- Out of this item:
  - a clock seam (choice 2, open decision (b));
  - a key-floor check (open decision (e));
  - the keys no fixed fixture fills (Coverage map; Limits, L1);
  - moving the builders (item 080).
- Process:
  - Before the run, the orchestrating session commits this file on main as docs, after `cargo test -p orq-adapter-item-files --locked` passes with it in `docs/items/`.
  - One mechanical session (`crates/orq-core/src/pr/item.rs:8-55`) makes Change's steps 1 to 6, runs `cargo fmt`, the clippy command of AGENTS.md and the tests of criterion 6 in one run, and makes one commit, `test: item 085, the five v1 JSON documents are pinned by golden files`.

## Measured for this item

Measured in a scratch clone with its own target folder, deleted afterwards, with the pinned toolchain, at fd37197 and again at cc7d87c (main when this file was written).

1. The builders. `orq-status` is `status_json` (`crates/orq-cli/src/main.rs:1820`, with `item_status_json` 1763 and `slot_json` 1807), `orq-pending` is `view_json` (`crates/orq-cli/src/pending.rs:183`, with `entry_json` 129 and `answer_json` 174), `orq-report` is `report_json` (`crates/orq-cli/src/main.rs:1277`, with `delivery_json` 1257 and the optional key of `outside_waits_json` 1294), `orq-error` is `error_json` (1957, through `refuse` 1914 and `usage_error` 1938), and `orq-answer` is the `json!` of `crates/orq-cli/src/answer.rs:61-67`. All five print `serde_json::to_string_pretty` and one newline on stdout (`main.rs:1076`, 1406 and 1983; `pending.rs:110`). All are private to the binary (choice 3).
2. What varies between runs. With fixed files, three values do: the case's folder (it holds a time and a process id, `run_support.rs`'s `Case::new`), in every path; the binary's canonical path, in `orq-pending`'s `command.argv` and `command.text` (`pending.rs:105`); and `orq-answer`'s `answer.at`, the clock (`answer.rs:46`). Nothing else: no commit id of the fixture repositories appears in any of the five (the prototype passed with commits made at the current time and, before that, with fixed commit dates), and no `pid`, `alive` or `session_dir` of a live process (the slots are free).
3. The times in the documents come from the fixed files: the journal rows (`2026-01-05T10:00:00.000Z` and the two after it, and the dates of the two reused journals), the answer on file (`at` `2026-01-05T10:10:00.000Z`), and the `since` of the two lock files.
4. Key order. `serde_json` is built without `preserve_order` (`cargo tree -e features -i serde_json`: features `default` and `std` only), so every object prints its keys sorted, with two-space indentation.
5. What the existing tests check. `status.rs`'s `table` (593), `pending.rs`'s `check_schema` (728) and `pending_evidence.rs`'s `check_schema` (222) check that listed keys exist with listed types, and allow extra keys; `report.rs`, `report_outside_waits.rs`, `answer_json.rs` and `json_errors.rs` compare chosen parts by value. None compares a whole document, so none fails on a renamed key it does not list or on a changed text it does not read.
6. The prototype: the test of Change step 1, exactly as written there, at cc7d87c (the last two lines of its module comment were reworded after review, comments only; `cargo fmt --check` passes on the file as written now).
   - `cargo test -p orq-cli --locked --test json_snapshots`: 5 passed, three runs in a row, with the same five golden files. `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` pass.
   - The golden files it made (lines; SHA-256):
     - `orq-status.json`: 295; `2a12a47410d8d00ae75da0e5e75f2089c8d6f986443222470fedccda7e95fb3d`
     - `orq-pending.json`: 162; `093f8a077dd73683649ce6454384f230c5ed956dea6ab4df379995dfee47eaf4`
     - `orq-report.json`: 949; `482f5e0b4ecdef7af443838c8d234025eaf4a9561f3e94586e516266c573c275`
     - `orq-error.json`: 22; `ed1c4435b07ac36a5b3c66d0820d2c8f51e384668a00c0c54d35a0c65ac466be`
     - `orq-answer.json`: 12; `4df5d1c2f62f0b4f8172067466b1448f5cdf9947da2a462101e19bdbc383d7c6`
   - Mutations, one at a time, each undone after: a new key `"extra"` in `entry_json`; `item_locks_error` renamed in `status_json`; `skipped_lines` given another type in `report_json` (a count for the array); `lines` renamed in `error_json`; a new key `"x"` in the `orq-answer` document. Each fails exactly the case of its document and passes the other four (none touches `answer_json`, which two documents share); the failure names `<target tmp>/<schema>.seen.json`.
   - `cargo test --workspace --locked` with `ORQ_SESSION` unset, with this item's test and golden files added: 1,173 passed, 0 failed.
   - Key paths the golden files hold (object keys, arrays walked): `orq-status` 83, `orq-pending` 37, `orq-report` 136 (it has `outside_waits`, a fix round, recorded locks, a Shipcraft item with a PR, and skipped lines 4 and 9), `orq-error` 15, `orq-answer` 9.
7. Item 086's draft adds `maintenance.auto false` to the fixtures' `init_at`. That writes only git config; none of the five documents reads git config, so the golden files do not change (by reading; not run with 086's change).
8. `git log --diff-filter=A -- 'crates/*/tests/*.rs'`: every commit on main that adds a test file also adds a file under `.shipcraft/locks/`. This item is the first to add one on the mechanical lane (choice 1).

## Choices

1. Why no behavior changes (choice 1). No file under `crates/*/src`, no `Cargo.toml`, no `Cargo.lock` and no existing test changes. The new cases read `orq`'s output; they add no input to it. The ADR, spec and README lines state a rule that ADR-012 already holds and name the test.
2. Why the binary path is replaced before the folder. The binary lives in the target folder, which is not under the case's folder, so the order does not matter today; replacing the longer, more specific path first keeps it right if a target folder is ever put under the case's.
3. Why `orq-report`'s stderr is not checked. It holds the notices of the journal's two skipped lines and Shipcraft's three (`report.rs`'s `notices`, `report_outside_waits.rs`'s `SN`), which are text, not the document, and are pinned by value there. The four other cases assert an empty stderr, which item 082 requires under `--json`.

## Change

1. Add `crates/orq-cli/tests/json_snapshots.rs` with exactly this content (it is the file of fact 6):

   ```rust
   //! Item 085: the five v1 JSON documents orq prints, byte for byte, against the golden files
   //! in `fixtures/json-v1/`. A v1 document only gains keys (ADR-012): a key is never renamed,
   //! removed or given another type. Only a behavior item's RED edits a golden file, by hand, for
   //! a key it adds or a value it changes (`fixtures/json-v1/README.md`).
   #[path = "fixtures/run_support.rs"]
   #[allow(dead_code)]
   mod support;
   use orq_core::Timestamp;
   use serde_json::{Value, json};
   use std::fs::{self, OpenOptions};
   use std::os::unix::fs::PermissionsExt;
   use std::path::{Path, PathBuf};
   use std::process::{Command, Output};
   use support::{Case, text};

   const BIN: &str = env!("CARGO_BIN_EXE_orq");
   const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/json-v1");
   const T0: &str = "2026-01-05T10:00:00.000Z";
   const T1: &str = "2026-01-05T10:05:00.000Z";
   const T2: &str = "2026-01-05T10:10:00.000Z";
   const NUMBERS: &str = include_str!("fixtures/journal-numbers.jsonl");
   const REAL: &str = include_str!("fixtures/journal-real.jsonl");
   const SHIPCRAFT_ROWS: &str = include_str!("fixtures/shipcraft-report.jsonl");
   const SHIPCRAFT_CONFIG: &str = include_str!("fixtures/shipcraft.toml");
   const ROOT: &str = "<root>";
   const ORQ: &str = "<orq>";
   const NOW: &str = "<now>";

   fn start(i: &str, p: &str, at: &str) -> Value {
       json!({"v":1,"kind":"start","item":i,"phase":p,"attempt":1,"agent":"codex","model":"gpt-6.1-sol","effort":"medium","at":at,"pack":"none","red_commit":null,"lock":null})
   }
   fn end(i: &str, p: &str, at: &str, result: &str) -> Value {
       json!({"v":1,"kind":"end","item":i,"phase":p,"attempt":1,"at":at,"result":result,"exit":0,"timed_out":false,"session":null,"tokens":{"input":100,"cache_read":40,"cache_write":0,"output":10,"reasoning":2},"cost_usd":null,"red_commit":null,"lock":null})
   }

   struct Fixture {
       c: Case,
       p1: PathBuf,
       q: PathBuf,
   }
   impl Fixture {
       fn new(name: &str) -> Self {
           let c = Case::new(&format!("item085-{name}"));
           let p1 = c.root.join("p1");
           let f = Self {
               q: c.root.join("queues/q.toml"),
               p1,
               c,
           };
           f.c.init_at(&f.p1);
           fs::create_dir_all(f.c.root.join("queues")).unwrap();
           fs::create_dir_all(f.c.root.join("tmp")).unwrap();
           f.commit("README.md", "baseline\n");
           f
       }
       fn git(&self, args: &[&str]) {
           self.c.git_ok(&self.p1, args);
       }
       fn commit(&self, path: &str, content: &str) {
           self.c.write_at(&self.p1, path, content);
           self.git(&["add", "--all"]);
           self.git(&["commit", "-q", "-m", path]);
       }
       fn item(&self, i: &str) {
           self.commit(
               &format!("docs/items/item-{i}-w.md"),
               &format!("# Item {i}: w\n\nLane: mechanical\nArea: cli\n"),
           );
       }
       fn wt(&self, i: &str) {
           let wt = format!("{}.orq/item-{i}", self.p1.display());
           self.git(&["worktree", "add", "-q", &wt, "-b", &format!("item/{i}-w")]);
       }
       fn rows(&self, rows: &[Value]) {
           self.c.write_at(
               &self.p1,
               ".git/orq/journal.jsonl",
               &rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
           );
       }
       fn queue(&self) {
           fs::write(
               &self.q,
               format!(
                   "[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 901\", \"p1 902\", \"p1 903\"]\nnext = [\"p1 905\"]\nlater = [\"p1 904\"]\n",
                   json!(self.p1)
               ),
           )
           .unwrap();
       }
       fn mixed(name: &str) -> Self {
           let f = Self::new(name);
           for i in ["901", "902", "905"] {
               f.item(i);
               f.wt(i);
           }
           f.item("903");
           f.git(&["branch", "item/903-w"]);
           f.item("904");
           f.rows(&[
               start("901", "red", T0),
               end("901", "red", T1, "refused"),
               start("902", "green", T0),
               end("902", "green", T1, "wrong_test"),
               start("905", "red", T0),
               end("905", "red", T1, "ok"),
               start("905", "green", T1),
               end("905", "green", T2, "ok"),
           ]);
           f.queue();
           fs::create_dir_all(f.c.root.join("queues/q.toml.orq")).unwrap();
           fs::write(
               f.c.root.join("queues/q.toml.orq/answers.jsonl"),
               format!(
                   "{}\n",
                   json!({"v":1,"id":"p1/902/wrong_test/green-1","at_row":T1,"choice":"hold","at":T2})
               ),
           )
           .unwrap();
           f
       }
       fn run(&self, args: &[&str]) -> Output {
           let mut cmd: Command = self
               .c
               .clean_command(Path::new(BIN), &self.c.root.join("queues"));
           cmd.env("PATH", self.c.child_path())
               .env("TMPDIR", self.c.root.join("tmp"))
               .env("LC_ALL", "C")
               .args(args);
           cmd.output().unwrap()
       }
       /// stdout with this case's folder and the binary's path made fixed.
       fn fixed(&self, out: &Output, code: i32) -> String {
           assert_eq!(out.status.code(), Some(code), "{out:?}");
           let root = self.c.root.to_str().unwrap();
           assert!(!root.contains(['"', '\\']) && !root.contains(char::is_control));
           let orq = Path::new(BIN).canonicalize().unwrap();
           text(&out.stdout)
               .replace(orq.to_str().unwrap(), ORQ)
               .replace(self.c.root.to_str().unwrap(), ROOT)
       }
   }

   fn check(name: &str, got: &str) {
       let want = fs::read_to_string(Path::new(GOLDEN).join(format!("{name}.json"))).unwrap();
       if got != want {
           let seen = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.seen.json"));
           fs::write(&seen, got).unwrap();
           panic!(
               "{name} v1 changed; what orq printed is in {}; read tests/fixtures/json-v1/README.md",
               seen.display()
           );
       }
   }

   #[test]
   fn orq_status_v1_matches_its_golden_file() {
       let f = Fixture::mixed("status");
       let items = f.c.root.join("queues/q.toml.orq/items");
       fs::create_dir_all(&items).unwrap();
       let lock = items.join("p1-904.lock");
       fs::write(
           &lock,
           format!(
               "{}\n",
               json!({"v":1,"pid":4242,"project":"p1","id":"904","areas":"docs","since":T2})
           ),
       )
       .unwrap();
       let held = OpenOptions::new()
           .read(true)
           .write(true)
           .open(&lock)
           .unwrap();
       held.try_lock().unwrap();
       let run = f.p1.join(".git/orq/run.lock");
       fs::create_dir_all(run.parent().unwrap()).unwrap();
       fs::write(
           &run,
           format!("{}\n", json!({"v":1,"pid":4444,"item":"904","since":T2})),
       )
       .unwrap();
       let running = OpenOptions::new()
           .read(true)
           .write(true)
           .open(&run)
           .unwrap();
       running.try_lock().unwrap();
       let out = f.run(&["status", "q.toml", "--json"]);
       assert!(out.stderr.is_empty(), "{out:?}");
       check("orq-status", &f.fixed(&out, 0));
   }
   #[test]
   fn orq_pending_v1_matches_its_golden_file() {
       let f = Fixture::mixed("pending");
       let out = f.run(&["pending", "q.toml", "--json"]);
       assert!(out.stderr.is_empty(), "{out:?}");
       check("orq-pending", &f.fixed(&out, 0));
   }
   #[test]
   fn orq_report_v1_matches_its_golden_file() {
       let f = Fixture::new("report");
       f.commit(".shipcraft.toml", SHIPCRAFT_CONFIG);
       f.c.write_at(&f.p1, ".git/orq/journal.jsonl", &format!("{NUMBERS}{REAL}"));
       fs::write(f.c.root.join("shipcraft-report.jsonl"), SHIPCRAFT_ROWS).unwrap();
       let fake = f.c.root.join("bin/shipcraft");
       fs::write(
           &fake,
           format!(
               "#!/bin/sh\nexec /bin/cat '{}'\n",
               f.c.root.join("shipcraft-report.jsonl").display()
           ),
       )
       .unwrap();
       fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
       let out = f.run(&["report", f.p1.to_str().unwrap(), "--json"]);
       check("orq-report", &f.fixed(&out, 0));
   }
   #[test]
   fn orq_error_v1_matches_its_golden_file() {
       let f = Fixture::mixed("error");
       let out = f.run(&["answer", "q.toml", "p1/903/branch_exists", "hold", "--json"]);
       assert!(out.stderr.is_empty(), "{out:?}");
       check("orq-error", &f.fixed(&out, 1));
   }
   #[test]
   fn orq_answer_v1_matches_its_golden_file() {
       let f = Fixture::mixed("answer");
       let millis = std::time::SystemTime::now()
           .duration_since(std::time::UNIX_EPOCH)
           .unwrap()
           .as_millis();
       let before = Timestamp::from_unix_millis(u64::try_from(millis).unwrap());
       let out = f.run(&[
           "answer",
           "q.toml",
           "p1/901/refused/red-1",
           "retry",
           "--json",
       ]);
       let got = f.fixed(&out, 0);
       let v: Value = serde_json::from_str(&got).unwrap();
       let at = v["answer"]["at"].as_str().unwrap();
       assert!(out.stderr.is_empty(), "{out:?}");
       assert!(Timestamp::parse(at).unwrap() >= before, "{at}");
       check(
           "orq-answer",
           &got.replacen(&format!("\"{at}\""), &format!("\"{NOW}\""), 1),
       );
   }
   ```

2. Make the five golden files once: add, for that run only, a line at the top of `check` that writes `got` to `Path::new(GOLDEN).join(format!("{name}.json"))` (creating the folder), run `cargo test -p orq-cli --locked --test json_snapshots`, remove the line, and run it again. Check each file's SHA-256 against fact 6. If one differs, do not commit: report which file differs and the first lines of `diff` against what this file's facts describe (Limits, L5). The five files are `crates/orq-cli/tests/fixtures/json-v1/orq-status.json`, `orq-pending.json`, `orq-report.json`, `orq-error.json` and `orq-answer.json`.
3. Add `crates/orq-cli/tests/fixtures/json-v1/README.md` with exactly this content:

   ```markdown
   # orq's v1 JSON documents (item 085)

   These five files are what `orq` prints on stdout under `--json` for the fixed inputs of `crates/orq-cli/tests/json_snapshots.rs`: `orq-status`, `orq-pending`, `orq-report`, `orq-error` and `orq-answer`, each version 1. The desktop app reads these documents, so each file is a contract.

   The rule (ADR-012): a v1 document only gains keys. A key is never renamed, removed or given another type, and a value keeps its meaning. Any other change is a new version of the document.

   - The test compares bytes, after three replacements: `<root>` for the case's folder, `<orq>` for the path of the `orq` binary, and `<now>` for `orq answer`'s `answer.at`, which is the clock. The test checks that value before it replaces it.
   - Only the RED of a behavior item edits these files, by hand, in the files of the documents that print what it changes: a key it adds, or a value it changes (a text or a wording, such as a refusal's `why` or `next`). It changes nothing else, so the lock holds the new bytes and the case fails until the GREEN. Never a rename, a removal or a type change. A GREEN, a mechanical item, and item 080 (which moves the builders to `orq-app`) never edit them. An item that changes a v1 document declares the area `json`.
   - When a case fails, it writes what orq printed to `<schema>.seen.json` in the target's temporary folder and names that path. If the difference is a new key or a changed value, the change belongs to a behavior item as above. A renamed or removed key, or a key of another type, breaks v1.
   - Key order and indentation are `serde_json`'s pretty form with sorted keys. A reader must not depend on them. The test does, so a change of form fails here too and is the owner's decision.
   ```
4. Add `docs/adr/adr-012-amendment-json-snapshots.md` with exactly this content:

   ```markdown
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
   ```
5. `docs/specs/spec-04-cli.md`, the line `- Every JSON output has a schema version.` (26) becomes:

   ```markdown
   - Every JSON output has a schema version. A v1 document only gains keys: a key is never renamed, removed or given another type (ADR-012). Golden files pin the bytes of `orq-status`, `orq-pending`, `orq-report`, `orq-error` and `orq-answer` v1 (`crates/orq-cli/tests/fixtures/json-v1/`, item 085).
   ```
6. `docs/README.md`, after the row of `adr/adr-012-amendment-json-errors.md` (40), add the row:

   ```markdown
   | `adr/adr-012-amendment-json-snapshots.md` | Amendment: the snapshot test of the five JSON documents lands before `orq-app`, and item 080 keeps it passing (item 085) |
   ```

Nothing else changes: no file under `crates/*/src`, no `Cargo.toml` or `Cargo.lock`, no existing test or fixture, and no ADR, spec or item file but the lines of steps 4 to 6.

## Fixed names and inputs (the test's own; orq's interface does not change)

- Test file: `crates/orq-cli/tests/json_snapshots.rs`. Cases: `orq_status_v1_matches_its_golden_file`, `orq_pending_v1_matches_its_golden_file`, `orq_report_v1_matches_its_golden_file`, `orq_error_v1_matches_its_golden_file`, `orq_answer_v1_matches_its_golden_file`.
- Golden files: `crates/orq-cli/tests/fixtures/json-v1/<schema>.json` for `orq-status`, `orq-pending`, `orq-report`, `orq-error` and `orq-answer`, each the exact stdout of its command (pretty JSON, one final newline) after the replacements; the rule: `crates/orq-cli/tests/fixtures/json-v1/README.md`.
- Replacements, in this order: first, in a command's `text`, each `argv` string that holds the binary's path or the case's folder, when orq quotes it (`pending_shell_quote`, a path with a space or an apostrophe), loses that quoting and prints as the `argv` string itself; then the canonical path of `env!("CARGO_BIN_EXE_orq")` becomes `<orq>`; the case's canonical folder becomes `<root>`; for `orq-answer`, the quoted value of `answer.at` becomes `"<now>"` after it parses as a `Timestamp` not earlier than the case's start.
- On a mismatch: `<CARGO_TARGET_TMPDIR>/<schema>.seen.json` holds the replaced stdout, and the failure names it.
- Commands, run in `<root>/queues` with `PATH` the case's `bin` and `tools` folders then `/usr/bin:/bin`, `TMPDIR` `<root>/tmp`, `LC_ALL=C`, `HOME` and `XDG_CONFIG_HOME` `<root>/home`, no `GIT_*` but `GIT_CEILING_DIRECTORIES` `<root>` (`run_support.rs`'s `clean_command`, 65), and no `ORQ_SESSION`:

  | Document | argv | Exit | stderr |
  |---|---|---|---|
  | `orq-status` | `status q.toml --json` | 0 | empty |
  | `orq-pending` | `pending q.toml --json` | 0 | empty |
  | `orq-report` | `report <root>/p1 --json` | 0 | not checked |
  | `orq-error` | `answer q.toml p1/903/branch_exists hold --json` | 1 | empty |
  | `orq-answer` | `answer q.toml p1/901/refused/red-1 retry --json` | 0 | empty |

- Fixed inputs (Change step 1 holds them as code):
  - `mixed`: project `p1` (a git checkout on `main`, a `README.md` commit); items 901, 902, 903, 904 and 905, each `docs/items/item-<id>-w.md` with `Lane: mechanical` and `Area: cli`; worktrees `p1.orq/item-901`, `-902` and `-905` on branches `item/<id>-w`; branch `item/903-w` with no worktree; journal rows: 901 red ended `refused`, 902 green ended `wrong_test`, 905 red and green ended `ok`, at `2026-01-05T10:00:00.000Z`, `10:05` and `10:10`; queue file `q.toml`: `now = ["p1 901", "p1 902", "p1 903"]`, `next = ["p1 905"]`, `later = ["p1 904"]`, default limits; `q.toml.orq/answers.jsonl`: `hold` for `p1/902/wrong_test/green-1`, `at_row` `10:05`, `at` `10:10`.
  - `orq-status` adds a held item lock `q.toml.orq/items/p1-904.lock` (pid 4242, areas `docs`, since `10:10`) and a held run lock `p1/.git/orq/run.lock` (pid 4444, item 904, since `10:10`), both held by the test with `File::try_lock`.
  - `orq-report`: project `p1` with `.shipcraft.toml` (the fixture `shipcraft.toml`) committed, the journal `journal-numbers.jsonl` followed by `journal-real.jsonl`, and a `shipcraft` on `PATH` that prints `shipcraft-report.jsonl`.

## Coverage map

What each golden file pins, and what it leaves to the locked tests that pin it today. "Pinned" means the key, its type and its value for these inputs.

| Document | Filled by the fixture (pinned) | Null or empty here (pinned elsewhere) |
|---|---|---|
| `orq-status` | top keys; `limits`; a project with `card_gate`, `stale_base` (`not_checked`) and its detail, `wip`, `in_progress`, five items with `areas`, `branches`, `card`, `worktree` or null, `last_row` or null, `item_lock` (held), `held_areas` (`docs` for item 904, beside its held item lock; null for the four items with no lock), `run_lock`; free slots; entries in states `waits_for_person` (four reasons) and `running`, one with `answer` | `problem`, `item_file_error`, `item_lock_error`, `run_lock_error`, `item_locks_error`, `stale_base_behind`; a busy slot's `pid`, `alive`, `session_dir`, `detail`; an entry's `start`, `holder`, `area` (`status.rs`'s `table`, 593; `status_held_locks.rs`; `status_stale_base.rs`) |
| `orq-pending` | top keys with `count` and `held`; four entries, actions `rerun`, `judge_test`, `clean_branch` and `pr_stage`, with `command` (`argv`, `text`), `answers`, an `answer` object and `held`, `evidence` with three paths | `pr`, `decisions[]` items, `wrong_test`, `refusal`, `evidence.log`, `evidence.wrong_test_report` (`pending_evidence.rs`'s `check_schema`, 222, and its value cases) |
| `orq-report` | top keys with `skipped_lines` `[4, 9]`; four items with attempts, phases, a fix round, `locks`; `shipcraft` with items, lock joins (recorded and not recorded) and one PR; `outside_waits` | a `draft` phase (item 051, `run_draft.rs`) |
| `orq-error` | every key; `args` with `id`, `choice`, `action` and `file` | the `usage` form and the other codes' `args` (`json_errors.rs`, `answer_json.rs`) |
| `orq-answer` | every key; `answer` with `at_row` set | `at_row` null (`answer_json.rs`) |

## Limits and open points for later items (not tested here)

- L1: a key that is null or absent in every golden file is pinned by name only where the Coverage map's locked tests list it; its inner keys and its non-null type are not pinned by bytes. A later item may add a fixture that fills one (for example a pending entry with a PR, which needs a queue log naming it, or a busy session slot, whose `pid` and `alive` vary and need a fourth replacement).
- L2: the golden files and the test are not in a lock until a RED touches them (choice 1, open decision (a)). A GREEN of another item could edit a golden file to make its own change pass; review and the README are the guard.
- L3: measured on macOS only. CI runs the suite on Linux too (`.github/workflows/ci.yml`, job `test`). Nothing in the five documents depends on the OS for these inputs as read (no git message, no OS error text, `/bin/cat` and `/bin/sh` exist on both), but the Linux job is the first run there. If it differs, the session stops and reports the diff (L5).
- L4: a case folder whose canonical path holds `"`, `\` or a control character would print escaped in JSON and break the replacement; the cases assert it does not. `CARGO_TARGET_TMPDIR` under a folder with such a name fails the cases with that assertion.
- L5: if the golden files the session makes differ from fact 6's sums at the base it runs on, something changed a document after cc7d87c. The session does not commit; the orchestrating session finds the change and re-runs this item from the new main.
- L6: the windows-core job does not run `orq-cli` tests, and the golden files have `\n` line ends; a checkout with `core.autocrlf` on would change their bytes. Not a case today (ADR-011, stage 1).

## Acceptance criteria (countable)

The mechanical lane adds no locked test. Each criterion is a check the session runs, or a fact of the diff.

1. `cargo test -p orq-cli --locked --test json_snapshots` passes: 5 cases, with the names of "Fixed names and inputs".
2. Run twice more, it passes both times, with no file under `crates/orq-cli/tests/fixtures/json-v1/` changed (`git status --porcelain` lists only the files this item adds).
3. The five golden files have the SHA-256 sums of fact 6.
4. With one byte of one golden file changed (and undone after, before the commit), exactly the case of that document fails and its message names a `.seen.json` path. The session edits no file under `crates/*/src`, not even for a while: the builder mutations are measured in fact 6.
5. `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` pass.
6. `cargo test -p orq-cli --locked` and `cargo test -p orq-adapter-item-files --locked` pass, with `ORQ_SESSION` unset.
7. The diff adds exactly `crates/orq-cli/tests/json_snapshots.rs`, the five golden files, `crates/orq-cli/tests/fixtures/json-v1/README.md` and `docs/adr/adr-012-amendment-json-snapshots.md`, changes one line of `docs/specs/spec-04-cli.md` and adds one row to `docs/README.md`, and changes nothing else (`git diff --stat` against the base).
8. `grep -rn 'json-v1' crates/orq-cli/tests/json_snapshots.rs docs/adr/adr-012-amendment-json-snapshots.md docs/specs/spec-04-cli.md` finds each of the three.

## Expected size

- Product code: 0 lines (0 at 1.44x). No split.
- Tests: `json_snapshots.rs` 250 lines after `cargo fmt` (fact 6); the five golden files 1,440 lines of data (295, 162, 949, 22 and 12); the README 10 lines.
- Docs: the amendment 17 lines; spec-04 one line rewritten; `docs/README.md` one row.
- New cases: 5 (cap 24). Locked cases changed: 0.
- No locked case can break: the change only adds files; no test reads `docs/README.md`, spec-04 or `docs/adr`; the suite passed with it (fact 6).
