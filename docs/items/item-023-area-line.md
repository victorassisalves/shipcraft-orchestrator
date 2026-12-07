# Item 023: An item file declares its areas with an `Area:` line (0.2 Flow)

Area: item-files

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: `ItemSpec` gains the item's declared areas as item 022's `Areas`, with `with_areas` and `areas()`. No parallel type. `ItemSpec::new` keeps its four arguments and gives the whole project.
- choice 2: the `Area:` line follows the `Lane:` rules for position and fences. The key is `Area:` at the start of the line, in that case. Only an unfenced line before the first unfenced `## ` line counts, also one above the title. One leading byte order mark is skipped for this pass.
- choice 3: names are separated by commas. Each name is trimmed with `str::trim`, then lowercased in ASCII. Empty names are dropped, and duplicates too. An empty line, or one with only commas, holds the whole project, as no line does.
- choice 4: a name, after lowercasing, is 1 to 40 of `a` to `z`, `0` to `9`, `-` and `_`, and starts with a letter or a digit. A name `*` alone holds the whole project, as `Areas::named` already says. Any other name refuses the item file, naming the line and the name, with control and invisible characters escaped.
- choice 5: a second `Area:` line in the header refuses the item file, naming both lines. This differs from `Lane:`, where the first line wins (fact 2). It is a reading of spec-05, not its words, and the PR raises it as an open question.
- choice 6: the title check and the `Lane:` pass run first, as today, so a missing title or an invalid `Lane:` is reported before anything about `Area:`.
- choice 7: additive only. Nothing reads the areas yet. No output, prompt, pack, journal row or command changes. No locked test changes.

The file is `docs/items/item-023-area-line.md`, so the branch is `item/023-area-line`.

From spec-05 (the queue, limits and area lock, 0.2 Flow), its "Areas" section ("orq reads that line the way it reads `Lane:`: it trims and lowercases the names and drops duplicates"; "An item with no `Area:` line, or an empty one, holds the whole project"), the 0.2 slicing row for item 023, which this item follows and which is not in the repository (spec-05 says nothing on names, `*`, invalid names or a second line), the roadmap's 0.2 idea "Area lock", ADR-004 (ports and adapters) and ADR-010 (which `ItemFiles` cites for items as Markdown files under `docs/items`), item 003 (the item file: title, `Lane:`, the frozen interface, and the adapter's fence rules), and item 022 (the planner and its `Areas`, choice 8: "item 023 lowercases it"). Items 001 to 020 are on main and released as v0.2.0. Spec-05 and item 022 are merged (25a5609), and main is at b252586, the 0.3.0 release commit. This item branches from there.

Today an item file says nothing about which part of the project it touches. Item 022's planner takes each item's declared areas through `ItemFacts::with_areas`, but nothing fills them, so every item holds the whole project. This item makes the item file the source: one `Area:` line in the header, read by `ItemFiles` into `ItemSpec`.

## Discovery card

- Problem:
  - Two items in different parts of one project cannot run side by side, because no item can say which part it holds.
  - A loose reading of the line would let two items share an area without the lock seeing it: `Journal` and `journal`, `cli ` and `cli`, or a second line that a reader skips.
- Success signal, through `ItemFiles::load` on a temporary project:
  - `Area: journal, cli` gives `areas().names()` equal to `["cli", "journal"]`.
  - `Area:  Journal ,CLI,journal , cli` gives the same two names.
  - No `Area:` line, `Area:` alone, and `Area: *` each give `Areas::whole()`.
  - `Area: item files` on line 2 is refused with the detail ``line 2: area `item files` is not `*` or 1 to 40 ASCII letters, digits, `-` and `_` starting with a letter or digit``.
  - Every file in `docs/items` still loads, and this file gives `["item-files"]`.
- Out of this item:
  - recording the areas in the item lock when a run starts or resumes (item 027);
  - passing them to `ItemFacts::with_areas` and printing them in `orq status` (item 028);
  - a list of known areas per project, and areas derived from the paths an item changes (spec-05's out of scope);
  - any change to how `Lane:`, the title or the frozen interface are read.
- Process: the RED session writes two new test files, `crates/orq-core/tests/item_spec_areas.rs` and `crates/orq-adapter-item-files/tests/item_areas.rs`, and the stub in `crates/orq-core/src/lib.rs`: the private field, its default in `ItemSpec::new`, and `with_areas` and `areas` in full. The adapter's `src/lib.rs` does not change in the RED. No `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml` change: the adapter already depends on `orq-core`, and `Areas` is re-exported from its root. orq runs `shipcraft red` and commits `test: RED for item 023`, or the RED commits the tests, the stub and the lock together.
- Precondition: this file must be in the checkout, as `docs/items/item-023-area-line.md` with its `Area: item-files` line, when the RED runs. Criterion 10 reads it there, and counts at least 21 item files. The GREEN does not edit this file.

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS 27.2.1 with git 2.54.0, rustc 1.99.1 and shipcraft 2.97.0. Main is at b252586; it differs from 25a5609 only in `.release-please-manifest.json`, `CHANGELOG.md` and `version.txt`. Facts 1 to 4 are reads of the checkout. Facts 5 to 9 ran in a scratch copy of the tracked files at b252586 (`git archive`), with its own target folder, deleted afterwards. Nothing ran in the real checkout. No agent, `gh` or `shipcraft` ran.

1. No item file has the line today. None of the 20 files in `docs/items` (001 to 003, 005 to 020, and 022) has a line that starts with `Area:`, in the header or after it. Two have `Lane: mechanical` on line 3 (011 and 014). No file under `crates` holds the text `Area:`, test fixtures included.
2. How the title and `Lane:` are read (`crates/orq-adapter-item-files/src/lib.rs`, `parse` at line 117):
   - the title is the first line, fenced or not, that starts with `# `; with none, the detail is `` no `# ` title line ``, before any other check;
   - the `Lane:` loop feeds every line to `Fences`, skips fenced lines, stops at the first unfenced line that starts with `## `, and reads `line.strip_prefix("Lane:")`, so the key is case-sensitive and must start the line;
   - `Lane: mechanical` above the title counts; `lane: mechanical` and ` Lane: mechanical` (indented) do not, and the lane stays `Behavior`;
   - the first `Lane:` line wins, and the loop stops there: `Lane: behavior` then `Lane: fast` loads as `Behavior` without a refusal;
   - an invalid value refuses with `ItemError::Unreadable { path, detail }`, detail `` lane `fast` is neither behavior nor mechanical ``. A `Lane:` line after the first `## ` is ignored, even an invalid one (locked case `late_lane_is_ignored_but_invalid_header_lane_is_unreadable`);
   - the text comes from `read_to_string`, which keeps a leading byte order mark (U+FEFF). So a file that starts with one and has its only `# ` line on line 1 is refused today with `` no `# ` title line `` (probed).
3. `Areas` from item 022 (`crates/orq-core/src/queue.rs` lines 84 to 131): `Areas::named` drops empty names, gives `Areas::whole()` when any name is `*` or none is left, sorts and drops duplicates. It does not trim or lowercase, and it compares bytes. It accepts any other string, so it checks no character. `Areas` derives `Debug`, `Clone`, `PartialEq` and `Eq`, as `ItemSpec` does, so the field keeps `ItemSpec`'s derives.
4. The refusal is already three lines. `item_refusal` (`crates/orq-core/src/lib.rs` line 485) turns `ItemError::Unreadable { path, detail }` into `orq refused: item file <path> cannot be read`, `Why: <detail>`, `Next: fix the item file and run again`. The locked case `item_errors_become_refusals_before_role_checks` (`crates/orq-core/tests/dry_run.rs` line 285) covers it. `items.load(item).map_err(item_refusal)` runs in two places: `crates/orq-core/src/lib.rs` line 536 (`orq run`, with or without `--dry-run`) and `crates/orq-core/src/worktree.rs` line 152 (the worktree path, a resume included). So the adapter's detail is the `Why:` line, and this item adds no refusal text of its own.
5. The frozen interface compiles, and the stub breaks nothing. With the stub below in `orq-core` and the adapter unchanged, all 449 existing cases of `cargo test --workspace` passed, and `cargo clippy --workspace --lib --bins --locked -- -D warnings` printed nothing. No locked case prints or compares the `Debug` text of an `ItemSpec`. `ItemSpec::new` has 44 calls in 20 test files under `crates/*/tests` and one in the adapter's `src`; none changes.
6. The Behavior below holds in a scratch parser (a second fenced pass in `parse`, like the `Lane:` one, about 40 lines). With it, the same 449 existing cases still passed, and so did the 12 scratch cases of fact 8. `str::escape_debug` turns ESC into `\u{1b}`, U+200B into `\u{200b}` and U+FEFF into `\u{feff}`, leaves `é`, `K` (U+212A) and a backtick as they are, and writes `'`, `"` and `\` as `\'`, `\"` and `\\`. `"\u{212A}".to_lowercase()` is `k`, which is why choice 4 lowercases in ASCII only.
7. This file loads as an item. Saved as `docs/items/item-023-area-line.md` in the scratch copy and loaded with the scratch parser through `ItemFiles::load("023")`, it gave id `023`, lane `Behavior`, this file's title, areas `["item-files"]`, and a frozen interface that starts with this file's Frozen interface code block.
8. The criteria are consistent and fail on the stub. A scratch test asserted every bullet of criteria 1 to 10 as written here, in 12 test functions. With the stub and today's adapter, criterion 1 passed and the other 11 failed. With the scratch parser of fact 6, all 12 passed.
9. `cargo test --workspace` takes about 2 minutes on this Mac; the scratch tests ran in under 1 s.

## Choices

1. The areas live on `ItemSpec`, as item 022's `Areas`.
   - `ItemSpec` gains a private field. `ItemSpec::new` sets `Areas::whole()`. `with_areas(areas)` replaces the field, like `with_path`. `areas()` returns it.
   - Rejected: a fifth argument to `ItemSpec::new`. Its 44 calls in 20 locked test files (and the adapter's one) would all change, and a locked test may not change (fact 5).
   - Rejected: a `Vec<String>` or a new type. Item 022 already defines what an area set is, `*` and the whole project included, and item 028 passes `spec.areas().clone()` to `ItemFacts::with_areas` with no conversion.
2. Where the line sits: the `Lane:` rules (fact 2), as spec-05 says.
   - The key is the five characters `Area:` at the start of the line. `area:`, `AREA:`, `Area :`, `Areas:`, an indented line, a list item and a quote are plain text, not the key. They are not refused, as with `Lane:`.
   - Only the header counts: the lines before the first unfenced line that starts with `## `. A line above the title counts, as `Lane:` above the title does. A file with no `## ` line is all header.
   - A line inside a code fence, by the adapter's `Fences` rules, never counts and never ends the header. So an item may show an example `Area:` line in a fence, or after its first `## `.
   - The line may sit before or after `Lane:`, and the two lines are independent.
   - One byte order mark (U+FEFF) at the very start of the file is skipped for the `Area:` pass only. Line numbers do not change. Without this, a first line `Area: a` after the mark would be plain text, and a later `Area: b` would win with no refusal, so the item would hold less than the file says. The title and the `Lane:` pass keep today's reading (fact 2).
3. The value.
   - Everything after `Area:` is split on `,`. Each part is trimmed with `str::trim`, then lowercased with `to_ascii_lowercase`. Empty parts are dropped. Then `Areas::named` drops duplicates and sorts.
   - So `Area: Journal, journal` holds one area, `journal`, and items that write `CLI` and `cli` share it. This is the reason to lowercase in the adapter: `Areas::named` compares bytes (fact 3).
   - An empty value, or only commas and spaces, gives `Areas::whole()`, as spec-05 says of an empty line.
   - Rejected: spaces as separators. `Area: item files` would then quietly hold two areas, `item` and `files`. Rejected: `;` as a second separator. One separator is enough, and `a;b` is refused as a name.
4. The names.
   - A valid name, after lowercasing, is 1 to 40 characters of `a` to `z`, `0` to `9`, `-` and `_`, and its first character is a letter or a digit. Examples: `journal`, `item-files`, `queue_file`, `2-b`. Uppercase ASCII is valid, because the check runs after lowercasing: `Item-Files` is `item-files`.
   - `*` alone is valid and holds the whole project, through `Areas::named`. So `Area: *` is the same as no line, and `Area: cli, *` is the whole project too. `*` with anything else (`**`, `a*`, `*x`) is invalid. A `*` does not end the check: `Area: *, Bad Name` is refused.
   - Any other name refuses the item file: `ItemError::Unreadable { path, detail }`, the detail ``line <n>: area `<name>` is not `*` or 1 to 40 ASCII letters, digits, `-` and `_` starting with a letter or digit``. `<n>` is the line's number in the file, from 1, over `str::lines`, counting every line (title, fences and blank lines included). `<name>` is the trimmed part as written, not lowercased, so the person finds it, passed through `str::escape_debug`, so a control or invisible character shows as `\u{..}` and never reaches the terminal raw (fact 6). The names of one line are checked left to right, and the first invalid one is named.
   - Backticks around a name are not removed: `` Area: `journal` `` is refused, and the detail shows the backticks inside its own, which reads oddly but stays exact.
   - The person sees the existing three lines (fact 4), with this detail as the `Why:` line.
   - Rejected: dropping an invalid name. The item would hold less than its author meant, which is the unsafe side of a lock.
   - Rejected: ignoring an invalid line. The item would hold the whole project, which is safe, but a typo would block every other item of the project in silence.
   - Rejected: any character but these. A path (`a/b`, `a.b`, `..`) suggests areas derived from paths, which spec-05 leaves out. Non-ASCII letters can be written in two byte sequences (`é` as one character, or `e` and a combining accent), and `Areas` compares bytes, so two items could look like they hold one area while the lock sees two. Unicode lowercasing would also fold `K` (U+212A, the Kelvin sign) into `k`.
   - Rejected: no length limit and any first character. Names go into the item lock (item 027) and the status view (item 028), and perhaps later into file names or command arguments. 40 characters is far below any file name limit, and a name that starts with `-` cannot read as a flag. `-` and `_` alone are not names.
   - The character set also lets item 027 write the areas as one line, joined by `,`, with `*` for the whole project, and read them back with no quoting.
5. A second line.
   - A second `Area:` line in the header refuses the item file: detail `` line <n>: a second `Area:` line (the first is line <m>) ``, where `<n>` is the second line and `<m>` the first. "Seen" means a line was read, whatever it held. Its value is not read, so `Area: a` twice refuses too, and so does any line after `Area:`, `Area: *` or `Area: , ,`.
   - Problems are reported top to bottom: an invalid name on the first line is reported before a second line. A third line is never reached.
   - Rejected: the first line wins, as for `Lane:` (fact 2). The item would hold less than the file says.
   - Rejected: the union of the lines. It is safe, but it hides a stale line that the author meant to replace.
   - `Lane:` keeps its own rule. This item does not change it.
   - This is a reading of spec-05, not its words: spec-05 reads the line "the way it reads `Lane:`", where the first line wins. The PR raises it as an open question for Victor.
6. Order of refusals. Today's title check comes first, then the `Lane:` pass, then the `Area:` pass. A file with no title gets `` no `# ` title line ``. A file with an invalid `Lane:` and an invalid `Area:` gets the lane's detail.
7. Additive only.
   - `ItemSpec::new`, `with_path`, `ItemSource`, `ItemError` and `ItemFiles` keep their signatures. No crate, dependency or blueprint line is added.
   - Nothing reads `areas()` yet: no dry-run line, prompt, pack, journal row, report or status changes. `orq run` (also `--dry-run` and a resume) only refuses an item whose `Area:` line breaks choice 4 or 5. No item file in this repository has one (fact 1).
   - The new tests go in two new files. `item_files.rs`, `fences.rs`, `item_outside.rs`, `item_path.rs` and `pack_files.rs` do not change.

## Behavior

### `ItemSpec` (`orq-core`)

- `ItemSpec::new(id, title, lane, interface)` has `areas()` equal to `Areas::whole()`.
- `spec.with_areas(areas)` returns the spec with `areas()` equal to `areas`. Every other accessor keeps its value. `with_areas` and `with_path` commute.
- Two specs that differ only in their areas are not equal (`PartialEq` derives over every field).

### `ItemFiles::load` (`orq-adapter-item-files`)

Everything `load` did stays: how the file is found, the id, the title, the lane, the frozen interface, the path and the errors, in today's order. After the `Lane:` pass, `parse` reads the areas:
1. Take the text with one leading U+FEFF removed, if there is one. Walk its lines (`str::lines`) with a fresh `Fences`, numbering them from 1. Skip every fenced line. Stop at the first unfenced line that starts with `## `.
2. A line that starts with `Area:` is an area line. If an area line was already seen, return the second-line detail with both line numbers (choice 5). Otherwise note its line number.
3. Split the rest of the line on `,`. For each part, left to right: trim it (`str::trim`). If it is empty, drop it. Lowercase it with `to_ascii_lowercase`. If it is not `*`, and not 1 to 40 of `a` to `z`, `0` to `9`, `-` and `_` with a letter or digit first, return the invalid-name detail with the trimmed part as written, through `str::escape_debug` (choice 4).
4. Keep `Areas::named` of the lowercased parts.
5. At the end, `with_areas` the kept areas, or `Areas::whole()` when no area line was seen.

The detail strings, exact:
- ``line {n}: area `{name}` is not `*` or 1 to 40 ASCII letters, digits, `-` and `_` starting with a letter or digit``
- ``line {n}: a second `Area:` line (the first is line {m})``

`load` wraps them as today: `Err(ItemError::Unreadable { path: <the item as shown>, detail })`, where the path is the relative path for an id or a relative path, and the path given for an absolute one.

### Limits and open points for later items (not tested here)

- Live check: none needed. The reading is a pure function of the file's text, every rule has a case, and criterion 10 loads every real file in `docs/items`. The first live use is item 027 recording the areas when a run starts with `--queue`.
- Nothing reads the areas yet. Item 027 records `spec.areas()` in the item lock when a run starts or resumes. Item 028 passes them to `ItemFacts::with_areas`, and `orq status` prints them. Until then, an item's `Area:` line has no effect but its own refusals.
- `orq run`, with or without `--dry-run`, and a rerun or resume of an item in progress (the worktree path, fact 4) now refuse an item with an invalid name or a second `Area:` line, as they refuse an invalid `Lane:`. Before this item the line was plain text.
- Item 028 still sends an `ItemFacts` with the item's gathered facts (worktree, branch, locks, rows) when its item file cannot be read, and gives it `Areas::whole()` as its declared areas. It never drops the facts: an item in progress whose `Area:` line a person broke must keep counting and keep holding. Showing the item file's refusal in `orq status` is 028's choice.
- `ItemSpec::with_areas` and `Areas::named` do not check names; only `ItemFiles` does. Item 027 rejects a name outside choice 4's set before it writes the lock text, or quotes it, and item 028 reads text it does not understand as the whole project.
- A misspelled key (`area:`, `Areas:`, an indented line) is plain text, so the item holds the whole project. That fails closed, but it is silent. Item 028's status view shows `*` for it.
- An `Area:` line inside an HTML comment (`<!--` and `-->` on other lines) still counts, as a `Lane:` line does. To disable the line, delete it or put it in a code fence.
- A file with lone CR line ends is one line to `str::lines`, so its `Area:` line is never seen and the item holds the whole project, as it has no `Lane:` line.
- The byte order mark is skipped for `Area:` only (choice 2). `Lane:` and the title keep today's reading; aligning them is a later item.
- Names are not checked against a list. A typo such as `jornal` is a valid name, and it shares nothing with `journal`. A list of known areas per project is a possible later addition, in the queue file or the project.
- The shown name goes through `str::escape_debug`, so `'`, `"` and `\` show as `\'`, `\"` and `\\`. The lane's detail still shows its value raw; this item does not change it.
- An edit of the `Area:` line while a run goes on is item 027's question: spec-05 freezes the areas when the run starts.
- The duplicate rule is stricter than `Lane:`'s (choice 5). A later item may align `Lane:`, which would change a locked case.
- Criterion 10 reads the real `docs/items`, so from this item on every `*.md` file directly in that folder must load as an item in CI. A Markdown file there that is not an item, an invalid `Area:` line in a later item file, or an edit of this file's `Area:` line fails a locked case. Such notes go elsewhere, and this file's `Area:` line stays `item-files`.

## Frozen interface

```rust
// orq-core (`crates/orq-core/src/lib.rs`): additive only. `ItemSpec` gains a private field
// `areas: Areas` (item 022's type, `crates/orq-core/src/queue.rs`). Its derives
// (`Debug, Clone, PartialEq, Eq`) do not change. `ItemSpec::new` keeps its four arguments
// and sets `Areas::whole()`.
impl ItemSpec {
    /// The areas the item file's `Area:` line declares. Replaces the current ones.
    pub fn with_areas(mut self, areas: Areas) -> ItemSpec;
    /// The declared areas. `Areas::whole()` unless `with_areas` set others.
    pub fn areas(&self) -> &Areas;
}

// orq-adapter-item-files: no new public item. `ItemFiles::load` sets `with_areas` from the
// header's `Area:` line. Its errors stay `ItemError::Unreadable { path, detail }`, with these
// two new details, exact (`{name}` is the trimmed part's `escape_debug()`):
//   line {n}: area `{name}` is not `*` or 1 to 40 ASCII letters, digits, `-` and `_` starting with a letter or digit
//   line {n}: a second `Area:` line (the first is line {m})
```

The stub holds the field, its default in `ItemSpec::new`, and `with_areas` and `areas` in full. The adapter does not change in the RED, so every file loads with `Areas::whole()`.

## Acceptance criteria (countable)

Criterion 1 is in `crates/orq-core/tests/item_spec_areas.rs`. Criteria 2 to 10 are in `crates/orq-adapter-item-files/tests/item_areas.rs`. Helpers, defined in that file:
- `Temp`, a copy of the one in `item_files.rs` (a fresh folder under `CARGO_TARGET_TMPDIR`, canonicalized, removed on drop), with `write(path, text)`.
- `load(temp, text)` = write `text` to `note.md` in `temp`, then `ItemFiles::new(&temp.root).load("note.md")`.
- `names(temp, text)` = `load(temp, text)`, asserted `Ok`, then `areas().names()` as a `Vec<String>`. `whole(temp, text)` asserts `load(temp, text)` is `Ok` and its `areas()` equals `Areas::whole()`.
- `bad(temp, text, detail)` asserts `load(temp, text)` equals `Err(ItemError::Unreadable { path: "note.md".into(), detail: detail.into() })`.
- `n(name, line)` = the invalid-name detail with `{n}` = `line` and `{name}` = `name`, as given (the helper does not escape). `second(n, m)` = the second-line detail.
- The texts below are Rust string literals, so `\n`, `\t`, `\r\n` and `\u{..}` are their escapes. In criterion 8, a shown name written `a\\u{1b}b` is the Rust literal `"a\\u{1b}b"`, that is a real backslash. Each text starts with a title line `# T` unless it shows another first line.

Each criterion lists its bullets; a case asserts every bullet it holds.

1. `ItemSpec` (control; passes on the stub):
   - `ItemSpec::new("900", "t", Lane::Behavior, None).areas()` equals `&Areas::whole()`;
   - the same spec `.with_areas(Areas::named(&["x"]))` has `areas().names()` `["x"]`, and its id, title, lane, interface and path equal the first spec's;
   - the same spec `.with_path("p.md").with_areas(Areas::named(&["x"]))` has `path()` `Some("p.md")`;
   - `.with_path("p.md").with_areas(a)` equals `.with_areas(a).with_path("p.md")`, for `a = Areas::named(&["x"])`;
   - a spec with `Areas::named(&["x"])` is not equal to the same spec with `Areas::whole()`.
2. The ordinary line, through every way of loading:
   - `docs/items/item-900-t.md` holding `# Item 900: T\nArea: journal, cli\n## Body\n`: `load("900")` has `areas().names()` `["cli", "journal"]`, title `T`, lane `Behavior` and interface `None`;
   - `load("docs/items/item-900-t.md")` and `load(<absolute path>)` each equal `load("900")`.
3. Trimming, lowercasing, empty parts, duplicates and length:
   - `# T\nArea:  Journal ,CLI,journal , cli\t\n` → `["cli", "journal"]`;
   - `# T\nArea:x\n` → `["x"]`;
   - `# T\nArea: a,,b,\n` → `["a", "b"]`;
   - `# T\nArea: q_1, 2-b, Item-Files\n` → `["2-b", "item-files", "q_1"]`;
   - `# T\r\nArea: B, a\r\n## Body\r\n` → `["a", "b"]`;
   - `# T\nArea: <40 a>\n`, where `<40 a>` is `"a".repeat(40)` → that one name.
4. The whole project:
   - `whole` for each of: `# T\n## Body\n`, `# T\nLane: mechanical\n## Body\n`, `# T\nArea:\n`, `# T\nArea:   \n`, `# T\nArea: ,\n`, `# T\nArea: , ,\n`, `# T\nArea: *\n`, `# T\nArea: a, *\n`, `# T\nArea: A , * , b\n`;
   - and, in the same case, `# T\nArea: a\n` → `["a"]` (so the case fails on the stub).
5. Position in the header (2 cases: (a) and (b)):
   - (a) `Area: x\n# T\n## Body\n` → `["x"]` and title `T`; `# T\nLane: mechanical\nArea: x\n` → `["x"]` with lane `Mechanical`; `# T\nArea: x\nLane: mechanical\n## Body\n` → `["x"]` with lane `Mechanical`; `# T\nArea: x\n` (no `## ` line) → `["x"]`; `\u{FEFF}Area: x\n# T\n` → `["x"]`;
   - (b) `# T\n## Body\nArea: x\n` → whole; `# T\nArea: a\n## Body\nArea: b\nArea: bad name\n` → `["a"]`, `Ok`; `# T\n## Body\nArea: a\nArea: b\n` → whole, `Ok`.
6. Fences:
   - `# T\n```text\nArea: x\n```\nArea: y\n## Body\n` → `["y"]`;
   - `# T\n~~~\nArea: bad name\nArea: z\n~~~\n## Body\n` → whole, `Ok`;
   - `# T\n```\n## not a heading\n```\nArea: x\n## Body\n` → `["x"]`.
7. Not the key: each of `# T\narea: x\n`, `# T\nAREA: x\n`, `# T\nArea : x\n`, `# T\nAreas: x\n`, `# T\n Area: x\n`, `# T\n- Area: x\n` and `# T\n> Area: x\n` → whole, `Ok`; and each of those lines followed by `Area: y\n` → `["y"]`, `Ok`.
8. Invalid names (2 cases: (a) and (b)):
   - (a) `bad` with `n(<name>, 2)` for `# T\nArea: <value>\n`, for each (value, name): (`item files`, `item files`), (`a/b`, `a/b`), (`a.b`, `a.b`), (`x, Item Files`, `Item Files`), (`é`, `é`), (`**`, `**`), (`a*`, `a*`), (`*x`, `*x`), (`ok, a b, c d`, `a b`), (`*, Bad Name`, `Bad Name`), (`a, *, x.y`, `x.y`), (`a;b`, `a;b`), (`..`, `..`), (`../x`, `../x`), (`\u{212A}`, `\u{212A}`), (`-x`, `-x`), (`_`, `_`), (`-`, `-`), (`<41 a>`, `<41 a>`) where `<41 a>` is `"a".repeat(41)`, (`a\u{1b}b`, `a\\u{1b}b`), (`x\u{200B}`, `x\\u{200b}`), (`` `journal` ``, `` `journal` ``);
   - (b) the line number counts every line: `# T\nLane: behavior\n\nArea: a b\n` gives `n("a b", 4)`; `# T\n```\nx\n```\nArea: a b\n` gives `n("a b", 5)`; `Area: a b\n# T\n` gives `n("a b", 1)`;
   - (b) by absolute path: `# T\nLane: behavior\n\nArea: a b\n`, written to `note.md` and loaded by `ItemFiles::new(&temp.root).load(temp.root.join("note.md").to_str().unwrap())`, gives `Err(ItemError::Unreadable { path: <that same string>, detail: n("a b", 4) })`;
   - (b) order: `# T\nLane: fast\nArea: a b\n` gives the lane's detail `` lane `fast` is neither behavior nor mechanical ``; `Area: a b\n## Body\n` (no title line) gives `` no `# ` title line ``.
9. A second line:
   - `# T\nArea: a\n\nArea: b\n## Body\n` → `bad` with `second(4, 2)`;
   - `# T\nArea: a\nArea: a\n` → `second(3, 2)`;
   - `# T\nArea: a\nArea:\n` → `second(3, 2)`;
   - `# T\nArea: a\nArea: b c\n` → `second(3, 2)`;
   - `# T\nArea:\nArea: a\n`, `# T\nArea: *\nArea: a\n` and `# T\nArea: , ,\nArea: a\n` → each `second(3, 2)`;
   - `\u{FEFF}Area: a\n# T\nArea: b\n` → `second(3, 1)`;
   - `# T\nArea: a b\nArea: c\n` → `n("a b", 2)`;
   - `# T\n```\nArea: a\n```\nArea: b\n` → `["b"]`, `Ok` (a fenced line is not a first line).
10. The real item files (one case):
    - the workspace root is `Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")`; every `*.md` file directly in its `docs/items`, loaded through `ItemFiles::new(<root>)` by the path `docs/items/<name>`, is `Ok`; there are at least 21 such files;
    - exactly one of them has a name that starts with `item-023-`, and its `areas().names()` is `["item-files"]`;
    - the fixtures `tests/fixtures/item-001-state-machine.md` and `tests/fixtures/item-002-rounds-and-sha.md`, written into a `Temp` as `item_files.rs` does, load with `Areas::whole()`.

On the stub, criterion 1 passes and criteria 2 to 10 fail, each on a positive bullet.

### Locked cases the change could affect

None changes, and none is expected to fail (facts 5 and 6):
- `crates/orq-adapter-item-files/tests/item_files.rs`, `fences.rs`, `item_outside.rs`, `item_path.rs` and `pack_files.rs`: no fixture or text there has an `Area:` line (fact 1). `id_relative_path_and_absolute_path_load_the_same_item` compares two loaded specs, which both get `Areas::whole()`. `late_lane_is_ignored_but_invalid_header_lane_is_unreadable` keeps its lane rules (choices 5 and 6).
- `crates/orq-core/tests/dry_run.rs`'s `item_errors_become_refusals_before_role_checks`: the refusal text does not change; only the adapter's detail is new.
- every case that builds `ItemSpec::new(...)` under `crates/*/tests`: the signature does not change, and the default is `Areas::whole()`.
- the binary's cases in `crates/orq-cli/tests`: their item fixtures (`item-901-readme-word.md` and the others) have no `Area:` line.
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate and no dependency is added.

## Expected size

12 new test cases are planned, at most 16, and no changed case. Budget per criterion:
- criteria 1, 2, 3, 4, 6, 7, 9 and 10: 1 case each (8);
- criteria 5 and 8: 2 cases each (4).

That is 12. The RED may split a criterion's bullets into more cases within 16. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. The item is small enough that no split is planned.
