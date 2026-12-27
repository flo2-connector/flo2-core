//! How the designs a call may read stand to one another, as their own pins say it (interface 8, section 3, "What names a
//! design"; detailed design 9, `place.rs`).
//!
//! A design says that another is a part of it, or is used by it, with a pin (`external_dependency`' `relation`). So what a
//! design is a part of is written in the other design, and nothing in the design itself says it. `loop_status` tells a
//! design who names it; and through a hub's address it names each member no other design names either way, since a design
//! nobody has placed is a question a person still has to answer. Nothing here is inferred: a relation is what a pin says.
//!
//! **Which designs are asked.** On a call to a hub, the hub and each member the caller may read. On a call to any other
//! design behind a trusted gateway, each design the caller may read, and then no design is said to have no place, since no
//! hub is known. On a person's own machine, none.
//!
//! `callpath` reads them, since it holds the finder that gives open designs, and hands `loop_status` what was read
//! ([`Places`]) and no way to another design. One design is held at a time (choice H3), under a clock of its own
//! ([`PLACES_TIME`]). A design that is closed is not opened for it when `host` still has what it said as it was closed
//! ([`Finder::said_when_closed`]): the caller may read more designs than are held open at once, and opening each would push
//! out the ones the next call needs. A design that was not read is named with why, so that one it may name is not said for certain to have
//! no place.

use std::collections::BTreeSet;
use std::time::Duration;

use checks::{ChecksError, belongs_to_nothing_id};
use graph::GraphError;
use kinds::common::pin::Pin;

use crate::far::{AnswersForOthers, Until};
use crate::finder::{Finder, NotFound};

/// How long the designs may take to be read, counted from when the reading starts. An open given up on goes on, so the
/// next call finds the design open.
pub const PLACES_TIME: Duration = Duration::from_secs(5);

/// The relation of a pin whose design is a part of the one that pins it.
const PART_OF: &str = "part_of";
/// The relation of a pin whose design the one that pins it uses.
const USES: &str = "uses";

/// What is asked of an open design here. `tools` answers it.
pub trait SaysOfOthers: AnswersForOthers {
    /// What it is called.
    fn called(&self) -> String;

    /// Every design it pins.
    fn pins_of(&self, view: &Self::View) -> Result<Vec<Pin>, GraphError>;

    /// Whether a person accepted the finding `id` in it.
    fn accepted(&self, view: &Self::View, id: &str) -> Result<bool, ChecksError>;
}

/// What one design says of the others.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Says {
    /// Its id.
    pub design: String,
    /// What it is called.
    pub name: String,
    /// The designs it says are a part of it.
    pub parts: BTreeSet<String>,
    /// The designs it says it uses.
    pub uses: BTreeSet<String>,
}

/// A design that names another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Names<'a> {
    /// The design that says it.
    pub by: &'a Says,
    /// `part_of`, `uses` or both.
    pub relation: Vec<&'static str>,
}

/// What the designs a call may read say of one another.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Places {
    /// The hub the call came to; `None` when it came to a design that is no hub.
    pub hub: Option<String>,
    /// What each design that was read says, in the order they were asked.
    pub said: Vec<Says>,
    /// The members a person said belong to nothing.
    pub belong_to_nothing: BTreeSet<String>,
    /// Each design that was not read, with why.
    pub not_read: Vec<(String, String)>,
    /// The hub's members the caller may not read.
    pub may_not_read: Vec<String>,
}

impl Places {
    /// The designs that name `design`, other than itself.
    pub fn named_by(&self, design: &str) -> Vec<Names<'_>> {
        let others = self.said.iter().filter(|says| says.design != design);
        others
            .filter_map(|by| {
                let said = [(PART_OF, &by.parts), (USES, &by.uses)];
                let relation: Vec<&str> = said
                    .into_iter()
                    .filter(|(_, named)| named.contains(design))
                    .map(|(relation, _)| relation)
                    .collect();
                (!relation.is_empty()).then_some(Names { by, relation })
            })
            .collect()
    }

    /// Whether a design other than `but` says that `design` is a part of it: how it stands is answered there.
    pub fn is_a_part_elsewhere(&self, design: &str, but: &str) -> bool {
        self.said
            .iter()
            .any(|says| says.design != but && says.design != design && says.parts.contains(design))
    }

    /// The members of the hub that no other design names, and that no person said belong to nothing: every one when the
    /// call runs on the hub itself, else `here` alone. None where no hub is known.
    pub fn not_placed(&self, here: &str) -> Vec<&Says> {
        let Some(hub) = self.hub.as_deref() else {
            return Vec::new();
        };
        let asked = |id: &str| id != hub && (here == hub || here == id);
        self.said
            .iter()
            .filter(|says| asked(&says.design))
            .filter(|says| !self.belong_to_nothing.contains(&says.design))
            .filter(|says| self.named_by(&says.design).is_empty())
            .collect()
    }

    /// Whether what stands in this answer may not be all: on a call through a hub, a design was not read, and it may name
    /// one of those `here` answers for, or be one itself.
    pub fn is_partial(&self, here: &str) -> bool {
        let Some(hub) = self.hub.as_deref() else {
            return false;
        };
        let answered = here != hub
            && (self.belong_to_nothing.contains(here) || !self.named_by(here).is_empty());
        !self.not_read.is_empty() && !answered
    }
}

/// What the designs this call may read say of one another; `None` where the call can reach no other design. `here` is the
/// design the call came to.
pub fn places<D: SaysOfOthers>(
    finder: &dyn Finder<D>,
    here: &str,
    until: &Until,
) -> Option<Places> {
    let mut places = Places::default();
    let (among, members) = match finder.members() {
        Some(members) => {
            places.hub = Some(members.hub.clone());
            places.may_not_read = members.not_readable;
            let among = std::iter::once(members.hub).chain(members.readable.iter().cloned());
            (among.collect::<Vec<_>>(), members.readable)
        }
        None => {
            let others = finder.readable()?.into_iter().filter(|id| id != here);
            (others.collect(), Vec::new())
        }
    };
    for id in among {
        // The hub is read as it is: what a person answered in it is no pin, and is not kept.
        if places.hub.as_deref() != Some(id.as_str())
            && let Some(says) = finder.said_when_closed(&id)
        {
            places.said.push(says);
            continue;
        }
        let held = match finder.find(&id, until.by) {
            Ok(held) => held,
            Err(why) => {
                places.not_read.push((id, in_words(&why)));
                continue;
            }
        };
        let design = held.design();
        let view = design.view(until.stop.clone(), None);
        let is_the_hub = places.hub.as_deref() == Some(id.as_str());
        let read = says(design, &view, &id).and_then(|says| {
            let mut nothing = BTreeSet::new();
            for member in members.iter().filter(|_| is_the_hub) {
                if design.accepted(&view, &belongs_to_nothing_id(member))? {
                    nothing.insert(member.clone());
                }
            }
            Ok((says, nothing))
        });
        match read {
            Ok((says, nothing)) => {
                places.said.push(says);
                places.belong_to_nothing.extend(nothing);
            }
            Err(_) if until.stop.time_stopped_it() => {
                places.not_read.push((id, NOT_IN_TIME.into()));
            }
            Err(why) => places.not_read.push((id, why.to_string())),
        }
    }
    Some(places)
}

/// What is said of a design the reading's clock ended before.
const NOT_IN_TIME: &str =
    "it was not read in time; an open already begun goes on, so the same call again may read it";

fn in_words(why: &NotFound) -> String {
    match why {
        NotFound::NotInTime(_) => NOT_IN_TIME.into(),
        other => other.words().into(),
    }
}

/// What the open design `id` says of the others. A pin of itself says nothing of another.
pub fn says<D: SaysOfOthers>(design: &D, view: &D::View, id: &str) -> Result<Says, ChecksError> {
    let mut says = Says {
        design: id.into(),
        name: design.called(),
        ..Says::default()
    };
    for pin in design.pins_of(view)? {
        let Some(other) = pin.graph_id.as_deref().map(str::trim) else {
            continue;
        };
        if other.is_empty() || other == id {
            continue;
        }
        if pin.is(PART_OF) {
            says.parts.insert(other.into());
        }
        if pin.is(USES) {
            says.uses.insert(other.into());
        }
    }
    Ok(says)
}
