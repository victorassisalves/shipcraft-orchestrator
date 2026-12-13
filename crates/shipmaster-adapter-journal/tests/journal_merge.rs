//! Item 065: merged row schema, identity, and read position.
use serde_json::{Value, json};
use shipmaster_adapter_journal::JournalFiles;
use shipmaster_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const M: &str = "cccccccccccccccccccccccccccccccccccccccc";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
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
            "item065-{name}-{}-{stamp}-{}",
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

fn at() -> Timestamp {
    Timestamp::parse("2026-12-10T11:00:00.000Z").unwrap()
}
fn run(id: &str, lock: Option<&str>) -> ItemRun {
    ItemRun::new(
        ItemSpec::new(id, "w", Lane::Mechanical, None),
        &format!("item/{id}-w"),
        lock,
        7,
        "https://example.invalid/pull/7",
        Sha::parse(H).unwrap(),
        Sha::parse(M).unwrap(),
    )
}
fn start(id: &str, n: u32) -> JournalRow {
    JournalRow::Start(AttemptStart::new(
        AttemptKey::new(id, Phase::Green, n),
        &Role {
            agent: "claude".into(),
            model: None,
            effort: None,
        },
        at(),
        "none",
    ))
}
fn end() -> JournalRow {
    JournalRow::End(AttemptEnd::new(
        AttemptKey::new("901", Phase::Green, 1),
        at(),
        AttemptResult::Ok,
    ))
}
fn path(d: &Path) -> PathBuf {
    d.join("orq/journal.jsonl")
}
fn values(d: &Path) -> Vec<Value> {
    let text = fs::read_to_string(path(d)).unwrap();
    assert!(text.ends_with('\n'));
    text.lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn merged(id: &str, lock: Option<&str>) -> Value {
    json!({"v":1,"kind":"merged","item":id,"at":at().to_string(),"pr":7,"head":H,"merge_commit":M,"branch":format!("item/{id}-w"),"lock":lock})
}
fn merge_row(id: &str, lock: Option<&str>) -> MergeRow {
    MergeRow::new(
        id,
        at(),
        7,
        Sha::parse(H).unwrap(),
        Sha::parse(M).unwrap(),
        &format!("item/{id}-w"),
        lock,
    )
}
fn setup(d: &Path) -> JournalFiles {
    let j = JournalFiles::new();
    j.open(d).unwrap();
    j.append(&start("901", 1)).unwrap();
    j.append(&end()).unwrap();
    j
}
fn now() -> Timestamp {
    Timestamp::from_unix_millis(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
            .try_into()
            .unwrap(),
    )
}
#[test]
fn merge_row_is_one_line_with_nine_keys() {
    let c = Case::new("shape");
    let d = c.dir("common");
    let j = setup(&d);
    let t0 = now();
    j.append_merge(&run("901", Some(L))).unwrap();
    let t1 = now();
    let rows = values(&d);
    assert_eq!(rows.len(), 3);
    let time = Timestamp::parse(rows[2]["at"].as_str().unwrap()).unwrap();
    assert!(t0 <= time && time <= t1);
    let mut want = merged("901", Some(L));
    want["at"] = rows[2]["at"].clone();
    assert_eq!(rows[2], want);
    j.append_merge(&run("902", None)).unwrap();
    let rows = values(&d);
    assert_eq!(rows.len(), 4);
    let mut want = merged("902", None);
    want["at"] = rows[3]["at"].clone();
    assert!(Timestamp::parse(rows[3]["at"].as_str().unwrap()).is_some());
    assert_eq!(rows[3], want);
}
#[test]
fn second_merge_of_an_item_writes_nothing() {
    let c = Case::new("identity");
    let d = c.dir("common");
    let j = setup(&d);
    j.append_merge(&run("901", Some(L))).unwrap();
    let rows = values(&d);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[2]["kind"], "merged");
    assert_eq!(rows[2]["item"], "901");
    let before = fs::read(path(&d)).unwrap();
    let other = ItemRun::new(
        ItemSpec::new("901", "w", Lane::Mechanical, None),
        "item/901-w",
        None,
        7,
        "https://example.invalid/pull/7",
        Sha::parse(H).unwrap(),
        Sha::parse(H).unwrap(),
    );
    j.append_merge(&other).unwrap();
    assert_eq!(fs::read(path(&d)).unwrap(), before);
    let j = JournalFiles::new();
    j.open(&d).unwrap();
    j.append_merge(&other).unwrap();
    assert_eq!(fs::read(path(&d)).unwrap(), before);
    j.append_merge(&run("902", None)).unwrap();
    let rows = values(&d);
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[3]["kind"], "merged");
    assert_eq!(rows[3]["item"], "902");
    let j = JournalFiles::new();
    j.open(&d).unwrap();
    j.append(&start("903", 1)).unwrap();
    assert!(j.end_open_attempt(at()));
    let before = fs::read(path(&d)).unwrap();
    j.append_merge(&run("903", None)).unwrap();
    assert_eq!(fs::read(path(&d)).unwrap(), before);
}
#[test]
fn read_keeps_first_merge_of_each_item_and_skips_malformed() {
    let c = Case::new("read");
    let d = c.dir("common");
    let j = setup(&d);
    let mut lines = values(&d);
    lines.push(merged("901", Some(L)));
    j.append(&start("901", 2)).unwrap();
    lines.push(values(&d)[2].clone());
    let mut b = merged("901", Some(L));
    b["merge_commit"] = json!(H);
    lines.push(b);
    lines.push(merged("902", None));
    let mut bad = merged("903", None);
    bad["pr"] = json!("7");
    lines.push(bad);
    let mut bad = merged("903", None);
    bad.as_object_mut().unwrap().remove("head");
    lines.push(bad);
    let mut bad = merged("903", None);
    bad["head"] = json!("xyz");
    lines.push(bad);
    let mut bad = merged("903", None);
    bad["v"] = json!(0);
    lines.push(bad);
    let mut bad = merged("903", None);
    bad["lock"] = json!(5);
    lines.push(bad);
    fs::write(
        path(&d),
        lines.iter().map(|v| format!("{v}\n")).collect::<String>(),
    )
    .unwrap();
    let j = JournalFiles::new();
    let got = j.open(&d).unwrap();
    let expected_rows = vec![start("901", 1), end(), start("901", 2)];
    assert_eq!(got.rows(), expected_rows);
    assert_eq!(got.skipped(), [7, 8, 9, 10, 11]);
    let merges = vec![(2, merge_row("901", Some(L))), (3, merge_row("902", None))];
    assert_eq!(got.merges(), merges);
    assert_eq!(
        got,
        JournalRead::new(
            path(&d).to_str().unwrap(),
            expected_rows,
            vec![7, 8, 9, 10, 11]
        )
        .with_merges(merges)
    );
    assert_eq!(JournalFiles::new().read(&d).unwrap(), Some(got));
    let before = fs::read(path(&d)).unwrap();
    j.append_merge(&run("902", None)).unwrap();
    assert_eq!(fs::read(path(&d)).unwrap(), before);
}
