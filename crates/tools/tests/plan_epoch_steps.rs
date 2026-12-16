//! `plan_epoch` with an increment's steps, called as the call path calls it: the argument check, then the handler
//! in a batch of its own that is committed only on a reply (interface 10, section 11; detailed design 6, "Planning
//! an increment with its steps").
//!
//! reflow2 0.105.0's `plan_epoch` takes no steps, so there is no answer of reflow2's to set these beside; the calls
//! reflow2 did answer are replayed in `reflow2_replies.rs`. What is held here is flo2-core's own: the worked example
//! of the interface, read out of the document so that the two cannot come to differ; each refusal's words, with
//! nothing written after it; and that a call with no steps, a null or an empty list is the call reflow2 answers.
//! The unit's own tests (`kinds::epoch::plan`) hold each check and the chain.

use std::path::PathBuf;
use std::time::Duration;

use graph::{Expect, Properties, Reader as _, Value as GraphValue, WriterFacts};
use serde_json::{Value, json};
use tools::assemble::{Assembled, key_spaces, put_together};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{Called, call};

#[path = "shared/added.rs"]
mod added;
use added::without_added;

/// The design's id the worked example shows.
const DESIGN: &str = "0123456789abcdef";

fn fresh() -> Assembled {
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    put_together(
        &store::Place::Memory,
        store,
        Some((DESIGN.into(), "steps".into())),
    )
    .unwrap()
}

/// A record put directly, with the text properties given.
fn put(open: &Assembled, record_type: &str, id: &str, pairs: &[(&str, &str)]) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    let properties: Properties = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
        .collect();
    batch
        .put_record(record_type, id, properties, Expect::New)
        .unwrap();
    batch.commit().unwrap();
}

/// The four records the worked example plans, and what the refusals' calls name beside them.
fn with_records() -> Assembled {
    let open = fresh();
    for id in [
        "cap:store-opens",
        "cap:record-is-written",
        "cap:record-is-read",
        "cap:a",
        "cap:b",
        "dup:1",
    ] {
        put(
            &open,
            "Capability",
            id,
            &[("name", id), ("description", id)],
        );
    }
    for id in ["req:nothing-is-lost", "req:held", "dup:1"] {
        put(&open, "Requirement", id, &[("name", id), ("statement", id)]);
    }
    put(
        &open,
        "Component",
        "comp:frame",
        &[("name", "Frame"), ("purpose", "Holds the parts.")],
    );
    open
}

/// The worked example of interface 10, section 11, as the document gives it: the call, the reply, and the `plan`
/// of the same increment planned with no steps.
fn worked_example() -> (Value, Value, Value) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md");
    let document =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let heading = "\n### `plan_epoch`: the reply field `plan`\n";
    let part = &document[document
        .find(heading)
        .expect("interface 10 sets out the reply field `plan`")
        + heading.len()..];
    let part = &part[..part.find("\n### ").unwrap_or(part.len())];
    let part = &part[part
        .find("**A worked example.**")
        .expect("interface 10 gives a worked example")..];
    let blocks: Vec<&str> = part
        .split("```json\n")
        .skip(1)
        .map(|rest| rest.split("\n```").next().unwrap())
        .collect();
    assert_eq!(
        blocks.len(),
        3,
        "the worked example is a call, a reply and a plan with no steps"
    );
    let read = |text: &str| -> Value {
        serde_json::from_str(text).unwrap_or_else(|e| panic!("the worked example is not JSON: {e}"))
    };
    (
        read(blocks[0]),
        read(blocks[1]),
        read(&format!("{{{}}}", blocks[2])),
    )
}

fn commit_number(open: &Assembled) -> graph::CommitNumber {
    open.design().view().commit_number()
}

/// How many links of a type the design holds.
fn links(open: &Assembled, link_type: &str) -> usize {
    open.design()
        .view()
        .links_of_type(link_type)
        .unwrap()
        .count()
}

/// The words of a refusal, after which the design is as it was: nothing committed, by the call's own account and
/// by the design's commit number.
fn refused(open: &Assembled, args: &Value) -> String {
    let before = commit_number(open);
    let Called {
        answer, committed, ..
    } = call(open, "plan_epoch", args);
    assert!(!committed, "a refused call committed: {answer:?}");
    assert_eq!(commit_number(open), before);
    answer.expect_err("the call is refused")
}

#[test]
fn the_worked_example_of_the_interface_is_answered_field_for_field() {
    let (asked, answered, _) = worked_example();
    let open = with_records();
    let first = call(&open, "plan_epoch", &asked);
    assert!(first.committed);
    assert_eq!(
        first.answer.unwrap(),
        answered,
        "flo2-core (left) and interface 10, section 11 (right)"
    );
    assert_eq!(
        (links(&open, "SCHEDULED_FOR"), links(&open, "DEPENDS_ON")),
        (4, 3)
    );

    // The same call sent again writes nothing: every entry reads as already there, and the rest is the same.
    let mut expected = answered.clone();
    for step in expected["plan"]["scheduled"].as_array_mut().unwrap() {
        step["already_scheduled"] = json!(true);
    }
    for need in expected["plan"]["needs"].as_array_mut().unwrap() {
        need["already_drawn"] = json!(true);
    }
    let before = commit_number(&open);
    let again = call(&open, "plan_epoch", &asked);
    assert_eq!(again.answer.unwrap(), expected);
    assert!(!again.committed, "the second call committed something");
    assert_eq!(commit_number(&open), before);
    assert_eq!(
        (links(&open, "SCHEDULED_FOR"), links(&open, "DEPENDS_ON")),
        (4, 3)
    );
}

#[test]
fn with_no_steps_a_null_or_an_empty_list_the_call_is_the_one_reflow2_answers() {
    let (asked, answered, bare) = worked_example();
    let mut reflow2s = answered.clone();
    reflow2s.as_object_mut().unwrap().remove("plan");
    let mut no_steps = asked.clone();
    no_steps.as_object_mut().unwrap().remove("steps");
    let mut null_steps = asked.clone();
    null_steps["steps"] = Value::Null;
    let mut empty_steps = asked.clone();
    empty_steps["steps"] = json!([]);
    for args in [&no_steps, &null_steps, &empty_steps] {
        // On a design where the increment is new, and then again where it is there.
        let open = with_records();
        for _ in 0..2 {
            let reply = call(&open, "plan_epoch", args).answer.unwrap();
            assert_eq!(
                reply["plan"], bare["plan"],
                "flo2-core (left) and interface 10, section 11 (right)"
            );
            // With the added field taken off, what is left is the epoch as reflow2 answers it: a null for `steps`
            // unset nothing.
            assert_eq!(without_added("plan_epoch", reply), reflow2s);
        }
        assert_eq!(
            (links(&open, "SCHEDULED_FOR"), links(&open, "DEPENDS_ON")),
            (0, 0)
        );
    }
}

#[test]
fn every_problem_a_call_can_reach_is_named_in_one_refusal_and_nothing_is_written() {
    let open = with_records();
    // An open increment with one claim already made, `required`.
    call(
        &open,
        "plan_epoch",
        &json!({"id": "epoch:open", "name": "Open", "epoch_type": "milestone", "sequence": 10,
            "steps": [{"item_id": "req:held", "modality": "required"}]}),
    )
    .answer
    .unwrap();
    let what_a_step_is = "a step is a record that is already there, so make it with its own tool first, or check \
                          the id";
    let problems = [
        "step 1 names no record: its `item_id` is empty".to_string(),
        "'cap:a' needs a record whose id is empty".to_string(),
        "'cap:a' cannot need itself".to_string(),
        "'cap:a' needs 'cap:zzz', which is neither a step of this call nor scheduled for 'epoch:open'; a need \
         joins two steps of one increment, so give 'cap:zzz' as a step too, or leave the need out"
            .to_string(),
        "'cap:a' is given as a step twice; give it once, with all it needs".to_string(),
        "'comp:frame' is a Component, which cannot be scheduled for an increment; a step is a Requirement, \
         Capability, Question, Verification or Decision"
            .to_string(),
        format!("'cap:nope' names no record of this design; {what_a_step_is}"),
        format!("'cap:b' names no Requirement of this design; {what_a_step_is}"),
        "'dup:1' is held by more than one type (Capability, Requirement); say which with `item_type`"
            .to_string(),
        "'req:held' is already scheduled for 'epoch:open' as `required`, and this call says `expected`; planning \
         does not change a claim already made. Leave `modality` out to keep it, or change it with a `draw_edges` \
         item `schedule_for`, which asks that the plan be on the record first"
            .to_string(),
        "the needs run in a circle ('cap:record-is-read' needs 'req:nothing-is-lost', 'req:nothing-is-lost' needs \
         'cap:record-is-read'); no step of a circle can be the first, so leave one of these needs out"
            .to_string(),
    ];
    let words = refused(
        &open,
        &json!({"id": "epoch:open", "name": "Renamed by a call that is refused", "steps": [
            {"item_id": ""},
            {"item_id": "cap:a", "needs": ["", "cap:a", "cap:zzz", "cap:b", "cap:b"]},
            {"item_id": "cap:a"},
            {"item_id": "comp:frame"},
            {"item_id": "cap:nope"},
            {"item_id": "cap:b", "item_type": "Requirement"},
            {"item_id": "dup:1"},
            {"item_id": "req:held", "modality": "expected"},
            {"item_id": "cap:record-is-read", "needs": ["req:nothing-is-lost"]},
            {"item_id": "req:nothing-is-lost", "needs": ["cap:record-is-read"]},
        ]}),
    );
    assert_eq!(
        words,
        format!(
            "Validation error on DesignEpoch.steps: the steps given for 'epoch:open' were not scheduled, and \
             nothing was written, the increment's own fields included: {}.",
            problems.join("; ")
        )
    );
    let view = open.design().view();
    assert_eq!(
        view.record("DesignEpoch", "epoch:open")
            .unwrap()
            .unwrap()
            .properties["name"],
        GraphValue::String("Open".into())
    );
    assert_eq!(
        (links(&open, "SCHEDULED_FOR"), links(&open, "DEPENDS_ON")),
        (1, 0)
    );

    // One wrong step among good ones leaves a new increment unmade.
    let (mut asked, _, _) = worked_example();
    asked["steps"]
        .as_array_mut()
        .unwrap()
        .push(json!({"item_id": "cap:nope"}));
    assert_eq!(
        refused(&open, &asked),
        format!(
            "Validation error on DesignEpoch.steps: the steps given for 'epoch:first-write' were not scheduled, \
             and nothing was written, the increment's own fields included: 'cap:nope' names no record of this \
             design; {what_a_step_is}."
        )
    );
    assert!(
        open.design()
            .view()
            .record("DesignEpoch", "epoch:first-write")
            .unwrap()
            .is_none()
    );
}

#[test]
fn steps_are_refused_for_an_increment_that_is_not_open_and_the_epochs_own_refusals_come_first() {
    let open = with_records();
    call(
        &open,
        "add_epoch",
        &json!({"id": "epoch:done", "name": "Done", "epoch_type": "milestone", "sequence": 20}),
    )
    .answer
    .unwrap();
    put(
        &open,
        "DesignEpoch",
        "epoch:gone",
        &[
            ("name", "Gone"),
            ("epoch_type", "milestone"),
            ("status", "dropped"),
        ],
    );
    assert_eq!(
        refused(
            &open,
            &json!({"id": "epoch:done", "name": "Renamed", "steps": [{"item_id": "cap:a"}]})
        ),
        "Validation error on DesignEpoch.status: 'epoch:done' reads `arrived`, and steps are planned only for an \
         open increment (`planned`), so nothing was written. It has happened: an item still owed there is scheduled \
         with a `draw_edges` item `schedule_for`."
    );
    assert_eq!(
        refused(
            &open,
            &json!({"id": "epoch:gone", "sequence": 30, "steps": [{"item_id": "cap:nope"}]})
        ),
        "Validation error on DesignEpoch.status: 'epoch:gone' reads `dropped`, and steps are planned only for an \
         open increment (`planned`), so nothing was written. Reopen it first with add_epoch (`status: planned`)."
    );
    assert_eq!(
        open.design()
            .view()
            .record("DesignEpoch", "epoch:done")
            .unwrap()
            .unwrap()
            .properties["name"],
        GraphValue::String("Done".into())
    );
    // What reflow2 refuses is refused in reflow2's words whatever the steps hold.
    let wrong = json!([{"item_id": "cap:nope"}, {"item_id": ""}]);
    assert!(
        refused(&open, &json!({"id": "epoch:new", "name": "New", "steps": wrong}))
            .starts_with("`sequence` is required to CREATE DesignEpoch 'epoch:new': the highest existing sequence")
    );
    assert!(
        refused(
            &open,
            &json!({"id": "epoch:new", "name": "New", "epoch_type": "milestone", "sequence": 40,
                "status": "arrived", "steps": wrong})
        )
        .starts_with("`plan_epoch` does not move an epoch's status")
    );
    assert_eq!(
        refused(
            &open,
            &json!({"id": "epoch:new", "name": "New", "epoch_type": "milestone", "sequence": 40,
                "status": null, "steps": wrong})
        ),
        "`status` on DesignEpoch cannot be unset: a null never resets a status to its default. To change it, \
         re-send this call with the status you mean; omit the field to keep it. Nothing was written."
    );
}

#[test]
fn a_step_that_does_not_fit_its_published_description_is_refused_before_the_call_runs() {
    let open = with_records();
    for (steps, names) in [
        (
            json!([{"item_id": "cap:a", "modality": "achieved"}]),
            "`steps[0].modality`: expected one of `expected`, `required`, or null; got the string \"achieved\".",
        ),
        (json!([{"item_id": "cap:a", "fate": "stays"}]), "fate"),
        (json!([{"needs": []}]), "item_id"),
        (json!([{"item_id": "cap:a", "needs": "cap:b"}]), "needs"),
        (json!([{"item_id": 7}]), "item_id"),
        (json!("cap:a"), "steps"),
    ] {
        let before = commit_number(&open);
        let called = call(
            &open,
            "plan_epoch",
            &json!({"id": "epoch:new", "name": "New", "epoch_type": "milestone", "sequence": 10,
                "steps": steps}),
        );
        let words = called.answer.expect_err("the argument check refuses it");
        assert!(
            words.starts_with(
                "`plan_epoch` was refused before it ran: its arguments do not fit its published input schema, so \
                 nothing was read or written. 1 problem"
            ),
            "{steps}: {words}"
        );
        assert!(words.contains("`steps"), "{steps}: {words}");
        assert!(words.contains(names), "{steps}: {words}");
        assert_eq!((called.committed, called.reads), (false, 0), "{steps}");
        assert_eq!(commit_number(&open), before);
    }
}
