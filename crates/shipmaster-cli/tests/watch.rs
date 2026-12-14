#![cfg(unix)]
include!("fixtures/me.rs");

#[path = "fixtures/watch_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::symlink;
use std::process::{Child, Command};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use support::*;

#[test]
fn pages_walk_the_whole_history_in_seq_order() {
    let w = W::new("pages");
    for (name, role, ns) in [
        ("1-red.jsonl", "red", vec![1, 2, 4, 7]),
        ("2-draft.jsonl", "draft", vec![3, 5, 6]),
        ("3-green.jsonl", "green", vec![8, 9, 10]),
    ] {
        w.file(
            name,
            &ns.into_iter()
                .map(|n| with(start(n), "role", json!(role)))
                .collect::<Vec<_>>(),
        );
    }
    let mut after = "0".to_owned();
    for (i, want) in [
        vec![(1, 1), (2, 1)],
        vec![(3, 2), (4, 1)],
        vec![(5, 2), (6, 2)],
        vec![(7, 1), (8, 3)],
        vec![(9, 3), (10, 3)],
    ]
    .into_iter()
    .enumerate()
    {
        let d = w.json(&[&format!("--after={after}"), "--limit=2"]);
        assert_eq!(sessions_of(&d), want);
        assert_eq!(d["dropped_before"], Value::Null);
        assert_eq!(d["live"], false);
        assert_eq!(d["more"], i < 4);
        after = d["next"].as_str().unwrap().to_owned();
    }
    assert_eq!(after, "10");
    let empty = w.json(&["--after=10"]);
    assert_eq!(seqs(&empty), Vec::<u64>::new());
    assert_eq!(empty["next"], "10");
    assert_eq!(empty["more"], false);
    assert_eq!(empty["dropped_before"], Value::Null);
    let all = w.json(&[]);
    assert_eq!(seqs(&all), (1..=10).collect::<Vec<_>>());
    assert_eq!(
        all["events"][2],
        seen(with(start(3), "role", json!("draft")), 2)
    );
}

#[test]
fn a_gap_ends_a_page_and_names_dropped_before() {
    let w = W::new("gaps");
    w.file("2-red.jsonl", &[start(4), message(5, "five"), end(6, "ok")]);
    w.file(
        "3-green.jsonl",
        &[
            with(start(9), "role", json!("green")),
            with(end(10, "ok"), "role", json!("green")),
        ],
    );
    for (flags, seq, gap, more, next) in [
        (vec![], vec![4, 5, 6], json!(4), true, "6"),
        (vec!["--after=6"], vec![9, 10], json!(9), false, "10"),
        (vec!["--after=9"], vec![10], Value::Null, false, "10"),
        (
            vec!["--after=0", "--limit=2"],
            vec![4, 5],
            json!(4),
            true,
            "5",
        ),
        (
            vec!["--after=5", "--limit=2"],
            vec![6],
            Value::Null,
            true,
            "6",
        ),
        (
            vec!["--after=6", "--limit=2"],
            vec![9, 10],
            json!(9),
            false,
            "10",
        ),
    ] {
        let d = w.json(&flags);
        assert_eq!(seqs(&d), seq, "{flags:?}");
        assert_eq!(d["dropped_before"], gap, "{flags:?}");
        assert_eq!(d["more"], more);
        assert_eq!(d["next"], next);
    }
}

#[test]
fn a_cursor_past_the_kept_history_starts_again() {
    let w = W::new("restart");
    w.file("1-red.jsonl", &first_three());
    let d = w.json(&["--after=50"]);
    assert_eq!(seqs(&d), [1, 2, 3]);
    assert_eq!(d["next"], "3");
    assert_eq!(d["dropped_before"], Value::Null);
    let d = w.json(&["--after=3"]);
    assert!(seqs(&d).is_empty());
    assert_eq!(d["next"], "3");
    assert_eq!(d["dropped_before"], Value::Null);
    fs::remove_dir_all(&w.dir).unwrap();
    let d = w.json(&["--after=50"]);
    assert!(seqs(&d).is_empty());
    assert_eq!(d["next"], "0");
    assert_eq!(d["dropped_before"], Value::Null);
    // A restarted history may itself have dropped events; count that gap from zero.
    w.file("2-red.jsonl", &[start(4), end(5, "ok")]);
    let d = w.json(&["--after=50"]);
    assert_eq!(seqs(&d), [4, 5]);
    assert_eq!(d["dropped_before"], 4);
}

#[test]
fn the_reader_keeps_only_whole_well_formed_lines() {
    let w = W::new("lines");
    let mut missing = start(9);
    missing.as_object_mut().unwrap().remove("summary");
    let clean = message(2, "a kept message");
    let forged = with(
        with(clean.clone(), "raw", json!("TOOL-OUTPUT-BODY")),
        "session",
        json!(99),
    );
    w.file(
        "1-red.jsonl",
        &[
            start(1),
            with(start(9), "seq", json!(0)),
            with(start(9), "seq", json!("9")),
            missing,
            with(start(9), "truncated", json!("no")),
            with(start(9), "model", json!(7)),
            forged,
            json!([1, 2]),
        ],
    );
    w.append("1-red.jsonl", &json!("not json"));
    // A literal malformed line and a complete JSON value without its newline.
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .append(true)
        .open(w.dir.join("1-red.jsonl"))
        .unwrap();
    write!(f, "not json\n{}", start(3)).unwrap();
    for name in [
        "2-red.jsonl",
        "2-red.jsonl.tmp",
        "notes.jsonl",
        "x-red.jsonl",
    ] {
        w.file(name, &[message(2, "duplicate must lose")]);
    }
    let d = w.json(&[]);
    assert_eq!(d["events"], json!([seen(start(1), 1), seen(clean, 1)]));
    assert_eq!(d["more"], false);
    fs::remove_dir_all(&w.dir).unwrap();
    w.file("1-draft.jsonl", &[draft(1)]);
    assert_eq!(w.json(&[])["events"], json!([seen(draft(1), 1)]));
}

#[test]
fn a_fifo_or_a_link_in_the_events_folder_never_blocks_or_redirects() {
    let w = W::new("special-files");
    w.file("3-red.jsonl", &[start(5), end(6, "ok")]);
    assert!(
        Command::new("/usr/bin/mkfifo")
            .arg(w.dir.join("1-red.jsonl"))
            .status()
            .unwrap()
            .success()
    );
    let outside = w.c.root.join("outside.jsonl");
    fs::write(&outside, format!("{}\n", start(1))).unwrap();
    symlink(&outside, w.dir.join("2-red.jsonl")).unwrap();
    let before = fs::read(&outside).unwrap();
    let began = Instant::now();
    let out = finish(
        w.command(&[w.q.to_str().unwrap(), "p1", "901", "--json"])
            .spawn()
            .unwrap(),
        Duration::from_secs(15),
    );
    success(&out);
    assert!(began.elapsed() < Duration::from_secs(15));
    let d: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(seqs(&d), [5, 6]);
    assert_eq!(d["dropped_before"], 5);
    assert_eq!(fs::read(outside).unwrap(), before);
}

fn refusal(w: &W, flags: &[&str], code: &str, why: &str, want: &str, args: Value) {
    let out = w.watch(flags);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(text(&out.stderr), format!("{want}\n"));
    let mut flags = flags.to_vec();
    flags.push("--json");
    let out = w.watch(&flags);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stderr.is_empty());
    let d: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(d["schema"], concat!(json_name!(), "-error"));
    assert_eq!(d["version"], 1);
    assert_eq!(d["command"], "watch");
    assert_eq!(d["code"], code);
    assert_eq!(d["why"], why);
    assert_eq!(d["text"], want);
    assert_eq!(d["args"], args);
}

#[test]
fn an_events_folder_that_is_a_link_or_a_file_is_refused() {
    let w = W::new("bad-folders");
    let outside = w.c.root.join("outside/p1-901");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("1-red.jsonl"), format!("{}\n", start(1))).unwrap();
    fs::create_dir_all(&w.folder).unwrap();
    let events = w.folder.join("events");
    for mode in 0..3 {
        let (path, detail) = match mode {
            0 => {
                symlink(outside.parent().unwrap(), &events).unwrap();
                (events.clone(), "is a symlink")
            }
            1 => {
                fs::remove_file(&events).unwrap();
                fs::create_dir(&events).unwrap();
                symlink(&outside, &w.dir).unwrap();
                (w.dir.clone(), "is a symlink")
            }
            _ => {
                fs::remove_file(&w.dir).unwrap();
                fs::write(&w.dir, "not a folder").unwrap();
                (w.dir.clone(), "is not a folder")
            }
        };
        let why = format!("{} {detail}", path.display());
        let want = format!(
            "{me} refused: the events of p1 901 in {} cannot be read\nWhy: {why}\nNext: check {}: {me} writes it during a --queue run and never follows a link there",
            w.q.display(),
            w.dir.display(),
            me = me!()
        );
        refusal(
            &w,
            &[],
            "events_unreadable",
            &why,
            &want,
            json!({"file":w.q,"project":"p1","item":"901"}),
        );
    }
}

#[test]
fn an_unknown_project_or_a_bad_queue_file_is_an_orq_error() {
    let w = W::new("refusals");
    let want = format!(
        "{me} refused: project p9 is not in queue file {}\nWhy: {me} watch reads the events of a project the queue file names, and it names p1\nNext: name one of its projects, or add p9 to the queue file\n",
        w.q.display(),
        me = me!()
    );
    for flags in [vec![], vec!["--follow"]] {
        let mut args = vec![w.q.to_str().unwrap(), "p9", "901"];
        args.extend(flags);
        let out = w.orq(&args);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty());
        assert_eq!(text(&out.stderr), want);
    }
    let out = w.orq(&[w.q.to_str().unwrap(), "p9", "901", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stderr.is_empty());
    let d: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(d["command"], "watch");
    assert_eq!(d["code"], "watch_project_unknown");
    assert_eq!(d["text"], want.trim_end_matches('\n'));
    assert_eq!(d["args"], json!({"file":w.q,"project":"p9"}));
    fs::remove_file(&w.q).unwrap();
    for code in ["queue_file_missing", "queue_file_invalid"] {
        if code == "queue_file_invalid" {
            fs::write(&w.q, "[queue]\nnow = [\"p1 901\"]\n").unwrap();
        }
        let out = w.watch(&["--json"]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stderr.is_empty());
        let d: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(d["command"], "watch");
        assert_eq!(d["code"], code);
    }
    assert!(!w.folder.exists());
}

#[test]
fn bad_arguments_are_usage_errors() {
    let w = W::new("usage");
    let q = w.q.to_str().unwrap();
    let mut cases = vec![
        vec![],
        vec![q],
        vec![q, "p1"],
        vec![q, "p1", "901", "extra"],
        vec![q, "p1", "../901"],
        vec![q, "p1", "Item"],
    ];
    for flags in [
        vec!["--after=-1"],
        vec!["--after=x"],
        vec!["--after="],
        vec!["--after=1", "--after=2"],
        vec!["--after=18446744073709551616"],
        vec!["--limit=0"],
        vec!["--limit=1001"],
        vec!["--limit=+5"],
        vec!["--follow", "--limit=5"],
        vec!["--follow", "--follow"],
        vec!["--since=1"],
    ] {
        let mut a = vec![q, "p1", "901"];
        a.extend(flags);
        cases.push(a);
    }
    for args in cases {
        let out = w.orq(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        assert!(out.stdout.is_empty());
        assert_eq!(text(&out.stderr), format!("{USAGE}\n"), "{args:?}");
        let mut args = args;
        args.push("--json");
        usage_json(w.orq(&args));
    }
    usage_json(w.watch(&["--follow", "--json"]));
    assert!(!w.folder.exists());
}
fn usage_json(out: std::process::Output) {
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let d: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(d["schema"], concat!(json_name!(), "-error"));
    assert_eq!(d["version"], 1);
    assert_eq!(d["code"], "usage");
    assert_eq!(d["command"], "watch");
    assert_eq!(d["text"], USAGE);
}

#[test]
fn the_text_view_lists_the_events_and_the_next_command() {
    let w = W::new("text");
    let out = w.watch(&[]);
    success(&out);
    assert_eq!(
        text(&out.stdout),
        concat!(me!(), " watch p1 901: not live\nno events\n")
    );
    w.file(
        "2-red.jsonl",
        &[
            message(4, "I will read the brief."),
            event(5, "tool", TOOL),
            end(6, "failed"),
        ],
    );
    let _held = w.hold();
    let out = w.watch(&["--limit=2"]);
    success(&out);
    assert_eq!(
        text(&out.stdout),
        format!(
            "{me} watch p1 901: live\nevents before seq 4 were dropped\n4 2026-12-13T10:00:04.000Z red message I will read the brief.\n5 2026-12-13T10:00:05.000Z red tool {TOOL}\nmore: {me} watch {} p1 901 --after=5\n",
            w.q.display(),
            me = me!()
        )
    );
}

// Kill and reap a follow process even if a line assertion fails.
struct Following(Option<Child>);
impl Drop for Following {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
#[test]
fn follow_prints_each_event_as_a_json_line_until_the_run_ends() {
    let w = W::new("follow-live");
    w.file("1-red.jsonl", &[start(1), message(2, "hello")]);
    let held = w.hold();
    let mut child = w
        .command(&[w.q.to_str().unwrap(), "p1", "901", "--follow", "--after=1"])
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut guard = Following(Some(child));
    let (tx, rx) = mpsc::channel();
    let reader = thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if tx.send(line.unwrap()).is_err() {
                break;
            }
        }
    });
    let line = rx
        .recv_timeout(Duration::from_secs(15))
        .expect("first event is flushed while live");
    assert_eq!(line, seen(message(2, "hello"), 1).to_string());
    w.append("1-red.jsonl", &end(3, "ok"));
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(15))
            .expect("new event is flushed"),
        seen(end(3, "ok"), 1).to_string()
    );
    assert!(
        guard.0.as_mut().unwrap().try_wait().unwrap().is_none(),
        "follow must wait while live"
    );
    drop(held);
    let out = finish(guard.0.take().unwrap(), Duration::from_secs(15));
    success(&out);
    reader.join().unwrap();
    assert!(rx.try_iter().next().is_none(), "no duplicated event");
}
#[test]
fn follow_with_no_run_prints_what_is_kept_and_ends() {
    let w = W::new("follow-ended");
    let out = w.watch(&["--follow"]);
    success(&out);
    assert!(out.stdout.is_empty());
    w.file("1-red.jsonl", &[start(1), end(2, "ok")]);
    let out = w.watch(&["--follow"]);
    success(&out);
    assert_eq!(
        text(&out.stdout),
        format!("{}\n{}\n", seen(start(1), 1), seen(end(2, "ok"), 1))
    );
}

#[test]
fn watch_runs_in_an_agent_session_and_writes_nothing() {
    let w = W::new("readonly");
    let args = [w.q.to_str().unwrap(), "p1", "901", "--json"];
    let read = || {
        let out = finish(
            w.command(&args).env("ORQ_SESSION", "901").spawn().unwrap(),
            Duration::from_secs(20),
        );
        success(&out);
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let q = fs::read(&w.q).unwrap();
    let d = read();
    assert_eq!(d["events"], json!([]));
    assert_eq!(d["live"], false);
    assert!(!w.folder.exists());
    w.file("1-red.jsonl", &[start(1)]);
    let _held = w.hold();
    let lock = w.folder.join("items/p1-901.lock");
    let before_lock = fs::read(&lock).unwrap();
    let before = fs::read(w.dir.join("1-red.jsonl")).unwrap();
    let d = read();
    assert_eq!(d["live"], true);
    assert_eq!(d["events"], json!([seen(start(1), 1)]));
    assert_eq!(fs::read(w.dir.join("1-red.jsonl")).unwrap(), before);
    assert_eq!(fs::read(lock).unwrap(), before_lock);
    assert_eq!(fs::read(&w.q).unwrap(), q);
    let names: Vec<_> = fs::read_dir(&w.dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["1-red.jsonl"]);
    assert!(!w.folder.join("journal.jsonl").exists());
}

#[test]
fn sessions_say_which_session_ended_runs_or_is_unknown() {
    let w = W::new("session-states");
    w.file(
        "1-draft.jsonl",
        &[with(draft(1), "at", json!("2026-12-13T08:00:01.000Z"))],
    );
    w.file("2-red.jsonl", &[start(2), end(3, "ok")]);
    w.file("3-green.jsonl", &[with(start(4), "role", json!("green"))]);
    w.file("4-green.jsonl", &[with(start(5), "role", json!("green"))]);
    let held = w.hold();
    let expected = |last| {
        json!([
            session(1, "draft", None, "unknown"),
            session(2, "red", Some(MODEL), "ended"),
            session(3, "green", Some(MODEL), "unknown"),
            session(4, "green", Some(MODEL), last)
        ])
    };
    let d = w.json(&[]);
    assert_eq!(d["live"], true);
    assert_eq!(d["sessions"], expected("running"));
    let d = w.json(&["--after=4", "--limit=1"]);
    assert_eq!(sessions_of(&d), [(5, 4)]);
    assert_eq!(d["sessions"], expected("running"));
    drop(held);
    let d = w.json(&[]);
    assert_eq!(d["live"], false);
    assert_eq!(d["sessions"], expected("unknown"));
    let held = w.hold_with("not a holder line\n");
    let d = w.json(&[]);
    assert_eq!(d["live"], true);
    assert_eq!(d["sessions"], expected("unknown"));
    drop(held);
    // Invalid event times cannot imply a running session; equality with since can.
    w.file(
        "4-green.jsonl",
        &[with(
            with(start(5), "role", json!("green")),
            "at",
            json!("not a timestamp"),
        )],
    );
    let _held = w.hold();
    assert_eq!(w.json(&[])["sessions"], expected("unknown"));
    w.file(
        "4-green.jsonl",
        &[with(
            with(start(5), "role", json!("green")),
            "at",
            json!(SINCE),
        )],
    );
    assert_eq!(w.json(&[])["sessions"], expected("running"));
}
