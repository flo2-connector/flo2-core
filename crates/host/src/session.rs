//! A session filled in from the connection and from each call's metadata (detailed design 13, file `session.rs`;
//! interface 9). Build 1 of 8 fills in a session on a person's own machine; hosted, the gateway names the caller,
//! which comes with build 7.

use callpath::session::{Allows, CallFacts, Connection, Established, Named, WayOfRunning};
use serde_json::{Map, Value};

/// The call's metadata key naming who a call writes for (reflow2's `WRITES_FOR_META`).
pub const WRITES_FOR: &str = "reflow2/writes_for";

/// The call's metadata key naming the agent acting (reflow2's `ACTING_AGENT_META`).
pub const ACTING_AGENT: &str = "reflow2/acting_agent";

/// A connection on a person's own machine: every tool may open a file and reach out, as in reflow2, unless the
/// design is served for reading only.
pub fn own_machine(read_only: bool, through_shell: bool) -> Connection {
    Connection {
        way: WayOfRunning::OwnMachine,
        allows: Allows {
            open_files: true,
            reach_out: true,
            read_only,
        },
        protocol_version: None,
        client: None,
        program_version: callpath::VERSION,
        through_shell,
    }
}

/// The call's facts on a person's own machine: the caller's word, as in reflow2 (interface 9, rule 3), read from
/// the call's metadata under reflow2's names. The seat and the design's owners are named only by a trusted gateway
/// (reflow2's `host_names_owner_and_seat`), so they are not read here.
pub fn facts_on_own_machine(meta: Option<&Map<String, Value>>) -> CallFacts {
    let named = |key: &str| match meta
        .and_then(|m| m.get(key))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
    {
        Some(id) => Named {
            id: Some(id.to_string()),
            established: Established::CallerSaid,
        },
        None => Named {
            id: None,
            established: Established::Nobody("no writer was named on this call"),
        },
    };
    CallFacts {
        writes_for: named(WRITES_FOR),
        acting_agent: named(ACTING_AGENT),
        seat: None,
        design_owners: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn on_a_persons_own_machine_the_callers_word_is_taken_and_no_seat_or_owner_is_read() {
        let meta = json!({"reflow2/writes_for": "who:someone", "reflow2/seat": "s1", "reflow2/design_owners": ["who:x"]});
        let facts = facts_on_own_machine(meta.as_object());
        assert_eq!(facts.writes_for.id.as_deref(), Some("who:someone"));
        assert_eq!(facts.writes_for.established, Established::CallerSaid);
        assert!(facts.acting_agent.id.is_none());
        assert!(facts.seat.is_none() && facts.design_owners.is_empty());
    }
}
