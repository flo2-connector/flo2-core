//! `get_node` and `scan_nodes` read records as reflow2 0.105.0 reads them (detailed design 11; interface 4,
//! section 7), called here as `callpath` calls them: the arguments checked against the tool's published schema
//! first, `budget_chars` taken out, then the handler on a view.
//!
//! Restated from reflow2 0.105.0's tests of the same tools: `crates/reflow2-mcp/tests/get_node_reads_its_edges.rs`,
//! `discontinued_reaches_the_reader.rs`, `built_work_reads_as_built_on_the_wire.rs`, and in `tools.rs`
//! `a_read_too_large_to_return_says_what_it_left_out`, `a_single_node_larger_than_the_budget_is_still_returned`,
//! `brief_gives_the_shape_without_the_prose`, `an_explicit_limit_is_reported_as_the_reason_it_stopped`,
//! `an_unknown_node_type_is_refused_rather_than_answered_null`, `scan_nodes_filters_by_decomposition_level` and
//! `a_bad_level_is_refused_rather_than_answered_empty`. reflow2 wrote its records through its typed tools; here they
//! are written through a batch, which `add_capability` and the rest will do once they are served. Hand-made
//! fixtures only.

use std::time::Duration;

use graph::{Design, Expect, Properties, Value as GraphValue, WriterFacts, props};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler};

/// The type of the one record holding `id`: a link is put with each end's type (owner's word of 2026-12-08).
fn type_of<R: graph::Reader + ?Sized>(reader: &R, id: &str) -> String {
    match reader.record_by_id(id).unwrap() {
        graph::ById::One(record) => record.record_type,
        other => panic!("{id} is not held by one record: {other:?}"),
    }
}

type Row = (&'static str, String, Properties);

struct Fixture {
    design: Design,
    views: views::Views,
    index: search::Search,
}

fn empty() -> Fixture {
    let design = Design::in_memory(
        graph::settings(schema::the_schema()),
        "4444444444444444",
        "reads",
    )
    .unwrap();
    let views =
        views::Views::register(&design, kinds::common::definitions::view_definitions()).unwrap();
    let index = search::Search::attach(
        &design,
        kinds::common::definitions::search_definitions(),
        &search::IndexPlace::Memory,
        views.clone(),
    )
    .unwrap();
    Fixture {
        design,
        views,
        index,
    }
}

fn record(t: &'static str, id: &str, p: Properties) -> Row {
    (t, id.to_string(), p)
}

impl Fixture {
    fn put(&self, records: Vec<Row>, links: Vec<(&str, &str, &str, Properties)>) {
        let mut batch = self
            .design
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        for (t, id, p) in records {
            batch.put_record(t, &id, p, Expect::New).unwrap();
        }
        for (t, from, to, p) in links {
            let (ft, tt) = (type_of(&batch, from), type_of(&batch, to));
            batch.put_link(t, &ft, from, &tt, to, p).unwrap();
        }
        batch.commit().unwrap();
    }

    /// The call as `callpath` makes it: refused before it runs when its arguments do not fit the published
    /// schema; `budget_chars` taken out; then the handler. `Err` is a refusal's words.
    fn call(&self, tool: &str, args: Value) -> Result<Value, String> {
        let mut args = args.as_object().cloned().unwrap();
        let entry = captured_entry(tool).unwrap();
        let violations = check(&entry.input_schema, &args);
        if !violations.is_empty() {
            return Err(refusal(tool, &violations, Transport::Session));
        }
        let budget_chars = args.remove("budget_chars").and_then(|v| v.as_u64());
        self.run(tool, args, budget_chars)
    }

    /// The handler alone, with no check before it.
    fn run(
        &self,
        tool: &str,
        args: Map<String, Value>,
        budget_chars: Option<u64>,
    ) -> Result<Value, String> {
        let identity = self.design.identity();
        let given = Given {
            args,
            design: &identity,
            views: &self.views,
            search: &self.index,
            budget_chars,
            files: Files::Served,
            today: "2026-12-07".into(),
            transport: tools::arguments::Transport::Session,
            session: Default::default(),
        };
        let Handler::Reads(handler) = tools::served_tool(tool).expect("served").handler else {
            panic!("{tool} reads");
        };
        match handler(&given, &self.design.view()) {
            Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
            Answer::Refusal(w) | Answer::BadArguments(w) | Answer::BadArgumentsWithData(w, _) => {
                Err(w)
            }
            other => panic!("{tool}: {other:?}"),
        }
    }

    fn ok(&self, tool: &str, args: Value) -> Value {
        let shown = args.to_string();
        self.call(tool, args)
            .unwrap_or_else(|e| panic!("{tool} {shown} was refused: {e}"))
    }
}

// ---- get_node and its links -------------------------------------------------------------------------------

/// reflow2's `get_node_reads_its_edges` design: a requirement satisfied by a capability (with evidence), authored
/// by a contributor (with roles), and the subject of a finding (whose `subject_id` the store copies as a link).
fn linked() -> Fixture {
    let f = empty();
    let mut roles = Properties::new();
    roles.insert(
        "roles".into(),
        GraphValue::List(vec![GraphValue::String("author".into())]),
    );
    f.put(
        vec![
            record(
                "Requirement",
                "req:r",
                props! {"name" => "Read one node's edges", "statement" => "A node's edges can be read."},
            ),
            record(
                "Capability",
                "cap:c",
                props! {"name" => "An edge reader", "description" => "Reads a node's edges."},
            ),
            record("Contributor", "who:a", props! {"name" => "A. Person"}),
            record(
                "TemporalFact",
                "fact:f",
                props! {"name" => "A finding about req:r", "subject_id" => "req:r", "statement" => "measured"},
            ),
        ],
        vec![
            (
                "SATISFIES",
                "cap:c",
                "req:r",
                props! {"evidence" => "the reader returns every edge"},
            ),
            ("AUTHORED_BY", "req:r", "who:a", roles),
        ],
    );
    f
}

fn edge_of<'a>(reply: &'a Value, edge_type: &str) -> &'a Value {
    reply["edges"]["items"]
        .as_array()
        .expect("edges.items")
        .iter()
        .find(|e| e["edge_type"] == edge_type)
        .unwrap_or_else(|| panic!("no {edge_type} edge in {reply:#}"))
}

#[test]
fn without_include_edges_the_reply_is_unchanged_and_false_or_null_is_the_same_as_leaving_it_out() {
    let f = linked();
    let plain = f.ok("get_node", json!({"id": "req:r"}));
    assert_eq!(plain["node"]["as_read"].as_str().map(str::len), Some(12));
    let keys: Vec<&String> = plain.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["node"], "no edges block unless asked: {plain:#}");
    let mut as_reflow2s = plain["node"].clone();
    as_reflow2s.as_object_mut().unwrap().remove("as_read");
    assert_eq!(
        as_reflow2s,
        json!({
            "graph_id": "4444444444444444", "node_id": "req:r", "node_type": "Requirement",
            "properties": {"name": "Read one node's edges", "statement": "A node's edges can be read.",
                           "lineage": "original", "priority": "medium", "provenance": "authored",
                           "status": "proposed"},
            "discontinued": false
        }),
        "the record in reflow2's shape, its schema defaults filled by the store, with what is worked out \
         when it is read"
    );
    for off in [json!(false), Value::Null] {
        assert_eq!(
            f.ok("get_node", json!({"id": "req:r", "include_edges": off})),
            plain,
            "{off} is the same as leaving it out"
        );
    }
}

#[test]
fn include_edges_true_returns_every_link_with_its_other_end_and_evidence() {
    let f = linked();
    let got = f.ok("get_node", json!({"id": "req:r", "include_edges": true}));
    assert_eq!(
        got["node"]["node_id"], "req:r",
        "the record is still there: {got:#}"
    );

    let satisfies = edge_of(&got, "SATISFIES");
    assert_eq!(satisfies["direction"], "in");
    assert_eq!(satisfies["from_id"], "cap:c");
    assert_eq!(satisfies["to_id"], "req:r");
    assert_eq!(satisfies["other"]["node_type"], "Capability");
    assert_eq!(satisfies["other"]["name"], "An edge reader");
    assert_eq!(
        satisfies["properties"]["evidence"],
        "the reader returns every edge"
    );
    assert!(
        satisfies.get("argument").is_none(),
        "the link names no claim that argues for it"
    );

    let authored = edge_of(&got, "AUTHORED_BY");
    assert_eq!(authored["direction"], "out");
    assert_eq!(authored["other"]["node_id"], "who:a");

    let twin = edge_of(&got, "HAS_TEMPORAL_FACT");
    assert_eq!(twin["twin_of"], "TemporalFact.subject_id");

    let edges = &got["edges"];
    let total = edges["total"].as_u64().expect("total");
    assert_eq!(total, 3);
    assert_eq!(
        edges["returned"].as_u64(),
        Some(total),
        "everything fits: {edges:#}"
    );
    assert_eq!(edges["capped_by"], Value::Null);
    let counted: u64 = edges["by_type"]
        .as_object()
        .expect("by_type")
        .values()
        .map(|c| c["out"].as_u64().unwrap_or(0) + c["in"].as_u64().unwrap_or(0))
        .sum();
    assert_eq!(counted, total, "by_type counts every link: {edges:#}");
}

#[test]
fn a_filter_object_narrows_and_bounds_the_list() {
    let f = linked();
    let got = f.ok(
        "get_node",
        json!({"id": "req:r", "include_edges": {"direction": "in"}}),
    );
    let items = got["edges"]["items"].as_array().unwrap();
    assert!(!items.is_empty());
    assert!(items.iter().all(|e| e["direction"] == "in"), "{got:#}");

    let got = f.ok(
        "get_node",
        json!({"id": "req:r", "include_edges": {"edge_types": ["AUTHORED_BY"]}}),
    );
    let items = got["edges"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["edge_type"], "AUTHORED_BY");

    let got = f.ok(
        "get_node",
        json!({"id": "req:r", "include_edges": {"limit": 1}}),
    );
    assert_eq!(got["edges"]["returned"], 1);
    assert_eq!(got["edges"]["capped_by"], "limit");
    assert_eq!(got["edges"]["next_offset"], 1);

    let got = f.ok(
        "get_node",
        json!({"id": "req:r", "include_edges":
            {"exclude_edge_types": ["SATISFIES"], "offset": 0, "budget_chars": 30000}}),
    );
    assert!(
        got["edges"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["edge_type"] != "SATISFIES")
    );
}

#[test]
fn a_bad_filter_is_refused_naming_what_was_wrong() {
    let f = linked();
    // Refused by the published schema, before the handler runs.
    let e = f
        .call(
            "get_node",
            json!({"id": "req:r", "include_edges": {"direction": "up"}}),
        )
        .expect_err("an unknown direction is refused");
    assert!(e.contains("was refused before it ran"), "{e}");
    assert!(e.contains("up") && e.contains("both"), "{e}");

    let e = f
        .call(
            "get_node",
            json!({"id": "req:r", "include_edges": {"edge_type": ["SATISFIES"]}}),
        )
        .expect_err("an unknown filter key is refused, not ignored");
    assert!(e.contains("edge_type") && e.contains("edge_types"), "{e}");

    let e = f
        .call("get_node", json!({"id": "req:r", "include_edges": "yes"}))
        .expect_err("a string is neither true nor a filter");
    assert!(e.contains("include_edges"), "{e}");

    // Refused by the handler: the schema cannot know the link types.
    let e = f
        .call(
            "get_node",
            json!({"id": "req:r", "include_edges": {"edge_types": ["satisfies"]}}),
        )
        .expect_err("an unknown link type is refused, not matched against nothing");
    assert!(e.starts_with("Unknown edge type: \"satisfies\""), "{e}");
    assert!(e.contains("Did you mean SATISFIES"), "{e}");

    // And the handler holds on its own to what it parses, should it be called without the check.
    for bad in [
        json!({"direction": "up"}),
        json!("yes"),
        json!({"limit": -1}),
    ] {
        let mut args = json!({"id": "req:r"}).as_object().cloned().unwrap();
        args.insert("include_edges".into(), bad.clone());
        let e = f.run("get_node", args, None).expect_err("refused");
        assert!(e.contains("include_edges"), "{bad}: {e}");
    }
}

#[test]
fn an_absent_record_says_which_empty_on_every_path() {
    let f = linked();
    for (args, edges_asked) in [
        (json!({"id": "req:nope"}), false),
        (json!({"id": "req:nope", "node_type": "Requirement"}), false),
        (json!({"id": "req:nope", "include_edges": true}), true),
        (
            json!({"id": "req:nope", "node_type": "Requirement", "include_edges": true}),
            true,
        ),
    ] {
        let got = f.ok("get_node", args.clone());
        assert!(got["node"].is_null(), "{args} -> {got:#}");
        assert!(
            got["empty_because"]
                .as_str()
                .is_some_and(|w| w.contains("req:nope")),
            "an absent record is never a bare null: {args} -> {got:#}"
        );
        assert_eq!(
            got.get("edges"),
            edges_asked.then_some(&Value::Null),
            "asked for links, `edges` is null for no record; not asked, it is left out: {args} -> {got:#}"
        );
    }
    assert_eq!(
        f.ok("get_node", json!({"id": "req:nope"}))["empty_because"],
        "no node with id \"req:nope\" exists under ANY declared type, so this is \"not in this design\" \
         rather than \"present and blank\". Check the id, or find it by its words with search_design."
    );
    assert_eq!(
        f.ok(
            "get_node",
            json!({"id": "req:nope", "node_type": "Requirement", "include_edges": true})
        )["empty_because"],
        "no Requirement with id \"req:nope\" exists, and no node of any other type holds that id, so this \
         is \"not in this design\" rather than \"present and blank\", and there are no edges to read. Check \
         the id, or find it by its words with search_design."
    );

    let wrong_type = f.ok(
        "get_node",
        json!({"id": "req:r", "node_type": "Capability"}),
    );
    assert!(wrong_type["node"].is_null(), "{wrong_type:#}");
    assert_eq!(
        wrong_type["empty_because"],
        "no Capability with id \"req:r\" exists, but that id IS held as Requirement. Read it without \
         `node_type`, or with that type.",
        "names the type that does hold the id"
    );
}

#[test]
fn a_record_with_no_links_says_which_empty() {
    let f = linked();
    f.put(
        vec![record(
            "Requirement",
            "req:alone",
            props! {"name" => "Alone", "statement" => "No links."},
        )],
        vec![],
    );
    let got = f.ok(
        "get_node",
        json!({"id": "req:alone", "include_edges": true}),
    );
    assert_eq!(got["edges"]["total"], 0);
    assert!(
        got["edges"]["empty_because"]
            .as_str()
            .is_some_and(|w| w.contains("no edges at all")),
        "{got:#}"
    );
    let filtered = f.ok(
        "get_node",
        json!({"id": "req:r", "include_edges": {"edge_types": ["INCLUDES"]}}),
    );
    assert!(
        filtered["edges"]["empty_because"]
            .as_str()
            .is_some_and(|w| w.contains("match the filter")),
        "a filtered-away list says why: {filtered:#}"
    );
}

#[test]
fn an_unknown_record_type_is_refused_rather_than_answered_null() {
    let f = empty();
    f.put(
        vec![record(
            "DesignEpoch",
            "epoch:real",
            props! {"name" => "a real epoch", "epoch_type" => "revision", "sequence" => 1},
        )],
        vec![],
    );
    // reflow2's reproduction: the type name a session used.
    let e = f
        .call(
            "get_node",
            json!({"id": "epoch:real", "node_type": "Epoch"}),
        )
        .expect_err("an unknown type is refused, not answered null");
    assert!(
        e.contains("not a node type"),
        "it says the TYPE is unknown: {e}"
    );
    assert!(
        e.contains("Did you mean DesignEpoch?"),
        "and points at the one meant: {e}"
    );
    assert!(
        e.ends_with("Call `describe_schema` for the full vocabulary."),
        "{e}"
    );

    // Both controls: the refusal is about the type and nothing else.
    let found = f.ok(
        "get_node",
        json!({"id": "epoch:real", "node_type": "DesignEpoch"}),
    );
    assert_eq!(found["node"]["node_id"], "epoch:real");
    let absent = f.ok(
        "get_node",
        json!({"id": "epoch:nope", "node_type": "DesignEpoch"}),
    );
    assert!(
        absent["node"].is_null(),
        "an absent record under a real type is still null"
    );
}

#[test]
fn an_id_held_under_two_types_is_refused_rather_than_guessed() {
    let f = empty();
    f.put(
        vec![
            record(
                "Requirement",
                "twice",
                props! {"name" => "T1", "statement" => "S"},
            ),
            record(
                "Capability",
                "twice",
                props! {"name" => "T2", "description" => "D"},
            ),
        ],
        vec![],
    );
    let e = f
        .call("get_node", json!({"id": "twice"}))
        .expect_err("refused");
    assert!(
        e.starts_with(
            "id \"twice\" is held by MORE THAN ONE node type (Capability, Requirement). Refusing to guess"
        ),
        "{e}"
    );
    let one = f.ok(
        "get_node",
        json!({"id": "twice", "node_type": "Capability"}),
    );
    assert_eq!(one["node"]["properties"]["name"], "T2");
}

#[test]
fn budget_chars_holds_the_whole_reply_and_the_records_prose_gives_first() {
    let f = linked();
    f.put(
        vec![record(
            "Requirement",
            "req:long",
            props! {"name" => "Long", "statement" => "s".repeat(20_000)},
        )],
        vec![("DEPENDS_ON", "req:long", "req:r", Properties::new())],
    );
    let whole = f.ok("get_node", json!({"id": "req:long"}));
    assert_eq!(
        whole["node"]["properties"]["statement"]
            .as_str()
            .map(str::len),
        Some(20_000),
        "without budget_chars the record is whole"
    );
    assert!(whole.get("budget").is_none());

    let held = f.ok("get_node", json!({"id": "req:long", "budget_chars": 3000}));
    assert_eq!(held["node"]["node_id"], "req:long", "ids survive");
    assert_eq!(
        held["node"]["discontinued"], false,
        "and what is worked out"
    );
    assert!(
        held["node"]["properties"]["statement"]
            .as_str()
            .is_some_and(|s| s.len() < 20_000),
        "the prose gave: {held:#}"
    );
    assert_eq!(held["budget"]["applied"], true, "{held:#}");
    assert_eq!(held["budget"]["budget_chars"], 3000);

    // With links: the record and its links share the one budget, and every link is still counted.
    let both = f.ok(
        "get_node",
        json!({"id": "req:long", "include_edges": true, "budget_chars": 3000}),
    );
    assert_eq!(both["edges"]["total"], 1, "{both:#}");
    assert_eq!(
        both["edges"]["returned"], 1,
        "at least one link is always listed"
    );
    assert_eq!(both["budget"]["applied"], true);
}

// ---- What is worked out when a record is read ------------------------------------------------------------

/// reflow2's `discontinued_reaches_the_reader` design: a realized capability an accepted decision withdrew, and
/// one still live.
fn withdrawn() -> Fixture {
    let f = empty();
    f.put(
        vec![
            record(
                "Capability",
                "cap:store",
                props! {"name" => "Store bytes beside the design",
                        "description" => "Built, shipped, and later withdrawn.", "status" => "realized"},
            ),
            record(
                "Capability",
                "cap:live",
                props! {"name" => "Something still in use", "description" => "Never withdrawn.",
                        "status" => "realized"},
            ),
            record(
                "Decision",
                "dec:discontinue",
                props! {"name" => "The store is discontinued",
                        "decision" => "Built, shipped, correct, and used zero times.", "status" => "accepted"},
            ),
        ],
        vec![(
            "OBSOLETES",
            "dec:discontinue",
            "cap:store",
            Properties::new(),
        )],
    );
    f
}

fn find<'a>(items: &'a Value, id: &str) -> &'a Value {
    items
        .as_array()
        .expect("items")
        .iter()
        .find(|n| n["node_id"] == id)
        .unwrap_or_else(|| panic!("{id} is not in the scan"))
}

#[test]
fn a_withdrawn_record_reads_discontinued_in_a_scan_brief_or_full_and_in_get_node() {
    let f = withdrawn();
    for brief in [true, false] {
        let page = f.ok(
            "scan_nodes",
            json!({"node_type": "Capability", "brief": brief}),
        );
        assert_eq!(
            find(&page["items"], "cap:store")["discontinued"],
            true,
            "brief={brief}: a scan is what a session reads first, and it carries the retirement"
        );
        let live = find(&page["items"], "cap:live");
        assert_eq!(
            live.get("discontinued"),
            Some(&json!(false)),
            "brief={brief}: a live record says false rather than leaving the field out"
        );
    }
    let got = f.ok(
        "get_node",
        json!({"id": "cap:store", "node_type": "Capability"}),
    );
    assert_eq!(got["node"]["discontinued"], true, "{got}");
    assert_eq!(
        got["node"]["properties"]["status"], "realized",
        "the stored status is the record of what was built, and is left exactly as it was"
    );
}

#[test]
fn only_an_accepted_decision_discontinues_and_on_any_type() {
    let f = empty();
    f.put(
        vec![
            record(
                "Capability",
                "cap:maybe",
                props! {"name" => "Argued about", "description" => "An agent proposed withdrawing this.",
                        "status" => "realized"},
            ),
            record(
                "Decision",
                "dec:proposed",
                props! {"name" => "Should we withdraw it?", "decision" => "Not settled.", "status" => "proposed"},
            ),
            record(
                "Capability",
                "cap:old",
                props! {"name" => "Superseded", "description" => "Replaced, not withdrawn.", "status" => "realized"},
            ),
            record(
                "Capability",
                "cap:new",
                props! {"name" => "The replacement", "description" => "Took over.", "status" => "realized"},
            ),
            record(
                "Requirement",
                "req:gone",
                props! {"name" => "A need we stopped having", "statement" => "Withdrawn by decision."},
            ),
            record(
                "Decision",
                "dec:drop",
                props! {"name" => "We no longer need it", "decision" => "Withdrawn.", "status" => "accepted"},
            ),
        ],
        vec![
            ("OBSOLETES", "dec:proposed", "cap:maybe", Properties::new()),
            ("OBSOLETES", "cap:new", "cap:old", Properties::new()),
            ("OBSOLETES", "dec:drop", "req:gone", Properties::new()),
        ],
    );
    let read = |id: &str| f.ok("get_node", json!({"id": id}))["node"]["discontinued"].clone();
    assert_eq!(
        read("cap:maybe"),
        false,
        "a proposed withdrawal has withdrawn nothing"
    );
    assert_eq!(
        read("cap:old"),
        false,
        "replacement is not withdrawal, and only a Decision withdraws"
    );
    assert_eq!(read("req:gone"), true, "it is not a capability-only field");
}

/// reflow2's `built_work_reads_as_built_on_the_wire` design: a planned component hosting one realized capability,
/// and one hosting nothing built.
fn hosted() -> Fixture {
    let f = empty();
    f.put(
        vec![
            record(
                "Component",
                "cmp:engine",
                props! {"name" => "Engine", "purpose" => "runs", "status" => "planned"},
            ),
            record(
                "Component",
                "cmp:idle",
                props! {"name" => "Idle", "purpose" => "waits", "status" => "planned"},
            ),
            record(
                "Capability",
                "cap:run",
                props! {"name" => "Run", "description" => "runs", "status" => "realized"},
            ),
            record(
                "Capability",
                "cap:wait",
                props! {"name" => "Wait", "description" => "waits", "status" => "planned"},
            ),
        ],
        vec![
            ("ALLOCATED_TO", "cap:run", "cmp:engine", Properties::new()),
            ("ALLOCATED_TO", "cap:wait", "cmp:idle", Properties::new()),
        ],
    );
    f
}

#[test]
fn get_node_on_a_component_carries_its_built_reading_beside_the_status() {
    let f = hosted();
    let r = f.ok("get_node", json!({"id": "cmp:engine"}));
    assert_eq!(
        r["node"]["properties"]["status"], "planned",
        "untouched: {r}"
    );
    assert_eq!(
        r["node"]["discontinued"], false,
        "every reading is kept: {r}"
    );
    assert_eq!(
        r["node"]["built_reading"],
        json!({"reads_as": "built", "capabilities_allocated": 1, "capabilities_built": 1,
               "files_built": 0, "checks_passing": 0})
    );
    let idle = f.ok("get_node", json!({"id": "cmp:idle"}));
    assert_eq!(
        idle["node"]["built_reading"]["reads_as"], "not_built",
        "{idle}"
    );
    let cap = f.ok("get_node", json!({"id": "cap:run"}));
    assert!(
        cap["node"].get("built_reading").is_none(),
        "only a Component carries it: {cap}"
    );
}

#[test]
fn scan_nodes_carries_the_built_reading_on_every_component_brief_or_full() {
    let f = hosted();
    for brief in [true, false] {
        let r = f.ok(
            "scan_nodes",
            json!({"node_type": "Component", "brief": brief}),
        );
        let items = r["items"].as_array().unwrap();
        assert_eq!(items.len(), 2, "{r}");
        for item in items {
            assert!(
                item["built_reading"]["reads_as"].is_string(),
                "brief={brief}: {item}"
            );
            assert_eq!(item["discontinued"], false, "{item}");
        }
        assert_eq!(
            find(&r["items"], "cmp:engine")["built_reading"]["reads_as"],
            "built"
        );
        for key in [
            "count",
            "total",
            "offset",
            "returned",
            "omitted",
            "capped_by",
            "brief",
        ] {
            assert!(r.get(key).is_some(), "the list keeps `{key}`: {r}");
        }
    }
    let caps = f.ok(
        "scan_nodes",
        json!({"node_type": "Capability", "brief": true}),
    );
    for item in caps["items"].as_array().unwrap() {
        assert!(item.get("built_reading").is_none(), "{item}");
    }
}

// ---- scan_nodes ---------------------------------------------------------------------------------------------

fn capabilities(f: &Fixture, n: usize, description: &str) {
    f.put(
        (0..n)
            .map(|i| {
                record(
                    "Capability",
                    &format!("cap:{i:02}"),
                    props! {"name" => format!("Capability {i}"), "description" => description,
                    "status" => "planned"},
                )
            })
            .collect(),
        vec![],
    );
}

#[test]
fn a_read_too_large_to_return_says_what_it_left_out() {
    let f = empty();
    capabilities(&f, 30, &"x".repeat(3_000));
    let page = f.ok("scan_nodes", json!({"node_type": "Capability"}));
    assert_eq!(
        page["total"], 30,
        "total is how many exist, not how many fit"
    );
    let returned = page["returned"].as_u64().unwrap();
    assert!(returned < 30, "the reply budget bites: {page}");
    assert!(returned > 0, "something comes back");
    assert_eq!(page["capped_by"], "size", "the cap names itself");
    assert_eq!(
        page["omitted"],
        30 - returned,
        "and counts what it withheld"
    );
    assert_eq!(page["next_offset"], returned, "and says where to resume");
    assert_eq!(page["count"], returned, "count keeps meaning items.len()");
    let chars = page.to_string().len();
    assert!(
        chars <= tools::answer::budget::DEFAULT_REPLY_BUDGET_CHARS,
        "the page fits the default budget: {chars}"
    );

    // Resuming from next_offset reaches the rest, and in id order.
    let rest = f.ok(
        "scan_nodes",
        json!({"node_type": "Capability", "offset": returned}),
    );
    assert!(rest["returned"].as_u64().unwrap() > 0, "{rest}");
    assert_eq!(rest["offset"], returned);
    assert_eq!(rest["items"][0]["node_id"], format!("cap:{returned:02}"));

    // A smaller budget lists fewer, and the page still fits it.
    let small = f.ok(
        "scan_nodes",
        json!({"node_type": "Capability", "budget_chars": 10_000}),
    );
    assert!(small["returned"].as_u64().unwrap() < returned, "{small}");
    assert!(small.to_string().len() <= 10_000);
}

#[test]
fn a_single_record_larger_than_the_budget_is_still_returned() {
    let f = empty();
    capabilities(&f, 1, &"y".repeat(60_000));
    let page = f.ok("scan_nodes", json!({"node_type": "Capability"}));
    assert_eq!(page["returned"], 1, "{}", page["capped_by"]);
    assert_eq!(page["omitted"], 0);
}

#[test]
fn brief_gives_the_shape_without_the_prose() {
    let f = empty();
    capabilities(&f, 1, &"z".repeat(5_000));
    let page = f.ok(
        "scan_nodes",
        json!({"node_type": "Capability", "brief": true}),
    );
    assert_eq!(page["brief"], true);
    assert_eq!(
        page["items"][0],
        json!({"node_id": "cap:00", "node_type": "Capability", "name": "Capability 0",
               "status": "planned", "discontinued": false}),
        "brief carries no prose"
    );
}

#[test]
fn an_explicit_limit_is_reported_as_the_reason_it_stopped() {
    let f = empty();
    capabilities(&f, 5, "small");
    let page = f.ok("scan_nodes", json!({"node_type": "Capability", "limit": 2}));
    assert_eq!(page["returned"], 2);
    assert_eq!(page["capped_by"], "limit");
    assert_eq!(page["omitted"], 3);
    assert_eq!(page["next_offset"], 2);

    let all = f.ok("scan_nodes", json!({"node_type": "Capability"}));
    assert_eq!(all["returned"], 5);
    assert_eq!(all["capped_by"], Value::Null);
    assert_eq!(all["next_offset"], Value::Null);
    assert_eq!(all["omitted"], 0);

    let past = f.ok(
        "scan_nodes",
        json!({"node_type": "Capability", "offset": 9}),
    );
    assert_eq!(
        (past["returned"].clone(), past["offset"].clone()),
        (json!(0), json!(5))
    );
}

fn components(f: &Fixture) {
    f.put(
        [
            ("cmp:sub-a", Some("subsystem")),
            ("cmp:sub-b", Some("subsystem")),
            ("cmp:leaf", Some("component")),
            // No level at all: the schema defaults it to `component`, so it answers to that filter.
            ("cmp:unset", None),
        ]
        .into_iter()
        .map(|(id, level)| {
            let mut p = props! {"name" => id, "purpose" => "x"};
            if let Some(level) = level {
                p.insert("level".into(), GraphValue::String(level.into()));
            }
            record("Component", id, p)
        })
        .collect(),
        vec![],
    );
}

#[test]
fn scan_nodes_filters_by_decomposition_level() {
    let f = empty();
    components(&f);
    let total = |level: Option<&str>| {
        let mut args = json!({"node_type": "Component", "brief": true});
        if let Some(level) = level {
            args["level"] = json!(level);
        }
        f.ok("scan_nodes", args)["total"].clone()
    };
    assert_eq!(total(Some("subsystem")), 2);
    assert_eq!(
        total(Some("component")),
        2,
        "an unset level answers to `component`"
    );
    assert_eq!(total(Some("system")), 0);
    assert_eq!(total(None), 4, "unfiltered still returns everything");

    // The level's count is of the matches, and its paging is too.
    let page = f.ok(
        "scan_nodes",
        json!({"node_type": "Component", "level": "subsystem", "limit": 1}),
    );
    assert_eq!(page["returned"], 1);
    assert_eq!(page["omitted"], 1);
    assert_eq!(page["capped_by"], "limit");
}

#[test]
fn a_bad_level_is_refused_rather_than_answered_empty_in_reflow2s_words() {
    let f = empty();
    components(&f);
    let e = f
        .call(
            "scan_nodes",
            json!({"node_type": "Component", "level": "susbystem", "brief": true}),
        )
        .expect_err("a misspelt rung is refused");
    assert_eq!(
        e,
        "`susbystem` is not a decomposition level. The ladder is: component ▸ subsystem ▸ system ▸ \
         system_of_systems ▸ enterprise."
    );
    let e = f
        .call(
            "scan_nodes",
            json!({"node_type": "Requirement", "level": "subsystem", "brief": true}),
        )
        .expect_err("only Component carries a level");
    // reflow2 0.105.0's words, with the two runs of 26 spaces its source left in them.
    let gap = " ".repeat(26);
    assert_eq!(
        e,
        format!(
            "`level` narrows the decomposition ladder and only `Component`{gap}carries one, so it cannot \
             filter `Requirement`. Drop `level`, or scan{gap}`Component`."
        )
    );
}

/// reflow2 0.105.0's description of `node_type` says an unknown type "is refused rather than answered empty";
/// its code answers it empty. flo2-core keeps the description, so it refuses, in `get_node`'s words (settled on
/// the owner's word of 2026-12-07; interface 10, section 8). A `level` on an unknown type is still refused in
/// reflow2's own words, as its code refuses it.
#[test]
fn an_unknown_type_is_refused_rather_than_answered_empty() {
    let f = empty();
    capabilities(&f, 2, "small");
    let e = f
        .call("scan_nodes", json!({"node_type": "Epoch"}))
        .expect_err("an unknown type is refused, not answered with an empty list");
    assert!(
        e.starts_with(
            "`Epoch` is not a node type in this schema, so an empty list here would mean \"no such TYPE\" \
             rather than \"none of that type\" — and those are different facts. Did you mean DesignEpoch?"
        ),
        "{e}"
    );
    assert!(e.contains("\n\nKnown node types: "), "{e}");
    assert!(
        e.ends_with("Call `describe_schema` for the full vocabulary."),
        "{e}"
    );
    // A known type that holds nothing is still answered empty: "none of that type" is a fact worth saying.
    let page = f.ok("scan_nodes", json!({"node_type": "DesignEpoch"}));
    assert_eq!(page["total"], 0);
    assert_eq!(page["items"], json!([]));
    // With `level`, reflow2's refusal of the level comes first, word for word.
    let e = f
        .call(
            "scan_nodes",
            json!({"node_type": "Epoch", "level": "system"}),
        )
        .expect_err("a level on any type but Component is refused");
    assert!(
        e.starts_with("`level` narrows the decomposition ladder"),
        "{e}"
    );
}
