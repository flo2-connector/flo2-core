//! What is a design's own in how `graph` keeps it, asked through a design opened with [`graph::settings`]: reflow2's
//! words for what is refused, the versions it opens, the times it keeps, a whole number for a declared number, and the
//! content hash reflow2 gives the same record. What any program is given is tested with the shared module.

use std::time::Duration;

use graph::{
    Batch, Design, Expect, GraphError, Identity, Properties, Reader, Reason, Settings, Value,
    Versions, WriterFacts, content_hash, props,
};
use store::stand_in::StandInStore;

fn settings() -> Settings {
    graph::settings(schema::the_schema())
}

fn design() -> Design {
    Design::in_memory(settings(), "0123456789abcdef", "test").unwrap()
}

fn batch(design: &Design) -> Batch {
    design
        .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
        .unwrap()
}

fn req(name: &str) -> Properties {
    props! {"name" => name, "statement" => "It holds."}
}

#[test]
fn each_refusal_comes_back_in_reflow2s_words() {
    let design = design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    let refused = |e: Result<graph::WriteOutcome, GraphError>| e.unwrap_err().to_string();
    assert_eq!(
        refused(b.put_record("Nothing", "x", props! {}, Expect::New)),
        "Unknown node type: Nothing"
    );
    assert_eq!(
        refused(b.put_link(
            "NOTHING",
            "Requirement",
            "req:a",
            "Requirement",
            "req:a",
            props! {}
        )),
        "Unknown edge type: NOTHING"
    );
    assert_eq!(
        refused(b.change_record("Requirement", "req:none", props! {}, &[])),
        "Node not found: Requirement req:none"
    );
    assert_eq!(
        refused(b.put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:a",
            "Requirement",
            "req:none",
            props! {}
        )),
        "Node not found: Requirement req:none"
    );
    // An end named under a type the schema does not declare does not exist under it, in reflow2's words.
    assert_eq!(
        refused(b.put_link(
            "DEPENDS_ON",
            "Gizmo",
            "req:a",
            "Requirement",
            "req:a",
            props! {}
        )),
        "Node not found: Gizmo req:a"
    );
    assert_eq!(
        refused(b.put_record("Requirement", "req:a", req("A"), Expect::New)),
        "Node already exists: Requirement req:a"
    );
    assert_eq!(
        refused(b.put_record("Requirement", "req:b", props! {"name" => "B"}, Expect::New)),
        "Validation error on Requirement.statement: required property is missing"
    );
    assert_eq!(
        refused(b.change_record(
            "Requirement",
            "req:a",
            props! {},
            &["statement".to_string()]
        )),
        "Validation error on Requirement.statement: `statement` is REQUIRED on Requirement and cannot be \
         unset: a null here would leave a node the schema cannot read. Omit the field to keep the stored \
         value, or pass a value."
    );
    let stamp = refused(b.change_record(
        "Requirement",
        "req:a",
        props! {"server_created_at" => "2020-01-01T00:00:00.000000Z"},
        &[],
    ));
    assert!(
        stamp.starts_with(
            "Validation error on Requirement.server_created_at: REFUSED: `server_created_at` is a stamp"
        ),
        "{stamp}"
    );
    let dangling = refused(b.put_record(
        "Question",
        "q:1",
        props! {"question" => "Why?", "asked_of" => "con:nobody"},
        Expect::New,
    ));
    assert!(
        dangling.starts_with(
            "Validation error on Question.asked_of: 'con:nobody' names no node in this design."
        ),
        "{dangling}"
    );
    let itself = b
        .put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:a",
            "Requirement",
            "req:a",
            props! {},
        )
        .unwrap_err();
    assert!(matches!(itself, GraphError::RefusedBySchema(_)));
    assert!(
        itself
            .to_string()
            .starts_with("Validation error on edge DEPENDS_ON.endpoints: 'req:a' cannot be joined to itself by DEPENDS_ON"),
        "{itself}"
    );
    // None of them wrote anything.
    let receipt = b.commit().unwrap();
    assert_eq!(receipt.changes.entries.len(), 1);
}

/// The two times reflow2 does not know are refused in words of their own, put, set and taken off.
#[test]
fn a_property_under_either_later_time_is_refused_in_words_of_its_own() {
    let design = design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    for name in ["server_words_changed_at", "server_answered_at"] {
        let words = format!(
            "Validation error on Requirement.{name}: REFUSED: `{name}` is a time flo2-core keeps itself, from its own \
             clock, beside the two stamps reflow2 records, and a write cannot set or move it. Leave it out; date what \
             you observed in the node's own fields (reported_at, valid_from, acted_at) instead."
        );
        let mut given = req("B");
        given.insert(name.into(), "2026-12-17T09:00:00.000000Z".into());
        let taken_off = [name.to_string()];
        for refused in [
            b.put_record("Requirement", "req:b", given, Expect::New),
            b.change_record("Requirement", "req:a", props! {name => "x"}, &[]),
            b.change_record("Requirement", "req:a", props! {}, &taken_off),
        ] {
            assert_eq!(refused.unwrap_err().to_string(), words);
        }
    }
    b.commit().unwrap();
    let view = design.view();
    let stamps = view.stamps("Requirement", "req:a").unwrap().unwrap();
    assert!(stamps.words.is_some(), "the later times are kept");
}

/// The link a property is drawn as, put against it and deleted from under it.
#[test]
fn a_paired_link_written_directly_is_refused_in_reflow2s_words() {
    let design = design();
    let mut b = batch(&design);
    for id in ["req:a", "req:b"] {
        b.put_record("Requirement", id, req(id), Expect::New)
            .unwrap();
    }
    let fact = props! {"subject_id" => "req:a"};
    b.put_record("TemporalFact", "fact:1", fact, Expect::New)
        .unwrap();
    let stray = b.put_link(
        "HAS_TEMPORAL_FACT",
        "Requirement",
        "req:b",
        "TemporalFact",
        "fact:1",
        props! {},
    );
    assert_eq!(
        stray.unwrap_err().to_string(),
        "HAS_TEMPORAL_FACT req:b -> fact:1 would disagree with TemporalFact.subject_id on 'fact:1', which \
         names 'req:a'. HAS_TEMPORAL_FACT here is the COPY of that property, so the store draws it: set \
         subject_id and the edge follows. To say this TemporalFact ALSO concerns 'req:b', draw ABOUT_ENTITY \
         from 'fact:1' to 'req:b' — that is the edge for it \
         (dec:has-temporal-fact-means-only-the-subject-and-also-concerns-is-about-entity)."
    );
    let deleted = b.delete_link("HAS_TEMPORAL_FACT", "req:a", "fact:1");
    assert_eq!(
        deleted.unwrap_err().to_string(),
        "HAS_TEMPORAL_FACT req:a -> fact:1 is the copy of TemporalFact.subject_id on 'fact:1', which still names \
         'req:a'. The property is the authority and the edge follows it: change subject_id to move the relation."
    );
}

/// The owner's decision of 2026-12-17: a design written under a version the program does not know is refused, newer or
/// not, in words that say what the design has, what the program knows and what to do.
#[test]
fn a_design_written_under_a_version_not_known_is_refused_whether_newer_or_not() {
    let refused = |version: u32| {
        let kept = StandInStore::new(&graph::key_spaces()).unwrap();
        let mut other = settings();
        other.versions = Versions::OneNumber {
            writes: version,
            known: &[0, 2],
        };
        let named = Some(Identity {
            id: "0123456789abcdef".into(),
            name: "test".into(),
        });
        let made = Design::from_store(other, kept.clone(), named).unwrap();
        let mut b = batch(&made);
        b.put_record("Requirement", "req:a", req("A"), Expect::New)
            .unwrap();
        b.commit().unwrap();
        drop(made);
        Design::from_store(settings(), kept, None)
            .expect_err("refused")
            .to_string()
    };
    assert_eq!(schema::the_schema().versions_known(), [1, 2]);
    assert_eq!(
        refused(3),
        "this design is written under schema version 3, and this program knows schema versions 1, 2. Read under a \
         version it was not written under, it could show less than is there, so it was not opened, and nothing in it \
         was changed. Open it with a newer flo2-core, one that knows schema version 3."
    );
    assert_eq!(
        refused(0),
        "this design is written under schema version 0, and this program knows schema versions 1, 2. Read under a \
         version it was not written under, it could show less than is there, so it was not opened, and nothing in it \
         was changed. Open it with the program that wrote it, or with a flo2-core that knows schema version 0."
    );
    assert_eq!(design().made_under(), Some(2));
}

/// The rest of what `graph` refuses: each speaks of a design and not of a store.
#[test]
fn every_other_refusal_has_words_of_a_design() {
    let said = |reason| settings().refusal(reason).to_string();
    let (record_type, property) = ("Requirement".to_string(), "statement".to_string());
    for (reason, words) in [
        (
            Reason::DoesNotExist {
                record_type: None,
                id: "req:a".into(),
            },
            "Node not found: req:a",
        ),
        (
            Reason::BadId { id: "a\0".into() },
            "Invalid node_id: \"a\\0\" holds a zero byte, which no id may hold",
        ),
        (
            Reason::Busy {
                waited: Duration::from_millis(1500),
            },
            "another write held the design for 1500 ms; nothing was written",
        ),
        (
            Reason::NotIndexed {
                record_type: record_type.clone(),
                property: property.clone(),
                by_value: false,
            },
            "Requirement.statement cannot be looked up by value: the schema does not declare it indexed",
        ),
        (
            Reason::NotIndexed {
                record_type,
                property,
                by_value: true,
            },
            "Requirement.statement cannot be looked up by value: only text, whole-number and true-or-false values \
             are indexed",
        ),
        (
            Reason::NoIdentity,
            "the store holds no design's identity, and none was given to write in its first commit",
        ),
        (
            Reason::IdentityMismatch {
                stored: "a".into(),
                given: "b".into(),
            },
            "the store holds the design a, not b",
        ),
        (
            Reason::RegisteredTooLate {
                what: "the rule `r`".into(),
            },
            "the rule `r` was registered after the design was put together; the set is fixed by then",
        ),
        (
            Reason::RuleScopeWrong {
                rule: "r".into(),
                point: "before a link is put",
                type_name: "Requirement".into(),
            },
            "the rule `r` runs before a link is put, and cannot be registered for Requirement",
        ),
        (
            Reason::WrongBatch { ask: "the report" },
            "the report is asked of an import batch only",
        ),
    ] {
        assert_eq!(said(reason), words);
    }
}

/// A whole number for a property declared as a number is written as that number, as reflow2 writes it.
#[test]
fn a_whole_number_is_read_as_the_number_a_property_declares() {
    let design = design();
    let mut b = batch(&design);
    let given = props! {"target_id" => "cmp:a", "dimension" => "reliability", "score" => 1};
    b.put_record("DimensionAssessment", "dim:1", given, Expect::New)
        .unwrap();
    let written = b.record("DimensionAssessment", "dim:1").unwrap().unwrap();
    assert_eq!(written.properties["score"], Value::Float(1.0));
}

#[test]
fn the_content_hash_equals_reflow2s_for_each_record_of_a_sample() {
    // Expected values computed outside Rust: SHA-256 of the properties as compact JSON with sorted keys.
    let design = design();
    let mut b = batch(&design);
    b.put_record(
        "Requirement",
        "req:a",
        props! {"name" => "Auth", "statement" => "Users sign in."},
        Expect::New,
    )
    .unwrap();
    b.put_record(
        "Requirement",
        "req:b",
        props! {"name" => "Ünïcode — dash", "statement" => "中文 text", "status" => "accepted", "priority" => "high"},
        Expect::New,
    )
    .unwrap();
    b.put_record(
        "DimensionAssessment",
        "dim:1",
        props! {"target_id" => "cmp:a", "dimension" => "reliability", "score" => 0.5, "confidence" => 1},
        Expect::New,
    )
    .unwrap();
    b.commit().unwrap();
    let view = design.view();
    let hash = |t: &str, id: &str| view.content_hash(t, id).unwrap().unwrap();
    assert_eq!(
        hash("Requirement", "req:a"),
        "sha256:3ba27fe880f5d1f6c8599c9f3b6edaf765f791326bae8cd2bec553c50516e1e9"
    );
    assert_eq!(
        hash("Requirement", "req:b"),
        "sha256:c33c4537b1c78c7f6c1b98580708c9ef83c25a2476ce90539ccefa128d54a7ed"
    );
    assert_eq!(
        hash("DimensionAssessment", "dim:1"),
        "sha256:afd0c4564a1223df67697c59c9dca9bc05ae094995dbec90aa2fb7b23ef642c9"
    );
    let mut lists = Properties::new();
    lists.insert("name".into(), "Lists".into());
    lists.insert("tags".into(), Value::List(vec!["a".into(), "b".into()]));
    lists.insert("flag".into(), true.into());
    lists.insert("nothing".into(), Value::Null);
    lists.insert("n".into(), Value::Int(-42));
    assert_eq!(
        content_hash(&lists),
        "sha256:1afbc31a6942fc8c4528ce07c2d06eb89d0e7a05a6b37938c78aab6f2613a887"
    );
}

/// The hash an id is made with, and the reckoning of days, as `schema` has them: a module that may not use `schema` asks
/// them here.
#[test]
fn schemas_two_helpers_are_handed_on() {
    assert_eq!(graph::fnv1a("a design"), schema::fnv1a("a design"));
    assert_eq!(graph::dates::parse_day("1970-01-02"), Some(1));
}

/// A design made under the first version is moved to the second by its owner's word, and by nothing else: an accepted decision
/// that names it (detailed design 2, section 3).
#[test]
fn a_design_is_under_the_version_its_store_was_made_under_or_an_accepted_decision_names() {
    use graph::{MOVES_SCHEMA_TO, held_beyond, moves_to, written_under};
    let design = design();
    let mut b = batch(&design);
    let word = |status: &str, to: i64| {
        let mut held =
            props! {"name" => "Risks may be held", "decision" => "Yes.", "status" => status};
        held.insert(MOVES_SCHEMA_TO.into(), Value::Int(to));
        held
    };
    let under = |b: &Batch, but: Option<&str>| written_under(b, Some(1), but).unwrap();
    assert_eq!(under(&b, None), 1);
    b.put_record("Decision", "dec:word", word("proposed", 2), Expect::New)
        .unwrap();
    assert_eq!(under(&b, None), 1, "nobody accepted it yet");
    b.put_record(
        "Decision",
        "dec:word",
        word("accepted", 2),
        Expect::Existing,
    )
    .unwrap();
    assert_eq!((under(&b, None), under(&b, Some("dec:word"))), (2, 1));
    // A design whose store says nothing, or says the newest, is under the newest.
    assert_eq!(written_under(&b, None, None).unwrap(), 2);
    let named = b.record("Decision", "dec:word").unwrap().unwrap();
    assert_eq!(moves_to(&named), Some(2));

    assert!(held_beyond(&b, 1).unwrap().is_empty());
    b.put_record(
        "Risk",
        "risk:rain",
        props! {"name" => "It rains"},
        Expect::New,
    )
    .unwrap();
    assert_eq!(held_beyond(&b, 1).unwrap(), [("Risk", 1)]);
    assert!(held_beyond(&b, 2).unwrap().is_empty());
}
