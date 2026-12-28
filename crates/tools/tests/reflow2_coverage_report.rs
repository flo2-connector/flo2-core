//! `coverage_report`, beside reflow2 0.105.0's, on the same designs (build 5 step 14), and the joined checks of
//! interface 17, section 11 that are about a list of paths.
//!
//! `captured/coverage_report.json` holds two designs reflow2 made in memory on 2026-12-15, each exported before
//! any call, and its reply or refusal to every call made on it, in order:
//!
//! - a design with no registered file: nothing sent, an empty sweep (bare, and dated with exclusions), an argument
//!   and six shapes of a path or an exclusion the tool does not take; then a sweep nothing claims, with paths
//!   written three ways, twice, empty and with no mass; the same sweep with exclusions and a date; every path
//!   excluded; masses that tie; and more than three paths in one region;
//! - registered files that claim paths every way (a file, the same file written with a leading `./`, a folder
//!   claimed as a whole, a folder standing in for files not yet registered, a file inside a claimed folder, two
//!   records at one location, a name that begins another, a record with no location and one with an empty one):
//!   the sweep; the sweep with exclusions and a date; the sweep in another order; a narrow sweep; an empty one;
//!   only what is claimed; an exclusion that hides a claimed folder; then a read back.
//!
//! Here each export is imported and each call made in the same order. Every reply and every refusal must be
//! reflow2's, field for field. No difference from reflow2 shows in a reply.

use serde_json::{Value, json};
use tools::list::Access;
use tools::served::Handler;
use tools::served_tool;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{
    args_of, call, captured, design_named, difference, hints_as_given_here, imported, masked,
    said_as_here, with_the_hints, without_what_is_beside,
};

const CAPTURED: &str = include_str!("captured/coverage_report.json");
const TOOL: &str = "coverage_report";
const NONE_REGISTERED: &str = "no registered file";
const EVERY_WAY: &str = "registered files that claim paths every way";

#[test]
fn coverage_report_answers_as_reflow2_does() {
    let captured = captured(CAPTURED);
    let (mut compared, mut refusals, mut read_back) = (0, 0, 0);
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let called = call(&open, tool, &c["args"]);
            assert!(!called.committed, "{at}: nothing is written");
            if let Some(Value::String(words)) = c.get("refused") {
                assert_eq!(called.answer, Err(said_as_here(words)), "{at}");
                assert_eq!(called.reads, 0, "{at}: refused before the design is read");
                refusals += 1;
                continue;
            }
            let ours = masked(with_the_hints(
                tool,
                &c["args"],
                called
                    .answer
                    .unwrap_or_else(|w| panic!("{at} refused: {w}")),
            ));
            let ours = without_what_is_beside(tool, ours);
            let mut theirs = masked(c["reply"].clone());
            hints_as_given_here(&mut theirs);
            assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
            if tool == TOOL {
                assert_eq!(called.reads, 1, "{at}: every registered file, read once");
                compared += 1;
            } else {
                read_back += 1;
            }
        }
    }
    assert_eq!((compared, refusals, read_back), (14, 8, 1));
}

#[test]
fn the_same_sweep_in_another_order_names_the_same_regions_in_the_same_order() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, EVERY_WAY);
    let one = call(&open, TOOL, &args_of(&captured, EVERY_WAY, "the sweep"))
        .answer
        .unwrap();
    let other = call(
        &open,
        TOOL,
        &args_of(&captured, EVERY_WAY, "the sweep in another order"),
    )
    .answer
    .unwrap();
    let regions = |reply: &Value| -> Vec<(String, u64, u64)> {
        reply["unclaimed_regions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["path"].as_str().unwrap().to_string(),
                    r["paths"].as_u64().unwrap(),
                    r["mass"].as_u64().unwrap(),
                )
            })
            .collect()
    };
    assert_eq!(regions(&one), regions(&other));
    assert!(!regions(&one).is_empty());
    for field in [
        "observed",
        "claimed",
        "unclaimed",
        "claimed_mass",
        "unclaimed_mass",
        "unobserved_locations",
        "pending_expansion",
        "opaque_claims",
    ] {
        assert_eq!(one[field], other[field], "{field}");
    }
}

#[test]
fn a_sweep_is_not_kept_and_the_same_sweep_twice_answers_the_same() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, EVERY_WAY);
    let sweep = args_of(
        &captured,
        EVERY_WAY,
        "the sweep, with exclusions and a date",
    );
    let first = call(&open, TOOL, &sweep);
    let second = call(&open, TOOL, &sweep);
    assert_eq!(first.answer, second.answer);
    assert!(!first.committed && !second.committed);
    // A sweep that saw a path leaves no trace: an empty sweep after it still names every location as not swept.
    let empty = call(&open, TOOL, &json!({"observed": []})).answer.unwrap();
    let narrow = call(
        &open,
        TOOL,
        &args_of(&captured, EVERY_WAY, "a narrow sweep"),
    )
    .answer
    .unwrap();
    let count = |reply: &Value| reply["unobserved_locations"].as_array().unwrap().len();
    assert!(count(&empty) > count(&narrow));
    assert_eq!(empty["observed"], 0);
}

#[test]
fn with_no_registered_file_every_path_is_unclaimed_and_none_is_named_as_not_swept() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, NONE_REGISTERED);
    let reply = call(
        &open,
        TOOL,
        &args_of(&captured, NONE_REGISTERED, "a sweep nothing claims"),
    )
    .answer
    .unwrap();
    assert_eq!(reply["claimed"], 0);
    assert_eq!(reply["observed"], reply["unclaimed"]);
    assert_eq!(reply["unobserved_locations"], json!([]));
    assert_eq!(
        reply["swept_at"],
        Value::Null,
        "an undated sweep is reported undated"
    );
}

#[test]
fn coverage_report_is_a_reading_tool() {
    let tool = served_tool(TOOL).unwrap();
    assert_eq!(tool.access(), Access::Reads);
    assert!(matches!(tool.handler, Handler::Reads(_)));
}

/// The handler asks `reconcile` and writes nothing itself: it is handed a view, and names no batch.
#[test]
fn the_handler_of_coverage_report_is_handed_a_view_and_asks_reconcile() {
    let source = include_str!("../src/on_reconcile.rs");
    let from = source
        .find("fn coverage_report<B: Below>(")
        .expect("the handler is in on_reconcile.rs");
    let handler = &source[from..];
    let handler = &handler[..handler.find("\n}\n").unwrap()];
    assert!(handler.contains("view: &B::View"));
    assert!(handler.contains("compare_paths("));
    for not_named in [
        "Batch",
        "put_record",
        "change_record",
        "put_link",
        "record(",
    ] {
        assert!(!handler.contains(not_named), "{not_named}");
    }
}
