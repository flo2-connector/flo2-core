//! The typed link tools `draw_edges` runs that flo2-core does not serve on their own: each one's arguments and body
//! (detailed design 6, section 2, the unit "typed links and their review").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs`, `assure.rs`, `operate_tools.rs`,
//! `temporal_tools.rs` and `built.rs` (each `<tool>_on`, the one body the tool and `draw_edges` both run), their
//! request types in `service.rs`, and reflow2-core `graph.rs`, `verify.rs`, `operate.rs`, `temporal.rs` and
//! `artifact.rs`. Each keeps reflow2's order of steps and its words. Most keep what a link already holds and lay the
//! call's values over it (reflow2's `draw_edge_keeping`); `imposes`, `operates_in`, `pin_at_epoch` and `precedes`
//! write the link as given, as reflow2's `create_edge` does. The link's own checks (its ends, their types, a property
//! naming nothing) are `graph`'s, and the unit's registered rules run on every link put here.
//!
//! Each argument type keeps reflow2's name (`AllocateReq` …), so a refusal of arguments that are not an object reads
//! as reflow2's does. `satisfies` and `depends_on` answer the link; what the claim named in its `argued_by` reads is put
//! beside it by the handler, once every item is drawn (`checks::reports::reasoning`).

use schema::names;
use std::collections::BTreeSet;

use serde::Deserialize;

use graph::{Link, Properties, Reader, Value, Writer};

use super::govern::resolved;
use crate::Refused;
use crate::common::drawn::Drawn;
use crate::common::fields::not_found;
use crate::common::owners_word;
use crate::common::resolve::{Unresolved, resolve_or};
use crate::constraint::{Target, draw_constrains, finite};
use crate::requirement::{SetRequirementLineage, set_lineage};

/// What one of these tools answers, before `tools` shapes it as reflow2's reply.
#[derive(Debug, Clone, PartialEq)]
pub enum Linked {
    /// The link as stored (reflow2's `EdgeDto`).
    Link(Link),
    /// `complies_with`: the element, its type, the rule, and whether compliance was shown.
    Complies {
        element: String,
        element_type: String,
        rule: String,
        verified: bool,
    },
    /// `imposes`: the environment and the rule.
    Imposes { environment: String, rule: String },
    /// `operates_in`: the project and the environment.
    OperatesIn {
        project: String,
        environment: String,
    },
    /// `pin_at_epoch`: the record and the epoch it is pinned to.
    Pinned { pinned: String, at_epoch: String },
    /// `precedes`: the earlier epoch and the later.
    Precedes { earlier: String, later: String },
    /// `violates_rule`: the element and the rule; the claim is a proposal until a check settles it.
    Violates { element: String, rule: String },
    /// `move_component` and `contain_component`: what the move did.
    Moved(super::spine::Moved),
    /// `part_of_flow`: the step's own link, and its links to the parts and joins named, drawn or already there.
    Step { link: Link, edges: Drawn },
    /// `schedule_for`: the item, the moment it is scheduled for, and the claim's modality.
    Scheduled {
        item: String,
        target: String,
        modality: String,
    },
}

fn text(value: &Option<String>) -> Option<Value> {
    value.clone().map(Value::String)
}

/// The link from `from` to `to`, as stored.
fn stored<R: Reader + ?Sized>(
    reader: &R,
    link_type: &str,
    from: &str,
    to: &str,
) -> Result<Link, Refused> {
    reader.link(link_type, from, to)?.ok_or_else(|| {
        Refused::Failure(format!(
            "the {link_type} from '{from}' to '{to}' was not stored"
        ))
    })
}

/// Draw a link keeping every property it already holds, with the given ones laid over them (reflow2's
/// `draw_edge_keeping`).
fn keeping(
    batch: &mut dyn Writer,
    link_type: &str,
    (from_type, from): (&str, &str),
    (to_type, to): (&str, &str),
    given: &[(&str, Option<Value>)],
) -> Result<Link, Refused> {
    let mut properties = batch
        .link(link_type, from, to)?
        .map(|l| l.properties)
        .unwrap_or_default();
    for (key, value) in given {
        if let Some(v) = value {
            properties.insert((*key).to_string(), v.clone());
        }
    }
    batch.put_link(link_type, from_type, from, to_type, to, properties)?;
    stored(batch, link_type, from, to)
}

/// Write a link with no properties of its own, as given (reflow2's `create_edge`).
fn plain(
    batch: &mut dyn Writer,
    link_type: &str,
    (from_type, from): (&str, &str),
    (to_type, to): (&str, &str),
) -> Result<(), Refused> {
    batch.put_link(link_type, from_type, from, to_type, to, Properties::new())?;
    Ok(())
}

/// reflow2's `resolve_node_type_or`: the type given, the one type holding the id, or `default` when none does.
fn resolved_or<R: Reader + ?Sized>(
    reader: &R,
    given: Option<&str>,
    id: &str,
    field: &str,
    default: &str,
) -> Result<String, Refused> {
    resolve_or(reader, given, id, field, default).map_err(|u| match u {
        Unresolved::Refusal(words) => Refused::Refusal(words),
        Unresolved::Failure(words) => Refused::Failure(words),
    })
}

/// `allocate`'s arguments: a Capability ALLOCATED_TO a Component.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct AllocateReq", deny_unknown_fields)]
pub struct Allocate {
    #[serde(alias = "capability_id", alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "component_id")]
    pub to_id: String,
}

/// `Capability ALLOCATED_TO Component`.
pub fn allocate(batch: &mut dyn Writer, a: Allocate) -> Result<Linked, Refused> {
    keeping(
        batch,
        names::link::ALLOCATED_TO,
        (names::record::CAPABILITY, &a.from_id),
        (names::record::COMPONENT, &a.to_id),
        &[],
    )
    .map(Linked::Link)
}

/// `answers`' arguments: a design record that ANSWERS a Question.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct AnswersReq", deny_unknown_fields)]
pub struct Answers {
    #[serde(default, alias = "node_type")]
    pub from_type: Option<String>,
    #[serde(alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "to_id")]
    pub question_id: String,
    #[serde(default)]
    pub note: Option<String>,
}

/// A design record ANSWERS a Question, with how.
pub fn answers(batch: &mut dyn Writer, a: Answers) -> Result<Linked, Refused> {
    let from_type = resolved(&*batch, a.from_type.as_deref(), &a.from_id, "from_type")?;
    keeping(
        batch,
        names::link::ANSWERS,
        (&from_type, &a.from_id),
        (names::record::QUESTION, &a.question_id),
        &[("note", text(&a.note))],
    )
    .map(Linked::Link)
}

/// `calibrated_against`'s arguments: a value fitted to a piece of evidence.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct CalibratedAgainstReq", deny_unknown_fields)]
pub struct CalibratedAgainst {
    #[serde(default, alias = "node_type")]
    pub from_type: Option<String>,
    #[serde(alias = "node_id")]
    pub from_id: String,
    #[serde(default, alias = "to_type")]
    pub evidence_type: Option<String>,
    #[serde(alias = "to_id")]
    pub evidence_id: String,
    pub note: Option<String>,
    pub calibrated_at: Option<String>,
}

/// A value was FITTED to a piece of evidence, so that evidence does not count as its validation. The evidence's
/// type is resolved first, then the value's.
pub fn calibrated_against(batch: &mut dyn Writer, a: CalibratedAgainst) -> Result<Linked, Refused> {
    let evidence_type = resolved(
        &*batch,
        a.evidence_type.as_deref(),
        &a.evidence_id,
        "evidence_type",
    )?;
    let from_type = resolved(&*batch, a.from_type.as_deref(), &a.from_id, "from_type")?;
    keeping(
        batch,
        names::link::CALIBRATED_AGAINST,
        (&from_type, &a.from_id),
        (&evidence_type, &a.evidence_id),
        &[
            ("note", text(&a.note)),
            ("calibrated_at", text(&a.calibrated_at)),
        ],
    )
    .map(Linked::Link)
}

/// `complies_with`'s arguments: an element that COMPLIES_WITH an environment rule.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct CompliesWithReq", deny_unknown_fields)]
pub struct CompliesWith {
    #[serde(alias = "node_id", alias = "from_id")]
    pub element_id: String,
    #[serde(default, alias = "node_type", alias = "from_type")]
    pub element_type: Option<String>,
    #[serde(alias = "to_id")]
    pub rule_id: String,
    #[serde(default)]
    pub verified: Option<bool>,
    #[serde(default)]
    pub evidence: Option<String>,
}

/// An element COMPLIES_WITH an environment rule; `verified` only when given.
pub fn complies_with(batch: &mut dyn Writer, a: CompliesWith) -> Result<Linked, Refused> {
    let element_type = resolved(
        &*batch,
        a.element_type.as_deref(),
        &a.element_id,
        "element_type",
    )?;
    keeping(
        batch,
        names::link::COMPLIES_WITH,
        (&element_type, &a.element_id),
        (names::record::ENVIRONMENT_RULE, &a.rule_id),
        &[
            ("evidence", text(&a.evidence)),
            ("verified", a.verified.map(Value::Bool)),
        ],
    )?;
    Ok(Linked::Complies {
        element: a.element_id,
        element_type,
        rule: a.rule_id,
        verified: a.verified.unwrap_or(false),
    })
}

/// `constrains`' arguments: a Constraint (or a DesignRule) that CONSTRAINS a record, with what the record adds.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct ConstrainsReq", deny_unknown_fields)]
pub struct Constrains {
    #[serde(alias = "from_id", alias = "node_id")]
    pub constraint_id: String,
    #[serde(default, alias = "from_type")]
    pub constraint_type: Option<String>,
    #[serde(default, alias = "to_type")]
    pub target_type: Option<String>,
    #[serde(alias = "to_id")]
    pub target_id: String,
    #[serde(default)]
    pub contribution: Option<f64>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub basis: Option<String>,
    #[serde(default)]
    pub measured_at: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// A Constraint (a DesignRule when the id says so) CONSTRAINS a record, drawn as `add_constraint` draws each of its
/// targets: the target's type is resolved first, then the source's, and a contribution must be a finite number.
pub fn constrains(batch: &mut dyn Writer, a: Constrains) -> Result<Linked, Refused> {
    let target_type = resolved(
        &*batch,
        a.target_type.as_deref(),
        &a.target_id,
        "target_type",
    )?;
    let constraint_type = resolved_or(
        &*batch,
        a.constraint_type.as_deref(),
        &a.constraint_id,
        "constraint_type",
        names::record::CONSTRAINT,
    )?;
    finite(a.contribution)?;
    let target = Target {
        target_id: a.target_id,
        target_type: None,
        contribution: a.contribution,
        unit: a.unit,
        source: a.source,
        basis: a.basis,
        measured_at: a.measured_at,
        note: a.note,
    };
    draw_constrains(
        batch,
        (&constraint_type, &a.constraint_id),
        &target_type,
        &target,
    )?;
    stored(
        &*batch,
        names::link::CONSTRAINS,
        &a.constraint_id,
        &target.target_id,
    )
    .map(Linked::Link)
}

/// `consumes`' arguments: a record that CONSUMES an Interface.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct ConsumesReq", deny_unknown_fields)]
pub struct Consumes {
    #[serde(alias = "component_id", alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "interface_id")]
    pub to_id: String,
    #[serde(default)]
    pub from_type: Option<String>,
}

/// A consumer (a Component unless the id says otherwise) CONSUMES an Interface.
pub fn consumes(batch: &mut dyn Writer, a: Consumes) -> Result<Linked, Refused> {
    let consumer_type = resolved_or(
        &*batch,
        a.from_type.as_deref(),
        &a.from_id,
        "from_type",
        names::record::COMPONENT,
    )?;
    keeping(
        batch,
        names::link::CONSUMES,
        (&consumer_type, &a.from_id),
        (names::record::INTERFACE, &a.to_id),
        &[],
    )
    .map(Linked::Link)
}

/// `contains`' arguments: a Project that CONTAINS a record, or a Component that CONTAINS a Component.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct ContainsReq", deny_unknown_fields)]
pub struct Contains {
    #[serde(alias = "from_id", alias = "node_id")]
    pub project_id: String,
    #[serde(default, alias = "to_type")]
    pub child_type: Option<String>,
    #[serde(alias = "to_id")]
    pub child_id: String,
}

/// A Project CONTAINS a record. A Component in the holder's place holds a Component, by `contain_component`'s own body,
/// so the part stands in one place whichever name was sent; reflow2 answers that there is no Project of that id.
pub fn contains(batch: &mut dyn Writer, a: Contains) -> Result<Linked, Refused> {
    let child_type = resolved(&*batch, a.child_type.as_deref(), &a.child_id, "child_type")?;
    let holder_is_a_part = batch
        .record(names::record::PROJECT, &a.project_id)?
        .is_none()
        && batch
            .record(names::record::COMPONENT, &a.project_id)?
            .is_some();
    if holder_is_a_part {
        if child_type != names::record::COMPONENT {
            return Err(Refused::Refusal(format!(
                "'{holder}' is a Component, and '{child}' is a {child_type}: a `contains` item puts a Component inside a \
                 Component, or any record under the Project. For what a part does, send an `allocate` item from the \
                 Capability to the part; for another record a part may hold, use `create_edges` with edge_type \
                 \"CONTAINS\".",
                holder = a.project_id,
                child = a.child_id,
            )));
        }
        return super::spine::contain_component(
            batch,
            super::spine::ContainComponent {
                from_id: a.project_id,
                to_id: a.child_id,
            },
        )
        .map(Linked::Moved);
    }
    keeping(
        batch,
        names::link::CONTAINS,
        (names::record::PROJECT, &a.project_id),
        (&child_type, &a.child_id),
        &[],
    )
    .map(Linked::Link)
}

/// `decomposes`' arguments: a requirement that DECOMPOSES its parent.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct DecomposesReq", deny_unknown_fields)]
pub struct Decomposes {
    /// The piece. reflow2 0.105.0 reads `parent_id` here and `child_id` below, so a call that used those names recorded
    /// the whole as a piece of its piece; each is read as what it says (the owner's word of 2026-12-23).
    #[serde(alias = "child_id", alias = "node_id")]
    pub from_id: String,
    /// The whole.
    #[serde(alias = "parent_id")]
    pub to_id: String,
}

fn decomposition_refusal(message: String) -> Refused {
    Refused::Refusal(format!(
        "Validation error on Requirement.DECOMPOSES: {message}"
    ))
}

/// A requirement DECOMPOSES its parent (reflow2's `decomposes`; the child is `from_id`). It never decomposes itself
/// and never sits above its own parent; either end may be a reference to another design's requirement, and a
/// requirement this design holds is marked `decomposed`.
pub fn decomposes(batch: &mut dyn Writer, a: Decomposes) -> Result<Linked, Refused> {
    let (child, parent) = (a.from_id.as_str(), a.to_id.as_str());
    if child == parent {
        return Err(decomposition_refusal(format!(
            "'{child}' cannot decompose itself"
        )));
    }
    // Walk the parent's own ancestry; if the child is up there, this link would close a loop.
    let mut seen = BTreeSet::new();
    let mut frontier = vec![parent.to_string()];
    while let Some(id) = frontier.pop() {
        if id == child {
            return Err(decomposition_refusal(format!(
                "'{child}' already sits above '{parent}', so this would make the decomposition circular — a tree \
                 with no leaves can never roll up"
            )));
        }
        if !seen.insert(id.clone()) {
            continue;
        }
        for link in batch.links_out(&id, Some(names::link::DECOMPOSES))? {
            frontier.push(link?.to);
        }
    }
    let end_type = |id: &str| -> Result<&'static str, Refused> {
        Ok(
            if batch.record(names::record::RESOURCE, id)?.is_some()
                && batch.record(names::record::REQUIREMENT, id)?.is_none()
            {
                names::record::RESOURCE
            } else {
                names::record::REQUIREMENT
            },
        )
    };
    let child_type = end_type(child)?;
    let parent_type = end_type(parent)?;
    let link = keeping(
        batch,
        names::link::DECOMPOSES,
        (child_type, child),
        (parent_type, parent),
        &[],
    )?;
    if child_type == names::record::REQUIREMENT {
        set_lineage(
            batch,
            SetRequirementLineage {
                requirement_id: child.to_string(),
                lineage: "decomposed".into(),
            },
        )?;
    }
    Ok(Linked::Link(link))
}

/// `depends_on`'s arguments: a record that DEPENDS_ON another.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct DependsOnReq", deny_unknown_fields)]
pub struct DependsOn {
    #[serde(alias = "dependent_id", alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "dependency_id")]
    pub to_id: String,
    #[serde(default)]
    pub from_type: Option<String>,
    #[serde(default)]
    pub to_type: Option<String>,
    #[serde(default)]
    pub argued_by: Option<String>,
}

/// A record (a Component unless the id says otherwise) DEPENDS_ON another; a re-draw keeps what it leaves out, an
/// argument an earlier call named included.
pub fn depends_on(batch: &mut dyn Writer, a: DependsOn) -> Result<Linked, Refused> {
    let from_type = resolved_or(
        &*batch,
        a.from_type.as_deref(),
        &a.from_id,
        "from_type",
        names::record::COMPONENT,
    )?;
    let to_type = resolved_or(
        &*batch,
        a.to_type.as_deref(),
        &a.to_id,
        "to_type",
        names::record::COMPONENT,
    )?;
    keeping(
        batch,
        names::link::DEPENDS_ON,
        (&from_type, &a.from_id),
        (&to_type, &a.to_id),
        &[("argued_by", text(&a.argued_by))],
    )
    .map(Linked::Link)
}

/// `deploy_to`'s arguments: a Release DEPLOYED_TO an Environment.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct DeployToReq", deny_unknown_fields)]
pub struct DeployTo {
    #[serde(alias = "from_id", alias = "node_id")]
    pub release_id: String,
    #[serde(alias = "to_id")]
    pub environment_id: String,
    #[serde(default)]
    pub status: Option<String>,
}

/// A Release DEPLOYED_TO an Environment, with the deployment's status when given.
pub fn deploy_to(batch: &mut dyn Writer, a: DeployTo) -> Result<Linked, Refused> {
    keeping(
        batch,
        names::link::DEPLOYED_TO,
        (names::record::RELEASE, &a.release_id),
        (names::record::ENVIRONMENT, &a.environment_id),
        &[("status", text(&a.status))],
    )
    .map(Linked::Link)
}

/// `documents`' arguments: an Artifact that DOCUMENTS a record.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct DocumentsReq", deny_unknown_fields)]
pub struct Documents {
    #[serde(alias = "from_id", alias = "node_id")]
    pub artifact_id: String,
    #[serde(default, alias = "to_type")]
    pub target_type: Option<String>,
    #[serde(alias = "to_id")]
    pub target_id: String,
    #[serde(default)]
    pub doc_kind: Option<String>,
}

/// An Artifact DOCUMENTS a record: both must be there, the file first.
pub fn documents(batch: &mut dyn Writer, a: Documents) -> Result<Linked, Refused> {
    let target_type = resolved(
        &*batch,
        a.target_type.as_deref(),
        &a.target_id,
        "target_type",
    )?;
    if batch
        .record(names::record::ARTIFACT, &a.artifact_id)?
        .is_none()
    {
        return Err(Refused::Refusal(not_found(
            names::record::ARTIFACT,
            &a.artifact_id,
        )));
    }
    if batch.record(&target_type, &a.target_id)?.is_none() {
        return Err(Refused::Refusal(not_found(&target_type, &a.target_id)));
    }
    keeping(
        batch,
        names::link::DOCUMENTS,
        (names::record::ARTIFACT, &a.artifact_id),
        (&target_type, &a.target_id),
        &[("doc_kind", text(&a.doc_kind))],
    )
    .map(Linked::Link)
}

/// `imposes`' arguments: an Environment that IMPOSES a rule.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct ImposesReq", deny_unknown_fields)]
pub struct Imposes {
    #[serde(alias = "from_id")]
    pub environment_id: String,
    #[serde(alias = "to_id")]
    pub rule_id: String,
}

/// An Environment IMPOSES an environment rule.
pub fn imposes(batch: &mut dyn Writer, a: Imposes) -> Result<Linked, Refused> {
    plain(
        batch,
        names::link::IMPOSES,
        (names::record::ENVIRONMENT, &a.environment_id),
        (names::record::ENVIRONMENT_RULE, &a.rule_id),
    )?;
    Ok(Linked::Imposes {
        environment: a.environment_id,
        rule: a.rule_id,
    })
}

/// `invalidates`' arguments: a record that INVALIDATES a finding.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct InvalidatesReq", deny_unknown_fields)]
pub struct Invalidates {
    #[serde(default, alias = "node_type")]
    pub from_type: Option<String>,
    #[serde(alias = "node_id")]
    pub from_id: String,
    #[serde(default, alias = "to_type")]
    pub finding_type: Option<String>,
    #[serde(alias = "to_id")]
    pub finding_id: String,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub at: Option<String>,
}

/// A change or record INVALIDATES a finding: the finding's type is resolved first, then the record's.
pub fn invalidates(batch: &mut dyn Writer, a: Invalidates) -> Result<Linked, Refused> {
    let finding_type = resolved(
        &*batch,
        a.finding_type.as_deref(),
        &a.finding_id,
        "finding_type",
    )?;
    let from_type = resolved(&*batch, a.from_type.as_deref(), &a.from_id, "from_type")?;
    keeping(
        batch,
        names::link::INVALIDATES,
        (&from_type, &a.from_id),
        (&finding_type, &a.finding_id),
        &[("note", text(&a.note)), ("at", text(&a.at))],
    )
    .map(Linked::Link)
}

/// `operates_in`'s arguments: a Project that OPERATES_IN an Environment.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct OperatesInReq", deny_unknown_fields)]
pub struct OperatesIn {
    #[serde(alias = "from_id")]
    pub project_id: String,
    #[serde(alias = "to_id")]
    pub environment_id: String,
}

/// A Project OPERATES_IN an Environment.
pub fn operates_in(batch: &mut dyn Writer, a: OperatesIn) -> Result<Linked, Refused> {
    plain(
        batch,
        names::link::OPERATES_IN,
        (names::record::PROJECT, &a.project_id),
        (names::record::ENVIRONMENT, &a.environment_id),
    )?;
    Ok(Linked::OperatesIn {
        project: a.project_id,
        environment: a.environment_id,
    })
}

/// `owned_by`'s arguments: a record OWNED_BY a Contributor.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct OwnedByReq", deny_unknown_fields)]
pub struct OwnedBy {
    #[serde(default, alias = "node_type")]
    pub from_type: Option<String>,
    #[serde(alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "to_id")]
    pub contributor_id: String,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub since: Option<String>,
}

/// A record OWNED_BY a Contributor, who must already be recorded: refused as `authored_by` refuses one, naming the
/// item to send again.
pub fn owned_by(batch: &mut dyn Writer, a: OwnedBy) -> Result<Linked, Refused> {
    let from_type = resolved(&*batch, a.from_type.as_deref(), &a.from_id, "from_type")?;
    owners_word::require_contributor(&*batch, &a.contributor_id, "owned_by", "own this")?
        .map_err(|words| Refused::Refusal(as_an_item(&words, "owned_by")))?;
    keeping(
        batch,
        names::link::OWNED_BY,
        (&from_type, &a.from_id),
        (names::record::CONTRIBUTOR, &a.contributor_id),
        &[("note", text(&a.note)), ("since", text(&a.since))],
    )
    .map(Linked::Link)
}

/// A tool's refusal said of a `draw_edges` item: where reflow2 tells the caller to call the tool again, flo2-core,
/// which runs it only as an item, says to send the item again (interface 10, rule 7).
fn as_an_item(words: &str, tool: &str) -> String {
    words.replace(
        &format!("call `{tool}` again"),
        &format!("send the `{tool}` item again"),
    )
}

/// `performed_in`'s arguments: a Verification PERFORMED_IN an Environment.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct PerformedInReq", deny_unknown_fields)]
pub struct PerformedIn {
    #[serde(alias = "from_id", alias = "node_id")]
    pub verification_id: String,
    #[serde(alias = "to_id")]
    pub environment_id: String,
}

/// A Verification PERFORMED_IN an Environment.
pub fn performed_in(batch: &mut dyn Writer, a: PerformedIn) -> Result<Linked, Refused> {
    keeping(
        batch,
        names::link::PERFORMED_IN,
        (names::record::VERIFICATION, &a.verification_id),
        (names::record::ENVIRONMENT, &a.environment_id),
        &[],
    )
    .map(Linked::Link)
}

/// `pin_at_epoch`'s arguments: a record pinned AT_EPOCH.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct PinAtEpochReq", deny_unknown_fields)]
pub struct PinAtEpoch {
    #[serde(default, alias = "from_type")]
    pub node_type: Option<String>,
    #[serde(alias = "from_id")]
    pub node_id: String,
    #[serde(alias = "to_id")]
    pub epoch_id: String,
}

/// A record pinned AT_EPOCH a DesignEpoch.
pub fn pin_at_epoch(batch: &mut dyn Writer, a: PinAtEpoch) -> Result<Linked, Refused> {
    let node_type = resolved(&*batch, a.node_type.as_deref(), &a.node_id, "node_type")?;
    plain(
        batch,
        names::link::AT_EPOCH,
        (&node_type, &a.node_id),
        (names::record::DESIGN_EPOCH, &a.epoch_id),
    )?;
    Ok(Linked::Pinned {
        pinned: a.node_id,
        at_epoch: a.epoch_id,
    })
}

/// `precedes`' arguments: one epoch that PRECEDES another.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct PrecedesReq", deny_unknown_fields)]
pub struct Precedes {
    #[serde(alias = "from_id")]
    pub earlier_epoch: String,
    #[serde(alias = "to_id")]
    pub later_epoch: String,
}

/// One DesignEpoch PRECEDES another.
pub fn precedes(batch: &mut dyn Writer, a: Precedes) -> Result<Linked, Refused> {
    plain(
        batch,
        names::link::PRECEDES,
        (names::record::DESIGN_EPOCH, &a.earlier_epoch),
        (names::record::DESIGN_EPOCH, &a.later_epoch),
    )?;
    Ok(Linked::Precedes {
        earlier: a.earlier_epoch,
        later: a.later_epoch,
    })
}

/// `provides`' arguments: a Component that PROVIDES an Interface.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct ProvidesReq", deny_unknown_fields)]
pub struct Provides {
    #[serde(alias = "component_id", alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "interface_id")]
    pub to_id: String,
}

/// A Component PROVIDES an Interface.
pub fn provides(batch: &mut dyn Writer, a: Provides) -> Result<Linked, Refused> {
    keeping(
        batch,
        names::link::PROVIDES,
        (names::record::COMPONENT, &a.from_id),
        (names::record::INTERFACE, &a.to_id),
        &[],
    )
    .map(Linked::Link)
}

/// `release_includes`' arguments: a Release that INCLUDES a file or a component.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct ReleaseIncludesReq", deny_unknown_fields)]
pub struct ReleaseIncludes {
    #[serde(alias = "from_id", alias = "node_id")]
    pub release_id: String,
    #[serde(default, alias = "to_type")]
    pub target_type: Option<String>,
    #[serde(alias = "to_id")]
    pub target_id: String,
    #[serde(default)]
    pub as_checksum: Option<String>,
}

/// A Release INCLUDES an Artifact or a Component, and nothing else, with the checksum it shipped at when given.
pub fn release_includes(batch: &mut dyn Writer, a: ReleaseIncludes) -> Result<Linked, Refused> {
    let target_type = resolved(
        &*batch,
        a.target_type.as_deref(),
        &a.target_id,
        "target_type",
    )?;
    if target_type != names::record::ARTIFACT && target_type != names::record::COMPONENT {
        return Err(Refused::Refusal(format!(
            "Invalid edge: INCLUDES cannot connect Release to {target_type}"
        )));
    }
    keeping(
        batch,
        names::link::INCLUDES,
        (names::record::RELEASE, &a.release_id),
        (&target_type, &a.target_id),
        &[("as_checksum", text(&a.as_checksum))],
    )
    .map(Linked::Link)
}

/// `require_resource`'s arguments: a record that REQUIRES_RESOURCE a Resource.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct RequireResourceReq", deny_unknown_fields)]
pub struct RequireResource {
    #[serde(default, alias = "node_type")]
    pub from_type: Option<String>,
    #[serde(alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "to_id")]
    pub resource_id: String,
    #[serde(default)]
    pub criticality: Option<String>,
}

/// A record REQUIRES_RESOURCE a Resource, with how critical it is when given.
pub fn require_resource(batch: &mut dyn Writer, a: RequireResource) -> Result<Linked, Refused> {
    let from_type = resolved(&*batch, a.from_type.as_deref(), &a.from_id, "from_type")?;
    keeping(
        batch,
        names::link::REQUIRES_RESOURCE,
        (&from_type, &a.from_id),
        (names::record::RESOURCE, &a.resource_id),
        &[("criticality", text(&a.criticality))],
    )
    .map(Linked::Link)
}

/// `satisfies`' arguments: a record that SATISFIES a requirement.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct SatisfiesReq", deny_unknown_fields)]
pub struct Satisfies {
    #[serde(alias = "capability_id", alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "requirement_id")]
    pub to_id: String,
    #[serde(default)]
    pub from_type: Option<String>,
    #[serde(default)]
    pub to_type: Option<String>,
    #[serde(default)]
    pub coverage: Option<String>,
    #[serde(default)]
    pub evidence: Option<String>,
    #[serde(default)]
    pub argued_by: Option<String>,
}

/// A record (a Capability unless the id says otherwise) SATISFIES a requirement (a Requirement unless it says
/// otherwise); a re-draw keeps what it leaves out.
pub fn satisfies(batch: &mut dyn Writer, a: Satisfies) -> Result<Linked, Refused> {
    let from_type = resolved_or(
        &*batch,
        a.from_type.as_deref(),
        &a.from_id,
        "from_type",
        names::record::CAPABILITY,
    )?;
    let to_type = resolved_or(
        &*batch,
        a.to_type.as_deref(),
        &a.to_id,
        "to_type",
        names::record::REQUIREMENT,
    )?;
    keeping(
        batch,
        names::link::SATISFIES,
        (&from_type, &a.from_id),
        (&to_type, &a.to_id),
        &[
            ("coverage", text(&a.coverage)),
            ("evidence", text(&a.evidence)),
            ("argued_by", text(&a.argued_by)),
        ],
    )
    .map(Linked::Link)
}

/// `violates_rule`'s arguments: an element that VIOLATES_RULE an environment rule.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct ViolatesRuleReq", deny_unknown_fields)]
pub struct ViolatesRule {
    #[serde(alias = "node_id", alias = "from_id")]
    pub element_id: String,
    #[serde(default, alias = "node_type", alias = "from_type")]
    pub element_type: Option<String>,
    #[serde(alias = "to_id")]
    pub rule_id: String,
    #[serde(default)]
    pub proposer: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub evidence: Option<String>,
    #[serde(default)]
    pub detected_at: Option<String>,
}

/// An element VIOLATES_RULE an environment rule: a proposed violation, with who proposed it, how severe, the evidence
/// and when it was seen, each when given.
pub fn violates_rule(batch: &mut dyn Writer, a: ViolatesRule) -> Result<Linked, Refused> {
    let element_type = resolved(
        &*batch,
        a.element_type.as_deref(),
        &a.element_id,
        "element_type",
    )?;
    keeping(
        batch,
        names::link::VIOLATES_RULE,
        (&element_type, &a.element_id),
        (names::record::ENVIRONMENT_RULE, &a.rule_id),
        &[
            ("proposer", text(&a.proposer)),
            ("severity", text(&a.severity)),
            ("evidence", text(&a.evidence)),
            ("detected_at", text(&a.detected_at)),
        ],
    )?;
    Ok(Linked::Violates {
        element: a.element_id,
        rule: a.rule_id,
    })
}
