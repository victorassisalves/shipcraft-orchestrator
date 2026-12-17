//! Item 146: the real queue reads verdicts and preserves the GREEN's work.
#![cfg(unix)]
include!("fixtures/me.rs");
include!("fixtures/judge_support.rs");
#[test]
fn test_wrong_from_answer_to_green() {
    let f = JudgeFixture::new("wrong", false);
    f.stopped(false);
    let old = f.git(&["rev-parse", "HEAD"]);
    let a = take(&f, "test_wrong", true);
    fs::write(f.c.root.join("continue"), "").unwrap();
    let _ = f.queue();
    assert_eq!(f.read("red-count").trim(), "3");
    assert_eq!(f.read("green-count").trim(), "3");
    assert!(f.read("red-3.status").is_empty());
    assert!(f.read("green-3.status").contains(CODE));
    assert!(!f.read("green-3.status").contains("orq-wrong-test.json"));
    assert_eq!(f.git(&["stash", "list"]), "");
    let repair = f.git(&["rev-parse", "HEAD~1"]);
    assert_ne!(repair, old);
    let changed = f.git(&["diff-tree", "--no-commit-id", "--name-only", "-r", &repair]);
    assert_eq!(changed.lines().collect::<Vec<_>>(), [LOCK, TEST]);
    assert!(
        f.read("red-3.input")
            .ends_with(&shipmaster_core::PendingNote::new(NOTE).unwrap().block())
    );
    assert!(!f.read("red-3.argv").contains(NOTE));
    assert!(!f.read("green-3.argv").contains(NOTE));
    assert!(f.read("green-3.input").is_empty());
    let rows = f.rows();
    let red = rows
        .iter()
        .rfind(|r| r["phase"] == "red" && r["kind"] == "start")
        .unwrap();
    assert_eq!(
        red["answer"],
        json!({"at":a["at"],"choice":"test_wrong","note":true})
    );
    let green = rows
        .iter()
        .rfind(|r| r["phase"] == "green" && r["kind"] == "start")
        .unwrap();
    assert!(green.get("answer").is_none());
    let log =
        fs::read_to_string(format!("{}.orq/logs/p1-002.log", f.q.display())).unwrap_or_default();
    assert!(
        log.contains(&format!("lock {LOCK} is still open after the green commit")),
        "{log}"
    );
}
#[test]
fn test_right_from_answer_to_green() {
    for name in ["orq-wrong-test.json", "ORQ-WRONG-TEST.JSON"] {
        for unchanged in [false, true] {
            let f = JudgeFixture::new("right", unchanged);
            // Shipmaster opens the lowercase report name; the uppercase variant
            // exercises that same report only on a case-insensitive filesystem.
            if name == "ORQ-WRONG-TEST.JSON" && !f.has_case_insensitive_filenames() {
                continue;
            }
            let script = f.c.root.join("bin/green-fake");
            let body = fs::read_to_string(&script)
                .unwrap()
                .replace("orq-wrong-test.json", name);
            fs::write(script, body).unwrap();
            f.stopped(unchanged);
            let k = if unchanged { 1 } else { 2 };
            let head = f.git(&["rev-parse", "HEAD"]);
            let lock = fs::read(f.wt.join(LOCK)).unwrap();
            let test = fs::read(f.wt.join(TEST)).unwrap();
            if unchanged {
                let p = f.pending();
                let e = entry(&p);
                assert_eq!(e["reason"], "refused");
                assert_eq!(e["wrong_test"], "demo::red_case");
                assert_eq!(e["evidence"]["wrong_test_report"], json!(f.report_path(k)));
            }
            let a = take(&f, "test_right", false);
            fs::write(f.c.root.join("continue"), "").unwrap();
            let _ = f.queue();
            let n = k + 1;
            assert_eq!(f.read("red-count").trim(), "2");
            assert_eq!(f.read("green-count").trim(), n.to_string());
            assert_eq!(f.read(&format!("green-{n}.head")).trim(), head);
            assert!(
                !f.read(&format!("green-{n}.status"))
                    .to_ascii_lowercase()
                    .contains("orq-wrong-test.json")
            );
            assert!(f.read(&format!("green-{n}.status")).contains(CODE));
            assert_eq!(
                fs::read(f.c.root.join(format!("green-{n}.lock"))).unwrap(),
                lock
            );
            assert_eq!(
                fs::read(f.c.root.join(format!("green-{n}.test"))).unwrap(),
                test
            );
            let input = f.read(&format!("green-{n}.input"));
            assert!(input.contains(&format!("report of green attempt {k}")));
            assert!(input.contains("> demo::red_case\n"));
            assert!(input.ends_with("----- end of the decision -----\n"));
            assert_eq!(f.git(&["stash", "list"]), "");
            let files = f.git(&["ls-tree", "-r", "--name-only", "HEAD"]);
            assert!(files.lines().any(|p| p == CODE));
            assert!(
                !files
                    .lines()
                    .any(|p| p.eq_ignore_ascii_case("orq-wrong-test.json"))
            );
            let rows = f.rows();
            let green = rows
                .iter()
                .rfind(|r| r["phase"] == "green" && r["kind"] == "start")
                .unwrap();
            assert_eq!(
                green["answer"],
                json!({"at":a["at"],"choice":"test_right","note":false})
            );
        }
    }
}
#[test]
fn a_verdict_is_refused_where_it_is_not_offered() {
    for choice in ["test_wrong", "test_right"] {
        for json_mode in [false, true] {
            for mode in ["committed", "old", "ok"] {
                let f = JudgeFixture::new("not-offered", false);
                f.stopped(false);
                if mode == "committed" {
                    f.git(&["add", CODE]);
                    f.git(&["commit", "-m", "partial GREEN"]);
                }
                if mode == "old" {
                    f.git(&[
                        "reset",
                        "--quiet",
                        "--",
                        ":(top,icase,literal)orq-wrong-test.json",
                    ]);
                    f.git(&["stash", "push", "-u", "-m", "test fixture work"]);
                    f.c.git(&["worktree", "remove", f.wt.to_str().unwrap()]);
                    f.c.git(&["switch", BRANCH]);
                }
                if mode == "ok" {
                    let mut rows = f.rows();
                    let last = rows.last_mut().unwrap();
                    last["result"] = json!("ok");
                    last.as_object_mut().unwrap().remove("wrong_test");
                    f.c.write(
                        ".git/orq/journal.jsonl",
                        &rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
                    );
                }
                let p = f.pending();
                let e = entry(&p);
                let id = e["id"].as_str().unwrap();
                let before = f.saved();
                let out = f.answer(id, choice, false, json_mode);
                assert_eq!(out.status.code(), Some(1), "{mode} {out:?}");
                if json_mode {
                    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
                    assert_eq!(v["code"], "answer_choice_not_taken");
                    assert_eq!(v["what"], format!("{id} takes no answer {choice}"));
                } else {
                    assert!(text(&out.stderr).contains(&format!("{id} takes no answer {choice}")));
                    assert!(text(&out.stderr).contains(&format!("shipmaster pending {} --json lists in accepts what an entry takes, and this one does not list {choice} now",shipmaster_core::pending_shell_quote(f.q.to_str().unwrap()))));
                }
                assert_eq!(f.saved(), before);
            }
        }
    }
    for unchanged in [false, true] {
        let f = JudgeFixture::new("changed-report", unchanged);
        f.stopped(unchanged);
        fs::write(f.c.root.join("calls"), "").unwrap();
        let p = f.pending();
        let id = entry(&p)["id"].as_str().unwrap();
        let calls = f.read("calls");
        if unchanged {
            assert_eq!(
                calls.lines().collect::<Vec<_>>(),
                ["shipcraft:report --json"]
            );
        } else {
            assert!(calls.is_empty());
        }
        if unchanged {
            let out = f.answer(id, "retry", true, true);
            assert_eq!(out.status.code(), Some(1));
            let v: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(v["code"], "answer_note_not_taken");
            assert!(f.saved().is_empty());
        }
        fs::write(f.c.root.join("calls"), "").unwrap();
        let out = f.answer(id, "test_right", false, false);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(f.read("calls").is_empty());
        let before = f.rows();
        let k = if unchanged { 1 } else { 2 };
        fs::write(
            f.report_path(k),
            if unchanged {
                r#"{"test":"demo::red_case","reason":"changed"}"#
            } else {
                r#"{"test":"other::test","reason":"The item says 4."}"#
            },
        )
        .unwrap();
        let _ = f.queue();
        assert_eq!(f.rows(), before);
        assert_eq!(
            f.read("green-count").trim(),
            if unchanged { "1" } else { "2" }
        );
        let log = fs::read_to_string(format!("{}.orq/logs/p1-002.log", f.q.display()))
            .unwrap_or_default();
        assert!(log.contains("is not for the report now in"), "{log}");
    }
}
#[test]
fn a_live_session_stops_the_verdict_first() {
    use std::os::unix::process::CommandExt;
    let f = JudgeFixture::new("live", false);
    f.stopped(false);
    let p = f.pending();
    let e = entry(&p);
    // Write the line directly: this is a control for the preexisting live-session gate,
    // so it must pass even before the CLI recognizes either verdict.
    let folder = PathBuf::from(format!("{}.orq", f.q.display()));
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("answers.jsonl"),format!("{}\n",json!({"v":2,"id":e["id"],"at_row":e["at_row"],"choice":"test_wrong","at":"2026-01-05T11:00:00.000Z","note":null,"judged":"a".repeat(64)}))).unwrap();
    let mut child = Command::new("/bin/sleep")
        .arg("30")
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = child.id();
    let gitdir = f.git(&["rev-parse", "--absolute-git-dir"]);
    let session = Path::new(&gitdir).join("orq/session.json");
    fs::create_dir_all(session.parent().unwrap()).unwrap();
    fs::write(
        &session,
        format!("{{\"v\":1,\"pgid\":{pid},\"phase\":\"green\"}}\n"),
    )
    .unwrap();
    let before = f.rows();
    let stash = f.git(&["stash", "list"]);
    let out = f.run();
    let _ = child.kill();
    let _ = child.wait();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(text(&out.stderr).contains(&format!("{pid}")));
    assert!(text(&out.stderr).contains("session"));
    assert_eq!(f.rows(), before);
    assert_eq!(f.git(&["stash", "list"]), stash);
    assert_eq!(f.read("red-count").trim(), "2");
    assert_eq!(f.read("green-count").trim(), "2");
}
