// Item 083: the core joins the path parts it builds with `/` on every OS.
use orq_core::paths::{join, join_with};
use std::path::{MAIN_SEPARATOR, Path};

#[test]
fn join_puts_one_slash_between_the_folder_and_the_part() {
    let rows = [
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
    ];
    for (base, part, want) in rows {
        assert_eq!(
            join(Path::new(base), part).to_str().unwrap(),
            want,
            "{base} + {part}"
        );
    }
}

#[test]
fn a_windows_shaped_folder_gets_a_slash_not_a_backslash() {
    let rows = [
        (
            "C:\\work\\project.orq",
            "item-002",
            "C:\\work\\project.orq/item-002",
        ),
        (
            "C:\\q\\q.toml.orq",
            "logs/p1-901.log",
            "C:\\q\\q.toml.orq/logs/p1-901.log",
        ),
        ("C:\\", "x", "C:\\x"),
        ("C:/work/", "x", "C:/work/x"),
        ("", "x", "x"),
    ];
    for (base, part, want) in rows {
        let got = join_with(Path::new(base), part, '\\');
        assert_eq!(got.to_str().unwrap(), want, "{base} + {part}");
    }
}

#[test]
fn with_a_slash_separator_a_backslash_is_part_of_a_name() {
    assert_eq!(
        join_with(Path::new("/a\\"), "b", '/').to_str().unwrap(),
        "/a\\/b"
    );
    assert_eq!(
        join_with(Path::new("/w/p1"), "item-9", '/')
            .to_str()
            .unwrap(),
        "/w/p1/item-9"
    );
    assert_eq!(
        join_with(Path::new("/aé"), "b", 'é').to_str().unwrap(),
        "/aé/b"
    );
    for (base, part) in [
        ("/a", "b"),
        ("/a/", "b"),
        ("", "b"),
        ("C:\\", "b"),
        ("/a\\", "b/c"),
    ] {
        assert_eq!(
            join(Path::new(base), part).to_str().unwrap(),
            join_with(Path::new(base), part, MAIN_SEPARATOR)
                .to_str()
                .unwrap(),
            "{base} + {part}"
        );
    }
}

#[cfg(unix)]
#[test]
fn on_unix_join_is_path_join_byte_for_byte() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let folder = Path::new(OsStr::from_bytes(b"/w/p\xff"));
    assert_eq!(join(folder, "orq").as_os_str().as_bytes(), b"/w/p\xff/orq");
    let rows = [
        ("/a", "b"),
        ("/a/", "b"),
        ("", "b"),
        ("/a\\", "b"),
        ("/q/q.toml.orq", "logs/p1-1.log"),
        ("/", ".orq"),
    ];
    for (base, part) in rows {
        assert_eq!(
            join(Path::new(base), part).as_os_str(),
            Path::new(base).join(part).as_os_str(),
            "{base} + {part}"
        );
    }
}
