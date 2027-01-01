//! `find_tools` set beside reflow2 0.105.0's answers (detailed design 11, choice L5; build 6 of 8, step 5).
//!
//! `captured/find_tools.json` holds what reflow2 0.105.0 answered to every question reflow2's own tests of
//! `find_tools` ask: the corpus of one question per tool, the questions in a field's own words and the ones that must
//! not be taken for them, the relation questions, and the questions the tests write out
//! (`find_tools_ranks_what_the_query_means.rs`, `the_tool_surface_tells_the_truth.rs` and eight more, each named in
//! the case's `asked_in`). For each, reflow2's order of the 76 kept tools is kept, so the tool reflow2 put first among
//! the tools listed is known whichever tools are listed.
//!
//! reflow2 weighs a question's words over about 200 descriptions, and flo2-core over the tools it lists, so the
//! scores differ and the order can (choice L5). That is a named difference: every question where the tool reflow2
//! put first among the tools listed is not first here is listed below, with both tools, for the owner. A question
//! that comes to differ, or stops differing, fails here until the list says so.

use std::collections::{BTreeMap, BTreeSet};

use graph::Design;
use serde_json::{Value, json};
use tools::answer::{Answer, Reply};
use tools::served::{Files, Given, Session};

#[path = "shared/said_otherwise.rs"]
#[allow(dead_code)]
mod said_otherwise;
use said_otherwise::said_otherwise;

const CAPTURED: &str = include_str!("captured/find_tools.json");

/// The questions where the tool reflow2 0.105.0 put first among the tools listed is not first here: the question,
/// reflow2's first, and flo2-core's. A named difference of choice L5, listed for the owner. Measured on 2026-12-18
/// with the 70 tools listed: 28 of 297. Reckoned again outside the build, the same scoring over reflow2's own words
/// for the same 70 tools moves the first place of the same 28 questions, and to the same tool in 26: the change
/// comes from the words being weighed over 70 descriptions instead of about 200. In the other two (the snapshot
/// question and the requirement another project sent) flo2-core's edited words put yet another tool first.
/// Measured again on 2026-12-21 with the 72 tools of build 7, step 6: 27 of 297. With `claim_region` and
/// `release_claim` listed, the words are weighed over 72 descriptions: three questions left the list and two joined
/// it; in one, reflow2's first among the tools listed is now `claim_region`, and in two, flo2-core's first moved.
/// Measured again on 2026-12-22 with the 74 tools (build 8, step 2): 28 of 297. With `external_dependency` and
/// `upstream_status` listed, four questions left the list and five joined it, and in one that stayed reflow2's first
/// among the tools listed is now `upstream_status`.
/// Measured again the same day, once no description names a skill that is not served: 29 of 297. "check my design
/// together with a partner system's design" joined the list: `snapshot_before_change`'s words
/// say "check" once less, in the name of the impact-check skill. The tool meant, `compose_and_analyse`, is not
/// kept.
/// Measured again on 2026-12-23, with `coverage` and `does_not_show` among the arguments: the same 29, and in two of them
/// the tool put first is another.
/// Measured again on 2026-12-25 with the 75 tools: 31 of 297. With `reasoning_report` listed, one question left the list,
/// "record a test or check and what it found", and three joined it: in two of them reflow2's first among the tools listed
/// is now `reasoning_report`, and in the third flo2-core's is.
/// Measured again the same day with the 76 tools: 30 of 297. With `add_inference` listed, the three
/// questions on writing a proof left the list and two joined it: "say that this claim holds because those other things
/// hold", where it is reflow2's first and `release_claim` ours, and "record a test or check and what it found" again. In
/// one that stayed flo2-core's first moved.
/// Measured again on 2026-12-31, with `external_dependency` saying what a pin already here needs: 29 of 297; "record an
/// end-to-end process made of steps" left the list.
const FIRST_PLACE_DIFFERS: &[(&str, &str, &str)] = &[
    (
        "say that this claim holds because those other things hold, and have it checked",
        "add_inference",
        "release_claim",
    ),
    (
        "record a test or check and what it found",
        "set_verification_status",
        "add_verification",
    ),
    (
        "compare two candidate designs side by side on the same numbers",
        "add_interface",
        "reconcile_verification",
    ),
    (
        "which of my declared limits is being exceeded",
        "set_interface_spec",
        "delete_edge",
    ),
    (
        "pick the winning alternative and retire the others",
        "delete_node",
        "set_closure_criterion",
    ),
    (
        "record that this part meets that regulation",
        "realizes",
        "add_verification",
    ),
    (
        "check my design together with a partner system's design for problems at the join",
        "snapshot_before_change",
        "coverage_report",
    ),
    (
        "which design lives in each of these folders",
        "claim_region",
        "propagate_from",
    ),
    (
        "what are the parts of this design so I can pick where to work",
        "send_to_design",
        "set_closure_criterion",
    ),
    (
        "record that this item is subject to that decision or rule",
        "governed_by",
        "record_finding",
    ),
    (
        "which other designs have we pinned copies of and at what version",
        "upstream_status",
        "answer_question",
    ),
    (
        "move this component to a different parent",
        "scan_nodes",
        "add_component",
    ),
    (
        "record who owns this part",
        "claim_region",
        "reasoning_report",
    ),
    (
        "match up our required interfaces with what the other system publishes",
        "upstream_status",
        "coverage_report",
    ),
    (
        "add this capability as a step in that process",
        "add_capability",
        "set_capability_status",
    ),
    (
        "suggest how to group capabilities into components based on their dependencies",
        "add_verification",
        "genesis",
    ),
    (
        "another project sent me a requirement, record it here for my owner to accept",
        "receive_from_design",
        "set_requirement_status",
    ),
    (
        "do our declared third-party dependencies match what the build actually pulls in",
        "external_dependency",
        "describe_schema",
    ),
    (
        "the user calls this thing by a different name — record their word",
        "authored_by",
        "set_requirement_status",
    ),
    (
        "record which parameters this test varied and which it held fixed",
        "choices_in_doubt",
        "set_verification_status",
    ),
    (
        "size the induction motor",
        "reasoning_report",
        "detect_gaps",
    ),
    (
        "assign actor responsibility revise capability",
        "add_capability",
        "set_capability_status",
    ),
    (
        "actor capability edge interacts_with operates",
        "set_capability_status",
        "delete_edge",
    ),
    (
        "this choice puts that requirement at risk",
        "set_requirement_status",
        "choices_in_doubt",
    ),
    (
        "an idea that later grew into a requirement",
        "add_requirement",
        "review_relations",
    ),
    (
        "a fact about a node at a point in time",
        "add_artifact",
        "set_interface_spec",
    ),
    (
        "the part of the system that offers this API",
        "add_interface",
        "add_component",
    ),
    ("show a node's edges", "get_node", "create_edges"),
    (
        "put together a progress deck for management on what this project has achieved so far",
        "reasoning_report",
        "reconcile_artifacts",
    ),
];

fn captured() -> Value {
    serde_json::from_str(CAPTURED).unwrap()
}

fn listed() -> BTreeSet<String> {
    tools::served_tools()
        .iter()
        .map(|t| t.entry.name.clone())
        .collect()
}

/// A served tool that reads, by its name.
fn reads(name: &str) -> fn(&Given<'_>, &graph::View) -> Answer {
    match tools::served_tool(name).map(|tool| tool.handler) {
        Some(tools::served::Handler::Reads(handler)) => handler,
        _ => panic!("`{name}` is not a served tool that reads"),
    }
}

/// One empty design, put together once for a test's many calls: `find_tools` reads nothing of it.
struct Fixture {
    design: Design,
    views: views::Views,
    index: search::Search,
}

impl Fixture {
    fn new() -> Self {
        let design = Design::in_memory(
            graph::settings(schema::the_schema()),
            "5555555555555555",
            "find",
        )
        .unwrap();
        let views = views::Views::register(&design, kinds::common::definitions::view_definitions())
            .unwrap();
        let index = search::Search::attach(
            &design,
            kinds::common::definitions::search_definitions(),
            &search::IndexPlace::Memory,
            views.clone(),
        )
        .unwrap();
        Fixture {
            design,
            views,
            index,
        }
    }

    /// One call of `name`, as `callpath` makes it, with `session` as the caller's facts.
    fn call_with(&self, name: &str, args: Value, session: Session) -> Result<Value, String> {
        let identity = self.design.identity();
        let given = Given {
            args: args.as_object().cloned().unwrap(),
            design: &identity,
            views: &self.views,
            search: &self.index,
            budget_chars: None,
            files: Files::Served,
            today: "2026-12-18".into(),
            transport: tools::arguments::Transport::Session,
            session,
        };
        match reads(name)(&given, &self.design.view()) {
            Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
            Answer::Refusal(w) | Answer::BadArguments(w) | Answer::BadArgumentsWithData(w, _) => {
                Err(w)
            }
            other => panic!("{other:?}"),
        }
    }

    fn find(&self, query: &str, limit: usize) -> Value {
        self.call_with(
            "find_tools",
            json!({"query": query, "limit": limit}),
            Session::default(),
        )
        .unwrap()
    }
}

fn names(reply: &Value) -> Vec<String> {
    reply["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["tool"].as_str().unwrap().to_string())
        .collect()
}

/// The tool reflow2 put first among the tools listed, for one captured case.
fn theirs_first(case: &Value, listed: &BTreeSet<String>) -> Option<String> {
    case["kept_in_order"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap().to_string())
        .find(|t| listed.contains(t))
}

#[test]
fn each_question_of_reflow2s_tests_puts_reflow2s_first_first_or_is_listed() {
    let listed = listed();
    let at = Fixture::new();
    let mut differ: Vec<(String, String, String)> = Vec::new();
    let cases = captured()["cases"].as_array().unwrap().clone();
    for case in &cases {
        let query = case["query"].as_str().unwrap();
        let theirs = theirs_first(case, &listed).unwrap_or_default();
        let ours = names(&at.find(query, 1))
            .into_iter()
            .next()
            .unwrap_or_default();
        if theirs != ours {
            differ.push((query.to_string(), theirs, ours));
        }
    }
    let expected: Vec<(String, String, String)> = FIRST_PLACE_DIFFERS
        .iter()
        .map(|(q, t, o)| ((*q).to_string(), (*t).to_string(), (*o).to_string()))
        .collect();
    let shown = |rows: &[(String, String, String)]| {
        rows.iter()
            .map(|(q, t, o)| format!("    ({q:?}, {t:?}, {o:?}),"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert!(
        differ == expected,
        "of {} questions, {} put another tool first than reflow2 put first among the {} tools listed; the list \
         says {}. As found:\n{}",
        cases.len(),
        differ.len(),
        listed.len(),
        expected.len(),
        shown(&differ)
    );
}

/// Every listed tool reflow2's captured answers name with its summary and its arguments' names, where the two differ:
/// the tool, and what differs. A tool's words are flo2-core's edited ones (detailed design 11, "Edits to the
/// served text"), and its arguments are reflow2's with those flo2-core adds to one tool, so a summary or a list of arguments can differ; each such difference is listed here.
const LINES_DIFFER: &[(&str, &str)] = &[
    // `scheduled_for`, `words_and_answer_stamps` and `steps`: flo2-core's own (`list::ADDED`). The first sentence of six
    // tools is edited (`list::EDITS`), each to name no tool flo2-core does not serve on its own: `list_skills` for
    // `get_skill`, `documents` for `realizes`, `reconcile_deployment` for `reconcile_verification`, `claim_report`
    // for `release_claim`, `decomposes` for `set_requirement_lineage` and `reconcile_dependencies` for
    // `upstream_status`. The program's own name (`list::OWN_NAME`) is in the first sentence of four: `coverage_report`,
    // `find_tools`, `get_instructions` and `get_skill`.
    ("add_capability", "argument coverage added"),
    ("add_change_event", "argument finishes added"),
    ("add_constraint", "argument calculation added"),
    ("add_decision", "argument calculations added"),
    ("add_decision", "argument if_undone added"),
    ("add_decision", "argument moves_schema_to added"),
    ("add_decision", "argument scheduled_for added"),
    ("add_requirement", "argument rationale added"),
    ("add_requirement", "argument scheduled_for added"),
    ("add_verification", "argument does_not_show added"),
    ("coverage_report", "summary"),
    ("export_graph", "argument format added"),
    ("export_graph", "argument last_written added"),
    ("export_graph", "argument words_and_answer_stamps added"),
    ("find_tools", "summary"),
    ("get_instructions", "summary"),
    ("get_node", "argument last_written added"),
    ("get_skill", "summary"),
    ("graph_report", "argument page added"),
    ("plan_epoch", "argument steps added"),
    ("realizes", "summary"),
    ("reasoning_report", "argument map not taken"),
    ("reconcile_artifacts", "argument source added"),
    ("reconcile_verification", "summary"),
    ("record_finding", "argument root_cause added"),
    ("release_claim", "summary"),
    ("set_decision_status", "argument scheduled_for added"),
    ("set_requirement_lineage", "summary"),
    ("set_requirement_status", "argument scheduled_for added"),
    ("set_verification_status", "argument does_not_show added"),
    ("snapshot_before_change", "argument rationale added"),
    ("upstream_status", "summary"),
];

#[test]
fn each_tool_found_by_its_name_shows_reflow2s_summary_and_arguments_or_is_listed() {
    let cap = captured();
    let at = Fixture::new();
    let mut differ: Vec<(String, String)> = Vec::new();
    for name in listed() {
        let theirs = &cap["lines"][&name];
        assert!(
            theirs.is_object(),
            "reflow2's answers hold no line for `{name}`"
        );
        let reply = at.find(&name, 1000);
        let ours = reply["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["tool"] == json!(name))
            .unwrap_or_else(|| panic!("`{name}` is not found by its own name"));
        let mut theirs_parameters: Vec<String> = theirs["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().unwrap().to_string())
            .collect();
        theirs_parameters.sort();
        let mut ours_parameters: Vec<String> = ours["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().unwrap().to_string())
            .collect();
        ours_parameters.sort();
        if ours["summary"] != theirs["summary"] {
            differ.push((name.clone(), "summary".into()));
        }
        let added: Vec<&String> = ours_parameters
            .iter()
            .filter(|p| !theirs_parameters.contains(p))
            .collect();
        let gone: Vec<&String> = theirs_parameters
            .iter()
            .filter(|p| !ours_parameters.contains(p))
            .collect();
        for p in added {
            differ.push((name.clone(), format!("argument {p} added")));
        }
        for p in gone {
            differ.push((name.clone(), format!("argument {p} not taken")));
        }
    }
    let expected: Vec<(String, String)> = LINES_DIFFER
        .iter()
        .map(|(t, w)| ((*t).to_string(), (*w).to_string()))
        .collect();
    assert!(
        differ == expected,
        "as found:\n{}",
        differ
            .iter()
            .map(|(t, w)| format!("    ({t:?}, {w:?}),"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// `v` with each description of the schema's that flo2-core says otherwise read back into reflow2's words
/// (interface 10, section 8): what a field's word means is one.
fn schema_as_reflow2_says(v: &Value, back: &BTreeMap<String, String>) -> Value {
    match v {
        Value::String(text) => json!(back.get(text).unwrap_or(text)),
        Value::Array(items) => items
            .iter()
            .map(|i| schema_as_reflow2_says(i, back))
            .collect(),
        Value::Object(map) => map
            .iter()
            .map(|(k, i)| (k.clone(), schema_as_reflow2_says(i, back)))
            .collect(),
        other => other.clone(),
    }
}

/// Where flo2-core's marks differ from reflow2's: the question, the tool, and what reflow2 said and flo2-core says
/// of a field's word (`also_called`) or of the type a question names (`creates`), each among the tools listed.
const MARKS_DIFFER: &[(&str, &str, &str)] = &[];

#[test]
fn a_fields_word_and_a_types_name_mark_the_tools_reflow2_marks_or_are_listed() {
    let listed = listed();
    let at = Fixture::new();
    let back = schema::reflow2s_words().expect("the files make a schema");
    let mut differ: Vec<(String, String, String)> = Vec::new();
    for case in captured()["cases"].as_array().unwrap() {
        let query = case["query"].as_str().unwrap();
        let reply = at.find(query, 1000);
        let mut ours: serde_json::Map<String, Value> = serde_json::Map::new();
        for item in reply["items"].as_array().unwrap() {
            let mut marks = serde_json::Map::new();
            for key in ["also_called", "creates"] {
                if let Some(v) = item.get(key) {
                    marks.insert(key.into(), schema_as_reflow2_says(v, &back));
                }
            }
            if !marks.is_empty() {
                ours.insert(item["tool"].as_str().unwrap().into(), Value::Object(marks));
            }
        }
        let theirs: serde_json::Map<String, Value> = case["marks"]
            .as_object()
            .map(|m| {
                m.iter()
                    .filter(|(t, _)| listed.contains(t.as_str()))
                    .map(|(t, v)| (t.clone(), v.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let tools: BTreeSet<&String> = ours.keys().chain(theirs.keys()).collect();
        for tool in tools {
            if ours.get(tool) != theirs.get(tool) {
                let keys = |m: Option<&Value>| {
                    m.and_then(Value::as_object)
                        .map(|o| o.keys().cloned().collect::<Vec<_>>().join(" "))
                        .unwrap_or_else(|| "none".into())
                };
                differ.push((
                    query.to_string(),
                    tool.clone(),
                    format!(
                        "theirs {}, ours {}",
                        keys(theirs.get(tool)),
                        keys(ours.get(tool))
                    ),
                ));
            }
        }
    }
    let expected: Vec<(String, String, String)> = MARKS_DIFFER
        .iter()
        .map(|(q, t, w)| ((*q).to_string(), (*t).to_string(), (*w).to_string()))
        .collect();
    assert!(
        differ == expected,
        "as found:\n{}",
        differ
            .iter()
            .map(|(q, t, w)| format!("    ({q:?}, {t:?}, {w:?}),"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// The relation questions of reflow2's `find_tools_relation_corpus.json` that do not find one of their accepted
/// relations here, though reflow2 0.105.0 finds one, and its known misses that find one here.
const RELATION_QUESTIONS_DIFFER: &[&str] = &[
    // A known miss of reflow2's that finds one of its relations here, weighed over the tools listed.
    "draw a link from a person to the interface they operate",
];

/// The relation questions of reflow2's corpus, with the relations each accepts.
fn relation_questions(key: &str) -> Vec<(String, Vec<String>)> {
    let corpus: Value = serde_json::from_str(RELATION_CORPUS).unwrap();
    corpus[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| {
            let accepted = q["relations"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r.as_str().unwrap().to_string())
                .collect();
            (q["query"].as_str().unwrap().to_string(), accepted)
        })
        .collect()
}

fn relations_of(reply: &Value) -> Vec<String> {
    reply
        .get("relations")
        .and_then(Value::as_array)
        .map(|rs| {
            rs.iter()
                .map(|r| r["relation"].as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// From reflow2's `a_relation_is_found_by_a_query_in_a_persons_words.rs`: each relation question finds a relation
/// reflow2 found for it, and each known miss still misses. The relations shown beside the tools are the ones that
/// score close to the top tool, and a score is weighed over the tools listed (choice L5), so which relations come
/// back can differ from reflow2's; what its tests hold is held here.
#[test]
fn every_relation_question_finds_its_relation_and_every_known_miss_still_misses() {
    let at = Fixture::new();
    let mut differ: Vec<String> = Vec::new();
    let questions = relation_questions("queries");
    assert_eq!(questions.len(), 27);
    for (query, accepted) in &questions {
        let ours = relations_of(&at.find(query, 5));
        if !ours.iter().any(|r| accepted.contains(r)) {
            differ.push(query.clone());
        }
    }
    let misses = relation_questions("known_misses");
    assert_eq!(misses.len(), 6);
    for (query, accepted) in &misses {
        let ours = relations_of(&at.find(query, 5));
        if ours.iter().any(|r| accepted.contains(r)) {
            differ.push(query.clone());
        }
    }
    let expected: Vec<String> = RELATION_QUESTIONS_DIFFER
        .iter()
        .map(|q| (*q).to_string())
        .collect();
    assert_eq!(differ, expected);
}

/// The relation half of reflow2's corpus: its questions and its known misses, each with the relations it accepts.
const RELATION_CORPUS: &str = include_str!("captured/find_tools_relation_corpus.json");

/// From the same test of reflow2's: a relation hit is marked as a relation, never as a tool, and names the call that
/// draws it, the typed tool where one is served, and `create_edge` with that link type always. reflow2 names
/// `constrains` for `CONSTRAINS`; flo2-core keeps it as an item of `draw_edges`, not served on its own, so no typed
/// tool is named, as `describe_schema`'s `drawn_by` names none.
#[test]
fn a_relation_hit_names_the_call_that_draws_it() {
    let at = Fixture::new();
    let reply = at.find("link actor to capability performed by operated by uses", 5);
    let hit = reply["relations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["relation"] == "INTERACTS_WITH")
        .expect("INTERACTS_WITH is returned")
        .clone();
    assert!(hit.get("tool").is_none(), "{hit}");
    assert_eq!(
        hit["kind"],
        "relation: an edge type in the schema, not a tool"
    );
    assert_eq!(hit["joins"]["from"], json!(["Actor"]));
    assert_eq!(hit["draw_with"]["typed_tools"], json!([]));
    assert_eq!(
        hit["draw_with"]["create_edge"]["edge_type"],
        "INTERACTS_WITH"
    );
    assert_eq!(
        hit["draw_with"]["how"],
        "create_edge with edge_type \"INTERACTS_WITH\" (no typed tool draws it)"
    );
    for item in reply["items"].as_array().unwrap() {
        assert!(item["tool"].is_string(), "{item}");
    }
    let reply = at.find("a rule that limits what a component may do", 5);
    let hit = reply["relations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["relation"] == "CONSTRAINS")
        .expect("CONSTRAINS is returned")
        .clone();
    assert_eq!(hit["draw_with"]["typed_tools"], json!([]));
    let reply = at.find("record that this source file implements that capability", 5);
    let realizes = reply["relations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["relation"] == "REALIZES")
        .expect("REALIZES is returned")
        .clone();
    assert_eq!(realizes["draw_with"]["typed_tools"], json!(["realizes"]));
    assert_eq!(
        realizes["draw_with"]["how"],
        "realizes, or create_edge with edge_type \"REALIZES\""
    );
}

/// From the same test of reflow2's: a plain tool search rarely carries relations. reflow2 holds the share of the
/// questions its corpus asks for each tool it serves whose reply carries any relation to at most 0.430, and 75 of
/// these 185 did in its capture. A relation comes back when it scores close to the top tool, and with the words
/// weighed over the tools listed the top tool scores lower against the relations: 126 of 185 carry relations here
/// (measured on 2026-12-18 with 70 tools listed; 127 with 68). A named difference of choice L5, brought to the owner; the
/// measured share is held as a ceiling here, so it may fall and not rise.
#[test]
fn a_plain_tool_search_rarely_carries_relations() {
    let at = Fixture::new();
    let tool_questions: Vec<String> = captured()["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| {
            c["asked_in"].as_array().unwrap().iter().any(|a| {
                a.as_str()
                    .unwrap()
                    .contains("find_tools_corpus.json, queries.")
            })
        })
        .map(|c| c["query"].as_str().unwrap().to_string())
        .collect();
    let carrying = tool_questions
        .iter()
        .filter(|q| !relations_of(&at.find(q, 5)).is_empty())
        .count();
    let share = carrying as f64 / tool_questions.len() as f64;
    println!(
        "relation share over the tool corpus: {carrying} of {} ({:.1}%)",
        tool_questions.len(),
        share * 100.0
    );
    assert_eq!(tool_questions.len(), 185);
    assert!(carrying <= 126, "{carrying} of {}", tool_questions.len());
}

/// The reply's own words and fields are reflow2's: what to call to ask what may join two types, word for word; how
/// to read a found tool's whole schema, as `said_otherwise.json` says it here; `searched` counts the tools listed.
#[test]
fn the_reply_says_what_reflow2s_says_and_counts_the_tools_listed() {
    let cap = captured();
    let reply = Fixture::new().find("record a requirement", 5);
    assert_eq!(reply["what_joins"], cap["what_joins"]);
    let mut describe = cap["describe"].as_str().unwrap().to_string();
    for (theirs, ours) in said_otherwise("find_tools") {
        describe = describe.replace(theirs, ours);
    }
    assert_eq!(reply["describe"], json!(describe));
    assert_eq!(reply["searched"], json!(listed().len()));
    let keys: Vec<&String> = reply.as_object().unwrap().keys().collect();
    let theirs: Vec<String> = cap["reply_keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k.as_str().unwrap().to_string())
        .collect();
    assert_eq!(keys, theirs.iter().collect::<Vec<_>>());
    assert_eq!(
        reply["count"],
        json!(reply["items"].as_array().unwrap().len())
    );
    assert_eq!(
        reply["omitted"].as_u64().unwrap() + reply["count"].as_u64().unwrap(),
        reply["matched"].as_u64().unwrap()
    );
}

/// From reflow2's `find_tools_ranks_what_the_query_means.rs` and `tools.rs`: an exact name ranks its tool first;
/// a word no tool holds finds nothing; the top tool carries its input schema as the list serves it; a summary is
/// one short sentence; the limit is kept, and is at least one.
#[test]
fn an_exact_name_ranks_first_nonsense_finds_nothing_and_the_limit_is_kept() {
    let at = Fixture::new();
    for name in listed() {
        assert_eq!(
            names(&at.find(&name, 1)),
            vec![name.clone()],
            "`{name}` by its own name"
        );
    }
    let none = at.find("zzzzqqqxx", 5);
    assert_eq!(none["count"], 0);
    assert_eq!(none["matched"], 0);
    let found = at.find("propagate_from", 3);
    let entry = tools::list::captured_entry("propagate_from").unwrap();
    assert_eq!(
        found["items"][0]["input_schema"],
        entry.as_served()["inputSchema"]
    );
    assert!(names(&found).len() <= 3);
    let one = at
        .call_with(
            "find_tools",
            json!({"query": "record", "limit": 0}),
            Session::default(),
        )
        .unwrap();
    assert_eq!(one["count"], 1);
    let five = at
        .call_with("find_tools", json!({"query": "record"}), Session::default())
        .unwrap();
    assert_eq!(five["count"], 5);
    for item in five["items"].as_array().unwrap() {
        assert!(
            item["summary"].as_str().unwrap().chars().count() < 400,
            "{item}"
        );
    }
    assert!(
        at.call_with("find_tools", json!({}), Session::default())
            .is_err()
    );
}
