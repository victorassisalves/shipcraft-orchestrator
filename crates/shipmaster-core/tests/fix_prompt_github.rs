include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
const H: &str = "68d2538787714139583150e290eeaac5d4742506";
#[test]
fn the_fix_prompt_names_githubs_failed_checks_and_their_logs() {
    let item = ItemSpec::new("901", "Fix a word", Lane::Mechanical, None);
    let head = Sha::parse(H).unwrap();
    let status = CommitStatus::new("suite", StatusState::Failure, "GitHub check suite failed");
    let checks = [
        CheckRun::new(
            "suite",
            StatusState::Failure,
            Some(4242),
            "https://github.com/o/r/actions/runs/4242/job/301",
        ),
        CheckRun::new(
            "lint\u{1b}[2K",
            StatusState::Failure,
            None,
            "https://example.invalid/x",
        ),
    ];
    let evidence = FixEvidence::github(
        head,
        &status,
        &checks,
        &[(4242, "/w/.git/orq/github-ci-4242.log")],
    );
    assert_eq!(evidence.reason(), FixReason::Ci);
    assert_eq!(evidence.head(), head);
    let prompt =
        FixPrompt::new(&item, "docs/items/item-901-readme-word.md", &evidence, 1, 2).to_string();
    assert!(prompt.starts_with(&format!("You are the FIX session, with the GREEN role. Fix what CI reported at {H} on the checked-out branch: ci round 1 of 2.\n")));
    assert!(prompt.contains(&format!("\n\nGitHub check suite failed at {H}: https://github.com/o/r/actions/runs/4242/job/301\nGitHub check lint[2K failed at {H}: https://example.invalid/x\nGitHub's CI log of Actions run 4242: /w/.git/orq/github-ci-4242.log (its failed steps, as gh run view 4242 --log-failed prints them; read it there; {me} does not copy it)\n\nA fix changes product code", me = me!())), "{prompt}");
    assert!(!prompt.contains("Shipcraft's CI log"));
    assert!(!prompt.contains("shipcraft/ci is"));
}
