//! Item 141: pending reads committed repair state, without running tools that write.
#![allow(dead_code)]
include!("fixtures/me.rs");
include!("fixtures/pending_repaired_support.rs");
const ITEM: &str = "docs/items/item-901-w.md";
fn command(f: &Fixture, e: &Value) {
    assert_eq!(e["next"], next(f));
    assert_eq!(e["action"], "judge_test");
    assert_eq!(e["answers"], json!(["hold"]));
    assert_eq!(
        e["command"]["argv"],
        json!([
            Path::new(BIN).canonicalize().unwrap(),
            "run",
            f.c.project,
            "901",
            "--worktree",
            format!("--queue={}", f.q.display())
        ])
    );
}
#[test]
fn pending_prints_the_command_that_starts_the_green() {
    let f = Fixture::new("pending", "own", ITEM);
    let before = snapshot(&f.c.root);
    let shown = f.pending(false);
    let shown = text(&shown.stdout);
    let v = f.json();
    assert_eq!(v["schema"], "shipmaster-pending");
    assert_eq!(v["version"], 1);
    let golden: Value =
        serde_json::from_str(include_str!("fixtures/json-v1/shipmaster-pending.json")).unwrap();
    assert_eq!(
        v.as_object().unwrap().keys().collect::<Vec<_>>(),
        golden.as_object().unwrap().keys().collect::<Vec<_>>()
    );
    let e = entry(&v);
    assert_eq!(
        e.as_object().unwrap().keys().collect::<Vec<_>>(),
        golden["entries"][1]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>()
    );
    command(&f, e);
    let expected = format!(
        "  next: {}\n  run: {}\n",
        next(&f),
        e["command"]["text"].as_str().unwrap()
    );
    assert!(shown.contains(&expected), "{shown}");
    assert!(f.calls().is_empty());
    assert_eq!(snapshot(&f.c.root), before);
    resumed(&f, &f.printed(e["command"]["text"].as_str().unwrap()));
}
#[test]
fn the_command_waits_for_a_clean_tree() {
    let f = Fixture::new("dirty", "own", ITEM);
    let clean = f.json();
    f.c.write_at(&f.checkout, "tests/t.rs", "GREEN work\n");
    f.c.write("personal.txt", "leave this here\n");
    let v = f.json();
    assert_eq!(entry(&v), entry(&clean));
    let e = entry(&v);
    command(&f, e);
    assert!(f.calls().is_empty());
    let out = f.printed(e["command"]["text"].as_str().unwrap());
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains(&format!("the working tree on {BRANCH} has changes")),
        "{out:?}"
    );
    assert!(f.agent_starts().is_empty());
    let next = e["next"].as_str().unwrap();
    let stash = next
        .split("set them aside with ")
        .nth(1)
        .unwrap()
        .split("; then run")
        .next()
        .unwrap();
    ok(&f.printed(stash));
    assert_eq!(f.c.git_ok(&f.checkout, &["status", "--porcelain"]), "");
    assert_eq!(
        fs::read_to_string(f.c.project.join("personal.txt")).unwrap(),
        "leave this here\n"
    );
    let saved = f.c.git(&["stash", "list", "--format=%H"]);
    assert!(!saved.is_empty());
    resumed(&f, &f.printed(e["command"]["text"].as_str().unwrap()));
    assert_eq!(f.c.git(&["stash", "list", "--format=%H"]), saved);
}
#[test]
fn the_old_layout_gives_the_command_too() {
    let f = Fixture::new("old", "old", ITEM);
    let v = f.json();
    let e = entry(&v);
    command(&f, e);
    assert!(f.calls().is_empty());
    resumed(&f, &f.printed(e["command"]["text"].as_str().unwrap()));
}
#[test]
fn without_a_repair_at_the_head_nothing_changes() {
    for mode in [
        "own-red",
        "empty",
        "closed",
        "uncommitted-open",
        "other",
        "detached",
        "deleted",
        "none",
    ] {
        let f = Fixture::new(mode, if mode == "other" { "other" } else { "own" }, ITEM);
        match mode {
            "own-red" => {
                f.c.git_ok(&f.checkout, &["reset", "--hard", &f.own_red]);
            }
            "empty" => {
                f.c.git_ok(&f.checkout, &["commit", "--allow-empty", "-m", "later"]);
            }
            "closed" | "uncommitted-open" => {
                f.commit_lock("{\"state\":\"closed\"}\n");
                if mode == "uncommitted-open" {
                    f.c.write_at(&f.checkout, LP, "{\"state\":\"open\"}\n");
                }
            }
            "detached" => {
                f.c.git_ok(&f.checkout, &["switch", "--detach"]);
            }
            "deleted" => {
                fs::remove_dir_all(&f.checkout).unwrap();
            }
            "none" => {
                f.c.git(&["worktree", "remove", f.checkout.to_str().unwrap()]);
            }
            _ => {}
        }
        unchanged(entry(&f.json()));
        assert!(f.calls().is_empty(), "{mode}: {}", f.calls());
        assert!(f.agent_starts().is_empty());
    }
}
#[test]
fn a_lock_that_cannot_be_read_is_silent() {
    for body in ["not JSON\n", "[]\n", "{}\n", "{\"state\":\"mystery\"}\n"] {
        let f = Fixture::new("invalid", "own", ITEM);
        f.commit_lock(body);
        let out = f.pending(true);
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        unchanged(entry(&v));
        assert!(f.calls().is_empty());
    }
}
#[test]
fn answer_is_as_before_after_a_repair() {
    let f = Fixture::new("answer", "own", ITEM);
    let v = f.json();
    let e = entry(&v);
    let id = e["id"].as_str().unwrap();
    let retry = f.answer(id, "retry");
    assert_eq!(retry.status.code(), Some(1));
    assert_eq!(
        text(&retry.stderr),
        format!(
            "shipmaster refused: {id} takes no answer retry\nWhy: its action is judge_test; retry answers only a rerun or pr_stage entry, and hold only a rerun, pr_stage or judge_test entry\nNext: do what its next line in shipmaster pending {} says\n",
            f.q.display()
        )
    );
    ok(&f.answer(id, "hold"));
    let held = f.json();
    let e = entry(&held);
    assert_eq!(e["held"], true);
    command(&f, e);
    assert!(f.calls().is_empty());
}
