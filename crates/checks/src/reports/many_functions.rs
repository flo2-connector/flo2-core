//! The parts of this design that are given many functions and hold no parts of their own (interface 10, section 11,
//! "`detect_gaps` and `loop_status`: the reply field `one_box`"; detailed design 7).
//!
//! Every other reading of how a design is divided needs several parts before it can speak, so a design of one big box
//! read clean. This one names the box. It is a question for a person and never a defect: one box can be right, and the
//! answer that it is, an acknowledgement under [`one_box_is_right_id`], is kept and not asked again.
//!
//! Left out is a part that is withdrawn, deferred or parked, and one whose inside is told in a design of its own: it holds
//! the pin of a design that is a part of this one. reflow2 0.105.0 has none of this.

use std::collections::BTreeSet;

use graph::Reader;
use schema::names;
use views::Kept;

use crate::check::ChecksError;
use crate::finding::one_box_is_right_id;
use crate::gaps::common::{is_parked, name_of, under_open_deferral};
use crate::gaps::stands::Stands;
use crate::reads::pins;
use crate::run::acknowledgement;
use crate::shared::live_records;

/// How many functions in one undivided part are many.
pub const MANY: usize = 10;

/// How many are many when the part holds three in four, or more, of all the functions that are given to a part: a small
/// design, or one just begun, where one box holds nearly everything. Not "more than half": of eleven functions split in two
/// one part holds six, and a split made as it was asked for would be asked about again.
pub const MANY_OF_A_FEW: usize = 6;

/// A part given many functions, with no parts inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManyFunctions {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// How many functions it is given.
    pub functions: usize,
}

/// The parts given many functions, and how many functions of the design are given to a part at all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OneBox {
    /// The parts to ask about, the one with the most functions first, then by id.
    pub parts: Vec<ManyFunctions>,
    /// How many functions are given to a part.
    pub given: usize,
}

/// The parts of this design a person is to be asked about.
pub fn many_functions(view: &dyn Reader, views: &dyn Kept) -> Result<OneBox, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut told_elsewhere = BTreeSet::new();
    for pin in pins(view)? {
        if pin.graph_id.is_some() && pin.is("part_of") {
            told_elsewhere.insert(pin.id.clone());
        }
    }
    let mut given = BTreeSet::new();
    let mut undivided = Vec::new();
    for part in live_records(view, views, names::record::COMPONENT)? {
        let functions = stands.far_ends(&part.id, names::link::ALLOCATED_TO)?.stand;
        let count = functions.len();
        given.extend(functions);
        if count < MANY_OF_A_FEW {
            continue;
        }
        let mut divided = false;
        for inside in stands.near_ends(&part.id, names::link::CONTAINS)?.stand {
            if told_elsewhere.contains(&inside)
                || view.record(names::record::COMPONENT, &inside)?.is_some()
            {
                divided = true;
                break;
            }
        }
        if !divided {
            undivided.push((count, part));
        }
    }
    let given = given.len();
    let is_many = |count: usize| count >= MANY || count * 4 >= given * 3;
    undivided.retain(|(count, _)| is_many(*count));
    let mut parts = Vec::new();
    for (functions, part) in undivided {
        if under_open_deferral(view, &part.id)?
            || is_parked(view, &part.id)?
            || acknowledgement(view, &one_box_is_right_id(&part.id))?.is_some()
        {
            continue;
        }
        parts.push(ManyFunctions {
            name: name_of(&part),
            id: part.id,
            functions,
        });
    }
    parts.sort_by(|a, b| b.functions.cmp(&a.functions).then(a.id.cmp(&b.id)));
    Ok(OneBox { parts, given })
}
