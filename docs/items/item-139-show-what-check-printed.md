# Item 139: The refusal of an open lock shows what shipcraft check printed

Lane: behavior
Area: agent, run, shipcraft
Branch: item/139-show-what-check-printed

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes: when a GREEN's own commit left its lock open, shipmaster already runs `shipcraft check` outside the session (item 048). If the locked cases fail there too, the run's log now shows the end of what that command printed, which holds the test runner's list of failed cases, with secrets masked. Today shipmaster drops it, and a person must run the whole suite again to learn the case's name.

What also changes: the mask that session events use since item 116 moves to the core and follows new rules (choice 8), so events files mask more, and no longer hide the name in `auth::login_works`.

What does not change: shipmaster closes a lock only when `shipcraft check` says that every locked case passes, and by a commit that Shipcraft's hook judges again. It does not run `shipcraft close`.

Order and release: any time after item 048, which shipped in `shipcraft-orchestrator-v0.23.0`. It does not need items 136 to 138. No mechanical pre-item is needed: the GREEN moves the mask (choice 8).

Status: draft by Claude, 2026-12-15. Victor decided (a) that day; (b) stays as recommended. The pre-RED gate passed on 2026-12-15, and again on 2026-12-16 after a review widened the mask's rules, both at fea2860: 9 cases fail at RED and the 5 controls pass, and all 14 pass at GREEN with the whole suite (facts 5 and 9).
- choice 1: the check itself is not touched. A request to "run the check outside and close the lock when it passes" is what item 048 does today. What it lacks is the name of the case that really fails.
- choice 2: the output is shown on stdout, as the session's final message is, and not in the refusal, which keeps three lines.
- choice 3: shipmaster shows text and does not look for case names in it: it only masks secrets. Every project has its own test runner.
- choice 4: it shows what Shipcraft printed, and opens no file of Shipcraft's. When Shipcraft cut the output, its last line names the file that has all of it, so that line is always in the part shown of that command.
- choice 5: a new variant of `LockCheck`, given only when there is something to show. `StaysOpen { lock }` keeps its form, and the locked cases that build it do not change.
- choice 6: `shipcraft check` on a resume stays out (L1), as item 048's choice 9 decided.
- choice 7: Shipcraft runs one command for each suite that holds a locked case, and cuts each one's output alone (fact 4). So the end of each suite's part is kept, not the end of the whole: a suite that passes later cannot push out the one that failed.
- choice 8: one mask for events and for this output. Today's is in the agent adapter, which the Shipcraft adapter may not depend on (`architecture/blueprint.toml`). It is string code with no input or output, so it moves to `shipmaster_core::mask`, and `events::mask` and `events::MASK` stay as names for it. As it is, it does not fit (fact 8), so the rules marked new or changed under Behavior apply to events too. All that today's mask hides stays hidden, but for a path after `::`, what follows a key's END, a scheme's name, a BEGIN line with no closing dashes, and the value after a secret name inside a URL's user part.
- choice 9: the Shipcraft adapter masks, before it cuts anything. The core never holds the raw text, and only an adapter may read the environment.

Decisions:
- (a) decided by Victor, 2026-12-15: the end of what `shipcraft check` printed may go to the run's log, only after secrets are masked (BDR-001, HR-3).
- (b) stays as recommended: a resumed item with an open lock still refuses, with no check (choice 6).

Sources: items 007, 013, 037, 048, 116 and 122; BDR-001; ADR-003; `docs/agents/README.md`; Shipcraft v2.99.0 (commit ea7b681), `nucleo/src/check.rs`, `nucleo/src/suite.rs` and `nucleo/src/output.rs`.

## Discovery card

- Problem:
  - An agent's sandbox can fail locked cases that pass outside it, and a lock can also stay open for a real reason. On item 133 the reason was real: the RED put a key at the wrong place in a golden file, so the case could not pass. The correct order is in the item file since fc0889a (PR 175). The refusal of such a run says that cases fail outside the session too, and does not say which. The exact text of that day's refusal was not kept, so it is not verified.
- Success signal:
  - When locked cases fail outside the session, the run's log holds the failed case's name, with no second run of the suite.
  - No secret that the mask's rules name reaches the run's log, stdout or the refusal from what the check printed.
  - A lock whose cases fail is never closed, and a GREEN rescued today is rescued the same way, with the same lines.
- Out of this item:
  - a change in Shipcraft, such as a line of its own that names the cases;
  - the paths that never reach the check (L1, L2);
  - masking a session's final message, and what other commands print (L3).
- Process:
  - Pre-RED gate: done in a scratch clone, also with the real `shipcraft check` and one locked case that fails (fact 5).
  - RED stubs: the new variant; the adapter still gives `StaysOpen`; the core handles the variant as `StaysOpen`; `shipmaster_core::mask` with `MASK`, `mask` returning its text unchanged and `secret_name` returning false. The agent adapter keeps its own mask until the GREEN.
  - The GREEN makes one commit and stops above 694 added product lines.

## Measured for this item

Read at 6533471, and in Shipcraft's source at ea7b681. The gate ran at fea2860, which adds only a doc.

1. After a GREEN's own commit, `lock_closed` runs the check once, when the session exited 0 within its time and only the RED's lock is open (`crates/shipmaster-core/src/lib.rs:2689-2697`). `Closes` leads to a commit of the lock alone, with the hooks. Any other answer refuses.
2. `ShipcraftCli::check` reads the verdict from stdout and, on exit 0, drops stderr (`crates/shipmaster-adapter-shipcraft/src/lib.rs:1074-1098`). Its errors copy stderr, or stdout, into the refusal with no mask.
3. `shipcraft check` exits 0 also when cases fail. Its line, `locked cases still fail; lock <path> stays open.`, names no case (`check.rs`).
4. Shipcraft sends the test command's output to stderr: all of it up to 4,096 bytes. Past that, the first 4,096 bytes, the last lines (at most 40, and at most 4,096 bytes), and then one line that starts with `shipcraft: output cut:` and names the file with everything (`output.rs`). So 41 lines hold Shipcraft's whole tail and that line. This is for each command: `run_suites` (`suite.rs`) runs one for each suite with a locked case, after a line `shipcraft: running the suite (<label>)`. An output of 4,096 bytes or less has no `output cut` line, even with more than 41 lines.
5. This repository's suite command runs nextest with `fail-fast = false` (`scripts/test-junit.sh`, `.config/nextest.toml`). nextest ends with its `Summary` line, one `FAIL` line for each failed case, and `error: test run failed`. The gate ran the real `shipcraft check` on this repository with one locked case that fails (1,571 cases, about 198,000 bytes). The case's name was in the last 41 lines of stderr in a clone, in a linked worktree, and with `SHIPCRAFT_OUTPUT=full`, which has no `output cut` line. Shipcraft's tail had 37 lines there, because of its 4,096 bytes. The GREEN's adapter gave those 41 lines back with nothing masked. In a worktree the `output cut` line names the file by its absolute path.
6. In the tests of the adapter and of the CLI, the fake `shipcraft` prints only `shipcraft: running the suite ()` on stderr (`shipcraft_check.rs`, `run_green_close.rs`).
7. `shown_line` prints a line of outside text as `shipmaster: > <line>`, with its control characters but tab dropped (`crates/shipmaster-core/src/lib.rs:2211`).
8. The mask that exists is `events::mask` (`crates/shipmaster-adapter-agent/src/events.rs:105`, items 116 and 122); there is no other in the workspace. It catches:
   - given values of at least 8 characters, which are the session's variables with a secret name;
   - everything from a private key's BEGIN to the end of the text;
   - token prefixes, and mixed runs of 32 characters or more;
   - the value after `Bearer`, or after a name with a secret word and `=` or `:`.

   Run on test output, it fails in these ways:
   - It hides names: `test auth::login_works ... FAILED` becomes `test auth:[masked] ... FAILED`.
   - After a private key it drops the rest, so also the failed case's name.
   - It leaves the secret in `https://user:hunter2@host`, `Authorization: Basic <value>`, `password: Some("hunter2")`, `token == 'abc123'`, `\"password\":\"hunter2\"`, a quoted value with a space, a key whose BEGIN was cut away, and a token right after a color code.
9. The gate's GREEN: the 1,584 cases of the workspace pass, with the locked mask cases unchanged; a million random texts of names, signs, quotes and brackets gave the same text when masked again; `cargo fmt --check` and clippy with `-D warnings` are clean; and the real `shipcraft check` closes the lock of the real `shipcraft red`.

## Behavior

### `shipmaster-adapter-shipcraft`

On exit 0 with the "stays open" verdict, `check` reads stderr as text, with a replacement for bytes that are not UTF-8:
1. It makes the text what a log shows. These go: `ESC [` codes to their final character; `ESC ]`, `ESC P`, `ESC X`, `ESC ^` and `ESC _` sequences up to BEL or `ESC \`, or to the end of the line when neither comes; any other ESC with its characters from space to `/` and the one after them (so `ESC ( B`), and a color code such as `[31m` with them, when only control characters stand before its `[`; and control characters but tab, line feed and carriage return. So a code inside a secret cannot hide it from the mask. A carriage return ends a line too, but only after the seam of step 3 (`\r\n` is one end).
2. It splits the text into parts. A line that starts with `shipcraft: running the suite` begins a part and is its label; the text before the first one belongs to the first part.
3. It masks each part whole, and each label, before any cut. The seam: when the last line is Shipcraft's `output cut` line, which says "the last N line(s)", the line before those N and the first of them can be two halves of one line. If the two joined hold something the mask catches, one `[masked]` takes their place, up to the end of that line or to a carriage return in it. The part as it stood is masked too, so a key or a list that opens on the line before the seam still hides its later lines. Shipcraft's N counts line feeds only, so a carriage return in the tail must not move the seam.
4. In each part it drops the blank lines at the start and the end, and keeps the last 41 lines, each cut to at most 400 bytes at a character's boundary. A part with no line left is dropped.
5. It keeps the last 4 parts. When two or more are left, each starts with its label line, cut the same way. One part alone has no label.
6. With no part left, the answer is `StaysOpen`, as today. Else it is `StillFails`, with those lines.

The text that an error of `check` copies is cleaned and masked too; a refusal of Shipcraft's, line by line. There a carriage return ends a line for the mask, and then becomes a space. So the refusal keeps its three lines, and text of the test runner cannot stand as a `Next:` line.

The given values are those of shipmaster's own variables with a secret name (rule 5), each whole and also line by line.

Every other verdict, exit code and error is as today, whatever stderr holds, but for what is masked.

### The mask (`shipmaster_core::mask`)

Each match becomes `[masked]`. Rules 1 and 2 both read the original text, and matches that overlap become one `[masked]`; so a given value that holds a key's BEGIN line cannot hide another key from rule 2 (new). Then rules 3, 4 and 5 run, in this order, each on the result of the one before. A line ends at a line feed or a carriage return. New or changed rules say so.
1. Each given value of at least 8 characters.
2. A private key, from its `-----BEGIN …PRIVATE KEY…-----` to its END (changed). With no END, to the end of the text. An END with no BEGIN before it masks from the END before that one, or from the start of the text (new).
3. In a URL, what stands between `://` and the last `@` before the first `/`, `?`, `#`, quote, `<`, `>` or white space (new).
4. A run of `A-Z a-z 0-9 _ -` of at least 16 characters that starts with `sk-`, `ghp_`, `gho_`, `ghu_`, `ghs_`, `ghr_`, `github_pat_`, `glpat-`, `xoxb-`, `xoxp-`, `xoxa-`, `xoxs-`, `AKIA`, `AIza`, or `ASIA` or `dop_v1_` (both new); or of at least 32 with an upper case letter, a lower case one and a digit.
5. The value after `Bearer` and white space, or after a secret name and a sign. A secret name is a run that, in any case, holds `KEY`, `TOKEN`, `SECRET`, `PASSWORD`, `PASSWD`, `CREDENTIAL`, `AUTH` (so also `authorization`) or `PASSPHRASE` (new), or ends with `_PASS` or `_PWD` (new). `PWD` alone is not one: its value is the folder's path.
   - A sign is made of `=`, `:`, `!` and `>`, with a `=` or a `:` in it (changed: `:=`, `==`, `!=` and `=>` too). One that starts with `::` is a path and not a sign (changed).
   - White space, line breaks, quotes and backslashes can stand around the sign (changed: backslashes), and a `]` before it (new). After `Bearer`, quotes can follow the white space (new).
   - A value that a quote opens, with its closing quote on the same line, is masked whole up to that quote, whatever it holds (changed). In `"…"` a `\"` does not close; a value opened by `\"` closes at `\"`.
   - Any other value ends at white space, a quote, `,`, `;` or `&`, with two exceptions (new). A `(`, `[` or `{` in it takes all up to its closing bracket, when that comes within 4,096 bytes; brackets in quotes do not count. A quote goes in, with all up to its closing quote on the line, when it comes right after a `(`, `[`, `{`, `#`, `$`, `@` or `&`, or when the value before it is only letters of `b`, `r`, `u`, `f`, `c` and `l`, in any case, with those signs (`b'…'`, `r#"…"#`). So `Some("x")`, `[Bearer x]`, `{token: x}` and `['x', 'y']` become one `[masked]`. Closing brackets at the value's end stay, when a bracket that opened in the value has closed before them, as in `map[auth:[Bearer x]]`.
   - When that value is exactly `Bearer`, or after a name with `AUTH` in it `Bearer`, `Basic` or `Token` in any case, it stays, and the value after it is masked (changed). After another name these words are masked, and so is the value after them (new). A value that is only `|`, `|-`, `|+`, `-` or `+`, a mark of YAML, stays, and the one after it is masked (new). None of this applies when a sign follows the word, or in a quoted value.
   - A secret name inside a masked value still counts as a name (new): of `auth: password: hunter2` both `password:` and `hunter2` are masked. Nothing that stood in a value is shown because it looks like a name.

Masking by pattern cannot promise to catch every secret (L3).

### `shipmaster-core`

`StillFails` refuses exactly where `StaysOpen` does: no commit, no second check, the lock stays open. Before the refusal, and before the session's final message, it prints the header line below and then each line through `shown_line`.

### Docs (the GREEN's edits)

- `docs/agents/README.md`, the paragraph on item 048's check: when the cases fail outside too, the run's log shows the end of what `shipcraft check` printed, with secrets masked by pattern (item 139).

## Frozen interface

```rust
// shipmaster_core
#[non_exhaustive]
pub enum LockCheck {
    Closes { lock: String },
    StaysOpen { lock: String },
    NoOpenLock,
    /// As `StaysOpen`, with the end of what the check printed, already masked: 1 to 168
    /// lines, at most 41 and a label for each of at most 4 suites.
    StillFails { lock: String, output: Vec<String> },
}

// shipmaster_core::mask
pub const MASK: &str = "[masked]";
pub fn mask(text: &str, secrets: &[String]) -> String;
/// Whether `name` holds a secret word, ignoring case.
pub fn secret_name(name: &str) -> bool;
```

On stdout, after `shipmaster: green ended: exit 0`:

```text
shipmaster: outside the session, shipcraft check printed:
shipmaster: > <line>
```

The header does not start with `shipcraft check`: the helper `no_close` of `green_close.rs`, which the new cases copy, takes such a line for a close.

The refusal of `StillFails`, exit 1:

```text
shipmaster refused: lock <lock> is still open after the green commit
Why: Shipcraft's commit hook keeps a lock open while one of its locked cases fails; shipcraft check outside the session: locked cases still fail; lock <lock> stays open; the run's lines above show the end of what it printed
Next: <today's>
```

The Why of `StaysOpen` does not change.

What a fake `shipcraft` must print for this path: on `check`, exit 0, the line `shipcraft: locked cases still fail; lock <path> stays open.` on **stdout**, and the test command's output on **stderr**. A verdict line on stderr is not read as a verdict.

Unchanged: the trait `ShipcraftCheck`, the one call of it, its arguments, the order of every other call, the rescue's two lines, every journal row, JSON document and exit code.

## Acceptance criteria (countable)

In `crates/shipmaster-adapter-shipcraft/tests/shipcraft_check_output.rs` (new), with the harness of `shipcraft_check.rs`:

1. `a_failing_check_gives_the_end_of_its_output`: the exact lines, without the `running the suite` line and the blank ends, and with Shipcraft's `output cut` line last. Fails at RED.
2. `the_output_is_bounded`: 41 lines are all kept, and of 42 the first goes; a line of 400 bytes stays whole, and one of 401 is cut, also when the cut falls inside a character; bytes that are not UTF-8. Fails at RED.
3. `each_suite_keeps_its_own_end`: the first suite fails, and the second passes with 42 short lines and no `output cut` line: the failed case's name is there, each part after its label. Two suites with one that printed nothing: no label. Of 5 parts the first goes. Text before the first label is in the first part. A label is masked, and cut at 400 bytes. Fails at RED.
4. `with_nothing_to_show_the_answer_is_todays`: an empty stderr, only blank lines, only the `running the suite` line: `StaysOpen`. Control: passes at RED.
5. `other_verdicts_do_not_read_the_output`: `Closes` and `NoOpenLock` with a failing runner's text on stderr; "stays open" on stderr with "closes" on stdout; exit 1 with a refusal after that text. Each is today's answer. Control: passes at RED.
6. `secrets_are_masked_before_the_cuts`: a token that crosses byte 400, in a line and in a label; a `password:` on the line that goes and its value on the first of the 41; a private key whose BEGIN is above the 41 lines, with the failed case's name after its END; a token between color codes, after `ESC ( B`, and beside a link (`ESC ]8;;`); a value split at the seam, also with a carriage return in the tail; and a seam with no secret, whose lines both stay. Fails at RED.
7. `errors_of_the_check_are_masked`: `token=abc123` on stderr with exit 2, and in the first line of a refusal with exit 1, which keeps its three lines, also with a carriage return and `Next: ` in the first; a token right after `ESC ( B`; a deadline whose last line holds `token=abc123`. Fails at RED.

In `crates/shipmaster-core/tests/mask.rs` (new), as tables of exact results:

8. `values_urls_and_keys_are_masked`: an example of each new or changed rule, one of each old one, and a given value of 8 characters beside one of 7; a key whose BEGIN and END lines are given values; a name inside a value, in YAML, in braces, after an empty variable, and `password=mykey:abc123`, which shows nothing of its value; lists, `map[Authorization:[Bearer x]]`, and the literal prefixes; `password="Xk9!pq(" next`, `password=Xk9!pq( next` and `password="basic" next`; masking a result again changes nothing. Fails at RED.
9. `names_that_look_like_secrets_stay`: `auth::login_works`, `my-tokens::session_keys`, a Rust panic line of `auth::token_expires`, `test_auth.py::TestToken::test_password_is_kept`, a long name in lower case, a commit's SHA, a certificate with a short body (L3), `PWD=` and `PASS:` lines, a URL with an `@` in its path, and Shipcraft's `output cut` line. Control: passes at RED.

In `crates/shipmaster-adapter-agent/tests/events_shared_mask.rs` (new):

10. `events_use_the_core_mask`: `events::mask` keeps `auth::login_works` and masks `https://user:hunter2@host`. Fails at RED.

In `crates/shipmaster-core/tests/green_check_output.rs` (new), with the fakes of `green_close.rs`:

11. `the_output_comes_before_the_final_message_and_the_refusal`: the exact progress lines and the three lines of the refusal; a line with control characters, and a blank line in the middle. Fails at RED.
12. `a_lock_whose_cases_fail_is_never_closed`: with `StillFails`, also one whose text says that all locked cases pass: one check, no close commit, no `stage_all` after the RED's, and no `green committed` line. Control: passes at RED.
13. `without_output_nothing_new_is_printed`: `StaysOpen` gives today's lines and today's Why. Control: passes at RED.

In `crates/shipmaster-cli/tests/run_green_check_output.rs` (new), with the harness of `run_green_close.rs`:

14. `the_log_names_the_case_that_fails_outside`: a fake check with a runner's text on stderr, which also holds `hunter2` in a URL and in nested YAML, the bare value of the variable `SERVICE_API_TOKEN`, and the second line alone of a variable with two lines: the case's name is on stdout, no secret is on stdout or stderr, stderr has three lines, the lock file's bytes are those of the open lock, two commits, and `check` ran once. A second run, whose check exits 2 with that bare value on stderr, shows it nowhere. Fails at RED.

### Locked cases changed in place

None.

### Locked cases the change could affect

- `nonmatching_check_verdict_keeps_refusal_and_final_message` (core, `green_close.rs`): it builds `StaysOpen { lock }`, whose form and text stay.
- `exit_zero_can_leave_lock_open` (`shipcraft_check.rs`) and `outside_check_still_failing_keeps_open_lock_and_shows_why` (`run_green_close.rs`): their stderr holds only the line that is left out (fact 6).
- `committed_green_with_open_lock_shows_final_message_and_refuses` (CLI, `run_green.rs`): its check fails with exit 97, which is an error and not a verdict.
- `mask_hides_secrets_and_keeps_plain_text` and `the_sessions_secret_environment_values_are_masked` (`session_events.rs`), `events_mask.rs` and `codex_events.rs`, in the agent adapter: their results stay the same under the new rules (run in the gate).

| Boundary | Cases |
|---|---|
| Something to show, nothing | 1, 4, 11, 13 |
| 41 lines, 400 bytes | 2 |
| One suite, several | 3 |
| Never a close | 5, 12, 14 |
| A secret, a name that looks like one | 8, 9, 10, 14 |
| Mask before each cut | 6 |
| Errors | 7 |

## Limits and open points for later items (not tested here)

- L1: a resumed item with commits after its RED and the lock still open is refused with item 048's hand steps, and runs no check. A later item can run the same check and close there; it would reverse item 048's choice 9.
- L2: these paths still refuse with no check: a session that timed out or failed after its commit, two open locks, a tree left with changes, and a GREEN that left a wrong-test report, also when only the sandbox failed the test. Nor does a GREEN whose files shipmaster committed itself, the usual path when the agent's sandbox cannot commit: when the hook keeps the lock open on that commit, the refusal names no case either (`lock_closed`; `no_check_after_orq_commit_failed_exit_or_timeout`, `green_close.rs`).
- L3: the mask works by pattern and cannot promise to catch every secret.
  - It does not catch a secret with no name, prefix or listed shape near it. Examples: `--password hunter2`, `<password>hunter2</password>`, `('x-api-key', 'abc123')`, `pass=hunter2`, `Authorization: ApiKey hunter2` (only `ApiKey` is masked), a URL whose password holds a `/`, and `password::hunter2`, which reads as a path.
  - It does not catch the rest of an unquoted value after a space, `,`, `;`, `&` or a quote inside it, so in a YAML block or list only the first word; the items after the first of a list that is not closed within 4,096 bytes; a token that its printer wrapped over two lines; a half that Shipcraft's own cut left alone, or the first characters of a token cut at its 4,096 bytes.
  - It does not catch the later lines of a name, or of a key's BEGIN line, that the seam cuts in two, nor the second half of a value that the seam cuts when its name is on an earlier line. Step 3 joins only the two halves.
  - In escaped JSON, a bracket inside a `\"…\"` string counts as a bracket, so `\"tokens\":[\"a]b\",\"hunter2\"]` shows what comes after the `]`.
  - On a deadline, only the last line reaches the refusal, so a name on the line before it, or a color code right before a token, can hide the secret from the mask.
  - It can hide too much, also the failed case's name:
    - the word after a heading or a runner's prefix that ends with a secret name and a sign, also on the next line (`failures in auth:` and then `login_works`, `● auth: rejects_expired`, `TestAuth: login_works`, `key:` in a diff), and the word after an empty `password=""`;
    - everything after a key's BEGIN with no END, and everything before an END with no BEGIN, also when a test only mentions that line. A real key that a cut left in half looks the same, so the mask takes the safe side;
    - what stands in brackets after a name and a sign (`let token = { … }` in a compiler's message);
    - a name of 32 characters or more with both cases and a digit (`TestOAuth2TokenRefreshWithExpiredCredential`), and a certificate's long lines.

    Shipcraft's file still has it all (L5).
  - A session's final message, and what other commands print, still go to the log unmasked.
- L4: `shipmaster pending` shows the three lines of the refusal, not the lines above it. The entry names the log.
- L5: a runner that prints its failures only at the start of its output can leave them out of the 41 lines. With nextest, one `FAIL` line for each case, only the last ones show when dozens fail. When Shipcraft cut that output, the last line names the file that has all of it. When it did not (more than 41 lines in 4,096 bytes or less), no line names it. The file is the one `git rev-parse --git-path shipcraft/output/hook.log` gives, until the next commit or check writes it again, and there is none with `SHIPCRAFT_OUTPUT=full`.
- L6: with more than 4 suites that print something, the first ones are not shown.

## Expected size

14 cases, all new, 5 of them controls (4, 5, 9, 12 and 13). The cap is 24.

Product lines, measured by the gate with `git diff --no-renames --numstat`, without tests and docs: 446 added and 141 removed (core 289 and 0, 274 of them the mask's file; Shipcraft adapter 151 and 4; agent adapter 6 and 137). The docs add 1 line. About 120 of the added lines are the mask that moves. The limit is 694 added; at 1.44x, 446 is about 642. Tests: 1,298 lines in 5 new files, most of them copied fakes.
