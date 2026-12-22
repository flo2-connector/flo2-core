//! Calls on a hub's address, beside reflow2 0.105.0's answers to the same calls (build 8 of 8, step 3; interface 8,
//! sections 3, 4 and 9; detailed design 9, section 3; detailed design 12, "A call across a hub's members").
//!
//! `captured/calls_on_a_hub.json` holds five made-up designs, each as reflow2 exported it, and the calls reflow2
//! answered on 2026-12-22, served over HTTP behind a stand-in for the trusted gateway, or in another way, in order:
//!
//! - hub: a hub with two members, and on some calls one the caller may not read, one listed and not served, and one
//!   that is empty: every way of aiming a call, reads that run on every design, searches put in one list, replies held
//!   to a size, writes, an import, and refusals; then calls sent with no list of members;
//! - counted: what the connection's counts say after a refused aim, a call to every design and one to a member;
//! - no time: the same hub with no time allowed for its members;
//! - no gateway: a server with no gateway named, sent a list of members all the same;
//! - own machine: one design over stdio, sent the same.
//!
//! Each call is made here through the call path as the program makes it, on the same designs in memory, with a finder
//! that stands in for `host`'s; `host`'s own, and the door, are held by its own tests and by `over_http.rs`. A reply
//! whose content another comparison holds (a skill's text, a report) is compared here as what the hub puts round it.
//! Every difference is one interface 10, section 8, names, made on reflow2's side by [`as_answered_here`] and counted.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use callpath::session::{Allows, CallFacts, Connection, Counts, Established, Named, WayOfRunning};
use callpath::{OpenDesign, Program, Stage, Trace};
use hub::finder::{Finder, Held, Members, NotFound};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

const CAPTURED: &str = include_str!("captured/calls_on_a_hub.json");

/// The hub, its members, the one the caller may not read, the one that is not served, and the empty one.
const HUB: &str = "aaaaaaaaaaaaaaaa";
const VALVE: &str = "bbbbbbbbbbbbbbbb";
const TANK: &str = "cccccccccccccccc";
const PRIVATE: &str = "dddddddddddddddd";
const NOT_SERVED: &str = "eeeeeeeeeeeeeeee";
const BLANK: &str = "ffffffffffffffff";

fn connection(way: WayOfRunning) -> Connection {
    let own = way == WayOfRunning::OwnMachine;
    Connection {
        way,
        allows: Allows {
            open_files: own,
            reach_out: own,
            read_only: false,
        },
        protocol_version: None,
        client: None,
        program_version: callpath::VERSION,
        program_stale: Some(false),
        through_shell: false,
        working_folder: None,
        serves_many: !own,
        machine: "box-a".into(),
    }
}

fn args(v: &Value) -> Option<Map<String, Value>> {
    v.as_object().cloned()
}

/// The designs of the capture, open in memory by the id each is served by, and what is asked of them.
#[derive(Debug, Default)]
struct Folder {
    designs: BTreeMap<String, Arc<OpenDesign>>,
    /// The members held now, and the most held at once.
    held: AtomicUsize,
    most_held: AtomicUsize,
    /// Each find made, and until when it might wait.
    asked: Mutex<Vec<(String, Option<Instant>)>>,
    /// Each design a call was said to have run on, before it was let go.
    followed: Mutex<Vec<String>>,
}

impl Folder {
    fn of(program: &Program, exports: &Value, stamp: &Value) -> Arc<Self> {
        let designs = exports
            .as_object()
            .unwrap()
            .values()
            .map(|export| {
                let mut document = export.clone();
                document["stamp"] = stamp.clone();
                let design = in_memory(program, &document);
                (design.id(), Arc::new(design))
            })
            .collect();
        Arc::new(Self {
            designs,
            ..Self::default()
        })
    }
}

/// A design in memory holding `document`, under the id it names.
fn in_memory(program: &Program, document: &Value) -> OpenDesign {
    let store = Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).unwrap();
    let new = Some(("6666666666666666".into(), "a hub".into()));
    let design = callpath::put_together(&Place::Memory, store, new).unwrap();
    let imported = program.run_call(
        &design,
        "import_graph",
        args(&json!({ "document": document })),
        &connection(WayOfRunning::OwnMachine),
        &CallFacts::nobody_named(),
        &Counts::default(),
    );
    assert_ne!(
        imported.as_ref().unwrap().is_error,
        Some(true),
        "{imported:?}"
    );
    assert_eq!(design.id(), document["graph_id"], "it took the file's id");
    design.search().wait_confirmed().unwrap();
    design
}

/// A stand-in for `host`'s finder on one call, which gives what the call's lists say, in the same words.
#[derive(Debug)]
struct Lists {
    folder: Arc<Folder>,
    here: String,
    view: Option<Vec<String>>,
    readable: Option<Vec<String>>,
}

impl Lists {
    fn not_readable(&self, id: &str) -> Option<String> {
        match &self.readable {
            None => Some(format!(
                "REFUSED: design {id} was not read — this call carried no _meta[\"reflow2/readable_graph_ids\"], the \
                 set of designs the host says the caller may read. The host names that set on every call, reads \
                 included."
            )),
            Some(ids) if !ids.iter().any(|i| i == id) => Some(format!(
                "REFUSED: design {id} is not in the set of designs the host handed over on this call \
                 (_meta[\"reflow2/readable_graph_ids\"]), so it was not read. Whether a design by that id is here, \
                 and what it holds, is not said."
            )),
            Some(_) => None,
        }
    }
}

impl Finder<OpenDesign> for Lists {
    fn members(&self) -> Option<Members> {
        let mut members = Members {
            hub: self.here.clone(),
            ..Members::default()
        };
        for id in self.view.as_ref()? {
            if *id == self.here || members.named.contains(id) {
                continue;
            }
            members.named.push(id.clone());
            if self.not_readable(id).is_none() {
                members.readable.push(id.clone());
            } else {
                members.not_readable.push(id.clone());
            }
        }
        Some(members)
    }

    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<OpenDesign>>, NotFound> {
        if let Some(why) = self.not_readable(id) {
            return Err(NotFound::NotHere(why));
        }
        self.folder.asked.lock().unwrap().push((id.into(), by));
        let Some(design) = self.folder.designs.get(id) else {
            return Err(NotFound::NotHere(format!(
                "design {id} is in the set the host handed over, but no design by that id is served here."
            )));
        };
        let now = self.folder.held.fetch_add(1, Ordering::SeqCst) + 1;
        self.folder.most_held.fetch_max(now, Ordering::SeqCst);
        Ok(Box::new(Found {
            id: id.into(),
            design: Arc::clone(design),
            folder: Arc::clone(&self.folder),
        }))
    }

    fn is_here(&self, id: &str) -> bool {
        id == self.here
    }
}

#[derive(Debug)]
struct Found {
    id: String,
    design: Arc<OpenDesign>,
    folder: Arc<Folder>,
}

impl Held<OpenDesign> for Found {
    fn design(&self) -> &OpenDesign {
        &self.design
    }

    fn follow_the_record(&self) -> Result<(), String> {
        self.folder.followed.lock().unwrap().push(self.id.clone());
        Ok(())
    }
}

impl Drop for Found {
    fn drop(&mut self) {
        self.folder.held.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The facts of a call that carried `meta`, as `host` fills them in for this way of running.
fn facts(folder: &Arc<Folder>, way: &str, meta: &Value) -> CallFacts {
    let ids = |key: &str| -> Option<Vec<String>> {
        let ids = meta.get(key)?.as_array().unwrap();
        Some(ids.iter().map(|i| i.as_str().unwrap().into()).collect())
    };
    let who = meta["reflow2/writes_for"]
        .as_str()
        .filter(|w| !w.is_empty())
        .map(String::from);
    let behind = way == "gateway";
    let established = match (way, &who) {
        ("gateway", Some(_)) => Established::Gateway("flo2.io".into()),
        ("own", Some(_)) => Established::CallerSaid,
        ("own", None) => Established::Nobody("no writer was named on this call"),
        _ => Established::NotEstablished("nobody was named".into()),
    };
    let view = ids("reflow2/view_graph_ids");
    let why = if way == "own" {
        "it holds one design, not a registry of many, so it has no members to reach"
    } else {
        "it declares no trusted gateway and no bearer gate, so nothing trusted handed it the view (the same admission \
         as a cross-design read)"
    };
    CallFacts {
        writes_for: Named {
            id: who,
            established,
        },
        design_owners: ids("reflow2/design_owners").unwrap_or_default(),
        hub_not_served: (!behind && view.is_some()).then_some(why),
        ..CallFacts::nobody_named()
    }
    .with_seat(meta["reflow2/seat"].as_str())
    .with_finder(Arc::new(Lists {
        folder: Arc::clone(folder),
        here: HUB.into(),
        view: view.filter(|_| behind),
        readable: ids("reflow2/readable_graph_ids").filter(|_| behind),
    }))
}

/// One call, answered through the call path on the hub, and what the call path did.
fn called(
    program: &Program,
    folder: &Folder,
    tool: &str,
    a: &Value,
    connection: &Connection,
    facts: &CallFacts,
    counts: &Counts,
) -> (Result<CallToolResult, ErrorData>, Trace) {
    let mut trace = Trace::default();
    let answer = match program.prepare_traced(tool, args(a), connection, facts, counts, &mut trace)
    {
        Stage::Ready(ready) => program.run_traced(&folder.designs[HUB], ready, facts, &mut trace),
        Stage::Answered(answer) => answer,
    };
    for design in folder.designs.values() {
        design.search().wait_confirmed().unwrap();
    }
    assert_eq!(
        folder.held.load(Ordering::SeqCst),
        0,
        "every member is let go"
    );
    (answer, trace)
}

/// Where two values first differ.
fn difference(ours: &Value, theirs: &Value, at: &str) -> Option<String> {
    match (ours, theirs) {
        (Value::Object(a), Value::Object(b)) => {
            let names: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            names.into_iter().find_map(|k| match (a.get(k), b.get(k)) {
                (Some(x), Some(y)) => difference(x, y, &format!("{at}.{k}")),
                (x, y) => Some(format!("{at}.{k}: ours {x:?}, theirs {y:?}")),
            })
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => a
            .iter()
            .zip(b)
            .enumerate()
            .find_map(|(i, (x, y))| difference(x, y, &format!("{at}[{i}]"))),
        _ => (ours != theirs).then(|| format!("{at}:\n  ours   {ours}\n  theirs {theirs}")),
    }
}

/// The one place the reply fields flo2-core adds are kept (interface 10, section 11).
static ADDED: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("../../tools/tests/shared/added.json")).unwrap()
});

/// A reply of `tool`'s with the fields flo2-core adds taken off, as `shared/added.rs` beside the list takes them off:
/// those of every write and those of the tool, at the top; and the members beside a writer, anywhere but among a
/// record's or a link's own properties.
fn without_added(tool: &str, mut reply: Value) -> Value {
    fn take_off(value: &mut Value, members: &[&str]) {
        match value {
            Value::Object(map) => {
                map.retain(|key, _| !members.contains(&key.as_str()));
                for (_, inner) in map.iter_mut().filter(|(key, _)| *key != "properties") {
                    take_off(inner, members);
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|v| take_off(v, members)),
            _ => {}
        }
    }
    let rows = |list: &str| ADDED[list].as_array().unwrap().clone();
    let top = reply.as_object_mut().unwrap();
    for row in rows("on_every_write") {
        top.remove(row["field"].as_str().unwrap());
    }
    for row in rows("fields").iter().filter(|row| row["tool"] == tool) {
        top.remove(row["field"].as_str().unwrap());
    }
    let rows = rows("beside_a_writer");
    let members: Vec<&str> = rows
        .iter()
        .filter(|row| row["tools"].as_array().unwrap().contains(&json!(tool)))
        .map(|row| row["member"].as_str().unwrap())
        .collect();
    take_off(&mut reply, &members);
    reply
}

/// How many times each named difference was met (interface 10, section 8, but for the first two, which are the program's
/// own name and version in reflow2's words).
#[derive(Debug, Default, PartialEq)]
struct Differences {
    /// A refusal of arguments names the running program's version.
    version: usize,
    /// "reflow2 stores none" of the hidden characters: this server does not.
    own_name: usize,
    /// The refusal of a writer a design does not hold names a tool flo2-core does not keep, and a setting it has not.
    no_such_writer: usize,
    /// A type there is not is refused by `scan_nodes`, and not answered as an empty list.
    no_such_type: usize,
    /// The size of a skill's text, which is this program's.
    skill_size: usize,
    /// The connection counts each call to it once, on whichever design it ran.
    counted: usize,
    /// The clock is the program's own, or the call's, and no setting of the server's.
    set_by: usize,
}

/// Our answer in the shape the capture keeps: with what flo2-core adds taken off, the text beside the data as a mark,
/// and, of a reply kept as what the hub puts round it, that alone.
fn as_kept(tool: &str, answer: &Result<CallToolResult, ErrorData>, only_round: bool) -> Value {
    let reply = match answer {
        Err(e) => return json!({"error": {"code": e.code.0, "message": e.message}}),
        Ok(reply) => reply,
    };
    let mut result = serde_json::to_value(reply).unwrap();
    // The protocol's own mark on a reply, which rmcp leaves out for the version these calls were made in.
    result.as_object_mut().unwrap().remove("resultType");
    if reply.is_error == Some(true) {
        return json!({ "result": result });
    }
    let round = |data: &Value| match data.get("session") {
        Some(session) => json!({ "session": session }),
        None if data.as_object().unwrap().keys().eq(["text"]) => json!("<text>"),
        None => json!("<reply>"),
    };
    let texts: Vec<String> = result["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| block["text"].as_str().unwrap().to_string())
        .collect();
    if let Some(data) = result.get("structuredContent").cloned() {
        let mut data = data;
        if let Some(parts) = data.get_mut("by_design").and_then(Value::as_object_mut) {
            for part in parts.values_mut() {
                *part = match (only_round, part.take()) {
                    (true, part) => round(&part),
                    (false, part) if part.get("error").is_some() => part,
                    (false, part) => without_added(tool, part),
                };
            }
        } else if only_round {
            let mut kept = json!({"view_note": data["view_note"]});
            if let Some(session) = data.get("session") {
                kept["session"] = session.clone();
            }
            data = kept;
        } else {
            data = without_added(tool, data);
        }
        result["structuredContent"] = data;
        let sentence = texts[0].split("\n\n").next().unwrap();
        result["content"] = if sentence.starts_with("This reply is a VIEW") {
            json!([sentence])
        } else {
            json!(["<the data>"])
        };
    } else {
        let mut kept = vec!["<text>".to_string()];
        kept.extend(texts.into_iter().skip(1));
        result["content"] = json!(kept);
    }
    if only_round {
        result.as_object_mut().unwrap().remove("_meta");
    }
    json!({ "result": result })
}

/// The refusal of a type there is not, in `get_node`'s words, which `scan_nodes` gives here.
const NO_SUCH_TYPE: &str = "`Nothing` is not a node type in this schema, so an empty list here would mean \"no such \
     TYPE\" rather than \"none of that type\" — and those are different facts.";

/// `v` with what `change` makes of each text in it, counting those it changed.
fn each_text(v: &mut Value, met: &mut usize, change: &dyn Fn(&str) -> String) {
    match v {
        Value::String(text) => {
            let now = change(text);
            *met += usize::from(now != *text);
            *text = now;
        }
        Value::Array(items) => items.iter_mut().for_each(|v| each_text(v, met, change)),
        Value::Object(map) => map.values_mut().for_each(|v| each_text(v, met, change)),
        _ => {}
    }
}

/// The size a hint gives of a skill's text, masked wherever one does, and how many did.
fn skill_sizes_masked(answer: &mut Value) -> usize {
    let hints = answer
        .pointer_mut("/result/structuredContent/cues/items")
        .and_then(Value::as_array_mut);
    let sized = hints
        .into_iter()
        .flatten()
        .filter_map(|hint| hint.get_mut("size_chars"));
    sized.map(|size| *size = json!("<the text's size>")).count()
}

/// The designs' sessions in a reply of `loop_status`: the one at its top, or each design's.
fn sessions(result: &mut Value) -> Vec<(bool, &mut Value)> {
    let data = &mut result["structuredContent"];
    let alone = data["view_note"]
        .as_str()
        .is_some_and(|note| note.starts_with("This call ran on design"));
    if data.get("session").is_some() {
        return vec![(alone, &mut data["session"])];
    }
    data["by_design"]
        .as_object_mut()
        .unwrap()
        .iter_mut()
        .map(|(id, part)| (id != HUB, &mut part["session"]))
        .collect()
}

/// reflow2's answer with the differences interface 10, section 8, names, and no other.
fn as_answered_here(theirs: &Value, reads: u64, met: &mut Differences) -> Value {
    let tool = theirs["tool"].as_str().unwrap();
    let mut answer = json!({});
    for name in ["error", "result"] {
        if let Some(part) = theirs.get(name) {
            answer[name] = part.clone();
        }
    }
    let version = format!("this server ({})", callpath::VERSION);
    each_text(&mut answer, &mut met.version, &|t| {
        t.replace("this server (0.105.0)", &version)
    });
    each_text(&mut answer, &mut met.own_name, &|t| {
        t.replace(
            "so reflow2 stores none of them",
            "so this server stores none of them",
        )
    });
    each_text(&mut answer, &mut met.no_such_writer, &|t| {
        let Some((who, _)) = t
            .strip_prefix("This call writes for '")
            .and_then(|t| t.split_once('\''))
        else {
            return t.to_string();
        };
        t.replace(
            &format!("CALL `add_contributor` FIRST with id '{who}'"),
            &format!("RECORD the Contributor '{who}' FIRST"),
        )
        .replace(
            "Named by this session's `writes_for`, or by the request's",
            "Named by the request's",
        )
    });
    if tool == "scan_nodes" && theirs["args"]["node_type"] == "Nothing" {
        met.no_such_type += 1;
        let refused = json!({ "error": NO_SUCH_TYPE });
        match answer.pointer_mut("/result/structuredContent/by_design") {
            Some(parts) => parts
                .as_object_mut()
                .unwrap()
                .values_mut()
                .for_each(|part| *part = refused.clone()),
            None => answer = json!({"error": {"code": -32602, "message": NO_SUCH_TYPE}}),
        }
    }
    met.skill_size += skill_sizes_masked(&mut answer);
    if tool == "loop_status" {
        for (on_a_member, session) in sessions(&mut answer["result"]) {
            // reflow2 runs a member's call in a session of its own, which has seen no call before it; here the
            // connection's own counts are read, which count a call to a member too.
            assert!(!on_a_member || session["counted"] == json!(false));
            met.counted += usize::from(session["reads"] != json!(reads));
            session["reads"] = json!(reads);
            session["counted"] = json!(true);
            session.as_object_mut().unwrap().remove("note");
        }
    }
    if let Some(set_by) = answer.pointer_mut("/result/structuredContent/time_budget/set_by")
        && *set_by == json!("server")
    {
        *set_by = json!("default");
        met.set_by += 1;
    }
    answer
}

/// Both answers with what neither is held to taken off: the seat of a session, made of a process's number; how long a
/// call took; the stamp of an export, which says when and by what it was written; the rest of the refusal of a type
/// there is not, which lists every type; and which of several hits with one score comes first, or was left when the
/// list was cut, for the order of equal scores is each index's own (interface 15, section 5).
fn held_to(answer: &mut Value) {
    fn cut(v: &mut Value) {
        match v {
            Value::String(text) if text.starts_with(NO_SUCH_TYPE) => *text = NO_SUCH_TYPE.into(),
            Value::Array(items) => items.iter_mut().for_each(cut),
            Value::Object(map) => map.values_mut().for_each(cut),
            _ => {}
        }
    }
    cut(answer);
    skill_sizes_masked(answer);
    if let Some(took) = answer.pointer_mut("/result/structuredContent/time_budget/elapsed_ms") {
        *took = json!(0);
    }
    let Some(data) = answer.pointer_mut("/result/structuredContent") else {
        return;
    };
    let all = data.as_object_mut().unwrap();
    all.remove("stamp");
    // What flo2-core says of an index built for the search, which reflow2 has no word for (interface 10, section 8).
    all.remove("index_rebuilt");
    let a_session = data.pointer(&format!("/by_design/{HUB}/session"));
    if data.get("session").or(a_session).is_some() {
        for (_, session) in sessions(&mut answer["result"]) {
            session.as_object_mut().unwrap().remove("seat");
        }
        return;
    }
    let data = &*data;
    let was_cut = data["hits_withheld"].as_u64().is_some_and(|n| n > 0)
        || data["budget"].is_object()
        || data["hits"].as_array().map(Vec::len) == data["limit"].as_u64().map(|n| n as usize);
    let hits = answer.pointer_mut("/result/structuredContent/hits");
    if let Some(hits) = hits.and_then(Value::as_array_mut) {
        let last = hits.last().map(|hit| hit["score"].clone());
        if was_cut {
            for hit in hits
                .iter_mut()
                .filter(|hit| Some(&hit["score"]) == last.as_ref())
            {
                hit["node_id"] = json!("<one of several>");
                hit["name"] = json!("<one of several>");
            }
        }
        // The designs keep their order among equal scores; within one, the ids' own.
        let equal = |a: &Value, b: &Value| ["score", "design"].iter().all(|n| a.get(n) == b.get(n));
        for group in hits.chunk_by_mut(equal) {
            group.sort_by_key(|hit| hit["name"].to_string());
        }
    }
}

/// What a design holds, as its export says it; of a claim, which carries the time it was made, the names alone.
fn holds(program: &Program, design: &OpenDesign) -> Value {
    let export = program.run_call(
        design,
        "export_graph",
        None,
        &connection(WayOfRunning::OwnMachine),
        &CallFacts::nobody_named(),
        &Counts::default(),
    );
    let export = export.unwrap().structured_content.unwrap();
    let mut held = json!({
        "nodes": export["nodes"], "edges": export["edges"], "graph_id": export["graph_id"],
    });
    for link in held["edges"].as_array_mut().unwrap() {
        if link["edge_type"] == "CLAIMS" {
            let names: Vec<String> = link["properties"]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect();
            link["properties"] = json!(names);
        }
    }
    held
}

#[test]
fn every_call_on_a_hub_is_answered_as_reflow2_answers_it() {
    let file: Value = serde_json::from_str(CAPTURED).unwrap();
    let mut met = Differences::default();
    let mut found = Vec::new();
    let mut compared = 0;
    let mut folder = Arc::new(Folder::default());
    for run in file["runs"].as_array().unwrap() {
        let (name, way) = (run["run"].as_str().unwrap(), run["way"].as_str().unwrap());
        let mut program = Program::new(callpath::VERSION).unwrap();
        if name == "no time" {
            program = program.allowing_every_design(Duration::ZERO);
        }
        // reflow2 made the second session's calls on the designs as the first left them, and each other run's on the
        // designs as they were made.
        if name != "counted" {
            folder = Folder::of(&program, &file["designs"], &file["stamp"]);
        }
        let connection = connection(match way {
            "own" => WayOfRunning::OwnMachine,
            "gateway" => WayOfRunning::Hosted {
                gateway: Some("flo2.io".into()),
            },
            _ => WayOfRunning::Hosted { gateway: None },
        });
        let counts = Counts::default();
        let session = CallFacts::nobody_named().increments;
        for c in run["calls"].as_array().unwrap() {
            if c["list"] == json!(true) {
                continue;
            }
            let (tool, label) = (c["tool"].as_str().unwrap(), c["label"].as_str().unwrap());
            let facts = facts(&folder, way, &c["meta"]).with_increments(session.clone());
            let (reads, _) = counts.read();
            let (ours, _) = called(
                &program,
                &folder,
                tool,
                &c["args"],
                &connection,
                &facts,
                &counts,
            );
            let mut ours = as_kept(tool, &ours, c["only_what_is_round_it"] == json!(true));
            let mut theirs = as_answered_here(c, reads, &mut met);
            held_to(&mut ours);
            held_to(&mut theirs);
            found.extend(difference(&ours, &theirs, &format!("{name} / {label}")));
            compared += 1;
        }
        // What the first session's writes left in each design: each write in the one it was aimed at, and in no other.
        if name == "hub" {
            for (which, id) in [
                ("hub", HUB),
                ("valve", VALVE),
                ("tank", TANK),
                ("blank", BLANK),
            ] {
                let ours = holds(&program, &folder.designs[id]);
                let theirs = json!({
                    "nodes": file["after"][which]["nodes"], "edges": file["after"][which]["edges"],
                    "graph_id": file["after"][which]["graph_id"],
                });
                found.extend(difference(&ours, &theirs, &format!("{which} / after")));
            }
        }
        assert!(
            folder.most_held.load(Ordering::SeqCst) <= 1,
            "{name}: one member is held at a time"
        );
    }
    assert!(
        found.is_empty(),
        "{} differ\n{}",
        found.len(),
        found.join("\n")
    );
    assert_eq!(compared, 157, "every captured call is made");
    assert_eq!(
        met,
        Differences {
            version: 5,
            own_name: 1,
            no_such_writer: 2,
            no_such_type: 2,
            skill_size: 3,
            counted: 8,
            set_by: 3,
        }
    );
}

/// The hub of the capture as it was made, behind the gateway, and calls on it.
struct Hub {
    program: Program,
    folder: Arc<Folder>,
    counts: Counts,
    session: CallFacts,
}

impl Hub {
    fn new(program: Program) -> Self {
        let file: Value = serde_json::from_str(CAPTURED).unwrap();
        Self {
            folder: Folder::of(&program, &file["designs"], &file["stamp"]),
            program,
            counts: Counts::default(),
            session: CallFacts::nobody_named(),
        }
    }

    fn program() -> Program {
        Program::new(callpath::VERSION).unwrap()
    }

    /// The facts of a call by Ann to the hub, whose members are `view`; she may read each but the private one.
    fn facts(&self, view: &[&str]) -> CallFacts {
        let meta = json!({
            "reflow2/writes_for": "who:ann", "reflow2/view_graph_ids": view,
            "reflow2/readable_graph_ids": [HUB, VALVE, TANK, NOT_SERVED, BLANK],
        });
        facts(&self.folder, "gateway", &meta).with_increments(self.session.increments.clone())
    }

    fn call(&self, tool: &str, a: Value, facts: &CallFacts) -> (Value, Trace) {
        let connection = connection(WayOfRunning::Hosted {
            gateway: Some("flo2.io".into()),
        });
        let (answer, trace) = called(
            &self.program,
            &self.folder,
            tool,
            &a,
            &connection,
            facts,
            &self.counts,
        );
        let answer = match answer {
            Ok(reply) => serde_json::to_value(reply).unwrap(),
            Err(e) => json!({"code": e.code.0, "message": e.message}),
        };
        (answer, trace)
    }

    /// The finds made since this was last asked: each design's id, and until when it might wait.
    fn asked(&self) -> Vec<(String, Option<Instant>)> {
        std::mem::take(&mut *self.folder.asked.lock().unwrap())
    }
}

/// Interface 7, rule 11, and detailed design 12, choice P5: through a hub the arguments are walked once by each of
/// stages 1 to 3, whichever designs the call runs on, and handed once to each design's handler; and the call is
/// counted once on its connection, but for one refused for where it is aimed, which ran nowhere.
#[test]
fn stages_1_to_3_run_once_and_the_rest_on_each_design() {
    let hub = Hub::new(Hub::program());
    let facts = hub.facts(&[VALVE, TANK]);
    let (_, read) = hub.call("get_node", json!({"id": "req:same"}), &facts);
    assert_eq!(read.argument_passes[..3], [1, 1, 0]);
    assert_eq!(read.argument_passes[5], 3, "one for each design's handler");
    assert_eq!(read.stages, [1, 2, 3, 4, 5, 6, 9, 5, 6, 9, 5, 6, 9]);
    let one = json!({"id": format!("{VALVE}:req:a50"), "name": "A seal", "statement": "The seal is dry."});
    let (answer, write) = hub.call("add_requirement", one, &facts);
    assert_ne!(answer["isError"], true, "{answer}");
    assert_eq!(write.argument_passes[..3], [1, 1, 1]);
    assert_eq!((write.argument_passes[5], write.commits), (1, 1));
    assert_eq!(hub.counts.read(), (1, 1));
    let facts = hub.facts(&[VALVE, TANK, PRIVATE]);
    for (nowhere, a) in [
        (
            "two designs",
            json!({"id": format!("{VALVE}:req:a1"), "member": TANK}),
        ),
        (
            "one not readable",
            json!({"id": "req:d", "member": PRIVATE}),
        ),
    ] {
        let (refused, trace) = hub.call("get_node", a, &facts);
        assert_eq!(refused["code"], -32602, "{nowhere}: {refused}");
        assert_eq!(trace.stages, [1], "{nowhere}");
        assert_eq!(hub.counts.read(), (1, 1), "{nowhere}: it ran nowhere");
    }
}

/// Interface 8, rule 5, and detailed design 9, choice H3: each member is asked for under the call's one clock, which
/// is 25 seconds, or the time the call gave its tool and 5 more, from when the call arrived; and a call aimed at one
/// member has none.
#[test]
fn every_member_is_asked_for_under_one_clock_and_the_one_a_call_is_aimed_at_under_none() {
    let hub = Hub::new(Hub::program());
    let facts = hub.facts(&[VALVE, TANK]);
    for (a, seconds) in [(json!({}), 25), (json!({"time_budget_ms": 9000}), 14)] {
        let before = Instant::now();
        hub.call("loop_status", a, &facts);
        let asked = hub.asked();
        assert_eq!(asked.len(), 2);
        assert_eq!(asked[0].1, asked[1].1, "one clock");
        let ends = asked[0].1.unwrap();
        let allowed = Duration::from_secs(seconds);
        assert!(ends >= before + allowed && ends <= Instant::now() + allowed);
    }
    hub.call("loop_status", json!({ "member": VALVE }), &facts);
    assert_eq!(hub.asked(), [(VALVE.to_string(), None)]);
}

/// The hub's own finder, but for one member that opens only once the call's clock has ended: with `gives`, the member
/// is given all the same, too late; without, the finder says it was not in time, as `host`'s does.
#[derive(Debug)]
struct Late {
    lists: Arc<dyn Finder<OpenDesign>>,
    member: &'static str,
    gives: bool,
}

impl Finder<OpenDesign> for Late {
    fn members(&self) -> Option<Members> {
        self.lists.members()
    }

    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<OpenDesign>>, NotFound> {
        if id == self.member
            && let Some(by) = by
        {
            std::thread::sleep(by.saturating_duration_since(Instant::now()));
            if !self.gives {
                return Err(NotFound::NotInTime("not open in time".into()));
            }
        }
        self.lists.find(id, by)
    }

    fn is_here(&self, id: &str) -> bool {
        self.lists.is_here(id)
    }
}

/// Interface 8, section 9: a call to every member that runs out of time names the members not reached and still
/// answers with those that were. The one it was waiting for had begun, and the one after it had not. A read the end
/// of the clock stops is not reached either (one read to its end by then is answered: `graph`'s own test of the
/// signal holds which it was).
#[test]
fn a_call_that_runs_out_of_time_names_the_members_not_reached_and_still_answers() {
    let hub = Hub::new(Hub::program().allowing_every_design(Duration::from_secs(2)));
    let late = |gives| {
        let facts = hub.facts(&[VALVE, TANK, NOT_SERVED]);
        let lists = Arc::clone(&facts.finder);
        facts.with_finder(Arc::new(Late {
            lists,
            member: TANK,
            gives,
        }))
    };
    let not_reached = |answer: &Value| -> Vec<(Value, Value)> {
        let named = answer["structuredContent"]["not_reached"]
            .as_array()
            .unwrap();
        named
            .iter()
            .map(|n| (n["design"].clone(), n["started"].clone()))
            .collect()
    };
    let tank_begun = [
        (json!(TANK), json!(true)),
        (json!(NOT_SERVED), json!(false)),
    ];
    for (tool, a, gives) in [
        ("get_node", json!({"id": "req:same"}), false),
        ("scan_nodes", json!({"node_type": "Requirement"}), true),
    ] {
        let (answer, _) = hub.call(tool, a, &late(gives));
        assert_eq!(not_reached(&answer), tank_begun, "{tool}: {answer}");
        let reached: Vec<&String> = answer["structuredContent"]["by_design"]
            .as_object()
            .unwrap()
            .keys()
            .collect();
        assert_eq!(reached, [HUB, VALVE], "{tool}");
        let clock = &answer["structuredContent"]["time_budget"];
        assert_eq!(
            (&clock["budget_ms"], &clock["complete"]),
            (&json!(2000), &json!(false))
        );
    }
}

/// The hub's own finder on a host whose every place is taken, but for the designs `free`.
#[derive(Debug)]
struct Full {
    lists: Arc<dyn Finder<OpenDesign>>,
    free: &'static [&'static str],
}

impl Finder<OpenDesign> for Full {
    fn members(&self) -> Option<Members> {
        self.lists.members()
    }

    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<OpenDesign>>, NotFound> {
        if self.free.contains(&id) {
            return self.lists.find(id, by);
        }
        Err(NotFound::NotNow(format!(
            "design {id} could not be read right now: every design is busy."
        )))
    }

    fn is_here(&self, id: &str) -> bool {
        self.lists.is_here(id)
    }
}

/// Interface 8, section 6: a member that cannot be opened now is named with why, in a read of every design and in a
/// search, and never read as empty; a call aimed at it is an internal failure with the same words.
#[test]
fn a_member_that_cannot_be_opened_now_is_named_with_why() {
    let hub = Hub::new(Hub::program());
    let facts = hub.facts(&[VALVE, TANK]);
    let lists = Arc::clone(&facts.finder);
    let facts = facts.with_finder(Arc::new(Full {
        lists,
        free: &[TANK],
    }));
    let why = format!("design {VALVE} could not be reached right now: every design is busy.");
    let (every, _) = hub.call("get_node", json!({"id": "req:same"}), &facts);
    let parts = &every["structuredContent"]["by_design"];
    assert_eq!(parts[VALVE], json!({ "error": why }));
    assert_eq!(parts[TANK]["node"]["node_id"], format!("{TANK}:req:same"));
    let (searched, _) = hub.call("search_design", json!({"query": "valve"}), &facts);
    assert_eq!(
        searched["structuredContent"]["failed"],
        json!({ VALVE: why })
    );
    let (aimed, _) = hub.call("get_node", json!({"id": "req:a1", "member": VALVE}), &facts);
    assert_eq!(aimed, json!({"code": -32603, "message": why}));
}

/// Interface 8, rule 3: where a call runs on a member, the finder its tool is handed is the call's own, on a design
/// that is no hub: a design the member pins is read through it when the call may read it. The member and the design
/// it pins are then held together, which is the most a call through a hub ever holds.
#[test]
fn a_tool_that_runs_on_a_member_reads_the_designs_that_member_pins() {
    let hub = Hub::new(Hub::program());
    let facts = hub.facts(&[VALVE, TANK]);
    let pin = json!({"id": "dep:tank", "name": "tank", "source": "https://example.com/tank", "version": "v1",
        "graph_id": TANK, "design_address": "https://example.com/tank/mcp", "member": VALVE});
    let (declared, _) = hub.call("external_dependency", pin, &facts);
    let taken = &declared["structuredContent"]["address_baseline"];
    assert_eq!(
        (&taken["taken"], &taken["graph_id"]),
        (&json!(true), &json!(TANK)),
        "{declared}"
    );
    let (every, _) = hub.call("upstream_status", json!({}), &facts);
    let finding = &every["structuredContent"]["by_design"][VALVE]["findings"][0];
    assert_eq!(finding["kind"], "unchanged", "{every}");
    assert_eq!(hub.folder.most_held.load(Ordering::SeqCst), 2);
}

/// Interface 8, section 3: `host` is told once a call aimed at a member has run on it, whatever it answered, so what
/// it keeps beside the store follows an import; what it cannot do is the answer, and a read of every design, which
/// writes nothing, says nothing to it.
#[test]
fn host_is_told_that_a_call_has_run_on_the_member_it_was_aimed_at() {
    let hub = Hub::new(Hub::program());
    let facts = hub.facts(&[BLANK, TANK]);
    let file = json!({"graph_id": "9999999999999999", "nodes": [], "edges": []});
    let nobody = CallFacts {
        writes_for: CallFacts::nobody_named().writes_for,
        ..facts.clone()
    };
    hub.call("get_node", json!({"id": "req:same"}), &facts);
    assert!(hub.folder.followed.lock().unwrap().is_empty());
    let (imported, _) = hub.call(
        "import_graph",
        json!({"document": file, "member": BLANK}),
        &nobody,
    );
    assert_eq!(
        imported["structuredContent"]["adopted_identity"], "9999999999999999",
        "{imported}"
    );
    assert_eq!(*hub.folder.followed.lock().unwrap(), [BLANK]);

    #[derive(Debug)]
    struct CannotFollow(Arc<dyn Finder<OpenDesign>>);
    #[derive(Debug)]
    struct Kept(Box<dyn Held<OpenDesign>>);
    impl Held<OpenDesign> for Kept {
        fn design(&self) -> &OpenDesign {
            self.0.design()
        }
        fn follow_the_record(&self) -> Result<(), String> {
            Err("the identity file could not be written".into())
        }
    }
    impl Finder<OpenDesign> for CannotFollow {
        fn members(&self) -> Option<Members> {
            self.0.members()
        }
        fn find(
            &self,
            id: &str,
            by: Option<Instant>,
        ) -> Result<Box<dyn Held<OpenDesign>>, NotFound> {
            Ok(Box::new(Kept(self.0.find(id, by)?)))
        }
        fn is_here(&self, id: &str) -> bool {
            self.0.is_here(id)
        }
    }
    let finder = Arc::new(CannotFollow(Arc::clone(&facts.finder)));
    let (failed, _) = hub.call(
        "get_node",
        json!({"id": "req:b1", "member": TANK}),
        &facts.with_finder(finder),
    );
    assert_eq!(
        failed,
        json!({"code": -32603, "message": "the identity file could not be written"})
    );
}

/// The named difference on hints (interface 10, section 8): a caller that sends no seat is remembered on a member by
/// its connection, as it is on any design, so the end-of-batch hints its first write there offered are held back on
/// its second; and what a member offered is held back on no other design.
#[test]
fn a_caller_with_no_seat_is_remembered_on_each_member_by_its_connection() {
    let hub = Hub::new(Hub::program());
    let facts = hub.facts(&[VALVE, TANK]);
    let offered = |id: &str, name: &str| {
        let one = json!({"id": id, "name": name, "statement": format!("{name}, as agreed.")});
        let (answer, _) = hub.call("add_requirement", one, &facts);
        assert_ne!(answer["isError"], true, "{answer}");
        answer["_meta"]["reflow2/cues"]
            .as_array()
            .map_or(0, Vec::len)
    };
    assert_eq!(offered(&format!("{VALVE}:req:a60"), "The knob is round"), 3);
    assert_eq!(
        offered(&format!("{VALVE}:req:a61"), "The spring is steel"),
        0
    );
    assert_eq!(offered("req:h60", "The roof is tin"), 3);
}
