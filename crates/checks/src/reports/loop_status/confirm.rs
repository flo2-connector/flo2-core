//! How many built capabilities nobody has ever checked against reality: the confirmation ledger's `unexamined`.
//!
//! A capability is built when a file realizes it or a component it is allocated to. It is unexamined when nothing
//! about its files was ever recorded: no divergence, no accepted baseline from a change, no date it was last
//! confirmed, and no change to the capability itself other than one whose reason was given after the fact.
//!
//! Drawn from reflow2 0.105.0's `confirm.rs` (`confirmation_ledger`, `artifact_claims`, `event_claim`, the state
//! `Unexamined`) and `temporal.rs` (`RationaleBasis`); only the count `loop_status` reads is worked out. Every
//! Capability is read, a withdrawn one included, as reflow2's scan reads them.

use std::collections::HashMap;

use graph::{Reader, Value, View};

use crate::ChecksError;
use crate::gaps::common::{into, out_of, text};

/// Whether anything about an Artifact was recorded that examines it.
fn artifact_examined(view: &View, art: &str) -> Result<bool, ChecksError> {
    if view
        .record("Artifact", art)?
        .is_some_and(|a| text(&a.properties, "last_confirmed_at").is_some())
    {
        return Ok(true);
    }
    for l in into(view, art, "DEPENDS_ON")? {
        if view.record("DriftEvent", &l.from)?.is_some() {
            return Ok(true);
        }
    }
    for l in into(view, art, "CHANGED")? {
        let is_claim = l
            .properties
            .get("accepted_baseline")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if is_claim && view.record("ChangeEvent", &l.from)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a change's reason was given after the fact: `recalled` or `unknown`.
fn after_the_fact(view: &View, change: &str) -> Result<bool, ChecksError> {
    Ok(view.record("ChangeEvent", change)?.is_some_and(|ev| {
        matches!(
            text(&ev.properties, "rationale_basis"),
            Some("recalled" | "unknown")
        )
    }))
}

/// How many built capabilities are unexamined.
pub fn unexamined(view: &View) -> Result<usize, ChecksError> {
    let mut examined: HashMap<String, bool> = HashMap::new();
    let mut count = 0;
    for cap in view.records_of_type("Capability")? {
        let cap = cap?;
        let mut artifacts: Vec<String> = into(view, &cap.id, "REALIZES")?
            .into_iter()
            .map(|l| l.from)
            .collect();
        for alloc in out_of(view, &cap.id, "ALLOCATED_TO")? {
            artifacts.extend(
                into(view, &alloc.to, "REALIZES")?
                    .into_iter()
                    .map(|l| l.from),
            );
        }
        artifacts.sort();
        artifacts.dedup();
        if artifacts.is_empty() {
            continue;
        }
        let mut any = false;
        for art in &artifacts {
            let seen = match examined.get(art) {
                Some(seen) => *seen,
                None => {
                    let seen = artifact_examined(view, art)?;
                    examined.insert(art.clone(), seen);
                    seen
                }
            };
            if seen {
                any = true;
                break;
            }
        }
        if !any {
            for l in into(view, &cap.id, "CHANGED")? {
                if !after_the_fact(view, &l.from)? {
                    any = true;
                    break;
                }
            }
        }
        if !any {
            count += 1;
        }
    }
    Ok(count)
}
