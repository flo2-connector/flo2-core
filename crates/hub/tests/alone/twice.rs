//! What the hub's other designs hold already of what a write made: which are asked, one held at a time, and what is said of
//! one that was not.

use std::sync::Arc;
use std::time::{Duration, Instant};

use graph::StopSignal;
use hub::far::Until;
use hub::finder::{Members, NotFound};
use hub::pins::Pins;
use hub::twice::{HeldElsewhere, held_elsewhere};
use kinds::common::held_elsewhere::Written;
use kinds::common::pin::Pin;

use crate::stand_ins::{Files, Finds, Open, at, taken};

fn design(
    id: &'static str,
    pins: &[(&'static str, &'static [&'static str])],
    alike: &[(&'static str, &'static str, f32)],
) -> Open {
    Open {
        id: id.into(),
        holds: at("now", &["req:in"]),
        pins: pins.to_vec(),
        alike: alike.to_vec(),
        ..Open::default()
    }
}

fn with(designs: impl IntoIterator<Item = (&'static str, Open)>) -> Finds<Open> {
    let mut finds = Finds::with(designs);
    for design in finds.designs.values_mut() {
        Arc::get_mut(design).unwrap().log = finds.log.clone();
    }
    finds
}

fn members(readable: &[&str]) -> Members {
    let ids: Vec<String> = readable.iter().map(ToString::to_string).collect();
    Members {
        hub: "H".into(),
        named: ids.clone(),
        readable: ids,
        not_readable: Vec::new(),
    }
}

fn new_need() -> [Written; 1] {
    [Written {
        id: "req:new".into(),
        ..Written::default()
    }]
}

fn until(time: Duration) -> Until {
    let by = Instant::now() + time;
    Until {
        by: Some(by),
        stop: StopSignal::new().with_time(by),
    }
}

fn ask(finds: &Finds<Open>, here: &str, of: &str) -> HeldElsewhere {
    held_elsewhere(
        finds,
        here,
        of,
        &new_need(),
        &until(Duration::from_secs(60)),
    )
}

fn held(found: &HeldElsewhere) -> Vec<(&str, &str)> {
    found
        .held
        .iter()
        .map(|h| (h.design.as_str(), h.alike.node_id.as_str()))
        .collect()
}

fn not_read(found: &HeldElsewhere) -> Vec<&str> {
    found.not_read.iter().map(|(id, _)| id.as_str()).collect()
}

#[test]
fn a_hub_and_its_members_are_asked_but_the_one_written_to_and_the_closest_is_first() {
    let mut finds = with([
        ("H", design("H", &[], &[("req:new", "req:of-all", 0.5)])),
        ("mill", design("mill", &[], &[("req:new", "req:new", 1.0)])),
        ("dam", design("dam", &[], &[("req:new", "req:same", 0.9)])),
        ("farm", design("farm", &[], &[])),
    ]);
    finds.members = Some(members(&["mill", "dam", "farm"]));
    let found = ask(&finds, "H", "mill");
    assert_eq!(held(&found), [("dam", "req:same"), ("H", "req:of-all")]);
    assert_eq!(found.held[0].called, "the dam");
    assert_eq!(not_read(&found), [""; 0]);
    let log = taken(&finds.log);
    let finds_made: Vec<&String> = log.iter().filter(|w| w.starts_with("find ")).collect();
    assert_eq!(finds_made, ["find H", "find dam", "find farm"]);
    assert!(log.contains(&"dam is asked for req:new of mill".to_string()));

    // Nothing written that another may hold: nobody is asked.
    let none = held_elsewhere(&finds, "H", "mill", &[], &until(Duration::from_secs(60)));
    assert_eq!(none, HeldElsewhere::default());
    assert!(taken(&finds.log).is_empty());
}

#[test]
fn a_design_that_was_not_asked_is_named_with_why_and_the_rest_are() {
    let mut finds = with([
        ("H", design("H", &[], &[])),
        ("dam", design("dam", &[], &[("req:new", "req:same", 0.9)])),
        (
            "farm",
            Open {
                fails: Some("the disk is gone"),
                ..design("farm", &[], &[])
            },
        ),
    ]);
    finds.members = Some(members(&["mill", "shut", "farm", "dam"]));
    let shut = NotFound::NotNow("it is being written".into());
    finds.not_found.insert("shut".into(), shut);
    let found = ask(&finds, "H", "mill");
    assert_eq!(held(&found), [("dam", "req:same")]);
    assert_eq!(not_read(&found), ["shut", "farm"]);
    assert_eq!(found.not_read[0].1, "it is being written");
    assert!(found.not_read[1].1.contains("the disk is gone"));

    // With no time left nothing is opened, and every one is named.
    taken(&finds.log);
    let late = held_elsewhere(&finds, "H", "mill", &new_need(), &until(Duration::ZERO));
    assert_eq!(not_read(&late), ["H", "shut", "farm", "dam"]);
    assert!(taken(&finds.log).is_empty());
}

/// A call straight to a design knows of no hub: the designs it is tied to are those the pins say, and nobody else's design
/// is asked for its text.
#[test]
fn a_call_straight_to_a_design_asks_the_designs_the_pins_tie_it_to() {
    let same: &[(&str, &str, f32)] = &[("req:new", "req:same", 0.9)];
    let mut finds = with([
        (
            "H",
            design("H", &[("mill", &["part_of"]), ("dam", &["part_of"])], same),
        ),
        ("mill", design("mill", &[("wheel", &["uses"])], &[])),
        ("dam", design("dam", &[], same)),
        ("wheel", design("wheel", &[], same)),
        ("stranger", design("stranger", &[("dam", &["uses"])], same)),
    ]);
    let all = ["H", "dam", "mill", "stranger", "wheel"];
    finds.may_read = Some(all.iter().map(ToString::to_string).collect());
    let found = ask(&finds, "mill", "mill");
    let mut designs: Vec<&str> = held(&found).into_iter().map(|(design, _)| design).collect();
    designs.sort_unstable();
    assert_eq!(designs, ["H", "dam", "wheel"]);
    let log = taken(&finds.log);
    assert!(
        !log.iter().any(|w| w.starts_with("stranger is asked")),
        "{log:?}"
    );
}

/// On a person's own machine each pinned design is asked by its export. A pin that gives no way to its design says so in
/// `upstream_status`, and not on every write.
#[test]
fn on_a_persons_own_machine_the_pinned_designs_are_asked() {
    let pin = |design: &str| Pin {
        id: format!("dep:{design}"),
        graph_id: Some(design.into()),
        ..Pin::default()
    };
    let mut finds = with([
        ("H", design("H", &[], &[])),
        ("dam", design("dam", &[], &[("req:new", "req:same", 0.9)])),
    ]);
    finds.files = Some(Files::default());
    finds.pins = Some(Pins::of("H".into(), vec![pin("dam"), pin("river")]));
    let nowhere = NotFound::NotRead {
        state: "nowhere",
        why: "its pin names neither".into(),
    };
    finds.not_found.insert("river".into(), nowhere);
    let found = ask(&finds, "H", "H");
    assert_eq!(held(&found), [("dam", "req:same")]);
    assert_eq!(not_read(&found), [""; 0]);
}

#[test]
fn where_no_other_design_is_reached_nothing_is_asked() {
    let finds = with([("H", design("H", &[], &[]))]);
    assert_eq!(ask(&finds, "H", "H"), HeldElsewhere::default());
    assert!(taken(&finds.log).is_empty());
}
