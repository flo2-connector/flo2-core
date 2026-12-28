//! The designs that are a part of this one and that no part here is said to be (interface 10, section 11, "`loop_status`: the
//! reply field `stands_to_others`"; detailed design 7).
//!
//! A design keeps a pin of each other design that is a part of it. Where a part drawn here is told in a design of its own,
//! that part holds the pin: a `CONTAINS` link from the part to it. Nothing else ties them, never a likeness of names, so one
//! that nobody has tied is a question for a person. The answer is the link, or that no part is that design, which is an
//! acknowledgement under [`no_part_is_it_id`].
//!
//! Everything read is this design's own. reflow2 0.105.0 has none of this.

use std::collections::BTreeSet;

use graph::{GraphError, Reader};
use kinds::common::pin::Pin;
use schema::names;

use crate::check::ChecksError;
use crate::finding::no_part_is_it_id;
use crate::reads::pins;
use crate::run::acknowledgement;

/// A design that is a part of this one, and that no part here is said to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotTied {
    /// Its id.
    pub design: String,
    /// What its pin calls it.
    pub name: String,
    /// The pin, which the part that is that design holds.
    pub dependency: String,
}

/// Each design a pin says is a part of this one, once, whose pin no part here holds and of which no person said that no
/// part is it. None in a design with no parts, where there is nothing to ask.
pub fn not_tied(view: &dyn Reader) -> Result<Vec<NotTied>, ChecksError> {
    let pins = pins(view)?;
    let parts: Vec<(&str, &Pin)> = pins
        .iter()
        .filter(|pin| pin.is("part_of"))
        .filter_map(|pin| Some((pin.graph_id.as_deref()?.trim(), pin)))
        .filter(|(design, _)| !design.is_empty())
        .collect();
    let mut not_tied: Vec<NotTied> = Vec::new();
    if parts.is_empty() || !has_parts(view)? {
        return Ok(not_tied);
    }
    let mut held = BTreeSet::new();
    for (design, pin) in &parts {
        if !held.contains(design) && is_held_by_a_part(view, &pin.id)? {
            held.insert(*design);
        }
    }
    for (design, pin) in parts {
        if held.contains(design) || not_tied.iter().any(|one| one.design == design) {
            continue;
        }
        if acknowledgement(view, &no_part_is_it_id(design))?.is_none() {
            not_tied.push(NotTied {
                design: design.into(),
                name: pin.name.clone(),
                dependency: pin.id.clone(),
            });
        }
    }
    Ok(not_tied)
}

/// Whether the design holds any part.
fn has_parts(view: &dyn Reader) -> Result<bool, GraphError> {
    let first = view.records_of_type(names::record::COMPONENT)?.next();
    Ok(first.transpose()?.is_some())
}

/// Whether a part holds the record `id`.
fn is_held_by_a_part(view: &dyn Reader, id: &str) -> Result<bool, GraphError> {
    for link in view.links_in(id, Some(names::link::CONTAINS))? {
        if view
            .record(names::record::COMPONENT, &link?.from)?
            .is_some()
        {
            return Ok(true);
        }
    }
    Ok(false)
}
