//! Who acted is said where a reply shows who wrote something (build 7 of 8, step 7; the template item the owner chose
//! on 2026-12-17, "who acted is always said", its first stage; interface 10, section 11, "Beside a writer shown: the
//! member `who_acted`").
//!
//! Each handler is called as the call path calls it, in a batch carrying the writer's facts, on a design held in
//! memory. Held here: a reply that shows an author link or a question's answer, where no agent was named for the act,
//! says "unknown agent" in the one member flo2-core adds, `who_acted`, keyed by the name of reflow2's field left
//! empty; reflow2's own fields are as stored, word for word; the member is absent where the agent was named, where
//! the writer is itself an agent, and where nothing shows a writer; nothing stored changes; and no write is refused
//! for naming no agent. Each of the twelve tools of the row in `shared/added.json` is called, and each of their
//! replies holds no top field nobody named.

use std::time::Duration;

use graph::{Design, Expect, Properties, Value as GraphValue, WriterFacts};
use serde_json::{Value, json};
use tools::answer::{Answer, Reply};
use tools::served::{Files, Given, Handler, Session};
use tools::served_tool;

#[path = "shared/added.rs"]
mod added;
use added::{members_beside_a_writer, unnamed, without_added};

const MEMBER: &str = kinds::common::who_acted::MEMBER;

/// Top fields of reflow2 0.105.0's replies that no reply captured from it holds, each with where reflow2 puts it on:
/// a question asked again after it was answered gives its answerer (`crates/reflow2-mcp/src/tools/ask.rs`, line 401,
/// at the tag), and no question captured was asked again once answered.
const NOT_CAPTURED: [(&str, &str); 1] = [("ask_question", "answered_by")];

/// A design held in memory, with the results kept from it.
struct Fixture {
    design: Design,
    views: views::Views,
    search: search::Search,
}

impl Fixture {
    /// A design with two people and an agent, as made-up contributors: `who:ann` and `who:ben`, and `who:bot`, an
    /// automated agent.
    fn new() -> Self {
        let design = Design::in_memory(
            graph::settings(schema::the_schema()),
            "7777777777777777",
            "who-acted",
        )
        .unwrap();
        let views = views::Views::register(&design, kinds::common::definitions::view_definitions())
            .unwrap();
        let search = search::Search::attach(
            &design,
            kinds::common::definitions::search_definitions(),
            &search::IndexPlace::Memory,
            views.clone(),
        )
        .unwrap();
        let f = Self {
            design,
            views,
            search,
        };
        f.put("Contributor", "who:ann", &[("name", "Ann")]);
        f.put(
            "Contributor",
            "who:ben",
            &[("name", "Ben"), ("kind", "person")],
        );
        f.put(
            "Contributor",
            "who:bot",
            &[("name", "A coding agent"), ("kind", "automated_agent")],
        );
        // An agent whose id and name are as long as Ann's, so that a reply naming one is as long as the reply
        // naming the other, but for the member.
        f.put(
            "Contributor",
            "who:bob",
            &[("name", "Bob"), ("kind", "automated_agent")],
        );
        f
    }

    fn batch(&self, writes_for: Option<&str>, agent: Option<&str>) -> graph::Batch {
        let facts = WriterFacts {
            writes_for: writes_for.map(str::to_string),
            acting_agent: agent.map(str::to_string),
            ..WriterFacts::nobody("a test")
        };
        self.design.batch(Duration::from_secs(10), facts).unwrap()
    }

    /// A record put directly with the properties given.
    fn put(&self, record_type: &str, id: &str, pairs: &[(&str, &str)]) {
        let mut batch = self.batch(None, None);
        let properties: Properties = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
            .collect();
        batch
            .put_record(record_type, id, properties, Expect::New)
            .unwrap();
        batch.commit().unwrap();
    }

    /// `tool` with `args`, for the person `writes_for` through the agent `agent`, each when named: a write in a batch
    /// of its own, credited and committed on a reply, as the call path does. A refusal fails the test, so every call
    /// here is one that is answered.
    fn call(
        &self,
        tool: &str,
        args: Value,
        writes_for: Option<&str>,
        agent: Option<&str>,
    ) -> Value {
        let identity = self.design.identity();
        // `budget_chars` is taken out of the arguments and handed over, as the call path does.
        let mut args = args.as_object().cloned().unwrap();
        let budget_chars = args.remove("budget_chars").and_then(|v| v.as_u64());
        let given = Given {
            args,
            design: &identity,
            views: &self.views,
            search: &self.search,
            budget_chars,
            files: Files::Served,
            today: "2026-12-21".into(),
            transport: tools::arguments::Transport::Session,
            session: Session::default(),
        };
        let answer = match served_tool(tool).unwrap().handler {
            Handler::Writes(handler) => {
                let mut batch = self.batch(writes_for, agent);
                let answer = handler(&given, &mut batch);
                if matches!(answer, Answer::Reply(_)) {
                    kinds::common::credit::credit(&mut batch).unwrap();
                    batch.commit().unwrap();
                } else {
                    batch.discard();
                }
                answer
            }
            Handler::Reads(handler) => handler(&given, &self.design.view()),
            Handler::ReadsPlaced(handler) => handler(&given, &self.design.view(), None),
            _ => unreachable!("no call here imports, or is a tool of `hub`"),
        };
        match answer {
            Answer::Reply(Reply::Data(map)) => {
                let reply = Value::Object(map);
                // Of the twelve tools whose replies may hold the member, each top field is reflow2's or named.
                if !members_beside_a_writer(tool).is_empty() {
                    let unnamed: Vec<String> = unnamed(tool, &reply)
                        .into_iter()
                        .filter(|field| !NOT_CAPTURED.contains(&(tool, field.as_str())))
                        .collect();
                    assert!(
                        unnamed.is_empty(),
                        "{tool}: a top field nobody named: {unnamed:?}"
                    );
                }
                reply
            }
            other => panic!("{tool} was not answered: {other:?}"),
        }
    }

    /// The author link from `from` to `to`, as stored.
    fn stored_link(&self, from: &str, to: &str) -> Properties {
        use graph::Reader as _;
        self.design
            .view()
            .link("AUTHORED_BY", from, to)
            .unwrap()
            .unwrap_or_else(|| panic!("no author link {from} -> {to}"))
            .properties
    }

    fn requirement(&self, id: &str) {
        self.put(
            "Requirement",
            id,
            &[
                ("name", id),
                ("statement", "A made-up requirement."),
                ("status", "proposed"),
            ],
        );
    }
}

fn unknown(field: &str) -> Value {
    json!({ field: "unknown agent" })
}

/// The row of `get_node`'s links for the author link between `from` and `to`.
fn author_row<'a>(read: &'a Value, from: &str, to: &str) -> &'a Value {
    read["edges"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["edge_type"] == "AUTHORED_BY" && r["from_id"] == from && r["to_id"] == to)
        .unwrap_or_else(|| panic!("no row {from} -> {to}: {read}"))
}

/// (a): an author link with no agent named says so beside reflow2's fields, in each reply that shows it; with the
/// agent named, or written by an agent in its own name, the reply is reflow2's.
#[test]
fn an_author_link_with_no_agent_named_says_unknown_agent_beside_reflow2s_fields() {
    let f = Fixture::new();
    for id in ["req:plain", "req:through", "req:by-the-agent", "req:both"] {
        f.requirement(id);
    }
    // `authored_by` with no agent named, and through the agent.
    let plain = f.call(
        "authored_by",
        json!({"from_id": "req:plain", "contributor_id": "who:ann"}),
        None,
        None,
    );
    assert_eq!(plain[MEMBER], unknown("authored_via"), "{plain}");
    assert_eq!(plain["properties"], json!({"roles": ["author"]}), "{plain}");
    let through = f.call(
        "authored_by",
        json!({"from_id": "req:through", "contributor_id": "who:ann"}),
        None,
        Some("who:bot"),
    );
    assert!(through.get(MEMBER).is_none(), "{through}");
    assert_eq!(
        through["properties"],
        json!({"roles": ["author"], "authored_via": ["who:bot"]})
    );
    // An agent writing in its own name: reflow2 records no agent beside it, and the agent is the writer shown.
    let by_the_agent = f.call(
        "authored_by",
        json!({"from_id": "req:by-the-agent", "contributor_id": "who:bot"}),
        None,
        Some("who:bot"),
    );
    assert!(by_the_agent.get(MEMBER).is_none(), "{by_the_agent}");
    // Two roles on one link: the author's agent named, the approver's not.
    f.call(
        "authored_by",
        json!({"from_id": "req:both", "contributor_id": "who:ben"}),
        None,
        Some("who:bot"),
    );
    let both = f.call(
        "authored_by",
        json!({"from_id": "req:both", "contributor_id": "who:ben", "role": "approver"}),
        None,
        None,
    );
    assert_eq!(both[MEMBER], unknown("approved_via"), "{both}");
    // The reply with the member taken off is the link as stored, in reflow2's shape.
    assert_eq!(
        without_added("authored_by", plain.clone()),
        json!({"edge_type": "AUTHORED_BY", "from_id": "req:plain", "graph_id": "7777777777777777",
               "properties": {"roles": ["author"]}, "to_id": "who:ann"})
    );

    // `get_node`'s rows: from the record credited, and from the contributor, the same.
    let read = f.call(
        "get_node",
        json!({"id": "req:plain", "include_edges": true}),
        None,
        None,
    );
    assert_eq!(
        author_row(&read, "req:plain", "who:ann")[MEMBER],
        unknown("authored_via")
    );
    let ann = f.call(
        "get_node",
        json!({"id": "who:ann", "include_edges": true}),
        None,
        None,
    );
    assert_eq!(
        author_row(&ann, "req:plain", "who:ann")[MEMBER],
        unknown("authored_via")
    );
    assert!(
        author_row(&ann, "req:through", "who:ann")
            .get(MEMBER)
            .is_none(),
        "{ann}"
    );
    let bot = f.call(
        "get_node",
        json!({"id": "who:bot", "include_edges": true}),
        None,
        None,
    );
    assert!(
        author_row(&bot, "req:by-the-agent", "who:bot")
            .get(MEMBER)
            .is_none(),
        "{bot}"
    );
    // Every other row, and the record itself, are reflow2's: the member is on the author link with no agent alone.
    let mut members = Vec::new();
    for row in ann["edges"]["items"].as_array().unwrap() {
        if row.get(MEMBER).is_some() {
            members.push(row["from_id"].as_str().unwrap().to_string());
        }
    }
    assert_eq!(members, ["req:plain"]);
    assert!(ann["node"].get(MEMBER).is_none(), "{ann}");

    // Nothing stored changes: the links hold what reflow2 would hold.
    assert_eq!(
        serde_json::to_value(f.stored_link("req:plain", "who:ann")).unwrap(),
        json!({"roles": ["author"]})
    );
}

/// (a), in the other replies that show an author link: `create_edge`, `create_edges` and `draw_edges` say it as
/// `authored_by` does, and a link of any other type is never given the member.
#[test]
fn the_other_writes_that_show_an_author_link_say_it_as_authored_by_does() {
    let f = Fixture::new();
    for id in ["req:one", "req:two", "req:three", "req:four"] {
        f.requirement(id);
    }
    let one = f.call(
        "create_edge",
        json!({"edge_type": "AUTHORED_BY", "from_id": "req:one", "to_id": "who:ann",
               "props": {"roles": ["author"]}}),
        None,
        None,
    );
    assert_eq!(one[MEMBER], unknown("authored_via"), "{one}");
    let other = f.call(
        "create_edge",
        json!({"edge_type": "DEPENDS_ON", "from_id": "req:one", "to_id": "req:two"}),
        None,
        None,
    );
    assert!(other.get(MEMBER).is_none(), "{other}");
    let many = f.call(
        "create_edges",
        json!({"edges": [
            {"edge_type": "AUTHORED_BY", "from_id": "req:two", "to_id": "who:ann", "props": {"roles": ["author"]}},
            {"edge_type": "AUTHORED_BY", "from_id": "req:two", "to_id": "who:bot", "props": {"roles": ["author"]}}]}),
        None,
        None,
    );
    let items = many["items"].as_array().unwrap();
    assert_eq!(items[0][MEMBER], unknown("authored_via"), "{many}");
    assert!(
        items[1].get(MEMBER).is_none(),
        "the writer is an agent: {many}"
    );
    let drawn = f.call(
        "draw_edges",
        json!({"edges": [
            {"tool": "authored_by", "arguments": {"from_id": "req:three", "contributor_id": "who:ann"}},
            {"tool": "depends_on", "arguments": {"from_id": "req:three", "to_id": "req:four"}}]}),
        None,
        None,
    );
    let written = drawn["written"].as_array().unwrap();
    assert_eq!(
        written[0]["reply"][MEMBER],
        unknown("authored_via"),
        "{drawn}"
    );
    assert!(written[1]["reply"].get(MEMBER).is_none(), "{drawn}");
    let through = f.call(
        "draw_edges",
        json!({"edges": [
            {"tool": "authored_by", "arguments": {"from_id": "req:four", "contributor_id": "who:ann"}}]}),
        None,
        Some("who:bot"),
    );
    assert!(
        through["written"][0]["reply"].get(MEMBER).is_none(),
        "{through}"
    );
    // Each reply with the member taken off holds none anywhere.
    for (tool, reply) in [
        ("create_edge", &one),
        ("create_edges", &many),
        ("draw_edges", &drawn),
    ] {
        assert!(
            !without_added(tool, reply.clone())
                .to_string()
                .contains(MEMBER),
            "{tool}"
        );
    }
}

/// (a), for a question's answer: every reply that shows it, field by field or as the record whole, says so when no
/// agent was recorded for it, and says nothing when one was, when the answerer is an agent, or before it is answered.
#[test]
fn a_question_answered_with_no_agent_named_says_unknown_agent_wherever_it_is_shown() {
    let f = Fixture::new();
    f.requirement("req:open");
    for (id, agent) in [
        ("question:plain", None),
        ("question:through", Some("who:bot")),
    ] {
        let asked = f.call(
            "ask_question",
            json!({"id": id, "question": "Which valve is it?", "asked_of": "who:ann", "about": ["req:open"],
                   "context_setter": "A made-up question."}),
            None,
            None,
        );
        assert!(asked.get(MEMBER).is_none(), "not answered yet: {asked}");
        let answered = f.call(
            "answer_question",
            json!({"question_id": id, "answer": "The brass one.", "answered_by": "who:ann"}),
            None,
            agent,
        );
        match agent {
            None => assert_eq!(answered[MEMBER], unknown("answered_via"), "{answered}"),
            Some(_) => assert!(answered.get(MEMBER).is_none(), "{answered}"),
        }
    }
    // Asked again, the question keeps its answer, and says so again.
    let again = f.call(
        "ask_question",
        json!({"id": "question:plain", "question": "Which valve is it?", "asked_of": "who:ann",
               "about": ["req:open"], "context_setter": "A made-up question."}),
        None,
        None,
    );
    assert_eq!(again[MEMBER], unknown("answered_via"), "{again}");
    // The record read whole.
    let read = f.call("get_node", json!({"id": "question:plain"}), None, None);
    assert_eq!(read["node"][MEMBER], unknown("answered_via"), "{read}");
    assert!(read["node"]["properties"].get("answered_via").is_none());
    let through = f.call("get_node", json!({"id": "question:through"}), None, None);
    assert!(through["node"].get(MEMBER).is_none(), "{through}");
    assert_eq!(through["node"]["properties"]["answered_via"], "who:bot");
    let scanned = f.call("scan_nodes", json!({"node_type": "Question"}), None, None);
    let members: Vec<&Value> = scanned["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| &r[MEMBER])
        .collect();
    assert_eq!(
        members,
        [&unknown("answered_via"), &Value::Null],
        "{scanned}"
    );
    let brief = f.call(
        "scan_nodes",
        json!({"node_type": "Question", "brief": true}),
        None,
        None,
    );
    assert!(
        !brief.to_string().contains(MEMBER),
        "a record in brief shows no answerer: {brief}"
    );
    // The questions still open, field by field: an answered one is listed while the finding it was asked about is
    // open, so two are put as a question about a finding is kept, one answered with no agent and one through it.
    let gaps = f.call("detect_gaps", json!({}), None, None);
    let gap = gaps["items"][0]["id"]
        .as_str()
        .expect("a finding is open")
        .to_string();
    for (id, via) in [
        ("question:gap-plain", None),
        ("question:gap-through", Some("who:bot")),
    ] {
        let mut pairs = vec![
            ("question", "Which pipe is it?"),
            ("gap_id", gap.as_str()),
            ("asked_of", "who:ann"),
            ("asked_at", "2026-12-21"),
            ("status", "answered"),
            ("answer", "The copper one."),
            ("answered_by", "who:ann"),
        ];
        if let Some(via) = via {
            pairs.push(("answered_via", via));
        }
        f.put("Question", id, &pairs);
    }
    let open = f.call("open_questions", json!({}), None, None);
    let rows: Vec<(&str, &Value)> = open["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["status"] == "answered")
        .map(|r| (r["question_id"].as_str().unwrap(), &r[MEMBER]))
        .collect();
    assert_eq!(
        rows,
        [
            ("question:gap-plain", &unknown("answered_via")),
            ("question:gap-through", &Value::Null)
        ],
        "{open}"
    );
    for row in open["items"].as_array().unwrap() {
        if row["status"] != "answered" {
            assert!(row.get(MEMBER).is_none(), "{row}");
        }
    }
}

/// (a), where a question is written or edited whole: `create_node`, `create_nodes` and `replace_text` give the
/// record, and say it beside its properties; an answer given by an agent in its own name says nothing.
#[test]
fn a_question_written_or_edited_whole_says_it_beside_its_properties() {
    let f = Fixture::new();
    let one = f.call(
        "create_node",
        json!({"node_type": "Question", "id": "question:written",
               "props": {"question": "Is it copper?", "status": "answered", "answer": "Yes.",
                         "answered_by": "who:ben"}}),
        None,
        None,
    );
    assert_eq!(one[MEMBER], unknown("answered_via"), "{one}");
    let many = f.call(
        "create_nodes",
        json!({"nodes": [
            {"node_type": "Question", "id": "question:by-ben", "props": {"question": "Is it brass?",
             "status": "answered", "answer": "No.", "answered_by": "who:ben"}},
            {"node_type": "Question", "id": "question:by-the-agent", "props": {"question": "Is it steel?",
             "status": "answered", "answer": "No.", "answered_by": "who:bot"}},
            {"node_type": "Question", "id": "question:asked", "props": {"question": "Is it iron?"}}]}),
        None,
        None,
    );
    let items = many["items"].as_array().unwrap();
    assert_eq!(items[0][MEMBER], unknown("answered_via"), "{many}");
    assert!(
        items[1].get(MEMBER).is_none(),
        "the answerer is an agent: {many}"
    );
    assert!(items[2].get(MEMBER).is_none(), "not answered: {many}");
    let edited = f.call(
        "replace_text",
        json!({"node_id": "question:written", "field": "answer", "old": "Yes.", "new": "Yes, copper."}),
        None,
        None,
    );
    assert_eq!(edited["node"][MEMBER], unknown("answered_via"), "{edited}");
}

/// The member is outside every budget: a list fitted to a budget shows the same rows, with the same paging and
/// budget fields, as the same list where nothing is said, so the reply with the member taken off is reflow2's at any
/// budget. Each list is read twice, on two designs alike but for who wrote: Ann, a person, with no agent named, and
/// Bob, an agent in his own name, whose id and name are as long as hers.
#[test]
fn the_member_is_outside_every_budget() {
    let replies = |writer: &str| -> (Vec<String>, usize) {
        let f = Fixture::new();
        for i in 0..40 {
            f.requirement(&format!("req:r{i:02}"));
        }
        let items: Vec<Value> = (0..40)
            .map(|i| {
                json!({"tool": "authored_by",
                       "arguments": {"from_id": format!("req:r{i:02}"), "contributor_id": writer}})
            })
            .collect();
        let drawn = f.call(
            "draw_edges",
            json!({"edges": items, "budget_chars": 2000}),
            None,
            None,
        );
        let links: Vec<Value> = (1..40)
            .map(|i| json!({"edge_type": "DEPENDS_ON", "from_id": "req:r00", "to_id": format!("req:r{i:02}")}))
            .collect();
        f.call("create_edges", json!({"edges": links}), None, None);
        let read = f.call(
            "get_node",
            json!({"id": "req:r00", "include_edges": true, "budget_chars": 4000}),
            None,
            None,
        );
        for i in 0..30 {
            f.put(
                "Question",
                &format!("question:q{i:02}"),
                &[
                    ("question", "Which valve is it?"),
                    ("status", "answered"),
                    ("answer", "The brass one."),
                    ("answered_by", writer),
                ],
            );
        }
        let scanned = f.call(
            "scan_nodes",
            json!({"node_type": "Question", "budget_chars": 2000}),
            None,
            None,
        );
        let said = [&drawn, &read, &scanned]
            .iter()
            .map(|r| r.to_string().matches(MEMBER).count())
            .sum();
        let stripped = [
            ("draw_edges", drawn),
            ("get_node", read),
            ("scan_nodes", scanned),
        ]
        .into_iter()
        .map(|(tool, reply)| {
            without_added(tool, reply)
                .to_string()
                .replace("who:bob", "who:ann")
                .replace("\"Bob\"", "\"Ann\"")
        })
        .collect();
        (stripped, said)
    };
    let (ann, said_of_ann) = replies("who:ann");
    let (bob, said_of_bob) = replies("who:bob");
    // Said on the author link listed first (the rarest type comes first), and on some items and records.
    assert!(said_of_ann > 2, "the member is said of Ann's writing");
    assert_eq!(said_of_bob, 0, "nothing is said of an agent's own");
    for (ours, alike) in ann.iter().zip(&bob) {
        assert!(
            ours.contains("budget") || ours.contains("capped_by"),
            "a list fitted to its budget: {ours}"
        );
        assert_eq!(ours, alike);
    }
}

/// (c), and what is stored: no write is refused for naming no agent, the writer's credit is drawn with no agent, and
/// an export holds no member anywhere, so the file is reflow2's.
#[test]
fn no_write_is_refused_for_naming_no_agent_and_nothing_stored_changes() {
    let f = Fixture::new();
    // A write for a person, naming no agent: answered, and credited to them.
    let written = f.call(
        "add_requirement",
        json!({"id": "req:credited", "name": "Credited", "statement": "A requirement credited with no agent named."}),
        Some("who:ann"),
        None,
    );
    assert_eq!(written["node_id"], "req:credited", "{written}");
    assert_eq!(
        serde_json::to_value(f.stored_link("req:credited", "who:ann")).unwrap(),
        json!({"roles": ["author"]})
    );
    let read = f.call(
        "get_node",
        json!({"id": "req:credited", "include_edges": true}),
        None,
        None,
    );
    assert_eq!(
        author_row(&read, "req:credited", "who:ann")[MEMBER],
        unknown("authored_via")
    );
    // Through the agent, the credit names it, and the read says nothing more.
    f.call(
        "add_requirement",
        json!({"id": "req:through", "name": "Through", "statement": "A requirement credited through an agent."}),
        Some("who:ann"),
        Some("who:bot"),
    );
    let read = f.call(
        "get_node",
        json!({"id": "req:through", "include_edges": true}),
        None,
        None,
    );
    let row = author_row(&read, "req:through", "who:ann");
    assert!(row.get(MEMBER).is_none(), "{row}");
    assert_eq!(row["properties"]["authored_via"], json!(["who:bot"]));
    let export = f.call("export_graph", json!({}), None, None);
    assert!(
        !export.to_string().contains(MEMBER),
        "an export is as stored"
    );
    assert!(members_beside_a_writer("export_graph").is_empty());
}

/// The member is held to the one row that names it: the twelve tools called above are the row's, and its words are
/// `kinds`' own.
#[test]
fn the_member_is_the_one_the_list_names_for_these_tools() {
    for tool in [
        "get_node",
        "scan_nodes",
        "create_node",
        "create_nodes",
        "replace_text",
        "create_edge",
        "create_edges",
        "authored_by",
        "draw_edges",
        "ask_question",
        "answer_question",
        "open_questions",
    ] {
        let members = members_beside_a_writer(tool);
        assert!(members.contains(&MEMBER.to_string()), "{tool}: {members:?}");
    }
    for tool in [
        "what_next",
        "loop_status",
        "export_graph",
        "add_requirement",
    ] {
        assert!(members_beside_a_writer(tool).is_empty(), "{tool}");
    }
    assert_eq!(kinds::common::who_acted::UNKNOWN_AGENT, "unknown agent");
}
