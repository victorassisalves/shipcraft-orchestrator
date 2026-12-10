# pr46-fc32c57b9eae-F1: the base fetch moves `main` through a symlinked `refs/remotes/origin`

- Found by: a probe of PR #46 (`orq queue`'s stale-base gate), at its head fc32c57b9eae. It still reproduced at the PR's final head 7c763b1a5d15.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.9.0 (PR #46, squashed as 1a530ff).
- Fixed by: item 061 (`docs/items/item-061-origin-symlink.md`).
- Severity: data_or_access. An unpushed commit drops off `main`, and a fresh item starts on the moved `main`.
- Class: environment (a filesystem symlink in the git dir).

## Rule

spec-05, the stale base: "The fetch changes only remote-tracking refs." and "orq never moves `main`." spec-06, point 5: orq refuses a symlink on `refs/remotes`, on `refs/remotes/origin`, or on any part of the base name below it, in the common git dir, wherever it points, and the project's fresh items wait for their base with the "cannot be read" line.

## Reproduction

Build `orq` at the pre-fix sha in a separate folder. From a clone of this repository, run `mkdir <tmp>/pre && git archive a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 | tar -x -C <tmp>/pre`, then in `<tmp>/pre` run `CARGO_TARGET_DIR=<tmp>/target cargo build --locked -p orq-cli`. This writes nothing in your checkout or its target folder. The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`.

Then run this script with the binary's path (`<tmp>/target/debug/orq`), absolute or relative to the folder you run it from. It needs git and a POSIX shell, makes a local bare `origin`, and uses fake `shipcraft`, `gh`, `codex` and `claude` that exit 97.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
GITDIR=$(dirname "$(command -v git)") || exit 1
T=$(mktemp -d); T=$(cd "$T" && pwd -P); cd "$T" || exit 1
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 LC_ALL=C; unset ORQ_SESSION
g() { git -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false "$@"; }
mkdir -p bin queues p1/docs/items p1/.shipcraft/briefs
# Fake tools: every outside program orq could start exits 97.
for n in shipcraft gh codex claude; do printf '#!/bin/sh\nexit 97\n' > bin/$n; chmod 755 bin/$n; done
printf '[roles]\nred = "codex"\ngreen = "claude"\n' > p1/.shipcraft.toml
printf '# RED\n' > p1/.shipcraft/briefs/red.md; printf '# GREEN\n' > p1/.shipcraft/briefs/green.md
printf '# Item 901: w\n\nArea: a\n' > p1/docs/items/item-901-w.md
g init -q -b main p1; g -C p1 add -A; g -C p1 commit -q -m baseline
g init -q --bare -b main origin.git
g -C p1 push -q "$T/origin.git" main; g -C p1 remote add origin "$T/origin.git"
g -C p1 commit -q --allow-empty -m local-only-work   # an unpushed commit on main
g clone -q origin.git up; g -C up commit -q --allow-empty -m up; g -C up push -q origin main
# Remote-tracking refs kept through a symlinked folder: refs/remotes/origin -> refs/heads.
mkdir -p p1/.git/refs/remotes; ln -s ../heads p1/.git/refs/remotes/origin
printf '[projects.p1]\npath = "%s"\n[queue]\nnow = ["p1 901"]\n' "$T/p1" > queues/q.toml
echo "main before: $(git -C p1 log --format=%s main | paste -sd ' ' -)"
# The fakes first, then git's own folder; HOME keeps your git config away from orq's git.
PATH="$T/bin:$GITDIR:/usr/bin:/bin" HOME="$T" "$ORQ" queue queues/q.toml --once 2>&1 | sed -e "s|$T|<tmp>|g" -e 's/pid [0-9]*/pid <pid>/'
echo "main after:  $(git -C p1 log --format=%s main | paste -sd ' ' -)"
echo "origin main: $(git -C origin.git log --format=%s -1 main)"
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
main before: local-only-work baseline
orq queue: started p1 901 (fresh), pid <pid>, log <tmp>/queues/q.toml.orq/logs/p1-901.log
orq queue: p1 901 ended with exit 1, pid <pid>, log <tmp>/queues/q.toml.orq/logs/p1-901.log
orq queue: done (--once): every child this orq queue started has ended
main after:  up baseline
origin main: up
```

The local commit `local-only-work` is gone from `main`, and item 901 started fresh on the moved `main`. `orq status queues/q.toml` before the queue run says `now p1 901: can start (fresh)`.

## Expected

`main` stays where it was, no fetch runs, and nothing starts:

```text
main before: local-only-work baseline
orq queue: project p1 waits for its base: git refs failed: refs/remotes/origin is a symlink; nothing fresh starts in p1 until it can be read
orq queue: done (--once): every child this orq queue started has ended
main after:  local-only-work baseline
origin main: up
```

## Root cause

`crates/orq-adapter-git/src/lib.rs` at the pre-fix sha:
- `RemoteBase::fetch_base` (lines 863 to 900) runs `git fetch … origin +refs/heads/main:refs/remotes/origin/main`. With the files ref backend, git writes the loose ref file `refs/remotes/origin/main` in the git dir. When the folder `refs/remotes/origin` is a symlink to `refs/heads`, that file is `refs/heads/main`, so the fetch force-updates the local `main` to `origin`'s tip.
- The guards before the fetch see only git symbolic refs: `remote_base_not_symbolic` (730 to 750, `git symbolic-ref --quiet refs/remotes/origin/main`) exits 1 because the ref file is a plain file, and `no_symbolic_local_branch` (752 to 782) finds no `%(symref)`. Neither looks at the filesystem.
- `BaseRead::base_state` (817 to 861) then compares `refs/heads/main..refs/remotes/origin/main`. Both name the same file, so it reports `Current`, before and after the fetch, and the queue starts the fresh item.

## Fix

`base_state` and `fetch_base` refuse, before any fetch, a symlink on `refs/remotes`, `refs/remotes/origin` or any part of `refs/remotes/origin/<base>`, and on `refs/heads` or any part of `refs/heads/<base>`, in the common git dir (`git rev-parse --path-format=absolute --git-common-dir`), wherever it points. The error is `git refs failed: <name> is a symlink`, and the queue holds the project's fresh items with the "cannot be read" line. The local side covers two more layouts that moved `main` the same way at the pre-fix sha: `refs/heads` a symlink to `remotes/origin`, and `refs/heads/main` a symlink file to `../remotes/origin/main`. A common git dir that git prints as a relative path, or that has no `refs` folder, is refused too, so the check never passes by looking in the wrong folder.

The tests are in `crates/orq-adapter-git/tests/remote_base_symlinks.rs`, `crates/orq-adapter-git/tests/remote_base.rs` (two cases that list git's calls) and `crates/orq-cli/tests/queue_symlinked_refs.rs`.

## Reverting for a benchmark

On a copy of the repository, remove the guard's call from `base_state` and `fetch_base` (or build the pre-fix sha directly). Then these eight tests fail: `symlinked_remote_origin_rejects_reads_and_fetches_without_moving_local_main`, `symlinked_remotes_folder_and_remote_ref_file_are_rejected`, `symlinked_local_heads_and_local_main_are_rejected`, `common_dir_is_checked_from_a_linked_worktree`, `only_parts_of_the_base_name_are_checked` and `an_unusable_common_git_dir_is_refused_before_any_fetch` in `remote_base_symlinks.rs`; `symlinked_remote_origin_holds_fresh_without_fetching_or_moving_main` and `symlinked_local_main_file_holds_fresh_without_fetching_or_moving_main` in `queue_symlinked_refs.rs`. Two cases of `remote_base.rs` that list git's calls also fail, because the guard's `rev-parse` line is gone: `base_state_reads_no_origin_unfetched_current_ahead_and_diverged_without_writes` and `fetch_updates_only_remote_main_even_with_local_branch_refmap_and_tag_config`. These two are controls and still pass: `sibling_links_and_a_branch_file_above_the_base_still_read_and_fetch` and `a_symlink_outside_the_walk_still_fetches_and_holds_a_stale_base`. The reproduction prints the observed text again.
