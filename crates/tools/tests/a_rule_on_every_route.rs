//! Interface 4 (`docs/interfaces/04-a-kinds-rules.md`), section 10: the same refusal comes back whether a record or a
//! link is made through its own tool or through `create_node` and `create_edge`, for each rule registered to run
//! before a record or a link is put.
//!
//! `graph` runs those rules on every put of an ordinary batch, whichever tool asked for it. This holds it for every
//! such rule the design has registered, read from its rule set, so a rule registered later without a case here
//! fails the test: the rule's own words, from a plain put through a batch, must come back whole from each route,
//! and nothing is written. `kinds` registers four before a record is put, one for each type whose value settles
//! intent: where nothing establishes the caller, no write settles (since build 7 of 8, step 4). A record's other
//! guards, the owner's word and the near-match check, are its units' code, and reflow2 words those with each tool's
//! own name; the replay of reflow2's captures holds them. Since 2026-12-31 it registers two more there, for what a later
//! version of the schema brings. It registers seven before a link is put.

use std::time::Duration;

use graph::{Established, Expect, Properties, Reader as _, WriterFacts, props};
use serde_json::{Value, json};
use store::{OpenMode, Place, Store};
use tools::answer::{Answer, Reply};
use tools::served::{Files, Given, Handler};
use tools::served_tool;
use tools::{assemble::Assembled, key_spaces, put_together};

const SIGNATURE_RULE: &str = kinds::typed_links::signature::SIGNATURE_RULE;
const SETTLE_RULE: &str = kinds::typed_links::signature::SETTLE_RULE;

/// A design with every kind's rules registered, as the program puts one together, holding the records the cases
/// write between: a requirement and a decision, both proposed, two contributors, and a line of reasoning with a
/// failed route beside it.
///
/// Its store is one made under the first version of the schema, as a program that knew no later one left it, so that the rules
/// on what a later version brings have something to refuse.
fn design() -> Assembled {
    let store = Store::open(&Place::Memory, &key_spaces(), OpenMode::MakeNew).unwrap();
    // The design's own record as `graph` writes it: three names, each with its value, in MessagePack.
    let text = |s: &str| [&[0xa0 | u8::try_from(s.len()).unwrap()], s.as_bytes()].concat();
    let own = [
        vec![0x83],
        text("id"),
        text("4444444444444444"),
        text("name"),
        text("every route"),
        text("schema_version"),
        vec![1],
    ]
    .concat();
    let mut first = store::Batch::new();
    first.put("meta", b"design", own);
    store.commit(first).unwrap();
    let design = put_together(&Place::Memory, store, None).unwrap();
    assert_eq!(design.design().made_under(), Some(1));
    let mut batch = design
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    let statement = |name: &str, kind: &str| -> Properties {
        props! {"name" => name, "statement" => format!("{name}."), "statement_kind" => kind}
    };
    for (record_type, id, properties) in [
        (
            "Requirement",
            "req:a",
            props! {"name" => "The pump starts", "statement" => "The pump starts within two seconds."},
        ),
        ("Contributor", "who:ann", props! {"name" => "Ann"}),
        ("Contributor", "who:bob", props! {"name" => "Bob"}),
        (
            "Requirement",
            "st:p",
            statement("The pump runs", "proposition"),
        ),
        (
            "Requirement",
            "st:c",
            statement("Water flows", "proposition"),
        ),
        (
            "Requirement",
            "st:d",
            statement("The tank fills", "proposition"),
        ),
        (
            "Inference",
            "inf:s",
            props! {"name" => "all of 1 premise(s) support st:c", "rule" => "all"},
        ),
        (
            "Inference",
            "inf:t",
            props! {"name" => "a step with no premise yet", "rule" => "all"},
        ),
        (
            "Requirement",
            "st:f",
            props! {"name" => "Pumping by hand", "statement" => "Pumping by hand fills the tank.",
            "statement_kind" => "failed_route", "route_to" => "st:d"},
        ),
        (
            "Decision",
            "dec:a",
            props! {"name" => "Valves are brass", "decision" => "Every valve is brass."},
        ),
        (
            "DesignEpoch",
            "epoch:gone",
            props! {"name" => "Not wanted", "epoch_type" => "milestone", "status" => "planned"},
        ),
        (
            "Decision",
            "dec:not-wanted",
            props! {"name" => "It is not wanted", "decision" => "It is not wanted.", "status" => "accepted"},
        ),
    ] {
        batch
            .put_record(record_type, id, properties, Expect::New)
            .unwrap();
    }
    batch
        .put_link(
            "OBSOLETES",
            "Decision",
            "dec:not-wanted",
            "DesignEpoch",
            "epoch:gone",
            Properties::new(),
        )
        .unwrap();
    batch
        .put_link(
            "PREMISE_OF",
            "Requirement",
            "st:p",
            "Inference",
            "inf:s",
            Properties::new(),
        )
        .unwrap();
    batch
        .put_link(
            "CONCLUDES",
            "Inference",
            "inf:s",
            "Requirement",
            "st:c",
            Properties::new(),
        )
        .unwrap();
    batch.commit().unwrap();
    design
}

/// A caller the trusted gateway named: the only way the signature rule refuses (interface 9).
fn ann_through_the_gateway() -> WriterFacts {
    WriterFacts {
        writes_for: Some("who:ann".into()),
        established: Established::Gateway {
            name: "flo2.io".into(),
            owners: Vec::new(),
        },
        acting_agent: None,
    }
}

fn nobody() -> WriterFacts {
    WriterFacts::nobody("a test")
}

/// The call as `callpath` runs a write: a batch with the writer's facts, the handler, then commit on a reply and
/// discard otherwise.
fn write(design: &Assembled, tool: &str, args: Value, facts: &WriterFacts) -> Answer {
    let identity = design.design().identity();
    let given = Given {
        args: args.as_object().cloned().unwrap(),
        design: &identity,
        views: design.views(),
        search: design.search(),
        budget_chars: None,
        files: Files::Served,
        today: "2026-12-12".into(),
        transport: tools::arguments::Transport::Session,
        session: Default::default(),
    };
    let Handler::Writes(handler) = served_tool(tool).expect("a served tool").handler else {
        panic!("`{tool}` writes through a batch");
    };
    let mut batch = design
        .design()
        .batch(Duration::from_secs(10), facts.clone())
        .unwrap();
    let answer = handler(&given, &mut batch);
    if answer.commits() {
        batch.commit().unwrap();
    } else {
        batch.discard();
    }
    answer
}

/// Whether any text of the answer holds these words whole.
fn carries(answer: &Answer, words: &str) -> bool {
    fn within(value: &Value, words: &str) -> bool {
        match value {
            Value::String(s) => s.contains(words),
            Value::Array(items) => items.iter().any(|v| within(v, words)),
            Value::Object(map) => map.values().any(|v| within(v, words)),
            _ => false,
        }
    }
    match answer {
        Answer::Refusal(s)
        | Answer::BadArguments(s)
        | Answer::BadArgumentsWithData(s, _)
        | Answer::NotAllowed(s)
        | Answer::Failure(s) => s.contains(words),
        Answer::Reply(Reply::Data(map)) => map.values().any(|v| within(v, words)),
        Answer::Reply(_) => false,
    }
}

/// A link: its type, then the type and id of each end.
type LinkEnds = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

/// What a case writes: a link, or a record by its type and id.
#[derive(Clone, Copy)]
enum Put {
    Link(LinkEnds),
    Record(&'static str, &'static str),
}

/// One link or record a rule refuses, and the tools that can be asked to write it.
struct Case {
    rule: String,
    put: Put,
    properties: Value,
    facts: WriterFacts,
    routes: Vec<(&'static str, Value)>,
}

/// Where nothing establishes the caller: hosted with no gateway named (interface 9).
fn not_established() -> WriterFacts {
    WriterFacts {
        writes_for: Some("who:ann".into()),
        established: Established::NotEstablished("nobody can sign or settle here.".into()),
        acting_agent: None,
    }
}

/// A record whose value settles intent: its type, its id, its properties, and the tools that reach the rule.
type Settles = (
    &'static str,
    &'static str,
    Value,
    Vec<(&'static str, Value)>,
);

/// The routes every link has: one link, and several at once.
fn generic_routes(link: LinkEnds, properties: &Value) -> Vec<(&'static str, Value)> {
    let (link_type, from_type, from, to_type, to) = link;
    let one = json!({"edge_type": link_type, "from_type": from_type, "from_id": from,
                     "to_type": to_type, "to_id": to, "props": properties});
    vec![
        ("create_edge", one.clone()),
        ("create_edges", json!({"edges": [one]})),
    ]
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    // A signature in someone else's name: through `authored_by`, `draw_edges`' `authored_by`, and the two
    // generic tools.
    let link = (
        "AUTHORED_BY",
        "Requirement",
        "req:a",
        "Contributor",
        "who:bob",
    );
    let properties = json!({"roles": ["author"]});
    let mut routes = vec![
        (
            "authored_by",
            json!({"from_id": "req:a", "contributor_id": "who:bob", "role": "author"}),
        ),
        (
            "draw_edges",
            json!({"edges": [{"tool": "authored_by",
                              "arguments": {"from_id": "req:a", "contributor_id": "who:bob", "role": "author"}}]}),
        ),
    ];
    routes.extend(generic_routes(link, &properties));
    cases.push(Case {
        rule: SIGNATURE_RULE.to_string(),
        put: Put::Link(link),
        properties,
        facts: ann_through_the_gateway(),
        routes,
    });
    // A claim on a moment that was withdrawn: through `draw_edges`' `schedule_for`, and the two generic tools. The
    // other tools of the plan ask first, each in its own words (interface 10, section 11).
    let link = (
        "SCHEDULED_FOR",
        "Requirement",
        "req:a",
        "DesignEpoch",
        "epoch:gone",
    );
    let properties = json!({"modality": "expected"});
    let mut routes = vec![(
        "draw_edges",
        json!({"edges": [{"tool": "schedule_for",
                          "arguments": {"item_id": "req:a", "target_id": "epoch:gone"}}]}),
    )];
    routes.extend(generic_routes(link, &properties));
    cases.push(Case {
        rule: "nothing is scheduled for a moment that was withdrawn".to_string(),
        put: Put::Link(link),
        properties,
        facts: nobody(),
        routes,
    });
    // The reasoning guards: no circle, one conclusion to a step, and a failed route supports nothing. None of them
    // has a typed tool among those kept; `create_edge` and `create_edges` reach them.
    let reasoning: [(&str, LinkEnds); 5] = [
        (
            "a line of reasoning has no circle, and a step one conclusion (PREMISE_OF)",
            ("PREMISE_OF", "Requirement", "st:c", "Inference", "inf:s"),
        ),
        (
            "a line of reasoning has no circle, and a step one conclusion (CONCLUDES)",
            ("CONCLUDES", "Inference", "inf:s", "Requirement", "st:d"),
        ),
        (
            "a failed route supports nothing (PREMISE_OF)",
            ("PREMISE_OF", "Requirement", "st:f", "Inference", "inf:s"),
        ),
        (
            "a failed route supports nothing (CONCLUDES)",
            ("CONCLUDES", "Inference", "inf:t", "Requirement", "st:f"),
        ),
        (
            "a failed route supports nothing (CONTRADICTS)",
            ("CONTRADICTS", "Requirement", "st:f", "Requirement", "st:c"),
        ),
    ];
    for (rule, link) in reasoning {
        let properties = json!({});
        cases.push(Case {
            rule: rule.to_string(),
            routes: generic_routes(link, &properties),
            put: Put::Link(link),
            properties,
            facts: nobody(),
        });
    }
    // A record that settles intent where nothing establishes the caller, one for each type whose value settles. A
    // tool that records an unsigned settle with a note reaches the rule: `set_requirement_status` and
    // `set_decision_status`. Every other route to a settle is refused first by the tool's own guard, the owner's
    // word (`create_node`, `create_nodes`, and each tool given no approver) or the approver's signature (each tool
    // given one), in reflow2's words and order, so for a rule and an increment the rule's words are held from a
    // plain put, as an import meets them.
    let settling: [Settles; 4] = [
        (
            "Requirement",
            "req:a",
            json!({"name": "The pump starts", "statement": "The pump starts within two seconds.",
                   "status": "accepted"}),
            vec![(
                "set_requirement_status",
                json!({"requirement_id": "req:a", "status": "accepted"}),
            )],
        ),
        (
            "Decision",
            "dec:a",
            json!({"name": "Valves are brass", "decision": "Every valve is brass.", "status": "accepted"}),
            vec![(
                "set_decision_status",
                json!({"decision_id": "dec:a", "status": "accepted"}),
            )],
        ),
        (
            "DesignRule",
            "rule:settled",
            json!({"name": "Settled", "statement": "It is settled.", "enforced": true}),
            Vec::new(),
        ),
        (
            "DesignEpoch",
            "epoch:settled",
            json!({"name": "Settled", "status": "deferred"}),
            Vec::new(),
        ),
    ];
    for (record_type, id, properties, routes) in settling {
        cases.push(Case {
            rule: format!("{SETTLE_RULE} ({record_type})"),
            put: Put::Record(record_type, id),
            properties,
            facts: not_established(),
            routes,
        });
    }
    // What a later version of the schema brings, in a design whose owner has not said it may hold it: the record itself, and a
    // decision that names a version there is none of.
    let risk = json!({"name": "The pump fails"});
    let one = json!({"node_type": "Risk", "id": "risk:pump", "props": risk});
    cases.push(Case {
        rule: "a design holds the types of its own version of the schema (Risk)".to_string(),
        put: Put::Record("Risk", "risk:pump"),
        properties: risk,
        facts: nobody(),
        routes: vec![
            ("create_node", one.clone()),
            ("create_nodes", json!({"nodes": [one]})),
        ],
    });
    let word = json!({"name": "It may hold more", "decision": "It may.", "moves_schema_to": 9});
    let one = json!({"node_type": "Decision", "id": "dec:more", "props": word});
    let mut by_its_tool = word.clone();
    by_its_tool["id"] = json!("dec:more");
    cases.push(Case {
        rule: "a decision that moves a design to a later version of the schema".to_string(),
        put: Put::Record("Decision", "dec:more"),
        properties: word,
        facts: nobody(),
        routes: vec![
            ("add_decision", by_its_tool),
            ("create_node", one.clone()),
            ("create_nodes", json!({"nodes": [one]})),
        ],
    });
    cases
}

#[test]
fn each_rule_run_before_a_put_refuses_in_the_same_words_on_every_route() {
    let design = design();
    let rules = design.design().rules().expect("the rules are sealed");
    let registered: Vec<&str> = rules
        .listed()
        .into_iter()
        .filter(|(_, point, _)| {
            *point == "before a record is put" || *point == "before a link is put"
        })
        .map(|(name, _, _)| name)
        .collect();
    let cases = cases();
    let covered: Vec<&str> = cases.iter().map(|c| c.rule.as_str()).collect();
    for name in &registered {
        assert!(
            covered.contains(name),
            "the rule `{name}` runs before a put and has no case here"
        );
    }
    for name in &covered {
        assert!(
            registered.contains(name),
            "a case names `{name}`, which is not registered to run before a put"
        );
    }

    for case in &cases {
        // The rule's own words: a plain put through a batch.
        let mut batch = design
            .design()
            .batch(Duration::from_secs(10), case.facts.clone())
            .unwrap();
        let properties: Properties = serde_json::from_value(case.properties.clone()).unwrap();
        let refused = match case.put {
            Put::Link((link_type, from_type, from, to_type, to)) => {
                batch.put_link(link_type, from_type, from, to_type, to, properties)
            }
            Put::Record(record_type, id) => {
                batch.put_record(record_type, id, properties, Expect::Either)
            }
        };
        let words = refused
            .expect_err(&format!("`{}` refuses the write", case.rule))
            .to_string();
        batch.discard();
        let ran_before = rules.runs(&case.rule);

        for (tool, args) in &case.routes {
            let answer = write(&design, tool, args.clone(), &case.facts);
            assert!(
                carries(&answer, &words),
                "`{tool}` did not give `{}`'s words whole.\nThe rule's words:\n{words}\nThe answer:\n{answer:?}",
                case.rule
            );
            let view = design.design().view();
            match case.put {
                Put::Link((link_type, _, from, _, to)) => assert!(
                    view.link(link_type, from, to).unwrap().is_none(),
                    "`{tool}` left the link {from} {link_type} {to} behind"
                ),
                // The record stands as it was: proposed.
                Put::Record(record_type, id) => assert!(
                    view.record(record_type, id).unwrap().is_none_or(|r| r
                        .properties
                        .get("status")
                        .and_then(|v| v.as_str())
                        != Some("accepted")),
                    "`{tool}` settled {record_type} {id}"
                ),
            }
        }
        assert!(
            rules.runs(&case.rule) >= ran_before + case.routes.len() as u64,
            "`{}` ran on each route",
            case.rule
        );
    }
}
