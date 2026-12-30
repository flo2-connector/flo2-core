//! The two readings behind the field `increment` of a write's reply, on stand-ins: which increment is current, and
//! which open increments a write touched (interface 18, section 2; interface 10, section 11; detailed design 7, "The
//! current increment, and what a write touched").
//!
//! A stand-in holds the times a record was made as it is given them, which a real design takes from the clock, so
//! the line is tested here against the order of making: an increment made last week that comes before one made a
//! month ago. The stand-in also counts each ask, so what a reading reads is held ask by ask.

#[path = "shared/as_it_runs.rs"]
mod as_it_runs;
use std::collections::BTreeSet;

use checks::plans::Open;
use graph::stand_in::StandInReader;
use graph::{Properties, ReadKind, StampOrigin, Stamps, Value, props};
use planning::increment::{Current, NotOpen, touched};
use schema::names::{link, record};

use as_it_runs::current;

/// A month ago, last week, and yesterday, as the store records a making.
const A_MONTH_AGO: &str = "2026-11-16T09:00:00Z";
const LAST_WEEK: &str = "2026-12-09T09:00:00Z";
const YESTERDAY: &str = "2026-12-15T09:00:00Z";

/// This design with one more epoch: its status when it states one, its `sequence` when it has one, and when the
/// store recorded its making, when it did.
fn epoch(
    design: StandInReader,
    id: &str,
    status: Option<&str>,
    sequence: Option<i64>,
    made: Option<&str>,
) -> StandInReader {
    let mut properties = props! {"name" => id};
    if let Some(status) = status {
        properties.insert("status".into(), Value::from(status));
    }
    if let Some(sequence) = sequence {
        properties.insert("sequence".into(), Value::from(sequence));
    }
    design
        .with_record(record::DESIGN_EPOCH, id, properties)
        .with_stamps(
            record::DESIGN_EPOCH,
            id,
            Stamps {
                created: made.map(str::to_string),
                changed: None,
                words: None,
                answered: None,
                origin: StampOrigin::Written,
            },
        )
}

/// This design with one more open increment.
fn open(
    design: StandInReader,
    id: &str,
    sequence: Option<i64>,
    made: Option<&str>,
) -> StandInReader {
    epoch(design, id, Some("planned"), sequence, made)
}

/// This design with a question of this status scheduled for the increment: `asked` is unfinished work, `answered`
/// is delivered, and `withdrawn` needs no answer.
fn step(design: StandInReader, question: &str, status: &str, increment: &str) -> StandInReader {
    design
        .with_record(
            record::QUESTION,
            question,
            props! {"name" => question, "status" => status},
        )
        .with_link(link::SCHEDULED_FOR, question, increment, Properties::new())
}

fn linked(design: StandInReader, link_type: &str, from: &str, to: &str) -> StandInReader {
    design.with_link(link_type, from, to, Properties::new())
}

fn current_of(design: &StandInReader) -> Option<String> {
    current(design, None, None).unwrap().current
}

fn ids(of: &[&str]) -> BTreeSet<String> {
    of.iter().map(|id| id.to_string()).collect()
}

fn open_ones(design: &StandInReader) -> Vec<Open> {
    current(design, None, None).unwrap().open
}

// =================================================================================================================
// Which increment is current
// =================================================================================================================

#[test]
fn a_design_with_no_open_increment_has_none_and_is_asked_once_of_the_index() {
    // No epoch at all; then epochs that arrived, were closed, or state no status, which reads as arrived.
    let none = StandInReader::new().with_record(
        record::REQUIREMENT,
        "req:a",
        props! {"name" => "A requirement"},
    );
    let mut closed = epoch(
        StandInReader::new(),
        "epoch:done",
        Some("arrived"),
        Some(1),
        None,
    );
    closed = epoch(closed, "epoch:put-off", Some("deferred"), Some(2), None);
    closed = epoch(closed, "epoch:unstated", None, Some(3), None);
    closed = step(closed, "q:left", "asked", "epoch:put-off");
    for design in [none, closed] {
        assert_eq!(current(&design, None, None).unwrap(), Current::default());
        assert_eq!(design.counter().get(ReadKind::RecordsByProperty), 1);
        assert_eq!(design.counter().total(), 1, "one ask, which finds nothing");
    }
}

#[test]
fn an_open_increment_with_no_steps_or_with_none_unfinished_is_passed_over() {
    let mut design = open(StandInReader::new(), "epoch:empty", Some(1), None);
    design = open(design, "epoch:done", Some(2), None);
    design = step(design, "q:answered", "answered", "epoch:done");
    design = step(design, "q:withdrawn", "withdrawn", "epoch:done");
    // Open increments, and none with unfinished work: none is current, and the open ones are still named.
    let found = current(&design, None, None).unwrap();
    assert_eq!(found.current, None);
    assert!(!found.by_session);
    assert_eq!(
        found
            .open
            .iter()
            .map(|o| o.epoch_id.as_str())
            .collect::<Vec<_>>(),
        ["epoch:done", "epoch:empty"],
        "the open increments, in order of id"
    );
    // A third one, last in the line, with one step still to do: the two before it are passed over.
    design = open(design, "epoch:to-do", Some(3), None);
    design = step(design, "q:asked", "asked", "epoch:to-do");
    assert_eq!(current_of(&design).as_deref(), Some("epoch:to-do"));
}

#[test]
fn one_open_increment_is_read_without_its_time_or_its_links() {
    let mut design = open(StandInReader::new(), "epoch:only", None, Some(YESTERDAY));
    design = step(design, "q:asked", "asked", "epoch:only");
    assert_eq!(current_of(&design).as_deref(), Some("epoch:only"));
    assert_eq!(design.counter().get(ReadKind::Stamps), 0, "no line to make");
    assert_eq!(
        design.counter().get(ReadKind::LinksOut),
        1,
        "only the unfinished step's own schedule links, which say it is still pointed here"
    );
}

/// Two open increments, each with a step still to do: the one planned later was made a month ago, and the one that
/// is to come first was made last week.
fn made_against_the_line() -> StandInReader {
    let mut design = open(
        StandInReader::new(),
        "epoch:b-later",
        None,
        Some(A_MONTH_AGO),
    );
    design = open(design, "epoch:a-sooner", None, Some(LAST_WEEK));
    design = step(design, "q:later", "asked", "epoch:b-later");
    step(design, "q:sooner", "asked", "epoch:a-sooner")
}

#[test]
fn precedes_puts_an_increment_made_last_week_before_one_made_a_month_ago() {
    // With nothing but the order of making, the one made first is first: `loop_status`' order.
    assert_eq!(
        current_of(&made_against_the_line()).as_deref(),
        Some("epoch:b-later")
    );
    // A PRECEDES link from the one made last week puts it first.
    let direct = linked(
        made_against_the_line(),
        link::PRECEDES,
        "epoch:a-sooner",
        "epoch:b-later",
    );
    assert_eq!(current_of(&direct).as_deref(), Some("epoch:a-sooner"));
    // So does a chain through epochs that are not open: one that arrived, and one that states no status.
    let mut chain = epoch(
        made_against_the_line(),
        "epoch:between",
        Some("arrived"),
        None,
        Some(YESTERDAY),
    );
    chain = epoch(chain, "epoch:between-too", None, None, None);
    chain = linked(chain, link::PRECEDES, "epoch:a-sooner", "epoch:between");
    chain = linked(chain, link::PRECEDES, "epoch:between", "epoch:between-too");
    chain = linked(chain, link::PRECEDES, "epoch:between-too", "epoch:b-later");
    assert_eq!(current_of(&chain).as_deref(), Some("epoch:a-sooner"));
    // The links out of each epoch reached are asked once: two open increments and the two between them, and the
    // one link out of the current increment's unfinished step.
    assert_eq!(chain.counter().get(ReadKind::LinksOut), 4 + 1);
    assert_eq!(chain.counter().get(ReadKind::Stamps), 2);
    // PRECEDES wins over `sequence` too.
    let mut numbered = open(
        StandInReader::new(),
        "epoch:b-later",
        Some(1),
        Some(A_MONTH_AGO),
    );
    numbered = open(numbered, "epoch:a-sooner", Some(9), Some(LAST_WEEK));
    numbered = step(numbered, "q:later", "asked", "epoch:b-later");
    numbered = step(numbered, "q:sooner", "asked", "epoch:a-sooner");
    assert_eq!(current_of(&numbered).as_deref(), Some("epoch:b-later"));
    let numbered = linked(numbered, link::PRECEDES, "epoch:a-sooner", "epoch:b-later");
    assert_eq!(current_of(&numbered).as_deref(), Some("epoch:a-sooner"));
}

#[test]
fn where_precedes_does_not_order_two_the_lower_sequence_is_first_and_one_with_none_is_last() {
    let mut design = open(
        StandInReader::new(),
        "epoch:first-made",
        Some(40),
        Some(A_MONTH_AGO),
    );
    design = open(design, "epoch:made-later", Some(30), Some(LAST_WEEK));
    design = open(design, "epoch:no-number", None, None);
    for (question, increment) in [
        ("q:1", "epoch:first-made"),
        ("q:2", "epoch:made-later"),
        ("q:3", "epoch:no-number"),
    ] {
        design = step(design, question, "asked", increment);
    }
    assert_eq!(current_of(&design).as_deref(), Some("epoch:made-later"));
    // With the lowest one's step answered, the next by `sequence`; then the one with none, last.
    let design = step(design, "q:2", "answered", "epoch:made-later");
    assert_eq!(current_of(&design).as_deref(), Some("epoch:first-made"));
    let design = step(design, "q:1", "answered", "epoch:first-made");
    assert_eq!(current_of(&design).as_deref(), Some("epoch:no-number"));
}

#[test]
fn where_sequence_does_not_order_two_they_stand_by_when_each_was_made_and_then_by_id() {
    let build = |made_a: Option<&str>, made_b: Option<&str>| {
        let mut design = open(StandInReader::new(), "epoch:a", Some(5), made_a);
        design = open(design, "epoch:b", Some(5), made_b);
        design = step(design, "q:a", "asked", "epoch:a");
        step(design, "q:b", "asked", "epoch:b")
    };
    assert_eq!(
        current_of(&build(Some(LAST_WEEK), Some(A_MONTH_AGO))).as_deref(),
        Some("epoch:b"),
        "the one made first"
    );
    assert_eq!(
        current_of(&build(Some(A_MONTH_AGO), None)).as_deref(),
        Some("epoch:b"),
        "one with no time recorded is before every one that has one"
    );
    assert_eq!(
        current_of(&build(Some(LAST_WEEK), Some(LAST_WEEK))).as_deref(),
        Some("epoch:a"),
        "made in the same moment, by id"
    );
}

#[test]
fn a_circle_of_precedes_is_placed_by_sequence_and_making_and_nothing_fails() {
    let mut design = open(StandInReader::new(), "epoch:a", Some(3), Some(A_MONTH_AGO));
    design = open(design, "epoch:b", Some(2), Some(LAST_WEEK));
    design = open(design, "epoch:c", Some(1), Some(YESTERDAY));
    for (from, to) in [
        ("epoch:a", "epoch:b"),
        ("epoch:b", "epoch:c"),
        ("epoch:c", "epoch:a"),
        // An epoch that precedes itself changes nothing.
        ("epoch:b", "epoch:b"),
    ] {
        design = linked(design, link::PRECEDES, from, to);
    }
    for (question, increment) in [("q:a", "epoch:a"), ("q:b", "epoch:b"), ("q:c", "epoch:c")] {
        design = step(design, question, "asked", increment);
    }
    assert_eq!(current_of(&design).as_deref(), Some("epoch:c"));
    let design = step(design, "q:c", "answered", "epoch:c");
    assert_eq!(current_of(&design).as_deref(), Some("epoch:b"));
    // One apart from the circle, with the highest `sequence`, is still placed before it: nothing unplaced comes
    // before it.
    let mut apart = open(design, "epoch:apart", Some(9), None);
    apart = step(apart, "q:apart", "asked", "epoch:apart");
    assert_eq!(current_of(&apart).as_deref(), Some("epoch:apart"));
}

#[test]
fn what_a_session_said_is_taken_while_it_is_open_whatever_it_holds() {
    let mut design = open(StandInReader::new(), "epoch:first", Some(1), None);
    design = open(design, "epoch:empty", Some(2), None);
    design = step(design, "q:asked", "asked", "epoch:first");
    // Sent on this call: taken, though it holds no steps, and neither the line nor any plan is read.
    let before = design.counter().total();
    let found = current(&design, Some("epoch:empty"), None).unwrap();
    assert_eq!(found.current.as_deref(), Some("epoch:empty"));
    assert!(found.by_session);
    assert_eq!((found.sent_not_open, found.held_not_open), (None, None));
    assert_eq!(
        design.counter().total() - before,
        1 + 2,
        "the one ask of the index, and whether each of the two it finds was withdrawn"
    );
    // Held by the session from an earlier call: the same.
    let found = current(&design, None, Some("epoch:empty")).unwrap();
    assert_eq!(found.current.as_deref(), Some("epoch:empty"));
    assert!(found.by_session);
    // What this call sends goes before what the session held.
    let found = current(&design, Some("epoch:first"), Some("epoch:empty")).unwrap();
    assert_eq!(found.current.as_deref(), Some("epoch:first"));
    assert!(found.by_session);
}

#[test]
fn an_id_that_is_not_an_open_increment_is_said_gone_or_by_the_status_it_reads() {
    let mut design = open(StandInReader::new(), "epoch:first", Some(1), None);
    design = step(design, "q:asked", "asked", "epoch:first");
    design = epoch(design, "epoch:put-off", Some("deferred"), Some(2), None);
    design = epoch(design, "epoch:unstated", None, Some(3), None);
    // Sent, and no epoch holds it: not taken, and the current increment is worked out.
    let found = current(&design, Some("epoch:nowhere"), None).unwrap();
    assert_eq!(found.sent_not_open, Some(NotOpen::Gone));
    assert_eq!(found.held_not_open, None);
    assert_eq!(found.current.as_deref(), Some("epoch:first"));
    assert!(!found.by_session);
    // Sent, and closed; an epoch that states no status reads `arrived`.
    let found = current(&design, Some("epoch:put-off"), None).unwrap();
    assert_eq!(found.sent_not_open, Some(NotOpen::Reads("deferred".into())));
    let found = current(&design, Some("epoch:unstated"), None).unwrap();
    assert_eq!(found.sent_not_open, Some(NotOpen::Reads("arrived".into())));
    // Sent and not open, while the session holds one that is: the session's stands.
    let mut both = open(design, "epoch:second", Some(2), None);
    let found = current(&both, Some("epoch:nowhere"), Some("epoch:second")).unwrap();
    assert_eq!(found.sent_not_open, Some(NotOpen::Gone));
    assert_eq!(found.held_not_open, None);
    assert_eq!(found.current.as_deref(), Some("epoch:second"));
    assert!(found.by_session);
    // Held by the session, and since closed or gone: said, and the current increment is worked out.
    both = epoch(both, "epoch:second", Some("dropped"), Some(2), None);
    let found = current(&both, None, Some("epoch:second")).unwrap();
    assert_eq!(found.held_not_open, Some(NotOpen::Reads("dropped".into())));
    assert_eq!(found.current.as_deref(), Some("epoch:first"));
    assert!(!found.by_session);
    let found = current(&both, None, Some("epoch:deleted")).unwrap();
    assert_eq!(found.held_not_open, Some(NotOpen::Gone));
    // On a design with no open increment, what was said is still answered for.
    let closed = epoch(
        StandInReader::new(),
        "epoch:done",
        Some("arrived"),
        None,
        None,
    );
    let found = current(&closed, Some("epoch:done"), None).unwrap();
    assert!(found.open.is_empty());
    assert_eq!(found.current, None);
    assert_eq!(found.sent_not_open, Some(NotOpen::Reads("arrived".into())));
}

#[test]
fn a_long_name_is_cut_as_loop_status_cuts_it() {
    let long = "word ".repeat(30);
    let design = StandInReader::new().with_record(
        record::DESIGN_EPOCH,
        "epoch:long",
        props! {"name" => long.as_str(), "status" => "planned"},
    );
    let design = open(design, "epoch:nameless", None, None).with_record(
        record::DESIGN_EPOCH,
        "epoch:nameless",
        props! {"status" => "planned"},
    );
    let found = open_ones(&design);
    assert_eq!(found[0].epoch_id, "epoch:long");
    assert!(found[0].name_cut);
    assert!(found[0].name.ends_with('…'));
    assert!(found[0].name.chars().count() <= 77);
    assert_eq!((found[1].name.as_str(), found[1].name_cut), ("", false));
}

// =================================================================================================================
// Which open increments a write touched
// =================================================================================================================

/// One open increment with a requirement and a capability scheduled for it, a second open one with a question, and
/// what delivers them: a capability that satisfies the requirement, files and checks of both capabilities, and a
/// part the scheduled capability is allocated to. Beside them, an epoch that arrived and a release, each with
/// something scheduled, and records tied to nothing.
fn built() -> StandInReader {
    let mut design = open(StandInReader::new(), "epoch:now", Some(1), None);
    design = open(design, "epoch:next", Some(2), None);
    design = epoch(design, "epoch:past", Some("arrived"), Some(0), None);
    for (link_type, from, to) in [
        (link::SCHEDULED_FOR, "req:kept", "epoch:now"),
        (link::SCHEDULED_FOR, "cap:stores", "epoch:now"),
        (link::SCHEDULED_FOR, "q:which", "epoch:next"),
        (link::SCHEDULED_FOR, "req:old", "epoch:past"),
        (link::SCHEDULED_FOR, "req:shipped", "rel:1"),
        (link::SATISFIES, "cap:keeps", "req:kept"),
        (link::SATISFIES, "cap:ships", "req:shipped"),
        (link::REALIZES, "art:stores", "cap:stores"),
        (link::REALIZES, "art:keeps", "cap:keeps"),
        (link::REALIZES, "art:part", "comp:part"),
        (link::VERIFIES, "ver:stores", "cap:stores"),
        (link::VERIFIES, "ver:keeps", "cap:keeps"),
        (link::VERIFIES, "ver:kept", "req:kept"),
        (link::ALLOCATED_TO, "cap:stores", "comp:part"),
        (link::DEPENDS_ON, "req:apart", "req:kept"),
    ] {
        design = linked(design, link_type, from, to);
    }
    design
}

fn touched_by(design: &StandInReader, written: &[&str]) -> Vec<String> {
    changed_by(design, written, &[])
}

/// What a write touched whose list of changes names `written`, `events` of them change events.
fn changed_by(design: &StandInReader, written: &[&str], events: &[&str]) -> Vec<String> {
    touched(design, &ids(written), &ids(events), &open_ones(design))
        .unwrap()
        .into_iter()
        .collect()
}

#[test]
fn a_write_touches_an_increment_by_its_record_what_is_scheduled_for_it_and_what_delivers_that() {
    let design = built();
    let now = ["epoch:now".to_string()];
    for written in [
        // The increment's own record; an item scheduled for it.
        "epoch:now",
        "req:kept",
        "cap:stores",
        // A file that realizes a scheduled item, and a check that verifies one.
        "art:stores",
        "ver:stores",
        "ver:kept",
        // A capability that satisfies a scheduled requirement, and that capability's file and check.
        "cap:keeps",
        "art:keeps",
        "ver:keeps",
    ] {
        assert_eq!(touched_by(&design, &[written]), now, "{written}");
    }
    assert_eq!(touched_by(&design, &["q:which"]), ["epoch:next"]);
    for written in [
        // Scheduled for an epoch that arrived, or for a release; an epoch that is not open.
        "req:old",
        "req:shipped",
        "cap:ships",
        "epoch:past",
        // The part a scheduled capability is allocated to, and its file: not followed.
        "comp:part",
        "art:part",
        // A record that only depends on a scheduled one, one tied to nothing, and one the design does not hold.
        "req:apart",
        "req:nothing",
        "req:deleted",
    ] {
        assert!(touched_by(&design, &[written]).is_empty(), "{written}");
    }
    // Several ids, several increments: each once, in order of id.
    assert_eq!(
        touched_by(
            &design,
            &["req:apart", "q:which", "art:keeps", "req:kept", "epoch:now"]
        ),
        ["epoch:next", "epoch:now"]
    );
    // With no open increment to touch, nothing is read.
    let before = design.counter().total();
    assert!(
        touched(&design, &ids(&["req:kept"]), &ids(&[]), &[])
            .unwrap()
            .is_empty()
    );
    assert_eq!(design.counter().total(), before);
}

#[test]
fn what_touching_reads_is_the_links_out_of_what_was_written_and_never_a_plan() {
    let design = built();
    let open = open_ones(&design);
    let asks = |written: &[&str]| -> (u64, u64) {
        let (out, all) = (
            design.counter().get(ReadKind::LinksOut),
            design.counter().total(),
        );
        touched(&design, &ids(written), &ids(&[]), &open).unwrap();
        (
            design.counter().get(ReadKind::LinksOut) - out,
            design.counter().total() - all,
        )
    };
    // A record tied to nothing: its links of four types, and nothing else.
    assert_eq!(asks(&["req:nothing"]), (4, 4));
    // A scheduled requirement: the same four.
    assert_eq!(asks(&["req:kept"]), (4, 4));
    // A capability that satisfies a requirement: one more, for the requirement's schedule.
    assert_eq!(asks(&["cap:keeps"]), (5, 5));
    // A file that realizes such a capability: its four, two for the capability and one for the requirement.
    assert_eq!(asks(&["art:keeps"]), (7, 7));
    // An increment's own record is found with no read, and once every open increment is touched nothing more is
    // read: here both are named, and then one increment alone is touched by the first record read.
    assert_eq!(asks(&["epoch:next", "epoch:now", "req:nothing"]), (0, 0));
    let before = design.counter().total();
    let now_alone: Vec<Open> = open
        .iter()
        .filter(|o| o.epoch_id == "epoch:now")
        .cloned()
        .collect();
    assert_eq!(
        touched(
            &design,
            &ids(&["art:stores", "req:nothing"]),
            &ids(&[]),
            &now_alone
        )
        .unwrap()
        .len(),
        1
    );
    assert_eq!(
        design.counter().total() - before,
        6,
        "the file's four, and two for its capability"
    );
    // Two files of one capability read the capability's links once.
    let two = linked(built(), link::REALIZES, "art:keeps-too", "cap:keeps");
    let open = open_ones(&two);
    let before = two.counter().get(ReadKind::LinksOut);
    touched(
        &two,
        &ids(&["art:keeps", "art:keeps-too"]),
        &ids(&[]),
        &open,
    )
    .unwrap();
    assert_eq!(
        two.counter().get(ReadKind::LinksOut) - before,
        4 + 4 + 2 + 1
    );
}

// =================================================================================================================
// A change event reaches what it changed
// =================================================================================================================

/// `built()` with recorded changes, each drawn CHANGED to what it changed: one to a scheduled requirement and to a
/// record tied to nothing; one to a file of a capability that satisfies that requirement and to the second
/// increment's question; one to a record tied to nothing; one to the second increment's own record; and one that
/// changed nothing and answers a finding about a scheduled requirement.
fn with_changes() -> StandInReader {
    let mut design = built();
    for (from, to) in [
        ("chg:kept", "req:kept"),
        ("chg:kept", "req:nothing"),
        ("chg:both", "art:keeps"),
        ("chg:both", "q:which"),
        ("chg:apart", "req:nothing"),
        ("chg:plan", "epoch:next"),
    ] {
        design = linked(design, link::CHANGED, from, to);
    }
    linked(design, link::INVALIDATES, "chg:answers", "ver:kept")
}

#[test]
fn a_change_event_is_read_with_every_record_it_is_drawn_changed_to() {
    let design = with_changes();
    // A revise: the write's list names the event's record and nothing the event changed. Read by the list alone,
    // as it was before, it touches nothing; read as a change event, it touches what the change touches.
    assert!(changed_by(&design, &["chg:kept"], &[]).is_empty());
    assert_eq!(
        changed_by(&design, &["chg:kept"], &["chg:kept"]),
        ["epoch:now"]
    );
    // Through a file that delivers a scheduled item, and through an item of another open increment: both.
    assert_eq!(
        changed_by(&design, &["chg:both"], &["chg:both"]),
        ["epoch:next", "epoch:now"]
    );
    // Drawn to an increment's own record.
    assert_eq!(
        changed_by(&design, &["chg:plan"], &["chg:plan"]),
        ["epoch:next"]
    );
    // A change to a record tied to nothing touches nothing.
    assert!(changed_by(&design, &["chg:apart"], &["chg:apart"]).is_empty());
    // The first recording, whose list names the event and both ends of each link it drew, reads the same.
    assert_eq!(
        changed_by(
            &design,
            &["chg:kept", "req:kept", "req:nothing"],
            &["chg:kept"]
        ),
        ["epoch:now"]
    );
    // A revise that draws one more link, here to the record tied to nothing: the list names the event by the
    // link's first end and that one record, and the reading is still of everything the change is drawn to.
    assert_eq!(
        changed_by(&design, &["chg:kept", "req:nothing"], &["chg:kept"]),
        ["epoch:now"]
    );
    // The findings a change answers are not followed from the event.
    assert!(changed_by(&design, &["chg:answers"], &["chg:answers"]).is_empty());
    // An id handed as a change event that no record holds, as one the write deleted, has no link to follow.
    assert!(changed_by(&design, &["chg:gone"], &["chg:gone"]).is_empty());
}

#[test]
fn what_a_change_event_costs_is_one_ask_and_the_reading_of_each_record_it_reached() {
    let design = with_changes();
    let open = open_ones(&design);
    let asks = |written: &[&str], events: &[&str]| -> (u64, u64) {
        let (out, all) = (
            design.counter().get(ReadKind::LinksOut),
            design.counter().total(),
        );
        touched(&design, &ids(written), &ids(events), &open).unwrap();
        (
            design.counter().get(ReadKind::LinksOut) - out,
            design.counter().total() - all,
        )
    };
    // The first recording of a change to one record: the event's four and the record's four, as before, and the
    // one ask for the event's CHANGED links. The record it ends at is among the ids, and is not read twice.
    assert_eq!(asks(&["chg:apart", "req:nothing"], &[]), (8, 8));
    assert_eq!(asks(&["chg:apart", "req:nothing"], &["chg:apart"]), (9, 9));
    // A revise of it: the one ask, the event's four, and the four of the record reached.
    assert_eq!(asks(&["chg:apart"], &["chg:apart"]), (9, 9));
    // A record two events are drawn to is read once: two asks, the two events and the two records reached.
    assert_eq!(
        asks(&["chg:apart", "chg:kept"], &["chg:apart", "chg:kept"]),
        (2 + 4 * 4, 2 + 4 * 4)
    );
    // Once every open increment is touched by its own record, no event is asked for its links.
    assert_eq!(
        asks(&["chg:kept", "epoch:next", "epoch:now"], &["chg:kept"]),
        (0, 0)
    );
    // An event drawn to an increment's own record: the one ask finds it, and with one open increment that is all.
    let next_alone: Vec<Open> = open
        .iter()
        .filter(|o| o.epoch_id == "epoch:next")
        .cloned()
        .collect();
    let before = design.counter().total();
    assert_eq!(
        touched(
            &design,
            &ids(&["chg:plan"]),
            &ids(&["chg:plan"]),
            &next_alone
        )
        .unwrap()
        .len(),
        1
    );
    assert_eq!(design.counter().total() - before, 1);
    // With no open increment, nothing is read, change event or not.
    let before = design.counter().total();
    assert!(
        touched(&design, &ids(&["chg:kept"]), &ids(&["chg:kept"]), &[])
            .unwrap()
            .is_empty()
    );
    assert_eq!(design.counter().total(), before);
}
