//! Which records go, what each becomes, and which stay behind and why. Nothing is written here: a record that goes becomes
//! an [`Element`] with its words and the lines of its body, and `links.rs` adds what the links say.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Properties, Reader, Record, Value};
use schema::names::{link, record};
use views::Kept;

use crate::NotTranslated;
use crate::names::{Taken, quoted, short};
use crate::report::Counting;
use crate::units;

pub(crate) const REQUIREMENTS: &str = "Requirements";
pub(crate) const OUTSIDE_RULES: &str = "Rules from outside";
pub(crate) const INTERFACES: &str = "Interfaces";
pub(crate) const FUNCTIONS: &str = "Functions";
pub(crate) const STRUCTURE: &str = "Structure";
pub(crate) const PLACES: &str = "Where it is used";
pub(crate) const PEOPLE: &str = "People and outside systems";
pub(crate) const CHECKS: &str = "Checks";
pub(crate) const LINKS: &str = "How they hang together";
pub(crate) const NOTES: &str = "Reasons, open questions and risks";

/// What a record becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Becomes {
    /// The package that holds everything, or one inside it.
    Package,
    Requirement,
    PortType,
    Action,
    Part,
    Check,
    /// A note of the standard's own on other elements: a reason, an open question, a risk.
    Note,
}

/// One line of an element's body.
#[derive(Debug)]
pub(crate) enum Line {
    /// As it stands.
    Plain(String),
    /// A member with a name of its own: what it is, its short name, the name it has in the design, and the rest.
    Named {
        keyword: &'static str,
        id: String,
        name: String,
        rest: String,
    },
}

/// A record that goes.
#[derive(Debug)]
pub(crate) struct Element {
    pub(crate) record: Record,
    pub(crate) becomes: Becomes,
    /// The package it is in, when it is inside no other element.
    pub(crate) section: &'static str,
    pub(crate) keyword: &'static str,
    /// Its words, a paragraph each.
    pub(crate) doc: Vec<String>,
    pub(crate) body: Vec<Line>,
    /// The element it is inside.
    pub(crate) parent: Option<String>,
    /// What a note is about.
    pub(crate) about: BTreeSet<String>,
}

/// The design as it goes: its elements by id, the text of the links, and its Project.
#[derive(Debug, Default)]
pub(crate) struct Gathered {
    pub(crate) elements: BTreeMap<String, Element>,
    /// The record the whole package is made of, when the design holds one.
    pub(crate) whole: Option<String>,
    /// The names of the port types, which are looked up by name.
    pub(crate) port_types: BTreeMap<String, String>,
    pub(crate) links: Vec<LinkText>,
}

/// A link in the package of links: what is written before its name and after it.
#[derive(Debug)]
pub(crate) struct LinkText {
    pub(crate) keyword: &'static str,
    pub(crate) name: Option<String>,
    pub(crate) rest: String,
}

pub(crate) fn text<'a>(properties: &'a Properties, key: &str) -> Option<&'a str> {
    properties
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
}

/// Every type that may go: what it becomes, its package, its keyword, and the fields whose values the text holds.
const GOES: &[(&str, Becomes, &str, &str, &[&str])] = {
    use Becomes::*;
    &[
        (
            record::PROJECT,
            Package,
            "",
            "package",
            &["name", "description", "objective"],
        ),
        (
            record::REQUIREMENT,
            Requirement,
            REQUIREMENTS,
            "requirement",
            &["name", "statement", "status"],
        ),
        (
            record::CONSTRAINT,
            Requirement,
            REQUIREMENTS,
            "requirement",
            &[
                "name",
                "statement",
                "quantity",
                "unit",
                "limit",
                "direction",
                "composition",
                "limit_source",
            ],
        ),
        (
            record::DESIGN_RULE,
            Requirement,
            REQUIREMENTS,
            "requirement",
            &["name", "statement"],
        ),
        (
            record::ENVIRONMENT_RULE,
            Requirement,
            OUTSIDE_RULES,
            "requirement",
            &[
                "name",
                "statement",
                "authority",
                "reference",
                "jurisdiction",
            ],
        ),
        (
            record::INTERFACE,
            PortType,
            INTERFACES,
            "port def",
            &[
                "name",
                "description",
                "medium",
                "operations",
                "payload_format",
                "payload_schema",
                "units",
            ],
        ),
        (
            record::CAPABILITY,
            Action,
            FUNCTIONS,
            "action",
            &["name", "description", "inputs", "outputs", "status"],
        ),
        (
            record::FLOW,
            Action,
            FUNCTIONS,
            "action",
            &["name", "description"],
        ),
        (
            record::COMPONENT,
            Part,
            STRUCTURE,
            "part",
            &["name", "purpose", "status"],
        ),
        (
            record::RESOURCE,
            Part,
            STRUCTURE,
            "ref part",
            &["name", "description"],
        ),
        (
            record::ENVIRONMENT,
            Part,
            PLACES,
            "part",
            &["name", "description", "env_type", "location"],
        ),
        (
            record::ACTOR,
            Part,
            PEOPLE,
            "part",
            &["name", "description", "actor_type"],
        ),
        (
            record::VERIFICATION,
            Check,
            CHECKS,
            "verification",
            &["name", "description", "method", "status", "last_run_at"],
        ),
        (
            record::DECISION,
            Note,
            NOTES,
            "metadata",
            &["name", "decision", "rationale", "status"],
        ),
        (
            record::QUESTION,
            Note,
            NOTES,
            "metadata",
            &["question", "status"],
        ),
        (
            record::RISK,
            Note,
            NOTES,
            "metadata",
            &["name", "description", "likelihood", "consequence", "status"],
        ),
    ]
};

/// Why every record of a type stays behind.
pub(crate) fn stays(record_type: &str) -> &'static str {
    match record_type {
        record::CONTRIBUTOR => "People and agents are kept out of a file made to be handed over.",
        record::ARTIFACT => "A file stays where it is; a calculation goes with the number it gave.",
        record::TEMPORAL_FACT => {
            "Findings and dated facts have no place in SysML; a part's measured value goes."
        }
        record::CHANGE_EVENT | record::SNAPSHOT | record::DRIFT_EVENT => {
            "SysML has no place for a design's history."
        }
        record::DESIGN_EPOCH => "SysML has no place for increments and milestones.",
        record::RELEASE => "SysML has no place for versions handed out.",
        _ => "SysML has no element for it.",
    }
}

/// Why this record of a type that goes stays behind, by what it says of itself.
fn stays_by_itself(r: &Record) -> Option<&'static str> {
    let is = |key, value| text(&r.properties, key) == Some(value);
    match r.record_type.as_str() {
        record::REQUIREMENT | record::CONSTRAINT
            if text(&r.properties, "statement_kind").is_some() =>
        {
            Some("It is a statement of an argument, and not a need or a limit.")
        }
        record::REQUIREMENT if is("status", "dropped") => Some("It was dropped."),
        record::VERIFICATION if is("status", "superseded") => Some("Another check took its place."),
        record::DECISION if !is("status", "accepted") => {
            Some("Only an accepted decision goes, as the reason it gives.")
        }
        record::QUESTION if !is("status", "asked") => Some("Only a question still open goes."),
        record::RISK if !is("status", "open") => Some("Only a risk still open goes."),
        _ => None,
    }
}

/// Read the design, and make an element of each record that goes.
pub(crate) fn gather(
    view: &dyn Reader,
    kept: &dyn Kept,
    report: &mut Counting,
) -> Result<Gathered, NotTranslated> {
    for person in view.records_of_type(record::CONTRIBUTOR)? {
        let person = person?;
        report
            .people
            .extend(text(&person.properties, "name").map(str::to_string));
        report.people.insert(person.id);
    }
    let mut out = Gathered::default();
    for record_type in schema::the_schema().record_types() {
        let Some((_, becomes, section, keyword, _)) = GOES.iter().find(|(t, ..)| *t == record_type)
        else {
            // A measured value and a calculation are found among these by what holds them, in `links.rs`, which takes
            // them off this count.
            let count = view.count_records(Some(record_type))?;
            if count > 0 && !matches!(record_type, record::TEMPORAL_FACT | record::ARTIFACT) {
                let first = view.records_of_type(record_type)?.take(5);
                let ids = first
                    .map(|r| r.map(|r| r.id))
                    .collect::<Result<Vec<_>, _>>()?;
                report.records_left_out(record_type, count, stays(record_type), ids);
            }
            continue;
        };
        for r in view.records_of_type(record_type)? {
            let r = r?;
            let why = match stays_by_itself(&r) {
                Some(why) => Some(why),
                None if kept.is_withdrawn(&r.id)? => Some("An accepted decision has withdrawn it."),
                None if out.elements.contains_key(&r.id) => {
                    Some("A record of another type has the same id, and that one went.")
                }
                None => None,
            };
            if let Some(why) = why {
                report.record_left_out(record_type, &r.id, why);
                continue;
            }
            if record_type == record::PROJECT && out.whole.is_none() {
                out.whole = Some(r.id.clone());
            }
            out.elements
                .insert(r.id.clone(), element(r, *becomes, section, keyword));
        }
    }
    leave_rules_that_bind_nothing(view, &mut out, report)?;
    place_inside(view, &mut out)?;
    Ok(out)
}

/// The fields of `record_type` whose values the text holds.
pub(crate) fn carried(record_type: &str) -> &'static [&'static str] {
    GOES.iter()
        .find(|(t, ..)| *t == record_type)
        .map_or(&[], |(.., fields)| fields)
}

fn element(r: Record, becomes: Becomes, section: &'static str, keyword: &'static str) -> Element {
    let p = &r.properties;
    let mut doc: Vec<String> = Vec::new();
    let mut body = Vec::new();
    let mut plain = |line: String| body.push(Line::Plain(line));
    let mut say = |key: &str| doc.extend(text(p, key).map(str::to_string));
    match r.record_type.as_str() {
        record::REQUIREMENT | record::DESIGN_RULE => say("statement"),
        record::COMPONENT => say("purpose"),
        record::DECISION => {
            say("decision");
            say("rationale");
        }
        record::QUESTION => say("question"),
        record::CONSTRAINT | record::ENVIRONMENT_RULE => say("statement"),
        _ => {
            say("description");
            say("objective");
        }
    }
    let mut labelled = |labels: &[(&str, &str)]| {
        for (key, label) in labels {
            let value = match p.get(*key) {
                Some(Value::List(items)) => {
                    let items: Vec<&str> = items.iter().filter_map(Value::as_str).collect();
                    Some(items.join(", ")).filter(|i| !i.is_empty())
                }
                _ => text(p, key)
                    .filter(|v| *v != "unspecified")
                    .map(str::to_string),
            };
            doc.extend(value.map(|v| format!("{label}: {v}")));
        }
    };
    match r.record_type.as_str() {
        record::ENVIRONMENT_RULE => labelled(&[
            ("authority", "Authority"),
            ("reference", "Reference"),
            ("jurisdiction", "Where it holds"),
        ]),
        record::INTERFACE => labelled(&[
            ("medium", "Medium"),
            ("operations", "Operations"),
            ("payload_format", "Format"),
            ("payload_schema", "What passes"),
            ("units", "Units"),
        ]),
        record::CAPABILITY => labelled(&[("inputs", "Inputs"), ("outputs", "Outputs")]),
        record::ENVIRONMENT => labelled(&[("env_type", "Kind"), ("location", "Place")]),
        record::ACTOR => labelled(&[("actor_type", "Kind")]),
        _ => {}
    }
    let status = match (r.record_type.as_str(), text(p, "status")) {
        (record::REQUIREMENT, Some("proposed")) => Some("tbc"),
        (record::REQUIREMENT, Some("accepted")) => Some("open"),
        (record::REQUIREMENT, Some("deferred")) => Some("tbd"),
        (record::REQUIREMENT, Some("met")) => Some("done"),
        (record::CAPABILITY | record::COMPONENT, Some("planned" | "in_progress")) => Some("open"),
        (record::CAPABILITY | record::COMPONENT, Some("realized" | "verified")) => Some("done"),
        _ => None,
    };
    if let Some(status) = status {
        plain(format!(
            "@ModelingMetadata::StatusInfo {{ status = ModelingMetadata::StatusKind::{status}; }}"
        ));
    }
    match r.record_type.as_str() {
        record::CONSTRAINT => limit(p, &mut doc, &mut plain),
        record::VERIFICATION => check(p, &mut doc, &mut plain),
        record::RISK => {
            let level = |key| match text(p, key)? {
                "low" => Some("low"),
                "medium" => Some("medium"),
                _ => Some("high"),
            };
            if let (Some(likelihood), Some(consequence)) =
                (level("likelihood"), level("consequence"))
            {
                let of = |level| format!("RiskMetadata::LevelEnum::{level}");
                plain(format!(
                    "totalRisk = new RiskMetadata::RiskLevel(probability = {}, impact = {});",
                    of(likelihood),
                    of(consequence)
                ));
            }
        }
        _ => {}
    }
    Element {
        becomes,
        section,
        keyword,
        doc,
        body,
        parent: None,
        about: BTreeSet::new(),
        record: r,
    }
}

/// A limit as a rule the standard can check, when its unit is one the standard has; its words always.
fn limit(p: &Properties, doc: &mut Vec<String>, plain: &mut impl FnMut(String)) {
    let Some(limit) = p.get("limit").and_then(Value::as_f64) else {
        return;
    };
    let (words, sign) = match text(p, "direction") {
        Some("minimum") => ("at least", ">="),
        Some("setpoint") => ("held at", "=="),
        _ => ("at most", "<="),
    };
    let of = text(p, "quantity").map_or("Limit".to_string(), |q| format!("Limit on {q}"));
    let spelled = text(p, "unit").unwrap_or_default();
    doc.push(
        format!("{of}: {words} {limit} {spelled}")
            .trim_end()
            .to_string(),
    );
    match text(p, "composition") {
        Some("sum") => doc.push("The parts share it: their contributions are added up.".into()),
        Some("path") => doc.push("It is added up along a path through the parts.".into()),
        Some("each") => doc.push("Each part is held to it alone.".into()),
        _ => {}
    }
    if let Some(unit) = units::unit(spelled)
        && let Some(value) = unit.value(limit)
    {
        let measures = unit.measures;
        plain(format!("attribute actual :> ISQ::{measures};"));
        plain(format!("attribute limit :> ISQ::{measures} = {value};"));
        plain(format!("require constraint {{ actual {sign} limit }}"));
    }
}

/// The standard's four methods; a method that is none of them is also said in words.
fn check(p: &Properties, doc: &mut Vec<String>, plain: &mut impl FnMut(String)) {
    if let Some(method) = text(p, "method") {
        let (kind, same) = match method {
            "test" => ("test", true),
            "inspection" => ("inspect", true),
            "analysis" => ("analyze", true),
            "demonstration" => ("demo", true),
            "measurement" => ("test", false),
            "simulation" => ("analyze", false),
            _ => ("inspect", false),
        };
        if !same {
            doc.push(format!("Method: {method}"));
        }
        plain(format!(
            "@VerificationCases::VerificationMethod {{ kind = VerificationCases::VerificationMethodKind::{kind}; }}"
        ));
    }
    if let Some(status) = text(p, "status") {
        doc.push(match text(p, "last_run_at") {
            Some(day) => format!("Last result: {status}, {day}"),
            None => format!("Last result: {status}"),
        });
    }
}

/// A rule goes when it binds a part, a function or a join. One about how people work stays behind.
fn leave_rules_that_bind_nothing(
    view: &dyn Reader,
    out: &mut Gathered,
    report: &mut Counting,
) -> Result<(), NotTranslated> {
    let rules: Vec<String> = out
        .elements
        .iter()
        .filter(|(_, e)| e.record.record_type == record::DESIGN_RULE)
        .map(|(id, _)| id.clone())
        .collect();
    for id in rules {
        let built = |end: &str| {
            out.elements.get(end).is_some_and(|e| {
                matches!(
                    e.record.record_type.as_str(),
                    record::COMPONENT | record::CAPABILITY | record::FLOW | record::INTERFACE
                )
            })
        };
        let mut binds = false;
        for l in view.links_out(&id, Some(link::CONSTRAINS))? {
            binds |= built(&l?.to);
        }
        for l in view.links_in(&id, Some(link::GOVERNED_BY))? {
            binds |= built(&l?.from);
        }
        if !binds {
            out.elements.remove(&id);
            report.record_left_out(
                record::DESIGN_RULE,
                &id,
                "It binds no part, function or join: a rule about how people work stays behind.",
            );
        }
    }
    Ok(())
}

/// Put each part inside the part that holds it, and each piece of a need inside the need. An element held twice is inside
/// the first by id, and a ring of them is opened at the first by id; what is not said by nesting is said as a link.
fn place_inside(view: &dyn Reader, out: &mut Gathered) -> Result<(), NotTranslated> {
    for (link_type, of, child_is_from) in [
        (link::CONTAINS, record::COMPONENT, false),
        (link::DECOMPOSES, record::REQUIREMENT, true),
    ] {
        let mut holders: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for l in view.links_of_type(link_type)? {
            let l = l?;
            let is = |id: &str| {
                out.elements
                    .get(id)
                    .is_some_and(|e| e.record.record_type == of)
            };
            if is(&l.from) && is(&l.to) && l.from != l.to {
                let (child, parent) = if child_is_from {
                    (l.from, l.to)
                } else {
                    (l.to, l.from)
                };
                holders.entry(child).or_default().insert(parent);
            }
        }
        for (child, parents) in holders {
            let parent = parents.into_iter().find(|p| !is_inside(out, p, &child));
            if let Some(e) = out.elements.get_mut(&child) {
                e.parent = parent;
            }
        }
    }
    let types: Vec<(String, String)> = out
        .elements
        .iter()
        .filter(|(_, e)| e.becomes == Becomes::PortType)
        .map(|(id, e)| {
            (
                id.clone(),
                text(&e.record.properties, "name")
                    .unwrap_or_default()
                    .to_string(),
            )
        })
        .collect();
    let mut taken = Taken::ids(types.iter().map(|(id, _)| id.as_str()));
    for (id, name) in &types {
        out.port_types.insert(id.clone(), taken.name(name, id).0);
    }
    Ok(())
}

/// Whether `id` is `outer` or inside it.
fn is_inside(out: &Gathered, id: &str, outer: &str) -> bool {
    let mut at = Some(id);
    while let Some(id) = at {
        if id == outer {
            return true;
        }
        at = out.elements.get(id).and_then(|e| e.parent.as_deref());
    }
    false
}

impl Gathered {
    /// The ids from the outermost element to `id`.
    fn chain<'a>(&'a self, id: &'a str) -> Vec<&'a str> {
        let mut chain = vec![id];
        while let Some(parent) = self
            .elements
            .get(chain[chain.len() - 1])
            .and_then(|e| e.parent.as_deref())
        {
            chain.push(parent);
        }
        chain.reverse();
        chain
    }

    fn path(&self, id: &str, between: &str) -> String {
        if self.whole.as_deref() == Some(id) {
            return quoted(&short(id));
        }
        let steps: Vec<String> = self
            .chain(id)
            .into_iter()
            .map(|id| quoted(&short(id)))
            .collect();
        let section = self.elements.get(id).map_or("", |e| e.section);
        if section.is_empty() {
            return steps.join(between);
        }
        format!("{}::{}", quoted(section), steps.join(between))
    }

    /// The element `id` as anything is named: what a note is about, the ends of a dependency.
    pub(crate) fn named(&self, id: &str) -> String {
        self.path(id, "::")
    }

    /// The element `id` as the feature it is, reached through the features it is inside: what is satisfied, checked,
    /// allocated or joined.
    pub(crate) fn feature(&self, id: &str) -> String {
        self.path(id, ".")
    }

    pub(crate) fn becomes(&self, id: &str) -> Option<Becomes> {
        self.elements.get(id).map(|e| e.becomes)
    }
}
