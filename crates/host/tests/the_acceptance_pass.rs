//! The acceptance pass (build 8 of 8, step 7; docs/checks.md, section 6): every call the captures hold reflow2 0.105.0's
//! answer to is made on the program itself, as a client makes it, and the two answers are set side by side. It is made
//! twice: over the program's input and output, as a coding agent on a person's own machine reaches it, and over HTTP,
//! hosted behind a stand-in for the trusted gateway, as flo2.io reaches it.
//!
//! Each design is set up as reflow2's was: by importing the document reflow2 answered on, or started empty, with the
//! calls that came before the first captured one (`captured/setups.json`). The calls are then made in the order they
//! were captured, on one connection. What flo2-core answers otherwise is read from the one place it is kept,
//! `crates/tools/tests/shared/as_here.rs`; a difference it does not name fails the pass, and so does a rule or a row that
//! is met nowhere.
//!
//! Served for others, reflow2 itself answers some calls otherwise: a signature must be the caller's, and what a call
//! writes is credited to them. Those answers were captured from reflow2 0.105.0 served over HTTP behind the same
//! stand-in (`captured/served_for_others.json`), and are the ones compared there. Every call carries what the gateway
//! sends: the design the caller may read, a seat, and the caller, who is the person the call signs for
//! ([`who_it_signs_for`]).
//!
//! A third time the reports that say what is delivered are asked, of the same designs with one thing said that nobody
//! said: each link that does not say how much of a requirement it covers says `full`. reflow2 reads a link that says
//! nothing so, and flo2-core does not (interface 10, section 8, since 2026-12-23), so there its reports are reflow2's in
//! every field, with nothing of that difference to name.
//!
//! What is not made here, with why, is in [`NOT_MADE`], counted.
//!
//! Every wait has an end (`shared/a_client.rs`), so a program that does not answer fails the pass and is ended.

#![cfg(feature = "rocksdb")]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use callpath::Program;
use callpath::session::{Allows, CallFacts, Connection, Counts, WayOfRunning};
use serde_json::{Value, json};
use store::{OpenMode, Place, Store};

#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;
use a_client::{Folder, GATEWAY, Hosted, Session};

#[path = "../../tools/tests/shared/as_here.rs"]
#[allow(dead_code)]
mod as_here;
use as_here::{Answer, AsHere, RULES, SoFar, said_first};

#[path = "../../tools/tests/shared/captures.rs"]
#[allow(dead_code)]
mod captures;
use captures::{Captured, all};

/// The captures this pass does not make, the calls each holds, and why.
const NOT_MADE: &[(&str, usize, &str)] = &[(
    "pins",
    99,
    "the designs a design pins come and go between its calls, as files and as a second server; the calls on them are \
     made over input and output by reflow2_local_pins.rs, and hosted by over_http.rs and tools' reflow2_pins.rs",
)];

/// What a pass goes through, held so that a capture left out is seen: the designs and the calls, and how many of the
/// single calls of `answered_otherwise.json` it meets.
struct Whole {
    designs: usize,
    calls: usize,
    rows: usize,
    /// The rules it does not meet, and why not.
    not_met: &'static [(&'static str, &'static str)],
    /// The sentences on the program's name it alone does not meet, and why not.
    not_named: &'static [(&'static str, &'static str)],
}

const OVER_INPUT_AND_OUTPUT: Whole = Whole {
    designs: 1456,
    calls: 8860,
    rows: 80,
    not_met: &[],
    not_named: &[],
};

/// Without the design asked of a program started for reading only: one program serves every design here, for writing.
const HOSTED: Whole = Whole {
    designs: 1455,
    calls: 8845,
    rows: 82,
    not_met: &[
        (
            "a step of the batch is said once",
            "the gateway's seat is another on each call here, and a step is said once to a seat",
        ),
        (
            "the exported file is behind the design",
            "no path is served hosted, so no file is followed",
        ),
        (
            "what an import replaced is kept",
            "the document of the one recorded import that replaces a record first brings an accepted record too, and is \
             refused hosted, where nobody is named to settle it",
        ),
    ],
    not_named: &[(
        "names a person; reflow2 will not",
        "a claim by somebody the design does not hold is refused before, since the gateway names them as the caller",
    )],
};

/// The edits of the schema's descriptions (`crates/schema/src/said_otherwise.rs`) that no answer meets, by reflow2's words,
/// and why. Every other one, 77 of the 78, is met on the way in the answers of `describe_schema`.
const IN_NO_ANSWER: &[(&str, &str)] = &[(
    "flow_report reads it as who performs a step of an assembly flow",
    "the note on what a value makes of a link, which neither program gives in any answer",
)];

const OF_A_TOOL: &str = "a tool's description, which no recorded answer quotes so far: held by tools' the_served_list.rs";
const OF_THE_SCHEMA: &str = "a description of the schema's, which no recorded answer quotes so far: held by schema's \
                             interface_check.rs";
const OF_A_PIN: &str = "said of a file a design pins: met by reflow2_local_pins.rs";
const OF_A_REAL_DESIGN: &str =
    "met on real designs only, by the scripts that compare the two (tools/compare-*.py)";

/// The sentences that call the program by its name, by reflow2's words, that no answer meets either way, and why. Every
/// other one is met on the way.
const NAMED_IN_NO_ANSWER: &[(&str, &str)] = &[
    ("NEVER COMPUTED BY REFLOW2", OF_THE_SCHEMA),
    (
        "NOT VALIDATED: reflow2 records what you say a run found and never",
        OF_A_TOOL,
    ),
    ("a reflow2 item layout holds", OF_A_PIN),
    ("a stamp saying which reflow2 wrote it", OF_A_TOOL),
    ("always matches the reflow2 you are talking to", OF_A_TOOL),
    ("an older reflow2. Nothing reads", OF_A_REAL_DESIGN),
    ("can re-run. reflow2 opens no file", OF_THE_SCHEMA),
    ("can record what reflow2 never anticipated", OF_A_TOOL),
    ("harness text and reflow2 never", OF_A_TOOL),
    ("is ITSELF a reflow2 design", OF_A_TOOL),
    ("is not a readable reflow2 export,", OF_A_PIN),
    ("is not a reflow2 design stamp:", OF_A_PIN),
    ("is not a reflow2 design:", OF_A_PIN),
    ("is not a reflow2 export document:", OF_A_PIN),
    ("is not a reflow2 item file:", OF_A_PIN),
    ("migrate it across a reflow2 upgrade", OF_A_TOOL),
    ("naming another reflow2 design AND", OF_A_TOOL),
    ("never searched for — reflow2 does no", OF_A_TOOL),
    ("reflow2 never reads the file.", OF_A_TOOL),
    ("says why. reflow2 then CHECKS", OF_A_TOOL),
    ("the call and reflow2 never gets to say", OF_A_REAL_DESIGN),
];

/// Which way the program is reached.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    InputAndOutput,
    Hosted,
    /// Over its input and output, with each link that does not say how much it covers said to cover all
    /// ([`said_to_cover_all`]), and only the reports compared.
    SaidToCoverAll,
}

/// What one worker found.
#[derive(Default)]
struct Found {
    designs: usize,
    calls: usize,
    differences: Vec<String>,
    met: BTreeMap<&'static str, usize>,
    rows: BTreeSet<usize>,
    /// The edits of the schema's descriptions met, by their place in the table.
    schemas: BTreeSet<usize>,
    /// The sentences met that call the program by its name, by their place among them.
    names: BTreeSet<usize>,
}

/// The person a call signs for, whom the gateway names as the caller on it: the one who approves, answers, sends or
/// claims, wherever the arguments name them. Nobody, when the call signs nothing.
fn who_it_signs_for(args: &Value) -> Option<String> {
    match args {
        Value::Object(map) => {
            for name in ["approver", "answered_by", "sender"] {
                if let Some(who) = map.get(name).and_then(Value::as_str)
                    && who.starts_with("who:")
                {
                    return Some(who.into());
                }
            }
            if let Some(who) = map.get("contributor_id").and_then(Value::as_str) {
                return Some(who.into());
            }
            map.values().find_map(who_it_signs_for)
        }
        Value::Array(items) => items.iter().find_map(who_it_signs_for),
        _ => None,
    }
}

/// The id a design is served by, hosted: its place in the list.
fn id(n: usize) -> String {
    format!("{:016x}", 0x1000 + n)
}

/// The tools whose reply says what is delivered, or is made from it: what the third pass compares.
const SAY_WHAT_IS_DELIVERED: [&str; 7] = [
    "arrival_delta",
    "close_increment",
    "closure_report",
    "detect_gaps",
    "graph_report",
    "loop_status",
    "what_next",
];

/// `design` with each link that satisfies a record and does not say how much of it saying `full`: in the document it starts
/// from, and in each call that draws one. How many were said, and whether it is asked any of the reports.
fn said_to_cover_all(mut design: Captured) -> (Captured, usize, bool) {
    fn rows<'a>(value: &'a mut Value, name: &str) -> impl Iterator<Item = &'a mut Value> {
        let list = value.get_mut(name).and_then(Value::as_array_mut);
        list.into_iter().flatten()
    }
    fn say(properties: &mut Value, said: &mut usize) {
        if properties.is_null() {
            *properties = json!({});
        }
        if properties["coverage"].is_null() {
            properties["coverage"] = json!("full");
            *said += 1;
        }
    }
    fn of_a_call(tool: &str, args: &mut Value, said: &mut usize) {
        match tool {
            "add_capability" if args["satisfies"].is_string() => say(args, said),
            "create_edge" if args["edge_type"] == "SATISFIES" => {
                let name = match args.get("properties") {
                    Some(_) => "properties",
                    None => "props",
                };
                say(&mut args[name], said);
            }
            "create_edges" => {
                for edge in rows(args, "edges") {
                    if edge.is_object() {
                        of_a_call("create_edge", edge, said);
                    }
                }
            }
            "draw_edges" => {
                for item in rows(args, "edges") {
                    if item["tool"] == "satisfies" && item["arguments"].is_object() {
                        say(&mut item["arguments"], said);
                    }
                }
            }
            "import_graph" => {
                if let Some(document) = args.get_mut("document") {
                    of_a_document(document, said);
                }
            }
            _ => {}
        }
    }
    fn of_a_document(document: &mut Value, said: &mut usize) {
        for edge in rows(document, "edges") {
            if edge["edge_type"] == "SATISFIES" {
                say(&mut edge["properties"], said);
            }
        }
    }
    let mut said = 0;
    if let Some(export) = &mut design.export {
        of_a_document(export, &mut said);
    }
    let mut asked = false;
    for call in &mut design.calls {
        for (tool, args) in &mut call.before {
            of_a_call(&tool.clone(), args, &mut said);
        }
        let tool = call.call["tool"].as_str().unwrap().to_string();
        asked |= SAY_WHAT_IS_DELIVERED.contains(&tool.as_str());
        of_a_call(&tool, &mut call.call["args"], &mut said);
    }
    (design, said, asked)
}

/// How a call is sent, either way: the tool, the arguments and the metadata; the answer, as a capture keeps one.
type Send<'a> = Box<dyn FnMut(&str, &Value, Option<&Value>) -> Value + 'a>;

/// The captured design `n`, started as reflow2's was and sent its calls.
fn played(
    way: Way,
    n: usize,
    design: &Captured,
    hosted: Option<&Hosted>,
    folder: &Path,
    here: &mut AsHere,
) -> Found {
    let mut found = Found::default();
    let mut so_far = SoFar::default();
    let place = folder.join(n.to_string());
    let mut own = None;
    let mut session: Send = match hosted {
        Some(hosted) => {
            let mut session = hosted.open(&id(n));
            Box::new(move |tool, args, meta| session.call(tool, args, meta))
        }
        None => {
            std::fs::create_dir_all(&place).unwrap();
            let mut session = Session::start(&place, &["--graph-path", ".flo2/graph"]);
            if design.read_only {
                // Made first: a program started for reading only makes no design.
                session.stop();
                session = Session::start(&place, &["--graph-path", ".flo2/graph", "--read-only"]);
            }
            if let Some(export) = &design.export {
                std::fs::write(place.join("in.json"), export.to_string()).unwrap();
                let taken = session.call("import_graph", &json!({"path": "in.json"}), None);
                assert_ne!(
                    taken["result"]["isError"],
                    json!(true),
                    "{}: {taken}",
                    design.name
                );
            }
            own = Some(place.clone());
            Box::new(move |tool, args, meta| session.call(tool, args, meta))
        }
    };
    let mut seat = 0;
    let mut sent = |tool: &str, args: &Value, meta: Option<&Value>| {
        seat += 1;
        let mut meta = meta.cloned();
        if way == Way::Hosted {
            let mut sends = json!({"reflow2/seat": format!("seat-{seat}"), "reflow2/readable_graph_ids": [id(n)]});
            if let Some(who) = who_it_signs_for(args) {
                sends["reflow2/writes_for"] = json!(who);
            }
            for (name, value) in meta.iter().flat_map(|m| m.as_object().unwrap()) {
                sends[name] = value.clone();
            }
            meta = Some(sends);
        }
        session(tool, args, meta.as_ref())
    };
    // Where the person is asked first whether what is built is all of it, and says so (`as_here::SAID_FIRST`).
    for args in said_first(&design.capture, &design.name) {
        let made = sent("draw_edges", &args, None);
        assert_eq!(
            made["result"]["structuredContent"]["applied"],
            json!(true),
            "{}: {made}",
            design.name
        );
        so_far.heard(&Answer::of_the_protocol(&made));
    }
    let mut this = None;
    for (i, call) in design.calls.iter().enumerate() {
        for (tool, args) in &call.before {
            let mut args = args.clone();
            here.say_whether_looked_for(&design.capture, tool, &mut args);
            let made = sent(tool, &args, None);
            so_far.heard(&Answer::of_the_protocol(&made));
            assert!(
                made.get("error").is_none() && made["result"]["isError"] != json!(true),
                "{}, before {}: {tool} was refused: {made}",
                design.name,
                call.label
            );
        }
        let tool = call.call["tool"].as_str().unwrap();
        // What a call says of the design it is on, and of a prompt it was given, is this design's and this prompt's.
        let mut text = so_far.here(&call.call["args"].to_string());
        if text.contains("<this design>") {
            let this = this.get_or_insert_with(|| {
                let who = sent("design_identity", &json!({}), None);
                let this = who["result"]["structuredContent"]["graph_id"]
                    .as_str()
                    .unwrap();
                so_far.prompts.insert("<this design>".into(), this.into());
                this.to_string()
            });
            text = text.replace("<this design>", this);
        }
        let mut args: Value = serde_json::from_str(&text).unwrap();
        here.say_whether_looked_for(&design.capture, tool, &mut args);
        // The one tool not kept that a capture calls: `add_epoch` moves an epoch's status here.
        let mut made = if tool == "set_epoch_status" {
            sent(
                "add_epoch",
                &json!({"id": args["epoch_id"], "status": args["status"]}),
                None,
            )
        } else {
            sent(tool, &args, call.call.get("meta"))
        };
        AsHere::without_that_answer(&design.capture, &mut made);
        let ours = Answer::of_the_protocol(&made);
        if way == Way::SaidToCoverAll && !SAY_WHAT_IS_DELIVERED.contains(&tool) {
            so_far.heard(&ours);
            continue;
        }
        let theirs = match (way, &call.served_for_others) {
            (Way::Hosted, Some(hosted)) => Answer::of_the_protocol(hosted),
            _ => Answer::captured(&call.call),
        };
        found.calls += 1;
        let at = (
            design.capture.as_str(),
            design.name.as_str(),
            call.label.as_str(),
        );
        let mut differ = here.differences(at, &call.call, &theirs, &ours, &mut so_far);
        if way == Way::SaidToCoverAll
            && let Answer::Reply { data, .. } = &ours
            && ["not_said", "links_saying_nothing"]
                .iter()
                .any(|member| data["delivery_standing"].get(member).is_some())
        {
            differ.push(format!(
                "every link says it covers all, and it asks: {}",
                data["delivery_standing"]
            ));
        }
        if !differ.is_empty() {
            found.differences.push(format!(
                "{way:?}: {} / {} / {} (call {i}), {tool} {}\n  {}",
                design.capture,
                design.name,
                call.label,
                text.chars().take(200).collect::<String>(),
                differ.join("\n  ")
            ));
        }
    }
    drop(session);
    if let Some(place) = own {
        let _ = std::fs::remove_dir_all(place);
    }
    found
}

/// A design for the hosted program to serve, made in `folder` by the import a client calls. It is made here and not by a
/// program started for each, as `a_client::make` does: over a thousand starts are most of the pass's time.
fn make(program: &Program, folder: &Path, id: &str, export: Option<&Value>) {
    let folder = folder.join(".reflow2");
    std::fs::create_dir_all(&folder).unwrap();
    let place = Place::Folder(folder.join("graph"));
    let store = Store::open(&place, &callpath::key_spaces(), OpenMode::MakeNew).expect("a store");
    let design =
        callpath::put_together(&place, store, Some((id.into(), id.into()))).expect("a design");
    let identity = json!({"graph_id": id, "label": id, "origin": "adopted", "minted_by": "the acceptance pass"});
    std::fs::write(folder.join("graph.id.json"), identity.to_string()).unwrap();
    if let Some(export) = export {
        let mut document = export.clone();
        document["graph_id"] = json!(id);
        let connection = Connection {
            way: WayOfRunning::OwnMachine,
            allows: Allows {
                open_files: false,
                reach_out: false,
                read_only: false,
            },
            protocol_version: None,
            client: None,
            program_version: callpath::VERSION,
            program_stale: Some(false),
            through_shell: false,
            working_folder: None,
            design_folder: None,
            export_note: None,
            serves_many: false,
            machine: "box-a".into(),
        };
        let args = json!({"document": document}).as_object().cloned();
        let facts = CallFacts::nobody_named();
        let taken = program.run_call(
            &design,
            "import_graph",
            args,
            &connection,
            &facts,
            &Counts::default(),
        );
        let taken = taken.expect("the import ran");
        assert_ne!(taken.is_error, Some(true), "{:?}", taken.content);
    }
    design.take_apart().unwrap().close().unwrap();
}

/// Held by the way that is gone: they go one after the other. The hosted designs are made in this process, and a program
/// started meanwhile holds, until it runs, a copy of every file this process has open, the lock of a design's text index
/// among them; the design's own next step then finds the lock taken (15 designs of 3,000 with programs started beside
/// them, and none of 3,000 without, 2026-12-23).
static ONE_WAY_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Every captured design played one way, by twice as many workers as the machine has processors, at most sixteen: a
/// worker waits on its program half the time.
fn pass(way: Way) -> Found {
    let _alone = ONE_WAY_AT_A_TIME
        .lock()
        .unwrap_or_else(|held| held.into_inner());
    let started = Instant::now();
    let only = std::env::var("ONLY").unwrap_or_default();
    let designs: Vec<Captured> = all()
        .into_iter()
        .filter(|d| !NOT_MADE.iter().any(|(capture, _, _)| *capture == d.capture))
        .filter(|d| format!("{}/{}", d.capture, d.name).contains(&only))
        // Hosted, one program serves every design, for writing.
        .filter(|d| way != Way::Hosted || !d.read_only)
        .collect();
    let mut links = 0;
    let designs: Vec<Captured> = match way {
        Way::SaidToCoverAll => designs
            .into_iter()
            .map(said_to_cover_all)
            .filter(|(_, said, asked)| *said > 0 && *asked)
            .map(|(design, said, _)| {
                links += said;
                design
            })
            .collect(),
        _ => designs,
    };
    if way == Way::SaidToCoverAll {
        println!("{links} links said to cover all");
    }
    let folder = Folder::new(match way {
        Way::InputAndOutput => "o",
        Way::Hosted => "h",
        Way::SaidToCoverAll => "s",
    });
    let workers = std::thread::available_parallelism().map_or(4, |n| (2 * n.get()).clamp(4, 16));
    let in_turn = |work: &(dyn Fn(usize, &Captured, &mut AsHere) + Sync)| {
        let next = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    let mut here = AsHere::new();
                    here.hosted = way == Way::Hosted;
                    loop {
                        let n = next.fetch_add(1, Ordering::Relaxed);
                        let Some(design) = designs.get(n) else { return };
                        work(n, design, &mut here);
                    }
                });
            }
        });
    };
    let hosted = (way == Way::Hosted).then(|| {
        let program = Program::new(callpath::VERSION).expect("the call path");
        in_turn(&|n, design, _| {
            make(
                &program,
                &folder.0.join(n.to_string()),
                &id(n),
                design.export.as_ref(),
            )
        });
        println!("made in {:.1} s", started.elapsed().as_secs_f64());
        Hosted::start(&folder.0, Some(GATEWAY))
    });
    let whole = Mutex::new(Found::default());
    in_turn(&|n, design, here| {
        here.met.clear();
        here.calls_met.clear();
        let one = played(way, n, design, hosted.as_ref(), &folder.0, here);
        let mut whole = whole.lock().unwrap();
        whole.calls += one.calls;
        whole.differences.extend(one.differences);
        for (rule, times) in &here.met {
            *whole.met.entry(rule).or_default() += times;
        }
        whole.rows.extend(&here.calls_met);
        whole.schemas.extend(here.schemas_met().1);
        whole.names.extend(here.names_met().1);
    });
    let mut whole = whole.into_inner().unwrap();
    whole.designs = designs.len();
    println!(
        "TIME {way:?}: {} designs, {} calls, {} differ, {workers} workers, {:.1} s",
        designs.len(),
        whole.calls,
        whole.differences.len(),
        started.elapsed().as_secs_f64()
    );
    println!("met: {:?}", whole.met);
    whole
}

/// Every difference of the pass, none of which may be there.
fn none_differs(way: Way) -> Found {
    let mut found = pass(way);
    found.differences.sort();
    if let Ok(path) = std::env::var("SAID") {
        std::fs::write(
            PathBuf::from(path).join(format!("{way:?}.txt")),
            found.differences.join("\n\n"),
        )
        .unwrap();
    }
    assert!(
        found.differences.is_empty(),
        "{} of {} calls are answered otherwise than reflow2 0.105.0 answers them, and nothing names it:\n{}",
        found.differences.len(),
        found.calls,
        found
            .differences
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    found
}

fn held(way: Way, whole: &Whole) {
    let found = none_differs(way);
    if std::env::var("ONLY").is_ok_and(|only| !only.is_empty()) {
        return;
    }
    // A difference no call meets any more is taken out of the list, not left there.
    let not_met: Vec<&str> = whole.not_met.iter().map(|(rule, _)| *rule).collect();
    let rules = RULES.iter().map(|(rule, _)| *rule);
    let missed: Vec<&str> = rules.filter(|rule| !found.met.contains_key(rule)).collect();
    assert_eq!(missed, not_met, "the rules no call meets");
    let here = AsHere::new();
    let missed = here.calls().iter().enumerate().filter(|(n, row)| {
        let of_this_way = match way {
            Way::InputAndOutput => row["hosted"] != json!(true),
            Way::Hosted => row["hosted"] == json!(true),
            Way::SaidToCoverAll => unreachable!("its rules are not counted"),
        };
        of_this_way && !found.rows.contains(n)
    });
    let missed: Vec<&Value> = missed.map(|(_, row)| row).collect();
    assert!(
        missed.is_empty(),
        "rows of answered_otherwise.json no call meets: {missed:#?}"
    );
    let (edits, _) = here.schemas_met();
    let missed = (0..edits).filter(|edit| !found.schemas.contains(edit));
    let missed: Vec<&str> = missed.map(|edit| here.schemas_words(edit)).collect();
    let in_no_answer: Vec<&str> = IN_NO_ANSWER.iter().map(|(words, _)| *words).collect();
    assert_eq!(
        missed, in_no_answer,
        "the edits of the schema's descriptions no answer meets, of {edits}"
    );
    let (names, _) = here.names_met();
    let missed = names
        .iter()
        .enumerate()
        .filter(|(n, _)| !found.names.contains(n));
    let missed: BTreeSet<&str> = missed.map(|(_, (theirs, _))| theirs.as_str()).collect();
    let in_no_answer = NAMED_IN_NO_ANSWER.iter().chain(whole.not_named);
    let in_no_answer: BTreeSet<&str> = in_no_answer.map(|(words, _)| *words).collect();
    assert_eq!(
        missed,
        in_no_answer,
        "the sentences on the program's own name no answer meets, of {}",
        names.len()
    );
    let counted = (found.designs, found.calls, found.rows.len());
    assert_eq!(
        counted,
        (whole.designs, whole.calls, whole.rows),
        "the designs, the calls and the rows met"
    );
}

#[test]
fn every_captured_call_is_answered_as_reflow2_answers_it_over_input_and_output() {
    held(Way::InputAndOutput, &OVER_INPUT_AND_OUTPUT);
}

#[test]
fn every_captured_call_is_answered_as_reflow2_answers_it_hosted_behind_the_gateway() {
    held(Way::Hosted, &HOSTED);
}

/// Where every link says that it covers all of its requirement, flo2-core reports what reflow2 reports, in every field but
/// for the differences that stood before, and asks of nothing but a function marked `planned` whose part is built, which no
/// link says anything of.
#[test]
fn where_every_link_says_it_covers_all_every_report_is_as_reflow2_gave_it() {
    let found = none_differs(Way::SaidToCoverAll);
    if std::env::var("ONLY").is_ok_and(|only| !only.is_empty()) {
        return;
    }
    assert!(
        found.designs > 20 && found.calls > 60,
        "{} designs, {} calls",
        found.designs,
        found.calls
    );
    let rule = "a part is not read as the whole";
    assert_eq!(found.met.get(rule), None, "there is no part to read so");
    let asked = found.met.get("a planned function is asked about");
    assert_eq!(asked, Some(&1), "the one design with such a function");
}

#[test]
fn what_is_not_made_here_is_counted_and_said_with_why() {
    for (capture, calls, why) in NOT_MADE {
        let designs = all()
            .into_iter()
            .filter(|design| design.capture == *capture);
        assert_eq!(
            designs.map(|design| design.calls.len()).sum::<usize>(),
            *calls,
            "{capture}: {why}"
        );
    }
}
