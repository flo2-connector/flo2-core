//! The near-match check (detailed design 6, section 3, "A constructor", step 2; choice K2): before a new record of a
//! checked type is written, the design is searched for records that read like it, and a record of the same type
//! that reads close refuses the write until the caller says which of three things they are doing.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`NEAR_MATCH_LIMIT`, `NEAR_MATCH_RATIO`,
//! `NEAR_MATCH_WINDOW`, `NEAR_MATCH_MIN_WORDS`, `NearMatch`, `may_refuse`, `SearchFirst`, `search_first`,
//! `refuse_unless_deliberate`) and `crates/reflow2-core/src/supersede.rs` (`inherited_edges`, `DISTINCT_FROM`,
//! `JudgedDistinct`, `record_judged_distinct`).
//!
//! Two differences from reflow2, both decided. reflow2 wrote the new record, committed the index, searched, and
//! deleted the record again when it refused; here the record is scored before it is written, as one of the batch's
//! own records, with the batch's records counted in the scoring statistics (choice K2; detailed design 5, choice
//! T5), so a refused record is never written. And the records the batch holds are read through the batch, so a
//! record the index names that the batch no longer holds is left out, as reflow2's `stale` hits never reached
//! the check.

use graph::{Batch, ById, GraphError, Reader as _, Record, Value};
use search::{BatchRecord, Search};
use serde::Serialize;

/// How many near matches are reported, at most (reflow2's `NEAR_MATCH_LIMIT`).
pub const NEAR_MATCH_LIMIT: usize = 6;

/// How close to the new record's own score a hit must be to count as near (reflow2's `NEAR_MATCH_RATIO`). Scores
/// are compared within one ask only, so the baseline is the new record scored for its own text.
pub const NEAR_MATCH_RATIO: f32 = 0.5;

/// How many records are asked for before the rest is set aside (reflow2's `NEAR_MATCH_WINDOW`), of every type
/// (choice K2).
pub const NEAR_MATCH_WINDOW: usize = 12;

/// Below this many words in the name and main text the check declines to judge (reflow2's
/// `NEAR_MATCH_MIN_WORDS`): two near-empty texts share most of their words by construction.
pub const NEAR_MATCH_MIN_WORDS: usize = 12;

/// The property a `distinct_from` judgement is kept in, on the record the call made (reflow2's `DISTINCT_FROM`).
pub const DISTINCT_FROM: &str = "distinct_from";

const INFERENCE: &str = "Inference";
const DECISION: &str = "Decision";

/// A record the design already holds that reads like what is being written (reflow2's `NearMatch`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NearMatch {
    /// Its id.
    pub node_id: String,
    /// Its type.
    pub node_type: String,
    /// Its name; empty when it has none.
    pub name: String,
    /// Its `kind`, read for a Decision only: a Decision made against an `exploratory` one does not refuse.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Its `statement_kind`, when it is a statement of a line of reasoning.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_kind: Option<String>,
}

impl NearMatch {
    /// Whether it is a record of a line of reasoning: an Inference, or a statement carrying a `statement_kind`.
    fn in_reasoning(&self) -> bool {
        self.node_type == INFERENCE || self.statement_kind.is_some()
    }
}

/// What the check found, put beside a record that was written (reflow2's `SearchFirst`): the near matches, or
/// that the check could not run.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SearchFirst {
    /// The records whose text overlaps. Empty means the check ran and found nothing close.
    pub near_matches: Vec<NearMatch>,
    /// Set only when the check could not run (detailed design 6, section 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<String>,
    /// What to make of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl SearchFirst {
    /// Whether it has anything to say: a reply carries it only then (reflow2's `with_capture_notes`).
    pub fn speaks(&self) -> bool {
        !self.near_matches.is_empty() || self.unavailable.is_some()
    }
}

/// What the check gave: its finding, `None` when it declined to judge; and any rebuild of the text index the ask
/// made, to be reported beside the answer (detailed design 5, section 5, "Rebuilt").
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    /// What was found.
    pub found: Option<SearchFirst>,
    /// The rebuilds made since the index last answered.
    pub rebuilt: Vec<search::Rebuilt>,
}

/// What recording a `distinct_from` judgement did (reflow2's `JudgedDistinct`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JudgedDistinct {
    /// Every id the record now keeps as read and judged different.
    pub recorded: Vec<String>,
    /// Ids the call named that name no record, so were not kept.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_recorded: Vec<String>,
    /// The fact, as a sentence.
    pub note: String,
}

/// Which end of an inherited link the replaced record sits at (reflow2's `supersede::Side`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The replaced record is the link's source.
    Outgoing,
    /// The replaced record is the link's target.
    Incoming,
}

/// The links a record that replaces another takes over from it (reflow2's `supersede::inherited_edges`): the
/// ones that say what the record is for. The refusal names them, so its promise and the write agree.
pub fn inherited_links(record_type: &str) -> &'static [(&'static str, Side)] {
    match record_type {
        "Capability" => &[("SATISFIES", Side::Outgoing)],
        "Component" => &[("ALLOCATED_TO", Side::Incoming)],
        _ => &[],
    }
}

/// The new record as the index would hold it once written, for scoring with the batch's records: its type, its
/// id, and the values of its full-text properties in the order `batch` names them.
pub fn as_indexed(
    batch: &Batch,
    record_type: &str,
    id: &str,
    properties: &graph::Properties,
) -> Result<BatchRecord, GraphError> {
    let names = batch.fulltext_properties(record_type)?;
    Ok(BatchRecord {
        record_type: record_type.to_string(),
        id: id.to_string(),
        values: names
            .iter()
            .filter_map(|n| properties.get(n).and_then(Value::as_str))
            .map(str::to_string)
            .collect(),
    })
}

/// Search the design for what already reads like `text` before `new` is written (reflow2's `search_first`, scored
/// before the write: choice K2). `new` is the record as the index would hold it ([`as_indexed`]); the batch's
/// other records are scored with it, as if they were in the index (choice T5).
///
/// Declines to judge (`found: None`) when `text` has fewer than [`NEAR_MATCH_MIN_WORDS`] words. When the search
/// fails, or `new` does not score for its own text, the finding says the check was unavailable and claims
/// nothing (detailed design 6, section 5).
pub fn search_first(
    batch: &Batch,
    search: &Search,
    new: &BatchRecord,
    text: &str,
) -> Result<Checked, GraphError> {
    if text.split_whitespace().count() < NEAR_MATCH_MIN_WORDS {
        return Ok(Checked {
            found: None,
            rebuilt: Vec::new(),
        });
    }
    let mut records = batch_records(batch)?;
    records.push(new.clone());
    // Of every type, as reflow2 asks its index (choice K2): a record of another type that scores high takes one of
    // the places, so asking for one type would change which records are named.
    let read = match search.read_alike(batch, text, NEAR_MATCH_WINDOW, &records) {
        Ok(read) => read,
        Err(e) => return Ok(could_not_search(&e.to_string(), Vec::new())),
    };
    let rebuilt = read.rebuilt;
    // reflow2 took the first hit with the new id as the baseline.
    let Some(own) = read.alike.iter().find(|a| a.id == new.id).map(|a| a.score) else {
        return Ok(Checked {
            found: Some(SearchFirst {
                near_matches: Vec::new(),
                unavailable: Some(
                    "the new node did not rank for its own text, so there was no in-query baseline to \
                     compare against"
                        .into(),
                ),
                note: None,
            }),
            rebuilt,
        });
    };
    let floor = own * NEAR_MATCH_RATIO;
    let mut near = Vec::new();
    for alike in read
        .alike
        .iter()
        .filter(|a| a.id != new.id && a.score >= floor)
    {
        if near.len() == NEAR_MATCH_LIMIT {
            break;
        }
        // Read through the batch: a record it no longer holds is left out, as reflow2's `stale` hits were.
        let record = match batch.record(&alike.record_type, &alike.id) {
            Ok(Some(record)) => record,
            Ok(None) => continue,
            Err(e) => return Ok(could_not_search(&e.to_string(), rebuilt)),
        };
        near.push(near_match(&record));
    }
    let note = (!near.is_empty()).then(|| {
        "The design already holds these, and their wording overlaps what you just wrote. THIS IS \
         NOT A DUPLICATE CLAIM — read them and decide. If one covers the same need, revise or \
         link it instead (revise-design); if the overlap is only wording, ignore this."
            .to_string()
    });
    Ok(Checked {
        found: Some(SearchFirst {
            near_matches: near,
            unavailable: None,
            note,
        }),
        rebuilt,
    })
}

/// The finding when the design could not be searched, in reflow2's words.
fn could_not_search(why: &str, rebuilt: Vec<search::Rebuilt>) -> Checked {
    Checked {
        found: Some(SearchFirst {
            near_matches: Vec::new(),
            unavailable: Some(format!("could not search the design: {why}")),
            note: Some(
                "Nothing is claimed about whether this duplicates something. The design was \
                 not searched."
                    .into(),
            ),
        }),
        rebuilt,
    }
}

/// The batch's own records of types with full-text properties, as the index would hold them once committed.
fn batch_records(batch: &Batch) -> Result<Vec<BatchRecord>, GraphError> {
    let mut out = Vec::new();
    for (record_type, id) in batch.records_named() {
        if batch.fulltext_properties(record_type)?.is_empty() {
            continue;
        }
        if let Some(record) = batch.record(record_type, id)? {
            out.push(as_indexed(batch, record_type, id, &record.properties)?);
        }
    }
    Ok(out)
}

fn near_match(record: &Record) -> NearMatch {
    let text = |key: &str| {
        record
            .properties
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    NearMatch {
        node_id: record.id.clone(),
        node_type: record.record_type.clone(),
        name: text("name").unwrap_or_default(),
        kind: (record.record_type == DECISION)
            .then(|| text("kind"))
            .flatten(),
        statement_kind: text("statement_kind"),
    }
}

/// Whether a near match can refuse this write, or is only a note on it (reflow2's `may_refuse`): a match of
/// another type never refuses; nor does a same-type match between two records of a line of reasoning; nor does a
/// Decision made against an `exploratory` Decision.
fn may_refuse(creating: &str, creating_reasons: bool, hit: &NearMatch) -> bool {
    if hit.node_type != creating {
        return false;
    }
    if creating_reasons && hit.in_reasoning() {
        return false;
    }
    !(creating == DECISION && hit.kind.as_deref() == Some("exploratory"))
}

/// Refuse the write unless the caller has already chosen (reflow2's `refuse_unless_deliberate`): a same-type near
/// match not named in `distinct_from` or `replaces`, and not one of the call's own link targets (`declared`),
/// refuses, in reflow2's words, naming the three ways on. Every match stays in the finding either way.
pub fn refuse_unless_deliberate(
    found: Option<&SearchFirst>,
    distinct_from: &[String],
    replaces: &[String],
    node_id: &str,
    creating: &str,
    creating_reasons: bool,
    declared: &[&str],
) -> Result<(), String> {
    let Some(found) = found else {
        return Ok(());
    };
    let refusing: Vec<&NearMatch> = found
        .near_matches
        .iter()
        .filter(|m| {
            !distinct_from
                .iter()
                .chain(replaces)
                .any(|a| a == &m.node_id)
        })
        .filter(|m| may_refuse(creating, creating_reasons, m))
        .filter(|m| !declared.contains(&m.node_id.as_str()))
        .collect();
    if refusing.is_empty() {
        return Ok(());
    }
    let listed = refusing
        .iter()
        .map(|m| format!("  {} ({}) — {}", m.node_id, m.node_type, m.name))
        .collect::<Vec<_>>()
        .join("\n");
    let ids = refusing
        .iter()
        .map(|m| format!("\"{}\"", m.node_id))
        .collect::<Vec<_>>()
        .join(", ");
    let moved: Vec<String> = inherited_links(creating)
        .iter()
        .map(|(link, side)| match side {
            Side::Outgoing => format!("its `{link}`"),
            Side::Incoming => format!("the `{link}` pointing at it"),
        })
        .collect();
    let moves = if moved.is_empty() {
        String::new()
    } else {
        format!(
            ", {} move{} to this one",
            moved.join(" and "),
            if moved.len() == 1 { "s" } else { "" }
        )
    };
    Err(format!(
        "The design already says something close to this, so `{node_id}` was NOT created. \
         Read these and decide — sharpening an existing node, starting a new one and \
         replacing an old one are different acts, and this is the moment to choose:\n\n\
         {listed}\n\nTHREE WAYS ON, all deliberate, and whichever you take is kept on the \
         record:\n  SHARPEN — call this same tool with the EXISTING id of a {creating} above. \
         Constructors merge, so what you pass overwrites and what you omit survives; nothing \
         is lost and the new detail lands on the node that already holds the idea.\n  \
         START A NEW ONE — call again with `distinct_from: [{ids}]`. The new node keeps \
         them as the ones you read and judged a different thing.\n  REPLACE AN OLD ONE — \
         if this one TAKES THE PLACE of a {creating} above (rebuilt, re-scoped or renamed \
         under a new node), call again with `replaces: [{ids}]`. The old node's ending \
         is recorded{moves}, and this one OBSOLETES it — so the old node no longer reads as \
         work nobody replaced.\n\nThis is not a duplicate accusation. Saying the same thing \
         twice in different words is sometimes real signal, which is why more than one route \
         exists and why nothing was merged for you."
    ))
}

/// The `distinct_from` judgement a new record `id` keeps (reflow2's `record_judged_distinct`, worked out before the
/// write, as the record is new and holds none yet): each id judged that names a record, in the order given, once;
/// an id naming nothing is reported in `not_recorded`, never refused. `None` when nothing was judged.
pub fn judged_distinct(
    batch: &Batch,
    id: &str,
    judged: &[String],
) -> Result<Option<JudgedDistinct>, GraphError> {
    if judged.is_empty() {
        return Ok(None);
    }
    let mut recorded: Vec<String> = Vec::new();
    let mut not_recorded = Vec::new();
    for other in judged {
        if other == id || recorded.contains(other) {
            continue;
        }
        if matches!(batch.record_by_id(other)?, ById::Absent) {
            not_recorded.push(other.clone());
            continue;
        }
        recorded.push(other.clone());
    }
    let note = if recorded.is_empty() {
        format!(
            "{id} records no judgement: none of the ids passed in `distinct_from` names a \
             node in this design"
        )
    } else {
        format!(
            "{id} records that its writer read {} and judged it a different thing — kept \
             on the node as `distinct_from`, so a later reader can tell a judgement from a \
             node nobody compared",
            recorded.join(", ")
        )
    };
    Ok(Some(JudgedDistinct {
        recorded,
        not_recorded,
        note,
    }))
}
