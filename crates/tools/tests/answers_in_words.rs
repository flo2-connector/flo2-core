//! The two answers a person gives in words to what stands unanswered behind a source, through the served tool and
//! on a real design: step 2 of the increment "a change leaves something owed" (interface 10, section 11,
//! "`acknowledge_gaps`: the field `recorded_answers`"; detailed design 7, "Two answers given in words").
//!
//! "Looked at, no change needed" answers for one item behind one source, and "wording only" for every item behind
//! one source. Each is given through `acknowledge_gaps`, which takes no argument more: the id it is handed is the
//! answer. reflow2 0.105.0 has no such reading, so there is no answer of reflow2's to set these beside; what is
//! held here is that the tool writes for an answer exactly what it writes for any acknowledgement, that its reply
//! holds one field more and only for an answer, that the reading then leaves the item out, and that the answer
//! lapses when the source's words change again with nothing deleted. Each call is made as the call path makes it.
//!
//! The reading alone, on stand-ins, is held in `crates/checks/tests/unanswered_behind_a_source.rs`.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use checks::Until;
use checks::reports::behind::{
    Unanswered, item_answer_id, unanswered_in_design, wording_only_answer_id,
};
use graph::{Expect, Properties, Reader, Value as GraphValue, WriterFacts};
use kinds::common::definitions::DIRECT_THREAD;
use serde_json::{Value, json};
use tools::assemble::{Assembled, key_spaces, put_together};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

#[path = "shared/added.rs"]
#[allow(dead_code)]
mod added;

/// The field the tool's reply holds for an answer, read from the one place the added fields are kept.
fn the_field() -> String {
    let of_the_tool: Vec<&str> = added::added_fields()
        .iter()
        .filter(|(tool, _, _)| tool == "acknowledge_gaps")
        .map(|(_, field, _)| field.as_str())
        .collect();
    assert_eq!(of_the_tool.len(), 1, "the tool has one added field");
    of_the_tool[0].to_string()
}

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
        Some(("0123456789abcdef".into(), "answers in words".into())),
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
        .put_record(record_type, id, properties, Expect::Either)
        .unwrap();
    batch.commit().unwrap();
}

/// A link put directly, each end given with its type.
fn link(open: &Assembled, link_type: &str, from: (&str, &str), to: (&str, &str)) {
    let mut batch = open
        .design()
        .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
        .unwrap();
    batch
        .put_link(link_type, from.0, from.1, to.0, to.1, Properties::new())
        .unwrap();
    batch.commit().unwrap();
}

/// A made-up design: two requirements delivered by one function, with two files that build the function and a
/// check drawn straight to the first requirement. Every record was first written here, so each source holds a
/// words time and nothing behind it has answered.
fn the_design() -> Assembled {
    let open = fresh();
    for id in ["req:hive", "req:honey"] {
        put(&open, "Requirement", id, &[("name", id), ("statement", id)]);
    }
    put(
        &open,
        "Capability",
        "cap:keeps-bees",
        &[
            ("name", "keeps bees"),
            ("description", "keeps bees"),
            ("status", "realized"),
        ],
    );
    for id in ["req:hive", "req:honey"] {
        link(
            &open,
            "SATISFIES",
            ("Capability", "cap:keeps-bees"),
            ("Requirement", id),
        );
    }
    for id in ["art:frame", "art:smoker"] {
        put(&open, "Artifact", id, &[("name", id), ("path", id)]);
        link(
            &open,
            "REALIZES",
            ("Artifact", id),
            ("Capability", "cap:keeps-bees"),
        );
    }
    put(
        &open,
        "Verification",
        "ver:hive-inspected",
        &[("name", "the hive is inspected"), ("status", "planned")],
    );
    link(
        &open,
        "VERIFIES",
        ("Verification", "ver:hive-inspected"),
        ("Requirement", "req:hive"),
    );
    open
}

/// The whole-design reading, as it is kept with the design's view.
fn reading(open: &Assembled) -> Arc<Vec<Unanswered>> {
    let view = open.design().view();
    unanswered_in_design(
        &view,
        &open.views().of(&view),
        &DIRECT_THREAD,
        Until::none(),
    )
    .unwrap()
}

/// What the reading lists, source by source.
fn listed(open: &Assembled) -> BTreeMap<String, Vec<String>> {
    reading(open)
        .iter()
        .map(|u| {
            (
                u.source.clone(),
                u.items.iter().map(|i| i.id.clone()).collect(),
            )
        })
        .collect()
}

fn expected(rows: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    rows.iter()
        .map(|(source, items)| {
            (
                source.to_string(),
                items.iter().map(|i| i.to_string()).collect(),
            )
        })
        .collect()
}

/// When the words of a source last changed.
fn words_of(open: &Assembled, id: &str) -> String {
    open.design()
        .view()
        .stamps("Requirement", id)
        .unwrap()
        .expect("the requirement")
        .words
        .expect("a words time")
}

/// One acknowledgement through the served tool; its reply. One given again as it stands changes nothing, so
/// whether it committed is not asked here.
fn acknowledge(open: &Assembled, gap_id: &str, affected: &[&str], reason: &str) -> Value {
    replay::call(
        open,
        "acknowledge_gaps",
        &json!({"gaps": [{"gap_id": gap_id, "affected_ids": affected, "reason": reason}]}),
    )
    .answer
    .expect("the acknowledgement is taken")
}

/// The id of the decision that acknowledges `gap_id`, as reflow2 makes it.
fn acknowledging(gap_id: &str) -> String {
    format!("decision:ack:{}", gap_id.strip_prefix("gap:").unwrap())
}

const EVERYTHING: [(&str, &[&str]); 2] = [
    (
        "req:hive",
        &["art:frame", "art:smoker", "ver:hive-inspected"],
    ),
    ("req:honey", &["art:frame", "art:smoker"]),
];

/// "Looked at, no change needed", given for one file behind one requirement: the reply names it in the added
/// field, the reading that was kept before the call is not the one answered after it, and the file is left out
/// behind that requirement and no other. Given again with the same reason it still clears, and one decision
/// stands.
#[test]
fn looked_at_is_recorded_by_the_served_tool_and_clears_the_one_item() {
    let open = the_design();
    let before = reading(&open);
    assert_eq!(listed(&open), expected(&EVERYTHING));
    // The id is the one the reading's row carries.
    let hive = before.iter().find(|u| u.source == "req:hive").unwrap();
    let frame = hive.items.iter().find(|i| i.id == "art:frame").unwrap();
    let words = words_of(&open, "req:hive");
    assert_eq!(
        frame.gap_id,
        item_answer_id("req:hive", "art:frame", &words)
    );

    let reason = "Looked at, no change needed: the frame is as the requirement now says.";
    let reply = acknowledge(&open, &frame.gap_id, &["art:frame", "req:hive"], reason);
    let decision = acknowledging(&frame.gap_id);
    assert_eq!(
        reply[the_field().as_str()],
        json!([{
            "decision_id": decision,
            "source": "req:hive",
            "item": "art:frame",
            "words_changed_at": words,
        }])
    );
    // Everything else of the reply is what the tool answers for any acknowledgement.
    assert_eq!(reply["applied"], json!(true));
    assert_eq!(reply["written"], json!(1));
    assert_eq!(reply["items"], json!([{"decision_id": decision}]));
    assert!(reply["unattributed"]["note"].is_string());

    // The commit let go of what was kept: the reading is worked out again and leaves the file out.
    let after = reading(&open);
    assert!(!Arc::ptr_eq(&before, &after));
    assert_eq!(
        listed(&open),
        expected(&[
            ("req:hive", &["art:smoker", "ver:hive-inspected"]),
            ("req:honey", &["art:frame", "art:smoker"]),
        ])
    );
    // Nothing marked the file: it has still not answered.
    let view = open.design().view();
    assert_eq!(
        view.stamps("Artifact", "art:frame")
            .unwrap()
            .unwrap()
            .answered,
        None
    );

    // The same answer given again: the same field, the same decision, and it still clears.
    let decisions = |open: &Assembled| {
        open.design()
            .view()
            .count_records(Some("Decision"))
            .unwrap()
    };
    let held = decisions(&open);
    let again = acknowledge(&open, &frame.gap_id, &["art:frame", "req:hive"], reason);
    assert_eq!(again, reply);
    assert_eq!(decisions(&open), held);
    assert_eq!(
        listed(&open)["req:hive"],
        ["art:smoker", "ver:hive-inspected"]
    );
}

/// "Wording only", given for one requirement: everything behind it is cleared, a file drawn behind it afterwards
/// included, and the other requirement is as it was.
#[test]
fn wording_only_is_recorded_by_the_served_tool_and_clears_every_item_behind_the_source() {
    let open = the_design();
    let words = words_of(&open, "req:hive");
    let before = reading(&open);
    let hive = before.iter().find(|u| u.source == "req:hive").unwrap();
    assert_eq!(
        hive.wording_only_gap_id,
        wording_only_answer_id("req:hive", &words)
    );
    let reply = acknowledge(
        &open,
        &hive.wording_only_gap_id,
        &["req:hive"],
        "Wording only: the sentence was made shorter and asks for nothing new.",
    );
    assert_eq!(
        reply[the_field().as_str()],
        json!([{
            "decision_id": acknowledging(&hive.wording_only_gap_id),
            "source": "req:hive",
            "all": true,
            "words_changed_at": words,
        }])
    );
    assert_eq!(
        listed(&open),
        expected(&[("req:honey", &["art:frame", "art:smoker"])])
    );
    // A file drawn behind the function afterwards: behind the other requirement, and not behind this one.
    put(
        &open,
        "Artifact",
        "art:veil",
        &[("name", "art:veil"), ("path", "art:veil")],
    );
    link(
        &open,
        "REALIZES",
        ("Artifact", "art:veil"),
        ("Capability", "cap:keeps-bees"),
    );
    assert_eq!(
        listed(&open),
        expected(&[("req:honey", &["art:frame", "art:smoker", "art:veil"])])
    );
}

/// An answer holds for the words it was given on. The requirement's statement edited again: both answers lapse,
/// the decisions that recorded them still stand, and the ids the reading now carries are new ones. The old id
/// given again clears nothing and the reply holds no field for it.
#[test]
fn the_answers_lapse_when_the_words_change_again_and_nothing_is_deleted() {
    let open = the_design();
    let words = words_of(&open, "req:hive");
    let all = wording_only_answer_id("req:hive", &words);
    let one = item_answer_id("req:honey", "art:frame", &words_of(&open, "req:honey"));
    acknowledge(&open, &all, &["req:hive"], "Wording only.");
    acknowledge(
        &open,
        &one,
        &["art:frame", "req:honey"],
        "Looked at, no change needed.",
    );
    assert_eq!(listed(&open), expected(&[("req:honey", &["art:smoker"])]));

    for id in ["req:hive", "req:honey"] {
        let edited = replay::call(
            &open,
            "replace_text",
            &json!({"node_id": id, "field": "statement", "new": "And it is kept dry."}),
        );
        assert!(edited.committed, "{:?}", edited.answer);
    }
    let later = words_of(&open, "req:hive");
    assert!(later > words);
    assert_eq!(listed(&open), expected(&EVERYTHING));
    let view = open.design().view();
    for answer in [&all, &one] {
        assert!(
            view.record("Decision", &acknowledging(answer))
                .unwrap()
                .is_some()
        );
    }
    // The ids of the new words are others.
    let now = reading(&open);
    let hive = now.iter().find(|u| u.source == "req:hive").unwrap();
    assert_ne!(hive.wording_only_gap_id, all);
    assert_eq!(
        hive.wording_only_gap_id,
        wording_only_answer_id("req:hive", &later)
    );

    // The old id given again: an acknowledgement like any other, which clears nothing.
    let stale = acknowledge(&open, &all, &["req:hive"], "Wording only.");
    assert!(stale.get(the_field().as_str()).is_none());
    assert_eq!(listed(&open), expected(&EVERYTHING));
    // The id of the words as they now stand clears again.
    let renewed = acknowledge(
        &open,
        &hive.wording_only_gap_id,
        &["req:hive"],
        "Wording only.",
    );
    assert!(renewed[the_field().as_str()].is_array());
    assert_eq!(
        listed(&open),
        expected(&[("req:honey", &["art:frame", "art:smoker"])])
    );
}

/// A decision that recorded an answer and is no longer accepted stops clearing, and clears again when it is
/// accepted again.
#[test]
fn an_answer_whose_decision_is_no_longer_accepted_stops_clearing() {
    let open = the_design();
    let all = wording_only_answer_id("req:hive", &words_of(&open, "req:hive"));
    acknowledge(&open, &all, &["req:hive"], "Wording only.");
    assert!(!listed(&open).contains_key("req:hive"));
    let set = |status: &str| {
        let mut batch = open
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        let mut properties = batch
            .record("Decision", &acknowledging(&all))
            .unwrap()
            .expect("the acknowledging decision")
            .properties;
        properties.insert("status".into(), GraphValue::String(status.into()));
        batch
            .put_record("Decision", &acknowledging(&all), properties, Expect::Either)
            .unwrap();
        batch.commit().unwrap();
    };
    set("superseded");
    assert_eq!(listed(&open), expected(&EVERYTHING));
    set("accepted");
    assert!(!listed(&open).contains_key("req:hive"));
}

/// An answer is written as any acknowledgement is: set beside an acknowledgement of a finding's id about the same
/// records, on a design made the same way, the decision holds the same properties but for the id in its words,
/// the same links are drawn, and the design holds as many records and links. The reply of the other
/// acknowledgement holds no added field, and neither does a check-only call or a refusal.
#[test]
fn an_answer_is_written_as_any_acknowledgement_is_and_any_other_reply_is_as_it_was() {
    let with_answer = the_design();
    let with_other = the_design();
    let answer = item_answer_id("req:hive", "art:frame", &words_of(&with_answer, "req:hive"));
    let other = "gap:0a77650b58242054";
    let reason = "Looked at, no change needed.";
    let said = acknowledge(&with_answer, &answer, &["art:frame", "req:hive"], reason);
    let said_other = acknowledge(&with_other, other, &["art:frame", "req:hive"], reason);

    // The other acknowledgement's reply: reflow2's fields and no more.
    let fields = |reply: &Value| -> Vec<String> {
        let mut names: Vec<String> = reply.as_object().unwrap().keys().cloned().collect();
        names.sort();
        names
    };
    assert_eq!(
        fields(&said_other),
        ["applied", "items", "unattributed", "written"]
    );
    assert_eq!(
        added::without_added("acknowledge_gaps", said.clone()),
        json!({
            "applied": true,
            "written": 1,
            "items": [{"decision_id": acknowledging(&answer)}],
            "unattributed": {"gap_ids": [answer], "note": said_other["unattributed"]["note"]},
        })
    );
    // Beside the field, no top field that is neither reflow2's nor named in the one place (step 5).
    assert_eq!(
        added::unnamed("acknowledge_gaps", &said),
        Vec::<String>::new()
    );

    // What each wrote.
    let decision = |open: &Assembled, gap_id: &str| -> String {
        let record = open
            .design()
            .view()
            .record("Decision", &acknowledging(gap_id))
            .unwrap()
            .expect("the acknowledging decision");
        serde_json::to_string(&record.properties)
            .unwrap()
            .replace(gap_id, "gap:<id>")
    };
    assert_eq!(
        decision(&with_answer, &answer),
        decision(&with_other, other)
    );
    let governed = |open: &Assembled, gap_id: &str| -> Vec<String> {
        let view = open.design().view();
        let mut from: Vec<String> = view
            .links_in(&acknowledging(gap_id), Some("GOVERNED_BY"))
            .unwrap()
            .map(|l| l.unwrap().from)
            .collect();
        from.sort();
        from
    };
    assert_eq!(governed(&with_answer, &answer), ["art:frame", "req:hive"]);
    assert_eq!(governed(&with_other, other), ["art:frame", "req:hive"]);
    let sizes = |open: &Assembled| {
        let view = open.design().view();
        let links: usize = [
            "GOVERNED_BY",
            "SATISFIES",
            "REALIZES",
            "VERIFIES",
            "AUTHORED_BY",
        ]
        .iter()
        .map(|t| view.links_of_type(t).unwrap().count())
        .sum();
        (view.count_records(None).unwrap(), links)
    };
    assert_eq!(sizes(&with_answer), sizes(&with_other));

    // A call that only checks writes nothing and says nothing of an answer; neither does a refusal.
    let fresh = the_design();
    let id = wording_only_answer_id("req:hive", &words_of(&fresh, "req:hive"));
    let checked = replay::call(
        &fresh,
        "acknowledge_gaps",
        &json!({"check_only": true,
                "gaps": [{"gap_id": id, "affected_ids": ["req:hive"], "reason": "Wording only."}]}),
    );
    let checked_reply = checked.answer.expect("a check-only call answers");
    assert!(checked_reply.get(the_field().as_str()).is_none());
    assert_eq!(listed(&fresh), expected(&EVERYTHING));
    let refused = replay::call(
        &fresh,
        "acknowledge_gaps",
        &json!({"gaps": [{"gap_id": id, "affected_ids": ["req:hive"], "reason": "Wording only.",
                          "approver": "who:nobody-here"}]}),
    );
    assert!(refused.answer.is_err());
    assert_eq!(listed(&fresh), expected(&EVERYTHING));
}

/// An answer given by a named contributor is signed as any acknowledgement is, and the reply holds no note about
/// nobody's name; given by nobody it clears all the same, with today's note.
#[test]
fn an_answer_with_no_approver_clears_and_carries_todays_note() {
    let open = the_design();
    put(
        &open,
        "Contributor",
        "who:keeper",
        &[("name", "The keeper")],
    );
    let words = words_of(&open, "req:hive");
    let named = replay::call(
        &open,
        "acknowledge_gaps",
        &json!({"gaps": [{"gap_id": item_answer_id("req:hive", "art:frame", &words),
                          "affected_ids": ["art:frame", "req:hive"],
                          "reason": "Looked at, no change needed.", "approver": "who:keeper"}]}),
    )
    .answer
    .expect("the acknowledgement is taken");
    assert!(named.get("unattributed").is_none());
    assert!(named[the_field().as_str()].is_array());
    let unnamed = acknowledge(
        &open,
        &item_answer_id("req:hive", "art:smoker", &words),
        &["art:smoker", "req:hive"],
        "Looked at, no change needed.",
    );
    assert!(
        unnamed["unattributed"]["note"]
            .as_str()
            .is_some_and(|note| note.contains("NOBODY'S NAME"))
    );
    assert_eq!(listed(&open)["req:hive"], ["ver:hive-inspected"]);
}
