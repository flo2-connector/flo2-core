//! What a design holds that may belong wholly to one design below it (detailed design 7, "What may belong to a design
//! below"), on stand-ins: a mill whose dam and wheel are told in designs of their own.

use checks::belongs_here_id;
use checks::reports::lives_lower::{Sign, lives_lower, written_lower};
use graph::stand_in::StandInReader;
use graph::{Change, Properties, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

const DAM: &str = "1111111111111111";
const WHEEL: &str = "2222222222222222";

fn pin(name: &str, of: &str, relation: &str) -> Properties {
    props! {"name" => name, "provider" => "beside it", "version" => "v1", "resource_type" => "design-dependency",
    "member_relation" => relation, "dependency_graph_id" => of}
}

fn need(name: &str, statement: &str) -> Properties {
    props! {"name" => name, "statement" => statement, "status" => "accepted"}
}

fn mill() -> StandInReader {
    StandInReader::new()
        .with_record(
            record::RESOURCE,
            "dep:dam",
            pin("The dam, upstream", DAM, "part_of"),
        )
        .with_record(
            record::RESOURCE,
            "dep:wheel",
            pin("water wheel", WHEEL, "part_of"),
        )
        .with_record(
            record::RESOURCE,
            "dep:river",
            pin("river", "3333333333333333", "uses"),
        )
}

fn found(d: &StandInReader) -> Vec<(String, String, Sign)> {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    let rows = lives_lower(d, &kept).unwrap().into_iter();
    rows.map(|one| (one.id, one.design, one.sign)).collect()
}

#[test]
fn a_need_that_names_one_design_below_is_asked_about_and_one_that_spans_two_or_names_none_is_not() {
    let d = mill()
        .with_record(
            record::REQUIREMENT,
            "req:a",
            need("A flood runs over the dam", "It runs over by itself."),
        )
        .with_record(
            record::REQUIREMENT,
            "req:b",
            need("The dam feeds the mill", "The water wheel turns by it."),
        )
        .with_record(
            record::REQUIREMENT,
            "req:c",
            need("Flour is dry", "The dam is far from it."),
        )
        .with_record(
            record::REQUIREMENT,
            "req:d",
            need("The dam-keeper sleeps", "At night."),
        )
        .with_record(
            record::REQUIREMENT,
            "req:e",
            need("The river runs by", "All year."),
        )
        .with_record(
            record::REQUIREMENT,
            "req:f",
            need("The Water Wheel's oak lasts", "Ten years."),
        );
    let dam = ("req:a".into(), DAM.into(), Sign::NamesIt);
    let wheel = ("req:f".into(), WHEEL.into(), Sign::NamesIt);
    assert_eq!(found(&d), [dam, wheel]);
}

#[test]
fn a_need_all_of_which_a_part_with_its_own_design_delivers_is_asked_about() {
    let part = |name: &str| props! {"name" => name};
    let d = mill()
        .with_record(record::COMPONENT, "cmp:wall", part("Wall"))
        .with_record(record::COMPONENT, "cmp:gate", part("Gate"))
        .with_record(record::COMPONENT, "cmp:stones", part("Stones"))
        .with_link(link::CONTAINS, "cmp:wall", "dep:dam", props! {})
        .with_link(link::CONTAINS, "cmp:wall", "cmp:gate", props! {})
        .with_record(
            record::REQUIREMENT,
            "req:water",
            need("Water is held back", "All summer."),
        )
        .with_record(record::CAPABILITY, "cap:hold", part("Hold"))
        .with_link(link::SATISFIES, "cap:hold", "req:water", props! {})
        .with_link(link::ALLOCATED_TO, "cap:hold", "cmp:gate", props! {});
    assert_eq!(
        found(&d),
        [("req:water".into(), DAM.into(), Sign::DeliveredThere)]
    );
    let elsewhere = d
        .with_record(record::CAPABILITY, "cap:grind", part("Grind"))
        .with_link(link::SATISFIES, "cap:grind", "req:water", props! {});
    assert_eq!(found(&elsewhere), [], "a function in no part yet");
    let spans = elsewhere.with_link(link::ALLOCATED_TO, "cap:grind", "cmp:stones", props! {});
    assert_eq!(found(&spans), [], "another part delivers some of it");
}

#[test]
fn what_is_settled_is_not_asked_about() {
    let named = || need("A flood runs over the dam", "It runs over by itself.");
    let d = || mill().with_record(record::REQUIREMENT, "req:a", named());
    assert_eq!(found(&d()).len(), 1);

    let ack = belongs_here_id("req:a").replace("gap:", "decision:ack:");
    let stays = props! {"name" => "It stays", "status" => "accepted", "decision" => "The whole mill rests on it."};
    let answered = d().with_record(record::DECISION, &ack, stays);
    assert_eq!(found(&answered), [], "a person said it stays");

    let reference = props! {"name" => "there", "resource_type" => "design-node-reference",
    "design_graph_id" => DAM, "design_node_id" => "req:flood"};
    let xref = format!("xref:{DAM}:req:flood");
    let linked = d()
        .with_record(record::RESOURCE, &xref, reference)
        .with_link(link::DEPENDS_ON, "req:a", &xref, props! {});
    assert_eq!(found(&linked), [], "it refers to the one there");

    let mut dropped = named();
    dropped.extend(props! {"status" => "dropped"});
    assert_eq!(
        found(&mill().with_record(record::REQUIREMENT, "req:a", dropped)),
        []
    );
    let mut lemma = named();
    lemma.extend(props! {"statement_kind" => "lemma"});
    assert_eq!(
        found(&mill().with_record(record::REQUIREMENT, "req:a", lemma)),
        []
    );
    assert_eq!(
        found(&StandInReader::new().with_record(record::REQUIREMENT, "req:a", named())),
        [],
        "no part of it"
    );
}

/// A decision and a finding are asked about where they are written, and nothing of a write that made none is read.
#[test]
fn a_new_decision_or_finding_about_one_design_below_is_named_and_a_changed_one_is_not() {
    let made = |record_type: &str, id: &str| Change::RecordCreated {
        record_type: record_type.into(),
        id: id.into(),
    };
    let d = mill()
        .with_record(
            record::DECISION,
            "dec:stone",
            props! {"name" => "The dam is of stone", "decision" => "Not of oak."},
        )
        .with_record(
            record::TEMPORAL_FACT,
            "fact:leak",
            props! {"name" => "The water wheel leaks", "statement" => "At the rim."},
        )
        .with_record(
            record::DECISION,
            "dec:both",
            props! {"name" => "The dam comes first", "decision" => "Then the water wheel."},
        );
    let all = [
        made(record::DECISION, "dec:stone"),
        made(record::TEMPORAL_FACT, "fact:leak"),
        made(record::DECISION, "dec:both"),
        made(record::COMPONENT, "cmp:dam"),
    ];
    let rows = written_lower(&d, &all).unwrap();
    let rows: Vec<(&str, &str)> = rows
        .iter()
        .map(|r| (r.id.as_str(), r.called.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("dec:stone", "The dam, upstream"),
            ("fact:leak", "water wheel")
        ]
    );

    let changed = Change::RecordChanged {
        record_type: record::DECISION.into(),
        id: "dec:stone".into(),
        properties: vec!["decision".into()],
    };
    let before = d.counter().total();
    assert_eq!(
        written_lower(&d, &[changed, made(record::COMPONENT, "cmp:dam")]).unwrap(),
        []
    );
    assert_eq!(d.counter().total(), before, "nothing is read");
}
