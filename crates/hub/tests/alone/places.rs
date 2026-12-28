//! Which designs name one as a part or as used, read from the designs a call may read: who is named, who has no place, and
//! what is said of a design that was not read.

use std::sync::Arc;
use std::time::{Duration, Instant};

use checks::belongs_to_nothing_id;
use checks::reports::open_now::{Listed, OpenNow};
use graph::StopSignal;
use hub::far::{AnswersForOthers, Until};
use hub::finder::{Exported, Members, NotFound};
use hub::pins::Pins;
use hub::place::{Places, Says, open_across, places, says_as_it_closes};

use kinds::common::pin::Pin;

use crate::stand_ins::{Files, Finds, Open, at, exported, taken};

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
    assert!(
        said.is_partial("farm"),
        "the dam may name the one that asks"
    );
    assert!(
        !said.is_partial("H"),
        "the dam has its place, and the farm is told to have none"
    );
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

/// A pin of the design `of` by the export at `at`, which says what that design is to the one that pins it.
fn pin(of: &str, at: Option<&str>, relation: &[&str]) -> Pin {
    Pin {
        id: format!("dep:{of}"),
        name: format!("the {of}, as it is pinned"),
        graph_id: Some(of.into()),
        design_export: at.map(str::to_string),
        relation: relation.iter().map(ToString::to_string).collect(),
        ..Pin::default()
    }
}

/// On a person's own machine the design that pins others is their hub, and each says what the pins of its export say.
#[test]
fn on_a_persons_own_machine_the_pinned_designs_are_read_by_their_exports() {
    let pins = vec![
        pin("mill", Some("mill.json"), &["part_of"]),
        pin("dam", Some("dam.json"), &[]),
        pin("farm", Some("farm.json"), &[]),
        pin("river", None, &["uses"]),
        pin("road", Some("road.json"), &[]),
        Pin {
            graph_id: None,
            ..pin("a library", None, &[])
        },
    ];
    let own: &[(&str, &[&str])] = &[
        ("mill", &["part_of"]),
        ("dam", &[]),
        ("farm", &[]),
        ("river", &["uses"]),
        ("road", &[]),
    ];
    let mut finds = Finds::with([("H", says("H", own))]);
    let export = |id: &str, pins: Vec<Pin>| {
        Ok(Exported {
            pins,
            ..exported(id, "now", &[])
        })
    };
    finds.files = Some(Files(
        [
            (
                "mill.json",
                export("mill", vec![pin("dam", None, &["uses"])]),
            ),
            ("dam.json", export("dam", Vec::new())),
            (
                "farm.json",
                export("farm", vec![pin("mill", None, &["uses"])]),
            ),
        ]
        .into(),
    ));
    finds.pins = Some(Pins::of("H".into(), pins));
    let said = read(&finds, "H");
    assert_eq!(said.hub.as_deref(), Some("H"));
    assert_eq!(
        taken(&finds.log),
        ["find H", "let go H"],
        "no pinned design is opened"
    );
    assert_eq!(not_placed(&said, "H"), ["farm"]);
    assert_eq!(said.not_placed("H")[0].name, "the farm, as it is pinned");
    assert_eq!(
        named_by(&said, "mill"),
        [
            ("H".to_string(), vec!["part_of"]),
            ("farm".to_string(), vec!["uses"]),
        ]
    );
    let not_read: Vec<&str> = said.not_read.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(not_read, ["river", "road"]);
    assert!(
        said.not_read[0]
            .1
            .contains("neither an export nor an address")
    );
    assert!(
        said.is_partial("H"),
        "nobody says where the road stands, and it was not read"
    );

    // What a person answered in it stands, of one that was read and of one that was not.
    let ids = ["farm", "road"].map(belongs_to_nothing_id).to_vec();
    change(&mut finds, "H").accepted = ids;
    let said = read(&finds, "H");
    assert!(not_placed(&said, "H").is_empty() && !said.is_partial("H"));

    // Out of time, each pinned one is named so.
    let by = Instant::now() - Duration::from_millis(1);
    let until = Until {
        by: Some(by),
        stop: StopSignal::new(),
    };
    let late = places(&finds, "H", &until).unwrap();
    assert_eq!(late.not_read.len(), 5);

    // One that pins no design has nothing to say.
    finds.pins = Some(Pins::of("H".into(), Vec::new()));
    assert!(places(&finds, "H", &in_time()).is_none());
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

fn broken(count: usize) -> OpenNow {
    OpenNow {
        broken: Listed {
            count,
            first: Vec::new(),
        },
        ..OpenNow::default()
    }
}

/// What is open is read of the hub and of each member the caller may read, and a design that was closed with what was open in
/// it is not looked for.
#[test]
fn what_is_open_is_read_of_each_design_of_a_hub_and_a_closed_one_stays_closed() {
    let mut finds = a_hub();
    change(&mut finds, "dam").open = broken(2);
    let across = open_across(&finds, &in_time()).unwrap();
    let read: Vec<(&str, usize)> = across
        .read
        .iter()
        .map(|of| (of.design.as_str(), of.open.broken.count))
        .collect();
    assert_eq!(read, [("H", 0), ("mill", 0), ("dam", 2), ("farm", 0)]);
    assert!(across.not_read.is_empty());

    let closed = Says {
        design: "dam".into(),
        name: "The dam".into(),
        open: Some(Box::new(broken(7))),
        ..Says::default()
    };
    finds.said_when_closed.insert("dam".into(), closed.clone());
    // One closed by a program that did not read what was open is read now.
    let unread = Says {
        open: None,
        ..closed
    };
    finds.said_when_closed.insert("farm".into(), unread);
    taken(&finds.log);
    let across = open_across(&finds, &in_time()).unwrap();
    assert_eq!(across.read[2].open.broken.count, 7);
    assert_eq!(across.read[2].name, "The dam");
    let log = taken(&finds.log);
    assert!(!log.iter().any(|what| what == "find dam"), "{log:?}");
    assert!(log.iter().any(|what| what == "find farm"), "{log:?}");

    finds.members = None;
    assert!(open_across(&finds, &in_time()).is_none(), "no hub");
}

/// One that was not read is named with why, and the others stand.
#[test]
fn a_design_whose_open_things_were_not_read_is_named_with_why() {
    let mut finds = a_hub();
    finds
        .not_found
        .insert("mill".into(), NotFound::NotNow("it is moving".into()));
    change(&mut finds, "dam").fails = Some("the disk is gone");
    let across = open_across(&finds, &in_time()).unwrap();
    assert_eq!(across.read.len(), 2);
    assert_eq!(
        across.not_read[0],
        ("mill".to_string(), "it is moving".to_string())
    );
    assert!(across.not_read[1].1.contains("the disk is gone"));
}

/// What is kept of a design as it is closed holds what is open in it, or leaves that out when it could not be read.
#[test]
fn what_a_design_says_as_it_closes_holds_what_is_open_in_it() {
    let finds = a_hub();
    let mut design = says("dam", &[("mill", &["part_of"])]);
    design.log = finds.log.clone();
    design.open = broken(3);
    let view = design.view(StopSignal::new(), None);
    let kept = says_as_it_closes(&design, &view, "dam").unwrap();
    assert_eq!(kept.open, Some(Box::new(broken(3))));
    assert!(kept.parts.contains("mill"));
}
