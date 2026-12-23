//! `add_component`, `add_interface` and `set_interface_spec`, beside reflow2 0.105.0's, on the same designs
//! (build 5 step 16).
//!
//! `captured/parts_and_interfaces.json` holds five designs reflow2 made in memory on 2026-12-15, each exported
//! before any call, and its reply or refusal to every call made on it, in order, with what was written read back:
//!
//! - parts: what a new one needs; every field, and a value outside each list; each level; a revise of one field,
//!   of none and of the same values; a null for each field; and an argument it does not take;
//! - parts close to one another: the same words under a new id, refused until the writer chooses; judged distinct
//!   from the right one, from the wrong one and from one that is not there; a part that takes another's place,
//!   with the function allocated to the old one moving over, twice, and on a revise; what a part may not replace;
//!   words a little apart, far apart and too few to judge; and the words of a capability, which is a note;
//! - interfaces: what a new one needs; both sides named, each kind of side that is not there or is not a part, a
//!   consumer of another type, the same side twice, and a side added on a revise; and a null for each field and
//!   for a side;
//! - what a consumer must agree with: an interface that is not there; each field alone, all at once, and one
//!   changed with the rest kept; the id by each of its names; units trimmed, empty, and beside a refused field; a
//!   value outside each list; and a null, which leaves a field alone;
//! - interface names that read alike: a long name said again under a new id, which is a note and never a refusal,
//!   one unlike any other, and one with its sides. Every record of this design is written once before the calls:
//!   reflow2's scores on an index that has seen revisions differ from a fresh one's (interface 15, section 6), and
//!   after 17 interface writes it named no near record where, with the same records written once, it named one
//!   (measured 2026-12-15), so the comparison is made where its index holds no earlier copy.
//!
//! Here each export is imported and each call made in the same order. Every reply, every refusal and every read
//! back must be reflow2's, field for field, but for the differences named in interface 10, section 8, which
//! [`as_said_here`] applies to reflow2's side: reflow2's hint after a part or an interface is written goes on to
//! `detect_defects`, which flo2-core does not keep, so a part's hint is not given and an interface's ends before
//! it, and the hints that clause offered (`detect_defects` and the check-health skill) are not in the reply's block
//! of hints; where a refusal says to draw `provides` or `consumes` later, it names the `draw_edges` item; and the
//! retire-from-design and establish-taxonomy skills, which are not served, are not named. Each reply here is
//! given the hints stage 9 of the call path gives it (`shared/replay.rs`, `with_the_hints`).
//!
//! Three of the made-up parts are in the same words, so they score the same. reflow2 lists records of equal score
//! in the order its index holds them, and gave two orders in this one capture; flo2-core lists them by id
//! (interface 15, section 6, decided 2026-12-07). The two calls that list all three, and the one that lists two
//! interfaces of the same name ([`TIED`]), are read with those as a group.

use serde_json::{Value, json};
use tools::list::Access;
use tools::served::{Handler, find};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{
    call, captured, design_named, difference, imported, masked, said_as_here, with_the_hints,
};

const CAPTURED: &str = include_str!("captured/parts_and_interfaces.json");
const TOOLS: [&str; 3] = ["add_component", "add_interface", "set_interface_spec"];

/// reflow2's clause that ends a hint, held back there when the batch already gave it.
const TO_DETECT_DEFECTS: &str = ", then run detect_defects (check-health) when the batch lands";

/// reflow2's reply as flo2-core gives it (interface 10, section 8).
fn as_said_here(tool: &str, mut reply: Value) -> Value {
    let Some(o) = reply.as_object_mut() else {
        return reply;
    };
    // The hints the clause to `detect_defects` offered are not offered here; a block left with none is not given.
    if let Some(items) = o
        .get_mut("cues")
        .and_then(|c| c.get_mut("items"))
        .and_then(Value::as_array_mut)
    {
        items.retain(|item| {
            !matches!(
                item["cue"].as_str(),
                Some("loop_hint/detect_defects" | "loop_hint/get_skill:check-health")
            )
        });
        if items.is_empty() {
            o.remove("cues");
        }
    }
    // The sizes of a replaced value are added by the call path's receipt (`callpath::receipt`, whose own tests hold
    // them), and this test calls the handler directly.
    if let Some(replaced) = o
        .get_mut("revision")
        .and_then(|r| r.get_mut("replaced"))
        .and_then(Value::as_array_mut)
    {
        for entry in replaced.iter_mut().filter_map(Value::as_object_mut) {
            entry.remove("prior_chars");
            entry.remove("after_chars");
        }
    }
    match tool {
        "add_component" => {
            o.remove("loop_hint");
        }
        "add_interface" => {
            if let Some(Value::String(hint)) = o.get_mut("loop_hint") {
                *hint = hint.replace(TO_DETECT_DEFECTS, "");
            }
        }
        _ => {}
    }
    reply
}

/// Where reflow2's words name a skill flo2-core does not serve, its words and flo2-core's (interface 10, rule 7 and
/// section 8): what still withdraws a part another took the place of; and the refusal of a `kind`, which quotes the
/// opening of the argument's description, as many characters of it, so it reads on past the words left out.
const SKILLS_NOT_NAMED: [(&str, &str, usize); 2] = [
    (
        "withdraws it from the gap and delivery counts (retire-from-design)",
        "withdraws it from the gap and delivery counts",
        3,
    ),
    (
        "for its category (establish-taxonomy). Optional: unset means nobody said, and encoding_undecided reports a \
         type where some instances…",
        "for its category. Optional: unset means nobody said, and encoding_undecided reports a \
         type where some instances say and some do not.…",
        1,
    ),
];

/// `text` with the words of [`SKILLS_NOT_NAMED`] said as flo2-core says them, each counted in `said`.
fn no_skill_not_served(text: &str, said: &mut [usize; 2]) -> String {
    let mut text = text.to_string();
    for (n, (theirs, ours, _)) in SKILLS_NOT_NAMED.iter().enumerate() {
        said[n] += text.matches(theirs).count();
        text = text.replace(theirs, ours);
    }
    text
}

/// The calls that list records of equal score.
const TIED: [&str; 3] = [
    "words a little apart",
    "words a little apart, judged distinct",
    "a long name with its sides, like another",
];

/// reflow2's list of the records of equal score, in flo2-core's order: by id.
fn tied_in_id_order(tool_said: Value) -> Value {
    match tool_said {
        Value::String(words) => Value::String(
            words
                .replace(
                    "  cmp:old-pump (Component) — Feed pump\n  cmp:new-pump (Component) — Feed pump\n",
                    "  cmp:new-pump (Component) — Feed pump\n  cmp:old-pump (Component) — Feed pump\n",
                )
                .replace(
                    "[\"cmp:old-pump\", \"cmp:new-pump\", \"cmp:spare-pump\"]",
                    "[\"cmp:new-pump\", \"cmp:old-pump\", \"cmp:spare-pump\"]",
                ),
        ),
        mut reply => {
            if let Some(near) = reply
                .pointer_mut("/search_first/near_matches")
                .and_then(Value::as_array_mut)
            {
                near.sort_by_key(|n| n["node_id"].as_str().map(String::from));
            }
            // The hint to read the nearest record reads the first of them in that order.
            let first = reply
                .pointer("/search_first/near_matches/0/node_id")
                .cloned();
            if let (Some(first), Some(items)) = (
                first,
                reply.pointer_mut("/cues/items").and_then(Value::as_array_mut),
            ) {
                for item in items
                    .iter_mut()
                    .filter(|i| i["cue"] == "near_matches/get_node")
                {
                    item["args"]["id"] = first.clone();
                }
            }
            reply
        }
    }
}

/// reflow2's refusal as flo2-core says it.
fn refusal_as_said_here(words: &str) -> String {
    said_as_here(words)
        .replace(
            "or leave it out and draw `provides` later.",
            "or leave it out and draw it later with a `draw_edges` item `provides`.",
        )
        .replace(
            "or leave it out and draw `consumes` later.",
            "or leave it out and draw it later with a `draw_edges` item `consumes`.",
        )
}

#[test]
fn the_three_tools_answer_as_reflow2_does() {
    let captured = captured(CAPTURED);
    let (mut answered, mut refusals, mut read_back, mut rebuilt) = (0, 0, 0, 0);
    let mut skills_not_named = [0; 2];
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            let label = c["label"].as_str().unwrap();
            let tool = c["tool"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let called = call(&open, tool, &c["args"]);
            let tied = |said: Value| {
                if TIED.contains(&label) {
                    tied_in_id_order(said)
                } else {
                    said
                }
            };
            if let Some(words) = c.get("refused").filter(|w| w.is_string()) {
                let words = tied(words.clone());
                let words = refusal_as_said_here(words.as_str().unwrap());
                let words = no_skill_not_served(&words, &mut skills_not_named);
                assert_eq!(called.answer, Err(words), "{at}");
                assert!(!called.committed, "{at}: a refused call writes nothing");
                refusals += 1;
                continue;
            }
            let mut ours = masked(with_the_hints(
                tool,
                &c["args"],
                called
                    .answer
                    .unwrap_or_else(|w| panic!("{at} refused: {w}")),
            ));
            // An import leaves the text index to be built by the first answer that needs it, and that answer says
            // so here (interface 10, section 8, decided 2026-12-07). reflow2 builds its index at open and says
            // nothing.
            if let Some(o) = ours.as_object_mut()
                && o.remove("index_rebuilt").is_some()
            {
                rebuilt += 1;
            }
            let mut theirs = masked(tied(as_said_here(tool, c["reply"].clone())));
            for ending in theirs
                .pointer_mut("/replaced")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                if let Some(Value::String(standing)) = ending.get_mut("standing") {
                    *standing = no_skill_not_served(standing, &mut skills_not_named);
                }
            }
            assert!(ours == theirs, "{at}: {:?}", difference(&ours, &theirs, ""));
            if TOOLS.contains(&tool) {
                answered += 1;
            } else {
                read_back += 1;
            }
        }
    }
    assert_eq!((answered, refusals, read_back), (62, 44, 28));
    assert_eq!(
        skills_not_named.to_vec(),
        SKILLS_NOT_NAMED.map(|(_, _, times)| times).to_vec()
    );
    assert!(
        rebuilt <= 5,
        "at most one rebuild for each design: {rebuilt}"
    );
}

/// The modules of a design and the interface specification between them, stated with these three tools alone and
/// read back: what the step is for.
#[test]
fn two_modules_and_the_contract_between_them_are_stated_and_read_back() {
    let captured = captured(CAPTURED);
    let open = design_named(&captured, "parts");
    for args in [
        json!({"id": "cmp:store", "name": "Store", "description": "Keeps every record on disk and gives it back by its key.",
               "kind": "module", "status": "realized"}),
        json!({"id": "cmp:graph", "name": "Graph", "description": "Reads and writes records and links through the store, a batch at a time.",
               "kind": "module"}),
    ] {
        let called = call(&open, "add_component", &args);
        assert!(called.answer.is_ok(), "{:?}", called.answer);
    }
    let made = call(
        &open,
        "add_interface",
        &json!({"id": "ifc:storage", "name": "Storage", "description": "Get, put and scan by key, all or nothing.",
                "provided_by": ["cmp:store"], "consumed_by": ["cmp:graph"]}),
    )
    .answer
    .unwrap();
    assert_eq!(
        made["edges_drawn"],
        json!([
            "cmp:store PROVIDES ifc:storage",
            "cmp:graph CONSUMES ifc:storage"
        ])
    );
    let spec = call(
        &open,
        "set_interface_spec",
        &json!({"interface_id": "ifc:storage", "medium": "library", "paradigm": "synchronous",
                "payload_format": "binary", "auth": "none", "transport_security": "none",
                "error_model": "A failure names the key and nothing is half written.", "units": ["none"]}),
    )
    .answer
    .unwrap();
    assert_eq!(spec["properties"]["medium"], "library");
    assert_eq!(
        spec["properties"]["description"],
        "Get, put and scan by key, all or nothing."
    );

    let read = call(
        &open,
        "get_node",
        &json!({"id": "ifc:storage", "include_edges": true}),
    )
    .answer
    .unwrap();
    assert_eq!(
        read["node"]["properties"]["error_model"],
        spec["properties"]["error_model"]
    );
    let sides: Vec<(&str, &str)> = read["edges"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["edge_type"].as_str().unwrap(),
                e["from_id"].as_str().unwrap(),
            )
        })
        .collect();
    assert!(sides.contains(&("PROVIDES", "cmp:store")), "{sides:?}");
    assert!(sides.contains(&("CONSUMES", "cmp:graph")), "{sides:?}");
}

#[test]
fn all_three_are_writing_tools() {
    for name in TOOLS {
        let tool = find(name).unwrap();
        assert_eq!(tool.access(), Access::Writes, "{name}");
        assert!(matches!(tool.handler, Handler::Writes(_)), "{name}");
    }
}
