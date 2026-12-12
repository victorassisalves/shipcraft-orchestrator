# ADR-009 amendment: automatic merge of parallel items, and a red `main` stops the line

Date: 2026-12-12. Status: approved by the owner on 2026-12-12.

Implementation at main: not implemented; orq never merges (spec-04's write set), and the automatic merge of the first amendment (`adr-009-amendment-auto-merge.md`) is not built.

## Context

The first amendment allows an automatic merge "only when all of these facts exist for the same commit: CI is green, the cross review approved it, and the locked tests pass", with a squash merge.

Two items of a project can run at once (spec-05, work in progress up to 2). When item A merges while item B is open, B's PR is behind `main`. A squash merge of B then writes a tree that joins B's changes with A's. No CI run, review or locked test ever saw that tree. Separate areas make a break less likely, not impossible.

What exists today:
- `shipcraft merge` (Shipcraft 2.99.0, `nucleo/src/merge.rs` at ea7b681) checks a green `shipcraft/ci`, the required checks and `shipcraft/review` at the PR's head, then runs `gh pr merge <n> --squash --match-head-commit <head>`. A push after the check makes GitHub refuse the merge. It does not check that the PR contains the current base, so a PR that is behind is merged today.
- This repository's CI runs on every push to `main` (`.github/workflows/ci.yml`), so a merge that breaks `main` shows up as a red run on `main`.
- Bringing a PR up to date is not free: a merge of `main` into the branch adds a commit after the lock closed, which orq refuses (`crates/orq-core/src/resume.rs`), and a rebase rewrites every commit, the lock commit included.
- GitHub's merge queue, which tests each PR joined with `main` before it merges, was announced as available on GitHub Enterprise Cloud and in public repositories owned by organizations (GitHub changelog, 2023-07-12). This repository is owned by a personal account. The current docs pages read on 2026-12-12 state no availability rule.

Victor's call on 2026-12-12: two green items may both merge; if the join breaks, the team goes back and fixes it.

## Change to the Decision section

Keep the first amendment's conditions on the PR's head commit. Add the items below.

- An automatic merge does not require the PR to contain the current `main`. Two green items of a project may both merge, one after the other (an optimistic merge).
- A red `main` stops the line. When the latest CI run on `main` is red after an automatic merge, orq:
  - starts no automatic merge and no fresh item in that project until `main` is green again;
  - tells Victor (`--notify`) and lists an `orq pending` entry with the red run, the merges since the last green run, and the two ways back: revert the last squash commit, or a fix item.
- The way back is a person's choice in this amendment. With squash merges, one revert undoes one item.
- The first amendment's post-merge failure rate counts these breaks. Above the project's threshold, the project goes back to manual merge, as that amendment says.

## Options considered

- Merge only a PR that contains the current `main`. Not taken: the second of two parallel items would almost always stop for a person, so a mission could not finish alone with a work in progress of 2.
- Update the branch (merge `main` into it) and run CI and the review again before merging. Not taken now: it needs a rule in Shipcraft and orq for a commit after the lock closed. It is the next step if breaks are frequent.
- GitHub's merge queue. Not taken: announced only for organization-owned public repositories and Enterprise Cloud, and it needs CI on the `merge_group` event.

## New open questions

- Does orq read `main`'s CI after a merge, and from where (the commit status of the merge commit, or the workflow run)?
- Should a red `main` that orq did not cause (a person's push) also stop the line? This draft says yes: the line stops on any red `main`.
- What threshold of breaks sends a project back to manual merge (shared with the first amendment's open question)?
