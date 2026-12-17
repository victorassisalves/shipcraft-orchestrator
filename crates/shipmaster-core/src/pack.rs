//! Item 018: a session's context pack, its version, and the ports that read and keep it.
use crate::*;
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PackKind {
    Red,
    Green,
    Mechanical,
    Fix,
}
impl PackKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Green => "green",
            Self::Mechanical => "mechanical",
            Self::Fix => "fix",
        }
    }
}
pub const PACK_MAX_BYTES: usize = 120_000;

/// The first 12 lowercase hex digits of the SHA-256 of some bytes (choice 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PackVersion {
    digits: [u8; 12],
}
impl PackVersion {
    pub fn of(bytes: &[u8]) -> Self {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let hash = sha256(bytes);
        let mut digits = [0u8; 12];
        for (i, byte) in hash.iter().take(6).enumerate() {
            digits[2 * i] = HEX[usize::from(byte >> 4)];
            digits[2 * i + 1] = HEX[usize::from(byte & 0x0f)];
        }
        Self { digits }
    }
    /// The 12 digits.
    pub fn as_str(&self) -> &str {
        // Always ASCII hex digits.
        std::str::from_utf8(&self.digits).unwrap_or_default()
    }
}
impl std::fmt::Display for PackVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// SHA-256 (FIPS 180-4) of `bytes`.
pub(crate) fn sha256(bytes: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bits = (bytes.len() as u64).wrapping_mul(8);
    let mut tail = bytes[bytes.len() - bytes.len() % 64..].to_vec();
    tail.push(0x80);
    while tail.len() % 64 != 56 {
        tail.push(0);
    }
    tail.extend_from_slice(&bits.to_be_bytes());
    let whole = &bytes[..bytes.len() - bytes.len() % 64];
    for block in whole
        .as_chunks::<64>()
        .0
        .iter()
        .chain(tail.as_chunks::<64>().0)
    {
        let mut w = [0u32; 64];
        for (i, word) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*word);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// The line between a pack's stable part and its attempt's part (choice 4).
const BOUNDARY: &str =
    "===== end of the stable part of this pack; this attempt's part follows =====";
/// The brief line of a session with no brief.
const NO_BRIEF: &str =
    "No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock.";
const RULES_PATH: &str = "AGENTS.md";
const BLUEPRINT_PATH: &str = "architecture/blueprint.toml";
const RED_BRIEF_PATH: &str = ".shipcraft/briefs/red.md";
const GREEN_BRIEF_PATH: &str = ".shipcraft/briefs/green.md";

/// A session's context pack, in the order under Behavior. Pure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    kind: PackKind,
    item: ItemSpec,
    item_path: String,
    rules: Option<String>,
    blueprint: Option<String>,
    brief: Option<String>,
    env_names: Vec<String>,
    red: Option<(String, Option<Sha>)>,
    fix: Option<(FixEvidence, u8, u8)>,
    green_report: Option<String>,
    wrong_test: bool,
    repair: Option<(String, Option<Sha>)>,
}
impl Pack {
    /// `item_path`: the item file, as the caller shows it.
    pub fn new(kind: PackKind, item: &ItemSpec, item_path: &str) -> Self {
        Self {
            kind,
            item: item.clone(),
            item_path: item_path.into(),
            rules: None,
            blueprint: None,
            brief: None,
            env_names: vec![],
            red: None,
            fix: None,
            green_report: None,
            wrong_test: false,
            repair: None,
        }
    }
    /// AGENTS.md's text, as read.
    pub fn with_rules(mut self, text: &str) -> Self {
        self.rules = Some(text.into());
        self
    }
    /// architecture/blueprint.toml's text, as read.
    pub fn with_blueprint(mut self, text: &str) -> Self {
        self.blueprint = Some(text.into());
        self
    }
    /// The phase brief's text, as read: red.md for Red, green.md for Green and Fix; ignored
    /// for Mechanical.
    pub fn with_brief(mut self, text: &str) -> Self {
        self.brief = Some(text.into());
        self
    }
    /// Names only, as `PhasePrompt::with_env_names`: each cut at its first `=`, empty ones
    /// dropped, sorted, each once.
    pub fn with_env_names(mut self, names: &[&str]) -> Self {
        let mut names: Vec<String> = names
            .iter()
            .map(|entry| entry.split_once('=').map_or(*entry, |(name, _)| name))
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect();
        names.sort();
        names.dedup();
        self.env_names = names;
        self
    }
    /// Green only: the open lock and the RED commit (`None`: HEAD).
    pub fn with_red(mut self, lock: &str, commit: Option<Sha>) -> Self {
        self.red = Some((lock.into(), commit));
        self
    }
    /// Fix only: the round's evidence, round and cap.
    pub fn with_fix(mut self, evidence: &FixEvidence, round: u8, cap: u8) -> Self {
        self.fix = Some((evidence.clone(), round, cap));
        self
    }
    /// Red only: the GREEN's report in a wrong-test repair (its report half; Limits).
    pub fn with_green_report(mut self, report: &str) -> Self {
        self.green_report = Some(report.into());
        self
    }
    /// Item 038: a `Green` pack also says how to report a wrong test (item 037's three lines);
    /// no effect on another kind.
    pub fn with_wrong_test_report(mut self) -> Pack {
        if self.kind == PackKind::Green {
            self.wrong_test = true;
        }
        self
    }
    /// Item 038: a `Red` pack for a repair RED: its first line, the report block of
    /// `with_green_report`, and item 037's repair lines for `lock` and `red_commit`
    /// (`None`: HEAD); no effect on another kind.
    pub fn with_repair(mut self, lock: &str, red_commit: Option<Sha>) -> Pack {
        if self.kind == PackKind::Red {
            self.repair = Some((lock.into(), red_commit));
        }
        self
    }
    pub fn kind(&self) -> PackKind {
        self.kind
    }
    /// The prompt: `prefix()`, then the attempt's part.
    pub fn text(&self) -> String {
        let mut text = self.prefix();
        text.push_str(&self.attempt());
        text
    }
    /// The stable part as built, through the boundary line and its newline; never found by
    /// searching the text.
    pub fn prefix(&self) -> String {
        let mut lines: Vec<String> = vec![self.role_line().to_owned(), String::new()];
        lines.extend(block(RULES_PATH, self.rules.as_deref()));
        lines.push(String::new());
        lines.extend(block(BLUEPRINT_PATH, self.blueprint.as_deref()));
        lines.push(String::new());
        match self.brief_path() {
            Some(path) => lines.extend(block(path, self.brief.as_deref())),
            None => lines.push(NO_BRIEF.to_owned()),
        }
        lines.push(String::new());
        lines.push(format!("Item {}: {}", self.item.id(), self.item.title()));
        lines.push(format!("Item file: {}", self.item_path));
        lines.push(String::new());
        let interface = self.item.interface().filter(|text| !text.is_empty());
        match (self.item.lane(), interface) {
            (Lane::Mechanical, _) => lines
                .push("No frozen interface: the mechanical lane changes no behavior.".to_owned()),
            (Lane::Behavior, Some(interface)) => {
                lines.push(
                    "----- frozen interface (from the item file: the tests call it, and no phase changes it) -----"
                        .to_owned(),
                );
                lines.push(interface.to_owned());
                lines.push("----- end of frozen interface -----".to_owned());
            }
            (Lane::Behavior, None) => {
                lines.push("No frozen interface in the item file.".to_owned())
            }
        }
        lines.push(String::new());
        lines.push(BOUNDARY.to_owned());
        let mut text = lines.join("\n");
        text.push('\n');
        text
    }
    /// `PackVersion::of(text().as_bytes())`.
    pub fn version(&self) -> PackVersion {
        PackVersion::of(self.text().as_bytes())
    }
    /// (path, version) of each guide given, sorted by path; the text hashed as given.
    pub fn guides(&self) -> Vec<(String, PackVersion)> {
        let mut guides: Vec<(String, PackVersion)> = vec![];
        if let Some(text) = &self.rules {
            guides.push((RULES_PATH.to_owned(), PackVersion::of(text.as_bytes())));
        }
        if let Some(text) = &self.blueprint {
            guides.push((BLUEPRINT_PATH.to_owned(), PackVersion::of(text.as_bytes())));
        }
        if let (Some(path), Some(text)) = (self.brief_path(), &self.brief) {
            guides.push((path.to_owned(), PackVersion::of(text.as_bytes())));
        }
        guides.sort_by(|a, b| a.0.cmp(&b.0));
        guides
    }

    /// The path of the brief this pack embeds, or `None` when it has no brief block.
    fn brief_path(&self) -> Option<&'static str> {
        match self.kind {
            PackKind::Red => Some(RED_BRIEF_PATH),
            PackKind::Green => Some(GREEN_BRIEF_PATH),
            PackKind::Fix if self.brief.is_some() => Some(GREEN_BRIEF_PATH),
            _ => None,
        }
    }

    fn role_line(&self) -> &'static str {
        match self.kind {
            PackKind::Red => {
                "You are the RED session. Follow the project's rules, its blueprint and the phase brief below, for the item after them."
            }
            PackKind::Green => {
                "You are the GREEN session. Follow the project's rules, its blueprint and the phase brief below, for the item after them."
            }
            PackKind::Mechanical => {
                "You are the MECHANICAL session. Make the change the item file asks for, on AGENTS.md's mechanical lane: no RED, no GREEN and no lock."
            }
            PackKind::Fix if self.brief.is_some() => {
                "You are the FIX session, with the GREEN role. Follow the project's rules, its blueprint and the phase brief below, for the item after them."
            }
            PackKind::Fix => {
                "You are the FIX session, with the GREEN role. Follow the project's rules and its blueprint below, for the item after them."
            }
        }
    }

    /// The attempt's part, right after the boundary line's newline; no newline at the end.
    fn attempt(&self) -> String {
        use std::fmt::Write as _;
        let mut part = String::new();
        let names = if self.env_names.is_empty() {
            "none".to_owned()
        } else {
            self.env_names.join(", ")
        };
        let names = format!("Environment variables (names only): {names}");
        // `write!` into a `String` never fails.
        match self.kind {
            PackKind::Red => {
                if self.repair.is_some() {
                    let _ = writeln!(
                        part,
                        "This RED session is repairing a locked test that a GREEN session reported wrong."
                    );
                    let _ = writeln!(part);
                }
                if let Some(report) = &self.green_report {
                    let report: String = report
                        .chars()
                        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
                        .collect();
                    let report = report.trim_end_matches('\n');
                    let kept = cut(report, COMMENT_BYTES);
                    let _ = writeln!(
                        part,
                        "----- the GREEN's report: a locked test looks wrong; repair it from the item file and this report, never from GREEN code -----"
                    );
                    let _ = writeln!(part, "{kept}");
                    if kept.len() < report.len() {
                        let _ = writeln!(part, "(cut at {COMMENT_BYTES} bytes)");
                    }
                    let _ = writeln!(part, "----- end of the GREEN's report -----");
                    let _ = writeln!(part);
                }
                if let Some((lock, commit)) = &self.repair {
                    for line in repair_lines(lock, *commit) {
                        let _ = writeln!(part, "{line}");
                    }
                    let _ = writeln!(part);
                }
                if let (None, Some(fix)) = (&self.repair, self.item.shipped_fix()) {
                    let _ = writeln!(part, "{}", fix.red_line());
                    let _ = writeln!(part);
                }
                let _ = writeln!(part, "{names}");
                part.push_str("Do this phase only, and start no other session.");
            }
            PackKind::Green => {
                if let Some((lock, commit)) = &self.red {
                    match commit {
                        Some(commit) => {
                            let _ = writeln!(
                                part,
                                "Start from the RED commit {}; its lock {lock} is open, and the tests it lists are the contract.",
                                commit.as_str()
                            );
                        }
                        None => {
                            let _ = writeln!(
                                part,
                                "Start from the RED commit at HEAD; its lock {lock} is open, and the tests it lists are the contract."
                            );
                        }
                    }
                    let _ = writeln!(part);
                }
                if self.wrong_test {
                    for line in WRONG_TEST_LINES {
                        let _ = writeln!(part, "{line}");
                    }
                    let _ = writeln!(part);
                }
                let _ = writeln!(part, "{names}");
                part.push_str("Do this phase only, and start no other session.");
            }
            PackKind::Mechanical => {
                for line in [
                    "Commit the change on the checked-out branch once the tests it affects pass in one run (AGENTS.md). If you cannot commit (for example in a sandbox that denies writes under .git), leave the change in the working tree and exit; shipmaster commits it.",
                    "Never run shipcraft red and never write under .shipcraft/locks/. If the change turns out to change behavior, undo every edit so the working tree is as you found it, commit nothing, and say why.",
                    "Never push, never run shipcraft pr or shipcraft merge, and open no PR: shipmaster does that after you.",
                ] {
                    let _ = writeln!(part, "{line}");
                }
                let _ = writeln!(part);
                let _ = writeln!(part, "{names}");
                part.push_str("Do this change only, and start no other session.");
            }
            PackKind::Fix => {
                if let Some((evidence, round, cap)) = &self.fix {
                    let reason = evidence.reason();
                    let head = evidence.head();
                    let head = head.as_str();
                    let _ = writeln!(
                        part,
                        "Fix what {} reported at {head} on the checked-out branch: {} round {round} of {cap}.",
                        shown_reason(reason),
                        reason.name()
                    );
                    if self.brief.is_some() {
                        let _ = writeln!(
                            part,
                            "This is a fix after the lock closed: start from {head} on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say."
                        );
                    }
                    let _ = writeln!(part);
                    let _ = write_evidence(&mut part, evidence);
                    let _ = writeln!(part);
                }
                for line in FIX_RULES {
                    let _ = writeln!(part, "{line}");
                }
                let _ = writeln!(part);
                let _ = writeln!(part, "{names}");
                part.push_str("Do this fix only, and start no other session.");
            }
        }
        part
    }
}

/// The block of file `path` holding `text` (trailing `\n` and `\r` removed), or the line that
/// says the file is missing.
fn block(path: &str, text: Option<&str>) -> Vec<String> {
    match text {
        Some(text) => vec![
            format!("----- {path} -----"),
            text.trim_end_matches(['\n', '\r']).to_owned(),
            format!("----- end of {path} -----"),
        ],
        None => vec![format!("No {path} in the checkout.")],
    }
}

/// Port: the checkout's files a pack reads. Never gains a required method.
pub trait PackFiles {
    /// The text of the file at `path`, relative to the checkout's top folder, exactly as
    /// stored; `Ok(None)` when there is none. Only a regular file inside the checkout is
    /// read: a symbolic link or any other kind of file is refused.
    fn text(&self, path: &str) -> Result<Option<String>, ToolError>;
    /// The names the checkout's `.env` sets, in file order; never a value. `Ok(vec![])`
    /// when there is no `.env`. The same file checks as `text`.
    fn env_names(&self) -> Result<Vec<String>, ToolError>;
}
/// Port: where packs are kept. Never gains a required method.
pub trait PackStore {
    /// Writes `pack.text()` to `<common_dir>/orq/items/<item>/packs/<version>.txt` and
    /// returns that path.
    fn keep(&self, common_dir: &Path, item: &str, pack: &Pack) -> Result<PathBuf, ToolError>;
}
