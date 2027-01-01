//! The calculation unit on the stand-in design, through the two constructors that hand it a calculation. The design in
//! these tests is a small drone: its battery and what it draws, and the time it flies on them.

use graph::stand_in::{StandInBatch, StandInDesign};
use search::stand_in::StandInSearch;
use serde_json::{Value as Json, json};

use super::*;
use crate::constraint::{self, AddConstraint};
use crate::decision::{self, AddDecision};
use crate::testing::{batch, empty, put, refusal};

fn drone() -> (StandInDesign, StandInSearch) {
    // A rule is registered before anything is written, so the design is put together here.
    let d = empty();
    register(&d).unwrap();
    put(&d, "Contributor", "who:owner", &[("name", "The Owner")]);
    let types: Vec<String> = schema::the_schema()
        .record_types()
        .map(str::to_string)
        .collect();
    let s = StandInSearch::over(&types);
    let mut b = batch(&d);
    for (id, name, limit, unit) in [
        ("con:capacity", "What the battery holds", 5200.0, "mAh"),
        ("con:draw", "What the motors draw in a hover", 18.0, "A"),
    ] {
        let q = quantity(
            json!({"id": id, "name": name, "statement": name, "limit": limit, "unit": unit,
                "limit_source": "the maker's data sheet", "direction": "setpoint"}),
        );
        constraint::add(&mut b, &s, q, &[]).unwrap();
    }
    b.commit().unwrap();
    (d, s)
}

fn quantity(args: Json) -> AddConstraint {
    serde_json::from_value(args).unwrap()
}

fn choice(args: Json) -> AddDecision {
    serde_json::from_value(args).unwrap()
}

/// The time in the air, worked out from the two quantities.
fn in_the_air() -> AddConstraint {
    quantity(json!({
        "id": "con:in-the-air", "name": "Time in the air", "statement": "How long it hovers on one charge.", "unit": "min",
        "calculation": {"formula": "capacity / draw", "result": "in_the_air",
            "inputs": [{"name": "capacity", "from": "con:capacity"}, {"name": "draw", "from": "con:draw"}]}
    }))
}

fn limit(b: &StandInBatch, id: &str) -> f64 {
    let q = b.record(names::record::CONSTRAINT, id).unwrap().unwrap();
    q.properties["limit"].as_f64().unwrap()
}

fn revise(b: &mut StandInBatch, s: &StandInSearch, args: Json) {
    constraint::add(b, s, quantity(args), &[]).unwrap();
}

#[test]
fn a_quantity_is_worked_out_in_the_call_that_saves_it_and_its_calculation_is_kept() {
    let (d, s) = drone();
    let mut b = batch(&d);
    let added = constraint::add(&mut b, &s, in_the_air(), &[]).unwrap();
    let p = &added.record.properties;
    assert_eq!(p["unit"], Value::String("min".into()));
    assert_eq!(p["direction"], Value::String("setpoint".into()));
    assert_eq!(p["limit_basis"], Value::String("computed".into()));
    assert!((limit(&b, "con:in-the-air") - 52.0 / 3.0).abs() < 1e-9);

    let out = added.worked_out.unwrap();
    assert_eq!(out.calculation, "art:calculation:con:in-the-air");
    assert_eq!(p["limit_source"], Value::String(out.calculation.clone()));
    assert_eq!(out.result, "in_the_air");
    assert_eq!(out.exact.as_deref(), Some("52/3 min"));
    let kept = b
        .record(names::record::ARTIFACT, &out.calculation)
        .unwrap()
        .unwrap();
    assert!(formula_kept(&kept).unwrap().contains("capacity / draw"));
    let quantity = b
        .record(names::record::CONSTRAINT, "con:in-the-air")
        .unwrap();
    assert_eq!(formula_kept(&quantity.unwrap()), None);
    assert!(out.inputs_without_source.is_empty(), "{out:?}");

    // What is kept can be run again by itself, and its checksum is the text's own.
    let kept = b
        .record(names::record::ARTIFACT, &out.calculation)
        .unwrap()
        .unwrap();
    let text = kept.properties["signature"].as_str().unwrap();
    assert!(matches!(
        calc::run_again(text, &Bounds::default()),
        Ok(calc::RanAgain::Same(_))
    ));
    let inside: Json = serde_json::from_str(text).unwrap();
    assert_eq!(
        inside["content_hash"],
        json!(kept.properties["checksum"].as_str().unwrap())
    );
    assert_eq!(
        inside["inputs"][0]["source"],
        json!({"design_quantity": "con:capacity"})
    );
    let used = b
        .link(names::link::DEPENDS_ON, &out.calculation, "con:capacity")
        .unwrap()
        .unwrap();
    assert_eq!(used.properties["value_used"], Value::Float(5200.0));
    assert_eq!(used.properties["input"], Value::String("capacity".into()));
    assert!(
        b.link(names::link::DOCUMENTS, &out.calculation, "con:in-the-air")
            .unwrap()
            .is_some()
    );
}

#[test]
fn a_decision_keeps_each_number_it_rests_on_under_its_name() {
    let (d, s) = drone();
    let mut b = batch(&d);
    let args = choice(json!({
        "id": "dec:battery", "name": "One battery", "decision": "One battery pack and no second one.",
        "calculations": [
            {"result": "in_the_air", "formula": "capacity / draw", "unit": "min",
             "inputs": [{"name": "capacity", "from": "con:capacity"}, {"name": "draw", "from": "con:draw"}]},
            {"result": "twice", "formula": "2 * capacity",
             "inputs": [{"name": "capacity", "value": "5200 mAh", "source": "the data sheet"}]},
            {"result": "guess", "formula": "a + 1 g", "inputs": [{"name": "a", "value": 3, "unit": "g"}]},
        ]
    }));
    let words = refusal(decision::add(&mut b, &s, "design", args.clone(), &[]));
    assert!(words.starts_with("`calculations[2]`"), "{words}");
    assert!(words.ends_with("Nothing was written"), "{words}");

    let mut args = args;
    args.calculations.as_mut().unwrap()[2].formula = "a * 2".into();
    let added = decision::add(&mut b, &s, "design", args, &[]).unwrap();
    let kept: Vec<(&str, &str)> = added
        .worked_out
        .iter()
        .map(|w| (w.calculation.as_str(), w.value.as_str()))
        .collect();
    assert_eq!(kept[1], ("art:calculation:dec:battery:twice", "10400 mAh"));
    assert_eq!(kept[2], ("art:calculation:dec:battery:guess", "6 g"));
    assert_eq!(added.worked_out[2].inputs_without_source, ["a"]);
    assert_eq!(
        resting_ids(&b, "art:calculation:dec:battery:in_the_air").unwrap(),
        ["dec:battery"]
    );
}

#[test]
fn a_changed_quantity_is_followed_through_every_number_that_rests_on_it() {
    let (d, s) = drone();
    let mut b = batch(&d);
    constraint::add(&mut b, &s, in_the_air(), &[]).unwrap();
    let there = json!({
        "id": "dec:range", "name": "How far", "decision": "It turns back at half the way.",
        "calculations": [{"result": "way", "formula": "t * v / 2", "unit": "km",
            "inputs": [{"name": "t", "from": "con:in-the-air"}, {"name": "v", "value": "9 m/s", "source": "the trial"}]}]
    });
    let added = decision::add(&mut b, &s, "design", choice(there), &[]).unwrap();
    assert_eq!(added.worked_out[0].value, "4.68 km");
    b.commit().unwrap();

    let mut b = batch(&d);
    revise(&mut b, &s, json!({"id": "con:draw", "limit": 26.0}));
    assert_eq!(limit(&b, "con:in-the-air"), 12.0);
    let followed = followed(&b, &[]).unwrap();
    let said: Vec<(&str, &str, Option<&str>)> = followed
        .iter()
        .map(|f| (f.result.as_str(), f.was.as_str(), f.now.as_deref()))
        .collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said.contains(&("way", "4.68 km", Some("3.24 km"))),
        "{said:?}"
    );
    let way = followed.iter().find(|f| f.result == "way").unwrap();
    assert_eq!(way.rests_on_it, ["dec:range"]);

    // What each used is what it holds now, so nothing reads as owed a re-run; and what it was is kept.
    let l = b
        .link(
            names::link::DEPENDS_ON,
            "art:calculation:con:in-the-air",
            "con:draw",
        )
        .unwrap()
        .unwrap();
    assert_eq!(l.properties["value_used"], Value::Float(26.0));
    for id in ["con:in-the-air", "art:calculation:con:in-the-air"] {
        let kept = b
            .links_out(id, Some(names::link::HAS_SNAPSHOT))
            .unwrap()
            .count();
        assert_eq!(kept, 1, "{id}");
    }
    // A write that moves no number sets nothing off.
    b.commit().unwrap();
    let mut b = batch(&d);
    revise(
        &mut b,
        &s,
        json!({"id": "con:draw", "name": "The draw in a hover"}),
    );
    assert!(super::followed(&b, &[]).unwrap().is_empty());
}

#[test]
fn a_unit_may_change_and_the_number_stays_the_same_quantity() {
    let (d, s) = drone();
    let mut b = batch(&d);
    constraint::add(&mut b, &s, in_the_air(), &[]).unwrap();
    revise(
        &mut b,
        &s,
        json!({"id": "con:capacity", "limit": 5.2, "unit": "Ah"}),
    );
    assert!((limit(&b, "con:in-the-air") - 52.0 / 3.0).abs() < 1e-9);
}

#[test]
fn a_calculation_that_cannot_be_worked_out_again_stands_and_says_why() {
    let (d, s) = drone();
    let mut b = batch(&d);
    constraint::add(&mut b, &s, in_the_air(), &[]).unwrap();
    b.commit().unwrap();
    let mut b = batch(&d);
    revise(&mut b, &s, json!({"id": "con:draw", "limit": 0.0}));
    assert!((limit(&b, "con:in-the-air") - 52.0 / 3.0).abs() < 1e-9);
    let f = followed(&b, &[]).unwrap();
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].now, None);
    assert!(
        f[0].not_worked_out.as_deref().unwrap().contains("zero"),
        "{f:?}"
    );
    let l = b
        .link(
            names::link::DEPENDS_ON,
            "art:calculation:con:in-the-air",
            "con:draw",
        )
        .unwrap()
        .unwrap();
    assert_eq!(l.properties["value_used"], Value::Float(18.0));
    // It follows again once it can.
    revise(&mut b, &s, json!({"id": "con:draw", "limit": 26.0}));
    assert_eq!(limit(&b, "con:in-the-air"), 12.0);
}

#[test]
fn no_number_rests_on_itself() {
    let (d, s) = drone();
    let mut b = batch(&d);
    constraint::add(&mut b, &s, in_the_air(), &[]).unwrap();
    let round = quantity(
        json!({"id": "con:draw", "calculation": {"formula": "capacity / t",
        "inputs": [{"name": "capacity", "from": "con:capacity"}, {"name": "t", "from": "con:in-the-air"}]}}),
    );
    let words = refusal(constraint::add(&mut b, &s, round, &[]));
    assert!(words.contains("would rest on itself"), "{words}");
    let own = quantity(
        json!({"id": "con:in-the-air", "calculation": {"formula": "2 * t",
        "inputs": [{"name": "t", "from": "con:in-the-air"}]}}),
    );
    assert!(refusal(constraint::add(&mut b, &s, own, &[])).contains("would rest on itself"));
}

#[test]
fn a_worked_out_number_is_not_written_over_by_hand() {
    let (d, s) = drone();
    let mut b = batch(&d);
    constraint::add(&mut b, &s, in_the_air(), &[]).unwrap();
    for by_hand in [
        json!({"id": "con:in-the-air", "limit": 20.0}),
        json!({"id": "con:in-the-air", "unit": "h"}),
    ] {
        let words = refusal(constraint::add(&mut b, &s, quantity(by_hand), &[]));
        assert!(words.contains("is worked out by"), "{words}");
    }
    // The same unit said again changes nothing, and a number with a new origin stands by itself from then on.
    revise(
        &mut b,
        &s,
        json!({"id": "con:in-the-air", "unit": "min", "name": "In the air"}),
    );
    revise(
        &mut b,
        &s,
        json!({"id": "con:in-the-air", "limit": 16.5, "limit_basis": "measured", "limit_source": "the trial flight"}),
    );
    revise(&mut b, &s, json!({"id": "con:draw", "limit": 26.0}));
    assert_eq!(limit(&b, "con:in-the-air"), 16.5);
}

#[test]
fn what_is_wrong_with_a_calculation_is_said_and_nothing_is_written() {
    let (d, s) = drone();
    let mut b = batch(&d);
    let ask = |calculation: Json| {
        quantity(json!({"id": "con:x", "name": "x", "statement": "x", "calculation": calculation}))
    };
    for (calculation, says) in [
        (
            json!({"formula": "a", "inputs": [{"name": "a"}]}),
            "has no value",
        ),
        (
            json!({"formula": "a", "inputs": [{"name": "a", "from": "con:none"}]}),
            "no quantity of this design",
        ),
        (
            json!({"formula": "a", "inputs": [{"name": "a", "from": "con:draw", "unit": "A"}]}),
            "leave those out",
        ),
        (
            json!({"formula": "a + b", "inputs": [{"name": "a", "from": "con:draw"}, {"name": "b", "from": "con:draw"}]}),
            "use one name",
        ),
        (
            json!({"formula": "a + b", "inputs": [{"name": "a", "from": "con:draw"}, {"name": "b", "value": "1 g"}]}),
            "cannot be worked out",
        ),
        (
            json!({"formula": "a > 3 A", "inputs": [{"name": "a", "from": "con:draw"}]}),
            "`calculation`",
        ),
        (
            json!({"formula": "a > b", "inputs": [{"name": "a", "from": "con:draw"}, {"name": "b", "value": "3 A"}]}),
            "a limit is a number",
        ),
        (
            json!({"formula": "sqrt(a)", "inputs": [{"name": "a", "from": "con:draw"}]}),
            "flo2-calc",
        ),
    ] {
        let words = refusal(constraint::add(&mut b, &s, ask(calculation.clone()), &[]));
        assert!(words.contains(says), "{calculation}: {words}");
        assert!(words.ends_with("Nothing was written"), "{words}");
    }
    let mut both = ask(json!({"formula": "a", "inputs": [{"name": "a", "from": "con:draw"}]}));
    both.limit = Some(3.0);
    assert!(refusal(constraint::add(&mut b, &s, both, &[])).contains("leave `limit` out"));
    assert!(
        b.record(names::record::CONSTRAINT, "con:x")
            .unwrap()
            .is_none()
    );
    assert!(
        b.record(names::record::ARTIFACT, "art:calculation:con:x")
            .unwrap()
            .is_none()
    );
}

/// A record read whole says that its calculation holds; changed by hand, it says what differs, in the text or beside it;
/// and an Artifact that keeps no calculation says nothing.
#[test]
fn a_kept_calculation_read_whole_is_run_again() {
    let (d, s) = drone();
    let mut b = batch(&d);
    constraint::add(&mut b, &s, in_the_air(), &[]).unwrap();
    let read = |b: &dyn Writer| -> Json {
        let read = b.reading(names::record::ARTIFACT, "art:calculation:con:in-the-air");
        let fields = read.unwrap().unwrap().fields;
        let field = fields.into_iter().find(|(name, _)| name == "run_again");
        serde_json::to_value(field.expect("run_again").1).unwrap()
    };
    let holds = read(&b);
    assert_eq!(holds["reads"], "holds", "{holds}");
    assert_eq!(holds["gives"][0]["result"], "in_the_air");
    assert!(holds.get("says").is_none());
    let kept = b.record(names::record::ARTIFACT, "art:calculation:con:in-the-air");
    let kept = kept.unwrap().unwrap().properties;
    let value = holds["gives"][0]["value"].as_str().unwrap().to_string();
    let mut by_hand = |key: &str, now: String| {
        let mut other = kept.clone();
        other.insert(key.into(), Value::String(now));
        b.put_record(
            names::record::ARTIFACT,
            "art:calculation:con:in-the-air",
            other,
            graph::Expect::Either,
        )
        .unwrap();
        read(&b)
    };
    let text = kept["signature"].as_str().unwrap();
    let another = by_hand("signature", text.replace(&value, "99 min"));
    assert_eq!(another["reads"], "differs", "{another}");
    assert!(another["says"].to_string().contains("99 min"), "{another}");
    let beside = by_hand("checksum", "sha256:00".into());
    assert_eq!(beside["reads"], "differs", "{beside}");
    let broken = by_hand("signature", text.replace("\"status\"", "\"state\""));
    assert_ne!(broken["reads"], "holds", "{broken}");
    let mut plain = kept.clone();
    plain.remove("signature");
    b.put_record(
        names::record::ARTIFACT,
        "art:plain",
        plain,
        graph::Expect::Either,
    )
    .unwrap();
    let plain = b.reading(names::record::ARTIFACT, "art:plain");
    assert!(plain.unwrap().unwrap().fields.is_empty());
}

/// The arithmetic of a kept calculation may be right and its number no longer the design's: a program that is to build by
/// it is told so on the record itself, and on each calculation that rests on it.
#[test]
fn a_kept_calculation_whose_inputs_moved_without_it_says_so_when_it_is_read() {
    let (d, s) = drone();
    let mut b = batch(&d);
    constraint::add(&mut b, &s, in_the_air(), &[]).unwrap();
    let twice = json!({"id": "dec:two-packs", "name": "Two packs", "decision": "Two packs are flown.",
        "calculations": [{"formula": "2 * one", "result": "both", "inputs": [{"name": "one", "from": "con:in-the-air"}]}]});
    decision::add(&mut b, &s, "design", choice(twice), &[]).unwrap();
    let read = |b: &dyn Writer, id: &str| -> Json {
        let fields = b.reading(names::record::ARTIFACT, id).unwrap().unwrap();
        let field = fields.fields.into_iter().find(|(n, _)| n == "run_again");
        serde_json::to_value(field.expect("run_again").1).unwrap()
    };
    let (air, both) = (
        "art:calculation:con:in-the-air",
        "art:calculation:dec:two-packs:both",
    );
    // A change that is followed leaves nothing to say.
    revise(&mut b, &s, json!({"id": "con:draw", "limit": 20.0}));
    for id in [air, both] {
        assert!(read(&b, id).get("inputs_moved").is_none());
    }
    // One that cannot be is said on the calculation, and on the one that rests on it.
    revise(&mut b, &s, json!({"id": "con:draw", "limit": 0.0}));
    let stale = read(&b, air);
    assert_eq!(stale["reads"], "holds", "{stale}");
    assert!(stale["inputs_moved"][0].as_str().unwrap().contains("zero"));
    let above = read(&b, both);
    let why = above["inputs_moved"][0].as_str().unwrap();
    assert!(why.contains(air) && why.contains("zero"), "{above}");
    revise(&mut b, &s, json!({"id": "con:draw", "limit": 26.0}));
    for id in [air, both] {
        assert!(read(&b, id).get("inputs_moved").is_none());
    }
    // Nor is a number the design's when what it took has left it.
    b.delete_record(names::record::CONSTRAINT, "con:capacity")
        .unwrap();
    let gone = read(&b, air);
    let why = gone["inputs_moved"][0].as_str().unwrap();
    assert!(why.contains("con:capacity"), "{gone}");
}

/// A part's share of a budget that names a quantity takes its number, in the budget's unit, and moves with it, also when
/// the quantity is itself worked out; one that says another number is left as somebody said it.
#[test]
fn a_share_of_a_budget_follows_the_quantity_it_names() {
    let (d, s) = drone();
    for part in ["cmp:frame", "cmp:motors", "cmp:battery"] {
        put(
            &d,
            "Component",
            part,
            &[("name", part), ("purpose", "a part of it")],
        );
    }
    let mut b = batch(&d);
    for q in [
        json!({"id": "con:one-motor", "name": "One motor", "statement": "One motor weighs this.", "limit": 20.0, "unit": "g",
            "limit_source": "weighed", "direction": "setpoint"}),
        json!({"id": "con:motors", "name": "The motors", "statement": "The four motors weigh this.", "unit": "g",
            "direction": "setpoint", "calculation": {"formula": "4 * one", "inputs": [{"name": "one", "from": "con:one-motor"}]}}),
        json!({"id": "con:mass", "name": "All-up mass", "statement": "It weighs no more than this.", "limit": 0.25,
            "unit": "kg", "constrains": [
                {"target_id": "cmp:motors", "source": "con:motors"},
                {"target_id": "cmp:frame", "source": "con:one-motor", "contribution": 0.03, "unit": "kg"},
                {"target_id": "cmp:battery", "source": "the data sheet"}]}),
    ] {
        constraint::add(&mut b, &s, quantity(q), &[]).unwrap();
    }
    let share = |b: &StandInBatch, part: &str| {
        let l = b.link("CONSTRAINS", "con:mass", part).unwrap().unwrap();
        let number = l.properties.get("contribution").and_then(Value::as_f64);
        let unit = text(&l.properties, "unit").map(str::to_string);
        (number, unit)
    };
    let kg = Some("kg".to_string());
    assert_eq!(share(&b, "cmp:motors"), (Some(0.08), kg.clone()));
    assert_eq!(share(&b, "cmp:battery"), (None, None));
    let rests =
        |b: &StandInBatch, on: &str| b.link("DEPENDS_ON", "con:mass", on).unwrap().is_some();
    assert!(rests(&b, "con:motors") && !rests(&b, "con:one-motor"));

    revise(&mut b, &s, json!({"id": "con:one-motor", "limit": 25.0}));
    assert_eq!(share(&b, "cmp:motors"), (Some(0.1), kg.clone()));
    assert_eq!(share(&b, "cmp:frame"), (Some(0.03), kg));

    // A quantity that holds no number any more leaves its part with none, and the link says where it is to come from.
    let gone = quantity(json!({"id": "con:motors", "limit_source": "to be weighed"}));
    constraint::add(&mut b, &s, gone, &["limit".to_string()]).unwrap();
    assert_eq!(share(&b, "cmp:motors").0, None);
}
