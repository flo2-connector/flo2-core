//! Which open increments a walk's radius reaches: the reading `propagate_from`'s handler asks once the walk has
//! answered, for the field `increments_reached` of its reply (interface 6, section 3; interface 10, section 11;
//! detailed design 7, "The open increments a change's radius reaches").
//!
//! It is no report and no check: it runs no check, takes no kept results, is never cut to a size and writes
//! nothing. reflow2 0.105.0 has none of it, and the walk and what it answers are as they were.
//!
//! The radius is every seed a record holds and every record the walk reached. It reaches an open increment when one
//! of those records touches the increment, by the one reading of that ([`touched`]). It is worked out from the walk
//! already made. The walk crosses SCHEDULED_FOR, SATISFIES, REALIZES and VERIFIES and no rule of it stops at one of
//! them, so an increment that a record nearer than the last depth touches has its own record in the radius, and is
//! found there with no read. Only a record at the depth the walk was held to can lead to an increment the walk did
//! not reach, so only those records are read, and only when an open increment is still to be found. A test holds
//! that this names exactly what the one reading names over the whole radius
//! (`crates/checks/tests/the_increments_a_radius_reaches.rs`).

use std::collections::{BTreeSet, HashSet};

use graph::Reader;

use super::radius::BlastRadius;
use crate::ChecksError;
use crate::reports::increment::{Open, as_open, open_records, touched};

/// The most records at the last depth whose links are read: the size past which a write's list of changes is not
/// read either.
const READ_AT_MOST: usize = graph::LIST_LIMIT;

/// The open increments a walk's radius reaches, with what they were worked out from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncrementsReached {
    /// The open increments the radius reaches, in order of id.
    pub reached: Vec<Open>,
    /// How many records the radius holds: each seed that a record holds and each record the walk reached, each
    /// once.
    pub records_in_radius: usize,
    /// How many records are at the last depth, when they are more than this reading follows the links of. Their
    /// links were then not read, and `reached` holds the open increments whose own record is in the radius.
    pub links_not_read: Option<usize>,
}

/// The open increments the radius of `radius` reaches on the design as `view` holds it, or nothing on a design with
/// no open increment. `radius` is the walk's answer, whole. An increment whose own record is in the radius is found
/// with no read; then, while one is still to be found, the records at the last depth are read by [`touched`], with
/// no change events: the walk does not cross CHANGED, so what an event in the radius changed is not in the radius.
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

    // An increment's own record first, which needs no read.
    let is_open: HashSet<&str> = open.iter().map(|o| o.epoch_id.as_str()).collect();
    let mut found: BTreeSet<String> = seeds
        .iter()
        .copied()
        .chain(radius.impacted.iter().map(|n| n.node_id.as_str()))
        .filter(|id| is_open.contains(id))
        .map(str::to_string)
        .collect();

    // Then the records at the last depth, for the open increments still to be found. With no link walked the last
    // depth is the seeds themselves.
    let mut links_not_read = None;
    let left: Vec<Open> = open
        .iter()
        .filter(|o| !found.contains(&o.epoch_id))
        .cloned()
        .collect();
    if !left.is_empty() {
        let last: BTreeSet<String> = if radius.max_depth == 0 {
            seeds.iter().map(|seed| seed.to_string()).collect()
        } else {
            radius
                .impacted
                .iter()
                .filter(|n| n.distance == radius.max_depth)
                .map(|n| n.node_id.clone())
                .collect()
        };
        if last.len() > READ_AT_MOST {
            links_not_read = Some(last.len());
        } else if !last.is_empty() {
            found.extend(touched(view, &last, &BTreeSet::new(), &left)?);
        }
    }

    Ok(Some(IncrementsReached {
        reached: open
            .into_iter()
            .filter(|o| found.contains(&o.epoch_id))
            .collect(),
        records_in_radius,
        links_not_read,
    }))
}
