//! Item 030: real child processes, isolated from agents and hosting.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_agent::ChildProcesses;
use shipmaster_core::{ChildExit, ChildRequest, Children, ToolError};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
struct Case {
    root: PathBuf,
    p: PathBuf,
    file: PathBuf,
    log: PathBuf,
}
impl Case {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "children-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        for sub in ["bin", "p1", "q.toml.orq"] {
            fs::create_dir(root.join(sub)).unwrap();
        }
        Self {
            p: root.join("p1"),
            file: root.join("q.toml"),
            log: root.join("q.toml.orq/logs/p1-901.log"),
            root,
        }
    }
    fn fake(&self, name: &str, body: &str) -> PathBuf {
        let p = self.root.join("bin").join(name);
        fs::write(
            &p,
            format!(
                "#!/bin/sh\nd='{}'\n{body}\n",
                self.root.display().to_string().replace('\'', "'\\''")
            ),
        )
        .unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        p
    }
    fn req(&self) -> ChildRequest {
        ChildRequest::new(
            "p1",
            "901",
            &self.p,
            &self.file,
            &["--pack".into()],
            &self.log,
        )
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
struct Guard(Vec<u32>);
impl Drop for Guard {
    fn drop(&mut self) {
        for pid in &self.0 {
            let Ok(out) = Command::new("/bin/ps")
                .args(["-o", "pgid=", "-p", &pid.to_string()])
                .output()
            else {
                eprintln!("cleanup could not inspect process group of {pid}");
                continue;
            };
            if String::from_utf8_lossy(&out.stdout).trim() == pid.to_string() {
                let _ = Command::new("/bin/kill")
                    .args(["-s", "KILL", "--", &format!("-{pid}")])
                    .status();
            }
        }
    }
}
fn wait<T>(mut f: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(Instant::now() < deadline, "child deadline");
        std::thread::sleep(Duration::from_millis(50));
    }
}
fn reaped(x: &ChildProcesses, n: u32) -> ChildExit {
    wait(|| x.try_wait(n).unwrap())
}
fn failure(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: "child".into(),
        detail: detail.into(),
    }
}
#[test] // 12
fn spawn_has_own_group_null_stdin_arguments_cwd_environment_and_appended_private_log() {
    let c = Case::new();
    let program = c.fake(
        "fake-orq",
        r#"printf '%s\n' "$@" > "$d/args"
pwd -P > "$d/cwd"
ps -o pgid= -p $$ | tr -d ' ' > "$d/pgid"
if [ /dev/fd/0 -ef /dev/null ]; then echo null; else echo other; fi > "$d/stdin"
printf '%s' "${GIT_TERMINAL_PROMPT-unset}" > "$d/gtp"
echo $$ > "$d/pid.tmp"
mv "$d/pid.tmp" "$d/pid"
echo to-stdout
echo to-stderr >&2
n=0
while [ ! -e "$d/go" ]; do n=$((n+1)); [ "$n" -le 600 ] || exit 98; sleep 0.05; done
exit 3"#,
    );
    let x = ChildProcesses::new(&program);
    assert_eq!(x.program(), program);
    let n = x.spawn(&c.req()).unwrap();
    let mut guard = Guard(vec![n]);
    wait(|| {
        if c.root.join("pid").exists() {
            Some(())
        } else {
            assert_eq!(x.try_wait(n).unwrap(), None, "child exited before ready");
            None
        }
    });
    for (name, value) in [
        ("pid", format!("{n}\n")),
        ("pgid", format!("{n}\n")),
        ("cwd", format!("{}\n", c.p.display())),
        ("stdin", "null\n".into()),
        ("gtp", "0".into()),
        (
            "args",
            format!(
                "run\n{}\n901\n--worktree\n--queue={}\n--pack\n",
                c.p.display(),
                c.file.display()
            ),
        ),
    ] {
        assert_eq!(fs::read_to_string(c.root.join(name)).unwrap(), value);
    }
    assert_eq!(x.try_wait(n).unwrap(), None);
    fs::write(c.root.join("go"), "").unwrap();
    assert_eq!(reaped(&x, n), ChildExit::Code(3));
    guard.0.clear();
    let first = fs::read_to_string(&c.log).unwrap();
    assert_eq!(
        first,
        format!(
            "{me} queue: starting {} run {} 901 --worktree --queue={} --pack\nto-stdout\nto-stderr\n{me} queue: pid {n} ended with exit 3\n",
            program.display(),
            c.p.display(),
            c.file.display(),
            me = me!()
        )
    );
    assert_eq!(
        fs::metadata(&c.log).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        fs::metadata(c.log.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert_eq!(
        x.try_wait(n),
        Err(failure(format!("no child with pid {n}")))
    );
    let n = x.spawn(&c.req()).unwrap();
    guard.0.push(n);
    assert_eq!(reaped(&x, n), ChildExit::Code(3));
    guard.0.clear();
    let second = fs::read_to_string(&c.log).unwrap();
    assert!(second.starts_with(&first));
    assert_eq!(
        second
            .lines()
            .filter(|l| l.starts_with(concat!(me!(), " queue: starting ")))
            .count(),
        2
    );
}
#[test] // 13
fn signals_missing_programs_and_unsafe_log_paths_have_typed_failures() {
    let c = Case::new();
    let x = ChildProcesses::new(&c.fake("term", "kill -TERM $$"));
    let n = x.spawn(&c.req()).unwrap();
    let mut guard = Guard(vec![n]);
    assert_eq!(reaped(&x, n), ChildExit::Signal(15));
    guard.0.clear();
    assert_eq!(
        fs::read_to_string(&c.log).unwrap().lines().last().unwrap(),
        format!("{me} queue: pid {n} ended with signal 15", me = me!())
    );
    let missing = c.root.join("bin/missing");
    let e = ChildProcesses::new(&missing).spawn(&c.req()).unwrap_err();
    match e {
        ToolError::Failed { what, detail } => {
            assert_eq!(what, "child");
            assert!(detail.starts_with(&format!(
                "cannot start {} in {}: ",
                missing.display(),
                c.p.display()
            )));
        }
        e => panic!("{e:?}"),
    };
    assert!(
        fs::read_to_string(&c.log)
            .unwrap()
            .lines()
            .last()
            .unwrap()
            .starts_with(concat!(me!(), " queue: cannot start: "))
    );
    fs::remove_file(&c.log).unwrap();
    fs::create_dir(&c.log).unwrap();
    let expected = Err(failure(format!(
        "cannot open {}: not a regular file",
        c.log.display()
    )));
    assert_eq!(x.spawn(&c.req()), expected);
    fs::remove_dir(&c.log).unwrap();
    symlink(c.root.join("elsewhere"), &c.log).unwrap();
    assert_eq!(x.spawn(&c.req()), expected);
    assert!(!c.root.join("elsewhere").exists());
    fs::remove_file(&c.log).unwrap();
    fs::remove_dir(c.log.parent().unwrap()).unwrap();
    fs::write(c.log.parent().unwrap(), "file").unwrap();
    assert_eq!(
        x.spawn(&c.req()),
        Err(failure(format!(
            "{} is not a folder",
            c.log.parent().unwrap().display()
        )))
    );
    assert_eq!(x.try_wait(1), Err(failure("no child with pid 1")));
    assert!(!c.root.join("pid").exists());
}
