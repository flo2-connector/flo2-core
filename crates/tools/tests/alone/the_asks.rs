//! What the tools make of what `graph`, `views`, `search`, `hub` and `reconcile` answer: what each is asked, the reply made of
//! its answer, and its failure in its own words.

use graph::stand_in::StandInReader;
use graph::{GraphError, Link, Reader, Record, StopSignal, props};
use kinds::common::described_source::DescribedSource;
use reconcile::{
    ChangedCompared, DependsOn, EventToWrite, FilesCompared, PathsCompared, RunCompared,
    StandsBehind, ToRecord,
};
use search::Hit;
use serde_json::{Value, json};
use tools::answer::Answer;
use tools::assemble::Assembled;
use tools::list::Access;
use tools::served::{Handler, Opened, named};
use views::{Direction, Neighbour};

use crate::stand_ins::{
    StandsIn, Way, a_pin, answers, asked, call, call_by, data, fails, files_compare, finds,
    holding, made_since, out_of_step, paths_compare, run_compares, tools_alone,
};

/// A call whose failure below is the failure of the call, in its words.
fn fails_with(open: &Assembled<StandsIn>, tool: &str, args: Value, words: &str) {
    match call(open, tool, args) {
        Answer::Failure(said) | Answer::BadArguments(said) | Answer::Refusal(said) => {
            assert!(said.contains(words), "{tool}: {said}");
        }
        other => panic!("{tool} did not fail: {other:?}"),
    }
}

/// The list over the stand-ins is the one served: 76 tools in the order of the entries, each reading or writing as its entry
/// says; and one that is not served is not found.
#[test]
fn the_tools_alone_are_the_ones_served() {
    let tools = tools_alone();
    let entries = tools::list::captured();
    assert_eq!(tools.len(), 76);
    for (tool, entry) in tools.iter().zip(entries) {
        assert_eq!(tool.entry.name, entry.name);
        let writes = matches!(
            tool.handler,
            Handler::Writes(_) | Handler::WritesAcross(_) | Handler::Imports(_)
        );
        assert_eq!(writes, tool.access() == Access::Writes, "{}", entry.name);
        assert_eq!(named(&tools, &entry.name).unwrap().entry.name, entry.name);
    }
    assert!(named(&tools, "set_epoch_status").is_none());
}

/// `design_identity` answers the name, and gives the design another when the call says one.
#[test]
fn a_design_is_named_when_the_call_names_it() {
    let open = holding(StandInReader::new());
    let reply = data(call(&open, "design_identity", json!({})));
    assert_eq!(
        reply,
        json!({"graph_id": "0123456789abcdef", "label": "alone"})
    );
    assert_eq!(asked(), ["batch", "commit"]);
    let reply = data(call(
        &open,
        "design_identity",
        json!({"label": "another name"}),
    ));
    assert_eq!(reply["label"], "another name");
    assert_eq!(asked(), ["batch", "set_name another name", "commit"]);
}

fn two_joined() -> StandInReader {
    StandInReader::new()
        .with_record(
            "Requirement",
            "req:a",
            props! {"name" => "A", "statement" => "It stands."},
        )
        .with_record("Capability", "cap:b", props! {"name" => "B"})
        .with_link(
            "SATISFIES",
            "cap:b",
            "req:a",
            props! {"coverage" => "whole"},
        )
}

/// `get_node` lists the links `views` gives, each from the side of the record read.
#[test]
fn a_records_links_are_the_neighbours_that_are_given() {
    let open = holding(two_joined());
    for (id, direction, other) in [("req:a", "in", "cap:b"), ("cap:b", "out", "req:a")] {
        let reply = data(call(
            &open,
            "get_node",
            json!({"id": id, "include_edges": true}),
        ));
        let links = reply["edges"]["items"]
            .as_array()
            .unwrap_or_else(|| panic!("{reply}"));
        assert_eq!(links.len(), 1);
        assert_eq!(links[0]["direction"], direction);
        assert_eq!(links[0]["other"]["node_id"], other, "{reply}");
        let asks = asked();
        let of_views = asks.iter().filter(|a| a.starts_with("neighbours"));
        assert_eq!(of_views.collect::<Vec<_>>(), [&format!("neighbours {id}")]);
    }
    fails("neighbours", "the disk is gone");
    fails_with(
        &open,
        "get_node",
        json!({"id": "req:a", "include_edges": true}),
        "the disk is gone",
    );
}

/// `search_design` asks for the words, the type and as many as the call says, ten when it says none; a hit is shaped from its
/// record and its linked records.
#[test]
fn a_search_is_asked_as_the_call_says_and_each_hit_is_shaped() {
    let open = holding(two_joined());
    let record = |id: &str, properties| Record {
        record_type: "Requirement".into(),
        id: id.into(),
        properties,
    };
    let hit = |record: Record, linked| Hit {
        id: record.id.clone(),
        record_type: record.record_type.clone(),
        score: 1.5,
        record,
        linked,
    };
    let link = Link {
        link_type: "SATISFIES".into(),
        from: "cap:b".into(),
        to: "req:a".into(),
        properties: props! {},
    };
    let linked = vec![Neighbour {
        link,
        direction: Direction::In,
    }];
    finds(vec![
        hit(
            record("req:a", props! {"name" => "A", "status" => "accepted"}),
            linked,
        ),
        hit(
            record("req:nameless", props! {"statement" => "It  has no\nname."}),
            vec![],
        ),
    ]);
    let reply = data(call(&open, "search_design", json!({"query": "stands"})));
    assert_eq!(asked()[0], "search \"stands\" None 10");
    assert_eq!(reply["searched"], 7);
    assert_eq!(reply["stale"], json!(["req:gone"]));
    assert_eq!(reply["hits"][0]["name"], "A");
    assert_eq!(reply["hits"][0]["status"], "accepted");
    assert_eq!(
        reply["hits"][0]["linked"],
        json!([{"node_id": "cap:b", "relation": "SATISFIES", "direction": "in"}])
    );
    assert!(reply["hits"][0].get("excerpt").is_none());
    assert_eq!(reply["hits"][1]["excerpt"], "It has no name.");

    let args = json!({"query": "stands", "node_type": "Capability", "limit": 3});
    let _ = data(call(&open, "search_design", args));
    assert_eq!(asked()[0], "search \"stands\" Some(\"Capability\") 3");
    fails("search", "it is being built");
    fails_with(
        &open,
        "search_design",
        json!({"query": "stands"}),
        "it is being built",
    );
}

/// The tools of `hub` hand it the design's own pins, its identity and the other designs, and their replies are its answers.
#[test]
fn what_crosses_between_designs_is_asked_of_hub_with_what_this_one_keeps() {
    let open = holding(StandInReader::new());
    answers("pins", vec![a_pin()]);
    answers("interfaces_not_here", vec!["ifc:not-here".to_string()]);
    let declared = json!({"id": "dep:b", "name": "B", "source": "s", "version": "1"});
    let reply = data(call(&open, "external_dependency", declared.clone()));
    assert_eq!(
        asked(),
        [
            "batch",
            "pins",
            "external_dependency dep:b beside 1 there=true",
            "commit"
        ]
    );
    assert_eq!(reply["node_id"], "dep:b");
    assert_eq!(reply["address_baseline"]["note"], "an address");
    assert_eq!(reply["export_baseline"]["note"], "an export");
    assert!(reply.get("revision").is_none());

    let reply = data(call(&open, "upstream_status", json!({})));
    assert_eq!(
        asked(),
        [
            "pins",
            "interfaces_not_here dep:another",
            "references",
            "received",
            "sent",
            "upstream_status pins=1 missing=1 references=0 received=0 sent=0 there=true begun=true"
        ]
    );
    assert_eq!(reply["note"], "as it was said");
    assert_eq!(reply["designs_declared"], 3);

    let received = json!({
        "id": "req:c", "name": "C", "statement": "S", "from_design": "fedcba9876543210",
        "from_node_id": "req:theirs", "kind": "moved",
    });
    let reply = data(call(&open, "receive_from_design", received.clone()));
    assert_eq!(
        asked(),
        ["batch", "receive_from_design 0123456789abcdef", "commit"]
    );
    assert_eq!(reply["requirement_id"], "req:c");
    let sent = json!({
        "node_id": "req:c", "to_design": "fedcba9876543210", "to_node_id": "req:theirs", "kind": "moved",
    });
    let reply = data(call(&open, "send_to_design", sent.clone()));
    assert_eq!(
        asked(),
        ["batch", "send_to_design 0123456789abcdef", "commit"]
    );
    assert_eq!(reply["reference"], "ref:there");

    for (tool, args) in [
        ("external_dependency", declared),
        ("receive_from_design", received),
        ("send_to_design", sent),
        ("upstream_status", json!({})),
    ] {
        fails(tool, "it may not");
        fails_with(&open, tool, args, "it may not");
        assert!(
            !asked().contains(&"commit".to_string()),
            "{tool} left nothing written"
        );
    }
}

fn a_file_and_a_check() -> StandInReader {
    StandInReader::new()
        .with_record("Artifact", "art:a", props! {"name" => "a.rs"})
        .with_record(
            "Verification",
            "ver:a",
            props! {"name" => "It passes", "status" => "passing"},
        )
        .with_record("DriftEvent", "drift:old", props! {"name" => "It failed"})
}

fn event(id: &str, about: DependsOn) -> ToRecord {
    ToRecord::Event(EventToWrite {
        id: id.into(),
        name: "It moved".into(),
        summary: "It is not as recorded.".into(),
        drift_type: "checksum_change",
        severity: "medium",
        detected_at: Some("2026-12-27T00:00:00Z".into()),
        depends_on: Some(about),
    })
}

fn no_files(to_record: Vec<ToRecord>) -> FilesCompared {
    FilesCompared {
        findings: vec![],
        unchanged: 4,
        confirmed: vec![],
        unconfirmed_undated: vec![],
        unobserved: vec![],
        propagation_seeds: vec![],
        recorded_events: vec![],
        to_record,
    }
}

/// `reconcile_artifacts` hands on what was seen, with what the kinds say of it; writes what is to be recorded; and marks the
/// run when it is complete and recording, and never otherwise.
#[test]
fn files_are_compared_as_seen_and_what_is_to_be_recorded_is_written() {
    let open = holding(a_file_and_a_check());
    files_compare(no_files(vec![
        event("drift:new", DependsOn::File("art:a".into())),
        ToRecord::FileConfirmed {
            artifact_id: "art:a".into(),
            at: "2026-12-27T00:00:00Z".into(),
        },
    ]));
    let seen = json!([{"artifact_id": "art:a", "present": true, "checksum": "ab"}]);
    let args = json!({
        "observed": seen, "record_events": true, "exhaustive": true, "detected_at": "2026-12-27T00:00:00Z",
    });
    let reply = data(call(&open, "reconcile_artifacts", args));
    assert_eq!(reply["unchanged"], 4);
    assert_eq!(reply["measurement"]["basis"], "asserted");
    let asks = asked();
    assert_eq!(asks[1], "discontinued art:a");
    for says in [
        "artifact_id: \"art:a\"",
        "record: true, complete: true, at: Some(",
        "Artifact withdrawn=[false]",
        "one_form=sha256:ABCD agree=true false",
    ] {
        assert!(asks[2].contains(says), "{says} in {asks:?}");
    }
    assert!(asks[3].starts_with("record_drift_event"), "{asks:?}");
    for says in [
        "\"drift:new\"",
        "\"checksum_change\"",
        "File(\"art:a\")",
        "Some(\"2026-12-27T00:00:00Z\")",
    ] {
        assert!(asks[3].contains(says), "{says} in {asks:?}");
    }
    assert!(
        asks[4].starts_with("mark_confirmed artifact_id=\"art:a\""),
        "{asks:?}"
    );
    assert_eq!(asks[5..], ["mark_ran reconcile_artifacts", "commit"]);

    files_compare(no_files(vec![]));
    for (record, complete) in [(false, false), (true, false), (false, true)] {
        let args = json!({"observed": seen, "record_events": record, "exhaustive": complete});
        let _ = data(call(&open, "reconcile_artifacts", args));
        assert_eq!(
            asked().len(),
            4,
            "a look or a part of a sweep is not marked"
        );
    }
    let nothing = call(&open, "reconcile_artifacts", json!({"observed": []}));
    assert!(matches!(nothing, Answer::Refusal(_)), "{nothing:?}");
    assert_eq!(asked(), ["batch", "discard"]);
    fails("compare_files", "it was stopped");
    fails_with(
        &open,
        "reconcile_artifacts",
        json!({"observed": seen}),
        "it was stopped",
    );
}

/// `reconcile_verification` does the same of a run, a run of nothing included.
#[test]
fn a_run_is_compared_as_reported_and_what_is_to_be_recorded_is_written() {
    let open = holding(a_file_and_a_check());
    let compared = |to_record| RunCompared {
        findings: vec![],
        agreements: 5,
        unknown_ids: vec!["ver:other".into()],
        rejected: vec![],
        unobserved: vec![],
        resolved_events: vec![],
        recorded_events: vec![],
        propagation_seeds: vec![],
        stamped: vec![],
        unmapped_locations: None,
        to_record,
    };
    run_compares(compared(vec![
        ToRecord::CheckCompared {
            verification_id: "ver:a".into(),
            outcome: "failed".into(),
            at: None,
        },
        ToRecord::EventResolved {
            id: "drift:old".into(),
        },
        event("drift:new", DependsOn::Check("ver:a".into())),
    ]));
    let args = json!({
        "observed": [{"verification_id": "ver:a", "outcome": "failed"}],
        "observed_by_file": [{"location": "tests/a.rs", "outcome": "passed"}],
        "record_events": true, "exhaustive": true,
    });
    let reply = data(call(&open, "reconcile_verification", args));
    assert_eq!(reply["agreements"], 5);
    assert_eq!(reply["unknown_ids"], json!(["ver:other"]));
    let asks = asked();
    for says in [
        "\"ver:a\"",
        "\"tests/a.rs\"",
        "record: true, complete: true, at: None",
        "Verification",
    ] {
        assert!(asks[1].contains(says), "{says} in {asks:?}");
    }
    assert!(
        asks[2].starts_with("stamp_compared verification_id=\"ver:a\" outcome=\"failed\""),
        "{asks:?}"
    );
    assert_eq!(asks[3], "mark_drift_resolved \"drift:old\"");
    assert!(asks[4].contains("Check(\"ver:a\")"), "{asks:?}");
    assert_eq!(asks[5..], ["mark_ran reconcile_verification", "commit"]);

    run_compares(compared(vec![]));
    let _ = data(call(&open, "reconcile_verification", json!({})));
    assert_eq!(
        asked().len(),
        3,
        "a run of nothing is compared, and not marked"
    );
    fails("compare_run", "the disk is gone");
    fails_with(
        &open,
        "reconcile_verification",
        json!({}),
        "the disk is gone",
    );
}

/// `coverage_report` hands on the sweep and answers what it comes to, and writes nothing.
#[test]
fn a_sweep_is_compared_as_it_was_taken() {
    let open = holding(a_file_and_a_check());
    paths_compare(PathsCompared {
        observed: 3,
        claimed: 1,
        unclaimed: 2,
        claimed_mass: 10,
        unclaimed_mass: 20,
        unclaimed_regions: vec![],
        excluded: vec![],
        unobserved_locations: vec![],
        swept_at: Some("2026-12-27".into()),
        pending_expansion: vec![],
        opaque_claims: vec![],
    });
    let args = json!({
        "observed": [{"path": "src/a.rs", "mass": 10}, {"path": "src/b.rs"}],
        "exclusions": ["target"], "swept_at": "2026-12-27",
    });
    let reply = data(call(&open, "coverage_report", args));
    assert_eq!(
        (&reply["observed"], &reply["unclaimed"]),
        (&json!(3), &json!(2))
    );
    let asks = asked();
    assert_eq!(asks.len(), 1);
    for says in [
        "\"src/a.rs\", mass: 10",
        "\"src/b.rs\", mass: 0",
        "[\"target\"]",
        "Some(\"2026-12-27\")",
        "Artifact",
    ] {
        assert!(asks[0].contains(says), "{says} in {asks:?}");
    }
    fails("compare_paths", "the disk is gone");
    fails_with(
        &open,
        "coverage_report",
        json!({"observed": []}),
        "the disk is gone",
    );
}

/// `loop_status` asks when each comparison last ran: overdue at more than ten change records since, or of every one the
/// design holds when it never ran.
#[test]
fn a_comparison_is_overdue_by_the_changes_made_since_it_ran() {
    let mut holds = StandInReader::new();
    for n in 0..11 {
        holds = holds.with_record(
            "ChangeEvent",
            &format!("chg:{n}"),
            props! {"name" => "A change"},
        );
    }
    let open = holding(holds);
    let overdue = |open: &Assembled<StandsIn>| {
        let reply = data(call(open, "loop_status", json!({})));
        let rows = reply["carriers_overdue"]["carriers"].clone();
        rows.as_array().map(|rows| {
            let row = |r: &Value| (r["changes_since"].as_u64().unwrap(), r["overdue"] == true);
            rows.iter().map(row).collect::<Vec<_>>()
        })
    };
    assert_eq!(overdue(&open), Some(vec![(11, true), (11, true)]));
    let mut asks = asked();
    asks.retain(|ask| ask.starts_with("made_since "));
    let of_the_runs = |tool: &str| format!("made_since {tool} ChangeEvent");
    assert_eq!(
        asks,
        [
            of_the_runs("reconcile_artifacts"),
            of_the_runs("reconcile_verification")
        ]
    );
    made_since("reconcile_artifacts", 0);
    assert_eq!(overdue(&open), Some(vec![(0, false), (11, true)]));
    made_since("reconcile_verification", 10);
    assert_eq!(overdue(&open), None);
    made_since("reconcile_verification", 11);
    assert_eq!(overdue(&open), Some(vec![(0, false), (11, true)]));
    fails("made_since", "the disk is gone");
    fails_with(&open, "loop_status", json!({}), "the disk is gone");
}

/// `create_edges` asks of every item, before it writes any, whether it would put a property's copy out of step: one that would
/// refuses the call and names each such item, and an ask that fails is the answer.
#[test]
fn links_that_would_put_a_copy_out_of_step_refuse_the_call_before_any_is_written() {
    let holds = two_joined().with_record("Capability", "cap:c", props! {"name" => "C"});
    let open = holding(holds);
    let args = json!({"edges": [
        {"edge_type": "SATISFIES", "from_id": "cap:c", "to_id": "req:a", "props": {"coverage": "part"}},
        {"edge_type": "SATISFIES", "from_id": "cap:b", "to_id": "req:a", "props": {"coverage": "part"}},
    ]});
    out_of_step("cap:b", "it is said otherwise");
    match call(&open, "create_edges", args.clone()) {
        Answer::BadArguments(said) => {
            assert!(said.contains("1 edge(s) would"), "{said}");
            assert!(
                said.contains("edges[1]: ") && said.contains("it is said otherwise"),
                "{said}"
            );
        }
        other => panic!("{other:?}"),
    }
    let asks = asked();
    let of_the_pairs = asks.iter().filter(|a| a.starts_with("paired_link_refusal"));
    assert_eq!(
        of_the_pairs.collect::<Vec<_>>(),
        [
            "paired_link_refusal SATISFIES cap:c req:a",
            "paired_link_refusal SATISFIES cap:b req:a"
        ]
    );
    assert_eq!(asks.last().unwrap(), "discard");
    let view = open.seen(StopSignal::default(), None);
    assert!(view.link("SATISFIES", "cap:c", "req:a").unwrap().is_none());
    fails("paired_link_refusal", "the disk is gone");
    fails_with(&open, "create_edges", args, "the disk is gone");
}

/// What a batch turned refuted is read from the commit it writes over and what it changed so far; a reading that fails is the
/// answer, and an answer with no data is left as it is.
#[test]
fn what_a_write_turned_refuted_is_read_from_the_batch_and_what_it_changed() {
    let open = holding(two_joined());
    let write = || {
        let (wait, facts) = (
            std::time::Duration::from_secs(1),
            graph::WriterFacts::nobody("a test"),
        );
        open.write(wait, facts, StopSignal::default(), None)
            .unwrap()
    };
    let said = |answer| tools::now_refuted::said::<StandsIn>(&write(), answer);
    let reply = Answer::data(json!({"node_id": "req:a"}));
    assert_eq!(said(reply.clone()), reply);
    assert_eq!(asked(), ["batch", "changes_so_far", "turned_refuted"]);
    answers("turned_refuted", vec![json!({"id": "req:z"})]);
    assert_eq!(
        data(said(reply.clone())),
        json!({"node_id": "req:a", "now_refuted": [{"id": "req:z"}]})
    );
    asked();
    let refused = Answer::Refusal("no".into());
    assert_eq!(said(refused.clone()), refused);
    assert_eq!(asked(), ["batch"], "nothing is read for a refusal");
    for ask in ["turned_refuted", "changes_so_far"] {
        fails(ask, "the disk is gone");
        let failed = said(reply.clone());
        assert!(matches!(failed, Answer::Failure(words) if words.contains("the disk is gone")));
    }
}

/// What a batch's writes set off is asked of `kinds`, but for the calculations the reply gives already, and the budgets they
/// moved of `checks`; a reading that fails
/// is the answer, and an answer with no data is left as it is.
#[test]
fn what_a_write_set_off_is_asked_beside_what_the_call_asked_for() {
    let open = holding(two_joined());
    let write = || {
        let (wait, facts) = (
            std::time::Duration::from_secs(1),
            graph::WriterFacts::nobody("a test"),
        );
        open.write(wait, facts, StopSignal::default(), None)
            .unwrap()
    };
    let said = |answer| tools::worked_out::said::<StandsIn>(&write(), answer);
    let own = json!({"node_id": "con:a", "worked_out": [{"calculation": "art:own"}]});
    let reply = Answer::data(own.clone());
    assert_eq!(said(reply.clone()), reply);
    let asks = [
        "batch",
        "changes_so_far",
        "settled",
        r#"followed ["art:own"]"#,
        "changes_so_far",
        "budgets_moved",
        "changes_so_far",
        "numbers_with_no_origin_of",
        "changes_so_far",
        "ended_by_the_write",
        "changes_so_far",
        "named_in_text_of",
        "changes_so_far",
        "happened_by_the_write",
    ];
    assert_eq!(asked(), asks);
    let followed = kinds::calculation::Followed {
        calculation: "art:next".into(),
        result: "total".into(),
        was: "3 g".into(),
        now: Some("4 g".into()),
        rests_on_it: vec!["dec:a".into()],
        not_worked_out: None,
    };
    answers("followed", vec![followed.clone()]);
    let again = data(said(reply.clone()));
    assert_eq!(again["worked_out"], own["worked_out"]);
    assert_eq!(again["worked_out_again"], json!([followed]));
    assert!(again.get("budgets_moved").is_none());
    let moved = checks::reports::budgets::BudgetMoved {
        now: checks::reports::budgets::BudgetStands {
            budget: "con:mass".into(),
            name: "All-up mass".into(),
            unit: Some("g".into()),
            direction: "maximum".into(),
            limit: Some(250.0),
            judged_on: "sum",
            total: Some(235.0),
            left: Some(15.0),
            margin: None,
            margin_is_kept: None,
            reads: "within",
            parts: 3,
            parts_with_no_value: vec![],
            parts_with_no_source: vec![],
            parts_in_another_unit: vec![],
            no_total_because: None,
            rests_on_it: vec!["dec:a".into()],
        },
        was: None,
    };
    answers("budgets_moved", vec![moved]);
    assert_eq!(data(said(reply.clone()))["budgets_moved"][0]["left"], 15.0);
    let no_origin = checks::reports::numbers_with_no_origin::NoOrigin {
        decision: "dec:a".into(),
        name: "The big battery".into(),
        numbers: vec![],
    };
    answers("numbers_with_no_origin_of", vec![no_origin]);
    let named = &data(said(reply.clone()))["origin_not_said"];
    assert_eq!(named["decisions"][0]["decision"], "dec:a");
    let ended = checks::reports::beliefs::Ended {
        belief: "fact:cell-is-sold".into(),
        name: "The cell is still sold".into(),
        since: Some("2026-12-01".into()),
        rested_on_it: 1,
        directly: 1,
        or_more: false,
        first: vec![],
    };
    answers("ended_by_the_write", vec![ended]);
    let named = &data(said(reply.clone()))["rested_on_what_ended"];
    assert_eq!(named["beliefs"][0]["belief"], "fact:cell-is-sold");
    assert!(named["how"].is_string());
    let names = checks::reports::named_in_text::Names {
        node_id: "chg:a".into(),
        node_type: "ChangeEvent".into(),
        names: vec![checks::reports::named_in_text::Named {
            node_id: "fact:b".into(),
            node_type: "TemporalFact".into(),
            name: "It leaks".into(),
            design: None,
            pull_requests: vec![],
        }],
    };
    answers("named_in_text_of", vec![names]);
    let named = &data(said(reply.clone()))["names_not_linked"];
    assert_eq!(named["link"], "from the text, not confirmed");
    assert_eq!(named["records"][0]["names"][0]["node_id"], "fact:b");
    let happened = checks::reports::risks::Happened {
        risk: "risk:cell-burns".into(),
        name: "A cell burns".into(),
        happened_at: None,
        threatened: 2,
        directly: 1,
        or_more: false,
        first: vec![],
    };
    answers("happened_by_the_write", vec![happened]);
    let named = &data(said(reply.clone()))["a_risk_happened"];
    assert_eq!(named["risks"][0]["risk"], "risk:cell-burns");
    assert!(named["how"].is_string());
    asked();
    let refused = Answer::Refusal("no".into());
    assert_eq!(said(refused.clone()), refused);
    assert_eq!(asked(), ["batch"], "nothing is read for a refusal");
    for ask in [
        "budgets_moved",
        "changes_so_far",
        "ended_by_the_write",
        "followed",
        "named_in_text_of",
        "happened_by_the_write",
        "numbers_with_no_origin_of",
        "settled",
    ] {
        fails(ask, "the disk is gone");
        let failed = said(reply.clone());
        assert!(matches!(failed, Answer::Failure(words) if words.contains("the disk is gone")));
    }
}

/// What rests on a decision a write settles is said; where that is much, the write is refused until the decision holds what the
/// person said of undoing it.
#[test]
fn a_decision_much_rests_on_is_asked_about_before_it_is_settled() {
    use checks::reports::rests_on::{Resting, RestsOn};
    let said = |held: graph::Properties| {
        let open = holding(StandInReader::new().with_record("Decision", "dec:a", held));
        let (wait, facts) = (
            std::time::Duration::from_secs(1),
            graph::WriterFacts::nobody("a test"),
        );
        let write = open
            .write(wait, facts, StopSignal::default(), None)
            .unwrap();
        tools::worked_out::said::<StandsIn>(&write, Answer::data(json!({"node_id": "dec:a"})))
    };
    let on = |built: usize, decisions: usize| RestsOn {
        decision: "dec:a".into(),
        name: "A deck of oak".into(),
        built,
        checked: 1,
        decisions,
        first: vec![Resting {
            node_id: "cmp:rail".into(),
            node_type: "Component".into(),
            name: "The rail".into(),
        }],
        replaces: vec![],
    };
    let unasked = || props! {"name" => "A deck of oak"};
    answers("settled", vec![on(3, 1)]);
    let few = data(said(unasked()));
    assert_eq!(few["rests_on_what_was_settled"][0]["built"], 3, "{few}");
    answers("settled", vec![on(3, 2)]);
    let Answer::Refusal(words) = said(unasked()) else {
        panic!("with five the person is asked first");
    };
    for part in [
        "3 built thing(s), 1 of them checked, and 2 other decision(s)",
        "'The rail' (cmp:rail); and more",
        "if_undone",
        "Nothing was written",
    ] {
        assert!(words.contains(part), "{part}: {words}");
    }
    let answered = props! {"name" => "A deck of oak", "if_undone" => "{\"rather_not_say\":true}"};
    let settled = data(said(answered));
    assert_eq!(settled["rests_on_what_was_settled"][0]["decisions"], 2);
}

/// A tool that reads a stream of the design answers a call that was stopped with a failure, not with a part of it. The ones that
/// run checks name each check that did not run instead (`tests/a_stopped_check_and_a_commit_during_a_report.rs`).
#[test]
fn a_call_that_is_stopped_is_answered_as_a_failure() {
    let open = holding(two_joined());
    let stopped = Way::default();
    stopped.stop.raise();
    let words = GraphError::Stopped.to_string();
    match call_by(
        &open,
        "scan_nodes",
        json!({"node_type": "Requirement"}),
        &stopped,
    ) {
        Answer::Failure(said) => assert!(said.contains(&words), "{said}"),
        other => panic!("{other:?}"),
    }
}

/// `reconcile_artifacts`' `source`: the version the design describes is said and kept, a move is refused until somebody says
/// what changed, and what the changed files stand behind is `reconcile`'s answer.
#[test]
fn the_version_of_its_source_a_design_describes_is_kept_and_moved_only_with_what_changed() {
    let described = |name: &str, version: &str| DescribedSource {
        id: format!("source:{name}"),
        name: name.into(),
        version: version.into(),
    };
    let open = holding(a_file_and_a_check());
    let said = |source: Value| {
        data(call(
            &open,
            "reconcile_artifacts",
            json!({ "source": source }),
        ))["source"]
            .clone()
    };
    let refused = |args: Value| match call(&open, "reconcile_artifacts", args) {
        Answer::BadArguments(words) => {
            assert!(words.contains("Nothing was written."), "{words}");
            words
        }
        other => panic!("{other:?}"),
    };

    let reply = said(json!({"version": "c1"}));
    assert_eq!(
        (&reply["describes"], &reply["is_behind"]),
        (&Value::Null, &Value::Null)
    );
    assert!(
        reply["next"]
            .as_str()
            .unwrap()
            .starts_with("Nothing says which version"),
        "{reply}"
    );
    assert!(
        refused(json!({"source": {"version": "c1", "describes": true}})).contains("`source.name`")
    );
    assert!(refused(json!({"source": {"version": " "}})).contains("blank"));
    let seen = json!([{"artifact_id": "art:a", "present": true}]);
    assert!(
        refused(json!({"source": {"version": "c1"}, "observed": seen}))
            .contains("no other argument")
    );
    asked();
    let reply = said(json!({"version": "c1", "name": "The Works", "describes": true}));
    assert_eq!(
        (&reply["describes"], &reply["is_behind"]),
        (&json!("c1"), &json!(false))
    );
    assert_eq!(
        asked(),
        [
            "batch",
            "described_sources",
            "describe_source source:the-works \"The Works\" at c1",
            "commit"
        ]
    );

    answers("described_sources", vec![described("works", "c1")]);
    let reply = said(json!({"version": "c2"}));
    assert_eq!(
        (&reply["name"], &reply["is_behind"]),
        (&json!("works"), &json!(true))
    );
    assert!(
        reply["next"]
            .as_str()
            .unwrap()
            .contains("List what changed"),
        "{reply}"
    );
    let words = refused(json!({"source": {"version": "c2", "describes": true}}));
    assert!(words.contains("describes c1 of 'works'"), "{words}");
    let behind = StandsBehind {
        location: "a.rs".into(),
        artifacts: vec!["art:a".into()],
        records: vec!["cap:a".into()],
    };
    answers(
        "compare_changed",
        ChangedCompared {
            stands_behind: vec![behind],
            unknown: vec!["b.rs".into()],
            propagation_seeds: vec!["cap:a".into()],
        },
    );
    let reply = said(json!({"version": "c2", "changed": ["a.rs", "b.rs"]}));
    assert_eq!(reply["stands_behind"][0]["records"], json!(["cap:a"]));
    assert_eq!(
        (&reply["stands_behind_count"], &reply["unknown"]),
        (&json!(1), &json!(["b.rs"]))
    );
    assert!(
        reply["next"].as_str().unwrap().contains("adopt from it"),
        "{reply}"
    );
    asked();
    let reply = said(json!({"version": "c2", "changed": [], "describes": true}));
    assert_eq!(
        (&reply["describes"], &reply["described_before"]),
        (&json!("c2"), &json!("c1"))
    );
    assert!(asked().contains(&"describe_source source:works \"works\" at c2".to_string()));
    // Said again it is the same, and nothing is written.
    let _ = said(json!({"version": "c1", "describes": true}));
    assert!(!asked().iter().any(|a| a.starts_with("describe_source")));

    answers(
        "described_sources",
        vec![described("works", "c1"), described("drawings", "issue 3")],
    );
    assert!(refused(json!({"source": {"version": "c2"}})).contains("'works', 'drawings'"));
    assert_eq!(
        said(json!({"version": "issue 4", "name": "Drawings"}))["describes"],
        "issue 3"
    );
    fails("compare_changed", "it was stopped");
    let failed = call(
        &open,
        "reconcile_artifacts",
        json!({"source": {"version": "c2", "name": "works", "changed": ["a"]}}),
    );
    assert!(matches!(failed, Answer::Failure(_)), "{failed:?}");
}
