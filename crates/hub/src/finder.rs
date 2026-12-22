//! The finder: how another design of the same hub is reached (interface 8, sections 2 and 3; detailed design 9,
//! `finder.rs`). Its shape is declared here and `host` supplies what stands behind it, one for each call (decided
//! 2026-12-02): `host` may use `hub`, and `hub` may not use `host`. `callpath` carries it, and hands the tools of
//! `hub` one that gives out read views only.
//!
//! A finder is made for one call and is good for that call only. It is already narrowed to the designs the caller
//! may read, so nothing here checks that, and nothing here can leave it out.
//!
//! **What a found design is** is the finder's own type, `D`. `hub` may not name what `tools` puts together, so the
//! finder `callpath` holds gives an open design as `tools` made it, which its stages run on, and the one a tool of
//! `hub` is handed gives a read view (`graph::View`). A function here that only asks who the members are takes a
//! finder of any `D`.
//!
//! **A find waits for its answer.** `host` opens a design on tasks of its own, and a call runs on a thread it may
//! block, so the asks are plain functions: the waiting is `host`'s, behind them.

use std::fmt::Debug;
use std::time::{Duration, Instant};

/// The time a call that reads other designs is allowed for reaching them, counted from when it arrived, as in
/// reflow2 (interface 8, rule 5).
pub const CALL_TIME: Duration = Duration::from_secs(25);

/// What reaches the other designs of a hub on one call: the three asks of interface 8, section 3.
pub trait Finder<D>: Debug + Send + Sync {
    /// The members of the hub the call came to; `None` when the design the call came to is no hub.
    fn members(&self) -> Option<Members>;

    /// The design of this id, open, and held open until the answer is dropped. `by` is when the call's own clock
    /// ends, for a call that has one: a design not open by then is [`NotFound::NotInTime`]. A call that was stopped
    /// is not waited for.
    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<D>>, NotFound>;

    /// Whether this is the design the call came to.
    fn is_here(&self, id: &str) -> bool;
}

/// A found design, held open until this is dropped (interface 8, rule 7).
pub trait Held<D>: Debug {
    /// The design.
    fn design(&self) -> &D;

    /// Said by `callpath` once a call has run on the design, before the design is let go: what `host` keeps beside a
    /// store follows the design's own record, as it does for the design a call came to. An import into an empty
    /// design gives it the file's id, and the next open must find it by that id. Fails with why it could not.
    fn follow_the_record(&self) -> Result<(), String> {
        Ok(())
    }
}

/// A hub, and its members as the host named them on this call: each once, the hub itself left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Members {
    /// The hub's own id: the design the call came to.
    pub hub: String,
    /// The ids of all of them, in the order the host named them.
    pub named: Vec<String>,
    /// The ids of those the caller may read, in the same order.
    pub readable: Vec<String>,
    /// The ids of those the caller may not read, in the same order.
    pub not_readable: Vec<String>,
}

/// Why a design was not found, each with the words that say it to a person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotFound {
    /// Not here: it does not exist, or the caller may not read it. The words do not say which.
    NotHere(String),
    /// It cannot be opened now: every open design is busy at the host's limit, its store would not open, or the
    /// call was stopped.
    NotNow(String),
    /// The call's clock ended before it was open.
    NotInTime(String),
}

impl NotFound {
    /// The words.
    pub fn words(&self) -> &str {
        match self {
            NotFound::NotHere(words) | NotFound::NotNow(words) | NotFound::NotInTime(words) => {
                words
            }
        }
    }
}

/// The empty finder: what a call on a person's own machine is handed (decided 2026-12-02). There is one design
/// there and no gateway, so there are no members and no other design is found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Alone {
    here: Option<String>,
}

impl Alone {
    /// The empty finder of a call on the design `here`. The default is that of a call that has reached no design
    /// yet, to which no id is the one it came to.
    pub fn on(here: &str) -> Self {
        Self {
            here: Some(here.to_string()),
        }
    }
}

impl<D> Finder<D> for Alone {
    fn members(&self) -> Option<Members> {
        None
    }

    fn find(&self, id: &str, _by: Option<Instant>) -> Result<Box<dyn Held<D>>, NotFound> {
        Err(NotFound::NotHere(format!(
            "design {id} was not read: this program serves one design on a person's own machine and reaches no other. \
             Working across designs is done through a server that holds them, behind the gateway that says which \
             the caller may read."
        )))
    }

    fn is_here(&self, id: &str) -> bool {
        self.here.as_deref() == Some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_empty_finder_has_no_members_finds_nothing_and_knows_the_design_the_call_came_to() {
        let alone = Alone::on("0123456789abcdef");
        let finder: &dyn Finder<graph::View> = &alone;
        assert_eq!(finder.members(), None);
        assert!(finder.is_here("0123456789abcdef"));
        assert!(!finder.is_here("fedcba9876543210"));
        // Neither another design nor the one the call came to is opened through it.
        for id in ["fedcba9876543210", "0123456789abcdef"] {
            let why = finder.find(id, None).unwrap_err();
            assert!(matches!(why, NotFound::NotHere(_)), "{why:?}");
            assert!(
                why.words()
                    .starts_with(&format!("design {id} was not read"))
            );
        }
        let before_a_design: &dyn Finder<graph::View> = &Alone::default();
        assert!(!before_a_design.is_here("0123456789abcdef"));
    }
}
