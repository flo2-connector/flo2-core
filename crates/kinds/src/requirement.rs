//! The requirement unit (detailed design 6, section 2): the work of `add_requirement`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`add_requirement`) and
//! `service.rs` (`RequiredFields`), `settles.rs` (`gate`), and `crates/reflow2-core/src/failed_route.rs`
//! (`is_failed_route`). Build 1 of 8 carries the first write: a new requirement, its fields checked and written
//! through the batch. Build 3 adds the near-match check before the write and its way on by `distinct_from`
//! (choice K2; `common/near_match.rs`). What is not carried yet is refused in plain words, never dropped: revising
//! a requirement that exists (its earlier content is kept as a snapshot, choice K3), the owner's signature
//! (`approver`, `acted_at`), replacing an older requirement (`replaces`, whose ending is recorded as a change event
//! with a snapshot), and a failed route's fields. Each comes with build 4 of 8, "writing as reflow2 writes".

use graph::{Batch, Expect, GraphError, Properties, Reader as _, Record, Value};
use search::Search;
use serde::Deserialize;

use crate::common::near_match::{
    self, DISTINCT_FROM, JudgedDistinct, SearchFirst, as_indexed, judged_distinct,
    refuse_unless_deliberate,
};

/// The record type this unit writes.
pub const REQUIREMENT: &str = "Requirement";

/// The status a requirement lands at, and the one status that settles nothing.
pub const LANDING_STATUS: &str = "proposed";

/// The `statement_kind` a failed route carries (reflow2's `failed_route::FAILED_ROUTE`).
pub const FAILED_ROUTE: &str = "failed_route";

/// Whether a record's properties say it is a failed route (reflow2's `is_failed_route`).
pub fn is_failed_route(properties: &Properties) -> bool {
    properties.get("statement_kind").and_then(Value::as_str) == Some(FAILED_ROUTE)
}

/// The record a failed route was a route to, when `properties` are a failed route's and name one (what reflow2's
/// search hit carries as `route_to`).
pub fn route_to(properties: &Properties) -> Option<String> {
    is_failed_route(properties)
        .then(|| properties.get("route_to").and_then(Value::as_str))
        .flatten()
        .map(str::to_string)
}

/// `add_requirement`'s arguments, decoded after `tools` has checked them against the tool's
/// published description. `echo` is `callpath`'s and is taken out before this is decoded.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddRequirement {
    pub id: String,
    pub name: Option<String>,
    pub statement: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub concern: Option<String>,
    pub kind: Option<String>,
    pub source: Option<String>,
    pub provenance: Option<String>,
    pub statement_kind: Option<String>,
    pub taken_as_given: Option<bool>,
    pub claimed_by: Option<String>,
    pub source_reliability: Option<String>,
    pub information_credibility: Option<String>,
    pub reported_at: Option<String>,
    pub confidence: Option<String>,
    pub same_formula_as: Option<String>,
    pub variables: Option<Vec<String>>,
    pub silent_on: Option<Vec<String>>,
    pub fixes: Option<Vec<String>>,
    /// The records the writer read at the near-match check and judged a different thing (build 3).
    pub distinct_from: Option<Vec<String>>,
    // Not carried yet: refused when given.
    pub approver: Option<String>,
    pub acted_at: Option<String>,
    pub replaces: Option<Vec<String>>,
    pub route_to: Option<String>,
    pub fails_at: Option<String>,
    pub fails_at_step: Option<String>,
    pub fails_because: Option<String>,
    pub would_hold_if: Option<String>,
    pub route_rests_on: Option<Vec<String>>,
}

/// Why the unit did not write: a refusal in the tool's own words. Nothing was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The call is understood and is not done (shown as "bad arguments").
    Refusal(String),
    /// Something below failed.
    Failure(String),
}

impl From<GraphError> for Refused {
    fn from(e: GraphError) -> Self {
        match e {
            GraphError::Storage(_) | GraphError::RuleFailed { .. } | GraphError::Stopped => {
                Refused::Failure(e.to_string())
            }
            other => Refused::Refusal(other.to_string()),
        }
    }
}

/// What the unit wrote: the record as stored, read back through the batch, with the reply's named fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub record: Record,
    /// What the near-match check found, when it judged; a reply carries it only when it speaks.
    pub search_first: Option<SearchFirst>,
    /// The `distinct_from` judgement the record keeps, when one was given.
    pub judged_distinct: Option<JudgedDistinct>,
    /// Any rebuild of the text index the check's ask made, to be reported beside the answer.
    pub rebuilt: Vec<search::Rebuilt>,
}

/// The kind's own hint on a write, in reflow2's words.
pub const LOOP_HINT: &str = "loop: when this capture batch lands, run detect_gaps (detect-and-ask) — loop_status says what's owed";

/// Make a new requirement through `batch`, after the near-match check has searched `search` for what already
/// reads like it (choice K2).
pub fn add(batch: &mut Batch, search: &Search, args: AddRequirement) -> Result<Added, Refused> {
    not_carried_yet(&args)?;
    if let Some(status) = args.status.as_deref()
        && status != LANDING_STATUS
    {
        // reflow2's settle gate: `add_requirement` settles intent at any status but `proposed`, and
        // an unsigned settle is refused (`_meta["reflow2/settles"]` on the tool says so). reflow2's
        // words say to pass `approver`; this build does not carry the signature yet, so they say so.
        return Err(Refused::Refusal(
            "`add_requirement` will not record a Requirement past `proposed` with nobody's name on it, and \
             the owner's signature (`approver`) is not carried by this build of flo2-core yet: it comes with \
             build 4 of 8. Omit the status and let it land at the default; an agent may draft and recommend \
             without limit, but moving intent past its landing status is the owner's act. Nothing was written."
                .into(),
        ));
    }
    if batch.record(REQUIREMENT, &args.id)?.is_some() {
        return Err(Refused::Refusal(format!(
            "`add_requirement` was given the id of a Requirement that exists ('{}'): revising one is not \
             carried by this build of flo2-core yet. It comes with build 4 of 8, which keeps the earlier \
             content before a revise replaces it. Nothing was written.",
            args.id
        )));
    }
    let mut missing = Vec::new();
    if args.name.is_none() {
        missing.push("name");
    }
    if args.statement.is_none() {
        missing.push("statement");
    }
    if !missing.is_empty() {
        return Err(Refused::Refusal(required_to_create(
            REQUIREMENT,
            &args.id,
            &missing,
        )));
    }

    // The near-match check, before anything is written (choice K2). The new record is scored as reflow2's index
    // held it when reflow2 checked: its name and statement, which its constructor had written; the other fields
    // were written after the check.
    // Settled on the owner's word of 2026-12-07 (detailed design 6, section 3, step 2, as changed that day): only
    // these two are scored, as reflow2 0.105.0's `add_requirement` wrote them before its check and `claimed_by` and
    // a failed route's fields after it, though all of them are searched once written.
    let name = args.name.clone().unwrap_or_default();
    let statement = args.statement.clone().unwrap_or_default();
    let scored = Properties::from_iter([
        ("name".to_string(), Value::String(name.clone())),
        ("statement".to_string(), Value::String(statement.clone())),
    ]);
    let new = as_indexed(batch, REQUIREMENT, &args.id, &scored)?;
    let checked = near_match::search_first(batch, search, &new, &format!("{name} {statement}"))?;
    let distinct_from = args.distinct_from.clone().unwrap_or_default();
    // The refusal is reflow2's, word for word, and names three ways on. Of them this build carries `distinct_from`;
    // SHARPEN (a call with the existing id, a revise) and `replaces` are refused above in plain words until build 4
    // of 8, which keeps a revised or replaced record's earlier content as a snapshot (choice K3; reflow2's
    // `supersede.rs` and `temporal.rs` `record_change`). Settled on the owner's word of 2026-12-07: the words stay
    // reflow2's until then, and those two ways answer with that refusal.
    refuse_unless_deliberate(
        checked.found.as_ref(),
        &distinct_from,
        &[],
        &args.id,
        REQUIREMENT,
        args.statement_kind.is_some(),
        &[],
    )
    .map_err(Refused::Refusal)?;
    let judged = judged_distinct(batch, &args.id, &distinct_from)?;

    let mut props = Properties::new();
    let mut text = |name: &str, value: Option<String>| {
        if let Some(v) = value {
            props.insert(name.to_string(), Value::String(v));
        }
    };
    text("name", args.name);
    text("statement", args.statement);
    text("status", args.status);
    text("priority", args.priority);
    text("concern", args.concern);
    text("kind", args.kind);
    text("source", args.source);
    text("provenance", args.provenance);
    text("statement_kind", args.statement_kind);
    text("claimed_by", args.claimed_by);
    text("source_reliability", args.source_reliability);
    text("information_credibility", args.information_credibility);
    text("reported_at", args.reported_at);
    text("confidence", args.confidence);
    text("same_formula_as", args.same_formula_as);
    if let Some(b) = args.taken_as_given {
        props.insert("taken_as_given".into(), Value::Bool(b));
    }
    for (name, list) in [
        ("variables", args.variables),
        ("silent_on", args.silent_on),
        ("fixes", args.fixes),
    ] {
        if let Some(items) = list {
            props.insert(
                name.into(),
                Value::List(items.into_iter().map(Value::String).collect()),
            );
        }
    }

    // The judgement is kept on the record (reflow2's `keep_the_choice`, which wrote it just after the record).
    if let Some(j) = judged.as_ref().filter(|j| !j.recorded.is_empty()) {
        props.insert(
            DISTINCT_FROM.into(),
            Value::List(j.recorded.iter().cloned().map(Value::String).collect()),
        );
    }

    batch.put_record(REQUIREMENT, &args.id, props, Expect::New)?;
    let record = batch.record(REQUIREMENT, &args.id)?.ok_or_else(|| {
        Refused::Failure(format!(
            "the Requirement '{}' was written and is not there",
            args.id
        ))
    })?;
    Ok(Added {
        record,
        search_first: checked.found,
        judged_distinct: judged,
        rebuilt: checked.rebuilt,
    })
}

fn not_carried_yet(args: &AddRequirement) -> Result<(), Refused> {
    let given: Vec<&str> = [
        ("approver", args.approver.is_some()),
        ("acted_at", args.acted_at.is_some()),
        ("replaces", args.replaces.is_some()),
        ("route_to", args.route_to.is_some()),
        ("fails_at", args.fails_at.is_some()),
        ("fails_at_step", args.fails_at_step.is_some()),
        ("fails_because", args.fails_because.is_some()),
        ("would_hold_if", args.would_hold_if.is_some()),
        ("route_rests_on", args.route_rests_on.is_some()),
    ]
    .into_iter()
    .filter_map(|(name, given)| given.then_some(name))
    .collect();
    if given.is_empty() {
        return Ok(());
    }
    let named = given
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(", ");
    Err(Refused::Refusal(format!(
        "`add_requirement` was given {named}, which this build of flo2-core does not carry yet: the \
         owner's signature, replacing an older requirement (`replaces`) and a failed route's fields come \
         with build 4 of 8. Call it again without {}. Nothing was written.",
        if given.len() == 1 { "it" } else { "them" }
    )))
}

/// reflow2's refusal when a field required to create is missing (`RequiredFields::finish`).
pub fn required_to_create(node_type: &str, id: &str, missing: &[&str]) -> String {
    let named = missing
        .iter()
        .map(|f| format!("`{f}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let (verb, them) = if missing.len() == 1 {
        ("is", "it")
    } else {
        ("are", "them")
    };
    format!(
        "{named} {verb} required to CREATE {node_type} '{id}', and no such node exists yet to take \
         {them} from. These are optional only when REVISING a node that already \
         holds {them} — which is what lets you correct one field without \
         re-sending the others. If you meant to create this node, pass {named}; \
         if you meant to revise an existing one, check the id for a typo."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::{Design, WriterFacts};
    use std::time::Duration;

    fn design() -> Design {
        Design::in_memory("0123456789abcdef", "test").unwrap()
    }

    /// The design's text index, attached as `tools` attaches it.
    fn index(d: &Design) -> Search {
        let views = views::Views::register(d, crate::view_definitions()).unwrap();
        Search::attach(
            d,
            crate::search_definitions(),
            &search::IndexPlace::Memory,
            views,
        )
        .unwrap()
    }

    fn args(id: &str) -> AddRequirement {
        AddRequirement {
            id: id.into(),
            name: Some("A coding agent can read back what it wrote".into()),
            statement: Some("A requirement written by a coding agent is found again after the program restarts.".into()),
            ..Default::default()
        }
    }

    #[test]
    fn a_new_requirement_lands_at_proposed_with_the_schemas_defaults() {
        let d = design();
        let s = index(&d);
        let mut b = d
            .batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap();
        let added = add(&mut b, &s, args("req:a")).unwrap();
        b.commit().unwrap();
        let p = &added.record.properties;
        // reflow2 0.105.0's stored properties for the same call, captured on 2026-12-05.
        let keys: Vec<&str> = p.keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            [
                "lineage",
                "name",
                "priority",
                "provenance",
                "statement",
                "status"
            ]
        );
        assert_eq!(p["status"], Value::String("proposed".into()));
        assert_eq!(p["priority"], Value::String("medium".into()));
        assert_eq!(p["lineage"], Value::String("original".into()));
        assert_eq!(p["provenance"], Value::String("authored".into()));
        assert!(d.view().record(REQUIREMENT, "req:a").unwrap().is_some());
    }

    #[test]
    fn a_missing_name_is_refused_in_reflow2s_words_and_nothing_is_written() {
        let d = design();
        let s = index(&d);
        let mut b = d
            .batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap();
        let mut a = args("req:a");
        a.name = None;
        let Err(Refused::Refusal(words)) = add(&mut b, &s, a) else {
            panic!("not refused")
        };
        assert!(words.starts_with(
            "`name` is required to CREATE Requirement 'req:a', and no such node exists yet"
        ));
        assert!(b.record(REQUIREMENT, "req:a").unwrap().is_none());
    }

    #[test]
    fn a_status_past_proposed_without_the_owners_name_is_refused() {
        let d = design();
        let s = index(&d);
        let mut b = d
            .batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap();
        let mut a = args("req:a");
        a.status = Some("accepted".into());
        let Err(Refused::Refusal(words)) = add(&mut b, &s, a) else {
            panic!("not refused")
        };
        assert!(words.starts_with("`add_requirement` will not record a Requirement past `proposed` with nobody's name on it"));
    }

    #[test]
    fn what_build_1_does_not_carry_is_refused_not_dropped() {
        let d = design();
        let s = index(&d);
        let mut b = d
            .batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap();
        let mut a = args("req:a");
        a.approver = Some("who:someone".into());
        a.replaces = Some(vec!["req:old".into()]);
        let Err(Refused::Refusal(words)) = add(&mut b, &s, a) else {
            panic!("not refused")
        };
        assert!(words.contains("`approver`, `replaces`"), "{words}");
        assert!(b.record(REQUIREMENT, "req:a").unwrap().is_none());
    }

    #[test]
    fn an_existing_id_is_refused_until_a_revise_keeps_the_earlier_content() {
        let d = design();
        let s = index(&d);
        let mut b = d
            .batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap();
        add(&mut b, &s, args("req:a")).unwrap();
        let Err(Refused::Refusal(words)) = add(&mut b, &s, args("req:a")) else {
            panic!("not refused")
        };
        assert!(
            words.contains("revising one is not carried by this build"),
            "{words}"
        );
    }
}
