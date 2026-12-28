//! A call on a person's own machine, on a design that pins others: aimed at one, or a search over all of them.

use hub::finder::NotFound;
use hub::pins::{Pinned, Pins, ReadAt};
use serde_json::{Value, json};

use crate::stand_ins::{Finds, Log, Open, Stands, call, data, own_machine, refused};

/// The design `mill`, which pins `dam`, read from its export, and `sea`, whose export is not there.
fn finds(log: &Log) -> Finds {
    let pin = |design: &str| Pinned {
        design: design.into(),
        name: format!("the {design}"),
        dependency: format!("dep:{design}"),
        read_at: ReadAt {
            export: Some(format!("../{design}.json")),
            address: None,
        },
    };
    let dam = Open::holding("dam", &["req:x"], log);
    let mut finds = Finds {
        pins: Some(Ok(Pins {
            here: "mill".into(),
            pinned: vec![pin("dam"), pin("sea")],
        })),
        here: "mill",
        ..Finds::default()
    };
    finds.designs.insert("dam", dam.into());
    let missing = NotFound::NotRead {
        state: "missing",
        why: "no file is there".into(),
    };
    finds.not_found.insert("sea", missing);
    finds
}

fn run(finds: Finds, name: &str, sent: Value) -> crate::stand_ins::Answered {
    let log = Log::default();
    let mill = Open::holding("mill", &["req:a"], &log);
    let program = Stands::new(&log).program();
    call(
        &program,
        &mill,
        (name, sent),
        &own_machine(),
        &finds.facts(),
    )
    .0
}

#[test]
fn a_read_aimed_at_a_pinned_design_runs_on_its_export_for_reading_only() {
    let log = Log::default();
    for sent in [json!({"member": "dam"}), json!({"id": "dam:req:x"})] {
        let reply = data(run(finds(&log), "look", sent));
        assert_eq!(
            (&reply["here"], &reply["read_only"]),
            (&json!("dam"), &json!(true))
        );
        assert_eq!(reply["rows"][0]["id"], "dam:req:x");
        assert!(reply["view_note"].as_str().unwrap().contains("../dam.json"));
    }
    let words = refused(run(finds(&log), "look", json!({"member": "sea"})));
    assert!(words.contains("(missing): no file is there"), "{words}");
    // A call refused before it ran is the pinned design's to refuse, once its export is known to read.
    let words = refused(run(
        finds(&log),
        "look",
        json!({"id": "dam:req:x", "nonsense": 1}),
    ));
    assert!(words.contains("nonsense"), "{words}");
}

#[test]
fn a_call_that_names_no_pinned_design_runs_here() {
    let log = Log::default();
    let reply = data(run(finds(&log), "look", json!({})));
    assert_eq!(
        (&reply["here"], &reply["view_note"]),
        (&json!("mill"), &Value::Null)
    );
    let itself = data(run(finds(&log), "look", json!({"member": "mill"})));
    assert!(itself["view_note"].is_string());
    data(run(
        finds(&log),
        "write",
        json!({"id": "req:new", "text": "dam:req:x"}),
    ));
    let refused_write = run(
        finds(&log),
        "write",
        json!({"id": "req:new", "member": "dam"}),
    );
    assert!(refused(refused_write).starts_with("REFUSED"));

    let mut unread = finds(&log);
    unread.pins = Some(Err("the disk".into()));
    let words = refused(run(unread, "look", json!({})));
    assert!(words.contains("could not read this design's declared dependencies: the disk"));
}

#[test]
fn a_search_over_the_pinned_designs_is_one_list_and_names_the_ones_it_did_not_read() {
    let log = Log::default();
    let sent = json!({"query": "any", "tracked_designs": true});
    let reply = data(run(finds(&log), "search_design", sent));
    assert_eq!(reply["designs_searched"], json!(["mill", "dam"]));
    assert_eq!(reply["hits"][1]["node_id"], "dam:req:x");
    let missed = &reply["not_searched"][0];
    assert_eq!(
        (&missed["design"], &missed["state"]),
        (&json!("sea"), &json!("missing"))
    );
}

/// No count bounds a search over the pinned designs; the call's time does, and each design it left out is named.
#[test]
fn a_search_over_the_pinned_designs_goes_on_until_its_time_is_over() {
    let log = Log::default();
    let mill = Open::holding("mill", &["req:a"], &log);
    let many = || {
        let mut finds = finds(&log);
        let designs: Vec<&'static str> = (0..40).map(|n| &*format!("d{n:02}").leak()).collect();
        let pins = finds.pins.as_mut().unwrap().as_mut().unwrap();
        pins.pinned.retain(|pin| pin.design == "dam");
        for design in designs {
            pins.pinned.push(Pinned {
                design: design.into(),
                ..pins.pinned[0].clone()
            });
            let open = Open::holding(design, &["req:x"], &log);
            finds.designs.insert(design, open.into());
        }
        finds
    };
    let sent = || json!({"query": "any", "tracked_designs": true});
    let asked = |program: &callpath::Program<Stands>| {
        let sent = ("search_design", sent());
        data(call(program, &mill, sent, &own_machine(), &many().facts()).0)
    };
    let reply = asked(&Stands::new(&log).program());
    assert_eq!(reply["designs_searched"].as_array().unwrap().len(), 42);
    assert_eq!(reply["not_searched"], json!([]));

    let none = std::time::Duration::ZERO;
    let reply = asked(&Stands::new(&log).program().allowing_every_design(none));
    assert_eq!(reply["designs_searched"], json!(["mill"]));
    let missed = reply["not_searched"].as_array().unwrap();
    assert_eq!(missed.len(), 41);
    assert_eq!(missed[40]["state"], "not_read");
    let why = missed[40]["why"].as_str().unwrap();
    assert!(
        why.contains("time ran out") && why.contains("`member: \"d39\"`"),
        "{why}"
    );
}
