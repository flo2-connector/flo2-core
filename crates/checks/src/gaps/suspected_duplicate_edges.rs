//! A suspicion that two records are one, recorded and never confirmed: a DUPLICATES link nobody asserted, between
//! records not recorded equivalent.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_suspected_duplicate_edges`), with its words and severity, and
//! `equivalence.rs`'s `equivalent_pairs`, the one helper of that file it needs.

use graph::Value;
use schema::names;

use super::common::{equivalent_pairs, links_of_type, name_of, ordered_pair, record_by_id, text};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::SharedResult;

/// The suspected-duplicate-links check.
#[derive(Debug)]
pub(crate) struct SuspectedDuplicateEdges;

impl Check for SuspectedDuplicateEdges {
    fn name(&self) -> &'static str {
        "suspected_duplicate_edges"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::PossibleDuplicate]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let view = reading.view;
        let name = |id: &str| -> Result<String, ChecksError> {
            Ok(record_by_id(view, id)?.map_or_else(|| id.to_string(), |r| name_of(&r)))
        };
        let equivalent = equivalent_pairs(view)?;
        let stands = Stands::of(view, Some(reading.views));
        let mut found = Vec::new();
        for l in links_of_type(view, names::link::DUPLICATES)? {
            if text(&l.properties, "basis") == Some("asserted") {
                continue;
            }
            if stands.not_wanted(&l.from)?.is_some() || stands.not_wanted(&l.to)?.is_some() {
                continue;
            }
            let (a, b) = ordered_pair(&l.from, &l.to);
            if equivalent.contains(&(a.clone(), b.clone())) {
                continue;
            }
            let (a_name, b_name) = (name(&a)?, name(&b)?);
            let how = match l.properties.get("confidence").and_then(Value::as_f64) {
                Some(c) => format!("their names are {:.0}% alike", c * 100.0),
                None => "one name's words are a subset of the other's".to_string(),
            };
            found.push(Finding::new(
                FindingName::PossibleDuplicate,
                Scope::Project,
                0.45,
                format!("Are “{a_name}” and “{b_name}” the same thing?"),
                format!(
                    "An extraction pass noticed that “{a_name}” and “{b_name}” look alike ({how}) and recorded the suspicion, but nobody has confirmed it. Are these two names for one thing, or two genuinely different things that happen to read similarly?"
                ),
                vec![a.clone(), b.clone()],
                2,
                format!(
                    "'{a}' DUPLICATES '{b}' with basis=suspected — proposed by a name-similarity heuristic, not asserted by anyone. Confirm it by re-drawing the edge with basis=asserted, which is what lets HEAL merge them; acknowledge the gap to record that they are distinct."
                ),
            ));
        }
        Ok(Ran::Findings(found))
    }
}
