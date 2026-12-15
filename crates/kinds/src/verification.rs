//! The verification unit (detailed design 6, section 2): the work of `add_verification` and `set_verification_status`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/assure.rs` (`add_verification`,
//! `set_verification_status`), `service.rs` (`VerificationReq`, `VerifyTargetReq`, `VerificationStatusReq`) and
//! reflow2-core `verify.rs` (`add_verification`, `set_verification_status`, `verifies`). reflow2's order of checks is
//! kept; every one is made before anything is written (detailed design 6, section 3), so a refusal needs no undo.
//! `add_verification` runs no near-match check, as in reflow2.
//!
//! Not carried: `hypothesis_block`, whose reading needs the reasoning evaluator (decided 2026-12-03; interface 10,
//! section 8), so the argument is not offered. The kept-record rule (a computed check counts only through its kept
//! record) comes with build 5's checks, which are its first readers (the owner's word of 2026-12-10); here `computed`
//! is recorded and nothing more.

pub mod reconciled;

use graph::{Batch, Properties, Reader as _, Record, Value};
use schema::names;
use serde::Deserialize;

use crate::Refused;
use crate::common::drawn::Drawn;
use crate::common::fields::{
    list_of_names, not_found, refuse_nulled_required, required_text, required_to_create,
    revise_or_create, unset_nulled,
};
use crate::common::prose::{ProseCurrency, prior_status, prose_currency};
use crate::common::resolve::{Unresolved, resolve};

/// One thing a check verifies, for `add_verification`'s `verifies` (reflow2's `VerifyTargetReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyTarget {
    #[serde(default)]
    pub target_type: Option<String>,
    pub target_id: String,
}

/// `add_verification`'s arguments, decoded after `tools` has taken out the ones sent as null (reflow2's
/// `VerificationReq`, read through `Nullable`, without `hypothesis_block`).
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
}

/// What `add_verification` wrote: the check as stored, read back through the batch, with the reply's named fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub record: Record,
    /// The VERIFIES links the call drew and found, for `edges_drawn`.
    pub drawn: Drawn,
    /// The ids the call named in `verifies`, in its order, for the reply's `verifies`.
    pub verifies: Vec<String>,
    /// The fields a null unset.
    pub unset: Vec<String>,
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

fn resolved(batch: &Batch, given: Option<&str>, id: &str, field: &str) -> Result<String, Refused> {
    resolve(batch, given, id, field).map_err(|u| match u {
        Unresolved::Refusal(words) => Refused::Refusal(words),
        Unresolved::Failure(words) => Refused::Failure(words),
    })
}

/// Make or revise a check through `batch` (reflow2's `add_verification`). `nulled` names the arguments the call sent
/// as null.
pub fn add(batch: &mut Batch, args: AddVerification, nulled: &[String]) -> Result<Added, Refused> {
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

    revise_or_create(batch, names::record::VERIFICATION, &id, set)?;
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
    let unset = unset_nulled(batch, names::record::VERIFICATION, &id, nulled)?;
    let record = batch
        .record(names::record::VERIFICATION, &id)?
        .ok_or_else(|| {
            Refused::Failure(format!("verification '{id}' vanished after its own create"))
        })?;
    Ok(Added {
        record,
        drawn,
        verifies: targets.into_iter().map(|(_, id)| id).collect(),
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
}

/// A check's run recorded: the record as stored, and the prose written under the earlier status.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusMoved {
    pub record: Record,
    /// reflow2's `prose_currency`.
    pub prose_currency: Option<ProseCurrency>,
}

/// Record a check's run (reflow2's `set_verification_status`): the status is always set; `last_run_at` and
/// `findings` only when given, so a check marked `failing` after a regression keeps the evidence that it ever ran.
/// Every other property is kept.
pub fn set_status(batch: &mut Batch, args: SetVerificationStatus) -> Result<StatusMoved, Refused> {
    let id = args.verification_id;
    let prior = prior_status(&*batch, names::record::VERIFICATION, &id)?;
    if batch.record(names::record::VERIFICATION, &id)?.is_none() {
        return Err(Refused::Refusal(not_found(
            names::record::VERIFICATION,
            &id,
        )));
    }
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
    let record = batch
        .record(names::record::VERIFICATION, &id)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "the Verification '{id}' was written and is not there"
            ))
        })?;
    let prose_currency = prose_currency(&record.properties, prior.as_deref());
    Ok(StatusMoved {
        record,
        prose_currency,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};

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
        let added = add(&mut b, a.clone(), &[]).unwrap();
        assert_eq!(
            added.record.properties["status"],
            Value::String("planned".into())
        );
        assert_eq!(added.drawn.drawn, vec!["ver:a VERIFIES cap:a".to_string()]);
        assert_eq!(added.verifies, vec!["cap:a".to_string()]);
        let again = add(&mut b, a, &[]).unwrap();
        assert!(again.drawn.drawn.is_empty());
        assert_eq!(
            again.drawn.already_present,
            vec!["ver:a VERIFIES cap:a".to_string()]
        );
    }

    #[test]
    fn a_runs_findings_need_its_status_and_the_refusal_names_what_is_held() {
        let (d, _) = design();
        let mut b = batch(&d);
        let mut a = check("ver:a");
        a.status = Some("passing".into());
        a.last_run_at = Some("2026-12-01".into());
        add(&mut b, a, &[]).unwrap();
        let mut again = check("ver:a");
        again.findings = Some("It held.".into());
        let words = refusal(add(&mut b, again, &[]));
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
        add(&mut b, a, &[]).unwrap();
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
