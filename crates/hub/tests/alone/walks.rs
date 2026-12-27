//! A change's spread carried from one design of a hub into the others: which are entered, from where and in what order,
//! and what is said of one that was not.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use checks::reports::increment::Open as OpenIncrement;
use checks::reports::propagate::IncrementsReached;
use graph::StopSignal;
use hub::clock::Clock;
use hub::far::far_ends_of_a_call;
use hub::finder::{Members, NotFound};
use hub::walk::{Across, Carried, Reached, Walkable, carry_on, walks_of_a_call};
use serde_json::Value;

use crate::stand_ins::{Finds, Open, at, radius, taken};

fn open(id: &'static str, keeps: &[(&'static str, &'static str, &'static str)]) -> Open {
    Open {
        id: id.into(),
        holds: at("now", &["req:in", "req:on", "req:end"]),
        keeps: keeps.to_vec(),
        ..Open::default()
    }
}

/// The hub `H` with the members mill, dam and farm. A change to the hub's `req:seed` reaches its `req:near`. The dam keeps a
/// reference to that, and its walk reaches its `req:on`; the mill, asked first, refers only to the dam's `req:on`; and
/// the farm to nothing reached.
fn a_hub() -> Finds<Open> {
    let mill = Open {
        reaches: BTreeMap::from([("xref:dam:req:on", vec!["req:end"])]),
        increments: Some(IncrementsReached {
            reached: vec![OpenIncrement {
                epoch_id: "epoch:next".into(),
                name: "Next".into(),
                name_cut: false,
            }],
            records_in_radius: 2,
        }),
        ..open("mill", &[("xref:dam:req:on", "dam", "req:on")])
    };
    let dam = Open {
        reaches: BTreeMap::from([("xref:H:req:near", vec!["req:on"])]),
        ..open("dam", &[("xref:H:req:near", "H", "req:near")])
    };
    let farm = open("farm", &[("xref:H:req:other", "H", "req:other")]);
    let hub = open("H", &[("xref:mill:req:end", "mill", "req:end")]);
    let mut finds = Finds::with([("H", hub), ("mill", mill), ("dam", dam), ("farm", farm)]);
    for design in finds.designs.values_mut() {
        Arc::get_mut(design).unwrap().log = finds.log.clone();
    }
    let ids = |of: &[&str]| of.iter().map(ToString::to_string).collect::<Vec<_>>();
    finds.members = Some(Members {
        hub: "H".into(),
        named: ids(&["mill", "dam", "farm", "hidden"]),
        readable: ids(&["mill", "dam", "farm"]),
        not_readable: ids(&["hidden"]),
    });
    finds
}

fn change<'a>(finds: &'a mut Finds<Open>, id: &str) -> &'a mut Open {
    Arc::get_mut(finds.designs.get_mut(id).unwrap()).unwrap()
}

fn clock() -> Clock {
    Clock::start(Instant::now(), None)
}

fn setting_out() -> Carried {
    Carried::starting(Reached {
        radius: radius("H", &["req:seed".into()], &["req:near"], 5),
        increments: None,
    })
}

fn carried(finds: &Finds<Open>, clock: Clock) -> Across {
    let stop = StopSignal::new().with_time(clock.ends());
    let mut walks = walks_of_a_call::<Open>(finds, clock, stop).unwrap();
    let mut far = far_ends_of_a_call::<Open>(finds);
    let mut start = setting_out();
    carry_on(&mut walks, &mut far, &mut start);
    assert_eq!(
        start.from,
        setting_out().from,
        "the walk it set out with is left as it is"
    );
    start.across
}

/// The designs entered, or not walked, in order.
fn rows(across: &Across) -> Vec<(&str, &str)> {
    let rows = across.entries.iter().map(|e| &e.row);
    rows.map(|r| {
        (
            r["design"].as_str().unwrap(),
            r["from_design"].as_str().unwrap(),
        )
    })
    .collect()
}

fn row<'a>(across: &'a Across, design: &str) -> &'a Value {
    &across
        .entries
        .iter()
        .find(|e| e.row["design"] == design)
        .unwrap()
        .row
}

#[test]
fn a_walk_goes_on_into_each_design_that_refers_to_what_it_reached_and_into_none_twice() {
    let finds = a_hub();
    let across = carried(&finds, clock());
    assert_eq!(rows(&across), [("dam", "H"), ("mill", "dam")]);
    assert_eq!(
        across.crossings,
        ["dam:xref:H:req:near", "mill:xref:dam:req:on"]
    );
    let mill = row(&across, "mill");
    assert_eq!(mill["entered_at"][0], "mill:xref:dam:req:on");
    assert_eq!(mill["radius"]["direct_ring"][0]["node_id"], "mill:req:end");
    assert_eq!(mill["radius"]["max_depth"], 5);
    let increments = across.entries[1].increments.as_ref().unwrap();
    assert_eq!(increments.reached[0].epoch_id, "mill:epoch:next");
    assert!(across.entries[0].increments.is_none());
    assert!(across.not_reached.is_empty() && across.time.is_none());
    // Each design's references are read once. One entered at once is walked while it is held; the mill, passed by before
    // the walk came to what it refers to, is opened a second time. The hub refers to the mill, and is not entered again.
    assert_eq!(
        taken(&finds.log),
        [
            "find mill",
            "mill gives its references",
            "let go mill",
            "find dam",
            "dam gives its references",
            "dam is walked from xref:H:req:near",
            "let go dam",
            "find farm",
            "farm gives its references",
            "let go farm",
            "find mill",
            "mill is walked from xref:dam:req:on",
            "let go mill",
        ]
    );
}

#[test]
fn a_design_that_is_no_hub_has_no_walks_to_carry_on() {
    let alone = Finds::with([("H", open("H", &[]))]);
    assert!(walks_of_a_call::<Open>(&alone, clock(), StopSignal::new()).is_none());
}

/// A second walk of the same call asks no design for its references again, and one that could not be read is asked again.
#[test]
fn the_references_of_a_design_are_read_once_for_a_call() {
    let mut finds = a_hub();
    finds
        .not_found
        .insert("farm".into(), NotFound::NotNow("busy".into()));
    let stop = StopSignal::new();
    let mut walks = walks_of_a_call::<Open>(&finds, clock(), stop).unwrap();
    for asked_for_references in [2, 0] {
        let mut far = far_ends_of_a_call::<Open>(&finds);
        let mut start = setting_out();
        carry_on(&mut walks, &mut far, &mut start);
        assert_eq!(row(&start.across, "farm")["not_walked"], "busy");
        assert_eq!(row(&start.across, "mill")["from_design"], "dam");
        let log = taken(&finds.log);
        let of = |what: &str| log.iter().filter(|l| l.contains(what)).count();
        assert_eq!(of("gives its references"), asked_for_references, "{log:?}");
        assert_eq!(of("find farm"), 1, "{log:?}");
    }
}

/// A design that cannot be read has a row for each design the walk came from, and the walk goes on elsewhere.
#[test]
fn a_design_that_cannot_be_read_is_said_and_the_walk_goes_on() {
    let mut finds = a_hub();
    finds.designs.remove("mill");
    change(&mut finds, "farm").fails = Some("the disk said no");
    let across = carried(&finds, clock());
    assert_eq!(
        rows(&across),
        [
            ("mill", "H"),
            ("dam", "H"),
            ("farm", "H"),
            ("mill", "dam"),
            ("farm", "dam")
        ]
    );
    assert_eq!(
        row(&across, "mill")["not_walked"],
        "no design mill is served here"
    );
    let why = row(&across, "farm")["not_walked"].as_str().unwrap();
    assert!(why.contains("the disk said no"), "{why}");
}

/// The hub's own design may be missing from what the caller may read: from a member's walk it is passed by with no word.
#[test]
fn the_hubs_own_design_that_is_not_given_is_passed_by() {
    let mut finds = a_hub();
    finds.designs.remove("H");
    let mut start = Carried::starting(Reached {
        radius: radius("mill", &["req:end".into()], &[], 5),
        increments: None,
    });
    let mut walks = walks_of_a_call::<Open>(&finds, clock(), StopSignal::new()).unwrap();
    carry_on(
        &mut walks,
        &mut far_ends_of_a_call::<Open>(&finds),
        &mut start,
    );
    assert!(
        start.across.entries.is_empty(),
        "{:?}",
        start.across.entries
    );
    assert_eq!(taken(&finds.log)[0], "find H");
}

#[test]
fn a_design_not_reached_in_time_is_named_once_with_whether_its_turn_had_begun() {
    // The time was out before the first was asked for.
    let finds = a_hub();
    let across = carried(&finds, clock().allowing(Duration::ZERO));
    let named: Vec<&Value> = across.not_reached.iter().map(|n| &n["design"]).collect();
    assert_eq!(named, ["mill", "dam", "farm"]);
    assert!(across.not_reached.iter().all(|n| n["started"] == false));
    assert_eq!(across.time.unwrap()["complete"], false);
    assert!(across.entries.is_empty() && taken(&finds.log).is_empty());

    // It ran out while one was opened; what refers to that one is not looked at, and the rest is walked.
    let mut finds = a_hub();
    finds
        .not_found
        .insert("mill".into(), NotFound::NotInTime("late".into()));
    let across = carried(&finds, clock());
    assert_eq!(rows(&across), [("dam", "H")]);
    assert_eq!(across.not_reached.len(), 1);
    assert_eq!(across.not_reached[0]["started"], true);
    assert!(across.not_reached[0].get("entered_at").is_none());
    assert!(across.time.is_some());
}

/// What an entered design rests on in others is read before it is walked, with the design let go meanwhile, and stands
/// beside its walk.
#[test]
fn what_an_entered_design_rests_on_is_read_before_it_is_walked() {
    let mut finds = a_hub();
    let dam = change(&mut finds, "dam");
    dam.keeps.push(("xref:farm:req:in", "farm", "req:in"));
    dam.rests_on = vec!["xref:farm:req:in"];
    finds.may_read = Some(["H", "mill", "dam", "farm"].map(String::from).into());
    let across = carried(&finds, clock());
    assert_eq!(rows(&across), [("dam", "H"), ("mill", "dam")]);
    let log = taken(&finds.log);
    let from = log
        .iter()
        .position(|l| l == "dam gives its references")
        .unwrap();
    assert_eq!(
        log[from + 1..from + 7],
        [
            "let go dam",
            "find farm",
            "farm reads req:in",
            "let go farm",
            "find dam",
            "dam is walked from xref:H:req:near with readings beside",
        ]
    );
}

#[test]
fn the_stand_in_walks_what_it_was_told() {
    let finds = a_hub();
    let dam = &finds.designs["dam"];
    let walked = dam
        .walk(&dam.holds, &["xref:H:req:near".into()], 1)
        .unwrap();
    assert_eq!(walked.radius.impacted[0].node_id, "req:on");
    assert_eq!(dam.kept_references(&dam.holds).unwrap().len(), 1);
}
