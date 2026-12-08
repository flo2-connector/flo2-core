// From reflow2 0.105.0: crates/reflow2-core/src/narrowing.rs (`EDGE_REWRITES`, `edge_rewrite_for`,
// `named_replacement`, `verifies_target_hint`, `retired_node_type_hint`), artifact.rs (`realizes_target_hint`),
// graph.rs (`normalize_authored_by_props`, `widen_ints_for_float_props`, `declared_node_refs`), export.rs
// (`fill_accepted_checksum`) and twins.rs (`repair_stored_twins`, `RETIRED_PROPERTIES`, `TwinRepairs`).
//! The one-time conversions of older forms, done as a file is read and never when a design is opened (detailed
//! design 8, file `conversions.rs`; interface 11, section 4, rule 4).
//!
//! - the older author link (one `role` and `acted_at`) brought into the set shape (`roles`);
//! - the older link from an artifact to a verification (`REALIZES`) written as the link it meant (`IMPLEMENTS`);
//! - a whole number in a property declared as a fraction written as a fraction;
//! - an artifact's left-out checksum put back from its current acceptance;
//! - each paired property and its link brought into step, and the retired stored values removed.

use std::collections::{BTreeMap, HashMap, HashSet};

use graph::{Batch, GraphError, Properties, Reader as _, Value, View};
use schema::{PairedLink, PropertyDef, TwinEnd, ValueKind};
use serde::Serialize;

/// The author link's type.
pub const AUTHORED_BY: &str = "AUTHORED_BY";
/// The roles of an author link, in their order.
pub const AUTHORED_ROLES: [&str; 3] = ["author", "reviewer", "approver"];

/// An older link written as the one it meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeRewrite {
    /// The link type as the file holds it.
    pub edge_type: &'static str,
    /// The type at its start.
    pub from_type: &'static str,
    /// The type at its end.
    pub to_type: &'static str,
    /// What it is written as.
    pub becomes: &'static str,
    /// Why, in the report's words.
    pub why: &'static str,
}

/// reflow2 0.105.0's one rewrite of an older link.
pub const EDGE_REWRITES: &[EdgeRewrite] = &[EdgeRewrite {
    edge_type: "REALIZES",
    from_type: "Artifact",
    to_type: "Verification",
    becomes: "IMPLEMENTS",
    why: "a file that is a check implements it",
}];

/// The rewrite for a link of this type between records of these types, if it is an older form.
pub fn edge_rewrite_for(
    edge_type: &str,
    from_type: &str,
    to_type: &str,
) -> Option<&'static EdgeRewrite> {
    EDGE_REWRITES
        .iter()
        .find(|r| r.edge_type == edge_type && r.from_type == from_type && r.to_type == to_type)
}

/// The record types reflow2 retired, with when and the record that says why.
const RETIRED_NODE_TYPES: &[(&str, &str, &str)] = &[
    (
        "QualityGate",
        "2026-09-07",
        "dec:qualitygate-is-retired-the-phase-gate-dissolved-into-the-detectors",
    ),
    ("Anchor", "2026-10-17", "dec:anchor-retire-or-implement"),
];

/// What a fault says about a record of a type reflow2 retired.
pub fn retired_node_type_hint(node_type: &str) -> Option<String> {
    RETIRED_NODE_TYPES
        .iter()
        .find(|(t, _, _)| *t == node_type)
        .map(|(t, on, record)| {
            format!(
                "`{t}` was retired from the schema on {on} ({record}); delete it with the reflow2 that wrote \
                 this document, re-expressing what it recorded, and export again"
            )
        })
}

/// What a fault on a link says the link should have been, for the two link types whose misuse has a named fit.
pub fn named_replacement(edge_type: &str, _from_type: &str, to_type: &str) -> Option<String> {
    match edge_type {
        "REALIZES" => realizes_target_hint(to_type),
        "VERIFIES" => verifies_target_hint(to_type),
        _ => None,
    }
}

fn realizes_target_hint(target_type: &str) -> Option<String> {
    if ["Capability", "Component", "Interface"].contains(&target_type) {
        return None;
    }
    Some(match target_type {
        "Verification" => {
            "a file that IS a check IMPLEMENTS it (link_artifact draws that for a Verification)"
                .to_string()
        }
        "ChangeEvent" => "a file does not realize a change — the change records \
             the files it touched with CHANGED (change → artifact; add_change_event's `affected`)"
            .to_string(),
        "Requirement" => "a file does not realize a requirement — code REALIZES the \
             Capability that SATISFIES it, and a test IMPLEMENTS a Verification that VERIFIES it"
            .to_string(),
        other => format!(
            "a file realizes only a Capability, a Component or an Interface; a file that \
             describes a {other} DOCUMENTS it"
        ),
    })
}

fn verifies_target_hint(to_type: &str) -> Option<String> {
    let def = schema::the_schema().link_type("VERIFIES")?;
    if def.to.accepts(to_type) {
        return None;
    }
    let mut may: Vec<String> = def.to.names().to_vec();
    if may.iter().any(|t| t == schema::Ends::WILDCARD) {
        may = vec![schema::Ends::WILDCARD.to_string()];
    }
    may.sort();
    may.dedup();
    let may = may.join(", ");
    Some(match to_type {
        "Decision" => "a check on a ruling is GOVERNED_BY the Decision (governed_by) \
             rather than a VERIFIES of it"
            .to_string(),
        "Project" => format!(
            "a check on the whole design is evidence for something in it — VERIFIES the \
             Requirement or Capability it actually checks (a check verifies only {may})"
        ),
        other => format!(
            "a check verifies only {may}; a check about a {other} is evidence for one of \
             those — VERIFIES the one it actually checks"
        ),
    })
}

fn list_of_strings(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

fn role_date_key(role: &str) -> &'static str {
    match role {
        "reviewer" => "reviewed_at",
        "approver" => "approved_at",
        _ => "authored_at",
    }
}

fn roles_value(mut roles: Vec<String>) -> Value {
    roles.sort_by_key(|r| {
        AUTHORED_ROLES
            .iter()
            .position(|k| k == r)
            .unwrap_or(usize::MAX)
    });
    roles.dedup();
    Value::List(roles.into_iter().map(Value::String).collect())
}

/// Bring an author link's properties into the set shape. A single `role` (default `author`) joins `roles`; an
/// `acted_at` becomes that role's date when it has none. Answers whether anything changed.
pub fn normalize_authored_by(props: &mut Properties) -> bool {
    let legacy_role = props
        .remove("role")
        .and_then(|v| v.as_str().map(str::to_string));
    let legacy_at = props
        .remove("acted_at")
        .and_then(|v| v.as_str().map(str::to_string));
    if matches!(props.get("roles"), Some(Value::List(_))) {
        return legacy_role.is_some() || legacy_at.is_some();
    }
    let mut roles = list_of_strings(props.get("roles"));
    let role = legacy_role.unwrap_or_else(|| "author".to_string());
    if !roles.contains(&role) {
        roles.push(role.clone());
    }
    if let Some(at) = legacy_at {
        let key = role_date_key(&role);
        if !props.contains_key(key) {
            props.insert(key.to_string(), Value::String(at));
        }
    }
    props.insert("roles".into(), roles_value(roles));
    true
}

/// The roles an author link's properties hold.
pub fn authored_roles(props: &Properties) -> Vec<String> {
    let set = list_of_strings(props.get("roles"));
    if !set.is_empty() {
        return set;
    }
    vec![
        props
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or("author")
            .to_string(),
    ]
}

/// Write a whole number in a property declared as a fraction as a fraction, when a fraction holds it exactly.
pub fn widen_whole_numbers(defs: &BTreeMap<String, PropertyDef>, props: &mut Properties) {
    for (name, value) in props.iter_mut() {
        if let Value::Int(i) = value
            && defs.get(name).is_some_and(|d| d.kind == ValueKind::Float)
            && i.unsigned_abs() <= (1u64 << 53)
        {
            *value = Value::Float(*i as f64);
        }
    }
}

/// The properties a definition declares as naming a record, with the id each names, sorted. An absent or empty
/// value names nothing.
pub fn declared_refs(
    defs: &BTreeMap<String, PropertyDef>,
    props: &Properties,
) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = defs
        .iter()
        .filter(|(_, d)| d.node_ref)
        .filter_map(|(name, _)| match props.get(name) {
            Some(Value::String(target)) if !target.is_empty() => {
                Some((name.clone(), target.clone()))
            }
            _ => None,
        })
        .collect();
    out.sort();
    out
}

/// Put back the `checksum` (and its `checksum_basis`) an export left off an artifact because its current
/// acceptance carries it. A value the record states is never overridden. Answers whether it filled.
pub fn fill_accepted_checksum(
    node_type: &str,
    node_id: &str,
    props: &mut Properties,
    accepted: &BTreeMap<String, (String, Option<String>)>,
) -> bool {
    if node_type != crate::document::ARTIFACT || props.contains_key("checksum") {
        return false;
    }
    let Some((checksum, basis)) = accepted.get(node_id) else {
        return false;
    };
    props.insert("checksum".into(), Value::String(checksum.clone()));
    if let Some(basis) = basis
        && !props.contains_key("checksum_basis")
    {
        props.insert("checksum_basis".into(), Value::String(basis.clone()));
    }
    true
}

/// Stored values reflow2 retired, removed when a file is read: type, property, and the record that says why.
pub const RETIRED_PROPERTIES: &[(&str, &str, &str)] = &[
    (
        "Flow",
        "entry_point",
        "dec:a-flows-order-is-its-step-order-and-entry-and-exit-are-computed",
    ),
    (
        "Flow",
        "exit_point",
        "dec:a-flows-order-is-its-step-order-and-entry-and-exit-are-computed",
    ),
    (
        "Capability",
        "is_entry_point",
        "dec:a-flows-order-is-its-step-order-and-entry-and-exit-are-computed",
    ),
    (
        "Capability",
        "is_exit_point",
        "dec:a-flows-order-is-its-step-order-and-entry-and-exit-are-computed",
    ),
];

/// What bringing the paired properties and links into step did, in reflow2's words (`twin_repairs`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct TwinRepairs {
    /// Links drawn because the property named a record and no link reached it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<String>,
    /// Links that disagreed with the property, written as the link that means them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub moved: Vec<String>,
    /// Links that disagreed with the property, removed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    /// Retired stored values removed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub retired_properties: Vec<String>,
}

impl TwinRepairs {
    /// Nothing was repaired.
    pub fn is_empty(&self) -> bool {
        self.added.is_empty()
            && self.moved.is_empty()
            && self.removed.is_empty()
            && self.retired_properties.is_empty()
    }

    /// How many repairs.
    pub fn total(&self) -> usize {
        self.added.len() + self.moved.len() + self.removed.len() + self.retired_properties.len()
    }

    /// One line for a person, or `None` when nothing was repaired (reflow2's words).
    pub fn summary(&self) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        Some(format!(
            "repaired {} relation(s) stored twice so the copy matches its authority: \
             {} derived edge(s) added, {} moved to the edge that means it, {} removed, \
             {} retired stored value(s) removed",
            self.total(),
            self.added.len(),
            self.moved.len(),
            self.removed.len(),
            self.retired_properties.len()
        ))
    }
}

/// A link as `(type, from, to)`.
pub type LinkKey = (String, String, String);

/// A paired link `graph` took away when it wrote a record whose property moved: reflow2 left it for the repair
/// to read as a stray, so the repair reads it here as reflow2 would have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakenAway {
    /// The record carrying the property.
    pub owner: String,
    /// The property.
    pub property: String,
    /// The link's start.
    pub from: String,
    /// The link's end.
    pub to: String,
}

fn ends(names: TwinEnd, owner: &str, named: &str) -> (String, String) {
    match names {
        TwinEnd::Source => (named.to_string(), owner.to_string()),
        TwinEnd::Target => (owner.to_string(), named.to_string()),
    }
}

fn far_end<'a>(names: TwinEnd, from: &'a str, to: &'a str) -> &'a str {
    match names {
        TwinEnd::Source => from,
        TwinEnd::Target => to,
    }
}

fn string_prop<'a>(props: &'a Properties, key: &str) -> Option<&'a str> {
    props
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// The type of the record a paired property names: the sibling property's type when it holds a record of that
/// type, else the first type by name holding the id.
fn resolve_named(
    batch: &Batch,
    props: &Properties,
    pair: &PairedLink,
    id: &str,
) -> Result<Option<String>, GraphError> {
    if let Some(t) = pair
        .twin
        .type_property
        .as_deref()
        .and_then(|tp| string_prop(props, tp))
        && schema::the_schema().record_type(t).is_some()
        && batch.record(t, id)?.is_some()
    {
        return Ok(Some(t.to_string()));
    }
    Ok(match batch.record_by_id(id)? {
        graph::ById::One(r) => Some(r.record_type),
        graph::ById::Several(types) => types.into_iter().next(),
        graph::ById::Absent => None,
    })
}

/// The paired links `graph` keeps with a record's write (interface 3, rule 8), in reflow2's order: by type, then
/// property.
pub fn pairs_in_order() -> Vec<&'static PairedLink> {
    let mut pairs: Vec<&PairedLink> = schema::the_schema().paired_links().iter().collect();
    pairs.sort_by(|a, b| {
        a.record_type
            .cmp(&b.record_type)
            .then(a.property.cmp(&b.property))
    });
    pairs
}

/// The paired link a record's write will take away: the copy of the value the property held, when the write moves
/// the property off it and the link is there. `graph` deletes it at the write (interface 3, rule 8).
pub fn about_to_be_taken_away(
    batch: &Batch,
    record_type: &str,
    id: &str,
    before: &Properties,
    after: &Properties,
) -> Result<Vec<TakenAway>, GraphError> {
    let mut out = Vec::new();
    for pair in schema::the_schema()
        .paired_links()
        .iter()
        .filter(|p| p.record_type == record_type)
    {
        let Some(was) = string_prop(before, &pair.property) else {
            continue;
        };
        if string_prop(after, &pair.property) == Some(was) {
            continue;
        }
        let (from, to) = ends(pair.twin.names, id, was);
        if batch.link(&pair.twin.edge, &from, &to)?.is_some() {
            out.push(TakenAway {
                owner: id.to_string(),
                property: pair.property.clone(),
                from,
                to,
            });
        }
    }
    Ok(out)
}

/// Bring every paired property and its link into step, and remove the retired stored values, as reflow2's repair
/// does after an import's records and links are written; the report says each change in reflow2's words.
///
/// `graph` already keeps a pair in step at each record's write, which reflow2's import did not do. So a link is
/// reported `added` when it is there now but in neither the file (`from_file`) nor the design before the import
/// (`base`), and the links `graph` took away (`taken`) are read as reflow2's repair read them: strays.
pub fn repair_pairs(
    batch: &mut Batch,
    base: &View,
    from_file: &HashSet<LinkKey>,
    taken: &[TakenAway],
) -> Result<TwinRepairs, GraphError> {
    let mut r = TwinRepairs::default();
    let mut taken_by: HashMap<(&str, &str), Vec<&TakenAway>> = HashMap::new();
    for t in taken {
        taken_by
            .entry((t.owner.as_str(), t.property.as_str()))
            .or_default()
            .push(t);
    }
    for pair in pairs_in_order() {
        let twin = &pair.twin;
        let mut owners: Vec<graph::Record> = batch
            .records_of_type(&pair.record_type)?
            .collect::<Result<_, _>>()?;
        owners.sort_by(|a, b| a.id.cmp(&b.id));
        for owner_record in owners {
            let owner = owner_record.id.as_str();
            let v = string_prop(&owner_record.properties, &pair.property).map(str::to_string);
            let at_owner = match twin.names {
                TwinEnd::Source => batch.links_in(owner, Some(&twin.edge))?,
                TwinEnd::Target => batch.links_out(owner, Some(&twin.edge))?,
            };
            let mut links: Vec<(String, String, bool)> = at_owner
                .map(|l| l.map(|l| (l.from, l.to, true)))
                .collect::<Result<_, _>>()?;
            if let Some(gone) = taken_by.get(&(owner, pair.property.as_str())) {
                for t in gone {
                    if !links.iter().any(|(f, to, _)| *f == t.from && *to == t.to) {
                        links.push((t.from.clone(), t.to.clone(), false));
                    }
                }
            }
            links.sort();
            let mut reaches_v = false;
            for (from, to, present) in &links {
                let far = far_end(twin.names, from, to).to_string();
                if v.as_deref() == Some(far.as_str()) {
                    // There now: reflow2 had it only when the file or the design held it; otherwise its repair
                    // drew it, and so does the report.
                    let key = (twin.edge.clone(), from.clone(), to.clone());
                    if from_file.contains(&key) || base.link(&twin.edge, from, to)?.is_some() {
                        reaches_v = true;
                    }
                    continue;
                }
                let names = v
                    .as_deref()
                    .map_or_else(|| "nothing".to_string(), |x| format!("'{x}'"));
                match twin.strays_become.as_deref() {
                    Some(other) => {
                        if batch.link(other, owner, &far)?.is_none()
                            && let Some(far_type) =
                                resolve_named(batch, &Properties::new(), pair, &far)?
                        {
                            batch.put_link(
                                other,
                                &owner_record.record_type,
                                owner,
                                &far_type,
                                &far,
                                Properties::new(),
                            )?;
                        }
                        r.moved.push(format!(
                            "{} {from} -> {to} became {other} {owner} -> {far} ({}.{} names {names})",
                            twin.edge, pair.record_type, pair.property
                        ));
                    }
                    None => r.removed.push(format!(
                        "{} {from} -> {to} removed ({}.{} names {names})",
                        twin.edge, pair.record_type, pair.property
                    )),
                }
                if *present {
                    batch.delete_link(&twin.edge, from, to)?;
                }
            }
            let Some(v) = v else { continue };
            if reaches_v {
                continue;
            }
            let (f, t) = ends(twin.names, owner, &v);
            let there = batch.link(&twin.edge, &f, &t)?.is_some();
            let named_type = if there {
                None
            } else {
                resolve_named(batch, &owner_record.properties, pair, &v)?
            };
            if there || named_type.is_some() {
                if let Some(named_type) = named_type.as_deref() {
                    let owner_type = owner_record.record_type.as_str();
                    let (from_type, to_type) = match twin.names {
                        TwinEnd::Source => (named_type, owner_type),
                        TwinEnd::Target => (owner_type, named_type),
                    };
                    batch.put_link(&twin.edge, from_type, &f, to_type, &t, Properties::new())?;
                }
                r.added.push(format!(
                    "{} {f} -> {t} (the copy of {}.{})",
                    twin.edge, pair.record_type, pair.property
                ));
            }
        }
    }
    for (ty, prop, why) in RETIRED_PROPERTIES {
        if schema::the_schema().record_type(ty).is_none() {
            continue;
        }
        let mut holding: Vec<graph::Record> =
            batch.records_of_type(ty)?.collect::<Result<Vec<_>, _>>()?;
        holding.retain(|r| r.properties.contains_key(*prop));
        holding.sort_by(|a, b| a.id.cmp(&b.id));
        for record in holding {
            let Some(value) = record.properties.get(*prop) else {
                continue;
            };
            let shown = match value {
                Value::String(s) => format!("'{s}'"),
                Value::Bool(b) => b.to_string(),
                Value::Int(i) => i.to_string(),
                Value::Float(f) => f.to_string(),
                other => format!("{other:?}"),
            };
            batch.change_record(ty, &record.id, Properties::new(), &[(*prop).to_string()])?;
            r.retired_properties.push(format!(
                "{ty} {}.{prop} = {shown} removed ({why})",
                record.id
            ));
        }
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::props;

    #[test]
    fn an_older_author_link_comes_into_the_set_shape() {
        let mut p = props! {"role" => "approver", "acted_at" => "2026-01-01"};
        assert!(normalize_authored_by(&mut p));
        assert_eq!(
            p,
            props! {"approved_at" => "2026-01-01", "roles" => Value::List(vec![Value::from("approver")])}
        );
        let mut none = Properties::new();
        assert!(normalize_authored_by(&mut none));
        assert_eq!(
            none,
            props! {"roles" => Value::List(vec![Value::from("author")])}
        );
        let mut set = props! {"roles" => Value::List(vec![Value::from("reviewer")])};
        assert!(
            !normalize_authored_by(&mut set),
            "the set shape is left as it is"
        );
    }

    #[test]
    fn only_an_artifact_to_a_verification_realizes_is_rewritten() {
        assert_eq!(
            edge_rewrite_for("REALIZES", "Artifact", "Verification").map(|r| r.becomes),
            Some("IMPLEMENTS")
        );
        assert!(edge_rewrite_for("REALIZES", "Artifact", "Capability").is_none());
    }

    #[test]
    fn a_left_out_checksum_is_put_back_and_a_stated_one_is_kept() {
        let accepted = BTreeMap::from([(
            "art:a".to_string(),
            ("sha256:x".to_string(), Some("bytes".to_string())),
        )]);
        let mut left_out = props! {"name" => "a"};
        assert!(fill_accepted_checksum(
            "Artifact",
            "art:a",
            &mut left_out,
            &accepted
        ));
        assert_eq!(left_out["checksum"], Value::from("sha256:x"));
        assert_eq!(left_out["checksum_basis"], Value::from("bytes"));
        let mut stated = props! {"checksum" => "sha256:y"};
        assert!(!fill_accepted_checksum(
            "Artifact",
            "art:a",
            &mut stated,
            &accepted
        ));
        assert_eq!(stated["checksum"], Value::from("sha256:y"));
    }

    #[test]
    fn a_retired_type_is_named_in_a_fault() {
        let hint = retired_node_type_hint("Anchor").unwrap();
        assert!(hint.contains("2026-10-17"), "{hint}");
        assert!(retired_node_type_hint("Requirement").is_none());
    }
}
