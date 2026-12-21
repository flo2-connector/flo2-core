//! `claim_region` and `release_claim`, beside reflow2 0.105.0's, on the same designs (build 7 of 8, step 6), and
//! `mint_seat` as reflow2 answers it once both are served.
//!
//! `captured/claims.json` holds two designs reflow2 made in memory on 2026-12-21, each exported before any call,
//! its reply or refusal to every call made on it, in order, and the CLAIMS links the design held after the last:
//!
//! - claims: a seat minted first; a claim with every default, made under the session's own seat; one with a seat, a
//!   note, a time and a depth; the same seed claimed again, which replaces the claim; a depth of nought; a seat of
//!   another machine, of this machine and this process, of this machine and a process that is not running, of a
//!   process that is not a number, of one part, and padded with spaces; the whole record asked for; and claims
//!   released, released again, and released by another contributor than the one who made them;
//! - refusals: an empty seat and one of spaces; a Contributor that is not there, a display name one or two
//!   Contributors share, and an actor's id; a seed that is not there; an argument missing, one not taken, and a
//!   depth below nought or in words; a seed that is the Contributor; and releases of what is not there.
//!
//! reflow2 was named `box-a` (its `HOSTNAME`), so no machine's name is in the capture. Where its process's number
//! appears the capture says `<pid>`, and where the seat it made for its session appears, `<session seat>`; here
//! they are this process's number and this session's own seat, which the call path makes once for each connection.
//!
//! Every reply, every refusal and every link must be reflow2's, but for the differences named in interface 10,
//! section 8, which [`refusal_here`] applies to reflow2's side: a Contributor that is not there is said to be
//! recorded first, where reflow2 says to call `add_contributor`, which flo2-core does not keep. `mint_seat`'s reply
//! is reflow2's, its block of hints included, its seat aside, which is new at each call.

use graph::Reader as _;
use serde_json::{Value, json};
use tools::served::Session;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{call_in, captured, design_named, difference, masked, said_as_here, with_the_hints};

const CAPTURED: &str = include_str!("captured/claims.json");

/// The machine reflow2 was named when it was captured.
const MACHINE: &str = "box-a";

/// This session's own seat: this machine, this process, and a mint.
fn own_seat() -> String {
    format!("{MACHINE}:{}:0000beef", std::process::id())
}

/// A session as reflow2's was: on `box-a`, a process that serves exactly this session, with a seat of its own.
fn session() -> Session {
    Session {
        machine: MACHINE.into(),
        serves_many: false,
        own_seat: Some(own_seat()),
        ..Session::default()
    }
}

/// The capture's stand-ins made this run's: reflow2's process is this one, and its session's seat this session's.
fn here(v: &Value) -> Value {
    match v {
        Value::String(s) => Value::String(
            s.replace("<pid>", &std::process::id().to_string())
                .replace("<session seat>", &own_seat()),
        ),
        Value::Array(items) => Value::Array(items.iter().map(here).collect()),
        Value::Object(map) => {
            Value::Object(map.iter().map(|(k, v)| (k.clone(), here(v))).collect())
        }
        other => other.clone(),
    }
}

/// reflow2's refusal as flo2-core says it (interface 10, section 8): its version, what every write takes, and a
/// Contributor to record first, where reflow2 says to call `add_contributor`.
fn refusal_here(words: &str) -> String {
    const CALL: &str = "CALL `add_contributor` FIRST with id '";
    let said = said_as_here(words);
    let Some(at) = said.find(CALL) else {
        return said;
    };
    let rest = &said[at + CALL.len()..];
    let id = &rest[..rest.find('\'').expect("the id is quoted")];
    said.replace(
        &format!("{CALL}{id}', then claim again."),
        &format!("RECORD the Contributor '{id}' FIRST, then claim again."),
    )
}

/// A link as reflow2's export gives it.
fn link_as_exported(link: graph::Link) -> Value {
    json!({
        "edge_type": link.link_type,
        "from_id": link.from,
        "properties": link.properties,
        "to_id": link.to,
    })
}

#[test]
fn claim_region_and_release_claim_answer_as_reflow2_does() {
    let file = captured(CAPTURED);
    let mut differences = Vec::new();
    let mut compared = 0;
    for d in file["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = design_named(&file, name);
        for c in d["calls"].as_array().unwrap() {
            let (tool, label) = (c["tool"].as_str().unwrap(), c["label"].as_str().unwrap());
            let args = here(&c["args"]);
            let place = format!("{name} / {label}");
            let got = call_in(&open, tool, &args, session());
            match (&got.answer, c.get("reply"), c.get("refused")) {
                (Ok(ours), Some(theirs), None) => {
                    let mut ours = masked(with_the_hints(tool, &args, ours.clone()));
                    if tool == "mint_seat" {
                        let seat = ours["seat"].as_str().unwrap_or_default().to_string();
                        assert!(
                            seat.starts_with(&format!("{MACHINE}:{}:", std::process::id())),
                            "{seat}"
                        );
                        ours["seat"] = json!("<minted>");
                    }
                    if let Some(found) = difference(&ours, &here(theirs), &place) {
                        differences.push(found);
                    }
                }
                (Err(ours), None, Some(theirs)) => {
                    let theirs = refusal_here(theirs.as_str().unwrap());
                    if *ours != theirs {
                        differences
                            .push(format!("{place}:\n  ours   {ours:?}\n  theirs {theirs:?}"));
                    }
                    assert!(!got.committed, "{place}: a refusal wrote");
                }
                (ours, _, _) => differences.push(format!("{place}: ours {ours:?}, theirs {c}")),
            }
            compared += 1;
        }
        // Each claim as the design holds it after the last call: a CLAIMS link with reflow2's properties.
        let view = open.design().view();
        let mut ours = Vec::new();
        for node in d["export"]["nodes"].as_array().unwrap() {
            if node["node_type"] == "Contributor" {
                let id = node["node_id"].as_str().unwrap();
                for link in view.links_out(id, Some("CLAIMS")).unwrap() {
                    ours.push(link_as_exported(link.unwrap()));
                }
            }
        }
        let mut theirs: Vec<Value> = d["links_after"]
            .as_array()
            .unwrap()
            .iter()
            .map(here)
            .collect();
        let key = |l: &Value| (l["from_id"].to_string(), l["to_id"].to_string());
        ours.sort_by_key(key);
        theirs.sort_by_key(key);
        if let Some(found) = difference(
            &json!(ours),
            &json!(theirs),
            &format!("{name} / the claims after"),
        ) {
            differences.push(found);
        }
    }
    assert_eq!(compared, 33, "every captured call is made");
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// A claim's reply holds no hint, as reflow2's holds none; a seat minted points to `claim_region` as its next call.
#[test]
fn a_claim_offers_no_hint_and_a_seat_points_to_claim_region() {
    let file = captured(CAPTURED);
    let open = design_named(&file, "claims");
    let claimed = call_in(
        &open,
        "claim_region",
        &json!({"contributor_id": "who:alice", "seed_id": "req:a"}),
        session(),
    );
    let reply = with_the_hints("claim_region", &json!({}), claimed.answer.unwrap());
    assert!(reply.get("cues").is_none(), "{reply}");
    let minted = call_in(&open, "mint_seat", &json!({}), session());
    let reply = with_the_hints("mint_seat", &json!({}), minted.answer.unwrap());
    assert_eq!(
        reply["cues"]["items"],
        json!([{"call": "claim_region", "cue": "carry_it/claim_region", "type": "next_call"}])
    );
}

/// The claim carries the seat passed, else this session's own, as in reflow2: the seat a gateway names for the
/// caller names no claim's owner. A call that stands alone with no seat passed is refused in reflow2's words, and
/// nothing is written.
#[test]
fn a_claim_carries_the_seat_passed_else_the_sessions_own_and_never_the_gateways() {
    let file = captured(CAPTURED);
    let open = design_named(&file, "claims");
    let claim = json!({"contributor_id": "who:alice", "seed_id": "req:a"});
    let named = call_in(
        &open,
        "claim_region",
        &claim,
        Session {
            seat: Some("gateway-seat-1".into()),
            ..session()
        },
    );
    let reply = named.answer.unwrap();
    assert_eq!(
        (&reply["seat"], &reply["liveness"]),
        (&json!(own_seat()), &json!("live"))
    );
    let passed = call_in(
        &open,
        "claim_region",
        &json!({"contributor_id": "who:alice", "seed_id": "req:a", "seat": "agent-7"}),
        Session {
            seat: Some("gateway-seat-1".into()),
            ..session()
        },
    );
    assert_eq!(passed.answer.unwrap()["seat"], "agent-7");
    let own = call_in(&open, "claim_region", &claim, session());
    let reply = own.answer.unwrap();
    assert_eq!(
        (&reply["seat"], &reply["liveness"]),
        (&json!(own_seat()), &json!("live"))
    );
    let alone = call_in(
        &open,
        "claim_region",
        &claim,
        Session {
            seat: Some("gateway-seat-1".into()),
            own_seat: None,
            ..session()
        },
    );
    let words = alone.answer.unwrap_err();
    assert!(
        words.starts_with(
            "this request negotiated MCP 2026-07-28, where the transport has no sessions:"
        ),
        "{words}"
    );
    assert!(!alone.committed);
}

/// On a process that serves other sessions too, a seat of this process that is not the session's own and that it
/// did not make for a connection reads `unknown`, as reflow2 reads a seat it handed out and does not hold; the
/// session's own reads `live`; another connection's reads as the register says.
#[test]
fn a_seat_this_process_handed_out_reads_unknown_where_it_serves_many() {
    let file = captured(CAPTURED);
    let open = design_named(&file, "claims");
    let shared = || Session {
        serves_many: true,
        ..session()
    };
    let handed_out = format!("{MACHINE}:{}:0a1b2c3d", std::process::id());
    let claimed = call_in(
        &open,
        "claim_region",
        &json!({"contributor_id": "who:bob", "seed_id": "req:d", "seat": &handed_out}),
        shared(),
    );
    assert_eq!(claimed.answer.unwrap()["liveness"], "unknown");
    let own = call_in(
        &open,
        "claim_region",
        &json!({"contributor_id": "who:bob", "seed_id": "req:a"}),
        shared(),
    );
    assert_eq!(own.answer.unwrap()["liveness"], "live");
    // A seat this process made for another connection is read from the call path's register: `live` while that
    // connection lasts, `gone` after.
    let registered = |held: fn(&str) -> Option<bool>| {
        let claimed = call_in(
            &open,
            "claim_region",
            &json!({"contributor_id": "who:bob", "seed_id": "req:d", "seat": &handed_out}),
            Session {
                seat_held: held,
                ..shared()
            },
        );
        claimed.answer.unwrap()["liveness"].clone()
    };
    assert_eq!(registered(|_| Some(true)), "live");
    assert_eq!(registered(|_| Some(false)), "gone");
}
