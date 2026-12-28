//! `reconcile_verification`, beside reflow2 0.105.0's, on the same designs (build 5 step 13), and the joined
//! checks of interface 17, section 11 that are about a test run.
//!
//! `captured/reconcile_verification.json` holds five designs reflow2 made in memory on 2026-12-15, each exported
//! before any call, and its reply or refusal to every call made on it, in order:
//!
//! - a design with no check: nothing sent, empty lists, an argument, an outcome and four shapes of an observation
//!   the tool does not take; a check nobody recorded, and a test file no check names;
//! - one body of 37 checks, with a check for every pair of a recorded status and a reported outcome, a check that
//!   says no status, one that verifies nothing and one that verifies three things, checks a complete run does not
//!   reach, and checks found by a test file (by their own location, written two ways; two checks in one file;
//!   through one registered file and through two; both ways at once), looked at: as it is, as a complete run, with a
//!   time, one check twice in one list, by file, by id and by file together, one check by its id and by its file
//!   (agreeing and not), and one file named three times; then read back to show nothing was written;
//! - the same body recorded: with no time, again with a time as a complete run, the drift events, two checks'
//!   stamps and a check's links read back between; then a failed check passing on a look, which resolves its
//!   drift event; failing again, which leaves the resolved event as it is; passing with no time, which keeps the
//!   failed run's time; a check diverging two ways in one call; its status set to what the run said and the run
//!   seen again, which resolves both events; then by file, and a complete run of nothing;
//! - the same body recorded by reflow2 before the export, so its drift events and stamps come in with the import,
//!   recorded again here, and then a later run that agrees wherever it can;
//! - drift events of other types, one written by hand, one about nothing and one already resolved, beside one
//!   check that agrees: only an unresolved status mismatch about the check is answered.
//!
//! Here each export is imported and each call made in the same order, a writing call in a batch of its own that is
//! committed only on a reply. Every reply and every refusal must be reflow2's, field for field. No difference from
//! reflow2 shows in a reply (interface 17, section 9: the differences are in who writes, and in which records a
//! call with no test file reads).

use serde_json::{Value, json};
use tools::assemble::Assembled;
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

const CAPTURED: &str = include_str!("captured/reconcile_verification.json");
const TOOL: &str = "reconcile_verification";
const BODY_RECORDED: &str = "every way an outcome is judged, recorded";

#[test]
fn reconcile_verification_answers_and_writes_as_reflow2_does() {
    let captured = captured(CAPTURED);
    let (mut compared, mut refusals, mut read_back) = (0, 0, 0);
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let ours = call(&open, tool, &c["args"]).answer;
            if let Some(Value::String(words)) = c.get("refused") {
                assert_eq!(ours, Err(said_as_here(words)), "{at}");
                refusals += 1;
                continue;
            }
            let ours = masked(with_the_hints(
                tool,
                &c["args"],
                ours.unwrap_or_else(|w| panic!("{at} refused: {w}")),
            ));
            let ours = without_what_is_beside(tool, ours);
            let mut theirs = masked(c["reply"].clone());
            hints_as_given_here(&mut theirs);
            assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
            if tool == TOOL {
                compared += 1;
            } else {
                read_back += 1;
            }
        }
    }
    assert_eq!((compared, refusals, read_back), (29, 7, 23));
}

#[test]
fn a_look_that_answers_nothing_commits_nothing_and_a_recording_pass_made_twice_writes_nothing_the_second_time()
 {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, BODY_RECORDED);

    let looked = call(
        &open,
        TOOL,
        &args_of(
            &captured,
            "every way an outcome is judged, looked at",
            "by id and by file",
        ),
    );
    assert!(looked.answer.is_ok());
    // A look marks nothing either (2026-12-18).
    assert!(
        !looked.committed,
        "no earlier drift event to answer: looking wrote nothing"
    );

    let recording = args_of(
        &captured,
        BODY_RECORDED,
        "recorded again with a time, as a complete run",
    );
    let first = call(&open, TOOL, &recording);
    assert!(first.committed, "23 stamps and 19 drift events are written");
    let second = call(&open, TOOL, &recording);
    assert_eq!(first.answer, second.answer, "the same reply");
    // The second pass finds every stamp and every event there, so it changes nothing of the design. Each check
    // it compared has answered again, a time `graph` keeps beside the record: that alone is committed.
    assert_eq!(
        (second.committed, second.changes),
        (true, 0),
        "the second pass's list of changes is empty"
    );
}

#[test]
fn what_reflow2_recorded_before_an_export_is_not_written_again_and_a_later_run_that_agrees_resolves_it()
 {
    let captured = captured(CAPTURED);
    let design = "recorded by reflow2 before the export";
    let open = design_named(&captured, design);
    // reflow2 recorded this run at this time before the export: its stamps and its events came in with the import,
    // the events under the ids made here for the same divergences.
    let mut as_reflow2_recorded = args_of(&captured, design, "recorded again");
    as_reflow2_recorded["detected_at"] = json!("2026-12-14T09:00:00Z");
    let again = call(&open, TOOL, &as_reflow2_recorded);
    let reply = again.answer.unwrap();
    assert_eq!(reply["recorded_events"].as_array().unwrap().len(), 23);
    assert_eq!(reply["resolved_events"], json!([]));
    assert_eq!(again.changes, 0, "nothing reflow2 wrote is written again");
    assert!(again.committed, "each check compared has answered");

    // A later run that agrees wherever it can, only looked at: the events it answers are resolved, and that is
    // written (interface 17, rule 4).
    let later = call(
        &open,
        TOOL,
        &args_of(&captured, design, "a later run agrees everywhere it can"),
    );
    let resolved = later.answer.unwrap()["resolved_events"]
        .as_array()
        .unwrap()
        .len();
    assert!(resolved > 0);
    assert!(
        later.committed,
        "a look that answers an earlier event writes the answer"
    );
    let once_more = call(
        &open,
        TOOL,
        &args_of(&captured, design, "a later run agrees everywhere it can"),
    );
    assert_eq!(once_more.answer.unwrap()["resolved_events"], json!([]));
    assert!(!once_more.committed);
}

/// Everything in `v` that the unresolved-drift check raised, by its evidence.
fn waiting(open: &Assembled) -> Vec<String> {
    let gaps = call(open, "detect_gaps", &json!({})).answer.unwrap();
    let mut about = Vec::new();
    let mut stack = vec![&gaps];
    while let Some(v) = stack.pop() {
        match v {
            Value::Object(o) => {
                if o.get("gap_source").and_then(Value::as_str) == Some("unresolved_drift") {
                    about.push(format!(
                        "{} | {}",
                        o["evidence"].as_str().unwrap_or_default(),
                        o["description"].as_str().unwrap_or_default()
                    ));
                }
                stack.extend(o.values());
            }
            Value::Array(a) => stack.extend(a),
            _ => {}
        }
    }
    about
}

/// A drift event recorded here is raised by the check for a divergence nobody has answered, with reflow2's advice
/// to run the tool again, and is no longer raised once a run agrees; and a check stamped here changes what
/// `loop_status` says about a real result coming back.
#[test]
fn a_run_recorded_here_is_raised_until_a_run_agrees_and_closes_the_loop() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, BODY_RECORDED);
    let state = |open: &Assembled| -> String {
        let status = call(open, "loop_status", &json!({})).answer.unwrap();
        status["loop_closure"]["state"]
            .as_str()
            .unwrap_or_else(|| panic!("no state: {}", status["loop_closure"]))
            .to_string()
    };
    assert!(waiting(&open).is_empty(), "no drift event yet");
    assert_eq!(state(&open), "never_closed");
    let never = call(&open, "loop_status", &json!({})).answer.unwrap();
    assert!(
        never["next"]
            .as_array()
            .unwrap()
            .iter()
            .any(|line| line.as_str().unwrap().ends_with(
                "The route in is reconcile_verification with record_events and a detected_at."
            )),
        "reflow2's pointer to the tool, now that it is served"
    );

    // A passing run of one check, recorded with a time: a real result came back, and none failed.
    let passed = call(
        &open,
        TOOL,
        &json!({"observed": [{"verification_id": "ver:passing-passed", "outcome": "passed"}],
                "record_events": true, "detected_at": "2026-12-15T09:00:00Z"}),
    );
    assert_eq!(passed.answer.unwrap()["agreements"], 1);
    assert_eq!(state(&open), "closed_without_a_failure");
    assert!(waiting(&open).is_empty());

    // A failing run of a check recorded as passing: the event is written and raised.
    let failed = call(
        &open,
        TOOL,
        &json!({"observed": [{"verification_id": "ver:passing-failed", "outcome": "failed"}],
                "record_events": true, "detected_at": "2026-12-16T09:00:00Z"}),
    );
    let event = failed.answer.unwrap()["recorded_events"][0]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(event, "drift:805c560191e8d446", "the id reflow2 gave it");
    assert_eq!(state(&open), "a_failure_came_back");
    let raised = waiting(&open);
    assert_eq!(raised.len(), 1, "{raised:?}");
    assert!(raised[0].contains(&event), "{raised:?}");
    assert!(
        raised[0].ends_with("or fix the thing under test, then reconcile_verification again."),
        "{raised:?}"
    );

    // The thing under test is fixed and the run agrees, on a look: the event is answered.
    let agreed = call(
        &open,
        TOOL,
        &json!({"observed": [{"verification_id": "ver:passing-failed", "outcome": "passed"}]}),
    );
    assert_eq!(agreed.answer.unwrap()["resolved_events"], json!([event]));
    assert!(agreed.committed);
    assert!(waiting(&open).is_empty(), "resolved, it is raised no more");
    assert_eq!(
        state(&open),
        "a_failure_came_back",
        "the failed run's time is kept"
    );
}

/// `reconcile_verification` is a writing tool even for a look, as reflow2 marks it (detailed design 14, choice
/// E8): on a design served for reading only it is refused as every writing tool is, by the stage that refuses them.
#[test]
fn reconcile_verification_is_a_writing_tool() {
    let tool = served_tool(TOOL).unwrap();
    assert_eq!(tool.access(), Access::Writes);
    assert!(matches!(tool.handler, Handler::Writes(_)));
}

/// A run of nothing is answered and reads nothing; one outcome of a check nobody recorded reads the design once.
#[test]
fn a_run_of_nothing_is_answered_without_a_read_of_the_design() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, BODY_RECORDED);
    for args in [json!({}), json!({"observed": [], "observed_by_file": []})] {
        let called = call(&open, TOOL, &args);
        assert_eq!(called.answer.unwrap()["agreements"], 0);
        assert_eq!(called.reads, 0);
        // Not asked to record a complete run, it marks nothing either (2026-12-18).
        assert!(!called.committed);
    }
    let one = call(
        &open,
        TOOL,
        &json!({"observed": [{"verification_id": "ver:nobody", "outcome": "passed"}]}),
    );
    assert_eq!(one.answer.unwrap()["unknown_ids"], json!(["ver:nobody"]));
    assert!(one.reads > 0);
}
