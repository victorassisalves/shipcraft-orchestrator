//! Item 141: committed repair facts give a safe continuation command.
#![allow(dead_code)]
include!("fixtures/pending_repaired_support.rs");
const LP: &str = ".shipcraft/locks/4defac81cc18.json";
const OTHER: &str = ".shipcraft/locks/aaaaaaaaaaaa.json";
const PROGRAM: &str = "/tools/shipmaster with spaces";
fn sha(n: char) -> Sha {
    Sha::parse(&n.to_string().repeat(40)).unwrap()
}
struct Evidence;
impl PendingEvidence for Evidence {
    fn common_dir(&self, p: &Path) -> Result<PathBuf, ToolError> {
        Ok(p.join(".git"))
    }
    fn item_file(&self, p: &Path, i: &str) -> Option<PathBuf> {
        (i != "905").then(|| p.join(format!("docs/items/item-{i}-w.md")))
    }
    fn is_file(&self, _: &Path) -> bool {
        true
    }
    fn modified(&self, _: &Path) -> Option<Timestamp> {
        Some(t(100_000))
    }
    fn head_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
    fn tail_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
}
fn start(i: &str, p: Phase, n: u32, d: i64, commit: Option<Sha>) -> JournalRow {
    let mut s = AttemptStart::new(
        AttemptKey::new(i, p, n),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        t(d),
        "none",
    )
    .with_lock(LP);
    if let Some(c) = commit {
        s = s.with_red_commit(c);
    }
    if p == Red && n == 2 {
        s = s.with_repair(None);
    }
    JournalRow::Start(s)
}
fn red_end(i: &str, n: u32, d: i64, commit: Option<Sha>) -> JournalRow {
    let mut end = AttemptEnd::new(AttemptKey::new(i, Red, n), t(d), EndOk).with_lock(LP);
    if let Some(c) = commit {
        end = end.with_red_commit(c);
    }
    JournalRow::End(end)
}
// A first reporting GREEN may have committed; it still started at the first RED.
fn report_rows(i: &str, second: bool, null_start: bool, null_end: bool) -> Vec<JournalRow> {
    let mut rows = vec![
        start(i, Red, 1, 0, None),
        red_end(i, 1, 1, Some(sha('a'))),
        start(i, Green, 1, 2, Some(sha('a'))),
        e(i, Green, 1, 3, WrongTest),
    ];
    if second {
        rows.extend([
            start(i, Red, 2, 4, None),
            red_end(i, 2, 5, (!null_end).then(|| sha('b'))),
            start(i, Green, 2, 6, (!null_start).then(|| sha('b'))),
            e(i, Green, 2, 7, WrongTest),
        ]);
    }
    rows
}
fn setup(name: &str, ids: &[&str], old: Option<&str>, second: bool) -> Fakes {
    let mut f = Fakes::new(name);
    for id in ids {
        f.item(id, Areas::whole());
    }
    let branch = old.map(|i| format!("item/{i}-w")).unwrap_or("main".into());
    let wt: Vec<_> = ids.iter().copied().filter(|i| Some(*i) != old).collect();
    f.list(&branch, &wt);
    f.branches(
        &ids.iter()
            .map(|i| format!("item/{i}-w"))
            .collect::<Vec<_>>()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    f.rows(
        ids.iter()
            .flat_map(|i| report_rows(i, second, false, false))
            .collect(),
    );
    f
}
fn gather(
    fs: &[Fakes],
    entries: &[QueueEntry],
    answers: &[PendingAnswer],
) -> (QueueSpec, StatusView, PendingView) {
    let projects: Vec<_> = fs.iter().map(Fakes::project).collect();
    let spec = QueueSpec::new(
        Path::new("/q/q.toml"),
        entries,
        &projects,
        QueueLimits::new(20, 2, 1),
        &["--no-review", "--max-fixes=2"],
    );
    let views: Vec<_> = fs
        .iter()
        .map(|f| {
            let ids: Vec<_> = entries
                .iter()
                .filter(|e| e.project() == f.name)
                .map(QueueEntry::item)
                .collect();
            if f.name == "stale" {
                gather_project(
                    &f.project(),
                    &ids,
                    &f.ports().with_answers(answers).with_base_read(&Stale),
                )
            } else {
                gather_project(&f.project(), &ids, &f.ports().with_answers(answers))
            }
        })
        .collect();
    let status = view(&spec, &views);
    let pending = pending_view(&spec, &status, &Evidence, Path::new(PROGRAM));
    (spec, status, pending)
}
fn facts() -> BranchFacts {
    BranchFacts::new(Lane::Behavior)
        .with_committed(&[LP, "tests/t.rs"])
        .with_open_locks(&[LP])
        .with_in_head(&[LP])
        .with_head_changed(&[LP, "tests/t.rs"])
}
fn repair_next(head: Sha, branch: &str, folder: &Path) -> String {
    let folder = pending_shell_quote(
        &folder
            .to_string_lossy()
            .chars()
            .filter(|c| *c == '\t' || !c.is_control())
            .collect::<String>(),
    );
    format!(
        "commit {}, which changed the lock, is at the head of {branch} and its lock is open; first make sure that no session is working in {folder}; if git -C {folder} status shows changes, set them aside with git -C {folder} stash push --include-untracked; then run the command, which starts a new GREEN session from that commit; it refuses while there are changes, and it does not restore work that was set aside",
        head.as_str()
    )
}
fn check_change(before: &PendingEntry, after: &PendingEntry, project: &Path, folder: &Path) {
    let item = before.item().unwrap();
    assert_eq!(
        after.next(),
        repair_next(sha('c'), &format!("item/{item}-w"), folder)
    );
    assert_eq!(
        after.command().expect("repair gives a command").argv(),
        [
            PROGRAM,
            "run",
            project.to_str().unwrap(),
            item,
            "--worktree",
            "--queue=/q/q.toml",
            "--no-review",
            "--max-fixes=2"
        ]
    );
    // Compare every field exposed by the entry, besides the two deliberately changed.
    assert_eq!(after.id(), before.id());
    assert_eq!(after.project(), before.project());
    assert_eq!(after.item(), before.item());
    assert_eq!(after.list(), before.list());
    assert_eq!(after.reason(), before.reason());
    assert_eq!(after.why(), before.why());
    assert_eq!(after.phase(), before.phase());
    assert_eq!(after.attempt(), before.attempt());
    assert_eq!(after.action(), before.action());
    assert_eq!(after.answer_choices(), before.answer_choices());
    assert_eq!(after.held(), before.held());
    assert_eq!(after.answer(), before.answer());
    assert_eq!(after.at_row(), before.at_row());
    assert_eq!(after.wrong_test(), before.wrong_test());
    assert_eq!(after.branches(), before.branches());
    assert_eq!(after.item_file(), before.item_file());
    assert_eq!(after.journal(), before.journal());
    assert_eq!(after.log(), before.log());
    assert_eq!(after.worktree(), before.worktree());
    assert_eq!(after.wrong_test_report(), before.wrong_test_report());
    assert_eq!(after.pr(), before.pr());
    assert_eq!(after.refusal(), before.refusal());
    assert_eq!(after.decisions(), before.decisions());
    assert_eq!(after.merged(), before.merged());
}
#[test]
fn a_repair_at_the_head_gives_the_run_command() {
    let mut f = setup("p1", &["901", "902", "906"], None, true);
    f.rows(
        [
            report_rows("901", false, false, false),
            report_rows("902", true, false, false),
            report_rows("906", true, true, false),
        ]
        .concat(),
    );
    let fs = [
        f,
        setup("old space", &["903"], Some("903"), false),
        setup("old2", &["904"], Some("904"), true),
    ];
    let entries = [
        now("p1", "901"),
        now("p1", "902"),
        now("old space", "903"),
        now("old2", "904"),
        now("p1", "906"),
    ];
    let (spec, status, before) = gather(&fs, &entries, &[]);
    assert_eq!(before.entries().len(), 5);
    let mut after = before.clone();
    for entry in before.entries() {
        let item = entry.item().unwrap();
        let read = RepairRead::new(&format!("item/{item}-w"), sha('c'), facts());
        after = after.with_repair(&spec, &status, entry.id(), &read, Path::new(PROGRAM));
    }
    for (b, a) in before.entries().iter().zip(after.entries()) {
        let project = PathBuf::from(format!("/w/{}", b.project()));
        let folder = if b.project() == "p1" {
            w(b.item().unwrap())
        } else {
            project.clone()
        };
        check_change(b, a, &project, &folder);
    }
}
#[test]
fn what_run_refuses_keeps_todays_entry() {
    for mode in [
        "red-head",
        "later",
        "closed",
        "two",
        "another",
        "uncommitted-lock",
        "null",
        "branch",
        "unknown",
        "refused",
    ] {
        let mut f = setup("p1", &["901"], None, true);
        if mode == "null" {
            f.rows(report_rows("901", true, true, true));
        }
        if mode == "branch" {
            let mut rows = report_rows("901", true, false, false);
            if let JournalRow::End(end) = rows.last_mut().unwrap() {
                *end = end
                    .clone()
                    .with_wrong_test("demo::red_case", "/w/report.json");
            }
            f.rows(rows);
        }
        if mode == "refused" {
            let mut rows = report_rows("901", true, false, false);
            rows.extend([start("901", Red, 3, 8, None), e("901", Red, 3, 9, Refused)]);
            // A refused repair is explicitly a repair start.
            if let JournalRow::Start(s) = &mut rows[8] {
                *s = s.clone().with_repair(None);
            }
            f.rows(rows);
        }
        let (spec, status, before) = gather(&[f], &[now("p1", "901")], &[]);
        let entry = &before.entries()[0];
        let mut facts = facts();
        match mode {
            "later" => facts = facts.with_head_changed(&["tests/t.rs"]),
            "closed" => facts = facts.with_open_locks(&[]),
            "two" => {
                facts = facts
                    .with_committed(&[LP, OTHER])
                    .with_open_locks(&[LP, OTHER])
                    .with_in_head(&[LP, OTHER])
            }
            "another" => {
                facts = facts
                    .with_committed(&[OTHER])
                    .with_open_locks(&[OTHER])
                    .with_in_head(&[OTHER])
                    .with_head_changed(&[OTHER])
            }
            "uncommitted-lock" => facts = facts.with_committed(&["tests/t.rs"]),
            _ => {}
        }
        if ["red-head", "another", "null"].contains(&mode) {
            assert!(matches!(
                resume_at("901", "main", "item/901-w", &facts),
                Ok(ResumeAt::Green { .. })
            ));
        }
        let read = RepairRead::new(
            if mode == "branch" {
                "item/901-other"
            } else {
                "item/901-w"
            },
            if mode == "red-head" {
                sha('b')
            } else {
                sha('c')
            },
            facts,
        );
        let id = if mode == "unknown" {
            "p1/999/wrong_test/green-2"
        } else {
            entry.id()
        };
        let after = before
            .clone()
            .with_repair(&spec, &status, id, &read, Path::new(PROGRAM));
        assert_eq!(after, before, "{mode}");
    }
}
#[test]
fn only_wrong_test_entries_with_a_checkout_are_read() {
    let mut f = setup(
        "p1",
        &["901", "903", "904", "905", "906", "907", "908"],
        None,
        true,
    );
    f.list("main", &["901", "903", "905", "906", "907", "908"]);
    let mut rows: Vec<_> = ["901", "903", "904", "905"]
        .iter()
        .flat_map(|i| report_rows(i, true, false, false))
        .collect();
    for (id, result) in [("906", Refused), ("907", Failed), ("908", EndOk)] {
        rows.extend([
            start(id, Green, 1, 0, Some(sha('a'))),
            e(id, Green, 1, 1, result),
        ]);
    }
    f.rows(rows);
    let mut stale = Fakes::new("stale");
    stale.item("909", Areas::whole());
    let fs = [f, setup("p2", &["902"], Some("902"), true), stale];
    let entries = [
        now("p1", "901"),
        now("p2", "902"),
        now("p1", "903"),
        now("p1", "904"),
        now("p1", "905"),
        now("p1", "906"),
        now("p1", "907"),
        now("p1", "908"),
        now("stale", "909"),
    ];
    let (_, _, initial) = gather(&fs, &entries, &[]);
    let held = initial
        .entries()
        .iter()
        .find(|e| e.item() == Some("903"))
        .unwrap();
    let answers = [PendingAnswer::new(
        held.id(),
        held.at_row(),
        PendingChoice::Hold,
        t(20),
    )];
    let (_, status, pending) = gather(&fs, &entries, &answers);
    assert!(pending.entries().iter().any(|e| e.reason() == "stale_base"));
    assert_eq!(
        pending.repair_checkouts(&status),
        [
            ("p1/901/wrong_test/green-2".into(), w("901")),
            ("p2/902/wrong_test/green-2".into(), PathBuf::from("/w/p2")),
            ("p1/903/wrong_test/green-2".into(), w("903"))
        ]
    );
}
#[test]
fn a_held_entry_gets_the_command_and_stays_held() {
    let fs = [setup("p1", &["901"], None, true)];
    let entries = [now("p1", "901")];
    let (_, _, initial) = gather(&fs, &entries, &[]);
    let e = &initial.entries()[0];
    let answers = [PendingAnswer::new(
        e.id(),
        e.at_row(),
        PendingChoice::Hold,
        t(20),
    )];
    let (spec, status, before) = gather(&fs, &entries, &answers);
    let after = before.clone().with_repair(
        &spec,
        &status,
        e.id(),
        &RepairRead::new("item/901-w", sha('c'), facts()),
        Path::new(PROGRAM),
    );
    let a = &after.entries()[0];
    check_change(&before.entries()[0], a, Path::new("/w/p1"), &w("901"));
    assert!(a.held());
    assert_eq!(a.action(), "judge_test");
    assert_eq!(a.answer_choices(), [PendingChoice::Hold]);
    let shown = after.to_string();
    assert!(!shown.contains("  next:"));
    assert!(!shown.contains("  run:"));
    assert!(shown.lines().last().unwrap().contains("1 held"));
    assert_eq!(shown.lines().filter(|l| l.starts_with("p1/")).count(), 1);
}
