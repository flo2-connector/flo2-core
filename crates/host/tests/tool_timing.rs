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
//! A second run in this file, `propagate_from_reads_the_plans_of_open_increments_of_real_size`, times
//! `propagate_from` alone on the same made-up design given open increments with plans of real size (2026-12-16):
//! five of 40 scheduled items each; then the same with one more of 2,000 scheduled items that no walk of the run
//! reaches, read as arrived; then the same with that one open. For its field `increments_reached` the tool asks
//! for the ids that touch each open increment its walk does not hold the record of, and since 2026-12-17 those ids
//! are kept: the first ask about an increment reads its plan whole, and each commit after changes the kept ids in
//! place (detailed design 15, "The open increments a change's radius reaches"; detailed design 4, "The ids chained
//! to a record"). So the run times three things beside the walks: the first ask about a plan, alone, in this
//! process, on the design the program left; the walks with every plan kept; and a write that schedules many items
//! at once for an increment, once before any plan is kept and once after, the same write but for the ids its
//! commit changes. And since later that day, when `views` began to keep the design network and the centrality
//! measure through a write that leaves the network as it was (detailed design 4, section 3, "When the network is
//! kept"): the walk after each scheduling write, held to the tool's limit; one item scheduled alone and the walk
//! after it, held the same; and a record made that the network holds, with the walk after it, which works the
//! measure out again and is printed. It is run the same way:
//!
//! ```text
//! cargo test -p host --release --test tool_timing -- --ignored --nocapture propagate_from_reads
//! ```
//!
//! Seconds, sizes and counts only are printed: never a reply, and never the words of a refusal.

#![cfg(feature = "rocksdb")]

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::Instant;

use serde_json::{Value, json};

#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;
#[path = "../../tools/tests/shared/scaled_design.rs"]
mod scaled_design;
use a_client::RunFolder;

/// The everyday size: a design the size of reflow2's own.
const EVERYDAY_SIZE: usize = 9_500;

/// The limit on opening the design, in seconds.
const OPENING: f64 = 1.0;

/// The tool limits, in seconds (docs/checks.md, section 5): the owner's six of 2026-12-02, `loop_status`'s of
/// 2026-12-18, as `detect_gaps` has (increment "a change leaves something owed", step 6), and `add_capability`'s of
/// the same day, as the other writes have (the owner's ruling on step 7, whose field its reply holds). Each call of
/// a limited tool in the plan is held to it, `loop_status` asked first and asked again alike.
const LIMITS: [(&str, f64); 8] = [
    ("get_node", 1.0),
    ("search_design", 1.0),
    ("add_change_event", 1.0),
    ("replace_text", 1.0),
    ("detect_gaps", 5.0),
    ("propagate_from", 5.0),
    ("loop_status", 5.0),
    ("add_capability", 1.0),
];

/// The other reports that read a whole design and take no argument, timed so that a limit can be set for each:
/// they have none yet, but `loop_status`, which has one since 2026-12-18 and is timed here in the same place.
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
        // The session goes through the holder the program starts (detailed design 13, choice R7), so opening is
        // timed through it; a short idle time keeps that holder from outliving the test by a minute.
        let mut child = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
            .arg("--graph-path")
            .arg(store)
            .env("FLO2_CORE_HOLDER_IDLE", "1")
            .env("XDG_RUNTIME_DIR", RunFolder::path())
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
    // A second open increment that nothing is scheduled for (2026-12-16), beside those the made-up design holds
    // of its own, which nothing is scheduled for either: no walk finds every open increment, so `propagate_from`
    // is timed with the reading of which open increments its walk reaches reading on every call. The second run
    // of this file times that reading on plans of real size.
    doc["nodes"].as_array_mut().expect("records").push(
        json!({"node_type": "DesignEpoch", "node_id": "epoch:a-timing-probe-nothing-is-for",
            "properties": {"name": "An open increment nothing is scheduled for, for the timing",
                           "epoch_type": "milestone", "sequence": 10, "status": "planned"}}),
    );
    // What is accepted and scheduled for nothing (2026-12-17), in a block of its own below.
    let to_accept = accepted_for_the_timing(&mut doc);
    // How many open increments the design holds, and how many of them something is scheduled for.
    let open: Vec<&str> = doc["nodes"]
        .as_array()
        .expect("records")
        .iter()
        .filter(|n| n["node_type"] == "DesignEpoch" && n["properties"]["status"] == "planned")
        .filter_map(|n| n["node_id"].as_str())
        .collect();
    let with_a_plan = open
        .iter()
        .filter(|id| {
            doc["edges"]
                .as_array()
                .expect("links")
                .iter()
                .any(|e| e["edge_type"] == "SCHEDULED_FOR" && e["to_id"] == **id)
        })
        .count();
    println!(
        "TIME open increments in the design: {}, of which {with_a_plan} with something scheduled for it",
        open.len()
    );
    doc["stamp"] = stamp;
    let file = folder.join("made-up.json");
    std::fs::write(&file, doc.to_string()).expect("the design written");
    let mut plan = vec![
        json!({"tool": "get_node", "args": {"id": seed}, "expect": "node"}),
        json!({"tool": "search_design", "args": {"query": "the valve shuts when the tank is full"},
               "expect": "hits"}),
        json!({"tool": "propagate_from", "args": {"seed_ids": [seed]}, "expect": "total_impacted"}),
        // The walk from that record ends before its depth, at 16 records. Three walks from a release, which ships
        // hundreds of files and parts, are timed beside it (2026-12-16): whole, and cut at two links and at three,
        // where hundreds of records and more are at the depth the walk was held to. The centrality measure is kept
        // from the call above, so these are the walk and the reading of the open increments alone.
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
    // A source made new (2026-12-17), last for the same reason: stage 12 reads what the write left unanswered,
    // within its allowance, and finds nothing behind it. The `replace_text` above changes a source's words, so its
    // reply is timed with that reading doing its work behind a requirement a function delivers.
    plan.push(
        json!({"tool": "add_requirement", "label": "add_requirement, a source made new",
                     "args": {"id": "req:a-timing-probe-is-new", "name": "A timing probe is new",
                              "statement": "The timing probe's tank is read before each write."},
                     "expect": "increment"}),
    );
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
        .env("XDG_RUNTIME_DIR", RunFolder::path())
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
    let _run = RunFolder::new();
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
        if tool == "propagate_from" && !refused {
            // What the walk held, so that the figures written beside these times are a run's and no one's count:
            // the records reached, how many of them are at the depth the walk was held to, and how many open
            // increments the reply names.
            let depth = data["max_depth"].as_u64();
            let at_the_depth = data["counts_by_distance"]
                .as_array()
                .and_then(|bands| bands.iter().find(|b| b["distance"].as_u64() == depth))
                .and_then(|b| b["count"].as_u64())
                .unwrap_or(0);
            println!(
                "TIME   it reached {} records, {at_the_depth} of them at the depth it was held to ({}); open \
                 increments named: {}",
                data["total_impacted"], data["max_depth"], data["increments_reached"]["count"]
            );
        }
        // The size of the walk the time is for: the records at the depth the walk was held to, of all it reached,
        // and how many open increments the reply names.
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
        // What a write left unanswered, in counts (2026-12-17): the sources its reply names, and behind the first
        // the count and whether it reads "or more", so a time is read beside the work the reading did.
        if !refused && (tool == "replace_text" || tool == "add_requirement") {
            let left = &data["left_unanswered"];
            println!(
                "TIME   left unanswered: sources {}, the first's count {}, or more {}",
                left["sources"].as_array().map_or(0, Vec::len),
                left["sources"][0]["count"],
                left["sources"][0]["or_more"]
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
            // And whether it named the function as one no module delivers (2026-12-18, step 7 of the increment "a
            // change leaves something owed"), as a count, for the same reason.
            println!("TIME   with no module: {}", data["with_no_module"]["count"]);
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

// =================================================================================================================
// `propagate_from` on open increments with plans of real size
// =================================================================================================================

/// How many scheduled items each of the five open increments holds.
const ITEMS: usize = 40;

/// How many the one large open increment holds.
const LARGE: usize = 2_000;

/// How often each walk is timed.
const TIMES: usize = 7;

/// How many items the timed write schedules at once.
const MANY: usize = 200;

/// `count` requirements under ids of their own, each satisfied by a function that a file realizes, scheduled for
/// nothing: what a timed write schedules. Scheduled for an increment whose ids are kept, each costs the commit the
/// five asks a build makes for it: what satisfies it and its files and checks, and the files and checks of the
/// function that satisfies it.
fn spare_items(doc: &mut Value, tag: &str, count: usize) {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for i in 0..count {
        let (need, meets, made) = (
            format!("req:spare-{tag}-{i:04}"),
            format!("cap:spare-{tag}-{i:04}"),
            format!("art:spare-{tag}-{i:04}"),
        );
        nodes.extend([
            json!({"node_type": "Requirement", "node_id": need,
                "properties": {"lineage": "original", "name": format!("Need {need}"), "priority": "medium",
                               "provenance": "authored", "statement": format!("It holds for {need}."),
                               "status": "proposed"}}),
            json!({"node_type": "Capability", "node_id": meets,
                "properties": {"description": format!("It does {meets}."), "name": format!("Does {meets}"),
                               "provenance": "authored", "status": "planned"}}),
            json!({"node_type": "Artifact", "node_id": made,
                "properties": {"artifact_type": "code", "location": format!("src/{made}.rs"),
                               "name": format!("File {made}")}}),
        ]);
        edges.extend([
            json!({"edge_type": "SATISFIES", "from_id": meets, "to_id": need, "properties": {}}),
            json!({"edge_type": "REALIZES", "from_id": made, "to_id": meets,
                   "properties": {"conformance": "unchecked"}}),
        ]);
    }
    doc["nodes"].as_array_mut().expect("records").extend(nodes);
    doc["edges"].as_array_mut().expect("links").extend(edges);
}

/// One call that schedules the `count` spare items of `tag` for the increment `epoch`.
fn scheduling(tag: &str, count: usize, epoch: &str) -> Value {
    let edges: Vec<Value> = (0..count)
        .map(|i| {
            json!({"tool": "schedule_for", "arguments": {"item_id": format!("req:spare-{tag}-{i:04}"),
                                                         "target_id": epoch}})
        })
        .collect();
    json!({"edges": edges})
}

/// The first ask for the ids that touch the increment `epoch`, alone and in this process, on the design the
/// program left at `store`, opened as the program opens it: how long the ask took, how many ids it answered, and
/// how many stored items it read. Each call opens the design again, so each is a first ask.
fn first_ask(store: &Path, epoch: &str) -> (f64, usize, u64) {
    let place = store::Place::Folder(store.to_path_buf());
    let opened = store::Store::open(
        &place,
        &callpath::key_spaces(),
        store::OpenMode::OpenExisting,
    )
    .expect("the store opened");
    let design = callpath::put_together(&place, opened, None).expect("the design put together");
    design
        .search()
        .wait_confirmed()
        .expect("the index confirmed");
    let read = |design: &callpath::OpenDesign| {
        let stats = design.design().store_stats();
        stats.values_copied_out + stats.keys_passed_over
    };
    let view = design.design().view();
    let before = read(&design);
    let started = Instant::now();
    let ids = design
        .views()
        .chained_to(&view, epoch)
        .expect("the ids that touch it")
        .count();
    let seconds = started.elapsed().as_secs_f64();
    let stored = read(&design) - before;
    design
        .take_apart()
        .expect("taken apart")
        .close()
        .expect("closed");
    (seconds, ids, stored)
}

/// One increment with a plan of `items` scheduled items, put into the document under ids of its own, tied to
/// nothing else in it, with the `status` given (`planned` is open): half its items are requirements, each satisfied
/// by a function that a file realizes, and half are functions, each realized by a file. Answers how many asks the
/// reading of `propagate_from` makes for it when it is open and the walk does not reach it: with s scheduled items
/// and c records that satisfy one of them, 1 + 3s + 2c, which is 1 + 4 * `items` here.
fn an_increment(doc: &mut Value, tag: &str, sequence: usize, items: usize, status: &str) -> usize {
    assert!(items.is_multiple_of(2));
    let epoch = format!("epoch:plan-{tag}");
    let mut nodes = vec![json!({"node_type": "DesignEpoch", "node_id": epoch,
        "properties": {"name": format!("An open increment of {items} items, for the timing"),
                       "epoch_type": "milestone", "sequence": sequence, "status": status}})];
    let mut edges = Vec::new();
    let requirement = |id: &str| {
        json!({"node_type": "Requirement", "node_id": id,
            "properties": {"lineage": "original", "name": format!("Need {id}"), "priority": "medium",
                           "provenance": "authored", "statement": format!("It holds for {id}."),
                           "status": "proposed"}})
    };
    let function = |id: &str| {
        json!({"node_type": "Capability", "node_id": id,
            "properties": {"description": format!("It does {id}."), "name": format!("Does {id}"),
                           "provenance": "authored", "status": "planned"}})
    };
    let file = |id: &str| {
        json!({"node_type": "Artifact", "node_id": id,
            "properties": {"artifact_type": "code", "location": format!("src/{id}.rs"),
                           "name": format!("File {id}")}})
    };
    let link = |link_type: &str, from: &str, to: &str| {
        let mut link = json!({"edge_type": link_type, "from_id": from, "to_id": to});
        match link_type {
            "REALIZES" => link["properties"] = json!({"conformance": "unchecked"}),
            "SATISFIES" => link["properties"] = json!({}),
            _ => {}
        }
        link
    };
    for i in 0..items / 2 {
        // A requirement of the plan, the function that satisfies it and the file that realizes that.
        let (need, meets, made) = (
            format!("req:plan-{tag}-{i:04}"),
            format!("cap:plan-{tag}-{i:04}-meets"),
            format!("art:plan-{tag}-{i:04}-meets"),
        );
        nodes.extend([requirement(&need), function(&meets), file(&made)]);
        edges.extend([
            link("SCHEDULED_FOR", &need, &epoch),
            link("SATISFIES", &meets, &need),
            link("REALIZES", &made, &meets),
        ]);
        // A function of the plan and the file that realizes it.
        let (does, made) = (
            format!("cap:plan-{tag}-{i:04}"),
            format!("art:plan-{tag}-{i:04}"),
        );
        nodes.extend([function(&does), file(&made)]);
        edges.extend([
            link("SCHEDULED_FOR", &does, &epoch),
            link("REALIZES", &made, &does),
        ]);
    }
    doc["nodes"].as_array_mut().expect("records").extend(nodes);
    doc["edges"].as_array_mut().expect("links").extend(edges);
    1 + 3 * items + 2 * (items / 2)
}

/// What a design of the second run holds beside its five open increments.
#[derive(Clone, Copy, PartialEq)]
enum Large {
    /// Nothing more.
    None,
    /// The increment of [`LARGE`] scheduled items, read as arrived: every record and link of it is in the design,
    /// and its plan is not read, since it is not open.
    Arrived,
    /// The same increment, open.
    Open,
}

/// The made-up design of the everyday size with five open increments of [`ITEMS`] scheduled items each and, as
/// `large` says, one more of [`LARGE`]: the file to import, how many records it holds, and how many asks the
/// reading makes on it the first time, when the walk holds no open increment's record and each plan is read whole.
/// The open increments the made-up design holds of its own, which nothing is scheduled for, are read as arrived
/// here, so that the open increments are these and no other. It also holds the items the timed writes schedule:
/// one to warm the program up, two sets of [`MANY`], and one more.
fn with_plans_of_real_size(folder: &Path, large: Large) -> (PathBuf, usize, usize) {
    let (stamp, mut doc, _, _) = scaled_design::document_linked_as_the_everyday(EVERYDAY_SIZE);
    for node in doc["nodes"].as_array_mut().expect("records") {
        if node["node_type"] == "DesignEpoch" && node["properties"]["status"] == "planned" {
            node["properties"]["status"] = json!("arrived");
        }
    }
    // The ask of the index, and then each open plan to its end.
    let mut asks = 1;
    for e in 0..5 {
        asks += an_increment(&mut doc, &e.to_string(), 100 + e, ITEMS, "planned");
    }
    match large {
        Large::None => {}
        Large::Arrived => {
            an_increment(&mut doc, "large", 200, LARGE, "arrived");
        }
        Large::Open => asks += an_increment(&mut doc, "large", 200, LARGE, "planned"),
    }
    spare_items(&mut doc, "warm", 1);
    spare_items(&mut doc, "first", MANY);
    spare_items(&mut doc, "kept", MANY);
    spare_items(&mut doc, "single", 1);
    // A record that touches no increment and is tied to nothing: the walk from it reaches nothing.
    doc["nodes"].as_array_mut().expect("records").push(
        json!({"node_type": "Requirement", "node_id": "req:plan-tied-to-nothing",
            "properties": {"lineage": "original", "name": "A need tied to nothing", "priority": "medium",
                           "provenance": "authored", "statement": "It holds, and nothing is tied to it.",
                           "status": "proposed"}}),
    );
    let open = doc["nodes"]
        .as_array()
        .expect("records")
        .iter()
        .filter(|n| n["node_type"] == "DesignEpoch" && n["properties"]["status"] == "planned")
        .count();
    assert_eq!(open, 5 + usize::from(large == Large::Open));
    let records = doc["nodes"].as_array().expect("records").len();
    doc["stamp"] = stamp;
    let file = folder.join(format!("plans-{}.json", large as u8));
    std::fs::write(&file, doc.to_string()).expect("the design written");
    (file, records, asks)
}

#[test]
#[ignore = "a timing, run by hand on a release build: see this file's note"]
fn propagate_from_reads_the_plans_of_open_increments_of_real_size() {
    let _run = RunFolder::new();
    let folder = std::env::temp_dir().join(format!(
        "flo2-core-tool-timing-plans-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    let limit = LIMITS
        .iter()
        .find(|(tool, _)| *tool == "propagate_from")
        .map(|(_, limit)| *limit)
        .expect("its limit");
    // The three walks: what is asked, and how many open increments the reply is to name.
    let walks = [
        (
            "from a record tied to nothing",
            json!({"seed_ids": ["req:plan-tied-to-nothing"]}),
            0,
        ),
        (
            "from an item of one increment",
            json!({"seed_ids": ["req:plan-0-0000"]}),
            1,
        ),
        (
            "from a release, 2 links",
            json!({"seed_ids": ["release:made-up-000"], "max_depth": 2}),
            0,
        ),
    ];
    let mut over = Vec::new();
    // The smallest time of each walk on each of the three designs.
    let mut smallest: Vec<Vec<f64>> = Vec::new();
    let mut asked: Vec<usize> = Vec::new();
    for (large, said) in [
        (Large::None, "five open increments"),
        (Large::Arrived, "five, and the large one arrived"),
        (Large::Open, "five, and the large one open"),
    ] {
        let store = folder.join(format!("graph-{}", large as u8));
        let (file, records, asks) = with_plans_of_real_size(&folder, large);
        // A line of its own first: the first line a test prints follows the test's name on one line.
        println!();
        println!(
            "TIME plans: design with {said}: {records} records; import {:.3} s",
            import(&file, &store)
        );
        let (_, mut session) = Session::start(&store);
        // A write that schedules many items at once, before any call has asked about an increment, so no ids are
        // kept and its commit changes none. One item first, so that the timed write is not the program's first.
        // The increment is the last of the five, which no walk of the run starts in, so the walks are the ones
        // this run has timed since 2026-12-16.
        let one = "epoch:plan-4";
        let (_, refused, _, _) = session.call("draw_edges", &scheduling("warm", 1, one));
        assert!(!refused, "the write of one item was refused");
        let (nothing_kept, refused, _, _) =
            session.call("draw_edges", &scheduling("first", MANY, one));
        assert!(!refused, "the write of {MANY} items was refused");
        // Each of those items is a requirement a function satisfies: five asks more when the plan is read.
        let asks = asks + 5 * (1 + MANY);
        println!(
            "TIME plans:   asks of the first reading, which reads each open plan whole: {asks}; of each reading \
             after it: 1"
        );
        asked.push(asks);
        // The first call works out the centrality measure and reads each open plan whole, and both are kept: it
        // is timed apart, and the walks after it are the walk and the kept ids alone.
        let (first, refused, _, _) = session.call("propagate_from", &walks[0].1);
        assert!(!refused, "the first call was refused");
        println!(
            "TIME plans:   {:<34} {first:>9.3} s   (the first call, with the measure and the plans)",
            walks[0].0
        );
        let mut of_this_design = Vec::new();
        for (label, args, named) in &walks {
            let mut times = Vec::new();
            for _ in 0..TIMES {
                let (seconds, refused, _, data) = session.call("propagate_from", args);
                assert!(!refused, "{label}: refused");
                assert_eq!(
                    data["increments_reached"]["count"],
                    json!(named),
                    "{label}: how many open increments the reply names"
                );
                times.push(seconds);
            }
            times.sort_by(f64::total_cmp);
            let (least, middle, most) = (times[0], times[TIMES / 2], times[TIMES - 1]);
            println!(
                "TIME plans:   {label:<34} least {least:>8.4} s   middle {middle:>8.4} s   most {most:>8.4} s   \
                 ({TIMES} calls)"
            );
            if most > limit {
                over.push(format!("{label}, {said}: {most:.3} s"));
            }
            of_this_design.push(least);
        }
        smallest.push(of_this_design);
        // The same write again, of as many other items of the same shape, now that the ids that touch the
        // increment are kept: its commit changes them in place, by the five asks a build makes for each item.
        let (ids_kept, refused, _, _) = session.call("draw_edges", &scheduling("kept", MANY, one));
        assert!(
            !refused,
            "the write of {MANY} items with the ids kept was refused"
        );
        println!(
            "TIME plans:   a write that schedules {MANY} items: {nothing_kept:>8.4} s with no ids kept, \
             {ids_kept:>8.4} s with the ids kept ({} asks at its commit)",
            5 * MANY
        );
        // What that commit left is what the next walk is set against: an item it scheduled, and a file two links
        // behind one, each name the increment. A link that schedules an item for an increment ends at a record
        // the design network does not hold, so the network and the measure stand through that write (since
        // 2026-12-17; detailed design 4, section 3), and each of these walks is held to the limit.
        for (at, seed) in [
            format!("req:spare-kept-{:04}", MANY - 1),
            "art:spare-kept-0000".to_string(),
        ]
        .into_iter()
        .enumerate()
        {
            let (seconds, refused, _, data) = session.call(
                "propagate_from",
                &json!({"seed_ids": [seed], "max_depth": 0}),
            );
            assert!(!refused, "{seed}: refused");
            assert_eq!(
                data["increments_reached"]["count"],
                json!(1),
                "{seed}: the increment it was scheduled for is named"
            );
            println!(
                "TIME plans:   the walk after that write, call {}: {seconds:>8.4} s",
                at + 1
            );
            if seconds > limit {
                over.push(format!(
                    "the walk after a write that schedules {MANY} items, call {}, {said}: {seconds:.3} s",
                    at + 1
                ));
            }
        }
        // One item scheduled, and the walk after it: the same, with one link.
        let (one_link, refused, _, _) = session.call("draw_edges", &scheduling("single", 1, one));
        assert!(
            !refused,
            "the write of one item with the ids kept was refused"
        );
        let (seconds, refused, _, data) = session.call(
            "propagate_from",
            &json!({"seed_ids": ["req:spare-single-0000"], "max_depth": 0}),
        );
        assert!(!refused, "the walk after one item was scheduled: refused");
        assert_eq!(data["increments_reached"]["count"], json!(1));
        println!(
            "TIME plans:   a write that schedules 1 item, the ids kept: {one_link:>8.4} s; the walk after it:              {seconds:>8.4} s"
        );
        if seconds > limit {
            over.push(format!(
                "the walk after a write that schedules 1 item, {said}: {seconds:.3} s"
            ));
        }
        // A record made that the network holds, tied to nothing: the network gains a record, so it and the
        // measure are worked out again at the next walk, as at the first call of the session. That walk is
        // printed, and not held to the limit here, as the first call is not.
        let (made, refused, _, _) = session.call(
            "add_requirement",
            &json!({"id": "req:made-for-the-timing", "name": "The gauge is read from the gate",
                    "statement": "The pressure gauge of the east line is legible from the gate at dusk."}),
        );
        assert!(!refused, "the requirement was refused");
        let (seconds, refused, _, _) = session.call(
            "propagate_from",
            &json!({"seed_ids": ["req:made-for-the-timing"], "max_depth": 0}),
        );
        assert!(!refused, "the walk after a record was made: refused");
        println!(
            "TIME plans:   a record made that the network holds: {made:>8.4} s; the walk after it:              {seconds:>8.4} s   (with the measure worked out again)"
        );
        session.stop();
        // The first ask about one plan, alone: the design opened again in this process for each, as the program
        // opens it. The plan of 40 items and the 402 the writes scheduled, and the large one.
        let mut plans = vec![
            ("epoch:plan-1", ITEMS),
            ("epoch:plan-4", ITEMS + 2 + 2 * MANY),
        ];
        if large != Large::None {
            plans.push(("epoch:plan-large", LARGE));
        }
        for (epoch, items) in plans {
            let mut asks_made: Vec<(f64, usize, u64)> =
                (0..TIMES).map(|_| first_ask(&store, epoch)).collect();
            asks_made.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (least, middle, most) = (
                asks_made[0].0,
                asks_made[TIMES / 2].0,
                asks_made[TIMES - 1].0,
            );
            let (_, ids, stored) = asks_made[0];
            println!(
                "TIME plans:   the first ask about a plan of {items:>4} items: least {least:>8.5} s   middle \
                 {middle:>8.5} s   most {most:>8.5} s   ({ids} ids, {stored} stored items read, {TIMES} opens)"
            );
        }
    }
    // What the large plan costs a walk once its ids are kept: the last two designs hold the same records and
    // links, and differ only in whether the large increment is open. Read on every call, as it was before
    // 2026-12-17, the walk that reaches no increment differed between them by every ask of its plan; kept, it
    // differs by the one look for the walk's ids among those kept. (The first design is smaller, and a call on it
    // is quicker for that too.)
    let more_asks = asked[2] - asked[1];
    let more_seconds = smallest[2][0] - smallest[1][0];
    println!(
        "TIME plans: the plan of {LARGE} items, kept: {more_asks} asks more the first time and none after; \
         {more_seconds:.4} s more on the walk that reaches no increment than with that increment arrived (least \
         of {TIMES} on each)"
    );
    std::fs::remove_dir_all(&folder).expect("the copies deleted");
    assert!(
        over.is_empty(),
        "not within the limit of {limit} s:\n{}",
        over.join("\n")
    );
}
