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
//! hub is known. On a person's own machine, the design the call came to and each design it pins by an export, whose file is
//! read for its pins and which is not opened (since 2026-12-28): there a hub is the design that pins the others, and one it
//! pins that nobody can read here is named so, never as having no place.
//!
//! `callpath` reads them, since it holds the finder that gives open designs, and hands `loop_status` what was read
//! ([`Places`]) and no way to another design. One design is held at a time (choice H3), under a clock of its own
//! ([`PLACES_TIME`]). A design that is closed is not opened for it when `host` still has what it said as it was closed
//! ([`Finder::said_when_closed`]): the caller may read more designs than are held open at once, and opening each would push
//! out the ones the next call needs. A design that was not read is named with why, so that one it may name is not said for certain to have
//! no place.
//!
//! **What is open in each** ([`open_across`]; interface 10, "`loop_status`: the reply field `open_now`") is asked of the hub's
//! designs too, when `loop_status` is asked of the hub itself or of every design. It is read after the pins and under a clock of its own
//! ([`OPEN_TIME`]), since it takes longer than they do: a slow one is then a row that is missing, and never a design that is
//! not known to have a place.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use checks::reports::drawn::Drawn;
use checks::reports::open_now::OpenNow;
use checks::{ChecksError, belongs_to_nothing_id};
use graph::GraphError;
use kinds::common::pin::Pin;

use crate::far::{AnswersForOthers, Until};
use crate::finder::{Exports, Finder, NotFound};
use crate::pins::Pins;
use crate::tied::Tied;

/// How long the designs may take to be read, counted from when the reading starts. An open given up on goes on, so the
/// next call finds the design open.
pub const PLACES_TIME: Duration = Duration::from_secs(5);

/// How long what is open in a hub's designs may take to be read, counted from when that reading starts.
pub const OPEN_TIME: Duration = Duration::from_secs(5);

/// The relation of a pin whose design is a part of the one that pins it.
pub(crate) const PART_OF: &str = "part_of";
/// The relation of a pin whose design the one that pins it uses.
pub(crate) const USES: &str = "uses";

/// What is asked of an open design here. `tools` answers it.
pub trait SaysOfOthers: AnswersForOthers {
    /// What it is called.
    fn called(&self) -> String;

    /// Every design it pins.
    fn pins_of(&self, view: &Self::View) -> Result<Vec<Pin>, GraphError>;

    /// The type of every record it holds, by the record's id.
    fn records(&self, view: &Self::View) -> Result<BTreeMap<String, String>, ChecksError>;

    /// Whether a person accepted the finding `id` in it.
    fn accepted(&self, view: &Self::View, id: &str) -> Result<bool, ChecksError>;

    /// What is open in it now.
    fn open_now(&self, view: &Self::View) -> Result<OpenNow, ChecksError>;

    /// How it stands, in counts: what is open in it and what it owes. What is not worked out by `until` is none there, and
    /// it is `Stopped` where what is open was not.
    fn stands(&self, view: &Self::View, until: checks::Until) -> Result<Stands, ChecksError>;

    /// What is drawn of it on a page ([`crate::picture`]).
    fn drawn(&self, view: &Self::View) -> Result<Drawn, ChecksError>;
}

/// How one design stands, for a page: what is open in it, and what `loop_status` counts as owed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stands {
    /// What is open in it.
    pub open: OpenNow,
    /// The functions said to be built that no passing check stands behind.
    pub unproven_capabilities: usize,
    /// The gaps no question was asked about; none when they were not worked out.
    pub unsurfaced_gaps: Option<usize>,
    /// The faults of its structure; none when they were not worked out.
    pub structural_defects: Option<usize>,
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
    /// What was open in it as it was closed ([`says_as_it_closes`]), which [`open_across`] reads; nothing of one that is open.
    pub open: Option<Box<OpenNow>>,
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
    /// What is open in each design of the hub; `None` where that was not asked.
    pub open: Option<OpenAcross>,
    /// What ties the hub's designs together; `None` where that was not asked, or nothing could say it.
    pub tied: Option<Tied>,
}

/// What is open in a hub's designs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenAcross {
    /// Each design that was read, in the order they were asked, with what is open in it.
    pub read: Vec<OpenIn>,
    /// Each design that was not, with why.
    pub not_read: Vec<(String, String)>,
}

/// What is open in one design of a hub.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenIn {
    /// Its id.
    pub design: String,
    /// What it is called.
    pub name: String,
    /// What is open in it.
    pub open: OpenNow,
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
        let answered = |design: &str| {
            design != hub
                && (self.belong_to_nothing.contains(design) || !self.named_by(design).is_empty())
        };
        // On the hub, one that was not read may still be known to have a place, as the others say it; and one that is known
        // to have none is told whatever the rest say.
        if here == hub {
            self.not_read.iter().any(|(design, _)| !answered(design))
        } else {
            !self.not_read.is_empty() && !answered(here)
        }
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
            if let (Some(pins), Some(exports)) = (finder.pins(), finder.exports()) {
                return by_their_exports(finder, here, &pins.ok()?, exports, until);
            }
            let others = finder.readable()?.into_iter().filter(|id| id != here);
            (others.collect(), Vec::new())
        }
    };
    for id in among {
        // The hub is read as it is: what a person answered in it is no pin, and is not kept.
        if places.hub.as_deref() != Some(id.as_str())
            && let Some(says) = finder.said_when_closed(&id)
        {
            places.said.push(Says { open: None, ..says });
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

/// What the design `here` and the designs it pins say of one another on a person's own machine, each pinned one by the pins
/// its export holds; `None` where it pins no design, or cannot itself be read.
fn by_their_exports<D: SaysOfOthers>(
    finder: &dyn Finder<D>,
    here: &str,
    pins: &Pins,
    exports: &dyn Exports,
    until: &Until,
) -> Option<Places> {
    if pins.pinned.is_empty() {
        return None;
    }
    let mut places = Places {
        hub: Some(here.into()),
        ..Places::default()
    };
    let held = finder.find(here, until.by).ok()?;
    let design = held.design();
    let view = design.view(until.stop.clone(), None);
    places.said.push(says(design, &view, here).ok()?);
    for pinned in &pins.pinned {
        if design
            .accepted(&view, &belongs_to_nothing_id(&pinned.design))
            .ok()?
        {
            places.belong_to_nothing.insert(pinned.design.clone());
        }
    }
    for pinned in &pins.pinned {
        let id = &pinned.design;
        let late = until.by.is_some_and(|by| std::time::Instant::now() >= by);
        let read = if late {
            Err(NOT_IN_TIME.into())
        } else {
            pinned
                .readable(exports)
                .and_then(|path| {
                    let unread = |why: crate::finder::Unread| NotFound::NotRead {
                        state: why.state(),
                        why: why.words(path),
                    };
                    exports.read(path).map_err(unread)
                })
                .map_err(|why| in_words(&why))
        };
        match read {
            Ok(export) => {
                let name = pinned.name.clone();
                places.said.push(as_pinned(id, name, &export.pins));
            }
            Err(why) => places.not_read.push((id.clone(), why)),
        }
    }
    Some(places)
}

/// What is open in each design of the hub the call came to: the hub, then each member the caller may read; `None` where it
/// came to no hub. A closed design is not opened for it when `host` still has what was open in it as it was closed.
pub fn open_across<D: SaysOfOthers>(finder: &dyn Finder<D>, until: &Until) -> Option<OpenAcross> {
    let members = finder.members()?;
    let mut across = OpenAcross::default();
    for design in std::iter::once(members.hub).chain(members.readable) {
        if let Some(says) = finder.said_when_closed(&design)
            && let Some(open) = says.open
        {
            let name = says.name;
            let open = *open;
            across.read.push(OpenIn { design, name, open });
            continue;
        }
        let held = match finder.find(&design, until.by) {
            Ok(held) => held,
            Err(why) => {
                across.not_read.push((design, in_words(&why)));
                continue;
            }
        };
        let of = held.design();
        let view = of.view(until.stop.clone(), None);
        match of.open_now(&view) {
            Ok(open) => {
                let name = of.called();
                across.read.push(OpenIn { design, name, open });
            }
            Err(_) if until.stop.time_stopped_it() => {
                across.not_read.push((design, NOT_IN_TIME.into()));
            }
            Err(why) => across.not_read.push((design, why.to_string())),
        }
    }
    Some(across)
}

/// What is said of a design the reading's clock ended before.
pub(crate) const NOT_IN_TIME: &str =
    "it was not read in time; an open already begun goes on, so the same call again may read it";

pub(crate) fn in_words(why: &NotFound) -> String {
    match why {
        NotFound::NotInTime(_) => NOT_IN_TIME.into(),
        other => other.words().into(),
    }
}

/// What the open design `id` says of the others. A pin of itself says nothing of another.
pub fn says<D: SaysOfOthers>(design: &D, view: &D::View, id: &str) -> Result<Says, ChecksError> {
    Ok(as_pinned(id, design.called(), &design.pins_of(view)?))
}

/// What the pins of the design `id` say of the others.
fn as_pinned(id: &str, name: String, pins: &[Pin]) -> Says {
    let mut says = Says {
        design: id.into(),
        name,
        ..Says::default()
    };
    for pin in pins {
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
    says
}

/// What the design `id` says as it is closed, with what is open in it: both hold good until it is written to again. What is
/// open is left out when it cannot be read, and is then read when it is asked.
pub fn says_as_it_closes<D: SaysOfOthers>(
    design: &D,
    view: &D::View,
    id: &str,
) -> Result<Says, ChecksError> {
    let open = design.open_now(view).ok().map(Box::new);
    Ok(Says {
        open,
        ..says(design, view, id)?
    })
}
