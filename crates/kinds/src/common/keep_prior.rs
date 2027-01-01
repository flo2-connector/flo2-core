//! Keeping a revised record's earlier content (detailed design 6, section 2, `common/keep_prior.rs`; choice K3):
//! a snapshot of what a revise would lose, when no snapshot already holds it, and the reply's `revision` block that
//! says what moved and where the earlier value is kept.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/temporal.rs` (`PRESERVE_EPOCH_ID`, `BOOKKEEPING_TYPES`,
//! `COMMITMENT_EDGES`, `snapshot_id`, `MAX_SNAPSHOT_REVISIONS`, `preserve_prior_state`, `snapshot_state`,
//! `snapshot_from`, `prior_state_coverage`, `snapshots_of`, `pin_at_epoch`, `add_epoch`), `balance.rs` (`is_status_snapshot_id`) and
//! `crates/reflow2-mcp/src/tools/capture.rs` (`preserve_prior`, `removed_properties`, `revision_of`, `Revision`,
//! `edge_aware`). One change, choice K3: the snapshots of a record are read by `target_id`, an indexed property,
//! where reflow2 read every snapshot in the design.
//!
//! An import keeps what it replaced here too ([`BeforeAnImport`]; the owner's word of 2026-12-23), where reflow2
//! kept nothing: `tools` hands it to `exchange`, which may not use this module (interface 11, section 4, rule
//! 11).

use schema::names;
use std::collections::{BTreeMap, HashMap};

use graph::{Expect, GraphError, Properties, Reader, Record, Value, Writer};
use serde::Serialize;

use crate::common::resolve::first_type_holding;
use crate::status_moves::STATUS_MOVES;

/// The epoch the snapshots a write takes to keep earlier content are pinned to, made when one is first needed.
pub const PRESERVE_EPOCH: &str = "epoch:preserved-on-write";

/// The record types whose links are bookkeeping about the design, not part of it: a snapshot leaves them out.
pub(crate) const BOOKKEEPING_TYPES: &[&str] = &[
    names::record::DESIGN_EPOCH,
    names::record::SNAPSHOT,
    names::record::CHANGE_EVENT,
    names::record::TEMPORAL_FACT,
    names::record::DIMENSION_ASSESSMENT,
    names::record::DIMENSION_OBSERVATION,
    names::record::FRAGMENT,
    names::record::DRIFT_EVENT,
    names::record::QUESTION,
];

/// The link types that are design content even though they reach a bookkeeping record: a snapshot keeps them.
pub(crate) const COMMITMENT_LINKS: &[&str] = &[names::link::SCHEDULED_FOR];

/// How many distinct snapshots one record may have in one epoch that bounds a round of work. [`PRESERVE_EPOCH`] bounds
/// none: every write's snapshot goes there for as long as the design is kept, so it holds as many as there are.
const MAX_SNAPSHOT_REVISIONS: usize = 64;

/// How many of a record's snapshots in [`PRESERVE_EPOCH`] a write looks through for the content it replaces, newest
/// first, so that what a write reads does not grow with every write before it. Content only an older one holds is kept
/// again.
const LOOKED_THROUGH: usize = 64;

/// The id prefix of the snapshots a release takes of statuses, which keep no earlier content.
const STATUS_SNAPSHOT_PREFIX: &str = "snap:release-status:";

/// Make the epoch [`PRESERVE_EPOCH`] if the design has none (reflow2's `add_epoch` with its name, kind and
/// sequence; its status is the schema's default, `arrived`).
pub(crate) fn ensure_preserve_epoch(batch: &mut dyn Writer) -> Result<(), GraphError> {
    if batch
        .record(names::record::DESIGN_EPOCH, PRESERVE_EPOCH)?
        .is_none()
    {
        let props = Properties::from_iter([
            (
                "name".to_string(),
                Value::String("Preserved on write".into()),
            ),
            ("epoch_type".to_string(), Value::String("revision".into())),
            ("sequence".to_string(), Value::Int(0)),
        ]);
        batch.put_record(
            names::record::DESIGN_EPOCH,
            PRESERVE_EPOCH,
            props,
            Expect::New,
        )?;
    }
    Ok(())
}

/// One link of a snapshotted record, as its snapshot's `edges` keeps it (reflow2's `SnapshotEdge`).
#[derive(Debug, Serialize)]
struct SnapshotLink {
    direction: String,
    edge_type: String,
    other_type: String,
    other_id: String,
    properties: Properties,
}

/// Take a snapshot of `state` as the record `record_type`/`id` holds it, pinned to `epoch` (reflow2's
/// `snapshot_state`): its properties as JSON with sorted names, and its links as they stand now, bookkeeping left
/// out. The first snapshot of a record in an epoch is `snap:{epoch}:{id}`, later ones `:r2`, `:r3`; one the same as
/// the last is not taken again. Answers the snapshot's id.
pub fn snapshot_state(
    batch: &mut dyn Writer,
    epoch: &str,
    record_type: &str,
    id: &str,
    state: &Properties,
) -> Result<String, GraphError> {
    let links = snapshot_links(&*batch, id, &mut HashMap::new())?;
    snapshot_with_links(batch, epoch, record_type, id, state, &links)
}

/// The type of each record at a link's other end, as it was read: a record many others link to is read once.
type FarTypes = HashMap<String, Option<String>>;

/// The links of `id` as `reader` holds them, as a snapshot keeps them: sorted, bookkeeping left out, as JSON.
fn snapshot_links<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
    types: &mut FarTypes,
) -> Result<String, GraphError> {
    let mut links: Vec<SnapshotLink> = Vec::new();
    let out: Vec<graph::Link> = reader.links_out(id, None)?.collect::<Result<_, _>>()?;
    let inn: Vec<graph::Link> = reader.links_in(id, None)?.collect::<Result<_, _>>()?;
    for (link, direction) in out
        .into_iter()
        .map(|l| (l, "out"))
        .chain(inn.into_iter().map(|l| (l, "in")))
    {
        let other_id = if direction == "out" {
            link.to.clone()
        } else {
            link.from.clone()
        };
        let other_type = match types.get(&other_id) {
            Some(read) => read.clone(),
            None => {
                let read = first_type_holding(reader, &other_id)?;
                types.insert(other_id.clone(), read.clone());
                read
            }
        };
        let Some(other_type) = other_type else {
            continue;
        };
        if BOOKKEEPING_TYPES.contains(&other_type.as_str())
            && !COMMITMENT_LINKS.contains(&link.link_type.as_str())
        {
            continue;
        }
        links.push(SnapshotLink {
            direction: direction.to_string(),
            edge_type: link.link_type,
            other_type,
            other_id,
            properties: link.properties,
        });
    }
    links.sort_by(|a, b| {
        (&a.direction, &a.edge_type, &a.other_id).cmp(&(&b.direction, &b.edge_type, &b.other_id))
    });
    serde_json::to_string(&links)
        .map_err(|e| GraphError::Storage(format!("snapshot edges for {id}: {e}")))
}

/// The id of a record's snapshot in an epoch: the first is `snap:{epoch}:{id}`, a later one adds `:r2`, `:r3`.
fn snapshot_id(epoch: &str, id: &str, revision: usize) -> String {
    if revision == 1 {
        format!("snap:{epoch}:{id}")
    } else {
        format!("snap:{epoch}:{id}:r{revision}")
    }
}

/// The number of the newest snapshot of `id` in `epoch`, 0 when there is none. They are numbered one after another, so
/// it is found by doubling and then halving: a few reads, however many there are.
fn newest_revision<R: Reader + ?Sized>(
    reader: &R,
    epoch: &str,
    id: &str,
) -> Result<usize, GraphError> {
    let there = |revision: usize| {
        let snapshot = reader.record(names::record::SNAPSHOT, &snapshot_id(epoch, id, revision))?;
        Ok::<bool, GraphError>(snapshot.is_some())
    };
    let (mut held, mut free) = (0, 1);
    while there(free)? {
        held = free;
        free *= 2;
    }
    while free - held > 1 {
        let between = held + (free - held) / 2;
        if there(between)? {
            held = between;
        } else {
            free = between;
        }
    }
    Ok(held)
}

/// The snapshots of `id` a write looks through for what it replaces: every one, but of [`PRESERVE_EPOCH`]'s only the
/// newest [`LOOKED_THROUGH`] once there are more.
fn looked_through<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<Vec<Record>, GraphError> {
    let past = snapshot_id(PRESERVE_EPOCH, id, LOOKED_THROUGH + 1);
    if reader.record(names::record::SNAPSHOT, &past)?.is_none() {
        return reader
            .records_by_property(
                names::record::SNAPSHOT,
                "target_id",
                &Value::String(id.to_string()),
            )?
            .collect();
    }
    let newest = newest_revision(reader, PRESERVE_EPOCH, id)?;
    let of_writes = snapshot_id(PRESERVE_EPOCH, id, 1);
    let mut ids: Vec<String> = (newest + 1 - LOOKED_THROUGH..=newest)
        .map(|revision| snapshot_id(PRESERVE_EPOCH, id, revision))
        .collect();
    for link in reader.links_out(id, Some(names::link::HAS_SNAPSHOT))? {
        let link = link?;
        if !link.to.starts_with(&of_writes) {
            ids.push(link.to);
        }
    }
    let mut found = Vec::with_capacity(ids.len());
    for id in ids {
        found.extend(reader.record(names::record::SNAPSHOT, &id)?);
    }
    Ok(found)
}

/// Which properties of `now` differ from what the record held when the digits of its content's hash began with `mark`,
/// sorted: read
/// from its snapshots. `None` when none of those looked through has that content, so it cannot be told.
pub fn changed_since(
    reader: &dyn Reader,
    now: &Record,
    mark: &str,
) -> Result<Option<Vec<String>>, GraphError> {
    for snapshot in looked_through(reader, &now.id)? {
        if !keeps_earlier_content(&snapshot.id) {
            continue;
        }
        let Some(was) = state_of(&snapshot) else {
            continue;
        };
        if content_digits(&was).starts_with(mark) {
            let mut names: Vec<String> = was
                .keys()
                .chain(now.properties.keys())
                .filter(|name| was.get(*name) != now.properties.get(*name))
                .cloned()
                .collect();
            names.sort();
            names.dedup();
            return Ok(Some(names));
        }
    }
    Ok(None)
}

/// The hex digits of the hash of a record's content, without the name of the hash before them.
pub fn content_digits(properties: &Properties) -> String {
    let hash = graph::content_hash(properties);
    hash.strip_prefix("sha256:").unwrap_or(&hash).to_string()
}

/// The content a snapshot keeps, when it reads.
fn state_of(snapshot: &Record) -> Option<Properties> {
    let state = snapshot.properties.get("state").and_then(Value::as_str)?;
    serde_json::from_str(state).ok()
}

/// [`snapshot_state`], with the record's links as `links_json` gives them.
fn snapshot_with_links(
    batch: &mut dyn Writer,
    epoch: &str,
    record_type: &str,
    id: &str,
    state: &Properties,
    links_json: &str,
) -> Result<String, GraphError> {
    let state_json = serde_json::to_string(state)
        .map_err(|e| GraphError::Storage(format!("snapshot state for {id}: {e}")))?;
    let newest = newest_revision(&*batch, epoch, id)?;
    let revision = newest + 1;
    if newest > 0
        && let Some(existing) =
            batch.record(names::record::SNAPSHOT, &snapshot_id(epoch, id, newest))?
    {
        let same = |key: &str, want: &str| {
            existing.properties.get(key).and_then(Value::as_str) == Some(want)
        };
        if same("state", &state_json) && same("edges", links_json) {
            return Ok(existing.id);
        }
    }
    if revision > MAX_SNAPSHOT_REVISIONS && epoch != PRESERVE_EPOCH {
        return Err(GraphError::refused(format!(
            "node '{id}' already has {MAX_SNAPSHOT_REVISIONS} distinct snapshots in epoch '{epoch}'; open a new \
             epoch rather than revising further in this one"
        )));
    }
    let snap = snapshot_id(epoch, id, revision);
    let props = Properties::from_iter([
        ("target_id".to_string(), Value::String(id.to_string())),
        (
            "target_type".to_string(),
            Value::String(record_type.to_string()),
        ),
        ("state".to_string(), Value::String(state_json)),
        ("edges".to_string(), Value::String(links_json.to_string())),
    ]);
    batch.put_record(names::record::SNAPSHOT, &snap, props, Expect::New)?;
    batch.put_link(
        names::link::HAS_SNAPSHOT,
        record_type,
        id,
        names::record::SNAPSHOT,
        &snap,
        Properties::new(),
    )?;
    batch.put_link(
        names::link::AT_EPOCH,
        names::record::SNAPSHOT,
        &snap,
        names::record::DESIGN_EPOCH,
        epoch,
        Properties::new(),
    )?;
    Ok(snap)
}

/// Every snapshot of `id`, oldest first (reflow2's `snapshots_of`, read by its `HAS_SNAPSHOT` links as reflow2 reads
/// them): by the sequence of the epoch each is pinned to, then its revision in that epoch, then its id. A release's
/// status snapshot keeps no earlier content and is left out.
pub fn snapshots_of<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<Vec<Record>, GraphError> {
    let held: Vec<graph::Link> = reader
        .links_out(id, Some(names::link::HAS_SNAPSHOT))?
        .collect::<Result<_, _>>()?;
    let mut found = Vec::new();
    for link in held {
        if !keeps_earlier_content(&link.to) {
            continue;
        }
        let Some(snapshot) = reader.record(names::record::SNAPSHOT, &link.to)? else {
            continue;
        };
        let at = reader
            .links_out(&link.to, Some(names::link::AT_EPOCH))?
            .next()
            .transpose()?;
        let sequence = match at {
            Some(at) => reader
                .record(names::record::DESIGN_EPOCH, &at.to)?
                .and_then(|e| e.properties.get("sequence").and_then(Value::as_i64)),
            None => None,
        };
        found.push((snapshot, sequence));
    }
    Ok(oldest_first(found))
}

/// Whether the snapshot of this id keeps a record's earlier content: a release's status snapshot does not.
pub fn keeps_earlier_content(snapshot_id: &str) -> bool {
    !snapshot_id.starts_with(STATUS_SNAPSHOT_PREFIX)
}

/// One record's snapshots, each with the sequence of the epoch it is pinned to where that has one, put oldest first:
/// by that sequence (0 where there is none), then its revision in that epoch, then its id.
pub fn oldest_first(snapshots: Vec<(Record, Option<i64>)>) -> Vec<Record> {
    let mut rows: Vec<(i64, usize, Record)> = snapshots
        .into_iter()
        .map(|(snapshot, sequence)| {
            let revision = snapshot
                .id
                .rsplit_once(":r")
                .and_then(|(_, n)| n.parse::<usize>().ok())
                .unwrap_or(1);
            (sequence.unwrap_or(0), revision, snapshot)
        })
        .collect();
    rows.sort_by(|a, b| (a.0, a.1, &a.2.id).cmp(&(b.0, b.1, &b.2.id)));
    rows.into_iter().map(|(_, _, snapshot)| snapshot).collect()
}

/// Which snapshots already hold a record's earlier content (reflow2's `PriorStateCoverage`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Coverage {
    /// The first snapshot, by id, holding the whole earlier content.
    pub whole: Option<String>,
    /// For each field, the first snapshot, by id, holding its earlier value.
    pub by_field: BTreeMap<String, String>,
}

/// Which of the snapshots of `target_id` hold the earlier content whose hash is `hash`, or the earlier value of each
/// of `fields` (reflow2's `prior_state_coverage`, reading the snapshots by `target_id`: choice K3). A field the
/// earlier content did not hold is never covered, and a snapshot whose state will not read is not evidence.
pub(crate) fn coverage<R: Reader + ?Sized>(
    reader: &R,
    target_id: &str,
    hash: &str,
    fields: &[String],
    prior: &Properties,
) -> Result<Coverage, GraphError> {
    let mut out = Coverage::default();
    for snapshot in looked_through(reader, target_id)? {
        if !keeps_earlier_content(&snapshot.id) {
            continue;
        }
        let Some(state) = state_of(&snapshot) else {
            continue;
        };
        if graph::content_hash(&state) == hash
            && out.whole.as_ref().is_none_or(|w| snapshot.id < *w)
        {
            out.whole = Some(snapshot.id.clone());
        }
        for field in fields {
            let Some(was) = prior.get(field) else {
                continue;
            };
            if state.get(field) == Some(was) {
                out.by_field
                    .entry(field.clone())
                    .and_modify(|held| {
                        if snapshot.id < *held {
                            held.clone_from(&snapshot.id);
                        }
                    })
                    .or_insert_with(|| snapshot.id.clone());
            }
        }
    }
    Ok(out)
}

/// The names `prior` held that `now` does not, sorted.
fn removed(prior: &Properties, now: &Properties) -> Vec<String> {
    prior
        .keys()
        .filter(|k| is_said(k) && !now.contains_key(*k))
        .cloned()
        .collect()
}

/// Whether a property is what somebody said of the record. The moves of its status are kept by the write itself and never lose
/// a line, so a revise replaces nothing there.
fn is_said(property: &str) -> bool {
    property != STATUS_MOVES
}

/// Keep what a revise would lose (reflow2's `preserve_prior`): when `now` replaced or removed a value `prior`
/// held and no snapshot holds it, a snapshot of `prior` pinned to [`PRESERVE_EPOCH`]. As in reflow2, a refusal
/// here leaves the write standing and the reply's `revision` names the fields at risk; a storage failure fails
/// the write.
pub fn preserve_prior(
    batch: &mut dyn Writer,
    prior: &Record,
    now: &Properties,
) -> Result<(), GraphError> {
    keep(batch, prior, now, |batch| {
        snapshot_links(batch, &prior.id, &mut HashMap::new())
    })
    .map(|_| ())
}

/// What was done with a record's earlier content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    /// Nothing it held was replaced or removed.
    NothingReplaced,
    /// These snapshots hold every value replaced, one of them the whole content or each some of it.
    In(Vec<String>),
    /// No snapshot could be taken, and why: the write stands, as in reflow2.
    Not(String),
}

/// The keeping of what one import replaced: the same snapshot, of the same content, in the same epoch as a revise keeps.
#[derive(Debug, Default)]
pub struct BeforeAnImport {
    types: FarTypes,
}

impl BeforeAnImport {
    /// Keep what `prior` held, the record as the design held it before the import, when `now` lost some of it. Asked
    /// once the whole document is in the batch, so that a snapshot the document brings counts and is never written over.
    /// The links kept beside the content are the ones the record had before the import, as the content is.
    pub fn keep(
        &mut self,
        batch: &mut dyn Writer,
        prior: &Record,
        now: &Properties,
    ) -> Result<Kept, GraphError> {
        let types = &mut self.types;
        keep(batch, prior, now, |batch| {
            snapshot_links(batch.before_writes(), &prior.id, types)
        })
    }
}

fn keep(
    batch: &mut dyn Writer,
    prior: &Record,
    now: &Properties,
    links: impl FnOnce(&dyn Writer) -> Result<String, GraphError>,
) -> Result<Kept, GraphError> {
    let replaced: Vec<String> = now
        .iter()
        .filter(|(k, v)| is_said(k) && prior.properties.get(*k).is_some_and(|old| old != *v))
        .map(|(k, _)| k.clone())
        .chain(removed(&prior.properties, now))
        .collect();
    if replaced.is_empty() {
        return Ok(Kept::NothingReplaced);
    }
    let hash = graph::content_hash(&prior.properties);
    let held = coverage(&*batch, &prior.id, &hash, &replaced, &prior.properties)?;
    if let Some(whole) = held.whole {
        return Ok(Kept::In(vec![whole]));
    }
    if replaced.iter().all(|f| held.by_field.contains_key(f)) {
        let mut each: Vec<String> = held.by_field.into_values().collect();
        each.sort();
        each.dedup();
        return Ok(Kept::In(each));
    }
    let links = links(batch)?;
    let taken = ensure_preserve_epoch(batch).and_then(|()| {
        snapshot_with_links(
            batch,
            PRESERVE_EPOCH,
            &prior.record_type,
            &prior.id,
            &prior.properties,
            &links,
        )
    });
    match taken {
        Ok(snapshot) => Ok(Kept::In(vec![snapshot])),
        Err(e @ (GraphError::Storage(_) | GraphError::Stopped)) => Err(e),
        Err(refused) => Ok(Kept::Not(refused.to_string())),
    }
}

/// A replaced field and the value it held (reflow2's `ReplacedField`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReplacedField {
    pub field: String,
    pub prior: Value,
}

/// A text field that lost characters (reflow2's `ShortenedField`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShortenedField {
    pub field: String,
    pub before_chars: usize,
    pub after_chars: usize,
    pub removed_chars: usize,
}

/// What a revise moved, for the reply (reflow2's `Revision`, its fields in its order).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Revision {
    pub replaced: Vec<ReplacedField>,
    pub added: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    pub changed: bool,
    pub prior_content_hash: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_state_preserved_in: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fields_preserved_in: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields_at_risk: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shortened: Vec<ShortenedField>,
    pub note: String,
    /// How many links the call drew, said beside the properties (reflow2's `edge_aware`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edges_changed: Option<usize>,
}

fn chars(v: &Value) -> Option<usize> {
    v.as_str().map(|s| s.chars().count())
}

/// What a revise of `prior` into `now` moved, and where each earlier value is kept (reflow2's `revision_of`), read
/// after [`preserve_prior`] so a snapshot it took is named.
pub fn revision_of<R: Reader + ?Sized>(
    reader: &R,
    prior: &Record,
    now: &Properties,
) -> Result<Revision, GraphError> {
    let mut replaced = Vec::new();
    let mut added = Vec::new();
    let mut shortened = Vec::new();
    let removed = removed(&prior.properties, now);
    for key in &removed {
        let old = &prior.properties[key];
        if let Some(before) = chars(old).filter(|n| *n > 0) {
            shortened.push(ShortenedField {
                field: key.clone(),
                before_chars: before,
                after_chars: 0,
                removed_chars: before,
            });
        }
        replaced.push(ReplacedField {
            field: key.clone(),
            prior: old.clone(),
        });
    }
    for (key, new_value) in now.iter().filter(|(k, _)| is_said(k)) {
        match prior.properties.get(key) {
            Some(old) if old != new_value => {
                if let (Some(before), Some(after)) = (chars(old), chars(new_value))
                    && before > after
                {
                    shortened.push(ShortenedField {
                        field: key.clone(),
                        before_chars: before,
                        after_chars: after,
                        removed_chars: before - after,
                    });
                }
                replaced.push(ReplacedField {
                    field: key.clone(),
                    prior: old.clone(),
                });
            }
            Some(_) => {}
            None => added.push(key.clone()),
        }
    }
    shortened.sort_by_key(|s| std::cmp::Reverse(s.removed_chars));
    replaced.sort_by(|a, b| a.field.cmp(&b.field));
    added.sort();

    let changed = !replaced.is_empty() || !added.is_empty();
    let prior_content_hash = graph::content_hash(&prior.properties);
    let replaced_fields: Vec<String> = replaced.iter().map(|r| r.field.clone()).collect();
    let kept = coverage(
        reader,
        &prior.id,
        &prior_content_hash,
        &replaced_fields,
        &prior.properties,
    )?;
    let preserved = kept.whole.clone();
    let fields_preserved_in = if preserved.is_some() {
        BTreeMap::new()
    } else {
        kept.by_field.clone()
    };
    let fields_at_risk: Vec<String> = if preserved.is_some() {
        Vec::new()
    } else {
        replaced_fields
            .iter()
            .filter(|f| !kept.by_field.contains_key(*f))
            .cloned()
            .collect()
    };
    let n = replaced.len();
    let ies = if n == 1 { "y" } else { "ies" };
    let note = if replaced.is_empty() && changed {
        "This call added properties to an existing node and overwrote nothing.".to_string()
    } else if !changed {
        "This node already held exactly what this call passed; nothing moved.".to_string()
    } else if let Some(snapshot) = &preserved {
        format!(
            "This call REPLACED {n} propert{ies} on a node that already existed — and the state it replaced IS \
             PRESERVED, in `{snapshot}`. Nothing is lost and the history is right, so there is nothing to do \
             about it."
        )
    } else if fields_at_risk.is_empty() {
        format!(
            "This call REPLACED {n} propert{ies} on a node that already existed. No single snapshot holds the \
             whole prior state — but EVERY replaced field's prior value IS preserved, field by field, in \
             `fields_preserved_in` above. Nothing is lost. This is the ordinary shape after a second write \
             following one `snapshot_before_change`, and it needs no undo: read the named snapshot if you want a \
             value back."
        )
    } else {
        let one = fields_at_risk.len() == 1;
        let tail = if fields_preserved_in.is_empty() {
            String::new()
        } else {
            let one_fine = fields_preserved_in.len() == 1;
            // reflow2's words, as they stand: "FIELDS ARE IS FINE" when several are fine.
            format!(
                " THE OTHER REPLACED FIELD{} IS FINE: {} — see `fields_preserved_in`, and do NOT include {} in \
                 the undo.",
                if one_fine { "" } else { "S ARE" },
                fields_preserved_in
                    .keys()
                    .map(|f| format!("`{f}`"))
                    .collect::<Vec<_>>()
                    .join(", "),
                if one_fine { "it" } else { "them" },
            )
        };
        format!(
            "This call REPLACED {n} propert{ies} on a node that already existed, AND NO SNAPSHOT HOLDS THE PRIOR \
             VALUE OF {} — checked, not assumed. For {}, the value in `replaced` above is the only copy in \
             existence and this reply is the only place it appears. `snapshot_before_change` BEFORE the merge is \
             what puts the old state in the design's own timeline; called now it would snapshot the REPLACEMENT \
             and the history would be wrong. To undo: write {} prior value{} back, then snapshot_before_change, \
             then re-apply.{tail}",
            fields_at_risk
                .iter()
                .map(|f| format!("`{f}`"))
                .collect::<Vec<_>>()
                .join(", "),
            if one { "that field" } else { "those fields" },
            if one { "that" } else { "those" },
            if one { "" } else { "s" },
        )
    };
    let note = if shortened.is_empty() {
        note
    } else {
        let total: usize = shortened.iter().map(|s| s.removed_chars).sum();
        format!(
            "⚠️ THIS CALL REMOVED {total} CHARACTER(S) OF TEXT: {}. That may be exactly what you meant. It is \
             reported because a rewrite that drops a paragraph and one that does not used to produce the same \
             reply, and two paragraphs were lost that way in one session before anybody noticed. The prior value \
             of each field is in `replaced` above. {note}",
            shortened
                .iter()
                .map(|s| format!(
                    "`{}` {} → {} chars (−{})",
                    s.field, s.before_chars, s.after_chars, s.removed_chars
                ))
                .collect::<Vec<_>>()
                .join(", "),
        )
    };
    Ok(Revision {
        replaced,
        added,
        removed,
        changed,
        prior_content_hash,
        prior_state_preserved_in: preserved,
        fields_preserved_in,
        fields_at_risk,
        shortened,
        note,
        edges_changed: None,
    })
}

impl Revision {
    /// Say how many links the call drew beside its properties (reflow2's `edge_aware`): when no property moved and
    /// links were drawn, the note says so.
    pub fn edge_aware(&mut self, edges_drawn: usize) {
        self.edges_changed = Some(edges_drawn);
        if !self.changed && edges_drawn > 0 {
            self.note = format!(
                "This node's properties already held exactly what this call passed, so none moved (`changed: \
                 false`); the call drew {edges_drawn} edge{} — see `edges_drawn`.",
                if edges_drawn == 1 { "" } else { "s" }
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::WriterFacts;
    use graph::stand_in::StandInDesign;
    use std::time::Duration;

    fn text(pairs: &[(&str, &str)]) -> Properties {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
            .collect()
    }

    fn design_with_a_requirement() -> (StandInDesign, Record) {
        let d = crate::testing::empty();
        let mut b = d
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        b.put_record(
            "Requirement",
            "req:a",
            text(&[("name", "A"), ("statement", "The first wording.")]),
            Expect::New,
        )
        .unwrap();
        b.commit().unwrap();
        let prior = d.view().record("Requirement", "req:a").unwrap().unwrap();
        (d, prior)
    }

    #[test]
    fn a_revise_that_loses_a_value_keeps_it_in_a_snapshot_and_says_where() {
        let (d, prior) = design_with_a_requirement();
        let mut b = d
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        let mut now = prior.properties.clone();
        now.insert("statement".into(), Value::String("Shorter.".into()));
        b.put_record("Requirement", "req:a", now.clone(), Expect::Existing)
            .unwrap();
        preserve_prior(&mut b, &prior, &now).unwrap();
        let snap = "snap:epoch:preserved-on-write:req:a";
        let kept = b.record("Snapshot", snap).unwrap().expect("the snapshot");
        assert_eq!(
            kept.properties["state"],
            Value::String(serde_json::to_string(&prior.properties).unwrap())
        );
        assert!(b.link("HAS_SNAPSHOT", "req:a", snap).unwrap().is_some());
        assert!(b.link("AT_EPOCH", snap, PRESERVE_EPOCH).unwrap().is_some());
        let epoch = b.record("DesignEpoch", PRESERVE_EPOCH).unwrap().unwrap();
        assert_eq!(epoch.properties["status"], Value::String("arrived".into()));

        let rev = revision_of(&b, &prior, &now).unwrap();
        assert_eq!(rev.prior_state_preserved_in.as_deref(), Some(snap));
        assert_eq!(rev.replaced[0].field, "statement");
        assert_eq!(rev.shortened[0].removed_chars, 10);
        assert!(rev.note.starts_with(
            "⚠️ THIS CALL REMOVED 10 CHARACTER(S) OF TEXT: `statement` 18 → 8 chars (−10)."
        ));
        assert!(rev.note.ends_with(&format!(
            "This call REPLACED 1 property on a node that already existed — and the state it replaced IS \
             PRESERVED, in `{snap}`. Nothing is lost and the history is right, so there is nothing to do about it."
        )));

        // The same content again is not snapshotted twice.
        preserve_prior(&mut b, &prior, &now).unwrap();
        assert!(
            b.record("Snapshot", &format!("{snap}:r2"))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_write_keeps_what_it_replaces_however_many_writes_came_before() {
        let (d, mut prior) = design_with_a_requirement();
        let mut b = d
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        let held = |n: usize| Value::String(format!("Said {n}."));
        for n in 1..=200 {
            let mut now = prior.properties.clone();
            now.insert("statement".into(), held(n));
            b.put_record("Requirement", "req:a", now.clone(), Expect::Existing)
                .unwrap();
            preserve_prior(&mut b, &prior, &now).unwrap();
            let kept = revision_of(&b, &prior, &now).unwrap();
            assert_eq!(
                kept.prior_state_preserved_in,
                Some(snapshot_id(PRESERVE_EPOCH, "req:a", n)),
                "write {n}"
            );
            prior.properties = now;
        }
        assert_eq!(newest_revision(&b, PRESERVE_EPOCH, "req:a").unwrap(), 200);
        assert_eq!(newest_revision(&b, PRESERVE_EPOCH, "req:none").unwrap(), 0);
        let every = snapshots_of(&b, "req:a").unwrap();
        assert_eq!(every.len(), 200);
        for (n, snapshot) in every.iter().enumerate().skip(1) {
            assert_eq!(state_of(snapshot).unwrap()["statement"], held(n));
        }
        // A write looks through the newest alone.
        assert_eq!(looked_through(&b, "req:a").unwrap().len(), LOOKED_THROUGH);

        // What changed since a version was read, where one looked through holds it.
        let was = state_of(&every[199]).unwrap();
        let read = content_digits(&was);
        let since = changed_since(&b, &prior, &read[..12]).unwrap();
        assert_eq!(since, Some(vec!["statement".to_string()]));
        let first = content_digits(&state_of(&every[0]).unwrap());
        assert_eq!(changed_since(&b, &prior, &first).unwrap(), None);
    }

    #[test]
    fn an_epoch_that_bounds_a_round_of_work_holds_64_snapshots_of_one_record() {
        let (d, prior) = design_with_a_requirement();
        let mut b = d
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        let epoch = Properties::from_iter([
            ("name".to_string(), Value::String("A round".into())),
            ("epoch_type".to_string(), Value::String("revision".into())),
            ("sequence".to_string(), Value::Int(1)),
        ]);
        b.put_record("DesignEpoch", "epoch:a", epoch, Expect::New)
            .unwrap();
        let mut take = |n: usize| {
            let mut state = prior.properties.clone();
            state.insert("statement".into(), Value::String(format!("Said {n}.")));
            snapshot_state(&mut b, "epoch:a", "Requirement", "req:a", &state)
        };
        for n in 1..=64 {
            assert_eq!(take(n).unwrap(), snapshot_id("epoch:a", "req:a", n));
        }
        // One the same as the last is not taken again, and one more is refused.
        assert_eq!(take(64).unwrap(), snapshot_id("epoch:a", "req:a", 64));
        let refused = take(65).unwrap_err().to_string();
        assert!(
            refused.contains("already has 64 distinct snapshots"),
            "{refused}"
        );
    }

    #[test]
    fn a_revise_that_only_adds_moves_nothing_and_keeps_no_snapshot() {
        let (d, prior) = design_with_a_requirement();
        let mut b = d
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        let mut now = prior.properties.clone();
        now.insert("source".into(), Value::String("a user".into()));
        preserve_prior(&mut b, &prior, &now).unwrap();
        assert!(b.record("DesignEpoch", PRESERVE_EPOCH).unwrap().is_none());
        let mut rev = revision_of(&b, &prior, &now).unwrap();
        assert_eq!(rev.added, ["source"]);
        assert!(rev.changed);
        assert_eq!(
            rev.note,
            "This call added properties to an existing node and overwrote nothing."
        );
        let mut same = revision_of(&b, &prior, &prior.properties).unwrap();
        assert!(!same.changed);
        same.edge_aware(1);
        assert_eq!(
            same.note,
            "This node's properties already held exactly what this call passed, so none moved (`changed: \
             false`); the call drew 1 edge — see `edges_drawn`."
        );
        rev.edge_aware(0);
        assert_eq!(rev.edges_changed, Some(0));
    }
}
