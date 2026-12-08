//! The requirement unit (detailed design 6, section 2): the work of `add_requirement`, `set_requirement_status` and
//! `set_requirement_lineage`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`add_requirement`,
//! `failed_route_fields_must_fit`, `set_requirement_status`, `set_requirement_lineage`, `with_approval_note`) and
//! `service.rs` (`RequirementReq`, `RequirementStatusReq`, `RequirementLineageReq`, `with_source_note`), and from
//! `crates/reflow2-core/src/failed_route.rs` (`is_failed_route`, `failed_route_conflict`), `graph.rs`
//! (`set_requirement_lineage`) and `inference.rs` (`is_in_a_line_of_reasoning`). reflow2's order of steps is kept,
//! with the changes of detailed design 6, section 3: every argument is checked before anything is written, and the
//! near-match check scores a new requirement before it is written (choice K2), so a refusal needs no undo.
//!
//! Not carried, decided on 2026-12-03 with the reasoning evaluator: reflow2's watch on what a write refutes
//! (`watch_attacks`, `now_refuted`).

use graph::{Batch, GraphError, Properties, Reader as _, Record, Value};
use search::Search;
use serde::Deserialize;

use crate::common::drawn::Drawn;
use crate::common::fields::{
    NotUnset, list_of_names, not_found, refuse_nulled_required, required_text, required_to_create,
    revise_or_create, unset_nulled,
};
use crate::common::keep_prior::{Revision, preserve_prior, revision_of};
use crate::common::near_match::{
    self, JudgedDistinct, SearchFirst, Supersession, as_indexed, check_replaces, keep_the_choice,
    refuse_unless_deliberate,
};
use crate::common::owners_word::{
    Unsigned, approver_has_a_status_to_sign, approver_must_exist, gate, sign_as_approver,
    status_must_be_known,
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

/// `add_requirement`'s arguments, decoded after `tools` has checked them against the tool's published description
/// and taken out the ones sent as null (reflow2's `RequirementReq`, read through `Nullable`). `echo` is `callpath`'s
/// and is taken out before this is decoded.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddRequirement {
    pub id: String,
    pub name: Option<String>,
    pub statement: Option<String>,
    pub distinct_from: Option<Vec<String>>,
    pub replaces: Option<Vec<String>>,
    pub status: Option<String>,
    pub approver: Option<String>,
    pub acted_at: Option<String>,
    pub priority: Option<String>,
    pub concern: Option<String>,
    pub kind: Option<String>,
    pub source: Option<String>,
    pub provenance: Option<String>,
    pub claimed_by: Option<String>,
    pub taken_as_given: Option<bool>,
    pub statement_kind: Option<String>,
    pub source_reliability: Option<String>,
    pub information_credibility: Option<String>,
    pub reported_at: Option<String>,
    pub confidence: Option<String>,
    pub silent_on: Option<Vec<String>>,
    pub same_formula_as: Option<String>,
    pub variables: Option<Vec<String>>,
    pub fixes: Option<Vec<String>>,
    pub route_to: Option<String>,
    pub fails_at: Option<String>,
    pub fails_at_step: Option<String>,
    pub fails_because: Option<String>,
    pub route_rests_on: Option<Vec<String>>,
    pub would_hold_if: Option<String>,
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

impl From<NotUnset> for Refused {
    fn from(e: NotUnset) -> Self {
        match e {
            NotUnset::Refusal(words) => Refused::Refusal(words),
            NotUnset::Graph(e) => e.into(),
        }
    }
}

/// A check's answer: refused in its words, or a failure below.
fn checked(answer: Result<Result<(), String>, GraphError>) -> Result<(), Refused> {
    answer?.map_err(Refused::Refusal)
}

/// What the unit wrote: the record as stored, read back through the batch, with the reply's named fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub record: Record,
    /// The links the call drew and found, for `edges_drawn`.
    pub drawn: Drawn,
    /// Each record the call replaced.
    pub replaced: Vec<Supersession>,
    /// The `distinct_from` judgement the record keeps, when one was given.
    pub judged_distinct: Option<JudgedDistinct>,
    /// Why a named approver was not drawn.
    pub approver_not_drawn: Option<String>,
    /// That `source` does not count as citing, for a statement in a line of reasoning nothing documents.
    pub source_note: Option<String>,
    /// What the near-match check found, when it judged; a reply carries it only when it speaks.
    pub search_first: Option<SearchFirst>,
    /// What a revise moved, and where each earlier value is kept.
    pub revision: Option<Revision>,
    /// The fields a null unset.
    pub unset: Vec<String>,
    /// Any rebuild of the text index the check's ask made, to be reported beside the answer.
    pub rebuilt: Vec<search::Rebuilt>,
}

/// The kind's own hint on a write, in reflow2's words.
pub const LOOP_HINT: &str = "loop: when this capture batch lands, run detect_gaps (detect-and-ask) — loop_status says what's owed";

/// The failed route's own fields must fit the record (reflow2's `failed_route_fields_must_fit`), in its words.
fn failed_route_fields_must_fit<R: graph::Reader + ?Sized>(
    reader: &R,
    args: &AddRequirement,
    prior: Option<&Record>,
) -> Result<Result<(), String>, GraphError> {
    let was_one = prior.is_some_and(|r| is_failed_route(&r.properties));
    let will_be_one = match args.statement_kind.as_deref() {
        Some(k) => k == FAILED_ROUTE,
        None => was_one,
    };
    let given: Vec<&str> = [
        ("route_to", args.route_to.is_some()),
        ("fails_at", args.fails_at.is_some()),
        ("fails_at_step", args.fails_at_step.is_some()),
        ("fails_because", args.fails_because.is_some()),
        ("route_rests_on", args.route_rests_on.is_some()),
        ("would_hold_if", args.would_hold_if.is_some()),
    ]
    .into_iter()
    .filter_map(|(f, said)| said.then_some(f))
    .collect();
    if !will_be_one {
        if !given.is_empty() {
            return Ok(Err(format!(
                "{} belong to a FAILED ROUTE only: a statement of kind `failed_route`, a route that was tried and \
                 fails. Pass `statement_kind: failed_route` to record '{}' as one, or leave them out",
                given
                    .iter()
                    .map(|f| format!("`{f}`"))
                    .collect::<Vec<_>>()
                    .join(", "),
                args.id
            )));
        }
        return Ok(Ok(()));
    }
    if !was_one && let Some(why) = failed_route_conflict(reader, &args.id)? {
        return Ok(Err(why));
    }
    let mut named: Vec<(&str, &str)> = Vec::new();
    for (field, value) in [
        ("route_to", args.route_to.as_deref()),
        ("fails_at_step", args.fails_at_step.as_deref()),
    ] {
        if let Some(v) = value.map(str::trim).filter(|v| !v.is_empty()) {
            named.push((field, v));
        }
    }
    for v in args.route_rests_on.iter().flatten() {
        let v = v.trim();
        if !v.is_empty() {
            named.push(("route_rests_on", v));
        }
    }
    for (field, id) in named {
        if field == "route_to" && id == args.id {
            return Ok(Err(format!(
                "`route_to` names '{id}' itself: a failed route is a route TO another claim — the hole it tried to \
                 close"
            )));
        }
        if id != args.id && matches!(reader.record_by_id(id)?, graph::ById::Absent) {
            return Ok(Err(format!(
                "`{field}` names '{id}', which names no node in this design. A failed route's references must name \
                 records the design holds; check the id, or record that node first. Nothing was written"
            )));
        }
    }
    Ok(Ok(()))
}

/// Why a record that takes part in a line of reasoning cannot become a failed route (reflow2's
/// `failed_route_conflict`), read by its links.
fn failed_route_conflict<R: graph::Reader + ?Sized>(
    reader: &R,
    id: &str,
) -> Result<Option<String>, GraphError> {
    let mut parts = std::collections::BTreeSet::new();
    for l in reader.links_out(id, Some("PREMISE_OF"))? {
        parts.insert(format!("a premise of {}", l?.to));
    }
    for l in reader.links_in(id, Some("CONCLUDES"))? {
        parts.insert(format!("concluded by {}", l?.from));
    }
    for l in reader.links_out(id, Some("CONTRADICTS"))? {
        let l = l?;
        let alignment = l
            .properties
            .get("alignment")
            .and_then(Value::as_str)
            .unwrap_or("opposing");
        if alignment != "supporting" {
            parts.insert(format!("an objection to {}", l.to));
        }
    }
    if parts.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!(
        "'{id}' cannot become a failed route: it is {}. A failed route supports nothing and refutes nothing, so it \
         takes part in no step and objects to nothing. Record the failed route as a statement of its own (a new \
         id) with `route_to` naming the claim it was a route to, and leave '{id}' as it is",
        parts.into_iter().collect::<Vec<_>>().join(", ")
    )))
}

/// Whether `id` is in a line of reasoning (reflow2's `is_in_a_line_of_reasoning`): a step concludes it, it is a
/// premise of something, or it states its kind of statement or that it is taken as given.
fn in_a_line_of_reasoning<R: graph::Reader + ?Sized>(
    reader: &R,
    record: &Record,
) -> Result<bool, GraphError> {
    if reader
        .links_in(&record.id, Some("CONCLUDES"))?
        .next()
        .is_some()
        || reader
            .links_out(&record.id, Some("PREMISE_OF"))?
            .next()
            .is_some()
    {
        return Ok(true);
    }
    Ok(record.properties.contains_key("statement_kind")
        || record.properties.contains_key("taken_as_given"))
}

/// reflow2's `source_note`: `source` was passed, the record is in a line of reasoning, and nothing documents it.
fn source_note<R: graph::Reader + ?Sized>(
    reader: &R,
    record: &Record,
    source_given: bool,
) -> Result<Option<String>, GraphError> {
    if !source_given || !in_a_line_of_reasoning(reader, record)? {
        return Ok(None);
    }
    if reader
        .links_in(&record.id, Some("DOCUMENTS"))?
        .next()
        .is_some()
    {
        return Ok(None);
    }
    let id = &record.id;
    Ok(Some(format!(
        "`source` is kept as text and does not count as citing: `{id}` is cited only through an Artifact that \
         DOCUMENTS it. Register what was read (add_artifact, with its checksum, so it is pinned) and draw \
         `documents` from it to `{id}`; until then reasoning_report lists it as uncited."
    )))
}

/// Make or revise a requirement through `batch` (reflow2's `add_requirement`). `nulled` names the arguments the call
/// sent as null. A new requirement is first scored by the near-match check over `search` (choice K2).
pub fn add(
    batch: &mut Batch,
    search: &Search,
    args: AddRequirement,
    nulled: &[String],
) -> Result<Added, Refused> {
    let tool = "add_requirement";
    let id = args.id.clone();
    status_must_be_known(tool, REQUIREMENT, args.status.as_deref()).map_err(Refused::Refusal)?;
    let not_drawn = approver_has_a_status_to_sign(
        args.status.as_deref(),
        args.approver.as_deref(),
        LANDING_STATUS,
    );
    let settles = args.status.as_deref().is_some_and(|s| s != LANDING_STATUS);
    gate(
        tool,
        settles,
        args.approver.as_deref(),
        "a Requirement past `proposed`",
        Unsigned::Refused,
    )
    .map_err(Refused::Refusal)?;
    checked(approver_must_exist(&*batch, args.approver.as_deref(), tool))?;
    let prior = batch.record(REQUIREMENT, &id)?;
    checked(failed_route_fields_must_fit(&*batch, &args, prior.as_ref()))?;
    let required = required_text(
        prior.as_ref(),
        &[
            ("name", args.name.as_deref()),
            ("statement", args.statement.as_deref()),
        ],
    );
    refuse_nulled_required(REQUIREMENT, &["name", "statement"], nulled)
        .map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        let missing: Vec<&str> = required.missing.iter().map(String::as_str).collect();
        return Err(Refused::Refusal(required_to_create(
            REQUIREMENT,
            &id,
            &missing,
        )));
    }
    let replaces = args.replaces.clone().unwrap_or_default();
    let distinct_from = args.distinct_from.clone().unwrap_or_default();
    checked(check_replaces(
        &*batch,
        REQUIREMENT,
        &id,
        &replaces,
        &distinct_from,
    ))?;
    let mut lists = Vec::new();
    for (field, list) in [
        ("variables", &args.variables),
        ("silent_on", &args.silent_on),
        ("fixes", &args.fixes),
        ("route_rests_on", &args.route_rests_on),
    ] {
        if let Some(items) = list {
            lists.push((
                field,
                list_of_names(field, items).map_err(Refused::Refusal)?,
            ));
        }
    }

    // The near-match check, before anything is written (choice K2), for a new requirement only: a revise is the
    // first way on, and reflow2 checked only a record that did not exist. The new record is scored as reflow2's index
    // held it when reflow2 checked: its name and statement, which its constructor had written; the other fields
    // were written after the check (owner's word of 2026-12-07; detailed design 6, section 3, step 2).
    let name = required.get("name").to_string();
    let statement = required.get("statement").to_string();
    let mut search_first = None;
    let mut rebuilt = Vec::new();
    if prior.is_none() {
        let scored = Properties::from_iter([
            ("name".to_string(), Value::String(name.clone())),
            ("statement".to_string(), Value::String(statement.clone())),
        ]);
        let new = as_indexed(batch, REQUIREMENT, &id, &scored)?;
        let found = near_match::search_first(batch, search, &new, &format!("{name} {statement}"))?;
        refuse_unless_deliberate(
            found.found.as_ref(),
            &distinct_from,
            &replaces,
            &id,
            REQUIREMENT,
            args.statement_kind.is_some(),
            &[],
        )
        .map_err(Refused::Refusal)?;
        search_first = found.found;
        rebuilt = found.rebuilt;
    }

    // The write: reflow2's core constructor merged the name and statement, then the status, then each optional
    // field the call said; here they are one revise-or-create put, which leaves the same record.
    let mut set = Properties::new();
    set.insert("name".into(), Value::String(name));
    set.insert("statement".into(), Value::String(statement));
    let source_given = args.source.is_some();
    for (field, value) in [
        ("status", args.status),
        ("priority", args.priority),
        ("concern", args.concern),
        ("kind", args.kind),
        ("source", args.source),
        ("provenance", args.provenance),
        ("statement_kind", args.statement_kind),
        ("claimed_by", args.claimed_by),
        ("source_reliability", args.source_reliability),
        ("information_credibility", args.information_credibility),
        ("reported_at", args.reported_at),
        ("confidence", args.confidence),
        ("same_formula_as", args.same_formula_as),
        ("route_to", args.route_to),
        ("fails_at", args.fails_at),
        ("fails_at_step", args.fails_at_step),
        ("fails_because", args.fails_because),
        ("would_hold_if", args.would_hold_if),
    ] {
        if let Some(v) = value {
            set.insert(field.into(), Value::String(v));
        }
    }
    if let Some(b) = args.taken_as_given {
        set.insert("taken_as_given".into(), Value::Bool(b));
    }
    for (field, value) in lists {
        set.insert(field.into(), value);
    }
    revise_or_create(batch, REQUIREMENT, &id, set)?;
    if not_drawn.is_none() {
        checked(sign_as_approver(
            batch,
            REQUIREMENT,
            &id,
            args.approver.as_deref(),
            args.acted_at.as_deref(),
        ))?;
    }
    let mut drawn = Drawn::default();
    let kept = keep_the_choice(
        batch,
        REQUIREMENT,
        &id,
        tool,
        &replaces,
        args.distinct_from.as_deref(),
        &mut drawn,
    )?;
    let unset = unset_nulled(batch, REQUIREMENT, &id, nulled)?;
    let record = batch.record(REQUIREMENT, &id)?.ok_or_else(|| {
        Refused::Failure(format!(
            "the Requirement '{id}' was written and is not there"
        ))
    })?;
    let revision = match &prior {
        Some(prior) => {
            preserve_prior(batch, prior, &record.properties)?;
            Some(revision_of(&*batch, prior, &record.properties)?)
        }
        None => None,
    };
    let source_note = source_note(&*batch, &record, source_given)?;
    Ok(Added {
        record,
        drawn,
        replaced: kept.replaced,
        judged_distinct: kept.judged,
        approver_not_drawn: not_drawn,
        source_note,
        search_first,
        revision,
        unset,
        rebuilt,
    })
}

/// `set_requirement_status`'s arguments (reflow2's `RequirementStatusReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetRequirementStatus {
    #[serde(alias = "id", alias = "node_id")]
    pub requirement_id: String,
    pub status: String,
    pub approver: Option<String>,
    pub acted_at: Option<String>,
}

/// A status moved: the record as stored, and the note when the move settles intent with nobody's name on it.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusMoved {
    pub record: Record,
    /// reflow2's `carries_nobodys_name`.
    pub carries_nobodys_name: Option<&'static str>,
}

/// Move a requirement's status (reflow2's `set_requirement_status`). A move past `proposed` with no approver is
/// written and carries a note, as reflow2 declares it; the approver, when named, is drawn whatever the status.
/// Every other property is kept, and nothing is snapshotted.
pub fn set_status(batch: &mut Batch, args: SetRequirementStatus) -> Result<StatusMoved, Refused> {
    let tool = "set_requirement_status";
    let id = args.requirement_id;
    checked(approver_must_exist(&*batch, args.approver.as_deref(), tool))?;
    let settles = args.status != LANDING_STATUS;
    let note = gate(
        tool,
        settles,
        args.approver.as_deref(),
        "a Requirement status past `proposed`",
        Unsigned::RecordedWithNote,
    )
    .map_err(Refused::Refusal)?;
    if batch.record(REQUIREMENT, &id)?.is_none() {
        return Err(Refused::Refusal(not_found(REQUIREMENT, &id)));
    }
    let set = Properties::from_iter([("status".to_string(), Value::String(args.status))]);
    batch.change_record(REQUIREMENT, &id, set, &[])?;
    checked(sign_as_approver(
        batch,
        REQUIREMENT,
        &id,
        args.approver.as_deref(),
        args.acted_at.as_deref(),
    ))?;
    let record = batch.record(REQUIREMENT, &id)?.ok_or_else(|| {
        Refused::Failure(format!(
            "the Requirement '{id}' was written and is not there"
        ))
    })?;
    Ok(StatusMoved {
        record,
        carries_nobodys_name: note,
    })
}

/// `set_requirement_lineage`'s arguments (reflow2's `RequirementLineageReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetRequirementLineage {
    #[serde(alias = "id", alias = "node_id")]
    pub requirement_id: String,
    pub lineage: String,
}

/// The lineages a requirement may state (reflow2's core `set_requirement_lineage`).
pub const LINEAGES: [&str; 3] = ["original", "decomposed", "derived"];

/// Set where a requirement came from (reflow2's `set_requirement_lineage`): one property, every other kept; no
/// link is drawn, no signature, no snapshot.
pub fn set_lineage(batch: &mut Batch, args: SetRequirementLineage) -> Result<Record, Refused> {
    let id = args.requirement_id;
    if !LINEAGES.contains(&args.lineage.as_str()) {
        return Err(Refused::Refusal(format!(
            "Validation error on Requirement.lineage: '{}' is not a requirement lineage (one of {})",
            args.lineage,
            LINEAGES.join(", ")
        )));
    }
    if batch.record(REQUIREMENT, &id)?.is_none() {
        return Err(Refused::Refusal(not_found(REQUIREMENT, &id)));
    }
    let set = Properties::from_iter([("lineage".to_string(), Value::String(args.lineage))]);
    batch.change_record(REQUIREMENT, &id, set, &[])?;
    batch.record(REQUIREMENT, &id)?.ok_or_else(|| {
        Refused::Failure(format!(
            "the Requirement '{id}' was written and is not there"
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::{Design, Expect, WriterFacts};
    use std::time::Duration;

    /// A design with its text index attached, as `tools` attaches it before the first commit, and one contributor.
    fn design() -> (Design, Search) {
        let d = Design::in_memory("0123456789abcdef", "test").unwrap();
        let views = views::Views::register(&d, crate::view_definitions()).unwrap();
        let s = Search::attach(
            &d,
            crate::search_definitions(),
            &search::IndexPlace::Memory,
            views,
        )
        .unwrap();
        let mut b = d
            .batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap();
        b.put_record(
            "Contributor",
            "who:owner",
            Properties::from_iter([("name".to_string(), Value::String("The Owner".into()))]),
            Expect::New,
        )
        .unwrap();
        b.commit().unwrap();
        (d, s)
    }

    fn args(id: &str) -> AddRequirement {
        AddRequirement {
            id: id.into(),
            name: Some("A coding agent can read back what it wrote".into()),
            statement: Some("A requirement written by a coding agent is found again after the program restarts.".into()),
            ..Default::default()
        }
    }

    fn batch(d: &Design) -> Batch {
        d.batch(Duration::from_secs(1), WriterFacts::nobody("test"))
            .unwrap()
    }

    fn refusal(r: Result<impl std::fmt::Debug, Refused>) -> String {
        match r {
            Err(Refused::Refusal(words)) => words,
            other => panic!("not refused: {other:?}"),
        }
    }

    #[test]
    fn a_new_requirement_lands_at_proposed_with_the_schemas_defaults() {
        let (d, s) = design();
        let mut b = batch(&d);
        let added = add(&mut b, &s, args("req:a"), &[]).unwrap();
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
        assert!(added.revision.is_none());
        assert!(d.view().record(REQUIREMENT, "req:a").unwrap().is_some());
    }

    #[test]
    fn a_missing_name_is_refused_in_reflow2s_words_and_nothing_is_written() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("req:a");
        a.name = None;
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(words.starts_with(
            "`name` is required to CREATE Requirement 'req:a', and no such node exists yet"
        ));
        assert!(b.record(REQUIREMENT, "req:a").unwrap().is_none());
    }

    #[test]
    fn a_status_past_proposed_without_the_owners_name_is_refused_and_with_it_is_signed() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("req:a");
        a.status = Some("accepted".into());
        let words = refusal(add(&mut b, &s, a.clone(), &[]));
        assert!(words.starts_with(
            "`add_requirement` will not record a Requirement past `proposed` with nobody's name on it: pass \
             `approver`"
        ));
        a.approver = Some("The Owner".into());
        let words = refusal(add(&mut b, &s, a.clone(), &[]));
        assert!(
            words.starts_with(
                "`add_requirement`: no Contributor has the id `The Owner` in this design, so nothing was written. \
                 `The Owner` is the display name of Contributor `who:owner`"
            ),
            "{words}"
        );
        a.approver = Some("who:owner".into());
        a.acted_at = Some("2026-12-08".into());
        let added = add(&mut b, &s, a, &[]).unwrap();
        assert_eq!(
            added.record.properties["status"],
            Value::String("accepted".into())
        );
        let sig = b
            .link("AUTHORED_BY", "req:a", "who:owner")
            .unwrap()
            .unwrap();
        assert_eq!(
            sig.properties["roles"],
            Value::List(vec![Value::String("approver".into())])
        );
        assert_eq!(
            sig.properties["approved_at"],
            Value::String("2026-12-08".into())
        );
        assert!(
            added.drawn.is_empty(),
            "the signature is not named in edges_drawn"
        );
    }

    #[test]
    fn an_approver_with_no_status_to_sign_is_not_drawn_and_the_reply_says_why() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("req:a");
        a.approver = Some("who:owner".into());
        let added = add(&mut b, &s, a, &[]).unwrap();
        assert_eq!(
            added.approver_not_drawn.as_deref(),
            Some(
                "`approver` was NOT drawn: it is the owner's signature on the status a call stores past \
                 `proposed`, and this call sets no `status`, so there was nothing for it to sign. Pass the \
                 `status` the owner chose with it to record their word."
            )
        );
        assert!(
            b.link("AUTHORED_BY", "req:a", "who:owner")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_revise_keeps_the_other_fields_and_the_earlier_content_and_says_what_moved() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("req:a");
        a.source = Some("a user".into());
        add(&mut b, &s, a, &[]).unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let revise = AddRequirement {
            id: "req:a".into(),
            statement: Some("Found again after a restart.".into()),
            ..Default::default()
        };
        let added = add(&mut b, &s, revise, &[]).unwrap();
        let p = &added.record.properties;
        assert_eq!(
            p["name"],
            Value::String("A coding agent can read back what it wrote".into())
        );
        assert_eq!(p["source"], Value::String("a user".into()));
        let rev = added.revision.expect("a revise says what moved");
        assert_eq!(rev.replaced.len(), 1);
        assert_eq!(rev.replaced[0].field, "statement");
        assert_eq!(
            rev.prior_state_preserved_in.as_deref(),
            Some("snap:epoch:preserved-on-write:req:a")
        );
        assert!(
            added.search_first.is_none(),
            "a revise is not near-match checked"
        );
    }

    #[test]
    fn a_null_unsets_an_optional_field_and_is_refused_on_a_required_one() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("req:a");
        a.source = Some("a user".into());
        add(&mut b, &s, a, &[]).unwrap();
        let revise = AddRequirement {
            id: "req:a".into(),
            ..Default::default()
        };
        let added = add(&mut b, &s, revise.clone(), &["source".into()]).unwrap();
        assert_eq!(added.unset, ["source"]);
        assert!(!added.record.properties.contains_key("source"));
        let words = refusal(add(&mut b, &s, revise, &["name".into()]));
        assert!(words.starts_with("`name` is REQUIRED on Requirement and cannot be unset"));
    }

    #[test]
    fn replacing_a_requirement_records_its_ending_and_leaves_its_status() {
        let (d, s) = design();
        let mut b = batch(&d);
        add(&mut b, &s, args("req:old"), &[]).unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let mut a = args("req:new");
        a.replaces = Some(vec!["req:old".into(), "req:old".into()]);
        let added = add(&mut b, &s, a, &[]).unwrap();
        assert_eq!(added.drawn.drawn, ["req:new OBSOLETES req:old"]);
        let r = &added.replaced[0];
        assert_eq!(added.replaced.len(), 1, "each record replaced once");
        assert_eq!(
            r.change_event.as_deref(),
            Some("chg:replaced:req:old:by:req:new")
        );
        assert_eq!(
            r.snapshot.as_deref(),
            Some("snap:epoch:preserved-on-write:req:old")
        );
        assert!(
            r.standing
                .starts_with("req:old still stands `proposed` and still counts")
        );
        let chg = b
            .record("ChangeEvent", "chg:replaced:req:old:by:req:new")
            .unwrap()
            .unwrap();
        assert_eq!(
            chg.properties["change_type"],
            Value::String("deprecation".into())
        );
        let changed = b
            .link("CHANGED", "chg:replaced:req:old:by:req:new", "req:old")
            .unwrap()
            .unwrap();
        assert_eq!(
            changed.properties["action"],
            Value::String("removed".into())
        );
        let old = b.record(REQUIREMENT, "req:old").unwrap().unwrap();
        assert_eq!(old.properties["status"], Value::String("proposed".into()));

        let words = refusal(add(
            &mut b,
            &s,
            AddRequirement {
                replaces: Some(vec!["who:owner".into()]),
                ..args("req:third")
            },
            &[],
        ));
        assert!(words.starts_with(
            "Validation error on Requirement.replaces: `who:owner` is a Contributor and a Requirement replaces only \
             a Requirement"
        ));
    }

    #[test]
    fn a_failed_routes_fields_belong_to_a_failed_route_only() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("req:a");
        a.fails_at = Some("the third case".into());
        let words = refusal(add(&mut b, &s, a.clone(), &[]));
        assert_eq!(
            words,
            "`fails_at` belong to a FAILED ROUTE only: a statement of kind `failed_route`, a route that was tried \
             and fails. Pass `statement_kind: failed_route` to record 'req:a' as one, or leave them out"
        );
        a.statement_kind = Some(FAILED_ROUTE.into());
        a.route_to = Some("req:nothing".into());
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(
            words
                .starts_with("`route_to` names 'req:nothing', which names no node in this design.")
        );
    }

    #[test]
    fn a_status_move_keeps_every_other_field_and_a_settle_with_nobodys_name_carries_a_note() {
        let (d, s) = design();
        let mut b = batch(&d);
        add(&mut b, &s, args("req:a"), &[]).unwrap();
        let moved = set_status(
            &mut b,
            SetRequirementStatus {
                requirement_id: "req:a".into(),
                status: "accepted".into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            moved.record.properties["status"],
            Value::String("accepted".into())
        );
        assert_eq!(
            moved.carries_nobodys_name,
            Some(crate::common::owners_word::NOBODYS_NAME)
        );
        let moved = set_status(
            &mut b,
            SetRequirementStatus {
                requirement_id: "req:a".into(),
                status: "proposed".into(),
                approver: Some("who:owner".into()),
                acted_at: None,
            },
        )
        .unwrap();
        assert!(moved.carries_nobodys_name.is_none());
        assert!(
            b.link("AUTHORED_BY", "req:a", "who:owner")
                .unwrap()
                .is_some(),
            "drawn whatever the status, as reflow2 draws it"
        );
        let words = refusal(set_status(
            &mut b,
            SetRequirementStatus {
                requirement_id: "req:none".into(),
                status: "accepted".into(),
                approver: Some("who:owner".into()),
                acted_at: None,
            },
        ));
        assert!(words.starts_with(
            "Node not found: Requirement req:none. IF YOU ISSUED THIS IN THE SAME PARALLEL BATCH"
        ));
    }

    #[test]
    fn a_lineage_is_one_property_and_an_unknown_one_is_refused() {
        let (d, s) = design();
        let mut b = batch(&d);
        add(&mut b, &s, args("req:a"), &[]).unwrap();
        let r = set_lineage(
            &mut b,
            SetRequirementLineage {
                requirement_id: "req:a".into(),
                lineage: "derived".into(),
            },
        )
        .unwrap();
        assert_eq!(r.properties["lineage"], Value::String("derived".into()));
        assert_eq!(r.properties["status"], Value::String("proposed".into()));
        let words = refusal(set_lineage(
            &mut b,
            SetRequirementLineage {
                requirement_id: "req:a".into(),
                lineage: "borrowed".into(),
            },
        ));
        assert_eq!(
            words,
            "Validation error on Requirement.lineage: 'borrowed' is not a requirement lineage (one of original, \
             decomposed, derived)"
        );
    }
}
