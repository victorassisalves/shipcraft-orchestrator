use crate::*;
use std::time::Duration;
pub trait ShipcraftPr {
    fn pr(&self, title: &str, body: &str) -> Result<(), ToolError>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrState {
    Open,
    Closed,
    Merged,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequest {
    number: u64,
    state: PrState,
    head: Sha,
    merge_commit: Option<Sha>,
    url: String,
}
impl PullRequest {
    pub fn new(
        number: u64,
        state: PrState,
        head: Sha,
        merge_commit: Option<Sha>,
        url: &str,
    ) -> Self {
        Self {
            number,
            state,
            head,
            merge_commit,
            url: url.into(),
        }
    }
    pub fn number(&self) -> u64 {
        self.number
    }
    pub fn state(&self) -> PrState {
        self.state
    }
    pub fn head(&self) -> Sha {
        self.head
    }
    pub fn merge_commit(&self) -> Option<Sha> {
        self.merge_commit
    }
    pub fn url(&self) -> &str {
        &self.url
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatusState {
    Success,
    Failure,
    Error,
    Pending,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitStatus {
    context: String,
    state: StatusState,
    description: String,
}
impl CommitStatus {
    pub fn new(context: &str, state: StatusState, description: &str) -> Self {
        Self {
            context: context.into(),
            state,
            description: description.into(),
        }
    }
    pub fn context(&self) -> &str {
        &self.context
    }
    pub fn state(&self) -> StatusState {
        self.state
    }
    pub fn description(&self) -> &str {
        &self.description
    }
}
pub trait Hosting {
    fn pull_request(&self, branch: &str) -> Result<Option<PullRequest>, ToolError>;
    fn pull_request_number(&self, number: u64) -> Result<PullRequest, ToolError>;
    fn statuses(&self, commit: &Sha) -> Result<Vec<CommitStatus>, ToolError>;
}
pub trait Clock {
    fn sleep(&self, duration: Duration);
}
pub struct PrPorts<'a> {
    _green: &'a GreenPorts<'a>,
    _pr: &'a dyn ShipcraftPr,
    _hosting: &'a dyn Hosting,
    _clock: &'a dyn Clock,
}
impl<'a> PrPorts<'a> {
    pub fn new(
        green: &'a GreenPorts<'a>,
        pr: &'a dyn ShipcraftPr,
        hosting: &'a dyn Hosting,
        clock: &'a dyn Clock,
    ) -> Self {
        Self {
            _green: green,
            _pr: pr,
            _hosting: hosting,
            _clock: clock,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrRun {
    item: ItemSpec,
    branch: String,
    lock: String,
    number: u64,
    url: String,
    head: Sha,
    merge_commit: Sha,
}
impl PrRun {
    pub fn item(&self) -> &ItemSpec {
        &self.item
    }
    pub fn branch(&self) -> &str {
        &self.branch
    }
    pub fn lock(&self) -> &str {
        &self.lock
    }
    pub fn number(&self) -> u64 {
        self.number
    }
    pub fn url(&self) -> &str {
        &self.url
    }
    pub fn head(&self) -> Sha {
        self.head
    }
    pub fn merge_commit(&self) -> Sha {
        self.merge_commit
    }
}
pub fn run_pr(
    _project: &str,
    _item: &str,
    _base: &str,
    _timeout: Duration,
    _poll: Duration,
    _ports: &PrPorts<'_>,
    _progress: &mut dyn FnMut(&str),
) -> Result<PrRun, Refusal> {
    todo!("item 009 RED stub")
}
pub fn interrupted_pr_refusal(_signal: &str, _branch: &str, _pr: Option<(u64, &str)>) -> Refusal {
    todo!("item 009 RED stub")
}
