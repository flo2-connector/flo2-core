//! The list a client is sent (build 6, step 6; interface 10, rule 3 and section 10; detailed design 11, "The tool
//! list" and choice L2; requirement 1 of the checks).
//!
//! - It holds exactly the tools built, in reflow2's order: of the 74 kept tools captured in
//!   `crates/tools/list.json`, every one the call path runs, and no other. 70 in build 6, 72 from build 7, step 6,
//!   which builds `claim_region` and `release_claim`; the two still to be built are named with the build that
//!   brings each, and all 74 are listed by build 8 (the owner's word of 2026-12-18).
//! - A hub's list is the plain list with `member` on every tool, and nothing else differs.
//! - Listing reads no stored record: the counter at the storage boundary stands still while both forms are made into
//!   the reply, on a design that holds records.
//! - Its size is measured: the bytes of the list as the protocol's reply carries it, in both forms. The design
//!   states no limit; the size is recorded in detailed design 11, "The tool list", and held here, so a change to it
//!   is seen and the record moves with it.
//!
//! - The hints a reply offers, as served, name only tools on the list (interface 10, rule 7 and section 10): every
//!   call reflow2 0.105.0 was captured answering in `crates/tools/tests/captured/` is made again through the call
//!   path, stage 9 included, on the same designs, and what each reply offers is read off the reply a client is sent.
//!
//! What each entry says, against reflow2 0.105.0's published entries, is held in `crates/tools/tests/the_served_list.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use callpath::session::{
    Allows, CallFacts, Connection, Counts, Established, Increments, Named, Stop, WayOfRunning,
};
use callpath::{OpenDesign, Program};
use serde_json::{Map, Value, json};
use store::{OpenMode, Place, Store};

/// The kept tools not listed yet, each with the build that lists it.
const NOT_BUILT_YET: &[(&str, &str)] = &[
    ("external_dependency", "build 8"),
    ("upstream_status", "build 8"),
];

/// The bytes of the list a client is sent, in its plain form and in a hub's, as measured on 2026-12-21 with the 72
/// tools of build 7, step 6 (detailed design 11, "The tool list").
const PLAIN_BYTES: usize = 283_891;
const ON_A_HUB_BYTES: usize = 328_328;

/// The 74 kept tools, in reflow2's order, from the captured list.
fn the_74() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/list.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let file: Value = serde_json::from_str(&text).unwrap();
    file["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect()
}

fn names(listed: &Value) -> Vec<String> {
    listed["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect()
}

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
        serves_many: false,
        machine: "this-machine".into(),
    }
}

fn nobody() -> CallFacts {
    CallFacts {
        writes_for: Named {
            id: None,
            established: Established::Nobody("nobody was named on this call"),
        },
        acting_agent: Named {
            id: None,
            established: Established::Nobody("no agent was named on this call"),
        },
        seat: None,
        design_owners: Vec::new(),
        increments: Increments::default(),
        stop: Stop::default(),
        ..CallFacts::nobody_named()
    }
}

/// A design of 1,000 records: requirements, each with a capability that satisfies it.
fn document() -> Value {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for i in 0..500 {
        nodes.push(json!({"node_type": "Requirement", "node_id": format!("req:{i:04}"),
            "properties": {"name": format!("Requirement {i}"), "statement": format!("Requirement {i} holds.")}}));
        nodes.push(json!({"node_type": "Capability", "node_id": format!("cap:{i:04}"),
            "properties": {"name": format!("Capability {i}"), "description": format!("Capability {i} does it.")}}));
        edges.push(json!({"edge_type": "SATISFIES", "from_id": format!("cap:{i:04}"), "to_id": format!("req:{i:04}")}));
    }
    json!({"graph_id": "0123456789abcdef", "nodes": nodes, "edges": edges})
}

#[test]
fn the_list_holds_exactly_the_tools_built_in_reflow2s_order() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let listed = names(&serde_json::to_value(program.list_tools()).unwrap());
    let built: Vec<String> = the_74()
        .into_iter()
        .filter(|name| program.writes(name).is_some())
        .collect();
    assert_eq!(listed, built);
    assert_eq!(
        listed.len(),
        72,
        "72 of the 74 are built from build 7, step 6"
    );
    let not_listed: Vec<String> = the_74()
        .into_iter()
        .filter(|name| !listed.contains(name))
        .collect();
    let named: Vec<String> = NOT_BUILT_YET.iter().map(|(t, _)| t.to_string()).collect();
    assert_eq!(
        not_listed, named,
        "the kept tools not listed are the ones still to be built"
    );
}

#[test]
fn a_hubs_list_is_the_plain_list_with_member_on_every_tool_and_nothing_else() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let plain = serde_json::to_value(program.list_tools()).unwrap();
    let mut on_a_hub = serde_json::to_value(program.list_tools_on_a_hub()).unwrap();
    assert_eq!(names(&on_a_hub), names(&plain));
    let mut words = None;
    for (tool, before) in on_a_hub["tools"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(plain["tools"].as_array().unwrap())
    {
        let name = tool["name"].clone();
        let required = tool["inputSchema"].get("required").cloned();
        assert!(
            !required
                .iter()
                .flat_map(|r| r.as_array().into_iter().flatten())
                .any(|r| r == "member"),
            "{name}: `member` is required"
        );
        let schema = tool["inputSchema"].as_object_mut().unwrap();
        let properties = schema["properties"].as_object_mut().unwrap();
        let member = properties
            .remove("member")
            .unwrap_or_else(|| panic!("{name} has no `member`"));
        // The same argument on every tool: optional, a design's id, in reflow2's words but one tool left out.
        assert_eq!(member["type"], json!(["string", "null"]), "{name}");
        assert_eq!(member["default"], Value::Null, "{name}");
        let said = member["description"].as_str().unwrap().to_string();
        assert!(said.starts_with("THROUGH A HUB'S ADDRESS ONLY: the graph_id of one design"));
        assert!(
            !said.contains("usage_report"),
            "a tool flo2-core does not keep"
        );
        assert_eq!(
            words.get_or_insert_with(|| said.clone()).as_str(),
            said.as_str(),
            "{name}"
        );
        // A tool that takes no argument is given a list of them for `member` alone.
        if properties.is_empty() && before["inputSchema"].get("properties").is_none() {
            schema.remove("properties");
        }
        assert_eq!(
            &*tool, before,
            "{name}: the hub's form differs by more than `member`"
        );
    }
}

#[test]
fn listing_reads_no_stored_record_and_its_size_is_measured() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let store =
        Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).expect("a store");
    let design = callpath::put_together(
        &Place::Memory,
        store,
        Some(("0123456789abcdef".into(), "list".into())),
    )
    .expect("a design");
    let mut args = Map::new();
    args.insert("document".into(), document());
    let imported = program
        .run_call(
            &design,
            "import_graph",
            Some(args),
            &connection(),
            &nobody(),
            &Counts::default(),
        )
        .expect("the import ran");
    assert_ne!(
        imported.is_error,
        Some(true),
        "the import was refused: {:?}",
        imported.content
    );
    design
        .search()
        .wait_confirmed()
        .expect("the index confirmed");

    let read = || {
        let stats = design.design().store_stats();
        (stats.values_copied_out, stats.keys_passed_over)
    };
    let before = read();
    let plain = serde_json::to_value(program.list_tools()).unwrap();
    let on_a_hub = serde_json::to_value(program.list_tools_on_a_hub()).unwrap();
    assert_eq!(read(), before, "listing the tools read a stored record");
    // The counter counts: a read of one record moves it.
    let mut one = Map::new();
    one.insert("id".into(), json!("req:0000"));
    let got = program
        .run_call(
            &design,
            "get_node",
            Some(one),
            &connection(),
            &nobody(),
            &Counts::default(),
        )
        .expect("get_node ran");
    assert_ne!(got.is_error, Some(true), "{:?}", got.content);
    assert_ne!(read(), before, "reading one record moved the counter");

    let (plain, on_a_hub) = (plain.to_string().len(), on_a_hub.to_string().len());
    println!(
        "LIST bytes: plain {plain}, on a hub {on_a_hub}, `member` adds {}",
        on_a_hub - plain
    );
    assert_eq!(
        (plain, on_a_hub),
        (PLAIN_BYTES, ON_A_HUB_BYTES),
        "the list's size moved: record it"
    );
}

/// The fields of a reply whose strings are hints, at any depth and never inside a record's `properties`
/// (`tools::hints`, reflow2's `CUE_FIELDS`).
const HINT_FIELDS: [&str; 6] = [
    "loop_hint",
    "hint",
    "next",
    "nudge",
    "next_step",
    "carry_it",
];

/// Where a reply's notes name the hints it offers (`tools::hints::NOTES_KEY`).
const NOTES_KEY: &str = "reflow2/cues";

/// The folder of the captures of reflow2 0.105.0's answers.
fn captured_folder() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/tests/captured")
}

/// reflow2 0.105.0's 200 tool names, as captured from it.
fn reflow2s_names() -> BTreeSet<String> {
    let text = std::fs::read_to_string(captured_folder().join("reflow2_tool_names.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_str().unwrap().to_string())
        .collect()
}

/// An empty design in memory.
fn empty_design(id: &str) -> OpenDesign {
    let store =
        Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).expect("a store");
    callpath::put_together(&Place::Memory, store, Some((id.into(), "hints".into())))
        .expect("a design")
}

/// What the replies, as served, offered.
#[derive(Default)]
struct Offered {
    /// Each hint's name in a reply's notes, with the tool that answered.
    noted: BTreeMap<String, BTreeSet<String>>,
    /// Each call a reply's block of hints offers (`get_skill:` and the skill, for a skill), with the tool that
    /// answered.
    in_blocks: BTreeMap<String, BTreeSet<String>>,
    /// Each sentence under a hint field, with the tool that answered.
    sentences: Vec<(String, String)>,
    /// How many calls answered with a reply.
    replies: usize,
}

impl Offered {
    fn read(&mut self, tool: &str, result: &Value) {
        self.replies += 1;
        if let Some(ids) = result["_meta"][NOTES_KEY].as_array() {
            for id in ids {
                self.noted
                    .entry(id.as_str().unwrap().to_string())
                    .or_default()
                    .insert(tool.to_string());
            }
        }
        let data = &result["structuredContent"];
        if let Some(items) = data["cues"]["items"].as_array() {
            for item in items {
                let call = item["call"].as_str().unwrap().to_string();
                let call = match item["args"]["name"].as_str() {
                    Some(skill) if call == "get_skill" => format!("get_skill:{skill}"),
                    _ => call,
                };
                self.in_blocks
                    .entry(call)
                    .or_default()
                    .insert(tool.to_string());
            }
        }
        self.sentences_in(tool, data, false);
    }

    fn sentences_in(&mut self, tool: &str, v: &Value, under_a_hint: bool) {
        match v {
            Value::String(s) if under_a_hint => self.sentences.push((tool.to_string(), s.clone())),
            Value::Array(items) => {
                for item in items {
                    self.sentences_in(tool, item, under_a_hint);
                }
            }
            Value::Object(map) => {
                for (key, value) in map {
                    if key == "properties" {
                        continue;
                    }
                    let hint = under_a_hint || HINT_FIELDS.contains(&key.as_str());
                    self.sentences_in(tool, value, hint);
                }
            }
            _ => {}
        }
    }
}

/// Every call of the captures, made through the call path on the design it was captured on, as one connection's
/// calls; what each reply offered is read as a client is sent it.
fn every_captured_call(program: &Program) -> Offered {
    let mut offered = Offered::default();
    let mut files: Vec<_> = std::fs::read_dir(captured_folder())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    let mut run = |design: &OpenDesign, calls: &[&Value], facts: &CallFacts, counts: &Counts| {
        for call in calls {
            let (Some(tool), Some(args)) = (call["tool"].as_str(), call["args"].as_object()) else {
                continue;
            };
            if program.writes(tool).is_none() {
                continue;
            }
            if let Ok(result) = program.run_call(
                design,
                tool,
                Some(args.clone()),
                &connection(),
                facts,
                counts,
            ) {
                offered.read(tool, &serde_json::to_value(result).unwrap());
            }
        }
    };
    for file in files {
        let captured: Value =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        if let Some(designs) = captured["designs"].as_array() {
            for (n, d) in designs.iter().enumerate() {
                let Some(calls) = d["calls"].as_array() else {
                    continue;
                };
                let design = empty_design(&format!("{n:016x}"));
                let mut document = d["export"].clone();
                document["stamp"] = captured["stamp"].clone();
                let mut args = Map::new();
                args.insert("document".into(), document);
                let (facts, counts) = (nobody(), Counts::default());
                let imported = program
                    .run_call(
                        &design,
                        "import_graph",
                        Some(args),
                        &connection(),
                        &facts,
                        &counts,
                    )
                    .expect("the import ran");
                assert_ne!(
                    imported.is_error,
                    Some(true),
                    "{}: {:?}",
                    file.display(),
                    imported.content
                );
                let calls: Vec<&Value> = calls.iter().collect();
                run(&design, &calls, &facts, &counts);
            }
        } else if let Some(calls) = captured.as_array() {
            // A list of calls, each on the design its `design` names, started empty.
            let mut by_design: Vec<(String, Vec<&Value>)> = Vec::new();
            for call in calls {
                let name = call["design"].as_str().unwrap_or_default().to_string();
                match by_design.iter_mut().find(|(d, _)| *d == name) {
                    Some((_, list)) => list.push(call),
                    None => by_design.push((name, vec![call])),
                }
            }
            for (n, (_, calls)) in by_design.iter().enumerate() {
                let design = empty_design(&format!("{:016x}", 0xa000 + n));
                run(&design, calls, &nobody(), &Counts::default());
            }
        }
    }
    offered
}

/// The words of a sentence that are names among reflow2's 200 and pointed to as a call: a name with an underscore,
/// or any name in backquotes, except a name in backquotes that is said as what it is besides: an argument of a tool
/// on the list (`arguments`), named beside that tool in the sentence, or an item the sentence says `draw_edges`
/// takes. reflow2's 200 hold single words that are also an argument's name and an item's (`answers`,
/// `invalidates`), as `crates/tools/tests/names_only_served.rs` lists them.
fn tools_named(
    sentence: &str,
    names: &BTreeSet<String>,
    arguments: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<String> {
    let mut found = Vec::new();
    for (n, part) in sentence.split('`').enumerate() {
        let quoted = n % 2 == 1;
        for word in part.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if !names.contains(word) || !(quoted || word.contains('_')) {
                continue;
            }
            let an_item = sentence.contains(&format!("`draw_edges` item `{word}`"))
                || sentence.contains(&format!("`draw_edges` items `{word}`"));
            let an_argument = quoted
                && !word.contains('_')
                && arguments.get(word).is_some_and(|tools| {
                    tools
                        .iter()
                        .any(|tool| sentence.contains(&format!("{tool}'s `{word}`")))
                });
            if !an_item && !an_argument {
                found.push(word.to_string());
            }
        }
    }
    found
}

/// Each argument a tool on the list takes, with the tools that take it.
fn arguments_of(listed: &Value) -> BTreeMap<String, BTreeSet<String>> {
    let mut arguments: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for tool in listed["tools"].as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        if let Some(properties) = tool["inputSchema"]["properties"].as_object() {
            for argument in properties.keys() {
                arguments
                    .entry(argument.clone())
                    .or_default()
                    .insert(name.to_string());
            }
        }
    }
    arguments
}

/// Interface 10, rule 7 and section 10: no hint a reply offers names a tool that is not on the list, read off the
/// replies as a client is sent them. Every call reflow2 0.105.0 was captured answering is made again through the
/// call path, on the design it was answered on: the calls each reply's notes name, those its block of hints offers,
/// and every tool a sentence under a hint field points to, are each on the list, and each skill a hint offers is
/// one `get_skill` serves. `crates/tools/tests/names_only_served.rs` reads the same of the code's literals.
#[test]
fn the_hints_offered_as_served_name_only_tools_on_the_list() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let list = serde_json::to_value(program.list_tools()).unwrap();
    let listed: BTreeSet<String> = names(&list).into_iter().collect();
    let arguments = arguments_of(&list);
    let offered = every_captured_call(&program);
    let skills_served = |skill: &str| -> bool {
        let design = empty_design("0000000000005555");
        let mut args = Map::new();
        args.insert("name".into(), json!(skill));
        program
            .run_call(
                &design,
                "get_skill",
                Some(args),
                &connection(),
                &nobody(),
                &Counts::default(),
            )
            .is_ok_and(|r| r.is_error != Some(true))
    };
    let mut wrong: Vec<String> = Vec::new();
    let mut check =
        |call: &str, said_by: &BTreeSet<String>, how: &str| match call.strip_prefix("get_skill:") {
            Some(skill) if !skills_served(skill) => {
                wrong.push(format!(
                    "{how} the skill {skill}, which is not served, on {said_by:?}"
                ));
            }
            Some(_) => {}
            None if !listed.contains(call) => {
                wrong.push(format!(
                    "{how} {call}, which is not on the list, on {said_by:?}"
                ));
            }
            None => {}
        };
    for (id, said_by) in &offered.noted {
        let (_, call) = id
            .split_once('/')
            .expect("a hint's name is its field and its call");
        check(call, said_by, "the notes name");
    }
    for (call, said_by) in &offered.in_blocks {
        check(call, said_by, "a block offers");
    }
    let reflow2s = reflow2s_names();
    for (tool, sentence) in &offered.sentences {
        for named in tools_named(sentence, &reflow2s, &arguments) {
            if !listed.contains(&named) {
                wrong.push(format!(
                    "{tool}'s hint names {named}, which is not on the list: {sentence}"
                ));
            }
        }
    }
    println!(
        "HINTS served: {} replies, {} names in notes, {} calls offered in blocks, {} sentences",
        offered.replies,
        offered.noted.len(),
        offered.in_blocks.len(),
        offered.sentences.len()
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The captures make the check worth something: replies of many tools offer hints, in notes and in blocks.
    assert!(offered.replies > 500, "{} replies", offered.replies);
    assert!(offered.noted.len() >= 10, "{:?}", offered.noted.keys());
    assert!(
        offered.in_blocks.len() >= 5,
        "{:?}",
        offered.in_blocks.keys()
    );
    assert!(
        offered.sentences.len() >= 100,
        "{} sentences",
        offered.sentences.len()
    );
}
