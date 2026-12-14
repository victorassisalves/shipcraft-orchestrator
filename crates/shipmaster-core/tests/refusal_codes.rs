//! Item 082: stable refusal metadata and unchanged human text.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use std::collections::BTreeMap;
fn args(r: &Refusal) -> BTreeMap<&str, &str> {
    r.args().iter().map(|(k, v)| (*k, v.as_str())).collect()
}
use AttemptResult::{Failed, Interrupted, Ok as Passed};
use FixReason::{Ci, Review};
use Phase::{Fix, Green, Red};
use shipmaster_core::*;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const F: &str = "cccccccccccccccccccccccccccccccccccccccc";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn t(s: &str) -> Timestamp {
    Timestamp::parse(&format!("2026-12-06T{s}Z")).unwrap()
}
fn role(codex: bool) -> Role {
    Role {
        agent: if codex { "codex" } else { "claude" }.into(),
        model: codex.then(|| "gpt-6.1-sol".into()),
        effort: codex.then(|| "medium".into()),
    }
}
fn s(item: &str, phase: Phase, n: u32, at: &str) -> AttemptStart {
    AttemptStart::new(
        AttemptKey::new(item, phase, n),
        &role(phase == Red),
        t(at),
        "none",
    )
}
fn en(item: &str, phase: Phase, n: u32, at: &str, result: AttemptResult) -> AttemptEnd {
    AttemptEnd::new(AttemptKey::new(item, phase, n), t(at), result)
}
fn session(end: AttemptEnd, tokens: Tokens, cost: Option<f64>) -> AttemptEnd {
    let mut se = SessionEnd::new(Some(0), false).with_tokens(tokens);
    if let Some(cost) = cost {
        se = se.with_cost_usd(cost);
    }
    end.with_session(&se)
}
fn e() -> JournalRead {
    use JournalRow::{End as E, Start as S};
    JournalRead::new(
        "/j/orq/journal.jsonl",
        vec![
            S(s("901", Red, 1, "10:00:00.000")),
            E(en("901", Red, 1, "10:00:59.999", Interrupted)),
            S(s("902", Green, 1, "10:01:00.000")),
            S(s("901", Red, 2, "10:05:00.000")),
            E(session(
                en("902", Green, 1, "10:03:20.000", Passed),
                Tokens::new(4, 400, 40, 40, 4),
                Some(0.5),
            )),
            E(session(
                en("901", Red, 2, "10:06:00.000", Passed),
                Tokens::new(100, 40, 0, 10, 2),
                None,
            )
            .with_red_commit(sha(R))
            .with_lock(L)),
            S(AttemptStart::new(
                AttemptKey::new("901", Green, 1),
                &role(false),
                t("10:06:00.010"),
                "c760600c8920",
            )
            .with_red_commit(sha(R))
            .with_lock(L)
            .with_guides(&[("AGENTS.md", "b063d404f141")])),
            E(session(
                en("901", Green, 1, "10:05:00.000", Passed),
                Tokens::new(5, 1000, 200, 50, 7),
                Some(0.25),
            )),
            S(s("901", Fix, 1, "10:10:00.000")
                .with_lock(L)
                .with_fix(Ci, sha(H))),
            E(session(
                en("901", Fix, 1, "10:12:30.500", Failed),
                Tokens::new(3, 300, 30, 20, 4),
                Some(0.2),
            )),
            S(s("901", Fix, 2, "10:20:00.000")
                .with_lock(L)
                .with_fix(Ci, sha(H))),
            E(session(
                en("901", Fix, 2, "10:21:00.000", Passed),
                Tokens::new(2, 200, 20, 10, 1),
                Some(0.1),
            )
            .with_fix_commit(sha(F))),
            S(s("901", Fix, 3, "10:30:00.000")
                .with_lock(L)
                .with_fix(Review, sha(F))),
            E(session(
                en("901", Green, 2, "10:40:00.000", Passed),
                Tokens::new(1, 10, 1, 1, 0),
                None,
            )),
            E(session(
                en("901", Red, 2, "10:07:00.000", Failed),
                Tokens::new(9, 9, 9, 9, 9),
                Some(9.0),
            )),
        ],
        vec![4, 9],
    )
}
type Calls = Rc<RefCell<Vec<String>>>;
struct Dirs {
    calls: Calls,
    error: Option<ToolError>,
}
impl VcsDirs for Dirs {
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        self.calls.borrow_mut().push("common_dir".into());
        match &self.error {
            Some(e) => Err(e.clone()),
            None => Ok("/w/.git".into()),
        }
    }
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        self.calls.borrow_mut().push("git_dir".into());
        Ok("/w/.git".into())
    }
}
struct Reader {
    calls: Calls,
    result: Result<Option<JournalRead>, ToolError>,
}
impl JournalReader for Reader {
    fn read(&self, dir: &Path) -> Result<Option<JournalRead>, ToolError> {
        self.calls
            .borrow_mut()
            .push(format!("read({})", dir.display()));
        self.result.clone()
    }
}
fn ports(
    error: Option<ToolError>,
    result: Result<Option<JournalRead>, ToolError>,
) -> (Dirs, Reader, Calls) {
    let calls = Rc::new(RefCell::new(vec![]));
    (
        Dirs {
            calls: calls.clone(),
            error,
        },
        Reader {
            calls: calls.clone(),
            result,
        },
        calls,
    )
}

#[test]
fn refusal_codes_and_document_names_are_frozen() {
    let codes = [
        (refusal_code::REFUSED, "refused"),
        (refusal_code::ARGUMENT_NOT_UTF8, "argument_not_utf8"),
        (refusal_code::QUEUE_FILE_MISSING, "queue_file_missing"),
        (refusal_code::QUEUE_FILE_UNREADABLE, "queue_file_unreadable"),
        (refusal_code::QUEUE_FILE_INVALID, "queue_file_invalid"),
        (
            refusal_code::QUEUE_FILE_INSIDE_PROJECT,
            "queue_file_inside_project",
        ),
        (refusal_code::GIT_MISSING, "git_missing"),
        (refusal_code::GIT_FAILED, "git_failed"),
        (refusal_code::JOURNAL_UNREADABLE, "journal_unreadable"),
        (refusal_code::JOURNAL_MISSING, "journal_missing"),
        (refusal_code::REPORT_ITEM_UNKNOWN, "report_item_unknown"),
        (
            refusal_code::ANSWER_IN_AGENT_SESSION,
            "answer_in_agent_session",
        ),
        (refusal_code::ANSWERS_UNUSABLE, "answers_unusable"),
        (refusal_code::ANSWER_ID_UNKNOWN, "answer_id_unknown"),
        (
            refusal_code::ANSWER_CHOICE_NOT_TAKEN,
            "answer_choice_not_taken",
        ),
        (refusal_code::USAGE, "usage"),
    ];
    let keys = [
        (refusal_arg::ARGUMENT, "argument"),
        (refusal_arg::FILE, "file"),
        (refusal_arg::JOURNAL, "journal"),
        (refusal_arg::ID, "id"),
        (refusal_arg::CHOICE, "choice"),
        (refusal_arg::ACTION, "action"),
        (refusal_arg::ITEM, "item"),
    ];
    for list in [codes.as_slice(), keys.as_slice()] {
        let mut seen = std::collections::BTreeSet::new();
        for (actual, expected) in list {
            assert_eq!(actual, expected);
            assert!(seen.insert(actual));
            assert!(actual.as_bytes()[0].is_ascii_lowercase());
            assert!(
                actual
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            );
        }
    }
    assert_eq!(
        (ERROR_SCHEMA, ERROR_VERSION),
        (concat!(json_name!(), "-error"), 1)
    );
    assert_eq!(
        (ANSWER_SCHEMA, ANSWER_VERSION),
        (concat!(json_name!(), "-answer"), 1)
    );
}
#[test]
fn a_refusal_has_the_generic_code_until_a_site_gives_one() {
    let bare = Refusal::new(me!(), "w", "y", "n");
    let tool = Refusal::verbatim("shipcraft refused: x\nWhy: y\nNext: n\n").unwrap();
    for r in [&bare, &tool] {
        assert_eq!(r.code(), "refused");
        assert!(r.args().is_empty());
    }
    let coded = bare.clone().with_code("queue_file_invalid");
    assert_eq!(coded.code(), "queue_file_invalid");
    assert_ne!(coded, bare);
    assert_eq!(
        (coded.by(), coded.what(), coded.text(), coded.to_string()),
        (bare.by(), bare.what(), bare.text(), bare.to_string())
    );
    let coded = coded.with_code("git_failed");
    assert_eq!(coded.code(), "git_failed");
    let named = coded
        .clone()
        .with_arg("file", "q.toml")
        .with_arg("id", "p1/9")
        .with_arg("file", "r.toml");
    assert_eq!(named.args().len(), 2);
    assert_eq!(
        args(&named),
        BTreeMap::from([("file", "r.toml"), ("id", "p1/9")])
    );
    assert_eq!(
        (
            named.code(),
            named.by(),
            named.what(),
            named.text(),
            named.to_string()
        ),
        (
            coded.code(),
            coded.by(),
            coded.what(),
            coded.text(),
            coded.to_string()
        )
    );
    assert_ne!(named, coded);
    let folded = named.with_arg("id", " p1/9\n\n retry\r hold ");
    assert_eq!(args(&folded)["id"], "p1/9 retry hold");
}
#[test]
fn why_and_next_are_the_texts_of_their_lines() {
    let r = Refusal::new(me!(), "w", " a\n\n b ", "c\nd");
    assert_eq!((r.why(), r.next()), ("a b", "c d"));
    let raw = "shipcraft refused: x\nNext: too early\nmore\nWhy: a\nb\nNext: c\nd\n";
    let r = Refusal::verbatim(raw).unwrap();
    assert_eq!((r.what(), r.why(), r.next()), ("x", "a", "c"));
    assert_eq!(r.text(), raw.trim_end_matches('\n'));
    let r = Refusal::verbatim("git refused: x\r\nWhy: y\r\nNext: n\r\n").unwrap();
    assert_eq!((r.why(), r.next()), ("y", "n"));
}
#[test]
fn report_refusals_carry_their_codes() {
    let detail = "/w is not the top folder of a git checkout: fatal: not a git repository (or any of the parent directories): .git";
    let newer = concat!(
        "line 1 of /w/.git/orq/journal.jsonl was written by a newer ",
        me!(),
        " (v 2)"
    );
    let cases = [
        (
            Some(ToolError::Failed {
                what: "git rev-parse".into(),
                detail: detail.into(),
            }),
            Ok(Some(e())),
            None,
            "git_failed",
            Refusal::new(
                me!(),
                "git rev-parse failed",
                detail,
                concat!(
                    "give ",
                    me!(),
                    " report the top folder of a git checkout, then run it again"
                ),
            ),
            BTreeMap::new(),
        ),
        (
            Some(ToolError::Missing {
                program: "git".into(),
            }),
            Ok(Some(e())),
            None,
            "git_missing",
            Refusal::new(
                me!(),
                "git is not installed or not on PATH",
                concat!(me!(), " report finds the journal through git"),
                concat!(
                    "install git or put it on PATH, then run ",
                    me!(),
                    " report again"
                ),
            ),
            BTreeMap::new(),
        ),
        (
            None,
            Ok(None),
            None,
            "journal_missing",
            Refusal::new(
                me!(),
                "no attempt journal at /w/.git/orq/journal.jsonl",
                concat!(
                    me!(),
                    " run writes the journal when it starts an item in this repository, and no ",
                    me!(),
                    " run has started one here"
                ),
                concat!(
                    "start an item with ",
                    me!(),
                    " run, then run ",
                    me!(),
                    " report /w again"
                ),
            ),
            BTreeMap::from([("journal", "/w/.git/orq/journal.jsonl")]),
        ),
        (
            None,
            Err(ToolError::Failed {
                what: "journal".into(),
                detail: newer.into(),
            }),
            None,
            "journal_unreadable",
            Refusal::new(
                me!(),
                "the attempt journal cannot be read",
                newer,
                concat!(
                    "run the ",
                    me!(),
                    " that wrote it, or fix what the Why line names, then run ",
                    me!(),
                    " report again"
                ),
            ),
            BTreeMap::new(),
        ),
        (
            None,
            Ok(Some(e())),
            Some("17"),
            "report_item_unknown",
            Refusal::new(
                me!(),
                "no attempt of item 17 in /j/orq/journal.jsonl",
                "the journal holds attempts of items 901, 902",
                concat!(
                    "give an item id as the journal writes it, or start that item with ",
                    me!(),
                    " run"
                ),
            ),
            BTreeMap::from([("item", "17"), ("journal", "/j/orq/journal.jsonl")]),
        ),
    ];
    for (error, result, item, code, want, values) in cases {
        let (d, r, _) = ports(error, result);
        let got = journal_numbers("/w", item, &d, &r).unwrap_err();
        assert_eq!(got.text(), want.text());
        assert_eq!(got.code(), code);
        assert_eq!(args(&got), values);
    }
    let tool = Refusal::verbatim("git refused: x\nmore\nWhy: y\nNext: n").unwrap();
    let (d, r, _) = ports(Some(ToolError::Refused(tool.clone())), Ok(None));
    let got = journal_numbers("/w", None, &d, &r).unwrap_err();
    assert_eq!(got, tool);
    assert_eq!(got.code(), "refused");
    assert_eq!(got.by(), "git");
    assert!(got.args().is_empty());
    let (d, r, _) = ports(None, Ok(Some(e())));
    let got = journal_numbers("/w", Some("1\u{1b}7"), &d, &r).unwrap_err();
    assert_eq!(args(&got)["item"], "17");
}
#[test]
fn answer_session_and_store_refusals_carry_their_codes() {
    for marker in ["ORQ_SESSION", ""] {
        let r = pending_answer_session_refusal(marker);
        assert_eq!(r.code(), "answer_in_agent_session");
        assert!(r.args().is_empty());
    }
    for detail in [
        "x",
        concat!(
            "q.toml.orq/answers.jsonl is locked by another ",
            me!(),
            " answer"
        ),
    ] {
        let r = pending_answer_store_refusal(
            Path::new("/q.toml"),
            &ToolError::Failed {
                what: "answers".into(),
                detail: detail.into(),
            },
        );
        assert_eq!(r.code(), "answers_unusable");
        assert_eq!(args(&r), BTreeMap::from([("file", "/q.toml")]));
        assert!(r.text().contains("/q.toml"));
    }
}
