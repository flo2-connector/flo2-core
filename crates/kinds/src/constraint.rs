//! The constraint unit (detailed design 6, section 2, "constraint and targets"): the work of `add_constraint`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`add_constraint`, `constrains_on`),
//! `service.rs` (`AddConstraintReq`, `ConstrainedTargetReq`) and reflow2-core `budget.rs` (`add_constraint`,
//! `set_constraint_margin`, `set_constraint_composition`, `COMPOSITIONS`, `constrains_by`) and `graph.rs`
//! (`draw_edge_keeping`). reflow2's order of steps is kept, with the changes of detailed design 6, section 3: the
//! margin, the composition and each target are checked before anything is written. The near-match check runs for a
//! new constraint and only reports, never refusing; a constraint says nothing of what it `replaces`. Nothing here
//! sums a budget: totals are worked out when read.

use graph::{Properties, Record, Value, Writer};
use schema::names;
use search::ReadsAlike;
use serde::Deserialize;

use crate::Refused;
use crate::calculation::{self, ToWorkOut, WorkedOut};
use crate::common::drawn::Drawn;
use crate::common::fields::{
    list_of_names, refuse_nulled_required, required_text, required_to_create, revise_or_create,
    source_note, unset_nulled,
};
use crate::common::keep_prior::{Revision, preserve_prior, revision_of};
use crate::common::near_match::{self, JudgedDistinct, SearchFirst, as_indexed, keep_the_choice};
use crate::common::resolve::{Unresolved, resolve};

/// How a constraint's parts add up (reflow2-core's `COMPOSITIONS`).
pub(crate) const COMPOSITIONS: [&str; 3] = ["sum", "path", "each"];

/// One record a new constraint binds, with what it adds to the total (reflow2's `ConstrainedTargetReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub target_id: String,
    pub target_type: Option<String>,
    pub contribution: Option<f64>,
    pub unit: Option<String>,
    pub source: Option<String>,
    pub basis: Option<String>,
    pub measured_at: Option<String>,
    pub note: Option<String>,
}

/// `add_constraint`'s arguments, decoded after `tools` has taken out the ones sent as null (reflow2's
/// `AddConstraintReq`, read through `Nullable`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddConstraint {
    pub id: String,
    pub name: Option<String>,
    pub statement: Option<String>,
    pub category: Option<String>,
    pub quantity: Option<String>,
    pub unit: Option<String>,
    pub limit_basis: Option<String>,
    pub claimed_by: Option<String>,
    pub taken_as_given: Option<bool>,
    pub statement_kind: Option<String>,
    pub source: Option<String>,
    pub source_reliability: Option<String>,
    pub information_credibility: Option<String>,
    pub reported_at: Option<String>,
    pub confidence: Option<String>,
    pub silent_on: Option<Vec<String>>,
    pub same_formula_as: Option<String>,
    pub variables: Option<Vec<String>>,
    pub fixes: Option<Vec<String>>,
    pub limit_source: Option<String>,
    pub limit_measured_at: Option<String>,
    pub limit: Option<f64>,
    pub objective: Option<f64>,
    pub margin: Option<f64>,
    pub direction: Option<String>,
    pub composition: Option<String>,
    pub distinct_from: Option<Vec<String>>,
    pub concern: Option<String>,
    pub priority: Option<String>,
    pub constrains: Option<Vec<Target>>,
    /// flo2-core's own: work the limit out and keep how.
    pub calculation: Option<ToWorkOut>,
}

/// What `add_constraint` wrote: the record as stored, read back through the batch, with the reply's named fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub record: Record,
    /// The links the call drew and found, for `edges_drawn`.
    pub drawn: Drawn,
    /// The `distinct_from` judgement the record keeps, when one was given.
    pub judged_distinct: Option<JudgedDistinct>,
    /// What the near-match check found, when it judged; a reply carries it only when it speaks.
    pub search_first: Option<SearchFirst>,
    /// What a revise moved, and where each earlier value is kept.
    pub revision: Option<Revision>,
    /// That `source` does not count as citing, for a statement in a line of reasoning nothing documents.
    pub source_note: Option<String>,
    /// The fields a null unset.
    pub unset: Vec<String>,
    /// How the limit was worked out, when the call gave a calculation.
    pub worked_out: Option<WorkedOut>,
    /// Any rebuild of the text index the check's ask made, to be reported beside the answer.
    pub rebuilt: Vec<search::Rebuilt>,
}

/// The kind's hint, in reflow2's words, whether or not `constrains` drew the links, as reflow2 gives it (its
/// end-of-batch clause is held back by `tools::hints::worded` when the call path's table says the caller has it).
pub const LOOP_HINT: &str =
    "loop: a Constraint binds what it CONSTRAINS — wire it, then run detect_gaps";

fn validation(property: &str, message: String) -> Refused {
    Refused::Refusal(format!(
        "Validation error on {}.{property}: {message}",
        names::record::CONSTRAINT
    ))
}

/// A contribution arithmetic can use, or none (reflow2's `constrains_by`, BL-58): a NaN or an infinity is refused.
pub(crate) fn finite(contribution: Option<f64>) -> Result<(), Refused> {
    match contribution {
        Some(c) if !c.is_finite() => Err(validation(
            "contribution",
            format!("must be a finite number, got {c}"),
        )),
        _ => Ok(()),
    }
}

/// Draw one CONSTRAINS link from `source` (a Constraint, or a DesignRule binding what it governs) to `t`'s record,
/// whose type is `target_type` (reflow2's `constrains_by` through `draw_edge_keeping`): a link already there keeps
/// the properties this call does not give, a unit or source is trimmed and kept only when not empty, and a basis
/// or source counts only with a contribution, as either describes a number. Answers whether the link was there.
///
/// flo2-core's own: a `source` that is the id of a quantity of the design, with no contribution beside it, is that
/// quantity's number, in the unit of the budget; and a contribution that is a quantity's number follows it from then on
/// ([`calculation::shares`]).
pub(crate) fn draw_constrains(
    batch: &mut dyn Writer,
    (source_type, source_id): (&str, &str),
    target_type: &str,
    t: &Target,
) -> Result<bool, Refused> {
    let present = batch.link(names::link::CONSTRAINS, source_id, &t.target_id)?;
    let was_present = present.is_some();
    let mut props: Properties = present.map(|l| l.properties).unwrap_or_default();
    let trimmed = |v: &Option<String>| {
        v.as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| Value::String(s.to_string()))
    };
    let share = match (source_type == names::record::CONSTRAINT, &t.source) {
        (true, Some(from)) => calculation::shares(batch, source_id, from.trim())?,
        _ => None,
    };
    let taken = share.as_ref().filter(|_| t.contribution.is_none());
    let contribution = t.contribution.or(taken.map(|s| s.number));
    let unit = taken
        .and_then(|s| s.unit.clone().map(Value::String))
        .or(trimmed(&t.unit));
    let given = [
        ("contribution", contribution.map(Value::Float)),
        ("unit", unit),
        (
            "basis",
            t.basis
                .clone()
                .filter(|_| contribution.is_some())
                .map(Value::String),
        ),
        (
            "source",
            trimmed(&t.source).filter(|_| contribution.is_some()),
        ),
        ("measured_at", t.measured_at.clone().map(Value::String)),
        ("note", t.note.clone().map(Value::String)),
    ];
    for (k, v) in given {
        if let Some(v) = v {
            props.insert(k.to_string(), v);
        }
    }
    let follows = share.filter(|s| s.is_held_by(&props));
    batch.put_link(
        names::link::CONSTRAINS,
        source_type,
        source_id,
        target_type,
        &t.target_id,
        props,
    )?;
    if let Some(share) = follows {
        share.is_followed_by(batch, source_id)?;
    }
    Ok(was_present)
}

/// The number a call gives a quantity: worked out by the calculation it sends, which is then where the number came from;
/// or as the call says it. A number worked out before is not written over by hand unless the call says where the new one
/// came from, since the next change of an input would undo it.
fn the_number(
    batch: &dyn Writer,
    args: &mut AddConstraint,
    prior: Option<&Record>,
    nulled: &[String],
) -> Result<Option<calculation::Ready>, Refused> {
    let id = args.id.clone();
    let Some(asked) = args.calculation.take() else {
        let by_hand = args.limit.is_some()
            || nulled.iter().any(|f| f == "limit")
            || args.unit.as_deref().is_some_and(|unit| {
                prior
                    .and_then(|p| p.properties.get("unit"))
                    .and_then(Value::as_str)
                    != Some(unit)
            });
        let says_whence = args.limit_source.is_some() || nulled.iter().any(|f| f == "limit_source");
        if by_hand
            && !says_whence
            && let Some(prior) = prior
            && let Some(source) = calculation::number_comes_from(batch, prior)?
        {
            return Err(Refused::Refusal(format!(
                "the number of '{id}' is worked out by '{source}' and follows its inputs, so a number or a unit \
                 written over it would not last: change the input that moved, or send a new `calculation`. When the \
                 number is no longer worked out, say where it comes from now (`limit_source`). Nothing was written"
            )));
        }
        return Ok(None);
    };
    for (field, given) in [
        ("limit", args.limit.is_some()),
        ("limit_basis", args.limit_basis.is_some()),
        ("limit_source", args.limit_source.is_some()),
    ] {
        if given {
            return Err(Refused::Refusal(format!(
                "`calculation` works out the limit and says where it came from, so leave `{field}` out. Nothing was \
                 written"
            )));
        }
    }
    let held = prior
        .and_then(|p| p.properties.get("unit"))
        .and_then(Value::as_str);
    if let (Some(a), Some(b)) = (asked.unit.as_deref(), args.unit.as_deref())
        && a.trim() != b.trim()
    {
        return Err(Refused::Refusal(format!(
            "`unit` is {b} and the calculation's `unit` is {a}: a quantity holds its number in one unit. Nothing was \
             written"
        )));
    }
    let unit = args.unit.as_deref().or(held);
    let own = (calculation::id_for(&id, None), id.as_str());
    let ready = calculation::work_out(batch, "`calculation`", &asked, own, unit)?;
    let Some((number, its_unit)) = ready.number() else {
        return Err(Refused::Refusal(format!(
            "`calculation`: it gives {}, and a limit is a number. Nothing was written",
            ready.value()
        )));
    };
    let its_unit = Some(its_unit.to_string()).filter(|u| !u.is_empty());
    args.limit = Some(number);
    args.limit_basis = Some("computed".into());
    args.limit_source = Some(ready.id().to_string());
    args.unit = asked
        .unit
        .or(args.unit.take())
        .or_else(|| held.map(str::to_string))
        .or(its_unit);
    if args.direction.is_none() && !prior.is_some_and(|p| p.properties.contains_key("direction")) {
        args.direction = Some("setpoint".into());
    }
    Ok(Some(ready))
}

/// Make or revise a constraint through `batch` (reflow2's `add_constraint`). `nulled` names the arguments the call
/// sent as null; a null `constrains` is not an unset, as in reflow2.
pub fn add(
    batch: &mut dyn Writer,
    search: &dyn ReadsAlike,
    mut args: AddConstraint,
    nulled: &[String],
) -> Result<Added, Refused> {
    let tool = "add_constraint";
    let id = args.id.clone();
    let source_given = args.source.is_some();
    let nulled: Vec<String> = nulled
        .iter()
        .filter(|f| *f != "constrains" && *f != "calculation")
        .cloned()
        .collect();
    let prior = batch.record(names::record::CONSTRAINT, &id)?;
    let required = required_text(
        prior.as_ref(),
        &[
            ("name", args.name.as_deref()),
            ("statement", args.statement.as_deref()),
        ],
    );
    refuse_nulled_required(names::record::CONSTRAINT, &["name", "statement"], &nulled)
        .map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        let missing: Vec<&str> = required.missing.iter().map(String::as_str).collect();
        return Err(Refused::Refusal(required_to_create(
            names::record::CONSTRAINT,
            &id,
            &missing,
        )));
    }

    let ready = the_number(&*batch, &mut args, prior.as_ref(), &nulled)?;

    // Every field, checked before anything is written and in the order reflow2's writes met them: the core
    // constructor's fields, then the optional ones, the flag, the provenance, the lists, the margin and the
    // composition; then each target. A limit with no direction stated, on a record that has none, is a maximum.
    let name = required.get("name").to_string();
    let statement = required.get("statement").to_string();
    let had_direction = prior
        .as_ref()
        .is_some_and(|p| p.properties.contains_key("direction"));
    let direction = match (args.direction, args.limit) {
        (Some(d), _) => Some(d),
        (None, Some(_)) if !had_direction => Some("maximum".to_string()),
        _ => None,
    };
    let text = |v: Option<String>| v.map(Value::String);
    let float = |v: Option<f64>| v.map(Value::Float);
    let mut fields: Vec<(&str, Option<Value>)> = vec![
        ("name", Some(Value::String(name.clone()))),
        ("statement", Some(Value::String(statement.clone()))),
        ("category", text(args.category)),
        ("quantity", text(args.quantity)),
        ("limit", float(args.limit)),
        ("objective", float(args.objective)),
        ("direction", text(direction)),
        ("concern", text(args.concern)),
        ("priority", text(args.priority)),
        ("unit", text(args.unit)),
        ("limit_basis", text(args.limit_basis)),
        ("limit_source", text(args.limit_source)),
        ("limit_measured_at", text(args.limit_measured_at)),
        ("taken_as_given", args.taken_as_given.map(Value::Bool)),
        ("source", text(args.source)),
        ("statement_kind", text(args.statement_kind)),
        ("claimed_by", text(args.claimed_by)),
        ("source_reliability", text(args.source_reliability)),
        (
            "information_credibility",
            text(args.information_credibility),
        ),
        ("reported_at", text(args.reported_at)),
        ("confidence", text(args.confidence)),
        ("same_formula_as", text(args.same_formula_as)),
    ];
    let schema = schema::the_schema();
    for (field, value) in &fields {
        if let Some(v) = value
            && let Some(refusal) = schema.check_value(names::record::CONSTRAINT, field, v)
        {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }
    for (field, list) in [
        ("variables", &args.variables),
        ("silent_on", &args.silent_on),
        ("fixes", &args.fixes),
    ] {
        if let Some(items) = list {
            let names = list_of_names(field, items).map_err(Refused::Refusal)?;
            if let Some(refusal) = schema.check_value(names::record::CONSTRAINT, field, &names) {
                return Err(Refused::Refusal(refusal.to_string()));
            }
            fields.push((field, Some(names)));
        }
    }
    if let Some(m) = args.margin {
        if m.is_nan() || m < 0.0 {
            return Err(validation(
                "margin",
                format!(
                    "{m} is not a margin: headroom is zero or more, in the limit's unit; to move the limit itself, \
                     set `limit`"
                ),
            ));
        }
        fields.push(("margin", Some(Value::Float(m))));
    }
    if let Some(c) = args.composition {
        if !COMPOSITIONS.contains(&c.as_str()) {
            return Err(validation(
                "composition",
                format!(
                    "`{c}` is not a composition: `sum` (every contribution adds — mass, cost), `path` (the heaviest \
                     dependency path — end-to-end latency, where parallel branches overlap) or `each` (every part \
                     meets the limit on its own — a setback, a clearance; the worst part is judged)"
                ),
            ));
        }
        fields.push(("composition", Some(Value::String(c))));
    }
    let mut targets: Vec<(Target, String)> = Vec::new();
    for t in args.constrains.clone().into_iter().flatten() {
        let target_type = match resolve(
            &*batch,
            t.target_type.as_deref(),
            &t.target_id,
            "target_type",
        ) {
            Ok(ty) => ty,
            Err(Unresolved::Refusal(words)) => return Err(Refused::Refusal(words)),
            Err(Unresolved::Failure(words)) => return Err(Refused::Failure(words)),
        };
        finite(t.contribution)?;
        targets.push((t, target_type));
    }
    let set: Properties = fields
        .into_iter()
        .filter_map(|(field, value)| value.map(|v| (field.to_string(), v)))
        .collect();

    // The near-match check, for a new constraint only, scored on what reflow2's constructor had written when it
    // searched: every field above. It reports and never refuses.
    let mut search_first = None;
    let mut rebuilt = Vec::new();
    if prior.is_none() {
        let new = as_indexed(batch, names::record::CONSTRAINT, &id, &set)?;
        let found = near_match::search_first(batch, search, &new, &format!("{name} {statement}"))?;
        search_first = found.found;
        rebuilt = found.rebuilt;
    }

    revise_or_create(batch, names::record::CONSTRAINT, &id, set)?;
    let mut drawn = Drawn::default();
    let kept = keep_the_choice(
        batch,
        names::record::CONSTRAINT,
        &id,
        tool,
        &[],
        args.distinct_from.as_deref(),
        &mut drawn,
    )?;
    for (t, target_type) in targets {
        let was_present =
            draw_constrains(batch, (names::record::CONSTRAINT, &id), &target_type, &t)?;
        if was_present {
            drawn.found(&id, names::link::CONSTRAINS, &t.target_id);
        } else {
            drawn.drew(&id, names::link::CONSTRAINS, &t.target_id);
        }
    }
    let worked_out = match ready {
        Some(ready) => Some(calculation::keep(
            batch,
            ready,
            (names::record::CONSTRAINT, &id),
            &mut drawn,
        )?),
        None => None,
    };
    let unset = unset_nulled(batch, names::record::CONSTRAINT, &id, &nulled)?;
    let record = batch
        .record(names::record::CONSTRAINT, &id)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "the Constraint '{id}' was written and is not there"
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
        judged_distinct: kept.judged,
        search_first,
        revision,
        source_note,
        unset,
        worked_out,
        rebuilt,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;

    fn args(id: &str) -> AddConstraint {
        AddConstraint {
            id: id.into(),
            name: Some("The drone weighs under 250 g".into()),
            statement: Some("The drone's take-off mass stays under 250 grams.".into()),
            ..Default::default()
        }
    }

    fn target(id: &str, contribution: Option<f64>) -> Target {
        Target {
            target_id: id.into(),
            contribution,
            ..Default::default()
        }
    }

    #[test]
    fn a_limit_with_no_direction_is_a_maximum_and_the_schemas_defaults_are_filled() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("con:a");
        a.limit = Some(250.0);
        a.unit = Some("g".into());
        let added = add(&mut b, &s, a, &[]).unwrap();
        let p = &added.record.properties;
        assert_eq!(p["direction"], Value::String("maximum".into()));
        assert_eq!(p["limit"], Value::Float(250.0));
        assert_eq!(p["category"], Value::String("technical".into()));
        assert_eq!(p["priority"], Value::String("medium".into()));
        // A revise that moves the limit keeps the direction the record has.
        b.change_record(
            names::record::CONSTRAINT,
            "con:a",
            Properties::from_iter([("direction".to_string(), Value::String("minimum".into()))]),
            &[],
        )
        .unwrap();
        let mut a = args("con:a");
        a.limit = Some(240.0);
        let added = add(&mut b, &s, a, &[]).unwrap();
        assert_eq!(
            added.record.properties["direction"],
            Value::String("minimum".into())
        );
        assert!(added.revision.is_some());
    }

    #[test]
    fn its_targets_are_drawn_with_what_each_adds() {
        let (d, s) = design();
        put(
            &d,
            "Component",
            "comp:frame",
            &[("name", "Frame"), ("purpose", "Holds the parts.")],
        );
        let mut b = batch(&d);
        let mut a = args("con:a");
        let mut t = target("comp:frame", Some(80.0));
        t.unit = Some(" g ".into());
        t.source = Some("datasheet".into());
        t.basis = Some("measured".into());
        a.constrains = Some(vec![t]);
        let added = add(&mut b, &s, a, &["constrains".to_string()]).unwrap();
        assert_eq!(added.drawn.drawn.len(), 1);
        assert!(
            added.unset.is_empty(),
            "a null `constrains` is not an unset"
        );
        let link = b
            .link("CONSTRAINS", "con:a", "comp:frame")
            .unwrap()
            .unwrap();
        assert_eq!(link.properties["contribution"], Value::Float(80.0));
        assert_eq!(link.properties["unit"], Value::String("g".into()));
        assert_eq!(link.properties["source"], Value::String("datasheet".into()));
        // Drawn again with no contribution: the stored one is kept, and a source without one is not written.
        let mut a = args("con:a");
        let mut t = target("comp:frame", None);
        t.source = Some("estimate".into());
        a.constrains = Some(vec![t]);
        let added = add(&mut b, &s, a, &[]).unwrap();
        assert_eq!(added.drawn.already_present.len(), 1);
        let link = b
            .link("CONSTRAINS", "con:a", "comp:frame")
            .unwrap()
            .unwrap();
        assert_eq!(link.properties["contribution"], Value::Float(80.0));
        assert_eq!(link.properties["source"], Value::String("datasheet".into()));
    }

    #[test]
    fn a_bad_margin_or_composition_is_refused_in_reflow2s_words_and_nothing_is_written() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("con:a");
        a.margin = Some(-1.0);
        assert_eq!(
            refusal(add(&mut b, &s, a, &[])),
            "Validation error on Constraint.margin: -1 is not a margin: headroom is zero or more, in the limit's \
             unit; to move the limit itself, set `limit`"
        );
        let mut a = args("con:a");
        a.composition = Some("max".into());
        assert!(refusal(add(&mut b, &s, a, &[])).starts_with(
            "Validation error on Constraint.composition: `max` is not a composition: `sum`"
        ));
        assert!(
            b.record(names::record::CONSTRAINT, "con:a")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_bad_direction_is_refused_before_a_bad_margin_as_reflow2_met_them() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("con:a");
        a.direction = Some("sideways".into());
        a.margin = Some(-1.0);
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(
            words.starts_with("Validation error on Constraint.direction:"),
            "{words}"
        );
    }

    #[test]
    fn a_target_that_is_not_there_or_adds_no_finite_amount_is_refused() {
        let (d, s) = design();
        put(
            &d,
            "Component",
            "comp:frame",
            &[("name", "Frame"), ("purpose", "Holds the parts.")],
        );
        let mut b = batch(&d);
        let mut a = args("con:a");
        a.constrains = Some(vec![target("comp:none", None)]);
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(words.contains("comp:none"), "{words}");
        let mut a = args("con:a");
        a.constrains = Some(vec![target("comp:frame", Some(f64::INFINITY))]);
        assert_eq!(
            refusal(add(&mut b, &s, a, &[])),
            "Validation error on Constraint.contribution: must be a finite number, got inf"
        );
        assert!(
            b.record(names::record::CONSTRAINT, "con:a")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn lists_are_trimmed_sorted_and_kept_once() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = args("con:a");
        a.variables = Some(vec![" mass ".into(), "battery".into(), "mass".into()]);
        let added = add(&mut b, &s, a, &[]).unwrap();
        assert_eq!(
            added.record.properties["variables"],
            Value::List(vec![
                Value::String("battery".into()),
                Value::String("mass".into())
            ])
        );
    }
}
