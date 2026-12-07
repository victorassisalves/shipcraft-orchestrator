//! Item 019: report interface; RED stubs only.
use crate::*;
use std::fmt;
use std::path::Path;

pub trait JournalReader {
    fn read(&self, common_dir: &Path) -> Result<Option<JournalRead>, ToolError>;
}

pub const NOT_MEASURED: &[&str] = &[
    "human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row",
    "sessions with no row: the review sessions shipcraft pr starts (orq runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums",
    "items delivered without orq run: they have no row and are not listed",
    "rounds outside orq: a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock",
    "a round that reached its cap: orq starts no session for it and writes no row",
    "cost of attempts with no cost_usd: codex reports none, and orq keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill",
    "tokens across agents, and tokens orq could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported",
    "lead time and finished items: the journal has no row for the PR, CI, review, the waits for them or the merge",
];

pub fn duration_text(_ms: u64) -> String {
    String::new()
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttemptNumbers {
    key: AttemptKey,
    start: Option<AttemptStart>,
    end: Option<AttemptEnd>,
    wall_ms: Option<u64>,
    tokens: Option<Tokens>,
}
impl AttemptNumbers {
    pub fn key(&self) -> &AttemptKey {
        &self.key
    }
    pub fn start(&self) -> Option<&AttemptStart> {
        self.start.as_ref()
    }
    pub fn end(&self) -> Option<&AttemptEnd> {
        self.end.as_ref()
    }
    pub fn wall_ms(&self) -> Option<u64> {
        self.wall_ms
    }
    pub fn tokens(&self) -> Option<Tokens> {
        self.tokens
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sums {
    attempts: u32,
    open: u32,
    closed: u32,
    timed: u32,
    wall_ms: Option<u64>,
    cost_known: u32,
    cost_usd: Option<f64>,
    tokens: Vec<(Option<String>, Tokens)>,
    results: Vec<(AttemptResult, u32)>,
}
impl Sums {
    pub fn attempts(&self) -> u32 {
        self.attempts
    }
    pub fn open(&self) -> u32 {
        self.open
    }
    pub fn closed(&self) -> u32 {
        self.closed
    }
    pub fn timed(&self) -> u32 {
        self.timed
    }
    pub fn wall_ms(&self) -> Option<u64> {
        self.wall_ms
    }
    pub fn cost_known(&self) -> u32 {
        self.cost_known
    }
    pub fn cost_usd(&self) -> Option<f64> {
        self.cost_usd
    }
    pub fn tokens(&self) -> &[(Option<String>, Tokens)] {
        &self.tokens
    }
    pub fn count(&self, result: AttemptResult) -> u32 {
        self.results
            .iter()
            .find(|(r, _)| *r == result)
            .map_or(0, |(_, n)| *n)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FixRound {
    reason: FixReason,
    head: Sha,
    attempts: u32,
    last: Option<AttemptResult>,
    fix_commit: Option<Sha>,
}
impl FixRound {
    pub fn reason(&self) -> FixReason {
        self.reason
    }
    pub fn head(&self) -> Sha {
        self.head
    }
    pub fn attempts(&self) -> u32 {
        self.attempts
    }
    pub fn last(&self) -> Option<AttemptResult> {
        self.last
    }
    pub fn fix_commit(&self) -> Option<Sha> {
        self.fix_commit
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemNumbers {
    item: String,
    attempts: Vec<AttemptNumbers>,
    phases: Vec<(Phase, Sums)>,
    rounds: Vec<FixRound>,
    ci_fix_rounds: u32,
    review_fix_rounds: u32,
    locks: Vec<String>,
    total: Sums,
}
impl ItemNumbers {
    pub fn item(&self) -> &str {
        &self.item
    }
    pub fn attempts(&self) -> &[AttemptNumbers] {
        &self.attempts
    }
    pub fn phases(&self) -> &[(Phase, Sums)] {
        &self.phases
    }
    pub fn rounds(&self) -> &[FixRound] {
        &self.rounds
    }
    pub fn ci_fix_rounds(&self) -> u32 {
        self.ci_fix_rounds
    }
    pub fn review_fix_rounds(&self) -> u32 {
        self.review_fix_rounds
    }
    pub fn locks(&self) -> &[String] {
        &self.locks
    }
    pub fn total(&self) -> &Sums {
        &self.total
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Numbers {
    path: String,
    skipped: Vec<u64>,
    items: Vec<ItemNumbers>,
}
impl Numbers {
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn skipped(&self) -> &[u64] {
        &self.skipped
    }
    pub fn items(&self) -> &[ItemNumbers] {
        &self.items
    }
    pub fn of(read: &JournalRead, _item: Option<&str>) -> Numbers {
        Numbers {
            path: read.path().into(),
            skipped: vec![],
            items: vec![],
        }
    }
    pub fn notices(&self) -> Vec<String> {
        vec![]
    }
}

impl fmt::Display for Numbers {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

pub fn journal_numbers(
    _project: &str,
    _item: Option<&str>,
    _dirs: &dyn VcsDirs,
    _reader: &dyn JournalReader,
) -> Result<Numbers, Refusal> {
    Err(Refusal::new("orq", "stub", "stub", "stub"))
}
