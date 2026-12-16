//! Item 140: queue paths are resolved from each child process's working directory.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
use std::process::Output;
use support::{Case, quote, text};

const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const QUEUE: &str = "[projects.p1]\npath = \"../p1\"\n[projects.p2]\npath = \"../p2\"\n";

struct Fixture(Case);
impl Fixture {
    fn new(name: &str) -> Self {
        let f = Self(Case::new(name));
        for name in ["p1", "p2"] {
            let p = f.p(name);
            f.0.init_at(&p);
            fs::write(
                p.join(".shipcraft.toml"),
                include_str!("fixtures/shipcraft.toml"),
            )
            .unwrap();
            f.0.git_ok(&p, &["add", ".shipcraft.toml"]);
            f.0.git_ok(&p, &["commit", "-m", "baseline"]);
        }
        for name in ["p1/sub", "p1.orq/item-901", "other", "queue/in"] {
            fs::create_dir_all(f.p(name)).unwrap();
        }
        fs::write(f.p("queue/q.toml"), QUEUE).unwrap();
        for name in ["gh", "codex", "claude", "shipcraft"] {
            let p = f.p(&format!("bin/{name}"));
            fs::write(
                &p,
                format!(
                    "#!/bin/sh\nprintf '%s\\n' '{name}' \"$@\" >> {}\nexit 97\n",
                    quote(&f.p("calls"))
                ),
            )
            .unwrap();
            fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
        }
        f
    }
    fn p(&self, name: &str) -> PathBuf {
        self.0.root.join(name)
    }
    fn run(&self, cwd: &str, args: &[&str]) -> Output {
        let mut cmd = self
            .0
            .clean_command(std::path::Path::new(BIN), &self.p(cwd));
        // Keep the spelling supplied here, including a symlink working directory.
        cmd.current_dir(self.p(cwd))
            .env("PATH", self.0.child_path())
            .args(args);
        let out = cmd.output().unwrap();
        assert!(!self.p("calls").exists(), "external tool called: {out:?}");
        out
    }
    fn links(&self) {
        for (link, target) in [
            ("p1/link.toml", "queue/q.toml"),
            ("p2/link.toml", "queue/q.toml"),
            ("p1/dir", "queue"),
            ("p1/deep", "queue/in"),
            ("queue/via.toml", "p1/real.toml"),
            ("shortcut", "p1/sub"),
        ] {
            symlink(self.p(target), self.p(link)).unwrap();
        }
        fs::write(self.p("p1/real.toml"), "[projects.p1]\npath = \".\"\n").unwrap();
        fs::write(self.p("p1.orq/q.toml"), QUEUE).unwrap();
    }
    fn inside(&self, file: &str, place: &str, dir: &str, project: &str) -> String {
        format!(
            "{me} refused: queue file {file} is inside {d}\nWhy: {p} is inside {d}, the folder of project {project} or its .orq folder, which agent sessions of {me} run can write; a session could change the queue, its limits or its flags\nNext: move the queue file outside every project folder and every project's .orq folder, then run again\n",
            me = me!(),
            d = self.p(dir).display(),
            p = self.p(place).display()
        )
    }
}

fn result(out: &Output) -> (Option<i32>, &[u8], &[u8]) {
    (out.status.code(), &out.stdout, &out.stderr)
}
fn refusal(out: &Output, expected: &str) -> bool {
    result(out) == (Some(1), b"".as_slice(), expected.as_bytes())
}
fn invalid(file: &str, why: &str) -> String {
    format!(
        "{} refused: queue file {file} is not valid\nWhy: {why}\nNext: fix the queue file and run again\n",
        me!()
    )
}

#[test]
fn each_command_reads_the_file_as_by_its_absolute_path() {
    let f = Fixture::new("relative-commands");
    let absolute = f.p("queue/q.toml");
    let mut failures = Vec::new();
    for (template, code) in [
        (vec!["status", "Q"], 0),
        (vec!["status", "Q", "--json"], 0),
        (vec!["pending", "Q"], 0),
        (vec!["pending", "Q", "--json"], 0),
        (vec!["answer", "Q", "abc", "hold"], 1),
        (vec!["watch", "Q", "p1", "901"], 0),
        (vec!["close", "Q", "p1", "901", "--pr=1"], 1),
        (vec!["queue", "Q", "--once"], 0),
        (vec!["run", ".", "901", "--worktree", "--queue=Q"], 1),
    ] {
        let invoke = |q: &str| {
            let args: Vec<_> = template.iter().map(|arg| arg.replace('Q', q)).collect();
            f.run("p1", &args.iter().map(String::as_str).collect::<Vec<_>>())
        };
        let a = invoke(absolute.to_str().unwrap());
        assert_eq!(a.status.code(), Some(code), "{template:?}: {a:?}");
        if code == 1 {
            assert!(
                !text(&a.stderr).contains("queue file"),
                "{template:?}: {a:?}"
            );
        }
        let b = invoke("../queue/q.toml");
        if result(&a) != result(&b) {
            failures.push(format!("{template:?}: absolute {a:?}; relative {b:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_working_directory_is_no_place_of_the_path() {
    let f = Fixture::new("relative-cwd");
    symlink(f.p("p1/sub"), f.p("shortcut")).unwrap();
    let baseline = f.run("other", &["status", "../queue/q.toml"]);
    assert_eq!(baseline.status.code(), Some(0), "{baseline:?}");
    let mut failures = Vec::new();
    for (cwd, path) in [
        ("p1", "../queue/q.toml"),
        ("p1", "./../queue/q.toml"),
        ("p1", "../other/../queue/q.toml"),
        ("p2", "../queue/q.toml"),
        ("p1/sub", "../../queue/q.toml"),
        ("shortcut", "../../queue/q.toml"),
        ("p1.orq/item-901", "../../queue/q.toml"),
    ] {
        let out = f.run(cwd, &["status", path]);
        if result(&out) != result(&baseline) {
            failures.push(format!("{cwd}: {path}: {out:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn later_faults_and_the_right_project_are_named() {
    let f = Fixture::new("relative-faults");
    f.links();
    fs::write(
        f.p("queue/bad.toml"),
        "[projects.p1]\npath = \"../p1\"\n[limits]\nsessions = 3\n",
    )
    .unwrap();
    let mut failures = Vec::new();
    for (path, expected) in [
        (
            "../queue/bad.toml",
            invalid(
                "../queue/bad.toml",
                "limits.sessions is 3; it must be from 1 to 2",
            ),
        ),
        (
            "../p2/link.toml",
            f.inside("../p2/link.toml", "p2/link.toml", "p2", "p2"),
        ),
        (
            "../p2/../queue/q.toml",
            f.inside("../p2/../queue/q.toml", "p2", "p2", "p2"),
        ),
        (
            "../p1.orq/../queue/q.toml",
            f.inside("../p1.orq/../queue/q.toml", "p1.orq", "p1.orq", "p1"),
        ),
    ] {
        let out = f.run("p1", &["status", path]);
        if !refusal(&out, &expected) {
            failures.push(format!("{path}: expected {expected:?}; got {out:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_relative_path_that_names_something_in_a_project_is_still_refused() {
    let f = Fixture::new("relative-controls");
    f.links();
    for (cwd, path, place, dir) in [
        ("p1", "link.toml", "p1/link.toml", "p1"),
        ("p1", "../p1/link.toml", "p1/link.toml", "p1"),
        ("p1/sub", "../link.toml", "p1/link.toml", "p1"),
        ("p2", "../p1/link.toml", "p1/link.toml", "p1"),
        ("p1", "../shortcut/../link.toml", "p1/link.toml", "p1"),
        ("p1", "dir/q.toml", "p1/dir", "p1"),
        ("p1", "../p1/dir/q.toml", "p1/dir", "p1"),
        ("p1", "deep/../q.toml", "p1/deep", "p1"),
        ("p1", "sub/../../queue/q.toml", "p1/sub", "p1"),
        ("p1", "../p1/../queue/q.toml", "p1", "p1"),
        ("other", "../p1/../queue/q.toml", "p1", "p1"),
        ("other", "../p1.orq/../queue/q.toml", "p1.orq", "p1.orq"),
        ("p1/sub", "../real.toml", "p1/real.toml", "p1"),
        ("p1", "../queue/via.toml", "p1/real.toml", "p1"),
        ("p1.orq/item-901", "../q.toml", "p1.orq/q.toml", "p1.orq"),
    ] {
        let out = f.run(cwd, &["status", path]);
        assert!(
            refusal(&out, &f.inside(path, place, dir, "p1")),
            "{cwd}: {path}: {out:?}"
        );
    }
}

#[test]
fn absolute_paths_are_read_as_before() {
    let f = Fixture::new("absolute-controls");
    f.links();
    let a = f.run("p1", &["status", f.p("queue/q.toml").to_str().unwrap()]);
    let b = f.run(
        "p1",
        &["status", f.p("other/../queue/q.toml").to_str().unwrap()],
    );
    assert_eq!(a.status.code(), Some(0), "{a:?}");
    assert_eq!(result(&a), result(&b));
    for (path, place) in [
        ("p1/../queue/q.toml", "p1"),
        ("p1/sub/../../queue/q.toml", "p1/sub"),
        ("p1/deep/../q.toml", "p1/deep"),
    ] {
        let path = f.p(path);
        let path = path.to_str().unwrap();
        let out = f.run("p1", &["status", path]);
        assert!(refusal(&out, &f.inside(path, place, "p1", "p1")), "{out:?}");
    }
    let flag = format!("--notify={}", f.p("p1/../queue/n").display());
    fs::write(
        f.p("queue/notify.toml"),
        format!("{QUEUE}[run]\nflags = [\"{flag}\"]\n"),
    )
    .unwrap();
    let out = f.run("queue", &["status", "notify.toml"]);
    let why = format!(
        "run.flags has `{flag}`, a program inside {}, the folder of project p1 or its .orq folder",
        f.p("p1").display()
    );
    assert!(refusal(&out, &invalid("notify.toml", &why)), "{out:?}");
}
