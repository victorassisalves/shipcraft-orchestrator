include!("../../shipmaster-cli/tests/fixtures/me.rs");

use AttemptResult::{Failed, Interrupted, Ok as EndOk, Refused, WrongTest};
use JournalRow::{End as E, Start as S};
use Phase::*;
use shipmaster_core::*;

const T0: u64 = 1_796_000_000;
fn m(x: u64) -> Timestamp {
    Timestamp::from_unix_millis((T0 + x * 60) * 1000)
}
fn role() -> Role {
    Role {
        agent: "claude".into(),
        model: None,
        effort: None,
    }
}
fn s(item: &str, phase: Phase, n: u32, x: u64) -> AttemptStart {
    AttemptStart::new(AttemptKey::new(item, phase, n), &role(), m(x), "none")
}
fn e(item: &str, phase: Phase, n: u32, x: u64, result: AttemptResult) -> AttemptEnd {
    AttemptEnd::new(AttemptKey::new(item, phase, n), m(x), result)
}
fn lock(id: &str) -> String {
    format!(".shipcraft/locks/{id}.json")
}
/// A merged lock line: merged at minute `x`, with `w` minutes of waiting when given.
fn merged(id: &str, x: u64, w: Option<u64>) -> LockDelivery {
    let d = LockDelivery::new(id, "feature", "merged").with_merge_at(T0 + x * 60);
    match w {
        Some(w) => d.with_waiting(w * 60),
        None => d,
    }
}
fn numbers(
    rows: Vec<JournalRow>,
    locks: Vec<LockDelivery>,
    prs: Vec<PrDelivery>,
    f: Option<&str>,
) -> Numbers {
    Numbers::of(&JournalRead::new("/j", rows, vec![]), f)
        .with_delivery(Ok(Some(DeliveryRead::new(locks, prs, vec![]))))
}
fn lines(text: &str, prefix: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.starts_with(prefix))
        .map(str::to_owned)
        .collect()
}
const A: &str = "aaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbb";
const C: &str = "cccccccccccc";
const D: &str = "dddddddddddd";
fn w() -> Vec<JournalRow> {
    vec![
        S(s("a", Red, 1, 0)),
        E(e("a", Red, 1, 2, Refused)),
        S(s("a", Red, 2, 10)),
        E(e("a", Red, 2, 14, EndOk).with_lock(&lock(A))),
        S(s("a", Green, 1, 15).with_lock(&lock(A))),
        E(e("a", Green, 1, 20, EndOk)),
        S(s("b", Red, 1, 0)),
        E(e("b", Red, 1, 5, EndOk).with_lock(&lock(B))),
        S(s("b", Green, 1, 5).with_lock(&lock(B))),
        E(e("b", Green, 1, 8, WrongTest)),
        S(s("b", Red, 2, 8).with_repair(None)),
        E(e("b", Red, 2, 9, EndOk)),
        S(s("b", Green, 2, 9).with_lock(&lock(B))),
        E(e("b", Green, 2, 12, Failed)),
        S(s("c", Draft, 1, 0)),
        E(e("c", Draft, 1, 1, EndOk)),
        S(s("c", Red, 1, 0)),
        E(e("c", Red, 1, 4, EndOk).with_lock(&lock(C))),
        S(s("c", Green, 1, 4)),
        E(e("c", Green, 1, 8, EndOk)),
        S(s("c", Fix, 1, 9)),
        E(e("c", Fix, 1, 10, Refused)),
        S(s("d", Red, 1, 0)),
        E(e("d", Red, 1, 3, EndOk).with_lock(&lock(D))),
        S(s("d", Green, 1, 3)),
        E(e("d", Green, 1, 6, EndOk)),
        S(s("e", Draft, 1, 0)),
        E(e("e", Draft, 1, 1, Failed)),
        S(s("e", Red, 1, 0)),
        E(e("e", Red, 1, 2, Interrupted)),
        S(s("e", Red, 2, 3)),
        E(e("e", Red, 2, 4, EndOk)),
    ]
}
fn wl() -> Vec<LockDelivery> {
    vec![
        merged(A, 40, Some(5)),
        merged(B, 30, Some(10)).with_redos(2),
        LockDelivery::new(C, "feature", "closed").with_merge_at(T0 + 50 * 60),
        merged(D, 20, None),
    ]
}
fn n() -> Numbers {
    numbers(w(), wl(), vec![], None)
}
fn stop(phase: Phase, attempt: u32, result: AttemptResult) -> OutsideWaitStart {
    OutsideWaitStart::Stop {
        phase,
        attempt,
        result,
    }
}
fn merge(id: &str) -> OutsideWaitStart {
    OutsideWaitStart::Merge { lock: id.into() }
}
fn wait(
    got: &OutsideWait,
    start: OutsideWaitStart,
    from: u64,
    until: Option<u64>,
    end: OutsideWaitEnd,
    ms: Option<u64>,
) {
    assert_eq!(got.start(), &start);
    assert_eq!(got.start().kind(), start.kind());
    assert_eq!(got.from(), m(from));
    assert_eq!(got.until(), until.map(m));
    assert_eq!(got.end(), end);
    assert_eq!(got.ms(), ms);
}
fn counts(got: &OutsideWaits, item: &str, ms: u64, want: [u32; 7]) {
    assert_eq!(got.item(), item);
    assert_eq!(got.waited_ms(), ms);
    assert_eq!(
        [
            got.open(),
            got.merges(),
            got.merge_waits_unknown(),
            got.reruns(),
            got.hand_repairs(),
            got.sessions(),
            got.repairs()
        ],
        want
    );
}
fn median(all: &[Option<OutsideWaits>], ms: Option<u64>, want: [u32; 3]) {
    let got = outside_median(all);
    assert_eq!(got.median_ms(), ms);
    assert_eq!([got.items(), got.open_items(), got.unknown_items()], want);
}
#[test] // AC 1: ordinary waits and the exclusions/counters around them.
fn waits_union_actions_and_sessions() {
    let all = n().outside_waits();
    assert_eq!(all.len(), 5);
    let a = all[0].as_ref().expect("a has a rerun and merge wait");
    counts(a, "a", 780000, [0, 1, 0, 1, 0, 3, 0]);
    assert_eq!(a.waits().len(), 2);
    wait(
        &a.waits()[0],
        stop(Red, 1, Refused),
        2,
        Some(10),
        OutsideWaitEnd::Rerun,
        Some(480000),
    );
    wait(
        &a.waits()[1],
        merge(A),
        35,
        Some(40),
        OutsideWaitEnd::Merge,
        Some(300000),
    );
    assert_eq!(a.waits()[0].start().kind(), "stop");
    assert_eq!(a.waits()[1].start().kind(), "merge");
    let b = all[1].as_ref().unwrap();
    counts(b, "b", 1080000, [0, 1, 0, 0, 1, 4, 1]);
    assert_eq!(b.waits().len(), 2);
    wait(
        &b.waits()[0],
        stop(Green, 2, Failed),
        12,
        Some(30),
        OutsideWaitEnd::Merge,
        Some(1080000),
    );
    wait(
        &b.waits()[1],
        merge(B),
        20,
        Some(30),
        OutsideWaitEnd::Merge,
        Some(600000),
    );
    let c = all[2].as_ref().unwrap();
    counts(c, "c", 0, [1, 0, 0, 0, 0, 4, 0]);
    assert_eq!(c.waits().len(), 1);
    wait(
        &c.waits()[0],
        stop(Fix, 1, Refused),
        10,
        None,
        OutsideWaitEnd::Open,
        None,
    );
    let d = all[3].as_ref().unwrap();
    counts(d, "d", 0, [0, 1, 1, 0, 0, 2, 0]);
    assert!(d.waits().is_empty());
    assert!(all[4].is_none());
    assert_eq!(
        [
            OutsideWaitEnd::Rerun.name(),
            OutsideWaitEnd::Merge.name(),
            OutsideWaitEnd::Open.name()
        ],
        ["rerun", "merge", "open"]
    );
}

const W_LINES: &[&str] = &[
    concat!(
        "  wait outside ",
        me!(),
        " 1: red 1 refused at 2026-11-30T00:55:20.000Z, until the rerun at 2026-11-30T01:03:20.000Z: 8m 00s"
    ),
    concat!(
        "  wait outside ",
        me!(),
        " 2: merge of lock aaaaaaaaaaaa, from its last passed CI at 2026-11-30T01:28:20.000Z, until the merge at 2026-11-30T01:33:20.000Z: 5m 00s"
    ),
    concat!(
        "  waits outside ",
        me!(),
        ": 13m 00s in all over 2 waits, overlaps counted once; open 0; merge waits unknown 0; actions outside ",
        me!(),
        ": merges 1, reruns 1, hand repairs 0; ",
        me!(),
        " sessions 3, repairs 0"
    ),
    concat!(
        "  wait outside ",
        me!(),
        " 1: green 2 failed at 2026-11-30T01:05:20.000Z, until the merge at 2026-11-30T01:23:20.000Z: 18m 00s"
    ),
    concat!(
        "  wait outside ",
        me!(),
        " 2: merge of lock bbbbbbbbbbbb, from its last passed CI at 2026-11-30T01:13:20.000Z, until the merge at 2026-11-30T01:23:20.000Z: 10m 00s"
    ),
    concat!(
        "  waits outside ",
        me!(),
        ": 18m 00s in all over 2 waits, overlaps counted once; open 0; merge waits unknown 0; actions outside ",
        me!(),
        ": merges 1, reruns 0, hand repairs 1; ",
        me!(),
        " sessions 4, repairs 1"
    ),
    concat!(
        "  wait outside ",
        me!(),
        " 1: fix 1 refused at 2026-11-30T01:03:20.000Z, open: no later start row and no merge Shipcraft saw"
    ),
    concat!(
        "  waits outside ",
        me!(),
        ": 0s in all over 1 waits, overlaps counted once; open 1; merge waits unknown 0; actions outside ",
        me!(),
        ": merges 0, reruns 0, hand repairs 0; ",
        me!(),
        " sessions 4, repairs 0"
    ),
    concat!(
        "  waits outside ",
        me!(),
        ": 0s in all over 0 waits, overlaps counted once; open 0; merge waits unknown 1; actions outside ",
        me!(),
        ": merges 1, reruns 0, hand repairs 0; ",
        me!(),
        " sessions 2, repairs 0"
    ),
];
const W_HEADERS: &[&str] = &[
    concat!(
        me!(),
        " report: waits outside ",
        me!(),
        ": median 15m 30s over 2 merged items; left out: 1 with an open wait, 1 merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)"
    ),
    concat!(
        me!(),
        " report: human minutes: not measured: ",
        me!(),
        " knows when an item stopped and when it moved again, not when a person worked"
    ),
];
#[test] // AC 2: exact text, placement, an even median and unknown/open exclusions.
fn text_places_latency_before_unmeasured_effort() {
    let n = n();
    let text = n.to_string();
    assert_eq!(text.lines().skip(2).take(2).collect::<Vec<_>>(), W_HEADERS);
    assert_eq!(lines(&text, "  wait"), W_LINES);
    let all_lines: Vec<_> = text.lines().collect();
    for (i, line) in all_lines.iter().enumerate() {
        if line.starts_with(concat!("  waits outside ", me!(), ":")) {
            assert_eq!(all_lines[i + 1], "  human minutes: not measured");
        }
    }
    let e = text.split("item e:").nth(1).unwrap();
    let before = e.split("  human minutes: not measured").next().unwrap();
    assert!(before.lines().last().unwrap().starts_with("  total:"));
    assert_eq!(lines(&text, "  human minutes: not measured").len(), 5);
    assert_eq!(lines(&text, "not measured:").len(), 8);
    median(&n.outside_waits(), Some(930000), [2, 1, 1]);
}
fn header(m: &str, k: u32, o: u32, u: u32) -> String {
    format!(
        "{me} report: waits outside {me}: median {m} over {k} merged items; left out: {o} with an open wait, {u} merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)",
        me = me!()
    )
}
fn no_wait_lines(n: &Numbers) {
    assert!(n.outside_waits().iter().all(Option::is_none));
    let text = n.to_string();
    for prefix in [
        concat!(me!(), " report: waits"),
        concat!(me!(), " report: human minutes"),
        concat!("  wait outside ", me!()),
        concat!("  waits outside ", me!()),
    ] {
        assert!(lines(&text, prefix).is_empty());
    }
}
#[test] // AC 3: unmeasured and empty gates, exact filtering and odd/unknown medians.
fn gate_and_filter_keep_unmeasured_reports_unchanged() {
    let p = Numbers::of(&JournalRead::new("/j", w(), vec![]), None);
    assert_eq!(p.outside_waits(), vec![None; 5]);
    let absent = p.clone().with_delivery(Ok(None));
    let missing = p.clone().with_delivery(Err(ToolError::Missing {
        program: "shipcraft".into(),
    }));
    assert_eq!(absent.outside_waits(), vec![None; 5]);
    assert_eq!(missing.outside_waits(), vec![None; 5]);
    assert_eq!(absent.to_string(), p.to_string());
    for n in [&p, &absent, &missing] {
        no_wait_lines(n);
    }
    let only_e = numbers(w(), wl(), vec![], Some("e"));
    assert_eq!(only_e.outside_waits(), vec![None]);
    no_wait_lines(&only_e);
    for (id, ms, want, expected) in [
        ("a", Some(780000), [1, 0, 0], header("13m 00s", 1, 0, 0)),
        ("c", None, [0, 1, 0], header("unknown", 0, 1, 0)),
        ("d", None, [0, 0, 1], header("unknown", 0, 0, 1)),
    ] {
        let n = numbers(w(), wl(), vec![], Some(id));
        assert_eq!(n.items().len(), 1);
        assert_eq!(n.to_string().lines().nth(2), Some(expected.as_str()));
        median(&n.outside_waits(), ms, want);
    }
}
#[test] // AC 4: ties, clock reversal, PR-only locks, deduplication and no-start rows.
fn boundary_waits_use_recorded_locks_and_timestamp_order() {
    const F: &str = "ffffffffffff";
    const F2: &str = "f2f2f2f2f2f2";
    const G: &str = "gggggggggggg";
    const H: &str = "h\u{7}h";
    const J: &str = "jjjjjjjjjjjj";
    const X: &str = "eeeeeeeeeeee";
    let rows = vec![
        S(s("f", Red, 1, 0)),
        E(e("f", Red, 1, 2, EndOk).with_lock(&lock(F))),
        S(s("f", Green, 1, 2).with_lock(&lock(F))),
        E(e("f", Green, 1, 5, WrongTest)),
        S(s("f", Green, 2, 30).with_lock(&lock(F))),
        E(e("f", Green, 2, 35, EndOk).with_lock(&lock(F2))),
        S(s("g", Red, 1, 0)),
        E(e("g", Red, 1, 1, EndOk).with_lock(&lock(G))),
        S(s("g", Green, 1, 1)),
        E(e("g", Green, 1, 10, Refused)),
        S(s("h", Red, 1, 0)),
        E(e("h", Red, 1, 8, Refused)),
        S(s("h", Red, 2, 5).with_repair(None)),
        E(e("h", Red, 2, 9, EndOk).with_lock(&lock(H))),
        E(e("i", Red, 1, 1, Refused)),
        S(s("i", Red, 2, 2)),
        E(e("i", Red, 2, 3, Failed)),
        S(s("j", Red, 1, 0)),
        E(e("j", Red, 1, 1, EndOk).with_lock(&lock(J))),
    ];
    let n = numbers(
        rows,
        vec![
            merged(F, 30, Some(0)).with_redos(2),
            merged(F2, 30, Some(0)),
            merged(X, 25, Some(20)),
            merged(G, 5, Some(2)),
            merged(H, 20, Some(1)),
            merged(J, 20, None).with_waiting(T0 + 21 * 60),
        ],
        vec![PrDelivery::new(7, &[F, X], 1, 0)],
        None,
    );
    let all = n.outside_waits();
    assert_eq!(all.len(), 5);
    let f = all[0]
        .as_ref()
        .expect("f has a wrong-test wait and zero merge wait");
    counts(f, "f", 1500000, [0, 1, 0, 1, 2, 3, 0]);
    assert_eq!(f.waits().len(), 2);
    wait(
        &f.waits()[0],
        stop(Green, 1, WrongTest),
        5,
        Some(30),
        OutsideWaitEnd::Rerun,
        Some(1500000),
    );
    wait(
        &f.waits()[1],
        merge(F),
        30,
        Some(30),
        OutsideWaitEnd::Merge,
        Some(0),
    );
    let g = all[1].as_ref().unwrap();
    counts(g, "g", 120000, [1, 1, 0, 0, 0, 2, 0]);
    assert_eq!(g.waits().len(), 2);
    wait(
        &g.waits()[0],
        stop(Green, 1, Refused),
        10,
        None,
        OutsideWaitEnd::Open,
        None,
    );
    wait(
        &g.waits()[1],
        merge(G),
        3,
        Some(5),
        OutsideWaitEnd::Merge,
        Some(120000),
    );
    let h = all[2].as_ref().unwrap();
    counts(h, "h", 720000, [0, 1, 0, 0, 0, 2, 1]);
    assert_eq!(h.waits().len(), 2);
    wait(
        &h.waits()[0],
        stop(Red, 1, Refused),
        8,
        Some(20),
        OutsideWaitEnd::Merge,
        Some(720000),
    );
    wait(
        &h.waits()[1],
        merge(H),
        19,
        Some(20),
        OutsideWaitEnd::Merge,
        Some(60000),
    );
    let i = all[3].as_ref().unwrap();
    counts(i, "i", 60000, [1, 0, 0, 1, 0, 1, 0]);
    assert_eq!(i.waits().len(), 2);
    wait(
        &i.waits()[0],
        stop(Red, 1, Refused),
        1,
        Some(2),
        OutsideWaitEnd::Rerun,
        Some(60000),
    );
    wait(
        &i.waits()[1],
        stop(Red, 2, Failed),
        3,
        None,
        OutsideWaitEnd::Open,
        None,
    );
    let j = all[4].as_ref().unwrap();
    counts(j, "j", 0, [0, 1, 1, 0, 0, 1, 0]);
    assert!(j.waits().is_empty());
    assert!(n.to_string().lines().any(|line| line == concat!("  wait outside ", me!(), " 2: merge of lock hh, from its last passed CI at 2026-11-30T01:12:20.000Z, until the merge at 2026-11-30T01:13:20.000Z: 1m 00s")));
    assert_eq!(
        n.to_string().lines().nth(2),
        Some(header("18m 30s", 2, 2, 1).as_str())
    );
}
