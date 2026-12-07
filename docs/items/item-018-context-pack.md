# Item 018: `orq run --pack` gives each session a context pack and records its version (0.1 Pilot)

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.1 items (2026-12-06). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: a pack is the session's prompt. orq builds it in a fixed order and keeps a copy, named by its version, in the item's folder `<common dir>/orq/items/<id>/packs/`. Large files (the item file, the lock, the CI log, test files) go by path, never in the pack.
- choice 2: the pack is opt-in. `orq run <project> <item> --pack` turns it on, also with `--worktree`. Without the flag, every prompt, line and journal row stays as today. The usage line does not change. A later item makes the pack the default and changes the locked cases listed in fact 14.
- choice 3: the pack holds AGENTS.md's text, `architecture/blueprint.toml`'s text and the phase brief first, then the item (id, title, path, frozen interface), then this attempt's part. The discovery card and the spec are sections of the item file, which goes by path. Review packs are Shipcraft's, not orq's.
- choice 4: one role line comes before the project's rules, although spec-03 and ADR-007 put the rules first. `AgentCli` refuses a prompt that starts with `-`, and agents and test fakes tell the session by its first line. So packs of one phase share a prefix; packs of two phases share none.
- choice 5: the pack version is the first 12 hex digits of the SHA-256 of the pack's text. orq-core implements SHA-256 itself: no new dependency.
- choice 6: a guide's version is the same hash of the file's bytes. The start row gains a key `guides`, only on rows that have a pack. Rows stay `v` 1. A missing guide has no entry; the pack's text says it is missing.
- choice 7: the only environment the pack names is the variables a `.env` file in the checkout sets: their names, never their values. The process environment is not listed. orq reads only regular files inside the checkout (no symbolic link), and its `.env` reader stops at the first line it cannot read as a name.
- choice 8: "the existing tests of the area" (spec-03) are not computed in this item. The RED finds them from the item file, as red.md says.
- choice 9: the RED pack of a wrong-test repair (a later item) has its report part: `Pack::with_green_report`. This covers the report half of spec-03's repair criterion. No pack has an input for a GREEN diff or file, but a report that quotes code carries it; that half is the repair item's (Limits).
- choice 10: with packs, a fix round's start row comes after the pack, because the row holds the version. A pack over 120,000 bytes, or with a NUL byte, is refused before it is kept and before any row. A pack error's Next line says to run the same command again without --pack: a fix to a tracked file on the item's branch would stop the resume (item 013's rules b, c, d2 and f).
- choice 11: additive only: new types, the ports `PackFiles` and `PackStore`, `FixPorts::with_packs` and `AttemptStart::with_guides`. No locked test changes.
The file is `docs/items/item-018-context-pack.md`, so the branch is `item/018-context-pack`.

From the spec "context pack per phase (0.1)" (spec-03), the roadmap's idea "Context pack per phase", ADR-003, ADR-004 and ADR-007, item 012 (choices 2, 7 and 10: the pack key and new keys), item 015 (choice 5: the CI log goes by path; choice 7: the fix prompt) and item 017 (choice 8: records an item keeps belong under the common dir). Items 001 to 017 are on main (6bd71b6). This item branches from there.

Today every session gets item 006's `PhasePrompt`, item 010's `MechanicalPrompt` or item 015's `FixPrompt`: the brief, the item's path and its frozen interface. Every start row says `"pack":"none"`. This item adds a pack: one text per session, in a fixed order, with a role line and the project's rules first and the attempt's details last, so two sessions of the same phase share a long identical prefix. orq keeps each pack in the item's folder and writes its version, and the version of each guide it used, in the start row.

## Discovery card

- Problem:
  - A session gets only the brief, the item path and the interface. The project's rules and its blueprint reach it only when the agent loads them itself (Claude Code reads CLAUDE.md, Codex reads AGENTS.md), so what a session knew is not recorded.
  - No row says which brief or rules a session used. When Shipcraft rewrites a brief, or a person edits AGENTS.md, nothing shows which attempts ran with the old text.
  - The attempt's details (the head, the round, the RED commit) sit in the middle of today's fix prompt, so two fix sessions of one item share only one line of prefix.
- Success signal: in a temporary git repository with fake `shipcraft`, `claude` and `gh`, `orq run <P> 901 --pack` on a mechanical item:
  - prints `orq: pack <v> for mechanical: <P>/.git/orq/items/901/packs/<v>.txt` right after `orq: green started: claude`;
  - the fake claude's prompt is exactly that file's bytes, and `<v>` is the first 12 hex digits of their SHA-256;
  - the prompt starts with the MECHANICAL role line, then AGENTS.md's text, and names the variable of the ignored `.env` (`DB_PASSWORD`) but not its value;
  - the journal's start row says `"pack":"<v>"` and `"guides":{"AGENTS.md":"b063d404f141"}`.
- Out of this item:
  - making the pack the default (choice 2);
  - running the wrong-test repair (`shipcraft red --redo`); only its pack exists (choice 9);
  - review packs (choice 3);
  - copying the spec, the lock, the CI log or the review notes into the item folder, and the item's diary (Limits);
  - finding the tests of the area (choice 8);
  - the repair's other inputs (the wrong test, `shipcraft red --redo`) and keeping GREEN code out of the GREEN's report (choice 9);
  - passing the prompt on stdin instead of as an argument (Limits).
- Process:
  - This item is delivered by `orq run` (the flag does not exist before the GREEN). The RED session writes the five new test files and the stubs. It may stop without committing: orq then runs `shipcraft red` and commits `test: RED for item 018` (item 006, steps 16 and 17). If the RED does commit, the commit must hold the tests, the stubs and the lock together.
  - No new crate and no new dependency. `Cargo.lock` and `architecture/blueprint.toml` do not change.
  - The first run with `--pack` on this repository is the dogfood run after the merge (Limits).

## Measured for this item

Checked on 2026-12-06 on macOS 27.2.1 with git 2.54.0 (Apple Git-157) and shipcraft 2.97.0. Facts 4 and 5 ran in a throwaway repository with no remote, made with `git init` and `shipcraft init --lang other --command 'true {junit}' --glob 'tests/**'` under the session's scratch folder, deleted afterwards. Nothing ran in the real checkout. No real agent and no real `gh` ran. The code facts were read at 6bd71b6.

1. Sizes in this checkout, in bytes: `AGENTS.md` 8900, `CLAUDE.md` 81 (`@AGENTS.md` between Shipcraft's markers), `architecture/blueprint.toml` 1102, `.shipcraft/briefs/red.md` 1170, `green.md` 889. Item files 951 to 116353 (item 015). The Frozen interface sections are 0 to 14960 bytes (item 012). So a pack with AGENTS.md, the blueprint, a brief and the largest interface is about 27 KB. A pack that also held item 015's file would be about 143 KB.
2. Argument size on macOS: `getconf ARG_MAX` is 1048576. A single argument of 1,000,000 bytes reached `/bin/sh` whole. One of 1,048,576 bytes failed with errno 7 (`Argument list too long`). Linux limits one argument to 131,072 bytes (`MAX_ARG_STRLEN`, 32 pages of 4 KiB), by its documentation; that was not measured here (no Linux machine).
3. `AgentCli` (read):
   - The prompt is the session's last argument (item 004, item 015 fact 13).
   - A prompt that is empty, starts with `-` or holds no whitespace is refused before the start. So a pack must not start with a `-----` line.
   - A spawn error other than "not found" is `Failed { what: <agent>, detail: "cannot start <program>: <error>" }`. An argument list too long ends there.
   - The session gets orq's whole environment minus `SHIPCRAFT_*`. Variable values reach the session's environment, never its prompt.
4. Shipcraft 2.97.0 and its guides:
   - `shipcraft init` writes the briefs with a last line `<!-- written by shipcraft 2.97.0 -->`. This checkout's briefs say `2.95.0`.
   - It writes AGENTS.md's block between `<!-- shipcraft -->` markers, with no version number. This checkout's `AGENTS.md` is byte for byte the file `shipcraft init` 2.97.0 wrote in the throwaway repository.
   - `shipcraft status` prints `AGENTS.md block: current`. After a one-character edit it printed `AGENTS.md block: differs from this version's; init keeps it, compare it with docs/spec.md by hand`. Its binary also holds `from an earlier version; run shipcraft init to update it`.
   - With `red.md`'s last line changed to `2.95.0`, `shipcraft status` printed exactly the same lines. Status says nothing about briefs.
   - The only "guide" in Shipcraft 2.97.0 is the review's `[review] guide = <path>` key (read from the binary's strings). It is the reviewer's, run by `shipcraft pr`.
   - So no Shipcraft version covers a hand-edited brief or AGENTS.md. A hash of the file's bytes does.
5. SHA-256 (`shasum -a 256`), first 12 hex digits: empty input `e3b0c44298fc`; `abc` `ba7816bf8f01`; `abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq` (56 bytes) `248d6a61d206`; 55 `a`s `9f4390f8d30c`; 64 `a`s `ffe054fe7ae0`; 1,000,000 `a`s `cdc76e5c9914`; `# rules` and a newline `b063d404f141`. This checkout: `AGENTS.md` `c760600c8920`, `architecture/blueprint.toml` `06912abf7aa4`, `red.md` `7e0a553c7d80`, `green.md` `620a1b74df7b`.
6. The lock (`.shipcraft/locks/fbcf08c8865c.json`, format 5) lists 95 files with their hashes: every protected file of the project, not only the RED's tests. orq reads locks only through Shipcraft's command line (ADR-003).
7. `.gitignore` here ignores `.env` and `.env.*`. This checkout has no `.env`. A worktree holds only tracked files (item 017), so an ignored `.env` of the project is not in `W`.
8. `PhasePrompt::with_env_names` exists, but nothing in `src` calls it. So today's names line always says `none`.
9. The prompts' first lines: `PhasePrompt` `You are the <PHASE> session. Follow the phase brief below, for the item after it.`; `MechanicalPrompt` `You are the MECHANICAL session. Make the change …`; `FixPrompt` `You are the FIX session, with the GREEN role. Fix what <CI|the review> reported at <head> …: <reason> round <r> of <cap>.`, then the brief. So two fix prompts of one item differ from their first line.
10. The order at each session (read): RED, GREEN and the mechanical session build the prompt, then append the start row, then run. A fix round appends the start row first (`begin`), then builds the prompt.
11. Ports (read): `RunPorts`, `GreenPorts`, `JournalPorts` and `ResumePorts` say "never grows". `FixPorts` says "never gains a required argument". `WorktreePorts` builds no inner port: orq-cli's `ItemCheckout` builds `FixPorts` on the checkout it runs.
12. The journal adapter (read) writes `reason` and `head` only on fix rows, and reads a row with an extra key as the row without it (item 012 choice 7). Locked journal cases compare whole parsed rows.
13. `ItemFiles` reads a line starting `Lane:` as the lane, and the section `## Frozen interface` up to the next `## ` heading as the interface.
14. Locked cases that pin today's prompts and rows (read):
    - The session prompt equals `PhasePrompt` in `crates/orq-core/tests/run_red.rs` line 291 and `run_green.rs` 383 and 390; `MechanicalPrompt` in `run_item.rs` 484; `FixPrompt` in `run_with_fixes.rs` 1182 and 1701.
    - Start rows are built with `"none"`, as expected rows or as rows seeded into the fake journal, in `run_journaled.rs` 624 and 662, `run_resumable.rs` 624, 662, 914, 1109 and 1202, `run_with_fixes.rs` 623, 661 and 954, `replay_same_head.rs` 623, 661 and 954 and `fixtures/resume_contract.rs` 155. The expected ones would break with a pack by default; the seeded ones would not.
    - Type and adapter cases build `"none"` rows directly and would not break with a pack by default: `fix_types.rs` 36, `journal_types.rs` 67, 70 and 107, `journal_files.rs` 100 and `journal_fix.rs` 101 (the adapter writes whatever pack it is given). `run_fix.rs` 1006 to 1050 check fix-prompt lines that the pack keeps.
    - The binary's rows say `"pack":"none"` in `crates/orq-cli/tests/run_journal.rs` 725, `run_fix.rs` 982, `run_resume.rs` 741 and `run_worktree.rs` 433.
    - The binary's fakes match the prompt: `*'You are the GREEN session.'*` and `*'You are the MECHANICAL session.'*` anywhere in the arguments, and `'You are the FIX session'*` at the start of the last one (`run_fix.rs` 783). `run_fix.rs` 1054 asserts the fix prompt does not contain `SECRET_TOKEN` (the CI log holds it, item 015 fact 5).
    - `run_red.rs` 227 pins the usage line.
    - Item 012's Limits expected this item to change the `"none"` rows. With choice 2, none of these cases changes. A pack by default would break the prompt checks, the binary's row checks and the expected core rows; the fakes (choice 3 keeps their role lines) and the usage line would pass.
15. `run_worktree.rs` and `run_journal.rs` assert that the case's `tmp` folder is empty after a run. So the pack store writes no temporary file in `TMPDIR`.
16. An earlier draft of this file, saved as `docs/items/item-018-context-pack.md` in a scratch folder and loaded through `ItemFiles::load("018")` (a scratch build against 6bd71b6's `orq-core` and `orq-adapter-item-files`), gave id `018`, lane `Behavior`, that path, and a frozen interface that starts with this file's Frozen interface section. The section grew since; the sizes were not measured again.
17. orq-cli's `follow` (read) keeps state only for lines that start `orq: branch `, `orq: resuming item `, `orq: shipcraft pr started: `, `orq: fix started: `, `orq: fix committed at `, `orq: pr #` and `orq: worktree `. A line `orq: pack …` matches none.
18. Measured by a reviewer of this draft on 2026-12-06, in a scratch folder: a tracked symbolic link `AGENTS.md -> <a file outside the repository>` is checked out as a link by `git clone`, and reading it returns the outside file's text. Opening a FIFO for reading blocks (still blocked after 2 s).
19. Read by the same reviewer from the binaries: codex 0.171.0 reads the instructions from stdin when none is given as an argument (or with `-`), and claude 2.1.332 takes `--print` input from stdin or a prompt argument. `AgentCli` gives the session `Stdio::null()` as stdin today.
20. A fix session's spawn error is written as a `failed` end row (`close`), and item 015's `ended_at` then refuses every later fix session at that head. So a prompt that cannot start a session must be refused before the fix start row.
21. This repository's `AGENTS.md` (Shipcraft's block) contains the sentences `You are the RED session. Follow .shipcraft/briefs/red.md…` and `You are the GREEN session. Follow .shipcraft/briefs/green.md…`, and the briefs contain `You are the RED session:` and `You are the GREEN session:`. So every pack built here holds those strings, whatever its phase.
22. A `.env` reader that treats a quoted value as closed when its quote occurs again on the line misreads `JSON="{\"a\": 1,` (the `\"` does not close it in dotenv): the value's next line, such as `c2tfbGl2ZV9zZWNyZXQ=`, is then read as an assignment and its text as a name (a reviewer's simulation of the earlier draft's rule). A prototype of the rule under Behavior gave the list of criterion 16 for its file.

## Choices

1. A pack is the session's prompt: one text, built by orq-core from parts, in a fixed order. orq also keeps a copy at `<common dir>/orq/items/<id>/packs/<version>.txt`. That folder is the item folder of spec-03 and ADR-007 in 0.1. Reasons:
   - The provider's prompt cache works on the request's prefix. The agent's own system prompt and loaded files come first, then the prompt. Text the prompt only points to is read later by tool calls, after the prefix, and is not shared between sessions. So the stable parts must be in the prompt itself. The gain is limited: provider caches expire after minutes (by their documentation, not measured), so only sessions that start close together share it, and the RED (codex) and the GREEN (claude) use different providers. How each agent places its cache breakpoints was not measured: no real agent ran.
   - The text is testable: spec-03's criteria are about what a pack contains.
   - The copy lets a person and a later report read exactly what a session got, by the version in its row (`shasum -a 256` of the file gives its name).
   - The common dir is shared by every worktree and survives the worktree's removal (item 017 choice 8). It is outside the working tree, so it never reaches a commit.
   - What goes by path, not by text: the item file (up to 116 KB, fact 1), the lock (fact 6), the CI log (item 015 choice 5: it holds test output and secrets) and test files. With them the pack would pass Linux's 131,072-byte argument limit (fact 2). The session reads them in its checkout.

   Rejected: files in a pack folder that the prompt points to (no cache reuse, and spec-03's criteria could not be checked on the prompt); copying the spec, the lock, the CI log and the review notes into the item folder (not needed by any criterion; Limits).
2. Opt-in, by the flag `--pack`. Reasons:
   - A pack by default breaks the six prompt checks and the binary's four row checks of fact 14, and the core's expected `"none"` rows. A later item can change them in one RED, with this item's dogfood runs as evidence.
   - A switch by environment variable would leak into the locked tests (item 017 fact 16).
   - The flag is read like `--dry-run` and `--worktree`. The usage line stays, because `run_red.rs` pins it.
   - In the core, the pack is an optional builder, `FixPorts::with_packs`. `FixPorts` may gain optional parts, and the other ports structs may not grow (fact 11). So `run_with_fixes` keeps its signature, and without the builder it runs exactly as today.
3. What each pack holds, in this order (Behavior gives the exact text):
   - all kinds: a role line; AGENTS.md (the project's rules); `architecture/blueprint.toml` (the blueprint); the brief; the item's id, title and file path; the frozen interface; a boundary line; then this attempt's part, ending with the environment names and the closing line;
   - RED: brief `red.md`. In a repair (a later item), the GREEN's report in the attempt part;
   - GREEN: brief `green.md`. The attempt part names the RED commit and the open lock;
   - mechanical: no brief and no interface, as item 010. The attempt part has item 010's three rules;
   - fix: brief `green.md` on the behavior lane only, as item 015. The attempt part has item 015's first line, the evidence lines and the six rules. So a fix gets what the GREEN got, plus the failing log's path or the Blocking notes (spec-03).
   - Review: `shipcraft pr` runs the review and writes the reviewer's brief (with its `[review] spec` and `guide` keys, fact 4). orq starts no review session, so it builds no review pack.

   Reasons:
   - AGENTS.md goes in as text, although both agents may load it themselves. Claude Code reads CLAUDE.md (here a one-line `@AGENTS.md`, fact 1) and, as far as this session knows, not AGENTS.md itself (not measured), so a project without CLAUDE.md would give a Claude session no rules. The text makes the session's rules the same for every agent, and recorded. It costs about 9 KB per session, in the cached prefix.
   - orq reads `architecture/blueprint.toml`, this repository's convention (ADR-004). Another project gets the missing line until a later item reads the path from configuration.
   - The discovery card and the spec, which spec-03 lists for RED and GREEN, are sections of the item file. The item file goes by path (`Item file: <path>`), as today; only the frozen interface is copied in.
   - The interface stays in the pack, as in today's prompts (at most 15 KB here, fact 1).
   - The GREEN pack names the lock's path and the RED commit, not the lock's files: the lock lists every protected file (fact 6), and orq does not parse it (ADR-003). `git show --stat <RED commit>` gives the RED's files.
4. The prefix. Every pack's text has a boundary line, `===== end of the stable part of this pack; this attempt's part follows =====`. `Pack::prefix()` is the text up to and including that line and its newline. Everything that changes between attempts of one item (the RED commit, the lock, the head, the round, the evidence, the report, the environment names) is after it. So "two packs of the same phase for the same item share an identical prefix" (spec-03) is: equal `prefix()`. Packs of the same phase for two items share everything up to the item's line. `prefix()` is the stable part as built, never found by searching the text: AGENTS.md, the blueprint or an interface may contain the boundary line itself (the next items will quote it).

   The role line comes first, before the project's rules, although spec-03 and ADR-007 say "project rules, blueprint and the phase brief first", and item 005 choice 1 put the phase line first. Reasons:
   - the prompt cannot start with the rules' block line `----- AGENTS.md -----`: `AgentCli` refuses a prompt that starts with `-` (fact 3);
   - the first line tells the agent, and the test fakes, which session this is. AGENTS.md here holds the RED and GREEN role sentences (fact 21), so a fake can only tell the phase by the first line. The locked `run_fix.rs` 783 matches `You are the FIX session` at the start of the prompt;
   - the cost: GREEN, fix and mechanical packs (all claude) do not share AGENTS.md and the blueprint as a prefix. With caches that expire in minutes (choice 1), sessions of two phases rarely start close enough together to share it.

   Rejected: one fixed header line for every kind with the role line after the blueprint (it would break `run_fix.rs` 783 once packs are the default, and the fakes could not tell the phase).
5. The version. `PackVersion::of(bytes)` is the first 12 lowercase hex digits of the SHA-256 of `bytes`. The pack's version is that of its text's UTF-8 bytes. Reasons:
   - SHA-256 is what Shipcraft's locks use (fact 6), and a person can check it with `shasum -a 256` (fact 5).
   - orq-core takes no crates.io dependency (blueprint). SHA-256 is about 80 lines of safe Rust, with the test vectors of fact 5.
   - 12 digits is the length of Shipcraft's lock names. It can never equal `none`, so a row with a pack is always told apart from a row without one (item 012 choice 10).

   Rejected: a non-cryptographic hash (no tool to check it by hand); a hash in an adapter with a new dependency.
6. Guide versions. A guide is a file whose text a pack embeds: `AGENTS.md`, `architecture/blueprint.toml` and the brief (`.shipcraft/briefs/red.md` or `green.md`). Its version is `PackVersion::of` the text the port returned, before any trimming: the file's bytes. The start row gains the key `guides`, an object from each guide's path to its version, only when the row has a pack. Reasons:
   - Shipcraft gives no version for a brief or for AGENTS.md that a hand edit changes (fact 4). The brief's last line names the Shipcraft version that wrote it, so its hash changes when Shipcraft rewrites it.
   - orq does not parse the brief's last line (ADR-003: the core reads no tool text).
   - A new key keeps `v` 1 (item 012 choice 2). Rows without a pack keep their exact keys, so the locked journal cases pass (fact 12).
   - A missing guide has no entry in `guides`. Only the pack's text says it is missing (`No AGENTS.md in the checkout.`), and the pack is kept under its version.
7. Secrets. The pack never holds a value that orq did not choose to embed:
   - The core reads the files it embeds only through `PackFiles::text`: `AGENTS.md`, `architecture/blueprint.toml` and the session's brief (so a brief that is a symbolic link is refused like the others). The interface comes from the item file.
   - The adapter reads only a regular file whose canonical path is inside the canonical checkout. A symbolic link (even a dangling one), a folder, a FIFO or a device is refused before anything is read. Without this, a tracked `AGENTS.md -> ~/.aws/credentials` would put that file into the prompt, `ps` and the kept pack (fact 18), and a FIFO would hang the run.
   - Environment variables are named, never valued. `PackFiles::env_names` returns only the names a `.env` file in the checkout's top folder sets. Values never leave the adapter. The reader follows dotenv's quotes (`\"` does not close a double-quoted value) and stops at the first line it cannot read as a comment or an assignment, so a misread gives fewer names, never a piece of a value (fact 22).
   - The CI log goes by path (item 015 choice 5). The review comment is embedded, as item 015 does.
   - "A project with environment variables" (spec-03) is read as a project with a `.env`. The process environment is not listed. It holds the person's shell variables, not the project's, and it already reaches the session (fact 3).
8. The tests of the area. orq cannot tell which tests cover a behavior without parsing the item or the code. The RED pack embeds the frozen interface (which names the test files in this project's items), and red.md says to read the existing tests first. A later item may add an item-file section for them.
9. The repair's pack. `Pack::with_green_report(report)` adds the GREEN's report to a RED pack's attempt part, filtered like item 015's review comment. A pack has no input for a diff or a file of the GREEN. This covers the report half of spec-03's criterion "contains the GREEN report and none of the GREEN code". The other half is the repair item's:
   - a report that quotes code carries that code, and a filter for it (for example of fenced blocks) would be a guess;
   - the rules and the blueprint are read from the checkout, so the repair item builds the RED pack only after the GREEN's work is set aside (AGENTS.md's `git stash push --include-untracked`);
   - the repair item adds what the repair RED also needs (the wrong test, `shipcraft red --redo`), after the report block.
   Rejected: dropping `with_green_report` until the repair item (it would leave spec-03's repair criterion with nothing in 0.1); a fence filter (false assurance).
10. Where orq builds the pack: right after the session's `started` line and before its start row, at every session of `run_with_fixes` (RED, GREEN, mechanical, fix). A fix round today appends its start row before it builds the prompt (fact 10). With packs, the row comes after the pack, because the row holds the version. Then:
    - A port error while reading or keeping the pack is refused with no row, no `orq: pack` line and no session. Its Next line says to run the same command again without --pack: a fix to a tracked file on the item's branch would stop the resume (item 013's rules b, c, d2 and f), and the run without packs needs none. Item 006's start-over Next would drop the RED commit for an unreadable AGENTS.md, and item 015's fix Next ends "orq run starts no second fix session at <h>", which is false when no fix row was written.
    - A pack over `PACK_MAX_BYTES` (120,000 bytes, under Linux's 131,072, fact 2) or holding a NUL byte cannot pass as an argument. orq refuses it before `keep` and before any row. Without this, the spawn error comes after the start row, and in a fix round it burns the head (fact 20).
    - A resume builds a new pack from the files of that moment, so attempts of one item may have different versions and guides. orq never compares them (no code reads `pack` back), so a version change never refuses a resume. A journal that mixes `"pack":"none"` rows and versioned rows is read and resumed as today.
11. Ports, additive only (ADR-003, ADR-004):
    - new pure types in orq-core: `PackKind`, `PackVersion` and `Pack`;
    - a new port `PackFiles` (two methods), implemented by `ItemFiles` (`orq-adapter-item-files`, the adapter that already reads the checkout's files);
    - a new port `PackStore` (one method), implemented by `JournalFiles` (`orq-adapter-journal`, which already writes under `<common dir>/orq/`);
    - an optional builder `FixPorts::with_packs`, `AttemptStart::with_guides` and `guides`, and the constant `PACK_MAX_BYTES`.
    `PhasePrompt`, `MechanicalPrompt` and `FixPrompt` keep their texts. The pack copies their tail lines.

## Behavior

### `Pack` (`orq-core`, pure)

`Pack::new(kind, item, item_path)`, then optional builders. `text()` is these lines, joined by `\n`, with no newline at the end. A "block" of a file `<f>` is three or more lines: `----- <f> -----`, the given text with trailing `\n` and `\r` removed, `----- end of <f> -----`. An empty text (or one of only `\n` and `\r`) gives one empty line between the two marker lines.

The stable part, in order:
1. The role line:
   - `Red`: `You are the RED session. Follow the project's rules, its blueprint and the phase brief below, for the item after them.`
   - `Green`: the same with `GREEN`.
   - `Mechanical`: `You are the MECHANICAL session. Make the change the item file asks for, on AGENTS.md's mechanical lane: no RED, no GREEN and no lock.` (item 010's line).
   - `Fix`: when `with_brief` was called, `You are the FIX session, with the GREEN role. Follow the project's rules, its blueprint and the phase brief below, for the item after them.`; else `You are the FIX session, with the GREEN role. Follow the project's rules and its blueprint below, for the item after them.`
2. An empty line.
3. The block of `AGENTS.md` with `with_rules`'s text, or the line `No AGENTS.md in the checkout.`
4. An empty line.
5. The block of `architecture/blueprint.toml` with `with_blueprint`'s text, or the line `No architecture/blueprint.toml in the checkout.`
6. An empty line.
7. The brief:
   - `Red`: the block of `.shipcraft/briefs/red.md` with `with_brief`'s text, or `No .shipcraft/briefs/red.md in the checkout.`
   - `Green`: the same with `green.md`.
   - `Fix`: the block of `.shipcraft/briefs/green.md` when `with_brief` was called; else `No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock.`
   - `Mechanical`: always that no-brief line; `with_brief` is ignored.
8. An empty line.
9. `Item <id>: <title>`
10. `Item file: <item_path>`
11. An empty line.
12. The interface: for an item on the mechanical lane, `No frozen interface: the mechanical lane changes no behavior.`; else, when the item has a non-empty interface, `----- frozen interface (from the item file: the tests call it, and no phase changes it) -----`, the interface, `----- end of frozen interface -----`; else `No frozen interface in the item file.`
13. An empty line.
14. `===== end of the stable part of this pack; this attempt's part follows =====`

The attempt's part, right after the boundary line:
- `Red`:
  - when `with_green_report` was called: `----- the GREEN's report: a locked test looks wrong; repair it from the item file and this report, never from GREEN code -----`, the report, `----- end of the GREEN's report -----`, then an empty line. The report is filtered as item 015 filters the review comment: every control character but `\n` and `\t` dropped, trailing newlines removed, and past 32,768 bytes cut at the last character boundary at or before that byte, followed by the line `(cut at 32768 bytes)`;
  - the names line (below);
  - `Do this phase only, and start no other session.`
- `Green`:
  - when `with_red(lock, commit)` was called: `Start from the RED commit <commit>; its lock <lock> is open, and the tests it lists are the contract.`, or, with `commit` `None`, `Start from the RED commit at HEAD; its lock <lock> is open, and the tests it lists are the contract.`; then an empty line;
  - the names line;
  - `Do this phase only, and start no other session.`
- `Mechanical`: item 010's three lines, then an empty line, the names line, and `Do this change only, and start no other session.`:
  - `Commit the change on the checked-out branch once the tests it affects pass in one run (AGENTS.md). If you cannot commit (for example in a sandbox that denies writes under .git), leave the change in the working tree and exit; orq commits it.`
  - `Never run shipcraft red and never write under .shipcraft/locks/. If the change turns out to change behavior, undo every edit so the working tree is as you found it, commit nothing, and say why.`
  - `Never push, never run shipcraft pr or shipcraft merge, and open no PR: orq does that after you.`
- `Fix`:
  - when `with_fix(evidence, round, cap)` was called:
    - `Fix what <CI|the review> reported at <head> on the checked-out branch: <ci|review> round <round> of <cap>.` (item 015's first line without its first sentence);
    - when `with_brief` was called: `This is a fix after the lock closed: start from <head> on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say.`;
    - an empty line;
    - the evidence lines, exactly as `FixPrompt::new(item, item_path, evidence, round, cap)` writes them, built by the same code (never by parsing its text):
      - CI: its three lines, from `shipcraft/ci is …` to `Shipcraft's CI log: … (read it there; orq does not copy it)`;
      - review: from `shipcraft/review is …` through `----- end of the review -----` and the line `Fix its Blocking findings only; its notes are not part of this round (AGENTS.md).`, with the comment's own empty lines and any `(cut at 32768 bytes; the whole review is on <url>)` line;
    - an empty line;
  - item 015's six rule lines, exactly as `FixPrompt` writes them (from `A fix changes product code, …` to `Never push, never run shipcraft red, shipcraft pr or shipcraft merge, and open no PR: orq runs shipcraft pr after you.`);
  - an empty line, the names line, and `Do this fix only, and start no other session.`

The names line is `Environment variables (names only): <names>`, where `<names>` follows `PhasePrompt::with_env_names`: each entry cut at its first `=`, empty ones dropped, sorted, each once, joined by `, `; `none` when no name is left.

`with_red` matters only for `Green`, `with_fix` only for `Fix`, `with_green_report` only for `Red`. On other kinds they change nothing.

- `prefix()`: the stable part as built (items 1 to 14), whatever its parts contain, followed by `\n`. It is never found by searching the text. `text()` is `prefix()` followed by the attempt's part.
- `version()`: `PackVersion::of(text().as_bytes())`.
- `guides()`: one `(path, PackVersion::of(<text as given>))` for each of `AGENTS.md` (`with_rules`), `architecture/blueprint.toml` (`with_blueprint`) and the brief's path (`with_brief`, except on `Mechanical`), when given; sorted by path. The text is hashed as given, before the trailing newlines are removed.
- `kind()`: the kind given. `PackKind::name()` is `red`, `green`, `mechanical` or `fix`.

### `run_with_fixes` with packs (`orq-core`)

`FixPorts::new(…).with_packs(files, store)`. Without `with_packs`, `run_with_fixes` is exactly as today. With it, every session the run starts (the RED, the GREEN, the mechanical session and each fix session, fresh or on a resume) gets a pack. Only these steps change, at each session, in this order:

1. The session's `started` progress line, as today (`orq: red started: <role>`, `orq: green started: <role>`, or `orq: fix started: <role> (<reason> round <r> of <cap>) at <head>`).
2. `files.text("AGENTS.md")`, `files.text("architecture/blueprint.toml")`, then, for a session with a brief (RED, GREEN, a fix on the behavior lane), `files.text(<.shipcraft/briefs/red.md or .shipcraft/briefs/green.md>)`, then `files.env_names()`.
3. The pack: `Pack::new(<kind>, <item spec>, <the item file's path, as today's prompt>)`, then:
   - `with_rules` and `with_blueprint` with each text that was `Some`;
   - `with_brief` with the text step 2's brief call returned, when `Some` (RED: `red.md`; GREEN and a fix on the behavior lane: `green.md`). The run's earlier `briefs.brief` read stays only for today's missing-brief refusals. No brief on the mechanical session or on a mechanical fix;
   - GREEN: `with_red(<lock>, <RED commit>)`, the lock and RED commit its start row names;
   - fix: `with_fix(<evidence>, <round>, <cap>)`, the round's evidence, round and cap;
   - `with_env_names(<the names>)`.
   The kind is `Red`, `Green`, `Mechanical` (the mechanical lane's session) or `Fix`.
4. When `pack.text()` is longer than `PACK_MAX_BYTES` bytes, or holds a NUL byte, orq refuses (below), before `keep`. The length is checked first.
5. `store.keep(<common dir>, <item id>, &pack)`. The common dir is the one `run_resumable`'s step 4 read.
6. Progress `orq: pack <version> for <kind name>: <path>`, where `<path>` is what `keep` returned, through item 013's control-character filter.
7. The start row, as today, with `pack` = the version's text and `with_guides(<pack.guides() as text>)`. On a fix round, this is item 015's `begin`, now after the pack.
8. The session, as today, with the prompt `pack.text()`.

The refusals, each three lines, at RED, GREEN, the mechanical session and a fix round alike. Then no `orq: pack` line, no start row and no session; the run releases its lock as after a start-row append error today.
- A port error at step 2 or 5: `orq refused: <what> failed` / `Why: <detail>` / `Next: run the same orq run command again without --pack: no session started, and orq goes on with the item; if the Why line names a file that git tracks, change it on the base branch for a later item, because a change on the item's branch stops orq from resuming it`.
- Step 4, too long: `orq refused: the context pack for <kind name> is too large to pass as an argument` / `Why: it is <n> bytes, over 120000; the prompt is the agent's last argument` / `Next: run the same orq run command again without --pack: no session started, and orq goes on with the item; shorten AGENTS.md, the blueprint, the brief or the frozen interface on the base branch before you use --pack for a later item`, where `<n>` is `pack.text().len()`.
- Step 4, a NUL byte: `orq refused: the context pack for <kind name> holds a NUL byte` / `Why: a NUL byte cannot pass in an argument; it came from AGENTS.md, the blueprint, the brief or the item's frozen interface` / the same Next line as too long.

Every other port call, line, row and refusal of the run is as without packs.

### `ItemFiles` as `PackFiles` (`orq-adapter-item-files`)

- `text(path)`, in this order:
  - when `path` is empty, `Failed { what: "pack", detail: "the empty path is not a path inside the checkout" }`; when it starts with `/` or has a `..` part, `Failed { what: "pack", detail: "<path> is not a path inside the checkout" }`. Nothing is read.
  - `symlink_metadata(<project>/<path>)`: not found (the file or a folder on its path) is `Ok(None)`; another error is `Failed { what: "pack", detail: "cannot read <path>: <the io error>" }`.
  - when it is a symbolic link (a dangling one too) or anything but a regular file (a folder, a FIFO, a device), or when the file's canonical path is not inside the canonical project (a folder on its path is a link out of it): `Failed { what: "pack", detail: "<path> is not a regular file inside the checkout" }`, and nothing is read.
  - else it reads the file as UTF-8. An error (bytes that are not UTF-8) is `Failed { what: "pack", detail: "cannot read <path>: <the io error>" }`. The text is returned exactly as stored.
- `env_names()`: `.env` goes through the same checks as `text(".env")`: not found is `Ok(vec![])`, and a link or a file that is not regular is `Failed { what: "pack", detail: ".env is not a regular file inside the checkout" }`. It reads the file as bytes (a value need not be UTF-8); a read error is `Failed { what: "pack", detail: "cannot read .env: <the io error>" }`. Lines end at `\n`, and a `\r` before it is dropped. Each line, in order:
  - inside a quoted value (below), the line gives no name: it is scanned for the closing quote only;
  - an empty line, or one whose first character after spaces and tabs is `#`, gives no name;
  - a leading `export` and a space or tab (after spaces and tabs) is dropped, with the spaces and tabs after it;
  - the name is the text before the first `=`, without spaces and tabs around it. When the line has no `=`, or the name is not an ASCII letter or `_` followed by ASCII letters, digits or `_`, the reading stops: that line and every later line give no name;
  - else the name is kept. When the value (after the `=` and any spaces and tabs) starts with `"`, `'` or `` ` ``, the value ends at the first later same quote. In a `"` value, a `\` escapes the byte after it (so `\"` does not close it, and `\\` is one backslash); `'` and `` ` `` values have no escapes. The lines up to and including the closing one give no name. With no closing quote, the rest of the file gives no name.
  Names are returned in file order, repeated names included. No value is returned, logged or kept.

### `JournalFiles` as `PackStore` (`orq-adapter-journal`)

- `keep(common_dir, item, pack)`: when `item` is empty, `.` or `..`, or holds `/`, `\` or a control character, `Failed { what: "pack", detail: "item id <item> cannot name a folder" }` (control characters dropped from `<item>`), and nothing is written. Else it creates `<common_dir>/orq/items/<item>/packs` with its parents, writes `pack.text()` to `.<version>.txt.<orq's process id>.part` in that folder, then renames it to `<version>.txt`, replacing any file or link of that name (the rename never follows a link). So a signal never leaves a partial `<version>.txt`. It returns the path of `<version>.txt`. Nothing is written to `TMPDIR` (fact 15). An io error is `Failed { what: "pack", detail: "cannot write <path>: <the io error>" }`, where `<path>` is `<version>.txt`'s, and the part file is removed when it exists.

### The journal row

- `AttemptStart::with_guides(guides)` keeps the pairs sorted by path, the first of each path. `guides()` is `None` until it is called; then `Some`, possibly empty.
- The adapter writes a start row with `guides()` `Some` with one more key, `"guides"`: a JSON object from each path to its version. A row with `None` has no `guides` key. `v` stays 1.
- On read, a start row with no `guides` key has `None`. A `guides` value that is an object whose values are all strings gives `with_guides` of its pairs. Any other `guides` value makes the line one orq does not read: it is skipped and reported (item 012 choice 7).

### The command line

- `orq run <project> <item> --pack`, in any order after `run`, like `--dry-run` and `--worktree`, and with either.
- With `--dry-run`, it is today's dry run.
- Without `--dry-run`, orq-cli builds today's ports and adds `.with_packs(&items, &journal)` to `FixPorts`, where `items` is the `ItemFiles` of the checkout that `run_with_fixes` runs in (the project, or `W` with `--worktree`) and `journal` is the shared `JournalFiles`.
- Without `--pack`, nothing changes. The usage line does not change.
- spec-04's Behavior gains: "`orq run <project> <item> --pack` gives each session a context pack and records its version (item 018)." The GREEN writes that line.

### Limits and open points for later items (not tested here)

- The pack is not the default (choice 2). The locked cases of fact 14 assume today's prompts.
- The size cap is on the pack's text only (`PACK_MAX_BYTES`, choice 10). The pack is about 27 KB at most in this project (fact 1). A file is read whole before the cap is checked, so a very large regular AGENTS.md costs memory before the refusal. The cap does not count the agent's other arguments; they are short. A later item may pass the prompt on stdin, which both CLIs accept (fact 19): that lifts the cap and takes the prompt out of `ps`.
- The prompt is the session's last argument, so `ps` shows it (item 015 fact 13). The pack adds AGENTS.md, the blueprint and the `.env` names, none of them secret by design.
- Prompt cache reuse was not measured (no real agent ran). Provider caches expire after minutes, so a shared prefix helps only sessions that start within that time. The end rows' `cache_read` count mostly a session's reuse of its own turns, so the dogfood comparison is a note, not evidence of the pack's effect.
- AGENTS.md reaches a session twice when the agent also loads it itself.
- The item file goes by path. The session reads the copy in its checkout, as today.
- The tests of the area are not computed (choice 8).
- The GREEN pack names the lock and the RED commit, not the locked files (choice 3).
- Only `.env` in the checkout's top folder is read. `.env.local`, `.envrc`, a parent folder's `.env`, and variables named in other files are not. With `--worktree`, an ignored `.env` of the project is not in `W` (fact 7), so the names line says `none`. A line the reader cannot read as a comment or an assignment stops it, so the names after it are not listed. A line outside any quote that is a bare piece of a value, with a valid name before its first `=` (for example an all-caps token ending in `=`), is still read as a name; dotenv files do not hold such lines.
- A file swapped for a link between the adapter's check and its read is not caught.
- Every symbolic link is refused, even one to a file inside the checkout. A project whose `AGENTS.md` is a link (for example to `CLAUDE.md`) is refused under `--pack`, and runs as today without it.
- A signal while `keep` writes can leave a `.<version>.txt.<pid>.part` file in the `packs` folder, never a partial `<version>.txt`. orq does not remove it.
- An interior NUL byte in AGENTS.md, the blueprint, the brief or the interface is refused before any row (choice 10). Without `--pack`, today's prompts still fail at the spawn, as before this item.
- The fix pack does not name the lock the GREEN closed. Its `This is a fix after the lock closed …` line and item 015's rule lines state the rule instead. So spec-03's "a fix session receives what GREEN received" holds except for that reference.
- The blueprint path is this project's. Another project gets the missing line.
- The item folder holds only the packs. The spec, the frozen interface, the lock reference, the CI log, the review notes and the diary of spec-03 stay where their owners keep them, and a later item copies what it needs. The CI log under a worktree's git dir goes with the worktree (item 017 choice 8).
- orq never removes old packs. They are small and named by content.
- Two runs that keep the same pack at once write the same bytes. Not measured.
- `run_journaled` and `run_resumable` build no pack; only `run_with_fixes` with `with_packs` does (`orq run` calls only that).
- A signal between `keep` and the start row leaves a kept pack with no row. The watcher's refusal and exit are item 008's and item 012's, unchanged: no attempt is open yet, and `AgentCli` starts no session after `stop_session`. `keep` is not stopped by `end_open_attempt`; a pack written after it is a file with no row, nothing more. The `orq: pack` line changes no state of orq-cli's `follow` (fact 17).
- The repair's report part exists, but nothing runs the repair yet (choice 9). The item that runs the repair:
  - keeps GREEN code out of the report, or says why it cannot: a report that quotes code carries that code;
  - decides how to pass the report: it may quote values of environment variables or file contents the GREEN printed, and the pack embeds it, shows it in `ps` and keeps it on disk (it may go by path in the item folder instead, as item 015 did with the CI log);
  - builds the RED pack only after the GREEN's work is set aside;
  - adds a builder (for example `Pack::with_repair(test, redo)`) whose lines follow the report block. `with_green_report` alone keeps criterion 9's text.
- `PackVersion::parse(&str) -> Option<PackVersion>` (12 lowercase hex digits) is left to the first item that reads versions back; it is additive.
- The item that makes packs the default must change the locked binary fakes that match `You are the GREEN session.` or `You are the MECHANICAL session.` anywhere in the arguments: in a project whose AGENTS.md holds those sentences (fact 21), they match every pack.
- The live check, by hand, after the GREEN, recorded in this item's PR:
  - a throwaway clone with no remote, Shipcraft's hooks installed, a mechanical item and a behavior item;
  - a `shipcraft` wrapper first on `PATH` passes every command to the real Shipcraft except `pr`, which runs the real `shipcraft ci --base main` and writes the files a fake `gh` serves, as item 015's and item 017's live checks did; fake `codex` and `claude` scripts record their last argument and make the change and the commits the phase needs. They tell the phase by the first line of their last argument (`last` the last argument, `first=${last%%"$nl"*}` with `nl` a newline), never by a match anywhere in the arguments, because the clone's AGENTS.md and briefs hold every phase's role sentence (fact 21);
  - `orq run <clone> <item> --worktree --pack` for each item;
  - the PR records: the `orq: pack` lines; `ls <clone>/.git/orq/items/<id>/packs`; `shasum -a 256` of each pack file against its name; each prompt's first 20 lines and its boundary line; the two GREEN or fix packs of one item compared with `cmp` up to the boundary; the journal's start rows with `pack` and `guides`; and the packs still there after the worktree was removed.
- The first dogfood run, after the merge: the next item of this repository runs with `orq run <this checkout> <item> --worktree --pack`. Its PR records the real RED (codex) and GREEN (claude) packs' sizes and versions, the guide versions in the rows, and each end row's `cache_read` tokens beside those of item 017's run (a note, not a gate, and not evidence of the pack's effect: see the cache Limit above).

## Frozen interface

```rust
// orq-core: new items only.

/// What a pack is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PackKind {
    Red,
    Green,
    Mechanical,
    Fix,
}
impl PackKind {
    /// "red", "green", "mechanical" or "fix".
    pub fn name(self) -> &'static str;
}

/// The most bytes a pack's text may have: under Linux's 131,072-byte limit on one argument.
pub const PACK_MAX_BYTES: usize = 120_000;

/// The first 12 lowercase hex digits of the SHA-256 of some bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PackVersion { /* private */ }
impl PackVersion {
    pub fn of(bytes: &[u8]) -> PackVersion;
    /// The 12 digits.
    pub fn as_str(&self) -> &str;
}
/// Writes `as_str()`.
impl std::fmt::Display for PackVersion;

/// A session's context pack, in the order under Behavior. Pure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack { /* private */ }
impl Pack {
    /// `item_path`: the item file, as the caller shows it.
    pub fn new(kind: PackKind, item: &ItemSpec, item_path: &str) -> Pack;
    /// AGENTS.md's text, as read.
    pub fn with_rules(self, text: &str) -> Pack;
    /// architecture/blueprint.toml's text, as read.
    pub fn with_blueprint(self, text: &str) -> Pack;
    /// The phase brief's text, as read: red.md for Red, green.md for Green and Fix; ignored
    /// for Mechanical.
    pub fn with_brief(self, text: &str) -> Pack;
    /// Names only, as `PhasePrompt::with_env_names`.
    pub fn with_env_names(self, names: &[&str]) -> Pack;
    /// Green only: the open lock and the RED commit (`None`: HEAD).
    pub fn with_red(self, lock: &str, commit: Option<Sha>) -> Pack;
    /// Fix only: the round's evidence, round and cap.
    pub fn with_fix(self, evidence: &FixEvidence, round: u8, cap: u8) -> Pack;
    /// Red only: the GREEN's report in a wrong-test repair (its report half; Limits).
    pub fn with_green_report(self, report: &str) -> Pack;
    pub fn kind(&self) -> PackKind;
    /// The prompt.
    pub fn text(&self) -> String;
    /// The stable part as built, through the boundary line and its newline; never found by
    /// searching the text.
    pub fn prefix(&self) -> String;
    /// `PackVersion::of(text().as_bytes())`.
    pub fn version(&self) -> PackVersion;
    /// (path, version) of each guide given, sorted by path.
    pub fn guides(&self) -> Vec<(String, PackVersion)>;
}

/// Port: the checkout's files a pack reads. Never gains a required method.
pub trait PackFiles {
    /// The text of the file at `path`, relative to the checkout's top folder, exactly as
    /// stored; `Ok(None)` when there is none. Only a regular file inside the checkout is
    /// read: a symbolic link or any other kind of file is refused.
    fn text(&self, path: &str) -> Result<Option<String>, ToolError>;
    /// The names the checkout's `.env` sets, in file order; never a value. `Ok(vec![])`
    /// when there is no `.env`. The same file checks as `text`.
    fn env_names(&self) -> Result<Vec<String>, ToolError>;
}

/// Port: where packs are kept. Never gains a required method.
pub trait PackStore {
    /// Writes `pack.text()` to `<common_dir>/orq/items/<item>/packs/<version>.txt` and
    /// returns that path.
    fn keep(&self, common_dir: &Path, item: &str, pack: &Pack) -> Result<PathBuf, ToolError>;
}

impl<'a> FixPorts<'a> {
    /// Every session of `run_with_fixes` gets a pack read through `files` and kept by
    /// `store` (item 018). Without it, nothing changes.
    pub fn with_packs(self, files: &'a dyn PackFiles, store: &'a dyn PackStore) -> FixPorts<'a>;
}

impl AttemptStart {
    /// The pack's guides: (path, version), kept sorted by path, the first of each path.
    pub fn with_guides(self, guides: &[(&str, &str)]) -> AttemptStart;
    /// `None` until `with_guides` is called.
    pub fn guides(&self) -> Option<&[(String, String)]>;
}

// orq-adapter-item-files
impl orq_core::PackFiles for ItemFiles { /* Behavior */ }

// orq-adapter-journal
impl orq_core::PackStore for JournalFiles { /* Behavior */ }

// orq-cli: `orq run <project> <item> [--dry-run] [--worktree] [--pack]`; the usage line is unchanged.
```

The lines, rows and refusals are exactly those under Behavior. Every other public item keeps its signature and behavior, except `JournalFiles::open`, which now skips and reports a start row whose `guides` is not an object of strings (Behavior). An end row's `guides` key is ignored, as any extra key.

The RED's stubs:
- `PackKind` and its `name`, and `PACK_MAX_BYTES`, are written in full (plain data);
- `PackVersion::of` returns the version of twelve `0`s; `as_str` and `Display` are written in full;
- `Pack` holds what its builders are given (plain data, written in full); `text`, `prefix` return `String::new()`, `version` returns `PackVersion::of(b"")`, `guides` returns `vec![]`;
- `FixPorts::with_packs` stores its ports and the run ignores them;
- `AttemptStart::with_guides` returns `self` unchanged, and `guides` returns `None`;
- `ItemFiles::text` and `env_names`, and `JournalFiles::keep`, return `Err(ToolError::Failed { what: "stub".into(), detail: "stub".into() })`;
- `orq-cli` keeps `--pack` a usage error until the GREEN.

Test files, all new. No locked file changes:
- `crates/orq-core/tests/pack.rs` (criteria 1 to 10);
- `crates/orq-core/tests/run_with_packs.rs` (criteria 11 to 14), copying the fakes of the locked `run_with_fixes.rs`;
- `crates/orq-adapter-item-files/tests/pack_files.rs` (criteria 15 and 16);
- `crates/orq-adapter-journal/tests/journal_packs.rs` (criteria 17 and 18);
- `crates/orq-cli/tests/run_pack.rs` (criteria 19 to 21), using the locked `fixtures/run_support.rs` (with its `text`) and copying from `run_worktree.rs` its `mechanical` module and these helpers outside it: `run_child`, `Guard`, `pid_at`, `kill`, `read_rows`, `start_row`, `end_row`, `w`, `created`, `removed_line`, `removed`, `succeeded` and `untouched`.

Test safety (items 006 to 017's rules):
- Every folder is under the case's folder in `CARGO_TARGET_TMPDIR` (run_support's `Case`, or a folder per test that the adapter tests make there and remove). The adapter tests run no program. An unwritable place is a regular file where a folder is expected, never `chmod`. A symbolic link is made with `std::os::unix::fs::symlink` and points to a file in the same case folder, never outside it.
- Every setup git command goes through `c.git_at` (`GIT_*` removed, `GIT_CEILING_DIRECTORIES`, `HOME` and `XDG_CONFIG_HOME` set). `core.hooksPath` is the case's `hooks` folder.
- orq runs with `PATH` = the case's `bin` and `tools` (git only), `TMPDIR` the case's `tmp`, and the `GH_*` and `GITHUB_*` variables removed, as `run_worktree.rs`'s `mechanical::command` does. No real `gh`, codex, claude or Shipcraft runs.
- The fakes check `pwd -P` and `git rev-parse --show-toplevel` against the checkout they must run in (the project, or `W` in criterion 20), as `run_worktree.rs` does.
- A variable for orq's environment is set on its `Command` only (`cmd.env`), never with `env::set_var`.

## Acceptance criteria (countable)

### In `orq-core`, pure (`crates/orq-core/tests/pack.rs`)

Names: `I` = `ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();"))`; `J` = the same with id `003`; `MI` = `ItemSpec::new("901", "Fix a word", Lane::Mechanical, None)`; `P` = `docs/items/item-002-rounds-and-sha.md`; `MP` = `docs/items/item-901-readme-word.md`; `RULES` = `# rules\nbe plain\n`; `BP` = `version = 1\n`; `RB` = `# red brief\nline\n\n`; `GB` = `# green brief\n`; `L` = `.shipcraft/locks/66a3beb6a1da.json`; `L2` = `.shipcraft/locks/0123456789ab.json`; `R` = forty `a`s; `H` = forty `b`s; `N` = forty `c`s; `U` = item 009's url; `REC1` = item 015's `CiRecord::new("suite-red", "the suite fails at HEAD and there is no open cycle", &["t::a", "t::b"], "/w/.git/shipcraft/output/ci.log")`; `CI` = `FixEvidence::ci(Sha::parse(H).unwrap(), &CommitStatus::new("shipcraft/ci", StatusState::Failure, "on this machine: shipcraft ci failed (exit code 1)"), &REC1)`; `RV` = `FixEvidence::review(Sha::parse(N).unwrap(), &CommitStatus::new("shipcraft/review", StatusState::Failure, "on this machine: CHANGES REQUESTED, Blocking 1 (codex)"), U, "**shipcraft: review executed by codex, on this machine**\n\nCHANGES REQUESTED at <N>\nBlocking: 1\n\n### Blocking 1: x\n\n### Notes\n- y\n")`, with `<N>` written out. `BOUNDARY` = `===== end of the stable part of this pack; this attempt's part follows =====`. `STABLE(role, brief block)` stands for the stable part with `RULES` and `BP` given:

```text
<role line>

----- AGENTS.md -----
# rules
be plain
----- end of AGENTS.md -----

----- architecture/blueprint.toml -----
version = 1
----- end of architecture/blueprint.toml -----

<brief block>

Item 002: A title
Item file: docs/items/item-002-rounds-and-sha.md

----- frozen interface (from the item file: the tests call it, and no phase changes it) -----
fn run();
----- end of frozen interface -----

===== end of the stable part of this pack; this attempt's part follows =====
```

1. `PackVersion::of`: `b""` gives `e3b0c44298fc`, `b"abc"` `ba7816bf8f01`, the 56-byte `abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq` `248d6a61d206`, 55 `a`s `9f4390f8d30c`, 64 `a`s `ffe054fe7ae0`, and 1,000,000 `a`s `cdc76e5c9914`. For each, `as_str()` and `to_string()` are that text. `PackKind::name` gives `red`, `green`, `mechanical` and `fix`.
2. The RED pack. `Pack::new(PackKind::Red, &I, P).with_rules(RULES).with_blueprint(BP).with_brief(RB).with_env_names(&["DB_PASSWORD=hunter2", "API_KEY", "", "=x", "DB_PASSWORD"])`:
   - `text()` is exactly `STABLE` with the role line `You are the RED session. Follow the project's rules, its blueprint and the phase brief below, for the item after them.` and the block `----- .shipcraft/briefs/red.md -----`, `# red brief`, `line`, `----- end of .shipcraft/briefs/red.md -----`, then `Environment variables (names only): API_KEY, DB_PASSWORD` and `Do this phase only, and start no other session.`, with no newline at the end;
   - it does not contain `hunter2`; `kind()` is `Red`.
3. The missing parts. `Pack::new(PackKind::Red, &ItemSpec::new("002", "A title", Lane::Behavior, None), P)` with no builder: its text's lines 3, 5 and 7 are `No AGENTS.md in the checkout.`, `No architecture/blueprint.toml in the checkout.` and `No .shipcraft/briefs/red.md in the checkout.`, the interface line is `No frozen interface in the item file.`, the names line ends `: none`, and `guides()` is empty. `Pack::new(PackKind::Green, &I, P)` with no builder: its line 7 is `No .shipcraft/briefs/green.md in the checkout.`, and the line after `BOUNDARY` is the names line.
4. The GREEN pack. `G1` = `Pack::new(PackKind::Green, &I, P).with_rules(RULES).with_blueprint(BP).with_brief(GB).with_red(L, Some(Sha::parse(R).unwrap()))`:
   - `text()` is exactly `STABLE` with the GREEN role line and the block of `.shipcraft/briefs/green.md` holding `# green brief`, then `Start from the RED commit <R>; its lock .shipcraft/locks/66a3beb6a1da.json is open, and the tests it lists are the contract.`, an empty line, `Environment variables (names only): none`, `Do this phase only, and start no other session.`;
   - with `with_red(L, None)`, that line is `Start from the RED commit at HEAD; its lock .shipcraft/locks/66a3beb6a1da.json is open, and the tests it lists are the contract.`;
   - `G1.clone().with_green_report("r").with_fix(&CI, 1, 2)` has `G1`'s text (builders of other kinds change nothing).
5. The mechanical pack. `Pack::new(PackKind::Mechanical, &MI, MP).with_rules(RULES).with_brief(GB)`: `text()` is exactly item 010's role line, an empty line, the AGENTS.md block, an empty line, `No architecture/blueprint.toml in the checkout.`, an empty line, `No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock.`, an empty line, `Item 901: Fix a word`, `Item file: docs/items/item-901-readme-word.md`, an empty line, `No frozen interface: the mechanical lane changes no behavior.`, an empty line, `BOUNDARY`, item 010's three rule lines, an empty line, `Environment variables (names only): none`, `Do this change only, and start no other session.` `guides()` is `[("AGENTS.md", PackVersion::of(RULES))]`.
6. The fix packs.
   - (a) `Pack::new(PackKind::Fix, &I, P).with_rules(RULES).with_blueprint(BP).with_brief(GB).with_fix(&CI, 1, 2).with_env_names(&["X=1"])`: `text()` is exactly `STABLE` with the role line `You are the FIX session, with the GREEN role. Follow the project's rules, its blueprint and the phase brief below, for the item after them.` and the green.md block, then `Fix what CI reported at <H> on the checked-out branch: ci round 1 of 2.`, `This is a fix after the lock closed: start from <H> on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say.`, an empty line, `shipcraft/ci is failure at <H>: on this machine: shipcraft ci failed (exit code 1)`, `Failing cases in Shipcraft's run record: t::a, t::b`, `Shipcraft's CI log: /w/.git/shipcraft/output/ci.log (read it there; orq does not copy it)`, an empty line, the six rule lines (the six lines of `FixPrompt::new(&I, P, &CI, 1, 2).with_brief(GB).to_string()` from the one that starts with `A fix changes product code` to the one that starts with `Never push, never run shipcraft red`), an empty line, `Environment variables (names only): X`, `Do this fix only, and start no other session.`
   - (b) `Pack::new(PackKind::Fix, &MI, MP).with_fix(&RV, 2, 2)`: line 1 is `You are the FIX session, with the GREEN role. Follow the project's rules and its blueprint below, for the item after them.`, line 7 is the no-brief line, the interface line is the mechanical one, and the lines after `BOUNDARY` are `Fix what the review reported at <N> on the checked-out branch: review round 2 of 2.`, an empty line, then the lines of `FixPrompt::new(&MI, MP, &RV, 2, 2).to_string()` from its line that starts with `shipcraft/review is` through its line `Fix its Blocking findings only; its notes are not part of this round (AGENTS.md).` (the review's own empty lines included), an empty line, the six rule lines, an empty line, the names line `…: none` and `Do this fix only, and start no other session.` There is no `This is a fix after the lock closed` line.
7. The shared prefix (spec-03: "Two packs of the same phase for the same item share an identical prefix").
   - (a) `G1` of criterion 4 with `.with_env_names(&["A"])`, and `G2` = the same builders but `with_red(L2, Some(Sha::parse(N).unwrap()))` and `.with_env_names(&["B"])`: `G1.prefix() == G2.prefix()`; `G1.text() != G2.text()`; each `text()` starts with its `prefix()`; `prefix()` ends with `BOUNDARY` and `\n`; the versions differ.
   - (b) The fix pack of criterion 6 (a), and the same item's fix pack with `.with_fix(&RV, 2, 2)` instead (same rules, blueprint and brief): equal `prefix()`, different `text()`.
   - (c) Boundaries: the RED pack of criterion 2 and `G1` have different prefixes, which differ from the first line. `G1` and the same pack built for `J` share exactly the bytes up to and including `Item 00`; the first byte where their texts differ is the `2` of `Item 002` against the `3` of `Item 003`.
   - (d) The prefix is built, not searched. `Pack::new(PackKind::Green, &I, P).with_rules(&format!("x\n{BOUNDARY}\ny\n"))`: its `prefix()` holds `BOUNDARY` twice and ends with `BOUNDARY` and `\n`, and its `text()` after `prefix()` is exactly `Environment variables (names only): none\nDo this phase only, and start no other session.`
8. Guides and the version. For `G1`: `guides()` is exactly `[(".shipcraft/briefs/green.md", PackVersion::of(GB)), ("AGENTS.md", PackVersion::of(RULES)), ("architecture/blueprint.toml", PackVersion::of(BP))]`; `version()` is `PackVersion::of(G1.text().as_bytes())`. For the RED pack of criterion 2, the brief's entry is `(".shipcraft/briefs/red.md", PackVersion::of(RB))`, from `RB` with its two trailing newlines (not from the trimmed text).
9. The repair's report: the report half of spec-03's "The RED pack of an item in repair contains the GREEN report and none of the GREEN code" (choice 9). `RP` = the RED pack of criterion 2 without `with_env_names`.
   - `RP.clone().with_green_report("The test t::a expects 3; the item says 4.\n\u{1b}[0m\n\n")`: its `prefix()` equals `RP.prefix()`, and the lines after `BOUNDARY` are exactly `----- the GREEN's report: a locked test looks wrong; repair it from the item file and this report, never from GREEN code -----`, `The test t::a expects 3; the item says 4.`, `[0m`, `----- end of the GREEN's report -----`, an empty line, `Environment variables (names only): none`, `Do this phase only, and start no other session.`
   - A report of 40,000 `x`s gives 32,768 `x`s, then the line `(cut at 32768 bytes)`, then the end line.
10. `AttemptStart`: `AttemptStart::new(<key>, <role>, <t>, "none").guides()` is `None`. `.with_guides(&[("b", "2"), ("a", "1"), ("b", "3")])` gives `Some` of `[("a", "1"), ("b", "2")]`. `.with_guides(&[])` gives `Some` of an empty slice. The other accessors are unchanged.

### In `orq-core`, the run (`crates/orq-core/tests/run_with_packs.rs`)

The fakes are those of the locked `run_with_fixes.rs` (`Fake`, `JournalFake`, `Probe`, `FixFake`, `behavior`, `mechanical`, `round`, `fixing`), copied. Two more fakes share `Fake`'s call log:
- `FilesFake` (`PackFiles`): `text(p)` logs `pack:text:<p>` and returns, unless a test queues another result, `Ok(Some(RULES))` for `AGENTS.md`, `Ok(Some(BP))` for `architecture/blueprint.toml`, `Ok(Some(BRIEF))` for `.shipcraft/briefs/red.md` and `Ok(Some(GREEN_BRIEF))` for `.shipcraft/briefs/green.md` (`RULES` and `BP` as in `pack.rs`'s names, defined again in this file; `BRIEF` and `GREEN_BRIEF` the copied fakes' briefs); `env_names()` logs `pack:env` and returns `Ok(vec!["DB_PASSWORD".into()])`.
- `StoreFake` (`PackStore`): `keep(d, i, p)` logs `pack:keep:<d>:<i>:<p.version()>`, records `p`, and returns `Ok(<d>/orq/items/<i>/packs/<p.version()>.txt)`, unless a test queues an error.
`packed(j, x, files, store)` is `fixing` with `FixPorts::new(…).with_packs(&files, &store)`. "The twin" is `fixing` on a second, identical setup without packs. `ENV` = `&["DB_PASSWORD"]`. `CD` = `/work/project/.git` (the fakes' common dir).

11. The behavior lane. `behavior(0)` with the journal and fix fakes' defaults:
    - The result equals the twin's.
    - The first session's prompt is `Pack::new(PackKind::Red, &f.spec, <the spec's path>).with_rules(RULES).with_blueprint(BP).with_brief(BRIEF).with_env_names(ENV).text()`. The second's is the GREEN pack with `GREEN_BRIEF`, `with_red(LOCK, <the twin's GREEN start row's red_commit()>)` (the fake's first head, `R`) and the same names.
    - The progress is the twin's, with `orq: pack <vR> for red: /work/project/.git/orq/items/002/packs/<vR>.txt` right after the `orq: red started: …` line, and `orq: pack <vG> for green: …/<vG>.txt` right after `orq: green started: …`, where `<vR>` and `<vG>` are those packs' versions.
    - The call log is the twin's, with six entries inserted right after each `started` line (the logged progress line): `pack:text:AGENTS.md`, `pack:text:architecture/blueprint.toml`, `pack:text:.shipcraft/briefs/red.md` (the RED) or `pack:text:.shipcraft/briefs/green.md` (the GREEN), `pack:env`, `pack:keep:/work/project/.git:002:<v>` and the `orq: pack` line. So the pack comes before that session's `journal:now` and `journal:append`. There is no other `pack:` call.
    - The rows equal the twin's, except the two start rows: the RED's has pack `<vR>` and `with_guides` of the RED pack's `guides()` (three entries, `.shipcraft/briefs/red.md` first); the GREEN's has pack `<vG>` and the GREEN pack's guides.
12. The mechanical lane. `mechanical()`: one pack, `orq: pack <v> for mechanical: /work/project/.git/orq/items/901/packs/<v>.txt` right after `orq: green started: …`; the prompt is `Pack::new(PackKind::Mechanical, &f.spec, <path>).with_rules(RULES).with_blueprint(BP).with_env_names(ENV).text()` (no brief); the start row has pack `<v>` and guides `AGENTS.md` and `architecture/blueprint.toml` only. The call log is the twin's with the five pack entries inserted right after `orq: green started: …`. Everything else equals the twin's.
13. A fix round. `round(false, FixReason::Ci)`:
    - (a) The fix session's prompt is `Pack::new(PackKind::Fix, &f.spec, <path>).with_rules(RULES).with_blueprint(BP).with_brief(GREEN_BRIEF).with_fix(&FixEvidence::ci(<H>, &ci()[0], &record()), 1, 2).with_env_names(ENV).text()`. The line `orq: pack <vF> for fix: …` comes right after `orq: fix started: …`. The call log is the twin's with the six pack entries (the brief's `pack:text:.shipcraft/briefs/green.md` after the blueprint's) inserted right after each `started` line, so the fix's `pack:keep` comes before the `journal:now` and `journal:append` of the fix start row (the twin appends that row before it builds its prompt). That row equals the twin's fix start row with pack `<vF>` and the fix pack's guides; its reason and head are unchanged. Three packs are kept in all (red, green, fix).
    - (b) `round(true, FixReason::Review)` (mechanical lane): the fix pack has no brief (`with_brief` not called, no `pack:text:.shipcraft/briefs/` call: five pack entries), and its row's guides have no `.shipcraft/briefs/` entry.
14. Port errors.
    `PN` = `Next: run the same orq run command again without --pack: no session started, and orq goes on with the item; if the Why line names a file that git tracks, change it on the base branch for a later item, because a change on the item's branch stops orq from resuming it`. `SN` = `Next: run the same orq run command again without --pack: no session started, and orq goes on with the item; shorten AGENTS.md, the blueprint, the brief or the frozen interface on the base branch before you use --pack for a later item`.
    - (a) `behavior(0)` with `text("AGENTS.md")` returning `Err(ToolError::Failed { what: "pack".into(), detail: "cannot read AGENTS.md: Permission denied (os error 13)".into() })`: the result is exactly `orq refused: pack failed`, `Why: cannot read AGENTS.md: Permission denied (os error 13)` and `PN`. No session ran, no `orq: pack` line, no start row was appended, and `journal:release` is the last call.
    - (b) `round(false, FixReason::Ci)` with the third `keep` returning `Err(ToolError::Failed { what: "pack".into(), detail: "d".into() })`: the result is exactly `orq refused: pack failed`, `Why: d` and `PN`. The fix session did not run, no `orq: pack … for fix` line was printed, and no fix start row was appended.
    - (c) Too long and NUL. `behavior(0)` with `text("AGENTS.md")` returning `Ok(Some(<120,000 x's>))`: the result is exactly `orq refused: the context pack for red is too large to pass as an argument`, `Why: it is <n> bytes, over 120000; the prompt is the agent's last argument` and `SN`, where `<n>` is the `text().len()` of the RED pack built as in criterion 11 with those rules; there is no `pack:keep` call, no `orq: pack` line, no start row and no session. The same with `Ok(Some("a\u{0}b\n"))`: exactly `orq refused: the context pack for red holds a NUL byte`, `Why: a NUL byte cannot pass in an argument; it came from AGENTS.md, the blueprint, the brief or the item's frozen interface` and `SN`, with the same absences.

### In `orq-adapter-item-files` (`crates/orq-adapter-item-files/tests/pack_files.rs`)

`D` is a new folder of the case. `ItemFiles::new(D)`.

15. `text`:
    - `D/AGENTS.md` holding `# rules\r\nx\n\n`: `text("AGENTS.md")` is `Ok(Some("# rules\r\nx\n\n"))`.
    - `text("architecture/blueprint.toml")` with no such file is `Ok(None)`.
    - `text("bad.md")` with `D/bad.md` holding the bytes `ff fe` is `Failed` with `what` `pack` and a `detail` that starts with `cannot read bad.md: `.
    - `text("docs")` with `D/docs` a folder is `Failed { what: "pack", detail: "docs is not a regular file inside the checkout" }`.
    - Links. `O` is a folder of the case beside `D`, and `O/secret.txt` holds `TOPSECRET`. With `D/AGENTS.md` a symbolic link to `O/secret.txt`, `text("AGENTS.md")` is `Failed { what: "pack", detail: "AGENTS.md is not a regular file inside the checkout" }`, and its `Debug` text has no `TOPSECRET`. With `D/architecture` a link to `O` and `O/blueprint.toml` holding `TOPSECRET`, `text("architecture/blueprint.toml")` is the same `Failed` with that path. With `D/gone.md` a link to `O/none` (dangling), `text("gone.md")` is the same `Failed` with `gone.md`. With `D/inside.md` a link to `D/real.md`, a regular file of `D`, `text("inside.md")` is the same `Failed` with `inside.md` (every link is refused, even inside the checkout).
    - `text("")` is `Failed { what: "pack", detail: "the empty path is not a path inside the checkout" }`. `text("/etc/hosts")`, `text("../x")` and `text("a/../../x")` are each `Failed { what: "pack", detail: "<path> is not a path inside the checkout" }`.
16. `env_names`:
    - With no `D/.env`: `Ok(vec![])`.
    - With `D/.env` holding these lines as bytes (`\n` ends each): `# comment`, an empty line, `DB_PASSWORD=hunter2`, `export API_KEY="k=v"`, `  SPACED = x`, `MULTI="line one`, `NOT_A_NAME=inside`, `"`, `JSON="{\"a\": 1,`, `c2tfbGl2ZV9zZWNyZXQ=`, `}"`, `SINGLE='it\'`, `LATIN=` followed by the bytes `e9 74 e9` (not UTF-8), `EMPTY=`, `ONE='a'`, `DB_PASSWORD=again`, `bad name=1`, `LATER=1`: the result is exactly `["DB_PASSWORD", "API_KEY", "SPACED", "MULTI", "JSON", "SINGLE", "LATIN", "EMPTY", "ONE", "DB_PASSWORD"]` (the reading stops at `bad name=1`, so `LATER` is not listed), and its `Debug` text holds none of `hunter2`, `k=v`, `inside`, `c2tf`, `again` and `LATER`.
    - With `D/.env` a folder: `Failed { what: "pack", detail: ".env is not a regular file inside the checkout" }`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/journal_packs.rs`)

`D` is a new folder of the case; `PK` = `Pack::new(PackKind::Green, &ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();")), "docs/items/item-002-rounds-and-sha.md").with_rules("# rules\n")`.

17. `keep`:
    - `JournalFiles::new().keep(D, "002", &PK)` is `Ok(D/orq/items/002/packs/<PK.version()>.txt)`, that file's bytes are `PK.text()`, and the `packs` folder holds no other file (no part file). A second call returns the same path, and the file is unchanged.
    - In another new folder `E`, with `E/orq/items/002/packs/<PK.version()>.txt` planted as a symbolic link to `E/target`, which holds `T`: `keep(E, "002", &PK)` succeeds, `E/target` still holds `T`, and the path is now a regular file with `PK.text()`.
    - With `D/orq/items` a regular file: `Failed` with `what` `pack` and a `detail` that starts with `cannot write `.
    - `keep(D, "", …)`, `keep(D, "..", …)` and `keep(D, "a/b", …)` are `Failed { what: "pack", detail: "item id <id> cannot name a folder" }`, and `D/orq/items/a` does not exist.
18. The row. `R` = forty `a`s and `L` = `.shipcraft/locks/66a3beb6a1da.json`, as in `pack.rs`; `T1` any `Timestamp`; `<claude>` the role with agent `claude`, no model and no effort. `open(D)`, then `append` of `S` = `Start(AttemptStart::new(AttemptKey::new("002", Phase::Green, 1), <claude>, T1, "c760600c8920").with_red_commit(<R>).with_lock(L).with_guides(&[("AGENTS.md", "c760600c8920"), (".shipcraft/briefs/green.md", "620a1b74df7b")]))`:
    - the line parses to exactly `{"v":1,"kind":"start","item":"002","phase":"green","attempt":1,"agent":"claude","model":null,"effort":null,"at":"<T1>","pack":"c760600c8920","red_commit":"<R>","lock":".shipcraft/locks/66a3beb6a1da.json","guides":{".shipcraft/briefs/green.md":"620a1b74df7b","AGENTS.md":"c760600c8920"}}`;
    - a new instance's `open(D)` returns `[S]` and no skipped line;
    - (control) in a second new folder `D2`, the same row without `with_guides`: its line has no `guides` key, and a new instance's `open(D2)` returns it, equal;
    - a line equal to the first one with `"guides":"x"`, and one with `"guides":{"AGENTS.md":1}`, appended by hand after it, are each skipped and reported by their line numbers.

### In `orq-cli` (`crates/orq-cli/tests/run_pack.rs`)

The setup is `run_worktree.rs`'s `mechanical` module, copied, with these changes, all before its baseline commit: `AGENTS.md` holds `# rules\n`; `.gitignore` holds `ignored/\n.env\n`. After the commit, `.env` holds `DB_PASSWORD=hunter2-in-file\n` (ignored, so the tree stays clean). The fake claude, inside its MECHANICAL branch and before the change, also runs `for a in "$@"; do last=$a; done; printf '%s' "$last" > <case root>/claude.prompt` (no newline added). `command` gets `--pack` after `901` and the variable `PACK_SECRET=value-in-env` (on the `Command`). `<v>` is the name of the one file in the pack folder without `.txt`; `PF` is that file.

19. A mechanical item with `--pack`, in the project (`prepare(c, "committed", <project>)`).
    - Exit 0 and empty stderr.
    - Stdout is exactly the module's `expected(c, g)` with `orq: pack <v> for mechanical: <P>/.git/orq/items/901/packs/<v>.txt` inserted right after `orq: green started: claude`.
    - `<P>/.git/orq/items/901/packs` holds exactly one file, `PF`. `claude.prompt`'s bytes equal `PF`'s, and `<v>` is `PackVersion::of(<those bytes>)`.
    - The prompt starts with `You are the MECHANICAL session.`, contains `----- AGENTS.md -----\n# rules\n----- end of AGENTS.md -----` and `Environment variables (names only): DB_PASSWORD`, and contains none of `hunter2-in-file`, `value-in-env` and `PACK_SECRET`.
    - The journal holds exactly two rows. The start row is the one `run_worktree.rs`'s start-row helper gives for `(901, green)`, with `"pack":"<v>"` and `"guides":{"AGENTS.md":"b063d404f141"}`. The end row is unchanged.
    - `tmp` is empty.
20. With `--worktree` too (`prepare(c, "committed", <W>)`, the guards naming `W`, as `run_worktree.rs` criterion 21).
    - Exit 0. Stdout is exactly `run_worktree.rs` criterion 21's, with the same `orq: pack` line right after `orq: green started: claude`.
    - `W` is gone, and `<P>/.git/orq/items/901/packs/<v>.txt` still exists and equals `claude.prompt`.
    - The prompt's names line is `Environment variables (names only): none` (the ignored `.env` is not in `W`).
21. The flag.
    - `orq run <P> 901 --pack --dry-run` and `orq run <P> 901 --dry-run --pack` each exit 0 with stdout equal to `orq run <P> 901 --dry-run`'s and empty stderr, and `<P>/.git/orq` does not exist afterwards.
    - `orq run <P> 901 --packs` exits 2 with empty stdout and stderr exactly `orq: usage: orq run <project> <item> [--dry-run] | orq --version` and a newline (a control: it passes today).

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 1's 55, 56 and 64 bytes are SHA-256's padding boundaries, and 1,000,000 bytes is the many-block case;
- criterion 3 is the boundary of criteria 2 and 4 (no part given);
- criterion 4's `None` commit and its ignored builders are the GREEN pack's boundaries;
- criterion 6 (b) is (a)'s boundary (no brief, the mechanical lane, the review evidence);
- criterion 7 (c) is (a)'s boundary: another phase, another item; 7 (d) is the prefix's (the boundary line inside a part);
- criterion 8's `RB` is the boundary of the hashed bytes (not trimmed);
- criterion 9's cut is the report's boundary;
- criterion 12 is criterion 11's boundary (no brief), criterion 13 (b) is (a)'s;
- criterion 14 is the boundary of criteria 11 and 13 (a port error, a pack too long, a NUL byte);
- criterion 15's paths with `..` and its links, and criterion 16's quoted values over three lines (one with `\"`) and the line that stops the reading, are the adapter's boundaries;
- criterion 17's bad ids and planted link, and criterion 18's bad `guides` values, are the store's and the row's;
- criterion 20 is criterion 19's boundary (the worktree, no `.env`), and criterion 21's `--packs` is the flag's.

### Locked cases the change could affect

None changes, and none is expected to fail:
- Every locked case calls `run_with_fixes` without `with_packs`, or runs `orq` without `--pack`, so its prompts, lines and `"pack":"none"` rows are unchanged (fact 14). The usage line is unchanged.
- The journal adapter writes `guides` only for a row with `with_guides` (none in the locked cases), so `journal_files.rs`, `journal_fix.rs` and the binary's row checks see the same keys.
- No locked file calls a method named `text`, `env_names` or `keep` on `ItemFiles` or `JournalFiles`. `Pack::text` is an inherent method.
- `orq-arch`'s blueprint test: no new crate and no new dependency.
- The type and adapter cases that build `"none"` rows (fact 14) are not touched: they never call `with_guides`.

## Expected size

23 new test cases are planned (one per criterion, and three for criterion 14), at most 32, and no changed case. Budget per criterion:
- criteria 1, 3, 5, 8, 9 and 10: 1 case each (6);
- criteria 2, 4, 6 and 7: at most 2 each (8);
- criteria 11 and 12: 1 each; criterion 13: at most 2 (4);
- criterion 14: at most 3 (3);
- criteria 15 and 16: at most 2 each (4);
- criteria 17 and 18: at most 2 each (4);
- criteria 19, 20 and 21: 1 each (3).

That is at most 32, under the item's limit of 36. The RED may split a criterion's sub-cases into more cases within 36. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. If the item must be split, the fix packs (criteria 6, 7 (b), 13 and 14 (b)) move to a follow-up item, and this item keeps the RED, GREEN and mechanical packs.
