//! Item 072: merge-wait flags in real queue files.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::{QueueRefused, QueueSource, QueueSpec};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const ORQ: &str = "[projects.orq]\npath = \"../orq\"\n";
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
            "item072-{name}-{}-{stamp}-{}",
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

fn check_invalid(t: &Temp, text: &str, why: &str) {
    assert_eq!(refused(t, text), invalid(t, why), "input: {text:?}");
}
const RULE: &str = concat!(
    "--merge-wait= takes one to five digits, 0 to 10080 minutes, as ",
    me!(),
    " run does"
);
const FLAGS_WHY: &str = "the only flags are --pack and --draft, and --ci-cap=, --review-cap=, --merge-wait= or --notify= with a value";

#[test]
fn merge_wait_in_run_flags_is_kept_as_written() {
    let t = Temp::new("flags-kept");
    for value in ["0", "5", "060", "10080"] {
        let flag = format!("--merge-wait={value}");
        let spec = t
            .read(&format!(
                "{ORQ}[run]\nflags = [\"--pack\", \"{flag}\", \"--ci-cap=9\"]\n"
            ))
            .unwrap();
        assert_eq!(spec.flags(), ["--pack", &flag, "--ci-cap=9"]);
    }
}

#[test]
fn a_bad_merge_wait_value_refuses_the_queue_file_with_the_rule() {
    let t = Temp::new("flags-refused");
    for value in ["10081", "123456", "-1", "+5", "x", "\u{0665}"] {
        let flag = format!("--merge-wait={value}");
        check_invalid(
            &t,
            &format!("{ORQ}[run]\nflags = [\"--pack\", \"{flag}\"]\n"),
            &format!("run.flags has `{flag}`; {RULE}"),
        );
    }
    check_invalid(
        &t,
        "[run]\nflags = [\"--merge-wait=\"]\n",
        &format!("run.flags has `--merge-wait=`; {FLAGS_WHY}"),
    );
    check_invalid(
        &t,
        "[run]\nflags = [\"--merge-wait=5\", \"--merge-wait=99999\"]\n",
        "run.flags has --merge-wait twice",
    );
}
