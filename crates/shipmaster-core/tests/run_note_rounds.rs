//! Item 150: a person's note buys one fix; its failure costs no automatic round.
#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");
include!("fixtures/repair_resume_support.rs");

const CAPS: Caps = Caps { ci: 2, review: 2 };
const REASONS: [FixReason; 2] = [FixReason::Ci, FixReason::Review];
const P0: &str = "1111111111111111111111111111111111111111";
const P1: &str = "2222222222222222222222222222222222222222";

// Keep running the other rows after an assertion fails. The final panic names every row.
#[derive(Default)]
struct Cases(Vec<String>);
impl Cases {
    fn row(&mut self, label: impl std::fmt::Debug, test: impl FnOnce()) {
        if let Err(error) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(test)) {
            let detail = error
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| error.downcast_ref::<&str>().copied())
                .unwrap_or("panic");
            self.0.push(format!("{label:?}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "{}", self.0.join("\n"));
    }
}
struct Answers(Vec<PendingAnswer>);
impl PendingAnswerStore for Answers {
    fn answers(&self) -> Result<Vec<PendingAnswer>, ToolError> {
        Ok(self.0.clone())
    }
    fn append(&self, _: &PendingAnswer) -> Result<(), ToolError> {
        panic!("read only")
    }
}
#[derive(Clone, Copy, Debug)]
enum Delivery {
    Note,
    Plain,
    Absent,
}
fn answer_for(id: &str, rows: &[JournalRow], note: bool) -> PendingAnswer {
    let row = rows.last().map(|row| match row {
        JournalRow::Start(s) => s.at(),
        JournalRow::End(e) => e.at(),
        _ => panic!("session row expected"),
    });
    let a = PendingAnswer::new(
        &format!("p1/{id}/refused/fix-1"),
        row,
        PendingChoice::Retry,
        t(0),
    );
    if note {
        a.with_note(PendingNote::new("author: keep key=value\nnext line").unwrap())
    } else {
        a
    }
}
fn add_fix(
    rows: &mut Vec<JournalRow>,
    reason: FixReason,
    head: &str,
    result: AttemptResult,
    commit: Option<&str>,
    noted: bool,
) {
    let id = rows[0].key().item().to_owned();
    let n = rows
        .iter()
        .filter(|r| matches!(r, JournalRow::Start(s) if s.key().phase() == Phase::Fix))
        .count() as u32
        + 1;
    let mut start = AttemptStart::new(
        AttemptKey::new(&id, Phase::Fix, n),
        &claude(),
        t(u64::from(n) * 2),
        "none",
    )
    .with_fix(reason, sha(head));
    if id == "002" {
        start = start.with_lock(LOCK);
    }
    if noted {
        start = start.with_answer(AnswerRef::new(
            t(90 + u64::from(n)),
            PendingChoice::Retry,
            true,
        ));
    }
    rows.extend([
        JournalRow::Start(start),
        fix_end(&id, n, u64::from(n) * 2 + 1, result, commit, None),
    ]);
}
fn prior_fix(reason: FixReason, mechanical: bool) -> Vec<JournalRow> {
    let mut rows = baseline_rows(if mechanical { "901" } else { "002" });
    add_fix(&mut rows, reason, H, AttemptResult::Ok, Some(F1), false);
    rows
}
fn failure(reason: FixReason) -> Vec<CommitStatus> {
    if reason == FixReason::Ci {
        ci()
    } else {
        review()
    }
}
fn low(reason: FixReason) -> Caps {
    if reason == FixReason::Ci {
        Caps { ci: 1, review: 2 }
    } else {
        Caps { ci: 2, review: 1 }
    }
}
fn limit(caps: Caps, reason: FixReason) -> u8 {
    if reason == FixReason::Ci {
        caps.ci
    } else {
        caps.review
    }
}

#[derive(Default)]
struct Notices(RefCell<Vec<Notice>>);
impl Notifier for Notices {
    fn notify(&self, n: &Notice) -> Result<(), ToolError> {
        self.0.borrow_mut().push(n.clone());
        Ok(())
    }
}
struct Github;
impl CiConfig for Github {
    fn ci_mode(&self, base: &str) -> Result<CiMode, ToolError> {
        assert_eq!(base, "main");
        Ok(CiMode::Recheck(vec!["suite".into()]))
    }
}
impl GithubChecks for Github {
    fn check_runs(&self, head: &Sha, name: &str) -> Result<Vec<CheckRun>, ToolError> {
        assert_eq!(name, "suite");
        Ok(vec![CheckRun::new(
            "suite",
            if *head == sha(F1) {
                StatusState::Failure
            } else {
                StatusState::Success
            },
            Some(4242),
            "https://github.com/o/r/actions/runs/4242/job/301",
        )])
    }
    fn failed_log(&self, run: u64, root: &Path, leaf: &str) -> Result<(), ToolError> {
        assert_eq!(run, 4242);
        assert_eq!(root, Path::new(GIT_DIR));
        assert_eq!(leaf, "orq/github-ci-4242.log");
        Ok(())
    }
}
struct Plan {
    rows: Vec<JournalRow>,
    live: &'static str,
    // Each head is judged once; each successful session moves to the next head.
    statuses: Vec<Vec<CommitStatus>>,
    heads: Vec<&'static str>,
    delivery: Delivery,
    caps: Caps,
    mechanical: bool,
    packs: bool,
    uncommitted: bool,
    github: bool,
    no_brief: bool,
    answer: Option<PendingAnswer>,
}
impl Plan {
    fn new(rows: Vec<JournalRow>, live: &'static str, reason: FixReason) -> Self {
        let next = if live == H { F1 } else { F2 };
        Self {
            rows,
            live,
            statuses: vec![failure(reason), good()],
            heads: vec![next],
            delivery: Delivery::Note,
            caps: CAPS,
            mechanical: false,
            packs: false,
            uncommitted: false,
            github: false,
            no_brief: false,
            answer: None,
        }
    }
    fn run(self) -> Seen {
        let mut f = resumed_pr(self.mechanical);
        let b = f.branch();
        f.branches = queue(vec![b; 8]);
        f.dirty = queue(if self.uncommitted {
            vec![vec![], paths(&[FIX_PATH]), vec![]]
        } else {
            vec![vec![]; 8]
        });
        let mut heads = vec![Ok(self.live.into())];
        for &head in &self.heads {
            if self.uncommitted {
                heads.push(Ok(self.live.into()));
            }
            heads.push(Ok(head.into()));
            heads.push(Ok(head.into()));
        }
        heads.extend(vec![
            Ok(self
                .heads
                .last()
                .copied()
                .unwrap_or(self.live)
                .into());
            4
        ]);
        f.heads = queue(heads);
        f.sessions = queue(vec![Ok(session()); 8]);
        f.commits = queue(vec![Ok(()); 8]);
        f.lookup = queue(
            std::iter::once(self.live)
                .chain(self.heads.iter().copied())
                .map(|h| Ok(Some(pr(PrState::Open, h, None))))
                .collect(),
        );
        let comments = self
            .statuses
            .iter()
            .zip(std::iter::once(self.live).chain(self.heads.iter().copied()))
            .filter(|(statuses, _)| {
                statuses
                    .iter()
                    .any(|s| s.context() == "shipcraft/review" && s.state() == StatusState::Failure)
            })
            .map(|(_, head)| Ok(Some(comment().replace(H, head))))
            .collect::<Vec<_>>();
        f.statuses = queue(self.statuses.into_iter().map(Ok).collect());
        let last = self.heads.last().copied().unwrap_or(self.live);
        f.views = queue(vec![Ok(pr(PrState::Merged, last, Some(M)))]);
        if self.no_brief {
            f.green_brief = queue(vec![None; 8]);
        }
        let a = self.answer.unwrap_or_else(|| {
            answer_for(
                f.spec.id(),
                &self.rows,
                matches!(self.delivery, Delivery::Note),
            )
        });
        let answers = Answers(vec![a.clone()]);
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, self.rows.clone());
        let x = FixFake::new(&f);
        *x.records.borrow_mut() = vec![Ok(Some(record())); 8].into();
        *x.reviews.borrow_mut() = comments.into();
        *x.ranges.borrow_mut() = vec![Ok(paths(&[FIX_PATH])); 8].into();
        let run = RunPorts::new(&f, &f, &f, &f, &f, &f, &f);
        let green = GreenPorts::new(&run, &f);
        let pr_ports = PrPorts::new(&green, &f, &f, &f);
        let journal = JournalPorts::new(&pr_ports, &j, &j, &j, &j);
        let probe = Probe {
            f: &f,
            result: Ok(None),
        };
        let resume = ResumePorts::new(&journal, &probe);
        let shipcraft = ShipcraftFixFake(&x);
        let notes = NotesFake(&x);
        let range = RangeFake(&x);
        let notices = Notices::default();
        let mut ports = FixPorts::new(&resume, &shipcraft, &notes, &range)
            .with_caps(self.caps)
            .with_notifier(&notices);
        if !matches!(self.delivery, Delivery::Absent) {
            ports = ports.with_answers(&answers, "p1");
        }
        if self.packs {
            ports = ports.with_packs(&Packs, &Packs);
        }
        if self.github {
            ports = ports.with_github_ci(&Github, &Github);
        }
        let mut lines = vec![];
        let result = run_with_fixes(
            "/work/project",
            f.spec.id(),
            "main",
            Duration::from_secs(3),
            Duration::from_secs(30),
            &ports,
            &mut |s| {
                f.call(s);
                lines.push(s.into());
            },
        );
        let appended = j.rows.borrow().clone();
        let requests = f.requests.borrow().clone();
        let notice_names = notices
            .0
            .borrow()
            .iter()
            .map(|n| n.kind().name().to_owned())
            .collect();
        let mut all_rows = self.rows;
        all_rows.extend(appended.clone());
        Seen {
            result,
            lines,
            appended,
            all_rows,
            requests,
            calls: f.calls(),
            notice_names,
            answer: a,
        }
    }
}
struct Seen {
    result: Result<ItemRun, Refusal>,
    lines: Vec<String>,
    appended: Vec<JournalRow>,
    all_rows: Vec<JournalRow>,
    requests: Vec<SessionRequest>,
    calls: Vec<String>,
    notice_names: Vec<String>,
    answer: PendingAnswer,
}
impl Seen {
    fn merged(&self, head: &str) {
        let run = self.result.as_ref().unwrap();
        assert_eq!(run.head(), sha(head));
        assert_eq!(run.merge_commit(), sha(M));
        assert!(self.calls.contains(&format!("statuses:{head}")));
    }
    fn no_session(&self) {
        assert!(self.requests.is_empty());
        assert!(self.appended.is_empty());
    }
    fn session(
        &self,
        index: usize,
        reason: FixReason,
        round: u8,
        cap: u8,
        head: &str,
        noted: bool,
    ) {
        let req = self
            .requests
            .get(index)
            .unwrap_or_else(|| panic!("expected fix session {index}, got {:?}", self.result));
        assert_eq!(req.phase(), Phase::Fix);
        let number = if reason == FixReason::Change {
            format!("change round {round}")
        } else {
            format!("{} round {round} of {cap}", reason.name())
        };
        assert!(req.prompt().contains(&number), "{}", req.prompt());
        assert!(
            self.lines.contains(&format!(
                "shipmaster: fix started: claude ({number}) at {head}"
            )),
            "{:?}",
            self.lines
        );
        if reason != FixReason::Change {
            let prefix = if reason == FixReason::Ci {
                "ci failed"
            } else {
                "review requested changes"
            };
            assert!(
                self.lines.iter().any(|s| s
                    .starts_with(&format!("shipmaster: {prefix} at {head}: "))
                    && s.ends_with(&format!("(round {round} of {cap})"))),
                "{:?}",
                self.lines
            );
        } else {
            assert!(
                !self
                    .lines
                    .iter()
                    .any(|s| s.starts_with("shipmaster: ci failed")
                        || s.starts_with("shipmaster: review requested changes"))
            );
        }
        let starts: Vec<_> = self
            .appended
            .iter()
            .filter_map(|r| match r {
                JournalRow::Start(s) if s.key().phase() == Phase::Fix => Some(s),
                _ => None,
            })
            .collect();
        assert_eq!(starts[index].fix(), Some((reason, sha(head))));
        if noted {
            let note = self.answer.note().unwrap();
            assert_eq!(req.input(), Some(note.block().as_str()));
            assert_eq!(
                starts[index].answer(),
                Some(AnswerRef::new(self.answer.at(), PendingChoice::Retry, true))
            );
            assert!(!req.prompt().contains(note.text()));
            let start = self
                .lines
                .iter()
                .position(|s| s == &format!("shipmaster: fix started: claude ({number}) at {head}"))
                .unwrap();
            let delivered = self
                .lines
                .iter()
                .position(|s| s.contains("the answer retry goes to this fix session"))
                .unwrap();
            assert!(start < delivered);
        } else {
            assert_eq!(req.input(), None);
            assert_eq!(starts[index].answer(), None);
        }
    }
    fn cap(&self, reason: FixReason, n: u8, head: &str, replay: Option<u8>) {
        let r = self.result.as_ref().unwrap_err();
        let (label, count) = if reason == FixReason::Ci {
            (
                "CI",
                format!(
                    "{n} {} in a row",
                    if n == 1 { "failure" } else { "failures" }
                ),
            )
        } else {
            (
                "review",
                format!(
                    "{n} {} with Blocking findings",
                    if n == 1 { "review" } else { "reviews" }
                ),
            )
        };
        assert_eq!(
            r.what(),
            format!(
                "item {} reached its {label} round cap on PR #13 ({count})",
                self.answer.id().split('/').nth(1).unwrap()
            )
        );
        if let Some(cap) = replay {
            assert_eq!(
                r.why(),
                format!(
                    "the journal's fix rows already count {n} for {label} and this run's {label} cap is {cap}, so shipmaster read no status at {head} and starts no fix session; the item waits for a person"
                )
            );
            assert!(!self.calls.iter().any(|s| s.starts_with("statuses:")));
        } else {
            let context = if reason == FixReason::Ci {
                "ci"
            } else {
                "review"
            };
            let desc = if reason == FixReason::Ci {
                CI_DESC
            } else {
                REVIEW_DESC
            };
            assert_eq!(
                r.why(),
                format!(
                    "shipcraft/{context} is failure at {head}: {desc}; shipmaster starts no fix session past the cap, and the item waits for a person"
                )
            );
        }
    }
    fn same_head(&self, n: u32, result: AttemptResult, head: &str) {
        assert_eq!(
            self.result.as_ref().unwrap_err().what(),
            format!(
                "fix attempt {n} of item 002 already ended {} at {head}",
                result.name()
            )
        );
    }
}

#[test]
fn a_note_starts_a_fix_where_one_already_stopped() {
    let mut cases = Cases::default();
    for reason in REASONS {
        for end in [AttemptResult::Refused, AttemptResult::Failed] {
            cases.row((reason, end), || {
                let mut rows = baseline_rows("002");
                add_fix(&mut rows, reason, H, end, None, false);
                let o = Plan::new(rows, H, reason).run();
                o.merged(F1);
                assert_eq!(o.requests.len(), 1);
                o.session(0, reason, 1, 2, H, true);
            });
        }
    }
    cases.finish();
}
#[test]
fn a_plain_retry_there_is_refused() {
    let mut cases = Cases::default();
    for reason in REASONS {
        for end in [AttemptResult::Refused, AttemptResult::Failed] {
            for delivery in [Delivery::Plain, Delivery::Absent] {
                cases.row((reason, end, delivery), || {
                    let mut rows = baseline_rows("002");
                    add_fix(&mut rows, reason, H, end, None, false);
                    let mut p = Plan::new(rows, H, reason);
                    p.delivery = delivery;
                    let o = p.run();
                    o.same_head(1, end, H);
                    o.no_session();
                });
            }
        }
    }
    cases.finish();
}
#[test]
fn a_note_passes_the_ci_cap_once() {
    let mut cases = Cases::default();
    for mode in ["failure", "error", "github", "mechanical"] {
        cases.row(mode, || {
            let mechanical = mode == "mechanical";
            let mut p = Plan::new(prior_fix(FixReason::Ci, mechanical), F1, FixReason::Ci);
            p.mechanical = mechanical;
            p.github = mode == "github";
            if mode == "error" {
                p.statuses[0] = vec![CommitStatus::new(
                    "shipcraft/ci",
                    StatusState::Error,
                    CI_DESC,
                )];
            }
            if p.github {
                p.statuses[0] = good();
            }
            let o = p.run();
            o.merged(F2);
            assert_eq!(o.requests.len(), 1);
            o.session(0, FixReason::Ci, 2, 2, F1, true);
            let desc = if mode == "github" {
                "GitHub check suite failed"
            } else {
                CI_DESC
            };
            assert!(
                o.lines.contains(&format!(
                    "shipmaster: ci failed at {F1}: {desc} (round 2 of 2)"
                )),
                "{:?}",
                o.lines
            );
            assert!(o.lines.contains(&"shipmaster: fix ended: exit 0".into()));
            assert!(
                o.lines
                    .contains(&format!("shipmaster: fix committed at {F2}"))
            );
            assert_eq!(o.notice_names, ["merge-wait"]);
        });
    }
    cases.finish();
}
#[test]
fn a_note_passes_the_review_cap_once() {
    let mut cases = Cases::default();
    for packs in [false, true] {
        for uncommitted in [false, true] {
            cases.row((packs, uncommitted), || {
                let mut p = Plan::new(prior_fix(FixReason::Review, false), F1, FixReason::Review);
                p.packs = packs;
                p.uncommitted = uncommitted;
                let o = p.run();
                o.merged(F2);
                assert_eq!(o.requests.len(), 1);
                o.session(0, FixReason::Review, 2, 2, F1, true);
                if packs {
                    let spec = resumed_pr(false).spec;
                    let evidence = FixEvidence::review(sha(F1), &review()[1], U, &comment().replace(H, F1));
                    let pack = Pack::new(PackKind::Fix, &spec, spec.path().unwrap())
                        .with_rules("# rules\nbe plain\n").with_blueprint("version = 1\n")
                        .with_env_names(&[]).with_brief(GREEN_BRIEF).with_fix(&evidence, 2, 2);
                    assert_eq!(o.requests[0].prompt(), pack.text());
                    assert!(o.appended.iter().any(|r| matches!(r, JournalRow::Start(s) if s.pack() == pack.version().to_string())));
                }
                assert!(o.lines.contains(&format!(
                    "shipmaster: review requested changes at {F1}: {REVIEW_DESC} (round 2 of 2)"
                )));
                assert_eq!(
                    o.calls
                        .iter()
                        .filter(|s| s.starts_with("commit:"))
                        .cloned()
                        .collect::<Vec<_>>(),
                    if uncommitted {
                        vec!["commit:fix: review round 2 for item 002"]
                    } else {
                        vec![]
                    }
                );
                assert_eq!(o.notice_names, ["merge-wait"]);
            });
        }
    }
    cases.finish();
}

#[test]
fn a_note_passes_a_cap_the_journal_alone_reached() {
    let mut cases = Cases::default();
    for reason in REASONS {
        for status in [
            Some(reason),
            Some(if reason == FixReason::Ci {
                FixReason::Review
            } else {
                FixReason::Ci
            }),
            None,
        ] {
            for delivery in [Delivery::Note, Delivery::Plain, Delivery::Absent] {
                cases.row((reason, status, delivery), || {
                    let mut p = Plan::new(prior_fix(reason, false), F1, status.unwrap_or(reason));
                    p.caps = low(reason);
                    p.delivery = delivery;
                    if status.is_none() {
                        p.statuses = vec![good()];
                        p.heads.clear();
                    }
                    let o = p.run();
                    if matches!(delivery, Delivery::Note) {
                        o.merged(if status.is_some() { F2 } else { F1 });
                        if let Some(failed) = status {
                            o.session(
                                0,
                                failed,
                                if failed == reason { 2 } else { 1 },
                                limit(low(reason), failed),
                                F1,
                                true,
                            );
                            assert_eq!(o.requests.len(), 1);
                        } else {
                            o.session(0, FixReason::Change, 1, 0, F1, true);
                            assert_eq!(o.requests.len(), 1);
                            assert_eq!(o.appended.len(), 2);
                        }
                    } else {
                        o.cap(reason, 1, F1, Some(1));
                        o.no_session();
                    }
                });
            }
        }
        cases.row((reason, "L5"), || {
            let mut rows = prior_fix(reason, false);
            add_fix(&mut rows, reason, F1, AttemptResult::Ok, Some(F2), true);
            let mut p = Plan::new(rows, F2, reason);
            p.caps = low(reason);
            p.delivery = Delivery::Absent;
            p.statuses = vec![good()];
            p.heads.clear();
            let o = p.run();
            o.cap(reason, 1, F2, Some(1));
            o.no_session();
        });
    }
    for delivery in [Delivery::Note, Delivery::Plain] {
        cases.row(("CI reset after earlier peak", delivery), || {
            let mut rows = baseline_rows("002");
            add_fix(
                &mut rows,
                FixReason::Ci,
                P0,
                AttemptResult::Ok,
                Some(P1),
                false,
            );
            add_fix(
                &mut rows,
                FixReason::Ci,
                P1,
                AttemptResult::Ok,
                Some(H),
                false,
            );
            add_fix(
                &mut rows,
                FixReason::Review,
                H,
                AttemptResult::Ok,
                Some(F1),
                false,
            );
            let mut p = Plan::new(rows, F1, FixReason::Ci);
            p.caps = Caps { ci: 2, review: 3 };
            p.delivery = delivery;
            let o = p.run();
            if matches!(delivery, Delivery::Note) {
                o.merged(F2);
                o.session(0, FixReason::Ci, 1, 2, F1, true);
            } else {
                o.cap(FixReason::Ci, 2, F1, Some(2));
                o.no_session();
            }
        });
    }
    for earlier_head in [H, P0] {
        cases.row(
            (
                "noted review resets CI without erasing its peak",
                earlier_head,
            ),
            || {
                let mut rows = baseline_rows("002");
                add_fix(
                    &mut rows,
                    FixReason::Ci,
                    earlier_head,
                    if earlier_head == H {
                        AttemptResult::Refused
                    } else {
                        AttemptResult::Ok
                    },
                    (earlier_head != H).then_some(H),
                    false,
                );
                add_fix(
                    &mut rows,
                    FixReason::Review,
                    H,
                    AttemptResult::Ok,
                    Some(F1),
                    true,
                );
                let mut p = Plan::new(rows, F1, FixReason::Ci);
                p.caps = low(FixReason::Ci);
                p.delivery = Delivery::Absent;
                p.statuses = vec![good()];
                p.heads.clear();
                let o = p.run();
                if earlier_head == H {
                    o.merged(F1);
                } else {
                    o.cap(FixReason::Ci, 1, F1, Some(1));
                }
                o.no_session();
            },
        );
    }
    cases.finish();
}
#[test]
fn the_failure_after_the_notes_fix_is_judged_as_today() {
    let mut cases = Cases::default();
    for reason in REASONS {
        for mode in ["prior", "lowered", "none", "refused"] {
            cases.row((reason, mode), || {
                let mut rows = baseline_rows("002");
                let live = if ["prior", "lowered"].contains(&mode) {
                    rows = prior_fix(reason, false);
                    F1
                } else {
                    H
                };
                if mode == "refused" {
                    add_fix(&mut rows, reason, H, AttemptResult::Refused, None, false);
                }
                let next = if live == H { F1 } else { F2 };
                let mut p = Plan::new(rows, live, reason);
                if mode == "lowered" {
                    p.caps = low(reason);
                }
                p.statuses = vec![failure(reason), failure(reason)];
                if mode == "none" {
                    p.statuses.push(good());
                    p.heads.push(F2);
                }
                let o = p.run();
                o.session(
                    0,
                    reason,
                    if live == F1 { 2 } else { 1 },
                    if mode == "lowered" { 1 } else { 2 },
                    live,
                    true,
                );
                if mode == "none" {
                    o.merged(F2);
                    assert_eq!(o.requests.len(), 2);
                    o.session(1, reason, 1, 2, F1, false);
                } else {
                    o.cap(reason, 2, next, None);
                    assert_eq!(o.requests.len(), 1);
                }
            });
        }
    }
    cases.finish();
}
#[test]
fn a_note_passes_one_stop_only() {
    let mut rows = baseline_rows("002");
    add_fix(
        &mut rows,
        FixReason::Review,
        P0,
        AttemptResult::Ok,
        Some(H),
        false,
    );
    add_fix(
        &mut rows,
        FixReason::Ci,
        H,
        AttemptResult::Ok,
        Some(F1),
        false,
    );
    let mut p = Plan::new(rows, F1, FixReason::Ci);
    p.statuses[1] = review();
    let o = p.run();
    o.session(0, FixReason::Ci, 2, 2, F1, true);
    assert_eq!(o.requests.len(), 1);
    o.cap(FixReason::Review, 2, F2, None);
    assert_eq!(o.notice_names, ["review-cap"]);
}
#[test]
fn a_later_run_does_not_count_the_notes_round() {
    let mut cases = Cases::default();
    for reason in REASONS {
        for mechanical in [false, true] {
            for delivery in [Delivery::Plain, Delivery::Absent] {
                for green in [false, true] {
                    cases.row((reason, mechanical, delivery, green), || {
                        let mut rows = prior_fix(reason, mechanical);
                        add_fix(&mut rows, reason, F1, AttemptResult::Ok, Some(F2), true);
                        let mut p = Plan::new(rows, F2, reason);
                        p.mechanical = mechanical;
                        p.delivery = delivery;
                        if green {
                            p.statuses = vec![good()];
                            p.heads.clear();
                        }
                        let o = p.run();
                        if green {
                            o.merged(F2);
                        } else {
                            o.cap(reason, 2, F2, None);
                        }
                        o.no_session();
                    });
                }
            }
        }
    }
    cases.finish();
}
#[test]
fn both_runs_count_the_same() {
    use FixReason::{Ci, Review};
    // (earlier row: reason, head, end, noted; live fix; next failure; expected number)
    let table = [
        (None, Ci, Ci, 1),
        (None, Review, Review, 1),
        (Some((Ci, H, AttemptResult::Refused, false)), Ci, Ci, 2),
        (
            Some((Review, H, AttemptResult::Refused, false)),
            Review,
            Review,
            2,
        ),
        (Some((Ci, H, AttemptResult::Refused, false)), Review, Ci, 1),
        (
            Some((Ci, H, AttemptResult::Refused, false)),
            Review,
            Review,
            1,
        ),
        (
            Some((Review, H, AttemptResult::Refused, false)),
            Ci,
            Review,
            2,
        ),
        (Some((Review, H, AttemptResult::Refused, false)), Ci, Ci, 1),
        (Some((Ci, P0, AttemptResult::Ok, false)), Ci, Ci, 2),
        (Some((Ci, P0, AttemptResult::Ok, false)), Review, Ci, 1),
        (Some((Review, P0, AttemptResult::Ok, false)), Ci, Review, 2),
        (
            Some((Review, P0, AttemptResult::Ok, false)),
            Review,
            Review,
            2,
        ),
        (
            Some((Review, H, AttemptResult::Interrupted, true)),
            Ci,
            Ci,
            2,
        ),
        (
            Some((Review, H, AttemptResult::Interrupted, true)),
            Ci,
            Ci,
            3,
        ),
    ];
    let mut cases = Cases::default();
    for (index, (before, reason, next, number)) in table.into_iter().enumerate() {
        cases.row(index + 1, || {
            let mut rows = baseline_rows("002");
            if index == 13 {
                add_fix(&mut rows, Ci, P0, AttemptResult::Ok, Some(H), false);
            }
            if let Some((r, h, end, note)) = before {
                add_fix(
                    &mut rows,
                    r,
                    h,
                    end,
                    (end == AttemptResult::Ok).then_some(H),
                    note,
                );
            }
            let noted = index < 12;
            let mut p = Plan::new(rows.clone(), H, reason);
            p.caps = Caps { ci: 5, review: 5 };
            p.statuses = vec![failure(reason), failure(next), good()];
            p.heads = vec![F1, F2];
            if !noted {
                p.delivery = Delivery::Absent;
            }
            let live = p.run();
            // Build the second run's journal independently: include only the first fix.
            add_fix(&mut rows, reason, H, AttemptResult::Ok, Some(F1), noted);
            let mut q = Plan::new(rows, F1, next);
            q.caps = Caps { ci: 5, review: 5 };
            q.delivery = Delivery::Absent;
            let later = q.run();
            live.merged(F2);
            later.merged(F2);
            let first_number = if [8, 11, 13].contains(&index) { 2 } else { 1 };
            live.session(0, reason, first_number, 5, H, noted);
            live.session(1, next, number, 5, F1, false);
            later.session(0, next, number, 5, F1, false);
            assert_eq!(live.requests.len(), 2);
            assert_eq!(later.requests.len(), 1);
        });
    }
    cases.finish();
}
#[test]
fn each_note_gives_one_session() {
    let mut cases = Cases::default();
    for reason in REASONS {
        for end in [
            AttemptResult::Refused,
            AttemptResult::Failed,
            AttemptResult::Ok,
        ] {
            for at_cap in [false, true] {
                for delivery in [Delivery::Note, Delivery::Plain] {
                    if !at_cap && end == AttemptResult::Ok {
                        continue;
                    }
                    cases.row((reason, end, at_cap, delivery), || {
                        let mut rows = if at_cap {
                            prior_fix(reason, false)
                        } else {
                            baseline_rows("002")
                        };
                        let head = if at_cap { F1 } else { H };
                        add_fix(
                            &mut rows,
                            reason,
                            head,
                            end,
                            (end == AttemptResult::Ok).then_some(F2),
                            true,
                        );
                        let live = if end == AttemptResult::Ok { F2 } else { head };
                        let mut p = Plan::new(rows, live, reason);
                        p.delivery = delivery;
                        // There is a new commit after F2 in this row, distinct from every judged head.
                        if live == F2 {
                            p.heads = vec![N];
                        }
                        let o = p.run();
                        if matches!(delivery, Delivery::Note) {
                            o.merged(if live == H {
                                F1
                            } else if live == F1 {
                                F2
                            } else {
                                N
                            });
                            o.session(0, reason, if at_cap { 2 } else { 1 }, 2, live, true);
                            assert_eq!(o.requests.len(), 1);
                        } else {
                            if at_cap {
                                o.cap(reason, 2, live, None);
                            } else {
                                o.same_head(1, end, H);
                            }
                            o.no_session();
                        }
                    });
                }
            }
        }
    }
    cases.finish();
}
#[test]
fn without_a_note_the_cap_holds() {
    let mut cases = Cases::default();
    for reason in REASONS {
        for delivery in [Delivery::Plain, Delivery::Absent] {
            cases.row((reason, delivery), || {
                let mut p = Plan::new(prior_fix(reason, false), F1, reason);
                p.delivery = delivery;
                let o = p.run();
                o.cap(reason, 2, F1, None);
                o.no_session();
            });
        }
    }
    cases.finish();
}
#[test]
fn a_killed_session_past_the_cap_gets_its_note_again() {
    let mut cases = Cases::default();
    for reason in REASONS {
        for killed in [false, true] {
            cases.row((reason, killed, "redelivered"), || {
            let mut rows = prior_fix(reason, false);
            // The carried answer points to the row before the unfinished attempt.
            let a = answer_for("002", &rows, true);
            add_fix(&mut rows, reason, F1, AttemptResult::Interrupted, None, true);
            let i = rows.len() - 2;
            let JournalRow::Start(s) = &rows[i] else { unreachable!() };
            rows[i] = JournalRow::Start(s.clone().with_answer(AnswerRef::new(a.at(), a.choice(), true)));
            if killed { rows.pop(); }
            // Preserve the original answer's row reference in the store.
            let mut p = Plan::new(rows, F1, reason);
            p.answer = Some(a);
            p.delivery = Delivery::Note;
            let o = p.run(); o.merged(F2); o.session(0, reason, 2, 2, F1, true); assert_eq!(o.requests.len(), 1);
            assert_eq!(o.appended.iter().filter(|r| matches!(r, JournalRow::End(e) if e.result() == AttemptResult::Interrupted)).count(), usize::from(killed));
        });
            for delivery in [Delivery::Plain, Delivery::Absent] {
                cases.row((reason, killed, delivery), || {
                    let mut rows = baseline_rows("002");
                    add_fix(&mut rows, reason, H, AttemptResult::Refused, None, false);
                    add_fix(&mut rows, reason, H, AttemptResult::Interrupted, None, true);
                    if killed {
                        rows.pop();
                    }
                    let mut p = Plan::new(rows, H, reason);
                    p.delivery = delivery;
                    let o = p.run();
                    o.same_head(1, AttemptResult::Refused, H);
                    assert!(o.requests.is_empty());
                    assert_eq!(o.appended.len(), usize::from(killed));
                });
            }
        }
    }
    cases.finish();
}
#[test]
fn another_session_took_the_note() {
    let f = resumed_green();
    *f.statuses.borrow_mut() = vec![Ok(ci())].into();
    let rows = vec![
        s("002", Phase::Red, 1, &codex(), 0),
        red_end(&session(), true),
    ];
    let a = answer_for("002", &rows, true);
    let answers = Answers(vec![a.clone()]);
    let mut j = JournalFake::new(&f);
    set_rows(&mut j, rows);
    let x = FixFake::new(&f);
    let run = RunPorts::new(&f, &f, &f, &f, &f, &f, &f);
    let green = GreenPorts::new(&run, &f);
    let pr_ports = PrPorts::new(&green, &f, &f, &f);
    let journal = JournalPorts::new(&pr_ports, &j, &j, &j, &j);
    let probe = Probe {
        f: &f,
        result: Ok(None),
    };
    let resume = ResumePorts::new(&journal, &probe);
    let shipcraft = ShipcraftFixFake(&x);
    let notes = NotesFake(&x);
    let range = RangeFake(&x);
    let ports = FixPorts::new(&resume, &shipcraft, &notes, &range)
        .with_caps(low(FixReason::Ci))
        .with_answers(&answers, "p1");
    let result = run_with_fixes(
        "/work/project",
        "002",
        "main",
        Duration::from_secs(3),
        Duration::from_secs(30),
        &ports,
        &mut |_| {},
    );
    assert_eq!(
        result.unwrap_err().what(),
        "item 002 reached its CI round cap on PR #13 (1 failure in a row)"
    );
    assert_eq!(f.requests.borrow().len(), 1);
    assert_eq!(f.requests.borrow()[0].phase(), Phase::Green);
    assert_eq!(
        f.requests.borrow()[0].input(),
        Some(a.note().unwrap().block().as_str())
    );
    assert!(j.rows.borrow().iter().any(|r| matches!(r, JournalRow::Start(s) if s.key().phase() == Phase::Green && s.answer() == Some(AnswerRef::new(a.at(), a.choice(), true)))));
    assert!(
        j.rows
            .borrow()
            .iter()
            .all(|r| r.key().phase() != Phase::Fix)
    );
}
#[test]
fn a_stop_before_the_session_keeps_the_note() {
    let mut observations = vec![];
    for no_brief in [true, false] {
        let mut p = Plan::new(prior_fix(FixReason::Review, false), F1, FixReason::Review);
        p.no_brief = no_brief;
        observations.push(p.run());
    }
    let stopped = &observations[0];
    assert_eq!(
        stopped.result.as_ref().unwrap_err().what(),
        "no GREEN brief for the fix session"
    );
    stopped.no_session();
    assert!(stopped.notice_names.is_empty());
    let resumed = &observations[1];
    resumed.merged(F2);
    resumed.session(0, FixReason::Review, 2, 2, F1, true);
    assert_eq!(resumed.requests.len(), 1);
    assert_eq!(stopped.answer, resumed.answer);
}
