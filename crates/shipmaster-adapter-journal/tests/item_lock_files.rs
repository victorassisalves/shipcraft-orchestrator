//! Item 027: real descriptors, shared readers, kept holder text and independent takes.
use serde_json::{Value, json};
use shipmaster_adapter_journal::ItemLockFiles;
use shipmaster_core::{
    Areas, ItemHolder, ItemLockGuard, ItemLockState, ItemLockTake, ItemLocks, Timestamp, ToolError,
};
use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Barrier,
    atomic::{AtomicUsize, Ordering},
};

fn t0() -> Timestamp {
    Timestamp::from_unix_millis(1796565787120)
}
fn t1() -> Timestamp {
    Timestamp::from_unix_millis(1796565800000)
}
fn areas() -> Areas {
    Areas::named(&["slots", "cli"])
}
struct Case {
    root: PathBuf,
    f: PathBuf,
}
impl Case {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item027-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let f = root.join("q.toml.orq");
        fs::create_dir(&f).unwrap();
        Self { root, f }
    }
    fn items(&self) -> PathBuf {
        self.f.join("items")
    }
    fn path(&self) -> PathBuf {
        self.items().join("p1-901.lock")
    }
    fn locks(&self) -> ItemLockFiles {
        ItemLockFiles::new(&self.f)
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this case");
    }
}
fn line(pid: u32, project: &str, id: &str, a: &str, since: Timestamp) -> String {
    format!(
        "{}\n",
        json!({"v":1,"pid":pid,"project":project,"id":id,"areas":a,"since":since.to_string()})
    )
}
fn hold(path: &Path) -> File {
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    f.try_lock().unwrap();
    f
}
fn read_lock(path: &Path) -> File {
    let f = File::open(path).unwrap();
    f.try_lock_shared().unwrap();
    f
}
fn fail(d: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: "item lock".into(),
        detail: d.into(),
    }
}
fn take(s: &ItemLockFiles, p: &str, i: &str, a: &Areas, t: Timestamp) -> ItemLockGuard {
    match s.take(p, i, a, t) {
        Ok(ItemLockTake::Taken(g)) => {
            assert_eq!(
                g.path(),
                s.folder().join("items").join(format!("{p}-{i}.lock"))
            );
            g
        }
        other => panic!("expected Taken: {other:?}"),
    }
}
fn text(path: &Path, pid: u32, p: &str, i: &str, a: &str, t: Timestamp) {
    let bytes = fs::read(path).unwrap();
    assert_eq!(bytes.first(), Some(&b'{'));
    assert_eq!(bytes.last(), Some(&b'\n'));
    assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1);
    assert!(!bytes.contains(&b'\r'));
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        json!({"v":1,"pid":pid,"project":p,"id":i,"areas":a,"since":t.to_string()})
    );
}
fn held(result: Result<ItemLockTake, ToolError>, path: &Path, expected: Option<ItemHolder>) {
    match result {
        Ok(ItemLockTake::Held { path: p, holder }) => {
            assert_eq!(p, path);
            assert_eq!(holder, expected);
        }
        other => panic!("expected Held: {other:?}"),
    }
}
fn error(result: Result<ItemLockTake, ToolError>, d: impl Into<String>) {
    assert_eq!(result.err(), Some(fail(d)));
}
fn holder(pid: u32, a: Areas, t: Timestamp) -> ItemHolder {
    ItemHolder::new(pid, "p1", "901", a, t)
}

#[test] // AC 6
fn validates_folder_names_and_areas_before_touching_files() {
    let c = Case::new();
    let s = c.locks();
    assert_eq!(s.folder(), c.f);
    struct RelativeCleanup(PathBuf);
    impl Drop for RelativeCleanup {
        fn drop(&mut self) {
            if self.0.exists() {
                fs::remove_dir_all(&self.0).unwrap();
            }
        }
    }
    let relative = Path::new("orq-027-relative.orq");
    assert!(!relative.exists());
    let cleanup = RelativeCleanup(relative.into());
    let r = ItemLockFiles::new(relative);
    error(
        r.take("p1", "901", &areas(), t0()),
        "item lock folder orq-027-relative.orq is not absolute",
    );
    assert_eq!(
        r.probe("p1", "901"),
        Err(fail(
            "item lock folder orq-027-relative.orq is not absolute"
        ))
    );
    assert!(!relative.exists());
    drop(cleanup);
    for p in [
        "P1".into(),
        "p_1".into(),
        "".into(),
        "-p".into(),
        "p".repeat(41),
        "p\n1".into(),
    ] {
        let d = format!(
            "project name {} is not 1 to 40 of a to z, 0 to 9 and -, starting with a letter or digit",
            p.escape_debug()
        );
        error(s.take(&p, "901", &areas(), t0()), &d);
        assert_eq!(s.probe(&p, "901"), Err(fail(d)));
    }
    for i in ["9-1".into(), "".into(), "_9".into(), "9".repeat(41)] {
        let d = format!(
            "item id {} is not 1 to 40 of a to z, 0 to 9 and _, starting with a letter or digit",
            i.escape_debug()
        );
        error(s.take("p1", &i, &areas(), t0()), &d);
        assert_eq!(s.probe("p1", &i), Err(fail(d)));
    }
    for a in ["Cli".into(), "_cli".into(), "a".repeat(41)] {
        error(
            s.take("p1", "901", &Areas::named(&[&a]), t0()),
            format!(
                "area {} is not 1 to 40 of a to z, 0 to 9, - and _, starting with a letter or digit",
                a.escape_debug()
            ),
        );
    }
    assert!(!c.items().exists());
}
#[test] // AC 7
fn creates_private_items_folder_and_exact_text_but_not_missing_parents() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<ItemLockFiles>();
    let c = Case::new();
    let s = c.locks();
    let _g = take(&s, "p1", "901", &areas(), t0());
    assert_eq!(
        fs::metadata(c.items()).unwrap().permissions().mode() & 0o777,
        0o700
    );
    text(
        &c.path(),
        std::process::id(),
        "p1",
        "901",
        "cli,slots",
        t0(),
    );
    let _g2 = take(&s, "p2", "901", &Areas::whole(), t0());
    text(
        &c.items().join("p2-901.lock"),
        std::process::id(),
        "p2",
        "901",
        "*",
        t0(),
    );
    let mut names: Vec<_> = fs::read_dir(c.items())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["p1-901.lock", "p2-901.lock"]);
    let c2 = Case::new();
    fs::remove_dir(&c2.f).unwrap();
    match c2.locks().take("p1", "901", &areas(), t0()) {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "item lock");
            assert!(
                detail.starts_with(&format!("cannot create {}/items: ", c2.f.display())),
                "{detail}"
            );
        }
        other => panic!("expected create error: {other:?}"),
    }
    assert!(!c2.f.exists());
}
#[test] // AC 8
fn independent_instances_exclude_each_other_without_changing_text() {
    let c = Case::new();
    let x = c.locks();
    let y = c.locks();
    let _g = take(&x, "p1", "901", &areas(), t0());
    let b = fs::read(c.path()).unwrap();
    let h = holder(std::process::id(), areas(), t0());
    held(
        y.take("p1", "901", &Areas::whole(), t1()),
        &c.path(),
        Some(h.clone()),
    );
    assert_eq!(fs::read(c.path()).unwrap(), b);
    assert_eq!(
        y.probe("p1", "901"),
        Ok(Some(ItemLockState::new(true, Some(h))))
    );
    assert_eq!(fs::read(c.path()).unwrap(), b);
}
#[test] // AC 9
fn foreign_malformed_and_oversize_text_has_no_holder_but_extra_keys_are_ignored() {
    let c = Case::new();
    let s = c.locks();
    fs::create_dir(c.items()).unwrap();
    let valid = line(4242, "p1", "901", "cli", t0());
    let value: Value = serde_json::from_str(&valid).unwrap();
    let mut cases: Vec<(Vec<u8>, Option<ItemHolder>)> = vec![
        (vec![], None),
        (b"garbage".to_vec(), None),
        (valid.trim_end().as_bytes().to_vec(), None),
    ];
    for (key, v) in [
        ("v", json!(2)),
        ("v", json!(1.0)),
        ("project", json!("p2")),
        ("id", json!("902")),
        ("areas", json!("")),
        ("areas", json!("Cli")),
        ("areas", json!("cli,,slots")),
        ("pid", json!(1)),
        ("pid", json!(2147483648_u64)),
        ("pid", json!(4242.0)),
        ("since", json!("yesterday")),
    ] {
        let mut v2 = value.clone();
        v2[key] = v;
        cases.push((format!("{v2}\n").into_bytes(), None));
    }
    for (key, _) in value.as_object().unwrap() {
        let mut v2 = value.clone();
        v2.as_object_mut().unwrap().remove(key);
        cases.push((format!("{v2}\n").into_bytes(), None));
    }
    for bytes in [
        format!("{valid}\n").into_bytes(),
        valid.replace('\n', "\r\n").into_bytes(),
        format!(" {valid}").into_bytes(),
        valid.replace("}\n", "} \n").into_bytes(),
        b"\xff\n".to_vec(),
    ] {
        cases.push((bytes, None));
    }
    let mut extra = value.clone();
    extra["x"] = json!(1);
    cases.push((
        format!("{extra}\n").into_bytes(),
        Some(holder(4242, Areas::named(&["cli"]), t0())),
    ));
    let mut sorted = value.clone();
    sorted["areas"] = json!("slots,cli,cli");
    cases.push((
        format!("{sorted}\n").into_bytes(),
        Some(holder(4242, areas(), t0())),
    ));
    // Exactly 4096 bytes is valid; the next byte invalidates even otherwise valid JSON.
    let mut padded = value.clone();
    padded["x"] = json!("");
    let base_len = format!("{padded}\n").len();
    padded["x"] = json!("x".repeat(4096 - base_len));
    let bytes = format!("{padded}\n").into_bytes();
    assert_eq!(bytes.len(), 4096);
    cases.push((bytes, Some(holder(4242, Areas::named(&["cli"]), t0()))));
    padded["x"] = json!("x".repeat(4097 - base_len));
    cases.push((format!("{padded}\n").into_bytes(), None));
    for (bytes, expected) in cases {
        fs::write(c.path(), &bytes).unwrap();
        let g = hold(&c.path());
        held(
            s.take("p1", "901", &areas(), t0()),
            &c.path(),
            expected.clone(),
        );
        assert_eq!(
            s.probe("p1", "901"),
            Ok(Some(ItemLockState::new(true, expected))),
            "text: {:?}",
            String::from_utf8_lossy(&bytes)
        );
        assert_eq!(fs::read(c.path()).unwrap(), bytes);
        drop(g);
    }
}
#[test] // AC 10
fn release_preserves_text_and_resume_rewrites_the_whole_file() {
    let c = Case::new();
    let s = c.locks();
    let g = take(&s, "p1", "901", &areas(), t0());
    let b1 = fs::read(c.path()).unwrap();
    drop(g);
    assert_eq!(fs::read(c.path()).unwrap(), b1);
    assert_eq!(
        s.probe("p1", "901"),
        Ok(Some(ItemLockState::new(
            false,
            Some(holder(std::process::id(), areas(), t0()))
        )))
    );
    drop(hold(&c.path()));
    let g = take(&s, "p1", "901", &Areas::whole(), t1());
    text(&c.path(), std::process::id(), "p1", "901", "*", t1());
    let b2 = fs::read(c.path()).unwrap();
    assert!(b2.len() < b1.len());
    drop(g);
    assert_eq!(fs::read(c.path()).unwrap(), b2);
}
#[test] // AC 11
fn shared_reader_is_read_not_held_and_next_take_succeeds() {
    let c = Case::new();
    let s = c.locks();
    drop(take(&s, "p1", "901", &areas(), t0()));
    let b = fs::read(c.path()).unwrap();
    let r = read_lock(&c.path());
    match s.take("p1", "901", &Areas::whole(), t1()) {
        Ok(ItemLockTake::Read { path }) => assert_eq!(path, c.path()),
        other => panic!("expected Read: {other:?}"),
    }
    assert_eq!(fs::read(c.path()).unwrap(), b);
    assert_eq!(
        s.probe("p1", "901"),
        Ok(Some(ItemLockState::new(
            false,
            Some(holder(std::process::id(), areas(), t0()))
        )))
    );
    assert_eq!(fs::read(c.path()).unwrap(), b);
    drop(r);
    let _g = take(&s, "p1", "901", &Areas::whole(), t1());
}
#[test] // AC 12
fn probe_creates_nothing_and_never_rewrites_a_held_file() {
    let c2 = Case::new();
    fs::remove_dir(&c2.f).unwrap();
    let s2 = c2.locks();
    assert_eq!(s2.folder(), c2.f);
    assert!(!c2.f.exists());
    assert_eq!(s2.probe("p1", "901"), Ok(None));
    assert!(!c2.f.exists());
    let c = Case::new();
    let s = c.locks();
    assert_eq!(s.probe("p1", "901"), Ok(None));
    assert!(!c.items().exists());
    fs::create_dir(c.items()).unwrap();
    assert_eq!(s.probe("p1", "901"), Ok(None));
    assert!(!c.path().exists());
    let x = c.locks();
    let _g = take(&x, "p1", "901", &areas(), t0());
    let b = fs::read(c.path()).unwrap();
    let state = s.probe("p1", "901").unwrap().unwrap();
    assert!(state.held());
    assert_eq!(fs::read(c.path()).unwrap(), b);
}
#[test] // AC 13
fn symlink_and_directory_lock_paths_are_refused() {
    let c = Case::new();
    let s = c.locks();
    fs::create_dir(c.items()).unwrap();
    let target = c.root.join("elsewhere");
    symlink(&target, c.path()).unwrap();
    for directory in [false, true] {
        if directory {
            fs::remove_file(c.path()).unwrap();
            fs::create_dir(c.path()).unwrap();
        }
        error(
            s.take("p1", "901", &areas(), t0()),
            format!("cannot take {}: not a regular file", c.path().display()),
        );
        assert_eq!(
            s.probe("p1", "901"),
            Err(fail(format!(
                "cannot read {}: not a regular file",
                c.path().display()
            )))
        );
        assert!(!target.exists());
    }
}
#[test] // AC 14
fn simultaneous_threads_return_one_guard_and_one_held_without_early_release() {
    let c = Case::new();
    let barrier = Arc::new(Barrier::new(2));
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let b = barrier.clone();
            let f = c.f.clone();
            std::thread::spawn(move || {
                let s = ItemLockFiles::new(&f);
                b.wait();
                s.take("p1", "901", &areas(), t0())
            })
        })
        .collect();
    let results: Vec<_> = threads
        .into_iter()
        .map(|t| t.join().unwrap().unwrap())
        .collect();
    let mut taken = 0;
    let mut held_count = 0;
    for result in &results {
        match result {
            ItemLockTake::Taken(g) => {
                taken += 1;
                assert_eq!(g.path(), c.path());
            }
            ItemLockTake::Held { path, holder } => {
                held_count += 1;
                assert_eq!(path, &c.path());
                if let Some(h) = holder {
                    assert_eq!(h.pid(), std::process::id());
                }
            }
            other => panic!("expected Taken or Held: {other:?}"),
        }
    }
    assert_eq!((taken, held_count), (1, 1));
}
