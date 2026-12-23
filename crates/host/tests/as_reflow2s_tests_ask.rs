//! What reflow2 0.105.0's own server tests ask of the kept tools that no capture holds, asked of the program itself
//! (build 8 of 8, step 7): a call and a reply each longer than any a capture keeps; that a refused call changes nothing,
//! whichever tool refuses it; that behind the gateway no call signs in the name of anyone but its caller; and who is told
//! that a decision is a question for the owner. Every other test of reflow2's is sorted, with what holds it here, in
//! `reflow2-0.105.0/server-tests.tsv` (`reflow2s_tests_are_sorted.rs`).

#![cfg(feature = "rocksdb")]

use std::collections::BTreeSet;

use serde_json::{Value, json};

#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;
use a_client::{AtAddress, Folder, GATEWAY, Hosted, Session, make};

#[path = "../../tools/tests/shared/captures.rs"]
#[allow(dead_code)]
mod captures;
use captures::Captured;

/// The designs whose calls were captured to be refused as well as answered (`captured/thin_tools.json`).
fn asked() -> Vec<Captured> {
    let designs = captures::all().into_iter();
    let asked = designs.filter(|d| d.capture == "thin_tools" && !d.read_only);
    asked.collect()
}

fn refused(answer: &Value) -> bool {
    answer.get("error").is_some() || answer["result"]["isError"] == json!(true)
}

/// reflow2's `a_session_on_a_design_answers_a_request_longer_than_16_mib` and
/// `a_call_longer_than_rmcps_line_bound_is_answered_both_ways`: rmcp's own reader takes a line of at most 16 MiB and
/// drops a longer one with no answer, so a program that used it as it comes would leave the caller waiting. A write whose
/// line is longer is answered, and so is the read that gives it back whole; the session then goes on.
#[test]
fn a_request_and_a_reply_longer_than_16_mib_are_answered() {
    let folder = Folder::new("long");
    let mut session = Session::start(&folder.0, &["--graph-path", ".flo2/graph"]);
    let statement = "The wheel turns. ".repeat(17 * 1024 * 1024 / 17 + 1);
    assert!(statement.len() > 16 * 1024 * 1024);
    let made = session.call(
        "create_node",
        &json!({"node_type": "Requirement", "id": "req:long", "props": {"name": "Long", "statement": &statement}}),
        None,
    );
    let reply = &made["result"]["structuredContent"];
    assert_eq!(reply["node_id"], "req:long", "{}", shortened(&made));
    let read = session.call("export_graph", &json!({}), None);
    let nodes = &read["result"]["structuredContent"]["nodes"];
    assert!(
        nodes[0]["properties"]["statement"] == json!(statement),
        "{}",
        shortened(&read)
    );
    let after = session.call("get_node", &json!({"id": "req:none"}), None);
    assert_eq!(after["result"]["structuredContent"]["node"], Value::Null);
    session.stop();
}

/// The start of an answer, for a message when it is not the one expected.
fn shortened(answer: &Value) -> String {
    answer.to_string().chars().take(600).collect()
}

/// reflow2's `every_write_tool_stores_nothing_when_it_refuses`: every captured call of `thin_tools.json`, among them each
/// tool's refusals, and the design read after each one that is refused.
#[test]
fn no_refused_call_changes_the_design() {
    let mut refusing = BTreeSet::new();
    let mut refusals = 0;
    for (n, design) in asked().iter().enumerate() {
        let folder = Folder::new(&format!("refused {n}"));
        let mut session = Session::start(&folder.0, &["--graph-path", ".flo2/graph"]);
        if let Some(export) = &design.export {
            let taken = session.call("import_graph", &json!({"document": export}), None);
            assert!(!refused(&taken), "{}: {}", design.name, shortened(&taken));
        }
        let holds = |session: &mut Session| {
            let read = session.call("export_graph", &json!({}), None);
            let read = &read["result"]["structuredContent"];
            assert!(read["nodes"].is_array(), "{}", shortened(read));
            (read["nodes"].clone(), read["edges"].clone())
        };
        let mut before = holds(&mut session);
        for call in &design.calls {
            let tool = call.call["tool"].as_str().unwrap();
            let answer = session.call(tool, &call.call["args"], None);
            let after = holds(&mut session);
            if refused(&answer) {
                let label = &call.label;
                assert!(
                    before == after,
                    "{} / {label}: refused, and the design changed",
                    design.name
                );
                refusing.insert(tool.to_string());
                refusals += 1;
            }
            before = after;
        }
        session.stop();
    }
    // A walk that refuses nothing holds nothing.
    assert!(
        refusing.len() > 60 && refusals > 300,
        "{refusals} calls refused, of {} tools: {refusing:?}",
        refusing.len()
    );
}

/// The signatures a design holds: who, and on what.
fn signatures(session: &mut AtAddress, meta: &Value) -> BTreeSet<(String, String)> {
    let read = session.call("export_graph", &json!({}), Some(meta));
    let edges = read["result"]["structuredContent"]["edges"]
        .as_array()
        .cloned();
    let edges = edges
        .unwrap_or_else(|| panic!("{}", shortened(&read)))
        .into_iter();
    let signed = edges.filter(|edge| edge["edge_type"] == "AUTHORED_BY");
    let end = |edge: &Value, name: &str| edge[name].as_str().unwrap().to_string();
    signed
        .map(|edge| (end(&edge, "to_id"), end(&edge, "from_id")))
        .collect()
}

/// The people a call names to sign for.
fn signers(args: &Value, found: &mut BTreeSet<String>) {
    match args {
        Value::Object(map) => {
            for (name, value) in map {
                let signs = [
                    "approver",
                    "answered_by",
                    "sender",
                    "author",
                    "contributor_id",
                ]
                .contains(&name.as_str());
                match value.as_str() {
                    Some(who) if signs && who.starts_with("who:") => drop(found.insert(who.into())),
                    _ => signers(value, found),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| signers(item, found)),
        _ => {}
    }
}

/// reflow2's `every_served_writer_writes_only_the_callers_own_signature`: each captured call that names a person to sign
/// for, but those of reflow2's own tests, is made behind the gateway by someone else, who has a signature to give. No signature but the caller's own is
/// written, and a call refused for it changes nothing. The call is then made as the person's own, as it was captured.
#[test]
fn no_call_writes_a_signature_in_the_name_of_anyone_but_its_caller() {
    const ELSE: &str = "who:someone-else";
    let folder = Folder::new("signs");
    let mut designs = captures::all();
    designs.retain(|design| {
        let mut named = BTreeSet::new();
        design
            .calls
            .iter()
            .for_each(|call| signers(&call.call["args"], &mut named));
        !named.is_empty()
            && !design.read_only
            && !["pins", "reflow2s_own_tests"].contains(&design.capture.as_str())
    });
    let id = |n: usize| format!("{:016x}", 0x1000 + n);
    for (n, design) in designs.iter().enumerate() {
        let mut document = design
            .export
            .clone()
            .unwrap_or(json!({"nodes": [], "edges": []}));
        document["graph_id"] = json!(id(n));
        let nodes = document["nodes"].as_array_mut().unwrap();
        nodes.push(json!({"node_type": "Contributor", "node_id": ELSE, "properties": {"name": "E", "kind": "person"}}));
        make(&folder.0, &n.to_string(), &document);
    }
    let hosted = Hosted::start(&folder.0, Some(GATEWAY));
    let mut refusing = BTreeSet::new();
    for (n, design) in designs.iter().enumerate() {
        let mut session = hosted.open(&id(n));
        let meta = |who: Option<&str>| {
            let mut meta = json!({"reflow2/seat": "seat-1", "reflow2/readable_graph_ids": [id(n)]});
            if let Some(who) = who {
                meta["reflow2/writes_for"] = json!(who);
            }
            meta
        };
        let own = |args: &Value| {
            let mut named = BTreeSet::new();
            signers(args, &mut named);
            named.pop_first()
        };
        for call in &design.calls {
            for (tool, args) in &call.before {
                session.call(tool, args, Some(&meta(own(args).as_deref())));
            }
            let (tool, args) = (call.call["tool"].as_str().unwrap(), &call.call["args"]);
            let own = own(args);
            if own.is_some() {
                let before = signatures(&mut session, &meta(None));
                let answer = session.call(tool, args, Some(&meta(Some(ELSE))));
                let after = signatures(&mut session, &meta(None));
                let new: Vec<_> = after
                    .difference(&before)
                    .filter(|(who, _)| who != ELSE)
                    .collect();
                assert!(
                    new.is_empty(),
                    "{} / {}: {tool}, called by {ELSE}, signed for {new:?}",
                    design.name,
                    call.label
                );
                if refused(&answer) && answer.to_string().contains(ELSE) {
                    assert_eq!(before, after, "{} / {}", design.name, call.label);
                    refusing.insert(tool.to_string());
                }
            }
            session.call(tool, args, Some(&meta(own.as_deref())));
        }
    }
    println!("refused as another's signature: {refusing:?}");
    // The tools that take a person's word.
    assert!(refusing.len() >= 10, "{refusing:?}");
}

/// reflow2's `behind_a_trusted_gateway_the_host_names_the_owner` and
/// `a_settling_cue_goes_to_whoever_can_give_the_word`: behind the gateway, whoever it names as an owner of the design is
/// offered the call that settles a decision, and anyone else is told it is a question for the owner. With no owner named
/// there, and on a program that trusts no gateway, the design's own record of its owner decides.
#[test]
fn who_can_give_the_word_is_offered_the_settling_call_and_anyone_else_the_question() {
    const OWNER: &str = "who:owner";
    const MEMBER: &str = "who:member";
    let folder = Folder::new("owners");
    let contributor = |id: &str| json!({"node_type": "Contributor", "node_id": id, "properties": {"name": id, "kind": "person"}});
    let project =
        json!({"node_type": "Project", "node_id": "proj:p", "properties": {"name": "Pump house"}});
    let owned =
        json!({"edge_type": "OWNED_BY", "from_id": "proj:p", "to_id": OWNER, "properties": {}});
    let id = |n: usize| format!("{:016x}", 0x1000 + n);
    for (n, edges) in [json!([]), json!([owned])].iter().enumerate() {
        let nodes = json!([contributor(OWNER), contributor(MEMBER), project]);
        let document = json!({"graph_id": id(n), "nodes": nodes, "edges": edges});
        make(&folder.0, &n.to_string(), &document);
    }
    let asks = |hosted: &Hosted,
                design: usize,
                decision: &str,
                who: &str,
                owners: Option<&[&str]>| {
        let mut meta = json!({
            "reflow2/seat": "seat-1", "reflow2/readable_graph_ids": [id(design)], "reflow2/writes_for": who,
        });
        if let Some(owners) = owners {
            meta["reflow2/design_owners"] = json!(owners);
        }
        let mut session = hosted.open(&id(design));
        let landed = json!({"id": decision, "name": "Which battery bank", "decision": "Lithium."});
        let edited = json!({"node_id": decision, "field": "decision", "new": "Lithium, no fan."});
        // Whether each is told it is a question for the owner; when not, the settling call is named.
        ["add_decision", "replace_text"].map(|tool| {
            let args = if tool == "add_decision" {
                &landed
            } else {
                &edited
            };
            let answer = session.call(tool, args, Some(&meta));
            let hint = answer["result"]["structuredContent"]["loop_hint"].as_str();
            let hint = hint
                .unwrap_or_else(|| panic!("{}", shortened(&answer)))
                .to_string();
            let question = hint.contains("question for the owner");
            assert_ne!(question, hint.contains("set_decision_status"), "{hint}");
            question
        })
    };
    let hosted = Hosted::start(&folder.0, Some(GATEWAY));
    let ask = |n, decision, who, owners| asks(&hosted, n, decision, who, owners);
    assert_eq!(ask(0, "dec:a", MEMBER, Some(&[OWNER])), [true, true]);
    assert_eq!(ask(0, "dec:b", OWNER, Some(&[OWNER])), [false, false]);
    assert_eq!(
        ask(0, "dec:c", MEMBER, Some(&[OWNER, MEMBER])),
        [false, false]
    );
    assert_eq!(
        ask(0, "dec:d", MEMBER, None),
        [false, false],
        "the design names no owner"
    );
    assert_eq!(
        ask(0, "dec:e", MEMBER, Some(&[])),
        [false, false],
        "nor does an empty list"
    );
    assert_eq!(
        ask(1, "dec:f", MEMBER, None),
        [true, true],
        "the design names its owner"
    );
    assert_eq!(ask(1, "dec:g", OWNER, None), [false, false]);
}
