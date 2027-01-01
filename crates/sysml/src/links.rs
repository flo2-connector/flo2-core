//! What each link becomes, and why one that is not in the text is not. A link goes when both its ends went and the standard
//! can say it; what it can say only in part is a dependency whose name says what it is.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Link, Reader, Value};
use schema::names::{link, record};

use crate::NotTranslated;
use crate::gather::{Becomes, Element, Gathered, Line, LinkText, text};
use crate::names::{Taken, quoted, string};
use crate::report::{Counting, ends};
use crate::units;

const END_STAYED: &str = "One of its ends stayed behind.";

/// What became of a link.
enum Went {
    /// It is in the text as the standard says it.
    Whole,
    /// It is in the text in another form, which these words say.
    As(&'static str),
    /// It is not in the text, and why.
    Not(&'static str),
}

/// Why every link of a type stays behind, for those no element of the standard can hold.
fn stays(link_type: &str) -> Option<&'static str> {
    Some(match link_type {
        link::AUTHORED_BY | link::OWNED_BY | link::ACTS_FOR | link::CLAIMS => {
            "Who did what is kept out of a file made to be handed over."
        }
        link::REALIZES
        | link::SPECIFIES
        | link::PRODUCES
        | link::IMPLEMENTS
        | link::CALIBRATED_AGAINST
        | link::YIELDED
        | link::SUPERSEDES
        | link::ANNOTATES
        | link::SUPPLEMENTS => "Files and notes stay behind.",
        link::PRECEDES
        | link::CONTAINS_EPOCH
        | link::VALID_FROM
        | link::VALID_TO
        | link::HAS_SNAPSHOT
        | link::AT_EPOCH
        | link::SCHEDULED_FOR
        | link::CHANGED
        | link::OCCURS_DURING
        | link::EVOLVES_INTO
        | link::OBSOLETES
        | link::INVALIDATES => "SysML has no place for a design's plan and history.",
        link::DEPLOYED_TO | link::INCLUDES | link::HAS_READINESS | link::GATED_ON => {
            "SysML has no place for releases and readiness."
        }
        link::PREMISE_OF
        | link::CONCLUDES
        | link::ANSWERS
        | link::BLOCKS
        | link::CONTRADICTS
        | link::VIOLATES
        | link::MITIGATES
        | link::DUPLICATES
        | link::EQUIVALENT_TO
        | link::ANTICIPATES
        | link::MASKS
        | link::COMPLEMENTS => {
            "SysML has no place for an argument, or for which records are alike."
        }
        link::ASSESSED_ON | link::HAS_OBSERVATION | link::OBSERVED_IN => "Scores stay behind.",
        _ => return None,
    })
}

/// The fields of a link the text holds.
fn carried(link_type: &str) -> &'static [&'static str] {
    match link_type {
        link::SATISFIES | link::VERIFIES => &["coverage"],
        link::CONSTRAINS => &["contribution", "unit"],
        link::DEPENDS_ON => &["optional"],
        link::PART_OF_FLOW => &["step_order"],
        link::INTERACTS_WITH => &["interaction"],
        link::COMPLIES_WITH => &["verified"],
        link::GOVERNED_BY => &["ruling"],
        link::VIOLATES_RULE => &["status", "rationale"],
        link::REQUIRES_RESOURCE => &["criticality"],
        _ => &[],
    }
}

/// What the links say, gathered before any of it is written, where several links make one thing.
#[derive(Default)]
struct Together {
    /// The names taken in the package of links.
    taken: Taken,
    /// The steps of each flow: each function with its place in the order.
    steps: BTreeMap<String, Vec<(Option<i64>, String)>>,
    /// The parts that offer each join, and those that use it.
    offered: BTreeMap<String, BTreeSet<String>>,
    used: BTreeMap<String, BTreeSet<String>>,
    /// What each check checks: needs, and everything else.
    needs: BTreeMap<String, Vec<String>>,
    others: BTreeMap<String, Vec<String>>,
    /// The notes made of links: on what, and their words.
    issues: Vec<(String, String)>,
}

/// Write each link into `out`, and take off the notes that turn out to be about nothing that went.
pub(crate) fn place(
    view: &dyn Reader,
    out: &mut Gathered,
    report: &mut Counting,
) -> Result<(), NotTranslated> {
    let held_by_a_number = values_and_calculations(view, out, report)?;
    let mut all = Together::default();
    let mut on_notes: Vec<Link> = Vec::new();
    // Offers are read before uses: a part that does both has the port of what it offers, or its joins to others are lost.
    let others = schema::the_schema()
        .link_types()
        .filter(|t| *t != link::PROVIDES);
    for link_type in std::iter::once(link::PROVIDES).chain(others) {
        let left = stays(link_type);
        for l in view.links_of_type(link_type)? {
            let l = l?;
            if let Some(why) = left {
                report.link_left_out(&l, why);
            } else if held_by_a_number.contains(&(
                l.link_type.clone(),
                l.from.clone(),
                l.to.clone(),
            )) {
                report.link_written();
            } else if matches!(
                link_type,
                link::GOVERNED_BY | link::ASKS_ABOUT | link::RISKS
            ) && (is_note(out, &l.from) || is_note(out, &l.to))
            {
                // Whether a note goes is known when every link to it is read.
                note(out, &l);
                on_notes.push(l);
            } else {
                let went = go(out, &mut all, &l);
                count(report, &l, went);
            }
        }
    }
    let about_nothing: Vec<(String, String)> = out
        .elements
        .iter()
        .filter(|(_, e)| e.becomes == Becomes::Note && e.about.is_empty())
        .map(|(id, e)| (id.clone(), e.record.record_type.clone()))
        .collect();
    for (id, record_type) in about_nothing {
        out.elements.remove(&id);
        report.record_left_out(&record_type, &id, "It is about nothing that went.");
    }
    for l in on_notes {
        let went = match (out.becomes(&l.from), out.becomes(&l.to)) {
            (Some(Becomes::Note), Some(Becomes::Note)) => {
                Went::Not("SysML has no link between two notes.")
            }
            (Some(from), Some(to)) => match (l.link_type.as_str(), from, to) {
                (link::GOVERNED_BY, _, Becomes::Note) | (_, Becomes::Note, _) => Went::Whole,
                _ => Went::Not("SysML has no link to a note."),
            },
            _ => Went::Not(END_STAYED),
        };
        count(report, &l, went);
    }
    finish(out, all);
    for (id, e) in &out.elements {
        report.record_written();
        let carried = crate::gather::carried(&e.record.record_type);
        for (field, value) in &e.record.properties {
            if !carried.contains(&field.as_str()) && holds_something(value) {
                report.field_left_out(&e.record.record_type, field);
            }
        }
        e.doc.iter().for_each(|words| report.said(id, words));
        report.said(id, text(&e.record.properties, "name").unwrap_or_default());
        another_form(e, report, id);
    }
    Ok(())
}

fn holds_something(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(s) => !s.trim().is_empty(),
        Value::List(items) => !items.is_empty(),
        Value::Map(m) => !m.is_empty(),
        _ => true,
    }
}

/// A record the text holds in another form than the design does.
fn another_form(e: &Element, report: &mut Counting, id: &str) {
    let p = &e.record.properties;
    let mut say = |how| report.otherwise(&e.record.record_type, how, id.to_string());
    match e.record.record_type.as_str() {
        record::CONSTRAINT => {
            let has_limit = p.get("limit").and_then(Value::as_f64).is_some();
            if has_limit && units::unit(text(p, "unit").unwrap_or_default()).is_none() {
                say(
                    "Its limit goes as text: the standard's library has no such unit, or none was given.",
                );
            }
        }
        record::REQUIREMENT if text(p, "status") == Some("deferred") => {
            say("It was set aside, which goes as the standard's status \"to be determined\".");
        }
        record::VERIFICATION
            if text(p, "method").is_some_and(|m| {
                !matches!(m, "test" | "inspection" | "analysis" | "demonstration")
            }) =>
        {
            say(
                "Its method goes as the nearest of the standard's four, with the design's own word as text.",
            );
        }
        record::RISK => {
            let levels = (text(p, "likelihood"), text(p, "consequence"));
            if levels.1 == Some("critical") {
                say("Its consequence is critical; the standard's highest level is high.");
            } else if levels.0.is_none() || levels.1.is_none() {
                say("It goes without a level: its likelihood or its consequence is not said.");
            }
        }
        _ => {}
    }
}

fn count(report: &mut Counting, l: &Link, went: Went) {
    match went {
        Went::Not(why) => return report.link_left_out(l, why),
        Went::As(how) => report.otherwise(&l.link_type, how, ends(l)),
        Went::Whole => {}
    }
    report.link_written();
    let carried = carried(&l.link_type);
    for (field, value) in &l.properties {
        if !carried.contains(&field.as_str()) && holds_something(value) {
            report.field_left_out(&l.link_type, field);
        }
    }
}

fn is_note(out: &Gathered, id: &str) -> bool {
    out.becomes(id) == Some(Becomes::Note)
}

/// Put what a note is about on the note.
fn note(out: &mut Gathered, l: &Link) {
    let (note, about) = match l.link_type.as_str() {
        link::GOVERNED_BY => (&l.to, &l.from),
        _ => (&l.from, &l.to),
    };
    if !out.elements.contains_key(about) || is_note(out, about) {
        return;
    }
    if let Some(e) = out
        .elements
        .get_mut(note)
        .filter(|e| e.becomes == Becomes::Note)
    {
        e.about.insert(about.clone());
    }
    let held = match text(&l.properties, "ruling") {
        Some("parks") => "Parked by the decision",
        Some("held") => "Held by the decision",
        _ => return,
    };
    let decision = out
        .elements
        .get(note)
        .and_then(|e| text(&e.record.properties, "name"));
    let words = format!("{held}: {}", decision.unwrap_or(note));
    if let Some(e) = out.elements.get_mut(about) {
        e.doc.push(words);
    }
}

fn dependency(out: &mut Gathered, all: &mut Together, name: &str, l: &Link) {
    let rest = format!("from {} to {};", out.named(&l.from), out.named(&l.to));
    let name = Some(all.taken.numbered(name));
    out.links.push(LinkText {
        keyword: "dependency",
        name,
        rest,
    });
}

/// One link, whose ends are not notes.
fn go(out: &mut Gathered, all: &mut Together, l: &Link) -> Went {
    use Becomes::*;
    let (Some(from), Some(to)) = (out.becomes(&l.from), out.becomes(&l.to)) else {
        return Went::Not(END_STAYED);
    };
    if from == Note || to == Note {
        return Went::Not("SysML has no link to a note.");
    }
    let says = |key: &str| text(&l.properties, key).map(str::to_string);
    let usage = |b: Becomes| matches!(b, Part | Action);
    let plain = |out: &mut Gathered, keyword, rest| {
        out.links.push(LinkText {
            keyword,
            name: None,
            rest,
        });
    };
    match l.link_type.as_str() {
        link::CONTAINS => {
            let whole = out.whole.as_deref() == Some(l.from.as_str());
            let inside =
                out.elements.get(&l.to).and_then(|e| e.parent.as_deref()) == Some(l.from.as_str());
            if !whole && !inside {
                dependency(out, all, "holds", l);
                return Went::As(
                    "It goes as a dependency named \"holds\": the standard nests one part in one other.",
                );
            }
            Went::Whole
        }
        link::DECOMPOSES => {
            let inside =
                out.elements.get(&l.from).and_then(|e| e.parent.as_deref()) == Some(l.to.as_str());
            if !inside {
                dependency(out, all, "is a piece of", l);
                return Went::As(
                    "It goes as a dependency named \"is a piece of\": the standard nests one need in one other.",
                );
            }
            Went::Whole
        }
        link::SATISFIES => satisfies(out, all, l, usage(from), to == Requirement),
        link::COMPLIES_WITH => {
            let shown = matches!(l.properties.get("verified"), Some(Value::Bool(true)));
            if shown && usage(from) {
                let rest = format!("{} by {};", out.feature(&l.to), out.feature(&l.from));
                plain(out, "satisfy", rest);
                return Went::Whole;
            }
            let name = if shown {
                "is shown to follow"
            } else {
                "is said to follow"
            };
            dependency(out, all, name, l);
            Went::Whole
        }
        link::CONSTRAINS => {
            if out
                .elements
                .get(&l.from)
                .is_some_and(|e| e.record.record_type == record::DESIGN_RULE)
            {
                dependency(out, all, "binds", l);
                return Went::Whole;
            }
            if !usage(to) {
                dependency(out, all, "limits", l);
                return Went::Whole;
            }
            let mut rest = format!("{} to {}", out.feature(&l.from), out.feature(&l.to));
            let share = l.properties.get("contribution").and_then(Value::as_f64);
            let spelled = says("unit")
                .or_else(|| {
                    out.elements
                        .get(&l.from)
                        .and_then(|e| text(&e.record.properties, "unit"))
                        .map(str::to_string)
                })
                .unwrap_or_default();
            let mut went = Went::Whole;
            if let Some(share) = share {
                let value = units::unit(&spelled).and_then(|u| Some((u.measures, u.value(share)?)));
                if let Some((measures, value)) = value {
                    rest.push_str(&format!(
                        " {{ attribute contribution :> ISQ::{measures} = {value}; }}"
                    ));
                } else {
                    let words = format!("Its share: {share} {spelled}");
                    rest.push_str(&format!(" {{ {} }}", crate::names::doc(&words)));
                    went = Went::As(
                        "The share goes as text: the standard's library has no such unit, or none was given.",
                    );
                }
            } else {
                rest.push(';');
            }
            plain(out, "allocate", rest);
            went
        }
        link::DEPENDS_ON => {
            let optional = matches!(l.properties.get("optional"), Some(Value::Bool(true)));
            dependency(out, all, if optional { "may need" } else { "needs" }, l);
            Went::Whole
        }
        link::ALLOCATED_TO => {
            let rest = format!("{} to {};", out.feature(&l.from), out.feature(&l.to));
            plain(out, "allocate", rest);
            Went::Whole
        }
        link::PART_OF_FLOW => {
            let order = l
                .properties
                .get("step_order")
                .and_then(Value::as_f64)
                .map(|n| n as i64);
            all.steps
                .entry(l.to.clone())
                .or_default()
                .push((order, l.from.clone()));
            match order {
                Some(_) => Went::Whole,
                None => Went::As(
                    "The step goes without its place in the order, which the design does not say.",
                ),
            }
        }
        link::PROVIDES | link::CONSUMES => {
            let offers = l.link_type == link::PROVIDES;
            let offered = |to: &str| all.offered.get(to).is_some_and(|by| by.contains(&l.from));
            if from != Part || (!offers && offered(&l.to)) {
                let name = if offers {
                    "offers the join"
                } else {
                    "uses the join"
                };
                dependency(out, all, name, l);
                return Went::As(
                    "It goes as a dependency in plain words: only a part has a port, and one for each join.",
                );
            }
            let side = if offers {
                &mut all.offered
            } else {
                &mut all.used
            };
            side.entry(l.to.clone()).or_default().insert(l.from.clone());
            Went::Whole
        }
        link::VERIFIES => {
            let in_part = matches!(says("coverage").as_deref(), Some("partial" | "smoke"));
            if in_part {
                dependency(out, all, "checks in part", l);
                return Went::As(
                    "It goes as a dependency named \"checks in part\": the standard's verify says nothing of how much.",
                );
            }
            let of = if to == Requirement {
                &mut all.needs
            } else {
                &mut all.others
            };
            of.entry(l.from.clone()).or_default().push(l.to.clone());
            Went::Whole
        }
        link::INTERACTS_WITH => {
            let does = says("interaction").unwrap_or_default();
            if to == Action
                && matches!(
                    does.to_lowercase().as_str(),
                    "performs" | "does" | "carries out"
                )
            {
                let line = format!("perform {};", out.feature(&l.to));
                if let Some(e) = out.elements.get_mut(&l.from) {
                    e.body.push(Line::Plain(line));
                }
                return Went::Whole;
            }
            dependency(out, all, if does.is_empty() { "uses" } else { &does }, l);
            Went::Whole
        }
        link::PUTS_TOGETHER => named(out, all, "puts together", l),
        link::CLOSES => named(out, all, "makes the join", l),
        link::OPERATES_IN => named(out, all, "is used in", l),
        link::IMPOSES => named(out, all, "brings the rule", l),
        link::PERFORMED_IN => named(out, all, "was done in", l),
        link::REQUIRES_RESOURCE => {
            let optional = matches!(
                says("criticality").as_deref(),
                Some("optional" | "recommended")
            );
            named(out, all, if optional { "may need" } else { "needs" }, l)
        }
        link::GOVERNED_BY => named(out, all, "is shaped by", l),
        link::RISKS => named(out, all, "puts at risk", l),
        link::VIOLATES_RULE => {
            if l.properties.get("resolved_at").is_some_and(holds_something) {
                return Went::Not("It was resolved.");
            }
            let rule = out
                .elements
                .get(&l.to)
                .and_then(|e| text(&e.record.properties, "name"));
            let mut words = format!("Goes against the rule \"{}\".", rule.unwrap_or(&l.to));
            if says("status").as_deref() == Some("confirmed") {
                words.push_str(" It is accepted as a variance.");
            }
            if let Some(why) = says("rationale") {
                words.push_str(&format!(" {why}"));
            }
            all.issues.push((l.from.clone(), words));
            Went::Whole
        }
        link::CAUSES | link::TRIGGERS => {
            let refuted = says("validation_status").as_deref() == Some("refuted")
                || says("basis").as_deref() == Some("spurious");
            if refuted {
                return Went::Not("It was shown not to be so.");
            }
            if !usage(from) || !usage(to) {
                return Went::Not(
                    "The standard says cause and effect of parts and functions only.",
                );
            }
            let rest = format!(
                "connect {} to {};",
                out.feature(&l.from),
                out.feature(&l.to)
            );
            plain(out, "#CauseAndEffect::causation", rest);
            Went::Whole
        }
        // A fact or a file that did not go with a number.
        _ => Went::Not(END_STAYED),
    }
}

fn named(out: &mut Gathered, all: &mut Together, name: &str, l: &Link) -> Went {
    dependency(out, all, name, l);
    Went::Whole
}

/// A need is written as satisfied only when the design says it is met in full, by something that is made.
fn satisfies(
    out: &mut Gathered,
    all: &mut Together,
    l: &Link,
    by_a_feature: bool,
    a_need: bool,
) -> Went {
    let status = out
        .elements
        .get(&l.from)
        .and_then(|e| text(&e.record.properties, "status"));
    let made = !matches!(status, Some("planned" | "in_progress"));
    let (name, how) = match text(&l.properties, "coverage") {
        Some("full") if made && by_a_feature && a_need => {
            let rest = format!("{} by {};", out.feature(&l.to), out.feature(&l.from));
            out.links.push(LinkText {
                keyword: "satisfy",
                name: None,
                rest,
            });
            return Went::Whole;
        }
        Some("full") if made => (
            "meets",
            "It goes as a dependency named \"meets\": the standard lets only a part or a function satisfy, and only a need.",
        ),
        Some("partial") => (
            "meets in part",
            "It goes as a dependency named \"meets in part\": written as satisfied it would read as met.",
        ),
        Some(_) => (
            "is meant to meet",
            "It goes as a dependency named \"is meant to meet\": what meets it is not made yet.",
        ),
        None => (
            "is said to meet",
            "It goes as a dependency named \"is said to meet\": the design does not say how much of the need it meets.",
        ),
    };
    dependency(out, all, name, l);
    Went::As(how)
}

/// What several links make together: the ports and the joins between them, the steps of a flow, what a check is of, and the
/// notes made of links.
fn finish(out: &mut Gathered, mut all: Together) {
    for (side, sign) in [(&all.offered, ""), (&all.used, "~")] {
        for (join, parts) in side {
            let type_name = out.port_types.get(join).cloned().unwrap_or_default();
            let name = out
                .elements
                .get(join)
                .and_then(|e| text(&e.record.properties, "name"));
            let name = name.unwrap_or_default().to_string();
            for part in parts {
                if let Some(e) = out.elements.get_mut(part) {
                    e.body.push(Line::Named {
                        keyword: "port",
                        id: join.clone(),
                        name: name.clone(),
                        rest: format!(
                            " : {sign}{}::{};",
                            quoted(crate::gather::INTERFACES),
                            quoted(&type_name)
                        ),
                    });
                }
            }
        }
    }
    for (join, users) in &all.used {
        for by in all.offered.get(join).into_iter().flatten() {
            for user in users {
                let port = quoted(&crate::names::short(join));
                let rest = format!(
                    "connect {}.{port} to {}.{port};",
                    out.feature(by),
                    out.feature(user)
                );
                let name = Some(all.taken.numbered("join"));
                out.links.push(LinkText {
                    keyword: "interface",
                    name,
                    rest,
                });
            }
        }
    }
    for (flow, mut steps) in std::mem::take(&mut all.steps) {
        // The steps in order; those with no place in it behind the others.
        steps.sort_by(|a, b| (a.0.is_none(), a).cmp(&(b.0.is_none(), b)));
        let mut lines = Vec::new();
        let mut before: Vec<usize> = Vec::new();
        let mut now: Vec<usize> = Vec::new();
        let mut at = None;
        let mut order = Vec::new();
        for (n, (place, function)) in steps.iter().enumerate() {
            lines.push(format!(
                "ref action 'step {}' :> {};",
                n + 1,
                out.feature(function)
            ));
            if place.is_none() {
                continue;
            }
            if *place != at {
                before = std::mem::take(&mut now);
                at = *place;
            }
            now.push(n + 1);
            order.extend(
                before
                    .iter()
                    .map(|b| format!("first 'step {b}' then 'step {}';", n + 1)),
            );
        }
        lines.extend(order);
        if let Some(e) = out.elements.get_mut(&flow) {
            e.body.extend(lines.into_iter().map(Line::Plain));
        }
    }
    for (check, needs) in &all.needs {
        let verify: Vec<String> = needs
            .iter()
            .map(|n| format!("verify {};", out.feature(n)))
            .collect();
        let line = format!("objective {{ {} }}", verify.join(" "));
        if let Some(e) = out.elements.get_mut(check) {
            e.body.push(Line::Plain(line));
        }
    }
    for (check, others) in std::mem::take(&mut all.others) {
        // A check has one subject in the standard. Of several things each is a dependency.
        if let [only] = &others[..]
            && let Some(what) = out.becomes(only)
            && matches!(what, Becomes::Part | Becomes::Action | Becomes::PortType)
        {
            let line = match what {
                Becomes::PortType => format!("subject : {};", out.named(only)),
                _ => format!("subject :> {};", out.feature(only)),
            };
            if let Some(e) = out.elements.get_mut(&check) {
                // The subject comes before the objective.
                let at = e
                    .body
                    .iter()
                    .position(|l| matches!(l, Line::Plain(p) if p.starts_with("objective")));
                e.body.insert(at.unwrap_or(e.body.len()), Line::Plain(line));
            }
            continue;
        }
        for other in others {
            let rest = format!("from {} to {};", out.named(&check), out.named(&other));
            let name = Some(all.taken.numbered("checks"));
            out.links.push(LinkText {
                keyword: "dependency",
                name,
                rest,
            });
        }
    }
    for (about, words) in all.issues {
        let rest = format!(
            "about {} {{ text = {}; }}",
            out.named(&about),
            string(&words)
        );
        out.links.push(LinkText {
            keyword: "metadata",
            name: None,
            rest: format!(": ModelingMetadata::Issue {rest}"),
        });
    }
}

/// The records that go with a number: a part's measured value, as an attribute of the part, and a kept calculation, as the
/// reason of the limit it gave. Answers the links that are said by that, and counts every other fact and file as left out.
fn values_and_calculations(
    view: &dyn Reader,
    out: &mut Gathered,
    report: &mut Counting,
) -> Result<BTreeSet<(String, String, String)>, NotTranslated> {
    let mut said = BTreeSet::new();
    for fact in view.records_of_type(record::TEMPORAL_FACT)? {
        let fact = fact?;
        let value = measured_value(&fact.properties);
        let part = text(&fact.properties, "subject_id")
            .filter(|id| out.becomes(id) == Some(Becomes::Part));
        if let (Some((measures, value)), Some(part)) = (value, part.map(str::to_string)) {
            said.insert((link::ABOUT_ENTITY.into(), fact.id.clone(), part.clone()));
            said.insert((
                link::HAS_TEMPORAL_FACT.into(),
                part.clone(),
                fact.id.clone(),
            ));
            let name = text(&fact.properties, "name").unwrap_or_default();
            if let Some(e) = out.elements.get_mut(&part) {
                e.body.push(Line::Named {
                    keyword: "attribute",
                    id: fact.id.clone(),
                    name: name.to_string(),
                    rest: format!(" :> ISQ::{measures} = {value};"),
                });
            }
            report.record_written();
            report.said(&fact.id, name);
            for (field, value) in &fact.properties {
                if !["name", "value", "subject_id"].contains(&field.as_str())
                    && holds_something(value)
                {
                    report.field_left_out(&fact.record_type, field);
                }
            }
        } else {
            report.record_left_out(
                &fact.record_type,
                &fact.id,
                crate::gather::stays(&fact.record_type),
            );
        }
    }
    let limits: BTreeMap<String, String> = out
        .elements
        .iter()
        .filter(|(_, e)| e.record.record_type == record::CONSTRAINT)
        .filter_map(|(id, e)| {
            Some((
                text(&e.record.properties, "limit_source")?.to_string(),
                id.clone(),
            ))
        })
        .collect();
    for file in view.records_of_type(record::ARTIFACT)? {
        let file = file?;
        let gave = limits.get(&file.id);
        if let (Some(limit), Some(formula)) = (gave, kinds::calculation::formula_kept(&file)) {
            let words = format!("Worked out: {formula}");
            report.said(&file.id, &words);
            said.insert((link::DOCUMENTS.into(), file.id.clone(), limit.clone()));
            out.links.push(LinkText {
                keyword: "metadata",
                name: None,
                rest: format!(
                    ": ModelingMetadata::Rationale about {} {{ text = {}; }}",
                    out.named(limit),
                    string(&words)
                ),
            });
            report.record_written();
        } else {
            report.record_left_out(
                &file.record_type,
                &file.id,
                crate::gather::stays(&file.record_type),
            );
        }
    }
    Ok(said)
}

/// A fact's value when it was measured, still holds, and is a number in a unit the standard has.
fn measured_value(p: &graph::Properties) -> Option<(&'static str, String)> {
    if text(p, "basis") == Some("forecast") || text(p, "valid_to").is_some() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(text(p, "value")?).ok()?;
    let unit = units::unit(value.get("unit")?.as_str()?)?;
    Some((unit.measures, unit.value(value.get("value")?.as_f64()?)?))
}
