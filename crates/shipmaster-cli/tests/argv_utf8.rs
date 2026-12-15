include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/write_set.rs"]
mod write_set;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const USAGE: &str = concat!(
    me!(),
    ": usage: ",
    me!(),
    " run <project> <item> [--dry-run] | ",
    me!(),
    " --version\n"
);
const REPORT_USAGE: &str = concat!(
    me!(),
    ": usage: ",
    me!(),
    " report <project> [<item>] [--json]\n"
);
const STATUS_USAGE: &str = concat!(me!(), ": usage: ", me!(), " status <file> [--json]\n");
const QUEUE_USAGE: &str = concat!(me!(), ": usage: ", me!(), " queue <file> [--once]\n");
const PENDING_USAGE: &str = concat!(me!(), ": usage: ", me!(), " pending <file> [--json]\n");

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
            "item057-{name}-{}-{stamp}-{}",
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
fn invoke_as(temp: &Temp, arg0: Option<&OsStr>, args: &[OsString]) -> Output {
    let mut command = Command::new(env!(concat!("CARGO_BIN_EXE_", me!())));
    if let Some(arg0) = arg0 {
        command.arg0(arg0);
    }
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
    write_set::prepare(&mut command, &temp.root);
    let snap = write_set::before(&command, &temp.root, &["ran"]);
    let out = command.output().unwrap();
    snap.after();
    out
}
fn invoke(temp: &Temp, args: &[OsString]) -> Output {
    invoke_as(temp, None, args)
}
fn not_utf8(shown: &str) -> String {
    format!(
        "{me} refused: argument {shown} is not UTF-8\nWhy: {me} reads paths and item ids as UTF-8 text, and its journal, queue and slot files hold them as UTF-8\nNext: give that argument in UTF-8 (rename the file or folder if its name is not), then run {me} again\n",
        me = me!()
    )
}
fn exact(output: Output, code: i32, stderr: &str) {
    assert_ne!(output.status.code(), Some(101), "{output:?}");
    assert!(
        !String::from_utf8_lossy(&output.stderr).contains("panicked"),
        "{output:?}"
    );
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert_eq!(output.stderr, stderr.as_bytes(), "{output:?}");
}
fn check(temp: &Temp, args: &[&[u8]], code: i32, stderr: &str) {
    let args: Vec<_> = args.iter().map(|bytes| os(bytes)).collect();
    exact(invoke(temp, &args), code, stderr);
    assert!(
        !temp.root.join("ran").exists(),
        "external tool ran for {args:?}"
    );
}

#[test]
fn non_utf8_command_word_is_usage() {
    let temp = Temp::new("command");
    tripwires(&temp);
    check(&temp, &[b"\xff"], 2, USAGE);
    check(&temp, &[b"r\xffn", b"proj", b"002"], 2, USAGE);
    exact(
        invoke_as(&temp, Some(&os(b"orq\xff")), &[os(b"bogus")]),
        2,
        USAGE,
    );
    assert!(!temp.root.join("ran").exists());
}
#[test]
fn non_utf8_after_unknown_command_or_version_is_usage() {
    let temp = Temp::new("unknown-version");
    tripwires(&temp);
    check(&temp, &[b"bogus", b"x\xff"], 2, USAGE);
    check(&temp, &[b"--version", b"\xff"], 2, USAGE);
}
#[test]
fn non_utf8_run_project_and_item_are_refused() {
    let temp = Temp::new("run-values");
    tripwires(&temp);
    check(
        &temp,
        &[b"run", b"proj\xff", b"002", b"--dry-run"],
        1,
        &not_utf8("proj�"),
    );
    check(&temp, &[b"run", b"proj\xff", b"002"], 1, &not_utf8("proj�"));
    check(
        &temp,
        &[b"run", b"proj", b"0\xff02", b"--dry-run"],
        1,
        &not_utf8("0�02"),
    );
}
#[test]
fn non_utf8_item_with_queue_is_refused_before_the_id_check() {
    let temp = Temp::new("queue-id");
    tripwires(&temp);
    let queue = format!("--queue={}/q.toml", temp.root.display());
    check(
        &temp,
        &[b"run", b"proj", b"0\xff2", queue.as_bytes()],
        1,
        &not_utf8("0�2"),
    );
    check(
        &temp,
        &[b"run", b"proj", b"x/y.md", queue.as_bytes()],
        2,
        USAGE,
    );
}
#[test]
fn non_utf8_path_flag_values_are_refused() {
    let temp = Temp::new("path-flags");
    tripwires(&temp);
    for (flag, shown) in [
        (b"--queue=q\xff.toml".as_slice(), "--queue=q�.toml"),
        (b"--notify=/n\xff".as_slice(), "--notify=/n�"),
        (b"--notify=n\xff".as_slice(), "--notify=n�"),
    ] {
        check(&temp, &[b"run", b"proj", b"002", flag], 1, &not_utf8(shown));
    }
}
#[test]
fn non_utf8_flag_names_and_numeric_values_are_usage() {
    let temp = Temp::new("flag-usage");
    tripwires(&temp);
    for flag in [
        b"--ci-cap=\xff".as_slice(),
        b"--review-cap=\xff",
        b"--merge-wait=\xff",
        b"--dry\xff",
        b"--not\xffify=/x",
        b"-\xff",
        b"--bogus=/x\xff",
        b"--queued=q\xff",
    ] {
        check(&temp, &[b"run", b"proj", b"002", flag], 2, USAGE);
    }
}
#[test]
fn non_utf8_flags_get_their_commands_usage() {
    let temp = Temp::new("command-flags");
    tripwires(&temp);
    check(
        &temp,
        &[b"status", b"--json\xff", b"q.toml"],
        2,
        STATUS_USAGE,
    );
    check(&temp, &[b"status", b"--queue=q\xff"], 2, STATUS_USAGE);
    check(&temp, &[b"report", b"--x\xff", b"proj"], 2, REPORT_USAGE);
    check(&temp, &[b"queue", b"--once\xff", b"q.toml"], 2, QUEUE_USAGE);
    check(
        &temp,
        &[b"pending", b"--js\xffon", b"q.toml"],
        2,
        PENDING_USAGE,
    );
}
#[test]
fn non_utf8_status_pending_and_report_arguments_are_refused() {
    let temp = Temp::new("other-values");
    tripwires(&temp);
    for command in [b"status".as_slice(), b"pending"] {
        check(&temp, &[command, b"q\xff.toml"], 1, &not_utf8("q�.toml"));
    }
    check(&temp, &[b"report", b"proj\xff"], 1, &not_utf8("proj�"));
    let out = invoke(&temp, &[os(b"report"), os(b"proj\xff"), os(b"--json")]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stderr.is_empty(), "{out:?}");
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["schema"], concat!(json_name!(), "-error"));
    assert_eq!(v["code"], "argument_not_utf8");
    assert_eq!(v["command"], "report");
    assert_eq!(v["text"], not_utf8("proj�").trim_end_matches('\n'));
    check(&temp, &[b"report", b"proj", b"0\xff2"], 1, &not_utf8("0�2"));
}
#[test]
fn non_utf8_queue_file_is_refused_and_starts_nothing() {
    let temp = Temp::new("queue-file");
    tripwires(&temp);
    let names = || {
        let mut names: Vec<OsString> = fs::read_dir(&temp.root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        names.sort();
        names
    };
    let before = names();
    check(&temp, &[b"queue", b"q\xff.toml"], 1, &not_utf8("q�.toml"));
    check(
        &temp,
        &[b"queue", b"--once", b"q\xff.toml"],
        1,
        &not_utf8("q�.toml"),
    );
    assert_eq!(names(), before);
}
#[test]
fn first_non_utf8_argument_decides_before_other_usage_errors() {
    let temp = Temp::new("precedence");
    tripwires(&temp);
    check(&temp, &[b"run", b"p\xff"], 1, &not_utf8("p�"));
    check(&temp, &[b"status", b"a", b"b\xff"], 1, &not_utf8("b�"));
    check(
        &temp,
        &[b"run", b"--bogus", b"p\xff", b"002"],
        1,
        &not_utf8("p�"),
    );
    check(&temp, &[b"run", b"p\xff", b"0\xff2"], 1, &not_utf8("p�"));
    check(&temp, &[b"run", b"--dry\xff", b"p\xff", b"002"], 2, USAGE);
}
#[test]
fn refusal_stays_three_lines_for_a_line_break_in_the_argument() {
    let temp = Temp::new("line-breaks");
    tripwires(&temp);
    for value in [b"a\nb\xff".as_slice(), b"a\rb\xff", b"a\r\nb\xff"] {
        check(&temp, &[b"run", value, b"002"], 1, &not_utf8("a b�"));
    }
}
