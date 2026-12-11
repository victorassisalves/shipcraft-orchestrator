# A1-item067: `orq run` takes its run lock through a symlinked `run.lock` and empties the file it points to

- Found by: the write-set audit of main 765ffd7fb8321d2551ddc59704d9dfcb38eb76d7, run while item 067 was drafted (2026-12-11), as its finding B1. A scratch build of that main demonstrated it.
- Pre-fix sha: 798a231c513ba45dd0e1513537c763b29590004c (main; the script below printed the "Observed" block there on 2026-12-11).
- Shipped in: shipcraft-orchestrator-v0.2.0 (`orq run`'s run lock, item 012, PR #18, squashed as e20a338).
- Fixed by: item 068 (`docs/items/item-068-symlinked-writes.md`).
- Fix commit: c4aa242ddb6ff47b9d989bcc4d09d9861fc44af3.
- RED commit: c3db5cbc2854fa39497196baba192277b336949a.
- Severity: data_or_access. A file outside the git dir loses its content.
- Class: environment (a filesystem symlink in the git dir).

## Rule

spec-06, point 3: orq writes nothing outside spec-04's list, and "A write that would land outside the list, for example through a symlink, is refused before it happens." spec-04's list holds `<D>/orq/run.lock`, not the file a link there points to.

## Reproduction

Build `orq` at the pre-fix sha in a separate folder. From a clone of this repository, run `mkdir <tmp>/pre && git archive 798a231c513ba45dd0e1513537c763b29590004c | tar -x -C <tmp>/pre`, then in `<tmp>/pre` run `CARGO_TARGET_DIR=<tmp>/target cargo build --locked -p orq-cli`. This writes nothing in your checkout or its target folder. The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`.

Then run this script with the binary's path (`<tmp>/target/debug/orq`), absolute or relative to the folder you run it from. It needs git and a POSIX shell, and uses fake `shipcraft`, `gh`, `codex` and `claude`; no agent starts, since orq refuses at its clean-tree check.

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
mkdir -p bin p1/docs/items p1/.shipcraft/briefs
# Fake tools: shipcraft answers status with no open lock; the agents and gh exit 97.
printf '#!/bin/sh\n[ "$1" = status ] && printf "shipcraft: branch main\\nshipcraft: open locks: none\\n"\nexit 0\n' > bin/shipcraft
for n in gh codex claude; do printf '#!/bin/sh\nexit 97\n' > bin/$n; done; chmod 755 bin/*
printf '[roles]\nred = "codex"\ngreen = "claude"\n' > p1/.shipcraft.toml
printf '# RED\n' > p1/.shipcraft/briefs/red.md; printf '# GREEN\n' > p1/.shipcraft/briefs/green.md
printf '# Item 901: w\n\n## Frozen interface\n\nNone.\n' > p1/docs/items/item-901-w.md
g init -q -b main p1; g -C p1 add -A; g -C p1 commit -q -m baseline
printf 'n\n' > p1/notes.txt   # an untracked file: orq refuses at the clean-tree check
# The run lock is a symlink to a file outside the repository.
printf 'a file orq does not own\n' > outside.txt
mkdir p1/.git/orq; ln -s ../../../outside.txt p1/.git/orq/run.lock
echo "outside before: $(wc -c < outside.txt | tr -d ' ') bytes"
PATH="$T/bin:$GITDIR:/usr/bin:/bin" HOME="$T" "$ORQ" run "$T/p1" 901 > out 2>&1
echo "exit: $?"; sed -e "s|$T|<tmp>|g" out
echo "outside after:  $(wc -c < outside.txt | tr -d ' ') bytes"
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
outside before: 24 bytes
exit: 1
orq refused: the working tree has changes
Why: orq commits every change the RED session leaves, so the tree must be clean before it starts (1 changed path(s), the first notes.txt)
Next: commit the changes (the item file included) or stash them on main, then run again
outside after:  0 bytes
```

The run took its lock through the link (the holder line replaced the file's content), then refused for the untracked file and released the lock, which empties the file.

## Expected

The run lock is refused before any write, and the outside file keeps its bytes:

```text
outside before: 24 bytes
exit: 1
orq refused: the run lock cannot be taken
Why: cannot take <tmp>/p1/.git/orq/run.lock: orq/run.lock is a symlink
Next: fix what the Why line says (orq keeps its run lock in the checkout's git dir), then run orq run again
outside after:  24 bytes
```

## Root cause

`crates/orq-adapter-journal/src/lib.rs` at the pre-fix sha: `RunLock::acquire` (lines 662 to 728) makes `<git dir>/orq` with `fs::create_dir_all` and opens `orq/run.lock` with read, write and create (673 to 684), with no check for a symlink on either, so the open follows a link. It then writes the holder line with `set_len(0)` and `write_all` (719 to 721), and `release_file` (656 to 659) empties the file with `set_len(0)` when the run ends. Only the read-only probe (830 to 868) checks for a symlink.

## Fix

Below the git dir, as git prints it, each folder orq makes or uses is checked for a symlink before it is used, and `run.lock` is opened with `O_NOFOLLOW`; a symlink there is refused with `cannot take <path>: <part> is a symlink`, where `<part>` is `orq` or `orq/run.lock`. The same guard covers the journal (A2-item067), the session file, the wrong-test report, packs, readings, and the queue folder `<file>.orq` with its files.

The tests are in `crates/orq-adapter-journal/tests/symlinked_writes.rs`, `crates/orq-adapter-agent/tests/symlinked_session_file.rs` and `crates/orq-cli/tests/run_symlinked_writes.rs`.

## Reverting for a benchmark

On a copy of the repository, put back `fs::create_dir_all` and the plain open in `RunLock::acquire` (or build the pre-fix sha directly). Then `run_lock_refuses_a_symlinked_leaf_and_never_touches_its_target` and `run_lock_refuses_a_symlinked_orq_folder` in `symlinked_writes.rs`, and `symlinked_run_lock_refuses_the_run_and_keeps_the_outside_file` in `run_symlinked_writes.rs`, fail, and the reproduction prints the observed text again. `a_git_dir_given_through_a_symlink_is_trusted` is a control and still passes.
