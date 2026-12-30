//! Work that is moved sooner, on a garden pavilion: the groundwork, then the floor, the roof and the lights, each an
//! increment. The same reading through the program's own tools is in `crates/host/tests/work_is_moved_sooner.rs`.

use graph::stand_in::StandInReader;
use graph::{Change, ChangeList, ReadKind, props};
use planning::sooner::{Sooner, sooner};
use schema::names::{link, record};

use crate::stand_in::*;

const GROUND: &str = "epoch:a-ground";
const FLOOR: &str = "epoch:b-floor";
const ROOF: &str = "epoch:c-roof";
const LIGHTS: &str = "epoch:d-lights";

fn needs(d: StandInReader, item: &str, needed: &str) -> StandInReader {
    d.with_link(link::DEPENDS_ON, item, needed, props! {})
}

/// The lights need the roof on and a cable that is planned nowhere; the roof needs the floor, and the floor the drains.
fn pavilion(lights_in: &str) -> StandInReader {
    let mut d = StandInReader::new();
    for (id, n) in [(GROUND, 1), (FLOOR, 2), (ROOF, 3), (LIGHTS, 4)] {
        d = increment(d, id, n);
    }
    let d = step(d, "req:drains", "", GROUND);
    let d = step(d, "req:survey", "delivered", GROUND);
    let d = step(d, "req:floor", "", FLOOR);
    let d = step(d, "req:roof", "", ROOF);
    let d = step(d, "req:lamps", "", LIGHTS);
    let d = step(d, "req:lights", "", lights_in);
    let d = put(
        d,
        record::REQUIREMENT,
        "req:cable",
        props! {"name" => "A cable is laid"},
    );
    let d = needs(d, "req:lights", "req:roof");
    let d = needs(d, "req:lights", "req:cable");
    let d = needs(d, "req:roof", "req:floor");
    let d = needs(d, "req:floor", "req:drains");
    needs(d, "req:floor", "req:survey")
}

fn list(entries: Vec<Change>) -> ChangeList {
    ChangeList {
        entries,
        ..ChangeList::default()
    }
}

fn scheduled(item: &str, epoch: &str) -> Change {
    Change::LinkCreated {
        link_type: link::SCHEDULED_FOR.into(),
        from: item.into(),
        to: epoch.into(),
    }
}

fn revised(epoch: &str) -> ChangeList {
    list(vec![Change::RecordChanged {
        record_type: record::DESIGN_EPOCH.into(),
        id: epoch.into(),
        properties: vec!["sequence".into()],
    }])
}

fn read(before: &StandInReader, after: &StandInReader, list: &ChangeList) -> Option<Sooner> {
    sooner::<Told>(before, after, list).unwrap()
}

fn needed(found: &Sooner) -> Vec<(&str, Option<&str>, bool)> {
    let rows = found.needs_first.iter();
    rows.map(|n| {
        (
            n.step.item_id.as_str(),
            n.epoch_id.as_deref(),
            n.planned_later,
        )
    })
    .collect()
}

fn pushed(found: &Sooner) -> Vec<&str> {
    let rows = found.pushed_back.iter();
    rows.map(|open| open.epoch_id.as_str()).collect()
}

#[test]
fn a_step_moved_up_names_all_it_needs_in_an_order_it_can_be_done_in() {
    let moved = list(vec![scheduled("req:lights", FLOOR)]);
    let found = read(&pavilion(LIGHTS), &pavilion(FLOOR), &moved).unwrap();
    let (item, epoch) = &found.items[0];
    assert_eq!(
        (item.item_id.as_str(), epoch.as_str()),
        ("req:lights", FLOOR)
    );
    assert_eq!((found.items.len(), found.increments.len()), (1, 0));
    // The floor waits on the drains and the survey, which is finished and so not named; the roof is planned after the
    // lights now, which cannot be done as it stands; the cable is planned nowhere.
    let want = [
        ("req:cable", None, false),
        ("req:drains", Some(GROUND), false),
        ("req:floor", Some(FLOOR), false),
        ("req:roof", Some(ROOF), true),
    ];
    assert_eq!(needed(&found), want);
    assert_eq!(
        found.needs_first[0].step.name.as_deref(),
        Some("A cable is laid")
    );
    assert_eq!(found.can_start_now, ["req:cable", "req:drains"]);
    let chain = ["req:drains", "req:floor", "req:roof", "req:lights"];
    assert_eq!(found.longest_chain, chain);
    assert_eq!(
        pushed(&found),
        [ROOF],
        "the lights' own increment loses a step"
    );
    // Nobody said what the cable or the drains need.
    assert_eq!((found.steps, found.no_needs_recorded), (5, 2));
    assert!(found.circle.is_empty());
}

#[test]
fn a_step_moved_later_or_kept_where_it_was_moves_nothing_sooner() {
    let later = list(vec![scheduled("req:lights", LIGHTS)]);
    assert_eq!(read(&pavilion(FLOOR), &pavilion(LIGHTS), &later), None);
    // Scheduled for a later increment as well, it comes where it came.
    let both = pavilion(FLOOR).with_link(link::SCHEDULED_FOR, "req:lights", ROOF, props! {});
    let also = list(vec![scheduled("req:lights", ROOF)]);
    assert_eq!(read(&pavilion(FLOOR), &both, &also), None);
    // A write that orders nothing reads neither design.
    let named = list(vec![Change::RecordCreated {
        record_type: record::REQUIREMENT.into(),
        id: "req:new".into(),
    }]);
    let unread = pavilion(FLOOR);
    assert_eq!(read(&unread, &unread, &named), None);
    assert_eq!(unread.counter().total(), 0);
}

#[test]
fn a_step_that_was_in_no_increment_pushes_back_all_that_comes_after_it() {
    let before = pavilion("epoch:not-open");
    let moved = list(vec![scheduled("req:lights", GROUND)]);
    let found = read(&before, &pavilion(GROUND), &moved).unwrap();
    assert_eq!(pushed(&found), [FLOOR, ROOF, LIGHTS]);
    // In the last increment it pushes nothing back.
    let last = list(vec![scheduled("req:lights", LIGHTS)]);
    assert_eq!(read(&before, &pavilion(LIGHTS), &last), None);
    // A finished step that is put in front asks for nothing.
    let done = pavilion(LIGHTS).with_link(link::SCHEDULED_FOR, "req:survey", FLOOR, props! {});
    let finished = list(vec![scheduled("req:survey", FLOOR)]);
    assert_eq!(read(&pavilion(LIGHTS), &done, &finished), None);
}

#[test]
fn an_increment_moved_up_asks_for_what_its_steps_need_outside_it() {
    let sooner_roof = |n: i64| increment(pavilion(LIGHTS), ROOF, n);
    let found = read(&pavilion(LIGHTS), &sooner_roof(0), &revised(ROOF)).unwrap();
    let whole: Vec<(&str, usize)> = found
        .increments
        .iter()
        .map(|(open, unfinished)| (open.epoch_id.as_str(), *unfinished))
        .collect();
    assert_eq!(whole, [(ROOF, 1)]);
    assert!(found.items.is_empty());
    let want = [
        ("req:drains", Some(GROUND), true),
        ("req:floor", Some(FLOOR), true),
    ];
    assert_eq!(needed(&found), want);
    assert_eq!(pushed(&found), [GROUND, FLOOR]);
    // Given another number in the same place, nothing moved.
    let still = increment(pavilion(LIGHTS), LIGHTS, 9);
    assert_eq!(read(&pavilion(LIGHTS), &still, &revised(LIGHTS)), None);
    // Put off, it lets the ones it stood before come sooner.
    let put_off = read(&pavilion(LIGHTS), &sooner_roof(9), &revised(ROOF)).unwrap();
    assert_eq!(put_off.increments[0].0.epoch_id, LIGHTS);
    assert_eq!(pushed(&put_off), [ROOF]);
    // The order drawn between two increments is an order too.
    let drawn = pavilion(LIGHTS).with_link(link::PRECEDES, LIGHTS, FLOOR, props! {});
    let precedes = list(vec![Change::LinkCreated {
        link_type: link::PRECEDES.into(),
        from: LIGHTS.into(),
        to: FLOOR.into(),
    }]);
    let by_link = read(&pavilion(LIGHTS), &drawn, &precedes).unwrap();
    let mut whole = by_link.increments.iter();
    assert!(whole.any(|(open, _)| open.epoch_id == LIGHTS));
    assert!(pushed(&by_link).contains(&FLOOR));
}

#[test]
fn what_a_function_of_the_requirement_needs_counts_and_a_part_is_no_step() {
    let with = |lights_in: &str| {
        let d = pavilion(lights_in);
        let d = put(d, record::CAPABILITY, "cap:switch", props! {});
        let d = put(d, record::CAPABILITY, "cap:fuse-box", props! {});
        let d = put(d, record::COMPONENT, "cmp:post", props! {});
        let d = d.with_link(link::SATISFIES, "cap:switch", "req:lamps", props! {});
        let d = needs(d, "cap:switch", "cap:fuse-box");
        needs(d, "cap:fuse-box", "cmp:post")
    };
    let up = |d: StandInReader| d.with_link(link::SCHEDULED_FOR, "req:lamps", GROUND, props! {});
    let moved = list(vec![scheduled("req:lamps", GROUND)]);
    let found = read(&with(LIGHTS), &up(with(LIGHTS)), &moved).unwrap();
    assert_eq!(needed(&found), [("cap:fuse-box", None, false)]);
    // The post is a part of the pavilion and no work to finish, so the fuse box has no need recorded.
    assert_eq!((found.steps, found.no_needs_recorded), (2, 1));
}

#[test]
fn needs_that_run_in_a_circle_are_said_and_nothing_is_left_out() {
    let round = |lights_in: &str| needs(pavilion(lights_in), "req:drains", "req:roof");
    let moved = list(vec![scheduled("req:lights", FLOOR)]);
    let found = read(&round(LIGHTS), &round(FLOOR), &moved).unwrap();
    assert_eq!(found.circle, ["req:drains", "req:roof", "req:floor"]);
    assert_eq!(found.needs_first.len(), 4);
    assert_eq!(found.can_start_now, ["req:cable"]);
    assert!(found.longest_chain.is_empty());
}

#[test]
fn a_design_that_cannot_be_read_answers_nothing_of_it() {
    let gone = |d: StandInReader| d.failing(ReadKind::RecordsByProperty, None, "the disk is gone");
    let moved = list(vec![scheduled("req:lights", FLOOR)]);
    assert!(sooner::<Told>(&pavilion(LIGHTS), &gone(pavilion(FLOOR)), &moved).is_err());
    // The design as it was is read for its line only where the write may have changed that.
    let roof_first = increment(pavilion(LIGHTS), ROOF, 0);
    assert!(sooner::<Told>(&gone(pavilion(LIGHTS)), &roof_first, &revised(ROOF)).is_err());
}
