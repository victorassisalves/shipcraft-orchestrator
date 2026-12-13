#![cfg(unix)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_platform::{self as platform, OpenFlags, links};
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Read, Seek},
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    process::Command,
    sync::mpsc,
    time::Duration,
};
use support::Case;

#[test]
fn open_private_creates_the_file_with_mode_600() {
    let c = Case::new("open_private_creates_the_file_with_mode_600");
    let p = c.path().join("f");
    platform::open(
        OpenOptions::new().write(true).create(true),
        &p,
        OpenFlags {
            private: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(fs::metadata(p).unwrap().mode() & 0o7777, 0o600);
}
#[test]
fn open_no_follow_refuses_a_symlink_that_is_loop_names() {
    let c = Case::new("open_no_follow_refuses_a_symlink_that_is_loop_names");
    let target = c.path().join("target");
    let link = c.path().join("link");
    fs::write(&target, "keep").unwrap();
    symlink(&target, &link).unwrap();
    let flags = OpenFlags {
        no_follow: true,
        ..Default::default()
    };
    let e = platform::open(OpenOptions::new().read(true), &link, flags).unwrap_err();
    assert!(links::is_loop(&e), "expected ELOOP, got {e}");
    platform::open(OpenOptions::new().read(true), &link, OpenFlags::default()).unwrap();
    platform::open(OpenOptions::new().read(true), &target, flags).unwrap();
}
#[test]
fn open_non_blocking_opens_a_fifo_for_reading_at_once() {
    let c = Case::new("open_non_blocking_opens_a_fifo_for_reading_at_once");
    let fifo = c.path().join("fifo");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = platform::open(
            OpenOptions::new().read(true),
            &fifo,
            OpenFlags {
                non_blocking: true,
                ..Default::default()
            },
        );
        let _ = tx.send(result);
    });
    rx.recv_timeout(Duration::from_secs(5))
        .expect("FIFO open waited")
        .unwrap();
}
#[test]
fn private_folders_have_mode_700() {
    let c = Case::new("private_folders_have_mode_700");
    let a = c.path().join("a");
    platform::create_private_dir(&a).unwrap();
    assert_eq!(fs::metadata(&a).unwrap().mode() & 0o7777, 0o700);
    assert_eq!(
        platform::create_private_dir(&a).unwrap_err().kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(
        platform::create_private_dir(&c.path().join("b/c"))
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound
    );
    fs::set_permissions(&a, fs::Permissions::from_mode(0o755)).unwrap();
    platform::make_private_dir(&a).unwrap();
    assert_eq!(fs::metadata(a).unwrap().mode() & 0o7777, 0o700);
}
#[test]
fn is_executable_reads_any_execute_bit() {
    let c = Case::new("is_executable_reads_any_execute_bit");
    let p = c.path().join("f");
    fs::write(&p, "").unwrap();
    for (mode, expected) in [
        (0o644, false),
        (0o600, false),
        (0o744, true),
        (0o610, true),
        (0o601, true),
    ] {
        fs::set_permissions(&p, fs::Permissions::from_mode(mode)).unwrap();
        assert_eq!(
            platform::is_executable(&fs::metadata(&p).unwrap()),
            expected,
            "mode {mode:o}"
        );
    }
}
#[test]
fn file_identity_link_count_and_owner_come_from_the_metadata() {
    let c = Case::new("file_identity_link_count_and_owner_come_from_the_metadata");
    fs::write(c.path().join("a"), "").unwrap();
    fs::hard_link(c.path().join("a"), c.path().join("b")).unwrap();
    fs::write(c.path().join("c"), "").unwrap();
    let a = fs::symlink_metadata(c.path().join("a")).unwrap();
    let b = fs::symlink_metadata(c.path().join("b")).unwrap();
    let other = fs::symlink_metadata(c.path().join("c")).unwrap();
    assert!(platform::same_file(&a, &b).unwrap());
    assert!(!platform::same_file(&a, &other).unwrap());
    assert_eq!(platform::link_count(&a).unwrap(), 2);
    assert_eq!(platform::link_count(&other).unwrap(), 1);
    assert_eq!(platform::owner(&other).unwrap(), other.uid());
}
#[test]
fn positional_reads_and_writes_leave_the_cursor() {
    let c = Case::new("positional_reads_and_writes_leave_the_cursor");
    let p = c.path().join("f");
    fs::write(&p, b"hello world").unwrap();
    let mut file = OpenOptions::new().read(true).write(true).open(p).unwrap();
    platform::write_all_at(&file, b"HE", 0).unwrap();
    let mut buf = [0; 5];
    platform::read_exact_at(&file, &mut buf, 6).unwrap();
    assert_eq!(&buf, b"world");
    assert_eq!(file.stream_position().unwrap(), 0);
    let mut all = Vec::new();
    file.read_to_end(&mut all).unwrap();
    assert_eq!(all, b"HEllo world");
    assert_eq!(
        platform::read_exact_at(&file, &mut [0; 2], 10)
            .unwrap_err()
            .kind(),
        ErrorKind::UnexpectedEof
    );
}
#[test]
fn the_short_temp_folder_is_the_canonical_tmp() {
    let _c = Case::new("the_short_temp_folder_is_the_canonical_tmp");
    assert_eq!(
        platform::short_temp_dir().unwrap(),
        fs::canonicalize("/tmp").unwrap()
    );
}
#[test]
fn unsupported_is_the_wsl_refusal() {
    let _c = Case::new("unsupported_is_the_wsl_refusal");
    assert_eq!(
        platform::UNSUPPORTED,
        "not supported on Windows yet; use WSL"
    );
    let e = platform::unsupported();
    assert_eq!(e.kind(), ErrorKind::Unsupported);
    assert_eq!(e.to_string(), platform::UNSUPPORTED);
}
