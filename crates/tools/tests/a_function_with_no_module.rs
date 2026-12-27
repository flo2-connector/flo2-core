//! A function no module delivers, through the served tools and on a stored design: step 7 of the increment "a
//! change leaves something owed" (interface 10, section 11, "Every write: the reply field `with_no_module`"; detailed
//! design 11, "An addition on every write").
//!
//! Each write is made as the call path makes it: the argument check, then the handler in a batch of its own that is
//! committed on a reply, and then the one function the call path's stage 12 asks for this field, handed a view of
//! the design after the commit and the commit's list of changes. The design is in a store on disk when the test is
//! built with the `rocksdb` feature, and in memory otherwise. reflow2 0.105.0 has no such field, so there is no
//! answer of reflow2's to set these beside. What is held here is flo2-core's own: the interface's worked example,
//! read out of the document, field for field; that after every write here the field names exactly the functions the
//! write touched that `detect_gaps` lists as `unallocated_capability`, so the two never disagree; a function made
//! with its module in the same write, a design that holds no module, a module link deleted with another left and
//! with none left, a module deleted or withdrawn, a function made in a flow, an acknowledged finding, many functions
//! in one write; and that a write which leaves no such function gets no field, so its reply is the handler's.
//!
//! The stage itself, on every tool that writes and through the program, is held in
//! `crates/host/tests/the_current_increment.rs`, and what it reads beside the rest of a call in
//! `crates/host/tests/reads_do_not_grow.rs`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use graph::{Expect, Properties, Value as GraphValue, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::increment::Wrote;
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session};
use tools::served_tool;
use tools::with_no_module::{FIELD, after_a_write};
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

/// The finding of the gap check the field reads as.
const FINDING: &str = "unallocated_capability";

/// A design in a store, and the folder it is held in when it is on disk, removed when the design is dropped.
struct Design {
    open: Option<Assembled>,
    folder: Option<PathBuf>,
}

/// A folder of its own for each design on disk.
static FOLDERS: AtomicUsize = AtomicUsize::new(0);

/// What one write answered.
struct Written {
    /// The reply, with the field when there is one, as stage 12 puts it on.
    reply: Value,
    /// The reply as the handler answered it.
    handlers: Value,
    /// The field.
    field: Option<Value>,
    /// What the store read for the field: the values it copied out and the keys it passed over.
    read: u64,
}

impl Design {
    /// An empty design.
    fn new() -> Self {
        let folder = cfg!(feature = "rocksdb").then(|| {
            std::env::temp_dir().join(format!(
                "flo2-core-with-no-module-{}-{}",
                std::process::id(),
                FOLDERS.fetch_add(1, Ordering::Relaxed)
            ))
        });
        let place = folder
            .clone()
            .map_or(store::Place::Memory, store::Place::Folder);
        let store = store::Store::open(&place, &key_spaces(), store::OpenMode::MakeNew).unwrap();
        let open = put_together(
            &place,
            store,
            Some(("0123456789abcdef".into(), "with no module".into())),
        )
        .unwrap();
        Design {
            open: Some(open),
            folder,
        }
    }

    /// A design that holds the components `comp:frame` and `comp:pump`.
    fn with_two_modules() -> Self {
        let design = Design::new();
        design.put("Component", "comp:frame", "The frame");
        design.put("Component", "comp:pump", "The pump");
        design
    }

    fn open(&self) -> &Assembled {
        self.open.as_ref().expect("the design is open")
    }

    /// A record put directly with its name: what another session wrote.
    fn put(&self, record_type: &str, id: &str, name: &str) {
        let mut batch = self
            .open()
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        // What each type asks for beside a name, as the schema declares it.
        let more: &[(&str, &str)] = match record_type {
            "Component" => &[("purpose", "Holds a part of the rig.")],
            "Flow" => &[("flow_type", "assembly")],
            _ => &[],
        };
        let properties: Properties = [("name", name)]
            .iter()
            .chain(more)
            .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
            .collect();
        batch
            .put_record(record_type, id, properties, Expect::New)
            .unwrap();
        batch.commit().unwrap();
    }

    /// What the store has read so far: the values it copied out and the keys it passed over.
    fn read_so_far(&self) -> u64 {
        let stats = self.open().design().store_stats();
        stats.values_copied_out + stats.keys_passed_over
    }

    /// One call of a tool that writes, as the call path makes it, with the field put on as stage 12 puts it.
    fn write(&self, tool: &str, args: &Value) -> Written {
        let mut args: Map<String, Value> = args.as_object().cloned().expect("arguments");
        let entry = captured_entry(tool).unwrap_or_else(|| panic!("no tool `{tool}`"));
        let violations = check(&entry.input_schema, &args);
        assert!(
            violations.is_empty(),
            "{tool}: {}",
            refusal(tool, &violations, Transport::Session)
        );
        args.remove("echo");
        let identity = self.open().design().identity();
        let given = Given {
            args,
            design: &identity,
            views: self.open().views(),
            search: self.open().search(),
            budget_chars: None,
            files: Files::Served,
            today: "2026-12-18".into(),
            transport: Transport::Session,
            session: Session::default(),
        };
        let Handler::Writes(handler) = served_tool(tool).unwrap().handler else {
            panic!("`{tool}` does not write in a batch of the call path's");
        };
        let mut batch = self
            .open()
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        let answer = handler(&given, &mut batch);
        let Answer::Reply(Reply::Data(mut reply)) = answer else {
            panic!("`{tool}` did not answer with data: {answer:?}");
        };
        let wrote = Wrote::Changes(batch.commit().unwrap().changes);
        let handlers = Value::Object(reply.clone());
        // The text index's follower is waited for first, so that nothing it reads on its own thread is counted.
        self.open().search().wait_confirmed().unwrap();
        let view = self.open().design().view();
        let before = self.read_so_far();
        let field = after_a_write::<tools::AsItRuns>(&view, &wrote);
        let read = self.read_so_far() - before;
        if let Some(field) = &field {
            reply.insert(FIELD.into(), field.clone());
        }
        Written {
            reply: Value::Object(reply),
            handlers,
            field,
            read,
        }
    }

    /// The functions `detect_gaps` lists open as `unallocated_capability`, by id.
    fn listed(&self) -> BTreeSet<String> {
        let reply = replay::call(
            self.open(),
            "detect_gaps",
            &json!({"budget_chars": 10_000_000}),
        )
        .answer
        .expect("detect_gaps answers");
        reply["items"]
            .as_array()
            .expect("items")
            .iter()
            .filter(|item| item["gap_source"] == FINDING)
            .flat_map(|item| item["affected_ids"].as_array().unwrap().iter())
            .map(|id| id.as_str().unwrap().to_string())
            .collect()
    }

    /// One write, held to what `detect_gaps` lists after it: of the functions in `touched`, the field names exactly
    /// those listed open, and holds no other id. The reply is the handler's with the field more, or the handler's
    /// byte for byte when there is none.
    fn write_and_compare(&self, tool: &str, args: &Value, touched: &[&str]) -> Written {
        let written = self.write(tool, args);
        let listed = self.listed();
        let expected: BTreeSet<String> = touched
            .iter()
            .filter(|id| listed.contains(**id))
            .map(|id| id.to_string())
            .collect();
        // The count is every one of them, and the ids the first five in order of id.
        let count = written
            .field
            .as_ref()
            .map_or(0, |field| field["count"].as_u64().unwrap() as usize);
        assert_eq!(
            count,
            expected.len(),
            "{tool} {args}: the field and `detect_gaps` disagree"
        );
        assert_eq!(
            ids(&written),
            expected.iter().take(5).cloned().collect::<BTreeSet<_>>(),
            "{tool} {args}: the field and `detect_gaps` disagree"
        );
        match &written.field {
            None => assert_eq!(written.reply.to_string(), written.handlers.to_string()),
            Some(field) => {
                let mut handlers = written.handlers.clone();
                handlers[FIELD] = field.clone();
                assert_eq!(written.reply, handlers);
            }
        }
        written
    }
}

impl Drop for Design {
    fn drop(&mut self) {
        drop(self.open.take());
        if let Some(folder) = &self.folder {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// The ids the field names: the first five of those it counts.
fn ids(written: &Written) -> BTreeSet<String> {
    let Some(field) = &written.field else {
        return BTreeSet::new();
    };
    let shown: BTreeSet<String> = field["ids"]
        .as_array()
        .expect("ids")
        .iter()
        .map(|id| id.as_str().unwrap().to_string())
        .collect();
    let count = field["count"].as_u64().unwrap() as usize;
    assert_eq!(count.min(5), shown.len(), "{field}");
    shown
}

/// A function made through `add_capability`, with its module when one is given.
fn function(id: &str, module: Option<&str>) -> Value {
    let mut args =
        json!({"id": id, "name": format!("Does {id}"), "description": format!("It does {id}.")});
    if let Some(module) = module {
        args["allocated_to"] = module.into();
    }
    args
}

/// The worked example of interface 10, section 11, under "Every write: the reply field `with_no_module`": its
/// first block of JSON is the reply's field.
fn the_interfaces_example() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"
    );
    let document = std::fs::read_to_string(path).expect("interface 10");
    let heading = "\n### Every write: the reply field `with_no_module`\n";
    let part = &document[document.find(heading).expect("the part") + heading.len()..];
    let part = &part[..part.find("\n### ").unwrap_or(part.len())];
    let block = part
        .split("```json\n")
        .nth(1)
        .expect("a block of JSON")
        .split("\n```")
        .next()
        .unwrap();
    serde_json::from_str::<Value>(&format!("{{{block}}}")).expect("the example is JSON")
}

/// The worked example: on a design that holds two modules, `add_capability` makes a function with no module, and
/// the reply holds the field the interface shows, field for field; `detect_gaps` lists the function.
#[test]
fn the_interfaces_worked_example_is_what_a_write_answers() {
    let design = Design::with_two_modules();
    let written = design.write_and_compare(
        "add_capability",
        &function("cap:pressure-is-logged", None),
        &["cap:pressure-is-logged"],
    );
    let example = the_interfaces_example();
    assert_eq!(written.field.as_ref(), Some(&example[FIELD]));
    assert!(design.listed().contains("cap:pressure-is-logged"));
}

/// A function made with its module in the same write gets no field; on a design that holds no component and no
/// flow, nor does one made with none, since the gap check does not ask there either.
#[test]
fn a_function_made_with_its_module_or_where_no_module_is_held_gets_no_field() {
    let design = Design::with_two_modules();
    let written = design.write_and_compare(
        "add_capability",
        &function("cap:a", Some("comp:frame")),
        &["cap:a"],
    );
    assert_eq!(written.field, None);
    let bare = Design::new();
    let written = bare.write_and_compare("add_capability", &function("cap:b", None), &["cap:b"]);
    assert_eq!(written.field, None);
    assert!(bare.listed().is_empty());
    // Once a component is held, the gap check lists the function, and the next write that takes something from it
    // would say it; the write that made the component says nothing of a function it did not touch.
    let written = bare.write_and_compare(
        "add_component",
        &json!({"id": "comp:gauge", "name": "The gauge", "description": "Shows the line pressure.",
            "level": "component", "kind": "module"}),
        &[],
    );
    assert_eq!(written.field, None);
    assert!(bare.listed().contains("cap:b"));
}

/// A function in a flow is provided by a part, and a design that holds only a flow is asked about.
#[test]
fn a_flow_is_a_module_for_the_field_as_for_the_gap() {
    let design = Design::new();
    design.put("Flow", "flow:fill", "The tank fills");
    let written = design.write_and_compare(
        "add_capability",
        &function("cap:pump-runs", None),
        &["cap:pump-runs"],
    );
    assert_eq!(ids(&written), BTreeSet::from(["cap:pump-runs".to_string()]));
    let written = design.write_and_compare(
        "draw_edges",
        &json!({"edges": [{"tool": "part_of_flow",
            "arguments": {"capability_id": "cap:pump-runs", "flow_id": "flow:fill", "step_order": 1}}]}),
        &["cap:pump-runs"],
    );
    assert_eq!(written.field, None);
    assert!(design.listed().is_empty());
}

/// A module link deleted: with another left, nothing is said; with none left, the function is named. A module
/// deleted takes its links with it, and the function it was the last module of is named.
#[test]
fn a_function_that_loses_its_last_module_is_named() {
    let design = Design::with_two_modules();
    design.write_and_compare(
        "add_capability",
        &function("cap:a", Some("comp:frame")),
        &["cap:a"],
    );
    design.write_and_compare(
        "draw_edges",
        &json!({"edges": [{"tool": "allocate", "arguments": {"from_id": "cap:a", "to_id": "comp:pump"}}]}),
        &["cap:a"],
    );
    let one_left = design.write_and_compare(
        "delete_edge",
        &json!({"edge_type": "ALLOCATED_TO", "from_id": "cap:a", "to_id": "comp:pump"}),
        &["cap:a"],
    );
    assert_eq!(one_left.field, None);
    let none_left = design.write_and_compare(
        "delete_edge",
        &json!({"edge_type": "ALLOCATED_TO", "from_id": "cap:a", "to_id": "comp:frame"}),
        &["cap:a"],
    );
    assert_eq!(ids(&none_left), BTreeSet::from(["cap:a".to_string()]));
    // A module deleted: `cap:b`'s only module goes, and `comp:frame` is still held, so the gap check asks.
    design.write_and_compare(
        "add_capability",
        &function("cap:b", Some("comp:pump")),
        &["cap:b"],
    );
    let deleted = design.write_and_compare(
        "delete_node",
        &json!({"node_type": "Component", "id": "comp:pump"}),
        &["cap:b"],
    );
    assert_eq!(ids(&deleted), BTreeSet::from(["cap:b".to_string()]));
}

/// A function whose finding was acknowledged is not named when it loses its module again, as `detect_gaps` sets
/// the finding apart.
#[test]
fn an_acknowledged_function_is_not_named() {
    let design = Design::with_two_modules();
    design.put("Contributor", "who:tester", "The tester");
    let made = design.write_and_compare(
        "add_capability",
        &function("cap:quiet", None),
        &["cap:quiet"],
    );
    assert_eq!(ids(&made), BTreeSet::from(["cap:quiet".to_string()]));
    let reply = replay::call(
        design.open(),
        "detect_gaps",
        &json!({"budget_chars": 10_000_000}),
    )
    .answer
    .unwrap();
    let gap_id = reply["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["gap_source"] == FINDING)
        .expect("the finding")["id"]
        .clone();
    design.write(
        "acknowledge_gaps",
        &json!({"gaps": [{"gap_id": gap_id, "reason": "It is a note, not a part's work.",
            "approver": "who:tester", "acted_at": "2026-12-18"}]}),
    );
    design.write_and_compare(
        "draw_edges",
        &json!({"edges": [{"tool": "allocate", "arguments": {"from_id": "cap:quiet", "to_id": "comp:frame"}}]}),
        &["cap:quiet"],
    );
    let taken = design.write_and_compare(
        "delete_edge",
        &json!({"edge_type": "ALLOCATED_TO", "from_id": "cap:quiet", "to_id": "comp:frame"}),
        &["cap:quiet"],
    );
    assert_eq!(taken.field, None);
    assert!(!design.listed().contains("cap:quiet"));
}

/// `create_nodes` making seven functions and a requirement: the count is seven, the first five ids are named in
/// order of id, and what the field read is one stored item for each function at most, and two for whether a
/// module is held.
#[test]
fn many_functions_in_one_write_are_counted_and_the_first_five_named() {
    let design = Design::with_two_modules();
    let mut nodes: Vec<Value> = (0..7)
        .rev()
        .map(|n| {
            json!({"node_type": "Capability", "id": format!("cap:step-{n}"),
                "props": {"name": format!("Step {n}"), "description": format!("Does step {n}.")}})
        })
        .collect();
    nodes.push(
        json!({"node_type": "Requirement", "id": "req:steps", "props": {"name": "Steps",
        "statement": "The steps are done."}}),
    );
    let touched: Vec<String> = (0..7).map(|n| format!("cap:step-{n}")).collect();
    let touched: Vec<&str> = touched.iter().map(String::as_str).collect();
    let written = design.write_and_compare("create_nodes", &json!({ "nodes": nodes }), &touched);
    let field = written.field.as_ref().expect("the field");
    assert_eq!(field["count"], 7);
    assert_eq!(
        field["ids"],
        json!([
            "cap:step-0",
            "cap:step-1",
            "cap:step-2",
            "cap:step-3",
            "cap:step-4"
        ])
    );
    let listed = design.listed();
    assert!(touched.iter().all(|id| listed.contains(*id)), "{listed:?}");
    assert!(written.read <= 7 + 2, "the field read {}", written.read);
    println!(
        "MEASURED create_nodes, seven functions: the field read {}",
        written.read
    );
    // One function and its module in one write of `create_nodes` and `create_edges`: the edge's write says nothing,
    // and the function's names it.
    let made = design.write_and_compare(
        "create_nodes",
        &json!({"nodes": [{"node_type": "Capability", "id": "cap:alone", "props": {"name": "Alone",
            "description": "Does it alone."}}]}),
        &["cap:alone"],
    );
    println!(
        "MEASURED create_nodes, one function: the field read {}",
        made.read
    );
    let drawn = design.write_and_compare(
        "create_edges",
        &json!({"edges": [{"edge_type": "ALLOCATED_TO", "from_id": "cap:alone", "to_id": "comp:frame"}]}),
        &["cap:alone"],
    );
    assert_eq!(drawn.field, None);
}

/// Writes that touch no function hold no field, and read nothing for it.
#[test]
fn a_write_that_touches_no_function_holds_no_field_and_reads_nothing() {
    let design = Design::with_two_modules();
    for (tool, args) in [
        (
            "add_requirement",
            json!({"id": "req:a", "name": "A", "statement": "A holds."}),
        ),
        (
            "replace_text",
            json!({"node_id": "req:a", "field": "statement", "old": "holds", "new": "holds still"}),
        ),
        (
            "add_component",
            json!({"id": "comp:gauge", "name": "The gauge", "description": "Shows the line pressure.",
                "level": "component", "kind": "module"}),
        ),
    ] {
        let written = design.write(tool, &args);
        assert_eq!(written.field, None, "{tool}");
        assert_eq!(written.read, 0, "{tool}");
    }
}

/// A module that an accepted decision withdraws delivers nothing: the write that withdraws it names each function it
/// left with none, and the module, as `detect_gaps` lists them from then on. A function with another module that stands
/// is not named, and neither is one that was withdrawn with its module. A decision that was only proposed withdraws
/// when it is accepted, and the gap closes when the withdrawal is taken back.
#[test]
fn a_function_whose_only_module_is_withdrawn_is_named_with_the_module() {
    let design = Design::with_two_modules();
    design.put("Component", "comp:hull", "The hull");
    design.put("Contributor", "who:tester", "The tester");
    let decided = |id: &str, status: &str| {
        let mut args = json!({"id": id, "name": id, "decision": "The frame goes.", "rationale": "It is too heavy.",
            "status": status, "kind": "choice"});
        if status == "accepted" {
            args["approver"] = "who:tester".into();
        }
        design.write("add_decision", &args);
    };
    let withdraw = |by: &str, id: &str, touched: &[&str]| {
        let link = json!({"edge_type": "OBSOLETES", "from_id": by, "to_id": id});
        design.write_and_compare("create_edge", &link, touched)
    };
    for (id, module) in [
        ("cap:both", "comp:frame"),
        ("cap:frame", "comp:frame"),
        ("cap:pump", "comp:pump"),
    ] {
        design.write("add_capability", &function(id, Some(module)));
    }
    design.write(
        "draw_edges",
        &json!({"edges": [{"tool": "allocate", "arguments": {"from_id": "cap:both", "to_id": "comp:pump"}}]}),
    );
    assert!(design.listed().is_empty());

    decided("dec:no-frame", "accepted");
    let touched = ["cap:both", "cap:frame"];
    let written = withdraw("dec:no-frame", "comp:frame", &touched);
    assert_eq!(ids(&written), BTreeSet::from(["cap:frame".to_string()]));
    let field = written.field.unwrap();
    assert_eq!(field["withdrawn_modules"], json!(["comp:frame"]));
    assert!(
        field["question"]
            .as_str()
            .unwrap()
            .contains("`withdrawn_modules`")
    );

    // Made with the module that was withdrawn, a function has none either.
    let late = design.write_and_compare(
        "add_capability",
        &function("cap:late", Some("comp:frame")),
        &["cap:late"],
    );
    assert_eq!(
        late.field.unwrap()["withdrawn_modules"],
        json!(["comp:frame"])
    );

    // A proposal withdraws nothing until it is accepted.
    decided("dec:no-pump", "proposed");
    let drawn = withdraw("dec:no-pump", "comp:pump", &["cap:both", "cap:pump"]);
    assert_eq!(drawn.field, None);
    let accept = |id: &str, status: &str, touched: &[&str]| {
        let args = json!({"decision_id": id, "status": status, "approver": "who:tester"});
        design.write_and_compare("set_decision_status", &args, touched)
    };
    // `cap:pump` is withdrawn first, so nobody is asked who delivers it.
    decided("dec:no-pumping", "accepted");
    withdraw("dec:no-pumping", "cap:pump", &["cap:pump"]);
    let accepted = accept("dec:no-pump", "accepted", &["cap:both", "cap:pump"]);
    assert_eq!(ids(&accepted), BTreeSet::from(["cap:both".to_string()]));

    // With the hull withdrawn too the design holds no module, and neither the field nor the gap asks of one.
    decided("dec:no-hull", "accepted");
    let hull = withdraw(
        "dec:no-hull",
        "comp:hull",
        &["cap:both", "cap:frame", "cap:late"],
    );
    assert_eq!(hull.field, None);
    assert!(design.listed().is_empty());

    // Taken back, the frame delivers again. The field is said for what a write leaves with no module, and this leaves
    // none.
    let back = accept("dec:no-frame", "superseded", &[]);
    assert_eq!(back.field, None);
    assert!(design.listed().is_empty());
}
