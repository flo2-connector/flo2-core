//! `close_increment` over the real modules below: the owner's word, an answer for every unfinished item, the plan on the
//! record before anything leaves it, and the change event that says what became of each.

use std::collections::{BTreeMap, BTreeSet};

use graph::stand_in::StandInDesign;
use graph::{Expect, Reader as _, Value, Writer as _, props};
use kinds::typed_links::schedule::{ScheduleFor, schedule_for};
use planning::close::{CloseIncrement, LeftoverAnswer, Unfinished};

#[path = "shared/written.rs"]
mod written;
use written::{batch, close, empty, refusal, withdraw};

/// A design with the rules registered, so a delete of a schedule link meets the plan's guard as it does when
/// served: the owner, an arrived epoch, two planned ones, and three requirements scheduled for the first.
fn farm() -> StandInDesign {
    let d = empty();
    kinds::register_rules(&d, None).unwrap();
    let mut b = batch(&d);
    b.put_record(
        "Contributor",
        "who:owner",
        props! {"name" => "The Owner"},
        Expect::New,
    )
    .unwrap();
    for (id, name, status) in [
        ("epoch:now", "Lambing done", "arrived"),
        ("epoch:spring", "Spring planting", "planned"),
        ("epoch:summer", "Summer haymaking", "planned"),
    ] {
        b.put_record(
            "DesignEpoch",
            id,
            props! {"name" => name, "epoch_type" => "milestone", "status" => status},
            Expect::New,
        )
        .unwrap();
    }
    for id in ["req:seed", "req:plough", "req:fence"] {
        b.put_record(
            "Requirement",
            id,
            props! {"name" => id, "statement" => id},
            Expect::New,
        )
        .unwrap();
        schedule_for(
            &mut b,
            ScheduleFor {
                item_type: None,
                item_id: id.into(),
                target_type: None,
                target_id: "epoch:spring".into(),
                modality: (id == "req:seed").then(|| "required".to_string()),
                recorded_at: None,
            },
        )
        .unwrap();
    }
    b.commit().unwrap();
    d
}

/// What a reading of spring would give: the three requirements, none delivered.
fn three() -> Unfinished {
    Unfinished {
        items: vec![
            ("Requirement".into(), "req:fence".into(), "expected".into()),
            ("Requirement".into(), "req:plough".into(), "expected".into()),
            ("Requirement".into(), "req:seed".into(), "required".into()),
        ],
        delivered: 0,
        not_said: Vec::new(),
        whether_built: BTreeMap::new(),
        withdrawn: 0,
        by_a_decision: BTreeSet::new(),
        dropped: BTreeSet::new(),
    }
}

fn args(how: &str) -> CloseIncrement {
    CloseIncrement {
        epoch_id: "epoch:spring".into(),
        how: how.into(),
        approver: Some("who:owner".into()),
        ..Default::default()
    }
}

fn answer(item: &str, fate: &str, to: Option<&str>, reason: Option<&str>) -> LeftoverAnswer {
    LeftoverAnswer {
        item_id: item.into(),
        fate: fate.into(),
        to: to.map(str::to_string),
        reason: reason.map(str::to_string),
    }
}

#[test]
fn a_close_needs_the_owners_word_an_open_increment_and_an_answer_for_each_item() {
    let d = farm();
    let mut b = batch(&d);
    let mut nobody = args("deferred");
    nobody.approver = Some("  ".into());
    assert_eq!(
        refusal(close(&mut b, nobody, &three())),
        "`close_increment`: no `approver`, so nothing was written. Closing an increment without it arriving is \
         the owner's word: name the Contributor whose it is."
    );
    let mut arrived = args("deferred");
    arrived.epoch_id = "epoch:now".into();
    assert_eq!(
        refusal(close(&mut b, arrived, &Unfinished::default())),
        "Validation error on DesignEpoch.status: 'epoch:now' reads `arrived`, and only an open increment \
         (`planned`) can be closed. It has happened, so there is nothing left to close: arrival_delta says \
         what it delivered, and an item still owed there is moved with a `draw_edges` item `schedule_for`."
    );
    assert!(
        refusal(close(&mut b, args("dropped"), &three())).starts_with(
            "Validation error on DesignEpoch.close_reason: dropping 'epoch:spring' needs"
        )
    );
    assert_eq!(
        refusal(close(&mut b, args("deferred"), &three())),
        "Validation error on DesignEpoch.leftovers: 'epoch:spring' was not closed, and nothing was written: 3 \
         unfinished item(s) have no answer: req:fence, req:plough, req:seed. None is defaulted: each one stays, \
         moves (to an open increment) or dropped (with the reason)."
    );
    let mut leaving = args("deferred");
    leaving.leftovers = vec![
        answer("req:seed", "moves", Some("epoch:summer"), None),
        answer("req:plough", "dropped", None, Some("The field is fallow.")),
        answer("req:fence", "stays", None, None),
    ];
    assert!(
        refusal(close(&mut b, leaving, &three())).starts_with(
            "Validation error on DesignEpoch.recorded_in: items leave 'epoch:spring', and its plan is not on \
             the record yet"
        )
    );
    b.discard();
}

#[test]
fn a_close_moves_and_drops_its_items_past_the_plans_guard_and_records_each_fate() {
    let d = farm();
    let mut b = batch(&d);
    let mut leaving = args("deferred");
    leaving.reason = Some(" The seed is late. ".into());
    leaving.recorded_in = Some("epoch:now".into());
    leaving.acted_at = Some("2026-12-16".into());
    leaving.leftovers = vec![
        answer("req:seed", "moves", Some("epoch:summer"), None),
        answer("req:plough", "dropped", None, Some("The field is fallow.")),
        answer("req:fence", "stays", None, None),
    ];
    let closed = close(&mut b, leaving, &three()).unwrap();
    assert_eq!(closed.status, "deferred");
    assert_eq!(closed.change_event_id, "chg:spring-closed-as-deferred");
    assert_eq!(
        closed.snapshot_id.as_deref(),
        Some("snap:epoch:now:epoch:spring")
    );
    let fates: Vec<(&str, &str)> = closed
        .leftovers
        .iter()
        .map(|o| (o.item_id.as_str(), o.fate))
        .collect();
    assert_eq!(
        fates,
        [
            ("req:seed", "moves"),
            ("req:plough", "dropped"),
            ("req:fence", "stays")
        ]
    );

    let epoch = b.record("DesignEpoch", "epoch:spring").unwrap().unwrap();
    assert_eq!(epoch.properties["status"], Value::String("deferred".into()));
    assert_eq!(
        epoch.properties["close_reason"],
        Value::String("The seed is late.".into())
    );
    // The item that moved keeps its modality and carries the day; the two that left are gone from spring.
    let moved = b
        .link("SCHEDULED_FOR", "req:seed", "epoch:summer")
        .unwrap()
        .unwrap();
    assert_eq!(
        moved.properties["modality"],
        Value::String("required".into())
    );
    assert_eq!(
        moved.properties["recorded_at"],
        Value::String("2026-12-16".into())
    );
    for (item, there) in [
        ("req:seed", false),
        ("req:plough", false),
        ("req:fence", true),
    ] {
        assert_eq!(
            b.link("SCHEDULED_FOR", item, "epoch:spring")
                .unwrap()
                .is_some(),
            there,
            "{item}"
        );
    }
    let signed = b
        .link("AUTHORED_BY", "epoch:spring", "who:owner")
        .unwrap()
        .unwrap();
    assert_eq!(
        signed.properties["approved_at"],
        Value::String("2026-12-16".into())
    );
    let record = b
        .record("ChangeEvent", "chg:spring-closed-as-deferred")
        .unwrap()
        .unwrap();
    assert_eq!(
        record.properties["summary"],
        Value::String(
            "'epoch:spring' (Spring planting) closed as deferred without arriving: The seed is late.. Of what \
             was scheduled for it, 0 delivered; 3 unfinished: 'req:seed' moved to 'epoch:summer'; 'req:plough' \
             dropped from it (The field is fallow.); 'req:fence' stays with it."
                .into()
        )
    );
    for to in ["epoch:spring", "req:seed", "epoch:summer", "req:plough"] {
        assert!(
            b.link("CHANGED", "chg:spring-closed-as-deferred", to)
                .unwrap()
                .is_some(),
            "{to}"
        );
    }
    assert!(
        b.link("CHANGED", "chg:spring-closed-as-deferred", "req:fence")
            .unwrap()
            .is_none()
    );
    assert!(
        b.link("AT_EPOCH", "chg:spring-closed-as-deferred", "epoch:now")
            .unwrap()
            .is_some()
    );

    // The close is over: the plan's guard holds again for a delete that is not a close's.
    let guarded = b
        .delete_link("SCHEDULED_FOR", "req:fence", "epoch:spring")
        .unwrap_err();
    assert!(
        guarded
            .to_string()
            .contains("the plan for 'epoch:spring' is not on the record"),
        "{guarded}"
    );
    b.discard();
}

/// What was withdrawn and what was dropped is told in, each by its own word: an answer for either is refused,
/// and the record of the close counts it.
#[test]
fn a_close_answers_for_nothing_that_was_withdrawn_or_dropped_and_says_which_it_was() {
    let d = farm();
    let mut b = batch(&d);
    let told = || Unfinished {
        items: vec![("Requirement".into(), "req:fence".into(), "expected".into())],
        withdrawn: 1,
        by_a_decision: BTreeSet::from(["req:seed".into()]),
        dropped: BTreeSet::from(["req:plough".into()]),
        ..Unfinished::default()
    };
    for (id, why) in [
        ("req:seed", "was withdrawn by an accepted decision"),
        ("req:plough", "is marked `dropped`"),
    ] {
        let mut answered = args("deferred");
        answered.leftovers = vec![answer(id, "stays", None, None)];
        let words = refusal(close(&mut b, answered, &told()));
        let expected = format!(
            "'{id}' is scheduled for 'epoch:spring' but {why}, so there is nothing to answer for it; leave it out"
        );
        assert!(words.contains(&expected), "{words}");
    }
    let mut answered = args("deferred");
    answered.leftovers = vec![answer("req:fence", "stays", None, None)];
    let closed = close(&mut b, answered, &told()).unwrap();
    assert_eq!((closed.withdrawn, closed.dropped), (1, 1));
    let record = b.record("ChangeEvent", &closed.change_event_id).unwrap();
    let summary = record.unwrap().properties["summary"].clone();
    let Value::String(summary) = summary else {
        panic!("{summary:?}")
    };
    assert!(
        summary.contains("0 delivered, 1 withdrawn, 1 marked `dropped`; 1 unfinished"),
        "{summary}"
    );
    b.discard();
}

/// An item moves to an increment that stands, and the refusal says who withdrew the other.
#[test]
fn an_item_moves_to_no_withdrawn_increment() {
    let d = farm();
    withdraw(&d, "dec:no-summer", "DesignEpoch", "epoch:summer");
    let told = Unfinished {
        items: vec![("Requirement".into(), "req:fence".into(), "expected".into())],
        ..Unfinished::default()
    };
    let mut b = batch(&d);
    let mut answered = args("deferred");
    answered.leftovers = vec![answer("req:fence", "moves", Some("epoch:summer"), None)];
    let words = refusal(close(&mut b, answered, &told));
    assert!(
        words.contains(
            "'req:fence' moves to 'epoch:summer', which was withdrawn by the accepted decision(s) 'dec:no-summer'"
        ),
        "{words}"
    );
    assert!(
        b.link("SCHEDULED_FOR", "req:fence", "epoch:summer")
            .unwrap()
            .is_none()
    );
    b.discard();
}

#[test]
fn an_increment_reopened_and_closed_again_gets_a_record_of_its_own_and_loses_its_old_reason() {
    let d = farm();
    let mut b = batch(&d);
    let stay = |how: &str| {
        let mut a = args(how);
        a.leftovers = ["req:seed", "req:plough", "req:fence"]
            .iter()
            .map(|i| answer(i, "stays", None, None))
            .collect();
        a
    };
    let mut first = stay("deferred");
    first.reason = Some("Too wet.".into());
    assert_eq!(
        close(&mut b, first, &three()).unwrap().change_event_id,
        "chg:spring-closed-as-deferred"
    );
    assert!(
        refusal(close(&mut b, stay("deferred"), &three())).ends_with(
            "To close it another way, reopen it first with add_epoch (`status: planned`)."
        )
    );
    // Reopened as a stored status alone, the old reason still there: the next close takes it away.
    b.change_record(
        "DesignEpoch",
        "epoch:spring",
        props! {"status" => "planned"},
        &[],
    )
    .unwrap();
    let again = close(&mut b, stay("deferred"), &three()).unwrap();
    assert_eq!(again.change_event_id, "chg:spring-closed-as-deferred-2");
    assert_eq!(again.snapshot_id, None);
    let epoch = b.record("DesignEpoch", "epoch:spring").unwrap().unwrap();
    assert!(!epoch.properties.contains_key("close_reason"));
    b.discard();
}

/// The plan is on the record by a snapshot that is not the last in the line of moments: the close files one in an
/// earlier moment than an out-of-date one stands in, and its items leave all the same.
#[test]
fn a_close_that_files_its_snapshot_before_an_older_one_still_takes_its_items_off() {
    let d = farm();
    let mut b = batch(&d);
    b.put_record(
        "DesignEpoch",
        "epoch:harvest",
        props! {"name" => "Harvest", "epoch_type" => "milestone", "status" => "arrived", "sequence" => 90_i64},
        Expect::New,
    )
    .unwrap();
    b.change_record(
        "DesignEpoch",
        "epoch:now",
        props! {"sequence" => 10_i64},
        &[],
    )
    .unwrap();
    let spring = b.record("DesignEpoch", "epoch:spring").unwrap().unwrap();
    kinds::common::keep_prior::snapshot_state(
        &mut b,
        "epoch:harvest",
        "DesignEpoch",
        "epoch:spring",
        &spring.properties,
    )
    .unwrap();
    // The plan moves on from what that snapshot holds.
    b.put_record(
        "Requirement",
        "req:gate",
        props! {"name" => "Gate", "statement" => "The gate shuts."},
        Expect::New,
    )
    .unwrap();
    schedule_for(
        &mut b,
        ScheduleFor {
            item_type: None,
            item_id: "req:gate".into(),
            target_type: None,
            target_id: "epoch:spring".into(),
            modality: None,
            recorded_at: None,
        },
    )
    .unwrap();
    let mut told = three();
    told.items
        .push(("Requirement".into(), "req:gate".into(), "expected".into()));
    let mut leaving = args("deferred");
    leaving.recorded_in = Some("epoch:now".into());
    leaving.leftovers = ["req:seed", "req:plough", "req:fence", "req:gate"]
        .iter()
        .map(|i| answer(i, "moves", Some("epoch:summer"), None))
        .collect();
    let closed = close(&mut b, leaving, &told).unwrap();
    assert_eq!(
        closed.snapshot_id.as_deref(),
        Some("snap:epoch:now:epoch:spring")
    );
    for item in ["req:seed", "req:plough", "req:fence", "req:gate"] {
        let on = |b: &graph::stand_in::StandInBatch, moment| {
            b.link("SCHEDULED_FOR", item, moment).unwrap().is_some()
        };
        assert!(!on(&b, "epoch:spring") && on(&b, "epoch:summer"), "{item}");
    }
    b.discard();
}
