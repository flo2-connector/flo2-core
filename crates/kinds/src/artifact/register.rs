//! Registering a file with the design (detailed design 6, the artifact and checksums unit): the work of
//! `add_artifact`, `link_artifact` and `realizes`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/built.rs` (`add_artifact`, `link_artifact`,
//! `realizes_on`), `tools/capture.rs` (`set_description`, `set_optional_props`, `set_optional_bool`,
//! `set_promise_rank`), `crates/reflow2-core/src/artifact.rs` (`add_artifact`, `set_artifact_baseline`,
//! `link_artifact`, `write_artifact_link`, `realizes`; `realizes_target_hint` is `schema::hints`') and `owed.rs`
//! (`set_artifact_inputs`). reflow2's order of steps is kept. Differences, each decided:
//!
//! - Nothing is measured (choice K6): `link_artifact` answers as reflow2 does on a server that does not hold the
//!   project's files.
//! - A re-link that writes a checksum different from the one recorded says so, naming the one it replaced and where
//!   to record why it moved; and a re-link keeps the completeness and conformance stored on the link unless the
//!   call gives new ones, where reflow2 wrote its defaults over them (owner's word of 2026-12-08).

use graph::{ById, GraphError, Properties, Record, Value, Writer};
use schema::names;
use serde::{Deserialize, Serialize};

use super::checksums::{
    NOT_MEASURED, canonical_checksum, checksums_agree, set_checksum_basis, stored_checksum,
};
use crate::Refused;
use crate::common::fields::{
    refuse_nulled_required, required_text, required_to_create, revise_or_create, unset_nulled,
};

/// `link_artifact`'s own hint, in reflow2's words (its end-of-batch clause is held back by `tools::hints::worded`
/// when the call path's table says the caller has it).
pub const LINK_LOOP_HINT: &str = "loop: as-built moved — reconcile_artifacts confirms the design still describes \
     what's on disk; loop_status says what else is owed";

use schema::hints::realizes_target_hint;

fn check(record_type: &str, set: &Properties) -> Result<(), Refused> {
    let schema = schema::the_schema();
    for (field, v) in set {
        if let Some(refusal) = schema.check_value(record_type, field, v) {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }
    Ok(())
}

fn put_text(set: &mut Properties, key: &str, value: Option<&str>) {
    if let Some(v) = value {
        set.insert(key.into(), Value::String(v.into()));
    }
}

fn input_refusal(message: String) -> Refused {
    Refused::Refusal(format!("Validation error on Artifact.inputs: {message}"))
}

/// One input a kept output used (reflow2's `ArtifactInputArg`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputArg {
    pub node_id: String,
    #[serde(default)]
    pub input: Option<String>,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub checksum: Option<String>,
}

/// One input as recorded (reflow2's `RecordedInput`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecordedInput {
    pub node_id: String,
    pub node_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_used: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_used: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checksum_used: Option<String>,
    pub used_basis: &'static str,
}

/// `add_artifact`'s arguments (reflow2's `AddArtifactReq`, read through `Nullable`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddArtifact {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub artifact_type: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub checksum: Option<String>,
    #[serde(default)]
    pub not_read: Option<bool>,
    #[serde(default)]
    pub source_reliability: Option<String>,
    #[serde(default)]
    pub information_credibility: Option<String>,
    #[serde(default)]
    pub inputs: Option<Vec<InputArg>>,
    #[serde(default)]
    pub refuter: Option<String>,
    #[serde(default)]
    pub waiting: Option<bool>,
    #[serde(default)]
    pub promise: Option<String>,
    #[serde(default)]
    pub promise_rank: Option<i64>,
}

/// What `add_artifact` wrote: the file's record, the fields a null unset, and its inputs when the call named them.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub record: Record,
    pub unset: Vec<String>,
    pub inputs: Option<Vec<RecordedInput>>,
}

/// Make or revise a file's record (reflow2's `add_artifact`). `nulled` names the arguments sent as null.
pub fn add_artifact(
    batch: &mut dyn Writer,
    args: AddArtifact,
    nulled: &[String],
) -> Result<Added, Refused> {
    let id = args.id.clone();
    let prior = batch.record(names::record::ARTIFACT, &id)?;
    let required = required_text(prior.as_ref(), &[("name", args.name.as_deref())]);
    refuse_nulled_required(names::record::ARTIFACT, &["name"], nulled).map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        return Err(Refused::Refusal(required_to_create(
            names::record::ARTIFACT,
            &id,
            &["name"],
        )));
    }
    let mut set = Properties::new();
    put_text(&mut set, "name", Some(required.get("name")));
    put_text(&mut set, "artifact_type", args.artifact_type.as_deref());
    put_text(&mut set, "location", args.location.as_deref());
    put_text(&mut set, "description", args.description.as_deref());
    put_text(&mut set, "status", args.status.as_deref());
    put_text(
        &mut set,
        "source_reliability",
        args.source_reliability.as_deref(),
    );
    put_text(
        &mut set,
        "information_credibility",
        args.information_credibility.as_deref(),
    );
    put_text(&mut set, "refuter", args.refuter.as_deref());
    put_text(&mut set, "promise", args.promise.as_deref());
    if let Some(w) = args.waiting {
        set.insert("waiting".into(), Value::Bool(w));
    }
    check(names::record::ARTIFACT, &set)?;
    if let Some(r) = args.promise_rank {
        if r < 1 {
            return Err(Refused::Refusal(format!(
                "`promise_rank` is {r}: a route's rough rank counts from 1, the most promising, and a larger number \
                 is less promising. Leave it out for an unranked branch. Nothing was written"
            )));
        }
        set.insert("promise_rank".into(), Value::Int(r));
    }
    if let Some(n) = args.not_read {
        set.insert("not_read".into(), Value::Bool(n));
    }
    if let Some(c) = args.checksum.as_deref() {
        if prior.as_ref().and_then(stored_checksum).is_some() {
            return Err(Refused::Refusal(format!(
                "Validation error on Artifact.checksum: '{id}' already has a baseline; moving it is a drift \
                 disposition — use set_artifact_checksums, which records why it moved"
            )));
        }
        set.insert("checksum".into(), Value::String(canonical_checksum(c)));
    }
    let first_checksum = args.checksum.is_some();
    revise_or_create(batch, names::record::ARTIFACT, &id, set)?;
    // A file given its first checksum has answered: that is its first baseline (a file that holds one is refused
    // another above).
    if first_checksum {
        super::checksums::answered(batch, &id)?;
    }
    let inputs = match args.inputs {
        Some(inputs) => Some(set_inputs(batch, &id, inputs)?),
        None => None,
    };
    let unset = unset_nulled(batch, names::record::ARTIFACT, &id, nulled)?;
    let record = batch.record(names::record::ARTIFACT, &id)?.ok_or_else(|| {
        Refused::Failure(format!(
            "add_artifact: the Artifact '{id}' was written and is not there"
        ))
    })?;
    Ok(Added {
        record,
        unset,
        inputs,
    })
}

fn text(props: &Properties, key: &str) -> Option<String> {
    props.get(key).and_then(Value::as_str).map(str::to_string)
}

/// Record what a kept output used: a design quantity or another kept output, each with the value or version used
/// (reflow2's `set_artifact_inputs`). Every input is checked before any link is written; an input link no longer
/// named is taken away, and each named one is drawn again whole.
pub(crate) fn set_inputs(
    batch: &mut dyn Writer,
    artifact_id: &str,
    inputs: Vec<InputArg>,
) -> Result<Vec<RecordedInput>, Refused> {
    let blank = |s: Option<String>| s.filter(|s| !s.trim().is_empty());
    let mut seen = std::collections::BTreeSet::new();
    let mut planned: Vec<(Properties, RecordedInput)> = Vec::new();
    for i in inputs {
        let (input, unit, checksum) = (blank(i.input), blank(i.unit), blank(i.checksum));
        let id = i.node_id.trim().to_string();
        if id == artifact_id {
            return Err(input_refusal(format!(
                "`{artifact_id}` cannot take itself as an input"
            )));
        }
        if !seen.insert(id.clone()) {
            return Err(input_refusal(format!(
                "`{id}` is named twice among the inputs; name each input once (one edge per input)"
            )));
        }
        let mut props = Properties::new();
        props.insert("dependency_type".into(), Value::String("data_flow".into()));
        put_text(&mut props, "input", input.as_deref());
        let recorded = if let Some(q) = batch.record(names::record::CONSTRAINT, &id)? {
            let held = q.properties.get("limit").and_then(Value::as_f64);
            let held_unit = text(&q.properties, "unit");
            let Some(held) = held else {
                return Err(input_refusal(format!(
                    "`{id}` holds no number: an input names a design quantity, a Constraint with a `limit` \
                     (add_constraint with `quantity`, `unit`, `limit` and `direction: setpoint`), or another kept \
                     output (an Artifact)"
                )));
            };
            if checksum.is_some() {
                return Err(input_refusal(format!(
                    "`{id}` is a quantity: give the `value` the record used, not a `checksum`"
                )));
            }
            if let (Some(given), Some(held_unit)) = (unit.as_deref(), held_unit.as_deref())
                && given.trim() != held_unit.trim()
            {
                return Err(input_refusal(format!(
                    "`{id}` is held in {held_unit}, and the input says {given}: give the value the record used in \
                     {held_unit}, so a later change can be compared with it"
                )));
            }
            let (value, basis) = match i.value {
                Some(v) => (v, "stated"),
                None => (held, "current"),
            };
            let unit_used = unit.or(held_unit);
            props.insert("used_basis".into(), Value::String(basis.into()));
            props.insert("value_used".into(), Value::Float(value));
            put_text(&mut props, "unit_used", unit_used.as_deref());
            RecordedInput {
                node_id: id,
                node_type: names::record::CONSTRAINT.into(),
                input,
                value_used: Some(value),
                unit_used,
                checksum_used: None,
                used_basis: basis,
            }
        } else if let Some(a) = batch.record(names::record::ARTIFACT, &id)? {
            if i.value.is_some() || unit.is_some() {
                return Err(input_refusal(format!(
                    "`{id}` is a kept output: give the `checksum` of the version the record used (or nothing, for \
                     the version the design holds now), not a `value`"
                )));
            }
            let (checksum, basis) = match checksum {
                Some(c) => (Some(c), "stated"),
                None => (text(&a.properties, "checksum"), "current"),
            };
            props.insert("used_basis".into(), Value::String(basis.into()));
            put_text(&mut props, "checksum_used", checksum.as_deref());
            RecordedInput {
                node_id: id,
                node_type: names::record::ARTIFACT.into(),
                input,
                value_used: None,
                unit_used: None,
                checksum_used: checksum,
                used_basis: basis,
            }
        } else {
            let held_by = match batch.record_by_id(&id)? {
                ById::Absent => Vec::new(),
                ById::One(r) => vec![r.record_type],
                ById::Several(types) => types,
            };
            return Err(input_refusal(if held_by.is_empty() {
                format!("`{id}` names nothing in this design")
            } else {
                format!(
                    "`{id}` is a {}, which holds no number a record can have used: an input names a design \
                     quantity, a Constraint with a `limit` (add_constraint with `quantity`, `unit`, `limit` and \
                     `direction: setpoint`), or another kept output (an Artifact). A number written in prose is \
                     first recorded as such a quantity",
                    held_by.join(" / ")
                )
            }));
        };
        planned.push((props, recorded));
    }
    let gone: Vec<String> = batch
        .links_out(artifact_id, Some(names::link::DEPENDS_ON))?
        .filter_map(|l| match l {
            Ok(l)
                if l.properties.contains_key("used_basis")
                    && !planned.iter().any(|(_, r)| r.node_id == l.to) =>
            {
                Some(Ok(l.to))
            }
            Ok(_) => None,
            Err(e) => Some(Err(e)),
        })
        .collect::<Result<_, GraphError>>()?;
    for to in gone {
        batch.delete_link(names::link::DEPENDS_ON, artifact_id, &to)?;
    }
    let mut out = Vec::new();
    for (props, recorded) in planned {
        batch.delete_link(names::link::DEPENDS_ON, artifact_id, &recorded.node_id)?;
        batch.put_link(
            names::link::DEPENDS_ON,
            names::record::ARTIFACT,
            artifact_id,
            &recorded.node_type,
            &recorded.node_id,
            props,
        )?;
        out.push(recorded);
    }
    Ok(out)
}

/// `link_artifact`'s arguments (reflow2's `LinkArtifactReq`; a null is read as left out).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkArtifact {
    #[serde(alias = "from_id", alias = "node_id")]
    pub artifact_id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub artifact_type: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, alias = "to_type")]
    pub target_type: Option<String>,
    #[serde(alias = "to_id")]
    pub target_id: String,
    #[serde(default)]
    pub completeness: Option<String>,
    #[serde(default)]
    pub conformance: Option<String>,
    #[serde(default)]
    pub provenance: Option<String>,
    #[serde(default)]
    pub fragment_id: Option<String>,
    #[serde(default)]
    pub checksum: Option<String>,
    #[serde(default)]
    pub content_ref: Option<String>,
    #[serde(default)]
    pub note_kind: Option<String>,
}

/// What `link_artifact` wrote (reflow2's `ArtifactLink`), with what it says about the checksum.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Linked {
    pub artifact_id: String,
    pub target_id: String,
    pub fragment_id: String,
    pub completeness: String,
    pub conformance: String,
    pub provenance: String,
    pub measurement: serde_json::Value,
    /// The checksum a re-link replaced with a different one, and where to record why it moved (owner's word of
    /// 2026-12-08). Left out when nothing was replaced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaced_checksum: Option<serde_json::Value>,
}

/// Register a file and link it to what it realizes, or to the check it is (reflow2's `link_artifact`).
/// `target_type` is the type already resolved from the call.
pub fn link_artifact(
    batch: &mut dyn Writer,
    args: LinkArtifact,
    target_type: &str,
) -> Result<Linked, Refused> {
    let target_id = args.target_id.clone();
    if batch.record(target_type, &target_id)?.is_none() {
        return Err(Refused::Refusal(crate::common::fields::not_found(
            target_type,
            &target_id,
        )));
    }
    let verification = target_type == names::record::VERIFICATION;
    if !verification && let Some(hint) = realizes_target_hint(target_type) {
        return Err(Refused::Refusal(format!(
            "Validation error on REALIZES.target_type: a file cannot be linked to `{target_id}` ({target_type}) \
             with link_artifact — {hint}"
        )));
    }
    let artifact_id = args.artifact_id.clone();
    let stored = batch.record(names::record::ARTIFACT, &artifact_id)?;
    let Some(name) = args
        .name
        .clone()
        .or_else(|| stored.as_ref().and_then(|r| text(&r.properties, "name")))
    else {
        return Err(Refused::Refusal(format!(
            "Validation error on Artifact.name: `{artifact_id}` does not exist yet, so there is no name to preserve \
             — pass `name` to create it. Omitting `name` is for RE-linking an artifact the design already holds, \
             where it leaves the stored name alone."
        )));
    };
    let located = args.location.is_some()
        || stored
            .as_ref()
            .is_some_and(|r| text(&r.properties, "location").is_some());
    let (basis, measurement) = match (args.checksum.is_some(), located) {
        (true, true) => (
            Some("asserted"),
            serde_json::json!({"basis": "asserted", "not_measured": {"why": "no_tree"}, "note": NOT_MEASURED}),
        ),
        (true, false) => (
            Some("asserted"),
            serde_json::json!({"basis": "asserted", "note": "no location to measure"}),
        ),
        (false, true) => (
            None,
            serde_json::json!({"basis": "none", "not_measured": {"why": "no_tree"},
                               "note": format!("no baseline recorded — {NOT_MEASURED}")}),
        ),
        (false, false) => (
            None,
            serde_json::json!({"basis": "none",
                               "note": "no location and no checksum: nothing to measure, no baseline recorded"}),
        ),
    };
    let checksum = args.checksum.as_deref().map(canonical_checksum);
    let replaced_checksum = match (
        stored.as_ref().and_then(stored_checksum),
        checksum.as_deref(),
    ) {
        (Some(was), Some(now)) if !checksums_agree(&canonical_checksum(was), now) => {
            Some(serde_json::json!({
                "checksum": was,
                "note": format!(
                    "this re-link wrote `{now}` over the checksum the design held for `{artifact_id}`, `{was}`, and \
                     recorded nothing about why it moved: say what the change meant with set_artifact_checksums \
                     (design_holds or design_updated)"
                ),
            }))
        }
        _ => None,
    };

    let provenance = args.provenance.clone().unwrap_or_else(|| "authored".into());
    let fragment_id = args
        .fragment_id
        .clone()
        .unwrap_or_else(|| format!("frag:{artifact_id}"));
    let mut fragment = Properties::new();
    put_text(&mut fragment, "title", Some(&format!("Registered {name}")));
    put_text(&mut fragment, "fragment_type", Some("implementation"));
    put_text(&mut fragment, "provenance", Some(&provenance));
    put_text(&mut fragment, "content_ref", args.content_ref.as_deref());
    put_text(&mut fragment, "note_kind", args.note_kind.as_deref());
    check(names::record::FRAGMENT, &fragment)?;
    revise_or_create(batch, names::record::FRAGMENT, &fragment_id, fragment)?;

    let first_registration = stored
        .as_ref()
        .is_none_or(|r| !r.properties.contains_key("status"));
    let mut artifact = Properties::new();
    if first_registration {
        put_text(&mut artifact, "status", Some("realized"));
    }
    put_text(&mut artifact, "name", args.name.as_deref());
    put_text(&mut artifact, "description", args.description.as_deref());
    put_text(
        &mut artifact,
        "artifact_type",
        args.artifact_type.as_deref(),
    );
    put_text(&mut artifact, "location", args.location.as_deref());
    put_text(&mut artifact, "checksum", checksum.as_deref());
    check(names::record::ARTIFACT, &artifact)?;
    revise_or_create(batch, names::record::ARTIFACT, &artifact_id, artifact)?;
    // A file given its first checksum has answered: that is its first baseline. A re-link that sends the checksum
    // the file holds, or writes another over it, is not an acceptance, and leaves the time alone: what the change
    // meant is said with `set_artifact_checksums`, which marks it.
    if checksum.is_some() && stored.as_ref().and_then(stored_checksum).is_none() {
        super::checksums::answered(batch, &artifact_id)?;
    }
    let mut yielded = Properties::new();
    put_text(&mut yielded, "action", Some("created"));
    batch.put_link(
        names::link::YIELDED,
        names::record::FRAGMENT,
        &fragment_id,
        names::record::ARTIFACT,
        &artifact_id,
        yielded,
    )?;

    let (completeness, conformance) = if verification {
        let mut props = batch
            .link(names::link::IMPLEMENTS, &artifact_id, &target_id)?
            .map(|l| l.properties)
            .unwrap_or_default();
        if let Some(c) = args.completeness.as_deref() {
            let covers = if c == "complete" { "whole" } else { "partial" };
            props.insert("covers".into(), Value::String(covers.into()));
        }
        if let Some(c) = args.conformance.as_deref() {
            let note = format!("conformance stated at registration: {c}");
            props.insert("note".into(), Value::String(note));
        }
        batch.put_link(
            names::link::IMPLEMENTS,
            names::record::ARTIFACT,
            &artifact_id,
            names::record::VERIFICATION,
            &target_id,
            props,
        )?;
        (
            args.completeness
                .clone()
                .unwrap_or_else(|| "complete".into()),
            args.conformance
                .clone()
                .unwrap_or_else(|| "unchecked".into()),
        )
    } else {
        let first_link = batch
            .link(names::link::REALIZES, &artifact_id, &target_id)?
            .is_none();
        let completeness = args
            .completeness
            .clone()
            .or_else(|| first_link.then(|| "complete".into()));
        let conformance = args
            .conformance
            .clone()
            .or_else(|| first_link.then(|| "unchecked".into()));
        let link = realizes(
            batch,
            &artifact_id,
            target_type,
            &target_id,
            completeness.as_deref(),
            conformance.as_deref(),
        )?;
        (
            text(&link, "completeness").unwrap_or_default(),
            text(&link, "conformance").unwrap_or_default(),
        )
    };
    if let Some(b) = basis {
        set_checksum_basis(batch, &artifact_id, b)?;
    }
    Ok(Linked {
        artifact_id,
        target_id,
        fragment_id,
        completeness,
        conformance,
        provenance,
        measurement,
        replaced_checksum,
    })
}

/// `realizes`' arguments (reflow2's `RealizesReq`, whose name a refusal of arguments that are not an object gives).
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct RealizesReq", deny_unknown_fields)]
pub struct Realizes {
    #[serde(alias = "from_id", alias = "node_id")]
    pub artifact_id: String,
    #[serde(default, alias = "to_type")]
    pub target_type: Option<String>,
    #[serde(alias = "to_id")]
    pub target_id: String,
    #[serde(default)]
    pub completeness: Option<String>,
    #[serde(default)]
    pub conformance: Option<String>,
}

/// `realizes`' one body, for the tool and for a `draw_edges` item (reflow2's `realizes_on`): the target's type is
/// resolved, then the link drawn keeping what it holds. The link as stored.
pub(crate) fn realizes_link(batch: &mut dyn Writer, a: Realizes) -> Result<graph::Link, Refused> {
    let target_type = crate::typed_links::govern::resolved(
        &*batch,
        a.target_type.as_deref(),
        &a.target_id,
        "target_type",
    )?;
    realizes(
        batch,
        &a.artifact_id,
        &target_type,
        &a.target_id,
        a.completeness.as_deref(),
        a.conformance.as_deref(),
    )?;
    batch
        .link(names::link::REALIZES, &a.artifact_id, &a.target_id)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "the REALIZES from '{}' to '{}' was not stored",
                a.artifact_id, a.target_id
            ))
        })
}

/// Draw `REALIZES` from a file to what it realizes, keeping what a link already there holds and setting only the
/// values given (reflow2's `realizes`, through `draw_edge_keeping`). Answers the link's properties as stored.
/// `graph` refuses a missing end and a target the schema does not allow, in reflow2's words.
pub fn realizes(
    batch: &mut dyn Writer,
    artifact_id: &str,
    target_type: &str,
    target_id: &str,
    completeness: Option<&str>,
    conformance: Option<&str>,
) -> Result<Properties, GraphError> {
    let mut props = batch
        .link(names::link::REALIZES, artifact_id, target_id)?
        .map(|l| l.properties)
        .unwrap_or_default();
    put_text(&mut props, "completeness", completeness);
    put_text(&mut props, "conformance", conformance);
    batch.put_link(
        names::link::REALIZES,
        names::record::ARTIFACT,
        artifact_id,
        target_type,
        target_id,
        props,
    )?;
    Ok(batch
        .link(names::link::REALIZES, artifact_id, target_id)?
        .map(|l| l.properties)
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;

    fn link(target: &str) -> LinkArtifact {
        LinkArtifact {
            artifact_id: "art:a".into(),
            name: Some("pump.rs".into()),
            location: Some("src/pump.rs".into()),
            target_id: target.into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_first_link_takes_the_defaults_and_a_re_link_keeps_what_the_link_holds() {
        let (d, _s) = design();
        put(
            &d,
            "Capability",
            "cap:a",
            &[("name", "Pump"), ("description", "Runs the pump.")],
        );
        let mut b = batch(&d);
        let first = link_artifact(
            &mut b,
            LinkArtifact {
                completeness: Some("stub".into()),
                ..link("cap:a")
            },
            "Capability",
        )
        .unwrap();
        assert_eq!(
            (first.completeness.as_str(), first.conformance.as_str()),
            ("stub", "unchecked")
        );
        let again = link_artifact(
            &mut b,
            LinkArtifact {
                name: None,
                ..link("cap:a")
            },
            "Capability",
        )
        .unwrap();
        assert_eq!(
            (again.completeness.as_str(), again.conformance.as_str()),
            ("stub", "unchecked")
        );
        let a = b.record(names::record::ARTIFACT, "art:a").unwrap().unwrap();
        assert_eq!(a.properties["status"], Value::String("realized".into()));
        assert!(b.link("YIELDED", "frag:art:a", "art:a").unwrap().is_some());
    }

    #[test]
    fn a_re_link_with_another_checksum_names_the_one_it_replaced() {
        let (d, _s) = design();
        put(
            &d,
            "Capability",
            "cap:a",
            &[("name", "Pump"), ("description", "Runs the pump.")],
        );
        let mut b = batch(&d);
        let first = link_artifact(
            &mut b,
            LinkArtifact {
                checksum: Some("aa".into()),
                ..link("cap:a")
            },
            "Capability",
        )
        .unwrap();
        assert!(first.replaced_checksum.is_none());
        let a = b.record(names::record::ARTIFACT, "art:a").unwrap().unwrap();
        assert_eq!(
            a.properties["checksum_basis"],
            Value::String("asserted".into())
        );
        let same = link_artifact(
            &mut b,
            LinkArtifact {
                checksum: Some("aa".into()),
                ..link("cap:a")
            },
            "Capability",
        )
        .unwrap();
        assert!(same.replaced_checksum.is_none());
        let moved = link_artifact(
            &mut b,
            LinkArtifact {
                checksum: Some("bb".into()),
                ..link("cap:a")
            },
            "Capability",
        )
        .unwrap();
        assert_eq!(moved.replaced_checksum.unwrap()["checksum"], "sha256:aa");
    }

    /// A file given its first checksum has answered; a file registered with none has not, and a re-link that
    /// sends the checksum it holds, or another, leaves the time: what a moved checksum meant is said with
    /// `set_artifact_checksums`, which marks it.
    #[test]
    fn a_files_first_checksum_marks_it_answered_and_a_re_link_leaves_the_time() {
        use crate::testing::answered;
        let art = names::record::ARTIFACT;
        let (d, _s) = design();
        put(
            &d,
            "Capability",
            "cap:a",
            &[("name", "Pump"), ("description", "Runs the pump.")],
        );
        let mut b = batch(&d);
        link_artifact(&mut b, link("cap:a"), "Capability").unwrap();
        assert_eq!(answered(&b, art, "art:a"), None, "no checksum yet");
        let with = |checksum: &str| LinkArtifact {
            checksum: Some(checksum.into()),
            ..link("cap:a")
        };
        link_artifact(&mut b, with("aa"), "Capability").unwrap();
        let first = answered(&b, art, "art:a").expect("its first checksum");
        for checksum in ["aa", "bb"] {
            link_artifact(&mut b, with(checksum), "Capability").unwrap();
            assert_eq!(
                answered(&b, art, "art:a"),
                Some(first.clone()),
                "{checksum}"
            );
        }

        let file = |id: &str, checksum: Option<&str>| AddArtifact {
            id: id.into(),
            name: Some("valve.rs".into()),
            checksum: checksum.map(Into::into),
            ..Default::default()
        };
        add_artifact(&mut b, file("art:b", None), &[]).unwrap();
        assert_eq!(answered(&b, art, "art:b"), None);
        add_artifact(&mut b, file("art:c", Some("cc")), &[]).unwrap();
        assert!(answered(&b, art, "art:c").unwrap() > first);
    }

    #[test]
    fn a_file_realizes_only_three_types_and_is_named_before_it_is_made() {
        let (d, _s) = design();
        put(
            &d,
            "Requirement",
            "req:a",
            &[("name", "A"), ("statement", "It holds.")],
        );
        put(
            &d,
            "Capability",
            "cap:a",
            &[("name", "Pump"), ("description", "Runs the pump.")],
        );
        let mut b = batch(&d);
        assert!(
            refusal(link_artifact(&mut b, link("req:a"), "Requirement"))
                .contains("a file does not realize a requirement")
        );
        assert!(
            refusal(link_artifact(
                &mut b,
                LinkArtifact {
                    name: None,
                    ..link("cap:a")
                },
                "Capability"
            ))
            .contains("does not exist yet, so there is no name to preserve")
        );
    }

    #[test]
    fn an_artifact_with_a_baseline_takes_no_second_one_from_add_artifact() {
        let (d, _s) = design();
        let mut b = batch(&d);
        let args = AddArtifact {
            id: "art:a".into(),
            name: Some("A".into()),
            checksum: Some("aa".into()),
            ..Default::default()
        };
        let added = add_artifact(&mut b, args.clone(), &[]).unwrap();
        assert_eq!(
            added.record.properties["checksum"],
            Value::String("sha256:aa".into())
        );
        assert_eq!(
            added.record.properties["artifact_type"],
            Value::String("code".into())
        );
        assert!(refusal(add_artifact(&mut b, args, &[])).contains("already has a baseline"));
        let rank = AddArtifact {
            id: "art:a".into(),
            promise_rank: Some(0),
            ..Default::default()
        };
        assert!(refusal(add_artifact(&mut b, rank, &[])).starts_with("`promise_rank` is 0"));
    }

    #[test]
    fn inputs_name_a_quantity_or_a_kept_output_and_a_dropped_one_goes() {
        let (d, _s) = design();
        put(
            &d,
            names::record::ARTIFACT,
            "art:in",
            &[("name", "In"), ("checksum", "sha256:cc")],
        );
        put(
            &d,
            "Requirement",
            "req:a",
            &[("name", "A"), ("statement", "It holds.")],
        );
        let mut b = batch(&d);
        let args = |inputs: Vec<InputArg>| AddArtifact {
            id: "art:a".into(),
            name: Some("A".into()),
            inputs: Some(inputs),
            ..Default::default()
        };
        let input = |id: &str| InputArg {
            node_id: id.into(),
            ..Default::default()
        };
        let added = add_artifact(&mut b, args(vec![input("art:in")]), &[]).unwrap();
        let recorded = added.inputs.unwrap();
        assert_eq!(recorded[0].checksum_used.as_deref(), Some("sha256:cc"));
        assert_eq!(recorded[0].used_basis, "current");
        assert!(
            refusal(add_artifact(&mut b, args(vec![input("req:a")]), &[]))
                .contains("`req:a` is a Requirement, which holds no number")
        );
        assert!(
            refusal(add_artifact(&mut b, args(vec![input("art:none")]), &[]))
                .ends_with("`art:none` names nothing in this design")
        );
        add_artifact(&mut b, args(vec![]), &[]).unwrap();
        assert!(b.link("DEPENDS_ON", "art:a", "art:in").unwrap().is_none());
    }
}
