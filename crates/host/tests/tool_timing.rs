//! The six tool limits and opening, timed through the program (docs/checks.md, section 5; build 5, step 11).
//!
//! The limits are the owner's of 2026-12-02: on a design the size of reflow2's own (about 9,500 records), with
//! the design already open, `get_node`, `search_design`, `add_change_event` and `replace_text` answer within 1
//! second, `detect_gaps` and `propagate_from` within 5 seconds, and opening the design takes at most 1 second.
//!
//! The times are taken as flo2's nightly timing run takes reflow2's (`ops/flo2-tool-timing-session.mjs` in flo2's
//! repository), so the two can be set side by side: the program is started once over its input and output; the
//! opening is timed from the moment it is started until `describe_schema` for one type has answered, a read that
//! opens the design and reads none of it; then each call of a plan is timed, once, from the moment it is sent until
//! its answer is whole. The two writes are made on a copy that is deleted when the run ends.
//!
//! A time changes from one machine to the next, so this is not run with the other tests: it is run by hand, on a
//! release build, and what it measured is written into docs/checks.md with the machine it ran on.
//!
//! ```text
//! cargo test -p host --release --test tool_timing -- --ignored --nocapture
//! ```
//!
//! With nothing more it runs on a made-up design of the everyday size (`crates/tools/tests/shared/
//! scaled_design.rs`), with a plan of its own. Two settings point it at another design, which is never in the
//! repository:
//!
//! - `FLO2_CORE_TIMING_EXPORT`: an exported design to import and time;
//! - `FLO2_CORE_TIMING_PLAN`: the calls to time on it, a JSON list in the form flo2's timing plan has
//!   (`tool`, `args`, `label`, `expect`). A call to a tool flo2-core does not serve is named as not served and
//!   not timed.
//!
//! Seconds, sizes and counts only are printed: never a reply, and never the words of a refusal.

#![cfg(feature = "rocksdb")]

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::Instant;

use serde_json::{Value, json};

#[path = "../../tools/tests/shared/scaled_design.rs"]
mod scaled_design;

/// The everyday size: a design the size of reflow2's own.
const EVERYDAY_SIZE: usize = 9_500;

/// The limit on opening the design, in seconds.
const OPENING: f64 = 1.0;

/// The six tool limits, in seconds (docs/checks.md, section 5).
const LIMITS: [(&str, f64); 6] = [
    ("get_node", 1.0),
    ("search_design", 1.0),
    ("add_change_event", 1.0),
    ("replace_text", 1.0),
    ("detect_gaps", 5.0),
    ("propagate_from", 5.0),
];

/// The other reports that read a whole design and take no argument, timed so that a limit can be set for each:
/// they have none yet.
const REPORTS: [&str; 8] = [
    "loop_status",
    "what_next",
    "open_questions",
    "graph_report",
    "closure_report",
    "choices_in_doubt",
    "repair_report",
    "export_graph",
];

struct Session {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next: u64,
}

impl Session {
    /// Start the program on the design at `store`: the moment it is started, and the session.
    fn start(store: &Path) -> (Instant, Self) {
        let started = Instant::now();
        let mut child = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
            .arg("--graph-path")
            .arg(store)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the program starts");
        let input = child.stdin.take().expect("its input");
        let output = BufReader::new(child.stdout.take().expect("its output"));
        let mut session = Session {
            child,
            input,
            output,
            next: 1,
        };
        session.ask(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {},
                   "clientInfo": {"name": "tool-timing", "version": "1"}}),
        );
        let line = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        writeln!(session.input, "{line}").expect("written");
        (started, session)
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.input, "{line}").expect("written");
        self.input.flush().expect("sent");
        loop {
            let mut reply = String::new();
            assert!(
                self.output.read_line(&mut reply).expect("read") > 0,
                "the program ended before it answered"
            );
            let reply: Value = serde_json::from_str(&reply).expect("one JSON message per line");
            if reply["id"] == json!(id) {
                return reply;
            }
        }
    }

    /// One call: how long it took, whether it was refused, the size of its answer, and its data.
    fn call(&mut self, tool: &str, args: &Value) -> (f64, bool, usize, Value) {
        let sent = Instant::now();
        let answer = self.ask("tools/call", json!({"name": tool, "arguments": args}));
        let seconds = sent.elapsed().as_secs_f64();
        let refused = !answer["error"].is_null() || answer["result"]["isError"] == json!(true);
        let bytes = answer["result"].to_string().len();
        let data = match &answer["result"]["structuredContent"] {
            Value::Object(o) => Value::Object(o.clone()),
            _ => answer["result"]["content"][0]["text"]
                .as_str()
                .and_then(|t| serde_json::from_str(t).ok())
                .unwrap_or(Value::Null),
        };
        (seconds, refused, bytes, data)
    }

    fn stop(self) {
        let Session {
            mut child, input, ..
        } = self;
        drop(input);
        let status = child.wait().expect("the program ended");
        assert!(status.success(), "the program ended with {status}");
    }
}

/// Whether an answer's field holds something, as flo2's timing run reads it: a call that finds nothing answers
/// fast and proves nothing.
fn holds_something(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(_) => true,
    }
}

/// The made-up design of the everyday size as a file to import, and the plan for it: the six calls that have a
/// limit, in the order flo2's plan makes them, with three wider walks after the first, then the reports that have
/// none. Each of the two writes is expected
/// to say the increment it was for (interface 10, section 11), so a run in which that stage did not read is not
/// taken for a time.
fn made_up(folder: &Path) -> (PathBuf, Vec<Value>, usize) {
    let (stamp, mut doc, count, links) =
        scaled_design::document_linked_as_the_everyday(EVERYDAY_SIZE);
    // The everyday size is its links as much as its records: a design with a tenth of the links answers
    // `propagate_from` fifty times sooner than the real one does.
    assert!(
        links as f64 >= count as f64 * scaled_design::EVERYDAY_LINKS_PER_RECORD * 0.95,
        "the made-up design holds {links} links for {count} records, fewer than a design of the everyday size"
    );
    println!("TIME links in the design: {links}");
    // A requirement with a statement that a capability satisfies: a record to read, to change and to follow a
    // change outward from.
    let satisfied: Vec<&str> = doc["edges"]
        .as_array()
        .expect("links")
        .iter()
        .filter(|e| e["edge_type"] == "SATISFIES")
        .filter_map(|e| e["to_id"].as_str())
        .collect();
    let seed = doc["nodes"]
        .as_array()
        .expect("records")
        .iter()
        .find(|n| {
            n["node_type"] == "Requirement"
                && n["properties"]["statement"].is_string()
                && satisfied.contains(&n["node_id"].as_str().unwrap_or_default())
        })
        .and_then(|n| n["node_id"].as_str())
        .expect("a satisfied requirement")
        .to_string();
    // Twelve requirements no capability satisfies, so each reads unfinished (2026-12-16): scheduled for the open
    // increment below, six of them each needing the one before, so that `what_next` is timed with its reading of
    // the current increment doing all of its work: an increment read whole, its unfinished items put in the order
    // of their needs, and the names of the ones shown read.
    let owed: Vec<String> = doc["nodes"]
        .as_array()
        .expect("records")
        .iter()
        .filter(|n| n["node_type"] == "Requirement")
        .filter_map(|n| n["node_id"].as_str())
        .filter(|id| !satisfied.contains(id))
        .take(12)
        .map(str::to_string)
        .collect();
    assert_eq!(owed.len(), 12, "twelve requirements nothing satisfies");
    // An open increment the record is scheduled for (2026-12-16): the two writes are then timed with the stage
    // that reads the increment after every write doing its whole reading, the current increment worked out and
    // what the write touched followed to it, and not the one ask it makes on a design with no open increment.
    doc["nodes"].as_array_mut().expect("records").push(
        json!({"node_type": "DesignEpoch", "node_id": "epoch:a-timing-probe",
            "properties": {"name": "An open increment, for the timing", "epoch_type": "milestone",
                           "sequence": 9, "status": "planned"}}),
    );
    doc["edges"].as_array_mut().expect("links").push(
        json!({"edge_type": "SCHEDULED_FOR", "from_id": seed, "to_id": "epoch:a-timing-probe"}),
    );
    for (i, id) in owed.iter().enumerate() {
        let drawn = doc["edges"].as_array_mut().expect("links");
        drawn.push(
            json!({"edge_type": "SCHEDULED_FOR", "from_id": id, "to_id": "epoch:a-timing-probe"}),
        );
        if (1..6).contains(&i) {
            drawn.push(json!({"edge_type": "DEPENDS_ON", "from_id": id, "to_id": owed[i - 1]}));
        }
    }
    // A second open increment that nothing is scheduled for (2026-12-16): `propagate_from` is then timed with the
    // reading of which open increments its walk reaches doing all it can do. The first increment's own record is
    // in the radius and is found with no read; this one is never found, so the links of every record at the last
    // depth are read to the end.
    doc["nodes"].as_array_mut().expect("records").push(
        json!({"node_type": "DesignEpoch", "node_id": "epoch:a-timing-probe-nothing-is-for",
            "properties": {"name": "An open increment nothing is scheduled for, for the timing",
                           "epoch_type": "milestone", "sequence": 10, "status": "planned"}}),
    );
    // What is accepted and scheduled for nothing (2026-12-17), in a block of its own below.
    let to_accept = accepted_for_the_timing(&mut doc);
    doc["stamp"] = stamp;
    let file = folder.join("made-up.json");
    std::fs::write(&file, doc.to_string()).expect("the design written");
    let mut plan = vec![
        json!({"tool": "get_node", "args": {"id": seed}, "expect": "node"}),
        json!({"tool": "search_design", "args": {"query": "the valve shuts when the tank is full"},
               "expect": "hits"}),
        json!({"tool": "propagate_from", "args": {"seed_ids": [seed]}, "expect": "total_impacted"}),
        // The walk from that record ends two links out, so no record is at the depth it was held to and the reading
        // of the open increments has nothing to read. Three walks from a release, which ships hundreds of files and
        // parts, are timed for it (2026-12-16): whole, and cut at two links and at three, where thousands of
        // records are at the last depth and each one's links are read. The centrality measure is kept from the
        // call above, so these are the walk and the reading alone.
        json!({"tool": "propagate_from", "label": "propagate_from, from a release",
               "args": {"seed_ids": ["release:made-up-000"]}, "expect": "total_impacted"}),
        json!({"tool": "propagate_from", "label": "propagate_from, a release, 2 links",
               "args": {"seed_ids": ["release:made-up-000"], "max_depth": 2}, "expect": "total_impacted"}),
        json!({"tool": "propagate_from", "label": "propagate_from, a release, 3 links",
               "args": {"seed_ids": ["release:made-up-000"], "max_depth": 3}, "expect": "total_impacted"}),
        json!({"tool": "detect_gaps", "args": {}}),
        json!({"tool": "add_change_event", "args": {
            "id": "chg:a-timing-probe-on-a-throwaway-copy",
            "name": "A timing probe, written on a throwaway copy",
            "summary": "Written to time a write. The copy it is written on is deleted when the run ends.",
            "rationale": "A write is timed on a copy so that timing it changes no design anyone keeps.",
            "change_type": "documentation", "subject": "record",
            "affected": [{"node_id": seed}]},
            "expect": "increment"}),
        json!({"tool": "replace_text", "args": {"node_id": seed, "field": "statement",
               "new": "A sentence added to time a write."},
               "expect": "increment"}),
    ];
    for report in REPORTS {
        plan.push(json!({"tool": report, "args": {}}));
    }
    // What is accepted and scheduled for nothing (2026-12-17), after every call above so that none of them is
    // timed on another commit than before. `loop_status` asked again of the same commit reads its findings kept,
    // and reads what is accepted and scheduled for nothing anew: that reading is not kept, so this is its time.
    // Then one accepting write that names no increment, whose reply must hold `increment`: stage 12 reads the
    // record it accepted, what carries it and its delivery.
    plan.push(
        json!({"tool": "loop_status", "label": "loop_status, asked again", "args": {},
                     "expect": "accepted_unscheduled"}),
    );
    plan.push(json!({"tool": "set_requirement_status", "label": "set_requirement_status, accepted",
                     "args": {"requirement_id": to_accept, "status": "accepted"}, "expect": "increment"}));
    // A function built with no requirement behind it (2026-12-17), last, so that no call above is timed on another
    // commit than before: one write that accepts nothing and makes a function `realized` with no requirement named.
    // Its reply must hold `increment`, and stage 12 reads the function, its links, the markers that name it and its
    // acknowledgement, to say the line.
    plan.push(json!({"tool": "add_capability", "label": "add_capability, built, no requirement",
                     "args": {"id": "cap:a-timing-probe-is-built", "name": "A timing probe is built",
                              "description": "Shuts the timing probe's valve when its tank reads full.",
                              "status": "realized"},
                     "expect": "increment"}));
    (file, plan, count)
}

/// How many requirements, and how many ideas, the made-up design is given that are accepted and scheduled for
/// nothing.
const ACCEPTED_FOR_THE_TIMING: (usize, usize) = (100, 25);

/// The made-up design with records that are accepted and scheduled for nothing (2026-12-17; interface 10, section
/// 11), so that `loop_status` and `graph_report` are timed with that reading doing its work: for each record its
/// links are asked, seven asks for a requirement and five for an idea. They are records of their own, linked to
/// nothing, so no record the other calls are timed on is changed. Answers a requirement of the design that a
/// capability satisfies and nothing schedules, for the one accepting write to accept.
fn accepted_for_the_timing(doc: &mut Value) -> String {
    let (requirements, ideas) = ACCEPTED_FOR_THE_TIMING;
    let records = doc["nodes"].as_array_mut().expect("records");
    for i in 0..requirements {
        records.push(json!({"node_type": "Requirement", "node_id": format!("req:a-timing-probe-{i:03}"),
            "properties": {"name": format!("Accepted and scheduled for nothing, for the timing, {i}"),
                           "statement": format!("A statement of its own, for the timing, {i}."),
                           "status": "accepted"}}));
    }
    for i in 0..ideas {
        records.push(json!({"node_type": "Decision", "node_id": format!("dec:a-timing-probe-{i:03}"),
            "properties": {"name": format!("An idea accepted and scheduled for nothing, for the timing, {i}"),
                           "decision": format!("An idea of its own, for the timing, {i}."),
                           "kind": "exploratory", "status": "accepted"}}));
    }
    let ends = |edge_type: &str, end: &str| -> Vec<String> {
        doc["edges"]
            .as_array()
            .expect("links")
            .iter()
            .filter(|e| e["edge_type"] == edge_type)
            .filter_map(|e| e[end].as_str().map(str::to_string))
            .collect()
    };
    let (satisfied, scheduled) = (ends("SATISFIES", "to_id"), ends("SCHEDULED_FOR", "from_id"));
    doc["nodes"]
        .as_array()
        .expect("records")
        .iter()
        .filter(|n| n["node_type"] == "Requirement" && n["properties"]["status"] != "accepted")
        .filter_map(|n| n["node_id"].as_str())
        .find(|id| satisfied.iter().any(|s| s == id) && !scheduled.iter().any(|s| s == id))
        .expect("a satisfied requirement that nothing schedules")
        .to_string()
}

/// Load the exported design `file` into a new store at `store` with the program's own `--import`: how long it took.
fn import(file: &Path, store: &Path) -> f64 {
    let started = Instant::now();
    let status = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
        .arg("--graph-path")
        .arg(store)
        .arg("--import")
        .arg(file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the program ran");
    assert!(status.success(), "the import ended with {status}");
    started.elapsed().as_secs_f64()
}

#[test]
#[ignore = "a timing, run by hand on a release build: see this file's note"]
fn the_six_tools_and_opening_are_within_their_limits() {
    let folder = std::env::temp_dir().join(format!("flo2-core-tool-timing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    let store = folder.join("graph");

    let (file, plan, records) = match std::env::var_os("FLO2_CORE_TIMING_EXPORT") {
        Some(export) => {
            let plan = std::env::var_os("FLO2_CORE_TIMING_PLAN")
                .expect("FLO2_CORE_TIMING_PLAN names the calls to time on FLO2_CORE_TIMING_EXPORT");
            let plan: Vec<Value> =
                serde_json::from_str(&std::fs::read_to_string(plan).expect("the plan read"))
                    .expect("the plan is a JSON list");
            (PathBuf::from(export), plan, 0)
        }
        None => made_up(&folder),
    };
    println!("TIME import of the design: {:.3} s", import(&file, &store));

    let (started, mut session) = Session::start(&store);
    let (_, refused, _, _) = session.call("describe_schema", &json!({"node_type": "Requirement"}));
    let opening = started.elapsed().as_secs_f64();
    assert!(!refused, "the design opened");
    let served: Vec<String> = session.ask("tools/list", json!({}))["result"]["tools"]
        .as_array()
        .expect("the tools")
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_string))
        .collect();
    if records > 0 {
        println!("TIME records in the design: {records}");
    }

    let mut over = Vec::new();
    let within = |seconds: f64, limit: f64| if seconds <= limit { "within" } else { "OVER" };
    println!(
        "TIME {:<34} {:>9.3} s   limit {OPENING} s   {}",
        "opening the design",
        opening,
        within(opening, OPENING)
    );
    if opening > OPENING {
        over.push(format!("opening the design: {opening:.3} s"));
    }
    for entry in &plan {
        let tool = entry["tool"].as_str().expect("a tool");
        let label = entry["label"].as_str().unwrap_or(tool);
        if !served.iter().any(|s| s == tool) {
            println!("TIME {label:<34} not served by flo2-core, not timed");
            continue;
        }
        let args = entry.get("args").cloned().unwrap_or_else(|| json!({}));
        let (seconds, refused, bytes, data) = session.call(tool, &args);
        let limit = LIMITS.iter().find(|(t, _)| *t == tool).map(|(_, l)| *l);
        let empty = entry["expect"]
            .as_str()
            .is_some_and(|field| !refused && !holds_something(&data[field]));
        let verdict = match (refused, empty, limit) {
            (true, _, _) => "refused, which proves nothing",
            (_, true, _) => "found nothing, which proves nothing",
            (_, _, Some(l)) => within(seconds, l),
            (_, _, None) => "no limit yet",
        };
        let limit_said = limit.map_or("limit none".to_string(), |l| format!("limit {l} s"));
        println!("TIME {label:<34} {seconds:>9.3} s   {limit_said}   {verdict}   ({bytes} bytes)");
        // How much of the walk the reading of the open increments had to read: the records at the depth the walk
        // was held to, of all it reached, and how many increments the reply names.
        if tool == "propagate_from" && !refused {
            let at_the_last_depth = data["counts_by_distance"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|band| band["distance"] == data["max_depth"])
                .and_then(|band| band["count"].as_u64())
                .unwrap_or(0);
            println!(
                "TIME   records at the last depth: {at_the_last_depth} of {} reached; open increments named: {}",
                data["total_impacted"], data["increments_reached"]["count"]
            );
        }
        // What the reading of the current increment made, in counts (2026-12-16): the increment's scheduled items,
        // how many are delivered, and how many unfinished ones the reply names and leaves out.
        if tool == "what_next" && !refused {
            let made = &data["current_increment"];
            if made.is_object() {
                println!(
                    "TIME   the current increment: scheduled {}, delivered {}, shown {}, not shown {}",
                    made["scheduled"], made["delivered"], made["shown"], made["not_shown"]
                );
            } else {
                println!("TIME   the current increment: the reply holds no such field");
            }
        }
        // Whether the write's reply named a function built with no requirement behind it (2026-12-17), as a count:
        // a time taken where the line was not said is not taken for its time.
        if tool == "add_capability" && !refused {
            println!(
                "TIME   built with no requirement behind it: {}",
                data["increment"]["built_with_no_requirement"]["count"]
            );
        }
        // What is accepted and scheduled for nothing, as a count (2026-12-17): how many records that reading
        // found, so a time taken where it found none is not taken for its time.
        if tool == "loop_status" && !refused {
            println!(
                "TIME   accepted and scheduled for nothing: {}",
                data["accepted_unscheduled"]["count"]
            );
        }
        if let Some(l) = limit
            && (refused || empty || seconds > l)
        {
            over.push(format!("{label}: {seconds:.3} s, {verdict}"));
        }
    }
    session.stop();
    std::fs::remove_dir_all(&folder).expect("the copy deleted");
    assert!(
        over.is_empty(),
        "not within its limit:\n{}",
        over.join("\n")
    );
}
