//! One record's links, read back as links ([`tools::links`]): what `get_node` gives with `include_edges`.
//!
//! Restated from reflow2 0.105.0 `crates/reflow2-core/tests/one_nodes_edges_are_read_back_as_edges.rs`, calling
//! flo2-core's listing over a design in memory, with tests of the listing's order, its bounds and its notes
//! beside them. Hand-made fixtures only.

use std::time::Duration;

use graph::{Design, Expect, Properties, Reader as _, Value, WriterFacts, props};
use tools::links::{
    DEFAULT_EDGE_LIMIT, EDGE_ORDER, EdgeDirection, EdgeQuery, EdgeRow, EdgeSide, EdgesError,
    NodeEdges, node_edges,
};

/// The type of the one record holding `id`: a link is put with each end's type (owner's word of 2026-12-08).
fn type_of<R: graph::Reader + ?Sized>(reader: &R, id: &str) -> String {
    match reader.record_by_id(id).unwrap() {
        graph::ById::One(record) => record.record_type,
        other => panic!("{id} is not held by one record: {other:?}"),
    }
}

const BUDGET: usize = tools::answer::budget::DEFAULT_REPLY_BUDGET_CHARS;

type Row = (&'static str, String, Properties);

fn write(design: &Design, records: Vec<Row>, links: Vec<(&str, String, String, Properties)>) {
    let mut batch = design
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    for (t, id, p) in records {
        batch.put_record(t, &id, p, Expect::New).unwrap();
    }
    for (t, from, to, p) in links {
        let (ft, tt) = (type_of(&batch, &from), type_of(&batch, &to));
        batch.put_link(t, &ft, &from, &tt, &to, p).unwrap();
    }
    batch.commit().unwrap();
}

fn record(t: &'static str, id: &str, p: Properties) -> Row {
    (t, id.to_string(), p)
}

fn link(
    t: &'static str,
    from: &str,
    to: &str,
    p: Properties,
) -> (&'static str, String, String, Properties) {
    (t, from.to_string(), to.to_string(), p)
}

/// A requirement with one link of each kind an impact walk mishandles:
///
/// - `cap:c SATISFIES req:r`, with `evidence` (in);
/// - `req:r AUTHORED_BY who:a`, with `roles` (out, not traceability);
/// - `req:r DEPENDS_ON req:base`, with a `note` (out);
/// - `req:r HAS_TEMPORAL_FACT fact:f`, the copy of `fact:f.subject_id` (out; drawn by the store, never by hand).
fn design() -> Design {
    let design = Design::in_memory(
        graph::settings(schema::the_schema()),
        "7777777777777777",
        "links",
    )
    .unwrap();
    let mut roles = Properties::new();
    roles.insert(
        "roles".into(),
        Value::List(vec![Value::String("author".into())]),
    );
    write(
        &design,
        vec![
            record(
                "Requirement",
                "req:r",
                props! {"name" => "Read one node's edges", "statement" => "A node's edges can be read"},
            ),
            record(
                "Requirement",
                "req:base",
                props! {"name" => "A base need", "statement" => "Something req:r rests on"},
            ),
            record(
                "Capability",
                "cap:c",
                props! {"name" => "An edge reader", "description" => "Reads a node's edges"},
            ),
            record("Contributor", "who:a", props! {"name" => "A. Person"}),
            record(
                "TemporalFact",
                "fact:f",
                props! {"name" => "A finding about req:r", "subject_id" => "req:r", "statement" => "measured"},
            ),
        ],
        vec![
            link(
                "SATISFIES",
                "cap:c",
                "req:r",
                props! {"evidence" => "the reader returns every edge"},
            ),
            link("AUTHORED_BY", "req:r", "who:a", roles),
            link(
                "DEPENDS_ON",
                "req:r",
                "req:base",
                props! {"note" => "it cannot hold without the base"},
            ),
        ],
    );
    design
}

/// The evaluator, with nothing kept from another call.
fn reasoning(view: &graph::View) -> checks::reports::reasoning::Readings<'_> {
    checks::reports::reasoning::Readings::of(view, None).expect("the design is read")
}

fn read_with(design: &Design, id: &str, q: &EdgeQuery, budget: usize, spent: usize) -> NodeEdges {
    let view = design.view();
    let record = match view.record_by_id(id).unwrap() {
        graph::ById::One(r) => r,
        other => panic!("{id}: {other:?}"),
    };
    node_edges::<tools::AsItRuns>(&view, &reasoning(&view), &record, q, budget, spent)
        .expect("the links are read")
}

fn read(design: &Design, id: &str, q: &EdgeQuery) -> NodeEdges {
    read_with(design, id, q, BUDGET, 0)
}

fn row<'a>(e: &'a NodeEdges, edge_type: &str) -> &'a EdgeRow {
    e.items
        .iter()
        .find(|r| r.edge_type == edge_type)
        .unwrap_or_else(|| panic!("no {edge_type} link in {:#?}", e.items))
}

#[test]
fn every_link_comes_back_as_stored_with_its_other_end_and_its_own_properties() {
    let d = design();
    let e = read(&d, "req:r", &EdgeQuery::default());

    assert_eq!(e.total, 4, "four links are stored on req:r: {:#?}", e.items);
    assert_eq!(e.matched, 4);
    assert_eq!(e.returned, 4);
    assert_eq!(e.omitted, 0);
    assert_eq!(e.next_offset, None);
    assert_eq!(e.capped_by, None);
    assert!(e.empty_because.is_none());
    assert_eq!(e.order, EDGE_ORDER);

    let authored = row(&e, "AUTHORED_BY");
    assert_eq!(authored.direction, EdgeSide::Out);
    assert_eq!(
        (authored.from_id.as_str(), authored.to_id.as_str()),
        ("req:r", "who:a")
    );
    assert_eq!(authored.other.node_id, "who:a");
    assert_eq!(authored.other.node_type.as_deref(), Some("Contributor"));
    assert_eq!(authored.other.name.as_deref(), Some("A. Person"));
    assert!(authored.properties.contains_key("roles"));

    // In: the stored direction, not an impact label, and the evidence.
    let satisfies = row(&e, "SATISFIES");
    assert_eq!(satisfies.direction, EdgeSide::In);
    assert_eq!(
        (satisfies.from_id.as_str(), satisfies.to_id.as_str()),
        ("cap:c", "req:r")
    );
    assert_eq!(satisfies.other.node_type.as_deref(), Some("Capability"));
    assert_eq!(satisfies.other.name.as_deref(), Some("An edge reader"));
    assert_eq!(
        satisfies.properties.get("evidence").and_then(Value::as_str),
        Some("the reader returns every edge"),
        "a link's own evidence comes back with it"
    );
    assert!(
        satisfies.twin_of.is_none(),
        "an ordinary link is not a copy"
    );

    let depends = row(&e, "DEPENDS_ON");
    assert_eq!(depends.direction, EdgeSide::Out);
    assert_eq!(
        depends.properties.get("note").and_then(Value::as_str),
        Some("it cannot hold without the base")
    );

    // `by_type` covers every link, by direction.
    assert_eq!(e.by_type["SATISFIES"].incoming, 1);
    assert_eq!(e.by_type["SATISFIES"].out, 0);
    assert_eq!(e.by_type["AUTHORED_BY"].out, 1);
}

#[test]
fn a_stored_twin_is_listed_and_says_which_property_it_copies_from_either_end() {
    let d = design();
    let from_subject = read(&d, "req:r", &EdgeQuery::default());
    let twin = row(&from_subject, "HAS_TEMPORAL_FACT");
    assert_eq!(twin.direction, EdgeSide::Out);
    assert_eq!(twin.other.node_id, "fact:f");
    assert_eq!(twin.twin_of.as_deref(), Some("TemporalFact.subject_id"));
    assert_eq!(from_subject.twins, 1);
    assert!(
        from_subject.twins_note.is_some(),
        "a reply listing a copy says what a copy is"
    );

    // From the finding's side the property is on the record read.
    let from_fact = read(&d, "fact:f", &EdgeQuery::default());
    let twin = row(&from_fact, "HAS_TEMPORAL_FACT");
    assert_eq!(twin.direction, EdgeSide::In);
    assert_eq!(twin.other.node_id, "req:r");
    assert_eq!(twin.twin_of.as_deref(), Some("TemporalFact.subject_id"));
}

#[test]
fn a_filter_narrows_the_list_and_never_the_counts() {
    let d = design();
    let only_in = read(
        &d,
        "req:r",
        &EdgeQuery {
            direction: EdgeDirection::In,
            ..Default::default()
        },
    );
    assert_eq!(only_in.matched, 1);
    assert!(only_in.items.iter().all(|r| r.direction == EdgeSide::In));
    assert_eq!(only_in.total, 4, "the total is every link, filter or not");
    assert_eq!(only_in.filtered_out, 3);
    assert_eq!(only_in.by_type.len(), 4, "by_type is never filtered");

    let only_out = read(
        &d,
        "req:r",
        &EdgeQuery {
            direction: EdgeDirection::Out,
            ..Default::default()
        },
    );
    assert_eq!(only_out.matched, 3);
    assert!(only_out.items.iter().all(|r| r.direction == EdgeSide::Out));

    let kept = read(
        &d,
        "req:r",
        &EdgeQuery {
            edge_types: vec!["SATISFIES".into(), "AUTHORED_BY".into()],
            ..Default::default()
        },
    );
    let mut types: Vec<&str> = kept.items.iter().map(|r| r.edge_type.as_str()).collect();
    types.sort_unstable();
    assert_eq!(types, vec!["AUTHORED_BY", "SATISFIES"]);
    assert_eq!(
        kept.filter.edge_types.as_deref(),
        Some(&["SATISFIES".to_string(), "AUTHORED_BY".to_string()][..]),
        "the filter as applied is said back"
    );

    let dropped = read(
        &d,
        "req:r",
        &EdgeQuery {
            exclude_edge_types: vec!["AUTHORED_BY".into()],
            ..Default::default()
        },
    );
    assert_eq!(dropped.matched, 3);
    assert!(dropped.items.iter().all(|r| r.edge_type != "AUTHORED_BY"));
    assert_eq!(dropped.by_type["AUTHORED_BY"].out, 1);
}

#[test]
fn a_filter_naming_a_link_type_that_does_not_exist_is_refused_with_the_right_name() {
    let d = design();
    let view = d.view();
    let record = view.record("Requirement", "req:r").unwrap().unwrap();
    for (q, field) in [
        (
            EdgeQuery {
                edge_types: vec!["satisfies".into()],
                ..Default::default()
            },
            "edge_types",
        ),
        (
            EdgeQuery {
                exclude_edge_types: vec!["satisfies".into()],
                ..Default::default()
            },
            "exclude_edge_types",
        ),
    ] {
        let Err(EdgesError::Refused(msg)) =
            node_edges::<tools::AsItRuns>(&view, &reasoning(&view), &record, &q, BUDGET, 0)
        else {
            panic!("an unknown link type is refused, not matched against nothing");
        };
        assert!(
            msg.starts_with(&format!(
                "Unknown edge type: \"satisfies\" in include_edges.{field} is not an edge type in this schema, so \
                 filtering on it would answer \"no such edge\" for what is really \"no such type\". Did you mean \
                 SATISFIES? Known edge types: "
            )),
            "{msg}"
        );
        assert!(
            msg.contains(", SATISFIES, "),
            "every known name is listed: {msg}"
        );
    }
}

#[test]
fn an_empty_list_says_which_empty_it_is() {
    let d = design();
    write(
        &d,
        vec![record(
            "Requirement",
            "req:alone",
            props! {"name" => "Alone", "statement" => "Nothing links here"},
        )],
        vec![],
    );

    let none = read(&d, "req:alone", &EdgeQuery::default());
    assert_eq!((none.total, none.returned), (0, 0));
    assert_eq!(
        none.empty_because.as_deref(),
        Some(
            "This node has no edges at all, in either direction: nothing links to it and it links to nothing. \
             That is the whole answer, not a filter or a bound."
        )
    );

    let filtered = read(
        &d,
        "req:r",
        &EdgeQuery {
            direction: EdgeDirection::Out,
            edge_types: vec!["INCLUDES".into()],
            exclude_edge_types: vec!["SATISFIES".into()],
            ..Default::default()
        },
    );
    assert_eq!(
        filtered.empty_because.as_deref(),
        Some(
            "None of this node's 4 edge(s) match the filter (direction out, edge_types [\"INCLUDES\"], \
             excluding [\"SATISFIES\"]). `by_type` lists every edge it has."
        )
    );

    let counts_only = read(
        &d,
        "req:r",
        &EdgeQuery {
            limit: Some(0),
            ..Default::default()
        },
    );
    assert_eq!(counts_only.matched, 4);
    assert_eq!(counts_only.capped_by, Some("limit"));
    assert_eq!(
        counts_only.empty_because.as_deref(),
        Some("`limit` 0 asks for counts only: 4 edge(s) match, and `by_type` counts every edge.")
    );

    let past = read(
        &d,
        "req:r",
        &EdgeQuery {
            offset: 9,
            ..Default::default()
        },
    );
    assert_eq!(
        past.empty_because.as_deref(),
        Some("`offset` 9 is past the end: 4 edge(s) match. Start at 0.")
    );
    assert_eq!(past.filter.offset, 9, "the offset asked for is said back");
}

/// A release that INCLUDES many artifacts, and one rarer link.
fn release_design(artifacts: usize) -> Design {
    let design = Design::in_memory(
        graph::settings(schema::the_schema()),
        "8888888888888888",
        "a big release",
    )
    .unwrap();
    let mut records = vec![
        record("Release", "rel:big", props! {"name" => "A big release"}),
        record("Contributor", "who:a", props! {"name" => "A. Person"}),
    ];
    let mut links = vec![link("AUTHORED_BY", "rel:big", "who:a", Properties::new())];
    for i in 0..artifacts {
        let id = format!("art:{i:03}");
        records.push((
            "Artifact",
            id.clone(),
            props! {"name" => format!("artifact {i}")},
        ));
        links.push(link(
            "INCLUDES",
            "rel:big",
            &id,
            props! {"note" => "x".repeat(200)},
        ));
    }
    write(&design, records, links);
    design
}

#[test]
fn the_limit_bounds_the_list_and_says_where_to_resume() {
    let d = release_design(30);
    let first = read(
        &d,
        "rel:big",
        &EdgeQuery {
            limit: Some(10),
            ..Default::default()
        },
    );
    assert_eq!(first.total, 31);
    assert_eq!(first.returned, 10);
    assert_eq!(first.omitted, 21);
    assert_eq!(first.capped_by, Some("limit"));
    assert_eq!(first.next_offset, Some(10));
    assert_eq!(
        first.note.as_deref(),
        Some(
            "Listed 10 of 31 matching edge(s), stopped by `limit` 10. Resume with include_edges {\"offset\": \
             10}, raise `limit`, or narrow with `direction`, `edge_types` or `exclude_edge_types`. `total` and \
             `by_type` count every edge."
        )
    );

    // Paging is stable and covers every link exactly once.
    let mut seen: Vec<String> = Vec::new();
    let mut offset = 0;
    loop {
        let page = read(
            &d,
            "rel:big",
            &EdgeQuery {
                limit: Some(10),
                offset,
                ..Default::default()
            },
        );
        seen.extend(
            page.items
                .iter()
                .map(|r| format!("{} {}", r.edge_type, r.other.node_id)),
        );
        match page.next_offset {
            Some(n) => offset = n,
            None => break,
        }
    }
    let mut unique = seen.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(seen.len(), 31, "every link, once: {seen:?}");
    assert_eq!(unique.len(), 31);
    assert_eq!(
        DEFAULT_EDGE_LIMIT, 50,
        "the default bound is stated in the description"
    );
}

#[test]
fn a_dominant_type_is_listed_last_and_named_with_the_filter_that_drops_it() {
    let d = release_design(30);
    let e = read(
        &d,
        "rel:big",
        &EdgeQuery {
            limit: Some(5),
            ..Default::default()
        },
    );
    assert_eq!(
        e.items[0].edge_type, "AUTHORED_BY",
        "the rarest type comes first, so a bounded reply shows it"
    );
    let dominant = e
        .dominant
        .expect("INCLUDES holds 30 of 31 and the list was cut");
    assert_eq!(dominant.edge_type, "INCLUDES");
    assert_eq!((dominant.count, dominant.of), (30, 31));
    assert_eq!(
        dominant.note,
        "INCLUDES is 30 of the 31 matching edges, so it is listed last, after every rarer type, and this reply \
         could not show them all. Pass include_edges {\"exclude_edge_types\": [\"INCLUDES\"]} to drop it, or \
         {\"edge_types\": [\"INCLUDES\"]} to page through it alone."
    );

    // The filter it names does what it says.
    let without = read(
        &d,
        "rel:big",
        &EdgeQuery {
            exclude_edge_types: vec!["INCLUDES".into()],
            ..Default::default()
        },
    );
    assert_eq!(without.matched, 1);
    assert!(without.dominant.is_none());
    assert_eq!(without.by_type["INCLUDES"].out, 30, "and still counts it");

    // A list that showed everything has nothing to warn about.
    let whole = read(&d, "rel:big", &EdgeQuery::default());
    assert!(whole.dominant.is_none());
}

#[test]
fn the_reply_budget_bounds_the_list_by_size_and_lists_each_link_whole() {
    let d = release_design(30);
    let small = read_with(&d, "rel:big", &EdgeQuery::default(), 4_000, 0);
    assert_eq!(small.capped_by, Some("size"));
    assert!(small.returned >= 1, "at least one link is always listed");
    assert!(small.returned < 31);
    assert_eq!(small.omitted, 31 - small.returned);
    assert_eq!(small.next_offset, Some(small.returned));
    assert!(
        small
            .items
            .iter()
            .filter(|r| r.edge_type == "INCLUDES")
            .all(|r| r.properties.get("note").and_then(Value::as_str) == Some(&"x".repeat(200))),
        "a link is listed whole, never with its prose cut"
    );
    let chars = serde_json::to_string(&small).unwrap().len();
    assert!(
        chars <= 4_000,
        "the reply fits the budget it was given: {chars} characters"
    );
    assert_eq!(
        small.note.as_deref(),
        Some(
            format!(
                "Listed {n} of 31 matching edge(s): the next would pass the reply budget of 4000 characters. Each \
                 edge is listed whole, with its evidence, or not at all. Resume with include_edges {{\"offset\": \
                 {n}}}, raise `budget_chars` if this client has the room, or narrow with `direction`, `edge_types` \
                 or `exclude_edge_types`. `total` and `by_type` count every edge.",
                n = small.returned
            )
            .as_str()
        )
    );

    // Even a budget smaller than one link lists one.
    let tiny = read_with(&d, "rel:big", &EdgeQuery::default(), 10, 0);
    assert_eq!(tiny.returned, 1);
    assert_eq!(tiny.capped_by, Some("size"));
}

/// A store can still hold a link from a record to itself where the relation cannot hold to itself: no door
/// writes one, but an import keeps one a document written before the rule holds, and names it. The listing
/// counts it once. As reflow2 does, the document is this design's own export with the link added, restored into
/// a new design through `exchange`.
#[test]
fn a_link_from_a_record_to_itself_is_one_link() {
    let mut doc = exchange::export(&design().view(), "7777777777777777", false).unwrap();
    doc.edges.push(exchange::ExportedEdge {
        edge_type: "DEPENDS_ON".into(),
        from_id: "req:base".into(),
        last_written: None,
        properties: Properties::new(),
        to_id: "req:base".into(),
    });
    let d = Design::in_memory(
        graph::settings(schema::the_schema()),
        "7777777777777777",
        "links",
    )
    .unwrap();
    exchange::import(
        &d,
        &doc,
        exchange::ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("a test"),
        Duration::from_secs(10),
    )
    .expect("a document holding a link to itself restores");
    assert!(
        d.view()
            .link("DEPENDS_ON", "req:base", "req:base")
            .unwrap()
            .is_some(),
        "the import kept the link"
    );
    let e = read(&d, "req:base", &EdgeQuery::default());
    // req:r DEPENDS_ON req:base (in), and the link to itself.
    assert_eq!(e.total, 2, "{:#?}", e.items);
    assert_eq!(e.matched, 2);
    assert_eq!(e.returned, 2, "listed once with both directions asked");
    assert_eq!(e.by_type["DEPENDS_ON"].out, 1, "it counts on both sides");
    assert_eq!(e.by_type["DEPENDS_ON"].incoming, 2);
    let only_in = read(
        &d,
        "req:base",
        &EdgeQuery {
            direction: EdgeDirection::In,
            ..Default::default()
        },
    );
    assert_eq!(
        only_in.matched, 2,
        "the link to itself also arrives at the record"
    );
}

#[test]
fn what_the_caller_already_sends_comes_out_of_the_same_budget() {
    // get_node sends the record whole beside the links, so the links get what is left: a record that has
    // spent most of the budget leaves room for fewer.
    let d = release_design(30);
    let roomy = read_with(&d, "rel:big", &EdgeQuery::default(), 12_000, 0);
    let crowded = read_with(&d, "rel:big", &EdgeQuery::default(), 12_000, 8_000);
    assert!(
        crowded.returned < roomy.returned,
        "{} links with nothing spent, {} with 8,000 of 12,000 spent",
        roomy.returned,
        crowded.returned
    );
    assert_eq!(
        crowded.budget_chars, 12_000,
        "the budget reported is the one asked for"
    );
    let chars = serde_json::to_string(&crowded).unwrap().len();
    assert!(
        chars + 8_000 <= 12_000,
        "together they fit: {chars} + 8,000"
    );
}

// ---- The order, the other end, and the notes ------------------------------------------------------------

#[test]
fn the_order_is_the_rarest_type_first_then_the_type_then_out_before_in_then_the_other_ends_id() {
    let d = Design::in_memory(
        graph::settings(schema::the_schema()),
        "9999999999999999",
        "order",
    )
    .unwrap();
    write(
        &d,
        vec![
            record(
                "Requirement",
                "req:m",
                props! {"name" => "M", "statement" => "S"},
            ),
            record(
                "Requirement",
                "req:a",
                props! {"name" => "A", "statement" => "S"},
            ),
            record(
                "Requirement",
                "req:b",
                props! {"name" => "B", "statement" => "S"},
            ),
            record(
                "Requirement",
                "req:z",
                props! {"name" => "Z", "statement" => "S"},
            ),
            record(
                "Capability",
                "cap:x",
                props! {"name" => "X", "description" => "D"},
            ),
        ],
        vec![
            // DEPENDS_ON: two out (to req:z and req:a) and one in (from req:b): three, the commonest.
            link("DEPENDS_ON", "req:m", "req:z", Properties::new()),
            link("DEPENDS_ON", "req:m", "req:a", Properties::new()),
            link("DEPENDS_ON", "req:b", "req:m", Properties::new()),
            // SATISFIES and BLOCKS: one each, so the tie is broken by the type's name.
            link("SATISFIES", "cap:x", "req:m", Properties::new()),
            link("BLOCKS", "req:m", "req:b", Properties::new()),
        ],
    );
    let e = read(&d, "req:m", &EdgeQuery::default());
    let listed: Vec<(String, EdgeSide, String)> = e
        .items
        .iter()
        .map(|r| (r.edge_type.clone(), r.direction, r.other.node_id.clone()))
        .collect();
    assert_eq!(
        listed,
        vec![
            ("BLOCKS".to_string(), EdgeSide::Out, "req:b".to_string()),
            ("SATISFIES".to_string(), EdgeSide::In, "cap:x".to_string()),
            ("DEPENDS_ON".to_string(), EdgeSide::Out, "req:a".to_string()),
            ("DEPENDS_ON".to_string(), EdgeSide::Out, "req:z".to_string()),
            ("DEPENDS_ON".to_string(), EdgeSide::In, "req:b".to_string()),
        ]
    );
    // The order counts the links the filter kept, not every link: without DEPENDS_ON out, DEPENDS_ON is one
    // of three types holding one link each, and is listed by its name.
    let narrowed = read(
        &d,
        "req:m",
        &EdgeQuery {
            direction: EdgeDirection::In,
            ..Default::default()
        },
    );
    let types: Vec<&str> = narrowed
        .items
        .iter()
        .map(|r| r.edge_type.as_str())
        .collect();
    assert_eq!(types, vec!["DEPENDS_ON", "SATISFIES"]);
}

/// An other end held under two types is never guessed between: `node_type` is `null` and `held_by` names both.
/// reflow2 also marks an other end no record holds (`missing`); flo2-core keeps the field, but its store refuses
/// a link to an id no record holds and deletes a record's links with it (`graph`'s batch), so the mark is shown
/// here only to be absent.
#[test]
fn an_other_end_held_under_two_types_names_its_holders_and_is_never_guessed() {
    let d = design();
    // Two records of different types under one id, which the typed-prefix convention forbids and the store
    // allows.
    write(
        &d,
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
    // The caller names the end's type, as reflow2's core is told it; the link is stored under the two ids alone
    // (owner's word of 2026-12-08).
    let mut batch = d
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    batch
        .put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:r",
            "Requirement",
            "twice",
            Properties::new(),
        )
        .unwrap();
    batch.commit().unwrap();
    let e = read(
        &d,
        "req:r",
        &EdgeQuery {
            edge_types: vec!["DEPENDS_ON".into()],
            ..Default::default()
        },
    );
    let twice = e
        .items
        .iter()
        .find(|r| r.other.node_id == "twice")
        .expect("the link to the twice-held id is listed");
    assert!(!twice.other.missing);
    assert_eq!(twice.other.node_type, None, "never a guess");
    assert_eq!(twice.other.name, None);
    assert_eq!(twice.other.held_by, ["Capability", "Requirement"]);
    let wire = serde_json::to_value(&e).unwrap();
    let items = wire["items"].as_array().unwrap();
    let other =
        |id: &str| items.iter().find(|r| r["other"]["node_id"] == id).unwrap()["other"].clone();
    assert_eq!(
        other("twice"),
        serde_json::json!({"node_id": "twice", "node_type": null, "name": null,
                           "held_by": ["Capability", "Requirement"]})
    );
    let base = other("req:base");
    assert!(
        base.get("missing").is_none() && base.get("held_by").is_none(),
        "an ordinary other end carries neither mark: {base}"
    );
}

#[test]
fn the_listing_goes_on_the_wire_in_reflow2s_shape() {
    let d = design();
    let e = read(
        &d,
        "req:r",
        &EdgeQuery {
            direction: EdgeDirection::In,
            ..Default::default()
        },
    );
    let wire = serde_json::to_value(&e).unwrap();
    let mut keys: Vec<&str> = wire
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "budget_chars",
            "by_type",
            "capped_by",
            "filter",
            "filtered_out",
            "items",
            "matched",
            "next_offset",
            "omitted",
            "order",
            "returned",
            "total",
            "twins"
        ],
        "{wire}"
    );
    assert_eq!(
        wire["filter"],
        serde_json::json!({"direction": "in", "edge_types": null, "limit": 50, "offset": 0})
    );
    assert_eq!(
        wire["by_type"]["SATISFIES"],
        serde_json::json!({"in": 1, "out": 0})
    );
    assert_eq!(
        wire["items"][0],
        serde_json::json!({
            "edge_type": "SATISFIES", "direction": "in", "from_id": "cap:c", "to_id": "req:r",
            "other": {"node_id": "cap:c", "node_type": "Capability", "name": "An edge reader"},
            "properties": {"evidence": "the reader returns every edge"}
        })
    );
}
