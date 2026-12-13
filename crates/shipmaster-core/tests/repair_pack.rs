#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
const P: &str = "docs/items/item-002-rounds-and-sha.md";
const MP: &str = "docs/items/item-901-readme-word.md";
const RULES: &str = "# rules\nbe plain\n";
const BP: &str = "version = 1\n";
const RB: &str = "# red brief\nline\n\n";
const GB: &str = "# green brief\n";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
const L2: &str = ".shipcraft/locks/0123456789ab.json";
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const N: &str = "cccccccccccccccccccccccccccccccccccccccc";
const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
const BOUNDARY: &str =
    "===== end of the stable part of this pack; this attempt's part follows =====";
const END: &str = "Do this phase only, and start no other session.";
const NO_BRIEF: &str =
    "No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock.";
fn item() -> ItemSpec {
    ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();"))
}
fn mi() -> ItemSpec {
    ItemSpec::new("901", "Fix a word", Lane::Mechanical, None)
}
fn ci() -> FixEvidence {
    FixEvidence::ci(
        Sha::parse(H).unwrap(),
        &CommitStatus::new(
            "shipcraft/ci",
            StatusState::Failure,
            "on this machine: shipcraft ci failed (exit code 1)",
        ),
        &CiRecord::new(
            "suite-red",
            "the suite fails at HEAD and there is no open cycle",
            &["t::a", "t::b"],
            "/w/.git/shipcraft/output/ci.log",
        ),
    )
}
fn rv() -> FixEvidence {
    FixEvidence::review(
        Sha::parse(N).unwrap(),
        &CommitStatus::new(
            "shipcraft/review",
            StatusState::Failure,
            "on this machine: CHANGES REQUESTED, Blocking 1 (codex)",
        ),
        U,
        &format!(
            "**shipcraft: review executed by codex, on this machine**\n\nCHANGES REQUESTED at {N}\nBlocking: 1\n\n### Blocking 1: x\n\n### Notes\n- y\n"
        ),
    )
}
fn red() -> Pack {
    Pack::new(PackKind::Red, &item(), P)
        .with_rules(RULES)
        .with_blueprint(BP)
        .with_brief(RB)
}
fn green() -> Pack {
    Pack::new(PackKind::Green, &item(), P)
        .with_rules(RULES)
        .with_blueprint(BP)
        .with_brief(GB)
        .with_red(L, Sha::parse(R))
}
const GREEN_LINES: &[&str] = &[
    "If a locked test looks wrong, do not work around it: write the file orq-wrong-test.json at the top of the checkout, holding one JSON object {\"test\": \"<the case as the open lock lists it>\", \"reason\": \"<why the item file says it is wrong>\"}, quote no code in it, commit nothing even though the brief says Commit, and stop.",
    "If the frozen interface itself looks wrong, report it the same way, with a test that shows it.",
    concat!(
        me!(),
        " then sets your work aside, has a new RED session repair the test with shipcraft red --redo, restores your work and starts a new GREEN session."
    ),
];

fn others() -> Vec<Pack> {
    vec![
        red(),
        Pack::new(PackKind::Mechanical, &mi(), MP),
        Pack::new(PackKind::Fix, &item(), P)
            .with_brief(GB)
            .with_fix(&ci(), 1, 2),
    ]
}
#[test] // criterion 1
fn green_pack_reports_wrong_tests_with_or_without_red_context() {
    let bare = Pack::new(PackKind::Green, &item(), P)
        .with_rules(RULES)
        .with_blueprint(BP)
        .with_brief(GB);
    for p in [green(), bare.clone(), bare.with_red(L, None)] {
        let got = p.clone().with_wrong_test_report();
        assert_eq!(got.prefix(), p.prefix());
        assert_eq!(got.guides(), p.guides());
        let insert = format!(
            "{}\n\nEnvironment variables (names only):",
            GREEN_LINES.join("\n")
        );
        assert_eq!(
            got.text(),
            p.text()
                .replace("Environment variables (names only):", &insert)
        );
        let a = got.clone().with_env_names(&["B", "A"]);
        let b = p.with_env_names(&["B", "A"]).with_wrong_test_report();
        assert_eq!(a.text(), b.text());
        assert!(
            a.text()
                .contains("Environment variables (names only): A, B")
        );
    }
    for p in others() {
        assert_eq!(p.clone().with_wrong_test_report().text(), p.text());
    }
}
fn repair_lines(commit: &str) -> String {
    format!(
        "Lock {L} is open, and {commit} holds its tests. Repair the test the report names, from the item file. The GREEN's work is set aside: never look for it.\nKeep every case the lock lists, under its name, and change only test files: shipcraft red --redo refuses a repair that drops or renames a case, and its commit takes no stub, product code or config.\nNever run shipcraft red, shipcraft red --replace or git stash. If you leave the repaired tests uncommitted, {me} runs shipcraft red --redo and commits them with the lock.\nIf the repair needs a renamed or dropped case, a changed stub, or a different interface, change nothing and say so in your final message: that needs a person.",
        me = me!()
    )
}
#[test] // criterion 2
fn repair_pack_keeps_stable_prefix_report_cut_and_builder_order() {
    let header = "This RED session is repairing a locked test that a GREEN session reported wrong.";
    let report = "Test: t::b\nThe item says 4.";
    for commit in [Sha::parse(R), None] {
        for report in [
            Some(report.to_owned()),
            None,
            Some(format!("Test: t::b\n{}", "x".repeat(40_000))),
        ] {
            let mut p = red().with_repair(L, commit);
            let mut q = red();
            if let Some(r) = &report {
                p = p.with_green_report(r);
                q = q.with_green_report(r);
            }
            assert_eq!(p.text(), q.clone().with_repair(L, commit).text());
            let report_part = q.text()[q.prefix().len()..]
                .split("Environment variables")
                .next()
                .unwrap()
                .to_owned();
            let commit = commit.map_or("the RED commit at HEAD".into(), |s| {
                format!("the RED commit {}", s.as_str())
            });
            assert_eq!(
                &p.text()[p.prefix().len()..],
                format!(
                    "{header}\n\n{report_part}{}\n\nEnvironment variables (names only): none\n{END}",
                    repair_lines(&commit)
                )
            );
            assert_eq!(p.prefix(), red().prefix());
            assert_eq!(p.guides(), red().guides());
        }
    }
    for p in [green(), others()[1].clone(), others()[2].clone()] {
        assert_eq!(p.clone().with_repair(L, None).text(), p.text());
    }
}
