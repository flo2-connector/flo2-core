//! The facts said with a call, as `host` makes them and the steps and the handlers are handed them.

use std::sync::Arc;

use callpath::session::{CallFacts, Increments, Stop};
use graph::Reader;
use hub::finder::Finder;
use serde_json::json;

use crate::stand_ins::{Finds, Log, Open, Stands, call, data, own_machine, taken};

#[test]
fn a_seat_is_kept_when_it_is_at_most_128_printing_characters() {
    let seat = |sent: Option<&str>| CallFacts::<Open>::nobody_named().with_seat(sent).seat;
    assert_eq!(seat(Some("agent-1")).as_deref(), Some("agent-1"));
    let long = "a".repeat(129);
    for not_kept in [None, Some(""), Some("a\nb"), Some(long.as_str())] {
        assert_eq!(seat(not_kept), None);
    }
}

#[test]
fn a_copy_of_a_calls_facts_is_the_same_call() {
    let facts = CallFacts::<Open>::nobody_named().with_increments(Increments::default());
    let copy = facts.clone();
    assert!(!copy.stop.is_raised());
    facts.stop.raise();
    assert!(copy.stop.is_raised() && copy.stop.signal().is_raised());
    assert!(!Stop::default().is_raised());
    assert!(Arc::ptr_eq(&facts.finder, &copy.finder));
    assert!(facts.finder.members().is_none() && !facts.finder.is_here("mill"));
}

/// The tools of `hub` are handed the call's finder, which gives a read view and no design, and stops with the call.
#[test]
fn a_tool_of_the_hub_is_handed_the_others_to_read_and_the_other_tools_are_not() {
    let log = Log::default();
    let dam = Open::holding("dam", &["req:x", "req:y", "req:z"], &log);
    let facts = Finds::hub([dam], &log).facts();
    let others = facts.others();
    assert_eq!(others.members().unwrap().readable, ["dam"]);
    assert_eq!(
        (others.may_read("dam"), others.may_read("sea")),
        (Some(true), Some(false))
    );
    assert!(others.is_here("H") && others.exports().is_none());
    let held = others.find("dam", None).unwrap();
    let count = || {
        held.design()
            .records_of_type("Requirement")
            .unwrap()
            .filter(Result::is_ok)
            .count()
    };
    assert_eq!(count(), 3);
    facts.stop.raise();
    assert_eq!(count(), 0, "a stopped call reads no more there");
    drop(held);
    assert!(others.find("sea", None).is_err());
    taken(&log);

    let program = Stands::new(&log).program();
    let hub = Open::holding("H", &[], &log);
    for (name, facts) in [("compare", 0), ("keep_count", 1)].map(|(name, writes)| {
        let dam = Open::holding("dam", &["req:x", "req:y", "req:z"], &log);
        ((name, writes), Finds::hub([dam], &log).facts())
    }) {
        let (name, writes) = name;
        let sent = json!({"other": "dam", "member": "H"});
        let (answer, trace) = call(&program, &hub, (name, sent), &own_machine(), &facts);
        assert_eq!(data(answer)["there"], 3);
        assert_eq!(trace.commits, writes);
    }
    assert_eq!(hub.says("req:count").as_deref(), Some("3"));
}
