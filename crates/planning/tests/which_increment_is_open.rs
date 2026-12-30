//! Which increments are open: none that an accepted decision has withdrawn, in every report that lists the open ones; and
//! where the design itself tells which of them is being worked on.

#[path = "shared/as_it_runs.rs"]
mod as_it_runs;
#[path = "shared/one_thread.rs"]
mod one_thread;

use as_it_runs::{accepted_unscheduled, current, open_increments, told_by_the_design};
use checks::Until;
use checks::reports::what_next::{DEFAULT_LIMIT, what_next};
use graph::props;
use graph::stand_in::StandInReader;
use one_thread::*;
use planning::arrival::ScheduleOutcome;
use planning::increment::NotOpen;
use schema::names::{link, record};

/// This design with one more open increment, holding one unfinished step when `owes`.
fn open(d: StandInReader, id: &str, sequence: i64, owes: bool) -> StandInReader {
    let d = named(
        d,
        record::DESIGN_EPOCH,
        id,
        props! {"status" => "planned", "sequence" => sequence},
    );
    if !owes {
        return d;
    }
    let step = format!("cap:of-{id}");
    with(
        named(d, record::CAPABILITY, &step, props! {}),
        link::SCHEDULED_FOR,
        &step,
        id,
    )
}

/// The increments: one that was withdrawn is not open, in every report that lists the open ones, and what was to
/// happen in it is scheduled for nothing.
#[test]
fn a_withdrawn_increment_is_not_open() {
    let planned = |mut d: StandInReader, ids: &[&str]| {
        for id in ids {
            d = named(d, record::DESIGN_EPOCH, id, props! {"status" => "planned"});
        }
        d
    };
    let two = || {
        let d = marked(
            planned(new(), &["epoch:one", "epoch:two"]),
            &[REQ],
            "accepted",
        );
        let d = with(d, link::PRECEDES, "epoch:one", "epoch:two");
        scheduled(d, REQ)
    };
    let listed = |d: &StandInReader| {
        let of = open_increments(d, &kept(d)).unwrap();
        let rows = of.increments.iter();
        rows.map(|i| (i.epoch_id.clone(), i.precedes, i.preceded_by))
            .collect::<Vec<_>>()
    };
    let row = |id: &str, precedes, preceded_by| (id.to_string(), precedes, preceded_by);
    each(
        two,
        "epoch:one",
        listed,
        vec![row("epoch:one", 1, 0), row("epoch:two", 0, 1)],
        vec![row("epoch:two", 0, 0)],
    );
    each(
        two,
        "epoch:two",
        listed,
        vec![row("epoch:one", 1, 0), row("epoch:two", 0, 1)],
        vec![row("epoch:one", 0, 0)],
    );
    let working = |d: &StandInReader| current(d, None, None).unwrap().current;
    each(two, "epoch:one", working, Some("epoch:one".into()), None);
    let sent = |d: &StandInReader| {
        let now = current(d, Some("epoch:one"), Some("epoch:one")).unwrap();
        (now.sent_not_open, now.held_not_open)
    };
    each(
        two,
        "epoch:one",
        sent,
        (None, None),
        (Some(NotOpen::Withdrawn), Some(NotOpen::Withdrawn)),
    );
    // One that is closed as well says how it closed, as it did.
    let closed = without(
        named(
            two(),
            record::DESIGN_EPOCH,
            "epoch:one",
            props! {"status" => "done"},
        ),
        &["epoch:one"],
    );
    assert_eq!(sent(&closed).0, Some(NotOpen::Reads("done".into())));

    let owing = |d: &StandInReader| {
        let of = accepted_unscheduled(d, &kept(d), 5, Until::none()).unwrap();
        of.map_or(0, |of| of.count)
    };
    each(two, "epoch:one", owing, 0, 1);

    let raised = || {
        let d = with(
            decision(two(), "dec:open", "proposed"),
            link::GOVERNED_BY,
            REQ,
            "dec:open",
        );
        planned(d, &["epoch:three"])
    };
    let holds_up = |d: &StandInReader| {
        let next = what_next(d, &kept(d), DEFAULT_LIMIT).unwrap();
        let one = next.ranked.into_iter().next().unwrap();
        one.because.iter().any(|w| w.contains("scheduled"))
    };
    each(raised, "epoch:one", holds_up, true, false);
}

/// An item moved to an increment that was withdrawn is due nowhere, and one moved to an increment that stands is due
/// there.
#[test]
fn an_item_is_not_due_in_a_withdrawn_increment() {
    let moved = || {
        let held = concat!(
            r#"[{"direction":"in","edge_type":"SCHEDULED_FOR","other_type":"Requirement","#,
            r#""other_id":"req:whole","properties":{"modality":"required"}}]"#
        );
        let more = props! {"status" => "planned"};
        let mut d = requirement(new(), REQ);
        for id in ["epoch:one", "epoch:two"] {
            d = named(d, record::DESIGN_EPOCH, id, more.clone());
        }
        let d = named(d, record::SNAPSHOT, "snap:one", props! {"edges" => held});
        let d = with(d, link::HAS_SNAPSHOT, "epoch:one", "snap:one");
        with(d, link::SCHEDULED_FOR, REQ, "epoch:two")
    };
    let due = |d: &StandInReader| {
        let item = arrival(d).items.remove(0);
        item.outcome
    };
    let there = ScheduleOutcome::Deferred {
        now_due_at: vec!["epoch:two".into()],
    };
    each(
        moved,
        "epoch:two",
        due,
        there,
        ScheduleOutcome::Discontinued,
    );
}

/// The design tells which increment is worked on when no other open one owes anything, or when every other that does is
/// drawn after it. An order made of numbers tells nothing of it.
#[test]
fn the_design_tells_the_increment_only_where_no_other_could_be_it() {
    let told = |d: &StandInReader| told_by_the_design(d, "epoch:a").unwrap();
    let two = || open(open(new(), "epoch:a", 1, true), "epoch:b", 2, true);
    let precedes = |d, from: &str, to: &str| with(d, link::PRECEDES, from, to);

    assert!(told(&open(new(), "epoch:a", 1, true)), "the only one");
    let done = open(open(new(), "epoch:a", 1, true), "epoch:b", 2, false);
    assert!(told(&done), "the other owes nothing");
    assert!(!told(&two()), "only a number puts it first");
    assert!(told(&precedes(two(), "epoch:a", "epoch:b")), "drawn first");
    assert!(
        !told(&precedes(two(), "epoch:b", "epoch:a")),
        "drawn after the other"
    );
    let circle = precedes(precedes(two(), "epoch:a", "epoch:b"), "epoch:b", "epoch:a");
    assert!(!told(&circle), "a circle orders nothing");

    // Through an epoch that has arrived, and with a third that nothing orders.
    let through = named(
        two(),
        record::DESIGN_EPOCH,
        "epoch:past",
        props! {"status" => "arrived"},
    );
    let through = precedes(
        precedes(through, "epoch:a", "epoch:past"),
        "epoch:past",
        "epoch:b",
    );
    assert!(told(&through));
    assert!(!told(&open(through, "epoch:c", 3, true)));
}
