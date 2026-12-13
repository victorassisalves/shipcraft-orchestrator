include!("../../shipmaster-cli/tests/fixtures/me.rs");

use serde_json::{Value, json};
use shipmaster_adapter_journal::JournalFiles;
use shipmaster_core::*;
use std::fs::{self, OpenOptions, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
const ID: &str = "00000000-0000-0000-0000-000000000000";
struct Case {
    root: PathBuf,
}
impl Case {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item012-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
    fn dir(&self, name: &str) -> PathBuf {
        let p = self.root.join(name);
        fs::create_dir(&p).unwrap();
        p
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this case's folder");
    }
}
fn t(n: u64) -> Timestamp {
    Timestamp::from_unix_millis(1796565787119 + n)
}
fn role(codex: bool) -> Role {
    Role {
        agent: if codex { "codex" } else { "claude" }.into(),
        model: codex.then(|| "gpt-6.1-sol".into()),
        effort: codex.then(|| "medium".into()),
    }
}
fn start(item: &str, phase: Phase, at: u64) -> JournalRow {
    JournalRow::Start(AttemptStart::new(
        AttemptKey::new(item, phase, 1),
        &role(phase == Phase::Red),
        t(at),
        "none",
    ))
}
fn rows() -> Vec<JournalRow> {
    vec![
        start("002", Phase::Red, 1),
        JournalRow::End(
            AttemptEnd::new(
                AttemptKey::new("002", Phase::Red, 1),
                t(2),
                AttemptResult::Ok,
            )
            .with_session(
                &SessionEnd::new(Some(0), false)
                    .with_session_id(ID)
                    .with_tokens(Tokens::new(181037, 154368, 0, 868, 143)),
            )
            .with_lock(L)
            .with_red_commit(Sha::parse(R).unwrap()),
        ),
        start("901", Phase::Green, 3),
        JournalRow::End(
            AttemptEnd::new(
                AttemptKey::new("901", Phase::Green, 1),
                t(4),
                AttemptResult::Failed,
            )
            .with_session(&SessionEnd::new(None, true).with_cost_usd(0.5826468)),
        ),
        JournalRow::Start(
            AttemptStart::new(
                AttemptKey::new("002", Phase::Green, 1),
                &role(false),
                t(5),
                "none",
            )
            .with_red_commit(Sha::parse(R).unwrap())
            .with_lock(L),
        ),
    ]
}
fn start_json(item: &str, phase: &str, at: u64) -> Value {
    let codex = phase == "red";
    json!({"v":1,"kind":"start","item":item,"phase":phase,"attempt":1,"agent":if codex{"codex"}else{"claude"},"model":if codex{Some("gpt-6.1-sol")}else{None},"effort":if codex{Some("medium")}else{None},"at":t(at).to_string(),"pack":"none","red_commit":null,"lock":null})
}
fn end_json(item: &str, phase: &str, at: u64, result: &str) -> Value {
    json!({"v":1,"kind":"end","item":item,"phase":phase,"attempt":1,"at":t(at).to_string(),"result":result,"exit":null,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null})
}
fn values() -> Vec<Value> {
    let mut red = end_json("002", "red", 2, "ok");
    red["exit"] = json!(0);
    red["session"] = json!(ID);
    red["tokens"] =
        json!({"input":181037,"cache_read":154368,"cache_write":0,"output":868,"reasoning":143});
    red["red_commit"] = json!(R);
    red["lock"] = json!(L);
    let mut failed = end_json("901", "green", 4, "failed");
    failed["timed_out"] = json!(true);
    failed["cost_usd"] = json!(0.5826468);
    let mut green = start_json("002", "green", 5);
    green["red_commit"] = json!(R);
    green["lock"] = json!(L);
    vec![
        start_json("002", "red", 1),
        red,
        start_json("901", "green", 3),
        failed,
        green,
    ]
}
fn path(d: &Path) -> PathBuf {
    d.join("orq/journal.jsonl")
}
fn read_values(p: &Path) -> Vec<Value> {
    let text = fs::read_to_string(p).unwrap();
    assert!(text.is_empty() || text.ends_with('\n'));
    text.lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn write_lines(d: &Path, lines: &[String]) -> PathBuf {
    fs::create_dir_all(d.join("orq")).unwrap();
    let p = path(d);
    fs::write(&p, lines.join("\n")).unwrap();
    p
}
fn failed<T: std::fmt::Debug>(r: Result<T, ToolError>, what: &str, prefix: &str, contains: &str) {
    match r {
        Err(ToolError::Failed { what: w, detail }) => {
            assert_eq!(w, what);
            assert!(detail.starts_with(prefix), "{detail:?}");
            assert!(detail.contains(contains), "{detail:?}");
        }
        other => panic!("expected {what} failure, got {other:?}"),
    }
}
#[test] // AC 9
fn open_creates_empty_journal_reopens_and_append_requires_open() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<JournalFiles>();
    let c = Case::new("open");
    let d = c.dir("common");
    let p = path(&d);
    let want = JournalRead::new(p.to_str().unwrap(), vec![], vec![]);
    assert_eq!(JournalFiles::new().open(&d).unwrap(), want);
    assert!(d.join("orq").is_dir());
    assert_eq!(fs::read(&p).unwrap(), b"");
    assert_eq!(JournalFiles::new().open(&d).unwrap(), want);
    assert_eq!(
        JournalFiles::new().append(&rows()[0]),
        Err(ToolError::Failed {
            what: "journal append".into(),
            detail: "the journal is not open".into()
        })
    );
}
#[test] // AC 10
fn schema_writes_exact_values_roundtrips_all_fields_and_ignores_extra_keys() {
    let c = Case::new("schema");
    let d = c.dir("common");
    let j = JournalFiles::new();
    j.open(&d).unwrap();
    let rows = rows();
    for row in &rows {
        j.append(row).unwrap();
    }
    assert_eq!(read_values(&path(&d)), values());
    assert_eq!(
        JournalFiles::new().open(&d).unwrap(),
        JournalRead::new(path(&d).to_str().unwrap(), rows.clone(), vec![])
    );
    let d2 = c.dir("extra");
    let mut v = values()[0].clone();
    v["note"] = json!("x");
    write_lines(&d2, &[v.to_string(), String::new()]);
    let got = JournalFiles::new().open(&d2).unwrap();
    assert_eq!(got.rows(), &rows[..1]);
    assert!(got.skipped().is_empty());
}
#[test] // AC 11
fn repeated_kind_and_key_write_and_read_once_first_end_wins() {
    let c = Case::new("duplicates");
    let d = c.dir("common");
    let j = JournalFiles::new();
    j.open(&d).unwrap();
    let r = rows();
    j.append(&r[0]).unwrap();
    j.append(&r[0]).unwrap();
    assert_eq!(read_values(&path(&d)), values()[..1]);
    j.append(&r[1]).unwrap();
    j.append(&JournalRow::End(AttemptEnd::new(
        r[1].key().clone(),
        t(9),
        AttemptResult::Refused,
    )))
    .unwrap();
    assert_eq!(read_values(&path(&d)), values()[..2]);
    let d2 = c.dir("duplicate-read");
    let line = values()[2].to_string();
    let p = write_lines(&d2, &[line.clone(), line, String::new()]);
    let j = JournalFiles::new();
    let read = j.open(&d2).unwrap();
    assert_eq!(read.rows(), &r[2..3]);
    assert!(read.skipped().is_empty());
    let before = fs::read(&p).unwrap();
    j.append(&r[2]).unwrap();
    assert_eq!(fs::read(&p).unwrap(), before);
}
fn assert_tail(p: &Path, before: &[u8], want: &Value) {
    let bytes = fs::read(p).unwrap();
    assert!(bytes.starts_with(before));
    let tail = &bytes[before.len()..];
    assert_eq!(tail.first(), Some(&b'\n'));
    let text = std::str::from_utf8(&tail[1..]).unwrap();
    assert!(text.ends_with('\n'));
    assert_eq!(text.lines().count(), 1);
    assert_eq!(serde_json::from_str::<Value>(text).unwrap(), *want);
}
#[test] // AC 12
fn unreadable_lines_are_numbered_and_every_append_separates_a_torn_tail() {
    let c = Case::new("torn");
    let d = c.dir("common");
    let v = values();
    let r = rows();
    let mut zero = v[1].clone();
    zero["v"] = json!(0);
    let mut phase = v[1].clone();
    phase["phase"] = json!("blue");
    let mut time = v[1].clone();
    time["at"] = json!("2026-12-06T14:03:07Z");
    let p = write_lines(
        &d,
        &[
            v[0].to_string(),
            "not json".into(),
            zero.to_string(),
            phase.to_string(),
            time.to_string(),
            String::new(),
            v[2].to_string(),
            "{\"v\":1,\"kind\":\"end\",\"item\":\"9".into(),
        ],
    );
    let before = fs::read(&p).unwrap();
    let j = JournalFiles::new();
    let got = j.open(&d).unwrap();
    assert_eq!(got.rows(), [r[0].clone(), r[2].clone()]);
    assert_eq!(got.skipped(), [2, 3, 4, 5, 8]);
    j.append(&r[3]).unwrap();
    assert_tail(&p, &before, &v[3]);
    OpenOptions::new()
        .append(true)
        .open(&p)
        .unwrap()
        .write_all(b"{\"v\":1,\"kind\":\"st")
        .unwrap();
    let before = fs::read(&p).unwrap();
    let s4 = start("903", Phase::Green, 6);
    j.append(&s4).unwrap();
    assert_tail(&p, &before, &start_json("903", "green", 6));
    let j = JournalFiles::new();
    let got = j.open(&d).unwrap();
    assert_eq!(got.rows(), [r[0].clone(), r[2].clone(), r[3].clone(), s4]);
    assert_eq!(got.skipped(), [2, 3, 4, 5, 8, 10]);
    let before = fs::read(&p).unwrap();
    j.append(&start("904", Phase::Green, 7)).unwrap();
    let bytes = fs::read(&p).unwrap();
    assert!(bytes.starts_with(&before));
    let tail = &bytes[before.len()..];
    assert_ne!(tail.first(), Some(&b'\n'));
    assert!(tail.ends_with(b"\n"));
    assert_eq!(std::str::from_utf8(tail).unwrap().lines().count(), 1);
    assert_eq!(
        serde_json::from_slice::<Value>(tail).unwrap(),
        start_json("904", "green", 7)
    );
}
#[test] // AC 13
fn bad_paths_and_newer_schema_refuse_without_changing_existing_journal() {
    let c = Case::new("errors");
    let d = c.root.join("file");
    fs::write(&d, "file").unwrap();
    failed(
        JournalFiles::new().open(&d),
        "journal",
        &format!("cannot open {}: ", path(&d).display()),
        "Not a directory",
    );
    let folder = c.dir("folder");
    fs::create_dir_all(path(&folder)).unwrap();
    failed(
        JournalFiles::new().open(&folder),
        "journal",
        "cannot open ",
        "Is a directory",
    );
    let newer = c.dir("newer");
    let mut v = values()[1].clone();
    v["v"] = json!(2);
    let p = write_lines(
        &newer,
        &[values()[0].to_string(), v.to_string(), String::new()],
    );
    let before = fs::read(&p).unwrap();
    assert_eq!(
        JournalFiles::new().open(&newer),
        Err(ToolError::Failed {
            what: "journal".into(),
            detail: format!(
                "line 2 of {} was written by a newer {me} (v 2)",
                p.display(),
                me = me!()
            )
        })
    );
    assert_eq!(fs::read(p).unwrap(), before);
    let g = c.root.join("git-file");
    fs::write(&g, "file").unwrap();
    failed(
        JournalFiles::new().acquire(&g, "901", t(1)),
        "run lock",
        &format!("cannot take {}: ", g.join("orq/run.lock").display()),
        "Not a directory",
    );
}
#[test] // AC 14
fn kernel_lock_excludes_other_opens_validates_holder_and_release_empties_text() {
    let c = Case::new("lock");
    let g = c.dir("git");
    let g2 = c.dir("other-git");
    let k = g.join("orq/run.lock");
    let a = JournalFiles::new();
    let b = JournalFiles::new();
    let other = JournalFiles::new();
    assert_eq!(a.acquire(&g, "901", t(1)).unwrap(), None);
    let before = fs::read(&k).unwrap();
    assert_eq!(
        read_values(&k),
        [json!({"v":1,"pid":std::process::id(),"item":"901","since":t(1).to_string()})]
    );
    assert_eq!(
        b.acquire(&g, "902", t(2)).unwrap(),
        Some(
            RunHolder::new(k.to_str().unwrap())
                .with_pid(std::process::id())
                .with_item("901")
                .with_since(t(1))
        )
    );
    assert_eq!(fs::read(&k).unwrap(), before);
    let own = OpenOptions::new().read(true).write(true).open(&k).unwrap();
    assert!(matches!(own.try_lock(), Err(TryLockError::WouldBlock)));
    drop(own);
    assert_eq!(other.acquire(&g2, "903", t(3)).unwrap(), None);
    let invalid = vec![
        "partial".into(),
        json!({"v":1,"pid":7,"item":"a\nb","since":t(1).to_string()}).to_string(),
        json!({"v":1,"pid":0,"item":"901","since":t(1).to_string()}).to_string(),
        json!({"v":1,"pid":7,"item":"","since":t(1).to_string()}).to_string(),
        json!({"v":1,"pid":7,"item":"901","since":"2026-12-06T14:03:07Z"}).to_string(),
    ];
    for text in invalid {
        let bytes = if text == "partial" {
            text.clone()
        } else {
            format!("{text}\n")
        };
        fs::write(&k, &bytes).unwrap();
        assert_eq!(
            b.acquire(&g, "902", t(2)).unwrap(),
            Some(RunHolder::new(k.to_str().unwrap())),
            "{text}"
        );
        assert_eq!(fs::read_to_string(&k).unwrap(), bytes);
    }
    a.release();
    assert!(k.exists());
    assert!(fs::read(&k).unwrap().is_empty());
    assert_eq!(b.acquire(&g, "902", t(2)).unwrap(), None);
    assert_eq!(
        read_values(&k),
        [json!({"v":1,"pid":std::process::id(),"item":"902","since":t(2).to_string()})]
    );
    b.release();
    fs::write(
        &k,
        format!(
            "{}\n",
            json!({"v":1,"pid":4242,"item":"901","since":t(1).to_string()})
        ),
    )
    .unwrap();
    assert_eq!(a.acquire(&g, "901", t(1)).unwrap(), None);
    a.release();
    a.release();
    b.release();
    other.release();
}
#[test] // AC 15
fn ending_open_attempt_writes_interrupted_once_and_closes_even_when_idle() {
    let c = Case::new("interrupt");
    let r = rows();
    for n in 0..3 {
        let d = c.dir(&format!("common-{n}"));
        let j = JournalFiles::new();
        j.open(&d).unwrap();
        if n == 0 {
            j.append(&r[2]).unwrap();
        } else if n == 1 {
            j.append(&r[0]).unwrap();
            j.append(&r[1]).unwrap();
        }
        assert_eq!(j.end_open_attempt(t(9)), n == 0, "subcase {n}");
        let before = fs::read(path(&d)).unwrap();
        assert!(!j.end_open_attempt(t(9)));
        if n == 0 {
            j.append(&r[3]).unwrap();
        }
        j.append(&r[0]).unwrap();
        j.append(&start("903", Phase::Green, 9)).unwrap();
        assert_eq!(fs::read(path(&d)).unwrap(), before, "closed {n}");
        let want = match n {
            0 => vec![
                values()[2].clone(),
                end_json("901", "green", 9, "interrupted"),
            ],
            1 => values()[..2].to_vec(),
            _ => vec![],
        };
        assert_eq!(read_values(&path(&d)), want, "subcase {n}");
    }
}
