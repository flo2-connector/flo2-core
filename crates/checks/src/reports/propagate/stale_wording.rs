//! The links whose note still uses words a changed record dropped (reflow2 0.105.0
//! `crates/reflow2-core/src/edge_prose.rs`, `stale_edge_evidence`), read beside one recorded change's spread.
//!
//! A link's `evidence` and `note` are written at one moment, and outlive the record they describe as easily as a
//! record's own words do. Flagging every word a note uses that the record never said fires on healthy links, so the
//! signal is narrower: a word the note still uses that the record USED to say, in its latest snapshot, and no
//! longer does. With no snapshot there is no "used to say", and the answer says the check could not run rather
//! than that nothing was found.

use schema::names;
use std::collections::BTreeSet;

use graph::{Reader, Value};
use serde::Serialize;

use super::walk::Types;
use crate::ChecksError;
use crate::reads::snapshots_of;

/// Words too common to carry a claim.
const STOPWORDS: &[&str] = &[
    "about", "after", "again", "against", "because", "before", "being", "below", "between",
    "could", "during", "every", "from", "further", "having", "into", "itself", "least", "more",
    "most", "must", "other", "over", "same", "should", "since", "some", "such", "than", "that",
    "their", "them", "then", "there", "these", "they", "this", "those", "through", "under",
    "until", "very", "were", "what", "when", "where", "which", "while", "with", "would", "your",
];

/// Below this many bytes a word is not distinctive enough.
const MIN_TERM_LEN: usize = 5;

/// At most this many words are named for one link.
const MAX_TERMS: usize = 6;

/// One link whose note still uses words the record it touches has dropped.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StaleEdgeEvidence {
    pub edge_type: String,
    /// The record at the other end.
    pub other_id: String,
    /// `outgoing` or `incoming`, from the record asked about.
    pub direction: &'static str,
    /// `evidence` or `note`.
    pub field: String,
    /// The note itself.
    pub prose: String,
    /// The words it still uses that the record used to say and no longer does.
    pub absent_terms: Vec<String>,
}

/// What the check found for one record, and what it could not look at.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EdgeProseReport {
    pub findings: Vec<StaleEdgeEvidence>,
    /// How many of the record's links carried a note to read.
    pub edges_with_prose: usize,
    /// Present only when the check could not have found anything.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage_note: Option<String>,
    /// What the check cannot tell.
    pub caveat: &'static str,
    /// Silent only because no snapshot holds an earlier state of the record; not written, since a caller naming
    /// many such records says so once.
    #[serde(skip)]
    pub no_prior_state: bool,
}

/// Why the check is silent about a record no snapshot holds an earlier state of, said once for every such record.
pub const NO_PRIOR_STATE: &str = "No snapshot holds a PRIOR state for these, so this check is \
     silent about their edges rather than clean about them — with nothing to compare against, an \
     edge whose prose outlived the node is indistinguishable from one that never matched it. \
     `snapshot_before_change` before an edit is what captures the prior state this reads.";

const CAVEAT: &str = "A LEXICAL CHECK, NOT A SEMANTIC ONE. It reports that an edge's prose still \
                      uses words the node has dropped — which is usually staleness and is \
                      sometimes only rewording. It never refuses a write and nothing is repaired \
                      for you: whether the evidence is now wrong is a judgement, and re-writing \
                      the edge with create_edges upserts its properties cleanly.";

/// The significant words of some text, lower case, each once.
fn terms(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.trim().to_lowercase())
        .filter(|w| {
            w.len() >= MIN_TERM_LEN
                && w.chars().any(|c| c.is_alphabetic())
                && !STOPWORDS.contains(&w.as_str())
        })
        .collect()
}

/// Every text property of a record, sorted and joined.
fn text_of(props: &graph::Properties) -> String {
    let mut parts: Vec<&str> = props.values().filter_map(Value::as_str).collect();
    parts.sort_unstable();
    parts.join(" ")
}

/// The same, over a snapshot's `state`, kept as JSON text.
fn text_of_state(state: &str) -> Option<String> {
    let props: serde_json::Map<String, serde_json::Value> = serde_json::from_str(state).ok()?;
    let mut parts: Vec<&str> = props
        .values()
        .filter_map(serde_json::Value::as_str)
        .collect();
    parts.sort_unstable();
    Some(parts.join(" "))
}

fn silent(note: String, no_prior_state: bool) -> EdgeProseReport {
    EdgeProseReport {
        findings: Vec::new(),
        edges_with_prose: 0,
        coverage_note: Some(note),
        caveat: CAVEAT,
        no_prior_state,
    }
}

/// The links touching `id` whose note still uses words the record has dropped since its latest snapshot.
pub fn stale_edge_evidence(view: &dyn Reader, id: &str) -> Result<EdgeProseReport, ChecksError> {
    let mut types = Types::new(view);
    let Some(record_type) = types.of(id)? else {
        return Ok(silent(
            format!(
                "'{id}' names no node in this design, so there was nothing to compare an edge's prose \
                 against."
            ),
            false,
        ));
    };
    let Some(current) = view.record(&record_type, id)? else {
        return Ok(silent(format!("'{id}' could not be read."), false));
    };
    let now = terms(&text_of(&current.properties));
    let prior: Option<BTreeSet<String>> = snapshots_of(view, id)?
        .last()
        .and_then(|s| s.properties.get("state").and_then(Value::as_str))
        .and_then(text_of_state)
        .map(|text| terms(&text));
    let Some(prior) = prior else {
        return Ok(silent(
            format!(
                "No snapshot holds a PRIOR state for '{id}', so this check is silent about its edges \
                 rather than clean about them — with nothing to compare against, an edge whose prose \
                 outlived the node is indistinguishable from one that never matched it. \
                 `snapshot_before_change` before an edit is what captures the prior state this reads."
            ),
            true,
        ));
    };
    let dropped: BTreeSet<&String> = prior.difference(&now).collect();
    let (out, inn) = super::walk::links_in_reflow2s_order(view, id)?;
    let mut findings = Vec::new();
    let mut edges_with_prose = 0usize;
    for (links, direction) in [(out, "outgoing"), (inn, "incoming")] {
        for l in links {
            if l.link_type == names::link::HAS_SNAPSHOT || l.link_type == names::link::AT_EPOCH {
                continue;
            }
            for field in ["evidence", "note"] {
                let Some(prose) = l.properties.get(field).and_then(Value::as_str) else {
                    continue;
                };
                if prose.trim().is_empty() {
                    continue;
                }
                edges_with_prose += 1;
                let used = terms(prose);
                let mut absent: Vec<String> = dropped
                    .iter()
                    .filter(|t| used.contains(**t))
                    .map(|t| (*t).clone())
                    .collect();
                if absent.is_empty() {
                    continue;
                }
                absent.truncate(MAX_TERMS);
                let other_id = if direction == "outgoing" {
                    l.to.clone()
                } else {
                    l.from.clone()
                };
                findings.push(StaleEdgeEvidence {
                    edge_type: l.link_type.clone(),
                    other_id,
                    direction,
                    field: field.to_string(),
                    prose: prose.to_string(),
                    absent_terms: absent,
                });
            }
        }
    }
    findings.sort_by(|a, b| {
        (&a.edge_type, &a.other_id, &a.field).cmp(&(&b.edge_type, &b.other_id, &b.field))
    });
    Ok(EdgeProseReport {
        findings,
        edges_with_prose,
        coverage_note: None,
        caveat: CAVEAT,
        no_prior_state: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_and_common_words_and_numbers_carry_no_claim() {
        let t = terms("The arctic envelope, 12345 and about-heating!");
        let t: Vec<&str> = t.iter().map(String::as_str).collect();
        assert_eq!(t, ["arctic", "envelope", "heating"]);
    }
}
