include!("../../shipmaster-cli/tests/fixtures/me.rs");

// Literal acceptance examples from item 019.
const TEXT_E: &str = concat!(
    me!(),
    r#" report: journal <path>
"#,
    me!(),
    r#" report: items 2, attempts 8, skipped lines 4, 9
item 901: red attempts 2, green attempts 2, fix attempts 3; "#,
    me!(),
    r#" fix rounds: ci 1, review 1
  red 1: codex (gpt-6.1-sol, effort medium); interrupted; attempt time unknown; cost unknown; tokens not reported
  red 2: codex (gpt-6.1-sol, effort medium); ok; attempt time 1m 00s; cost unknown; tokens input 100, cache_read 40, cache_write 0, output 10, reasoning 2
  green 1: claude; ok; attempt time unknown; cost $0.25; tokens input 5, cache_read 1000, cache_write 200, output 50, reasoning 7
  fix 1 (ci at bbbbbbbbbbbb): claude; failed; attempt time 2m 30s; cost $0.20; tokens input 3, cache_read 300, cache_write 30, output 20, reasoning 4
  fix 2 (ci at bbbbbbbbbbbb): claude; ok; attempt time 1m 00s; cost $0.10; tokens input 2, cache_read 200, cache_write 20, output 10, reasoning 1
  fix 3 (review at cccccccccccc): claude; open since 2026-12-06T10:30:00.000Z
  green 2: no start row; ok; attempt time unknown; cost unknown; tokens input 1, cache_read 10, cache_write 1, output 1, reasoning 0
  phase red: attempts 2 (ok 1, interrupted 1); attempt time 1m 00s for 1 of 2 attempts; cost unknown for 0 of 2 attempts; tokens codex input 100, cache_read 40, cache_write 0, output 10, reasoning 2
  phase green: attempts 2 (ok 2); attempt time unknown for 0 of 2 attempts; cost $0.25 for 1 of 2 attempts; tokens claude input 5, cache_read 1000, cache_write 200, output 50, reasoning 7; unknown input 1, cache_read 10, cache_write 1, output 1, reasoning 0
  phase fix: attempts 3 (ok 1, failed 1, open 1); attempt time 3m 30s for 2 of 2 attempts; cost $0.30 for 2 of 2 attempts; tokens claude input 5, cache_read 500, cache_write 50, output 30, reasoning 5
  ci fix round at bbbbbbbbbbbb: fix attempts 2, last fix ok, fix commit cccccccccccc
  review fix round at cccccccccccc: fix attempts 1, last fix open
  locks "#,
    me!(),
    r#" recorded: .shipcraft/locks/66a3beb6a1da.json
  total: attempts 7 (ok 4, failed 1, interrupted 1, open 1); attempt time 4m 30s for 3 of 6 attempts; cost $0.55 for 3 of 6 attempts; tokens codex input 100, cache_read 40, cache_write 0, output 10, reasoning 2; claude input 10, cache_read 1500, cache_write 250, output 80, reasoning 12; unknown input 1, cache_read 10, cache_write 1, output 1, reasoning 0
  human minutes: not measured
item 902: red attempts 0, green attempts 1, fix attempts 0; "#,
    me!(),
    r#" fix rounds: ci 0, review 0
  green 1: claude; ok; attempt time 2m 20s; cost $0.50; tokens input 4, cache_read 400, cache_write 40, output 40, reasoning 4
  phase green: attempts 1 (ok 1); attempt time 2m 20s for 1 of 1 attempts; cost $0.50 for 1 of 1 attempts; tokens claude input 4, cache_read 400, cache_write 40, output 40, reasoning 4
  locks "#,
    me!(),
    r#" recorded: none
  total: attempts 1 (ok 1); attempt time 2m 20s for 1 of 1 attempts; cost $0.50 for 1 of 1 attempts; tokens claude input 4, cache_read 400, cache_write 40, output 40, reasoning 4
  human minutes: not measured
not measured: human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row
not measured: sessions with no row: the review sessions shipcraft pr starts ("#,
    me!(),
    r#" runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums
not measured: items delivered without "#,
    me!(),
    r#" run: they have no row and are not listed, unless a person recorded them with shipmaster close
not measured: rounds outside "#,
    me!(),
    r#": a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock
not measured: a round that reached its cap: "#,
    me!(),
    r#" starts no session for it and writes no row
not measured: cost of attempts with no cost_usd: codex reports none, and "#,
    me!(),
    r#" keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill
not measured: tokens across agents, and tokens "#,
    me!(),
    r#" could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported
not measured: lead time and finished items: the journal has no row for the PR, CI, review or the waits for them, and this report does not use the time of a merged row"#
);

const TEXT_REAL_017: &str = concat!(
    me!(),
    r#" report: journal <path>
"#,
    me!(),
    r#" report: items 1, attempts 3, skipped lines none
item 017: red attempts 1, green attempts 1, fix attempts 1; "#,
    me!(),
    r#" fix rounds: ci 0, review 1
  red 1: codex (gpt-6.1-sol, effort medium); ok; attempt time 9m 22s; cost unknown; tokens input 1732101, cache_read 1653376, cache_write 0, output 19709, reasoning 2726
  green 1: claude; ok; attempt time 11m 45s; cost $7.76; tokens input 76, cache_read 6375154, cache_write 198380, output 30394, reasoning 9902
  fix 1 (review at a199a10cdcee): claude; refused; attempt time 28s; cost $0.63; tokens input 10, cache_read 327145, cache_write 65204, output 2007, reasoning 683
  phase red: attempts 1 (ok 1); attempt time 9m 22s for 1 of 1 attempts; cost unknown for 0 of 1 attempts; tokens codex input 1732101, cache_read 1653376, cache_write 0, output 19709, reasoning 2726
  phase green: attempts 1 (ok 1); attempt time 11m 45s for 1 of 1 attempts; cost $7.76 for 1 of 1 attempts; tokens claude input 76, cache_read 6375154, cache_write 198380, output 30394, reasoning 9902
  phase fix: attempts 1 (refused 1); attempt time 28s for 1 of 1 attempts; cost $0.63 for 1 of 1 attempts; tokens claude input 10, cache_read 327145, cache_write 65204, output 2007, reasoning 683
  review fix round at a199a10cdcee: fix attempts 1, last fix refused
  locks "#,
    me!(),
    r#" recorded: .shipcraft/locks/2f681901527c.json
  total: attempts 3 (ok 2, refused 1); attempt time 21m 36s for 3 of 3 attempts; cost $8.39 for 2 of 3 attempts; tokens codex input 1732101, cache_read 1653376, cache_write 0, output 19709, reasoning 2726; claude input 86, cache_read 6702299, cache_write 263584, output 32401, reasoning 10585
  human minutes: not measured
not measured: human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row
not measured: sessions with no row: the review sessions shipcraft pr starts ("#,
    me!(),
    r#" runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums
not measured: items delivered without "#,
    me!(),
    r#" run: they have no row and are not listed, unless a person recorded them with shipmaster close
not measured: rounds outside "#,
    me!(),
    r#": a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock
not measured: a round that reached its cap: "#,
    me!(),
    r#" starts no session for it and writes no row
not measured: cost of attempts with no cost_usd: codex reports none, and "#,
    me!(),
    r#" keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill
not measured: tokens across agents, and tokens "#,
    me!(),
    r#" could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported
not measured: lead time and finished items: the journal has no row for the PR, CI, review or the waits for them, and this report does not use the time of a merged row"#
);

const BLOCKS_B: &str = concat!(
    r#"item 903: red attempts 1, green attempts 0, fix attempts 0; "#,
    me!(),
    r#" fix rounds: ci 0, review 0
  red 1: codex (gpt-6.1-sol, effort medium); interrupted; attempt time unknown; cost unknown; tokens not reported
  phase red: attempts 1 (interrupted 1); attempt time unknown for 0 of 1 attempts; cost unknown for 0 of 1 attempts; tokens none reported
  locks "#,
    me!(),
    r#" recorded: none
  total: attempts 1 (interrupted 1); attempt time unknown for 0 of 1 attempts; cost unknown for 0 of 1 attempts; tokens none reported
  human minutes: not measured
item 904: red attempts 1, green attempts 0, fix attempts 0; "#,
    me!(),
    r#" fix rounds: ci 0, review 0
  red 1: codex (gpt-6.1-sol, effort medium); open since 2026-12-06T11:00:00.000Z
  phase red: attempts 1 (open 1); attempt time unknown for 0 of 0 attempts; cost unknown for 0 of 0 attempts; tokens none reported
  locks "#,
    me!(),
    r#" recorded: none
  total: attempts 1 (open 1); attempt time unknown for 0 of 0 attempts; cost unknown for 0 of 0 attempts; tokens none reported
  human minutes: not measured"#
);

const UNMEASURED: &[&str] = &[
    "human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row",
    concat!(
        "sessions with no row: the review sessions shipcraft pr starts (",
        me!(),
        " runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums"
    ),
    concat!(
        "items delivered without ",
        me!(),
        " run: they have no row and are not listed, unless a person recorded them with shipmaster close"
    ),
    concat!(
        "rounds outside ",
        me!(),
        ": a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock"
    ),
    concat!(
        "a round that reached its cap: ",
        me!(),
        " starts no session for it and writes no row"
    ),
    concat!(
        "cost of attempts with no cost_usd: codex reports none, and ",
        me!(),
        " keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill"
    ),
    concat!(
        "tokens across agents, and tokens ",
        me!(),
        " could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported"
    ),
    "lead time and finished items: the journal has no row for the PR, CI, review or the waits for them, and this report does not use the time of a merged row",
];

use AttemptResult::{Failed, Interrupted, Ok as Passed, Refused};
use FixReason::{Ci, Review};
use Phase::{Fix, Green, Red};
use shipmaster_core::*;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const F: &str = "cccccccccccccccccccccccccccccccccccccccc";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
const L2: &str = ".shipcraft/locks/607770c8f440.json";
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn t(s: &str) -> Timestamp {
    Timestamp::parse(&format!("2026-12-06T{s}Z")).unwrap()
}
fn role(codex: bool) -> Role {
    Role {
        agent: if codex { "codex" } else { "claude" }.into(),
        model: codex.then(|| "gpt-6.1-sol".into()),
        effort: codex.then(|| "medium".into()),
    }
}
fn s(item: &str, phase: Phase, n: u32, at: &str) -> AttemptStart {
    AttemptStart::new(
        AttemptKey::new(item, phase, n),
        &role(phase == Red),
        t(at),
        "none",
    )
}
fn en(item: &str, phase: Phase, n: u32, at: &str, result: AttemptResult) -> AttemptEnd {
    AttemptEnd::new(AttemptKey::new(item, phase, n), t(at), result)
}
fn session(end: AttemptEnd, tokens: Tokens, cost: Option<f64>) -> AttemptEnd {
    let mut se = SessionEnd::new(Some(0), false).with_tokens(tokens);
    if let Some(cost) = cost {
        se = se.with_cost_usd(cost);
    }
    end.with_session(&se)
}
fn e() -> JournalRead {
    use JournalRow::{End as E, Start as S};
    JournalRead::new(
        "/j/orq/journal.jsonl",
        vec![
            S(s("901", Red, 1, "10:00:00.000")),
            E(en("901", Red, 1, "10:00:59.999", Interrupted)),
            S(s("902", Green, 1, "10:01:00.000")),
            S(s("901", Red, 2, "10:05:00.000")),
            E(session(
                en("902", Green, 1, "10:03:20.000", Passed),
                Tokens::new(4, 400, 40, 40, 4),
                Some(0.5),
            )),
            E(session(
                en("901", Red, 2, "10:06:00.000", Passed),
                Tokens::new(100, 40, 0, 10, 2),
                None,
            )
            .with_red_commit(sha(R))
            .with_lock(L)),
            S(AttemptStart::new(
                AttemptKey::new("901", Green, 1),
                &role(false),
                t("10:06:00.010"),
                "c760600c8920",
            )
            .with_red_commit(sha(R))
            .with_lock(L)
            .with_guides(&[("AGENTS.md", "b063d404f141")])),
            E(session(
                en("901", Green, 1, "10:05:00.000", Passed),
                Tokens::new(5, 1000, 200, 50, 7),
                Some(0.25),
            )),
            S(s("901", Fix, 1, "10:10:00.000")
                .with_lock(L)
                .with_fix(Ci, sha(H))),
            E(session(
                en("901", Fix, 1, "10:12:30.500", Failed),
                Tokens::new(3, 300, 30, 20, 4),
                Some(0.2),
            )),
            S(s("901", Fix, 2, "10:20:00.000")
                .with_lock(L)
                .with_fix(Ci, sha(H))),
            E(session(
                en("901", Fix, 2, "10:21:00.000", Passed),
                Tokens::new(2, 200, 20, 10, 1),
                Some(0.1),
            )
            .with_fix_commit(sha(F))),
            S(s("901", Fix, 3, "10:30:00.000")
                .with_lock(L)
                .with_fix(Review, sha(F))),
            E(session(
                en("901", Green, 2, "10:40:00.000", Passed),
                Tokens::new(1, 10, 1, 1, 0),
                None,
            )),
            E(session(
                en("901", Red, 2, "10:07:00.000", Failed),
                Tokens::new(9, 9, 9, 9, 9),
                Some(9.0),
            )),
        ],
        vec![4, 9],
    )
}
fn b() -> JournalRead {
    JournalRead::new(
        "/j/orq/journal.jsonl",
        vec![
            JournalRow::Start(s("903", Red, 1, "11:00:00.000")),
            JournalRow::End(en("903", Red, 1, "11:00:30.000", Interrupted)),
            JournalRow::Start(s("904", Red, 1, "11:00:00.000")),
        ],
        vec![],
    )
}
fn suffix() -> String {
    UNMEASURED
        .iter()
        .map(|s| format!("not measured: {s}"))
        .collect::<Vec<_>>()
        .join("\n")
}
fn near(actual: Option<f64>, expected: f64) {
    assert!(
        (actual.unwrap() - expected).abs() < 1e-9,
        "{actual:?} != {expected}"
    );
}

#[test] // 1: literal duration boundaries and the measurement limits.
fn duration_and_not_measured_contract() {
    assert_eq!(NOT_MEASURED, UNMEASURED);
    for (ms, want) in [
        (0, "0s"),
        (999, "0s"),
        (59999, "59s"),
        (60000, "1m 00s"),
        (61000, "1m 01s"),
        (3599999, "59m 59s"),
        (3600000, "1h 00m 00s"),
        (90061000, "25h 01m 01s"),
    ] {
        assert_eq!(duration_text(ms), want, "{ms}");
    }
}
#[test] // 2: matching, duplicate first-wins, missing starts, clock rollback and interruption.
fn definitions_preserve_rows_and_first_seen_attempts() {
    let read = e();
    let n = Numbers::of(&read, None);
    assert_eq!(n.path(), read.path());
    assert_eq!(n.skipped(), [4, 9]);
    assert_eq!(
        n.notices(),
        [
            concat!(
                me!(),
                ": journal: skipped line 4 of /j/orq/journal.jsonl: not a row ",
                me!(),
                " reads"
            ),
            concat!(
                me!(),
                ": journal: skipped line 9 of /j/orq/journal.jsonl: not a row ",
                me!(),
                " reads"
            )
        ]
    );
    assert_eq!(
        n.items().iter().map(ItemNumbers::item).collect::<Vec<_>>(),
        ["901", "902"]
    );
    let a = n.items()[0].attempts();
    assert_eq!(
        a.iter()
            .map(|a| (a.key().phase(), a.key().attempt()))
            .collect::<Vec<_>>(),
        [
            (Red, 1),
            (Red, 2),
            (Green, 1),
            (Fix, 1),
            (Fix, 2),
            (Fix, 3),
            (Green, 2)
        ]
    );
    assert!(a.iter().all(|a| a.key().item() == "901"));
    assert_eq!(a[0].start().unwrap().role(), &role(true));
    assert_eq!(a[0].end().unwrap().result(), Interrupted);
    assert_eq!(
        (
            a[0].wall_ms(),
            a[0].tokens(),
            a[0].end().unwrap().cost_usd()
        ),
        (None, None, None)
    );
    let JournalRow::End(expected) = &read.rows()[5] else {
        panic!("end fixture")
    };
    assert_eq!(a[1].end(), Some(expected));
    assert_eq!(a[1].end().unwrap().at(), t("10:06:00.000"));
    assert_eq!(
        (
            a[1].wall_ms(),
            a[1].tokens(),
            a[1].end().unwrap().cost_usd()
        ),
        (Some(60000), Some(Tokens::new(100, 40, 0, 10, 2)), None)
    );
    assert_eq!(a[2].start().unwrap().pack(), "c760600c8920");
    assert_eq!(
        a[2].start().unwrap().guides(),
        Some(&[("AGENTS.md".into(), "b063d404f141".into())][..])
    );
    assert_eq!(
        (a[2].wall_ms(), a[2].end().unwrap().cost_usd()),
        (None, Some(0.25))
    );
    assert_eq!(a[3].start().unwrap().fix(), Some((Ci, sha(H))));
    assert_eq!(
        (a[3].end().unwrap().result(), a[3].wall_ms()),
        (Failed, Some(150500))
    );
    assert_eq!(
        (a[4].end().unwrap().fix_commit(), a[4].wall_ms()),
        (Some(sha(F)), Some(60000))
    );
    assert_eq!(a[5].start().unwrap().at(), t("10:30:00.000"));
    assert_eq!(
        (a[5].end(), a[5].wall_ms(), a[5].tokens()),
        (None, None, None)
    );
    assert_eq!(a[6].start(), None);
    assert_eq!(a[6].end().unwrap().result(), Passed);
    assert_eq!(
        (a[6].wall_ms(), a[6].tokens()),
        (None, Some(Tokens::new(1, 10, 1, 1, 0)))
    );
}
#[test] // 2 boundary O: file order, canonical phase order, row-order locks and zero duration.
fn file_order_is_not_timestamp_key_or_phase_order() {
    use JournalRow::{End as E, Start as S};
    let read = JournalRead::new(
        "/o/orq/journal.jsonl",
        vec![
            S(s("911", Red, 2, "10:30:00.000")),
            E(session(
                en("911", Red, 2, "10:30:00.000", Passed),
                Tokens::new(1, 1, 1, 1, 1),
                None,
            )
            .with_lock(L2)),
            S(s("910", Green, 1, "09:00:00.000")),
            S(s("911", Fix, 1, "10:50:00.000").with_fix(Ci, sha(H))),
            S(s("911", Red, 1, "10:00:00.000").with_lock(L)),
            S(s("911", Green, 1, "10:45:00.000").with_lock(L)),
        ],
        vec![],
    );
    let n = Numbers::of(&read, None);
    assert_eq!(
        n.items().iter().map(ItemNumbers::item).collect::<Vec<_>>(),
        ["911", "910"]
    );
    let i = &n.items()[0];
    assert_eq!(
        i.attempts()
            .iter()
            .map(|a| (a.key().phase(), a.key().attempt()))
            .collect::<Vec<_>>(),
        [(Red, 2), (Fix, 1), (Red, 1), (Green, 1)]
    );
    assert_eq!(
        i.phases().iter().map(|p| p.0).collect::<Vec<_>>(),
        [Red, Green, Fix]
    );
    assert_eq!(i.locks(), [L2, L]);
    assert_eq!(i.attempts()[0].wall_ms(), Some(0));
    assert_eq!(n.items()[1].attempts().len(), 1);
    assert_eq!(
        n.items()[1].attempts()[0].key(),
        &AttemptKey::new("910", Green, 1)
    );
    assert_eq!(n.items()[1].attempts()[0].end(), None);
}
fn counts(s: &Sums, want: [u32; 5]) {
    for (r, n) in [
        Passed,
        AttemptResult::WrongTest,
        Refused,
        Failed,
        Interrupted,
    ]
    .into_iter()
    .zip(want)
    {
        assert_eq!(s.count(r), n, "{r:?}");
    }
}
fn round(r: &FixRound, want: (FixReason, Sha, u32, Option<AttemptResult>, Option<Sha>)) {
    assert_eq!(
        (r.reason(), r.head(), r.attempts(), r.last(), r.fix_commit()),
        want
    );
}
#[test] // 3: phase sums, agent sums, totals, rounds and locks.
fn sums_keep_unknowns_and_agents_separate_and_count_fix_rounds() {
    let n = Numbers::of(&e(), None);
    assert_eq!(n.items().len(), 2);
    let i = &n.items()[0];
    assert_eq!(
        i.phases().iter().map(|p| p.0).collect::<Vec<_>>(),
        [Red, Green, Fix]
    );
    let red = &i.phases()[0].1;
    assert_eq!(
        (
            red.attempts(),
            red.open(),
            red.closed(),
            red.timed(),
            red.wall_ms(),
            red.cost_known(),
            red.cost_usd()
        ),
        (2, 0, 2, 1, Some(60000), 0, None)
    );
    counts(red, [1, 0, 0, 0, 1]);
    assert_eq!(
        red.tokens(),
        [(Some("codex".into()), Tokens::new(100, 40, 0, 10, 2))]
    );
    let green = &i.phases()[1].1;
    assert_eq!(
        (
            green.attempts(),
            green.open(),
            green.closed(),
            green.timed(),
            green.wall_ms(),
            green.cost_known(),
            green.cost_usd()
        ),
        (2, 0, 2, 0, None, 1, Some(0.25))
    );
    counts(green, [2, 0, 0, 0, 0]);
    assert_eq!(
        green.tokens(),
        [
            (Some("claude".into()), Tokens::new(5, 1000, 200, 50, 7)),
            (None, Tokens::new(1, 10, 1, 1, 0))
        ]
    );
    let fix = &i.phases()[2].1;
    assert_eq!(
        (
            fix.attempts(),
            fix.open(),
            fix.closed(),
            fix.timed(),
            fix.wall_ms(),
            fix.cost_known()
        ),
        (3, 1, 2, 2, Some(210500), 2)
    );
    counts(fix, [1, 0, 0, 1, 0]);
    near(fix.cost_usd(), 0.3);
    assert_eq!(
        fix.tokens(),
        [(Some("claude".into()), Tokens::new(5, 500, 50, 30, 5))]
    );
    let total = i.total();
    assert_eq!(
        (
            total.attempts(),
            total.open(),
            total.closed(),
            total.timed(),
            total.wall_ms(),
            total.cost_known()
        ),
        (7, 1, 6, 3, Some(270500), 3)
    );
    counts(total, [4, 0, 0, 1, 1]);
    near(total.cost_usd(), 0.55);
    assert_eq!(
        total.tokens(),
        [
            (Some("codex".into()), Tokens::new(100, 40, 0, 10, 2)),
            (Some("claude".into()), Tokens::new(10, 1500, 250, 80, 12)),
            (None, Tokens::new(1, 10, 1, 1, 0))
        ]
    );
    assert_eq!(i.rounds().len(), 2);
    round(&i.rounds()[0], (Ci, sha(H), 2, Some(Passed), Some(sha(F))));
    round(&i.rounds()[1], (Review, sha(F), 1, None, None));
    assert_eq!((i.ci_fix_rounds(), i.review_fix_rounds()), (1, 1));
    assert_eq!(i.locks(), [L]);
    let j = &n.items()[1];
    assert_eq!(j.phases().iter().map(|p| p.0).collect::<Vec<_>>(), [Green]);
    assert!(j.rounds().is_empty());
    assert!(j.locks().is_empty());
    assert_eq!(j.total().cost_usd(), Some(0.5));
}
#[test] // 3 boundary RR and B: pair grouping, non-adjacent repeats, all unknown.
fn rounds_group_by_both_reason_and_head_and_unknown_sums_stay_unknown() {
    let mut rows = vec![];
    for (n, at, end, reason, head, result) in [
        (1, "11:00:00.000", "11:01:00.000", Ci, H, Failed),
        (2, "11:10:00.000", "11:11:00.000", Review, H, Refused),
        (3, "11:20:00.000", "11:21:00.000", Ci, H, Passed),
    ] {
        rows.push(JournalRow::Start(
            s("905", Fix, n, at).with_fix(reason, sha(head)),
        ));
        let mut end = session(
            en("905", Fix, n, end, result),
            Tokens::new(1, 1, 1, 1, 1),
            Some(0.1),
        );
        if n == 3 {
            end = end.with_fix_commit(sha(F));
        }
        rows.push(JournalRow::End(end));
    }
    rows.push(JournalRow::Start(
        s("905", Fix, 4, "11:30:00.000").with_fix(Ci, sha(F)),
    ));
    let n = Numbers::of(
        &JournalRead::new("/r/orq/journal.jsonl", rows, vec![]),
        None,
    );
    assert_eq!(n.items().len(), 1);
    let i = &n.items()[0];
    assert_eq!(i.rounds().len(), 3);
    round(&i.rounds()[0], (Ci, sha(H), 2, Some(Passed), Some(sha(F))));
    round(&i.rounds()[1], (Review, sha(H), 1, Some(Refused), None));
    round(&i.rounds()[2], (Ci, sha(F), 1, None, None));
    assert_eq!((i.ci_fix_rounds(), i.review_fix_rounds()), (2, 1));
    let n = Numbers::of(&b(), None);
    assert_eq!(n.items().len(), 2);
    for (i, closed) in n.items().iter().zip([1, 0]) {
        assert!(i.total().tokens().is_empty());
        assert_eq!(
            (
                i.total().wall_ms(),
                i.total().cost_usd(),
                i.total().closed()
            ),
            (None, None, closed)
        );
    }
}
#[test] // 4
fn text_matches_the_complete_edge_example() {
    assert_eq!(
        Numbers::of(&e(), None).to_string(),
        TEXT_E.replace("<path>", "/j/orq/journal.jsonl")
    );
}
#[test] // 5: exact filter, prefix mismatch, and the empty journal.
fn filtering_keeps_notices_and_empty_journal_keeps_limits() {
    let n = Numbers::of(&e(), Some("902"));
    assert_eq!(
        n.items().iter().map(ItemNumbers::item).collect::<Vec<_>>(),
        ["902"]
    );
    let block = TEXT_E
        .split("item 902:")
        .nth(1)
        .unwrap()
        .split("\nnot measured:")
        .next()
        .unwrap();
    assert_eq!(
        n.to_string(),
        format!(
            "{me} report: journal /j/orq/journal.jsonl\n{me} report: items 1, attempts 1, skipped lines 4, 9\nitem 902:{block}\n{}",
            suffix(),
            me = me!()
        )
    );
    let missing = Numbers::of(&e(), Some("90"));
    assert!(missing.items().is_empty());
    assert_eq!(missing.skipped(), [4, 9]);
    let empty = Numbers::of(
        &JournalRead::new("/j/orq/journal.jsonl", vec![], vec![]),
        None,
    );
    assert_eq!(
        empty.to_string(),
        format!(
            "{me} report: journal /j/orq/journal.jsonl\n{me} report: items 0, attempts 0, skipped lines none\n{}",
            suffix(),
            me = me!()
        )
    );
}
#[test] // 5 boundary B
fn interrupted_and_open_only_text_reports_unknown_not_zero() {
    assert_eq!(
        Numbers::of(&b(), None).to_string(),
        format!(
            "{me} report: journal /j/orq/journal.jsonl\n{me} report: items 2, attempts 2, skipped lines none\n{BLOCKS_B}\n{}",
            suffix(),
            me = me!()
        )
    );
}
#[test] // 5 boundary X
fn text_and_notices_drop_terminal_control_characters() {
    let item = "9\u{1b}[0m01";
    let role = Role {
        agent: "cl\u{7}aude".into(),
        model: Some("m\nx".into()),
        effort: Some("e\u{1b}f".into()),
    };
    let read = JournalRead::new(
        "/j/o\u{7}rq/journal.jsonl",
        vec![
            JournalRow::Start(
                AttemptStart::new(
                    AttemptKey::new(item, Green, 1),
                    &role,
                    t("10:00:00.000"),
                    "none",
                )
                .with_lock(".shipcraft/locks/a\u{1b}b.json"),
            ),
            JournalRow::End(session(
                en(item, Green, 1, "10:01:00.000", Passed),
                Tokens::new(1, 1, 1, 1, 1),
                Some(0.1),
            )),
        ],
        vec![3],
    );
    let n = Numbers::of(&read, None);
    let text = n.to_string();
    assert_eq!(
        text.lines().next(),
        Some(concat!(me!(), " report: journal /j/orq/journal.jsonl"))
    );
    assert!(text.lines().any(|s| s.starts_with("item 9[0m01: ")));
    assert!(
        text.lines()
            .any(|s| s.starts_with("  green 1: claude (mx, effort ef); ok; "))
    );
    assert!(
        text.lines()
            .any(|s| s == concat!("  locks ", me!(), " recorded: .shipcraft/locks/ab.json"))
    );
    assert!(text.chars().all(|c| !c.is_control() || c == '\n'));
    assert_eq!(
        n.notices(),
        [concat!(
            me!(),
            ": journal: skipped line 3 of /j/orq/journal.jsonl: not a row ",
            me!(),
            " reads"
        )]
    );
}

#[test] // 5 boundary REAL: builder values from the eight frozen journal rows.
fn real_rows_text_matches_recorded_pilot_numbers() {
    let rows = vec![
        JournalRow::Start(AttemptStart::new(
            AttemptKey::new("014", Phase::Green, 1),
            &role(false),
            Timestamp::parse("2026-12-06T18:15:54.100Z").unwrap(),
            "none",
        )),
        JournalRow::End(session(
            AttemptEnd::new(
                AttemptKey::new("014", Phase::Green, 1),
                Timestamp::parse("2026-12-06T18:16:51.436Z").unwrap(),
                Passed,
            ),
            Tokens::new(20, 699124, 62486, 2967, 208),
            Some(0.6991328000000001),
        )),
        JournalRow::Start(AttemptStart::new(
            AttemptKey::new("017", Phase::Red, 1),
            &role(true),
            Timestamp::parse("2026-12-06T22:42:00.108Z").unwrap(),
            "none",
        )),
        JournalRow::End(
            session(
                AttemptEnd::new(
                    AttemptKey::new("017", Phase::Red, 1),
                    Timestamp::parse("2026-12-06T22:51:23.044Z").unwrap(),
                    Passed,
                ),
                Tokens::new(1732101, 1653376, 0, 19709, 2726),
                None,
            )
            .with_lock(".shipcraft/locks/2f681901527c.json")
            .with_red_commit(sha("ce03de7b3bffef10564d91215d95390cd5c7e5e7")),
        ),
        JournalRow::Start(
            AttemptStart::new(
                AttemptKey::new("017", Phase::Green, 1),
                &role(false),
                Timestamp::parse("2026-12-06T22:51:23.057Z").unwrap(),
                "none",
            )
            .with_lock(".shipcraft/locks/2f681901527c.json")
            .with_red_commit(sha("ce03de7b3bffef10564d91215d95390cd5c7e5e7")),
        ),
        JournalRow::End(session(
            AttemptEnd::new(
                AttemptKey::new("017", Phase::Green, 1),
                Timestamp::parse("2026-12-06T23:03:08.703Z").unwrap(),
                Passed,
            ),
            Tokens::new(76, 6375154, 198380, 30394, 9902),
            Some(7.761747800000001),
        )),
        JournalRow::Start(
            AttemptStart::new(
                AttemptKey::new("017", Phase::Fix, 1),
                &role(false),
                Timestamp::parse("2026-12-06T23:14:40.843Z").unwrap(),
                "none",
            )
            .with_fix(Review, sha("a199a10cdcee5352026da164c6f101b884e60d5f"))
            .with_lock(".shipcraft/locks/2f681901527c.json"),
        ),
        JournalRow::End(session(
            AttemptEnd::new(
                AttemptKey::new("017", Phase::Fix, 1),
                Timestamp::parse("2026-12-06T23:15:09.231Z").unwrap(),
                Refused,
            ),
            Tokens::new(10, 327145, 65204, 2007, 683),
            Some(0.6272409999999999),
        )),
    ];
    let n = Numbers::of(
        &JournalRead::new("/r/orq/journal.jsonl", rows, vec![]),
        Some("017"),
    );
    assert_eq!(
        n.to_string(),
        TEXT_REAL_017.replace("<path>", "/r/orq/journal.jsonl")
    );
}

type Calls = Rc<RefCell<Vec<String>>>;
struct Dirs {
    calls: Calls,
    error: Option<ToolError>,
}
impl VcsDirs for Dirs {
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        self.calls.borrow_mut().push("common_dir".into());
        match &self.error {
            Some(e) => Err(e.clone()),
            None => Ok("/w/.git".into()),
        }
    }
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        self.calls.borrow_mut().push("git_dir".into());
        Ok("/w/.git".into())
    }
}
struct Reader {
    calls: Calls,
    result: Result<Option<JournalRead>, ToolError>,
}
impl JournalReader for Reader {
    fn read(&self, dir: &Path) -> Result<Option<JournalRead>, ToolError> {
        self.calls
            .borrow_mut()
            .push(format!("read({})", dir.display()));
        self.result.clone()
    }
}
fn ports(
    error: Option<ToolError>,
    result: Result<Option<JournalRead>, ToolError>,
) -> (Dirs, Reader, Calls) {
    let calls = Rc::new(RefCell::new(vec![]));
    (
        Dirs {
            calls: calls.clone(),
            error,
        },
        Reader {
            calls: calls.clone(),
            result,
        },
        calls,
    )
}
#[test] // 6a: only common_dir then the read-only port; exact and unfiltered results.
fn journal_numbers_reads_common_dir_and_passes_the_exact_filter() {
    for filter in [None, Some("901")] {
        let read = e();
        let (d, r, calls) = ports(None, Ok(Some(read.clone())));
        assert_eq!(
            journal_numbers("/w", filter, &d, &r),
            Ok(Numbers::of(&read, filter))
        );
        assert_eq!(*calls.borrow(), ["common_dir", "read(/w/.git)"]);
    }
}
#[test] // 6b: exact refusals and no reader call after git failure.
fn journal_numbers_refusals_are_three_lines_and_stop_at_the_failed_port() {
    let detail = "/w is not the top folder of a git checkout: fatal: not a git repository (or any of the parent directories): .git";
    let newer = concat!(
        "line 1 of /w/.git/orq/journal.jsonl was written by a newer ",
        me!(),
        " (v 2)"
    );
    let cases = [
        (Some(ToolError::Failed { what:"git rev-parse".into(),detail:detail.into() }),Ok(Some(e())),format!("{me} refused: git rev-parse failed\nWhy: {detail}\nNext: give {me} report the top folder of a git checkout, then run it again", me = me!())),
        (Some(ToolError::Missing { program:"git".into() }),Ok(Some(e())),concat!(me!(), " refused: git is not installed or not on PATH\nWhy: ", me!(), " report finds the journal through git\nNext: install git or put it on PATH, then run ", me!(), " report again").into()),
        (None,Ok(None),concat!(me!(), " refused: no attempt journal at /w/.git/orq/journal.jsonl\nWhy: ", me!(), " run writes the journal when it starts an item in this repository, and no ", me!(), " run has started one here\nNext: start an item with ", me!(), " run, then run ", me!(), " report /w again").into()),
        (None,Err(ToolError::Failed { what:"journal".into(),detail:newer.into() }),format!("{me} refused: the attempt journal cannot be read\nWhy: {newer}\nNext: run the {me} that wrote it, or fix what the Why line names, then run {me} report again", me = me!())),
    ];
    for (error, result, want) in cases {
        let git_failed = error.is_some();
        let (d, r, calls) = ports(error, result);
        assert_eq!(
            journal_numbers("/w", None, &d, &r).unwrap_err().to_string(),
            want
        );
        let want = if git_failed {
            vec!["common_dir"]
        } else {
            vec!["common_dir", "read(/w/.git)"]
        };
        assert_eq!(*calls.borrow(), want);
    }
}
#[test] // 6c: exact item ids, cleaned errors, empty read with/without filter.
fn journal_numbers_unknown_item_and_empty_journal_boundaries() {
    for id in ["17", "1\u{1b}7"] {
        let (d, r, _) = ports(None, Ok(Some(e())));
        assert_eq!(
            journal_numbers("/w", Some(id), &d, &r)
                .unwrap_err()
                .to_string(),
            concat!(
                me!(),
                " refused: no attempt of item 17 in /j/orq/journal.jsonl\nWhy: the journal holds attempts of items 901, 902\nNext: give an item id as the journal writes it, or start that item with ",
                me!(),
                " run"
            )
        );
    }
    let read = JournalRead::new("/j/orq/journal.jsonl", vec![], vec![]);
    let (d, r, _) = ports(None, Ok(Some(read.clone())));
    assert_eq!(
        journal_numbers("/w", Some("901"), &d, &r)
            .unwrap_err()
            .to_string(),
        concat!(
            me!(),
            " refused: no attempt of item 901 in /j/orq/journal.jsonl\nWhy: the journal holds no attempt\nNext: give an item id as the journal writes it, or start that item with ",
            me!(),
            " run"
        )
    );
    assert_eq!(
        journal_numbers("/w", None, &d, &r),
        Ok(Numbers::of(&read, None))
    );
}

#[test] // Definition boundaries: a zero known cost, duplicate starts and saturating token sums.
fn first_start_wins_and_each_token_count_saturates() {
    let first = s("906", Green, 1, "10:00:00.000");
    let other_role = Role {
        agent: "other".into(),
        model: None,
        effort: None,
    };
    let duplicate = AttemptStart::new(first.key().clone(), &other_role, t("11:00:00.000"), "other");
    let maximum = Tokens::new(u64::MAX, u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    let read = JournalRead::new(
        "/j/orq/journal.jsonl",
        vec![
            JournalRow::Start(first.clone()),
            JournalRow::Start(duplicate),
            JournalRow::End(session(
                en("906", Green, 1, "10:01:00.000", AttemptResult::WrongTest),
                maximum,
                Some(0.0),
            )),
            JournalRow::Start(s("906", Green, 2, "10:02:00.000")),
            JournalRow::End(session(
                en("906", Green, 2, "10:03:00.000", Passed),
                Tokens::new(1, 2, 3, 4, 5),
                None,
            )),
        ],
        vec![],
    );
    let n = Numbers::of(&read, None);
    assert_eq!(n.items().len(), 1);
    let i = &n.items()[0];
    assert_eq!(i.attempts().len(), 2);
    assert_eq!(i.attempts()[0].start(), Some(&first));
    assert_eq!(i.attempts()[0].wall_ms(), Some(60000));
    assert_eq!(i.total().tokens(), [(Some("claude".into()), maximum)]);
    assert_eq!(
        (i.total().cost_known(), i.total().cost_usd()),
        (1, Some(0.0))
    );
    counts(i.total(), [1, 1, 0, 0, 0]);
}
