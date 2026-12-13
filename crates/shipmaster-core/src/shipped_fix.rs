//! Item 040: an item that fixes behavior a release already shipped, whose RED runs
//! `shipcraft red --fix` (AGENTS.md). Not a fix round (`Phase::Fix`, `FixEvidence`).

/// Item 040: the tag an item file's `Fixes release:` line names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseTag(String);
impl ReleaseTag {
    /// 1 to 100 bytes of ASCII letters, digits, `.`, `-`, `_` and `+` (every other byte is
    /// refused); the first a letter or a digit; no `..`; not ending in `.` or `.lock`. Not
    /// trimmed. `None` otherwise.
    pub fn parse(text: &str) -> Option<ReleaseTag> {
        let bytes = text.as_bytes();
        let allowed = |b: &u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'+');
        let first = *bytes.first()?;
        let ok = bytes.len() <= 100
            && first.is_ascii_alphanumeric()
            && bytes.iter().all(allowed)
            && !text.contains("..")
            && !text.ends_with('.')
            && !text.ends_with(".lock");
        ok.then(|| ReleaseTag(text.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Item 040: the time an item file's `Reported at:` line gives, kept as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportedAt(String);
impl ReportedAt {
    /// `YYYY-MM-DDTHH:MM`, an optional `:SS`, then `Z`, `+HH:MM` or `-HH:MM`: each digit
    /// field exactly its width of ASCII digits, no sign; a real Gregorian date, hours and
    /// offset hours 00 to 23, minutes, seconds and offset minutes 00 to 59, uppercase `T`
    /// and `Z`. Not trimmed. `None` otherwise.
    pub fn parse(text: &str) -> Option<ReportedAt> {
        valid_time(text.as_bytes()).then(|| ReportedAt(text.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The ASCII digits at `bytes[at..at + width]` as a number; `None` for any other byte.
fn digits(bytes: &[u8], at: usize, width: usize) -> Option<u32> {
    let field = bytes.get(at..at + width)?;
    field.iter().try_fold(0u32, |n, b| {
        b.is_ascii_digit().then(|| n * 10 + u32::from(b - b'0'))
    })
}

fn valid_time(bytes: &[u8]) -> bool {
    let at = |i: usize| bytes.get(i).copied();
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute)) = (
        digits(bytes, 0, 4),
        digits(bytes, 5, 2),
        digits(bytes, 8, 2),
        digits(bytes, 11, 2),
        digits(bytes, 14, 2),
    ) else {
        return false;
    };
    if at(4) != Some(b'-') || at(7) != Some(b'-') || at(10) != Some(b'T') || at(13) != Some(b':') {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    if day == 0 || day > days || hour > 23 || minute > 59 {
        return false;
    }
    let mut rest = 16;
    if at(rest) == Some(b':') {
        match digits(bytes, rest + 1, 2) {
            Some(second) if second <= 59 => rest += 3,
            _ => return false,
        }
    }
    match at(rest) {
        Some(b'Z') => bytes.len() == rest + 1,
        Some(b'+' | b'-') => {
            let (Some(hours), Some(minutes)) =
                (digits(bytes, rest + 1, 2), digits(bytes, rest + 4, 2))
            else {
                return false;
            };
            at(rest + 3) == Some(b':') && hours <= 23 && minutes <= 59 && bytes.len() == rest + 6
        }
        _ => false,
    }
}

/// Item 040: the item fixes behavior a release already shipped (AGENTS.md: its RED runs
/// `shipcraft red --fix`). Not a fix round (`Phase::Fix`, `FixEvidence`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShippedFix {
    release: Option<ReleaseTag>,
    reported_at: Option<ReportedAt>,
}
impl ShippedFix {
    pub fn new(release: Option<ReleaseTag>, reported_at: Option<ReportedAt>) -> ShippedFix {
        Self {
            release,
            reported_at,
        }
    }
    pub fn release(&self) -> Option<&ReleaseTag> {
        self.release.as_ref()
    }
    pub fn reported_at(&self) -> Option<&ReportedAt> {
        self.reported_at.as_ref()
    }
    /// `--fix`, then `--reported-at <time>` when known, then `--fixes-release <tag>` when
    /// known; one element each.
    pub fn red_args(&self) -> Vec<String> {
        let mut args = vec!["--fix".to_owned()];
        if let Some(time) = &self.reported_at {
            args.push("--reported-at".to_owned());
            args.push(time.as_str().to_owned());
        }
        if let Some(tag) = &self.release {
            args.push("--fixes-release".to_owned());
            args.push(tag.as_str().to_owned());
        }
        args
    }
    /// The line a RED prompt and a RED pack carry for this fix.
    pub(crate) fn red_line(&self) -> String {
        format!(
            "This item fixes behavior a release already shipped, so its lock must record that: lock it with exactly `{self}`, never with plain `shipcraft red`, or leave the tests and stubs uncommitted with no lock, and shipmaster runs that command and commits them. If Shipcraft refuses that command, do not change its arguments or the item file: leave the tests and stubs uncommitted with no lock, and say why."
        )
    }
}
/// `shipcraft red` and each of `red_args()`, joined by single spaces.
impl std::fmt::Display for ShippedFix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "shipcraft red {}", self.red_args().join(" "))
    }
}
