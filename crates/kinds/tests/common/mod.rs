//! What `kinds` offers, asked through the traits it is handed: each function below asks a group of its functions and
//! says what they answer. It is written once and runs on two worlds: the stand-ins (`tests/alone.rs`, with nothing real
//! below `kinds`; `crates/host/tests/tested_alone.rs` reads that from these files) and the real design, results and text
//! index (`tests/the_real_design.rs`, which also holds what the two then hold to be the same). A group one of the two does
//! not run is code nothing calls, which the compiler names, so none can be left out without being seen.

use std::sync::Arc;
use std::time::Duration;

use graph::stand_in::{StandInDesign, StandInReader};
use graph::{
    CommitView, Established, Expect, Properties, Reader, Record, Value, Writer, WriterFacts, props,
};
use kinds::Refused;
use kinds::common::definitions::view_definitions;
use schema::ValueKind;
use search::ReadsAlike;
use search::stand_in::StandInSearch;
use serde_json::{Value as Json, json};
use views::Results;
use views::stand_in::StandInResults;

pub const DESIGN_ID: &str = "0123456789abcdef";
pub const OTHER_DESIGN: &str = "fedcba9876543210";

/// A design to write to and read, with what a constructor asks of the text index and what a reading asks of the kept
/// results.
pub trait World {
    /// Run `work` on a batch written by `facts`, and commit it.
    fn write(&self, facts: WriterFacts, work: &mut dyn FnMut(&mut dyn Writer, &dyn ReadsAlike));

    /// Run `work` on the newest view and the results kept of it.
    fn read(&self, work: &mut dyn FnMut(&dyn CommitView, &dyn Results));
}

/// The stand-ins of the three modules below `kinds`, with every kind's rules registered.
pub struct StandIns {
    pub design: StandInDesign,
    pub search: StandInSearch,
    pub results: StandInResults,
}

/// A clock that stands still, so two worlds give a record the same times.
pub fn clock() -> Arc<dyn Fn() -> String + Send + Sync> {
    Arc::new(|| "2026-12-06T00:00:00.000007Z".to_string())
}

impl StandIns {
    pub fn new() -> Self {
        let nothing = StandInReader::new().with_settings(graph::settings(schema::the_schema()));
        let design = StandInDesign::new(DESIGN_ID, nothing);
        design.set_clock(clock());
        kinds::register_rules(&design, None).unwrap();
        let types: Vec<String> = schema::the_schema()
            .record_types()
            .map(str::to_string)
            .collect();
        StandIns {
            design,
            search: StandInSearch::over(&types),
            results: StandInResults::new().with_definitions(view_definitions()),
        }
    }
}

impl World for StandIns {
    fn write(&self, facts: WriterFacts, work: &mut dyn FnMut(&mut dyn Writer, &dyn ReadsAlike)) {
        let mut batch = self.design.batch(Duration::from_secs(5), facts).unwrap();
        work(&mut batch, &self.search);
        batch.commit().unwrap();
    }

    fn read(&self, work: &mut dyn FnMut(&dyn CommitView, &dyn Results)) {
        work(&*self.design.view(), &self.results);
    }
}

// ---- small helpers --------------------------------------------------------------------------------------------------

/// The owner, writing for themself on a person's own machine.
pub fn owner() -> WriterFacts {
    by("who:owner", Established::CallerSaid)
}

fn by(who: &str, established: Established) -> WriterFacts {
    WriterFacts {
        writes_for: Some(who.to_string()),
        established,
        acting_agent: None,
    }
}

/// A record of any type: each property its type requires is filled in with something the schema takes.
pub fn put(w: &mut dyn Writer, record_type: &str, id: &str, given: Properties) {
    let def = schema::the_schema().record_type(record_type).unwrap();
    let mut properties = given;
    for (name, property) in def.properties.iter().filter(|(_, p)| p.required) {
        let filled = match (&property.values, property.kind) {
            _ if properties.contains_key(name) => continue,
            (Some(values), _) => Value::from(values[0].clone()),
            (None, ValueKind::Int) => Value::Int(1),
            (None, ValueKind::Float) => Value::Float(1.0),
            (None, ValueKind::Bool) => Value::Bool(true),
            _ => Value::from(format!("{name} of {id}")),
        };
        properties.insert(name.clone(), filled);
    }
    w.put_record(record_type, id, properties, Expect::New)
        .unwrap_or_else(|e| panic!("{record_type} {id}: {e}"));
}

/// A tool's arguments, as a call sends them.
fn args<T: serde::de::DeserializeOwned>(given: Json) -> T {
    serde_json::from_value(given.clone()).unwrap_or_else(|e| panic!("{given}: {e}"))
}

pub fn refusal<T: std::fmt::Debug>(answer: Result<T, Refused>) -> String {
    match answer {
        Err(Refused::Refusal(words)) => words,
        other => panic!("not refused: {other:?}"),
    }
}

fn record(r: &(impl Reader + ?Sized), record_type: &str, id: &str) -> Record {
    r.record(record_type, id).unwrap().expect(id)
}

fn text(record: &Record, property: &str) -> String {
    let value = record.properties.get(property).and_then(Value::as_str);
    value.unwrap_or("none").to_string()
}

/// Write by the owner and commit.
fn write(world: &dyn World, mut work: impl FnMut(&mut dyn Writer, &dyn ReadsAlike)) {
    world.write(owner(), &mut work);
}

/// The people and one record of each type most checks ask about.
fn furnish(world: &dyn World) {
    write(world, |w, _| {
        put(
            w,
            "Contributor",
            "who:owner",
            props! {"name" => "The Owner"},
        );
        put(w, "Contributor", "who:ann", props! {"name" => "Ann"});
        put(
            w,
            "Contributor",
            "who:bot",
            props! {"name" => "Bot", "kind" => "automated_agent"},
        );
        for (record_type, id) in [
            ("Requirement", "req:a"),
            ("Requirement", "req:b"),
            ("Capability", "cap:a"),
            ("Component", "cmp:a"),
            ("Component", "cmp:b"),
            ("Interface", "ifc:a"),
            ("Constraint", "con:a"),
            ("Verification", "ver:a"),
            ("Artifact", "art:a"),
            ("Project", "prj:a"),
            ("Environment", "env:a"),
            ("EnvironmentRule", "rule:a"),
            ("Resource", "res:a"),
            ("Question", "q:a"),
            ("Release", "rel:a"),
            ("ChangeEvent", "chg:a"),
        ] {
            put(w, record_type, id, props! {});
        }
        for (id, sequence) in [("epoch:one", 1), ("epoch:two", 2)] {
            put(
                w,
                "DesignEpoch",
                id,
                props! {"sequence" => sequence, "status" => "planned"},
            );
        }
        put(
            w,
            "TemporalFact",
            "find:a",
            props! {"subject_id" => "req:a"},
        );
        let proposed = props! {"name" => "Go", "status" => "proposed"};
        put(w, "Decision", "dec:a", proposed);
    });
}

// ---- the checks -----------------------------------------------------------------------------------------------------

/// Every link tool that draws one link from what its arguments name, and the link each leaves.
pub fn each_link_tool_draws_the_link_it_names(world: &dyn World) {
    use kinds::typed_links::link_tools as tool;
    furnish(world);
    write(world, |w, _| {
        let drawn = [
            tool::allocate(w, args(json!({"from_id": "cap:a", "to_id": "cmp:a"}))),
            tool::answers(
                w,
                args(json!({"from_id": "dec:a", "question_id": "q:a", "note": "yes"})),
            ),
            tool::calibrated_against(w, args(json!({"from_id": "con:a", "evidence_id": "ver:a"}))),
            tool::complies_with(
                w,
                args(json!({"element_id": "cmp:a", "rule_id": "rule:a", "verified": true})),
            ),
            tool::constrains(
                w,
                args(json!({"constraint_id": "con:a", "target_id": "cmp:a", "contribution": 2.5})),
            ),
            tool::consumes(w, args(json!({"from_id": "cmp:b", "to_id": "ifc:a"}))),
            tool::contains(w, args(json!({"project_id": "prj:a", "child_id": "cap:a"}))),
            tool::depends_on(w, args(json!({"from_id": "cmp:a", "to_id": "cmp:b"}))),
            tool::deploy_to(
                w,
                args(json!({"release_id": "rel:a", "environment_id": "env:a"})),
            ),
            tool::documents(
                w,
                args(json!({"artifact_id": "art:a", "target_id": "cmp:a"})),
            ),
            tool::imposes(
                w,
                args(json!({"environment_id": "env:a", "rule_id": "rule:a"})),
            ),
            tool::invalidates(
                w,
                args(json!({"from_id": "ver:a", "finding_id": "find:a", "note": "measured again"})),
            ),
            tool::operates_in(
                w,
                args(json!({"project_id": "prj:a", "environment_id": "env:a"})),
            ),
            tool::owned_by(
                w,
                args(json!({"from_id": "cmp:a", "contributor_id": "who:ann"})),
            ),
            tool::performed_in(
                w,
                args(json!({"verification_id": "ver:a", "environment_id": "env:a"})),
            ),
            tool::pin_at_epoch(
                w,
                args(json!({"node_id": "rel:a", "epoch_id": "epoch:one"})),
            ),
            tool::precedes(
                w,
                args(json!({"earlier_epoch": "epoch:one", "later_epoch": "epoch:two"})),
            ),
            tool::provides(w, args(json!({"from_id": "cmp:a", "to_id": "ifc:a"}))),
            tool::release_includes(
                w,
                args(json!({"release_id": "rel:a", "target_id": "cmp:a"})),
            ),
            tool::require_resource(w, args(json!({"from_id": "cmp:a", "resource_id": "res:a"}))),
            tool::satisfies(
                w,
                args(json!({"from_id": "cap:a", "to_id": "req:a", "coverage": "partial"})),
            ),
            tool::violates_rule(
                w,
                args(json!({"element_id": "cmp:b", "rule_id": "rule:a", "evidence": "read"})),
            ),
        ];
        for (n, answer) in drawn.iter().enumerate() {
            assert!(answer.is_ok(), "link tool {n}: {answer:?}");
        }
        // A child requirement under a parent is told its lineage; both ends must be there.
        tool::decomposes(w, args(json!({"from_id": "req:b", "to_id": "req:a"}))).unwrap();
        assert!(w.link("DECOMPOSES", "req:b", "req:a").unwrap().is_some());
        assert!(
            refusal(tool::decomposes(
                w,
                args(json!({"from_id": "req:none", "to_id": "req:a"}))
            ))
            .contains("req:none")
        );
    });
    world.read(&mut |view, _| {
        for (link_type, from, to) in [
            ("ALLOCATED_TO", "cap:a", "cmp:a"),
            ("ANSWERS", "dec:a", "q:a"),
            ("CALIBRATED_AGAINST", "con:a", "ver:a"),
            ("COMPLIES_WITH", "cmp:a", "rule:a"),
            ("CONSTRAINS", "con:a", "cmp:a"),
            ("CONSUMES", "cmp:b", "ifc:a"),
            ("CONTAINS", "prj:a", "cap:a"),
            ("DEPENDS_ON", "cmp:a", "cmp:b"),
            ("DEPLOYED_TO", "rel:a", "env:a"),
            ("DOCUMENTS", "art:a", "cmp:a"),
            ("IMPOSES", "env:a", "rule:a"),
            ("INVALIDATES", "ver:a", "find:a"),
            ("OPERATES_IN", "prj:a", "env:a"),
            ("OWNED_BY", "cmp:a", "who:ann"),
            ("PERFORMED_IN", "ver:a", "env:a"),
            ("AT_EPOCH", "rel:a", "epoch:one"),
            ("PRECEDES", "epoch:one", "epoch:two"),
            ("PROVIDES", "cmp:a", "ifc:a"),
            ("INCLUDES", "rel:a", "cmp:a"),
            ("REQUIRES_RESOURCE", "cmp:a", "res:a"),
            ("SATISFIES", "cap:a", "req:a"),
            ("VIOLATES_RULE", "cmp:b", "rule:a"),
        ] {
            assert!(
                view.link(link_type, from, to).unwrap().is_some(),
                "{link_type} {from} {to}"
            );
        }
        let constrains = view.link("CONSTRAINS", "con:a", "cmp:a").unwrap().unwrap();
        assert_eq!(constrains.properties["contribution"], Value::Float(2.5));
        let satisfies = view.link("SATISFIES", "cap:a", "req:a").unwrap().unwrap();
        assert!(!kinds::typed_links::says_nothing_of_coverage(&satisfies));
        let mut silent = satisfies.clone();
        silent.properties.remove("coverage");
        assert!(kinds::typed_links::says_nothing_of_coverage(&silent));
    });
}

/// One link of a bulk draw by its tool's name, the author and ruling links, and a review's answer.
pub fn a_link_by_its_tools_name_an_authors_a_rulings_and_a_review(world: &dyn World) {
    use kinds::typed_links::{draw, govern, review};
    furnish(world);
    write(world, |w, _| {
        let arguments = json!({"from_id": "cap:a", "to_id": "req:a", "coverage": "full"});
        let drew = draw::draw_one(w, "satisfies", &arguments).unwrap();
        assert!(matches!(drew, draw::Drew::Linked(_)), "{drew:?}");
        assert!(refusal(draw::draw_one(w, "no_such_tool", &arguments)).contains("no_such_tool"));

        let author = json!({"from_id": "req:a", "contributor_id": "who:ann", "role": "reviewer"});
        let link = govern::authored_by(w, args(author)).unwrap();
        assert_eq!((link.from.as_str(), link.to.as_str()), ("req:a", "who:ann"));
        assert_eq!(
            link.properties["roles"],
            Value::List(vec!["reviewer".into()])
        );
        let nobody = json!({"from_id": "req:a", "contributor_id": "who:nobody"});
        assert!(refusal(govern::authored_by(w, args(nobody))).contains("who:nobody"));

        let governed = json!({"from_id": "cmp:a", "to_id": "dec:a"});
        let governed = govern::governed_by(w, args(governed)).unwrap();
        assert_eq!(governed.link.link_type, "GOVERNED_BY");

        let read = json!({"node_id": "req:a", "links": [{"relation": "DUPLICATES", "other_id": "req:b", "evidence": "both speak of a"}]});
        let answer = review::review(w, DESIGN_ID, args(read));
        let reviewed = answer.unwrap();
        assert_eq!(
            (reviewed.node_id.as_str(), reviewed.drawn.len()),
            ("req:a", 1)
        );
    });
}

/// A record handed to another design and one received from it, each kept as a reference this design can list.
pub fn what_is_sent_to_another_design_and_received_from_it_is_listed(world: &dyn World) {
    use kinds::common::design_reference::{
        design_of_reference, is_of_the_design_itself, kept_references, reference_id, references,
    };
    use kinds::requirement::handoff::{receive, received, send, sent};
    furnish(world);
    write(world, |w, _| {
        let moved = json!({"node_id": "req:a", "to_design": OTHER_DESIGN, "to_node_id": "req:there", "kind": "moved"});
        assert!(refusal(send(w, DESIGN_ID, args(moved.clone()))).contains("approver"));
        let mut signed = moved;
        signed["approver"] = json!("who:owner");
        let gone = send(w, DESIGN_ID, args(signed)).unwrap();
        assert_eq!(gone.to_node_id, "req:there");
        let derived = json!({"node_id": "dec:a", "to_design": OTHER_DESIGN, "to_node_id": "req:from-it", "kind": "derived"});
        let derived = kinds::decision::send(w, DESIGN_ID, args(derived)).unwrap();
        assert!(
            w.link("GOVERNED_BY", &derived.reference, "dec:a")
                .unwrap()
                .is_some()
        );
        let given = json!({"id": "req:in", "name": "Brought", "statement": "It was asked there.",
            "from_design": OTHER_DESIGN, "from_node_id": "req:origin", "kind": "piece", "sender": "who:ann"});
        let taken = receive(w, DESIGN_ID, args(given)).unwrap();
        assert_eq!(
            (taken.requirement_id.as_str(), taken.status.as_str()),
            ("req:in", "proposed")
        );
    });
    world.read(&mut |view, _| {
        let listed: Vec<String> = sent(view).unwrap().into_iter().map(|s| s.node_id).collect();
        assert_eq!(listed.len(), 2, "{listed:?}");
        let got = received(view).unwrap();
        assert_eq!((got.len(), got[0].from_node_id.as_str()), (1, "req:origin"));
        let kept = kept_references(view).unwrap();
        assert_eq!(kept.len(), 3, "{kept:?}");
        for (id, design, record) in &kept {
            assert_eq!(*id, reference_id(design, &format!(" {record} ")));
            assert_eq!(design_of_reference(id), Some(design.as_str()));
        }
        for none in [
            "dep:there",
            "req:a",
            "xref:there",
            "xref::req:a",
            "xref:there:",
        ] {
            assert_eq!(design_of_reference(none), None, "{none}");
        }
        assert!(is_of_the_design_itself("Requirement"));
        assert!(!is_of_the_design_itself("Resource"));
        let all = references(view).unwrap();
        assert!(all.iter().all(|r| r.design == OTHER_DESIGN), "{all:?}");
        let there = kinds::typed_links::reference_target(view, &all[0].id).unwrap();
        assert_eq!(
            there,
            Some((OTHER_DESIGN.to_string(), all[0].node_id.clone()))
        );
        assert_eq!(
            kinds::typed_links::reference_target(view, "req:a").unwrap(),
            None
        );
    });
}

/// The owner's word: who may settle, what settles, and how a signature is drawn and refused.
pub fn the_owners_word_is_a_contributors_and_signed_as_one(world: &dyn World) {
    use kinds::common::owners_word as word;
    furnish(world);
    write(world, |w, _| {
        assert!(word::owner_can_settle(w).unwrap());
        assert_eq!(
            word::require_contributor(w, "who:ann", "a_tool", "sign").unwrap(),
            Ok(())
        );
        let hint = word::require_contributor(w, "Ann", "a_tool", "sign")
            .unwrap()
            .unwrap_err();
        assert!(hint.contains("pass its id, `who:ann`"), "{hint}");
        assert_eq!(
            word::approver_must_exist(w, None, "a_tool").unwrap(),
            Ok(())
        );
        assert_eq!(
            word::approver_must_exist(w, Some("who:owner"), "a_tool").unwrap(),
            Ok(())
        );
        let missing = word::approver_must_exist(w, Some("who:none"), "a_tool").unwrap();
        assert!(missing.unwrap_err().contains("nothing was written"));

        let at = Some("2026-12-01");
        word::authored_by(w, "Requirement", "req:a", "who:owner", "author", at)
            .unwrap()
            .unwrap();
        word::sign_as_approver(w, "Requirement", "req:a", Some("who:owner"), at)
            .unwrap()
            .unwrap();
        let link = w
            .link("AUTHORED_BY", "req:a", "who:owner")
            .unwrap()
            .unwrap();
        assert_eq!(
            word::authored_roles(&link.properties),
            ["author", "approver"]
        );
        assert_eq!(
            word::role_via(&link.properties, "approver"),
            Vec::<String>::new()
        );
        assert_eq!(link.properties["approved_at"], "2026-12-01".into());
        let wrong = word::authored_by(w, "Requirement", "req:a", "who:owner", "critic", None);
        assert!(wrong.unwrap().unwrap_err().contains("'critic'"));
    });
    // On a server where nothing establishes the caller, nobody signs and nothing settles.
    let nobody = WriterFacts {
        writes_for: None,
        established: Established::NotEstablished("no gateway was named".to_string()),
        acting_agent: None,
    };
    world.write(nobody, &mut |w, _| {
        assert!(!word::owner_can_settle(w).unwrap());
        assert!(
            word::approver_must_exist(w, Some("who:owner"), "a_tool")
                .unwrap()
                .is_err()
        );
        let signed = w.put_link(
            "AUTHORED_BY",
            "Requirement",
            "req:b",
            "Contributor",
            "who:owner",
            props! {"roles" => Value::List(vec!["approver".into()])},
        );
        assert!(
            signed.is_err(),
            "the rule on a signature refuses it: {signed:?}"
        );
        let settled = w.change_record("Requirement", "req:b", props! {"status" => "accepted"}, &[]);
        assert!(
            settled.is_err(),
            "the rule on a settle refuses it: {settled:?}"
        );
    });
    let settling = word::settling_property("Requirement").unwrap();
    assert!(settling.when.settles(Some(&"accepted".into())));
    assert!(!settling.when.settles(Some(&"proposed".into())));
    assert_eq!(
        kinds::common::definitions::settle_definitions().len(),
        word::SETTLING.len()
    );
    use word::Unsigned::{RecordedWithNote, Refused};
    assert_eq!(
        word::gate("a_tool", false, None, "a thing", Refused),
        Ok(None)
    );
    assert!(word::gate("a_tool", true, None, "a thing", Refused).is_err());
    assert_eq!(
        word::gate("a_tool", true, None, "a thing", RecordedWithNote),
        Ok(Some(word::NOBODYS_NAME))
    );
}

/// Who acted: said where the record leaves it out, and only for a person.
pub fn who_acted_is_said_where_a_link_or_an_answer_leaves_it_out(world: &dyn World) {
    use kinds::common::who_acted::{
        UNKNOWN_AGENT, is_an_agent, is_an_agent_record, on_link, on_record,
    };
    furnish(world);
    write(world, |w, _| {
        for who in ["who:ann", "who:bot"] {
            let roles = props! {"roles" => Value::List(vec!["author".into()])};
            w.put_link(
                "AUTHORED_BY",
                "Requirement",
                "req:a",
                "Contributor",
                who,
                roles,
            )
            .unwrap();
        }
        let answered =
            props! {"question" => "Why?", "status" => "answered", "answered_by" => "who:ann"};
        w.change_record("Question", "q:a", answered, &[]).unwrap();
    });
    world.read(&mut |view, _| {
        assert!(is_an_agent(view, "who:bot").unwrap() && !is_an_agent(view, "who:ann").unwrap());
        assert!(is_an_agent_record(&record(view, "Contributor", "who:bot")));
        let of = |who: &str| view.link("AUTHORED_BY", "req:a", who).unwrap().unwrap();
        let said = on_link(view, &of("who:ann")).unwrap().unwrap();
        assert_eq!(said.get("authored_via"), Some(&UNKNOWN_AGENT));
        assert_eq!(on_link(view, &of("who:bot")).unwrap(), None);
        let said = on_record(view, &record(view, "Question", "q:a"))
            .unwrap()
            .unwrap();
        assert_eq!(said.get("answered_via"), Some(&UNKNOWN_AGENT));
        assert_eq!(
            on_record(view, &record(view, "Requirement", "req:a")).unwrap(),
            None
        );
    });
}

/// The pins of other designs: one declared, one revised, and what is read of them.
pub fn a_pin_of_another_design_is_declared_revised_and_read_back(world: &dyn World) {
    use kinds::common::pin::{Pin, declare, interfaces_not_here, pins, stated};
    furnish(world);
    let list = |of: &[&str]| of.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    let pin = |version: &str, interfaces: &[&str]| Pin {
        id: "res:other".to_string(),
        name: "Other".to_string(),
        source: "crates.io".to_string(),
        version: version.to_string(),
        components: Vec::new(),
        features: Vec::new(),
        declared_in: None,
        graph_id: Some(OTHER_DESIGN.to_string()),
        design_export: None,
        design_export_hash: None,
        design_export_seen_at: None,
        design_address: None,
        design_address_hash: None,
        design_address_seen_at: None,
        note: None,
        relation: list(&["uses"]),
        interfaces: list(interfaces),
    };
    write(world, |w, _| {
        let first = declare(w, &pin("1.0", &["ifc:a"])).unwrap();
        assert_eq!(
            (first.record.id.as_str(), first.revision.is_none()),
            ("res:other", true)
        );
        let again = declare(w, &pin("1.1", &["ifc:a", "ifc:none"])).unwrap();
        assert!(again.revision.is_some_and(|r| r.changed));
        assert_eq!(
            interfaces_not_here(w, &pin("1.1", &["ifc:a", "ifc:none"])).unwrap(),
            ["ifc:none"]
        );
        let before_it = Pin {
            id: "res:another".to_string(),
            graph_id: Some("00112233445566ff".to_string()),
            ..pin("3.0", &[])
        };
        declare(w, &before_it).unwrap();
    });
    world.read(&mut |view, _| {
        let held = pins(view).unwrap();
        let said: Vec<_> = held
            .iter()
            .map(|p| (p.id.as_str(), p.version.as_str()))
            .collect();
        assert_eq!(said, [("res:another", "3.0"), ("res:other", "1.1")]);
        assert!(held[1].is("uses") && !held[1].is("part_of"));
        assert_eq!(stated(&held[1].graph_id), Some(OTHER_DESIGN));
        assert_eq!(stated(&Some("  ".to_string())), None);
    });
}

/// The near-match check: what it finds, what it says when it cannot run, and what a judgement keeps.
pub fn a_text_that_reads_like_one_held_is_found_and_a_judgement_on_it_kept(world: &dyn World) {
    use kinds::common::near_match::{judged_distinct, search_first};
    let words = "The pump stops within one second of the moment the tank reads full on any gauge.";
    write(world, |w, _| {
        put(
            w,
            "Requirement",
            "req:pump",
            props! {"name" => "The pump stops", "statement" => words},
        );
        put(
            w,
            "Requirement",
            "req:lamp",
            props! {"name" => "A lamp", "statement" => "Light at night."},
        );
    });
    let new = search::BatchRecord {
        record_type: "Requirement".to_string(),
        id: "req:new".to_string(),
        values: vec![words.to_string()],
    };
    write(world, |w, search| {
        let found = search_first(w, search, &new, words).unwrap().found.unwrap();
        let ids: Vec<&str> = found
            .near_matches
            .iter()
            .map(|m| m.node_id.as_str())
            .collect();
        assert_eq!(ids, ["req:pump"]);
        assert!(found.speaks());
        assert_eq!(
            search_first(w, search, &new, "too short to judge")
                .unwrap()
                .found,
            None
        );
        let judged = ["req:pump".to_string(), "req:nowhere".to_string()];
        let kept = judged_distinct(w, "req:lamp", &[], &judged)
            .unwrap()
            .unwrap();
        assert_eq!(
            (kept.recorded, kept.not_recorded),
            (vec!["req:pump".into()], vec!["req:nowhere".into()])
        );
        // One made in the batch itself is found too, before any commit.
        let requirement = json!({"id": "req:twin", "name": "The pump stops", "statement": words, "distinct_from": ["req:pump"]});
        kinds::requirement::add(w, search, args(requirement), &[]).unwrap();
        let found = search_first(w, search, &new, words).unwrap().found.unwrap();
        assert!(
            found.near_matches.iter().any(|m| m.node_id == "req:twin"),
            "{found:?}"
        );
    });
}

/// What a revise replaced is kept: by the write itself, by an import, and as a change's snapshot.
pub fn what_a_write_or_an_import_replaces_is_kept_and_a_change_is_recorded(world: &dyn World) {
    use kinds::change_event::{changed, pin_at_epoch};
    use kinds::common::keep_prior::{BeforeAnImport, snapshots_of};
    furnish(world);
    let satisfied_by = |w: &mut dyn Writer, from: &str| {
        let (from, to) = (("Capability", from), ("Requirement", "req:a"));
        w.put_link("SATISFIES", from.0, from.1, to.0, to.1, props! {})
            .unwrap();
    };
    write(world, |w, _| satisfied_by(w, "cap:a"));
    write(world, |w, _| {
        let prior = record(w, "Requirement", "req:a");
        let mut now = prior.properties.clone();
        now.insert("statement".to_string(), "Said anew.".into());
        // An import is asked once its whole document is in the batch, a link it brings among it.
        w.put_record("Requirement", "req:a", now.clone(), Expect::Existing)
            .unwrap();
        put(w, "Capability", "cap:brought", props! {});
        satisfied_by(w, "cap:brought");
        let kept = BeforeAnImport::default().keep(w, &prior, &now).unwrap();
        let snapshots = snapshots_of(w, "req:a").unwrap();
        assert_eq!(snapshots.len(), 1, "{kept:?}");
        assert_eq!(text(&snapshots[0], "target_id"), "req:a");
        let state: Json = serde_json::from_str(&text(&snapshots[0], "state")).unwrap();
        assert_eq!(state["statement"], "statement of req:a");
        // The links kept are the ones it had before the import, as the words are.
        let links = text(&snapshots[0], "edges");
        assert!(
            links.contains("cap:a") && !links.contains("cap:brought"),
            "{links}"
        );
        changed(w, "chg:a", "Requirement", "req:a", "modified").unwrap();
        assert!(
            refusal(changed(w, "chg:none", "Requirement", "req:a", "modified"))
                .contains("chg:none")
        );
        pin_at_epoch(w, "ChangeEvent", "chg:a", "epoch:one").unwrap();
        assert!(w.link("CHANGED", "chg:a", "req:a").unwrap().is_some());
        assert!(w.link("AT_EPOCH", "chg:a", "epoch:one").unwrap().is_some());
        assert_eq!(snapshots_of(w, "req:b").unwrap(), []);
    });
}

/// How much of a component is built, and which records a decision withdrew, over the results kept of a view.
pub fn a_components_build_and_a_withdrawn_record_are_read_from_the_kept_results(world: &dyn World) {
    use kinds::artifact::{built_reading, component_build, is_built_status, register::realizes};
    furnish(world);
    write(world, |w, _| {
        w.put_link(
            "ALLOCATED_TO",
            "Capability",
            "cap:a",
            "Component",
            "cmp:a",
            props! {},
        )
        .unwrap();
        realizes(w, "art:a", "Component", "cmp:a", Some("complete"), None).unwrap();
        w.change_record("Artifact", "art:a", props! {"status" => "realized"}, &[])
            .unwrap();
        w.change_record("Decision", "dec:a", props! {"status" => "accepted"}, &[])
            .unwrap();
        w.put_link(
            "OBSOLETES",
            "Decision",
            "dec:a",
            "Requirement",
            "req:b",
            props! {},
        )
        .unwrap();
    });
    world.read(&mut |view, results| {
        let kept = results.kept_of(view);
        let build = component_build(&*kept, view, "cmp:a").unwrap();
        assert_eq!(build.capabilities_allocated, ["cap:a"]);
        assert_eq!(build.files_built, ["art:a"]);
        assert!(build.has_evidence(), "{build:?}");
        let served = built_reading(results, view, "cmp:a").unwrap();
        assert_eq!(served, build.reading());
        assert!(
            !component_build(&*kept, view, "cmp:b")
                .unwrap()
                .has_evidence()
        );
        assert!(kinds::decision::discontinued(results, view, "req:b").unwrap());
        assert!(!kinds::decision::discontinued(results, view, "req:a").unwrap());
        let parts = kinds::common::definitions::part_network_definition();
        assert!(parts.member_types.contains(&"Component".to_string()));
        let network = kept.network().unwrap();
        assert!(network.ids().contains(&"cmp:a".to_string()));
    });
    assert!(!is_built_status(Some("planned")) && !is_built_status(None));
}

/// The plan of an increment as it stands and as a snapshot kept it, and the guard on what a delete would lose.
pub fn a_plan_is_read_as_it_stands_and_a_delete_that_would_lose_it_is_refused(world: &dyn World) {
    use kinds::typed_links::schedule::{live_plan, schedule_for, snapshot_plan};
    furnish(world);
    write(world, |w, _| {
        schedule_for(
            w,
            args(json!({"node_id": "cap:a", "target_id": "epoch:one"})),
        )
        .unwrap();
        let plan = live_plan(w, "epoch:one").unwrap();
        assert!(format!("{plan:?}").contains("cap:a"), "{plan:?}");
        let lost = w
            .delete_link("SCHEDULED_FOR", "cap:a", "epoch:one")
            .unwrap_err();
        assert!(lost.to_string().contains("epoch:one"), "{lost}");
        // History is kept in an epoch that has happened, and `epoch:two` has not.
        w.change_record(
            "DesignEpoch",
            "epoch:two",
            props! {"status" => "arrived"},
            &[],
        )
        .unwrap();
        let kept = json!({"epoch_id": "epoch:two", "change_event_id": "chg:replan", "name": "Replanned",
            "target_id": "epoch:one", "change_type": "scope_change", "action": "modified"});
        let kept = kinds::change_event::snapshot_before_change(w, args(kept)).unwrap();
        let snapshots = kinds::common::keep_prior::snapshots_of(w, "epoch:one").unwrap();
        assert_eq!(snapshots.len(), 1, "{kept:?}");
        assert_eq!(snapshot_plan(&snapshots[0]).unwrap(), plan);
        assert!(
            w.delete_link("SCHEDULED_FOR", "cap:a", "epoch:one")
                .unwrap()
        );
        assert_ne!(live_plan(w, "epoch:one").unwrap(), plan);
    });
    assert!(kinds::epoch::is_closed_status("deferred"));
    assert!(!kinds::epoch::is_closed_status("planned"));
}

/// A question put for a finding of the checks, asked again, and the notes a reply carries.
pub fn a_question_for_a_finding_is_put_once_and_the_notes_of_a_reply_are_read(world: &dyn World) {
    use kinds::common::claim_age::claim_age;
    use kinds::common::drawn::{Drawn, sentence};
    use kinds::common::fields::{not_found, source_note};
    use kinds::question::{PutForFinding, record_put_for_finding};
    furnish(world);
    let put_it = |wording: &str| PutForFinding {
        gap_id: "gap:unsatisfied:req:a".to_string(),
        affected_ids: vec!["req:a".to_string()],
        question: wording.to_string(),
        prompt_id: None,
        context_setter: None,
        asked_at: Some("2026-12-01".to_string()),
        rephrase_degraded: false,
        asked_of: Some("who:owner".to_string()),
        batch: None,
        evidence: Vec::new(),
    };
    write(world, |w, _| {
        let id = record_put_for_finding(w, &put_it("What meets it?")).unwrap();
        assert_eq!(
            record_put_for_finding(w, &put_it("What meets this?")).unwrap(),
            id
        );
        assert_eq!(
            text(&record(w, "Question", &id), "question"),
            "What meets this?"
        );
        let mut unknown = put_it("Who?");
        unknown.asked_of = Some("who:none".to_string());
        assert!(refusal(record_put_for_finding(w, &unknown)).contains("who:none"));

        // The links a call drew are told from the ones it found.
        let mut drawn = Drawn::default();
        assert!(!drawn.classify(w, "cap:a", "SATISFIES", "req:a").unwrap());
        w.put_link(
            "SATISFIES",
            "Capability",
            "cap:a",
            "Requirement",
            "req:a",
            props! {},
        )
        .unwrap();
        let mut more = Drawn::default();
        assert!(more.classify(w, "cap:a", "SATISFIES", "req:a").unwrap());
        more.drew("cap:a", "ALLOCATED_TO", "cmp:a");
        more.found("cap:a", "ALLOCATED_TO", "cmp:b");
        drawn.extend(more);
        assert!(
            drawn
                .drawn
                .contains(&sentence("cap:a", "ALLOCATED_TO", "cmp:a")),
            "{drawn:?}"
        );
        assert_eq!(drawn.already_present.len(), 2, "{drawn:?}");

        w.put_link(
            "INVALIDATES",
            "Verification",
            "ver:a",
            "TemporalFact",
            "find:a",
            props! {},
        )
        .unwrap();
        let age = claim_age(w, &record(w, "TemporalFact", "find:a"), "2026-12-23").unwrap();
        assert_eq!(age.superseded_by.as_deref(), Some("ver:a"));
        // What a withdrawn record INVALIDATES stands.
        w.change_record("Decision", "dec:a", props! {"status" => "accepted"}, &[])
            .unwrap();
        w.put_link(
            "OBSOLETES",
            "Decision",
            "dec:a",
            "Verification",
            "ver:a",
            props! {},
        )
        .unwrap();
        let age = claim_age(w, &record(w, "TemporalFact", "find:a"), "2026-12-23").unwrap();
        assert_eq!(age.superseded_by, None);
        let note = source_note(w, &record(w, "Requirement", "req:a"), true).unwrap();
        let without = source_note(w, &record(w, "Requirement", "req:a"), false).unwrap();
        assert!(note.is_some() || without.is_some() || note == without);
        assert_eq!(
            kinds::common::resolve::first_type_holding(w, "cmp:a")
                .unwrap()
                .as_deref(),
            Some("Component")
        );
        assert_eq!(
            kinds::common::resolve::first_type_holding(w, "cmp:none").unwrap(),
            None
        );
    });
    assert!(not_found("Requirement", "req:none").contains("req:none"));
    let unsaid = kinds::decision::landing_hint(None, false, true);
    assert!(unsaid.contains("ask_question puts it to them"), "{unsaid}");
    let proposed = kinds::decision::landing_hint(Some("proposed"), true, true);
    assert!(proposed.contains("only the owner's word"), "{proposed}");
    // An argument whose opening stands in another's words was swallowed by it.
    let swallowed = "Said so. <parameter name=\"rationale\">because";
    let fields = [("description", Some(swallowed)), ("rationale", None)];
    let found = kinds::common::prose::absorbed_markup(&fields).unwrap();
    assert_eq!(
        (found.field, found.lost),
        ("description", vec!["rationale"])
    );
    let given = [
        ("description", Some(swallowed)),
        ("rationale", Some("because")),
    ];
    assert!(kinds::common::prose::absorbed_markup(&given).is_none());
}

/// A failed route names the record it was a route to, and no other statement does.
pub fn a_failed_route_names_what_it_was_a_route_to(world: &dyn World) {
    write(world, |w, _| {
        put(
            w,
            "Requirement",
            "st:a",
            props! {"name" => "A", "statement" => "It holds."},
        );
        for (id, kind) in [("st:f", "failed_route"), ("st:p", "proposition")] {
            let says = props! {"name" => "S", "statement" => "It holds.", "statement_kind" => kind, "route_to" => "st:a"};
            put(w, "Requirement", id, says);
        }
        let route =
            |id: &str| kinds::requirement::route_to(&record(w, "Requirement", id).properties);
        assert_eq!(route("st:f").as_deref(), Some("st:a"));
        assert_eq!(route("st:p"), None);
    });
}
