//! Item 072: queue merge-wait flags through the real binary, without live tools.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::json;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use support::{Case, quote, text};

const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
struct Fixture {
    c: Case,
    p: PathBuf,
    q: PathBuf,
    d: PathBuf,
}
impl Fixture {
    fn new(name: &str, flags: &[&str]) -> Self {
        let c = Case::new(name);
        for dir in ["queues", "tmp"] {
            fs::create_dir(c.root.join(dir)).unwrap();
        }
        let f = Self {
            p: c.root.join("p1"),
            q: c.root.join("queues/q.toml"),
            d: c.root.join("queues/q.toml.orq"),
            c,
        };
        f.fake(
            "shipcraft",
            &format!(
                "echo \"$*\" >> {}\nexit 97",
                quote(&f.c.root.join("shipcraft.calls"))
            ),
        );
        for name in ["gh", "codex", "claude"] {
            f.fake(
                name,
                &format!(
                    "echo \"$0 $*\" >> {}\nexit 97",
                    quote(&f.c.root.join("calls"))
                ),
            );
        }
        f.c.init_at(&f.p);
        for (path, body) in [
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
            ("docs/items/item-901-w.md", "# Item 901: w\n\nArea: a\n"),
        ] {
            f.c.write_at(&f.p, path, body);
        }
        f.c.git_ok(&f.p, &["add", "--all"]);
        f.c.git_ok(&f.p, &["commit", "-m", "baseline"]);
        fs::write(
            &f.q,
            format!(
                "[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 901\"]\n[run]\nflags = {}\n",
                json!(f.p),
                json!(flags)
            ),
        )
        .unwrap();
        f
    }
    fn fake(&self, name: &str, body: &str) {
        let path = self.c.root.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn command(&self) -> Command {
        let mut cmd = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        cmd.env(
            "PATH",
            format!("{}:/usr/bin:/bin", self.c.root.join("bin").display()),
        )
        .env("TMPDIR", self.c.root.join("tmp"))
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION");
        for key in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
            "GH_HOST",
            "GH_REPO",
            "GH_CONFIG_DIR",
        ] {
            cmd.env_remove(key);
        }
        cmd
    }
}

#[test]
fn orq_queue_passes_merge_wait_to_its_child_as_written() {
    let f = Fixture::new("072-child", &["--merge-wait=060"]);
    let out = f.command().arg("queue").arg(&f.q).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let stdout = text(&out.stdout);
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(lines.len(), 3, "{stdout}");
    assert!(
        lines[0].starts_with(concat!(me!(), " queue: started p1 901 (fresh), pid ")),
        "{stdout}"
    );
    assert!(
        lines[1].starts_with(concat!(me!(), " queue: p1 901 ended with exit 1, pid ")),
        "{stdout}"
    );
    assert_eq!(
        lines[2],
        format!(
            "{me} queue: done: no child runs, no item lock is held, and nothing in Now can start that this {me} queue has not started already; {me} status {} says why the others wait",
            f.q.display(),
            me = me!()
        )
    );
    let log = fs::read_to_string(f.d.join("logs/p1-901.log")).unwrap();
    assert_eq!(
        log.lines().next().unwrap(),
        format!(
            "{me} queue: starting {} run {} 901 --worktree --queue={} --merge-wait=060",
            fs::canonicalize(BIN).unwrap().display(),
            f.p.display(),
            f.q.display(),
            me = me!()
        )
    );
    assert!(!log.contains(concat!(me!(), ": usage:")), "{log}");
    assert!(
        log.lines().last().unwrap().ends_with("ended with exit 1"),
        "{log}"
    );
    assert!(f.c.root.join("shipcraft.calls").exists());
    assert!(!f.c.root.join("calls").exists());
}

#[test]
fn a_bad_merge_wait_refuses_orq_queue_and_a_queue_run_before_any_write() {
    let f = Fixture::new("072-refused", &["--pack", "--merge-wait=10081"]);
    let want = format!(
        "{me} refused: queue file {} is not valid\nWhy: run.flags has `--merge-wait=10081`; --merge-wait= takes one to five digits, 0 to 10080 minutes, as {me} run does\nNext: fix the queue file and run again\n",
        f.q.display(),
        me = me!()
    );
    for args in [
        vec!["queue".to_owned(), f.q.display().to_string()],
        vec![
            "run".to_owned(),
            f.p.display().to_string(),
            "901".to_owned(),
            format!("--queue={}", f.q.display()),
        ],
    ] {
        let out = f.command().args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        assert_eq!(text(&out.stderr), want, "{args:?}");
        for path in [
            &f.d,
            &f.c.root.join("shipcraft.calls"),
            &f.c.root.join("calls"),
            &f.p.join(".git/orq"),
        ] {
            assert!(!path.exists(), "unexpected write: {}", path.display());
        }
    }
}
