//! Item 031: real local git, exact fetch arguments and read-only base state.
#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{BaseRead, BaseState, RemoteBase, ToolError};
use std::os::unix::fs::PermissionsExt;
use std::{
    fs,
    path::{Path, PathBuf},
};
use support::{Case, quote};
#[derive(Debug, PartialEq, Eq)]
struct Stamp {
    path: PathBuf,
    mode: u32,
    kind: &'static str,
    bytes: Vec<u8>,
    modified: std::time::SystemTime,
}
fn snap(root: &Path) -> Vec<Stamp> {
    fn walk(p: &Path, out: &mut Vec<Stamp>) {
        let m = fs::symlink_metadata(p).unwrap();
        let (kind, bytes) = if m.file_type().is_symlink() {
            (
                "link",
                fs::read_link(p)
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes()
                    .to_vec(),
            )
        } else if m.is_dir() {
            ("dir", vec![])
        } else {
            ("file", fs::read(p).unwrap())
        };
        out.push(Stamp {
            path: p.into(),
            mode: m.permissions().mode(),
            kind,
            bytes,
            modified: m.modified().unwrap(),
        });
        if m.is_dir() {
            for e in fs::read_dir(p).unwrap() {
                walk(&e.unwrap().path(), out);
            }
        }
    }
    let mut out = vec![];
    walk(root, &mut out);
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

const FETCH: &str = "fetch --refmap= --no-tags --no-prune --no-write-fetch-head --no-recurse-submodules --no-auto-maintenance --quiet origin +refs/heads/main:refs/remotes/origin/main";
const READS: [&str; 7] = [
    "remote get-url origin",
    "symbolic-ref --quiet refs/remotes/origin/main",
    "for-each-ref --format=%(refname) %(symref) refs/heads",
    "rev-parse --path-format=absolute --git-common-dir",
    "rev-parse --verify --quiet refs/remotes/origin/main^{commit}",
    "rev-parse --verify --quiet refs/heads/main^{commit}",
    "rev-list --count refs/heads/main..refs/remotes/origin/main --",
];
const NOENV: &str = "unset unset unset unset";
struct Fixture {
    c: Case,
    o: PathBuf,
    u: PathBuf,
    x: PathBuf,
    p: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(name);
        let f = Self {
            o: c.root.join("origin.git"),
            u: c.root.join("up"),
            x: c.root.join("x"),
            p: c.root.join("p"),
            c,
        };
        for dir in [&f.o, &f.u, &f.x, &f.p] {
            fs::create_dir(dir).unwrap();
        }
        f.sh(&f.o, &["init", "--bare", "-b", "main"]);
        f.c.no_auto_maintenance_at(&f.o);
        f.c.init_at(&f.u);
        f.sh(&f.u, &["commit", "--allow-empty", "-m", "u1"]);
        f.sh(&f.u, &["push", f.o.to_str().unwrap(), "main"]);
        f.c.init_at(&f.x);
        f.sh(&f.x, &["commit", "--allow-empty", "-m", "x"]);
        f.sh(&f.p, &["clone", f.o.to_str().unwrap(), "."]);
        f.c.no_auto_maintenance_at(&f.p);
        f.sh(&f.p, &["remote", "set-head", "origin", "-d"]);
        let shim = f.c.root.join("bin/git");
        fs::write(&shim, format!(r#"#!/bin/sh
printf '%s\n' "$*" >> {}
printf '%s %s %s %s\n' "${{GIT_TERMINAL_PROMPT-unset}}" "${{GIT_CONFIG_COUNT-unset}}" "${{GIT_CONFIG_KEY_0-unset}}" "${{GIT_CONFIG_VALUE_0-unset}}" >> {}
exec {} "$@"
"#, quote(&f.c.root.join("calls")), quote(&f.c.root.join("envs")), quote(&f.c.git_program))).unwrap();
        fs::set_permissions(shim, fs::Permissions::from_mode(0o755)).unwrap();
        f
    }
    fn sh(&self, dir: &Path, args: &[&str]) -> String {
        let out = self
            .c
            .clean_command(&self.c.git_program, dir)
            .env("LC_ALL", "C")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "maintenance.auto=false",
                "-c",
                "gc.auto=0",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout)
            .unwrap()
            .trim_end_matches('\n')
            .into()
    }
    fn git(&self, dir: &Path) -> GitCli {
        GitCli::with_program(dir, &self.c.root.join("bin/git")).with_environment(&[
            ("PATH", "/usr/bin:/bin"),
            ("HOME", self.c.home.to_str().unwrap()),
            ("LC_ALL", "C"),
            ("GIT_TERMINAL_PROMPT", "1"),
        ])
    }
    fn lines(&self, name: &str) -> Vec<String> {
        fs::read_to_string(self.c.root.join(name))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
    fn clear_log(&self) {
        for name in ["calls", "envs"] {
            fs::write(self.c.root.join(name), "").unwrap();
        }
    }
    fn push2(&self) {
        for msg in ["u2", "u3"] {
            self.sh(&self.u, &["commit", "--allow-empty", "-m", msg]);
        }
        self.sh(&self.u, &["push", self.o.to_str().unwrap(), "main"]);
    }
    fn refs(&self, dir: &Path) -> Vec<String> {
        self.sh(dir, &["for-each-ref", "--format=%(refname) %(objectname)"])
            .lines()
            .map(str::to_owned)
            .collect()
    }
    fn fetched(&self, dir: &Path) {
        self.sh(
            dir,
            &[
                "fetch",
                "--no-write-fetch-head",
                "--no-auto-maintenance",
                "origin",
                "+refs/heads/main:refs/remotes/origin/main",
            ],
        );
    }
    fn only_origin_main_changed(&self, dir: &Path, before: &[String]) {
        let after = self.refs(dir);
        let other = |lines: &[String]| {
            lines
                .iter()
                .filter(|l| !l.starts_with("refs/remotes/origin/main "))
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(other(&after), other(before));
        assert!(after.contains(&format!(
            "refs/remotes/origin/main {}",
            self.sh(&self.o, &["rev-parse", "main"])
        )));
    }
}
#[test] // 9
fn base_state_reads_no_origin_unfetched_current_ahead_and_diverged_without_writes() {
    let f = Fixture::new("031-read");
    let before = snap(&f.x);
    assert_eq!(f.git(&f.x).base_state("main"), Ok(BaseState::NoOrigin));
    assert_eq!(f.lines("calls"), ["remote get-url origin"]);
    assert_eq!(f.lines("envs"), [NOENV]);
    assert_eq!(snap(&f.x), before);
    f.sh(&f.x, &["remote", "add", "origin", f.o.to_str().unwrap()]);
    assert_eq!(f.git(&f.x).base_state("main"), Ok(BaseState::NotFetched));
    f.clear_log();
    let before = snap(&f.p);
    assert_eq!(f.git(&f.p).base_state("main"), Ok(BaseState::Current));
    assert_eq!(f.lines("calls"), READS);
    assert_eq!(f.lines("envs"), [NOENV; 7]);
    assert_eq!(snap(&f.p), before);
    f.sh(&f.p, &["commit", "--allow-empty", "-m", "local"]);
    assert_eq!(f.git(&f.p).base_state("main"), Ok(BaseState::Current));
    f.push2();
    let before = snap(&f.p);
    assert_eq!(f.git(&f.p).base_state("main"), Ok(BaseState::Current));
    assert_eq!(snap(&f.p), before);
    f.fetched(&f.p);
    let before = snap(&f.p);
    assert_eq!(f.git(&f.p).base_state("main"), Ok(BaseState::Behind(2)));
    assert_eq!(snap(&f.p), before);
    let y = f.c.root.join("y");
    fs::create_dir(&y).unwrap();
    f.sh(&y, &["init", "-b", "trunk"]);
    f.c.no_auto_maintenance_at(&y);
    f.sh(&y, &["commit", "--allow-empty", "-m", "y"]);
    f.sh(&y, &["remote", "add", "origin", f.o.to_str().unwrap()]);
    f.fetched(&y);
    assert_eq!(
        f.git(&y).base_state("main"),
        Err(ToolError::Failed {
            what: "git rev-parse".into(),
            detail: "no local branch main".into()
        })
    );
}
#[test] // 10
fn fetch_updates_only_remote_main_even_with_local_branch_refmap_and_tag_config() {
    let f = Fixture::new("031-fetch");
    let p4 = f.c.root.join("p4");
    fs::create_dir(&p4).unwrap();
    f.sh(&p4, &["clone", f.o.to_str().unwrap(), "."]);
    f.c.no_auto_maintenance_at(&p4);
    f.sh(&p4, &["remote", "set-head", "origin", "-d"]);
    f.sh(&p4, &["switch", "-c", "work"]);
    f.sh(
        &p4,
        &[
            "config",
            "--add",
            "remote.origin.fetch",
            "+refs/heads/main:refs/heads/main",
        ],
    );
    f.sh(&f.p, &["branch", "item/901-w"]);
    f.sh(&f.p, &["config", "fetch.prune", "true"]);
    f.sh(&f.p, &["config", "remote.origin.tagOpt", "--tags"]);
    fs::write(f.p.join("README.md"), "x\n").unwrap();
    f.push2();
    f.sh(&f.u, &["branch", "other"]);
    f.sh(&f.u, &["tag", "v1"]);
    f.sh(&f.u, &["push", f.o.to_str().unwrap(), "other", "v1"]);
    let before = f.refs(&f.p);
    let m = f.sh(&f.p, &["rev-parse", "refs/heads/main"]);
    let status = f.sh(&f.p, &["status", "--porcelain"]);
    let before4 = f.refs(&p4);
    let m4 = f.sh(&p4, &["rev-parse", "refs/heads/main"]);
    assert_eq!(f.git(&f.p).fetch_base("main"), Ok(BaseState::Behind(2)));
    f.only_origin_main_changed(&f.p, &before);
    assert_eq!(f.sh(&f.p, &["tag", "-l"]), "");
    assert!(!f.p.join(".git/FETCH_HEAD").exists());
    assert_eq!(f.sh(&f.p, &["rev-parse", "refs/heads/main"]), m);
    assert_eq!(f.sh(&f.p, &["symbolic-ref", "HEAD"]), "refs/heads/main");
    assert_eq!(f.sh(&f.p, &["status", "--porcelain"]), status);
    let want: Vec<&str> = [
        "remote get-url origin",
        "symbolic-ref --quiet refs/remotes/origin/main",
        "for-each-ref --format=%(refname) %(symref) refs/heads",
        "rev-parse --path-format=absolute --git-common-dir",
        FETCH,
    ]
    .into_iter()
    .chain(READS)
    .collect();
    assert_eq!(f.lines("calls"), want);
    assert_eq!(
        f.lines("envs"),
        [
            NOENV,
            NOENV,
            NOENV,
            NOENV,
            "0 1 credential.interactive false",
            NOENV,
            NOENV,
            NOENV,
            NOENV,
            NOENV,
            NOENV,
            NOENV
        ]
    );
    assert_eq!(f.git(&p4).fetch_base("main"), Ok(BaseState::Behind(2)));
    assert_eq!(f.sh(&p4, &["rev-parse", "refs/heads/main"]), m4);
    f.only_origin_main_changed(&p4, &before4);
}
#[test] // 11
fn fetch_failures_keep_refs_and_report_first_fatal_line_and_no_origin_skips_fetch() {
    let f = Fixture::new("031-fetch-fail");
    let gone = f.c.root.join("gone.git");
    f.sh(
        &f.p,
        &["remote", "set-url", "origin", gone.to_str().unwrap()],
    );
    let before = f.refs(&f.p);
    assert_eq!(
        f.git(&f.p).fetch_base("main"),
        Err(ToolError::Failed {
            what: "git fetch".into(),
            detail: format!(
                "exit 128: fatal: '{}' does not appear to be a git repository",
                gone.display()
            )
        })
    );
    assert_eq!(f.refs(&f.p), before);
    let nm = f.c.root.join("nomain.git");
    fs::create_dir(&nm).unwrap();
    f.sh(&nm, &["init", "--bare", "-b", "trunk"]);
    f.c.no_auto_maintenance_at(&nm);
    f.sh(
        &f.u,
        &["push", nm.to_str().unwrap(), "main:refs/heads/trunk"],
    );
    f.sh(&f.p, &["remote", "set-url", "origin", nm.to_str().unwrap()]);
    assert_eq!(
        f.git(&f.p).fetch_base("main"),
        Err(ToolError::Failed {
            what: "git fetch".into(),
            detail: "exit 128: fatal: couldn't find remote ref refs/heads/main".into()
        })
    );
    assert_eq!(f.refs(&f.p), before);
    f.clear_log();
    assert_eq!(f.git(&f.x).fetch_base("main"), Ok(BaseState::NoOrigin));
    assert_eq!(f.lines("calls"), ["remote get-url origin"]);
}

#[test] // 16
fn symbolic_remote_main_rejects_reads_and_fetches_without_moving_local_main() {
    let f = Fixture::new("031-symbolic-main");
    f.sh(&f.p, &["commit", "--allow-empty", "-m", "local"]);
    let m = f.sh(&f.p, &["rev-parse", "refs/heads/main"]);
    f.push2();
    f.sh(
        &f.p,
        &[
            "symbolic-ref",
            "refs/remotes/origin/main",
            "refs/heads/main",
        ],
    );
    let before = f.refs(&f.p);
    let error = ToolError::Failed {
        what: "git symbolic-ref".into(),
        detail: "refs/remotes/origin/main is a symbolic ref to refs/heads/main".into(),
    };
    assert_eq!(f.git(&f.p).base_state("main"), Err(error.clone()));
    f.clear_log();
    assert_eq!(f.git(&f.p).fetch_base("main"), Err(error));
    assert_eq!(
        f.lines("calls"),
        [
            "remote get-url origin",
            "symbolic-ref --quiet refs/remotes/origin/main"
        ]
    );
    assert_eq!(f.refs(&f.p), before);
    assert_eq!(f.sh(&f.p, &["rev-parse", "refs/heads/main"]), m);
    assert!(!f.p.join(".git/FETCH_HEAD").exists());
}

#[test] // 18
fn symbolic_local_main_rejects_reads_and_fetches_without_moving_local_branches() {
    let f = Fixture::new("031-symbolic-local-main");
    f.sh(&f.p, &["commit", "--allow-empty", "-m", "local"]);
    f.push2();
    f.sh(&f.p, &["switch", "-c", "work"]);
    f.sh(
        &f.p,
        &[
            "symbolic-ref",
            "refs/heads/main",
            "refs/remotes/origin/main",
        ],
    );
    let m = f.sh(&f.p, &["rev-parse", "refs/heads/main"]);
    let before = f.refs(&f.p);
    let error = ToolError::Failed {
        what: "git for-each-ref".into(),
        detail: "refs/heads/main is a symbolic ref to refs/remotes/origin/main".into(),
    };
    assert_eq!(f.git(&f.p).base_state("main"), Err(error.clone()));
    f.clear_log();
    assert_eq!(f.git(&f.p).fetch_base("main"), Err(error));
    assert_eq!(
        f.lines("calls"),
        [
            "remote get-url origin",
            "symbolic-ref --quiet refs/remotes/origin/main",
            "for-each-ref --format=%(refname) %(symref) refs/heads"
        ]
    );
    assert_eq!(f.refs(&f.p), before);
    assert_eq!(f.sh(&f.p, &["rev-parse", "refs/heads/main"]), m);
    assert!(!f.p.join(".git/FETCH_HEAD").exists());
}
