include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/write_set.rs"]
mod write_set;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const ANSWER_USAGE: &str = concat!(
    me!(),
    ": usage: ",
    me!(),
    " answer <file> <id> <choice> [--note] [--json]\n"
);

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
            "item073-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary project");
    }
}
fn os(bytes: &[u8]) -> OsString {
    OsStr::from_bytes(bytes).to_os_string()
}
fn tripwires(temp: &Temp) {
    fs::create_dir(temp.root.join("bin")).unwrap();
    let ran = temp.root.join("ran");
    let quoted = format!("'{}'", ran.to_str().unwrap().replace('\'', "'\\''"));
    for name in ["shipcraft", "git", "gh", "codex", "claude"] {
        let path = temp.root.join("bin").join(name);
        fs::write(
            &path,
            format!("#!/bin/sh\nprintf '%s\\n' '{name}' >> {quoted}\nexit 3\n"),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}
fn invoke(temp: &Temp, args: &[OsString], session: Option<&str>) -> Output {
    let mut command = Command::new(env!(concat!("CARGO_BIN_EXE_", me!())));
    command.args(args).current_dir(&temp.root).env(
        "PATH",
        format!("{}:/usr/bin:/bin", temp.root.join("bin").display()),
    );
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "ORQ_SESSION",
        "SHIPMASTER_SESSION",
    ] {
        command.env_remove(name);
    }
    if let Some(value) = session {
        command.env("ORQ_SESSION", value);
    }
    write_set::prepare(&mut command, &temp.root);
    let snap = write_set::before(&command, &temp.root, &["ran"]);
    let out = command.output().unwrap();
    snap.after();
    out
}
fn not_utf8(shown: &str) -> String {
    format!(
        "{me} refused: argument {shown} is not UTF-8\nWhy: {me} reads paths and item ids as UTF-8 text, and its journal, queue and slot files hold them as UTF-8\nNext: give that argument in UTF-8 (rename the file or folder if its name is not), then run {me} again\n",
        me = me!()
    )
}
fn check(temp: &Temp, args: &[&[u8]], session: Option<&str>, code: i32, stderr: &str) {
    let args: Vec<_> = args.iter().map(|bytes| os(bytes)).collect();
    let output = invoke(temp, &args, session);
    assert!(
        !String::from_utf8_lossy(&output.stderr).contains("panicked"),
        "{output:?}"
    );
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert_eq!(output.stderr, stderr.as_bytes(), "{output:?}");
    assert!(
        !temp.root.join("ran").exists(),
        "external tool ran for {args:?}"
    );
}

#[test]
fn non_utf8_answer_flags_get_answer_usage() {
    let temp = Temp::new("answer-flags");
    tripwires(&temp);
    for session in [None, Some("073")] {
        for args in [
            vec![
                b"answer".as_slice(),
                b"--js\xffon",
                b"q.toml",
                b"p1/901",
                b"retry",
            ],
            vec![b"answer".as_slice(), b"q.toml", b"p1/901", b"-\xff"],
            vec![b"answer".as_slice(), b"-\xff"],
            vec![b"answer".as_slice(), b"-\xff", b"q\xff.toml"],
        ] {
            check(&temp, &args, session, 2, ANSWER_USAGE);
        }
    }
}

#[test]
fn non_utf8_answer_arguments_are_refused_before_other_checks() {
    let temp = Temp::new("answer-values");
    tripwires(&temp);
    for session in [None, Some("073")] {
        for (args, shown) in [
            (
                vec![b"answer".as_slice(), b"q\xff.toml", b"p1/901", b"retry"],
                "q�.toml",
            ),
            (
                vec![b"answer".as_slice(), b"q.toml", b"p\xff1/901", b"hold"],
                "p�1/901",
            ),
            (
                vec![b"answer".as_slice(), b"q.toml", b"p1/901", b"re\xfftry"],
                "re�try",
            ),
            (vec![b"answer".as_slice(), b"q\xff.toml"], "q�.toml"),
            (
                vec![
                    b"answer".as_slice(),
                    b"--bogus",
                    b"q\xff.toml",
                    b"p1/901",
                    b"retry",
                ],
                "q�.toml",
            ),
            (
                vec![b"answer".as_slice(), b"q\xff.toml", b"-\xff"],
                "q�.toml",
            ),
        ] {
            check(&temp, &args, session, 1, &not_utf8(shown));
        }
    }
}
