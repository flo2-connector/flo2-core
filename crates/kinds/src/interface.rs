//! The interface unit (detailed design 6, section 2): the work of `add_interface` and `set_interface_spec`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`add_interface`, `set_interface_spec`),
//! `service.rs` (`IdName`, `InterfaceSpecReq`) and reflow2-core `graph.rs` (`add_interface`, `set_interface_spec`,
//! `set_interface_units`, `set_list_property`). reflow2's order of steps is kept: both sides of a new interface are
//! resolved and refused before anything is written, so an interface is never left holding half a seam.
//!
//! An interface's near-match check never refuses: what reads alike is reported in the reply and the interface is
//! written, as in reflow2.

use graph::{Properties, Record, Value, Writer};
use schema::names;
use search::ReadsAlike;
use serde::Deserialize;

use crate::Refused;
use crate::common::drawn::Drawn;
use crate::common::fields::{
    not_found, refuse_nulled_required, required_text, required_to_create, revise_or_create,
    unset_nulled,
};
use crate::common::keep_prior::{Revision, preserve_prior, revision_of};
use crate::common::near_match::{self, SearchFirst, as_indexed};
use crate::common::resolve::{Unresolved, resolve_or};

/// `add_interface`'s arguments, decoded after `tools` has taken out the ones sent as null (reflow2's `IdName`,
/// read through `Nullable`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddInterface {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub spec: Option<String>,
    pub provided_by: Option<Vec<String>>,
    pub consumed_by: Option<Vec<String>>,
}

/// What `add_interface` wrote: the record as stored, read back through the batch, with the reply's named fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub record: Record,
    /// The sides the call drew and found, for `edges_drawn`.
    pub drawn: Drawn,
    /// The kind's hint, as flo2-core gives it.
    pub loop_hint: &'static str,
    /// What the near-match check found, when it judged; a reply carries it only when it speaks.
    pub search_first: Option<SearchFirst>,
    /// What a revise moved, and where each earlier value is kept.
    pub revision: Option<Revision>,
    /// The fields a null unset.
    pub unset: Vec<String>,
    /// Any rebuild of the text index the check's ask made, to be reported beside the answer.
    pub rebuilt: Vec<search::Rebuilt>,
}

/// The hint when the call named a side. reflow2 goes on ", then run detect_defects (check-health) when the batch
/// lands" unless the batch already said so; flo2-core does not keep `detect_defects`, so the hint always ends
/// here (interface 10, rule 7 and section 8).
pub(crate) const SIDES_DRAWN_HINT: &str =
    "loop: structural change — the sides named here are drawn";

/// The hint when the call named no side, ending where [`SIDES_DRAWN_HINT`] does.
pub(crate) const NAME_ITS_SIDES_HINT: &str =
    "loop: structural change — name its sides with provided_by/consumed_by";

/// The two arguments that are sides and not properties: a null for either means none.
const SIDES: [&str; 2] = ["provided_by", "consumed_by"];

/// Make or revise an interface through `batch` (reflow2's `add_interface`). `nulled` names the arguments the call
/// sent as null.
pub fn add(
    batch: &mut dyn Writer,
    search: &dyn ReadsAlike,
    args: AddInterface,
    nulled: &[String],
) -> Result<Added, Refused> {
    let ty = names::record::INTERFACE;
    let id = args.id.clone();
    let prior = batch.record(ty, &id)?;
    let nulled: Vec<String> = nulled
        .iter()
        .filter(|f| !SIDES.contains(&f.as_str()))
        .cloned()
        .collect();
    let required = required_text(prior.as_ref(), &[("name", args.name.as_deref())]);
    refuse_nulled_required(ty, &["name"], &nulled).map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        let missing: Vec<&str> = required.missing.iter().map(String::as_str).collect();
        return Err(Refused::Refusal(required_to_create(ty, &id, &missing)));
    }

    // The two sides, each resolved and refused before anything is written.
    let provided_by = args.provided_by.unwrap_or_default();
    let consumed_by = args.consumed_by.unwrap_or_default();
    for side in &provided_by {
        if batch.record(names::record::COMPONENT, side)?.is_none() {
            return Err(Refused::Refusal(format!(
                "`provided_by` names '{side}', and there is no Component '{side}' in this design, so nothing was \
                 written. Create it first, or leave it out and draw it later with a `draw_edges` item `provides`."
            )));
        }
    }
    let mut consumers: Vec<(String, &str)> = Vec::new();
    for side in &consumed_by {
        let side_type = resolve_or(&*batch, None, side, "consumed_by", names::record::COMPONENT)
            .map_err(|u| match u {
                Unresolved::Refusal(words) => Refused::Refusal(words),
                Unresolved::Failure(words) => Refused::Failure(words),
            })?;
        if batch.record(&side_type, side)?.is_none() {
            return Err(Refused::Refusal(format!(
                "`consumed_by` names '{side}', and there is no {side_type} '{side}' in this design, so nothing \
                 was written. Create it first, or leave it out and draw it later with a `draw_edges` item \
                 `consumes`."
            )));
        }
        consumers.push((side_type, side));
    }

    let name = required.get("name").to_string();
    let mut set = Properties::new();
    set.insert("name".into(), Value::String(name.clone()));
    for (field, given) in [("description", args.description), ("spec", args.spec)] {
        if let Some(v) = given {
            set.insert(field.into(), Value::String(v));
        }
    }
    let schema = schema::the_schema();
    for field in ["name", "description", "spec"] {
        if let Some(v) = set.get(field)
            && let Some(refusal) = schema.check_value(ty, field, v)
        {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }

    // What already reads like the name, for a new interface only. It is reported and never refuses.
    let mut search_first = None;
    let mut rebuilt = Vec::new();
    if prior.is_none() {
        let new = as_indexed(batch, ty, &id, &set)?;
        let found = near_match::search_first(batch, search, &new, &name)?;
        search_first = found.found;
        rebuilt = found.rebuilt;
    }

    revise_or_create(batch, ty, &id, set)?;
    let unset = unset_nulled(batch, ty, &id, &nulled)?;

    // The sides, each named in the reply; a side already drawn is reported and not drawn twice.
    let mut drawn = Drawn::default();
    let sides = provided_by
        .iter()
        .map(|side| {
            (
                names::link::PROVIDES,
                names::record::COMPONENT,
                side.as_str(),
            )
        })
        .chain(
            consumers
                .iter()
                .map(|(side_type, side)| (names::link::CONSUMES, side_type.as_str(), *side)),
        );
    for (link_type, side_type, side) in sides {
        if drawn.classify(&*batch, side, link_type, &id)? {
            continue;
        }
        batch.put_link(link_type, side_type, side, ty, &id, Properties::new())?;
    }
    let sides_named = !provided_by.is_empty() || !consumers.is_empty();

    let record = batch.record(ty, &id)?.ok_or_else(|| {
        Refused::Failure(format!("the Interface '{id}' was written and is not there"))
    })?;
    let revision = match &prior {
        Some(prior) => {
            preserve_prior(batch, prior, &record.properties)?;
            Some(revision_of(&*batch, prior, &record.properties)?)
        }
        None => None,
    };
    Ok(Added {
        record,
        drawn,
        loop_hint: if sides_named {
            SIDES_DRAWN_HINT
        } else {
            NAME_ITS_SIDES_HINT
        },
        search_first,
        revision,
        unset,
        rebuilt,
    })
}

/// `set_interface_spec`'s arguments (reflow2's `InterfaceSpecReq`). A null leaves a field alone, as leaving it
/// out does.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetInterfaceSpec {
    #[serde(alias = "id", alias = "node_id")]
    pub interface_id: String,
    pub medium: Option<String>,
    pub paradigm: Option<String>,
    pub payload_format: Option<String>,
    pub payload_schema: Option<String>,
    pub endpoint: Option<String>,
    pub operations: Option<String>,
    pub auth: Option<String>,
    pub transport_security: Option<String>,
    pub error_model: Option<String>,
    pub units: Option<Vec<String>>,
}

/// State what a consumer of an interface must agree with (reflow2's `set_interface_spec`): each field given is
/// written and every other property is kept, so a contract can be filled in over time. `units` is stored as given,
/// each entry trimmed and an empty one dropped, in the order given. Answers the record as stored. No earlier copy
/// is kept, as in reflow2.
///
/// reflow2's tool has words of its own for an `auth` outside its list (a role where a mechanism belongs). No call
/// reaches them: the tool's published arguments list the mechanisms, so the call is refused before it runs, there
/// and here. The schema's own check stands behind that one here.
pub fn set_spec(batch: &mut dyn Writer, args: SetInterfaceSpec) -> Result<Record, Refused> {
    let ty = names::record::INTERFACE;
    let id = args.interface_id;
    let schema = schema::the_schema();
    if batch.record(ty, &id)?.is_none() {
        return Err(Refused::Refusal(not_found(ty, &id)));
    }
    let mut set = Properties::new();
    for (field, given) in [
        ("medium", args.medium),
        ("paradigm", args.paradigm),
        ("payload_format", args.payload_format),
        ("payload_schema", args.payload_schema),
        ("endpoint", args.endpoint),
        ("operations", args.operations),
        ("auth", args.auth),
        ("transport_security", args.transport_security),
        ("error_model", args.error_model),
    ] {
        if let Some(v) = given {
            set.insert(field.into(), Value::String(v));
        }
    }
    if let Some(units) = args.units {
        let cleaned: Vec<Value> = units
            .iter()
            .map(|u| u.trim())
            .filter(|u| !u.is_empty())
            .map(|u| Value::String(u.to_string()))
            .collect();
        set.insert("units".into(), Value::List(cleaned));
    }
    for (field, v) in &set {
        if let Some(refusal) = schema.check_value(ty, field, v) {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }
    revise_or_create(batch, ty, &id, set)?;
    batch.record(ty, &id)?.ok_or_else(|| {
        Refused::Failure(format!("the Interface '{id}' was written and is not there"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;
    use graph::stand_in::StandInDesign;

    fn parts(d: &StandInDesign) {
        put(
            d,
            "Component",
            "cmp:gauge",
            &[("name", "Gauge"), ("purpose", "Reads the tank.")],
        );
        put(
            d,
            "Component",
            "cmp:controller",
            &[("name", "Controller"), ("purpose", "Runs the barn.")],
        );
        put(d, "Actor", "act:farmer", &[("name", "Farmer")]);
    }

    fn named(id: &str, name: &str) -> AddInterface {
        AddInterface {
            id: id.into(),
            name: Some(name.into()),
            ..Default::default()
        }
    }

    #[test]
    fn a_new_interface_says_nothing_it_was_not_told() {
        let (d, s) = design();
        let mut b = batch(&d);
        let added = add(&mut b, &s, named("ifc:level", "Tank level"), &[]).unwrap();
        let p = &added.record.properties;
        for field in [
            "medium",
            "paradigm",
            "payload_format",
            "auth",
            "transport_security",
        ] {
            assert_eq!(p[field], Value::String("unspecified".into()), "{field}");
        }
        assert_eq!(p["designation"], Value::String("internal".into()));
        assert_eq!(added.loop_hint, NAME_ITS_SIDES_HINT);
        assert!(added.drawn.is_empty());
    }

    #[test]
    fn its_sides_are_drawn_in_the_call_and_a_side_already_there_is_reported() {
        let (d, s) = design();
        parts(&d);
        let mut b = batch(&d);
        let mut a = named("ifc:level", "Tank level");
        a.provided_by = Some(vec!["cmp:gauge".into()]);
        a.consumed_by = Some(vec!["cmp:controller".into(), "act:farmer".into()]);
        let added = add(&mut b, &s, a, &[]).unwrap();
        b.commit().unwrap();
        assert_eq!(
            added.drawn.drawn,
            [
                "cmp:gauge PROVIDES ifc:level",
                "cmp:controller CONSUMES ifc:level",
                "act:farmer CONSUMES ifc:level"
            ]
        );
        assert_eq!(added.loop_hint, SIDES_DRAWN_HINT);
        assert!(
            d.view()
                .link("CONSUMES", "act:farmer", "ifc:level")
                .unwrap()
                .is_some()
        );

        let mut b = batch(&d);
        let again = add(
            &mut b,
            &s,
            AddInterface {
                id: "ifc:level".into(),
                provided_by: Some(vec!["cmp:gauge".into(), "cmp:controller".into()]),
                ..Default::default()
            },
            &[],
        )
        .unwrap();
        assert_eq!(
            again.drawn.already_present,
            ["cmp:gauge PROVIDES ifc:level"]
        );
        assert_eq!(again.drawn.drawn, ["cmp:controller PROVIDES ifc:level"]);
    }

    #[test]
    fn a_side_that_is_not_there_is_refused_before_anything_is_written() {
        let (d, s) = design();
        parts(&d);
        let mut b = batch(&d);
        let mut a = named("ifc:lost", "Lost seam");
        a.provided_by = Some(vec!["cmp:gauge".into(), "cmp:nothing".into()]);
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(
            words.starts_with("`provided_by` names 'cmp:nothing'"),
            "{words}"
        );
        let mut a = named("ifc:lost", "Lost seam");
        a.consumed_by = Some(vec!["nothing-at-all".into()]);
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(
            words.contains("there is no Component 'nothing-at-all' in this design"),
            "{words}"
        );
        // A provider is a part: an actor is not one.
        let mut a = named("ifc:lost", "Lost seam");
        a.provided_by = Some(vec!["act:farmer".into()]);
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(
            words.contains("there is no Component 'act:farmer'"),
            "{words}"
        );
        b.commit().unwrap();
        assert!(d.view().record("Interface", "ifc:lost").unwrap().is_none());
    }

    #[test]
    fn a_null_for_a_side_means_none_and_a_null_for_the_name_is_refused() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut a = named("ifc:run", "Run command");
        a.description = Some("Starts the pump.".into());
        add(&mut b, &s, a, &[]).unwrap();
        b.commit().unwrap();
        let bare = || AddInterface {
            id: "ifc:run".into(),
            ..Default::default()
        };
        let mut b = batch(&d);
        let kept = add(
            &mut b,
            &s,
            bare(),
            &["consumed_by".into(), "provided_by".into()],
        )
        .unwrap();
        assert!(kept.unset.is_empty() && kept.drawn.is_empty());
        let unset = add(&mut b, &s, bare(), &["description".into()]).unwrap();
        assert_eq!(unset.unset, ["description"]);
        assert!(!unset.record.properties.contains_key("description"));
        let words = refusal(add(&mut b, &s, bare(), &["name".into()]));
        assert!(
            words.starts_with("`name` is REQUIRED on Interface"),
            "{words}"
        );
    }

    #[test]
    fn a_contract_is_filled_in_a_field_at_a_time_and_the_rest_is_kept() {
        let (d, s) = design();
        let mut b = batch(&d);
        add(&mut b, &s, named("ifc:level", "Tank level"), &[]).unwrap();
        let first = set_spec(
            &mut b,
            SetInterfaceSpec {
                interface_id: "ifc:level".into(),
                medium: Some("REST".into()),
                auth: Some("oauth2".into()),
                units: Some(vec![
                    "level=mm".into(),
                    " volume = L ".into(),
                    String::new(),
                ]),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            first.properties["units"],
            Value::List(vec![
                Value::String("level=mm".into()),
                Value::String("volume = L".into())
            ])
        );
        let second = set_spec(
            &mut b,
            SetInterfaceSpec {
                interface_id: "ifc:level".into(),
                paradigm: Some("batch".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let p = &second.properties;
        assert_eq!(p["medium"], Value::String("REST".into()));
        assert_eq!(p["auth"], Value::String("oauth2".into()));
        assert_eq!(p["paradigm"], Value::String("batch".into()));
        assert_eq!(p["name"], Value::String("Tank level".into()));
        assert_eq!(p["units"], first.properties["units"]);
    }

    #[test]
    fn a_value_outside_a_fields_list_is_refused_and_nothing_is_written() {
        let (d, s) = design();
        let mut b = batch(&d);
        add(&mut b, &s, named("ifc:level", "Tank level"), &[]).unwrap();
        let words = refusal(set_spec(
            &mut b,
            SetInterfaceSpec {
                interface_id: "ifc:level".into(),
                medium: Some("REST".into()),
                auth: Some("admin".into()),
                ..Default::default()
            },
        ));
        assert!(words.contains("auth"), "{words}");
        let stored = b.record("Interface", "ifc:level").unwrap().unwrap();
        assert_eq!(
            stored.properties["medium"],
            Value::String("unspecified".into())
        );
    }

    #[test]
    fn an_interface_that_is_not_there_is_not_made() {
        let (d, _s) = design();
        let mut b = batch(&d);
        let words = refusal(set_spec(
            &mut b,
            SetInterfaceSpec {
                interface_id: "ifc:nothing".into(),
                medium: Some("REST".into()),
                ..Default::default()
            },
        ));
        assert!(
            words.starts_with("Node not found: Interface ifc:nothing."),
            "{words}"
        );
    }
}
