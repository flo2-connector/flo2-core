//! Which open increments a walk's radius reaches: the reading `propagate_from`'s handler asks once the walk has
//! answered, for the field `increments_reached` of its reply (interface 18, section 2; interface 10, section 11;
//! detailed design 15, "The open increments a change's radius reaches").
//!
//! It is no report and no check: it runs no check, is never cut to a size and writes nothing. reflow2 0.105.0 has
//! none of it, and the walk and what it answers are as they were.
//!
//! The radius is every seed a record holds and every record the walk reached. It reaches an open increment when one
//! of those records touches the increment, by the one reading of that. The ids that touch an open increment are
//! `views`' to keep (2026-12-17): read from the increment's side by the table of chains a write's reading is driven
//! from, which `kinds` hands `views` as data, held from the first ask for that increment and changed in place at
//! each commit (interface 14, section 2, "the ids chained to a record"). This reading asks the kept results for
//! them and sets them against the ids of the radius, with no read of its own. Nothing is asked of the radius's
//! records, so the reading takes the ids of the walk's answer and nothing else: not a record's distance, not the
//! depth the walk was held to, and not which links the walk crosses. A radius of any size is read whole. A test
//! holds that this names exactly what the reading of a write names when it is asked of every record of the radius
//! (`crates/planning/tests/the_increments_a_radius_reaches.rs`).

use std::collections::{BTreeSet, HashSet};

use checks::ChecksError;
use checks::plans::{IncrementsReached, Open};
use checks::reports::propagate::BlastRadius;
use graph::Reader;
use views::Kept;

use crate::below::Below;
use crate::increment::{as_open, open_records};

/// The open increments the radius of `radius` reaches on the design as `view` holds it, or nothing on a design with
/// no open increment. `radius` is the walk's answer, whole; its ids alone are read. `kept` is the kept results of
/// the same view. For each open increment, in order of id: its own id is looked for among the radius's first, which
/// asks nothing; then the ids that touch it are asked of `kept`, and the increment is reached when one of them is an
/// id of the radius. The kept results read the increment's plan the first time it is asked about and never again
/// while the increment is open. No change event is followed: the walk does not cross CHANGED, so what an event in
/// the radius changed is not in the radius.
pub fn increments_reached<B: Below>(
    view: &dyn Reader,
    kept: &dyn Kept,
    radius: &BlastRadius,
) -> Result<Option<IncrementsReached>, ChecksError> {
    let open: Vec<Open> = open_records::<B>(view)?.iter().map(as_open).collect();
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
        if reaches(kept, &in_radius, &increment.epoch_id)? {
            reached.push(increment);
        }
    }
    Ok(Some(IncrementsReached {
        reached,
        records_in_radius,
    }))
}

/// Whether one of the ids that touch the increment `epoch_id` is an id of the radius. The increment's own id is
/// looked for first, and the kept ids are asked for only when it is not there. The two sets are then set against
/// each other from the smaller one, id by id, with no read.
fn reaches(
    kept: &dyn Kept,
    in_radius: &HashSet<&str>,
    epoch_id: &str,
) -> Result<bool, ChecksError> {
    if in_radius.contains(epoch_id) {
        return Ok(true);
    }
    let touching = kept.chained_to(epoch_id)?;
    Ok(if touching.count() <= in_radius.len() {
        touching.ids().any(|id| in_radius.contains(id))
    } else {
        in_radius.iter().any(|id| touching.contains(id))
    })
}
