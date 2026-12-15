//! Item 063: failed stream writes preserve the command's exit code.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/write_set.rs"]
mod write_set;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

static SPAWN: Mutex<()> = Mutex::new(());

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
            "item063-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("tmp")).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
    fn write(&self, path: &str, text: &str) -> PathBuf {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
    fn path(&self, name: &str) -> String {
        self.root.join(name).to_str().unwrap().to_owned()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary project");
    }
}
fn quoted(path: &Path) -> String {
    format!("'{}'", path.to_str().unwrap().replace('\'', "'\\''"))
}
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
        .canonicalize()
        .unwrap()
}
fn shipcraft_project(temp: &Temp) -> String {
    temp.write("p/.shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
    temp.write(
        "p/docs/items/item-002-rounds-and-sha.md",
        include_str!("fixtures/item-002-rounds-and-sha.md"),
    );
    let program = temp.write(
        "bin/shipcraft",
        &format!(
            "#!/bin/sh\n/bin/cat {}\nexit 0\n",
            quoted(&fixture("status.txt"))
        ),
    );
    fs::set_permissions(program, fs::Permissions::from_mode(0o755)).unwrap();
    temp.path("p")
}
fn command(temp: &Temp, args: &[&str], env: &[(&str, &str)]) -> Command {
    let mut cmd = Command::new(env!(concat!("CARGO_BIN_EXE_", me!())));
    cmd.args(args)
        .current_dir(&temp.root)
        .env("PATH", format!("{}:/usr/bin:/bin", temp.path("bin")))
        .env("TMPDIR", temp.root.join("tmp"))
        .stdin(Stdio::null());
    for key in [
        "ORQ_SESSION",
        "SHIPMASTER_SESSION",
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
    ] {
        cmd.env_remove(key);
    }
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        if name.starts_with("GH_") || name.starts_with("GITHUB_") {
            cmd.env_remove(key);
        }
    }
    for (key, value) in env {
        cmd.env(key, value);
    }
    cmd
}
#[derive(Clone, Copy)]
enum Stream {
    Stderr,
    Stdout,
    Both,
}
fn closed() -> Stdio {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    Stdio::from(writer)
}
fn code(temp: &Temp, which: Stream, args: &[&str], env: &[(&str, &str)]) -> Option<i32> {
    let (mut child, snap) = {
        let _guard = SPAWN.lock().unwrap_or_else(|e| e.into_inner());
        let mut cmd = command(temp, args, env);
        cmd.stderr(match which {
            Stream::Stderr | Stream::Both => closed(),
            Stream::Stdout => Stdio::null(),
        });
        cmd.stdout(match which {
            Stream::Stdout | Stream::Both => closed(),
            Stream::Stderr => Stdio::null(),
        });
        write_set::prepare(&mut cmd, &temp.root);
        let snap = write_set::before(&cmd, &temp.root, &[]);
        (cmd.spawn().unwrap(), snap)
    };
    let code = child.wait().unwrap().code();
    snap.after();
    code
}
fn each(temp: &Temp, which: Stream, cases: &[(&[&str], i32)]) {
    for (args, want) in cases {
        assert_eq!(code(temp, which, args, &[]), Some(*want), "{args:?}");
    }
}
fn output(temp: &Temp, args: &[&str]) -> Output {
    let _guard = SPAWN.lock().unwrap_or_else(|e| e.into_inner());
    let mut cmd = command(temp, args, &[]);
    write_set::prepare(&mut cmd, &temp.root);
    let snap = write_set::before(&cmd, &temp.root, &[]);
    let out = cmd.output().unwrap();
    snap.after();
    out
}

#[test]
fn report_refusal_keeps_exit_one_with_closed_stderr() {
    let temp = Temp::new("report-refusal");
    let none = temp.path("none");
    each(
        &temp,
        Stream::Stderr,
        &[(&["report", &none], 1), (&["report", &none, "--json"], 1)],
    );
}
#[test]
fn report_usage_keeps_exit_two_with_closed_stderr() {
    let temp = Temp::new("report-usage");
    each(
        &temp,
        Stream::Stderr,
        &[
            (&["report"], 2),
            (&["report", "--bogus"], 2),
            (&["report", "a", "b", "c"], 2),
        ],
    );
}
#[test]
fn top_level_and_run_usage_keep_exit_two_with_closed_stderr() {
    let temp = Temp::new("usage");
    each(
        &temp,
        Stream::Stderr,
        &[
            (&[], 2),
            (&["bogus"], 2),
            (&["run"], 2),
            (&["run", "--dry-run"], 2),
        ],
    );
}
#[test]
fn run_refusals_keep_exit_one_with_closed_stderr() {
    let temp = Temp::new("run-refusals");
    let none = temp.path("none");
    let queue = format!("--queue={}", temp.path("nofile"));
    each(
        &temp,
        Stream::Stderr,
        &[
            (&["run", &none, "002", "--dry-run"], 1),
            (&["run", &none, "002", &queue], 1),
            (&["run", &none, "002", "--notify=/nonexistent/notify"], 1),
            (&["run", &none, "002", "--draft"], 1),
        ],
    );
}
#[test]
fn run_refusal_after_the_watcher_keeps_exit_one_with_closed_stderr() {
    let temp = Temp::new("watcher-control");
    each(
        &temp,
        Stream::Stderr,
        &[(&["run", &temp.path("none"), "002"], 1)],
    );
}
#[test]
fn status_and_pending_keep_exit_codes_with_closed_stderr() {
    let temp = Temp::new("views");
    let nofile = temp.path("nofile");
    each(
        &temp,
        Stream::Stderr,
        &[
            (&["status"], 2),
            (&["status", &nofile], 1),
            (&["pending"], 2),
            (&["pending", &nofile], 1),
        ],
    );
}
#[test]
fn queue_keeps_exit_codes_with_closed_stderr() {
    let temp = Temp::new("queue");
    let nofile = temp.path("nofile");
    each(
        &temp,
        Stream::Stderr,
        &[(&["queue"], 2), (&["queue", &nofile], 1)],
    );
    assert_eq!(
        code(
            &temp,
            Stream::Stderr,
            &["queue", &nofile],
            &[("ORQ_SESSION", "963")]
        ),
        Some(1)
    );
}
#[test]
fn version_and_plan_keep_exit_zero_with_closed_stdout() {
    let temp = Temp::new("stdout");
    let project = shipcraft_project(&temp);
    each(
        &temp,
        Stream::Stdout,
        &[
            (&["--version"], 0),
            (&["run", &project, "002", "--dry-run"], 0),
        ],
    );
}
#[test]
fn both_streams_closed_keep_exit_codes() {
    let temp = Temp::new("both");
    let project = shipcraft_project(&temp);
    each(
        &temp,
        Stream::Both,
        &[
            (&["--version"], 0),
            (&["run", &project, "002", "--dry-run"], 0),
            (&["report", &temp.path("none")], 1),
            (&["bogus"], 2),
        ],
    );
}
#[test]
fn open_streams_keep_texts() {
    let temp = Temp::new("open-control");
    for (args, usage) in [
        (
            vec!["report"],
            concat!(
                me!(),
                ": usage: ",
                me!(),
                " report <project> [<item>] [--json]\n"
            ),
        ),
        (
            vec![],
            concat!(
                me!(),
                ": usage: ",
                me!(),
                " run <project> <item> [--dry-run] | ",
                me!(),
                " --version\n"
            ),
        ),
    ] {
        let out = output(&temp, &args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert_eq!(out.stderr, usage.as_bytes());
    }
    let version = output(&temp, &["--version"]);
    assert_eq!(version.status.code(), Some(0));
    assert!(version.stderr.is_empty());
    let text = std::str::from_utf8(&version.stdout).unwrap();
    assert!(text.starts_with(concat!(me!(), " ")) && text.ends_with('\n'));
    assert_eq!(text.lines().count(), 1);

    let nofile = temp.path("nofile");
    let out = output(&temp, &["queue", &nofile]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let text = std::str::from_utf8(&out.stderr).unwrap();
    assert!(text.ends_with('\n'));
    assert_eq!(text.lines().count(), 3);
    assert_eq!(
        text.lines().next().unwrap(),
        format!(
            "{me} refused: queue file {nofile} cannot be read",
            me = me!()
        )
    );
}
#[test]
fn print_macros_are_forbidden_in_the_binary() {
    let main = include_str!("../src/main.rs");
    let pending = include_str!("../src/pending.rs");
    let block = "#![forbid(\n    clippy::print_stdout,\n    clippy::print_stderr,\n    clippy::dbg_macro,\n    reason = \"write through say or show, which ignore a failed write (item 063)\"\n)]";
    let first = main
        .lines()
        .skip_while(|line| line.starts_with("//"))
        .take(6)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(first, block);
    assert_eq!(main.matches(block).count(), 1);
    for (name, source) in [("main.rs", main), ("pending.rs", pending)] {
        for macro_text in ["println!(", "print!(", "eprintln!(", "eprint!(", "dbg!("] {
            assert!(!source.contains(macro_text), "{name} contains {macro_text}");
        }
    }
}
