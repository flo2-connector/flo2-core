//! The functions whose work sits in parts other than the one they are given to (interface 10, section 11, "`detect_gaps`
//! and `loop_status`: the reply field `work_elsewhere`"; detailed design 7).
//!
//! What carries a function out REALIZES it, whatever it is: a drawing, a model, a document, a made piece, a file of code.
//! Where that thing also REALIZES a part, it says where the work sits, and this reads the two beside the part the function
//! is ALLOCATED_TO. It reads what the design has on record; how the design learns what was really built is not asked here.
//!
//! It is a question for a person and never a defect, since some spread is meant. The answer that it is, an acknowledgement
//! under [`meant_to_be_in_id`], is of the function and one part: work that turns up in another part is asked about for
//! itself. A part inside the function's own, or one that holds it, is no other part. reflow2 0.105.0 has
//! none of this.

use std::collections::{BTreeMap, BTreeSet};

use graph::Reader;
use schema::names;
use views::Kept;

use crate::check::ChecksError;
use crate::finding::meant_to_be_in_id;
use crate::gaps::common::{is_parked, name_of, under_open_deferral};
use crate::gaps::stands::Stands;
use crate::run::acknowledgement;
use crate::shared::live_records;

/// A part that holds work of a function that is given to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elsewhere {
    /// The part's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The ids of what carries the function out there.
    pub by: Vec<String>,
}

/// A function whose work sits, all or some of it, in parts it is not given to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkedElsewhere {
    /// The function's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The ids of the parts it is given to.
    pub given_to: Vec<String>,
    /// Whether some of its work sits in a part it is given to.
    pub some_at_home: bool,
    /// The other parts its work sits in and nobody said it is meant to, in order of id.
    pub elsewhere: Vec<Elsewhere>,
}

/// The functions to ask about, and how much of the design could be read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkElsewhere {
    /// The functions, those with no work at home first, then by id.
    pub functions: Vec<WorkedElsewhere>,
    /// How many functions given to a part have something that carries them out and is tied to a part.
    pub read: usize,
    /// How many have something that carries them out and none of it tied to a part, so that nothing can be said of them.
    pub not_readable: usize,
}

/// The functions of this design whose work sits in other parts than their own.
pub fn work_elsewhere(view: &dyn Reader, views: &dyn Kept) -> Result<WorkElsewhere, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut parts = BTreeMap::new();
    for part in live_records(view, views, names::record::COMPONENT)? {
        parts.insert(part.id.clone(), name_of(&part));
    }
    let mut out = WorkElsewhere::default();
    if parts.is_empty() {
        return Ok(out);
    }
    let mut within = Within {
        stands,
        held_by: BTreeMap::new(),
    };
    let mut sits_in: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for function in live_records(view, views, names::record::CAPABILITY)? {
        let mut given_to = stands
            .near_ends(&function.id, names::link::ALLOCATED_TO)?
            .stand;
        given_to.retain(|id| parts.contains_key(id));
        if given_to.is_empty() {
            continue;
        }
        let carried_by = stands.far_ends(&function.id, names::link::REALIZES)?.stand;
        if carried_by.is_empty() {
            continue;
        }
        let (mut some_at_home, mut elsewhere) = (false, BTreeMap::<String, Vec<String>>::new());
        for thing in carried_by {
            if !sits_in.contains_key(&thing) {
                let mut at = stands.near_ends(&thing, names::link::REALIZES)?.stand;
                at.retain(|id| parts.contains_key(id));
                sits_in.insert(thing.clone(), at);
            }
            let at = &sits_in[&thing];
            let mut at_home = false;
            for part in at {
                at_home = at_home || within.is_one_of(part, &given_to)?;
            }
            some_at_home |= at_home;
            if !at_home {
                for part in at {
                    elsewhere
                        .entry(part.clone())
                        .or_default()
                        .push(thing.clone());
                }
            }
        }
        if !some_at_home && elsewhere.is_empty() {
            out.not_readable += 1;
            continue;
        }
        out.read += 1;
        let mut to_ask = Vec::new();
        for (part, by) in elsewhere {
            if acknowledgement(view, &meant_to_be_in_id(&function.id, &part))?.is_none() {
                to_ask.push(Elsewhere {
                    name: parts[&part].clone(),
                    id: part,
                    by,
                });
            }
        }
        if to_ask.is_empty()
            || under_open_deferral(view, &function.id)?
            || is_parked(view, &function.id)?
        {
            continue;
        }
        out.functions.push(WorkedElsewhere {
            name: name_of(&function),
            id: function.id,
            given_to,
            some_at_home,
            elsewhere: to_ask,
        });
    }
    out.functions
        .sort_by(|a, b| (a.some_at_home, &a.id).cmp(&(b.some_at_home, &b.id)));
    Ok(out)
}

/// Which parts hold which, read once for each part asked about.
struct Within<'a> {
    stands: Stands<'a>,
    held_by: BTreeMap<String, BTreeSet<String>>,
}

impl Within<'_> {
    /// Whether the part is one of these, stands inside one, or holds one.
    fn is_one_of(&mut self, part: &str, own: &[String]) -> Result<bool, ChecksError> {
        if own.iter().any(|id| id == part) {
            return Ok(true);
        }
        let around = self.all_that_hold(part)?;
        if own.iter().any(|id| around.contains(id)) {
            return Ok(true);
        }
        for id in own {
            if self.all_that_hold(id)?.contains(part) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Every part that holds this one, however far out; a circle of parts ends where it closes.
    fn all_that_hold(&mut self, part: &str) -> Result<BTreeSet<String>, ChecksError> {
        if let Some(found) = self.held_by.get(part) {
            return Ok(found.clone());
        }
        let (mut found, mut next) = (BTreeSet::new(), vec![part.to_string()]);
        while let Some(id) = next.pop() {
            for holder in self.stands.far_ends(&id, names::link::CONTAINS)?.stand {
                if found.insert(holder.clone()) {
                    next.push(holder);
                }
            }
        }
        self.held_by.insert(part.to_string(), found.clone());
        Ok(found)
    }
}
