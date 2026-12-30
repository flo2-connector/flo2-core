//! This module with nothing real below it: how each planned thing stands is told by a stand-in, and each reading is held
//! to what it makes of that. The designs are of a garden pavilion. The same readings over the real modules below are in
//! the files beside this folder.

mod left_unmarked;
mod moved_sooner;
mod stand_in;

use std::collections::BTreeSet;

use checks::reports::loop_status::SinceMoved;
use checks::reports::propagate::BlastRadius;
use checks::{ChecksError, Until};
use graph::stand_in::StandInReader;
use graph::{ReadKind, Reader as _, props};
use kinds::Refused;
use kinds::epoch::AddEpoch;
use planning::arrival::{BaselineSource, ScheduleOutcome, arrival_delta, unfinished_items};
use planning::close::{CloseIncrement, LeftoverAnswer, close};
use planning::increment::{NotOpen, current, next_in_current, told_by_the_design, touched};
use planning::now::increments_now;
use planning::open_increments::open_increments;
use planning::plan::{Step, plan};
use planning::reached::increments_reached;
use planning::step::{Missing, nothing_left, steps_not_named, steps_read};
use planning::unscheduled::{accepted_unscheduled, unscheduled_among};
use schema::names::{link, record};

use stand_in::*;

const FLOOR: &str = "epoch:the-floor";
const ROOF: &str = "epoch:the-roof";

/// Two increments: a floor with a step of each reading, and a roof whose one step needs another.
fn pavilion() -> StandInReader {
    let mut d = increment(increment(StandInReader::new(), FLOOR, 1), ROOF, 2);
    for (id, reads) in [
        ("req:level", "delivered"),
        ("req:drains", "not said"),
        ("req:warm", "in part"),
        ("req:heated", "withdrawn"),
        ("req:marble", "dropped"),
        ("req:lit", "asked"),
    ] {
        d = step(d, id, reads, FLOOR);
    }
    let d = step(d, "req:a-tiled", "", ROOF);
    let d = step(d, "req:z-framed", "", ROOF);
    d.with_link(link::DEPENDS_ON, "req:a-tiled", "req:z-framed", props! {})
}

#[test]
fn each_reading_of_a_step_is_counted_where_it_belongs() {
    let d = pavilion();
    let left = unfinished_items::<Told>(&d, FLOOR).unwrap();
    assert_eq!((left.delivered, left.withdrawn), (1, 1));
    assert_eq!(left.dropped, BTreeSet::from(["req:marble".to_string()]));
    assert_eq!(left.by_a_decision, BTreeSet::from(["req:heated".into()]));
    assert_eq!(left.not_said, ["req:drains"]);
    assert_eq!(left.whether_built["req:lit"], ["cap:asked"]);
    let ids: Vec<&str> = left.items.iter().map(|(_, id, _)| id.as_str()).collect();
    assert_eq!(ids, ["req:drains", "req:lit", "req:warm"]);

    let all = open_increments::<Told>(&d, &kept(&d)).unwrap();
    assert_eq!((all.open, all.no_signal, all.never_moved), (2, 2, 2));
    let floor = &all.increments[0];
    assert_eq!(floor.epoch_id, FLOOR);
    let counts = (floor.scheduled, floor.delivered, floor.withdrawn);
    assert_eq!(counts, (6, 1, 1));
    assert_eq!((floor.dropped, floor.not_said, floor.in_part), (1, 1, 1));
    assert_eq!(floor.changes_since_it_moved, SinceMoved::Never);
}

#[test]
fn a_moment_is_read_against_the_first_plan_recorded_for_it() {
    let d = pavilion();
    let live = arrival_delta::<Told>(&d, &kept(&d), record::DESIGN_EPOCH, FLOOR).unwrap();
    assert_eq!(live.baseline, BaselineSource::LiveEdges);
    assert_eq!((live.required_count, live.ready_to_cut), (4, false));
    let missed = ["req:drains", "req:lit", "req:warm"];
    assert_eq!(live.missed_obligations, missed);

    // The plan first recorded held one step, which has moved to the roof since.
    let held = r#"[{"direction":"in","edge_type":"SCHEDULED_FOR","other_type":"Requirement","other_id":"req:a-tiled"}]"#;
    let p = props! {"edges" => held};
    let d = put(d, record::SNAPSHOT, "snap:one", p);
    let d = d.with_link(link::HAS_SNAPSHOT, FLOOR, "snap:one", props! {});
    let then = arrival_delta::<Told>(&d, &kept(&d), record::DESIGN_EPOCH, FLOOR).unwrap();
    let snapshot_id = "snap:one".to_string();
    assert_eq!(then.baseline, BaselineSource::FirstSnapshot { snapshot_id });
    let now_due_at = vec![ROOF.to_string()];
    assert_eq!(
        then.items[0].outcome,
        ScheduleOutcome::Deferred { now_due_at }
    );
    assert_eq!(then.added_after_baseline.len(), 6);
}

#[test]
fn the_current_increment_is_the_one_said_or_the_first_with_work_left() {
    let d = pavilion();
    let found = current::<Told>(&d, None, None).unwrap();
    assert_eq!(
        (found.current.as_deref(), found.by_session),
        (Some(FLOOR), false)
    );
    let said = current::<Told>(&d, Some(ROOF), Some(FLOOR)).unwrap();
    assert_eq!(
        (said.current.as_deref(), said.by_session),
        (Some(ROOF), true)
    );
    let gone = current::<Told>(&d, Some("epoch:the-door"), None).unwrap();
    assert_eq!(gone.sent_not_open, Some(NotOpen::Gone));

    // Only a number puts the floor first, until a link does.
    assert!(!told_by_the_design::<Told>(&d, FLOOR).unwrap());
    let drawn = d.with_link(link::PRECEDES, FLOOR, ROOF, props! {});
    assert!(told_by_the_design::<Told>(&drawn, FLOOR).unwrap());

    let next = next_in_current::<Told>(&drawn, &kept(&drawn), Some(ROOF), 5).unwrap();
    let plan = next.unwrap().scheduled.unwrap();
    let ids: Vec<&str> = plan.next.iter().map(|i| i.item_id.as_str()).collect();
    assert_eq!(ids, ["req:z-framed", "req:a-tiled"], "a need comes first");

    let now = increments_now::<Told>(&drawn, &kept(&drawn), None, Until::none()).unwrap();
    let at_work = now.at_work.unwrap();
    assert_eq!(
        (at_work.increment.id.as_str(), at_work.done, at_work.left),
        (FLOOR, 1, 3)
    );
    assert_eq!((now.to_close.count, now.moved.len()), (0, 0));
}

#[test]
fn a_change_touches_and_reaches_the_increment_its_records_are_in() {
    let d = put(
        pavilion(),
        record::CHANGE_EVENT,
        "chg:joists",
        props! {"detected_at" => "2026-12-30"},
    );
    let d = d.with_link(link::CHANGED, "chg:joists", "req:z-framed", props! {});
    let open = current::<Told>(&d, None, None).unwrap().open;
    let events = BTreeSet::from(["chg:joists".to_string()]);
    let hit = touched(&d, &events, &events, &open).unwrap();
    assert_eq!(hit, BTreeSet::from([ROOF.to_string()]));

    let all = open_increments::<Told>(&d, &kept(&d)).unwrap();
    assert_eq!(
        all.increments[1].changes_since_it_moved,
        SinceMoved::Changes(0)
    );
    let now = increments_now::<Told>(&d, &kept(&d), None, Until::none()).unwrap();
    let last = now.moved_last.unwrap();
    assert_eq!(
        (last.item.id.as_str(), last.on.as_str()),
        (ROOF, "2026-12-30")
    );

    let radius = BlastRadius {
        seeds: vec!["req:a-tiled".into()],
        ..BlastRadius::default()
    };
    let reached = increments_reached::<Told>(&d, &kept(&d), &radius).unwrap();
    let ids: Vec<String> = reached
        .unwrap()
        .reached
        .into_iter()
        .map(|o| o.epoch_id)
        .collect();
    assert_eq!(ids, [ROOF]);
}

#[test]
fn a_step_says_what_it_is_missing_and_a_finished_increment_that_it_is() {
    let mut d = pavilion();
    for (id, reads) in [
        ("cap:posts", "built"),
        ("cap:rails", "checked"),
        ("cap:steps", ""),
    ] {
        let p = props! {"reads" => reads};
        d = put(d, record::CAPABILITY, id, p).with_link(link::SCHEDULED_FOR, id, ROOF, props! {});
    }
    let ids = ["cap:posts", "cap:rails", "cap:steps", "req:level"].map(String::from);
    let steps = steps_read::<Told>(&d, &ids).unwrap();
    let missing: Vec<&[Missing]> = steps.iter().map(|s| s.missing.as_slice()).collect();
    let (built, checked) = (
        |id: &str| Missing::Built(id.into()),
        |id: &str| Missing::Checked(id.into()),
    );
    let expected: [&[Missing]; 4] = [
        &[checked("cap:posts")],
        &[built("cap:rails")],
        &[built("cap:steps"), checked("cap:steps")],
        &[],
    ];
    assert_eq!(missing, expected);

    let d = put(d, record::CHANGE_EVENT, "chg:rails", props! {});
    let d = d.with_link(link::CHANGED, "chg:rails", "cap:rails", props! {});
    let asked = |named: &[&str]| {
        let named = named.iter().map(ToString::to_string).collect();
        let steps = steps_not_named::<Told>(&d, "chg:rails", &named).unwrap();
        steps.into_iter().map(|s| s.item_id).collect::<Vec<_>>()
    };
    assert_eq!(asked(&[]), ["cap:rails"]);
    assert!(asked(&["cap:rails"]).is_empty());

    let d = increment(d, "epoch:the-path", 3);
    let d = step(d, "req:laid", "delivered", "epoch:the-path");
    let all = [FLOOR, ROOF, "epoch:the-path"].map(String::from).into();
    let done = nothing_left::<Told>(&d, &all).unwrap();
    assert_eq!(done, [("epoch:the-path".to_string(), 1)]);
}

#[test]
fn what_is_accepted_and_in_no_increment_is_listed_unless_something_answers_for_it() {
    let mut d = pavilion();
    for reads in ["", "parked", "concluded", "withdrawn"] {
        let p = props! {"reads" => reads, "status" => "accepted"};
        d = put(d, record::REQUIREMENT, &format!("req:shade-{reads}"), p);
    }
    let all = accepted_unscheduled::<Told>(&d, &kept(&d), 5, Until::none())
        .unwrap()
        .unwrap();
    assert_eq!(
        (all.count, all.items[0].item_id.as_str()),
        (1, "req:shade-")
    );

    let open = current::<Told>(&d, None, None).unwrap().open;
    let of = |id: &str| (record::REQUIREMENT.to_string(), id.to_string());
    let accepted = [of("req:shade-"), of("req:shade-parked"), of("req:level")];
    let found = unscheduled_among::<Told>(&d, &accepted, &open).unwrap();
    assert_eq!(found, all.items);
}

/// What the disk refuses is said as it is, and answered with nothing.
#[test]
fn a_design_that_cannot_be_read_gives_no_part_of_an_answer() {
    let d = pavilion().failing(ReadKind::RecordsByProperty, None, "the disk is gone");
    let said = current::<Told>(&d, None, None).unwrap_err();
    assert!(matches!(&said, ChecksError::Storage(why) if why.contains("the disk is gone")));
    assert!(increments_now::<Told>(&d, &kept(&d), None, Until::none()).is_err());
}

/// A step given with what it needs is scheduled and its need drawn, and the longest chain is said; a step no record holds
/// leaves nothing written, the increment itself included.
#[test]
fn an_increment_is_planned_with_its_steps() {
    let (_d, mut b) = written(pavilion());
    let step = |id: &str, needs: &[&str]| Step {
        item_id: id.into(),
        needs: needs.iter().map(|n| (*n).to_string()).collect(),
        ..Step::default()
    };
    let garden = |id: &str| AddEpoch {
        id: id.into(),
        ..AddEpoch::default()
    };
    let steps = vec![step("req:level", &[]), step("req:drains", &["req:level"])];
    let done = plan::<Told>(&mut b, garden("epoch:the-garden"), &[], steps).unwrap();
    assert_eq!(done.written.record.id, "epoch:the-garden");
    assert_eq!(done.plan.critical_path, ["req:level", "req:drains"]);
    assert_eq!((done.plan.items, done.plan.scheduled.len()), (2, 2));
    let drawn = b.link(link::DEPENDS_ON, "req:drains", "req:level");
    assert!(drawn.unwrap().is_some());

    let steps = vec![step("req:nowhere", &[])];
    let refused = plan::<Told>(&mut b, garden("epoch:the-pond"), &[], steps);
    assert!(matches!(refused, Err(Refused::Refusal(words)) if words.contains("'req:nowhere'")));
    let pond = b.record(record::DESIGN_EPOCH, "epoch:the-pond");
    assert!(pond.unwrap().is_none());
}

/// The roof is put off: one step waits with it and one moves to the floor, its plan filed first; and nobody but the owner
/// may say so.
#[test]
fn an_increment_is_closed_with_an_answer_for_each_step() {
    let d = put(pavilion(), record::CONTRIBUTOR, "who:owner", props! {});
    let past = props! {"status" => "arrived", "sequence" => 0_i64};
    let d = put(d, record::DESIGN_EPOCH, "epoch:the-ground", past);
    let (_d, mut b) = written(d);
    let answer = |id: &str, fate: &str, to: Option<&str>| LeftoverAnswer {
        item_id: id.into(),
        fate: fate.into(),
        to: to.map(str::to_string),
        reason: None,
    };
    let off = |who: &str| CloseIncrement {
        epoch_id: ROOF.into(),
        how: "deferred".into(),
        approver: Some(who.into()),
        recorded_in: Some("epoch:the-ground".into()),
        leftovers: vec![
            answer("req:a-tiled", "stays", None),
            answer("req:z-framed", "moves", Some(FLOOR)),
        ],
        ..CloseIncrement::default()
    };
    let left = unfinished_items::<Told>(&b, ROOF).unwrap();
    let refused = close::<Told>(&mut b, off("who:guest"), &left);
    assert!(matches!(refused, Err(Refused::Refusal(words)) if words.contains("may not")));
    let done = close::<Told>(&mut b, off("who:owner"), &left).unwrap();
    assert_eq!(done.status, "deferred");
    let filed = format!("snap:epoch:the-ground:{ROOF}");
    assert_eq!(done.snapshot_id, Some(filed));
    for (item, moment, there) in [
        ("req:a-tiled", ROOF, true),
        ("req:z-framed", ROOF, false),
        ("req:z-framed", FLOOR, true),
    ] {
        let on = b.link(link::SCHEDULED_FOR, item, moment).unwrap();
        assert_eq!(on.is_some(), there, "{item} {moment}");
    }
    let told = |to: &str| b.link(link::CHANGED, &done.change_event_id, to).unwrap();
    assert!(told("req:z-framed").is_some() && told("req:a-tiled").is_none());
}
