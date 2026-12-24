//! The finding unit (detailed design 6, section 2): the work of `record_finding`, a dated finding about one record.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/temporal_tools.rs` (`record_finding`) and `service.rs`
//! (`RecordFindingReq`). reflow2's order of checks is kept, and every one is made before anything is written (detailed
//! design 6, section 3), the cause's included. The subject's link (HAS_TEMPORAL_FACT) is the twin of `subject_id`, so
//! `graph` draws it with the record, and moves it when the subject changes, as reflow2's store does.
//!
//! Two differences, each decided (detailed design 6, choices K7 and K8): a `search_round` finding is refused, since
//! its reading comes from the proof-search map, which is not carried; and a cause that is not there is refused in
//! words that say nothing was written, where reflow2 says the finding was written and the call wrote nothing. A
//! finding's `steps` are checked against the names flo2-core serves by the handler in `tools`, before this unit is
//! asked (choice S4; the owner's word of 2026-12-10), and come here checked.

use graph::{Properties, Record, Value, Writer};
use schema::names;
use serde::Deserialize;

use crate::Refused;
use crate::common::drawn::Drawn;
use crate::common::fields::{
    refuse_nulled_required, required_text, required_to_create, revise_or_create, unset_nulled,
};
use crate::common::resolve::{Unresolved, resolve};

/// The `fact_type` of a round of a proof search, which is not recorded here (choice K7).
pub(crate) const SEARCH_ROUND: &str = "search_round";

/// `record_finding`'s arguments, decoded after `tools` has taken out the ones sent as null (reflow2's
/// `RecordFindingReq`, read through `Nullable`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordFinding {
    pub id: String,
    #[serde(alias = "subject", alias = "target_id")]
    pub subject_id: String,
    #[serde(default, alias = "subject_type", alias = "target_type")]
    pub node_type: Option<String>,
    #[serde(default)]
    pub statement: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub fact_type: Option<String>,
    #[serde(default)]
    pub basis: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub confidence: Option<f64>,
    #[serde(default, alias = "as_of")]
    pub valid_from: Option<String>,
    #[serde(default)]
    pub valid_to: Option<String>,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub caused_by: Option<String>,
    #[serde(default)]
    pub caused_by_type: Option<String>,
    #[serde(default)]
    pub cause_evidence: Option<String>,
    /// The steps, already checked against the names flo2-core serves, trimmed and each once.
    #[serde(default)]
    pub steps: Option<Vec<String>>,
}

/// What `record_finding` wrote: the finding as stored, read back through the batch, with the reply's named fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Recorded {
    pub record: Record,
    /// The subject: its id and type.
    pub subject: (String, String),
    /// The cause, when one was named: its id and type.
    pub caused_by: Option<(String, String)>,
    /// The subject's and the cause's links, drawn or already there, for `edges_drawn`.
    pub drawn: Drawn,
    /// The fields a null unset.
    pub unset: Vec<String>,
}

/// The refusal of a `search_round` finding (choice K7).
pub(crate) fn no_search_round() -> String {
    format!(
        "`{SEARCH_ROUND}` findings are not recorded here: when a round of a proof search ends, reflow2 writes how \
         each claim on the path to the target reads, from its proof-search map, and flo2-core does not carry that \
         map. Nothing was written."
    )
}

/// The refusal of a cause that is not there (choice K8: reflow2 says the finding was written, and nothing was).
pub(crate) fn cause_not_found(cause_type: &str, cause_id: &str) -> String {
    format!(
        "cause not found: {cause_type} {cause_id:?}. Nothing was written, neither the finding nor its CAUSES edge. \
         Re-send with an id that resolves."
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

fn text_of<'a>(record: Option<&'a Record>, field: &str) -> Option<&'a str> {
    record
        .and_then(|r| r.properties.get(field))
        .and_then(Value::as_str)
}

/// Make or revise a finding through `batch` (reflow2's `record_finding`). `nulled` names the arguments the call sent
/// as null.
pub fn record(
    batch: &mut dyn Writer,
    args: RecordFinding,
    nulled: &[String],
) -> Result<Recorded, Refused> {
    let id = args.id.clone();
    // A cause needs its evidence, and a finding is never its own cause.
    if args.caused_by.is_some()
        && args
            .cause_evidence
            .as_deref()
            .unwrap_or("")
            .trim()
            .is_empty()
    {
        return Err(Refused::Refusal(
            "`caused_by` needs `cause_evidence`: WHY that node is the cause, in a sentence. A CAUSES edge with no \
             evidence is an assertion the next reader can neither check nor overturn. Nothing was written."
                .into(),
        ));
    }
    if args.caused_by.as_deref() == Some(id.as_str()) {
        return Err(Refused::Refusal(format!(
            "`caused_by` names this finding itself ({id:?}): a finding cannot be its own cause, and CAUSES cannot \
             hold from a node to itself. Name the node whose behaviour caused what this finding records. Nothing \
             was written."
        )));
    }
    let prior = batch.record(names::record::TEMPORAL_FACT, &id)?;
    let required = required_text(
        prior.as_ref(),
        &[
            ("statement", args.statement.as_deref()),
            ("subject_id", Some(args.subject_id.as_str())),
        ],
    );
    // The defaults are a create's, never a revise's: on a revise a field not passed keeps what is stored.
    let creating = prior.is_none();
    let fact_type = args
        .fact_type
        .clone()
        .or_else(|| creating.then(|| "finding".to_string()));
    let basis = args
        .basis
        .clone()
        .or_else(|| creating.then(|| "measured".to_string()));
    refuse_nulled_required(
        names::record::TEMPORAL_FACT,
        &["statement", "subject_id"],
        nulled,
    )
    .map_err(Refused::Refusal)?;
    // A round of a proof search (choice K7): a new one is refused, and so is anything that would write its reading.
    // A round already held (one brought in with a design) may still be revised otherwise.
    let stored_type = text_of(prior.as_ref(), "fact_type");
    let is_round = fact_type.as_deref().or(stored_type) == Some(SEARCH_ROUND);
    let value_touched = args.value.is_some() || nulled.iter().any(|f| f == "value");
    if is_round && (stored_type != Some(SEARCH_ROUND) || value_touched) {
        return Err(Refused::Refusal(no_search_round()));
    }
    if !required.missing.is_empty() {
        let missing: Vec<&str> = required.missing.iter().map(String::as_str).collect();
        return Err(Refused::Refusal(required_to_create(
            names::record::TEMPORAL_FACT,
            &id,
            &missing,
        )));
    }

    // The subject must be there: a finding about a record the design does not have is not a record.
    let subject_id = required.get("subject_id").to_string();
    let subject_type = resolved(batch, args.node_type.as_deref(), &subject_id, "node_type")?;
    if batch.record(&subject_type, &subject_id)?.is_none() {
        return Err(Refused::Refusal(format!(
            "subject not found: {subject_type} {subject_id:?}. A finding about a node the design does not have is \
             not a record. Nothing was written."
        )));
    }
    let cause = match args.caused_by.as_deref() {
        Some(cause_id) => {
            let cause_type = resolved(
                batch,
                args.caused_by_type.as_deref(),
                cause_id,
                "caused_by_type",
            )?;
            if batch.record(&cause_type, cause_id)?.is_none() {
                return Err(Refused::Refusal(cause_not_found(&cause_type, cause_id)));
            }
            Some((cause_id.to_string(), cause_type))
        }
        None => None,
    };

    let mut set = Properties::new();
    set.insert("subject_id".into(), Value::String(subject_id.clone()));
    set.insert(
        "statement".into(),
        Value::String(required.get("statement").into()),
    );
    let text = [
        ("name", args.name),
        ("fact_type", fact_type),
        ("basis", basis),
        ("valid_from", args.valid_from),
        ("valid_to", args.valid_to),
        ("value", args.value),
        ("source", args.source),
    ];
    for (field, value) in text {
        if let Some(v) = value {
            set.insert(field.into(), Value::String(v));
        }
    }
    if let Some(c) = args.confidence {
        set.insert("confidence".into(), Value::Float(c));
    }
    if let Some(steps) = args.steps {
        set.insert(
            "steps".into(),
            Value::List(steps.into_iter().map(Value::String).collect()),
        );
    }

    // The subject's link is read before the write: the record's `subject_id` draws it.
    let mut drawn = Drawn::default();
    drawn.classify(&*batch, &subject_id, names::link::HAS_TEMPORAL_FACT, &id)?;
    revise_or_create(batch, names::record::TEMPORAL_FACT, &id, set)?;
    if let Some((cause_id, cause_type)) = &cause {
        drawn.classify(&*batch, cause_id, names::link::CAUSES, &id)?;
        let evidence = args.cause_evidence.unwrap_or_default();
        batch.put_link(
            names::link::CAUSES,
            cause_type,
            cause_id,
            names::record::TEMPORAL_FACT,
            &id,
            Properties::from_iter([("evidence".to_string(), Value::String(evidence))]),
        )?;
    }
    let unset = unset_nulled(batch, names::record::TEMPORAL_FACT, &id, nulled)?;
    let record = batch
        .record(names::record::TEMPORAL_FACT, &id)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "the TemporalFact '{id}' was written and is not there"
            ))
        })?;
    Ok(Recorded {
        record,
        subject: (subject_id, subject_type),
        caused_by: cause,
        drawn,
        unset,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;
    use graph::stand_in::StandInDesign;

    fn finding(id: &str) -> RecordFinding {
        RecordFinding {
            id: id.into(),
            subject_id: "comp:a".into(),
            statement: Some("The pump drew 3 A at start.".into()),
            ..Default::default()
        }
    }

    fn a_component(d: &StandInDesign) {
        put(
            d,
            "Component",
            "comp:a",
            &[("name", "The pump"), ("purpose", "It pumps.")],
        );
    }

    #[test]
    fn a_new_finding_takes_its_defaults_and_its_subject_carries_it() {
        let (d, _) = design();
        a_component(&d);
        let mut b = batch(&d);
        let recorded = record(&mut b, finding("fact:a"), &[]).unwrap();
        let p = &recorded.record.properties;
        assert_eq!(p["fact_type"], Value::String("finding".into()));
        assert_eq!(p["basis"], Value::String("measured".into()));
        assert_eq!(
            recorded.drawn.drawn,
            vec!["comp:a HAS_TEMPORAL_FACT fact:a".to_string()]
        );
        assert!(
            b.link("HAS_TEMPORAL_FACT", "comp:a", "fact:a")
                .unwrap()
                .is_some()
        );
        // A revise naming neither default keeps what is stored.
        let mut a = finding("fact:a");
        a.fact_type = Some("defect".into());
        record(&mut b, a, &[]).unwrap();
        let mut again = finding("fact:a");
        again.statement = None;
        let kept = record(&mut b, again, &[]).unwrap();
        assert_eq!(
            kept.record.properties["fact_type"],
            Value::String("defect".into())
        );
        assert_eq!(
            kept.drawn.already_present,
            vec!["comp:a HAS_TEMPORAL_FACT fact:a".to_string()]
        );
    }

    #[test]
    fn a_cause_needs_evidence_must_be_there_and_is_never_the_finding_itself() {
        let (d, _) = design();
        a_component(&d);
        let mut b = batch(&d);
        let mut a = finding("fact:a");
        a.caused_by = Some("comp:a".into());
        assert!(
            refusal(record(&mut b, a.clone(), &[]))
                .starts_with("`caused_by` needs `cause_evidence`")
        );
        a.caused_by = Some("fact:a".into());
        a.cause_evidence = Some("Itself.".into());
        assert!(
            refusal(record(&mut b, a.clone(), &[]))
                .starts_with("`caused_by` names this finding itself")
        );
        a.caused_by = Some("comp:none".into());
        a.caused_by_type = Some("Component".into());
        assert_eq!(
            refusal(record(&mut b, a.clone(), &[])),
            cause_not_found("Component", "comp:none")
        );
        assert!(
            b.record(names::record::TEMPORAL_FACT, "fact:a")
                .unwrap()
                .is_none(),
            "nothing was written"
        );
        a.caused_by = Some("comp:a".into());
        let recorded = record(&mut b, a, &[]).unwrap();
        assert_eq!(
            recorded.caused_by,
            Some(("comp:a".into(), "Component".into()))
        );
        let link = b.link("CAUSES", "comp:a", "fact:a").unwrap().unwrap();
        assert_eq!(link.properties["evidence"], Value::String("Itself.".into()));
    }

    #[test]
    fn a_search_round_is_refused_and_a_subject_must_be_there() {
        let (d, _) = design();
        a_component(&d);
        let mut b = batch(&d);
        let mut a = finding("fact:a");
        a.fact_type = Some(SEARCH_ROUND.into());
        assert_eq!(refusal(record(&mut b, a, &[])), no_search_round());
        let mut a = finding("fact:a");
        a.subject_id = "comp:a".into();
        a.node_type = Some("Capability".into());
        assert!(
            refusal(record(&mut b, a, &[]))
                .starts_with("subject not found: Capability \"comp:a\".")
        );
    }
}
