//! A design that pins others by their export files, on a person's own machine, beside reflow2 0.105.0's answers to the
//! same calls (build 8 of 8, step 12; interface 8, sections 2, 3 and 5; detailed design 13, file `exports.rs`).
//!
//! `captured/pins_on_your_own_machine.json` holds made-up designs, the text of each export file reflow2 was given, and
//! 214 calls it answered over stdio on 2026-12-22, in order, with each change of the folder it was started in between
//! them:
//!
//! - aimed and searched: every way of naming a pinned design, by a mark and by `member`; every kind of read of one, and
//!   writes aimed at one; searches over all of them; a file that changed, went and came back;
//! - each state of a file: what a declaration, `upstream_status`, a search and an aimed read say of the export of this
//!   program and of a later reflow2, of one the schema faults, one edited by hand, and of what is no export at all; and
//!   which paths are taken;
//! - links: into a pinned design, looked for in its export as they are drawn, and as they stand;
//! - seventeen: more pins than are read.
//!
//! `captured/pins_to_a_folder.json` holds 282 calls more, made the same day, on designs that reflow2's own export saved
//! both ways, as one file and as a folder with one file for each record and each link:
//!
//! - the same 37 calls with each design pinned by its file and by its folder: aimed, searched, linked into, moved by a
//!   second export over the first, gone and back;
//! - a design that holds the baselines reflow2 took of the folders;
//! - each state of a folder: edited by hand, at places not its own, with an item twice, cut short, in conflict after a
//!   merge, with files that are no item, hidden or beside it, named by nothing or by what is no name, with links, and
//!   changed, added to and taken from between two calls.
//!
//! Each call is made here on the program itself, started in a folder of its own as a client starts it, so the path a pin
//! names is read as it is read in use: by the holder, against the folder the session was started in. What another
//! comparison holds (a skill's text, the published arguments) is in the capture as what stands round it. Every
//! difference is one interface 10, section 8, names, made on reflow2's side by [`as_answered_here`] and counted.
//!
//! Every wait has an end: a program that has not answered in [`LIMIT`] is ended, and the test fails.

#![cfg(feature = "rocksdb")]

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use serde_json::{Value, json};

#[path = "shared/on_a_hub.rs"]
#[allow(dead_code)]
mod on_a_hub;
use on_a_hub::{difference, without_added};

const CAPTURED: &str = include_str!("captured/pins_on_your_own_machine.json");
const CAPTURED_FOLDERS: &str = include_str!("captured/pins_to_a_folder.json");

/// How long a program may take over one answer, or over its end.
const LIMIT: Duration = Duration::from_secs(60);

/// A client's session with the program, started in `folder`.
struct Session {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
    next: u64,
}

impl Session {
    fn start(folder: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
            .current_dir(folder)
            .env("FLO2_CORE_HOLDER_IDLE", "1")
            .env("HOSTNAME", "box-a")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the program starts");
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().unwrap());
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    return;
                }
            }
        });
        let mut session = Self {
            child,
            input,
            lines,
            next: 1,
        };
        session.ask(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}}),
        );
        session.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        session
    }

    fn send(&mut self, message: &Value) {
        let input = self.input.as_mut().unwrap();
        writeln!(input, "{message}").unwrap();
        input.flush().unwrap();
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            // `Drop` ends the program when this fails.
            let line = self
                .lines
                .recv_timeout(LIMIT)
                .unwrap_or_else(|e| panic!("no answer to {method} in {LIMIT:?}: {e}"));
            let reply: Value = serde_json::from_str(&line).expect("one JSON message per line");
            if reply["id"] == json!(id) {
                return reply;
            }
        }
    }

    fn call(&mut self, tool: &str, args: &Value, meta: Option<&Value>) -> Value {
        let mut params = json!({"name": tool, "arguments": args});
        if let Some(meta) = meta {
            params["_meta"] = meta.clone();
        }
        let reply = self.ask("tools/call", params);
        match reply.get("error") {
            Some(e) => json!({"error": {"code": e["code"], "message": e["message"]}}),
            None => json!({ "result": reply["result"] }),
        }
    }

    /// Close the input, as a client does when it ends, and wait for the program to end.
    fn stop(mut self) {
        drop(self.input.take());
        let end = std::time::Instant::now() + LIMIT;
        while std::time::Instant::now() < end {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success(), "the program ended with {status}");
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("the program did not end in {LIMIT:?}");
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A folder of the test's own, taken away with it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "flo2-core-local-pins-{}-{}",
            std::process::id(),
            name.replace(' ', "-")
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn put(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// A program started here, holding `design` under its own id.
    fn holding(&self, design: &Value) -> Session {
        self.put("the-design.in.json", &design.to_string());
        let mut session = Session::start(&self.0);
        let taken = session.call("import_graph", &json!({"path": "the-design.in.json"}), None);
        assert_eq!(
            taken["result"]["structuredContent"]["adopted_identity"], design["graph_id"],
            "{taken}"
        );
        std::fs::remove_file(self.0.join("the-design.in.json")).unwrap();
        session
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// How many times each named difference was met (interface 10, section 8, but for the first, which is the program's own
/// version in reflow2's words).
#[derive(Debug, Default, PartialEq)]
struct Differences {
    /// A refusal of arguments names the running program's version.
    version: usize,
    /// A design pinned at a server is not looked at, where reflow2 asks the server: a declaration, and a finding.
    not_fetched: usize,
    /// A baseline not taken of a pinned file is said, where reflow2 says nothing.
    said: usize,
    /// A search over the pinned designs whose arguments do not fit is refused, where reflow2 answers with each design's
    /// refusal.
    refused_whole: usize,
    /// A type there is not is refused by `scan_nodes`, and not answered as an empty list.
    no_such_type: usize,
}

/// Where reflow2 was sent to ask a server, which answers nobody.
const SERVER: &str = "http://127.0.0.1:9/mcp";
const FETCHES_NOTHING: &str = "This program fetches no design from a server: watch it here by its export \
                               (`design_export`), or ask through a hub of the server that holds it.";

/// The start of the refusal of a type there is not, whose rest lists every type.
const NO_SUCH_TYPE: &str = "`Nothing` is not a node type in this schema";

/// What a baseline not taken says here: of a file, in the state the next `upstream_status` gives; of a server, that
/// nobody looked.
fn not_taken(at: &str, why: &str, state: &str, until: &str) -> Value {
    let why = why.replace("{at}", at);
    json!({"taken": false, "state": state, "note": format!(
        "No baseline was taken: {why}. The watch is recorded. upstream_status will report `{state}` until {until}, \
         then `never_seen` until you re-declare to take the baseline."
    )})
}

/// reflow2's answer with the differences interface 10, section 8, names, and no other. `ours` is read for one thing
/// alone: why a file could not be read, which the searches of the same file hold to reflow2's words.
fn as_answered_here(theirs: &Value, ours: &Value, met: &mut Differences) -> Value {
    let mut answer = json!({});
    for name in ["error", "result"] {
        if let Some(part) = theirs.get(name) {
            answer[name] = part.clone();
        }
    }
    let tool = theirs["tool"].as_str().unwrap();
    let args = &theirs["args"];
    if let Some(text) = answer.pointer_mut("/result/content/0/text") {
        let here = format!("this server ({})", env!("CARGO_PKG_VERSION"));
        let now = text
            .as_str()
            .unwrap()
            .replace("this server (0.105.0)", &here);
        met.version += usize::from(*text != json!(now));
        *text = json!(now);
    }
    if tool == "scan_nodes" && args["node_type"] == "Nothing" {
        met.no_such_type += 1;
        return json!({"error": {"code": -32602, "message": NO_SUCH_TYPE}});
    }
    if tool == "search_design" && args["tracked_designs"] == true && args.get("query").is_none() {
        // The refusal is the one reflow2 gives under each design's id.
        met.refused_whole += 1;
        let data = &answer["result"]["structuredContent"];
        let refused = data["failed"][HUB].as_str().unwrap();
        let here = format!("this server ({})", env!("CARGO_PKG_VERSION"));
        let refused = refused.replace("this server (0.105.0)", &here);
        let content = json!([{"type": "text", "text": refused}]);
        return json!({"result": {"content": content, "isError": true}});
    }
    let Some(data) = answer.pointer_mut("/result/structuredContent") else {
        return answer;
    };
    if tool == "external_dependency" {
        let at = |name: &str| data["properties"][name].as_str().map(String::from);
        if data["address_baseline"]["taken"] == false {
            met.not_fetched += 1;
            let why = format!(
                "nobody looked at the design watched at {{at}}. {}",
                FETCHES_NOTHING.trim_end_matches('.')
            );
            let said = not_taken(
                &at("design_address").unwrap(),
                &why,
                "not_observed",
                "the design is reached",
            );
            data["address_baseline"] = said;
        } else if let (Some(path), None) = (at("design_export"), at("design_export_hash")) {
            met.said += 1;
            let said = &ours["result"]["structuredContent"]["export_baseline"];
            let note = said["note"].as_str().unwrap_or_default();
            data["export_baseline"] = if note.contains("there is no file at") {
                not_taken(
                    &path,
                    "there is no file at {at}",
                    "missing",
                    "the file reads",
                )
            } else {
                let why = note
                    .strip_prefix("No baseline was taken: ")
                    .and_then(|note| note.split_once(". The watch is recorded."))
                    .map_or("", |(why, _)| why);
                assert!(why.contains(&path), "{note}");
                not_taken(&path, why, "unreadable", "the file reads")
            };
        }
    }
    for finding in data
        .get_mut("findings")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        if finding["kind"] == "unreachable" {
            met.not_fetched += 1;
            finding["kind"] = json!("not_observed");
            finding["detail"] = json!(format!(
                "Nobody looked at {SERVER} on this pass, so this says nothing about whether '{}' has moved. \
                 {FETCHES_NOTHING}",
                finding["name"].as_str().unwrap()
            ));
        }
        if finding["kind"] == "link_far_end_unreachable" {
            let detail = finding["detail"].as_str().unwrap();
            finding["detail"] = json!(detail.replace("(unreachable)", "(not_observed)"));
        }
    }
    for member in data
        .get_mut("members")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        if member["record_state"] == "unreachable" {
            member["record_state"] = json!("not_observed");
        }
    }
    answer
}

/// The tools whose replies other comparisons hold: of these, what is said round the answer of a pinned design is
/// compared, and that it answered.
const HELD_ELSEWHERE: [&str; 7] = [
    "describe_schema",
    "detect_gaps",
    "find_tools",
    "get_instructions",
    "get_skill",
    "graph_report",
    "loop_status",
];

/// The runs whose one pin is declared again and again: the scores of its design's own hits move with the records each
/// revise replaced in each program's index, so there the hits are compared without them (as in `reflow2_pins.rs`).
const REVISED: [&str; 2] = ["each state of a file", "each state of a folder"];

/// An answer as it is compared: without what neither program is held to, the stamp of an export, which says by what it
/// was written, the size of a skill's text, and what flo2-core says of an index built for the search; and with several
/// hits of one score in the order of their ids, for the order of equal scores is each index's own (interface 15,
/// section 5).
fn held_to(run: &str, tool: &str, mut answer: Value) -> Value {
    if let Some(words) = answer.pointer_mut("/error/message")
        && words.as_str().unwrap().starts_with(NO_SUCH_TYPE)
    {
        *words = json!(NO_SUCH_TYPE);
    }
    let Some(result) = answer.get_mut("result").and_then(Value::as_object_mut) else {
        return answer;
    };
    let Some(mut data) = result.get("structuredContent").cloned() else {
        return answer;
    };
    // The text beside the data: the sentence a search puts first, or none of the comparison's (`Reply`'s own checks).
    let said = result["content"][0].clone();
    let said = said["text"].as_str().or(said.as_str()).unwrap();
    let said = said.split("\n\n").next().unwrap();
    result.insert(
        "content".into(),
        json!(if said.starts_with("search_design over") {
            said
        } else {
            "<the data>"
        }),
    );
    if HELD_ELSEWHERE.contains(&tool) {
        data = json!({"view_note": data["view_note"]});
        result.remove("_meta");
    }
    let hints = data
        .pointer_mut("/cues/items")
        .and_then(Value::as_array_mut);
    for hint in hints.into_iter().flatten() {
        hint.as_object_mut().unwrap().remove("size_chars");
    }
    let all = data.as_object_mut().unwrap();
    all.remove("stamp");
    all.remove("index_rebuilt");
    if let Some(hits) = all.get_mut("hits").and_then(Value::as_array_mut) {
        if REVISED.contains(&run) {
            for hit in hits.iter_mut() {
                hit.as_object_mut().unwrap().remove("score");
            }
            hits.sort_by_key(|hit| hit["design"].to_string());
        }
        // One design's score of one record differs in its last bit between two indexes, in reflow2 too: the capture holds
        // both, of a design searched in its file and in its folder.
        for score in hits.iter_mut().filter_map(|hit| hit.get_mut("score")) {
            *score = json!((score.as_f64().unwrap() * 1e5).round());
        }
        let alike = |a: &Value, b: &Value| ["score", "design"].iter().all(|n| a.get(n) == b.get(n));
        for group in hits.chunk_by_mut(alike) {
            group.sort_by_key(|hit| hit["node_id"].to_string());
        }
    }
    result.insert("structuredContent".into(), without_added(tool, data));
    answer
}

/// A reply that is a document, which holds no data: its last part is the note of the design that answered.
fn only_its_note(mut answer: Value) -> Value {
    let parts = answer["result"]["content"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if parts.len() > 1 {
        answer = json!(parts.last());
    }
    answer
}

/// What was found of one capture's calls, made again here: how many, which differ, and the named differences met.
struct Compared {
    calls: usize,
    met: Differences,
}

/// Make every call of a capture again on the program, with each change of the folder it was started in between them,
/// and hold each answer to reflow2's.
fn compared(captured: &str) -> Compared {
    let file: Value = serde_json::from_str(captured).unwrap();
    let mut met = Differences::default();
    let (mut calls, mut differ) = (0, Vec::new());
    for run in file["runs"].as_array().unwrap() {
        let name = run["run"].as_str().unwrap();
        let folder = Folder::new(name);
        let mut hub = match run["hub"].as_str() {
            Some(hub) => file["hubs"][hub].clone(),
            None => file["hub"].clone(),
        };
        hub["stamp"] = file["stamp"].clone();
        let mut session = folder.holding(&hub);
        for step in run["steps"].as_array().unwrap() {
            let at = |key: &str| step[key].as_str().map(|path| folder.0.join(path));
            if let Some(path) = at("put") {
                let state = step["holds"].as_str().unwrap();
                std::fs::write(path, file["files"][state].as_str().unwrap()).unwrap();
            } else if let Some(path) = at("lay") {
                let state = step["holds"].as_str().unwrap();
                for (place, holds) in file["folders"][state].as_object().unwrap() {
                    write_at(&path.join(place), holds.as_str().unwrap());
                }
            } else if let Some(path) = at("write") {
                write_at(&path, step["text"].as_str().unwrap());
            } else if let Some(path) = at("gone") {
                std::fs::remove_file(path).unwrap();
            } else if let Some(path) = at("all_gone") {
                std::fs::remove_dir_all(path).unwrap();
            } else if let Some(path) = at("folder") {
                std::fs::create_dir(path).unwrap();
            } else if let Some(path) = at("link") {
                #[cfg(unix)]
                std::os::unix::fs::symlink(step["to"].as_str().unwrap(), path).unwrap();
            } else {
                let tool = step["tool"].as_str().unwrap();
                let ours = session.call(tool, &step["args"], step.get("meta"));
                let theirs = as_answered_here(step, &ours, &mut met);
                calls += 1;
                let [ours, theirs] = [ours, theirs].map(|a| only_its_note(held_to(name, tool, a)));
                if let Some(d) = difference(&ours, &theirs, "") {
                    differ.push(format!("{name}: {}: {d}", step["label"]));
                }
            }
        }
        session.stop();
    }
    assert!(
        differ.is_empty(),
        "{} of {calls} differ:\n{}",
        differ.len(),
        differ.join("\n")
    );
    Compared { calls, met }
}

/// Write a file in the folders of its path, which are made.
fn write_at(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn every_call_on_a_design_that_pins_others_is_answered_as_reflow2_answers_it() {
    let Compared { calls, met } = compared(CAPTURED);
    assert_eq!(calls, 214);
    let named = Differences {
        version: 2,
        not_fetched: 6,
        said: 28,
        refused_whole: 1,
        no_such_type: 1,
    };
    assert_eq!(met, named);
}

/// The same designs saved both ways by reflow2 answer the same calls alike, and a folder in each state it may be in is
/// read, or is not, as reflow2 does: nothing differs but that a baseline not taken is said.
#[cfg(unix)]
#[test]
fn a_design_pinned_by_a_folder_of_one_file_for_each_record_is_answered_as_reflow2_answers_it() {
    let Compared { calls, met } = compared(CAPTURED_FOLDERS);
    assert_eq!(calls, 282);
    let named = Differences {
        said: 31,
        ..Differences::default()
    };
    assert_eq!(met, named);
}

const HUB: &str = "aaaaaaaaaaaaaaaa";
const VALVE: &str = "bbbbbbbbbbbbbbbb";

/// The capture's design, and the text of one of its files.
fn hub_and(state: &str) -> (Value, String) {
    let file: Value = serde_json::from_str(CAPTURED).unwrap();
    let mut hub = file["hub"].clone();
    hub["stamp"] = file["stamp"].clone();
    (hub, file["files"][state].as_str().unwrap().to_string())
}

fn pin(id: &str, design: &str, path: &str) -> Value {
    json!({"id": id, "name": id, "source": "https://example.com/x", "version": "v1", "graph_id": design,
        "design_export": path, "relation": ["part_of"]})
}

fn data(answer: &Value) -> &Value {
    let data = &answer["result"]["structuredContent"];
    assert!(data.is_object(), "{answer}");
    data
}

/// What this program does not read, and reflow2 would read or wait on: a pipe nobody writes to, at the path or in a
/// folder that holds a design, and an export over the size that is read, a file or a folder's files together. Each is `unreadable`, with why, in all
/// that read a pin, and the call goes on; the file is found again once it is one that reads, whatever schema version
/// it was written under.
#[cfg(unix)]
#[test]
fn a_file_reflow2_would_read_or_wait_on_is_named_with_why_and_the_call_goes_on() {
    let (hub, valve) = hub_and("valve");
    let folder = Folder::new("not read");
    let mut session = folder.holding(&hub);
    for at in ["waits/nodes/b.json", "heavy/nodes/a.json"] {
        write_at(&folder.0.join(at), "{}");
    }
    for at in ["pipe", "waits/nodes/a.json"] {
        let made = Command::new("mkfifo").arg(folder.0.join(at)).status();
        assert!(made.unwrap().success());
    }
    // A file of that length and nothing in it takes no room on the disk.
    for (at, bytes) in [
        ("large.json", 128 * 1024 * 1024 + 1),
        ("heavy/nodes/b.json", 128 * 1024 * 1024),
    ] {
        let large = std::fs::File::create(folder.0.join(at)).unwrap();
        large.set_len(bytes).unwrap();
    }
    for (path, why) in [
        ("waits", "it holds nodes/a.json, which is not a file"),
        (
            "heavy",
            "it is 134217730 bytes, and at most 134217728 are read",
        ),
        ("pipe", "it is not a file"),
        (
            "large.json",
            "it is 134217729 bytes, and at most 134217728 are read",
        ),
    ] {
        let declared = session.call("external_dependency", &pin("dep:v", VALVE, path), None);
        let baseline = &data(&declared)["export_baseline"];
        assert_eq!(baseline["taken"], false, "{declared}");
        assert_eq!(baseline["state"], "unreadable", "{declared}");
        assert!(
            baseline["note"].as_str().unwrap().contains(why),
            "{baseline}"
        );
        let status = session.call("upstream_status", &json!({}), None);
        let finding = &data(&status)["findings"][0];
        assert_eq!(finding["kind"], "unreadable", "{status}");
        assert!(
            finding["detail"].as_str().unwrap().contains(why),
            "{finding}"
        );
        let args = json!({"query": "pump", "tracked_designs": true});
        let found = session.call("search_design", &args, None);
        let found = data(&found);
        assert_ne!(
            found["hits"],
            json!([]),
            "this design's own are still found"
        );
        assert_eq!(found["not_searched"][0]["state"], "unreadable", "{found}");
        assert!(
            found["not_searched"][0]["why"]
                .as_str()
                .unwrap()
                .contains(why)
        );
        let read = session.call("get_node", &json!({"id": "req:b1", "member": VALVE}), None);
        let refused = read["error"]["message"].as_str().unwrap();
        assert!(
            refused.contains("(unreadable)") && refused.contains(why),
            "{refused}"
        );
    }
    // Its stamp names a schema version nobody has: an export's is compared with nothing (interface 11, section 4, rule
    // 10), whichever version this program writes a design of its own under.
    let mut valve: Value = serde_json::from_str(&valve).unwrap();
    valve["stamp"]["schema_version"] = json!(999);
    folder.put("valve.json", &valve.to_string());
    let declared = session.call(
        "external_dependency",
        &pin("dep:v", VALVE, "valve.json"),
        None,
    );
    assert!(
        data(&declared).get("export_baseline").is_none(),
        "{declared}"
    );
    let read = session.call("get_node", &json!({"id": "req:b1", "member": VALVE}), None);
    assert_eq!(data(&read)["node"]["graph_id"], VALVE);
    // The index of a design just read is new each time, which is no news to who asks.
    let args = json!({"query": "pump", "tracked_designs": true});
    let found = session.call("search_design", &args, None);
    assert_eq!(data(&found)["read_from"], json!({VALVE: "valve.json"}));
    assert!(data(&found).get("index_rebuilt").is_none(), "{found}");
    session.stop();
}

/// Every file in `folder` and the folders in it but the design's own store, with what each holds.
fn listed(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_file() {
                found.push((path.clone(), std::fs::read(&path).unwrap()));
            } else if !path.ends_with(".flo2") {
                folders.push(path);
            }
        }
    }
    found.sort();
    found
}

/// A pinned design is another's record: whatever is asked of it, read, searched or refused, its files and the folder
/// they are in are as they were. And two sessions on one design read it alike.
#[test]
fn nothing_is_written_to_a_pinned_design_or_beside_it() {
    let (hub, valve) = hub_and("valve");
    let folder = Folder::new("not written");
    let mut session = folder.holding(&hub);
    folder.put("valve.json", &valve);
    let file: Value = serde_json::from_str(CAPTURED_FOLDERS).unwrap();
    for (place, holds) in file["folders"]["valve"].as_object().unwrap() {
        write_at(&folder.0.join("valve").join(place), holds.as_str().unwrap());
    }
    let mut other = Session::start(&folder.0);
    let before = listed(&folder.0);
    assert!(before.len() > 20, "the folder's files are among them");
    for path in ["valve.json", "valve"] {
        session.call("external_dependency", &pin("dep:v", VALVE, path), None);
        for session in [&mut session, &mut other] {
            for (tool, args) in [
                (
                    "search_design",
                    json!({"query": "pump", "tracked_designs": true}),
                ),
                ("get_node", json!({"id": format!("{VALVE}:req:b1")})),
                ("loop_status", json!({"member": VALVE})),
                ("upstream_status", json!({})),
                ("export_graph", json!({"member": VALVE})),
            ] {
                let answer = session.call(tool, &args, None);
                assert_ne!(answer["result"]["isError"], true, "{answer}");
                let read_only = &data(&answer)["session"]["read_only"];
                assert_eq!(*read_only == true, tool == "loop_status", "{answer}");
            }
            for (tool, args) in [
                (
                    "add_requirement",
                    json!({"id": "req:x", "name": "x", "statement": "x.", "member": VALVE}),
                ),
                ("import_graph", json!({"path": path, "member": VALVE})),
                ("export_graph", json!({"path": "out.json", "member": VALVE})),
                (
                    "export_graph",
                    json!({"path": path, "overwrite": true, "member": VALVE}),
                ),
            ] {
                let refused = session.call(tool, &args, None);
                let words = refused["error"]["message"].as_str().unwrap();
                assert!(words.contains("reads and never writes"), "{refused}");
            }
        }
        assert_eq!(listed(&folder.0), before);
    }
    // What the design holds is its own still: the pin, and nothing of the design it names.
    let own = session.call("export_graph", &json!({}), None);
    assert_eq!(data(&own)["graph_id"], HUB);
    assert!(!data(&own).to_string().contains("req:b1"));
    other.stop();
    session.stop();
}
