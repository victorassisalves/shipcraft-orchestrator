# Item 043: the file system, not a name table, says which listed path is the wrong-test report (0.2 Flow)

Area: resume, run, git, item-files

Fixes release: shipcraft-orchestrator-v0.12.0

A fix of shipped behavior. orq finds the GREEN's report by reading `<root>/orq-wrong-test.json` through the file system. But three places decide by the name git lists: item 038's step 0, item 039's repair stray check, and `GitCli::stash_push`. Item 042 made the name rule fold ASCII case and `ſ` (U+017F). On this Mac's APFS, the ligatures `ﬅ` (U+FB05) and `ﬆ` (U+FB06) also fold to `st`, so `orq-wrong-teﬅ.json` is the report to the file system and not to the name rule. A restart then meets item 013's rule (b), whose Next says to stash the tree, and the next restart opens the PR. This item asks the file system instead: a listed path is the report when its first component is the same file as `<root>/orq-wrong-test.json`. That holds on every file system that gives each file one stable (device, inode) pair (Limits). The name rule stays as a fast path, so orq never refuses less than v0.17.0 does.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: option (b) of the task for step 0 and the repair's stray check. A path is the report when the name rule (item 042's `is_report_path`) says so, or when the file system's identity says so: `symlink_metadata` of `<root>/<first component>` and of `<root>/orq-wrong-test.json` give the same device and inode. The identity is a new default-bodied method of the port `WrongTestFiles`, `is_report_file`. Its default is `Ok(false)`, so every fake that does not override it keeps today's results.
- choice 2: option (a) is not taken. With no new port, reading `<root>/orq-wrong-test.json` under the step-0 gates whatever git lists flips five locked cases in four files (fact 5). With a new default-bodied port ("is the file there", default `Ok(false)`), it flips none. But the stray check must still name the listed path in W9's Why, so (a) needs a second, per-path method anyway. Option (b) serves step 0, the stray check and the set-aside with one method.
- choice 3: option (c) as written cannot work for `stash_push`: when it runs, `keep_report` has already moved the report out of the checkout, so no file is left to compare (fact 4). So orq takes the identity at step 9a, before the move, over the paths step 9 already listed (no new git call). It passes the matches to a new default-bodied method of `VcsStash`, `stash_push_unstaging`, whose default is `stash_push(message)`. `GitCli` adds `:(top,literal)<path>` for each one to the same `git reset -q --` as item 042's `icase` pathspec (one command).
- choice 4: errors fail closed, each in its caller's way. In step 0, an identity error counts as a match, and the read decides. In the stray check, it is W0, the repair's port-error refusal. In the set-aside, it counts as a match too: the path is unstaged. Unstaging a path that is not the report only drops its index entry; the stash keeps its content and the restore brings it back unstaged (fact 9).
- choice 5: the `Fixes release:` line names v0.12.0, the oldest release with the defect: item 037's stray check and `stash_push` matched the exact name there. The release that first shipped `is_report_path` is v0.14.0 (fact 8); the defect is older than the function, so the line names the older release. The PR body names the others: v0.13.0 (item 038's step 0), v0.14.0 (`is_report_path`, item 039), and item 042's rule, released as 0.17.0 (81101dd). This clone has no tag `shipcraft-orchestrator-v0.17.0` (fact 8), so item 040's T1 would refuse that line. Item 042 did the same (it named v0.5.0). No `Reported at:` line: the time the two skeptics of item 042 first reported it is not known.
- choice 6: additive only. Two default-bodied port methods. No public signature changes, no new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change. No locked test changes. No text changes.

Open decisions for Victor, raised in the PR:
- (a) a hard link to the report at the top (`alias.json`) is now the report while the report is there: it shares the inode (fact 6). Step 0 then reads, which fails closed. In the set-aside, a listed `alias.json` is passed to `stash_push_unstaging`: it rides the stash as an untracked file and comes back at the restore, holding the report's JSON. GREEN 2's step 4a does not see it, because the report's own name is gone by then. The stray check never sees it: `keep_report` has moved the report out before step 8, so the identity there only catches a report spelling the repair RED itself wrote. A symbolic link is not the report (`lstat`, as `read` refuses a link).
- (b) an identity error in the set-aside counts as a match (choice 4): the path is unstaged, so a report spelling never rides the stash staged. The alternative is to skip the path; a report that then rides the stash comes back at the restore, where GREEN 2's step 4a refuses W13 (fact 4). A W0 right before the set-aside was not taken: it adds a refusal on a path where the read just succeeded.
- (c) item 042's open decision (a) stays: the name rule is kept, so on a case-sensitive file system `Orq-Wrong-Test.json` still reads at step 0 (and finds nothing) and is still W9 in the repair.

The file is `docs/items/item-043-report-by-file-system.md`, so the branch is `item/043-report-by-file-system`.

Sources. AGENTS.md, `.shipcraft/briefs/red.md` ("two cases per rule", passing controls), item 020 (its sections), item 037 (choice 6), item 038 (Status, step 0, R2), item 039 (choice 9, criteria 9 to 12), item 040 (the `Fixes release:` rules, T1) and item 042 (whole). Code read at 81101dd: `crates/orq-core/src/repair.rs`, `crates/orq-core/src/lib.rs` (`Repairs`, `ReportAt`, `GreenFacts::check`, step 4a, `stale_report`), `crates/orq-core/src/pr/journaled/resumable/repairs.rs` (step 9a, step 1, steps 4 to 8, `is_report_path`, `top_report`, `report_before_rules`, `report_before_pr`), `crates/orq-adapter-item-files/src/lib.rs` (`read_report`), `crates/orq-adapter-git/src/lib.rs` (`changed_paths`, `stash_push`, `stash_restore`), `crates/orq-adapter-journal/src/lib.rs` (`keep_report`) and `crates/orq-cli/src/main.rs` line 505. Tests opened: `repair_report_case.rs`, the fixtures `repair_gaps_support.rs` and `repair_resume_support.rs`, `git_stash_report_case.rs`, `wrong_test_file.rs` and `item_areas.rs` (criterion 10). The other locked tests named here were run, not opened. `docs/specs`, `docs/adr`, `docs/prd.md`, `docs/roadmap.md` and `README.md` were searched for the report's name, with no hit. Items 001 to 042 are on main at 81101dd.

## Discovery card

- Problem:
  - On APFS, a GREEN that leaves `orq-wrong-teﬅ.json` (or `ﬆ`) has left the report: step 9a's read finds it. git lists it under that spelling (fact 1). Item 042's rule compares char by char with an equal count, so the one-char ligature for `st` never matches.
  - On a restart, item 038's step 0 misses it. Rule (b) refuses, and its Next says `git stash push --include-untracked`. That hides the report, and the next restart opens the PR. A committed `orq-wrong-teﬆ.json` meets rule (d2) instead of R2 (fact 3).
  - A repair RED that leaves `orq-wrong-teﬅ.json` gets it into the redo commit (fact 3).
  - A GREEN that staged `orq-wrong-teﬅ.json` gets it into orq's stash. The restore puts it back at the top, and GREEN 2's step 4a refuses W13 (fact 4). This one fails closed today.
  - A name table is tied to one file system's folding. Other case-insensitive file systems, and later Unicode versions, may fold other names.
- Success signal:
  - With fakes, a restart whose listed path the identity says is the report refuses R2 after one read. One it says is not gives rule (b) with no read.
  - A repair RED that leaves such a path is refused W9, with no redo and no commit.
  - The set-aside passes each listed spelling of the report, and each path it could not compare, to `stash_push_unstaging`, found before the move.
  - On the real file system, `ItemFiles::is_report_file` agrees with `ItemFiles::read` for every spelling, and a staged `orq-wrong-teﬅ.json` is not in the stash `GitCli` makes.
- Out of this item: see Limits.
- Process:
  - The RED writes three new test files: `crates/orq-core/tests/repair_report_identity.rs`, `crates/orq-adapter-item-files/tests/wrong_test_identity.rs` and `crates/orq-adapter-git/tests/git_stash_report_spelling.rs`.
  - Its stubs: the two default-bodied methods in `crates/orq-core/src/repair.rs`, exactly as the Frozen interface writes them (bodies included). Nothing else in product code.
  - Before `shipcraft red`, the RED runs the three test files and sees 10 cases fail and 4 pass. The 4 that pass are controls: criteria 5, 7, 11 and 14. Criterion 10 fails only on a case-folding file system, as this Mac's APFS is (fact 1). If criterion 10 passes at RED, the target folder is on a case-sensitive volume: the RED says so in its report and runs on a case-insensitive one.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.12.0` (choice 5). orq builds that command from the `Fixes release:` line when it runs the RED. The tests, the stubs and the lock go in one commit, `test: RED for item 043`.
  - The GREEN overrides `is_report_file` in `ItemFiles` and `stash_push_unstaging` in `GitCli`, changes step 0, the stray check and the set-aside in `repairs.rs`, carries step 9's listing to the repair (`lib.rs`, crate-private), and makes one commit.

## Measured for this item

Checked on 2026-12-08 (UTC) on macOS 27.2 (APFS, case-insensitive) with rustc 1.99.1, cargo 1.99.1 and git 2.54.0 (Apple Git-157). Facts 1, 2, 4 and 9 ran in throwaway folders and repositories. Facts 3, 5, 6 and 7 ran in a scratch copy of the tracked files at 81101dd (`git archive`) with its own target folder. All were deleted afterwards. Nothing ran in the real checkout but reads. No agent, no `shipcraft` and no `gh` ran.

1. Spellings on APFS. `git init` set `core.ignorecase` and `core.precomposeunicode` to `true`. Each of `orq-wrong-teﬅ.json` (U+FB05), `orq-wrong-teﬆ.json` (U+FB06), `orq-wrong-teſt.json` (U+017F) and `Orq-Wrong-Test.json`, created alone, was found as `orq-wrong-test.json`, with the same device and inode. `git status --porcelain=v1 -z --untracked-files=all --no-renames` (`changed_paths`) listed each under its own spelling, for example `?? orq-wrong-te\xef\xac\x85.json`.
2. A scan of APFS's folding. In an empty folder holding only `orq-wrong-test.json`, `lstat` was tried on every name made by one change: each of the 12 distinct chars replaced by one code point, each adjacent pair replaced by one code point, and one code point inserted at index 1 and at the end. Every code point from U+0001 to U+10FFFF was tried, but the surrogates and `/` (about 35 million names, 102 s). The only hits: the ASCII upper case of each letter, U+017F for `s`, and U+FB05 and U+FB06 for `st`. Not tried: two or more code points for one char, and insertions at other indexes. The report's name is ASCII with no `k` and no letter that has a decomposition, so the Kelvin sign (U+212A) and NFC or NFD forms cannot spell it. git lists NFC names (`core.precomposeunicode=true`), and APFS's lookup ignores normalization, so `<root>/<listed path>` reaches the same file either way. The identity rule makes the table moot.
3. Today's code at 81101dd, with the fakes of the locked `repair_report_case.rs`:
   - step 0 on `resumed_pr(false)`, rows `w2rows(false)`, the read giving `NOTREG`: the dirty paths `[orq-wrong-teﬅ.json]` and `[orq-wrong-teﬆ.json]` each gave `rule_b(<path>)` with no read. The committed paths `[LOCK, TEST, orq-wrong-teﬆ.json]` with `head_paths` `[GREEN_PATH]` gave rule (d2) (`item/002-rounds-and-sha has commits after lock .shipcraft/locks/66a3beb6a1da.json closed`) with no read;
   - the repair (`reporting()`, the sixth dirty read `[TEST, orq-wrong-teﬅ.json]`) ended `Ok`, with one `redo` and one `commit:test: repair the RED for item 002`.
4. The stash. In a throwaway repository: `a.txt` changed and `orq-wrong-teﬅ.json` written, `git add -A`, then `orq-wrong-test.json` moved out of the checkout (as `keep_report` does; APFS moved the ligature file). `git status --porcelain` showed `AD "orq-wrong-te\357\254\205.json"`: the index entry stays, the file is gone. After `git reset -q -- ':(top,icase,literal)orq-wrong-test.json'` (today's `stash_push`), the entry was still `AD`. `git stash push --include-untracked` took it: `git stash show --include-untracked --name-only stash@{0}` listed `a.txt` and the ligature name. `git stash apply` brought it back as `A`, and `ls orq-wrong-test.json` found it. By code reading: the repair moves the report (`keep_report`, a `fs::rename`) before the push and before the stray check; GREEN 2 then starts through `run_green`, whose step 4a reads `<root>/orq-wrong-test.json` and refuses W13. A literal pathspec that matches nothing (`git reset -q -- ':(top,literal)nosuch.json'`) exits 0, and `':(top,literal)orq-*.json'` does not match `orq-a.json`.
5. Option (a) measured. With step 0 reading under its gates whatever the paths (the name test removed), five locked cases failed: `directory_report_in_dirty_or_committed_paths_refuses_before_generic_dirty_rule` (`repair_report_dir.rs`), `case_matching_does_not_invent_a_report_or_match_nested_and_longer_names` (`repair_report_case.rs`), `closed_lock_after_recorded_redo_matches_normal_pr_resume_with_or_without_stash` and `finished_repair_checks_ancestry_still_stashed_work_and_reports_before_opening_pr` (`repair_redo_commit.rs`), and `report_gate_covers_good_fix_bypass_with_or_without_lock_in_fix_row` (`repair_closed_lock.rs`). Each pins either "no `report:` call" or an exact call log, or a result of rule (b) with a report read queued; the extra read breaks it.
6. The identity on APFS, prototyped in `ItemFiles` (`symlink_metadata`, then `MetadataExt::dev` and `ino`), `<root>` holding `orq-wrong-test.json`:
   - `orq-wrong-test.json`, a hard link `alias.json`, and each spelling of fact 1 written alone: `Ok(true)`;
   - a directory `orq-wrong-test.json` holding `x`: `orq-wrong-test.json/x` and `ORQ-WRONG-TEST.JSON/x` both `Ok(true)`;
   - `other.json` (same bytes), a symbolic link `link.json -> orq-wrong-test.json`, a hard link `docs/alias.json`, and a missing `gone.json`: `Ok(false)`; with no report, `other.json`: `Ok(false)`;
   - `<root>` set to mode `0o600`: `Err(Failed { what: "orq-wrong-test.json", detail: "orq-wrong-test.json cannot be compared with other.json: Permission denied (os error 13)" })`.
7. The whole change, prototyped as Behavior says, with the 14 cases of the first draft of this file: every case of the workspace passed in one run (`cargo test --workspace --no-fail-fast`), the 14 new ones included. With only the two stubs, 10 of the 14 failed and criteria 5, 7, 11 and 14 passed. After `cargo fmt`, `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` printed nothing, with the 14 cases in place. The product diff was about 100 changed lines. After review, the sub-cases of criteria 3, 6 and 8 and the set-aside's error rule changed; they were traced through the fixtures by hand, not run. The 10-fail and 4-pass split holds by that trace: with the stubs, no product code calls the identity or the new stash method.
8. Releases. `git tag` lists tags up to `shipcraft-orchestrator-v0.16.0`; `git tag -l '*0.17*'` and `git tag --points-at 81101dd` print nothing. At `shipcraft-orchestrator-v0.12.0`, the stray check had `path.as_str() == WRONG_TEST_FILE` and the pathspec was `:(top,literal)`. `report_before_rules` first appears at v0.13.0 and `fn is_report_path` at v0.14.0 (`git log -S` names a475289, item 039).
9. Unstaging and the stash. In a throwaway repository, a tracked `t.txt` modified and a new `new.txt`, both staged (`M  t.txt`, `A  new.txt`). `git reset -q -- ':(top,icase,literal)orq-wrong-test.json' ':(top,literal)t.txt' ':(top,literal)new.txt'` exited 0 and left ` M t.txt` and `?? new.txt`. After `git stash push --include-untracked` the status was empty; after `git stash apply` it was ` M t.txt` and `?? new.txt`, with both contents intact. A FIFO named `orq-wrong-teﬅ.json` at the top was not listed by `git status --porcelain=v1 -z -uall --no-renames`, and `git stash push --include-untracked` (exit 0) left it in place.

## Choices

1. The rule (Status choice 1). "Is the report" means: the file system opens the same file for both names. That is what `read` relies on. A name table cannot know a file system's folding (facts 1 and 2). The identity needs no table and holds on every file system that gives each file one stable (device, inode) pair, as APFS, HFS+, ext4 and other local POSIX file systems do: on a case-sensitive one, `Orq-Wrong-Test.json` and `orq-wrong-test.json` are two files with two inodes.
2. The name rule stays, in front, in step 0 and the stray check (Status choice 1). The identity is asked only when the name rule says no. So no path that v0.17.0 refuses is let through, a deleted entry `orq-wrong-test.json` still reads at step 0 as today (the read then finds nothing), and fakes keep today's results.
3. `lstat`, not `stat`. `read` refuses a symbolic link at `<root>/orq-wrong-test.json`. A link elsewhere that points to the report is a link, not the report. A link at the report's own name compares with itself and is the report, so the read refuses it as today. The identity never opens either path, so a FIFO cannot block it.
4. Only the first component is compared, as item 039's directory form. `docs/alias.json` is never the report, even as a hard link to it.
5. Option (a) is not taken (Status choice 2, fact 5).
6. The set-aside (Status choice 3). Step 9 lists the GREEN's paths before step 9a's read. The repair compares each with the report before `keep_report` moves it, and keeps the matches and the errors in the listing's order (`GitCli::changed_paths` sorts it). A new `git` call there would shift the positional fakes of every locked repair case (`f.dirty[5]`, the stash queues), so none is added. `GitCli::stash_push` keeps its behavior: it is `stash_push_unstaging(message, &[])`. The name rule is not asked here: `GitCli`'s `:(top,icase,literal)` reset already covers its spellings (item 042).
7. Errors (Status choice 4). An I/O error other than "not found" on either `lstat` is `ToolError::Failed { what: "orq-wrong-test.json", detail: "orq-wrong-test.json cannot be compared with <first>: <error>" }`, where `<first>` is the path's first component and `<error>` is the `io::Error`'s `Display`. "Not found" on either side is `Ok(false)`.
8. Unix only, as the crate already is: `queue_file.rs` uses `std::os::unix::fs::MetadataExt`.
9. The `Area:` line names `git` for `GitCli::stash_push_unstaging`, `item-files` for `ItemFiles::is_report_file`, `resume` for step 0 and `run` for the repair.
10. Not taken: asking the identity once per distinct first component. It saves a few `lstat` calls and adds a rule no case pins.

## Behavior

### The report port (`orq-core`, `repair.rs`)

`WrongTestFiles` gains `is_report_file(root, path)`, with the default body `Ok(false)`. `VcsStash` gains `stash_push_unstaging(message, paths)`, with the default body `self.stash_push(message)`. Both are written in the Frozen interface.

### `ItemFiles::is_report_file` (`orq-adapter-item-files`)

`<first>` is the text of `path` before its first `/` (the whole path when it has none). It takes `symlink_metadata` of `<root>/orq-wrong-test.json`. Not found: `Ok(false)`. Then of `<root>/<first>`. Not found: `Ok(false)`. Otherwise `Ok(true)` exactly when both have the same `dev()` and `ino()`. Any other error on either side: the error of Choice 7. It only calls `symlink_metadata`: it never opens either path, reads no file content and writes nothing.

### Step 0 (`orq-core`, `report_before_rules`)

The gates and their order do not change, and the identity is asked only after they pass. With no repair ports, step 0 asks nothing, as today. A path names the report when `is_report_path(path)` is true, or else when `files.is_report_file(<checkout root>, path)` gives `Ok(true)` or `Err(_)`. The paths are taken as today: the dirty ones, then the committed ones, each in the listing's order; orq may stop at the first match. When one names the report, orq reads `<root>/orq-wrong-test.json` once, as today: `Ok(Some)` is R2 (report), `Err` is R2 (unreadable), `Ok(None)` goes on to rules (b), (d) and (d2).

### The stray check (`orq-core`, the repair's step 8)

For each dirty path in the listing's order: a lock path other than the reported lock, or `is_report_path(path)`, or else `files.is_report_file(<root>, path)` giving `Ok(true)`, is the stray, and W9 names it as git listed it, as today. `Err(e)` from `is_report_file` stops the repair with W0 (`port_stop`), whose What is `<what> failed during the wrong-test repair`, Why the detail, Next the Next W0 has there today. orq stops at the first stray or error.

### The set-aside (`orq-core`, the repair's step 9a and step 1)

Before `keep_report`, the repair calls `files.is_report_file(<root>, path)` once for each path step 9 listed after the GREEN, in the listing's order, and keeps those that give `Ok(true)` or `Err(_)` (fail closed: unstaging a path that is not the report only drops its index entry, fact 9). Step 1 then calls `stash.stash_push_unstaging(<message>, <kept paths>)` instead of `stash_push(<message>)`, also with an empty list. Nothing else changes: the order of the other calls, the texts and the rows. `ReportAt` (crate-private) carries step 9's paths. The name rule is not asked here: `GitCli`'s `:(top,icase,literal)` reset already covers its spellings (item 042).

### `GitCli::stash_push_unstaging` (`orq-adapter-git`)

It runs `git reset -q -- :(top,icase,literal)orq-wrong-test.json :(top,literal)<p1> :(top,literal)<p2> …` (one command, one argument per pathspec, the given paths in order), then `git stash push --include-untracked -m <message>`. `GitCli::stash_push(message)` is `stash_push_unstaging(message, &[])`, which is today's two commands.

### Docs

None. `docs/specs`, `docs/adr`, `docs/prd.md`, `docs/roadmap.md` and `README.md` do not mention `orq-wrong-test.json` (checked with `grep`). This file records the amendments to item 037's choice 6 (the stash never holds the report staged, now under every listed spelling), item 038's step 0, item 039's choice 9 (the stray check) and item 042's choices 2 and 3 and its Limit on `ſ` in the stash.

## Limits and open points for later items (not tested here)

- Open decisions (a) to (c).
- File systems whose inode numbers are not stable per file (for example Linux CIFS mounted with `noserverino`, some FUSE or network volumes; not measured) can break the identity. If two names of one file get different numbers, the identity says no, and only the name rule is left (v0.17.0's behavior). If unrelated files share a number, it says yes wrongly, but only while `<root>/orq-wrong-test.json` exists: step 0 then reads, and the read decides; the stray check may name an innocent path in W9; the set-aside may unstage innocent staged files, which the restore brings back unstaged. Nothing is lost.
- When the checkout's top folder cannot be searched, the identity errors for every path, so step 0 refuses R2 (unreadable) for any listed path, even with no report there; the Why carries the OS error.
- When the set-aside's identity errors, innocent staged paths are unstaged too; the restore brings them back unstaged (a new file comes back untracked, fact 9).
- A report that git does not list (ignored, or a FIFO or socket, which git never lists; fact 9) is not caught by step 0, and `git stash push --include-untracked` leaves it in place. Step 1 (`report_before_pr`) reads `<root>/orq-wrong-test.json` on the pr path whatever git lists, as today.
- A staged report under a spelling the GREEN removed before step 9 (staged, then deleted, with no file left) cannot be compared. Item 042's `icase` reset still covers its ASCII spellings; another spelling rides the stash and comes back at the restore, where W13 refuses.
- The checks assume no other writer between orq's `git status`, the identity and the read. A report written after step 0's listing is not seen by step 0, as today. The order identity-then-read only turns a vanished report into rule (b) (criterion 2b), never into a PR.
- The rule's name half still exists twice, in core's `is_report_path` and in the `icase` pathspec, as item 042 left it.
- That step 0 asks the identity only after its gates pass is covered by code review, not by a case: the locked fakes keep the default `Ok(false)`.
- Criterion 10 is a control on a case-sensitive file system (GitHub's Linux job): there `read` finds none of the spellings, and the identity agrees. Criterion 12 needs a user whose `lstat` is refused in a folder of mode `0o600`; it panics with its own message as root. GitHub's runners are not root.
- Criterion 13 cannot tell `:(top)` apart, because `GitCli` runs at the project root.
- Live check: none needed. Step 0, the stray check and the set-aside are logic over ports and are covered with item 037's fakes. The identity runs on the real file system in criteria 9 to 12, and the pathspec on real git in criterion 13. No end-to-end case runs a ligature report through `orq run`; the wiring is unchanged: `orq run` already passes `ItemFiles` as the report port and `GitCli` as the stash port (`main.rs` line 505).

## Frozen interface

```rust
// crates/orq-core (repair.rs): two default-bodied methods. These are the RED's stubs,
// bodies included; the GREEN does not change them.
pub trait WrongTestFiles {
    fn read(&self, root: &Path) -> Result<Option<WrongTestReport>, ToolError>;
    // read_kept: default method, unchanged
    /// Item 043: whether the first component of `path` (as git lists it, relative to
    /// `root`) is the same file as `<root>/orq-wrong-test.json`, by the file system's
    /// identity without following links, whatever its spelling. `Ok(false)` when either
    /// is missing; `Err` when orq cannot tell. Default: `Ok(false)`.
    fn is_report_file(&self, root: &Path, path: &str) -> Result<bool, ToolError> {
        let _ = (root, path);
        Ok(false)
    }
}

pub trait VcsStash {
    fn stash_entries(&self) -> Result<Vec<(Sha, String)>, ToolError>;
    fn stash_push(&self, message: &str) -> Result<(), ToolError>;
    fn stash_restore(&self, stash: &Sha) -> Result<(), ToolError>;
    /// Item 043: `stash_push`, after the index entry of each of `paths` (paths as git
    /// lists them, relative to the top of the checkout, matched literally) goes back to
    /// HEAD's. Default: `stash_push(message)`.
    fn stash_push_unstaging(&self, message: &str, paths: &[String]) -> Result<(), ToolError> {
        let _ = paths;
        self.stash_push(message)
    }
}

pub const WRONG_TEST_FILE: &str = "orq-wrong-test.json"; // unchanged

// crates/orq-adapter-item-files: `impl orq_core::WrongTestFiles for ItemFiles` overrides
// `is_report_file`; `ItemFiles::new(project: &Path) -> ItemFiles` unchanged.
// crates/orq-adapter-git: `impl orq_core::VcsStash for GitCli` overrides
// `stash_push_unstaging`; `stash_push` keeps its behavior. `GitCli::new` and
// `GitCli::with_environment` unchanged.

// The error of `ItemFiles::is_report_file`:
//   ToolError::Failed { what: "orq-wrong-test.json",
//                       detail: "orq-wrong-test.json cannot be compared with <first>: <io::Error Display>" }
```

`orq run`'s flags, lines, refusal texts and exit codes do not change. The journal does not change.

## Acceptance criteria (countable)

Shared names, as in items 038, 039 and 042. `B` = `item/002-rounds-and-sha`. `LOCK` = `.shipcraft/locks/66a3beb6a1da.json`. `TEST` = `crates/x/tests/a.rs`. `GREEN_PATH` = `crates/demo/src/green.rs`. `KEPT` = `/work/project/.git/orq/items/002/wrong-test/green-1.json`. `FB05` = `orq-wrong-te\u{FB05}.json`. `FB06` = `orq-wrong-te\u{FB06}.json`. `NOTREG` = `Err(fail(WRONG_TEST_FILE, "orq-wrong-test.json is not a regular file"))`. `DENIED` = `orq-wrong-test.json cannot be compared with x.json: Permission denied (os error 13)`. `R2U` = the refusal What `item 002 has orq-wrong-test.json at the top of /work/project, and its lock closed on <B>`, Why `orq-wrong-test.json is not a regular file; orq opens no PR for a GREEN that left a report`, Next `r2next()`. `R2R` = the same What and Next, Why `the file reports t::b as a wrong test; orq opens no PR for a GREEN that reported a wrong test`. `MSG` = `orq: item 002 green 1 set aside for a wrong-test repair`. `BODY` = `{"test":"t::b","reason":"r"}`.

### In `orq-core` (`crates/orq-core/tests/repair_report_identity.rs`)

The file starts with `#![allow(dead_code)]` and `include!("fixtures/repair_resume_support.rs");`, as the locked `repair_report_case.rs`, and copies its `w2rows`. The fixture already defines `r2`, so the file names its R2 helper otherwise.

`IdFake { r: &RepairFake, same: Vec<String>, denied: Vec<String> }` implements:
- `WrongTestFiles`: `read` calls `r.read`. `is_report_file(root, path)` records the call `report:same:<root>:<path>` (through `r.f.call`), then gives `Err(fail(WRONG_TEST_FILE, DENIED))` when `denied` contains `path`, else `Ok(same contains path)`.
- `VcsStash`: `stash_entries`, `stash_push` and `stash_restore` call `r`'s. `stash_push_unstaging(message, paths)` records `stash:unstage:<p>` for each `p` in order, then calls `r.stash_push(message)`.

`run_id(&j, &x, &k)` is the fixture's `repairing_packs` with `.with_repairs(k, k.r, k, k.r)` and no packs: `run_with_fixes("/work/project", …)` with the same arguments. Step 0's sub-cases run on fresh fakes: `resumed_pr(false)`, rows `w2rows(false)` (`set_rows`), `FixFake::new(&f)`, `RepairFake::empty(&f)` with `r.reads` set to the one read the sub-case names, and `f.dirty = queue(vec![paths(&[<the sub-case's dirty paths>])])` (`queue(vec![vec![]])` for none), as the locked `repair_report_case.rs` criterion 1 sets them. In each step-0 sub-case: no `pr`, `run` or `stash:` call, and no row written.

1. A path the identity says is the report is read before item 013's rules.
   - (a) Dirty `[FB05]`, `same = [FB05]`, the read gives `NOTREG`: exactly `R2U`.
   - (b) Dirty `[orq-wrong-te\u{FB06}.json/x]`, `same` = that path, the read gives `NOTREG`: exactly `R2U`.
   - (c) Rule (d2)'s facts: `f.dirty = queue(vec![vec![]])`, `f.committed = queue(vec![paths(&[LOCK, TEST, FB06])])`, `f.head_paths = paths(&[GREEN_PATH])`, `same = [FB06]`, the read gives `Ok(Some(rep()))`: exactly `R2R`.
   - In each: exactly one `report:read:/work/project` call, and at least one `report:same:/work/project:<the same path>` call.
2. (boundary of 1) The identity, not a name table, decides.
   - (a) Dirty `[FB05]`, `same = []`, the read gives `NOTREG`: exactly `rule_b(FB05)`, and no `report:read` call. A GREEN that adds the ligatures to the name rule fails here.
   - (b) Dirty `[FB05]`, `same = [FB05]`, the read gives `Ok(None)` (the file went away): exactly `rule_b(FB05)`, after exactly one `report:read:/work/project` call.
3. An identity error lets the read decide.
   - (a) Dirty `[x.json]`, `denied = [x.json]`, the read gives `NOTREG`: exactly `R2U`, after exactly one `report:read:/work/project` call.
   - (b) Dirty `[x.json]`, `denied = [x.json]`, the read gives `Ok(None)`: exactly `rule_b("x.json")`, after exactly one `report:read:/work/project` call.

The repair's sub-cases run as the locked `repair_report_case.rs` criterion 3: `f = reporting()`, `f.dirty.borrow_mut()[5] = paths(&[TEST, <path>])`, `JournalFake::new(&f)`, `FixFake::new(&f)`, `RepairFake::reporting(&f)`, then `IdFake` and `run_id`.

4. A repair RED that leaves a path the identity says is the report. `<path>` = `FB06`, `same = [FB06]`, `denied = []`: `refusal(result, "the repair left no redo commit of lock <LOCK> on <B>", "the repair left <FB06>; a repair rewrites only <LOCK> and the tests", &rn(1, KEPT))`. `no_after(&f, 2, &["redo", "stage_all", "commit:test: repair the RED for item 002"])`. `last_end(&j, Phase::Red, 2, AttemptResult::Refused)`. Exactly one `report:same:/work/project:<FB06>` call.
5. (boundary of 4, a control) `same = []`, `denied = []`. The run with `<path>` = `FB06` has exactly one `redo` and one `commit:test: repair the RED for item 002`, and its result equals (`same_result`) the result of the same run with `<path>` = `docs/other.json`, computed in the same test on fresh fakes.
6. An identity error stops the repair. `<path>` = `x.json`, `same = []`, `denied = [x.json]`: `refusal(result, "orq-wrong-test.json failed during the wrong-test repair", DENIED, &rn(1, KEPT))`. `no_after(&f, 2, &["redo", "stage_all", "commit:test: repair the RED for item 002"])`. `last_end(&j, Phase::Red, 2, AttemptResult::Refused)`. Exactly one `report:same:/work/project:x.json` call, and it comes after a `report:same:/work/project:crates/x/tests/a.rs` call.
7. (a control) The default body. A struct that implements only `WrongTestFiles::read` (giving `Ok(None)`) gives `Ok(false)` from `is_report_file(Path::new("/work/project"), WRONG_TEST_FILE)` and from `is_report_file(Path::new("/work/project"), FB05)`.
8. The set-aside unstages each spelling the identity found before the move, and each path it could not compare. `f = reporting()`, `f.dirty.borrow_mut()[3] = paths(&[FB05, GREEN_PATH, FB06])` (the GREEN's step-9 listing), `RepairFake::reporting(&f)`, then `IdFake` and `run_id`, each run on fresh fakes.
   - (matches) `same = [FB05, FB06]`, `denied = []`: the calls that start with `stash:unstage:` are exactly `stash:unstage:<FB05>`, then `stash:unstage:<FB06>`. The call right after `stash:unstage:<FB06>` is `stash:push:<MSG>`. The first `report:same:/work/project:<FB05>` call comes before the call `report:keep:/work/project:/work/project/.git:002:1`.
   - (boundary) `same = []`, `denied = []`: no call starts with `stash:unstage:`, and `stash:push:<MSG>` is called once. Its result equals (`same_result`) the result of the matches run.
   - (error) `same = [FB05, FB06]`, `denied = [GREEN_PATH]`: the calls that start with `stash:unstage:` are exactly `stash:unstage:<FB05>`, `stash:unstage:<GREEN_PATH>`, `stash:unstage:<FB06>`, in that order, and the call right after the last is `stash:push:<MSG>`. Its result equals (`same_result`) the result of the matches run: an identity error in the set-aside is unstaged, not refused (choice 4).

### In `orq-adapter-item-files` (`crates/orq-adapter-item-files/tests/wrong_test_identity.rs`)

Each case makes its own folder under `env!("CARGO_TARGET_TMPDIR")`, named with `item043-`, the case, the pid and a static `AtomicUsize` counter, and canonicalized. A guard's `Drop` sets its mode back to `0o755` and removes it, so a failing assertion leaves no folder. `f = ItemFiles::new(&<root>)`.

9. The report and every name of the same file are the report. `<root>/orq-wrong-test.json` holds `BODY`, and `alias.json` is a hard link to it (`fs::hard_link`): `is_report_file(&<root>, "orq-wrong-test.json")` and `is_report_file(&<root>, "alias.json")` give `Ok(true)`. Then the file is removed, `orq-wrong-test.json` is made a directory holding `x`, and `is_report_file(&<root>, "orq-wrong-test.json/x")` gives `Ok(true)`.
10. The identity agrees with the read for every spelling. For each `<name>` in `FB05`, `FB06`, `orq-wrong-te\u{17F}t.json`, `Orq-Wrong-Test.json`, `ORQ-WRONG-TEST.JSON`, in a fresh folder: `BODY` is written under `<name>` only. `found` = `f.read(&<root>)` matches `Ok(Some(_))`. `is_report_file(&<root>, <name>)` gives `Ok(found)`. On this Mac's APFS, `found` is true for all five; on a case-sensitive file system, false.
11. (boundary, a control) Other files, links, nested names and missing files are not the report.
    - With no report: `other.json` (holding `BODY`) gives `Ok(false)`, and `orq-wrong-test.json` gives `Ok(false)`.
    - Then with `<root>/orq-wrong-test.json` holding `BODY`, a symbolic link `link.json` to `orq-wrong-test.json`, and `docs/alias.json` a hard link to the report: `other.json`, `link.json`, `docs/alias.json` and `gone.json` (no such file) each give `Ok(false)`.
12. An unreadable root is an error. `<root>/orq-wrong-test.json` and `<root>/x.json` hold `BODY`. `<root>` is set to mode `0o600`. As setup, the test checks that `fs::symlink_metadata(<root>/orq-wrong-test.json)` fails with `ErrorKind::PermissionDenied`, and otherwise sets the mode back and panics with `criterion 12 needs a user whose lstat is refused (not root)`. Then `is_report_file(&<root>, "x.json")` is called, and the mode is set back to `0o755` before any assertion. The result is `Err(ToolError::Failed { what, detail })` with `what` = `orq-wrong-test.json` and `detail` starting with `orq-wrong-test.json cannot be compared with x.json: ` (the rest is the OS's text).

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/git_stash_report_spelling.rs`)

The file uses the locked `fixtures/run_support.rs` (`#[allow(dead_code)] #[path = "fixtures/run_support.rs"] mod support;`) and builds `GitCli` as the locked `git_stash_report_case.rs` does (`GitCli::new(&c.project).with_environment(..)` with `LC_ALL=C`, the test's `PATH`, `HOME` = `c.home`). Status and stash listings are read with `git -c core.quotepath=false …` through `Case::git`, which trims trailing newlines, so non-ASCII names print as they are.

13. A listed spelling of the report never rides the stash.
    - `Case::new("043-stash-spelling")`, `c.baseline()`, then `c.write("a.txt", "changed\n")`, `c.write("orq-*.json", "{}")`, `c.write("orq-a.json", "{}")`, `c.write(FB05, BODY)`, `git add -A`, and `fs::rename(c.project.join(FB05), c.root.join("kept.json"))`. The test writes and moves the file under `FB05` only, so it runs alike on a case-sensitive file system. `git status --porcelain` holds the line `AD <FB05>`. `git.stash_push_unstaging(MSG, &[FB05.to_owned()])` gives `Ok(())`. `git status --porcelain` prints nothing. `git stash show --include-untracked --name-only stash@{0}` prints exactly `a.txt\norq-*.json\norq-a.json`. Then `git.stash_restore(<id of stash@{0}>)` gives `Ok(())`, `FB05` does not exist in the project, `git status --porcelain` is exactly ` M a.txt\nA  orq-*.json\nA  orq-a.json`, and `git stash list` prints nothing.
    - (boundary: `literal`, and only the given paths) A fresh `Case::new("043-stash-literal")`, `c.baseline()`, `c.write("orq-a.json", "{}")`, `c.write(FB05, "{}")`, `git add -A`, and `FB05` moved out as above. `git.stash_push_unstaging(MSG, &["orq-*.json".to_owned()])` gives `Ok(())`, and `git stash show --include-untracked --name-only stash@{0}` lists exactly `orq-a.json` and `FB05`. A glob pathspec would also have unstaged `FB05`.
14. (a control) The default body. A `VcsStash` that implements only the three required methods, recording `push:<message>` in its `stash_push`: `stash_push_unstaging(MSG, &[FB05.to_owned()])` gives `Ok(())`, and the record is exactly `[push:<MSG>]`.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 7):
- `repair_report_dir.rs`, `repair_report_case.rs`, `repair_redo_commit.rs`, `repair_closed_lock.rs`, `repair_resume*.rs`, `repair_pack*.rs`, `run_repair.rs`, `interrupted_repair.rs` (core): their fakes do not override `is_report_file` or `stash_push_unstaging`. The defaults give `Ok(false)` and `stash_push`, which records `stash:push:<message>` as today. No new port call reaches the fakes' logs or queues.
- `run_repair*.rs` (CLI): end to end with the real `ItemFiles` and `GitCli`. The identity also matches `orq-wrong-test.json` itself, which the name rule already matched, and `GitCli` resets it twice, harmlessly.
- `git_stash.rs`, `git_stash_staged.rs`, `git_stash_report_case.rs`: `stash_push` runs today's two commands.
- `wrong_test_file.rs`, `wrong_test_kept.rs`: `read` and `read_kept` are unchanged.
- `orq-arch`'s blueprint case: no crate or dependency is added.
- `item_areas.rs` (item 023 criterion 10) loads this file: its `Area:` line names four areas and its `Fixes release:` line a valid tag.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 2 is criterion 1's (a): a name the identity rejects is not read, however it looks; (b): a match whose read finds nothing;
- criterion 3 is the error rule of step 0, both ways;
- criterion 5 is criterion 4's, and criterion 6 is the stray check's error rule;
- criterion 8's `same = []` sub-case is its own boundary, and its error sub-case is the set-aside's error rule (open decision (b));
- criterion 11 is criteria 9 and 10's; criterion 12 is the error rule;
- criterion 13's second part is its own boundary;
- criteria 7 and 14 pin the default bodies that keep every locked fake unchanged.

## Expected size

14 new test cases (test functions), one per criterion: criteria 1 to 8 in `orq-core`, 9 to 12 in `orq-adapter-item-files`, 13 and 14 in `orq-adapter-git`. A criterion's sub-cases run in its one function, each on fresh fakes or a fresh folder. 14 of the cap of 24. No locked case is edited.

Product lines (non-test code), predicted, per criterion:
- criteria 7 and 14: the two default methods with their comments, about 16 lines (the RED's stubs);
- criteria 1 to 3: step 0's closure, about 12 lines;
- criteria 4 to 6: the stray loop, about 18 lines;
- criteria 9 to 12: `ItemFiles::is_report_file`, about 25 lines;
- criterion 13: `GitCli::stash_push_unstaging` and `stash_push` delegating, about 22 lines;
- criterion 8: the listing before `keep_report`, the error kept as a match, the call in step 1, and `ReportAt` carrying step 9's paths, about 15 lines.

About 108 product lines in all (the prototype changed about 100, fact 7), far under the 1,000-line split rule. If this slice must shrink, criteria 8, 13 and 14 (the set-aside) go first: that path already fails closed at W13 (fact 4). The others stay.
