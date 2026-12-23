//! The writer's credit and the writer's check (detailed design 6, section 2, `common/credit.rs`; interface 4,
//! section 4; detailed design 12, "Checking and crediting the writer").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/attribution.rs` (`NOT_CREDITED`, `require_writes_for`,
//! `credit_writes`), `crates/reflow2-core/src/acting.rs` (`require_acting_agent`) and
//! `crates/reflow2-mcp/src/service.rs` (`writes_for_refusal`, `acting_agent_refusal`, `writes_for_precheck`,
//! `acting_agent_precheck`).
//!
//! One change, decided on 2026-12-05 (interface 4, rule 10): reflow2 drew the credit when the call let go of the
//! design and only printed a failure, so a record could stand without its author link; here `callpath` asks for it
//! inside the batch, before the commit, and a failure fails the batch.

use graph::{GraphError, Reader, Writer, WriterFacts};
use schema::names;

use crate::common::owners_word::{authored_by, require_contributor};

/// The record types a write is never credited on (reflow2's `NOT_CREDITED`): a snapshot is the machine's, and a
/// contributor is the person.
pub(crate) const NOT_CREDITED: [&str; 2] = [names::record::SNAPSHOT, names::record::CONTRIBUTOR];

/// reflow2's words when the person a write is for cannot be recorded (`writes_for_refusal`).
///
/// reflow2 also says the person may be named by the session's `writes_for`, a tool flo2-core does not keep: here
/// only the request's `_meta` key names them, so that part is left out (interface 10, rule 7; the owner's word of
/// 2026-12-09). The same holds for the acting agent below.
fn writes_for_refusal(who: &str, why: &str) -> String {
    format!(
        "This call writes for '{who}', and nothing was written: {why} (Named by the request's `_meta` key \
         `reflow2/writes_for`. The name is only ever used to credit writes — it never signs an approval.)"
    )
}

/// reflow2's words when the acting agent cannot be recorded (`acting_agent_refusal`).
fn acting_agent_refusal(agent: &str, why: &str) -> String {
    format!(
        "this call names '{agent}' as the agent it writes through, and that cannot be recorded: {why} Nothing was \
         written. The agent is named by the request's `_meta` key `reflow2/acting_agent`; it is attribution only \
         and never signs anything."
    )
}

/// The writer's check, before a write's batch is opened (reflow2's `writes_for_precheck` and
/// `acting_agent_precheck`): the person the write is for must be a contributor, and the acting agent a contributor
/// of the kind `automated_agent`. `Ok(Err(words))` is reflow2's refusal, which the call answers as a reply marked as
/// an error, with nothing written; a write for nobody named is checked for nothing.
pub fn check_writer<R: Reader + ?Sized>(
    reader: &R,
    facts: &WriterFacts,
) -> Result<Result<(), String>, GraphError> {
    if let Some(who) = facts.writes_for.as_deref()
        && let Err(why) = require_contributor(reader, who, "writes_for", "write for")?
    {
        return Ok(Err(writes_for_refusal(who, &why)));
    }
    if let Some(agent) = facts.acting_agent.as_deref() {
        if let Err(why) =
            require_contributor(reader, agent, "acting_agent", "name as the acting agent")?
        {
            return Ok(Err(acting_agent_refusal(agent, &why)));
        }
        let kind = reader
            .record(names::record::CONTRIBUTOR, agent)?
            .and_then(|c| {
                c.properties
                    .get("kind")
                    .and_then(|v| v.as_str().map(str::to_string))
            })
            .unwrap_or_else(|| "person".to_string());
        if kind != "automated_agent" {
            let why = format!(
                "Validation error on Contributor.acting_agent: '{agent}' is a Contributor of kind `{kind}`, and \
                 the acting agent must be one of kind `automated_agent`: it is recorded as the agent that CARRIED \
                 a person's word, which is not a thing to say about a person. Name the agent's own Contributor \
                 (recorded first, with kind `automated_agent`), or name nobody."
            );
            return Ok(Err(acting_agent_refusal(agent, &why)));
        }
    }
    Ok(Ok(()))
}

/// The writer's credit, asked by `callpath` once per batch before the commit (reflow2's `credit_writes`): an
/// author link from each record the batch named to the person the write is for, except snapshots and
/// contributors, each record once, and none for a record the batch named and then deleted. A batch for nobody
/// named, or one that only drew links, credits nothing. A refusal here is a failure of the batch (interface 13,
/// rule 4), and its words say which.
pub fn credit(batch: &mut dyn Writer) -> Result<(), GraphError> {
    let Some(who) = batch.writer_facts().writes_for.clone() else {
        return Ok(());
    };
    let named: Vec<(String, String)> = batch.records_named().to_vec();
    if named.is_empty() {
        return Ok(());
    }
    if let Err(why) = require_contributor(&*batch, &who, "writes_for", "write for")? {
        return Err(GraphError::refused(why));
    }
    let mut seen = std::collections::HashSet::new();
    for (record_type, id) in named {
        if NOT_CREDITED.contains(&record_type.as_str()) || !seen.insert(id.clone()) {
            continue;
        }
        if batch.record(&record_type, &id)?.is_none() {
            continue;
        }
        if let Err(why) = authored_by(batch, &record_type, &id, &who, "author", None)? {
            return Err(GraphError::refused(why));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::stand_in::StandInDesign;
    use graph::{Established, Expect, Properties, Value};
    use std::time::Duration;

    fn facts(writes_for: Option<&str>, agent: Option<&str>) -> WriterFacts {
        WriterFacts {
            writes_for: writes_for.map(str::to_string),
            established: Established::CallerSaid,
            acting_agent: agent.map(str::to_string),
        }
    }

    fn text(pairs: &[(&str, &str)]) -> Properties {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
            .collect()
    }

    fn design() -> StandInDesign {
        let d = crate::testing::empty();
        let mut b = d
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        b.put_record(
            "Contributor",
            "who:ann",
            text(&[("name", "Ann")]),
            Expect::New,
        )
        .unwrap();
        b.put_record(
            "Contributor",
            "who:bot",
            text(&[("name", "Bot"), ("kind", "automated_agent")]),
            Expect::New,
        )
        .unwrap();
        b.put_record("Actor", "act:user", text(&[("name", "User")]), Expect::New)
            .unwrap();
        b.commit().unwrap();
        d
    }

    #[test]
    fn the_writer_and_the_agent_must_be_contributors_of_the_right_kind_in_reflow2s_words() {
        let d = design();
        let v = d.view();
        let v = &*v;
        assert_eq!(
            check_writer(v, &facts(Some("who:ann"), Some("who:bot"))).unwrap(),
            Ok(())
        );
        assert_eq!(check_writer(v, &facts(None, None)).unwrap(), Ok(()));
        let words = check_writer(v, &facts(Some("act:user"), None))
            .unwrap()
            .unwrap_err();
        assert!(
            words.starts_with(
                "This call writes for 'act:user', and nothing was written: Validation error on \
                 Contributor.contributor_id: 'act:user' EXISTS BUT IS AN Actor, and `writes_for` needs a Contributor"
            ),
            "{words}"
        );
        let words = check_writer(v, &facts(Some("Ann"), None))
            .unwrap()
            .unwrap_err();
        assert!(
            words.contains(
                "no Contributor has the id 'Ann', so there is nobody to write for. `Ann` is the display name of \
                 Contributor `who:ann`: pass its id, `who:ann`."
            ),
            "{words}"
        );
        let words = check_writer(v, &facts(Some("who:ann"), Some("who:ann")))
            .unwrap()
            .unwrap_err();
        assert!(
            words.starts_with(
                "this call names 'who:ann' as the agent it writes through, and that cannot be recorded: \
                 Validation error on Contributor.acting_agent: 'who:ann' is a Contributor of kind `person`"
            ),
            "{words}"
        );
    }

    #[test]
    fn each_record_named_is_credited_once_and_snapshots_contributors_and_links_are_not() {
        let d = design();
        let mut b = d
            .batch(
                Duration::from_secs(10),
                facts(Some("who:ann"), Some("who:bot")),
            )
            .unwrap();
        b.put_record(
            "Requirement",
            "req:a",
            text(&[("name", "A"), ("statement", "S")]),
            Expect::New,
        )
        .unwrap();
        b.change_record("Requirement", "req:a", text(&[("source", "x")]), &[])
            .unwrap();
        b.put_record(
            "Snapshot",
            "snap:x",
            text(&[("target_id", "req:a")]),
            Expect::New,
        )
        .unwrap();
        credit(&mut b).unwrap();
        let link = b
            .link("AUTHORED_BY", "req:a", "who:ann")
            .unwrap()
            .expect("credited");
        assert_eq!(
            link.properties["roles"],
            Value::List(vec![Value::String("author".into())])
        );
        assert_eq!(
            link.properties["authored_via"],
            Value::List(vec![Value::String("who:bot".into())])
        );
        assert!(!link.properties.contains_key("authored_at"));
        assert!(
            b.link("AUTHORED_BY", "snap:x", "who:ann")
                .unwrap()
                .is_none()
        );
        b.commit().unwrap();

        // A batch that only draws a link credits nothing.
        let mut b = d
            .batch(Duration::from_secs(10), facts(Some("who:ann"), None))
            .unwrap();
        b.put_link(
            "ACTS_FOR",
            "Contributor",
            "who:bot",
            "Contributor",
            "who:ann",
            Properties::new(),
        )
        .unwrap();
        credit(&mut b).unwrap();
        assert!(
            b.link("AUTHORED_BY", "who:bot", "who:ann")
                .unwrap()
                .is_none()
        );
    }
}
