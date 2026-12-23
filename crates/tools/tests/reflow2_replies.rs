//! The decision, capability and constraint tools, and the delivery records' tools, answer as reflow2 0.105.0 answered
//! the same calls.
//!
//! `captured/decisions_capabilities_constraints.json` holds reflow2 0.105.0's replies and refusals, captured from its
//! program on 2026-12-08 on a design made for the purpose, in the order called; `captured/epochs_and_releases.json`
//! `captured/snapshot_before_change.json`, `captured/artifacts.json` and `captured/add_change_event.json` the same
//! for the epoch and release tools, for `snapshot_before_change`, for the four artifact tools and for
//! `add_change_event`, on 2026-12-09 (the last two with the design held in memory, so reflow2 measured no file, as
//! flo2-core's choice K6 has it); `captured/typed_links.json` the same for `add_decision`, `governed_by`,
//! `authored_by`, `review_relations` and the guards on a link of a line of reasoning, on 2026-12-09, in memory;
//! `captured/draw_edges.json` the same for `draw_edges` and the first 25 typed link tools it runs here, and
//! `captured/draw_edges_five.json` for the other five, on 2026-12-09, in memory; `captured/checks_and_findings.json`
//! the same for `add_verification`, `set_verification_status` and `record_finding`, on 2026-12-10, in memory; and
//! `captured/questions.json` the same for `ask_question` and `answer_question`, on 2026-12-11, in memory, three of
//! its answers given through an acting agent; and `captured/project_start.json` the same for `genesis` and
//! `set_closure_criterion`, on 2026-12-11, in memory, on fifteen designs, each started fresh and named in its cases'
//! `design`; and `captured/create_node.json` the same for `create_node` and `create_nodes`, on 2026-12-11, in memory,
//! on four designs. Each call is made here through the argument check and the handler, as `callpath` makes it, each in a batch of its own committed only on a reply, on
//! the same records, and its reply given the hints stage 9 of the call path gives it (`shared/replay.rs`,
//! `with_the_hints`): the `cues` block is compared as reflow2 gave it, a hint to a skill saying the size of the
//! skill's text here. The design's id is masked on both sides. reflow2 held back an end-of-batch hint already
//! offered in the same batch where its design kept a usage file, which of these captures only
//! `captured/decisions_capabilities_constraints.json` had; its calls are made here as one caller's, whose memory of
//! what it was offered is kept as `callpath` keeps it (`tools::hints::Memory`), so each hint is worded as reflow2
//! worded it, and the other captures' calls are each offered every hint, as reflow2 offered them. A field flo2-core adds to a tool's reply
//! (`plan`, on every reply of `plan_epoch`; interface 10, section 11) is taken off flo2-core's side before the two
//! are set side by side, through `shared/added.rs`, the one place such fields are listed.

use std::time::Duration;

use graph::{Expect, Properties, Value as GraphValue, WriterFacts};
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::hints::Memory;
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session, find};

#[path = "shared/added.rs"]
mod added;
use added::without_added;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{hints_as_given_here, with_the_hints, with_what_every_write_takes};

const CAPTURED: &str = include_str!("captured/decisions_capabilities_constraints.json");
const EPOCHS_AND_RELEASES: &str = include_str!("captured/epochs_and_releases.json");
const SNAPSHOT_BEFORE_CHANGE: &str = include_str!("captured/snapshot_before_change.json");
const ARTIFACTS: &str = include_str!("captured/artifacts.json");
const ADD_CHANGE_EVENT: &str = include_str!("captured/add_change_event.json");
const TYPED_LINKS: &str = include_str!("captured/typed_links.json");
const DRAW_EDGES: &str = include_str!("captured/draw_edges.json");
const DRAW_EDGES_FIVE: &str = include_str!("captured/draw_edges_five.json");
const CHECKS_AND_FINDINGS: &str = include_str!("captured/checks_and_findings.json");
const QUESTIONS: &str = include_str!("captured/questions.json");
const PROJECT_START: &str = include_str!("captured/project_start.json");
const CREATE_NODE: &str = include_str!("captured/create_node.json");
const LINKS_AND_DELETES: &str = include_str!("captured/links_and_deletes.json");
const LINKS_AND_DELETES_SETUP: &str = include_str!("captured/links_and_deletes_setup.json");
const TEXT_AND_IDENTITY: &str = include_str!("captured/text_and_identity.json");
const TEXT_AND_IDENTITY_SETUP: &str = include_str!("captured/text_and_identity_setup.json");
const SEND_AND_RECEIVE: &str = include_str!("captured/send_and_receive.json");
const SEND_AND_RECEIVE_SETUP: &str = include_str!("captured/send_and_receive_setup.json");

/// reflow2's words as flo2-core gives them, where reflow2 points to a tool flo2-core does not keep: a reply names no
/// such tool (interface 10, rule 7; the owner's word of 2026-12-09). reflow2 points to `add_contributor`,
/// `add_inference`, `reasoning_report`, `satisfies` and `relation_candidates`, and to any tool a description the
/// argument check quotes names, edited as `tools::list::EDITS` edits it; and a refused link quotes the schema's words.
fn kept_tools_only(captured: &str) -> String {
    let mut s = captured
        .replace(
            "call `add_contributor` for the human",
            "record the human as a Contributor first",
        )
        .replace(
            "Create them with add_contributor first",
            "Record them as a Contributor first",
        )
        .replace(
            ", record a second step (add_inference)",
            ", record a second step",
        )
        .replace(
            " in its `route_to`, where reasoning_report reads it.",
            " in its `route_to`.",
        )
        .replace(
            "loop: wire satisfies to the requirement",
            "loop: wire SATISFIES to the requirement",
        )
        .replace(
            " After writing, relation_candidates on a node offers the nodes it may duplicate.",
            "",
        );
    // The argument check quotes a description with its line breaks as spaces.
    for (_, reflow2s, ours) in tools::list::EDITS {
        s = s.replace(&reflow2s.replace('\n', " "), &ours.replace('\n', " "));
    }
    // A refused link's refusal quotes the first line of each link type's own words, as the schema says them here
    // (`schema::reflow2s_words`).
    let first_line = |words: &str| {
        let line = json!(words.lines().next().unwrap_or_default()).to_string();
        line[1..line.len() - 1].to_string()
    };
    for (ours, reflow2s) in schema::reflow2s_words().expect("the files make a schema") {
        s = s.replace(&first_line(&reflow2s), &first_line(&ours));
    }
    // A kept tool not served yet is left out where reflow2 names it, until it is served (rule 7).
    if find("replace_text").is_none() {
        s = s.replace(
            "settling call: pass `name` to set_decision_status. Or rename it now with replace_text on field `name`. \
             Nothing",
            "settling call: pass `name` to set_decision_status. Nothing",
        );
    }
    let call = "CALL `add_contributor` FIRST with id '";
    while let Some(at) = s.find(call) {
        let rest = &s[at + call.len()..];
        let end = rest.find("', then call").expect("the id is closed");
        let id = rest[..end].to_string();
        s = format!(
            "{}RECORD the Contributor '{id}' FIRST, then call{}",
            &s[..at],
            &rest[end + "', then call".len()..]
        );
    }
    s
}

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
                Some(("9999999999999999".into(), "replies".into())),
            )
            .unwrap(),
            memory: None,
        }
    }

    fn batch(&self) -> graph::Batch {
        self.batch_through(None)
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

    /// A record reflow2's setup made, put directly with the properties it stored.
    fn put(&self, record_type: &str, id: &str, pairs: &[(&str, &str)]) {
        let mut batch = self.batch();
        let properties: Properties = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
            .collect();
        batch
            .put_record(record_type, id, properties, Expect::New)
            .unwrap();
        batch.commit().unwrap();
    }

    /// `tool` with `args`, as `callpath` calls it: the argument check, then the handler in a batch of its own,
    /// committed only on a reply. A reply comes back as `Ok`, any refusal as `Err` with its words.
    fn call(&self, tool: &str, args: &Value) -> Result<Value, String> {
        self.call_through(tool, args, None)
    }

    /// [`Fixture::call`], through the acting agent the request's metadata names, when it names one.
    fn call_through(&self, tool: &str, args: &Value, agent: Option<&str>) -> Result<Value, String> {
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
        let answer = match find(tool).unwrap().handler {
            Handler::Writes(handler) => {
                let mut batch = self.batch_through(agent);
                let answer = handler(&given, &mut batch);
                if matches!(answer, Answer::Reply(_)) {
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
                if matches!(answer, Answer::Reply(_)) {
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
            Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
            Answer::Refusal(w)
            | Answer::BadArguments(w)
            | Answer::BadArgumentsWithData(w, _)
            | Answer::Failure(w) => Err(w),
            other => panic!("{other:?}"),
        }
    }
}

/// The design's id masked wherever a record carries it, as in the capture.
fn masked(mut reply: Value) -> Value {
    match &mut reply {
        Value::Object(o) => {
            for (k, v) in o.iter_mut() {
                if k == "graph_id" {
                    *v = json!("<design>");
                } else {
                    *v = masked(v.take());
                }
            }
        }
        Value::Array(items) => {
            for v in items.iter_mut() {
                *v = masked(v.take());
            }
        }
        _ => {}
    }
    reply
}

/// reflow2's reply as flo2-core gives it here: a hint to a skill saying the size of the skill's text here, and a hint
/// that names a kept tool not served yet left out until it is (interface 10, rule 7).
fn as_given_here(mut reply: Value) -> Value {
    hints_as_given_here(&mut reply);
    if let Some(o) = reply.as_object_mut() {
        let names_a_tool_not_served =
            o.get("loop_hint")
                .and_then(Value::as_str)
                .is_some_and(|hint| {
                    tools::list::captured()
                        .iter()
                        .any(|e| tools::writers::names(hint, &e.name) && find(&e.name).is_none())
                });
        if names_a_tool_not_served {
            o.remove("loop_hint");
        }
    }
    reply
}

/// Where two values first differ, by path.
fn differences(path: &str, ours: &Value, theirs: &Value, out: &mut Vec<String>) {
    match (ours, theirs) {
        (Value::Object(a), Value::Object(b)) => {
            let keys: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for k in keys {
                match (a.get(k), b.get(k)) {
                    (Some(x), Some(y)) => differences(&format!("{path}.{k}"), x, y, out),
                    (Some(x), None) => out.push(format!("{path}.{k}: only here: {x}")),
                    (None, Some(y)) => out.push(format!("{path}.{k}: only in reflow2: {y}")),
                    (None, None) => unreachable!(),
                }
            }
        }
        _ if ours != theirs => out.push(format!("{path}: here {ours}, reflow2 {theirs}")),
        _ => {}
    }
}

#[test]
fn each_call_answers_as_reflow2_answered_it() {
    let f = Fixture::remembering();
    // reflow2's setup, before the calls captured.
    f.put("Contributor", "who:owner", &[("name", "The Owner")]);
    f.call(
        "add_requirement",
        &json!({"id": "req:a", "name": "No reading is lost", "statement": "Every reading taken reaches the store."}),
    )
    .unwrap();
    f.put(
        "Component",
        "comp:frame",
        &[("name", "Frame"), ("purpose", "Holds the parts.")],
    );
    // A text index kept in memory is new at its first search, and flo2-core's reply then says it was built
    // (interface 15), which reflow2's never says; so the first search is made here, before the calls compared.
    f.call("search_design", &json!({"query": "reading"}))
        .unwrap();
    // The argument check quotes `composition`'s description, edited where it names `budget_report`, which flo2-core
    // does not keep (`tools::list::EDITS`), and cuts the quote at the same length, so it ends at a later word than
    // reflow2's.
    let ours = [(
        "con bad composition",
        Ours::Refuses(
            "`add_constraint` was refused before it ran: its arguments do not fit its published input schema, so \
             nothing was read or written. 1 problem — every one is listed, so the call can be fixed in one round \
             trip:\n  · `composition`: expected one of `sum`, `path`, `each`, or null; got the string \"max\". — \
             HOW THE QUANTITY COMPOSES: `sum` (every contribution adds — mass, cost)",
        ),
    )];
    let out = compare(&f, CAPTURED, &ours, |label, f| {
        // reflow2's setup for the decision's calls came before the first of them.
        if label == "dec empty name" {
            f.put(
                "Decision",
                "dec:a",
                &[
                    ("name", "One store holds every design"),
                    ("decision", "Every design is kept in one store."),
                ],
            );
            f.call(
                "add_requirement",
                &json!({"id": "req:g", "name": "Designs are kept",
                    "statement": "Where designs are kept is not yet decided."}),
            )
            .unwrap();
            f.call(
                "create_edge",
                &json!({"edge_type": "GOVERNED_BY", "from_id": "req:g", "to_id": "dec:a"}),
            )
            .unwrap();
        }
    });
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn the_epoch_and_release_tools_answer_as_reflow2_answered() {
    let f = Fixture::new();
    // reflow2's setup, before the calls captured.
    f.put("Contributor", "who:owner", &[("name", "The Owner")]);
    f.call(
        "add_requirement",
        &json!({"id": "req:a", "name": "No reading is lost", "statement": "Every reading taken reaches the store."}),
    )
    .unwrap();
    f.put(
        "Component",
        "comp:frame",
        &[("name", "Frame"), ("purpose", "Holds the parts.")],
    );
    f.call("search_design", &json!({"query": "reading"}))
        .unwrap();
    f.call(
        "add_capability",
        &json!({"id": "cap:a", "name": "Readings survive a lost message",
                "description": "The outdoor unit sends running totals rather than deltas.", "satisfies": "req:a"}),
    )
    .unwrap();
    f.put(
        "Artifact",
        "art:a",
        &[("name", "a.rs"), ("checksum", "sha256:aa")],
    );
    f.put("Artifact", "art:b", &[("name", "b.rs")]);
    // Where flo2-core refuses on the owner's word of 2026-12-09 and reflow2 answered: `plan_epoch` given a status it
    // would not leave on the epoch. And where reflow2's words name a tool flo2-core does not keep (interface 10, rule
    // 7): `set_epoch_status`, whose move is `add_epoch`'s here, and `changelog_view`, which reads a release's status
    // snapshot.
    let kept = |name: &str, how: &str| {
        format!(
            "Kept this release's status snapshot 'snap:release-status:{name}': 2 statuses of requirements, \
             capabilities, decisions and checks, each marked when an accepted decision has withdrawn it, {how}. It \
             is never rewritten."
        )
    };
    let ours = [
        (
            "plan new with arrived",
            Ours::Refuses("`plan_epoch` does not move an epoch's status"),
        ),
        (
            "plan existing with planned",
            Ours::Refuses("`plan_epoch` does not move an epoch's status"),
        ),
        (
            "epoch null status",
            Ours::Refuses(
                "`status` on DesignEpoch cannot be unset: a null never resets a status to its default. To change \
                 it, re-send this call with the status you mean; omit the field to keep it. Nothing was written.",
            ),
        ),
        (
            "includes apply",
            Ours::Answers(vec![(
                "/status_snapshot/note",
                json!(kept("rel:1", "stored whole as 2 entries")),
            )]),
        ),
        (
            "includes second release",
            Ours::Answers(vec![(
                "/status_snapshot/note",
                json!(kept(
                    "rel:2",
                    "stored as a delta from the snapshot of 'rel:1', holding 1 entry"
                )),
            )]),
        ),
    ];
    let out = compare(&f, EPOCHS_AND_RELEASES, &ours, |label, f| {
        let edge = |from: &str, to: &str| {
            f.call(
                "create_edge",
                &json!({"edge_type": "AT_EPOCH", "from_id": from, "to_id": to}),
            )
            .unwrap();
        };
        let release = |id: &str, name: &str| {
            f.call("add_release", &json!({"id": id, "name": name}))
                .unwrap();
        };
        match label {
            "includes apply" => edge("rel:1", "epoch:a"),
            "includes second release" => {
                release("rel:2", "Second");
                edge("rel:2", "epoch:c");
                f.call(
                    "set_capability_status",
                    &json!({"capability_id": "cap:a", "status": "realized"}),
                )
                .unwrap();
            }
            "includes earlier than a kept one" => {
                release("rel:0", "Zero");
                edge("rel:0", "epoch:p");
            }
            "includes not pinned" => release("rel:3", "Third"),
            _ => {}
        }
    });
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn snapshot_before_change_answers_as_reflow2_answered() {
    let f = Fixture::new();
    f.put("Contributor", "who:owner", &[("name", "The Owner")]);
    f.call("search_design", &json!({"query": "reading"}))
        .unwrap();
    for setup in [
        json!({"tool": "add_requirement", "args": {"id": "req:a", "name": "No reading is lost",
               "statement": "Every reading taken reaches the store."}}),
        json!({"tool": "add_requirement", "args": {"id": "req:b", "name": "The pump starts quickly",
               "statement": "The pump starts within two seconds of a call."}}),
        json!({"tool": "create_edge", "args": {"edge_type": "DEPENDS_ON", "from_id": "req:a", "to_id": "req:b"}}),
        json!({"tool": "add_epoch", "args": {"id": "epoch:a", "name": "Build one", "epoch_type": "milestone",
               "sequence": 10}}),
        json!({"tool": "plan_epoch", "args": {"id": "epoch:p", "name": "Build two", "epoch_type": "milestone",
               "sequence": 20}}),
    ] {
        f.call(setup["tool"].as_str().unwrap(), &setup["args"])
            .unwrap();
    }
    // reflow2's refusal of a planned epoch names `set_epoch_status`, which flo2-core does not keep; it names
    // `add_epoch` (interface 10, rule 7).
    let ours = [(
        "snap planned epoch",
        Ours::Refuses(
            "Validation error on DesignEpoch.status: epoch 'epoch:p' is PLANNED — it has not happened, so history \
             cannot be recorded into it. Record this change in an epoch that has arrived, or mark this one \
             `arrived` first with add_epoch (`status: arrived`) if it now has.",
        ),
    )];
    let out = compare(&f, SNAPSHOT_BEFORE_CHANGE, &ours, |label, f| {
        if label == "snap after a revise" {
            f.call(
                "add_requirement",
                &json!({"id": "req:a", "statement": "Every reading taken reaches the store within a minute."}),
            )
            .unwrap();
        }
    });
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn the_artifact_tools_answer_as_reflow2_answered() {
    let f = Fixture::new();
    f.put("Contributor", "who:owner", &[("name", "The Owner")]);
    f.call("search_design", &json!({"query": "reading"}))
        .unwrap();
    let call = |tool: &str, args: Value| {
        f.call(tool, &args).unwrap();
    };
    call(
        "add_requirement",
        json!({"id": "req:a", "name": "No reading is lost",
        "statement": "Every reading taken reaches the store."}),
    );
    call(
        "add_capability",
        json!({"id": "cap:a", "name": "Keep every reading",
        "description": "Stores each reading as it is taken.", "satisfies": "req:a"}),
    );
    f.put(
        "Component",
        "comp:a",
        &[
            ("name", "Pump controller"),
            ("purpose", "Starts and stops the pump."),
        ],
    );
    f.put(
        "Verification",
        "ver:a",
        &[("name", "Pump starts on call"), ("method", "test")],
    );
    f.put(
        "DriftEvent",
        "drift:a",
        &[
            ("name", "valve file moved"),
            ("drift_type", "checksum_change"),
        ],
    );
    call(
        "add_constraint",
        json!({"id": "con:flow", "name": "Pump flow", "statement": "The pump delivers 12.5 L/min.",
        "quantity": "flow", "unit": "L/min", "limit": 12.5, "direction": "setpoint"}),
    );
    call(
        "add_epoch",
        json!({"id": "epoch:a", "name": "Build one", "epoch_type": "milestone", "sequence": 10}),
    );
    call(
        "add_artifact",
        json!({"id": "art:f", "name": "flow.rs", "location": "src/flow.rs"}),
    );
    call(
        "add_artifact",
        json!({"id": "art:g", "name": "gauge.rs", "checksum": "aa00"}),
    );
    call(
        "add_artifact",
        json!({"id": "art:e", "name": "engine.rs", "checksum": "e0"}),
    );
    call("add_artifact", json!({"id": "art:k", "name": "keeper.rs"}));
    call(
        "create_edge",
        json!({"edge_type": "DEPENDS_ON", "from_id": "drift:a", "to_id": "art:g"}),
    );
    call(
        "snapshot_before_change",
        json!({"epoch_id": "epoch:a", "change_event_id": "chg:add",
        "name": "The engine file is new", "target_type": "Artifact", "target_id": "art:e",
        "change_type": "new_feature", "action": "added"}),
    );
    // Where flo2-core answers otherwise on a decision. Every item is tried and every failure named (choice K8), so
    // what reflow2 refused at the first bad item is refused naming each one; a re-link keeps the completeness and
    // conformance its link holds, and names a checksum it replaced (owner's word of 2026-12-08); an acceptance
    // leaves an `added` change as `added` (the same word).
    let every_failure =
        "nothing was written — 1 of the items failed and a bulk write is all or nothing";
    let kept = || {
        vec![
            ("/completeness", json!("stub")),
            ("/conformance", json!("reviewed")),
        ]
    };
    let mut replaced = kept();
    replaced.push((
        "/replaced_checksum",
        json!({"checksum": "sha256:cc11", "note": "this re-link wrote `sha256:dd22` over the checksum the design held \
            for `art:d`, `sha256:cc11`, and recorded nothing about why it moved: say what the change meant with \
            set_artifact_checksums (design_holds or design_updated)"}),
    ));
    let ours = [
        ("sums holds no type", Ours::Refuses(every_failure)),
        ("sums no checksum located", Ours::Refuses(every_failure)),
        ("sums no location", Ours::Refuses(every_failure)),
        ("sums two items one bad", Ours::Refuses(every_failure)),
        ("link again bare", Ours::Answers(kept())),
        ("link again other checksum", Ours::Answers(replaced)),
        (
            "get chg add",
            Ours::Answers(vec![("/edges/items/0/properties/action", json!("added"))]),
        ),
        // A refusal names only tools served here, so until `governed_by`, `satisfies` and the other typed link
        // tools are, each link it lists reads "draw it with `create_edge`" (as `create_edge`'s own test says).
        (
            "realizes to requirement",
            Ours::Refuses(
                "Invalid edge: REALIZES cannot connect Artifact to Requirement\n\nNo edge type names both Artifact \
                 and Requirement. 3 of the 19 below DECLARE they are for this pair",
            ),
        ),
    ];
    // `link_artifact`'s loop hint names `reconcile_artifacts` and `loop_status`; until both are served it is left out
    // (interface 10, rule 7; `as_given_here`), and once they are, reflow2's is expected again.
    let out = compare(&f, ARTIFACTS, &ours, |_, _| {});
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn add_change_event_answers_as_reflow2_answered() {
    let f = Fixture::new();
    f.put("Contributor", "who:owner", &[("name", "The Owner")]);
    f.call("search_design", &json!({"query": "reading"}))
        .unwrap();
    let call = |tool: &str, args: Value| {
        f.call(tool, &args).unwrap();
    };
    call(
        "add_requirement",
        json!({"id": "req:a", "name": "No reading is lost",
        "statement": "Every reading taken reaches the store."}),
    );
    call(
        "add_capability",
        json!({"id": "cap:a", "name": "Keep every reading",
        "description": "Stores each reading as it is taken.", "satisfies": "req:a"}),
    );
    f.put(
        "Verification",
        "ver:a",
        &[("name", "Pump starts on call"), ("method", "test")],
    );
    call(
        "add_artifact",
        json!({"id": "art:a", "name": "pump.rs", "checksum": "aa"}),
    );
    call("add_artifact", json!({"id": "art:b", "name": "valve.rs"}));
    call(
        "add_artifact",
        json!({"id": "art:c", "name": "gauge.rs", "location": "src/gauge.rs"}),
    );
    // Where flo2-core answers otherwise on a decision: the files' checksums are accepted with every item tried and
    // every failure named (choice K8), and an acceptance leaves an `added` file `added` (owner's word of
    // 2026-12-08).
    let ours = [
        (
            "ce checksums unmeasured",
            Ours::Refuses(
                "checksums: accepting them against \"chg:i\" was refused, so NOTHING WAS WRITTEN, the change \
                 included: nothing was written — 1 of the items failed",
            ),
        ),
        (
            "get chg g",
            Ours::Answers(vec![("/edges/items/0/properties/action", json!("added"))]),
        ),
    ];
    // The note on an undated change leaves out `changelog_view`, which is not kept (interface 10, rule 7; owner's
    // word of 2026-12-09): wherever reflow2 gave its note, flo2-core's is expected.
    let mut captured: Vec<Value> = serde_json::from_str(ADD_CHANGE_EVENT).unwrap();
    for case in &mut captured {
        if let Some(note) = case.pointer_mut("/reply/undated") {
            *note = json!(kinds::change_event::UNDATED);
        }
    }
    let captured = serde_json::to_string(&captured).unwrap();
    let out = compare(&f, &captured, &ours, |_, _| {});
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn the_typed_links_and_add_decision_answer_as_reflow2_answered() {
    let f = Fixture::new();
    f.put("Contributor", "who:owner", &[("name", "The Owner")]);
    f.put("Contributor", "who:ann", &[("name", "Ann Example")]);
    f.put("Actor", "act:user", &[("name", "User")]);
    f.call("search_design", &json!({"query": "reading"}))
        .unwrap();
    let call = |tool: &str, args: Value| {
        f.call(tool, &args).unwrap();
    };
    call(
        "add_requirement",
        json!({"id": "req:a", "name": "No reading is lost",
        "statement": "Every reading taken reaches the store."}),
    );
    call(
        "add_requirement",
        json!({"id": "req:b", "name": "Readings arrive in order",
        "statement": "Readings reach the store in the order they were taken."}),
    );
    call(
        "add_requirement",
        json!({"id": "req:q", "name": "OPEN: which store keeps the readings",
        "statement": "Where readings are kept is not yet decided."}),
    );
    call("add_artifact", json!({"id": "art:a", "name": "store.md"}));
    // A link type is offered with the served tools that draw it (interface 10, rule 7): reflow2 names `depends_on`,
    // `decomposes` and `invalidates` too, which are not served.
    let served = TYPED_LINKS
        .replace(
            "draw it with `depends_on` or `review_relations`",
            "draw it with `review_relations`",
        )
        .replace("draw it with `decomposes`", "draw it with `create_edge`")
        .replace("draw it with `invalidates`", "draw it with `create_edge`");
    let mut captured: Vec<Value> = serde_json::from_str(&served).unwrap();
    for case in &mut captured {
        // The sizes of a replaced value are added by the call path's receipt (`callpath::receipt`, whose own tests
        // hold them), and this fixture calls the handler directly.
        if let Some(replaced) = case
            .pointer_mut("/reply/revision/replaced")
            .and_then(Value::as_array_mut)
        {
            for entry in replaced.iter_mut().filter_map(Value::as_object_mut) {
                entry.remove("prior_chars");
                entry.remove("after_chars");
            }
        }
        // Why a Requirement exists, read from the Decisions it is governed by, is not carried (decided on
        // 2026-12-03, with the reasoning evaluator).
        if let Some(node) = case
            .pointer_mut("/reply/node")
            .and_then(Value::as_object_mut)
        {
            node.remove("reason_to_exist");
        }
        // A record that takes part in a line of reasoning reads with flo2-core's note in place of reflow2's readings
        // of the line, which need the reasoning evaluator (decided on 2026-12-03).
        if case["label"] == "get st c" {
            let node = case
                .pointer_mut("/reply/node")
                .and_then(Value::as_object_mut)
                .unwrap();
            for reading in ["foundations", "proof_status", "statement_reading"] {
                node.remove(reading);
            }
            node.insert(
                "reasoning_note".into(),
                json!(kinds::typed_links::reasoning::NOTE),
            );
        }
    }
    let captured = serde_json::to_string(&captured).unwrap();
    let out = compare(&f, &captured, &[], |label, f| {
        // reflow2's setup for the reasoning guards, made with `create_node`, put directly here.
        if label == "failed route premise" {
            for (id, name) in [
                ("st:p", "The pump starts"),
                ("st:c", "Water flows"),
                ("st:d", "The tank fills"),
            ] {
                let statement = format!("{name}.");
                f.put(
                    "Requirement",
                    id,
                    &[
                        ("name", name),
                        ("statement", &statement),
                        ("statement_kind", "proposition"),
                    ],
                );
            }
            f.put(
                "Inference",
                "inf:s",
                &[
                    ("name", "all of 1 premise(s) support st:c"),
                    ("rule", "all"),
                ],
            );
            for (link, from, to) in [
                ("PREMISE_OF", "st:p", "inf:s"),
                ("CONCLUDES", "inf:s", "st:c"),
            ] {
                f.call(
                    "create_edge",
                    &json!({"edge_type": link, "from_id": from, "to_id": to}),
                )
                .unwrap();
            }
            f.put(
                "Requirement",
                "st:f",
                &[
                    ("name", "Pumping by hand"),
                    ("statement", "Pumping by hand fills the tank."),
                    ("statement_kind", "failed_route"),
                    ("route_to", "st:d"),
                ],
            );
        }
    });
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

/// reflow2's words for a `draw_edges` item as flo2-core gives them (the owner's word of 2026-12-09): the arguments of
/// a typed link tool not served on its own are refused naming what they do not fit, without the advice about a
/// client's tool list; the descriptions quoted are edited as `tools::link_tools` edits them; and an item names its
/// tool as an item to send again, not a tool to call.
fn as_an_item_here(error: &str, tool: &str) -> String {
    let mut words = kept_tools_only(error);
    for &(_, reflow2s, ours) in tools::link_tools::EDITS {
        words = words.replace(&reflow2s.replace('\n', " "), &ours.replace('\n', " "));
    }
    if find(tool).is_none() {
        words = words
            .replace(
                &format!("`{tool}` was refused before it ran: its arguments do not fit its published input schema"),
                &format!(
                    "`{tool}` was refused before it ran: its arguments do not fit the arguments `draw_edges` takes \
                     for `{tool}`"
                ),
            )
            .replace(
                &format!(
                    "If nothing listed is what you meant, your client's tool list may predate this server ({}). \
                     Reconnect (a new session) to refresh the schema.\n",
                    env!("CARGO_PKG_VERSION")
                ),
                "",
            );
        words = words.replace(
            &format!("call `{tool}` again"),
            &format!("send the `{tool}` item again"),
        );
    }
    words
}

#[test]
fn draw_edges_answers_as_reflow2_answered() {
    let f = Fixture::new();
    f.put("Contributor", "who:owner", &[("name", "The Owner")]);
    f.put("Contributor", "who:ann", &[("name", "Ann Example")]);
    f.put("Actor", "act:user", &[("name", "User")]);
    let call = |tool: &str, args: Value| {
        f.call(tool, &args)
            .unwrap_or_else(|words| panic!("{tool}: {words}"));
    };
    for (id, name, statement) in [
        (
            "req:a",
            "No reading is lost",
            "Every reading taken reaches the store.",
        ),
        (
            "req:b",
            "Readings arrive in order",
            "Readings reach the store in the order they were taken.",
        ),
        (
            "req:p",
            "The plant is safe",
            "The plant never harms anyone working in it.",
        ),
        (
            "req:c",
            "The valve closes on a fault",
            "The valve shuts within a second of a fault.",
        ),
        (
            "req:d",
            "The pump restarts itself",
            "The pump starts again after a power cut.",
        ),
    ] {
        call(
            "add_requirement",
            json!({"id": id, "name": name, "statement": statement}),
        );
    }
    call(
        "add_capability",
        json!({"id": "cap:a", "name": "Store each reading",
        "description": "Each reading is written to the store."}),
    );
    call(
        "add_capability",
        json!({"id": "cap:b", "name": "Order the readings",
        "description": "Readings are put in the order taken."}),
    );
    // reflow2's setup made these with tools flo2-core does not serve yet.
    let made = "Made for the capture.";
    for (record_type, id, name) in [
        ("Component", "comp:a", "The store"),
        ("Component", "comp:b", "The gauge"),
        ("Interface", "if:a", "Reading feed"),
        ("Project", "proj:a", "The plant"),
        ("Environment", "env:a", "The plant floor"),
        ("EnvironmentRule", "rule:a", "No open flame"),
        ("Verification", "ver:a", "Reading round trip"),
        ("Resource", "res:a", "Spare pump"),
    ] {
        // What reflow2's setup filled in where a type requires it.
        let required = match record_type {
            "Component" => Some("purpose"),
            "EnvironmentRule" => Some("statement"),
            _ => None,
        };
        let mut pairs = vec![("name", name), ("description", made)];
        if let Some(field) = required {
            pairs.push((field, "Filled for the capture."));
        }
        f.put(record_type, id, &pairs);
    }
    call(
        "add_artifact",
        json!({"id": "art:a", "name": "store.md", "description": made}),
    );
    call(
        "add_release",
        json!({"id": "rel:a", "name": "First cut", "description": made}),
    );
    call(
        "add_epoch",
        json!({"id": "ep:a", "name": "First increment", "sequence": 1,
        "epoch_type": "milestone", "description": made}),
    );
    call(
        "add_epoch",
        json!({"id": "ep:b", "name": "Second increment", "sequence": 2,
        "epoch_type": "milestone", "description": made}),
    );
    call(
        "add_decision",
        json!({"id": "dec:a", "name": "One store holds the readings",
        "decision": "All readings go to one store."}),
    );
    f.put(
        "Question",
        "q:a",
        &[
            ("name", "Which store keeps the readings?"),
            ("question", "Which store keeps the readings?"),
            ("asked_of", "who:owner"),
            ("status", "asked"),
        ],
    );
    let captured = draw_edges_here(DRAW_EDGES);
    let out = compare(&f, &captured, &[], |_, _| {});
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn draw_edges_runs_the_other_five_as_reflow2_did() {
    // `constrains`, `contain_component`, `move_component`, `part_of_flow` and `schedule_for`: each does more than draw
    // one link, so each has a capture of its own, on a design made for them.
    let f = Fixture::new();
    let call = |tool: &str, args: Value| {
        f.call(tool, &args)
            .unwrap_or_else(|words| panic!("{tool}: {words}"));
    };
    let made = "Made for the capture.";
    let filled = "Filled for the capture.";
    call(
        "add_requirement",
        json!({"id": "req:a", "name": "No reading is lost",
        "statement": "Every reading taken reaches the store."}),
    );
    call(
        "add_requirement",
        json!({"id": "req:b", "name": "Readings arrive in order",
        "statement": "Readings reach the store in the order they were taken."}),
    );
    call(
        "add_capability",
        json!({"id": "cap:a", "name": "Store each reading",
        "description": "Each reading is written to the store."}),
    );
    call(
        "add_capability",
        json!({"id": "cap:b", "name": "Order the readings",
        "description": "Readings are put in the order taken."}),
    );
    // reflow2's setup made these with `create_node`, with these properties, put directly here.
    for (id, name, level) in [
        ("comp:a", "The frame", None),
        ("comp:b", "The pump", None),
        ("comp:c", "The valve", None),
        ("comp:sub", "The pump set", Some("subsystem")),
        ("comp:sys", "The plant", Some("system")),
        ("comp:odd", "The widget", Some("widget")),
    ] {
        let mut pairs = vec![("name", name), ("purpose", filled), ("description", made)];
        if let Some(level) = level {
            pairs.push(("level", level));
        }
        f.put("Component", id, &pairs);
    }
    f.put(
        "Interface",
        "if:a",
        &[("name", "Reading feed"), ("description", made)],
    );
    f.put(
        "Project",
        "proj:a",
        &[("name", "The plant"), ("description", made)],
    );
    f.put(
        "Flow",
        "flow:a",
        &[
            ("name", "Put the pump set together"),
            ("flow_type", "assembly"),
            ("description", made),
        ],
    );
    f.put(
        "DesignRule",
        "rule:dr",
        &[
            ("name", "Nothing heavier than it must be"),
            ("statement", "Every part is as light as it can be."),
            ("description", made),
        ],
    );
    f.put(
        "Question",
        "q:a",
        &[
            ("name", "When is the pump set due?"),
            ("question", "When is the pump set due?"),
            ("status", "asked"),
        ],
    );
    call(
        "add_constraint",
        json!({"id": "con:a", "name": "Mass", "statement": "The pump set weighs at most 100 kg.",
        "quantity": "mass", "unit": "kg", "limit": 100.0}),
    );
    for (id, name, sequence) in [
        ("ep:a", "First increment", 1),
        ("ep:b", "Second increment", 2),
    ] {
        call(
            "add_epoch",
            json!({"id": id, "name": name, "sequence": sequence,
            "epoch_type": "milestone", "description": made}),
        );
    }
    call(
        "add_release",
        json!({"id": "rel:a", "name": "First cut", "description": made}),
    );
    // A ladder of the design's own, made just before the cases that read it, as reflow2's setup made it.
    let own_ladder = |label: &str, f: &Fixture| {
        if label != "dh move own ladder skip" {
            return;
        }
        let mut batch = f.batch();
        let ladder = ["part", "assembly", "machine"]
            .iter()
            .map(|r| GraphValue::String((*r).to_string()))
            .collect();
        let project: Properties = [
            (
                "name",
                GraphValue::String("The plant, by its own ladder".into()),
            ),
            ("description", GraphValue::String(made.into())),
            ("decomposition_levels", GraphValue::List(ladder)),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        batch
            .put_record("Project", "proj:l", project, Expect::New)
            .unwrap();
        batch.commit().unwrap();
        for (id, name, level) in [
            ("comp:part", "A bolt", "part"),
            ("comp:mach", "The press", "machine"),
        ] {
            f.put(
                "Component",
                id,
                &[
                    ("name", name),
                    ("purpose", filled),
                    ("description", made),
                    ("level", level),
                ],
            );
        }
    };
    let captured = draw_edges_here(DRAW_EDGES_FIVE);
    let out = compare(&f, &captured, &[], own_ladder);
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn the_check_and_finding_tools_answer_as_reflow2_answered() {
    let f = Fixture::new();
    f.call("search_design", &json!({"query": "reading"}))
        .unwrap();
    let call = |tool: &str, args: Value| {
        f.call(tool, &args).unwrap();
    };
    call(
        "add_requirement",
        json!({"id": "req:a", "name": "No reading is lost",
        "statement": "Every reading taken reaches the store."}),
    );
    call(
        "add_capability",
        json!({"id": "cap:a", "name": "Store each reading",
        "description": "Each reading is written to the store."}),
    );
    f.put(
        "Component",
        "comp:a",
        &[
            ("name", "The pump"),
            ("purpose", "Filled for the capture."),
            ("description", "Made for the capture."),
        ],
    );
    f.put(
        "Project",
        "proj:a",
        &[
            ("name", "The plant"),
            ("description", "Made for the capture."),
        ],
    );
    call(
        "add_artifact",
        json!({"id": "art:a", "name": "pump_test.rs", "location": "tests/pump_test.rs",
        "checksum": "aa"}),
    );
    // Where flo2-core answers otherwise on a decision: `hypothesis_block` is not taken (interface 10, section 8); a
    // finding's steps are checked against the kept skills and tools, so the nearest names differ, and the refusal
    // leaves out `list_skills` (the owner's word of 2026-12-10; rule 7); a `search_round` finding is refused (choice
    // K7); and a cause that is not there is refused in words that say nothing was written (choice K8).
    let round =
        "`search_round` findings are not recorded here: when a round of a proof search ends";
    let ours = [
        (
            "v hypothesis",
            Ours::Refuses(
                "`add_verification` was refused before it ran: its arguments do not fit its published input \
                 schema",
            ),
        ),
        (
            "f steps unknown",
            Ours::Refuses(
                "`steps` names \"frobnicate\", which this server serves as neither a skill nor a tool — so nothing \
                 would ever deliver the lesson there. Nearest served names: ",
            ),
        ),
        ("f round", Ours::Refuses(round)),
        ("f round value", Ours::Refuses(round)),
        (
            "f cause missing typed",
            Ours::Refuses(
                "cause not found: Component \"comp:none\". Nothing was written, neither the finding nor its CAUSES \
                 edge.",
            ),
        ),
    ];
    // An argument refusal names flo2-core's version, and lists `add_verification`'s arguments without
    // `hypothesis_block`; a link type is offered with the served tools that draw it (rule 7), as in the typed links'
    // capture.
    let captured = CHECKS_AND_FINDINGS
        .replace(
            "draw it with `depends_on` or `review_relations`",
            "draw it with `review_relations`",
        )
        .replace("draw it with `invalidates`", "draw it with `create_edge`")
        .replace(
            "this server (0.105.0)",
            &format!("this server ({})", env!("CARGO_PKG_VERSION")),
        )
        .replace("`fixes`, `hypothesis_block`, `id`", "`fixes`, `id`");
    let out = compare(&f, &captured, &ours, |_, _| {});
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn the_question_tools_answer_as_reflow2_answered() {
    let f = Fixture::new();
    f.call("search_design", &json!({"query": "reading"}))
        .unwrap();
    let call = |tool: &str, args: Value| {
        f.call(tool, &args).unwrap();
    };
    // The first case is called before the setup, as reflow2's was: no question exists yet.
    let (first, rest) = {
        let cases: Vec<Value> = serde_json::from_str(QUESTIONS).unwrap();
        let rest: Vec<Value> = cases[1..].to_vec();
        (cases[0].clone(), serde_json::to_string(&rest).unwrap())
    };
    assert_eq!(first["label"], "a none at all");
    assert_eq!(
        f.call("answer_question", &first["args"]),
        Err(first["refused"].as_str().unwrap().to_string())
    );
    let contributors = [
        ("who:alice", "Alice", None),
        ("who:bob", "Bob", None),
        ("who:bot", "An agent", Some("automated_agent")),
    ];
    for (id, name, kind) in contributors {
        let mut pairs = vec![("name", name)];
        if let Some(kind) = kind {
            pairs.push(("kind", kind));
        }
        f.put("Contributor", id, &pairs);
    }
    f.put(
        "Actor",
        "act:visitor",
        &[
            ("name", "Visitor"),
            ("description", "Made for the capture."),
        ],
    );
    call(
        "add_requirement",
        json!({"id": "req:a", "name": "No reading is lost",
        "statement": "Every reading taken reaches the store."}),
    );
    call(
        "add_capability",
        json!({"id": "cap:a", "name": "Store each reading",
        "description": "Each reading is written to the store."}),
    );
    call(
        "add_decision",
        json!({"id": "dec:a", "name": "Readings are kept a year",
        "decision": "Readings are kept for one year.", "status": "proposed"}),
    );
    f.put(
        "Question",
        "question:gap-one",
        &[
            ("question", "Is a reading kept after a restart?"),
            ("gap_id", "gap:gap-one"),
            ("status", "asked"),
        ],
    );
    // Where flo2-core answers otherwise (interface 10, rule 7): a tool flo2-core does not keep is not named
    // (`withdraw_question`), `answers` is said to be drawn with `draw_edges`, which runs it, and a kept tool not
    // served yet is left out of `ask_question`'s `loop` and of the refusal of an answer that names no question.
    let mut captured = rest
        .replace(
            "withdraw the old one (withdraw_question) if events overtook it.",
            "withdraw the old one if events overtook it.",
        )
        .replace(
            "(or draw `answers` from it)",
            "(or draw `answers` from it with draw_edges)",
        )
        .replace(
            "omit `record` and draw `answers` later.",
            "omit `record` and draw `answers` later with draw_edges.",
        )
        .replace(
            "this server (0.105.0)",
            &format!("this server ({})", env!("CARGO_PKG_VERSION")),
        );
    let reflow2s_loop = "open_questions lists it, loop_status counts it, and answer_question";
    match (find("open_questions"), find("loop_status")) {
        (None, None) => captured = captured.replace(reflow2s_loop, "answer_question"),
        (Some(_), Some(_)) => {}
        _ => panic!("put the `loop` here as `loop_sentence` gives it with one of the two served"),
    }
    if find("open_questions").is_none() {
        captured = captured.replace(
            "answer_question needs `gap_id` or `question_id` — open_questions returns both on every item; pass \
             either.",
            "answer_question needs `gap_id` or `question_id`; pass either.",
        );
    }
    let out = compare(&f, &captured, &[], |_, _| {});
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

/// `genesis`'s next steps in a captured case as flo2-core gives them (interface 10, rule 7): both links the first
/// step names are said to be drawn with `draw_edges`, and so is `complies_with`; where reflow2 names
/// `add_environment_rule`, which flo2-core does not keep, `create_node` with the record type while it is served and
/// the record type alone until then; the pointer to the establish-taxonomy skill is left out; and `detect_gaps` and
/// `gap_to_prompt` are named only while served.
fn next_steps_here(case: &mut Value) {
    let served = |tool: &str| find(tool).is_some();
    let Some(steps) = case
        .pointer_mut("/reply/next_steps")
        .and_then(Value::as_array_mut)
    else {
        return;
    };
    let record = if served("create_node") {
        "create_node with type `EnvironmentRule`"
    } else {
        "an EnvironmentRule"
    };
    let mut here = Vec::new();
    for step in steps.iter() {
        let words = step.as_str().unwrap();
        if words.starts_with("Run detect_gaps") {
            match (served("detect_gaps"), served("gap_to_prompt")) {
                (true, true) => here.push(step.clone()),
                (false, false) => {}
                _ => {
                    panic!("put the step here as `detect_step` gives it with one of the two served")
                }
            }
            continue;
        }
        let mut words = words
            .replace(
                "with contains). Do NOT",
                "with contains; draw both links with draw_edges). Do NOT",
            )
            .replace(
                "add_environment_rule with rule_type",
                &format!("{record} with rule_type"),
            )
            .replace(
                "from the Project. `None known",
                "from the Project, drawn with draw_edges. `None known",
            )
            .replace(" (the establish-taxonomy skill)", "");
        if !served("detect_gaps") {
            words = words.replace(
                "Skip scaffolding and run detect_gaps to see what to work on next.",
                "Skip scaffolding.",
            );
        }
        here.push(Value::String(words));
    }
    *steps = here;
}

/// What each design of the capture held before a case, made here as reflow2's was: through a served tool where one
/// writes it, and put directly where only `create_node` did.
fn project_start_setup(label: &str, f: &Fixture) {
    let a_requirement = |id: &str, name: &str, statement: &str| {
        f.call(
            "add_requirement",
            &json!({"id": id, "name": name, "statement": statement}),
        )
        .unwrap();
    };
    match label {
        "c not a project" => a_requirement(
            "req:a",
            "No reading is lost",
            "Every reading reaches the store.",
        ),
        "g id held by another type" => a_requirement("req:x", "A need", "Something is needed."),
        "g over an epoch" => {
            f.call(
                "add_epoch",
                &json!({"id": "epoch:genesis", "name": "Made first", "epoch_type": "milestone",
                "sequence": 3}),
            )
            .unwrap();
        }
        "g over a hand-made project" => f.put(
            "Project",
            "proj:made",
            &[("name", "Made by hand"), ("mode", "rigid")],
        ),
        "get hand-made project" => {
            f.put("Project", "proj:z", &[("name", "Z"), ("status", "active")])
        }
        _ => {}
    }
}

#[test]
fn the_project_start_tools_answer_as_reflow2_answered() {
    let cases: Vec<Value> = serde_json::from_str(PROJECT_START).unwrap();
    let mut designs: Vec<&str> = Vec::new();
    for case in &cases {
        let design = case["design"].as_str().unwrap();
        if !designs.contains(&design) {
            designs.push(design);
        }
    }
    assert_eq!(designs.len(), 15);
    let mut out = Vec::new();
    for design in designs {
        let mut these: Vec<Value> = cases
            .iter()
            .filter(|c| c["design"] == design)
            .cloned()
            .collect();
        these.iter_mut().for_each(next_steps_here);
        let captured = serde_json::to_string(&these).unwrap().replace(
            "this server (0.105.0)",
            &format!("this server ({})", env!("CARGO_PKG_VERSION")),
        );
        let f = Fixture::new();
        f.call("search_design", &json!({"query": "start"})).unwrap();
        out.extend(
            compare(&f, &captured, &[], project_start_setup)
                .into_iter()
                .map(|d| format!("[{design}] {d}")),
        );
    }
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

/// The calls reflow2's setup made before a case, by the case's label, made here as they were made there: `setups` is
/// a capture's setup file.
fn captured_setup(setups: &'static str) -> impl Fn(&str, &Fixture) {
    let setup: Map<String, Value> = serde_json::from_str(setups).unwrap();
    move |label, f| {
        for call in setup
            .get(label)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let tool = call[0].as_str().unwrap();
            if let Err(words) = f.call(tool, &call[1]) {
                panic!("{label}: the setup's {tool} was refused: {words}");
            }
        }
    }
}

#[test]
fn create_edges_delete_edge_and_delete_node_answer_as_reflow2_answered() {
    let mut cases: Vec<Value> = serde_json::from_str(LINKS_AND_DELETES).unwrap();
    // A record that takes part in a line of reasoning reads with flo2-core's note in place of reflow2's readings of
    // the line, which need the reasoning evaluator (decided on 2026-12-03).
    for case in &mut cases {
        let in_a_line = [
            "get req a out after",
            "get inf s",
            "get inf s after",
            "get req a after the deletes",
            "get req a out once req b went",
            "get inf s before",
            "get inf s after the premise went",
        ];
        if !in_a_line.contains(&case["label"].as_str().unwrap()) {
            continue;
        }
        let node = case
            .pointer_mut("/reply/node")
            .and_then(Value::as_object_mut)
            .unwrap();
        node.remove("inference_reading");
        node.insert(
            "reasoning_note".into(),
            json!(kinds::typed_links::reasoning::NOTE),
        );
    }
    let mut designs: Vec<String> = Vec::new();
    for case in &cases {
        let design = case["design"].as_str().unwrap().to_string();
        if !designs.contains(&design) {
            designs.push(design);
        }
    }
    assert_eq!(designs, ["many", "gone", "drop"]);
    // The differences decided on the owner's word of 2026-12-11: an unknown type is refused in reflow2's own words,
    // and a delete of a record under a type it is not held as deletes nothing, so the link reflow2 lost is there to
    // delete after it.
    let ours = [
        ("d unknown type", Ours::Refuses("Unknown edge type: FOO")),
        ("x unknown type", Ours::Refuses("Unknown node type: Gizmo")),
        (
            "x wrong type left the link",
            Ours::Answers(vec![("/deleted", json!(true))]),
        ),
    ];
    let mut out = Vec::new();
    for design in designs {
        let these: Vec<Value> = cases
            .iter()
            .filter(|c| c["design"] == design.as_str())
            .cloned()
            .collect();
        let captured = serde_json::to_string(&these).unwrap().replace(
            "this server (0.105.0)",
            &format!("this server ({})", env!("CARGO_PKG_VERSION")),
        );
        let f = Fixture::new();
        out.extend(
            compare(
                &f,
                &captured,
                &ours,
                captured_setup(LINKS_AND_DELETES_SETUP),
            )
            .into_iter()
            .map(|d| format!("[{design}] {d}")),
        );
    }
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn replace_text_and_design_identity_answer_as_reflow2_answered() {
    let mut cases: Vec<Value> = serde_json::from_str(TEXT_AND_IDENTITY).unwrap();
    for case in &mut cases {
        // The sizes of a replaced value are added by the call path's receipt (`callpath::receipt`, whose own tests
        // hold them), and this fixture calls the handler directly.
        if let Some(replaced) = case
            .pointer_mut("/reply/revision/replaced")
            .and_then(Value::as_array_mut)
        {
            for entry in replaced.iter_mut().filter_map(Value::as_object_mut) {
                entry.remove("prior_chars");
                entry.remove("after_chars");
            }
        }
        if case["tool"] != "design_identity" {
            continue;
        }
        let Some(reply) = case.get_mut("reply").and_then(Value::as_object_mut) else {
            continue;
        };
        // The difference the owner decided on 2026-12-11: the design's id and name, read from the store's own
        // record, without the identity file's `origin` and `minted_by`.
        reply.remove("origin");
        reply.remove("minted_by");
        // A new design is named after its folder, in reflow2 and here: this fixture's is "replies".
        if reply["label"] == "<the folder's name>" {
            reply.insert("label".into(), json!("replies"));
        }
    }
    let mut designs: Vec<String> = Vec::new();
    for case in &cases {
        let design = case["design"].as_str().unwrap().to_string();
        if !designs.contains(&design) {
            designs.push(design);
        }
    }
    assert_eq!(designs, ["edit", "named"]);
    let mut out = Vec::new();
    for design in designs {
        let these: Vec<Value> = cases
            .iter()
            .filter(|c| c["design"] == design.as_str())
            .cloned()
            .collect();
        let captured = serde_json::to_string(&these).unwrap().replace(
            "this server (0.105.0)",
            &format!("this server ({})", env!("CARGO_PKG_VERSION")),
        );
        let f = Fixture::new();
        out.extend(
            compare(&f, &captured, &[], captured_setup(TEXT_AND_IDENTITY_SETUP))
                .into_iter()
                .map(|d| format!("[{design}] {d}")),
        );
    }
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

#[test]
fn receive_from_design_and_send_to_design_answer_as_reflow2_answered() {
    let cases: Vec<Value> = serde_json::from_str(SEND_AND_RECEIVE).unwrap();
    let mut designs: Vec<String> = Vec::new();
    for case in &cases {
        let design = case["design"].as_str().unwrap().to_string();
        if !designs.contains(&design) {
            designs.push(design);
        }
    }
    assert_eq!(designs, ["receiver", "sender"]);
    let mut out = Vec::new();
    for design in designs {
        let these: Vec<Value> = cases
            .iter()
            .filter(|c| c["design"] == design.as_str())
            .cloned()
            .collect();
        // The design's own id, which two cases name to be refused, was masked in the capture; this fixture's is
        // "9999999999999999".
        let captured = serde_json::to_string(&these)
            .unwrap()
            .replace(
                "this server (0.105.0)",
                &format!("this server ({})", env!("CARGO_PKG_VERSION")),
            )
            .replace("<this design>", "9999999999999999");
        let f = Fixture::new();
        out.extend(
            compare(&f, &captured, &[], captured_setup(SEND_AND_RECEIVE_SETUP))
                .into_iter()
                .map(|d| format!("[{design}] {d}")),
        );
    }
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

/// The records reflow2's setup made before each design's first case: two people who may sign.
fn create_node_setup(label: &str, f: &Fixture) {
    if matches!(label, "n new" | "o decision proposed" | "b two new") {
        for (id, name) in [("who:alice", "Alice"), ("who:bob", "Bob")] {
            f.call(
                "create_node",
                &json!({"node_type": "Contributor", "id": id, "props": {"name": name}}),
            )
            .unwrap();
        }
    }
}

#[test]
fn create_node_and_create_nodes_answer_as_reflow2_answered() {
    let mut cases: Vec<Value> = serde_json::from_str(CREATE_NODE).unwrap();
    for case in &mut cases {
        // The sizes of a replaced value are added by the call path's receipt (`callpath::receipt`, whose own tests
        // hold them), and this fixture calls the handler directly.
        if let Some(replaced) = case
            .pointer_mut("/reply/revision/replaced")
            .and_then(Value::as_array_mut)
        {
            for entry in replaced.iter_mut().filter_map(Value::as_object_mut) {
                entry.remove("prior_chars");
                entry.remove("after_chars");
            }
        }
        // Two differences decided on the owner's word of 2026-12-11. `create_nodes`' refusal of a settle has no run
        // of spaces in its first line, and says the items were refused when an item names an approver the design
        // does not hold.
        if let Some(Value::String(words)) = case.get_mut("refused") {
            *words = words.replace(
                "NOTHING                      was written",
                "NOTHING was written",
            );
            if words
                .contains("in this design, so nothing was written. An approver who does not exist")
            {
                *words = words.replace(
                    "would settle intent with nobody's name on them, and NOTHING",
                    "were refused, and NOTHING",
                );
            }
        }
    }
    let mut designs: Vec<String> = Vec::new();
    for case in &cases {
        let design = case["design"].as_str().unwrap().to_string();
        if !designs.contains(&design) {
            designs.push(design);
        }
    }
    assert_eq!(designs, ["one", "cas", "owner", "many"]);
    // The other: a null sent to `create_nodes` unsets the property, as it does sent to `create_node`, and the item
    // names it; reflow2 stored the null.
    let ours = [(
        "b unset",
        Ours::Answers(vec![
            (
                "/items/0/properties",
                json!({"actor_type": "user", "colour": "red", "name": "First"}),
            ),
            ("/items/0/unset", json!(["description"])),
        ]),
    )];
    let mut out = Vec::new();
    for design in designs {
        let these: Vec<Value> = cases
            .iter()
            .filter(|c| c["design"] == design.as_str())
            .cloned()
            .collect();
        let captured = serde_json::to_string(&these).unwrap().replace(
            "this server (0.105.0)",
            &format!("this server ({})", env!("CARGO_PKG_VERSION")),
        );
        let f = Fixture::new();
        out.extend(
            compare(&f, &captured, &ours, create_node_setup)
                .into_iter()
                .map(|d| format!("[{design}] {d}")),
        );
    }
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
}

/// reflow2's `draw_edges` replies in `captured` as flo2-core gives them: a link type is offered with the served tools
/// that draw it (rule 7), as in the typed links' capture; a refusal names flo2-core's version where reflow2 names its
/// own; and each failed item's words are an item's here (`as_an_item_here`).
fn draw_edges_here(captured: &str) -> String {
    let runs = kinds::typed_links::draw::RUNS.join(", ");
    let not_a_helper = |tool: &str| {
        format!(
            "`{tool}` is not a typed edge helper `draw_edges` runs. It runs: {runs}. For an edge no typed helper \
             draws, use `create_edges`."
        )
    };
    let served = captured
        .replace(
            "draw it with `depends_on` or `review_relations`",
            "draw it with `review_relations`",
        )
        .replace("draw it with `invalidates`", "draw it with `create_edge`")
        .replace("draw it with `pin_at_epoch`", "draw it with `create_edge`")
        .replace(
            "draw it with `contain_component` or `contains` or `move_component`",
            "draw it with `create_edge`",
        )
        .replace(
            "this server (0.105.0)",
            &format!("this server ({})", env!("CARGO_PKG_VERSION")),
        );
    // A move's note on the levels says what is true and names no tool flo2-core does not keep
    // (`hierarchy_issues`).
    let served = served
        .replace(
            " Set the levels with add_component; hierarchy_issues is the authority.",
            " Set the levels with add_component.",
        )
        .replace(
            " — the containment is inverted and hierarchy_issues will report level_mismatch.",
            " — the containment is inverted, a level_mismatch.",
        )
        .replace(
            " — hierarchy_issues will report missing_intermediate_level.",
            " — a missing_intermediate_level.",
        )
        .replace(
            "The move was made; hierarchy_issues reports this as unknown_level.",
            "The move was made, and this is an unknown_level.",
        );
    let mut captured: Vec<Value> = serde_json::from_str(&served).unwrap();
    for case in &mut captured {
        // Each link's reply carries the design's id, which is 16 characters here and was 7 in reflow2's design held
        // in memory (measured on 2026-12-09), so a reply that counts its own size counts that much more.
        if case["label"] == "de small budget" {
            let budget = case.pointer_mut("/reply/budget").unwrap();
            let grown = 2 * ("9999999999999999".len() - 7) as u64;
            let full = budget["full_chars"].as_u64().unwrap();
            budget["full_chars"] = json!(full + grown);
            budget["reply_chars"] = json!(budget["reply_chars"].as_u64().unwrap() + grown);
            let note = budget["note"]
                .as_str()
                .unwrap()
                .replace(&format!(" {full} "), &format!(" {} ", full + grown));
            budget["note"] = json!(note);
        }
        let Some(reply) = case.get_mut("reply").and_then(Value::as_object_mut) else {
            continue;
        };
        // A line of reasoning arguing for a link is not read beside it (decided on 2026-12-03, with the reasoning
        // evaluator).
        if let Some(written) = reply.get_mut("written").and_then(Value::as_array_mut) {
            for item in written {
                if let Some(r) = item.get_mut("reply").and_then(Value::as_object_mut) {
                    r.remove("argument");
                }
            }
        }
        // The two retired link tools reflow2 still answers for were never flo2-core's.
        reply.remove("deprecation_notice");
        let Some(failures) = reply.get_mut("failures").and_then(Value::as_array_mut) else {
            continue;
        };
        for failure in failures {
            let tool = failure["tool"].as_str().unwrap().to_string();
            let error = failure["error"].as_str().unwrap().to_string();
            let ours = if ["verifies", "gate_on"].contains(&tool.as_str())
                || error.contains("is not a typed edge helper")
            {
                // flo2-core names the helpers it runs; its pointer to `create_edges` is reflow2's.
                not_a_helper(&tool)
            } else {
                as_an_item_here(&error, &tool)
            };
            failure["error"] = json!(ours);
        }
    }
    serde_json::to_string(&captured).unwrap()
}

/// Make each captured call here, in order, and say where each answer differs from reflow2's. `before` makes reflow2's
/// setup that came before a case; `ours` names the cases where flo2-core refuses on the owner's word and reflow2
/// answered, each with the start of flo2-core's words.
/// Where flo2-core answers differently from reflow2 on a decision: it refuses where reflow2 answered or refused in
/// other words (the start of its refusal), or it answers reflow2's reply with the values named changed (each at a
/// JSON pointer, set or added).
enum Ours {
    Refuses(&'static str),
    Answers(Vec<(&'static str, Value)>),
}

/// `value` with `with` set at the JSON pointer `at`, its objects made where missing.
fn set_at(value: &mut Value, at: &str, with: Value) {
    let mut here = value;
    let parts: Vec<&str> = at.trim_start_matches('/').split('/').collect();
    for (i, part) in parts.iter().enumerate() {
        let last = i + 1 == parts.len();
        here = match here {
            Value::Array(items) => &mut items[part.parse::<usize>().unwrap()],
            Value::Object(map) if last => {
                map.insert((*part).to_string(), with);
                return;
            }
            Value::Object(map) => map.entry(*part).or_insert_with(|| json!({})),
            other => panic!("{at}: {other} holds nothing at {part}"),
        };
        if last {
            *here = with;
            return;
        }
    }
}

fn compare(
    f: &Fixture,
    captured: &str,
    ours: &[(&str, Ours)],
    before: impl Fn(&str, &Fixture),
) -> Vec<String> {
    let cases: Vec<Value> = serde_json::from_str(&kept_tools_only(captured)).unwrap();
    let mut out = Vec::new();
    for case in &cases {
        let label = case["label"].as_str().unwrap();
        before(label, f);
        let tool = case["tool"].as_str().unwrap();
        let agent = case["meta"]["reflow2/acting_agent"].as_str();
        let got = f.call_through(tool, &case["args"], agent);
        match ours.iter().find(|(l, _)| *l == label).map(|(_, o)| o) {
            Some(Ours::Refuses(start)) => {
                match got {
                    Err(words) if words.starts_with(start) => {}
                    other => out.push(format!(
                        "{label}: expected flo2-core's refusal {start:?}, got {other:?}"
                    )),
                }
                continue;
            }
            Some(Ours::Answers(changed)) => {
                let mut theirs = as_given_here(case["reply"].clone());
                for (at, value) in changed {
                    set_at(&mut theirs, at, value.clone());
                }
                match got {
                    Ok(reply) => differences(
                        label,
                        &masked(without_added(tool, reply)),
                        &theirs,
                        &mut out,
                    ),
                    Err(words) => out.push(format!("{label}: refused here with {words:?}")),
                }
                continue;
            }
            None => {}
        }
        match (got, case.get("reply"), case.get("refused")) {
            (Ok(reply), Some(theirs), _) => differences(
                label,
                &masked(without_added(tool, reply)),
                &as_given_here(theirs.clone()),
                &mut out,
            ),
            (Err(words), _, Some(theirs)) => {
                // reflow2's refusal of an argument the tool does not take lists what the tool takes, and a tool
                // that writes takes what flo2-core adds on every write: said here as flo2-core says it.
                let theirs = json!(with_what_every_write_takes(theirs.as_str().unwrap()));
                if words != theirs.as_str().unwrap() {
                    out.push(format!(
                        "{label}: refused here with {words:?}, reflow2 {theirs}"
                    ));
                }
            }
            (Ok(reply), _, Some(theirs)) => out.push(format!(
                "{label}: answered here with {reply}, reflow2 refused: {theirs}"
            )),
            (Err(words), Some(_), _) => out.push(format!(
                "{label}: refused here with {words:?}, reflow2 answered"
            )),
            _ => panic!("{label}: the capture holds neither a reply nor a refusal"),
        }
    }
    out
}
