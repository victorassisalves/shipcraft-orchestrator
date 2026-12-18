# Item 102: Read the ready card from the item file

Lane: behavior
Area: card, item-files
Branch: item/102-ready-card-contract

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes:
- shipmaster reads, from every item file, each part that a RED needs and that ADR-013 names the ready card: the title, the header lines, the discovery card, the choices, the frozen interface and the record of the gate that ran before the RED.
- One function says which parts are missing, with a code, a text and who fills it.
- No command shows it yet, no JSON key changes, and nothing waits on it. Items 103, 104, 106 and 108 use it.

Order: ADR-013 is on main first, in the same commit as this file or before it. This is the first item of the card phase. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-17. The pre-RED gate ran the same day in a scratch clone of main at 2dcf887: the RED, then the GREEN, with every case as below, but for the count of case 22 (133 files there, 100 here). "Run" below means that gate, on macOS only. "Read" means read in the code, not run. Another session reviewed the draft the same day and corrected it, before it had a commit. The one line that `## Pre-RED gate` does not have is added when that check has a commit to name.
- choice 1: one reader. `parse` of the item-files adapter counts the parts, and the core judges them. The judge takes the whole `ItemSpec`, so the lane, the title, the interface and the discovery card are never read twice.
- choice 2: the five gaps of item 052 keep their codes, texts and rule. With no `## Discovery card` section, `problem` and `signal` are not reported, as today. Every other gap is reported on its own: a file with no gate section has `gate` and also each missing line of it.
- choice 3: the discovery card decides first. When it is unread, the ready card has the one gap `unread`, whatever the other facts say. So `start_spec`, which marks only the discovery card when it cannot read the file at main, fails closed with no change.
- choice 4: the gap `frozen_interface` follows the interface that the sessions get (`ItemSpec::interface`), and not item 052's heading rule. A heading that only starts with `## Frozen interface` counts (fact 3).
- choice 5: a title is only the id when it is the id, `item` and the id, or one word with no space that ends in the id, such as `orq-102`. The decision of 2026-12-12 names `<project>-<id>`, but the reader does not know the project's name, and it has two: the folder's and the queue file's. Victor chose this wider rule on 2026-12-18 (decision b).
- choice 6: a line of the gate record that is written twice counts as missing. The reader cannot know which one is true. A second `## Pre-RED gate` section is read too, for the same reason.
- choice 7: a fill marker right after a backtick is a quoted one and does not count, nor does one in a fence. Without this, an item file that explains the markers could never be ready.
- choice 8: the record is a claim. shipmaster counts its lines and checks no commit. That the anchor is on main is item 104's.

Decided by Victor on 2026-12-18, before the RED, since its tests lock them:
- (a) the line limit: 1,000 product lines with the factor 1.36, the highest of the last six items (fact 5), so at most 735 measured lines. It replaces the factor 1.44 of 2026-12-12.
- (b) the title that only repeats the id: any one word with no space that ends in the id, so `fix-102` is refused too, besides the id and `item <id>`.

Decided on 2026-12-12, and used here: the title rule and the `- Source:` bullet by Victor (the bullet's form, with a label and a url, was amended the same day after the desktop app's reply); the 24 cases, the parts of the mechanical lane and the owner of the adversarial check by the orchestrating session, to which Victor gave those decisions. ADR-013 has the whole list.

Sources: ADR-013, ADR-010; items 023, 035, 040, 052, 098, 146, 147 and 151; `docs/specs/spec-05-queue-and-limits.md`.

## Discovery card

- Problem:
  - An item can reach a paid RED with no frozen interface, with criterion numbers that repeat, or with a size that nobody measured. The gate of item 052 sees a section, two bullets and one numbered line.
  - What a full item file holds is written nowhere in the code, so each command of the card phase would need its own rule.
- Success signal:
  - For any item file of this repository, one call gives the missing parts, in a fixed order, each with its text and who fills it.
  - Every item file that loads today loads with the same title, lane, interface, areas and discovery card, and a file that is refused is refused with the same text.
- Out of this item:
  - a command or a JSON key that shows the gaps (item 103);
  - the text that each requirement asks for, and the field of `item set` that fills it (items 103 and 112);
  - git: the file at main, the anchor, the file's revision (item 104);
  - a queue that waits on the ready card (item 108, which has no file yet);
  - any change of item 052's gate.
- Process:
  - RED stubs: the types and functions of Frozen interface. `ReadyGap::ALL` is empty, `code` gives an empty text, `owner` gives `Prep` and `behavior_only` gives `false`. `ReadyLimits::default` gives 0, 0, 0 and 1, and `weighted_hundredths` gives 0. `judge` and `unread` give the one gap `Unread` with an empty text, and `gap_text` gives `None`. `ItemSpec` gets its new field with `ReadyFacts::default()`, `ready_facts` reads it, and `with_ready_facts` gives the spec back unchanged. The adapter gets no stub.
  - The GREEN makes one commit and stops above 800 added product lines.

## Measured for this item

1. Run: a script with item 052's fence and heading rules read the 133 item files of main. 116 have a complete discovery card, 60 have a `Lane:` line, 99 an `Area:` line, 112 a Process bullet, 113 a frozen interface, 115 choices, and 113 have criterion numbers that never repeat. 88 titles are over 60 characters. None has a `## Pre-RED gate` section, so no item file is ready today.
2. Run, with the GREEN: all 133 load and are judged, each has the title prefix, and for each file the gaps that item 052 also has are exactly those of its discovery card. Beside the gate's, the most common gaps are `title_too_long` (88), `lane` (73) and `area` (34).
3. Read: the sessions get the text under the first heading that starts with `## Frozen interface`, so also under `## Frozen interfaces`. Item 052's headings must match alone or be followed by a space.
4. Read: `parse` does not keep whether a `Lane:` line was there, and gives the whole project for a missing `Area:` line, for one with no names and for `*`. So these facts must be taken where the lines are read.
5. Product lines measured before the RED, and added by the merged PR with its review fixes: item 145, 612 and 652; 149, 250 and 283; 150, 123 and 160; 146, 702 and 919; 147, 698 and 805; 151, 114 and 155. The factors are 1.07, 1.13, 1.30, 1.31, 1.15 and 1.36.
6. Run: no test that exists compares a spec from the reader with one built by `ItemSpec::new`, so the new field breaks none.
7. Run: with `0` in all four limits, the stub of `ReadyLimits::default` fails clippy (`derivable_impls`). So its factor is 1.

## Behavior

### The parts

In the order of the table. "Both" is both lanes; a mechanical item never has a gap of a "behavior" row.

| Code | Lane | Who fills it | The gap's text |
|---|---|---|---|
| `unread` | both | prep | `the item file cannot be read` |
| `title_missing` | both | owner | `no # Item <id>: <title> first line` |
| `title_too_long` | both | owner | `the title has <n> characters, over 60` |
| `title_is_id` | both | owner | `the title only repeats the item's id` |
| `lane` | both | prep | `no Lane: behavior or Lane: mechanical line` |
| `area` | both | prep | `no Area: line with a name` |
| `section` | both | owner | item 052's |
| `problem` | both | owner | item 052's |
| `signal` | both | owner | item 052's |
| `process` | both | prep | `no Process bullet with text under ## Discovery card` |
| `criteria` | both | pm | item 052's |
| `criteria_numbering` | both | pm | `criterion numbers appear twice under ## Acceptance criteria: <numbers>` |
| `choices` | behavior | prep | `no numbered line under ## Choices and no - choice <n>: bullet` |
| `frozen_interface` | behavior | prep | `no ## Frozen interface section with text` |
| `placeholders` | both | prep | see the block below |
| `gate` | both | prep | `no ## Pre-RED gate section` |
| `gate_anchor` | both | prep | `no single - Anchor: <commit> line under ## Pre-RED gate` |
| `gate_result` | both | prep | `no single - Result: passed line under ## Pre-RED gate` |
| `gate_lines` | both | prep | `no single - Product lines: <n> line under ## Pre-RED gate` |
| `lines_over` | both | prep | `<n> product lines x 1.36 = <w>, over 1000; split the item` |
| `gate_cases` | behavior | prep | `no single - Cases: <n> line under ## Pre-RED gate` |
| `cases_over` | behavior | prep | `<n> cases, over 24; split the item` |
| `adversarial` | behavior | prep | `no single - Adversarial check: <commit> line under ## Pre-RED gate` |

`<id>`, `<title>` and `<commit>` stand as they are, and so does `<n>` in the texts that start with `no`. In the others `<n>` is the number. `<w>` has two decimals, and the factor in the text comes from the limits. The text of `placeholders`, with the count, and a marker:

```text
3 <fill:...> markers left
<fill: what goes here>
```

The card's whole text is its gaps' texts joined with `, `.

### What the reader counts

The fences, headings and bullets follow item 052. A fenced line counts for nothing but the text of the frozen interface, and it ends a bullet's text.

- Title prefix: the first line that starts with `# ` goes on with `Item <id>: ` and a text, with the id of the file's name. `ItemSpec::title` stays as today.
- Title length: Unicode scalar values, after trimming.
- Title that is the id: letter case and punctuation do not count, and `_` is part of an id (choice 5).
- Lane line and area names: the header lines that `parse` reads today. `Area: *` counts as a name.
- Process: a `- Process` bullet of the discovery card, by the rule of `- Problem`.
- Source: the first `- Source:` bullet of the discovery card that has a url on its line. The url is what follows the last ` | `, trimmed, and the label is what comes before it. With no ` | `, all is the url. An empty label is no label, and an empty url is no source. It is never a gap, and the url is not checked.
- Criterion numbers: the number of each line that item 052 counts, as written. `9` and `9b` are two numbers. The text names each number that repeats once, in the order of its first line.
- Choices: a criterion-like line under `## Choices`, or, anywhere in the file, a line `- choice <n>: <text>` at column 0, where `<n>` has the form of a criterion's number.
- Fill markers: a marker goes from `<fill:` to the next `>` on the same line, and the search goes on after that `>`. So a second `<fill:` before the `>` is part of the first marker. One in a fence, or right after a backtick, does not count.
- The gate record: the lines of `## Pre-RED gate` that start with `- Anchor:`, `- Result:`, `- Cases:`, `- Product lines:` or `- Adversarial check:`, in any order, with any other text between them. The whole rest of the line is the value, trimmed. A commit is 7 to 64 hex digits, kept as written. A number is ASCII digits that fit in 32 bits. The result is kept in lowercase, and only `passed` passes.

The first section with a heading counts, as for item 052. Only the gate has the other rule (choice 6).

### The limits

A title has at most 60 characters, and an item has at most 24 cases. `<n>` measured product lines times 136 are at most 100,000. So 735 pass and 736 do not. A missing number gives `gate_lines` or `gate_cases`, and never the limit's gap. The limits are one value that the judge receives.

### Docs (the GREEN's edits)

- `docs/specs/spec-05-queue-and-limits.md`: a section "The ready card" after "The discovery card gate", with the parts, the limits and the two sentences that shipmaster counts and does not check, and that nothing waits on it yet.
- No other spec and no line of the README changes: nothing that a person sees is different.

## Frozen interface

```rust
// shipmaster_core, a new module `ready`, re-exported
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GapOwner { Owner, Pm, Prep }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ReadyGap {
    Unread, TitleMissing, TitleTooLong, TitleIsId, Lane, Area, Section, Problem, Signal,
    Process, Criteria, CriteriaNumbering, Choices, FrozenInterface, Placeholders, Gate,
    GateAnchor, GateResult, GateLines, LinesOver, GateCases, CasesOver, Adversarial,
}
impl ReadyGap {
    /// Every gap, in the order of the table.
    pub const ALL: &'static [ReadyGap];
    pub fn code(self) -> &'static str;
    pub fn owner(self) -> GapOwner;
    pub fn behavior_only(self) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardSource { pub url: String, pub label: Option<String> }

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GateRecord {
    pub anchor: Option<String>,
    pub result: Option<String>,
    pub cases: Option<u32>,
    pub product_lines: Option<u32>,
    pub adversarial: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadyFacts {
    pub title_prefix: bool,
    pub lane_line: bool,
    pub area_names: bool,
    pub process: bool,
    pub criteria_numbers: Vec<String>,
    pub choices: bool,
    pub fill_markers: u32,
    pub gate_section: bool,
    pub gate: GateRecord,
    pub source: Option<CardSource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadyLimits { pub title: u32, pub cases: u32, pub lines: u32, pub overrun_percent: u32 }
impl Default for ReadyLimits { /* 60, 24, 1000, 136 */ }
impl ReadyLimits {
    /// The expected lines, in hundredths.
    pub fn weighted_hundredths(&self, measured: u32) -> u64;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadyCard { /* private */ }
impl ReadyCard {
    pub fn judge(spec: &ItemSpec, limits: ReadyLimits) -> ReadyCard;
    pub fn unread() -> ReadyCard;
    pub fn gaps(&self) -> &[ReadyGap];
    pub fn complete(&self) -> bool;
    /// The text of one gap the card has.
    pub fn gap_text(&self, gap: ReadyGap) -> Option<&str>;
    pub fn text(&self) -> String;
}

impl ItemSpec {
    pub fn with_ready_facts(self, facts: ReadyFacts) -> ItemSpec;
    /// `ReadyFacts::default()` until `with_ready_facts` sets others.
    pub fn ready_facts(&self) -> &ReadyFacts;
}
```

The adapter gains no public name: `ItemFiles::load` and `load_text` give the facts inside the spec.

Facts that keep the RED right:
- `ReadyGap::Lane` and the enum `Lane` have the same name. A test that brings in all the gaps with `use ReadyGap::*` and imports `Lane` too writes `ReadyGap::Lane` for the gap.
- The stub of `judge` must give a gap. With no gap, case 2 passes at RED.
- A case whose rows all expect no fact passes at RED, since the default has none. So each case of the reader also has a row that expects one, or judges the file.
- Case 21 compares the loaders and the refusals, which are right today. It fails at RED only by its assertion on the gate's cases, so that assertion stays.
- Case 22 asks for at least 100 files, not for today's 133: a file that is taken out later must not fail a locked test. It pins no item's gaps, only the rule of fact 2. So a new or changed item file does not fail it, as long as the file loads and its title has the prefix. It fails at RED at the prefix.
- `u32::from_str` takes `+15`. The value is checked for digits first (case 20).
- A criterion's number and a choice's number have one form. With one helper for both, `is_criterion` of item 052 keeps its results: cases 3 to 7 of `item_card.rs` hold it.
- The reader's cases use `load_text` with a folder that does not exist, so only cases 21 and 22 touch the disk. Case 21 removes its folder before its first assertion.
- This file has the text of a marker only inside a fence, or right after a backtick.

Unchanged: every line, row, exit code and JSON key of every command; the rule and the texts of item 052; which files the reader refuses, and how.

## Acceptance criteria (countable)

The cases are 1 to 22 in the order of the files. A case stops at its first row that fails.

In `crates/shipmaster-core/tests/ready_card.rs` (new):

1. `every_gap_has_its_code_its_owner_and_its_lane`: `ReadyGap::ALL` is the table above, in its order. Fails at RED: the list is empty.
2. `a_card_with_every_part_of_its_lane_is_complete`: a behavior item with every part; a mechanical one with no choices, interface, cases or adversarial check. No gap, and an empty text. Fails at RED: the stub's gap.
3. `each_missing_part_is_one_gap_with_its_text`: for each fact, and for an interface that is missing or blank: one gap, its text, and `gap_text` for it and for another. On the mechanical lane, the behavior rows give no gap. Fails at RED.
4. `a_title_has_at_most_sixty_characters`: 60 and 61, with one, two and four bytes for each character. Fails at RED.
5. `a_title_that_only_repeats_the_id_is_a_gap`: the three forms, with letter case and punctuation, and an id with `_`; and near misses (`Fix 102`, `orq-1102`, `Item 103`). Fails at RED.
6. `the_discovery_card_keeps_its_gaps_and_their_texts`: for five cards, the codes and the text are those of `DiscoveryCard`. Fails at RED.
7. `a_number_written_twice_is_named_once`: `9` and `9b` differ; three numbers that repeat, in the order of their first line. Fails at RED.
8. `the_limits_hold_exactly_at_their_edges`: the default values; 24 and 25 cases; 735 and 736 lines, with the whole text; the mechanical lane with 25 cases; the largest numbers; other limits. Fails at RED.
9. `a_spec_built_without_the_reader_is_never_complete`: `ItemSpec::new` gives 14 gaps, in order, each with a text; `with_ready_facts` changes only the facts. Fails at RED.
10. `an_unread_card_hides_every_other_fact`: `unread()`, and a spec whose discovery card is unread, with all facts and with none. Fails at RED: the text is empty.

In `crates/shipmaster-adapter-item-files/tests/item_ready.rs` (new):

11. `a_whole_file_gives_every_fact`: one file with every part, the whole `ReadyFacts`, no gap; the same with CRLF line ends. Fails at RED.
12. `the_header_lines_count_only_in_their_own_form_and_place`: four titles without the item's prefix; `Lane:` and `Area:` missing, in a fence, below the header, with no names; `Area: *`. Fails at RED.
13. `the_process_bullet_needs_text`: four good forms and seven bad ones, and a bullet in another section. Fails at RED.
14. `a_source_is_a_url_with_an_optional_label`: nine forms, and a bullet in another section, which is no gap. Fails at RED.
15. `criteria_numbers_are_read_as_written_over_the_whole_section`: over `###` headings, with a fenced number, near misses, and a second section, which does not count. Fails at RED.
16. `choices_are_a_numbered_section_or_bullets`: four good forms and twelve bad ones. Fails at RED.
17. `the_frozen_interface_is_the_one_the_sessions_get`: no section, an empty one, one with text, and a longer heading. Fails at RED.
18. `fill_markers_are_counted_outside_code`: one, two on a line, open at the line's end, other spellings, quoted, fenced, in a heading. Fails at RED.
19. `a_gate_record_is_read_in_any_order_beside_other_text`: another order, with prose, a fence and an indented line; a commit of 64 digits; heading forms; an empty section and none. Fails at RED.
20. `a_gate_line_in_another_form_or_written_twice_is_not_read`: 14 lines, each with its one gap; a second gate section; a second discovery card; 64 and 65 digits. Fails at RED.
21. `both_loaders_agree_and_refuse_the_same_files`: the whole file through `load` and `load_text`; three files that are refused, with today's texts. Fails at RED: no facts.
22. `every_item_file_of_this_repository_is_judged`: at least 100 files load, each with the title prefix, and the gaps shared with item 052 are those of the discovery card. Fails at RED.

### The rows of the reader's cases

Each row changes one thing in a file that has every part. `\n` is a line end.

- 5. A gap, for the id `102`: `102`, `#102.`, `Item 102`, `ITEM: 102!`, `orq-102`, `Shipcraft-Orchestrator-102`; and `Item A_1` for the id `a_1`. No gap: `Fix 102`, `102 cards`, `orq-1102`, `Item 103`, `Item`.
- 12. No prefix, for the id `900`: `# A person sees the gaps`, `# Item 901: Other`, `# Item 900:`, `# item 900: Lower`. The title is then the whole line after `# `. No lane: no line, a fenced line, a line after the first `## `. No area: no line, `Area:`, `Area: , ,`, a fenced line.
- 13. Text: `- Process: one commit.`; `- Process, in short: one commit.`; `- Process:\n\tOne commit.`; `- Process:\n- Process: one commit.` No text: no bullet; `- Process:`; `- Process: ...`; `- Processes: one commit.`; a blank line before the indented text; a fence before it; a fenced bullet.
- 14. `- Source: https://e.com/a`: that url, no label. `- Source:  a | b |  c `: url `c`, label `a | b`. `- Source:  | page-12`: url `page-12`, no label. Two bullets: the first. An empty bullet, then `- Source: two`: `two`. No source: `- Source: label | ` with nothing after it, `- Source:`, `- Sources: a`, a fenced bullet.
- 15. Under `## Acceptance criteria`: `### A`, `1. a`, `9. b`, a fenced `9. fenced`, `### B`, `9. c`, `9b. d`, `10ab. no`, an indented `9b. no`; then `## Other` and a second section with `1. f`. The numbers are 1, 9, 9, 9b.
- 16. Choices: `- choice 12: x`; `- choice 3b: x`; `## Choices` with `1. One reader.`; `## Choices made` with a `###` heading and `2. One reader.` None: nothing; `- choice 1:`; `- choice 1: ...`; `- choice: x`; `- choice one: x`; `- choice 1 x`; `- choice 1. y: x`; an indented bullet; a fenced bullet; `## Choices` with no numbered line; `## Choice` with one; `## Choices`, empty, and the numbered line under the next heading.
- 18. The lines and their counts:

```text
<fill: the rows>                  1
<fill:> and <fill:a<fill:b>       2
<fill: x\n>                       0
<FILL: x> < fill: x> <fill x>     0
`<fill: x>` and <fill: y>         1
a fenced <fill: x>                0
## <fill: heading>                1
```

- 19. A section: `## Pre-RED gate`, `## Pre-RED gate (2026-12-17)`. None: `## Pre-RED gates`, `## Pre-red gate`. `- Result: PASSED` passes, and `- Product lines: 007` is 7.
- 20. Not read: an anchor of 6 digits, with a `g`, or `main at 2dcf887`; an anchor written twice; `passed, twice`; an empty result; `failed` and then `passed`; cases `+15`, `about 15`, or 15 and then 30; product lines `1,000`, `4294967296` or `-1`; the check `passed`.

### Locked cases

None changes. The gate ran the whole workspace at GREEN with no older test file edited: 1,823 tests passed, the 22 new ones included. At RED the whole workspace had 1,801 passes and 22 failures, all of them new cases and each by its own assertion. `cargo fmt --check` and clippy with `-D warnings` passed at both commits. Near this item, and as they are: `item_card.rs`, `item_areas.rs`, `item_texts.rs` and `item_files.rs` of the adapter, and `card_types.rs` of the core.

| Boundary | Cases |
|---|---|
| The behavior and the mechanical lane | 1, 2, 3, 8 |
| A part that is there, missing, or in another form | 3, 11 to 20 |
| Fences, headings, the first and a second section | 12, 13, 15, 16, 18, 19, 20 |
| A limit at its edge and one above it | 4, 8, 20 |
| A file that is not read, or a spec with no reader | 9, 10, 21 |
| The item files of this repository | 22 |

The gate also broke the GREEN in 24 ways, one at a time: a limit that is off by one, a line written twice that counts, a quoted marker that counts, and so on. Each time at least one case failed.

## Limits and open points for later items (not tested here)

- L1: no item file of main is ready (fact 1). Item 108 makes a queue wait on the ready card only where a person turns it on, and the records and the long titles are filled in before that.
- L2: the record can be false or old. Item 104 checks that the anchor is on main and says how far main has moved since. Nothing checks the numbers.
- L3: a title such as `orq 102`, with a space, is not taken for the id. A title that ends in the id with no space, such as `fix-102`, is.
- L4: a behavior item can say `- Cases: 0` and be ready. The reader counts a number and does not judge it.
- L5: the title is the first line that starts with `# `, also inside a fence, as today. A byte order mark before it hides the line, as today.
- L6: a url that holds ` | ` is cut at its last one.
- L7: a fill marker that spans two lines is not seen, nor is one right after a backtick that opens no code. A marker inside quoted code counts when other text stands between it and the backtick.
- L8: with no `## Discovery card` section, the list has no `problem` and no `signal`. Item 103 must not show those two as filled.
- L9: a marker in a fence does not count, also in the frozen interface. A behavior item whose interface is only a fenced marker has no gap there. So the skeleton of item 105 must not put a marker in a fence.
- L10: the gap `unread` does not say why. Item 103 takes the reason from the error of the load.

## Pre-RED gate

The check by a session other than the author adds its line here, with the commit it read. Until then this file has one gap, `adversarial`.

- Anchor: 2dcf887
- Result: passed
- Cases: 22
- Product lines: 565

## Expected size

22 new cases, none of them a control, and none changed in place. The cap is 24. At RED all 22 fail.

Product lines, measured against main at 2dcf887, without tests and docs: 565 added and 26 removed (core 369, item-files adapter 196), of which the RED's stubs are 168. The largest file is `ready.rs` of the core, with 356. The limit for the GREEN is 800 added. Tests: 766 lines in two new files. Docs: 15 lines in one file.

The item needs no split. If the GREEN passes 800, it stops. Then the judge stays here (cases 1 to 10), and the reader becomes an item of its own (cases 11 to 22).

## For the desktop app

> Nothing changes for the app in this item. No document gains a key. The codes and the texts of the table are the ones that `shipmaster-item-check` will have with item 103. These points differ from the shapes of 2026-12-12: `title` is now three codes, `title_missing`, `title_too_long` and `title_is_id`; the owner of `adversarial` is `prep`; the texts of the gate's lines start with `no single`; the factor is 136 and not 144, also in the text of `lines_over`; and a commit has 7 to 64 digits, not 7 to 40.
