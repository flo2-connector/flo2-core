//! The question unit's tools: `ask_question` and `answer_question` (detailed design 6 and 11).
//!
//! The replies are reflow2's (`ask.rs`, `ask_question` and `answer_question`), with what they say of other tools
//! held to the ones served (interface 10, rule 7): `ask_question`'s `loop` names each tool only while it is served,
//! and so does the refusal of an answer that names no question; until `open_questions` is served it says only what
//! to pass. Where reflow2 says to draw `answers`, a link tool flo2-core runs only as a `draw_edges` item, the words
//! say so. Where a reply shows a question's answer and no agent was recorded for it, flo2-core's member `who_acted`
//! says "unknown agent" beside reflow2's fields (interface 10, section 11).

use crate::below::Below;
use graph::Reader as _;
use serde_json::{Map, Value, json};

use super::{decode, refused};
use crate::answer::Answer;
use crate::served::GivenOf;
use crate::writers::is_served;
use kinds::question::{AnswerQuestion, AskQuestion};

/// What `ask_question`'s `loop` says, a part for each tool, in reflow2's order: each part is said only while its tool
/// is served.
const LOOP_PARTS: [(&str, &str); 3] = [
    ("open_questions", "open_questions lists it"),
    ("loop_status", "loop_status counts it"),
    (
        "answer_question",
        "answer_question with `answered_by` closes it",
    ),
];

/// reflow2's `loop` sentence, with only the parts whose tool is served: once every one is, reflow2's words.
fn loop_sentence(served: impl Fn(&str) -> bool) -> String {
    let parts: Vec<&str> = LOOP_PARTS
        .iter()
        .filter(|(tool, _)| served(tool))
        .map(|(_, words)| *words)
        .collect();
    let joined = match parts.as_slice() {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    };
    format!("it waits like any question put to a person: {joined}")
}

/// The refusal of an answer that names no question: reflow2's words once `open_questions` is served.
fn no_question_named(open_questions_served: bool) -> String {
    if open_questions_served {
        "answer_question needs `gap_id` or `question_id` — open_questions returns both on every item; pass either."
            .into()
    } else {
        "answer_question needs `gap_id` or `question_id`; pass either.".into()
    }
}

/// `ask_question`.
pub(crate) fn ask_question<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AskQuestion = match decode("ask_question", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let (asked_of, about) = (args.asked_of.clone(), args.about.clone());
    let asked = match B::ask_question(batch, args) {
        Ok(asked) => asked,
        Err(r) => return refused(r),
    };
    let mut reply = Map::new();
    reply.insert("question_id".into(), json!(asked.id));
    reply.insert("asked_of".into(), json!(asked_of));
    reply.insert("about".into(), json!(about));
    reply.insert("origin".into(), json!("asker"));
    reply.insert("loop".into(), json!(loop_sentence(is_served)));
    for field in ["status", "batch", "batch_position", "answer", "answered_by"] {
        if let Some(v) = asked.record.properties.get(field) {
            reply.insert(field.into(), serde_json::to_value(v).unwrap_or(Value::Null));
        }
    }
    // A question asked again after it was answered keeps its answer: when no agent was recorded for it, that is
    // said beside reflow2's fields (interface 10, section 11).
    if let Err(e) = crate::who_acted::beside_record::<B>(&*batch, &asked.record, &mut reply) {
        return Answer::Failure(e.to_string());
    }
    Answer::data(Value::Object(reply))
}

/// `answer_question`.
pub(crate) fn answer_question<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let args: AnswerQuestion = match decode("answer_question", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let Some(named) = args.named().map(str::to_string) else {
        return Answer::Refusal(no_question_named(is_served("open_questions")));
    };
    let (answered_by, record) = (args.answered_by.clone(), args.record.clone());
    let answered = match B::answer_question(batch, &named, args) {
        Ok(answered) => answered,
        Err(r) => return refused(r),
    };
    let mut reply = Map::new();
    reply.insert("answered".into(), json!(true));
    reply.insert("question".into(), json!(answered.named));
    if !answered.also.is_empty() {
        reply.insert("answers_also_drawn_from".into(), json!(answered.also));
    }
    match answered_by {
        Some(who) => {
            reply.insert("answered_by".into(), json!(who));
        }
        None => {
            reply.insert(
                "answered_by_note".into(),
                json!(
                    "this answer carries nobody's name: no `answered_by` was passed, so the record says nobody said \
                     who answered, rather than crediting the chat user. Pass `answered_by` (a Contributor) when you \
                     know whose answer it is."
                ),
            );
        }
    }
    // The answer as stored: when no agent was recorded for it, that is said beside reflow2's fields (interface 10,
    // section 11).
    match batch.record(schema::names::record::QUESTION, &answered.question_id) {
        Ok(Some(stored)) => {
            if let Err(e) = crate::who_acted::beside_record::<B>(&*batch, &stored, &mut reply) {
                return Answer::Failure(e.to_string());
            }
        }
        Ok(None) => {}
        Err(e) => return Answer::Failure(e.to_string()),
    }
    match record {
        Some(id) => {
            reply.insert("answers_drawn_from".into(), json!(id));
        }
        None => {
            reply.insert(
                "record_note".into(),
                json!(
                    "no `record` was named, so this answer reached the design as text only. When it becomes a \
                     Decision, Requirement or Capability, pass that id as `record` here (or draw `answers` from it \
                     with draw_edges) so a later session can tell it was written in."
                ),
            );
        }
    }
    Answer::data(Value::Object(reply))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loop_names_only_served_tools_and_is_reflow2s_once_all_are() {
        assert_eq!(
            loop_sentence(|_| true),
            "it waits like any question put to a person: open_questions lists it, loop_status counts it, and \
             answer_question with `answered_by` closes it"
        );
        assert_eq!(
            loop_sentence(|tool| tool == "answer_question"),
            "it waits like any question put to a person: answer_question with `answered_by` closes it"
        );
        assert_eq!(
            loop_sentence(|tool| tool != "loop_status"),
            "it waits like any question put to a person: open_questions lists it, and answer_question with \
             `answered_by` closes it"
        );
    }
}
