//! Calls on a hub's address made through the call path, for the comparisons with what reflow2 0.105.0 answered to the
//! same calls (`reflow2_hub.rs`, and `reflow2_hub_walk.rs` for a change's spread carried into a hub's other designs):
//! the designs of a capture open in memory, a finder that stands in for `host`'s and counts what is asked of it, and
//! where two answers first differ.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use callpath::session::{Allows, CallFacts, Connection, Counts, Established, Named, WayOfRunning};
use callpath::{OpenDesign, Program, Stage, Trace};
use hub::finder::{Finder, Held, Members, NotFound};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

/// The hub of every capture.
pub const HUB: &str = "aaaaaaaaaaaaaaaa";

pub fn connection(way: WayOfRunning) -> Connection {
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
        design_folder: None,
        export_note: None,
        serves_many: !own,
        machine: "box-a".into(),
    }
}

pub fn args(v: &Value) -> Option<Map<String, Value>> {
    v.as_object().cloned()
}

/// The designs of the capture, open in memory by the id each is served by, and what is asked of them.
#[derive(Debug, Default)]
pub struct Folder {
    pub designs: BTreeMap<String, Arc<OpenDesign>>,
    /// The members held now, and the most held at once.
    pub held: AtomicUsize,
    pub most_held: AtomicUsize,
    /// Each find made, and until when it might wait.
    pub asked: Mutex<Vec<(String, Option<Instant>)>>,
    /// Each design a call was said to have run on, before it was let go.
    pub followed: Mutex<Vec<String>>,
}

impl Folder {
    pub fn of(program: &Program, exports: &Value, stamp: &Value) -> Arc<Self> {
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
pub fn in_memory(program: &Program, document: &Value) -> OpenDesign {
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
pub struct Lists {
    folder: Arc<Folder>,
    here: String,
    /// Whether a trusted gateway sent the lists.
    behind: bool,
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

    fn may_read(&self, id: &str) -> Option<bool> {
        self.behind.then(|| self.not_readable(id).is_none())
    }
}

#[derive(Debug)]
pub struct Found {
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
pub fn facts(folder: &Arc<Folder>, way: &str, meta: &Value) -> CallFacts {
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
        behind,
        view: view.filter(|_| behind),
        readable: ids("reflow2/readable_graph_ids").filter(|_| behind),
    }))
}

/// One call, answered through the call path on the hub, and what the call path did.
pub fn called(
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
pub fn difference(ours: &Value, theirs: &Value, at: &str) -> Option<String> {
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
pub static ADDED: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../tools/tests/shared/added.json")).unwrap()
});

/// The moves of a status taken off every record in `value` that holds them, which reflow2 does not keep (interface 10, section 11,
/// "How a record's status moved").
pub fn without_status_moves(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("status_moves");
            map.values_mut().for_each(without_status_moves);
        }
        Value::Array(items) => items.iter_mut().for_each(without_status_moves),
        _ => {}
    }
}

/// A reply of `tool`'s with the fields flo2-core adds taken off, as `shared/added.rs` beside the list takes them off:
/// those of every write and those of the tool, at the top; the members beside a writer, anywhere but among a record's or a link's
/// own properties; and the moves of a status.
pub fn without_added(tool: &str, mut reply: Value) -> Value {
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
    without_status_moves(&mut reply);
    reply
}
