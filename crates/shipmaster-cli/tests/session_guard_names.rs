#![allow(dead_code)]
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use support::*;

const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const USAGE: &str = concat!(
    me!(),
    ": usage: ",
    me!(),
    " run <project> <item> [--dry-run] | ",
    me!(),
    " --version\n"
);
const REFUSED: &str = concat!(
    me!(),
    " refused: ",
    me!(),
    " run does not run inside an agent session that ",
    me!(),
    " started\nWhy: SHIPMASTER_SESSION or ORQ_SESSION is set, and ",
    me!(),
    " sets both in every agent session it starts; a session must not start an item's run\nNext: run ",
    me!(),
    " run from your own shell, outside every agent session; if this shell is not one, run unset SHIPMASTER_SESSION ORQ_SESSION, then run ",
    me!(),
    " run again\n"
);

fn prepare(name: &str) -> Case {
    let c = Case::new(name);
    c.init();
    for (path, content) in [
        (".shipcraft.toml", include_str!("fixtures/shipcraft.toml")),
        (
            ".shipcraft/briefs/red.md",
            include_str!("fixtures/brief-red.md"),
        ),
        (
            ".shipcraft/briefs/green.md",
            include_str!("fixtures/brief-green.md"),
        ),
        ("README.md", "teh word\n"),
        (
            "docs/items/item-901-readme-word.md",
            include_str!("fixtures/item-901-readme-word.md"),
        ),
    ] {
        c.write(path, content);
    }
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "baseline"]);
    let calls = quote(&c.root.join("calls"));
    for name in ["codex", "claude", "gh", "shipcraft", "notify"] {
        let body = match name {
            "shipcraft" => format!(
                "printf 'shipcraft <%s>\\n' \"$1\" >> {calls}\ncase \"$1\" in status) /bin/cat {} ;; *) exit 97 ;; esac",
                quote(&fixture("status.txt"))
            ),
            "notify" => "exit 0".into(),
            _ => format!("printf '%s\\n' '{name}' >> {calls}\nexit 97"),
        };
        let path = c.root.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fs::create_dir(c.root.join("tmp")).unwrap();
    fs::create_dir(c.root.join("queues")).unwrap();
    fs::write(
        c.root.join("queues/q.toml"),
        format!(
            "[limits]\nsessions = 1\nrunners = 1\n[projects.p1]\npath = {}\n",
            serde_json::to_string(c.project.to_str().unwrap()).unwrap()
        ),
    )
    .unwrap();
    c
}

fn command(c: &Case, args: &[&str], session: Option<&str>) -> Command {
    let mut cmd = c.clean_command(Path::new(BIN), &c.project);
    cmd.args(args)
        .env("PATH", c.child_path())
        .env("TMPDIR", c.root.join("tmp"));
    for name in [
        "GH_TOKEN",
        "GITHUB_TOKEN",
        "GH_ENTERPRISE_TOKEN",
        "GITHUB_ENTERPRISE_TOKEN",
        "GH_HOST",
        "GH_REPO",
        "GH_CONFIG_DIR",
        "ORQ_SESSION",
        "SHIPMASTER_SESSION",
    ] {
        cmd.env_remove(name);
    }
    if let Some(value) = session {
        cmd.env("ORQ_SESSION", value);
    }
    cmd
}

// Include folders and symlink targets as well as every regular file's bytes.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Entry {
    Folder,
    File(Vec<u8>),
    Link(PathBuf),
}
fn tree(root: &Path) -> Vec<(PathBuf, Entry)> {
    fn visit(root: &Path, path: &Path, out: &mut Vec<(PathBuf, Entry)>) {
        let meta = fs::symlink_metadata(path).unwrap();
        let entry = if meta.file_type().is_symlink() {
            Entry::Link(fs::read_link(path).unwrap())
        } else if meta.is_dir() {
            for child in fs::read_dir(path).unwrap() {
                visit(root, &child.unwrap().path(), out);
            }
            Entry::Folder
        } else {
            Entry::File(fs::read(path).unwrap())
        };
        out.push((path.strip_prefix(root).unwrap().into(), entry));
    }
    let mut out = vec![];
    visit(root, root, &mut out);
    out.sort();
    out
}
fn exact(out: &Output, code: i32, stderr: &str) {
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(text(&out.stderr), stderr, "{out:?}");
}

const SETTINGS: &[&[(&str, &str)]] = &[
    &[("SHIPMASTER_SESSION", "125")],
    &[("SHIPMASTER_SESSION", "")],
    &[("ORQ_SESSION", "125")],
    &[("ORQ_SESSION", "")],
    &[("SHIPMASTER_SESSION", "125"), ("ORQ_SESSION", "125")],
];
fn inside(c: &Case, args: &[&str], settings: &[(&str, &str)]) -> Command {
    let mut cmd = command(c, args, None);
    cmd.envs(settings.iter().copied());
    cmd
}
fn refusal(command: &str) -> String {
    let (reason, next) = match command {
        "run" => (
            "a session must not start an item's run",
            "run shipmaster run",
        ),
        "queue" => (
            "a session must not start the queue or change what it runs",
            "run shipmaster queue",
        ),
        "answer" => ("a session never answers for a person", "answer"),
        _ => panic!("unknown command"),
    };
    format!(
        "shipmaster refused: shipmaster {command} does not run inside an agent session that shipmaster started\nWhy: SHIPMASTER_SESSION or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; {reason}\nNext: {next} from your own shell, outside every agent session; if this shell is not one, run unset SHIPMASTER_SESSION ORQ_SESSION, then run shipmaster {command} again\n"
    )
}
#[test]
fn write_commands_refuse_when_either_session_variable_is_set() {
    let c = prepare("125-write-guard");
    let p = c.project.to_str().unwrap();
    let q = c.root.join("queues/q.toml");
    let q = q.to_str().unwrap();
    let missing = c.root.join("missing");
    let missing = missing.to_str().unwrap();
    let before = tree(&c.root);
    for settings in SETTINGS {
        // Missing paths prove that the guard runs before input validation and reads.
        for args in [
            vec!["run", p, "901"],
            vec!["run", p, "901", "--worktree"],
            vec!["queue", q],
            vec!["queue", q, "--once"],
            vec!["answer", q, "p1/901", "retry"],
            vec!["answer", q, "p1/901", "hold"],
            vec!["run", missing, "901"],
            vec!["queue", missing],
            vec!["answer", missing, "p1/901", "hold"],
        ] {
            let out = inside(&c, &args, settings).output().unwrap();
            exact(&out, 1, &refusal(args[0]));
            assert_eq!(tree(&c.root), before, "{args:?}, {settings:?}");
        }
        let out = inside(
            &c,
            &["answer", missing, "p1/901", "retry", "--json"],
            settings,
        )
        .output()
        .unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["schema"], "shipmaster-error");
        assert_eq!(v["code"], "answer_in_agent_session");
        assert_eq!(v["text"], refusal("answer").trim_end());
        assert_eq!(tree(&c.root), before);
        for args in [
            vec!["run"],
            vec!["queue", q, "--bogus"],
            vec!["answer", q, "p1/901", "bogus"],
        ] {
            let out = inside(&c, &args, settings).output().unwrap();
            assert_eq!(out.status.code(), Some(2), "{out:?}");
            assert!(out.stdout.is_empty());
            assert!(text(&out.stderr).starts_with("shipmaster: usage:"));
            assert_eq!(tree(&c.root), before);
        }
    }
    assert!(!c.root.join("calls").exists());
}
#[test]
fn a_dry_run_and_the_read_commands_run_with_either_session_variable_set() {
    let c = prepare("125-read-controls");
    let p = c.project.to_str().unwrap();
    let q = c.root.join("queues/q.toml");
    let q = q.to_str().unwrap();
    for args in [
        vec!["run", p, "901", "--dry-run"],
        vec!["status", q],
        vec!["pending", q],
        vec!["report", p],
        vec!["--version"],
    ] {
        let outside = command(&c, &args, None).output().unwrap();
        assert_eq!(
            outside.status.code(),
            Some(if args[0] == "report" { 1 } else { 0 }),
            "{args:?}: {outside:?}"
        );
        for settings in SETTINGS {
            let out = inside(&c, &args, settings).output().unwrap();
            assert_eq!(
                out.status.code(),
                outside.status.code(),
                "{args:?}: {out:?}"
            );
            assert_eq!(out.stdout, outside.stdout, "{args:?}");
            assert_eq!(out.stderr, outside.stderr, "{args:?}");
        }
    }
}
