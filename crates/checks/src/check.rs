//! A check (interface 6, sections 2 and 3): one unit that looks for one thing missing or wrong in a design, reads
//! through the view it is handed and nothing else (rule 1), writes nothing (rule 2), and answers its findings, "does
//! not apply", or a failure that loses only itself (rule 3).

use graph::{GraphError, Reader};
use views::{Kept, ViewsError};

use crate::finding::Finding;
use crate::names::FindingName;
use crate::shared::{Shared, SharedResult};

/// What a check answers when it ran.
#[derive(Debug, Clone, PartialEq)]
pub enum Ran {
    /// Its findings; none is a good answer.
    Findings(Vec<Finding>),
    /// The records it needs are not in the design.
    DoesNotApply,
}

/// What it reads: the view, the design's kept results, and this run's shared results. The first two are taken
/// through their traits, so a check runs alike on an open design and on stand-ins.
#[derive(Debug)]
pub struct Reading<'a> {
    /// The read view, with its read counter and stop signal: any reader of the design as of one commit.
    pub view: &'a dyn Reader,
    /// The results the design keeps current (`views`), as of the same commit.
    pub views: &'a dyn Kept,
    /// What several checks need and none works out twice (rule 8).
    pub shared: &'a Shared,
}

/// One check.
pub trait Check: std::fmt::Debug + Sync {
    /// Its name: reflow2's detecting function, without `detect_`.
    fn name(&self) -> &'static str;
    /// The names of the findings it can raise.
    fn raises(&self) -> &'static [FindingName];
    /// The shared results it asks for.
    fn needs(&self) -> &'static [SharedResult];
    /// The record types of which at least one must be in the design for it to apply; none means it always applies.
    fn applies_when(&self) -> &'static [&'static str] {
        &[]
    }
    /// Run it.
    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError>;
}

/// The failures of `checks` (detailed design 7, section 5).
#[derive(Debug, Clone, PartialEq)]
pub enum ChecksError {
    /// The call was stopped, or its time used, while it read.
    Stopped,
    /// A check met a failure of its own: which, and why.
    Failed {
        /// The check.
        check: &'static str,
        /// What went wrong.
        why: String,
    },
    /// Reading the store failed: the failure, unchanged.
    Storage(String),
}

impl std::fmt::Display for ChecksError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChecksError::Stopped => f.write_str("stopped"),
            ChecksError::Failed { check, why } => write!(f, "{check} failed: {why}"),
            ChecksError::Storage(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ChecksError {}

impl From<GraphError> for ChecksError {
    fn from(e: GraphError) -> Self {
        match e {
            GraphError::Stopped => ChecksError::Stopped,
            other => ChecksError::Storage(other.to_string()),
        }
    }
}

impl From<ViewsError> for ChecksError {
    fn from(e: ViewsError) -> Self {
        match e {
            ViewsError::Read(GraphError::Stopped)
            | ViewsError::NotBuilt {
                failure: GraphError::Stopped,
                ..
            } => ChecksError::Stopped,
            other => ChecksError::Storage(other.to_string()),
        }
    }
}
