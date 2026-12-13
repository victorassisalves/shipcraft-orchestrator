use shipmaster_core::paths::{join, join_with};
use std::path::Path;

#[test]
fn join_puts_one_slash_between_the_folder_and_the_part() {
    for (base, part, expected) in [
        (
            "/q/q.toml.orq",
            "logs/p1-901.log",
            "/q/q.toml.orq/logs/p1-901.log",
        ),
        ("/w/.git", "orq/journal.jsonl", "/w/.git/orq/journal.jsonl"),
        (
            "/work/project.orq",
            "item-002",
            "/work/project.orq/item-002",
        ),
        ("/a/", "b", "/a/b"),
        ("", "item-002", "item-002"),
        ("rel", "x", "rel/x"),
    ] {
        assert_eq!(
            join(Path::new(base), part).to_str().unwrap(),
            expected,
            "{base:?}, {part:?}"
        );
    }
}

#[test]
fn a_windows_shaped_folder_gets_a_slash_not_a_backslash() {
    for (base, part, expected) in [
        (
            r"C:\work\project.orq",
            "item-002",
            r"C:\work\project.orq/item-002",
        ),
        (
            r"C:\q\q.toml.orq",
            "logs/p1-901.log",
            r"C:\q\q.toml.orq/logs/p1-901.log",
        ),
        ("C:\\", "x", "C:\\x"),
        ("C:/work/", "x", "C:/work/x"),
        ("", "x", "x"),
    ] {
        assert_eq!(
            join_with(Path::new(base), part, '\\').to_str().unwrap(),
            expected,
            "{base:?}, {part:?}"
        );
    }
}

#[test]
fn with_a_slash_separator_a_backslash_is_part_of_a_name() {
    for (base, part, separator, expected) in [
        ("/a\\", "b", '/', "/a\\/b"),
        ("/w/p1", "item-9", '/', "/w/p1/item-9"),
        ("/aé", "b", 'é', "/aé/b"),
    ] {
        assert_eq!(
            join_with(Path::new(base), part, separator)
                .to_str()
                .unwrap(),
            expected,
            "{base:?}, {separator:?}"
        );
    }
    for (base, part) in [
        ("/a", "b"),
        ("/a/", "b"),
        ("", "b"),
        ("C:\\", "b"),
        ("/a\\", "b/c"),
    ] {
        assert_eq!(
            join(Path::new(base), part).to_str().unwrap(),
            join_with(Path::new(base), part, std::path::MAIN_SEPARATOR)
                .to_str()
                .unwrap(),
            "{base:?}, {part:?}"
        );
    }
}

#[test]
#[cfg(unix)]
fn on_unix_join_is_path_join_byte_for_byte() {
    use std::os::unix::ffi::OsStrExt;

    let base = Path::new(std::ffi::OsStr::from_bytes(b"/w/p\xff"));
    assert_eq!(join(base, "orq").as_os_str().as_bytes(), b"/w/p\xff/orq");
    for (base, part) in [
        ("/a", "b"),
        ("/a/", "b"),
        ("", "b"),
        ("/a\\", "b"),
        ("/q/q.toml.orq", "logs/p1-1.log"),
        ("/", ".orq"),
    ] {
        assert_eq!(
            join(Path::new(base), part).as_os_str().as_bytes(),
            Path::new(base).join(part).as_os_str().as_bytes(),
            "{base:?}, {part:?}"
        );
    }
}
