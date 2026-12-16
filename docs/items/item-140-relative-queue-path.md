# Item 140: A relative queue file path works from inside a project

Lane: behavior
Area: cli, item-files, queue
Branch: item/140-relative-queue-path
Fixes release: shipcraft-orchestrator-v0.4.0

This is a fix of shipped behavior: item 024 takes the working directory for a part of the path the person gave. The RED runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.4.0`.

What changes: from inside a listed project, or its `.orq` folder, `shipmaster status ../queue/q.toml` reads the file when the file is outside every project. Today it is refused as inside that project, and only the absolute path works. The same holds for every command that takes a queue file.

What does not change: a path that names anything inside a project on its way is refused, with the same three lines. That covers a link, a linked folder and a folder the path leaves again with `..`, when the link or folder is itself inside the project. L1 and L5 say what this does not catch. An absolute path is judged as today.

Order and release: any time. It needs no other item, and no mechanical pre-item.

Status: draft by Claude, 2026-12-16. The pre-RED gate passed on 2026-12-16, in a scratch clone at 865b017: at the RED 3 of the 5 cases fail, in every row, and the controls 4 and 5 pass, in every row; at the GREEN the whole workspace suite passes (1,586 cases), with no existing test file changed. Every row of the cases, every path of L1, L4 and L5 (the macOS spelling on macOS), and every size below was run or measured there.
- choice 1: the working directory's own folders stop being places of a relative path. The system starts such a path at the working directory and never looks up the names above it. So they say nothing about where the path leads. One gap that exists today, a working directory that a session moved, stays (L4). Two more gaps exist today outside a project, and their refusal from inside one goes away (decision (c)).
- choice 2: every name in the path as given stays a place, and `..` is applied after links, as the system does. Removing `name/..` from the text first would be wrong: `name` can be a link, or a session can replace it with one (fact 5).
- choice 3: a path that names a project folder itself and leaves it, such as `../proj/../queue/q.toml` or `<D>/proj/../queue/q.toml`, is still refused, as today (decision (a)). The same holds for `<project>.orq`.
- choice 4: the fix is in the reader, `QueueFile`, which every command calls. No command changes.
- choice 5: the release is the first tag that holds the code, as in item 136. No time of the first report is recorded, so there is no `--reported-at`.

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 3: keep the refusal of a path that names the project folder and leaves it at once, against accepting it. The file is outside, and replacing the project folder itself needs a write outside it, which a session should not have (not measured), so accepting looks safe. It is a wider change: it touches absolute paths and the `--notify` check, which share the rule. The way out is simple: give the path without the project's name. The refusal kept is only partial: on a volume that ignores letter case, another spelling of the folder's name is not caught (L5).
- (b) choice 5: `shipcraft-orchestrator-v0.4.0`, which first holds the code, against `shipcraft-orchestrator-v0.5.0`, the first release with a command that reads a queue file (`run --queue`, item 026).
- (c) choice 1: accept that the paths of L1 and L5, refused today from inside a project only because of the working directory, are then read, as they already are from outside. The alternative is to catch them everywhere, in an item of its own: it also changes absolute paths.

Sources: items 024 (choice 7, criteria 10, 11 and 19), 026, 028, 030 and 136; `docs/specs/spec-05-queue-and-limits.md`.

## Discovery card

- Problem:
  - A person who works in a project and types `shipmaster status ../queue/q.toml` is told that the queue file is inside the project, and to move it. The file is already outside, so the advice is wrong.
- Success signal:
  - From inside a project, each command gives the same output and exit code for `../queue/q.toml` as for the file's absolute path.
  - Every path refused today because it names something inside a project is still refused, except the paths of L1 and L5.
- Out of this item:
  - paths that name a project folder and leave it (decision (a));
  - chains of links, and two spellings of one folder (item 024's Limits; L1 and L5 say what changes for them from inside a project);
  - the place of a `--notify` program: it must be absolute, so it has no working directory;
  - the text of the refusal.
- Process:
  - RED: one new test file. It needs no stub and changes no product file. It runs `cargo fmt` and clippy first, then the `--fix` command above.
  - GREEN: one commit. It stops above 694 added product lines.
  - The session that runs the item adds the record of this defect to `docs/escapes/`, in a docs PR of its own, with the id `A1-item140`, severity wrong_result, probe sha 865b017 (in the README's 12-digit form) and PR final sha `none (found on main)`. Fact 2 is the reproduction.

## Measured for this item

Read and run at 865b017. `<D>` is a folder with `proj` (listed as `p1`), `p2` and `queue/q.toml`.

1. The cause. `check` makes the path absolute with `std::path::absolute`, which puts the working directory in front and keeps `..` (`crates/shipmaster-adapter-item-files/src/queue_file.rs`). `component_places` then gives a place for every name, so `<D>/proj/../queue/q.toml` has the place `<D>/proj`.
2. From `<D>/proj`, `status ../queue/q.toml` ends with exit 1 and `<D>/proj is inside <D>/proj`. Its code is `QueueFileInsideProject`. The absolute path ends with exit 0.
3. The same refusal came from `status`, `status --json`, `pending`, `pending --json`, `answer`, `watch`, `close`, `queue --once`, `run --queue=` and `run --worktree --queue=`. `run --dry-run` never reads the file it is given with `--queue=`, so it is not in the cases.
4. These commands reach `QueueFile::read` in three places: `read_queue` (`crates/shipmaster-app/src/read.rs`: `status`, `pending`, `answer`, `watch`, `close`), `prepare` (`queue.rs`) and `queue_refusal` (`rules.rs`). Afterwards they use `QueueSpec::file()`, the real file's absolute path. So the queue's later reads and its children never see the relative path.
5. Two refusals that must stay. With `proj/deep` a link to `<D>/queue/in`, `deep/../q.toml` reads `<D>/queue/q.toml` through a link a session can change. With `proj/sub` a real folder, a session can replace it with a link, and `sub/../../queue/q.toml` then reads another file.
6. Four wrong fixes were tried, and cases 3 and 4 fail on each (case 5 too, except on the third): removing `name/..` from the text first; no place check for a path with `..`; the check on the real file alone when the path starts with `..`; and a place for the last name only.
7. A refusal names the first project, in byte order of names, that holds a place. So today, from `proj`, `../p2/link.toml` is refused for `p1`, which is not at fault. After the fix it is refused for `p2`.
8. The working directory is the real one, with links resolved. After `cd` into a link to `proj/sub`, the working directory is `<D>/proj/sub`, and `..` is `<D>/proj`.
9. The locked cases of the place check are in `queue_file.rs` (criteria 10 and 11 of item 024) and `queue_file_relative.rs` (criterion 19, a bare file name that is a link inside the project). None gives a path with `..`. All pass at the GREEN.

## Behavior

In step 1 of item 024's Behavior, the places of the queue file become:

1. The file's canonical path, as today.
2. Then one place for each name in the path as given, from the last to the first. A place is the name's parent, made canonical, joined with the name. `.` and `..` are not names and give no place.
3. For a relative path, parents start at the working directory. The working directory and the folders above it give no place of their own.

All else stays: the folders of each project, the order of the checks, the texts, and `<f>` shown as the person gave it. A working directory that no longer exists gives `<f> does not exist`, as today, since the file is looked up first. A later error reading it is `cannot read <f>: <error>`, as today. Neither has a case.

For an absolute path, and for a `--notify` program, the places are exactly those of today.

### Docs (the GREEN's edit)

`docs/specs/spec-05-queue-and-limits.md`, first bullet of "The queue file", gains at its end: `The path given to a command may be relative, also from inside a project. A path with a name inside a project or its .orq folder is refused, also when it leaves that folder again with ..; item 140 gives the rule and its limits.`

## Frozen interface

No public name, argument, result, code or text changes. The tests call the program only, with `Command::current_dir`. The texts they check are today's:

```
shipmaster refused: queue file <f> is inside <d>
Why: <p> is inside <d>, the folder of project <n> or its .orq folder, which agent sessions of shipmaster run can write; a session could change the queue, its limits or its flags
Next: move the queue file outside every project folder and every project's .orq folder, then run again
```

`<f>` is the path as given, `<d>` the folder's and `<p>` the place's absolute path. A refusal of `status` without `--json` is on stderr, with exit 1 and an empty stdout. With `--json` it is a JSON document on stdout, as today; no case checks that text.

## Acceptance criteria (countable)

All in `crates/shipmaster-cli/tests/queue_relative_path.rs` (new). Under `cargo test` the cases of one file share one process, so a case of the adapter could not change the working directory safely.

The fixture, under a canonical temporary root `<D>`:
- `p1` and `p2`: git repositories on `main` with one commit, which holds `.shipcraft.toml` (the text of `crates/shipmaster-cli/tests/fixtures/shipcraft.toml`) and no item file. `p1/sub` is a folder.
- `p1.orq/item-901` and `other`: plain folders. `queue/in` is a folder.
- `queue/q.toml` lists `p1` as `../p1` and `p2` as `../p2`, with no entry.
- Fake `gh`, `codex`, `claude` and `shipcraft` on the PATH record each call and exit 97. `SHIPMASTER_SESSION` and `ORQ_SESSION` are not set.

Cases:

1. `each_command_reads_the_file_as_by_its_absolute_path`: from `p1`, each command below runs with `<D>/queue/q.toml`, then with `../queue/q.toml`. The two outputs (exit code, stdout, stderr) are equal, and the exit code is the one given. No fake is called. Fails at RED, in each command.

   | Command | Exit |
   |---|---|
   | `status Q`, `status Q --json` | 0 |
   | `pending Q`, `pending Q --json` | 0 |
   | `answer Q abc hold` (no such entry) | 1 |
   | `watch Q p1 901` | 0 |
   | `close Q p1 901 --pr=1` (nothing known of 901) | 1 |
   | `queue Q --once` | 0 |
   | `run . 901 --worktree --queue=Q` (no item file) | 1 |

   For the three that exit 1, the case also checks that the absolute path's stderr does not hold `queue file`, so that a refusal of the file cannot pass for the expected one.

   Plain `run . 901 --queue=Q` is left out: it reads the file as the `--worktree` row does, but then calls `shipcraft status`, so it would break "no fake is called".
2. `the_working_directory_is_no_place_of_the_path`: `status` gives the output it gives from `other` with `../queue/q.toml`, exit 0. Fails at RED, in each row.

   | Working directory | Path |
   |---|---|
   | `p1` | `../queue/q.toml` |
   | `p1` | `./../queue/q.toml` |
   | `p1` | `../other/../queue/q.toml` |
   | `p2` | `../queue/q.toml` |
   | `p1/sub` | `../../queue/q.toml` |
   | `shortcut`, a link in `<D>` to `p1/sub` | `../../queue/q.toml` |
   | `p1.orq/item-901` | `../../queue/q.toml` |
3. `later_faults_and_the_right_project_are_named`: `status` from `p1`. Fails at RED, in each row: today all four are refused with `<p>` and `<d>` `p1`.
   - `../queue/bad.toml`, which lists `p1` and has `[limits]` with `sessions = 3`: `shipmaster refused: queue file ../queue/bad.toml is not valid`, `Why: limits.sessions is 3; it must be from 1 to 2`, `Next: fix the queue file and run again`.
   - `../p2/link.toml`, a link to `queue/q.toml`: inside, with `<p>` `p2/link.toml`, `<d>` `p2` and `<n>` `p2`.
   - `../p2/../queue/q.toml`: inside, with `<p>` `p2`, `<d>` `p2` and `<n>` `p2`.
   - `../p1.orq/../queue/q.toml`: inside, with `<p>` `p1.orq`, `<d>` `p1.orq` and `<n>` `p1`.
4. `a_relative_path_that_names_something_in_a_project_is_still_refused`: `status`, with the exact three lines and `<n>` `p1`. The links: `p1/link.toml` to `queue/q.toml`, `p1/dir` to `queue`, `p1/deep` to `queue/in`, `queue/via.toml` to `p1/real.toml`, and `shortcut` in `<D>` to `p1/sub`. The files: `p1/real.toml`, which lists `p1` as `.`, and `p1.orq/q.toml`, with the text of `queue/q.toml`. Control: every row passes at RED.

   | Working directory | Path | `<p>` | `<d>` |
   |---|---|---|---|
   | `p1` | `link.toml` | `p1/link.toml` | `p1` |
   | `p1` | `../p1/link.toml` | `p1/link.toml` | `p1` |
   | `p1/sub` | `../link.toml` | `p1/link.toml` | `p1` |
   | `p2` | `../p1/link.toml` | `p1/link.toml` | `p1` |
   | `p1` | `../shortcut/../link.toml` | `p1/link.toml` | `p1` |
   | `p1` | `dir/q.toml` | `p1/dir` | `p1` |
   | `p1` | `../p1/dir/q.toml` | `p1/dir` | `p1` |
   | `p1` | `deep/../q.toml` | `p1/deep` | `p1` |
   | `p1` | `sub/../../queue/q.toml` | `p1/sub` | `p1` |
   | `p1` | `../p1/../queue/q.toml` | `p1` | `p1` |
   | `other` | `../p1/../queue/q.toml` | `p1` | `p1` |
   | `other` | `../p1.orq/../queue/q.toml` | `p1.orq` | `p1.orq` |
   | `p1/sub` | `../real.toml` | `p1/real.toml` | `p1` |
   | `p1` | `../queue/via.toml` | `p1/real.toml` | `p1` |
   | `p1.orq/item-901` | `../q.toml` | `p1.orq/q.toml` | `p1.orq` |
5. `absolute_paths_are_read_as_before`: `status` from `p1`, with the links of case 4. Control: passes at RED.
   - `<D>/queue/q.toml` and `<D>/other/../queue/q.toml` give one and the same output, exit 0.
   - Refused as inside `p1`, project `p1`: `<D>/p1/../queue/q.toml` (`<p>` is `p1`), `<D>/p1/sub/../../queue/q.toml` (`p1/sub`) and `<D>/p1/deep/../q.toml` (`p1/deep`).
   - From `queue`, `notify.toml`, which is `q.toml` with the run flag `--notify=<D>/p1/../queue/n`, is refused as not valid: ``Why: run.flags has `--notify=<D>/p1/../queue/n`, a program inside <D>/p1, the folder of project p1 or its .orq folder``.

If decision (a) goes the other way, the rows with `../p1/../`, `../p1.orq/../`, `../p2/../`, `<D>/p1/../queue/q.toml` and the `--notify` row change before the RED.

| Boundary | Cases |
|---|---|
| Each command that takes a queue file | 1 |
| Working directory in a project, below it, in its `.orq`, through a link | 2 |
| Outside, against a link, a linked folder or a real file inside | 2, 4 |
| `..` after a link, after a real folder, after the project folder | 4, 5 |
| One project and another | 2, 3, 4 |
| Relative against absolute | 1, 5 |

### Locked cases the change could affect

None changes: the whole workspace suite passes at the GREEN with no existing test file touched. The closest are `queue_file.rs` and `queue_file_relative.rs` of `shipmaster-adapter-item-files` (fact 9), and in `shipmaster-cli` the files that read a queue file or set a working directory.

## Limits and open points for later items (not tested here)

- L1: a link outside every project that leads into one, followed by `..`, is not caught. Nor is a link outside to a link inside. It is item 024's limit on chains of links. From outside a project, and by absolute path, both are read today. From inside one, they are refused today only because of the working directory, and are read after this item. From `p1`, with the links of case 4 and `queue/chain.toml` a link to `p1/link.toml`: `../shortcut/../../queue/q.toml` and `../queue/chain.toml`.
- L2: `run --dry-run` ignores its `--queue=` file, as today.
- L3: for a path such as `sub/../../queue/q.toml` the refusal says that the queue file is inside the project. Only a name on its way is. The `Why:` line gives the right place.
- L4: a session can move the folder a person's shell stands in, for example `p1/a`, to a place outside every project. `..` then leads from the new place, and `../../queue/q.toml` can read a file the session wrote. Run on main and on the prototype: both accept it, since today's check also reads the new working directory. The absolute path has no such gap.
- L5: on a volume that ignores letter case, the refusal of choice 3 holds only for the name of the project's folder, or of its `.orq` folder, as it is on disk. From `other`, `../P1/../queue/q.toml` is read today and after this item. From `p1` it is refused today only because of the working directory, and is read after this item. A name below the folder is caught in any letter case of the folder: `../P1/link.toml` stays refused.

  On macOS one folder also has two spellings that the system keeps apart, `<D>` and `/System/Volumes/Data<D>` (a firmlink; item 024's Limits). A name inside a project is not caught when its place has one spelling and the project's folder the other, also for a link inside the project. An example is `/System/Volumes/Data<D>/p1/link.toml`, with `p1/link.toml` a link to `<D>/queue/q.toml`. By absolute path it is read today and after this item, from any folder. As a relative path (`../` up to the root, then the same names) it is read today from `other`; from `p1` it is refused today only because of the working directory, and is read after this item. With the same spelling on both sides the name is caught, for example when `p1/link.toml` is a relative link, `../queue/q.toml`. No case covers this: a portable test cannot build a firmlink.

## Expected size

5 new cases, 2 of them controls (4 and 5); none changed in place. The cap is 24.

Product lines of the gate's GREEN, without tests and docs: 7 added and 5 removed, all in `queue_file.rs`. The limit is 694 added; at 1.44x, 7 is about 10. Tests: 277 lines in one new file. Docs: one line changed in spec-05.
