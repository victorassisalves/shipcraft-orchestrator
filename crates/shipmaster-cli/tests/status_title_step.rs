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
        let c = Case::new(&format!("098-{name}"));
        c.init();
        c.write("README.md", "baseline\n");
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "baseline"]);
        let q = c.root.join("queues/q.toml");
        fs::create_dir_all(q.parent().unwrap()).unwrap();
        fs::write(&q, format!("[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 901\", \"p1 902\", \"p1 903\", \"p1 904\", \"p1 905\", \"p1 906\"]\n", json!(c.project))).unwrap();
        let folder = c.root.join("queues/q.toml.orq");
        Self { c, q, folder }
    }
    fn file(&self, id: &str, content: &str) {
        self.c.write(&format!("docs/items/item-{id}-w.md"), content);
    }
    fn ordinary(&self, id: &str) {
        self.file(id, &format!("# Item {id}: w\n\nArea: a\n"));
    }
    fn hold(&self, id: &str, pid: u32) -> File {
        let path = self.folder.join(format!("items/p1-{id}.lock"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, format!("{{\"v\":1,\"pid\":{pid},\"project\":\"p1\",\"id\":\"{id}\",\"areas\":\"a\",\"since\":\"2026-01-05T10:00:00.000Z\"}}\n")).unwrap();
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .unwrap();
        file.try_lock().unwrap();
        file
    }
    fn step(&self, id: &str, pid: u32, step: &str) {
        let path = self.folder.join(format!("steps/p1-{id}.step"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            path,
            format!("{{\"v\":1,\"pid\":{pid},\"step\":\"{step}\"}}\n"),
        )
        .unwrap();
    }
    fn output(&self, flags: &[&str]) -> Output {
        let out = self
            .c
            .clean_command(Path::new(BIN), &self.c.project)
            .env_remove("ORQ_SESSION")
            .env_remove("SHIPMASTER_SESSION")
            .args(["status"])
            .arg(&self.q)
            .args(flags)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        out
    }
    fn json(&self) -> Value {
        serde_json::from_slice(&self.output(&["--json"]).stdout).unwrap()
    }
}
fn item<'a>(v: &'a Value, id: &str) -> &'a Value {
    v["projects"][0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == id)
        .unwrap()
}
#[test]
fn a_held_lock_shows_the_step_its_holder_recorded() {
    let f = Fixture::new("held");
    f.ordinary("901");
    let _held = f.hold("901", 4242);
    f.step("901", 4242, "green");
    let v = f.json();
    assert_eq!(item(&v, "901").get("step"), Some(&json!("green")));
    let entry = v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["project"] == "p1" && e["item"] == "901")
        .unwrap();
    assert_eq!(entry["state"], "running");
}
#[test]
fn a_released_lock_or_another_pid_shows_no_step() {
    let f = Fixture::new("released");
    f.ordinary("901");
    f.ordinary("902");
    drop(f.hold("901", 4242));
    f.step("901", 4242, "red");
    let _held = f.hold("902", 4242);
    f.step("902", 4343, "green");
    let v = f.json();
    for id in ["901", "902"] {
        assert_eq!(item(&v, id).get("step"), Some(&Value::Null));
    }
}
#[test]
fn the_title_is_the_files_first_heading_without_its_prefix() {
    let f = Fixture::new("titles");
    for (id, content) in [
        (
            "901",
            "intro\n# Item 901: Board  title \t\n# Item 901: second\n\nArea: a\n",
        ),
        ("902", "# Fix the board\n\nArea: a\n"),
        ("903", "# Item 903:x\n\nArea: a\n"),
        ("904", "# Item 9040: y\n\nArea: a\n"),
        ("905", "## Item 905: not a title\n# \n\nArea: a\n"),
    ] {
        f.file(id, content);
    }
    let v = f.json();
    for (id, title) in [
        ("901", "Board  title"),
        ("902", "Fix the board"),
        ("903", "Item 903:x"),
        ("904", "Item 9040: y"),
        ("905", ""),
    ] {
        assert_eq!(item(&v, id).get("title"), Some(&json!(title)), "item {id}");
    }
}
#[test]
fn an_item_file_that_cannot_be_loaded_has_a_null_title() {
    let f = Fixture::new("unread");
    f.file("902", "placeholder");
    fs::write(
        f.c.project.join("docs/items/item-902-w.md"),
        b"# Item 902: \xff\n\nArea: a\n",
    )
    .unwrap();
    f.file("903", "# Item 903: good\n\nLane: sideways\nArea: a\n");
    let v = f.json();
    for id in ["901", "902", "903"] {
        assert_eq!(item(&v, id).get("title"), Some(&Value::Null));
        assert!(item(&v, id)["item_file_error"].is_string());
    }
}
#[test]
fn the_text_view_names_no_title_and_no_step() {
    let f = Fixture::new("text");
    f.ordinary("901");
    f.file("902", "# Fix the board\n\nArea: a\n");
    let _held = f.hold("901", 4242);
    f.step("901", 4242, "green");
    let out = f.output(&[]);
    let stdout = text(&out.stdout).replace(f.c.root.to_str().unwrap(), "<root>");
    assert!(
        stdout
            .lines()
            .any(|line| line == "now p1 901: running (pid 4242); areas a"),
        "{stdout}"
    );
    assert!(!stdout.contains("Fix the board"));
    assert!(!stdout.contains("green"));
}
