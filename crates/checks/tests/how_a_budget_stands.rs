//! How a budget stands, in numbers, and which budgets a write moved (detailed design 7, "How each budget stands"), on
//! stand-ins: a small drone and what it may weigh, and a journey and how long it may take.

use checks::reports::budgets::{BudgetStands, moved, of_the_design};
use graph::stand_in::StandInReader;
use graph::{Change, Properties, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

fn share(number: f64, unit: &str, source: &str) -> Properties {
    props! {"contribution" => number, "unit" => unit, "source" => source}
}

/// The drone: 250 g at most, 20 g of it kept free; a frame, motors and a battery that say what they weigh.
fn drone(battery: Properties) -> StandInReader {
    let mut d = StandInReader::new().with_record(
        record::CONSTRAINT,
        "con:mass",
        props! {"name" => "All-up mass", "limit" => 250.0, "unit" => "g", "direction" => "maximum", "margin" => 20.0},
    );
    for part in ["cmp:battery", "cmp:frame", "cmp:motors"] {
        d = d.with_record(record::COMPONENT, part, props! {"name" => part});
    }
    d.with_link(
        link::CONSTRAINS,
        "con:mass",
        "cmp:frame",
        share(60.0, "g", "con:frame"),
    )
    .with_link(
        link::CONSTRAINS,
        "con:mass",
        "cmp:motors",
        share(80.0, "g", "con:motors"),
    )
    .with_link(link::CONSTRAINS, "con:mass", "cmp:battery", battery)
}

fn stand(d: &StandInReader) -> Vec<BudgetStands> {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    of_the_design(d, &kept).unwrap()
}

#[test]
fn a_budget_says_its_total_what_is_left_and_whether_its_margin_is_kept() {
    let budget = stand(&drone(share(85.0, "g", "the data sheet"))).remove(0);
    assert_eq!((budget.total, budget.left), (Some(225.0), Some(25.0)));
    assert_eq!(
        (budget.reads, budget.margin_is_kept),
        ("within", Some(true))
    );
    assert_eq!(budget.parts, 3);
    let budget = stand(&drone(share(95.0, "g", "the data sheet"))).remove(0);
    assert_eq!((budget.left, budget.reads), (Some(15.0), "within"));
    assert_eq!(budget.margin_is_kept, Some(false));
    let budget = stand(&drone(share(120.0, "g", "the data sheet"))).remove(0);
    assert_eq!((budget.left, budget.reads), (Some(-10.0), "exceeded"));
}

#[test]
fn each_part_that_says_nothing_or_nothing_usable_is_named() {
    let battery = || vec!["cmp:battery".to_string()];
    let none = stand(&drone(props! {})).remove(0);
    assert_eq!(
        (none.parts_with_no_value, none.reads),
        (battery(), "incomplete")
    );
    let unsourced = stand(&drone(props! {"contribution" => 80.0, "unit" => "g"})).remove(0);
    assert_eq!(unsourced.parts_with_no_source, battery());
    let ounces = stand(&drone(share(3.0, "oz", "the data sheet"))).remove(0);
    assert_eq!(ounces.parts_in_another_unit, battery());
    assert_eq!(ounces.total, Some(140.0), "it is left out of the total");
}

/// Parts that meet a limit to the last digit meet it, however they are kept: a sum, a chain of steps one after another, a
/// margin asked for, and a minimum. Added in binary each of these reads as crossed.
#[test]
fn a_budget_that_is_exactly_met_is_met() {
    let of_two = |quantity: Properties, first: f64, second: f64| {
        StandInReader::new()
            .with_record(record::CONSTRAINT, "con:cost", quantity)
            .with_record(record::COMPONENT, "cmp:a", props! {"name" => "A"})
            .with_record(record::COMPONENT, "cmp:b", props! {"name" => "B"})
            .with_link(link::DEPENDS_ON, "cmp:b", "cmp:a", props! {})
            .with_link(
                link::CONSTRAINS,
                "con:cost",
                "cmp:a",
                share(first, "h", "who:planner"),
            )
            .with_link(
                link::CONSTRAINS,
                "con:cost",
                "cmp:b",
                share(second, "h", "who:planner"),
            )
    };
    for judged_on in ["sum", "path"] {
        let met =
            props! {"name" => "Time", "limit" => 0.3, "unit" => "h", "composition" => judged_on};
        let budget = stand(&of_two(met, 0.1, 0.2)).remove(0);
        assert_eq!(budget.judged_on, judged_on);
        assert_eq!((budget.total, budget.left), (Some(0.3), Some(0.0)));
        assert_eq!(budget.reads, "within");
    }
    let with_margin = props! {"name" => "Time", "limit" => 0.5, "unit" => "h", "margin" => 0.2};
    let budget = stand(&of_two(with_margin, 0.1, 0.2)).remove(0);
    assert_eq!(
        (budget.left, budget.margin_is_kept),
        (Some(0.2), Some(true))
    );
    let at_least =
        props! {"name" => "Rest", "limit" => 0.8, "unit" => "h", "direction" => "minimum"};
    let budget = stand(&of_two(at_least, 0.7, 0.1)).remove(0);
    assert_eq!((budget.left, budget.reads), (Some(0.0), "within"));
}

/// A journey that must leave an hour at least: a minimum has left what is over it. A value a thing is held at, and a limit
/// no part says anything against, are no budgets.
#[test]
fn a_minimum_is_read_from_the_other_side_and_what_is_no_budget_is_left_out() {
    let d = StandInReader::new()
        .with_record(record::COMPONENT, "cmp:lunch", props! {"name" => "Lunch"})
        .with_record(
            record::CONSTRAINT,
            "con:rest",
            props! {"name" => "Rest on the way", "limit" => 1.0, "unit" => "h", "direction" => "minimum"},
        )
        .with_link(link::CONSTRAINS, "con:rest", "cmp:lunch", share(1.5, "h", "who:planner"))
        .with_record(
            record::CONSTRAINT,
            "con:speed",
            props! {"name" => "Cruise", "limit" => 90.0, "unit" => "km/h", "direction" => "setpoint"},
        )
        .with_link(link::CONSTRAINS, "con:speed", "cmp:lunch", share(90.0, "km/h", "who:planner"))
        .with_record(record::CONSTRAINT, "con:height", props! {"name" => "Height", "limit" => 2.0})
        .with_link(link::CONSTRAINS, "con:height", "cmp:lunch", props! {});
    let found = stand(&d);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].budget.as_str(), found[0].left),
        ("con:rest", Some(0.5))
    );
}

#[test]
fn a_write_names_the_budget_it_moved_what_it_was_and_the_decisions_on_it() {
    let joined = |d: StandInReader| {
        d.with_record(
            record::DECISION,
            "dec:cell",
            props! {"name" => "This cell", "status" => "accepted"},
        )
        .with_record(
            record::ARTIFACT,
            "art:calculation:spare",
            props! {"name" => "What is spare"},
        )
        .with_link(
            link::DEPENDS_ON,
            "art:calculation:spare",
            "con:mass",
            props! {"used_basis" => "current", "input" => "limit"},
        )
        .with_link(
            link::DOCUMENTS,
            "art:calculation:spare",
            "dec:cell",
            props! {},
        )
    };
    let before = joined(drone(share(80.0, "g", "the data sheet")));
    let after = joined(drone(share(95.0, "g", "the data sheet")));
    let link_changed = [Change::LinkChanged {
        link_type: link::CONSTRAINS.into(),
        from: "con:mass".into(),
        to: "cmp:battery".into(),
    }];
    let found = moved(&before, &after, &link_changed).unwrap();
    assert_eq!(found.len(), 1);
    let was = found[0].was.as_ref().unwrap();
    assert_eq!((was.total, found[0].now.total), (Some(220.0), Some(235.0)));
    assert_eq!(found[0].now.rests_on_it, ["dec:cell"]);
    // The same reading before and after is no news, and neither is a change elsewhere.
    assert!(moved(&after, &after, &link_changed).unwrap().is_empty());
    assert!(moved(&before, &after, &[]).unwrap().is_empty());
}

/// A part that is withdrawn takes its share with it, and the write that withdrew it says so.
#[test]
fn withdrawing_a_part_moves_the_budgets_that_bind_it() {
    let decided = |status: &str| {
        drone(share(80.0, "g", "the data sheet"))
            .with_record(
                record::DECISION,
                "dec:no-battery",
                props! {"name" => "On a cable", "status" => status},
            )
            .with_link(link::OBSOLETES, "dec:no-battery", "cmp:battery", props! {})
    };
    let changes = [Change::RecordChanged {
        record_type: record::DECISION.into(),
        id: "dec:no-battery".into(),
        properties: vec!["status".into()],
    }];
    let found = moved(&decided("proposed"), &decided("accepted"), &changes).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].now.total, found[0].now.parts), (Some(140.0), 2));
}
