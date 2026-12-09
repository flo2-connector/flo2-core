//! `add_decision`: record a decision, or revise one, with the links it is nearly always followed by (detailed design
//! 6, section 3, "A constructor").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`add_decision`, `hole_fields_must_fit`,
//! `decision_landing_hint`), `crates/reflow2-mcp/src/service.rs` (`DecisionReq`, `NamedAuthorReq`,
//! `DocumentedByReq`, `call_can_give_the_owners_word`) and `crates/reflow2-core/src/artifact.rs` (`documents`), in
//! reflow2's words and the order its refusals come in. As in detailed design 6, section 3, every check is made before
//! anything is written: reflow2 wrote the decision and then undid it when the near-match check refused, and a kind it
//! did not know, or a signature in someone else's name, was refused after the write (its call unit discarded it).
//!
//! Three things differ. A `related_to` link into another design is written unchecked (choice K5). reflow2's
//! refutation watch is not carried (the reasoning rules, section 5). And by interface 10's rule 7 the landing hint
//! names `ask_question` only once it is served. reflow2 also asked, before the first write, whether an approver
//! named behind a gateway is the caller; here the signature rule refuses that at the signature's put, and since a
//! refused call writes nothing, only the words differ ("on '{id}'"). That is reachable only when hosted (build 7).

use serde::Deserialize;

use graph::{Batch, GraphError, Properties, Reader, Record, Value};
use search::Search;

use crate::common::drawn::Drawn;
use crate::common::fields::{
    not_found, refuse_nulled_required, required_text, required_to_create, revise_or_create,
    unset_nulled,
};
use crate::common::keep_prior::{Revision, preserve_prior, revision_of};
use crate::common::near_match::{
    JudgedDistinct, SearchFirst, Supersession, as_indexed, check_replaces, keep_the_choice,
    refuse_unless_deliberate, search_first,
};
use crate::common::owners_word::{
    Unsigned, approver_has_a_status_to_sign, approver_must_exist, authored_by, gate,
    settles_intent, sign_as_approver, status_must_be_known,
};
use crate::common::prose::{
    AbsorbedMarkup, NameStillReadsOpen, absorbed_markup, name_still_reads_open,
};
use crate::typed_links::review::{ReviewLink, across, goes_across, local, relate};
use crate::{Refused, checked};

use super::DECISION;

/// What closing a proof hole does to the claim it serves (reflow2's `search_map::CLOSING_IT`).
pub const CLOSING_IT: [&str; 3] = ["closes", "narrows", "restates"];

/// A decision's kinds (reflow2's `add_decision` `KINDS`).
pub const KINDS: [&str; 2] = ["exploratory", "choice"];

/// `add_decision`'s arguments (reflow2's `DecisionReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddDecision {
    pub id: String,
    pub name: Option<String>,
    pub decision: Option<String>,
    pub rationale: Option<String>,
    pub distinct_from: Option<Vec<String>>,
    pub replaces: Option<Vec<String>>,
    pub kind: Option<String>,
    pub related_to: Option<Vec<ReviewLink>>,
    pub no_relation_note: Option<String>,
    pub status: Option<String>,
    pub approver: Option<String>,
    pub acted_at: Option<String>,
    pub hole: Option<String>,
    pub serves: Option<String>,
    pub closing_it: Option<String>,
    pub authored_by: Option<Vec<NamedAuthor>>,
    pub documented_by: Option<Vec<DocumentedBy>>,
}

/// One author named on a constructor (reflow2's `NamedAuthorReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedAuthor {
    pub contributor_id: String,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub acted_at: Option<String>,
}

/// One artifact that documents the record (reflow2's `DocumentedByReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentedBy {
    pub artifact_id: String,
    #[serde(default)]
    pub doc_kind: Option<String>,
}

/// What `add_decision` wrote, and its reply's notes.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionAdded {
    pub record: Record,
    pub drawn: Drawn,
    pub replaced: Vec<Supersession>,
    pub judged_distinct: Option<JudgedDistinct>,
    pub approver_not_drawn: Option<String>,
    pub search_first: Option<SearchFirst>,
    pub revision: Option<Revision>,
    pub unset: Vec<String>,
    pub rebuilt: Vec<search::Rebuilt>,
    /// The status the decision landed at, for the landing hint.
    pub landed: Option<String>,
    /// Whether this call could give the owner's word, for the landing hint.
    pub owner_can_settle: bool,
    pub name_still_reads_open: Option<NameStillReadsOpen>,
    pub absorbed_markup: Option<AbsorbedMarkup>,
}

fn given(v: Option<&str>) -> Option<String> {
    v.map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
}

/// A proof hole's three fields must fit (reflow2's `hole_fields_must_fit`), in its words.
fn hole_fields_must_fit<R: Reader + ?Sized>(
    reader: &R,
    args: &AddDecision,
    prior: Option<&Record>,
    nulled: &[String],
) -> Result<Result<(), String>, GraphError> {
    let stored = |k: &str| {
        prior
            .and_then(|r| r.properties.get(k))
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let serves = given(args.serves.as_deref()).or_else(|| {
        if nulled.iter().any(|n| n == "serves") {
            None
        } else {
            stored("serves")
        }
    });
    // A null `hole` still falls back to the stored one, as in reflow2.
    let hole = given(args.hole.as_deref()).or_else(|| stored("hole"));
    let id = &args.id;
    if let Some(c) = args.closing_it.as_deref() {
        if !CLOSING_IT.contains(&c) {
            return Ok(Err(format!(
                "`closing_it` is `{c}`, and it says what closing a proof hole does to the claim it serves: one of \
                 `closes` (a premise that finishes a route to it), `narrows` (a special case or a class ruled out, \
                 which cannot close it) or `restates` (an equivalent form). Leave it out when nobody can say: \
                 unsaid reads unsaid. Nothing was written"
            )));
        }
        if serves.is_none() {
            return Ok(Err(format!(
                "`closing_it: {c}` says what closing '{id}' does to the claim it serves, and it names none: pass \
                 `serves` with that claim's id (or the decision point of the hole above it). The target's own hole \
                 serves nothing and leaves `closing_it` out. Nothing was written"
            )));
        }
    }
    for (field, v) in [
        ("hole", given(args.hole.as_deref())),
        ("serves", given(args.serves.as_deref())),
    ] {
        let Some(v) = v else { continue };
        if v == *id {
            return Ok(Err(format!(
                "`{field}` names '{id}' itself: a hole's decision point names the claim it is the hole for and the \
                 claim it serves, never itself. Nothing was written"
            )));
        }
        if matches!(reader.record_by_id(&v)?, graph::ById::Absent) {
            return Ok(Err(format!(
                "`{field}` names '{v}', which names no node in this design. Record that claim first, or check the \
                 id. Nothing was written"
            )));
        }
    }
    if let (Some(h), Some(sv)) = (&hole, &serves)
        && h == sv
    {
        return Ok(Err(format!(
            "`serves` and `hole` both name '{h}': a hole serves a claim ABOVE it, never the claim it is the hole \
             for. Nothing was written"
        )));
    }
    Ok(Ok(()))
}

/// Whether this call can give the design owner's word (reflow2's `call_can_give_the_owners_word`): with no writer
/// named, on a person's own machine, it can; a writer named can when the design names no owner, or names them.
/// Advisory: nothing is refused on it.
fn owner_can_settle(batch: &Batch) -> Result<bool, GraphError> {
    let Some(who) = given(batch.writer_facts().writes_for.as_deref()) else {
        return Ok(true);
    };
    let mut owners = Vec::new();
    for project in batch.records_of_type("Project")? {
        for link in batch.links_out(&project?.id, Some("OWNED_BY"))? {
            owners.push(link?.to);
        }
    }
    Ok(owners.is_empty()
        || owners
            .iter()
            .any(|o| *o == who || who.ends_with(&format!(":{o}"))))
}

/// Where the decision landed, as the reply's `loop_hint` says it (reflow2's `decision_landing_hint`). By
/// interface 10's rule 7 the first names `ask_question` only when it is served.
pub fn landing_hint(
    status: Option<&str>,
    owner_can_settle: bool,
    ask_question_served: bool,
) -> String {
    match status {
        None | Some("proposed") if !owner_can_settle => format!(
            "loop: a Decision lands `proposed` — settling it is the owner's word, and this call was made for nobody \
             who owns this design: it is a question for the owner, not your next call{}",
            if ask_question_served {
                " (ask_question puts it to them)"
            } else {
                ""
            }
        ),
        None | Some("proposed") => {
            "loop: a Decision lands `proposed` — only the owner's word moves it (set_decision_status)".to_string()
        }
        Some("accepted") => "loop: this Decision stands `accepted` — it reads back as what was decided; link what \
                             it shapes with governed_by"
            .to_string(),
        Some("deferred") => "loop: this Decision stands `deferred` — set aside by the owner's word, so it counts \
                             as no debt until someone takes it up"
            .to_string(),
        Some("contested") => "loop: this Decision stands `contested` — kept open on purpose by the owner's word: \
                              both sides stay on the record, no verdict is owed, and it counts as no debt; govern \
                              each side of the dispute by it (governed_by)"
            .to_string(),
        Some(other) => format!(
            "loop: this Decision stands `{other}` — retired rather than settled; say what replaced it (OBSOLETES / \
             EVOLVES_INTO) so a reader can follow the road"
        ),
    }
}

/// Draw `artifact DOCUMENTS` the decision, keeping a stored `doc_kind` the entry leaves out (reflow2's core
/// `documents`).
fn documents(batch: &mut Batch, id: &str, d: &DocumentedBy) -> Result<(), Refused> {
    if batch.record("Artifact", &d.artifact_id)?.is_none() {
        return Err(Refused::Refusal(not_found("Artifact", &d.artifact_id)));
    }
    let mut props = batch
        .link("DOCUMENTS", &d.artifact_id, id)?
        .map(|l| l.properties)
        .unwrap_or_default();
    if let Some(k) = &d.doc_kind {
        props.insert("doc_kind".into(), Value::String(k.clone()));
    }
    batch.put_link("DOCUMENTS", "Artifact", &d.artifact_id, DECISION, id, props)?;
    Ok(())
}

/// Record or revise a decision (reflow2's `add_decision`), in the design whose id is `this_design`.
pub fn add(
    batch: &mut Batch,
    search: &Search,
    this_design: &str,
    args: AddDecision,
    nulled: &[String],
) -> Result<DecisionAdded, Refused> {
    let tool = "add_decision";
    // `authored_by` and `documented_by` are arguments, not properties: a null for either is none, never an unset.
    let nulled: Vec<String> = nulled
        .iter()
        .filter(|f| *f != "authored_by" && *f != "documented_by")
        .cloned()
        .collect();
    let id = args.id.clone();
    status_must_be_known(tool, DECISION, args.status.as_deref()).map_err(Refused::Refusal)?;
    let not_drawn =
        approver_has_a_status_to_sign(args.status.as_deref(), args.approver.as_deref(), "proposed");
    let settles = args.status.as_deref().is_some_and(|s| {
        let p = Properties::from_iter([("status".to_string(), Value::String(s.to_string()))]);
        settles_intent(DECISION, &p)
    });
    gate(
        tool,
        settles,
        args.approver.as_deref(),
        "a Decision past `proposed`",
        Unsigned::Refused,
    )
    .map_err(Refused::Refusal)?;
    checked(approver_must_exist(&*batch, args.approver.as_deref(), tool))?;
    let prior = batch.record(DECISION, &id)?;
    checked(hole_fields_must_fit(
        &*batch,
        &args,
        prior.as_ref(),
        &nulled,
    ))?;
    let required = required_text(
        prior.as_ref(),
        &[
            ("name", args.name.as_deref()),
            ("decision", args.decision.as_deref()),
        ],
    );
    refuse_nulled_required(DECISION, &["name", "decision"], &nulled).map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        let missing: Vec<&str> = required.missing.iter().map(String::as_str).collect();
        return Err(Refused::Refusal(required_to_create(
            DECISION, &id, &missing,
        )));
    }
    let replaces = args.replaces.clone().unwrap_or_default();
    let distinct_from = args.distinct_from.clone().unwrap_or_default();
    checked(check_replaces(
        &*batch,
        DECISION,
        &id,
        &replaces,
        &distinct_from,
    ))?;
    let name = required.get("name").to_string();
    let decision = required.get("decision").to_string();
    let mut set = Properties::new();
    set.insert("name".into(), Value::String(name.clone()));
    set.insert("decision".into(), Value::String(decision.clone()));
    for (field, value) in [
        ("rationale", &args.rationale),
        ("hole", &args.hole),
        ("serves", &args.serves),
        ("closing_it", &args.closing_it),
    ] {
        if let Some(v) = value {
            set.insert(field.into(), Value::String(v.clone()));
        }
    }
    let schema = schema::the_schema();
    for (field, v) in &set {
        if let Some(refusal) = schema.check_value(DECISION, field, v) {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }
    if let Some(kind) = args.kind.as_deref() {
        if !KINDS.contains(&kind) {
            return Err(Refused::Refusal(format!(
                "kind must be one of {KINDS:?} — `exploratory` for an idea being turned over, `choice` for a \
                 decision somebody faced. OMITTING IT IS ALSO VALID and means nobody said, which is a third state \
                 rather than a synonym for `choice`; got `{kind}`"
            )));
        }
        set.insert("kind".into(), Value::String(kind.to_string()));
    }

    // The near-match check, for a new decision only, scored as reflow2's index held the decision when it checked:
    // everything above had been written.
    let mut search_first_found = None;
    let mut rebuilt = Vec::new();
    if prior.is_none() {
        let new = as_indexed(batch, DECISION, &id, &set)?;
        let found = search_first(batch, search, &new, &format!("{name} {decision}"))?;
        let declared: Vec<&str> = args
            .related_to
            .iter()
            .flatten()
            .map(|r| r.other_id.as_str())
            .collect();
        refuse_unless_deliberate(
            found.found.as_ref(),
            &distinct_from,
            &replaces,
            &id,
            DECISION,
            false,
            &declared,
        )
        .map_err(Refused::Refusal)?;
        let near = found
            .found
            .as_ref()
            .is_some_and(|f| !f.near_matches.is_empty());
        let exploratory = args.kind.as_deref() == Some("exploratory");
        if exploratory && near && args.related_to.is_none() && args.no_relation_note.is_none() {
            let listed = found
                .found
                .iter()
                .flat_map(|f| f.near_matches.iter())
                .map(|m| format!("  {} ({}) — {}", m.node_id, m.node_type, m.name))
                .collect::<Vec<_>>()
                .join("\n");
            return Err(Refused::Refusal(format!(
                "You have read these to decide they are not DUPLICATES. Say whether any is RELATED, in this same \
                 call — the judgement is the deliberate act, and it is lost if it waits for a second one:\n\n\
                 {listed}\n\nTWO WAYS ON, both complete answers. DRAW THEM — pass `related_to` with the relations \
                 you judged real, each carrying its `evidence`. Or SAY NOTHING WAS — pass `no_relation_note` with \
                 what you looked at and why none of these is honestly related.\n\n🛑 NEVER INVENT A RELATION TO GET \
                 PAST THIS. A false neighbour is worse than a missing one, because anything searching by \
                 neighbourhood repeats it forever; the note is the honest route and is not the weaker one. An idea \
                 nothing resembles is never asked this at all."
            )));
        }
        search_first_found = found.found;
        rebuilt = found.rebuilt;
    }

    revise_or_create(batch, DECISION, &id, set)?;
    let mut drawn = Drawn::default();
    if args.related_to.is_some() || args.no_relation_note.is_some() {
        // Links into another design first, then this design's, as reflow2 put them.
        let (far, near): (Vec<ReviewLink>, Vec<ReviewLink>) = args
            .related_to
            .clone()
            .unwrap_or_default()
            .into_iter()
            .partition(goes_across);
        let mut links = Vec::new();
        for l in far {
            links.push(across(batch, this_design, l)?);
        }
        for l in near {
            links.push(local(batch, l)?);
        }
        let outcome = relate(
            batch,
            DECISION,
            &id,
            &links,
            args.no_relation_note.as_deref(),
        )?;
        drawn.drawn = outcome.drawn;
        drawn.already_present = outcome.already_present;
    }
    // The status given is the status stored, after every link, whether or not it settles.
    if let Some(status) = args.status.as_deref() {
        let status =
            Properties::from_iter([("status".to_string(), Value::String(status.to_string()))]);
        revise_or_create(batch, DECISION, &id, status)?;
    }
    if not_drawn.is_none() {
        checked(sign_as_approver(
            batch,
            DECISION,
            &id,
            args.approver.as_deref(),
            args.acted_at.as_deref(),
        ))?;
    }
    for a in args.authored_by.iter().flatten() {
        let present = batch.link("AUTHORED_BY", &id, &a.contributor_id)?.is_some();
        checked(authored_by(
            batch,
            DECISION,
            &id,
            &a.contributor_id,
            a.role.as_deref().unwrap_or("author"),
            a.acted_at.as_deref(),
        ))?;
        if present {
            drawn.found(&id, "AUTHORED_BY", &a.contributor_id);
        } else {
            drawn.drew(&id, "AUTHORED_BY", &a.contributor_id);
        }
    }
    for d in args.documented_by.iter().flatten() {
        let present = batch.link("DOCUMENTS", &d.artifact_id, &id)?.is_some();
        documents(batch, &id, d)?;
        if present {
            drawn.found(&d.artifact_id, "DOCUMENTS", &id);
        } else {
            drawn.drew(&d.artifact_id, "DOCUMENTS", &id);
        }
    }
    let kept = keep_the_choice(
        batch,
        DECISION,
        &id,
        tool,
        &replaces,
        args.distinct_from.as_deref(),
        &mut drawn,
    )?;
    let unset = unset_nulled(batch, DECISION, &id, &nulled)?;
    let record = batch.record(DECISION, &id)?.ok_or_else(|| {
        Refused::Failure(format!("the Decision '{id}' was written and is not there"))
    })?;
    let revision = match &prior {
        Some(prior) => {
            preserve_prior(batch, prior, &record.properties)?;
            Some(revision_of(&*batch, prior, &record.properties)?)
        }
        None => None,
    };
    let landed = record
        .properties
        .get("status")
        .and_then(Value::as_str)
        .map(str::to_string);
    let name_open = name_still_reads_open(
        record.properties.get("name").and_then(Value::as_str),
        landed.as_deref(),
    );
    Ok(DecisionAdded {
        owner_can_settle: owner_can_settle(batch)?,
        name_still_reads_open: name_open,
        absorbed_markup: absorbed_markup(&[
            ("name", Some(&name)),
            ("decision", Some(&decision)),
            ("rationale", args.rationale.as_deref()),
        ]),
        landed,
        record,
        drawn,
        replaced: kept.replaced,
        judged_distinct: kept.judged,
        approver_not_drawn: not_drawn,
        search_first: search_first_found,
        revision,
        unset,
        rebuilt,
    })
}
