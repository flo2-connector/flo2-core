//! The part unit (detailed design 6, section 2): the work of `add_component`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`add_component`), `service.rs`
//! (`ComponentReq`) and reflow2-core `graph.rs` (`add_component`). reflow2's order of steps is kept, with the
//! change of detailed design 6, section 3: a new part is scored by the near-match check before it is written
//! (choice K2), so a refusal needs no undo.
//!
//! The tool's `description` is stored as the part's `purpose`, as in reflow2: a null for `description` therefore
//! names no property of a part and unsets nothing.
//!
//! reflow2's reply ends with a hint to run its defect report when the batch lands. flo2-core does not keep that
//! tool, so a part is written with no hint (interface 10, rule 7 and section 8).

use graph::{Properties, Record, Value, Writer};
use schema::names;
use search::ReadsAlike;
use serde::Deserialize;

use crate::common::drawn::Drawn;
use crate::common::fields::{
    refuse_nulled_required, required_text, required_to_create, revise_or_create, unset_nulled,
};
use crate::common::keep_prior::{Revision, preserve_prior, revision_of};
use crate::common::near_match::{
    self, JudgedDistinct, SearchFirst, Supersession, as_indexed, check_replaces, keep_the_choice,
    refuse_unless_deliberate,
};
use crate::{Refused, checked};

/// `add_component`'s arguments, decoded after `tools` has taken out the ones sent as null (reflow2's
/// `ComponentReq`, read through `Nullable`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddComponent {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub level: Option<String>,
    pub kind: Option<String>,
    pub distinct_from: Option<Vec<String>>,
    pub replaces: Option<Vec<String>>,
    pub tier: Option<String>,
    pub status: Option<String>,
}

/// What `add_component` wrote: the record as stored, read back through the batch, with the reply's named fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub record: Record,
    /// The links the call drew and found, for `edges_drawn`.
    pub drawn: Drawn,
    /// Each record the call replaced.
    pub replaced: Vec<Supersession>,
    /// The `distinct_from` judgement the record keeps, when one was given.
    pub judged_distinct: Option<JudgedDistinct>,
    /// What the near-match check found, when it judged; a reply carries it only when it speaks.
    pub search_first: Option<SearchFirst>,
    /// What a revise moved, and where each earlier value is kept.
    pub revision: Option<Revision>,
    /// The fields a null unset.
    pub unset: Vec<String>,
    /// Any rebuild of the text index the check's ask made, to be reported beside the answer.
    pub rebuilt: Vec<search::Rebuilt>,
}

/// The property a part's `description` is stored in.
const PURPOSE: &str = "purpose";

/// Make or revise a part through `batch` (reflow2's `add_component`). `nulled` names the arguments the call sent
/// as null.
pub fn add(
    batch: &mut dyn Writer,
    search: &dyn ReadsAlike,
    args: AddComponent,
    nulled: &[String],
) -> Result<Added, Refused> {
    let tool = "add_component";
    let ty = names::record::COMPONENT;
    let id = args.id.clone();
    let prior = batch.record(ty, &id)?;
    let required = required_text(
        prior.as_ref(),
        &[
            ("name", args.name.as_deref()),
            (PURPOSE, args.description.as_deref()),
        ],
    );
    refuse_nulled_required(ty, &["name", PURPOSE], nulled).map_err(Refused::Refusal)?;
    if !required.missing.is_empty() {
        // Named as the caller sends them. reflow2 names the property here, which `add_component` does not take.
        let as_sent = |field: &'_ String| match field.as_str() {
            PURPOSE => "description",
            _ => "name",
        };
        let missing: Vec<&str> = required.missing.iter().map(as_sent).collect();
        return Err(Refused::Refusal(required_to_create(ty, &id, &missing)));
    }
    let replaces = args.replaces.clone().unwrap_or_default();
    let distinct_from = args.distinct_from.clone().unwrap_or_default();
    checked(check_replaces(&*batch, ty, &id, &replaces, &distinct_from))?;

    // What reflow2's constructor had written when it searched: the name, purpose and level, then `tier`, `kind`
    // and `status`.
    let name = required.get("name").to_string();
    let purpose = required.get(PURPOSE).to_string();
    let mut set = Properties::new();
    set.insert("name".into(), Value::String(name.clone()));
    set.insert(PURPOSE.into(), Value::String(purpose.clone()));
    for (field, given) in [
        ("level", args.level),
        ("tier", args.tier),
        ("kind", args.kind),
        ("status", args.status),
    ] {
        if let Some(v) = given {
            set.insert(field.into(), Value::String(v));
        }
    }
    // Each field is checked before the near-match check, as reflow2's write met them first.
    let schema = schema::the_schema();
    for field in ["name", PURPOSE, "level", "tier", "kind", "status"] {
        if let Some(v) = set.get(field)
            && let Some(refusal) = schema.check_value(ty, field, v)
        {
            return Err(Refused::Refusal(refusal.to_string()));
        }
    }

    // The near-match check, for a new part only (reflow2 checked only a record that did not exist).
    let mut search_first = None;
    let mut rebuilt = Vec::new();
    if prior.is_none() {
        let new = as_indexed(batch, ty, &id, &set)?;
        let found = near_match::search_first(batch, search, &new, &format!("{name} {purpose}"))?;
        refuse_unless_deliberate(
            found.found.as_ref(),
            &distinct_from,
            &replaces,
            &id,
            ty,
            false,
            &[],
        )
        .map_err(Refused::Refusal)?;
        search_first = found.found;
        rebuilt = found.rebuilt;
    }

    revise_or_create(batch, ty, &id, set)?;
    let mut drawn = Drawn::default();
    let kept = keep_the_choice(
        batch,
        ty,
        &id,
        tool,
        &replaces,
        args.distinct_from.as_deref(),
        &mut drawn,
    )?;
    let unset = unset_nulled(batch, ty, &id, nulled)?;
    let record = batch.record(ty, &id)?.ok_or_else(|| {
        Refused::Failure(format!("the Component '{id}' was written and is not there"))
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
        replaced: kept.replaced,
        judged_distinct: kept.judged,
        search_first,
        revision,
        unset,
        rebuilt,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;

    const NAME: &str = "Feed pump";
    const DESCRIPTION: &str =
        "Moves the feed from the tank to the trough twice a day, at dawn and again at dusk.";

    fn args(id: &str) -> AddComponent {
        AddComponent {
            id: id.into(),
            name: Some(NAME.into()),
            description: Some(DESCRIPTION.into()),
            ..Default::default()
        }
    }

    #[test]
    fn a_new_part_lands_planned_at_the_lowest_level_with_its_description_as_its_purpose() {
        let (d, s) = design();
        let mut b = batch(&d);
        let added = add(&mut b, &s, args("cmp:pump"), &[]).unwrap();
        b.commit().unwrap();
        let p = &added.record.properties;
        assert_eq!(p["status"], Value::String("planned".into()));
        assert_eq!(p["level"], Value::String("component".into()));
        assert_eq!(p[PURPOSE], Value::String(DESCRIPTION.into()));
        assert!(!p.contains_key("description"));
        assert!(added.revision.is_none() && added.drawn.is_empty());
    }

    #[test]
    fn a_new_part_needs_its_name_and_its_purpose() {
        let (d, s) = design();
        let mut b = batch(&d);
        let words = refusal(add(
            &mut b,
            &s,
            AddComponent {
                id: "cmp:bare".into(),
                ..Default::default()
            },
            &[],
        ));
        assert!(
            words.starts_with("`name`, `description` are required to CREATE Component 'cmp:bare'"),
            "{words}"
        );
    }

    #[test]
    fn a_revise_keeps_what_it_was_not_passed() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut first = args("cmp:pump");
        first.level = Some("subsystem".into());
        first.kind = Some("service".into());
        add(&mut b, &s, first, &[]).unwrap();
        b.commit().unwrap();
        let mut b = batch(&d);
        let revised = add(
            &mut b,
            &s,
            AddComponent {
                id: "cmp:pump".into(),
                status: Some("realized".into()),
                ..Default::default()
            },
            &[],
        )
        .unwrap();
        let p = &revised.record.properties;
        assert_eq!(p["name"], Value::String(NAME.into()));
        assert_eq!(p["level"], Value::String("subsystem".into()));
        assert_eq!(p["kind"], Value::String("service".into()));
        assert_eq!(p["status"], Value::String("realized".into()));
        assert!(revised.revision.is_some());
    }

    #[test]
    fn a_null_unsets_a_kind_and_never_a_name_or_a_status() {
        let (d, s) = design();
        let mut b = batch(&d);
        let mut first = args("cmp:pump");
        first.kind = Some("service".into());
        add(&mut b, &s, first, &[]).unwrap();
        b.commit().unwrap();
        let bare = || AddComponent {
            id: "cmp:pump".into(),
            ..Default::default()
        };
        let mut b = batch(&d);
        let unset = add(&mut b, &s, bare(), &["kind".into()]).unwrap();
        assert_eq!(unset.unset, ["kind"]);
        assert!(!unset.record.properties.contains_key("kind"));
        // `description` is the argument's name; a part holds `purpose`, so the null names no property.
        let kept = add(&mut b, &s, bare(), &["description".into()]).unwrap();
        assert!(kept.unset.is_empty());
        assert_eq!(
            kept.record.properties[PURPOSE],
            Value::String(DESCRIPTION.into())
        );
        let words = refusal(add(&mut b, &s, bare(), &["name".into()]));
        assert!(
            words.starts_with("`name` is REQUIRED on Component"),
            "{words}"
        );
        let words = refusal(add(&mut b, &s, bare(), &["status".into()]));
        assert!(
            words.starts_with("`status` on Component cannot be unset"),
            "{words}"
        );
    }

    #[test]
    fn a_part_in_the_same_words_is_refused_until_the_writer_chooses() {
        let (d, s) = design();
        put(
            &d,
            "Component",
            "cmp:old",
            &[("name", NAME), (PURPOSE, DESCRIPTION)],
        );
        put(
            &d,
            "Capability",
            "cap:feed",
            &[("name", "Feeds"), ("description", "It feeds.")],
        );
        let mut b = batch(&d);
        b.put_link(
            "ALLOCATED_TO",
            "Capability",
            "cap:feed",
            "Component",
            "cmp:old",
            Properties::new(),
        )
        .unwrap();
        b.commit().unwrap();

        let mut b = batch(&d);
        let words = refusal(add(&mut b, &s, args("cmp:new"), &[]));
        assert!(words.contains("`cmp:new` was NOT created"), "{words}");
        assert!(words.contains("cmp:old (Component)"), "{words}");
        drop(b);
        assert!(d.view().record("Component", "cmp:new").unwrap().is_none());

        // It takes the old one's place: the function allocated to the old part moves over.
        let mut b = batch(&d);
        let mut a = args("cmp:new");
        a.replaces = Some(vec!["cmp:old".into()]);
        let added = add(&mut b, &s, a, &[]).unwrap();
        b.commit().unwrap();
        assert_eq!(added.replaced.len(), 1);
        assert_eq!(
            added.drawn.drawn,
            ["cap:feed ALLOCATED_TO cmp:new", "cmp:new OBSOLETES cmp:old"]
        );
        assert!(
            d.view()
                .link("ALLOCATED_TO", "cap:feed", "cmp:new")
                .unwrap()
                .is_some()
        );
        assert!(
            d.view()
                .link("ALLOCATED_TO", "cap:feed", "cmp:old")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_part_replaces_only_a_part() {
        let (d, s) = design();
        put(
            &d,
            "Capability",
            "cap:feed",
            &[("name", "Feeds"), ("description", "It feeds.")],
        );
        let mut b = batch(&d);
        let mut a = args("cmp:new");
        a.replaces = Some(vec!["cap:feed".into()]);
        let words = refusal(add(&mut b, &s, a, &[]));
        assert!(
            words.contains("`cap:feed` is a Capability and a Component replaces only a Component"),
            "{words}"
        );
    }
}
