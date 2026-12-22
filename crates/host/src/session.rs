//! A session filled in from the connection and from each call's metadata (detailed design 13, file `session.rs`;
//! interface 9). Build 1 of 8 fills in a session on a person's own machine, and build 6 the same session through
//! the holder, with the working folder of the program the session started (`holder.rs`). Hosted, build 7 says the
//! rule on the operator's banner (`CallerRule`, step 1), fills in a hosted connection (`hosted`, step 2), and, with
//! its fourth step, reads each call's metadata as interface 12 says (`facts_hosted`): the trusted gateway names the
//! caller, the seat and the design's owners are taken only behind it, and with no gateway named nobody can sign or
//! settle. The finder of a call (`Finder`) is narrowed to the designs the gateway listed on it. Nothing read from a
//! call's metadata is kept after the call.
//!
//! Drawn from reflow2 0.105.0's `crates/reflow2-mcp/src/caller.rs` (`CallerRule`: `writes_for`,
//! `host_names_owner_and_seat`, `signer`, `handshake_note`, `banner`) and `crates/reflow2-mcp/src/service.rs` (the
//! metadata keys, `design_owners_in`, `host_seat_in`, `readable_graph_ids_in`, `not_readable`, `other_design_named`
//! and `call_tool`'s reading of each call), in reflow2's words.

use callpath::session::{
    Allows, CallFacts, Connection, Established, Increments, Named, Stop, WayOfRunning,
};
use serde_json::{Map, Value};

/// The call's metadata key naming who a call writes for (reflow2's `WRITES_FOR_META`).
pub const WRITES_FOR: &str = "reflow2/writes_for";

/// The call's metadata key naming the agent acting (reflow2's `ACTING_AGENT_META`).
pub const ACTING_AGENT: &str = "reflow2/acting_agent";

/// The call's metadata key listing the designs the caller may read on this call (reflow2's
/// `READABLE_GRAPH_IDS_META`).
pub const READABLE_GRAPH_IDS: &str = "reflow2/readable_graph_ids";

/// The call's metadata key listing a hub's members the caller may read, on a call to the hub (reflow2's
/// `VIEW_GRAPH_IDS_META`).
pub const VIEW_GRAPH_IDS: &str = "reflow2/view_graph_ids";

/// The call's metadata key naming the design's owners (reflow2's `DESIGN_OWNERS_META`).
pub const DESIGN_OWNERS: &str = "reflow2/design_owners";

/// The call's metadata key naming the caller's seat (reflow2's `SEAT_META`).
pub const SEAT: &str = "reflow2/seat";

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
    /// The gateway's name, when one was named.
    pub fn gateway(&self) -> Option<&str> {
        match self {
            CallerRule::TrustedGateway { name } => Some(name),
            CallerRule::Undeclared => None,
        }
    }

    /// Why nobody can sign or settle on a call where nothing establishes the caller, in reflow2's words
    /// (`CallerRule::signer`, its `Signer::Nobody`), which every such refusal quotes whole. reflow2's words for a
    /// program with no gateway name its own ways of starting that flo2-core does not carry: they are kept as reflow2
    /// says them, since a tool's answer is reflow2's.
    pub fn why_nobody_signs(&self) -> String {
        match self {
            CallerRule::TrustedGateway { name } => format!(
                "this server takes the caller from its trusted gateway `{name}`, which named nobody on this call (no \
                 _meta[\"{WRITES_FOR}\"]). The gateway must name the signed-in person on every call; a call it names \
                 nobody on can read and propose, and cannot sign or settle."
            ),
            CallerRule::Undeclared => format!(
                "this server is served for others ({}) and declares no way of establishing who is calling, so \
                 nobody can sign or settle intent through it. An owner signs through a server that knows who they \
                 are: start this one with `--http-oidc-issuer <URL>` (with --http-public-url and \
                 --http-contributor-id) to verify each caller's OAuth bearer token, or with \
                 `--http-trusted-gateway <NAME>` (or REFLOW2_TRUSTED_GATEWAY) when a gateway in front authenticates \
                 every caller and names them on each call in _meta[\"{WRITES_FOR}\"], or sign on a local session \
                 (stdio, --shared, or --http answering loopback only).",
                SERVED_FOR_OTHERS
            ),
        }
    }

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
/// every design is served for reading only under `--read-only`; the process serves other sessions too; and the
/// gateway named at start, if any, which the opening text names.
pub fn hosted(read_only: bool, rule: &CallerRule) -> Connection {
    Connection {
        way: WayOfRunning::Hosted {
            gateway: rule.gateway().map(str::to_string),
        },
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

/// What makes a hosted program one served for others, in reflow2's phrase for `--registry-root` (`caller.rs`).
const SERVED_FOR_OTHERS: &str = "`--registry-root` serves designs for other people";

/// A contributor's id the call's metadata names under `key`, trimmed, when it is not empty.
fn named_in(meta: Option<&Map<String, Value>>, key: &str) -> Option<String> {
    meta.and_then(|m| m.get(key))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

/// The owners a call named (reflow2's `design_owners_in`): the text entries of the list, trimmed and not empty;
/// none when the key is absent, is not a list, or names nobody, so the design's own record decides.
fn owners_in(meta: Option<&Map<String, Value>>) -> Vec<String> {
    meta.and_then(|m| m.get(DESIGN_OWNERS))
        .and_then(Value::as_array)
        .map(|owners| {
            owners
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|o| !o.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// A list of design ids a call carried under `key` (reflow2's `readable_graph_ids_in`): `None` when the key is
/// absent; otherwise the text entries of its list, and a value that is not a list is a list with nothing in it, so
/// a refusal says "not in the list", never "no list", of a gateway that sent one in the wrong shape.
fn ids_in(meta: Option<&Map<String, Value>>, key: &str) -> Option<Vec<String>> {
    meta.and_then(|m| m.get(key)).map(|v| {
        v.as_array()
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| id.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// A hosted call's facts, read from its metadata as interface 12, section 3, says, under reflow2's names, and kept
/// for this call only (reflow2's `call_tool`, with `CallerRule::writes_for`, `host_names_owner_and_seat` and
/// `signer`):
///
/// - **behind the trusted gateway**, the caller is the one it names in `reflow2/writes_for`, and nobody else; the
///   agent it names acts for them; its seat and the design's owners are taken. A call it names nobody on can read
///   and propose, and cannot sign or settle;
/// - **with no gateway named**, the call's own word names who it writes for, which credits the write and signs
///   nothing: nobody can sign or settle. Its seat and owners are not read, since only the gateway may name them.
///
/// The memory of the increment is an empty one of the call's own, which the session replaces with its
/// connection's, and the stop signal is the call's own, not raised.
pub fn facts_hosted(rule: &CallerRule, meta: Option<&Map<String, Value>>) -> CallFacts {
    let writes_for = named_in(meta, WRITES_FOR);
    let acting = named_in(meta, ACTING_AGENT);
    let nobody_named = |why: &'static str| Named {
        id: None,
        established: Established::Nobody(why),
    };
    let (writes_for, acting_agent) = match rule {
        CallerRule::TrustedGateway { name } => (
            match writes_for {
                Some(id) => Named {
                    id: Some(id),
                    established: Established::Gateway(name.clone()),
                },
                None => Named {
                    id: None,
                    established: Established::NotEstablished(rule.why_nobody_signs()),
                },
            },
            match acting {
                Some(id) => Named {
                    id: Some(id),
                    established: Established::Gateway(name.clone()),
                },
                None => nobody_named("no agent was named on this call"),
            },
        ),
        CallerRule::Undeclared => {
            let why = rule.why_nobody_signs();
            (
                Named {
                    id: writes_for,
                    established: Established::NotEstablished(why.clone()),
                },
                match acting {
                    Some(id) => Named {
                        id: Some(id),
                        established: Established::NotEstablished(why),
                    },
                    None => nobody_named("no agent was named on this call"),
                },
            )
        }
    };
    let behind_the_gateway = matches!(rule, CallerRule::TrustedGateway { .. });
    let facts = CallFacts {
        writes_for,
        acting_agent,
        seat: None,
        design_owners: if behind_the_gateway {
            owners_in(meta)
        } else {
            Vec::new()
        },
        increments: Increments::default(),
        stop: Stop::default(),
    };
    // The seat, trimmed, kept only when it is not empty, at most 128 characters and holds no control character
    // (reflow2's `host_seat_in`, which `with_seat` keeps to).
    if behind_the_gateway {
        facts.with_seat(
            meta.and_then(|m| m.get(SEAT))
                .and_then(Value::as_str)
                .map(str::trim),
        )
    } else {
        facts
    }
}

/// The finder of one hosted call (interface 8, section 2): made by `host` for that call and good for it only,
/// already narrowed to the designs the trusted gateway listed on it, so that no design it did not list is ever
/// opened through it. With no gateway named it reaches no other design, whatever a call claims (reflow2's
/// `other_design_named`, its third check). Each refusal is in reflow2's words, and names the id and nothing of what
/// the folder holds. A hub's tools, which ask it, come with build 8 of 8; until then a call makes its finder and
/// lets it go unasked.
#[derive(Debug, Clone)]
#[cfg_attr(not(all(test, feature = "rocksdb")), allow(dead_code))]
pub struct Finder {
    designs: crate::designs::Designs,
    /// The design the call's address names.
    here: String,
    /// Whether a trusted gateway names the caller, and so the lists below.
    behind_the_gateway: bool,
    /// The designs the caller may read on this call (`reflow2/readable_graph_ids`), when the gateway sent the list.
    readable: Option<Vec<String>>,
    /// The hub's members the caller may read (`reflow2/view_graph_ids`), on a call to a hub.
    view: Option<Vec<String>>,
}

// A hub's tools ask the finder, and come with build 8 of 8 (interface 8); until then a call makes its own and only
// its test asks it, which opens designs and so needs the store on disk.
#[cfg_attr(not(all(test, feature = "rocksdb")), allow(dead_code))]
impl Finder {
    /// The finder of a call on the design `here`, from the call's metadata.
    pub fn for_call(
        designs: &crate::designs::Designs,
        here: &str,
        rule: &CallerRule,
        meta: Option<&Map<String, Value>>,
    ) -> Self {
        let behind_the_gateway = matches!(rule, CallerRule::TrustedGateway { .. });
        Self {
            designs: designs.clone(),
            here: here.to_string(),
            behind_the_gateway,
            readable: behind_the_gateway
                .then(|| ids_in(meta, READABLE_GRAPH_IDS))
                .flatten(),
            view: behind_the_gateway
                .then(|| ids_in(meta, VIEW_GRAPH_IDS))
                .flatten(),
        }
    }

    /// Whether `id` is the design the call came to.
    pub fn is_here(&self, id: &str) -> bool {
        id == self.here
    }

    /// The hub's members the caller may read, in the order the gateway named them, the hub itself left out; and the
    /// ones it named that the caller may not read. Both empty for a call that named no members.
    pub fn members(&self) -> (Vec<String>, Vec<String>) {
        let Some(view) = &self.view else {
            return (Vec::new(), Vec::new());
        };
        view.iter()
            .filter(|id| !self.is_here(id))
            .cloned()
            .partition(|id| self.not_readable(id).is_none())
    }

    /// Why the design `id` may not be reached on this call, in reflow2's words (`not_readable`); `None` when it may.
    fn not_readable(&self, id: &str) -> Option<String> {
        match &self.readable {
            None => Some(format!(
                "REFUSED: design {id} was not read — this call carried no _meta[\"{READABLE_GRAPH_IDS}\"], the set \
                 of designs the host says the caller may read. The host names that set on every call, reads included."
            )),
            Some(ids) if !ids.iter().any(|i| i == id) => Some(format!(
                "REFUSED: design {id} is not in the set of designs the host handed over on this call \
                 (_meta[\"{READABLE_GRAPH_IDS}\"]), so it was not read. Whether a design by that id is here, and \
                 what it holds, is not said."
            )),
            Some(_) => None,
        }
    }

    /// The design `id`, opened and held for the call, when the call may read it; otherwise why not, before
    /// anything is opened. In reflow2's order and words: no gateway, then not in the list, then not here or not
    /// able to be opened now.
    pub async fn find(&self, id: &str) -> Result<crate::designs::Hold, String> {
        if !self.behind_the_gateway {
            return Err(format!(
                "REFUSED: design {id} was not read. A second design is read by graph_id only through a host that \
                 establishes who is calling and hands this server the set of designs they may read, in \
                 _meta[\"{READABLE_GRAPH_IDS}\"] on every call — a trusted gateway (`--http-trusted-gateway <NAME>` \
                 or REFLOW2_TRUSTED_GATEWAY) or a bearer-token server (`--http-oidc-issuer`). This server declares \
                 neither, so it reaches no other design by graph_id."
            ));
        }
        if let Some(why) = self.not_readable(id) {
            return Err(why);
        }
        self.designs.hold(id).await.map_err(|refusal| match refusal {
            crate::designs::Refusal::NotADesign(_) => format!(
                "design {id} is in the set the host handed over, but no design by that id is served here."
            ),
            crate::designs::Refusal::Busy(why) | crate::designs::Refusal::CouldNotOpen(why) => {
                format!("design {id} could not be read right now: {why}")
            }
        })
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

    fn gateway() -> CallerRule {
        CallerRule::hosted(Some("flo2.io"))
    }

    /// Interface 12, sections 3 and 4: behind the trusted gateway the caller is the one it names, the agent it names
    /// acts for them, and its seat and the design's owners are taken, trimmed as reflow2 trims them.
    #[test]
    fn behind_the_gateway_the_caller_seat_and_owners_are_the_ones_it_names() {
        let meta = json!({
            "reflow2/writes_for": " who:ann ",
            "reflow2/acting_agent": "who:bot",
            "reflow2/seat": " s-1 ",
            "reflow2/design_owners": [" who:ann ", "", 7, "who:bo"],
        });
        let facts = facts_hosted(&gateway(), meta.as_object());
        assert_eq!(facts.writes_for.id.as_deref(), Some("who:ann"));
        assert_eq!(
            facts.writes_for.established,
            Established::Gateway("flo2.io".into())
        );
        assert_eq!(facts.acting_agent.id.as_deref(), Some("who:bot"));
        assert_eq!(facts.seat.as_deref(), Some("s-1"));
        assert_eq!(facts.design_owners, ["who:ann", "who:bo"]);
        // A seat too long, or with a control character, is not taken.
        let long = json!({"reflow2/writes_for": "who:ann", "reflow2/seat": "s".repeat(129)});
        assert_eq!(facts_hosted(&gateway(), long.as_object()).seat, None);
        let control = json!({"reflow2/writes_for": "who:ann", "reflow2/seat": "a\u{7}b"});
        assert_eq!(facts_hosted(&gateway(), control.as_object()).seat, None);
    }

    /// A call the gateway names nobody on can read and propose, and cannot sign or settle, in reflow2's words.
    #[test]
    fn a_call_the_gateway_names_nobody_on_cannot_sign_or_settle() {
        let facts = facts_hosted(&gateway(), json!({}).as_object());
        assert_eq!(facts.writes_for.id, None);
        assert_eq!(
            facts.writes_for.established,
            Established::NotEstablished(
                "this server takes the caller from its trusted gateway `flo2.io`, which named nobody on this call \
                 (no _meta[\"reflow2/writes_for\"]). The gateway must name the signed-in person on every call; a \
                 call it names nobody on can read and propose, and cannot sign or settle."
                    .into()
            )
        );
        let blank = json!({"reflow2/writes_for": "  "});
        assert_eq!(
            facts_hosted(&gateway(), blank.as_object()).writes_for.id,
            None
        );
    }

    /// With no gateway named, a call's own word credits the write and signs nothing; the seat and owners are not
    /// read, since only a gateway may name them (reflow2's `host_names_owner_and_seat`).
    #[test]
    fn with_no_gateway_named_the_callers_word_signs_nothing_and_no_seat_or_owner_is_read() {
        let meta = json!({"reflow2/writes_for": "who:ann", "reflow2/seat": "s1", "reflow2/design_owners": ["who:ann"]});
        let facts = facts_hosted(&CallerRule::Undeclared, meta.as_object());
        assert_eq!(facts.writes_for.id.as_deref(), Some("who:ann"));
        let Established::NotEstablished(why) = &facts.writes_for.established else {
            panic!("{:?}", facts.writes_for)
        };
        assert!(why.starts_with(
            "this server is served for others (`--registry-root` serves designs for other people) and declares no \
             way of establishing who is calling, so nobody can sign or settle intent through it."
        ));
        assert!(facts.seat.is_none() && facts.design_owners.is_empty());
    }

    /// Nothing the gateway sends is remembered: each call's facts come from its own metadata alone.
    #[test]
    fn what_one_call_named_is_not_seen_by_the_next() {
        let rule = gateway();
        let first = json!({"reflow2/writes_for": "who:ann", "reflow2/seat": "s1", "reflow2/design_owners": ["who:ann"]});
        let named = facts_hosted(&rule, first.as_object());
        assert_eq!(named.writes_for.id.as_deref(), Some("who:ann"));
        let next = facts_hosted(&rule, None);
        assert_eq!(next.writes_for.id, None);
        assert!(matches!(
            next.writes_for.established,
            Established::NotEstablished(_)
        ));
        assert!(next.seat.is_none() && next.design_owners.is_empty());
    }

    /// Interface 12, section 3: the readable list narrows what a call's finder opens. A design the call did not list
    /// is refused in reflow2's words and never opened; with no list, or with no gateway, nothing is opened either.
    #[cfg(feature = "rocksdb")]
    #[tokio::test(flavor = "multi_thread")]
    async fn a_member_the_call_did_not_list_is_refused_and_never_opened() {
        use crate::designs::tests::{closed_and_removed, designs, made, scratch};
        let root = scratch("finder");
        let here = made(&root, "here");
        let listed = made(&root, "listed");
        let other = made(&root, "other");
        let d = designs(&root, 8, None);
        let meta = json!({
            "reflow2/writes_for": "who:ann",
            "reflow2/readable_graph_ids": [here, listed],
            "reflow2/view_graph_ids": [here, listed, other],
        });
        let finder = Finder::for_call(&d, &here, &gateway(), meta.as_object());
        assert!(finder.is_here(&here) && !finder.is_here(&listed));
        assert_eq!(
            finder.find(&other).await.unwrap_err(),
            format!(
                "REFUSED: design {other} is not in the set of designs the host handed over on this call \
                 (_meta[\"reflow2/readable_graph_ids\"]), so it was not read. Whether a design by that id is here, \
                 and what it holds, is not said."
            )
        );
        assert_eq!(d.opens(), 0, "the design not listed was not opened");
        // The members: those the call may read, the hub itself left out, and those it may not.
        assert_eq!(
            finder.members(),
            (vec![listed.clone()], vec![other.clone()])
        );
        // A listed design is opened when asked, and one listed and not here is said to be not served here.
        assert_eq!(finder.find(&listed).await.unwrap().id(), listed);
        assert_eq!(d.opens(), 1);
        let gone = "ffffffffffffffff";
        let with_gone = json!({"reflow2/readable_graph_ids": [gone]});
        assert_eq!(
            Finder::for_call(&d, &here, &gateway(), with_gone.as_object())
                .find(gone)
                .await
                .unwrap_err(),
            format!(
                "design {gone} is in the set the host handed over, but no design by that id is served here."
            )
        );
        // With no list, nothing is read.
        let none = Finder::for_call(&d, &here, &gateway(), json!({}).as_object());
        assert!(none.find(&other).await.unwrap_err().starts_with(&format!(
            "REFUSED: design {other} was not read — this call carried no _meta[\"reflow2/readable_graph_ids\"]"
        )));
        // A list in the wrong shape is a list with nothing in it.
        let wrong = json!({"reflow2/readable_graph_ids": listed.clone()});
        assert!(
            Finder::for_call(&d, &here, &gateway(), wrong.as_object())
                .find(&listed)
                .await
                .unwrap_err()
                .contains("is not in the set of designs the host handed over")
        );
        // With no gateway, no other design is reached, whatever the call lists.
        let claimed = json!({"reflow2/readable_graph_ids": [other]});
        let undeclared = Finder::for_call(&d, &here, &CallerRule::Undeclared, claimed.as_object());
        assert!(undeclared.find(&other).await.unwrap_err().starts_with(&format!(
            "REFUSED: design {other} was not read. A second design is read by graph_id only through a host that \
             establishes who is calling"
        )));
        assert_eq!(undeclared.members(), (Vec::new(), Vec::new()));
        assert_eq!(d.opens(), 1, "nothing more was opened");
        // A finder keeps the designs it opened held for its call.
        drop((finder, undeclared));
        closed_and_removed(&d, &root).await;
    }
}
