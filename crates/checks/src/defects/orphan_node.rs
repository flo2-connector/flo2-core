//! A record attached to nothing. A file is an orphan when nothing says what it is for: a release, change, provenance,
//! author or epoch link does not count, nor the link that parks it. Any other record of a type that is not left alone is an
//! orphan when it has no link at all and no property names another record, with words and a severity for its type.
//! A requirement, capability or interface with no links is asked about by the gap checks instead; a project or a
//! design rule unattached is at rest. A parked record, a review record and a record with a broken reference (the
//! dangling-reference check's) are left alone.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`all_defects`, its orphan rules; `ARTIFACT_BOOKKEEPING`,
//! `DETECT_ASKS_INSTEAD`, `UNATTACHED_IS_A_RESTING_STATE`, `zero_degree_finding`, `orphan_at`, `ORPHAN_REPAIR`),
//! with its words. One change, on the owner's word of 2026-12-23: reflow2 counts a file's link to its author as one that
//! says what the file is for, so a file written for a person who is named was never found; here it does not count
//! (interface 10, section 8). The repair names the parking route in the words `detect_gaps` gives it.

use graph::Value;
use schema::names;

use super::dangling_reference::naming_nothing;
use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::common::{is_parked, text};
use crate::reports::gaps::parks_route;

/// The orphan check.
#[derive(Debug)]
pub(crate) struct OrphanNode;

/// The links that record a file's history and who wrote it, not what it is for.
const ARTIFACT_BOOKKEEPING: &[&str] = &[
    names::link::INCLUDES,
    names::link::CHANGED,
    names::link::YIELDED,
    names::link::AT_EPOCH,
    names::link::AUTHORED_BY,
];

/// The types the gap checks ask about when unlinked, instead.
const DETECT_ASKS_INSTEAD: &[&str] = &[
    names::record::REQUIREMENT,
    names::record::CAPABILITY,
    names::record::INTERFACE,
];

/// The types for which being unattached is a resting state.
const UNATTACHED_IS_A_RESTING_STATE: &[&str] =
    &[names::record::PROJECT, names::record::DESIGN_RULE];

impl DefectCheck for OrphanNode {
    fn name(&self) -> &'static str {
        "orphan_node"
    }

    fn category(&self) -> Category {
        Category::OrphanNode
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        let index = reading.shared.index(view)?;
        let mut found = Vec::new();
        for art in view.records_of_type(names::record::ARTIFACT)? {
            let art = art?;
            if is_parked(view, &art.id)? {
                continue;
            }
            let mut attached = false;
            for l in view
                .links_out(&art.id, None)?
                .chain(view.links_in(&art.id, None)?)
            {
                let l = l?;
                let parks_claim = l.link_type == names::link::GOVERNED_BY
                    && text(&l.properties, "ruling") == Some("parks");
                if !parks_claim && !ARTIFACT_BOOKKEEPING.contains(&l.link_type.as_str()) {
                    attached = true;
                    break;
                }
            }
            if !attached {
                found.push(orphan(
                    &art.id,
                    names::record::ARTIFACT,
                    "is attached to nothing — no edge says what it is for \
                     (REALIZES / DOCUMENTS / SPECIFIES / PRODUCES / SATISFIES); \
                     release, change, provenance, author and epoch links do not count",
                    Severity::Warning,
                ));
            }
        }
        for node_type in schema::the_schema().record_types() {
            if node_type == names::record::ARTIFACT
                || DETECT_ASKS_INSTEAD.contains(&node_type)
                || UNATTACHED_IS_A_RESTING_STATE.contains(&node_type)
            {
                continue;
            }
            for n in view.records_of_type(node_type)? {
                let n = n?;
                if n.id.starts_with("decision:ack:") || is_parked(view, &n.id)? {
                    continue;
                }
                if !naming_nothing(&n, |id| index.contains_key(id)).is_empty() {
                    continue;
                }
                if view.links_out(&n.id, None)?.next().transpose()?.is_some()
                    || view.links_in(&n.id, None)?.next().transpose()?.is_some()
                {
                    continue;
                }
                if n.properties.values().any(|v| match v {
                    Value::String(s) => *s != n.id && index.contains_key(s),
                    _ => false,
                }) {
                    continue;
                }
                let accepted = text(&n.properties, "status") == Some("accepted");
                let (what, severity) = zero_degree_finding(node_type, accepted);
                found.push(orphan(&n.id, node_type, what, severity));
            }
        }
        Ok(found)
    }
}

/// The words and severity for a record of this type with no links (reflow2's `zero_degree_finding`).
fn zero_degree_finding(node_type: &str, accepted: bool) -> (&'static str, Severity) {
    match node_type {
        names::record::DECISION if accepted => (
            "is accepted but governs nothing — nothing links to it, so it shapes no part of the \
             design, cannot appear in any impact analysis, and if it is a disposition it can \
             never expire",
            Severity::Warning,
        ),
        names::record::DECISION => (
            "has no links yet — a parked decision point, recorded but governing nothing",
            Severity::Info,
        ),
        names::record::COMPONENT => (
            "is attached to nothing — it holds no capability, provides and consumes no \
             interface, and sits in no containment, so it is a part of nothing",
            Severity::Warning,
        ),
        names::record::VERIFICATION => (
            "checks nothing — no VERIFIES edge says what it is a check OF, so whatever it \
             reports is counted among the passing and credited to no capability",
            Severity::Warning,
        ),
        names::record::DESIGN_EPOCH => (
            "is attached to nothing — no snapshot, change or node is recorded against it, so it \
             marks a moment in which, as far as the graph can tell, nothing happened",
            Severity::Info,
        ),
        names::record::TEMPORAL_FACT | names::record::SNAPSHOT => (
            "points at nothing that exists — its subject/target id resolves to no node and it \
             carries no edge either, so the record is about something the design no longer has",
            Severity::Info,
        ),
        names::record::FRAGMENT => (
            "is attached to nothing — nothing says which artifact or corpus it came from, so it \
             cannot be traced back to its source",
            Severity::Info,
        ),
        names::record::QUESTION | names::record::CHANGE_EVENT | names::record::DRIFT_EVENT => (
            "is attached to nothing — this is a provenance record with nothing to be provenance \
             FOR, so it documents no part of the design",
            Severity::Info,
        ),
        names::record::CONTRIBUTOR => (
            "is attached to nothing — nobody owns, authors or approves anything through them, \
             so the design cannot say what this person is here for",
            Severity::Info,
        ),
        // Everything else — Project, Constraint, Flow, Actor, Environment,
        // Resource, Release, and whatever the schema gains next. A design node
        // joined to nothing is a claim about a design it is not part of,
        // whatever its type, so the DEFAULT is the loud one and the quiet arms
        // above are the enumerated exceptions. That direction is the same
        // choice ARTIFACT_BOOKKEEPING makes one rule over, for the same
        // reason: an inclusion list goes quiet on a type nobody remembered to
        // add, and going quiet is the failure this whole requirement is about.
        _ => (
            "is attached to nothing — no edge connects it to any other part of the design, so \
             it cannot be reached by propagation or appear in any impact analysis",
            Severity::Warning,
        ),
    }
}

/// The repair an orphan gets: none mechanical (reflow2's `ORPHAN_REPAIR`), with the parking route.
fn orphan_repair() -> String {
    format!(
        "No mechanical repair. Linking this node to something would assert a relationship \
         nobody drew — whether it belongs somewhere, or is a parked thought that correctly \
         governs nothing yet, is a judgement. Deleting the node to clear this finding is the one \
         repair that looks clean and loses the most. {} It does not quiet `unthreaded_cluster`, \
         and it does not cover the unproven-capability loop debt.",
        parks_route()
    )
}

/// An orphan defect (reflow2's `orphan_at`).
fn orphan(id: &str, type_label: &str, what: &str, severity: Severity) -> Defect {
    Defect::new(
        Category::OrphanNode,
        severity,
        format!("{type_label} '{id}' {what}"),
        None,
        Some(orphan_repair()),
        vec![id.to_string()],
    )
}
