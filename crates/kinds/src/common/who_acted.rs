//! Who acted, said where a reply shows who wrote something (build 7 of 8, step 7; the template item the owner chose on
//! 2026-12-17, "who acted is always said"; interface 10, section 11, "Beside a writer shown: the member
//! `who_acted`").
//!
//! reflow2 0.105.0 records the agent a write went through beside the person it was for in two places: each role of an
//! author link (`authored_via`, `reviewed_via`, `approved_via`), and a question's answer (`answered_via`). With no
//! agent named, nothing is recorded there, and a reply that shows the person shows a blank where the agent would be,
//! which can be read as the person having acted alone. Here a reply that shows such a writer says "unknown agent" in
//! one member flo2-core adds beside reflow2's fields, `who_acted`: an object whose keys are the names of reflow2's
//! fields left empty and whose values are "unknown agent". reflow2's own fields keep reflow2's words and values, and
//! nothing stored changes: the member is read from what is stored, each time a reply shows it.
//!
//! The member is absent where an agent was named, and where the writer is itself an agent (a Contributor of kind
//! `automated_agent`): reflow2 records no agent beside an agent acting in its own name, and the agent who acted is
//! then the writer shown. It is absent, too, on a record or link that shows no writer.

use std::collections::BTreeMap;

use graph::{GraphError, Link, Reader, Record};
use schema::{Properties, Value, names};

use crate::common::owners_word::{authored_roles, role_via, role_via_key};

/// The member's name, beside reflow2's fields.
pub const MEMBER: &str = "who_acted";

/// What the member says of each field of reflow2's left empty.
pub const UNKNOWN_AGENT: &str = "unknown agent";

/// The member: each of reflow2's agent fields left empty, by its name, with [`UNKNOWN_AGENT`].
pub type WhoActed = BTreeMap<&'static str, &'static str>;

/// The kind a Contributor that is an agent is recorded with.
const AGENT_KIND: &str = "automated_agent";

/// Whether `record` is a Contributor of kind `automated_agent`.
pub fn is_an_agent_record(record: &Record) -> bool {
    record.record_type == names::record::CONTRIBUTOR
        && record.properties.get("kind").and_then(Value::as_str) == Some(AGENT_KIND)
}

/// Whether the Contributor `id` is an agent. A contributor the design does not hold is not one.
pub fn is_an_agent<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<bool, GraphError> {
    Ok(reader
        .record(names::record::CONTRIBUTOR, id)?
        .is_some_and(|c| is_an_agent_record(&c)))
}

/// What the member says of an author link with `props`: each of its roles whose list of agents is empty, by the name
/// of that list, unless the contributor the link names is itself an agent. `None` when there is nothing to say.
pub fn of_author_link(props: &Properties, contributor_is_an_agent: bool) -> Option<WhoActed> {
    if contributor_is_an_agent {
        return None;
    }
    let said: WhoActed = authored_roles(props)
        .iter()
        .filter(|role| role_via(props, role).is_empty())
        .map(|role| (role_via_key(role), UNKNOWN_AGENT))
        .collect();
    (!said.is_empty()).then_some(said)
}

/// What the member says of a question's answer: `answered_via` when the question shows an answer (it is answered, or
/// holds an answer or an answerer) and no agent is recorded for it, unless the answerer is itself an agent. `None`
/// when there is nothing to say.
pub fn of_answer(
    status: Option<&str>,
    answer: Option<&str>,
    answered_by: Option<&str>,
    answered_via: Option<&str>,
    answerer_is_an_agent: bool,
) -> Option<WhoActed> {
    let given = |v: Option<&str>| v.is_some_and(|s| !s.is_empty());
    let shown = status == Some("answered") || given(answer) || given(answered_by);
    if !shown || given(answered_via) || answerer_is_an_agent {
        return None;
    }
    Some(WhoActed::from([("answered_via", UNKNOWN_AGENT)]))
}

/// What the member says of `link`, read with `reader`: of an author link, [`of_author_link`]; of any other, nothing.
pub fn on_link<R: Reader + ?Sized>(
    reader: &R,
    link: &Link,
) -> Result<Option<WhoActed>, GraphError> {
    if link.link_type != names::link::AUTHORED_BY {
        return Ok(None);
    }
    Ok(of_author_link(
        &link.properties,
        is_an_agent(reader, &link.to)?,
    ))
}

/// What the member says of `record`, read with `reader`: of a question, [`of_answer`]; of any other, nothing.
pub fn on_record<R: Reader + ?Sized>(
    reader: &R,
    record: &Record,
) -> Result<Option<WhoActed>, GraphError> {
    if record.record_type != names::record::QUESTION {
        return Ok(None);
    }
    let text = |key: &str| record.properties.get(key).and_then(Value::as_str);
    let answerer_is_an_agent = match text("answered_by").filter(|s| !s.is_empty()) {
        Some(id) => is_an_agent(reader, id)?,
        None => false,
    };
    Ok(of_answer(
        text("status"),
        text("answer"),
        text("answered_by"),
        text("answered_via"),
        answerer_is_an_agent,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &[&str]) -> Value {
        Value::List(
            items
                .iter()
                .map(|s| Value::String((*s).to_string()))
                .collect(),
        )
    }

    fn props(pairs: &[(&str, Value)]) -> Properties {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect()
    }

    #[test]
    fn an_author_link_with_no_agent_says_unknown_agent_for_each_role_left_empty() {
        // One role, no agent.
        let author = props(&[("roles", list(&["author"]))]);
        assert_eq!(
            of_author_link(&author, false),
            Some(WhoActed::from([("authored_via", UNKNOWN_AGENT)]))
        );
        // Two roles, the author's agent named and the approver's not.
        let both = props(&[
            ("roles", list(&["author", "approver"])),
            ("authored_via", list(&["who:bot"])),
        ]);
        assert_eq!(
            of_author_link(&both, false),
            Some(WhoActed::from([("approved_via", UNKNOWN_AGENT)]))
        );
        // A link written before roles were a set reads as its one role.
        let legacy = props(&[("role", Value::String("reviewer".into()))]);
        assert_eq!(
            of_author_link(&legacy, false),
            Some(WhoActed::from([("reviewed_via", UNKNOWN_AGENT)]))
        );
    }

    #[test]
    fn nothing_is_said_where_every_agent_is_named_or_the_writer_is_an_agent() {
        let named = props(&[
            ("roles", list(&["author", "approver"])),
            ("authored_via", list(&["who:bot"])),
            ("approved_via", list(&["who:bot"])),
        ]);
        assert_eq!(of_author_link(&named, false), None);
        let empty = props(&[("roles", list(&["author"]))]);
        assert_eq!(of_author_link(&empty, true), None);
    }

    #[test]
    fn an_answer_with_no_agent_says_unknown_agent_and_a_question_not_answered_says_nothing() {
        let unknown = Some(WhoActed::from([("answered_via", UNKNOWN_AGENT)]));
        assert_eq!(
            of_answer(Some("answered"), Some("Yes."), Some("who:ann"), None, false),
            unknown
        );
        // An answer that names nobody still went through some agent, which nobody named.
        assert_eq!(
            of_answer(Some("answered"), Some("Yes."), None, None, false),
            unknown
        );
        assert_eq!(
            of_answer(
                Some("answered"),
                Some("Yes."),
                Some("who:ann"),
                Some(""),
                false
            ),
            unknown
        );
        assert_eq!(
            of_answer(
                Some("answered"),
                Some("Yes."),
                Some("who:ann"),
                Some("who:bot"),
                false
            ),
            None
        );
        assert_eq!(
            of_answer(Some("answered"), Some("Yes."), Some("who:bot"), None, true),
            None
        );
        assert_eq!(of_answer(Some("asked"), None, None, None, false), None);
        assert_eq!(of_answer(None, None, None, None, false), None);
    }
}
