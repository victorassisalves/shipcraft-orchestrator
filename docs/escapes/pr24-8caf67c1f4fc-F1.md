# pr24-8caf67c1f4fc-F1: a symlinked `<project>.orq` breaks orq's recognition of its own worktree

- Found by: a probe of PR #24 (`orq run --worktree`) at its head 8caf67c1f4fc (finding F1). It still reproduced at the PR's final head 20f5f504cb46.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.2.0 (PR #24, squashed as 6bd71b6).
- Fixed by: item 060 (`docs/items/item-060-orq-dir-symlink.md`).
- Severity: wrong_result. Run 1 keeps a worktree and a branch it should remove; run 2 refuses the worktree orq made itself. Nothing crashes and no data is lost.
- Class: link (a symlinked folder in a path orq builds).

## Rule

spec-06, point 5: orq follows a symlinked `<main checkout>.orq`. The path orq builds and its resolved path count as the same worktree in every identity check (reuse, removal after a refusal or a merge, the "checked out in" check). Lines and refusals print the path orq built. Item 017, choice 6: after a refusal, orq removes the worktree and the branch this run made when nothing was committed there.

## Reproduction

Build `orq` at the pre-fix sha in a separate copy, so your own checkout and target folder stay as they are: `git worktree add --detach <tmp>/pre a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08`, then in `<tmp>/pre` run `CARGO_TARGET_DIR=<tmp>/target cargo build --locked -p orq-cli`. The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`. Afterwards, `git worktree remove --force <tmp>/pre` drops that copy from your checkout's worktree list.

Then run this script with the binary's path (`<tmp>/target/debug/orq`), absolute or relative to the folder you run it from. It needs `git` on `PATH`, and gives orq only `git`: no `shipcraft`, `gh` or agent runs. It runs real `git` and no fake: the defect is in how git records the path, so a fake git cannot show it.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
GIT=$(command -v git) || { echo "repro: git is not on PATH" >&2; exit 2; }
T=$(mktemp -d); T=$(cd "$T" && pwd -P) || exit 1
mkdir -p "$T/tools" "$T/home" "$T/elsewhere" "$T/P/docs/items"
ln -s "$GIT" "$T/tools/git"
export HOME="$T/home" XDG_CONFIG_HOME="$T/home" GIT_CONFIG_NOSYSTEM=1
g() { git -c user.name=t -c user.email=t@t -c init.defaultBranch=main -C "$T/P" "$@"; }
g init -q
printf '[roles]\nred = "codex"\ngreen = "claude"\n' > "$T/P/.shipcraft.toml"
printf '# Item 901: Fix a word in the README\n\nLane: mechanical\n' > "$T/P/docs/items/item-901-readme-word.md"
printf 'teh word\n' > "$T/P/README.md"
g add -A; g commit -qm baseline
# <project>.orq is a symlink to another folder. PATH holds only git, so the inner run
# refuses at shipcraft before any session, and the worktree gets no commit.
ln -s "$T/elsewhere" "$T/P.orq"
run() { env -i HOME="$T/home" PATH="$T/tools" TMPDIR="$T" "$ORQ" run "$T/P" 901 --worktree 2>&1 | sed "s#$T#<T>#g"; }
echo '--- run 1'; run
echo '--- after run 1: worktrees and branches'
g worktree list --porcelain | sed -n "s#^worktree $T#<T>#p"; g branch --list 'item/*' --format='%(refname:short)'
echo '--- run 2'; run
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

`<T>` is the folder `mktemp -d` made, with symlinks resolved. Both runs exit 1.

```text
--- run 1
orq: worktree <T>/P.orq/item-901 created for item/901-readme-word from main
orq: worktree <T>/P.orq/item-901 kept for item/901-readme-word; run the Next line's commands in <T>/P.orq/item-901 (git switch main fails there), then go on with orq run <T>/P 901 --worktree; to start over, once no orq run or session uses it: git worktree remove <T>/P.orq/item-901 && git branch -D item/901-readme-word (this drops every commit on item/901-readme-word)
orq refused: shipcraft is not installed or not on PATH
Why: orq reads the project's state through Shipcraft and could not start it
Next: install Shipcraft or put it on PATH, then run again
--- after run 1: worktrees and branches
<T>/P
<T>/elsewhere/item-901
item/901-readme-word
--- run 2
orq refused: item/901-readme-word is checked out in <T>/elsewhere/item-901
Why: orq run --worktree runs an item in the project checkout given or in its own worktree <T>/P.orq/item-901, never in another checkout
Next: run orq run <T>/elsewhere/item-901 901 --worktree to go on there, or switch <T>/elsewhere/item-901 to another branch, then run orq run <T>/P 901 --worktree again
```

`orq status` at the pre-fix sha loses the worktree too: with a Now entry for item 901 and its worktree made through the link, it prints `now p1 901: waits for a person: branch item/901-readme-word exists and has no worktree` and `work in progress 0 of 2`, where a real `P.orq` folder gives `its worktree has no journal row` and `1 of 2`.

## Expected

The same as with a real `P.orq` folder. Run 1 removes what it made, and run 2 does the same again:

```text
--- run 1
orq: worktree <T>/P.orq/item-901 created for item/901-readme-word from main
orq: worktree <T>/P.orq/item-901 removed and item/901-readme-word deleted: the run left no commit there; follow the refusal's Next on main, not on item/901-readme-word, then run orq run <T>/P 901 --worktree
orq refused: shipcraft is not installed or not on PATH
Why: orq reads the project's state through Shipcraft and could not start it
Next: install Shipcraft or put it on PATH, then run again
--- after run 1: worktrees and branches
<T>/P
```

A worktree kept under the link is reused: `orq: worktree <T>/P.orq/item-901 reused for item/901-readme-word`.

## Root cause

At the pre-fix sha, `crates/orq-core/src/worktree.rs` lines 166 to 173 build `W` as the main record's path plus `.orq/item-<id>`, without resolving symlinks. `git worktree add` (`crates/orq-adapter-git/src/lib.rs` 604 and 607) records the worktree's real path, so `git worktree list` gives the resolved one. Every check that a record is `W` compares the two paths byte for byte:
- `worktree.rs` 300, the "`W` holds another checkout" guard, never fires;
- `worktree.rs` 321, the reuse row, never matches, so run 2 falls to the "is checked out in" refusal (324 to 338);
- `worktree.rs` 422, `on_branch`: the start commit after the add is unknown, so step 8 prints the kept line instead of removing `W` (run 1), and step 7 would keep `W` after a merge;
- `worktree.rs` 269 prints the resolved path in the locked and prunable refusals;
- `crates/orq-core/src/status.rs` 476, `read_project`: a record counts as an item worktree only when its parent is the built `.orq` folder, so `orq status` and `orq queue` lose it.

A project path given through a symlink is not affected: git returns the main record's path resolved, so only the `.orq` part, which orq composes itself, differs.

## Fix

The port `Worktrees` gains a provided method `resolve(&Path) -> PathBuf` whose default returns the path. `GitCli` overrides it: the path's parent canonicalized, joined with its last part, or the path itself when the parent cannot be canonicalized. `run_in_worktree` calls it once on `W`; a record is `W` when its path is `W`, or when `resolve` of its path equals `resolve(W)`. Resolving both sides makes the disk's spelling of a folder name, which can differ from the spelling git keeps from the link's text, cancel out. `read_project` uses the same test for `<main>.orq/<last part>`. Lines keep printing `W`.

The tests are `crates/orq-core/tests/run_in_worktree_symlink.rs`, `crates/orq-core/tests/status_symlink.rs`, `crates/orq-adapter-git/tests/git_worktree_resolve.rs` and `crates/orq-cli/tests/run_worktree_symlink.rs`.

## Reverting for a benchmark

The pre-fix sha gives the reproduction only: the new test files do not compile there, since `Worktrees::resolve` does not exist. For the tests, on a copy of the repository after the fix, delete `GitCli`'s `resolve` override, so the trait's default returns the path unchanged. Then `resolve_follows_a_symlinked_parent_as_git_records_it`, `symlinked_orq_folder_run_removes_its_worktree_and_branch` and `symlinked_orq_folder_kept_worktree_is_reused` fail, and the reproduction prints the observed text again. Reverting the core comparisons too (keeping the trait's method and its default) also fails `fresh_worktree_left_no_commit_is_removed_with_its_branch`, `resolved_record_is_reused_and_removed_after_the_merge`, `resolved_record_with_another_branch_or_detached_head_is_refused_as_w`, `locked_or_prunable_resolved_record_is_named_as_w` and `worktree_listed_at_the_resolved_folder_is_the_items_worktree`. A one-sided core comparison (a record is `W` when its path is `W` or `resolve(W)`) fails `resolved_record_is_reused_and_removed_after_the_merge` only. These three are controls and still pass: `another_checkout_beside_the_resolved_folder_is_still_refused`, `only_item_folders_under_the_built_or_resolved_folder_count` and `resolve_keeps_a_path_whose_parent_is_real_missing_dangling_or_a_loop`.
