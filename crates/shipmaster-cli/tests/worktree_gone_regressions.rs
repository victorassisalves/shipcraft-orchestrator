//! Item 151: a merge wait whose worktree cannot be used takes no change, and an item that
//! stopped keeps its answers when its worktree's folder is gone.
#![allow(dead_code)]
include!("fixtures/me.rs");
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};
use support::Case;
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const B: &str = "item/901-w";
const U: &str = "https://example.invalid/pull/13";
const T0: &str = "2026-01-05T10:00:00.000Z";
const T1: &str = "2026-01-05T10:05:00.000Z";
const WAIT: &str = "p1/901/merge_wait";
const STOPPED: &str = "p1/901/ok_end/green-1";
struct Fixture {
    c: Case,
    q: PathBuf,
    folder: PathBuf,
    wt: PathBuf,
}
impl Fixture {
    /// Item 901 after a good GREEN, with its branch checked out in its worktree.
    fn new(name: &str) -> Self {
        let c = Case::new(name);
        c.init();
        for dir in ["queues", "tmp"] {
            fs::create_dir(c.root.join(dir)).unwrap();
        }
        c.write("README.md", "baseline\n");
        c.write(
            "docs/items/item-901-w.md",
            "# Item 901: w\n\nLane: mechanical\nArea: a\n",
        );
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "baseline"]);
        let q = c.root.join("queues/q.toml");
        fs::write(
            &q,
            format!(
                "[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 901\"]\n",
                json!(c.project)
            ),
        )
        .unwrap();
        for (name, body) in [
            (
                "shipcraft",
                r#"[ "$1" = report ] || exit 97
printf '{"schema":"shipcraft-report","version":1,"locks":[],"prs":[],"fixes":[]}\n'"#,
            ),
            ("gh", "exit 97"),
        ] {
            let p = c.root.join("bin").join(name);
            fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let wt = PathBuf::from(format!("{}.orq/item-901", c.project.display()));
        c.git(&["worktree", "add", wt.to_str().unwrap(), "-b", B]);
        c.write_at(&wt, "README.md", "green\n");
        c.git_ok(&wt, &["add", "--all"]);
        c.git_ok(&wt, &["commit", "-m", "green"]);
        let start = json!({"v":1,"kind":"start","item":"901","phase":"green","attempt":1,"agent":"claude","model":null,"effort":null,"at":T0,"pack":"none","red_commit":null,"lock":null});
        let end = json!({"v":1,"kind":"end","item":"901","phase":"green","attempt":1,"at":T1,"result":"ok","exit":0,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null});
        c.write(".git/orq/journal.jsonl", &format!("{start}\n{end}\n"));
        let folder = c.root.join("queues/q.toml.orq");
        Self { c, q, folder, wt }
    }
    /// A run that waits for the merge of PR #13, for as long as the file is held.
    fn waits(&self) -> File {
        let head = self.c.git(&["rev-parse", &format!("refs/heads/{B}")]);
        fs::create_dir_all(self.folder.join("logs")).unwrap();
        fs::write(self.folder.join("logs/p1-901.log"), format!("shipmaster: pr #13 {U} at {head}\nshipmaster: waiting for your merge of PR #13 (shipcraft merge 13, or the button on {U}); shipmaster never merges\n")).unwrap();
        let p = self.folder.join("items/p1-901.lock");
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, format!("{}\n", json!({"v":1,"pid":std::process::id(),"project":"p1","id":"901","areas":"a","since":T1,"step":"merge_wait"}))).unwrap();
        let file = OpenOptions::new().read(true).write(true).open(p).unwrap();
        file.try_lock().unwrap();
        file
    }
    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        cmd.env("PATH", self.c.child_path())
            .env("TMPDIR", self.c.root.join("tmp"))
            .args(args);
        cmd
    }
    /// The only entry of `pending --json`.
    fn entry(&self) -> Value {
        let out = self
            .cmd(&["pending", self.q.to_str().unwrap(), "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
        let entries = doc["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 1, "{doc}");
        entries[0].clone()
    }
    fn answer(&self, id: &str, choice: &str, note: Option<&str>) -> Output {
        let mut cmd = self.cmd(&["answer", self.q.to_str().unwrap(), id, choice, "--json"]);
        let Some(note) = note else {
            return cmd.output().unwrap();
        };
        let mut child = cmd
            .arg("--note")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // A refusal can come before the note is read.
        let _ = child.stdin.take().unwrap().write_all(note.as_bytes());
        child.wait_with_output().unwrap()
    }
    /// What happens to the worktree's folder behind git's back.
    fn lose(&self, how: &str) {
        match how {
            "deleted" => fs::remove_dir_all(&self.wt).unwrap(),
            "moved" => fs::rename(&self.wt, self.c.root.join("elsewhere")).unwrap(),
            "file" => {
                fs::remove_dir_all(&self.wt).unwrap();
                fs::write(&self.wt, "not a folder\n").unwrap();
            }
            "symlink" => {
                let to = self.c.root.join("elsewhere");
                fs::rename(&self.wt, &to).unwrap();
                symlink(to, &self.wt).unwrap();
            }
            _ => panic!("{how}"),
        }
    }
    fn lock_worktree(&self) {
        self.c.git(&["worktree", "lock", self.wt.to_str().unwrap()]);
    }
    /// Whether git lists the item's worktree as prunable.
    fn prunable(&self) -> bool {
        let list = self.c.git(&["worktree", "list", "--porcelain"]);
        list.split("\n\n")
            .find(|record| record.contains(&format!("branch refs/heads/{B}")))
            .expect("git still lists the worktree")
            .lines()
            .any(|line| line.starts_with("prunable"))
    }
    fn takes_a_change(&self) {
        let entry = self.entry();
        assert_eq!(entry["id"], WAIT);
        assert_eq!(entry["action"], "merge");
        assert_eq!(
            entry["accepts"],
            json!([{"choice":"change","note":"required","to":"agent"}])
        );
    }
    fn takes_no_change(&self) {
        let entry = self.entry();
        assert_eq!(entry["id"], WAIT);
        assert_eq!(entry["action"], "merge");
        assert_eq!(entry["accepts"], json!([]));
        for note in [None, Some("Please make the change.")] {
            let out = self.answer(WAIT, "change", note);
            assert_eq!(out.status.code(), Some(1), "{note:?}: {out:?}");
            let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(doc["code"], "answer_choice_not_taken", "{note:?}: {doc}");
        }
        assert!(!self.folder.join("answers.jsonl").exists());
    }
}
fn cases(rows: impl IntoIterator<Item = &'static str>, check: impl Fn(&str)) {
    let mut failed = vec![];
    for row in rows {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(row))).is_err() {
            failed.push(row);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
#[test]
fn a_merge_wait_whose_worktree_is_prunable_takes_no_change() {
    cases(["deleted", "moved", "file"], |how| {
        let f = Fixture::new(how);
        let _held = f.waits();
        f.takes_a_change();
        f.lose(how);
        assert!(f.prunable());
        f.takes_no_change();
    });
}
#[test]
fn a_merge_wait_whose_locked_worktree_lost_its_folder_takes_no_change() {
    cases(["deleted", "moved", "file", "symlink"], |how| {
        let f = Fixture::new(how);
        let _held = f.waits();
        f.lock_worktree();
        f.takes_a_change();
        f.lose(how);
        assert!(!f.prunable());
        if how == "symlink" {
            // The control: the folder is reached through the symlink.
            f.takes_a_change();
        } else {
            f.takes_no_change();
        }
    });
}
#[test]
fn a_stopped_item_whose_worktree_folder_is_gone_still_takes_a_retry_with_a_note() {
    let f = Fixture::new("stopped");
    let before = f.entry();
    assert_eq!(before["id"], STOPPED);
    assert_eq!(before["action"], "pr_stage");
    assert_eq!(
        before["accepts"],
        json!([{"choice":"retry","note":"optional","to":"agent"}])
    );
    f.lose("deleted");
    assert!(f.prunable());
    assert_eq!(f.entry(), before);
    let out = f.answer(STOPPED, "retry", Some("Please look again."));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
}
