//! Item 081: cancellation interface; RED stubs.
use std::sync::{Arc, atomic::AtomicBool};

#[derive(Clone, Debug)]
enum Flag {
    Owned(Arc<AtomicBool>),
    Watching(&'static AtomicBool),
}

/// A run's cancel, shared by its clones.
#[derive(Clone, Debug)]
pub struct Cancel {
    flag: Flag,
}
impl Default for Cancel {
    fn default() -> Self {
        Self::new()
    }
}
impl Cancel {
    pub fn new() -> Cancel {
        Cancel {
            flag: Flag::Owned(Arc::new(AtomicBool::new(false))),
        }
    }
    pub fn watching(flag: &'static AtomicBool) -> Cancel {
        Cancel {
            flag: Flag::Watching(flag),
        }
    }
    pub fn cancel(&self) {}
    pub fn is_cancelled(&self) -> bool {
        false
    }
    pub fn flag(&self) -> &AtomicBool {
        match &self.flag {
            Flag::Owned(flag) => flag,
            Flag::Watching(flag) => flag,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome<T> {
    Finished(T),
    Cancelled,
}

pub fn until_cancelled<T, F>(_cancel: &Cancel, _work: F) -> std::io::Result<Outcome<T>>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    Err(std::io::Error::other("not built"))
}
