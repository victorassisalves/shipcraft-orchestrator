//! Item 139: the end of what `shipcraft check` printed on stderr when its lock stays open,
//! cleaned for a log and masked before any cut (choice 9), and the masked text of its errors.
use shipmaster_core::LockCheck;
use shipmaster_core::mask::{MASK, mask, secret_name};

/// The line Shipcraft prints before each suite's command; it labels that suite's part.
const LABEL: &str = "shipcraft: running the suite";
/// The line Shipcraft prints last when it cut a command's output.
const CUT: &str = "shipcraft: output cut:";
/// The most lines kept of each part.
const LINES: usize = 41;
/// The most bytes of a kept line.
const LINE_BYTES: usize = 400;
/// The most parts kept.
const PARTS: usize = 4;

/// The values of shipmaster's own variables with a secret name, each whole and line by line.
pub(crate) fn secrets() -> Vec<String> {
    let mut secrets = Vec::new();
    for (name, value) in std::env::vars_os() {
        let (Some(name), Some(value)) = (name.to_str(), value.to_str()) else {
            continue;
        };
        if !secret_name(name) {
            continue;
        }
        secrets.extend(
            value
                .split(['\n', '\r'])
                .filter(|line| !line.is_empty() && *line != value)
                .map(str::to_owned),
        );
        secrets.push(value.to_owned());
    }
    secrets
}

/// `text` as a log shows it: escape sequences and control characters but tab, line feed and
/// carriage return dropped, so that no code inside a secret hides it from the mask.
pub(crate) fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let ends_line = |c: &char| *c == '\n' || *c == '\r';
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            if matches!(c, '\t' | '\n' | '\r') || !c.is_control() {
                out.push(c);
            }
            continue;
        }
        match chars.peek().copied() {
            Some('[') => {
                chars.next();
                while let Some(next) = chars.next_if(|n| !ends_line(n)) {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            Some(']' | 'P' | 'X' | '^' | '_') => {
                chars.next();
                while let Some(next) = chars.next_if(|n| !ends_line(n)) {
                    if next == '\u{7}' || (next == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
                        break;
                    }
                }
            }
            _ => {
                while chars.next_if(|n| (' '..='/').contains(n)).is_some() {}
                chars.next_if(|n| !ends_line(n));
            }
        }
    }
    out
}

/// `line` cut to at most [`LINE_BYTES`] bytes, at a character's boundary.
fn cut(line: &str) -> String {
    let mut at = line.len().min(LINE_BYTES);
    while !line.is_char_boundary(at) {
        at -= 1;
    }
    line.get(..at).unwrap_or_default().to_owned()
}

/// The N of Shipcraft's `output cut` line: "the last N line(s)".
fn cut_count(line: &str) -> Option<usize> {
    let line = line.trim_end_matches('\r');
    if !line.starts_with(CUT) {
        return None;
    }
    let rest = line.get(line.find("the last ")? + "the last ".len()..)?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if !rest.get(digits..)?.starts_with(" line") {
        return None;
    }
    rest.get(..digits)?.parse().ok()
}

/// Step 3's seam: when Shipcraft cut the output, the line before its last N lines and the
/// first of them can be two halves of one line; if the two joined hold something the mask
/// catches, one [`MASK`] takes their place. N counts line feeds only.
fn seam(lines: &mut Vec<String>, secrets: &[String]) {
    let Some(last) = lines.iter().rposition(|line| !line.trim().is_empty()) else {
        return;
    };
    let Some(n) = cut_count(&lines[last]).filter(|n| *n > 0) else {
        return;
    };
    let Some(before) = last.checked_sub(n + 1) else {
        return;
    };
    let first = before + 1;
    let head = lines[before].rsplit('\r').next().unwrap_or_default();
    let tail = lines[first].split('\r').next().unwrap_or_default();
    let joined = format!("{head}{tail}");
    if mask(&joined, secrets) == joined {
        return;
    }
    let kept = lines[before].len() - head.len();
    let rest = lines[first]
        .get(tail.len()..)
        .unwrap_or_default()
        .to_owned();
    let start = lines[before].get(..kept).unwrap_or_default().to_owned();
    lines[before] = format!("{start}{MASK}{rest}");
    lines.remove(first);
}

/// One suite's part of the output: its label line and its text's lines (split at line feeds).
struct Part {
    label: Option<String>,
    lines: Vec<String>,
}

/// Steps 2 to 4 for one part: the seam, the mask on the whole, then the lines kept.
fn part_lines(mut lines: Vec<String>, secrets: &[String]) -> Vec<String> {
    seam(&mut lines, secrets);
    let masked = mask(&lines.join("\n"), secrets).replace("\r\n", "\n");
    let all: Vec<&str> = masked.split(['\n', '\r']).collect();
    let start = all.iter().position(|line| !line.trim().is_empty());
    let end = all.iter().rposition(|line| !line.trim().is_empty());
    let (Some(start), Some(end)) = (start, end) else {
        return Vec::new();
    };
    let shown = &all[start..=end];
    shown[shown.len().saturating_sub(LINES)..]
        .iter()
        .map(|line| cut(line))
        .collect()
}

/// The answer for a "stays open" verdict: `StillFails` with what stderr shows, or
/// `StaysOpen` when nothing is left to show.
pub(crate) fn stays_open(lock: String, stderr: &[u8]) -> LockCheck {
    let text = clean(&String::from_utf8_lossy(stderr));
    let secrets = secrets();
    let mut parts = vec![Part {
        label: None,
        lines: Vec::new(),
    }];
    for line in text.split('\n') {
        let bare = line.strip_suffix('\r').unwrap_or(line);
        if bare.starts_with(LABEL) {
            match parts.as_mut_slice() {
                [only] if only.label.is_none() => only.label = Some(bare.to_owned()),
                _ => parts.push(Part {
                    label: Some(bare.to_owned()),
                    lines: Vec::new(),
                }),
            }
        } else if let Some(part) = parts.last_mut() {
            part.lines.push(line.to_owned());
        }
    }
    let shown: Vec<(Option<String>, Vec<String>)> = parts
        .into_iter()
        .map(|part| (part.label, part_lines(part.lines, &secrets)))
        .filter(|(_, lines)| !lines.is_empty())
        .collect();
    let shown = &shown[shown.len().saturating_sub(PARTS)..];
    let labelled = shown.len() >= 2;
    let mut output = Vec::new();
    for (label, lines) in shown {
        if let Some(label) = label.as_deref().filter(|_| labelled) {
            output.push(cut(&mask(label, &secrets)));
        }
        output.extend(lines.iter().cloned());
    }
    if output.is_empty() {
        LockCheck::StaysOpen { lock }
    } else {
        LockCheck::StillFails { lock, output }
    }
}

/// Text that an error of `check` copies: cleaned and masked.
pub(crate) fn masked(text: &str) -> String {
    mask(&clean(text), &secrets())
}

/// Stderr cleaned and masked line by line, for a refusal: a carriage return ends a line for
/// the mask and then becomes a space, so the refusal keeps its lines.
pub(crate) fn masked_lines(stderr: &str) -> String {
    let secrets = secrets();
    clean(stderr)
        .split('\n')
        .map(|line| mask(line.strip_suffix('\r').unwrap_or(line), &secrets).replace('\r', " "))
        .collect::<Vec<_>>()
        .join("\n")
}
