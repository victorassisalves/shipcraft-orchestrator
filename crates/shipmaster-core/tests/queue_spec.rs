//! Item 024's plain values and object-safe source (passing control).
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::path::{Path, PathBuf};

#[test] // AC 1
fn queue_values_keep_arguments_and_the_port_accepts_a_test_source() {
    let p = QueueProject::new("orq", 1);
    assert_eq!(p.path(), None);
    let q = p.clone().with_path(Path::new("/a/orq"));
    assert_eq!(q.path(), Some(Path::new("/a/orq")));
    assert_eq!(q.name(), "orq");
    assert_eq!(q.wip(), 1);
    assert_ne!(q, p);
    assert_eq!(
        q.clone().with_path(Path::new("/b")).path(),
        Some(Path::new("/b"))
    );
    assert_eq!(QueueProject::new("orq", 1), p);
    let entries = [QueueEntry::new("orq", "001", QueueList::Next)];
    let s = QueueSpec::new(
        Path::new("/q/queue.toml"),
        &entries,
        std::slice::from_ref(&q),
        QueueLimits::new(3, 1, 2),
        &["--pack", "--ci-cap=3"],
    );
    assert_eq!(s.file(), Path::new("/q/queue.toml"));
    assert_eq!(s.folder(), PathBuf::from("/q/queue.toml.orq"));
    assert_eq!(s.entries(), entries);
    assert_eq!(s.projects(), [q]);
    assert_eq!(s.limits(), QueueLimits::new(3, 1, 2));
    assert_eq!(s.flags(), ["--pack", "--ci-cap=3"]);
    assert_eq!(s.clone(), s);
    let refusal = Refusal::new(me!(), "w", "y", "n");
    let r = QueueRefused::new(refusal.clone(), Some(b"ab"));
    assert_eq!(r.refusal(), &refusal);
    assert_eq!(r.content(), Some(b"ab".as_slice()));
    assert_eq!(r.clone(), r);
    let absent = QueueRefused::new(refusal, None);
    assert_eq!(absent.content(), None);
    assert_ne!(absent, r);
    struct Source;
    impl QueueSource for Source {
        fn read(&self, file: &Path) -> Result<QueueSpec, QueueRefused> {
            Err(QueueRefused::new(
                Refusal::new(me!(), &file.display().to_string(), "w", "n"),
                None,
            ))
        }
    }
    let source: &dyn QueueSource = &Source;
    assert_eq!(
        source.read(Path::new("/x")).unwrap_err().refusal().what(),
        "/x"
    );
}
