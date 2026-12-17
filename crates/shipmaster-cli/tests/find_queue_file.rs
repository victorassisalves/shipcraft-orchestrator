//! Item 142: only read commands may discover a queue from the home list.
include!("fixtures/me.rs");
#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
struct Fixture {
    c: Case,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(&format!("142-{name}"));
        for folder in [
            "p1/sub",
            "p1.orq/item-x",
            "p2-trees/item-x",
            "other",
            "queue",
        ] {
            fs::create_dir_all(c.root.join(folder)).unwrap();
        }
        for name in ["p1", "p2"] {
            let p = c.root.join(name);
            c.init_at(&p);
            c.git_ok(&p, &["commit", "--allow-empty", "-m", "baseline"]);
        }
        symlink(c.root.join("p2-trees"), c.root.join("p2.orq")).unwrap();
        for tool in ["gh", "codex", "claude", "shipcraft"] {
            let path = c.root.join("bin").join(tool);
            fs::write(
                &path,
                format!(
                    "#!/bin/sh\nprintf '%s\\n' \"$0 $*\" >> {}\nexit 97\n",
                    quote(&c.root.join("calls"))
                ),
            )
            .unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let f = Self { c };
        f.queue("q1.toml", &["p1"], "");
        f.queue("q2.toml", &["p2"], "");
        f.queue("both.toml", &["p1", "p2"], "");
        f
    }
    fn p(&self, rel: &str) -> PathBuf {
        self.c.root.join(rel)
    }
    fn q(&self, name: &str) -> PathBuf {
        self.p("queue").join(name)
    }
    fn queue(&self, name: &str, projects: &[&str], tail: &str) {
        let mut s = String::new();
        for p in projects {
            s += &format!("[projects.{p}]\npath = {}\n", json!(self.p(p)));
        }
        s += tail;
        fs::write(self.q(name), s).unwrap();
    }
    fn list_at(&self, home: &Path, lines: &str) {
        fs::create_dir_all(home.join(".shipmaster")).unwrap();
        fs::write(home.join(".shipmaster/queues"), lines).unwrap();
    }
    fn list(&self, names: &[&str]) {
        let s: String = names
            .iter()
            .map(|n| format!("{}\n", self.q(n).display()))
            .collect();
        self.list_at(&self.c.home, &s);
    }
    fn command(&self, cwd: &str, args: &[&str]) -> Command {
        let mut c = self.c.clean_command(Path::new(BIN), &self.p(cwd));
        c.env("PATH", self.c.child_path())
            .env("LC_ALL", "C")
            .args(args);
        c
    }
    fn run(&self, cwd: &str, args: &[&str]) -> Output {
        run(self.command(cwd, args))
    }
    fn equivalent(&self, cwd: &str, file: &Path, command: &str, json: bool) {
        let mut args = vec![command];
        if json {
            args.push("--json");
        }
        let found = self.run(cwd, &args);
        args.push(file.to_str().unwrap());
        let typed = self.run(cwd, &args);
        assert_eq!(
            typed.status.code(),
            Some(0),
            "typed {cwd} {args:?}: {typed:?}"
        );
        assert_eq!(
            found.status.code(),
            typed.status.code(),
            "discovery {cwd} {args:?}: {found:?}"
        );
        assert_eq!(found.stdout, typed.stdout, "{cwd} {args:?}");
        assert_eq!(found.stderr, typed.stderr, "{cwd} {args:?}");
    }
    fn no_match(&self, cwd: &str, n: usize, m: usize, first: Option<(&Path, &str)>) -> [String; 3] {
        let mut why = format!("it lists {n}, and {m} cannot be used");
        if let Some((line, reason)) = first {
            why += &format!(": {}: {reason}", line.display());
        }
        [
            format!(
                "no queue file in {} names the project of {}",
                self.c.home.join(".shipmaster/queues").display(),
                self.p(cwd).canonicalize().unwrap().display()
            ),
            why,
            format!(
                "give the queue file's path: {me} COMMAND <file>; if the list does not have it, {me} queue <file> adds it, and also starts its items",
                me = me!()
            ),
        ]
    }
    fn ambiguous(&self, cwd: &str, names: &[&str]) -> [String; 3] {
        [
            format!(
                "{} queue files name the project of {}",
                names.len(),
                self.p(cwd).canonicalize().unwrap().display()
            ),
            format!(
                "{} holds {}",
                self.c.home.join(".shipmaster/queues").display(),
                names
                    .iter()
                    .map(|n| self.q(n).display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            format!(
                "give the one you mean: {} COMMAND <file>; or remove every line that leads to the old one from the list",
                me!()
            ),
        ]
    }
    fn refusal(&self, cwd: &str, fields: &[String; 3]) {
        for command in ["status", "pending"] {
            for j in [false, true] {
                let args = if j {
                    vec![command, "--json"]
                } else {
                    vec![command]
                };
                let out = self.run(cwd, &args);
                refusal(&out, command, fields, j);
            }
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            assert!(!self.p("calls").exists(), "unexpected external call");
        }
    }
}
fn run(mut command: Command) -> Output {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output().unwrap();
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            let out = child.wait_with_output().unwrap();
            panic!("command blocked: {command:?}: {out:?}");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
fn ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
fn refusal(out: &Output, command: &str, fields: &[String; 3], j: bool) {
    let [what, why, next] = fields.clone().map(|s| s.replace("COMMAND", command));
    let lines = vec![
        format!("{} refused: {what}", me!()),
        format!("Why: {why}"),
        format!("Next: {next}"),
    ];
    let body = lines.join("\n");
    assert_eq!(out.status.code(), Some(1), "{command}: {out:?}");
    if j {
        assert!(out.stderr.is_empty(), "{out:?}");
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            v,
            json!({"schema": concat!(json_name!(), "-error"), "version": 1, "command": command,
            "code": "refused", "by": json_name!(), "what": what, "why": why, "next": next,
            "lines": lines, "text": body, "args": {}})
        );
        assert!(out.stdout.ends_with(b"\n"));
    } else {
        assert!(out.stdout.is_empty(), "{out:?}");
        assert_eq!(out.stderr, format!("{body}\n").as_bytes());
    }
}
fn warning(file: &Path, home: &Path, why: &str) -> String {
    format!(
        "{} queue: cannot add {} to {}: {why}; status and pending need its path\n",
        me!(),
        file.display(),
        home.join(".shipmaster/queues").display()
    )
}
fn usage(command: &str) -> String {
    let tail = match command {
        "status" => "status <file> [--json]",
        "pending" => "pending <file> [--json]",
        "queue" => "queue <file> [--once]",
        "answer" => "answer <file> <id> <choice> [--note] [--json]",
        "close" => "close <file> <project> <id>... --from-report|--pr=<number>",
        "watch" => {
            "watch <file> <project> <id> [--json] [--after=<cursor>] [--limit=<n>] [--follow]"
        }
        "run" => "run <project> <item> [--dry-run] | shipmaster --version",
        _ => unreachable!(),
    };
    format!("{me}: usage: {me} {tail}", me = me!())
}
fn assert_usage(out: &Output, command: &str, j: bool) {
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let line = usage(command);
    if j {
        assert!(out.stderr.is_empty(), "{out:?}");
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            v,
            json!({"schema": concat!(json_name!(), "-error"), "version":1, "command":command,
            "by":json_name!(), "code":"usage", "what":line.strip_prefix("shipmaster: usage: ").unwrap(),
            "why":"", "next":"", "text":line, "lines":[line], "args":{}})
        );
    } else {
        assert!(out.stdout.is_empty());
        assert_eq!(out.stderr, format!("{line}\n").as_bytes());
    }
}
#[test]
fn queue_records_its_canonical_path_once() {
    let f = Fixture::new("records");
    symlink(f.q("q1.toml"), f.q("link.toml")).unwrap();
    for args in [
        vec!["queue", "../queue/q1.toml", "--once"],
        vec!["queue", f.q("q1.toml").to_str().unwrap()],
        vec!["queue", f.q("link.toml").to_str().unwrap(), "--once"],
    ] {
        ok(&f.run("other", &args));
        assert!(
            f.c.home.join(".shipmaster/queues").is_file(),
            "queue did not record its canonical path"
        );
        assert_eq!(
            fs::read(f.c.home.join(".shipmaster/queues")).unwrap(),
            format!("{}\n", f.q("q1.toml").display()).as_bytes()
        );
    }
    let home = f.p("lock-home");
    fs::create_dir(&home).unwrap();
    symlink(f.p("other"), f.q("q2.toml.orq")).unwrap();
    let mut cmd = f.command(
        "other",
        &["queue", f.q("q2.toml").to_str().unwrap(), "--once"],
    );
    cmd.env("HOME", &home);
    let out = run(cmd);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    let folder = f.q("q2.toml.orq");
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: the queue lock of {file} cannot be taken\nWhy: queue lock failed: {folder} is a symlink\nNext: fix what the Why line says ({me} keeps its queue lock and its logs in {folder}), then run {me} queue again\n",
            me = me!(),
            file = f.q("q2.toml").display(),
            folder = folder.display()
        )
    );
    assert_eq!(
        fs::read(home.join(".shipmaster/queues")).unwrap(),
        format!("{}\n", f.q("q2.toml").display()).as_bytes()
    );
    let clean = f.p("refused-home");
    fs::create_dir(&clean).unwrap();
    fs::write(f.q("bad.toml"), "[limits]\nsessions = 3\n").unwrap();
    f.queue(
        "notify.toml",
        &["p1"],
        &format!(
            "[run]\nflags = [{}]\n",
            json!(format!("--notify={}", f.p("missing-program").display()))
        ),
    );
    for file in ["bad.toml", "notify.toml", "q1.toml"] {
        for marker in ["SHIPMASTER_SESSION", "ORQ_SESSION"] {
            let mut cmd = f.command("other", &["queue", f.q(file).to_str().unwrap(), "--once"]);
            cmd.env("HOME", &clean);
            if file == "q1.toml" {
                cmd.env(marker, "");
            }
            assert_eq!(run(cmd).status.code(), Some(1));
            assert!(!clean.join(".shipmaster").exists());
        }
    }
}
#[test]
fn status_and_pending_find_the_file_of_the_project() {
    let f = Fixture::new("find");
    f.list(&["q1.toml", "q2.toml"]);
    for (cwd, q) in [
        ("p1", "q1.toml"),
        ("p1/sub", "q1.toml"),
        ("p1.orq", "q1.toml"),
        ("p1.orq/item-x", "q1.toml"),
        ("p2", "q2.toml"),
        ("p2.orq", "q2.toml"),
        ("p2.orq/item-x", "q2.toml"),
        ("p2-trees", "q2.toml"),
    ] {
        for command in ["status", "pending"] {
            for j in [false, true] {
                f.equivalent(cwd, &f.q(q), command, j);
            }
        }
    }
}
#[test]
fn no_match_says_what_was_looked_at() {
    let f = Fixture::new("no-match");
    fs::write(f.q("bad.toml"), "[limits]\nsessions = 3\n").unwrap();
    for (cwd, lines, n, m, first) in [
        ("p1", format!("{}\n", f.q("q2.toml").display()), 1, 0, None),
        (
            "other",
            format!(
                "{}\n{}\n",
                f.q("q1.toml").display(),
                f.q("q2.toml").display()
            ),
            2,
            0,
            None,
        ),
        (
            "p1",
            format!(
                "{}\n{}\n",
                f.q("missing.toml").display(),
                f.q("q2.toml").display()
            ),
            2,
            1,
            Some((
                f.q("missing.toml"),
                format!("{} does not exist", f.q("missing.toml").display()),
            )),
        ),
        (
            "p1",
            format!(
                "{}\n{}\n",
                f.q("q2.toml").display(),
                f.q("bad.toml").display()
            ),
            2,
            1,
            Some((
                f.q("bad.toml"),
                "limits.sessions is 3; it must be from 1 to 2".into(),
            )),
        ),
        (
            "p1",
            format!(
                "queue/q1.toml\n\n{}\n{}\n",
                f.q("missing.toml").display(),
                f.q("q2.toml").display()
            ),
            3,
            2,
            Some((
                PathBuf::from("queue/q1.toml"),
                "it is not an absolute path".into(),
            )),
        ),
    ] {
        f.list_at(&f.c.home, &lines);
        f.refusal(
            cwd,
            &f.no_match(
                cwd,
                n,
                m,
                first.as_ref().map(|(p, s)| (p.as_path(), s.as_str())),
            ),
        );
    }
}
#[test]
fn two_files_for_one_project_are_refused() {
    let f = Fixture::new("two");
    symlink(f.q("q1.toml"), f.q("link.toml")).unwrap();
    f.list(&["link.toml", "both.toml", "q1.toml"]);
    f.refusal("p1", &f.ambiguous("p1", &["q1.toml", "both.toml"]));
    for command in ["status", "pending"] {
        for j in [false, true] {
            f.equivalent("p2", &f.q("both.toml"), command, j);
        }
    }
    f.list(&["q1.toml", "link.toml", "q1.toml"]);
    for command in ["status", "pending"] {
        for j in [false, true] {
            f.equivalent("p1", &f.q("q1.toml"), command, j);
        }
    }
    f.c.init_at(&f.p("p1/sub"));
    f.c.git_ok(&f.p("p1/sub"), &["commit", "--allow-empty", "-m", "nested"]);
    fs::write(
        f.q("nested.toml"),
        format!("[projects.nested]\npath = {}\n", json!(f.p("p1/sub"))),
    )
    .unwrap();
    f.list(&["q1.toml", "nested.toml"]);
    f.refusal(
        "p1/sub",
        &f.ambiguous("p1/sub", &["q1.toml", "nested.toml"]),
    );
    for command in ["status", "pending"] {
        f.equivalent("p1", &f.q("q1.toml"), command, false);
    }
}
#[test]
fn one_match_runs_beside_lines_that_cannot_be_used() {
    let f = Fixture::new("bad-lines");
    for tail in ["[limits]\nsessions = 3\n", "[limits]\nwip = 9\n"] {
        f.queue("bad.toml", &["p1"], tail);
        f.list_at(
            &f.c.home,
            &format!(
                "queue/q1.toml\r\n{}\r\n{}\r\n{}\r\n",
                f.q("missing.toml").display(),
                f.q("bad.toml").display(),
                f.q("q1.toml").display()
            ),
        );
        for command in ["status", "pending"] {
            for j in [false, true] {
                f.equivalent("p1", &f.q("q1.toml"), command, j);
            }
        }
    }
}
#[test]
fn a_list_that_cannot_be_read_is_refused() {
    for kind in ["link", "fifo", "large"] {
        let f = Fixture::new(kind);
        let list = f.c.home.join(".shipmaster/queues");
        fs::create_dir(list.parent().unwrap()).unwrap();
        let suffix = match kind {
            "link" => {
                symlink(f.q("q1.toml"), &list).unwrap();
                "is a symlink"
            }
            "fifo" => {
                assert!(
                    Command::new("/usr/bin/mkfifo")
                        .arg(&list)
                        .status()
                        .unwrap()
                        .success()
                );
                "is not a regular file"
            }
            _ => {
                fs::write(&list, vec![b'x'; 65_537]).unwrap();
                "is larger than 64 KiB"
            }
        };
        ok(&f.run("p1", &["status", f.q("q1.toml").to_str().unwrap()]));
        f.refusal(
            "p1",
            &[
                format!("the list of queue files {} cannot be read", list.display()),
                format!("{} {suffix}", list.display()),
                format!(
                    "give the queue file's path: {} COMMAND <file>; or fix the list",
                    me!()
                ),
            ],
        );
    }
}
#[test]
fn a_file_whose_project_holds_the_list_is_neither_recorded_nor_used() {
    for layout in ["project", "orq", "linked-orq", "linked-home"] {
        let f = Fixture::new(layout);
        let home = match layout {
            "project" => f.p("p2/home"),
            "orq" => {
                fs::remove_file(f.p("p2.orq")).unwrap();
                fs::create_dir(f.p("p2.orq")).unwrap();
                f.p("p2.orq")
            }
            "linked-orq" => f.p("p2-trees"),
            _ => {
                fs::create_dir(f.p("p2/home")).unwrap();
                symlink(f.p("p2/home"), f.p("linked-home")).unwrap();
                f.p("linked-home")
            }
        };
        fs::create_dir_all(&home).unwrap();
        let why = "the folder of project p2 or its .orq folder holds the list";
        let mut cmd = f.command(
            "other",
            &["queue", f.q("q2.toml").to_str().unwrap(), "--once"],
        );
        cmd.env("HOME", &home);
        let out = run(cmd);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert_eq!(text(&out.stderr), warning(&f.q("q2.toml"), &home, why));
        assert!(!home.join(".shipmaster").exists());
        f.list_at(&home, &format!("{}\n", f.q("q2.toml").display()));
        for command in ["status", "pending"] {
            for j in [false, true] {
                let args = if j {
                    vec![command, "--json"]
                } else {
                    vec![command]
                };
                let mut cmd = f.command("p2", &args);
                cmd.env("HOME", &home);
                let fields = [
                    format!(
                        "no queue file in {} names the project of {}",
                        home.join(".shipmaster/queues").display(),
                        f.p("p2").display()
                    ),
                    format!(
                        "it lists 1, and 1 cannot be used: {}: {why}",
                        f.q("q2.toml").display()
                    ),
                    format!(
                        "give the queue file's path: {me} COMMAND <file>; if the list does not have it, {me} queue <file> adds it, and also starts its items",
                        me = me!()
                    ),
                ];
                refusal(&run(cmd), command, &fields, j);
            }
        }
        f.list_at(
            &home,
            &format!(
                "{}\n{}\n",
                f.q("q1.toml").display(),
                f.q("both.toml").display()
            ),
        );
        for command in ["status", "pending"] {
            let mut found = f.command("p1", &[command]);
            found.env("HOME", &home);
            let mut typed = f.command("p1", &[command, f.q("q1.toml").to_str().unwrap()]);
            typed.env("HOME", &home);
            let (a, b) = (run(found), run(typed));
            ok(&a);
            ok(&b);
            assert_eq!(a.stdout, b.stdout);
        }
    }
}
#[test]
fn a_list_that_cannot_be_written_never_stops_the_queue() {
    for kind in ["folder-link", "fifo", "full", "locked", "known-readonly"] {
        let f = Fixture::new(kind);
        let good_home = f.p("good-home");
        fs::create_dir(&good_home).unwrap();
        let mut good = f.command(
            "other",
            &["queue", f.q("q1.toml").to_str().unwrap(), "--once"],
        );
        good.env("HOME", &good_home);
        let expected = run(good);
        ok(&expected);
        let folder = f.c.home.join(".shipmaster");
        let list = folder.join("queues");
        let target = f.p("target");
        fs::create_dir(&target).unwrap();
        let mut held = None;
        let why = match kind {
            "folder-link" => {
                symlink(&target, &folder).unwrap();
                format!("{} is a symlink", folder.display())
            }
            "fifo" => {
                fs::create_dir(&folder).unwrap();
                assert!(
                    Command::new("/usr/bin/mkfifo")
                        .arg(&list)
                        .status()
                        .unwrap()
                        .success()
                );
                format!("{} is not a regular file", list.display())
            }
            "full" => {
                f.list_at(&f.c.home, &"x".repeat(65_536));
                format!("{} is full, it holds at most 64 KiB", list.display())
            }
            "locked" => {
                f.list_at(&f.c.home, "/old.toml\n");
                let file = File::open(&list).unwrap();
                file.lock().unwrap();
                held = Some(file);
                format!("another process holds the lock of {}", list.display())
            }
            _ => {
                f.list(&["q1.toml"]);
                fs::set_permissions(&list, fs::Permissions::from_mode(0o400)).unwrap();
                String::new()
            }
        };
        let before = if matches!(kind, "full" | "locked" | "known-readonly") {
            Some(fs::read(&list).unwrap())
        } else {
            None
        };
        let out = f.run(
            "other",
            &["queue", f.q("q1.toml").to_str().unwrap(), "--once"],
        );
        assert_eq!(out.status.code(), expected.status.code(), "{out:?}");
        assert_eq!(out.stdout, expected.stdout);
        if kind == "known-readonly" {
            assert!(out.stderr.is_empty(), "{out:?}");
        } else {
            assert_eq!(text(&out.stderr), warning(&f.q("q1.toml"), &f.c.home, &why));
        }
        if let Some(bytes) = before {
            assert_eq!(fs::read(&list).unwrap(), bytes);
        }
        assert!(fs::read_dir(&target).unwrap().next().is_none());
        drop(held);
    }
}
#[test]
fn with_no_list_the_usage_line_stays() {
    let f = Fixture::new("usage");
    fs::create_dir(f.p("other/relative-home")).unwrap();
    f.list_at(
        &f.p("other/relative-home"),
        &format!("{}\n", f.q("q1.toml").display()),
    );
    fs::write(f.p("home-file"), "not a folder").unwrap();
    for home in [
        None,
        Some(PathBuf::new()),
        Some(PathBuf::from("relative-home")),
        Some(f.p("no-home")),
        Some(f.p("home-file")),
        Some(f.c.home.clone()),
    ] {
        for command in ["status", "pending"] {
            for j in [false, true] {
                let args = if j {
                    vec![command, "--json"]
                } else {
                    vec![command]
                };
                let mut cmd = f.command("other", &args);
                if let Some(home) = &home {
                    cmd.env("HOME", home);
                } else {
                    cmd.env_remove("HOME");
                }
                assert_usage(&run(cmd), command, j);
            }
        }
    }
    for contents in [None, Some(""), Some("\n\r\n\n")] {
        fs::create_dir_all(f.c.home.join(".shipmaster")).unwrap();
        if let Some(contents) = contents {
            f.list_at(&f.c.home, contents);
        }
        for command in ["status", "pending"] {
            for j in [false, true] {
                let args = if j {
                    vec![command, "--json"]
                } else {
                    vec![command]
                };
                assert_usage(&f.run("p1", &args), command, j);
            }
        }
    }
    let mut cmd = f.command(
        "other",
        &["queue", f.q("q1.toml").to_str().unwrap(), "--once"],
    );
    cmd.env_remove("HOME");
    ok(&run(cmd));
}
#[test]
fn a_session_gets_no_path() {
    let f = Fixture::new("session");
    for fifo in [false, true] {
        f.list(&["q1.toml"]);
        if fifo {
            let list = f.c.home.join(".shipmaster/queues");
            fs::remove_file(&list).unwrap();
            assert!(
                Command::new("/usr/bin/mkfifo")
                    .arg(&list)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        for marker in ["SHIPMASTER_SESSION", "ORQ_SESSION"] {
            for value in ["1", ""] {
                for command in ["status", "pending"] {
                    for j in [false, true] {
                        let args = if j {
                            vec![command, "--json"]
                        } else {
                            vec![command]
                        };
                        let mut cmd = f.command("p1", &args);
                        cmd.env(marker, value);
                        let out = run(cmd);
                        assert_usage(&out, command, j);
                        assert!(!text(&out.stdout).contains(f.q("q1.toml").to_str().unwrap()));
                        assert!(!text(&out.stderr).contains(f.q("q1.toml").to_str().unwrap()));
                    }
                }
                let mut cmd = f.command("p1", &["status", f.q("q1.toml").to_str().unwrap()]);
                cmd.env(marker, value);
                ok(&run(cmd));
            }
        }
    }
}
#[test]
fn the_other_commands_keep_a_typed_path() {
    let f = Fixture::new("other-commands");
    f.list(&["q1.toml"]);
    let before = fs::read(f.c.home.join(".shipmaster/queues")).unwrap();
    for args in [
        vec!["queue"],
        vec!["queue", "--once"],
        vec!["answer"],
        vec!["answer", "x", "hold"],
        vec!["close"],
        vec!["close", "p1", "901", "--pr=1"],
        vec!["watch"],
        vec!["watch", "p1", "901"],
        vec!["run", ".", "901", "--queue="],
        vec!["run", ".", "901", "--worktree", "--queue="],
        vec!["status", "--bogus"],
        vec!["pending", "--bogus"],
        vec!["status", "a", "b"],
    ] {
        assert_usage(&f.run("p1", &args), args[0], false);
    }
    assert_eq!(
        fs::read(f.c.home.join(".shipmaster/queues")).unwrap(),
        before
    );
}
