//! The change event and snapshot unit (detailed design 6, section 2): the work of `add_change_event` and
//! `snapshot_before_change`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/temporal_tools.rs` (`snapshot_before_change`,
//! `add_change_event`, `change_event_with_files`, `change_event_steps`, `parse_repair`, `parse_commits`),
//! `service.rs` (`RecordChangeReq`, `AddChangeEventReq`, `reject_reserved_change_type`, `parse_enum`) and reflow2-core
//! `temporal.rs` (`ChangeType`, `ChangeAction`, `ChangeSubject`, `RationaleBasis`, `Repair`, `record_change`,
//! `snapshot_node`, `add_change_event_record`, `pin_at_epoch`, `changed`, `epoch_is_planned`,
//! `epoch_not_happened`). reflow2's order of steps is kept. One difference, on the owner's word of 2026-12-08: a
//! `CHANGED` link drawn again keeps the properties an acceptance put on it, and only its `action` is set, where
//! reflow2 replaced the whole link. Another, on the owner's word of 2026-12-23: `snapshot_before_change` takes the
//! change's reason, `rationale`, as `add_change_event` does; reflow2's cannot be told one.

use graph::{Expect, Properties, Record, Value, Writer};
use schema::names;
use serde::Deserialize;

use crate::Refused;
use crate::common::fields::not_found;
use crate::common::keep_prior::snapshot_state;
use crate::common::resolve::{Unresolved, resolve};
use crate::epoch::parse_enum;
use crate::root_cause::{RootCause, corrected_and_not_looked_for};

/// Why a change happened (reflow2's `ChangeType`, in its order).
pub(crate) const CHANGE_TYPES: &[&str] = &[
    "requirement_creep",
    "new_feature",
    "test_failure_fix",
    "defect_fix",
    "performance_optimization",
    "refactor",
    "documentation",
    "scope_change",
    "constraint_change",
    "environment_change",
    "deprecation",
    "resync",
    "baseline_established",
    "decision_settled",
];

/// What a change did to a record (reflow2's `ChangeAction`).
pub(crate) const CHANGE_ACTIONS: &[&str] = &["added", "modified", "removed"];

/// Which axis a change is on (reflow2's `ChangeSubject`).
pub(crate) const CHANGE_SUBJECTS: &[&str] = &["system", "record"];

/// How a rationale came to be written (reflow2's `RationaleBasis`).
pub(crate) const RATIONALE_BASES: &[&str] = &["contemporaneous", "recalled", "unknown"];

/// The change type only `set_artifact_checksums` writes.
pub(crate) const BASELINE_ESTABLISHED: &str = "baseline_established";

pub(crate) fn unresolved(u: Unresolved) -> Refused {
    match u {
        Unresolved::Refusal(words) => Refused::Refusal(words),
        Unresolved::Failure(words) => Refused::Failure(words),
    }
}

/// reflow2's refusal of the change type `set_artifact_checksums` alone writes (`reject_reserved_change_type`).
pub(crate) fn reject_reserved_change_type(change_type: &str) -> Result<(), String> {
    if change_type != BASELINE_ESTABLISHED {
        return Ok(());
    }
    Err(
        "`baseline_established` is not a change and cannot be recorded as one. It is written only by \
         set_artifact_checksums with disposition=baseline_established, where it means an artifact registered \
         without a checksum is getting its first one. To record an ordinary change, name what actually moved"
            .to_string(),
    )
}

/// Whether a fix reached its cause, and what a workaround stands in for (reflow2's `Repair`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Repair {
    CorrectedCause,
    ContainedSymptom(String),
}

impl Repair {
    fn as_str(&self) -> &'static str {
        match self {
            Repair::CorrectedCause => "corrected_cause",
            Repair::ContainedSymptom(_) => "contained_symptom",
        }
    }
}

/// Read `repair` and `stands_in_for` together (reflow2's `parse_repair`).
pub(crate) fn parse_repair(
    repair: Option<&str>,
    stands_in_for: Option<String>,
) -> Result<Option<Repair>, String> {
    match (repair, stands_in_for) {
        (None, None) => Ok(None),
        (Some("contained_symptom"), Some(s)) => Ok(Some(Repair::ContainedSymptom(s))),
        (Some("contained_symptom"), None) => Err(
            "`repair: contained_symptom` needs `stands_in_for`: what would the proper fix be? A patch nobody wrote \
             down is indistinguishable from a design decision six weeks later, which is the cost this field exists \
             to make visible. Say it in a sentence — or pass `corrected_cause` if this fix did reach the cause."
                .to_string(),
        ),
        (None | Some("corrected_cause"), Some(_)) => Err(
            "`stands_in_for` only means something with `repair: contained_symptom` — it names the fix a WORKAROUND \
             is standing in for. A repair that corrected its cause stands in for nothing, and one that said \
             nothing has not claimed to be either."
                .to_string(),
        ),
        (Some("corrected_cause"), None) => Ok(Some(Repair::CorrectedCause)),
        (Some(other), _) => Err(format!(
            "unknown repair '{other}'. Legal values: corrected_cause, contained_symptom. Omitting it is also a \
             true answer and means nobody said."
        )),
    }
}

/// How long a commit id may be: from the shortest abbreviation git prints to a full id, which has 40 characters in a
/// SHA-1 repository and 64 in a SHA-256 one. reflow2 takes no more than 40, so there a full id of the second kind is
/// refused (the owner's word of 2026-12-26; interface 10, section 8).
const COMMIT_ID_LENGTH: std::ops::RangeInclusive<usize> = 7..=64;

/// The commit ids a change names, split on commas or space and joined by commas (reflow2's `parse_commits`).
pub(crate) fn parse_commits(raw: &str) -> Result<String, String> {
    let ids: Vec<&str> = raw
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .collect();
    if ids.is_empty() {
        return Err(
            "`commits` is empty. Pass one or more commit ids (hex, at least 7 characters), comma-separated — or \
             leave the field out."
                .to_string(),
        );
    }
    for id in &ids {
        if !COMMIT_ID_LENGTH.contains(&id.len()) || !id.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!(
                "`commits` holds {id:?}, which is not a commit id: expected hex, 7 to 64 characters (`git log \
                 --format=%h` prints one). A branch name, tag or pull request number belongs in `summary`. Nothing \
                 was written."
            ));
        }
    }
    Ok(ids.join(","))
}

/// History cannot be recorded into an epoch that has not happened (reflow2's `record_change`, its two checks of
/// `epoch_not_happened` and `epoch_is_planned`). An epoch that is not there passes here; its link refuses it.
/// reflow2's refusal of a planned epoch names `set_epoch_status`, which flo2-core does not keep; it names
/// `add_epoch`, which moves an epoch's status here (interface 10, rule 7).
pub(crate) fn epoch_has_happened(batch: &dyn Writer, epoch_id: &str) -> Result<(), Refused> {
    let status = batch
        .record(names::record::DESIGN_EPOCH, epoch_id)?
        .and_then(|e| {
            e.properties
                .get("status")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    let refuse = |message: String| {
        Err(Refused::Refusal(format!(
            "Validation error on DesignEpoch.status: {message}"
        )))
    };
    match status.as_deref() {
        None | Some("arrived") => Ok(()),
        Some("planned") => refuse(format!(
            "epoch '{epoch_id}' is PLANNED — it has not happened, so history cannot be recorded into it. Record \
             this change in an epoch that has arrived, or mark this one `arrived` first with add_epoch (`status: \
             arrived`) if it now has."
        )),
        Some(closed) => refuse(format!(
            "epoch '{epoch_id}' was closed as `{closed}` without arriving — it never happened, so history cannot \
             be recorded into it. Record this change in an epoch that has arrived."
        )),
    }
}

/// Draw `CHANGED` from a change event to the record it changed with `action`. A link already there keeps every
/// other property, such as an acceptance's (owner's word of 2026-12-08); reflow2 replaced it whole.
pub fn changed(
    batch: &mut dyn Writer,
    change_event_id: &str,
    target_type: &str,
    target_id: &str,
    action: &str,
) -> Result<(), Refused> {
    let mut props = batch
        .link(names::link::CHANGED, change_event_id, target_id)?
        .map(|l| l.properties)
        .unwrap_or_default();
    props.insert("action".into(), Value::String(action.to_string()));
    batch.put_link(
        names::link::CHANGED,
        names::record::CHANGE_EVENT,
        change_event_id,
        target_type,
        target_id,
        props,
    )?;
    Ok(())
}

/// A change of scope as it is recorded: what it is called, what changed, why, and the day it was decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScopeChange<'a> {
    pub name: &'a str,
    pub summary: &'a str,
    pub rationale: &'a str,
    pub detected_at: Option<&'a str>,
}

/// Record a change of scope as a change event of its own, under `id`, or under `id` with the first free number from 2 when
/// it is taken: a recorded change is history and is never written over. Answers the id it was given.
pub fn record_scope_change(
    batch: &mut dyn Writer,
    id: &str,
    change: ScopeChange<'_>,
) -> Result<String, Refused> {
    let (mut free, mut n) = (id.to_string(), 2);
    while batch.record(names::record::CHANGE_EVENT, &free)?.is_some() {
        free = format!("{id}-{n}");
        n += 1;
    }
    let mut props = Properties::new();
    for (property, value) in [
        ("name", Some(change.name)),
        ("change_type", Some("scope_change")),
        ("summary", Some(change.summary)),
        ("rationale", Some(change.rationale)),
        ("detected_at", change.detected_at),
    ] {
        if let Some(value) = value {
            props.insert(property.into(), Value::String(value.to_string()));
        }
    }
    batch.put_record(names::record::CHANGE_EVENT, &free, props, Expect::New)?;
    Ok(free)
}

/// Pin a record to an epoch (reflow2's `pin_at_epoch`).
pub fn pin_at_epoch(
    batch: &mut dyn Writer,
    record_type: &str,
    id: &str,
    epoch_id: &str,
) -> Result<(), Refused> {
    batch.put_link(
        names::link::AT_EPOCH,
        record_type,
        id,
        names::record::DESIGN_EPOCH,
        epoch_id,
        Properties::new(),
    )?;
    Ok(())
}

/// `snapshot_before_change`'s arguments (reflow2's `RecordChangeReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotBeforeChange {
    pub epoch_id: String,
    pub change_event_id: String,
    pub name: String,
    #[serde(default)]
    pub target_type: Option<String>,
    pub target_id: String,
    pub change_type: String,
    #[serde(default)]
    pub subject: Option<String>,
    pub action: String,
    #[serde(default)]
    pub repair: Option<String>,
    #[serde(default)]
    pub stands_in_for: Option<String>,
    /// Why the change is made, in the caller's words. flo2-core's own argument (interface 10, section 11): left out,
    /// nothing is written for it, and a change already recorded keeps the reason it holds.
    #[serde(default)]
    pub rationale: Option<String>,
}

/// What `snapshot_before_change` wrote: the snapshot of the record as it stood, none for a record being added, and
/// the change event.
#[derive(Debug, Clone, PartialEq)]
pub struct Recorded {
    pub prior_snapshot: Option<Record>,
    pub current: Record,
    /// The name swallowed the reason, which did not arrive, as `add_change_event` says it.
    pub absorbed_markup: Option<crate::common::prose::AbsorbedMarkup>,
}

/// Record a change to a record in an epoch, taking a snapshot of the record as it stands first unless it is being
/// added (reflow2's `snapshot_before_change` and `record_change`).
pub fn snapshot_before_change(
    batch: &mut dyn Writer,
    args: SnapshotBeforeChange,
) -> Result<Recorded, Refused> {
    parse_enum(&args.change_type, "change type", CHANGE_TYPES).map_err(Refused::Refusal)?;
    reject_reserved_change_type(&args.change_type).map_err(Refused::Refusal)?;
    parse_enum(&args.action, "change action", CHANGE_ACTIONS).map_err(Refused::Refusal)?;
    if let Some(s) = args.subject.as_deref() {
        parse_enum(s, "change subject", CHANGE_SUBJECTS).map_err(Refused::Refusal)?;
    }
    let target_type = resolve(
        &*batch,
        args.target_type.as_deref(),
        &args.target_id,
        "target_type",
    )
    .map_err(unresolved)?;
    let repair =
        parse_repair(args.repair.as_deref(), args.stands_in_for).map_err(Refused::Refusal)?;

    epoch_has_happened(batch, &args.epoch_id)?;
    let prior_snapshot = if args.action == "added" {
        None
    } else {
        let current = batch
            .record(&target_type, &args.target_id)?
            .ok_or_else(|| Refused::Refusal(not_found(&target_type, &args.target_id)))?;
        let id = snapshot_state(
            batch,
            &args.epoch_id,
            &target_type,
            &args.target_id,
            &current.properties,
        )?;
        batch.record(names::record::SNAPSHOT, &id)?
    };

    let absorbed_markup = crate::common::prose::absorbed_markup(&[
        ("name", Some(&args.name)),
        ("rationale", args.rationale.as_deref()),
    ]);
    let mut set = Properties::new();
    set.insert("name".into(), Value::String(args.name));
    set.insert("change_type".into(), Value::String(args.change_type));
    if let Some(s) = args.subject {
        set.insert("subject".into(), Value::String(s));
    }
    if let Some(r) = &repair {
        set.insert("repair".into(), Value::String(r.as_str().into()));
        if let Repair::ContainedSymptom(s) = r {
            set.insert("stands_in_for".into(), Value::String(s.clone()));
        }
    }
    if let Some(why) = args.rationale {
        set.insert("rationale".into(), Value::String(why));
    }
    crate::common::fields::revise_or_create(
        batch,
        names::record::CHANGE_EVENT,
        &args.change_event_id,
        set,
    )?;
    pin_at_epoch(
        batch,
        names::record::CHANGE_EVENT,
        &args.change_event_id,
        &args.epoch_id,
    )?;
    changed(
        batch,
        &args.change_event_id,
        &target_type,
        &args.target_id,
        &args.action,
    )?;
    let current = batch
        .record(names::record::CHANGE_EVENT, &args.change_event_id)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "snapshot_before_change: the ChangeEvent '{}' was written and is not there",
                args.change_event_id
            ))
        })?;
    Ok(Recorded {
        prior_snapshot,
        current,
        absorbed_markup,
    })
}

/// reflow2's refusal of a `description` on a change event (`CHANGE_EVENT_HAS_NO_DESCRIPTION`).
pub(crate) const HAS_NO_DESCRIPTION: &str = "a ChangeEvent has no `description`. The prose goes in `summary` (WHAT changed — \
     indexed and searchable) or `rationale` (WHY, and the lesson). Re-send with one of those instead of `description`.";

/// What is said of a change event with no date (`add_change_event`'s `undated`). reflow2's note names two readings
/// that go quiet; the first is `changelog_view`, which is not kept, so it is left out (interface 10, rule 7; the
/// owner's word of 2026-12-09) and the note names only the verification digest, which `loop_status` keeps.
pub const UNDATED: &str = "This ChangeEvent carries no `detected_at`, so nothing can place it in time. One reading goes \
     quiet as a result: the verification digest orders changes against a check's `last_run_at` to say whether a run \
     predates a repair. It cannot say so about this event — it will simply not mention it. Re-send with \
     `detected_at` (a plain date is enough), or leave it: an undated change is a true record of one nobody dated, and \
     this is a note rather than a refusal.";

/// A record a change touched (reflow2's `AffectedNodeReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Affected {
    #[serde(default)]
    pub node_type: Option<String>,
    pub node_id: String,
    #[serde(default)]
    pub action: Option<String>,
}

/// A finding a change answers (reflow2's `AnswerReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerArg {
    pub finding_id: String,
    #[serde(default)]
    pub finding_type: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// A registered file whose new checksum the change accepts (reflow2's `ChangeFileReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeFile {
    pub artifact_id: String,
    #[serde(default)]
    pub checksum: Option<String>,
}

/// A step of an increment that a change finishes. flo2-core's own (interface 10, section 11).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finishes {
    pub item_id: String,
    /// What an idea became: the requirements and functions that carry it.
    #[serde(default)]
    pub became: Vec<String>,
}

/// `add_change_event`'s arguments (reflow2's `AddChangeEventReq`, read through `Nullable`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddChangeEvent {
    pub id: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub change_type: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub rationale: Option<String>,
    #[serde(default)]
    pub affected: Option<Vec<Affected>>,
    #[serde(default)]
    pub detected_at: Option<String>,
    #[serde(default)]
    pub rationale_basis: Option<String>,
    #[serde(default)]
    pub commits: Option<String>,
    #[serde(default)]
    pub repair: Option<String>,
    #[serde(default)]
    pub stands_in_for: Option<String>,
    #[serde(default)]
    pub answers: Option<Vec<AnswerArg>>,
    #[serde(default)]
    pub checksums: Option<Vec<ChangeFile>>,
    /// The steps the change finishes. flo2-core's own argument (interface 10, section 11).
    #[serde(default)]
    pub finishes: Option<Vec<Finishes>>,
}

/// What `add_change_event` wrote, for its reply.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeAdded {
    pub event: Record,
    pub unset: Vec<String>,
    /// Each record touched, with the action recorded, in the order given.
    pub changed: Vec<(String, String)>,
    /// Each finding answered, with its note, when the call named `answers` (even none).
    pub answers: Option<Vec<(String, Option<String>)>>,
    /// Registered files the change touched whose checksums it did not accept.
    pub touched_files: usize,
    pub drawn: crate::common::drawn::Drawn,
    pub absorbed_markup: Option<crate::common::prose::AbsorbedMarkup>,
    /// The checksums accepted, when the call named files.
    pub checksums: Option<crate::artifact::checksums::Checksums>,
}

/// Record a change, the records it touched, the findings it answers and the files' checksums it accepts (reflow2's
/// `add_change_event`, `change_event_with_files` and `change_event_steps`). `nulled` names the arguments sent as
/// null. The files' checksums are accepted through the artifact unit, as `design_updated` by this change: from the
/// caller only (choice K6), every item tried (choice K8).
pub fn add_change_event(
    batch: &mut dyn Writer,
    mut args: AddChangeEvent,
    nulled: &[String],
) -> Result<ChangeAdded, Refused> {
    use crate::artifact::checksums::{Accept, Checksums, SetChecksums, set_artifact_checksums};
    use crate::common::bulk::rejected_words;
    let nulled: Vec<String> = nulled
        .iter()
        .filter(|k| *k != "checksums")
        .cloned()
        .collect();
    let files = args.checksums.take().unwrap_or_default();
    let mut covered: Vec<String> = Vec::new();
    for f in &files {
        if batch
            .record(names::record::ARTIFACT, &f.artifact_id)?
            .is_none()
        {
            return Err(Refused::Refusal(format!(
                "checksums: no registered Artifact {:?}. Nothing was written: every file a change accepts must \
                 already be registered (add_artifact, or link_artifact), and its checksum is then accepted here.",
                f.artifact_id
            )));
        }
        if covered.contains(&f.artifact_id) {
            return Err(Refused::Refusal(format!(
                "checksums: {:?} is named twice. Nothing was written.",
                f.artifact_id
            )));
        }
        covered.push(f.artifact_id.clone());
    }
    if !files.is_empty() {
        let affected = args.affected.get_or_insert_with(Vec::new);
        for id in &covered {
            match affected.iter().find(|a| &a.node_id == id) {
                Some(a) if a.action.as_deref() == Some("removed") => {
                    return Err(Refused::Refusal(format!(
                        "checksums: {id:?} is in `affected` as `removed`, and a removed file has no content to \
                         accept. Nothing was written."
                    )));
                }
                Some(_) => {}
                None => affected.push(Affected {
                    node_type: Some(names::record::ARTIFACT.into()),
                    node_id: id.clone(),
                    action: None,
                }),
            }
        }
    }
    let change_id = args.id.clone();
    let at = args.detected_at.clone();
    let mut added = change_event_steps(batch, args, &nulled, &covered)?;
    if !files.is_empty() {
        let accepts = files
            .into_iter()
            .map(|f| Accept {
                artifact_id: f.artifact_id,
                checksum: f.checksum,
                disposition: "design_updated".into(),
                design_change_event_id: Some(change_id.clone()),
                at: at.clone(),
                ..Default::default()
            })
            .collect();
        let refused = |why: String| {
            Refused::Refusal(format!(
                "checksums: accepting them against {change_id:?} was refused, so NOTHING WAS WRITTEN, the change \
                 included: {why}"
            ))
        };
        let accepted = match set_artifact_checksums(
            batch,
            SetChecksums {
                check_only: false,
                accepts,
            },
        ) {
            Ok(Checksums::Rejected { failures }) => return Err(refused(rejected_words(&failures))),
            Ok(accepted) => accepted,
            Err(Refused::Refusal(why)) => return Err(refused(why)),
            Err(failure) => return Err(failure),
        };
        added.checksums = Some(accepted);
    }
    Ok(added)
}

/// A step a change finishes, read and found good.
struct FinishedStep {
    item_type: String,
    id: String,
    /// Each open increment it is scheduled for, with the claim's modality.
    due: Vec<(String, String)>,
    /// What it became, as type and id.
    became: Vec<(String, String)>,
}

/// The steps `finishes` names, each scheduled for an open increment, or the refusal of the first that is not good.
fn finished_steps(batch: &dyn Writer, named: &[Finishes]) -> Result<Vec<FinishedStep>, Refused> {
    let mut steps: Vec<FinishedStep> = Vec::with_capacity(named.len());
    for step in named {
        let id = step.item_id.as_str();
        if steps.iter().any(|s| s.id == id) {
            return Err(Refused::Refusal(format!(
                "finishes: {id:?} is named twice. Nothing was written."
            )));
        }
        let item_type = resolve(batch, None, id, "finishes[].item_id").map_err(unresolved)?;
        let due = crate::typed_links::schedule::open_claims(batch, id)?;
        if due.is_empty() {
            return Err(Refused::Refusal(format!(
                "finishes: {id:?} is scheduled for no open increment, so it is no step a change can finish. Nothing \
                 was written. Name what the change changed in `affected`, or schedule the step first (plan_epoch \
                 with `steps`)."
            )));
        }
        if !step.became.is_empty() && item_type != names::record::DECISION {
            return Err(Refused::Refusal(format!(
                "finishes: `became` goes with an idea (a Decision), and {id:?} is a {item_type}, which reads done by \
                 its own evidence. Nothing was written."
            )));
        }
        let mut became = Vec::with_capacity(step.became.len());
        for carrier in &step.became {
            let carrier_type =
                resolve(batch, None, carrier, "finishes[].became").map_err(unresolved)?;
            let one = batch.record(&carrier_type, carrier)?.is_some()
                && matches!(
                    carrier_type.as_str(),
                    names::record::REQUIREMENT | names::record::CAPABILITY
                );
            if !one {
                return Err(Refused::Refusal(format!(
                    "finishes: {carrier:?} is no Requirement and no Capability of this design, and an idea is \
                     carried out by those. Nothing was written."
                )));
            }
            became.push((carrier_type, carrier.clone()));
        }
        steps.push(FinishedStep {
            item_type,
            id: id.to_string(),
            due,
            became,
        });
    }
    Ok(steps)
}

/// Draw what an idea became: an EVOLVES_INTO to each, and each scheduled for the open increments the idea is scheduled
/// for, with its claim. A link that is there is left as it is.
fn carried_by(
    batch: &mut dyn Writer,
    event: &str,
    step: &FinishedStep,
    drawn: &mut crate::common::drawn::Drawn,
) -> Result<(), Refused> {
    for (carrier_type, carrier) in &step.became {
        drawn.classify(&*batch, &step.id, names::link::EVOLVES_INTO, carrier)?;
        if batch
            .link(names::link::EVOLVES_INTO, &step.id, carrier)?
            .is_none()
        {
            let mut said = Properties::new();
            said.insert(
                "evidence".into(),
                Value::String(format!(
                    "The change '{event}' names it as what the idea became."
                )),
            );
            batch.put_link(
                names::link::EVOLVES_INTO,
                &step.item_type,
                &step.id,
                carrier_type,
                carrier,
                said,
            )?;
        }
        for (epoch, modality) in &step.due {
            drawn.classify(&*batch, carrier, names::link::SCHEDULED_FOR, epoch)?;
            if batch
                .link(names::link::SCHEDULED_FOR, carrier, epoch)?
                .is_none()
            {
                crate::typed_links::schedule::schedule_for(
                    batch,
                    crate::typed_links::schedule::ScheduleFor {
                        item_type: Some(carrier_type.clone()),
                        item_id: carrier.clone(),
                        target_type: Some(names::record::DESIGN_EPOCH.to_string()),
                        target_id: epoch.clone(),
                        modality: Some(modality.clone()),
                        recorded_at: None,
                    },
                )?;
            }
        }
    }
    Ok(())
}

fn change_event_steps(
    batch: &mut dyn Writer,
    args: AddChangeEvent,
    nulled: &[String],
    covered: &[String],
) -> Result<ChangeAdded, Refused> {
    use crate::common::fields::{
        refuse_nulled_required, required_text, required_to_create, revise_or_create, unset_nulled,
    };
    if args.description.is_some() {
        return Err(Refused::Refusal(HAS_NO_DESCRIPTION.into()));
    }
    let id = args.id.clone();
    let prior = batch.record(names::record::CHANGE_EVENT, &id)?;
    let required = required_text(
        prior.as_ref(),
        &[
            ("change_type", args.change_type.as_deref()),
            ("name", args.name.as_deref()),
        ],
    );
    refuse_nulled_required(
        names::record::CHANGE_EVENT,
        &["change_type", "name"],
        nulled,
    )
    .map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        let missing: Vec<&str> = required.missing.iter().map(String::as_str).collect();
        return Err(Refused::Refusal(required_to_create(
            names::record::CHANGE_EVENT,
            &id,
            &missing,
        )));
    }
    let change_type = required.get("change_type").to_string();
    let name = required.get("name").to_string();
    parse_enum(&change_type, "change type", CHANGE_TYPES).map_err(Refused::Refusal)?;
    reject_reserved_change_type(&change_type).map_err(Refused::Refusal)?;
    if let Some(s) = args.subject.as_deref() {
        parse_enum(s, "change subject", CHANGE_SUBJECTS).map_err(Refused::Refusal)?;
    }
    if let Some(b) = args.rationale_basis.as_deref() {
        parse_enum(b, "rationale basis", RATIONALE_BASES).map_err(Refused::Refusal)?;
    }
    let commits = args
        .commits
        .as_deref()
        .map(parse_commits)
        .transpose()
        .map_err(Refused::Refusal)?;
    let repair =
        parse_repair(args.repair.as_deref(), args.stands_in_for).map_err(Refused::Refusal)?;

    let affected = args.affected.unwrap_or_default();
    let mut affected_types = Vec::with_capacity(affected.len());
    for a in &affected {
        let a_type = resolve(&*batch, a.node_type.as_deref(), &a.node_id, "node_type")
            .map_err(unresolved)?;
        if let Some(other) = a.action.as_deref().filter(|x| !CHANGE_ACTIONS.contains(x)) {
            return Err(Refused::Refusal(format!(
                "unknown affected action {other:?} for {}: expected added / modified / removed. Nothing was \
                 written.",
                a.node_id
            )));
        }
        if batch.record(&a_type, &a.node_id)?.is_none() {
            return Err(Refused::Refusal(format!(
                "affected node not found: {a_type} {:?}. Nothing was written — every affected entry must already \
                 exist.",
                a.node_id
            )));
        }
        affected_types.push(a_type);
    }
    let finished = match &args.finishes {
        Some(steps) => finished_steps(&*batch, steps)?,
        None => Vec::new(),
    };
    let mut answered: Vec<(String, String, Option<String>)> = Vec::new();
    for a in args.answers.iter().flatten() {
        let f_type = resolve(
            &*batch,
            a.finding_type.as_deref(),
            &a.finding_id,
            "answers[].finding_type",
        )
        .map_err(unresolved)?;
        if f_type != names::record::VERIFICATION && f_type != names::record::TEMPORAL_FACT {
            return Err(Refused::Refusal(format!(
                "answers: {} is a {f_type}; a change answers a FINDING — a Verification whose last run found it, \
                 or a TemporalFact that recorded it. Nothing was written.",
                a.finding_id
            )));
        }
        let Some(found) = batch.record(&f_type, &a.finding_id)? else {
            return Err(Refused::Refusal(format!(
                "answers: finding not found: {f_type} {:?}. Nothing was written — every finding a change answers \
                 must already exist.",
                a.finding_id
            )));
        };
        if repair
            .as_ref()
            .is_some_and(|r| r.as_str() == "corrected_cause")
            && RootCause::of(&found.properties).is_some_and(|answer| !answer.looked_for)
        {
            return Err(Refused::Refusal(corrected_and_not_looked_for(
                &a.finding_id,
            )));
        }
        answered.push((f_type, a.finding_id.clone(), a.note.clone()));
    }

    let mut set = Properties::new();
    let text = |s: &str| Value::String(s.to_string());
    set.insert("name".into(), text(&name));
    set.insert("change_type".into(), text(&change_type));
    for (key, value) in [
        ("subject", args.subject.as_deref()),
        ("summary", args.summary.as_deref()),
        ("rationale", args.rationale.as_deref()),
        ("detected_at", args.detected_at.as_deref()),
    ] {
        if let Some(v) = value {
            set.insert(key.into(), text(v));
        }
    }
    if let Some(r) = &repair {
        set.insert("repair".into(), text(r.as_str()));
        if let Repair::ContainedSymptom(s) = r {
            set.insert("stands_in_for".into(), text(s));
        }
    }
    if let Some(b) = args.rationale_basis.as_deref() {
        set.insert("rationale_basis".into(), text(b));
    }
    if let Some(c) = commits.as_deref() {
        set.insert("commits".into(), text(c));
    }
    let schema = schema::the_schema();
    for (field, v) in &set {
        if let Some(refusal) = schema.check_value(names::record::CHANGE_EVENT, field, v) {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }
    revise_or_create(batch, names::record::CHANGE_EVENT, &id, set)?;

    let mut drawn = crate::common::drawn::Drawn::default();
    let mut changed_out = Vec::new();
    let mut touched_files = 0;
    for (a, a_type) in affected.iter().zip(&affected_types) {
        let action = a.action.as_deref().unwrap_or("modified");
        drawn.classify(&*batch, &id, names::link::CHANGED, &a.node_id)?;
        changed(batch, &id, a_type, &a.node_id, action)?;
        changed_out.push((a.node_id.clone(), action.to_string()));
        if a_type == names::record::ARTIFACT && action != "removed" && !covered.contains(&a.node_id)
        {
            touched_files += 1;
        }
    }
    for step in &finished {
        if !affected.iter().any(|a| a.node_id == step.id) {
            drawn.classify(&*batch, &id, names::link::CHANGED, &step.id)?;
            changed(batch, &id, &step.item_type, &step.id, "modified")?;
            changed_out.push((step.id.clone(), "modified".to_string()));
        }
        carried_by(batch, &id, step, &mut drawn)?;
    }
    let at = batch
        .record(names::record::CHANGE_EVENT, &id)?
        .and_then(|e| {
            e.properties
                .get("detected_at")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    let mut answers_out = Vec::new();
    for (f_type, f_id, note) in &answered {
        drawn.classify(&*batch, &id, names::link::INVALIDATES, f_id)?;
        let mut props = batch
            .link(names::link::INVALIDATES, &id, f_id)?
            .map(|l| l.properties)
            .unwrap_or_default();
        if let Some(n) = note {
            props.insert("note".into(), text(n));
        }
        if let Some(at) = &at {
            props.insert("at".into(), text(at));
        }
        batch.put_link(
            names::link::INVALIDATES,
            names::record::CHANGE_EVENT,
            &id,
            f_type,
            f_id,
            props,
        )?;
        answers_out.push((f_id.clone(), note.clone()));
    }
    let said_none = batch
        .record(names::record::CHANGE_EVENT, &id)?
        .and_then(|e| e.properties.get("answered_none").and_then(Value::as_bool))
        .unwrap_or(false);
    let answered_none = match &args.answers {
        Some(list) if list.is_empty() => Some(true),
        Some(_) if said_none => Some(false),
        _ => None,
    };
    if let Some(v) = answered_none {
        let mut set = Properties::new();
        set.insert("answered_none".into(), Value::Bool(v));
        batch.change_record(names::record::CHANGE_EVENT, &id, set, &[])?;
    }
    let unset = unset_nulled(batch, names::record::CHANGE_EVENT, &id, nulled)?;
    let event = batch
        .record(names::record::CHANGE_EVENT, &id)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "add_change_event: the ChangeEvent '{id}' was written and is not there"
            ))
        })?;
    let absorbed_markup = crate::common::prose::absorbed_markup(&[
        ("name", Some(&name)),
        ("summary", args.summary.as_deref()),
        ("rationale", args.rationale.as_deref()),
    ]);
    Ok(ChangeAdded {
        event,
        unset,
        changed: changed_out,
        answers: args.answers.is_some().then_some(answers_out),
        touched_files,
        drawn,
        absorbed_markup,
        checksums: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;
    use graph::stand_in::StandInDesign;

    fn args(action: &str) -> SnapshotBeforeChange {
        SnapshotBeforeChange {
            epoch_id: "epoch:a".into(),
            change_event_id: "chg:a".into(),
            name: "The pump is faster".into(),
            target_id: "req:a".into(),
            change_type: "requirement_creep".into(),
            action: action.into(),
            ..Default::default()
        }
    }

    fn setup(status: &str) -> StandInDesign {
        let (d, _s) = design();
        put(
            &d,
            "Requirement",
            "req:a",
            &[("name", "A"), ("statement", "It holds.")],
        );
        put(
            &d,
            names::record::DESIGN_EPOCH,
            "epoch:a",
            &[("name", "One"), ("status", status)],
        );
        d
    }

    #[test]
    fn a_change_of_scope_is_recorded_beside_an_earlier_one_and_never_over_it() {
        let (d, _s) = design();
        let mut b = batch(&d);
        let change = |summary| ScopeChange {
            name: "'epoch:b' closed as dropped",
            summary,
            rationale: "The owner's word.",
            detected_at: Some("2026-12-30"),
        };
        for (summary, id) in [
            ("once", "chg:b"),
            ("again", "chg:b-2"),
            ("a third", "chg:b-3"),
        ] {
            assert_eq!(
                record_scope_change(&mut b, "chg:b", change(summary)).unwrap(),
                id
            );
        }
        let first = b
            .record(names::record::CHANGE_EVENT, "chg:b")
            .unwrap()
            .unwrap();
        let said = |p: &str| first.properties.get(p).and_then(Value::as_str);
        assert_eq!(
            (said("summary"), said("change_type")),
            (Some("once"), Some("scope_change"))
        );
        assert_eq!(said("detected_at"), Some("2026-12-30"));
    }

    #[test]
    fn a_change_to_a_record_snapshots_it_pins_the_event_and_draws_changed() {
        let d = setup("arrived");
        let mut b = batch(&d);
        let r = snapshot_before_change(&mut b, args("modified")).unwrap();
        let snap = r.prior_snapshot.unwrap();
        assert_eq!(snap.id, "snap:epoch:a:req:a");
        assert!(b.link("AT_EPOCH", "chg:a", "epoch:a").unwrap().is_some());
        let link = b.link("CHANGED", "chg:a", "req:a").unwrap().unwrap();
        assert_eq!(link.properties["action"], Value::String("modified".into()));
        assert_eq!(
            r.current.properties["change_type"],
            Value::String("requirement_creep".into())
        );
    }

    /// The reason a caller gives is kept where a change event keeps its reason, and nothing is written for one it did not
    /// give: neither a value in its place nor anything over a reason already there.
    #[test]
    fn a_reason_given_before_a_change_is_the_events_rationale_and_none_is_put_for_one_not_given() {
        let d = setup("arrived");
        let mut b = batch(&d);
        let r = snapshot_before_change(&mut b, args("modified")).unwrap();
        assert_eq!(r.current.properties.get("rationale"), None);
        assert_eq!(r.current.properties.get("rationale_basis"), None);
        let why = "The old pump could not keep up.";
        let with = |rationale: Option<&str>| SnapshotBeforeChange {
            rationale: rationale.map(str::to_string),
            ..args("modified")
        };
        for given in [Some(why), None] {
            let r = snapshot_before_change(&mut b, with(given)).unwrap();
            assert_eq!(r.current.properties["rationale"], Value::String(why.into()));
            assert_eq!(r.absorbed_markup, None);
        }
        let swallowed = SnapshotBeforeChange {
            name: "The pump is faster</name>\n<parameter name=\"rationale\">It could not keep up."
                .into(),
            ..args("modified")
        };
        let said = snapshot_before_change(&mut b, swallowed)
            .unwrap()
            .absorbed_markup;
        assert_eq!(said.expect("said").lost, ["rationale"]);
    }

    #[test]
    fn a_changed_link_drawn_again_keeps_what_an_acceptance_put_on_it() {
        let d = setup("arrived");
        let mut b = batch(&d);
        snapshot_before_change(&mut b, args("added")).unwrap();
        let mut props = b
            .link("CHANGED", "chg:a", "req:a")
            .unwrap()
            .unwrap()
            .properties;
        props.insert("accepted_seq".into(), Value::Int(3));
        b.put_link(
            "CHANGED",
            names::record::CHANGE_EVENT,
            "chg:a",
            "Requirement",
            "req:a",
            props,
        )
        .unwrap();
        snapshot_before_change(&mut b, args("modified")).unwrap();
        let link = b.link("CHANGED", "chg:a", "req:a").unwrap().unwrap();
        assert_eq!(link.properties["accepted_seq"], Value::Int(3));
        assert_eq!(link.properties["action"], Value::String("modified".into()));
    }

    #[test]
    fn a_planned_or_closed_epoch_takes_no_history() {
        let d = setup("planned");
        let mut b = batch(&d);
        assert!(
            refusal(snapshot_before_change(&mut b, args("modified")))
                .contains("epoch 'epoch:a' is PLANNED — it has not happened")
        );
        let d = setup("dropped");
        let mut b = batch(&d);
        assert!(
            refusal(snapshot_before_change(&mut b, args("modified")))
                .contains("epoch 'epoch:a' was closed as `dropped` without arriving")
        );
    }

    #[test]
    fn the_repair_and_commits_are_read_in_reflow2s_words() {
        assert!(
            parse_repair(Some("contained_symptom"), None)
                .unwrap_err()
                .starts_with("`repair: contained_symptom` needs `stands_in_for`")
        );
        assert!(
            parse_repair(None, Some("x".into()))
                .unwrap_err()
                .starts_with("`stands_in_for` only means something")
        );
        assert_eq!(
            parse_commits("abc1234, 0123456789abcdef  fff0000").unwrap(),
            "abc1234,0123456789abcdef,fff0000"
        );
        assert!(parse_commits("main").unwrap_err().contains("\"main\""));
        assert!(
            parse_commits(" , ")
                .unwrap_err()
                .starts_with("`commits` is empty")
        );
    }

    #[test]
    fn a_full_commit_id_of_either_kind_of_repository_is_taken() {
        let full = |length: usize| "0123456789abcdef".repeat(5)[..length].to_string();
        for length in [7, 12, 40, 41, 64] {
            assert_eq!(parse_commits(&full(length)).unwrap(), full(length));
        }
        let both = format!("{} {}", full(40), full(64));
        assert_eq!(
            parse_commits(&both).unwrap(),
            format!("{},{}", full(40), full(64))
        );
        let not_hex = format!("{}g", full(63));
        for refused in [full(6), full(65), not_hex] {
            let said = parse_commits(&refused).unwrap_err();
            assert!(said.contains(&format!("{refused:?}")), "{said}");
            assert!(said.contains("hex, 7 to 64 characters"), "{said}");
        }
    }

    #[test]
    fn a_change_that_accepts_its_files_leaves_an_added_file_added_and_names_what_it_touched() {
        let (d, _s) = design();
        put(
            &d,
            "Artifact",
            "art:a",
            &[("name", "a.rs"), ("checksum", "sha256:aa")],
        );
        put(&d, "Artifact", "art:b", &[("name", "b.rs")]);
        let mut b = batch(&d);
        let args = AddChangeEvent {
            id: "chg:x".into(),
            name: Some("The pump file is new".into()),
            change_type: Some("new_feature".into()),
            affected: Some(vec![
                Affected {
                    node_id: "art:a".into(),
                    action: Some("added".into()),
                    ..Default::default()
                },
                Affected {
                    node_id: "art:b".into(),
                    ..Default::default()
                },
            ]),
            checksums: Some(vec![ChangeFile {
                artifact_id: "art:a".into(),
                checksum: Some("bb".into()),
            }]),
            ..Default::default()
        };
        let added = add_change_event(&mut b, args, &[]).unwrap();
        assert_eq!(added.touched_files, 1);
        assert_eq!(
            added.changed[1],
            ("art:b".to_string(), "modified".to_string())
        );
        assert!(added.checksums.is_some());
        let link = b.link("CHANGED", "chg:x", "art:a").unwrap().unwrap();
        assert_eq!(link.properties["action"], Value::String("added".into()));
        assert_eq!(
            link.properties["checksum_after"],
            Value::String("sha256:bb".into())
        );
    }

    /// What nobody looked for cannot be said to be corrected; it may be said to be contained.
    #[test]
    fn a_cause_nobody_looked_for_is_not_said_to_be_corrected() {
        let (d, _s) = design();
        put(
            &d,
            "Component",
            "comp:a",
            &[("name", "The pump"), ("purpose", "It pumps.")],
        );
        let finding = |id: &str, answer: Option<&str>| {
            let mut held = vec![
                ("statement", "It hums."),
                ("fact_type", "defect"),
                ("subject_id", "comp:a"),
            ];
            held.extend(answer.map(|a| ("root_cause", a)));
            put(&d, "TemporalFact", id, &held);
        };
        finding("fact:owed", Some(r#"{"looked_for":false}"#));
        finding("fact:old", None);
        let mut b = batch(&d);
        let fix = |id: &str, repair: &str| AddChangeEvent {
            id: "chg:x".into(),
            name: Some("The pump is quiet".into()),
            change_type: Some("defect_fix".into()),
            repair: Some(repair.into()),
            stands_in_for: (repair == "contained_symptom").then(|| "A new bearing.".into()),
            answers: Some(vec![AnswerArg {
                finding_id: id.into(),
                ..Default::default()
            }]),
            ..Default::default()
        };
        assert_eq!(
            refusal(add_change_event(
                &mut b,
                fix("fact:owed", "corrected_cause"),
                &[]
            )),
            corrected_and_not_looked_for("fact:owed")
        );
        assert!(b.record("ChangeEvent", "chg:x").unwrap().is_none());
        add_change_event(&mut b, fix("fact:owed", "contained_symptom"), &[]).unwrap();
        add_change_event(&mut b, fix("fact:old", "corrected_cause"), &[]).unwrap();
    }

    #[test]
    fn a_change_event_takes_no_description_and_a_file_without_a_checksum_names_why() {
        let (d, _s) = design();
        put(
            &d,
            "Artifact",
            "art:a",
            &[("name", "a.rs"), ("location", "src/a.rs")],
        );
        let mut b = batch(&d);
        let base = || AddChangeEvent {
            id: "chg:x".into(),
            name: Some("A change".into()),
            change_type: Some("refactor".into()),
            ..Default::default()
        };
        let described = AddChangeEvent {
            description: Some("prose".into()),
            ..base()
        };
        assert_eq!(
            refusal(add_change_event(&mut b, described, &[])),
            HAS_NO_DESCRIPTION
        );
        let unmeasured = AddChangeEvent {
            checksums: Some(vec![ChangeFile {
                artifact_id: "art:a".into(),
                checksum: None,
            }]),
            ..base()
        };
        let words = refusal(add_change_event(&mut b, unmeasured, &[]));
        assert!(
            words.starts_with("checksums: accepting them against \"chg:x\" was refused"),
            "{words}"
        );
        assert!(
            words.contains("[0] art:a: `art:a` was not measured"),
            "{words}"
        );
    }
}
