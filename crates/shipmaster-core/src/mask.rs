//! Item 139 (choice 8): the one mask of the workspace. Session events (item 116) and the end
//! of what `shipcraft check` printed both go through it. It is string code: no input, no
//! output. Masking by pattern cannot promise to catch every secret (item 139, L3).

/// What stands in place of a masked secret.
pub const MASK: &str = "[masked]";

/// The words that make a name a secret's, in any case.
const SECRET_WORDS: [&str; 8] = [
    "KEY",
    "TOKEN",
    "SECRET",
    "PASSWORD",
    "PASSWD",
    "CREDENTIAL",
    "AUTH",
    "PASSPHRASE",
];
/// The prefixes of a token-like run of at least 16 characters (rule 4).
const TOKEN_PREFIXES: [&str; 16] = [
    "sk-",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xoxs-",
    "AKIA",
    "AIza",
    "ASIA",
    "dop_v1_",
];
/// The words after a name that stand for a scheme, and not for the secret (rule 5).
const SCHEMES: [&str; 3] = ["bearer", "basic", "token"];
/// The marks of YAML that stand before a value (rule 5).
const YAML_MARKS: [&str; 5] = ["|", "|-", "|+", "-", "+"];
/// How far a bracket in a value may close (rule 5).
const BRACKET_REACH: usize = 4096;

/// Whether `name` holds a secret word, ignoring case.
pub fn secret_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    SECRET_WORDS.iter().any(|word| upper.contains(word))
        || upper.ends_with("_PASS")
        || upper.ends_with("_PWD")
}

/// `text` with every match of the mask's rules replaced by [`MASK`]: rules 1 and 2 on the
/// text as given, then rules 3, 4 and 5, each on the result of the one before.
pub fn mask(text: &str, secrets: &[String]) -> String {
    let mut ranges = given(text, secrets);
    ranges.extend(keys(text));
    let text = replace(text, ranges);
    let text = replace(&text, urls(&text));
    let text = replace(&text, tokens(&text));
    replace(&text, values(&text))
}

/// `text` with each range replaced by [`MASK`]; ranges that overlap become one.
fn replace(text: &str, mut ranges: Vec<(usize, usize)>) -> String {
    ranges.retain(|(start, end)| start < end);
    if ranges.is_empty() {
        return text.to_owned();
    }
    ranges.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        match merged.last_mut() {
            Some(last) if start < last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (start, end) in merged {
        out.push_str(text.get(copied..start).unwrap_or_default());
        out.push_str(MASK);
        copied = end;
    }
    out.push_str(text.get(copied..).unwrap_or_default());
    out
}

/// Rule 1: each given value of at least 8 characters, wherever it stands.
fn given(text: &str, secrets: &[String]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    for secret in secrets.iter().filter(|s| s.chars().count() >= 8) {
        let mut from = 0;
        while let Some(at) = text.get(from..).and_then(|rest| rest.find(secret.as_str())) {
            let start = from + at;
            ranges.push((start, start + secret.len()));
            let step = text
                .get(start..)
                .and_then(|rest| rest.chars().next())
                .map_or(1, char::len_utf8);
            from = start + step;
        }
    }
    ranges
}

/// A private key's BEGIN (`true`) or END line at `at`: its end, past the closing dashes.
fn key_marker(text: &str, at: usize) -> Option<(bool, usize)> {
    let rest = text.get(at..)?;
    let (begin, after) = if rest.starts_with("-----BEGIN") {
        (true, "-----BEGIN".len())
    } else if rest.starts_with("-----END") {
        (false, "-----END".len())
    } else {
        return None;
    };
    let line = rest.find(['\n', '\r']).unwrap_or(rest.len());
    let close = after + rest.get(after..line)?.find("-----")?;
    rest.get(after..close)?
        .contains("PRIVATE KEY")
        .then_some((begin, at + close + "-----".len()))
}

/// Rule 2: a private key from its BEGIN to its END; with no END, to the end of the text; an
/// END with no BEGIN before it, from the END before it or from the start of the text.
fn keys(text: &str) -> Vec<(usize, usize)> {
    let mut markers: Vec<(usize, bool, usize)> = text
        .match_indices("-----BEGIN")
        .chain(text.match_indices("-----END"))
        .filter_map(|(at, _)| key_marker(text, at).map(|(begin, end)| (at, begin, end)))
        .collect();
    markers.sort_unstable();
    let mut ranges = Vec::new();
    let (mut open, mut last_end): (Option<usize>, Option<usize>) = (None, None);
    for (at, begin, end) in markers {
        if begin {
            open = open.or(Some(at));
        } else {
            ranges.push((open.take().or(last_end).unwrap_or(0), end));
            last_end = Some(at);
        }
    }
    if let Some(start) = open {
        ranges.push((start, text.len()));
    }
    ranges
}

/// Rule 3: in a URL, what stands between `://` and the last `@` of its authority.
fn urls(text: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    for (at, _) in text.match_indices("://") {
        let from = at + "://".len();
        let rest = text.get(from..).unwrap_or_default();
        let stop = rest
            .find(|c: char| {
                matches!(c, '/' | '?' | '#' | '"' | '\'' | '<' | '>') || c.is_whitespace()
            })
            .unwrap_or(rest.len());
        if let Some(user) = rest.get(..stop).and_then(|authority| authority.rfind('@'))
            && user > 0
        {
            ranges.push((from, from + user));
        }
    }
    ranges
}

fn run_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

/// The end of the run of `A-Z a-z 0-9 _ -` starting at `from`.
fn run_end(bytes: &[u8], from: usize) -> usize {
    bytes
        .get(from..)
        .and_then(|rest| rest.iter().position(|byte| !run_byte(*byte)))
        .map_or(bytes.len(), |n| from + n)
}

/// The start of each run: a run byte whose byte before is not one.
fn run_starts(bytes: &[u8]) -> impl Iterator<Item = usize> + '_ {
    (0..bytes.len()).filter(move |&at| run_byte(bytes[at]) && (at == 0 || !run_byte(bytes[at - 1])))
}

/// Rule 4: token-like runs.
fn tokens(text: &str) -> Vec<(usize, usize)> {
    let bytes = text.as_bytes();
    run_starts(bytes)
        .filter_map(|at| {
            let end = run_end(bytes, at);
            let run = text.get(at..end)?;
            let mixed = run.len() >= 32
                && run.bytes().any(|b| b.is_ascii_uppercase())
                && run.bytes().any(|b| b.is_ascii_lowercase())
                && run.bytes().any(|b| b.is_ascii_digit());
            let prefixed = run.len() >= 16 && TOKEN_PREFIXES.iter().any(|p| run.starts_with(p));
            (mixed || prefixed).then_some((at, end))
        })
        .collect()
}

fn is_quote(byte: u8) -> bool {
    byte == b'"' || byte == b'\''
}

fn line_break(byte: u8) -> bool {
    byte == b'\n' || byte == b'\r'
}

/// The end of a sign after a name that ends at `from`: white space, quotes, backslashes and
/// a `]` may stand before it; a sign is made of `= : ! >` with a `=` or a `:`, and one that
/// starts with `::` is a path.
fn sign(bytes: &[u8], from: usize) -> Option<usize> {
    let mut at = from;
    while bytes
        .get(at)
        .is_some_and(|b| b.is_ascii_whitespace() || is_quote(*b) || *b == b'\\' || *b == b']')
    {
        at += 1;
    }
    let start = at;
    while bytes
        .get(at)
        .is_some_and(|b| matches!(b, b'=' | b':' | b'!' | b'>'))
    {
        at += 1;
    }
    let sign = bytes.get(start..at)?;
    let real = sign.iter().any(|b| *b == b'=' || *b == b':') && !sign.starts_with(b"::");
    real.then_some(at)
}

/// The quote that closes the one at `open`, on its line; a quote after a backslash does not.
fn closing_quote(bytes: &[u8], open: usize) -> Option<usize> {
    let quote = *bytes.get(open)?;
    let mut at = open + 1;
    while let Some(&byte) = bytes.get(at) {
        if line_break(byte) {
            return None;
        }
        if byte == b'\\' && bytes.get(at + 1).is_some_and(|b| !line_break(*b)) {
            at += 2;
            continue;
        }
        if byte == quote {
            return Some(at);
        }
        at += 1;
    }
    None
}

/// The start of the `\"` (or `\'`) that closes a value opened by one, on its line.
fn closing_escaped(bytes: &[u8], from: usize, quote: u8) -> Option<usize> {
    let mut at = from;
    while let Some(&byte) = bytes.get(at) {
        if line_break(byte) {
            return None;
        }
        if byte == b'\\' && bytes.get(at + 1) == Some(&quote) {
            return Some(at);
        }
        at += 1;
    }
    None
}

/// The bracket that closes the one at `open`, within [`BRACKET_REACH`] bytes; brackets in
/// quotes do not count.
fn closing_bracket(bytes: &[u8], open: usize) -> Option<usize> {
    let limit = (open + BRACKET_REACH).min(bytes.len());
    let mut depth = 0usize;
    let mut at = open;
    while at < limit {
        match bytes[at] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(at);
                }
            }
            b'"' | b'\'' => {
                if let Some(close) = closing_quote(bytes, at) {
                    at = close;
                }
            }
            _ => {}
        }
        at += 1;
    }
    None
}

/// The end of a value that no quote opens, starting at `from`.
fn bare_end(bytes: &[u8], from: usize) -> usize {
    let enclosing = enclosing_opener(bytes, from);
    let mut at = from;
    while let Some(&byte) = bytes.get(at) {
        if byte.is_ascii_whitespace() || byte == b',' || byte == b';' {
            break;
        }
        if byte == b'&' && !(at == from && bytes.get(at + 1).is_some_and(|b| is_quote(*b))) {
            break;
        }
        if is_quote(byte) {
            let before = bytes.get(from..at).unwrap_or_default();
            let after_sign = before.last().is_some_and(|b| b"([{#$@&".contains(b));
            let prefix = !before.is_empty() && before.iter().all(|b| b"bBrRuUfFcClL#".contains(b));
            match closing_quote(bytes, at).filter(|_| after_sign || prefix) {
                Some(close) => {
                    at = close + 1;
                    continue;
                }
                None => break,
            }
        }
        if matches!(byte, b'(' | b'[' | b'{')
            && let Some(close) = closing_bracket(bytes, at)
        {
            at = close + 1;
            continue;
        }
        if enclosing.is_some_and(|open| closes(open, byte)) {
            break;
        }
        at += 1;
    }
    at
}

/// Whether `close` is the closing bracket of `open`.
fn closes(open: u8, close: u8) -> bool {
    matches!((open, close), (b'(', b')') | (b'[', b']') | (b'{', b'}'))
}

/// The innermost bracket opened on the line before `from` that has not closed by then.
/// A closing bracket ends a value only when it closes that one: `map[auth:[Bearer x]]`
/// ends at its last `]`, while `password=)hunter2` is masked whole. Brackets in quotes that
/// close before `from` do not count: `message="(" password=)hunter2` is masked whole too.
fn enclosing_opener(bytes: &[u8], from: usize) -> Option<u8> {
    let before = bytes.get(..from).unwrap_or_default();
    let mut at = before
        .iter()
        .rposition(|b| *b == b'\n' || *b == b'\r')
        .map_or(0, |at| at + 1);
    let mut open = Vec::new();
    while let Some(&byte) = before.get(at) {
        match byte {
            b'(' | b'[' | b'{' => open.push(byte),
            b')' | b']' | b'}' if open.last().is_some_and(|top| closes(*top, byte)) => {
                open.pop();
            }
            b'"' | b'\'' => {
                if let Some(close) = closing_quote(bytes, at).filter(|close| *close < from) {
                    at = close;
                }
            }
            _ => {}
        }
        at += 1;
    }
    open.last().copied()
}

/// A value found by rule 5.
struct Value {
    start: usize,
    end: usize,
    quoted: bool,
}

/// The value that starts at or after `from`: white space, line breaks and backslashes may
/// stand before it; a quote that closes on its line opens a value masked whole up to it.
fn value_at(bytes: &[u8], from: usize) -> Option<Value> {
    let mut at = from;
    loop {
        let skipped = at;
        while bytes
            .get(at)
            .is_some_and(|b| b.is_ascii_whitespace() || *b == b'\\')
        {
            at += 1;
        }
        let byte = *bytes.get(at)?;
        if !is_quote(byte) {
            let end = bare_end(bytes, at);
            return (end > at).then_some(Value {
                start: at,
                end,
                quoted: false,
            });
        }
        let escaped = at > skipped && bytes[at - 1] == b'\\';
        let close = if escaped {
            closing_escaped(bytes, at + 1, byte)
        } else {
            closing_quote(bytes, at)
        };
        match close {
            Some(close) if close > at + 1 => {
                return Some(Value {
                    start: at + 1,
                    end: close,
                    quoted: true,
                });
            }
            // An empty value: the one after it is taken.
            Some(close) => at = close + if escaped { 2 } else { 1 },
            // A quote that does not close on its line opens nothing.
            None => at += 1,
        }
    }
}

/// Rule 5: the value after `Bearer` and white space, or after a secret name and a sign.
fn values(text: &str) -> Vec<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut ranges = Vec::new();
    for at in run_starts(bytes) {
        let end = run_end(bytes, at);
        let word = text.get(at..end).unwrap_or_default();
        if word == "Bearer" && bytes.get(end).is_some_and(u8::is_ascii_whitespace) {
            if let Some(value) = value_at(bytes, end) {
                ranges.push((value.start, value.end));
            }
        } else if secret_name(word)
            && let Some(sign_end) = sign(bytes, end)
            && let Some(value) = value_at(bytes, sign_end)
        {
            named_value(text, word, value, &mut ranges);
        }
    }
    ranges
}

/// The ranges of a secret name's value: a scheme's word or a mark of YAML may stand first.
fn named_value(text: &str, name: &str, value: Value, ranges: &mut Vec<(usize, usize)>) {
    let bytes = text.as_bytes();
    let word = text.get(value.start..value.end).unwrap_or_default();
    let scheme = SCHEMES.iter().any(|s| word.eq_ignore_ascii_case(s));
    let kept = word == "Bearer" || (scheme && name.to_ascii_uppercase().contains("AUTH"));
    let yaml = YAML_MARKS.contains(&word);
    // The word stands alone: white space or the end after it, and no sign.
    let alone = bytes.get(value.end).is_none_or(|b| b.is_ascii_whitespace());
    if !value.quoted && (scheme || yaml) && alone && sign(bytes, value.end).is_none() {
        if !kept && !yaml {
            ranges.push((value.start, value.end));
        }
        if let Some(next) = value_at(bytes, value.end) {
            ranges.push((next.start, next.end));
        }
        return;
    }
    ranges.push((value.start, value.end));
}
