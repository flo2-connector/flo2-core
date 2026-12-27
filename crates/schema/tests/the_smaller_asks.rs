//! The asks of `schema` that only the modules above made of it until 2026-12-23, each asked here once: what a value
//! is, a type found by its code, which records a definition's properties name, and how a link type is read.

use std::collections::BTreeMap;

use schema::hints::{declared_refs, realizes_target_hint, widen_whole_numbers};
use schema::{
    DeliberateOpenness, LinkReading, Properties, Reading, ReadingSplit, Value, dates, the_schema,
};

#[test]
fn a_value_answers_as_its_own_kind_and_as_no_other() {
    let text = Value::from("a");
    let all = [
        (Value::Null, "null"),
        (Value::Bool(true), "bool"),
        (Value::Int(3), "int"),
        (Value::Float(0.5), "float"),
        (text.clone(), "string"),
        (Value::List(vec![text]), "list"),
        (Value::Map(BTreeMap::new()), "map"),
    ];
    for (value, kind) in &all {
        assert_eq!(value.type_name(), *kind);
        assert_eq!(value.is_null(), *kind == "null");
        assert_eq!(value.as_bool(), (*kind == "bool").then_some(true));
        assert_eq!(value.as_i64(), (*kind == "int").then_some(3));
        // A whole number reads as a decimal one too.
        let number = match *kind {
            "int" => Some(3.0),
            "float" => Some(0.5),
            _ => None,
        };
        assert_eq!(value.as_f64(), number);
    }
}

#[test]
fn a_type_is_found_by_its_code_as_the_kind_of_type_it_is() {
    let schema = the_schema();
    let code = |name| schema.type_code(name).expect("a declared type").bytes();
    assert_eq!(
        schema.record_type_coded(code("Requirement")),
        Some("Requirement")
    );
    assert_eq!(schema.link_type_coded(code("Requirement")), None);
    assert_eq!(schema.link_type_coded(code("SATISFIES")), Some("SATISFIES"));
    assert_eq!(schema.record_type_coded(code("SATISFIES")), None);
    assert_eq!(schema.record_type_coded([0; 8]), None);
}

#[test]
fn today_is_a_day_that_reads_as_one() {
    let today = dates::today_utc();
    assert!(
        dates::parse_day(&today) >= dates::parse_day("2026-12-23"),
        "{today}"
    );
}

#[test]
fn the_records_a_definitions_properties_name_are_read_from_the_values_held() {
    let schema = the_schema();
    let definition = schema.record_type("Question").expect("a declared type");
    let mut held = Properties::new();
    held.insert("asked_of".into(), "con:someone".into());
    held.insert("name".into(), "who decides".into());
    assert_eq!(
        declared_refs(&definition.properties, &held),
        [("asked_of".to_string(), "con:someone".to_string())]
    );
    held.insert("asked_of".into(), "".into());
    assert_eq!(declared_refs(&definition.properties, &held), []);
}

#[test]
fn a_file_is_told_what_was_meant_for_a_target_it_may_not_realize() {
    assert_eq!(realizes_target_hint("Capability"), None);
    let check = realizes_target_hint("Verification").expect("a check is implemented");
    assert!(check.contains("IMPLEMENTS"), "{check}");
}

#[test]
fn an_end_open_on_purpose_covers_the_types_it_names_and_an_empty_side_every_type() {
    let declared = DeliberateOpenness {
        from: vec!["Component".to_string()],
        to: Vec::new(),
    };
    assert!(declared.covers("Component", "Requirement"));
    assert!(!declared.covers("Decision", "Requirement"));
    // A match is exact when both its ends name their type, and not when one only accepts every type.
    let between = the_schema()
        .link_types_between("Verification", "Requirement")
        .expect("two declared types");
    let (exact, open): (Vec<_>, Vec<_>) = between.matches.iter().partition(|m| m.is_exact());
    assert!(exact.iter().any(|m| m.spec.link_type == "VERIFIES"));
    let both = |m: &&schema::LinkTypeMatch| {
        m.from_match == schema::EndMatch::Exact && m.to_match == schema::EndMatch::Exact
    };
    assert!(!open.is_empty() && exact.iter().all(both) && !open.iter().any(both));
}

#[test]
fn a_link_is_read_by_its_types_reading_or_by_the_one_its_value_selects() {
    let part = Reading {
        form: "primitive".to_string(),
        primitive: Some("part-of".to_string()),
        inverse: true,
        ..Reading::default()
    };
    let not_a_part = Reading {
        negated: true,
        ..part.clone()
    };
    assert!(part.uses("part-of") && !part.uses("causes"));
    assert!(
        !not_a_part.uses("part-of"),
        "a negated reading asserts nothing"
    );
    assert_eq!(part.summary(), "part-of⁻¹");
    assert_eq!(not_a_part.summary(), "¬part-of⁻¹");

    let reading = LinkReading {
        reading: part.clone(),
        splits: vec![ReadingSplit {
            property: "stance".to_string(),
            values: BTreeMap::from([("against".to_string(), not_a_part.clone())]),
            note: None,
        }],
        ..LinkReading::default()
    };
    assert!(reading.uses("part-of"));
    assert_eq!(reading.summary(), "part-of⁻¹ | by stance");
    let held = |value: &str| {
        let value = value.to_string();
        move |_: &str| vec![value.clone()]
    };
    assert_eq!(reading.resolve(held("against")), [not_a_part]);
    assert_eq!(reading.resolve(held("for")), [part]);
}

#[test]
fn a_whole_number_is_widened_where_the_files_declare_a_number() {
    let schema = the_schema();
    let assessed = schema
        .record_type("DimensionAssessment")
        .expect("a declared type");
    let mut given = Properties::new();
    given.insert("confidence".to_string(), Value::Int(1));
    given.insert("not_declared".to_string(), Value::Int(1));
    widen_whole_numbers(&assessed.properties, &mut given);
    assert_eq!(given["confidence"], Value::Float(1.0));
    assert_eq!(given["not_declared"], Value::Int(1));
}
