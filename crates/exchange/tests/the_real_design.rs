//! What holds `graph`'s stand-in design and its real one to the same answers under `exchange`, and what only a real design
//! does: a design opened again after an import, and an export taken while another thread writes. `exchange::import`,
//! which opens a real batch, is called here and in `real_round_trip.rs`; every other check of `exchange` runs on the
//! stand-in (`common/mod.rs`), through `exchange::import_into_batch`.

mod common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use common::{NO_SETTLING, WAIT, export, id, import_by, kept_by_a_stand_in};
use exchange::{
    EarlierContent, ExchangeError, ExportDocument, ExportedEdge, ExportedNode, ImportOptions,
    ImportReport, SettleRule, SettleWhen,
};
use graph::stand_in::{StandInDesign, StandInReader};
use graph::{
    Clock, Design, Expect, GraphError, LinkPut, Properties, Reader as _, Record, Rule, Scope,
    Writer, WriterFacts, format_stamp_time, props,
};

fn empty() -> Design {
    Design::in_memory(
        graph::settings(schema::the_schema()),
        "1111111111111111",
        "an empty design",
    )
    .unwrap()
}

fn export_of(design: &Design) -> ExportDocument {
    exchange::export(&design.view(), &design.identity().id, false).unwrap()
}

fn import_into(design: &Design, doc: &ExportDocument) -> ImportReport {
    let nobody = WriterFacts::nobody("a test");
    let options = ImportOptions::default();
    exchange::import(
        design,
        doc,
        options,
        NO_SETTLING,
        &mut kept_by_a_stand_in,
        nobody,
        WAIT,
    )
    .unwrap()
}

/// A small generator of numbers, seeded, so each run makes the same documents.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, most: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % most
    }

    /// Whether one time in `n`.
    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }

    fn of<'a>(&mut self, some: &[&'a str]) -> &'a str {
        some[self.below(some.len() as u64) as usize]
    }
}

const TYPES: [&str; 11] = [
    "Requirement",
    "Capability",
    "Decision",
    "Artifact",
    "Verification",
    "Contributor",
    "TemporalFact",
    "DimensionAssessment",
    "DimensionObservation",
    "Flow",
    "Component",
];

/// The id of a record of this type: a few of each, and now and then one that a record of another type has too.
fn an_id(n: &mut Numbers, record_type: &str) -> String {
    match n.one_in(40) {
        true => "both:1".to_string(),
        false => format!("{}:{}", record_type.to_lowercase(), n.below(4)),
    }
}

fn some_id(n: &mut Numbers) -> String {
    let of = n.of(&TYPES);
    an_id(n, of)
}

/// A record as a file may state it: mostly sound; at times with a value the schema faults, a hidden character, a retired
/// property, a name of nothing, or of a type nobody knows. `rough` says whether those that are faults may stand in it.
fn a_node(n: &mut Numbers, rough: bool) -> ExportedNode {
    let node_type = n.of(&TYPES);
    let node_id = an_id(n, node_type);
    let words = ["one", "two", "three", "four \u{200B}hidden"];
    let mut p = props! {"name" => n.of(&words)};
    let mut set = |name: &str, value: graph::Value| drop(p.insert(name.to_string(), value));
    match node_type {
        "Requirement" => {
            set("statement", n.of(&words).into());
            set("status", n.of(&["proposed", "accepted"]).into());
        }
        "Decision" => {
            set("decision", n.of(&words).into());
            set("status", n.of(&["proposed", "accepted"]).into());
        }
        "Capability" => {
            set("description", n.of(&words).into());
            if n.one_in(3) {
                set("is_entry_point", true.into());
            }
        }
        "Flow" => set("entry_point", n.of(&words).into()),
        "Component" => set("purpose", n.of(&words).into()),
        "Artifact" => {
            set("location", n.of(&["a.rs", "b.rs"]).into());
            set("artifact_type", "code".into());
        }
        "TemporalFact" => set("subject_id", some_id(n).into()),
        "DimensionAssessment" | "DimensionObservation" => {
            set("target_id", some_id(n).into());
            set("dimension", "performance".into());
            set("score", 1.into());
            if n.one_in(2) {
                set("target_type", n.of(&TYPES).into());
            }
        }
        _ => {}
    }
    if n.one_in(8) {
        set("nobody_declared", n.of(&words).into());
    }
    if rough && n.one_in(12) {
        set("status", "nonsense".into());
    }
    let mut stamps = Properties::new();
    if n.one_in(2) {
        for name in graph::STAMP_NAMES {
            let time = format_stamp_time(1_000_000 + n.below(400) as i64, 7);
            match n.below(6) {
                0 => {}
                1 => drop(stamps.insert(name.to_string(), "no time".into())),
                _ => drop(stamps.insert(name.to_string(), time.into())),
            }
        }
    }
    ExportedNode {
        node_type: match rough && n.one_in(25) {
            true => n.of(&["QualityGate", "NoSuchType"]).to_string(),
            false => node_type.to_string(),
        },
        node_id: match rough && n.one_in(40) {
            true => format!("{node_id}\u{200B}"),
            false => node_id,
        },
        properties: p,
        stamps,
        last_written: a_writer(n, rough),
    }
}

/// Who a file may say a record or a link was last written for: nobody, a person, an agent, both; or an id nobody has.
fn a_writer(n: &mut Numbers, rough: bool) -> Option<exchange::WrittenFor> {
    let hidden = rough && n.one_in(60);
    let who = |name: &str| match hidden {
        true => format!("who:{name}\u{200B}"),
        false => format!("who:{name}"),
    };
    let (writes_for, through) = match n.below(6) {
        0 => (Some(who("a")), None),
        1 => (None, Some(who("bot"))),
        2 => (Some(who("b")), Some(who("bot"))),
        _ => return None,
    };
    Some(exchange::WrittenFor {
        writes_for,
        through,
    })
}

/// A link as a file may state it: of a type that fits its ends, mostly; an author link in the older shape or the set's; one
/// of a type that became another; one of a paired property; a record joined to itself; an end nobody holds.
fn an_edge(n: &mut Numbers, rough: bool) -> ExportedEdge {
    let (edge_type, from, to) = [
        ("DEPENDS_ON", "Requirement", "Requirement"),
        ("SATISFIES", "Capability", "Requirement"),
        ("ALLOCATED_TO", "Capability", "Component"),
        ("REALIZES", "Artifact", "Capability"),
        ("REALIZES", "Artifact", "Verification"),
        ("AUTHORED_BY", "Requirement", "Contributor"),
        ("AUTHORED_BY", "Decision", "Contributor"),
        ("ASSESSED_ON", "DimensionAssessment", "Requirement"),
        ("HAS_TEMPORAL_FACT", "Requirement", "TemporalFact"),
        ("HAS_OBSERVATION", "Component", "DimensionObservation"),
        ("DECOMPOSES", "Requirement", "Requirement"),
    ][n.below(11) as usize];
    let properties = match (edge_type, n.below(4)) {
        ("AUTHORED_BY", 0) => props! {"role" => "approver", "acted_at" => "2026-01-01"},
        ("AUTHORED_BY", 1) => {
            props! {"roles" => graph::Value::List(vec!["author".into(), "approver".into()])}
        }
        ("DEPENDS_ON", 0) => props! {"rationale" => "it \u{200B}must"},
        ("DECOMPOSES", 0) if rough => props! {"coverage" => "nonsense"},
        _ => props! {},
    };
    let (from, to) = match rough && n.one_in(15) {
        true => (to, from),
        false => (from, to),
    };
    let from_id = an_id(n, from);
    let to_id = match n.below(20) {
        0 => "nobody:0".to_string(),
        1 if from == to => from_id.clone(),
        _ => an_id(n, to),
    };
    ExportedEdge {
        edge_type: match rough && n.one_in(40) {
            true => "NO_SUCH_TYPE".to_string(),
            false => edge_type.to_string(),
        },
        from_id,
        last_written: a_writer(n, rough),
        properties,
        to_id,
    }
}

fn a_document(n: &mut Numbers) -> ExportDocument {
    let rough = n.one_in(4);
    let (nodes, edges) = (n.below(25), n.below(25));
    let mut doc = common::doc(r#"{"nodes": []}"#);
    doc.graph_id = n
        .of(&["", "2222222222222222", "3333333333333333"])
        .to_string();
    doc.nodes = (0..nodes).map(|_| a_node(n, rough)).collect();
    doc.edges = (0..edges).map(|_| an_edge(n, rough)).collect();
    match n.below(12) {
        0 => {
            doc.stamp = export(&common::empty()).stamp;
            if let Some(stamp) = &mut doc.stamp {
                stamp.reflow2_version = "99.0.0".to_string();
            }
        }
        1..=4 => doc.content_hash = Some(doc.compute_content_hash()),
        5 => doc.content_hash = Some("sha256:0".to_string()),
        _ => {}
    }
    doc
}

fn some_options(n: &mut Numbers) -> ImportOptions {
    ImportOptions {
        accept_newer: n.one_in(2),
        merge: n.one_in(3),
        check_only: n.one_in(4),
        add_only: n.one_in(6),
        proposals_only: n.one_in(6),
        ..ImportOptions::default()
    }
}

/// A keeping of earlier content that writes, as `kinds`' does: a snapshot of the record beside it, and one it cannot keep.
fn kept_in_a_snapshot(
    batch: &mut dyn Writer,
    prior: &Record,
    now: &Properties,
) -> Result<EarlierContent, GraphError> {
    let lost = |(name, was): (&String, &graph::Value)| now.get(name) != Some(was);
    if !prior.properties.iter().any(lost) {
        return Ok(EarlierContent::NothingReplaced);
    }
    if prior.id.ends_with(":3") {
        return Ok(EarlierContent::NotKept("it is a third".to_string()));
    }
    let snapshot = format!("snap:{}", prior.id);
    let held = batch.before_writes().links_out(&prior.id, None)?.count();
    let given = props! {"target_id" => prior.id.as_str(), "state" => format!("{:?}", prior.properties), "edges" => held.to_string()};
    batch.put_record("Snapshot", &snapshot, given, Expect::Either)?;
    Ok(EarlierContent::KeptIn(vec![snapshot]))
}

/// A rule that runs on an import too, and one that does not.
fn rules() -> [Rule; 2] {
    let not_to =
        |_: &dyn Writer, put: &LinkPut<'_>| match (put.from.id.as_str(), put.to.id.as_str()) {
            ("decision:3", "contributor:3") => {
                Err(GraphError::refused("three does not sign three"))
            }
            _ => Ok(()),
        };
    [
        Rule::before_link_put("a signature", Scope::of("AUTHORED_BY"), not_to).on_import_too(),
        Rule::before_record_put("no more", Scope::EveryType, |_, _| {
            Err(GraphError::refused("an ordinary write"))
        }),
    ]
}

/// 480 made-up documents, each imported into a real design by `exchange::import` and into a stand-in by
/// the way every other check here goes: every report or refusal is the same, and so is what the design then holds, with
/// every time, its id and the number of its last commit.
#[test]
fn an_import_answers_and_leaves_the_same_on_a_real_design_and_on_the_stand_in() {
    let settling = [
        SettleRule {
            record_type: "Requirement".to_string(),
            property: "status".to_string(),
            when: SettleWhen::In(vec!["accepted".to_string()]),
        },
        SettleRule {
            record_type: "Decision".to_string(),
            property: "status".to_string(),
            when: SettleWhen::NotIn(vec!["proposed".to_string()]),
        },
    ];
    let (mut imported, mut checked, mut faulted, mut refused, mut later) = (0, 0, 0, 0, 0);
    let mut writers = 0;
    // How many imports said each thing a report may say beside its counts.
    let mut said = [0; 14];
    for seed in 1..=60 {
        let real = empty();
        let nothing = StandInReader::new().with_settings(graph::settings(schema::the_schema()));
        let stand_in = StandInDesign::new("1111111111111111", nothing);
        let time = Arc::new(Mutex::new(1_000_000i64));
        let clock: Clock = {
            let time = Arc::clone(&time);
            Arc::new(move || format_stamp_time(*time.lock().unwrap(), 5))
        };
        real.set_clock(Arc::clone(&clock));
        stand_in.set_clock(clock);
        for (a, b) in rules().into_iter().zip(rules()) {
            graph::RunsRules::register_rule(&real, a).unwrap();
            graph::RunsRules::register_rule(&stand_in, b).unwrap();
        }
        let mut n = Numbers(seed);
        for round in 0..8 {
            *time.lock().unwrap() += n.below(60) as i64;
            let (doc, options) = (a_document(&mut n), some_options(&mut n));
            let by = || WriterFacts::nobody("a test");
            let at = format!("seed {seed}, round {round}, {options:?}");
            let of_real = exchange::import(
                &real,
                &doc,
                options.clone(),
                &settling,
                &mut kept_in_a_snapshot,
                by(),
                WAIT,
            );
            let keep = &mut kept_in_a_snapshot;
            let of_stand_in = import_by(&stand_in, &doc, options, &settling, keep, by());
            assert_eq!(of_stand_in, of_real, "{at}");
            match &of_real {
                Err(ExchangeError::LaterVersion(_)) => later += 1,
                Err(ExchangeError::Faults(_)) => refused += 1,
                Err(other) => panic!("{at}: {other}"),
                Ok(report) if !report.faults.is_empty() => faulted += 1,
                Ok(report) if report.checked_only => checked += 1,
                Ok(_) => imported += 1,
            }
            if let Ok(report) = &of_real {
                let twins = &report.twin_repairs;
                let parts = [
                    !report.skipped_edges.is_empty(),
                    report.integrity_note.is_some(),
                    report.adopted_identity.is_some(),
                    report.would_adopt_identity.is_some(),
                    !report.migrated_edges.is_empty(),
                    !report.dangling_node_refs.is_empty(),
                    !report.self_loops_kept.is_empty(),
                    !report.materialized.is_empty(),
                    !(twins.added.is_empty() && twins.removed.is_empty()),
                    !twins.retired_properties.is_empty(),
                    !report.removed_from.is_empty(),
                    report.prior_state_preserved.is_some(),
                    report.hidden_characters.is_some(),
                    !report.settled_without_approver.is_empty(),
                ];
                for (count, is) in said.iter_mut().zip(parts) {
                    *count += usize::from(is);
                }
            }
            assert_eq!(id(&stand_in), real.identity().id, "{at}");
            let (a, b) = (real.view(), stand_in.view());
            assert_eq!(b.commit_number(), a.commit_number(), "{at}");
            assert_eq!(
                exchange::export_with_words_and_answers(&*b, "x"),
                exchange::export_with_words_and_answers(&a, "x"),
                "{at}"
            );
            let (mut of_a, mut of_b) = (export_of(&real), export_of(&real));
            exchange::name_last_writers(&a, &mut of_a).unwrap();
            exchange::name_last_writers(&*b, &mut of_b).unwrap();
            assert_eq!(of_b, of_a, "{at}");
            let named = of_a.nodes.iter().filter(|n| n.last_written.is_some());
            writers += named.count();
        }
    }
    println!(
        "  {imported} imported, {checked} checked, {faulted} checked with faults, {refused} refused, {later} of a \
         later version; imports that said each other thing: {said:?}"
    );
    assert!(writers > 100, "{writers} records with a writer");
    assert!(imported > 120 && checked > 20 && faulted > 10 && refused > 40 && later > 5);
    assert!(said.iter().all(|n| *n > 5), "{said:?}");
}

/// A document a later version wrote is refused before the design is waited for, and one whose stop signal is raised
/// writes nothing; an import waits for the batch under way and answers "busy".
#[test]
fn an_import_waits_for_the_design_and_one_that_is_refused_or_stopped_writes_nothing() {
    let g = empty();
    let mut doc = export(&common::a_design());
    let short = std::time::Duration::from_millis(20);
    let import = |doc: &ExportDocument, options: ImportOptions| {
        let by = WriterFacts::nobody("a test");
        let keep = &mut kept_by_a_stand_in;
        exchange::import(&g, doc, options, NO_SETTLING, keep, by, short)
    };
    let under_way = g.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    let busy = import(&doc, ImportOptions::default());
    assert!(
        matches!(busy, Err(ExchangeError::Graph(GraphError::Busy { .. }))),
        "{busy:?}"
    );
    let version = std::mem::replace(
        &mut doc.stamp.as_mut().unwrap().reflow2_version,
        "99.0.0".to_string(),
    );
    let later = import(&doc, ImportOptions::default());
    assert!(
        matches!(later, Err(ExchangeError::LaterVersion(_))),
        "{later:?}"
    );
    under_way.discard();
    doc.stamp.as_mut().unwrap().reflow2_version = version;
    let stopped = ImportOptions::default();
    stopped.stop.raise();
    let stopped = import(&doc, stopped);
    assert_eq!(stopped, Err(ExchangeError::Graph(GraphError::Stopped)));
    assert_eq!(export_of(&g).nodes.len(), 0);
    assert!(import(&doc, ImportOptions::default()).is_ok());
}

#[test]
fn after_an_import_opening_the_design_reads_no_record_and_the_conversions_leave_nothing() {
    // Opening costs the same for a design of 5 records as for one of 505: no record is read.
    let mut copied = Vec::new();
    for extra in [0usize, 500] {
        let mut d = export(&common::a_design());
        // An older file: an author link in the older shape and a link that became another (both converted as
        // the file is read).
        d.nodes.push(exchange::ExportedNode {
            node_type: "Contributor".into(),
            node_id: "who:someone".into(),
            properties: props! {"name" => "Someone"},
            stamps: Default::default(),
            last_written: None,
        });
        d.edges.push(exchange::ExportedEdge {
            edge_type: "AUTHORED_BY".into(),
            from_id: "req:offline".into(),
            last_written: None,
            properties: props! {"role" => "author"},
            to_id: "who:someone".into(),
        });
        for i in 0..extra {
            d.nodes.push(exchange::ExportedNode {
                node_type: "Requirement".into(),
                node_id: format!("req:more-{i:04}"),
                properties: props! {"name" => "More", "statement" => "One more"},
                stamps: Default::default(),
                last_written: None,
            });
        }
        let g = empty();
        import_into(&g, &d);
        let after_import = export_of(&g);
        let store = g.into_store().expect("nothing else holds it");
        let before = store.stats().values_copied_out;
        let read_at_open = {
            let reopened =
                Design::from_store(graph::settings(schema::the_schema()), store, None).unwrap();
            let opened = reopened.store_stats().values_copied_out - before;
            let again = export_of(&reopened);
            assert_eq!(
                again.content_hash, after_import.content_hash,
                "opening changed nothing"
            );
            // Nothing is left to convert: the author link is in the set shape, read back as it was written.
            let link = reopened
                .view()
                .link("AUTHORED_BY", "req:offline", "who:someone")
                .unwrap()
                .unwrap();
            assert!(link.properties.contains_key("roles") && !link.properties.contains_key("role"));
            opened
        };
        copied.push(read_at_open);
    }
    assert_eq!(
        copied[0], copied[1],
        "opening read the same values whatever the design holds: {copied:?}"
    );
}

#[test]
fn an_export_taken_while_batches_commit_holds_all_or_none_of_each() {
    const EACH: usize = 7;
    let g = Arc::new(empty());
    let done = Arc::new(AtomicBool::new(false));
    let writer = {
        let g = Arc::clone(&g);
        let done = Arc::clone(&done);
        std::thread::spawn(move || {
            for round in 0..40 {
                let mut batch = g.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
                for i in 0..EACH {
                    batch
                        .put_record(
                            "Requirement",
                            &format!("req:r{round:02}-{i}"),
                            props! {"name" => "R", "statement" => "S"},
                            Expect::New,
                        )
                        .unwrap();
                }
                batch.commit().unwrap();
            }
            done.store(true, Ordering::SeqCst);
        })
    };
    let mut seen = 0;
    while !done.load(Ordering::SeqCst) {
        let d = export_of(&g);
        assert_eq!(
            d.nodes.len() % EACH,
            0,
            "an export held part of a batch: {}",
            d.nodes.len()
        );
        seen += 1;
    }
    writer.join().unwrap();
    assert_eq!(export_of(&g).nodes.len(), 40 * EACH);
    assert!(seen > 0);
}
