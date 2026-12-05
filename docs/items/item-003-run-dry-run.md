# Item 003: `orq run --dry-run`, the project, its roles and the item, with no session started (0.1 Pilot)

Status: proposal by Claude for the RED. From the spec "command line (0.1)", the walking skeleton of the roadmap, ADR-003, ADR-004 and ADR-010. Item 002 is merged on main (PR #7, 0d720fb); this item branches from there.

## Discovery card

- Problem: the command `orq` only prints its version. Nothing reads a project's roles, Shipcraft's status or an item file, and nothing turns a Shipcraft refusal into orq's exit code. Every later slice of `orq run` needs those three reads and that pass-through first.
- Success signal: on this repository, `orq run . <id> --dry-run` prints the item's lane and every role set in `.shipcraft.toml [roles]` as the roles line of `shipcraft status` prints it. Every way the command can fail ends in a refusal and exit 1, and nobody types a role or a prompt.
- Out of this item: starting any session; git, branches and worktrees; `shipcraft red`, `pr` and `merge`; PR, CI and review; the journal and resume; `orq status`, `pending`, `answer`, `report` and `doctor`; checking Shipcraft's version against `shipcraft_min`; projects that use `.sc2.toml`; Hands-off as an item source; what `orq run` does without `--dry-run`.

## Choices this item makes where the spec is silent

Each is the plainest reading; change the item before the RED if one is wrong.

1. `--dry-run` is an addition to spec-04: `orq run` reads and checks everything a run needs, prints the plan and starts nothing. It stays after real runs exist, as the preflight, so its tests stay valid. `orq run` without `--dry-run` is not specified here and no test of this item covers it (the GREEN prints a refusal; a later item replaces it).
2. Roles come from `.shipcraft.toml [roles]` (ADR-003), not from the roles line of `shipcraft status`. A bare string (`green = "claude"`) is an agent with no model and no effort; orq fills in nothing. Shipcraft validates the roles itself: an invalid one makes `shipcraft status` refuse, and orq passes that refusal on.
3. A project uses Shipcraft when `<project>/.shipcraft.toml` exists. `.sc2.toml` is not read.
4. Of `shipcraft status`, orq reads the branch and the open locks; it ignores the other lines. Open locks are shown, not refused: what an open lock means for a run is decided by the resume item.
5. The roles a lane needs: behavior needs red and green, mechanical needs green. Review is shown and never required: `shipcraft pr` runs it. When `[roles]` has no review, Shipcraft applies its own default; orq does not copy that default and says so.
6. `<item>` is a path when it contains `/` or ends in `.md` (relative to the project, or absolute); otherwise it is an id, matched exactly against `docs/items/item-<id>-*.md`. `2` does not match `item-002-…`.
7. The lane is an optional line `Lane: behavior` or `Lane: mechanical` before the first `## ` heading; absent means behavior. Items 001 and 002 have none and read as behavior.
8. The frozen interface is the section whose heading starts with `## Frozen interface`, up to the next `## ` heading outside a code fence. The behavior lane requires it, because AGENTS.md writes the interface in every phase prompt.
9. Exit codes follow spec-04: 0 ok, 1 refused, 2 usage only. A Shipcraft failure that is not a refusal (missing program, exit 2, output orq cannot read) is an orq refusal with exit 1, since 2 means usage.
10. A Shipcraft refusal is kept as text, from its `shipcraft refused:` line to the end of stderr, and printed as is. Its lines are not split into fields, so a `Why` or `Next` that spans lines survives.
11. Parsing of Shipcraft's text, `.shipcraft.toml` and item files lives in the adapters (ADR-003: "the adapter parses the text output behind one port"). The core holds the types, the two ports and the checks, so the command line adds no behavior (ADR-004).
12. Types that will grow (`ProjectStatus`, `ItemSpec`, `Plan`, `Refusal`) have private fields, a constructor and accessors, and the error enums are `#[non_exhaustive]`, so a later field or variant breaks no locked test. The two port traits never gain a required method: later Shipcraft commands and writing items back come as new traits.
13. Adapters take the program path explicitly (`with_program`), and command-line tests set `PATH` on the child process only: tests cannot change `PATH` in-process (`env::set_var` is unsafe in edition 2024 and `unsafe_code` is forbidden).

## Behavior

- `orq run <project> <item> --dry-run` runs these steps in order; the first refusal ends the run. It writes no file and runs no program other than `shipcraft status`.
  1. Read the roles from `<project>/.shipcraft.toml`. No such file: refused as not a Shipcraft project, and `shipcraft` is never run.
  2. Run `shipcraft status` in the project directory, with the single argument `status`.
  3. Load the item.
  4. Check the roles the lane needs: red, then green, for behavior; green for mechanical.
  5. On the behavior lane, check that the item has a frozen interface that is not blank.
  6. Print the plan on stdout and exit 0.
- The plan is these lines, in this order (a later item may add lines between them, so tests check the order and never that no other line comes between):
  - `orq: item <id>: <title>`
  - `orq: project <project>, branch <branch>, open locks: <none, or the paths joined by ", ">`
  - `orq: lane <behavior|mechanical>`
  - `orq: red: <role>`, or `orq: red: skipped (mechanical lane)`
  - `orq: green: <role>`
  - `orq: review: <role>`, or `orq: review: not set in .shipcraft.toml (Shipcraft's default applies)`
  - `orq: dry run: no session started`
- A role prints as Shipcraft prints it: `codex (gpt-6.1-sol, effort medium)`, `codex (gpt-6.1-sol)`, `codex (effort medium)`, `claude`.
- Refusals go to stderr with exit 1 and nothing on stdout. The first line of each is frozen; `Why:` and `Next:` are the GREEN's words unless said here:
  - `orq refused: <project> does not use Shipcraft (no .shipcraft.toml)`
  - A Shipcraft refusal: its text, unchanged.
  - `orq refused: <program> is not installed or not on PATH`
  - `orq refused: <what> failed`, with `Why: <detail>` (`<what>` is `shipcraft status` or `.shipcraft.toml`).
  - `orq refused: item <item> not found`
  - `orq refused: item <item> matches more than one file: <path>, <path>` (paths relative to the project, sorted)
  - `orq refused: item file <path> cannot be read`, with `Why: <detail>`
  - `orq refused: no <red|green> role in .shipcraft.toml [roles]`
  - `orq refused: item <id> has no frozen interface`
- Reading `.shipcraft.toml`: each of `red`, `green` and `review` in `[roles]` is a string (the agent) or a table with `agent` and optional `model` and `effort`; a key that is absent is a role not set; no `[roles]` table means none is set. Bad TOML, a table without `agent`, or a value of another type fails with `<what>` = `.shipcraft.toml`.
- Reading `shipcraft status`: exit 0 and, on stdout, a line `shipcraft: branch <name>` and a line `shipcraft: open locks: <none | p1, p2>`; either line missing fails with `<what>` = `shipcraft status`. Exit 1 with a refusal on stderr is that refusal; any other exit, or an exit 1 with no refusal, fails with a detail that holds the exit code and stderr. A program that cannot be found is missing.
- Reading an item file: the title is the first `# ` line, without `Item <id>: ` when it starts so; no `# ` line, or a `Lane:` value other than behavior or mechanical (letter case ignored), makes the file unreadable. The id is the part of the file name between `item-` and the next `-`, or the file name without `.md`.
- The command line: `--dry-run` may come anywhere after `run`. A missing argument, an unknown command or an unknown flag prints a line starting `orq: usage:` on stderr and exits 2. `orq --version` prints `orq <version>` and exits 0, as today.
- The fakes replay real output. Tags say where each sample comes from.
  - Live, `shipcraft status` (installed binary 2.96.0; the lines orq reads are the same in the 2.95.0 source) in this repository on 2026-12-05:

    ```
    shipcraft: branch item/002-rounds-and-sha
    shipcraft: layers: ci local (on this machine); review local (on this machine) (agent codex)
    shipcraft: roles: red codex (gpt-6.1-sol, effort medium); green claude; review codex (gpt-6.1-sol, effort medium)
    shipcraft: shipcraft hooks installed (commit-msg and post-commit)
    shipcraft: AGENTS.md block: current
    shipcraft: open locks: none
    shipcraft: main has no branch protection: `shipcraft merge` is the gate
    ```

  - Live, a 2.95-era refusal (exit 1, stderr) from another project's `.git/shipcraft/output`:

    ```
    shipcraft refused: the build failed (`exec sh build.sh` exited with 23)
    Why: tests import the build output; without it, old code would be judged
    Next: run `exec sh build.sh` at the root and fix the error; if it fails because the stub is missing, create the stub: export the function with the right signature and body `throw new Error("not implemented")`
    ```

  - From the Shipcraft 2.95.0 source, not captured: the open-locks line with paths (`shipcraft: open locks: ` and the paths joined by `, `, merge.rs) and a failure (`shipcraft: error: <message>` on stderr, exit 2, main.rs).
  - Live: this repository's `.shipcraft.toml`, and `docs/items/item-001-state-machine.md` and `item-002-rounds-and-sha.md`, copied into the tests' fixtures (not read from `docs/`, which may change). The config copy is named `shipcraft.toml` in the fixtures and written as `.shipcraft.toml` into each temporary project, so the repository holds no second `.shipcraft.toml`.

## Frozen interface

Additions only. Everything items 001 and 002 froze stays as it is; no `State`, `Fact`, `Report` or `Item` change.

Crate `orq-core`, exported at the crate root, still with no dependency:

```rust
use std::fmt;

/// Who does a phase, as `.shipcraft.toml` [roles] names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    pub agent: String,
    pub model: Option<String>,
    pub effort: Option<String>,
}
impl fmt::Display for Role {} // "codex (gpt-6.1-sol, effort medium)", "codex (gpt-6.1-sol)", "codex (effort medium)", "claude"

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Roles {
    pub red: Option<Role>,
    pub green: Option<Role>,
    pub review: Option<Role>,
}

/// What orq reads of `shipcraft status`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectStatus { /* private fields */ }
impl ProjectStatus {
    pub fn new(branch: &str, open_locks: &[&str]) -> ProjectStatus;
    pub fn branch(&self) -> &str;
    pub fn open_locks(&self) -> &[String]; // as status prints them, in its order
}

/// A refusal: `<by> refused: <what>`, then `Why: …`, then `Next: …`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal { /* private fields */ }
impl Refusal {
    /// orq's own: "<by> refused: <what>\nWhy: <why>\nNext: <next>".
    pub fn new(by: &str, what: &str, why: &str, next: &str) -> Refusal;
    /// A tool's refusal kept as text. `None` unless the first line is "<by> refused: <what>",
    /// a later line starts with "Why: " and a line after that starts with "Next: ".
    /// Trailing newlines are dropped; nothing else changes.
    pub fn verbatim(text: &str) -> Option<Refusal>;
    pub fn by(&self) -> &str;
    pub fn what(&self) -> &str;
    pub fn text(&self) -> &str;
}
impl fmt::Display for Refusal {} // text(), no trailing newline

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolError {
    Missing { program: String },
    Refused(Refusal),
    Failed { what: String, detail: String },
}

/// Port: what orq reads from Shipcraft. Never gains a required method.
pub trait ShipcraftRead {
    /// `Ok(None)` when the project has no `.shipcraft.toml`. Never runs the program.
    fn roles(&self) -> Result<Option<Roles>, ToolError>;
    /// Runs `shipcraft status` in the project.
    fn status(&self) -> Result<ProjectStatus, ToolError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSpec { /* private fields */ }
impl ItemSpec {
    pub fn new(id: &str, title: &str, lane: Lane, interface: Option<&str>) -> ItemSpec;
    pub fn id(&self) -> &str;
    pub fn title(&self) -> &str;
    pub fn lane(&self) -> Lane;
    pub fn interface(&self) -> Option<&str>; // the section's text, heading excluded, trimmed
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemError {
    NotFound { item: String },
    Ambiguous { item: String, paths: Vec<String> },
    Unreadable { path: String, detail: String },
}

/// Port: where items come from (ADR-010). Never gains a required method.
pub trait ItemSource {
    fn load(&self, item: &str) -> Result<ItemSpec, ItemError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan { /* private fields */ }
impl Plan {
    pub fn item(&self) -> &ItemSpec;
    pub fn status(&self) -> &ProjectStatus;
    pub fn red(&self) -> Option<&Role>; // None on the mechanical lane, even when set
    pub fn green(&self) -> &Role;
    pub fn review(&self) -> Option<&Role>;
}
impl fmt::Display for Plan {} // the plan lines, joined by "\n", no trailing newline

/// The checks of `orq run --dry-run`, in the order under Behavior.
pub fn dry_run(
    project: &str,
    item: &str,
    shipcraft: &dyn ShipcraftRead,
    items: &dyn ItemSource,
) -> Result<Plan, Refusal>;
```

New crate `orq-adapter-shipcraft` (depends on `orq-core` and `toml`):

```rust
pub struct ShipcraftCli { /* private fields */ }
impl ShipcraftCli {
    pub fn new(project: &Path) -> ShipcraftCli; // runs `shipcraft` from PATH; Missing { program: "shipcraft" }
    pub fn with_program(project: &Path, program: &Path) -> ShipcraftCli; // Missing { program: <that path> }
}
impl orq_core::ShipcraftRead for ShipcraftCli {}
```

New crate `orq-adapter-item-files` (depends on `orq-core` only):

```rust
pub struct ItemFiles { /* private fields */ }
impl ItemFiles {
    pub fn new(project: &Path) -> ItemFiles;
}
impl orq_core::ItemSource for ItemFiles {}
```

`orq-cli` depends on both adapters. Its interface is `orq run <project> <item> --dry-run` and `orq --version`, with the output and exit codes under Behavior.

Blueprint change: `[layers.adapters] crates = ["orq-adapter-item-files", "orq-adapter-shipcraft"]` (the item crate is named for its source, files under `docs/items`, so a Hands-off source can be its own `orq-adapter-<name>` later without renaming locked cases). The PR names ADR-003, ADR-004 and ADR-010. The RED commit carries the two new manifests (each with `[lints] workspace = true`), `Cargo.lock`, this blueprint change and the stubs, so the locked control `every_crate_follows_the_blueprint` keeps passing at the RED.

Tests live in new files: `crates/orq-core/tests/dry_run.rs` (in-memory fakes of the two ports), `crates/orq-adapter-shipcraft/tests/shipcraft_cli.rs`, `crates/orq-adapter-item-files/tests/item_files.rs` and `crates/orq-cli/tests/run_dry_run.rs` (the `orq` binary, `env!("CARGO_BIN_EXE_orq")`, with a fake `shipcraft` on the child's `PATH`), with fixtures under each `tests/fixtures/`. Fixtures fall inside `test_globs` and are locked with the tests. No test calls a real Shipcraft, agent, git host or network. `item_state_machine.rs`, `item_rounds.rs` and `blueprint.rs` are not touched.

How the fakes and temporary projects are built, so the tests behave the same on macOS and on the Linux CI:

- Temporary projects go under `env!("CARGO_TARGET_TMPDIR")`, one folder per test, made with the standard library only (no new dev-dependency).
- A fake `shipcraft` is a POSIX `sh` script written at test time and made executable. It never holds sample text inside the script: it prints fixture files by their absolute paths with `/bin/cat` (stdout and stderr as the sample says), records its arguments with `printf '%s\n' "$@"` and its directory with `pwd -P` into files by absolute path, and exits with the sample's code.
- A working directory is compared after canonicalizing both paths (`std::fs::canonicalize`): on macOS a temp folder can sit behind a symbolic link, and `pwd -P` prints the real path.
- In the command-line tests, a case with a fake puts the fake's folder first on the child's inherited `PATH`. The missing-program case sets the child's `PATH` to one empty folder and nothing else, because a real `shipcraft` may be installed on the machine that runs the tests.

## Acceptance criteria (countable)

In `orq-core`, with in-memory fakes:

1. A behavior item with this repository's roles (red and review codex `gpt-6.1-sol` effort medium, green bare `claude`) gives a plan whose `red()`, `green()` and `review()` are those roles. Its text holds the 7 plan lines in order, with `orq: red: codex (gpt-6.1-sol, effort medium)` and `orq: green: claude` among them; the test does not assert that no other line comes between them.
2. A mechanical item with no red role and no interface gives a plan with `red()` `None` and the line `orq: red: skipped (mechanical lane)`; with a red role set, `red()` is still `None`. With no review role and a status with two open locks `a.json` and `b.json`, the plan holds `orq: review: not set in .shipcraft.toml (Shipcraft's default applies)` and `orq: project <project>, branch <branch>, open locks: a.json, b.json`.
3. `roles()` answering `Ok(None)` gives the not-a-Shipcraft refusal, and the fakes record that `status()` and `load()` were never called.
4. A Shipcraft refusal from `status()` is returned equal to it: `by()` is `shipcraft` and the text is unchanged; the item is never loaded.
5. From `status()` and from `roles()`: `Missing { program: "shipcraft" }` gives `orq refused: shipcraft is not installed or not on PATH`; `Failed { what, detail }` gives `orq refused: <what> failed` with `Why: <detail>`.
6. Roles not set: behavior with no red, behavior with no green, and mechanical with no green each give `orq refused: no <phase> role in .shipcraft.toml [roles]`, naming that phase.
7. A behavior item with no interface, and one whose interface is blank, give `orq refused: item <id> has no frozen interface`.
8. `NotFound`, `Ambiguous` and `Unreadable` give their three refusals, the paths in the order given and `Why: <detail>` for unreadable.
9. `Refusal::new` gives exactly three lines with no trailing newline; `Refusal::verbatim` keeps a text that spans more than three lines unchanged, drops trailing newlines, and gives `None` for a text without the `refused:`, `Why: ` and `Next: ` lines; a role prints in each of the four forms.

In `orq-adapter-shipcraft`, with a fake `shipcraft`:

10. The live status gives branch `item/002-rounds-and-sha` and no open locks; the fake saw exactly the argument `status`, and the directory it recorded equals the project directory once both are canonicalized.
11. An open-locks line with one path and one with two paths give those paths, in order.
12. Output without the open-locks line, and output without the branch line, fail with `what` = `shipcraft status`.
13. Exit 1 with the live refusal on stderr, after another stderr line, gives `Refused` whose text starts at `shipcraft refused:` and equals the three lines.
14. Exit 1 with no refusal, and exit 2 with `shipcraft: error: <message>`, each with a single line on stderr, fail with a detail holding the exit code and that line; a program path that does not exist gives `Missing` naming that path.
15. `roles()` on the live `.shipcraft.toml` gives red and review `codex` / `gpt-6.1-sol` / `medium` and green `claude` with no model and no effort, and the fake records no run.
16. No `.shipcraft.toml` gives `Ok(None)`; a file with no `[roles]` gives all three `None`; a file without `review` gives `review` `None`; bad TOML, a role table without `agent` and a role that is a number each fail with `what` = `.shipcraft.toml`.

In `orq-adapter-item-files`, on files in a temporary project:

17. `load("002")` on the live item 002 gives id `002`, title `CI and review rounds, tied to the commit SHA (0.1 Pilot)`, lane behavior, and an interface that contains `pub fn tracked(lane: Lane, caps: Caps) -> Item;` and does not contain `## Acceptance criteria`.
18. The same file loaded by its path relative to the project and by its absolute path gives the same item as by id.
19. `load("004")` with no such file, `load("2")` with only `item-002-…`, and a path that does not exist give `NotFound`; two files `item-005-a.md` and `item-005-b.md` give `Ambiguous` with both relative paths, sorted.
20. `Lane: mechanical` and `Lane: Mechanical` read as mechanical; no `Lane:` line reads as behavior; a `Lane: mechanical` line after the first `## ` heading is ignored; `Lane: fast` makes the file unreadable.
21. A `## ` line inside a code fence stays in the interface section; a file with no frozen-interface section has no interface; a file with no `# ` line is unreadable; a title without the `Item <id>: ` prefix is kept whole.

The `orq` binary, with a fake `shipcraft` on the child's `PATH`:

22. `orq run <project> 002 --dry-run` on a project holding the live `.shipcraft.toml` and item 002, with the live status, exits 0 with nothing on stderr and with the 7 plan lines in order on stdout (no assertion that no other line comes between them); `orq run --dry-run <project> 002` does the same.
23. Exit 1, nothing on stdout: a project without `.shipcraft.toml` gives the not-a-Shipcraft refusal and the fake records no run; a fake that exits 1 with the live refusal gives exactly that refusal and a newline on stderr; a `PATH` of one empty folder gives `orq refused: shipcraft is not installed or not on PATH`.
24. `orq`, `orq run`, `orq run <project>`, `orq frobnicate` and `orq run <project> 002 --bogus` exit 2 with stderr starting `orq: usage:` and nothing on stdout; `orq --version` exits 0 and prints `orq ` and the version.

## Review round 1 (PR #8, three Blocking findings)

The review found three ways the GREEN missed a rule of this item. Each is fixed by a new RED; no locked test changes.

- Code fences follow CommonMark: a fence opens with a line of three or more backticks or three or more tildes (up to three spaces of indent) and closes only with a line of the same character, at least as long, with nothing after it but spaces. Inside an open fence nothing is a heading, so a `## Frozen interface` line inside a four-backtick example, around a three-backtick block, is not the section. The same rule applies to the `Lane:` line and the end of the interface section.
- Every argument that starts with `-` and is not `--dry-run` (or `--version` as the only argument) is an unknown flag: `orq: usage:` on stderr and exit 2, before anything is read. `-h`, `-x` and a lone `-` included.
- Every refusal orq builds is exactly three lines. `Refusal::new` turns each line break inside `what`, `why` or `next` into a single space, after trimming each line and dropping blank ones, so a multi-line detail (such as a TOML parse error) stays on its `Why:` line. `Refusal::verbatim` is unchanged: a tool's refusal is still kept as text.

Criteria added:

25. An item whose only `## Frozen interface` line sits inside a code block nested in a four-backtick fence, and one inside a tilde fence, are refused on the behavior lane with `orq refused: item <id> has no frozen interface`; a real section after a closed nested fence is still found.
26. `orq run <project> -h --dry-run`, `orq run <project> 002 -x --dry-run` and `orq run <project> - --dry-run` exit 2 with stderr starting `orq: usage:`, nothing on stdout, and the fake `shipcraft` records no run.
27. `Refusal::new` with a `why` of several lines, blank lines and indents gives exactly three lines whose `Why:` line holds the parts joined by single spaces; `orq run` on a project whose `.shipcraft.toml` is `[roles` (unclosed) exits 1 with exactly three lines on stderr, the first `orq refused: .shipcraft.toml failed`.

These three criteria add 3 cases, one each, for 37 in all: criterion 25 in `crates/orq-adapter-item-files/tests/fences.rs`, criteria 26 and 27 in `crates/orq-cli/tests/short_flags.rs` (the case for 27 checks both `Refusal::new` and the binary).

## Review round 2 (PR #8, one Blocking finding)

- `ItemSpec::new` trims the interface it is given, as the frozen accessor promises ("the section's text, heading excluded, trimmed"): `interface()` returns the text without leading and trailing whitespace, whoever built the item. A blank interface stays `Some("")` and is refused on the behavior lane as before; `None` stays `None`.

Criterion added:

28. `ItemSpec::new("900", "t", Lane::Behavior, Some("\n  fn run();\n\n"))` gives `interface()` equal to `Some("fn run();")`; `Some("  \n ")` gives `Some("")`; `None` gives `None`. One case, in `crates/orq-core/tests/item_spec.rs`, for 38 in all.

Expected size: 34 test cases, under the limit of 40, by this budget (cases per criterion). In `orq-core`: 1 for each of 1, 3, 4, 6, 7 and 8, and 2 for each of 2, 5 and 9, which makes 12. In `orq-adapter-shipcraft`: 1 for each of 10 to 13 and 15, and 2 for each of 14 and 16, which makes 9. In `orq-adapter-item-files`: 1 for each of 17 and 18, and 2 for each of 19 to 21, which makes 8. In the `orq` binary: 1 for 22 and 2 for each of 23 and 24, which makes 5. The sub-cases a criterion lists go inside its cases, and its boundary cases go inside its budget. The RED may move a case between criteria but may not pass 36 in all, and drops no criterion to fit. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports; the split is then decided before a new RED: criteria 10 to 24 (the adapters and the binary) move to a follow-up item, and this item keeps 1 to 9.
