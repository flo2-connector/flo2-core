//! `release_includes_all`: every artifact and component put in a release's manifest, and the statuses the release
//! saw kept beside it.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/operate.rs` (`release_includes_all`, `release_includes`,
//! `ManifestDisposition`, `ManifestEntry`, `DerivedManifest`, `write_manifest_and_snapshot`), `balance.rs`
//! (`STATUS_SNAPSHOT_*`, `StatusEntry`, `StatusSnapshotPayload`, `StatusSnapshotReport`, `current_statuses`,
//! `kept_statuses`, `release_epoch_sequence`, `releases_keeping_a_snapshot`, `plan_status_snapshot`,
//! `settle_status_snapshot`, `parse_payload`, `apply_payload`, `delta`, `whole`) and `detect.rs`
//! (`discontinued_ids`), in reflow2's order and words. The tool reads every artifact, component and release, and the
//! status of every capability, decision, requirement and check: one of the whole-type reads detailed design 6
//! allows (choice K4). As in reflow2, a dry run reads as much as a call that writes.
//!
//! reflow2's notes on the status snapshot name `changelog_view`, which reads it, and a follow-up in reflow2's own
//! design. flo2-core keeps neither, so those clauses are left out (interface 10, rule 7; the owner's word of
//! 2026-12-09); the snapshot is still kept as reflow2 keeps it, so an exported design carries it.

use schema::names;
use std::collections::{BTreeMap, BTreeSet};

use graph::{Properties, Record, Value, Writer};
use serde::{Deserialize, Serialize};

use crate::Refused;
use crate::common::fields::not_found;

/// The id prefix of a release's status snapshot.
pub(crate) const STATUS_SNAPSHOT_PREFIX: &str = "snap:release-status:";
const STATUS_SNAPSHOT_KIND: &str = "release_status_snapshot";
const STATUS_SNAPSHOT_FORMAT: u32 = 1;
/// The record types whose statuses a release's snapshot keeps.
pub(crate) const STATUS_SNAPSHOT_COVERS: [&str; 4] = [
    names::record::CAPABILITY,
    names::record::DECISION,
    names::record::REQUIREMENT,
    names::record::VERIFICATION,
];

/// The id of a release's status snapshot.
pub(crate) fn status_snapshot_id(release_id: &str) -> String {
    format!("{STATUS_SNAPSHOT_PREFIX}{release_id}")
}

/// `release_includes_all`'s arguments (reflow2's `ReleaseIncludesAllReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IncludesAll {
    #[serde(alias = "id", alias = "node_id")]
    pub release_id: String,
    #[serde(default)]
    pub exclude: Vec<String>,
    #[serde(default)]
    pub apply: bool,
}

/// How an item stands in the manifest after the call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Added,
    AlreadyPresent,
    Excluded,
    /// Withdrawn by an accepted decision, and so left out (the owner's word of 2026-12-25; reflow2 ships it).
    Withdrawn,
}

/// One item of the manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub target_type: String,
    pub target_id: String,
    pub as_checksum: Option<String>,
    pub disposition: Disposition,
}

/// The reply: the manifest, its counts, and what became of the status snapshot (reflow2's `DerivedManifest`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Manifest {
    pub release_id: String,
    pub entries: Vec<Entry>,
    pub added: usize,
    pub already_present: usize,
    pub excluded: usize,
    pub without_checksum: Vec<String>,
    /// What an accepted decision has withdrawn and the manifest leaves out for it, in order of id; left out of the
    /// reply when there is none, so that the reply on such a design is reflow2's.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub withdrawn: Vec<String>,
    pub applied: bool,
    pub status_snapshot: SnapshotReport,
}

/// One record's status as a release saw it, and whether an accepted decision had withdrawn it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StatusEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub discontinued: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(b: &bool) -> bool {
    !*b
}

/// Statuses by record type, then by id.
pub(crate) type StatusMap = BTreeMap<String, BTreeMap<String, StatusEntry>>;

/// Whether a snapshot holds every status, or what moved since an earlier release's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoredAs {
    Whole,
    Delta,
}

/// What a release's status snapshot keeps as its `state`, in reflow2's format 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Payload {
    pub kind: String,
    pub format: u32,
    pub release_id: String,
    pub stored_as: StoredAs,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_release: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_snapshot: Option<String>,
    pub covers: Vec<String>,
    #[serde(default)]
    pub set: StatusMap,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub removed: BTreeMap<String, Vec<String>>,
}

impl Payload {
    fn entries(&self) -> usize {
        self.set.values().map(BTreeMap::len).sum::<usize>()
            + self.removed.values().map(Vec::len).sum::<usize>()
    }
}

fn status_count(map: &StatusMap) -> usize {
    map.values().map(BTreeMap::len).sum()
}

/// What became of the status snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Written,
    AlreadyKept,
    DryRun,
    NotTaken,
}

/// The reply's `status_snapshot` (reflow2's `StatusSnapshotReport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SnapshotReport {
    pub snapshot_id: String,
    pub outcome: Outcome,
    pub stored_as: Option<StoredAs>,
    pub base_release: Option<String>,
    pub entries: Option<usize>,
    pub statuses: Option<usize>,
    pub note: String,
}

enum Plan {
    Settled(SnapshotReport),
    Take {
        payload: Payload,
        statuses: usize,
        base_note: Option<String>,
    },
}

enum Kept {
    Statuses {
        snapshot_id: String,
        statuses: StatusMap,
    },
    Unreadable(String),
    Absent,
}

/// Put every artifact and component in release `args.release_id`'s manifest but those excluded, those already there
/// and those an accepted decision has withdrawn, which it names, each artifact with its checksum frozen as shipped; and, on a release's first cut, keep the statuses it saw
/// (reflow2's `release_includes_all`). Nothing is written unless `args.apply`.
pub fn includes_all(batch: &mut dyn Writer, args: IncludesAll) -> Result<Manifest, Refused> {
    let release_id = args.release_id;
    if batch.record(names::record::RELEASE, &release_id)?.is_none() {
        return Err(Refused::Refusal(not_found(
            names::record::RELEASE,
            &release_id,
        )));
    }
    let mut candidates: Vec<Record> = Vec::new();
    for ty in [names::record::ARTIFACT, names::record::COMPONENT] {
        for record in batch.records_of_type(ty)? {
            candidates.push(record?);
        }
    }
    let known: BTreeSet<&str> = candidates.iter().map(|r| r.id.as_str()).collect();
    for id in &args.exclude {
        if !known.contains(id.as_str()) {
            return Err(Refused::Refusal(not_found(
                &format!(
                    "{} or {}",
                    names::record::ARTIFACT,
                    names::record::COMPONENT
                ),
                id,
            )));
        }
    }
    let excluded: BTreeSet<&str> = args.exclude.iter().map(String::as_str).collect();
    let mut existing: BTreeMap<String, Option<String>> = BTreeMap::new();
    for link in batch.links_out(&release_id, Some(names::link::INCLUDES))? {
        let link = link?;
        let frozen = link
            .properties
            .get("as_checksum")
            .and_then(Value::as_str)
            .map(str::to_string);
        existing.insert(link.to, frozen);
    }

    let gone = withdrawn(batch)?;
    let mut entries = Vec::new();
    let mut without_checksum = Vec::new();
    let mut left_out = Vec::new();
    let mut to_write: Vec<(&'static str, String, Option<String>)> = Vec::new();
    for record in &candidates {
        let is_artifact = record.record_type == names::record::ARTIFACT;
        let target_type = if is_artifact {
            names::record::ARTIFACT
        } else {
            names::record::COMPONENT
        };
        let entry = |as_checksum, disposition| Entry {
            target_type: target_type.to_string(),
            target_id: record.id.clone(),
            as_checksum,
            disposition,
        };
        if excluded.contains(record.id.as_str()) {
            entries.push(entry(None, Disposition::Excluded));
            continue;
        }
        if let Some(frozen) = existing.get(&record.id) {
            entries.push(entry(frozen.clone(), Disposition::AlreadyPresent));
            continue;
        }
        // What shipped before it was withdrawn stays above: a release's record is not rewritten.
        if gone.contains(&record.id) {
            entries.push(entry(None, Disposition::Withdrawn));
            left_out.push(record.id.clone());
            continue;
        }
        let checksum = if is_artifact {
            record
                .properties
                .get("checksum")
                .and_then(Value::as_str)
                .map(str::to_string)
        } else {
            None
        };
        if is_artifact && checksum.is_none() {
            without_checksum.push(record.id.clone());
        }
        entries.push(entry(checksum.clone(), Disposition::Added));
        to_write.push((target_type, record.id.clone(), checksum));
    }
    entries.sort_by(|a, b| a.target_id.cmp(&b.target_id));
    without_checksum.sort();
    left_out.sort();

    let plan = plan_status_snapshot(batch, &release_id, existing.is_empty(), &gone)?;
    if args.apply {
        for (target_type, target_id, checksum) in &to_write {
            if batch
                .link(names::link::INCLUDES, &release_id, target_id)?
                .is_some()
            {
                continue;
            }
            let mut props = Properties::new();
            if let Some(c) = checksum {
                props.insert("as_checksum".into(), Value::String(c.clone()));
            }
            batch.put_link(
                names::link::INCLUDES,
                names::record::RELEASE,
                &release_id,
                target_type,
                target_id,
                props,
            )?;
        }
    }
    let status_snapshot = settle_status_snapshot(batch, &release_id, plan, args.apply)?;
    let count = |d: Disposition| entries.iter().filter(|e| e.disposition == d).count();
    Ok(Manifest {
        added: to_write.len(),
        already_present: count(Disposition::AlreadyPresent),
        excluded: count(Disposition::Excluded),
        release_id,
        entries,
        without_checksum,
        withdrawn: left_out,
        applied: args.apply,
        status_snapshot,
    })
}

/// The ids an accepted decision has withdrawn (reflow2's `discontinued_ids`), read from every withdrawing link.
fn withdrawn(batch: &dyn Writer) -> Result<BTreeSet<String>, Refused> {
    let mut out = BTreeSet::new();
    for link in batch.links_of_type(names::link::OBSOLETES)? {
        let link = link?;
        if let Some(decision) = batch.record(names::record::DECISION, &link.from)?
            && decision.properties.get("status").and_then(Value::as_str) == Some("accepted")
        {
            out.insert(link.to);
        }
    }
    Ok(out)
}

/// The status of every capability, decision, requirement and check, each marked when withdrawn (reflow2's
/// `current_statuses`).
fn current_statuses(batch: &dyn Writer, gone: &BTreeSet<String>) -> Result<StatusMap, Refused> {
    let mut out = StatusMap::new();
    for ty in STATUS_SNAPSHOT_COVERS {
        let mut by_id = BTreeMap::new();
        for record in batch.records_of_type(ty)? {
            let record = record?;
            let status = record
                .properties
                .get("status")
                .and_then(Value::as_str)
                .map(str::to_string);
            let discontinued = gone.contains(&record.id);
            by_id.insert(
                record.id,
                StatusEntry {
                    status,
                    discontinued,
                },
            );
        }
        out.insert(ty.to_string(), by_id);
    }
    Ok(out)
}

fn parse_payload(snapshot: &Record) -> Result<Payload, String> {
    let Some(state) = snapshot.properties.get("state").and_then(Value::as_str) else {
        return Err(format!(
            "status snapshot '{}' has no `state` to read",
            snapshot.id
        ));
    };
    let payload: Payload = serde_json::from_str(state)
        .map_err(|e| format!("status snapshot '{}' does not parse: {e}", snapshot.id))?;
    if payload.kind != STATUS_SNAPSHOT_KIND {
        return Err(format!(
            "snapshot '{}' is of kind '{}', not a release's status snapshot",
            snapshot.id, payload.kind
        ));
    }
    if payload.format != STATUS_SNAPSHOT_FORMAT {
        return Err(format!(
            "status snapshot '{}' is format {}, and this flo2-core reads format {}",
            snapshot.id, payload.format, STATUS_SNAPSHOT_FORMAT
        ));
    }
    Ok(payload)
}

fn apply_payload(state: &mut StatusMap, payload: &Payload) {
    if payload.stored_as == StoredAs::Whole {
        state.clone_from(&payload.set);
    } else {
        for (ty, entries) in &payload.set {
            let at = state.entry(ty.clone()).or_default();
            for (id, entry) in entries {
                at.insert(id.clone(), entry.clone());
            }
        }
        for (ty, ids) in &payload.removed {
            if let Some(at) = state.get_mut(ty) {
                for id in ids {
                    at.remove(id);
                }
            }
        }
    }
    for ty in &payload.covers {
        state.entry(ty.clone()).or_default();
    }
}

/// The statuses release `release_id` keeps, its chain of deltas followed back to a whole snapshot.
fn kept_statuses(batch: &dyn Writer, release_id: &str) -> Result<Kept, Refused> {
    let first = status_snapshot_id(release_id);
    let Some(node) = batch.record(names::record::SNAPSHOT, &first)? else {
        return Ok(Kept::Absent);
    };
    let mut chain: Vec<Payload> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut at = Some(node);
    while let Some(snapshot) = at.take() {
        if !seen.insert(snapshot.id.clone()) {
            return Ok(Kept::Unreadable(format!(
                "reading back '{first}' reaches '{}' twice, so its chain of deltas is a cycle",
                snapshot.id
            )));
        }
        let payload = match parse_payload(&snapshot) {
            Ok(p) => p,
            Err(why) => return Ok(Kept::Unreadable(why)),
        };
        if payload.stored_as == StoredAs::Delta {
            let Some(base_id) = payload.base_snapshot.clone() else {
                return Ok(Kept::Unreadable(format!(
                    "status snapshot '{}' is a delta that names no base",
                    snapshot.id
                )));
            };
            let Some(base) = batch.record(names::record::SNAPSHOT, &base_id)? else {
                return Ok(Kept::Unreadable(format!(
                    "status snapshot '{}' is a delta from '{base_id}', which is no longer in the design",
                    snapshot.id
                )));
            };
            at = Some(base);
        }
        chain.push(payload);
    }
    let mut statuses = StatusMap::new();
    for payload in chain.iter().rev() {
        apply_payload(&mut statuses, payload);
    }
    Ok(Kept::Statuses {
        snapshot_id: first,
        statuses,
    })
}

/// The sequence of the first epoch a release is pinned to.
fn release_epoch_sequence(batch: &dyn Writer, release_id: &str) -> Result<Option<i64>, Refused> {
    for link in batch.links_out(release_id, Some(names::link::AT_EPOCH))? {
        let link = link?;
        if let Some(epoch) = batch.record(names::record::DESIGN_EPOCH, &link.to)? {
            return Ok(epoch.properties.get("sequence").and_then(Value::as_i64));
        }
    }
    Ok(None)
}

/// Every other release that keeps a status snapshot and is pinned to an epoch with a sequence, by sequence.
fn releases_keeping_a_snapshot(
    batch: &dyn Writer,
    except: &str,
) -> Result<Vec<(i64, String)>, Refused> {
    let ids: Vec<String> = batch
        .records_of_type(names::record::RELEASE)?
        .map(|r| r.map(|r| r.id))
        .collect::<Result<_, _>>()?;
    let mut out = Vec::new();
    for id in ids {
        if id == except
            || batch
                .record(names::record::SNAPSHOT, &status_snapshot_id(&id))?
                .is_none()
        {
            continue;
        }
        if let Some(seq) = release_epoch_sequence(batch, &id)? {
            out.push((seq, id));
        }
    }
    out.sort();
    Ok(out)
}

fn covers() -> Vec<String> {
    STATUS_SNAPSHOT_COVERS
        .iter()
        .map(|t| (*t).to_string())
        .collect()
}

fn delta(
    release_id: &str,
    base_release: &str,
    base_snapshot: &str,
    base: &StatusMap,
    now: &StatusMap,
) -> Payload {
    let mut set = StatusMap::new();
    for (ty, entries) in now {
        for (id, entry) in entries {
            if base.get(ty).and_then(|m| m.get(id)) != Some(entry) {
                set.entry(ty.clone())
                    .or_default()
                    .insert(id.clone(), entry.clone());
            }
        }
    }
    let mut removed: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (ty, entries) in base {
        for id in entries.keys() {
            if !now.get(ty).is_some_and(|m| m.contains_key(id)) {
                removed.entry(ty.clone()).or_default().push(id.clone());
            }
        }
    }
    Payload {
        kind: STATUS_SNAPSHOT_KIND.to_string(),
        format: STATUS_SNAPSHOT_FORMAT,
        release_id: release_id.to_string(),
        stored_as: StoredAs::Delta,
        base_release: Some(base_release.to_string()),
        base_snapshot: Some(base_snapshot.to_string()),
        covers: covers(),
        set,
        removed,
    }
}

fn whole(release_id: &str, now: &StatusMap) -> Payload {
    Payload {
        kind: STATUS_SNAPSHOT_KIND.to_string(),
        format: STATUS_SNAPSHOT_FORMAT,
        release_id: release_id.to_string(),
        stored_as: StoredAs::Whole,
        base_release: None,
        base_snapshot: None,
        covers: covers(),
        set: now.clone(),
        removed: BTreeMap::new(),
    }
}

/// What the call does about the status snapshot, worked out before anything is written (reflow2's
/// `plan_status_snapshot`).
fn plan_status_snapshot(
    batch: &dyn Writer,
    release_id: &str,
    manifest_was_empty: bool,
    gone: &BTreeSet<String>,
) -> Result<Plan, Refused> {
    let snapshot_id = status_snapshot_id(release_id);
    let settled = |outcome, note: String| SnapshotReport {
        snapshot_id: snapshot_id.clone(),
        outcome,
        stored_as: None,
        base_release: None,
        entries: None,
        statuses: None,
        note,
    };
    if let Some(existing) = batch.record(names::record::SNAPSHOT, &snapshot_id)? {
        let parsed = parse_payload(&existing);
        let read_back = kept_statuses(batch, release_id)?;
        let mut report = settled(Outcome::AlreadyKept, String::new());
        if let Ok(p) = &parsed {
            report.stored_as = Some(p.stored_as);
            report.base_release.clone_from(&p.base_release);
            report.entries = Some(p.entries());
        }
        let mut note = format!(
            "This release already keeps its status snapshot '{snapshot_id}'{}, and it is left exactly as it was: \
             what a release saw must not move, as its manifest's frozen checksums do not.",
            report
                .entries
                .map(|n| format!(" ({n} entries)"))
                .unwrap_or_default()
        );
        match read_back {
            Kept::Statuses { statuses, .. } => report.statuses = Some(status_count(&statuses)),
            Kept::Unreadable(why) => note.push_str(&format!(" It cannot be read back: {why}.")),
            Kept::Absent => {}
        }
        report.note = note;
        return Ok(Plan::Settled(report));
    }
    if !manifest_was_empty {
        return Ok(Plan::Settled(settled(
            Outcome::NotTaken,
            "No status snapshot was taken: this release's manifest was frozen before this call, so its cut is \
             past, and a snapshot taken now would record today's statuses as the ones it saw."
                .to_string(),
        )));
    }
    let own_sequence = release_epoch_sequence(batch, release_id)?;
    let kept = releases_keeping_a_snapshot(batch, release_id)?;
    if let Some(own) = own_sequence
        && let Some((seq, later)) = kept.iter().rev().find(|(s, _)| *s > own)
    {
        return Ok(Plan::Settled(settled(
            Outcome::NotTaken,
            format!(
                "No status snapshot was taken: a later release, '{later}' (epoch sequence {seq}, after this \
                 release's {own}), already keeps one, so a snapshot taken now would record today's statuses as \
                 what this earlier release saw."
            ),
        )));
    }
    let base = kept
        .iter()
        .rev()
        .find(|(s, _)| own_sequence.is_none_or(|own| *s < own));
    let now = current_statuses(batch, gone)?;
    let statuses = status_count(&now);
    let mut base_note = None;
    let payload = match base {
        None => whole(release_id, &now),
        Some((seq, base_release)) => match kept_statuses(batch, base_release)? {
            Kept::Statuses {
                snapshot_id: base_snapshot,
                statuses: base_state,
            } => {
                if own_sequence.is_none() {
                    base_note = Some(format!(
                        " This release is not pinned to an epoch yet (the cut pins it next), so it is taken as \
                         the newest: its base is '{base_release}', the release with the highest epoch sequence \
                         ({seq}) that keeps one."
                    ));
                }
                delta(release_id, base_release, &base_snapshot, &base_state, &now)
            }
            Kept::Unreadable(why) => {
                base_note = Some(format!(
                    " Stored whole rather than as a delta from '{base_release}', because its snapshot cannot be \
                     read back: {why}."
                ));
                whole(release_id, &now)
            }
            Kept::Absent => whole(release_id, &now),
        },
    };
    Ok(Plan::Take {
        payload,
        statuses,
        base_note,
    })
}

/// Write the planned snapshot when `apply`, and say what became of it (reflow2's `settle_status_snapshot`).
fn settle_status_snapshot(
    batch: &mut dyn Writer,
    release_id: &str,
    plan: Plan,
    apply: bool,
) -> Result<SnapshotReport, Refused> {
    let snapshot_id = status_snapshot_id(release_id);
    let (payload, statuses, base_note) = match plan {
        Plan::Settled(report) => return Ok(report),
        Plan::Take {
            payload,
            statuses,
            base_note,
        } => (payload, statuses, base_note),
    };
    let entries = payload.entries();
    let how_stored = match (&payload.stored_as, &payload.base_release) {
        (StoredAs::Delta, Some(base)) => format!(
            "stored as a delta from the snapshot of '{base}', holding {entries} entr{}",
            if entries == 1 { "y" } else { "ies" }
        ),
        _ => format!("stored whole as {entries} entries"),
    };
    let mut report = SnapshotReport {
        snapshot_id: snapshot_id.clone(),
        outcome: Outcome::DryRun,
        stored_as: Some(payload.stored_as),
        base_release: payload.base_release.clone(),
        entries: Some(entries),
        statuses: Some(statuses),
        note: String::new(),
    };
    let base_note = base_note.unwrap_or_default();
    if !apply {
        report.note = format!(
            "Dry run, nothing written. With apply: true this release keeps its status snapshot '{snapshot_id}': \
             {statuses} statuses of requirements, capabilities, decisions and checks, {how_stored}.{base_note}"
        );
        return Ok(report);
    }
    let state = serde_json::to_string(&payload).map_err(|e| {
        Refused::Failure(format!("Serialization error: status snapshot payload: {e}"))
    })?;
    let props = Properties::from_iter([
        (
            "target_id".to_string(),
            Value::String(release_id.to_string()),
        ),
        (
            "target_type".to_string(),
            Value::String(names::record::RELEASE.into()),
        ),
        ("state".to_string(), Value::String(state)),
    ]);
    batch.put_record(
        names::record::SNAPSHOT,
        &snapshot_id,
        props,
        graph::Expect::New,
    )?;
    report.outcome = Outcome::Written;
    report.note = format!(
        "Kept this release's status snapshot '{snapshot_id}': {statuses} statuses of requirements, capabilities, \
         decisions and checks, each marked when an accepted decision has withdrawn it, {how_stored}. It is never \
         rewritten.{base_note}"
    );
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{AddRelease, add_release};
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;
    use graph::stand_in::StandInBatch;

    fn release(b: &mut StandInBatch, id: &str) {
        add_release(
            b,
            AddRelease {
                id: id.into(),
                name: Some(id.into()),
                ..Default::default()
            },
            &[],
        )
        .unwrap();
    }

    #[test]
    fn a_dry_run_writes_nothing_and_an_apply_freezes_each_checksum_and_keeps_the_statuses() {
        let (d, _s) = design();
        put(
            &d,
            "Artifact",
            "art:a",
            &[("name", "a.rs"), ("checksum", "sha256:aa")],
        );
        put(&d, "Artifact", "art:b", &[("name", "b.rs")]);
        put(
            &d,
            "Component",
            "comp:c",
            &[("name", "C"), ("purpose", "It holds.")],
        );
        put(
            &d,
            "Requirement",
            "req:r",
            &[("name", "R"), ("statement", "It holds.")],
        );
        let mut b = batch(&d);
        release(&mut b, "rel:1");
        let dry = includes_all(
            &mut b,
            IncludesAll {
                release_id: "rel:1".into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            (dry.added, dry.without_checksum.clone()),
            (3, vec!["art:b".to_string()])
        );
        assert_eq!(dry.status_snapshot.outcome, Outcome::DryRun);
        assert!(
            b.links_out("rel:1", Some(names::link::INCLUDES))
                .unwrap()
                .next()
                .is_none()
        );

        let applied = includes_all(
            &mut b,
            IncludesAll {
                release_id: "rel:1".into(),
                exclude: vec!["comp:c".into()],
                apply: true,
            },
        )
        .unwrap();
        assert_eq!((applied.added, applied.excluded), (2, 1));
        assert_eq!(applied.status_snapshot.outcome, Outcome::Written);
        assert_eq!(applied.status_snapshot.statuses, Some(1));
        let frozen = b
            .link(names::link::INCLUDES, "rel:1", "art:a")
            .unwrap()
            .unwrap();
        assert_eq!(
            frozen.properties["as_checksum"],
            Value::String("sha256:aa".into())
        );
        assert!(
            b.link("HAS_SNAPSHOT", "rel:1", "snap:release-status:rel:1")
                .unwrap()
                .is_some(),
            "the snapshot's paired link is drawn"
        );

        let again = includes_all(
            &mut b,
            IncludesAll {
                release_id: "rel:1".into(),
                apply: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!((again.added, again.already_present), (1, 2));
        assert_eq!(again.status_snapshot.outcome, Outcome::AlreadyKept);
    }

    /// What was withdrawn is left out and named, whether it holds a checksum or not; what shipped before it was
    /// withdrawn stays in the manifest; what the call excludes reads as excluded; and once the withdrawal is taken
    /// back it ships.
    #[test]
    fn what_was_withdrawn_is_left_out_and_named() {
        let (d, _s) = design();
        for id in ["art:a", "art:b", "art:gone", "art:not-asked"] {
            put(&d, "Artifact", id, &[("name", id)]);
        }
        put(
            &d,
            "Component",
            "comp:gone",
            &[("name", "C"), ("purpose", "It held.")],
        );
        let mut b = batch(&d);
        release(&mut b, "rel:1");
        b.put_link(
            names::link::INCLUDES,
            "Release",
            "rel:1",
            "Artifact",
            "art:a",
            Properties::new(),
        )
        .unwrap();
        b.commit().unwrap();
        for (by, of, id) in [
            ("dec:a", "Artifact", "art:a"),
            ("dec:gone", "Artifact", "art:gone"),
            ("dec:not-asked", "Artifact", "art:not-asked"),
            ("dec:comp", "Component", "comp:gone"),
        ] {
            crate::testing::withdraw(&d, by, of, id);
        }
        let ask = |apply| IncludesAll {
            release_id: "rel:1".into(),
            exclude: vec!["art:not-asked".into()],
            apply,
        };
        let mut b = batch(&d);
        let applied = includes_all(&mut b, ask(true)).unwrap();
        assert_eq!(applied.withdrawn, ["art:gone", "comp:gone"]);
        assert_eq!(applied.without_checksum, ["art:b"]);
        assert_eq!(
            (applied.added, applied.already_present, applied.excluded),
            (1, 1, 1)
        );
        let entry = applied
            .entries
            .iter()
            .find(|e| e.target_id == "art:gone")
            .unwrap();
        assert_eq!(entry.disposition, Disposition::Withdrawn);
        for (id, ships) in [("art:a", true), ("art:b", true), ("art:gone", false)] {
            let link = b.link(names::link::INCLUDES, "rel:1", id).unwrap();
            assert_eq!(link.is_some(), ships, "{id}");
        }
        b.commit().unwrap();

        let mut b = batch(&d);
        for by in ["dec:gone", "dec:comp"] {
            let mut held = b.record("Decision", by).unwrap().unwrap().properties;
            held.insert("status".into(), Value::String("superseded".into()));
            b.put_record("Decision", by, held, graph::Expect::Existing)
                .unwrap();
        }
        let again = includes_all(&mut b, ask(true)).unwrap();
        assert_eq!((again.added, again.withdrawn.len()), (2, 0));
        let said = serde_json::to_value(&again).unwrap();
        assert!(
            said.get("withdrawn").is_none(),
            "left out when nothing was left out: {said}"
        );
        b.discard();
    }

    #[test]
    fn an_unknown_release_or_excluded_item_is_refused_in_reflow2s_words() {
        let (d, _s) = design();
        let mut b = batch(&d);
        assert!(
            refusal(includes_all(
                &mut b,
                IncludesAll {
                    release_id: "rel:none".into(),
                    ..Default::default()
                }
            ))
            .starts_with("Node not found: Release rel:none.")
        );
        release(&mut b, "rel:1");
        assert!(
            refusal(includes_all(
                &mut b,
                IncludesAll {
                    release_id: "rel:1".into(),
                    exclude: vec!["art:none".into()],
                    apply: true,
                }
            ))
            .starts_with("Node not found: Artifact or Component art:none.")
        );
    }

    #[test]
    fn a_second_release_keeps_a_delta_from_the_first() {
        let (d, _s) = design();
        put(
            &d,
            "Requirement",
            "req:r",
            &[("name", "R"), ("statement", "It holds.")],
        );
        put(
            &d,
            "Capability",
            "cap:c",
            &[("name", "C"), ("description", "It does.")],
        );
        let mut b = batch(&d);
        for (rel, epoch, seq) in [("rel:1", "epoch:1", 10), ("rel:2", "epoch:2", 20)] {
            release(&mut b, rel);
            b.put_record(
                names::record::DESIGN_EPOCH,
                epoch,
                Properties::from_iter([
                    ("name".to_string(), Value::String(epoch.into())),
                    ("sequence".to_string(), Value::Int(seq)),
                ]),
                graph::Expect::New,
            )
            .unwrap();
            b.put_link(
                "AT_EPOCH",
                names::record::RELEASE,
                rel,
                names::record::DESIGN_EPOCH,
                epoch,
                Properties::new(),
            )
            .unwrap();
        }
        includes_all(
            &mut b,
            IncludesAll {
                release_id: "rel:1".into(),
                apply: true,
                ..Default::default()
            },
        )
        .unwrap();
        b.change_record(
            "Capability",
            "cap:c",
            Properties::from_iter([("status".to_string(), Value::String("realized".into()))]),
            &[],
        )
        .unwrap();
        let second = includes_all(
            &mut b,
            IncludesAll {
                release_id: "rel:2".into(),
                apply: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(second.status_snapshot.stored_as, Some(StoredAs::Delta));
        assert_eq!(second.status_snapshot.entries, Some(1));
        assert_eq!(
            second.status_snapshot.base_release.as_deref(),
            Some("rel:1")
        );
        let Kept::Statuses { statuses, .. } = kept_statuses(&b, "rel:2").unwrap() else {
            panic!("rel:2 keeps its statuses")
        };
        assert_eq!(
            statuses["Capability"]["cap:c"].status.as_deref(),
            Some("realized")
        );
        assert!(statuses["Requirement"].contains_key("req:r"));
    }
}
