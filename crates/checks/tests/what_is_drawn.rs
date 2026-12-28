//! What is drawn of a design for a page (`reports/drawn.rs`; interface 10, "`graph_report`: the argument `page`"), on
//! stand-ins.

use checks::reports::drawn::{Drawn, Said, drawn};
use graph::props;
use graph::stand_in::StandInReader;
use schema::names::{link, record};
use views::stand_in::StandInKept;

fn drawn_of(d: &StandInReader) -> Drawn {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    drawn(d, &kept).unwrap()
}

fn part(d: StandInReader, id: &str, within: &[&str]) -> StandInReader {
    let d = d.with_record(
        record::COMPONENT,
        id,
        props! {"name" => format!("The {id}"), "purpose" => format!("What {id} is for.")},
    );
    within.iter().fold(d, |d, over| {
        d.with_link(link::CONTAINS, over, id, props! {})
    })
}

fn places(d: &Drawn) -> Vec<(&str, Option<&str>)> {
    let parts = d.parts.iter();
    parts
        .map(|p| (p.id.as_str(), p.within.as_deref()))
        .collect()
}

fn ids(said: &[Said]) -> Vec<&str> {
    said.iter().map(|s| s.id.as_str()).collect()
}

#[test]
fn a_part_is_in_one_other_and_a_circle_of_parts_comes_to_an_end() {
    let d = part(StandInReader::new(), "mill", &[]);
    let d = part(d, "wheel", &["mill"]);
    let d = part(d, "axle", &["wheel", "mill"]);
    let d = d.with_record(record::PROJECT, "prj:it", props! {"name" => "It"});
    let d = d.with_link(link::CONTAINS, "prj:it", "mill", props! {});
    assert_eq!(
        places(&drawn_of(&d)),
        [
            ("axle", Some("mill")),
            ("mill", None),
            ("wheel", Some("mill"))
        ]
    );
    // Two parts each said to be in the other: one of them is at the top.
    let d = part(StandInReader::new(), "a", &["b"]);
    let d = part(d, "b", &["a"]);
    assert_eq!(places(&drawn_of(&d)), [("a", Some("b")), ("b", None)]);
}

#[test]
fn a_part_is_told_in_the_design_whose_pin_it_holds() {
    let mut d = part(StandInReader::new(), "dam", &[]);
    for (pin, of) in [("dep:dam", "1111111111111111"), ("dep:unheld", "2222")] {
        d = d.with_record(
            record::RESOURCE,
            pin,
            props! {"name" => pin, "resource_type" => "design-dependency", "version" => "v1",
            "dependency_graph_id" => of, "member_relation" => "part_of"},
        );
    }
    let d = d.with_link(link::CONTAINS, "dam", "dep:dam", props! {});
    assert_eq!(drawn_of(&d).parts[0].told_in, ["1111111111111111"]);
}

#[test]
fn only_what_a_person_accepted_and_nothing_withdrew_is_said_in_its_words() {
    let mut d = StandInReader::new().with_record(
        record::PROJECT,
        "prj:mill",
        props! {"name" => "Mill", "objective" => "Flour by spring."},
    );
    // Of two projects the one that says what it is about speaks for the design.
    d = d.with_record(record::PROJECT, "prj:earlier", props! {"name" => "Earlier"});
    for (id, status, chose) in [
        ("dec:old", "accepted", None),
        ("dec:new", "accepted", Some("Oak it is.")),
        ("dec:undated", "accepted", None),
        ("dec:open", "proposed", None),
        ("dec:withdrawn", "accepted", None),
    ] {
        let mut held = props! {"name" => id, "decision" => "Oak or ash.", "status" => status};
        if let Some(chose) = chose {
            held.extend(props! {"chose" => chose});
        }
        d = d.with_record(record::DECISION, id, held);
    }
    for (id, at) in [
        ("dec:old", "2026-01-02"),
        ("dec:new", "2026-05-06T07:08:09Z"),
    ] {
        d = d.with_link(
            link::AUTHORED_BY,
            id,
            "who:owner",
            props! {"role" => "approver", "approved_at" => at},
        );
    }
    let d = d
        .with_link(link::OBSOLETES, "dec:new", "dec:withdrawn", props! {})
        .with_link(link::OBSOLETES, "dec:new", "rul:withdrawn", props! {})
        // One nobody accepted withdraws nothing.
        .with_link(link::OBSOLETES, "dec:open", "rul:stands", props! {});
    let requirement = |status: &str| props! {"name" => "It grinds", "statement" => "It grinds.", "status" => status};
    let d = d
        .with_record(record::REQUIREMENT, "req:kept", requirement("accepted"))
        .with_record(record::REQUIREMENT, "req:met", requirement("met"))
        .with_record(record::REQUIREMENT, "req:asked", requirement("proposed"))
        .with_record(record::REQUIREMENT, "req:gone", requirement("dropped"));
    let rule = |name: &str| props! {"name" => name, "statement" => "Oil it daily."};
    let d = d
        .with_record(record::DESIGN_RULE, "rul:stands", rule("b"))
        .with_record(record::DESIGN_RULE, "rul:withdrawn", rule("c"))
        .with_record(record::ENVIRONMENT_RULE, "erl:river", rule("d"))
        .with_record(record::CONSTRAINT, "con:width", rule("a"));

    let it = drawn_of(&d);
    assert_eq!(it.name.as_deref(), Some("Mill"));
    assert_eq!(it.about.as_deref(), Some("Flour by spring."));
    assert_eq!(ids(&it.decided), ["dec:new", "dec:old", "dec:undated"]);
    let days: Vec<_> = it
        .decided
        .iter()
        .map(|s| s.accepted_on.as_deref())
        .collect();
    assert_eq!(days, [Some("2026-05-06"), Some("2026-01-02"), None]);
    assert_eq!(it.decided[0].words, "Oak it is.");
    assert_eq!(it.decided[1].words, "Oak or ash.");
    assert_eq!(ids(&it.required), ["req:kept", "req:met"]);
    assert_eq!(ids(&it.ruled), ["con:width", "rul:stands", "erl:river"]);
}
