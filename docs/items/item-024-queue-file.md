# Item 024: orq reads and checks the queue file, and refuses a bad one in three lines (0.2 Flow)

Area: item-files, queue

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: a port `QueueSource` in `orq-core`, with one method `read(file) -> Result<QueueSpec, QueueRefused>`, and one adapter, `QueueFile`, in a new module of `orq-adapter-item-files`. `QueueSpec` is plain data: the file, the entries, the projects, the limits and the flags. `QueueRefused` is a `Refusal` plus the bytes read, if any, so `orq queue` can print one notice per distinct file content (spec-05). `QueueProject` gains the project's path as an optional builder and accessor, as item 022 asked. No parallel type.
- choice 2: the schema is four tables, all optional: `[queue]` with `now`, `next` and `later` (arrays of `"<project> <item>"` strings), `[limits]` with `wip`, `sessions` and `runners`, `[run]` with `flags` (an array of strings), and `[projects.<name>]` with `path` (required) and `wip`. Any other key, at any level, is refused.
- choice 3: defaults and bounds are spec-05's, checked here, in the adapter: a project's `wip` 2 (1 to 2), `limits.wip` 2 (1 to 4), `sessions` 2 (1 to 2), `runners` 1 (1 to 2). A value that is not a TOML integer is refused too.
- choice 4: the file passes only `--pack`, `--ci-cap=<v>`, `--review-cap=<v>` and `--notify=<v>`, each at most once, kept as written. This item checks the flag's name, that a value is there, and that no flag holds a control character. The child checks the values (spec-05; items 018 and 020), with one exception: an absolute `--notify` program inside any listed project, or its `.orq` folder, is refused here, because each child checks only its own project (open decision 1). Item 072 changes this choice: the file also passes `--merge-wait=<v>`, and the reader checks that value with `orq run`'s rule (`merge_wait_minutes` in `orq-core`).
- choice 5: a project name is 1 to 40 of `a` to `z`, `0` to `9` and `-`, and starts with a letter or a digit. An item id in an entry is 1 to 40 of `a` to `z`, `0` to `9` and `_`, and starts with a letter or a digit, so `<project>-<id>` names one file.
- choice 6: a relative project path is relative to the folder of the queue file's canonical path. The project must be an existing folder. Its canonical path is what `QueueProject::path` holds. Two names for one folder are refused.
- choice 7: the queue file must not be inside a listed project or its `<project>.orq` folder. The check covers the file's canonical path and the place of every component of the path as given, so a link inside a project, to the file or to a folder on its way, is caught. The adapter writes this check again, by item 020's rule for `--notify`. It does not move item 020's private code out of `orq-cli`.
- choice 8: every refusal is three lines (`Refusal`), in three forms: the file cannot be read, the file is not valid (with one reason), and the file is inside a project. Text from the file is shown through `str::escape_debug`.
- choice 9: the file is read from one open handle, at most 1 MiB (open decision 3), and a file with more than one hard link is refused (open decision 2).
- choice 10: the `toml` crate (0.8, already in `Cargo.lock`) becomes a dependency of `orq-adapter-item-files`, added by the GREEN. `architecture/blueprint.toml` does not change.
- choice 11: additive only. No locked test changes. Nothing calls the port yet.

The file is `docs/items/item-024-queue-file.md`, so the branch is `item/024-queue-file`.

From spec-05 (the queue, limits and area lock, 0.2 Flow), its section "The queue file", the 0.2 slicing row for item 024, which this item follows and which is not in the repository ("Queue file reader. `QueueSource` port and a TOML `QueueFile` in `orq-adapter-item-files` (new `toml` dependency). Covers entries, projects, defaults and bounds, the four allowed flags, and the location check. Project names are limited to `[a-z0-9-]`, because they become file names under `<file>.orq/`. Refusals in three lines: unknown project, bad project name, duplicate entry, out-of-bound limit, bad entry, file inside a project"), BDR-001 BR-1 ("one or two teams"), ADR-004 (ports and adapters, the blueprint), ADR-010 (the item source port), spec-04 (three-line refusals), item 020 (the `--notify` location rule and the flags' own usage rules), item 022 (the planner's `QueueEntry`, `QueueList`, `QueueProject` and `QueueLimits`; its Limits: "item 024 adds it to `QueueProject` as an additive builder and accessor, not as a parallel type" and "Item 024 refuses duplicate entries across every list") and item 023 (the `Area:` line). Items 001 to 020 and 022 are released as v0.3.0. Item 023 is merged too (#31). Main is at c3809bf. This item branches from there.

Today nothing reads a queue file. Item 022's planner takes entries, projects and limits as values, and nothing fills them. This item reads the one TOML file a person writes, checks it as spec-05 says, and returns those values, or a three-line refusal that names the first fault.

## Discovery card

- Problem:
  - spec-05 says the limits hold "whatever the file says". A reader that takes `sessions = 3`, or quietly drops a misspelled `sesions = 1`, breaks "one or two teams" (BDR-001 BR-1) or runs more paid sessions than the person wrote.
  - A queue file inside a project, or inside `<project>.orq`, can be rewritten by an agent session of that project. The session could then raise the limits, add flags, or reorder the queue. ADR-004 keeps the control MCP server from pipeline sessions so a worker cannot reorder the queue; a queue file a session can write would bypass that.
  - The file's run flags go to every child of every project. A `--notify` program inside one project would run with orq's rights in the children of all the others.
  - Project names and item ids become file names, `<file>.orq/items/<project>-<id>.lock` and `<file>.orq/logs/<project>-<id>.log` (spec-05). A name with `/`, `..` or a second `-` would write elsewhere, or let two items share one lock.
- Success signal, through `QueueFile::new().read(<file>)` on temporary folders:
  - a file with all four tables gives exactly the expected `QueueSpec`, with canonical project paths and the entries in Now, Next, Later order;
  - `[limits]` with `sessions = 3` is refused with `Why: limits.sessions is 3; it must be from 1 to 2`;
  - `later = ["orq  001"]` after `now = ["orq 001"]` is refused as a repeat;
  - a queue file in the project's folder, in `<project>.orq`, or reached through a link that lives inside the project, is refused as inside the project.
- Out of this item:
  - `orq queue` (item 030), `orq status` (item 028), the `--queue` flag of `orq run` with its slots and item lock (items 025 to 027), and any command that reads the file;
  - the `<file>.orq/` folder itself, its locks and its logs (items 025 to 027, 030): this item only names the folder;
  - the notice when the file goes bad while the queue runs (spec-05; item 030), which keys on `QueueRefused::content`;
  - checking the flags' values (the child does, items 018 and 020), except where a `--notify` program lives; and whether a project is a git checkout with Shipcraft (item 028 and the child);
  - editing the file from orq (spec-05: out of scope).
- Process:
  - The RED session writes three new test files: `crates/orq-core/tests/queue_spec.rs`, `crates/orq-adapter-item-files/tests/queue_file.rs`, and `crates/orq-adapter-item-files/tests/queue_file_relative.rs` (one case, alone in its binary, because it changes the process's current folder).
  - In `crates/orq-core/src/queue.rs`, the stub adds `QueueProject`'s private `path` field, `None` in `new`, and `with_path` and `path` in full.
  - A new module `crates/orq-core/src/queue_source.rs` holds `QueueSpec` and `QueueRefused` in full and `QueueSource`. `crates/orq-core/src/lib.rs` gains `mod queue_source; pub use queue_source::*;` at its end.
  - A new module `crates/orq-adapter-item-files/src/queue_file.rs` holds `QueueFile`, with `new` in full and `read` as a stub. That crate's `src/lib.rs` gains `mod queue_file; pub use queue_file::QueueFile;` at its end. The GREEN may extend that file's `//!` lines to name the queue file behind `QueueSource`.
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`: the stub needs no `toml`. orq runs `shipcraft red` and commits `test: RED for item 024`, or the RED commits the tests, the stubs and the lock together.
  - The GREEN adds `toml = "0.8"` to `crates/orq-adapter-item-files/Cargo.toml`. `Cargo.lock` then gains one line in that crate's entry (fact 3). Both go in the GREEN's one commit.

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS 27.2 with git 2.54.0, rustc 1.99.1 and cargo 1.99.1. The first draft measured at 9647839, in a scratch copy of the tracked files (`git archive`) with its own target folder, built `--offline` and deleted afterwards. This revision measured again at c3809bf where it says so. Nothing ran in the real checkout but reads. No agent, `gh` or `shipcraft` ran.

1. Item 022's types (`crates/orq-core/src/queue.rs` lines 5 to 83): `QueueList` (`Now`, `Next`, `Later`; `Copy`, `#[non_exhaustive]`), `QueueEntry::new(project, item, list)`, `QueueProject::new(name, wip)` with private fields `name` and `wip` and derives `Debug`, `Clone`, `PartialEq`, `Eq`, and `QueueLimits::new(wip, sessions, runners)` with `Default` = `new(2, 2, 1)`. None checks a value. A private field of `QueueProject` is visible only in `queue.rs`, so `with_path` and `path` live there. No `QueueProject { … }` literal exists outside `new`. `Refusal` derives `Debug`, `Clone`, `PartialEq`, `Eq` (`crates/orq-core/src/lib.rs` line 283).
2. Item 020's location rule (`notify_refusal`, `crates/orq-cli/src/main.rs` lines 437 to 485, private): it canonicalizes the project; it checks the program's canonical path against the canonical project, against `<project>.orq` built from the project as given and from the canonical project, and against each of those two resolved when it exists. When the project cannot be canonicalized it checks nothing. It checks only the child's own project. `CommandNotifier::new` refuses a program that is not an absolute path (`crates/orq-adapter-notify/src/lib.rs` line 78). An adapter may not depend on `orq-cli` (`architecture/blueprint.toml`: adapters may depend on `core` only), and `orq-core/src` holds no `std::fs`. The worktree base is `<main checkout>.orq`, built by appending `.orq` to the path (`crates/orq-core/src/worktree.rs` lines 166 and 167).
3. The `toml` dependency. `toml` 0.8.23 is in `Cargo.lock` (a dependency of `orq-adapter-shipcraft` and a dev-dependency of `orq-arch`), with `toml_edit` 0.22.27 and `indexmap`. At 9647839, adding `toml = "0.8"` to `orq-adapter-item-files` and building `--offline` added exactly one line to `Cargo.lock`: `"toml",` in `orq-adapter-item-files`'s entry. `every_crate_follows_the_blueprint` and the other 7 cases of `crates/orq-arch/tests/blueprint.rs` passed with `blueprint.toml` unchanged: the adapters layer has no `external` list. `orq-adapter-shipcraft` reads TOML the same way, as `toml::Table` and `toml::Value` with no serde derive (its `src/lib.rs` lines 54 to 90). Item 023 added no dependency.
4. How `toml` 0.8.23 parses (scratch programs, at 9647839 and again at c3809bf):
   - `toml::Table` iterates its keys in byte order, not file order: `[projects.b]` then `[projects.a]` gives `["a", "b"]`. Its `preserve_order` feature is off. Turning it on would also change `orq-adapter-shipcraft`'s tables (Cargo unifies features), so this item does not.
   - A repeated table is a parse error, never a value. `[projects.a]` twice gives the message `invalid table header` then `duplicate key `a` in table `projects``, at line 3 of criterion 15 (b)'s text. A repeated top-level key gives `duplicate key `a` in document root`. So the reader never sees two projects of one name.
   - `wip = 99999999999999999999` is a parse error (`number too large to fit in target type`). `wip = 4294967297` parses as the integer 4294967297, so a `u32` cast would wrap it to 1. `wip = 2.0` parses as a float, `wip = "2"` as a string.
   - 1 MiB of spaces parses as an empty table. The TOML escape `\u0007` in a string gives the BEL character, which `escape_debug` shows as `\u{7}`.
   - `toml::de::Error::message()` can hold a line break (for example `invalid table header` then `expected `.`, `]``), and `span()` gives the byte offset of the fault. `Refusal::new` joins the lines with a space. So the refusal names the line from the span and quotes the message, and the criteria pin only the start of that line (the message is `toml`'s, not orq's).
   - `Path::new("queue.toml").parent()` is `Some("")`, not `None`, and `std::path::absolute("queue.toml")` joins it to the current folder.
5. The frozen interface of the first draft compiled at 9647839, and the change broke nothing there: with a scratch implementation, `cargo test --workspace` ran 469 cases, all passing (the 449 locked cases of 9647839 and 20 scratch cases), and `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` printed nothing. That scratch implementation is gone. This revision's additions (`QueueRefused`, the place of every path component, the `--notify` place, the size and link checks, the empty path, the new bullets) were traced by hand through Behavior, not run. At c3809bf the locked cases are 461 (`#[test]` in `crates/*/tests/*.rs`): item 023 added 12, 11 in `crates/orq-adapter-item-files/tests/item_areas.rs` and 1 in `crates/orq-core/tests/item_spec_areas.rs`.
6. No name is taken: a `grep -rnw` of `QueueSpec`, `QueueSource`, `QueueFile` and `QueueRefused` over `crates` and `docs` found none. `orq-adapter-item-files` has six test files (`fences.rs`, `item_areas.rs`, `item_files.rs`, `item_outside.rs`, `item_path.rs`, `pack_files.rs`); none touches a queue. Its tests make folders under `CARGO_TARGET_TMPDIR` with a `Temp` helper that canonicalizes the root and removes it on drop (`item_outside.rs` lines 9 to 42).
7. The criteria of the first draft were consistent and failed on the stubs at 9647839: a scratch test asserted criteria 2 to 17 as then written, grouped in 19 functions, and a scratch core test asserted criterion 1. With the scratch implementation all 20 passed. With the stubs (no `toml` dependency, the original `Cargo.lock`, `--locked`), criterion 1 passed and the 19 adapter functions failed. The 32-case split below was not run.
8. Links and canonical paths on macOS: the case root under `CARGO_TARGET_TMPDIR` is canonical once `Temp` canonicalizes it. A link `orq/queue.toml` to `queues/real.toml` canonicalizes to the target, so only the link's place (its canonical parent joined with its name) shows it is inside `orq`. A link `site.orq` to a folder `elsewhere` canonicalizes to `elsewhere`, so a queue file in `elsewhere` is inside `site.orq`. A folder `orq-other` is not inside `orq` (`Path::starts_with` compares whole components). `canonicalize` corrects letter case (`SITE` gives `Site`). A reviewer measured that `canonicalize("/System/Volumes/Data/Users/<u>")` keeps that spelling, though it is the same folder as `/Users/<u>` (a firmlink).
9. Item 023 merged as c3809bf. It changed `ItemSpec` in `orq-core`'s `lib.rs` and `parse` in `orq-adapter-item-files`'s `src/lib.rs`; this item touches neither. `git worktree list` shows only main.
10. This file loads as an item. At c3809bf, `ItemFiles::load("024")` in a scratch program on this checkout gave id `024` and `Areas` named `item-files` and `queue`. `cargo test --offline --locked -p orq-adapter-item-files`, with this file in `docs/items` and a scratch target folder, passed all 26 cases, item 023's `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole` (which loads every file there) among them.

## Choices

1. A port and one adapter (ADR-004).
   - `QueueSource::read(file)` reads and checks one file and returns `QueueSpec` or a `QueueRefused`. The core never reads files. `orq run --queue` (items 025 to 027), the status view (item 028) and the queue loop (item 030) take any `QueueSource`, so their tests can fake it with values.
   - The error is a `Refusal` with the bytes read. Every outcome the caller needs is "use these values" or "print these three lines and start nothing" (spec-05). spec-05 also says `orq queue` prints "one notice for each distinct file content, not one per tick", and its criterion 20 asks for one more notice for a different invalid content. Two contents can share one first fault, so the reason alone cannot key the notice; the bytes can. Item 030 keys on `content()` when it is `Some`, and on the refusal's text when it is `None`.
   - Rejected: a `QueueError` enum turned into text by the core. It doubles the interface and the cases, for kinds no caller reads. Rejected: `ToolError`, the other ports' error. Its `Missing` and `Failed` mean nothing for a file reader, every outcome here is a three-line refusal with orq's own text, and it has no room for the content. Rejected: a bare `Refusal`, which leaves item 030 reading the file a second time to key its notice.
   - The port takes the path at each call and holds nothing, so each tick reads the file again (spec-05: "The limits and their bounds are checked whenever the file is read").
   - `QueueSource` is the queue file's port. ADR-010 makes Hands-off a source of items (`ItemSource`), not of the queue. A Hands-off queue, if one is ever decided, needs its own decision on where the queue's locks and logs live (`QueueSpec::folder()` is `<file>.orq`), and may take a new port.
   - `QueueFile` lives in `orq-adapter-item-files`, as the slicing row says: that crate already reads the person's files (item files, pack files), and a queue file is one more. This departs from the blueprint's "one crate per port or tool" naming, and the PR says so. It goes in its own module. Rejected: a new crate `orq-adapter-queue`, one more blueprint line for one file reader.
2. The schema.
   ```toml
   [queue]
   now = ["orq 024", "site 003"]
   next = ["orq 025"]
   later = []

   [limits]
   wip = 2        # overall, 1 to 4
   sessions = 2   # local agent sessions at once, 1 to 2
   runners = 1    # shipcraft pr calls at once, 1 to 2

   [run]
   flags = ["--pack", "--ci-cap=3", "--notify=/Users/me/bin/orq-notify"]

   [projects.orq]
   path = "../shipcraft-orchestrator"
   wip = 1        # this project, 1 to 2

   [projects.site]
   path = "/Users/me/projects/site"
   ```
   - Each table is optional, and so is each key but `path`. A file with no table is a valid empty queue.
   - An entry is one string, `"<project> <item>"`, as spec-05 writes it. Words are split on ASCII whitespace, so `" orq\t024 "` is `orq 024`. Rejected: an inline table per entry, `{ project = "orq", item = "024" }`. It is longer to write and to reorder by hand, and spec-05 writes entries as two words.
   - The flags are one array of strings, `[run] flags`, passed to each child as written. Rejected: one key per flag (`ci-cap = 3`). It would make this item own the flags' syntax, which items 018 and 020 already own.
   - Unknown keys and tables are refused, at every level. A misspelled `sesions = 1` would otherwise give 2 sessions where the person wrote 1, and a `[run] merge-wait = 5` would be dropped though it looks like a setting. The cost: a file written for a later orq is refused by this one, with the key named.
3. Defaults and bounds, in the adapter. spec-05's numbers, as listed in the Status. The check runs on every read. `QueueLimits::new` and `QueueProject::new` stay unchecked: item 022 uses limits as given (its choice 13), and its cases build limits of 0 and 9. Rejected: a checked constructor in the core, which would change item 022's types or add a second one. A value is a TOML integer (an `i64`), compared with the bounds before any conversion. Any other integer, negative or past `u32` included, is "out of bound"; any other TOML type is "must be an integer". A number too large for TOML is already a parse error (fact 4).
4. The flags.
   - Allowed: `--pack` exactly, and `--ci-cap=<v>`, `--review-cap=<v>` and `--notify=<v>` with a value `<v>` that is not empty. Each name at most once. No flag may hold a control character (`char::is_control`): the child's `Command` would fail on a NUL every tick, and a terminal would show the others raw. Anything else is refused, with the flag named: `--worktree`, `--queue=…` and `--dry-run` (the queue adds the first two itself, spec-05), `--merge-wait=…` (spec-05 lists four flags), `--pack=1`, `--ci-cap` with no `=`, `--ci-cap=`, `--ci-capx=1`, a word without `--`, and a different case.
   - The values are not checked here, but for one rule. spec-05: "Each child checks their values with its own usage rules (item 020)". So `--ci-cap=9` is read, and each child the queue starts exits 2 with item 020's usage line. Rejected: checking the values here too, which writes items 018's and 020's rules a second time and lets them drift. The PR raises this as an open question: a bad value then costs one failed child per Now item, with no session started.
   - The one rule: an absolute `--notify` program inside any listed project or its `.orq` folder is refused here. Item 020 refuses a program inside the child's own project, because a session there could rewrite it and orq would run it with orq's rights (item 020 choice 4). The queue passes the flag to the children of every project, and each child checks only its own, so a program inside `site` would pass the check of every `orq` child. Only this reader knows every project. A relative program is left to the child, which refuses it (fact 2). This goes past spec-05's words, and the PR lists it as open decision 1.
5. Names that become file names.
   - A project name: 1 to 40 bytes of `a` to `z`, `0` to `9` and `-`, the first a letter or a digit. So `.`, `..`, `/`, spaces, upper case and a leading `-` are refused. Upper case is refused, not lowercased: on the default macOS file system `Orq-001.lock` and `orq-001.lock` are one file.
   - An item id in an entry: 1 to 40 bytes of `a` to `z`, `0` to `9` and `_`, the first a letter or a digit. Every id in `docs/items` today is three digits. orq's own item files use ids without `-` (`ItemFiles::id_of` stops at the first `-` after `item-`). Since the queue's ids hold no `-`, `<project>-<id>` splits at its last `-` into one project and one id: `a-b-c` is project `a-b`, item `c`, never project `a`, item `b-c`. An item whose id has `-` or upper case can still run by hand, but not from the queue. An entry may not be a path (`docs/items/item-001-x.md`) or a file name (`item-001`): the queue starts `orq run <path> <id>`, and the lock file needs the id.
   - Shown names go through `str::escape_debug` (as item 023's refusals), so a control character in a quoted TOML key shows as `\u{1b}` and never reaches the terminal raw.
6. Project paths.
   - `path` is a TOML string, not empty. A relative path is joined to the folder of the queue file's canonical path (the real file, when the given path is a link). Then it is canonicalized. A path that does not exist, cannot be canonicalized or is not a folder is refused. Rejected: item 020's "skip the check when the project cannot be canonicalized", which here would also skip the location check; and relative to the current folder, which changes with where `orq queue` runs. An empty path would mean the queue file's own folder, and is refused with its own reason.
   - `QueueProject::with_path` holds the canonical folder, so the child and `orq status` get one absolute path, whatever folder they run in.
   - `~` is not expanded: `~/x` is a relative path, which most often does not exist and is refused.
   - Two names whose canonical folders are equal are refused. Two names for one project would double its work-in-progress limit and split its area lock across two lock names.
7. The location check (spec-05: "outside every project and outside every `<project>.orq` folder"; criterion 26).
   - The places checked: the file's canonical path, then the place of each component of the path as given, made absolute, from the file up to the root (each one's canonical parent joined with its name). This catches a link inside a project to a file outside, and a linked folder inside a project on the way to it: a session in the project could point either link elsewhere. The places of a chain of links (a link to a link) are not followed (Limits).
   - The folders, for each project: the canonical project `C`; `C` with `.orq` appended; that folder canonicalized, when it exists; and the project's path as written in the file, joined to the file's folder, with `.orq` appended and canonicalized, when it exists. These are item 020's folders, with the as-written `.orq` taken only canonicalized: every place checked is canonical, so the unresolved form can never match a place the canonical form does not.
   - Written again in the adapter, not shared. The check needs the file system, which `orq-core` never touches, and an adapter may not call `orq-cli`. A shared public helper in the adapter would widen this item's interface and rework item 020's `--notify` path in the same change. The PR names the two copies; a later cleanup may share them.
   - The same folders, and the same rule for places, serve choice 4's `--notify` rule.
   - A refusal names the place, the folder and the project.
8. Refusals. Three forms, each three lines (spec-04):
   - cannot be read: the file is missing, is a dangling link, is not a regular file, is larger than 1 MiB, or cannot be read;
   - is not valid: not UTF-8, more than one hard link, not TOML, or the first fault of the checks below, with one reason on the `Why:` line;
   - is inside a folder: the location check.
   - The refusal texts hold no angle brackets, so a placeholder in this file is never part of a text: in Behavior and the criteria, `<…>` always stands for a value.
   - The checks run in one fixed order, and the first fault is the one named: the file, TOML, the top-level keys and tables, the projects (in byte order of their names; for each its name, its keys, its path, its `wip`), two names for one folder, the location, `[limits]`, `[run]`, then `[queue]` (Now, Next, Later, each in file order). Keys inside a table are checked in byte order (fact 4). The projects come before the location, because the location needs their folders. So a file inside a project is named as that whatever is wrong in `[limits]`, `[run]` or `[queue]`; a fault in the file, its TOML, its top level or `[projects]` is named first.
9. Reading the file.
   - The file is opened once, and its kind, size and link count come from that open handle. At most 1 MiB is read. The queue reads the file every tick (30 s), so a file grown to gigabytes would be read whole each time before any check. 1 MiB is far above any queue a person writes (open decision 3).
   - A file with more than one hard link is refused. A hard link inside a project to the queue file outside lets a session rewrite the queue through a path its sandbox allows, and no path check can see it. The check runs on every read, so a link a session adds stops new starts at the next tick. Hard-link backup tools would trip it too (open decision 2).
   - Bytes that are not UTF-8 are "not valid", not "cannot be read": the file was read, and the person fixes its text.
10. The `toml` dependency. `toml` 0.8 is already locked for two crates (fact 3). The adapters layer has no `external` list, so the blueprint does not change. The PR names ADR-004 for the new dependency of an adapter. No serde derive: the reader walks `toml::Table` as `orq-adapter-shipcraft` does.
11. Additive only. `QueueProject` gains a private field and two methods; `new` keeps its two arguments and sets no path, so item 022's cases and the planner are unchanged. Two new modules, two re-export lines, three new test files.

## Behavior

### Types (`orq-core`, pure)

- `QueueProject::new(name, wip)` has no path. `with_path(path)` sets it, and a second call replaces it. `path()` returns it, or `None`. Two projects are equal when name, `wip` and path are equal.
- `QueueSpec::new(file, entries, projects, limits, flags)` keeps every argument as given, in the given order. `file()`, `entries()`, `projects()`, `limits()` and `flags()` return them. `folder()` is `file()` with `.orq` appended to its last component's name (`/q/queue.toml` gives `/q/queue.toml.orq`).
- `QueueRefused::new(refusal, content)` keeps both. `refusal()` and `content()` return them. Two are equal when both parts are equal.
- `QueueSource` has one method, `read`.

### `QueueFile::read(file)` (`orq-adapter-item-files`)

Words used below:
- `<f>`: the given `file`'s `display()` text through `str::escape_debug`.
- `show(x)`: `x` through `str::escape_debug`. Every text from the file that a refusal shows goes through it: keys, names, paths as written, flags and entries.
- `INVALID(why)`: `Refusal::new("orq", "queue file <f> is not valid", why, "fix the queue file and run again")`.
- `UNREADABLE(why)`: `Refusal::new("orq", "queue file <f> cannot be read", why, "give orq the path of a queue file it can read")`.
- `B`: the bytes read in step 1. Every refusal returned before `B` is read is `QueueRefused::new(<refusal>, None)`; every one after is `QueueRefused::new(<refusal>, Some(B))`.

Steps, in order. The first fault returns its refusal, and nothing after it runs.

1. The file.
   - `std::fs::canonicalize(file)`: a `NotFound` error (a missing file, or a link to one) is `UNREADABLE("<f> does not exist")`; any other error is `UNREADABLE("cannot read <f>: <the io error>")`. The result is `Q`, the canonical file.
   - `Q` is opened for reading once; an error is `UNREADABLE("cannot read <f>: <the io error>")`. The open handle's metadata gives the rest of this step (an error there is the same refusal).
   - Not a regular file: `UNREADABLE("<f> is not a regular file")`. Longer than 1 MiB (1048576 bytes): `UNREADABLE("<f> is larger than 1 MiB")`.
   - At most 1048577 bytes are read from the handle; an error is `UNREADABLE("cannot read <f>: <the io error>")`; more than 1048576 bytes read is the "larger than 1 MiB" refusal. The bytes read are `B`.
   - The link count (`std::os::unix::fs::MetadataExt::nlink`) `k` is not 1: `INVALID("<f> has <k> hard links; a queue file must have exactly one, since another link could be inside a project")`.
   - `B` is not UTF-8: `INVALID("<f> is not UTF-8 text")`.
   - `D` is `Q`'s parent folder.
   - `A` is `std::path::absolute(file)` (an error: `UNREADABLE("cannot read <f>: <the io error>")`). The places, in this order: `Q`; then, for each prefix of `A` that ends in a normal component, from `A` itself up to the shortest, that prefix's parent canonicalized and joined with its last component. A parent that cannot be canonicalized gives `UNREADABLE("cannot read <f>: <the io error>")`; the check is never skipped. (A bare `queue.toml` is made absolute first, so its parent is never the empty path.)
2. TOML: `B` as text parsed as a `toml::Table`. An error `e` is `INVALID("not TOML at line <n>: <e.message()>")`, where `<n>` is 1 plus the number of `\n` bytes before `e.span()`'s start (1 when there is no span). `Refusal::new` joins a message's lines with a space.
3. The top level.
   - A key other than `projects`, `limits`, `run` and `queue`: `INVALID("unknown key <show(k)>")`, for the first such key in byte order.
   - Then, in the order `projects`, `limits`, `run`, `queue`, a key that is there and is not a table: `INVALID("<key> must be a table")`. A missing table is an empty one.
4. The projects, each name `n` of `[projects]` in byte order:
   - `n` is not 1 to 40 bytes of `a` to `z`, `0` to `9` and `-` with a first byte that is not `-`: ``INVALID("project name `<show(n)>` is not 1 to 40 of a to z, 0 to 9 and -, starting with a letter or digit")``.
   - its value is not a table: `INVALID("projects.<n> must be a table")`.
   - a key other than `path` and `wip`, the first in byte order: `INVALID("unknown key projects.<n>.<show(k)>")`.
   - no `path`: `INVALID("projects.<n> has no path")`; a `path` that is not a string: `INVALID("projects.<n>.path must be a string")`; an empty string: `INVALID("projects.<n>.path is empty")`.
   - `P` = `D` joined with the path (an absolute path replaces `D`), then `std::fs::canonicalize`. An error, or a result that is not a folder: ``INVALID("projects.<n>.path `<show(path)>` is not an existing folder")``.
   - `wip`, when there: not a TOML integer: `INVALID("projects.<n>.wip must be an integer")`; an integer `v` (the TOML `i64`, compared before any conversion) outside 1 to 2: `INVALID("projects.<n>.wip is <v>; it must be from 1 to 2")`. Missing: 2.
   - The project is `QueueProject::new(n, wip).with_path(P)`.
5. One folder twice. For the projects in byte order of their names, the first pair `a`, `b` (`a` before `b`) with equal paths: ``INVALID("projects.<a> and projects.<b> name one folder, `<show(P)>`")``.
6. The location. Each project's folders, in this order: `P`; `P` with `.orq` appended (`P.orq`); `P.orq` canonicalized, when that succeeds; and `D` joined with the path as written, its components collected again (so a trailing `/` is dropped), with `.orq` appended and canonicalized, when that succeeds. For each project `n` in byte order, for each of its folders `d` in that order, for each place `p` of step 1 in its order: the first `p` with `p.starts_with(d)` gives this refusal:
   - `orq refused: queue file <f> is inside <show(d)>`
   - `Why: <show(p)> is inside <show(d)>, the folder of project <n> or its .orq folder, which agent sessions of orq run can write; a session could change the queue, its limits or its flags`
   - `Next: move the queue file outside every project folder and every project's .orq folder, then run again`
7. `[limits]`:
   - a key other than `wip`, `sessions` and `runners`, the first in byte order: `INVALID("unknown key limits.<show(k)>")`;
   - then `wip` (default 2, 1 to 4), `sessions` (default 2, 1 to 2), `runners` (default 1, 1 to 2), in that order: not a TOML integer: `INVALID("limits.<key> must be an integer")`; an integer `v` (the TOML `i64`, compared before any conversion) outside the bound: `INVALID("limits.<key> is <v>; it must be from 1 to <max>")`. A key that is missing takes its default, whatever the other keys say.
8. `[run]`:
   - a key other than `flags`: `INVALID("unknown key run.<show(k)>")`;
   - `flags` that is not an array whose items are all strings: `INVALID("run.flags must be an array of strings")`. Missing: no flags.
   - each flag in order, these three checks before the next flag:
     - a flag that holds a control character, or is neither exactly `--pack` nor `--ci-cap=`, `--review-cap=` or `--notify=` followed by at least one character: ``INVALID("run.flags has `<show(flag)>`; the only flags are --pack, and --ci-cap=, --review-cap= or --notify= with a value")``;
     - a flag whose name (`--pack`, or the part before the first `=`) an earlier flag had: `INVALID("run.flags has <name> twice")`;
     - a `--notify=<v>` whose `<v>` is an absolute path: its places follow step 1's rule, applied to `v`. First `v` canonicalized, when that succeeds. Then, for each prefix of `v` that ends in a normal component, from `v` itself up to the shortest, that prefix's parent canonicalized and joined with its last component, when that succeeds. For each project `n` in byte order, each of its folders `d` of step 6 in order, each of those places `p`: the first `p` with `p.starts_with(d)` gives ``INVALID("run.flags has `<show(flag)>`, a program inside <show(d)>, the folder of project <n> or its .orq folder")``. A relative `<v>`, or one with no place, is left to the child.
9. `[queue]`:
   - a key other than `now`, `next` and `later`, the first in byte order: `INVALID("unknown key queue.<show(k)>")`;
   - then the lists `now`, `next` and `later`, in that order. A list that is not an array whose items are all strings: `INVALID("queue.<list> must be an array of strings")`. Missing: empty.
   - each entry `e` of a list, in file order. Its words are `e` split on ASCII whitespace.
     - not exactly two words, or a second word that is not 1 to 40 bytes of `a` to `z`, `0` to `9` and `_` with a first byte that is not `_`: ``INVALID("queue.<list> entry `<show(e)>` is not a project name and an item id, with an item id of 1 to 40 of a to z, 0 to 9 and _, starting with a letter or digit")``;
     - a first word that is no project's name: ``INVALID("queue.<list> entry `<show(e)>` names project `<show(word)>`, which the projects table does not list")``;
     - a project and item that an earlier entry had, in this list or an earlier one: ``INVALID("queue.<list> entry `<show(e)>` repeats `<project> <item>` of queue.<earlier list>")``;
     - else the entry is `QueueEntry::new(<project>, <item>, Now | Next | Later)`.
10. The result: `QueueSpec::new(Q, <the entries: Now's, then Next's, then Later's, each in file order>, <the projects in byte order of their names>, QueueLimits::new(wip, sessions, runners), <the flags as written, in order>)`.

`read` writes nothing, creates no folder (not even `<file>.orq`), and holds nothing between calls. The same file and folders give an equal `QueueSpec`.

### Limits and open points for later items (not tested here)

- Live check: none. No command reads a queue file in this item, and the adapter's cases already run against real files, folders and links. The first live use is item 028's `orq status <file>` on a real queue file.
- Open decision 1: the `--notify` place check goes past spec-05's "Each child checks their values". Without it, a program inside one listed project runs with orq's rights in the children of every other project.
- Open decision 2: a file with more than one hard link is refused. A backup tool that hard-links files, or a person who keeps a hard link on purpose, gets a refusal and must copy the file instead.
- Open decision 3: the 1 MiB cap.
- A bad flag value (`--ci-cap=9`) is read here and refused by each child (choice 4). The PR raises whether the reader should check the values too.
- The location check covers the listed projects and their `<project>.orq` folders. It does not cover the git common dir of a project that is a linked worktree, `TMPDIR`, or any other folder a session's sandbox allows (item 020's Limits). Keep the queue file in a folder only you write.
- Links are followed for their place one hop deep: the place of each component of the path as given. A chain, an outside link to a link inside a project to the real file, is not caught. Neither is a second spelling that `canonicalize` keeps: on macOS, `/System/Volumes/Data/Users/...` and `/Users/...` name one folder (a firmlink, fact 8), so write project paths and the queue path in one form. No portable test can build a firmlink. Comparing folders by device and inode would close both; it is left for a later item.
- The kind and size checks and the read use one handle, but `canonicalize` and `open` are two steps. A swap of the file for a FIFO between them would block the read. Only someone who can write the queue file's folder can do it, and that folder is outside every project.
- The `.orq` folder checked is `<project path>.orq`. Item 017's worktrees live in `<main checkout>.orq`. When a person lists a linked worktree as a project, the two differ. Item 028 or 030 may refuse a project path that is not its main checkout.
- A project inside the queue's own `<file>.orq` folder (`path = "queue.toml.orq/x"`), or a `<file>.orq` that is a link into a project, is not refused here. It would put the queue's locks and logs where a session can write. Item 025 may refuse it before it writes a lock there.
- A project folder that disappears while the queue runs makes the file refused on the next read; spec-05 then starts nothing new and keeps the children (item 030).
- A file read through a link resolves relative paths from the real file's folder, and `QueueSpec::file()` is the real file, so two links to one file share one `<file>.orq`. Item 030 passes `QueueSpec::file()` as `--queue=`, so every child reads the same file and uses the same `folder()`.
- The child (items 025 to 027) finds its project in the `QueueSpec` by canonicalizing the project path it was given and comparing it with each `QueueProject::path()`. Two names for one folder are refused here, so at most one matches. Every project of a `QueueSpec` from `QueueFile` has a path (criterion 2).
- Item 030 keys its "one notice per distinct file content" on `QueueRefused::content()` when it is `Some`, and on the refusal's text when it is `None` (a missing, unreadable or too large file).
- A project inside another listed project is not refused. Each has its own name, limit and locks.
- Item 020's location rule now has two copies, in `orq-cli` (`--notify`) and in the adapter. They can drift; a later cleanup may share them.
- `str::escape_debug` also escapes `'`, `"` and `\` in shown paths, so a folder named `it's` shows as `it\'s`.
- The `not TOML` line quotes `toml`'s message, which can change with a `toml` update. The criteria pin only its start.
- `sessions` and `runners` are read and bounded here, and enforced by slots in items 025 and 026. `limits.wip` and each project's `wip` go to item 022's planner.
- Entries are checked for their form and their project only. Whether an item file exists, and whether the project is a git checkout with Shipcraft, is the child's (and item 028's) to say.
- An empty `[queue]`, or a file with no table, is valid. `orq queue` on it starts nothing and exits 0 (spec-05 criterion 2).
- All of the adapter's new code is in the new module `crates/orq-adapter-item-files/src/queue_file.rs`. Its `src/lib.rs` gains the two lines that declare and re-export it, and may gain words in its `//!` lines. The core's new code is in the new module `queue_source.rs`, plus one field and two methods of `QueueProject` in `queue.rs`.

## Frozen interface

```rust
// orq-core, in `queue.rs` (item 022's module): new methods only.
impl QueueProject {
    /// The project's folder, absolute and canonical (item 024). A second call replaces it.
    pub fn with_path(self, path: &Path) -> QueueProject;
    /// `None` unless `with_path` set it. `QueueProject::new` sets none.
    pub fn path(&self) -> Option<&Path>;
}

// orq-core: new module `queue_source.rs`, re-exported from the crate root.

/// A queue file, read and checked (item 024).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueSpec { /* private */ }
impl QueueSpec {
    pub fn new(
        file: &Path,
        entries: &[QueueEntry],
        projects: &[QueueProject],
        limits: QueueLimits,
        flags: &[&str],
    ) -> QueueSpec;
    /// The canonical queue file.
    pub fn file(&self) -> &Path;
    /// `<file>.orq`: the folder for the queue's locks and logs (spec-05).
    pub fn folder(&self) -> PathBuf;
    /// Now's entries, then Next's, then Later's, each in file order.
    pub fn entries(&self) -> &[QueueEntry];
    /// In byte order of their names, each with its canonical path.
    pub fn projects(&self) -> &[QueueProject];
    pub fn limits(&self) -> QueueLimits;
    /// The run flags, as written, in order.
    pub fn flags(&self) -> &[String];
}

/// A queue file orq cannot use (item 024): the refusal, and the bytes read, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueRefused { /* private */ }
impl QueueRefused {
    pub fn new(refusal: Refusal, content: Option<&[u8]>) -> QueueRefused;
    pub fn refusal(&self) -> &Refusal;
    /// The file's bytes when they were read; `None` when the file was not read.
    pub fn content(&self) -> Option<&[u8]>;
}

/// Port: reads a queue file and checks it (item 024). Never writes it. Never gains a
/// required method.
pub trait QueueSource {
    fn read(&self, file: &Path) -> Result<QueueSpec, QueueRefused>;
}

// orq-adapter-item-files: new module `queue_file.rs`; `pub use queue_file::QueueFile;`.

/// Reads a TOML queue file (spec-05). Holds nothing; every `read` reads the file again.
#[derive(Debug, Clone, Default)]
pub struct QueueFile { /* private */ }
impl QueueFile {
    pub fn new() -> QueueFile;
}
impl orq_core::QueueSource for QueueFile { /* Behavior */ }
```

The texts are exactly those under Behavior. Every other public item keeps its signature and behavior.

The RED's stubs: `QueueProject`'s field `path: Option<PathBuf>`, `None` in `new`, with `with_path` and `path` in full; `QueueSpec`, `QueueRefused` and their methods in full (plain data); `QueueSource` as above; `QueueFile` with one private field `_private: ()`, `new` in full, and `read` returning `Err(QueueRefused::new(Refusal::new("orq", "stub", "stub", "stub"), None))`. The stubs need no `toml`.

## Acceptance criteria (countable)

### In `orq-core` (`crates/orq-core/tests/queue_spec.rs`)

1. The types (a control: it passes before the GREEN, since the stubs hold them in full) (1 case).
   - `p = QueueProject::new("orq", 1)` has `path()` `None`. `q = p.clone().with_path(Path::new("/a/orq"))` has `path()` `Some("/a/orq")`, `name()` `orq`, `wip()` 1, and `q != p`. `q.clone().with_path(Path::new("/b")).path()` is `Some("/b")`. `QueueProject::new("orq", 1) == p`.
   - `s = QueueSpec::new(Path::new("/q/queue.toml"), &[QueueEntry::new("orq", "001", QueueList::Next)], std::slice::from_ref(&q), QueueLimits::new(3, 1, 2), &["--pack", "--ci-cap=3"])` has `file()` `/q/queue.toml`, `folder()` `PathBuf::from("/q/queue.toml.orq")`, `entries()` that one entry, `projects()` `[q]`, `limits()` `QueueLimits::new(3, 1, 2)` and `flags()` `["--pack", "--ci-cap=3"]`, and `s.clone() == s`.
   - `r = QueueRefused::new(Refusal::new("orq", "w", "y", "n"), Some(b"ab"))` has `refusal()` equal to `Refusal::new("orq", "w", "y", "n")` and `content()` `Some(b"ab")`; `QueueRefused::new(Refusal::new("orq", "w", "y", "n"), None)` has `content()` `None` and is not equal to `r`.
   - A test type implementing `QueueSource`, whose `read(file)` returns `Err(QueueRefused::new(Refusal::new("orq", <file's display text>, "w", "n"), None))`, used as `&dyn QueueSource`: `read(Path::new("/x"))`'s refusal has `what()` `/x`.

### In `orq-adapter-item-files` (`crates/orq-adapter-item-files/tests/queue_file.rs`)

Helpers, defined in the test file, with `use orq_core::*;` and `use orq_adapter_item_files::QueueFile;`:
- `Temp::new(name)`: `item_outside.rs`'s `Temp` (fact 6), copied, with the prefix `item024-`. It makes the folders `orq`, `site` and `queues` in its canonical root. `t.p(rel)` is the root joined with `rel`.
- `t.read(text)` writes `text` to `t.p("queues/queue.toml")` (replacing it) and returns `QueueFile::new().read(&t.p("queues/queue.toml"))`. `F` is `t.p("queues/queue.toml")`.
- `ORQ` = `"[projects.orq]\npath = \"../orq\"\n"`.
- `invalid(t, why)` = `"orq refused: queue file <F> is not valid\nWhy: <why>\nNext: fix the queue file and run again"`, with `<F>` its `display()` text.
- `refused(t, text)` = the `refusal().text()` of `t.read(text)`'s `Err` (a test failure when it is `Ok`).
- `unreadable(f, why)` = `"orq refused: queue file <f> cannot be read\nWhy: <why>\nNext: give orq the path of a queue file it can read"`.
- `inside(f, p, d, n)` = `"orq refused: queue file <f> is inside <d>\nWhy: <p> is inside <d>, the folder of project <n> or its .orq folder, which agent sessions of orq run can write; a session could change the queue, its limits or its flags\nNext: move the queue file outside every project folder and every project's .orq folder, then run again"`, each path by its `display()` text.
- In the lists below, a file text is a Rust string literal, and `<X>` inside one is `t.p(X)`'s `display()` text. Every path is under the case root, whose text needs no escaping. A refusal of a read is compared by its `refusal().text()`.

#### Reading a good file

2. A full file (1 case). `t.read` of `"[queue]\nnow = [\"orq 024\", \"site 003\"]\nnext = [\"orq 025\"]\nlater = [\"site 001\", \"orq 030\"]\n\n[limits]\nwip = 3\nsessions = 1\nrunners = 2\n\n[run]\nflags = [\"--pack\", \"--ci-cap=3\", \"--notify=/usr/local/bin/n\"]\n\n[projects.site]\npath = \"<site>\"\nwip = 1\n\n[projects.orq]\npath = \"../orq\"\n"` equals `Ok(QueueSpec::new(&F, &[now orq 024, now site 003, next orq 025, later site 001, later orq 030], &[QueueProject::new("orq", 2).with_path(&t.p("orq")), QueueProject::new("site", 1).with_path(&t.p("site"))], QueueLimits::new(3, 1, 2), &["--pack", "--ci-cap=3", "--notify=/usr/local/bin/n"]))`, where `now orq 024` is `QueueEntry::new("orq", "024", QueueList::Now)` and likewise. Its `folder()` is `t.p("queues/queue.toml.orq")`.
3. Defaults and an empty file (1 case).
   - `ORQ` followed by `"[queue]\nnow = [\"orq 001\"]\n"` gives `QueueSpec::new(&F, &[now orq 001], &[QueueProject::new("orq", 2).with_path(&t.p("orq"))], QueueLimits::default(), &[])`.
   - `""` gives `QueueSpec::new(&F, &[], &[], QueueLimits::default(), &[])`.
   - `"[limits]\nwip = 3\n"` gives `limits()` `QueueLimits::new(3, 2, 1)`, and `"[limits]\nsessions = 1\n"` gives `QueueLimits::new(2, 1, 1)` (a missing key takes its default).
4. Every bound's two ends are accepted (1 case). `"[limits]\nwip = 1\nsessions = 1\nrunners = 1\n[projects.orq]\npath = \"../orq\"\nwip = 1\n"` gives `limits()` `QueueLimits::new(1, 1, 1)` and the project's `wip()` 1. The same with `4`, `2`, `2` and `wip = 2` gives `QueueLimits::new(4, 2, 2)` and `wip()` 2.

#### Limits, types and keys

5. Out of bound (2 cases).
   - (a) For each `(key, v, max)` of `("wip", 0, 4)`, `("wip", 5, 4)`, `("wip", 4294967297, 4)`, `("sessions", 0, 2)`, `("sessions", 3, 2)`, `("runners", 0, 2)`, `("runners", 3, 2)` and `("runners", -1, 2)`: `refused(t, "[limits]\n<key> = <v>\n")` is `invalid(t, "limits.<key> is <v>; it must be from 1 to <max>")`.
   - (b) For `v` of `0`, `3` and `4294967298`: `refused(t, ORQ + "wip = <v>\n")` is `invalid(t, "projects.orq.wip is <v>; it must be from 1 to 2")`.
6. Wrong types (2 cases). Each `refused(t, text)` is `invalid(t, why)`:
   - (a) `"[limits]\nwip = \"2\"\n"`: `limits.wip must be an integer`; `"[limits]\nsessions = 2.0\n"`: `limits.sessions must be an integer`; `ORQ + "wip = true\n"`: `projects.orq.wip must be an integer`; `"limits = 3\n"`: `limits must be a table`; `"[projects]\norq = \"../orq\"\n"`: `projects.orq must be a table`; `"[projects.orq]\npath = 3\n"`: `projects.orq.path must be a string`.
   - (b) `"[queue]\nnow = \"orq 001\"\n"`: `queue.now must be an array of strings`; `"[queue]\nlater = [1]\n"`: `queue.later must be an array of strings`; `"[run]\nflags = \"--pack\"\n"`: `run.flags must be an array of strings`.
7. Unknown keys (2 cases). Each `refused(t, text)` is `invalid(t, why)`:
   - (a) `"[limit]\nwip = 1\n"`: `unknown key limit`; `"[limits]\nsesions = 1\n"`: `unknown key limits.sesions`; `"[run]\nmerge-wait = 5\n"`: `unknown key run.merge-wait`; `"[queue]\nsoon = []\n"`: `unknown key queue.soon`; `"zeta = 1\nalpha = 2\n"`: `unknown key alpha` (the first in byte order).
   - (b) `"[projects.orq]\npath = \"../orq\"\narea = \"x\"\n"`: `unknown key projects.orq.area`; `"[projects.orq]\npaht = \"../orq\"\n"`: `unknown key projects.orq.paht` (an unknown key is named before a missing path).

#### Projects

8. Project names (2 cases).
   - (a) Accepted: for each name of `a`, `0-x`, `a-` and forty `a`s, `"[projects.\"<name>\"]\npath = \"../orq\"\n"` is `Ok`, and its one project's `name()` is that name.
   - (b) Refused: for each name of `Orq`, `-a`, `a_b`, `a.b`, forty-one `a`s, the empty name, `a b`, and the TOML escape `\u001b` (written in the Rust literal as `\\u001b`, so the key is the ESC character), the same text gives ``invalid(t, "project name `<shown>` is not 1 to 40 of a to z, 0 to 9 and -, starting with a letter or digit")``, where `<shown>` is the name itself, and `\u{1b}` (six characters) for ESC.
9. Project paths (2 cases).
   - (a) Accepted: with `t.p("site-link")` a symbolic link to `t.p("site")`, `"[projects.site]\npath = \"../site-link/\"\n"` gives a project whose `path()` is `Some(t.p("site"))`. (Criterion 2 covers an absolute path and a relative one.)
   - (b) Refused, with `t.p("plain")` a regular file and the same link: `"[projects.orq]\nwip = 1\n"`: `invalid(t, "projects.orq has no path")`; `"[projects.orq]\npath = \"\"\n"`: `invalid(t, "projects.orq.path is empty")`; `"[projects.orq]\npath = \"../nope\"\n"`: ``invalid(t, "projects.orq.path `../nope` is not an existing folder")``; `"[projects.orq]\npath = \"../plain\"\n"`: ``invalid(t, "projects.orq.path `../plain` is not an existing folder")``; `"[projects.orq]\npath = \"../orq\"\n[projects.site]\npath = \"../site\"\n[projects.web]\npath = \"../site-link\"\n"`: ``invalid(t, "projects.site and projects.web name one folder, `<site>`")``.

#### The location

10. Inside a project, or not (3 cases). Each read is `QueueFile::new().read(&<file>)`.
    - (a) Inside the folder and inside `.orq`. `t.p("orq/queue.toml")` holding `"[projects.orq]\npath = \".\"\n"`: `inside(<orq/queue.toml>, <orq/queue.toml>, <orq>, "orq")`. Then, with the folder `t.p("orq.orq/logs")` made, `t.p("orq.orq/logs/queue.toml")` holding `"[projects.orq]\npath = \"../../orq\"\n"`: `inside(<orq.orq/logs/queue.toml>, <orq.orq/logs/queue.toml>, <orq.orq>, "orq")`.
    - (b) Links, in one case, in this order.
      - `t.p("queues/real.toml")` holding `"[projects.orq]\npath = \"../orq\"\n"`, and `t.p("orq/queue.toml")` a link to it: reading `t.p("orq/queue.toml")` gives `inside(<orq/queue.toml>, <orq/queue.toml>, <orq>, "orq")` (the link is inside, though the file is not).
      - The folder `t.p("elsewhere")`, `t.p("site.orq")` a link to it, and `t.p("elsewhere/queue.toml")` holding `"[projects.site]\npath = \"../site\"\n"`: reading it gives `inside(<elsewhere/queue.toml>, <elsewhere/queue.toml>, <elsewhere>, "site")`.
      - `t.p("site-link")` a link to `t.p("site")`, the folder `t.p("site-link.orq")`, and `t.p("site-link.orq/queue.toml")` holding `"[projects.site]\npath = \"../site-link\"\n"`: reading it gives `inside(<site-link.orq/queue.toml>, <site-link.orq/queue.toml>, <site-link.orq>, "site")` (the path as written, with `.orq`).
      - `t.p("orq/real.toml")` holding `"[projects.orq]\npath = \".\"\n"`, and `t.p("queues/via.toml")` a link to it: reading `t.p("queues/via.toml")` gives `inside(<queues/via.toml>, <orq/real.toml>, <orq>, "orq")` (the file is inside, though the link is not).
      - `t.p("queues/queue.toml")` holding `ORQ`, and `t.p("orq/dir")` a link to the folder `t.p("queues")`: reading `t.p("orq/dir/queue.toml")` gives `inside(<orq/dir/queue.toml>, <orq/dir>, <orq>, "orq")` (a linked folder inside the project, on the way to the file).
    - (c) Outside is fine.
      - `t.p("orq-other/queue.toml")` holding `"[projects.orq]\npath = \"../orq\"\n"` is `Ok` (a name that starts with the project's is not inside it).
      - `t.p("queue.toml")`, in the case root, holding `"[projects.orq]\npath = \"orq\"\n"` is `Ok`, and its project's `path()` is `Some(t.p("orq"))` (a project inside the queue file's folder is fine).
      - `F` holding `ORQ`, the folders `t.p("a/b")`, and `t.p("a/b/q.toml")` a link to `F`: reading `t.p("a/b/q.toml")` is `Ok`, with `file()` `F`, `folder()` `t.p("queues/queue.toml.orq")` and the project's `path()` `Some(t.p("orq"))` (relative paths start from the real file's folder).

#### Flags and entries

11. Flags (3 cases).
    - (a) `"[run]\nflags = [\"--review-cap=x\", \"--pack\", \"--ci-cap=9\", \"--notify=rel/n\"]\n"` is `Ok`, with `flags()` exactly those four strings in that order (values are not checked, and a relative program is the child's).
    - (b) For each flag of `--worktree`, `--queue=x`, `--dry-run`, `--pack=1`, `--ci-cap`, `--ci-cap=`, `--ci-capx=1`, `--review-cap`, `--notify=`, `--merge-wait=5`, `pack`, `--Pack` and the empty string, `"[run]\nflags = [\"<flag>\"]\n"` gives ``invalid(t, "run.flags has `<flag>`; the only flags are --pack, and --ci-cap=, --review-cap= or --notify= with a value")``. The same text with the flag `--ci-cap=1\\u0007` (a TOML escape, so the flag ends in BEL) gives that refusal with `<flag>` `--ci-cap=1\u{7}` (shown escaped). `"[run]\nflags = [\"--ci-cap=1\", \"--pack\", \"--ci-cap=2\"]\n"` gives `invalid(t, "run.flags has --ci-cap twice")`, and `"[run]\nflags = [\"--pack\", \"--pack\"]\n"` gives `invalid(t, "run.flags has --pack twice")`.
    - (c) A `--notify` program inside another listed project. With `t.p("site/n")` a regular file, `ORQ + "[projects.site]\npath = \"../site\"\n[run]\nflags = [\"--notify=<site/n>\"]\n"` gives ``invalid(t, "run.flags has `--notify=<site/n>`, a program inside <site>, the folder of project site or its .orq folder")``. With `t.p("queues/n")` a regular file, the same text with `--notify=<queues/n>` is `Ok`. With `t.p("site/d")` a link to the folder `t.p("queues")`, the same text with `--notify=<site/d/n>` gives ``invalid(t, "run.flags has `--notify=<site/d/n>`, a program inside <site>, the folder of project site or its .orq folder")``.
12. Entries (2 cases).
    - (a) `ORQ + "[queue]\nnow = [\"  orq\\t001 \", \"orq a_1\", \"orq <forty 1s>\"]\n"` (the TOML string holds a tab; `<forty 1s>` is forty `1` characters) gives `entries()` `[now orq 001, now orq a_1, now orq <forty 1s>]`.
    - (b) For each entry `e` of `orq`, `orq 001 x`, the empty string, `orq 001-a`, `orq item-001`, `orq docs/items/item-001.md`, `orq A1`, `orq _`, `orq _1` and `orq ` followed by forty-one `1`s, `ORQ + "[queue]\nnext = [\"<e>\"]\n"` gives ``invalid(t, "queue.next entry `<e>` is not a project name and an item id, with an item id of 1 to 40 of a to z, 0 to 9 and _, starting with a letter or digit")``.
13. Unknown project (1 case). `ORQ + "[queue]\nnow = [\"orq 001\"]\nlater = [\"site 001\"]\n"` gives ``invalid(t, "queue.later entry `site 001` names project `site`, which the projects table does not list")``.
14. Duplicate entries (2 cases).
    - (a) `ORQ + "[queue]\nnow = [\"orq 001\"]\nlater = [\"orq  001\"]\n"` (two spaces) gives ``invalid(t, "queue.later entry `orq  001` repeats `orq 001` of queue.now")``. `ORQ + "[queue]\nnow = [\"orq 002\", \"orq 002\"]\n"` gives ``invalid(t, "queue.now entry `orq 002` repeats `orq 002` of queue.now")``.
    - (b) One id in two projects is not a repeat: `ORQ + "[projects.site]\npath = \"../site\"\n[queue]\nnow = [\"orq 001\", \"site 001\"]\n"` gives `entries()` `[now orq 001, now site 001]`.

#### The file, the order and the reads

15. A file that cannot be read, is not text, or is not TOML (3 cases).
    - (a) `QueueFile::new().read(&t.p("queues/none.toml"))` is `unreadable(<queues/none.toml>, "<queues/none.toml> does not exist")`. `read(&t.p("queues"))` (a folder) is `unreadable(<queues>, "<queues> is not a regular file")`. With `t.p("queues/dangling.toml")` a link to the missing `t.p("queues/gone.toml")`, its read is `unreadable(<queues/dangling.toml>, "<queues/dangling.toml> does not exist")`.
    - (b) `refused(t, "[limits]\nwip = 1\n[limits\n")` has exactly three lines, starts with `"orq refused: queue file <F> is not valid\nWhy: not TOML at line 3: "`, and ends with `"\nNext: fix the queue file and run again"`. `refused(t, "[projects.a]\npath = \"../orq\"\n[projects.a]\npath = \"../orq\"\n")` holds `Why: not TOML at line 3: ` (a repeated table, fact 4). `t.p("queues/bad.toml")` holding the bytes `[limits]\nwip = "\xff"\n` (not UTF-8): its read is `"orq refused: queue file <queues/bad.toml> is not valid\nWhy: <queues/bad.toml> is not UTF-8 text\nNext: fix the queue file and run again"`.
    - (c) Size and links. `t.read` of 1048576 spaces is `Ok` with no entries and no projects. `t.read` of 1048577 spaces is `unreadable(<F>, "<F> is larger than 1 MiB")`. Then `F` holding `ORQ`, and `t.p("orq/h.toml")` a hard link to `F` (`std::fs::hard_link`): reading `F` gives `invalid(t, "<F> has 2 hard links; a queue file must have exactly one, since another link could be inside a project")`; after `t.p("orq/h.toml")` is removed, reading `F` is `Ok`.
16. The first fault is named, in the order of Behavior (1 case).
    - `refused(t, "bogus = 1\n[queue]\nnow = [\"x\"]\n")` is `invalid(t, "unknown key bogus")`.
    - `t.p("orq/queue.toml")` holding `"[limits]\nsessions = 3\n[projects.orq]\npath = \".\"\n"`: its read is `inside(<orq/queue.toml>, <orq/queue.toml>, <orq>, "orq")` (the location before the limits).
    - `refused(t, "[limits]\nsessions = 3\n[run]\nflags = [\"--x\"]\n[queue]\nnow = [\"x\"]\n")` is `invalid(t, "limits.sessions is 3; it must be from 1 to 2")`.
    - `refused(t, "[run]\nflags = [\"--x\"]\n[queue]\nnow = [\"x\"]\n")` is ``invalid(t, "run.flags has `--x`; the only flags are --pack, and --ci-cap=, --review-cap= or --notify= with a value")`` (`[run]` before `[queue]`).
17. Each read reads the file again and writes nothing (1 case). With one `r = QueueFile::new()`: `t.p("queues/queue.toml")` written with `ORQ + "[queue]\nnow = [\"orq 001\"]\n"`, then `a = r.read(&F)` and `b = r.read(&F)` are equal and `Ok` with `entries()` `[now orq 001]`. Then the file is written with `ORQ + "[queue]\nnow = [\"orq 002\"]\n"`, and `r.read(&F)` has `entries()` `[now orq 002]`. Afterwards `t.p("queues")` holds exactly one entry, `queue.toml` (no `queue.toml.orq` and no other file).
18. The content of a refusal (1 case).
    - `t.read("[limits\n")`'s `Err` has `content()` `Some(b"[limits\n")`.
    - `t.p("queues/bad.toml")` holding the bytes `[limits]\nwip = "\xff"\n`: its `Err` has `content()` `Some` of exactly those bytes.
    - `t.p("orq/queue.toml")` holding `"[projects.orq]\npath = \".\"\n"`: its `Err` (the location refusal) has `content()` `Some(b"[projects.orq]\npath = \".\"\n")`.
    - `read(&t.p("queues/none.toml"))`'s `Err` has `content()` `None`, and so has the read of `F` holding 1048577 spaces.

### In `orq-adapter-item-files` (`crates/orq-adapter-item-files/tests/queue_file_relative.rs`)

19. A bare file name, read from the current folder (1 case, the only case of this test file, so that changing the process's current folder touches no other case). The file copies the `Temp` helper and `inside` of `queue_file.rs`. `t.p("queues/real.toml")` holds `"[projects.orq]\npath = \"../orq\"\n"`, and `t.p("orq/queue.toml")` is a link to it. After `std::env::set_current_dir(t.p("orq"))`, `QueueFile::new().read(Path::new("queue.toml"))` gives `inside("queue.toml", <orq/queue.toml>, <orq>, "orq")`, with `<f>` the text `queue.toml`. The case sets the current folder back to what it was before it ends.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 1 is a control (passing before the GREEN, locked as a control);
- criterion 4 is criterion 5's boundary (each bound's two ends against one past each end), and 5 (b) is 5 (a)'s for a project; criterion 3's third bullet is 4's for a missing key;
- 6 (b) is 6 (a)'s for arrays; 7 (b) is 7 (a)'s inside a project, and names the unknown key before the missing path;
- 8 (a) and (b), 9 (a) and (b), 11 (a) and (b), 12 (a) and (b) and 14 (a) and (b) are each other's boundaries (accepted against refused); 11 (c) holds its own boundary (a program inside a project, and one outside);
- 10 (c) is 10 (a)'s and (b)'s boundary (a name that starts with the project's, a project under the file's folder, and a link outside to a file outside);
- 15 (b) is 15 (a)'s for a file that exists; 15 (c) holds its own boundaries (1 MiB against one byte more, two links against one); criterion 16 pins the order between the refusals of criteria 5, 7, 10 and 11;
- criterion 17 is criterion 2's boundary in time (a changed file between reads); criterion 18 is 15's and 10's for the content; criterion 19 is 10 (b)'s first bullet for a relative path.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 5):
- item 022's `crates/orq-core/tests/queue_plan.rs`: it builds `QueueProject::new(name, wip)` only, compares projects only through the planner's output, and never prints a `Debug` text. The new field is `None` there;
- item 023's `crates/orq-core/tests/item_spec_areas.rs` and every other case of `crates/orq-core/tests`: the change adds a module and two methods, and changes no existing signature or text;
- `crates/orq-adapter-item-files/tests` (`fences.rs`, `item_areas.rs`, `item_files.rs`, `item_outside.rs`, `item_path.rs`, `pack_files.rs`): `ItemFiles` and `parse` do not change. `item_areas.rs` loads every file in `docs/items`, this one included (fact 10);
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate is added, and the adapters layer has no `external` list (fact 3);
- the binary's cases in `crates/orq-cli/tests`: `orq-cli` does not call the new code, and item 020's `notify_refusal` does not change.

## Expected size

32 new test cases are planned, at most 36, and no changed case. Budget per criterion:
- criteria 1, 2, 3, 4, 13, 16, 17, 18 and 19: 1 case each (9);
- criteria 5, 6, 7, 8, 9, 12 and 14: 2 cases each (14);
- criteria 10, 11 and 15: 3 cases each (9).

That is 32. The RED may split a criterion's bullets into more cases within 36. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. If the item must be split, the location check (criteria 10, 19, 11 (c), and criterion 16's second bullet) and two names for one folder move to a follow-up item, and this item keeps the schema, the bounds, the flags and the entries.
