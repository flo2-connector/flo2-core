//! `reasoning_report` a page at a time, held to a size, of one claim, of a claim in parts, and of what is not there, beside
//! what reflow2 0.105.0 answered to the same calls (`captured/reasoning/read_back.json`, made by
//! `tools/reflow2-tests/reasoning_read_back.py`; docs/checks.md). The whole report of every captured design is held in
//! `reflow2_reasoning.rs`.
//!
//! Each reply must be reflow2's as `shared/as_here.rs` says it here, whole. One thing is set aside: a reply held to a size
//! counts its own characters, and flo2-core's name is two letters longer than reflow2's in the one sentence of a reply that
//! says it, so what counts characters is compared to within a few of them ([`counts_put_aside`]).

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{as_given_here, call, imported, said_as_here};
use tools::answer::budget::chars_of;

const TOOL: &str = "reasoning_report";

fn read(file: &str) -> Value {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/captured/reasoning");
    serde_json::from_str(&std::fs::read_to_string(folder.join(file)).unwrap()).unwrap()
}

/// One captured value, with each part that is said once put in its place.
fn whole(value: &Value, parts: &[Value]) -> Value {
    match value {
        Value::Object(o) => match o.get("#").and_then(Value::as_u64) {
            Some(n) if o.len() == 1 => whole(&parts[n as usize], parts),
            _ => o
                .iter()
                .map(|(k, v)| (k.clone(), whole(v, parts)))
                .collect(),
        },
        Value::Array(items) => items.iter().map(|v| whole(v, parts)).collect(),
        _ => value.clone(),
    }
}

fn apart(ours: &Value, theirs: &Value, at: &str, out: &mut Vec<String>) {
    match (ours, theirs) {
        (Value::Object(a), Value::Object(b)) => {
            for k in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                let none = Value::Null;
                let (a, b) = (a.get(k).unwrap_or(&none), b.get(k).unwrap_or(&none));
                apart(a, b, &format!("{at}.{k}"), out);
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (n, (a, b)) in a.iter().zip(b).enumerate() {
                apart(a, b, &format!("{at}[{n}]"), out);
            }
        }
        _ if ours != theirs => out.push(format!("{at}: here {ours}, there {theirs}")),
        _ => {}
    }
}

/// The captured designs by name, each with its export and what was asked of it.
fn designs() -> Vec<(String, Value, Vec<Value>)> {
    let (kept, made) = (read("read_back.json"), read("made_designs.json"));
    let parts = kept["parts"].as_array().unwrap();
    let made_parts = made["parts"].as_array().unwrap();
    let of_the_made = |name: &str| {
        let mut held = made["designs"].as_array().unwrap().iter();
        let design = held.find(|d| d["name"] == name);
        whole(&design.expect("made before")["export"], made_parts)
    };
    let designs = kept["designs"].as_array().unwrap().iter();
    designs
        .map(|d| {
            let d = whole(d, parts);
            let name = d["name"].as_str().unwrap().to_string();
            let export = match d.get("export") {
                Some(export) => export.clone(),
                None => of_the_made(&name),
            };
            (name, export, d["asked"].as_array().unwrap().clone())
        })
        .collect()
}

/// Every number of a text, and the text with each put aside.
fn numbers(text: &str) -> (Vec<i64>, String) {
    let (mut found, mut rest, mut digits) = (Vec::new(), String::new(), String::new());
    for c in text.chars().chain(std::iter::once('\n')) {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        if !digits.is_empty() {
            found.push(digits.parse().unwrap_or(i64::MAX));
            digits.clear();
            rest.push('#');
        }
        rest.push(c);
    }
    (found, rest)
}

/// More than the name's two letters, counted in each of the sentences that hold it, can move a count by.
const LETTERS: i64 = 12;

/// How many letters longer what is said of a design with no reasoning is here, where it says how a step is recorded.
fn longer_said(open: &tools::assemble::Assembled, asked: &[Value]) -> i64 {
    let Some(all) = asked.iter().find(|one| one["args"] == json!({})) else {
        return 0;
    };
    let ours = call(open, TOOL, &json!({})).answer.unwrap();
    let letters = |reply: &Value| {
        reply["note"]
            .as_str()
            .map_or(0, |n| n.chars().count() as i64)
    };
    letters(&ours) - letters(&all["says"])
}

/// In the account a reply gives of its own size, each number that is within `letters` of ours is made ours.
fn counts_put_aside(ours: &Value, theirs: &mut Value, letters: i64) {
    match (ours, theirs) {
        (Value::Object(ours), Value::Object(theirs)) => {
            for (key, theirs) in theirs.iter_mut() {
                if let Some(ours) = ours.get(key) {
                    counts_put_aside(ours, theirs, letters);
                }
            }
        }
        (Value::Number(a), theirs @ Value::Number(_)) => {
            let there = theirs.as_i64().unwrap_or(i64::MAX);
            if a.as_i64().is_some_and(|a| (a - there).abs() <= letters) {
                *theirs = json!(a);
            }
        }
        (Value::String(a), Value::String(b)) => {
            let ((ours, one), (there, other)) = (numbers(a), numbers(b));
            let near = |(a, b): (&i64, &i64)| (a - b).abs() <= letters;
            if one == other && ours.iter().zip(&there).all(near) {
                b.clone_from(a);
            }
        }
        _ => {}
    }
}

/// A text cut short at the program's name is cut at flo2-core's.
fn cut_at_the_name(theirs: &mut Value) {
    match theirs {
        Value::Object(o) => o.values_mut().for_each(cut_at_the_name),
        Value::Array(items) => items.iter_mut().for_each(cut_at_the_name),
        Value::String(text) if text.ends_with(" reflo…") => {
            *text = text.replace(" reflo…", " flo2-…")
        }
        _ => {}
    }
}

/// The replies that differ, by why and the design, and what was asked of it. Each must differ.
const DIFFER: [(&str, &str, &[&str]); 1] = [(
    "what an accepted decision has withdrawn counts nowhere (the owner's word of 2026-12-23): one of the five failed \
         routes is withdrawn, so four are counted and listed, and a reply with less in it is cut elsewhere",
    "failed_routes",
    &[
        r#"{}"#,
        r#"{"limit":1}"#,
        r#"{"limit":0}"#,
        r#"{"limit":4,"offset":3}"#,
        r#"{"offset":100000}"#,
        r#"{"budget_chars":500}"#,
        r#"{"budget_chars":1500}"#,
        r#"{"budget_chars":3000}"#,
        r#"{"budget_chars":5000}"#,
        r#"{"budget_chars":8000}"#,
        r#"{"budget_chars":12000}"#,
        r#"{"budget_chars":20000}"#,
        r#"{"budget_chars":4000,"offset":2}"#,
        r#"{"budget_chars":1500,"part_offset":0}"#,
        r#"{"part_offset":0}"#,
        r#"{"claim":"req:apples-keep-till-spring"}"#,
        r#"{"claim":"req:apples-keep-till-spring","limit":2}"#,
        r#"{"budget_chars":1500,"claim":"req:apples-keep-till-spring"}"#,
        r#"{"budget_chars":3000,"claim":"req:apples-keep-till-spring"}"#,
        r#"{"budget_chars":5000,"claim":"req:apples-keep-till-spring"}"#,
        r#"{"budget_chars":8000,"claim":"req:apples-keep-till-spring"}"#,
        r#"{"budget_chars":3000,"claim":"req:apples-keep-till-spring","part_offset":0}"#,
        r#"{"budget_chars":3000,"claim":"req:apples-keep-till-spring","part_offset":1}"#,
        r#"{"budget_chars":3000,"claim":"req:apples-keep-till-spring","part_offset":2}"#,
        r#"{"budget_chars":3000,"claim":"req:apples-keep-till-spring","part_offset":99}"#,
        r#"{"claim":"req:apples-keep-till-spring","part_offset":1}"#,
        r#"{"claim":"req:apples-keep-till-spring","limit":2,"offset":1,"part_offset":0}"#,
    ],
)];

#[test]
fn every_page_part_and_refusal_is_reflow2s() {
    let (mut compared, mut refused, mut held) = (0, 0, 0);
    let (mut out, mut differing) = (Vec::new(), BTreeSet::new());
    let named = DIFFER.iter().flat_map(|(_, design, asked)| {
        asked.iter().map(move |asked| format!("{design} | {asked}"))
    });
    let named: BTreeSet<String> = named.collect();
    for (name, export, asked) in designs() {
        let open = imported(&json!(null), &export);
        let letters = LETTERS + longer_said(&open, &asked);
        for one in &asked {
            compared += 1;
            let at = format!("{name} | {}", one["args"]);
            let ours = call(&open, TOOL, &one["args"]).answer;
            if let Some(words) = one["refused"]["message"].as_str() {
                refused += 1;
                assert_eq!(ours, Err(said_as_here(words)), "{at}");
                continue;
            }
            let ours = ours.unwrap_or_else(|why| panic!("{at}: {why}"));
            let mut theirs = as_given_here(TOOL, &one["says"]);
            if let (Some(a), Some(b)) = (ours.get("budget"), theirs.get_mut("budget")) {
                held += 1;
                counts_put_aside(a, b, letters);
            }
            cut_at_the_name(&mut theirs);
            let mut differ = Vec::new();
            apart(&ours, &theirs, "", &mut differ);
            if differ.is_empty() {
                continue;
            }
            differing.insert(at.clone());
            if !named.contains(&at) {
                let lines = differ.iter().take(6);
                out.extend(
                    lines.map(|d| format!("{at} | {}", d.chars().take(600).collect::<String>())),
                );
            }
        }
    }
    assert!(
        out.is_empty(),
        "{} replies differ:\n{}",
        differing.len(),
        out.join("\n")
    );
    let alike: Vec<&String> = named.difference(&differing).collect();
    assert!(
        alike.is_empty(),
        "named as differing, and answered alike: {alike:?}"
    );
    assert_eq!((compared, refused), (545, 14));
    assert!(held > 100, "{held} were held to a size");
}

/// A reply with each time as its place among the times it says: what one call records has one time here, so it is the
/// place of the call, as the capture has it.
fn by_place(reply: &Value) -> Value {
    let text = reply.to_string();
    let is_a_time = |s: &str| {
        s.len() > 19 && s.starts_with("20") && s.as_bytes()[10] == b'T' && s.ends_with('Z')
    };
    let pieces = |text: &str| -> Vec<String> {
        text.split(|c: char| !(c.is_ascii_alphanumeric() || "-:.".contains(c)))
            .map(|s| s.trim_end_matches([':', '.']).to_string())
            .collect()
    };
    let times: BTreeSet<String> = pieces(&text).into_iter().filter(|s| is_a_time(s)).collect();
    let mut text = text;
    for (place, time) in times.iter().enumerate() {
        text = text.replace(time.as_str(), &format!("<time {place}>"));
    }
    serde_json::from_str(&text).unwrap()
}

/// Which came first is read from the times this program recorded as it was written to, so each of these is written here call
/// by call, as it was to reflow2.
#[test]
fn a_prediction_reads_whether_it_came_before_its_result_as_reflow2_reads_it() {
    let kept = read("read_back.json");
    let parts = kept["parts"].as_array().unwrap();
    let orders = kept["orders"].as_array().unwrap();
    for one in orders {
        let one = whole(one, parts);
        let name = &one["name"];
        let empty = json!({"graph_id": "orders", "nodes": [], "edges": []});
        let open = imported(&json!(null), &empty);
        for made in one["calls"].as_array().unwrap() {
            let tool = made["tool"].as_str().unwrap();
            let called = call(&open, tool, &made["args"]);
            called
                .answer
                .unwrap_or_else(|why| panic!("{name} | {tool}: {why}"));
        }
        let ours = by_place(&call(&open, TOOL, &json!({})).answer.unwrap());
        assert!(ours.get("prediction_order").is_some(), "{name}");
        let mut differ = Vec::new();
        apart(&ours, &as_given_here(TOOL, &one["says"]), "", &mut differ);
        assert!(differ.is_empty(), "{name}:\n{}", differ.join("\n"));
    }
    assert_eq!(orders.len(), 5);
}

/// reflow2's page of a proof search is not taken: the argument is refused before anything is read, as any not offered is.
#[test]
fn the_map_of_a_proof_search_is_refused_as_an_argument_not_offered() {
    let (_, export, _) = designs().remove(0);
    let open = imported(&json!(null), &export);
    let why = call(&open, TOOL, &json!({"map": true})).answer.unwrap_err();
    assert!(
        why.contains("`map` is not a parameter of this tool"),
        "{why}"
    );
    assert!(why.contains("nothing was read or written"), "{why}");
}

/// At any size there is room for, the reply keeps to it, and what follows `next_offset` and `part_offset` is every claim and
/// every part of one, each whole.
#[test]
fn a_reader_who_follows_the_offsets_reads_every_claim_whole_at_any_size() {
    let mut in_parts = 0;
    for (name, export, _) in designs() {
        let open = imported(&json!(null), &export);
        let ask = |args: Value| call(&open, TOOL, &args).answer.unwrap();
        let whole = ask(json!({"budget_chars": 20_000_000, "limit": 500}));
        let all = whole["claims"].as_array().unwrap();
        // Of a design of very many claims the first few pages at each size, since each is worked out over the whole.
        let pages = if all.len() > 120 { 4 } else { usize::MAX };
        // Seven at a time, with room for all: each page says the same of the whole.
        for offset in (0..all.len()).step_by(7).take(pages) {
            let page = ask(json!({"budget_chars": 20_000_000, "offset": offset, "limit": 7}));
            for of_the_whole in [
                "roots",
                "rests_on",
                "uncited_premises",
                "unsupported",
                "still_contested",
            ] {
                assert_eq!(
                    page[of_the_whole], whole[of_the_whole],
                    "{name} from {offset}: {of_the_whole}"
                );
            }
            let ids = |claims: &[Value]| claims.iter().map(|c| c["id"].clone()).collect::<Vec<_>>();
            let here = ids(page["claims"].as_array().unwrap());
            assert_eq!(
                here,
                ids(&all[offset..all.len().min(offset + 7)]),
                "{name} from {offset}"
            );
        }
        for size in [9_000, 20_000] {
            let (mut offset, mut read, mut left) = (0, 0, pages);
            while read < all.len() && left > 0 {
                left -= 1;
                let page = ask(json!({"budget_chars": size, "offset": offset, "limit": 500}));
                assert!(
                    chars_of(&page) <= size,
                    "{name} at {size}: {}",
                    chars_of(&page)
                );
                let claims = page["claims"].as_array().unwrap();
                if claims.is_empty() {
                    // Too large to stand beside the lists at this size: the size named answers it whole.
                    let needs = page["page"]["claim_needs_budget_chars"].as_u64().unwrap();
                    let one = ask(json!({"budget_chars": needs, "offset": offset, "limit": 1}));
                    assert_eq!(one["claims"][0]["id"], all[read]["id"], "{name} at {size}");
                    assert_eq!(
                        one["claims"][0]["in_parts"],
                        Value::Null,
                        "{name} at {size}"
                    );
                    assert!(chars_of(&one) as u64 <= needs, "{name} at {needs}");
                    read += 1;
                    offset = one["next_offset"].as_u64().unwrap_or(u64::MAX);
                    continue;
                }
                for claim in claims {
                    assert_eq!(claim["id"], all[read]["id"], "{name} at {size}");
                    assert_eq!(claim["says"], all[read]["says"], "{name} at {size}");
                    if claim.get("in_parts").is_some() {
                        in_parts += 1;
                        every_part_is_read(&ask, claim, &all[read], offset, size);
                    } else {
                        let steps = |c: &Value| c["support"].as_array().map_or(0, Vec::len);
                        assert_eq!(steps(claim), steps(&all[read]), "{name} at {size}");
                    }
                    read += 1;
                }
                offset = page["next_offset"].as_u64().unwrap_or(u64::MAX);
            }
            assert!(
                all.is_empty() || left == 0 || offset == u64::MAX,
                "{name} at {size}: nothing remains"
            );
        }
    }
    assert!(in_parts > 0, "a claim was read in parts");
}

/// The parts of a claim, read on by `next_part_offset`, are its lists, each item whole but for the reasons said once.
fn every_part_is_read(
    ask: &dyn Fn(Value) -> Value,
    first: &Value,
    claim: &Value,
    offset: u64,
    size: usize,
) {
    let lists = ["support", "failed_routes", "objections"];
    let there: Vec<&Value> = lists
        .iter()
        .filter_map(|l| claim[l].as_array())
        .flatten()
        .collect();
    let mut page = first.clone();
    let mut read = 0;
    loop {
        for part in page["parts"].as_array().unwrap() {
            assert_eq!(part["part"], read);
            let id = |v: &Value| v.get("inference").or(v.get("id")).cloned();
            assert_eq!(id(&part["item"]), id(there[read]));
            read += 1;
        }
        let Some(next) = page["in_parts"]["next_part_offset"].as_u64() else {
            break;
        };
        let needs = page["in_parts"]["part_needs_budget_chars"].as_u64();
        let size = needs.map_or(size, |n| n as usize);
        let reply =
            ask(json!({"offset": offset, "part_offset": next, "budget_chars": size, "limit": 500}));
        assert!(chars_of(&reply) <= size, "{}", reply["page"]);
        page = reply["claims"][0].clone();
    }
    assert_eq!(read, there.len());
}

/// What the report costs on nearly 6,000 records of reasoning, the first time and again (docs/checks.md, section 5):
/// `cargo test -p tools --release --test reasoning_read_back -- --ignored --nocapture`
#[test]
#[ignore = "a timing, run by hand on a release build: see this test's note"]
fn what_a_large_argument_costs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let document = std::env::temp_dir().join(format!("reasoning-{}.json", std::process::id()));
    let made = std::process::Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/load/load.py"))
        .arg("reasoning")
        .arg(&document)
        .status()
        .unwrap();
    assert!(made.success());
    let export: Value = serde_json::from_str(&std::fs::read_to_string(&document).unwrap()).unwrap();
    std::fs::remove_file(&document).unwrap();
    let count = |part: &str| export[part].as_array().unwrap().len();
    println!("{} records, {} links", count("nodes"), count("edges"));
    let a_claim = |id: &str| json!({"claim": id});
    let concluded = export["edges"].as_array().unwrap().iter();
    let concluded: Vec<&str> = concluded
        .filter(|e| e["edge_type"] == "CONCLUDES")
        .map(|e| e["to_id"].as_str().unwrap())
        .collect();
    let mut asks = vec![
        ("the whole", TOOL, json!({})),
        ("a page further on", TOOL, json!({"offset": 400})),
        ("the whole in 3,000", TOOL, json!({"budget_chars": 3_000})),
        (
            "the whole in 400,000",
            TOOL,
            json!({"budget_chars": 400_000, "limit": 500}),
        ),
    ];
    for at in [0, concluded.len() / 2, concluded.len() - 1] {
        asks.push(("one claim", TOOL, a_claim(concluded[at])));
        asks.push((
            "one claim's record",
            "get_node",
            json!({"node_id": concluded[at]}),
        ));
    }
    asks.push(("the loop", "loop_status", json!({})));
    for (what, tool, args) in &asks {
        // A design of its own, so nothing was worked out before the first.
        let open = imported(&json!(null), &export);
        let times = [(); 2].map(|()| {
            let from = std::time::Instant::now();
            let reply = call(&open, tool, args).answer.unwrap();
            (from.elapsed().as_secs_f64(), chars_of(&reply))
        });
        let [(first, size), (again, _)] = times;
        println!("{what} {args}: {first:.3} s, again {again:.3} s, {size} characters");
        if *tool == TOOL {
            let room = args["budget_chars"].as_u64().unwrap_or(30_000);
            assert!(size as u64 <= room.max(9_000), "{what}: {size}");
        }
    }
}
