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

/// `text` with every match of the mask's rules replaced by [`MASK`].
pub fn mask(text: &str, secrets: &[String]) -> String {
    replace(text, &hidden(text, secrets))
}

/// What [`mask`] hides, as ranges of `text`: rules 1 and 2 on the text as given, then rules
/// 3, 4 and 5, each on the result of the one before.
pub fn hidden(text: &str, secrets: &[String]) -> Vec<(usize, usize)> {
    let mut ranges = given(text, secrets);
    ranges.extend(keys(text));
    let mut ranges = merge(ranges);
    for rule in [urls, tokens, values] {
        let found = rule(&replace(text, &ranges));
        let found = in_original(&ranges, found);
        ranges.extend(found);
        ranges = merge(ranges);
    }
    ranges
}

/// `ranges` in order; those that overlap become one.
pub fn merge(mut ranges: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    ranges.retain(|(start, end)| start < end);
    ranges.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        match merged.last_mut() {
            Some(last) if start < last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    merged
}

/// `text` with each of the merged `ranges` replaced by [`MASK`].
pub fn replace(text: &str, ranges: &[(usize, usize)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for &(start, end) in ranges {
        out.push_str(text.get(copied..start).unwrap_or_default());
        out.push_str(MASK);
        copied = end;
    }
    out.push_str(text.get(copied..).unwrap_or_default());
    out
}

/// Ranges `found` in the text that [`replace`] gave for `ranges`, as ranges of the original;
/// a range that touches part of a [`MASK`] takes all that it hides.
fn in_original(ranges: &[(usize, usize)], found: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    let mut masks = Vec::with_capacity(ranges.len());
    let (mut at, mut copied) = (0, 0);
    for &(start, end) in ranges {
        at += start - copied;
        masks.push(at);
        at += MASK.len();
        copied = end;
    }
    // `before`: how many masks start before the place.
    let place = |at: usize, before: usize, inside: fn((usize, usize)) -> usize| {
        let Some(last) = before.checked_sub(1) else {
            return at;
        };
        let past = masks[last] + MASK.len();
        if at < past {
            inside(ranges[last])
        } else {
            ranges[last].1 + (at - past)
        }
    };
    found
        .into_iter()
        .map(|(start, end)| {
            let from = masks.partition_point(|mask| *mask <= start);
            let to = masks.partition_point(|mask| *mask < end);
            (place(start, from, |r| r.0), place(end, to, |r| r.1))
        })
        .collect()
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
    // The dashes first: the next marker has some, so no part of the text is read twice.
    let close = after + rest.get(after..)?.find("-----")?;
    let label = rest.get(after..close)?;
    (label.contains("PRIVATE KEY") && !label.contains(['\n', '\r']))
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

/// For each quote and opening bracket of a text, the place of what closes it, or 0: a quote on
/// its line, where one after a backslash does not close; a bracket within [`BRACKET_REACH`]
/// bytes, where brackets in quotes do not count. Read once, from the end back.
fn closers(bytes: &[u8]) -> Vec<usize> {
    let mut closers = vec![0; bytes.len()];
    // For `"` and `'`: what closes a value read from the next byte, and from the one after it.
    let (mut next, mut after) = ([0; 2], [0; 2]);
    // For each place, the first closing bracket from it on with no opening one, or 0.
    let mut unopened = vec![0; bytes.len() + 1];
    for (at, &byte) in bytes.iter().enumerate().rev() {
        let here = match byte {
            b'\n' | b'\r' => [0; 2],
            b'\\' if bytes.get(at + 1).is_some_and(|b| !line_break(*b)) => after,
            b'"' => {
                closers[at] = next[0];
                [at, next[1]]
            }
            b'\'' => {
                closers[at] = next[1];
                [next[0], at]
            }
            _ => next,
        };
        (next, after) = (here, next);
        if opens(byte) && unopened[at + 1] < at + BRACKET_REACH {
            closers[at] = unopened[at + 1];
        }
        unopened[at] = if closes(byte) {
            at
        } else if opens(byte) && closers[at] == 0 {
            0
        } else {
            unopened[at.max(closers[at]) + 1]
        };
    }
    closers
}

fn opens(byte: u8) -> bool {
    matches!(byte, b'(' | b'[' | b'{')
}

fn closes(byte: u8) -> bool {
    matches!(byte, b')' | b']' | b'}')
}

/// A value found by rule 5.
struct Value {
    start: usize,
    end: usize,
    quoted: bool,
}

/// What reads the values of rule 5 in one text.
struct Reader<'a> {
    bytes: &'a [u8],
    closers: Vec<usize>,
    /// The last value that no quote opened.
    bare: (usize, usize),
}

impl Reader<'_> {
    /// The end of a value that no quote opens, starting at `from`. A value that starts in the
    /// last one ends with it, so that names in a row do not read the same text again.
    fn bare_end(&mut self, from: usize) -> usize {
        let bytes = self.bytes;
        let mut at = from;
        while bytes
            .get(at)
            .is_some_and(|b| b"bBrRuUfFcClL#$@".contains(b))
        {
            at += 1;
        }
        at = match bytes.get(at) {
            Some(b) if at > from && is_quote(*b) && self.closers[at] > 0 => self.closers[at] + 1,
            _ => from,
        };
        if (self.bare.0..self.bare.1).contains(&at) {
            return self.bare.1;
        }
        // Closing brackets with no opening one in the value are a part of it, but for those at
        // its end after a bracket that closed in it: the last of `map[auth:[Bearer x]]`.
        let (mut group, mut tail) = (false, None);
        while let Some(&byte) = bytes.get(at) {
            let quoted = is_quote(byte);
            let literal =
                quoted && at > from && self.closers[at] > 0 && b"([{#$@&".contains(&bytes[at - 1]);
            let reference = at == from && bytes.get(at + 1).is_some_and(|b| is_quote(*b));
            if byte.is_ascii_whitespace()
                || matches!(byte, b',' | b';')
                || (byte == b'&' && !reference)
                || (quoted && !literal)
            {
                break;
            }
            if closes(byte) && group {
                tail = tail.or(Some(at));
            } else {
                tail = None;
            }
            group |= opens(byte) && self.closers[at] > 0;
            at = at.max(self.closers[at]) + 1;
        }
        self.bare = (from, tail.unwrap_or(at));
        self.bare.1
    }

    /// The value that starts at or after `from`: white space, line breaks and backslashes may
    /// stand before it; a quote that closes on its line opens a value masked whole up to it.
    fn value_at(&mut self, from: usize) -> Option<Value> {
        let bytes = self.bytes;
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
                let end = self.bare_end(at);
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
                Some(self.closers[at]).filter(|close| *close > 0)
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
}

/// Rule 5: the value after `Bearer` and white space, or after a secret name and a sign.
fn values(text: &str) -> Vec<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut reader = Reader {
        bytes,
        closers: closers(bytes),
        bare: (0, 0),
    };
    let blank = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_whitespace);
    let mut ranges = Vec::new();
    for at in run_starts(bytes) {
        let end = run_end(bytes, at);
        let name = text.get(at..end).unwrap_or_default();
        let mut from = if name == "Bearer" && blank(end) {
            end
        } else if let Some(sign_end) = sign(bytes, end).filter(|_| secret_name(name)) {
            sign_end
        } else {
            continue;
        };
        let auth = name.to_ascii_uppercase().contains("AUTH");
        // The words of a scheme and the marks of YAML may stand before the value.
        while let Some(value) = reader.value_at(from) {
            let word = text.get(value.start..value.end).unwrap_or_default();
            let scheme = SCHEMES.iter().any(|s| word.eq_ignore_ascii_case(s));
            let mark = YAML_MARKS.contains(&word);
            let before = !value.quoted
                && (scheme || mark)
                && (blank(value.end) || value.end == bytes.len())
                && sign(bytes, value.end).is_none();
            if !(before && (mark || auth || word == "Bearer")) {
                ranges.push((value.start, value.end));
            }
            // `Bearer` is a name of its own: the value after it is found there.
            if !before || word == "Bearer" {
                break;
            }
            from = value.end;
        }
    }
    ranges
}
