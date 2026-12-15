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

#[test]
fn a_run_inside_an_agent_session_is_refused_before_anything_is_read_or_started() {
    let c = prepare("073-refusal");
    let p = c.project.to_str().unwrap();
    let queue = format!("--queue={}", c.root.join("queues/q.toml").display());
    let notify = format!("--notify={}", c.root.join("bin/notify").display());
    let missing = c.root.join("none");
    let before = tree(&c.root);
    for marker in ["073", ""] {
        for args in [
            vec!["run", p, "901"],
            vec!["run", p, "901", "--worktree"],
            vec!["run", p, "901", "--draft"],
            vec![
                "run",
                p,
                "901",
                "--pack",
                "--ci-cap=3",
                "--review-cap=2",
                "--merge-wait=5",
                &notify,
            ],
            vec!["run", p, "901", &queue],
            vec!["run", p, "901", "--worktree", &queue],
            vec!["run", missing.to_str().unwrap(), "901"],
        ] {
            let out = command(&c, &args, Some(marker)).output().unwrap();
            exact(&out, 1, REFUSED);
            assert_eq!(tree(&c.root), before, "{args:?}, marker={marker:?}");
        }
    }
    assert!(!c.root.join("calls").exists());
}

#[test]
fn a_dry_run_inside_an_agent_session_prints_the_same_plan() {
    let c = prepare("073-dry-run");
    let args = ["run", c.project.to_str().unwrap(), "901", "--dry-run"];
    let outside = command(&c, &args, None).output().unwrap();
    assert_eq!(outside.status.code(), Some(0), "{outside:?}");
    assert!(!outside.stdout.is_empty());
    for marker in ["073", ""] {
        let inside = command(&c, &args, Some(marker)).output().unwrap();
        assert_eq!(inside.status.code(), Some(0), "{inside:?}");
        assert_eq!(inside.stdout, outside.stdout);
        assert_eq!(inside.stderr, outside.stderr);
    }
}

#[test]
fn usage_errors_come_before_the_session_check() {
    let c = prepare("073-usage");
    let p = c.project.to_str().unwrap();
    let queue = format!("--queue={}", c.root.join("queues/q.toml").display());
    let before = tree(&c.root);
    for args in [
        vec!["run"],
        vec!["run", p],
        vec!["run", p, "901", "--bogus"],
        vec!["run", p, "901", "--ci-cap=9"],
        vec!["run", p, "901", "--merge-wait=10081"],
        vec!["run", p, "docs/items/item-901-readme-word.md", &queue],
    ] {
        exact(&command(&c, &args, Some("073")).output().unwrap(), 2, USAGE);
        assert_eq!(tree(&c.root), before, "{args:?}");
    }
    assert!(!c.root.join("calls").exists());
}
