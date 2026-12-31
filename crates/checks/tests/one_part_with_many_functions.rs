//! A part that is given many functions and holds no parts of its own is asked about until it is divided or a person says
//! that one box is right (detailed design 7, "A part that is given many functions"), on stand-ins: a bridge and a lamp.

use checks::one_box_is_right_id;
use checks::reports::many_functions::{ManyFunctions, many_functions};
use graph::props;
use graph::stand_in::StandInReader;
use schema::names::{link, record};
use views::stand_in::StandInKept;

/// `d` with a part, given `count` functions of its own.
fn part(d: StandInReader, id: &str, count: usize) -> StandInReader {
    let mut d = d.with_record(record::COMPONENT, id, props! {"name" => id});
    for n in 0..count {
        let function = format!("cap:{id}-{n:02}");
        d = d
            .with_record(
                record::CAPABILITY,
                &function,
                props! {"name" => "It does one thing"},
            )
            .with_link(link::ALLOCATED_TO, &function, id, props! {});
    }
    d
}

/// A bridge: a deck given ten functions, and piers and bearings given nine and five.
fn bridge() -> StandInReader {
    let d = part(StandInReader::new(), "cmp:deck", 10);
    part(part(d, "cmp:piers", 9), "cmp:bearings", 5)
}

fn asked(d: &StandInReader) -> Vec<(String, usize)> {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    let found = many_functions(d, &kept).unwrap().parts.into_iter();
    found.map(|one| (one.id, one.functions)).collect()
}

#[test]
fn a_part_given_ten_functions_is_asked_about_and_one_given_nine_is_not() {
    let d = bridge();
    let kept =
        StandInKept::over(&d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    let found = many_functions(&d, &kept).unwrap();
    let deck = ManyFunctions {
        id: "cmp:deck".into(),
        name: "cmp:deck".into(),
        functions: 10,
    };
    assert_eq!((found.parts, found.given), (vec![deck], 24));
    // The one with the most comes first.
    let d = part(bridge(), "cmp:cables", 12);
    let both = [("cmp:cables".into(), 12), ("cmp:deck".into(), 10)];
    assert_eq!(asked(&d), both);
}

#[test]
fn in_a_small_design_six_are_many_when_they_are_nearly_all() {
    let lamp = |body, shade| {
        part(
            part(StandInReader::new(), "cmp:body", body),
            "cmp:shade",
            shade,
        )
    };
    assert_eq!(asked(&lamp(6, 2)), [("cmp:body".to_string(), 6)]);
    assert!(
        asked(&lamp(6, 3)).is_empty(),
        "two in three are not nearly all"
    );
    assert!(
        asked(&lamp(6, 5)).is_empty(),
        "eleven split in two are divided"
    );
    assert!(asked(&lamp(5, 0)).is_empty(), "five are few");
    assert!(asked(&StandInReader::new()).is_empty());
}

#[test]
fn a_part_with_parts_inside_it_or_a_design_of_its_own_is_not_asked_about() {
    let d = part(bridge(), "cmp:plates", 0);
    let divided = d.with_link(link::CONTAINS, "cmp:deck", "cmp:plates", props! {});
    assert!(asked(&divided).is_empty());

    let pinned = |relation: &str| {
        let pin = props! {"name" => "The deck", "provider" => "beside it", "version" => "v1",
        "resource_type" => "design-dependency", "member_relation" => relation,
        "dependency_graph_id" => "1111111111111111"};
        bridge()
            .with_record(record::RESOURCE, "dep:deck", pin)
            .with_link(link::CONTAINS, "cmp:deck", "dep:deck", props! {})
    };
    assert!(asked(&pinned("part_of")).is_empty());
    // One it only uses tells nothing of its inside, and neither does a file it holds.
    assert_eq!(asked(&pinned("uses")).len(), 1);
}

#[test]
fn that_one_box_is_right_is_an_answer() {
    let id = one_box_is_right_id("cmp:deck");
    let said =
        props! {"name" => "One deck", "status" => "accepted", "decision" => "It is cast in one."};
    let d = bridge().with_record(record::DECISION, &id.replace("gap:", "decision:ack:"), said);
    assert!(asked(&d).is_empty());
    // It is kept as the part is given more, and it is of that part alone.
    let d = part(d, "cmp:cables", 12);
    assert_eq!(asked(&d), [("cmp:cables".to_string(), 12)]);
    assert_ne!(id, checks::belongs_here_id("cmp:deck"));
}

#[test]
fn a_function_or_a_part_that_is_withdrawn_does_not_count() {
    let ended = |d: StandInReader, of: &str| {
        let said = props! {"name" => "It is not wanted", "status" => "accepted"};
        d.with_record(record::DECISION, "dec:ends", said).with_link(
            link::OBSOLETES,
            "dec:ends",
            of,
            props! {},
        )
    };
    assert!(
        asked(&ended(bridge(), "cap:cmp:deck-00")).is_empty(),
        "nine are left"
    );
    // With the bearings gone the deck holds ten of the nineteen left, and ten are many whatever the rest is.
    let left = asked(&ended(bridge(), "cmp:bearings"));
    assert_eq!(left, [("cmp:deck".to_string(), 10)]);
    assert!(asked(&ended(bridge(), "cmp:deck")).is_empty());
}
