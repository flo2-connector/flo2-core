//! The calculation unit (detailed design 6, "calculation"): a number worked out in the call that saves what rests on it,
//! its calculation kept, and worked out again when a quantity it used changes.
//!
//! flo2-core's own; reflow2 has nothing of the kind. The arithmetic is `calc`'s, which knows nothing of a design
//! (interface 19). What is a design's is here:
//!
//! - **What is kept.** One Artifact for each calculation, its text whole in `signature` and that text's own hash in
//!   `checksum`. It DEPENDS_ON each quantity it used, as `add_artifact`'s `inputs` draws it, and DOCUMENTS what rests on
//!   it: a decision, or the quantity whose limit it is, whose `limit_source` names it. So every report that reads a kept
//!   output reads this one.
//! - **Following.** A quantity that changes has every calculation that used it worked out again in the same batch, the
//!   nearest first, with the quantities they give ([`register`]). One that cannot be is left as it was: it then reads as
//!   owed a re-run, and [`followed`] says why.
//! - **Shares.** A part's contribution to a budget may be the number of a quantity, named as its `source`. It is told in the
//!   budget's unit and moves with the quantity, in the same write.
//! - **Reading.** A kept calculation read whole says whether its text, run again now, gives what it says (`run_again`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use calc::{Because, Bounds, Calculation, Formula, Input, ShownValue, Source, Worked};
use graph::{
    ById, Fields, GraphError, Link, Properties, Reader, Record, Rule, RunsRules, Scope, Value,
    Writer, WriterFacts, Written,
};
use schema::names;
use serde::{Deserialize, Serialize};

use crate::Refused;
use crate::artifact::register::{InputArg, set_inputs};
use crate::common::drawn::Drawn;
use crate::common::fields::revise_or_create;
use crate::common::keep_prior::preserve_prior;

/// A number to be worked out, as `add_constraint` and `add_decision` take it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToWorkOut {
    /// Over the names of `inputs`: `"capacity / draw"`.
    pub formula: String,
    /// What the answer is called; a decision that rests on several numbers names each.
    #[serde(default)]
    pub result: Option<String>,
    /// The unit the answer is wanted in.
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub inputs: Vec<InputOf>,
}

/// One input of the formula: a value said here, or a number the design holds.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputOf {
    pub name: String,
    /// With its unit: `"5200 mAh"`; or a number, with `unit` beside it.
    #[serde(default)]
    pub value: Option<serde_json::Value>,
    #[serde(default)]
    pub unit: Option<String>,
    /// Where a value said here came from.
    #[serde(default)]
    pub source: Option<String>,
    /// The quantity of the design, or the kept calculation, whose number it is.
    #[serde(default)]
    pub from: Option<String>,
}

/// What a calculation gave, for the reply of the call that asked for it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorkedOut {
    /// The record that keeps it.
    pub calculation: String,
    pub result: String,
    pub value: String,
    /// The exact value, where `value` is rounded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exact: Option<String>,
    pub formula: Vec<String>,
    pub working: Vec<String>,
    /// The inputs that say nothing of where they came from.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inputs_without_source: Vec<String>,
}

/// A calculation that a change to a quantity set off, for the reply of the call that made the change.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Followed {
    pub calculation: String,
    pub result: String,
    pub was: String,
    /// The value now; none when it could not be worked out again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub now: Option<String>,
    /// The quantities and decisions that rest on it.
    pub rests_on_it: Vec<String>,
    /// Why it was not worked out again. It stands as it was, and reads as owed a re-run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_worked_out: Option<String>,
}

/// The first words of a kept text: what tells a calculation from any other Artifact, with its hash beside it.
const FORMAT: &str = "\"record_format\":\"calculation\"";

const TEXT: &str = "signature";
const CHECKSUM: &str = "checksum";
/// What an answer is called when the call gives it no name.
const RESULT: &str = "result";

fn text<'a>(properties: &'a Properties, key: &str) -> Option<&'a str> {
    properties.get(key).and_then(Value::as_str)
}

/// The kept text of an Artifact that is a calculation; none for any other.
fn kept_text(artifact: &Record) -> Option<&str> {
    text(&artifact.properties, TEXT).filter(|t| t.starts_with('{') && t.contains(FORMAT))
}

/// The formula of an Artifact that keeps a calculation, as a person reads it, with its steps behind each other; none for
/// any other Artifact.
pub fn formula_kept(artifact: &Record) -> Option<&str> {
    kept_text(artifact).and_then(|_| text(&artifact.properties, "description"))
}

/// Whether the record `id` is a calculation flo2-core kept.
fn is_kept<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<bool, GraphError> {
    let artifact = reader.record(names::record::ARTIFACT, id)?;
    Ok(artifact.as_ref().and_then(kept_text).is_some())
}

/// What a kept text says its answer is.
struct Answer {
    result: String,
    /// As it is written for a person.
    value: String,
    /// Exactly, as another calculation takes it.
    exactly: String,
    /// The number alone, as a quantity holds it.
    number: Option<f64>,
}

fn answer_of(kept: &str) -> Option<Answer> {
    let kept: serde_json::Value = serde_json::from_str(kept).ok()?;
    let answer = kept.get("result")?;
    let part = |key: &str| answer.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let value = part("value")?;
    Some(Answer {
        result: part("node")?,
        exactly: part("exact").unwrap_or_else(|| value.clone()),
        number: value.split(' ').next().and_then(|n| n.parse().ok()),
        value,
    })
}

fn refused(what: &str, words: impl std::fmt::Display) -> Refused {
    Refused::Refusal(format!("{what}: {words}. Nothing was written"))
}

/// What `calc` did not read, with where to go when it is right and only not worked out here.
fn not_read(what: &str, e: &calc::NotRead) -> Refused {
    match &e.because {
        Because::Wrong => refused(what, e),
        Because::NotHere(_) => refused(what, format!("{e}. {ELSEWHERE}")),
    }
}

const ELSEWHERE: &str = "Where the helper flo2-calc is connected it may work this out: register what it gives with \
     add_artifact, its `inputs` named, and pass that record as `limit_source` or in `documented_by`";

/// A number as `calc` reads it, with its unit.
fn with_unit(number: &str, unit: Option<&str>) -> String {
    match unit.map(str::trim).filter(|u| !u.is_empty()) {
        Some(unit) => format!("{number} {unit}"),
        None => number.to_string(),
    }
}

/// The number a quantity holds, with its unit, as `calc` reads it: exactly what its calculation gave, where it was worked
/// out, since what the record holds of a third is rounded; or else the shortest decimal that is the stored one.
fn number_of<R: Reader + ?Sized>(
    reader: &R,
    quantity: &Record,
) -> Result<Option<String>, GraphError> {
    let Some(limit) = quantity
        .properties
        .get("limit")
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite())
    else {
        return Ok(None);
    };
    if let Some(source) = text(&quantity.properties, "limit_source")
        && let Some(artifact) = reader.record(names::record::ARTIFACT, source)?
        && let Some(answer) = kept_text(&artifact).and_then(answer_of)
        && answer.number == Some(limit)
    {
        return Ok(Some(answer.exactly));
    }
    let unit = text(&quantity.properties, "unit");
    Ok(Some(with_unit(&format!("{limit}"), unit)))
}

/// The value of one input, where it came from, and the record it is linked to when the design holds it.
fn value_of(
    batch: &dyn Writer,
    what: &str,
    input: &InputOf,
) -> Result<(String, Option<Source>, Option<InputArg>), Refused> {
    let name = &input.name;
    let blank = |s: &Option<String>| {
        s.as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let Some(from) = blank(&input.from) else {
        let value = match &input.value {
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(v @ (serde_json::Value::Number(_) | serde_json::Value::Bool(_))) => v.to_string(),
            Some(_) => {
                return Err(refused(
                    what,
                    format!(
                        "the `value` of '{name}' is a text with its unit, such as \"5200 mAh\", or a number"
                    ),
                ));
            }
            None => {
                return Err(refused(
                    what,
                    format!(
                        "'{name}' has no value: give `value` with its unit and `source`, or `from`, the id of the \
                         quantity whose number it is"
                    ),
                ));
            }
        };
        let value = with_unit(&value, blank(&input.unit).as_deref());
        return Ok((value, blank(&input.source).map(Source::Text), None));
    };
    if input.value.is_some() || input.unit.is_some() || input.source.is_some() {
        return Err(refused(
            what,
            format!(
                "'{name}' takes its number `from` '{from}', which holds its value, its unit and its source; leave \
                 those out here"
            ),
        ));
    }
    let link = InputArg {
        node_id: from.clone(),
        input: Some(name.clone()),
        ..Default::default()
    };
    let named = |key: &str| source_of(key, &from);
    if let Some(quantity) = batch.record(names::record::CONSTRAINT, &from)? {
        let value = number_of(batch, &quantity)?.ok_or_else(|| {
            refused(
                what,
                format!("'{name}' takes its number `from` '{from}', which holds none: give it a `limit` first"),
            )
        })?;
        return Ok((value, Some(named("design_quantity")), Some(link)));
    }
    if let Some(artifact) = batch.record(names::record::ARTIFACT, &from)?
        && let Some(answer) = kept_text(&artifact).and_then(answer_of)
    {
        return Ok((answer.exactly, Some(named("design_node")), Some(link)));
    }
    Err(refused(
        what,
        format!(
            "'{name}' takes its number `from` '{from}', which is no quantity of this design (add_constraint with \
             `limit` and `unit`) and no calculation it keeps"
        ),
    ))
}

/// A calculation read and worked out, and not yet kept.
#[derive(Debug)]
pub(crate) struct Ready {
    id: String,
    formula: String,
    worked: Worked,
    answer: ShownValue,
    links: Vec<InputArg>,
    without_source: Vec<String>,
}

impl Ready {
    /// The number, for a quantity: with the unit it is in, empty for none.
    pub(crate) fn number(&self) -> Option<(f64, &str)> {
        let number = self.answer.as_f64()?;
        Some((number, self.answer.unit.as_str()))
    }

    /// The record that will keep it.
    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    /// The answer as it is written, with its unit.
    pub(crate) fn value(&self) -> &str {
        &self.answer.value
    }
}

/// The record that keeps the calculation of a quantity's limit, or the one a decision calls `result`.
pub(crate) fn id_for(owner: &str, result: Option<&str>) -> String {
    match result {
        Some(result) => format!("art:calculation:{owner}:{result}"),
        None => format!("art:calculation:{owner}"),
    }
}

/// Read and work out `asked`, to be kept as the record `id` for `owner`. Nothing is written. `what` names the argument in
/// a refusal, and `unit` is the unit the answer goes in when the calculation names none.
pub(crate) fn work_out(
    batch: &dyn Writer,
    what: &str,
    asked: &ToWorkOut,
    (id, owner): (String, &str),
    unit: Option<&str>,
) -> Result<Ready, Refused> {
    if batch.record(names::record::ARTIFACT, &id)?.is_some() && !is_kept(batch, &id)? {
        return Err(refused(
            what,
            format!("its record would be '{id}', which is a file of this design"),
        ));
    }
    let mut values = Vec::with_capacity(asked.inputs.len());
    let mut links: Vec<InputArg> = Vec::new();
    for input in &asked.inputs {
        let (value, source, link) = value_of(batch, what, input)?;
        if let Some(link) = link {
            if let Some(twice) = links.iter().find(|l| l.node_id == link.node_id) {
                return Err(refused(
                    what,
                    format!(
                        "'{}' and '{}' are both `from` '{}': use one name for it in the formula",
                        twice.input.as_deref().unwrap_or_default(),
                        input.name,
                        link.node_id
                    ),
                ));
            }
            links.push(link);
        }
        values.push((input.name.as_str(), value, source));
    }
    for link in &links {
        if let Some(via) = rests_on(batch, &link.node_id, &[owner, &id])? {
            return Err(refused(
                what,
                format!(
                    "'{}' is itself worked out from '{via}', so this number would rest on itself",
                    link.node_id
                ),
            ));
        }
    }
    let inputs: Vec<Input<'_>> = values
        .iter()
        .map(|(name, value, source)| Input {
            name,
            value,
            source: source.clone(),
            note: None,
        })
        .collect();
    let calculation = Calculation::from_formula(&Formula {
        text: &asked.formula,
        result: asked.result.as_deref().unwrap_or(RESULT),
        unit: asked.unit.as_deref().or(unit),
        inputs: &inputs,
    })
    .map_err(|e| not_read(what, &e))?;
    let without_source = calculation
        .without_source()
        .into_iter()
        .map(str::to_string)
        .collect();
    let worked = calculation
        .work_out(&Bounds::default())
        .map_err(|e| refused(what, why_not(&e)))?;
    let answer = worked.results.first().cloned().ok_or_else(|| {
        Refused::Failure(format!(
            "{what}: a calculation was worked out and has no answer"
        ))
    })?;
    Ok(Ready {
        id,
        formula: asked.formula.clone(),
        worked,
        answer,
        links,
        without_source,
    })
}

/// Why a step could not be worked out, in words.
fn why_not(e: &calc::Refused) -> String {
    let step = match &e.op {
        Some(op) => format!("{op} ({})", e.node),
        None => e.node.clone(),
    };
    let more = match e.kind {
        calc::RefusalKind::NotHere => format!(". {ELSEWHERE}"),
        _ => String::new(),
    };
    format!("{step} cannot be worked out: {}{more}", e.reason)
}

/// The record a quantity or a calculation was itself worked out from.
fn comes_from<R: Reader + ?Sized>(batch: &R, id: &str) -> Result<Vec<String>, GraphError> {
    if let Some(quantity) = batch.record(names::record::CONSTRAINT, id)? {
        return Ok(match text(&quantity.properties, "limit_source") {
            Some(source) if is_kept(batch, source)? => vec![source.to_string()],
            _ => Vec::new(),
        });
    }
    if is_kept(batch, id)? {
        return Ok(inputs_of(batch, id)?.into_iter().map(|l| l.to).collect());
    }
    Ok(Vec::new())
}

/// The first of `these` that `start` is worked out from, as far back as it goes, or that it is.
fn rests_on(batch: &dyn Writer, start: &str, these: &[&str]) -> Result<Option<String>, GraphError> {
    let mut seen = BTreeSet::from([start.to_string()]);
    let mut queue = VecDeque::from([start.to_string()]);
    while let Some(id) = queue.pop_front() {
        if these.contains(&id.as_str()) {
            return Ok(Some(id));
        }
        for further in comes_from(batch, &id)? {
            if seen.insert(further.clone()) {
                queue.push_back(further);
            }
        }
    }
    Ok(None)
}

/// The links from a calculation to the quantities and calculations it used.
fn inputs_of<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<Vec<Link>, GraphError> {
    reader
        .links_out(id, Some(names::link::DEPENDS_ON))?
        .filter(|l| !matches!(l, Ok(l) if !l.properties.contains_key("used_basis")))
        .collect()
}

/// The calculations that used the quantity or calculation `id`.
fn users_of<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<Vec<String>, GraphError> {
    let mut users = Vec::new();
    for l in reader.links_in(id, Some(names::link::DEPENDS_ON))? {
        let l = l?;
        if l.properties.contains_key("used_basis") && is_kept(reader, &l.from)? {
            users.push(l.from);
        }
    }
    users.sort();
    Ok(users)
}

/// What rests on a calculation: every record it documents, by type and id.
fn resting_on<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
) -> Result<Vec<(String, String)>, GraphError> {
    let mut resting = Vec::new();
    for l in reader.links_out(id, Some(names::link::DOCUMENTS))? {
        let to = l?.to;
        for record_type in [names::record::CONSTRAINT, names::record::DECISION] {
            if reader.record(record_type, &to)?.is_some() {
                resting.push((record_type.to_string(), to.clone()));
            }
        }
    }
    resting.sort();
    Ok(resting)
}

/// The quantities whose limit the calculation `id` is.
fn gives<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<Vec<Record>, GraphError> {
    let mut quantities = Vec::new();
    for (record_type, to) in resting_on(reader, id)? {
        if record_type == names::record::CONSTRAINT
            && let Some(quantity) = reader.record(&record_type, &to)?
            && text(&quantity.properties, "limit_source") == Some(id)
        {
            quantities.push(quantity);
        }
    }
    Ok(quantities)
}

/// What a kept calculation's record holds of `worked`: its text, the text's own hash, and its answer in words.
fn as_kept(worked: &Worked) -> Result<Properties, String> {
    let kept = worked.to_keep();
    let hash = serde_json::from_str::<serde_json::Value>(&kept)
        .ok()
        .and_then(|k| k.get("content_hash")?.as_str().map(str::to_string))
        .ok_or("a kept calculation states no hash of itself")?;
    let words = worked
        .formula
        .iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join("; ");
    Ok(Properties::from_iter([
        ("description".to_string(), Value::String(words)),
        (TEXT.to_string(), Value::String(kept)),
        (CHECKSUM.to_string(), Value::String(hash)),
    ]))
}

/// Keep a calculation: its record, the links to what it used, and the link to `owner`, which rests on it.
pub(crate) fn keep(
    batch: &mut dyn Writer,
    ready: Ready,
    (owner_type, owner): (&str, &str),
    drawn: &mut Drawn,
) -> Result<WorkedOut, Refused> {
    let Ready {
        id,
        formula,
        worked,
        answer,
        links,
        without_source,
    } = ready;
    let mut set = as_kept(&worked).map_err(Refused::Failure)?;
    set.insert(
        "name".into(),
        Value::String(format!("Calculation: {} = {formula}", answer.node)),
    );
    set.insert("artifact_type".into(), Value::String("data".into()));
    set.insert("status".into(), Value::String("realized".into()));
    if let Some(prior) = revise_or_create(batch, names::record::ARTIFACT, &id, set)? {
        keep_what_it_was(batch, &prior)?;
    }
    set_inputs(batch, &id, links)?;
    if batch.link(names::link::DOCUMENTS, &id, owner)?.is_some() {
        drawn.found(&id, names::link::DOCUMENTS, owner);
    } else {
        batch.put_link(
            names::link::DOCUMENTS,
            names::record::ARTIFACT,
            &id,
            owner_type,
            owner,
            Properties::new(),
        )?;
        drawn.drew(&id, names::link::DOCUMENTS, owner);
    }
    Ok(WorkedOut {
        calculation: id,
        result: answer.node,
        value: answer.value,
        exact: answer.exact,
        formula: worked.formula.iter().map(|l| l.text.clone()).collect(),
        working: worked.working.iter().map(|w| w.text.clone()).collect(),
        inputs_without_source: without_source,
    })
}

/// A snapshot of `prior`, where its record holds something else now.
fn keep_what_it_was(batch: &mut dyn Writer, prior: &Record) -> Result<(), GraphError> {
    if let Some(now) = batch.record(&prior.record_type, &prior.id)? {
        preserve_prior(batch, prior, &now.properties)?;
    }
    Ok(())
}

/// Why a call may not write over a quantity's number by hand: the calculation it comes from, when it has one.
pub(crate) fn number_comes_from(
    batch: &dyn Writer,
    quantity: &Record,
) -> Result<Option<String>, GraphError> {
    match text(&quantity.properties, "limit_source") {
        Some(source) if is_kept(batch, source)? => Ok(Some(source.to_string())),
        _ => Ok(None),
    }
}

/// Register the rule that a number follows the quantities it was worked out from.
pub(crate) fn register(design: &dyn RunsRules) -> Result<(), GraphError> {
    for record_type in [names::record::CONSTRAINT, names::record::ARTIFACT] {
        design.register_rule(Rule::after_write(
            format!("a number follows the quantities it was worked out from ({record_type})"),
            Scope::of(record_type),
            follow,
        ))?;
    }
    design.register_rule(Rule::when_read(
        "a kept calculation is run again as it is read",
        Scope::of(names::record::ARTIFACT),
        ran_again,
    ))
}

/// What a record read whole says of a kept calculation: whether its text, run again now, gives what it says. A text is
/// only a text, and whoever writes the record can write another; its own hash shows a slip and no intent. So a reader that
/// is to rest something on the number is given flo2-core's own word. It says too when the number is no longer the design's
/// (`inputs_moved`). Nothing on any other Artifact.
fn ran_again(reader: &dyn Reader, artifact: &Record) -> Result<Fields, GraphError> {
    let Some(kept) = kept_text(artifact) else {
        return Ok(Fields::new());
    };
    let mut says = Vec::new();
    let mut now = None;
    let reads = match calc::run_again(kept, &Bounds::default()) {
        Ok(calc::RanAgain::Same(worked)) => {
            now = Some(worked);
            "holds"
        }
        Ok(calc::RanAgain::Differs(worked, differences)) => {
            says.extend(
                differences
                    .iter()
                    .map(|d| format!("{}: it says {}, and gives {}", d.place, d.kept, d.now)),
            );
            now = Some(worked);
            "differs"
        }
        Ok(calc::RanAgain::Refused(refused)) => {
            says.push(refused.reason);
            "cannot_be_run"
        }
        Err(not_read) => {
            says.push(format!("{}: {}", not_read.place, not_read.problem));
            "cannot_be_read"
        }
    };
    let mut reads = reads;
    if let Some(worked) = &now
        && reads == "holds"
        && let Ok(whole) = serde_json::from_str::<serde_json::Value>(&worked.to_keep())
        && let hash = whole["content_hash"].as_str()
        && text(&artifact.properties, CHECKSUM) != hash
    {
        reads = "differs";
        says.push("the record's checksum is not its text's `content_hash`".into());
    }
    let mut said = BTreeMap::from([("reads".to_string(), Value::String(reads.into()))]);
    if let Some(worked) = now {
        let values = worked.results.iter().map(|r| {
            let gives = BTreeMap::from([
                ("result".to_string(), Value::String(r.node.clone())),
                ("value".to_string(), Value::String(r.value.clone())),
                (
                    "exactly".to_string(),
                    Value::String(r.exactly().to_string()),
                ),
            ]);
            Value::Map(gives)
        });
        said.insert("gives".into(), Value::List(values.collect()));
    }
    if !says.is_empty() {
        let says = says.into_iter().map(Value::String).collect();
        said.insert("says".into(), Value::List(says));
    }
    let moved = inputs_moved(reader, artifact)?;
    if !moved.is_empty() {
        let moved = moved.into_iter().map(Value::String).collect();
        said.insert("inputs_moved".into(), Value::List(moved));
    }
    Ok(vec![("run_again".into(), Value::Map(said))])
}

/// Why a kept calculation's number is no longer what the design gives: a quantity it took has moved since, or one that a
/// calculation it rests on took, as far back as they go, and the number did not follow. Empty when it is the design's.
fn inputs_moved(reader: &dyn Reader, artifact: &Record) -> Result<Vec<String>, GraphError> {
    let mut says = Vec::new();
    let mut seen = BTreeSet::from([artifact.id.clone()]);
    let mut queue = VecDeque::from([artifact.id.clone()]);
    while let Some(id) = queue.pop_front() {
        if let Some(record) = reader.record(names::record::ARTIFACT, &id)?
            && let Some(answer) = kept_text(&record).and_then(answer_of)
        {
            let why = match again(reader, &record)? {
                Again::AsItWas => None,
                Again::Not(why) => Some(why),
                Again::Worked(now) => now
                    .results
                    .first()
                    .filter(|r| r.exactly() != answer.exactly)
                    .map(|r| {
                        format!(
                            "a quantity it took has changed since: it says {}, and now gives {}",
                            answer.value, r.value
                        )
                    }),
            };
            match why {
                Some(why) if id == artifact.id => says.push(why),
                Some(why) => says.push(format!("it rests on '{id}': {why}")),
                None => {}
            }
        }
        for further in comes_from(reader, &id)? {
            if seen.insert(further.clone()) {
                queue.push_back(further);
            }
        }
    }
    Ok(says)
}

/// Whether a write moved the number a record holds.
fn moved(before: &Record, now: &Record) -> bool {
    let differs = |key: &str| before.properties.get(key) != now.properties.get(key);
    if now.record_type == names::record::CONSTRAINT {
        differs("limit") || differs("unit")
    } else {
        kept_text(now).is_some() && differs(CHECKSUM)
    }
}

/// After a quantity or a calculation was written: work out again every calculation that used it, and every one that
/// used what those give. A write that moved no number asks nothing more than what the write itself says.
fn follow(
    batch: &mut dyn Writer,
    written: &Written,
    _: &WriterFacts,
) -> Result<Fields, GraphError> {
    let Written::RecordPut {
        record,
        before: Some(before),
    } = written
    else {
        return Ok(Fields::new());
    };
    if moved(before, record) {
        shares_follow(batch, before, record)?;
        for id in in_order(&*batch, &record.id)? {
            work_out_again(batch, &id)?;
        }
    }
    Ok(Fields::new())
}

/// Every calculation that rests on `start`, each after those it rests on itself. Those in a circle, which no call of
/// flo2-core's makes, are left out.
fn in_order(batch: &dyn Writer, start: &str) -> Result<Vec<String>, GraphError> {
    let mut feeds: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut waits_for: BTreeMap<String, usize> = BTreeMap::new();
    let mut queue: VecDeque<String> = users_of(batch, start)?.into();
    while let Some(id) = queue.pop_front() {
        if feeds.contains_key(&id) {
            continue;
        }
        let mut fed: BTreeSet<String> = users_of(batch, &id)?.into_iter().collect();
        for quantity in gives(batch, &id)? {
            fed.extend(users_of(batch, &quantity.id)?);
        }
        for next in &fed {
            *waits_for.entry(next.clone()).or_default() += 1;
            queue.push_back(next.clone());
        }
        feeds.insert(id, fed);
    }
    let mut ready: VecDeque<String> = feeds
        .keys()
        .filter(|id| !waits_for.contains_key(*id))
        .cloned()
        .collect();
    let mut order = Vec::with_capacity(feeds.len());
    while let Some(id) = ready.pop_front() {
        for next in &feeds[&id] {
            if let Some(n) = waits_for.get_mut(next) {
                *n -= 1;
                if *n == 0 {
                    ready.push_back(next.clone());
                }
            }
        }
        order.push(id);
    }
    Ok(order)
}

/// What a calculation holds now, and what it would give on the numbers the design holds now.
enum Again {
    /// No number it used has moved.
    AsItWas,
    Worked(Box<Worked>),
    Not(String),
}

/// The quantities and calculations of the design a kept text says it took. A deleted one takes its link with it, and the
/// text is then the only place that names it.
fn taken_from(kept: &str) -> Vec<String> {
    let kept: serde_json::Value = serde_json::from_str(kept).unwrap_or_default();
    let nodes = kept["graph"]["nodes"].as_array().into_iter().flatten();
    nodes
        .filter_map(|node| node["source"].as_object())
        .filter(|source| !source.contains_key("design"))
        .filter_map(|source| {
            ["design_quantity", "design_node"]
                .iter()
                .find_map(|k| source.get(*k)?.as_str())
        })
        .map(str::to_string)
        .collect()
}

/// Work out the calculation `artifact` on the numbers its inputs hold now. Nothing is written.
fn again<R: Reader + ?Sized>(reader: &R, artifact: &Record) -> Result<Again, GraphError> {
    let Some(kept) = kept_text(artifact) else {
        return Ok(Again::AsItWas);
    };
    let mut changed: Vec<(String, String, Source)> = Vec::new();
    let inputs = inputs_of(reader, &artifact.id)?;
    if let Some(gone) = taken_from(kept)
        .into_iter()
        .find(|id| !inputs.iter().any(|l| l.to == *id))
    {
        return Ok(Again::Not(format!(
            "'{gone}', which it took, is no longer linked to it"
        )));
    }
    for l in inputs {
        let Some(name) = text(&l.properties, "input") else {
            continue;
        };
        if let Some(quantity) = reader.record(names::record::CONSTRAINT, &l.to)? {
            let same =
                |used: &str, holds: &str| l.properties.get(used) == quantity.properties.get(holds);
            if same("value_used", "limit") && same("unit_used", "unit") {
                continue;
            }
            let Some(value) = number_of(reader, &quantity)? else {
                return Ok(Again::Not(format!("'{}' holds no number now", l.to)));
            };
            changed.push((name.into(), value, source_of("design_quantity", &l.to)));
        } else if let Some(used) = reader.record(names::record::ARTIFACT, &l.to)? {
            if text(&l.properties, "checksum_used") == text(&used.properties, CHECKSUM) {
                continue;
            }
            let Some(answer) = kept_text(&used).and_then(answer_of) else {
                return Ok(Again::Not(format!("'{}' is no calculation now", l.to)));
            };
            changed.push((name.into(), answer.exactly, source_of("design_node", &l.to)));
        }
    }
    if changed.is_empty() {
        return Ok(Again::AsItWas);
    }
    let mut calculation = match Calculation::from_kept(kept) {
        Ok(calculation) => calculation,
        Err(e) => return Ok(Again::Not(format!("its kept text does not read: {e}"))),
    };
    for (name, value, source) in changed {
        calculation = match calculation.with_input(&name, &value, Some(source)) {
            Ok(calculation) => calculation,
            Err(e) => return Ok(Again::Not(e.to_string())),
        };
    }
    Ok(match calculation.work_out(&Bounds::default()) {
        Ok(worked) => Again::Worked(Box::new(worked)),
        Err(e) => Again::Not(why_not(&e)),
    })
}

fn source_of(key: &str, id: &str) -> Source {
    Source::Named(BTreeMap::from([(key.to_string(), id.to_string())]))
}

/// Work out one calculation again and write what it gives: its record, what it used, and the quantities whose limit it
/// is. One that cannot be is left whole as it was.
fn work_out_again(batch: &mut dyn Writer, id: &str) -> Result<(), GraphError> {
    let Some(artifact) = batch.record(names::record::ARTIFACT, id)? else {
        return Ok(());
    };
    let Again::Worked(worked) = again(&*batch, &artifact)? else {
        return Ok(());
    };
    let Some(answer) = worked.results.first() else {
        return Ok(());
    };
    let quantities = gives(&*batch, id)?;
    let number = answer.as_f64();
    if !quantities.is_empty() && number.is_none() {
        return Ok(());
    }
    let Ok(set) = as_kept(&worked) else {
        return Ok(());
    };
    batch.change_record(names::record::ARTIFACT, id, set, &[])?;
    keep_what_it_was(batch, &artifact)?;
    for l in inputs_of(&*batch, id)? {
        let mut properties = l.properties.clone();
        let now = if let Some(quantity) = batch.record(names::record::CONSTRAINT, &l.to)? {
            [("value_used", "limit"), ("unit_used", "unit")]
                .map(|(used, holds)| (used, quantity.properties.get(holds).cloned()))
                .to_vec()
        } else if let Some(used) = batch.record(names::record::ARTIFACT, &l.to)? {
            vec![("checksum_used", used.properties.get(CHECKSUM).cloned())]
        } else {
            continue;
        };
        for (key, value) in now {
            match value {
                Some(value) => properties.insert(key.into(), value),
                None => properties.remove(key),
            };
        }
        if properties == l.properties {
            continue;
        }
        properties.insert("used_basis".into(), Value::String("current".into()));
        batch.put_link(
            names::link::DEPENDS_ON,
            names::record::ARTIFACT,
            id,
            &type_of(&*batch, &l.to)?,
            &l.to,
            properties,
        )?;
    }
    for quantity in quantities {
        let Some(number) = number else { continue };
        let set = Properties::from_iter([("limit".to_string(), Value::Float(number))]);
        batch.change_record(names::record::CONSTRAINT, &quantity.id, set, &[])?;
        keep_what_it_was(batch, &quantity)?;
        if let Some(now) = batch.record(names::record::CONSTRAINT, &quantity.id)? {
            shares_follow(batch, &quantity, &now)?;
        }
    }
    Ok(())
}

/// The number of a quantity as a part's share of a budget: in the budget's unit when it can be told in it, and as the
/// quantity holds it when not.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Share {
    from: String,
    pub(crate) number: f64,
    pub(crate) unit: Option<String>,
}

impl Share {
    /// Whether a link to a part says this number, and so follows it.
    pub(crate) fn is_held_by(&self, link: &Properties) -> bool {
        text(link, "source") == Some(&self.from)
            && link.get("contribution").and_then(Value::as_f64) == Some(self.number)
            && text(link, "unit").is_none_or(|unit| self.unit.as_deref() == Some(unit))
    }

    /// Say that the budget rests on the quantity. It is how the budget is found when the quantity changes.
    pub(crate) fn is_followed_by(
        &self,
        batch: &mut dyn Writer,
        budget: &str,
    ) -> Result<(), GraphError> {
        if batch
            .link(names::link::DEPENDS_ON, budget, &self.from)?
            .is_none()
        {
            let quantity = names::record::CONSTRAINT;
            let depends_on = names::link::DEPENDS_ON;
            batch.put_link(
                depends_on,
                quantity,
                budget,
                quantity,
                &self.from,
                Properties::new(),
            )?;
        }
        Ok(())
    }
}

/// What the quantity `from` gives as a share of `budget`; none when there is no such quantity, when it holds no number, or
/// when the two are one.
pub(crate) fn shares(
    batch: &dyn Writer,
    budget: &str,
    from: &str,
) -> Result<Option<Share>, GraphError> {
    if from == budget {
        return Ok(None);
    }
    let (Some(quantity), Some(budget)) = (
        batch.record(names::record::CONSTRAINT, from)?,
        batch.record(names::record::CONSTRAINT, budget)?,
    ) else {
        return Ok(None);
    };
    Ok(share_of(&quantity, text(&budget.properties, "unit")))
}

fn share_of(quantity: &Record, budget_unit: Option<&str>) -> Option<Share> {
    let limit = quantity.properties.get("limit").and_then(Value::as_f64)?;
    let unit = text(&quantity.properties, "unit");
    let told = match (unit, budget_unit) {
        (Some(from), Some(to)) if from != to => told_in(limit, from, to).map(|n| (n, Some(to))),
        _ => None,
    };
    let (number, unit) = told.unwrap_or((limit, unit));
    Some(Share {
        from: quantity.id.clone(),
        number,
        unit: unit.map(str::to_string),
    })
}

/// A number in another unit, worked out by `calc`; none when the units do not go together or it does not know one.
fn told_in(number: f64, from: &str, to: &str) -> Option<f64> {
    let value = with_unit(&format!("{number}"), Some(from));
    let share = Input {
        name: "share",
        value: &value,
        source: None,
        note: None,
    };
    let formula = Formula {
        text: "share",
        result: RESULT,
        unit: Some(to),
        inputs: &[share],
    };
    let worked = Calculation::from_formula(&formula).ok()?;
    let worked = worked.work_out(&Bounds::default()).ok()?;
    worked.results.first()?.as_f64()
}

/// Every share of a budget that is the number of this quantity, moved with it. One that said another number, though it
/// named the quantity, is left as somebody said it. When the quantity holds a number no more, neither does the share: the
/// budget then names the part as one that gives no value.
fn shares_follow(batch: &mut dyn Writer, was: &Record, now: &Record) -> Result<(), GraphError> {
    if now.record_type != names::record::CONSTRAINT {
        return Ok(());
    }
    let mut budgets = Vec::new();
    for l in batch.links_in(&now.id, Some(names::link::DEPENDS_ON))? {
        budgets.push(l?.from);
    }
    for id in budgets {
        let Some(budget) = batch.record(names::record::CONSTRAINT, &id)? else {
            continue;
        };
        let unit = text(&budget.properties, "unit");
        let Some(before) = share_of(was, unit) else {
            continue;
        };
        let links: Vec<Link> = batch
            .links_out(&id, Some(names::link::CONSTRAINS))?
            .collect::<Result<_, _>>()?;
        for l in links {
            if !before.is_held_by(&l.properties) {
                continue;
            }
            let mut properties = l.properties;
            match share_of(now, unit) {
                Some(share) => {
                    properties.insert("contribution".into(), Value::Float(share.number));
                    match share.unit {
                        Some(unit) => properties.insert("unit".into(), Value::String(unit)),
                        None => properties.remove("unit"),
                    };
                }
                None => {
                    properties.remove("contribution");
                }
            }
            let ById::One(part) = batch.record_by_id(&l.to)? else {
                continue;
            };
            batch.put_link(
                names::link::CONSTRAINS,
                names::record::CONSTRAINT,
                &id,
                &part.record_type,
                &l.to,
                properties,
            )?;
        }
    }
    Ok(())
}

fn type_of(batch: &dyn Writer, id: &str) -> Result<String, GraphError> {
    let quantity = batch.record(names::record::CONSTRAINT, id)?.is_some();
    Ok(if quantity {
        names::record::CONSTRAINT
    } else {
        names::record::ARTIFACT
    }
    .to_string())
}

/// What a batch's writes to quantities set off: each calculation that was worked out again, and each that rests on a
/// number that moved and could not be. `asked_for` are the calculations the call itself asked for, which its reply gives
/// already.
pub fn followed(batch: &dyn Writer, asked_for: &[&str]) -> Result<Vec<Followed>, GraphError> {
    let before = batch.before_writes();
    let mut looked_at: BTreeSet<String> = asked_for.iter().map(|id| (*id).to_string()).collect();
    let mut found = Vec::new();
    let named: Vec<(String, String)> = batch.records_named().to_vec();
    for (record_type, id) in &named {
        if record_type != names::record::ARTIFACT || !looked_at.insert(id.clone()) {
            continue;
        }
        let (Some(was), Some(now)) = (
            before.record(record_type, id)?,
            batch.record(record_type, id)?,
        ) else {
            continue;
        };
        let answers = (
            kept_text(&was).and_then(answer_of),
            kept_text(&now).and_then(answer_of),
        );
        if let (Some(was_answer), Some(now_answer)) = answers
            && moved(&was, &now)
        {
            found.push(Followed {
                calculation: id.clone(),
                result: now_answer.result,
                was: was_answer.value,
                now: Some(now_answer.value),
                rests_on_it: resting_ids(batch, id)?,
                not_worked_out: None,
            });
        }
    }
    for (record_type, id) in &named {
        let is_quantity = record_type == names::record::CONSTRAINT;
        if !is_quantity && record_type != names::record::ARTIFACT {
            continue;
        }
        for user in users_of(batch, id)? {
            if !looked_at.insert(user.clone()) {
                continue;
            }
            let Some(artifact) = batch.record(names::record::ARTIFACT, &user)? else {
                continue;
            };
            if let Again::Not(why) = again(batch, &artifact)?
                && let Some(answer) = kept_text(&artifact).and_then(answer_of)
            {
                found.push(Followed {
                    calculation: user.clone(),
                    result: answer.result,
                    was: answer.value,
                    now: None,
                    rests_on_it: resting_ids(batch, &user)?,
                    not_worked_out: Some(why),
                });
            }
        }
    }
    Ok(found)
}

fn resting_ids(batch: &dyn Writer, id: &str) -> Result<Vec<String>, GraphError> {
    Ok(resting_on(batch, id)?
        .into_iter()
        .map(|(_, id)| id)
        .collect())
}

#[cfg(test)]
mod tests;
