//! A claim that rests on a record of another design, beside reflow2 0.105.0's answers to the same calls (interface 10,
//! sections 8 and 9; detailed design 9, "A premise another design holds").
//!
//! `captured/premises_elsewhere.json` holds five made-up designs, each as reflow2 exported it, and the calls reflow2
//! answered, served over HTTP behind a stand-in for the trusted gateway, with none named, and on a person's own machine
//! (`tools/reflow2-tests/premises_elsewhere.py`). The hub is a bakery whose claims rest one by one on what a mill holds:
//! what holds there, fails, is contested, gone, withdrawn, conditional or evidence alone; on a store the caller may not
//! read, on a yard that is not served, on a field whose claims rest on the bakery's own, and on what it holds itself.
//!
//! Each call is made here through the call path and then on the program itself, and each reply is compared whole. What
//! differs is what interface 10, section 8, names, made on reflow2's side from the one place it is kept
//! (`shared/as_here.rs`).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use callpath::Program;
use callpath::session::{CallFacts, Counts, WayOfRunning};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};

#[path = "../../tools/tests/shared/as_here.rs"]
#[allow(dead_code)]
mod as_here;
use as_here::{AsHere, a_step_is_said_by_its_rule};

#[path = "shared/on_a_hub.rs"]
#[allow(dead_code)]
mod on_a_hub;
use on_a_hub::{Folder, HUB, called, connection, difference, facts, without_added};

#[path = "../../tools/tests/shared/scaled_design.rs"]
#[allow(dead_code)]
mod scaled_design;

#[cfg(feature = "rocksdb")]
#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;

#[cfg(feature = "rocksdb")]
#[path = "shared/hub_over_the_protocol.rs"]
mod hub_over_the_protocol;

const CAPTURED: &str = include_str!("captured/premises_elsewhere.json");

const MILL: &str = "1111111111111111";
const FIELD: &str = "2222222222222222";
/// A member whose reasoning rests on nothing elsewhere.
const APART: &str = "3333333333333333";
/// A design the caller may not read, whose one claim is a secret.
const STORE: &str = "7777777777777777";
const VIEW: [&str; 3] = [MILL, FIELD, APART];

/// The replies that differ from reflow2's by more than its words: those that count the mill's own requirements, one of which
/// is marked dropped, and what is withdrawn or dropped counts nowhere here (interface 10, section 8; the owner's word of
/// 2026-12-23). Each must differ, and in the mill's part alone.
const COUNT_WHAT_IS_DROPPED: [&str; 2] = [
    "hub / detect_gaps of every design",
    "hub / graph_report of every design",
];

/// The step that is the first to rest a claim on a record elsewhere: reflow2's reply says the record was not reached, and
/// reads it in the next call; flo2-core's reply says what the next call reads (interface 10, section 8; the owner's word of
/// 2026-12-25). It must differ, and be reflow2's own answer to the same step sent again, which is this one.
const READS_WHAT_IT_NAMES: [&str; 2] = [
    "hub / a step on a reference nothing rests on",
    "hub / a step on the same, named again",
];

/// Takes off what flo2-core says of all of a hub's designs beside the reply of each (`open_now`).
fn the_table_is_taken_off(data: &mut Value) {
    if data.get("by_design").is_some() {
        data.as_object_mut().unwrap().remove("open_now");
    }
}

/// Each design's own part of a reply: the reply itself, or each under `by_design`; and of a walk, each design's it was
/// carried into.
fn each_part(data: &mut Value, change: &mut dyn FnMut(&mut Value)) {
    let parts = match data.get_mut("by_design").and_then(Value::as_object_mut) {
        Some(parts) => parts.values_mut().collect(),
        None => vec![data],
    };
    for part in parts {
        let carried = part.get_mut("across_designs").and_then(Value::as_array_mut);
        for row in carried.into_iter().flatten() {
            if let Some(radius) = row.get_mut("radius") {
                change(radius);
            }
        }
        change(part);
    }
}

/// What neither answer is held to: which session and which process answered, how long it took, and the size of a reply some
/// of whose words are said otherwise.
fn not_held(part: &mut Value) {
    let Some(part) = part.as_object_mut() else {
        return;
    };
    for passing in ["session", "served_by", "time_budget", "cues", "loop_hint"] {
        part.remove(passing);
    }
    if let Some(budget) = part.get_mut("budget").and_then(Value::as_object_mut) {
        budget.remove("chars");
        let note = budget.get("note").and_then(Value::as_str).unwrap_or("");
        if let Some((before, after)) = note.split_once("in full this answer is ") {
            let after = after.trim_start_matches(|c: char| c.is_ascii_digit());
            budget["note"] = json!(format!("{before}in full this answer is <so many>{after}"));
        }
    }
}

/// Our answer as the capture keeps one, with what flo2-core adds taken off.
fn as_kept(tool: &str, answer: &Result<CallToolResult, ErrorData>) -> Value {
    let reply = match answer {
        Err(e) => return json!({"error": {"code": e.code.0, "message": e.message}}),
        Ok(reply) => reply,
    };
    let mut result = serde_json::to_value(reply).unwrap();
    let held = result.as_object_mut().unwrap();
    held.remove("resultType");
    held.remove("_meta");
    if reply.is_error == Some(true) {
        return json!({ "result": result });
    }
    let text = result["content"][0]["text"].as_str().unwrap();
    let sentence = text.split("\n\n").next().unwrap();
    result["content"] = if sentence.starts_with("This reply is a VIEW") {
        json!([sentence])
    } else {
        json!(["<the data>"])
    };
    the_table_is_taken_off(&mut result["structuredContent"]);
    each_part(&mut result["structuredContent"], &mut |part| {
        // The line `stands_to_others` adds to `next`, the last, there exactly when the field names a design with no place.
        if tool == "loop_status" {
            let unplaced = part["stands_to_others"]["not_placed"].is_array();
            let next = part["next"].as_array_mut().unwrap();
            let said = next.pop_if(|line| {
                line.as_str()
                    .unwrap()
                    .starts_with("NO PLACE IN THE HUB YET")
            });
            assert_eq!(said.is_some(), unplaced);
        }
        *part = without_added(tool, part.take());
        not_held(part);
    });
    json!({ "result": result })
}

/// reflow2's answer as flo2-core says it.
fn as_answered_here(here: &mut AsHere, call: &Value, ours: &Value) -> Value {
    let tool = call["tool"].as_str().unwrap();
    if let Some(error) = call.get("error") {
        return json!({"error": {"code": error["code"],
            "message": here.words(error["message"].as_str().unwrap())}});
    }
    let mut result = call["result"].clone();
    result.as_object_mut().unwrap().remove("_meta");
    if let Some(data) = result.get_mut("structuredContent") {
        let ours = &ours["result"]["structuredContent"];
        each_part(data, &mut |part| {
            let (mut said, _) = here.reply(tool, part, &mut Value::Null);
            if tool == "loop_status" {
                a_step_is_said_by_its_rule(ours, &mut said);
            }
            not_held(&mut said);
            *part = said;
        });
    }
    json!({ "result": result })
}

fn way(way: &str) -> WayOfRunning {
    match way {
        "own" => WayOfRunning::OwnMachine,
        "gateway" => WayOfRunning::Hosted {
            gateway: Some("flo2.io".into()),
        },
        _ => WayOfRunning::Hosted { gateway: None },
    }
}

/// The comparison of each captured call with the answer given to it.
#[derive(Default)]
struct Compared {
    calls: BTreeMap<String, usize>,
    found: Vec<String>,
    differing: Vec<String>,
    /// Our answer to the first of [`READS_WHAT_IT_NAMES`].
    reads_what_it_names: Option<Value>,
}

impl Compared {
    fn one(
        &mut self,
        here: &mut AsHere,
        run: &str,
        call: &Value,
        answer: &Result<CallToolResult, ErrorData>,
    ) {
        let tool = call["tool"].as_str().unwrap();
        let at = format!("{run} / {}", call["label"].as_str().unwrap());
        let ours = as_kept(tool, answer);
        let theirs = as_answered_here(here, call, &ours);
        *self.calls.entry(run.into()).or_default() += 1;
        if at == READS_WHAT_IT_NAMES[1] {
            let first = self.reads_what_it_names.take();
            let first = first.expect("the first time it is named, it differs");
            let reading =
                |of: &Value| of["result"]["structuredContent"]["inference_reading"].clone();
            assert_eq!(reading(&first), reading(&theirs), "{at}");
        }
        let Some(found) = difference(&ours, &theirs, &at) else {
            return;
        };
        if at == READS_WHAT_IT_NAMES[0] {
            self.reads_what_it_names = Some(ours);
            return;
        }
        if !COUNT_WHAT_IS_DROPPED.contains(&at.as_str()) {
            self.found.push(found);
            return;
        }
        let [ours, theirs] = [ours, theirs].map(|mut answer| {
            let parts = &mut answer["result"]["structuredContent"]["by_design"];
            parts.as_object_mut().unwrap().remove(MILL).unwrap();
            answer
        });
        self.found.extend(difference(&ours, &theirs, &at));
        self.differing.push(at);
    }

    fn end(self) {
        assert!(
            self.found.is_empty(),
            "{} differ\n{}",
            self.found.len(),
            self.found.join("\n")
        );
        assert_eq!(self.differing, COUNT_WHAT_IS_DROPPED, "named as differing");
        let counted = [("hub", 173), ("no gateway", 6), ("own machine", 6)];
        assert_eq!(
            self.calls,
            BTreeMap::from(counted.map(|(run, n)| (run.to_string(), n)))
        );
    }
}

#[test]
fn a_claim_on_another_designs_record_comes_to_what_it_comes_to_in_reflow2() {
    let file: Value = serde_json::from_str(CAPTURED).unwrap();
    let program = Program::new(callpath::VERSION).unwrap();
    let mut here = AsHere::new();
    let mut compared = Compared::default();
    for run in file["runs"].as_array().unwrap() {
        let folder = Folder::of(&program, &file["designs"], &file["stamp"]);
        let name = run["run"].as_str().unwrap();
        let sent = run["way"].as_str().unwrap();
        let counts = Counts::default();
        for c in run["calls"].as_array().unwrap() {
            let (answer, _) = called(
                &program,
                &folder,
                c["tool"].as_str().unwrap(),
                &c["args"],
                &connection(way(sent)),
                &facts(&folder, sent, &c["meta"]),
                &counts,
            );
            compared.one(&mut here, name, c, &answer);
        }
        assert!(
            folder.most_held.load(Ordering::SeqCst) <= 1,
            "one design is held at a time"
        );
    }
    compared.end();
}

/// The same calls made on the program itself: hosted over HTTP behind the gateway, with no gateway, and over the input and
/// output of a program that holds the one design.
#[cfg(feature = "rocksdb")]
#[test]
fn over_the_protocol_it_comes_to_the_same() {
    let file: Value = serde_json::from_str(CAPTURED).unwrap();
    let mut here = AsHere::new();
    let mut compared = Compared::default();
    let runs = file["runs"].as_array().unwrap().iter();
    hub_over_the_protocol::each_call(&file, runs, |run, c, answer| {
        compared.one(&mut here, run, c, &answer);
    });
    compared.end();
}

/// The designs of the capture behind the gateway, and calls on the hub.
struct Hub {
    program: Program,
    folder: Arc<Folder>,
}

impl Hub {
    fn new() -> Self {
        let program = Program::new(callpath::VERSION).unwrap();
        let file: Value = serde_json::from_str(CAPTURED).unwrap();
        Self {
            folder: Folder::of(&program, &file["designs"], &file["stamp"]),
            program,
        }
    }

    fn may_read(&self, readable: &[&str]) -> CallFacts {
        let readable: Vec<&str> = readable.iter().copied().chain([HUB]).collect();
        let meta = json!({"reflow2/view_graph_ids": VIEW, "reflow2/readable_graph_ids": readable});
        facts(&self.folder, "gateway", &meta)
    }

    /// The reply's data, and the design each find made for it was of.
    fn ask(&self, tool: &str, a: Value, facts: &CallFacts) -> (Value, Vec<String>) {
        let connection = connection(way("gateway"));
        let counts = Counts::default();
        let (answer, _) = called(
            &self.program,
            &self.folder,
            tool,
            &a,
            &connection,
            facts,
            &counts,
        );
        let asked = std::mem::take(&mut *self.folder.asked.lock().unwrap());
        let asked = asked.into_iter().map(|(id, _)| id).collect();
        (answer.unwrap().structured_content.unwrap(), asked)
    }

    fn status(&self, claim: &str, facts: &CallFacts) -> String {
        let (reply, _) = self.ask("get_node", json!({"node_id": claim, "member": HUB}), facts);
        let status = &reply["node"]["proof_status"]["status"];
        status.as_str().unwrap().into()
    }
}

/// A design whose reasoning rests on nothing elsewhere reaches for no other design, whatever is asked of it; one whose
/// reasoning does reaches once for each design it rests on, whatever is asked and however many records of it; and a tool
/// that says nothing of the reasoning reaches for none. `loop_status` reaches once more for the hub and each member the
/// caller may read, before the call is aimed, for what they say of one another; and on the hub itself, once more for what is
/// open in each.
#[test]
fn a_design_is_reached_only_where_a_claim_rests_on_it_and_once_for_a_call() {
    let hub = Hub::new();
    let facts = hub.may_read(&VIEW);
    let big = 20_000_000;
    for (tool, a) in [
        ("get_node", json!({"node_id": "req:there-is-honey"})),
        ("detect_gaps", json!({"budget_chars": big})),
        ("graph_report", json!({"budget_chars": big})),
        ("closure_report", json!({})),
        ("loop_status", json!({"budget_chars": big})),
        ("reasoning_report", json!({"budget_chars": big})),
    ] {
        for (member, wanted) in [
            (APART, vec![APART]),
            // The hub is here; each design it rests on is found once, the yard being served to nobody.
            (HUB, vec![MILL, FIELD, HUB]),
        ] {
            let mut a = a.clone();
            a["member"] = json!(member);
            if member == HUB && tool == "get_node" {
                a["node_id"] = json!("req:both");
            }
            let (_, mut asked) = hub.ask(tool, a, &facts);
            asked.sort();
            let mut wanted = wanted;
            if tool == "loop_status" {
                wanted.extend([HUB].into_iter().chain(VIEW));
                if member == HUB {
                    wanted.extend([HUB].into_iter().chain(VIEW));
                }
            }
            wanted.sort_unstable();
            assert_eq!(asked, wanted, "{tool} on {member}");
        }
    }
    let schema = json!({"member": HUB, "node_type": "Requirement"});
    let (_, asked) = hub.ask("describe_schema", schema, &facts);
    assert_eq!(asked, Vec::<String>::new());
    assert_eq!(hub.folder.most_held.load(Ordering::SeqCst), 1);
}

/// A write reaches what it names besides, once for a design, whichever way it names it; one that names nothing elsewhere
/// reaches no more than a read does; and neither does a read that names a reference nothing rests on.
#[test]
fn a_write_reaches_the_designs_it_names_and_each_once() {
    let hub = Hub::new();
    let facts = hub.may_read(&VIEW);
    let step = |id: &str, premises: Value, member: &str, to: &str| json!({"id": id, "rule": "all", "premises": premises, "conclusion": to, "member": member});
    let link = json!({"node_id": "req:both", "member": HUB, "links": [{"relation": "DEPENDS_ON", "evidence": "It waits on it.",
        "other_design": APART, "other_id": "req:the-hive-is-full"}]});
    let (gate, honey) = (
        format!("xref:{FIELD}:req:the-gate-is-shut"),
        format!("xref:{APART}:req:the-hive-is-full"),
    );
    let near = json!(["req:the-hive-is-full"]);
    for (tool, a, wanted) in [
        ("review_relations", link, vec![MILL, FIELD, APART, HUB]),
        // The reference is there now, and nothing rests on it.
        (
            "get_node",
            json!({"node_id": honey, "member": HUB}),
            vec![MILL, FIELD, HUB],
        ),
        (
            "add_inference",
            step("inf:one", json!([gate, honey]), HUB, "req:unsigned"),
            vec![MILL, FIELD, APART, HUB],
        ),
        (
            "add_inference",
            step("inf:two", near, APART, "req:there-is-honey"),
            vec![APART],
        ),
    ] {
        let (_, mut asked) = hub.ask(tool, a.clone(), &facts);
        asked.sort();
        let mut wanted = wanted;
        wanted.sort_unstable();
        assert_eq!(asked, wanted, "{tool} {a}");
    }
    assert_eq!(hub.folder.most_held.load(Ordering::SeqCst), 1);
}

/// A line of reasoning read back from every design of a hub keeps to the size asked for, as every read of a hub does, and
/// each design's page holds whole claims and says where the rest begins.
#[test]
fn the_reasoning_of_every_design_keeps_to_the_size_asked_for() {
    let hub = Hub::new();
    let facts = hub.may_read(&VIEW);
    let (whole, _) = hub.ask(
        "reasoning_report",
        json!({"budget_chars": 20_000_000}),
        &facts,
    );
    let (held, _) = hub.ask("reasoning_report", json!({"budget_chars": 40_000}), &facts);
    let (whole, held) = (&whole["by_design"], held);
    assert!(held.to_string().chars().count() <= 40_000);
    let mut cut = 0;
    for (design, part) in held["by_design"].as_object().unwrap() {
        let of = whole[design]["claims"].as_array().unwrap();
        let shown = part["claims"].as_array().unwrap();
        assert!(!shown.is_empty(), "{design}");
        for (claim, whole) in shown.iter().zip(of) {
            assert_eq!(claim["id"], whole["id"], "{design}");
            assert_eq!(claim["why"], whole["why"], "{design}");
        }
        if shown.len() < of.len() {
            assert_eq!(part["next_offset"], json!(shown.len()), "{design}");
            cut += 1;
        }
    }
    assert!(cut > 0, "a design's page was cut");
}

/// What one call read of another design is not there for the next, whichever way round they come: two callers who may read
/// different designs ask of one commit of the bakery.
#[test]
fn what_was_read_of_another_design_is_not_kept_past_the_call() {
    let hub = Hub::new();
    let (all, alone) = (hub.may_read(&VIEW), hub.may_read(&[]));
    for _ in 0..2 {
        assert_eq!(hub.status("req:further", &all), "proven");
        assert_eq!(hub.status("req:further", &alone), "unproven");
        assert_eq!(hub.status("req:by-kept-shut", &alone), "unproven");
        assert_eq!(
            hub.status("req:by-kept-shut", &hub.may_read(&[STORE])),
            "proven"
        );
    }
    // The whole design's reports are kept with a view where they rest on it alone.
    let reports = |facts: &CallFacts| {
        ["loop_status", "detect_gaps", "graph_report"].map(|tool| {
            let mut reply = hub.ask(tool, json!({"member": HUB}), facts).0;
            not_held(&mut reply);
            reply
        })
    };
    let (first, second) = (reports(&all), reports(&alone));
    assert_ne!(first[0], second[0]);
    assert_eq!(reports(&all), first);
    assert_eq!(reports(&alone), second);
}

/// A caller learns the id of a design a premise names, which is in the bakery's own record, and that they may not read it;
/// never whether it is served, whether it holds the record, or anything it says.
#[test]
fn nothing_of_a_design_the_caller_may_not_read_is_said() {
    let hub = Hub::new();
    let facts = hub.may_read(&VIEW);
    let xref = format!("xref:{STORE}:req:the-secret-recipe");
    let why = |design: &str, step: &str, facts: &CallFacts| {
        let a = json!({"node_id": step, "member": HUB});
        let (reply, asked) = hub.ask("get_node", a, facts);
        assert!(
            !asked.iter().any(|id| id == design),
            "{design} was reached for"
        );
        let premise = &reply["node"]["inference_reading"]["premises"][0];
        assert_eq!(premise["truth"], "unknown");
        premise["why"].as_str().unwrap().replace(design, "<it>")
    };
    // One that is served and one that is not read alike to a caller who may read neither.
    let served = why(STORE, "inf:by-kept-shut", &facts);
    let not_served = why("6666666666666666", "inf:by-not-served", &facts);
    assert_eq!(
        served.replace("req:the-secret-recipe", "<record>"),
        not_served.replace("req:the-carts-are-here", "<record>")
    );
    for (tool, a) in [
        ("loop_status", json!({"budget_chars": 20_000_000})),
        ("detect_gaps", json!({"budget_chars": 20_000_000})),
        ("graph_report", json!({"budget_chars": 20_000_000})),
        ("propagate_from", json!({"seed_ids": [xref, "req:both"]})),
    ] {
        let (reply, _) = hub.ask(tool, a, &facts);
        let said = reply.to_string();
        assert!(
            !said.contains("a-second-secret"),
            "{tool} says what the store holds"
        );
    }
}

/// What `get_node` takes on a claim that rests on records of other designs, beside one that rests on as many of its own, on
/// made-up designs open in memory: a hub and a mill of the everyday size, each with twenty claims that ten steps in a row
/// lead up to, and twenty small designs with one such claim each. Run by hand on a release build, and what it measured is
/// written into docs/checks.md: `cargo test -p host --release --test reflow2_premises_elsewhere -- --ignored --nocapture`.
#[test]
#[ignore = "a timing, run by hand on a release build: see this test's note"]
fn what_a_premise_elsewhere_costs() {
    fn put(doc: &mut Value, kind: &str, id: &str, properties: Value) {
        let record = json!({"node_type": kind, "node_id": id, "properties": properties});
        doc["nodes"].as_array_mut().unwrap().push(record);
    }
    fn link(doc: &mut Value, kind: &str, from: &str, to: &str) {
        let link = json!({"edge_type": kind, "from_id": from, "to_id": to, "properties": {}});
        doc["edges"].as_array_mut().unwrap().push(link);
    }
    fn claim(doc: &mut Value, id: &str, premises: &[String]) {
        let plain = json!({"name": id, "statement": id});
        put(doc, "Requirement", &format!("req:{id}"), plain);
        let step = format!("inf:{id}");
        put(doc, "Inference", &step, json!({"name": id, "rule": "all"}));
        for premise in premises {
            link(doc, "PREMISE_OF", premise, &step);
        }
        link(doc, "CONCLUDES", &step, &format!("req:{id}"));
    }
    /// So many claims, each ten steps above its ground.
    fn argued(doc: &mut Value, claims: usize) {
        for n in 0..claims {
            let ground = json!({"name": "Ground", "statement": "Given.", "taken_as_given": true});
            put(doc, "Requirement", &format!("req:ground-{n}"), ground);
            let mut below = format!("req:ground-{n}");
            for level in 1..10 {
                claim(doc, &format!("between-{n}-{level}"), &[below]);
                below = format!("req:between-{n}-{level}");
            }
            claim(doc, &format!("top-{n}"), &[below]);
        }
    }
    fn mirrored(doc: &mut Value, design: &str, record: &str) -> String {
        let id = format!("xref:{design}:{record}");
        put(
            doc,
            "Resource",
            &id,
            json!({"name": record, "resource_type": "design-node-reference",
            "design_graph_id": design, "design_node_id": record}),
        );
        id
    }
    let program = Program::new(callpath::VERSION).unwrap();
    let small = |n: usize| format!("{:016x}", 0x5000 + n);
    let (stamp, base, _, _) = scaled_design::document_linked_as_the_everyday(9_500);
    let everyday = |id: &str| {
        let mut doc = base.clone();
        doc["graph_id"] = json!(id);
        argued(&mut doc, 20);
        doc
    };
    let mut exports = serde_json::Map::new();
    exports.insert(MILL.into(), everyday(MILL));
    for n in 0..20 {
        let mut doc = scaled_design::document_linked_as_the_everyday(1_000).1;
        doc["graph_id"] = json!(small(n));
        argued(&mut doc, 1);
        exports.insert(small(n), doc);
    }
    let hub = |rests_elsewhere: bool| {
        let mut doc = everyday(HUB);
        let near: Vec<String> = (0..20).map(|n| format!("req:top-{n}")).collect();
        claim(&mut doc, "on-one-near", &near[..1]);
        claim(&mut doc, "on-twenty-near", &near);
        doc.as_object_mut().unwrap().remove("content_hash");
        if rests_elsewhere {
            claim_elsewhere(&mut doc, &small);
        }
        doc
    };
    fn claim_elsewhere(doc: &mut Value, small: &dyn Fn(usize) -> String) {
        let at_the_mill: Vec<String> = (0..20)
            .map(|n| mirrored(doc, MILL, &format!("req:top-{n}")))
            .collect();
        claim(doc, "on-one-far", &at_the_mill[..1]);
        claim(doc, "on-twenty-far", &at_the_mill);
        let one_each: Vec<String> = (0..20)
            .map(|n| mirrored(doc, &small(n), "req:top-0"))
            .collect();
        claim(doc, "on-twenty-designs", &one_each);
    }
    let everywhere: Vec<String> = (0..20)
        .map(small)
        .chain([MILL.into(), HUB.into()])
        .collect();
    let time = |folder: &Arc<Folder>, label: &str, tool: &str, a: Value, readable: &[String]| {
        let meta = json!({"reflow2/readable_graph_ids": readable});
        let facts = facts(folder, "gateway", &meta);
        let connection = connection(way("gateway"));
        for ask in ["first", "again"] {
            let began = std::time::Instant::now();
            let (answer, _) = called(
                &program,
                folder,
                tool,
                &a,
                &connection,
                &facts,
                &Counts::default(),
            );
            let took = began.elapsed().as_secs_f64();
            let reply = answer.unwrap().structured_content.unwrap();
            let finds = std::mem::take(&mut *folder.asked.lock().unwrap()).len();
            println!("TIME {label}, {ask}: {took:.3} s, {finds} designs found");
            if tool == "get_node" {
                // Each is held up, and by steps nobody confirmed.
                assert_eq!(reply["node"]["proof_status"]["status"], "shown", "{label}");
                assert!(took < 1.0, "{label}: {took} s, over the limit of get_node");
            }
        }
    };
    for (name, rests_elsewhere, claims) in [
        (
            "a hub that rests on nothing elsewhere",
            false,
            &["on-one-near", "on-twenty-near"][..],
        ),
        (
            "a hub that rests on 21 others",
            true,
            &[
                "on-one-near",
                "on-twenty-near",
                "on-one-far",
                "on-twenty-far",
                "on-twenty-designs",
            ][..],
        ),
    ] {
        exports.insert(HUB.into(), hub(rests_elsewhere));
        // Opened anew for each claim, so that each first ask finds nothing kept.
        for on in claims {
            let folder = Folder::of(&program, &Value::Object(exports.clone()), &stamp);
            let a = json!({"node_id": format!("req:{on}")});
            time(
                &folder,
                &format!("{name}: {on}"),
                "get_node",
                a,
                &everywhere,
            );
        }
        let folder = Folder::of(&program, &Value::Object(exports.clone()), &stamp);
        let label = format!("{name}: loop_status");
        time(&folder, &label, "loop_status", json!({}), &everywhere);
    }
    let folder = Folder::of(&program, &Value::Object(exports), &stamp);
    let only_the_mill = [MILL.to_string(), HUB.to_string()];
    for (label, readable) in [
        ("everything", &everywhere[..]),
        ("the mill alone", &only_the_mill),
    ] {
        let a = json!({"node_id": "req:on-one-far"});
        let label = format!("on one far, may read {label}");
        time(&folder, &label, "get_node", a, readable);
    }
}
