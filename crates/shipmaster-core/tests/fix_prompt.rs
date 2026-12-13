include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
const P: &str = "docs/items/item-002-rounds-and-sha.md";
fn h() -> Sha {
    Sha::parse(H).unwrap()
}
fn item() -> ItemSpec {
    ItemSpec::new("002", "A title", Lane::Behavior, Some("fn x();"))
}
fn status(state: StatusState, description: &str) -> CommitStatus {
    CommitStatus::new("shipcraft/ci", state, description)
}
const CI: &str = "on this machine: shipcraft ci failed (exit code 1)";
const REVIEW: &str = "on this machine: CHANGES REQUESTED, Blocking 1 (codex)";
fn rec(cases: &[&str]) -> CiRecord {
    CiRecord::new(
        "suite-red",
        "the suite fails at HEAD and there is no open cycle",
        cases,
        "/w/.git/shipcraft/output/ci.log",
    )
}
const TEMPLATE: &str = concat!(
    r###"You are the FIX session, with the GREEN role. Fix what <Reason> reported at <head> on the checked-out branch: <reason> round <r> of <cap>.

----- .shipcraft/briefs/green.md -----
<the brief, its trailing newlines removed>
----- end of .shipcraft/briefs/green.md -----
This is a fix after the lock closed: start from <head> on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say.

Item <id>: <title>
Item file: <item path>

<the interface block>

<the evidence block>

A fix changes product code, dependencies or config only. Never change, add or delete a file matched by the test globs of .shipcraft.toml, a file its test_command or check names, .shipcraft.toml itself or anything under .shipcraft/: "###,
    me!(),
    r###" checks your commits and stops if one does.
A fix makes the existing tests pass or changes code no test or rule requires to behave differently; a fix that changes behavior (AGENTS.md: a behavior change takes the cycle) needs a new RED: change nothing, commit nothing, and say why.
If the fix needs a new or changed test, or a test looks wrong, change nothing, commit nothing, and say why: a person then starts a new RED, as AGENTS.md says.
Stay on the checked-out branch: never switch, amend, rebase or reset it.
Commit the fix on the checked-out branch once the tests it affects pass. If you cannot commit (for example in a sandbox that denies writes under .git), leave the change in the working tree and exit; "###,
    me!(),
    r###" commits it.
Never push, never run shipcraft red, shipcraft pr or shipcraft merge, and open no PR: "###,
    me!(),
    r###" runs shipcraft pr after you.

Environment variables (names only): none
Do this fix only, and start no other session."###
);
fn expected(reason: &str, evidence: &str, mechanical: bool) -> String {
    let brief = "----- .shipcraft/briefs/green.md -----\n<the brief, its trailing newlines removed>\n----- end of .shipcraft/briefs/green.md -----\nThis is a fix after the lock closed: start from <head> on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say.";
    TEMPLATE.replace(brief, if mechanical { "No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock." } else { "----- .shipcraft/briefs/green.md -----\n# brief\nline\n----- end of .shipcraft/briefs/green.md -----\nThis is a fix after the lock closed: start from <head> on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say." })
        .replace("<Reason>", if reason == "ci" { "CI" } else { "the review" })
        .replace("<reason>", reason).replace("<head>", H).replace("<r>", "1").replace("<cap>", "2")
        .replace("<id>", if mechanical { "901" } else { "002" }).replace("<title>", if mechanical { "Fix a word" } else { "A title" }).replace("<item path>", P)
        .replace("<the interface block>", if mechanical { "No frozen interface: the mechanical lane changes no behavior." } else { "----- frozen interface (from the item file: the tests call it, and no phase changes it) -----\nfn x();\n----- end of frozen interface -----" })
        .replace("<the evidence block>", evidence)
}
#[test] // criterion 1
fn ci_prompt_exact_frame_and_case_boundaries() {
    let st = status(StatusState::Failure, CI);
    let ev = FixEvidence::ci(h(), &st, &rec(&["t::a", "t::b"]));
    assert_eq!(ev.reason(), FixReason::Ci);
    assert_eq!(ev.head(), h());
    let evidence = format!(
        "shipcraft/ci is failure at {H}: {CI}\nFailing cases in Shipcraft's run record: t::a, t::b\nShipcraft's CI log: /w/.git/shipcraft/output/ci.log (read it there; {me} does not copy it)",
        me = me!()
    );
    assert_eq!(
        FixPrompt::new(&item(), P, &ev, 1, 2)
            .with_brief("# brief\nline\n\n")
            .to_string(),
        expected("ci", &evidence, false)
    );
    let many: Vec<String> = (1..=22).map(|n| format!("c{n}")).collect();
    let first: Vec<String> = (1..=20).map(|n| format!("c{n}")).collect();
    let long = "x".repeat(300);
    let unicode = "é".repeat(101);
    for (label, cases, want) in [
        ("empty", vec![], "none named".to_owned()),
        (
            "many",
            many.iter().map(String::as_str).collect(),
            format!("{}, and 2 more", first.join(", ")),
        ),
        ("control", vec!["a\u{1b}b"], "ab".into()),
        ("length", vec![long.as_str()], "x".repeat(200)),
        ("utf8", vec![unicode.as_str()], "é".repeat(100)),
    ] {
        let evidence = format!(
            "shipcraft/ci is error at {H}: ab\nFailing cases in Shipcraft's run record: {want}\nShipcraft's CI log: /w/.git/shipcraft/output/ci.log (read it there; {me} does not copy it)",
            me = me!()
        );
        let ev = FixEvidence::ci(h(), &status(StatusState::Error, "a\nb\u{1b}"), &rec(&cases));
        assert_eq!(
            FixPrompt::new(&item(), P, &ev, 1, 2)
                .with_brief("# brief\nline\n\n")
                .to_string(),
            expected("ci", &evidence, false),
            "{label}"
        );
    }
    let i = ItemSpec::new("002", "A title", Lane::Behavior, None);
    let p = FixPrompt::new(&i, P, &ev, 1, 2)
        .with_brief("# brief\nline")
        .to_string();
    assert_eq!(p, expected("ci", &evidence, false).replace("----- frozen interface (from the item file: the tests call it, and no phase changes it) -----\nfn x();\n----- end of frozen interface -----", "No frozen interface in the item file."));
}
#[test] // criterion 2
fn review_prompt_exact_frame_sanitization_and_utf8_cut() {
    let i = ItemSpec::new("901", "Fix a word", Lane::Mechanical, None);
    let st = CommitStatus::new("shipcraft/review", StatusState::Failure, REVIEW);
    let comment = format!(
        "**shipcraft: review executed by codex, on this machine**\n\nCHANGES REQUESTED at {H}\nBlocking: 1\n\n### Blocking 1: x\n\n### Notes\n- y\n"
    );
    let crossing = format!("{}é", "a".repeat(32767));
    for (label, raw, clean, cut) in [
        (
            "ordinary",
            comment.clone(),
            comment.trim_end_matches('\n').into(),
            false,
        ),
        ("controls", "a\u{7}b\tc\r\n".into(), "ab\tc".into(), false),
        ("ascii-cut", "x".repeat(40000), "x".repeat(32768), true),
        ("utf8-cut", crossing, "a".repeat(32767), true),
        ("exact", "a".repeat(32768), "a".repeat(32768), false),
        (
            "newline-first",
            format!("{}\n", "a".repeat(32768)),
            "a".repeat(32768),
            false,
        ),
    ] {
        let ev = FixEvidence::review(h(), &st, U, &raw);
        assert_eq!(ev.reason(), FixReason::Review);
        assert_eq!(ev.head(), h());
        let cut_line = if cut {
            format!("\n(cut at 32768 bytes; the whole review is on {U})")
        } else {
            String::new()
        };
        let evidence = format!(
            "shipcraft/review is failure at {H}: {REVIEW}\n----- the review on {U} -----\n{clean}{cut_line}\n----- end of the review -----\nFix its Blocking findings only; its notes are not part of this round (AGENTS.md)."
        );
        assert_eq!(
            FixPrompt::new(&i, P, &ev, 1, 2).to_string(),
            expected("review", &evidence, true),
            "{label}"
        );
    }
}
