include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_notify::CommandNotifier;
use shipmaster_core::{Notice, NoticeKind, Notifier, Sha, ToolError};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
static SEQ: AtomicU64 = AtomicU64::new(0);
struct Case {
    d: PathBuf,
}
impl Case {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(root).unwrap();
        let p = root.join(format!(
            "notify-{name}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self {
            d: p.canonicalize().unwrap(),
        }
    }
    fn path(&self, name: &str) -> PathBuf {
        self.d.join(name)
    }
    fn q(&self, name: &str) -> String {
        format!(
            "'{}'",
            self.path(name).display().to_string().replace('\'', "'\\''")
        )
    }
    fn script(&self, name: &str, body: &str) -> PathBuf {
        let p = self.path(name);
        fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        p
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).unwrap()
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.d);
    }
}
const ID1: &str = "p1/901/refused/red-1";
const B40: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const U: &str = "https://github.com/o/r/pull/13";
fn failed(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: "notify".into(),
        detail: detail.into(),
    }
}
#[test]
fn a_pending_notice_runs_the_program_with_the_event_and_the_id_only() {
    let c = Case::new("pending");
    let p = c.script("rec", &format!("printf '%s\\n' \"$#\" >> {}\nfor a in \"$@\"; do printf '%s\\n' \"$a\" >> {}; done\nexit 0",c.q("out"),c.q("out")));
    let notifier = CommandNotifier::new(&p).unwrap();
    assert_eq!(notifier.notify(&Notice::pending(ID1)), Ok(()));
    let one = "2\npending\np1/901/refused/red-1\n";
    assert_eq!(c.read("out"), one);
    assert_eq!(
        notifier.notify(&Notice::pending("p1/9\u{7}01/refused/red-1")),
        Ok(())
    );
    assert_eq!(c.read("out"), one.repeat(2));
    assert_eq!(
        notifier.notify(&Notice::new(
            NoticeKind::MergeWait,
            "002",
            13,
            U,
            Sha::parse(B40).unwrap()
        )),
        Ok(())
    );
    assert_eq!(
        c.read("out"),
        format!("{one}{one}5\nmerge-wait\n002\n13\n{U}\n{B40}\n")
    );
    let three = c.script("three", "exit 3");
    assert_eq!(
        CommandNotifier::new(&three)
            .unwrap()
            .notify(&Notice::pending(ID1)),
        Err(failed(format!("{} exited with code 3", three.display())))
    );
    let slow = c.script("slow", "exec /bin/sleep 30");
    let notifier = CommandNotifier::new(&slow)
        .unwrap()
        .with_timeout(Duration::from_millis(300));
    let start = Instant::now();
    let result = notifier.notify(&Notice::pending(ID1));
    assert!(start.elapsed() < Duration::from_secs(10));
    assert_eq!(
        result,
        Err(failed(format!(
            "{} did not end within 300 ms; {me} killed its process group",
            slow.display(),
            me = me!()
        )))
    );
}
