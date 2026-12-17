//! Which open increments a walk's radius reaches: the reading `propagate_from`'s handler asks once the walk has
//! answered, for the field `increments_reached` of its reply (interface 6, section 3; interface 10, section 11;
//! detailed design 7, "The open increments a change's radius reaches").
//!
//! It is no report and no check: it runs no check, takes no kept results, is never cut to a size and writes
//! nothing. reflow2 0.105.0 has none of it, and the walk and what it answers are as they were.
//!
//! The radius is every seed a record holds and every record the walk reached. It reaches an open increment when one
//! of those records touches the increment, by the one reading of that. It is read from the increments' side
//! (2026-12-16): the ids that touch an open increment are read from the increment, by the table of chains a write's
//! reading is driven from (`reports/increment.rs`, `touching`), and the increment is reached when one of them is an
//! id of the radius. Nothing is asked of the radius's records, so the reading takes the ids of the walk's answer
//! and nothing else: not a record's distance, not the depth the walk was held to, and not which links the walk
//! crosses. A radius of any size is read whole. A test holds that this names exactly what the reading of a write
//! names when it is asked of every record of the radius (`crates/checks/tests/the_increments_a_radius_reaches.rs`).

use std::collections::{BTreeSet, HashSet};

use graph::Reader;

use super::radius::BlastRadius;
use crate::ChecksError;
use crate::reports::increment::{Open, as_open, open_records, touching};

/// The open increments a walk's radius reaches, with what they were worked out from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncrementsReached {
    /// The open increments the radius reaches, in order of id.
    pub reached: Vec<Open>,
    /// How many records the radius holds: each seed that a record holds and each record the walk reached, each
    /// once.
    pub records_in_radius: usize,
}

/// The open increments the radius of `radius` reaches on the design as `view` holds it, or nothing on a design with
/// no open increment. `radius` is the walk's answer, whole; its ids alone are read. For each open increment, in
/// order of id, the ids that touch it are taken one at a time until one of them is an id of the radius: its own id
/// first, with no read, and then what is scheduled for it and what delivers that, read from the increment's side.
/// No change event is followed: the walk does not cross CHANGED, so what an event in the radius changed is not in
/// the radius.
pub fn increments_reached(
    view: &dyn Reader,
    radius: &BlastRadius,
) -> Result<Option<IncrementsReached>, ChecksError> {
    let open: Vec<Open> = open_records(view)?.iter().map(as_open).collect();
    if open.is_empty() {
        return Ok(None);
    }
    let unknown: HashSet<&str> = radius.unknown_seeds.iter().map(String::as_str).collect();
    // A seed given twice is one record of the radius; the records reached are each listed once, and no seed is
    // among them.
    let seeds: BTreeSet<&str> = radius
        .seeds
        .iter()
        .map(String::as_str)
        .filter(|seed| !unknown.contains(seed))
        .collect();
    let records_in_radius = seeds.len() + radius.impacted.len();
    let in_radius: HashSet<&str> = seeds
        .iter()
        .copied()
        .chain(radius.impacted.iter().map(|n| n.node_id.as_str()))
        .collect();

    let mut reached = Vec::new();
    for increment in open {
        if reaches(view, &in_radius, &increment.epoch_id)? {
            reached.push(increment);
        }
    }
    Ok(Some(IncrementsReached {
        reached,
        records_in_radius,
    }))
}

/// Whether one of the ids that touch the increment `epoch_id` is an id of the radius. The reading stops at the
/// first that is; when the radius does not reach the increment, the increment's plan is read to its end.
fn reaches(
    view: &dyn Reader,
    in_radius: &HashSet<&str>,
    epoch_id: &str,
) -> Result<bool, ChecksError> {
    for id in touching(view, epoch_id) {
        if in_radius.contains(id?.as_str()) {
            return Ok(true);
        }
    }
    Ok(false)
}
