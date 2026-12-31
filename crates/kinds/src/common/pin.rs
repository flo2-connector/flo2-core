//! The pin a design keeps of another design it depends on (detailed design 9, section 3): the record
//! `external_dependency` declares, read whole and written whole. One copy for `hub`, which declares a pin and says
//! whether the design it names has moved; for `checks`, whose walk goes on into the designs the pins name; and for
//! the reference to another design's record ([`super::design_reference`]), stamped with the fingerprint a pin keeps.
//!
//! A pin is a Resource of `resource_type` `design-dependency`. Its lists are kept as text, the items joined by
//! commas. Its watch is a place, an export's path or a server's address and never both, with the fingerprint the
//! design had when the pin was declared (the baseline) and the day it was taken. The baseline is written by a
//! declaration alone: nothing here refreshes it on a read, or a move would be reported once and never again.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/depends.rs` (`DependencyDeclaration`,
//! `declare_external_dependency`, `declared_dependencies`, `watched_at`, `MEMBER_RELATIONS`, `WATCH_PROPERTIES`), in
//! its words and order.

use graph::{Expect, GraphError, Properties, Reader, Record, Value, Writer};
use schema::names;

use super::keep_prior::{Revision, preserve_prior, revision_of};
use crate::Refused;

/// The `resource_type` of a pin.
pub const DESIGN_DEPENDENCY: &str = "design-dependency";

/// How a pinned design may stand to this one: a part of it, or a peer it uses across named interfaces.
pub const MEMBER_RELATIONS: [&str; 2] = ["part_of", "uses"];

/// What a pin's watch holds: written as one set by every declaration, since a baseline means something only against
/// the place it was taken from.
const WATCH: [&str; 6] = [
    "design_export",
    "design_export_hash",
    "design_export_seen_at",
    "design_address",
    "design_address_hash",
    "design_address_seen_at",
];

/// A pin, as the record holds it (reflow2's `DependencyDeclaration`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pin {
    /// The pin's own id.
    pub id: String,
    /// What the dependency is called; empty when the record has none.
    pub name: String,
    /// Where it comes from (`provider`).
    pub source: String,
    /// The version this design means to depend on.
    pub version: String,
    /// The parts taken.
    pub components: Vec<String>,
    /// The build switches passed on by name.
    pub features: Vec<String>,
    /// The build file the version is stated in.
    pub declared_in: Option<String>,
    /// The other design's id (`dependency_graph_id`), when the dependency is a design.
    pub graph_id: Option<String>,
    /// The watch at an export file: its path, the fingerprint kept, the day it was taken.
    pub design_export: Option<String>,
    pub design_export_hash: Option<String>,
    pub design_export_seen_at: Option<String>,
    /// The watch at a server: its address, the fingerprint kept, the day it was taken.
    pub design_address: Option<String>,
    pub design_address_hash: Option<String>,
    pub design_address_seen_at: Option<String>,
    /// What a person should know of it (`description`).
    pub note: Option<String>,
    /// How the other design stands to this one (`member_relation`); empty when nobody has said.
    pub relation: Vec<String>,
    /// The other design's interfaces this one uses (`relation_interfaces`).
    pub interfaces: Vec<String>,
}

/// Where a pinned design is watched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchedAt<'a> {
    /// At the path of its export.
    Export(&'a str),
    /// At the address of the server that holds it.
    Address(&'a str),
}

impl<'a> WatchedAt<'a> {
    /// The place, as the pin says it.
    pub fn place(&self) -> &'a str {
        match self {
            WatchedAt::Export(place) | WatchedAt::Address(place) => place,
        }
    }
}

/// A pin's watch: the place, and the baseline with its day when they were recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Watch<'a> {
    pub at: WatchedAt<'a>,
    pub baseline: Option<&'a str>,
    pub seen_at: Option<&'a str>,
}

/// The value of an optional text, when it says something: a blank one is never a statement.
pub fn stated(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|s| !s.trim().is_empty())
}

impl Pin {
    /// Whether the pin says the other design stands to this one as `relation`.
    pub fn is(&self, relation: &str) -> bool {
        self.relation.iter().any(|r| r == relation)
    }

    /// Where the design is watched; `None` when it is not.
    pub fn watch(&self) -> Option<Watch<'_>> {
        if let Some(address) = stated(&self.design_address) {
            return Some(Watch {
                at: WatchedAt::Address(address),
                baseline: stated(&self.design_address_hash),
                seen_at: stated(&self.design_address_seen_at),
            });
        }
        stated(&self.design_export).map(|path| Watch {
            at: WatchedAt::Export(path),
            baseline: stated(&self.design_export_hash),
            seen_at: stated(&self.design_export_seen_at),
        })
    }

    /// The pin a record is; `None` for a record that is none.
    pub fn of(record: Record) -> Option<Self> {
        let kind = record.properties.get("resource_type");
        let is = record.record_type == names::record::RESOURCE
            && kind.and_then(Value::as_str) == Some(DESIGN_DEPENDENCY);
        is.then(|| Self::read(record))
    }

    /// The pin a record says, one whose `resource_type` is [`DESIGN_DEPENDENCY`].
    pub fn read(record: Record) -> Self {
        let get = |k: &str| {
            record
                .properties
                .get(k)
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        let split = |k: &str| -> Vec<String> {
            get(k)
                .unwrap_or_default()
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        };
        Pin {
            name: get("name").unwrap_or_default(),
            source: get("provider").unwrap_or_default(),
            version: get("version").unwrap_or_default(),
            components: split("components"),
            features: split("features"),
            declared_in: get("declared_in"),
            graph_id: get("dependency_graph_id"),
            design_export: get("design_export"),
            design_export_hash: get("design_export_hash"),
            design_export_seen_at: get("design_export_seen_at"),
            design_address: get("design_address"),
            design_address_hash: get("design_address_hash"),
            design_address_seen_at: get("design_address_seen_at"),
            note: get("description"),
            relation: split("member_relation"),
            interfaces: split("relation_interfaces"),
            id: record.id,
        }
    }
}

/// Every pin, in id order (reflow2's `declared_dependencies`). Read by the index of `resource_type`, so a design's
/// other resources are not read.
pub fn pins<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Pin>, GraphError> {
    let mut out = reader
        .records_by_property(
            names::record::RESOURCE,
            "resource_type",
            &Value::String(DESIGN_DEPENDENCY.into()),
        )?
        .map(|record| record.map(Pin::read))
        .collect::<Result<Vec<Pin>, GraphError>>()?;
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

/// Of the interfaces a pin's `uses` crosses, the ones this design holds no Interface for: a change's spread has
/// nothing to follow across those.
pub fn interfaces_not_here<R: Reader + ?Sized>(
    reader: &R,
    pin: &Pin,
) -> Result<Vec<String>, GraphError> {
    let mut missing = Vec::new();
    for interface in &pin.interfaces {
        match reader.record(names::record::INTERFACE, interface) {
            Ok(Some(_)) => {}
            Err(e @ (GraphError::Storage(_) | GraphError::Stopped)) => return Err(e),
            // Not here, or a text that can be no record's id.
            Ok(None) | Err(_) => missing.push(interface.clone()),
        }
    }
    Ok(missing)
}

/// Why a generic write may not leave a record so: it would change the fingerprint a pin keeps, which says that this design
/// looked at the other as it stood then. Only a declaration takes one, so only a declaration writes one. A value sent back
/// as it was is no change, and an import, which brings what a file holds, does not ask.
pub fn fingerprint_by_hand(
    record_type: &str,
    id: &str,
    prior: Option<&Properties>,
    after: &Properties,
) -> Option<String> {
    let is_pin = |p: &Properties| {
        record_type == names::record::RESOURCE
            && p.get("resource_type").and_then(Value::as_str) == Some(DESIGN_DEPENDENCY)
    };
    if !is_pin(after) {
        return None;
    }
    let before = prior.filter(|p| is_pin(p));
    let field = [WATCH[1], WATCH[4]]
        .into_iter()
        .find(|field| before.and_then(|p| p.get(*field)) != after.get(*field))?;
    let call = match before {
        Some(_) => format!("{{\"id\": \"{id}\"}}, and everything you leave out is kept"),
        None => "its `id`, `name`, `source` and `version`, and where the design is watched".into(),
    };
    Some(format!(
        "`{field}` of '{id}' is the fingerprint flo2-core takes of the pinned design, so it is not written by hand: it \
         would say this design looked at the other as it stands, when nobody did. Call `external_dependency` with \
         {call}: it reads the design and takes the fingerprint itself. Nothing was written"
    ))
}

fn validation(property: &str, message: impl std::fmt::Display) -> Refused {
    Refused::Refusal(format!(
        "Validation error on {}.{property}: {message}",
        names::record::RESOURCE
    ))
}

/// What a declaration may not say, in reflow2's words and order. Asked before another design is looked for, so a
/// declaration that will be refused costs nothing, and by [`declare`] itself.
pub fn may_declare(pin: &Pin) -> Result<(), Refused> {
    if pin.version.trim().is_empty() {
        return Err(validation(
            "version",
            "a dependency declaration without a version is not a declaration: the version is the whole point, \
             because it is what a published surface can be taken AS OF",
        ));
    }
    if stated(&pin.design_export).is_some() && stated(&pin.design_address).is_some() {
        return Err(validation(
            "design_address",
            "a dependency is watched in ONE place: name the server that holds the design (`design_address`) or, for \
             a design still kept beside its repository, its committed export (`design_export`) — not both. Two \
             baselines for one design disagree as soon as either copy moves, and nothing could then say which is \
             the design",
        ));
    }
    if let Some(bad) = pin
        .relation
        .iter()
        .find(|r| !MEMBER_RELATIONS.contains(&r.as_str()))
    {
        return Err(validation(
            "relation",
            format!(
                "{bad:?} is not a relation a member can stand in. Use `part_of` (the dependency is a part of this \
                 design: intent flows down to it, status up from it) and/or `uses` (a peer this design uses across \
                 named interfaces)"
            ),
        ));
    }
    if !pin.interfaces.is_empty() && !pin.is("uses") {
        return Err(validation(
            "interfaces",
            "`interfaces` names what a `uses` relation crosses, and this declaration does not say `uses`. Add `uses` \
             to `relation`, or leave `interfaces` out",
        ));
    }
    Ok(())
}

/// What a declaration wrote: the record as stored, and what it moved when the id was already here.
#[derive(Debug, Clone, PartialEq)]
pub struct Declared {
    pub record: Record,
    pub revision: Option<Revision>,
}

/// Write the pin (reflow2's `declare_external_dependency`). A declaration of an id already here revises it: what the
/// pin does not say stays (`declared_in`, `graph_id`, `note`, and anything a pin does not own), the watch and the
/// relation are written whole, and the earlier state is kept in a snapshot as every revise keeps it. Every project
/// of the design is linked to the pin as needing it.
pub fn declare(batch: &mut dyn Writer, pin: &Pin) -> Result<Declared, Refused> {
    may_declare(pin)?;
    let ty = names::record::RESOURCE;
    let prior = batch.record(ty, &pin.id)?;
    let mut props = prior
        .as_ref()
        .map(|r| r.properties.clone())
        .unwrap_or_default();
    for key in WATCH
        .into_iter()
        .chain(["member_relation", "relation_interfaces"])
    {
        props.remove(key);
    }
    let mut set = |k: &str, v: &str| {
        props.insert(k.to_string(), Value::String(v.to_string()));
    };
    set("name", &pin.name);
    set("resource_type", DESIGN_DEPENDENCY);
    set("provider", &pin.source);
    set("version", &pin.version);
    set("components", &pin.components.join(","));
    set("features", &pin.features.join(","));
    if let Some(file) = &pin.declared_in {
        set("declared_in", file);
    }
    if let Some(design) = stated(&pin.graph_id) {
        set("dependency_graph_id", design);
    }
    // The baseline and its day are written only with a place to have taken them from.
    if let Some(watch) = pin.watch() {
        let (place, hash, seen_at) = match watch.at {
            WatchedAt::Export(_) => (WATCH[0], WATCH[1], WATCH[2]),
            WatchedAt::Address(_) => (WATCH[3], WATCH[4], WATCH[5]),
        };
        set(place, watch.at.place());
        if let Some(baseline) = watch.baseline {
            set(hash, baseline);
        }
        if let Some(day) = watch.seen_at {
            set(seen_at, day);
        }
    }
    if let Some(note) = &pin.note {
        set("description", note);
    }
    if !pin.relation.is_empty() {
        set("member_relation", &pin.relation.join(","));
    }
    if !pin.interfaces.is_empty() {
        set("relation_interfaces", &pin.interfaces.join(","));
    }
    batch.put_record(ty, &pin.id, props, Expect::Either)?;
    let projects = batch
        .records_of_type(names::record::PROJECT)?
        .map(|p| p.map(|p| p.id))
        .collect::<Result<Vec<String>, GraphError>>()?;
    for project in projects {
        batch.put_link(
            names::link::REQUIRES_RESOURCE,
            names::record::PROJECT,
            &project,
            ty,
            &pin.id,
            Properties::from_iter([("criticality".to_string(), Value::String("required".into()))]),
        )?;
    }
    let record = batch.record(ty, &pin.id)?.ok_or_else(|| {
        Refused::Failure(format!("{} was declared and cannot be read back", pin.id))
    })?;
    let revision = match &prior {
        Some(prior) => {
            preserve_prior(batch, prior, &record.properties)?;
            Some(revision_of(&*batch, prior, &record.properties)?)
        }
        None => None,
    };
    Ok(Declared { record, revision })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin() -> Pin {
        Pin {
            id: "dep:b".into(),
            version: "v1".into(),
            ..Pin::default()
        }
    }

    #[test]
    fn a_pins_fingerprint_is_changed_by_no_generic_write() {
        let held = |kind: &str, hash: Option<&str>| {
            let mut p =
                Properties::from_iter([("resource_type".to_string(), Value::String(kind.into()))]);
            if let Some(hash) = hash {
                p.insert("design_export_hash".into(), Value::String(hash.into()));
            }
            p
        };
        let asked = |prior: Option<&Properties>, after: &Properties| {
            fingerprint_by_hand("Resource", "dep:b", prior, after)
        };
        let one = held(DESIGN_DEPENDENCY, Some("sha256:1"));
        let two = held(DESIGN_DEPENDENCY, Some("sha256:2"));
        let none = held(DESIGN_DEPENDENCY, None);
        // Changed, taken out, or put on a pin that had none: refused, naming the call that takes it.
        for (prior, after) in [(&one, &two), (&one, &none), (&none, &one)] {
            let words = asked(Some(prior), after).unwrap();
            assert!(
                words.contains("`external_dependency` with {\"id\": \"dep:b\"}"),
                "{words}"
            );
        }
        assert!(
            asked(None, &one)
                .unwrap()
                .contains("`name`, `source` and `version`")
        );
        // A record that becomes a pin brings no fingerprint with it.
        assert!(asked(Some(&held("library", Some("sha256:1"))), &one).is_some());
        // Sent back as it was, on a pin with none, or on a record that is no pin: nothing to refuse.
        assert_eq!(asked(Some(&one), &one), None);
        assert_eq!(asked(None, &none), None);
        assert_eq!(asked(None, &held("library", Some("sha256:1"))), None);
    }

    #[test]
    fn a_watch_is_the_address_or_the_export_and_a_blank_one_is_none() {
        assert_eq!(pin().watch(), None);
        let blank = Pin {
            design_export: Some("  ".into()),
            design_export_hash: Some("sha256:1".into()),
            ..pin()
        };
        assert_eq!(blank.watch(), None);
        let export = Pin {
            design_export: Some("b.json".into()),
            design_export_hash: Some("sha256:1".into()),
            design_export_seen_at: Some("".into()),
            ..pin()
        };
        assert_eq!(
            export.watch(),
            Some(Watch {
                at: WatchedAt::Export("b.json"),
                baseline: Some("sha256:1"),
                seen_at: None
            })
        );
        let address = Pin {
            design_address: Some("https://designs.example/b".into()),
            design_export: None,
            ..export
        };
        assert_eq!(
            address.watch().map(|w| (w.at.place(), w.baseline)),
            Some(("https://designs.example/b", None))
        );
    }

    /// The core's own refusals, which the tool's argument check or `hub` meets first on a call.
    #[test]
    fn a_pin_watched_in_two_places_or_in_a_relation_there_is_not_is_refused() {
        let two = Pin {
            design_export: Some("b.json".into()),
            design_address: Some("https://designs.example/b".into()),
            ..pin()
        };
        let Err(Refused::Refusal(words)) = may_declare(&two) else {
            panic!("refused")
        };
        assert!(
            words.starts_with(
                "Validation error on Resource.design_address: a dependency is watched in ONE place"
            ),
            "{words}"
        );
        let relation = Pin {
            relation: vec!["depends".into()],
            ..pin()
        };
        let Err(Refused::Refusal(words)) = may_declare(&relation) else {
            panic!("refused")
        };
        assert!(
            words.starts_with(
                "Validation error on Resource.relation: \"depends\" is not a relation"
            ),
            "{words}"
        );
        assert_eq!(may_declare(&pin()), Ok(()));
    }
}
