//! The asks of `graph` that no check of its interfaces makes, each asked here once, on `store`'s stand-in: until
//! 2026-12-23 only the modules above it, or a test inside it on the real in-memory store, asked them.

mod common;

use std::path::Path;
use std::sync::{Arc, Mutex};

use common::{all, batch, batch_for, cap, design, req};
use graph::{ById, Expect, Fields, GraphError, ReadCounter, ReadKind, Reader, Rule, Scope, props};

#[test]
fn a_batch_says_who_writes_and_counts_its_reads_and_the_design_counts_its_batches() {
    let design = design();
    assert_eq!(design.batches_opened(), 0);
    let mut b = batch_for(&design, "con:someone");
    assert_eq!(b.writer_facts().writes_for.as_deref(), Some("con:someone"));
    let counter = ReadCounter::default();
    b.set_counter(counter.clone());
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    let before = counter.get(ReadKind::Record);
    assert!(b.record("Requirement", "req:a").unwrap().is_some());
    assert_eq!(counter.get(ReadKind::Record), before + 1);
    b.commit().unwrap();
    batch(&design).discard();
    assert_eq!(design.batches_opened(), 2);
}

#[test]
fn an_id_answers_its_one_record_and_nothing_when_none_or_two_hold_it() {
    let design = design();
    let mut b = batch(&design);
    b.put_record("Requirement", "one", req("A"), Expect::New)
        .unwrap();
    b.put_record("Requirement", "two", req("B"), Expect::New)
        .unwrap();
    b.put_record("Capability", "two", cap("C"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    let view = design.view();
    let one = |id: &str| view.record_by_id(id).unwrap().one().map(|r| r.record_type);
    assert_eq!(one("one").as_deref(), Some("Requirement"));
    assert_eq!(one("two"), None);
    assert_eq!(one("none"), None);
    assert_eq!(view.record_by_id("none").unwrap(), ById::Absent);
}

#[test]
fn the_full_text_properties_and_their_mark_are_the_schemas_in_a_view_and_in_a_batch() {
    let design = design();
    let schema = schema::the_schema();
    let (view, b) = (design.view(), batch(&design));
    let readers: [&dyn Reader; 2] = [&view, &b];
    for reader in readers {
        assert_eq!(reader.fulltext_mark(), schema.fulltext_mark());
        let names = reader.fulltext_properties("Requirement").unwrap();
        assert!(names.iter().any(|name| name == "statement"), "{names:?}");
        assert!(reader.fulltext_properties("NoSuchType").is_err());
    }
}

#[test]
fn links_held_in_memory_are_the_links_read_from_the_store() {
    let design = design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.put_record("Capability", "cap:x", cap("X"), Expect::New)
        .unwrap();
    b.put_link(
        "SATISFIES",
        "Capability",
        "cap:x",
        "Requirement",
        "req:a",
        props! {},
    )
    .unwrap();
    b.commit().unwrap();
    let read = all(design.view().links_in("req:a", None));
    let view = design.view();
    view.hold_links();
    assert_eq!(read.len(), 1);
    assert_eq!(all(view.links_in("req:a", None)), read);
}

#[test]
fn a_rule_set_lists_its_rules_once_sealed_and_a_rule_is_told_the_type_written() {
    let design = design();
    let told = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&told);
    let after = Rule::after_write("notes the type", Scope::of("Requirement"), {
        move |_, written, _| {
            seen.lock().unwrap().push(written.type_name().to_string());
            Ok(Fields::new())
        }
    });
    design.register_rule(after).unwrap();
    assert!(design.rules().is_none(), "nothing is fixed before the seal");
    design.seal();
    let rules = design.rules().expect("sealed").listed();
    assert_eq!(rules.len(), 1);
    assert_eq!(
        (rules[0].0, rules[0].2),
        ("notes the type", Some("Requirement"))
    );
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    assert_eq!(*told.lock().unwrap(), ["Requirement"]);
}

#[test]
fn a_store_that_cannot_be_copied_while_open_says_so_and_a_text_is_hashed_as_schema_hashes_it() {
    // The stand-in keeps nothing on disk and refuses the copy; `store`'s own checks copy a RocksDB store.
    let refused = design().copy_while_open(Path::new("no such folder"));
    assert!(
        matches!(refused, Err(GraphError::Storage(_))),
        "{refused:?}"
    );
    assert_eq!(graph::fnv1a("a name"), schema::fnv1a("a name"));
}
