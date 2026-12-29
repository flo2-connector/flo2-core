//! Which designs of a hub hold already what a write made (interface 8, section 3, "What another design holds already";
//! detailed design 9, `twice.rs`).
//!
//! In a hub a thing is written once, in the design it is about, and the others refer to it. A write that makes a
//! requirement, a decision or a function goes through; then the hub's other designs are asked for a record that says the
//! same ([`kinds::common::held_elsewhere`]), and the reply names it, so that whoever wrote can refer to it instead of keeping
//! a second one. Nothing is refused, and nothing is written in any design.
//!
//! **Which designs are asked.** On a call to a hub, the hub and each member the caller may read, but the one written to. On
//! a call straight to a design behind a trusted gateway, the designs it names as a part or as used, those that name it so,
//! and what those name besides: the hubs it is in, as the pins say it. On a person's own machine, each design it pins, read
//! from its export.
//!
//! One design is held at a time (choice H3), the one written to let go before, under a clock of its own ([`TWICE_TIME`]). A
//! design that was not read in time or failed is named with why. On a person's own machine a pin that gives no way to its
//! design is passed over: `upstream_status` says that of it, and every write saying it again would not be read.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use kinds::common::held_elsewhere::{HeldAlike, Written};

use crate::far::Until;
use crate::finder::{Finder, NotFound};
use crate::place::{NOT_IN_TIME, SaysOfOthers, in_words, places, says};

/// How long the other designs may take to be asked, counted from when the write is done. An open given up on goes on, so
/// the next call finds the design open.
pub const TWICE_TIME: Duration = Duration::from_secs(3);

/// What is asked of an open design here. `tools` answers it.
pub trait HoldsAlike: SaysOfOthers {
    /// Its records that say the same as one of `written`, which the design `from` holds
    /// ([`kinds::common::held_elsewhere::held_alike`]).
    fn held_alike(
        &self,
        view: &Self::View,
        from: &str,
        written: &[Written],
    ) -> Result<Vec<HeldAlike>, String>;
}

/// A record another design holds that says the same as one written.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldIn {
    /// The design that holds it.
    pub design: String,
    /// What that design is called.
    pub called: String,
    /// The record, and the one written.
    pub alike: HeldAlike,
}

/// What the other designs answered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HeldElsewhere {
    /// What they hold already, the closest first.
    pub held: Vec<HeldIn>,
    /// Each design that was not asked, with why.
    pub not_read: Vec<(String, String)>,
}

/// The designs asked, in their order, for what was written in `of`; `here` is the design the call came to.
fn among<D: SaysOfOthers>(
    finder: &dyn Finder<D>,
    here: &str,
    of: &str,
    until: &Until,
) -> (Vec<String>, Vec<(String, String)>) {
    let but = |ids: Vec<String>| ids.into_iter().filter(|id| id != of).collect();
    if let Some(members) = finder.members() {
        let mut ids = vec![members.hub];
        ids.extend(members.readable);
        return (but(ids), Vec::new());
    }
    if let Some(pins) = finder.pins() {
        // Pins that could not be read say why on every call that is about them.
        let pinned = pins.map(|pins| pins.pinned).unwrap_or_default();
        return (
            but(pinned.into_iter().map(|p| p.design).collect()),
            Vec::new(),
        );
    }
    let Some(readable) = finder.readable() else {
        return (Vec::new(), Vec::new());
    };
    let Some(places) = places(finder, here, until) else {
        return (Vec::new(), Vec::new());
    };
    let mut related = BTreeSet::new();
    let own = finder.find(here, until.by).ok().and_then(|held| {
        let view = held.design().view(until.stop.clone(), None);
        says(held.design(), &view, here).ok()
    });
    if let Some(own) = own {
        related.extend(own.parts);
        related.extend(own.uses);
    }
    for names in places.named_by(here) {
        related.insert(names.by.design.clone());
        related.extend(names.by.parts.iter().cloned());
        related.extend(names.by.uses.iter().cloned());
    }
    let ids = readable.into_iter().filter(|id| related.contains(id));
    // One that was not read may be a hub this design is in, with members nobody then knows to ask.
    (but(ids.collect()), places.not_read)
}

/// What the hub's other designs hold already of what a write made in the design `of`; `here` is the design the call came
/// to. Empty where the call can reach no other design.
pub fn held_elsewhere<D: HoldsAlike>(
    finder: &dyn Finder<D>,
    here: &str,
    of: &str,
    written: &[Written],
    until: &Until,
) -> HeldElsewhere {
    let mut found = HeldElsewhere::default();
    if written.is_empty() {
        return found;
    }
    let (among, unread) = among(finder, here, of, until);
    found.not_read = unread;
    let on_ones_own = finder.pins().is_some();
    for id in among {
        if found.not_read.iter().any(|(unread, _)| *unread == id) {
            continue;
        }
        if until.by.is_some_and(|by| Instant::now() >= by) {
            found.not_read.push((id, NOT_IN_TIME.into()));
            continue;
        }
        let held = match finder.find(&id, until.by) {
            Ok(held) => held,
            Err(NotFound::NotRead { .. } | NotFound::NotHere(_)) if on_ones_own => continue,
            Err(why) => {
                found.not_read.push((id, in_words(&why)));
                continue;
            }
        };
        let design = held.design();
        let view = design.view(until.stop.clone(), None);
        match design.held_alike(&view, of, written) {
            Ok(alike) => {
                let of_it = alike.into_iter().map(|alike| HeldIn {
                    design: id.clone(),
                    called: design.called(),
                    alike,
                });
                found.held.extend(of_it);
            }
            Err(_) if until.stop.time_stopped_it() => {
                found.not_read.push((id, NOT_IN_TIME.into()));
            }
            Err(why) => found.not_read.push((id, why)),
        }
    }
    found
        .held
        .sort_by(|a, b| b.alike.close.total_cmp(&a.alike.close));
    found
}
