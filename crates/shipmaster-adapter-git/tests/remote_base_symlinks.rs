//! Item 061: filesystem symlinks on base ref paths are refused.
#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{BaseRead, BaseState, RemoteBase, ToolError};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::{
    fs,
    path::{Path, PathBuf},
};
use support::{Case, quote};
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
        self.git_with(dir, &self.c.root.join("bin/git"))
    }
    fn git_with(&self, dir: &Path, program: &Path) -> GitCli {
        GitCli::with_program(dir, program).with_environment(&[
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
}
fn link(name: &str) -> ToolError {
    ToolError::Failed {
        what: "git refs".into(),
        detail: format!("{name} is a symlink"),
    }
}
impl Fixture {
    fn ahead_with_local(&self) -> String {
        self.sh(&self.p, &["commit", "--allow-empty", "-m", "local"]);
        self.push2();
        self.sh(&self.p, &["rev-parse", "refs/heads/main"])
    }
    fn refused_with(&self, program: &Path, dir: &Path, base: &str, err: ToolError, m: &str) {
        let before = self.refs(dir);
        assert_eq!(
            self.git_with(dir, program).base_state(base),
            Err(err.clone())
        );
        self.clear_log();
        assert_eq!(self.git_with(dir, program).fetch_base(base), Err(err));
        assert_eq!(
            self.lines("calls"),
            [
                "remote get-url origin".to_owned(),
                format!("symbolic-ref --quiet refs/remotes/origin/{base}"),
                "for-each-ref --format=%(refname) %(symref) refs/heads".into(),
                "rev-parse --path-format=absolute --git-common-dir".into(),
            ]
        );
        assert_eq!(self.refs(dir), before);
        assert_eq!(self.sh(dir, &["rev-parse", "refs/heads/main"]), m);
    }
    fn refused(&self, dir: &Path, base: &str, name: &str, m: &str) {
        self.refused_with(&self.c.root.join("bin/git"), dir, base, link(name), m);
    }
}
#[test]
fn symlinked_remote_origin_rejects_reads_and_fetches_without_moving_local_main() {
    let f = Fixture::new("061-1");
    let m = f.ahead_with_local();
    let g = f.p.join(".git");
    fs::create_dir_all(g.join("refs/remotes")).unwrap();
    let _ = fs::remove_dir_all(g.join("refs/remotes/origin"));
    symlink("../heads", g.join("refs/remotes/origin")).unwrap();
    f.refused(&f.p, "main", "refs/remotes/origin", &m);
}
#[test]
fn symlinked_remotes_folder_and_remote_ref_file_are_rejected() {
    let a = Fixture::new("061-2a");
    let b = Fixture::new("061-2b");
    let ma = a.ahead_with_local();
    let mb = b.ahead_with_local();
    for f in [&a, &b] {
        f.sh(
            &f.p,
            &["update-ref", "refs/remotes/origin/main", "refs/heads/main"],
        );
    }
    let g = a.p.join(".git");
    fs::rename(g.join("refs/remotes"), g.join("elsewhere")).unwrap();
    symlink("../elsewhere", g.join("refs/remotes")).unwrap();
    let g = b.p.join(".git");
    fs::remove_file(g.join("refs/remotes/origin/main")).unwrap();
    symlink("../../heads/main", g.join("refs/remotes/origin/main")).unwrap();
    a.refused(&a.p, "main", "refs/remotes", &ma);
    b.refused(&b.p, "main", "refs/remotes/origin/main", &mb);
}
#[test]
fn symlinked_local_heads_and_local_main_are_rejected() {
    let a = Fixture::new("061-3a");
    let b = Fixture::new("061-3b");
    let c = Fixture::new("061-3c");
    let ma = a.ahead_with_local();
    let mb = b.ahead_with_local();
    let mc = c.ahead_with_local();
    let g = a.p.join(".git");
    assert!(!g.join("refs/remotes/origin").exists());
    fs::write(g.join("parked-main"), format!("{ma}\n")).unwrap();
    fs::remove_file(g.join("refs/heads/main")).unwrap();
    symlink("../../parked-main", g.join("refs/heads/main")).unwrap();
    for f in [&b, &c] {
        f.sh(
            &f.p,
            &["update-ref", "refs/remotes/origin/main", "refs/heads/main"],
        );
        fs::remove_file(f.p.join(".git/refs/heads/main")).unwrap();
    }
    symlink("../remotes/origin/main", b.p.join(".git/refs/heads/main")).unwrap();
    fs::remove_dir(c.p.join(".git/refs/heads")).unwrap();
    symlink("remotes/origin", c.p.join(".git/refs/heads")).unwrap();
    a.refused(&a.p, "main", "refs/heads/main", &ma);
    b.refused(&b.p, "main", "refs/heads/main", &mb);
    c.refused(&c.p, "main", "refs/heads", &mc);
}
#[test]
fn common_dir_is_checked_from_a_linked_worktree() {
    let f = Fixture::new("061-4");
    let m = f.ahead_with_local();
    let w = f.c.root.join("w");
    f.sh(
        &f.p,
        &["worktree", "add", "-b", "work", w.to_str().unwrap()],
    );
    let g = f.p.join(".git");
    fs::create_dir_all(g.join("refs/remotes")).unwrap();
    let _ = fs::remove_dir_all(g.join("refs/remotes/origin"));
    symlink("../heads", g.join("refs/remotes/origin")).unwrap();
    f.refused(&w, "main", "refs/remotes/origin", &m);
}
#[test]
fn only_parts_of_the_base_name_are_checked() {
    let a = Fixture::new("061-5a");
    let b = Fixture::new("061-5b");
    let ma = a.ahead_with_local();
    let mb = b.ahead_with_local();
    fs::create_dir_all(a.p.join(".git/refs/remotes/origin")).unwrap();
    symlink("../../../parked", a.p.join(".git/refs/remotes/origin/team")).unwrap();
    symlink("../../parked2", b.p.join(".git/refs/heads/team")).unwrap();
    a.refused(&a.p, "team/main", "refs/remotes/origin/team", &ma);
    b.refused(&b.p, "team/main", "refs/heads/team", &mb);
    assert_eq!(a.git(&a.p).fetch_base("main"), Ok(BaseState::Behind(2)));
    assert_eq!(a.sh(&a.p, &["rev-parse", "refs/heads/main"]), ma);
}
#[test]
fn sibling_links_and_a_branch_file_above_the_base_still_read_and_fetch() {
    let f = Fixture::new("061-6");
    let m = f.ahead_with_local();
    let g = f.p.join(".git");
    fs::create_dir(g.join("parked")).unwrap();
    symlink("../../parked", g.join("refs/remotes/upstream")).unwrap();
    assert_eq!(f.git(&f.p).base_state("main"), Ok(BaseState::Current));
    assert_eq!(f.git(&f.p).fetch_base("main"), Ok(BaseState::Behind(2)));
    assert_eq!(f.sh(&f.p, &["rev-parse", "refs/heads/main"]), m);
    f.sh(&f.p, &["branch", "team"]);
    assert!(g.join("refs/heads/team").is_file());
    assert_eq!(
        f.git(&f.p).base_state("team/main"),
        Ok(BaseState::NotFetched)
    );
}
#[test]
fn an_unusable_common_git_dir_is_refused_before_any_fetch() {
    let f = Fixture::new("061-7");
    let m = f.ahead_with_local();
    let shim = f.c.root.join("bin/git-common");
    fs::write(
        &shim,
        format!(
            r#"#!/bin/sh
if [ "$*" = "rev-parse --path-format=absolute --git-common-dir" ]; then
  printf '%s\n' "$*" >> {}
  cat {}
  exit 0
fi
exec {} "$@"
"#,
            quote(&f.c.root.join("calls")),
            quote(&f.c.root.join("common")),
            quote(&f.c.root.join("bin/git"))
        ),
    )
    .unwrap();
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    for shown in [".git", f.c.root.to_str().unwrap()] {
        fs::write(f.c.root.join("common"), format!("{shown}\n")).unwrap();
        f.refused_with(
            &shim,
            &f.p,
            "main",
            ToolError::Failed {
                what: "git refs".into(),
                detail: format!("cannot use the common git dir git printed: {shown}"),
            },
            &m,
        );
    }
}
