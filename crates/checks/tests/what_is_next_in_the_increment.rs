//! The reading behind the field `current_increment` of `what_next`'s reply, on stand-ins: which increment is
//! current, what is scheduled for it, and the unfinished items in the order their needs give (interface 6, section
//! 3; interface 10, section 11; detailed design 7, "What is next in the current increment").
//!
//! The reading works nothing out a second time: which increment is current is `current`'s answer, and unfinished is
//! `arrival_delta`'s reading of one scheduled item. So beside its own cases this file holds the two against the
//! reading on designs made from numbers: the increment named is the one `current` names for the same held id, and
//! the unfinished items are the ones `arrival_delta` reads outstanding for it. The stand-in counts each ask, so
//! what the reading reads is held ask by ask.

use std::collections::BTreeSet;

use checks::reports::arrival::{ScheduleOutcome, arrival_delta, unfinished_items};
use checks::reports::increment::{
    Current, NextInCurrent, NextItem, NotOpen, Scheduled, current, next_in_current,
};
use graph::stand_in::StandInReader;
use graph::{Properties, ReadKind, StampOrigin, Stamps, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

/// How many unfinished items `what_next` names unless asked.
const USUAL: usize = 4;

/// This design with one more epoch of this status, with its `sequence`.
fn epoch(design: StandInReader, id: &str, status: &str, sequence: i64) -> StandInReader {
    design
        .with_record(
            record::DESIGN_EPOCH,
            id,
            props! {"name" => format!("The increment {id}"), "status" => status, "sequence" => sequence},
        )
        .with_stamps(
            record::DESIGN_EPOCH,
            id,
            Stamps {
                created: None,
                changed: None,
                words: None,
                answered: None,
                origin: StampOrigin::Written,
            },
        )
}

/// This design with one more open increment.
fn open(design: StandInReader, id: &str, sequence: i64) -> StandInReader {
    epoch(design, id, "planned", sequence)
}

fn linked(design: StandInReader, link_type: &str, from: &str, to: &str) -> StandInReader {
    design.with_link(link_type, from, to, Properties::new())
}

/// This design with a question of this status scheduled for the increment: `asked` is unfinished, `answered` is
/// delivered, and `withdrawn` is owed nothing.
fn question(design: StandInReader, id: &str, status: &str, increment: &str) -> StandInReader {
    let design = design.with_record(
        record::QUESTION,
        id,
        props! {"question" => format!("What of {id}?"), "status" => status},
    );
    linked(design, link::SCHEDULED_FOR, id, increment)
}

/// This design with a capability scheduled for the increment, nothing built and nothing checked.
fn capability(design: StandInReader, id: &str, increment: &str) -> StandInReader {
    let design = design.with_record(
        record::CAPABILITY,
        id,
        props! {"name" => format!("The capability {id}")},
    );
    linked(design, link::SCHEDULED_FOR, id, increment)
}

/// This design with the capability built and checked: a file realizes it and a passing check verifies it.
fn delivered(design: StandInReader, capability: &str) -> StandInReader {
    let file = format!("art:of-{capability}");
    let check = format!("ver:of-{capability}");
    let design = design
        .with_record(record::ARTIFACT, &file, props! {"name" => "A file"})
        .with_record(
            record::VERIFICATION,
            &check,
            props! {"name" => "A check", "status" => "passing"},
        );
    let design = linked(design, link::REALIZES, &file, capability);
    linked(design, link::VERIFIES, &check, capability)
}

/// This design with a need drawn: `item` needs `needed` first.
fn needs(design: StandInReader, item: &str, needed: &str) -> StandInReader {
    linked(design, link::DEPENDS_ON, item, needed)
}

fn next(design: &StandInReader, held: Option<&str>, show: usize) -> Option<NextInCurrent> {
    next_in_current(design, &StandInKept::over(design), held, show).unwrap()
}

/// What is scheduled for the current increment, which there is.
fn scheduled(design: &StandInReader, held: Option<&str>, show: usize) -> Scheduled {
    next(design, held, show)
        .expect("an open increment")
        .scheduled
        .expect("a current increment")
}

/// The ids of the items named, in the order they are named.
fn named(scheduled: &Scheduled) -> Vec<&str> {
    scheduled.next.iter().map(|i| i.item_id.as_str()).collect()
}

// =================================================================================================================
// Which increment, and when there is none
// =================================================================================================================

#[test]
fn a_design_with_no_open_increment_answers_nothing_for_one_ask_of_the_index() {
    let none = StandInReader::new().with_record(
        record::REQUIREMENT,
        "req:a",
        props! {"name" => "A requirement"},
    );
    let mut closed = epoch(StandInReader::new(), "epoch:done", "arrived", 1);
    closed = epoch(closed, "epoch:put-off", "deferred", 2);
    closed = question(closed, "q:left", "asked", "epoch:put-off");
    for design in [none, closed] {
        assert_eq!(next(&design, None, USUAL), None);
        assert_eq!(design.counter().get(ReadKind::RecordsByProperty), 1);
        assert_eq!(design.counter().total(), 1, "one ask, which finds nothing");
    }
}

#[test]
fn open_increments_with_none_current_are_answered_with_no_work_and_the_open_ones() {
    let mut design = open(StandInReader::new(), "epoch:empty", 1);
    design = open(design, "epoch:done", 2);
    design = question(design, "q:answered", "answered", "epoch:done");
    design = question(design, "q:withdrawn", "withdrawn", "epoch:done");
    let found = next(&design, None, USUAL).expect("two open increments");
    assert_eq!(found.scheduled, None);
    assert_eq!(found.current.current, None);
    assert_eq!(
        found
            .current
            .open
            .iter()
            .map(|o| o.epoch_id.as_str())
            .collect::<Vec<_>>(),
        ["epoch:done", "epoch:empty"]
    );
    assert_eq!(found.current, current(&design, None, None).unwrap());
}

#[test]
fn the_first_in_the_line_with_unfinished_work_is_worked_out_and_counted() {
    let mut design = open(StandInReader::new(), "epoch:first", 1);
    design = question(design, "q:answered", "answered", "epoch:first");
    design = open(design, "epoch:second", 2);
    design = question(design, "q:asked", "asked", "epoch:second");
    design = question(design, "q:answered-too", "answered", "epoch:second");
    design = question(design, "q:withdrawn", "withdrawn", "epoch:second");
    design = capability(design, "cap:unbuilt", "epoch:second");
    design = capability(design, "cap:built", "epoch:second");
    design = delivered(design, "cap:built");
    design = open(design, "epoch:third", 3);
    design = question(design, "q:later", "asked", "epoch:third");
    let found = next(&design, None, USUAL).unwrap();
    assert_eq!(found.current.current.as_deref(), Some("epoch:second"));
    assert!(!found.current.by_session);
    let scheduled = found.scheduled.unwrap();
    // A withdrawn question is owed nothing and is counted apart; a capability built and checked is delivered.
    assert_eq!(
        (
            scheduled.delivered,
            scheduled.withdrawn,
            scheduled.unfinished
        ),
        (2, 1, 2)
    );
    assert_eq!(
        scheduled.next,
        [
            NextItem {
                item_id: "cap:unbuilt".into(),
                item_type: record::CAPABILITY.into(),
                name: Some("The capability cap:unbuilt".into()),
                name_cut: false,
                not_said: false,
            },
            // A question holds no name: its `question` is given.
            NextItem {
                item_id: "q:asked".into(),
                item_type: record::QUESTION.into(),
                name: Some("What of q:asked?".into()),
                name_cut: false,
                not_said: false,
            },
        ]
    );
    assert!(scheduled.circle.is_empty());
}

#[test]
fn what_the_session_said_is_taken_while_it_is_open_whatever_it_holds() {
    let mut design = open(StandInReader::new(), "epoch:first", 1);
    design = question(design, "q:asked", "asked", "epoch:first");
    design = open(design, "epoch:empty", 2);
    design = open(design, "epoch:done", 3);
    design = question(design, "q:answered", "answered", "epoch:done");
    // An increment with nothing scheduled: current because it was said, with nothing to count.
    let before = design.counter().total();
    let found = next(&design, Some("epoch:empty"), USUAL).unwrap();
    assert_eq!(found.current.current.as_deref(), Some("epoch:empty"));
    assert!(found.current.by_session);
    assert_eq!(found.scheduled, Some(Scheduled::default()));
    assert_eq!(
        design.counter().total() - before,
        1 + 3 + 1,
        "the index, whether each of the three it finds was withdrawn, and the schedule links into the one increment: no \
         line and no other plan"
    );
    assert_eq!(design.counter().get(ReadKind::Stamps), 0);
    // An increment whose every item is delivered: the same, and the count says why nothing is listed.
    let found = next(&design, Some("epoch:done"), USUAL).unwrap();
    assert!(found.current.by_session);
    let scheduled = found.scheduled.unwrap();
    assert_eq!(
        (
            scheduled.delivered,
            scheduled.withdrawn,
            scheduled.unfinished
        ),
        (1, 0, 0)
    );
    assert!(scheduled.next.is_empty());
}

#[test]
fn an_increment_the_session_said_that_is_no_longer_open_is_not_current() {
    let mut design = open(StandInReader::new(), "epoch:first", 1);
    design = question(design, "q:asked", "asked", "epoch:first");
    design = epoch(design, "epoch:closed", "dropped", 2);
    design = epoch(design, "epoch:arrived", "arrived", 3);
    for (held, reads) in [
        ("epoch:closed", NotOpen::Reads("dropped".into())),
        ("epoch:arrived", NotOpen::Reads("arrived".into())),
        ("epoch:deleted", NotOpen::Gone),
    ] {
        let found = next(&design, Some(held), USUAL).unwrap();
        // The one worked out, as for a session that said nothing; `current` answers the same, and what the id
        // reads now is its answer's, for the read to say and for the next write to say and let go.
        assert_eq!(found.current.current.as_deref(), Some("epoch:first"));
        assert!(!found.current.by_session);
        assert_eq!(found.current.held_not_open, Some(reads));
        assert_eq!(found.current, current(&design, None, Some(held)).unwrap());
        assert_eq!(
            found.scheduled,
            next(&design, None, USUAL).unwrap().scheduled
        );
    }
}

#[test]
fn with_no_open_increment_a_held_id_that_is_no_longer_open_is_answered_with_what_it_reads() {
    let mut closed = epoch(StandInReader::new(), "epoch:done", "arrived", 1);
    closed = epoch(closed, "epoch:put-off", "deferred", 2);
    closed = question(closed, "q:left", "asked", "epoch:put-off");
    for (held, reads) in [
        ("epoch:done", NotOpen::Reads("arrived".into())),
        ("epoch:put-off", NotOpen::Reads("deferred".into())),
        ("epoch:deleted", NotOpen::Gone),
    ] {
        // No increment is current and none is open, and what the session's id reads now is answered, as the
        // reading after a write answers it: the one thing a read has to say on such a design.
        let found = next(&closed, Some(held), USUAL).expect("what the held id reads now");
        assert!(found.current.open.is_empty());
        assert_eq!(found.current.current, None);
        assert_eq!(found.current.held_not_open, Some(reads));
        assert_eq!(found.scheduled, None);
        assert_eq!(found.current, current(&closed, None, Some(held)).unwrap());
    }
    // A session that holds nothing is answered nothing there, for the one ask.
    let before = closed.counter().total();
    assert_eq!(next(&closed, None, USUAL), None);
    assert_eq!(closed.counter().total() - before, 1);
}

// =================================================================================================================
// The order the needs give
// =================================================================================================================

/// One open increment with these capabilities scheduled for it, none built.
fn with_capabilities(ids: &[&str]) -> StandInReader {
    let mut design = open(StandInReader::new(), "epoch:one", 1);
    for id in ids {
        design = capability(design, id, "epoch:one");
    }
    design
}

#[test]
fn with_no_need_among_them_the_items_are_in_order_of_id() {
    let design = with_capabilities(&["cap:c", "cap:a", "cap:b"]);
    assert_eq!(
        named(&scheduled(&design, None, USUAL)),
        ["cap:a", "cap:b", "cap:c"]
    );
}

#[test]
fn an_item_comes_after_every_item_it_needs_and_the_least_id_is_first_among_the_free() {
    // A chain against the order of ids.
    let mut chain = with_capabilities(&["cap:a", "cap:b", "cap:c"]);
    chain = needs(chain, "cap:a", "cap:b");
    chain = needs(chain, "cap:b", "cap:c");
    assert_eq!(
        named(&scheduled(&chain, None, USUAL)),
        ["cap:c", "cap:b", "cap:a"]
    );
    // Two chains that meet: `cap:z` needs nothing, `cap:m` and `cap:b` need it, and `cap:a` needs both of those.
    // After `cap:z`, the least id among the free is `cap:b`; `cap:a` is free only once `cap:m` is placed too.
    let mut meet = with_capabilities(&["cap:a", "cap:b", "cap:m", "cap:z"]);
    meet = needs(meet, "cap:m", "cap:z");
    meet = needs(meet, "cap:b", "cap:z");
    meet = needs(meet, "cap:a", "cap:m");
    meet = needs(meet, "cap:a", "cap:b");
    assert_eq!(
        named(&scheduled(&meet, None, USUAL)),
        ["cap:z", "cap:b", "cap:m", "cap:a"]
    );
    // An item freed by a placing goes before a later id that was free all along.
    let mut freed = with_capabilities(&["cap:a", "cap:b", "cap:c"]);
    freed = needs(freed, "cap:a", "cap:b");
    assert_eq!(
        named(&scheduled(&freed, None, USUAL)),
        ["cap:b", "cap:a", "cap:c"]
    );
}

#[test]
fn a_need_of_a_delivered_or_withdrawn_item_is_met_and_orders_nothing() {
    let mut design = with_capabilities(&["cap:a", "cap:b", "cap:built"]);
    design = delivered(design, "cap:built");
    design = question(design, "q:withdrawn", "withdrawn", "epoch:one");
    // `cap:a` needs a delivered item and a withdrawn one: both are met, so it is free and first by its id. Were the
    // delivered item still counted, `cap:a` would wait on it.
    design = needs(design, "cap:a", "cap:built");
    design = needs(design, "cap:a", "q:withdrawn");
    design = needs(design, "cap:built", "cap:b");
    // What the one reading of delivery asks for the links out of a record, on this increment.
    let links_out = || design.counter().get(ReadKind::LinksOut);
    let before = links_out();
    assert_eq!(
        unfinished_items(&design, "epoch:one").unwrap().items.len(),
        2
    );
    let for_delivery = links_out() - before;
    let before = links_out();
    let found = scheduled(&design, None, USUAL);
    assert_eq!(named(&found), ["cap:a", "cap:b"]);
    assert_eq!(
        (found.delivered, found.withdrawn, found.unfinished),
        (1, 1, 2)
    );
    // The needs are asked of the two unfinished items and of no other: one ask each, beside what the reading of
    // delivery asks.
    assert_eq!(links_out() - before, for_delivery + 2);
}

#[test]
fn a_need_of_a_record_outside_the_increment_is_not_followed() {
    let mut design = with_capabilities(&["cap:a", "cap:b"]);
    design = open(design, "epoch:two", 2);
    design = capability(design, "cap:elsewhere", "epoch:two");
    design = design.with_record(
        record::CAPABILITY,
        "cap:unscheduled",
        props! {"name" => "U"},
    );
    // `cap:a` needs an item of another increment and a record scheduled nowhere, and each of those needs `cap:b`:
    // followed, `cap:b` would come first.
    design = needs(design, "cap:a", "cap:elsewhere");
    design = needs(design, "cap:a", "cap:unscheduled");
    design = needs(design, "cap:elsewhere", "cap:b");
    design = needs(design, "cap:unscheduled", "cap:b");
    assert_eq!(named(&scheduled(&design, None, USUAL)), ["cap:a", "cap:b"]);
}

#[test]
fn a_circle_of_needs_is_listed_by_id_after_what_the_needs_order_and_is_named() {
    let mut design = with_capabilities(&["cap:a", "cap:k", "cap:m", "cap:n", "cap:w", "cap:z"]);
    // `cap:z` needs nothing and `cap:a` needs it: the needs order those two. `cap:n`, `cap:m` and `cap:k` need each
    // other in a circle, and `cap:w` waits on one of them.
    design = needs(design, "cap:a", "cap:z");
    design = needs(design, "cap:n", "cap:m");
    design = needs(design, "cap:m", "cap:k");
    design = needs(design, "cap:k", "cap:n");
    design = needs(design, "cap:w", "cap:k");
    let found = scheduled(&design, None, 10);
    assert_eq!(
        named(&found),
        ["cap:z", "cap:a", "cap:k", "cap:m", "cap:n", "cap:w"]
    );
    // Each item needs the next and the last the first, said from its least id.
    assert_eq!(found.circle, ["cap:k", "cap:n", "cap:m"]);
    assert_eq!(found.unfinished, 6);
    // Shown or not, every item is counted and the circle is still named.
    let few = scheduled(&design, None, 1);
    assert_eq!(named(&few), ["cap:z"]);
    assert_eq!((few.unfinished, &few.circle), (6, &found.circle));
}

// =================================================================================================================
// How many are named, and their names
// =================================================================================================================

#[test]
fn the_counts_are_whole_whatever_is_shown() {
    let mut design = with_capabilities(&["cap:a", "cap:b", "cap:c", "cap:d", "cap:e", "cap:built"]);
    design = delivered(design, "cap:built");
    design = question(design, "q:withdrawn", "withdrawn", "epoch:one");
    design = question(design, "q:answered", "answered", "epoch:one");
    for (show, shown) in [(0, 0), (1, 1), (USUAL, 4), (5, 5), (6, 5), (usize::MAX, 5)] {
        let found = scheduled(&design, None, show);
        assert_eq!(found.next.len(), shown, "asked for {show}");
        assert_eq!(
            (found.delivered, found.withdrawn, found.unfinished),
            (2, 1, 5),
            "asked for {show}"
        );
        assert_eq!(
            named(&found),
            ["cap:a", "cap:b", "cap:c", "cap:d", "cap:e"][..shown]
        );
    }
}

#[test]
fn a_long_name_is_cut_as_an_increments_name_is_and_a_record_with_none_is_given_no_name() {
    let long = "The store keeps every record it was handed, in the order it was handed them, and loses none of them \
                when the power goes";
    let mut design = open(StandInReader::new(), "epoch:one", 1);
    design = design
        .with_record(record::REQUIREMENT, "req:long", props! {"name" => long})
        .with_record(record::QUESTION, "q:long", props! {"question" => long})
        .with_record(record::DECISION, "dec:bare", Properties::new())
        .with_record(record::CAPABILITY, "cap:blank", props! {"name" => "  "})
        .with_record(
            record::QUESTION,
            "q:both",
            props! {"name" => "", "question" => "Which way round?"},
        );
    for id in ["req:long", "q:long", "dec:bare", "cap:blank", "q:both"] {
        design = linked(design, link::SCHEDULED_FOR, id, "epoch:one");
    }
    let found = scheduled(&design, None, 5);
    assert_eq!(
        named(&found),
        ["cap:blank", "dec:bare", "q:both", "q:long", "req:long"]
    );
    // A record that holds neither a name nor a question, or holds one that is blank, is given no name: never an
    // empty one. A decision is never read as delivered, so it is listed all the same.
    for bare in &found.next[..2] {
        assert_eq!((bare.name.as_deref(), bare.name_cut), (None, false));
    }
    // An empty name is passed over for the question beside it.
    assert_eq!(found.next[2].name.as_deref(), Some("Which way round?"));
    for item in &found.next[3..] {
        let name = item.name.as_deref().expect("a name");
        assert!(item.name_cut, "{item:?}");
        assert!(name.ends_with('…'), "{item:?}");
        assert!(long.starts_with(name.trim_end_matches('…')));
        assert!(name.chars().count() <= 77, "{item:?}");
    }
    // The open increment's own name is cut by the same function.
    let cut = next(&design, None, USUAL).unwrap().current.open[0].clone();
    assert!(!cut.name_cut);
}

#[test]
fn each_type_a_schedule_link_may_leave_from_is_read_by_the_one_reading_of_delivery() {
    let mut design = open(StandInReader::new(), "epoch:one", 1);
    // A requirement a built and checked capability satisfies is delivered; one nothing satisfies is not.
    design = design
        .with_record(record::REQUIREMENT, "req:met", props! {"name" => "Met"})
        .with_record(record::REQUIREMENT, "req:unmet", props! {"name" => "Unmet"})
        .with_record(record::CAPABILITY, "cap:meets", props! {"name" => "Meets"})
        .with_record(
            record::CAPABILITY,
            "cap:by-the-design",
            props! {"name" => "A change to the design", "delivery" => "model"},
        )
        .with_record(
            record::VERIFICATION,
            "ver:scheduled",
            props! {"name" => "A check", "status" => "passing"},
        )
        .with_record(
            record::DECISION,
            "dec:scheduled",
            props! {"name" => "A choice"},
        );
    design = delivered(design, "cap:meets");
    // One link says that it is all of the requirement; one says nothing, and its requirement waits on the answer.
    design = design
        .with_link(
            link::SATISFIES,
            "cap:meets",
            "req:met",
            props! {"coverage" => "full"},
        )
        .with_record(
            record::REQUIREMENT,
            "req:not-said",
            props! {"name" => "Not said"},
        );
    design = linked(design, link::SATISFIES, "cap:meets", "req:not-said");
    // A capability delivered by the design change itself: checked, and its `delivery` reads `model`.
    design = linked(design, link::VERIFIES, "ver:scheduled", "cap:by-the-design");
    for id in [
        "req:met",
        "req:not-said",
        "req:unmet",
        "cap:by-the-design",
        "ver:scheduled",
        "dec:scheduled",
        // A link from an id no record holds is passed over, and counted nowhere.
        "req:nobody-wrote",
    ] {
        design = linked(design, link::SCHEDULED_FOR, id, "epoch:one");
    }
    design = question(design, "q:answered", "answered", "epoch:one");
    design = question(design, "q:asked", "asked", "epoch:one");
    design = question(design, "q:withdrawn", "withdrawn", "epoch:one");
    let found = scheduled(&design, None, 10);
    assert_eq!(
        (found.delivered, found.withdrawn, found.unfinished),
        (3, 1, 5)
    );
    // A check and a decision are never read as delivered: they are listed until they are taken off the schedule.
    assert_eq!(
        named(&found),
        [
            "dec:scheduled",
            "q:asked",
            "req:not-said",
            "req:unmet",
            "ver:scheduled"
        ]
    );
    let waiting = found.next.iter().filter(|item| item.not_said);
    let waiting: Vec<&str> = waiting.map(|item| item.item_id.as_str()).collect();
    assert_eq!(waiting, ["req:not-said"]);
}

// =================================================================================================================
// What it reads
// =================================================================================================================

#[test]
fn the_current_increment_is_read_whole_once_and_no_later_one_is_read() {
    let mut design = open(StandInReader::new(), "epoch:first", 1);
    design = question(design, "q:answered", "answered", "epoch:first");
    design = open(design, "epoch:second", 2);
    for id in ["q:a", "q:b", "q:c"] {
        design = question(design, id, "asked", "epoch:second");
    }
    design = open(design, "epoch:third", 3);
    design = question(design, "q:later", "asked", "epoch:third");
    let read = |show: usize| {
        let before = [
            ReadKind::RecordsByProperty,
            ReadKind::Stamps,
            ReadKind::LinksIn,
            ReadKind::RecordById,
            ReadKind::LinksOut,
            ReadKind::Record,
        ]
        .map(|kind| design.counter().get(kind));
        assert_eq!(scheduled(&design, None, show).unfinished, 3);
        let after = [
            ReadKind::RecordsByProperty,
            ReadKind::Stamps,
            ReadKind::LinksIn,
            ReadKind::RecordById,
            ReadKind::LinksOut,
            ReadKind::Record,
        ]
        .map(|kind| design.counter().get(kind));
        [0, 1, 2, 3, 4, 5].map(|i| after[i] - before[i])
    };
    let [index, stamps, links_in, by_id, links_out, records] = read(0);
    assert_eq!(index, 1, "the open increments, once");
    assert_eq!(stamps, 3, "the line: when each of the three was made");
    assert_eq!(
        links_in,
        3 + 2,
        "what withdraws each of the three, and the schedule links into the first and the second, and not the third's"
    );
    assert_eq!(by_id, 4, "each scheduled item of those two looked up once");
    // The PRECEDES links out of each of the three epochs; the schedule links out of each of the three unfinished
    // items; and the needs of each of those three.
    assert_eq!(links_out, 3 + 3 + 3);
    // A question's status is read by its record: once for whether it is answered, and once more for whether it was
    // withdrawn when it is not. No name is read with nothing shown.
    assert_eq!(records, 1 + 2 * 3);
    // Showing two reads two records more, and nothing else moves: the reading does not follow how many are shown.
    let shown = read(2);
    assert_eq!(
        shown,
        [index, stamps, links_in, by_id, links_out, records + 2]
    );
}

#[test]
fn a_read_that_fails_fails_the_reading() {
    let build = || {
        let mut design = open(StandInReader::new(), "epoch:one", 1);
        design = capability(design, "cap:a", "epoch:one");
        design = capability(design, "cap:b", "epoch:one");
        needs(design, "cap:b", "cap:a")
    };
    assert_eq!(named(&scheduled(&build(), None, USUAL)), ["cap:a", "cap:b"]);
    for (read, of) in [
        (ReadKind::RecordsByProperty, None),
        (ReadKind::LinksIn, Some(link::SCHEDULED_FOR)),
        (ReadKind::RecordById, None),
        (ReadKind::LinksOut, Some(link::DEPENDS_ON)),
        (ReadKind::Record, Some(record::CAPABILITY)),
    ] {
        let design = build().failing(read, of, "the disk is gone");
        let failed = next_in_current(&design, &StandInKept::over(&design), None, USUAL)
            .expect_err("a failed read");
        assert!(
            failed.to_string().contains("the disk is gone"),
            "{read:?}: {failed}"
        );
    }
}

// =================================================================================================================
// On designs made from numbers: `current`'s increment, and `arrival_delta`'s outstanding items
// =================================================================================================================

/// Numbers that look random and are the same on every run: a generator of 64 bits (xorshift), from a seed.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }
}

/// A design made from `numbers`, with the ids of its open increments. It holds up to four open increments, an epoch
/// that arrived and one that was dropped; requirements, capabilities, questions, checks and decisions, some
/// delivered; schedule links to any epoch, needs between any two items, and now and then a link from one increment
/// to another, as the line is drawn.
fn generated(numbers: &mut Numbers) -> (StandInReader, Vec<String>) {
    let mut design = StandInReader::new();
    let mut increments = Vec::new();
    for n in 0..numbers.below(5) {
        let id = format!("epoch:open-{n}");
        design = open(design, &id, i64::try_from(numbers.below(3)).unwrap());
        increments.push(id);
    }
    design = epoch(design, "epoch:arrived", "arrived", 0);
    design = epoch(design, "epoch:dropped", "dropped", 0);
    let mut epochs = increments.clone();
    epochs.extend(["epoch:arrived".to_string(), "epoch:dropped".to_string()]);
    let mut items: Vec<String> = Vec::new();
    for n in 0..6 + numbers.below(18) {
        let id = match numbers.below(5) {
            0 => {
                let id = format!("req:{n}");
                design =
                    design.with_record(record::REQUIREMENT, &id, props! {"name" => id.clone()});
                id
            }
            1 => {
                let id = format!("cap:{n}");
                design = design.with_record(record::CAPABILITY, &id, props! {"name" => id.clone()});
                if numbers.below(2) == 0 {
                    design = delivered(design, &id);
                }
                id
            }
            2 => {
                let id = format!("q:{n}");
                let status = ["asked", "answered", "withdrawn"][numbers.below(3)];
                design = design.with_record(
                    record::QUESTION,
                    &id,
                    props! {"question" => id.clone(), "status" => status},
                );
                id
            }
            3 => {
                let id = format!("ver:{n}");
                design = design.with_record(
                    record::VERIFICATION,
                    &id,
                    props! {"name" => id.clone(), "status" => "passing"},
                );
                id
            }
            _ => {
                let id = format!("dec:{n}");
                design = design.with_record(record::DECISION, &id, props! {"name" => id.clone()});
                id
            }
        };
        items.push(id);
    }
    for _ in 0..items.len() + numbers.below(items.len()) {
        let from = &items[numbers.below(items.len())];
        match numbers.below(4) {
            0 | 1 => {
                let to = &epochs[numbers.below(epochs.len())];
                design = linked(design, link::SCHEDULED_FOR, from, to);
            }
            2 => {
                let to = &items[numbers.below(items.len())];
                if from != to {
                    design = linked(design, link::DEPENDS_ON, from, to);
                }
            }
            _ => {
                // A capability that satisfies a requirement, so that a requirement is delivered now and then.
                let to = &items[numbers.below(items.len())];
                if from.starts_with("cap:") && to.starts_with("req:") {
                    design = linked(design, link::SATISFIES, from, to);
                }
            }
        }
    }
    if increments.len() > 1 && numbers.below(2) == 0 {
        let (a, b) = (
            numbers.below(increments.len()),
            numbers.below(increments.len()),
        );
        if a != b {
            design = linked(design, link::PRECEDES, &increments[a], &increments[b]);
        }
    }
    (design, increments)
}

/// What a session may hold on a generated design: nothing, each open increment, and ids that are not open ones.
fn held_ids(increments: &[String]) -> Vec<Option<String>> {
    let mut held: Vec<Option<String>> = vec![None];
    held.extend(increments.iter().cloned().map(Some));
    held.extend(
        ["epoch:arrived", "epoch:dropped", "epoch:nobody-planned"].map(|id| Some(id.to_string())),
    );
    held
}

#[test]
fn the_increment_named_is_always_the_one_current_names_for_the_same_held_id() {
    let mut numbers = Numbers(0x2026_1216_0006_0001);
    let (mut none_open, mut none_current, mut by_session, mut worked_out) = (0, 0, 0, 0);
    let mut said_with_none_open = 0;
    for made in 0..300 {
        let (design, increments) = generated(&mut numbers);
        for held in held_ids(&increments) {
            let held = held.as_deref();
            let by_current: Current = current(&design, None, held).unwrap();
            let found = next(&design, held, numbers.below(6));
            let Some(found) = found else {
                // Nothing is answered only where nothing is open and there is nothing to say of what is held.
                assert!(
                    by_current.open.is_empty() && by_current.held_not_open.is_none(),
                    "design {made}, held {held:?}: nothing answered where there is something to say"
                );
                none_open += 1;
                continue;
            };
            said_with_none_open += usize::from(by_current.open.is_empty());
            assert_eq!(
                found.current, by_current,
                "design {made}, held {held:?}: the reading (left) and `current` (right)"
            );
            assert_eq!(
                found.scheduled.is_some(),
                by_current.current.is_some(),
                "design {made}, held {held:?}"
            );
            match (&by_current.current, by_current.by_session) {
                (None, _) => none_current += 1,
                (Some(_), true) => by_session += 1,
                (Some(_), false) => worked_out += 1,
            }
        }
    }
    // The designs made are of every kind, so the agreement was held on each.
    assert!(none_open > 10, "{none_open}");
    assert!(said_with_none_open > 30, "{said_with_none_open}");
    assert!(none_current > 20, "{none_current}");
    assert!(by_session > 300, "{by_session}");
    assert!(worked_out > 300, "{worked_out}");
}

#[test]
fn the_unfinished_items_are_exactly_the_ones_arrival_delta_reads_outstanding() {
    let mut numbers = Numbers(0x2026_1216_0006_0002);
    let (mut increments_read, mut with_unfinished, mut in_a_circle, mut with_needs) = (0, 0, 0, 0);
    for made in 0..300 {
        let (mut design, increments) = generated(&mut numbers);
        // Every third design, two more capabilities scheduled for one open increment that need each other, so that
        // the agreement is held where the needs run in a circle too.
        if made % 3 == 0 && !increments.is_empty() {
            let to = &increments[made % increments.len()];
            for (item, other) in [("cap:ring-a", "cap:ring-b"), ("cap:ring-b", "cap:ring-a")] {
                design = capability(design, item, to);
                design = needs(design, item, other);
            }
        }
        // Each open increment, made current by a session that said it, and the one the design works out.
        for held in increments.iter().cloned().map(Some).chain([None]) {
            let Some(found) = next(&design, held.as_deref(), usize::MAX) else {
                continue;
            };
            let (Some(id), Some(scheduled)) = (&found.current.current, &found.scheduled) else {
                continue;
            };
            increments_read += 1;
            let delta = arrival_delta(
                &design,
                &StandInKept::over(&design),
                record::DESIGN_EPOCH,
                id,
            )
            .unwrap();
            let every = || delta.items.iter().chain(&delta.added_after_baseline);
            let outstanding: BTreeSet<(&str, &str)> = every()
                .filter(|i| i.outcome == ScheduleOutcome::Outstanding)
                .map(|i| (i.item_id.as_str(), i.item_type.as_str()))
                .collect();
            let listed: BTreeSet<(&str, &str)> = scheduled
                .next
                .iter()
                .map(|i| (i.item_id.as_str(), i.item_type.as_str()))
                .collect();
            let at = format!("design {made}, increment {id}");
            assert_eq!(
                listed, outstanding,
                "{at}: listed (left), outstanding (right)"
            );
            assert_eq!(scheduled.next.len(), listed.len(), "{at}: an item twice");
            assert_eq!(scheduled.unfinished, outstanding.len(), "{at}");
            assert_eq!(
                scheduled.delivered,
                every()
                    .filter(|i| i.outcome == ScheduleOutcome::Delivered)
                    .count(),
                "{at}"
            );
            assert_eq!(
                scheduled.withdrawn,
                every()
                    .filter(|i| i.outcome == ScheduleOutcome::Discontinued)
                    .count(),
                "{at}"
            );
            assert_eq!(
                scheduled.delivered + scheduled.withdrawn + scheduled.unfinished,
                every().count(),
                "{at}: every scheduled item is counted once"
            );
            // The order: outside a circle, no item is named before an unfinished item it needs.
            let place = |id: &str| scheduled.next.iter().position(|i| i.item_id == id);
            let mut ordered = 0;
            for (at_item, item) in scheduled.next.iter().enumerate() {
                for need in graph::Reader::links_out(&design, &item.item_id, Some(link::DEPENDS_ON))
                    .unwrap()
                {
                    let needed = need.unwrap().to;
                    if let Some(at_needed) = place(&needed)
                        && needed != item.item_id
                    {
                        ordered += 1;
                        if scheduled.circle.is_empty() {
                            assert!(
                                at_needed < at_item,
                                "{at}: '{}' is named before '{needed}', which it needs",
                                item.item_id
                            );
                        }
                    }
                }
            }
            with_unfinished += usize::from(!scheduled.next.is_empty());
            with_needs += usize::from(ordered > 0);
            in_a_circle += usize::from(!scheduled.circle.is_empty());
        }
    }
    assert!(increments_read > 600, "{increments_read}");
    assert!(with_unfinished > 300, "{with_unfinished}");
    assert!(with_needs > 20, "{with_needs}");
    assert!(in_a_circle > 30, "{in_a_circle}");
}
