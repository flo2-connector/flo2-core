//! How built capabilities stand against reality: the confirmation ledger's counts. A capability is built when a file
//! realizes it or a component it is allocated to. It is drifting when a divergence recorded against one of its files
//! is not resolved; otherwise it is confirmed when anything about its files was recorded (a divergence, an accepted
//! baseline from a change, a date it was last confirmed) or a change to the capability itself whose reason was given
//! at the time; otherwise it is unexamined.
//!
//! Drawn from reflow2 0.105.0's `confirm.rs` (`confirmation_ledger`, `artifact_claims`, `event_claim`, the states
//! `Drifting`, `Confirmed` and `Unexamined`) and `temporal.rs` (`RationaleBasis`); only the counts `loop_status` and
//! `graph_report` read are worked out. reflow2 reads a withdrawn Capability with the others and a withdrawn file as
//! one that builds; here neither counts (the owner's word of 2026-12-23).

use schema::names;
use std::collections::HashMap;

use graph::{Reader, Value};

use crate::ChecksError;
use crate::gaps::common::{into, text};
use crate::gaps::stands::Stands;
use views::Kept;

/// What was recorded about one Artifact: whether anything examines it, and whether a divergence recorded against it
/// is not resolved.
#[derive(Debug, Clone, Copy)]
struct ArtifactFacts {
    examined: bool,
    unresolved: bool,
}

/// What was recorded about an Artifact. A divergence that was withdrawn is none.
fn artifact_facts(stands: Stands<'_>, art: &str) -> Result<ArtifactFacts, ChecksError> {
    let view = stands.view();
    let mut facts = ArtifactFacts {
        examined: false,
        unresolved: false,
    };
    for from in stands.far_ends(art, names::link::DEPENDS_ON)?.stand {
        if let Some(ev) = view.record(names::record::DRIFT_EVENT, &from)? {
            facts.examined = true;
            if !ev
                .properties
                .get("resolved")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                facts.unresolved = true;
            }
        }
    }
    if !facts.examined {
        facts.examined = artifact_examined(view, art)?;
    }
    Ok(facts)
}

/// Whether anything about an Artifact other than a divergence was recorded that examines it.
fn artifact_examined(view: &dyn Reader, art: &str) -> Result<bool, ChecksError> {
    if view
        .record(names::record::ARTIFACT, art)?
        .is_some_and(|a| text(&a.properties, "last_confirmed_at").is_some())
    {
        return Ok(true);
    }
    for l in into(view, art, names::link::CHANGED)? {
        let is_claim = l
            .properties
            .get("accepted_baseline")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if is_claim && view.record(names::record::CHANGE_EVENT, &l.from)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a change's reason was given after the fact: `recalled` or `unknown`.
fn after_the_fact(view: &dyn Reader, change: &str) -> Result<bool, ChecksError> {
    Ok(view
        .record(names::record::CHANGE_EVENT, change)?
        .is_some_and(|ev| {
            matches!(
                text(&ev.properties, "rationale_basis"),
                Some("recalled" | "unknown")
            )
        }))
}

/// The confirmation ledger's counts: how many built capabilities are drifting, confirmed and unexamined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Confirmation {
    /// A divergence recorded against one of its files is not resolved.
    pub drifting: usize,
    /// Something about it was recorded, and nothing it rests on diverges unresolved.
    pub confirmed: usize,
    /// Nothing about it was ever recorded.
    pub unexamined: usize,
}

impl Confirmation {
    /// How many built capabilities there are.
    pub fn claims(&self) -> usize {
        self.drifting + self.confirmed + self.unexamined
    }
}

/// How many built capabilities are unexamined.
pub(crate) fn unexamined(view: &dyn Reader, views: &dyn Kept) -> Result<usize, ChecksError> {
    Ok(confirmation(view, views)?.unexamined)
}

/// How built capabilities stand: the confirmation ledger's three counts (reflow2's `confirmation_ledger`).
pub fn confirmation(view: &dyn Reader, views: &dyn Kept) -> Result<Confirmation, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut facts: HashMap<String, ArtifactFacts> = HashMap::new();
    let mut counts = Confirmation::default();
    for cap in view.records_of_type(names::record::CAPABILITY)? {
        let cap = cap?;
        if stands.is_withdrawn(&cap.id)? {
            continue;
        }
        let mut artifacts = stands.far_ends(&cap.id, names::link::REALIZES)?.stand;
        for part in stands.near_ends(&cap.id, names::link::ALLOCATED_TO)?.stand {
            artifacts.extend(stands.far_ends(&part, names::link::REALIZES)?.stand);
        }
        artifacts.sort();
        artifacts.dedup();
        if artifacts.is_empty() {
            continue;
        }
        let mut examined = false;
        let mut unresolved = false;
        for art in &artifacts {
            let f = match facts.get(art) {
                Some(f) => *f,
                None => {
                    let f = artifact_facts(stands, art)?;
                    facts.insert(art.clone(), f);
                    f
                }
            };
            examined |= f.examined;
            unresolved |= f.unresolved;
        }
        if !examined {
            for l in into(view, &cap.id, names::link::CHANGED)? {
                if !after_the_fact(view, &l.from)? {
                    examined = true;
                    break;
                }
            }
        }
        if unresolved {
            counts.drifting += 1;
        } else if examined {
            counts.confirmed += 1;
        } else {
            counts.unexamined += 1;
        }
    }
    Ok(counts)
}
