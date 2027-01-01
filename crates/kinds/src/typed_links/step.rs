//! One step of a line of reasoning written whole (`add_inference`): its record, a link from each premise and the one to
//! what it concludes, in one call that writes all of it or nothing (detailed design 6, section 2, the unit "typed links
//! and their review").
//!
//! Every check is made before the first write, in reflow2's order and words. The rules a link must hold to on every other
//! route are asked of [`super::reasoning`], which guards them there. What the step then reads is `checks`' to say.
//!
//! The same id again revises the step: what the call says overwrites, the premises it names are added, and what it
//! concludes must be what it concludes already.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/inference.rs` (`add_inference`, `InferenceSpec`, `one_type_for`,
//! `assumptions_beneath`, `is_supposition`) and `crates/reflow2-mcp/src/tools/capture.rs` (`add_inference`,
//! `AddInferenceReq`). What differs, by the owner's rule that what is withdrawn counts nowhere: a step an accepted
//! decision has withdrawn lends no assumption to be discharged, and makes nothing a supposition.

use std::collections::{BTreeMap, BTreeSet};

use graph::{ById, Expect, Link, Properties, Reader, Record, Value, Writer};
use schema::names::{link, record};
use serde::Deserialize;

use super::reasoning::{
    EQUIVALENCES, HELD_AS, RULES, Supported, conclusion_of, failed_route_refusal, generated_name,
    is_a_failed_route, name_by_premises,
};
use crate::Refused;
use crate::common::drawn::Drawn;
use crate::common::fields::unset_nulled;
use crate::common::near_match::withdrawn;

/// The arguments of `add_inference` (reflow2's `AddInferenceReq`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AddInference {
    /// The step's id.
    pub id: String,
    /// `all`, `any`, `k_of_n` or `immediate`.
    pub rule: String,
    /// What supports the conclusion. One named twice is used twice.
    pub premises: Vec<String>,
    /// The one record the step concludes.
    pub conclusion: String,
    /// For `k_of_n`, how many premises must hold.
    pub k: Option<i64>,
    /// The rule's own name.
    pub rule_name: Option<String>,
    /// Why these premises support this conclusion.
    pub warrant: Option<String>,
    /// A short handle, made from the rule and the conclusion when left out.
    pub name: Option<String>,
    /// Who confirmed the step.
    pub confirmed_by: Option<String>,
    /// How: `person`, `checker` or `unconfirmed`.
    pub confirmed_how: Option<String>,
    /// When.
    pub confirmed_at: Option<String>,
    /// The premises taken up as assumptions.
    pub assumed: Option<Vec<String>>,
    /// How they are held.
    pub held_as: Option<String>,
    /// The assumptions the step discharges.
    pub discharges: Option<Vec<String>>,
    /// The variables it generalizes over.
    pub generalizes_over: Option<Vec<String>>,
    /// The hypotheses of a split into cases, which it discharges.
    pub cases: Option<Vec<String>>,
    /// The record that says they are all the cases; empty takes it away.
    pub cases_exhaustive: Option<String>,
    /// The record that states the step's rule; empty takes it away.
    pub rule_node: Option<String>,
    /// `entailment` or `derivability`.
    pub establishes: Option<String>,
    /// `conjunction` or `biconditional`.
    pub conclusion_form: Option<String>,
    /// Other steps this line is stated independent of.
    pub independent_of: Option<Vec<String>>,
    /// The lemmas those lines may share.
    pub independent_except: Option<Vec<String>>,
    /// The premises read as their owner's intent.
    pub as_intent: Option<Vec<String>>,
    /// The premises read by their delivery.
    pub as_delivery: Option<Vec<String>>,
    /// The party whose argument the step is.
    pub claimed_by: Option<String>,
}

/// A step written.
#[derive(Debug, Clone, PartialEq)]
pub struct StepWritten {
    /// Its record as it now stands.
    pub record: Record,
    /// The fields a null unset, sorted.
    pub unset: Vec<String>,
    /// The links the call named: drawn, or already there.
    pub drawn: Drawn,
    /// Whether the step was there before.
    pub revised: bool,
}

/// A refusal that names the field it is about, as reflow2 shows one.
fn invalid<T>(field: &str, message: impl std::fmt::Display) -> Result<T, Refused> {
    Err(Refused::Refusal(format!(
        "Validation error on Inference.{field}: {message}"
    )))
}

/// The type of the one record that holds `id`, which the step takes as its `role` (reflow2's `one_type_for`).
fn one_type(reader: &dyn Reader, id: &str, role: &str) -> Result<String, Refused> {
    match reader.record_by_id(id)? {
        ById::One(held) => Ok(held.record_type),
        ById::Absent => invalid(
            role,
            format!("no node '{id}' exists to be the {role}; record it first, then the step"),
        ),
        ById::Several(types) => invalid(
            role,
            format!(
                "'{id}' is held by more than one type ({}), so the {role} is ambiguous",
                types.join(", ")
            ),
        ),
    }
}

fn says(link: &Link, property: &str, value: &str) -> bool {
    link.properties.get(property).and_then(Value::as_str) == Some(value)
}

fn is_assumed(premise: &Link) -> bool {
    says(premise, "role", "assumed")
}

/// The links from a step's premises, by premise.
fn premises_of(reader: &dyn Reader, step: &str) -> Result<BTreeMap<String, Link>, Refused> {
    let mut premises = BTreeMap::new();
    for link in reader.links_in(step, Some(link::PREMISE_OF))? {
        let link = link?;
        premises.insert(link.from.clone(), link);
    }
    Ok(premises)
}

/// Every assumption taken up beneath these premises, whatever discharges it on the way (reflow2's
/// `assumptions_beneath`).
fn assumed_beneath<'a>(
    reader: &dyn Reader,
    premises: impl Iterator<Item = &'a String>,
) -> Result<BTreeSet<String>, Refused> {
    let mut assumed = BTreeSet::new();
    let (mut waiting, mut met) = (Vec::new(), BTreeSet::new());
    let concluding = |claim: &str, waiting: &mut Vec<String>| -> Result<(), Refused> {
        for link in reader.links_in(claim, Some(link::CONCLUDES))? {
            waiting.push(link?.from);
        }
        Ok(())
    };
    for premise in premises {
        concluding(premise, &mut waiting)?;
        if reader.record(record::INFERENCE, premise)?.is_some() {
            waiting.push(premise.clone());
        }
    }
    while let Some(step) = waiting.pop() {
        if !met.insert(step.clone()) || withdrawn(reader, &step)? {
            continue;
        }
        for (premise, link) in premises_of(reader, &step)? {
            concluding(&premise, &mut waiting)?;
            if is_assumed(&link) {
                assumed.insert(premise);
            }
        }
    }
    Ok(assumed)
}

fn is_a_hypothesis(reader: &dyn Reader, id: &str) -> Result<bool, Refused> {
    let held = reader.record_by_id(id)?.one();
    Ok(held.is_some_and(|r| {
        r.properties.get("statement_kind").and_then(Value::as_str) == Some("hypothesis")
    }))
}

/// Whether the record is a hypothesis, or some step takes it up as one (reflow2's `is_supposition`).
fn is_a_supposition(reader: &dyn Reader, id: &str) -> Result<bool, Refused> {
    if is_a_hypothesis(reader, id)? {
        return Ok(true);
    }
    for link in reader.links_out(id, Some(link::PREMISE_OF))? {
        let link = link?;
        if is_assumed(&link) && !withdrawn(reader, &link.to)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The lists of the step that are names, which a call overwrites: in the order an empty name in one is refused.
fn lists(args: &AddInference) -> [(&'static str, Option<&Vec<String>>); 5] {
    [
        ("generalizes_over", args.generalizes_over.as_ref()),
        ("discharges", args.discharges.as_ref()),
        ("independent_of", args.independent_of.as_ref()),
        ("independent_except", args.independent_except.as_ref()),
        ("cases", args.cases.as_ref()),
    ]
}

/// The fields that are one of a few values, but the rule, and how each says it of a value that is none of them.
fn named_values(
    args: &AddInference,
) -> [(&'static str, Option<&String>, &'static [&'static str]); 2] {
    [
        (
            "establishes",
            args.establishes.as_ref(),
            &["entailment", "derivability"],
        ),
        (
            "conclusion_form",
            args.conclusion_form.as_ref(),
            &["conjunction", "biconditional"],
        ),
    ]
}

/// A reference the call says: `None` when it says nothing, and an empty text when it takes away what stands.
fn reference(said: Option<&String>) -> Option<&str> {
    said.map(|s| s.trim())
}

/// A step that may be written: what the call says of it, with what the design holds of it and of what it names.
struct Checked<'a> {
    args: &'a AddInference,
    /// The step as it stood.
    before: Option<Record>,
    /// The links from the premises it had.
    had: BTreeMap<String, Link>,
    /// Whether it concluded its conclusion already.
    concluded: bool,
    conclusion_type: String,
    /// The type of each premise the call names, assumed or not.
    given: BTreeMap<&'a String, String>,
    assumed: BTreeSet<&'a String>,
    /// What each premise the call marks is read as, with its type.
    marked: BTreeMap<&'a String, (&'static str, String)>,
    /// The record that says the cases are all, which is then a premise too.
    exhaustive: Option<(&'a str, String)>,
}

impl<'a> Checked<'a> {
    /// Refuse the step that cannot stand, with nothing written.
    fn of(
        reader: &dyn Reader,
        args: &'a AddInference,
        says_both: &dyn Fn(&Record) -> bool,
    ) -> Result<Self, Refused> {
        let id = &args.id;
        if !RULES.contains(&args.rule.as_str()) {
            return invalid(
                "rule",
                format!(
                    "'{}' is not a rule. The legal values: `all` (every premise must hold), `any` (one is enough), \
                     `k_of_n` (at least k of them, with `k`) and `immediate` (not an inference: the conclusion is \
                     grasped directly). A named rule such as modus ponens is `all` with `rule_name`",
                    args.rule
                ),
            );
        }
        if id.trim().is_empty() {
            return invalid("id", "the step needs an id");
        }
        let before = reader.record(record::INFERENCE, id)?;
        if before.is_none() {
            let holds = match reader.record_by_id(id)? {
                ById::Absent => None,
                ById::One(held) => Some(held.record_type),
                ById::Several(types) => types.into_iter().next(),
            };
            if let Some(other) = holds {
                return invalid(
                    "id",
                    format!("'{id}' is already a {other}; give the step an id of its own"),
                );
            }
        }
        let conclusion_type = one_type(reader, &args.conclusion, "conclusion")?;
        no_failed_route(reader, args)?;
        let concluded = conclusion_of(reader, id)?;
        if let Some(had) = concluded.as_ref().filter(|had| **had != args.conclusion) {
            return invalid(
                "conclusion",
                format!(
                    "'{id}' already concludes '{had}'. One Inference concludes exactly one node: record another \
                     step for '{}'",
                    args.conclusion
                ),
            );
        }
        let assumed = args.assumed.iter().flatten().collect();
        let mut step = Self {
            args,
            had: match before {
                Some(_) => premises_of(reader, id)?,
                None => BTreeMap::new(),
            },
            before,
            concluded: concluded.is_some(),
            conclusion_type,
            given: BTreeMap::new(),
            assumed,
            marked: BTreeMap::new(),
            exhaustive: None,
        };
        step.take_premises(reader)?;
        step.mark(reader, says_both)?;
        step.check_how_held(reader)?;
        step.check_k()?;
        step.check_no_circle(reader)?;
        step.check_discharges(reader)?;
        step.check_what_it_names(reader)?;
        Ok(step)
    }

    fn names(&self) -> impl Iterator<Item = &'a String> + use<'a> {
        let named: BTreeSet<&String> = self
            .args
            .premises
            .iter()
            .chain(self.args.assumed.iter().flatten())
            .collect();
        named.into_iter()
    }

    /// Every premise the step will rest on, but for the record that says the cases are all.
    fn all(&self) -> BTreeSet<&String> {
        self.had.keys().chain(self.given.keys().copied()).collect()
    }

    fn was_assumed(&self, premise: &str) -> bool {
        self.had.get(premise).is_some_and(is_assumed)
    }

    fn take_premises(&mut self, reader: &dyn Reader) -> Result<(), Refused> {
        let args = self.args;
        // What is grasped directly is not inferred, and may stand on nothing.
        if self.names().next().is_none() && self.had.is_empty() && args.rule != "immediate" {
            return invalid(
                "premises",
                "a step needs at least one premise: what supports the conclusion? (A conclusion grasped directly, \
                 not inferred, is a step with rule `immediate`, which may name none.)",
            );
        }
        for premise in self.names() {
            if *premise == args.conclusion || *premise == args.id {
                return invalid(
                    "premises",
                    format!(
                        "'{premise}' cannot be a premise of the step that concludes it — that is circular reasoning. \
                         {EQUIVALENCES}"
                    ),
                );
            }
            let of = one_type(reader, premise, "premise")?;
            self.given.insert(premise, of);
        }
        Ok(())
    }

    /// What each premise is read as: only an ordinary premise of the step, of a type that says both, and one way only.
    fn mark(
        &mut self,
        reader: &dyn Reader,
        says_both: &dyn Fn(&Record) -> bool,
    ) -> Result<(), Refused> {
        let args = self.args;
        let marks = [
            ("as_intent", args.as_intent.as_ref(), "intent"),
            ("as_delivery", args.as_delivery.as_ref(), "delivery"),
        ];
        for (field, premises, mark) in marks {
            for premise in premises.into_iter().flatten() {
                if !self.given.contains_key(premise) && !self.had.contains_key(premise) {
                    return invalid(
                        field,
                        format!(
                            "'{premise}' is not a premise of this step: name it in `premises` too, or link it first, \
                             then say what it is read as"
                        ),
                    );
                }
                if self.assumed.contains(premise) || self.was_assumed(premise) {
                    return invalid(
                        field,
                        format!(
                            "'{premise}' is assumed by this step: a hypothesis holds inside the argument whatever its \
                             own truth, so it is read as neither intent nor delivery"
                        ),
                    );
                }
                let held = reader.record_by_id(premise)?.one();
                let carries_both = held.as_ref().is_some_and(says_both);
                let of = held.map_or_else(|| "node".to_string(), |held| held.record_type);
                if !carries_both {
                    return invalid(
                        field,
                        format!(
                            "'{premise}' is a {of} that reads as itself: only a requirement that is a need (no \
                             `statement_kind`, not taken as given), a capability or an interface carries both its \
                             owner's intent and its delivery"
                        ),
                    );
                }
                let other = self.marked.insert(premise, (mark, of));
                if other.is_some_and(|(other, _)| other != mark) {
                    return invalid(
                        field,
                        format!(
                            "'{premise}' is named in both `as_intent` and `as_delivery`: a premise is read one way in \
                             a step"
                        ),
                    );
                }
            }
        }
        Ok(())
    }

    /// How the call says its assumptions are held; a blank says nothing.
    fn held_as(&self) -> Option<&'a str> {
        reference(self.args.held_as.as_ref()).filter(|held| !held.is_empty())
    }

    fn check_how_held(&self, reader: &dyn Reader) -> Result<(), Refused> {
        let Some(held) = self.held_as() else {
            return Ok(());
        };
        if !HELD_AS.contains(&held) {
            return invalid(
                "held_as",
                format!(
                    "'{held}' is not how an assumption is held. The legal values: `supposition` (a proof's \
                     hypothesis, to be discharged), `principle` (an argument's chosen starting point) and `model` \
                     (an idealization held on purpose)"
                ),
            );
        }
        if self.assumed.is_empty() {
            return invalid(
                "held_as",
                format!(
                    "`held_as: {held}` says how the premises in `assumed` are held, and this call names none: name \
                     them in `assumed` too"
                ),
            );
        }
        for premise in self.args.assumed.iter().flatten() {
            if held != "supposition" && is_a_hypothesis(reader, premise)? {
                return invalid(
                    "held_as",
                    format!(
                        "'{premise}' is a statement of kind `hypothesis`, which is a supposition by its kind: it is \
                         discharged, never held as a {held}. Leave `held_as` out for it, or change its kind"
                    ),
                );
            }
        }
        Ok(())
    }

    fn check_k(&self) -> Result<(), Refused> {
        let n = self.all().len();
        match (self.args.rule.as_str(), self.args.k) {
            ("k_of_n", None) => invalid(
                "k",
                format!(
                    "rule `k_of_n` needs `k`: how many of the {n} premise(s) must hold, 1 ≤ k ≤ {n}"
                ),
            ),
            ("k_of_n", Some(k)) if k < 1 || k > n as i64 => invalid(
                "k",
                format!("k = {k} with {n} premise(s): k_of_n needs 1 ≤ k ≤ {n}"),
            ),
            ("k_of_n", _) | (_, None) => Ok(()),
            (rule, Some(k)) => invalid(
                "k",
                format!(
                    "k = {k} is only read by rule `k_of_n`; with `{rule}` leave it out, or use `k_of_n`"
                ),
            ),
        }
    }

    /// Whether the conclusion already supports the step, or one of its premises.
    fn check_no_circle(&self, reader: &dyn Reader) -> Result<(), Refused> {
        let conclusion = &self.args.conclusion;
        let supported = Supported::by(reader, conclusion, None)?;
        for target in std::iter::once(&self.args.id).chain(self.given.keys().copied()) {
            if let Some(way) = supported.way_to(target) {
                return invalid(
                    "premises",
                    format!(
                        "this would be circular reasoning: '{conclusion}' already supports '{target}' ({way}), so the \
                         step would rest on its own conclusion and its verdict could never be computed. {EQUIVALENCES}"
                    ),
                );
            }
        }
        Ok(())
    }

    /// What the step discharges, its cases among it, must be assumed by it or beneath it: else it would close what was
    /// never opened.
    fn check_discharges(&self, reader: &dyn Reader) -> Result<(), Refused> {
        let args = self.args;
        if args.discharges.is_none() && args.cases.is_none() {
            return Ok(());
        }
        let (assumed, ordinary): (Vec<&String>, Vec<&String>) = self
            .all()
            .into_iter()
            .partition(|p| self.assumed.contains(p) || self.was_assumed(p));
        let mut open = assumed_beneath(reader, ordinary.into_iter())?;
        open.extend(assumed.into_iter().cloned());
        let closing = [("discharges", &args.discharges), ("cases", &args.cases)];
        for (field, closed) in closing {
            let never_opened = closed.iter().flatten().find(|c| !open.contains(*c));
            if let Some(named) = never_opened {
                let beneath = match open.is_empty() {
                    true => "nothing".to_string(),
                    false => Vec::from_iter(open).join(", "),
                };
                return invalid(
                    field,
                    format!(
                        "'{named}' is not assumed anywhere this step rests on, so there is nothing to discharge: \
                         mark it `assumed` on the step that supposes it (add_inference's `assumed`), then name it in \
                         `{field}`. Assumed beneath this step: {beneath}"
                    ),
                );
            }
        }
        Ok(())
    }

    /// The names in the step's own fields: none is empty, and each stands for what the field needs.
    fn check_what_it_names(&mut self, reader: &dyn Reader) -> Result<(), Refused> {
        let args = self.args;
        let itself = |named: &str| named == args.id || named == args.conclusion;
        for (field, names) in lists(args) {
            if names.is_some_and(|names| names.iter().any(|n| n.trim().is_empty())) {
                return invalid(
                    field,
                    format!("`{field}` holds an empty name; give each entry, or leave it out"),
                );
            }
        }
        for other in args.independent_of.iter().flatten() {
            if *other == args.id || reader.record(record::INFERENCE, other)?.is_none() {
                return invalid(
                    "independent_of",
                    format!(
                        "'{other}' is not another step of this design: a line is stated independent of another STEP \
                         (an Inference id), typically a second step concluding the same claim"
                    ),
                );
            }
        }
        if let Some(by) = reference(args.cases_exhaustive.as_ref()).filter(|by| !by.is_empty()) {
            if itself(by) {
                return invalid(
                    "cases_exhaustive",
                    format!(
                        "'{by}' cannot say this step's own cases are exhaustive: name the record (\"every integer is \
                         even or odd\") that does"
                    ),
                );
            }
            self.exhaustive = Some((by, one_type(reader, by, "cases_exhaustive")?));
        }
        for (field, said, legal) in named_values(args) {
            if let Some(said) = said.filter(|said| !legal.contains(&said.as_str())) {
                return invalid(
                    field,
                    format!(
                        "'{said}' is not a value of `{field}`: the legal values are {}",
                        legal.join(", ")
                    ),
                );
            }
        }
        if let Some(rule) = reference(args.rule_node.as_ref()).filter(|rule| !rule.is_empty()) {
            if itself(rule) {
                return invalid(
                    "rule_node",
                    format!("'{rule}' cannot state this step's own rule: name the node that does"),
                );
            }
            if self.given.keys().any(|premise| *premise == rule) {
                return invalid(
                    "rule_node",
                    format!(
                        "'{rule}' is named as a premise too: a rule is the step's rule, never one of its premises — \
                         leave it out of `premises`"
                    ),
                );
            }
            one_type(reader, rule, "rule_node")?;
        }
        for lemma in args.independent_except.iter().flatten() {
            if matches!(reader.record_by_id(lemma)?, ById::Absent) {
                return invalid(
                    "independent_except",
                    format!("no node '{lemma}' exists to be a lemma the lines may share"),
                );
            }
        }
        if let Some(how) = &args.confirmed_how
            && !["unconfirmed", "person", "checker"].contains(&how.as_str())
        {
            return invalid(
                "confirmed_how",
                format!(
                    "'{how}' is not a valid confirmation: the legal values are `person` (a named human), `checker` (a \
                     proof-checking program) and `unconfirmed` (nobody has)"
                ),
            );
        }
        Ok(())
    }

    /// The step's whole record: what stood, with what the call says over it.
    fn properties(&self, name_is_null: bool) -> Properties {
        let args = self.args;
        let mut now = self
            .before
            .as_ref()
            .map_or_else(Properties::new, |b| b.properties.clone());
        let text = |s: &str| Value::String(s.to_string());
        if name_is_null {
            now.remove("name");
        }
        if let Some(name) = &args.name {
            now.insert("name".into(), text(name));
        } else if !now.contains_key("name") {
            let name = generated_name(&args.rule, args.k, self.all().len(), &args.conclusion);
            now.insert("name".into(), Value::String(name));
        }
        now.insert("rule".into(), text(&args.rule));
        now.remove("k");
        now.extend(args.k.map(|k| ("k".to_string(), Value::Int(k))));
        for (field, said) in [
            ("rule_name", &args.rule_name),
            ("warrant", &args.warrant),
            ("confirmed_by", &args.confirmed_by),
            ("confirmed_how", &args.confirmed_how),
            ("confirmed_at", &args.confirmed_at),
            ("establishes", &args.establishes),
            ("conclusion_form", &args.conclusion_form),
            ("claimed_by", &args.claimed_by),
        ] {
            now.extend(said.as_deref().map(|said| (field.to_string(), text(said))));
        }
        for (field, names) in lists(args) {
            let Some(names) = names else { continue };
            let names: BTreeSet<&str> = names.iter().map(|n| n.trim()).collect();
            now.remove(field);
            if !names.is_empty() {
                let names = names.into_iter().map(text).collect();
                now.insert(field.into(), Value::List(names));
            }
        }
        for (field, said) in [
            ("cases_exhaustive", &args.cases_exhaustive),
            ("rule_node", &args.rule_node),
        ] {
            let Some(said) = reference(said.as_ref()) else {
                continue;
            };
            now.remove(field);
            if !said.is_empty() {
                now.insert(field.into(), text(said));
            }
        }
        now
    }

    /// What the link from a premise says after the call; `None` when that is what it says now.
    ///
    /// A premise already linked keeps what its link says, but for what the call says of it, and an assumed one named as
    /// ordinary stays assumed. One newly assumed is a new link.
    fn premise_says(&self, premise: &String) -> Option<Properties> {
        let is_assumed_now = self.assumed.contains(premise);
        let had = self.had.get(premise);
        let kept = had.filter(|link| is_assumed(link) || !is_assumed_now);
        let text = |s: &str| Value::String(s.to_string());
        let mut says = match kept {
            Some(link) => link.properties.clone(),
            None => {
                let uses = self.args.premises.iter().filter(|p| *p == premise).count();
                let uses = (uses > 1).then(|| ("uses".to_string(), Value::Int(uses as i64)));
                let role = is_assumed_now.then(|| ("role".to_string(), text("assumed")));
                uses.into_iter().chain(role).collect()
            }
        };
        if let Some((mark, _)) = self.marked.get(premise) {
            says.insert("reads_as".into(), text(mark));
        }
        if let Some(held) = self.held_as().filter(|_| is_assumed_now) {
            says.insert("held_as".into(), text(held));
        }
        had.is_none_or(|link| link.properties != says)
            .then_some(says)
    }

    fn write(&self, batch: &mut dyn Writer, name_is_null: bool) -> Result<(), Refused> {
        let step = self.args.id.as_str();
        let expect = match self.before {
            Some(_) => Expect::Existing,
            None => Expect::New,
        };
        batch.put_record(
            record::INFERENCE,
            step,
            self.properties(name_is_null),
            expect,
        )?;
        let marked = self.marked.iter().map(|(premise, (_, of))| (*premise, of));
        let named: BTreeMap<_, _> = marked
            .chain(self.given.iter().map(|(p, of)| (*p, of)))
            .collect();
        for (premise, of) in named {
            if let Some(says) = self.premise_says(premise) {
                batch.put_link(link::PREMISE_OF, of, premise, record::INFERENCE, step, says)?;
            }
        }
        let is_new = |by: &str| !self.all().iter().any(|premise| *premise == by);
        if let Some((by, of)) = self.exhaustive.as_ref().filter(|(by, _)| is_new(by)) {
            let mut says = Properties::new();
            if is_a_supposition(batch, by)? {
                says.insert("role".into(), Value::String("assumed".into()));
            }
            batch.put_link(link::PREMISE_OF, of, by, record::INFERENCE, step, says)?;
        }
        if !self.concluded {
            batch.put_link(
                link::CONCLUDES,
                record::INFERENCE,
                step,
                &self.conclusion_type,
                &self.args.conclusion,
                Properties::new(),
            )?;
        }
        if self.args.name.is_none() {
            name_by_premises(batch, step)?;
        }
        Ok(())
    }
}

/// A route recorded as tried and failing takes no part in a step.
fn no_failed_route(reader: &dyn Reader, args: &AddInference) -> Result<(), Refused> {
    if is_a_failed_route(reader, &args.conclusion)? {
        let why = failed_route_refusal(&args.conclusion, "the conclusion of a step");
        return invalid("conclusion", why);
    }
    let parts: [(&str, Vec<&String>); 4] = [
        ("premises", args.premises.iter().collect()),
        ("assumed", args.assumed.iter().flatten().collect()),
        ("cases_exhaustive", args.cases_exhaustive.iter().collect()),
        ("rule_node", args.rule_node.iter().collect()),
    ];
    for (field, named) in parts {
        for route in named {
            if is_a_failed_route(reader, route)? {
                let as_what = "a premise, an assumption or the rule of a step";
                return invalid(field, failed_route_refusal(route, as_what));
            }
        }
    }
    Ok(())
}

/// `add_inference`: write the step, or refuse it with nothing written. `nulled` are the arguments sent as null: each
/// unsets its field, and a null name puts back the one made from the step's rule and premises. `says_both` says of a
/// record whether it carries both its owner's intent and its delivery, so that a step may name which one it rests on: it is
/// `checks`' to say, which reads such a premise.
pub fn write(
    batch: &mut dyn Writer,
    args: &AddInference,
    nulled: &[String],
    says_both: &dyn Fn(&Record) -> bool,
) -> Result<StepWritten, Refused> {
    let checked = Checked::of(&*batch, args, says_both)?;
    let mut drawn = Drawn::default();
    for premise in checked.given.keys() {
        if checked.had.contains_key(*premise) {
            drawn.found(premise, link::PREMISE_OF, &args.id);
        } else {
            drawn.drew(premise, link::PREMISE_OF, &args.id);
        }
    }
    if checked.concluded {
        drawn.found(&args.id, link::CONCLUDES, &args.conclusion);
    } else {
        drawn.drew(&args.id, link::CONCLUDES, &args.conclusion);
    }
    let name_is_null = nulled.iter().any(|field| field == "name");
    checked.write(batch, name_is_null)?;
    let others: Vec<String> = nulled.iter().filter(|f| *f != "name").cloned().collect();
    let mut unset = unset_nulled(batch, record::INFERENCE, &args.id, &others)?;
    if name_is_null {
        unset.push("name".into());
        unset.sort();
    }
    let record = batch
        .record(record::INFERENCE, &args.id)?
        .ok_or_else(|| Refused::Failure(format!("the step {} was not written", args.id)))?;
    Ok(StepWritten {
        record,
        unset,
        drawn,
        revised: checked.before.is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::WriterFacts;
    use graph::stand_in::{StandInBatch, StandInDesign};
    use serde_json::json;
    use std::time::Duration;

    fn batch(design: &StandInDesign) -> StandInBatch {
        let nobody = WriterFacts::nobody("a test");
        design.batch(Duration::from_secs(10), nobody).unwrap()
    }

    fn text(pairs: &[(&str, &str)]) -> Properties {
        let pairs = pairs.iter();
        pairs
            .map(|(k, v)| (k.to_string(), Value::String(v.to_string())))
            .collect()
    }

    /// Five plain statements, `st:a` to `st:e`, and a hypothesis, `st:h`.
    fn design() -> StandInDesign {
        let design = crate::testing::empty();
        crate::register_rules(&design, None).unwrap();
        let mut b = batch(&design);
        for name in ["a", "b", "c", "d", "e", "h"] {
            let kind = if name == "h" {
                "hypothesis"
            } else {
                "proposition"
            };
            let says = text(&[
                ("name", name),
                ("statement", name),
                ("statement_kind", kind),
            ]);
            b.put_record("Requirement", &format!("st:{name}"), says, Expect::New)
                .unwrap();
        }
        b.commit().unwrap();
        design
    }

    fn asks(args: serde_json::Value) -> AddInference {
        let mut whole =
            json!({"id": "inf:s", "rule": "all", "premises": ["st:a"], "conclusion": "st:c"});
        let args = args.as_object().unwrap().clone();
        whole.as_object_mut().unwrap().extend(args);
        serde_json::from_value(whole).unwrap()
    }

    fn written(b: &mut StandInBatch, args: serde_json::Value) -> StepWritten {
        write(b, &asks(args), &[], &|_| false).unwrap()
    }

    fn refused(b: &mut StandInBatch, args: serde_json::Value) -> String {
        match write(b, &asks(args), &[], &|_| false) {
            Err(Refused::Refusal(said)) => said,
            other => panic!("not refused: {other:?}"),
        }
    }

    /// The step's record and every link at it, to compare what two ways of writing leave.
    fn stands(b: &StandInBatch, step: &str) -> (Option<Record>, Vec<Link>) {
        let links = b
            .links_in(step, None)
            .unwrap()
            .chain(b.links_out(step, None).unwrap());
        let mut links: Vec<Link> = links.map(Result::unwrap).collect();
        links.sort_by(|a, b| (&a.link_type, &a.from).cmp(&(&b.link_type, &b.from)));
        (b.record(record::INFERENCE, step).unwrap(), links)
    }

    /// The tool's published arguments refuse these values before the step is looked at; a caller that is not the tool is
    /// refused here, in reflow2's words, and in its order.
    #[test]
    fn a_value_that_is_none_of_its_field_is_refused_and_names_the_legal_ones() {
        let design = design();
        let mut b = batch(&design);
        for (args, said) in [
            (
                json!({"rule": "most", "id": " "}),
                "Validation error on Inference.rule: 'most' is not a rule. The legal values: `all` (every premise must \
                 hold), `any` (one is enough), `k_of_n` (at least k of them, with `k`) and `immediate` (not an \
                 inference: the conclusion is grasped directly). A named rule such as modus ponens is `all` with \
                 `rule_name`",
            ),
            (
                json!({"held_as": "hunch", "assumed": ["st:b"], "establishes": "belief"}),
                "Validation error on Inference.held_as: 'hunch' is not how an assumption is held. The legal values: \
                 `supposition` (a proof's hypothesis, to be discharged), `principle` (an argument's chosen starting \
                 point) and `model` (an idealization held on purpose)",
            ),
            (
                json!({"establishes": "belief", "conclusion_form": "heap"}),
                "Validation error on Inference.establishes: 'belief' is not a value of `establishes`: the legal \
                 values are entailment, derivability",
            ),
            (
                json!({"conclusion_form": "heap", "confirmed_how": "a feeling"}),
                "Validation error on Inference.conclusion_form: 'heap' is not a value of `conclusion_form`: the legal \
                 values are conjunction, biconditional",
            ),
            (
                json!({"confirmed_how": "a feeling"}),
                "Validation error on Inference.confirmed_how: 'a feeling' is not a valid confirmation: the legal \
                 values are `person` (a named human), `checker` (a proof-checking program) and `unconfirmed` (nobody \
                 has)",
            ),
        ] {
            assert_eq!(refused(&mut b, args), said);
            assert_eq!(stands(&b, "inf:s"), (None, vec![]), "nothing is written");
        }
    }

    /// A refused step leaves the batch as it was, whether the step was there or not: every check comes before the first
    /// write.
    #[test]
    fn a_refused_call_changes_nothing_of_a_step_that_stands() {
        let design = design();
        let mut b = batch(&design);
        written(
            &mut b,
            json!({"warrant": "Because.", "premises": ["st:a", "st:b"]}),
        );
        let before = stands(&b, "inf:s");
        for args in [
            json!({"warrant": "Other.", "conclusion": "st:d"}),
            json!({"warrant": "Other.", "premises": ["st:d", "st:none"]}),
            json!({"warrant": "Other.", "premises": ["st:c"]}),
            json!({"warrant": "Other.", "k": 1}),
            json!({"warrant": "Other.", "discharges": ["st:h"]}),
            json!({"warrant": "Other.", "as_intent": ["st:a"]}),
            json!({"warrant": "Other.", "rule_node": "st:none"}),
        ] {
            refused(&mut b, args);
            assert_eq!(stands(&b, "inf:s"), before);
        }
    }

    /// A step written whole and one written as a record and links are the same records, name and all.
    #[test]
    fn a_step_written_whole_is_the_one_its_record_and_links_make() {
        let design = design();
        let mut whole = batch(&design);
        let args = json!({"premises": ["st:a", "st:b", "st:a"], "assumed": ["st:h"], "rule": "k_of_n", "k": 2,
            "warrant": "Because.", "held_as": "supposition"});
        let step = written(&mut whole, args);
        assert!(!step.revised);
        let stood = stands(&whole, "inf:s");
        drop(whole);

        let mut by_parts = batch(&design);
        let says = [
            ("rule", Value::String("k_of_n".into())),
            ("k", Value::Int(2)),
        ];
        let mut says: Properties = says.map(|(k, v)| (k.to_string(), v)).into();
        says.extend(text(&[
            ("name", "2 of 3 premise(s) support st:c"),
            ("warrant", "Because."),
        ]));
        by_parts
            .put_record(record::INFERENCE, "inf:s", says, Expect::New)
            .unwrap();
        let twice = Properties::from([("uses".to_string(), Value::Int(2))]);
        let assumed = text(&[("role", "assumed"), ("held_as", "supposition")]);
        for (premise, says) in [
            ("st:a", twice),
            ("st:b", Properties::new()),
            ("st:h", assumed),
        ] {
            by_parts
                .put_link(
                    link::PREMISE_OF,
                    "Requirement",
                    premise,
                    record::INFERENCE,
                    "inf:s",
                    says,
                )
                .unwrap();
        }
        by_parts
            .put_link(
                link::CONCLUDES,
                record::INFERENCE,
                "inf:s",
                "Requirement",
                "st:c",
                Properties::new(),
            )
            .unwrap();
        assert_eq!(stands(&by_parts, "inf:s"), stood);
    }

    /// The owner's rule, that what is withdrawn counts nowhere: a step an accepted decision has withdrawn supposes
    /// nothing for another to discharge.
    #[test]
    fn a_withdrawn_step_lends_no_assumption_to_discharge() {
        let design = design();
        let mut b = batch(&design);
        written(
            &mut b,
            json!({"id": "inf:under", "assumed": ["st:h"], "conclusion": "st:b"}),
        );
        let over = json!({"premises": ["st:b"], "discharges": ["st:h"]});
        let decides = text(&[("name", "No"), ("decision", "No."), ("status", "proposed")]);
        b.put_record(record::DECISION, "dec:no", decides, Expect::New)
            .unwrap();
        b.put_link(
            link::OBSOLETES,
            record::DECISION,
            "dec:no",
            record::INFERENCE,
            "inf:under",
            Properties::new(),
        )
        .unwrap();
        written(
            &mut b,
            json!({"id": "inf:proposed", "conclusion": "st:d", "premises": ["st:b"],
            "discharges": ["st:h"]}),
        );
        let decides = text(&[("name", "No"), ("decision", "No."), ("status", "accepted")]);
        b.put_record(record::DECISION, "dec:no", decides, Expect::Existing)
            .unwrap();
        assert_eq!(
            refused(&mut b, over),
            "Validation error on Inference.discharges: 'st:h' is not assumed anywhere this step rests on, so there is \
             nothing to discharge: mark it `assumed` on the step that supposes it (add_inference's `assumed`), then \
             name it in `discharges`. Assumed beneath this step: nothing"
        );
    }
}
