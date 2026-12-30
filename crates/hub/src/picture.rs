//! What a page of a hub is drawn from (interface 8, section 3, "What a page is drawn from"; detailed design 9,
//! `picture.rs`): the design the call runs on and each design it pins, with what is drawn of each, how they stand to one
//! another, and the row each stands in.
//!
//! `callpath` reads it, since it holds the finder that gives open designs, when the handler of `graph_report` asks for it
//! and not before, and hands over what was read ([`Picture`]) and no way to another design. One design is held at a time
//! (choice H3), under the clock of a whole call. A design that was not read is named with why, never as one with nothing in
//! it, and one that has no place is named so.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use checks::ChecksError;
use checks::belongs_to_nothing_id;
use checks::reports::drawn::Drawn;
use kinds::common::pin::Pin;

use crate::far::Until;
use crate::finder::Finder;
use crate::place::{NOT_IN_TIME, PART_OF, SaysOfOthers, Stands, USES, in_words};

/// A design's pin of another, or of something that is no design.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pinned {
    /// The pin's own id.
    pub id: String,
    /// What the pin calls it.
    pub name: String,
    /// The design's id; none for something that is no design.
    pub design: Option<String>,
    /// Whether it is said to be a part of the design that pins it.
    pub part_of: bool,
    /// Whether the design that pins it is said to use it.
    pub uses: bool,
}

/// Whether a design was read, and what is drawn of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Read {
    /// It was: what is drawn of it, and what it pins.
    Yes(Box<Drawn>, Vec<Pinned>),
    /// It was not, for this reason.
    No(String),
}

/// One design of the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// Its id.
    pub design: String,
    /// What it calls itself, in its own project; else what whoever serves it calls it; else what a pin calls it.
    pub name: String,
    /// The row it stands in: 0 for the design the picture is of, and every other below each design that names it. None for
    /// one that no design names, whose place nobody has said.
    pub row: Option<usize>,
    /// Whether a person said it belongs to nothing.
    pub belongs_to_nothing: bool,
    /// What was read of it.
    pub read: Read,
    /// How it stands; none where that was not asked, or not worked out in time.
    pub stands: Option<Box<Stands>>,
}

/// What a page is drawn from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picture {
    /// The design the picture is of, then each it pins, in the order of its pins, then each only those name.
    pub designs: Vec<Shown>,
}

/// What is drawn of the design `here` and of each design it pins, and how they stand to one another; with `standing`,
/// how each stands too. `Err` says why `here` itself could not be read.
pub fn picture<D: SaysOfOthers>(
    finder: &dyn Finder<D>,
    here: &str,
    standing: bool,
    until: &Until,
) -> Result<Picture, String> {
    let standing = standing.then(|| half_way(until));
    let (own, nothing) = {
        let held = finder.find(here, until.by).map_err(|why| in_words(&why))?;
        let design = held.design();
        let view = design.view(until.stop.clone(), None);
        let read =
            one(design, &view, here, standing, until).map_err(|why| not_read(until, &why))?;
        let mut nothing = BTreeSet::new();
        for id in read.pins.iter().filter_map(|pin| pin.design.as_ref()) {
            let accepted = design.accepted(&view, &belongs_to_nothing_id(id));
            if accepted.map_err(|why| not_read(until, &why))? {
                nothing.insert(id.clone());
            }
        }
        (read, nothing)
    };
    let pinned = own.pins.clone();
    let mut designs = vec![own.shown(here, here)];
    let mut known: BTreeSet<String> = BTreeSet::from([here.to_string()]);
    for (id, name) in named(&pinned) {
        if !known.insert(id.clone()) {
            continue;
        }
        let read = read_one(finder, &id, standing, until);
        // A call that was stopped has no picture; one whose time ended has what was read.
        if until.stop.is_raised() && !until.stop.time_stopped_it() {
            return Err(ChecksError::Stopped.to_string());
        }
        designs.push(match read {
            Ok(read) => read.shown(&id, &name),
            Err(why) => unread(id, name, why),
        });
    }
    // A design that only another names: known by that name, and by what names it.
    let further: Vec<(String, String)> = designs
        .iter()
        .skip(1)
        .filter_map(|shown| match &shown.read {
            Read::Yes(_, pins) => Some(named(pins)),
            Read::No(_) => None,
        })
        .flatten()
        .collect();
    for (id, name) in further {
        if known.insert(id.clone()) {
            designs.push(unread(id, name, NOT_PINNED.into()));
        }
    }
    let rows = rows(&designs);
    for (shown, row) in designs.iter_mut().zip(rows) {
        shown.row = row;
        shown.belongs_to_nothing = row.is_none() && nothing.contains(&shown.design);
    }
    Ok(Picture { designs })
}

/// Why a design that only a pinned one names is not read.
const NOT_PINNED: &str =
    "the design this page was made from does not pin it, so it was not looked for";

/// When how the designs stand is worked out no longer: half of the time there is, since what is drawn of each comes first
/// and a page without the rest of the designs would be no page.
fn half_way(until: &Until) -> checks::Until {
    let now = Instant::now();
    checks::Until(
        until
            .by
            .map(|by| now + by.saturating_duration_since(now) / 2),
    )
}

/// What was read of one design.
struct One {
    name: String,
    drawn: Drawn,
    pins: Vec<Pinned>,
    stands: Option<Box<Stands>>,
}

impl One {
    /// `pin` is what a pin calls it. A design read from its export is served by nobody, and goes by its id there.
    fn shown(self, id: &str, pin: &str) -> Shown {
        let called = Some(self.name).filter(|name| name != id);
        let own = self.drawn.name.clone();
        Shown {
            design: id.into(),
            name: own.or(called).unwrap_or_else(|| pin.into()),
            row: None,
            belongs_to_nothing: false,
            read: Read::Yes(Box::new(self.drawn), self.pins),
            stands: self.stands,
        }
    }
}

fn one<D: SaysOfOthers>(
    design: &D,
    view: &D::View,
    id: &str,
    standing: Option<checks::Until>,
    until: &Until,
) -> Result<One, ChecksError> {
    let pins = design.pins_of(view)?;
    let drawn = design.drawn(view)?;
    let stands = match standing.map(|by| design.stands(view, by)) {
        None => None,
        Some(Ok(stands)) => Some(Box::new(stands)),
        // The time for it ran out, and what is drawn of the design was read.
        Some(Err(ChecksError::Stopped))
            if !until.stop.is_raised() || until.stop.time_stopped_it() =>
        {
            None
        }
        Some(Err(why)) => return Err(why),
    };
    Ok(One {
        name: design.called(),
        drawn,
        pins: pins.iter().filter_map(|pin| pinned(pin, id)).collect(),
        stands,
    })
}

fn read_one<D: SaysOfOthers>(
    finder: &dyn Finder<D>,
    id: &str,
    standing: Option<checks::Until>,
    until: &Until,
) -> Result<One, String> {
    // The finder of a person's own machine waits for no clock, so the clock is asked here.
    if until.by.is_some_and(|by| Instant::now() >= by) {
        return Err(NOT_IN_TIME.into());
    }
    let held = finder.find(id, until.by).map_err(|why| in_words(&why))?;
    let design = held.design();
    let view = design.view(until.stop.clone(), None);
    one(design, &view, id, standing, until).map_err(|why| not_read(until, &why))
}

fn not_read(until: &Until, why: &ChecksError) -> String {
    match until.stop.time_stopped_it() {
        true => NOT_IN_TIME.into(),
        false => why.to_string(),
    }
}

fn unread(design: String, name: String, why: String) -> Shown {
    Shown {
        design,
        name,
        row: None,
        belongs_to_nothing: false,
        read: Read::No(why),
        stands: None,
    }
}

/// A pin as it is shown; none for a design's pin of itself.
fn pinned(pin: &Pin, id: &str) -> Option<Pinned> {
    let design = pin.graph_id.as_deref().map(str::trim);
    let design = design.filter(|other| !other.is_empty());
    (design != Some(id)).then(|| Pinned {
        id: pin.id.clone(),
        name: match pin.name.trim() {
            "" => pin.id.clone(),
            name => name.into(),
        },
        design: design.map(str::to_string),
        part_of: pin.is(PART_OF),
        uses: pin.is(USES),
    })
}

/// The designs these pins name, each with what the pin calls it.
fn named(pins: &[Pinned]) -> Vec<(String, String)> {
    let designs = pins.iter();
    designs
        .filter_map(|pin| Some((pin.design.clone()?, pin.name.clone())))
        .collect()
}

/// The row of each design: 0 for the first, and for every other one more than the lowest row of a design that says it is a
/// part of it or used by it. None for one no design says anything of. Where designs name each other in a circle, the link that
/// closes it moves nothing, and none moves the first.
fn rows(designs: &[Shown]) -> Vec<Option<usize>> {
    let at: BTreeMap<&str, usize> = designs
        .iter()
        .enumerate()
        .map(|(n, shown)| (shown.design.as_str(), n))
        .collect();
    let below: Vec<Vec<usize>> = designs
        .iter()
        .map(|shown| match &shown.read {
            Read::Yes(_, pins) => {
                let says = pins.iter().filter(|pin| pin.part_of || pin.uses);
                says.filter_map(|pin| at.get(pin.design.as_deref()?).copied())
                    .collect()
            }
            Read::No(_) => Vec::new(),
        })
        .collect();
    let named: BTreeSet<usize> = below.iter().flatten().copied().collect();
    // Walked from the design the picture is of, then from each nobody names, then from what only a circle reaches. A design
    // is finished once all below it are, so in the reverse of that order each stands before all it names.
    let first = (0..designs.len()).filter(|n| *n == 0 || !named.contains(n));
    let mut from: Vec<usize> = first.collect();
    from.extend(0..designs.len());
    let mut state = vec![NEW; designs.len()];
    let mut finished = Vec::new();
    let mut kept: Vec<(usize, usize)> = Vec::new();
    for start in from {
        if state[start] != NEW {
            continue;
        }
        state[start] = OPEN;
        let mut walk = vec![(start, 0)];
        while let Some((here, next)) = walk.last_mut() {
            let here = *here;
            let Some(&to) = below[here].get(*next) else {
                state[here] = DONE;
                finished.push(here);
                walk.pop();
                continue;
            };
            *next += 1;
            if state[to] == OPEN || to == 0 {
                continue;
            }
            kept.push((here, to));
            if state[to] == NEW {
                state[to] = OPEN;
                walk.push((to, 0));
            }
        }
    }
    let mut row: Vec<usize> = (0..designs.len())
        .map(|n| usize::from(n != 0 && named.contains(&n)))
        .collect();
    for here in finished.into_iter().rev() {
        for &(_, to) in kept.iter().filter(|(from, _)| *from == here) {
            row[to] = row[to].max(row[here] + 1);
        }
    }
    let placed = |n: usize| n == 0 || named.contains(&n);
    (0..designs.len())
        .map(|n| placed(n).then_some(row[n]))
        .collect()
}

/// Not come to yet; being walked, with all it was reached through; walked.
const NEW: u8 = 0;
const OPEN: u8 = 1;
const DONE: u8 = 2;
