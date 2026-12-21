//! A session filled in from the connection and from each call's metadata (detailed design 13, file `session.rs`;
//! interface 9). Build 1 of 8 fills in a session on a person's own machine, and build 6 the same session through
//! the holder, with the working folder of the program the session started (`holder.rs`); hosted, the gateway names
//! the caller, which comes with build 7. Its first step says the hosted rule on the operator's banner
//! (`CallerRule`); its second fills in a hosted connection (`hosted`), with the caller's word taken as on a
//! person's own machine until the gateway's metadata is read, with its fourth.

use callpath::session::{
    Allows, CallFacts, Connection, Established, Increments, Named, Stop, WayOfRunning,
};
use serde_json::{Map, Value};

/// The call's metadata key naming who a call writes for (reflow2's `WRITES_FOR_META`).
pub const WRITES_FOR: &str = "reflow2/writes_for";

/// The call's metadata key naming the agent acting (reflow2's `ACTING_AGENT_META`).
pub const ACTING_AGENT: &str = "reflow2/acting_agent";

/// How a hosted program establishes who is calling, said once on the operator's banner (reflow2's `CallerRule`,
/// `caller.rs`). Hosted, every design of a folder is served for others, so the rule is the gateway's or nobody's:
/// signed tokens are not carried (interface 12, decided on 2026-12-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallerRule {
    /// A trusted gateway in front names the caller on each call.
    TrustedGateway {
        /// The gateway's name as the operator gave it (`flo2.io`).
        name: String,
    },
    /// No gateway was named: nobody can sign or settle.
    Undeclared,
}

impl CallerRule {
    /// The rule for a hosted program started with `trusted_gateway` (`--http-trusted-gateway`, or
    /// `REFLOW2_TRUSTED_GATEWAY`): a name, trimmed, when it is not empty, as in reflow2.
    pub fn hosted(trusted_gateway: Option<&str>) -> Self {
        match trusted_gateway.map(str::trim).filter(|n| !n.is_empty()) {
            Some(name) => CallerRule::TrustedGateway {
                name: name.to_string(),
            },
            None => CallerRule::Undeclared,
        }
    }

    /// The operator's line, in reflow2's words. With no gateway named, reflow2 also offers its check of signed
    /// tokens, which is not carried, so that half of its sentence is left out.
    pub fn banner(&self) -> String {
        match self {
            CallerRule::TrustedGateway { name } => format!(
                "flo2-core: signatures are the caller's own — the trusted gateway `{name}` names the caller on \
                 each call in _meta[\"{WRITES_FOR}\"], and any AUTHORED_BY naming someone else is refused. The \
                 gateway MUST overwrite that key on every call and be the only thing that reaches this port."
            ),
            CallerRule::Undeclared => "flo2-core: WARNING — served for others (`--registry-root` serves designs \
                 for other people) with no way of establishing who is calling: reads and proposals work, and every \
                 signature or settle is REFUSED. Declare --http-trusted-gateway <NAME> if a gateway in front \
                 authenticates callers and names them on each call."
                .to_string(),
        }
    }
}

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
        program_stale: program_replaced(),
        through_shell,
        working_folder: None,
        serves_many: false,
        machine: machine().to_string(),
    }
}

/// A connection to a hosted program (interface 9, section 2): no tool opens a file by a path or reaches another
/// server, as reflow2 serves its hosted designs (`registry_http.rs`, `without_tree` and `without_reaching_out`);
/// every design is served for reading only under `--read-only`; and the process serves other sessions too.
pub fn hosted(read_only: bool) -> Connection {
    Connection {
        way: WayOfRunning::Hosted,
        allows: Allows {
            open_files: false,
            reach_out: false,
            read_only,
        },
        protocol_version: None,
        client: None,
        program_version: callpath::VERSION,
        program_stale: program_replaced(),
        through_shell: false,
        working_folder: None,
        serves_many: true,
        machine: machine().to_string(),
    }
}

/// This machine's name (reflow2's `machine`): `HOSTNAME`, or else `/etc/hostname`, each trimmed and taken only when
/// it is not empty; `unknown-machine` when neither says. Read once.
fn machine() -> &'static str {
    static MACHINE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    MACHINE.get_or_init(|| {
        let non_empty = |s: String| Some(s.trim().to_string()).filter(|m| !m.is_empty());
        std::env::var("HOSTNAME")
            .ok()
            .and_then(non_empty)
            .or_else(|| {
                std::fs::read_to_string("/etc/hostname")
                    .ok()
                    .and_then(non_empty)
            })
            .unwrap_or_else(|| "unknown-machine".to_string())
    })
}

/// Whether the running program's file was replaced since it started: on Linux, the kernel marks the link to it
/// ` (deleted)` once the file it was started from is gone (reflow2's `/proc/self/exe` check). `None` where that
/// link cannot be read, which is every other system: not knowing is never read as current.
pub fn program_replaced() -> Option<bool> {
    let link = std::fs::read_link("/proc/self/exe").ok()?;
    Some(link.to_string_lossy().ends_with(" (deleted)"))
}

/// The call's facts on a person's own machine: the caller's word, as in reflow2 (interface 9, rule 3), read from
/// the call's metadata under reflow2's names. The seat and the design's owners are named only by a trusted gateway
/// (reflow2's `host_names_owner_and_seat`), so they are not read here. The memory of the increment is an empty one
/// of the call's own: a session puts its connection's in its place (`CallFacts::with_increments`), and a call from
/// the shell, which is a session of one call, keeps the empty one. The stop signal is the call's own, not raised:
/// a session raises it when the client cancels the call or the connection closes (`local.rs`), and nothing raises
/// a shell call's.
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
        increments: Increments::default(),
        stop: Stop::default(),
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

    #[test]
    fn hosted_the_gateway_named_is_the_caller_rule_and_with_none_nobody_can_sign() {
        assert_eq!(
            CallerRule::hosted(Some(" flo2.io ")),
            CallerRule::TrustedGateway {
                name: "flo2.io".to_string()
            }
        );
        assert_eq!(CallerRule::hosted(Some("  ")), CallerRule::Undeclared);
        assert_eq!(CallerRule::hosted(None), CallerRule::Undeclared);
        assert_eq!(
            CallerRule::hosted(Some("flo2.io")).banner(),
            "flo2-core: signatures are the caller's own — the trusted gateway `flo2.io` names the caller on each \
             call in _meta[\"reflow2/writes_for\"], and any AUTHORED_BY naming someone else is refused. The gateway \
             MUST overwrite that key on every call and be the only thing that reaches this port."
        );
        assert!(CallerRule::Undeclared.banner().starts_with(
            "flo2-core: WARNING — served for others (`--registry-root` serves designs for other"
        ));
    }
}
