//! Item 134: decisions use the latest non-draft work and preserve refusal text.
use shipmaster_core::*;
use std::path::{Path, PathBuf};
fn at() -> Timestamp {
    Timestamp::parse("2026-12-16T12:00:00.000Z").unwrap()
}
fn start(id: &str, phase: Phase, lock: Option<&str>) -> JournalRow {
    let mut s = AttemptStart::new(
        AttemptKey::new(id, phase, 1),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        at(),
        "none",
    );
    if let Some(l) = lock {
        s = s.with_lock(l);
    }
    JournalRow::Start(s)
}
fn end(id: &str, phase: Phase, result: AttemptResult, lock: Option<&str>) -> JournalRow {
    let mut e = AttemptEnd::new(AttemptKey::new(id, phase, 1), at(), result);
    if let Some(l) = lock {
        e = e.with_lock(l);
    }
    JournalRow::End(e)
}
struct Facts(Vec<JournalRow>);
impl VcsRead for Facts {
    fn root(&self) -> Result<PathBuf, ToolError> {
        Ok("/w/p1".into())
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        panic!("unused")
    }
    fn branch_exists(&self, _: &str) -> Result<bool, ToolError> {
        panic!("unused")
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        panic!("unused")
    }
    fn changed_since(&self, _: &str) -> Result<Vec<String>, ToolError> {
        panic!("unused")
    }
    fn is_committed(&self, _: &str) -> Result<bool, ToolError> {
        panic!("unused")
    }
}
impl Worktrees for Facts {
    fn list(&self) -> Result<Vec<WorktreeEntry>, ToolError> {
        Ok(vec![
            WorktreeEntry::new(Path::new("/w/p1")).with_branch("main"),
        ])
    }
    fn worktree_git_dir(&self, _: &Path) -> Result<PathBuf, ToolError> {
        panic!("unused")
    }
    fn add(&self, _: &Path, _: &str, _: Option<&str>) -> Result<(), ToolError> {
        panic!("unused")
    }
    fn remove(&self, _: &Path) -> Result<(), ToolError> {
        panic!("unused")
    }
    fn delete_branch(&self, _: &str, _: &Sha) -> Result<(), ToolError> {
        panic!("unused")
    }
    fn holds(&self, _: &str, _: &str) -> Result<bool, ToolError> {
        panic!("unused")
    }
}
impl VcsDirs for Facts {
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        Ok("/w/p1/.git".into())
    }
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        self.git_dir()
    }
}
impl ItemBranches for Facts {
    fn item_branches(&self) -> Result<Vec<String>, ToolError> {
        Ok(vec![])
    }
}
impl JournalReader for Facts {
    fn read(&self, _: &Path) -> Result<Option<JournalRead>, ToolError> {
        Ok(Some(JournalRead::new("journal", self.0.clone(), vec![])))
    }
}
impl RunLockProbe for Facts {
    fn probe_run_lock(&self, _: &Path) -> Result<Option<RunHolder>, ToolError> {
        Ok(None)
    }
}
impl ItemLocks for Facts {
    fn take(&self, _: &str, _: &str, _: &Areas, _: Timestamp) -> Result<ItemLockTake, ToolError> {
        panic!("unused")
    }
    fn probe(&self, _: &str, _: &str) -> Result<Option<ItemLockState>, ToolError> {
        Ok(None)
    }
}
impl ItemSource for Facts {
    fn load(&self, id: &str) -> Result<ItemSpec, ItemError> {
        Ok(ItemSpec::new(id, "w", Lane::Behavior, None))
    }
}
fn project(rows: Vec<JournalRow>, ids: &[&str]) -> ProjectView {
    let f = Facts(rows);
    gather_project(
        &QueueProject::new("p1", 2).with_path(Path::new("/w/p1")),
        ids,
        &StatusPorts::new(&f, &f, &f, &f, &f),
    )
}
fn report(locks: &[(&str, &str)]) -> CloseEvidence {
    CloseEvidence::Report(Ok(Some(DeliveryRead::new(
        locks
            .iter()
            .map(|(l, s)| LockDelivery::new(l, "feature", s))
            .collect(),
        vec![],
        vec![],
    ))))
}
fn refusal(why: &str, next: &str) -> Refusal {
    Refusal::new(
        "shipmaster",
        "shipmaster close closed nothing in project p1",
        why,
        next,
    )
}
const PR: &str = "close each item alone with --pr=<number>, the pull request that merged it";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
#[test]
fn the_session_refusal_names_both_variables() {
    for marker in ["SHIPMASTER_SESSION", "CUSTOM_SESSION"] {
        assert_eq!(
            close_session_refusal(marker),
            Refusal::new(
                "shipmaster",
                "shipmaster close does not run inside an agent session that shipmaster started",
                &format!(
                    "{marker} or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session never closes an item for a person"
                ),
                &format!(
                    "run shipmaster close from your own shell, outside every agent session; if this shell is not one, run unset {marker} ORQ_SESSION, then run shipmaster close again"
                )
            )
        );
    }
}
#[test]
fn the_last_recorded_lock_is_the_evidence() {
    let rows = vec![
        start("901", Phase::Red, Some(".shipcraft/locks/first.json")),
        end("901", Phase::Red, AttemptResult::Ok, Some(L)),
        start("901", Phase::Draft, Some(".shipcraft/locks/draft.json")),
        end(
            "901",
            Phase::Draft,
            AttemptResult::Ok,
            Some(".shipcraft/locks/draft.json"),
        ),
        start("902", Phase::Green, Some(L)),
    ];
    let p = project(rows, &["901", "902"]);
    assert_eq!(close_open_ids(&p, &["902", "901"]).unwrap(), ["902", "901"]);
    assert_eq!(
        close_rows(
            &p,
            &["902", "901"],
            &report(&[
                ("first", "open"),
                ("66a3beb6a1da", "merged"),
                ("draft", "open")
            ]),
            at()
        )
        .unwrap(),
        [
            (
                ClosedRow::new("902", at(), ClosedSource::ShipcraftReport, "66a3beb6a1da").unwrap(),
                1
            ),
            (
                ClosedRow::new("901", at(), ClosedSource::ShipcraftReport, "66a3beb6a1da").unwrap(),
                2
            )
        ]
    );
    assert_eq!(
        close_rows(&p, &["901"], &CloseEvidence::Pr(21), at()).unwrap(),
        [(
            ClosedRow::new("901", at(), ClosedSource::Pr, "21").unwrap(),
            2
        )]
    );
}
#[test]
fn a_lock_that_did_not_merge_refuses() {
    let mut rows = vec![];
    let mut bad = vec![
        "no_lock",
        "red_open",
        "red_refused",
        "red_interrupted",
        "green",
        "bad_path",
        "later_bad_path",
        "bad_ref",
    ];
    for id in &bad {
        if *id != "no_lock" && *id != "bad_path" && *id != "bad_ref" {
            rows.push(end(id, Phase::Red, AttemptResult::Ok, Some(L)));
        }
        match *id {
            "red_open" | "red_refused" | "red_interrupted" | "green" => {
                let phase = if *id == "green" {
                    Phase::Green
                } else {
                    Phase::Red
                };
                rows.push(start(id, phase, None));
                if *id == "red_refused" {
                    rows.push(end(id, phase, AttemptResult::Refused, None));
                }
                if *id == "red_interrupted" {
                    rows.push(end(id, phase, AttemptResult::Interrupted, None));
                }
            }
            "bad_path" | "later_bad_path" => rows.push(end(
                id,
                Phase::Green,
                AttemptResult::Ok,
                Some("elsewhere/lock.json"),
            )),
            "bad_ref" => rows.push(end(
                id,
                Phase::Green,
                AttemptResult::Ok,
                Some(".shipcraft/locks/a.b.json"),
            )),
            _ => {}
        }
    }
    rows.push(end("good", Phase::Green, AttemptResult::Ok, Some(L)));
    bad.insert(2, "good");
    let p = project(rows, &bad);
    let want: Vec<_> = bad.iter().copied().filter(|id| *id != "good").collect();
    assert_eq!(
        close_rows(&p, &bad, &report(&[("66a3beb6a1da", "merged")]), at()).unwrap_err(),
        refusal(
            &format!(
                "the journal holds no Shipcraft lock for the latest work of: {}",
                want.join(", ")
            ),
            PR
        )
    );
    let ids = [
        "missing",
        "open",
        "closed",
        "merge_not_observed",
        "two",
        "good",
    ];
    let mut rows = vec![];
    for id in ids {
        if id == "two" {
            rows.push(end(id, Phase::Red, AttemptResult::Ok, Some(L)));
        }
        rows.push(end(
            id,
            Phase::Green,
            AttemptResult::Ok,
            Some(&format!(".shipcraft/locks/{id}.json")),
        ));
    }
    let p = project(rows, &ids);
    let evidence = report(&[
        ("66a3beb6a1da", "merged"),
        ("open", "open"),
        ("closed", "closed"),
        ("merge_not_observed", "merge_not_observed"),
        ("two", "open"),
        ("good", "merged"),
    ]);
    assert_eq!(
        close_rows(&p, &ids, &evidence, at()).unwrap_err(),
        refusal(
            "shipcraft report does not show the last lock as merged for: missing (missing: no line), open (open: open), closed (closed: closed), merge_not_observed (merge_not_observed: merge_not_observed), two (two: open)",
            &format!("wait for the merge, or, if this machine did not see it, {PR}")
        )
    );
}
#[test]
fn no_report_refuses() {
    let p = project(vec![], &["901"]);
    for (e, why, next) in [
        (
            Ok(None),
            "the project has no .shipcraft.toml, so there is no shipcraft report",
            PR.to_owned(),
        ),
        (
            Err(ToolError::Missing {
                program: "shipcraft".into(),
            }),
            "shipcraft is not installed or not on PATH",
            format!("fix what the Why line says, or {PR}"),
        ),
        (
            Err(ToolError::Failed {
                what: "shipcraft report".into(),
                detail: "boom".into(),
            }),
            "shipcraft report failed: boom",
            format!("fix what the Why line says, or {PR}"),
        ),
    ] {
        assert_eq!(
            close_rows(&p, &["901"], &CloseEvidence::Report(e), at()).unwrap_err(),
            refusal(why, &next)
        );
    }
    let r = Refusal::new("shipcraft", "no report", "run log missing", "fix the log");
    assert_eq!(
        close_rows(
            &p,
            &["901"],
            &CloseEvidence::Report(Err(ToolError::Refused(r.clone()))),
            at()
        )
        .unwrap_err(),
        r
    );
}
