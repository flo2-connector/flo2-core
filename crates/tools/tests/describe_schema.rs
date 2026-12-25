//! `describe_schema` answers as reflow2 0.105.0 answers (detailed design 11, `on_the_rest.rs`): the whole
//! vocabulary, one type, the link types between two types, a field's own word, and how to call one served tool.
//!
//! Restated from reflow2 0.105.0's tests of the tool: in `crates/reflow2-mcp/tests/`,
//! `a_field_term_finds_the_type_that_holds_it.rs` (the four tests of `describe_schema`),
//! `the_cli_describes_a_tool_with_its_schema_and_lessons.rs`
//! (`every_tools_brief_form_keeps_every_structural_fact_and_fits_the_budget`,
//! `describe_schema_refuses_a_tool_mixed_with_the_vocabulary_and_full_alone`) and
//! `a_proof_counts_what_it_should_on_the_wire.rs` (`describe_schema_keeps_to_its_budget`). The refusals' words are
//! reflow2's, captured from its program on 2026-12-07. On that day the answers to twelve calls (the whole
//! vocabulary, with and without a budget; Capability, Requirement, required only and with a budget of 500;
//! Capability to Component and Release to Requirement; `Lemma` and `premise`; `get_node` brief and full) were
//! compared with reflow2's whole: they differ only in the deprecations, in naming only served writers, and in
//! the lessons' `none_because`, each said below. Hand-made fixtures only.

use graph::Design;
use serde_json::{Value, json};
use tools::answer::budget::DEFAULT_REPLY_BUDGET_CHARS;
use tools::answer::{Answer, Reply};
use tools::served::{Files, Given};

/// A served tool that reads, by its name: its handler as the served list holds it, which is the one way in.
fn reads(name: &str) -> fn(&Given<'_>, &graph::View) -> Answer {
    match tools::served::find(name).map(|tool| tool.handler) {
        Some(tools::served::Handler::Reads(handler)) => handler,
        _ => panic!("`{name}` is not a served tool that reads"),
    }
}

/// The call as `callpath` makes it, `budget_chars` taken out. `Err` is a refusal's words.
fn describe(args: Value) -> Result<Value, String> {
    let design = Design::in_memory(schema::the_schema(), "2222222222222222", "vocabulary").unwrap();
    let views =
        views::Views::register(&design, kinds::common::definitions::view_definitions()).unwrap();
    let index = search::Search::attach(
        &design,
        kinds::common::definitions::search_definitions(),
        &search::IndexPlace::Memory,
        views.clone(),
    )
    .unwrap();
    let identity = design.identity();
    let mut args = args.as_object().cloned().unwrap();
    let budget_chars = args.remove("budget_chars").and_then(|v| v.as_u64());
    let given = Given {
        args,
        design: &identity,
        views: &views,
        search: &index,
        budget_chars,
        files: Files::Served,
        today: "2026-12-07".into(),
        transport: tools::arguments::Transport::Session,
        session: Default::default(),
    };
    match reads("describe_schema")(&given, &design.view()) {
        Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
        Answer::Refusal(w) | Answer::BadArguments(w) | Answer::BadArgumentsWithData(w, _) => Err(w),
        other => panic!("{other:?}"),
    }
}

fn ok(args: Value) -> Value {
    let shown = args.to_string();
    describe(args).unwrap_or_else(|e| panic!("{shown} was refused: {e}"))
}

fn chars(v: &Value) -> usize {
    serde_json::to_string(v).unwrap().chars().count()
}

fn names(list: &Value, key: &str) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|i| i[key].as_str().unwrap().to_string())
        .collect()
}

// ---- The vocabulary ------------------------------------------------------------------------------------------

/// The deprecations reflow2 lists are left out: where reflow2's code goes says `deprecation.rs` is "not built
/// until there is something to remove", and reflow2's name tools flo2-core does not keep.
#[test]
fn the_whole_vocabulary_names_every_type_and_link_and_lists_no_deprecations() {
    let all = ok(json!({}));
    let mut keys: Vec<&str> = all
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "budget",
            "edge_readings_by_basis",
            "edge_types",
            "node_types"
        ],
        "held to the default budget by its prose, never its lists"
    );
    assert_eq!(names(&all["node_types"], "node_type").len(), 28);
    let edges = names(&all["edge_types"], "edge_type");
    assert_eq!(edges.len(), 71);
    assert!(edges.contains(&"PREMISE_OF".to_string()));
    // Over the default budget with every prose field cut, the list is not shortened: completeness is this
    // answer, so it overflows and says so (reflow2 answers the same, at about 60,000 characters).
    let budget = &all["budget"];
    assert_eq!(budget["applied"], true);
    assert_eq!(budget["budget_chars"], DEFAULT_REPLY_BUDGET_CHARS);
    assert_eq!(budget["prose_limit"], 0, "{budget:#}");
    assert!(chars(&all) > DEFAULT_REPLY_BUDGET_CHARS);
    assert!(
        budget["note"]
            .as_str()
            .unwrap()
            .contains("THE LIST ITSELF IS NOT shortened"),
        "{budget:#}"
    );
}

#[test]
fn describe_schema_keeps_to_its_budget_and_every_name_survives_a_shortened_list() {
    for args in [
        json!({"budget_chars": 4000}),
        json!({"node_type": "Verification", "budget_chars": 4000}),
        json!({"from": "Requirement", "to": "Requirement", "budget_chars": 4000}),
    ] {
        let reply = ok(args.clone());
        let n = chars(&reply);
        assert!(n <= 4000, "{args}: {n} characters");
        assert!(
            reply["budget"]["compacted"].is_string(),
            "{args}: {reply:#}"
        );
    }
    let reply = ok(json!({"budget_chars": 4000}));
    let all_names = &reply["all_names"];
    assert_eq!(all_names["edge_types"].as_array().unwrap().len(), 71);
    assert_eq!(all_names["node_types"].as_array().unwrap().len(), 28);
    assert!(
        all_names["edge_types"]
            .as_array()
            .unwrap()
            .contains(&json!("PREMISE_OF"))
    );
    // A budget smaller than any answer still lists every name.
    let tiny = ok(json!({"node_type": "Requirement", "budget_chars": 500}));
    assert_eq!(tiny["node_type"], "Requirement");
    assert!(tiny["all_names"].is_object(), "{tiny:#}");
}

#[test]
fn one_types_answer_says_its_links_its_properties_and_which_served_tool_writes_it() {
    let req = ok(json!({"node_type": "Requirement"}));
    assert_eq!(req["node_type"], "Requirement");
    assert!(
        req["outgoing"].is_array() && req["incoming"].is_array(),
        "{req:#}"
    );
    assert!(
        req["properties"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["name"] == "statement" && p["required"] == true),
        "{req:#}"
    );
    // reflow2 names five writers of a Requirement; flo2-core names the three it serves (interface 10, rule 7:
    // a reply never points to a tool that is not served).
    assert_eq!(
        req["written_by"],
        json!([
            "add_requirement",
            "set_requirement_lineage",
            "set_requirement_status"
        ])
    );

    // A type no served tool writes says so with an empty list, and that `create_node` does, as reflow2 says it.
    let actor = ok(json!({"node_type": "Actor"}));
    assert_eq!(actor["written_by"], json!([]));
    assert_eq!(
        actor["no_typed_writer"],
        "No typed tool writes this type; `create_node` does, validated against its properties.",
        "{actor:#}"
    );
    // A part and an interface name their tools since those are served (build 5 step 16).
    let cmp = ok(json!({"node_type": "Component"}));
    assert_eq!(cmp["written_by"], json!(["add_component"]));
    assert!(cmp.get("no_typed_writer").is_none(), "{cmp:#}");
    assert_eq!(
        ok(json!({"node_type": "Interface"}))["written_by"],
        json!(["add_interface", "set_interface_spec"])
    );
    // An epoch names `close_increment` beside its two constructors since it is served (after build 5, increment B,
    // step 1), and so does the change event a close writes.
    assert_eq!(
        ok(json!({"node_type": "DesignEpoch"}))["written_by"],
        json!(["add_epoch", "close_increment", "plan_epoch"])
    );
    assert_eq!(
        ok(json!({"node_type": "ChangeEvent"}))["written_by"],
        json!([
            "add_change_event",
            "close_increment",
            "snapshot_before_change"
        ])
    );
    assert!(
        cmp["outgoing"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["edge_type"] == "PROVIDES"),
        "{cmp:#}"
    );

    // required_only keeps the required properties and drops the links.
    let only = ok(json!({"node_type": "Requirement", "required_only": true}));
    assert!(
        only.get("outgoing").is_none() && only.get("incoming").is_none(),
        "{only:#}"
    );
    assert_eq!(only["written_by"], req["written_by"]);
    assert!(chars(&only) * 5 < chars(&req), "required_only is compact");
}

#[test]
fn the_link_types_between_two_types_come_explicit_first_and_say_which_served_tool_draws_them() {
    let pair = ok(json!({"from": "Capability", "to": "Component"}));
    assert_eq!(pair["exact_matches"], 2);
    assert_eq!(
        pair["note"],
        "2 edge type(s) explicitly model Capability -> Component; these are listed first. Any others accept \
         the pair via a `*` wildcard endpoint."
    );
    let matches = pair["matches"].as_array().unwrap();
    assert_eq!(matches[0]["edge_type"], "ALLOCATED_TO");
    // A link type is named with the served tools that draw it; `create_edge`, which draws any, is named in every
    // answer's hint.
    let drawn_by = |edge: &str| {
        matches
            .iter()
            .find(|m| m["edge_type"] == edge)
            .map(|m| m["drawn_by"].clone())
    };
    assert_eq!(drawn_by("ALLOCATED_TO"), Some(json!([])), "{pair:#}");
    assert_eq!(
        drawn_by("GOVERNED_BY"),
        Some(json!(["governed_by"])),
        "{pair:#}"
    );
    assert_eq!(
        drawn_by("DEPENDS_ON"),
        Some(json!(["review_relations"])),
        "{pair:#}"
    );

    let none = ok(json!({"from": "Release", "to": "Requirement"}));
    assert_eq!(none["exact_matches"], 0);
    assert_eq!(none["modelled_open_matches"], 2);
    assert!(
        none["note"]
            .as_str()
            .unwrap()
            .starts_with("No edge type names both Release and Requirement in the schema"),
        "{none:#}"
    );
}

#[test]
fn a_half_given_pair_a_mix_and_an_unknown_type_are_refused_in_reflow2s_words() {
    let vocabulary_mix = "describe_schema takes no arguments (the full vocabulary), `node_type` alone, or `from` \
                          and `to` together — not a mix.";
    for args in [
        json!({"from": "Release"}),
        json!({"to": "Release"}),
        json!({"node_type": "Release", "from": "Release", "to": "Component"}),
    ] {
        assert_eq!(describe(args.clone()), Err(vocabulary_mix.into()), "{args}");
    }
    assert_eq!(
        describe(json!({"node_type": "Relese"})),
        Err("Unknown node type: Relese".into())
    );
    assert_eq!(
        describe(json!({"from": "Release", "to": "Relese"})),
        Err("Unknown node type: Relese".into())
    );
}

// ---- A field's own word ------------------------------------------------------------------------------------

/// The `found_by_term` entries of an answer, as (field, term, home).
fn found(v: &Value) -> Vec<(String, String, String)> {
    v["found_by_term"]
        .as_array()
        .unwrap_or_else(|| panic!("no found_by_term in {v}"))
        .iter()
        .map(|h| {
            assert!(
                h["means"].as_str().is_some_and(|m| !m.trim().is_empty()),
                "a found term says what it means: {h}"
            );
            let home = h["node_type"]
                .as_str()
                .or_else(|| h["edge_type"].as_str())
                .unwrap_or_default();
            (
                h["field"].as_str().unwrap_or_default().to_string(),
                h["term"].as_str().unwrap_or_default().to_string(),
                home.to_string(),
            )
        })
        .collect()
}

#[test]
fn describe_schema_finds_a_record_type_by_a_fields_word() {
    for (asked, term, home) in [
        ("lemma", "lemma", "Requirement"),
        ("Lemma", "lemma", "Requirement"),
        ("  THEOREM ", "theorem", "Requirement"),
        ("hypothesis", "hypothesis", "Constraint"),
        ("axiom", "axiom", "Constraint"),
        ("proof   strategy", "proof strategy", "Decision"),
        ("cited result", "cited result", "Artifact"),
        ("proof by induction", "proof by induction", "Inference"),
        (
            "Mathematical Induction",
            "mathematical induction",
            "Inference",
        ),
        ("Two-Column Proof", "two-column proof", "Inference"),
        ("modus ponens", "modus ponens", "Inference"),
    ] {
        let v = ok(json!({"node_type": asked}));
        assert_eq!(
            v["node_type"], home,
            "{asked:?} answers as {home}, the type that holds it"
        );
        assert_eq!(
            found(&v),
            [(
                "mathematics".to_string(),
                term.to_string(),
                home.to_string()
            )],
            "{asked:?}"
        );
        assert!(
            v["written_by"].is_array() && v["properties"].is_array(),
            "the answer is {home}'s own, writers and properties included: {v}"
        );
    }
    let lemma = ok(json!({"node_type": "Lemma"}));
    assert_eq!(
        lemma["note"],
        "`Lemma` is not one of flo2-core's type names. In mathematics it names what flo2-core calls Requirement, so \
         this is Requirement's own answer. `found_by_term` says what that mapping means and what it does not."
    );
    // required_only narrows the same answer, as it does for a type's name.
    let v = ok(json!({"node_type": "lemma", "required_only": true}));
    assert_eq!(v["node_type"], "Requirement");
    assert!(
        v.get("outgoing").is_none(),
        "required_only drops the links: {v}"
    );
    assert_eq!(found(&v).len(), 1);
}

/// reflow2 names the tool that draws each: `review_relations` for CONTRADICTS, and `add_inference` (the step's
/// constructor) for PREMISE_OF. `review_relations` is served; `add_inference` is not kept, so PREMISE_OF's
/// `drawn_by` stays empty.
#[test]
fn describe_schema_finds_a_link_type_by_a_fields_word() {
    for (asked, edge, drawn_by) in [
        ("counterexample", "CONTRADICTS", json!(["review_relations"])),
        ("refutes", "CONTRADICTS", json!(["review_relations"])),
        ("premise", "PREMISE_OF", json!([])),
    ] {
        let v = ok(json!({"node_type": asked}));
        assert_eq!(v["edge_type"], edge, "{asked:?}: {v}");
        assert_eq!(
            found(&v),
            [(
                "mathematics".to_string(),
                asked.to_string(),
                edge.to_string()
            )]
        );
        assert_eq!(v["drawn_by"], drawn_by, "{v}");
        assert!(v["reading"].is_object(), "and its whole reading: {v}");
    }
    assert_eq!(
        ok(json!({"node_type": "premise"}))["note"],
        "`premise` is not one of flo2-core's type names. In mathematics it names what flo2-core draws as the edge \
         type PREMISE_OF, so this is PREMISE_OF's answer, whole, with the tools that draw it. `found_by_term` \
         says what that mapping means and what it does not."
    );
}

/// A declared type's name answers as it always did, and a word that is no type and no field's term is refused
/// as it always was.
#[test]
fn a_types_own_name_answers_as_before() {
    let v = ok(json!({"node_type": "Requirement"}));
    assert!(v.get("found_by_term").is_none(), "{v}");
    let e = describe(json!({"node_type": "Relese"})).expect_err("an unknown name stays refused");
    assert!(e.contains("Relese"), "{e}");
}

#[test]
fn each_types_answer_carries_its_also_called_list() {
    let terms = |spec: &Value| -> Vec<String> {
        spec["also_called"]["mathematics"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|t| t["term"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    let all = ok(json!({}));
    let req = all["node_types"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["node_type"] == "Requirement")
        .unwrap()
        .clone();
    for t in ["theorem", "lemma", "corollary", "conjecture", "proposition"] {
        assert!(terms(&req).contains(&t.to_string()), "{t}: {req}");
    }
    let contradicts = all["edge_types"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["edge_type"] == "CONTRADICTS")
        .unwrap()
        .clone();
    assert!(
        terms(&contradicts).contains(&"counterexample".to_string()),
        "{contradicts}"
    );
    let one = ok(json!({"node_type": "Constraint"}));
    assert!(terms(&one).contains(&"hypothesis".to_string()), "{one}");
}

// ---- One served tool ---------------------------------------------------------------------------------------

/// Every key whose value is prose (a `description` string) removed, `default`, `enum` and `const` kept whole
/// (reflow2's `strip_prose`).
fn strip_prose(v: &Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(
            m.iter()
                .filter(|(k, v)| !(k.as_str() == "description" && v.is_string()))
                .map(|(k, v)| {
                    let kept = if matches!(k.as_str(), "default" | "enum" | "const") {
                        v.clone()
                    } else {
                        strip_prose(v)
                    };
                    (k.clone(), kept)
                })
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().map(strip_prose).collect()),
        o => o.clone(),
    }
}

/// EVERY served tool: the brief form drops no structural fact (with every description removed, its schema IS
/// the served one), fits the reply budget, and the full form IS the served entry.
#[test]
fn every_tools_brief_form_keeps_every_structural_fact_and_fits_the_budget() {
    let served = tools::served::served();
    assert_eq!(served.len(), 75);
    let mut failures = Vec::new();
    for tool in served {
        let name = tool.entry.name.as_str();
        let entry = tool.entry.as_served();
        let brief = ok(json!({"tool": name}));
        assert_eq!(brief["form"], "brief");
        if strip_prose(&brief["input_schema"]) != strip_prose(&entry["inputSchema"]) {
            failures.push(format!("{name}: the brief schema lost structure"));
        }
        if brief.to_string().len() > DEFAULT_REPLY_BUDGET_CHARS {
            failures.push(format!(
                "{name}: brief is {} chars",
                brief.to_string().len()
            ));
        }
        let full = ok(json!({"tool": name, "full": true}));
        if full["served"] != entry {
            failures.push(format!("{name}: the full form is not the served entry"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_tools_brief_form_cuts_each_property_to_its_first_sentence_and_says_how_to_read_it_whole() {
    let brief = ok(json!({"tool": "get_node"}));
    assert_eq!(
        brief["full_form"],
        "`describe_schema` with `tool: \"get_node\"` and `full: true` returns the whole description and \
         input schema, exactly as tools/list serves them on this design."
    );
    assert_eq!(brief["annotations"]["readOnlyHint"], true, "{brief:#}");
    let entry = tools::served::find("get_node").unwrap().entry.as_served();
    let served_about = entry["inputSchema"]["properties"]["include_edges"]["description"]
        .as_str()
        .unwrap();
    let brief_about = brief["input_schema"]["properties"]["include_edges"]["description"]
        .as_str()
        .unwrap();
    assert!(brief_about.len() < served_about.len(), "{brief_about}");
}

/// A design's lessons are read since build 6 of 8, step 3. On a design that holds none the block says so in
/// reflow2's words, but for the tool that hangs a lesson on a rule: `create_node`, where reflow2 names
/// `add_design_rule`, which is not kept (interface 10, section 8). The lessons of a design that holds some are
/// compared with reflow2's in `reflow2_skills_and_instructions.rs`.
#[test]
fn the_lessons_block_of_a_design_that_holds_none_says_so() {
    for args in [
        json!({"tool": "get_node"}),
        json!({"tool": "get_node", "full": true}),
    ] {
        let v = ok(args.clone());
        assert_eq!(v["lessons"]["count"], 0, "{args}");
        assert_eq!(v["lessons"]["items"], json!([]));
        assert_eq!(
            v["lessons"]["none_because"],
            "this design holds no lesson for `get_node`: no DesignRule and no current TemporalFact names it in \
             `steps`. So tools/list serves its description unchanged. A lesson is hung on a tool with \
             record_finding, or with create_node for a DesignRule (`steps`)."
        );
    }
}

/// A half-given or mixed request is a mistake, not a request for everything. reflow2's refusal of a tool not
/// served ends by pointing to `find_tools`, served since build 6, as `callpath` does for an unknown tool.
#[test]
fn describe_schema_refuses_a_tool_mixed_with_the_vocabulary_full_alone_and_a_tool_not_served() {
    assert_eq!(
        describe(json!({"tool": "get_node", "node_type": "Requirement"})),
        Err("describe_schema takes `tool` alone (how to call one served tool), or the vocabulary arguments \
             (`node_type`, or `from` and `to`) — not a mix."
            .into())
    );
    assert_eq!(
        describe(json!({"full": true})),
        Err("`full` only means something with `tool`: it asks for one tool's tools/list entry unaltered. The \
             vocabulary is narrowed with `node_type`, or `from` and `to` together."
            .into())
    );
    assert_eq!(
        describe(json!({"tool": "get_nod"})),
        Err("no tool named `get_nod` is served, so there is nothing to describe. The nearest served names: \
             get_node, get_instructions, get_skill. find_tools finds a tool from a sentence in your own words."
            .into())
    );
    let e = describe(json!({"tool": "no_such_tool"})).expect_err("refused");
    assert!(
        e.starts_with("no tool named `no_such_tool` is served"),
        "{e}"
    );
    // A tool of reflow2's that flo2-core does not keep is not described either.
    let e = describe(json!({"tool": "reconcile_dependencies"})).expect_err("refused");
    assert!(
        e.starts_with("no tool named `reconcile_dependencies` is served"),
        "{e}"
    );
}
