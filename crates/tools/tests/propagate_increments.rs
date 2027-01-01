//! What `propagate_from`'s reply says about the open increments its walk reaches: the field `increments_reached`,
//! with each call made as the call path makes it, the argument check and then the handler (interface 10, section
//! 11, "`propagate_from`: the reply field `increments_reached`"; detailed design 11, "An added field on the reply of
//! a tool that reads").
//!
//! reflow2 0.105.0 has no such field, so there is no answer of reflow2's to set it beside. What is held here is
//! flo2-core's own: the worked example of the interface, read out of the document so that the two cannot come to
//! differ; that the reply with the field taken off is the reply the same design gives with no open increment, for
//! the summary, the whole radius, a page of it and replies held to small sizes, and that each of those holds the
//! same field; and what holds no field. `reflow2_propagate.rs` holds that every reply reflow2 gave is still
//! answered as reflow2 answered it. The reading itself, made from the increments' side, and what it reads are held
//! on stand-ins in `crates/checks/tests/the_increments_a_radius_reaches.rs`.
//!
//! Since 2026-12-17 the ids that touch an open increment are kept by `views` and changed in place at each commit.
//! A test here holds that through the handler: after each write of a sequence, every reply of a design
//! that was asked after every write before is the reply of a design that was given the same writes and never asked.
//! The last test holds the same for the design network and the centrality measure, which rank the rows of every
//! reply and which `views` keeps through a write that leaves the network as it was (2026-12-17).

use std::path::PathBuf;
use std::time::Duration;

use graph::{Expect, Properties, Value as GraphValue, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session as Facts};
use tools::served_tool;
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/added.rs"]
mod added;
use added::{added_fields, without_added};

/// The design's id.
const DESIGN: &str = "0123456789abcdef";

const TOOL: &str = "propagate_from";

/// The field flo2-core adds to the tool's reply.
const FIELD: &str = "increments_reached";

fn fresh() -> Assembled {
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    put_together(
        &store::Place::Memory,
        store,
        Some((DESIGN.into(), "the radius".into())),
    )
    .unwrap()
}

/// A record put directly, with the text properties given.
fn put(open: &Assembled, record_type: &str, id: &str, pairs: &[(&str, &str)]) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    let properties: Properties = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
        .collect();
    batch
        .put_record(record_type, id, properties, Expect::Either)
        .unwrap();
    batch.commit().unwrap();
}

/// A link put directly, each end given with its type.
fn link(open: &Assembled, link_type: &str, from: (&str, &str), to: (&str, &str)) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    batch
        .put_link(link_type, from.0, from.1, to.0, to.1, Properties::new())
        .unwrap();
    batch.commit().unwrap();
}

/// An epoch's status set directly, everything else about the epoch left as it is.
fn set_status(open: &Assembled, epoch: &str, status: &str) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    let set: Properties = [("status".to_string(), GraphValue::String(status.to_string()))]
        .into_iter()
        .collect();
    batch.change_record("DesignEpoch", epoch, set, &[]).unwrap();
    batch.commit().unwrap();
}

fn given<'a>(
    open: &'a Assembled,
    identity: &'a graph::Identity,
    args: Map<String, Value>,
    budget_chars: Option<u64>,
) -> Given<'a> {
    Given {
        args,
        design: identity,
        views: open.views(),
        search: open.search(),
        budget_chars,
        files: Files::Served,
        today: "2026-12-16".into(),
        transport: Transport::Session,
        session: Facts::default(),
    }
}

/// One call of a tool that writes, made as the call path makes it and committed: the argument check, then the
/// handler in a batch of its own. A write that is not answered with a reply fails the test.
fn write(open: &Assembled, tool: &str, args: &Value) {
    let mut args: Map<String, Value> = args.as_object().cloned().expect("arguments");
    let entry = captured_entry(tool).unwrap_or_else(|| panic!("no tool `{tool}`"));
    let violations = check(&entry.input_schema, &args);
    assert!(
        violations.is_empty(),
        "{}",
        refusal(tool, &violations, Transport::Session)
    );
    args.remove("echo");
    let identity = open.design().identity();
    let given = given(open, &identity, args, None);
    let Handler::Writes(handler) = served_tool(tool).unwrap().handler else {
        panic!("`{tool}` does not write in a batch of the call path's");
    };
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    match handler(&given, &mut batch) {
        Answer::Reply(Reply::Data(_)) => {
            batch.commit().unwrap();
        }
        other => panic!("`{tool}` was not answered with a reply: {other:?}"),
    }
}

/// One call of `propagate_from`, as the call path makes it: the argument check, `budget_chars` handed over beside
/// the arguments, then the handler. The reply, or the words of a refusal or a failure.
fn ask(open: &Assembled, args: &Value) -> Result<Value, String> {
    let mut args: Map<String, Value> = args.as_object().cloned().expect("arguments");
    let entry = captured_entry(TOOL).unwrap();
    let violations = check(&entry.input_schema, &args);
    if !violations.is_empty() {
        return Err(refusal(TOOL, &violations, Transport::Session));
    }
    let budget_chars = args.remove("budget_chars").and_then(|v| v.as_u64());
    let identity = open.design().identity();
    let given = given(open, &identity, args, budget_chars);
    let Handler::ReadsCarried(handler) = served_tool(TOOL).unwrap().handler else {
        panic!("propagate_from reads");
    };
    match handler(&given, &open.design().view(), None) {
        Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
        Answer::Refusal(w)
        | Answer::BadArguments(w)
        | Answer::BadArgumentsWithData(w, _)
        | Answer::NotAllowed(w)
        | Answer::Failure(w) => Err(w),
        other => panic!("{other:?}"),
    }
}

/// A call that is answered with a reply.
fn reply(open: &Assembled, args: Value) -> Value {
    ask(open, &args).unwrap_or_else(|words| panic!("{args}: {words}"))
}

/// The field of a call's reply; null when the reply holds none.
fn field(open: &Assembled, args: Value) -> Value {
    reply(open, args)[FIELD].clone()
}

/// The field as it reads when it names these increments, each an id and a name, over a radius of this many records.
fn names(increments: &[(&str, &str)], records: usize) -> Value {
    let items: Vec<Value> = increments
        .iter()
        .map(|(id, name)| json!({"epoch_id": id, "name": name}))
        .collect();
    json!({"count": items.len(), "items": items, "records_in_radius": records})
}

// =================================================================================================================
// The document
// =================================================================================================================

/// The part of interface 10 under a heading, up to the next heading of its level.
fn under(heading: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md");
    let document =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let heading = format!("\n### {heading}\n");
    let part = &document[document
        .find(&heading)
        .unwrap_or_else(|| panic!("interface 10 has no heading {heading:?}"))
        + heading.len()..];
    part[..part.find("\n### ").unwrap_or(part.len())].to_string()
}

/// The fenced blocks of one kind in a text, each without its fence.
fn blocks<'a>(text: &'a str, kind: &str) -> Vec<&'a str> {
    let fence = format!("```{kind}\n");
    text.split(fence.as_str())
        .skip(1)
        .map(|rest| rest.split("\n```").next().unwrap())
        .collect()
}

const THE_FIELD: &str = "`propagate_from`: the reply field `increments_reached`";
const THE_EXAMPLE: &str = "**A worked example.**";

/// The worked example: the writes made first, each a tool and its arguments, and the calls of `propagate_from`,
/// each its arguments and the `increments_reached` its reply holds.
struct Example {
    writes: Vec<(String, Value)>,
    calls: Vec<(Value, Value)>,
}

fn the_worked_example() -> Example {
    let part = under(THE_FIELD);
    let part = &part[part
        .find(THE_EXAMPLE)
        .expect("interface 10 gives a worked example")..];
    let lists: Vec<Vec<Value>> = blocks(part, "json")
        .into_iter()
        .map(|block| {
            serde_json::from_str(block)
                .unwrap_or_else(|e| panic!("the worked example is not a JSON list: {e}"))
        })
        .collect();
    assert_eq!(
        lists.len(),
        2,
        "the worked example is a list of writes and a list of calls"
    );
    let writes = lists[0]
        .iter()
        .map(|w| {
            let keys: Vec<&String> = w.as_object().unwrap().keys().collect();
            assert_eq!(keys, ["arguments", "tool"]);
            (
                w["tool"].as_str().unwrap().to_string(),
                w["arguments"].clone(),
            )
        })
        .collect();
    let calls = lists[1]
        .iter()
        .map(|c| {
            let keys: Vec<&String> = c.as_object().unwrap().keys().collect();
            assert_eq!(keys, ["arguments", FIELD]);
            (c["arguments"].clone(), c[FIELD].clone())
        })
        .collect();
    Example { writes, calls }
}

/// The design the worked example of `plan_epoch` found: three capabilities and a requirement, and no epoch.
fn found_by_the_plan_example() -> Assembled {
    let open = fresh();
    for id in [
        "cap:store-opens",
        "cap:record-is-written",
        "cap:record-is-read",
    ] {
        put(
            &open,
            "Capability",
            id,
            &[("name", id), ("description", id)],
        );
    }
    put(
        &open,
        "Requirement",
        "req:nothing-is-lost",
        &[
            ("name", "req:nothing-is-lost"),
            ("statement", "req:nothing-is-lost"),
        ],
    );
    open
}

/// The design the worked example of `plan_epoch` left: the same, with the increment the example's call plans, read
/// out of the same document.
fn left_by_the_plan_example() -> Assembled {
    let open = found_by_the_plan_example();
    let part = under("`plan_epoch`: the reply field `plan`");
    let part = &part[part.find(THE_EXAMPLE).unwrap()..];
    let planned: Value = serde_json::from_str(blocks(part, "json")[0]).unwrap();
    write(&open, "plan_epoch", &planned);
    open
}

/// The design the worked example's calls are made on: the one `plan_epoch`'s example left, and the example's own
/// writes.
fn of_the_example() -> Assembled {
    let open = left_by_the_plan_example();
    for (tool, arguments) in the_worked_example().writes {
        write(&open, &tool, &arguments);
    }
    open
}

const FIRST: (&str, &str) = ("epoch:first-write", "A first write and read");
const SECOND: (&str, &str) = ("epoch:second", "Search");

#[test]
fn the_worked_example_of_the_interface_is_answered_field_for_field() {
    let Example { writes, calls } = the_worked_example();
    assert_eq!(
        (writes.len(), calls.len()),
        (5, 7),
        "the worked example is five writes and seven calls"
    );
    // Before any increment was planned the first call is answered with no such field.
    let before = found_by_the_plan_example();
    let answered = reply(&before, calls[0].0.clone());
    assert!(answered.get(FIELD).is_none(), "{answered}");
    assert_eq!(answered["total_impacted"], json!(0));

    let open = of_the_example();
    for (at, (arguments, increments)) in calls.iter().enumerate() {
        assert_eq!(
            &field(&open, arguments.clone()),
            increments,
            "call {}, {arguments}: flo2-core (left) and interface 10, section 11 (right)",
            at + 1
        );
    }
    // What the example says of each reply beside its field: the fourth walk stops one link short of the increment's
    // own record and counts it, with the capability the requirement needs, as beyond its depth; the fifth is walked
    // from what the change CHANGED; the sixth names its seed as one no record holds; the seventh withholds rows.
    let fourth = reply(&open, calls[3].0.clone());
    assert_eq!(fourth["total_impacted"], json!(1));
    assert_eq!(fourth["truncated_beyond_depth"], json!(2));
    let fifth = reply(&open, calls[4].0.clone());
    assert_eq!(
        fifth["seeded_by_change"],
        json!("chg:a-record-is-written-in-one-commit")
    );
    assert_eq!(fifth["seeds"], json!(["cap:record-is-written"]));
    let sixth = reply(&open, calls[5].0.clone());
    assert_eq!(sixth["unknown_seeds"], json!(["cap:nowhere"]));
    let seventh = reply(&open, calls[6].0.clone());
    assert_eq!(seventh["budget"]["applied"], json!(true), "{seventh}");
    assert_eq!(
        seventh["budget"]["lists_shortened"][0]["path"],
        json!("impacted")
    );
}

// =================================================================================================================
// The reply less the field
// =================================================================================================================

/// Calls of every shape a reply has: the summary, the whole radius, a page of it, each held to its usual size and
/// to small ones; depths; several seeds, one no record holds and a change event among them; a change asked alone.
fn calls_of_every_shape() -> Vec<Value> {
    let mut calls: Vec<Value> = the_worked_example()
        .calls
        .into_iter()
        .map(|(arguments, _)| arguments)
        .collect();
    for seeds in [
        json!(["cap:record-is-read"]),
        json!(["cap:store-opens", "req:an-answer-comes-within-a-second"]),
        json!([
            "cap:nowhere",
            "req:a-report-is-dated",
            "cap:a-write-is-one-commit"
        ]),
        json!([
            "chg:a-record-is-written-in-one-commit",
            "req:a-report-is-dated"
        ]),
        json!(["chg:a-record-is-written-in-one-commit"]),
    ] {
        for shape in [
            json!({}),
            json!({"budget_chars": 400}),
            json!({"full": true}),
            json!({"full": true, "offset": 2}),
            json!({"full": true, "budget_chars": 700}),
            json!({"full": true, "offset": 1, "budget_chars": 900}),
            json!({"max_depth": 0}),
            json!({"max_depth": 1, "full": true}),
            json!({"max_depth": 2}),
        ] {
            let mut call = shape;
            call["seed_ids"] = seeds.clone();
            calls.push(call);
        }
    }
    calls
}

#[test]
fn the_reply_less_the_field_is_the_reply_of_the_same_design_with_no_open_increment() {
    let open = of_the_example();
    // The same design, with both increments read as arrived: nothing else about it differs.
    let arrived = of_the_example();
    set_status(&arrived, FIRST.0, "arrived");
    set_status(&arrived, SECOND.0, "arrived");
    let calls = calls_of_every_shape();
    assert_eq!(calls.len(), 7 + 5 * 9);
    let (mut withheld, mut paged) = (0, 0);
    for call in &calls {
        let with = reply(&open, call.clone());
        let without = reply(&arrived, call.clone());
        // The field holds its three members and no other, whatever the call and the size its reply is held to.
        let members: Vec<&String> = with[FIELD]
            .as_object()
            .unwrap_or_else(|| panic!("{call}: {with}"))
            .keys()
            .collect();
        assert_eq!(
            members,
            ["count", "items", "records_in_radius"],
            "{call}: {with}"
        );
        assert!(
            without.get(FIELD).is_none(),
            "{call}: no open increment, and the reply holds the field"
        );
        assert_eq!(
            without_added(TOOL, with.clone()),
            without_added(TOOL, without.clone()),
            "{call}: the reply less the field (left) and the reply of the design with no open increment (right)"
        );
        // The field is the one thing the open increments put on this tool's reply: its other added fields, what the change is
        // to keep within and what it could not be looked from, stand on both or on neither.
        assert_eq!(
            with.as_object().unwrap().len(),
            without.as_object().unwrap().len() + 1
        );
        if without["budget"]["applied"] == json!(true) {
            withheld += 1;
        }
        if without["impacted_page"].is_object() {
            paged += 1;
        }
    }
    assert!(withheld >= 5, "{withheld} replies withheld rows");
    assert!(
        paged >= 15,
        "{paged} replies were a page of the whole radius"
    );
    assert_eq!(
        added_fields()
            .iter()
            .filter(|(tool, _, _)| tool == TOOL)
            .map(|(_, field, _)| field.as_str())
            .collect::<Vec<_>>(),
        [FIELD, "works_within", "did_not_look"]
    );
}

#[test]
fn the_field_is_the_same_whatever_the_reply_shows_of_the_walk() {
    let open = of_the_example();
    for (seeds, increments) in [
        (json!(["cap:record-is-read"]), names(&[FIRST], 6)),
        (
            json!(["cap:store-opens", "req:an-answer-comes-within-a-second"]),
            names(&[FIRST, SECOND], 8),
        ),
        (json!(["req:a-report-is-dated"]), names(&[], 1)),
    ] {
        for shape in [
            json!({}),
            json!({"budget_chars": 0}),
            json!({"budget_chars": 300}),
            json!({"full": true}),
            json!({"full": true, "budget_chars": 300}),
            json!({"full": true, "offset": 1}),
            json!({"full": true, "offset": 3, "budget_chars": 600}),
            json!({"full": true, "offset": 500}),
        ] {
            let mut call = shape;
            call["seed_ids"] = seeds.clone();
            assert_eq!(field(&open, call.clone()), increments, "{call}");
        }
    }
    // A reply held to nothing still says the whole radius was read: the rows are withheld and the field is whole.
    let held = reply(
        &open,
        json!({"seed_ids": ["cap:record-is-read"], "full": true, "budget_chars": 300}),
    );
    assert!(
        held["impacted"].as_array().unwrap().len() < 5,
        "rows were withheld: {held}"
    );
    assert_eq!(held[FIELD]["records_in_radius"], json!(6));
}

// =================================================================================================================
// What holds no field
// =================================================================================================================

#[test]
fn a_refusal_and_a_reply_that_holds_no_walk_hold_no_field() {
    let open = of_the_example();
    // The tool's three refusals, each in reflow2's words.
    for (call, says) in [
        (json!({}), "name the `seed_ids` to walk from"),
        (
            json!({"seed_ids": ["cap:record-is-read"], "arriving_from": "aaaaaaaaaaaaaaaa"}),
            "pass `seed_ids` OR `arriving_from`, not both",
        ),
        (
            json!({"seed_ids": ["cap:record-is-read"], "offset": 1}),
            "`offset` pages `impacted`",
        ),
    ] {
        let words = ask(&open, &call).expect_err("refused");
        assert!(words.contains(says), "{call}: {words}");
        assert!(!words.contains(FIELD), "{words}");
    }
    // A change carried on from a design this one's pins give no way in from: nothing was walked.
    let nowhere = reply(&open, json!({"arriving_from": "aaaaaaaaaaaaaaaa"}));
    assert_eq!(nowhere["arrived"], json!(false));
    assert!(nowhere.get(FIELD).is_none(), "{nowhere}");
}

#[test]
fn a_change_carried_on_from_another_design_names_the_increments_it_reaches() {
    let open = of_the_example();
    // This design's pin of one of its parts, which a step of the first increment requires.
    put(
        &open,
        "Resource",
        "res:the-part",
        &[
            ("name", "The part"),
            ("resource_type", "design-dependency"),
            ("dependency_graph_id", "bbbbbbbbbbbbbbbb"),
            ("member_relation", "part_of"),
        ],
    );
    link(
        &open,
        "REQUIRES_RESOURCE",
        ("Capability", "cap:record-is-read"),
        ("Resource", "res:the-part"),
    );
    let arrived = reply(&open, json!({"arriving_from": "bbbbbbbbbbbbbbbb"}));
    assert_eq!(arrived["arrived"], json!(true));
    assert_eq!(arrived["seeds"], json!(["cap:record-is-read"]));
    assert_eq!(arrived[FIELD]["count"], json!(1));
    assert_eq!(arrived[FIELD]["items"], names(&[FIRST], 0)["items"]);
    // The same from a design nothing here names: no walk, and no field.
    let not_arrived = reply(&open, json!({"arriving_from": "cccccccccccccccc"}));
    assert_eq!(not_arrived["arrived"], json!(false));
    assert!(not_arrived.get(FIELD).is_none());
}

// =================================================================================================================
// The depth a walk was held to: an increment is named though the walk stopped short of its record
// =================================================================================================================

#[test]
fn a_record_and_a_file_at_the_last_depth_name_an_increment_the_walk_did_not_reach() {
    let open = fresh();
    write(
        &open,
        "add_capability",
        &json!({"id": "cap:stamps", "name": "Stamps a letter",
                "description": "Puts a stamp on each letter as it leaves."}),
    );
    write(
        &open,
        "plan_epoch",
        &json!({"id": "epoch:one", "name": "The first increment", "epoch_type": "milestone", "sequence": 10,
                "steps": [{"item_id": "cap:stamps"}]}),
    );
    // A second open increment that nothing is scheduled for, so that no walk finds every open increment.
    write(
        &open,
        "plan_epoch",
        &json!({"id": "epoch:two", "name": "The second increment", "epoch_type": "milestone", "sequence": 20}),
    );
    write(
        &open,
        "add_artifact",
        &json!({"id": "art:stamper", "name": "src/stamper.rs", "location": "src/stamper.rs", "checksum": "aa"}),
    );
    write(
        &open,
        "realizes",
        &json!({"artifact_id": "art:stamper", "target_id": "cap:stamps"}),
    );
    // A part that depends on the file, one link from it.
    put(
        &open,
        "Component",
        "cmp:desk",
        &[("name", "The desk"), ("purpose", "Holds the stamper.")],
    );
    link(
        &open,
        "DEPENDS_ON",
        ("Component", "cmp:desk"),
        ("Artifact", "art:stamper"),
    );
    let one = [("epoch:one", "The first increment")];
    let reached = |call: Value| -> Vec<String> {
        let mut ids: Vec<String> = reply(&open, call)["impacted"]
            .as_array()
            .expect("the whole radius was asked")
            .iter()
            .map(|row| row["node_id"].as_str().unwrap().to_string())
            .collect();
        ids.sort();
        ids
    };

    // The file at the last depth: the walk from the part is held to one link and ends at the file, so neither the
    // function the file realizes nor the increment is in the radius, and the increment is named all the same.
    let call = json!({"seed_ids": ["cmp:desk"], "max_depth": 1, "full": true});
    assert_eq!(reached(call.clone()), ["art:stamper"]);
    assert_eq!(field(&open, call), names(&one, 2));
    // With no link walked, the file as the seed is at the last depth itself; the part delivers nothing.
    assert_eq!(
        field(&open, json!({"seed_ids": ["art:stamper"], "max_depth": 0})),
        names(&one, 1)
    );
    assert_eq!(
        field(&open, json!({"seed_ids": ["cmp:desk"], "max_depth": 0})),
        names(&[], 1)
    );
    // A record at the last depth that is scheduled for the increment: the function, one link from the file. The
    // increment's own record is one link further and is counted as beyond the depth.
    let call = json!({"seed_ids": ["art:stamper"], "max_depth": 1, "full": true});
    assert_eq!(reached(call.clone()), ["cap:stamps", "cmp:desk"]);
    assert_eq!(
        reply(&open, call.clone())["truncated_beyond_depth"],
        json!(1)
    );
    assert_eq!(field(&open, call), names(&one, 3));
    // One link further the increment's own record is in the radius, and it is named as before.
    let call = json!({"seed_ids": ["art:stamper"], "max_depth": 2, "full": true});
    assert_eq!(
        reached(call.clone()),
        ["cap:stamps", "cmp:desk", "epoch:one"]
    );
    assert_eq!(field(&open, call), names(&one, 4));
    // The second increment is reached by nothing, and its own record as a seed names it.
    assert_eq!(
        field(&open, json!({"seed_ids": ["epoch:two", "cmp:desk"]})),
        names(
            &[
                ("epoch:one", "The first increment"),
                ("epoch:two", "The second increment")
            ],
            5
        )
    );
}

#[test]
fn an_increment_is_named_with_its_name_cut_as_a_recorded_change_names_it() {
    let open = fresh();
    let long = "An increment whose name runs well past the seventy-six characters that a list of increments shows";
    write(
        &open,
        "add_requirement",
        &json!({"id": "req:stamped", "name": "A letter is stamped",
                "statement": "Every letter leaves the office with a stamp."}),
    );
    write(
        &open,
        "plan_epoch",
        &json!({"id": "epoch:long", "name": long, "epoch_type": "milestone", "sequence": 10,
                "steps": [{"item_id": "req:stamped"}]}),
    );
    let increments = field(&open, json!({"seed_ids": ["req:stamped"]}));
    let item = &increments["items"][0];
    assert_eq!(item["epoch_id"], json!("epoch:long"));
    assert_eq!(item["name_cut"], json!(true));
    let name = item["name"].as_str().unwrap();
    assert!(name.ends_with('…') && name.chars().count() <= 77, "{name}");
    assert!(long.starts_with(name.trim_end_matches('…')));
    assert_eq!(item.as_object().unwrap().len(), 3);
    // A name that was not cut has no `name_cut` beside it.
    let open = of_the_example();
    let increments = field(&open, json!({"seed_ids": ["cap:record-is-read"]}));
    assert_eq!(increments["items"][0].as_object().unwrap().len(), 2);
}

// =================================================================================================================
// The ids that touch an open increment are kept from one call to the next, and each write changes them in place
// =================================================================================================================

/// One write of the sequence below, made on a design.
type Write = Box<dyn Fn(&Assembled)>;

/// A write made directly: links deleted, then a record deleted, in one commit.
fn take_out(open: &Assembled, links: &[(&str, &str, &str)], record: Option<(&str, &str)>) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    for (link_type, from, to) in links {
        batch
            .delete_link(link_type, from, to)
            .unwrap_or_else(|e| panic!("{link_type} {from} {to}: {e}"));
    }
    if let Some((record_type, id)) = record {
        batch.delete_record(record_type, id).unwrap();
    }
    batch.commit().unwrap();
}

/// Kept and changed in place, the ids answer what ids read fresh answer. One design is asked every call after every
/// write, so from the first call each open increment's ids are held and each later write changes them in place.
/// After each write a second design is given the same writes with no call between them, so its ids are read fresh
/// for its one round of calls. Every reply of the first is the reply of the second, whole. The writes are the kinds
/// that change what touches an increment: items scheduled and taken out of a plan, what satisfies, realizes and
/// verifies them made and deleted, an increment closed, opened again and deleted, a plan of an increment not yet
/// asked about; and writes that change none of it.
#[test]
fn after_each_write_the_replies_of_a_design_asked_all_along_are_those_of_one_never_asked() {
    fn tool(name: &'static str, args: Value) -> Write {
        Box::new(move |open| write(open, name, &args))
    }
    fn record(record_type: &'static str, id: &'static str, second: &'static str) -> Write {
        Box::new(move |open| put(open, record_type, id, &[("name", id), (second, id)]))
    }
    fn linked(
        link_type: &'static str,
        from: (&'static str, &'static str),
        to: (&'static str, &'static str),
    ) -> Write {
        Box::new(move |open| link(open, link_type, from, to))
    }
    fn unlinked(link_type: &'static str, from: &'static str, to: &'static str) -> Write {
        Box::new(move |open| take_out(open, &[(link_type, from, to)], None))
    }
    fn status(epoch: &'static str, status: &'static str) -> Write {
        Box::new(move |open| set_status(open, epoch, status))
    }
    // An increment's plan put on the record as it stands, which an item may then be taken out of: a change
    // recorded against the increment, filed in an increment of its own that has arrived.
    fn on_the_record(epoch: &'static str, n: u32) -> Write {
        Box::new(move |open| {
            let past = format!("epoch:past-{n}");
            put(
                open,
                "DesignEpoch",
                &past,
                &[("name", "An increment that arrived"), ("status", "arrived")],
            );
            let args = json!({"epoch_id": past, "change_event_id": format!("chg:plan-{n}"),
                              "name": "The plan changes", "target_type": "DesignEpoch", "target_id": epoch,
                              "change_type": "scope_change", "action": "modified"});
            write(open, "snapshot_before_change", &args);
        })
    }
    let writes: Vec<Write> = vec![
        record("Requirement", "req:sorts", "statement"),
        record("Requirement", "req:weighs", "statement"),
        tool(
            "add_capability",
            json!({"id": "cap:stamps", "name": "Stamps a letter",
                   "description": "Puts a stamp on each letter as it leaves."}),
        ),
        tool(
            "plan_epoch",
            json!({"id": "epoch:one", "name": "The first increment", "epoch_type": "milestone", "sequence": 10,
                   "steps": [{"item_id": "req:sorts"}]}),
        ),
        tool(
            "plan_epoch",
            json!({"id": "epoch:two", "name": "The second increment", "epoch_type": "milestone",
                   "sequence": 20}),
        ),
        // What satisfies a scheduled item, and a file that realizes that.
        linked(
            "SATISFIES",
            ("Capability", "cap:stamps"),
            ("Requirement", "req:sorts"),
        ),
        tool(
            "add_artifact",
            json!({"id": "art:stamper", "name": "src/stamper.rs", "location": "src/stamper.rs",
                   "checksum": "aa"}),
        ),
        tool(
            "realizes",
            json!({"artifact_id": "art:stamper", "target_id": "cap:stamps"}),
        ),
        // A write that changes nothing an increment's plan is made of.
        record("Component", "cmp:desk", "purpose"),
        linked(
            "DEPENDS_ON",
            ("Component", "cmp:desk"),
            ("Artifact", "art:stamper"),
        ),
        // A check that verifies a requirement not yet scheduled, and then the requirement scheduled: the whole
        // chain behind it comes in at once.
        record("Verification", "ver:scale", "name"),
        linked(
            "VERIFIES",
            ("Verification", "ver:scale"),
            ("Requirement", "req:weighs"),
        ),
        linked(
            "SCHEDULED_FOR",
            ("Requirement", "req:weighs"),
            ("DesignEpoch", "epoch:two"),
        ),
        // The same item scheduled for both, and taken out of one: it still touches the other.
        linked(
            "SCHEDULED_FOR",
            ("Requirement", "req:weighs"),
            ("DesignEpoch", "epoch:one"),
        ),
        on_the_record("epoch:two", 1),
        unlinked("SCHEDULED_FOR", "req:weighs", "epoch:two"),
        // What satisfies is taken away, and the file behind it no longer touches.
        unlinked("SATISFIES", "cap:stamps", "req:sorts"),
        linked(
            "SATISFIES",
            ("Capability", "cap:stamps"),
            ("Requirement", "req:weighs"),
        ),
        // The first increment closes, its plan changes while it is closed, and it opens again.
        status("epoch:one", "arrived"),
        linked(
            "SCHEDULED_FOR",
            ("Capability", "cap:stamps"),
            ("DesignEpoch", "epoch:one"),
        ),
        on_the_record("epoch:one", 2),
        unlinked("SCHEDULED_FOR", "req:sorts", "epoch:one"),
        status("epoch:one", "planned"),
        // A scheduled item is deleted with its links, and the second increment is deleted.
        on_the_record("epoch:one", 3),
        Box::new(|open| {
            take_out(
                open,
                &[
                    ("SCHEDULED_FOR", "req:weighs", "epoch:one"),
                    ("VERIFIES", "ver:scale", "req:weighs"),
                    ("SATISFIES", "cap:stamps", "req:weighs"),
                ],
                Some(("Requirement", "req:weighs")),
            )
        }),
        Box::new(|open| take_out(open, &[], Some(("DesignEpoch", "epoch:two")))),
        linked(
            "SCHEDULED_FOR",
            ("Requirement", "req:sorts"),
            ("DesignEpoch", "epoch:one"),
        ),
    ];
    let calls = [
        json!({"seed_ids": ["art:stamper"], "max_depth": 0}),
        json!({"seed_ids": ["ver:scale"], "max_depth": 0}),
        json!({"seed_ids": ["cap:stamps"], "max_depth": 0}),
        json!({"seed_ids": ["req:sorts", "req:weighs"], "max_depth": 0}),
        json!({"seed_ids": ["cmp:desk"], "max_depth": 1, "full": true}),
        json!({"seed_ids": ["cmp:desk"]}),
    ];
    let asked_all_along = fresh();
    let mut fields: Vec<Value> = Vec::new();
    let (mut compared, mut changed) = (0, 0);
    let mut last: Vec<Value> = Vec::new();
    for upto in 0..writes.len() {
        writes[upto](&asked_all_along);
        let never_asked = fresh();
        for write in &writes[..=upto] {
            write(&never_asked);
        }
        // A call that names a record not yet made is refused, by both in the same words.
        let held: Vec<Result<Value, String>> = calls
            .iter()
            .map(|call| ask(&asked_all_along, call))
            .collect();
        let anew: Vec<Result<Value, String>> =
            calls.iter().map(|call| ask(&never_asked, call)).collect();
        assert_eq!(held, anew, "after write {upto}");
        let now: Vec<Value> = held
            .iter()
            .map(|reply| reply.as_ref().map_or(Value::Null, |r| r[FIELD].clone()))
            .collect();
        compared += now.iter().filter(|field| !field.is_null()).count();
        if !last.is_empty() && now != last {
            changed += 1;
        }
        for field in &now {
            if !field.is_null() && !fields.contains(field) {
                fields.push(field.clone());
            }
        }
        last = now;
    }
    // The sequence is of the kind that tells: most writes changed what some call was told, the calls were told many
    // different things, and the design asked all along built each increment's ids only when it had none: once for
    // each increment's first ask, and once more for the one that closed and opened again.
    let builds = asked_all_along.views().builds(views::Derived::ChainedTo);
    println!(
        "  replies compared that hold the field: {compared}; writes after which a field changed: {changed} of \
         {}; different fields: {}; builds of the ids in the design asked all along: {builds}",
        writes.len(),
        fields.len()
    );
    assert!(compared > 80, "{compared}");
    assert!(changed > 10, "{changed}");
    assert!(fields.len() > 8, "{}", fields.len());
    assert_eq!(builds, 3);
}

/// How many rows of a reply hold a centrality above nothing.
fn scored(reply: &Value) -> usize {
    match reply {
        Value::Object(map) => map
            .iter()
            .map(|(key, value)| match value.as_f64() {
                Some(score) if key == "centrality" => usize::from(score > 0.0),
                _ => scored(value),
            })
            .sum(),
        Value::Array(rows) => rows.iter().map(scored).sum(),
        _ => 0,
    }
}

/// The design network and the centrality measure are kept through a write that leaves the network as it was, and
/// built again after one that changes it (detailed design 4, section 3). One design is asked every call after
/// every write, so it holds both from its first call on. After each write a second design is given the same writes
/// with no call between them, so it works both out fresh for its one round of calls. Every reply of the first is
/// the reply of the second, whole, the centrality of every row with it. And the first design built the network and
/// the measure again after exactly the writes that changed the network: two records made neighbours or no longer
/// neighbours, and a record of the network made or deleted. It kept both through an item scheduled for an
/// increment, a second link between two neighbours and its deletion, a link to a review record, a record the
/// network leaves out, a link that does not couple, and a record changed.
#[test]
fn after_each_write_the_network_and_the_measure_kept_answer_as_those_worked_out_fresh() {
    fn tool(name: &'static str, args: Value) -> Write {
        Box::new(move |open| write(open, name, &args))
    }
    fn record(
        record_type: &'static str,
        id: &'static str,
        rest: &'static [(&'static str, &'static str)],
    ) -> Write {
        Box::new(move |open| {
            let mut pairs = vec![("name", id)];
            pairs.extend_from_slice(rest);
            put(open, record_type, id, &pairs)
        })
    }
    fn linked(
        link_type: &'static str,
        from: (&'static str, &'static str),
        to: (&'static str, &'static str),
    ) -> Write {
        Box::new(move |open| link(open, link_type, from, to))
    }
    fn unlinked(link_type: &'static str, from: &'static str, to: &'static str) -> Write {
        Box::new(move |open| take_out(open, &[(link_type, from, to)], None))
    }
    const REQ: &str = "Requirement";
    const CAP: &str = "Capability";
    const DEC: &str = "Decision";
    const DECIDED: [(&str, &str); 3] = [
        ("name", "A rule"),
        ("decision", "It is so."),
        ("status", "proposed"),
    ];
    // Two functions that satisfy three requirements between them, a fourth requirement that depends on one of
    // them, a decision, the decision an acknowledgement writes, and an open increment.
    let begin = |open: &Assembled| {
        for id in ["req:a", "req:b", "req:c", "req:d"] {
            put(open, REQ, id, &[("name", id), ("statement", id)]);
        }
        for id in ["cap:x", "cap:y"] {
            put(open, CAP, id, &[("name", id), ("description", id)]);
        }
        for id in ["dec:rule", "decision:ack:one"] {
            put(open, DEC, id, &DECIDED);
        }
        put(
            open,
            "DesignEpoch",
            "epoch:one",
            &[("name", "The first increment"), ("status", "planned")],
        );
        link(open, "SATISFIES", (CAP, "cap:x"), (REQ, "req:a"));
        link(open, "SATISFIES", (CAP, "cap:x"), (REQ, "req:b"));
        link(open, "SATISFIES", (CAP, "cap:y"), (REQ, "req:b"));
        link(open, "DEPENDS_ON", (REQ, "req:c"), (REQ, "req:b"));
    };
    // Each write, and whether it changes the network.
    let writes: Vec<(Write, bool)> = vec![
        // An item scheduled for an increment, directly and by the tool: the link ends at a record the network
        // leaves out.
        (
            linked(
                "SCHEDULED_FOR",
                (REQ, "req:a"),
                ("DesignEpoch", "epoch:one"),
            ),
            false,
        ),
        (
            tool(
                "draw_edges",
                json!({"edges": [{"tool": "schedule_for",
                                  "arguments": {"item_id": "req:b", "target_id": "epoch:one"}}]}),
            ),
            false,
        ),
        // A second link between two neighbours, of another type, and a third the other way; then each deleted.
        // The two stay neighbours until the last goes, and are joined again after.
        (linked("DEPENDS_ON", (CAP, "cap:x"), (REQ, "req:a")), false),
        (linked("DEPENDS_ON", (REQ, "req:a"), (CAP, "cap:x")), false),
        (unlinked("SATISFIES", "cap:x", "req:a"), false),
        (unlinked("DEPENDS_ON", "cap:x", "req:a"), false),
        (unlinked("DEPENDS_ON", "req:a", "cap:x"), true),
        (linked("SATISFIES", (CAP, "cap:x"), (REQ, "req:a")), true),
        // A link to a review record, a review record made, a record of a type the network leaves out made, a
        // link that does not couple, and a record changed.
        (
            linked("GOVERNED_BY", (REQ, "req:a"), (DEC, "decision:ack:one")),
            false,
        ),
        (record(DEC, "decision:ack:two", &DECIDED[1..]), false),
        (
            record("DesignEpoch", "epoch:two", &[("status", "arrived")]),
            false,
        ),
        (
            linked("OBSOLETES", (DEC, "dec:rule"), (REQ, "req:d")),
            false,
        ),
        (
            record(REQ, "req:d", &[("statement", "It reads otherwise.")]),
            false,
        ),
        // Two records made neighbours, a record of the network made, a link to a decision that is one, a link
        // deleted that was the only one, and a record of the network deleted.
        (linked("DEPENDS_ON", (REQ, "req:c"), (REQ, "req:d")), true),
        (
            record(REQ, "req:e", &[("statement", "A fifth need.")]),
            true,
        ),
        (
            linked("GOVERNED_BY", (REQ, "req:d"), (DEC, "dec:rule")),
            true,
        ),
        (unlinked("DEPENDS_ON", "req:c", "req:d"), true),
        (
            Box::new(|open| take_out(open, &[], Some(("Requirement", "req:e")))),
            true,
        ),
        // The increment closes: a record the network leaves out, changed.
        (
            Box::new(|open| set_status(open, "epoch:one", "arrived")),
            false,
        ),
    ];
    let calls = [
        json!({"seed_ids": ["req:a"]}),
        json!({"seed_ids": ["cap:y"], "max_depth": 2, "full": true}),
        json!({"seed_ids": ["req:c", "req:d"], "max_depth": 1, "full": true}),
        json!({"seed_ids": ["dec:rule"], "full": true}),
    ];
    let asked_all_along = fresh();
    begin(&asked_all_along);
    for call in &calls {
        reply(&asked_all_along, call.clone());
    }
    let built = |open: &Assembled| {
        (
            open.views().builds(views::Derived::Network),
            open.views().builds(views::Derived::Centrality),
        )
    };
    assert_eq!(built(&asked_all_along), (1, 1));
    let (mut compared, mut rows_scored, mut kept, mut again) = (0, 0, 0, 0);
    let mut different: Vec<Value> = Vec::new();
    for upto in 0..writes.len() {
        let before = built(&asked_all_along);
        (writes[upto].0)(&asked_all_along);
        let never_asked = fresh();
        begin(&never_asked);
        for (write, _) in &writes[..=upto] {
            write(&never_asked);
        }
        let held: Vec<Value> = calls
            .iter()
            .map(|call| reply(&asked_all_along, call.clone()))
            .collect();
        let anew: Vec<Value> = calls
            .iter()
            .map(|call| reply(&never_asked, call.clone()))
            .collect();
        assert_eq!(held, anew, "after write {upto}");
        assert_eq!(built(&never_asked), (1, 1));
        let changes = u64::from(writes[upto].1);
        assert_eq!(
            built(&asked_all_along),
            (before.0 + changes, before.1 + changes),
            "after write {upto}: the network and the measure are built again exactly when the write changed the \
             network"
        );
        again += changes;
        kept += 1 - changes;
        compared += held.len();
        rows_scored += held.iter().map(scored).sum::<usize>();
        for reply in held {
            if !different.contains(&reply) {
                different.push(reply);
            }
        }
    }
    // The sequence is of the kind that tells: the measure ranks rows in the replies compared, the replies differ
    // from one write to another, and both paths ran.
    println!(
        "  replies compared, whole: {compared}; rows in them with a centrality above nothing: {rows_scored}; \
         different replies: {}; writes that kept the network and the measure: {kept}; writes after which both \
         were built again: {again}",
        different.len()
    );
    assert_eq!((kept, again), (12, 7));
    assert!(rows_scored > 40, "{rows_scored}");
    assert!(different.len() > 20, "{}", different.len());
}
