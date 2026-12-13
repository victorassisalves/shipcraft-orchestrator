//! Item 024: real queue files; no external tools.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::*;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const ORQ: &str = "[projects.orq]\npath = \"../orq\"\n";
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
            "item024-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let t = Self {
            root: root.canonicalize().unwrap(),
        };
        for dir in ["orq", "site", "queues"] {
            fs::create_dir_all(t.p(dir)).unwrap();
        }
        t
    }
    fn p(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }
    fn write(&self, rel: &str, text: &str) -> PathBuf {
        let path = self.p(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
    fn read(&self, text: &str) -> Result<QueueSpec, QueueRefused> {
        QueueFile::new().read(&self.write("queues/queue.toml", text))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary folder");
    }
}
fn invalid(t: &Temp, why: &str) -> String {
    format!(
        "{me} refused: queue file {} is not valid\nWhy: {why}\nNext: fix the queue file and run again",
        t.p("queues/queue.toml").display(),
        me = me!()
    )
}
fn refused(t: &Temp, text: &str) -> String {
    t.read(text).unwrap_err().refusal().text().to_owned()
}
fn unreadable(f: &Path, why: &str) -> String {
    format!(
        "{me} refused: queue file {} cannot be read\nWhy: {why}\nNext: give {me} the path of a queue file it can read",
        f.display(),
        me = me!()
    )
}
fn inside(f: &Path, p: &Path, d: &Path, n: &str) -> String {
    format!(
        "{me} refused: queue file {} is inside {}\nWhy: {} is inside {}, the folder of project {n} or its .orq folder, which agent sessions of {me} run can write; a session could change the queue, its limits or its flags\nNext: move the queue file outside every project folder and every project's .orq folder, then run again",
        f.display(),
        d.display(),
        p.display(),
        d.display(),
        me = me!()
    )
}
fn read_refusal(f: &Path) -> String {
    QueueFile::new()
        .read(f)
        .unwrap_err()
        .refusal()
        .text()
        .to_owned()
}
fn entry(project: &str, item: &str, list: QueueList) -> QueueEntry {
    QueueEntry::new(project, item, list)
}
fn check_invalid(t: &Temp, text: &str, why: &str) {
    assert_eq!(refused(t, text), invalid(t, why), "input: {text:?}");
}

#[test] // AC 2
fn full_file_returns_canonical_sorted_projects_and_entries_in_list_order() {
    let t = Temp::new("full");
    let text = format!(
        "[queue]\nnow = [\"orq 024\", \"site 003\"]\nnext = [\"orq 025\"]\nlater = [\"site 001\", \"orq 030\"]\n\n[limits]\nwip = 3\nsessions = 1\nrunners = 2\n\n[run]\nflags = [\"--pack\", \"--ci-cap=3\", \"--notify=/usr/local/bin/n\"]\n\n[projects.site]\npath = \"{}\"\nwip = 1\n\n{ORQ}",
        t.p("site").display()
    );
    let expected = QueueSpec::new(
        &t.p("queues/queue.toml"),
        &[
            entry("orq", "024", QueueList::Now),
            entry("site", "003", QueueList::Now),
            entry("orq", "025", QueueList::Next),
            entry("site", "001", QueueList::Later),
            entry("orq", "030", QueueList::Later),
        ],
        &[
            QueueProject::new("orq", 2).with_path(&t.p("orq")),
            QueueProject::new("site", 1).with_path(&t.p("site")),
        ],
        QueueLimits::new(3, 1, 2),
        &["--pack", "--ci-cap=3", "--notify=/usr/local/bin/n"],
    );
    let actual = t.read(&text).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(actual.folder(), t.p("queues/queue.toml.orq"));
}

#[test] // AC 3
fn defaults_apply_to_empty_files_and_each_missing_key() {
    let t = Temp::new("defaults");
    assert_eq!(
        t.read(&format!("{ORQ}[queue]\nnow = [\"orq 001\"]\n")),
        Ok(QueueSpec::new(
            &t.p("queues/queue.toml"),
            &[entry("orq", "001", QueueList::Now)],
            &[QueueProject::new("orq", 2).with_path(&t.p("orq"))],
            QueueLimits::default(),
            &[],
        ))
    );
    assert_eq!(
        t.read(""),
        Ok(QueueSpec::new(
            &t.p("queues/queue.toml"),
            &[],
            &[],
            QueueLimits::default(),
            &[]
        ))
    );
    assert_eq!(
        t.read("[limits]\nwip = 3\n").unwrap().limits(),
        QueueLimits::new(3, 2, 1)
    );
    assert_eq!(
        t.read("[limits]\nsessions = 1\n").unwrap().limits(),
        QueueLimits::new(2, 1, 1)
    );
}

#[test] // AC 4
fn all_limit_endpoints_are_accepted() {
    let t = Temp::new("endpoints");
    for (wip, sessions, runners, project) in [(1, 1, 1, 1), (4, 2, 2, 2)] {
        let spec = t.read(&format!("[limits]\nwip = {wip}\nsessions = {sessions}\nrunners = {runners}\n{ORQ}wip = {project}\n")).unwrap();
        assert_eq!(spec.limits(), QueueLimits::new(wip, sessions, runners));
        assert_eq!(spec.projects()[0].wip(), project);
    }
}

#[test] // AC 5a
fn global_limits_refuse_out_of_bounds_before_narrowing_integers() {
    let t = Temp::new("global-bounds");
    for (key, v, max) in [
        ("wip", 0i64, 4),
        ("wip", 5, 4),
        ("wip", 4294967297, 4),
        ("sessions", 0, 2),
        ("sessions", 3, 2),
        ("runners", 0, 2),
        ("runners", 3, 2),
        ("runners", -1, 2),
    ] {
        check_invalid(
            &t,
            &format!("[limits]\n{key} = {v}\n"),
            &format!("limits.{key} is {v}; it must be from 1 to {max}"),
        );
    }
}

#[test] // AC 5b
fn project_wip_refuses_zero_three_and_a_wrapping_integer() {
    let t = Temp::new("project-bounds");
    for v in [0i64, 3, 4294967298] {
        check_invalid(
            &t,
            &format!("{ORQ}wip = {v}\n"),
            &format!("projects.orq.wip is {v}; it must be from 1 to 2"),
        );
    }
}

#[test] // AC 6a
fn scalar_and_table_types_are_checked() {
    let t = Temp::new("types");
    for (text, why) in [
        (
            "[limits]\nwip = \"2\"\n".to_owned(),
            "limits.wip must be an integer",
        ),
        (
            "[limits]\nsessions = 2.0\n".to_owned(),
            "limits.sessions must be an integer",
        ),
        (
            format!("{ORQ}wip = true\n"),
            "projects.orq.wip must be an integer",
        ),
        ("limits = 3\n".to_owned(), "limits must be a table"),
        (
            "[projects]\norq = \"../orq\"\n".to_owned(),
            "projects.orq must be a table",
        ),
        (
            "[projects.orq]\npath = 3\n".to_owned(),
            "projects.orq.path must be a string",
        ),
    ] {
        check_invalid(&t, &text, why);
    }
}

#[test] // AC 6b
fn arrays_must_hold_only_strings() {
    let t = Temp::new("array-types");
    for (text, why) in [
        (
            "[queue]\nnow = \"orq 001\"\n",
            "queue.now must be an array of strings",
        ),
        (
            "[queue]\nlater = [1]\n",
            "queue.later must be an array of strings",
        ),
        (
            "[run]\nflags = \"--pack\"\n",
            "run.flags must be an array of strings",
        ),
    ] {
        check_invalid(&t, text, why);
    }
}

#[test] // AC 7a
fn unknown_keys_are_named_in_byte_order() {
    let t = Temp::new("unknown-keys");
    for (text, why) in [
        ("[limit]\nwip = 1\n", "unknown key limit"),
        ("[limits]\nsesions = 1\n", "unknown key limits.sesions"),
        ("[run]\nmerge-wait = 5\n", "unknown key run.merge-wait"),
        ("[queue]\nsoon = []\n", "unknown key queue.soon"),
        ("zeta = 1\nalpha = 2\n", "unknown key alpha"),
    ] {
        check_invalid(&t, text, why);
    }
}

#[test] // AC 7b
fn unknown_project_keys_precede_a_missing_path() {
    let t = Temp::new("project-keys");
    check_invalid(
        &t,
        &format!("{ORQ}area = \"x\"\n"),
        "unknown key projects.orq.area",
    );
    check_invalid(
        &t,
        "[projects.orq]\npaht = \"../orq\"\n",
        "unknown key projects.orq.paht",
    );
}

#[test] // AC 8a
fn project_names_accept_digits_trailing_dash_and_forty_bytes() {
    let t = Temp::new("names-good");
    for name in [
        "a".to_owned(),
        "0-x".to_owned(),
        "a-".to_owned(),
        "a".repeat(40),
    ] {
        let spec = t
            .read(&format!("[projects.\"{name}\"]\npath = \"../orq\"\n"))
            .unwrap();
        assert_eq!(spec.projects()[0].name(), name);
    }
}

#[test] // AC 8b
fn project_names_refuse_bad_bytes_and_escape_controls() {
    let t = Temp::new("names-bad");
    for (written, shown) in [
        ("Orq".to_owned(), "Orq".to_owned()),
        ("-a".to_owned(), "-a".to_owned()),
        ("a_b".to_owned(), "a_b".to_owned()),
        ("a.b".to_owned(), "a.b".to_owned()),
        ("a".repeat(41), "a".repeat(41)),
        ("".to_owned(), "".to_owned()),
        ("a b".to_owned(), "a b".to_owned()),
        ("\\u001b".to_owned(), "\\u{1b}".to_owned()),
    ] {
        check_invalid(
            &t,
            &format!("[projects.\"{written}\"]\npath = \"../orq\"\n"),
            &format!(
                "project name `{shown}` is not 1 to 40 of a to z, 0 to 9 and -, starting with a letter or digit"
            ),
        );
    }
}

#[test] // AC 9a
fn project_paths_follow_symlinks_and_drop_trailing_slashes() {
    let t = Temp::new("path-good");
    symlink(t.p("site"), t.p("site-link")).unwrap();
    let spec = t
        .read("[projects.site]\npath = \"../site-link/\"\n")
        .unwrap();
    assert_eq!(spec.projects()[0].path(), Some(t.p("site").as_path()));
}

#[test] // AC 9b
fn project_paths_refuse_missing_empty_nonfolder_and_aliases() {
    let t = Temp::new("path-bad");
    t.write("plain", "file");
    symlink(t.p("site"), t.p("site-link")).unwrap();
    for (text, why) in [
        ("[projects.orq]\nwip = 1\n", "projects.orq has no path"),
        (
            "[projects.orq]\npath = \"\"\n",
            "projects.orq.path is empty",
        ),
        (
            "[projects.orq]\npath = \"../nope\"\n",
            "projects.orq.path `../nope` is not an existing folder",
        ),
        (
            "[projects.orq]\npath = \"../plain\"\n",
            "projects.orq.path `../plain` is not an existing folder",
        ),
    ] {
        check_invalid(&t, text, why);
    }
    check_invalid(
        &t,
        &format!(
            "{ORQ}[projects.site]\npath = \"../site\"\n[projects.web]\npath = \"../site-link\"\n"
        ),
        &format!(
            "projects.site and projects.web name one folder, `{}`",
            t.p("site").display()
        ),
    );
}

#[test] // AC 10a
fn queue_cannot_live_in_a_project_or_its_orq_folder() {
    let t = Temp::new("inside");
    let f = t.write("orq/queue.toml", "[projects.orq]\npath = \".\"\n");
    assert_eq!(read_refusal(&f), inside(&f, &f, &t.p("orq"), "orq"));
    let f = t.write(
        "orq.orq/logs/queue.toml",
        "[projects.orq]\npath = \"../../orq\"\n",
    );
    assert_eq!(read_refusal(&f), inside(&f, &f, &t.p("orq.orq"), "orq"));
}

#[test] // AC 10b
fn queue_location_checks_targets_link_places_orq_aliases_and_ancestor_links() {
    let t = Temp::new("inside-links");
    let real = t.write("queues/real.toml", ORQ);
    let f = t.p("orq/queue.toml");
    symlink(&real, &f).unwrap();
    assert_eq!(read_refusal(&f), inside(&f, &f, &t.p("orq"), "orq"));

    fs::create_dir_all(t.p("elsewhere")).unwrap();
    symlink(t.p("elsewhere"), t.p("site.orq")).unwrap();
    let f = t.write(
        "elsewhere/queue.toml",
        "[projects.site]\npath = \"../site\"\n",
    );
    assert_eq!(read_refusal(&f), inside(&f, &f, &t.p("elsewhere"), "site"));

    symlink(t.p("site"), t.p("site-link")).unwrap();
    let f = t.write(
        "site-link.orq/queue.toml",
        "[projects.site]\npath = \"../site-link\"\n",
    );
    assert_eq!(
        read_refusal(&f),
        inside(&f, &f, &t.p("site-link.orq"), "site")
    );

    let real = t.write("orq/real.toml", "[projects.orq]\npath = \".\"\n");
    let f = t.p("queues/via.toml");
    symlink(&real, &f).unwrap();
    assert_eq!(read_refusal(&f), inside(&f, &real, &t.p("orq"), "orq"));

    t.write("queues/queue.toml", ORQ);
    symlink(t.p("queues"), t.p("orq/dir")).unwrap();
    let f = t.p("orq/dir/queue.toml");
    assert_eq!(
        read_refusal(&f),
        inside(&f, &t.p("orq/dir"), &t.p("orq"), "orq")
    );
}

#[test] // AC 10c
fn outside_paths_use_component_boundaries_and_the_real_file_parent() {
    let t = Temp::new("outside");
    let f = t.write("orq-other/queue.toml", ORQ);
    assert!(QueueFile::new().read(&f).is_ok());
    let f = t.write("queue.toml", "[projects.orq]\npath = \"orq\"\n");
    assert_eq!(
        QueueFile::new().read(&f).unwrap().projects()[0].path(),
        Some(t.p("orq").as_path())
    );
    let real = t.write("queues/queue.toml", ORQ);
    fs::create_dir_all(t.p("a/b")).unwrap();
    let f = t.p("a/b/q.toml");
    symlink(&real, &f).unwrap();
    let spec = QueueFile::new().read(&f).unwrap();
    assert_eq!(spec.file(), real);
    assert_eq!(spec.folder(), t.p("queues/queue.toml.orq"));
    assert_eq!(spec.projects()[0].path(), Some(t.p("orq").as_path()));
}

#[test] // AC 11a
fn allowed_flags_keep_order_and_leave_values_to_the_child() {
    let t = Temp::new("flags-good");
    let spec = t
        .read(
            "[run]\nflags = [\"--review-cap=x\", \"--pack\", \"--ci-cap=9\", \"--notify=rel/n\"]\n",
        )
        .unwrap();
    assert_eq!(
        spec.flags(),
        ["--review-cap=x", "--pack", "--ci-cap=9", "--notify=rel/n"]
    );
}

#[test] // AC 11b
fn flags_refuse_unknown_missing_values_controls_and_duplicate_names() {
    let t = Temp::new("flags-bad");
    for flag in [
        "--worktree",
        "--queue=x",
        "--dry-run",
        "--pack=1",
        "--draft=1",
        "--Draft",
        "--ci-cap",
        "--ci-cap=",
        "--ci-capx=1",
        "--review-cap",
        "--notify=",
        "--merge-wait",
        "pack",
        "--Pack",
        "",
        "--ci-cap=1\\u0007",
    ] {
        let shown = if flag.ends_with("\\u0007") {
            "--ci-cap=1\\u{7}"
        } else {
            flag
        };
        check_invalid(
            &t,
            &format!("[run]\nflags = [\"{flag}\"]\n"),
            &format!(
                "run.flags has `{shown}`; the only flags are --pack and --draft, and --ci-cap=, --review-cap=, --merge-wait= or --notify= with a value"
            ),
        );
    }
    check_invalid(
        &t,
        "[run]\nflags = [\"--ci-cap=1\", \"--pack\", \"--ci-cap=2\"]\n",
        "run.flags has --ci-cap twice",
    );
    check_invalid(
        &t,
        "[run]\nflags = [\"--pack\", \"--pack\"]\n",
        "run.flags has --pack twice",
    );
    check_invalid(
        &t,
        "[run]\nflags = [\"--draft\", \"--pack\", \"--draft\"]\n",
        "run.flags has --draft twice",
    );
    check_invalid(
        &t,
        "[run]\nflags = [\"--merge-wait=10081\"]\n",
        concat!(
            "run.flags has `--merge-wait=10081`; --merge-wait= takes one to five digits, 0 to 10080 minutes, as ",
            me!(),
            " run does"
        ),
    );
    assert_eq!(
        t.read("[run]\nflags = [\"--merge-wait=5\"]\n")
            .unwrap()
            .flags(),
        ["--merge-wait=5"]
    );
}

#[test] // AC 11c
fn notify_cannot_be_in_any_project_even_through_an_ancestor_link() {
    let t = Temp::new("notify-location");
    t.write("site/n", "program");
    t.write("queues/n", "program");
    symlink(t.p("queues"), t.p("site/d")).unwrap();
    for rel in ["site/n", "queues/n", "site/d/n"] {
        let flag = format!("--notify={}", t.p(rel).display());
        let text =
            format!("{ORQ}[projects.site]\npath = \"../site\"\n[run]\nflags = [\"{flag}\"]\n");
        if rel == "queues/n" {
            assert!(t.read(&text).is_ok());
        } else {
            check_invalid(
                &t,
                &text,
                &format!(
                    "run.flags has `{flag}`, a program inside {}, the folder of project site or its .orq folder",
                    t.p("site").display()
                ),
            );
        }
    }
}

#[test] // AC 12a
fn entry_words_split_on_ascii_whitespace_and_allow_forty_byte_ids() {
    let t = Temp::new("entries-good");
    let long = "1".repeat(40);
    let spec = t
        .read(&format!(
            "{ORQ}[queue]\nnow = [\"  orq\\t001 \", \"orq a_1\", \"orq {long}\"]\n"
        ))
        .unwrap();
    assert_eq!(
        spec.entries(),
        [
            entry("orq", "001", QueueList::Now),
            entry("orq", "a_1", QueueList::Now),
            entry("orq", &long, QueueList::Now)
        ]
    );
}

#[test] // AC 12b
fn malformed_entries_refuse_extra_words_paths_and_bad_item_ids() {
    let t = Temp::new("entries-bad");
    let long = format!("orq {}", "1".repeat(41));
    for e in [
        "orq",
        "orq 001 x",
        "",
        "orq 001-a",
        "orq item-001",
        "orq docs/items/item-001.md",
        "orq A1",
        "orq _",
        "orq _1",
        &long,
    ] {
        check_invalid(
            &t,
            &format!("{ORQ}[queue]\nnext = [\"{e}\"]\n"),
            &format!(
                "queue.next entry `{e}` is not a project name and an item id, with an item id of 1 to 40 of a to z, 0 to 9 and _, starting with a letter or digit"
            ),
        );
    }
}

#[test] // AC 13
fn entries_must_name_a_listed_project_in_every_list() {
    let t = Temp::new("unknown-project");
    check_invalid(
        &t,
        &format!("{ORQ}[queue]\nnow = [\"orq 001\"]\nlater = [\"site 001\"]\n"),
        "queue.later entry `site 001` names project `site`, which the projects table does not list",
    );
}

#[test] // AC 14a
fn duplicates_are_normalized_within_and_across_lists() {
    let t = Temp::new("duplicates");
    check_invalid(
        &t,
        &format!("{ORQ}[queue]\nnow = [\"orq 001\"]\nlater = [\"orq  001\"]\n"),
        "queue.later entry `orq  001` repeats `orq 001` of queue.now",
    );
    check_invalid(
        &t,
        &format!("{ORQ}[queue]\nnow = [\"orq 002\", \"orq 002\"]\n"),
        "queue.now entry `orq 002` repeats `orq 002` of queue.now",
    );
}

#[test] // AC 14b
fn the_same_item_id_in_two_projects_is_not_a_duplicate() {
    let t = Temp::new("distinct-projects");
    let spec = t
        .read(&format!(
            "{ORQ}[projects.site]\npath = \"../site\"\n[queue]\nnow = [\"orq 001\", \"site 001\"]\n"
        ))
        .unwrap();
    assert_eq!(
        spec.entries(),
        [
            entry("orq", "001", QueueList::Now),
            entry("site", "001", QueueList::Now)
        ]
    );
}

#[test] // AC 15a
fn missing_files_directories_and_dangling_links_cannot_be_read() {
    let t = Temp::new("unreadable");
    symlink(t.p("queues/gone.toml"), t.p("queues/dangling.toml")).unwrap();
    for (rel, reason) in [
        ("queues/none.toml", "does not exist"),
        ("queues", "is not a regular file"),
        ("queues/dangling.toml", "does not exist"),
    ] {
        let f = t.p(rel);
        assert_eq!(
            read_refusal(&f),
            unreadable(&f, &format!("{} {reason}", f.display()))
        );
    }
}

#[test] // AC 15b
fn malformed_toml_and_non_utf8_are_invalid_in_three_lines() {
    let t = Temp::new("not-text-or-toml");
    for text in [
        "[limits]\nwip = 1\n[limits\n",
        "[projects.a]\npath = \"../orq\"\n[projects.a]\npath = \"../orq\"\n",
    ] {
        let actual = refused(&t, text);
        assert_eq!(actual.lines().count(), 3);
        assert!(
            actual.starts_with(&format!(
                "{me} refused: queue file {} is not valid\nWhy: not TOML at line 3: ",
                t.p("queues/queue.toml").display(),
                me = me!()
            )),
            "{actual}"
        );
        assert!(actual.ends_with("\nNext: fix the queue file and run again"));
    }
    let f = t.p("queues/bad.toml");
    fs::write(&f, b"[limits]\nwip = \"\xff\"\n").unwrap();
    assert_eq!(
        read_refusal(&f),
        format!(
            "{me} refused: queue file {} is not valid\nWhy: {} is not UTF-8 text\nNext: fix the queue file and run again",
            f.display(),
            f.display(),
            me = me!()
        )
    );
}

#[test] // AC 15c
fn size_cap_is_inclusive_and_hard_links_are_refused_until_removed() {
    let t = Temp::new("size-and-links");
    let spec = t.read(&" ".repeat(1048576)).unwrap();
    assert!(spec.entries().is_empty());
    assert!(spec.projects().is_empty());
    let f = t.p("queues/queue.toml");
    assert_eq!(
        t.read(&" ".repeat(1048577)).unwrap_err().refusal().text(),
        unreadable(&f, &format!("{} is larger than 1 MiB", f.display()))
    );
    t.write("queues/queue.toml", ORQ);
    fs::hard_link(&f, t.p("orq/h.toml")).unwrap();
    assert_eq!(
        read_refusal(&f),
        invalid(
            &t,
            &format!(
                "{} has 2 hard links; a queue file must have exactly one, since another link could be inside a project",
                f.display()
            )
        )
    );
    fs::remove_file(t.p("orq/h.toml")).unwrap();
    assert!(QueueFile::new().read(&f).is_ok());
}

#[test] // AC 16
fn first_fault_follows_schema_projects_location_limits_flags_then_entries() {
    let t = Temp::new("first-fault");
    check_invalid(
        &t,
        "bogus = 1\n[queue]\nnow = [\"x\"]\n",
        "unknown key bogus",
    );
    let f = t.write(
        "orq/queue.toml",
        "[limits]\nsessions = 3\n[projects.orq]\npath = \".\"\n",
    );
    assert_eq!(read_refusal(&f), inside(&f, &f, &t.p("orq"), "orq"));
    check_invalid(
        &t,
        "[limits]\nsessions = 3\n[run]\nflags = [\"--x\"]\n[queue]\nnow = [\"x\"]\n",
        "limits.sessions is 3; it must be from 1 to 2",
    );
    check_invalid(
        &t,
        "[run]\nflags = [\"--x\"]\n[queue]\nnow = [\"x\"]\n",
        "run.flags has `--x`; the only flags are --pack and --draft, and --ci-cap=, --review-cap=, --merge-wait= or --notify= with a value",
    );
}

#[test] // AC 17
fn every_read_observes_current_bytes_and_creates_nothing() {
    let t = Temp::new("reread");
    let reader = QueueFile::new();
    let f = t.write(
        "queues/queue.toml",
        &format!("{ORQ}[queue]\nnow = [\"orq 001\"]\n"),
    );
    let a = reader.read(&f);
    let b = reader.read(&f);
    assert_eq!(a, b);
    assert_eq!(a.unwrap().entries(), [entry("orq", "001", QueueList::Now)]);
    t.write(
        "queues/queue.toml",
        &format!("{ORQ}[queue]\nnow = [\"orq 002\"]\n"),
    );
    assert_eq!(
        reader.read(&f).unwrap().entries(),
        [entry("orq", "002", QueueList::Now)]
    );
    let files: Vec<_> = fs::read_dir(t.p("queues"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(files, [std::ffi::OsString::from("queue.toml")]);
}

#[test] // AC 18
fn refusals_keep_exact_read_bytes_and_none_when_not_read() {
    let t = Temp::new("content");
    assert_eq!(
        t.read("[limits\n").unwrap_err().content(),
        Some(b"[limits\n".as_slice())
    );
    let bytes = b"[limits]\nwip = \"\xff\"\n";
    let f = t.p("queues/bad.toml");
    fs::write(&f, bytes).unwrap();
    assert_eq!(
        QueueFile::new().read(&f).unwrap_err().content(),
        Some(bytes.as_slice())
    );
    let text = "[projects.orq]\npath = \".\"\n";
    let f = t.write("orq/queue.toml", text);
    assert_eq!(
        QueueFile::new().read(&f).unwrap_err().content(),
        Some(text.as_bytes())
    );
    assert_eq!(
        QueueFile::new()
            .read(&t.p("queues/none.toml"))
            .unwrap_err()
            .content(),
        None
    );
    assert_eq!(t.read(&" ".repeat(1048577)).unwrap_err().content(), None);
}
