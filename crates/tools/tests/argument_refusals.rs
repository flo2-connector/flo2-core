//! The argument check refuses in reflow2 0.105.0's words (detailed design 11, `arguments.rs`).
//!
//! Each expected text below is reflow2 0.105.0's reply to the same call, captured over stdio on
//! 2026-12-05. Two differences are allowed: the program's version in the advice to reconnect, and, in the list of
//! the arguments a tool takes, what flo2-core adds: the argument every tool that writes takes, and an argument
//! added to the tool itself, as `scheduled_for` is to `add_requirement` (interface 10, section 11).

use serde_json::{Value, json};
use tools::arguments::{Transport, check, refusal};
use tools::list::captured_entry;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

fn refused(tool: &str, args: Value) -> String {
    let entry = captured_entry(tool).unwrap();
    let violations = check(&entry.input_schema, args.as_object().unwrap());
    refusal(tool, &violations, Transport::Session)
}

#[test]
fn an_unknown_argument_is_refused_with_every_name_the_tool_takes() {
    let expected = "`add_requirement` was refused before it ran: its arguments do not fit its published input schema, so nothing was read or written. 1 problem \u{2014} every one is listed, so the call can be fixed in one round trip:\n  \u{b7} `colour` is not a parameter of this tool; it takes `acted_at`, `approver`, `claimed_by`, `concern`, `confidence`, `distinct_from`, `echo`, `fails_at`, `fails_at_step`, `fails_because`, `fixes`, `id`, `information_credibility`, `kind`, `name`, `priority`, `provenance`, `replaces`, `reported_at`, `route_rests_on`, `route_to`, `same_formula_as`, `silent_on`, `source`, `source_reliability`, `statement`, `statement_kind`, `status`, `taken_as_given`, `variables`, `would_hold_if`.\nIf nothing listed is what you meant, your client's tool list may predate this server (0.105.0). Reconnect (a new session) to refresh the schema.\n"
        .replace("(0.105.0)", &format!("({})", env!("CARGO_PKG_VERSION")));
    let expected = replay::said_as_here(&expected);
    assert!(expected.contains("`variables`, `working_on`, `would_hold_if`."));
    assert!(expected.contains("`approver`, `as_read`, `claimed_by`"));
    assert!(expected.contains("`same_formula_as`, `scheduled_for`, `silent_on`"));
    let got = refused(
        "add_requirement",
        json!({"id": "req:x", "name": "X", "statement": "Y", "colour": "blue"}),
    );
    assert_eq!(got, expected);
}

#[test]
fn a_missing_required_argument_is_refused_with_its_description() {
    let expected = "`add_requirement` was refused before it ran: its arguments do not fit its published input schema, so nothing was read or written. 1 problem \u{2014} every one is listed, so the call can be fixed in one round trip:\n  \u{b7} `id` is required and was not given: a string. \u{2014} `req:<slug>` by convention. An EXISTING id REVISES it: passed fields overwrite, omitted fields keep their stored value.\n";
    assert_eq!(
        refused("add_requirement", json!({"name": "no id"})),
        expected
    );
}

#[test]
fn an_alias_fits_and_two_spellings_of_one_field_do_not() {
    let entry = captured_entry("get_node").unwrap();
    assert!(
        check(
            &entry.input_schema,
            json!({"node_id": "req:a"}).as_object().unwrap()
        )
        .is_empty()
    );
    let both = check(
        &entry.input_schema,
        json!({"id": "req:a", "node_id": "req:a"})
            .as_object()
            .unwrap(),
    );
    assert_eq!(both.len(), 1, "{both:?}");
}
