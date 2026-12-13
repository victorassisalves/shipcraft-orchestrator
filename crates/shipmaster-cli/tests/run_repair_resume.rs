#![allow(dead_code)]
include!("fixtures/me.rs");

include!("fixtures/repair_resume_support.rs");
fn prfail() -> String {
    format!(
        "{me} refused: shipcraft pr failed\nWhy: exit 97\nNext: check gh pr view {BRANCH} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {BRANCH} again and merge the PR yourself\n",
        me = me!()
    )
}
fn check_first_stop(c: &Case, stdout: &str, stderr: &str) -> String {
    let stash = stash_id(stdout);
    let kept = report_path(c);
    let mut expected = red_lines();
    expected.extend([
        concat!(me!(), ": green started: codex (gpt-6.1-sol, effort medium)").into(),
        concat!(me!(), ": green ended: exit 0").into(),
        concat!(me!(), ": green reported a wrong test: demo::red_case").into(),
        format!(
            "{me}: set aside: stash {stash}; report kept at {kept}",
            me = me!()
        ),
        concat!(
            me!(),
            ": repair red started: codex (gpt-6.1-sol, effort medium)"
        )
        .into(),
    ]);
    assert_eq!(stdout, format!("{}\n", expected.join("\n")));
    assert_eq!(
        stderr,
        format!(
            "{me} refused: {me} run was interrupted\nWhy: {me} got SIGINT during the red session (codex) of the wrong-test repair and stopped that session's process group\nNext: {}\n",
            signal_next(BRANCH, Some(&stash), None, &kept),
            me = me!()
        )
    );
    stash
}
fn resume_lines(c: &Case, stash: &str) -> Vec<String> {
    vec![
        red_lines()[0].clone(),
        format!("{me}: resuming item 002 at repair on {BRANCH}", me = me!()),
        format!(
            "{me}: set aside: stash {stash}; report kept at {}",
            report_path(c),
            me = me!()
        ),
        concat!(
            me!(),
            ": repair red started: codex (gpt-6.1-sol, effort medium)"
        )
        .into(),
    ]
}
#[test] // criterion 13
fn signaled_repair_resumes_under_persons_stash_and_finishes_green() {
    let c = Case::new("039-resume-signal");
    prepare_signal(&c, 0);
    let path = c.root.join("bin/codex");
    let script = fs::read_to_string(&path).unwrap();
    let wait = format!(
        "printf '%s\\n' \"$$\" > {}\n exec /bin/sleep 300\n",
        quote(&c.root.join("codex.ready"))
    );
    assert!(script.contains(&wait));
    fs::write(
        path,
        script.replace(
            &wait,
            &format!(
                "if [ ! -e {} ]; then\n touch {}\n {wait}fi\n",
                quote(&c.root.join("slept")),
                quote(&c.root.join("slept"))
            ),
        ),
    )
    .unwrap();
    let (stdout, stderr) = stop_repair(&c);
    let stash = check_first_stop(&c, &stdout, &stderr);
    let before = journal(&c).len();
    c.write("notes.txt", "mine\n");
    c.git(&["stash", "push", "-q", "--include-untracked", "-m", "mine"]);
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(text(&out.stderr), prfail());
    let repaired = c.git(&[
        "log",
        "-1",
        "--format=%H",
        "--grep=^test: repair the RED for item 002$",
    ]);
    assert_eq!(repaired.len(), 40);
    let mut expected = resume_lines(&c, &stash);
    expected.extend([
        concat!(me!(), ": repair red ended: exit 0").into(),
        format!("{me}: shipcraft red --redo: redone {LOCK}", me = me!()),
        concat!(me!(), ": commit: test: repair the RED for item 002").into(),
        format!("{me}: red repaired: lock {LOCK} at {repaired}", me = me!()),
        format!("{me}: restored: stash {stash}", me = me!()),
        concat!(me!(), ": green started: codex (gpt-6.1-sol, effort medium)").into(),
    ]);
    let stdout = text(&out.stdout);
    assert!(
        stdout.starts_with(&format!("{}\n", expected.join("\n"))),
        "{stdout}"
    );
    let commit = stdout
        .find(concat!(me!(), ": commit: feat: GREEN for item 002"))
        .unwrap();
    let closed = stdout
        .find(&format!(
            "{me}: green committed: lock {LOCK} closed",
            me = me!()
        ))
        .unwrap();
    assert!(commit < closed);
    let rows = journal(&c);
    let start = &rows[before];
    assert_eq!(start["kind"], "start");
    assert_eq!(start["phase"], "red");
    assert_eq!(start["attempt"], 3);
    assert_eq!(start["repair"], serde_json::json!({"stash":stash}));
    assert_eq!(rows[before + 1]["result"], "ok");
    assert_eq!(rows[before + 1]["red_commit"], repaired);
    assert_eq!(rows[before + 2]["phase"], "green");
    assert_eq!(rows[before + 2]["attempt"], 2);
    assert_eq!(
        c.git(&["stash", "list", "--format=%gs"]),
        format!("On {BRANCH}: mine")
    );
    assert_eq!(c.git(&["status", "--porcelain"]), "");
    let prompt = fs::read_to_string(c.root.join("repair.prompt")).unwrap();
    assert!(prompt.contains("Test: demo::red_case"));
    assert!(prompt.contains("The item says 4."));
    assert_eq!(
        fs::read_to_string(c.root.join("codex.runs")).unwrap(),
        "run\nrun\nrun\nrun\nrun\n"
    );
}
#[test] // criterion 14
fn signal_during_restarted_repair_keeps_original_stash_and_report() {
    let c = Case::new("039-repeat-signal");
    prepare_signal(&c, 0);
    let (stdout, stderr) = stop_repair(&c);
    let stash = check_first_stop(&c, &stdout, &stderr);
    fs::remove_file(c.root.join("codex.ready")).unwrap();
    let mut guard = Guard::start(&c);
    let pid = guard.ready("codex");
    guard.signal("INT", false);
    let (status, stdout, stderr, exited) =
        guard.finish(Instant::now() + Duration::from_secs(15), false);
    assert_eq!(status.code(), Some(130));
    guard.gone(pid, exited);
    assert_eq!(stdout, format!("{}\n", resume_lines(&c, &stash).join("\n")));
    assert_eq!(
        stderr,
        format!(
            "{me} refused: {me} run was interrupted\nWhy: {me} got SIGINT during the red session (codex) of the wrong-test repair and stopped that session's process group\nNext: {}\n",
            signal_next(BRANCH, Some(&stash), None, &report_path(&c)),
            me = me!()
        )
    );
    let rows = journal(&c);
    let start = &rows[rows.len() - 2];
    assert_eq!(start["phase"], "red");
    assert_eq!(start["attempt"], 3);
    assert_eq!(start["repair"], serde_json::json!({"stash":stash}));
    assert_eq!(rows.last().unwrap()["attempt"], 3);
    assert_eq!(rows.last().unwrap()["result"], "interrupted");
    assert_eq!(
        c.git(&["stash", "list", "--format=%H%x09%gs"]),
        format!(
            "{stash}\tOn {BRANCH}: {me}: item 002 green 1 set aside for a wrong-test repair",
            me = me!()
        )
    );
    assert_eq!(c.git(&["status", "--porcelain"]), "");
    assert!(Path::new(&report_path(&c)).is_file());
}
#[test] // criterion 15
fn w10_records_redo_then_manual_green_allows_pr_resume_without_another_session() {
    let c = Case::new("039-w10-pr");
    prepare_repair(&c, false);
    let path = c.root.join("bin/shipcraft");
    let script = fs::read_to_string(&path).unwrap();
    let needle = "if [ \"${2:-}\" = --redo ]; then\n";
    assert!(script.contains(needle));
    fs::write(
        path,
        script.replace(needle, &format!("{needle}  git stash drop -q || exit 97\n")),
    )
    .unwrap();
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1));
    let stash = stash_id(text(&out.stdout));
    let repaired = c.git(&["rev-parse", "HEAD"]);
    let kept = report_path(&c);
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: stash {stash} is no longer in git stash list\nWhy: {me} restores only its own entry, by id, after it checks the list\nNext: the repair commit {repaired} is on {BRANCH}; stash {stash} is no longer in git stash list (git fsck --unreachable may still find it), and the GREEN's report is in {kept}; then, if git stash list shows \"On {BRANCH}: {me}: item 002 green 1 set aside for a wrong-test repair\", git stash apply that entry, drop it and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr; otherwise run {me} run again for a new GREEN from the repair commit\n",
            me = me!()
        )
    );
    let rows = journal(&c);
    let end = rows.last().unwrap();
    assert_eq!(end["phase"], "red");
    assert_eq!(end["attempt"], 2);
    assert_eq!(end["result"], "refused");
    assert_eq!(end["red_commit"], repaired);
    c.write("crates/demo/src/green.rs", "green body 9431\n");
    c.git(&["add", "crates/demo/src/green.rs"]);
    c.git(&["commit", "-q", "-m", "feat: GREEN for item 002"]);
    c.script("gh",&format!("{}if [ \"${{1:-}}\" = pr ] && [ \"${{2:-}}\" = view ]; then\n printf '%s\\n' 'no pull requests found for branch {BRANCH}' >&2\n exit 1\nfi\nexit 97\n",record(&c,"gh")));
    let calls = fs::read_to_string(c.root.join("shipcraft.calls")).unwrap();
    let runs = fs::read_to_string(c.root.join("codex.runs")).unwrap();
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stderr), prfail());
    assert!(text(&out.stdout).contains(&format!(
        "{me}: resuming item 002 at pr on {BRANCH}",
        me = me!()
    )));
    assert!(
        fs::read_to_string(c.root.join("gh.calls"))
            .unwrap()
            .starts_with(&format!("pr\nview\n{BRANCH}\n"))
    );
    let after = fs::read_to_string(c.root.join("shipcraft.calls")).unwrap();
    assert!(after[calls.len()..].lines().any(|l| l == "pr"));
    assert_eq!(fs::read_to_string(c.root.join("codex.runs")).unwrap(), runs);
}
#[test] // criterion 16
fn directory_report_after_green_commit_survives_restart_and_blocks_pr() {
    let c = Case::new("039-dir-report");
    prepare_repair(&c, false);
    edit_codex(
        &c,
        "  printf '%s' '{\"test\":\"demo::red_case\",\"reason\":\"The item says 4.\"}' > orq-wrong-test.json",
        "  git add crates/demo/src/green.rs || exit 97\n  git commit -q -m 'feat: GREEN for item 002' || exit 97\n  mkdir orq-wrong-test.json || exit 97\n  printf 'report' > orq-wrong-test.json/note.txt",
    );
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: the green session left orq-wrong-test.json, and {me} cannot read it (codex, exit 0)\nWhy: orq-wrong-test.json is not a regular file; {me} commits no GREEN that left a report\nNext: read the file and the session's final message above; repair the test as AGENTS.md says, or remove the file and start the GREEN again by hand on {BRANCH}\n",
            me = me!()
        )
    );
    assert_eq!(c.git(&["status", "--porcelain"]), "?? orq-wrong-test.json/");
    let rows = journal(&c);
    let calls = fs::read_to_string(c.root.join("shipcraft.calls")).unwrap();
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1));
    let root = c.project.display();
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: item 002 has orq-wrong-test.json at the top of {root}, and its lock closed on {BRANCH}\nWhy: orq-wrong-test.json is not a regular file; {me} opens no PR for a GREEN that left a report\nNext: read {root}/orq-wrong-test.json; as AGENTS.md says after a GREEN commit, repair the test by hand on {BRANCH}, or open the new RED on a new branch; {me} never rewrites {BRANCH}; never set the file aside with git stash: {me} would no longer see it and would open the PR; if the locked tests are right after all and no commit holds the file, move it out of the checkout and run {me} run again\n",
            me = me!()
        )
    );
    assert!(
        !text(&out.stdout)
            .lines()
            .any(|l| l.starts_with(concat!(me!(), ": resuming"))
                || l.starts_with(concat!(me!(), ": shipcraft pr started"))
                || l.starts_with(concat!(me!(), ": green started")))
    );
    let after = fs::read_to_string(c.root.join("shipcraft.calls")).unwrap();
    assert!(!after[calls.len()..].lines().any(|l| l == "pr"));
    assert_eq!(journal(&c), rows);
    assert!(c.project.join("orq-wrong-test.json/note.txt").is_file());
}
