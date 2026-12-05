# Item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)

Status: proposal by Claude for the RED. From the spec "item pipeline (0.1)", ADR-001 and item 001, which left this out.

## Discovery card

- Problem: item 001 moves on "CI passed" and "review approved" with no commit attached, and has no path for a failure. A result for an old commit could move an item, and a failing item has nowhere to go.
- Success signal: in the pilot, no item moves on a result for a commit that is not its PR head, and every item that stops for a person stopped at a cap.
- Out of this item: starting fix sessions and handing them the log or the notes; what moves an item out of waiting for a person; the "stuck" state; the timer for a PR with no activity; the journal; any I/O.

## Choices this item makes where the spec is silent

Each is the plainest reading; change the item before the RED if one is wrong.

1. Two caps, one for CI and one for review, each configurable per item. The roadmap says "round caps".
2. "In a row" is literal for CI: a CI pass sets the count of CI failures back to 0. Review rounds are never reset.
3. A failure sends the item to a new state, `Fix`, which a new PR head leaves.
4. A new PR head sends the item back to `Ci` from `Review` and from `Merge`: an approval does not survive a new commit.
5. The spec says CI and review start together. The machine still asks for CI first: a review verdict that arrives while the item is in `Ci` is ignored and not kept. Results are durable facts, so the caller reports the verdict again once the item is in `Review`.
6. `Waiting` (waiting for a person) is final in this item: it ignores everything.
7. Item 001's interface stays as it is, and its 20 tests stay as controls. The new rules apply to items built with `Item::tracked`. An item built with `Item::new` keeps 001's behavior and has no SHA checks: it is the contract of 001, not what the pipeline uses. Folding the two into one constructor changes 001's locked tests and is left for a later item.

## Behavior

- A tracked item knows its PR head (a commit SHA), its caps, and two counts: CI failures in a row and review rounds.
- A tracked item ignores the facts `PrOpened`, `CiPassed` and `ReviewApproved` in every state: a result with no SHA never moves it. `Started`, `SpecReady`, `RedCommitted`, `GreenCommitted` and `Merged` work as in item 001.
- An item built with `Item::new` ignores every report in every state and never has a head.
- Reports, for a tracked item:
  - `Head(sha)`: the PR head is now this commit. In `Pr`, `Fix`, `Ci`, `Review` or `Merge`, when `sha` differs from the recorded head, the item records it and goes to `Ci`. The outcome is `Moved { from, to: Ci }`; from `Ci` that is `Moved { from: Ci, to: Ci }`. With the head it already has, or in any other state, it is ignored and nothing is recorded.
  - `Ci { sha, passed }`: counts only in `Ci` and only when `sha` is the head. Passed: the count of CI failures becomes 0 and the item goes to `Review`. Failed: the count goes up by 1; if it has reached the CI cap the item goes to `Waiting`, otherwise to `Fix`.
  - `Review { sha, approved }`: counts only in `Review` and only when `sha` is the head. Approved: the item goes to `Merge`. Not approved (a Blocking finding): the count of review rounds goes up by 1; if it has reached the review cap the item goes to `Waiting`, otherwise to `Fix`.
- A report for a SHA that is not the head changes nothing: no state, no head, no count.
- "Reached the cap" means count >= cap, so a cap of 0 behaves as a cap of 1.
- `Waiting` and `Done` ignore every fact and every report.
- A repeated report moves once: the second one finds the item in another state or with the same head, and is ignored.
- Everything is pure: no clock, no I/O, same input gives the same output.

## Frozen interface (crate `orq-core`)

Additions only. Everything item 001 froze stays as it is.

```rust
// Two new variants, after the existing ones, in this order:
pub enum State { /* Queued … Done as today, */ Fix, Waiting }

/// A git commit id: 40 or 64 hex digits. Equality ignores letter case.
pub struct Sha { /* private fields */ }

impl Sha {
    /// `None` unless `hex` is exactly 40 or exactly 64 ASCII hex digits.
    pub fn parse(hex: &str) -> Option<Sha>;
}

pub struct Caps {
    pub ci: u8,      // CI failures in a row
    pub review: u8,  // review rounds
}

pub struct Rounds {
    pub ci_failures: u8,  // in a row, 0 after a CI pass
    pub review: u8,
}

pub enum Report {
    Head(Sha),
    Ci { sha: Sha, passed: bool },
    Review { sha: Sha, approved: bool },
}

impl Item {
    pub fn tracked(lane: Lane, caps: Caps) -> Item;   // starts in State::Queued, no head, counts at 0
    pub fn report(&mut self, report: Report) -> Outcome;
    pub fn head(&self) -> Option<Sha>;
    pub fn rounds(&self) -> Rounds;
}
```

`Sha`, `Caps`, `Rounds` and `Report` derive `Debug, Clone, Copy, PartialEq, Eq`. `Outcome` is unchanged. For an item built with `Item::new`, `head()` is `None` and `rounds()` is all zeros. Tests live in a new file, `crates/orq-core/tests/item_rounds.rs`; `item_state_machine.rs` is not touched.

## Acceptance criteria (countable)

1. A tracked behavior item reaches `Done` through `Started, SpecReady, RedCommitted, GreenCommitted`, then `Head(a)`, `Ci { a, passed }`, `Review { a, approved }`, then `Merged`; a tracked mechanical item does the same without `SpecReady` and `RedCommitted`.
2. A tracked item ignores `PrOpened`, `CiPassed` and `ReviewApproved` in every state it can reach, and the expected input still moves it afterwards.
3. An item built with `Item::new` ignores every report in every state of its path; `head()` stays `None`.
4. In `Ci`, a result for a SHA other than the head is ignored, passed or failed, and counts nothing; the same result for the head then moves the item.
5. In `Review`, a verdict for the previous head does not move the item (spec criterion); the verdict for the head does.
6. With a CI cap of 2: one failure sends the item to `Fix` with `ci_failures == 1`; a new head sends it back to `Ci`.
7. With a CI cap of 2: two failures in a row, each on its own head, send the item to `Waiting` (spec criterion).
8. A CI pass between two failures resets the count: fail, new head, pass, review not approved, new head, fail ends in `Fix`, not `Waiting`.
9. With a review cap of 2: the first not-approved verdict sends the item to `Fix` with `review == 1`; the second, after a new head and a CI pass, sends it to `Waiting`.
10. The caps are independent: a CI cap of 1 stops at the first CI failure whatever the review cap; a review cap of 1 stops at the first not-approved verdict whatever the CI cap.
11. A cap of 0 behaves as a cap of 1, for CI and for review.
12. A new head in `Review` and in `Merge` sends the item to `Ci`; an approval for the old head is then ignored.
13. A new head in `Ci` keeps the item in `Ci` with outcome `Moved { from: Ci, to: Ci }`; a result for the old head is then ignored.
14. `Head` with the head the item already has is ignored in `Ci`, `Review`, `Merge` and `Fix`; `Head` in `Queued`, `Spec`, `Red`, `Green`, `Waiting` and `Done` is ignored and records no head.
15. A review verdict for the head that arrives in `Ci` is ignored and not kept: after the CI pass the item is in `Review`, and the same verdict reported again moves it.
16. A CI result for the head that arrives in `Review` is ignored, passed or failed, and counts nothing.
17. Each report applied twice moves once and counts once.
18. `Waiting` ignores all 8 facts and every kind of report, and the counts and head do not change.
19. `Sha::parse` accepts 40 and 64 hex digits; refuses 39, 41 and 63 digits, an empty string and a non-hex character; the same id in upper and lower case compares equal.
20. Two tracked items given the same inputs give the same outcomes, states, heads and counts.

Expected size: about 25 to 30 test cases, under the limit of 40.
