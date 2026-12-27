//! The near-match check (detailed design 6, section 3, "A constructor", step 2; choice K2): before a new record of a
//! checked type is written, the design is searched for records that read like it, and a record of the same type
//! that reads close refuses the write until the caller says which of three things they are doing.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`NEAR_MATCH_LIMIT`, `NEAR_MATCH_RATIO`,
//! `NEAR_MATCH_WINDOW`, `NEAR_MATCH_MIN_WORDS`, `NearMatch`, `may_refuse`, `SearchFirst`, `search_first`,
//! `refuse_unless_deliberate`) and `crates/reflow2-core/src/supersede.rs` (`inherited_edges`, `DISTINCT_FROM`,
//! `JudgedDistinct`, `record_judged_distinct`, `REPLACEABLE_TYPES`, `check_replaces`, `supersede`, `Supersession`,
//! `standing_after_replacement`), with `temporal.rs` (`record_change`, `add_change_event_record`, `changed`) for the
//! ending a replaced record is given, and `detect.rs` (`is_discontinued`).
//!
//! Two differences from reflow2, both decided. reflow2 wrote the new record, committed the index, searched, and
//! deleted the record again when it refused; here the record is scored before it is written, as one of the batch's
//! own records, with the batch's records counted in the scoring statistics (choice K2; detailed design 5, choice
//! T5), so a refused record is never written. And the records the batch holds are read through the batch, so a
//! record the index names that the batch no longer holds is left out, as reflow2's `stale` hits never reached
//! the check.

use graph::{ById, GraphError, Properties, Reason, Record, Value, Writer};
use schema::names;

use crate::common::drawn::{Drawn, sentence};
use crate::common::keep_prior::{
    BOOKKEEPING_TYPES, COMMITMENT_LINKS, PRESERVE_EPOCH, ensure_preserve_epoch, snapshot_state,
};
use crate::common::resolve::first_type_holding;
use search::{BatchRecord, ReadsAlike};
use serde::Serialize;

/// How many near matches are reported, at most (reflow2's `NEAR_MATCH_LIMIT`).
pub(crate) const NEAR_MATCH_LIMIT: usize = 6;

/// How close to the new record's own score a hit must be to count as near (reflow2's `NEAR_MATCH_RATIO`). Scores
/// are compared within one ask only, so the baseline is the new record scored for its own text.
pub(crate) const NEAR_MATCH_RATIO: f32 = 0.5;

/// How many records are asked for before the rest is set aside (reflow2's `NEAR_MATCH_WINDOW`), of every type
/// (choice K2).
pub(crate) const NEAR_MATCH_WINDOW: usize = 12;

/// Below this many words in the name and main text the check declines to judge (reflow2's
/// `NEAR_MATCH_MIN_WORDS`): two near-empty texts share most of their words by construction.
pub(crate) const NEAR_MATCH_MIN_WORDS: usize = 12;

/// The property a `distinct_from` judgement is kept in, on the record the call made (reflow2's `DISTINCT_FROM`).
pub(crate) const DISTINCT_FROM: &str = "distinct_from";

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
        self.node_type == names::record::INFERENCE || self.statement_kind.is_some()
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
pub(crate) enum Side {
    /// The replaced record is the link's source.
    Outgoing,
    /// The replaced record is the link's target.
    Incoming,
}

/// The links a record that replaces another takes over from it (reflow2's `supersede::inherited_edges`): the
/// ones that say what the record is for. The refusal names them, so its promise and the write agree.
pub(crate) fn inherited_links(record_type: &str) -> &'static [(&'static str, Side)] {
    match record_type {
        names::record::CAPABILITY => &[(names::link::SATISFIES, Side::Outgoing)],
        names::record::COMPONENT => &[(names::link::ALLOCATED_TO, Side::Incoming)],
        _ => &[],
    }
}

/// The new record as the index would hold it once written, for scoring with the batch's records: its type, its
/// id, and the values of its full-text properties in the order `batch` names them.
pub(crate) fn as_indexed(
    batch: &dyn Writer,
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
    batch: &dyn Writer,
    search: &dyn ReadsAlike,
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
fn batch_records(batch: &dyn Writer) -> Result<Vec<BatchRecord>, GraphError> {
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
        kind: (record.record_type == names::record::DECISION)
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
    !(creating == names::record::DECISION && hit.kind.as_deref() == Some("exploratory"))
}

/// Refuse the write unless the caller has already chosen (reflow2's `refuse_unless_deliberate`): a same-type near
/// match not named in `distinct_from` or `replaces`, and not one of the call's own link targets (`declared`),
/// refuses, in reflow2's words, naming the three ways on. Every match stays in the finding either way.
pub(crate) fn refuse_unless_deliberate(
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

/// The `distinct_from` judgement the record `id` keeps (reflow2's `record_judged_distinct`): what it already keeps
/// (`stored`), then each id judged that names a record, in the order given, once; an id naming nothing is reported
/// in `not_recorded`, never refused. The list only grows. `None` when nothing was judged.
pub fn judged_distinct(
    batch: &dyn Writer,
    id: &str,
    stored: &[String],
    judged: &[String],
) -> Result<Option<JudgedDistinct>, GraphError> {
    if judged.is_empty() {
        return Ok(None);
    }
    let mut recorded: Vec<String> = stored.to_vec();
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

/// The record types a record may say it replaces (reflow2's `REPLACEABLE_TYPES`).
pub(crate) const REPLACEABLE_TYPES: &[&str] = &[
    names::record::REQUIREMENT,
    names::record::CAPABILITY,
    names::record::COMPONENT,
    names::record::DECISION,
    names::record::DESIGN_RULE,
];

fn replaces_refusal(record_type: &str, message: String) -> String {
    format!("Validation error on {record_type}.replaces: {message}")
}

/// The checks on `replaces` before anything is written (reflow2's `check_replaces`), refused in its words: only a
/// type the near-match check runs for may say what it replaces; not itself; not a record also named distinct; only
/// a record that exists, of the same type.
pub(crate) fn check_replaces<R: graph::Reader + ?Sized>(
    reader: &R,
    record_type: &str,
    new_id: &str,
    replaces: &[String],
    distinct_from: &[String],
) -> Result<Result<(), String>, GraphError> {
    if replaces.is_empty() {
        return Ok(Ok(()));
    }
    if !REPLACEABLE_TYPES.contains(&record_type) {
        return Ok(Err(replaces_refusal(
            record_type,
            format!(
                "a {record_type} cannot say what it replaces here — `replaces` is the third route past the \
                 near-match check, which runs for {}. To retire a node, draw OBSOLETES to it from an \
                 accepted Decision with `create_edge`.",
                REPLACEABLE_TYPES.join(", ")
            ),
        )));
    }
    for old in replaces {
        if old == new_id {
            return Ok(Err(replaces_refusal(
                record_type,
                format!("`{new_id}` cannot replace itself; nothing was written."),
            )));
        }
        if distinct_from.iter().any(|d| d == old) {
            return Ok(Err(replaces_refusal(
                record_type,
                format!(
                    "`{old}` is named in BOTH `replaces` and `distinct_from` — this node cannot take its place and \
                     be a different thing from it. Nothing was written. Keep the one you mean."
                ),
            )));
        }
        let holders = match reader.record_by_id(old)? {
            ById::Absent => Vec::new(),
            ById::One(r) => vec![r.record_type],
            ById::Several(types) => types,
        };
        if holders.is_empty() {
            return Ok(Err(replaces_refusal(
                record_type,
                format!(
                    "`{old}` names nothing in this design, so `{new_id}` cannot replace it and nothing was \
                     written. Check the id — the near-match refusal lists the exact ids, and search_design finds \
                     one by its words."
                ),
            )));
        }
        if !holders.iter().any(|t| t == record_type) {
            return Ok(Err(replaces_refusal(
                record_type,
                format!(
                    "`{old}` is a {} and a {record_type} replaces only a {record_type}, so nothing was written. \
                     A record at another layer is not a predecessor — it is the same work recorded twice on \
                     purpose, and the route past it is `distinct_from`.",
                    holders.join(" / ")
                ),
            )));
        }
    }
    Ok(Ok(()))
}

/// What a record replacing another did (reflow2's `Supersession`, its reply fields in its order).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Supersession {
    pub replaced: String,
    pub retired_by: String,
    pub moved: Vec<String>,
    pub stays_on_replaced: Vec<String>,
    pub ending: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_event: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
    pub standing: String,
    /// The links drawn and found, for the reply's `edges_drawn`.
    #[serde(skip)]
    pub drawn: Drawn,
}

/// Whether an accepted decision has withdrawn `id` (reflow2's `is_discontinued`), read through the batch by the
/// record's withdrawing links, so a decision this batch accepted counts.
pub(crate) fn withdrawn<R: graph::Reader + ?Sized>(
    reader: &R,
    id: &str,
) -> Result<bool, GraphError> {
    Ok(!withdrawing(reader, id)?.is_empty())
}

/// The accepted decisions that have withdrawn `id`, in the order their links are read.
pub(crate) fn withdrawing<R: graph::Reader + ?Sized>(
    reader: &R,
    id: &str,
) -> Result<Vec<String>, GraphError> {
    let mut by = Vec::new();
    for link in reader.links_in(id, Some(names::link::OBSOLETES))? {
        let link = link?;
        if let Some(src) = reader.record(names::record::DECISION, &link.from)?
            && src.properties.get("status").and_then(Value::as_str) == Some("accepted")
        {
            by.push(link.from);
        }
    }
    Ok(by)
}

/// Where the replaced record stands now (reflow2's `standing_after_replacement`). Where reflow2 says to draw
/// `satisfies`, a tool flo2-core does not keep, it says to draw SATISFIES with `create_edge` (interface 10, rule 7;
/// the owner's word of 2026-12-09).
fn standing<R: graph::Reader + ?Sized>(
    reader: &R,
    record_type: &str,
    new_id: &str,
    old_id: &str,
    old: &Record,
) -> Result<String, GraphError> {
    let status = old.properties.get("status").and_then(Value::as_str);
    if withdrawn(reader, old_id)? {
        return Ok(format!(
            "{old_id} now reads `discontinued`: an ACCEPTED Decision OBSOLETES it, so the detectors and delivery \
             stop counting it"
        ));
    }
    Ok(match record_type {
        names::record::DECISION => format!(
            "{old_id} still counts until {new_id} is accepted — an ACCEPTED Decision that OBSOLETES a node \
             withdraws it, and {new_id} stands `{}`; only the owner's word moves it (set_decision_status with their \
             approver)",
            reader
                .record(names::record::DECISION, new_id)?
                .and_then(|n| n
                    .properties
                    .get("status")
                    .and_then(Value::as_str)
                    .map(str::to_string))
                .unwrap_or_else(|| "proposed".into())
        ),
        names::record::REQUIREMENT => format!(
            "{old_id} still stands `{}` and still counts — a requirement leaves the design on the owner's word: \
             set_requirement_status `dropped` with their approver. Its satisfiers were NOT moved: whether \
             what was built for its wording meets {new_id}'s is a delivery claim, so draw SATISFIES to \
             {new_id} with `create_edge` for each one that does",
            status.unwrap_or("proposed")
        ),
        _ => format!(
            "{old_id} keeps its stored status{} — it records what was BUILT, and no status means 'retired' — and \
             it still counts in the detectors: OBSOLETES from a successor retires it on the record, and only an \
             ACCEPTED Decision that OBSOLETES it withdraws it from the gap and delivery counts",
            status.map(|s| format!(" `{s}`")).unwrap_or_default()
        ),
    })
}

/// The new record `new_id` takes the place of `old_id`, of the same type (reflow2's `supersede`): the links that
/// say what the old record was for move to the new one; the old record's ending is recorded, once, as a change
/// event `chg:replaced:{old}:by:{new}` of the kind `deprecation`, with a snapshot of its final state, pinned to
/// [`crate::common::keep_prior::PRESERVE_EPOCH`]; and the new record OBSOLETES the old. The old record's status is
/// not changed. `via` names the tool, for the words.
pub(crate) fn supersede(
    batch: &mut dyn Writer,
    record_type: &str,
    new_id: &str,
    old_id: &str,
    via: &str,
) -> Result<Supersession, GraphError> {
    let old = batch.record(record_type, old_id)?.ok_or_else(|| {
        batch.refusal(Reason::DoesNotExist {
            record_type: Some(record_type.to_string()),
            id: old_id.to_string(),
        })
    })?;
    let inherited = inherited_links(record_type);
    struct ToMove {
        link_type: String,
        side: Side,
        other: String,
        other_type: String,
        properties: Properties,
    }
    let mut to_move: Vec<ToMove> = Vec::new();
    for (lt, side) in inherited {
        let links: Vec<graph::Link> = match side {
            Side::Outgoing => batch
                .links_out(old_id, Some(*lt))?
                .collect::<Result<_, _>>()?,
            Side::Incoming => batch
                .links_in(old_id, Some(*lt))?
                .collect::<Result<_, _>>()?,
        };
        for l in links {
            let other = match side {
                Side::Outgoing => l.to.clone(),
                Side::Incoming => l.from.clone(),
            };
            if other == new_id {
                continue;
            }
            let Some(other_type) = first_type_holding(&*batch, &other)? else {
                continue;
            };
            to_move.push(ToMove {
                link_type: (*lt).to_string(),
                side: *side,
                other,
                other_type,
                properties: l.properties,
            });
        }
    }
    let mut stays: Vec<String> = Vec::new();
    let out: Vec<graph::Link> = batch.links_out(old_id, None)?.collect::<Result<_, _>>()?;
    let inn: Vec<graph::Link> = batch.links_in(old_id, None)?.collect::<Result<_, _>>()?;
    for (l, is_out) in out
        .into_iter()
        .map(|l| (l, true))
        .chain(inn.into_iter().map(|l| (l, false)))
    {
        let other = if is_out { &l.to } else { &l.from };
        if other == new_id || l.link_type == names::link::AUTHORED_BY {
            continue;
        }
        if inherited
            .iter()
            .any(|(lt, side)| *lt == l.link_type && (*side == Side::Outgoing) == is_out)
        {
            continue;
        }
        let bookkeeping = first_type_holding(&*batch, other)?
            .is_some_and(|t| BOOKKEEPING_TYPES.contains(&t.as_str()))
            && !COMMITMENT_LINKS.contains(&l.link_type.as_str());
        if bookkeeping {
            continue;
        }
        stays.push(format!(
            "{} stays on {old_id} — draw it on {new_id} too if it holds there",
            sentence(&l.from, &l.link_type, &l.to)
        ));
    }
    stays.sort();

    let already_retired = batch
        .link(names::link::OBSOLETES, new_id, old_id)?
        .is_some();
    let (change_event, snapshot) = if already_retired {
        (None, None)
    } else {
        ensure_preserve_epoch(batch)?;
        let chg = format!("chg:replaced:{old_id}:by:{new_id}");
        // reflow2's `record_change`: the old record's final state first, then the event, pinned, and its link.
        let snap = snapshot_state(batch, PRESERVE_EPOCH, record_type, old_id, &old.properties)?;
        let summary = format!(
            "{new_id} takes {old_id}'s place, declared through `replaces` on {via}. {old_id}'s final state and \
             edges are this event's snapshot; {} edge(s) of its thread moved to {new_id}.",
            to_move.len()
        );
        let props = Properties::from_iter([
            (
                "name".to_string(),
                Value::String(format!("{old_id} is replaced by {new_id}")),
            ),
            (
                "change_type".to_string(),
                Value::String("deprecation".into()),
            ),
            ("summary".to_string(), Value::String(summary)),
        ]);
        crate::common::fields::revise_or_create(batch, names::record::CHANGE_EVENT, &chg, props)?;
        batch.put_link(
            names::link::AT_EPOCH,
            names::record::CHANGE_EVENT,
            &chg,
            names::record::DESIGN_EPOCH,
            PRESERVE_EPOCH,
            Properties::new(),
        )?;
        batch.put_link(
            names::link::CHANGED,
            names::record::CHANGE_EVENT,
            &chg,
            record_type,
            old_id,
            Properties::from_iter([("action".to_string(), Value::String("removed".into()))]),
        )?;
        (Some(chg), Some(snap))
    };

    let mut moved = Vec::new();
    let mut drawn = Drawn::default();
    for m in to_move {
        let (old_s, new_s, from_t, from_i, to_t, to_i) = match m.side {
            Side::Outgoing => (
                sentence(old_id, &m.link_type, &m.other),
                sentence(new_id, &m.link_type, &m.other),
                record_type.to_string(),
                new_id.to_string(),
                m.other_type,
                m.other.clone(),
            ),
            Side::Incoming => (
                sentence(&m.other, &m.link_type, old_id),
                sentence(&m.other, &m.link_type, new_id),
                m.other_type,
                m.other.clone(),
                record_type.to_string(),
                new_id.to_string(),
            ),
        };
        if batch.link(&m.link_type, &from_i, &to_i)?.is_some() {
            drawn.already_present.push(new_s.clone());
        } else {
            batch.put_link(&m.link_type, &from_t, &from_i, &to_t, &to_i, m.properties)?;
            drawn.drawn.push(new_s.clone());
        }
        match m.side {
            Side::Outgoing => batch.delete_link(&m.link_type, old_id, &m.other)?,
            Side::Incoming => batch.delete_link(&m.link_type, &m.other, old_id)?,
        };
        moved.push(format!("{old_s} → {new_s}"));
    }

    let retired_by = sentence(new_id, names::link::OBSOLETES, old_id);
    if already_retired {
        drawn.already_present.push(retired_by.clone());
    } else {
        let evidence = format!(
            "{new_id} replaces {old_id}: declared by the writer through `replaces` on {via}. {old_id}'s ending is \
             recorded in chg:replaced:{old_id}:by:{new_id}, and the thread that says what it was for moved to \
             {new_id}."
        );
        batch.put_link(
            names::link::OBSOLETES,
            record_type,
            new_id,
            record_type,
            old_id,
            Properties::from_iter([("evidence".to_string(), Value::String(evidence))]),
        )?;
        drawn.drawn.push(retired_by.clone());
    }
    let ending = match (&change_event, &snapshot) {
        (Some(c), Some(s)) => format!(
            "{c} records {old_id}'s ending as a deprecation that removed it from the live design; {s} holds its \
             final state and edges, so what moved is still on its timeline"
        ),
        (Some(c), None) => format!(
            "{c} records {old_id}'s ending as a deprecation that removed it from the live design"
        ),
        _ => format!(
            "{old_id} was already replaced by {new_id}; its ending was recorded then, and no second one was written"
        ),
    };
    let standing = standing(&*batch, record_type, new_id, old_id, &old)?;
    Ok(Supersession {
        replaced: old_id.to_string(),
        retired_by,
        moved,
        stays_on_replaced: stays,
        ending,
        change_event,
        snapshot,
        standing,
        drawn,
    })
}

/// What a call's `distinct_from` and `replaces` kept (reflow2's `KeptChoice`): the judgement, then each record
/// replaced, once, in the order named.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept {
    pub judged: Option<JudgedDistinct>,
    pub replaced: Vec<Supersession>,
}

/// Keep the choice the call made past the near-match check (reflow2's `keep_the_choice`): the `distinct_from`
/// judgement on the record, then each record it `replaces`. The links drawn are added to `drawn`.
pub(crate) fn keep_the_choice(
    batch: &mut dyn Writer,
    record_type: &str,
    id: &str,
    via: &str,
    replaces: &[String],
    distinct_from: Option<&[String]>,
    drawn: &mut Drawn,
) -> Result<Kept, GraphError> {
    let mut kept = Kept::default();
    if let Some(judged) = distinct_from {
        let stored: Vec<String> = batch
            .record(record_type, id)?
            .and_then(|r| match r.properties.get(DISTINCT_FROM) {
                Some(Value::List(items)) => Some(
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect(),
                ),
                _ => None,
            })
            .unwrap_or_default();
        kept.judged = judged_distinct(batch, id, &stored, judged)?;
        if let Some(j) = &kept.judged
            && j.recorded != stored
        {
            let set = Properties::from_iter([(
                DISTINCT_FROM.to_string(),
                Value::List(j.recorded.iter().cloned().map(Value::String).collect()),
            )]);
            crate::common::fields::revise_or_create(batch, record_type, id, set)?;
        }
    }
    let mut seen = std::collections::HashSet::new();
    for old in replaces {
        if !seen.insert(old.as_str()) {
            continue;
        }
        let s = supersede(batch, record_type, id, old, via)?;
        drawn.extend(s.drawn.clone());
        kept.replaced.push(s);
    }
    Ok(kept)
}
