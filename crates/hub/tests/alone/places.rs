//! Which designs name one as a part or as used, read from the designs a call may read: who is named, who has no place, and
//! what is said of a design that was not read.

use std::sync::Arc;
use std::time::{Duration, Instant};

use checks::belongs_to_nothing_id;
use graph::StopSignal;
use hub::far::Until;
use hub::finder::{Members, NotFound};
use hub::place::{Places, Says, places};

use crate::stand_ins::{Finds, Open, at, taken};

fn says(id: &'static str, pins: &[(&'static str, &'static [&'static str])]) -> Open {
    Open {
        id: id.into(),
        holds: at("now", &["req:in"]),
        pins: pins.to_vec(),
        ..Open::default()
    }
}

/// The hub `H` with the members mill, dam and farm: the mill is a part of the hub, the dam is used by the mill, and nothing
/// names the farm but its own pin of the mill, which says what the mill is to it.
fn a_hub() -> Finds<Open> {
    let mut finds = Finds::with([
        ("H", says("H", &[("mill", &["part_of"]), ("farm", &[])])),
        (
            "mill",
            says("mill", &[("dam", &["uses"]), ("mill", &["part_of"])]),
        ),
        ("dam", says("dam", &[])),
        ("farm", says("farm", &[("mill", &["uses"])])),
    ]);
    let ids = |of: &[&str]| of.iter().map(ToString::to_string).collect::<Vec<_>>();
    finds.members = Some(Members {
        hub: "H".into(),
        named: ids(&["mill", "dam", "farm", "hidden"]),
        readable: ids(&["mill", "dam", "farm"]),
        not_readable: ids(&["hidden"]),
    });
    for design in finds.designs.values_mut() {
        Arc::get_mut(design).unwrap().log = finds.log.clone();
    }
    finds
}

fn change<'a>(finds: &'a mut Finds<Open>, id: &str) -> &'a mut Open {
    Arc::get_mut(finds.designs.get_mut(id).unwrap()).unwrap()
}

/// In time for any reading here.
fn in_time() -> Until {
    let by = Instant::now() + Duration::from_secs(60);
    Until {
        by: Some(by),
        stop: StopSignal::new().with_time(by),
    }
}

fn read(finds: &Finds<Open>, here: &str) -> Places {
    places(finds, here, &in_time()).expect("other designs are reached")
}

fn named_by(places: &Places, design: &str) -> Vec<(String, Vec<&'static str>)> {
    let names = places.named_by(design).into_iter();
    names.map(|n| (n.by.design.clone(), n.relation)).collect()
}

fn not_placed(places: &Places, here: &str) -> Vec<String> {
    let rows = places.not_placed(here).into_iter();
    rows.map(|says| says.design.clone()).collect()
}

#[test]
fn a_member_no_other_design_names_has_no_place_and_the_hub_is_not_asked_of_itself() {
    let mut finds = a_hub();
    let said = read(&finds, "H");
    assert_eq!(said.hub.as_deref(), Some("H"));
    assert_eq!(said.may_not_read, ["hidden"]);
    assert_eq!(
        named_by(&said, "mill"),
        [
            ("H".to_string(), vec!["part_of"]),
            ("farm".to_string(), vec!["uses"]),
        ]
    );
    assert_eq!(named_by(&said, "dam"), [("mill".to_string(), vec!["uses"])]);
    // The farm's own pin says what the mill is to it, and the hub's pin of it says nothing.
    assert_eq!(not_placed(&said, "H"), ["farm"]);
    assert_eq!(said.not_placed("farm")[0].name, "the farm");
    assert_eq!(not_placed(&said, "farm"), ["farm"]);
    assert!(not_placed(&said, "mill").is_empty());
    assert!(!said.is_partial("H"));
    // One design is held at a time, and each is let go of.
    let log = taken(&finds.log);
    let found = log.iter().filter(|what| what.starts_with("find ")).count();
    let let_go = log
        .iter()
        .filter(|what| what.starts_with("let go "))
        .count();
    assert_eq!((found, let_go), (4, 4), "{log:?}");

    // Naming it once in any of them is its answer.
    change(&mut finds, "dam").pins = vec![("farm", &["part_of", "uses"])];
    let said = read(&finds, "H");
    assert!(not_placed(&said, "H").is_empty());
    assert_eq!(
        named_by(&said, "farm"),
        [("dam".to_string(), vec!["part_of", "uses"])]
    );
    assert!(said.is_a_part_elsewhere("farm", "H"));
    assert!(
        !said.is_a_part_elsewhere("farm", "dam"),
        "the one that says it is not elsewhere"
    );
    assert!(!said.is_a_part_elsewhere("dam", "H"), "used, and no part");
}

#[test]
fn a_member_a_person_said_belongs_to_nothing_waits_for_no_answer_and_only_the_hub_is_asked() {
    let mut finds = a_hub();
    change(&mut finds, "mill").accepted = vec![belongs_to_nothing_id("farm")];
    assert_eq!(
        not_placed(&read(&finds, "H"), "H"),
        ["farm"],
        "accepted in another design"
    );
    change(&mut finds, "H").accepted = vec![belongs_to_nothing_id("farm")];
    for here in ["H", "farm"] {
        assert!(not_placed(&read(&finds, here), here).is_empty());
    }
}

/// One that is closed is not looked for when what it said is known; the hub is, since a person's answers are read in it.
#[test]
fn what_a_closed_design_said_stands_for_reading_it_except_the_hub() {
    let mut finds = a_hub();
    let whole = read(&finds, "H");
    for says in &whole.said {
        finds
            .said_when_closed
            .insert(says.design.clone(), says.clone());
    }
    taken(&finds.log);
    assert_eq!(read(&finds, "H"), whole);
    assert_eq!(taken(&finds.log), ["find H", "let go H"]);
    let names_the_farm = Says {
        design: "dam".into(),
        parts: ["farm".to_string()].into(),
        ..Says::default()
    };
    finds.said_when_closed.insert("dam".into(), names_the_farm);
    assert!(not_placed(&read(&finds, "H"), "H").is_empty());
}

#[test]
fn a_design_that_was_not_read_is_named_with_why_and_the_answer_is_partial_where_it_could_matter() {
    let mut finds = a_hub();
    finds
        .not_found
        .insert("dam".into(), NotFound::NotNow("it is moving".into()));
    let said = read(&finds, "H");
    assert_eq!(
        said.not_read,
        [("dam".to_string(), "it is moving".to_string())]
    );
    assert_eq!(
        not_placed(&said, "H"),
        ["farm"],
        "one not read is not said to have no place"
    );
    assert!(said.is_partial("H") && said.is_partial("farm"));
    assert!(
        !said.is_partial("mill") && !said.is_partial("dam"),
        "another names each, whatever the dam says"
    );

    finds.not_found.clear();
    change(&mut finds, "dam").fails = Some("the disk is gone");
    let said = read(&finds, "H");
    assert!(
        said.not_read[0].1.contains("the disk is gone"),
        "{:?}",
        said.not_read
    );

    // Out of time, whatever is left is named so.
    change(&mut finds, "dam").fails = None;
    let by = Instant::now() - Duration::from_millis(1);
    let until = Until {
        by: Some(by),
        stop: StopSignal::new().with_time(by),
    };
    let said = places(&finds, "H", &until).unwrap();
    assert!(said.said.is_empty(), "{said:?}");
    assert_eq!(said.not_read.len(), 4);
    assert!(
        said.not_read
            .iter()
            .all(|(_, why)| why.contains("not read in time"))
    );
    assert!(not_placed(&said, "H").is_empty() && said.is_partial("H"));
}

#[test]
fn at_a_design_of_its_own_the_readable_ones_say_who_names_it_and_nothing_has_no_place() {
    let mut finds = a_hub();
    finds.members = None;
    assert!(
        places(&finds, "mill", &in_time()).is_none(),
        "no other design is reached"
    );
    finds.may_read = Some(["H", "farm", "mill"].map(String::from).into());
    let said = read(&finds, "mill");
    assert_eq!(said.hub, None);
    assert_eq!(named_by(&said, "mill").len(), 2);
    assert!(
        !said.said.iter().any(|says| says.design == "mill"),
        "it is not read of itself"
    );
    let farm = read(&finds, "farm");
    assert!(named_by(&farm, "farm").is_empty());
    assert!(not_placed(&farm, "farm").is_empty() && !farm.is_partial("farm"));
}
