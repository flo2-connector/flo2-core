//! What is open in a design now (`reports/open_now.rs`; interface 10, "`loop_status`: the reply field `open_now`"), on
//! stand-ins.

#[path = "shared/as_it_runs.rs"]
mod as_it_runs;
use checks::reports::open_now::{Item, OpenNow};
use checks::{ChecksError, Until};
use graph::props;
use graph::stand_in::StandInReader;
use schema::names::{link, record};
use views::stand_in::StandInKept;

use as_it_runs::open_now;

fn open_of(d: &StandInReader, held: Option<&str>) -> OpenNow {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    open_now(d, &kept, held, Until::none()).unwrap()
}

fn ids(items: &[Item]) -> Vec<&str> {
    items.iter().map(|i| i.id.as_str()).collect()
}

/// An increment with two steps, and a change that named the first of them on `day`, when one is given.
fn increment(mut d: StandInReader, id: &str, sequence: i64, day: Option<&str>) -> StandInReader {
    let epoch = format!("epoch:{id}");
    d = d.with_record(
        record::DESIGN_EPOCH,
        &epoch,
        props! {"name" => format!("The {id}"), "status" => "planned", "epoch_type" => "milestone", "sequence" => sequence},
    );
    for step in ["a", "b"] {
        let cap = format!("cap:{id}-{step}");
        d = d
            .with_record(
                record::CAPABILITY,
                &cap,
                props! {"name" => cap.clone(), "status" => "planned"},
            )
            .with_link(link::SCHEDULED_FOR, &cap, &epoch, props! {});
    }
    if let Some(day) = day {
        let change = format!("chg:{id}");
        d = d
            .with_record(
                record::CHANGE_EVENT,
                &change,
                props! {"name" => change.clone(), "detected_at" => day},
            )
            .with_link(link::CHANGED, &change, &format!("cap:{id}-a"), props! {});
    }
    d
}

fn defect(d: StandInReader, id: &str, day: &str) -> StandInReader {
    d.with_record(
        record::TEMPORAL_FACT,
        id,
        props! {"name" => id, "fact_type" => "defect", "subject_id" => "cmp:pump", "valid_from" => day},
    )
}

fn a_pump() -> StandInReader {
    StandInReader::new().with_record(record::COMPONENT, "cmp:pump", props! {"name" => "The pump"})
}

#[test]
fn a_design_with_nothing_open_has_nothing() {
    let open = open_of(&a_pump(), None);
    assert_eq!(open, OpenNow::default());
    assert!(open.is_nothing());
    assert_eq!(open.moved.before("9999-12-31").0, 0);
}

/// The increment is the one `what_next` answers, and another one a change was recorded for later is told beside it.
#[test]
fn the_increment_at_work_is_named_with_what_is_left_and_one_that_moved_later_beside_it() {
    let d = increment(a_pump(), "valve", 1, Some("2026-03-01"));
    let d = increment(d, "tank", 2, Some("2026-05-01"));
    let open = open_of(&d, Some("epoch:valve"));
    let work = open.at_work.as_ref().unwrap();
    assert_eq!(work.increment.id, "epoch:valve");
    assert_eq!(work.increment.name.as_deref(), Some("The valve"));
    assert_eq!((work.done, work.left), (0, 2));
    assert_eq!(ids(&work.next), ["cap:valve-a", "cap:valve-b"]);
    let later = open.moved_last.as_ref().unwrap();
    assert_eq!(
        (later.item.id.as_str(), later.on.as_str()),
        ("epoch:tank", "2026-05-01")
    );
    assert!(!open.is_nothing());

    // Moved on the same day, or the current one last: nothing is told.
    let d = increment(a_pump(), "valve", 1, Some("2026-05-01"));
    let d = increment(d, "tank", 2, Some("2026-05-01"));
    assert_eq!(open_of(&d, Some("epoch:valve")).moved_last, None);
    assert_eq!(open_of(&d, Some("epoch:tank")).moved_last, None);
}

/// Work that was begun and stands still is told by the day it is asked with; work nobody began is not.
#[test]
fn what_has_not_moved_is_counted_from_the_day_that_is_asked() {
    let d = increment(a_pump(), "valve", 1, Some("2026-03-01"));
    let d = increment(d, "tank", 2, None);
    let d = defect(d, "fact:leak", "2026-02-10");
    let d = defect(d, "fact:rattle", "2026-04-20");
    let open = open_of(&d, None);
    let still = |day: &str| {
        let (count, first) = open.moved.before(day);
        let named: Vec<String> = first.into_iter().map(|m| m.item.id).collect();
        (count, named)
    };
    assert_eq!(still("2026-02-10"), (0, vec![]));
    assert_eq!(still("2026-02-11"), (1, vec!["fact:leak".into()]));
    assert_eq!(
        still("2026-04-20"),
        (2, vec!["fact:leak".into(), "epoch:valve".into()])
    );
    assert_eq!(still("2026-12-28").0, 3);
}

/// A defect a later change touched the subject of may be fixed, and nobody said so; one no change touched is broken.
#[test]
fn a_defect_a_change_may_have_fixed_is_told_apart_from_a_broken_one() {
    let d = a_pump().with_record(record::COMPONENT, "cmp:tap", props! {"name" => "The tap"});
    let d = defect(d, "fact:leak", "2026-02-10");
    let d = d
        .with_record(
            record::TEMPORAL_FACT,
            "fact:drip",
            props! {"name" => "It drips", "fact_type" => "defect", "subject_id" => "cmp:tap", "valid_from" => "2026-02-11"},
        )
        .with_record(
            record::CHANGE_EVENT,
            "chg:washer",
            props! {"name" => "A new washer", "change_type" => "defect_fix", "detected_at" => "2026-02-12"},
        )
        .with_link(link::CHANGED, "chg:washer", "cmp:tap", props! {});
    let open = open_of(&d, None);
    assert_eq!(ids(&open.broken.first), ["fact:leak"]);
    assert_eq!(ids(&open.fix_not_confirmed.first), ["fact:drip"]);

    // Said to be fixed by it, it is open no more.
    let d = d.with_link(link::INVALIDATES, "chg:washer", "fact:drip", props! {});
    assert_eq!(open_of(&d, None).fix_not_confirmed.count, 0);
}

/// Every count is whole and three are named, the newest first.
#[test]
fn the_newest_three_are_named_and_the_count_is_whole() {
    let mut d = a_pump();
    for day in 1..=5 {
        d = defect(d, &format!("fact:{day}"), &format!("2026-02-0{day}"));
    }
    let open = open_of(&d, None);
    assert_eq!(open.broken.count, 5);
    assert_eq!(ids(&open.broken.first), ["fact:5", "fact:4", "fact:3"]);
}

/// A decision a person was asked to settle waits for them.
#[test]
fn a_decision_someone_was_asked_to_settle_waits_for_them() {
    let d = a_pump()
        .with_record(record::CONTRIBUTOR, "who:ann", props! {"name" => "Ann"})
        .with_record(
            record::DECISION,
            "dec:seal",
            props! {"name" => "Rubber or felt", "status" => "proposed"},
        )
        .with_link(
            link::AUTHORED_BY,
            "dec:seal",
            "who:ann",
            props! {"role" => "approver"},
        );
    let open = open_of(&d, None);
    assert_eq!(open.waiting, 1);
    assert_eq!(open.waits_for[0].item.id, "dec:seal");
    assert_eq!(open.waits_for[0].on.as_deref(), Some("who:ann"));
}

/// A part of it would read as the whole.
#[test]
fn past_its_time_it_is_stopped_and_not_a_part() {
    let d = increment(a_pump(), "valve", 1, None);
    let kept =
        StandInKept::over(&d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    let past = Until(Some(
        std::time::Instant::now() - std::time::Duration::from_millis(1),
    ));
    assert_eq!(
        open_now(&d, &kept, None, past),
        Err::<OpenNow, _>(ChecksError::Stopped)
    );
}
