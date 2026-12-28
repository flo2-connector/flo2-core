//! A design that is a part of this one is asked about until a part here holds its pin, or a person says that no part is it
//! (detailed design 7, "A part and the design it has of its own"), on stand-ins.

use checks::no_part_is_it_id;
use checks::reports::not_tied::{NotTied, not_tied};
use graph::props;
use graph::stand_in::StandInReader;
use schema::names::{link, record};

const DAM: &str = "1111111111111111";
const FARM: &str = "2222222222222222";

/// A pin of the design `of`, which is `relation` to this one.
fn pin(d: StandInReader, id: &str, of: Option<&str>, relation: &str) -> StandInReader {
    let mut held = props! {"name" => id, "provider" => "beside it", "version" => "v1",
    "resource_type" => "design-dependency", "member_relation" => relation};
    if let Some(of) = of {
        held.extend(props! {"dependency_graph_id" => of});
    }
    d.with_record(record::RESOURCE, id, held)
}

/// The mill, whose parts are the dam and the farm, which uses the river and leans on a library.
fn mill() -> StandInReader {
    let mut d = StandInReader::new();
    for (id, of, relation) in [
        ("dep:dam", Some(DAM), "part_of"),
        ("dep:farm", Some(FARM), "part_of,uses"),
        ("dep:river", Some("3333333333333333"), "uses"),
        ("dep:unsaid", Some("4444444444444444"), ""),
        ("dep:a-library", None, "part_of"),
    ] {
        d = pin(d, id, of, relation);
    }
    d
}

fn with_a_part(d: StandInReader) -> StandInReader {
    d.with_record(record::COMPONENT, "cmp:wall", props! {"name" => "The wall"})
}

fn asked(d: &StandInReader) -> Vec<String> {
    let rows = not_tied(d).unwrap().into_iter();
    rows.map(|row| row.dependency).collect()
}

#[test]
fn a_design_that_is_a_part_is_asked_about_until_a_part_holds_its_pin() {
    let d = with_a_part(mill());
    assert_eq!(asked(&d), ["dep:dam", "dep:farm"]);
    assert_eq!(
        not_tied(&d).unwrap()[0],
        NotTied {
            design: DAM.into(),
            name: "dep:dam".into(),
            dependency: "dep:dam".into(),
        }
    );
    // Held by the design's own project it is in the drawing, and still no part.
    let d = d
        .with_record(record::PROJECT, "prj:mill", props! {"name" => "The mill"})
        .with_link(link::CONTAINS, "prj:mill", "dep:dam", props! {});
    assert_eq!(asked(&d), ["dep:dam", "dep:farm"]);
    let d = d.with_link(link::CONTAINS, "cmp:wall", "dep:dam", props! {});
    assert_eq!(asked(&d), ["dep:farm"]);
}

#[test]
fn nothing_is_asked_where_there_is_no_part_and_a_design_pinned_twice_is_asked_about_once() {
    assert!(asked(&mill()).is_empty(), "no part to be it");
    let twice = pin(with_a_part(mill()), "dep:dam-again", Some(DAM), "part_of");
    assert_eq!(asked(&twice), ["dep:dam", "dep:farm"]);
    let held = twice.with_link(link::CONTAINS, "cmp:wall", "dep:dam-again", props! {});
    assert_eq!(asked(&held), ["dep:farm"], "either pin is the design's");
}

#[test]
fn that_no_part_is_it_is_an_answer() {
    let id = no_part_is_it_id(FARM);
    let answer = id.replace("gap:", "decision:ack:");
    let said = props! {"name" => "No part is the farm", "status" => "accepted",
    "decision" => "None of them."};
    let d = with_a_part(mill()).with_record(record::DECISION, &answer, said);
    assert_eq!(asked(&d), ["dep:dam"]);
    assert_ne!(id, checks::belongs_to_nothing_id(FARM));
}
