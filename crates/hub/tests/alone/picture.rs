//! What a page of a hub is drawn from (interface 8, section 3; `src/picture.rs`), over a finder and open designs of these
//! tests' own: which designs are read, in which row each stands, and what is said of one that is not read.

use std::sync::Arc;
use std::time::{Duration, Instant};

use checks::belongs_to_nothing_id;
use graph::StopSignal;
use hub::far::Until;
use hub::finder::NotFound;
use hub::picture::{Picture, Read, picture};

use crate::stand_ins::{Finds, Open, at, taken};

type Pins = &'static [(&'static str, &'static [&'static str])];

fn finds(designs: &[(&'static str, Pins)]) -> Finds<Open> {
    let open = |(id, pins): &(&'static str, Pins)| {
        let open = Open {
            id: id.to_string(),
            holds: at("now", &["req:in"]),
            pins: pins.to_vec(),
            ..Open::default()
        };
        (*id, open)
    };
    let mut finds = Finds::with(designs.iter().map(open));
    for design in finds.designs.values_mut() {
        Arc::get_mut(design).unwrap().log = finds.log.clone();
    }
    finds
}

fn in_time() -> Until {
    let by = Instant::now() + Duration::from_secs(60);
    Until {
        by: Some(by),
        stop: StopSignal::new().with_time(by),
    }
}

fn rows(picture: &Picture) -> Vec<(&str, Option<usize>)> {
    let designs = picture.designs.iter();
    designs.map(|d| (d.design.as_str(), d.row)).collect()
}

fn unread<'a>(picture: &'a Picture, id: &str) -> Option<&'a str> {
    let shown = picture.designs.iter().find(|d| d.design == id).unwrap();
    match &shown.read {
        Read::No(why) => Some(why),
        Read::Yes(..) => None,
    }
}

#[test]
fn each_design_stands_below_every_one_that_names_it() {
    let finds = finds(&[
        (
            "H",
            &[("mill", &["part_of"]), ("dam", &["uses"]), ("farm", &[])],
        ),
        ("mill", &[("dam", &["uses"]), ("mill", &["part_of"])]),
        ("dam", &[("river", &["part_of"])]),
        ("farm", &[("mill", &["uses"]), ("H", &["uses"])]),
    ]);
    let seen = picture(&finds, "H", false, &in_time()).unwrap();
    // The hub's pin of the farm does not say what it is to the hub, and nobody else names it.
    assert_eq!(
        rows(&seen),
        [
            ("H", Some(0)),
            ("mill", Some(1)),
            ("dam", Some(2)),
            ("farm", None),
            ("river", Some(3)),
        ]
    );
    assert_eq!(seen.designs[1].name, "the mill");
    let Read::Yes(drawn, pins) = &seen.designs[1].read else {
        panic!("the mill was read");
    };
    assert_eq!(drawn.about.as_deref(), Some("about the mill"));
    assert_eq!(pins.len(), 1, "a pin of itself is none: {pins:?}");
    assert!(pins[0].uses && !pins[0].part_of);
    // Only the dam names the river, and the hub pins no such design: it is named, and not looked for.
    assert!(unread(&seen, "river").unwrap().contains("does not pin it"));
    // One design is held at a time, and each is let go of.
    let log = taken(&finds.log);
    let of = |what: &str| log.iter().filter(|said| said.starts_with(what)).count();
    assert_eq!((of("find "), of("let go ")), (4, 4), "{log:?}");
}

#[test]
fn a_circle_of_designs_comes_to_an_end_and_what_only_a_circle_names_has_a_row() {
    let finds = finds(&[
        ("H", &[("a", &["uses"]), ("x", &[]), ("y", &[])]),
        ("a", &[("b", &["uses"])]),
        ("b", &[("a", &["part_of"]), ("H", &["uses"])]),
        ("x", &[("y", &["uses"])]),
        ("y", &[("x", &["uses"])]),
    ]);
    let seen = picture(&finds, "H", false, &in_time()).unwrap();
    assert_eq!(
        rows(&seen),
        [
            ("H", Some(0)),
            ("a", Some(1)),
            ("x", Some(1)),
            ("y", Some(2)),
            ("b", Some(2)),
        ]
    );
}

#[test]
fn a_design_with_no_pins_is_a_picture_of_one_under_the_name_it_gives_itself() {
    let mut finds = finds(&[("H", &[])]);
    let seen = picture(&finds, "H", false, &in_time()).unwrap();
    assert_eq!(rows(&seen), [("H", Some(0))]);
    assert_eq!(seen.designs[0].name, "the H");
    let own = Arc::get_mut(finds.designs.get_mut("H").unwrap()).unwrap();
    own.names_itself = Some("The river");
    let seen = picture(&finds, "H", false, &in_time()).unwrap();
    assert_eq!(seen.designs[0].name, "The river");
}

#[test]
fn one_that_is_not_read_is_named_with_why_and_one_that_belongs_to_nothing_is_said_so() {
    let mut finds = finds(&[
        (
            "H",
            &[("mill", &["part_of"]), ("farm", &[]), ("dam", &["uses"])],
        ),
        ("mill", &[]),
        ("farm", &[]),
        ("dam", &[]),
    ]);
    let change = |finds: &mut Finds<Open>, id: &str, with: &dyn Fn(&mut Open)| {
        with(Arc::get_mut(finds.designs.get_mut(id).unwrap()).unwrap());
    };
    change(&mut finds, "farm", &|farm| farm.goes_by_its_id = true);
    change(&mut finds, "H", &|hub| {
        hub.accepted = vec![belongs_to_nothing_id("farm"), belongs_to_nothing_id("mill")];
    });
    change(&mut finds, "dam", &|dam| {
        dam.fails = Some("the disk is gone")
    });
    finds
        .not_found
        .insert("mill".into(), NotFound::NotNow("it is moving".into()));
    let seen = picture(&finds, "H", false, &in_time()).unwrap();
    // What its pin says of it stands, though it was not read; and it has a place, whatever was once accepted.
    assert_eq!(unread(&seen, "mill"), Some("it is moving"));
    assert_eq!(seen.designs[1].row, Some(1));
    assert_eq!(seen.designs[1].name, "dep:mill");
    // One read from its export goes by its id there, which tells a person nothing: the pin's name stands in for it.
    assert_eq!(seen.designs[2].name, "dep:farm");
    assert!(unread(&seen, "dam").unwrap().contains("the disk is gone"));
    let alone: Vec<&str> = seen
        .designs
        .iter()
        .filter(|d| d.belongs_to_nothing)
        .map(|d| d.design.as_str())
        .collect();
    assert_eq!(alone, ["farm"]);

    // The design it is of has to be read.
    change(&mut finds, "H", &|hub| hub.fails = Some("the disk is gone"));
    let why = picture(&finds, "H", false, &in_time()).unwrap_err();
    assert!(why.contains("the disk is gone"), "{why}");
}

#[test]
fn a_time_that_ended_leaves_what_was_not_read_named_and_a_stopped_call_has_no_picture() {
    let finds = finds(&[("H", &[("mill", &["part_of"])]), ("mill", &[])]);
    let spent = Until {
        by: Some(Instant::now()),
        stop: StopSignal::new(),
    };
    let seen = picture(&finds, "H", false, &spent).unwrap();
    assert!(unread(&seen, "mill").unwrap().contains("not read in time"));

    let stopped = in_time();
    stopped.stop.raise();
    assert!(picture(&finds, "H", false, &stopped).is_err());
}

#[test]
fn how_each_design_stands_is_read_where_it_is_asked_and_never_costs_the_page_a_design() {
    let finds = finds(&[
        ("H", &[("mill", &["part_of"]), ("dam", &["uses"])]),
        ("mill", &[("dam", &["uses"])]),
        ("dam", &[]),
    ]);
    let says = |log: &crate::stand_ins::Log| {
        let said = taken(log).into_iter();
        said.filter(|what| what.ends_with("says how it stands"))
            .count()
    };
    let unproven = |seen: &Picture| {
        let designs = seen.designs.iter();
        designs
            .map(|d| d.stands.as_ref().map(|s| s.unproven_capabilities))
            .collect::<Vec<_>>()
    };
    let seen = picture(&finds, "H", false, &in_time()).unwrap();
    assert_eq!(unproven(&seen), [None, None, None]);
    assert_eq!(says(&finds.log), 0);

    let seen = picture(&finds, "H", true, &in_time()).unwrap();
    assert_eq!(unproven(&seen), [Some(2), Some(1), Some(0)]);
    assert_eq!(says(&finds.log), 3);

    // The time for it is over and the designs are drawn all the same.
    let spent = Until {
        by: Some(Instant::now()),
        stop: StopSignal::new(),
    };
    let seen = picture(&finds, "H", true, &spent).unwrap();
    assert_eq!(unproven(&seen)[0], None);
    assert!(matches!(seen.designs[0].read, Read::Yes(..)));
}
