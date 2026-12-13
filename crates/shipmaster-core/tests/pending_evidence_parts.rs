//! Item 066: pure evidence parsers, acceptance criteria 1–3.
use shipmaster_core::{pending_log_facts, pending_open_decisions};
const S: &str = "68d2538787714139583150e290eeaac5d4742506";
const START: &str = "orq queue: starting /bin/orq run /p 901 --worktree --queue=/q.toml\n";
#[test]
fn open_decisions_start_at_the_section_and_end_at_a_blank_or_other_line() {
    let decisions = pending_open_decisions(
        "# Item 9: t\n\n- (z) before the section.\nOpen decisions for Victor, raised in the PR (each can be reversed):\n- (a) keep the first way.  \n- (b) take the second way\n   - with a sub-point.\r\n- (c3) third.\n\n- (d) after the blank line.\nOpen decisions for Victor:\n- (e) a second section.\n",
    );
    assert_eq!(
        decisions
            .iter()
            .map(|d| (d.label(), d.text()))
            .collect::<Vec<_>>(),
        [
            ("a", "keep the first way."),
            ("b", "take the second way\n   - with a sub-point."),
            ("c3", "third.")
        ]
    );
    let decisions = pending_open_decisions(
        "Open decisions for Victor:\n- (a) one.\n- (b), (c) and (g) moved.\n- (d) after.\n",
    );
    assert_eq!(
        decisions
            .iter()
            .map(|d| (d.label(), d.text()))
            .collect::<Vec<_>>(),
        [("a", "one.")]
    );
    for text in [
        "Open decisions for Victor:\n- (abcd) four letters.\n- (e) after.\n",
        "Open decisions for Victor:\n- (a)no space.\n",
        "no section\n- (a) x.\n",
    ] {
        assert!(pending_open_decisions(text).is_empty(), "{text:?}");
    }
}
#[test]
fn log_facts_read_the_last_runs_last_pr_and_whole_last_refusal() {
    let l1 = format!(
        "{START}orq: pr #7 https://x/pull/7 at {S}\nshipcraft refused: old\nWhy: old why\nNext: old next\norq queue: pid 11 ended with exit 1\n{START}orq: pr #8 https://x/pull/8 at {S}\norq: pr #x9 https://x/pull/9 at {S}\norq: a progress line\norq refused: CI failed (round 2 of 2)\nWhy: w\nNext: n\norq: red refused: not one\norq: shipcraft pr refused:\norq: > shipcraft refused: PR #8 is not ready\norq: > Why: w2\norq: > Next: n2\norq queue: pid 12 ended with exit 1\n"
    );
    let facts = pending_log_facts(&l1);
    assert_eq!(facts.pr(), Some((8, "https://x/pull/8")));
    assert_eq!(
        facts.refusal().unwrap(),
        ["orq refused: CI failed (round 2 of 2)", "Why: w", "Next: n"]
    );
    assert!(!facts.merge_wait());
    let facts = pending_log_facts(&format!(
        "{l1}{START}orq refused: first\nWhy: a\nNext: b\nshipcraft refused: half\nWhy: only why\n"
    ));
    assert_eq!(facts.pr(), None);
    assert_eq!(facts.refusal(), None);
    let facts = pending_log_facts(&format!(
        "orq: pr #5 https://x/pull/5 at {S}\r\nshipcraft refused: the lock is open\ndetail line\nWhy: b\nmore why\nNext: c\nafter\n"
    ));
    assert_eq!(facts.pr(), Some((5, "https://x/pull/5")));
    assert_eq!(
        facts.refusal().unwrap(),
        [
            "shipcraft refused: the lock is open",
            "detail line",
            "Why: b",
            "more why",
            "Next: c"
        ]
    );
}
#[test]
fn merge_wait_holds_until_a_merge_refusal_or_end_line() {
    let w = format!(
        "{START}orq: pr #80 https://x/pull/80 at {S}\norq: waiting for your merge of PR #80 (shipcraft merge 80, or the button on https://x/pull/80); orq never merges\norq: gh pr view failed: exit 1: check your internet connection; reading again in 30 s\n"
    );
    let facts = pending_log_facts(&w);
    assert!(facts.merge_wait());
    assert_eq!(facts.pr(), Some((80, "https://x/pull/80")));
    assert_eq!(facts.refusal(), None);
    for suffix in [
        format!("orq: merged {S}\n"),
        "orq queue: pid 13 ended with exit 0\n".into(),
        format!("{START}orq: red started: codex\n"),
    ] {
        assert!(
            !pending_log_facts(&format!("{w}{suffix}")).merge_wait(),
            "{suffix}"
        );
    }
    let refusal = format!("orq refused: PR #80 has a new head {S} while orq waited");
    let facts = pending_log_facts(&format!(
        "{w}orq: worktree /w kept for item/901-w\n{refusal}\nWhy: w\nNext: n\n"
    ));
    assert!(!facts.merge_wait());
    assert_eq!(
        facts.refusal().unwrap(),
        [refusal, "Why: w".into(), "Next: n".into()]
    );
}
