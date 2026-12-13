#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::events::{EVENTS_MAX_AGE, clean};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc,
    thread,
    time::{Duration, SystemTime},
};
use support::Case;
fn folder(c: &Case) -> PathBuf {
    c.root.join("q.toml.orq")
}
fn events(c: &Case) -> PathBuf {
    folder(c).join("events")
}
fn write(c: &Case, key: &str, name: &str) -> PathBuf {
    let p = events(c).join(key).join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, "kept bytes").unwrap();
    p
}
fn names(p: &Path) -> Vec<String> {
    let mut result: Vec<_> = fs::read_dir(p)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    result.sort();
    result
}
fn later(days: u64, hours: u64) -> SystemTime {
    SystemTime::now() + Duration::from_secs((days * 24 + hours) * 3600)
}
#[test]
fn clean_removes_each_done_items_folder_and_keeps_the_others() {
    let c = Case::new("122-done");
    for name in [
        "1-red.jsonl",
        "2-green.jsonl",
        "2-green.jsonl.tmp",
        "notes.txt",
    ] {
        write(&c, "p1-901", name);
    }
    for key in ["p1-902", "p2-901"] {
        write(&c, key, "1-red.jsonl");
    }
    let outside = folder(&c).join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("1-red.jsonl"), "outside").unwrap();
    clean(
        &folder(&c),
        &[
            "p1-901",
            "p1-903",
            "../outside",
            "",
            ".",
            "..",
            "..\\outside",
        ]
        .map(str::to_owned),
        SystemTime::now(),
    );
    assert_eq!(names(&events(&c)), ["p1-902", "p2-901"]);
    for key in ["p1-902", "p2-901"] {
        assert_eq!(
            fs::read_to_string(events(&c).join(key).join("1-red.jsonl")).unwrap(),
            "kept bytes"
        );
    }
    assert_eq!(
        fs::read_to_string(outside.join("1-red.jsonl")).unwrap(),
        "outside"
    );
}
#[test]
fn clean_removes_session_files_older_than_seven_days() {
    assert_eq!(EVENTS_MAX_AGE, Duration::from_secs(7 * 24 * 3600));
    let c = Case::new("122-age");
    let all = [
        "1-red.jsonl",
        "2-green.jsonl",
        "2-green.jsonl.tmp",
        "notes.jsonl",
        "x-red.jsonl",
        "3-.jsonl",
    ];
    for name in all {
        write(&c, "p1-903", name);
    }
    write(&c, "p1-904", "1-red.jsonl");
    // Fix each mtime so the exact seven-day boundary is deterministic too.
    let now = SystemTime::now();
    for key in ["p1-903", "p1-904"] {
        for name in names(&events(&c).join(key)) {
            fs::File::open(events(&c).join(key).join(name))
                .unwrap()
                .set_modified(now)
                .unwrap();
        }
    }
    clean(
        &folder(&c),
        &[],
        now + Duration::from_secs((6 * 24 + 23) * 3600),
    );
    assert_eq!(names(&events(&c).join("p1-903")).len(), 6);
    assert!(events(&c).join("p1-904").is_dir());
    clean(&folder(&c), &[], now + EVENTS_MAX_AGE);
    assert_eq!(names(&events(&c).join("p1-903")).len(), 6);
    assert!(events(&c).join("p1-904").is_dir());
    clean(
        &folder(&c),
        &[],
        now + EVENTS_MAX_AGE + Duration::from_secs(3600),
    );
    assert_eq!(
        names(&events(&c).join("p1-903")),
        ["3-.jsonl", "notes.jsonl", "x-red.jsonl"]
    );
    assert_eq!(names(&events(&c)), ["p1-903"]);
}
#[test]
fn clean_never_follows_a_link() {
    let c = Case::new("122-links");
    let outside = c.root.join("outside");
    fs::create_dir_all(outside.join("p1-901")).unwrap();
    let target = outside.join("p1-901/1-red.jsonl");
    fs::write(&target, "outside bytes").unwrap();
    fs::create_dir_all(folder(&c)).unwrap();
    symlink(&outside, events(&c)).unwrap();
    clean(&folder(&c), &["p1-901".into()], later(8, 0));
    assert!(fs::symlink_metadata(events(&c)).unwrap().is_symlink());
    assert_eq!(fs::read_to_string(&target).unwrap(), "outside bytes");
    fs::remove_file(events(&c)).unwrap();
    fs::create_dir(events(&c)).unwrap();
    symlink(outside.join("p1-901"), events(&c).join("p1-905")).unwrap();
    write(&c, "p1-906", "notes.txt");
    symlink(&target, events(&c).join("p1-906/1-red.jsonl")).unwrap();
    clean(&folder(&c), &["p1-905".into()], later(8, 0));
    assert!(
        fs::symlink_metadata(events(&c).join("p1-905"))
            .unwrap()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(target).unwrap(), "outside bytes");
    assert_eq!(names(&events(&c).join("p1-906")), ["notes.txt"]);
}
#[test]
fn clean_never_blocks_on_a_fifo() {
    let c = Case::new("122-fifo");
    for key in ["p1-907", "p1-908"] {
        fs::create_dir_all(events(&c).join(key)).unwrap();
        for name in ["1-red.jsonl", "1-red.jsonl.tmp"] {
            assert!(
                Command::new("mkfifo")
                    .arg(events(&c).join(key).join(name))
                    .status()
                    .unwrap()
                    .success()
            );
        }
    }
    let folder = folder(&c);
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        clean(&folder, &["p1-907".into()], later(8, 0));
        tx.send(()).unwrap();
    });
    rx.recv_timeout(Duration::from_secs(30))
        .expect("clean must not open or block on a FIFO");
    handle.join().unwrap();
    assert!(names(&events(&c)).is_empty());
}
#[test]
fn clean_never_fails() {
    let c = Case::new("122-errors");
    clean(&folder(&c), &[], later(8, 0));
    fs::create_dir_all(folder(&c)).unwrap();
    fs::write(events(&c), "not a directory").unwrap();
    clean(&folder(&c), &[], later(8, 0));
    assert_eq!(fs::read_to_string(events(&c)).unwrap(), "not a directory");
    fs::remove_file(events(&c)).unwrap();
    let file = write(&c, "p1-909", "1-red.jsonl");
    let dir = file.parent().unwrap();
    fs::set_permissions(dir, fs::Permissions::from_mode(0o500)).unwrap();
    clean(&folder(&c), &["p1-909".into()], later(8, 0));
    let kept = fs::read_to_string(&file);
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(kept.unwrap(), "kept bytes");
}
