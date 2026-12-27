//! What a design's reasoning rests on in others: which designs are asked, what goes beside the design read for, and what
//! is said of a design that was not read.

use std::collections::BTreeMap;
use std::time::Instant;

use checks::far::FarReadings;
use graph::{Beside, StopSignal};
use hub::far::{
    AnswersForOthers, NamedElsewhere, Until, far_ends_of_a_call, far_ends_of_a_write, known,
    read_for_one_held, read_for_the_one_here,
};
use hub::finder::{Finder, NotFound};
use serde_json::json;

use crate::stand_ins::{Finds, Open, at, taken};

fn unhurried() -> Until {
    Until {
        by: None,
        stop: StopSignal::new(),
    }
}

/// The readings that go beside a design, as they print.
fn said(beside: &Beside) -> String {
    format!("{:?}", beside.get::<FarReadings>().unwrap())
}

const DAM: (&str, &str, &str) = ("xref:dam:req:wall", "dam", "req:wall");
const DAM_TOO: (&str, &str, &str) = ("xref:dam:req:rock", "dam", "req:rock");
const MILL: (&str, &str, &str) = ("xref:mill:req:wheel", "mill", "req:wheel");

/// A farm whose reasoning rests on two records of the dam's and one of the mill's, with those two to be found.
fn farm_and_others() -> (Open, Finds<Open>) {
    let open = |id: &str| Open {
        id: id.into(),
        holds: at("now", &["req:a"]),
        ..Open::default()
    };
    let farm = Open {
        keeps: vec![DAM_TOO, DAM, MILL],
        rests_on: vec![DAM_TOO.0, DAM.0, MILL.0],
        ..open("farm")
    };
    let mut others = Finds::with([("dam", open("dam")), ("mill", open("mill"))]);
    for design in others.designs.values_mut() {
        std::sync::Arc::get_mut(design).unwrap().log = others.log.clone();
    }
    others.may_read = Some(["farm", "dam", "mill"].map(String::from).into());
    (farm, others)
}

#[test]
fn each_other_design_is_read_once_for_all_that_rests_on_it_and_once_for_a_call() {
    let (farm, others) = farm_and_others();
    let mut far = far_ends_of_a_call::<Open>(&others);
    assert!(known(&far, "farm").is_none());
    let beside = read_for_the_one_here(&mut far, "farm", &farm, &unhurried()).unwrap();
    let said = said(&beside.unwrap());
    for (id, _, record) in farm.keeps.iter() {
        assert!(said.contains(id) && said.contains(record), "{said}");
    }
    assert!(said.contains("as its own design reads it"));
    assert_eq!(
        taken(&others.log),
        [
            "find dam",
            "dam reads req:rock, req:wall",
            "let go dam",
            "find mill",
            "mill reads req:wheel",
            "let go mill",
        ]
    );
    // Asked again for the same design, nothing is read a second time.
    assert!(
        read_for_the_one_here(&mut far, "farm", &farm, &unhurried())
            .unwrap()
            .is_some()
    );
    assert!(known(&far, "farm").is_some());
    assert!(taken(&others.log).is_empty());
}

#[test]
fn a_design_that_rests_on_no_other_or_can_reach_none_asks_for_none() {
    let (farm, mut others) = farm_and_others();
    let rests_on_nothing = Open {
        rests_on: Vec::new(),
        ..Open::default()
    };
    let mut far = far_ends_of_a_call::<Open>(&others);
    let beside = read_for_the_one_here(&mut far, "farm", &rests_on_nothing, &unhurried());
    assert!(beside.unwrap().is_none());
    others.may_read = None;
    let mut far = far_ends_of_a_call::<Open>(&others);
    let beside = read_for_the_one_here(&mut far, "farm", &farm, &unhurried());
    assert!(beside.unwrap().is_none());
    assert!(taken(&others.log).is_empty());
}

/// Each reason a design was not read is a reading of its own, and says no more of a design the caller may not read.
#[test]
fn a_design_that_is_not_read_says_why_and_one_out_of_time_ends_the_reading() {
    let cases = [
        (
            NotFound::NotHere("gone".into()),
            "no design dam is served here",
        ),
        (
            NotFound::NotNow("every design is busy".into()),
            "every design is busy",
        ),
    ];
    for (why, words) in cases {
        let (farm, mut others) = farm_and_others();
        others.not_found = BTreeMap::from([("dam".into(), why)]);
        let mut far = far_ends_of_a_call::<Open>(&others);
        let beside = read_for_the_one_here(&mut far, "farm", &farm, &unhurried()).unwrap();
        let said = said(&beside.unwrap());
        assert!(
            said.contains(&format!("unreachable: {words}, so req:wall there")),
            "{said}"
        );
        assert!(
            said.contains("as its own design reads it"),
            "the mill was read: {said}"
        );
    }

    let (farm, mut others) = farm_and_others();
    others.may_read = Some(["farm", "mill"].map(String::from).into());
    let mut far = far_ends_of_a_call::<Open>(&others);
    let beside = read_for_the_one_here(&mut far, "farm", &farm, &unhurried()).unwrap();
    assert!(said(&beside.unwrap()).contains("dam is not among the designs this call may read"));
    assert!(!taken(&others.log).contains(&"find dam".to_string()));

    let (farm, mut others) = farm_and_others();
    let dam = std::sync::Arc::get_mut(others.designs.get_mut("dam").unwrap()).unwrap();
    dam.fails = Some("the disk said no");
    let mut far = far_ends_of_a_call::<Open>(&others);
    let beside = read_for_the_one_here(&mut far, "farm", &farm, &unhurried()).unwrap();
    assert!(said(&beside.unwrap()).contains("design dam could not be read (the disk said no)"));

    let (farm, mut others) = farm_and_others();
    others.not_found = BTreeMap::from([("dam".into(), NotFound::NotInTime("late".into()))]);
    let mut far = far_ends_of_a_call::<Open>(&others);
    let late = read_for_the_one_here(&mut far, "farm", &farm, &unhurried()).unwrap_err();
    assert_eq!(late, NotFound::NotInTime("late".into()));
}

/// The clock may end while a design is read, and not only while it opens. The design read for says what it rests on
/// before the clock is looked at, so the first design is what ends it.
#[test]
fn a_clock_that_ends_while_a_design_is_read_ends_the_reading() {
    let (mut farm, others) = farm_and_others();
    farm.never_asks = true;
    let until = Until {
        by: None,
        stop: StopSignal::new().with_time(Instant::now()),
    };
    let mut far = far_ends_of_a_call::<Open>(&others);
    let late = read_for_the_one_here(&mut far, "farm", &farm, &until).unwrap_err();
    assert!(
        late.words()
            .contains("dam was not read when the call's time ran out"),
        "{late:?}"
    );
}

/// A member the finder gave is let go while the others are read, and found again; one that rests on none stays held.
#[test]
fn a_design_the_finder_gave_is_let_go_while_the_others_are_read() {
    let (farm, mut others) = farm_and_others();
    others.designs.insert("farm".into(), farm.into());
    let held = others.find("farm", None).unwrap();
    let mut far = far_ends_of_a_call::<Open>(&others);
    let held = read_for_one_held(&mut far, "farm", held, &unhurried()).unwrap();
    assert_eq!(held.design().id, "farm");
    assert!(held.follow_the_record().is_ok());
    assert!(known(&far, "farm").is_some());
    let asked = taken(&others.log);
    assert_eq!(
        (asked[1].as_str(), asked[2].as_str()),
        ("let go farm", "find dam")
    );
    assert_eq!(asked.last().unwrap(), "find farm");
    // Read once for the call: it is given back as it is.
    let held = read_for_one_held(&mut far, "farm", held, &unhurried()).unwrap();
    drop(held);
    assert_eq!(taken(&others.log), ["let go farm"]);
    let held = others.find("mill", None).unwrap();
    let held = read_for_one_held(&mut far, "mill", held, &unhurried()).unwrap();
    drop(held);
    assert_eq!(taken(&others.log), ["find mill", "let go mill"]);
}

/// A write has what it names read beside what the design rests on: a reference it keeps, by its id, and a record named
/// with its design. What the design rests on already is read once, and an id that is no reference of its is nothing.
#[test]
fn what_a_write_names_elsewhere_is_read_too() {
    let (mut farm, others) = farm_and_others();
    farm.rests_on = vec![DAM.0];
    let args = json!({
        "premises": [DAM.0, DAM_TOO.0, "xref:no:one", "req:here"],
        "links": [{"other_design": "mill", "other_id": "req:sail"}],
    });
    let named = NamedElsewhere::in_arguments(args.as_object().unwrap());
    let mut far = far_ends_of_a_write::<Open>(&others, named);
    let beside = read_for_the_one_here(&mut far, "farm", &farm, &unhurried()).unwrap();
    assert_eq!(
        taken(&others.log),
        [
            "find dam",
            "dam reads req:wall, req:rock",
            "let go dam",
            "find mill",
            "mill reads req:sail",
            "let go mill",
        ]
    );
    let said = said(&beside.unwrap());
    let named = said.split("named:").nth(1).unwrap();
    assert!(
        named.contains(DAM_TOO.0) && named.contains("xref:mill:req:sail"),
        "{said}"
    );
    assert!(
        !named.contains(DAM.0) && !said.contains("xref:no:one"),
        "{said}"
    );
}

/// The stand-in answers what the trait asks as an open design does, so that the checks above ask what the program asks.
#[test]
fn the_stand_in_keeps_what_is_put_round_its_view() {
    let (farm, _) = farm_and_others();
    let stop = StopSignal::new();
    let view = farm.view(
        stop.clone(),
        Some(Beside::of(crate::stand_ins::Marked("beside"))),
    );
    let marked: &crate::stand_ins::Marked = graph::Reader::beside(&view).unwrap().get().unwrap();
    assert_eq!(marked.0, "beside");
    assert_eq!(farm.references(&view).unwrap().len(), 3);
    assert_eq!(farm.stands_for(&view, MILL.0).unwrap().unwrap().0, "mill");
    assert_eq!(
        farm.read_for_another(&view, &["req:a".into()])
            .unwrap()
            .len(),
        1
    );
    stop.raise();
    assert!(farm.references(&view).is_err());
}
