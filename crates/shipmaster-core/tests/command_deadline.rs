include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};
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
fn a_timed_out_git_in_orq_report_carries_the_deadline_code() {
    assert_eq!(refusal_code::COMMAND_DEADLINE, "command_deadline");
    let what = "git rev-parse";
    let detail = "timed out after 300 s";
    let mut results = vec![];
    for error in [
        ToolError::TimedOut {
            what: what.into(),
            detail: detail.into(),
        },
        ToolError::Failed {
            what: what.into(),
            detail: detail.into(),
        },
    ] {
        let (dirs, reader, calls) = ports(Some(error), Ok(None));
        let r = journal_numbers("/w", None, &dirs, &reader).unwrap_err();
        assert_eq!(
            r.text(),
            Refusal::new(
                me!(),
                "git rev-parse failed",
                detail,
                concat!(
                    "give ",
                    me!(),
                    " report the top folder of a git checkout, then run it again"
                )
            )
            .text()
        );
        assert!(r.args().is_empty());
        assert_eq!(*calls.borrow(), ["common_dir"]);
        results.push(r);
    }
    assert_eq!(results[0].code(), "command_deadline");
    assert_eq!(results[1].code(), "git_failed");
}
