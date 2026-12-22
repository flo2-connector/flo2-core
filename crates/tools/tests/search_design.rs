//! `search_design` answers as reflow2 0.105.0 answers (interface 15; detailed design 5, choice T6), called here as
//! `callpath` calls it: the arguments checked against the published schema first, `budget_chars` taken out, then the
//! handler on a view of a design put together as `host` puts one together.
//!
//! Restated from reflow2 0.105.0's tests of the same tool: in `crates/reflow2-core/tests/search.rs` every test of the
//! `featured` arm; in `crates/reflow2-mcp/tests/tools.rs` `search_finds_the_design_by_its_own_words`;
//! `a_search_hit_carries_its_linked_records.rs`; the three search tests of
//! `crates/reflow2-core/tests/a_superseded_finding_does_not_read_as_current.rs`; the search part of
//! `a_failed_route_reads_back_on_the_wire.rs`; and `every_prose_field_is_searched.rs`'s
//! `a_word_only_a_changes_rationale_holds_is_found`. reflow2 wrote its records through its typed tools; a type
//! whose constructor is not served yet is written here through a batch. Then the tests of what the documents add:
//! the design a linked reference stands for, `tracked_designs` answered for this design only, a reply held to its
//! budget, and an index rebuild reported beside the answer. Hand-made fixtures only.

use std::time::Duration;

use graph::{Expect, Properties, Value as GraphValue, WriterFacts};
use serde_json::{Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler};

/// The type of the one record holding `id`: a link is put with each end's type (owner's word of 2026-12-08).
fn type_of<R: graph::Reader + ?Sized>(reader: &R, id: &str) -> String {
    match reader.record_by_id(id).unwrap() {
        graph::ById::One(record) => record.record_type,
        other => panic!("{id} is not held by one record: {other:?}"),
    }
}

const TODAY: &str = "2026-12-07";

struct Fixture {
    open: Assembled,
}

fn empty() -> Fixture {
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
            Some(("7777777777777777".into(), "search".into())),
        )
        .unwrap(),
    }
}

fn text(pairs: &[(&str, &str)]) -> Properties {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
        .collect()
}

impl Fixture {
    /// Records and links written through one batch, as a constructor not served yet would write them.
    fn put(&self, records: &[(&str, &str, Properties)], links: &[(&str, &str, &str, Properties)]) {
        let mut batch = self
            .open
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        for (t, id, p) in records {
            batch.put_record(t, id, p.clone(), Expect::Either).unwrap();
        }
        for (t, from, to, p) in links {
            let (ft, tt) = (type_of(&batch, from), type_of(&batch, to));
            batch.put_link(t, &ft, from, &tt, to, p.clone()).unwrap();
        }
        batch.commit().unwrap();
    }

    /// The call as `callpath` makes it: refused before it runs when its arguments do not fit the published schema;
    /// `budget_chars` (and a write's `echo`) taken out; then the handler, on a view or in a batch committed only on
    /// a reply. `Err` is a refusal's words.
    fn call(&self, tool: &str, args: Value) -> Result<Value, String> {
        let mut args = args.as_object().cloned().unwrap();
        let entry = captured_entry(tool).unwrap();
        let violations = check(&entry.input_schema, &args);
        if !violations.is_empty() {
            return Err(refusal(tool, &violations, Transport::Session));
        }
        let budget_chars = args.remove("budget_chars").and_then(|v| v.as_u64());
        args.remove("echo");
        let identity = self.open.design().identity();
        let given = Given {
            args,
            design: &identity,
            views: self.open.views(),
            search: self.open.search(),
            budget_chars,
            files: Files::Served,
            today: TODAY.into(),
            transport: tools::arguments::Transport::Session,
            session: Default::default(),
        };
        let answer = match tools::served::find(tool).expect("served").handler {
            Handler::Reads(handler) => handler(&given, &self.open.design().view()),
            Handler::Writes(handler) => {
                let mut batch = self
                    .open
                    .design()
                    .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
                    .unwrap();
                let answer = handler(&given, &mut batch);
                if answer.commits() {
                    batch.commit().unwrap();
                } else {
                    batch.discard();
                }
                answer
            }
            _ => panic!("{tool} imports, or is a tool of `hub`"),
        };
        match answer {
            Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
            Answer::Refusal(w)
            | Answer::BadArguments(w)
            | Answer::BadArgumentsWithData(w, _)
            | Answer::Failure(w) => Err(w),
            other => panic!("{tool}: {other:?}"),
        }
    }

    fn search(&self, args: Value) -> Value {
        self.call("search_design", args).unwrap()
    }
}

fn ids(result: &Value) -> Vec<&str> {
    result["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["node_id"].as_str().unwrap())
        .collect()
}

fn hit<'a>(result: &'a Value, id: &str) -> &'a Value {
    result["hits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|h| h["node_id"] == json!(id))
        .unwrap_or_else(|| panic!("{id} is a hit: {result:#}"))
}

/// reflow2's `thread()`: a project, a requirement and a capability.
fn thread() -> Fixture {
    let f = empty();
    f.put(
        &[
            ("Project", "proj:1", text(&[("name", "Scoreboard")])),
            (
                "Requirement",
                "req:persist",
                text(&[
                    ("name", "The design persists across sessions"),
                    (
                        "statement",
                        "The graph survives restarts so the design outlives any one conversation.",
                    ),
                ]),
            ),
            (
                "Capability",
                "cap:score",
                text(&[
                    ("name", "Track the score"),
                    ("description", "Keeps the running score of the game."),
                ]),
            ),
        ],
        &[],
    );
    f
}

/// reflow2's `worded_like_real_requirements()`: requirements worded as full sentences, and one sharing only common
/// words, so the tests prove ranking and not merely retrieval.
fn worded_like_real_requirements() -> Fixture {
    let f = empty();
    let req = |id: &'static str, name: &str, statement: &str| {
        (
            "Requirement",
            id,
            text(&[("name", name), ("statement", statement)]),
        )
    };
    f.put(
        &[
            ("Project", "proj:1", text(&[("name", "Planner")])),
            req(
                "req:concurrent",
                "Several people can plan against one design without colliding",
                "A team, not a single author, must be able to work on one design at the same time, \
                 with overlapping work surfaced as decidable conflicts rather than last-writer-wins.",
            ),
            req(
                "req:upgrade",
                "A design survives an upgrade of the program",
                "An existing graph opens, or is refused loudly with what to do about it.",
            ),
            req(
                "req:distractor",
                "The core is deterministic and free of model dependencies",
                "One design, one core: the runtime stays neutral to the interaction surface.",
            ),
        ],
        &[],
    );
    f
}

#[test]
fn a_natural_language_question_finds_the_requirement_it_asks_about() {
    let f = worded_like_real_requirements();
    let asked = f.search(
        json!({"query": "multiple people working at the same time collaboration",
                               "node_type": "Requirement"}),
    );
    assert_eq!(ids(&asked).first(), Some(&"req:concurrent"), "{asked:#}");
    let upgrade = f.search(
        json!({"query": "upgrade an existing graph to a new version without losing it",
                                 "node_type": "Requirement"}),
    );
    assert_eq!(ids(&upgrade).first(), Some(&"req:upgrade"), "{upgrade:#}");
}

#[test]
fn one_unmatched_word_does_not_erase_a_real_match() {
    let f = worded_like_real_requirements();
    let bare = f.search(json!({"query": "upgrade", "node_type": "Requirement"}));
    assert_eq!(ids(&bare).first(), Some(&"req:upgrade"));
    let noised = f.search(json!({"query": "upgrade zzzznotaword", "node_type": "Requirement"}));
    assert_eq!(ids(&noised).first(), Some(&"req:upgrade"), "{noised:#}");
}

#[test]
fn a_question_the_design_does_not_answer_still_returns_nothing() {
    let f = worded_like_real_requirements();
    let result = f.search(json!({"query": "hydraulic actuator torque specification",
                                "node_type": "Requirement"}));
    assert!(ids(&result).is_empty(), "{result:#}");
}

#[test]
fn search_finds_nodes_by_their_own_words() {
    let f = thread();
    let result = f.search(json!({"query": "persists across sessions"}));
    assert_eq!(
        result["stale"],
        json!([]),
        "a fresh design has no index drift"
    );
    assert_eq!(ids(&result).first(), Some(&"req:persist"), "{result:#}");
    let first = &result["hits"][0];
    assert_eq!(first["node_type"], "Requirement");
    assert_eq!(first["name"], "The design persists across sessions");
    assert!(first["score"].as_f64().unwrap() > 0.0);
}

#[test]
fn a_type_scope_narrows_without_lying() {
    let f = thread();
    let caps = f.search(json!({"query": "score", "node_type": "Capability"}));
    assert!(!ids(&caps).is_empty(), "the capability mentions score");
    assert!(
        caps["hits"]
            .as_array()
            .unwrap()
            .iter()
            .all(|h| h["node_type"] == "Capability"),
        "{caps:#}"
    );
}

#[test]
fn an_unmatched_query_returns_empty_not_error() {
    let f = thread();
    let result = f.search(json!({"query": "zeppelin"}));
    assert_eq!(result["hits"], json!([]));
    assert_eq!(result["stale"], json!([]));
}

/// An empty result says which empty it is: how many of the design's records the search ran over.
#[test]
fn a_result_says_how_many_nodes_it_searched() {
    let f = thread();
    let miss = f.search(json!({"query": "zeppelin"}));
    assert_eq!(miss["hits"], json!([]));
    assert_eq!(miss["searched"], 3, "every indexed record: {miss:#}");
    let found = f.search(json!({"query": "persists"}));
    assert_eq!(found["searched"], 3);
}

#[test]
fn the_limit_is_visible_in_the_result_and_is_ten_when_none_is_named() {
    let f = thread();
    let one = f.search(json!({"query": "the", "limit": 1}));
    assert_eq!(one["limit"], 1);
    assert!(one["hits"].as_array().unwrap().len() <= 1);
    let default = f.search(json!({"query": "the"}));
    assert_eq!(default["limit"], 10, "the default bound is visible");
}

#[test]
fn a_revised_node_is_found_by_its_new_words_not_its_old_ones() {
    let f = thread();
    f.put(
        &[(
            "Capability",
            "cap:score",
            text(&[
                ("name", "Track the tally"),
                ("description", "Keeps the running tally of the match."),
            ]),
        )],
        &[],
    );
    let new = f.search(json!({"query": "tally", "node_type": "Capability"}));
    assert_eq!(ids(&new).first(), Some(&"cap:score"));
    let old = f.search(json!({"query": "score", "node_type": "Capability"}));
    assert!(!ids(&old).contains(&"cap:score"), "{old:#}");
}

/// reflow2's `a_nameless_hit_shows_an_excerpt_and_a_named_one_keeps_its_name_alone`.
#[test]
fn a_nameless_hit_shows_an_excerpt_and_a_named_one_keeps_its_name_alone() {
    let f = thread();
    let long = format!(
        "Which battery bank does the current state of the pump house use? {}",
        "Every word here is padding so the excerpt has to be cut. ".repeat(6)
    );
    f.put(
        &[(
            "Question",
            "q:battery",
            text(&[("question", &long), ("status", "asked")]),
        )],
        &[],
    );
    let found = f.search(json!({"query": "battery pump"}));
    let q = hit(&found, "q:battery");
    assert_eq!(q["name"], "", "name is unchanged: still empty");
    let excerpt = q["excerpt"]
        .as_str()
        .expect("a nameless hit carries an excerpt");
    assert!(
        excerpt.starts_with("Which battery bank does the current state"),
        "{excerpt}"
    );
    assert!(
        excerpt.ends_with('…'),
        "cut text says it was cut: {excerpt}"
    );
    assert!(excerpt.chars().count() <= 160, "{excerpt}");
    assert_eq!(q["status"], "asked");

    let named = f.search(json!({"query": "persists"}));
    assert!(
        hit(&named, "req:persist").get("excerpt").is_none(),
        "absent on the wire, not null"
    );
}

/// reflow2's `search_finds_the_design_by_its_own_words` (tools.rs), over its `seeded()` design.
#[test]
fn search_finds_the_design_by_its_own_words() {
    let f = empty();
    f.put(
        &[
            ("Project", "proj:sb", text(&[("name", "Softball")])),
            (
                "Requirement",
                "req:physics",
                text(&[
                    ("name", "Realistic physics"),
                    ("statement", "Ball flight must be plausible."),
                ]),
            ),
            (
                "Capability",
                "cap:flight",
                text(&[
                    ("name", "Ball flight"),
                    ("description", "Simulate ball trajectory."),
                ]),
            ),
        ],
        &[("SATISFIES", "cap:flight", "req:physics", Properties::new())],
    );
    let result = f.search(json!({"query": "ball flight plausible"}));
    assert!(ids(&result).contains(&"req:physics"), "{result:#}");
    assert_eq!(result["stale"], json!([]));
    assert_eq!(result["limit"], 10);
    let caps = f.search(json!({"query": "flight", "node_type": "Capability", "limit": 5}));
    assert!(!ids(&caps).is_empty());
    assert!(
        caps["hits"]
            .as_array()
            .unwrap()
            .iter()
            .all(|h| h["node_type"] == "Capability")
    );
    assert_eq!(f.search(json!({"query": "zeppelin"}))["hits"], json!([]));
}

/// `a_search_hit_carries_its_linked_records.rs`, both tests, through the served tools.
#[test]
fn a_hit_names_the_records_linked_to_it_with_the_relation_and_its_direction() {
    let f = empty();
    f.put(&[("Project", "proj:x", text(&[("name", "X")]))], &[]);
    f.call(
        "add_requirement",
        json!({"id": "req:umbrella", "name": "The zebracorn aim",
               "statement": "The whole zebracorn picture."}),
    )
    .unwrap();
    f.call(
        "add_requirement",
        json!({"id": "req:piece", "name": "A piece",
               "statement": "One facet of something larger.",
               "distinct_from": ["req:umbrella"]}),
    )
    .unwrap();
    f.call(
        "create_edge",
        json!({"edge_type": "DECOMPOSES", "from_id": "req:piece", "to_id": "req:umbrella"}),
    )
    .unwrap();
    f.call(
        "create_edge",
        json!({"edge_type": "DEPENDS_ON", "from_id": "req:umbrella", "to_id": "req:piece"}),
    )
    .unwrap();
    let found = f.search(json!({"query": "zebracorn"}));
    let linked = hit(&found, "req:umbrella")["linked"].as_array().unwrap();
    assert!(
        linked
            .iter()
            .any(|l| l
                == &json!({"node_id": "req:piece", "relation": "DECOMPOSES", "direction": "in"})),
        "the piece that DECOMPOSES the hit comes back with it, inbound: {found:#}"
    );
    assert!(
        linked
            .iter()
            .any(|l| l
                == &json!({"node_id": "req:piece", "relation": "DEPENDS_ON", "direction": "out"})),
        "a review relation drawn from the hit comes back outbound: {found:#}"
    );
    assert_eq!(
        linked[0]["direction"], "out",
        "outbound first, as reflow2 orders them"
    );
}

#[test]
fn a_hit_with_nothing_linked_carries_no_linked_field() {
    let f = empty();
    f.put(&[("Project", "proj:x", text(&[("name", "X")]))], &[]);
    f.call(
        "add_requirement",
        json!({"id": "req:alone", "name": "A quokka requirement",
               "statement": "Nothing links to this quokka."}),
    )
    .unwrap();
    let found = f.search(json!({"query": "quokka"}));
    assert!(
        hit(&found, "req:alone").get("linked").is_none(),
        "no links, no field: {found:#}"
    );
}

/// `a_superseded_finding_does_not_read_as_current.rs`: a dated finding about a component, and a later change that
/// says the finding no longer holds.
fn a_finding_and_the_record_that_overturned_it() -> Fixture {
    let f = empty();
    f.put(
        &[
            (
                "Component",
                "cmp:gauge",
                text(&[
                    ("name", "Rain gauge"),
                    ("purpose", "measures rainfall and reports totals"),
                ]),
            ),
            (
                "TemporalFact",
                "fact:the-gauge-cannot-report-totals",
                text(&[
                    ("name", "The gauge cannot report a running total"),
                    ("fact_type", "property"),
                    ("subject_id", "cmp:gauge"),
                    ("statement", "The gauge sends deltas and no running total."),
                    ("valid_from", "2026-08-21"),
                ]),
            ),
            (
                "ChangeEvent",
                "chg:the-gauge-reports-totals",
                text(&[
                    ("name", "The gauge reports a running total"),
                    ("change_type", "new_feature"),
                    ("summary", "The retry path now carries the total."),
                ]),
            ),
        ],
        &[(
            "INVALIDATES",
            "chg:the-gauge-reports-totals",
            "fact:the-gauge-cannot-report-totals",
            text(&[
                ("at", "2026-08-22"),
                (
                    "note",
                    "The gauge carries the total now, so the finding's claim no longer holds.",
                ),
            ]),
        )],
    );
    f
}

#[test]
fn search_says_a_finding_was_superseded_and_names_what_superseded_it() {
    let f = a_finding_and_the_record_that_overturned_it();
    let result = f.search(json!({"query": "running total gauge"}));
    let finding = hit(&result, "fact:the-gauge-cannot-report-totals");
    assert_eq!(finding["superseded_by"], "chg:the-gauge-reports-totals");
    assert_eq!(finding["as_of"], "2026-08-21");
    assert_eq!(
        finding["age_days"], 108,
        "counted to the day the call arrived"
    );
}

#[test]
fn expiring_on_its_own_terms_is_not_the_same_as_being_superseded() {
    let f = a_finding_and_the_record_that_overturned_it();
    f.put(
        &[(
            "TemporalFact",
            "fact:the-gauge-was-offline-in-august",
            text(&[
                ("name", "The gauge was offline through August"),
                ("fact_type", "observation"),
                ("subject_id", "cmp:gauge"),
                ("statement", "No readings arrived."),
                ("valid_from", "2026-08-01"),
                ("valid_to", "2026-08-31"),
            ]),
        )],
        &[],
    );
    let result = f.search(json!({"query": "gauge", "limit": 20}));
    let overturned = hit(&result, "fact:the-gauge-cannot-report-totals");
    assert!(overturned.get("superseded_by").is_some());
    assert!(
        overturned.get("expired").is_none(),
        "not expired, and absent on the wire"
    );
    let lapsed = hit(&result, "fact:the-gauge-was-offline-in-august");
    assert_eq!(lapsed["expired"], true);
    assert!(lapsed.get("superseded_by").is_none());
}

#[test]
fn a_finding_nothing_has_overturned_still_reads_as_current() {
    let f = a_finding_and_the_record_that_overturned_it();
    f.put(
        &[(
            "TemporalFact",
            "fact:the-gauge-drifts-in-frost",
            text(&[
                ("name", "The gauge under-reports in frost"),
                ("fact_type", "property"),
                ("subject_id", "cmp:gauge"),
                ("statement", "Tips stick below freezing."),
                ("valid_from", "2026-08-21"),
            ]),
        )],
        &[],
    );
    let result = f.search(json!({"query": "frost gauge"}));
    let live = hit(&result, "fact:the-gauge-drifts-in-frost");
    assert!(live.get("superseded_by").is_none() && live.get("expired").is_none());
    let undated = hit(&f.search(json!({"query": "rain gauge"})), "cmp:gauge").clone();
    for field in ["as_of", "age_days", "expired", "superseded_by"] {
        assert!(
            undated.get(field).is_none(),
            "an undated record carries no {field}"
        );
    }
}

/// The search part of `a_failed_route_reads_back_on_the_wire.rs`: a failed route is found by its obstacle and says
/// what it was a route to; no other hit carries `route_to`. Its fields are written through a batch, as
/// `add_requirement` takes them with build 4 of 8.
#[test]
fn a_failed_route_is_found_by_its_obstacle_and_names_what_it_was_a_route_to() {
    let f = empty();
    f.put(
        &[
            (
                "Requirement",
                "req:hole",
                text(&[
                    ("name", "Infinitely many prime terms"),
                    ("statement", "The sequence has infinitely many prime terms."),
                ]),
            ),
            (
                "Requirement",
                "req:route-by-congruences",
                text(&[
                    ("name", "Failed route: covering congruences"),
                    (
                        "statement",
                        "Show infinitely many prime terms by a covering system of congruences on the exponent.",
                    ),
                    ("statement_kind", "failed_route"),
                    ("route_to", "req:hole"),
                    (
                        "fails_because",
                        "a covering system proves terms COMPOSITE, never prime: the obstruction points the wrong way",
                    ),
                ]),
            ),
            (
                "Requirement",
                "req:not-a-route",
                text(&[
                    ("name", "A covering system is written down"),
                    ("statement", "The covering system is recorded."),
                    ("route_to", "req:hole"),
                ]),
            ),
        ],
        &[],
    );
    let found = f.search(json!({"query": "covering system composite obstruction"}));
    assert_eq!(
        hit(&found, "req:route-by-congruences")["route_to"],
        "req:hole"
    );
    for h in found["hits"].as_array().unwrap() {
        if h["node_id"] != "req:route-by-congruences" {
            assert!(h.get("route_to").is_none(), "{h:#}");
        }
    }
    assert!(ids(&found).contains(&"req:not-a-route"));
}

/// `every_prose_field_is_searched.rs`: a word only a change's rationale holds is found.
#[test]
fn a_word_only_a_changes_rationale_holds_is_found() {
    let f = empty();
    f.put(
        &[
            ("Project", "proj:1", text(&[("name", "Teardown")])),
            (
                "ChangeEvent",
                "chg:teardowns-wait",
                text(&[
                    ("name", "Teardowns wait for the engine to exit"),
                    ("change_type", "defect_fix"),
                    (
                        "summary",
                        "The tests that stop an engine wait for it to exit before removing its store",
                    ),
                    (
                        "rationale",
                        "CI failed with ENOTEMPTY zqrationaletok while removing the store",
                    ),
                ]),
            ),
        ],
        &[],
    );
    let found = f.search(json!({"query": "zqrationaletok"}));
    assert_eq!(ids(&found).first(), Some(&"chg:teardowns-wait"));
}

/// Detailed design 5, choice T6: a linked record that is a reference names the design and record it stands for.
#[test]
fn a_linked_reference_names_the_design_and_the_record_it_stands_for() {
    let f = empty();
    f.put(
        &[
            (
                "Requirement",
                "req:pump",
                text(&[
                    ("name", "The pump starts"),
                    ("statement", "The pump starts within two seconds."),
                ]),
            ),
            (
                "Resource",
                "xref:abcdabcdabcdabcd:req:power",
                text(&[
                    ("name", "Power is supplied"),
                    ("resource_type", "design-node-reference"),
                    ("design_graph_id", "abcdabcdabcdabcd"),
                    ("design_node_id", "req:power"),
                ]),
            ),
            (
                "Resource",
                "xref:not-a-reference",
                text(&[("name", "A plain resource"), ("resource_type", "power")]),
            ),
        ],
        &[
            (
                "DEPENDS_ON",
                "req:pump",
                "xref:abcdabcdabcdabcd:req:power",
                Properties::new(),
            ),
            (
                "DEPENDS_ON",
                "req:pump",
                "xref:not-a-reference",
                Properties::new(),
            ),
        ],
    );
    let found = f.search(json!({"query": "pump starts"}));
    let linked = hit(&found, "req:pump")["linked"].as_array().unwrap();
    assert_eq!(
        linked[0],
        json!({"node_id": "xref:abcdabcdabcdabcd:req:power", "relation": "DEPENDS_ON", "direction": "out",
               "design": "abcdabcdabcdabcd", "design_node_id": "req:power"})
    );
    assert_eq!(
        linked[1],
        json!({"node_id": "xref:not-a-reference", "relation": "DEPENDS_ON", "direction": "out"})
    );
}

/// What a single design's search answers for `tracked_designs`: this design only, and a note that says so.
#[test]
fn tracked_designs_is_answered_for_this_design_only_with_a_note_that_says_so() {
    let f = thread();
    let plain = f.search(json!({"query": "persists"}));
    assert!(plain.get("tracked_note").is_none());
    let tracked = f.search(json!({"query": "persists", "tracked_designs": true}));
    assert_eq!(tracked["hits"], plain["hits"]);
    let note = tracked["tracked_note"].as_str().unwrap();
    // It pins none, so there is nothing to add, and the reply names no list it does not hold.
    assert!(
        note.starts_with("This design pins no other design"),
        "{note}"
    );
    assert!(tracked.get("not_searched").is_none() && !note.contains("not_searched"));

    // One that pins another names it on every search; asked for the pinned designs, the note says they were not
    // searched and points to the list, which the reply holds (reworded on the owner's word of 2026-12-07: not "many
    // designs", which is false on a person's own machine).
    f.put(
        &[(
            "Resource",
            "dep:b",
            text(&[
                ("name", "valve"),
                ("resource_type", "design-dependency"),
                ("version", "v1"),
                ("dependency_graph_id", "bbbbbbbbbbbbbbbb"),
            ]),
        )],
        &[],
    );
    for args in [
        json!({"query": "persists"}),
        json!({"query": "persists", "tracked_designs": true}),
    ] {
        let found = f.search(args.clone());
        assert_eq!(found["not_searched"][0]["design"], "bbbbbbbbbbbbbbbb");
        assert!(
            found["not_searched_note"]
                .as_str()
                .unwrap()
                .contains("It pins 1 other design(s) it did not look in")
        );
        assert_eq!(
            found.get("tracked_note").is_some(),
            args.get("tracked_designs").is_some()
        );
    }
    let tracked = f.search(json!({"query": "persists", "tracked_designs": true}));
    let note = tracked["tracked_note"].as_str().unwrap();
    assert!(
        note.starts_with("`tracked_designs` was not served")
            && note.contains(
                "This search covered this design only; `not_searched` names its pinned designs."
            )
            && !note.contains("many designs"),
        "{note}"
    );
}

/// reflow2's `held_search`: over `budget_chars`, hits are withheld whole from the tail and named; counts stay.
#[test]
fn a_reply_over_its_budget_withholds_hits_whole_from_the_tail_and_names_them() {
    let f = empty();
    let records: Vec<(&str, String, Properties)> = (0..12)
        .map(|i| {
            (
                "Requirement",
                format!("req:lamp-{i:02}"),
                text(&[
                    ("name", &format!("Lamp {i}")),
                    (
                        "statement",
                        &format!("The lamp {i} lights the porch at dusk."),
                    ),
                ]),
            )
        })
        .collect();
    let rows: Vec<(&str, &str, Properties)> = records
        .iter()
        .map(|(t, id, p)| (*t, id.as_str(), p.clone()))
        .collect();
    f.put(&rows, &[]);
    let whole = f.search(json!({"query": "lamp porch", "limit": 12}));
    assert_eq!(whole["hits"].as_array().unwrap().len(), 12);
    assert!(whole.get("budget").is_none(), "a reply that fits is whole");
    let held = f.search(json!({"query": "lamp porch", "limit": 12, "budget_chars": 1150}));
    let shown = held["hits"].as_array().unwrap();
    assert!(shown.len() < 12 && !shown.is_empty(), "{held:#}");
    assert_eq!(
        shown[..],
        whole["hits"].as_array().unwrap()[..shown.len()],
        "the head is kept whole"
    );
    assert!(serde_json::to_string(&held).unwrap().chars().count() <= 1150);
    let budget = held["budget"].to_string();
    let withheld = &whole["hits"][11]["node_id"];
    assert!(budget.contains(withheld.as_str().unwrap()), "{budget}");
    assert_eq!(held["limit"], 12);
    assert_eq!(held["searched"], 12);
}

/// Detailed design 5, section 5, "Rebuilt": a rebuild is reported beside the answer that made it, and only then.
#[test]
fn an_index_built_again_for_an_answer_is_reported_beside_it_once() {
    let f = thread();
    let first = f.search(json!({"query": "persists"}));
    let later = f.search(json!({"query": "persists"}));
    let reported: Vec<&Value> = [&first, &later]
        .into_iter()
        .filter_map(|r| r.get("index_rebuilt"))
        .collect();
    assert!(reported.len() <= 1, "a rebuild is reported once");
    for r in &reported {
        let sentence = r[0].as_str().unwrap();
        assert!(
            sentence.starts_with("the text index was built again from the design at commit"),
            "{sentence}"
        );
    }
    assert!(later.get("index_rebuilt").is_none());
}

/// A query is any words (interface 15, rule 8): words holding no searchable word answer no hits, and are not
/// refused.
#[test]
fn words_holding_no_searchable_word_answer_no_hits_and_are_not_refused() {
    let f = thread();
    for query in ["", "   ", "\"(*)\" -:+ ~"] {
        let result = f.search(json!({ "query": query }));
        assert_eq!(result["hits"], json!([]), "{query:?}");
    }
}

#[test]
fn a_type_not_in_the_vocabulary_answers_no_hits() {
    let f = thread();
    let result = f.search(json!({"query": "score", "node_type": "Spaceship"}));
    assert_eq!(result["hits"], json!([]));
}
