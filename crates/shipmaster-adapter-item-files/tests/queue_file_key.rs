//! Item 119: real queue files; no external tools.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Temp {
    root: PathBuf,
}
impl Temp {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item119-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let t = Self {
            root: root.canonicalize().unwrap(),
        };
        for dir in ["orq", "site", "queues"] {
            fs::create_dir_all(t.p(dir)).unwrap();
        }
        t
    }
    fn p(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }
    fn write(&self, rel: &str, text: &str) -> PathBuf {
        let path = self.p(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
    fn read(&self, text: &str) -> Result<QueueSpec, QueueRefused> {
        QueueFile::new().read(&self.write("queues/queue.toml", text))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary folder");
    }
}
fn invalid(t: &Temp, why: &str) -> String {
    format!(
        "{me} refused: queue file {} is not valid\nWhy: {why}\nNext: fix the queue file and run again",
        t.p("queues/queue.toml").display(),
        me = me!()
    )
}
fn refused(t: &Temp, text: &str) -> String {
    t.read(text).unwrap_err().refusal().text().to_owned()
}

fn keys(spec: &QueueSpec) -> Vec<(&str, &str)> {
    spec.projects()
        .iter()
        .map(|p| (p.name(), p.key()))
        .collect()
}

#[test]
fn a_configured_key_is_read_as_written() {
    let t = Temp::new("configured");
    let pairs = [
        ("a", "A"),
        ("b", "ABCDEFG8"),
        ("orq", "SM"),
        ("sm", "SM2"),
        ("x", "Q9"),
    ];
    let mut text = String::new();
    for (name, key) in pairs {
        fs::create_dir_all(t.p(&format!("dirs/{name}"))).unwrap();
        text.push_str(&format!(
            "[projects.{name}]\npath = \"../dirs/{name}\"\nkey = \"{key}\"\n"
        ));
    }
    assert_eq!(keys(&t.read(&text).unwrap()), pairs);
}

#[test]
fn a_project_without_a_key_has_its_whole_name_in_upper_case() {
    const LONG: &str = "abcdefghij-abcdefghij-abcdefghij-abcdefg";
    let t = Temp::new("defaults");
    let mut text = String::new();
    for name in ["9lives", "a-b", "ab", LONG, "p1"] {
        fs::create_dir_all(t.p(&format!("dirs/{name}"))).unwrap();
        text.push_str(&format!("[projects.{name}]\npath = \"../dirs/{name}\"\n"));
    }
    assert_eq!(
        keys(&t.read(&text).unwrap()),
        [
            ("9lives", "9LIVES"),
            ("a-b", "A-B"),
            ("ab", "AB"),
            (LONG, "ABCDEFGHIJ-ABCDEFGHIJ-ABCDEFGHIJ-ABCDEFG"),
            ("p1", "P1")
        ]
    );
}

#[test]
fn a_key_of_another_form_is_refused() {
    let t = Temp::new("form");
    for (value, shown) in [
        ("", ""),
        ("sm", "sm"),
        ("Sm", "Sm"),
        ("S-M", "S-M"),
        ("S_M", "S_M"),
        ("9SM", "9SM"),
        ("ABCDEFGHI", "ABCDEFGHI"),
        ("S M", "S M"),
        ("SÉ", "SÉ"),
        ("S\\n", "S\\n"),
    ] {
        assert_eq!(
            refused(
                &t,
                &format!("[projects.orq]\npath = \"../orq\"\nkey = \"{value}\"\n")
            ),
            invalid(
                &t,
                &format!(
                    "projects.orq.key `{shown}` is not 1 to 8 of A to Z and 0 to 9, starting with a letter"
                )
            ),
            "value: {value:?}"
        );
    }
}

#[test]
fn a_key_that_is_not_a_string_is_refused() {
    let t = Temp::new("type");
    for value in ["1", "true", "[\"SM\"]", "{ v = \"SM\" }"] {
        assert_eq!(
            refused(
                &t,
                &format!("[projects.orq]\npath = \"../orq\"\nkey = {value}\n")
            ),
            invalid(&t, "projects.orq.key must be a string"),
            "value: {value}"
        );
    }
}

#[test]
fn two_projects_with_one_key_are_refused() {
    let t = Temp::new("collision");
    for (a, b, key) in [
        ("key = \"SM\"\n", "key = \"SM\"\n", "SM"),
        ("key = \"SITE\"\n", "", "SITE"),
        ("", "key = \"ORQ\"\n", "ORQ"),
    ] {
        // Reverse file order: the refusal must still name projects in name order.
        let text = format!(
            "[projects.site]\npath = \"../site\"\n{b}[projects.orq]\npath = \"../orq\"\n{a}"
        );
        assert_eq!(
            refused(&t, &text),
            invalid(
                &t,
                &format!(
                    "projects.orq and projects.site have one key, `{key}`; each project needs its own, and a project with no key has its name in upper case"
                )
            )
        );
    }
}
