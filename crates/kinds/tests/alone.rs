//! `kinds` with nothing real below it: every group of checks of `common/mod.rs` on the stand-ins of `graph`, `views` and
//! `search`, and what only a stand-in can be asked for, a design whose reads fail and an index that does.

mod common;

use std::time::Duration;

use common::{DESIGN_ID, StandIns, World, owner, put, refusal};
use graph::stand_in::{StandInDesign, StandInReader};
use graph::{ReadKind, Reader, Writer, props};
use kinds::Refused;
use kinds::requirement::AddRequirement;

macro_rules! on_the_stand_ins {
    ($($check:ident),* $(,)?) => {$(
        #[test]
        fn $check() {
            common::$check(&StandIns::new());
        }
    )*};
}

on_the_stand_ins!(
    each_link_tool_draws_the_link_it_names,
    a_link_by_its_tools_name_an_authors_a_rulings_and_a_review,
    what_is_sent_to_another_design_and_received_from_it_is_listed,
    the_owners_word_is_a_contributors_and_signed_as_one,
    who_acted_is_said_where_a_link_or_an_answer_leaves_it_out,
    a_pin_of_another_design_is_declared_revised_and_read_back,
    a_text_that_reads_like_one_held_is_found_and_a_judgement_on_it_kept,
    what_a_write_or_an_import_replaces_is_kept_and_a_change_is_recorded,
    a_components_build_and_a_withdrawn_record_are_read_from_the_kept_results,
    a_plan_is_read_as_it_stands_and_a_delete_that_would_lose_it_is_refused,
    a_question_for_a_finding_is_put_once_and_the_notes_of_a_reply_are_read,
    a_failed_route_names_what_it_was_a_route_to,
);

fn new_requirement() -> AddRequirement {
    let statement =
        "It starts within one second of the moment the person asks for it on any machine.";
    AddRequirement {
        id: "req:new".to_string(),
        name: Some("Starts fast".to_string()),
        statement: Some(statement.to_string()),
        ..AddRequirement::default()
    }
}

/// A search that fails refuses nothing: the write stands and the reply says the check could not run.
#[test]
fn an_index_that_fails_leaves_the_write_standing_and_says_the_check_could_not_run() {
    let world = StandIns::new();
    let failing = world.search.clone().failing("the index is gone");
    world.write(owner(), &mut |w, _| {
        let added = kinds::requirement::add(w, &failing, new_requirement(), &[]).unwrap();
        let said = added.search_first.expect("the check says something");
        assert!(said.unavailable.unwrap().contains("the index is gone"));
        assert!(w.record("Requirement", "req:new").unwrap().is_some());
    });
}

/// A record the index still names and the batch no longer holds is left out of what the check finds.
#[test]
fn a_record_the_index_names_and_the_design_no_longer_holds_is_not_a_near_match() {
    let world = StandIns::new();
    let stale = world
        .search
        .clone()
        .with_alike("Requirement", "req:gone", 99.0);
    world.write(owner(), &mut |w, _| {
        let added = kinds::requirement::add(w, &stale, new_requirement(), &[]).unwrap();
        assert!(
            added
                .search_first
                .is_none_or(|said| said.near_matches.is_empty())
        );
    });
}

/// A read that fails is a failure and never a refusal, and the write it belongs to leaves nothing.
#[test]
fn a_read_that_fails_is_told_from_a_refusal_and_nothing_is_written() {
    let world = StandIns::new();
    world.write(owner(), &mut |w, _| {
        put(w, "Capability", "cap:a", props! {});
        put(w, "Requirement", "req:a", props! {});
    });
    let link = || {
        let given = serde_json::json!({"from_id": "cap:a", "to_id": "req:a"});
        serde_json::from_value(given).unwrap()
    };
    world
        .design
        .fail(ReadKind::Link, Some("SATISFIES"), "the disk is gone");
    world.write(owner(), &mut |w, _| {
        let failed = kinds::typed_links::link_tools::satisfies(w, link());
        assert_eq!(
            failed,
            Err(Refused::Failure("the disk is gone".to_string()))
        );
        assert_eq!(w.records_named(), []);
    });
    world.design.mend();
    world.write(owner(), &mut |w, _| {
        let missing = serde_json::json!({"from_id": "cap:none", "to_id": "req:a"});
        let missing = serde_json::from_value(missing).unwrap();
        refusal(kinds::typed_links::link_tools::satisfies(w, missing));
        kinds::typed_links::link_tools::satisfies(w, link()).unwrap();
    });
    assert!(
        world
            .design
            .view()
            .link("SATISFIES", "cap:a", "req:a")
            .unwrap()
            .is_some()
    );
}

/// The typed links' rules come with registering that unit alone, and a design nothing was registered with has none.
#[test]
fn the_typed_links_rules_run_on_a_design_they_were_registered_with_and_on_no_other() {
    let unscheduled = |registered: bool| {
        let nothing = StandInReader::new().with_settings(graph::settings(schema::the_schema()));
        let design = StandInDesign::new(DESIGN_ID, nothing);
        if registered {
            kinds::typed_links::register(&design).unwrap();
        }
        let mut batch = design.batch(Duration::from_secs(5), owner()).unwrap();
        let w: &mut dyn Writer = &mut batch;
        put(w, "Capability", "cap:a", props! {});
        put(w, "DesignEpoch", "epoch:a", props! {"status" => "planned"});
        let (from, to) = (("Capability", "cap:a"), ("DesignEpoch", "epoch:a"));
        w.put_link("SCHEDULED_FOR", from.0, from.1, to.0, to.1, props! {})
            .unwrap();
        w.delete_link("SCHEDULED_FOR", "cap:a", "epoch:a")
    };
    assert!(unscheduled(true).is_err(), "the plan would be lost");
    assert_eq!(unscheduled(false), Ok(true));
}

/// A finding that says what a cause is is known by its words, before it is written and whichever tool writes it.
#[test]
fn a_finding_that_states_a_cause_is_known_by_its_words() {
    let said = |statement: &str| {
        let after = props! {"statement" => statement, "fact_type" => "finding"};
        kinds::root_cause::cause_said("TemporalFact", None, &after)
    };
    let stated = said("The deck sags. The cause is a missing brace.");
    assert_eq!(stated.as_deref(), Some("The cause is a missing brace."));
    assert_eq!(said("The deck sags, and the cause is not known."), None);
}
