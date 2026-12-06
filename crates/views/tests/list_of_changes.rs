//! The check of interface 5 (`docs/interfaces/05-list-of-changes.md`), section 9, with `views`' own derived result:
//! the withdrawn set, the one result build 1 carries, kept in step through `graph`'s in-step consumer mechanism.
//! Each check runs on both store backends (`<check>::in_memory`, and `<check>::on_rocksdb` with `views`' `rocksdb`
//! feature). `graph`'s own checks of the same points, with a toy consumer, are in `crates/graph/tests`.

mod common;

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::{
    Backend, as_views_answers, batch, decision, definitions, fresh_withdrawn, on_both_backends,
    props, req,
};
use graph::{Change, Changes, DerivedState, Expect, InStepConsumer, Properties, Reader, View};
use views::{Definitions, Views, Withdrawn};

/// A small generator of numbers, seeded, so each run writes the same sequences.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

/// Every id the sequences name: ten requirements and five decisions.
fn universe() -> Vec<String> {
    (0..10)
        .map(|n| format!("req:{n}"))
        .chain((0..5).map(|n| format!("dec:{n}")))
        .collect()
}

const STATUSES: [&str; 4] = ["proposed", "accepted", "rejected", "superseded"];

/// One random write that may move the withdrawn set, or may not: a requirement or a decision put, changed or
/// deleted; an OBSOLETES link put or deleted, from a decision or from a requirement (which withdraws nothing); a
/// link of another type. A write the design refuses leaves the batch as it was.
fn random_write(b: &mut graph::Batch, n: &mut Numbers) {
    let r = |n: &mut Numbers| format!("req:{}", n.below(10));
    let d = |n: &mut Numbers| format!("dec:{}", n.below(5));
    let status = |n: &mut Numbers| STATUSES[n.below(4) as usize];
    let _ = match n.below(12) {
        0 | 1 => {
            let id = r(n);
            b.put_record("Requirement", &id, req(&id), Expect::Either)
                .map(|_| ())
        }
        2 => b.delete_record("Requirement", &r(n)).map(|_| ()),
        3 => {
            let (id, s) = (d(n), status(n));
            b.put_record("Decision", &id, decision(s), Expect::Either)
                .map(|_| ())
        }
        4 | 5 => {
            let (id, s) = (d(n), status(n));
            b.change_record("Decision", &id, props(&[("status", s)]), &[])
                .map(|_| ())
        }
        6 => b.delete_record("Decision", &d(n)).map(|_| ()),
        7 | 8 => {
            let (from, to) = (d(n), r(n));
            b.put_link("OBSOLETES", &from, &to, Properties::new())
                .map(|_| ())
        }
        9 => {
            let (from, to) = (d(n), r(n));
            b.delete_link("OBSOLETES", &from, &to).map(|_| ())
        }
        10 => {
            // A decision obsoleting a decision, or a requirement obsoleting a requirement.
            let (from, to) = if n.below(2) == 0 {
                (d(n), d(n))
            } else {
                (r(n), r(n))
            };
            b.put_link("OBSOLETES", &from, &to, Properties::new())
                .map(|_| ())
        }
        _ => {
            let (from, to) = (r(n), r(n));
            b.put_link("DEPENDS_ON", &from, &to, Properties::new())
                .map(|_| ())
        }
    };
}

fn after_any_sequence_of_batches_the_withdrawn_set_equals_the_one_built_fresh_from_a_view(
    backend: Backend,
) {
    let universe = universe();
    for seed in 1..=8 {
        let design = backend.design();
        let views = Views::register(&design, definitions()).unwrap();
        // Asked once, so the set is held from here on and moved forward at each commit.
        let (set, built) = as_views_answers(&views, &design.view(), &universe);
        assert!(set.is_empty() && built);
        let mut numbers = Numbers(seed);
        let (mut committed, mut ever_withdrawn) = (0, BTreeSet::new());
        for _ in 0..150 {
            let mut b = batch(&design);
            let mark = (numbers.below(4) == 0).then(|| b.mark());
            for _ in 0..1 + numbers.below(6) {
                random_write(&mut b, &mut numbers);
            }
            if let Some(mark) = mark {
                b.go_back(&mark);
                if numbers.below(2) == 0 {
                    random_write(&mut b, &mut numbers);
                }
            }
            if numbers.below(8) == 0 {
                b.discard();
                continue;
            }
            let receipt = b.commit().unwrap();
            assert!(receipt.consumer_failures.is_empty(), "seed {seed}");
            committed += u64::from(receipt.committed);
            let now = design.view();
            let (set, built) = as_views_answers(&views, &now, &universe);
            assert!(
                !built,
                "seed {seed}: the set was moved forward at the commit, not built again"
            );
            assert_eq!(set, fresh_withdrawn(&now), "seed {seed}");
            ever_withdrawn.extend(set);
        }
        assert!(committed > 50, "seed {seed}: {committed} commits");
        assert!(
            ever_withdrawn.len() > 2,
            "seed {seed}: the sequences withdrew records: {ever_withdrawn:?}"
        );
    }
}

fn a_view_taken_before_a_commit_reads_the_withdrawn_set_as_it_was(backend: Backend) {
    let design = backend.design();
    let views = Views::register(&design, definitions()).unwrap();
    let universe = universe();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:1", req("Old"), Expect::New)
        .unwrap();
    b.put_record("Decision", "dec:1", decision("proposed"), Expect::New)
        .unwrap();
    b.put_link("OBSOLETES", "dec:1", "req:1", Properties::new())
        .unwrap();
    b.commit().unwrap();
    let held = design.view();
    assert_eq!(
        as_views_answers(&views, &held, &universe),
        (BTreeSet::new(), true)
    );

    // Accepted: the record is withdrawn from this commit on.
    let mut b = batch(&design);
    b.change_record("Decision", "dec:1", props(&[("status", "accepted")]), &[])
        .unwrap();
    b.commit().unwrap();
    let accepted = design.view();
    let withdrawn: BTreeSet<String> = ["req:1".to_string()].into();
    assert_eq!(
        as_views_answers(&views, &accepted, &universe),
        (withdrawn.clone(), false)
    );
    // The link deleted: withdrawn no more.
    let mut b = batch(&design);
    b.delete_link("OBSOLETES", "dec:1", "req:1").unwrap();
    b.commit().unwrap();
    assert_eq!(
        as_views_answers(&views, &design.view(), &universe),
        (BTreeSet::new(), false)
    );

    // Each view held across those commits reads the set as it was at its own commit, without building it again.
    assert_eq!(
        as_views_answers(&views, &held, &universe),
        (BTreeSet::new(), false)
    );
    assert_eq!(
        as_views_answers(&views, &accepted, &universe),
        (withdrawn, false)
    );
    assert_eq!(fresh_withdrawn(&held), BTreeSet::new());
}

/// A toy in-step consumer beside `views`: the number of decisions, made to fail once.
#[derive(Default)]
struct DecisionCount {
    fail_next: AtomicBool,
}

fn decisions(view: &View) -> u64 {
    view.count_records(Some("Decision")).unwrap()
}

impl InStepConsumer for DecisionCount {
    fn name(&self) -> &str {
        "decision count"
    }

    fn move_forward(
        &self,
        changes: &Changes,
        _before: &View,
        after: &View,
        state: &DerivedState,
    ) -> Result<DerivedState, String> {
        if self.fail_next.swap(false, Ordering::Relaxed) {
            return Err("made to fail".into());
        }
        let mut n = *state.downcast_ref::<u64>().ok_or("not a count")? as i64;
        let Changes::List(list) = changes else {
            return Ok(Arc::new(decisions(after)));
        };
        for entry in &list.entries {
            match entry {
                Change::RecordCreated { record_type, .. } if record_type == "Decision" => n += 1,
                Change::RecordDeleted { record_type, .. } if record_type == "Decision" => n -= 1,
                _ => {}
            }
        }
        Ok(Arc::new(n as u64))
    }
}

fn a_consumer_that_fails_does_not_fail_the_write_and_its_result_built_again_equals_a_fresh_one(
    backend: Backend,
) {
    let design = backend.design();
    let toy = Arc::new(DecisionCount::default());
    let toy_id = design.register_in_step(toy.clone()).unwrap();
    let views = Views::register(&design, definitions()).unwrap();
    let universe = universe();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:1", req("Old"), Expect::New)
        .unwrap();
    b.put_record("Decision", "dec:1", decision("proposed"), Expect::New)
        .unwrap();
    b.put_link("OBSOLETES", "dec:1", "req:1", Properties::new())
        .unwrap();
    b.commit().unwrap();
    let view = design.view();
    view.attach_derived(toy_id, Arc::new(decisions(&view)));
    as_views_answers(&views, &view, &universe);
    drop(view);

    // The toy fails at a commit that withdraws a record and adds a decision.
    toy.fail_next.store(true, Ordering::Relaxed);
    let mut b = batch(&design);
    b.change_record("Decision", "dec:1", props(&[("status", "accepted")]), &[])
        .unwrap();
    b.put_record("Decision", "dec:2", decision("proposed"), Expect::New)
        .unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed);
    assert_eq!(receipt.consumer_failures.len(), 1);
    assert_eq!(receipt.consumer_failures[0].consumer, "decision count");

    // The write stands. The toy's state was dropped; built again from the view, it equals a fresh one. `views`,
    // beside it, moved its set forward as if nothing had failed.
    let now = design.view();
    assert_eq!(now.commit_number(), receipt.commit);
    assert_eq!(
        now.record("Decision", "dec:1").unwrap().unwrap().properties["status"],
        "accepted".into()
    );
    assert!(now.derived(toy_id).is_none());
    let rebuilt = now.attach_derived(toy_id, Arc::new(decisions(&now)));
    assert_eq!(rebuilt.downcast_ref::<u64>(), Some(&2));
    let (set, built) = as_views_answers(&views, &now, &universe);
    assert!(!built);
    assert_eq!(set, fresh_withdrawn(&now));
    assert_eq!(set, ["req:1".to_string()].into());
}

fn when_views_itself_fails_to_move_its_set_forward_the_write_stands_and_the_set_is_built_again(
    backend: Backend,
) {
    // `views` fails only when a read of the view fails. A definition naming a link type the schema does not know
    // makes moving forward fail on the first decision written; the set built again from a view holds no accepted
    // decision, so it can be built, and is empty.
    let design = backend.design();
    let broken = Definitions {
        withdrawn: Withdrawn {
            link_type: "NO_SUCH_LINK".into(),
            ..definitions().withdrawn
        },
    };
    let views = Views::register(&design, broken).unwrap();
    let universe = universe();
    assert_eq!(
        as_views_answers(&views, &design.view(), &universe),
        (BTreeSet::new(), true)
    );
    let mut b = batch(&design);
    b.put_record("Decision", "dec:1", decision("proposed"), Expect::New)
        .unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed);
    assert_eq!(receipt.consumer_failures.len(), 1);
    assert_eq!(receipt.consumer_failures[0].consumer, "views");
    assert_eq!(
        receipt.consumer_failures[0].failure,
        "a result could not be built from the view: Unknown edge type: NO_SUCH_LINK"
    );
    let now = design.view();
    assert!(now.record("Decision", "dec:1").unwrap().is_some());
    // Its state was dropped: the next ask builds the set again from the view.
    assert_eq!(
        as_views_answers(&views, &now, &universe),
        (BTreeSet::new(), true)
    );
    // And a commit that names no decision moves it forward again.
    let mut b = batch(&design);
    b.put_record("Requirement", "req:1", req("R"), Expect::New)
        .unwrap();
    assert!(b.commit().unwrap().consumer_failures.is_empty());
    assert_eq!(
        as_views_answers(&views, &design.view(), &universe),
        (BTreeSet::new(), false)
    );
}

on_both_backends!(
    after_any_sequence_of_batches_the_withdrawn_set_equals_the_one_built_fresh_from_a_view,
    a_view_taken_before_a_commit_reads_the_withdrawn_set_as_it_was,
    a_consumer_that_fails_does_not_fail_the_write_and_its_result_built_again_equals_a_fresh_one,
    when_views_itself_fails_to_move_its_set_forward_the_write_stands_and_the_set_is_built_again,
);
