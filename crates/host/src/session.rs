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

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use callpath::session::{
    Allows, CallFacts, Connection, Established, Increments, Named, Stop, WayOfRunning,
};
use hub::finder::{Alone, Members, NotFound};
use hub::place::Says;
use serde_json::{Map, Value};

use crate::below::{Below, Design as _};
use crate::designs::{Designs, Hold, Refusal};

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
        design_folder: None,
        export_note: None,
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
        design_folder: None,
        export_note: None,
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
/// a shell call's. The finder is the empty one, of a call that has reached no design yet; `local::call` puts the
/// one that reads what the design pins in its place (`exports.rs`; interface 8, section 2).
pub fn facts_on_own_machine<D>(meta: Option<&Map<String, Value>>) -> CallFacts<D> {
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
        finder: Arc::new(Alone),
        hub_not_served: names_a_hub(meta).then_some(ONE_DESIGN),
    }
}

/// Whether a call carried a list of a hub's members: whether this program serves a hub is another matter.
fn names_a_hub(meta: Option<&Map<String, Value>>) -> bool {
    ids_in(meta, VIEW_GRAPH_IDS).is_some()
}

/// Whether a design asked for its tools, or called, is a hub: a trusted gateway sent the hub's members (reflow2's
/// `lists_a_view`). An empty list is a hub's still.
pub fn is_a_hub(rule: &CallerRule, meta: Option<&Map<String, Value>>) -> bool {
    rule.gateway().is_some() && names_a_hub(meta)
}

/// Why no hub is served on a person's own machine, in reflow2's words (`admitted`).
const ONE_DESIGN: &str =
    "it holds one design, not a registry of many, so it has no members to reach";

/// Why no hub is served with no gateway named, in reflow2's words (`admitted`).
const NOTHING_TRUSTED: &str = "it declares no trusted gateway and no bearer gate, so nothing trusted handed it the \
     view (the same admission as a cross-design read)";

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
/// connection's, and the stop signal is the call's own, not raised. The finder is the empty one until the door puts
/// the call's own in its place, which it makes with that signal ([`Finder::for_call`]).
pub fn facts_hosted<D>(rule: &CallerRule, meta: Option<&Map<String, Value>>) -> CallFacts<D> {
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
        finder: Arc::new(Alone),
        hub_not_served: (!behind_the_gateway && names_a_hub(meta)).then_some(NOTHING_TRUSTED),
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

/// How often a call that waits for another design to open looks whether it has been stopped.
const STOP_LOOK: Duration = Duration::from_millis(25);

/// What stands behind the finder of one hosted call (interface 8, section 2; its shape is `hub`'s): made by `host`
/// for that call and good for it only, already narrowed to the designs the trusted gateway listed on it, so that no
/// design it did not list is ever opened through it. With no gateway named it reaches no other design, whatever a
/// call claims (reflow2's `other_design_named`, its third check). Each refusal is in reflow2's words, and names the
/// id and nothing of what the folder holds. It holds no design itself: each it gives is held by the one who asked,
/// until they let it go.
#[derive(Debug)]
pub struct Finder<B: Below> {
    designs: Designs<B>,
    /// The design the call's address names.
    here: String,
    /// Whether a trusted gateway names the caller, and so the lists below.
    behind_the_gateway: bool,
    /// The designs the caller may read on this call (`reflow2/readable_graph_ids`), when the gateway sent the list.
    readable: Option<Vec<String>>,
    /// The hub's members the caller may read (`reflow2/view_graph_ids`), on a call to a hub.
    view: Option<Vec<String>>,
    /// The call's stop signal: raised, the call waits for no design.
    stop: Stop,
    /// Where a design is opened. A call runs on a thread of the blocking pool, and waits here for the open.
    runtime: tokio::runtime::Handle,
}

impl<B: Below> Finder<B> {
    /// The finder of a call on the design `here`, from the call's metadata, with the call's stop signal. Made inside
    /// the runtime the designs are opened on.
    pub fn for_call(
        designs: &Designs<B>,
        here: &str,
        rule: &CallerRule,
        meta: Option<&Map<String, Value>>,
        stop: Stop,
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
            stop,
            runtime: tokio::runtime::Handle::current(),
        }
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

    /// Returns once the call's stop signal is raised.
    async fn stopped(&self) {
        while !self.stop.is_raised() {
            tokio::time::sleep(STOP_LOOK).await;
        }
    }
}

/// A design found for a call, held as any request holds one until this is dropped (interface 8, rule 7).
#[derive(Debug)]
struct Found<B: Below> {
    hold: Hold<B>,
    /// Its id when it was found.
    id: String,
}

impl<B: Below> hub::finder::Held<B::Design> for Found<B> {
    fn design(&self) -> &B::Design {
        self.hold.design()
    }

    fn follow_the_record(&self) -> Result<(), String> {
        crate::designs::follow_the_record(&self.hold, &self.id)
    }
}

/// Returns at `by`, at once when it has passed, and never when there is none.
async fn until(by: Option<Instant>) {
    match by {
        Some(by) if by <= Instant::now() => {}
        Some(by) => tokio::time::sleep_until(by.into()).await,
        None => std::future::pending().await,
    }
}

impl<B: Below> hub::finder::Finder<B::Design> for Finder<B> {
    /// The members the gateway named, each once (reflow2's `serve`).
    fn members(&self) -> Option<Members> {
        let mut members = Members {
            hub: self.here.clone(),
            ..Members::default()
        };
        let mut seen = HashSet::from([self.here.as_str()]);
        for id in self.view.as_ref()? {
            if !seen.insert(id) {
                continue;
            }
            members.named.push(id.clone());
            if self.not_readable(id).is_none() {
                members.readable.push(id.clone());
            } else {
                members.not_readable.push(id.clone());
            }
        }
        Some(members)
    }

    /// In reflow2's order and words: no gateway, then not in the list, both before anything is opened; then not here,
    /// or not able to be opened now. The calling thread waits for the open, no longer than `by`, and no longer than
    /// the call is wanted: given up, the open goes on to its end on its own task, as a request's does
    /// (`Designs::hold`), and the next ask finds the design open.
    fn find(
        &self,
        id: &str,
        by: Option<Instant>,
    ) -> Result<Box<dyn hub::finder::Held<B::Design>>, NotFound> {
        if !self.behind_the_gateway {
            return Err(NotFound::NotHere(format!(
                "REFUSED: design {id} was not read. A second design is read by graph_id only through a host that \
                 establishes who is calling and hands this server the set of designs they may read, in \
                 _meta[\"{READABLE_GRAPH_IDS}\"] on every call — a trusted gateway (`--http-trusted-gateway <NAME>` \
                 or REFLOW2_TRUSTED_GATEWAY) or a bearer-token server (`--http-oidc-issuer`). This server declares \
                 neither, so it reaches no other design by graph_id."
            )));
        }
        if let Some(why) = self.not_readable(id) {
            return Err(NotFound::NotHere(why));
        }
        self.runtime.block_on(async {
            tokio::select! {
                biased;
                () = self.stopped() => Err(NotFound::NotNow(format!(
                    "design {id} could not be read right now: the call was stopped before it was open."
                ))),
                () = until(by) => Err(NotFound::NotInTime(format!(
                    "design {id} was not open when the call's time ran out."
                ))),
                held = self.designs.hold(id) => match held {
                    Ok(hold) => Ok(Box::new(Found {
                        id: hold.design().id(),
                        hold,
                    }) as Box<dyn hub::finder::Held<B::Design>>),
                    Err(Refusal::NotADesign(_)) => Err(NotFound::NotHere(format!(
                        "design {id} is in the set the host handed over, but no design by that id is served here."
                    ))),
                    Err(Refusal::Busy(why) | Refusal::CouldNotOpen(why)) => Err(NotFound::NotNow(format!(
                        "design {id} could not be read right now: {why}"
                    ))),
                },
            }
        })
    }

    fn is_here(&self, id: &str) -> bool {
        id == self.here
    }

    /// The list as the gateway sent it, each once.
    fn readable(&self) -> Option<Vec<String>> {
        let mut seen = HashSet::new();
        let ids = self.readable.as_ref()?.iter();
        Some(ids.filter(|id| seen.insert(*id)).cloned().collect())
    }

    /// Of a design the caller may read, by the same rule as [`Finder::find`]; and never of one that is open.
    fn said_when_closed(&self, id: &str) -> Option<Says> {
        if self.may_read(id) != Some(true) {
            return None;
        }
        self.runtime.block_on(self.designs.said_when_closed(id))
    }

    /// By the list alone, before anything is opened; and nothing with no gateway to say it (reflow2's
    /// `reaches_other_designs`, then `not_readable`).
    fn may_read(&self, id: &str) -> Option<bool> {
        self.behind_the_gateway
            .then(|| self.not_readable(id).is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alone::stand_in::Whole;
    use serde_json::json;

    /// A call's facts, over open designs that are made up.
    fn facts_hosted(rule: &CallerRule, meta: Option<&Map<String, Value>>) -> CallFacts<Whole> {
        super::facts_hosted(rule, meta)
    }

    fn facts_on_own_machine(meta: Option<&Map<String, Value>>) -> CallFacts<Whole> {
        super::facts_on_own_machine(meta)
    }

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

    /// A call that carried a list of a hub's members where no hub is served says why, in reflow2's words, and one on a
    /// hub that is served, or that carried no list, says nothing (interface 8, section 6; reflow2's `admitted`).
    #[test]
    fn a_list_of_members_is_taken_from_the_gateway_alone_and_anywhere_else_the_call_says_why_not() {
        let sent = json!({"reflow2/view_graph_ids": []});
        let sent = sent.as_object();
        let undeclared = CallerRule::Undeclared;
        assert_eq!(facts_hosted(&gateway(), sent).hub_not_served, None);
        assert_eq!(
            facts_hosted(&undeclared, sent).hub_not_served,
            Some(
                "it declares no trusted gateway and no bearer gate, so nothing trusted handed it the view (the same \
                 admission as a cross-design read)"
            )
        );
        assert_eq!(
            facts_on_own_machine(sent).hub_not_served,
            Some("it holds one design, not a registry of many, so it has no members to reach")
        );
        assert_eq!(facts_hosted(&undeclared, None).hub_not_served, None);
        assert_eq!(facts_on_own_machine(None).hub_not_served, None);
        // And the list of tools is a hub's exactly where one is served.
        assert!(is_a_hub(&gateway(), sent) && !is_a_hub(&gateway(), None));
        assert!(!is_a_hub(&undeclared, sent));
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

    /// One find, made as a call makes it: on a thread that may wait. The id of the design found, let go at once.
    #[cfg(feature = "rocksdb")]
    async fn found(
        finder: &Arc<Finder<crate::AsItRuns>>,
        id: &str,
        by: Option<Instant>,
    ) -> Result<String, NotFound> {
        let (finder, id) = (Arc::clone(finder), id.to_string());
        tokio::task::spawn_blocking(move || {
            hub::finder::Finder::find(&*finder, &id, by).map(|held| held.design().id())
        })
        .await
        .unwrap()
    }

    /// Interface 12, section 3, and interface 8, section 9, its first point as far as the finder goes: the readable
    /// list narrows what a call's finder opens. Of a hub's three members the caller may read two: those two are
    /// found, and the third is named as not readable, refused in reflow2's words, and never opened. With no list, or
    /// with no gateway, nothing is opened either.
    #[cfg(feature = "rocksdb")]
    #[tokio::test(flavor = "multi_thread")]
    async fn a_member_the_call_did_not_list_is_refused_and_never_opened() {
        use crate::designs::tests::{closed_and_removed, designs, made, scratch};
        use hub::finder::Finder as _;
        let root = scratch("finder");
        let here = made(&root, "here");
        let listed = made(&root, "listed");
        let second = made(&root, "second");
        let other = made(&root, "other");
        let d = designs(&root, 8, None);
        let for_call = |rule: &CallerRule, meta: Value| {
            Arc::new(Finder::for_call(
                &d,
                &here,
                rule,
                meta.as_object(),
                Stop::default(),
            ))
        };
        let finder = for_call(
            &gateway(),
            json!({
                "reflow2/writes_for": "who:ann",
                "reflow2/readable_graph_ids": [here, second, listed],
                "reflow2/view_graph_ids": [here, listed, other, second, listed],
            }),
        );
        assert!(finder.is_here(&here) && !finder.is_here(&listed));
        assert_eq!(
            found(&finder, &other, None).await.unwrap_err(),
            NotFound::NotHere(format!(
                "REFUSED: design {other} is not in the set of designs the host handed over on this call \
                 (_meta[\"reflow2/readable_graph_ids\"]), so it was not read. Whether a design by that id is here, \
                 and what it holds, is not said."
            ))
        );
        // A design that does not exist and one the caller may not read are answered alike (interface 8, rule 2).
        let nowhere = "ffffffffffffffff";
        assert_eq!(
            found(&finder, nowhere, None).await.unwrap_err(),
            NotFound::NotHere(
                found(&finder, &other, None)
                    .await
                    .unwrap_err()
                    .words()
                    .replace(&other, nowhere)
            )
        );
        // The members: those the call may read, in the order the gateway named them and once each, the hub itself
        // left out; and those it may not.
        assert_eq!(
            finder.members(),
            Some(Members {
                hub: here.clone(),
                named: vec![listed.clone(), other.clone(), second.clone()],
                readable: vec![listed.clone(), second.clone()],
                not_readable: vec![other.clone()],
            })
        );
        assert_eq!(d.opens(), 0, "nothing was opened to answer any of these");
        // The two it may read are opened when asked for; the third is still not.
        assert_eq!(found(&finder, &listed, None).await.unwrap(), listed);
        assert_eq!(found(&finder, &second, None).await.unwrap(), second);
        assert_eq!(d.opens(), 2);
        // One listed and not here is said to be not served here.
        assert_eq!(
            found(
                &for_call(&gateway(), json!({"reflow2/readable_graph_ids": [nowhere]})),
                nowhere,
                None
            )
            .await
            .unwrap_err(),
            NotFound::NotHere(format!(
                "design {nowhere} is in the set the host handed over, but no design by that id is served here."
            ))
        );
        // With no list, nothing is read, and the call came to no hub.
        let none = for_call(&gateway(), json!({}));
        assert!(
            found(&none, &other, None)
                .await
                .unwrap_err()
                .words()
                .starts_with(&format!(
                    "REFUSED: design {other} was not read — this call carried no \
                     _meta[\"reflow2/readable_graph_ids\"]"
                ))
        );
        assert_eq!(none.members(), None);
        // A hub whose list of members is empty is a hub still.
        assert_eq!(
            for_call(&gateway(), json!({"reflow2/view_graph_ids": []})).members(),
            Some(Members {
                hub: here.clone(),
                ..Members::default()
            })
        );
        // A list in the wrong shape is a list with nothing in it.
        let wrong = for_call(
            &gateway(),
            json!({"reflow2/readable_graph_ids": listed.clone()}),
        );
        assert!(
            found(&wrong, &listed, None)
                .await
                .unwrap_err()
                .words()
                .contains("is not in the set of designs the host handed over")
        );
        // With no gateway, no other design is reached, whatever the call lists.
        let undeclared = for_call(
            &CallerRule::Undeclared,
            json!({"reflow2/readable_graph_ids": [other], "reflow2/view_graph_ids": [other]}),
        );
        assert!(
            found(&undeclared, &other, None)
                .await
                .unwrap_err()
                .words()
                .starts_with(&format!(
                    "REFUSED: design {other} was not read. A second design is read by graph_id only through a host \
                     that establishes who is calling"
                ))
        );
        assert_eq!(undeclared.members(), None);
        assert_eq!(d.opens(), 2, "nothing more was opened");
        closed_and_removed(&d, &root).await;
    }

    /// Interface 8, rule 7: a found design is held until its answer is dropped, and then it is not. At a limit of two
    /// open designs, with the hub and one member held, another member cannot be opened now; once the first is let go
    /// it is.
    #[cfg(feature = "rocksdb")]
    #[tokio::test(flavor = "multi_thread")]
    async fn a_found_design_is_held_until_it_is_let_go_and_a_hub_needs_one_place_for_its_members() {
        use crate::designs::tests::{closed_and_removed, designs, made, scratch};
        let root = scratch("finder-held");
        let here = made(&root, "here");
        let one = made(&root, "one");
        let two = made(&root, "two");
        let d = designs(&root, 2, None);
        let hub = d.hold(&here).await.unwrap();
        let meta = json!({"reflow2/readable_graph_ids": [one, two]});
        let finder = Finder::for_call(&d, &here, &gateway(), meta.as_object(), Stop::default());
        let (first, second) = (one.clone(), two.clone());
        tokio::task::spawn_blocking(move || {
            use hub::finder::Finder as _;
            let held = finder.find(&first, None).unwrap();
            let busy = finder.find(&second, None).unwrap_err();
            assert!(
                matches!(&busy, NotFound::NotNow(why) if why.starts_with(&format!(
                    "design {second} could not be read right now: this server holds its limit of 2 open design(s)"
                ))),
                "{busy:?}"
            );
            assert_eq!(held.design().id(), first, "and the one held is still open");
            drop(held);
            assert_eq!(finder.find(&second, None).unwrap().design().id(), second);
        })
        .await
        .unwrap();
        drop(hub);
        closed_and_removed(&d, &root).await;
    }

    /// Interface 8, rules 5 and 7: a call that waits for a design to open waits no longer than its clock, and no
    /// longer than it is wanted; and one whose clock has ended, or that was stopped, opens nothing. The design is
    /// kept from opening by the gate a close of it holds, so nothing here is a race: once the gate is let go the same
    /// find gives the design.
    #[cfg(feature = "rocksdb")]
    #[tokio::test(flavor = "multi_thread")]
    async fn a_find_waits_no_longer_than_the_calls_clock_or_its_stop_signal() {
        use crate::designs::tests::{
            being_closed, closed_and_removed, designs, made, open_again, scratch,
        };
        let root = scratch("finder-waits");
        let here = made(&root, "here");
        let one = made(&root, "one");
        let d = designs(&root, 8, None);
        let meta = json!({"reflow2/readable_graph_ids": [one]});
        let stop = Stop::default();
        let finder = Arc::new(Finder::for_call(
            &d,
            &here,
            &gateway(),
            meta.as_object(),
            stop.clone(),
        ));
        let spent = Some(Instant::now());
        assert!(matches!(
            found(&finder, &one, spent).await,
            Err(NotFound::NotInTime(_))
        ));
        assert_eq!(d.open_count().await, 0, "it took no place");

        let gate = being_closed(&d, &one);
        let soon = Some(Instant::now() + Duration::from_millis(100));
        assert_eq!(
            found(&finder, &one, soon).await.unwrap_err(),
            NotFound::NotInTime(format!(
                "design {one} was not open when the call's time ran out."
            ))
        );
        let waiting = {
            let (finder, one) = (Arc::clone(&finder), one.clone());
            tokio::spawn(async move { found(&finder, &one, None).await })
        };
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(!waiting.is_finished(), "with no clock it waits");
        stop.raise();
        assert_eq!(
            waiting.await.unwrap().unwrap_err(),
            NotFound::NotNow(format!(
                "design {one} could not be read right now: the call was stopped before it was open."
            ))
        );
        assert_eq!(d.opens(), 0, "the gate held each open back");

        // The gate let go, another call's find gives the design, and with its clock not ended.
        open_again(&d, &one, gate);
        let next = Arc::new(Finder::for_call(
            &d,
            &here,
            &gateway(),
            meta.as_object(),
            Stop::default(),
        ));
        let later = Some(Instant::now() + Duration::from_secs(60));
        assert_eq!(found(&next, &one, later).await.unwrap(), one);
        assert_eq!(d.opens(), 1);
        closed_and_removed(&d, &root).await;
    }

    /// Interface 7, section 3, and interface 9, rules 6 and 7: what a tool of `hub` is handed is the call's own
    /// finder, giving read views. The view is of the design found, holds it open, and carries the call's stop
    /// signal, which a view taken from the design bare does not.
    #[cfg(feature = "rocksdb")]
    #[tokio::test(flavor = "multi_thread")]
    async fn a_tool_of_hub_is_handed_read_views_held_and_stopped_with_the_call() {
        use crate::designs::tests::{closed_and_removed, designs, made, scratch};
        use hub::finder::Finder as _;
        let root = scratch("finder-views");
        let here = made(&root, "here");
        let one = made(&root, "one");
        let d = designs(&root, 1, None);
        let written = d.hold(&one).await.unwrap();
        let program = callpath::Program::new(callpath::VERSION).unwrap();
        let answer = program
            .run_call(
                written.design(),
                "add_requirement",
                json!({"id": "req:pump", "name": "Pump start", "statement": "The pump starts within two seconds."})
                    .as_object()
                    .cloned(),
                &hosted(false, &gateway()),
                &CallFacts::nobody_named(),
                &callpath::session::Counts::default(),
            )
            .unwrap();
        assert_ne!(answer.is_error, Some(true), "{answer:?}");
        written.design().search().wait_confirmed().unwrap();

        let meta = json!({"reflow2/readable_graph_ids": [here, one], "reflow2/view_graph_ids": [here, one]});
        let facts: CallFacts = super::facts_hosted(&gateway(), meta.as_object());
        let finder = Finder::for_call(&d, &here, &gateway(), meta.as_object(), facts.stop.clone());
        let facts = facts.with_finder(Arc::new(finder));
        let d = tokio::task::spawn_blocking(move || {
            let others = facts.others();
            assert!(others.is_here(&here) && !others.is_here(&one));
            assert_eq!(
                others.members().unwrap().readable,
                std::slice::from_ref(&one)
            );
            let held = others.find(&one, None).unwrap();
            // The other design's record is read through the view, found by its own index.
            let hits = |view| {
                written
                    .design()
                    .search()
                    .search(view, "pump", None, 10, None)
                    .unwrap()
                    .hits
                    .len()
            };
            assert_eq!(hits(held.design()), 1);
            let bare = written.design().design().view();
            assert!(!held.design().is_stopped());
            facts.stop.raise();
            assert!(held.design().is_stopped());
            assert!(!bare.is_stopped(), "a view taken bare is not");
            drop(bare);
            // Held by the view alone: at a limit of one open design, no other opens until the view is let go.
            drop(written);
            let next = Finder::for_call(&d, &here, &gateway(), meta.as_object(), Stop::default());
            assert!(matches!(next.find(&here, None), Err(NotFound::NotNow(_))));
            drop(held);
            assert_eq!(next.find(&here, None).unwrap().design().id(), here);
            d
        })
        .await
        .unwrap();
        closed_and_removed(&d, &root).await;
    }

    /// On a person's own machine a call's metadata gives its finder nothing, whatever the caller lists: what it finds
    /// there is what the design itself pins (`exports.rs`), which nobody can add to from a call.
    #[test]
    fn on_a_persons_own_machine_what_a_caller_lists_gives_the_finder_nothing() {
        let meta = json!({
            "reflow2/readable_graph_ids": ["0123456789abcdef"],
            "reflow2/view_graph_ids": ["0123456789abcdef"],
        });
        let facts = facts_on_own_machine(meta.as_object());
        assert_eq!(facts.finder.members(), None);
        assert!(facts.finder.pins().is_none() && facts.finder.exports().is_none());
        assert!(matches!(
            facts.finder.find("0123456789abcdef", None),
            Err(NotFound::NotHere(_))
        ));
    }

    /// Why nobody signs names the gateway where one was named, and how one is named where none was; and this program's
    /// own file is still the one it was started from.
    #[test]
    fn why_nobody_signs_is_said_by_what_the_program_was_started_with() {
        assert_eq!(gateway().gateway(), Some("flo2.io"));
        assert!(gateway().why_nobody_signs().contains("gateway `flo2.io`"));
        assert_eq!(CallerRule::Undeclared.gateway(), None);
        let nobody = CallerRule::Undeclared.why_nobody_signs();
        assert!(nobody.contains("--http-trusted-gateway <NAME>"));
        assert_ne!(program_replaced(), Some(true));
    }
}
