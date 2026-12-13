# Item 123: The command is shipmaster and names itself

Lane: behavior
Area: *
Branch: item/123-command-is-shipmaster

A new behavior, ADR-016's rename step R2 as the owner settled it on 2026-12-13 (a full switch: the command is `shipmaster`, it prints its own name, there is no `orq` alias, and the release tag becomes `shipmaster`), not a fix of shipped behavior: no `Fixes release:` line, `shipcraft red` without `--fix`. It is written against rename step R3 (the crates `orq-*` renamed `shipmaster-*`, `crates/shipmaster-*`), which this item assumes merged. The `[[bin]]` of `shipmaster-cli` is renamed `shipmaster`, and every text the program writes where `orq` names the program or one of its commands says `shipmaster`: `shipmaster <version>`, `shipmaster: usage: …`, `shipmaster refused: …`, every progress line (`shipmaster: …`, `shipmaster queue: …`, `shipmaster report: …`), every Next line that names a command, the session prompts, the PR body, and the output cut marker. Claude sessions deny `Bash(shipmaster:*)` and, as a guard for one release, still `Bash(orq:*)`. `orq pending`'s reading of a queue log (item 066) reads lines under either name for one release. release-please's package becomes `shipmaster`, so the next tag is `shipmaster-v<next>` and the version continues. Not in this item: the JSON schema names and `"by"` (item 124), the `ORQ_*` variables and the `.orq` folders, the `<git-dir>/orq/` tree and the temporary-folder prefixes (item 125); those print what they print today. The docs that name the command and `.shipcraft.toml`'s release tag glob move to item 127 (choices 3 and 10), and the test expectations reach the program's name through one definition that item 126 adds before this RED (choice 2). 7 new cases (2 of them controls); 12 locked cases change in place; 644 more locked cases change their expected text through item 126's one definition, which this RED flips (choice 2).

Status: draft by Claude, written on 2026-12-13 against `rename/r3-crates` at d22ce73 (R3, PR open, not merged; its parent is main at 5e459d6). Its pre-RED gate ran there (Measured, facts 9 to 12): the RED and GREEN states were built in a scratch clone of that branch with their own target folder (deleted afterwards). This is the first item of the series (123, 124, 125), so no earlier item was applied. The GREEN measured 682 added product lines, 982.08 at 1.44x, under 1,000 with the docs moved out (choice 3). The owner approved ADR-016's name on 2026-12-12 and the full switch on 2026-12-13; on 2026-12-11 the owner gave the orchestrating session full autonomy over the architecture items and the desktop app's contract, so it decides each open point with the recommended default and lists it. Revised on 2026-12-13 after a read-only review (`.shipcraft.toml`'s release tags, item 127's full docs list re-measured in fact 11, the flip check after item 126, the reserved numbers, the lock's coverage, the two source scans, the golden files for the desktop app); the Frozen interface did not change, so the gate was not re-run. The orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. The binary's name, its `--version` line, its usage lines, its refusals and every line it prints change; the desktop app starts the binary by name. Not a fix of a shipped release.
- choice 2: the case cap (24) and item 126. 656 locked cases expect a text in which `orq` names the program (fact 6): 27 times the cap. Changing them in this RED would break the cap, and a split by area cannot work (every line of every command changes, and one test often pins lines of several areas). So the work is split in two:
  - Item 126 (the next free number after 125, mechanical lane, before this RED): every test expectation, test input and test helper in which `orq` names the program takes the name from one definition, a `macro_rules!` macro (for example `me!()`) in one file that each test crate includes, still expanding to `"orq"`, usable in `concat!`, `format!` and `env!(concat!("CARGO_BIN_EXE_", me!()))`. It changes no product code, no golden file, and no case's meaning: every case passes before and after it. A data name that is not the program (a project named `orq` in a fixture, `<orq>` in the snapshot test, `"orq"` in a `.join` of a git dir, the `"by": "orq"` of an `orq-error` document) stays literal. Item 126's own file says how; this item requires three things of it: after it, the program's name in tests is that one definition; the 83 `env!("CARGO_BIN_EXE_orq")` of 80 test files reach the binary through it (`env!(concat!("CARGO_BIN_EXE_", me!()))`, which a probe test compiled and ran in a scratch clone of d22ce73, fact 2), so the RED's flip and stub alone make the test crates compile; and the two source scans that hold the program's name in raw strings, `crates/shipmaster-arch/tests/app_run_state.rs`' `the_app_layer_keeps_no_run_state_in_statics_and_reads_no_progress_line` and `crates/shipmaster-cli/tests/run_state_source.rs`' `orq_cli_reads_no_progress_line_back` (their exemption `strip_prefix("orq: usage: ")` and their patterns `strip_prefix("orq: `, `starts_with("orq: `, `starts_with(&format!("orq: `), build those strings from it with `concat!`, so after the flip they exempt `usage_document`'s `strip_prefix("shipmaster: usage: ")` and look for the new name instead of turning vacuous.
  - Items 126 and 127 are reserved by this item for these two parts; an item of the same series (124, 125) that splits takes its numbers from 128 on (the orchestrating session reserves them before those drafts).
  - This RED flips that definition to `"shipmaster"` (one line), and changes in place only what the definition cannot express: the 4 golden files (item 085), the deny list (3 cases), and the two `error_document` helpers that derive `"by"` (5 cases), 12 in all (criteria 8 to 19). With the 7 new cases, 19, under 24. The 644 other locked cases fail at RED through the flipped definition and pass at GREEN, unchanged in their text (open decision (a)).
- choice 3: the docs move to item 127 (the next free number after 126, mechanical lane, right after this merge and before the release PR is merged). The GREEN's product lines are 682 (fact 10); the living docs that name the command or the program (the rule and the list in "Docs" below) add 222 changed lines (fact 11): 904 raw lines, 1,301.76 at 1.44x, over 1,000. Without them, 682 lines are 982.08 at 1.44x, under 1,000 by 1.8% (open decision (c)). "Docs" below lists item 127's edits so nothing is lost; item 127 also takes `.shipcraft.toml`'s release tag glob (choice 10).
- choice 4: the title. "The command is shipmaster and names itself", 42 characters, 54 with its `# Item 123: ` prefix.
- choice 5: what is renamed. In every string literal of product code (not comments, not `#[cfg(test)]` modules), `orq` as a whole word that names the program or one of its commands becomes `shipmaster`: a refusal's `by` (`Refusal::new("orq", …)` becomes `Refusal::new("shipmaster", …)`, so its first line is `shipmaster refused: …`), every progress, queue, report, status and pending line, every Why and Next, the session prompts (`… open no PR: shipmaster does that after you.`), the PR body (`Opened by shipmaster run on <branch>. shipmaster never merges; the owner does (ADR-009).`), the cut marker (`[shipmaster: <n> bytes cut]`), the program fallbacks `PathBuf::from("orq")` in `shipmaster-cli`'s `answer.rs` and `pending.rs` and `Path::new("orq")` in `pending_waits`. 569 literals in 44 files (fact 5).
- choice 6: what is not renamed (each is another item's, or is state on disk): a word `orq` glued to `.`, `/`, `-` or `_` (`<file>.orq`, `<P>.orq/item-<id>`, `<G>/orq/journal.jsonl`, `orq/github-ci-<run>.log`, `orq-codex-*`, `orq-c<pid>-*`, `orq-pr-body-*`, the thread names `orq-stderr`, `orq-stdout`, `orq-journal`, `orq-run` and `orq-draft`, `orq-readings.md`, `orq-wrong-test.json`, the schema names `orq-status`, `orq-pending`, `orq-report`, `orq-error`, `orq-answer`, `orq-watch`, the JSON key `orq_actions`); the bare `"orq"` that names a git-dir folder (`git_dir.join("orq")`, `links::folders(git_dir, "orq")`); every `ORQ_*` name (`ORQ_SESSION` in its refusal's Why, `ORQ_ITEM`, the build-time `ORQ_VERSION`); comments and doc comments.
- choice 7: `"by"` stays `"orq"` (item 124's). The `orq-error` document's `"by"` is the refusal's `by` (item 082); for the program's own refusals that is now `shipmaster`. `error_json` (`crates/shipmaster-app/src/json.rs`) writes `"orq"` when `by` is `"shipmaster"`, and `usage_document` passes `"orq"`; every other `by` (`shipcraft`, `git`, `gh`, …) is written as it is. So the document says `"by": "orq"` with `"text": "shipmaster refused: …"` until item 124. Item 124 removes the mapping (open decision (b)).
- choice 8: the deny list. Claude's settings (`CLAUDE_SETTINGS`, `crates/shipmaster-adapter-agent/src/lib.rs`) deny `"Bash(shipmaster:*)"` in the place of `"Bash(orq:*)"`, and `"Bash(orq:*)"` right after it, as a guard for one release: an `orq` binary left on a machine's PATH from an older release must still be denied to a session. The array is in Frozen interface. Codex has no deny list; its sessions are told by their prompts and refused by `ORQ_SESSION` (item 073), unchanged here.
- choice 9: reading queue logs (item 066). `pending_log_facts` (`crates/shipmaster-core/src/pending.rs`) reads the lines a run printed into its queue log: `… queue: starting `, `…: pr #`, `…: waiting for your merge of PR #`, `…: merged `, `… queue: pid `. A log can hold lines an older `orq` run wrote (a run that waits for a merge across the upgrade, or a log whose last run is older), so each of those prefixes is read under `shipmaster` or `orq` for one release, through a private `own(line, suffix)`; the last run is still the last `… queue: starting ` line under either name. No other program text is parsed by the program (fact 7).
- choice 10: release-please. `release-please-config.json`'s package `"."` takes `"package-name": "shipmaster"` (the tag component, so tags are `shipmaster-v<version>`), and the config gains `"bootstrap-sha"`, the commit of the last `chore(main): release shipcraft-orchestrator <version>` on the GREEN's main (at d22ce73, `33638e307f394439089f58b58b209c9a3a8ef0f5`, 0.46.0). `.release-please-manifest.json` does not change: release-please reads the current version from it when it finds no release under the new component, so the next release is the next minor (`0.47.0` or later), tagged `shipmaster-v0.47.0`; `bootstrap-sha` stops its search for commits at the last release, so the first changelog does not repeat every earlier commit. `version.txt` and `CHANGELOG.md` stay release-please's. This reading was checked against release-please's source (`src/manifest.ts`, main, on 2026-12-13): a path with no release under its component, whose manifest version is not `0.0.0`, takes as its latest release a tag built from the manifest version and the new component, with no sha (so `initial-version` is not used and the version is bumped from the manifest); the commit search then stops at `bootstrap-sha` (it applies only while a path has no release found); a tag whose component no package has (`shipcraft-orchestrator-v*`) is skipped. The first release PR after the merge is still read by hand (Process, open decision (d)). Shipcraft reads the release tags too: `.shipcraft.toml`'s `[report] release_tags = "shipcraft-orchestrator-v*"` is the family `shipcraft report` (and its `--since <tag>`) counts releases by and `shipcraft red --fixes-release <tag>` accepts (item 040: a tag outside it is refused). Once tags are `shipmaster-v*`, that glob no longer sees new releases, so item 127 changes it to a value that covers both families (`shipmaster-v*` for the releases to come, `shipcraft-orchestrator-v*` for the ones a fix may name); `.shipcraft.toml` cannot change under an open lock, so neither the RED nor the GREEN of this item touches it (open decision (h)).
- choice 11: the RED's stub. The RED renames the `[[bin]]` to `shipmaster` (`crates/shipmaster-cli/Cargo.toml`) so the test crates compile with `CARGO_BIN_EXE_shipmaster`; the program still prints `orq` at RED. That is the only product change of the RED. Criterion 1 pins it and passes at RED (a control).
- choice 12: where the code lives. The GREEN changes the literals of choice 5 in `shipmaster-core`, `shipmaster-app`, `shipmaster-cli`, `shipmaster-platform` and the adapters `agent`, `item-files`, `journal`, `notify` and `shipcraft`; adds `own` in `pending.rs` (choice 9), the `"by"` mapping in `json.rs` (choice 7), the second deny entry (choice 8), and edits `release-please-config.json` (choice 10). No public item is added or removed, and no file is renamed.
- choice 13: Area `*`. The change touches every crate's printed text, the golden files (area `json`, item 085's rule), the release config and the agents' settings.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 2: the 24-case cap is kept by item 126 first (a mechanical change that routes the program's name in tests through one definition), so this RED changes 12 cases in place and flips the definition for 644 more; against one RED that renames the 656 cases by a script under an explicit exception to the cap (one item, no 126, but a RED nobody can review case by case).
- (b) choice 7: `"by"` stays `"orq"` here, as item 124 was given it, at the cost of a mapping in `error_json` and in two test helpers (criteria 15 to 19) that item 124 removes; against moving `"by"` into this item, where it follows item 082's rule (`by` is the word before ` refused:` on the text's first line): no mapping, 5 fewer cases changed in place, and the golden `orq-error.json`'s `"by"` changes here (the desktop app accepts both values for one release).
- (c) choice 3: the docs move to item 127 to keep this item under 1,000 lines at 1.44x, leaving a margin of 12 raw lines (682 of 694); against keeping them here and splitting the product change instead (for example the session prompts into a later behavior item), which leaves the program half renamed between two merges.
- (d) choice 10: `bootstrap-sha` set to the last `shipcraft-orchestrator` release commit; against `last-release-sha` (which applies to every later release until removed) or no option (the first `shipmaster` changelog may list every earlier commit). Either way the open release PR of the old component, if any, is closed by hand after the merge, and the first `shipmaster` release PR is read before it is merged.
- (e) choice 5: the session prompts, the PR body and the cut marker are renamed too, not only the lines printed on a terminal; against keeping the prompts as they are until a later item (sessions would read `orq` while the command is `shipmaster`).
- (f) choices 8 and 9: the `Bash(orq:*)` guard and the reading of `orq` lines in queue logs stay one release; this item does not say which item removes them (a later cleanup item, after the release that ships this).
- (g) choice 6: `orq-readings.md`, `orq-wrong-test.json` (files a session writes in its checkout) and the thread names `orq-stderr`, `orq-stdout`, `orq-journal` and `orq-run` keep their names; item 125's list names only `orq-draft` among them. Whether item 125 or a later one renames them is open.
- (h) choice 10: the new `release_tags` value. Whether Shipcraft takes a list of globs or only one glob (and whether one glob such as `*-v*` is acceptable) was not checked; item 127 checks it against the installed Shipcraft and picks a list of both families if it is accepted, else one glob that matches both and nothing else this repository tags; against `shipmaster-v*` alone, which makes `--fixes-release` refuse every release shipped before the switch.

The file is `docs/items/item-123-command-is-shipmaster.md`, so the branch is `item/123-command-is-shipmaster`. Run it with plain `orq run` (the command is still `orq` until this merges), or a queue entry without `--draft`, from main after R3 and item 126 merged.

Sources:
- ADR-016 (the name, the full switch of 2026-12-13, R2 to R5, the crate mapping, open questions (a) to (c) settled); AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` and `green.md`.
- Item 085 and `docs/adr/adr-012-amendment-json-snapshots.md` (golden files are edited only by a RED, for a changed value), `crates/shipmaster-cli/tests/fixtures/json-v1/README.md`; items 066 (queue log evidence), 073 (`ORQ_SESSION`), 082 (`orq-error`, `by`), 093 (refusal kinds), 044 and 046 (claude's settings and sandbox), 122 (the house format).
- `docs/specs/spec-04-cli.md` (the command, its lines, exit codes, "What orq writes"), `docs/specs/spec-06-environment-contract.md` (quoted commands and lines), `README.md`, `docs/agents/README.md`, and the other living docs of fact 11; `.shipcraft.toml` (`[report] release_tags`), item 040 (its tag check).
- Code read at d22ce73: every string literal of `crates/*/src` that holds the word `orq` (fact 5), `crates/shipmaster-cli/Cargo.toml`, `build.rs`, `src/main.rs`, `answer.rs`, `pending.rs`, `argv.rs`, `watch.rs`; `crates/shipmaster-core/src/lib.rs` (`Refusal`), `pending.rs` (`pending_log_facts`, `pr_line`, `pending_waits`); `crates/shipmaster-app/src/json.rs` (`refusal_document`, `usage_document`, `error_json`); `crates/shipmaster-adapter-agent/src/lib.rs` (`CLAUDE_SETTINGS`); `release-please-config.json`, `.release-please-manifest.json`, `version.txt`, `.github/workflows/release-please.yml`; the tests that pin the program's name (fact 6).

## Discovery card

- Problem:
  - The product is Shipmaster (ADR-016), but its command is `orq` and every line it prints says `orq`; the owner chose a full switch with no alias (2026-12-13).
  - The release tag says `shipcraft-orchestrator`.
- Success signal:
  - the binary is `shipmaster` and there is no other (criterion 1);
  - `shipmaster --version`, every usage line and every refusal name `shipmaster` (criteria 2 to 4), and every locked case that pins a line passes with `shipmaster` (criteria 8 to 19 and the 644 cases of choice 2);
  - the `orq-*` documents keep their schema names and `"by": "orq"` (criterion 4, the golden files);
  - claude sessions deny both names (criteria 12 to 14);
  - a queue log under either name gives the same evidence (criteria 6 and 7);
  - the next release is tagged `shipmaster-v<next>` with the version continued (criterion 5).
- Out of this item:
  - the JSON schema names and `"by"` (item 124), the `ORQ_*` variables, the `.orq` folders, `<git-dir>/orq/` and the temporary-folder prefixes (item 125), the docs (item 127), the test name definition (item 126), comments and doc comments, approved item docs and ADR bodies (history), `CHANGELOG.md` (release-please's).
- Process:
  - Before the RED: R3 merges (`rename/r3-crates`), then item 126 (mechanical) merges, then the orchestrating session re-checks the anchors below and runs the flip check below, and amends this file if one moved or the check gives other numbers.
  - Pre-RED gate (done, Measured, facts 9 to 12): in a scratch clone of `rename/r3-crates` at d22ce73, with its own target folder, deleted afterwards. Item 126 does not exist yet, so the gate built its end state directly: the test literals that name the program were renamed to `shipmaster` (the same expectations the flipped definition gives), the golden files edited, the deny list and the two helpers changed, and the 7 new cases added. The RED state is that plus the `[[bin]]` stub, with product code as at d22ce73; the GREEN state adds the product change of choices 5 to 10. It checks: `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -j 4 -- -D warnings` clean on both; at RED, `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast -j 4` fails exactly the new criteria but the two controls (1 and 7), the in-place cases that pin a name, and the 644 cases of choice 2, and every other case passes; at GREEN the same run passes (with the one-minute load below 10). It records `git diff --no-renames --numstat` from d22ce73 to the GREEN, without tests and docs.
  - Re-checks of this item's anchors at the RED's main, by text: `crates/shipmaster-cli/Cargo.toml` has one `[[bin]]` with `name = "orq"`; `CLAUDE_SETTINGS` holds `"Bash(orq:*)"` once and no `shipmaster`; `pending_log_facts` matches `"orq queue: starting "`, `"orq: pr #"`, `"orq: waiting for your merge of PR #"`, `"orq: merged "` and `"orq queue: pid "`; `error_json` writes `"by": by`; `release-please-config.json`'s package `"."` has `"package-name": "shipcraft-orchestrator"`; `git grep -c` of the word `orq` in string literals of `crates/*/src` gives about 569 (fact 5); item 126's definition exists and expands to `"orq"`; no test file holds `env!("CARGO_BIN_EXE_orq")` any more, and the two source scans of choice 2 build their strings from the definition; `docs/items` holds no other `item-123-` file. If one moved, this file is amended before the RED.
  - The flip check, after item 126 merged (the gate built item 126's end state directly, so this checks item 126's sorting of program names from data names before the RED relies on it): in a scratch clone of main with its own target folder, change only the definition to `"shipmaster"` and rename the `[[bin]]` (the stub), with no golden file, deny list, helper or new case, and run `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast -j 4` (one-minute load below 10). It must fail exactly 646 of the 1,485 locked cases, the 644 of fact 9 and criteria 16 and 17, and pass the other 839 (derived from fact 9: its 658 failures less the 5 new criteria, the 4 golden cases and the 3 deny-list cases, which this check does not change). With the definition back to `"orq"` and the stub reverted, every case passes. Any other count is a misplaced name in item 126: it is fixed there (or this file amended) before the RED. The clone is deleted afterwards.
  - The RED: changes item 126's definition to `"shipmaster"` (the binary's path follows it, choice 2; the RED edits no `env!` call, and if one still names `CARGO_BIN_EXE_orq` it stops and reports instead of editing it); renames the `[[bin]]` (the stub, choice 11); edits the four golden files (criteria 8 to 11, item 085's rule: values only); changes the deny list in `crates/shipmaster-adapter-agent/tests/argv.rs`' `CLAUDE_SETTINGS` and in `session_sandbox.rs` (criteria 12 to 14) and the `"by"` of the two `error_document` helpers (criteria 15 to 19); adds `crates/shipmaster-cli/tests/program_name.rs` (criteria 1 to 5) and `crates/shipmaster-core/tests/pending_log_names.rs` (criteria 6 and 7). It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`), and commits the tests, the golden files, the stub and the lock in one commit, `test: RED for item 123`. The lock covers the 644 cases too: this repository's recent locks hash every test file and list every case of the suite (the latest closed one, 462 files and 1,483 cases), with the cases that fail at RED in `failing_at_red`, so this lock lists about 658 there (the 5 new criteria, criteria 8 to 14, 16 and 17, and the 644), and the commit hook checks them at GREEN. If `shipcraft red` refuses a lock with that many failing cases, the RED stops with no commit and reports (L7).
  - The GREEN makes the product change of choices 5 to 10, runs `cargo fmt`, clippy and, since 167 of 359 test binaries change their expectations, the whole workspace once: `env -u ORQ_SESSION cargo test --workspace --locked -j 4` (when the one-minute load is below 10). Before committing it records `git diff --no-renames --numstat` without tests (for the PR body); if the added product lines times 1.44 exceed 1,000 (above 694 raw lines), it stops with no commit and reports. Otherwise it makes one commit. It edits no doc (choice 3).
  - After the merge: item 127 (docs and `.shipcraft.toml`'s `release_tags`, mechanical, no lock open) merges before the release PR is merged; the orchestrating session closes by hand an open release PR of the old component, if any, reads the first `shipmaster` release PR (its version and changelog) before a person merges it, sends the desktop app's session the text of "For the desktop app" below, and records in Hands-off that the command is `shipmaster` (item 123).

## Measured for this item

Facts 1 to 8 were read on 2026-12-13 at d22ce73 (`rename/r3-crates`); facts 9 to 12 are the pre-RED gate, run on 2026-12-13 at d22ce73 on macOS, in a scratch clone with its own target folder (deleted afterwards).

1. `crates/shipmaster-cli/Cargo.toml` has one `[[bin]]`, `name = "orq"`, `path = "src/main.rs"`; `build.rs` sets the compile-time `ORQ_VERSION` from `version.txt`, and `main.rs` prints `orq {ORQ_VERSION}` for `--version`. No other file of the repository (workflows, scripts, `.config`, `architecture/`) names the binary. One more file names the release tag family: `.shipcraft.toml`'s `[report] release_tags = "shipcraft-orchestrator-v*"` (choice 10, item 127).
2. 83 `env!("CARGO_BIN_EXE_orq")` in 80 test files of `shipmaster-cli` reach the binary; with the `[[bin]]` renamed and those left, the CLI test crates do not compile, hence the RED's stub (choice 11) and item 126's routing of them through its definition (choice 2). A probe test in a scratch clone of d22ce73 (`crates/shipmaster-cli/tests/`, a local `macro_rules! me` expanding to `"orq"`) compiled and passed with `env!(concat!("CARGO_BIN_EXE_", me!()))` running `--version`, `concat!(me!(), ": usage: ")`, `concat!("strip_prefix(\"", me!(), ": usage: \")")` and `format!("{} refused: x", me!())`; the probe was removed with the clone.
3. `Refusal::new(by, …)` writes `<by> refused: <what>`, and `refusal_document` writes `"by": refusal.by()`; `usage_document` writes `"by": "orq"`. The locked helpers `error_document` of `crates/shipmaster-cli/tests/json_errors.rs` and `answer_json.rs` build the expected document with `"by": r.by()`, where `r` is `Refusal::verbatim` of what the command printed, so they tie `"by"` to the text's first word (item 082).
4. release-please: `release-please-config.json` has one package `"."`, `"release-type": "simple"`, `"package-name": "shipcraft-orchestrator"`; `.release-please-manifest.json` is `{".": "0.46.0"}`; tags are `shipcraft-orchestrator-v<version>`; the last release commit is `33638e3` (`chore(main): release shipcraft-orchestrator 0.46.0 (#161)`); the workflow runs `googleapis/release-please-action@v4` with both files.
5. Product string literals holding `orq` as a whole word: 619 lines in 46 files of `crates/*/src`. Outside `#[cfg(test)]` modules, 569 literals in 44 files name the program (choice 5); the others are choice 6's (`git_dir.join("orq")`, `links::folders(.., "orq")`, `orq/…` paths, `.orq` folders, `orq-…` names). 103 of them are a bare `"orq",` as the first argument of `Refusal::new` across lines. The only program code that parses its own printed text is `pending_log_facts` (5 prefixes, choice 9) and `usage_document`'s `strip_prefix("orq: usage: ")`.
6. Renaming the product literals alone (choice 5, before the `\n`-escape fix of fact 10) failed 651 of 1,485 cases in 164 of 357 test binaries; with every literal (fact 10), the expected text of 656 locked cases changes: the 653 that fail at RED other than the new ones (fact 9), and 3 that pass at RED because they derive the name from what the command printed (`status_and_pending_json_print_the_error_document_on_stdout`, `answer_json_refusals_print_the_error_document`, `pending_entries_list_the_answers_orq_answer_takes`) and still need their helper changed for GREEN. Tests hold 3,555 whole-word `orq` in 229 files (comments included); the gate's end state changed 3,140 test lines in 212 files.
7. Claude's settings deny `"Bash(orq:*)"` once (`CLAUDE_SETTINGS`); `crates/shipmaster-adapter-agent/tests/argv.rs` pins the whole settings string (`bare_claude_argv_uses_auto_and_no_model_defaults`, `claude_full_and_independent_options_use_exact_argv`) and `session_sandbox.rs`' `claude_settings_turn_on_a_strict_sandbox` pins the deny array.
8. The golden files `orq-pending.json`, `orq-report.json`, `orq-error.json` and `orq-answer.json` hold texts that name the program (17 lines); `orq-status.json` and the five `orq-watch-*.json` hold none but paths (`.orq`, `.git/orq/`), which stay.
9. The gate's RED state (end-state tests, the 4 golden files, the `[[bin]]` stub; product code as at d22ce73): `cargo fmt --check` and clippy clean. `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast -j 4` (one-minute load 3.13 at its start): 834 passed and 658 failed over 359 test binaries, in 167 of them, 10 min 19 s. The 658: the 5 new criteria 2 to 6; the 4 golden cases (criteria 8 to 11); the 3 deny-list cases (criteria 12 to 14); 2 of the helper cases (criteria 16 and 17, `report_json_prints_the_error_document_on_stdout`, `a_non_utf8_argument_under_json_prints_the_error_document`); and 644 cases whose expectations name the program, which item 126's definition carries. The controls 1 and 7, criteria 15, 18 and 19, and every other case passed.
10. The gate's GREEN state, with this file in the clone's `docs/items`: fmt and clippy clean. The same run (one-minute load 6.23 at its start and 3.76 at its end): 1,492 passed and 0 failed over 359 test binaries (1,485 and the 7 new), 10 min 45 s; an earlier run of the same state without this file passed the same 1,492 in 8 min 5 s. `git diff --no-renames --numstat` from d22ce73 to the GREEN, without tests and docs: 682 added and 585 removed lines in 46 files (`crates/*/src` 679 and 583: `shipmaster-core` 586 and 502, `shipmaster-app` 29 and 27, `shipmaster-cli` 29 and 23, the adapters 34 and 30, `shipmaster-platform` 1 and 1; `crates/shipmaster-cli/Cargo.toml` 1 and 1; `release-please-config.json` 2 and 1). The added lines exceed the removed ones by `own`, the `"by"` mapping, the second deny entry and the lines `cargo fmt` splits once a longer name makes them too long. 682 x 1.44 = 982.08, under 1,000 (694 raw). A first pass that missed 3 literals where `orq` follows a `\n` escape (`"\norq report: …"`) is fact 6's 651.
11. The docs of item 127 ("Docs" below), with every whole-word `orq` not glued to `.`, `/`, `-` or `_` renamed in a scratch clone of d22ce73 and measured by `git diff --no-renames --numstat`: `docs/specs/spec-04-cli.md` 56 changed lines, `docs/specs/spec-06-environment-contract.md` 40, `docs/specs/spec-05-queue-and-limits.md` 37, `README.md` 33, `docs/agents/README.md` 27, `docs/roadmap.md` 9, `docs/README.md` 5, `crates/shipmaster-cli/tests/fixtures/json-v1/README.md` 4, `docs/specs/spec-01-item-pipeline.md` 3, `docs/adr/adr-016.md` 2 (its "Implementation at main" line and its spec-04 Consequences line), `docs/architecture.md` 2, `docs/github-ci.md` 2, `docs/specs/spec-02-journal-resume.md` 1, `AGENTS.md` 1 (its line on `orq run` and the lock): 222. With them this item would be 904 raw lines, 1,301.76 at 1.44x. Lines whose wording needs more than the word (for example the README's "the command stays `orq`") are among these 222.
12. The prototype `shipmaster` binary, at GREEN: `shipmaster --version` printed `shipmaster 0.46.0`; each usage line of Frozen interface, exit 2; `shipmaster status <missing file>` printed `shipmaster refused: queue file <file> cannot be read`, `Why: <file> does not exist`, `Next: give shipmaster the path of a queue file it can read`, exit 1, and with `--json` an `orq-error` document with `"by": "orq"` and those lines; `shipmaster status --json --bogus` a usage document with `"by": "orq"`, `"what": "shipmaster status <file> [--json]"`, exit 2.

## Behavior

### `shipmaster-cli`

- `Cargo.toml`: the `[[bin]]` is `name = "shipmaster"`, `path = "src/main.rs"` (the RED's stub; the GREEN keeps it).
- `main.rs`, `answer.rs`, `pending.rs`, `watch.rs`, `argv.rs`: the usage lines, the `--version` line, the refusals and the program fallback say `shipmaster` (choice 5).

### `shipmaster-app`

- `json.rs`: `error_json` writes `"by": "orq"` when `by` is `"shipmaster"`, else `by`; `usage_document` strips `shipmaster: usage: ` and passes `"orq"` as `by` (choice 7). `rules.rs`, `run.rs`, `watch.rs`, `queue.rs`: their texts (choice 5).

### `shipmaster-core`

- Every text of choice 5 (refusals, progress and queue lines, report, status and pending texts, Next lines, session prompts, the PR body).
- `pending.rs`: a private `own(line, suffix)` returns the rest after `shipmaster<suffix>` or `orq<suffix>`; `pr_line`, the last-run search and the merge wait use it (choice 9).

### Adapters and `shipmaster-platform`

- `shipmaster-adapter-agent`: `CLAUDE_SETTINGS`'s deny array (choice 8); its refusals and children's log lines (`shipmaster queue: starting …`, `shipmaster queue: cannot start: …`, `shipmaster queue: pid <pid> ended with …`).
- `shipmaster-adapter-item-files`, `-journal`, `-notify`, `-shipcraft`: their texts (choice 5).
- `shipmaster-platform`: the cut marker `[shipmaster: <n> bytes cut]`.

### Release config

- `release-please-config.json` as in Frozen interface; `.release-please-manifest.json`, `version.txt` and `CHANGELOG.md` unchanged.

### Docs (none in this item; item 127's, listed here)

- `docs/specs/spec-04-cli.md`: the product-name line becomes "Product name: Shipmaster (ADR-016). The command is `shipmaster`."; every `orq` that names the command or quotes its output becomes `shipmaster` (`shipmaster run …`, `shipmaster: usage: …`, `shipmaster refused: …`, `shipmaster queue: …`, the `--notify` example's title); paths, `ORQ_*` names and schema names stay; the open question "Command name" says it was settled on 2026-12-13 (item 123).
- One rule for every other living doc: every `orq` that names the command or the program (in prose, backticks or a quoted line) becomes `shipmaster`, under the same exceptions (choice 6's names, `ORQ_*`, schema names, paths). The files (fact 11): `README.md`, `docs/README.md`, `docs/agents/README.md`, `docs/architecture.md`, `docs/github-ci.md`, `docs/roadmap.md`, `docs/specs/spec-01-item-pipeline.md`, `spec-02-journal-resume.md`, `spec-05-queue-and-limits.md`, `spec-06-environment-contract.md` (all of it, not only its quoted lines), `AGENTS.md`'s line on `orq run` and the lock (sessions read it), and `crates/shipmaster-cli/tests/fixtures/json-v1/README.md` (the golden files' notes; a Markdown file under `test_globs`, changed by item 127 when no lock is open, together with its stale `crates/orq-cli/tests/json_snapshots.rs` path).
- `docs/adr/adr-016.md`: its "Implementation at main" line says R2 is done (the command is `shipmaster`, item 123), and its Consequences line on spec-04 says spec-04's `orq` became `shipmaster` with R2; the rest of the ADR's body stays.
- Not changed (history or not prose about the command): item docs, other ADR bodies, `docs/escapes/` (records and their README table), `docs/baseline/`, `docs/agents/samples/` (captured output), `CHANGELOG.md`.
- `.shipcraft.toml`: `[report] release_tags` covers both tag families (choice 10, open decision (h)).

## Frozen interface

The binary:

```toml
# crates/shipmaster-cli/Cargo.toml: the only [[bin]]
[[bin]]
name = "shipmaster"
path = "src/main.rs"
```

Tests reach it as `env!("CARGO_BIN_EXE_shipmaster")`. There is no `orq` binary and no alias.

What it prints (each `<…>` as today):

```text
shipmaster --version                    -> stdout "shipmaster <version.txt, trimmed>\n", exit 0
shipmaster: usage: shipmaster run <project> <item> [--dry-run] | shipmaster --version
shipmaster: usage: shipmaster status <file> [--json]
shipmaster: usage: shipmaster queue <file> [--once]
shipmaster: usage: shipmaster pending <file> [--json]
shipmaster: usage: shipmaster answer <file> <id> retry|hold [--json]
shipmaster: usage: shipmaster report <project> [<item>] [--json]
shipmaster: usage: shipmaster watch <file> <project> <id> [--json] [--after=<cursor>] [--limit=<n>] [--follow]
shipmaster refused: <what>              (the program's own refusals; Why and Next as today, with the rule below)
```

The rule for every other text: each line, Why, Next, prompt, PR body or marker that said `orq` where `orq` names the program or one of its commands says `shipmaster`, and nothing else in it changes (choice 5): for example `shipmaster: red started: <role>`, `shipmaster queue: started <project> <id> (fresh), pid <pid>, log <log>`, `shipmaster status of <file>`, `shipmaster report: journal <path>`, `pending: <n> waiting for a person; shipmaster status <file> shows the rest`, `Next: … then run shipmaster run again`, `[shipmaster: <n> bytes cut]`, `Opened by shipmaster run on <branch>. shipmaster never merges; the owner does (ADR-009).` Choice 6's names do not change.

JSON (item 124 changes these, not this item): every document keeps its `orq-*` schema name and version 1; an `orq-error` document of the program's own refusal or usage has `"by": "orq"`; its `what`, `why`, `next`, `text` and `lines`, and every other value that quoted a line, say `shipmaster` by the rule above.

Claude sessions' settings, the deny array, exactly:

```json
["Bash(git push:*)","Bash(gh:*)","Bash(shipcraft pr:*)","Bash(shipcraft merge:*)","Bash(shipcraft red:*)","Bash(shipmaster:*)","Bash(orq:*)","WebFetch","WebSearch","SendMessage","ListAgents","RemoteTrigger","CronCreate","PushNotification"]
```

The rest of `CLAUDE_SETTINGS` is unchanged.

Queue logs (`shipmaster_core::pending_log_facts`, signature unchanged): each of `<name> queue: starting `, `<name>: pr #<n> <url> at <sha>`, `<name>: waiting for your merge of PR #`, `<name>: merged ` and `<name> queue: pid ` is read with `<name>` `shipmaster` or `orq`; any other name is not read.

release-please:

```json
{
  "$schema": "https://raw.githubusercontent.com/googleapis/release-please/main/schemas/config.json",
  "bootstrap-sha": "<the commit of the last chore(main): release shipcraft-orchestrator <version> on the GREEN's main>",
  "packages": {
    ".": {
      "release-type": "simple",
      "package-name": "shipmaster",
      "initial-version": "0.1.0",
      "bump-minor-pre-major": true
    }
  }
}
```

`.release-please-manifest.json` stays `{".": "<the current version>"}`, equal to `version.txt`.

Unchanged: every argument, flag, exit code and refusal code (item 093); every JSON key and schema name; `ORQ_SESSION` and every `ORQ_*` name; every path the program writes (spec-04's "What orq writes"); every public Rust item.

## Acceptance criteria (countable)

Criteria 1 to 5 are `#[test]` functions in `crates/shipmaster-cli/tests/program_name.rs` (a new file), running `env!("CARGO_BIN_EXE_shipmaster")` with `ORQ_SESSION` removed.

1. `the_only_binary_is_named_shipmaster` (control): the `name`s of the `[[bin]]` tables of `crates/shipmaster-cli/Cargo.toml` are exactly `["shipmaster"]`, and the binary's file stem is `shipmaster`. Passes at RED: the stub renamed it.
2. `version_prints_shipmaster_and_the_version_file`: `--version` exits 0 and prints exactly `shipmaster <version.txt, trimmed>\n` on stdout, nothing on stderr. Fails at RED: `orq 0.46.0`.
3. `every_usage_line_names_shipmaster`: no argument, `bogus` and `run` print the run usage line; `status`, `queue`, `pending`, `answer`, `report` and `watch` alone print theirs; each exactly as in Frozen interface with a newline, on stderr, exit 2, nothing on stdout. Fails at RED: `orq: usage: …`.
4. `refusals_say_shipmaster_and_the_error_document_keeps_by_orq`: `status <missing file>` prints exactly the three lines of fact 12, exit 1; with `--json`, `schema` `orq-error`, `by` `orq`, `lines[0]` `shipmaster refused: queue file <file> cannot be read`, `next` `give shipmaster the path of a queue file it can read`; `status --json --bogus` gives `schema` `orq-error`, `code` `usage`, `by` `orq`, `what` `shipmaster status <file> [--json]`, `text` `shipmaster: usage: shipmaster status <file> [--json]`, exit 2. Fails at RED: `orq refused: …`.
5. `release_please_tags_shipmaster_and_continues_the_version`: `release-please-config.json`'s package `"."` has `package-name` `shipmaster`, `release-type` `simple` and no `component`; `bootstrap-sha` is 40 hexadecimal digits; `.release-please-manifest.json` is exactly `{".": <version.txt, trimmed>}`. Fails at RED: `shipcraft-orchestrator`.

Criteria 6 and 7 are in `crates/shipmaster-core/tests/pending_log_names.rs` (a new file), calling `pending_log_facts` on a log of three lines under a name: `<name> queue: starting /bin/x run /r/p1 901 --worktree --queue=/q.toml`, `<name>: pr #12 https://github.com/o/r/pull/12 at aaaaaaa`, `<name>: waiting for your merge of PR #12 (…); <name> never merges`.

6. `a_log_written_under_shipmaster_gives_its_pr_and_merge_wait`: under `shipmaster`: PR 12 with its URL and a merge wait; with `shipmaster: merged …` after it, no merge wait; an `orq` run followed by a `shipmaster` run of PR 13 gives PR 13 and a merge wait (the last run is the last start line under either name); with `shipmaster queue: pid 41 ended with exit 1` after it, no merge wait. Fails at RED: no PR is read.
7. `a_log_an_older_run_wrote_under_orq_is_still_read` (control): under `orq`: PR 12 and a merge wait; with `orq: merged …`, none; under `shipmasterx`: no PR and no merge wait. Passes at RED: today's reading.

At RED, criteria 2 to 6 fail and the controls 1 and 7 pass.

### Locked cases changed in place

8 to 11. `crates/shipmaster-cli/tests/json_snapshots.rs`' `orq_pending_v1_matches_its_golden_file`, `orq_report_v1_matches_its_golden_file`, `orq_error_v1_matches_its_golden_file` and `orq_answer_v1_matches_its_golden_file`: their golden files in `crates/shipmaster-cli/tests/fixtures/json-v1/` change values only (item 085): every whole-word `orq` that names the program in a value becomes `shipmaster` (17 lines: `orq-answer.json` 1, `orq-error.json` 4, `orq-pending.json` 3, `orq-report.json` 9); `"by": "orq"`, the schema names, the key `orq_actions`, the `<orq>` placeholder and the paths stay. The test file does not change. Each fails at RED and passes at GREEN.

12 to 14. The deny list: `crates/shipmaster-adapter-agent/tests/argv.rs`' constant `CLAUDE_SETTINGS` (pinned by `bare_claude_argv_uses_auto_and_no_model_defaults` and `claude_full_and_independent_options_use_exact_argv`) and the array in `session_sandbox.rs`' `claude_settings_turn_on_a_strict_sandbox`: `"Bash(orq:*)"` becomes `"Bash(shipmaster:*)", "Bash(orq:*)"`, nothing else. Each fails at RED.

15 to 19. `"by"` (choice 7): the helper `error_document` in `crates/shipmaster-cli/tests/json_errors.rs` (used by `status_and_pending_json_print_the_error_document_on_stdout`, `report_json_prints_the_error_document_on_stdout` and `a_non_utf8_argument_under_json_prints_the_error_document`) and in `answer_json.rs` (used by `answer_json_refusals_print_the_error_document` and `pending_entries_list_the_answers_orq_answer_takes`): `"by":r.by()` becomes `"by":if r.by() == "shipmaster" { "orq" } else { r.by() }`, nothing else. 16 and 17 fail at RED through item 126's definition; 15, 18 and 19 pass at RED (their expectations derive the name from what the command printed) and need the helper at GREEN.

The 644 other cases of fact 9 are not changed in place: their expectations name the program through item 126's definition, which the RED flips (choice 2). They fail at RED and pass at GREEN.

### Locked cases the change could affect

- Every case of the 167 test binaries of fact 9: covered above.
- `crates/shipmaster-cli/tests/watch_snapshots.rs` and the five `orq-watch-*.json`: no value names the program (fact 8); unchanged, passing.
- `crates/shipmaster-app/tests/documents.rs`: its `"by": "orq"` literals stay; its refusal and usage texts name the program through item 126's definition.
- `shipmaster-arch` whole: no dependency, file or public item changes.
- The two source scans of choice 2 (`app_run_state.rs`' `the_app_layer_keeps_no_run_state_in_statics_and_reads_no_progress_line`, `run_state_source.rs`' `orq_cli_reads_no_progress_line_back`): through item 126's definition they exempt `strip_prefix("shipmaster: usage: ")` (the GREEN's `usage_document`) and look for `shipmaster: ` patterns; they pass at RED and GREEN. They no longer look for `orq: ` patterns (L8).

Which case covers which boundary: the binary, 1; `--version`, 2; usage lines, 3; refusals and `"by"`, 4 and 15 to 19; release tags, 5; queue logs under each name, 6 and 7; the golden documents, 8 to 11; the deny list, 12 to 14; every other line, the 644 cases.

## Limits and open points for later items (not tested here)

- L1: there is no `orq` command after this item. A script, a shell alias, a cron line or a desktop app that calls `orq` fails until it calls `shipmaster`; a queue's children are started through the running binary's own path, so a running `orq queue` keeps starting `orq` children until it is restarted from the new binary.
- L2: the `"by": "orq"` mapping (choice 7) lives one item: item 124 removes it.
- L3: the guards of choices 8 and 9 live one release; no item removes them yet (open decision (f)).
- L4: `orq-readings.md`, `orq-wrong-test.json`, thread names and `ORQ_VERSION` keep `orq` (open decision (g)); comments and doc comments still say `orq` until a mechanical cleanup.
- L5: the release config is tested by its fields and its reading was checked in release-please's source, not by running release-please; the first `shipmaster` release PR is read by hand (open decision (d)).
- L6: the size margin is 12 raw lines (choice 3); a GREEN that writes the same change in more lines stops at its size gate.
- L7: the lock lists about 658 cases failing at RED (Process, "The RED"); whether `shipcraft red` accepts that many was not checked (it was not run by the gate).
- L8: after the flip, the two source scans of choice 2 check the app and CLI sources for the new name only; code that parses an old `orq: ` line there during the one-release window is not caught by them (only `pending.rs`, in `shipmaster-core`, reads old lines, by choice 9).

## Expected size

7 new test cases (criteria 1 to 7), 2 of them controls (1 and 7), and 12 locked cases changed in place (criteria 8 to 19): 19, under the caps of 24 and 40. 644 more locked cases change their expected text through item 126's one definition (choice 2, open decision (a)); 656 locked cases in all expect a new text (fact 6).

Product lines, measured by the pre-RED gate from d22ce73 to its GREEN (fact 10): 682 added (679 in `crates/*/src`, 1 in `Cargo.toml`, 2 in `release-please-config.json`), 982.08 at 1.44x, under the 1,000-line split rule with the docs moved to item 127 (choice 3); the GREEN's size gate stops above 694 raw lines. Removed: 585. Tests: 3,140 added and 2,764 removed lines in the gate's end state, most of them item 126's, for information only.

Split: item 126 (mechanical, before the RED: the program's name in tests through one definition, the `env!` calls and the two source scans included) and item 127 (mechanical, after the merge: the docs and `.shipcraft.toml`'s `release_tags`). Both numbers are reserved by this item (choice 2).

## For the desktop app

The text the orchestrating session sends the desktop app's session after the merge:

> The command is now `shipmaster`, with no `orq` alias: start `shipmaster status <file> --json`, `shipmaster pending …`, `shipmaster watch …` and the rest by that name, and find it on PATH as `shipmaster`. `shipmaster --version` prints `shipmaster <version>`.
>
> - Every text says `shipmaster`: usage lines (`shipmaster: usage: …`), refusals (`shipmaster refused: …`), Next lines (`run shipmaster run again`) and progress lines. If you match a refusal's first line, match `<by> refused: ` with any `<by>`.
> - The JSON documents keep their schema names (`orq-status`, `orq-pending`, `orq-report`, `orq-error`, `orq-answer`, `orq-watch`, all version 1) and their keys; an `orq-error` document of the program's own refusal still says `"by": "orq"` while its `text`, `lines`, `what`, `why` and `next` say `shipmaster`. Item 124 changes the schema names and `"by"` in the same release: accept both `orq-*` and `shipmaster-*` and both `"by"` values, as planned.
> - The golden files in `crates/shipmaster-cli/tests/fixtures/json-v1/` changed text values in this item's commit: `orq-pending.json`, `orq-report.json`, `orq-error.json` and `orq-answer.json` (17 lines, `orq` to `shipmaster` where it names the program); their schema names, keys and `"by"` did not change.
> - The `ORQ_*` variables, the `.orq` folders and the files on disk do not change in this item (item 125).
