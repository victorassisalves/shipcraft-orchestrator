//! Item 135: status keeps the journal's items after they leave the queue file.
#![cfg(unix)]
include!("fixtures/me.rs");
#[path = "fixtures/unlisted_support.rs"]
#[allow(dead_code)]
mod fixture;
use fixture::*;
use serde_json::{Value, json};
use std::fs;

#[test]
fn a_merged_item_taken_out_of_the_file_stays_done() {
    let f = Fixture::new("done", &["901", "902"]);
    let mut rows = attempt("901", "green", 1);
    rows.extend([merged("901"), closed("902", "pr", "21")]);
    f.journal(&rows);
    let before = f.json("status");
    queue(&f, &[], 4);
    let after = f.json("status");
    assert_eq!(after["entries"].as_array().unwrap().len(), 2);
    for id in ["901", "902"] {
        let mut want = entry(&before, id).clone();
        assert_eq!(want["listed"], true);
        want["listed"] = json!(false);
        want["list"] = json!("unlisted");
        assert_eq!(entry(&after, id), &want);
        assert_eq!(want["state"], "done");
        let item = after["projects"][0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == id)
            .unwrap();
        assert_eq!(item["title"], "w");
        fs::remove_file(f.p1.join(format!("docs/items/item-{id}-w.md"))).unwrap();
    }
    assert_eq!(entry(&after, "902")["closure"], closure("pr", "21"));
    let missing = f.json("status");
    for i in missing["projects"][0]["items"].as_array().unwrap() {
        assert_eq!(i.get("title"), Some(&Value::Null));
    }
}
#[test]
fn the_text_view_counts_unlisted_done_items() {
    let f = Fixture::new("text", &["901", "902", "903", "904", "905"]);
    queue(&f, &["901"], 4);
    let mut rows = attempt("901", "green", 1);
    rows.push(merged("901"));
    rows.extend(attempt("903", "green", 1));
    let mut interrupted = attempt("905", "red", 1);
    interrupted[1]["result"] = json!("interrupted");
    interrupted[1]["exit"] = Value::Null;
    rows.extend(interrupted);
    f.journal(&rows);
    assert!(
        !f.lines("status", &[])
            .iter()
            .any(|line| line.starts_with("unlisted:"))
    );
    rows.extend([merged("902"), closed("904", "pr", "21")]);
    f.journal(&rows);
    let lines = f.lines("status", &[]);
    assert_eq!(
        &lines[3..],
        [
            "now p1 901: done; areas a901; last green 1 ok".to_owned(),
            "unlisted p1 903: waits for a person: green ended ok; areas a903; last green 1 ok"
                .to_owned(),
            "unlisted p1 905: waits: not in the queue file; areas a905; last red 1 interrupted"
                .to_owned(),
            format!(
                "unlisted: 2 done; {} status {} --json lists them",
                me!(),
                f.q.display()
            ),
            concat!("stale base: not checked; ", me!(), " status never fetches").to_owned(),
        ]
    );
}
#[test]
fn the_text_view_is_unchanged_when_every_item_is_listed() {
    let f = Fixture::new("listed", &["901", "902"]);
    let mut rows = attempt("901", "green", 1);
    rows.extend([merged("901"), closed("902", "pr", "21")]);
    f.journal(&rows);
    f.status_is(
        0,
        &[
            "now p1 901: done; areas a901; last green 1 ok",
            "now p1 902: done, closed by migration (pr 21); areas a902",
        ],
    );
}
#[test]
fn an_unlisted_wait_is_not_answered() {
    let f = Fixture::new("answer", &["903"]);
    f.journal(&attempt("903", "green", 1));
    queue(&f, &[], 4);
    let v = f.json("status");
    assert_eq!(entry(&v, "903")["state"], "waits_for_person");
    assert_eq!(entry(&v, "903")["listed"], false);
    assert_eq!(f.json("pending")["entries"], json!([]));
    assert_eq!(f.lines("pending", &[]), f.none());
    let before = snapshot(&f.c.root);
    let id = "p1/903/ok_end/green-1";
    let out = f.orq_raw("answer", &[id, "retry"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    let q = f.q.display();
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        format!(
            "{me} refused: {id} is not a wait {me} pending lists for {q}\nWhy: {me} pending {q} lists no entry with this id now; an entry leaves the list when its wait ends, and a new journal row gives it a new id\nNext: run {me} pending {q} and answer an id it lists\n",
            me = me!()
        )
    );
    assert_eq!(snapshot(&f.c.root), before);
}
fn shared_area(f: &Fixture) {
    f.c.write_at(
        &f.p1,
        "docs/items/item-901-w.md",
        "# Item 901: w\n\nArea: a903\n",
    );
}
#[test]
fn journal_items_hold_no_slot_and_no_area() {
    let f = Fixture::new("journal-wip", &["901", "903"]);
    shared_area(&f);
    queue(&f, &["901"], 1);
    f.journal(&attempt("903", "green", 1));
    let v = f.json("status");
    assert_eq!(v["limits"]["wip"]["used"], 0);
    assert_eq!(v["projects"][0]["in_progress"], json!([]));
    assert_eq!(entry(&v, "901")["state"], "can_start");
}
#[test]
fn an_unlisted_kept_worktree_still_holds_its_slot() {
    let f = Fixture::new("kept", &["901", "903"]);
    shared_area(&f);
    queue(&f, &["901"], 1);
    f.journal(&attempt("903", "green", 1));
    kept(&f, "903");
    let v = f.json("status");
    assert_eq!(v["limits"]["wip"]["used"], 1);
    assert_eq!(entry(&v, "901")["reason"], "area_held");
    assert_eq!(entry(&v, "903")["state"], "waits_for_person");
    assert_eq!(entry(&v, "903")["listed"], false);
}
#[test]
fn a_running_item_taken_out_of_the_file_still_runs() {
    let f = Fixture::new("running", &["903"]);
    f.journal(&attempt("903", "green", 1));
    let path = f.c.root.join("queues/q.toml.orq/items/p1-903.lock");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("{}\n",json!({"v":1,"pid":4242,"project":"p1","id":"903","areas":"a903","since":"2026-12-16T12:00:00.000Z"}))).unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    held.try_lock().unwrap();
    let before = f.json("status");
    assert_eq!(entry(&before, "903")["state"], "running");
    queue(&f, &[], 4);
    let after = f.json("status");
    assert_eq!(after["limits"]["wip"]["used"], 1);
    assert_eq!(entry(&after, "903")["state"], "running");
    assert_eq!(entry(&after, "903")["listed"], false);
}
#[test]
fn a_project_that_cannot_be_read_has_no_unlisted_entry() {
    let f = Fixture::new("unread", &["901", "903"]);
    queue(&f, &["901"], 4);
    f.journal(&attempt("903", "green", 1));
    let path = f.p1.join(".git/orq/journal.jsonl");
    use std::io::Write;
    writeln!(
        fs::OpenOptions::new().append(true).open(path).unwrap(),
        "not a journal row"
    )
    .unwrap();
    let v = f.json("status");
    assert_eq!(v["entries"].as_array().unwrap().len(), 1);
    assert_eq!(entry(&v, "901")["reason"], "project_unread");
}
#[test]
fn reading_unlisted_items_writes_nothing() {
    let f = Fixture::new("readonly", &["903"]);
    f.journal(&attempt("903", "green", 1));
    queue(&f, &[], 4);
    let warm =
        f.c.clean_command(&f.c.git_program, &f.p1)
            .env("TMPDIR", f.c.root.join("tmp"))
            .arg("--version")
            .output()
            .unwrap();
    assert!(warm.status.success());
    let before = snapshot(&f.c.root);
    let lines = f.lines("status", &[]);
    assert_eq!(snapshot(&f.c.root), before);
    let v = f.json("status");
    assert_eq!(snapshot(&f.c.root), before);
    f.orq("pending", &[]);
    assert_eq!(snapshot(&f.c.root), before);
    assert_eq!(entry(&v, "903")["listed"], false);
    assert!(lines.iter().any(|l| l.starts_with("unlisted p1 903:")));
}
