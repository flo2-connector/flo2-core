//! The acting agent is recorded beside the person it acted for (detailed design 6, section 2, the unit "typed links
//! and their review"; interface 4, section 7): a registered rule run after an author link is put, so every write
//! reaches it, `create_edge` and an import among them (choice X2).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/acting.rs` (`stamp_through_acting_agent`, `record_acts_for`)
//! and `crates/reflow2-core/src/graph.rs` (`stamp_via`, `via_value`). For each role the write added, or whose date
//! it moved, the agent joins that role's `_via` list; and the agent is drawn as acting for the person, once. The
//! signature `common::owners_word::authored_by` writes already names the agent for its own role, as reflow2's core
//! does; this rule adds the rest and the `ACTS_FOR` link. An agent is never recorded as acting for itself.
//!
//! reflow2 stores how the agent was named on the `ACTS_FOR` link (`route`: the request, the session, or the client's
//! handshake name). flo2-core names the agent only in each call's metadata (interface 9), which is reflow2's
//! `request`.

use graph::{
    Batch, ById, Fields, GraphError, Properties, Reader as _, Value, WriterFacts, Written,
};
use schema::names;

use crate::common::owners_word::{list_of_strings, normalize, role_date_key, role_via_key};

/// The rule's name.
pub(crate) const ACTING_RULE: &str = "the acting agent is recorded beside the person";

/// The link from an agent to the person it acts for.
pub const ACTS_FOR: &str = names::link::ACTS_FOR;

/// How the agent was named, in reflow2's word for a call's own metadata.
const ROUTE: &str = "request";

/// After an author link is put: stamp the agent beside each role the write added or re-dated, and draw the agent as
/// acting for the person if it is not yet.
pub(crate) fn record_the_agent(
    batch: &mut Batch,
    written: &Written,
    facts: &WriterFacts,
) -> Result<Fields, GraphError> {
    let Written::LinkPut { link, before } = written else {
        return Ok(Vec::new());
    };
    let Some(agent) = facts.acting_agent.as_deref() else {
        return Ok(Vec::new());
    };
    if link.to == agent {
        return Ok(Vec::new());
    }
    let now = {
        let mut p = link.properties.clone();
        normalize(&mut p);
        p
    };
    let was = before.as_ref().map(|l| {
        let mut p = l.properties.clone();
        normalize(&mut p);
        p
    });
    let mut stored = link.properties.clone();
    let mut changed = false;
    for role in list_of_strings(now.get("roles")) {
        let date = role_date_key(&role);
        let added = !was
            .as_ref()
            .is_some_and(|w| list_of_strings(w.get("roles")).contains(&role));
        let redated =
            now.contains_key(date) && was.as_ref().is_some_and(|w| w.get(date) != now.get(date));
        if !(added || redated) {
            continue;
        }
        let key = role_via_key(&role);
        let mut via = list_of_strings(stored.get(key));
        if via.iter().any(|a| a == agent) {
            continue;
        }
        via.push(agent.to_string());
        via.sort();
        via.dedup();
        stored.insert(
            key.to_string(),
            Value::List(via.into_iter().map(Value::String).collect()),
        );
        changed = true;
    }
    if changed {
        // An end held by several types cannot be named here, and is left as it is.
        if let ById::One(from) = batch.record_by_id(&link.from)? {
            batch.put_link(
                &link.link_type,
                &from.record_type,
                &link.from,
                names::record::CONTRIBUTOR,
                &link.to,
                stored.clone(),
            )?;
        }
    }
    let through_the_agent = ["authored_via", "reviewed_via", "approved_via"]
        .iter()
        .any(|k| list_of_strings(stored.get(*k)).iter().any(|a| a == agent));
    if through_the_agent {
        draw_acts_for(batch, agent, &link.to)?;
    }
    Ok(Vec::new())
}

/// Draw the agent as acting for the person, if it is not yet (reflow2's `record_acts_for`): the first route that drew
/// it is kept. Also drawn by `answer_question`, for an answer given through an agent.
pub(crate) fn draw_acts_for(
    batch: &mut Batch,
    agent: &str,
    person: &str,
) -> Result<(), GraphError> {
    if batch.link(ACTS_FOR, agent, person)?.is_none() {
        batch.put_link(
            ACTS_FOR,
            names::record::CONTRIBUTOR,
            agent,
            names::record::CONTRIBUTOR,
            person,
            Properties::from_iter([("route".to_string(), Value::String(ROUTE.into()))]),
        )?;
    }
    Ok(())
}
