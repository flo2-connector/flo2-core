//! The reply a tool makes of what `kinds` answers: every part the answer holds is in it, and a part it does not hold is not.

use graph::stand_in::StandInReader;
use graph::{Link, Record, props};
use kinds::common::bulk::Failure;
use kinds::common::drawn::Drawn;
use kinds::common::keep_prior::Revision;
use kinds::common::near_match::{JudgedDistinct, NearMatch, SearchFirst, Supersession};
use kinds::common::prose::{
    AbsorbedMarkup, NameStillReadsOpen, ProseCurrency, SettledQuestionProse,
};
use kinds::common::who_acted::WhoActed;
use kinds::{
    capability, claims, component, constraint, decision, finding, interface, project_start,
    question, requirement, typed_links, verification,
};
use serde_json::{Value, json};
use tools::answer::Answer;

use crate::stand_ins::{answers, asked, call, data, fails, holding, no_answer, no_longer_fails};

fn record(record_type: &str, id: &str) -> Record {
    Record {
        record_type: record_type.into(),
        id: id.into(),
        properties: props! {"name" => "As written"},
    }
}

fn link(link_type: &str, from: &str, to: &str) -> Link {
    Link {
        link_type: link_type.into(),
        from: from.into(),
        to: to.into(),
        properties: props! {"note" => "as drawn"},
    }
}

fn drawn() -> Drawn {
    Drawn {
        drawn: vec!["cap:b SATISFIES req:a".into()],
        already_present: vec!["cmp:c REALIZES cap:b".into()],
    }
}

fn revision() -> Revision {
    Revision {
        replaced: vec![],
        added: vec!["summary".into()],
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

fn judged() -> JudgedDistinct {
    JudgedDistinct {
        recorded: vec!["req:near".into()],
        not_recorded: vec![],
        note: "told apart".into(),
    }
}

fn replaced() -> Vec<Supersession> {
    vec![Supersession {
        replaced: "req:old".into(),
        retired_by: "dec:retires".into(),
        moved: vec![],
        stays_on_replaced: vec![],
        ending: "it ends".into(),
        change_event: None,
        snapshot: None,
        standing: "accepted".into(),
        drawn: Drawn::default(),
    }]
}

fn near() -> SearchFirst {
    SearchFirst {
        near_matches: vec![NearMatch {
            node_id: "req:near".into(),
            node_type: "Requirement".into(),
            name: "Near".into(),
            kind: None,
            statement_kind: None,
        }],
        unavailable: None,
        note: None,
    }
}

fn rebuilt() -> Vec<search::Rebuilt> {
    vec![search::Rebuilt {
        why: search::Why::New,
        records: 7,
        at: graph::CommitNumber::ZERO,
    }]
}

fn prose() -> ProseCurrency {
    ProseCurrency {
        field: "description",
        written_under_status: "planned".into(),
        status_now: "implemented".into(),
        excerpt: "It will".into(),
        note: "read it again".into(),
    }
}

fn worked_out() -> kinds::calculation::WorkedOut {
    kinds::calculation::WorkedOut {
        calculation: "art:calculation:con:a".into(),
        result: "total".into(),
        value: "3 g".into(),
        exact: None,
        formula: vec!["total = a + b = 3 g".into()],
        working: vec!["1. a = 1 g (given)".into()],
        inputs_without_source: vec!["a".into()],
    }
}

fn markup() -> AbsorbedMarkup {
    AbsorbedMarkup {
        field: "summary",
        lost: vec!["affected"],
        note: "sent inside the text".into(),
    }
}

fn reads_open() -> NameStillReadsOpen {
    NameStillReadsOpen {
        name: "OPEN: which".into(),
        status: "accepted",
        note: "name it again",
    }
}

fn settled_prose() -> SettledQuestionProse {
    SettledQuestionProse {
        governs: vec![],
        decision_id: "dec:a".into(),
        note: "it still asks".into(),
    }
}

/// The names of the parts a reply holds beside the record's own four.
fn beside_the_record(reply: &Value) -> Vec<&str> {
    let own = ["node_id", "node_type", "graph_id", "properties"];
    let mut names: Vec<&str> = reply
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    names.retain(|n| !own.contains(n));
    names.sort_unstable();
    names
}

fn is_the_record(reply: &Value, record_type: &str, id: &str) {
    assert_eq!(reply["node_type"], record_type, "{reply}");
    assert_eq!(reply["node_id"], id, "{reply}");
    assert_eq!(reply["graph_id"], "0123456789abcdef", "{reply}");
    assert_eq!(reply["properties"]["name"], "As written", "{reply}");
}

/// The parts of the reply of a write that finds what is like it and what it replaced.
fn says_all_it_was_given(reply: &Value) {
    assert_eq!(reply["unset"], json!(["name"]));
    assert_eq!(reply["edges_drawn"], json!(["cap:b SATISFIES req:a"]));
    assert_eq!(
        reply["edges_already_present"],
        json!(["cmp:c REALIZES cap:b"])
    );
    assert_eq!(
        reply["search_first"]["near_matches"][0]["node_id"],
        "req:near"
    );
    assert_eq!(reply["revision"]["prior_state_preserved_in"], "snap:a");
    assert_eq!(
        reply["revision"]["edges_changed"], 1,
        "the links it drew are counted"
    );
    let rebuilt = reply["index_rebuilt"][0].as_str().unwrap();
    assert!(rebuilt.contains("commit 0, 7 record(s)"), "{rebuilt}");
}

/// `add_requirement` and `add_decision` say all that is found, and nothing of what is not.
#[test]
fn a_need_and_a_choice_say_what_was_found_beside_them() {
    let open = holding(StandInReader::new());
    let added = requirement::Added {
        record: record("Requirement", "req:a"),
        drawn: drawn(),
        replaced: replaced(),
        judged_distinct: Some(judged()),
        approver_not_drawn: Some("nobody of that name".into()),
        source_note: Some("no source".into()),
        search_first: Some(near()),
        revision: Some(revision()),
        unset: vec!["name".into()],
        rebuilt: rebuilt(),
    };
    answers("add_requirement", added.clone());
    let reply = data(call(&open, "add_requirement", json!({"id": "req:a"})));
    is_the_record(&reply, "Requirement", "req:a");
    says_all_it_was_given(&reply);
    assert_eq!(reply["replaced"][0]["replaced"], "req:old");
    assert_eq!(reply["judged_distinct"]["recorded"], json!(["req:near"]));
    assert_eq!(reply["approver_not_drawn"], "nobody of that name");
    assert_eq!(reply["source_note"], "no source");
    assert_eq!(reply["loop_hint"], requirement::LOOP_HINT);
    assert_eq!(asked().last().unwrap(), "commit");

    let bare = requirement::Added {
        drawn: Drawn::default(),
        replaced: vec![],
        judged_distinct: None,
        approver_not_drawn: None,
        source_note: None,
        search_first: Some(SearchFirst {
            near_matches: vec![],
            unavailable: None,
            note: None,
        }),
        revision: None,
        unset: vec![],
        rebuilt: vec![],
        ..added
    };
    answers("add_requirement", bare);
    let reply = data(call(&open, "add_requirement", json!({"id": "req:a"})));
    assert_eq!(beside_the_record(&reply), ["loop_hint"]);

    let decided = decision::DecisionAdded {
        record: record("Decision", "dec:a"),
        drawn: drawn(),
        replaced: replaced(),
        judged_distinct: Some(judged()),
        approver_not_drawn: Some("nobody of that name".into()),
        search_first: Some(near()),
        revision: Some(revision()),
        unset: vec!["name".into()],
        rebuilt: rebuilt(),
        landed: Some("proposed".into()),
        owner_can_settle: false,
        name_still_reads_open: Some(reads_open()),
        absorbed_markup: Some(markup()),
        worked_out: vec![worked_out()],
    };
    answers("add_decision", decided.clone());
    let reply = data(call(&open, "add_decision", json!({"id": "dec:a"})));
    is_the_record(&reply, "Decision", "dec:a");
    says_all_it_was_given(&reply);
    assert_eq!(reply["replaced"][0]["retired_by"], "dec:retires");
    assert_eq!(reply["judged_distinct"]["note"], "told apart");
    assert_eq!(reply["approver_not_drawn"], "nobody of that name");
    assert_eq!(reply["name_still_reads_open"]["name"], "OPEN: which");
    assert_eq!(reply["absorbed_markup"]["lost"], json!(["affected"]));
    assert_eq!(reply["worked_out"], json!([worked_out()]));
    let for_the_owner = reply["loop_hint"].clone();
    let owner = decision::DecisionAdded {
        owner_can_settle: true,
        name_still_reads_open: None,
        absorbed_markup: None,
        worked_out: vec![],
        ..decided
    };
    answers("add_decision", owner);
    let reply = data(call(&open, "add_decision", json!({"id": "dec:a"})));
    assert_ne!(
        reply["loop_hint"], for_the_owner,
        "the hint is by whose call it is"
    );
    assert!(reply.get("name_still_reads_open").is_none());
    assert!(reply.get("absorbed_markup").is_none());
}

/// So do a function, a part, a limit and an interface; and a function drawn to a need without saying how much of it is asked.
#[test]
fn what_is_built_says_what_was_found_beside_it() {
    let open = holding(StandInReader::new().with_record("Requirement", "req:a", props! {}));
    let mut satisfies = link("SATISFIES", "cap:a", "req:a");
    let function = capability::Added {
        record: record("Capability", "cap:a"),
        drawn: drawn(),
        replaced: replaced(),
        judged_distinct: Some(judged()),
        loop_hint: "loop: as the kind says",
        search_first: Some(near()),
        revision: Some(revision()),
        unset: vec!["name".into()],
        rebuilt: rebuilt(),
        coverage_not_said: Some(satisfies.clone()),
    };
    answers("add_capability", function.clone());
    let reply = data(call(&open, "add_capability", json!({"id": "cap:a"})));
    is_the_record(&reply, "Capability", "cap:a");
    says_all_it_was_given(&reply);
    assert_eq!(reply["replaced"][0]["replaced"], "req:old");
    assert_eq!(reply["judged_distinct"]["note"], "told apart");
    assert_eq!(reply["loop_hint"], "loop: as the kind says");
    let not_said = reply["coverage_not_said"].to_string();
    assert!(not_said.contains("cap:a SATISFIES req:a"), "{not_said}");
    satisfies.properties = props! {"coverage" => "full"};
    answers(
        "add_capability",
        capability::Added {
            coverage_not_said: Some(satisfies),
            ..function
        },
    );
    let reply = data(call(&open, "add_capability", json!({"id": "cap:a"})));
    assert!(reply.get("coverage_not_said").is_none(), "{reply}");

    answers(
        "add_component",
        component::Added {
            record: record("Component", "cmp:a"),
            drawn: drawn(),
            replaced: replaced(),
            judged_distinct: Some(judged()),
            search_first: Some(near()),
            revision: Some(revision()),
            unset: vec!["name".into()],
            rebuilt: rebuilt(),
        },
    );
    let reply = data(call(&open, "add_component", json!({"id": "cmp:a"})));
    is_the_record(&reply, "Component", "cmp:a");
    says_all_it_was_given(&reply);
    assert_eq!(reply["replaced"][0]["replaced"], "req:old");
    assert!(reply.get("loop_hint").is_none(), "{reply}");

    answers(
        "add_constraint",
        constraint::Added {
            record: record("Constraint", "con:a"),
            drawn: drawn(),
            judged_distinct: Some(judged()),
            search_first: Some(near()),
            revision: Some(revision()),
            source_note: Some("no source".into()),
            unset: vec!["name".into()],
            worked_out: Some(worked_out()),
            rebuilt: rebuilt(),
        },
    );
    let reply = data(call(&open, "add_constraint", json!({"id": "con:a"})));
    is_the_record(&reply, "Constraint", "con:a");
    says_all_it_was_given(&reply);
    assert_eq!(reply["judged_distinct"]["note"], "told apart");
    assert_eq!(reply["source_note"], "no source");
    assert_eq!(reply["loop_hint"], constraint::LOOP_HINT);
    assert_eq!(reply["worked_out"], json!([worked_out()]));

    answers(
        "add_interface",
        interface::Added {
            record: record("Interface", "ifc:a"),
            drawn: drawn(),
            loop_hint: "loop: as the kind says",
            search_first: Some(near()),
            revision: Some(revision()),
            unset: vec!["name".into()],
            rebuilt: rebuilt(),
        },
    );
    let reply = data(call(&open, "add_interface", json!({"id": "ifc:a"})));
    is_the_record(&reply, "Interface", "ifc:a");
    says_all_it_was_given(&reply);
    assert_eq!(reply["loop_hint"], "loop: as the kind says");
}

/// A status moved is the record as it now stands, with the notes its kind gives.
#[test]
fn a_status_moved_answers_the_record_and_its_notes() {
    let open = holding(StandInReader::new());
    let moved = |tool: &str, args: Value| data(call(&open, tool, args));

    let args = json!({"requirement_id": "req:a", "status": "accepted"});
    for note in [None, Some("nobody's name is on it")] {
        answers(
            "set_requirement_status",
            requirement::StatusMoved {
                record: record("Requirement", "req:a"),
                carries_nobodys_name: note,
            },
        );
        let reply = moved("set_requirement_status", args.clone());
        is_the_record(&reply, "Requirement", "req:a");
        assert_eq!(
            reply.get("carries_nobodys_name"),
            note.map(|n| json!(n)).as_ref()
        );
    }

    let args = json!({"decision_id": "dec:a", "status": "accepted"});
    let mut settled = decision::StatusMoved {
        record: record("Decision", "dec:a"),
        carries_nobodys_name: Some("nobody's name is on it"),
        name_still_reads_open: Some(reads_open()),
        settled_question_prose: Some(settled_prose()),
    };
    answers("set_decision_status", settled.clone());
    let reply = moved("set_decision_status", args.clone());
    is_the_record(&reply, "Decision", "dec:a");
    assert_eq!(reply["carries_nobodys_name"], "nobody's name is on it");
    assert_eq!(reply["name_still_reads_open"]["note"], "name it again");
    assert_eq!(reply["settled_question_prose"]["note"], "it still asks");
    settled.carries_nobodys_name = None;
    settled.name_still_reads_open = None;
    settled.settled_question_prose = None;
    answers("set_decision_status", settled);
    let reply = moved("set_decision_status", args);
    assert!(beside_the_record(&reply).is_empty(), "{reply}");

    let args = json!({"capability_id": "cap:a", "status": "implemented"});
    for note in [None, Some(prose())] {
        let there = note.is_some();
        answers(
            "set_capability_status",
            capability::StatusMoved {
                record: record("Capability", "cap:a"),
                prose_currency: note,
            },
        );
        let reply = moved("set_capability_status", args.clone());
        is_the_record(&reply, "Capability", "cap:a");
        assert_eq!(
            reply["prose_currency"]["status_now"] == "implemented",
            there
        );
        assert_eq!(beside_the_record(&reply).len(), usize::from(there));
    }

    let args = json!({"verification_id": "ver:a", "status": "passing"});
    for (note, still) in [(None, None), (Some(prose()), Some("the roof".to_string()))] {
        let there = still.is_some();
        answers(
            "set_verification_status",
            verification::StatusMoved {
                record: record("Verification", "ver:a"),
                prose_currency: note,
                still_does_not_show: still,
            },
        );
        let reply = moved("set_verification_status", args.clone());
        is_the_record(&reply, "Verification", "ver:a");
        assert_eq!(reply.to_string().contains("the roof"), there, "{reply}");
        assert_eq!(beside_the_record(&reply).len(), 2 * usize::from(there));
    }
}

/// The writes that answer the record alone.
#[test]
fn a_record_written_is_the_reply() {
    let open = holding(StandInReader::new());
    for (tool, args) in [
        (
            "set_requirement_lineage",
            json!({"requirement_id": "a", "lineage": "derived"}),
        ),
        (
            "set_quality_target",
            json!({"decision_id": "a", "quality_target": "fast"}),
        ),
        ("set_interface_spec", json!({"interface_id": "a"})),
        (
            "set_closure_criterion",
            json!({"project_id": "a", "legs": [], "threshold": 1.0}),
        ),
    ] {
        answers(tool, record("Project", "a"));
        let reply = data(call(&open, tool, args));
        is_the_record(&reply, "Project", "a");
        assert!(beside_the_record(&reply).is_empty(), "{tool}: {reply}");
    }
}

/// What is accepted goes to the increment the call names, in the same batch; one the increment does not take leaves nothing.
#[test]
fn what_is_accepted_goes_to_the_increment_that_is_named() {
    let open = holding(StandInReader::new());
    let need = record("Requirement", "req:a");
    let choice = record("Decision", "dec:a");
    answers(
        "add_requirement",
        requirement::Added {
            record: need.clone(),
            drawn: Drawn::default(),
            replaced: vec![],
            judged_distinct: None,
            approver_not_drawn: None,
            source_note: None,
            search_first: None,
            revision: None,
            unset: vec![],
            rebuilt: vec![],
        },
    );
    answers(
        "set_requirement_status",
        requirement::StatusMoved {
            record: need,
            carries_nobodys_name: None,
        },
    );
    answers(
        "add_decision",
        decision::DecisionAdded {
            record: choice.clone(),
            drawn: Drawn::default(),
            replaced: vec![],
            judged_distinct: None,
            approver_not_drawn: None,
            search_first: None,
            revision: None,
            unset: vec![],
            rebuilt: vec![],
            landed: None,
            owner_can_settle: true,
            name_still_reads_open: None,
            absorbed_markup: None,
            worked_out: vec![],
        },
    );
    answers(
        "set_decision_status",
        decision::StatusMoved {
            record: choice,
            carries_nobodys_name: None,
            name_still_reads_open: None,
            settled_question_prose: None,
        },
    );
    for (tool, args, of) in [
        (
            "add_requirement",
            json!({"id": "req:a"}),
            "Requirement req:a",
        ),
        (
            "set_requirement_status",
            json!({"requirement_id": "req:a", "status": "accepted"}),
            "Requirement req:a",
        ),
        ("add_decision", json!({"id": "dec:a"}), "Decision dec:a"),
        (
            "set_decision_status",
            json!({"decision_id": "dec:a", "status": "accepted"}),
            "Decision dec:a",
        ),
    ] {
        let named = |epoch: &str| {
            let mut args = args.clone();
            args["scheduled_for"] = json!(epoch);
            args
        };
        asked();
        let _ = data(call(&open, tool, named(" epoch:next ")));
        let (record_type, id) = of.split_once(' ').unwrap();
        let scheduled = format!(
            "schedule_accepted item_type={record_type:?} item_id={id:?} epoch_id=\"epoch:next\""
        );
        assert_eq!(asked()[2..], [scheduled, "commit".to_string()], "{tool}");
        let _ = data(call(&open, tool, named("  ")));
        assert_eq!(asked().len(), 3, "{tool}: none is named");
        fails("schedule_accepted", "it is closed");
        let refused = call(&open, tool, named("epoch:next"));
        assert_eq!(refused, Answer::Refusal("it is closed".into()), "{tool}");
        assert_eq!(asked().last().unwrap(), "discard");
        no_longer_fails("schedule_accepted");
    }
}

/// An epoch, a release, a plan, and what closing or filling one came to.
#[test]
fn an_increment_is_answered_as_it_was_written() {
    let open = holding(StandInReader::new());
    for (tool, unset) in [
        ("add_epoch", vec![]),
        ("add_release", vec!["name".to_string()]),
    ] {
        answers(
            tool,
            kinds::epoch::Written {
                record: record("DesignEpoch", "epoch:a"),
                unset: unset.clone(),
            },
        );
        let reply = data(call(&open, tool, json!({"id": "epoch:a"})));
        is_the_record(&reply, "DesignEpoch", "epoch:a");
        assert_eq!(beside_the_record(&reply).len(), unset.len(), "{reply}");
    }
    answers(
        "plan_epoch",
        planning::plan::Planned {
            written: kinds::epoch::Written {
                record: record("DesignEpoch", "epoch:a"),
                unset: vec!["name".into()],
            },
            plan: planning::plan::IncrementPlan::default(),
        },
    );
    let reply = data(call(&open, "plan_epoch", json!({"id": "epoch:a"})));
    is_the_record(&reply, "DesignEpoch", "epoch:a");
    assert_eq!(beside_the_record(&reply), ["plan", "unset"]);
    let asks = asked();
    assert!(asks.last().unwrap() == "commit" && asks[asks.len() - 2].contains("steps=[]"));

    answers(
        "close_increment",
        planning::close::Closed {
            epoch_id: "epoch:a".into(),
            status: "deferred",
            change_event_id: "chg:closing".into(),
            snapshot_id: None,
            delivered: 2,
            withdrawn: 1,
            dropped: 0,
            leftovers: vec![],
        },
    );
    let args = json!({"epoch_id": "epoch:a", "how": "deferred", "reason": "Later."});
    let reply = data(call(&open, "close_increment", args));
    assert_eq!(
        (&reply["status"], &reply["delivered"]),
        (&json!("deferred"), &json!(2))
    );
    assert_eq!(reply["change_event_id"], "chg:closing");

    answers(
        "includes_all",
        kinds::epoch::includes_all::Manifest {
            release_id: "rel:a".into(),
            entries: vec![],
            added: 4,
            already_present: 1,
            excluded: 0,
            without_checksum: vec!["art:a".into()],
            withdrawn: vec![],
            applied: true,
            status_snapshot: kinds::epoch::includes_all::SnapshotReport {
                snapshot_id: "snap:rel".into(),
                outcome: kinds::epoch::includes_all::Outcome::Written,
                stored_as: None,
                base_release: None,
                entries: None,
                statuses: None,
                note: "kept whole".into(),
            },
        },
    );
    let args = json!({"release_id": "rel:a", "apply": true});
    let reply = data(call(&open, "release_includes_all", args));
    assert_eq!(
        (&reply["added"], &reply["applied"]),
        (&json!(4), &json!(true))
    );
    assert_eq!(reply["status_snapshot"]["snapshot_id"], "snap:rel");
}

fn checked(failures: Vec<Failure>) -> kinds::artifact::checksums::Checksums {
    kinds::artifact::checksums::Checksums::Checked {
        accepted: 2,
        failures,
        measured: vec![],
    }
}

fn one_failed() -> Vec<Failure> {
    vec![Failure {
        index: 1,
        id: "art:b".into(),
        error: "it is not registered".into(),
    }]
}

/// A file's record, what it implements, and its checksums accepted, looked at or refused; a checksum sent is said to be the
/// caller's word.
#[test]
fn a_file_is_answered_as_it_was_registered() {
    let open = holding(StandInReader::new().with_record("Capability", "cap:b", props! {}));
    let added = kinds::artifact::register::Added {
        record: record("Artifact", "art:a"),
        unset: vec!["name".into()],
        inputs: Some(vec![]),
    };
    answers("add_artifact", added.clone());
    let reply = data(call(&open, "add_artifact", json!({"id": "art:a"})));
    is_the_record(&reply, "Artifact", "art:a");
    assert_eq!(beside_the_record(&reply), ["inputs", "unset"]);
    answers(
        "add_artifact",
        kinds::artifact::register::Added {
            unset: vec![],
            inputs: None,
            ..added
        },
    );
    let reply = data(call(&open, "add_artifact", json!({"id": "art:a"})));
    assert!(beside_the_record(&reply).is_empty(), "{reply}");

    answers(
        "link_artifact",
        kinds::artifact::register::Linked {
            artifact_id: "art:a".into(),
            target_id: "cap:b".into(),
            fragment_id: "frag:a".into(),
            completeness: "full".into(),
            conformance: "conforms".into(),
            provenance: "authored".into(),
            measurement: json!({"basis": "asserted"}),
            replaced_checksum: None,
        },
    );
    let args = json!({"artifact_id": "art:a", "target_id": "cap:b"});
    let reply = data(call(&open, "link_artifact", args.clone()));
    assert_eq!(reply["fragment_id"], "frag:a");
    assert_eq!(reply["measurement"]["basis"], "asserted");
    assert_eq!(
        reply["loop_hint"],
        kinds::artifact::register::LINK_LOOP_HINT
    );

    answers("realizes", props! {"completeness" => "full"});
    let reply = data(call(&open, "realizes", args));
    assert_eq!(
        reply,
        json!({
            "edge_type": "REALIZES", "from_id": "art:a", "to_id": "cap:b", "graph_id": "0123456789abcdef",
            "properties": {"completeness": "full"},
        })
    );
    for tool in ["link_artifact", "realizes"] {
        let args = json!({"artifact_id": "art:a", "target_id": "cap:gone"});
        assert_eq!(
            call(&open, tool, args.clone()),
            Answer::Failure("nothing is cap:gone".into())
        );
        fails("resolve", "it is held twice");
        let refused = call(&open, tool, args);
        assert_eq!(refused, Answer::BadArguments("it is held twice".into()));
        no_longer_fails("resolve");
    }

    let args = json!({"accepts": []});
    answers(
        "set_artifact_checksums",
        kinds::artifact::checksums::Checksums::Applied {
            items: vec![kinds::artifact::checksums::Accepted {
                artifact: record("Artifact", "art:a"),
                change_event_id: "chg:a".into(),
            }],
            measured: vec!["art:a".into()],
        },
    );
    let reply = data(call(&open, "set_artifact_checksums", args.clone()));
    assert_eq!(
        (&reply["applied"], &reply["written"]),
        (&json!(true), &json!(1))
    );
    is_the_record(&reply["items"][0]["artifact"], "Artifact", "art:a");
    assert_eq!(reply["items"][0]["change_event_id"], "chg:a");
    assert_eq!(
        reply["measurements"],
        json!([{"artifact_id": "art:a", "measurement": {"basis": "asserted"}}])
    );
    for (failures, count, passes) in [(vec![], 2, true), (one_failed(), 3, false)] {
        answers("set_artifact_checksums", checked(failures));
        let reply = data(call(&open, "set_artifact_checksums", args.clone()));
        assert_eq!(reply["applied"], false);
        assert_eq!(
            (&reply["checked"], &reply["would_apply"]),
            (&json!(count), &json!(passes))
        );
        assert_eq!(reply["failures"].as_array().unwrap().is_empty(), passes);
    }
    let failures = one_failed();
    answers(
        "set_artifact_checksums",
        kinds::artifact::checksums::Checksums::Rejected { failures },
    );
    match call(&open, "set_artifact_checksums", args) {
        Answer::Refusal(words) => assert!(words.contains("[1] art:b: it is not registered")),
        other => panic!("{other:?}"),
    }
}

/// A change, with what it touched, answered and accepted; one whose checksums are refused is refused whole.
#[test]
fn a_change_is_answered_with_all_it_recorded() {
    let open = holding(StandInReader::new());
    let added = kinds::change_event::ChangeAdded {
        event: record("ChangeEvent", "chg:a"),
        unset: vec!["subject".into()],
        changed: vec![("req:a".into(), "modified".into())],
        answers: Some(vec![
            ("fact:a".into(), Some("it is mended".into())),
            ("fact:b".into(), None),
        ]),
        touched_files: 2,
        drawn: drawn(),
        absorbed_markup: Some(markup()),
        checksums: Some(checked(vec![])),
    };
    let args = json!({"id": "chg:a"});
    answers("add_change_event", added.clone());
    let reply = data(call(&open, "add_change_event", args.clone()));
    is_the_record(&reply["event"], "ChangeEvent", "chg:a");
    assert_eq!(reply["event"]["unset"], json!(["subject"]));
    assert_eq!(
        reply["changed"],
        json!([{"node_id": "req:a", "action": "modified"}])
    );
    assert_eq!(
        reply["answers"],
        json!([{"finding_id": "fact:a", "note": "it is mended"}, {"finding_id": "fact:b", "note": null}])
    );
    let next = reply["next_step"].as_str().unwrap();
    assert!(
        next.contains("touched 2 registered file(s)") && next.contains("\"chg:a\""),
        "{next}"
    );
    assert_eq!(reply["edges_drawn"], json!(["cap:b SATISFIES req:a"]));
    assert_eq!(
        reply["edges_already_present"],
        json!(["cmp:c REALIZES cap:b"])
    );
    assert_eq!(reply["absorbed_markup"]["field"], "summary");
    assert_eq!(reply["undated"], kinds::change_event::UNDATED);
    assert_eq!(reply["checksums"]["checked"], 2);

    let mut dated = record("ChangeEvent", "chg:a");
    dated
        .properties
        .extend(props! {"detected_at" => "2026-12-27"});
    let bare = kinds::change_event::ChangeAdded {
        event: dated,
        unset: vec![],
        answers: None,
        touched_files: 0,
        drawn: Drawn::default(),
        absorbed_markup: None,
        checksums: None,
        ..added.clone()
    };
    answers("add_change_event", bare);
    let reply = data(call(&open, "add_change_event", args.clone()));
    assert_eq!(beside_the_record(&reply), ["changed", "event"]);

    let failures = one_failed();
    let refused = kinds::change_event::ChangeAdded {
        checksums: Some(kinds::artifact::checksums::Checksums::Rejected { failures }),
        ..added
    };
    answers("add_change_event", refused);
    let refused = call(&open, "add_change_event", args);
    assert!(matches!(refused, Answer::Refusal(words) if words.contains("it is not registered")));
    assert_eq!(asked().last().unwrap(), "discard");

    let args = json!({
        "epoch_id": "epoch:a", "change_event_id": "chg:a", "name": "A", "target_id": "req:a",
        "change_type": "revision", "action": "modified",
    });
    for (prior, markup) in [
        (None, None),
        (Some(record("Snapshot", "snap:a")), Some(markup())),
    ] {
        let there = prior.is_some();
        answers(
            "snapshot_before_change",
            kinds::change_event::Recorded {
                prior_snapshot: prior,
                current: record("Requirement", "req:a"),
                absorbed_markup: markup,
            },
        );
        let reply = data(call(&open, "snapshot_before_change", args.clone()));
        is_the_record(&reply["current"], "Requirement", "req:a");
        assert_eq!(reply["prior_snapshot"]["node_id"] == "snap:a", there);
        assert_eq!(reply["prior_snapshot"].is_null(), !there);
        assert_eq!(reply.get("absorbed_markup").is_some(), there);
    }
}

/// A finding with what it is about and what caused it; a step of it that is no skill and no tool is refused before it is asked.
#[test]
fn a_finding_is_answered_with_its_subject_and_its_cause() {
    let open = holding(StandInReader::new());
    let args = json!({"id": "fact:a", "subject_id": "req:a"});
    for cause in [None, Some(("dec:a".to_string(), "Decision".to_string()))] {
        let of_cause = match &cause {
            None => Value::Null,
            Some(_) => json!({"node_id": "dec:a", "node_type": "Decision"}),
        };
        let cause_is_said = cause.is_none();
        answers(
            "record_finding",
            finding::Recorded {
                record: record("Fact", "fact:a"),
                subject: ("req:a".into(), "Requirement".into()),
                caused_by: cause,
                drawn: drawn(),
                unset: vec!["name".into()],
                cause_said: cause_is_said.then(|| "The cause was frost.".into()),
            },
        );
        let reply = data(call(&open, "record_finding", args.clone()));
        let asked = reply.get("cause_stated").map(|field| &field["findings"]);
        let row = json!([{"node_id": "fact:a", "stated": "The cause was frost."}]);
        assert_eq!(asked, cause_is_said.then_some(&row));
        is_the_record(&reply["finding"], "Fact", "fact:a");
        assert_eq!(reply["finding"]["unset"], json!(["name"]));
        assert_eq!(
            reply["subject"],
            json!({"node_id": "req:a", "node_type": "Requirement"})
        );
        assert_eq!(reply["caused_by"], of_cause);
        assert_eq!(reply["edges_drawn"], json!(["cap:b SATISFIES req:a"]));
    }
    asked();
    let args = json!({"id": "fact:a", "subject_id": "req:a", "steps": ["root-caus"]});
    match call(&open, "record_finding", args) {
        Answer::Refusal(words) => assert!(
            words.contains("Nearest served names: root-cause"),
            "{words}"
        ),
        other => panic!("{other:?}"),
    }
    assert_eq!(asked(), ["batch", "discard"]);
}

/// A step is answered as it was written, with how it reads; and a kind is told whether a record says both what is wanted and
/// what is built.
#[test]
fn a_step_is_answered_with_how_it_reads() {
    let says_both = props! {"name" => "It shall be so and it is.", "statement_kind" => "intent"};
    let holds = StandInReader::new()
        .with_record(
            "Inference",
            "inf:a",
            props! {"name" => "A step", "rule" => "modus_ponens"},
        )
        .with_record("Requirement", "req:said", says_both.clone())
        .with_record("Requirement", "req:c", props! {"name" => "C"})
        .with_link("CONCLUDES", "inf:a", "req:c", props! {});
    let open = holding(holds);
    answers(
        "add_inference",
        typed_links::step::StepWritten {
            record: record("Inference", "inf:a"),
            unset: vec!["warrant".into()],
            drawn: drawn(),
            revised: true,
        },
    );
    let reads = json!({"reading": "sound"});
    answers("reasoning_of_a_step", reads.clone());
    let args =
        json!({"id": "inf:a", "rule": "modus_ponens", "premises": [], "conclusion": "req:c"});
    let reply = data(call(&open, "add_inference", args));
    is_the_record(&reply, "Inference", "inf:a");
    assert_eq!(
        beside_the_record(&reply),
        [
            "edges_already_present",
            "edges_drawn",
            "inference_reading",
            "loop",
            "revised",
            "unset"
        ]
    );
    assert_eq!(reply["revised"], true);
    assert_eq!(reply["inference_reading"], reads);
}

/// A check with what it verifies, the test recorded with it, and what an earlier run did not show.
#[test]
fn a_check_is_answered_with_what_it_verifies() {
    let open = holding(StandInReader::new());
    let bare = verification::Added {
        record: record("Verification", "ver:a"),
        drawn: Drawn::default(),
        verifies: vec![],
        test: None,
        unset: vec![],
        still_does_not_show: None,
    };
    answers("add_verification", bare.clone());
    let reply = data(call(&open, "add_verification", json!({"id": "ver:a"})));
    is_the_record(&reply, "Verification", "ver:a");
    assert!(beside_the_record(&reply).is_empty(), "{reply}");
    answers(
        "add_verification",
        verification::Added {
            drawn: drawn(),
            verifies: vec!["cap:a".into()],
            unset: vec!["level".into()],
            still_does_not_show: Some("the roof".into()),
            ..bare
        },
    );
    let reply = data(call(&open, "add_verification", json!({"id": "ver:a"})));
    assert_eq!(reply["verifies"], json!(["cap:a"]));
    assert_eq!(reply["unset"], json!(["level"]));
    assert_eq!(reply["edges_drawn"], json!(["cap:b SATISFIES req:a"]));
    assert!(reply.to_string().contains("the roof"), "{reply}");
}

/// A design is started once; the steps that follow are given only then.
#[test]
fn a_design_started_already_is_told_so() {
    let open = holding(StandInReader::new());
    for already in [false, true] {
        answers(
            "genesis",
            project_start::Started {
                project_id: "prj:a".into(),
                already_initialized: already,
                project_mode: "greenfield".into(),
            },
        );
        let args = json!({"project_id": "prj:a", "name": "A"});
        let reply = data(call(&open, "genesis", args));
        assert_eq!(reply["epoch_id"], project_start::GENESIS_EPOCH_ID);
        assert_eq!(reply["already_initialized"], already);
        assert_eq!(reply["created"], !already);
        assert_eq!(reply["project_mode"], "greenfield");
        let steps = reply["next_steps"].as_array().unwrap().len();
        assert_eq!(steps == 1, already, "{reply}");
    }
}

fn unknown_agent() -> WhoActed {
    WhoActed::from([("answered_via", "unknown")])
}

/// A question put, and an answer to one: whose it is, what it was drawn from, and that no agent was named where none was.
#[test]
fn a_question_and_its_answer_say_who_and_from_what() {
    let mut put = record("Question", "ques:a");
    put.properties = props! {"status" => "open", "batch" => "roof"};
    let open =
        holding(StandInReader::new().with_record("Question", "ques:a", props! {"name" => "Q"}));
    let args = json!({"question": "Which", "asked_of": "who:a", "about": ["req:a"]});
    answers(
        "ask_question",
        question::Asked {
            id: "ques:a".into(),
            record: put,
        },
    );
    let reply = data(call(&open, "ask_question", args.clone()));
    assert_eq!(asked()[2..], ["on_record ques:a", "commit"]);
    let mut told = reply.clone();
    let sentence = told.as_object_mut().unwrap().remove("loop").unwrap();
    assert!(
        sentence
            .as_str()
            .unwrap()
            .contains("open_questions lists it")
    );
    assert_eq!(
        told,
        json!({
            "question_id": "ques:a", "asked_of": "who:a", "about": ["req:a"], "origin": "asker", "status": "open",
            "batch": "roof",
        })
    );
    answers("on_record", Some(unknown_agent()));
    let reply = data(call(&open, "ask_question", args.clone()));
    assert_eq!(reply["who_acted"], json!({"answered_via": "unknown"}));
    fails("on_record", "the disk is gone");
    assert!(matches!(
        call(&open, "ask_question", args),
        Answer::Failure(_)
    ));
    no_longer_fails("on_record");
    asked();

    let answered = |question_id: &str, also: Vec<String>| question::Answered {
        named: "gap:a".into(),
        question_id: question_id.into(),
        also,
    };
    answers("answer_question", answered("ques:a", vec!["dec:b".into()]));
    let args =
        json!({"gap_id": "gap:a", "answer": "So.", "answered_by": "who:a", "record": "dec:a"});
    let reply = data(call(&open, "answer_question", args));
    assert_eq!(
        reply,
        json!({
            "answered": true, "question": "gap:a", "answers_also_drawn_from": ["dec:b"], "answered_by": "who:a",
            "answers_drawn_from": "dec:a", "who_acted": {"answered_via": "unknown"},
        })
    );
    answers("answer_question", answered("ques:not-stored", vec![]));
    let reply = data(call(
        &open,
        "answer_question",
        json!({"gap_id": "gap:a", "answer": "So."}),
    ));
    assert_eq!(
        beside_the_record(&reply),
        ["answered", "answered_by_note", "question", "record_note"]
    );
    asked();
    let nameless = call(&open, "answer_question", json!({"answer": "So."}));
    assert!(
        matches!(nameless, Answer::Refusal(words) if words.contains("`gap_id` or `question_id`"))
    );
    assert_eq!(asked(), ["batch", "discard"], "a kind is not asked");
}

/// A claim is answered with whether its session still runs, as the session's own facts have it.
#[test]
fn a_claim_is_answered_with_whether_its_session_runs() {
    let open = holding(StandInReader::new());
    let held = claims::Claim {
        contributor_id: "who:a".into(),
        seed_id: "cap:b".into(),
        depth: 3,
        claimed_at: None,
        note: None,
        seat: "seat:a".into(),
        liveness: claims::Liveness::Live,
    };
    answers("claim_region", held);
    let args =
        json!({"contributor_id": "who:a", "seed_id": "cap:b", "depth": 3, "seat": "another:1:x"});
    let reply = data(call(&open, "claim_region", args));
    assert_eq!(
        reply["liveness"], "unknown",
        "the seat is of another machine"
    );
    assert_eq!(reply["depth"], 3);
    assert!(asked()[1].contains("depth: 3"));
    for seat in [json!("  "), Value::Null] {
        let args = json!({"contributor_id": "who:a", "seed_id": "cap:b", "seat": seat});
        assert!(matches!(
            call(&open, "claim_region", args),
            Answer::BadArguments(_)
        ));
        assert_eq!(asked(), ["batch", "discard"], "a kind is not asked");
    }
    for released in [true, false] {
        answers("release_claim", released);
        let args = json!({"contributor_id": "who:a", "seed_id": "cap:b"});
        let reply = data(call(&open, "release_claim", args));
        assert_eq!(reply, json!({"released": released}));
    }
}

/// A link drawn is answered as it stands, with who acted beside an author's.
#[test]
fn a_link_is_answered_as_it_was_drawn() {
    let open = holding(StandInReader::new());
    let shaped = |link_type: &str, to: &str| {
        json!({
            "edge_type": link_type, "from_id": "cap:b", "to_id": to, "graph_id": "0123456789abcdef",
            "properties": {"note": "as drawn"},
        })
    };
    let args = json!({"from_id": "cap:b", "contributor_id": "who:a"});
    answers("authored_by", link("AUTHORED_BY", "cap:b", "who:a"));
    let reply = data(call(&open, "authored_by", args.clone()));
    assert_eq!(reply, shaped("AUTHORED_BY", "who:a"));
    assert!(asked().contains(&"on_link AUTHORED_BY cap:b who:a".to_string()));
    answers("on_link", Some(unknown_agent()));
    let reply = data(call(&open, "authored_by", args.clone()));
    assert_eq!(reply["who_acted"], json!({"answered_via": "unknown"}));
    fails("on_link", "the disk is gone");
    assert!(matches!(
        call(&open, "authored_by", args),
        Answer::Failure(_)
    ));

    let args = json!({"from_id": "cap:b", "to_id": "dec:a"});
    let governed = |settled| typed_links::govern::Governed {
        link: link("GOVERNED_BY", "cap:b", "dec:a"),
        parks: None,
        settled_question_prose: settled,
    };
    answers("governed_by", governed(None));
    let reply = data(call(&open, "governed_by", args.clone()));
    assert_eq!(reply, shaped("GOVERNED_BY", "dec:a"));
    answers("governed_by", governed(Some(settled_prose())));
    let reply = data(call(&open, "governed_by", args.clone()));
    assert_eq!(reply["settled_question_prose"]["decision_id"], "dec:a");
    // A pair the schema does not take is refused with the types each end may have.
    fails(
        "governed_by",
        "Invalid edge: Actor cannot connect GOVERNED_BY to Actor",
    );
    match call(&open, "governed_by", args) {
        Answer::Refusal(words) => assert!(words.len() > 60, "{words}"),
        other => panic!("{other:?}"),
    }

    answers(
        "review_relations",
        typed_links::review::Reviewed {
            node_type: "Capability".into(),
            node_id: "cap:b".into(),
            drawn: vec!["cap:b DEPENDS_ON cap:c".into()],
            already_present: vec![],
            note: None,
            state: "reviewed",
        },
    );
    let reply = data(call(&open, "review_relations", json!({"node_id": "cap:b"})));
    assert_eq!(reply["state"], "reviewed");
    assert_eq!(reply["drawn"], json!(["cap:b DEPENDS_ON cap:c"]));
}

fn a_batch(
    failures: Vec<typed_links::draw::Failure>,
    applied: bool,
    check_only: bool,
) -> typed_links::draw::Drawn {
    use typed_links::draw::Drew;
    use typed_links::link_tools::Linked;
    let governed = typed_links::govern::Governed {
        link: link("GOVERNED_BY", "cap:b", "dec:a"),
        parks: None,
        settled_question_prose: None,
    };
    let of = |tool: &str, drew| (0, tool.to_string(), drew);
    let mut written = vec![
        of("governed_by", Drew::Governed(governed)),
        of(
            "satisfies",
            Drew::Linked(Linked::Link(link("SATISFIES", "cap:b", "req:a"))),
        ),
        of(
            "decomposes",
            Drew::Linked(Linked::Step {
                link: link("DECOMPOSES", "req:a", "req:b"),
                edges: drawn(),
            }),
        ),
        of(
            "precedes",
            Drew::Linked(Linked::Precedes {
                earlier: "epoch:a".into(),
                later: "epoch:b".into(),
            }),
        ),
        of(
            "schedule_for",
            Drew::Linked(Linked::Scheduled {
                item: "cap:b".into(),
                target: "epoch:a".into(),
                modality: "planned".into(),
            }),
        ),
    ];
    for (at, item) in written.iter_mut().enumerate() {
        item.0 = at;
    }
    typed_links::draw::Drawn {
        written,
        failures,
        applied,
        check_only,
    }
}

/// `draw_edges` answers every item by its index, with a link that says nothing of how much it covers asked about; a look says
/// what it would draw; and a batch with a failure in it says that nothing was written.
#[test]
fn a_batch_of_links_is_answered_item_by_item() {
    let open = holding(StandInReader::new().with_record("Requirement", "req:a", props! {}));
    let args = json!({"edges": []});
    answers("draw_edges", a_batch(vec![], true, false));
    let reply = data(call(&open, "draw_edges", args.clone()));
    assert_eq!(reply["applied"], true);
    let sentences = [
        "cap:b GOVERNED_BY dec:a",
        "cap:b SATISFIES req:a",
        "req:a DECOMPOSES req:b",
    ];
    let said = reply["drawn"].as_array().unwrap();
    assert_eq!(
        said.len(),
        4,
        "the links a step drew are among them: {reply}"
    );
    for sentence in sentences {
        assert!(said.contains(&json!(sentence)), "{sentence} in {said:?}");
    }
    let written = reply["written"].as_array().unwrap();
    assert_eq!(written.len(), 5);
    assert_eq!(
        written[3]["reply"],
        json!({"earlier": "epoch:a", "later": "epoch:b"})
    );
    assert_eq!(
        written[4],
        json!({
            "index": 4, "tool": "schedule_for",
            "reply": {"scheduled": "cap:b", "for": "epoch:a", "modality": "planned"},
        })
    );
    let not_said = reply["coverage_not_said"].to_string();
    assert!(not_said.contains("cap:b SATISFIES req:a"), "{reply}");
    let asks = asked();
    assert!(
        asks.contains(&"on_link SATISFIES cap:b req:a".to_string()),
        "{asks:?}"
    );

    answers("draw_edges", a_batch(vec![], false, true));
    let reply = data(call(&open, "draw_edges", args.clone()));
    assert_eq!(
        (&reply["applied"], &reply["would_apply"]),
        (&json!(false), &json!(true))
    );
    assert_eq!(reply["would_draw"].as_array().unwrap().len(), 4);
    assert!(
        reply.get("coverage_not_said").is_none(),
        "nothing was drawn: {reply}"
    );

    let failure = typed_links::draw::Failure {
        index: 1,
        tool: "satisfies".into(),
        error: "it is not there".into(),
    };
    for look in [false, true] {
        answers("draw_edges", a_batch(vec![failure.clone()], false, look));
        let reply = data(call(&open, "draw_edges", args.clone()));
        assert_eq!(
            reply["failures"],
            json!([{"index": 1, "tool": "satisfies", "error": "it is not there"}])
        );
        assert_eq!(reply["applied"], false);
        assert_eq!(
            reply.get("would_apply"),
            look.then_some(json!(false)).as_ref()
        );
    }
}

/// `create_node` asks whether the approver is there before it writes, signs what settles intent, and keeps what it replaces.
#[test]
fn a_record_written_whole_is_signed_and_what_it_replaced_is_kept() {
    let holds =
        StandInReader::new().with_record("Requirement", "req:a", props! {"name" => "Before"});
    let open = holding(holds);
    answers("revision_of", revision());
    let args = json!({
        "node_type": "Requirement", "id": "req:a", "approver": "who:a", "acted_at": "2026-12-27",
        "props": {"name": "After", "statement": "S", "status": "accepted"},
    });
    let reply = data(call(&open, "create_node", args.clone()));
    let asks = asked();
    let order: Vec<&str> = asks.iter().map(|a| a.split(' ').next().unwrap()).collect();
    assert_eq!(
        order,
        [
            "batch",
            "approver_must_exist",
            "revise_or_create",
            "sign_as_approver",
            "preserve_prior",
            "revision_of",
            "on_record",
            "commit"
        ]
    );
    assert_eq!(asks[1], "approver_must_exist Some(\"who:a\") create_node");
    assert_eq!(
        asks[3],
        "sign_as_approver Requirement req:a Some(\"who:a\") Some(\"2026-12-27\")"
    );
    assert!(asks[4].contains("After"), "{asks:?}");
    assert!(asks[5].contains("After"), "{asks:?}");
    assert_eq!(reply["properties"]["name"], "After");
    assert_eq!(reply["revision"]["prior_state_preserved_in"], "snap:a");

    let mut unsigned = args.clone();
    unsigned.as_object_mut().unwrap().remove("approver");
    unsigned["id"] = json!("req:new");
    let refused = call(&open, "create_node", unsigned.clone());
    assert!(
        matches!(&refused, Answer::Refusal(words) if words.contains("settle")),
        "{refused:?}"
    );
    unsigned["props"] = json!({"name": "New", "statement": "S"});
    asked();
    let reply = data(call(&open, "create_node", unsigned));
    assert!(reply.get("revision").is_none(), "it is new: {reply}");
    assert!(
        !asked().iter().any(|a| a.starts_with("sign_as_approver")),
        "it settles nothing"
    );

    let many = json!({"nodes": [
        {"node_type": "Requirement", "id": "req:b", "approver": "who:a", "props": {"name": "B", "statement": "S", "status": "accepted"}},
        {"node_type": "Capability", "id": "cap:c", "props": {"name": "C", "description": "D"}},
    ]});
    let reply = data(call(&open, "create_nodes", many.clone()));
    assert_eq!(reply["written"], 2);
    let asks = asked();
    let signed = asks.iter().filter(|a| a.starts_with("sign_as_approver"));
    assert_eq!(signed.count(), 1, "{asks:?}");

    for (ask, tools) in [
        (
            "approver_must_exist",
            vec![
                ("create_node", args.clone()),
                ("create_nodes", many.clone()),
            ],
        ),
        (
            "sign_as_approver",
            vec![("create_node", args), ("create_nodes", many)],
        ),
    ] {
        for (tool, args) in tools {
            answers(ask, "nobody is called so");
            match call(&open, tool, args.clone()) {
                Answer::Refusal(words) => assert!(words.contains("nobody is called so"), "{tool}"),
                other => panic!("{tool}: {other:?}"),
            }
            assert_eq!(asked().last().unwrap(), "discard");
            no_answer(ask);
        }
    }
}

/// What a recorded change says of the steps it names, and of the ones it does not: every missing thing in words that name
/// the record.
#[test]
fn a_change_says_what_each_step_it_names_is_missing() {
    use planning::step::{Missing, Step};
    let step = |id: &str, missing: Vec<Missing>| Step {
        item_id: id.into(),
        name: Some("A step".into()),
        name_cut: false,
        epoch_id: "epoch:a".into(),
        missing,
    };
    let id = || "x:lacks".to_string();
    let every = vec![
        Missing::Built(id()),
        Missing::Checked(id()),
        Missing::Satisfied(id()),
        Missing::Answered(id()),
        Missing::Passing(id(), "failing".into()),
        Missing::Settled(id(), "proposed".into()),
        Missing::Became(id()),
    ];
    let open = holding(StandInReader::new());
    let added = kinds::change_event::ChangeAdded {
        event: record("ChangeEvent", "chg:a"),
        unset: vec![],
        changed: vec![],
        answers: None,
        touched_files: 0,
        drawn: Default::default(),
        absorbed_markup: None,
        checksums: None,
    };
    answers("add_change_event", added);
    answers(
        "steps_read",
        vec![step("cap:done", vec![]), step("cap:not", every.clone())],
    );
    answers(
        "steps_not_named",
        (0..12)
            .map(|n| step(&format!("cap:{n:02}"), vec![Missing::Checked(id())]))
            .collect::<Vec<_>>(),
    );
    let args =
        json!({"id": "chg:a", "finishes": [{"item_id": "cap:done"}, {"item_id": "cap:not"}]});
    let reply = data(call(&open, "add_change_event", args));
    assert_eq!(reply["finishes"][0]["reads_done"], true, "{reply}");
    assert!(reply["finishes"][0].get("missing").is_none());
    assert_eq!(reply["finishes"][1]["reads_done"], false);
    let missing = reply["finishes"][1]["missing"].as_array().unwrap();
    assert_eq!(missing.len(), every.len());
    assert!(
        missing
            .iter()
            .all(|m| m.as_str().unwrap().contains("x:lacks")),
        "{missing:?}"
    );
    let not_named = &reply["steps_not_named"];
    assert_eq!(not_named["count"], 12);
    assert_eq!(not_named["items"].as_array().unwrap().len(), 10);
    assert!(not_named["ask"].is_string());

    // Neither field is there when there is nothing to say.
    answers("steps_not_named", Vec::<Step>::new());
    let reply = data(call(&open, "add_change_event", json!({"id": "chg:a"})));
    assert!(
        reply.get("finishes").is_none() && reply.get("steps_not_named").is_none(),
        "{reply}"
    );
}
