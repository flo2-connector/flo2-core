//! `create_edge` writes one link through an ordinary batch with the schema's link checks, and refuses each fault
//! in reflow2 0.105.0's words with nothing written.
//!
//! The first paragraph of each refusal below is reflow2 0.105.0's own, captured from its program on 2026-12-06 on
//! the same records. The tail after it (what does accept the pair) is reflow2's too, except that it names a tool
//! only while flo2-core serves it: until then every link reads "draw it with `create_edge`". The pointer to
//! `describe_schema` is there since build 3 of 8 serves that tool, in reflow2's words (captured on 2026-12-07).

use std::time::Duration;

use graph::{Design, Expect, Reader as _, WriterFacts, props};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::served::{Files, Given};

struct Fixture {
    design: Design,
    views: views::Views,
    index: search::Search,
}

/// A served tool that reads, by its name: its handler as the served list holds it, which is the one way in.
fn reads(name: &str) -> fn(&Given<'_>, &graph::View) -> Answer {
    match tools::served_tool(name).map(|tool| tool.handler) {
        Some(tools::served::Handler::Reads(handler)) => handler,
        _ => panic!("`{name}` is not a served tool that reads"),
    }
}

/// A served tool that writes, by its name: its handler as the served list holds it, which is the one way in.
fn writes(name: &str) -> fn(&Given<'_>, &mut graph::Batch) -> Answer {
    match tools::served_tool(name).map(|tool| tool.handler) {
        Some(tools::served::Handler::Writes(handler)) => handler,
        _ => panic!("`{name}` is not a served tool that writes"),
    }
}

fn fixture() -> Fixture {
    let design = Design::in_memory(
        graph::settings(schema::the_schema()),
        "5555555555555555",
        "create_edge",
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
    let mut batch = design
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    for (t, id, p) in [
        (
            "Requirement",
            "req:a",
            props! {"name" => "A", "statement" => "S"},
        ),
        (
            "Capability",
            "cap:a",
            props! {"name" => "C", "description" => "D"},
        ),
        (
            "Component",
            "cmp:a",
            props! {"name" => "K", "purpose" => "P"},
        ),
        (
            "TemporalFact",
            "fact:a",
            props! {"subject_id" => "req:a", "statement" => "x"},
        ),
        (
            "Decision",
            "dec:a",
            props! {"name" => "Drop A", "decision" => "A goes", "status" => "accepted"},
        ),
    ] {
        batch.put_record(t, id, p, Expect::New).unwrap();
    }
    batch.commit().unwrap();
    Fixture {
        design,
        views,
        index,
    }
}

impl Fixture {
    /// The call as `callpath` runs a write: a batch, the handler, then commit on a reply and discard otherwise.
    fn create_edge(&self, args: Value) -> Answer {
        let identity = self.design.identity();
        let given = Given {
            args: args.as_object().cloned().unwrap(),
            design: &identity,
            views: &self.views,
            search: &self.index,
            budget_chars: None,
            files: Files::Served,
            today: "2026-12-07".into(),
            transport: tools::arguments::Transport::Session,
            session: Default::default(),
        };
        let mut batch = self
            .design
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        let answer = writes("create_edge")(&given, &mut batch);
        if answer.commits() {
            batch.commit().unwrap();
        } else {
            batch.discard();
        }
        answer
    }

    fn get_node(&self, id: &str) -> Map<String, Value> {
        let identity = self.design.identity();
        let given = Given {
            args: json!({"id": id}).as_object().cloned().unwrap(),
            design: &identity,
            views: &self.views,
            search: &self.index,
            budget_chars: None,
            files: Files::Served,
            today: "2026-12-07".into(),
            transport: tools::arguments::Transport::Session,
            session: Default::default(),
        };
        data(reads("get_node")(&given, &self.design.view()))
    }

    fn commit(&self) -> graph::CommitNumber {
        self.design.view().commit_number()
    }

    /// The refusal, and that nothing was written.
    fn refused(&self, args: Value) -> String {
        let before = self.commit();
        let words = match self.create_edge(args) {
            Answer::BadArguments(w) | Answer::BadArgumentsWithData(w, _) | Answer::Refusal(w) => w,
            other => panic!("not refused: {other:?}"),
        };
        assert_eq!(self.commit(), before, "nothing was written");
        words
    }
}

fn data(answer: Answer) -> Map<String, Value> {
    match answer {
        Answer::Reply(Reply::Data(map)) => map,
        other => panic!("not data: {other:?}"),
    }
}

fn first_paragraph(words: &str) -> &str {
    words.split("\n\n").next().unwrap()
}

#[test]
fn a_link_is_written_and_get_node_shows_it() {
    let f = fixture();
    assert_eq!(f.get_node("req:a")["node"]["discontinued"], false);
    let reply = data(
        f.create_edge(json!({"edge_type": "OBSOLETES", "from_id": "dec:a", "to_id": "req:a"})),
    );
    assert_eq!(
        Value::Object(reply),
        json!({"edge_type": "OBSOLETES", "from_id": "dec:a", "graph_id": "5555555555555555",
               "properties": {}, "to_id": "req:a"})
    );
    // An accepted decision's OBSOLETES withdraws what it names, and get_node reads it.
    assert_eq!(f.get_node("req:a")["node"]["discontinued"], true);
    assert!(
        f.design
            .view()
            .link("OBSOLETES", "dec:a", "req:a")
            .unwrap()
            .is_some()
    );
}

#[test]
fn a_links_defaults_are_filled_and_given_types_are_used() {
    let f = fixture();
    let reply = data(f.create_edge(
        json!({"edge_type": "ALLOCATED_TO", "from_id": "cap:a", "from_type": "Capability",
        "to_id": "cmp:a", "props": {"weight": 0.5, "note": "n"}}),
    ));
    assert_eq!(
        Value::Object(reply),
        json!({"edge_type": "ALLOCATED_TO", "from_id": "cap:a", "graph_id": "5555555555555555",
               "properties": {"note": "n", "weight": 0.5, "weight_basis": "estimated"}, "to_id": "cmp:a"})
    );
    // `properties` is the alias reflow2 serves for `props`.
    data(f.create_edge(
        json!({"edge_type": "SATISFIES", "from_id": "cap:a", "to_id": "req:a",
        "properties": {"evidence": "e"}}),
    ));
    let link = f
        .design
        .view()
        .link("SATISFIES", "cap:a", "req:a")
        .unwrap()
        .unwrap();
    assert_eq!(link.properties["evidence"].as_str(), Some("e"));
}

#[test]
fn an_unknown_link_type_is_refused_with_what_does_accept_the_pair() {
    let f = fixture();
    let words = f.refused(json!({"edge_type": "NO_SUCH", "from_id": "cap:a", "to_id": "req:a"}));
    assert!(
        words.starts_with(
            "Unknown edge type: NO_SUCH\n\nNo edge type names both Capability and Requirement in the schema, but \
             3 of the 18 below (listed first) DECLARE they are for this pair — their endpoint is open by design, \
             not by oversight, and for this pair such an edge is the modelled fit. Read its `hint`. The rest \
             accept the pair through a `*` wildcard and say nothing about meaning it.\n\nEdge types that accept \
             this pair, the modelled fits first:\n  GOVERNED_BY (declared for this pair) — * -> * — draw it with \
             `governed_by`\n      Source node is shaped or constrained by a target Decision, DesignRule or \
             Requirement. Anything in the design may be governed, which is why the source stays open.\n  \
             SATISFIES (declared for this pair) — * -> * — draw it with `create_edge`\n"
        ),
        "{words}"
    );
    assert!(
        words.ends_with(
            "\n  … and 6 more — call `describe_schema`.\n\nCall `describe_schema` for the full vocabulary."
        ),
        "{words}"
    );
}

#[test]
fn ends_of_the_wrong_types_are_refused() {
    let f = fixture();
    let words =
        f.refused(json!({"edge_type": "ALLOCATED_TO", "from_id": "req:a", "to_id": "cap:a"}));
    assert_eq!(
        first_paragraph(&words),
        "Invalid edge: ALLOCATED_TO cannot connect Requirement to Capability"
    );
    assert!(
        words.contains(
            "\n\nNOTHING IN THIS VOCABULARY IS FOR Requirement -> Capability. The 18 below accept the pair only \
             because an endpoint is the `*` wildcard, and none of them DECLARES itself for it: they will \
             validate, but validating is not the same as meaning what you intend. This is the honest 'ask for a \
             new edge type' answer — prefer leaving the edge out to asserting one that is wrong.\n\n"
        ),
        "{words}"
    );
}

#[test]
fn a_missing_end_is_refused() {
    let f = fixture();
    let words = f.refused(
        json!({"edge_type": "SATISFIES", "from_id": "cap:a", "to_id": "req:missing",
        "to_type": "Requirement"}),
    );
    assert_eq!(
        first_paragraph(&words),
        "Node not found: Requirement req:missing"
    );
    assert_eq!(
        f.refused(json!({"edge_type": "SATISFIES", "from_id": "cap:a", "to_id": "req:missing"})),
        "no node with id \"req:missing\" exists under any type, so `to_type` cannot be resolved from it. Check \
         the id; if you meant to CREATE this node, use its constructor."
    );
    // An end named under a type that does not hold it.
    let words = f.refused(
        json!({"edge_type": "SATISFIES", "from_id": "cap:a", "from_type": "Component",
        "to_id": "req:a"}),
    );
    assert_eq!(first_paragraph(&words), "Node not found: Component cap:a");
}

#[test]
fn the_copy_of_a_records_property_is_refused_naming_what_to_do() {
    let f = fixture();
    assert_eq!(
        f.refused(json!({"edge_type": "HAS_TEMPORAL_FACT", "from_id": "cap:a", "to_id": "fact:a"})),
        "HAS_TEMPORAL_FACT cap:a -> fact:a would disagree with TemporalFact.subject_id on 'fact:a', which names \
         'req:a'. HAS_TEMPORAL_FACT here is the COPY of that property, so the store draws it: set subject_id and \
         the edge follows. To say this TemporalFact ALSO concerns 'cap:a', draw ABOUT_ENTITY from 'fact:a' to \
         'cap:a' — that is the edge for it \
         (dec:has-temporal-fact-means-only-the-subject-and-also-concerns-is-about-entity)."
    );
}

/// The copy put again where it agrees with the property is answered as reflow2 0.105.0 answers it, with the
/// link's receipt, and writes nothing (interface 3 rule 8, reworded on the owner's word of 2026-12-06).
#[test]
fn the_copy_of_a_records_property_put_again_where_it_agrees_is_answered_and_writes_nothing() {
    let f = fixture();
    let before = f.commit();
    let reply = data(f.create_edge(
        json!({"edge_type": "HAS_TEMPORAL_FACT", "from_id": "req:a", "to_id": "fact:a"}),
    ));
    assert_eq!(
        Value::Object(reply),
        json!({"edge_type": "HAS_TEMPORAL_FACT", "from_id": "req:a", "graph_id": "5555555555555555",
               "properties": {}, "to_id": "fact:a"})
    );
    assert_eq!(f.commit(), before, "nothing was written");
}

#[test]
fn a_link_to_itself_its_type_does_not_allow_and_a_bad_value_are_refused() {
    let f = fixture();
    let words = f.refused(json!({"edge_type": "DEPENDS_ON", "from_id": "cmp:a", "to_id": "cmp:a"}));
    assert_eq!(
        first_paragraph(&words),
        "Validation error on edge DEPENDS_ON.endpoints: 'cmp:a' cannot be joined to itself by DEPENDS_ON: \
         DEPENDS_ON is a relation between two different nodes (the schema declares it irreflexive), so an edge \
         from a node to itself means nothing. Nothing was written. Name the other node it relates to; if you \
         meant to update this node, its own tool does that without drawing an edge."
    );
    let words = f.refused(
        json!({"edge_type": "ALLOCATED_TO", "from_id": "cap:a", "to_id": "cmp:a",
        "props": {"weight_basis": "nonsense"}}),
    );
    assert_eq!(
        first_paragraph(&words),
        "Validation error on edge ALLOCATED_TO.weight_basis: invalid enum value 'nonsense', expected one of \
         [\"estimated\", \"evidence\", \"measured\"]"
    );
    assert!(
        words.contains(
            "\n\n2 edge type(s) explicitly model Capability -> Component; these are listed first. Any others \
             accept the pair via a `*` wildcard endpoint.\n\n"
        ),
        "{words}"
    );
}
