//! The verification unit (detailed design 6, section 2): the work of `add_verification` and `set_verification_status`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/assure.rs` (`add_verification`,
//! `set_verification_status`), `service.rs` (`VerificationReq`, `VerifyTargetReq`, `VerificationStatusReq`) and
//! reflow2-core `verify.rs` (`add_verification`, `set_verification_status`, `verifies`). reflow2's order of checks is
//! kept; every one is made before anything is written (detailed design 6, section 3), so a refusal needs no undo.
//! `add_verification` runs no near-match check, as in reflow2.
//!
//! A statistical test comes in one block, `hypothesis_block`: it is read before anything is written
//! ([`hypothesis_test`]) and recorded last, once all else the call says of the check is in place ([`record_test`]). What
//! the check then reads is asked of the caller, since no unit here evaluates a line of reasoning (docs/modules.md), and
//! asked after the call's last write, so that it is what the next read says (the owner's word of 2026-12-25; reflow2 asks
//! before a null takes a field off).
//!
//! The kept-record rule (a computed check counts only through its kept record) is in `checks`, which reads it (the owner's
//! word of 2026-12-10); here `computed` is recorded and nothing more.
//!
//! flo2-core's own, on the owner's word of 2026-12-23: what a check did not show has a field of its own,
//! [`DOES_NOT_SHOW`], taken by both tools (interface 10, section 11). reflow2 0.105.0 keeps it in the prose of
//! `findings`, which nothing reads.

pub mod hypothesis_test;
pub mod reconciled;
pub mod record_test;

use graph::{Properties, Reader, Record, Value, Writer};
use schema::names;
use serde::Deserialize;
use serde_json::{Map, Value as Json};

use crate::Refused;
use crate::common::drawn::Drawn;
use crate::common::fields::{
    list_of_names, not_found, refuse_nulled_required, required_text, required_to_create,
    revise_or_create, unset_nulled,
};
use crate::common::prose::{ProseCurrency, prior_status, prose_currency};
use crate::common::resolve::{Unresolved, resolve};
use hypothesis_test::HypothesisTest;
use record_test::TestRecorded;

/// The statuses that are a run's outcome: the check ran and gave its verdict. A write that records one marks the
/// check as having answered ([`ran`]); `planned`, `blocked`, `skipped` and `superseded` say no run gave a verdict.
const RUN_OUTCOMES: [&str; 2] = ["passing", "failing"];

/// The property of a Verification that says what its runs did not show, in the caller's words. reflow2 0.105.0 declares no
/// such property: its schema names it as undeclared and keeps it, as ours does, so a file that holds it goes into either
/// program and comes back out (interface 11). `checks` reads it of every passing check a delivered requirement rests on.
pub const DOES_NOT_SHOW: &str = "does_not_show";

/// Put what a call said a check did not show: the words, or, sent empty, nothing left, and the property is taken off. A
/// call that says nothing leaves what stands, whatever its run's outcome: a run that does not speak of it has not shown
/// it, and the reply says that it still stands ([`still_does_not_show`]).
fn put_does_not_show(
    batch: &mut dyn Writer,
    id: &str,
    said: Option<String>,
) -> Result<(), Refused> {
    let Some(said) = said else { return Ok(()) };
    let said = said.trim();
    let (mut set, mut unset) = (Properties::new(), Vec::new());
    if said.is_empty() {
        unset.push(DOES_NOT_SHOW.to_string());
    } else {
        set.insert(DOES_NOT_SHOW.into(), Value::String(said.into()));
    }
    batch.change_record(names::record::VERIFICATION, id, set, &unset)?;
    Ok(())
}

/// What the check still says it did not show after a call that recorded a passing run and said nothing of it.
fn still_does_not_show(record: &Record, said: bool, recorded: Option<&str>) -> Option<String> {
    (!said && recorded == Some("passing"))
        .then(|| record.properties.get(DOES_NOT_SHOW))
        .flatten()
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// Mark a check as having answered when the status a call recorded is a run's outcome (interface 13, section 2,
/// "Marked as having answered"). `graph` writes the time whether or not the call changed anything of the check,
/// so a run recorded with the values the check already holds still moves it: the check was run again. reflow2
/// 0.105.0 keeps no such time; no property and no reply is touched.
fn ran(batch: &mut dyn Writer, id: &str, status: Option<&str>) -> Result<(), Refused> {
    if status.is_some_and(|s| RUN_OUTCOMES.contains(&s)) {
        batch.mark_answered(names::record::VERIFICATION, id)?;
    }
    Ok(())
}

/// One thing a check verifies, for `add_verification`'s `verifies` (reflow2's `VerifyTargetReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyTarget {
    #[serde(default)]
    pub target_type: Option<String>,
    pub target_id: String,
}

/// `add_verification`'s arguments, decoded after `tools` has taken out the ones sent as null (reflow2's
/// `VerificationReq`, read through `Nullable`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddVerification {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub verifies: Option<Vec<VerifyTarget>>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub findings: Option<String>,
    #[serde(default)]
    pub last_run_at: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub computed: Option<bool>,
    #[serde(default)]
    pub variables: Option<Vec<String>>,
    #[serde(default)]
    pub fixes: Option<Vec<String>>,
    /// A statistical test's record, as flo2-calc writes it under a tested value.
    #[serde(default)]
    pub hypothesis_block: Option<Map<String, Json>>,
    /// What its run did not show. flo2-core's own argument (interface 10, section 11).
    #[serde(default)]
    pub does_not_show: Option<String>,
}

/// What `add_verification` wrote: the check as stored, read back through the batch, with the reply's named fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub record: Record,
    /// The VERIFIES links the call drew and found, for `edges_drawn`.
    pub drawn: Drawn,
    /// The ids the call named in `verifies`, in its order, for the reply's `verifies`.
    pub verifies: Vec<String>,
    /// What recording a statistical test wrote, when the call sent one.
    pub test: Option<TestRecorded>,
    /// The fields a null unset.
    pub unset: Vec<String>,
    /// What the check still says it did not show, when the call recorded a passing run and said nothing of it.
    pub still_does_not_show: Option<String>,
}

/// reflow2's refusal of a run's `findings` or `last_run_at` given without the run's `status`. On a revise it names
/// the verdict, and the run date, the check already holds, so the re-send is informed.
fn a_run_needs_its_status(stored: Option<&Record>) -> String {
    let held = |field: &str| {
        stored
            .and_then(|r| r.properties.get(field))
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let held = match (held("status"), held("last_run_at")) {
        (Some(s), Some(at)) => format!(
            " This check already holds `{s}` from its run of {at}: if these findings correct that run's wording, \
             re-send `status: \"{s}\"` with them; if they are a NEW run, send that run's own verdict."
        ),
        (Some(s), None) => format!(
            " This check already holds `{s}`: re-send `status: \"{s}\"` if the findings belong to that verdict, \
             or the new run's verdict if not."
        ),
        _ => String::new(),
    };
    format!(
        "`add_verification`: `findings` and `last_run_at` describe a RUN, so they need `status` — the run's outcome \
         — in the same call. Pass all of them together, or none and record the run later with \
         set_verification_status.{held} Nothing was written."
    )
}

fn resolved(
    batch: &dyn Writer,
    given: Option<&str>,
    id: &str,
    field: &str,
) -> Result<String, Refused> {
    resolve(batch, given, id, field).map_err(|u| match u {
        Unresolved::Refusal(words) => Refused::Refusal(words),
        Unresolved::Failure(words) => Refused::Failure(words),
    })
}

/// Make or revise a check through `batch` (reflow2's `add_verification`). `nulled` names the arguments the call sent
/// as null; `reads` answers what a check reads in the design as it stands, and is asked of a check a statistical test was
/// recorded on, once everything the call says is written.
pub fn add(
    batch: &mut dyn Writer,
    args: AddVerification,
    nulled: &[String],
    reads: &dyn Fn(&dyn Reader, &str) -> Result<String, Refused>,
) -> Result<Added, Refused> {
    let id = args.id.clone();
    let prior = batch.record(names::record::VERIFICATION, &id)?;
    let required = required_text(prior.as_ref(), &[("name", args.name.as_deref())]);
    // A finding belongs to a run, and a run has an outcome.
    if args.status.is_none() && (args.findings.is_some() || args.last_run_at.is_some()) {
        return Err(Refused::Refusal(a_run_needs_its_status(prior.as_ref())));
    }
    refuse_nulled_required(names::record::VERIFICATION, &["name"], nulled)
        .map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        return Err(Refused::Refusal(required_to_create(
            names::record::VERIFICATION,
            &id,
            &["name"],
        )));
    }
    // A block that cannot be read refuses the whole call.
    let block = args.hypothesis_block.map(Json::Object);
    let test = block
        .as_ref()
        .map(|block| HypothesisTest::from_block(block, "hypothesis_block"))
        .transpose()
        .map_err(|why| {
            Refused::Refusal(format!("`add_verification`: {why}. Nothing was written."))
        })?;
    // Every target is resolved before the check is written, so an unknown or ambiguous one refuses the whole call.
    let mut targets: Vec<(String, String)> = Vec::new();
    for t in args.verifies.iter().flatten() {
        let ty = resolved(
            batch,
            t.target_type.as_deref(),
            &t.target_id,
            "verifies[].target_type",
        )?;
        targets.push((ty, t.target_id.clone()));
    }

    let mut set = Properties::new();
    set.insert("name".into(), Value::String(required.get("name").into()));
    let recorded = args.status.clone();
    let ran_at = args.last_run_at.clone();
    // A run's `last_run_at` and `findings` come only with its status (refused above without it).
    let text = [
        ("method", args.method),
        ("level", args.level),
        ("description", args.description),
        ("status", args.status),
        ("last_run_at", args.last_run_at),
        ("findings", args.findings),
        ("location", args.location),
    ];
    for (field, value) in text {
        if let Some(v) = value {
            set.insert(field.into(), Value::String(v));
        }
    }
    if let Some(computed) = args.computed {
        set.insert("computed".into(), Value::Bool(computed));
    }
    for (field, items) in [("variables", args.variables), ("fixes", args.fixes)] {
        if let Some(items) = items {
            set.insert(
                field.into(),
                list_of_names(field, &items).map_err(Refused::Refusal)?,
            );
        }
    }

    // A null takes it off, as a null does every other field of this tool; the schema does not declare it, so
    // `unset_nulled` would pass it over.
    let taken_off = nulled.iter().any(|n| n == DOES_NOT_SHOW);
    let less = args.does_not_show.or_else(|| taken_off.then(String::new));
    let said = less.is_some();
    revise_or_create(batch, names::record::VERIFICATION, &id, set)?;
    put_does_not_show(batch, &id, less)?;
    ran(batch, &id, recorded.as_deref())?;
    let mut drawn = Drawn::default();
    for (ty, target) in &targets {
        if drawn.classify(&*batch, &id, names::link::VERIFIES, target)? {
            continue;
        }
        batch.put_link(
            names::link::VERIFIES,
            names::record::VERIFICATION,
            &id,
            ty,
            target,
            Properties::new(),
        )?;
    }
    // Last, so that the lock it may take holds what the check verifies.
    let mut test = block
        .as_ref()
        .zip(test)
        .map(|test| record_test::record_test(batch, &id, test, ran_at.as_deref()))
        .transpose()?;
    let mut unset = unset_nulled(batch, names::record::VERIFICATION, &id, nulled)?;
    if taken_off {
        unset.push(DOES_NOT_SHOW.to_string());
        unset.sort();
    }
    if let Some(test) = &mut test {
        test.reads = reads(&*batch, &id)?;
    }
    let record = batch
        .record(names::record::VERIFICATION, &id)?
        .ok_or_else(|| {
            Refused::Failure(format!("verification '{id}' vanished after its own create"))
        })?;
    Ok(Added {
        still_does_not_show: still_does_not_show(&record, said, recorded.as_deref()),
        record,
        drawn,
        verifies: targets.into_iter().map(|(_, id)| id).collect(),
        test,
        unset,
    })
}

/// `set_verification_status`'s arguments (reflow2's `VerificationStatusReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetVerificationStatus {
    #[serde(alias = "id", alias = "node_id")]
    pub verification_id: String,
    pub status: String,
    #[serde(default)]
    pub last_run_at: Option<String>,
    #[serde(default)]
    pub findings: Option<String>,
    /// What this run did not show. flo2-core's own argument (interface 10, section 11).
    #[serde(default)]
    pub does_not_show: Option<String>,
}

/// A check's run recorded: the record as stored, and the prose written under the earlier status.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusMoved {
    pub record: Record,
    /// reflow2's `prose_currency`.
    pub prose_currency: Option<ProseCurrency>,
    /// What the check still says it did not show, when the call recorded a passing run and said nothing of it.
    pub still_does_not_show: Option<String>,
}

/// Record a check's run (reflow2's `set_verification_status`): the status is always set; `last_run_at` and
/// `findings` only when given, so a check marked `failing` after a regression keeps the evidence that it ever ran.
/// Every other property is kept.
pub fn set_status(
    batch: &mut dyn Writer,
    args: SetVerificationStatus,
) -> Result<StatusMoved, Refused> {
    let id = args.verification_id;
    let prior = prior_status(&*batch, names::record::VERIFICATION, &id)?;
    if batch.record(names::record::VERIFICATION, &id)?.is_none() {
        return Err(Refused::Refusal(not_found(
            names::record::VERIFICATION,
            &id,
        )));
    }
    let recorded = args.status.clone();
    let mut set = Properties::from_iter([("status".to_string(), Value::String(args.status))]);
    for (field, value) in [
        ("last_run_at", args.last_run_at),
        ("findings", args.findings),
    ] {
        if let Some(v) = value {
            set.insert(field.into(), Value::String(v));
        }
    }
    batch.change_record(names::record::VERIFICATION, &id, set, &[])?;
    let said = args.does_not_show.is_some();
    put_does_not_show(batch, &id, args.does_not_show)?;
    ran(batch, &id, Some(&recorded))?;
    let record = batch
        .record(names::record::VERIFICATION, &id)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "the Verification '{id}' was written and is not there"
            ))
        })?;
    let prose_currency = prose_currency(&record.properties, prior.as_deref());
    Ok(StatusMoved {
        still_does_not_show: still_does_not_show(&record, said, Some(&recorded)),
        record,
        prose_currency,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};

    /// For the calls that record no test: what a check reads is not asked.
    fn unread(_: &dyn Reader, id: &str) -> Result<String, Refused> {
        panic!("what {id} reads was asked")
    }

    fn check(id: &str) -> AddVerification {
        AddVerification {
            id: id.into(),
            name: Some("Pump starts on call".into()),
            ..Default::default()
        }
    }

    #[test]
    fn a_new_check_lands_planned_and_draws_what_it_verifies_once() {
        let (d, _) = design();
        put(
            &d,
            "Capability",
            "cap:a",
            &[("name", "Start the pump"), ("description", "It starts.")],
        );
        let mut b = batch(&d);
        let mut a = check("ver:a");
        a.verifies = Some(vec![VerifyTarget {
            target_type: None,
            target_id: "cap:a".into(),
        }]);
        let added = add(&mut b, a.clone(), &[], &unread).unwrap();
        assert_eq!(
            added.record.properties["status"],
            Value::String("planned".into())
        );
        assert_eq!(added.drawn.drawn, vec!["ver:a VERIFIES cap:a".to_string()]);
        assert_eq!(added.verifies, vec!["cap:a".to_string()]);
        let again = add(&mut b, a, &[], &unread).unwrap();
        assert!(again.drawn.drawn.is_empty());
        assert_eq!(
            again.drawn.already_present,
            vec!["ver:a VERIFIES cap:a".to_string()]
        );
    }

    /// A run's outcome recorded marks the check as having answered, and so does the same run recorded again with
    /// the values the check already holds; a status that is no run's outcome marks nothing.
    #[test]
    fn a_run_recorded_marks_the_check_answered_and_the_same_values_again_move_the_time() {
        use crate::testing::answered;
        let (d, _) = design();
        let ver = names::record::VERIFICATION;
        let mut b = batch(&d);
        add(&mut b, check("ver:a"), &[], &unread).unwrap();
        assert_eq!(answered(&b, ver, "ver:a"), None, "planned: no run yet");
        let blocked = SetVerificationStatus {
            verification_id: "ver:a".into(),
            status: "blocked".into(),
            last_run_at: None,
            findings: None,
            does_not_show: None,
        };
        set_status(&mut b, blocked).unwrap();
        assert_eq!(answered(&b, ver, "ver:a"), None, "blocked: no verdict");
        b.commit().unwrap();

        let ran = || SetVerificationStatus {
            verification_id: "ver:a".into(),
            status: "passing".into(),
            last_run_at: Some("2026-12-17".into()),
            findings: Some("It held.".into()),
            does_not_show: None,
        };
        let mut b = batch(&d);
        set_status(&mut b, ran()).unwrap();
        let first = answered(&b, ver, "ver:a").expect("the run answered");
        assert_eq!(b.commit().unwrap().changes.entries.len(), 1);

        // The same run's values again: nothing of the check changes, and it answered again.
        let mut b = batch(&d);
        set_status(&mut b, ran()).unwrap();
        let second = answered(&b, ver, "ver:a").unwrap();
        assert!(second > first, "{second} after {first}");
        let receipt = b.commit().unwrap();
        assert!(receipt.committed, "the time is stored");
        assert!(receipt.changes.entries.is_empty(), "no property changed");

        // The same through `add_verification`, on a revise that states the run again; a failed run answers too.
        let mut b = batch(&d);
        let mut again = check("ver:a");
        again.status = Some("passing".into());
        again.last_run_at = Some("2026-12-17".into());
        again.findings = Some("It held.".into());
        add(&mut b, again, &[], &unread).unwrap();
        let third = answered(&b, ver, "ver:a").unwrap();
        assert!(third > second);
        assert!(b.commit().unwrap().changes.entries.is_empty());
        let mut b = batch(&d);
        let mut failed = ran();
        failed.status = "failing".into();
        set_status(&mut b, failed).unwrap();
        let fourth = answered(&b, ver, "ver:a").unwrap();
        assert!(fourth > third);
        b.commit().unwrap();

        // A revise that states no status leaves the time.
        let mut b = batch(&d);
        add(&mut b, check("ver:a"), &[], &unread).unwrap();
        assert_eq!(answered(&b, ver, "ver:a"), Some(fourth));
    }

    #[test]
    fn a_runs_findings_need_its_status_and_the_refusal_names_what_is_held() {
        let (d, _) = design();
        let mut b = batch(&d);
        let mut a = check("ver:a");
        a.status = Some("passing".into());
        a.last_run_at = Some("2026-12-01".into());
        add(&mut b, a, &[], &unread).unwrap();
        let mut again = check("ver:a");
        again.findings = Some("It held.".into());
        let words = refusal(add(&mut b, again, &[], &unread));
        assert!(
            words.contains("already holds `passing` from its run of 2026-12-01"),
            "{words}"
        );
        assert!(words.ends_with("Nothing was written."), "{words}");
    }

    #[test]
    fn a_status_move_keeps_the_last_run_and_its_findings_unless_given() {
        let (d, _) = design();
        let mut b = batch(&d);
        let mut a = check("ver:a");
        a.status = Some("passing".into());
        a.last_run_at = Some("2026-12-01".into());
        a.findings = Some("Started in 2 s.".into());
        add(&mut b, a, &[], &unread).unwrap();
        let moved = set_status(
            &mut b,
            SetVerificationStatus {
                verification_id: "ver:a".into(),
                status: "failing".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let p = &moved.record.properties;
        assert_eq!(p["status"], Value::String("failing".into()));
        assert_eq!(p["last_run_at"], Value::String("2026-12-01".into()));
        assert_eq!(p["findings"], Value::String("Started in 2 s.".into()));
        let words = refusal(set_status(
            &mut b,
            SetVerificationStatus {
                verification_id: "ver:none".into(),
                status: "passing".into(),
                ..Default::default()
            },
        ));
        assert!(
            words.starts_with("Node not found: Verification ver:none."),
            "{words}"
        );
    }
}
