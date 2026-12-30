//! What an agent is handed before it changes what carries out a function: the function's part, what the part may use and its
//! interfaces (detailed design 7, "What a change is to keep within"), on stand-ins: a greenhouse, of drawings and castings.

use checks::reports::works_within::{Called, WorksWithin, works_within};
use graph::stand_in::StandInReader;
use graph::{Value, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

/// The roof keeps the rain out; it stands on the frame, drains into the gutter's outlet and offers the vent a hinge.
fn greenhouse() -> StandInReader {
    let part = |name: &str| props! {"name" => name};
    StandInReader::new()
        .with_record(record::CAPABILITY, "cap:rain", part("Keeps the rain out"))
        .with_record(record::CAPABILITY, "cap:heat", part("Holds the heat"))
        .with_record(record::COMPONENT, "cmp:roof", part("The roof"))
        .with_record(record::COMPONENT, "cmp:frame", part("The frame"))
        .with_record(record::COMPONENT, "cmp:gutter", part("The gutter"))
        .with_record(
            record::INTERFACE,
            "ifc:hinge",
            props! {"name" => "Hinge", "medium" => "mechanical", "paradigm" => "unspecified",
            "spec" => "Two pins of 8 mm, 600 mm apart.", "designation" => "internal"},
        )
        .with_record(record::INTERFACE, "ifc:outlet", part("Outlet"))
        .with_record(record::ARTIFACT, "art:roof-drawing", part("Roof, sheet 3"))
        .with_link(link::ALLOCATED_TO, "cap:rain", "cmp:roof", props! {})
        .with_link(link::DEPENDS_ON, "cmp:roof", "cmp:frame", props! {})
        .with_link(link::PROVIDES, "cmp:roof", "ifc:hinge", props! {})
        .with_link(link::CONSUMES, "cmp:roof", "ifc:outlet", props! {})
        .with_link(link::PROVIDES, "cmp:gutter", "ifc:outlet", props! {})
        .with_link(link::REALIZES, "art:roof-drawing", "cap:rain", props! {})
}

fn within(d: &StandInReader, seeds: &[&str]) -> WorksWithin {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    let seeds: Vec<String> = seeds.iter().map(|s| s.to_string()).collect();
    works_within(d, &kept, &seeds).unwrap()
}

fn ids(of: &[Called]) -> Vec<&str> {
    of.iter().map(|one| one.id.as_str()).collect()
}

#[test]
fn a_function_brings_its_part_what_the_part_may_use_and_its_interfaces() {
    let found = within(&greenhouse(), &["cap:rain"]);
    assert_eq!(found.functions.len(), 1);
    assert_eq!(found.functions[0].function.name, "Keeps the rain out");
    assert_eq!(found.functions[0].parts, ["cmp:roof"]);
    let [roof] = &found.parts[..] else {
        panic!("{found:?}")
    };
    assert_eq!(
        (roof.part.id.as_str(), ids(&roof.may_use)),
        ("cmp:roof", vec!["cmp:frame"])
    );
    let [hinge] = &roof.provides[..] else {
        panic!("{roof:?}")
    };
    assert_eq!(hinge.interface.id, "ifc:hinge");
    assert!(hinge.provided_by.is_empty());
    // What the schema stores where nobody has said is not handed on, nor what is no part of the contract.
    let stored: Vec<&str> = hinge.stored.keys().map(|k| k.as_str()).collect();
    assert_eq!(stored, ["medium", "spec"]);
    assert_eq!(
        hinge.stored["spec"],
        Value::String("Two pins of 8 mm, 600 mm apart.".into())
    );
    // One the part uses names the part that provides it; and nobody has said what crosses this one.
    let [outlet] = &roof.uses[..] else {
        panic!("{roof:?}")
    };
    assert_eq!(ids(&outlet.provided_by), ["cmp:gutter"]);
    assert!(outlet.stored.is_empty());
}

#[test]
fn what_carries_a_function_out_brings_the_same_and_so_does_the_part_itself() {
    let d = greenhouse();
    assert_eq!(within(&d, &["art:roof-drawing"]), within(&d, &["cap:rain"]));
    let part = within(&d, &["cmp:roof"]);
    assert!(part.functions.is_empty());
    assert_eq!(part.parts, within(&d, &["cap:rain"]).parts);
    // One that carries out a part, and no function of it, brings the part.
    let d = d
        .with_record(
            record::ARTIFACT,
            "art:casting",
            props! {"name" => "Gutter bracket"},
        )
        .with_link(link::REALIZES, "art:casting", "cmp:gutter", props! {});
    let found = within(&d, &["art:casting", "cap:rain", "art:roof-drawing"]);
    let parts: Vec<&str> = found.parts.iter().map(|at| at.part.id.as_str()).collect();
    assert_eq!(parts, ["cmp:gutter", "cmp:roof"], "each once");
}

#[test]
fn a_function_given_to_no_part_says_so_and_a_need_brings_nothing() {
    let d = greenhouse().with_record(
        record::REQUIREMENT,
        "req:dry",
        props! {"name" => "It is dry"},
    );
    let found = within(&d, &["cap:heat"]);
    assert_eq!(found.functions[0].function.id, "cap:heat");
    assert!(found.functions[0].parts.is_empty() && found.parts.is_empty());
    assert_eq!(within(&d, &["req:dry", "req:none"]), WorksWithin::default());
    // In a design with no parts yet, that it is given to none is nothing to say.
    let bare = StandInReader::new().with_record(
        record::CAPABILITY,
        "cap:heat",
        props! {"name" => "Holds the heat"},
    );
    assert_eq!(within(&bare, &["cap:heat"]), WorksWithin::default());
}

#[test]
fn what_is_withdrawn_is_not_handed_on() {
    let said = props! {"name" => "It is not wanted", "status" => "accepted"};
    let mut d = greenhouse().with_record(record::DECISION, "dec:ends", said);
    for of in ["cmp:frame", "ifc:hinge", "cmp:gutter"] {
        d = d.with_link(link::OBSOLETES, "dec:ends", of, props! {});
    }
    let found = within(&d, &["cap:rain"]);
    let roof = &found.parts[0];
    assert!(roof.may_use.is_empty() && roof.provides.is_empty());
    assert_eq!(roof.uses.len(), 1);
    assert!(roof.uses[0].provided_by.is_empty());
}
