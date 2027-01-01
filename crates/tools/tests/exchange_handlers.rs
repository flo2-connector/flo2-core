//! `export_graph` and `import_graph`'s file side (detailed design 8, choice X3; interface 11, section 9): a path
//! is refused while hosted and no file is written; an existing file is replaced only with `overwrite`; a file
//! holding what the design does not is replaced only with `accept_divergence`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use graph::{Design, Expect, WriterFacts, props};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::served::{Files, Given};

/// What a handler is handed beside the design: its derived results and its text index.
struct Beside {
    views: views::Views,
    index: search::Search,
}

/// A design in memory with the kinds' rules registered, as `tools` puts a design together, holding `req:a`.
fn design() -> (Design, Beside) {
    let design = Design::in_memory(
        graph::settings(schema::the_schema()),
        "4444444444444444",
        "exchange handlers",
    )
    .unwrap();
    kinds::register_rules(&design, None).unwrap();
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
    batch
        .put_record(
            "Requirement",
            "req:a",
            props! {"name" => "A", "statement" => "S"},
            Expect::New,
        )
        .unwrap();
    batch.commit().unwrap();
    (design, Beside { views, index })
}

fn folder(name: &str) -> PathBuf {
    let f = std::env::temp_dir().join(format!("flo2-core-exchange-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&f);
    std::fs::create_dir_all(&f).unwrap();
    f
}

/// A served tool that reads, by its name: its handler as the served list holds it, which is the one way in.
fn reads(name: &str) -> fn(&Given<'_>, &graph::View) -> Answer {
    match tools::served_tool(name).map(|tool| tool.handler) {
        Some(tools::served::Handler::Reads(handler)) => handler,
        _ => panic!("`{name}` is not a served tool that reads"),
    }
}

/// `import_graph`, as the served list holds it: handed the design itself, the writer's facts and the call's stop
/// signal.
fn imports(
    name: &str,
) -> fn(&Given<'_>, &Design, WriterFacts, graph::StopSignal) -> Result<Answer, graph::GraphError> {
    match tools::served_tool(name).map(|tool| tool.handler) {
        Some(tools::served::Handler::Imports(handler)) => handler,
        _ => panic!("`{name}` is not a served tool that imports"),
    }
}

fn export(design: &Design, beside: &Beside, files: Files, args: Value) -> Answer {
    let identity = design.identity();
    let given = Given {
        args: args.as_object().cloned().unwrap_or_default(),
        design: &identity,
        views: &beside.views,
        search: &beside.index,
        budget_chars: None,
        files,
        today: "2026-12-07".into(),
        transport: tools::arguments::Transport::Session,
        session: Default::default(),
    };
    reads("export_graph")(&given, &design.view())
}

fn import(design: &Design, beside: &Beside, files: Files, args: Value) -> Answer {
    import_as(design, beside, files, args, WriterFacts::nobody("a test"))
}

fn import_as(
    design: &Design,
    beside: &Beside,
    files: Files,
    args: Value,
    facts: WriterFacts,
) -> Answer {
    let identity = design.identity();
    let given = Given {
        args: args.as_object().cloned().unwrap_or_default(),
        design: &identity,
        views: &beside.views,
        search: &beside.index,
        budget_chars: None,
        files,
        today: "2026-12-07".into(),
        transport: tools::arguments::Transport::Session,
        session: Default::default(),
    };
    imports("import_graph")(&given, design, facts, graph::StopSignal::new()).unwrap()
}

fn data(answer: Answer) -> Map<String, Value> {
    match answer {
        Answer::Reply(Reply::Data(map)) => map,
        other => panic!("not data: {other:?}"),
    }
}

fn words(answer: Answer) -> String {
    match answer {
        Answer::BadArguments(w)
        | Answer::BadArgumentsWithData(w, _)
        | Answer::Refusal(w)
        | Answer::NotAllowed(w)
        | Answer::Failure(w) => w,
        other => panic!("not refused: {other:?}"),
    }
}

fn path(p: &Path) -> String {
    p.display().to_string()
}

#[test]
fn hosted_a_path_is_refused_in_import_graphs_words_and_no_file_is_written() {
    let (d, v) = design();
    let f = folder("hosted");
    let target = f.join("out.json");
    let refused = words(export(
        &d,
        &v,
        Files::NotServed,
        json!({"path": path(&target)}),
    ));
    assert_eq!(
        refused,
        format!(
            "a path is not served here; call `export_graph` without `path` and the document is the reply. This \
             server serves designs by graph_id from a registry for other people, and a file on its host \
             (`path`: {}) is not a design it serves — it reads none.",
            path(&target)
        )
    );
    assert!(!target.exists(), "no file was written");
    let refused = words(import(
        &d,
        &v,
        Files::NotServed,
        json!({"path": path(&target)}),
    ));
    assert_eq!(
        refused,
        format!(
            "a path is not served here; send the export itself as `document`; another design held here is not \
             imported by graph_id yet. This server serves designs by graph_id from a registry for other people, \
             and a file on its host (`path`: {}) is not a design it serves — it reads none.",
            path(&target)
        )
    );
    // Without a path, the document is the reply.
    let doc = data(export(&d, &v, Files::NotServed, json!({})));
    assert_eq!(doc["graph_id"], "4444444444444444");
    let _ = std::fs::remove_dir_all(&f);
}

/// flo2-core's own argument of `export_graph`, `words_and_answer_stamps` (interface 10, section 11): the two
/// times reflow2 0.105.0 does not know ride only with it and `stamps` together. With `stamps` alone the document
/// is the one reflow2 gives, whatever times the records hold; the argument given without `stamps` does nothing,
/// as `overwrite` does nothing without `path`; and `import_graph` brings the two back as the record's times.
#[test]
fn the_two_newer_times_ride_only_when_asked_with_stamps_and_an_import_brings_them_back() {
    use graph::Reader as _;
    let (d, v) = design();
    let mut batch = d
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    batch.mark_answered("Requirement", "req:a").unwrap();
    batch.commit().unwrap();
    let held = d.view().stamps("Requirement", "req:a").unwrap().unwrap();
    assert!(held.words.is_some() && held.answered.is_some());

    let ask = |args: Value| data(export(&d, &v, Files::Served, args));
    let properties = |doc: &Map<String, Value>| doc["nodes"][0]["properties"].clone();
    let newer = [graph::STAMP_WORDS, graph::STAMP_ANSWERED];

    // Neither argument, and the new one alone: no time at all, and the same document.
    let plain = ask(json!({}));
    assert_eq!(ask(json!({"words_and_answer_stamps": true})), plain);
    assert!(properties(&plain).get(graph::STAMP_CREATED).is_none());
    // `stamps` alone, and with the new one said off or null: reflow2's two times and no other.
    let stamped = ask(json!({"stamps": true}));
    assert!(properties(&stamped)[graph::STAMP_CREATED].is_string());
    for name in newer {
        assert!(properties(&stamped).get(name).is_none(), "{name}");
    }
    for off in [json!(false), Value::Null] {
        assert_eq!(
            ask(json!({"stamps": true, "words_and_answer_stamps": off})),
            stamped
        );
    }
    // Both: the two newer times beside the older two, inside the hash.
    let both = ask(json!({"stamps": true, "words_and_answer_stamps": true}));
    assert_eq!(
        properties(&both)[graph::STAMP_WORDS],
        json!(held.words.clone().unwrap())
    );
    assert_eq!(
        properties(&both)[graph::STAMP_ANSWERED],
        json!(held.answered.clone().unwrap())
    );
    assert_eq!(
        properties(&both)[graph::STAMP_CREATED],
        properties(&stamped)[graph::STAMP_CREATED]
    );
    assert_ne!(both["content_hash"], stamped["content_hash"]);
    assert_ne!(stamped["content_hash"], plain["content_hash"]);

    // Imported into an empty design, the file with both brings the times back, and the file with `stamps`
    // alone brings neither.
    for (document, words, answered) in [
        (both, held.words.clone(), held.answered.clone()),
        (stamped, None, None),
    ] {
        let (empty, beside) = {
            let design = Design::in_memory(
                graph::settings(schema::the_schema()),
                "5555555555555555",
                "empty",
            )
            .unwrap();
            kinds::register_rules(&design, None).unwrap();
            let views =
                views::Views::register(&design, kinds::common::definitions::view_definitions())
                    .unwrap();
            let index = search::Search::attach(
                &design,
                kinds::common::definitions::search_definitions(),
                &search::IndexPlace::Memory,
                views.clone(),
            )
            .unwrap();
            (design, Beside { views, index })
        };
        data(import(
            &empty,
            &beside,
            Files::Served,
            json!({"document": Value::Object(document)}),
        ));
        let brought = empty
            .view()
            .stamps("Requirement", "req:a")
            .unwrap()
            .unwrap();
        assert_eq!((brought.words, brought.answered), (words, answered));
        let record = empty
            .view()
            .record("Requirement", "req:a")
            .unwrap()
            .unwrap();
        for name in newer {
            assert!(!record.properties.contains_key(name), "{name}");
        }
    }
}

#[test]
fn an_existing_file_is_replaced_only_with_overwrite() {
    let (d, v) = design();
    let f = folder("overwrite");
    let target = f.join("out.json");
    std::fs::write(&target, "not an export\n").unwrap();
    let refused = words(export(
        &d,
        &v,
        Files::Served,
        json!({"path": path(&target)}),
    ));
    assert_eq!(
        refused,
        format!(
            "{} already exists — refusing to overwrite it. Pass overwrite=true to replace it, or choose a path \
             that does not exist.",
            path(&target)
        )
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "not an export\n");

    let wrote = data(export(
        &d,
        &v,
        Files::Served,
        json!({"path": path(&target), "overwrite": true}),
    ));
    assert_eq!(wrote["wrote"], "changed");
    assert_eq!(wrote["chained_from"], "nothing");
    assert_eq!(
        wrote["chain_note"],
        "the file being replaced was not a flo2-core or reflow2 export — no lineage recorded"
    );
    let text = std::fs::read_to_string(&target).unwrap();
    assert_eq!(wrote["bytes"], text.len());

    // The same design over its own file: nothing changes, and the reply says so.
    let again = data(export(
        &d,
        &v,
        Files::Served,
        json!({"path": path(&target), "overwrite": true}),
    ));
    assert_eq!(again["wrote"], "unchanged");
    assert!(
        again["wrote_note"]
            .as_str()
            .unwrap()
            .starts_with("NOTHING WAS WRITTEN")
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), text);
    let _ = std::fs::remove_dir_all(&f);
}

#[test]
fn a_new_file_is_created_and_its_successor_is_chained_to_it() {
    let (d, v) = design();
    let f = folder("chain");
    let target = f.join("out.json");
    let first = data(export(
        &d,
        &v,
        Files::Served,
        json!({"path": path(&target)}),
    ));
    assert_eq!(first["wrote"], "created");
    assert_eq!(first["layout"], "file");
    assert!(first["prev_content_hash"].is_null());
    let mut batch = d
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    batch
        .put_record(
            "Requirement",
            "req:b",
            props! {"name" => "B", "statement" => "S"},
            Expect::New,
        )
        .unwrap();
    batch.commit().unwrap();
    let second = data(export(
        &d,
        &v,
        Files::Served,
        json!({"path": path(&target), "overwrite": true}),
    ));
    assert_eq!(second["wrote"], "changed");
    assert_eq!(second["chained_from"], "disk");
    assert_eq!(second["prev_content_hash"], first["content_hash"]);
    let _ = std::fs::remove_dir_all(&f);
}

#[test]
fn a_file_holding_what_the_design_does_not_is_replaced_only_with_accept_divergence() {
    let (d, v) = design();
    let f = folder("divergence");
    let target = f.join("out.json");
    let other = r#"{"graph_id":"4444444444444444","nodes":[
        {"node_type":"Requirement","node_id":"req:somebody-elses","properties":{"name":"X","statement":"S"}}],"edges":[]}"#;
    std::fs::write(&target, other).unwrap();
    let refused = words(export(
        &d,
        &v,
        Files::Served,
        json!({"path": path(&target), "overwrite": true}),
    ));
    assert!(
        refused.starts_with(&format!(
            "REFUSED: writing this design over {} would DELETE 1 node(s) and 0 edge(s)",
            path(&target)
        )),
        "{refused}"
    );
    assert!(
        refused.contains("Dropped: req:somebody-elses\n"),
        "{refused}"
    );
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        other,
        "nothing was written"
    );
    let wrote = data(export(
        &d,
        &v,
        Files::Served,
        json!({"path": path(&target), "overwrite": true, "accept_divergence": true}),
    ));
    assert_eq!(wrote["wrote"], "changed");
    let _ = std::fs::remove_dir_all(&f);
}

#[test]
fn a_folder_and_a_read_only_server_are_refused_and_write_nothing() {
    let (d, v) = design();
    let f = folder("refusals");
    let refused = words(export(&d, &v, Files::Served, json!({"path": path(&f)})));
    assert!(refused.contains("is an item layout"), "{refused}");
    let target = f.join("out.json");
    let refused = words(export(
        &d,
        &v,
        Files::ReadOnly,
        json!({"path": path(&target)}),
    ));
    assert!(
        refused.starts_with("this flo2-core server is READ-ONLY"),
        "{refused}"
    );
    assert!(!target.exists());
    let _ = std::fs::remove_dir_all(&f);
}

#[test]
fn import_graph_takes_a_document_or_a_path_and_a_check_says_what_it_is() {
    let (d, v) = design();
    let f = folder("import");
    let file = f.join("in.json");
    let document = json!({"nodes": [{"node_type": "Requirement", "node_id": "req:in",
        "properties": {"name": "In", "statement": "S"}}]});
    std::fs::write(&file, document.to_string()).unwrap();
    assert_eq!(
        words(import(
            &d,
            &v,
            Files::Served,
            json!({"path": path(&file), "document": document})
        )),
        "pass document OR path, not both — with two sources there is no way to say                      which one was imported."
    );
    assert_eq!(
        words(import(&d, &v, Files::Served, json!({}))),
        "nothing to import: pass document (an export payload) or path (a file)."
    );
    let checked = data(import(
        &d,
        &v,
        Files::Served,
        json!({"path": path(&file), "check_only": true}),
    ));
    assert_eq!(checked["checked_only"], true);
    assert_eq!(checked["written"], false);
    assert_eq!(checked["would_be_refused"], false);
    assert_eq!(checked["would_write"], json!({"nodes": 1, "edges": 0}));
    assert!(!checked.contains_key("nodes_written"));
    assert!(d.view().record("Requirement", "req:in").unwrap().is_none());
    let written = data(import(
        &d,
        &v,
        Files::NotServed,
        json!({"document": document}),
    ));
    assert_eq!(written["nodes_written"], 1);
    assert!(d.view().record("Requirement", "req:in").unwrap().is_some());
    let _ = std::fs::remove_dir_all(&f);
}

use graph::Reader as _;

/// The import reads `kinds`' table of which stored values settle intent, handed in by `tools`, and keeps no copy
/// of its own (owner's word of 2026-12-08; detailed designs 6 and 8): a decision arriving accepted with nobody's
/// signature is named, one arriving proposed is not, and an import of proposals only refuses the accepted one.
#[test]
fn an_import_reads_the_settle_table_kinds_hands_it() {
    let decision = |id: &str, status: &str| {
        json!({"node_type": "Decision", "node_id": id,
            "properties": {"name": "D", "decision": "Do D.", "status": status}})
    };
    let (d, v) = design();
    let written = data(import(
        &d,
        &v,
        Files::NotServed,
        json!({"document": {"nodes": [decision("dec:settled", "accepted"), decision("dec:open", "proposed")]}}),
    ));
    assert_eq!(written["settled_without_approver"]["count"], 1);
    assert_eq!(
        written["settled_without_approver"]["nodes"],
        json!(["Decision dec:settled status=accepted"])
    );
    let (d, v) = design();
    let refused = words(import(
        &d,
        &v,
        Files::NotServed,
        json!({"document": {"nodes": [decision("dec:new", "accepted")]}, "proposals_only": true}),
    ));
    let said = "this import takes proposals only, and this record arrives settled \
                (Decision dec:new status=accepted)";
    assert!(refused.contains(said), "{refused}");
    assert!(d.view().record("Decision", "dec:new").unwrap().is_none());
}

/// The kinds' link rules registered to run on an import too run on one (choice X2): a link that would close a circle
/// in a line of reasoning is refused, and so is a signature in someone else's name where the gateway named the
/// caller; nothing of either file is written.
#[test]
fn an_import_runs_the_link_rules_registered_for_an_import() {
    let statement = |id: &str| {
        json!({"node_type": "Requirement", "node_id": id,
            "properties": {"name": id, "statement": id, "statement_kind": "proposition"}})
    };
    let circle = json!({"nodes": [statement("st:p"), statement("st:c"),
        {"node_type": "Inference", "node_id": "inf:s",
         "properties": {"name": "all of 2 premise(s) support st:c", "rule": "all"}}],
        "edges": [{"edge_type": "PREMISE_OF", "from_id": "st:p", "to_id": "inf:s"},
                  {"edge_type": "CONCLUDES", "from_id": "inf:s", "to_id": "st:c"},
                  {"edge_type": "PREMISE_OF", "from_id": "st:c", "to_id": "inf:s"}]});
    let (d, v) = design();
    let refused = words(import(
        &d,
        &v,
        Files::NotServed,
        json!({"document": circle}),
    ));
    assert!(refused.contains("circular reasoning"), "{refused}");
    assert!(d.view().record("Inference", "inf:s").unwrap().is_none());

    let signed = json!({"nodes": [
        {"node_type": "Contributor", "node_id": "who:ann", "properties": {"name": "Ann"}},
        {"node_type": "Contributor", "node_id": "who:bob", "properties": {"name": "Bob"}}],
        "edges": [{"edge_type": "AUTHORED_BY", "from_id": "req:a", "to_id": "who:bob",
                   "properties": {"roles": ["author"]}}]});
    let gateway = WriterFacts {
        writes_for: Some("who:ann".into()),
        established: graph::Established::Gateway {
            name: "flo2.io".into(),
            owners: Vec::new(),
        },
        acting_agent: None,
    };
    let refused = words(import_as(
        &d,
        &v,
        Files::NotServed,
        json!({"document": signed}),
        gateway,
    ));
    assert!(
        refused.contains("a signature in someone else's name"),
        "{refused}"
    );
    assert!(d.view().record("Contributor", "who:bob").unwrap().is_none());
}

/// An import keeps what it replaces, as every other write does (the owner's word of 2026-12-23; interface 11, section 4,
/// rule 11): the record as the design held it, its links with it, in a snapshot pinned where a revise's is, named in the
/// reply. A record brought in as it stands keeps nothing and is not named, a check says what would be kept and writes
/// nothing, and the same document once more changes nothing.
#[test]
fn an_import_over_a_record_keeps_what_it_held_and_names_it() {
    let (d, v) = design();
    let nodes = |statement: &str, more: Value| {
        let mut a = json!({"name": "A", "statement": statement});
        a.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        json!({"document": {
            "nodes": [
                {"node_type": "Capability", "node_id": "cap:a", "properties": {"name": "Do A", "description": "It does A."}},
                {"node_type": "Requirement", "node_id": "req:a", "properties": a}],
            "edges": [{"edge_type": "SATISFIES", "from_id": "cap:a", "to_id": "req:a"}]}})
    };
    let first = data(import(
        &d,
        &v,
        Files::NotServed,
        nodes("S", json!({"source": "Ann"})),
    ));
    assert!(!first.contains_key("prior_state_preserved"), "{first:?}");
    let before = d.view().record("Requirement", "req:a").unwrap().unwrap();

    let snap = "snap:epoch:preserved-on-write:req:a";
    let mut ask = nodes("Said otherwise.", json!({}));
    ask["check_only"] = json!(true);
    let checked = data(import(&d, &v, Files::NotServed, ask));
    let named = json!([{"node_id": "req:a", "preserved_in": [snap]}]);
    assert_eq!(checked["prior_state_preserved"]["nodes"], named);
    let note = checked["prior_state_preserved"]["note"].as_str().unwrap();
    assert!(
        note.starts_with("This import would replace content on 1 node(s)"),
        "{note}"
    );
    assert!(d.view().record("Snapshot", snap).unwrap().is_none());

    let written = data(import(
        &d,
        &v,
        Files::NotServed,
        nodes("Said otherwise.", json!({})),
    ));
    assert_eq!(written["prior_state_preserved"]["count"], 1);
    assert_eq!(written["prior_state_preserved"]["nodes"], named);
    let view = d.view();
    let kept = view
        .record("Snapshot", snap)
        .unwrap()
        .expect("the snapshot");
    let state: graph::Properties =
        serde_json::from_str(kept.properties["state"].as_str().unwrap()).unwrap();
    assert_eq!(state, before.properties, "the words and the source it lost");
    let links = kept.properties["edges"].as_str().unwrap();
    assert!(
        links.contains("SATISFIES") && links.contains("cap:a"),
        "{links}"
    );
    let pinned = view
        .link("AT_EPOCH", snap, "epoch:preserved-on-write")
        .unwrap();
    assert!(pinned.is_some());
    // The snapshot is written here and now, and says when, as a revise's does; the record's own times are the file's.
    let stamps = view.stamps("Snapshot", snap).unwrap().unwrap();
    assert_eq!(stamps.origin, graph::StampOrigin::Written);
    assert!(stamps.created.is_some());
    assert_eq!(
        view.stamps("Requirement", "req:a")
            .unwrap()
            .unwrap()
            .created,
        None
    );

    let records = view.count_records(None).unwrap();
    let again = data(import(
        &d,
        &v,
        Files::NotServed,
        nodes("Said otherwise.", json!({})),
    ));
    assert!(!again.contains_key("prior_state_preserved"), "{again:?}");
    assert_eq!(d.view().count_records(None).unwrap(), records);
    // Put back as it was, and then otherwise once more: a snapshot that holds the words already is named, none is made.
    let source = json!({"source": "Ann"});
    let back = data(import(&d, &v, Files::NotServed, nodes("S", source)));
    assert_eq!(
        back["prior_state_preserved"]["nodes"][0]["preserved_in"],
        json!([format!("{snap}:r2")])
    );
    let records = d.view().count_records(None).unwrap();
    let once_more = data(import(
        &d,
        &v,
        Files::NotServed,
        nodes("Said otherwise.", json!({})),
    ));
    assert_eq!(once_more["prior_state_preserved"]["nodes"], named);
    assert_eq!(d.view().count_records(None).unwrap(), records);
}

/// The document may bring snapshots of its own, a later export of the same design's among them: one that holds the earlier
/// words is named and none is taken beside it, and one under the id the import would have given its own is left as the
/// document states it.
#[test]
fn a_snapshot_the_document_brings_is_neither_taken_twice_nor_written_over() {
    let snap = "snap:epoch:preserved-on-write:req:a";
    let document = |state: &str| {
        json!({"document": {
            "nodes": [
                {"node_type": "DesignEpoch", "node_id": "epoch:preserved-on-write", "properties": {"name": "Preserved on write"}},
                {"node_type": "Requirement", "node_id": "req:a", "properties": {"name": "A", "statement": "Said otherwise."}},
                {"node_type": "Snapshot", "node_id": snap,
                 "properties": {"target_id": "req:a", "target_type": "Requirement", "state": state}}],
            "edges": [{"edge_type": "AT_EPOCH", "from_id": snap, "to_id": "epoch:preserved-on-write"}]}})
    };
    let kept_in = |reply: &Map<String, Value>| {
        reply["prior_state_preserved"]["nodes"][0]["preserved_in"].clone()
    };
    let (d, v) = design();
    let held = d.view().record("Requirement", "req:a").unwrap().unwrap();
    let state = serde_json::to_string(&held.properties).unwrap();
    let reply = data(import(&d, &v, Files::NotServed, document(&state)));
    assert_eq!(kept_in(&reply), json!([snap]));
    assert_eq!(d.view().count_records(Some("Snapshot")).unwrap(), 1);

    let (d, v) = design();
    let another = r#"{"name":"A","statement":"What it said in the other design."}"#;
    let reply = data(import(&d, &v, Files::NotServed, document(another)));
    assert_eq!(kept_in(&reply), json!([format!("{snap}:r2")]));
    let brought = d.view().record("Snapshot", snap).unwrap().unwrap();
    assert_eq!(brought.properties["state"].as_str(), Some(another));
}

/// A pinned design's export that holds hidden characters is watched by the file as it stands, so what a hub kept of it
/// still answers, and shows none of them where it is read; one that holds one in an id is not read, and says why, and is
/// watched all the same (interface 11, section 4, rule 7).
#[test]
fn a_pinned_export_is_watched_as_it_stands_and_read_without_its_hidden_characters() {
    let export = |id: &str| {
        let node = json!({"node_type": "Requirement", "node_id": id,
            "properties": {"name": "The lid", "statement": "The\u{200B} lid shuts."}});
        let text =
            json!({"graph_id": "2222222222222222", "nodes": [node], "edges": []}).to_string();
        let as_it_stands = exchange::ExportDocument::from_text(&text)
            .unwrap()
            .compute_content_hash();
        let export = tools::exported::Export::read(&text).unwrap();
        assert_eq!(export.says().content_hash, as_it_stands);
        assert_eq!(export.says().ids.len(), 1);
        export
    };
    let read = |export: &tools::exported::Export| {
        let place = store::Place::Memory;
        let spaces = tools::key_spaces();
        let store = store::Store::open(&place, &spaces, store::OpenMode::MakeNew).unwrap();
        let named = Some(("0000000000000000".into(), "a pinned design".into()));
        let into = tools::put_together(&place, store, named).unwrap();
        export.put_into(&into, graph::StopSignal::new()).map(|()| {
            let read = into
                .design()
                .view()
                .record("Requirement", "req:lid")
                .unwrap();
            read.unwrap().properties["statement"].clone()
        })
    };
    assert_eq!(
        read(&export("req:lid")).unwrap(),
        graph::Value::from("The lid shuts.")
    );
    let why = read(&export("req:l\u{200B}id")).unwrap_err();
    assert!(why.contains("An id is never cleaned"), "{why}");
}
