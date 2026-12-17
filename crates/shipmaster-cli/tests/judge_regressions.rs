//! Item 146: two states a verdict met wrongly before its correction. A push that fails after
//! git stored the entry names that entry, and a killed `test_right` GREEN is not followed by a
//! session when the open lock is not the one of the report's rows.
#![cfg(unix)]
#![allow(dead_code)]
include!("fixtures/me.rs");
include!("fixtures/judge_support.rs");
use std::os::unix::fs::PermissionsExt;

const OTHER_LOCK: &str = ".shipcraft/locks/0123456789ab.json";
const REPORT_STAGED: &str = "git add 'crates/demo/src/green.rs' orq-wrong-test.json";
const CODE_WRITTEN: &str = "printf 'GREEN_PRIVATE_%s\\n' \"$n\" > 'crates/demo/src/green.rs'\n";
const CONTINUES: &str = "if [ -f \"$root/continue\" ]";

/// Makes a folder writable again before the fixture removes its root.
struct Writable(PathBuf);
impl Drop for Writable {
    fn drop(&mut self) {
        if self.0.is_dir() {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        }
    }
}

fn edit_green(f: &JudgeFixture, from: &str, to: &str) {
    let path = f.c.root.join("bin/green-fake");
    let body = fs::read_to_string(&path).unwrap();
    assert!(body.contains(from), "{body}");
    fs::write(path, body.replace(from, to)).unwrap();
}

/// Root removes files from a folder it cannot write, so there the push would not fail.
fn folder_mode_is_ignored(f: &JudgeFixture) -> bool {
    let folder = f.c.root.join("tmp/mode-probe");
    let _writable = Writable(folder.clone());
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("file"), "x").unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    fs::remove_file(folder.join("file")).is_ok()
}

/// A git that does each `stash push` and, while `break-push` exists, then says it failed.
fn git_with_a_failing_push(f: &JudgeFixture) {
    let git = f.c.root.join("tools/git");
    fs::remove_file(&git).unwrap();
    let real = quote(&f.c.git_program);
    let flag = quote(&f.c.root.join("break-push"));
    fs::write(
        &git,
        format!(
            "#!/bin/sh\nif [ \"$1 $2\" = 'stash push' ] && [ -f {flag} ]; then\n {real} \"$@\" || exit 98\n echo 'the push broke after it stored' >&2\n exit 1\nfi\nexec {real} \"$@\"\n"
        ),
    )
    .unwrap();
    fs::set_permissions(git, fs::Permissions::from_mode(0o755)).unwrap();
}

/// The id of the only stash entry, which is shipmaster's for green attempt `k`.
fn only_stash(f: &JudgeFixture, k: u32) -> String {
    let list = f.git(&["stash", "list", "--format=%H%x09%gs"]);
    let (id, subject) = list.split_once('\t').expect("one stash entry");
    assert_eq!(
        subject,
        format!(
            "On {BRANCH}: {}: item 002 green {k} set aside for a wrong-test repair",
            me!()
        )
    );
    id.to_owned()
}

/// A refusal's text without what differs between two projects and two attempts.
fn plain(f: &JudgeFixture, out: &Output, k: u32, stash: &str) -> String {
    text(&out.stderr)
        .replace(f.c.root.to_str().unwrap(), "<root>")
        .replace(stash, "<stash>")
        .replace(&format!("green-{k}.json"), "green-<k>.json")
        .replace(&format!("green {k} set aside"), "green <k> set aside")
}

/// The run whose push failed after git stored the entry: it names the entry, which holds the
/// GREEN's work, and starts no repair RED.
fn names_the_stored_entry(f: &JudgeFixture, out: &Output, k: u32, reds: &str) -> String {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stash = only_stash(f, k);
    let err = text(&out.stderr);
    assert!(
        err.contains("git stash push failed during the wrong-test repair"),
        "{err}"
    );
    assert!(
        err.contains(&format!("the GREEN's work is in stash {stash} (\"On ")),
        "{err}"
    );
    assert!(!err.contains("still in the working tree"), "{err}");
    assert_eq!(
        f.git(&["show", &format!("{stash}:{CODE}")]),
        format!("GREEN_PRIVATE_{k}")
    );
    assert_eq!(f.read("red-count").trim(), reds);
    assert_eq!(f.read("green-count").trim(), k.to_string());
    plain(f, out, k, &stash)
}

#[test]
fn a_push_that_fails_after_it_stored_names_the_entry() {
    // Shipmaster's own repair after a first report: the text to match.
    let own = JudgeFixture::new("push-own", false);
    git_with_a_failing_push(&own);
    fs::write(own.c.root.join("break-push"), "").unwrap();
    let out = own.run();
    let expected = names_the_stored_entry(&own, &out, 1, "1");

    let f = JudgeFixture::new("push-verdict", false);
    git_with_a_failing_push(&f);
    f.stopped(false);
    take(&f, "test_wrong", false);
    let rows = f.rows();
    let flag = f.c.root.join("break-push");
    fs::write(&flag, "").unwrap();
    let out = f.run();
    assert_eq!(names_the_stored_entry(&f, &out, 2, "2"), expected);
    assert_eq!(f.rows(), rows);

    // Nothing was lost: the next run uses the entry and the same answer.
    fs::remove_file(flag).unwrap();
    let stash = only_stash(&f, 2);
    fs::write(f.c.root.join("continue"), "").unwrap();
    let out = f.run();
    assert!(
        text(&out.stdout).contains(&format!("{}: restored: stash {stash}\n", me!())),
        "{out:?}"
    );
    assert_eq!(f.read("red-count").trim(), "3");
    assert!(f.read("red-3.status").is_empty());
    assert!(f.read("green-3.status").contains(CODE));
    assert_eq!(f.git(&["stash", "list"]), "");
}

#[test]
fn a_folder_git_cannot_empty_leaves_the_entry_named() {
    let mut refusals = vec![];
    for k in [1, 2] {
        let f = JudgeFixture::new("read-only", false);
        if folder_mode_is_ignored(&f) {
            eprintln!("skipped: this user removes files from a read-only folder");
            return;
        }
        let locked = f.wt.join("read-only");
        let _writable = Writable(locked.clone());
        edit_green(
            &f,
            CODE_WRITTEN,
            &format!(
                "{CODE_WRITTEN} if [ \"$n\" = {k} ]; then mkdir read-only; echo work > read-only/file; chmod 555 read-only; fi\n"
            ),
        );
        let rows = if k == 1 {
            None
        } else {
            f.stopped(false);
            take(&f, "test_wrong", false);
            Some(f.rows())
        };
        let out = f.run();
        refusals.push(names_the_stored_entry(&f, &out, k, &k.to_string()));
        if let Some(rows) = rows {
            assert_eq!(f.rows(), rows);
        }
        // The folder git could not empty is still there, and the entry has its file too.
        assert!(locked.join("file").is_file());
        let saved = format!("{}^3:read-only/file", only_stash(&f, k));
        assert_eq!(f.git(&["show", &saved]), "work");
    }
    assert_eq!(refusals[0], refusals[1]);
}

/// The rows up to the start of green attempt `k`, as a run killed in that session leaves
/// them, with another lock in the GREEN rows before it.
fn killed_against_another_lock(f: &JudgeFixture, k: u32) -> Vec<Value> {
    let mut rows = f.rows();
    let green = |row: &Value| row["phase"] == "green" && row["kind"] == "start";
    let at = rows
        .iter()
        .position(|row| green(row) && row["attempt"] == k)
        .unwrap();
    assert_eq!(rows[at]["answer"]["choice"], "test_right");
    rows.truncate(at + 1);
    for row in rows[..at].iter_mut().filter(|row| green(row)) {
        row["lock"] = json!(OTHER_LOCK);
    }
    rows
}

fn write_rows(f: &JudgeFixture, rows: &[Value]) {
    let lines: String = rows.iter().map(|row| format!("{row}\n")).collect();
    f.c.write(".git/orq/journal.jsonl", &lines);
}

/// What a run with no queue file, so with no answer, says before the killed GREEN started.
fn refusal_with_no_verdict(f: &JudgeFixture, killed: &[Value]) -> String {
    let before = &killed[..killed.len() - 1];
    write_rows(f, before);
    let out = f.output(&["run", f.c.project.to_str().unwrap(), "002", "--worktree"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(f.rows(), before);
    let err = text(&out.stderr).to_owned();
    assert!(
        err.contains(&format!(
            "as a wrong test against lock {OTHER_LOCK}, and the open lock is now {LOCK}"
        )),
        "{err}"
    );
    write_rows(f, killed);
    err
}

/// The killed rows and the one `interrupted` end the first run after the kill adds.
fn only_closed(f: &JudgeFixture, killed: &[Value]) {
    let rows = f.rows();
    assert_eq!(rows.len(), killed.len() + 1, "{rows:#?}");
    assert_eq!(rows[..killed.len()], *killed);
    assert_eq!(rows[killed.len()]["kind"], "end");
    assert_eq!(rows[killed.len()]["result"], "interrupted");
}

#[test]
fn a_killed_test_right_green_meets_the_guard_on_another_lock() {
    let f = JudgeFixture::new("other-lock", false);
    // GREENs that only report, then one that does nothing: the tree is clean.
    edit_green(&f, CODE_WRITTEN, "");
    edit_green(&f, REPORT_STAGED, "git add orq-wrong-test.json");
    edit_green(
        &f,
        CONTINUES,
        "if [ \"$n\" -ge 3 ]; then :; elif [ -f \"$root/continue\" ]",
    );
    f.stopped(false);
    take(&f, "test_right", true);
    let _ = f.run();
    let note = shipmaster_core::PendingNote::new(NOTE).unwrap().block();
    assert!(f.read("green-3.input").ends_with(&note));
    assert_eq!(f.git(&["status", "--porcelain"]), "");

    let killed = killed_against_another_lock(&f, 3);
    let expected = refusal_with_no_verdict(&f, &killed);
    for run in 1..=3 {
        let out = f.run();
        assert_eq!(f.read("green-count").trim(), "3", "run {run}: {out:?}");
        assert_eq!(f.read("red-count").trim(), "2", "run {run}: {out:?}");
        assert_eq!(out.status.code(), Some(1), "run {run}: {out:?}");
        assert_eq!(text(&out.stderr), expected, "run {run}");
        only_closed(&f, &killed);
    }
}

#[test]
fn the_queue_starts_no_session_there_after_a_restored_stash() {
    let f = JudgeFixture::new("other-lock-stash", true);
    // The GREEN of the verdict drops the work it got back, so the tree is clean.
    edit_green(
        &f,
        CONTINUES,
        "if [ \"$n\" -ge 2 ]; then git reset -q --hard; elif [ -f \"$root/continue\" ]",
    );
    f.stopped(true);
    let stash = only_stash(&f, 1);
    take(&f, "test_right", false);
    let out = f.run();
    assert!(
        text(&out.stdout).contains(&format!("{}: restored: stash {stash}\n", me!())),
        "{out:?}"
    );
    assert_eq!(f.git(&["status", "--porcelain"]), "");

    let killed = killed_against_another_lock(&f, 2);
    let expected = refusal_with_no_verdict(&f, &killed);
    assert!(
        expected.contains(&format!("stash {stash} is no longer in git stash list")),
        "{expected}"
    );
    let _ = f.queue();
    assert_eq!(f.read("green-count").trim(), "2");
    let log = fs::read_to_string(format!("{}.orq/logs/p1-002.log", f.q.display())).unwrap();
    assert!(log.contains(&expected), "{log}");
    only_closed(&f, &killed);
    for run in 2..=3 {
        let out = f.run();
        assert_eq!(text(&out.stderr), expected, "run {run}");
        only_closed(&f, &killed);
    }
    assert_eq!(f.read("green-count").trim(), "2");
    assert_eq!(f.read("red-count").trim(), "2");
}
