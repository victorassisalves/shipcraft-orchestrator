#![cfg(unix)]
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    process::Output,
};
use support::{Case, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
struct Fixture {
    c: Case,
    q: PathBuf,
    folder: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(&format!("119-{name}"));
        c.init();
        for id in ["099", "abc_1"] {
            c.write(
                &format!("docs/items/item-{id}-w.md"),
                &format!("# Item {id}: w\n\nArea: a\n"),
            );
        }
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "items"]);
        fs::create_dir(c.root.join("plain")).unwrap();
        fs::create_dir(c.root.join("queues")).unwrap();
        Self {
            q: c.root.join("queues/q.toml"),
            folder: c.root.join("queues/q.toml.orq"),
            c,
        }
    }
    fn queue(&self, p1_key: &str) {
        fs::write(&self.q, format!("[projects.p1]\npath = {}\n{p1_key}[projects.p2]\npath = {}\n[queue]\nnow = [\"p1 099\", \"p2 7\"]\nnext = [\"p1 abc_1\"]\n", json!(self.c.project), json!(self.c.root.join("plain")))).unwrap();
    }
    fn hold(&self, project: &str, id: &str) -> File {
        let path = self.folder.join(format!("items/{project}-{id}.lock"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, format!("{}\n", json!({"v":1,"pid":4242,"project":project,"id":id,"areas":"a","since":"2026-01-05T10:00:00.000Z"}))).unwrap();
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .unwrap();
        file.try_lock().unwrap();
        file
    }
    fn orq(&self, args: &[&str]) -> Output {
        self.c
            .clean_command(Path::new(BIN), &self.c.project)
            .env_remove("ORQ_SESSION")
            .env_remove("SHIPMASTER_SESSION")
            .args(args)
            .output()
            .unwrap()
    }
    fn json(&self) -> Value {
        let out = self.orq(&["status", self.q.to_str().unwrap(), "--json"]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        assert!(out.stderr.is_empty(), "{out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }
    fn invalid(&self, why: &str) -> String {
        format!(
            "{me} refused: queue file {} is not valid\nWhy: {why}\nNext: fix the queue file and run again\n",
            self.q.display(),
            me = me!()
        )
    }
}
fn project<'a>(v: &'a Value, name: &str) -> &'a Value {
    v["projects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == name)
        .unwrap()
}
fn display_ids(p: &Value) -> Vec<(Value, Value)> {
    p["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| (i["id"].clone(), i["display_id"].clone()))
        .collect()
}
#[test]
fn status_json_gives_each_project_its_key_and_each_item_its_display_id() {
    let f = Fixture::new("json");
    f.queue("key = \"SM\"\n");
    let v = f.json();
    assert_eq!(v["schema"], concat!(json_name!(), "-status"));
    assert_eq!(v["version"], 1);
    let p1 = project(&v, "p1");
    let p2 = project(&v, "p2");
    assert_eq!(p1["key"], "SM");
    assert_eq!(p2["key"], "P2");
    assert!(p2["problem"].is_string());
    assert_eq!(
        display_ids(p1),
        [
            (json!("099"), json!("SM-099")),
            (json!("abc_1"), json!("SM-abc_1"))
        ]
    );
    assert_eq!(display_ids(p2), [(json!("7"), json!("P2-7"))]);
    let entries = v["entries"].as_array().unwrap();
    assert_eq!(
        entries
            .iter()
            .map(|e| (e["project"].clone(), e["item"].clone()))
            .collect::<Vec<_>>(),
        [
            (json!("p1"), json!("099")),
            (json!("p2"), json!("7")),
            (json!("p1"), json!("abc_1"))
        ]
    );
    for e in entries {
        assert!(e.get("key").is_none());
        assert!(e.get("display_id").is_none());
    }
}
#[test]
fn an_unlisted_project_has_its_name_in_upper_case_as_its_key() {
    let f = Fixture::new("unlisted");
    f.queue("key = \"SM\"\n");
    let _held = f.hold("other-1", "905");
    let v = f.json();
    let p = project(&v, "other-1");
    assert!(p["problem"].is_string());
    assert_eq!(p["key"], "OTHER-1");
    assert_eq!(display_ids(p), [(json!("905"), json!("OTHER-1-905"))]);
}
#[test]
fn a_bad_key_refuses_every_reader_of_the_queue_file() {
    let f = Fixture::new("readers");
    f.queue("key = \"sm\"\n");
    let q = f.q.to_str().unwrap();
    let queue_flag = format!("--queue={q}");
    let why = "projects.p1.key `sm` is not 1 to 8 of A to Z and 0 to 9, starting with a letter";
    for args in [
        vec!["status", q],
        vec!["pending", q],
        vec!["queue", q, "--once"],
        vec!["run", f.c.project.to_str().unwrap(), "099", &queue_flag],
    ] {
        let out = f.orq(&args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
        assert!(out.stdout.is_empty(), "{args:?}: {out:?}");
        assert_eq!(text(&out.stderr), f.invalid(why), "{args:?}");
        assert!(!f.folder.exists(), "{args:?} wrote queue state");
    }
    let out = f.orq(&["status", q, "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["schema"], concat!(json_name!(), "-error"));
    assert_eq!(v["version"], 1);
    assert_eq!(v["code"], "queue_file_invalid");
    assert_eq!(v["why"], why);
    assert!(!f.folder.exists());
}
#[test]
fn two_projects_with_one_key_refuse_orq_status() {
    let f = Fixture::new("collision");
    f.queue("key = \"P2\"\n");
    let out = f.orq(&["status", f.q.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    assert_eq!(text(&out.stderr), f.invalid("projects.p1 and projects.p2 have one key, `P2`; each project needs its own, and a project with no key has its name in upper case"));
}
#[test]
fn a_key_changes_no_byte_of_the_text_view() {
    let f = Fixture::new("text");
    f.queue("");
    let before = f.orq(&["status", f.q.to_str().unwrap()]);
    assert_eq!(before.status.code(), Some(0), "{before:?}");
    f.queue("key = \"SM\"\n");
    let after = f.orq(&["status", f.q.to_str().unwrap()]);
    assert_eq!(after.status.code(), Some(0), "{after:?}");
    assert!(before.stderr.is_empty());
    assert!(after.stderr.is_empty());
    assert_eq!(before.stdout, after.stdout);
    assert!(!text(&after.stdout).contains("SM-"));
}
