# Item 031: the stale-base gate, `orq queue` fetches `origin`'s `main` before a fresh start (0.2 Flow)

Area: cli, queue, git

Before `orq queue` starts a fresh item, it fetches `origin`'s `main` in that project, once per project per plan, into `refs/remotes/origin/main` only. When the local `main` is behind it, no fresh item of that project starts, resumes still run, and the queue and `orq status` both name `git -C <project> pull --ff-only`. A failed fetch prints one notice for that plan, and the last fetched `origin/main` decides; with no fetched `origin/main` at all, the project's fresh items wait. `orq status` reads the last fetched ref and never fetches. orq never moves `main`.

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure), and re-checked against main at 9ab1215 after items 030 and 035 merged (fact 16). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: no split. 15 criteria, at most 24 cases, the most the task allows.
- choice 2: two new core ports. `BaseRead` (`base_state`, reads only) and `RemoteBase: BaseRead` (`fetch_base`). `GitCli` in `orq-adapter-git` implements both, as it implements item 028's `ItemBranches`. The exact git commands are in Behavior. The fetch is `git fetch --refmap= --no-tags --no-prune --no-write-fetch-head --no-recurse-submodules --no-auto-maintenance --quiet origin +refs/heads/main:refs/remotes/origin/main`, with `GIT_TERMINAL_PROMPT=0` and `credential.interactive=false` in its environment.
- choice 3: "main" is a new core constant `BASE_BRANCH = "main"`: spec-05's `main` and item 017's `BASE`. The CLI's private `BASE` becomes `orq_core::BASE_BRANCH`, so the value is written once.
- choice 4: no planner change. The gate is item 022's `ProjectFacts::with_stale_base()` and its step 11, which already holds only fresh starts. The reason stays `WaitReason::StaleBase`. The texts that name `git -C <path> pull --ff-only` come from the project's path, in the view and in the loop.
- choice 5: `orq status` reads the base through a new optional builder `StatusPorts::with_base_read` (item 028 choice 12). It takes a `&dyn BaseRead`, so the view cannot fetch: the type has no fetch. `ProjectView::facts()` then sets the stale base when the last fetched `origin/main` is ahead of `main`, or when the read failed (fail closed). The view and the loop share that rule.
- choice 6: the loop fetches through a new optional builder `QueuePorts::with_base_fetch` (item 030's rule). It fetches only a project that has a fresh start in the plan, at most once per project per plan. When a fetch holds a project, the loop plans again with that fact added. It then fetches a project that only gets a fresh start in that new plan. spec-05's "tick" is read as item 030's plan (open decision (g)).
- choice 7: a failed fetch. When a fetched `origin/main` exists, it decides, and the queue prints one notice for that plan, which names every project whose fetch failed. When no `origin/main` was ever fetched, the project's fresh items wait (fail closed), with a wait line (open decision (a)). A read that fails after a fetch that worked also holds the project's fresh items.
- choice 8: the queue prints one stale-base line per project when a fresh item of that project waits for its base. It prints a line once per distinct text. This answers item 030's open decision (c) for the stale base only. Item 030's other lines and its choice 11 stay.
- choice 9: `orq status` keeps item 028's last line, `stale base: not checked; orq status never fetches`, while no project was checked (no `origin`, no fetched `origin/main`, or the project cannot be read). Once one project was checked, the line is `stale base: checked against the last fetched origin/main; orq status never fetches`.
- choice 10: the JSON stays version 1 (item 019's rule). Each project gains `stale_base_behind` and `stale_base_detail`. `stale_base` gains the values `current`, `behind` and `unknown`, which item 028's table and its choice 7 left to this item.
- choice 11: additive only. No locked test changes. No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change.

Open decisions for Victor, raised in the PR:
- (a) choice 7: an `origin` whose `main` was never fetched, and whose fetch fails, holds that project's fresh items (fail closed). Each plan with a fresh start there fetches again. The wait line prints once. The other option was to start them unchecked, as for a project with no `origin`. That option was not taken, because the gate's job is to keep a fresh item off an unknown base. The cost: a project whose `origin` is unreachable from its first day, or has no `main` (fact 6), gets no fresh start from the queue until the person fixes or removes `origin`. Meanwhile `orq status` shows that project `not_checked` and its fresh items `can start`, because the view never fetches (Limits).
- (b) no fetch timeout. `GitCli` waits for git with no limit, and the loop has one thread. A fetch that never ends stops this `orq queue`'s starts, its end lines and its idle exit for every project, until git ends or the person stops the queue. Nothing is printed meanwhile. Children keep running. A timeout needs a kill of git's process and a test knob for the time. A later item can add it as an additive `GitCli` builder (Limits).
- (c) choice 8 closes item 030's open decision (c) only for the stale base. The other "why that one waits" lines stay with `orq status`.
- (d) item 030's open decision (e). `GitCli` drops every inherited `GIT_*` variable (fact 10). So item 030's `GIT_TERMINAL_PROMPT=0` does not reach the git calls that orq itself makes in a child. It still reaches the git of `shipcraft`, `gh` and the agents, so item 030's open decision (e) stands for them. This item sets `GIT_TERMINAL_PROMPT=0` and `credential.interactive=false` on the queue's own fetch, inside the adapter. It changes nothing for the children.
- (e) a `main` that diverged from `origin/main` (commits on both sides) counts as behind. The named `git pull --ff-only` then fails, and git says why. The person merges or rebases by hand. A `Diverged` state with its own text was not taken: spec-05 names that one command, and the fix there is the person's choice.
- (f) the Area line is `cli, queue, git`: this item adds the `BaseRead` and `RemoteBase` impls to `orq-adapter-git`.
- (g) spec-05 says "once per project per tick" and "one notice for that tick". Item 030 plans at its start, at each child's end and every 30 s (`QUEUE_TICK`). This item counts each plan as a tick. So a project is fetched at most once per plan, not once per 30 s, and the notice prints at most once per plan.

The file is `docs/items/item-031-stale-base-gate.md`, so the branch is `item/031-stale-base-gate`.

Sources. From spec-05 (the queue, limits and area lock, 0.2 Flow): its "Stale base" bullet; its `orq status` bullet ("It writes no file and does not fetch: the stale-base check uses the last fetched `origin/main`, and the view says so"); its idle-exit bullet ("for example when its only remaining reason is a stale base"); its criterion 21; and the fetch half of criterion 25. Also the 0.2 slicing row for item 031, which is not in the repository ("Stale-base gate. RemoteBase port in orq-adapter-git (fetch --no-tags origin main, behind count, no origin). The queue fetches before a fresh start; the failed-fetch fallback with one notice per tick; resumes not gated. orq status gains the read of the last fetched origin/main (no fetch) and its wait reason. Criterion 21. Depends on 030"). Also from:
- spec-04: exit codes, and every JSON output has a schema version;
- ADR-004 (ports and adapters) and ADR-009 (orq never merges; external calls are typed actions of the orchestrator);
- item 017: `BASE`, the worktree made from `main`;
- item 019: the JSON versioning rule;
- item 022: `ProjectFacts::with_stale_base`, step 11, the merge of repeated facts;
- item 028: `StatusPorts`, `gather_project`, `ProjectView`, `status_view`, its choice 7 and its JSON table;
- item 030: `queue_loop`, `QueueFactsRead`, `QueuePorts`, `queue_facts_of`, its open decisions (c) and (e).

Items 001 to 030, 034 and 035 are merged on main at 9ab1215 (item 030 in PR 42, item 035 in PR 44). This item was drafted at 63da25a and re-checked against 9ab1215 (fact 16). It builds on item 030's merged code: `queue_loop`, its steps and its lines, `QueueFactsRead`, `QueuePorts`, `queue_facts_of`, the fakes of its `queue_loop.rs` and the fixtures of its `queue.rs`. Item 030's doc names its steps; its merged tests name the fixtures differently, and the criteria below say how.

Today item 022's planner has a stale-base fact and a `StaleBase` wait, but nothing sets the fact. `orq status` prints "not checked", and item 030's loop would start a fresh item on a `main` that is many commits old. Its worktree is made from that `main` (item 017), so the RED and GREEN sessions work on old code and the PR conflicts later. This item adds the check. The queue fetches `origin`'s `main` before a fresh start and holds the project's fresh items while `main` is behind. The view reads the last fetched ref and says so.

## Discovery card

- Problem:
  - A queue that starts fresh items unattended makes each worktree from the local `main` (item 017). When a person merged PRs on GitHub and did not pull, every new item starts from an old base: paid sessions on old code, and a PR that conflicts.
  - Moving `main` is the person's act (spec-05: "orq never moves `main`"; ADR-009). orq can only see that `main` is behind and say what to run.
  - `orq status` must stay read-only (spec-05 criterion 25): it may read the last fetched ref but never fetch.
- Success signal, with the real binary, real git, a local bare `origin` and a fake `shipcraft`:
  - with `origin` one commit ahead of `p1`'s `main`, a fresh item `901` and a resumable worktree `902` in Now, `orq queue <Q> --once` prints the stale-base line that names `git -C <P1> pull --ff-only`, resumes `902`, starts no fresh child, moves `refs/remotes/origin/main` to `origin`'s tip, and leaves `main`, every local branch and every tag as they were;
  - after the test runs `git -C <P1> pull --ff-only`, a second `orq queue <Q> --once` starts `901`;
  - with `origin`'s URL pointing to a folder that does not exist, `orq queue <Q> --once` prints one notice and the last fetched `origin/main` decides. With no fetched `origin/main`, it starts nothing fresh. `orq status <Q>` twice prints the same bytes as before the URL changed, writes nothing and runs no `git fetch`.
- Out of this item:
  - moving `main`, and any `pull`, `merge` or `reset` by orq (spec-05, ADR-009);
  - a fetch timeout (open decision (b));
  - wait lines for reasons other than the stale base (item 030 choice 11);
  - the keep-running lines and exit 128 + n on a signal, and adopting children of a dead queue (spec-05 criteria 13, 14 and 23: item 032);
  - another base than `main`, or a remote other than `origin`.
- Process:
  - The RED writes five new test files: `crates/orq-core/tests/queue_stale_base.rs`, `crates/orq-core/tests/status_base.rs`, `crates/orq-adapter-git/tests/remote_base.rs`, `crates/orq-cli/tests/status_stale_base.rs` and `crates/orq-cli/tests/queue_stale_base.rs`. The two `orq-cli` files reach the shared fixtures as `report.rs` does: `#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`.
  - Stubs:
    - a new module `crates/orq-core/src/stale_base.rs` with `BASE_BRANCH`, `BaseState`, `BaseRead`, `RemoteBase` and `BaseFetch` in full, but `BaseState::name` and `detail` stubbed. `crates/orq-core/src/lib.rs` gains `mod stale_base;` and `pub use stale_base::*;` right after item 030's `pub use queue_loop::*;`;
    - in `status.rs`: the field and `StatusPorts::with_base_read` in full, `ProjectView`'s two fields and getters in full, and `gather_project` reads the field once (`let _ = ports.base_read;`) and fills nothing;
    - in `queue_loop.rs`: `QueueFactsRead::with_base` and `bases` in full, and `QueuePorts::with_base_fetch` and its field in full;
    - at the end of `crates/orq-adapter-git/src/lib.rs`: `impl orq_core::BaseRead for GitCli` and `impl orq_core::RemoteBase for GitCli`, whose methods return `Err(Failed { what: <"git remote" or "git fetch">, detail: "stub" })`.
  - The RED changes nothing in `orq-cli/src`. Before the GREEN, these fail: criteria 1 to 6 (the stubbed names, and item 030's loop, which has no gate), criterion 8 (the stubbed gather), the adapter cases (stubs) and the binary cases (no fetch, item 028's last line, no new JSON keys). Criterion 7 is a control that passes before the GREEN: it pins that the loop without the new builder stays item 030's.
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`. orq runs `shipcraft red` and commits `test: RED for item 031`, or the RED commits the tests, the stubs and the lock together.
  - The GREEN edits spec-04's and spec-05's lines (Behavior, "Docs").

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS (Darwin 27.2.0) with git 2.54.0 (Apple Git-157) and rustc and cargo 1.99.1. The runs used throwaway repositories under the scratch folder with a local bare `origin` (no network), with `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`, and a scratch copy of the tracked files at 63da25a (`git archive`) with its own target folder. All were deleted afterwards. Nothing ran in the real checkout but reads. No agent, `gh` or `shipcraft` ran.

1. No `origin`: `git remote get-url origin` printed `error: No such remote 'origin'` and exited 2. With `origin` added and nothing fetched, it printed the URL and exited 0, and `git rev-parse --verify --quiet refs/remotes/origin/main^{commit}` printed nothing and exited 1.
2. The fetch `git fetch --no-tags --no-write-fetch-head --no-recurse-submodules --no-auto-maintenance --quiet origin +refs/heads/main:refs/remotes/origin/main` exited 0. `origin` held `main`, a branch `other` and tags `v1` and `v2`. Afterwards `git for-each-ref` showed only `refs/heads/main` and `refs/remotes/origin/main`: no `origin/other`, no tag, no `FETCH_HEAD`. `find -newer` listed only `refs/remotes/origin/main` and its reflog under `.git/logs` (plus objects when `origin` had new commits). `refs/heads/main` kept its sha. Without `--no-tags`, the same refspec brought `v1` and `v2` (tags that point into the fetched history are followed), so `--no-tags` is needed.
3. The person's own config. With `fetch.prune=true`, `fetch.pruneTags=true`, `remote.origin.tagOpt=--tags`, a stale `refs/remotes/origin/gone` and a local tag, the same fetch (with and without `--no-prune`) changed only `refs/remotes/origin/main`, and `refs/remotes/origin/HEAD`, a symbolic ref to it, so only its target moved. `origin/gone` and the local tag stayed. A `reference-transaction` hook saw exactly one ref update, `refs/remotes/origin/main`, in its `preparing`, `prepared` and `committed` calls. A second check: a clone made before `origin` had any tag, with `fetch.prune=true` and `remote.origin.tagOpt=--tags`; then `origin` got tag `v1` on `main` and tag `v0` on a branch `other`. The fetch with `--no-tags` changed only `refs/remotes/origin/main` and brought no tag and no `FETCH_HEAD`. The same fetch without `--no-tags` brought `v0` and `v1`. So `--no-tags` wins over `tagOpt`.
4. `--refmap=`. A refspec on the command line does not stop git from also applying the configured `remote.origin.fetch` mappings to the refs it fetches.
   - Setup: a clone on a branch `work`, with `git config --add remote.origin.fetch '+refs/heads/main:refs/heads/main'` (a mirror-style line), and `origin` one commit ahead.
   - Without `--refmap=`, fact 2's fetch moved `refs/heads/main` from 7e5fb62 to 2faa45d, `origin`'s tip.
   - With `--refmap=` added, `refs/heads/main` stayed at 7e5fb62, and only `refs/remotes/origin/main` moved to 2faa45d.
   - With the same config and `main` checked out, the fetch without `--refmap=` failed with `fatal: refusing to fetch into branch 'refs/heads/main' checked out at ...`. With `--refmap=`, it worked and moved only `refs/remotes/origin/main`.
   - Fact 3's config (prune, `pruneTags`, `tagOpt`, a stale `origin/gone`, a local tag, `origin/HEAD` removed, an untracked file), re-run with the full command of Behavior and `GIT_TERMINAL_PROMPT=0`, `GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=credential.interactive` and `GIT_CONFIG_VALUE_0=false` in its environment: exit 0. `for-each-ref` differed only in `refs/remotes/origin/main`, now `origin`'s tip. There was no `FETCH_HEAD`, and `git status --porcelain` was unchanged.
5. Behind count: `git rev-list --count refs/heads/main..refs/remotes/origin/main --` printed `0` when they were equal and when `main` was only ahead. It printed `2` after `origin` got two commits and was fetched, and `2` again when `main` also had one commit of its own (diverged). With a file or a tag named `main`, the short form `main..origin/main` warned `refname 'main' is ambiguous`; the full ref names do not.
6. Failures:
   - A URL to a folder that does not exist gave exit 128. Its first line was `fatal: '<path>' does not appear to be a git repository`, followed by three more lines ending `and the repository exists.`. `refs/remotes/origin/main` kept its sha.
   - An `origin` with no `main` gave exit 128 and `fatal: couldn't find remote ref refs/heads/main`.
   - A checkout with no local `main` gave `git rev-parse --verify --quiet refs/heads/main^{commit}` exit 1, and `git rev-list` exit 128 (`fatal: bad revision ...` with `--`).
7. `GIT_TERMINAL_PROMPT=0` with an `https://127.0.0.1:9/x.git` origin and stdin `/dev/null`: exit 128, `fatal: unable to access ...: Couldn't connect to server`, no prompt. A server that asks for a password was not measured.
8. Reads write nothing. The checkouts: one with `origin` fetched, one with `origin` never fetched, one ahead, and one with no local `main`. In each, `git remote get-url origin`, the two `rev-parse --verify --quiet` calls and the `rev-list --count` left `find -newer <stamp>` empty.
9. `git pull --ff-only` in a clone that was two commits behind fast-forwarded it (the clone's `main` tracks `origin/main`). In a checkout whose `main` has no upstream (`git remote add` then a fetch), it exited 1 with `There is no tracking information for the current branch.` (Limits).
10. Code read at 63da25a:
    - `GitCli::run` (`crates/orq-adapter-git/src/lib.rs` 47 to 91) clears the environment. It copies back every variable whose name does not start with `GIT_`, also from `with_environment`, then sets `GIT_CEILING_DIRECTORIES`. So an inherited `GIT_TERMINAL_PROMPT=0` (item 030's children) never reaches its git. It uses `Command::output()` with no process group of its own. Its `ended` helper keeps the last non-blank stderr line, which for fact 6's first failure is `and the repository exists.`. So the fetch's error keeps the first `fatal:` line instead. A `grep` of `crates/*/src` finds no other git caller in orq.
    - The planner (`crates/orq-core/src/queue.rs`) has `ProjectFacts::with_stale_base` (226 to 229). It merges repeated `ProjectFacts` of one project by OR-ing the stale base (372 to 386). Its step 11 (659 to 662) gives `Waits(StaleBase)` only when the entry is not a resume. `queue_plan.rs` pins it (`stale_base_blocks_only_fresh_starts_in_its_project`, `stale_base_reason_precedes_area_and_limits`). So a second `ProjectFacts::new(p).with_stale_base()` appended to the facts makes `p` stale with no other change. `ProjectFacts` derives `PartialEq`.
    - Item 028:
      - `StatusPorts` has five ports and no builder yet (`status.rs` 137 to 160);
      - `ProjectView::facts()` never calls `with_stale_base()` (292 to 306);
      - the view's last line is fixed (842);
      - the `StaleBase` row's text is `waits: stale base` (921 to 922), and no test pins it;
      - the CLI writes `"stale_base": "not_checked"` (`main.rs` 1218), and `STATUS_VERSION` is 1.
    - `orq-cli`'s `BASE` is `"main"` (`main.rs` 41). orq calls no `git pull`, `merge`, `push`, `reset`, `rebase` or `fetch` today. Its only ref write besides `worktree add` and `commit` is item 017's `update-ref -d` of a branch it made (`lib.rs` 570).
11. Locked tests that see the change: item 028's `crates/orq-cli/tests/status.rs` criterion 28.
    - It gives `p1` an `origin` that was never fetched.
    - It asserts byte-equal outputs, an unchanged snapshot of every path (mtimes included), no `FETCH_HEAD` and no `refs/remotes`.
    - It asserts no git call whose first word is `fetch`, `pull`, `push`, `gc`, `status`, `update-ref`, `update-index`, `commit`, `switch`, `checkout`, `branch` or `reset`.
    - This item's reads there are `remote get-url origin` and one `rev-parse --verify --quiet`, which write nothing (fact 8). The project is "not checked", so its last line stays item 028's.
    - Every other locked status fixture has no `origin`.
12. The draft's frozen interface compiled in the scratch copy at 63da25a, with item 030's interface stubbed from its doc and this item's stubs, plus a scratch test. That test built `StatusPorts::new(&git, ..).with_remote_base(&git)` from one `GitCli`, a CLI-side `BaseFetch` over `GitCli::new(path).fetch_base(base)`, and `QueueFactsRead::with_base`. `cargo fmt` and `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` were clean, and `orq-arch` passed. This revision's interface (`BaseRead`, `RemoteBase: BaseRead`, `with_base_read`, `BASE_BRANCH`) was compiled at 9ab1215 (fact 16).
13. Today's `orq status` on criterion 12's fixture, made in throwaway repositories. It was built from the scratch copy, so it has 63da25a's behavior. Its output was exactly criterion 12's first bullet's lines but three:
    - the `project p1` line without the `; stale base: ...` part;
    - `now p1 901: waits: shares the whole project with item 902; areas a`. Item 022's step 11 comes before the area step, so after the GREEN the stale base names the wait;
    - item 028's last line.

    On criterion 14's first fixture, with the item lock text `{"v":1,"pid":4242,"project":"p1","id":"902","areas":"b","since":"2026-12-06T14:03:06.120Z"}` and the rows at `14:03:07.120Z`, it printed `project p1 <P1>: work in progress 1 of 2: 902 (b)`, `now p1 901: can start (fresh); areas a` and `now p1 902: can start (resume); areas b; last green 1 interrupted`. So the first plan has a fresh start in `p1`, and the queue fetches.
14. The resume child by hand on that fixture: `orq run <P1> 902 --worktree --queue=<Q>`, with criterion 14's fakes on `PATH`: a `shipcraft` that exits 97, recording `gh`, `codex` and `claude`, and a recording `git` shim. It printed `orq: worktree <P1>.orq/item-902 reused for item/902-w`, the kept line, and `orq refused: shipcraft status failed`, and exited 1. The fake `shipcraft` wrote `hold/item-902.pid`. No `gh`, `codex` or `claude` ran. Its git calls were two `rev-parse` and one `worktree`. `refs/heads/main` and every local branch kept their shas. The item lock's text then held the child's own pid and a new `since`.
15. At 63da25a the locked cases are 601 (`#[test]` in `crates/*/tests/*.rs`); at 9ab1215, with items 030 and 035, they are 638. At both, `grep` finds no `BaseState`, `BaseRead`, `RemoteBase`, `BaseFetch`, `BASE_BRANCH`, `with_base_read`, `with_base_fetch`, `base_state` or `fetch_base` under `crates`.
16. Re-checked at 9ab1215 (items 030 and 035 merged), in a scratch copy (`git archive`) with its own target folder, deleted afterwards:
    - The Frozen interface, written as the RED's stubs exactly as below, with `mod stale_base;` right after `pub use queue_loop::*;` (item 035's `mod lock_areas;` follows), and scratch tests that call it as the criteria do: `cargo build --workspace --all-targets --locked`, `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` were clean. `let _ = ports.base_read;` in `gather_project` and `let _ = ports.base_fetch;` in `queue_loop` keep the two new fields from `dead_code`.
    - The code: `StatusPorts` still has no builder; `ProjectView` has one literal, in `gather_project`; the view's last line is still `status.rs` 842 and the `StaleBase` row 922; `tool` is `pub(crate)`, and the loop uses it. Item 030's `ChildProcesses` sets `GIT_TERMINAL_PROMPT=0` (`children.rs` 106), as open decision (d) says. The CLI's `BASE` is `main.rs` 46 and `"stale_base": "not_checked"` 1355. Item 030's `QueueFacts` impl is `GatheredFacts`. It and `orq status`'s `gather_queue` both call `gather_projects`, which holds the CLI's one `StatusPorts::new`. No merged case calls `queue_facts_of`.
    - Item 030's merged test files name their fixtures differently from item 030's doc; the criteria's fixture lists map them. With its fakes, a child that starts and never ends makes the virtual clock panic `loop did not end`, and the lock's release then panics on the poisoned log, which aborts the whole test binary (SIGABRT). Before the GREEN, item 030's loop starts the fresh items that the gate holds, so the criteria give each such item an end (core fixtures).
    - A throwaway GREEN written from Behavior, thrown away afterwards, passed criteria 1 to 8 as written, criteria 9 to 11 except their `snap` equalities (the `READS` of criterion 10 only counted; fact 8 covers the reads' writes), and criteria 12 to 15's lines, JSON values, refs, fetch lines and `git-calls` counts, run by hand on the fixtures' setup with the real binary (not criterion 13's `snap` and `for-each-ref` equalities). It also passed every locked case of `orq-core`, `orq-adapter-git` and `orq-cli`. Before the GREEN, with the stubs, criteria 1 to 6 and 8 failed by their assertions, and criterion 7 and criterion 3's last two bullets passed.
    - Item 035's `start_areas` adds `symbolic-ref`, `show-ref` and `cat-file` reads to a fresh child's start. A resume child reads its kept worktree. None of these words is in criterion 14's list. Item 035's run-lock retry only waits out a shared reader. In criteria 14 and 15, the gather releases its probe before the spawn, and no `orq status` runs while a child runs, so a child takes the run lock at its first try.

Read in full for this item: spec-05, item 028 (Status, Choices, Behavior to its JSON table, and Limits), item 030 (all), the planner's facts and steps, and `status.rs`'s ports, view and `status_view`. Also `orq-cli`'s `status`, `gather_queue` and `status_json`, `GitCli::run`, `ended` and `ItemBranches`, the CLI test support, and item 028's `status.rs` and `status_view.rs` fixtures and criterion 28. Read in part: item 022 (its choices and criterion 19), item 017 (choice 3, `BASE`), item 019 (its versioning rule), item 020 (structure), and the blueprint. Only grepped: the roadmap, the PRD, spec-04, the ADRs, and items 012, 013 and 024 to 027.

Not measured: Linux (CI, ubuntu, is the check); git older than 2.54; a real GitHub `origin` over ssh or https with a credential helper; a fetch that hangs; ssh questions on `/dev/tty`.

## Choices

1. Split or not. 15 criteria and at most 24 cases (Expected size), the task's limit. The item stays whole. If the RED review goes over 24, criteria 12 and 13 (`orq status`) move to a follow-up, and this item keeps the ports, the loop and the queue's binary cases.
2. The ports.
   - `BaseRead::base_state(base)` reads only. `RemoteBase: BaseRead` adds `fetch_base(base)`: one fetch, then the read. `GitCli` implements both; it already runs git per project with its ceiling (item 028's `ItemBranches` is the model).
     - The split puts spec-05 criterion 25 in the types. `orq status`'s gather gets a `&dyn BaseRead`, which has no fetch.
     - Rejected: one trait with both methods (the view would hold a port that writes); a new adapter crate (a blueprint change for one impl); a path argument on each method (every other git port is per project). `BaseFetch` (choice 6) is the loop's port over a per-project `RemoteBase`. It takes the project because the loop has one port for all projects.
   - `base_state(base)`, four reads in order:
     1. `git remote get-url origin`: exit 2 means no `origin`;
     2. `git rev-parse --verify --quiet refs/remotes/origin/<base>^{commit}`: exit 1 means never fetched;
     3. `git rev-parse --verify --quiet refs/heads/<base>^{commit}`: exit 1 means no local `main`, which is an error;
     4. `git rev-list --count refs/heads/<base>..refs/remotes/origin/<base> --`.

     Full ref names, so a tag or a file named `main` changes nothing (fact 5). Rejected: `git config --get remote.origin.url` (the remote's own command is clearer); `git status -sb` (it may rewrite the index, item 028 fact 1).
   - `fetch_base(base)`: first `git remote get-url origin` (exit 2: `Ok(NoOrigin)`, nothing fetched). Then `git fetch --refmap= --no-tags --no-prune --no-write-fetch-head --no-recurse-submodules --no-auto-maintenance --quiet origin +refs/heads/<base>:refs/remotes/origin/<base>`. Then `base_state(base)`.
     - The refspec has a destination, and `--refmap=` (empty) makes git ignore the configured `remote.origin.fetch` lines for this fetch. So only `refs/remotes/origin/<base>` can move. Without `--refmap=`, a config line that maps `refs/heads/main` to a local branch moves that branch (fact 4).
     - The `+` mirrors a normal fetch, so a rewound `origin/main` is followed instead of failing every plan.
     - `--no-tags`: fact 2. `--no-prune`: the person's `fetch.prune` cannot remove other refs (fact 3 saw none removed; the flag makes it explicit). `--no-write-fetch-head`: no `FETCH_HEAD` file. `--no-recurse-submodules` and `--no-auto-maintenance`: no submodule fetch and no `gc` in the person's checkout.
     - Environment, set by the adapter after its `GIT_*` strip, for the fetch only: `GIT_TERMINAL_PROMPT=0`, and `GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=credential.interactive`, `GIT_CONFIG_VALUE_0=false`. Git then fails instead of asking for a user name or a password, and credential helpers that respect `credential.interactive` do not open a dialog. A helper that has the secret still answers. The environment keeps the argument list starting with `fetch`, so the call logs and item 028's first-word checks see a plain `fetch`.
   - The fetch's error keeps the first stderr line that starts with `fatal: ` (fact 6): `exit <code>: <that line>`. Without one, it is `ended`'s text.
3. Which `main`. Spec-05 says `main`, and item 017 makes every worktree from `BASE` = `main`. One core constant `BASE_BRANCH` holds it. The loop and `gather_project` pass it to the port, and the CLI's `BASE` becomes `orq_core::BASE_BRANCH`. The name says what it is, not who uses it: `orq run --worktree` uses it too. Rejected: reading `origin/HEAD` or `init.defaultBranch` (another base than the one item 017 uses would gate the wrong branch).
4. The planner. No change (fact 10). The gate is a fact, `ProjectFacts::with_stale_base()`, and step 11 holds fresh starts only, before the areas and the limits. `WaitReason::StaleBase` stays a unit variant. The texts that name the command are built where the path is known (the view, the loop). Rejected: a `StaleBase { path }` variant (it changes a locked match in `queue_plan.rs`); a pre-filter of the entries (item 022 keeps every rule in one place).
5. `orq status`.
   - `StatusPorts::with_base_read(read)`: `gather_project` then calls `read.base_state(BASE_BRANCH)` once for a project with no problem, after its items. It keeps the state or the error in the view. A project with a problem gets no base read. Without the builder, item 028's behavior is unchanged. `gather_project` and `status_view` never fetch: they hold no `RemoteBase`.
   - `ProjectView::facts()` adds `with_stale_base()` when the state is `Behind(_)` or the read failed. A read that fails holds the fresh starts of that project only (fail closed), never its resumes, and never other projects.
   - Text:
     - the project line gains `; stale base: main is <n commits> behind the last fetched origin/main` (behind), or `; stale base cannot be read: <error>`;
     - a `StaleBase` entry's text names `git -C <path> pull --ff-only`;
     - the last line says the check used the last fetched `origin/main` once one project was checked (spec-05: "the view says so");
     - a project that was not checked adds nothing, so item 028's pinned texts stay (fact 11).
   - JSON: version 1.
     - `stale_base` is `not_checked` (no read, no `origin`, never fetched), `current`, `behind`, or `unknown` (the read failed).
     - `stale_base_behind` is the count: `0` when current, `n` when behind, else `null`. So a reader can tell "0 behind" from "not known".
     - `stale_base_detail` is `no origin remote`, `origin/main was never fetched`, the error, or `null`.
     - Item 019's rule bumps the version only for a change that breaks a reader. New keys, and the new values item 028 reserved, break none.
   - Every `StatusPorts` that the CLI builds for a queue file's project calls `.with_base_read(&git)` on the same `GitCli` it passes as `ProjectGit`. There is one: in `gather_projects`, which `orq status`'s `gather_queue` and item 030's `QueueFacts` impl `GatheredFacts` both call (fact 16). So `orq status` and the loop's gather read the base the same way.
6. The loop.
   - `QueuePorts::with_base_fetch(fetch)`: a port `BaseFetch::fetch(project, base)`, which the CLI implements as `GitCli::new(<the project's path>).fetch_base(base)`. Without the builder, the loop behaves as item 030 writes, even when the gather reports bases.
   - `queue_facts_of` also passes each view's base read as `QueueFactsRead::with_base(name, ..)`. So the loop knows which projects have `origin` and what the last fetched ref said, with no extra git call.
   - After each plan (item 030 step 2), and before its spawns, the loop fetches each project that:
     - has a fresh start in the plan;
     - it has not fetched in this plan;
     - and whose gathered base is not `NoOrigin`. A project with no base entry at all is fetched too, so a missing read never lets a fresh start through unchecked.

     A fetch that holds the project adds `ProjectFacts::new(p).with_stale_base()` to the facts (item 022 merges it, fact 10), and the loop plans again. A project that gets a fresh start only in that new plan (a freed overall limit) is fetched then. Each project is fetched at most once per plan, so this ends after at most one plan per project. The spawns use the last plan.
   - "Tick" is item 030's plan: at its start, after a child ends, and every 30 s (open decision (g)). So a project is fetched at most once per plan, and only when one of its fresh items could start. It is never fetched for a plan with only resumes in it. It is never fetched while it cannot be read (item 028's fail-closed plan has no fresh start). It is never fetched while the last fetched ref already shows `main` behind.
   - `--once` gates its one plan the same way.
   - Rejected: fetching every project at every tick (network calls with no start behind them). Also rejected: gathering again after a fetch. The fetch's own read already gives the state, and a second gather per fetched plan doubles every project's reads.
   - With `with_base_fetch`, `queue_loop`'s write calls are `spawn`, the lock's `take` and `BaseFetch::fetch`. The fetch writes only `refs/remotes/origin/main` and its objects. This amends item 030's sentence "never calls a write port but `spawn` and the lock's `take`" for this builder only.
7. A failed fetch.
   - When `origin/main` was fetched before (the gathered state is `Current`; it cannot be `Behind`, or there would be no fresh start and no fetch), that ref decides, and the project's fresh items may start. All such failures of one plan go into one notice, printed once for that plan after its fetches and before its spawns (spec-05: "prints one notice for that tick"; criterion 21: "1 notice per tick at most").
   - When no `origin/main` was ever fetched (`NotFetched`, or no base entry), there is nothing to compare with. The project's fresh items wait (fail closed, open decision (a)), with a wait line. Each later plan with a fresh start in that project fetches again. The line prints once while its text stays the same.
   - A fetch that worked but whose read then failed (`what` other than `git fetch`: `git remote`, `git rev-parse` or `git rev-list`) is not a failed fetch. A fetch that worked but whose read gives `NotFetched` holds them the same way. Nothing compared the new ref, so the project's fresh items wait with the read's error, as the view does for a read that fails.
8. The queue's stale-base line (open decision (c)). Spec-05 names the wait reason, and item 030 prints none. A queue whose only remaining reason is a stale base exits 0 with item 030's done line (spec-05's idle exit). So a person reading only the queue's output would not know why. So the loop prints `orq queue: project <p> waits for its base: ...` when a fresh item of `p` waits for its base, once per distinct text per project. The text is forgotten when the project is seen current or without `origin`, so a later stale base prints again. A project with nothing fresh waiting prints no such line.
9. Resumes are never gated. Item 022's step 11 holds only fresh starts, and the loop fetches only for fresh starts. A resume in a stale project starts in the same plan (spec-05 criterion 21).
10. orq never moves `main`. orq runs no `pull`, `merge`, `reset`, `rebase` or `update-ref` of `refs/heads/<base>`. The fetch's refspec, with `--refmap=`, writes only `refs/remotes/origin/main` (fact 4). The person runs the named command. Tests pin `main`'s sha, every local branch, the tags and `FETCH_HEAD` around each fetch, also under a config line that maps `origin`'s `main` to the local `main`.
11. Where the code lives.
    - Core: `BASE_BRANCH`, `BaseState`, the three ports, `StatusPorts::with_base_read`, the base read in `gather_project`, `ProjectView`'s getters and `facts()` rule, the texts of the view, `QueueFactsRead::with_base`, `queue_facts_of`'s bases, `QueuePorts::with_base_fetch`, and the loop's gate and lines.
    - Adapter: `BaseRead` and `RemoteBase` for `GitCli`.
    - CLI: the `with_base_read` calls, the `BaseFetch` impl, the JSON keys and `BASE`.
12. Additive only. Every new public item is new. `StatusPorts::new`, `QueuePorts::new`, `ProjectGit`, `queue_loop`'s signature, and every text that item 028 and item 030 pin stay. Fact 11 lists the locked cases that see the change.

## Behavior

`<x>` is a text with its control characters kept. `orq status`'s text and the queue's lines drop control characters except tab from paths, as items 028 and 030 do. `tool(e)` is item 028's (`<what> failed: <detail>` for `Failed`). `<n commits>` is `1 commit` when `n` is 1, else `<n> commits`.

### Types (`orq-core`, pure)

- `BASE_BRANCH` is `"main"`.
- `BaseState::name()`: `NoOrigin` and `NotFetched`: `not_checked`; `Current`: `current`; `Behind(_)`: `behind`.
- `BaseState::detail()`: `NoOrigin`: `Some("no origin remote")`; `NotFetched`: `Some("origin/main was never fetched")`; others `None`.
- `QueueFactsRead::with_base(project, base)` appends `(project, base)`. `bases()` returns them in the order added. `unread()` and `facts()` do not change.

### `BaseRead` and `RemoteBase` for `GitCli` (`orq-adapter-git`)

Each call goes through the adapter's `run`: its program, its ceiling, and its environment with every `GIT_*` removed. `<b>` is the `base` argument.

`base_state(b)`:
1. `git remote get-url origin`. Exit 2: `Ok(NoOrigin)`. Exit 0: go on. Another end: `Err(Failed { what: "git remote", detail: <ended> })`.
1b. `git symbolic-ref --quiet refs/remotes/origin/<b>` (review round 1). Exit 1 (a plain ref, or none): go on. Exit 0: `Err(Failed { what: "git symbolic-ref", detail: "refs/remotes/origin/<b> is a symbolic ref to <its stdout, trimmed>" })`. Another end: `Err(Failed { what: "git symbolic-ref", detail: <ended> })`.
1c. `git for-each-ref --format=%(refname) %(symref) refs/heads` (review round 2), as one argument `--format=%(refname) %(symref)`. Exit 0: the first stdout line whose part after the first space is not empty gives `Err(Failed { what: "git for-each-ref", detail: "<refname> is a symbolic ref to <symref>" })`; no such line: go on. Another end: `Err(Failed { what: "git for-each-ref", detail: <ended> })`.
2. `git rev-parse --verify --quiet refs/remotes/origin/<b>^{commit}`. Exit 1: `Ok(NotFetched)`. Exit 0: go on. Another end: `Err(Failed { what: "git rev-parse", detail: <ended> })`.
3. `git rev-parse --verify --quiet refs/heads/<b>^{commit}`. Exit 1: `Err(Failed { what: "git rev-parse", detail: "no local branch <b>" })`. Exit 0: go on. Another end: as step 2.
4. `git rev-list --count refs/heads/<b>..refs/remotes/origin/<b> --`.
   - Exit 0 and a stdout that is a `u32` and a newline: `0` gives `Ok(Current)`, and `n` gives `Ok(Behind(n))`.
   - Exit 0 with another stdout: `Err(Failed { what: "git rev-list", detail: "cannot read the count: <stdout, lossy, trimmed>" })`.
   - Another end: `Err(Failed { what: "git rev-list", detail: <ended> })`.

`fetch_base(b)`:
1. Step 1 above. Exit 2: `Ok(NoOrigin)`, and no fetch runs. Another end that is not exit 0: as step 1 above.
1b. Steps 1b and 1c above, in that order, with the same results. When one gives an `Err`, no fetch runs (round 2: a local branch that is a symbolic ref, such as `refs/heads/main` pointing to `refs/remotes/origin/main`, would resolve to the fetched commit) (review round 1: git's fetch follows a symbolic `refs/remotes/origin/<b>`, so one that points to `refs/heads/<b>` would move the local `main`).
2. `git fetch --refmap= --no-tags --no-prune --no-write-fetch-head --no-recurse-submodules --no-auto-maintenance --quiet origin +refs/heads/<b>:refs/remotes/origin/<b>`. For this call only, the adapter adds `GIT_TERMINAL_PROMPT=0`, `GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=credential.interactive` and `GIT_CONFIG_VALUE_0=false` to the child's environment, after the `GIT_*` strip.
   - Exit 0: `self.base_state(b)`, returned unchanged. Its errors keep their own `what` (`git remote`, `git rev-parse` or `git rev-list`).
   - Another end: `Err(Failed { what: "git fetch", detail })`. `detail` is `exit <code>: <the first stderr line that starts with "fatal: ", trimmed>`, or `ended by a signal: <..>`. When no line starts with `fatal: `, it is `ended`'s text.

So only step 2 gives `what: "git fetch"`, and a symbolic `refs/remotes/origin/<b>` is never a failed fetch: the loop's "any other `Err`" holds the project's fresh items with a `U` line, and the view shows the stale base as unknown. No method writes a ref but step 2's `refs/remotes/origin/<b>`. A git that cannot start is the adapter's usual `Missing` or `Failed`.

### `gather_project` and the view (`orq-core`)

- `StatusPorts::with_base_read(read)` keeps `read`. Without it, `gather_project` and the view behave exactly as item 028 writes.
- `gather_project` gets a new step after item 028's step 11 (its steps 12 and 13 stay the facts rules). It runs only when the ports have a base read and the project has no problem: `read.base_state(BASE_BRANCH)`, exactly once.
  - `Ok(s)`: `base_state()` is `Some(s)`.
  - `Err(e)`: `base_error()` is `Some(tool(e))`.
  - A project with a problem has both `None`, and the port is not called. When the base was read, exactly one of the two getters is `Some`.
- `gather_project` and `status_view` never call a fetch: `StatusPorts` holds only a `&dyn BaseRead`.
- `ProjectView::facts()`: item 028's, then `with_stale_base()` when `base_state()` is `Some(Behind(_))` or `base_error()` is `Some`.
- "Checked" for a project: `base_state()` is `Some(Current)` or `Some(Behind(_))`, or `base_error()` is `Some`.
- `StatusView`'s `Display` is item 028's lines with these changes. `<path>` is the project's `path()` with control characters dropped except tab.
  - Line 3, a project with no problem: after item 028's text, `; stale base: main is <n commits> behind the last fetched origin/main` when `Behind(n)`, or `; stale base cannot be read: <base_error>` when it failed. Nothing is added otherwise.
  - Line 5, an entry whose state is `Waits(StaleBase)`: its `text()` depends on its project's view.
    - `Behind(n)`: `waits: stale base, main is <n commits> behind the last fetched origin/main; run git -C <path> pull --ff-only`.
    - A base error: `waits: stale base, it cannot be read: <base_error>`.
    - Otherwise (a view with no base read, which item 028's gathering cannot produce): `waits: stale base; run git -C <path> pull --ff-only`.
    - `word()` is `waits` and `reason()` is `stale_base`, as in item 028's table.
  - Line 6: `stale base: checked against the last fetched origin/main; orq status never fetches` when at least one project was checked; else item 028's `stale base: not checked; orq status never fetches`.
- `queue_facts_of(views)`: item 030's, then, for each view in order: `with_base(name, Ok(s))` when `base_state()` is `Some(s)`, and `with_base(name, Err(<base_error>))` when `base_error()` is `Some`. Views gathered without `with_base_read` add no base, so item 030's `queue_facts_of` results stay equal.

### The loop (`orq-core`, item 030's `queue_loop`)

Everything in this section runs only when the ports were given `with_base_fetch(fetch)`. Without it, `queue_loop` is item 030's, whatever `bases()` holds.

`P(p)` is the `QueueProject` of `p` in the current spec, and `<path>` is its `path()` with control characters dropped except tab. `base(p)` is `p`'s first entry in `read.bases()` of the last gather, or "none". The loop keeps a text per project, `kept[p]`, from its start until it returns.

Lines:
- `S(p, n)` = `orq queue: project <p> waits for its base: main is <n commits> behind the last fetched origin/main; nothing fresh starts in <p> until git -C <path> pull --ff-only`
- `U(p, e)` = `orq queue: project <p> waits for its base: <e>; nothing fresh starts in <p> until it can be read`
- `V(p, e)` = `orq queue: project <p> waits for its base: origin/main was never fetched, and <e>; nothing fresh starts in <p> until a fetch works`
- `N(list)` = `orq queue: cannot fetch origin main; the last fetched origin/main decides, and main is not behind it: <p1>: <e1>; <p2>: <e2>`. It holds one `<p>: <e>` part per project in `list`, in the order fetched, joined by `; `.
- "Print `T` for `p`": print `T` when `kept[p]` is not `T`, then set `kept[p]` to `T`. "Forget `p`": remove `kept[p]`.

In item 030's plan (Behavior, step 2), two steps are added:
- 2a, after the plan of step 2.3. For each `(p, b)` of `read.bases()`, in order:
  - when the plan has an entry of `p` in state `Waits(StaleBase)`: `b` is `Ok(Behind(n))`: print `S(p, n)` for `p`; `b` is `Err(e)`: print `U(p, e)` for `p`;
  - else, when `b` is `Ok(Current)` or `Ok(NoOrigin)`: forget `p`.
  - Any other case prints nothing and keeps `kept[p]`. So the `V` line of a project that was never fetched is not printed again at each plan.
- 3a, after 2a and before the spawns of step 2.4. `fetched`, `stale` and `failed` start empty. Repeat:
  1. `todo`: the projects of the plan's starts whose kind is `Fresh`, in start order, each once, that are not in `fetched`, and whose `base(p)` is not `Ok(NoOrigin)`. When `todo` is empty, stop.
  2. For each `p` of `todo`, in order: add `p` to `fetched`; `r = fetch.fetch(P(p), BASE_BRANCH)`:
     - `Ok(Behind(n))`: add `p` to `stale`; print `S(p, n)` for `p`.
     - `Ok(Current)` or `Ok(NoOrigin)`: forget `p`.
     - any other `Ok` (`NotFetched`, or a later variant): add `p` to `stale`; print `U(p, origin/main was never fetched)` for `p`. A fetch that worked but left no `origin/main` to compare with holds the project's fresh items, as choice 7 does.
     - `Err(e)` with `e` a `Failed` whose `what` is `git fetch`: when `base(p)` is `Ok(NotFetched)` or none, add `p` to `stale` and print `V(p, tool(e))` for `p`; else add `(p, tool(e))` to `failed`.
     - any other `Err(e)`: add `p` to `stale`; print `U(p, tool(e))` for `p`.
  3. When this round added a project to `stale`: plan again as step 2.3 does, with the facts `read.facts()` followed by `ProjectFacts::new(p).with_stale_base()` for each `p` of `stale` in the order added, and repeat. Else stop.

  Then, when `failed` is not empty, print `N(failed)`, once for this plan. Step 2.4 then spawns the starts of the last plan, and item 030's idle check uses that plan.

The loop calls `fetch` only in 3a, never while it is stopping, never for a project twice in one plan, and calls no other new port.

### The command line (`orq-cli`)

- `const BASE: &str = orq_core::BASE_BRANCH;` (the value stays `main`).
- Every `StatusPorts` that the CLI builds for a queue file's project calls `.with_base_read(&git)` on the same `GitCli` it passes as `ProjectGit`: the one in `gather_projects`, which `orq status` (`gather_queue`) and item 030's `QueueFacts` impl (`GatheredFacts`) share.
- A private `BaseFetch` impl. `fetch(project, base)` is `GitCli::new(<project.path()>).fetch_base(base)`. A project with no path gives `Err(Failed { what: "git fetch", detail: "the queue file gives no path for project <name>" })`. `orq queue` passes it with `QueuePorts::new(..).with_base_fetch(&<it>)`.
- `status_json`: each project object gains three keys beside item 028's. `version` stays `1`. The schema table's project row gains, additively:
  - `stale_base`: str. It is `base_state().name()` when `Some`, `unknown` when `base_error()` is `Some`, else `not_checked`.
  - `stale_base_behind`: int? (an integer or `null`, as item 028's table writes it; not its `count` object). It is `0` for `Current`, `n` for `Behind(n)`, else `null`.
  - `stale_base_detail`: str?. It is `base_state().detail()` when `Some`, the error when `base_error()` is `Some`, else `null`.

### Docs (the GREEN)

- spec-05's `orq status` bullet: "until item 031 it does not check the stale base and says so" becomes "it checks the stale base against the last fetched `origin/main` and says so (item 031)".
- spec-05's "Stale base" bullet: "once per project per tick" gains "(a tick is each plan of the queue: at its start, at a child's end and every 30 s; item 031)". The bullet also gains: "The fetch is item 031's (`git fetch --refmap= --no-tags ... origin +refs/heads/main:refs/remotes/origin/main`, with no prompt), and runs only for a project with a fresh start in the plan. A project whose `origin/main` was never fetched and whose fetch fails holds its fresh items. The queue prints one line per project while a fresh item waits for its base (item 031)."
- spec-05's note from item 030 ("Until a later item, only `orq status <file>` says it") gains: "The stale base is the exception: the queue prints it (item 031)."
- spec-04's `orq status` line keeps "never fetches". Its `orq queue` line gains "fetches `origin`'s `main` before a fresh start and holds a project's fresh items while `main` is behind (item 031)".

### Limits and open points for later items (not tested here)

- Live check: one, tiny, by the orchestrating session right after this PR merges on GitHub and before it pulls. It runs `orq queue <file> --once` with one fresh Now item of this checkout. The fetch moves only `refs/remotes/origin/main` (`git reflog refs/remotes/origin/main`), the queue prints the stale-base line naming `git -C <checkout> pull --ff-only`, and no child starts. Then `orq status <file>` and `--json` show `behind`. No paid session runs.
- No fetch timeout (open decision (b)). A fetch that never ends stops this queue's starts, end lines and idle exit for every project until it ends or the person stops the queue. Nothing is printed meanwhile. ssh asks host-key and passphrase questions on `/dev/tty`, not through `GIT_TERMINAL_PROMPT`. The queue runs in the foreground, so the person can answer, but the loop waits meanwhile. Under `nohup` with no terminal, ssh fails and the notice says why.
- The fetch runs on the loop's one thread before the plan's spawns, resumes included. A slow `origin` delays every project's starts in that plan.
- Item 032. The fetch's git runs in the queue's own process group (`Command::output()`, fact 10), so a Ctrl-C ends it. That shows here as a failed fetch. Item 032 must check its stop port before each `fetch` call and again before step 2.4, or a fresh item starts after the signal. A hung fetch delays a signal's exit until git ends; item 032 either accepts that or adds the timeout.
- `GitCli` drops every `GIT_*` variable, so a person's `GIT_SSH_COMMAND` or `GIT_ASKPASS` does not reach the fetch. `core.sshCommand` and credential helpers in the git config still do. `SSH_ASKPASS` and `core.askPass` are not covered by `credential.interactive`. A helper that ignores `credential.interactive` may still open a dialog.
- The fetch adds objects and the reflog of `refs/remotes/origin/main`, and runs the project's `reference-transaction` hook for that one ref (fact 3).
- A fetch while a child runs git on the same project can make one of the two fail with `cannot lock ref 'refs/remotes/origin/main'`. The queue's side is then a failed fetch with its notice. A child's step may fail the same way. Not measured.
- The spawns use facts gathered before the fetch. A run started by hand during a slow fetch is not seen until the next plan. Item 027's item lock refuses the same item, but an area it shares is not checked.
- `git -C <path> pull --ff-only` acts on the branch the project checkout has, and needs an upstream (fact 9). A checkout on another branch, a detached `HEAD` ("You are not currently on a branch"), or a `main` with no upstream needs the person's own command, for example `git -C <path> pull --ff-only origin main` on `main`. The path is not shell-quoted.
- A diverged `main` counts as behind, and the named `pull --ff-only` fails there (open decision (e)).
- An `origin` that has no `main` (only `trunk`, for example), or one that is unreachable and was never fetched: the project's fresh items wait with a `V` line, every plan with a fresh start there fetches again, and `orq status` shows `not_checked` and `can start` for them (open decision (a)).
- A base that cannot be read (no local `main`, a broken ref) holds that project's fresh items with a `U` line until a person fixes it. Resumes still run.
- `orq status` shows the last fetched state, so it lags behind `origin` itself. It can show `can start` for a fresh item that the queue's next fetch will hold. A person's pull moves `main`, so the next view shows the project current.
- A project is fetched in each plan where one of its fresh items could start: at most once per 30 s tick, plus once per child end.
- A fetch that exits non-zero after its ref update leaves the loop deciding on the gathered state from before the fetch. The next gather corrects it.
- Two queue files that list one project fetch it independently. The fetches are atomic ref updates.
- A person's own `git fetch` or `git pull` while the queue runs is seen at the next gather.
- `git remote get-url` exits 2 for a missing remote in git 2.54. A git that exits 128 there makes every project without `origin` a base error, which holds its fresh items (fail closed). Not measured: other git versions.
- `GitCli` does not set `LC_ALL`. With a translated git, the `fatal: ` prefix is translated, and the fetch's error falls back to `ended`'s last line. The tests set `LC_ALL=C`.
- In a partial clone, a read could fetch a missing object lazily. `rev-list --count` without `--objects` walks commits only, which a blob or tree filter keeps, so the reads stay local. Not measured.
- The base is `main` and the remote is `origin`, as spec-05 writes. For another layout, the check is skipped (no `origin`), or fresh starts are held (no local `main`, or no `main` on `origin`).

## Frozen interface

```rust
// orq-core: new module `stale_base.rs`; `lib.rs` gains `mod stale_base;` and
// `pub use stale_base::*;` right after item 030's `pub use queue_loop::*;`.
use crate::{QueueProject, ToolError};

/// The base branch: spec-05's `main`, item 017's `BASE` (item 031).
pub const BASE_BRANCH: &str = "main";

/// A checkout's `<base>` against its last fetched `origin/<base>` (item 031).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BaseState {
    /// No remote named `origin`: the check is skipped (spec-05).
    NoOrigin,
    /// `origin` exists and `refs/remotes/origin/<base>` does not.
    NotFetched,
    /// `<base>` has every commit of the last fetched `origin/<base>`.
    Current,
    /// `<base>` lacks this many commits (at least 1) of the last fetched `origin/<base>`.
    Behind(u32),
}
impl BaseState {
    /// The JSON's `stale_base`: `not_checked`, `current` or `behind`.
    pub fn name(&self) -> &'static str;
    /// Why it is `not_checked`: `no origin remote` or `origin/main was never fetched`.
    pub fn detail(&self) -> Option<&'static str>;
}

/// Port: read a checkout's `origin` base, with no fetch and no write (item 031).
/// Never gains a required method.
pub trait BaseRead {
    fn base_state(&self, base: &str) -> Result<BaseState, ToolError>;
}

/// Port: fetch a checkout's `origin` base (item 031). Never gains a required method.
pub trait RemoteBase: BaseRead {
    /// Without `origin`, `Ok(NoOrigin)` and no fetch. Else one fetch of `origin`'s `<base>`
    /// into `refs/remotes/origin/<base>` only, then `base_state(base)`, whose errors are
    /// returned unchanged; only a failed fetch has `what` `git fetch`.
    fn fetch_base(&self, base: &str) -> Result<BaseState, ToolError>;
}

/// Port: the queue's fetch of one project's base (item 031). Never gains a required method.
pub trait BaseFetch {
    /// `RemoteBase::fetch_base(base)` in the project's checkout.
    fn fetch(&self, project: &QueueProject, base: &str) -> Result<BaseState, ToolError>;
}

// orq-core `status.rs` (item 028), additive.
impl<'a> StatusPorts<'a> {
    /// Item 031: `gather_project` reads the project's base through it; without it, as item 028.
    pub fn with_base_read(self, read: &'a dyn BaseRead) -> Self;
}
impl ProjectView {
    /// Item 031: the base read's state; `None` when not read or when it failed.
    pub fn base_state(&self) -> Option<BaseState>;
    /// Item 031: the base read's error, as `tool(e)`. Exactly one of the two is `Some`
    /// when the base was read.
    pub fn base_error(&self) -> Option<&str>;
}

// orq-core `queue_loop.rs` (item 030), additive.
impl QueueFactsRead {
    /// Item 031: a project's base as the gather read it (the state, or its error text).
    pub fn with_base(self, project: &str, base: Result<BaseState, String>) -> Self;
    /// `(project, base)`, in the order added.
    pub fn bases(&self) -> &[(String, Result<BaseState, String>)];
}
impl<'a> QueuePorts<'a> {
    /// Item 031: the loop fetches a project's base before a fresh start; without it, as item 030.
    pub fn with_base_fetch(self, fetch: &'a dyn BaseFetch) -> Self;
}

// orq-adapter-git: at the end of `lib.rs`.
impl orq_core::BaseRead for GitCli { /* Behavior */ }
impl orq_core::RemoteBase for GitCli { /* Behavior */ }

// orq-cli (private): `BASE` is `orq_core::BASE_BRANCH`; every queue `StatusPorts` calls
// `with_base_read`; a `BaseFetch` over `GitCli::fetch_base`; the JSON keys.
```

Every other public item keeps its signature and behavior. The PR names ADR-004.

The RED's stubs, in full: `BASE_BRANCH`, `BaseState`, `BaseRead`, `RemoteBase`, `BaseFetch`, `StatusPorts::with_base_read` (it stores the port), `ProjectView::base_state` and `base_error` (getters of two new fields that `gather_project` leaves `None`), `QueueFactsRead::with_base` and `bases`, and `QueuePorts::with_base_fetch` (it stores the port). Stubbed: `BaseState::name` returns `"stub"`, and `detail` returns `None`. `gather_project` gains `let _ = ports.base_read;` and nothing else, and `queue_loop` reads the new field once. `BaseRead for GitCli` returns `Err(Failed { what: "git remote", detail: "stub" })`, and `RemoteBase for GitCli` returns `Err(Failed { what: "git fetch", detail: "stub" })`. Unused arguments take a leading `_`.

## Acceptance criteria (countable)

### In `orq-core`, the loop (`crates/orq-core/tests/queue_stale_base.rs`)

Fixtures: item 030's merged `queue_loop.rs` fixtures, copied. The criteria write them in item 030's doc's notation, which the merged file names as follows:
- `T0` is `t()`; `F` and `D` are `F` and `D`; `L(p, i)` is `log(p, i)`; `pj(p, P)` is `pj(p)`, whose path is `/w/<p>` (`P1` = `/w/p1`, `P2` = `/w/p2`, `P3` = `/w/p3`); `spec(.., QueueLimits::new(w, 2, 1))` is `spec(.., w)`; `fr(list)` is `QueueFactsRead::new(list)`; `now`, `d`, `pf`, `start`, `end`, `IDLE` and `ONCE` keep their names;
- rows `s(i, phase, n, T0)` and `e(i, phase, n, T0, result)` are the `JournalRow::Start` and `JournalRow::End` that its case 11 builds;
- the fakes are one `Fixture` (lock, source, children, the scripted `facts`, `held` and `ends`, `times(kind)` and `logs()`), `Time` (clock and wall), `Facts` and `Held`, sharing one virtual time and log.

New:
- `FakeFetch`: `fetch(project, base)` logs `fetch@<now> <project.name()> <base>` and returns a scripted function of the project's name and `now`. A call with no script panics.
- `run(spec, once)` = item 030's `Fixture::run` with `QueuePorts::new(..).with_base_fetch(&fetch)`. `run0(spec, once)` = item 030's `run`, with no fetch port.
- Every item of a criterion's spec that has no end written there ends at 5 000, `Code(0)`. After the GREEN those items never start. Before it, item 030's loop starts them, and a child with no end aborts the test binary (fact 16), criterion 7's control included.
- A gathered read for a project `p` with state `x` adds `.with_base(p, Ok(x))` to the `fr(..)`. When `x` is `Behind(_)`, or for `.with_base(p, Err(..))`, `p`'s `pf(..)` is also built with `.with_stale_base()`, as `ProjectView::facts()` does, which `queue_facts_of` passes on.
- `S(p, n, path)` = `orq queue: project <p> waits for its base: main is <n commits> behind the last fetched origin/main; nothing fresh starts in <p> until git -C <path> pull --ff-only`.
- `U(p, e)` = `orq queue: project <p> waits for its base: <e>; nothing fresh starts in <p> until it can be read`.
- `V(p, e)` = `orq queue: project <p> waits for its base: origin/main was never fetched, and <e>; nothing fresh starts in <p> until a fetch works`.
- `NC(parts)` = `orq queue: cannot fetch origin main; the last fetched origin/main decides, and main is not behind it: ` followed by `<p>: git fetch failed: <d>` for each `(p, d)` of `parts`, joined by `; `.
- `X` = `Err(Failed { what: "git fetch", detail: "exit 128: fatal: x" })`, and `XT` = `git fetch failed: exit 128: fatal: x`.
- `G902` = `d(902, b).with_worktree().with_recorded_areas(Areas::named(&["b"])).with_rows(&[s(902, Green, 1, T0), e(902, Green, 1, T0, Interrupted)])`.

1. The pure parts.
   - `BASE_BRANCH` is `"main"`.
   - `BaseState::NoOrigin.name()` and `NotFetched.name()` are `not_checked`, `Current.name()` is `current`, and `Behind(3).name()` is `behind`.
   - `NoOrigin.detail()` is `Some("no origin remote")`, `NotFetched.detail()` is `Some("origin/main was never fetched")`, and `Current.detail()` and `Behind(3).detail()` are `None`.
   - `fr(vec![]).with_base("p1", Ok(BaseState::Behind(2))).with_base("p2", Err("x".into()))`: `bases()` is exactly `[("p1", Ok(Behind(2))), ("p2", Err("x"))]`, `unread()` is false and `facts()` is empty.
2. spec-05 criterion 21. `spec([now(p1, 901), now(p1, 902), now(p2, 951)], [pj(p1, P1), pj(p2, P2)], QueueLimits::new(4, 2, 1))`.
   - Read at 0: `pf(p1, [d(901, a), G902])` with `p1` `Current`, and `pf(p2, [d(951, x)])` with `p2` `NoOrigin`. From 1 on: the same with `p1` `Behind(2)`.
   - `fetch` of `p1` answers `Ok(Behind(2))`. Ends: `902` at 1 000, `951` at 2 000, both `Code(0)`.
   - `run(.., false)` is `Ok(QueueEnd::Idle)`. `lines` is exactly `S(p1, 2, /w/p1)`, `start(p1, 902, resume, 101)`, `start(p2, 951, fresh, 102)`, `end(p1, 902, exit 0, 101)`, `end(p2, 951, exit 0, 102)`, `IDLE`.
   - The `fetch` lines are exactly `fetch@0 p1 main`. There is no fetch of `p2`, which has no `origin`, and none at 1 000 or 2 000, where the last fetched ref already shows `p1` behind. The `spawn` lines are exactly those of `902` and `951`.
3. Once per project per plan, and only when a fresh start is possible.
   - `S3` = `spec([now(p1, 901), now(p1, 902), now(p1, 903)], [pj(p1, P1)], QueueLimits::new(2, 2, 1))`, read `pf(p1, [d(901, a), d(902, b), d(903, c)])` with `p1` `Current` at every time. `fetch` answers `Ok(Current)`. Ends: `901` at 40 000, `902` at 50 000, `903` at 55 000, all `Code(0)`. `run(.., false)` is `Ok(QueueEnd::Idle)`. `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `end(p1, 901, exit 0, 101)`, `start(p1, 903, fresh, 103)`, `end(p1, 902, exit 0, 102)`, `end(p1, 903, exit 0, 103)`, `IDLE`. `times(gather)` is `[0, 30000, 40000, 50000, 55000]`, and `times(fetch)` is exactly `[0, 40000]`: one fetch for two fresh starts at 0, and none at 30 000, where the project limit holds `903`.
   - The same with `run(.., true)` and ends `901` at 10 000 and `902` at 20 000: `Ok(QueueEnd::Once)`. `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `end(p1, 901, exit 0, 101)`, `end(p1, 902, exit 0, 102)`, `ONCE`. The `fetch` lines are exactly `fetch@0 p1 main`.
   - Only a resume: `spec([now(p1, 902)], [pj(p1, P1)], QueueLimits::new(2, 2, 1))`, read `pf(p1, [G902])` with `p1` `Current`; `902` ends at 1 000, `Code(0)`. `run(.., true)`: `lines` is exactly `start(p1, 902, resume, 101)`, `end(p1, 902, exit 0, 101)`, `ONCE`. There is no `fetch` line.
   - A project that cannot be read: `spec([now(p1, 901)], [pj(p1, P1), pj(p3, P3)], QueueLimits::new(2, 2, 1))`, read `pf(p1, [d(901, a)])` with `p1` `Current`, and `.with_problem("p3", "x")`. `run(.., true)`: `lines` is exactly `orq queue: project p3 cannot be read: x; nothing fresh starts while it cannot`, `ONCE`. There is no `fetch` line.
4. A failed fetch.
   - The last fetched ref decides, one notice per plan. `S3` with `p1` `Current` at every time; `fetch` answers `X`. Ends as in criterion 3's first bullet. `run(.., false)` is `Ok(QueueEnd::Idle)`. `lines` is exactly `NC([(p1, exit 128: fatal: x)])`, `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `end(p1, 901, exit 0, 101)`, `NC([(p1, exit 128: fatal: x)])`, `start(p1, 903, fresh, 103)`, `end(p1, 902, exit 0, 102)`, `end(p1, 903, exit 0, 103)`, `IDLE`. `times(fetch)` is `[0, 40000]`.
   - Two projects, one notice. `spec([now(p1, 901), now(p2, 951)], [pj(p1, P1), pj(p2, P2)], QueueLimits::new(2, 2, 1))`, `p1` and `p2` `Current` at every time, and `fetch` of both answers `X`. `901` and `951` end at 1 000, `Code(0)`. `run(.., true)`: `lines` is exactly `NC([(p1, exit 128: fatal: x), (p2, exit 128: fatal: x)])`, `start(p1, 901, fresh, 101)`, `start(p2, 951, fresh, 102)`, `end(p1, 901, exit 0, 101)`, `end(p2, 951, exit 0, 102)`, `ONCE`. The `fetch` lines are exactly `fetch@0 p1 main`, `fetch@0 p2 main`.
   - Never fetched: fail closed, one line. `spec([now(p1, 901), now(p2, 951)], [pj(p1, P1), pj(p2, P2)], QueueLimits::new(2, 2, 1))`. Read `pf(p1, [d(901, a)])` with `p1` `NotFetched` and `pf(p2, [d(951, x)])` with `p2` `NoOrigin`, at every time. `fetch` of `p1` answers `X`. `951` ends at 1 000, `Code(0)`. `run(.., false)` is `Ok(QueueEnd::Idle)`. `lines` is exactly `V(p1, XT)`, `start(p2, 951, fresh, 101)`, `end(p2, 951, exit 0, 101)`, `IDLE`. The `fetch` lines are exactly `fetch@0 p1 main`, `fetch@1000 p1 main`: it fetches again at the next plan and prints no second line. The `spawn` lines are exactly the one of `951`.
   - A read that fails after the fetch. `spec([now(p1, 901)], [pj(p1, P1)], QueueLimits::new(2, 2, 1))`, read `pf(p1, [d(901, a)])` with `p1` `NotFetched`. `fetch` answers `Err(Failed { what: "git rev-parse", detail: "no local branch main" })`. `run(.., true)`: `lines` is exactly `U(p1, git rev-parse failed: no local branch main)`, `ONCE`. There is no `spawn` line.
5. A second fetch in the same plan, and no project twice.
   - `spec([now(p1, 901), now(p2, 951)], [pj(p1, P1), pj(p2, P2)], QueueLimits::new(1, 2, 1))`. Read at 0: `pf(p1, [d(901, a)])` with `p1` `Current`, and `pf(p2, [d(951, x)])` with `p2` `Current`. From 1 on: `p1` `Behind(1)` and `p2` `Current`. `fetch` of `p1` answers `Ok(Behind(1))`, and of `p2` `Ok(Current)`. `951` ends at 1 000, `Code(0)`. `run(.., false)` is `Ok(QueueEnd::Idle)`. `lines` is exactly `S(p1, 1, /w/p1)` (with `1 commit`), `start(p2, 951, fresh, 101)`, `end(p2, 951, exit 0, 101)`, `IDLE`. The `fetch` lines are exactly `fetch@0 p1 main`, `fetch@0 p2 main`: `951` waits for the overall limit in the first plan, and gets its start only once `p1` is stale. The `spawn` lines are exactly the one of `951`, and `times(gather)` is `[0, 1000]`.
   - `spec([now(p1, 901), now(p2, 951)], [pj(p1, P1), pj(p2, P2)], QueueLimits::new(4, 2, 1))`, both `Current` at every time. `fetch` of `p1` answers `Ok(Current)`, and of `p2` `Ok(Behind(1))`. `901` ends at 1 000, `Code(0)`. `run(.., true)`: `lines` is exactly `S(p2, 1, /w/p2)`, `start(p1, 901, fresh, 101)`, `end(p1, 901, exit 0, 101)`, `ONCE`. The `fetch` lines are exactly `fetch@0 p1 main`, `fetch@0 p2 main`: `p1` still has a fresh start after the second plan and is not fetched again.
6. Lines from the gather, once per text. `spec([now(p2, 951), now(p1, 901), now(p1, 903)], [pj(p1, P1), pj(p2, P2)], QueueLimits::new(2, 2, 1))`.
   - Read: `pf(p1, [d(901, a), d(903, c)])` and `pf(p2, [d(951, x)])`, with `p2` `NoOrigin` at every time. `p1` is:
     - before 60 000: `Behind(3)`;
     - from 60 000 to 89 999: `Err("git rev-parse failed: no local branch main")`;
     - from 90 000 to 95 999: `Current`;
     - from 96 000 on: `Behind(3)`.
   - `fetch` of `p1` answers `Ok(Current)`. Ends: `901` at 96 000, `951` at 100 000, both `Code(0)`.
   - `run(.., false)` is `Ok(QueueEnd::Idle)`. `lines` is exactly:
     1. `S(p1, 3, /w/p1)`
     2. `start(p2, 951, fresh, 101)`
     3. `U(p1, git rev-parse failed: no local branch main)`
     4. `start(p1, 901, fresh, 102)`
     5. `end(p1, 901, exit 0, 102)`
     6. `S(p1, 3, /w/p1)`
     7. `end(p2, 951, exit 0, 101)`
     8. `IDLE`

     There is no second line at 30 000. At 90 000, the overall limit lets only `901` start. The text is forgotten at 90 000, and printed again at 96 000, where `903` waits for its base. At 100 000 the same text is not printed again.
   - `times(fetch)` is exactly `[90000]`.
7. Without the fetch port (a control: it passes before the GREEN). Criterion 2's spec, ends and fetch script, but `run0(.., false)`:
   - read with `p1` `Behind(2)` at every time: `lines` is exactly `start(p1, 902, resume, 101)`, `start(p2, 951, fresh, 102)`, `end(p1, 902, exit 0, 101)`, `end(p2, 951, exit 0, 102)`, `IDLE` (no `S` line). There is no `fetch` line.
   - read with `p1` `Current` at every time, and `901` ending at 3 000, `Code(0)`: `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, resume, 102)`, `start(p2, 951, fresh, 103)`, then the three end lines in the order 902, 951, 901, then `IDLE`. There is no `fetch` line.

### In `orq-core`, the gather (`crates/orq-core/tests/status_base.rs`)

Fixtures: item 028's `status_view.rs` fixtures, copied (`Fakes`, `fail`, `now`, `spec`, and the shared log). New: `FakeBase { log, answer }` implements only `BaseRead`. `base_state(base)` logs `base_state <base>` to its project's log and returns `answer`.

8. The base read in `gather_project`, `facts()` and `queue_facts_of`.
   - Three `Fakes`:
     - `p1`, with `FakeBase` `Ok(Behind(2))`;
     - `p2`, with `Err(fail("git rev-parse", "no local branch main"))`;
     - `p3`, whose `git.root` is `Err(fail("git rev-parse", "x"))` (a problem), with `Ok(Current)`.
   - Each is gathered with `gather_project(<its project>, &[<its id>], &<its ports>.with_base_read(&<its FakeBase>))`, the ids `901`, `951` and `961`.
   - The logs hold exactly 1, 1 and 0 lines `base_state main`.
   - `p1`'s view: `base_state()` `Some(Behind(2))` and `base_error()` `None`. `p2`'s: `None` and `Some("git rev-parse failed: no local branch main")`. `p3`'s: both `None`.
   - The same three gathered with their ports and no `with_base_read`: every `base_state()` and `base_error()` is `None`. `p1`'s and `p2`'s `facts()` with the base read equal those without it, each followed by `.with_stale_base()`. `p3`'s `facts()` is `None` in both.
   - `queue_facts_of` of the three views with the base read: `bases()` is exactly `[("p1", Ok(Behind(2))), ("p2", Err("git rev-parse failed: no local branch main"))]`. Without it, `bases()` is empty.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/remote_base.rs`)

Fixtures:
- `C` is a new folder of the case under `CARGO_TARGET_TMPDIR`, canonicalized and removed at the end. `G` is the real `git` found on `PATH` (canonical).
- `sh(dir, args)` runs `G` in `dir` with stdin `/dev/null`, every `GIT_*` variable removed, `GIT_CEILING_DIRECTORIES` = `C`, `HOME` = `C/home`, `LC_ALL` = `C`, and `-c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false` before `args`. It must exit 0, and it returns stdout.
- `O` = `C/origin.git` (`init --bare -b main`).
- `U` = `C/up`: `init -b main`, a commit `u1`, `push <O> main`.
- `X` = `C/x`: `init -b main`, one empty commit, no remote.
- `P` = `C/p`: `clone <O> <P>`, then `remote set-head origin -d`.
- `push2()` makes two commits in `U` and pushes `main` to `O`.
- The shim `C/bin/git` (mode `0o755`):
  - `#!/bin/sh`
  - `printf '%s\n' "$*" >> '<C>/calls'`
  - `printf '%s %s %s %s\n' "${GIT_TERMINAL_PROMPT-unset}" "${GIT_CONFIG_COUNT-unset}" "${GIT_CONFIG_KEY_0-unset}" "${GIT_CONFIG_VALUE_0-unset}" >> '<C>/envs'`
  - `exec '<G>' "$@"`
- `git(dir)` = `GitCli::with_program(dir, C/bin/git).with_environment(&[("PATH", "/usr/bin:/bin"), ("HOME", <C/home>), ("LC_ALL", "C"), ("GIT_TERMINAL_PROMPT", "1")])`.
- `calls()` and `envs()` = the lines of `C/calls` and `C/envs`. "A call adds" = the lines appended to them during that one call.
- `NOENV` = `unset unset unset unset`, and `FETCHENV` = `0 1 credential.interactive false`.
- `FETCHARGS` = `fetch --refmap= --no-tags --no-prune --no-write-fetch-head --no-recurse-submodules --no-auto-maintenance --quiet origin +refs/heads/main:refs/remotes/origin/main`.
- `READS` = `remote get-url origin`, `rev-parse --verify --quiet refs/remotes/origin/main^{commit}`, `rev-parse --verify --quiet refs/heads/main^{commit}`, `rev-list --count refs/heads/main..refs/remotes/origin/main --`.
- `refs(dir)` = `sh(dir, ["for-each-ref", "--format=%(refname) %(objectname)"])`.
- `snap(dir)` = every path under `dir`, with its kind, bytes and modification time, sorted.

9. `base_state` reads, and writes nothing.
   - `git(X).base_state("main")` is `Ok(NoOrigin)`. The call adds exactly `["remote get-url origin"]` to `calls()` and `[NOENV]` to `envs()`.
   - After `sh(X, ["remote", "add", "origin", O])`: `Ok(NotFetched)`.
   - `git(P).base_state("main")` is `Ok(Current)`. The call adds exactly `READS` to `calls()` and four `NOENV` lines to `envs()`. After one commit in `P`: still `Ok(Current)`.
   - `push2()`, then `s = snap(P)`. `git(P).base_state("main")` is still `Ok(Current)` (it does not fetch), and `snap(P)` equals `s`. Then the test runs `sh(P, ["fetch", "--no-write-fetch-head", "origin", "+refs/heads/main:refs/remotes/origin/main"])` and takes `s2 = snap(P)`. `git(P).base_state("main")` is `Ok(Behind(2))` (diverged: `P` has its own commit), and `snap(P)` equals `s2`.
   - `Y` = `C/y`: `init -b trunk`, one empty commit, `remote add origin <O>`, and the same fetch. `git(Y).base_state("main")` is `Err(Failed { what: "git rev-parse", detail: "no local branch main" })`.
10. `fetch_base` moves `refs/remotes/origin/main` only.
    - Setup:
      - `P4` = `C/p4`: `clone <O> <P4>`, `remote set-head origin -d`, `switch -c work`, and `config --add remote.origin.fetch +refs/heads/main:refs/heads/main`.
      - In `P`: `branch item/901-w`, `config fetch.prune true`, `config remote.origin.tagOpt --tags`. The test writes `P/README.md` = `x\n` and leaves it untracked.
      - In `U`: `push2()`, then `branch other`, a tag `v1`, and `push <O> other v1`.
      - `r = refs(P)`, `m = sh(P, ["rev-parse", "refs/heads/main"])`, `st = sh(P, ["status", "--porcelain"])`, `r4 = refs(P4)`, `m4 = sh(P4, ["rev-parse", "refs/heads/main"])`.
    - `git(P).fetch_base("main")` is `Ok(Behind(2))`. Then:
      - `refs(P)` differs from `r` only in the line of `refs/remotes/origin/main`, whose sha is now `sh(O, ["rev-parse", "main"])`;
      - `sh(P, ["tag", "-l"])` is empty, and `P/.git/FETCH_HEAD` does not exist;
      - `refs/heads/main` is `m`, `sh(P, ["symbolic-ref", "HEAD"])` is `refs/heads/main`, and `sh(P, ["status", "--porcelain"])` is `st`;
      - the call adds exactly `remote get-url origin`, `FETCHARGS`, then `READS` to `calls()`, and `NOENV`, `FETCHENV`, then four `NOENV` to `envs()`.
    - `git(P4).fetch_base("main")` is `Ok(Behind(2))`. `P4`'s `refs/heads/main` is `m4`, and `refs(P4)` differs from `r4` only in the line of `refs/remotes/origin/main`, whose sha is now `sh(O, ["rev-parse", "main"])`.
11. `fetch_base` failures and no `origin`.
    - `sh(P, ["remote", "set-url", "origin", <C/gone.git>])` (no such folder), `r = refs(P)`. `git(P).fetch_base("main")` is exactly `Err(Failed { what: "git fetch", detail: "exit 128: fatal: '<C>/gone.git' does not appear to be a git repository" })`, and `refs(P)` is `r`.
    - `NM` = `C/nomain.git` (`init --bare -b trunk`). `U` pushes `main:refs/heads/trunk` to it, and `P`'s `origin` is set to `NM`. The result is `Err(Failed { what: "git fetch", detail: "exit 128: fatal: couldn't find remote ref refs/heads/main" })`, and `refs(P)` is unchanged.
    - `git(X).fetch_base("main")` (no `origin`) is `Ok(NoOrigin)`, and the call adds exactly `["remote get-url origin"]` to `calls()`.

### In `orq-cli`, the view (`crates/orq-cli/tests/status_stale_base.rs`)

Fixtures: item 028's `status.rs` fixture, copied (`Case`, `snap`, `hold`, the `R/bin/git` shim that records to `R/git-calls`, `status(args)`, `rows`, `start`, `end`, `ok`, `lines`, `SB`). Also:
- `CHECKED` = `stale base: checked against the last fetched origin/main; orq status never fetches`.
- Item files are `# Item <id>: w\n\nArea: <a>\n`, committed.
- `O` = `R/origin.git` (`init --bare -b main`).
- `P1` = `R/p1`, made with `init_at`, with a baseline commit holding `901` (`a`) and `902` (`b`). The test pushes its `main` to `O`, runs `git -C <P1> remote add origin <O>`, and runs `git -C <P1> fetch --no-write-fetch-head origin +refs/heads/main:refs/remotes/origin/main`.
- `R/up` is a clone of `O`, with `init_at`'s config keys set, that commits twice and pushes `main` to `O`. Then the test fetches `P1` again the same way, so `P1` is 2 commits behind its last fetched `origin/main`.
- `P2` = `R/p2`, made with `init_at`, with a baseline commit holding `951` (`x`), and no remote.
- `P3` = `R/p3`, a clone of `O` made after those pushes, with `init_at`'s config keys set. It has one local commit holding `961` (`y`) that is not pushed, so `P3` is ahead only, which is current.
- `P1` has the worktree `R/p1.orq/item-902` on `item/902-w`, and the journal rows `start("902", "green", 1, T0)` and `end("902", "green", 1, T0, "interrupted")`.
- `Q` lists `p1`, `p2` and `p3` with `[limits]\nwip = 4\n`, and Now `p1 901`, `p1 902`, `p2 951`, `p3 961`.

12. Text and JSON (spec-05 criterion 21 in view form).
    - `status <Q>` exits 0 with empty stderr. Its stdout lines are exactly:
      1. `orq status of <Q>`
      2. `limits: work in progress 1 of 4, sessions 0 of 2, runners 0 of 1`
      3. `project p1 <P1>: work in progress 1 of 2: 902 (*); stale base: main is 2 commits behind the last fetched origin/main`
      4. `project p2 <P2>: work in progress 0 of 2`
      5. `project p3 <P3>: work in progress 0 of 2`
      6. `now p1 901: waits: stale base, main is 2 commits behind the last fetched origin/main; run git -C <P1> pull --ff-only; areas a`
      7. `now p1 902: can start (resume); areas b; last green 1 interrupted`
      8. `now p2 951: can start (fresh); areas x`
      9. `now p3 961: can start (fresh); areas y`
      10. `CHECKED`
    - `status <Q> --json`: `version` 1 and `schema` `orq-status`.
      - `projects[0]` has `stale_base` `behind`, `stale_base_behind` 2 and `stale_base_detail` null.
      - `projects[1]` has `not_checked`, null and `no origin remote`.
      - `projects[2]` has `current`, 0 and null.
      - `entries[0]` has `state` `waits`, `reason` `stale_base`, and `text` exactly the text of the `now p1 901` line between `now p1 901: ` and `; areas a`.
    - After `git -C <P3> branch -m main trunk`:
      - the `project p3` line is exactly `project p3 <P3>: work in progress 0 of 2; stale base cannot be read: git rev-parse failed: no local branch main`;
      - the `now p3 961` line is `now p3 961: waits: stale base, it cannot be read: git rev-parse failed: no local branch main; areas y`;
      - in the JSON, `projects[2]` has `stale_base` `unknown`, `stale_base_behind` null and `stale_base_detail` `git rev-parse failed: no local branch main`.
    - `git -C <P2> remote add origin <O>`, and a queue file `R/queues/q2.toml` that lists only `p2`, with Now `p2 951`. Its last line is exactly `SB` (no project checked). Its JSON `projects[0]` has `stale_base` `not_checked` and `stale_base_detail` `origin/main was never fetched`.
13. No fetch and no write (the fetch half of spec-05 criterion 25).
    - Criterion 12's first setup, then `git -C <P1> remote set-url origin <R>/gone.git` (no such folder). `b = snap(R)`, `r = git -C <P1> for-each-ref`.
    - `status <Q>` twice and `status <Q> --json` twice: each `ok`.
    - The two text stdouts are byte-equal and equal criterion 12's first bullet's text. The two JSON stdouts are byte-equal.
    - `snap(R)` equals `b`, `for-each-ref` in `P1` equals `r`, and `P1/.git/FETCH_HEAD` does not exist.
    - `R/git-calls` has at least 12 lines that are exactly `remote get-url origin`, and no line whose first word is `fetch`, `pull`, `push`, `merge`, `gc`, `update-ref` or `reset`.

### In `orq-cli`, the queue (`crates/orq-cli/tests/queue_stale_base.rs`)

Fixtures: item 030's merged `queue.rs` fixtures, copied. Its `Fixture` holds `c` (the `Case`; `R` is `c.root`), `p` (`P1`), `q` (`Q`) and `d` (`D`); `project(items)`, `queue(ids)`, the fake `shipcraft`, `gh`, `codex` and `claude`, `log(i)` (`LOG(i)`), `ok` and `ONCE` keep their names. `orq([<Q>, "--once"])` is its `run(true)` or `command(&[<Q>, "--once"])`, which adds `queue` itself; `orq status <Q>` is the same command with `status` in its place. The two journal rows of criterion 14 are item 028's `start` and `end` helpers of `status.rs`, copied. New:
- `R/bin/git` (mode `0o755`): `#!/bin/sh`, `printf '%s\n' "$*" >> '<R>/git-calls'`, `exec '<real git>' "$@"`. `fetches()` = the lines of `R/git-calls` whose first word is `fetch`.
- `FETCH` = `fetch --refmap= --no-tags --no-prune --no-write-fetch-head --no-recurse-submodules --no-auto-maintenance --quiet origin +refs/heads/main:refs/remotes/origin/main`.
- `origin()`: `O` = `R/origin.git` (`init --bare -b main`); `git -C <P1> push <O> main`, `git -C <P1> remote add origin <O>`, `git -C <P1> fetch --no-write-fetch-head origin +refs/heads/main:refs/remotes/origin/main`, and `git -C <P1> branch --set-upstream-to=origin/main main`.
- `ahead()`: `R/up` = a clone of `O`, with `init_at`'s config keys set (`user.name`, `user.email`, `commit.gpgsign`, `core.hooksPath`). It gets one empty commit (`commit --allow-empty -m up`) and pushes `main` to `O`.
- `STALE` = `orq queue: project p1 waits for its base: main is 1 commit behind the last fetched origin/main; nothing fresh starts in p1 until git -C <P1> pull --ff-only`.
- `GONE` = `git fetch failed: exit 128: fatal: '<R>/gone.git' does not appear to be a git repository`.
- Every run is `orq([<Q>, "--once"])` with `output()`; "ok" means exit 0 and empty stderr. Each bullet of criteria 14 and 15 runs in its own `Case`.

14. spec-05 criterion 21 with the real binary.
    - The resume runs and the fresh item waits.
      - Setup: `project([("901", "a"), ("902", "b")])`, `origin()`, `ahead()`. The test adds the worktree `<P1>.orq/item-902` on `item/902-w` from `main`. It writes `<P1>/.git/orq/journal.jsonl` with criterion 12's two rows for `902`. It writes `D/items/p1-902.lock` = `{"v":1,"pid":4242,"project":"p1","id":"902","areas":"b","since":"2026-12-06T14:03:06.120Z"}` and a newline (a free lock whose areas count, item 028's `held_areas`). Then `queue(["901", "902"])`. `m` = `git -C <P1> rev-parse refs/heads/main`, and `h` = `git -C <P1> for-each-ref refs/heads`.
      - The run is ok, and stdout has exactly 4 lines: `STALE`; `orq queue: started p1 902 (resume), pid <N>, log <LOG(902)>`; a line that starts with `orq queue: p1 902 ended with ` and ends with `, pid <N>, log <LOG(902)>`; and `ONCE`.
      - `R/hold/item-901.pid` and `LOG(901)` do not exist.
      - `refs/heads/main` is `m`, `for-each-ref refs/heads` is `h`, and `refs/remotes/origin/main` is `git -C <O> rev-parse main`.
      - `git -C <P1> tag -l` is empty, and `<P1>/.git/FETCH_HEAD` does not exist.
      - `fetches()` is exactly `[FETCH]`, and no line of `R/git-calls` has as its first word `pull`, `merge`, `push`, `rebase`, `reset` or `update-ref`.
      - Then `orq status <Q>`'s `now p1 901` line is exactly `now p1 901: waits: stale base, main is 1 commit behind the last fetched origin/main; run git -C <P1> pull --ff-only; areas a`.
    - After a pull, the fresh item starts.
      - Setup: `project([("901", "a")])`, `origin()`, `ahead()`, `queue(["901"])`.
      - The first run is ok with stdout exactly `STALE` and `ONCE`. `R/hold` is empty, and `D/logs` does not exist.
      - The test runs `git -C <P1> pull --ff-only` (exit 0). `refs/heads/main` is then `git -C <O> rev-parse main`.
      - The second run is ok with stdout exactly `orq queue: started p1 901 (fresh), pid <N>, log <LOG(901)>`, `orq queue: p1 901 ended with exit 1, pid <N>, log <LOG(901)>`, `ONCE`. `fetches()` is exactly `[FETCH, FETCH]`.
15. A failing fetch.
    - The last fetched ref decides. `project([("901", "a")])`, `origin()`, `git -C <P1> remote set-url origin <R>/gone.git`, `queue(["901"])`. The run is ok, with stdout exactly:
      1. `orq queue: cannot fetch origin main; the last fetched origin/main decides, and main is not behind it: p1: GONE`
      2. `orq queue: started p1 901 (fresh), pid <N>, log <LOG(901)>`
      3. `orq queue: p1 901 ended with exit 1, pid <N>, log <LOG(901)>`
      4. `ONCE`

      `fetches()` is `[FETCH]`, and `refs/remotes/origin/main` is unchanged.
    - The last fetched ref already holds the start. `project([("901", "a")])`, `origin()`, `ahead()`. Then the test runs `git -C <P1> fetch --no-write-fetch-head origin +refs/heads/main:refs/remotes/origin/main` and sets the URL to `<R>/gone.git`. The run is ok, with stdout exactly `STALE` and `ONCE`. `fetches()` is empty, and `R/hold` is empty.
    - Never fetched: fail closed. `project([("901", "a")])`, `git -C <P1> remote add origin <R>/gone.git`, `queue(["901"])`. The run is ok, with stdout exactly `orq queue: project p1 waits for its base: origin/main was never fetched, and GONE; nothing fresh starts in p1 until a fetch works` and `ONCE`. `fetches()` is `[FETCH]`, `R/hold` is empty, and `D/logs` does not exist.

Every binary case removes `ORQ_SESSION` (item 029's test hygiene) and runs `orq` with `LC_ALL=C`, so git's messages are the English ones pinned above. The `git(dir)` of criteria 9 to 11 sets `LC_ALL=C` for the same reason. No case uses the network: every `origin` is a local folder, or a path that does not exist. At the end of every case of `queue_stale_base.rs` in `orq-cli`, `R/calls` does not exist: 0 fake `gh`, `codex` or `claude` calls (spec-05 criterion 28).

### Review round 1 (PR 46): a symbolic `origin/main`

The PR review found that git's fetch follows a symbolic `refs/remotes/origin/main`. With `git symbolic-ref refs/remotes/origin/main refs/heads/main`, the merged fetch moved the local `main` to `origin`'s and dropped a local-only commit, and the read then said `Current`. Step 1b of the adapter fixes it. These changes are a declared behavior change of item 031's own cases, made in a new RED on the same branch:

- Criteria 9 and 10: `READS` gains `symbolic-ref --quiet refs/remotes/origin/main` as its second line (between `remote get-url origin` and the first `rev-parse`), and its `NOENV` count grows from four to five. Criterion 10's `fetch_base` call adds `remote get-url origin`, `symbolic-ref --quiet refs/remotes/origin/main`, `FETCHARGS`, then `READS`, and `NOENV`, `NOENV`, `FETCHENV`, then five `NOENV`. Nothing else in them changes.
16. `orq-adapter-git`, a symbolic `origin/main` (`remote_base.rs`). `P` as in criterion 9, one commit in `P` (`m` = its `refs/heads/main`), `push2()`, then `sh(P, ["symbolic-ref", "refs/remotes/origin/main", "refs/heads/main"])`, and `r = refs(P)`.
    - `git(P).base_state("main")` and `git(P).fetch_base("main")` are each exactly `Err(Failed { what: "git symbolic-ref", detail: "refs/remotes/origin/main is a symbolic ref to refs/heads/main" })`.
    - The `fetch_base` call adds exactly `remote get-url origin` and `symbolic-ref --quiet refs/remotes/origin/main` to `calls()`.
    - `refs(P)` is `r`, `refs/heads/main` is `m`, and `P/.git/FETCH_HEAD` does not exist.
17. `orq queue` and `orq status` with a symbolic `origin/main` (`queue_stale_base.rs`, its fixtures). `project([("901", "a")])`, `origin()`, then one empty commit on `P1`'s `main` (`commit --allow-empty -m local`), `m` = `git -C <P1> rev-parse refs/heads/main`, `git -C <P1> switch -c work`, `git -C <P1> symbolic-ref refs/remotes/origin/main refs/heads/main`, `ahead()`, `queue(["901"])`.
    - The run is ok, with stdout exactly `orq queue: project p1 waits for its base: git symbolic-ref failed: refs/remotes/origin/main is a symbolic ref to refs/heads/main; nothing fresh starts in p1 until it can be read` and `ONCE`.
    - `fetches()` is empty, `refs/heads/main` is `m`, `R/hold` is empty, and `D/logs` does not exist.
    - Then `orq status <Q>`'s `now p1 901` line is exactly `now p1 901: waits: stale base, it cannot be read: git symbolic-ref failed: refs/remotes/origin/main is a symbolic ref to refs/heads/main; areas a`.

Size of the round: 2 new cases (16 and 17) and 2 changed cases (9 and 10, through `READS` and criterion 10's call lists). The new cases and the changed ones fail before the round's GREEN.

### Review round 2 (PR 46): a symbolic local branch

The second review found the inverse layout: `git symbolic-ref refs/heads/main refs/remotes/origin/main` on a checkout of another branch. The round 1 fetch then changed what `main` resolves to, the read said `Current`, and a fresh item started. Step 1c refuses any symbolic ref under `refs/heads`, so every local branch keeps its sha (rule 10). Changes, again of item 031's own cases, in a new RED:

- Criteria 9 and 10: `READS` gains `for-each-ref --format=%(refname) %(symref) refs/heads` as its third line (after the `symbolic-ref` line), and its `NOENV` count grows from five to six. Criterion 10's `fetch_base` call adds `remote get-url origin`, `symbolic-ref --quiet refs/remotes/origin/main`, the `for-each-ref` line, `FETCHARGS`, then `READS`, with `NOENV` three times, `FETCHENV`, then six `NOENV`. Criteria 16 and 17 do not change: the `symbolic-ref` step fails first.
18. `orq-adapter-git`, a symbolic local branch (`remote_base.rs`). `P` as in criterion 9, one commit in `P`, `push2()`, then `sh(P, ["switch", "-c", "work"])`, `sh(P, ["symbolic-ref", "refs/heads/main", "refs/remotes/origin/main"])`, `m = sh(P, ["rev-parse", "refs/heads/main"])` and `r = refs(P)`.
    - `git(P).base_state("main")` and `git(P).fetch_base("main")` are each exactly `Err(Failed { what: "git for-each-ref", detail: "refs/heads/main is a symbolic ref to refs/remotes/origin/main" })`.
    - The `fetch_base` call adds exactly `remote get-url origin`, `symbolic-ref --quiet refs/remotes/origin/main` and `for-each-ref --format=%(refname) %(symref) refs/heads` to `calls()`.
    - `refs(P)` is `r`, `refs/heads/main` still resolves to `m`, and `P/.git/FETCH_HEAD` does not exist.
19. `orq queue` with a symbolic local `main` (`queue_stale_base.rs`). `project([("901", "a")])`, `origin()`, `git -C <P1> switch -c work`, `git -C <P1> symbolic-ref refs/heads/main refs/remotes/origin/main`, `m` = `git -C <P1> rev-parse refs/heads/main`, `ahead()`, `queue(["901"])`.
    - The run is ok, with stdout exactly `orq queue: project p1 waits for its base: git for-each-ref failed: refs/heads/main is a symbolic ref to refs/remotes/origin/main; nothing fresh starts in p1 until it can be read` and `ONCE`.
    - `fetches()` is empty, `refs/heads/main` still resolves to `m`, `R/hold` is empty, and `D/logs` does not exist.

Size of the round: 2 new cases (18 and 19) and 2 changed cases (9 and 10).

### Locked cases the change could affect

None changes, and none is expected to fail:
- item 028's `crates/orq-cli/tests/status.rs`:
  - its fixtures have no `origin`, except criterion 28's, which was never fetched. Both give "not checked", so every pinned text, the last line `SB` and `"stale_base": "not_checked"` stay;
  - criterion 28's snapshot, `FETCH_HEAD`, `refs/remotes` and git-call checks hold. The new reads are `remote get-url` and `rev-parse --verify`, which write nothing and are not in its list (facts 8 and 11);
  - criterion 29's schema check allows new keys;
- item 028's `crates/orq-core/tests/status_view.rs`: it builds `StatusPorts` with `new` only, so `gather_project` reads no base and the view is item 028's;
- item 022's `queue_plan.rs`: the planner does not change;
- item 030's `queue_loop.rs`: it never calls `with_base_fetch`, so the loop is item 030's. No merged case calls `queue_facts_of`, and `QueueFactsRead::new` starts with no base, so `QueueFactsRead` equality holds;
- item 035's cases (`run_start_areas.rs`, `run_lock_reader.rs`, `start_areas.rs`, `branch_files.rs` and its journal and item-file cases): they run `orq run` or its ports, never `orq status` or `orq queue`, and have no `origin`;
- item 030's `queue.rs`: its projects have no `origin`, so the gather reads `NoOrigin`, and the loop prints and fetches nothing new;
- `git_cli.rs`, `item_branches.rs` and the other `orq-adapter-git` cases: `GitCli`'s other methods and `run` behave as before. The fetch's environment lines are added for the fetch only;
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate or dependency changes (fact 12);
- `crates/orq-adapter-item-files/tests/item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`: this file loads with `Area: cli, queue, git`.

## Expected size

15 criteria, one test case each: 15 new cases. The RED may split criteria 3, 4 and 9 into two cases each, 12 into three, 14 into two, and 15 into three (each bullet of 14 and 15 runs in its own `Case`). That gives 23. With one spare case for a split the RED review asks for, the total is at most 24, the limit this item allows. No case changes (638 locked cases at 9ab1215, items 030 and 035 included).
- Criterion 7 is a control that passes before the GREEN.
- When criterion 3 is split, its first two bullets make one case, which fails before the GREEN. Its last two make the other, a control: item 030's loop already gives those lines.
- Every other case fails before the GREEN.

Budget per criterion:
- criteria 1 to 7 (`orq-core`, the loop): 1 each, and at most 2 each for criteria 3 and 4 (at most 9);
- criterion 8 (`orq-core`, the gather): 1 (1);
- criteria 9 to 11 (`orq-adapter-git`): 1 each, and at most 2 for criterion 9 (at most 4);
- criteria 12 and 13 (`orq status`): at most 3 for criterion 12, and 1 for criterion 13 (at most 4);
- criteria 14 and 15 (`orq queue`): 2 for criterion 14 and 3 for criterion 15 (5);
- one spare case for a split the RED review asks for (1).

That is at most 24. The core criteria run on item 030's fake clock, in milliseconds. The adapter and binary criteria run real git on local folders with no network, a few seconds in all. If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
