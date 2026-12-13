//! Item 116: each agent session of a queue run streams normalized events, masked and cut, to
//! `<Q>.orq/events/<project>-<id>/<n>-<role>.jsonl`, at most [`EVENTS_CAP`] bytes each, the
//! newest [`KEPT_SESSIONS`] per item. A file that cannot be written never changes the session.
use serde_json::{Map, Value};
use shipmaster_core::Timestamp;
use shipmaster_platform::{OpenFlags, links};
use std::collections::{HashMap, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Item 116: the most bytes a session's events file holds; past it the oldest lines go.
pub const EVENTS_CAP: usize = 1024 * 1024;
/// Item 116: the most characters of an event's `summary`.
pub const SUMMARY_CHARS: usize = 300;
/// Item 116: the most characters of an event's `text`.
pub const TEXT_CHARS: usize = 2_000;
/// Item 116: how many session files an item keeps.
pub const KEPT_SESSIONS: usize = 3;
/// Item 116: what stands in place of a masked secret.
pub const MASK: &str = "[masked]";

/// Item 122: how long a session file is kept after it was last written (7 days).
pub const EVENTS_MAX_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Item 122: under `<folder>/events/`, removes the folder of each `<project>-<id>` of `done`,
/// and every session file (`<n>-<role>.jsonl` and its `.tmp`) last modified more than
/// [`EVENTS_MAX_AGE`] before `now`, then an item folder that this leaves empty. It never
/// follows a link, never opens a file and never fails: what cannot be removed stays.
pub fn clean(folder: &Path, done: &[String], now: SystemTime) {
    let events = folder.join("events");
    let real_dir = |p: &Path| fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_dir());
    if !real_dir(&events) {
        return;
    }
    for key in done {
        if key.is_empty() || key.contains(['/', '\\']) || key.starts_with('.') {
            continue;
        }
        let dir = events.join(key);
        if real_dir(&dir) {
            let _ = fs::remove_dir_all(&dir);
        }
    }
    let Ok(items) = fs::read_dir(&events) else {
        return;
    };
    for item in items.flatten() {
        let dir = item.path();
        if !real_dir(&dir) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut removed = false;
        for entry in entries.flatten() {
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            if session_number(&name, false).is_none() && session_number(&name, true).is_none() {
                continue;
            }
            let path = dir.join(&name);
            let old = fs::symlink_metadata(&path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|written| now.duration_since(written).ok())
                .is_some_and(|age| age > EVENTS_MAX_AGE);
            if old && fs::remove_file(&path).is_ok() {
                removed = true;
            }
        }
        if removed {
            let _ = fs::remove_dir(&dir);
        }
    }
}

/// The words that make a variable's value, or the value after a name, a secret (choice 10).
const SECRET_WORDS: &str = "KEY TOKEN SECRET PASSWORD PASSWD CREDENTIAL AUTH";
/// The prefixes of a token-like run of at least 16 characters (choice 10, rule 3).
const TOKEN_PREFIXES: &str =
    "sk- ghp_ gho_ ghu_ ghs_ ghr_ github_pat_ glpat- xoxb- xoxp- xoxa- xoxs- AKIA AIza";
/// Every events file and its `.tmp` are opened private, never through a link, never waiting.
const FLAGS: OpenFlags = OpenFlags {
    private: true,
    no_follow: true,
    non_blocking: true,
};

/// Whether `name` holds a secret word, ignoring case.
pub(crate) fn secret_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    SECRET_WORDS.split(' ').any(|word| upper.contains(word))
}

fn run_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

/// Item 116: `text` with every secret replaced by [`MASK`] (choice 10).
pub fn mask(text: &str, secrets: &[String]) -> String {
    let mut secrets: Vec<&String> = secrets.iter().filter(|s| s.chars().count() >= 8).collect();
    secrets.sort_by_key(|secret| std::cmp::Reverse(secret.len()));
    let mut out = text.to_owned();
    for secret in secrets {
        out = out.replace(secret.as_str(), MASK);
    }
    if out.contains("PRIVATE KEY")
        && let Some(at) = out.find("-----BEGIN")
    {
        out.replace_range(at.., MASK);
    }
    mask_values(&mask_tokens(&out))
}

/// The end of the run of `A-Z a-z 0-9 _ -` starting at `from`.
fn run_end(bytes: &[u8], from: usize) -> usize {
    bytes[from..]
        .iter()
        .position(|byte| !run_byte(*byte))
        .map_or(bytes.len(), |n| from + n)
}

/// Rule 3: token-like runs.
fn mask_tokens(text: &str) -> String {
    let bytes = text.as_bytes();
    let (mut out, mut at, mut copied) = (String::with_capacity(text.len()), 0, 0);
    while at < bytes.len() {
        if !run_byte(bytes[at]) {
            at += 1;
            continue;
        }
        let end = run_end(bytes, at);
        let run = &text[at..end];
        let mixed = run.len() >= 32
            && run.bytes().any(|b| b.is_ascii_uppercase())
            && run.bytes().any(|b| b.is_ascii_lowercase())
            && run.bytes().any(|b| b.is_ascii_digit());
        if mixed || (run.len() >= 16 && TOKEN_PREFIXES.split(' ').any(|p| run.starts_with(p))) {
            out.push_str(&text[copied..at]);
            out.push_str(MASK);
            copied = end;
        }
        at = end;
    }
    out.push_str(&text[copied..]);
    out
}

/// Rule 4: the value after `Bearer ` or after a name holding a secret word and `=` or `:`.
fn mask_values(text: &str) -> String {
    let bytes = text.as_bytes();
    let stop = |b: &u8| b.is_ascii_whitespace() || b"\"',;&".contains(b);
    let value_end = |from: usize| {
        bytes[from..]
            .iter()
            .position(stop)
            .map_or(bytes.len(), |n| from + n)
    };
    let (mut out, mut at, mut copied) = (String::with_capacity(text.len()), 0, 0);
    while at < bytes.len() {
        let starts = at == 0 || !run_byte(bytes[at - 1]);
        let after = at + "Bearer".len();
        if starts
            && bytes[at..].starts_with(b"Bearer")
            && bytes.get(after).is_some_and(u8::is_ascii_whitespace)
        {
            let from = after
                + bytes[after..]
                    .iter()
                    .take_while(|b| b.is_ascii_whitespace())
                    .count();
            let end = value_end(from);
            if end > from {
                out.push_str(&text[copied..from]);
                out.push_str(MASK);
                copied = end;
            }
            at = end.max(from);
            continue;
        }
        if !starts || !run_byte(bytes[at]) {
            at += 1;
            continue;
        }
        let end = run_end(bytes, at);
        let named = secret_name(&text[at..end]);
        at = end;
        if !named {
            continue;
        }
        let skip = |mut i: usize| {
            while i < bytes.len()
                && (bytes[i].is_ascii_whitespace() || bytes[i] == b'"' || bytes[i] == b'\'')
            {
                i += 1;
            }
            i
        };
        let sign = skip(end);
        if sign >= bytes.len() || (bytes[sign] != b'=' && bytes[sign] != b':') {
            continue;
        }
        let from = skip(sign + 1);
        let stop_at = value_end(from);
        if stop_at == from || text.get(from..stop_at) == Some("Bearer") {
            // A `Bearer` value is kept; the value after it is the `Bearer` rule's.
            at = from;
            continue;
        }
        out.push_str(&text[copied..from]);
        out.push_str(MASK);
        copied = stop_at;
        at = stop_at;
    }
    out.push_str(&text[copied..]);
    out
}

/// `text` cut to `max` characters, and whether it was cut.
fn cut(text: &str, max: usize) -> (String, bool) {
    match text.char_indices().nth(max) {
        Some((at, _)) => (text[..at].to_owned(), true),
        None => (text.to_owned(), false),
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Item 116: where an item's sessions write their events, shared by the runners of one run
/// so that `seq` grows across them.
#[derive(Clone)]
pub struct ItemEvents {
    folder: PathBuf,
    key: String,
    /// The item's last `seq`, read once from its kept files; its lock is the item's lock.
    last: Arc<Mutex<Option<u64>>>,
    /// Held while a session picks its `<n>` and creates its file, so that the runners of one
    /// run never pick the same `<n>` under different roles.
    numbering: Arc<Mutex<()>>,
}

/// The `<n>` of a session file name `<n>-<role>.jsonl` (`tmp`: `<n>-<role>.jsonl.tmp`).
fn session_number(name: &str, tmp: bool) -> Option<u64> {
    let suffix = if tmp { ".jsonl.tmp" } else { ".jsonl" };
    let (n, role) = name.strip_suffix(suffix)?.split_once('-')?;
    let valid = !role.is_empty() && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    valid.then(|| n.parse().ok()).flatten()
}

impl ItemEvents {
    /// Item 116: events under `<folder>/events/<key>/`; `folder` is the queue folder
    /// (`<Q>.orq`) and `key` `<project>-<id>`.
    pub fn new(folder: &Path, key: &str) -> ItemEvents {
        Self {
            folder: folder.to_owned(),
            key: key.to_owned(),
            last: Arc::new(Mutex::new(None)),
            numbering: Arc::new(Mutex::new(())),
        }
    }

    fn dir(&self) -> PathBuf {
        self.folder.join("events").join(&self.key)
    }

    /// The names in the item's folder with their `<n>`, unless a part of it is a link.
    fn sessions(&self, tmp: bool) -> Vec<(u64, String)> {
        let dir = self.dir();
        let linked = [self.folder.join("events"), dir.clone()]
            .iter()
            .any(|p| fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink()));
        let Some(entries) = fs::read_dir(&dir).ok().filter(|_| !linked) else {
            return Vec::new();
        };
        let mut found: Vec<(u64, String)> = entries
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|name| session_number(&name, tmp).map(|n| (n, name)))
            .collect();
        found.sort();
        found
    }

    /// Reads the item's last `seq` once, before a session's child starts: the highest `seq`
    /// of the kept files' valid lines, each opened non-blocking and read only when regular.
    pub(crate) fn prepare(&self) {
        let mut last = locked(&self.last);
        if last.is_some() {
            return;
        }
        let dir = self.dir();
        let mut highest = 0;
        for (_, name) in self.sessions(false) {
            let Ok(mut file) = links::open(OpenOptions::new().read(true), &dir, &name, FLAGS)
            else {
                continue;
            };
            let mut bytes = Vec::new();
            if !file.metadata().is_ok_and(|m| m.is_file()) || file.read_to_end(&mut bytes).is_err()
            {
                continue;
            }
            // Each line on its own: a torn tail (a short write) is skipped, never the file.
            for line in bytes.split(|&b| b == b'\n') {
                if let Ok(line) = std::str::from_utf8(line)
                    && let Ok(value) = serde_json::from_str::<Value>(line)
                    && let Some(seq) = value.get("seq").and_then(Value::as_u64)
                {
                    highest = highest.max(seq);
                }
            }
        }
        *last = Some(highest);
    }

    /// Starts a session's file and writes its `session_start`; `None` when it cannot.
    pub(crate) fn start(
        &self,
        role: &str,
        agent: &'static str,
        model: Option<&str>,
        secrets: Vec<String>,
    ) -> Option<Arc<SessionEvents>> {
        let key = &self.key;
        if key.is_empty() || key.contains(['/', '\\']) || key.starts_with('.') {
            return None;
        }
        self.prepare();
        let numbering = locked(&self.numbering);
        let dir = links::folders(&self.folder, &format!("events/{key}")).ok()?;
        let next = self.sessions(false).last().map_or(1, |(n, _)| n + 1);
        let (name, file) = (next..next + 100).find_map(|n| {
            let name = format!("{n}-{role}.jsonl");
            match create(&dir, &name) {
                Ok(file) => Some(Some((name, file))),
                Err(links::Refused::Io(e)) if e.kind() == ErrorKind::AlreadyExists => None,
                Err(_) => Some(None),
            }
        })??;
        self.retain();
        drop(numbering);
        let session = SessionEvents {
            item: Arc::clone(&self.last),
            role: role.to_owned(),
            agent,
            model: model.map(str::to_owned),
            secrets,
            inner: Mutex::new(Inner {
                writer: Some(Writer {
                    dir,
                    name,
                    file,
                    lines: VecDeque::new(),
                    size: 0,
                }),
                tools: HashMap::new(),
            }),
        };
        let started = match model {
            Some(model) => format!("{role} session started: {agent} {model}"),
            None => format!("{role} session started: {agent}"),
        };
        session.write(Event::new("session_start", started));
        Some(Arc::new(session))
    }

    /// Removes all but the newest `KEPT_SESSIONS` files, and the `.tmp` of the ones removed.
    fn retain(&self) {
        let dir = self.dir();
        let sessions = self.sessions(false);
        let cut = sessions.len().saturating_sub(KEPT_SESSIONS);
        for (_, name) in &sessions[..cut] {
            let _ = fs::remove_file(dir.join(name));
        }
        let kept: Vec<u64> = sessions[cut..].iter().map(|(n, _)| *n).collect();
        for (n, name) in self.sessions(true) {
            if !kept.contains(&n) {
                let _ = fs::remove_file(dir.join(name));
            }
        }
    }
}

/// Creates `dir/name` for appending, as a new private file opened with `FLAGS`.
fn create(dir: &Path, name: &str) -> Result<File, links::Refused> {
    links::open(
        OpenOptions::new().append(true).create_new(true),
        dir,
        name,
        FLAGS,
    )
}

/// One event before it is masked and cut.
struct Event {
    kind: &'static str,
    summary: String,
    /// Appended after the masking and the cut: `: ok` or `: failed`.
    suffix: &'static str,
    text: Option<String>,
    result: Option<&'static str>,
}
impl Event {
    fn new(kind: &'static str, summary: String) -> Event {
        Event {
            kind,
            summary,
            suffix: "",
            text: None,
            result: None,
        }
    }
}

/// A session's open file and the lines it holds.
struct Writer {
    dir: PathBuf,
    name: String,
    file: File,
    lines: VecDeque<Vec<u8>>,
    size: usize,
}
impl Writer {
    /// Appends `line`; past the cap, drops the oldest lines down to half the cap and rewrites
    /// the file through its `.tmp`, never opened as found.
    fn append(&mut self, line: Vec<u8>) -> io::Result<()> {
        if self.size + line.len() > EVENTS_CAP {
            while self.size + line.len() > EVENTS_CAP / 2 {
                let Some(old) = self.lines.pop_front() else {
                    break;
                };
                self.size -= old.len();
            }
            let tmp = format!("{}.tmp", self.name);
            // A leftover there, a FIFO or a link included, is unlinked and never opened.
            let _ = fs::remove_file(self.dir.join(&tmp));
            let mut file =
                create(&self.dir, &tmp).map_err(|e| io::Error::other(e.detail("tmp")))?;
            if !file.metadata()?.is_file() {
                return Err(io::Error::other("not a regular file"));
            }
            file.write_all(&self.lines.iter().flatten().copied().collect::<Vec<u8>>())?;
            fs::rename(self.dir.join(&tmp), self.dir.join(&self.name))?;
            self.file = file;
        }
        self.file.write_all(&line)?;
        self.size += line.len();
        self.lines.push_back(line);
        Ok(())
    }
}

struct Inner {
    /// `None` once ended or after a failed write.
    writer: Option<Writer>,
    /// Each `tool_use` id's summary, for its `tool_result`.
    tools: HashMap<String, String>,
}

/// A session's events, shared by its runner and stdout's drain thread.
pub(crate) struct SessionEvents {
    item: Arc<Mutex<Option<u64>>>,
    role: String,
    agent: &'static str,
    model: Option<String>,
    secrets: Vec<String>,
    inner: Mutex<Inner>,
}

impl SessionEvents {
    /// Maps one line of the agent's stdout to its events (claude: item 116's choice 9;
    /// codex: item 122's choice 5).
    pub(crate) fn line(&self, bytes: &[u8]) {
        let Ok(Value::Object(line)) = serde_json::from_slice::<Value>(bytes) else {
            return;
        };
        if self.agent == "codex" {
            for event in codex_events(&line) {
                self.write(event);
            }
            return;
        }
        if self.agent != "claude" {
            return;
        }
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
        let blocks = || {
            line.get("message")
                .and_then(|m| m.get("content"))
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        let mut events = Vec::new();
        match line.get("type").and_then(Value::as_str) {
            Some("assistant") => {
                for block in blocks() {
                    match block.get("type").and_then(Value::as_str) {
                        Some("text") => {
                            let Some(body) = text(&block, "text").filter(|t| !t.trim().is_empty())
                            else {
                                continue;
                            };
                            let mut event = Event::new("message", body.clone());
                            event.text = Some(body);
                            events.push(event);
                        }
                        Some("tool_use") => {
                            let summary = tool_summary(&block);
                            if let Some(id) = text(&block, "id") {
                                locked(&self.inner).tools.insert(id, summary.clone());
                            }
                            events.push(Event::new("tool", summary));
                        }
                        _ => {}
                    }
                }
            }
            Some("user") => {
                for block in blocks() {
                    if block.get("type").and_then(Value::as_str) != Some("tool_result") {
                        continue;
                    }
                    let id = text(&block, "tool_use_id").unwrap_or_default();
                    let summary = locked(&self.inner).tools.get(&id).cloned();
                    let mut event = Event::new("tool", summary.unwrap_or_else(|| "tool".into()));
                    event.suffix = match block.get("is_error").and_then(Value::as_bool) {
                        Some(true) => ": failed",
                        _ => ": ok",
                    };
                    events.push(event);
                }
            }
            Some("result") => {
                let subtype = text(&Value::Object(line.clone()), "subtype").unwrap_or_default();
                let mut event = Event::new("result", format!("result: {subtype}"));
                event.text = line
                    .get("result")
                    .and_then(Value::as_str)
                    .filter(|t| !t.trim().is_empty())
                    .map(str::to_owned);
                events.push(event);
            }
            _ => {}
        }
        for event in events {
            self.write(event);
        }
    }

    /// Writes `session_end` with `result` and closes the file in the same step, under the
    /// session's lock, so that no line ever follows it; after the end nothing is written.
    pub(crate) fn end(&self, result: &'static str) {
        let mut event = Event::new(
            "session_end",
            format!("{} session ended: {result}", self.role),
        );
        event.result = Some(result);
        self.write(event);
    }

    /// Masks, cuts and appends one event under the item's lock, with the next `seq`.
    fn write(&self, event: Event) {
        let masked = mask(&event.summary, &self.secrets);
        let one_line = masked.split_whitespace().collect::<Vec<_>>().join(" ");
        let (mut summary, mut truncated) =
            cut(&one_line, SUMMARY_CHARS.saturating_sub(event.suffix.len()));
        summary.push_str(event.suffix);
        let text = event.text.map(|text| {
            let (text, cut_text) = cut(&mask(&text, &self.secrets), TEXT_CHARS);
            truncated |= cut_text;
            text
        });
        let mut last = locked(&self.item);
        let mut inner = locked(&self.inner);
        let Some(writer) = inner.writer.as_mut() else {
            return;
        };
        let seq = last.unwrap_or(0) + 1;
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let mut object = Map::new();
        object.insert("seq".into(), seq.into());
        object.insert(
            "at".into(),
            Timestamp::from_unix_millis(millis).to_string().into(),
        );
        object.insert("role".into(), self.role.clone().into());
        object.insert("agent".into(), self.agent.into());
        object.insert(
            "model".into(),
            self.model.clone().map_or(Value::Null, Value::from),
        );
        object.insert("kind".into(), event.kind.into());
        object.insert("summary".into(), summary.into());
        object.insert("truncated".into(), truncated.into());
        if let Some(text) = text {
            object.insert("text".into(), text.into());
        }
        if let Some(result) = event.result {
            object.insert("result".into(), result.into());
        }
        let Ok(mut bytes) = serde_json::to_vec(&Value::Object(object)) else {
            inner.writer = None;
            return;
        };
        bytes.push(b'\n');
        let appended = writer.append(bytes).is_ok();
        if appended {
            *last = Some(seq);
        }
        if !appended || event.kind == "session_end" {
            // `session_end` closes the writer while `inner` is still held: no line follows it.
            inner.writer = None;
        }
    }
}

/// Item 122: the event of one codex `--json` line, if any (choice 5). Never reads a command's
/// output, reasoning, usage or a thread id.
fn codex_events(line: &Map<String, Value>) -> Vec<Event> {
    let text = |v: &Value, key: &str| {
        v.get(key)
            .and_then(Value::as_str)
            .filter(|t| !t.trim().is_empty())
            .map(str::to_owned)
    };
    let message = |body: String| {
        let mut event = Event::new("message", body.clone());
        event.text = Some(body);
        event
    };
    let kind = line.get("type").and_then(Value::as_str);
    let event = match kind {
        Some("error") => {
            text(&Value::Object(line.clone()), "message").map(|m| message(format!("error: {m}")))
        }
        Some("turn.completed") => Some(Event::new("result", "result: completed".into())),
        Some("turn.failed") => {
            let mut event = Event::new("result", "result: failed".into());
            event.text = line.get("error").and_then(|e| text(e, "message"));
            Some(event)
        }
        Some(phase @ ("item.started" | "item.completed")) => {
            let completed = phase == "item.completed";
            let Some(item) = line.get("item").filter(|i| i.is_object()) else {
                return Vec::new();
            };
            let status_ok = item.get("status").and_then(Value::as_str) == Some("completed");
            let outcome = |ok: bool| if ok { ": ok" } else { ": failed" };
            match item.get("type").and_then(Value::as_str) {
                Some("agent_message") if completed => text(item, "text").map(message),
                Some("error") if completed => {
                    text(item, "message").map(|m| message(format!("error: {m}")))
                }
                Some("command_execution") => {
                    let command = item.get("command").and_then(Value::as_str).unwrap_or("");
                    let first = command.lines().next().unwrap_or("");
                    let mut event = Event::new("tool", format!("command: {first}"));
                    if completed {
                        let exit = item.get("exit_code").and_then(Value::as_i64);
                        event.suffix = outcome(status_ok && exit == Some(0));
                    }
                    Some(event)
                }
                Some("file_change") => {
                    let changes = item
                        .get("changes")
                        .and_then(Value::as_array)
                        .map(|changes| {
                            changes
                                .iter()
                                .map(|change| {
                                    let field =
                                        |k| change.get(k).and_then(Value::as_str).unwrap_or("");
                                    format!("{} {}", field("kind"), field("path"))
                                })
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default();
                    let mut event = Event::new("tool", format!("file_change: {changes}"));
                    if completed {
                        event.suffix = outcome(status_ok);
                    }
                    Some(event)
                }
                _ => None,
            }
        }
        _ => None,
    };
    event.into_iter().collect()
}

/// `<name>[: <field>]` of a `tool_use` block (choice 9).
fn tool_summary(block: &Value) -> String {
    let name = block.get("name").and_then(Value::as_str).unwrap_or("tool");
    let field = match name {
        "Bash" => "command",
        "Read" | "Write" | "Edit" | "MultiEdit" => "file_path",
        "NotebookEdit" => "notebook_path",
        "Glob" | "Grep" => "pattern",
        "Task" | "Agent" => "description",
        _ => "",
    };
    let value = block
        .get("input")
        .and_then(|input| input.get(field))
        .and_then(Value::as_str)
        .and_then(|v| {
            if name == "Bash" {
                v.lines().next()
            } else {
                Some(v)
            }
        });
    match value {
        Some(value) => format!("{name}: {value}"),
        None => name.to_owned(),
    }
}

/// Item 117: the most bytes the reader reads of one events file (L5).
const READ_CAP: u64 = 4 * EVENTS_CAP as u64;

/// Item 117: a session of an item's kept events, as [`ItemEvents::read`] returns it.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionSeen {
    /// The `<n>` of its file `<n>-<role>.jsonl`.
    pub session: u64,
    /// The `role`, `agent` and `model` of its first kept event.
    pub role: String,
    pub agent: String,
    pub model: Option<String>,
    /// The `at` of its first kept event.
    pub first_at: String,
    /// Its `session_end` is among the kept events.
    pub ended: bool,
}

/// Item 117: a page of an item's kept events, as [`ItemEvents::read`] returns it.
#[derive(Debug, Clone, PartialEq)]
pub struct EventPage {
    /// Each event as its line holds it, with only the keys of the event shape, and `session`,
    /// the `<n>` of the file it was read from.
    pub events: Vec<Value>,
    /// Kept events follow the last one of `events`.
    pub more: bool,
    /// The first event's `seq` when the events between the cursor and it are no longer kept.
    pub dropped_before: Option<u64>,
    /// The cursor the page was read after: `after`, or 0 when `after` is past the highest
    /// kept `seq` (the item's history started again).
    pub after: u64,
    /// Every session of the kept events the page was read from, by `session`, whatever the
    /// page holds.
    pub sessions: Vec<SessionSeen>,
}

fn unreadable(detail: String) -> shipmaster_core::ToolError {
    shipmaster_core::ToolError::Failed {
        what: "item events".into(),
        detail,
    }
}

/// Item 117 choice 10: the kept form of one line, without `session`; `None` when skipped.
fn kept_line(line: &[u8]) -> Option<(u64, Map<String, Value>)> {
    let Ok(Value::Object(object)) = serde_json::from_slice::<Value>(line) else {
        return None;
    };
    let seq = object
        .get("seq")
        .and_then(Value::as_u64)
        .filter(|s| *s >= 1)?;
    let mut kept = Map::new();
    for key in ["at", "role", "agent", "kind", "summary"] {
        kept.insert(
            key.into(),
            object.get(key).filter(|v| v.is_string())?.clone(),
        );
    }
    kept.insert("seq".into(), seq.into());
    kept.insert(
        "truncated".into(),
        object.get("truncated").filter(|v| v.is_boolean())?.clone(),
    );
    kept.insert(
        "model".into(),
        object
            .get("model")
            .filter(|v| v.is_string() || v.is_null())?
            .clone(),
    );
    for key in ["text", "result"] {
        match object.get(key) {
            None => {}
            Some(value @ Value::String(_)) => {
                kept.insert(key.into(), value.clone());
            }
            Some(_) => return None,
        }
    }
    Some((seq, kept))
}

impl ItemEvents {
    /// Item 117: the item's folder checked as choice 11 says; `None` when it is missing.
    fn listing(&self) -> Result<Option<fs::ReadDir>, shipmaster_core::ToolError> {
        let key = &self.key;
        if key.is_empty() || key.contains(['/', '\\']) || key.starts_with('.') {
            return Ok(None);
        }
        let dir = self.dir();
        for path in [self.folder.join("events"), dir.clone()] {
            let shown = path.display();
            match fs::symlink_metadata(&path) {
                Ok(meta) if meta.file_type().is_symlink() => {
                    return Err(unreadable(format!("{shown} is a symlink")));
                }
                Ok(meta) if !meta.is_dir() => {
                    return Err(unreadable(format!("{shown} is not a folder")));
                }
                Ok(_) => {}
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(unreadable(format!("cannot read {shown}: {e}"))),
            }
        }
        match fs::read_dir(&dir) {
            Ok(entries) => Ok(Some(entries)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(unreadable(format!("cannot list {}: {e}", dir.display()))),
        }
    }

    /// Item 117: one scan of the item's kept events by `seq`, each with its file's `<n>`;
    /// the first line of a `seq` in `<n>` order, then line order, wins.
    fn scan(
        &self,
    ) -> Result<std::collections::BTreeMap<u64, (u64, Value)>, shipmaster_core::ToolError> {
        let mut found = std::collections::BTreeMap::new();
        let Some(entries) = self.listing()? else {
            return Ok(found);
        };
        let mut names: Vec<(u64, String)> = entries
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|name| session_number(&name, false).map(|n| (n, name)))
            .collect();
        names.sort();
        let dir = self.dir();
        for (n, name) in names {
            let Ok(file) = links::open(OpenOptions::new().read(true), &dir, &name, FLAGS) else {
                continue;
            };
            let mut bytes = Vec::new();
            if !file.metadata().is_ok_and(|m| m.is_file())
                || file.take(READ_CAP).read_to_end(&mut bytes).is_err()
            {
                continue;
            }
            // The text after the last newline is a line still being written.
            let whole = bytes
                .iter()
                .rposition(|b| *b == b'\n')
                .map_or(&bytes[..0], |end| &bytes[..end]);
            for line in whole.split(|b| *b == b'\n') {
                if let Some((seq, mut kept)) = kept_line(line) {
                    found.entry(seq).or_insert_with(|| {
                        kept.insert("session".into(), n.into());
                        (n, Value::Object(kept))
                    });
                }
            }
        }
        Ok(found)
    }

    /// Item 117: the kept events with `seq` above `after`, at most `limit` (1 or more), in
    /// `seq` order and with no gap inside the page (choice 6 of item 117), and the sessions
    /// they show. Missing folders give no events; a linked or unlistable folder is an error.
    pub fn read(&self, after: u64, limit: usize) -> Result<EventPage, shipmaster_core::ToolError> {
        // Choice 7: only the events up to the first scan's highest `seq`, from the second.
        let highest = self.scan()?.keys().next_back().copied().unwrap_or(0);
        let kept: Vec<(u64, u64, Value)> = self
            .scan()?
            .into_iter()
            .take_while(|(seq, _)| *seq <= highest)
            .map(|(seq, (n, event))| (seq, n, event))
            .collect();
        let after = if after > highest { 0 } else { after };
        let mut sessions: Vec<SessionSeen> = Vec::new();
        for (_, n, event) in &kept {
            let text = |key: &str| event.get(key).and_then(Value::as_str).unwrap_or("");
            let ended = text("kind") == "session_end";
            match sessions.iter_mut().find(|s| s.session == *n) {
                Some(seen) => seen.ended |= ended,
                None => sessions.push(SessionSeen {
                    session: *n,
                    role: text("role").into(),
                    agent: text("agent").into(),
                    model: event
                        .get("model")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    first_at: text("at").into(),
                    ended,
                }),
            }
        }
        sessions.sort_by_key(|s| s.session);
        let mut rest = kept
            .into_iter()
            .filter(|(seq, _, _)| *seq > after)
            .peekable();
        let dropped_before = rest
            .peek()
            .map(|(seq, _, _)| *seq)
            .filter(|seq| *seq > after + 1);
        let mut events = Vec::new();
        let mut last = None;
        while let Some((seq, _, _)) = rest.peek() {
            let joins = last.is_none_or(|last: u64| *seq == last + 1);
            if events.len() >= limit.max(1) || !joins {
                break;
            }
            last = Some(*seq);
            if let Some((_, _, event)) = rest.next() {
                events.push(event);
            }
        }
        Ok(EventPage {
            events,
            more: rest.peek().is_some(),
            dropped_before,
            after,
            sessions,
        })
    }
}
