//! Two readings of the functions a write changed something of. The first is a function a write left built with no
//! requirement behind it: the reading behind the member `built_with_no_requirement` of a write's `increment`, which
//! `tools` asks after a write's commit (interface 6, section 3; interface 10, section 11; detailed design 7, "A
//! function built with no requirement behind it"). It is the eighth step of the increment "increments have teeth"
//! (2026-12-17): a function marked built with no requirement behind it is named in the reply to the write, the gap
//! that lists it keeps listing it, and the write is never refused.
//!
//! It is no report and no check: it runs no check and writes nothing. reflow2 0.105.0 has the gap check and not
//! this reading.
//!
//! Nothing is worked out here a second time. A function is a Capability record, and it is built when its `status`
//! reads `realized` or `verified`. Whether a requirement is behind it is the gap check's own function
//! (`satisfies_nothing`), so the finding `unmotivated_capability` and the line read that the same way. What the
//! design says to leave alone is read as the gaps read it, each by the one function that says what the word means:
//! withdrawn by the definition `kinds` gives `views` ([`views::Withdrawn::is_withdrawn_in`], the function the kept
//! set is moved forward with), an open deferral by `under_open_deferral`, and an acknowledged finding by
//! `acknowledgement` of the id the check's finding has (`finding_for`).
//!
//! The reading is handed the entries of the write's list of changes, and which entries matter is this module's to
//! know. A function is looked at when the write changed something the reading reads of it: the function was made
//! or its `status` moved; a SATISFIES link out of it was deleted; a requirement it satisfies was withdrawn or dropped,
//! which is behind nothing any more (the owner's word of 2026-12-23); or the write took back what set it aside, which
//! is a withdrawal, a deferral or an acknowledgement. A link drawn, and a decision or a marker made, can only set a
//! function aside, and a function set aside is not named.
//!
//! Nothing is scanned (interface 7, rule 10): each read is of one record by its id, of the links at one record, or
//! one ask of the index, so what is read grows with what the write named and never with the size of the design.
//!
//! The second is a function a write made, or took the last part from, that no module delivers: the reading behind
//! the field `with_no_module` of a write's reply, step 7 of the increment "a change leaves something owed"
//! (2026-12-18), [`with_no_module`]. It reads as the gap check `unallocated_capabilities` reads, with that check's
//! own functions, so the field names a function exactly when `detect_gaps` lists it open.

use std::collections::BTreeSet;

use graph::{Change, Reader};
use schema::names;
use views::Withdrawn;

use crate::ChecksError;
use crate::finding::{acknowledgement_id, is_an_acknowledgement};
use crate::gaps::common::{into, out_of, subject_of, text, under_open_deferral};
use crate::gaps::stands::Stands;
use crate::gaps::unallocated_capabilities::{
    PARTS, PROVIDED_BY, finding_for as unallocated_finding_for, holds_a_part, provided_by_no_part,
};
use crate::gaps::unmotivated_capabilities::{finding_for, satisfies_nothing};
use crate::reports::increment::name_as_shown;
use crate::run::acknowledgement;

/// The two values of `status` a built function reads, as the other checks read them.
const BUILT: [&str; 2] = ["realized", "verified"];

/// One function a write left built with no requirement behind it, as it is named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltFunction {
    /// The Capability record's id.
    pub id: String,
    /// Its name as an item is shown (`name_as_shown`, said once for every such item): cut as an increment's name
    /// is cut, and none when the record holds none, or a blank one.
    pub name: Option<String>,
    /// Whether the name was cut.
    pub name_cut: bool,
    /// Its `status`: `realized` or `verified`.
    pub status: String,
}

/// The functions a write left built with no requirement behind it. Never empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltWithNoRequirement {
    /// Every one of them, in order of id.
    pub functions: Vec<BuiltFunction>,
}

/// The functions a write left built with no requirement behind it, or nothing. `changes` is the entries of the
/// write's list of changes, and `view` reads the design after the commit.
///
/// A function is answered when the write changed something the reading reads of it, it is built, no SATISFIES link
/// runs out of it to a requirement still wanted, no accepted decision has withdrawn it, it is under no open deferral
/// and its finding is not acknowledged. Each test is asked only when the one before did not settle it.
pub fn built_with_no_requirement(
    view: &dyn Reader,
    changes: &[Change],
) -> Result<Option<BuiltWithNoRequirement>, ChecksError> {
    let mut withdrawn: Option<Withdrawn> = None;
    let mut functions = Vec::new();
    for id in looked_at(view, changes)? {
        let Some(record) = view.record(names::record::CAPABILITY, &id)? else {
            continue;
        };
        let Some(status) = text(&record.properties, "status").filter(|s| BUILT.contains(s)) else {
            continue;
        };
        if !satisfies_nothing(Stands::of(view, None), &id)? {
            continue;
        }
        // What withdraws a record is `kinds`' definition, asked for once, and only by a write that needs it.
        let definition = withdrawn
            .get_or_insert_with(|| kinds::common::definitions::view_definitions().withdrawn);
        if definition.is_withdrawn_in(view, &id)? || under_open_deferral(view, &id)? {
            continue;
        }
        if acknowledgement(view, &finding_for(&id))?.is_some() {
            continue;
        }
        let (name, name_cut) = name_as_shown(&record);
        functions.push(BuiltFunction {
            status: status.to_string(),
            id,
            name,
            name_cut,
        });
    }
    Ok((!functions.is_empty()).then_some(BuiltWithNoRequirement { functions }))
}

/// The ids to look at, each once, in order of id: every record the entries show the write may have left built with
/// no requirement behind it. An id here need not be a function; the reading finds that out with one read.
///
/// From the entries alone: a Capability made, or one whose `status` changed; the `from` end of a SATISFIES link
/// deleted; the `to` end of an OBSOLETES link deleted; the `from` end of a HAS_TEMPORAL_FACT link deleted, which
/// is the paired link of a deferral marker's `subject_id`; and the `from` end of a GOVERNED_BY link deleted that
/// ran to the decision acknowledging that record's finding, which is deleted before that decision is.
///
/// At one read each: for a Decision whose `status` changed, the records its OBSOLETES links end at, and, when its
/// id is an acknowledgement's, the records governed by it whose finding it acknowledges; for a TemporalFact whose
/// `valid_to` or `fact_type` changed, and for the fact an INVALIDATES link was drawn to, the record it names; and for a
/// requirement the write left withdrawn or dropped, the functions that satisfy it: its `status` moved, an OBSOLETES link
/// was drawn to it, or the decision one leaves was accepted.
fn looked_at(view: &dyn Reader, changes: &[Change]) -> Result<BTreeSet<String>, ChecksError> {
    let stands = Stands::of(view, None);
    let mut ids = BTreeSet::new();
    for change in changes {
        match change {
            Change::RecordCreated { record_type, id }
                if record_type == names::record::CAPABILITY =>
            {
                ids.insert(id.clone());
            }
            Change::RecordChanged {
                record_type,
                id,
                properties,
            } => {
                let moved = |name: &str| properties.iter().any(|p| p == name);
                match record_type.as_str() {
                    names::record::CAPABILITY if moved("status") => {
                        ids.insert(id.clone());
                    }
                    names::record::REQUIREMENT if moved("status") => {
                        if stands.is_dropped(id)? {
                            ids.extend(satisfying(view, id)?);
                        }
                    }
                    names::record::DECISION if moved("status") => {
                        for link in out_of(view, id, names::link::OBSOLETES)? {
                            if stands.is_withdrawn(&link.to)? {
                                ids.extend(satisfying(view, &link.to)?);
                            }
                            ids.insert(link.to);
                        }
                        if is_an_acknowledgement(id) {
                            for link in into(view, id, names::link::GOVERNED_BY)? {
                                if acknowledges(id, &link.from) {
                                    ids.insert(link.from);
                                }
                            }
                        }
                    }
                    names::record::TEMPORAL_FACT if moved("valid_to") || moved("fact_type") => {
                        ids.extend(subject_of(view, id)?);
                    }
                    _ => {}
                }
            }
            Change::LinkDeleted {
                link_type,
                from,
                to,
            } => match link_type.as_str() {
                names::link::SATISFIES | names::link::HAS_TEMPORAL_FACT => {
                    ids.insert(from.clone());
                }
                names::link::OBSOLETES => {
                    ids.insert(to.clone());
                }
                names::link::GOVERNED_BY if acknowledges(to, from) => {
                    ids.insert(from.clone());
                }
                _ => {}
            },
            Change::LinkCreated { link_type, to, .. } if link_type == names::link::INVALIDATES => {
                ids.extend(subject_of(view, to)?);
            }
            Change::LinkCreated { link_type, to, .. }
                if link_type == names::link::OBSOLETES && stands.is_withdrawn(to)? =>
            {
                ids.extend(satisfying(view, to)?);
            }
            _ => {}
        }
    }
    Ok(ids)
}

/// The records a SATISFIES link runs from into the requirement `id`, which it no longer motivates once it is withdrawn
/// or dropped.
fn satisfying(view: &dyn Reader, id: &str) -> Result<Vec<String>, ChecksError> {
    Ok(into(view, id, names::link::SATISFIES)?
        .into_iter()
        .map(|l| l.from)
        .collect())
}

/// The functions a write made, or took the last part from, that no part provides, in order of id; none when there
/// are none. `changes` is the entries of the write's list of changes, and `view` reads the design after the commit.
/// It is the reading behind the field `with_no_module` of a write's reply (interface 6, section 3; interface 10,
/// section 11, "Every write: the reply field `with_no_module`"; detailed design 7, "A function no module
/// delivers").
///
/// A function is answered when the gap check `unallocated_capabilities` would list it on the design after the
/// commit, read with the check's own functions: no part provides it ([`provided_by_no_part`]), no accepted decision
/// has withdrawn it, its finding is not acknowledged, and the design holds a component or a flow
/// ([`holds_a_part`], the check's own condition for asking at all). An open deferral does not set it aside, as it
/// does not in the check.
///
/// Which functions are looked at comes from the entries alone: a Capability made, and the `from` end of an
/// ALLOCATED_TO or PART_OF_FLOW link deleted. A function the write made is read from the entries too: it holds only
/// the links this write drew, since a link is drawn only between records that are there and a record's links go
/// with it, so a part provides it only when an entry draws such a link from it, and it can be withdrawn only when an
/// entry draws an OBSOLETES link to it. Nothing is read for it but its acknowledgement, one record by its id. A
/// function that lost a link is read: whether it is still a function, at most two narrow asks of its links, and
/// what withdraws it. Whether the design holds a part is asked once, after the first function found, and not at
/// all when the write made a component or a flow. So what is read grows with what the write named and never with
/// the size of the design (interface 7, rule 10).
pub fn with_no_module(view: &dyn Reader, changes: &[Change]) -> Result<Vec<String>, ChecksError> {
    let mut made = BTreeSet::new();
    let mut lost = BTreeSet::new();
    let mut provided = BTreeSet::new();
    let mut withdrawing = BTreeSet::new();
    let mut part_made = false;
    for change in changes {
        match change {
            Change::RecordCreated { record_type, id } => {
                if record_type == names::record::CAPABILITY {
                    made.insert(id.as_str());
                } else if PARTS.contains(&record_type.as_str()) {
                    part_made = true;
                }
            }
            Change::LinkCreated {
                link_type, from, ..
            } if PROVIDED_BY.contains(&link_type.as_str()) => {
                provided.insert(from.as_str());
            }
            Change::LinkCreated { link_type, to, .. } if link_type == names::link::OBSOLETES => {
                withdrawing.insert(to.as_str());
            }
            Change::LinkDeleted {
                link_type, from, ..
            } if PROVIDED_BY.contains(&link_type.as_str()) => {
                lost.insert(from.as_str());
            }
            _ => {}
        }
    }
    let mut withdrawn: Option<Withdrawn> = None;
    let mut asks = part_made.then_some(true);
    let mut functions = Vec::new();
    for id in made.union(&lost).copied().collect::<BTreeSet<&str>>() {
        let read_whole = if made.contains(id) {
            if provided.contains(id) {
                continue;
            }
            withdrawing.contains(id)
        } else {
            if view.record(names::record::CAPABILITY, id)?.is_none()
                || !provided_by_no_part(view, id)?
            {
                continue;
            }
            true
        };
        if read_whole {
            // What withdraws a record is `kinds`' definition, asked for once, and only by a write that needs it.
            let definition = withdrawn
                .get_or_insert_with(|| kinds::common::definitions::view_definitions().withdrawn);
            if definition.is_withdrawn_in(view, id)? {
                continue;
            }
        }
        if acknowledgement(view, &unallocated_finding_for(id))?.is_some() {
            continue;
        }
        let asked = match asks {
            Some(asked) => asked,
            None => *asks.insert(holds_a_part(view)?),
        };
        if !asked {
            return Ok(Vec::new());
        }
        functions.push(id.to_string());
    }
    Ok(functions)
}

/// Whether the decision `decision_id` is the one that acknowledges the finding of the function `function_id`. It
/// reads nothing: an acknowledging decision's id is made from the finding's.
fn acknowledges(decision_id: &str, function_id: &str) -> bool {
    acknowledgement_id(&finding_for(function_id)) == decision_id
}
