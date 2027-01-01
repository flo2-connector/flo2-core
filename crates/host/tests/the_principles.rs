//! The twelve principles accepted from reflow2, each with a check that fails when it is broken, and two rules of the
//! knowledge graph template (build 8 of 8, step 8). docs/checks.md, section 2, "The twelve principles", names the check
//! of each and where it is; the first test here holds that the table is whole and that every test it names is there.
//!
//! Here are the checks that nothing else held whole. Each drives the program's call path as a client's call does, on a
//! made-up design in memory, behind the trusted gateway, which names the person each call is for:
//!
//! - whether a requirement is delivered is worked out, and no call can say it;
//! - a file is followed to the need it serves, and a break on the way is named;
//! - a requirement says whether it was stated, split from another or brought in by a decision, and from where;
//! - every tool that writes keeps no hidden character, and says what it took out;
//! - a shared name joins no two records, in one design or in two, and what does join them is a link that says why and is
//!   undone;
//! - two sources of one statement are both kept, and an acceptance names who gave it.
//!
//! The third rule of the template, that a record a reader may not see comes back from no tool, is `a_marked_record.rs`;
//! the fourth, that the key reads are answered the same after a restore, is `the_key_reads.rs`. Three more have their test since
//! 2027-01-01, each in a file of its own that the table names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use callpath::session::{CallFacts, Counts, Established, Named, WayOfRunning};
use callpath::{OpenDesign, Program};
use serde_json::{Value, json};
use store::{OpenMode, Place, Store};

#[path = "shared/on_a_hub.rs"]
#[allow(dead_code)]
mod on_a_hub;
use on_a_hub::{Folder, HUB, args, called, connection, facts};

#[path = "../../tools/tests/shared/captures.rs"]
#[allow(dead_code)]
mod captures;

// ---- the table ------------------------------------------------------------------------------------------------------

/// The principles, by the id each is held under in the design.
const PRINCIPLES: [&str; 12] = [
    "req:a-change-record-carries-why-it-happened-in-the-same-act",
    "req:a-default-must-not-assert-what-nobody-chose",
    "req:a-repair-suggestion-never-proposes-fabricating-a-relationship",
    "req:a-requirement-knows-where-it-came-from",
    "req:a-state-the-design-deliberately-chose-is-not-reported-as-a-defect",
    "req:as-designed-against-as-built-divergence-is-detectable",
    "req:every-artifact-traces-to-the-intent-it-serves",
    "req:one-program-holds-several-designs-and-a-session-says-which-one-it-works-on",
    "req:text-from-outside-is-neutralised-at-the-boundary-and-the-neutralisation-is-reported",
    "req:the-agent-never-authors-what-requires-accountable-sign-off",
    "req:the-user-never-needs-systems-engineering",
    "req:whether-intent-has-been-delivered-is-computed-never-asserted",
];

/// The principles whose check is not a test of this repository, and the words that say what it is instead.
const NO_TEST: [(&str, &str); 2] = [
    (
        "req:a-default-must-not-assert-what-nobody-chose",
        "Set aside until flo2-core is accepted",
    ),
    (
        "req:the-user-never-needs-systems-engineering",
        "A trial with a stand-in for the person",
    ),
];

#[test]
fn each_principle_has_its_check_and_every_test_the_table_names_is_there() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("docs/checks.md")).unwrap();
    let (_, section) = text
        .split_once("\n### The twelve principles\n")
        .expect("the section");
    let section = section.split("\n## ").next().unwrap();
    let (principles, template) = section
        .split_once("\n**Seven rules of the knowledge graph template")
        .unwrap();
    // The tests a line names, each as `<file>::<test>`.
    let tests = |line: &str| -> Vec<(String, String)> {
        let named = line.split('`').skip(1).step_by(2);
        let named = named.filter_map(|words| words.split_once(".rs::"));
        named
            .map(|(file, test)| (format!("{file}.rs"), test.to_string()))
            .collect()
    };
    let mut rows: BTreeMap<String, String> = BTreeMap::new();
    for line in principles
        .lines()
        .filter(|line| line.starts_with("| `req:"))
    {
        let id = line.split('`').nth(1).unwrap();
        assert!(
            rows.insert(id.into(), line.into()).is_none(),
            "{id} has two rows"
        );
    }
    let named: Vec<&str> = rows.keys().map(String::as_str).collect();
    assert_eq!(named, PRINCIPLES, "one row for each principle");
    let without: Vec<&str> = rows
        .iter()
        .filter(|(_, row)| tests(row).is_empty())
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(
        without,
        NO_TEST.map(|(id, _)| id),
        "the principles with no test named"
    );
    for (id, words) in NO_TEST {
        assert!(
            rows[id].contains(words),
            "{id} says what its check is: {}",
            rows[id]
        );
    }
    let of_the_template = tests(template);
    assert_eq!(of_the_template.len(), 7, "{of_the_template:?}");
    let mut missing = Vec::new();
    for (file, test) in tests(principles).into_iter().chain(of_the_template) {
        let source = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
        let is_a_test = source.split("#[test]").skip(1).any(|rest| {
            let first = rest
                .lines()
                .find(|line| line.trim_start().starts_with("fn "));
            first.is_some_and(|line| line.trim_start().starts_with(&format!("fn {test}(")))
        });
        if !is_a_test {
            missing.push(format!("{file}::{test}"));
        }
    }
    assert!(
        missing.is_empty(),
        "named in the table and not there: {missing:#?}"
    );
}

// ---- the program, as a client's call reaches it -----------------------------------------------------------------------

const DESIGN: &str = "0123456789abcdef";

/// The mill: a design in memory, and the program that answers on it.
struct Mill {
    program: Program,
    design: OpenDesign,
    counts: Counts,
}

impl Mill {
    /// A design that holds a project and two people, and nothing else.
    fn new() -> Self {
        let program = Program::new(callpath::VERSION).expect("the call path");
        let nodes = json!([
            {"node_type": "Project", "node_id": "proj:mill", "properties": {"name": "The mill"}},
            {"node_type": "Contributor", "node_id": "who:ann", "properties": {"name": "Ann"}},
            {"node_type": "Contributor", "node_id": "who:bo", "properties": {"name": "Bo"}},
        ]);
        let document = json!({"graph_id": DESIGN, "nodes": nodes, "edges": []});
        let design = on_a_hub::in_memory(&program, &document);
        Self {
            program,
            design,
            counts: Counts::default(),
        }
    }

    /// A call made for `who`, as the gateway names them: its answer, or the words it was refused in.
    fn answer(&self, who: &str, tool: &str, given: Value) -> Result<Value, String> {
        let gateway = "flo2.io".to_string();
        let way = WayOfRunning::Hosted {
            gateway: Some(gateway.clone()),
        };
        let facts = CallFacts {
            writes_for: Named {
                id: Some(who.into()),
                established: Established::Gateway(gateway),
            },
            ..CallFacts::nobody_named()
        };
        let connection = connection(way);
        let answer = self.program.run_call(
            &self.design,
            tool,
            args(&given),
            &connection,
            &facts,
            &self.counts,
        );
        self.design.search().wait_confirmed().unwrap();
        let answer =
            serde_json::to_value(answer.map_err(|refused| refused.message.to_string())?).unwrap();
        if answer["isError"] == json!(true) {
            return Err(answer["content"][0]["text"].as_str().unwrap().into());
        }
        Ok(answer["structuredContent"].clone())
    }

    /// The same, for Ann, of a call that is not refused.
    fn call(&self, tool: &str, given: Value) -> Value {
        self.call_for("who:ann", tool, given)
    }

    fn call_for(&self, who: &str, tool: &str, given: Value) -> Value {
        let said = given.to_string();
        self.answer(who, tool, given)
            .unwrap_or_else(|why| panic!("{tool} {said} was refused: {why}"))
    }

    /// The gaps found now, each by its kind, with the records it names.
    fn gaps(&self) -> BTreeSet<(String, String)> {
        let found = self.call("detect_gaps", json!({"budget_chars": 1_000_000}));
        let mut gaps = BTreeSet::new();
        for gap in found["items"].as_array().unwrap() {
            for id in gap["affected_ids"].as_array().unwrap() {
                gaps.insert((
                    gap["gap_source"].as_str().unwrap().into(),
                    id.as_str().unwrap().into(),
                ));
            }
        }
        gaps
    }

    /// A record as it is read, and each link of it: the link's type, the record at its other end, its properties.
    fn read(&self, id: &str) -> (Value, Vec<(String, String, Value)>) {
        let read = self.call("get_node", json!({"id": id, "include_edges": true}));
        assert!(read["node"].is_object(), "there is no {id}: {read}");
        let links = read["edges"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|link| {
                let text = |v: &Value| v.as_str().unwrap().to_string();
                (
                    text(&link["edge_type"]),
                    text(&link["other"]["node_id"]),
                    link["properties"].clone(),
                )
            });
        (read["node"]["properties"].clone(), links.collect())
    }
}

// ---- the principles ---------------------------------------------------------------------------------------------------

/// Whether a requirement is delivered is worked out from what the design holds: a capability that satisfies it, built, and
/// a check of it that passes. No call says it: a status of the requirement or of the capability, and a property of that
/// name, are each a claim, and leave the answer as it was. A check that no longer passes takes it back. A link that does
/// not say how much of the need it covers is not read as all of it (the owner's word of 2026-12-23): the need is not
/// delivered until somebody says so, and what was not shown is said beside it when it is.
#[test]
fn whether_a_requirement_is_delivered_is_worked_out_and_no_call_can_say_it() {
    let mill = Mill::new();
    mill.call(
        "add_requirement",
        json!({"id": "req:flour", "name": "The mill grinds flour", "statement": "The mill grinds a sack an hour.",
               "status": "accepted", "approver": "who:ann"}),
    );
    mill.call(
        "add_epoch",
        json!({"id": "epoch:one", "name": "One", "epoch_type": "milestone",
        "sequence": 1, "status": "planned"}),
    );
    mill.call(
        "plan_epoch",
        json!({"id": "epoch:one", "steps": [{"item_id": "req:flour"}]}),
    );
    // The three reports a client reads it in.
    let delivered = || {
        let arrival = mill.call("arrival_delta", json!({"target_id": "epoch:one"}));
        let closure = mill.call("closure_report", json!({}));
        let traced = closure["legs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|leg| leg["leg"] == "traceability")
            .unwrap()
            .clone();
        let report = mill.call("graph_report", json!({"format": "json"}));
        let said = [
            arrival["items"][0]["outcome"] == json!("delivered"),
            traced["closed"] == json!(1),
            report["delivery"]["delivered"] == json!(1),
        ];
        assert!(
            said.iter().all(|one| *one == said[0]),
            "the reports agree: {said:?}"
        );
        said[0]
    };
    assert!(!delivered(), "nothing serves it");
    let claims = [
        (
            "set_requirement_status",
            json!({"requirement_id": "req:flour", "status": "met", "approver": "who:ann"}),
        ),
        (
            "create_node",
            json!({"node_type": "Requirement", "id": "req:flour",
            "props": {"delivered": true, "outcome": "delivered", "delivery": "model"}}),
        ),
        (
            "add_capability",
            json!({"id": "cap:grind", "name": "Grind grain", "description": "Grinds grain to flour.",
            "satisfies": "req:flour", "status": "realized"}),
        ),
        (
            "set_capability_status",
            json!({"capability_id": "cap:grind", "status": "verified"}),
        ),
    ];
    for (tool, claim) in claims {
        mill.call(tool, claim);
        assert!(!delivered(), "{tool} says it, and nothing shows it");
    }
    // What shows it.
    mill.call(
        "link_artifact",
        json!({"artifact_id": "art:stones", "target_id": "cap:grind", "name": "stones.dwg", "description": "The stones.",
               "location": "stones.dwg", "checksum": "sha256:aa"}),
    );
    assert!(!delivered(), "built, and not checked");
    mill.call(
        "add_verification",
        json!({"id": "ver:sack", "name": "A sack an hour", "description": "Weigh an hour's flour.", "method": "test",
               "verifies": [{"target_id": "cap:grind"}], "status": "passing"}),
    );
    assert!(!delivered(), "nobody has said that this is all of it");
    let standing = |tool: &str, args: Value| mill.call(tool, args)["delivery_standing"].clone();
    for (tool, args) in [
        ("arrival_delta", json!({"target_id": "epoch:one"})),
        ("closure_report", json!({})),
        ("detect_gaps", json!({})),
        ("graph_report", json!({})),
        ("loop_status", json!({})),
    ] {
        let said = standing(tool, args);
        assert_eq!(said["not_said"]["count"], 1, "{tool}: {said}");
        let asked = &said["not_said"]["items"][0];
        assert_eq!(asked["requirement_id"], "req:flour", "{tool}: {said}");
        assert_eq!(
            asked["satisfied_by"][0]["id"], "cap:grind",
            "{tool}: {said}"
        );
    }
    // Said by the person, on the link, which keeps whatever else it holds.
    let cover = |coverage: &str| {
        mill.call(
            "draw_edges",
            json!({"edges": [{"tool": "satisfies",
                "arguments": {"from_id": "cap:grind", "to_id": "req:flour", "coverage": coverage}}]}),
        );
    };
    cover("partial");
    assert!(!delivered(), "a part is not the whole");
    cover("full");
    assert!(delivered(), "built, its check passes, and it is all of it");
    mill.call(
        "set_verification_status",
        json!({"verification_id": "ver:sack", "status": "passing", "does_not_show": "Wet grain was not tried."}),
    );
    assert!(delivered());
    let said = standing("arrival_delta", json!({"target_id": "epoch:one"}));
    let less = &said["checks_that_show_less"]["items"][0];
    assert_eq!(less["does_not_show"], "Wet grain was not tried.", "{said}");
    assert_eq!(less["requirement_ids"], json!(["req:flour"]), "{said}");
    mill.call(
        "set_verification_status",
        json!({"verification_id": "ver:sack", "status": "failing"}),
    );
    assert!(
        !delivered(),
        "its check no longer passes, whatever the statuses say"
    );
    let (read, _) = mill.read("req:flour");
    assert_eq!(read["status"], "met", "the claim is kept as what was said");
}

/// From a file to the function it builds, to the need that function meets, to the module and the check of it: followed
/// from either end, the thread is whole. Each link of it taken away is named as a gap by its own name, and a file that
/// serves nothing is counted as a defect until it is linked.
#[test]
fn a_file_is_followed_to_the_need_it_serves_and_a_break_on_the_way_is_named() {
    let mill = Mill::new();
    mill.call(
        "create_nodes",
        json!({"nodes": [
            {"node_type": "Requirement", "id": "req:flour", "props": {"name": "The mill grinds flour",
                "statement": "The mill grinds a sack an hour."}},
            {"node_type": "Capability", "id": "cap:grind", "props": {"name": "Grind grain", "description": "Grinds it.",
                "status": "realized"}},
            {"node_type": "Component", "id": "cmp:stones", "props": {"name": "The stones", "purpose": "They grind."}},
            {"node_type": "Verification", "id": "ver:sack", "props": {"name": "A sack an hour", "method": "test",
                "description": "Weigh an hour's flour.", "status": "passing"}},
            {"node_type": "Artifact", "id": "art:stones", "props": {"name": "stones.dwg", "artifact_type": "drawing",
                "location": "stones.dwg"}},
        ]}),
    );
    // Each link of the thread, and the gap its loss is found as.
    let thread = [
        (
            "REALIZES",
            "art:stones",
            "cap:grind",
            ("unrealized_capability", "cap:grind"),
        ),
        (
            "SATISFIES",
            "cap:grind",
            "req:flour",
            ("unmotivated_capability", "cap:grind"),
        ),
        (
            "ALLOCATED_TO",
            "cap:grind",
            "cmp:stones",
            ("unallocated_capability", "cap:grind"),
        ),
        (
            "VERIFIES",
            "ver:sack",
            "cap:grind",
            ("unverified_capability", "cap:grind"),
        ),
    ];
    let link = |(kind, from, to): (&str, &str, &str)| json!({"edge_type": kind, "from_id": from, "to_id": to});
    for (kind, from, to, _) in thread {
        mill.call("create_edge", link((kind, from, to)));
    }
    let whole: BTreeSet<&str> = [
        "art:stones",
        "cap:grind",
        "req:flour",
        "cmp:stones",
        "ver:sack",
    ]
    .into();
    for end in ["art:stones", "req:flour"] {
        let reached = mill.call("propagate_from", json!({"seed_ids": [end], "full": true}));
        let reached = reached["impacted"].as_array().unwrap().iter();
        let mut reached: BTreeSet<&str> = reached
            .map(|row| row["node_id"].as_str().unwrap())
            .collect();
        reached.insert(end);
        assert!(reached.is_superset(&whole), "from {end}: {reached:?}");
    }
    for (kind, from, to, (gap, named)) in thread {
        let gap = (gap.to_string(), named.to_string());
        assert!(
            !mill.gaps().contains(&gap),
            "{gap:?} while the thread is whole"
        );
        mill.call("delete_edge", link((kind, from, to)));
        assert!(
            mill.gaps().contains(&gap),
            "{kind} is gone: {:?}",
            mill.gaps()
        );
        mill.call("create_edge", link((kind, from, to)));
    }
    let defects = || {
        mill.call("loop_status", json!({}))["structural_defects"]
            .as_u64()
            .unwrap()
    };
    let before = defects();
    // Its author is written beside it, as on every write for a person who is named. reflow2 0.105.0 counts that link as
    // one that says what a file is for; here it does not count (the owner's word of 2026-12-23).
    mill.call(
        "add_artifact",
        json!({"id": "art:lone", "name": "lone.dwg", "artifact_type": "drawing", "location": "lone.dwg"}),
    );
    let (_, links) = mill.read("art:lone");
    let links: Vec<(&str, &str)> = links
        .iter()
        .map(|(t, to, _)| (t.as_str(), to.as_str()))
        .collect();
    assert_eq!(links, [("AUTHORED_BY", "who:ann")]);
    assert_eq!(defects(), before + 1, "a file that serves nothing");
    mill.call(
        "realizes",
        json!({"artifact_id": "art:lone", "target_id": "cap:grind"}),
    );
    assert_eq!(defects(), before);
}

/// A requirement stated by a person, one split from another, and one a decision brought in are told apart where a
/// requirement is read, alone or in a list, and the last two lead to what they came from. A piece says it is one from the
/// link alone, with nothing more asked of the caller.
#[test]
fn a_requirement_says_whether_it_was_stated_split_from_another_or_brought_in_by_a_decision() {
    let mill = Mill::new();
    for (id, name) in [
        ("req:flour", "The mill grinds flour"),
        ("req:fine", "The flour is fine"),
        ("req:brake", "The sails stop"),
    ] {
        mill.call(
            "add_requirement",
            json!({"id": id, "name": name, "statement": format!("{name}, every day.")}),
        );
    }
    mill.call(
        "add_decision",
        json!({"id": "dec:wind", "name": "Wind drives the mill", "decision": "The mill is driven by sails.",
               "no_relation_note": "Nothing else is decided."}),
    );
    mill.call(
        "draw_edges",
        json!({"edges": [{"tool": "decomposes", "arguments": {"from_id": "req:fine", "to_id": "req:flour"}}]}),
    );
    mill.call(
        "set_requirement_lineage",
        json!({"requirement_id": "req:brake", "lineage": "derived"}),
    );
    mill.call(
        "governed_by",
        json!({"from_id": "req:brake", "to_id": "dec:wind"}),
    );
    let listed = mill.call("scan_nodes", json!({"node_type": "Requirement"}));
    for (id, lineage, from) in [
        ("req:flour", "original", None),
        ("req:fine", "decomposed", Some(("DECOMPOSES", "req:flour"))),
        ("req:brake", "derived", Some(("GOVERNED_BY", "dec:wind"))),
    ] {
        let (read, links) = mill.read(id);
        assert_eq!(read["lineage"], lineage, "{id}");
        let listed = listed["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["node_id"] == id)
            .unwrap();
        assert_eq!(listed["properties"]["lineage"], lineage, "{id} in a list");
        if let Some((kind, source)) = from {
            assert!(
                links
                    .iter()
                    .any(|(k, other, _)| (k.as_str(), other.as_str()) == (kind, source)),
                "{id}: {links:?}"
            );
        }
    }
}

/// Split with the names a person would use, the child is the piece and the parent the whole (the owner's word of
/// 2026-12-23): reflow2 0.105.0 records the two the other way round, and marks the whole as split from its piece.
#[test]
fn a_requirement_split_by_the_names_child_and_parent_is_split_that_way_round() {
    let mill = Mill::new();
    for (id, name) in [
        ("req:flour", "The mill grinds flour"),
        ("req:fine", "The flour is fine"),
    ] {
        mill.call(
            "add_requirement",
            json!({"id": id, "name": name, "statement": format!("{name}, every day.")}),
        );
    }
    mill.call(
        "draw_edges",
        json!({"edges": [{"tool": "decomposes", "arguments": {"child_id": "req:fine", "parent_id": "req:flour"}}]}),
    );
    let (piece, links) = mill.read("req:fine");
    assert_eq!(piece["lineage"], "decomposed");
    let up = ("DECOMPOSES", "req:flour");
    assert!(
        links
            .iter()
            .any(|(kind, other, _)| (kind.as_str(), other.as_str()) == up),
        "{links:?}"
    );
    assert_eq!(mill.read("req:flour").0["lineage"], "original");
}

/// A hidden character, which a person does not see and a machine reads.
const HIDDEN: char = '\u{200B}';

/// The tools that write and take no text of a person's own: ids, values from a list, numbers, dates, digests and the
/// places of files.
const TAKES_NO_TEXT: &[&str] = &[
    "authored_by",
    "delete_edge",
    "delete_node",
    "realizes",
    "reconcile_artifacts",
    "reconcile_verification",
    "release_claim",
    "release_includes_all",
    "set_capability_status",
    "set_closure_criterion",
    "set_quality_target",
    "set_requirement_lineage",
    "set_requirement_status",
];

/// The tools that take a text, of which each captured call that was answered holds a word at most: a call for each, on a
/// design that holds the function `cap:grind`.
fn calls_with_a_text() -> Vec<(&'static str, Value)> {
    vec![(
        "link_artifact",
        json!({"artifact_id": "art:stones", "target_id": "cap:grind", "name": "The stones", "location": "stones.dwg",
               "description": "How the stones are cut.", "checksum": "sha256:aa"}),
    )]
}

/// `value` with a hidden character put into every text of more than one word in it; how many were.
fn hide(value: &mut Value) -> usize {
    match value {
        Value::String(text) => match text.find(' ') {
            Some(at) if !text.starts_with(' ') => {
                text.insert(at, HIDDEN);
                1
            }
            _ => 0,
        },
        Value::Array(items) => items.iter_mut().map(hide).sum(),
        Value::Object(map) => map.values_mut().map(hide).sum(),
        _ => 0,
    }
}

/// Every tool on the served list that writes, but `import_graph`, is sent a call reflow2 0.105.0 answered, with a hidden
/// character in each text of it: none is stored, and the reply says that they were taken out and from where. A tool added
/// later is under it as soon as a call of it is captured, and fails until one is.
///
/// `import_graph` takes them out as it reads its document, and its reply says which records and links held them (the
/// owner's word of 2026-12-23). reflow2 0.105.0 stores a document as it was given and reports what it holds.
#[test]
fn every_tool_that_writes_keeps_no_hidden_character_and_says_what_it_took_out() {
    let program = Program::new(callpath::VERSION).expect("the call path");
    let own = connection(WayOfRunning::OwnMachine);
    let nobody = CallFacts::nobody_named();
    let ask = |design: &OpenDesign, tool: &str, given: &Value| {
        let answer = program.run_call(design, tool, args(given), &own, &nobody, &Counts::default());
        design.search().wait_confirmed().unwrap();
        answer
            .ok()
            .map(|answer| serde_json::to_value(answer).unwrap())
    };
    let answered =
        |answer: &Option<Value>| answer.as_ref().is_some_and(|a| a["isError"] != json!(true));
    let held = |design: &OpenDesign| {
        ask(design, "export_graph", &json!({})).unwrap()["structuredContent"].to_string()
    };
    let empty = || {
        let store =
            Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew).unwrap();
        callpath::put_together(
            &Place::Memory,
            store,
            Some((DESIGN.into(), "a design".into())),
        )
        .unwrap()
    };

    let listed = serde_json::to_value(program.list_tools()).unwrap();
    let writing = listed["tools"].as_array().unwrap().iter();
    let writing = writing.filter(|tool| tool["annotations"]["readOnlyHint"] != json!(true));
    let mut left: BTreeSet<String> = writing
        .map(|tool| tool["name"].as_str().unwrap().into())
        .collect();
    assert!(left.remove("import_graph"), "{left:?}");
    assert!(left.len() > 40, "{} tools write", left.len());
    let sent = |design: &OpenDesign, tool: &str, given: &Value| -> bool {
        let answer = ask(design, tool, given);
        if !answered(&answer) {
            return false;
        }
        let answer = answer.unwrap()["structuredContent"].clone();
        let taken_out = &answer["sanitized"];
        assert!(
            taken_out["stripped"]["hidden_formatting"].as_u64() > Some(0),
            "{tool} {given}: {answer}"
        );
        assert!(
            !taken_out["fields"].as_array().unwrap().is_empty(),
            "{tool}: {taken_out}"
        );
        assert!(!held(design).contains(HIDDEN), "{tool} stored one: {given}");
        true
    };
    for (tool, mut given) in calls_with_a_text() {
        let design = empty();
        let function = json!({"id": "cap:grind", "name": "Grind grain", "description": "Grinds grain to flour."});
        ask(&design, "add_capability", &function);
        assert!(
            hide(&mut given) > 0 && sent(&design, tool, &given),
            "{tool} was refused"
        );
        assert!(left.remove(tool), "{tool} writes");
    }
    'designs: for captured in captures::all() {
        let waits = |call: &captures::Call| {
            let answered = call.call.get("reply").is_some()
                || (call.call["result"].is_object()
                    && call.call["result"]["isError"] != json!(true));
            let mut given = call.call["args"].clone();
            answered
                && left.contains(call.call["tool"].as_str().unwrap())
                && !given.to_string().contains("\"<")
                && hide(&mut given) > 0
        };
        if captured.read_only || !captured.calls.iter().any(waits) {
            continue;
        }
        let design = match &captured.export {
            Some(export) => on_a_hub::in_memory(&program, &{
                let mut document = export.clone();
                document["graph_id"] = json!(DESIGN);
                document
            }),
            None => empty(),
        };
        for call in &captured.calls {
            for (tool, given) in &call.before {
                ask(&design, tool, given);
            }
            let tool = call.call["tool"].as_str().unwrap();
            let mut given = call.call["args"].clone();
            if !left.contains(tool) || hide(&mut given) == 0 {
                ask(&design, tool, &call.call["args"]);
                continue;
            }
            if !sent(&design, tool, &given) {
                continue;
            }
            left.remove(tool);
            if left.len() == TAKES_NO_TEXT.len() {
                break 'designs;
            }
        }
    }
    let left: Vec<&str> = left.iter().map(String::as_str).collect();
    assert_eq!(
        left, TAKES_NO_TEXT,
        "the tools that write and were sent no text"
    );

    let design = empty();
    let document = json!({"nodes": [{"node_type": "Requirement", "node_id": "req:lid",
        "properties": {"name": format!("The{HIDDEN} lid"), "statement": "The lid shuts."}}]});
    let answer =
        ask(&design, "import_graph", &json!({"document": document})).unwrap()["structuredContent"]
            .clone();
    assert!(!held(&design).contains(HIDDEN), "an import stored one");
    let taken_out = &answer["hidden_characters"];
    assert_eq!(
        taken_out["fields"],
        json!(["node req:lid.name"]),
        "{answer}"
    );
    assert_eq!(
        taken_out["found"]["hidden_formatting"],
        json!(1),
        "{answer}"
    );
}

// ---- two rules of the knowledge graph template --------------------------------------------------------------------------

/// The template's rule on identity: a shared name joins nothing. In one design, two records of one name stay two whichever
/// way the second comes in, by a tool or by an import, each under the id it came with, with no link between them that
/// nobody drew; and so do two designs' records of one name, and of one id, where a hub reads both. What joins them is a link a
/// person drew: it says who, why, and that it is not settled, and once it is taken away both records are as they were.
#[test]
fn a_shared_name_joins_no_two_records_and_the_link_that_does_says_who_and_why_and_is_undone() {
    let brake = "The sails of the mill stop within one minute of the lever being pulled down by the miller.";
    let mill = Mill::new();
    let requirement =
        |id: &str| json!({"id": id, "name": "The sails have a brake", "statement": brake});
    mill.call("add_requirement", requirement("req:brake"));
    let refused = mill
        .answer("who:bo", "add_requirement", requirement("req:stop"))
        .unwrap_err();
    assert!(refused.contains("nothing was merged for you"), "{refused}");
    let mut judged = requirement("req:stop");
    judged["distinct_from"] = json!(["req:brake"]);
    mill.call_for("who:bo", "add_requirement", judged);
    let brought = json!({"nodes": [{"node_type": "Requirement", "node_id": "req:halt",
        "properties": {"name": "The sails have a brake", "statement": brake}}]});
    mill.call_for("who:bo", "import_graph", json!({"document": brought}));
    let review = ["DUPLICATES", "EVOLVES_INTO", "OBSOLETES", "DEPENDS_ON"];
    for id in ["req:brake", "req:stop", "req:halt"] {
        let (read, links) = mill.read(id);
        assert_eq!(read["statement"], brake, "{id}");
        assert!(
            !links
                .iter()
                .any(|(kind, _, _)| review.contains(&kind.as_str())),
            "{id}: {links:?}"
        );
    }

    // Over a hub: the same name and the same id, in two designs.
    let other = "bbbbbbbbbbbbbbbb";
    let design = |id: &str, statement: &str| {
        let nodes = json!([
            {"node_type": "Contributor", "node_id": "who:ann", "properties": {"name": "Ann"}},
            {"node_type": "Requirement", "node_id": "req:brake",
             "properties": {"name": "The sails have a brake", "statement": statement}},
        ]);
        json!({"graph_id": id, "nodes": nodes, "edges": []})
    };
    let designs =
        json!({"hub": design(HUB, brake), "other": design(other, "The brake is of oak.")});
    let folder = Folder::of(&mill.program, &designs, &Value::Null);
    let way = WayOfRunning::Hosted {
        gateway: Some("flo2.io".into()),
    };
    let connection = connection(way);
    let meta = json!({"reflow2/writes_for": "who:ann", "reflow2/readable_graph_ids": [HUB, other],
                      "reflow2/view_graph_ids": [other]});
    let facts = facts(&folder, "gateway", &meta);
    let on_the_hub = |tool: &str, given: Value| {
        let (answer, _) = called(
            &mill.program,
            &folder,
            tool,
            &given,
            &connection,
            &facts,
            &mill.counts,
        );
        let answer = serde_json::to_value(answer.unwrap()).unwrap();
        assert_ne!(answer["isError"], json!(true), "{tool}: {answer}");
        answer["structuredContent"].clone()
    };
    let (theirs, reference) = (
        format!("{other}:req:brake"),
        format!("xref:{other}:req:brake"),
    );
    let both = || {
        let found = on_the_hub("search_design", json!({"query": "sails brake"}));
        let mut found: BTreeSet<&str> = found["hits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| h["node_id"].as_str().unwrap())
            .collect();
        // A link into the other design is drawn to the hub's own reference to it, and that stays when the link is gone.
        found.remove(reference.as_str());
        assert_eq!(
            found,
            [theirs.as_str(), "req:brake"].into(),
            "each design's own"
        );
        let read = on_the_hub(
            "get_node",
            json!({"id": "req:brake", "include_edges": true}),
        );
        [HUB, other].map(|id| {
            let part = &read["by_design"][id];
            (
                part["node"]["properties"]["statement"].clone(),
                part["edges"]["by_type"].clone(),
            )
        })
    };
    let before = both();
    assert_eq!(before[0], (json!(brake), json!({})));
    assert_eq!(before[1], (json!("The brake is of oak."), json!({})));

    let link = json!({"relation": "DUPLICATES", "other_design": other, "other_id": "req:brake",
        "evidence": "Both are the brake of the sails."});
    on_the_hub(
        "review_relations",
        json!({"node_id": "req:brake", "member": HUB, "links": [link]}),
    );
    let drawn = on_the_hub(
        "get_node",
        json!({"id": "req:brake", "member": HUB, "include_edges": true}),
    );
    let drawn = drawn["edges"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["edge_type"] == "DUPLICATES")
        .unwrap()
        .clone();
    assert_eq!(
        drawn["properties"],
        json!({"basis": "suspected", "evidence": "Both are the brake of the sails."})
    );
    let who = on_the_hub(
        "get_node",
        json!({"id": reference, "member": HUB, "include_edges": true}),
    );
    assert!(
        who["edges"].to_string().contains("who:ann"),
        "the reference says who drew it: {who}"
    );
    let after = both();
    assert_eq!(after[0].0, before[0].0, "the hub's record keeps its words");
    assert_eq!(after[1], before[1], "and the other design's is not touched");
    let undone = json!({"edge_type": "DUPLICATES", "from_id": "req:brake", "to_id": reference, "member": HUB});
    assert_eq!(on_the_hub("delete_edge", undone)["deleted"], json!(true));
    assert_eq!(both(), before, "undone, both are as they were");
}

/// The template's rule on claims, where two people, or a file, say one thing. Said as two records, each keeps its own
/// author; said again on one record, both are its authors, the earlier words are kept whole and the reply says where. A
/// disagreement is held as a link between the two, and neither loses its words. A file's words over a record already there
/// are counted in the reply, which names the record and where its earlier words are kept, and refused where the import was
/// asked only to add. An acceptance names who gave it: nobody
/// gives another's, and one that names nobody says so.
#[test]
fn two_sources_of_one_statement_are_both_kept_and_an_acceptance_names_who_gave_it() {
    let first = "The sails of the mill stop within one minute of the lever being pulled down by the miller.";
    let second = "The sails stop within ten seconds.";
    let mill = Mill::new();
    let name = "The sails have a brake";
    mill.call(
        "add_requirement",
        json!({"id": "req:brake", "name": name, "statement": first}),
    );
    mill.call_for(
        "who:bo",
        "add_requirement",
        json!({"id": "req:stop", "name": name, "statement": first, "distinct_from": ["req:brake"]}),
    );
    let signed = |id: &str| -> BTreeMap<String, Value> {
        let (_, links) = mill.read(id);
        let authors = links
            .into_iter()
            .filter(|(kind, _, _)| kind == "AUTHORED_BY");
        authors
            .map(|(_, who, properties)| (who, properties["roles"].clone()))
            .collect()
    };
    assert_eq!(
        signed("req:brake"),
        [("who:ann".to_string(), json!(["author"]))].into()
    );
    assert_eq!(
        signed("req:stop"),
        [("who:bo".to_string(), json!(["author"]))].into()
    );

    let revised = mill.call_for(
        "who:bo",
        "add_requirement",
        json!({"id": "req:brake", "statement": second}),
    );
    let kept_in = revised["revision"]["prior_state_preserved_in"]
        .as_str()
        .expect("where the earlier words are");
    let (kept, _) = mill.read(kept_in);
    assert!(kept["state"].as_str().unwrap().contains(first), "{kept}");
    assert_eq!(
        signed("req:brake").len(),
        2,
        "both are its authors: {:?}",
        signed("req:brake")
    );

    mill.call_for(
        "who:bo",
        "create_edge",
        json!({"edge_type": "CONTRADICTS", "from_id": "req:brake", "to_id": "req:stop"}),
    );
    let (read, links) = mill.read("req:brake");
    assert_eq!(read["statement"], second);
    assert!(
        links
            .iter()
            .any(|(kind, other, _)| kind == "CONTRADICTS" && other == "req:stop"),
        "{links:?}"
    );
    assert_eq!(mill.read("req:stop").0["statement"], first);

    let document = json!({"nodes": [{"node_type": "Requirement", "node_id": "req:stop",
        "properties": {"name": name, "statement": second}}]});
    let refused = mill
        .answer(
            "who:ann",
            "import_graph",
            json!({"document": document, "add_only": true}),
        )
        .unwrap_err();
    assert!(
        refused.contains("req:stop: the design already holds this record"),
        "{refused}"
    );
    assert_eq!(mill.read("req:stop").0["statement"], first);
    let written = mill.call("import_graph", json!({"document": document, "merge": true}));
    assert_eq!(
        written["properties_changed"],
        json!({"Requirement.statement": 1}),
        "{written}"
    );
    let kept = &written["prior_state_preserved"]["nodes"][0];
    assert_eq!(kept["node_id"], "req:stop", "{written}");
    let (kept, _) = mill.read(kept["preserved_in"][0].as_str().unwrap());
    assert!(kept["state"].as_str().unwrap().contains(first), "{kept}");

    let accept = |approver: Option<&str>| {
        let mut given = json!({"requirement_id": "req:brake", "status": "accepted"});
        if let Some(who) = approver {
            given["approver"] = json!(who);
        }
        mill.answer("who:ann", "set_requirement_status", given)
    };
    let refused = accept(Some("who:bo")).unwrap_err();
    assert!(
        refused.contains("a signature in someone else's name"),
        "{refused}"
    );
    assert_eq!(mill.read("req:brake").0["status"], "proposed");
    let unsigned = accept(None).unwrap();
    assert!(unsigned["carries_nobodys_name"].is_string(), "{unsigned}");
    accept(Some("who:ann")).unwrap();
    assert_eq!(
        signed("req:brake")["who:ann"],
        json!(["author", "approver"])
    );
}
