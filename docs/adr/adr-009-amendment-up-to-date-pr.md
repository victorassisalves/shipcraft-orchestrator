# ADR-009 amendment: automatic merge only for an up-to-date pull request

Date: 2026-12-12. Status: approved by the owner on 2026-12-12.

Implementation at main: not implemented; orq never merges (spec-04's write set), and the automatic merge of the first amendment (`adr-009-amendment-auto-merge.md`) is not built.

## Context

The first amendment allows an automatic merge "only when all of these facts exist for the same commit: CI is green, the cross review approved it, and the locked tests pass", with a squash merge.

Two items of a project can run at once (spec-05, work in progress up to 2). When item A merges while item B is open, B's PR is behind `main`. A squash merge of B then writes a tree that joins B's changes with A's. No CI run, review or locked test ever saw that tree. The facts exist for B's head commit, not for what lands on `main`.

When B's head contains the current `main`, the squash merge writes exactly B's head tree on top of `main`. The facts checked on B's head are then facts about what lands.

Bringing B up to date is not free today. A merge of `main` into B adds a commit after the lock closed, which orq refuses (`crates/orq-core/src/resume.rs`, "has commits after lock … closed"). A rebase rewrites every commit, the lock commit included, and the review and CI results no longer name the new head.

GitHub's merge queue tests each PR joined with `main` and the PRs ahead of it before it merges. It needs CI that runs on the `merge_group` event (GitHub's "Managing a merge queue" page). This repository's CI runs on `pull_request` and on pushes to `main` only (`.github/workflows/ci.yml`). Whether a merge queue is available for a repository owned by a personal account was not verified.

## Change to the Decision section

Replace "With the setting on, the orchestrator merges without a click only when all of these facts exist for the same commit: CI is green, the cross review approved it (reviewer from a different model family than the author), and the locked tests pass." with the items below. Every other item stays as it is.

- With the setting on, the orchestrator merges without a click only when all of these facts exist for the PR's head commit: CI is green, the cross review approved it (reviewer from a different model family than the author), and the locked tests pass.
- And that head commit contains the current `origin/main`, read right before the merge: the PR is up to date. `main` can still move between that read and the merge; the project closes that gap with GitHub's branch protection "require branches to be up to date before merging", or accepts it as a known race.
- A PR that is behind `main` is not merged automatically. It becomes an `orq pending` entry for a person, with the evidence: how many commits it is behind and whether they touch the item's files.
- orq does not update a PR's branch by itself under this amendment.

## Consequences

- With a project's work in progress at 2, the second of two items that run together is almost always behind when the first merges, so it stops for a person. A mission that must finish alone (ADR-014) runs with a work in progress of 1 until a way to update a branch exists. That trades speed for autonomy, and Victor chooses per project.

## Options considered

- Merge a PR that is behind when GitHub reports no conflict. Rejected: no conflict in text is not a test of the joined code.
- Update the branch (merge `main` into it) and run CI and the review again. Not taken now: it needs a rule for a commit after the lock closed, in Shipcraft and in orq.
- GitHub's merge queue. Not taken now: it needs `merge_group` in CI and a check that the repository can use it. It is the likely next step when two items often merge close together.

## New open questions

- Does `shipcraft merge` already refuse a PR that is behind `main`, and does it merge a named head commit (so a push after the check is refused)? Not verified.
- When is a way to update a branch worth building (a rule for a commit after the lock closed, or the merge queue)? Measure how many mission items stop as behind.
