//! What the tools ask of `kinds`: each write of a kind is asked with what the call says, its refusal is the call's and leaves
//! nothing written, and the reply is made of its answer.

use graph::stand_in::StandInReader;
use graph::{Record, StopSignal, WriterFacts, props};
use kinds::artifact::{BuildState, BuiltReading};
use kinds::common::design_reference::Reference;
use kinds::common::keep_prior::{Kept, Revision};
use kinds::common::who_acted::WhoActed;
use search::Hit;
use serde_json::{Value, json};
use tools::answer::Answer;
use tools::served::Opened;
use views::{Direction, Neighbour};

use crate::stand_ins::{
    StandsIn, answers, asked, call, data, each_read_that_fails_is_the_answer, fails, finds,
    holding, no_answer, no_longer_fails,
};

/// A tool, the arguments of a call of it, the function of `kinds` it asks, and what that is told of the arguments.
type Write = (&'static str, Value, &'static str, &'static [&'static str]);

/// Every tool that hands its arguments to one kind.
fn every_write() -> Vec<Write> {
    vec![
        (
            "add_requirement",
            json!({"id": "req:a", "statement": "It stands.", "name": null, "kind": null}),
            "add_requirement",
            &[
                "\"req:a\"",
                "Some(\"It stands.\")",
                "nulled=[\"kind\", \"name\"]",
            ],
        ),
        (
            "set_requirement_status",
            json!({"requirement_id": "req:a", "status": "accepted", "approver": "who:a"}),
            "set_requirement_status",
            &["\"req:a\"", "\"accepted\"", "Some(\"who:a\")"],
        ),
        (
            "set_requirement_lineage",
            json!({"requirement_id": "req:a", "lineage": "derived"}),
            "set_requirement_lineage",
            &["\"req:a\"", "\"derived\""],
        ),
        (
            "add_decision",
            json!({"id": "dec:a", "decision": "So.", "name": null}),
            "add_decision",
            &[
                "this_design=\"0123456789abcdef\"",
                "\"dec:a\"",
                "Some(\"So.\")",
                "nulled=[\"name\"]",
            ],
        ),
        (
            "set_decision_status",
            json!({"decision_id": "dec:a", "status": "accepted", "chose": "the first"}),
            "set_decision_status",
            &["\"dec:a\"", "\"accepted\"", "Some(\"the first\")"],
        ),
        (
            "set_quality_target",
            json!({"decision_id": "dec:a", "quality_target": "fast"}),
            "set_quality_target",
            &["\"dec:a\"", "\"fast\""],
        ),
        (
            "add_capability",
            json!({"id": "cap:a", "satisfies": "req:a", "tier": null}),
            "add_capability",
            &["\"cap:a\"", "\"req:a\"", "nulled=[\"tier\"]"],
        ),
        (
            "set_capability_status",
            json!({"capability_id": "cap:a", "status": "implemented"}),
            "set_capability_status",
            &["\"cap:a\"", "\"implemented\""],
        ),
        (
            "add_component",
            json!({"id": "cmp:a", "level": "module", "name": null}),
            "add_component",
            &["\"cmp:a\"", "Some(\"module\")", "nulled=[\"name\"]"],
        ),
        (
            "add_constraint",
            json!({"id": "con:a", "statement": "At most ten.", "name": null}),
            "add_constraint",
            &["\"con:a\"", "Some(\"At most ten.\")", "nulled=[\"name\"]"],
        ),
        (
            "add_interface",
            json!({"id": "ifc:a", "provided_by": ["cmp:a"], "spec": null}),
            "add_interface",
            &["\"ifc:a\"", "\"cmp:a\"", "nulled=[\"spec\"]"],
        ),
        (
            "set_interface_spec",
            json!({"interface_id": "ifc:a", "medium": "library"}),
            "set_interface_spec",
            &["\"ifc:a\"", "Some(\"library\")"],
        ),
        (
            "add_epoch",
            json!({"id": "epoch:a", "sequence": 3, "name": null}),
            "add_epoch",
            &[
                "\"epoch:a\"",
                "Some(3)",
                "nulled=[\"name\"]",
                "planned=false",
            ],
        ),
        (
            "plan_epoch",
            json!({"id": "epoch:a", "name": null, "steps": [{"item_id": "cap:a", "needs": ["cap:b"]}]}),
            "plan_epoch",
            &[
                "\"epoch:a\"",
                "nulled=[\"name\"]",
                "item_id: \"cap:a\"",
                "\"cap:b\"",
            ],
        ),
        (
            "close_increment",
            json!({"epoch_id": "epoch:a", "how": "deferred", "reason": "Later."}),
            "close_increment",
            &[
                "\"epoch:a\"",
                "\"deferred\"",
                "Some(\"Later.\")",
                "unfinished=Unfinished",
            ],
        ),
        (
            "add_release",
            json!({"id": "rel:a", "version": "1.0", "name": null}),
            "add_release",
            &["\"rel:a\"", "Some(\"1.0\")", "nulled=[\"name\"]"],
        ),
        (
            "release_includes_all",
            json!({"release_id": "rel:a", "apply": true}),
            "includes_all",
            &["\"rel:a\"", "true"],
        ),
        (
            "record_finding",
            json!({
                "id": "fact:a", "subject_id": "req:a", "statement": "It is so.", "name": null,
                "steps": [" root-cause ", "", "get_node", "root-cause"],
            }),
            "record_finding",
            &[
                "\"fact:a\"",
                "\"req:a\"",
                "Some([\"root-cause\", \"get_node\"])",
                "nulled=[\"name\"]",
            ],
        ),
        (
            "add_inference",
            json!({"id": "inf:a", "rule": "modus_ponens", "premises": ["req:a", "req:b"], "conclusion": "req:c", "name": null}),
            "add_inference",
            &[
                "\"inf:a\"",
                "[\"req:a\", \"req:b\"]",
                "\"req:c\"",
                "nulled=[\"name\"]",
                "both=(false, false)",
            ],
        ),
        (
            "add_verification",
            json!({"id": "ver:a", "status": "passing", "name": null}),
            "add_verification",
            &[
                "\"ver:a\"",
                "Some(\"passing\")",
                "nulled=[\"name\"]",
                "reads=",
            ],
        ),
        (
            "set_verification_status",
            json!({"verification_id": "ver:a", "status": "failing", "findings": "One fell."}),
            "set_verification_status",
            &["\"ver:a\"", "\"failing\"", "Some(\"One fell.\")"],
        ),
        (
            "genesis",
            json!({"project_id": "prj:a", "name": "A"}),
            "genesis",
            &["\"prj:a\"", "\"A\""],
        ),
        (
            "set_closure_criterion",
            json!({"project_id": "prj:a", "legs": ["built"], "threshold": 0.5}),
            "set_closure_criterion",
            &["\"prj:a\"", "[\"built\"]", "0.5"],
        ),
        (
            "ask_question",
            json!({"question": "Which one", "asked_of": "who:a", "about": ["req:a"]}),
            "ask_question",
            &["\"Which one\"", "\"who:a\"", "[\"req:a\"]"],
        ),
        (
            "answer_question",
            json!({"gap_id": "gap:a", "question_id": "ques:a", "answer": "The first."}),
            "answer_question",
            &["named=\"ques:a\"", "\"The first.\""],
        ),
        (
            "answer_question",
            json!({"gap_id": "gap:a", "answer": "The first."}),
            "answer_question",
            &["named=\"gap:a\""],
        ),
        (
            "add_artifact",
            json!({"id": "art:a", "location": "a.rs", "name": null}),
            "add_artifact",
            &["\"art:a\"", "Some(\"a.rs\")", "nulled=[\"name\"]"],
        ),
        (
            "link_artifact",
            json!({"artifact_id": "art:a", "target_id": "cap:b"}),
            "link_artifact",
            &["\"art:a\"", "\"cap:b\"", "target_type=\"Capability\""],
        ),
        (
            "link_artifact",
            json!({"artifact_id": "art:a", "target_id": "cap:b", "target_type": "Component"}),
            "link_artifact",
            &["target_type=\"Component\""],
        ),
        (
            "realizes",
            json!({"artifact_id": "art:a", "target_id": "cap:b", "completeness": "full"}),
            "realizes",
            &["art:a Capability cap:b Some(\"full\") None"],
        ),
        (
            "set_artifact_checksums",
            json!({"accepts": [{"artifact_id": "art:a", "checksum": "sha256:ab", "disposition": "design_updated"}], "check_only": true}),
            "set_artifact_checksums",
            &["\"art:a\"", "sha256:ab", "true"],
        ),
        (
            "add_change_event",
            json!({"id": "chg:a", "summary": "It moved.", "name": null}),
            "add_change_event",
            &["\"chg:a\"", "Some(\"It moved.\")", "nulled=[\"name\"]"],
        ),
        (
            "snapshot_before_change",
            json!({
                "epoch_id": "epoch:a", "change_event_id": "chg:a", "name": "A", "target_id": "req:a",
                "change_type": "revision", "action": "modified",
            }),
            "snapshot_before_change",
            &["\"epoch:a\"", "\"chg:a\"", "\"req:a\"", "\"modified\""],
        ),
        (
            "claim_region",
            json!({"contributor_id": "who:a", "seed_id": "cap:b", "seat": "seat:a", "note": "mine"}),
            "claim_region",
            &[
                "\"who:a\"",
                "\"cap:b\"",
                "depth: 2",
                "Some(\"mine\")",
                "\"seat:a\"",
            ],
        ),
        (
            "release_claim",
            json!({"contributor_id": "who:a", "seed_id": "cap:b"}),
            "release_claim",
            &["\"who:a\"", "\"cap:b\""],
        ),
        (
            "governed_by",
            json!({"from_id": "cap:b", "to_id": "dec:a", "note": "parked"}),
            "governed_by",
            &["\"cap:b\"", "\"dec:a\"", "Some(\"parked\")"],
        ),
        (
            "authored_by",
            json!({"from_id": "cap:b", "contributor_id": "who:a", "role": "author"}),
            "authored_by",
            &["\"cap:b\"", "\"who:a\"", "Some(\"author\")"],
        ),
        (
            "review_relations",
            json!({"node_id": "cap:b", "note": "none fits"}),
            "review_relations",
            &[
                "this_design=\"0123456789abcdef\"",
                "\"cap:b\"",
                "Some(\"none fits\")",
            ],
        ),
        (
            "draw_edges",
            json!({"edges": [{"tool": "contains", "arguments": {}}], "check_only": true}),
            "draw_edges",
            &["\"contains\"", "unfit=[Some(", "check_only=true"],
        ),
        (
            "acknowledge_gaps",
            json!({"gaps": [{"gap_id": "gap:a", "affected_ids": ["cap:b"], "reason": "It is fine."}]}),
            "record_acknowledgement",
            &["\"gap:a\"", "[\"cap:b\"]", "\"It is fine.\""],
        ),
    ]
}

/// Each is told what the call says, once; what it refuses is refused in its words; and nothing is left written.
#[test]
fn a_kind_is_asked_what_the_call_says_and_its_refusal_ends_the_call() {
    let holds = || StandInReader::new().with_record("Capability", "cap:b", props! {"name" => "B"});
    for (tool, args, ask, told) in every_write() {
        let open = holding(holds());
        fails(ask, "it may not be so");
        match call(&open, tool, args) {
            Answer::Refusal(words)
            | Answer::Failure(words)
            | Answer::BadArguments(words)
            | Answer::BadArgumentsWithData(words, _) => {
                assert!(words.contains("it may not be so"), "{tool}: {words}");
            }
            other => panic!("{tool} was not refused: {other:?}"),
        }
        let asked = asked();
        let of: Vec<&String> = asked
            .iter()
            .filter(|said| said.split(' ').next() == Some(ask))
            .collect();
        assert_eq!(of.len(), 1, "{tool}: {asked:?}");
        for part in told {
            assert!(
                of[0].contains(part),
                "{tool} does not say {part}: {}",
                of[0]
            );
        }
        assert_eq!(asked.last().unwrap(), "discard", "{tool}: {asked:?}");
        no_longer_fails(ask);
    }
}

/// `get_node` says of every record whether a decision withdrew it, of a part what is built of it, and a list of records
/// says the same of each, with who acted.
#[test]
fn a_record_is_read_with_what_the_kinds_say_of_it() {
    let holds = StandInReader::new()
        .with_record("Component", "cmp:a", props! {"name" => "A"})
        .with_record("Actor", "who:a", props! {"name" => "W"})
        .with_link("AUTHORED_BY", "cmp:a", "who:a", props! {"role" => "author"});
    let open = holding(holds);
    answers("discontinued", true);
    answers(
        "built_reading",
        BuiltReading {
            reads_as: BuildState::PartlyBuilt,
            capabilities_allocated: 3,
            capabilities_built: 1,
            files_built: 0,
            checks_passing: 0,
        },
    );
    let args = json!({"id": "cmp:a", "include_edges": true});
    let reply = data(call(&open, "get_node", args.clone()));
    assert_eq!(reply["node"]["discontinued"], true, "{reply}");
    assert_eq!(reply["node"]["built_reading"]["reads_as"], "partly_built");
    assert_eq!(reply["node"]["built_reading"]["capabilities_allocated"], 3);
    asked();
    let other = data(call(&open, "get_node", json!({"id": "who:a"})));
    assert!(other["node"].get("built_reading").is_none(), "{other}");
    let asks = asked();
    assert!(asks.contains(&"discontinued who:a".to_string()), "{asks:?}");
    assert!(
        !asks.iter().any(|a| a.starts_with("built_reading")),
        "{asks:?}"
    );
    each_read_that_fails_is_the_answer(
        &open,
        "get_node",
        &args,
        &["discontinued", "built_reading"],
    );
    answers(
        "on_record",
        Some(WhoActed::from([("answered_via", "unknown")])),
    );
    let args = json!({"node_type": "Component"});
    let listed = data(call(&open, "scan_nodes", args.clone()));
    assert_eq!(listed["items"][0]["discontinued"], true, "{listed}");
    assert_eq!(
        listed["items"][0]["who_acted"],
        json!({"answered_via": "unknown"})
    );
    let reads = ["discontinued", "built_reading", "on_record"];
    each_read_that_fails_is_the_answer(&open, "scan_nodes", &args, &reads);
}

/// `get_node` says who a record and each link it lists was last written for, beside their properties, only when it is asked.
#[test]
fn a_record_says_who_it_was_last_written_for_when_it_is_asked() {
    let by = |who: &str| graph::LastWriter {
        writes_for: Some(who.into()),
        ..graph::LastWriter::unknown()
    };
    let holds = StandInReader::new()
        .with_record("Actor", "who:a", props! {"name" => "A"})
        .with_record("Actor", "who:b", props! {"name" => "B"})
        .with_link("DEPENDS_ON", "who:a", "who:b", props! {})
        .with_link("DEPENDS_ON", "who:b", "who:a", props! {})
        .with_record_writer("Actor", "who:a", by("who:mia"))
        .with_link_writer("DEPENDS_ON", "who:b", "who:a", by("who:sam"));
    let open = holding(holds);
    answers("discontinued", false);
    let member = "last_written";
    for args in [
        json!({"id": "who:a", "include_edges": true}),
        json!({"id": "who:a", "include_edges": true, "last_written": false}),
        json!({"id": "who:a", "include_edges": true, "last_written": null}),
    ] {
        let reply = data(call(&open, "get_node", args));
        assert!(!reply.to_string().contains(member), "{reply}");
        assert!(!asked().iter().any(|a| a.starts_with(member)));
    }
    let args = json!({"id": "who:a", "include_edges": true, "last_written": true});
    let mut reply = data(call(&open, "get_node", args.clone()));
    let word = |who: &str| json!({"for": who, "through": "the kinds' word"});
    assert_eq!(reply["node"][member], word("who:mia"), "{reply}");
    assert!(reply["node"]["properties"].get(member).is_none());
    for row in reply["edges"]["items"].as_array_mut().unwrap() {
        let who = match row["direction"] == "in" {
            true => "who:sam",
            false => "-",
        };
        assert_eq!(row[member], word(who), "{row}");
        row.as_object_mut().unwrap().remove(member);
    }
    // Everything else is the reply that was not asked for it, whatever the budget.
    reply["node"].as_object_mut().unwrap().remove(member);
    let plain = json!({"id": "who:a", "include_edges": true});
    assert_eq!(reply, data(call(&open, "get_node", plain)));
    asked();
    let alone = json!({"id": "who:a", "last_written": true, "budget_chars": 1});
    let alone = data(call(&open, "get_node", alone));
    assert_eq!(alone["node"][member], word("who:mia"), "{alone}");
    each_read_that_fails_is_the_answer(&open, "get_node", &args, &[member]);
    // There is nobody to name for a record that is not there.
    let none = data(call(
        &open,
        "get_node",
        json!({"id": "who:c", "last_written": true}),
    ));
    assert!(
        none["node"].is_null() && none.get(member).is_none(),
        "{none}"
    );
}

/// A hit is given its claim's age, and a linked record that stands for another design's is given that design and id.
#[test]
fn a_hit_is_given_its_age_and_what_a_reference_stands_for() {
    let open = holding(StandInReader::new());
    let record = Record {
        record_type: "Fact".into(),
        id: "fact:a".into(),
        properties: props! {"name" => "A"},
    };
    let link = graph::Link {
        link_type: "DEPENDS_ON".into(),
        from: "fact:a".into(),
        to: "xref:there".into(),
        properties: props! {},
    };
    finds(vec![Hit {
        id: record.id.clone(),
        record_type: record.record_type.clone(),
        score: 1.0,
        record,
        linked: vec![Neighbour {
            link,
            direction: Direction::Out,
        }],
    }]);
    answers(
        "claim_age",
        graph::dates::ClaimAge {
            as_of: Some("2026-12-01".into()),
            age_days: Some(26),
            ..Default::default()
        },
    );
    answers(
        "reference_target",
        Some(("far".to_string(), "req:theirs".to_string())),
    );
    let args = json!({"query": "a"});
    let reply = data(call(&open, "search_design", args.clone()));
    let asks = asked();
    assert_eq!(
        asks[1..3],
        ["claim_age fact:a 2026-12-27", "reference_target xref:there"]
    );
    let hit = &reply["hits"][0];
    assert_eq!(
        (&hit["as_of"], &hit["age_days"]),
        (&json!("2026-12-01"), &json!(26))
    );
    assert_eq!(hit["linked"][0]["design"], "far");
    assert_eq!(hit["linked"][0]["design_node_id"], "req:theirs");
    each_read_that_fails_is_the_answer(
        &open,
        "search_design",
        &args,
        &["claim_age", "reference_target"],
    );
}

/// What `hub` is handed of other designs is each of the five readings, and one that fails is the answer.
#[test]
fn what_a_design_keeps_of_others_is_read_whole_or_not_at_all() {
    let holds = StandInReader::new()
        .with_record("Requirement", "req:a", props! {"name" => "A"})
        .with_link("CONTRADICTS", "req:a", "xref:a", props! {});
    let open = holding(holds);
    answers(
        "references",
        vec![Reference {
            id: "xref:a".into(),
            design: "far".into(),
            node_id: "req:theirs".into(),
            node_type: None,
            name: "Theirs".into(),
            fingerprint_at_link: None,
            links: vec![],
        }],
    );
    let _ = data(call(&open, "upstream_status", json!({})));
    let asks = asked();
    assert!(
        asks.last()
            .unwrap()
            .contains("pins=0 missing=0 references=1"),
        "{asks:?}"
    );
    let reads = ["pins", "references", "received", "sent"];
    each_read_that_fails_is_the_answer(&open, "upstream_status", &json!({}), &reads);

    use hub::far::AnswersForOthers;
    let view = open.seen(StopSignal::default(), None);
    answers(
        "reasoning_references",
        std::sync::Arc::new(vec![checks::far::Reference {
            id: "xref:a".into(),
            design: "far".into(),
            record: "req:theirs".into(),
        }]),
    );
    let kept = open.references(&view).unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(
        (&*kept[0].id, &*kept[0].design, &*kept[0].record),
        ("xref:a", "far", "req:theirs")
    );
    answers(
        "reference_target",
        Some(("far".to_string(), "req:theirs".to_string())),
    );
    let far = open.stands_for(&view, "xref:a").unwrap();
    assert_eq!(far, Some(("far".into(), "req:theirs".into())));
}

/// `open_questions` for one person asks whether that person is there, and of each answer whether an agent gave it.
#[test]
fn the_questions_of_one_person_are_read_when_that_person_is_there() {
    let answered = props! {
        "name" => "Q", "question" => "Which", "status" => "answered", "answer" => "So.", "answered_by" => "who:a",
        "asked_of" => "who:a", "origin" => "asker",
    };
    let open = holding(StandInReader::new().with_record("Question", "ques:a", answered));
    let args = json!({"asked_of": "who:a"});
    let _ = data(call(&open, "open_questions", args.clone()));
    let asks = asked();
    assert_eq!(
        asks[0],
        "require_contributor who:a open_questions read the questions put to"
    );
    answers("require_contributor", "nobody is called so");
    let refused = call(&open, "open_questions", args.clone());
    assert_eq!(refused, Answer::Refusal("nobody is called so".into()));
    assert_eq!(asked().len(), 1, "nothing more is read");
    no_answer("require_contributor");
    each_read_that_fails_is_the_answer(&open, "open_questions", &args, &["require_contributor"]);
}

/// An acknowledgement that is refused takes the others with it; a look writes none; and a question put is answered by the id it
/// is kept under.
#[test]
fn findings_are_acknowledged_all_or_none() {
    let holds = StandInReader::new().with_record(
        "Requirement",
        "req:a",
        props! {"name" => "A", "status" => "accepted"},
    );
    let open = holding(holds);
    answers("record_acknowledgement", "dec:ack".to_string());
    let gap = |id: &str| json!({"gap_id": id, "affected_ids": ["req:a"], "reason": "It is fine.", "approver": "who:a"});
    let args = |look: bool| json!({"gaps": [gap("gap:a"), gap("gap:b")], "check_only": look});
    let reply = data(call(&open, "acknowledge_gaps", args(true)));
    assert_eq!(
        (&reply["checked"], &reply["would_apply"]),
        (&json!(2), &json!(true))
    );
    let found =
        |n: usize| asked()[1 + n].starts_with(&format!("record_acknowledgement found={n} "));
    assert!(found(1), "an item finds what the one before it wrote");
    let _ = data(call(&open, "acknowledge_gaps", args(false)));
    assert_eq!(asked().last().unwrap(), "commit");
    fails("record_acknowledgement", "it may not be so");
    let reply = data(call(&open, "acknowledge_gaps", args(true)));
    assert_eq!(
        reply["failures"].as_array().unwrap().len(),
        2,
        "every one is named: {reply}"
    );
    let asks = asked();
    let refused = asks.iter().filter(|a| a.contains("found=2 "));
    assert_eq!(
        refused.count(),
        2,
        "what a refused item left is taken back: {asks:?}"
    );
    match call(&open, "acknowledge_gaps", args(false)) {
        Answer::BadArgumentsWithData(words, data) => {
            assert!(words.contains("[1] gap:b: it may not be so"), "{words}");
            assert_eq!(data["failures"][0]["index"], 0);
        }
        other => panic!("{other:?}"),
    }
    asked();

    let bare = checks::Finding::new(
        checks::FindingName::UnsatisfiedRequirement,
        checks::Scope::Capability,
        0.7,
        "Nothing meets A",
        "It would not be built.",
        vec!["req:a".into()],
        2,
        "",
    );
    answers(
        "run_checks",
        checks::Found {
            findings: vec![bare.clone()],
            not_computed: vec![],
            looked: Default::default(),
        },
    );
    let found = data(call(&open, "detect_gaps", json!({})));
    let gap = found["items"][0].clone();
    assert_eq!(gap["id"], bare.id, "{found}");
    let first = data(call(&open, "gap_to_prompt", json!({"gap": gap})));
    assert_eq!(first["status"], "needs_llm", "{first}");
    assert!(
        !asked()
            .iter()
            .any(|a| a.starts_with("record_put_for_finding"))
    );
    answers("record_put_for_finding", "ques:put".to_string());
    let prompt = first["prompts"][0]["id"].clone();
    let args = json!({
        "gap": gap, "answers": [{"id": prompt, "text": " What will do it "}], "asked_of": "who:a", "batch": "roof",
        "evidence": ["art:a"],
    });
    let second = data(call(&open, "gap_to_prompt", args.clone()));
    assert_eq!(second["question_id"], "ques:put");
    let asks = asked();
    let put = asks
        .iter()
        .find(|a| a.starts_with("record_put_for_finding"))
        .unwrap();
    for says in [
        "\"What will do it\"",
        "Some(\"who:a\")",
        "Some(\"roof\")",
        "[\"art:a\"]",
        "rephrase_degraded: false",
    ] {
        assert!(put.contains(says), "{says} in {put}");
    }
    fails("record_put_for_finding", "nobody is called so");
    let refused = call(&open, "gap_to_prompt", args);
    assert_eq!(refused, Answer::BadArguments("nobody is called so".into()));
}

fn kept() -> Revision {
    Revision {
        replaced: vec![],
        added: vec![],
        removed: vec![],
        changed: true,
        prior_content_hash: "0011".into(),
        prior_state_preserved_in: Some("snap:a".into()),
        fields_preserved_in: Default::default(),
        fields_at_risk: vec![],
        shortened: vec![],
        note: "kept".into(),
        edges_changed: None,
    }
}

/// `replace_text` finds the type of the record, keeps what it held, and says whose word settles it by whether there is an owner.
#[test]
fn a_text_edited_is_kept_as_it_was_and_the_hint_is_by_who_owns_the_design() {
    let holds = StandInReader::new().with_record(
        "Requirement",
        "req:a",
        props! {"name" => "A", "statement" => "It stands."},
    );
    let open = holding(holds);
    answers("revision_of", kept());
    let edit =
        |new: &str| json!({"node_id": "req:a", "field": "statement", "old": "stands", "new": new});
    let reply = data(call(&open, "replace_text", edit("stands still")));
    let asks = asked();
    let order: Vec<&str> = asks.iter().map(|a| a.split(' ').next().unwrap()).collect();
    let expected = [
        "batch",
        "resolve",
        "preserve_prior",
        "revision_of",
        "owner_can_settle",
        "on_record",
        "commit",
    ];
    assert_eq!(order, expected);
    assert_eq!(asks[1], "resolve None req:a node_type");
    assert!(asks[2].contains("It stands still."), "{asks:?}");
    assert_eq!(reply["node"]["properties"]["statement"], "It stands still.");
    assert_eq!(reply["revision"]["prior_state_preserved_in"], "snap:a");
    answers("owner_can_settle", true);
    let owned = data(call(&open, "replace_text", edit("stands on")));
    assert_ne!(reply["loop_hint"], owned["loop_hint"]);
    let reads = [
        "preserve_prior",
        "revision_of",
        "owner_can_settle",
        "on_record",
    ];
    each_read_that_fails_is_the_answer(&open, "replace_text", &edit("stands by"), &reads);
    let _ = data(call(&open, "replace_text", edit("stands")));
    let asks = asked();
    assert!(
        !asks.iter().any(|a| a.starts_with("preserve_prior")),
        "nothing moved: {asks:?}"
    );
}

/// A link written by `create_edges` finds the types its call does not say, and is answered with who acted.
#[test]
fn links_written_find_the_types_that_are_not_said() {
    let holds = StandInReader::new()
        .with_record("Capability", "cap:b", props! {"name" => "B"})
        .with_record("Requirement", "req:a", props! {"name" => "A"});
    let open = holding(holds);
    answers("on_link", Some(WhoActed::from([("author", "unknown")])));
    let link = json!({"edge_type": "SATISFIES", "from_id": "cap:b", "to_id": "req:a", "to_type": "Requirement"});
    let reply = data(call(&open, "create_edges", json!({"edges": [link]})));
    let asks = asked();
    let resolved: Vec<&String> = asks.iter().filter(|a| a.starts_with("resolve")).collect();
    assert_eq!(
        resolved,
        [
            "resolve None cap:b from_type",
            "resolve Some(\"Requirement\") req:a to_type"
        ]
    );
    assert_eq!(
        reply["items"][0]["who_acted"],
        json!({"author": "unknown"}),
        "{reply}"
    );
    let reply = data(call(&open, "create_edge", link));
    assert_eq!(reply["who_acted"], json!({"author": "unknown"}), "{reply}");
}

/// An import keeps what it replaces by `kinds`' own keeping, one for the whole of it, and is told in `exchange`'s words what
/// was done.
#[test]
fn an_import_keeps_what_it_replaces_as_the_kinds_do() {
    let open = holding(StandInReader::new());
    let wait = std::time::Duration::from_secs(1);
    let facts = WriterFacts::nobody("a test");
    let mut batch = open
        .write(wait, facts, StopSignal::default(), None)
        .unwrap();
    asked();
    let prior = Record {
        record_type: "Requirement".into(),
        id: "req:a".into(),
        properties: props! {"name" => "Before"},
    };
    let now = props! {"name" => "After"};
    let mut keeps = tools::on_exchange::keeping_earlier::<StandsIn>();
    use exchange::EarlierContent;
    for (kept, told) in [
        (Kept::NothingReplaced, EarlierContent::NothingReplaced),
        (
            Kept::In(vec!["snap:a".into()]),
            EarlierContent::KeptIn(vec!["snap:a".into()]),
        ),
        (
            Kept::Not("it may not be".into()),
            EarlierContent::NotKept("it may not be".into()),
        ),
    ] {
        answers("keep_before_an_import", kept);
        assert_eq!(keeps(&mut batch, &prior, &now).unwrap(), told);
    }
    let asks = asked();
    for (at, ask) in asks.iter().enumerate() {
        let one_keeping = format!("keep_before_an_import {} req:a", at + 1);
        assert!(
            ask.starts_with(&one_keeping) && ask.contains("After"),
            "{asks:?}"
        );
    }
    fails("keep_before_an_import", "the disk is gone");
    assert!(keeps(&mut batch, &prior, &now).is_err());
}
