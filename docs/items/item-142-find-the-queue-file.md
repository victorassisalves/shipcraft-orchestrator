# Item 142: Status and pending find the queue file from the project

Lane: behavior
Area: app, cli, item-files, queue
Branch: item/142-find-the-queue-file

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes:
- `shipmaster queue <file>` adds the path of its file to a list in the person's home folder, `$HOME/.shipmaster/queues`.
- `shipmaster status` and `shipmaster pending`, with no file, use the one listed file that names the project of the working directory. Their output is the one they give for that file's path.
- When no listed file fits, more than one does, or the list cannot be read, they refuse in three lines that say what was looked at.

What does not change: every command with a file given. With no list, an empty list, or inside an agent session that shipmaster started, `status` and `pending` with no file print today's usage line. `queue`, `run`, `answer`, `close` and `watch` never look in the list.

Order and release: any time; items 137 and 140 are on main. Items 143 (`start`) and 144 (`wait`) build on it. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-16. The pre-RED gate passed on 2026-12-16, in a scratch clone at cf5dd34, on macOS: at the RED 11 of the 14 cases fail and the controls 12, 13 and 14 pass, in every row of cases 4 to 14 (cases 1 to 3 stop at their first assert, so there only that one was seen to fail); at the GREEN the whole workspace suite passes (1,618 cases), with the two test helpers below changed and no case changed. Every row of the cases, every text of the refusals and the sizes were run or measured there. Facts 1 to 8 were first measured with an earlier prototype; the gate measured 1 to 5, 7 and 8 again, 4 and 7 at 31f288c.
- choice 1: the list holds paths only, one for each line. It cannot carry a flag or a program.
- choice 2: only commands that read use the list. A command that starts or changes something keeps a typed path (decision (a)).
- choice 3: each listed file is read again by `QueueFile::read`, with all its checks. So a listed file inside one of its own projects is refused, as today.
- choice 4: two files that fit are refused and both are named. A line that someone adds then gives a refusal and not another file, but only while the right line is there and its file can be used (L1, decision (g)).
- choice 5: a queue file with a project that holds the list is neither recorded nor used, since the sessions of that project could write the list. The rule looks only at the projects the file names. With a `HOME` inside a project, a file that names only other projects is still recorded and used, and the sessions of the project that holds the list can then choose the file shown for the others (L1). For a file that the rule leaves out, only the typed path works: `shipmaster queue <file>` starts its items and does not add it.
- choice 6: the path is recorded before the queue lock and before the signal handlers. So a queue that its lock then refuses is recorded too. The path is right in both cases.
- choice 7: a list that cannot be written never stops a queue. It prints one line on stderr. Standard output and the exit code stay.
- choice 8: a list with more than one hard link is an error, as for the queue file: the other name could be inside a project.
- choice 9: `HOME` alone says where the list is. There is no other variable and no flag.

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 2: which commands may find the file by themselves. Recommended: only those that read. The other way is to let `queue`, and later `start`, find it too: shorter for an agent, but the list would then decide what runs.
- (b) choice 9: where the list is. Recommended: `$HOME/.shipmaster/queues`, a plain file a person can read and edit. The other way is `~/.config/shipmaster`.
- (c) a list with no match. Recommended: a refusal that says what was looked at. The other way is the usage line in every case, which gives no reason.
- (d) how far to trust the list. Recommended: as far as the queue file itself, since a process that can write the home folder can change both. `pending` prints a `run:` command with the flags of the file it read, so a planted file can put a flag in a command that a person or an agent then copies. `status` and `pending` also start git, and `pending` can start `shipcraft`, in the projects that file names (fact 6, L1). The other way is to measure first whether an agent's own file tools can write in the home folder.
- (e) two locked test files change in place: the list of allowed writes in `fixtures/write_set.rs`, and no `HOME` in the helper of `program_name.rs`. No asserted text changes. Recommended: accept it. The other way is that only `start` (item 143) writes the list, which leaves out the queues started by hand.
- (f) choice 5: the stderr line also comes when the file is not recorded because its project holds the list, at each start of that queue. Recommended: say it, since `status` with no file will not find it. The other way is silence.
- (g) one file fits and another line cannot be used. Recommended: run with the file that fits and say nothing, since the output names that file and an old line of a deleted file would otherwise warn at every call. The cost: while the right file has a typing error, another listed file of the same project is shown instead (L1). The other way is one stderr line that names the first line that cannot be used.

Sources: items 024, 028, 030, 053, 067, 068, 082, 097, 125 and 140; ADR-011; ADR-012; `docs/specs/spec-04-cli.md`; `docs/specs/spec-05-queue-and-limits.md`.

## Discovery card

- Problem:
  - An agent session that manages the items of a project has to ask the person for the queue file's path before it can read the queue. The file is outside the project on purpose, and nothing in the project names it.
- Success signal:
  - After one `shipmaster queue <file>`, `shipmaster status` typed in any folder of a listed project shows that queue. Its first line gives the file's path, for the commands that need it typed.
- Out of this item:
  - `watch` with no path, and `start` with no path;
  - removing lines from the list by a command;
  - a command that adds a file without starting its queue.
- Process:
  - Pre-RED gate in a scratch clone (done): the 14 cases as tests, each "Fails at RED", the sizes, and one full run of the GREEN state. Its GREEN was not built for Windows or run on Linux: the CI does both.
  - Every test run of the RED and the GREEN sets `HOME` to an empty scratch folder, and `CARGO_HOME` and `RUSTUP_HOME` to the real ones. At the end that folder must still be empty: a file there means that a test writes to the person's home.
  - The GREEN makes one commit and stops above 694 added product lines.

## Measured for this item

Run on main's program, on the earlier prototype and on the gate's GREEN, with scratch projects and a scratch `HOME`.

1. Today `status` and `pending` with no file print the usage line and exit 2. With `--json` they print the `shipmaster-error` document with the code `usage`.
2. `QueueSpec::file()` is the canonical path. `shipmaster queue ../queue/q.toml` and a link to the file both record `<D>/queue/q.toml`.
3. `status` and `pending`, as text and with `--json`, start from that canonical path. So their bytes are the same with the path and without it. This was compared in the eight folders of case 5.
4. At the GREEN with the two test helpers as on main, the cases that fail are the three of `queue_symlinked_refs.rs` and `symlinked_queue_folder_refuses_orq_queue_and_orq_run_queue` of `run_symlinked_writes.rs`, and, with a filled list, the one of fact 5. The four say that the queue wrote outside spec-04's list. With the change of `fixtures/write_set.rs` below they pass, at RED too.
5. No test writes to the `HOME` it inherits: the scratch `HOME` was empty after the full run. With a filled list in the inherited `HOME`, one case fails, `every_usage_line_names_shipmaster` of `program_name.rs`, since its helper keeps that `HOME`. It would pass in the CI and fail on the machine of a person who uses the list. With the change below the whole workspace suite passes with a filled list, and that list's bytes stay.
6. The `run:` line of `pending` holds the file's `[run] flags`. With a listed file that has `--notify=/tmp/x`, `pending` with no path printed `… --notify=/tmp/x …`. `pending <file>` does the same today. Both commands also start git, to read, in each project the file names, and `pending` can start `shipcraft report` there (item 138). With `core.fsmonitor` set to a program in such a project's git config, neither command started it; no other setting was tried.
7. Twelve queues started at once, five times, on a list whose last line had no newline: every line was kept, whole and once, and no queue printed on stderr.
8. While another process holds the list's lock, a queue waits about 1 s, prints the stderr line and goes on. A read does not wait.
9. Read, not run: `QueueFile::read` refuses every queue file on Windows, since it cannot read the link count there. So nothing is recorded there. The entry layer and the OS-specific rules of `shipmaster-arch` pass at the GREEN with no change.

## Behavior

In this file `<list>` is `<home>/.shipmaster/queues`, with `<home>` as `HOME` gives it, and `<file>` is the queue file's canonical path. In the new texts each path loses its control characters (but tab), as in the queue's lines.

### The list

- UTF-8 text. One absolute path for each line, and nothing else. At most 64 KiB (65,536 bytes).
- A reader splits it at each newline, drops one carriage return before it, and skips empty lines. It trims nothing else and knows no comments.
- The home folder is `HOME` when it is an absolute path of an existing folder. With any other value, or none, there is no list: nothing is written, and nothing is printed about it.
- No folder `.shipmaster`, or no file in it, is an empty list.

### `shipmaster queue`, with or without `--once`

1. Its checks come first, as today: usage, the agent session, the queue file, `--notify`. A queue refused there records nothing.
2. Then it adds its file to the list, once: before the signal handlers and the queue lock.
   - When a line has the path already, it takes no lock and writes nothing.
   - Otherwise it makes `.shipmaster` with mode 0700 when it is missing, opens the list, made with mode 0600 when it is missing, takes an exclusive lock on it (20 tries, 50 ms apart), reads it again, and appends the path and a newline, as one text. When the last line has no newline, that text starts with one. A write that fails can leave a part of it (L11).
   - The modes of a folder or a file that exists stay.
3. Then it goes on as today, also when step 2 failed. A failure prints one line on stderr (below).

### `status` and `pending` with no file

1. Any usage error of today stays one: an unknown flag, two files.
2. `SHIPMASTER_SESSION` or `ORQ_SESSION` is set (an empty value counts, as today), there is no list, or it is empty: today's usage answer, exit 2. Inside a session the list is not read at all.
3. The list cannot be read: refusal A.
4. Each line is judged. It cannot be used when it is not an absolute path, when `QueueFile::read` refuses it, or when one of its projects holds the list.
5. A usable file fits when the working directory is one of these folders, or is below one, for a project it names: the project's path, `<path>.orq`, and the folder `<path>.orq` points to when it is a link. The working directory is compared as a canonical path. The deepest project is not preferred: in a project inside another one, the files of both fit, and the answer is refusal C.
6. Files that fit are counted by `QueueSpec::file()`. So two lines that lead to one file count once.
   - One: the command runs as if that path had been typed, also when other lines cannot be used. `QueueFile::read` reads it again.
   - None: refusal B. Two or more: refusal C.

A project holds the list when the list's path, with the links of `HOME` resolved, is below one of the three folders of step 5.

`<cwd>` in the refusals is the canonical working directory. One that no longer exists fits no project: refusal B with `.` for `<cwd>`. It has no case; the gate ran it, and a working directory reached through a link.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`: the bullets of `status`, `pending` and `queue`; the stderr line and the exit codes in their sections; and in "What shipmaster writes", a bullet for `$HOME/.shipmaster/` (0700) and `$HOME/.shipmaster/queues` (0600), written by `shipmaster queue` only. The last bullet there (links) names both.
- `docs/specs/spec-06-environment-contract.md`, point 3: a bullet in its list for the home folder: `$HOME/.shipmaster/queues` and its folder, written by `shipmaster queue` only.
- `README.md`, the command list: `queue` adds its file to the list; `status` and `pending` find the file with no path inside a listed project.
- `docs/specs/spec-05-queue-and-limits.md`, section "The queue file": who writes the list, who reads it, that no session gets a path from it, and L1.

## Frozen interface

```rust
// shipmaster_adapter_item_files
#[derive(Debug, Clone)]
pub struct QueuePaths { /* private */ }
impl QueuePaths {
    pub fn new(home: &Path) -> QueuePaths;                      // touches nothing
    pub fn file(&self) -> &Path;                                // <home>/.shipmaster/queues
    pub fn add(&self, queue: &Path) -> Result<bool, ToolError>; // true: a line was added
    pub fn read(&self) -> Result<Vec<PathBuf>, ToolError>;      // the lines in order, repeats kept; [] with no list
}
// shipmaster_app::find (new module)
pub fn home_folder(home: Option<OsString>) -> Option<PathBuf>;  // the rule of HOME above
pub fn queue_file(command: &str, home: Option<&Path>, cwd: &Path, env: &Environment)
    -> Result<Option<PathBuf>, Refusal>;                        // None: print the usage line
// shipmaster_app::queue
impl PreparedQueue { pub fn record(&self, home: Option<&Path>) -> Option<String>; } // the stderr line
```

- `add` and `read` fail with `ToolError::Failed`, whose `what` is `queue list` and whose `detail` is a text of the table below. `add` takes the path as given. That a project holds the list is judged in the app, before `add`. The app also drops the control characters, so a `detail` has its paths as given.
- The entry point reads `HOME` (`var_os`) and the working directory and passes them in. `<command>` is `status` or `pending`.
- RED stubs: the names above. `new` and `file` are real. `add` gives `Ok(false)`, `read` gives `Ok(vec![])`, `home_folder` gives `None`, `queue_file` gives `Ok(None)` and `record` gives `None`. The entry point calls none of them yet. The two helpers below change in the RED.

The refusals, exit 1, each with the code `refused` and no `args`. Without `--json` they are on stderr. With `--json` they are the `shipmaster-error` document on stdout, as today. `<file>` in a `Next:` line is the literal word.

A:
```
shipmaster refused: the list of queue files <list> cannot be read
Why: <why>
Next: give the queue file's path: shipmaster <command> <file>; or fix the list
```
B:
```
shipmaster refused: no queue file in <list> names the project of <cwd>
Why: it lists <n>, and <m> cannot be used
Next: give the queue file's path: shipmaster <command> <file>; if the list does not have it, shipmaster queue <file> adds it, and also starts its items
```
`<n>` is the number of lines that are not empty, repeats included, and `<m>` how many of them cannot be used. When `<m>` is not 0, the `Why:` line ends with `: <line>: <reason>` for the first of those. `<reason>` is one of:
- `it is not an absolute path`
- the `Why:` text of `QueueFile::read`'s refusal, for example `<line> does not exist`. It is copied as it is, with that reader's own escapes: a `'` in a path is `\'` there, and a plain `'` in the `<line>` before it
- `the folder of project <name> or its .orq folder holds the list`

C. Each `<path>` is a file's canonical path (`QueueSpec::file()`), once, at the place of the first line that leads to it. So, with a line that leads there through a link, a `<path>` can be one that no line holds (L12). `<n>` is the number of those files:
```
shipmaster refused: <n> queue files name the project of <cwd>
Why: <list> holds <path>, <path>
Next: give the one you mean: shipmaster <command> <file>; or remove every line that leads to the old one from the list
```

The stderr line of `shipmaster queue`:
```
shipmaster queue: cannot add <file> to <list>: <why>; status and pending need its path
```

`<why>` in A and in the stderr line. `<folder>` is `<home>/.shipmaster`.

| `<why>` | When | `read` | `add` |
|---|---|---|---|
| `<folder> is a symlink`, `<list> is a symlink` | also when it leads nowhere | yes | yes |
| `<folder> is not a folder` | | yes | yes |
| `<list> is not a regular file` | a FIFO, a folder; it is never opened | yes | yes |
| `<list> has <n> hard links` | more than one | yes | yes |
| `<list> is larger than 64 KiB` | | yes | yes |
| `<list> is not UTF-8 text` | | yes | yes |
| `cannot read`, `cannot open`, `cannot lock`, `cannot write <list>: <error>`; `cannot read`, `cannot create <folder>: <error>` | any other error of the system | yes | yes |
| `the path is not UTF-8`, `the path holds a control character` | a tab too; judged first | | yes |
| `<list> is full, it holds at most 64 KiB` | the new line would pass 65,536 bytes | | yes |
| `another process holds the lock of <list>` | after the 20 tries | | yes |
| `the folder of project <name> or its .orq folder holds the list` | from the app, in the stderr line only | | |

Unchanged: `prepare`, `Environment`, `read::status`, `read::pending`, every usage text (L5), every JSON document, `RefusalCode::ALL`, and every exit code.

## Acceptance criteria (countable)

In `crates/shipmaster-adapter-item-files/tests/queue_paths.rs` (new), each case with its own home folder:

1. `the_first_add_makes_a_private_list_and_the_second_writes_nothing`: with no `.shipmaster`, `add` gives `true`, the folder has mode 0700, the file 0600, and its bytes are the path and a newline. `read` gives that path. A second `add` of the path gives `false`, with the same bytes and the same modification time; it does so also while the test holds the list's lock. A second path goes after the first. A folder that exists with mode 0755 keeps it. Fails at RED: the first `add` gives `false`. The second `add` and the kept mode hold at RED too.
2. `adds_at_once_keep_every_line`: a list whose one line has no newline, then eight threads, each with its own `QueuePaths` and its own path, start together. All give `true`; the list has the first line and the eight, each whole and once. While the test holds the lock, an `add` of a new path fails with the lock's text and changes nothing, and `read` gives the lines. Fails at RED.
3. `a_list_that_is_no_plain_file_is_an_error`: the exact `detail`. Nothing is written, also where a link leads. Fails at RED: both give `Ok`.
   - For `read` and for `add`: `.shipmaster` a link to a folder; `.shipmaster` a file; the list a link to a file, a link that leads nowhere, a FIFO (the call returns within 5 s), a folder, a file with two hard links, a file of 65,537 bytes, and a file that is not UTF-8.
   - For `add` only: a path with a tab; a list with room for one byte less than the new line. With room for exactly the line, `add` gives `true`, and the list has 65,536 bytes.

In `crates/shipmaster-cli/tests/find_queue_file.rs` (new). The fixture, under a canonical temporary root `<D>`: `home` (the `HOME` of each command); `p1` and `p2`, git repositories on `main` with one commit; `p1/sub`, `p1.orq/item-x` and `other`, plain folders; `p2.orq`, a link to the folder `p2-trees`, which holds `item-x`; `queue/q1.toml` names `p1`, `queue/q2.toml` names `p2`, and `queue/both.toml` names both, all with no entry. Fake `gh`, `codex`, `claude` and `shipcraft` record each call and exit 97; none is ever called. The session markers are unset but where a case sets one.

4. `queue_records_its_canonical_path_once`: from `other`. Fails at RED: there is no list.
   - `queue ../queue/q1.toml --once`, then `queue <D>/queue/q1.toml` without `--once`, then `queue <D>/queue/link.toml --once`, with `link.toml` a link to `q1.toml`: each exits 0 with an empty stderr, and the list is one line, `<D>/queue/q1.toml`.
   - In a new home, with `q2.toml.orq` a link to a folder: `queue` is refused by its lock, with today's three lines alone on stderr (at RED too), and the list has the path.
   - In a new home: an invalid file, a file whose `--notify` program does not exist, and `q1.toml` with each session marker are refused as today, and no `.shipmaster` is made. This part passes at RED.
5. `status_and_pending_find_the_file_of_the_project`: the list has `q1.toml` and `q2.toml`. `status`, `status --json`, `pending` and `pending --json` give the same exit code 0, stdout and stderr with no path as with the file's path. Fails at RED, in each row: exit 2.

   | Working directory | File |
   |---|---|
   | `p1`, `p1/sub`, `p1.orq`, `p1.orq/item-x` | `q1.toml` |
   | `p2`, `p2.orq`, `p2.orq/item-x`, `p2-trees` | `q2.toml` |
6. `no_match_says_what_was_looked_at`: refusal B, exact, for `status` and for `pending`. Fails at RED, in each row: exit 2.

   | Working directory | Lines | `<n>`, `<m>` | Reason shown |
   |---|---|---|---|
   | `p1` | `q2.toml` | 1, 0 | none |
   | `other` | `q1.toml`, `q2.toml` | 2, 0 | none |
   | `p1` | a missing file, `q2.toml` | 2, 1 | `<line> does not exist` |
   | `p1` | `q2.toml`, a file with `[limits]` and `sessions = 3` | 2, 1 | `limits.sessions is 3; it must be from 1 to 2` |
   | `p1` | `queue/q1.toml` (relative), an empty line, a missing file, `q2.toml` | 3, 2 | `it is not an absolute path` |

   Each row also with `--json`: the document on stdout has the code `refused`, the command's name and the three lines, and stderr is empty.
7. `two_files_for_one_project_are_refused`: from `p1`, the lines `link.toml` (a link to `q1.toml`), `both.toml`, `q1.toml`: refusal C, exact, with 2 files, `<D>/queue/q1.toml` and then `<D>/queue/both.toml`, as text and as JSON. From `p2`, the same list runs with `both.toml`. The lines `q1.toml`, `link.toml`, `q1.toml` run with `q1.toml`. With `q1.toml` and a file that names only the folder `p1/sub`: from `p1/sub`, refusal C with both, and from `p1` the command runs with `q1.toml`. Fails at RED.
8. `one_match_runs_beside_lines_that_cannot_be_used`: a relative line, a missing file, an invalid file, then `q1.toml`, with a carriage return at the end of each line: from `p1`, the exit code, stdout and stderr of `status <D>/queue/q1.toml`, so nothing names the lines passed over. The same when the invalid file names `p1` too, with `wip = 9` (L1). Fails at RED.
9. `a_list_that_cannot_be_read_is_refused`: refusal A, exact, for `status` and `pending`, as text and as JSON, with the list a link, a FIFO and a file of 65,537 bytes. `status <D>/queue/q1.toml` still exits 0, at RED too. Fails at RED.
10. `a_file_whose_project_holds_the_list_is_neither_recorded_nor_used`: four layouts: the home folder is in the project; it is the project's `.orq` folder; the project's `.orq` is a link to it; `HOME` is a link, outside the project, to a folder in it. `queue --once` prints the stderr line, exact, and the list is not made; its exit code is 0 (the last two hold at RED too). With the path put in the list by the test, `status` from the project gives refusal B with that reason. With `q1.toml` and a file that names `p1` and such a project, `status` from `p1` runs with `q1.toml`. Fails at RED: no line, and exit 2.
11. `a_list_that_cannot_be_written_never_stops_the_queue`: `queue --once`, with `.shipmaster` a link, the list a FIFO, the list full, and the list's lock held by the test: the exact stderr line, and the exit code and stdout of the same command in a home with a good list. The list's bytes do not change. With mode 0400 and the path already there, stderr is empty, at RED too. Fails at RED: no line.

Controls, which pass at RED:

12. `with_no_list_the_usage_line_stays`: `status` and `pending`, as text and as JSON, from `p1`: exit 2 and today's exact bytes. `HOME` unset, empty, a relative path that exists (with a list in it that names `q1.toml`), a path that does not exist, and a file; a home with no `.shipmaster`, with an empty `.shipmaster`, with an empty list, and with a list of empty lines. With `HOME` unset, `queue --once` exits 0 with an empty stderr.
13. `a_session_gets_no_path`: with a list that fits, each marker, with a value and empty, as text and as JSON: the usage answer of case 12, and the file's path is not in the output. The same with a list that is a FIFO. With the path typed, `status` still works inside a session, as today.
14. `the_other_commands_keep_a_typed_path`: from `p1`, with a list that fits: `queue`, `queue --once`, `answer`, `answer x hold`, `close`, `close p1 901 --pr=1`, `watch`, `watch p1 901`, `run . 901 --queue=` and `run . 901 --worktree --queue=`, and also `status --bogus`, `pending --bogus` and `status` with two files: exit 2 with today's usage line.

### Locked test files changed in place

No case is added, removed or renamed, and no asserted text changes. Both changes pass at RED.

- `crates/shipmaster-cli/tests/fixtures/write_set.rs`: in the `Queue` lane only, the allowed writes gain `<HOME>/.shipmaster` and `<HOME>/.shipmaster/queues`. Without it four cases fail at the GREEN (fact 4).
- `crates/shipmaster-cli/tests/program_name.rs`: the helper `run` gains `.env_remove("HOME")` (fact 5).

| Boundary | Cases |
|---|---|
| First line, known line, last line with no newline, full | 1, 2, 3 |
| Link, FIFO, folder, hard link, too large, not UTF-8 | 3, 9, 11 |
| In the project, below it, its `.orq`, a linked `.orq`, elsewhere | 5, 6 |
| No file fits, one, two, one through two lines, a project inside another | 5, 6, 7, 8 |
| A line that is missing, invalid, relative, or whose project holds the list | 6, 8, 10 |
| No home, no list, an empty list | 12 |
| Inside a session | 4, 13 |
| Commands that read against the others | 5, 14 |

### Locked cases the change could affect

Beyond the files above, none changes: the gate ran them all (facts 4 and 5). No test reads this repository's `README.md` or spec-06. The closest are `json_errors.rs` and `closed_streams.rs`, which call `status` and `pending` with no path and pass with a filled list in the inherited `HOME`, and `entry_layer.rs`, `app_surface.rs` and `os_specific.rs` of `shipmaster-arch`.

## Limits and open points for later items (not tested here)

- L1: the list is as safe as the queue file. A process that can write the home folder can change both. If it removes the right line and adds a file of its own outside the project, `status` and `pending` show that file, the `run:` line of `pending` holds its flags, and git and `shipcraft report` run in the projects it names, with those projects' own settings (fact 6). While the right line stays and its file can be used, the answer is refusal C. When its file cannot be used (missing, not valid), the other file is the only one that fits, and it runs with no notice about the line that was passed over. Both commands still name the file they read, in the first line or in `file` with `--json`. The same holds for a listed file in a folder that sessions can write, such as a shared temporary folder: keep queue files out of those, as today. With a `HOME` inside a project that Shipmaster runs (a repository of dotfiles, for example), the sessions of that project can write the list, and choice 5 does not stop a line of theirs that names only other projects. The gate ran it: such a file, in the project that held the list, was shown for the other project. Whether an agent's own file tools can write in the home folder was not measured.
- L2: a session can read the list itself where its sandbox lets it read the home folder, or run `status` with the marker removed. It then knows the path, but `queue`, `run`, `answer` and `close` refuse inside a session as before. `shipmaster` gives it no path.
- L3: a git worktree outside `<project>` and `<project>.orq` finds nothing. Only the typed path works there: `shipmaster queue <file>` changes nothing about it, also when the file was not listed.
- L4: a queue file used before this item is found only after its next `shipmaster queue`.
- L5: the usage lines still say `<file>`, as if it were always needed. Their text is in locked files. A later mechanical change can write `[<file>]`.
- L6: no command removes a line. A person edits the file. Lines of scratch queues stay there; once such a file is gone, its line only counts in `<m>`.
- L7: on a volume that ignores letter case, or with the two spellings macOS has for one folder, the places of step 5 can miss, as item 140 says for the queue file. The answer is then refusal B, or a file recorded whose project holds the list.
- L8: on Windows the reader refuses each queue file, so nothing is recorded, and with a list put there by hand `status` gives refusal A with the WSL text. No case runs there. No `cfg` is added outside `shipmaster-platform`.
- L9: an editor that replaces the list while a queue adds a line can lose that line. The next `queue` adds it again.
- L10: the queue file reader also keeps a queue file out of a fourth folder: when the project's `path` is written through a link, the `.orq` folder beside that link. Step 5 and "holds the list" do not look at it, since `QueueSpec` has only the canonical path. Shipmaster puts its worktrees beside the main checkout that git names, not beside the link. So a home folder there is accepted, and a working directory there finds nothing.

- L11: a write that fails part of the way (a full volume), or a queue killed during it, can leave a cut line at the end of the list. The next `shipmaster queue` of that file starts a new line and adds the whole path. The cut line stays, and counts in `<n>` and `<m>`, until a person removes it. The gate ran both, with a limit on the size of a file in place of a full volume.
- L12: several lines can lead to one file through links, and `shipmaster queue` alone can make them: a file that was moved, with a link left at its old name, is recorded under both names. Refusal C shows the file once, with its canonical path. Removing one line is then not enough, so its Next line says to remove every line that leads to the file. A person has to follow the links to find them; giving the path always works.

## Expected size

14 new cases, 3 of them controls (12, 13 and 14); none changed in place, and two test helpers changed. The cap is 24.

Product lines, measured by the gate with `git diff --no-renames --numstat`, without tests and docs, the RED's stubs included: 420 added and 17 removed (`shipmaster-adapter-item-files` 202, `shipmaster-app` 165, `shipmaster-cli` 53). The limit is 694 added; at 1.44x, 420 is about 605. The two test helpers: 9 lines. The new tests: 1,029 lines in two files. Docs: 12 lines added and 7 removed.

## For the desktop app

> Nothing changes for a call that gives the queue file's path, so keep giving it. The app can read `$HOME/.shipmaster/queues` to offer the queue files a person has used: one absolute path for each line, and some may no longer exist. It must not write there.
