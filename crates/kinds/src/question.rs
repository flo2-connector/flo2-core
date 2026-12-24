//! The question unit (detailed design 6, section 2): the work of `ask_question`, a question of the asker's own put to
//! a named person, and of `answer_question`, which records what was said in reply, who said it and what record it
//! became.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/detect.rs` (`OwnQuestion`, `own_question_id`, `Answering`,
//! `asked_question_id`, `ask_own_question`, `answer_question_by`, `next_batch_position`, `known_question_ids`,
//! `resolve_question_id`) and `crates/reflow2-mcp/src/tools/ask.rs` (`ask_question`, `answer_question`). reflow2's
//! order of checks is kept, and every one is made before anything is written (detailed design 6, section 3).
//!
//! A question's wording never changes once asked: asked again under its id, a question in other words is refused.
//! Asked again in the same words, it is put again: whom it is put to and its batch may change, and an answer already
//! given is kept. An answer replaces what the question held of an earlier one: an answer that names nobody clears
//! the earlier answerer, since a later answer is not their word.
//!
//! The refusal of a call that names neither `gap_id` nor `question_id` is the handler's in `tools`, since its words
//! name `open_questions` only while that tool is served (interface 10, rule 7).

use graph::{Expect, Properties, Record, Value, Writer};
use schema::names;
use serde::Deserialize;

use crate::Refused;
use crate::common::owners_word::require_contributor;
use crate::common::resolve::{Unresolved, first_type_holding, resolve};
use crate::typed_links::acting::draw_acts_for;
use crate::typed_links::link_tools::{Answers, answers};

/// The note on each `ASKS_ABOUT` link a question of the asker's own draws.
const ABOUT_NOTE: &str = "what the asker's own question is about";

/// What an answer replaces of an earlier one; every other property of the question is kept.
const ANSWER_FIELDS: [&str; 5] = [
    "status",
    "answer",
    "answered_by",
    "answered_at",
    "answered_via",
];

/// `ask_question`'s arguments (reflow2's `AskQuestionReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskQuestion {
    #[serde(default)]
    pub id: Option<String>,
    pub question: String,
    pub asked_of: String,
    pub about: Vec<String>,
    #[serde(default)]
    pub context_setter: Option<String>,
    #[serde(default)]
    pub batch: Option<String>,
    #[serde(default)]
    pub asked_at: Option<String>,
}

/// `answer_question`'s arguments (reflow2's `AnswerQuestionReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerQuestion {
    #[serde(default)]
    pub gap_id: Option<String>,
    #[serde(default)]
    pub question_id: Option<String>,
    pub answer: String,
    #[serde(default)]
    pub answered_by: Option<String>,
    #[serde(default)]
    pub answered_at: Option<String>,
    #[serde(default)]
    pub record: Option<String>,
    #[serde(default)]
    pub record_type: Option<String>,
    #[serde(default)]
    pub also_records: Option<Vec<String>>,
    #[serde(default)]
    pub note: Option<String>,
}

impl AnswerQuestion {
    /// The id the call names the question by: `question_id` when given, else `gap_id`.
    pub fn named(&self) -> Option<&str> {
        self.question_id.as_deref().or(self.gap_id.as_deref())
    }
}

/// What `ask_question` wrote: the question's id and the question as stored.
#[derive(Debug, Clone, PartialEq)]
pub struct Asked {
    pub id: String,
    pub record: Record,
}

/// What `answer_question` wrote.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered {
    /// The id the call named the question by, as given.
    pub named: String,
    /// The question's own id, which `named` names (the question's, or the finding's it was asked about).
    pub question_id: String,
    /// The other records the answer became, each now drawn as answering it, in the order given.
    pub also: Vec<String>,
}

fn invalid(property: &str, message: String) -> Refused {
    Refused::Refusal(format!(
        "Validation error on {}.{property}: {message}",
        names::record::QUESTION
    ))
}

fn resolved(
    batch: &dyn Writer,
    given: Option<&str>,
    id: &str,
    field: &str,
) -> Result<String, Refused> {
    resolve(batch, given, id, field).map_err(|u| match u {
        Unresolved::Refusal(words) => Refused::Refusal(words),
        Unresolved::Failure(words) => Refused::Failure(words),
    })
}

fn contributor(batch: &dyn Writer, id: &str, tool: &str, verb: &str) -> Result<(), Refused> {
    require_contributor(batch, id, tool, verb)?.map_err(Refused::Refusal)
}

/// The id of a question the asker put of its own: `question:asked-`, a slug of its first eight words, and a short
/// hash of the whole wording, so two questions that begin alike get two ids (reflow2's `own_question_id`).
pub(crate) fn own_question_id(question: &str) -> String {
    let slug: String = question
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|w| !w.is_empty())
        .take(8)
        .collect::<Vec<_>>()
        .join("-");
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in question.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("question:asked-{slug}-{:06x}", h & 0xff_ffff)
}

/// The id of the question that records a gap was put to someone, derived from the gap's id (reflow2's
/// `asked_question_id`).
pub(crate) fn asked_question_id(gap_id: &str) -> String {
    format!("question:{}", gap_id.strip_prefix("gap:").unwrap_or(gap_id))
}

/// The question a caller means, by either identifier: the id derived from a gap's first, then the id as given
/// (reflow2's `resolve_question_id`).
pub(crate) fn question_named(batch: &dyn Writer, id: &str) -> Result<Option<String>, Refused> {
    let derived = asked_question_id(id);
    if batch.record(names::record::QUESTION, &derived)?.is_some() {
        return Ok(Some(derived));
    }
    if batch.record(names::record::QUESTION, id)?.is_some() {
        return Ok(Some(id.to_string()));
    }
    Ok(None)
}

/// Every question's id, in id order (reflow2's `known_question_ids`).
pub(crate) fn known_question_ids(batch: &dyn Writer) -> Result<Vec<String>, Refused> {
    let mut ids = Vec::new();
    for record in batch.records_of_type(names::record::QUESTION)? {
        ids.push(record?.id);
    }
    Ok(ids)
}

/// The refusal of a question nobody recorded, naming the ones that are (reflow2's `answer_question`).
fn no_such_question(batch: &dyn Writer, id: &str) -> Result<Refused, Refused> {
    let known = known_question_ids(batch)?;
    Ok(Refused::Refusal(if known.is_empty() {
        format!("no recorded question for {id}; this design has no questions at all")
    } else {
        format!(
            "no recorded question for {id}; known question id(s): {}",
            known.join(", ")
        )
    }))
}

/// The next free number in `batch`: one past the highest any question in it carries (reflow2's
/// `next_batch_position`), read by `batch`, an indexed property.
fn next_batch_position(batch: &dyn Writer, name: &str) -> Result<i64, Refused> {
    let mut highest = 0;
    for record in batch.records_by_property(
        names::record::QUESTION,
        "batch",
        &Value::String(name.to_string()),
    )? {
        if let Some(p) = record?
            .properties
            .get("batch_position")
            .and_then(Value::as_i64)
        {
            highest = highest.max(p);
        }
    }
    Ok(highest + 1)
}

/// A property of the stored question, when it holds one that is not null.
fn kept(prior: Option<&Record>, field: &str) -> Option<Value> {
    prior
        .and_then(|r| r.properties.get(field))
        .filter(|v| !matches!(v, Value::Null))
        .cloned()
}

/// Put a question of the asker's own to a named person, about the records it concerns (reflow2's
/// `ask_own_question`).
pub fn ask(batch: &mut dyn Writer, args: AskQuestion) -> Result<Asked, Refused> {
    let question = args.question.trim();
    if question.is_empty() {
        return Err(invalid(
            "question",
            "the question is empty: say what you are asking, in the words the person will read"
                .into(),
        ));
    }
    contributor(batch, &args.asked_of, "ask_question", "put the question to")?;
    if args.about.is_empty() {
        return Err(invalid(
            "about",
            "a question of your own is ABOUT something in the design: name at least one node it concerns, so the \
             person can open what it asks about and the question is found from that node"
                .into(),
        ));
    }
    let mut about: Vec<(String, String)> = Vec::new();
    for id in &args.about {
        match first_type_holding(&*batch, id)? {
            Some(record_type) => about.push((record_type, id.clone())),
            None => {
                return Err(invalid(
                    "about",
                    format!(
                        "'{id}' names no node in this design, so the question cannot be linked to it. Check the id \
                         (search_design finds a node by what it says). Nothing was recorded."
                    ),
                ));
            }
        }
    }
    let id = match args.id.as_deref().map(str::trim) {
        Some(id) if !id.is_empty() => id.to_string(),
        _ => own_question_id(question),
    };
    let prior = batch.record(names::record::QUESTION, &id)?;
    if let Some(stored) = &prior {
        if stored
            .properties
            .get("gap_id")
            .and_then(Value::as_str)
            .is_some()
        {
            return Err(invalid(
                "id",
                format!(
                    "'{id}' is a question a gap raised; give your own question an id of its own"
                ),
            ));
        }
        let said = stored
            .properties
            .get("question")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if said != question {
            // reflow2 adds "(withdraw_question)", a tool flo2-core does not keep (interface 10, rule 7).
            return Err(invalid(
                "question",
                format!(
                    "'{id}' was put in other words (\"{said}\"), and a question's wording never changes once asked \
                     — its answer was given to those words. Ask the new question under an id of its own, and \
                     withdraw the old one if events overtook it."
                ),
            ));
        }
    }

    let prior = prior.as_ref();
    let mut set = Properties::new();
    set.insert("question".into(), Value::String(question.to_string()));
    set.insert("asked_of".into(), Value::String(args.asked_of.clone()));
    set.insert("rephrase_degraded".into(), Value::Bool(false));
    if let Some(c) = &args.context_setter {
        set.insert("context_setter".into(), Value::String(c.clone()));
    }
    if let Some(at) = args
        .asked_at
        .clone()
        .map(Value::String)
        .or_else(|| kept(prior, "asked_at"))
    {
        set.insert("asked_at".into(), at);
    }
    if kept(prior, "status").as_ref().and_then(Value::as_str) == Some("answered") {
        set.insert("status".into(), Value::String("answered".into()));
        for field in ["answer", "answered_by", "answered_at", "answered_via"] {
            if let Some(v) = kept(prior, field) {
                set.insert(field.into(), v);
            }
        }
    } else {
        set.insert("status".into(), Value::String("asked".into()));
    }
    let old_batch = kept(prior, "batch").and_then(|v| v.as_str().map(str::to_string));
    if let Some(name) = args.batch.clone().or_else(|| old_batch.clone()) {
        let position = match (
            kept(prior, "batch_position").and_then(|v| v.as_i64()),
            &old_batch,
        ) {
            (Some(p), Some(old)) if *old == name => p,
            _ => next_batch_position(batch, &name)?,
        };
        set.insert("batch".into(), Value::String(name));
        set.insert("batch_position".into(), Value::Int(position));
    }
    batch.put_record(names::record::QUESTION, &id, set, Expect::Either)?;
    for (record_type, about_id) in &about {
        batch.put_link(
            names::link::ASKS_ABOUT,
            names::record::QUESTION,
            &id,
            record_type,
            about_id,
            Properties::from_iter([("note".to_string(), Value::String(ABOUT_NOTE.into()))]),
        )?;
    }
    let record = batch.record(names::record::QUESTION, &id)?.ok_or_else(|| {
        Refused::Failure(format!("the Question '{id}' was written and is not there"))
    })?;
    Ok(Asked { id, record })
}

/// The note on each `ASKS_ABOUT` link to evidence the asker attached to a question put for a finding.
const EVIDENCE_NOTE: &str = "evidence the asker attached";

/// A finding put to someone as a question, in the words they read (reflow2's `AskedQuestion` with the finding's id,
/// affected records and wording).
#[derive(Debug, Clone, Default)]
pub struct PutForFinding {
    /// The finding's id.
    pub gap_id: String,
    /// The records it is about.
    pub affected_ids: Vec<String>,
    /// The question, as phrased.
    pub question: String,
    /// The prompt it was phrased from, when one is named.
    pub prompt_id: Option<String>,
    /// One or two sentences placing the person back in the design.
    pub context_setter: Option<String>,
    /// When it was put.
    pub asked_at: Option<String>,
    /// Whether the phrasing fell back to the finding's own words.
    pub rephrase_degraded: bool,
    /// The contributor it was put to, when named.
    pub asked_of: Option<String>,
    /// The batch it travels in, when named.
    pub batch: Option<String>,
    /// The records the asker attached as evidence.
    pub evidence: Vec<String>,
}

/// Record that a finding was put to someone, and in what words (reflow2's `record_asked_question`): the question at
/// the id made from the finding's, linked to its evidence and to the records the finding is about. Asked again, the
/// wording is replaced and an answer already given is kept. Everything named is checked before anything is written.
/// Answers the question's id.
pub fn record_put_for_finding(
    batch: &mut dyn Writer,
    put: &PutForFinding,
) -> Result<String, Refused> {
    let id = asked_question_id(&put.gap_id);
    if let Some(who) = put.asked_of.as_deref() {
        contributor(batch, who, "asked_of", "put the question to")?;
    }
    let mut evidence: Vec<(String, String)> = Vec::new();
    for e in &put.evidence {
        match first_type_holding(&*batch, e)? {
            Some(record_type) => evidence.push((record_type, e.clone())),
            None => {
                return Err(invalid(
                    "evidence",
                    format!(
                        "'{e}' names no node in this design, so it cannot travel with the question as evidence: a \
                         link the addressee cannot open is not evidence. Check the id, or record the finding or file \
                         first (record_finding, add_artifact). Nothing was recorded."
                    ),
                ));
            }
        }
    }
    let prior = batch.record(names::record::QUESTION, &id)?;
    let prior = prior.as_ref();
    let mut set = Properties::new();
    set.insert("question".into(), Value::String(put.question.clone()));
    set.insert("gap_id".into(), Value::String(put.gap_id.clone()));
    set.insert(
        "rephrase_degraded".into(),
        Value::Bool(put.rephrase_degraded),
    );
    for (field, value) in [
        ("prompt_id", &put.prompt_id),
        ("context_setter", &put.context_setter),
        ("asked_at", &put.asked_at),
    ] {
        if let Some(v) = value {
            set.insert(field.into(), Value::String(v.clone()));
        }
    }
    if kept(prior, "status").as_ref().and_then(Value::as_str) == Some("answered") {
        set.insert("status".into(), Value::String("answered".into()));
        let answer = kept(prior, "answer")
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        set.insert("answer".into(), Value::String(answer));
        for field in ["answered_by", "answered_at", "answered_via"] {
            if let Some(v) = kept(prior, field) {
                set.insert(field.into(), v);
            }
        }
    } else {
        set.insert("status".into(), Value::String("asked".into()));
    }
    if let Some(who) = put
        .asked_of
        .clone()
        .map(Value::String)
        .or_else(|| kept(prior, "asked_of"))
    {
        set.insert("asked_of".into(), who);
    }
    let old_batch = kept(prior, "batch").and_then(|v| v.as_str().map(str::to_string));
    if let Some(name) = put.batch.clone().or_else(|| old_batch.clone()) {
        let position = match (
            kept(prior, "batch_position").and_then(|v| v.as_i64()),
            &old_batch,
        ) {
            (Some(p), Some(old)) if *old == name => p,
            _ => next_batch_position(batch, &name)?,
        };
        set.insert("batch".into(), Value::String(name));
        set.insert("batch_position".into(), Value::Int(position));
    }
    batch.put_record(names::record::QUESTION, &id, set, Expect::Either)?;
    for (record_type, e) in &evidence {
        batch.put_link(
            names::link::ASKS_ABOUT,
            names::record::QUESTION,
            &id,
            record_type,
            e,
            Properties::from_iter([("note".to_string(), Value::String(EVIDENCE_NOTE.into()))]),
        )?;
    }
    for target in &put.affected_ids {
        // The finding outlived the record: there is nothing to attach to.
        let Some(record_type) = first_type_holding(&*batch, target)? else {
            continue;
        };
        batch.put_link(
            names::link::ASKS_ABOUT,
            names::record::QUESTION,
            &id,
            &record_type,
            target,
            Properties::new(),
        )?;
    }
    Ok(id)
}

/// Record what someone said in reply to a question, who said it and what record it became, closing it (reflow2's
/// `answer_question` over `answer_question_by`). `named` is the id the call names the question by.
pub fn answer(
    batch: &mut dyn Writer,
    named: &str,
    args: AnswerQuestion,
) -> Result<Answered, Refused> {
    // Every record the answer became is typed before anything is written, so a missing one refuses the whole call.
    let record = match args.record.as_deref() {
        Some(id) => Some((
            resolved(batch, args.record_type.as_deref(), id, "record_type")?,
            id.to_string(),
        )),
        None => None,
    };
    let mut also: Vec<(String, String)> = Vec::new();
    for id in args.also_records.iter().flatten() {
        also.push((resolved(batch, None, id, "also_records")?, id.clone()));
    }
    let Some(question_id) = question_named(batch, named)? else {
        return Err(no_such_question(batch, named)?);
    };
    if let Some(who) = args.answered_by.as_deref() {
        contributor(batch, who, "answered_by", "record as the answerer")?;
    }
    if let Some((record_type, record_id)) = &record
        && batch.record(record_type, record_id)?.is_none()
    {
        return Err(invalid(
            "record",
            format!(
                "no {record_type} '{record_id}' in this design, so the answer was NOT recorded: the record it became \
                 has to exist before it can say it answered the question. Create it first, or omit `record` and \
                 draw `answers` later with draw_edges."
            ),
        ));
    }
    let Some(stored) = batch.record(names::record::QUESTION, &question_id)? else {
        return Err(no_such_question(batch, named)?);
    };
    // The agent the answer went through, beside the answerer, never in their place, and never for an agent answering
    // in its own name.
    let via = batch
        .writer_facts()
        .acting_agent
        .clone()
        .filter(|agent| args.answered_by.as_deref() != Some(agent.as_str()));
    let mut set = Properties::new();
    set.insert("status".into(), Value::String("answered".into()));
    set.insert("answer".into(), Value::String(args.answer.clone()));
    let text = [
        ("answered_by", args.answered_by.clone()),
        ("answered_at", args.answered_at.clone()),
        ("answered_via", via.clone()),
    ];
    for (field, value) in text {
        if let Some(v) = value {
            set.insert(field.into(), Value::String(v));
        }
    }
    for (field, value) in &stored.properties {
        if !ANSWER_FIELDS.contains(&field.as_str()) {
            set.insert(field.clone(), value.clone());
        }
    }
    batch.put_record(names::record::QUESTION, &question_id, set, Expect::Existing)?;
    let mut drawn_from: Vec<(String, String)> = record.into_iter().collect();
    drawn_from.extend(also.iter().cloned());
    for (from_type, from_id) in drawn_from {
        answers(
            batch,
            Answers {
                from_type: Some(from_type),
                from_id,
                question_id: question_id.clone(),
                note: args.note.clone(),
            },
        )?;
    }
    if let (Some(agent), Some(who)) = (via.as_deref(), args.answered_by.as_deref()) {
        draw_acts_for(batch, agent, who)?;
    }
    Ok(Answered {
        named: named.to_string(),
        question_id,
        also: also.into_iter().map(|(_, id)| id).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::Reader as _;
    use graph::stand_in::StandInDesign;

    fn a_capability(d: &StandInDesign) {
        put(
            d,
            "Capability",
            "cap:a",
            &[
                ("name", "Store each reading"),
                ("description", "Each reading is written to the store."),
            ],
        );
    }

    fn asking(id: Option<&str>, question: &str, batch_name: Option<&str>) -> AskQuestion {
        AskQuestion {
            id: id.map(str::to_string),
            question: question.into(),
            asked_of: "who:owner".into(),
            about: vec!["cap:a".into()],
            batch: batch_name.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn an_own_question_takes_reflow2s_id() {
        assert_eq!(
            own_question_id("Which foundations do you take as given?"),
            "question:asked-which-foundations-do-you-take-as-given-f0b59f"
        );
        assert_eq!(
            own_question_id(
                "Which of the many foundations that the readings rest on, one by one and in order, do you take as \
                 given without proof?"
            ),
            "question:asked-which-of-the-many-foundations-that-the-readings-f4b171"
        );
        assert_eq!(asked_question_id("gap:abc"), "question:abc");
        assert_eq!(asked_question_id("abc"), "question:abc");
    }

    #[test]
    fn questions_in_one_batch_are_numbered_and_a_question_asked_again_keeps_its_number() {
        let (d, _) = design();
        a_capability(&d);
        let mut b = batch(&d);
        let first = ask(&mut b, asking(Some("question:a"), "A?", Some("round-1"))).unwrap();
        let second = ask(&mut b, asking(Some("question:b"), "B?", Some("round-1"))).unwrap();
        let again = ask(&mut b, asking(Some("question:a"), "A?", None)).unwrap();
        let position = |a: &Asked| a.record.properties["batch_position"].clone();
        assert_eq!(position(&first), Value::Int(1));
        assert_eq!(position(&second), Value::Int(2));
        assert_eq!(position(&again), Value::Int(1));
        let words = refusal(ask(&mut b, asking(Some("question:a"), "A, again?", None)));
        assert!(words.contains("was put in other words (\"A?\")"), "{words}");
        assert!(!words.contains("withdraw_question"), "{words}");
    }

    #[test]
    fn an_answer_naming_nobody_clears_the_earlier_answerer_and_asking_again_keeps_the_answer() {
        let (d, _) = design();
        a_capability(&d);
        let mut b = batch(&d);
        ask(&mut b, asking(Some("question:a"), "A?", None)).unwrap();
        let by_owner = AnswerQuestion {
            question_id: Some("question:a".into()),
            answer: "Yes.".into(),
            answered_by: Some("who:owner".into()),
            answered_at: Some("2026-12-11".into()),
            ..Default::default()
        };
        answer(&mut b, "question:a", by_owner).unwrap();
        let unsigned = AnswerQuestion {
            question_id: Some("question:a".into()),
            answer: "No.".into(),
            ..Default::default()
        };
        answer(&mut b, "question:a", unsigned).unwrap();
        let stored = b
            .record(names::record::QUESTION, "question:a")
            .unwrap()
            .unwrap();
        assert_eq!(stored.properties["answer"], Value::String("No.".into()));
        assert!(!stored.properties.contains_key("answered_by"));
        assert!(!stored.properties.contains_key("answered_at"));
        let again = ask(&mut b, asking(Some("question:a"), "A?", None)).unwrap();
        assert_eq!(
            again.record.properties["status"],
            Value::String("answered".into())
        );
        assert_eq!(
            again.record.properties["answer"],
            Value::String("No.".into())
        );
    }

    #[test]
    fn a_question_nobody_asked_is_refused_naming_the_ones_that_were() {
        let (d, _) = design();
        a_capability(&d);
        let mut b = batch(&d);
        let none = refusal(answer(
            &mut b,
            "question:none",
            AnswerQuestion {
                answer: "x".into(),
                ..Default::default()
            },
        ));
        assert_eq!(
            none,
            "no recorded question for question:none; this design has no questions at all"
        );
        ask(&mut b, asking(Some("question:a"), "A?", None)).unwrap();
        let some = refusal(answer(
            &mut b,
            "gap:none",
            AnswerQuestion {
                answer: "x".into(),
                ..Default::default()
            },
        ));
        assert_eq!(
            some,
            "no recorded question for gap:none; known question id(s): question:a"
        );
    }
}
