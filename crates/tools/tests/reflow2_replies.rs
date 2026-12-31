//! The decision, capability and constraint tools, the delivery records' tools, the artifact tools, `add_change_event`, the
//! typed links, `draw_edges`, the check, finding and question tools, `genesis`, the generic writes and deletes,
//! `replace_text`, `design_identity` and the two hand-offs between designs answer as reflow2 0.105.0 answered the same
//! calls.
//!
//! Each capture is a list of calls reflow2 0.105.0 answered between 2026-12-08 and 2026-12-11, in the order called, on
//! designs made for the purpose, each started empty, named in its calls' `design` where a capture has several, and set up
//! by the calls `captured/setups.json` keeps. The designs were held in memory, so reflow2 measured no file, as
//! flo2-core's choice K6 has it. Each call is made here through the argument check and the handler, as `callpath` makes
//! it, each in a batch of its own committed only on a reply, on the same records, and its reply is given the hints stage 9
//! of the call path gives it (`shared/replay.rs`, `with_the_hints`). What flo2-core answers otherwise is read from the one
//! place it is kept, `shared/as_here.rs` (build 8, step 7; until then each test here kept its own).
//!
//! reflow2 held back an end-of-batch hint already offered in the same batch where its design kept a usage file, which of
//! these captures only `decisions_capabilities_constraints` had; its calls are made here as one caller's, whose memory
//! of what it was offered is kept as `callpath` keeps it (`tools::hints::Memory`), so each hint is worded as reflow2
//! worded it, and the other captures' calls are each offered every hint, as reflow2 offered them.
//!
//! The same calls are made again on the program itself, over its input and output and hosted, by
//! `crates/host/tests/the_acceptance_pass.rs`.

use std::time::Duration;

use graph::{Expect, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer as Handled, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::hints::Memory;
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session};
use tools::served_tool;
use tools::{assemble::Assembled, key_spaces, put_together};

#[path = "shared/captures.rs"]
#[allow(dead_code)]
mod captures;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{AsHere, Compared as Answer, SoFar, with_the_hints};

/// The design's id, which two calls name to be refused; the capture says `<this design>`.
const THIS: &str = "9999999999999999";

struct Fixture {
    open: Assembled,
    /// The memory of one caller, kept as `callpath` keeps it, when reflow2's design kept a usage file and so held
    /// back the end-of-batch hints it had offered; none when every call is offered every hint.
    memory: Option<std::cell::RefCell<Memory>>,
}

impl Fixture {
    /// A fixture whose calls are one caller's, offered each end-of-batch hint once in a batch.
    fn remembering() -> Self {
        Fixture {
            memory: Some(Default::default()),
            ..Self::new()
        }
    }

    fn new() -> Self {
        let store = store::Store::open(
            &store::Place::Memory,
            &key_spaces(),
            store::OpenMode::MakeNew,
        )
        .unwrap();
        Fixture {
            open: put_together(
                &store::Place::Memory,
                store,
                Some((THIS.into(), "replies".into())),
            )
            .unwrap(),
            memory: None,
        }
    }

    /// A batch for nobody named, through the acting agent when one is named.
    fn batch_through(&self, agent: Option<&str>) -> graph::Batch {
        let facts = WriterFacts {
            acting_agent: agent.map(str::to_string),
            ..WriterFacts::nobody("a test")
        };
        self.open
            .design()
            .batch(Duration::from_secs(10), facts)
            .unwrap()
    }

    /// `tool` with `args`, as `callpath` calls it: the argument check, then the handler in a batch of its own,
    /// committed only on a reply. A reply comes back as `Ok`, any refusal as `Err` with its words.
    fn call(&self, tool: &str, args: &Value, agent: Option<&str>) -> Result<Value, String> {
        let now = std::time::Instant::now();
        let skill = (tool == "get_skill")
            .then(|| args["name"].as_str())
            .flatten();
        // Refused by stage 2, before a design is named: counted, as the call path's table counts it.
        let violations = check(
            &captured_entry(tool).unwrap().input_schema,
            args.as_object().unwrap(),
        );
        if !violations.is_empty() {
            if let Some(memory) = &self.memory {
                memory.borrow_mut().pass(1);
            }
            return Err(refusal(tool, &violations, Transport::Session));
        }
        let answered = self.answer(tool, args, agent, now);
        if let Some(memory) = &self.memory {
            let offered = match &answered {
                Ok(Value::Object(reply)) => tools::hints::ids(&tools::hints::offers(reply, tool)),
                _ => Vec::new(),
            };
            memory.borrow_mut().record(tool, skill, &offered, now);
        }
        answered.map(|reply| with_the_hints(tool, args, reply))
    }

    /// The handler's answer, before stage 9.
    fn answer(
        &self,
        tool: &str,
        args: &Value,
        agent: Option<&str>,
        now: std::time::Instant,
    ) -> Result<Value, String> {
        let mut args: Map<String, Value> = args.as_object().cloned().unwrap();
        let entry = captured_entry(tool).unwrap();
        // What stage 4 reads for a write: the end-of-batch hints held back from this caller.
        let held_back = match &self.memory {
            Some(memory) if entry.access() == tools::list::Access::Writes => {
                memory.borrow().held_back(now)
            }
            _ => Default::default(),
        };
        // The call path hands a declared `budget_chars` over beside the arguments.
        let declared = entry.input_schema["properties"]
            .as_object()
            .is_some_and(|p| p.contains_key("budget_chars"));
        let budget_chars = if declared {
            args.remove("budget_chars").and_then(|v| v.as_u64())
        } else {
            None
        };
        // It takes `echo` out before the handler runs, and shapes the reply by it (`callpath::receipt`).
        args.remove("echo");
        let identity = self.open.design().identity();
        let given = Given {
            args,
            design: &identity,
            views: self.open.views(),
            search: self.open.search(),
            budget_chars,
            files: Files::Served,
            today: "2026-12-08".into(),
            transport: tools::arguments::Transport::Session,
            session: Session {
                held_back,
                ..Session::default()
            },
        };
        let answer = match served_tool(tool).unwrap().handler {
            Handler::Writes(handler) => {
                let mut batch = self.batch_through(agent);
                let answer = handler(&given, &mut batch);
                if matches!(answer, Handled::Reply(_)) {
                    batch.commit().unwrap();
                } else {
                    batch.discard();
                }
                answer
            }
            // The tools of `hub`: these two find no other design, so they answer the same with the empty finder.
            Handler::WritesAcross(handler) => {
                let mut batch = self.batch_through(agent);
                let answer = handler(&given, &mut batch, &hub::finder::Alone);
                if matches!(answer, Handled::Reply(_)) {
                    batch.commit().unwrap();
                } else {
                    batch.discard();
                }
                answer
            }
            Handler::Reads(handler) => handler(&given, &self.open.design().view()),
            _ => unreachable!("no call here imports, or reads across designs"),
        };
        match answer {
            Handled::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
            Handled::Refusal(w)
            | Handled::BadArguments(w)
            | Handled::BadArgumentsWithData(w, _)
            | Handled::Failure(w) => Err(w),
            other => panic!("{other:?}"),
        }
    }
}

/// reflow2's answer without the sizes of a replaced value, which the call path's receipt adds (`callpath::receipt`, whose
/// own tests hold them): this fixture calls the handler directly.
fn without_the_receipts_sizes(call: &Value) -> Value {
    let mut call = call.clone();
    let replaced = call.pointer_mut("/reply/revision/replaced");
    let replaced = replaced.and_then(Value::as_array_mut).into_iter().flatten();
    for entry in replaced.filter_map(Value::as_object_mut) {
        entry.remove("prior_chars");
        entry.remove("after_chars");
    }
    call
}

/// Every call of a capture, made in order on its designs, and set beside reflow2's answer.
fn answered_alike(capture: &str, calls: usize) {
    let mut here = AsHere::new();
    let mut found = Vec::new();
    let mut made = 0;
    for design in captures::all().into_iter().filter(|d| d.capture == capture) {
        let f = if capture == "decisions_capabilities_constraints" {
            Fixture::remembering()
        } else {
            Fixture::new()
        };
        // An index kept in memory is new at its first search, and flo2-core's reply then says it was built.
        f.call("search_design", &json!({"query": "reading"}), None)
            .unwrap();
        let mut so_far = SoFar::default();
        so_far.prompts.insert("<this design>".into(), THIS.into());
        for call in &design.calls {
            for (tool, args) in &call.before {
                if tool == "import_graph" {
                    let mut batch = f.batch_through(None);
                    for pin in args["document"]["nodes"].as_array().unwrap() {
                        let properties = serde_json::from_value(pin["properties"].clone()).unwrap();
                        let (kind, id) = (&pin["node_type"], &pin["node_id"]);
                        let (kind, id) = (kind.as_str().unwrap(), id.as_str().unwrap());
                        batch
                            .put_record(kind, id, properties, Expect::Either)
                            .unwrap();
                    }
                    batch.commit().unwrap();
                    continue;
                }
                let answer = f.call(tool, args, None);
                answer.unwrap_or_else(|words| {
                    panic!("before {}: {tool} was refused: {words}", call.label)
                });
            }
            let args = so_far.here(&call.call["args"].to_string());
            let args = serde_json::from_str(&args).unwrap();
            let agent = call.call["meta"]["reflow2/acting_agent"].as_str();
            let ours = match f.call(call.call["tool"].as_str().unwrap(), &args, agent) {
                Ok(data) => Answer::Reply {
                    data,
                    notes: Value::Null,
                },
                Err(words) => Answer::Refused { words, code: None },
            };
            let call_kept = without_the_receipts_sizes(&call.call);
            let theirs = Answer::captured(&call_kept);
            let at = (capture, design.name.as_str(), call.label.as_str());
            for differ in here.differences(at, &call_kept, &theirs, &ours, &mut so_far) {
                found.push(format!("{} / {}: {differ}", design.name, call.label));
            }
            made += 1;
        }
    }
    assert!(
        found.is_empty(),
        "{} differences:\n{}",
        found.len(),
        found.join("\n")
    );
    assert_eq!(made, calls, "every captured call is made");
}

#[test]
fn each_call_answers_as_reflow2_answered_it() {
    answered_alike("decisions_capabilities_constraints", 33);
}

#[test]
fn the_epoch_and_release_tools_answer_as_reflow2_answered() {
    answered_alike("epochs_and_releases", 34);
}

#[test]
fn snapshot_before_change_answers_as_reflow2_answered() {
    answered_alike("snapshot_before_change", 17);
}

#[test]
fn the_artifact_tools_answer_as_reflow2_answered() {
    answered_alike("artifacts", 57);
}

#[test]
fn add_change_event_answers_as_reflow2_answered() {
    answered_alike("add_change_event", 29);
}

#[test]
fn the_typed_links_and_add_decision_answer_as_reflow2_answered() {
    answered_alike("typed_links", 87);
}

#[test]
fn draw_edges_answers_as_reflow2_answered() {
    answered_alike("draw_edges", 44);
}

#[test]
fn draw_edges_runs_the_other_five_as_reflow2_did() {
    answered_alike("draw_edges_five", 56);
}

#[test]
fn the_check_and_finding_tools_answer_as_reflow2_answered() {
    answered_alike("checks_and_findings", 74);
}

#[test]
fn the_question_tools_answer_as_reflow2_answered() {
    answered_alike("questions", 60);
}

#[test]
fn the_project_start_tools_answer_as_reflow2_answered() {
    answered_alike("project_start", 61);
}

#[test]
fn create_edges_delete_edge_and_delete_node_answer_as_reflow2_answered() {
    answered_alike("links_and_deletes", 87);
}

#[test]
fn replace_text_and_design_identity_answer_as_reflow2_answered() {
    answered_alike("text_and_identity", 36);
}

#[test]
fn receive_from_design_and_send_to_design_answer_as_reflow2_answered() {
    answered_alike("send_and_receive", 44);
}

#[test]
fn create_node_and_create_nodes_answer_as_reflow2_answered() {
    answered_alike("create_node", 70);
}
