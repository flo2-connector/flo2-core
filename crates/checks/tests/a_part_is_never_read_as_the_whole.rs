//! A part is never read as the whole, on stand-ins (the owner's word of 2026-12-23; interface 6, section 3; interface
//! 10, section 8; detailed design 7, "What a link covers"): what a SATISFIES link says of how much it covers, what
//! several functions are together, what a split leaves unsaid, and what a check did not show, each read by every report
//! that says what is delivered. The reports are asked of one design and must agree on every row of the table.

use checks::reports::arrival::{ScheduleOutcome, arrival_delta, unfinished_items};
use checks::reports::closure::{ClosureHole, closure_report};
use checks::reports::graph_report::{graph_report, markdown};
use checks::reports::loop_status::open_increments;
use checks::reports::said_of_delivery::{in_the_design, of_these, together_answer};
use checks::{FindingName, Until, run_checks};
use graph::stand_in::StandInReader;
use graph::{Reader, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

const REQ: &str = "req:whole";

/// How a requirement must read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reads {
    Delivered,
    NotSaid,
    InPart,
    Not,
}
use Reads::{Delivered, InPart, Not, NotSaid};

/// A function and how it stands: its name, what its link says, whether it is built and checked.
type Function = (&'static str, Option<&'static str>, bool);

fn with(d: StandInReader, t: &str, from: &str, to: &str) -> StandInReader {
    d.with_link(t, from, to, props! {})
}

fn requirement(d: StandInReader, id: &str) -> StandInReader {
    d.with_record(
        record::REQUIREMENT,
        id,
        props! {"name" => format!("The need {id}"), "status" => "accepted"},
    )
}

/// `d` with these functions satisfying `req`.
fn satisfied(mut d: StandInReader, req: &str, functions: &[Function]) -> StandInReader {
    for (name, says, done) in functions {
        let id = format!("cap:{name}");
        d = d.with_record(record::CAPABILITY, &id, props! {"name" => name.to_string()});
        d = match says {
            Some(says) => d.with_link(link::SATISFIES, &id, req, props! {"coverage" => *says}),
            None => d.with_link(link::SATISFIES, &id, req, props! {}),
        };
        if *done {
            let (art, ver) = (format!("art:{name}"), format!("ver:{name}"));
            d = d
                .with_record(record::ARTIFACT, &art, props! {"name" => name.to_string()})
                .with_record(
                    record::VERIFICATION,
                    &ver,
                    props! {"name" => name.to_string(), "status" => "passing"},
                );
            d = with(d, link::REALIZES, &art, &id);
            d = with(d, link::VERIFIES, &ver, &id);
        }
    }
    d
}

/// A design with one open increment, the requirement scheduled for it, and these functions.
fn design(functions: &[Function]) -> StandInReader {
    let d = StandInReader::new()
        .with_record(
            record::DESIGN_EPOCH,
            "epoch:one",
            props! {"name" => "One", "status" => "planned"},
        )
        .with_record(record::PROJECT, "proj:p", props! {"name" => "P"});
    let d = with(requirement(d, REQ), link::SCHEDULED_FOR, REQ, "epoch:one");
    satisfied(d, REQ, functions)
}

fn kept(d: &StandInReader) -> StandInKept<'_> {
    StandInKept::over(d)
        .with_withdrawn_by(kinds::common::definitions::view_definitions().withdrawn)
        .with_network(kinds::common::definitions::network_definition())
}

/// How every report reads the requirement, each held to the others.
fn reads(d: &StandInReader, at: &str) -> Reads {
    let kept = kept(d);
    let said = in_the_design(d, &kept, Until::none()).unwrap();
    let named = |rows: &[checks::reports::said_of_delivery::Asked]| {
        rows.iter().any(|row| row.requirement == REQ)
    };
    let not_said = named(&said.not_said) || said.not_said_through_pieces.contains(REQ);
    let in_part = named(&said.in_part) || said.in_part_through_pieces.contains(REQ);
    let arrival = arrival_delta(d, record::DESIGN_EPOCH, "epoch:one").unwrap();
    let delivered = arrival.items[0].outcome == ScheduleOutcome::Delivered;
    let how = match (delivered, not_said, in_part) {
        (true, false, false) => Delivered,
        (false, true, false) => NotSaid,
        (false, false, true) => InPart,
        (false, false, false) => Not,
        other => panic!("{at}: {other:?}"),
    };

    let unfinished = unfinished_items(d, "epoch:one").unwrap();
    assert_eq!(unfinished.items.is_empty(), delivered, "{at}: a close");
    assert_eq!(
        unfinished.not_said == [REQ],
        how == NotSaid,
        "{at}: a close"
    );

    let open = open_increments(d).unwrap();
    let row = &open.increments[0];
    assert_eq!(
        (row.delivered, row.not_said, row.in_part),
        (
            usize::from(delivered),
            usize::from(how == NotSaid),
            usize::from(how == InPart)
        ),
        "{at}: the open increment"
    );
    assert_eq!(
        row.signals.contains(&"done_but_not_closed"),
        delivered,
        "{at}: done but not closed"
    );

    let report = graph_report(d, &kept).unwrap();
    let line = report.delivery.unwrap();
    let whole = d
        .record(record::REQUIREMENT, "req:a-piece")
        .unwrap()
        .is_none();
    if whole {
        assert_eq!(
            (line.delivered, line.not_said, line.in_part),
            (row.delivered, row.not_said, row.in_part),
            "{at}: graph_report"
        );
    }

    let closure = closure_report(d, &kept).unwrap();
    let why = closure.legs[0]
        .worst
        .as_ref()
        .map(|hole: &ClosureHole| hole.why.clone());
    if whole {
        match how {
            Delivered => assert_eq!(why, None, "{at}: closure_report"),
            _ => {
                let why = why.expect("a hole");
                let says = [
                    ("is not said to be covered", NotSaid),
                    ("is covered in part", InPart),
                    ("has no capability that is built and currently checked", Not),
                ];
                for (words, of) in says {
                    assert_eq!(why.contains(words), how == of, "{at}: {why}");
                }
            }
        }
    }
    how
}

/// What each link says decides, whatever else is linked: only one said to cover all of it, built and checked, delivers.
#[test]
fn what_the_links_say_is_what_every_report_reads() {
    let table: [(&[Function], Reads); 16] = [
        (&[], Not),
        (&[("a", Some("full"), true)], Delivered),
        (&[("a", Some("full"), false)], Not),
        (&[("a", None, true)], NotSaid),
        // Nothing is built: the answer would change nothing yet, so nothing is asked.
        (&[("a", None, false)], Not),
        (&[("a", Some("partial"), true)], InPart),
        (&[("a", Some("partial"), false)], Not),
        (&[("a", Some("planned"), true)], Not),
        // One that covers all of it is enough, whatever another says or does not.
        (&[("a", Some("full"), true), ("b", None, true)], Delivered),
        (
            &[("a", Some("full"), true), ("b", Some("partial"), false)],
            Delivered,
        ),
        (&[("a", Some("full"), true), ("b", None, false)], Delivered),
        // One that is to cover all of it and is not built: the one that does not say may be all of it already; the one
        // that says a part is not, and the rest has its place.
        (&[("a", Some("full"), false), ("b", None, true)], NotSaid),
        (
            &[("a", Some("full"), false), ("b", Some("partial"), true)],
            Not,
        ),
        // Two parts are not all of it because there are two.
        (
            &[("a", Some("partial"), true), ("b", Some("partial"), true)],
            InPart,
        ),
        (&[("a", Some("partial"), true), ("b", None, true)], NotSaid),
        (
            &[("a", Some("partial"), true), ("b", Some("planned"), false)],
            InPart,
        ),
    ];
    for (functions, expected) in table {
        let at = format!("{functions:?}");
        assert_eq!(reads(&design(functions), &at), expected, "{at}");
    }
}

/// The question is one for each requirement, however many links it is about, and the links that decide nothing yet are
/// counted.
#[test]
fn the_question_is_one_a_requirement_and_every_silent_link_is_counted() {
    let d = design(&[("a", None, true), ("b", None, true), ("c", None, false)]);
    let said = in_the_design(&d, &kept(&d), Until::none()).unwrap();
    assert_eq!(said.not_said.len(), 1);
    let asked = &said.not_said[0];
    let functions: Vec<(&str, bool)> = asked
        .functions
        .iter()
        .map(|f| (f.id.as_str(), f.built_and_checked))
        .collect();
    assert_eq!(
        functions,
        [("cap:a", true), ("cap:b", true), ("cap:c", false)]
    );
    assert_eq!(
        (
            said.links_saying_nothing,
            said.links_from_functions_not_done
        ),
        (3, 1)
    );
    // Nothing built: nothing asked, and the link is still counted.
    let d = design(&[("a", None, false)]);
    let said = in_the_design(&d, &kept(&d), Until::none()).unwrap();
    assert!(said.not_said.is_empty() && !said.is_empty());
    assert_eq!(
        (
            said.links_saying_nothing,
            said.links_from_functions_not_done
        ),
        (1, 1)
    );
    // Said everywhere: nothing at all.
    let d = design(&[("a", Some("full"), true), ("b", Some("partial"), true)]);
    assert!(
        in_the_design(&d, &kept(&d), Until::none())
            .unwrap()
            .is_empty()
    );
}

/// Several functions that are each a part are all of it once a person has said so, under the id the row gives, and only
/// those functions and only when each is built and checked.
#[test]
fn several_parts_are_the_whole_when_somebody_says_so_of_those_and_no_others() {
    let two: [Function; 2] = [("a", Some("partial"), true), ("b", None, true)];
    let answered = |functions: &[Function], status: &str| {
        let asked = of_these(&design(&two), [REQ]).unwrap().not_said.remove(0);
        let id = asked.together_id.replace("gap:", "decision:ack:");
        design(functions).with_record(
            record::DECISION,
            &id,
            props! {"name" => "Reviewed", "status" => status, "rationale" => "Together they are all of it."},
        )
    };
    assert_eq!(reads(&answered(&two, "accepted"), "said"), Delivered);
    assert_eq!(reads(&answered(&two, "superseded"), "taken back"), NotSaid);
    // One of the two is no longer built: neither delivered nor asked about again.
    let mut undone = two;
    undone[1].2 = false;
    assert_eq!(reads(&answered(&undone, "accepted"), "one undone"), Not);
    // Another function drawn to it: the answer was about two, so it is asked again.
    let three = [two[0], two[1], ("c", Some("partial"), true)];
    assert_eq!(reads(&answered(&three, "accepted"), "a third"), NotSaid);

    // The answer is recognised by its id, among the records it names.
    let d = design(&two);
    let id = of_these(&d, [REQ]).unwrap().not_said.remove(0).together_id;
    let affected = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(
        together_answer(&d, &id, &affected(&["cap:a", REQ])).unwrap(),
        Some((REQ.to_string(), affected(&["cap:a", "cap:b"])))
    );
    assert_eq!(
        together_answer(&d, &id, &affected(&["cap:a"])).unwrap(),
        None
    );
    assert_eq!(
        together_answer(&d, "gap:0000000000000000", &affected(&[REQ])).unwrap(),
        None
    );
}

/// A requirement split into others stands as they do, and is asked about through the piece that does not say.
#[test]
fn a_split_stands_as_its_pieces_do_and_the_question_is_the_pieces() {
    let split = |one: Function, other: Function| {
        let mut d = design(&[]);
        for (piece, function) in [("req:a-piece", one), ("req:b-piece", other)] {
            d = satisfied(requirement(d, piece), piece, &[function]);
            d = with(d, link::DECOMPOSES, piece, REQ);
        }
        d
    };
    let full = ("a", Some("full"), true);
    for (other, expected) in [
        (("b", Some("full"), true), Delivered),
        (("b", None, true), NotSaid),
        (("b", Some("partial"), true), InPart),
        (("b", None, false), Not),
    ] {
        let d = split(full, other);
        let at = format!("a split with {other:?}");
        assert_eq!(reads(&d, &at), expected, "{at}");
        // The check on a split says it reads delivered exactly when it does.
        let found = run_checks(
            &d,
            &kept(&d),
            checks::gaps::ALL,
            Until::none(),
            "detect_gaps",
        )
        .unwrap();
        let split = found
            .findings
            .iter()
            .find(|f| f.gap_source == FindingName::DecompositionCoverage)
            .expect("nothing has checked that the pieces cover it");
        assert_eq!(
            split.title.contains("already reports delivered"),
            expected == Delivered,
            "{at}: {}",
            split.title
        );
    }
    let said = of_these(&split(full, ("b", None, true)), [REQ]).unwrap();
    let asked: Vec<&str> = said
        .not_said
        .iter()
        .map(|a| a.requirement.as_str())
        .collect();
    assert_eq!(asked, ["req:b-piece"], "the question is about the piece");
    assert_eq!(
        said.not_said_through_pieces.iter().collect::<Vec<_>>(),
        [REQ]
    );
    // One piece in part and one not said: a part is owed whatever the answer is.
    let d = split(("a", None, true), ("b", Some("partial"), true));
    assert_eq!(reads(&d, "one of each"), InPart);
}

/// What a passing check did not show is said of every requirement that reads delivered on it: through the function,
/// through the part it is allocated to when the function has no check of its own, and through a piece.
#[test]
fn what_a_check_did_not_show_is_said_of_what_rests_on_it() {
    let less = |d: StandInReader, id: &str, status: &str| {
        d.with_record(
            record::VERIFICATION,
            id,
            props! {"name" => "The trial", "status" => status, "does_not_show" => "Two and three."},
        )
    };
    let on = |d: &StandInReader| -> Vec<(String, Vec<String>)> {
        let said = in_the_design(d, &kept(d), Until::none()).unwrap();
        let rows = said.shows_less.iter();
        rows.map(|l| (l.verification.clone(), l.requirements.clone()))
            .collect()
    };
    let full: [Function; 1] = [("a", Some("full"), true)];
    let d = less(design(&full), "ver:a", "passing");
    assert_eq!(on(&d), [("ver:a".to_string(), vec![REQ.to_string()])]);
    let open = open_increments(&d).unwrap();
    assert_eq!(open.increments[0].on_a_check_that_shows_less, 1);
    assert!(
        open.increments[0]
            .line()
            .contains("of the delivered on a check that says what it did not show"),
        "{}",
        open.increments[0].line()
    );
    let document = markdown(&graph_report(&d, &kept(&d)).unwrap());
    assert!(
        document.contains("**1** of the delivered rest on a check that says what it did not show"),
        "{document}"
    );
    // A check that does not pass makes nothing read delivered, and one that verifies the need alone does not either.
    let d = less(design(&full), "ver:other", "failing");
    assert!(on(&with(d, link::VERIFIES, "ver:other", "cap:a")).is_empty());
    // Through the part, only when the function has none of its own.
    let part = |d: StandInReader| {
        let d = less(
            d.with_record(record::COMPONENT, "cmp:a", props! {"name" => "A"}),
            "ver:part",
            "passing",
        );
        with(
            with(d, link::ALLOCATED_TO, "cap:a", "cmp:a"),
            link::VERIFIES,
            "ver:part",
            "cmp:a",
        )
    };
    assert!(on(&part(design(&full))).is_empty(), "its own check decides");
    let d = part(with(
        design(&[("a", Some("full"), false)]).with_record(
            record::ARTIFACT,
            "art:a",
            props! {"name" => "a"},
        ),
        link::REALIZES,
        "art:a",
        "cap:a",
    ));
    assert_eq!(on(&d), [("ver:part".to_string(), vec![REQ.to_string()])]);
    // Through a piece: the whole says what its piece leaves unshown, and the check is one row.
    let d = satisfied(
        requirement(design(&[]), "req:a-piece"),
        "req:a-piece",
        &full,
    );
    let d = less(
        with(d, link::DECOMPOSES, "req:a-piece", REQ),
        "ver:a",
        "passing",
    );
    let said = of_these(&d, [REQ]).unwrap();
    assert_eq!(said.shows_less.len(), 1);
    assert_eq!(said.shows_less[0].requirements, [REQ]);
    assert_eq!(
        on(&d),
        [(
            "ver:a".to_string(),
            vec!["req:a-piece".to_string(), REQ.to_string()]
        )]
    );
}
