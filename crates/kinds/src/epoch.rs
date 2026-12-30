//! The epoch and release unit (detailed design 6, section 2): the work of `add_epoch`, `plan_epoch`,
//! `close_increment`, `add_release` and `release_includes_all`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/temporal_tools.rs` (`add_epoch`, `plan_epoch`,
//! `refuse_without_a_sequence_hint`, `set_epoch_prose`), `tools/operate_tools.rs` (`add_release`), `service.rs`
//! (`AddEpochReq`, `ReleaseReq`, `RequiredFields`, `parse_enum`) and reflow2-core `temporal.rs` (`add_epoch`,
//! `plan_epoch`, `set_epoch_status`) and `operate.rs` (`add_release`). reflow2's order of steps is kept. Two
//! differences, on the owner's word of 2026-12-09: a status `add_epoch` moves on an epoch that exists gets
//! `set_epoch_status`'s checks, and `plan_epoch` refuses a status it would not leave on the epoch, where reflow2
//! read it not at all. One addition, of 2026-12-16: `plan_epoch` takes an increment's steps ([`plan`]), which
//! reflow2 does not.

use graph::{Properties, Record, Value, Writer};
use schema::names;
use serde::Deserialize;

use crate::Refused;
use crate::common::fields::{
    refuse_nulled_required, required_text, required_to_create, revise_or_create, unset_nulled,
};

pub mod includes_all;

/// The kinds of epoch, in reflow2's order (`EpochType`).
pub(crate) const EPOCH_TYPES: &[&str] = &[
    "baseline",
    "revision",
    "milestone",
    "incident_response",
    "release_cut",
];

/// The statuses that close an increment without it arriving, which only `close_increment` writes
/// (reflow2's `is_closed_status`).
pub const CLOSED_STATUSES: &[&str] = &["deferred", "dropped", "superseded"];

/// Whether `status` closes an increment without it arriving.
pub fn is_closed_status(status: &str) -> bool {
    CLOSED_STATUSES.contains(&status)
}

/// Set `epoch`, as it was read, closed as `status`, which is one of [`CLOSED_STATUSES`]. It keeps its other properties; a
/// reason or a successor an earlier close left on it goes when this one gives none.
pub fn set_closed(
    batch: &mut dyn Writer,
    epoch: &Record,
    status: &str,
    reason: Option<&str>,
    superseded_by: Option<&str>,
) -> Result<(), Refused> {
    let mut set = Properties::new();
    set.insert("status".into(), Value::String(status.to_string()));
    if let Some(reason) = reason {
        set.insert("close_reason".into(), Value::String(reason.to_string()));
    }
    if let Some(by) = superseded_by {
        set.insert("superseded_by".into(), Value::String(by.to_string()));
    }
    let unset: Vec<String> = ["close_reason", "superseded_by"]
        .iter()
        .filter(|k| !set.contains_key(**k) && epoch.properties.contains_key(**k))
        .map(|k| (*k).to_string())
        .collect();
    batch.change_record(names::record::DESIGN_EPOCH, &epoch.id, set, &unset)?;
    Ok(())
}

/// reflow2's refusal of a value that is not one of an enum's (`parse_enum`): reached only by a call the argument
/// check did not see, since the tool list publishes the values.
pub(crate) fn parse_enum(value: &str, what: &str, legal: &[&str]) -> Result<(), String> {
    if legal.contains(&value) {
        return Ok(());
    }
    Err(format!(
        "unknown {what}: {value:?}. Legal values: {}",
        legal.join(", ")
    ))
}

/// `add_epoch`'s and `plan_epoch`'s arguments, decoded after `tools` has taken out the ones sent as null (reflow2's
/// `AddEpochReq`, read through `Nullable`, one for both tools).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddEpoch {
    pub id: String,
    pub name: Option<String>,
    pub epoch_type: Option<String>,
    pub sequence: Option<i64>,
    pub description: Option<String>,
    pub checksum: Option<String>,
    pub status: Option<String>,
}

/// What a constructor of this unit wrote: the record as stored, read back through the batch, and the fields a null
/// unset (reflow2's `NodeDto` with `unset`).
#[derive(Debug, Clone, PartialEq)]
pub struct Written {
    pub record: Record,
    pub unset: Vec<String>,
}

fn validation(record_type: &str, property: &str, message: String) -> Refused {
    Refused::Refusal(format!(
        "Validation error on {record_type}.{property}: {message}"
    ))
}

/// reflow2's refusal when an epoch is made without a sequence, naming the highest one held so the caller can
/// place it (`refuse_without_a_sequence_hint`). Every epoch is read, and only here: one of the whole-type reads
/// detailed design 6 allows (choice K4).
fn refuse_without_a_sequence(batch: &dyn Writer, args: &AddEpoch) -> Result<(), Refused> {
    if args.sequence.is_some()
        || batch
            .record(names::record::DESIGN_EPOCH, &args.id)?
            .is_some()
    {
        return Ok(());
    }
    let mut count = 0usize;
    let mut max: Option<i64> = None;
    for epoch in batch.records_of_type(names::record::DESIGN_EPOCH)? {
        let epoch = epoch?;
        count += 1;
        if let Some(s) = epoch.properties.get("sequence").and_then(Value::as_i64) {
            max = Some(max.map_or(s, |m| m.max(s)));
        }
    }
    let also: Vec<&str> = [
        ("name", args.name.is_none()),
        ("epoch_type", args.epoch_type.is_none()),
    ]
    .iter()
    .filter(|(_, missing)| *missing)
    .map(|(f, _)| *f)
    .collect();
    let also = if also.is_empty() {
        String::new()
    } else {
        format!(" Also missing: {}.", also.join(", "))
    };
    let where_ = match max {
        Some(m) => format!(
            "the highest existing sequence is {m} across {count} epoch(s), so any value above {m} places this \
             after everything — {} is the next integer, and leaving a gap (sequences are commonly spaced by 10) \
             keeps room for a re-plan or a release cut",
            m + 1
        ),
        None => {
            "there are no epochs yet, so any integer works (1, or 10 to leave room)".to_string()
        }
    };
    Err(Refused::Refusal(format!(
        "`sequence` is required to CREATE DesignEpoch '{}': {where_}. It is not auto-assigned because a sequence \
         is a position claim only you can make.{also}",
        args.id
    )))
}

/// `set_epoch_status`'s checks on moving an epoch's status from `was` to `to` (reflow2's, in its words): a close is
/// not a status move, a status this move does not set is refused, and an increment closed as dropped or superseded
/// is reopened before it can arrive. Answers whether the move reopens a closed increment, which clears its close.
/// Where reflow2's words say to reopen with `set_epoch_status`, which flo2-core does not keep, they say `add_epoch`
/// (interface 10, rule 7). Where they say only `close_increment` closes an increment without it arriving, they are
/// reflow2's own again: `close_increment` is served (`planning`'s).
pub(crate) fn status_move(epoch_id: &str, was: &str, to: &str) -> Result<bool, Refused> {
    if is_closed_status(to) {
        return Err(validation(
            names::record::DESIGN_EPOCH,
            "status",
            format!(
                "'{to}' closes an increment without it arriving, which only close_increment does: it asks what \
                 becomes of each unfinished item scheduled for '{epoch_id}' (moved, dropped from it, or kept on a \
                 deferral) and carries the owner's word. This call moves an epoch between planned and arrived."
            ),
        ));
    }
    if !matches!(to, "planned" | "arrived") {
        return Err(validation(
            names::record::DESIGN_EPOCH,
            "status",
            format!(
                "'{to}' is not an epoch status this call sets (planned, arrived). `planned` is a claim about a \
                 point that has not happened; `arrived` is a record of one that has. close_increment closes one as \
                 deferred, dropped or superseded."
            ),
        ));
    }
    if to == "arrived" && matches!(was, "dropped" | "superseded") {
        return Err(validation(
            names::record::DESIGN_EPOCH,
            "status",
            format!(
                "'{epoch_id}' was closed as `{was}`, and what was unfinished in it was moved or dropped then. To \
                 say it happened after all, reopen it first (add_epoch with `status: planned`) and schedule back what \
                 it delivered."
            ),
        ));
    }
    Ok(is_closed_status(was))
}

/// An epoch's status as stored; absent reads as `arrived`, the schema's default (reflow2's `epoch_status`).
fn stored_status(record: &Record) -> String {
    record
        .properties
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("arrived")
        .to_string()
}

/// Make or revise an epoch through `batch`: `add_epoch` (`planned` false), whose new epoch lands `arrived` unless
/// a status is given, or `plan_epoch` (`planned` true), whose new epoch lands `planned` and which keeps a stored
/// status. `nulled` names the arguments the call sent as null. The checks and then the write, one after the other
/// ([`check`], [`write`]).
pub fn add(
    batch: &mut dyn Writer,
    args: AddEpoch,
    nulled: &[String],
    planned: bool,
) -> Result<Written, Refused> {
    let checked = check(&*batch, args, nulled, planned)?;
    write(batch, checked, nulled)
}

/// What [`plan_asking`] asks between its checks and its write: handed the batch as it stands, with nothing of the call in
/// it, and the status the epoch will read once the call is written.
pub type Asks<'a> = dyn FnMut(&dyn Writer, &str) -> Result<(), Refused> + 'a;

/// [`add`] as `plan_epoch` makes it, for a caller with checks of its own on the same call: `ask` is asked once every check
/// here has passed and before anything is written, so the epoch's own refusals come first and a refusal of `ask`'s leaves
/// nothing behind.
pub fn plan_asking(
    batch: &mut dyn Writer,
    args: AddEpoch,
    nulled: &[String],
    ask: &mut Asks<'_>,
) -> Result<Written, Refused> {
    let checked = check(&*batch, args, nulled, true)?;
    ask(&*batch, &checked.leaves)?;
    write(batch, checked, nulled)
}

/// What [`check`] worked out of a call that passed, for [`write`].
#[derive(Debug)]
struct Checked {
    id: String,
    tool: &'static str,
    /// The fields the call writes.
    set: Properties,
    /// The close a reopening clears.
    clear: Vec<String>,
    /// The status the epoch reads once the call is written: the one written, else the one stored, else the
    /// schema's default for a new epoch.
    leaves: String,
}

/// Every check [`add`] makes before it writes, in reflow2's order and words. Nothing is written.
fn check(
    batch: &dyn Writer,
    args: AddEpoch,
    nulled: &[String],
    planned: bool,
) -> Result<Checked, Refused> {
    let tool = if planned { "plan_epoch" } else { "add_epoch" };
    if !planned && let Some(s) = args.status.as_deref().filter(|s| is_closed_status(s)) {
        return Err(Refused::Refusal(format!(
            "`add_epoch`: `{s}` closes an increment without it arriving, which only close_increment does (it asks \
             what becomes of each unfinished item, and carries the owner's word). Nothing was written. `status` \
             here is the epoch's tense: planned or arrived."
        )));
    }
    refuse_without_a_sequence(batch, &args)?;
    let id = args.id.clone();
    let prior = batch.record(names::record::DESIGN_EPOCH, &id)?;
    let required = required_text(
        prior.as_ref(),
        &[
            ("epoch_type", args.epoch_type.as_deref()),
            ("name", args.name.as_deref()),
        ],
    );
    let sequence = args.sequence.or_else(|| {
        prior
            .as_ref()
            .and_then(|r| r.properties.get("sequence"))
            .and_then(Value::as_i64)
    });
    let mut missing: Vec<&str> = required.missing.iter().map(String::as_str).collect();
    if sequence.is_none() {
        missing.push("sequence");
    }
    refuse_nulled_required(
        names::record::DESIGN_EPOCH,
        &["epoch_type", "name", "sequence"],
        nulled,
    )
    .map_err(Refused::Refusal)?;
    if !missing.is_empty() {
        return Err(Refused::Refusal(required_to_create(
            names::record::DESIGN_EPOCH,
            &id,
            &missing,
        )));
    }
    let epoch_type = required.get("epoch_type").to_string();
    parse_enum(&epoch_type, "epoch type", EPOCH_TYPES).map_err(Refused::Refusal)?;

    // `plan_epoch` leaves a stored status as it is and lands a new epoch `planned`; a status it was given that it
    // would not leave is refused (owner's word of 2026-12-09), where reflow2 never read it.
    if planned && let Some(s) = args.status.as_deref() {
        let leaves = prior.as_ref().map_or("planned".to_string(), stored_status);
        if s != leaves {
            return Err(Refused::Refusal(format!(
                "`plan_epoch` does not move an epoch's status: it plans a new epoch as `planned` and keeps the \
                 status of one that exists, which for '{id}' is `{leaves}`, so `status: {s}` would not be written. \
                 To record an epoch that has happened, or to move this one's status, use add_epoch with \
                 `status`. Nothing was written."
            )));
        }
    }

    let mut set = Properties::new();
    set.insert("name".into(), Value::String(required.get("name").into()));
    set.insert("epoch_type".into(), Value::String(epoch_type));
    set.insert(
        "sequence".into(),
        Value::Int(sequence.expect("checked above")),
    );
    if planned && prior.is_none() {
        set.insert("status".into(), Value::String("planned".into()));
    }
    if let Some(d) = args.description {
        set.insert("description".into(), Value::String(d));
    }
    if let Some(c) = args.checksum {
        set.insert("checksum".into(), Value::String(c));
    }

    // The tense `add_epoch` was told. On an epoch that exists, a move gets `set_epoch_status`'s checks, and a
    // reopen clears the close (owner's word of 2026-12-09; reflow2 wrote it directly).
    let mut clear: Vec<String> = Vec::new();
    if !planned && let Some(s) = args.status.as_deref() {
        if let Some(stored) = &prior {
            let was = stored_status(stored);
            // A value the schema does not hold is left to the schema's words, as reflow2 met it.
            if was != s && matches!(s, "planned" | "arrived") && status_move(&id, &was, s)? {
                clear = ["close_reason", "superseded_by"]
                    .iter()
                    .filter(|k| stored.properties.contains_key(**k))
                    .map(|k| (*k).to_string())
                    .collect();
            }
        }
        set.insert("status".into(), Value::String(s.to_string()));
    }
    let schema = schema::the_schema();
    for (field, v) in &set {
        if let Some(refusal) = schema.check_value(names::record::DESIGN_EPOCH, field, v) {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }
    let leaves = match set.get("status").and_then(Value::as_str) {
        Some(written) => written.to_string(),
        None => prior
            .as_ref()
            .map_or_else(|| "arrived".to_string(), stored_status),
    };
    Ok(Checked {
        id,
        tool,
        set,
        clear,
        leaves,
    })
}

/// Write what [`check`] passed: the epoch's fields, a reopening's clearing of its close, and the fields a null
/// unsets.
fn write(batch: &mut dyn Writer, checked: Checked, nulled: &[String]) -> Result<Written, Refused> {
    let Checked {
        id,
        tool,
        set,
        clear,
        leaves: _,
    } = checked;
    revise_or_create(batch, names::record::DESIGN_EPOCH, &id, set)?;
    if !clear.is_empty() {
        batch.change_record(names::record::DESIGN_EPOCH, &id, Properties::new(), &clear)?;
    }
    let unset = unset_nulled(batch, names::record::DESIGN_EPOCH, &id, nulled)?;
    written(batch, names::record::DESIGN_EPOCH, &id, unset, tool)
}

fn written(
    batch: &dyn Writer,
    record_type: &str,
    id: &str,
    unset: Vec<String>,
    tool: &str,
) -> Result<Written, Refused> {
    let record = batch.record(record_type, id)?.ok_or_else(|| {
        Refused::Failure(format!(
            "{tool}: the {record_type} '{id}' was written and is not there"
        ))
    })?;
    Ok(Written { record, unset })
}

/// The kinds of release unit, in reflow2's order.
// Not read yet: kept from reflow2; the schema files hold the same list for the write's check.
#[allow(dead_code)]
pub(crate) const UNIT_TYPES: &[&str] = &[
    "container",
    "package",
    "binary",
    "bundle",
    "physical_build",
    "publication",
];

/// `add_release`'s arguments, decoded after `tools` has taken out the ones sent as null (reflow2's `ReleaseReq`,
/// read through `Nullable`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddRelease {
    pub id: String,
    pub name: Option<String>,
    pub version: Option<String>,
    pub unit_type: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
}

/// Make or revise a release through `batch` (reflow2's `add_release`): a new one lands `planned`, the schema's
/// default. `nulled` names the arguments the call sent as null.
pub fn add_release(
    batch: &mut dyn Writer,
    args: AddRelease,
    nulled: &[String],
) -> Result<Written, Refused> {
    let id = args.id.clone();
    let prior = batch.record(names::record::RELEASE, &id)?;
    let required = required_text(prior.as_ref(), &[("name", args.name.as_deref())]);
    refuse_nulled_required(names::record::RELEASE, &["name"], nulled).map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        return Err(Refused::Refusal(required_to_create(
            names::record::RELEASE,
            &id,
            &["name"],
        )));
    }
    let mut set = Properties::new();
    set.insert("name".into(), Value::String(required.get("name").into()));
    for (field, value) in [
        ("version", args.version),
        ("unit_type", args.unit_type),
        ("description", args.description),
        ("status", args.status),
    ] {
        if let Some(v) = value {
            set.insert(field.into(), Value::String(v));
        }
    }
    let schema = schema::the_schema();
    for (field, v) in &set {
        if let Some(refusal) = schema.check_value(names::record::RELEASE, field, v) {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }
    revise_or_create(batch, names::record::RELEASE, &id, set)?;
    let unset = unset_nulled(batch, names::record::RELEASE, &id, nulled)?;
    written(batch, names::record::RELEASE, &id, unset, "add_release")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, refusal};
    use graph::Reader as _;
    use graph::stand_in::StandInBatch;

    fn epoch(id: &str, sequence: Option<i64>) -> AddEpoch {
        AddEpoch {
            id: id.into(),
            name: Some("Build one".into()),
            epoch_type: Some("milestone".into()),
            sequence,
            ..Default::default()
        }
    }

    fn status(b: &StandInBatch, id: &str) -> Option<String> {
        b.record(names::record::DESIGN_EPOCH, id)
            .unwrap()
            .unwrap()
            .properties
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_string)
    }

    #[test]
    fn a_new_epoch_lands_arrived_and_a_planned_one_planned() {
        let (d, _s) = design();
        let mut b = batch(&d);
        add(&mut b, epoch("epoch:a", Some(10)), &[], false).unwrap();
        add(&mut b, epoch("epoch:b", Some(20)), &[], true).unwrap();
        assert_eq!(status(&b, "epoch:a").as_deref(), Some("arrived"));
        assert_eq!(status(&b, "epoch:b").as_deref(), Some("planned"));
    }

    #[test]
    fn an_epoch_set_closed_says_why_and_forgets_what_an_earlier_close_said() {
        let (d, _s) = design();
        let mut b = batch(&d);
        add(&mut b, epoch("epoch:b", Some(20)), &[], true).unwrap();
        let read = |b: &StandInBatch| {
            let held = b.record(names::record::DESIGN_EPOCH, "epoch:b");
            held.unwrap().unwrap()
        };
        let open = read(&b);
        set_closed(&mut b, &open, "dropped", Some("too dear"), None).unwrap();
        let dropped = read(&b);
        assert_eq!(status(&b, "epoch:b").as_deref(), Some("dropped"));
        let said = |r: &Record, p: &str| {
            r.properties
                .get(p)
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        assert_eq!(said(&dropped, "close_reason").as_deref(), Some("too dear"));
        set_closed(&mut b, &dropped, "superseded", None, Some("epoch:c")).unwrap();
        let replaced = read(&b);
        assert_eq!(said(&replaced, "close_reason"), None);
        assert_eq!(said(&replaced, "superseded_by").as_deref(), Some("epoch:c"));
        assert_eq!(said(&replaced, "name").as_deref(), Some("Build one"));
    }

    #[test]
    fn without_a_sequence_the_refusal_names_the_highest_held() {
        let (d, _s) = design();
        let mut b = batch(&d);
        assert_eq!(
            refusal(add(&mut b, epoch("epoch:a", None), &[], false)),
            "`sequence` is required to CREATE DesignEpoch 'epoch:a': there are no epochs yet, so any integer works \
             (1, or 10 to leave room). It is not auto-assigned because a sequence is a position claim only you can \
             make."
        );
        add(&mut b, epoch("epoch:a", Some(30)), &[], false).unwrap();
        let mut bare = epoch("epoch:b", None);
        bare.name = None;
        assert!(
            refusal(add(&mut b, bare, &[], true)).contains(
                "the highest existing sequence is 30 across 1 epoch(s), so any value above 30 places this after \
                 everything — 31 is the next integer"
            )
        );
    }

    #[test]
    fn add_epoch_cannot_mark_a_dropped_increment_arrived_and_a_reopen_clears_its_close() {
        let (d, _s) = design();
        let mut b = batch(&d);
        add(&mut b, epoch("epoch:a", Some(10)), &[], true).unwrap();
        b.change_record(
            names::record::DESIGN_EPOCH,
            "epoch:a",
            Properties::from_iter([
                ("status".to_string(), Value::String("dropped".into())),
                (
                    "close_reason".to_string(),
                    Value::String("Not needed".into()),
                ),
            ]),
            &[],
        )
        .unwrap();
        let mut arrive = epoch("epoch:a", None);
        arrive.status = Some("arrived".into());
        assert!(refusal(add(&mut b, arrive, &[], false)).starts_with(
            "Validation error on DesignEpoch.status: 'epoch:a' was closed as `dropped`, and what was unfinished"
        ));
        let mut reopen = epoch("epoch:a", None);
        reopen.status = Some("planned".into());
        let written = add(&mut b, reopen, &[], false).unwrap();
        assert_eq!(status(&b, "epoch:a").as_deref(), Some("planned"));
        assert!(!written.record.properties.contains_key("close_reason"));
    }

    #[test]
    fn plan_epoch_refuses_a_status_it_would_not_leave_and_keeps_a_stored_one() {
        let (d, _s) = design();
        let mut b = batch(&d);
        let mut arrived = epoch("epoch:a", Some(10));
        arrived.status = Some("arrived".into());
        assert!(
            refusal(add(&mut b, arrived.clone(), &[], true))
                .starts_with("`plan_epoch` does not move an epoch's status")
        );
        add(&mut b, arrived, &[], false).unwrap();
        let mut renamed = epoch("epoch:a", None);
        renamed.name = Some("Build one, renamed".into());
        add(&mut b, renamed, &[], true).unwrap();
        assert_eq!(status(&b, "epoch:a").as_deref(), Some("arrived"));
        let mut planned = epoch("epoch:a", None);
        planned.status = Some("planned".into());
        assert!(
            refusal(add(&mut b, planned, &[], true)).contains("which for 'epoch:a' is `arrived`")
        );
    }

    #[test]
    fn a_close_given_to_add_epoch_is_refused_before_anything() {
        let (d, _s) = design();
        let mut b = batch(&d);
        let mut closed = epoch("epoch:a", None);
        closed.status = Some("dropped".into());
        assert!(
            refusal(add(&mut b, closed, &[], false))
                .starts_with("`add_epoch`: `dropped` closes an increment without it arriving")
        );
    }

    #[test]
    fn a_release_lands_planned_and_needs_a_name_to_be_made() {
        let (d, _s) = design();
        let mut b = batch(&d);
        let refused = refusal(add_release(
            &mut b,
            AddRelease {
                id: "rel:1".into(),
                ..Default::default()
            },
            &[],
        ));
        assert!(refused.starts_with("`name` is required to CREATE Release 'rel:1'"));
        let w = add_release(
            &mut b,
            AddRelease {
                id: "rel:1".into(),
                name: Some("First".into()),
                version: Some("0.1.0".into()),
                ..Default::default()
            },
            &[],
        )
        .unwrap();
        assert_eq!(
            w.record.properties["status"],
            Value::String("planned".into())
        );
    }

    /// What a caller asks of its own is asked after the epoch's checks and before its write, with the status the epoch will
    /// read, and its refusal leaves nothing behind.
    #[test]
    fn a_callers_own_checks_run_between_the_epochs_checks_and_its_write() {
        let (d, _s) = design();
        let mut b = batch(&d);
        let mut asked: Vec<String> = Vec::new();
        let mut ask = |batch: &dyn Writer, leaves: &str| -> Result<(), Refused> {
            assert!(
                batch
                    .record(names::record::DESIGN_EPOCH, "epoch:a")?
                    .is_none()
            );
            asked.push(leaves.to_string());
            match asked.len() {
                1 => Err(Refused::Refusal("not yet".into())),
                _ => Ok(()),
            }
        };
        // The epoch's own refusal comes first, and nothing is asked.
        let unplaced = plan_asking(&mut b, epoch("epoch:a", None), &[], &mut ask);
        assert!(refusal(unplaced).starts_with("`sequence` is required"));
        let held_back = plan_asking(&mut b, epoch("epoch:a", Some(10)), &[], &mut ask);
        assert_eq!(refusal(held_back), "not yet");
        plan_asking(&mut b, epoch("epoch:a", Some(10)), &[], &mut ask).unwrap();
        assert_eq!(asked, ["planned", "planned"]);
        assert_eq!(status(&b, "epoch:a").as_deref(), Some("planned"));
    }
}
