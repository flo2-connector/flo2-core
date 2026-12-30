//! flo2-core built without the module `planning` (docs/modules.md, "planning"; detailed design 15), through the program's
//! own stages: it works on a design with no plan and on one that holds one, offers the other 73 tools, and where a reply
//! would speak of increments it says that this build reads none. What keeps a plan from being lost is still held.
//!
//! Run by `cargo test -p host --no-default-features --test without_planning`; a build with `planning` has nothing here.
#![cfg(not(feature = "planning"))]

use callpath::session::{Allows, CallFacts, Connection, Counts, Increments, WayOfRunning};
use callpath::{OpenDesign, Program, Stage, Trace};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

fn connection() -> Connection {
    Connection {
        way: WayOfRunning::OwnMachine,
        allows: Allows {
            open_files: true,
            reach_out: true,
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
        machine: "this-machine".into(),
    }
}

fn args(v: Value) -> Option<Map<String, Value>> {
    match v {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

/// One session on an empty design in memory, put together as the program puts one together.
struct Session {
    program: Program,
    design: OpenDesign,
    facts: CallFacts,
}

impl Session {
    fn new() -> Self {
        let store = Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew)
            .expect("a store");
        let named = Some(("0123456789abcdef".into(), "the greenhouse".into()));
        Session {
            program: Program::new(callpath::VERSION).expect("the call path"),
            design: callpath::put_together(&Place::Memory, store, named).expect("a design"),
            facts: CallFacts {
                increments: Increments::default(),
                ..CallFacts::nobody_named()
            },
        }
    }

    /// The reply's data, or its text where it holds none; or the refusal's words.
    fn call(&self, tool: &str, sent: Value) -> Result<Value, String> {
        let mut trace = Trace::default();
        let counts = Counts::default();
        let prepared = self.program.prepare_traced(
            tool,
            args(sent),
            &connection(),
            &self.facts,
            &counts,
            &mut trace,
        );
        let answer = match prepared {
            Stage::Ready(ready) => {
                self.program
                    .run_traced(&self.design, ready, &self.facts, &mut trace)
            }
            Stage::Answered(answer) => answer,
        };
        self.design.search().wait_confirmed().expect("the index");
        let reply: CallToolResult = answer.map_err(|e: ErrorData| e.message.to_string())?;
        let whole = serde_json::to_value(&reply).expect("a reply");
        let text = whole["content"][0]["text"].clone();
        if reply.is_error == Some(true) {
            return Err(text.as_str().unwrap_or_default().to_string());
        }
        let data = whole["structuredContent"].clone();
        Ok(if data.is_null() { text } else { data })
    }

    fn ok(&self, tool: &str, sent: Value) -> Value {
        let shown = sent.clone();
        self.call(tool, sent)
            .unwrap_or_else(|words| panic!("{tool} {shown}: {words}"))
    }

    /// A greenhouse with one thing it needs and one part that keeps it warm.
    fn greenhouse() -> Self {
        let made = Session::new();
        made.ok(
            "add_requirement",
            json!({"id": "req:warm", "name": "Warm in winter",
                "statement": "The greenhouse stays above five degrees all winter."}),
        );
        made.ok(
            "add_capability",
            json!({"id": "cap:heat", "name": "Heats the beds", "description": "Warms the beds from below.",
                "satisfies": "req:warm"}),
        );
        made
    }
}

const NONE_READ: &str = "not read: this flo2-core is built without planning";

fn says_none_is_read(value: &Value) {
    let words = value.as_str().unwrap_or_default();
    assert!(words.starts_with(NONE_READ), "{value}");
}

#[test]
fn a_design_with_no_plan_is_worked_on_and_the_replies_say_no_increment_is_read() {
    let made = Session::greenhouse();
    says_none_is_read(&made.ok("loop_status", json!({}))["open_increments"]);
    says_none_is_read(&made.ok("graph_report", json!({}))["open_increments"]);
    says_none_is_read(&made.ok("what_next", json!({}))["current_increment"]);
    let document = made.ok("graph_report", json!({"format": "markdown"}));
    assert!(document.to_string().contains(NONE_READ), "{document}");
    let spread = made.ok("propagate_from", json!({"seed_ids": ["req:warm"]}));
    assert!(spread.get("increments_reached").is_none(), "{spread}");
    assert!(spread.to_string().contains("cap:heat"), "{spread}");
}

#[test]
fn the_three_tools_of_planning_are_not_offered_and_a_call_of_one_says_why() {
    let made = Session::greenhouse();
    let listed = made.program.list_tools().tools;
    let listed: Vec<String> = listed.iter().map(|tool| tool.name.to_string()).collect();
    assert_eq!(listed.len(), 73);
    for tool in ["plan_epoch", "close_increment", "arrival_delta"] {
        assert!(!listed.iter().any(|name| name == tool), "{tool}");
        let words = made.call(tool, json!({})).expect_err("refused");
        assert!(words.contains("built without planning"), "{words}");
    }
    let found = made.ok(
        "find_tools",
        json!({"query": "plan an increment with its steps"}),
    );
    assert!(
        !found["tools"].to_string().contains("\"plan_epoch\""),
        "{found}"
    );
}

#[test]
fn a_design_that_holds_a_plan_keeps_it_and_what_was_said_of_it_is_answered() {
    let made = Session::greenhouse();
    made.ok(
        "add_epoch",
        json!({"id": "epoch:spring", "name": "Before spring", "status": "planned", "epoch_type": "milestone",
            "sequence": 1}),
    );
    made.ok(
        "draw_edges",
        json!({"edges": [{"tool": "schedule_for", "arguments": {"item_id": "cap:heat", "target_id": "epoch:spring"}}]}),
    );
    says_none_is_read(&made.ok("loop_status", json!({}))["open_increments"]);
    // A write that says which increment it works on is carried out, and told that this was not read.
    let written = made.ok(
        "add_capability",
        json!({"id": "cap:vent", "name": "Lets the heat out", "description": "Opens the roof when it is hot.",
            "working_on": "epoch:spring"}),
    );
    let words = written["increment"]["not_read"]
        .as_str()
        .unwrap_or_default();
    assert!(words.starts_with("`working_on` was not read"), "{written}");
    let silent = made.ok(
        "add_capability",
        json!({"id": "cap:shade", "name": "Shades the beds", "description": "Draws a cloth over the beds."}),
    );
    assert!(silent.get("increment").is_none(), "{silent}");
    let changed = made.ok(
        "add_change_event",
        json!({"id": "chg:heat", "name": "The heating is laid", "change_type": "new_feature", "answers": [],
            "affected": [{"node_id": "cap:heat"}], "finishes": [{"item_id": "cap:heat"}]}),
    );
    says_none_is_read(&changed["finishes"]);
    // The rule that a plan is not lost is `kinds`' and stands in this build too.
    let lost = made
        .call("delete_node", json!({"id": "epoch:spring"}))
        .expect_err("a plan nobody recorded is not lost");
    assert!(lost.contains("epoch:spring"), "{lost}");
    let kept = made.ok(
        "get_node",
        json!({"id": "epoch:spring", "include_edges": true}),
    );
    assert!(kept.to_string().contains("cap:heat"), "{kept}");
}
