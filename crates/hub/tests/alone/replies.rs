//! What a call through a hub, or on a person's own machine, says beside the designs' own answers: which design it ran on,
//! why it did not run, and a search over the designs one pins.

use std::time::Instant;

use hub::aim::{alone, hub_not_served, no_hub, pinned_not_read};
use hub::clock::Clock;
use hub::finder::Members;
use hub::pins::{Pinned, Pins};
use hub::together::{Answers, Part, held_to, ran_on, read_from_its_export};
use kinds::common::pin::Pin;
use serde_json::{Value, json};

#[test]
fn each_note_and_refusal_names_the_design_and_the_way_on() {
    let ran = ran_on("mill");
    assert!(ran.contains("design mill alone") && ran.contains("'mill:<id>'"));
    let read = read_from_its_export("mill", "mill.json");
    assert!(read.contains("design mill alone") && read.contains("export at mill.json"));
    assert_eq!(
        held_to("Beside it.", 9000, 8200),
        "Beside it. This reply was held to budget_chars 9000 with what the hub adds counted (each id's design prefix and \
         this note): the design was asked at 8200."
    );
    let not_read = pinned_not_read("get_node", "mill", "missing", "there is no file");
    assert_eq!(
        not_read,
        "REFUSED, and nothing ran: `get_node` was aimed at design mill (missing): there is no file."
    );
    let unlisted = no_hub("get_node");
    assert!(unlisted.starts_with("REFUSED, and nothing ran: `member`"));
    assert!(unlisted.contains("this call to `get_node` was not made through one"));
    let refused = hub_not_served("mill", "no gateway is trusted");
    assert!(refused.contains("names design mill") && refused.ends_with("no gateway is trusted."));
    let ran = alone("H", "no gateway is trusted");
    assert!(ran.contains("does not serve one: no gateway is trusted"));
    assert!(ran.ends_with("design H alone."));
}

fn pinned(design: &str, export: Option<&str>) -> Pin {
    Pin {
        id: format!("dep:{design}"),
        name: format!("the {design}"),
        graph_id: Some(design.into()),
        design_export: export.map(Into::into),
        ..Pin::default()
    }
}

fn hits(of: &[(&str, f64)], not_searched: Value) -> Part {
    let hits: Vec<Value> = of
        .iter()
        .map(|(id, score)| json!({"node_id": id, "score": score}))
        .collect();
    Part::Data(json!({"hits": hits, "limit": 2, "searched": 10, "not_searched": not_searched}))
}

/// The hub's farm pins the mill, by an export that reads, and the dam, by one that does not; the mill pins the dam, the
/// farm and the lake.
fn search(farm: &[(&str, f64)], mill: &[(&str, f64)]) -> (Value, String) {
    let pins = Pins::of(
        "farm".into(),
        vec![
            pinned("mill", Some("mill.json")),
            pinned("dam", Some("dam.json")),
        ],
    );
    let searched: Vec<&Pinned> = vec![pins.named("mill").unwrap()];
    let missed = pins
        .named("dam")
        .unwrap()
        .not_searched("missing", "it is gone".into());
    let members = Members {
        hub: "farm".into(),
        named: vec!["mill".into()],
        readable: vec!["mill".into()],
        not_readable: Vec::new(),
    };
    let mut answers = Answers::new(
        "search_design",
        &members,
        Clock::start(Instant::now(), None),
    );
    let of_the_farm = json!([{"design": "mill"}, {"design": "dam"}]);
    let of_the_mill = json!([{"design": "dam"}, {"design": "farm"}, {"design": "lake"}]);
    answers.answered("farm", hits(farm, of_the_farm));
    answers.answered("mill", hits(mill, of_the_mill));
    answers.over_pins(&pins, &searched, vec![missed])
}

#[test]
fn a_search_over_the_designs_one_pins_is_one_list_and_names_what_was_left_out() {
    let (reply, sentence) = search(
        &[("req:a", 1.0)],
        &[("mill:req:b", 3.0), ("mill:req:c", 0.5)],
    );
    let found = reply["hits"].as_array().unwrap();
    let found: Vec<_> = found
        .iter()
        .map(|h| (&h["node_id"], &h["design"]))
        .collect();
    assert_eq!(
        json!(found),
        json!([["mill:req:b", "mill"], ["req:a", "farm"]])
    );
    assert_eq!(
        (&reply["hits_withheld"], &reply["searched"]),
        (&json!(1), &json!(20))
    );
    assert_eq!(reply["read_from"], json!({"mill": "mill.json"}));
    assert_eq!(reply["design_names"], json!({"mill": "the mill"}));
    // The dam once, as the farm's own pin, and the lake as one the mill pins, which is not followed; the farm is not
    // beyond itself.
    let left = reply["not_searched"].as_array().unwrap();
    let left: Vec<_> = left.iter().map(|p| (&p["design"], &p["state"])).collect();
    assert_eq!(
        json!(left),
        json!([["dam", "missing"], ["lake", "not_followed"]])
    );
    for only_of_a_hub in ["view", "unreachable", "not_searched_note", "empty_because"] {
        assert!(reply.get(only_of_a_hub).is_none(), "{only_of_a_hub}");
    }
    assert!(
        sentence.contains("1 pinned design(s) read") && sentence.contains("2 pinned design(s) not")
    );

    let (reply, _) = search(&[], &[]);
    let why = reply["empty_because"].as_str().unwrap();
    assert!(
        why.contains("this design and 1 pinned") && why.contains("2 design(s) it pins were NOT")
    );
}

/// The sentence is of the reply as it was sent, which may name fewer designs than answered, and says which were not
/// reached.
#[test]
fn the_sentence_of_a_merged_search_names_the_designs_the_reply_names() {
    let members = Members {
        hub: "farm".into(),
        named: vec!["mill".into(), "dam".into()],
        readable: vec!["mill".into(), "dam".into()],
        not_readable: Vec::new(),
    };
    let mut answers = Answers::new(
        "search_design",
        &members,
        Clock::start(Instant::now(), None),
    );
    let reply = json!({"designs_searched": ["farm", "mill"]});
    let whole = answers.search_sentence(&reply);
    assert!(whole.contains("over 2 design(s) (farm, mill)") && !whole.contains("PARTIAL"));
    answers.not_reached("dam", false);
    let partly = answers.search_sentence(&reply);
    assert!(
        partly.contains("PARTIAL: 1 design(s) were not reached in time (dam)"),
        "{partly}"
    );
}
