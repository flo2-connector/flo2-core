//! The check of interface 3 (`docs/interfaces/03-read-view-and-write-batch.md`), section 8, one check per point,
//! each run on both store backends (`<check>::in_memory`, and `<check>::on_rocksdb` with `graph`'s `rocksdb`
//! feature); and the path build 1 needs first: make a design, write a record, read it back.
//!
//! Point 8, an import through the import tool with one record the schema faults, needs `exchange`'s tool; what
//! `graph` holds of it is checked here (`an_import_batch_lists_a_record_the_schema_faults_and_discarded_writes_nothing`).

mod common;

use std::any::Any;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use common::{
    Backend, all, batch, batch_for, cap, design, design_named, ids, on_both_backends, req, shown,
};
use graph::{
    ById, Change, Changes, Design, Ends, Expect, GraphError, Identity, ImportWrite, ImportedTimes,
    InStepConsumer, ReadCounter, ReadKind, Reader, Rule, Scope, StampOrigin, View, WriterFacts,
    props,
};

// ---- the path build 1 needs first ---------------------------------------------------------------------------

#[test]
fn a_new_design_holds_its_id_and_name_from_its_first_commit() {
    let (design, _) = design_named("0123456789abcdef", "my-project");
    assert_eq!(
        design.identity(),
        Identity::new("0123456789abcdef", "my-project")
    );
    // The identity is the store's first commit; no record exists yet.
    let view = design.view();
    assert_eq!(view.commit_number().get(), 1);
    assert_eq!(view.count_records(None).unwrap(), 0);
}

#[test]
fn an_agent_adds_a_requirement_and_reads_it_back() {
    let design = design();
    let mut b = batch(&design);
    let outcome = b
        .put_record("Requirement", "req:sign-in", req("Sign in"), Expect::New)
        .unwrap();
    assert!(outcome.undeclared.is_empty());
    b.put_record("Capability", "cap:login", cap("Log in"), Expect::New)
        .unwrap();
    b.put_link(
        "SATISFIES",
        "Capability",
        "cap:login",
        "Requirement",
        "req:sign-in",
        props! {},
    )
    .unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed);
    assert_eq!(receipt.commit.get(), 2);
    assert_eq!(
        receipt.changes.entries,
        vec![
            Change::RecordCreated {
                record_type: "Requirement".into(),
                id: "req:sign-in".into()
            },
            Change::RecordCreated {
                record_type: "Capability".into(),
                id: "cap:login".into()
            },
            Change::LinkCreated {
                link_type: "SATISFIES".into(),
                from: "cap:login".into(),
                to: "req:sign-in".into()
            },
        ]
    );

    let view = design.view();
    assert_eq!(view.commit_number(), receipt.commit);
    // By type and id: the schema's defaults were filled in.
    let record = view.record("Requirement", "req:sign-in").unwrap().unwrap();
    assert_eq!(record.properties["name"], "Sign in".into());
    assert_eq!(record.properties["status"], "proposed".into());
    // By id alone.
    let ById::One(by_id) = view.record_by_id("req:sign-in").unwrap() else {
        panic!("one record has the id")
    };
    assert_eq!(by_id, record);
    assert_eq!(view.record_by_id("req:nothing").unwrap(), ById::Absent);
    // Links out of and into it.
    assert_eq!(
        shown(&all(view.links_in("req:sign-in", None))),
        ["SATISFIES cap:login -> req:sign-in"]
    );
    assert_eq!(
        shown(&all(view.links_out("cap:login", Some("SATISFIES")))),
        ["SATISFIES cap:login -> req:sign-in"]
    );
    assert!(all(view.links_out("req:sign-in", None)).is_empty());
    // Its stamps, written here.
    let stamps = view.stamps("Requirement", "req:sign-in").unwrap().unwrap();
    assert_eq!(stamps.origin, StampOrigin::Written);
    assert!(stamps.created.is_some() && stamps.created == stamps.changed);

    // Change one property; the created time stays and the changed time moves.
    let mut b = batch(&design);
    b.change_record(
        "Requirement",
        "req:sign-in",
        props! {"priority" => "high"},
        &[],
    )
    .unwrap();
    let receipt = b.commit().unwrap();
    assert_eq!(
        receipt.changes.entries,
        vec![Change::RecordChanged {
            record_type: "Requirement".into(),
            id: "req:sign-in".into(),
            properties: vec!["priority".into()]
        }]
    );
    let after = design
        .view()
        .stamps("Requirement", "req:sign-in")
        .unwrap()
        .unwrap();
    assert_eq!(after.created, stamps.created);
    assert_ne!(after.changed, stamps.changed);
}

#[test]
fn a_discarded_batch_writes_nothing_and_lets_the_next_one_open() {
    let design = design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.discard();
    let b = batch(&design);
    assert!(b.record("Requirement", "req:a").unwrap().is_none());
    let receipt = b.commit().unwrap();
    assert!(!receipt.committed);
    assert_eq!(receipt.commit.get(), 1);
    assert!(
        design
            .view()
            .record("Requirement", "req:a")
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_batch_sets_the_designs_name_with_its_commit() {
    let design = design();
    let mut b = batch(&design);
    b.set_name("renamed");
    let receipt = b.commit().unwrap();
    assert!(receipt.committed);
    assert_eq!(design.identity().name, "renamed");
    assert_eq!(design.identity().id, "0123456789abcdef");
}

// ---- section 8, point by point, each on both store backends ------------------------------------------------

/// A toy in-step consumer: the number of requirements, moved forward by each list.
struct RequirementCount;

fn count_of(view: &dyn Reader) -> u64 {
    view.count_records(Some("Requirement")).unwrap()
}

impl InStepConsumer for RequirementCount {
    fn name(&self) -> &str {
        "requirement count"
    }

    fn move_forward(
        &self,
        changes: &Changes,
        _before: &dyn Reader,
        after: &dyn Reader,
        state: &graph::DerivedState,
    ) -> Result<graph::DerivedState, String> {
        let mut n = *state.downcast_ref::<u64>().ok_or("not a count")? as i64;
        match changes {
            Changes::EverythingMayHaveChanged { .. } => return Ok(Arc::new(count_of(after))),
            Changes::List(list) => {
                for entry in &list.entries {
                    match entry {
                        Change::RecordCreated { record_type, .. }
                            if record_type == "Requirement" =>
                        {
                            n += 1
                        }
                        Change::RecordDeleted { record_type, .. }
                            if record_type == "Requirement" =>
                        {
                            n -= 1
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(Arc::new(n as u64))
    }
}

fn derived_count(view: &View, id: graph::ConsumerId) -> Option<u64> {
    view.derived(id).and_then(|s| {
        (s as Arc<dyn Any + Send + Sync>)
            .downcast_ref::<u64>()
            .copied()
    })
}

/// Everything a view reads of the records `req:a`, `req:b` and `cap:x`: what a view held across a commit must
/// still read the same.
fn what_it_reads(view: &View) -> Vec<String> {
    let mut seen = vec![
        format!("{:?}", ids(&all(view.records_of_type("Requirement")))),
        format!("{:?}", view.record("Requirement", "req:a").unwrap()),
        format!("{:?}", view.record_by_id("req:b").unwrap()),
        format!("{:?}", view.stamps("Requirement", "req:a").unwrap()),
        format!("{:?}", view.content_hash("Requirement", "req:a").unwrap()),
        format!("{:?}", shown(&all(view.links_out("req:a", None)))),
        format!("{:?}", shown(&all(view.links_in("req:b", None)))),
        format!("{:?}", shown(&all(view.links_of_type("SATISFIES")))),
        format!("{:?}", view.link("DEPENDS_ON", "req:a", "req:b").unwrap()),
        format!(
            "{:?}",
            ids(&all(view.records_by_property(
                "Requirement",
                "priority",
                &"low".into()
            )))
        ),
    ];
    for t in [None, Some("Requirement"), Some("Capability")] {
        seen.push(format!("{t:?}: {}", view.count_records(t).unwrap()));
    }
    seen
}

fn a_view_taken_before_a_commit_reads_the_same_records_links_counts_and_derived_results_after_it(
    backend: Backend,
) {
    let design = backend.design();
    let counter = design.register_in_step(Arc::new(RequirementCount)).unwrap();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.put_record("Requirement", "req:b", req("B"), Expect::New)
        .unwrap();
    b.put_record("Capability", "cap:x", cap("X"), Expect::New)
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:a",
        "Requirement",
        "req:b",
        props! {},
    )
    .unwrap();
    b.put_link(
        "SATISFIES",
        "Capability",
        "cap:x",
        "Requirement",
        "req:b",
        props! {},
    )
    .unwrap();
    b.commit().unwrap();

    let held = design.view();
    held.attach_derived(counter, Arc::new(count_of(&held)));
    let read_before = what_it_reads(&held);

    // A commit that touches every ask above: a record created, one changed, one deleted with its links, a link
    // deleted and one created.
    let mut b = batch(&design);
    b.put_record("Requirement", "req:c", req("C"), Expect::New)
        .unwrap();
    b.delete_link("DEPENDS_ON", "req:a", "req:b").unwrap();
    b.change_record("Requirement", "req:a", props! {"priority" => "low"}, &[])
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:c",
        "Requirement",
        "req:b",
        props! {},
    )
    .unwrap();
    b.delete_record("Capability", "cap:x").unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.consumer_failures.is_empty());

    // The new view sees the commit, and its derived count was moved forward.
    let now = design.view();
    assert_eq!(now.commit_number(), receipt.commit);
    assert_ne!(what_it_reads(&now), read_before);
    assert_eq!(count_of(&now), 3);
    assert_eq!(derived_count(&now, counter), Some(3));
    // The view held across it is unchanged in every respect.
    assert_eq!(held.commit_number().get(), receipt.commit.get() - 1);
    assert_eq!(what_it_reads(&held), read_before);
    assert_eq!(derived_count(&held, counter), Some(2));
}

fn a_read_inside_a_batch_sees_its_writes_and_a_view_taken_at_the_same_moment_does_not(
    backend: Backend,
) {
    let design = backend.design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:old", req("Old"), Expect::New)
        .unwrap();
    b.commit().unwrap();

    let mut b = batch(&design);
    b.put_record("Requirement", "req:new", req("New"), Expect::New)
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:new",
        "Requirement",
        "req:old",
        props! {},
    )
    .unwrap();
    b.delete_record("Requirement", "req:old").unwrap();
    b.put_record("Requirement", "req:old", req("Old again"), Expect::New)
        .unwrap();
    let view = design.view();
    assert_eq!(view.commit_number(), b.commit_number());

    assert!(b.record("Requirement", "req:new").unwrap().is_some());
    assert!(view.record("Requirement", "req:new").unwrap().is_none());
    assert!(matches!(b.record_by_id("req:new").unwrap(), ById::One(_)));
    assert_eq!(view.record_by_id("req:new").unwrap(), ById::Absent);
    assert_eq!(
        ids(&all(b.records_of_type("Requirement"))),
        ["req:new", "req:old"]
    );
    assert_eq!(ids(&all(view.records_of_type("Requirement"))), ["req:old"]);
    assert_eq!(b.count_records(Some("Requirement")).unwrap(), 2);
    assert_eq!(view.count_records(None).unwrap(), 1);
    // The link went with the record it entered, and the record came back new.
    assert!(all(b.links_in("req:old", None)).is_empty());
    assert!(all(b.links_out("req:new", None)).is_empty());
    assert_eq!(
        b.record("Requirement", "req:old")
            .unwrap()
            .unwrap()
            .properties["name"],
        "Old again".into()
    );
    assert_eq!(
        view.record("Requirement", "req:old")
            .unwrap()
            .unwrap()
            .properties["name"],
        "Old".into()
    );
    assert_eq!(
        ids(&all(b.records_by_property(
            "Requirement",
            "name",
            &"New".into()
        ))),
        ["req:new"]
    );
    assert!(all(view.records_by_property("Requirement", "name", &"New".into())).is_empty());

    // A link the batch put is read through the batch and not through the view.
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:new",
        "Requirement",
        "req:old",
        props! {},
    )
    .unwrap();
    assert!(
        b.link("DEPENDS_ON", "req:new", "req:old")
            .unwrap()
            .is_some()
    );
    assert!(
        view.link("DEPENDS_ON", "req:new", "req:old")
            .unwrap()
            .is_none()
    );
    assert_eq!(all(b.links_of_type("DEPENDS_ON")).len(), 1);
    assert!(all(view.links_of_type("DEPENDS_ON")).is_empty());
    // Nothing reaches a view before the commit, and everything after it.
    b.commit().unwrap();
    assert!(view.record("Requirement", "req:new").unwrap().is_none());
    assert_eq!(
        shown(&all(design.view().links_in("req:old", None))),
        ["DEPENDS_ON req:new -> req:old"]
    );
}

fn going_back_to_a_mark_undoes_exactly_the_writes_made_since_it(backend: Backend) {
    let design = backend.design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:c", req("C"), Expect::New)
        .unwrap();
    b.put_record("Requirement", "req:d", req("D"), Expect::New)
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:c",
        "Requirement",
        "req:d",
        props! {},
    )
    .unwrap();
    b.commit().unwrap();

    let mut b = batch(&design);
    // Before the mark: kept.
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.change_record("Requirement", "req:c", props! {"priority" => "high"}, &[])
        .unwrap();
    let mark = b.mark();
    // Since the mark: a record put, one put before the mark changed, a link put, a committed record deleted with
    // its link, and the name set.
    b.put_record("Requirement", "req:b", req("B"), Expect::New)
        .unwrap();
    b.change_record("Requirement", "req:a", props! {"priority" => "low"}, &[])
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:a",
        "Requirement",
        "req:b",
        props! {},
    )
    .unwrap();
    b.delete_record("Requirement", "req:c").unwrap();
    b.set_name("not kept");
    // A later mark: going back to it undoes only what came after it.
    let later = b.mark();
    b.put_record("Requirement", "req:e", req("E"), Expect::New)
        .unwrap();
    b.go_back(&later);
    assert!(b.record("Requirement", "req:e").unwrap().is_none());
    assert!(b.record("Requirement", "req:b").unwrap().is_some());
    assert_eq!(b.records_named().len(), 5);

    b.go_back(&mark);
    assert!(b.record("Requirement", "req:b").unwrap().is_none());
    assert_eq!(
        b.record("Requirement", "req:a")
            .unwrap()
            .unwrap()
            .properties["priority"],
        "medium".into()
    );
    assert_eq!(
        b.record("Requirement", "req:c")
            .unwrap()
            .unwrap()
            .properties["priority"],
        "high".into()
    );
    assert_eq!(
        shown(&all(b.links_out("req:c", None))),
        ["DEPENDS_ON req:c -> req:d"]
    );
    assert!(all(b.links_out("req:a", None)).is_empty());
    assert_eq!(b.count_records(Some("Requirement")).unwrap(), 3);
    assert_eq!(
        b.records_named(),
        [
            ("Requirement".to_string(), "req:a".to_string()),
            ("Requirement".to_string(), "req:c".to_string())
        ]
    );
    let receipt = b.commit().unwrap();
    assert_eq!(
        receipt.changes.entries,
        vec![
            Change::RecordCreated {
                record_type: "Requirement".into(),
                id: "req:a".into()
            },
            Change::RecordChanged {
                record_type: "Requirement".into(),
                id: "req:c".into(),
                properties: vec!["priority".into()]
            }
        ]
    );
    assert_eq!(design.identity().name, "test-design");
    let view = design.view();
    assert_eq!(view.count_records(None).unwrap(), 3);
    assert_eq!(all(view.links_of_type("DEPENDS_ON")).len(), 1);
}

fn a_second_batch_answers_busy_after_its_wait_and_a_view_answers_at_once(backend: Backend) {
    let design = backend.design();
    let held = batch(&design);
    let other: Design = (*design).clone();
    let (busy, waited, view_took) = thread::spawn(move || {
        let started = Instant::now();
        let busy = other.batch(Duration::from_millis(100), WriterFacts::nobody("a test"));
        let waited = started.elapsed();
        let started = Instant::now();
        let _view = other.view();
        (busy, waited, started.elapsed())
    })
    .join()
    .unwrap();
    assert!(
        matches!(busy, Err(GraphError::Busy { waited }) if waited == Duration::from_millis(100))
    );
    assert!(waited >= Duration::from_millis(100));
    assert!(
        view_took < Duration::from_millis(50),
        "a view never waits: {view_took:?}"
    );
    drop(held);
    // Once let go, the next batch opens at once.
    assert!(
        design
            .batch(Duration::ZERO, WriterFacts::nobody("a test"))
            .is_ok()
    );
}

fn a_waiting_batch_opens_when_the_one_before_it_is_let_go(backend: Backend) {
    let design = backend.design();
    let held = batch(&design);
    let other: Design = (*design).clone();
    let waiter = thread::spawn(move || {
        other
            .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
            .map(|_| ())
    });
    thread::sleep(Duration::from_millis(50));
    held.commit().unwrap();
    assert!(waiter.join().unwrap().is_ok());
}

fn opening_a_design_of_10000_records_reads_a_fixed_small_number_of_keys(backend: Backend) {
    let empty = backend.design();
    let full = backend.design();
    let mut b = batch(&full);
    for i in 0..10_000 {
        b.put_record("Requirement", &format!("req:{i:05}"), req("R"), Expect::New)
            .unwrap();
    }
    for i in 0..2_000 {
        let (from, to) = (format!("req:{i:05}"), format!("req:{:05}", i + 1));
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            &from,
            "Requirement",
            &to,
            props! {},
        )
        .unwrap();
    }
    b.commit().unwrap();
    assert_eq!(full.view().count_records(None).unwrap(), 10_000);
    // Opened again as the next run of the program opens it, counted at the store: one key, `meta`, whatever the
    // design holds. (The store's own two keys are read before its counter starts.)
    let (empty, read_empty) = empty.reopen();
    let (full, read_full) = full.reopen();
    assert_eq!(read_empty, 1);
    assert_eq!(read_full, 1);
    // And the design opened that way answers at once.
    assert_eq!(
        full.identity(),
        Identity::new("0123456789abcdef", "test-design")
    );
    assert_eq!(full.view().count_records(None).unwrap(), 10_000);
    assert_eq!(empty.view().count_records(None).unwrap(), 0);
}

fn narrowing_links_by_type_reads_only_links_of_that_type(backend: Backend) {
    let design = backend.design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:hub", req("Hub"), Expect::New)
        .unwrap();
    for i in 0..200 {
        let id = format!("req:dep{i:03}");
        b.put_record("Requirement", &id, req("Dep"), Expect::New)
            .unwrap();
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:hub",
            "Requirement",
            &id,
            props! {},
        )
        .unwrap();
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            &id,
            "Requirement",
            "req:hub",
            props! {},
        )
        .unwrap();
    }
    for i in 0..3 {
        let id = format!("cap:sat{i}");
        b.put_record("Capability", &id, cap("Sat"), Expect::New)
            .unwrap();
        b.put_link(
            "SATISFIES",
            "Requirement",
            "req:hub",
            "Capability",
            &id,
            props! {},
        )
        .unwrap();
        b.put_link(
            "SATISFIES",
            "Capability",
            &id,
            "Requirement",
            "req:hub",
            props! {},
        )
        .unwrap();
    }
    b.commit().unwrap();
    let view = design.view();

    // Counted at the store: only the values of the links of that type are copied out.
    for outgoing in [true, false] {
        let links = |t| {
            if outgoing {
                all(view.links_out("req:hub", t))
            } else {
                all(view.links_in("req:hub", t))
            }
        };
        let before = design.store_stats().values_copied_out;
        let narrowed = links(Some("SATISFIES"));
        let read = design.store_stats().values_copied_out - before;
        assert_eq!(narrowed.len(), 3);
        assert!(narrowed.iter().all(|l| l.link_type == "SATISFIES"));
        assert_eq!(read, 3, "only the three SATISFIES links' values were read");

        let before = design.store_stats().values_copied_out;
        assert_eq!(links(None).len(), 203);
        assert_eq!(design.store_stats().values_copied_out - before, 203);
    }
    // A type with no link here reads nothing.
    let before = design.store_stats().values_copied_out;
    assert!(all(view.links_out("req:hub", Some("BLOCKS"))).is_empty());
    assert_eq!(design.store_stats().values_copied_out - before, 0);
}

/// The far ends of the links of one type into a record are read from the links' keys alone, within the number asked
/// for: on a record with a thousand such links a view passes over at most one key more than was asked for and
/// copies no value out. A batch, and any reader that answers through the links themselves, answers the same.
fn the_far_ends_of_a_records_links_are_read_from_keys_alone_within_the_number_asked_for(
    backend: Backend,
) {
    let design = backend.design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:hub", req("Hub"), Expect::New)
        .unwrap();
    b.put_record("Requirement", "req:alone", req("Alone"), Expect::New)
        .unwrap();
    for i in 0..1_000 {
        let id = format!("cap:{i:04}");
        b.put_record("Capability", &id, cap("Sat"), Expect::New)
            .unwrap();
        b.put_link(
            "SATISFIES",
            "Capability",
            &id,
            "Requirement",
            "req:hub",
            props! {},
        )
        .unwrap();
    }
    for i in 0..3 {
        let id = format!("req:dep{i}");
        b.put_record("Requirement", &id, req("Dep"), Expect::New)
            .unwrap();
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            &id,
            "Requirement",
            "req:hub",
            props! {},
        )
        .unwrap();
    }
    b.commit().unwrap();
    let counter = ReadCounter::new();
    let view = design.view().with_counter(counter.clone());
    let in_order: Vec<String> = (0..1_000).map(|i| format!("cap:{i:04}")).collect();
    // A view's first ask into the links reads one key more, once, to learn whether it holds any link at all; every
    // view of the commit shares what it learned. That ask is made before the counts.
    view.ends_in("req:alone", "SATISFIES", 0).unwrap();

    for most in [0, 1, 5, 95, 999, 1_000, 5_000] {
        let before = design.store_stats();
        let asks = counter.get(ReadKind::LinksIn);
        let ends = view.ends_in("req:hub", "SATISFIES", most).unwrap();
        let after = design.store_stats();
        // The first `most` in order of id, and whether there are more.
        let taken = most.min(1_000);
        assert_eq!(ends.ids, in_order[..taken], "{most}");
        assert_eq!(ends.more, most < 1_000, "{most}");
        // At the store: no value, and one key for each end and for the one that says there are more.
        assert_eq!(
            after.values_copied_out - before.values_copied_out,
            0,
            "{most}"
        );
        assert_eq!(
            after.keys_passed_over - before.keys_passed_over,
            (taken + usize::from(ends.more)) as u64,
            "{most}"
        );
        // One ask for the links into a record.
        assert_eq!(counter.get(ReadKind::LinksIn) - asks, 1);
        assert_eq!(counter.total() - asks, 1);
    }
    // Narrowed by the key to the one type, and nothing read where there is no such link.
    let other = view.ends_in("req:hub", "DEPENDS_ON", 10).unwrap();
    assert_eq!(other.ids, ["req:dep0", "req:dep1", "req:dep2"]);
    assert!(!other.more);
    let before = common::read_at_the_store(design.store_stats());
    assert_eq!(
        view.ends_in("req:alone", "SATISFIES", 10).unwrap(),
        Ends::default()
    );
    assert_eq!(
        view.ends_in("req:nobody", "SATISFIES", 10).unwrap(),
        Ends::default()
    );
    assert_eq!(common::read_at_the_store(design.store_stats()) - before, 0);
    // A link type the schema does not know is refused as it is for the links themselves.
    assert!(view.ends_in("req:hub", "NO_SUCH_LINK", 10).is_err());
    assert!(view.links_in("req:hub", Some("NO_SUCH_LINK")).is_err());

    // A batch answers through the links themselves, its own writes included, and says the same.
    let mut b = batch(&design);
    for most in [0, 5, 1_000, 5_000] {
        assert_eq!(
            Reader::ends_in(&b, "req:hub", "SATISFIES", most).unwrap(),
            view.ends_in("req:hub", "SATISFIES", most).unwrap(),
            "{most}"
        );
    }
    b.delete_link("SATISFIES", "cap:0000", "req:hub").unwrap();
    let ends = Reader::ends_in(&b, "req:hub", "SATISFIES", 2).unwrap();
    assert_eq!(ends.ids, ["cap:0001", "cap:0002"]);
    assert!(ends.more);
    b.discard();
}

/// Whether one record's indexed property holds a value is read from the one index key that says so: one stored item
/// where it does, none where it does not or there is no such record. A batch says the same of its own writes.
#[test]
fn whether_a_record_holds_an_indexed_value_costs_one_stored_item_at_most() {
    let design = design();
    let mut b = batch(&design);
    for (id, status) in [("req:gone", "dropped"), ("req:kept", "accepted")] {
        let mut held = req("Held");
        held.insert("status".into(), status.into());
        b.put_record("Requirement", id, held, Expect::Either)
            .unwrap();
    }
    b.commit().unwrap();
    let view = design.view();
    let dropped = graph::Value::from("dropped");
    let holds = |id: &str| view.holds_value("Requirement", id, "status", &dropped);
    // The first ask into the index learns whether it holds anything.
    holds("req:kept").unwrap();
    for (id, expected) in [
        ("req:gone", true),
        ("req:kept", false),
        ("req:nobody", false),
    ] {
        let before = common::read_at_the_store(design.store_stats());
        assert_eq!(holds(id).unwrap(), expected, "{id}");
        let read = common::read_at_the_store(design.store_stats()) - before;
        assert_eq!(read, u64::from(expected), "{id}");
    }
    // Neither an id that begins as another does, nor another type's record, is taken for it.
    assert!(!holds("req:gon").unwrap());
    assert!(
        !view
            .holds_value("Decision", "req:gone", "status", &dropped)
            .unwrap()
    );
    // A property that is not indexed is refused, as it is for the records themselves.
    assert!(
        view.holds_value("Requirement", "req:gone", "statement", &dropped)
            .is_err()
    );

    let mut b = batch(&design);
    for (id, status) in [("req:gone", "accepted"), ("req:kept", "dropped")] {
        let mut held = req("Held");
        held.insert("status".into(), status.into());
        b.put_record("Requirement", id, held, Expect::Either)
            .unwrap();
        let holds = Reader::holds_value(&b, "Requirement", id, "status", &dropped).unwrap();
        assert_eq!(holds, status == "dropped", "{id}");
    }
    b.discard();
}

/// Three rules: two any ordinary write runs and an import does not, and one an import runs too, refusing a
/// signature in someone else's name.
fn register_three_rules(design: &Design) {
    design
        .register_rule(Rule::before_record_put(
            "no forbidden names",
            Scope::of("Requirement"),
            |_, put| match put.record.properties.get("name") {
                Some(name) if *name == "Forbidden".into() => Err(GraphError::refused(
                    "a requirement may not be called Forbidden",
                )),
                _ => Ok(()),
            },
        ))
        .unwrap();
    design
        .register_rule(Rule::after_write(
            "note every requirement written",
            Scope::of("Requirement"),
            |_, _, _| Ok(vec![("noted".to_string(), true.into())]),
        ))
        .unwrap();
    design
        .register_rule(
            Rule::before_link_put(
                "a signature is the caller's own",
                Scope::of("AUTHORED_BY"),
                |_, put| {
                    if put.facts.writes_for.as_deref() == Some(put.link.to.as_str()) {
                        Ok(())
                    } else {
                        Err(GraphError::refused(format!(
                            "a signature names only the caller, not '{}'",
                            put.link.to
                        )))
                    }
                },
            )
            .on_import_too(),
        )
        .unwrap();
}

fn an_import_batch_runs_only_the_rules_registered_to_run_on_an_import_and_keeps_the_stamps_it_came_with(
    backend: Backend,
) {
    let design = backend.design();
    register_three_rules(&design);
    let me = || WriterFacts {
        writes_for: Some("con:me".into()),
        established: graph::Established::Gateway {
            name: "flo2.io".into(),
            owners: Vec::new(),
        },
        acting_agent: None,
    };
    let runs = |name: &str| design.rules().expect("sealed").runs(name);

    // An ordinary batch runs both rules not registered for an import, and refuses the record.
    let mut b = batch_for(&design, "con:me");
    let written = b
        .put_record("Requirement", "req:fine", req("Fine"), Expect::New)
        .unwrap();
    assert_eq!(written.fields, [("noted".to_string(), true.into())]);
    let refused = b.put_record("Requirement", "req:x", req("Forbidden"), Expect::New);
    assert_eq!(
        refused.unwrap_err().to_string(),
        "a requirement may not be called Forbidden"
    );
    b.discard();
    assert_eq!(runs("no forbidden names"), 2);
    assert_eq!(runs("note every requirement written"), 1);

    // An import batch stores it, with the times it came with; runs neither rule not registered for an import; and
    // runs the one that is, which refuses a signature in someone else's name.
    let mut b = design
        .import_batch(Duration::from_secs(1), me(), false)
        .unwrap();
    let times = ImportedTimes {
        created: Some("2025-01-01T00:00:00.000000Z".into()),
        changed: Some("2025-02-01T00:00:00.000000Z".into()),
        ..ImportedTimes::default()
    };
    let written = b
        .put_imported_record(
            "Requirement",
            "req:x",
            req("Forbidden"),
            Some(times.clone()),
        )
        .unwrap();
    let ImportWrite::Written(outcome) = written else {
        panic!("the record is written: {written:?}")
    };
    assert!(outcome.fields.is_empty(), "no after-a-write rule ran");
    let only_created = ImportedTimes {
        created: Some("2024-06-01T12:00:00.000000Z".into()),
        changed: None,
        ..ImportedTimes::default()
    };
    b.put_imported_record("Requirement", "req:y", req("Y"), Some(only_created.clone()))
        .unwrap();
    for id in ["con:me", "con:other"] {
        b.put_imported_record("Contributor", id, props! {"name" => id}, None)
            .unwrap();
    }
    let forged = b.put_imported_link(
        "AUTHORED_BY",
        "Requirement",
        "req:x",
        "Contributor",
        "con:other",
        props! {},
    );
    assert_eq!(
        forged.unwrap_err().to_string(),
        "a signature names only the caller, not 'con:other'"
    );
    assert!(matches!(
        b.put_imported_link(
            "AUTHORED_BY",
            "Requirement",
            "req:x",
            "Contributor",
            "con:me",
            props! {}
        ),
        Ok(ImportWrite::Written(_))
    ));
    b.commit().unwrap();
    assert_eq!(runs("no forbidden names"), 2, "not run by the import");
    assert_eq!(
        runs("note every requirement written"),
        1,
        "not run by the import"
    );
    assert_eq!(
        runs("a signature is the caller's own"),
        2,
        "run by the import"
    );

    let view = design.view();
    assert!(view.record("Requirement", "req:x").unwrap().is_some());
    assert_eq!(
        shown(&all(view.links_out("req:x", None))),
        ["AUTHORED_BY req:x -> con:me"]
    );
    let stamps = view.stamps("Requirement", "req:x").unwrap().unwrap();
    assert_eq!(stamps.origin, StampOrigin::Imported);
    assert_eq!(stamps.created, times.created);
    assert_eq!(stamps.changed, times.changed);
    let stamps = view.stamps("Requirement", "req:y").unwrap().unwrap();
    assert_eq!(stamps.origin, StampOrigin::Imported);
    assert_eq!(stamps.created, only_created.created);
}

/// The half of point 8 that `graph` holds: an import batch lists every record the schema faults, and, not asked to
/// keep what is faulted, writes nothing of it; `import_graph` then discards the whole batch on one fault. The check
/// through the import tool itself belongs to `exchange`.
fn an_import_batch_lists_a_record_the_schema_faults_and_discarded_writes_nothing(backend: Backend) {
    let design = backend.design();
    let mut b = design
        .import_batch(
            Duration::from_secs(1),
            WriterFacts::nobody("an import"),
            false,
        )
        .unwrap();
    assert!(matches!(
        b.put_imported_record("Requirement", "req:good", req("Good"), None),
        Ok(ImportWrite::Written(_))
    ));
    let faulted = b
        .put_imported_record(
            "Requirement",
            "req:bad",
            props! {"name" => "Bad", "priority" => "urgent"},
            None,
        )
        .unwrap();
    assert_eq!(faulted, ImportWrite::Faulted);
    let report = b.import_report().clone();
    assert_eq!(report.faults.len(), 1);
    assert_eq!(report.faults[0].what, "Requirement req:bad");
    // Every fault, in reflow2's words.
    assert_eq!(
        report.faults[0].refusals,
        [
            "Validation error on Requirement.statement: required property is missing",
            "Validation error on Requirement.priority: invalid enum value 'urgent', expected one of [\"low\", \"medium\", \"high\", \"critical\"]",
        ]
    );
    assert!(b.record("Requirement", "req:bad").unwrap().is_none());
    // `import_graph` does not keep what is faulted: one fault refuses the whole import (interface 11).
    b.discard();
    assert_eq!(design.view().count_records(None).unwrap(), 0);

    // Asked to keep what is faulted, the import keeps it and still lists it.
    let mut b = design
        .import_batch(
            Duration::from_secs(1),
            WriterFacts::nobody("an import"),
            true,
        )
        .unwrap();
    b.put_imported_record("Requirement", "req:bad", props! {"name" => "Bad"}, None)
        .unwrap();
    assert_eq!(b.import_report().faults.len(), 1);
    b.commit().unwrap();
    assert!(
        design
            .view()
            .record("Requirement", "req:bad")
            .unwrap()
            .is_some()
    );
}

#[test]
fn only_exchange_opens_an_import_batch() {
    // Read from the crates' sources: no crate but `exchange` (and `graph`, which offers it) names the ask.
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    let mut folders = vec![crates.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let relative = path.strip_prefix(&crates).unwrap().to_path_buf();
            let first = relative.components().next().unwrap().as_os_str().to_owned();
            if first == "graph" || first == "exchange" || relative.ends_with("target") {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                if text.contains("import_batch(") {
                    found.push(relative.display().to_string());
                }
            }
        }
    }
    assert!(found.is_empty(), "these open an import batch: {found:?}");
}

fn writing_a_record_with_a_paired_property_writes_its_link_and_a_direct_put_of_it_is_refused_unless_it_agrees(
    backend: Backend,
) {
    let design = backend.design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.put_record("Requirement", "req:b", req("B"), Expect::New)
        .unwrap();
    let paired_out_of_a =
        |b: &graph::Batch| shown(&all(b.links_out("req:a", Some("HAS_TEMPORAL_FACT"))));
    assert!(paired_out_of_a(&b).is_empty());
    b.put_record(
        "TemporalFact",
        "fact:1",
        props! {"subject_id" => "req:a"},
        Expect::New,
    )
    .unwrap();
    // The property rules; the link is its copy, drawn from the record it names to the fact.
    assert_eq!(paired_out_of_a(&b), ["HAS_TEMPORAL_FACT req:a -> fact:1"]);
    // Put directly where it agrees with the property, it is an ordinary put of a link already there, as in reflow2
    // 0.105.0 (interface 3 rule 8, reworded on the owner's word of 2026-12-06).
    b.put_link(
        "HAS_TEMPORAL_FACT",
        "Requirement",
        "req:a",
        "TemporalFact",
        "fact:1",
        props! {},
    )
    .unwrap();
    assert_eq!(paired_out_of_a(&b), ["HAS_TEMPORAL_FACT req:a -> fact:1"]);
    let stray = b
        .put_link(
            "HAS_TEMPORAL_FACT",
            "Requirement",
            "req:b",
            "TemporalFact",
            "fact:1",
            props! {},
        )
        .unwrap_err();
    assert_eq!(
        stray.to_string(),
        "HAS_TEMPORAL_FACT req:b -> fact:1 would disagree with TemporalFact.subject_id on 'fact:1', which \
         names 'req:a'. HAS_TEMPORAL_FACT here is the COPY of that property, so the store draws it: set \
         subject_id and the edge follows. To say this TemporalFact ALSO concerns 'req:b', draw ABOUT_ENTITY \
         from 'fact:1' to 'req:b' — that is the edge for it \
         (dec:has-temporal-fact-means-only-the-subject-and-also-concerns-is-about-entity)."
    );
    // The same refusal, asked before anything is written: an end that does not exist is no matter, the property is
    // read where it is held; an agreeing link, or a link type no property is paired with, is none.
    let asked = b
        .paired_link_refusal("HAS_TEMPORAL_FACT", "req:gone", "fact:1")
        .unwrap()
        .unwrap();
    assert!(asked.to_string().starts_with(
        "HAS_TEMPORAL_FACT req:gone -> fact:1 would disagree with TemporalFact.subject_id on 'fact:1'"
    ));
    for (link_type, from) in [
        ("HAS_TEMPORAL_FACT", "req:a"),
        ("DEPENDS_ON", "req:b"),
        ("NO_SUCH_LINK", "req:b"),
    ] {
        assert!(
            b.paired_link_refusal(link_type, from, "fact:1")
                .unwrap()
                .is_none()
        );
    }
    assert!(matches!(
        b.delete_link("HAS_TEMPORAL_FACT", "req:a", "fact:1"),
        Err(GraphError::PairedLinkWrittenDirectly { .. })
    ));
    let receipt = b.commit().unwrap();
    assert!(receipt.changes.entries.contains(&Change::LinkCreated {
        link_type: "HAS_TEMPORAL_FACT".into(),
        from: "req:a".into(),
        to: "fact:1".into()
    }));
    assert_eq!(
        shown(&all(design.view().links_in("fact:1", None))),
        ["HAS_TEMPORAL_FACT req:a -> fact:1"]
    );
    // After the commit, the agreeing put writes nothing at all.
    let mut b = batch(&design);
    b.put_link(
        "HAS_TEMPORAL_FACT",
        "Requirement",
        "req:a",
        "TemporalFact",
        "fact:1",
        props! {},
    )
    .unwrap();
    assert!(!b.commit().unwrap().committed);

    // Moving the property moves the link, in the same commit.
    let mut b = batch(&design);
    b.change_record(
        "TemporalFact",
        "fact:1",
        props! {"subject_id" => "req:b"},
        &[],
    )
    .unwrap();
    let receipt = b.commit().unwrap();
    assert_eq!(
        receipt.changes.entries,
        vec![
            Change::RecordChanged {
                record_type: "TemporalFact".into(),
                id: "fact:1".into(),
                properties: vec!["subject_id".into()]
            },
            Change::LinkDeleted {
                link_type: "HAS_TEMPORAL_FACT".into(),
                from: "req:a".into(),
                to: "fact:1".into()
            },
            Change::LinkCreated {
                link_type: "HAS_TEMPORAL_FACT".into(),
                from: "req:b".into(),
                to: "fact:1".into()
            },
        ]
    );
    let view = design.view();
    assert_eq!(
        shown(&all(view.links_in("fact:1", None))),
        ["HAS_TEMPORAL_FACT req:b -> fact:1"]
    );
}

/// An imported link reads at the store no more than one key for each end's type, and no end record when no rule
/// asks for the records: the import of a design pays the ordinary write's checks once for every link, so a read
/// the import does not need is paid tens of thousands of times. Found 2026-12-06, when a 10,000-record import took
/// 1.64 s against reflow2 0.105.0's 1.09 s on the test machine; each link's ends were looked up four times and both
/// end records were read and decoded for rules that, on an import, ran on almost none of them. Counted at the store,
/// so the ends are records the design already holds. The batch may also read one key of each of the eight key
/// spaces, once, to learn whether the design holds anything there.
fn an_imported_link_reads_each_ends_type_once_and_no_end_record_when_no_rule_asks(
    backend: Backend,
) {
    let design = backend.design();
    let mut b = batch(&design);
    for i in 0..100 {
        b.put_record("Requirement", &format!("req:{i:03}"), req("R"), Expect::New)
            .unwrap();
    }
    b.commit().unwrap();
    let mut b = design
        .import_batch(Duration::from_secs(1), WriterFacts::nobody("a test"), false)
        .unwrap();
    let before = common::read_at_the_store(design.store_stats());
    for i in 0..99 {
        let (from, to) = (format!("req:{i:03}"), format!("req:{:03}", i + 1));
        assert!(matches!(
            b.put_imported_link(
                "DEPENDS_ON",
                "Requirement",
                &from,
                "Requirement",
                &to,
                props! {}
            ),
            Ok(ImportWrite::Written(_))
        ));
    }
    let read = common::read_at_the_store(design.store_stats()) - before;
    assert!(
        read <= 2 * 99 + 8,
        "99 imported links read {read} keys and values at the store; at most two each (one key per end) is allowed, \
         and one key for each of the eight key spaces"
    );
    b.commit().unwrap();
    assert_eq!(all(design.view().links_of_type("DEPENDS_ON")).len(), 99);
}

/// A batch on a new design reads almost nothing at the store: one key at most for each of the eight key spaces,
/// to learn that the design holds nothing there, and after that only its own writes, whether it reads a record, a
/// link, a count or a scan, and when it commits. A first import of a design is all writes over an empty design, and
/// before 2026-12-06 each of its reads looked at the store as well (see the test of what an imported link reads).
fn a_batch_on_a_new_design_reads_only_its_own_writes(backend: Backend) {
    let design = backend.design();
    let before = common::read_at_the_store(design.store_stats());
    let mut b = design
        .import_batch(Duration::from_secs(1), WriterFacts::nobody("a test"), false)
        .unwrap();
    for i in 0..100 {
        assert!(matches!(
            b.put_imported_record("Requirement", &format!("req:{i:03}"), req("R"), None),
            Ok(ImportWrite::Written(_))
        ));
    }
    for i in 0..99 {
        let (from, to) = (format!("req:{i:03}"), format!("req:{:03}", i + 1));
        assert!(matches!(
            b.put_imported_link(
                "DEPENDS_ON",
                "Requirement",
                &from,
                "Requirement",
                &to,
                props! {}
            ),
            Ok(ImportWrite::Written(_))
        ));
    }
    assert_eq!(b.count_records(Some("Requirement")).unwrap(), 100);
    assert_eq!(all(b.links_out("req:000", None)).len(), 1);
    b.commit().unwrap();
    let read = common::read_at_the_store(design.store_stats()) - before;
    assert!(
        read <= 8,
        "a batch on a new design read {read} keys and values at the store; at most one for each key space"
    );
    assert_eq!(all(design.view().links_of_type("DEPENDS_ON")).len(), 99);
    assert_eq!(
        design.view().count_records(Some("Requirement")).unwrap(),
        100
    );
}

on_both_backends!(
    a_batch_on_a_new_design_reads_only_its_own_writes,
    a_view_taken_before_a_commit_reads_the_same_records_links_counts_and_derived_results_after_it,
    an_imported_link_reads_each_ends_type_once_and_no_end_record_when_no_rule_asks,
    a_read_inside_a_batch_sees_its_writes_and_a_view_taken_at_the_same_moment_does_not,
    going_back_to_a_mark_undoes_exactly_the_writes_made_since_it,
    a_second_batch_answers_busy_after_its_wait_and_a_view_answers_at_once,
    a_waiting_batch_opens_when_the_one_before_it_is_let_go,
    opening_a_design_of_10000_records_reads_a_fixed_small_number_of_keys,
    narrowing_links_by_type_reads_only_links_of_that_type,
    the_far_ends_of_a_records_links_are_read_from_keys_alone_within_the_number_asked_for,
    an_import_batch_runs_only_the_rules_registered_to_run_on_an_import_and_keeps_the_stamps_it_came_with,
    an_import_batch_lists_a_record_the_schema_faults_and_discarded_writes_nothing,
    writing_a_record_with_a_paired_property_writes_its_link_and_a_direct_put_of_it_is_refused_unless_it_agrees,
);
