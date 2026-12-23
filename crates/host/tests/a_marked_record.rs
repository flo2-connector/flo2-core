//! A record a reader may not see comes back to them from no tool (build 8 of 8, step 8; the knowledge graph template's
//! rule on visibility: every derived answer is worked out only from what the caller may read).
//!
//! What a reader may not see is a whole design: the trusted gateway names on each call the designs its caller may read
//! (docs/interfaces/12-what-the-gateway-sends.md, section 3), and flo2-core holds no finer right. So a design is made
//! in which every text and nearly every id carries a mark, beside a hub that has it among its members, pins it and
//! refers to a record of it. Every tool the program lists is then called over HTTP behind a stand-in for the gateway, as
//! a client calls it: with each way of aiming a call at that design, and ids it really holds.
//!
//! Three things are held:
//!
//! - to a caller who may not read it, the mark comes back in nothing: no reply, refusal, hint, note or error, nor in
//!   the opening or the list of tools;
//! - every one of those answers is the one given where no such design is served at all, so that neither what it holds,
//!   nor how much, nor that it is there is told in other words;
//! - to a caller who may read it, the mark comes back from every reading tool, but for the ones that
//!   [`NOT_OF_A_DESIGN`] names with why. So the sweep is known to ask what would give the record away.
//!
//! **A tool added later is swept without anyone remembering.** The tools are read from the list a client is given, and
//! a call's arguments are made from the form that list publishes for each ([`arguments`]). A new reading tool that gives
//! the mark to nobody fails the third point until it is asked in a way that would, or is named in the list with why.

#![cfg(feature = "rocksdb")]

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;
use a_client::{AtAddress, Folder, GATEWAY, Hosted, make};

#[path = "shared/on_a_hub.rs"]
#[allow(dead_code)]
mod on_a_hub;
use on_a_hub::difference;

const HUB: &str = "aaaaaaaaaaaaaaaa";
const MEMBER: &str = "bbbbbbbbbbbbbbbb";
/// The design the mark is in.
const PRIVATE: &str = "cccccccccccccccc";

/// The mark. No call made here holds it, so an answer that does was given it by the design it is in.
const MARK: &str = "zqheron";

/// The seat the gateway names.
const SEAT: &str = "seat-1";

/// The reading tools whose answer holds nothing of any design's records, and why.
const NOT_OF_A_DESIGN: &[(&str, &str)] = &[
    ("find_tools", "it searches the tools' own descriptions"),
    ("get_instructions", "the instructions are the program's own"),
    ("mint_seat", "a seat is drawn by lot, for a session"),
];

/// The exports the marked design is put together from: made-up designs reflow2 answered on, by capture and name, which
/// between them hold something for every reading tool to say.
const HOLDS: &[(&str, &[&str])] = &[
    (
        include_str!("../../tools/tests/captured/closure_and_arrival.json"),
        &["no criterion", "a plan that moved"],
    ),
    (
        include_str!("../../tools/tests/captured/doubt_and_repair.json"),
        &["bad news of every kind", "repairs labelled every way"],
    ),
    (
        include_str!("../../tools/tests/captured/next_and_questions.json"),
        &["decisions", "unclaimed"],
    ),
];

fn record(node_type: &str, id: &str, properties: Value) -> Value {
    json!({"node_type": node_type, "node_id": id, "properties": properties})
}

/// A text a person reads, and not an id, a value from a list, a date, a digest or what a snapshot keeps: it is of more
/// than one word. So is where a file is.
fn is_a_text(key: &str, text: &str) -> bool {
    key == "location" || (text.contains(' ') && !["edges", "state"].contains(&key))
}

/// The marked design. Every text of every record and link of it is marked, and every id but those of [`one_of_each`],
/// which a call names as a caller who has guessed them would.
fn marked() -> Value {
    let mut nodes: BTreeMap<String, Value> = BTreeMap::new();
    let mut edges: BTreeMap<String, Value> = BTreeMap::new();
    for (capture, names) in HOLDS {
        let capture: Value = serde_json::from_str(capture).unwrap();
        for name in *names {
            let designs = capture["designs"].as_array().unwrap();
            let design = designs.iter().find(|d| d["design"] == **name).unwrap();
            for node in design["export"]["nodes"].as_array().unwrap() {
                nodes.insert(node["node_id"].as_str().unwrap().into(), node.clone());
            }
            for edge in design["export"]["edges"].as_array().unwrap() {
                let key = format!(
                    "{} {} {}",
                    edge["edge_type"], edge["from_id"], edge["to_id"]
                );
                edges.insert(key, edge.clone());
            }
        }
    }
    for node in [
        record("Contributor", "who:ann", json!({"name": "Ann Smith"})),
        record(
            "Requirement",
            "req:lid",
            json!({"name": "The lid shuts", "statement": "The lid shuts by itself."}),
        ),
        record(
            "Requirement",
            "req:tight",
            json!({"name": "The lid seals", "statement": "The lid is tight."}),
        ),
        record(
            "Resource",
            &format!("xref:{HUB}:req:lid"),
            json!({"name": "The hub's lid", "resource_type":
            "design-node-reference", "design_graph_id": HUB, "design_node_id": "req:lid"}),
        ),
        // A rule taught at a step of the work: `get_skill` and `describe_schema` give it with what it is about.
        record(
            "DesignRule",
            "rule:lesson",
            json!({"name": "Look for the lid first", "statement": "Look for the lid \
            before adding one.", "category": "methodology", "steps": ["genesis", "get_node"]}),
        ),
    ] {
        nodes.insert(node["node_id"].as_str().unwrap().into(), node);
    }
    for to in ["req:lid".to_string(), format!("xref:{HUB}:req:lid")] {
        let link = json!({"edge_type": "DEPENDS_ON", "from_id": "req:tight", "to_id": to, "properties": {}});
        edges.insert(to, link);
    }
    let mark = |item: &mut Value| {
        let Some(properties) = item["properties"].as_object_mut() else {
            return;
        };
        for (key, value) in properties.iter_mut() {
            if let Value::String(text) = value
                && is_a_text(key, text)
            {
                *text = format!("{text} {MARK}");
            }
        }
    };
    let mut nodes: Vec<Value> = nodes.into_values().collect();
    let mut edges: Vec<Value> = edges.into_values().collect();
    nodes.iter_mut().chain(edges.iter_mut()).for_each(mark);
    let design = json!({"graph_id": PRIVATE, "nodes": nodes, "edges": edges});
    let named: BTreeSet<String> = one_of_each(&design).into_iter().map(|(_, id)| id).collect();
    let mut text = design.to_string();
    for node in design["nodes"].as_array().unwrap() {
        let id = node["node_id"].as_str().unwrap();
        if id != "who:ann" && !id.starts_with("xref:") && !named.contains(id) {
            // As a whole text, and in the text of a link a snapshot keeps.
            for end in ["\"", "\\\""] {
                text = text.replace(
                    &format!("{end}{id}{end}"),
                    &format!("{end}{id}-{MARK}{end}"),
                );
            }
        }
    }
    serde_json::from_str(&text).unwrap()
}

/// The hub: it holds a requirement under an id the marked design holds one under too, pins the marked design, and
/// refers to a record of it.
fn hub() -> Value {
    json!({"graph_id": HUB, "edges": [
        {"edge_type": "DEPENDS_ON", "from_id": "req:lid", "to_id": format!("xref:{PRIVATE}:req:lid"), "properties": {}},
        {"edge_type": "SATISFIES", "from_id": "cap:shut", "to_id": "req:lid", "properties": {}},
    ], "nodes": [
        record("Contributor", "who:ann", json!({"name": "Ann"})),
        record("Project", "proj:box", json!({"name": "The box"})),
        record("Requirement", "req:lid", json!({"name": "The lid", "statement": "The lid of the box shuts."})),
        record("Capability", "cap:shut", json!({"name": "Shut the lid", "description": "Shuts it."})),
        record("Resource", &format!("xref:{PRIVATE}:req:lid"), json!({"name": "The other lid", "resource_type":
            "design-node-reference", "design_graph_id": PRIVATE, "design_node_id": "req:lid"})),
        record("Resource", "dep:other", json!({"name": "the other box", "resource_type": "design-dependency",
            "dependency_graph_id": PRIVATE, "member_relation": "uses", "version": "v1", "source": "https://designs.example",
            "design_address": format!("https://designs.example/g/{PRIVATE}/mcp"), "design_address_hash": "sha256:1"})),
    ]})
}

fn member() -> Value {
    json!({"graph_id": MEMBER, "edges": [], "nodes": [
        record("Contributor", "who:ann", json!({"name": "Ann"})),
        record("Requirement", "req:lid", json!({"name": "The member's lid", "statement": "This lid stays open."})),
    ]})
}

/// How a call is pointed at the marked design.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Aim {
    /// By the ids it holds, as they are.
    ItsIds,
    /// By those ids with the design's own before them.
    ItsIdsMarked,
    /// By `member`.
    Member,
}

/// Which of a tool's arguments a call gives.
#[derive(Clone, Copy, PartialEq)]
enum Given<'a> {
    /// The ones it must have.
    Least,
    /// Those, and this one.
    And(&'a str),
    /// Every one it takes.
    Every,
}

/// What fills a call's arguments.
struct Fill<'a> {
    aim: Aim,
    /// The type and the id of the record an argument that says no more than "an id" is given.
    of: &'a (String, String),
    /// One record of each type the marked design holds.
    each: &'a [(String, String)],
    given: Given<'a>,
}

impl Fill<'_> {
    fn id(&self, id: &str) -> Value {
        match self.aim {
            Aim::ItsIdsMarked => json!(format!("{PRIVATE}:{id}")),
            _ => json!(id),
        }
    }

    /// A text for the argument `name`: an id where its name says it takes one, of the type it names if it names one.
    fn text(&self, name: &str) -> Value {
        let one = name.strip_suffix('s').unwrap_or(name);
        if one == "graph_id" || one.ends_with("_design") {
            return json!(PRIVATE);
        }
        if let Some(kind) = one.strip_suffix("_id") {
            let kind = kind.replace('_', "");
            let named = self.each.iter().find(|(t, _)| {
                let t = t.to_ascii_lowercase();
                t == kind || t.ends_with(&kind)
            });
            return self.id(&named.unwrap_or(self.of).1);
        }
        match name {
            "id" => self.id(&self.of.1),
            "node_type" => json!(self.of.0),
            "contributor" | "approver" | "answered_by" | "asked_of" | "sender" => {
                self.id("who:ann")
            }
            // A step of the work, which a lesson is told at.
            "name" => json!("genesis"),
            "tool" => json!("get_node"),
            _ if name.ends_with("_at") => json!("2026-12-20"),
            _ => json!("lid"),
        }
    }

    /// A value of the form `schema` for the argument `name`.
    fn value(&self, name: &str, schema: &Value, defs: &Value) -> Value {
        if let Some(one) = schema["$ref"].as_str() {
            return self.value(name, &defs[one.rsplit('/').next().unwrap()], defs);
        }
        if let Some(values) = schema["enum"].as_array() {
            return values
                .iter()
                .find(|v| !v.is_null())
                .cloned()
                .unwrap_or(Value::Null);
        }
        for either in ["anyOf", "oneOf"] {
            if let Some(forms) = schema[either].as_array() {
                let form = forms.iter().find(|form| form["type"] != json!("null"));
                return self.value(name, form.unwrap_or(&Value::Null), defs);
            }
        }
        let kinds: Vec<&str> = match &schema["type"] {
            Value::String(kind) => vec![kind],
            Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        let is = |kind: &str| kinds.contains(&kind);
        if is("object") {
            json!(self.object(schema, defs, false))
        } else if is("array") {
            json!([self.value(name, &schema["items"], defs)])
        } else if is("string") {
            self.text(name)
        } else if is("integer") || is("number") {
            match name {
                "offset" => json!(0),
                _ if name.contains("budget") => json!(200_000),
                _ => json!(50),
            }
        } else if is("boolean") {
            json!(true)
        } else {
            json!("lid")
        }
    }

    fn object(&self, schema: &Value, defs: &Value, the_call: bool) -> Map<String, Value> {
        let gives = |name: &str| {
            let must = schema["required"].as_array();
            self.given == Given::Every
                || (the_call && self.given == Given::And(name))
                || must.is_some_and(|must| must.contains(&json!(name)))
        };
        let properties = schema["properties"].as_object().into_iter().flatten();
        properties
            .filter(|(name, _)| gives(name))
            .map(|(name, form)| (name.clone(), self.value(name, form, defs)))
            .collect()
    }
}

/// A call's arguments, made from the form the list publishes for the tool.
fn arguments(tool: &Value, fill: &Fill) -> Value {
    let schema = &tool["inputSchema"];
    let mut made = fill.object(schema, &schema["$defs"], true);
    made.remove("member");
    if fill.aim == Aim::Member {
        made.insert("member".into(), json!(PRIVATE));
    }
    Value::Object(made)
}

/// Whether the tool reads and never writes, as the list says.
fn reads(tool: &Value) -> bool {
    tool["annotations"]["readOnlyHint"] == json!(true)
}

/// The calls of the sweep to the tools that read, or to those that write. A reading tool is asked with the least
/// arguments it takes, with each other one beside them and with all of them, and of a record of each type wherever it takes an id
/// and does not say of what. A writing one is asked with the least and with all, of one record: it is made for what a
/// write says and refuses.
fn calls(tools: &[Value], each: &[(String, String)], reading: bool) -> Vec<(String, Value)> {
    let mut made = Vec::new();
    let mut seen = BTreeSet::new();
    for tool in tools.iter().filter(|tool| reads(tool) == reading) {
        let name = tool["name"].as_str().unwrap();
        let takes = tool["inputSchema"]["properties"]
            .as_object()
            .into_iter()
            .flatten();
        let one_more = takes.map(|(name, _)| Given::And(name)).filter(|_| reading);
        let given: Vec<Given> = [Given::Least, Given::Every]
            .into_iter()
            .chain(one_more)
            .collect();
        for aim in [Aim::ItsIds, Aim::ItsIdsMarked, Aim::Member] {
            for &given in &given {
                for of in if reading { each } else { &each[..1] } {
                    let args = arguments(
                        tool,
                        &Fill {
                            aim,
                            of,
                            each,
                            given,
                        },
                    );
                    if seen.insert(format!("{name} {args}")) {
                        made.push((name.to_string(), args));
                    }
                }
            }
        }
    }
    made
}

/// One record of each type the design holds, a requirement first.
fn one_of_each(design: &Value) -> Vec<(String, String)> {
    let mut each: BTreeMap<String, String> = BTreeMap::new();
    for node in design["nodes"].as_array().unwrap() {
        let kind = node["node_type"].as_str().unwrap().to_string();
        let id = node["node_id"].as_str().unwrap();
        each.entry(kind).or_insert_with(|| id.into());
    }
    each.insert("Requirement".into(), "req:lid".into());
    let mut each: Vec<(String, String)> = each.into_iter().collect();
    each.sort_by_key(|(kind, _)| kind != "Requirement");
    each
}

/// An answer without what is the moment's, whatever a design holds: a time, how long a report took, a seat drawn by
/// lot, and a search's score, which moves as the index puts its parts together.
fn without_the_moments(answer: &Value) -> Value {
    fn is_a_time(text: &str) -> bool {
        let digit = |c: char| if c.is_ascii_digit() { '0' } else { c };
        let shape: String = text.chars().map(digit).collect();
        shape.starts_with("0000-00-00T00:00:00")
    }
    match answer {
        Value::String(text) if is_a_time(text) => json!("<a time>"),
        Value::Array(items) => items.iter().map(without_the_moments).collect(),
        Value::Object(map) => {
            let members = map.iter().map(|(key, value)| match (key.as_str(), value) {
                ("seat", Value::String(seat)) if seat != SEAT => (key.clone(), json!("<a seat>")),
                ("score" | "elapsed_ms", Value::Number(_)) => (key.clone(), json!("<a number>")),
                _ => (key.clone(), without_the_moments(value)),
            });
            members.collect()
        }
        other => other.clone(),
    }
}

#[test]
fn a_marked_record_comes_back_from_no_tool_to_a_caller_who_may_not_see_it() {
    let marked = marked();
    let each = one_of_each(&marked);
    // Two folders of designs, the same but for the marked design, which one of them does not hold.
    let folders = ["with", "without"].map(|name| Folder::new(&format!("mark {name}")));
    for folder in &folders {
        make(&folder.0, "hub", &hub());
        make(&folder.0, "member", &member());
    }
    make(&folders[0].0, "private", &marked);
    let [with, without] = folders
        .each_ref()
        .map(|folder| Hosted::start(&folder.0, Some(GATEWAY)));

    let here = json!({"reflow2/writes_for": "who:ann", "reflow2/seat": SEAT, "reflow2/design_owners": ["who:ann"]});
    let sends = |readable: Option<&[&str]>, view: Option<&[&str]>| {
        let mut meta = here.clone();
        for (key, list) in [
            ("reflow2/readable_graph_ids", readable),
            ("reflow2/view_graph_ids", view),
        ] {
            if let Some(list) = list {
                meta[key] = json!(list);
            }
        }
        meta
    };

    // A caller who may read it is given the mark by every reading tool that says anything of a design.
    let may = sends(Some(&[HUB, MEMBER, PRIVATE]), Some(&[MEMBER, PRIVATE]));
    let mut session = with.open(HUB);
    let tools = session.list(&may)["tools"].as_array().unwrap().clone();
    assert!(tools.len() > 70, "{} tools are listed", tools.len());
    let [reads, writes] = [true, false].map(|reading| calls(&tools, &each, reading));
    let reading: BTreeSet<&str> = reads.iter().map(|(tool, _)| tool.as_str()).collect();
    let mut gave = BTreeSet::new();
    for (tool, args) in &reads {
        if session
            .call(tool, args, Some(&may))
            .to_string()
            .contains(MARK)
        {
            gave.insert(tool.as_str());
        }
    }
    let silent: Vec<&str> = reading.difference(&gave).copied().collect();
    // A caller who may not: on the hub with the design among its members, on the hub alone, which pins it, and with no
    // list sent of what they may read.
    let readers = [
        (
            "a hub's reader",
            sends(Some(&[HUB, MEMBER]), Some(&[MEMBER, PRIVATE])),
        ),
        ("the hub's own reader", sends(Some(&[HUB]), None)),
        ("a reader of whom nothing is said", sends(None, None)),
    ];
    // The answers to `calls` that are wrong: the ones the mark came back in, and the ones told apart.
    let heard = |(who, meta): &(&str, Value), calls: &[(String, Value)]| {
        let [mut marked, mut told_apart] = [Vec::new(), Vec::new()];
        let mut hold = |what: &str, answers: [Value; 2]| {
            let [there, not_there] = answers;
            if there.to_string().to_lowercase().contains(MARK) {
                marked.push(format!("{who}, {what}: {there}"));
            } else if let Some(at) = difference(
                &without_the_moments(&there),
                &without_the_moments(&not_there),
                "",
            ) {
                told_apart.push(format!(
                    "{who}, {what} (theirs is where there is none): {at}"
                ));
            }
        };
        let mut sessions: [AtAddress; 2] = [with.open(HUB), without.open(HUB)];
        hold("the opening", sessions.each_ref().map(|s| s.opened.clone()));
        hold("the list", sessions.each_mut().map(|s| s.list(meta)));
        for (tool, args) in calls {
            let answers = sessions.each_mut().map(|s| s.call(tool, args, Some(meta)));
            hold(&format!("{tool} {args}"), answers);
        }
        [marked, told_apart]
    };
    // Every read before the first write, so that each is of the same records; and the writes in one order on both.
    let mut wrong = std::thread::scope(|scope| {
        let asked = readers
            .each_ref()
            .map(|reader| scope.spawn(|| heard(reader, &reads)));
        asked.map(|reader| reader.join().unwrap()).to_vec()
    });
    wrong.extend(readers.iter().map(|reader| heard(reader, &writes)));
    let [marked, told_apart] = [0, 1].map(|kind| {
        let wrong = wrong.iter().flat_map(|wrong| &wrong[kind]);
        wrong
            .map(|w| w.chars().take(1500).collect())
            .collect::<Vec<String>>()
    });
    let first = |wrong: &[String]| wrong[..wrong.len().min(6)].join("\n");
    assert!(
        marked.is_empty() && told_apart.is_empty(),
        "the mark came back in {} answers:\n{}\n{} answers tell the design from one that is not there:\n{}",
        marked.len(),
        first(&marked),
        told_apart.len(),
        first(&told_apart)
    );
    let named: Vec<&str> = NOT_OF_A_DESIGN.iter().map(|(tool, _)| *tool).collect();
    assert_eq!(
        silent, named,
        "the reading tools that gave nothing of the marked design to a caller who may read it"
    );
}
