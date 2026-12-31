//! A defect is refused until it says whether its cause was looked for, on every way a finding is written, and one that says
//! nobody has looked is owed in `loop_status` until the steps are walked (the owner's word of 2026-12-28; interface 10,
//! sections 8 and 11; detailed design 6). Each call is made as the call path makes it. What an answer must hold is tested
//! beside the rule (`crates/kinds/src/finding.rs`), and which findings are owed on stand-ins
//! (`crates/checks/tests/a_cause_not_looked_for_is_owed.rs`).

use serde_json::{Value, json};
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

const FIELD: &str = "causes_not_looked_for";
const NOT_ASKED: &str =
    "A finding of a defect says whether its cause was looked for, and this one does not.";

fn design() -> Assembled {
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    let open = put_together(
        &store::Place::Memory,
        store,
        Some(("0123456789abcdef".into(), "a defect and its cause".into())),
    )
    .unwrap();
    let part = json!({"node_type": "Component", "id": "cmp:pump", "props": {"name": "The pump", "purpose": "It pumps."}});
    ask(&open, "create_node", part);
    open
}

fn ask(open: &Assembled, tool: &str, args: Value) -> Value {
    let answer = replay::call(open, tool, &args).answer;
    answer.unwrap_or_else(|words| panic!("{tool} {args}: {words}"))
}

fn refused(open: &Assembled, tool: &str, args: Value) -> String {
    match replay::call(open, tool, &args).answer {
        Ok(reply) => panic!("{tool} {args} was answered: {reply}"),
        Err(words) => words,
    }
}

fn walked() -> Value {
    let one = |what: &str, standing: &str| {
        json!({"candidate": what, "would_refute": "It turns freely by hand.",
        "came_back": "It did not turn.", "standing": standing})
    };
    json!({"looked_for": true, "candidates":
        [one("The bearing", "kept"), one("The motor", "refuted"), one("The gauge", "refuted")]})
}

#[test]
fn every_way_a_finding_is_written_asks_the_same() {
    let open = design();
    let props = json!({"subject_id": "cmp:pump", "statement": "It hums.", "fact_type": "defect"});
    let found = |answer: Option<Value>| {
        let mut args = props.clone();
        args["id"] = json!("fact:hum");
        if let Some(answer) = answer {
            args["root_cause"] = answer;
        }
        args
    };
    let node =
        |props: &Value| json!({"node_type": "TemporalFact", "id": "fact:hum", "props": props});
    for (tool, args) in [
        ("record_finding", found(None)),
        ("create_node", node(&props)),
        ("create_nodes", json!({"nodes": [node(&props)]})),
        (
            "create_nodes",
            json!({"nodes": [node(&props)], "check_only": true}),
        ),
    ] {
        let words = refused(&open, tool, args);
        assert!(words.contains(NOT_ASKED), "{tool}: {words}");
    }
    let mut no_answer = props.clone();
    no_answer["root_cause"] = json!("we looked");
    let words = refused(&open, "create_node", node(&no_answer));
    assert!(
        words.contains("is not an answer this program reads"),
        "{words}"
    );
    let gone = ask(&open, "get_node", json!({"id": "fact:hum"}));
    assert_eq!(gone["node"], Value::Null, "nothing was written");

    let mut answered = props.clone();
    answered["root_cause"] = json!(walked().to_string());
    ask(&open, "create_node", node(&answered));
    // Another field of it is changed without asking again.
    ask(
        &open,
        "create_nodes",
        json!({"nodes": [node(&json!({"valid_to": "2026-12-28"}))]}),
    );
}

#[test]
fn a_cause_nobody_looked_for_is_owed_until_the_steps_are_walked() {
    let open = design();
    let status = || ask(&open, "loop_status", json!({}));
    assert_eq!(status().get(FIELD), None);

    let args = json!({"id": "fact:hum", "subject_id": "cmp:pump", "statement": "It hums.", "fact_type": "defect",
        "root_cause": {"looked_for": false}});
    ask(&open, "record_finding", args);
    let reply = status();
    assert_eq!(reply["clean"], false);
    assert_eq!(reply[FIELD]["count"], 1);
    assert_eq!(
        reply[FIELD]["items"],
        json!([{"finding_id": "fact:hum", "subject_id": "cmp:pump"}])
    );

    // A repair may not say that it corrected the cause, and one that says it is a patch does not clear it.
    let fix = |repair: Value| {
        let mut args = json!({"id": "chg:quiet", "name": "The pump is quiet", "change_type": "defect_fix",
            "answers": [{"finding_id": "fact:hum"}]});
        args.as_object_mut()
            .unwrap()
            .extend(repair.as_object().unwrap().clone());
        args
    };
    let words = refused(
        &open,
        "add_change_event",
        fix(json!({"repair": "corrected_cause"})),
    );
    assert!(words.contains("cannot be said to be corrected"), "{words}");
    let patch = json!({"repair": "contained_symptom", "stands_in_for": "A new bearing."});
    ask(&open, "add_change_event", fix(patch));
    assert_eq!(status()[FIELD]["count"], 1);

    ask(
        &open,
        "record_finding",
        json!({"id": "fact:hum", "subject_id": "cmp:pump", "root_cause": walked()}),
    );
    assert_eq!(status().get(FIELD), None);
}

/// A finding that is no defect and says what a cause is is written, and asked by all three ways of writing one whether the
/// cause was looked for; once it says so it is asked no more, and one that says nobody looked is owed like any other.
#[test]
fn a_finding_that_states_a_cause_is_asked_by_every_way_it_is_written() {
    let open = design();
    let args = |id: &str| {
        json!({"id": id, "subject_id": "cmp:pump", "statement": "It hums. The cause is a dry bearing.",
            "fact_type": "finding"})
    };
    let mut props = args("fact:b");
    props.as_object_mut().unwrap().remove("id");
    let node = |id: &str| json!({"node_type": "TemporalFact", "id": id, "props": props});
    let mut plain = node("fact:plain");
    plain["props"]["statement"] = json!("It hums at 50 Hz.");
    let many = json!({"nodes": [node("fact:c"), plain, node("fact:d")]});
    for (tool, args, ids) in [
        ("record_finding", args("fact:a"), vec!["fact:a"]),
        ("create_node", node("fact:b"), vec!["fact:b"]),
        ("create_nodes", many, vec!["fact:c", "fact:d"]),
    ] {
        let reply = ask(&open, tool, args);
        let field = &reply["cause_stated"];
        let rows: Vec<Value> = ids
            .iter()
            .map(|id| json!({"node_id": id, "stated": "The cause is a dry bearing."}))
            .collect();
        assert_eq!(field["findings"], json!(rows), "{tool}: {reply}");
        assert_eq!(field["count"], ids.len());
        assert!(field["how"].as_str().unwrap().contains("`root-cause`"));
    }
    // Nothing is owed for what was only asked.
    assert!(ask(&open, "loop_status", json!({})).get(FIELD).is_none());

    // A revision that leaves the words alone is not asked again; nor is one that says whether the cause was looked for.
    let named = json!({"id": "fact:a", "subject_id": "cmp:pump", "name": "The pump hums"});
    let reply = ask(&open, "record_finding", named);
    assert!(reply.get("cause_stated").is_none(), "{reply}");
    let mut said = args("fact:e");
    said["root_cause"] = json!({"looked_for": false});
    let reply = ask(&open, "record_finding", said);
    assert!(reply.get("cause_stated").is_none(), "{reply}");
    let owed = ask(&open, "loop_status", json!({}));
    assert_eq!(owed[FIELD]["items"][0]["finding_id"], "fact:e", "{owed}");
}
