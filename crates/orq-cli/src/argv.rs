//! Decoding argv (item 057): an argument that is not UTF-8 gets usage or a refusal, never a
//! panic. The program name is skipped without being decoded.

use orq_core::Refusal;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

const WHY: &str = "orq reads paths and item ids as UTF-8 text, and its journal, queue and slot files hold them as UTF-8";
const NEXT: &str = "give that argument in UTF-8 (rename the file or folder if its name is not), then run orq again";

/// The arguments after the program name, as text. When one is not UTF-8, the first such
/// argument decides, before anything is read or started: `Err` holds the exit code after
/// the usage line or the refusal is printed.
pub(crate) fn decode(args: impl IntoIterator<Item = OsString>) -> Result<Vec<String>, ExitCode> {
    let args: Vec<OsString> = args.into_iter().collect();
    let Some(bad) = args.iter().position(|arg| arg.to_str().is_none()) else {
        return Ok(args
            .into_iter()
            .map(|arg| arg.into_string().unwrap_or_default())
            .collect());
    };
    let command = if bad == 0 { None } else { args[0].to_str() };
    let arg = &args[bad];
    let flag = arg.as_bytes().first() == Some(&b'-');
    Err(match command {
        Some("run") if flag && !run_path_flag(arg.as_bytes()) => crate::usage(),
        Some("report") if flag => crate::report_usage(),
        Some("status") if flag => crate::status_usage(),
        Some("queue") if flag => crate::queue_usage(),
        Some("pending") if flag => crate::pending::usage(),
        Some("answer") if flag => crate::answer::usage(),
        Some("run" | "report" | "status" | "queue" | "pending" | "answer") => refuse(arg),
        _ => crate::usage(),
    })
}

/// `run`'s flags whose value is a path: `--queue=` and `--notify=`.
fn run_path_flag(arg: &[u8]) -> bool {
    let name = arg.split(|&byte| byte == b'=').next().unwrap_or_default();
    arg.contains(&b'=') && (name == b"--queue" || name == b"--notify")
}

fn refuse(arg: &OsString) -> ExitCode {
    let shown = arg.to_string_lossy();
    let refusal = Refusal::new("orq", &format!("argument {shown} is not UTF-8"), WHY, NEXT);
    crate::say(refusal);
    ExitCode::from(1)
}
