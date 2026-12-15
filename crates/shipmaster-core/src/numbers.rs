//! Item 019: `orq report`'s numbers, read from the attempt journal: pure aggregation over
//! `JournalRead`, its text, its notices, the read-only port and `journal_numbers`.
use crate::*;
use std::fmt;
use std::path::Path;

/// Port: reads the attempt journal without writing (item 019). Never gains a required method.
pub trait JournalReader {
    /// `<common_dir>/orq/journal.jsonl`, parsed as `Journal::open` parses it, never created,
    /// locked or written. `Ok(None)` when the file does not exist.
    fn read(&self, common_dir: &Path) -> Result<Option<JournalRead>, ToolError>;
}

/// What the report does not measure, in order (Behavior).
pub const NOT_MEASURED: &[&str] = &[
    "human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row",
    "sessions with no row: the review sessions shipcraft pr starts (shipmaster runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums",
    "items delivered without shipmaster run: they have no row and are not listed, unless a person recorded them with shipmaster close",
    "rounds outside shipmaster: a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock",
    "a round that reached its cap: shipmaster starts no session for it and writes no row",
    "cost of attempts with no cost_usd: codex reports none, and shipmaster keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill",
    "tokens across agents, and tokens shipmaster could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported",
    "lead time and finished items: the journal has no row for the PR, CI, review or the waits for them, and this report does not use the time of a merged row",
];

/// `<s>s`, `<m>m <ss>s` or `<h>h <mm>m <ss>s`; whole seconds, rounded down.
pub fn duration_text(ms: u64) -> String {
    let s = ms / 1000;
    if s < 60 {
        format!("{s}s")
    } else if s < 3600 {
        format!("{}m {:02}s", s / 60, s % 60)
    } else {
        format!("{}h {:02}m {:02}s", s / 3600, s / 60 % 60, s % 60)
    }
}

/// Every control character but tab dropped, as orq's other lines drop them.
pub(crate) fn shown(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\t' || !c.is_control())
        .collect()
}

/// An attempt's key and its first start and end rows.
type Rows = (AttemptKey, Option<AttemptStart>, Option<AttemptEnd>);

/// The results in the order the text and the JSON list them.
const RESULTS: [AttemptResult; 5] = [
    AttemptResult::Ok,
    AttemptResult::WrongTest,
    AttemptResult::Refused,
    AttemptResult::Failed,
    AttemptResult::Interrupted,
];

/// The first 12 characters of a commit id.
fn short(sha: &Sha) -> &str {
    &sha.as_str()[..12]
}

fn add_tokens(a: Tokens, b: Tokens) -> Tokens {
    Tokens::new(
        a.input().saturating_add(b.input()),
        a.cache_read().saturating_add(b.cache_read()),
        a.cache_write().saturating_add(b.cache_write()),
        a.output().saturating_add(b.output()),
        a.reasoning().saturating_add(b.reasoning()),
    )
}

fn tokens_text(t: Tokens) -> String {
    format!(
        "input {}, cache_read {}, cache_write {}, output {}, reasoning {}",
        t.input(),
        t.cache_read(),
        t.cache_write(),
        t.output(),
        t.reasoning()
    )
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
    fn new(key: AttemptKey, start: Option<AttemptStart>, end: Option<AttemptEnd>) -> Self {
        let counted = end
            .as_ref()
            .filter(|end| end.result() != AttemptResult::Interrupted);
        let wall_ms = match (&start, counted) {
            (Some(start), Some(end)) if end.at() >= start.at() => {
                Some(end.at().unix_millis() - start.at().unix_millis())
            }
            _ => None,
        };
        let tokens = counted.map(AttemptEnd::tokens);
        Self {
            key,
            start,
            end,
            wall_ms,
            tokens,
        }
    }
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
    fn of<'a>(attempts: impl IntoIterator<Item = &'a AttemptNumbers>) -> Sums {
        let mut sums = Sums {
            attempts: 0,
            open: 0,
            closed: 0,
            timed: 0,
            wall_ms: None,
            cost_known: 0,
            cost_usd: None,
            tokens: vec![],
            results: RESULTS.iter().map(|r| (*r, 0)).collect(),
        };
        for attempt in attempts {
            sums.attempts += 1;
            let Some(end) = attempt.end() else {
                sums.open += 1;
                continue;
            };
            sums.closed += 1;
            if let Some(count) = sums.results.iter_mut().find(|(r, _)| *r == end.result()) {
                count.1 += 1;
            }
            if let Some(ms) = attempt.wall_ms() {
                sums.timed += 1;
                sums.wall_ms = Some(sums.wall_ms.unwrap_or(0).saturating_add(ms));
            }
            if let Some(cost) = end.cost_usd() {
                sums.cost_known += 1;
                sums.cost_usd = Some(sums.cost_usd.unwrap_or(0.0) + cost);
            }
            if let Some(tokens) = attempt.tokens() {
                let agent = attempt.start().map(|start| start.role().agent.clone());
                match sums.tokens.iter_mut().find(|(a, _)| *a == agent) {
                    Some(entry) => entry.1 = add_tokens(entry.1, tokens),
                    None => sums.tokens.push((agent, tokens)),
                }
            }
        }
        sums
    }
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
    /// Item 135: the journal's fold, `JournalRead::delivered` (item 133).
    delivered: Option<&'static str>,
}
impl ItemNumbers {
    /// Item 135: "merged" or "closed" when the journal's merge or closing of the item
    /// counts; `None` otherwise.
    pub fn delivered(&self) -> Option<&'static str> {
        self.delivered
    }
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
    delivery: Option<DeliveryNumbers>,
    path: String,
    skipped: Vec<u64>,
    items: Vec<ItemNumbers>,
}
impl Numbers {
    pub fn delivery(&self) -> Option<&DeliveryNumbers> {
        self.delivery.as_ref()
    }
    /// Pure. Joins Shipcraft's read to the items (Behavior). The journal's part is unchanged.
    /// A later call replaces an earlier one.
    pub fn with_delivery(self, read: Result<Option<DeliveryRead>, ToolError>) -> Numbers {
        let delivery = crate::delivery::join(&self.items, read);
        Numbers {
            delivery: Some(delivery),
            ..self
        }
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn skipped(&self) -> &[u64] {
        &self.skipped
    }
    pub fn items(&self) -> &[ItemNumbers] {
        &self.items
    }
    /// Pure. `item`: only that item's rows.
    pub fn of(read: &JournalRead, item: Option<&str>) -> Numbers {
        struct Building {
            item: String,
            attempts: Vec<Rows>,
            locks: Vec<String>,
        }
        let mut items: Vec<Building> = vec![];
        for row in read.rows() {
            let key = row.key();
            if item.is_some_and(|id| id != key.item()) {
                continue;
            }
            let index = match items.iter().position(|b| b.item == key.item()) {
                Some(index) => index,
                None => {
                    items.push(Building {
                        item: key.item().to_owned(),
                        attempts: vec![],
                        locks: vec![],
                    });
                    items.len() - 1
                }
            };
            let building = &mut items[index];
            let slot = match building.attempts.iter().position(|(k, _, _)| k == key) {
                Some(slot) => slot,
                None => {
                    building.attempts.push((key.clone(), None, None));
                    building.attempts.len() - 1
                }
            };
            let attempt = &mut building.attempts[slot];
            let lock = match row {
                JournalRow::Start(start) if attempt.1.is_none() => {
                    attempt.1 = Some(start.clone());
                    start.lock()
                }
                JournalRow::End(end) if attempt.2.is_none() => {
                    attempt.2 = Some(end.clone());
                    end.lock()
                }
                // A row whose kind and key were already taken is ignored.
                _ => None,
            };
            if let Some(lock) = lock
                && !building.locks.iter().any(|l| l == lock)
            {
                building.locks.push(lock.to_owned());
            }
        }
        // Item 135: then the items with only a merge or a closing, in the order of their
        // first such row; at one place, merges come before closings.
        let mut deliveries: Vec<(usize, u8, &str)> = read
            .merges()
            .iter()
            .map(|(at, merge)| (*at, 0, merge.item()))
            .chain(
                read.closures()
                    .iter()
                    .map(|(at, closed)| (*at, 1, closed.item())),
            )
            .collect();
        deliveries.sort_by_key(|(at, kind, _)| (*at, *kind));
        for (_, _, id) in deliveries {
            if item.is_some_and(|wanted| wanted != id) || items.iter().any(|b| b.item == id) {
                continue;
            }
            items.push(Building {
                item: id.to_owned(),
                attempts: vec![],
                locks: vec![],
            });
        }
        Numbers {
            delivery: None,
            path: read.path().into(),
            skipped: read.skipped().to_vec(),
            items: items
                .into_iter()
                .map(|b| {
                    let delivered = read.delivered(&b.item).map(|delivered| match delivered {
                        Delivered::Merged(_) => "merged",
                        Delivered::Closed(_) => "closed",
                    });
                    ItemNumbers {
                        delivered,
                        ..ItemNumbers::build(b.item, b.attempts, b.locks)
                    }
                })
                .collect(),
        }
    }
    /// One `orq: journal: skipped line <n> of <path>: not a row orq reads` per skipped line,
    /// then Shipcraft's notices (item 041).
    pub fn notices(&self) -> Vec<String> {
        let path = shown(&self.path);
        let mut notices: Vec<String> = self
            .skipped
            .iter()
            .map(|n| {
                format!(
                    "shipmaster: journal: skipped line {n} of {path}: not a row shipmaster reads"
                )
            })
            .collect();
        if let Some(delivery) = &self.delivery {
            notices.extend(delivery.notices());
        }
        notices
    }
}

impl ItemNumbers {
    fn build(item: String, attempts: Vec<Rows>, locks: Vec<String>) -> ItemNumbers {
        let attempts: Vec<AttemptNumbers> = attempts
            .into_iter()
            .map(|(key, start, end)| AttemptNumbers::new(key, start, end))
            .collect();
        let phases = [Phase::Red, Phase::Green, Phase::Fix, Phase::Draft]
            .into_iter()
            .filter(|phase| attempts.iter().any(|a| a.key().phase() == *phase))
            .map(|phase| {
                let sums = Sums::of(attempts.iter().filter(|a| a.key().phase() == phase));
                (phase, sums)
            })
            .collect();
        let mut rounds: Vec<FixRound> = vec![];
        for attempt in &attempts {
            let Some((reason, head)) = attempt.start().and_then(AttemptStart::fix) else {
                continue;
            };
            let last = attempt.end().map(AttemptEnd::result);
            let fix_commit = attempt.end().and_then(AttemptEnd::fix_commit);
            match rounds
                .iter_mut()
                .find(|r| r.reason == reason && r.head == head)
            {
                Some(round) => {
                    round.attempts += 1;
                    round.last = last;
                    round.fix_commit = fix_commit;
                }
                None => rounds.push(FixRound {
                    reason,
                    head,
                    attempts: 1,
                    last,
                    fix_commit,
                }),
            }
        }
        let count = |reason: FixReason| {
            u32::try_from(rounds.iter().filter(|r| r.reason == reason).count()).unwrap_or(u32::MAX)
        };
        let (ci_fix_rounds, review_fix_rounds) = (count(FixReason::Ci), count(FixReason::Review));
        let total = Sums::of(&attempts);
        ItemNumbers {
            item,
            attempts,
            phases,
            rounds,
            ci_fix_rounds,
            review_fix_rounds,
            locks,
            total,
            delivered: None,
        }
    }
}

impl Sums {
    /// `<sums>` under Behavior.
    fn write(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut counts: Vec<String> = RESULTS
            .iter()
            .filter(|r| self.count(**r) > 0)
            .map(|r| format!("{} {}", r.name(), self.count(*r)))
            .collect();
        if self.open > 0 {
            counts.push(format!("open {}", self.open));
        }
        let time = match self.wall_ms {
            Some(ms) if self.timed > 0 => format!("attempt time {}", duration_text(ms)),
            _ => "attempt time unknown".to_owned(),
        };
        let cost = match self.cost_usd {
            Some(cost) if self.cost_known > 0 => format!("cost ${cost:.2}"),
            _ => "cost unknown".to_owned(),
        };
        let tokens = if self.tokens.is_empty() {
            "none reported".to_owned()
        } else {
            self.tokens
                .iter()
                .map(|(agent, t)| {
                    let agent = agent.as_deref().map_or("unknown".to_owned(), shown);
                    format!("{agent} {}", tokens_text(*t))
                })
                .collect::<Vec<_>>()
                .join("; ")
        };
        write!(
            f,
            "attempts {} ({}); {time} for {} of {} attempts; {cost} for {} of {} attempts; tokens {tokens}",
            self.attempts,
            counts.join(", "),
            self.timed,
            self.closed,
            self.cost_known,
            self.closed
        )
    }
}

impl AttemptNumbers {
    /// The attempt's line, without its leading two spaces.
    fn line(&self) -> String {
        let key = self.key();
        let mut line = format!("{} {}", key.phase().name(), key.attempt());
        if let Some((reason, head)) = self.start().and_then(AttemptStart::fix) {
            line.push_str(&format!(" ({} at {})", reason.name(), short(&head)));
        }
        let role = self.start().map_or("no start row".to_owned(), |start| {
            shown(&start.role().to_string())
        });
        match self.end() {
            None => {
                let since = self
                    .start()
                    .map_or(String::new(), |start| start.at().to_string());
                format!("{line}: {role}; open since {since}")
            }
            Some(end) => {
                let time = self
                    .wall_ms()
                    .map_or("attempt time unknown".to_owned(), |ms| {
                        format!("attempt time {}", duration_text(ms))
                    });
                let cost = end
                    .cost_usd()
                    .map_or("cost unknown".to_owned(), |cost| format!("cost ${cost:.2}"));
                let tokens = self.tokens().map_or("tokens not reported".to_owned(), |t| {
                    format!("tokens {}", tokens_text(t))
                });
                format!(
                    "{line}: {role}; {}; {time}; {cost}; {tokens}",
                    end.result().name()
                )
            }
        }
    }
}

impl ItemNumbers {
    /// The item's block under Behavior, with its waits outside orq (item 054) when given.
    fn write(&self, f: &mut fmt::Formatter<'_>, waits: Option<&OutsideWaits>) -> fmt::Result {
        let in_phase = |phase: Phase| {
            self.attempts
                .iter()
                .filter(|a| a.key().phase() == phase)
                .count()
        };
        write!(
            f,
            "item {}: red attempts {}, green attempts {}, fix attempts {}; shipmaster fix rounds: ci {}, review {}",
            shown(&self.item),
            in_phase(Phase::Red),
            in_phase(Phase::Green),
            in_phase(Phase::Fix),
            self.ci_fix_rounds,
            self.review_fix_rounds
        )?;
        for attempt in &self.attempts {
            write!(f, "\n  {}", attempt.line())?;
        }
        for (phase, sums) in &self.phases {
            write!(f, "\n  phase {}: ", phase.name())?;
            sums.write(f)?;
        }
        for round in &self.rounds {
            write!(
                f,
                "\n  {} fix round at {}: fix attempts {}, last fix {}",
                round.reason.name(),
                short(&round.head),
                round.attempts,
                round.last.map_or("open", AttemptResult::name)
            )?;
            if let Some(commit) = &round.fix_commit {
                write!(f, ", fix commit {}", short(commit))?;
            }
        }
        let locks = if self.locks.is_empty() {
            "none".to_owned()
        } else {
            self.locks
                .iter()
                .map(|l| shown(l))
                .collect::<Vec<_>>()
                .join(", ")
        };
        write!(f, "\n  locks shipmaster recorded: {locks}")?;
        write!(f, "\n  total: ")?;
        self.total.write(f)?;
        if let Some(waits) = waits {
            waits.write(f)?;
        }
        write!(f, "\n  human minutes: not measured")?;
        if let Some(draft) = crate::draft_trial::item_draft(self) {
            write!(f, "\n  {}", draft.line())?;
        }
        Ok(())
    }
}

/// The text under Behavior, with no newline at the end.
impl fmt::Display for Numbers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let attempts: usize = self.items.iter().map(|i| i.attempts.len()).sum();
        let skipped = if self.skipped.is_empty() {
            "none".to_owned()
        } else {
            self.skipped
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        };
        write!(f, "shipmaster report: journal {}", shown(&self.path))?;
        write!(
            f,
            "\nshipmaster report: items {}, attempts {attempts}, skipped lines {skipped}",
            self.items.len()
        )?;
        let waits = self.outside_waits();
        if waits.iter().any(Option::is_some) {
            outside_median(&waits).write(f)?;
        }
        let delivery = self.delivery.as_ref().filter(|d| d.used());
        for (index, item) in self.items.iter().enumerate() {
            f.write_str("\n")?;
            item.write(f, waits.get(index).and_then(Option::as_ref))?;
            if let Some(joined) = delivery.and_then(|d| d.items().get(index)) {
                joined.write(f)?;
            }
        }
        crate::draft_trial::write_trial(&self.items, f)?;
        for line in NOT_MEASURED {
            write!(f, "\nnot measured: {line}")?;
        }
        Ok(())
    }
}

/// A port failure every step of `journal_numbers` answers the same way.
fn tool_refusal(error: ToolError, failed: impl FnOnce(String, String) -> Refusal) -> Refusal {
    let timed_out = error.timed_out();
    let refusal = match error {
        ToolError::Failed { what, detail }
        | ToolError::TimedOut { what, detail }
        | ToolError::Cancelled { what, detail } => failed(what, detail),
        ToolError::Missing { program } => Refusal::new(
            "shipmaster",
            &format!("{} is not installed or not on PATH", shown(&program)),
            "shipmaster report finds the journal through git",
            "install git or put it on PATH, then run shipmaster report again",
        )
        .with_kind(crate::RefusalCode::GitMissing),
        ToolError::Refused(refusal) => refusal,
    };
    // Item 078: `command_deadline` in place of `git_failed`.
    crate::deadline_coded(timed_out, refusal)
}

/// `orq report`'s reads and refusals (Behavior).
pub fn journal_numbers(
    project: &str,
    item: Option<&str>,
    dirs: &dyn VcsDirs,
    reader: &dyn JournalReader,
) -> Result<Numbers, Refusal> {
    let common = dirs.common_dir().map_err(|error| {
        tool_refusal(error, |what, detail| {
            Refusal::new(
                "shipmaster",
                &format!("{what} failed"),
                &detail,
                "give shipmaster report the top folder of a git checkout, then run it again",
            )
            .with_kind(crate::RefusalCode::GitFailed)
        })
    })?;
    let read = reader
        .read(&common)
        .map_err(|error| {
            tool_refusal(error, |_, detail| {
                Refusal::new(
                    "shipmaster",
                    "the attempt journal cannot be read",
                    &detail,
                    "run the shipmaster that wrote it, or fix what the Why line names, then run shipmaster report again",
                )
                .with_kind(crate::RefusalCode::JournalUnreadable)
            })
        })?
        .ok_or_else(|| {
            let path = shown(&crate::paths::join(&common, "orq/journal.jsonl").display().to_string());
            Refusal::new(
                "shipmaster",
                &format!("no attempt journal at {path}"),
                "shipmaster run writes the journal when it starts an item in this repository, and no shipmaster run has started one here",
                &format!(
                    "start an item with shipmaster run, then run shipmaster report {} again",
                    shown(project)
                ),
            )
            .with_kind(crate::RefusalCode::JournalMissing)
            .with_arg(crate::refusal_arg::JOURNAL, &path)
        })?;
    let numbers = Numbers::of(&read, item);
    if let Some(id) = item
        && numbers.items.is_empty()
    {
        let all = Numbers::of(&read, None);
        // Item 135: only the items with at least one attempt.
        let attempted: Vec<String> = all
            .items
            .iter()
            .filter(|i| !i.attempts.is_empty())
            .map(|i| shown(&i.item))
            .collect();
        let why = if attempted.is_empty() {
            "the journal holds no attempt".to_owned()
        } else {
            format!(
                "the journal holds attempts of items {}",
                attempted.join(", ")
            )
        };
        return Err(Refusal::new(
            "shipmaster",
            &format!("no attempt of item {} in {}", shown(id), shown(read.path())),
            &why,
            "give an item id as the journal writes it, or start that item with shipmaster run",
        )
        .with_kind(crate::RefusalCode::ReportItemUnknown)
        .with_arg(crate::refusal_arg::ITEM, &shown(id))
        .with_arg(crate::refusal_arg::JOURNAL, &shown(read.path())));
    }
    Ok(numbers)
}
