//! A part is never read as the whole, through the served tools (the owner's word of 2026-12-23; interface 10, sections 8
//! and 11): the question a report asks, each answer to it and how it is written, what a write says that draws a link or
//! records a run, and what an increment's closing makes of it. Each call is made as the call path makes it.
//!
//! What each link decides is held on stand-ins, every report asked of each case, in
//! `crates/checks/tests/a_part_is_never_read_as_the_whole.rs`. That a design whose links all say how much they cover is
//! reported as reflow2 0.105.0 reports it is held on every recorded report, over the protocol, in
//! `crates/host/tests/the_acceptance_pass.rs`. Here it is also shown that the comparison with reflow2's recorded replies
//! reads the difference narrowly and can still fail (`shared/as_here.rs`).

use std::time::Duration;

use serde_json::{Value, json};
use tools::assemble::{Assembled, key_spaces, put_together};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{AsHere, Compared, SoFar};

#[path = "shared/captures.rs"]
#[allow(dead_code)]
mod captures;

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
        Some(("0123456789abcdef".into(), "a part and the whole".into())),
    )
    .unwrap()
}

/// One call that must be answered.
fn ask(open: &Assembled, tool: &str, args: Value) -> Value {
    let called = replay::call(open, tool, &args);
    called
        .answer
        .unwrap_or_else(|words| panic!("{tool} {args}: {words}"))
}

/// One item of `draw_edges`.
fn draw(open: &Assembled, tool: &str, arguments: Value) -> Value {
    let reply = ask(
        open,
        "draw_edges",
        json!({"edges": [{"tool": tool, "arguments": arguments}]}),
    );
    assert_eq!(reply["applied"], true, "{reply}");
    reply
}

/// The case that brought it: a need of any one of three pumps, and a trial of one of them. The function is drawn to the
/// need as somebody drew it, saying nothing of how much of it that is; both are scheduled for one increment.
fn three_pumps() -> Assembled {
    let open = fresh();
    let mut batch = open
        .design()
        .batch(
            Duration::from_secs(10),
            graph::WriterFacts::nobody("a test"),
        )
        .unwrap();
    batch
        .put_record(
            "Contributor",
            "who:ann",
            graph::props! {"name" => "Ann", "kind" => "person"},
            graph::Expect::New,
        )
        .unwrap();
    batch.commit().unwrap();
    ask(
        &open,
        "add_requirement",
        json!({"id": "req:any-pump", "name": "Any one pump can be taken out", "priority": "high",
               "statement": "Each of the three pumps can be taken out while the others run.",
               "status": "accepted", "approver": "who:ann"}),
    );
    ask(
        &open,
        "add_epoch",
        json!({"id": "epoch:pumps", "name": "The pumps", "epoch_type": "milestone", "sequence": 1, "status": "planned"}),
    );
    trial(&open, "one", None);
    for item in ["req:any-pump", "cap:one"] {
        draw(
            &open,
            "schedule_for",
            json!({"item_id": item, "target_id": "epoch:pumps"}),
        );
    }
    open
}

/// The function that takes pump `name` out, built, tried, and drawn to the need with this `coverage`. Answers
/// `add_capability`'s reply.
fn trial(open: &Assembled, name: &str, coverage: Option<&str>) -> Value {
    let id = format!("cap:{name}");
    let others = ["cap:one", "cap:two", "cap:three"].into_iter();
    let others: Vec<&str> = others.filter(|other| *other != id).collect();
    let mut args = json!({"id": id, "name": format!("Take pump {name} out"), "status": "realized",
        "description": format!("The valves about pump {name} close, and only that pump stands still."),
        "distinct_from": others,
        "satisfies": "req:any-pump"});
    if let Some(coverage) = coverage {
        args["coverage"] = json!(coverage);
    }
    let reply = ask(open, "add_capability", args);
    ask(
        open,
        "link_artifact",
        json!({"artifact_id": format!("art:{name}"), "target_id": id, "name": format!("{name}.dwg"),
               "location": format!("{name}.dwg"), "checksum": "sha256:aa"}),
    );
    ask(
        open,
        "add_verification",
        json!({"id": format!("ver:{name}"), "name": format!("Pump {name} is taken out"), "method": "test",
               "status": "passing", "verifies": [{"target_id": id}]}),
    );
    reply
}

const REPORTS: [&str; 5] = [
    "arrival_delta",
    "closure_report",
    "detect_gaps",
    "graph_report",
    "loop_status",
];

fn report(open: &Assembled, tool: &str) -> Value {
    let args = match tool {
        "arrival_delta" => json!({"target_id": "epoch:pumps"}),
        _ => json!({}),
    };
    ask(open, tool, args)
}

/// Whether the need reads delivered, by every report that says so.
fn delivered(open: &Assembled) -> bool {
    let arrival = report(open, "arrival_delta");
    let items = arrival["items"].as_array().unwrap();
    let done = |i: &&Value| i["outcome"] == "delivered";
    let in_all = items.iter().filter(done).count();
    let arrived = items
        .iter()
        .filter(done)
        .any(|i| i["item_id"] == "req:any-pump");
    let line = report(open, "graph_report");
    assert_eq!(line["delivery"]["delivered"], u64::from(arrived), "{line}");
    let status = report(open, "loop_status");
    let increment = &status["open_increments"]["increments"][0];
    assert_eq!(increment["delivered"], in_all, "{increment}");
    let done = increment["signals"].as_array().unwrap();
    assert_eq!(done.contains(&json!("done_but_not_closed")), arrived);
    let next = ask(open, "what_next", json!({}));
    assert_eq!(
        next["current_increment"]["delivered"].as_u64(),
        (!arrived).then_some(in_all as u64),
        "{next}"
    );
    arrived
}

/// The question is in every report, once, with what a person needs to answer it and how the answer is written; nothing of
/// reflow2's own reply counts it.
#[test]
fn a_link_that_does_not_say_is_asked_about_once_in_every_report() {
    let open = three_pumps();
    assert!(!delivered(&open));
    for tool in REPORTS {
        let said = report(&open, tool);
        let asked = &said["delivery_standing"]["not_said"];
        assert_eq!(asked["count"], 1, "{tool}: {said}");
        let row = &asked["items"][0];
        assert_eq!(row["requirement_id"], "req:any-pump", "{tool}");
        assert_eq!(
            row["satisfied_by"],
            json!([{"id": "cap:one", "says": "nothing", "built_and_checked": true}]),
            "{tool}"
        );
        assert!(
            asked["ask"]
                .as_str()
                .unwrap()
                .contains("is that all of it?")
        );
    }
    let gaps = report(&open, "detect_gaps");
    assert!(!gaps["items"].to_string().contains("not said"), "{gaps}");
    let line = &report(&open, "graph_report")["delivery"];
    assert_eq!(
        (
            &line["not_said"],
            &line["satisfied"],
            &line["satisfied_not_said"]
        ),
        (&json!(1), &json!(0), &json!(1)),
        "{line}"
    );
    let document = ask(&open, "graph_report", json!({"format": "markdown"}));
    let document = document["text"].as_str().unwrap();
    assert!(
        document.contains("Delivered: **0** of 1 requirement(s) (0 satisfied)")
            && document.contains("**1** read as not said"),
        "{document}"
    );
    let next = ask(&open, "what_next", json!({}));
    let items = next["current_increment"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["not_said"], true, "{next}");

    // With a scope, only of that part.
    let near = |id: &str| {
        ask(&open, "detect_gaps", json!({"scope": id, "depth": 1}))["delivery_standing"].clone()
    };
    assert_eq!(near("cap:one")["not_said"]["count"], 1);
    ask(
        &open,
        "add_component",
        json!({"id": "cmp:shed", "name": "The shed", "description": "Where the tools are kept."}),
    );
    assert_eq!(near("cmp:shed"), Value::Null);
}

/// An answer is one item of `draw_edges`, many answers one call, and a link drawn again keeps what it holds. A part is owed
/// the rest, in every report, an increment's closing among them.
#[test]
fn an_answer_is_written_on_the_link_which_keeps_what_it_holds() {
    let open = three_pumps();
    ask(
        &open,
        "create_edge",
        json!({"edge_type": "SATISFIES", "from_id": "cap:one", "to_id": "req:any-pump",
               "props": {"evidence": "Tried on the bench."}}),
    );
    let cover = |coverage: &str| {
        draw(
            &open,
            "satisfies",
            json!({"from_id": "cap:one", "to_id": "req:any-pump", "coverage": coverage}),
        )["written"][0]["reply"]["properties"]
            .clone()
    };
    assert_eq!(
        cover("partial"),
        json!({"coverage": "partial", "evidence": "Tried on the bench."})
    );
    assert!(!delivered(&open));
    for tool in REPORTS {
        let said = report(&open, tool)["delivery_standing"].clone();
        assert_eq!(said.get("not_said"), None, "{tool}: {said}");
        assert_eq!(said["in_part"]["count"], 1, "{tool}: {said}");
    }
    assert_eq!(cover("planned")["coverage"], "planned");
    assert!(!delivered(&open));
    assert_eq!(cover("full")["coverage"], "full");
    assert!(delivered(&open));
    for tool in REPORTS {
        assert_eq!(report(&open, tool).get("delivery_standing"), None, "{tool}");
    }
}

/// Three functions, each a part: the need is delivered when somebody says that together they are all of it, and not because
/// there are three. The answer is kept as an acknowledgement is, and is about those three.
#[test]
fn several_parts_are_the_whole_when_a_person_says_so() {
    let open = three_pumps();
    for name in ["two", "three"] {
        trial(&open, name, Some("partial"));
    }
    assert!(
        !delivered(&open),
        "three parts, and nobody has said they are all"
    );
    let row = report(&open, "detect_gaps")["delivery_standing"]["not_said"]["items"][0].clone();
    let says: Vec<&str> = row["satisfied_by"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["says"].as_str().unwrap())
        .collect();
    assert_eq!(says, ["nothing", "partial", "partial"], "{row}");
    let reply = ask(
        &open,
        "acknowledge_gaps",
        json!({"gaps": [{"gap_id": row["together_gap_id"], "approver": "who:ann",
            "affected_ids": ["req:any-pump", "cap:one", "cap:two", "cap:three"],
            "reason": "There are three pumps, and each has been taken out."}]}),
    );
    let answers = reply["recorded_answers"].as_array().unwrap();
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0]["requirement_id"], "req:any-pump");
    assert_eq!(
        answers[0]["together_all_of_it"],
        json!(["cap:one", "cap:three", "cap:two"])
    );
    assert!(delivered(&open));
    // One of them no longer passes: what was said still holds, and the need is not met.
    ask(
        &open,
        "set_verification_status",
        json!({"verification_id": "ver:two", "status": "failing"}),
    );
    assert!(!delivered(&open));
    assert_eq!(
        report(&open, "arrival_delta")["delivery_standing"]["not_said"],
        Value::Null,
        "it was answered"
    );
}

/// What a check did not show is said wherever the need reads delivered; a later run that says nothing of it does not take
/// it away, and one that shows it does.
#[test]
fn what_a_check_did_not_show_stands_until_a_run_shows_it() {
    let open = three_pumps();
    draw(
        &open,
        "satisfies",
        json!({"from_id": "cap:one", "to_id": "req:any-pump", "coverage": "full"}),
    );
    let run = |more: Value| {
        let mut args = json!({"verification_id": "ver:one", "status": "passing"});
        for (name, value) in more.as_object().unwrap() {
            args[name] = value.clone();
        }
        ask(&open, "set_verification_status", args)
    };
    let less = "Pumps two and three were left as they were.";
    let reply = run(json!({"does_not_show": less}));
    assert_eq!(reply["properties"]["does_not_show"], less);
    assert_eq!(reply.get("still_does_not_show"), None);
    let stands = || {
        for tool in REPORTS {
            let said = report(&open, tool)["delivery_standing"]["checks_that_show_less"].clone();
            assert_eq!(
                said["items"][0],
                json!({"verification_id": "ver:one", "does_not_show": less, "requirement_count": 1,
                       "requirement_ids": ["req:any-pump"]}),
                "{tool}"
            );
        }
    };
    assert!(delivered(&open));
    stands();
    // Said again, passing and with its findings, and nothing of what was left out: it still stands, and the reply says so.
    for more in [
        json!({}),
        json!({"findings": "It ran dry again.", "does_not_show": null}),
    ] {
        let reply = run(more);
        assert_eq!(
            reply["still_does_not_show"]["does_not_show"], less,
            "{reply}"
        );
        stands();
    }
    let again = json!({"id": "ver:one", "status": "passing"});
    let reply = ask(&open, "add_verification", again.clone());
    assert_eq!(
        reply["still_does_not_show"]["does_not_show"], less,
        "{reply}"
    );
    // A run that fails says nothing of it, and a revise that records no run does not either.
    let reply = run(json!({"status": "failing"}));
    assert_eq!(reply.get("still_does_not_show"), None, "{reply}");
    let reply = ask(
        &open,
        "add_verification",
        json!({"id": "ver:one", "name": "The trial"}),
    );
    assert_eq!(reply.get("still_does_not_show"), None, "{reply}");
    // Shown: the words are taken off, by an empty text on either tool and by a null on the one a null unsets a field of.
    let reply = run(json!({"does_not_show": " "}));
    assert_eq!(reply["properties"].get("does_not_show"), None, "{reply}");
    assert_eq!(report(&open, "graph_report").get("delivery_standing"), None);
    run(json!({"does_not_show": less}));
    let mut unset = again;
    unset["does_not_show"] = Value::Null;
    let reply = ask(&open, "add_verification", unset);
    assert_eq!(reply["unset"], json!(["does_not_show"]), "{reply}");
    assert_eq!(reply["properties"].get("does_not_show"), None, "{reply}");
}

/// A write that draws a link that does not say how much it covers says so, by whichever tool, and is made; one that says it,
/// one that goes to no requirement and one that only checks say nothing.
#[test]
fn a_write_that_leaves_a_link_silent_says_so_and_is_made() {
    let open = fresh();
    ask(
        &open,
        "add_requirement",
        json!({"id": "req:dry", "name": "The cellar stays dry", "statement": "No water stands in the cellar."}),
    );
    ask(
        &open,
        "add_constraint",
        json!({"id": "con:noise", "name": "Quiet at night", "statement": "Under 40 dB at night."}),
    );
    let function = |id: &str, more: Value| {
        let mut args = json!({"id": id, "name": format!("Function {id}"), "description": format!("What {id} does.")});
        for (name, value) in more.as_object().unwrap() {
            args[name] = value.clone();
        }
        replay::call(&open, "add_capability", &args)
    };
    let silent = |reply: &Value, links: &[&str]| {
        let field = &reply["coverage_not_said"];
        assert_eq!(field["count"], links.len(), "{reply}");
        assert_eq!(field["links"], json!(links), "{reply}");
        assert!(field["line"].as_str().unwrap().contains("`coverage`"));
    };
    let none = |reply: &Value| assert_eq!(reply.get("coverage_not_said"), None, "{reply}");

    let reply = function("cap:pump", json!({"satisfies": "req:dry"}))
        .answer
        .unwrap();
    silent(&reply, &["cap:pump SATISFIES req:dry"]);
    // Sent again with `coverage`, it is said of the link that is there.
    let reply = function(
        "cap:pump",
        json!({"satisfies": "req:dry", "coverage": "partial"}),
    )
    .answer
    .unwrap();
    none(&reply);
    let links = ask(
        &open,
        "get_node",
        json!({"id": "cap:pump", "include_edges": true}),
    );
    assert!(
        links["edges"]
            .to_string()
            .contains(r#""coverage":"partial""#),
        "{links}"
    );
    // And sent again without, the link says what it said.
    none(
        &function("cap:pump", json!({"satisfies": "req:dry"}))
            .answer
            .unwrap(),
    );
    let refused = function("cap:drain", json!({"coverage": "full"}))
        .answer
        .unwrap_err();
    assert!(
        refused.contains("`satisfies`") && refused.contains("nothing was written"),
        "{refused}"
    );
    let refused = function(
        "cap:drain",
        json!({"satisfies": "req:dry", "coverage": "most"}),
    );
    assert!(refused.answer.is_err() && !refused.committed);

    function("cap:drain", json!({})).answer.unwrap();
    let satisfies = |to: &str| json!({"from_id": "cap:drain", "to_id": to});
    let edges = json!({"edges": [{"tool": "satisfies", "arguments": satisfies("req:dry")},
                                 {"tool": "satisfies", "arguments": satisfies("con:noise")}]});
    let mut checked = edges.clone();
    checked["check_only"] = json!(true);
    none(&ask(&open, "draw_edges", checked));
    silent(
        &ask(&open, "draw_edges", edges),
        &["cap:drain SATISFIES req:dry"],
    );
    let edge = json!({"edge_type": "SATISFIES", "from_id": "cap:drain", "to_id": "req:dry"});
    silent(
        &ask(&open, "create_edge", edge.clone()),
        &["cap:drain SATISFIES req:dry"],
    );
    silent(
        &ask(&open, "create_edges", json!({"edges": [edge]})),
        &["cap:drain SATISFIES req:dry"],
    );
    let mut full = edge;
    full["props"] = json!({"coverage": "full"});
    none(&ask(&open, "create_edge", full));
}

/// An increment closed with work not said to be covered: the refusal says that the question comes first, and what is said to
/// be all of it needs no answer.
#[test]
fn a_close_asks_whether_what_is_built_is_all_of_it_before_it_asks_where_the_rest_goes() {
    let open = three_pumps();
    let close = json!({"epoch_id": "epoch:pumps", "how": "dropped", "reason": "The shed goes.", "approver": "who:ann"});
    let refused = replay::call(&open, "close_increment", &close)
        .answer
        .unwrap_err();
    assert!(
        refused.contains("1 unfinished item(s) have no answer: req:any-pump")
            && refused.contains("does not say how much of it that covers, so ask first"),
        "{refused}"
    );
    draw(
        &open,
        "satisfies",
        json!({"from_id": "cap:one", "to_id": "req:any-pump", "coverage": "partial"}),
    );
    let refused = replay::call(&open, "close_increment", &close)
        .answer
        .unwrap_err();
    assert!(
        refused.contains("req:any-pump") && !refused.contains("ask first"),
        "a part is owed the rest: {refused}"
    );
    draw(
        &open,
        "satisfies",
        json!({"from_id": "cap:one", "to_id": "req:any-pump", "coverage": "full"}),
    );
    let closed = ask(&open, "close_increment", close);
    assert_eq!(closed["delivered"], 2, "{closed}");
}

/// What the comparison with reflow2's recorded replies finds of `ours` beside `theirs`.
fn found(tool: &str, theirs: &Value, ours: &Value) -> Vec<String> {
    let nowhere = ("no capture", "no design", "no label");
    let answer = |data: &Value| Compared::Reply {
        data: data.clone(),
        notes: Value::Null,
    };
    let call = json!({"tool": tool, "args": {}});
    AsHere::new().differences(
        nowhere,
        &call,
        &answer(theirs),
        &answer(ours),
        &mut SoFar::default(),
    )
}

/// reflow2's reply in flo2-core's words, changed by `change`.
fn as_here(theirs: &Value, change: impl Fn(&mut Value)) -> Value {
    let mut ours = theirs.clone();
    let here = AsHere::new();
    replay::each_text(&mut ours, &|text| here.words(text));
    change(&mut ours);
    ours
}

fn waiting(id: &str) -> Value {
    json!({"not_said": {"count": 1, "items": [{"requirement_id": id}], "ask": "Is that all of it?"}})
}

/// The recorded arrivals of reflow2's that read a requirement delivered: one that waits here is read as that, only where the
/// reply names it, and nothing beside it.
#[test]
fn an_arrival_read_otherwise_is_read_so_of_the_requirement_the_reply_names_and_of_nothing_else() {
    let mut met = 0;
    for design in captures::all() {
        for call in &design.calls {
            let Some(theirs) = call
                .call
                .get("reply")
                .filter(|_| call.call["tool"] == "arrival_delta")
            else {
                continue;
            };
            let items = theirs["items"].as_array().unwrap();
            let Some(at) = items.iter().position(|item| {
                item["item_type"] == "Requirement"
                    && item["outcome"] == "delivered"
                    && item["modality"] == "expected"
            }) else {
                continue;
            };
            let id = items[at]["item_id"].as_str().unwrap().to_string();
            let waits = |ours: &mut Value| ours["items"][at]["outcome"] = json!("outstanding");
            let named = as_here(theirs, |ours| {
                waits(ours);
                ours["delivery_standing"] = waiting(&id);
            });
            assert_eq!(found("arrival_delta", theirs, &named), Vec::<String>::new());
            let otherwise = [
                // Nothing says that it waits.
                as_here(theirs, waits),
                // Another is said to.
                as_here(theirs, |ours| {
                    waits(ours);
                    ours["delivery_standing"] = waiting("req:another");
                }),
                // It is said to wait, and reads delivered.
                as_here(theirs, |ours| ours["delivery_standing"] = waiting(&id)),
                // Something else differs beside it.
                as_here(theirs, |ours| {
                    waits(ours);
                    ours["delivery_standing"] = waiting(&id);
                    ours["required_count"] = json!(99);
                }),
            ];
            for (n, ours) in otherwise.iter().enumerate() {
                assert_eq!(found("arrival_delta", theirs, ours).len(), 1, "{n}: {id}");
            }
            met += 1;
        }
    }
    println!("arrivals with a requirement delivered: {met}");
    assert!(met >= 3, "{met}");
}

/// The recorded reports of reflow2's whose delivery line counts something delivered: the counts that are not reflow2's add up
/// to its own, or it is a difference.
#[test]
fn a_delivery_line_read_otherwise_adds_up_to_reflow2s() {
    let mut met = 0;
    for design in captures::all() {
        for call in &design.calls {
            let tool = call.call["tool"].as_str().unwrap();
            let theirs = call.call.get("reply").filter(|_| tool == "graph_report");
            // Which program answered is no part of this.
            let Some(theirs) = theirs.cloned().map(|mut reply| {
                reply.as_object_mut().unwrap().remove("served_by");
                reply
            }) else {
                continue;
            };
            let line = &theirs["delivery"];
            let (delivered, satisfied) = (line["delivered"].as_u64(), line["satisfied"].as_u64());
            let (Some(delivered @ 1..), Some(satisfied @ 1..)) = (delivered, satisfied) else {
                continue;
            };
            let with = |not_said: u64, silent: u64| {
                as_here(&theirs, |ours| {
                    let line = &mut ours["delivery"];
                    line["delivered"] = json!(delivered - 1);
                    line["satisfied"] = json!(satisfied - 1);
                    for (name, n) in [("not_said", not_said), ("satisfied_not_said", silent)] {
                        if n > 0 {
                            line[name] = json!(n);
                        }
                    }
                    ours["delivery_standing"] = waiting("req:one");
                })
            };
            assert_eq!(found(tool, &theirs, &with(1, 1)), Vec::<String>::new());
            for (not_said, silent) in [(0, 1), (1, 0), (2, 1), (1, 2)] {
                let ours = with(not_said, silent);
                assert_eq!(found(tool, &theirs, &ours).len(), 1, "{not_said}, {silent}");
            }
            met += 1;
        }
    }
    println!("reports with a requirement delivered: {met}");
    assert!(met >= 3, "{met}");
}

/// A decision withdraws the function that delivered the need: every report stops reading it delivered and says why, and
/// taking the decision back brings it back. Reported through the served tools, before and after.
#[test]
fn a_withdrawn_function_is_said_to_be_why_the_need_is_not_delivered() {
    let open = three_pumps();
    draw(
        &open,
        "satisfies",
        json!({"from_id": "cap:one", "to_id": "req:any-pump", "coverage": "full"}),
    );
    assert!(delivered(&open));
    ask(
        &open,
        "add_decision",
        json!({"id": "dec:gone", "name": "The trial is withdrawn", "decision": "Pump one is not taken out this way.",
               "rationale": "The valve leaks.", "status": "accepted", "approver": "who:ann", "kind": "choice"}),
    );
    ask(
        &open,
        "create_edge",
        json!({"edge_type": "OBSOLETES", "from_id": "dec:gone", "to_id": "cap:one"}),
    );
    assert!(!delivered(&open));
    // The function is scheduled for itself too: it is listed, withdrawn, and owed nothing.
    let increment = &report(&open, "loop_status")["open_increments"]["increments"][0];
    assert_eq!(
        (&increment["scheduled"], &increment["withdrawn"]),
        (&json!(2), &json!(1))
    );
    for tool in REPORTS {
        let said = report(&open, tool)["delivery_standing"]["withdrawn"].clone();
        assert_eq!(said["count"], 1, "{tool}: {said}");
        assert_eq!(
            said["items"],
            json!([{"requirement_id": "req:any-pump", "name": "Any one pump can be taken out",
                    "withdrawn_functions": ["cap:one"]}]),
            "{tool}"
        );
        assert!(
            said["say"].as_str().unwrap().contains("withdrew it"),
            "{tool}"
        );
    }
    ask(
        &open,
        "set_decision_status",
        json!({"decision_id": "dec:gone", "status": "superseded", "approver": "who:ann"}),
    );
    assert!(delivered(&open));
    assert_eq!(
        report(&open, "arrival_delta").get("delivery_standing"),
        None
    );
}

/// Whatever else of the thread is withdrawn, through the served tools: each of the five reports says the same of the need,
/// and why; the open increment no longer waits for what is wanted by nobody, and can be closed with no answer for it.
#[test]
fn whatever_is_withdrawn_no_longer_counts_in_any_report() {
    let withdraw = |open: &Assembled, id: &str, status: &str| {
        ask(
            open,
            "add_decision",
            json!({"id": "dec:gone", "name": "It is withdrawn", "decision": "It goes.", "rationale": "The valve leaks.",
                   "status": status, "approver": "who:ann", "kind": "choice"}),
        );
        ask(
            open,
            "create_edge",
            json!({"edge_type": "OBSOLETES", "from_id": "dec:gone", "to_id": id}),
        );
    };
    let covered = || {
        let open = three_pumps();
        draw(
            &open,
            "satisfies",
            json!({"from_id": "cap:one", "to_id": "req:any-pump", "coverage": "full"}),
        );
        assert!(delivered(&open));
        open
    };
    for (id, member) in [
        ("ver:one", "withdrawn_checks"),
        ("art:one", "withdrawn_files"),
    ] {
        let open = covered();
        withdraw(&open, id, "accepted");
        assert!(!delivered(&open), "{id}");
        for tool in REPORTS {
            let said = report(&open, tool)["delivery_standing"]["withdrawn"].clone();
            assert_eq!(
                said["items"],
                json!([{"requirement_id": "req:any-pump", "name": "Any one pump can be taken out", member: [id]}]),
                "{tool}, {id}"
            );
        }
        // The function is scheduled too, and is not done either.
        let arrival = report(&open, "arrival_delta");
        assert!(
            arrival["items"]
                .as_array()
                .unwrap()
                .iter()
                .all(|i| i["outcome"] == "outstanding")
        );
    }

    // The need itself, and then the function with it: nothing is left to do, and nothing vanished.
    let open = covered();
    withdraw(&open, "req:any-pump", "accepted");
    let line = report(&open, "graph_report")["delivery"].clone();
    assert!(line.is_null(), "no need is left to be delivered: {line}");
    let arrival = report(&open, "arrival_delta");
    let item = |id: &str| {
        let items = arrival["items"].as_array().unwrap().iter();
        items.clone().find(|i| i["item_id"] == id).unwrap().clone()
    };
    assert_eq!(item("req:any-pump")["outcome"], "discontinued");
    assert_eq!(item("req:any-pump")["withdrawn"], true);
    assert_eq!(item("cap:one")["outcome"], "delivered");
    assert_eq!(item("cap:one").get("withdrawn"), None);
    for tool in REPORTS {
        assert_eq!(report(&open, tool).get("delivery_standing"), None, "{tool}");
    }
    ask(
        &open,
        "create_edge",
        json!({"edge_type": "OBSOLETES", "from_id": "dec:gone", "to_id": "cap:one"}),
    );
    let row = report(&open, "loop_status")["open_increments"]["increments"][0].clone();
    assert_eq!(
        (
            &row["scheduled"],
            &row["delivered"],
            &row["withdrawn"],
            &row["signals"]
        ),
        (&json!(2), &json!(0), &json!(2), &json!(["empty"]))
    );
    let mut close = json!({"epoch_id": "epoch:pumps", "how": "dropped", "reason": "Nobody wants it.", "approver": "who:ann"});
    close["leftovers"] = json!([{"item_id": "cap:one", "fate": "dropped", "reason": "It goes."}]);
    let refused = replay::call(&open, "close_increment", &close)
        .answer
        .unwrap_err();
    assert!(
        refused.contains(
            "'cap:one' is scheduled for 'epoch:pumps' but was withdrawn by an accepted decision"
        ),
        "{refused}"
    );
    close.as_object_mut().unwrap().remove("leftovers");
    let closed = ask(&open, "close_increment", close);
    assert_eq!(
        (&closed["withdrawn"], &closed["leftovers"]),
        (&json!(2), &json!([])),
        "{closed}"
    );
}

/// Over the served tools, a requirement marked `dropped` reads as one that was withdrawn, by its own word, and
/// comes back when it is marked back (the owner's word of 2026-12-23).
#[test]
fn what_is_marked_dropped_no_longer_counts_in_any_report() {
    let mark = |open: &Assembled, id: &str, status: &str| {
        ask(
            open,
            "set_requirement_status",
            json!({"id": id, "status": status, "approver": "who:ann"}),
        )
    };
    let outcome = |open: &Assembled| {
        let arrival = report(open, "arrival_delta");
        let mut items = arrival["items"].as_array().unwrap().iter();
        let item = items.find(|i| i["item_id"] == "req:any-pump").unwrap();
        item["outcome"].clone()
    };
    // One pump of two: the need is split, and only the first is shown.
    let open = three_pumps();
    draw(
        &open,
        "satisfies",
        json!({"from_id": "cap:one", "to_id": "req:any-pump", "coverage": "planned"}),
    );
    for (id, name) in [
        ("req:first", "The first pump can be taken out"),
        ("req:second", "The second pump can be taken out"),
    ] {
        let others: Vec<&str> = ["req:any-pump", "req:first", "req:second"]
            .into_iter()
            .filter(|other| *other != id)
            .collect();
        ask(
            &open,
            "add_requirement",
            json!({"id": id, "name": name, "statement": format!("{name} while the others run."), "status": "accepted",
                   "priority": "high", "distinct_from": others, "approver": "who:ann"}),
        );
        draw(
            &open,
            "decomposes",
            json!({"parent_id": "req:any-pump", "child_id": id}),
        );
    }
    draw(
        &open,
        "satisfies",
        json!({"from_id": "cap:one", "to_id": "req:first", "coverage": "full"}),
    );
    assert_eq!(outcome(&open), "outstanding", "the second is owed");
    let named = |member: Value| {
        let mut row =
            json!({"requirement_id": "req:any-pump", "name": "Any one pump can be taken out"});
        row["dropped_pieces"] = member;
        json!([row])
    };

    // The second is given up: the whole stands without it, and every report says so by its own word.
    mark(&open, "req:second", "dropped");
    assert_eq!(outcome(&open), "delivered");
    for tool in REPORTS {
        let said = report(&open, tool)["delivery_standing"].clone();
        let without = &said["delivered_without"];
        assert_eq!(without["items"], named(json!(["req:second"])), "{tool}");
        let say = without["say"].as_str().unwrap();
        assert!(
            say.contains("`dropped_pieces` were marked `dropped`"),
            "{say}"
        );
        assert_eq!(said.get("dropped"), None, "{tool}");
        assert_eq!(said.get("withdrawn"), None, "{tool}");
    }

    // So is the first: the need stands and nothing it was split into delivers it.
    mark(&open, "req:first", "dropped");
    assert_eq!(outcome(&open), "outstanding");
    for tool in REPORTS {
        let said = report(&open, tool)["delivery_standing"].clone();
        let rows = &said["dropped"]["items"];
        assert_eq!(*rows, named(json!(["req:first", "req:second"])), "{tool}");
        assert_eq!(said.get("withdrawn"), None, "{tool}");
    }

    // The need itself: nothing is left to be done for it, and it holds the increment open no more.
    mark(&open, "req:any-pump", "dropped");
    assert!(report(&open, "graph_report")["delivery"].is_null());
    let arrival = report(&open, "arrival_delta");
    let item = arrival["items"].as_array().unwrap().iter();
    let item = item.clone().find(|i| i["item_id"] == "req:any-pump");
    let item = item.unwrap();
    assert_eq!(item["outcome"], "discontinued");
    assert_eq!(item["dropped"], true);
    assert_eq!(item.get("withdrawn"), None);
    for tool in REPORTS {
        assert_eq!(report(&open, tool).get("delivery_standing"), None, "{tool}");
    }
    let row = report(&open, "loop_status")["open_increments"]["increments"][0].clone();
    assert_eq!((&row["scheduled"], &row["dropped"]), (&json!(2), &json!(1)));
    assert_eq!(row["signals"], json!(["done_but_not_closed"]), "{row}");

    // Marked back, it is owed again; dropped, a close has nothing to answer for it.
    mark(&open, "req:any-pump", "accepted");
    assert_eq!(outcome(&open), "outstanding");
    mark(&open, "req:any-pump", "dropped");
    ask(
        &open,
        "add_verification",
        json!({"id": "ver:one", "name": "Pump one is taken out", "method": "test", "status": "failing"}),
    );
    let next = ask(&open, "what_next", json!({}))["current_increment"].clone();
    assert_eq!(
        (&next["scheduled"], &next["dropped"]),
        (&json!(2), &json!(1))
    );
    let mut close = json!({"epoch_id": "epoch:pumps", "how": "deferred", "approver": "who:ann",
        "leftovers": [{"item_id": "cap:one", "fate": "stays"},
                      {"item_id": "req:any-pump", "fate": "stays"}]});
    let refused = replay::call(&open, "close_increment", &close)
        .answer
        .unwrap_err();
    assert!(
        refused.contains("'req:any-pump' is scheduled for 'epoch:pumps' but is marked `dropped`"),
        "{refused}"
    );
    close["leftovers"].as_array_mut().unwrap().pop();
    let closed = ask(&open, "close_increment", close);
    assert_eq!(
        (&closed["withdrawn"], &closed["dropped"]),
        (&json!(0), &json!(1))
    );
}

/// An acknowledgement that an accepted decision withdraws silences its finding no longer. A finding has one
/// acknowledging id, so a second acknowledgement is refused while the first is withdrawn, in a check of the arguments
/// as in the write, and nothing is written; once the withdrawal is taken back on the record, the finding is
/// acknowledged.
#[test]
fn a_withdrawn_acknowledgement_silences_nothing_and_a_second_is_refused_until_it_is_taken_back() {
    let open = three_pumps();
    let asked = |id: &str| {
        let items = report(&open, "detect_gaps")["items"].clone();
        let mut ids = items
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["id"].as_str().unwrap().to_string());
        ids.any(|g| g == id)
    };
    let first = report(&open, "detect_gaps")["items"][0].clone();
    let gap = first["id"].as_str().unwrap().to_string();
    let acknowledge = |more: Value| {
        let mut args = json!({"gaps": [{"gap_id": gap, "approver": "who:ann", "affected_ids": first["affected_ids"],
            "reason": "It is as we want it."}]});
        for (k, v) in more.as_object().unwrap() {
            args[k] = v.clone();
        }
        replay::call(&open, "acknowledge_gaps", &args).answer
    };
    let made = acknowledge(json!({})).unwrap();
    assert!(!asked(&gap), "{made}");
    let ack = gap.replacen("gap:", "decision:ack:", 1);
    ask(
        &open,
        "add_decision",
        json!({"id": "dec:look-again", "name": "Look again", "decision": "It is not as we want it.",
               "rationale": "The valve leaks.", "status": "accepted", "approver": "who:ann", "kind": "choice"}),
    );
    ask(
        &open,
        "create_edge",
        json!({"edge_type": "OBSOLETES", "from_id": "dec:look-again", "to_id": ack}),
    );
    assert!(asked(&gap), "what silenced it was withdrawn");

    let held = || ask(&open, "get_node", json!({"id": ack}));
    let before = held();
    for more in [json!({}), json!({"check_only": true})] {
        let said = match acknowledge(more.clone()) {
            Ok(reply) => reply.to_string(),
            Err(words) => words,
        };
        for word in [
            ack.as_str(),
            "dec:look-again",
            "NOT recorded",
            "set_decision_status",
        ] {
            assert!(said.contains(word), "{more}: {word} is not in {said}");
        }
    }
    assert_eq!(held(), before);
    assert!(asked(&gap));

    ask(
        &open,
        "set_decision_status",
        json!({"decision_id": "dec:look-again", "status": "superseded", "approver": "who:ann"}),
    );
    assert!(!asked(&gap), "the first stands again");
    acknowledge(json!({})).unwrap();
    assert!(!asked(&gap));
}

/// The part a function is allocated to is withdrawn, and the function was built and checked by what the part's file and
/// check say: the need no longer reads delivered, and every report names the part.
#[test]
fn a_withdrawn_part_is_said_to_be_why_the_need_is_not_delivered() {
    let open = three_pumps();
    let make = |record_type: &str, id: &str, more: Value| {
        let mut props = more;
        props["name"] = id.into();
        let node = json!({"node_type": record_type, "id": id, "props": props});
        ask(&open, "create_nodes", json!({"nodes": [node]}));
    };
    let link = |t: &str, from: &str, to: &str, more: Value| {
        let mut args = json!({"edge_type": t, "from_id": from, "to_id": to});
        if more.as_object().is_some_and(|m| !m.is_empty()) {
            args["props"] = more;
        }
        ask(&open, "create_edge", args);
    };
    make(
        "Requirement",
        "req:flow",
        json!({"statement": "Water flows."}),
    );
    make(
        "Capability",
        "cap:flow",
        json!({"description": "It moves water."}),
    );
    make(
        "Component",
        "comp:rig",
        json!({"purpose": "Holds the pumps."}),
    );
    make(
        "Artifact",
        "art:rig",
        json!({"location": "rig.txt", "artifact_type": "document"}),
    );
    make(
        "Verification",
        "ver:rig",
        json!({"status": "passing", "method": "test"}),
    );
    link(
        "SATISFIES",
        "cap:flow",
        "req:flow",
        json!({"coverage": "full"}),
    );
    link("ALLOCATED_TO", "cap:flow", "comp:rig", json!({}));
    link("REALIZES", "art:rig", "comp:rig", json!({}));
    link("VERIFIES", "ver:rig", "cap:flow", json!({}));
    let of = |tool: &str| report(&open, tool)["delivery_standing"]["withdrawn"].clone();
    let whole = ["detect_gaps", "graph_report"];
    for tool in whole {
        assert_eq!(of(tool), Value::Null, "{tool}");
    }
    ask(
        &open,
        "add_decision",
        json!({"id": "dec:no-rig", "name": "No rig", "decision": "The rig goes.", "rationale": "It rusts.",
               "status": "accepted", "approver": "who:ann", "kind": "choice"}),
    );
    link("OBSOLETES", "dec:no-rig", "comp:rig", json!({}));
    for tool in whole {
        let said = of(tool);
        assert_eq!(said["count"], 1, "{tool}: {said}");
        assert_eq!(said["items"][0]["requirement_id"], "req:flow", "{tool}");
        assert_eq!(
            said["items"][0]["withdrawn_parts"],
            json!(["comp:rig"]),
            "{tool}"
        );
        assert!(
            said["say"]
                .as_str()
                .unwrap()
                .contains("the file or the part"),
            "{tool}"
        );
    }
}
