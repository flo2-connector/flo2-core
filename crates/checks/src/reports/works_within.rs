//! What an agent is handed before it changes something that carries out a function: the part the function is given to, what
//! that part may use, and the specs of that part's interfaces (interface 10, section 11, "`propagate_from`: the reply field
//! `works_within`"; detailed design 7).
//!
//! It is read from the records a change starts from, whatever they are: a function; a part; or a thing that carries one out,
//! a drawing, a casting plan, a chapter or a file of code, by what it REALIZES. It reads what is on record and judges
//! nothing. What an accepted decision has withdrawn is left out. reflow2 0.105.0 has none of this.

use std::collections::BTreeSet;

use graph::{Properties, Reader};
use schema::names;
use views::Kept;

use crate::check::ChecksError;
use crate::gaps::common::{name_of, text};
use crate::gaps::stands::Stands;

/// A record by its id and name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Called {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
}

/// A function the change is about, and the parts it is given to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionAt {
    /// The function.
    pub function: Called,
    /// The ids of the parts it is given to: none when nobody has said, in a design that has parts.
    pub parts: Vec<String>,
}

/// An interface of a part.
#[derive(Debug, Clone, PartialEq)]
pub struct InterfaceOf {
    /// The interface.
    pub interface: Called,
    /// The parts that provide it, when the part itself only uses it.
    pub provided_by: Vec<Called>,
    /// What is stored of it: its description, its spec and the fields of its contract.
    pub stored: Properties,
}

/// A part, and what whoever works in it has to keep to.
#[derive(Debug, Clone, PartialEq)]
pub struct PartAt {
    /// The part.
    pub part: Called,
    /// The parts it may use: those it is said to depend on.
    pub may_use: Vec<Called>,
    /// The interfaces it provides, in order of id.
    pub provides: Vec<InterfaceOf>,
    /// The interfaces it uses, in order of id.
    pub uses: Vec<InterfaceOf>,
}

/// What the change is to keep within.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorksWithin {
    /// The functions the change is about, in order of id.
    pub functions: Vec<FunctionAt>,
    /// The parts, in order of id: each a function is given to, and each the change itself starts from.
    pub parts: Vec<PartAt>,
}

/// What is handed on of an interface: what it is, and what whoever builds to it has to keep.
const SPEC: [&str; 12] = [
    "description",
    "medium",
    "paradigm",
    "payload_format",
    "payload_schema",
    "endpoint",
    "operations",
    "units",
    "auth",
    "transport_security",
    "error_model",
    "spec",
];

/// What the schema stores where nobody has said.
const NOT_SAID: &str = "unspecified";

/// What a change that starts from `seeds` is to keep within.
pub fn works_within(
    view: &dyn Reader,
    views: &dyn Kept,
    seeds: &[String],
) -> Result<WorksWithin, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut functions = BTreeSet::new();
    let mut parts = BTreeSet::new();
    for seed in seeds {
        let mut about = stands.near_ends(seed, names::link::REALIZES)?.stand;
        about.push(seed.clone());
        for id in about {
            functions.extend(called(view, names::record::CAPABILITY, &id)?);
            parts.extend(called(view, names::record::COMPONENT, &id)?);
        }
    }
    let mut at = Vec::new();
    for function in functions {
        let mut given_to = Vec::new();
        for id in stands
            .near_ends(&function.id, names::link::ALLOCATED_TO)?
            .stand
        {
            if let Some(part) = called(view, names::record::COMPONENT, &id)? {
                given_to.push(part.id.clone());
                parts.insert(part);
            }
        }
        // Where nothing is a part yet, that a function is given to none says nothing: the design is not that far.
        if given_to.is_empty() && view.count_records(Some(names::record::COMPONENT))? == 0 {
            continue;
        }
        at.push(FunctionAt {
            function,
            parts: given_to,
        });
    }
    Ok(WorksWithin {
        functions: at,
        parts: parts
            .into_iter()
            .map(|part| part_at(stands, part))
            .collect::<Result<_, _>>()?,
    })
}

/// One part with what it may use and its interfaces.
fn part_at(stands: Stands<'_>, part: Called) -> Result<PartAt, ChecksError> {
    let view = stands.view();
    let mut may_use = Vec::new();
    for id in stands.near_ends(&part.id, names::link::DEPENDS_ON)?.stand {
        may_use.extend(called(view, names::record::COMPONENT, &id)?);
    }
    let mut provides = Vec::new();
    for id in stands.near_ends(&part.id, names::link::PROVIDES)?.stand {
        provides.extend(interface(view, &id)?);
    }
    let mut uses = Vec::new();
    for id in stands.near_ends(&part.id, names::link::CONSUMES)?.stand {
        let Some(mut used) = interface(view, &id)? else {
            continue;
        };
        for by in stands.far_ends(&id, names::link::PROVIDES)?.stand {
            used.provided_by
                .extend(called(view, names::record::COMPONENT, &by)?);
        }
        uses.push(used);
    }
    Ok(PartAt {
        part,
        may_use,
        provides,
        uses,
    })
}

fn interface(view: &dyn Reader, id: &str) -> Result<Option<InterfaceOf>, ChecksError> {
    let Some(record) = view.record(names::record::INTERFACE, id)? else {
        return Ok(None);
    };
    let mut stored = Properties::new();
    for field in SPEC {
        match record.properties.get(field) {
            Some(value) if text(&record.properties, field) != Some(NOT_SAID) => {
                stored.insert(field.to_string(), value.clone());
            }
            _ => {}
        }
    }
    Ok(Some(InterfaceOf {
        interface: Called {
            name: name_of(&record),
            id: record.id,
        },
        provided_by: Vec::new(),
        stored,
    }))
}

/// The record by its id and name, when it is one of the type.
fn called(view: &dyn Reader, of: &str, id: &str) -> Result<Option<Called>, ChecksError> {
    Ok(view.record(of, id)?.map(|record| Called {
        name: name_of(&record),
        id: record.id,
    }))
}
