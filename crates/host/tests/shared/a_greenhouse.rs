//! One session on a design in memory, through the program's own stages, for a build without a part of the program
//! (`without_planning.rs`, `without_sysml.rs`): a greenhouse with one thing it needs and one part that keeps it warm.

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
pub struct Session {
    pub program: Program,
    design: OpenDesign,
    facts: CallFacts,
}

impl Session {
    pub fn new() -> Self {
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
    pub fn call(&self, tool: &str, sent: Value) -> Result<Value, String> {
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

    pub fn ok(&self, tool: &str, sent: Value) -> Value {
        let shown = sent.clone();
        self.call(tool, sent)
            .unwrap_or_else(|words| panic!("{tool} {shown}: {words}"))
    }

    /// A greenhouse with one thing it needs and one part that keeps it warm.
    pub fn greenhouse() -> Self {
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
