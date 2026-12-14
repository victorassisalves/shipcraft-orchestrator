# CI on GitHub

Since 2026-12-13 this repository's suite runs in GitHub Actions, not on the owner's machine.

## What runs where

- `.github/workflows/ci.yml` runs `lint`, `test` (Linux), `test-macos` and `windows-core` on every
  pull request. Its `suite` job needs `lint`, `test` and `windows-core` and fails unless all three
  succeeded; `suite` is the one check Shipcraft names.
- `.github/workflows/shipcraft.yml` (`shipcraft-recheck`) builds Shipcraft at a pinned commit and
  runs `shipcraft ci` in re-check mode: it posts `shipcraft/ci` after checking every commit of the
  PR (locks, sealed files, the config under an open lock, the hook files). It does not run the
  suite. It runs only while the base branch's `.shipcraft.toml` has `ci = "github"` with
  `suite_checks`.
- The review stays local: `shipcraft pr` runs it on this machine and posts `shipcraft/review`.

`.shipcraft.toml`:

```toml
[execution]
ci = "github"
suite_checks = ["suite"]
review = "local"
```

`shipcraft pr` waits for `shipcraft/ci` and `suite` (up to `ci_timeout`), then runs the review.
`shipcraft merge` requires `shipcraft/ci`, `suite` and `shipcraft/review`.

## shipmaster

`shipmaster run` reads the base branch's `.shipcraft.toml` (item 118). In this mode CI passes only when
`shipcraft/ci` and every named check are green. A failed `suite` opens a CI fix round whose session
gets the failed GitHub Actions run's log, kept at `<git dir>/orq/github-ci-<run>.log`. A failed
re-check, a check that never finished, or a failed check with no Actions run stops the item for a
person.

## Rulesets on `main`

- "main: no deletion, no force push": no bypass.
- "main: required checks": `shipcraft/ci`, `shipcraft/review` and `suite`; not strict (the
  optimistic merge of the ADR-009 amendment); the admin role may bypass, so mechanical commits can
  still go straight to `main`.

## Release pull requests

Release-please opens its PR with the workflow token, so its runs wait in `action_required`.
Approve each run (the "Approve and run" button, or
`gh api -X POST repos/<owner>/<repo>/actions/runs/<id>/approve`), then run `shipcraft pr` on the
release branch as usual.

## Pinned Shipcraft

The re-check workflow builds Shipcraft from its public repository at the commit of the release that
`shipcraft_min` needs. Bump `SHIPCRAFT_SHA` in `.github/workflows/shipcraft.yml` whenever
`shipcraft_min` goes up.

## Revert

Set `ci = "local"` in `.shipcraft.toml` and drop `suite_checks`; the re-check workflow then does
nothing, and `shipcraft pr` runs the suite on this machine again. To remove it fully, delete
`.github/workflows/shipcraft.yml` and the `suite` job, and drop `suite` from the required checks.
