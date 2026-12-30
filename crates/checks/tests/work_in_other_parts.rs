//! A function whose work sits in parts other than its own is asked about until the work moves, the function is given to that
//! part too, or a person says the spread is meant (detailed design 7, "A function whose work sits elsewhere"), on
//! stand-ins: a sailing boat, of drawings and made pieces.

use checks::meant_to_be_in_id;
use checks::reports::work_elsewhere::{WorkElsewhere, work_elsewhere};
use graph::props;
use graph::stand_in::StandInReader;
use schema::names::{link, record};
use views::stand_in::StandInKept;

/// Steering is given to the rudder, whose drawing carries it out; the hull holds the rudder's bearing, and the mast is apart.
fn boat() -> StandInReader {
    let mut d = StandInReader::new();
    for part in [
        "cmp:hull",
        "cmp:rudder",
        "cmp:bearing",
        "cmp:mast",
        "cmp:sail",
    ] {
        d = d.with_record(record::COMPONENT, part, props! {"name" => part});
    }
    let d = d
        .with_link(link::CONTAINS, "cmp:hull", "cmp:rudder", props! {})
        .with_link(link::CONTAINS, "cmp:rudder", "cmp:bearing", props! {})
        .with_record(
            record::CAPABILITY,
            "cap:steer",
            props! {"name" => "Steers the boat"},
        )
        .with_link(link::ALLOCATED_TO, "cap:steer", "cmp:rudder", props! {});
    made(d, "art:rudder-drawing", "cap:steer", &["cmp:rudder"])
}

/// `d` with a thing that carries `function` out and sits in `parts`.
fn made(d: StandInReader, thing: &str, function: &str, parts: &[&str]) -> StandInReader {
    let mut d = d
        .with_record(record::ARTIFACT, thing, props! {"name" => thing})
        .with_link(link::REALIZES, thing, function, props! {});
    for part in parts {
        d = d.with_link(link::REALIZES, thing, part, props! {});
    }
    d
}

fn read(d: &StandInReader) -> WorkElsewhere {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    work_elsewhere(d, &kept).unwrap()
}

/// Each function asked about, whether some of its work is at home, and where else it sits.
fn asked(d: &StandInReader) -> Vec<(String, bool, Vec<String>)> {
    let rows = read(d).functions.into_iter();
    rows.map(|one| {
        let at = one.elsewhere.into_iter().map(|part| part.id).collect();
        (one.id, one.some_at_home, at)
    })
    .collect()
}

#[test]
fn work_in_the_functions_own_part_in_one_inside_it_or_around_it_is_no_question() {
    let d = made(boat(), "art:bearing", "cap:steer", &["cmp:bearing"]);
    let d = made(d, "art:hull-lines", "cap:steer", &["cmp:hull"]);
    // One that sits in the function's part and in another beside it is at home.
    let d = made(d, "art:both", "cap:steer", &["cmp:rudder", "cmp:mast"]);
    assert_eq!(
        read(&d),
        WorkElsewhere {
            read: 1,
            ..WorkElsewhere::default()
        }
    );
}

#[test]
fn work_in_other_parts_is_named_and_a_function_with_none_at_home_comes_first() {
    let d = made(boat(), "art:tiller-on-the-mast", "cap:steer", &["cmp:mast"]);
    let d = d
        .with_record(
            record::CAPABILITY,
            "cap:trim",
            props! {"name" => "Trims the sail"},
        )
        .with_link(link::ALLOCATED_TO, "cap:trim", "cmp:sail", props! {});
    let d = made(d, "art:winch", "cap:trim", &["cmp:hull", "cmp:mast"]);
    let at = |parts: &[&str]| parts.iter().map(|p| p.to_string()).collect::<Vec<_>>();
    assert_eq!(
        asked(&d),
        [
            ("cap:trim".to_string(), false, at(&["cmp:hull", "cmp:mast"])),
            ("cap:steer".to_string(), true, at(&["cmp:mast"])),
        ]
    );
    let steer = &read(&d).functions[1];
    assert_eq!(steer.given_to, ["cmp:rudder"]);
    assert_eq!(steer.elsewhere[0].by, ["art:tiller-on-the-mast"]);
    // Given to that part too, it is at home there.
    let d = d.with_link(link::ALLOCATED_TO, "cap:steer", "cmp:mast", props! {});
    assert_eq!(asked(&d).len(), 1);
}

#[test]
fn that_it_is_meant_is_an_answer_for_the_function_and_that_part() {
    let d = made(boat(), "art:tiller", "cap:steer", &["cmp:mast"]);
    let id = meant_to_be_in_id("cap:steer", "cmp:mast");
    let said = props! {"name" => "It is meant", "status" => "accepted", "decision" => "It is reached from the mast."};
    let d = d.with_record(record::DECISION, &id.replace("gap:", "decision:ack:"), said);
    assert!(asked(&d).is_empty());
    let d = made(d, "art:line", "cap:steer", &["cmp:sail"]);
    // Work in yet another part is asked about for itself, and what was answered is not asked again beside it.
    let at = vec!["cmp:sail".to_string()];
    assert_eq!(asked(&d), [("cap:steer".to_string(), true, at)]);
}

#[test]
fn what_cannot_be_read_is_counted_and_what_does_not_ask_is_left_out() {
    let d = boat()
        .with_record(record::CAPABILITY, "cap:float", props! {"name" => "Floats"})
        .with_link(link::ALLOCATED_TO, "cap:float", "cmp:hull", props! {});
    // With nothing that carries it out there is nothing to read; with a thing tied to no part it cannot be told.
    assert_eq!(read(&d).not_readable, 0);
    let d = made(d, "art:hull-notes", "cap:float", &[]);
    assert_eq!((read(&d).read, read(&d).not_readable), (1, 1));
    // One given to no part is another question, asked elsewhere.
    let d = made(
        d.with_record(
            record::CAPABILITY,
            "cap:none",
            props! {"name" => "Given to none"},
        ),
        "art:x",
        "cap:none",
        &["cmp:mast"],
    );
    assert_eq!((read(&d).read, read(&d).not_readable), (1, 1));
    // A thing that is withdrawn says nothing.
    let said = props! {"name" => "It is not wanted", "status" => "accepted"};
    let d = made(d, "art:tiller", "cap:steer", &["cmp:mast"]);
    assert_eq!(asked(&d).len(), 1);
    let d = d.with_record(record::DECISION, "dec:ends", said).with_link(
        link::OBSOLETES,
        "dec:ends",
        "art:tiller",
        props! {},
    );
    assert!(asked(&d).is_empty());
}
