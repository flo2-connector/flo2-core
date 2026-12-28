//! The check of interface 5 (`docs/interfaces/05-list-of-changes.md`), section 9, with `views`' own derived results:
//! the withdrawn set, which build 1 carries, and the counts, the design network and the centrality measure, which
//! build 3 adds, kept in step through `graph`'s in-step consumer mechanism.
//! Each check runs on `graph`'s stand-in design (`<check>::in_memory`), and on its open design over RocksDB
//! (`<check>::on_rocksdb`) with `views`' `rocksdb` feature. `graph`'s own checks of the same points, with a toy
//! consumer, are in the shared `graph`'s tests.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::{
    Backend, COUPLING, Expect, LEFT_OUT, TestBatch, as_network, as_views_answers, batch,
    chains_definition, decision, definitions, fresh_centrality, fresh_count, fresh_network,
    fresh_withdrawn, on_both_backends, props, req,
};
use graph::{
    Change, Changes, DerivedState, InStepConsumer, Properties, ReadCounter, ReadKind, Reader,
    TellsInStep as _, Value,
};
use views::{ChainedTo, Chains, Count, Definitions, Derived, MadeBy, Views, Withdrawn};

/// The record type an id of these tests names, by its prefix: each generator below makes ids of one type.
fn type_of(id: &str) -> &'static str {
    match id.split(':').next() {
        Some("req") => "Requirement",
        Some("dec" | "decision") => "Decision",
        Some("cap") => "Capability",
        Some("epoch") => "DesignEpoch",
        Some("art") => "Artifact",
        Some("ver") => "Verification",
        _ => panic!("no record type for the id {id}"),
    }
}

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
fn random_write(b: &mut TestBatch, n: &mut Numbers) {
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
            b.change_record("Decision", &id, props(&[("status", s)]))
                .map(|_| ())
        }
        6 => b.delete_record("Decision", &d(n)).map(|_| ()),
        7 | 8 => {
            let (from, to) = (d(n), r(n));
            b.put_link(
                "OBSOLETES",
                type_of(&from),
                &from,
                type_of(&to),
                &to,
                Properties::new(),
            )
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
            b.put_link(
                "OBSOLETES",
                type_of(&from),
                &from,
                type_of(&to),
                &to,
                Properties::new(),
            )
            .map(|_| ())
        }
        _ => {
            let (from, to) = (r(n), r(n));
            b.put_link(
                "DEPENDS_ON",
                type_of(&from),
                &from,
                type_of(&to),
                &to,
                Properties::new(),
            )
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
        let (set, built) = as_views_answers(&views, &*design.view(), &universe);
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
                b.go_back(mark);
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
            let (set, built) = as_views_answers(&views, &*now, &universe);
            assert!(
                !built,
                "seed {seed}: the set was moved forward at the commit, not built again"
            );
            assert_eq!(set, fresh_withdrawn(&*now), "seed {seed}");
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
    b.put_link(
        "OBSOLETES",
        "Decision",
        "dec:1",
        "Requirement",
        "req:1",
        Properties::new(),
    )
    .unwrap();
    b.commit().unwrap();
    let held = design.view();
    assert_eq!(
        as_views_answers(&views, &*held, &universe),
        (BTreeSet::new(), true)
    );

    // Accepted: the record is withdrawn from this commit on.
    let mut b = batch(&design);
    b.change_record("Decision", "dec:1", props(&[("status", "accepted")]))
        .unwrap();
    b.commit().unwrap();
    let accepted = design.view();
    let withdrawn: BTreeSet<String> = ["req:1".to_string()].into();
    assert_eq!(
        as_views_answers(&views, &*accepted, &universe),
        (withdrawn.clone(), false)
    );
    // The link deleted: withdrawn no more.
    let mut b = batch(&design);
    b.delete_link("OBSOLETES", "dec:1", "req:1").unwrap();
    b.commit().unwrap();
    assert_eq!(
        as_views_answers(&views, &*design.view(), &universe),
        (BTreeSet::new(), false)
    );

    // Each view held across those commits reads the set as it was at its own commit, without building it again.
    assert_eq!(
        as_views_answers(&views, &*held, &universe),
        (BTreeSet::new(), false)
    );
    assert_eq!(
        as_views_answers(&views, &*accepted, &universe),
        (withdrawn, false)
    );
    assert_eq!(fresh_withdrawn(&*held), BTreeSet::new());
}

/// A toy in-step consumer beside `views`: the number of decisions, made to fail once.
#[derive(Default)]
struct DecisionCount {
    fail_next: AtomicBool,
}

fn decisions(view: &dyn Reader) -> u64 {
    view.count_records(Some("Decision")).unwrap()
}

impl InStepConsumer for DecisionCount {
    fn name(&self) -> &str {
        "decision count"
    }

    fn move_forward(
        &self,
        changes: &Changes,
        _before: &dyn Reader,
        after: &dyn Reader,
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
    b.put_link(
        "OBSOLETES",
        "Decision",
        "dec:1",
        "Requirement",
        "req:1",
        Properties::new(),
    )
    .unwrap();
    b.commit().unwrap();
    let view = design.view();
    view.attach_derived(toy_id, Arc::new(decisions(&*view)));
    as_views_answers(&views, &*view, &universe);
    drop(view);

    // The toy fails at a commit that withdraws a record and adds a decision.
    toy.fail_next.store(true, Ordering::Relaxed);
    let mut b = batch(&design);
    b.change_record("Decision", "dec:1", props(&[("status", "accepted")]))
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
    let rebuilt = now.attach_derived(toy_id, Arc::new(decisions(&*now)));
    assert_eq!(rebuilt.downcast_ref::<u64>(), Some(&2));
    let (set, built) = as_views_answers(&views, &*now, &universe);
    assert!(!built);
    assert_eq!(set, fresh_withdrawn(&*now));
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
        ..definitions()
    };
    design.does_not_know(
        ReadKind::LinksOut,
        "NO_SUCH_LINK",
        "Unknown edge type: NO_SUCH_LINK",
    );
    let views = Views::register(&design, broken).unwrap();
    let universe = universe();
    assert_eq!(
        as_views_answers(&views, &*design.view(), &universe),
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
        "the withdrawn set could not be moved forward: Unknown edge type: NO_SUCH_LINK"
    );
    let now = design.view();
    assert!(now.record("Decision", "dec:1").unwrap().is_some());
    // Its state was dropped: the next ask builds the set again from the view.
    assert_eq!(
        as_views_answers(&views, &*now, &universe),
        (BTreeSet::new(), true)
    );
    // And a commit that names no decision moves it forward again.
    let mut b = batch(&design);
    b.put_record("Requirement", "req:1", req("R"), Expect::New)
        .unwrap();
    assert!(b.commit().unwrap().consumer_failures.is_empty());
    assert_eq!(
        as_views_answers(&views, &*design.view(), &universe),
        (BTreeSet::new(), false)
    );
}

/// The counts the sequences below ask for: records of a member type, of a review record's type and of a type left
/// out of the network; links that couple and links that do not.
const COUNTS: [Count<'static>; 8] = [
    Count::Records("Requirement"),
    Count::Records("Capability"),
    Count::Records("Decision"),
    Count::Records("DesignEpoch"),
    Count::Links("SATISFIES"),
    Count::Links("DEPENDS_ON"),
    Count::Links("GOVERNED_BY"),
    Count::Links("OBSOLETES"),
];

/// One random write over records the design network holds and records it leaves out, and links that couple and
/// links that do not: a record put (made or changed), changed or deleted; a link put (made or changed) or deleted.
/// A write the design refuses leaves the batch as it was.
fn random_structural_write(b: &mut TestBatch, n: &mut Numbers) {
    let r = |n: &mut Numbers| format!("req:{}", n.below(8));
    let c = |n: &mut Numbers| format!("cap:{}", n.below(4));
    // A decision, or now and then the review record an acknowledgement writes, which the network leaves out.
    let d = |n: &mut Numbers| match n.below(4) {
        0 => "decision:ack:gap-0".to_string(),
        k => format!("dec:{k}"),
    };
    let e = |n: &mut Numbers| format!("epoch:{}", n.below(2));
    let _ = match n.below(24) {
        0 | 1 => {
            let id = r(n);
            b.put_record("Requirement", &id, req(&id), Expect::Either)
                .map(|_| ())
        }
        2 => b.delete_record("Requirement", &r(n)).map(|_| ()),
        3 => b
            .put_record(
                "Capability",
                &c(n),
                props(&[("name", "Do it"), ("description", "Does it.")]),
                Expect::Either,
            )
            .map(|_| ()),
        4 => b.delete_record("Capability", &c(n)).map(|_| ()),
        5 => {
            let id = d(n);
            b.put_record("Decision", &id, decision("proposed"), Expect::Either)
                .map(|_| ())
        }
        6 => b.delete_record("Decision", &d(n)).map(|_| ()),
        7 => b
            .put_record(
                "DesignEpoch",
                &e(n),
                props(&[("name", "E")]),
                Expect::Either,
            )
            .map(|_| ()),
        8 => b.delete_record("DesignEpoch", &e(n)).map(|_| ()),
        9..=12 => {
            let (from, to) = (c(n), r(n));
            let coverage = ["full", "partial"][n.below(2) as usize];
            b.put_link(
                "SATISFIES",
                type_of(&from),
                &from,
                type_of(&to),
                &to,
                props(&[("coverage", coverage)]),
            )
            .map(|_| ())
        }
        13 | 14 => {
            let (from, to) = (r(n), r(n));
            b.put_link(
                "DEPENDS_ON",
                type_of(&from),
                &from,
                type_of(&to),
                &to,
                Properties::new(),
            )
            .map(|_| ())
        }
        15 | 16 => {
            let (from, to) = (r(n), d(n));
            b.put_link(
                "GOVERNED_BY",
                type_of(&from),
                &from,
                type_of(&to),
                &to,
                Properties::new(),
            )
            .map(|_| ())
        }
        17 => {
            // A coupling link from a record of a type left out.
            let (from, to) = (e(n), r(n));
            b.put_link(
                "DEPENDS_ON",
                type_of(&from),
                &from,
                type_of(&to),
                &to,
                Properties::new(),
            )
            .map(|_| ())
        }
        18 => {
            // A link that does not couple.
            let (from, to) = (d(n), r(n));
            b.put_link(
                "OBSOLETES",
                type_of(&from),
                &from,
                type_of(&to),
                &to,
                Properties::new(),
            )
            .map(|_| ())
        }
        19 => b
            .change_record("Requirement", &r(n), props(&[("statement", "Changed.")]))
            .map(|_| ()),
        20 => b.delete_link("SATISFIES", &c(n), &r(n)).map(|_| ()),
        21 => b.delete_link("DEPENDS_ON", &r(n), &r(n)).map(|_| ()),
        22 => b.delete_link("GOVERNED_BY", &r(n), &d(n)).map(|_| ()),
        _ => b.delete_link("OBSOLETES", &d(n), &r(n)).map(|_| ()),
    };
}

/// One random write that leaves the design network as it was, most of the time: a record's properties changed, a
/// record of a type left out put or deleted (whose coupling links, deleted with it, do touch it), a link that does
/// not couple put or deleted, or a coupling link's properties changed.
fn random_quiet_write(b: &mut TestBatch, n: &mut Numbers) {
    let r = |n: &mut Numbers| format!("req:{}", n.below(8));
    let _ = match n.below(7) {
        0 => {
            let statement = ["Changed.", "Changed again."][n.below(2) as usize];
            b.change_record("Requirement", &r(n), props(&[("statement", statement)]))
                .map(|_| ())
        }
        1 => {
            let id = format!("dec:{}", 1 + n.below(3));
            let status = STATUSES[n.below(4) as usize];
            b.change_record("Decision", &id, props(&[("status", status)]))
                .map(|_| ())
        }
        2 => b
            .put_record(
                "DesignEpoch",
                &format!("epoch:{}", n.below(2)),
                props(&[("name", "E")]),
                Expect::Either,
            )
            .map(|_| ()),
        3 => b
            .delete_record("DesignEpoch", &format!("epoch:{}", n.below(2)))
            .map(|_| ()),
        4 => {
            let (from, to) = (format!("dec:{}", 1 + n.below(3)), r(n));
            b.put_link(
                "OBSOLETES",
                type_of(&from),
                &from,
                type_of(&to),
                &to,
                Properties::new(),
            )
            .map(|_| ())
        }
        5 => b
            .delete_link("OBSOLETES", &format!("dec:{}", 1 + n.below(3)), &r(n))
            .map(|_| ()),
        _ => {
            let (from, to) = (format!("cap:{}", n.below(4)), r(n));
            let coverage = ["full", "partial", "planned"][n.below(3) as usize];
            match b.link("SATISFIES", &from, &to) {
                Ok(Some(_)) => b
                    .put_link(
                        "SATISFIES",
                        type_of(&from),
                        &from,
                        type_of(&to),
                        &to,
                        props(&[("coverage", coverage)]),
                    )
                    .map(|_| ()),
                _ => Ok(()),
            }
        }
    };
}

/// Whether a commit's list makes or deletes a record of the network: one of a type the network holds that is no
/// review record. With whether the network built fresh differs from the one before, it is the test's own reading
/// of when the network must be built again (2026-12-17; until then, any record of such a type and any coupling
/// link made or deleted).
fn makes_or_deletes_a_record_of_the_network(entries: &[Change]) -> bool {
    entries.iter().any(|entry| match entry {
        Change::RecordCreated { record_type, id } | Change::RecordDeleted { record_type, id } => {
            !LEFT_OUT.contains(&record_type.as_str()) && !id.starts_with("decision:ack:")
        }
        _ => false,
    })
}

/// Whether a commit's list makes or deletes a link of a coupling type.
fn makes_or_deletes_a_coupling_link(entries: &[Change]) -> bool {
    entries.iter().any(|entry| match entry {
        Change::LinkCreated { link_type, .. } | Change::LinkDeleted { link_type, .. } => {
            COUPLING.contains(&link_type.as_str())
        }
        _ => false,
    })
}

fn after_any_sequence_of_batches_the_counts_the_network_and_the_centrality_equal_the_ones_built_fresh_from_a_view(
    backend: Backend,
) {
    // Over every seed: commits that kept the network, those of them whose list made or deleted a coupling link,
    // and commits after which it was built again.
    let mut in_all = (0, 0, 0);
    for seed in 1..=8 {
        let design = backend.design();
        let views = Views::register(&design, definitions()).unwrap();
        // Every record the sequences name, to start, so that links find their ends.
        let mut b = batch(&design);
        for i in 0..8 {
            let id = format!("req:{i}");
            b.put_record("Requirement", &id, req(&id), Expect::New)
                .unwrap();
        }
        for i in 0..4 {
            b.put_record(
                "Capability",
                &format!("cap:{i}"),
                props(&[("name", "Do it"), ("description", "Does it.")]),
                Expect::New,
            )
            .unwrap();
        }
        for id in ["decision:ack:gap-0", "dec:1", "dec:2", "dec:3"] {
            b.put_record("Decision", id, decision("proposed"), Expect::New)
                .unwrap();
        }
        b.commit().unwrap();
        let first = design.view();
        // Asked once, so each is held from here on: the counts moved forward at each commit, the network and the
        // centrality kept or dropped.
        for which in COUNTS {
            assert_eq!(
                views.count(&*first, which).unwrap(),
                fresh_count(&*first, which)
            );
        }
        assert_eq!(views.network(&*first).unwrap().len(), 15);
        assert_eq!(views.centrality(&*first).unwrap().scores(), [0.0; 15]);
        assert_eq!(views.builds(Derived::Counts), COUNTS.len() as u64);
        let mut numbers = Numbers(seed);
        let (mut committed, mut kept, mut rebuilt, mut deletes) = (0, 0, 0, 0);
        let (mut largest, mut highest) = (0, 0.0f64);
        // How many commits kept the network though their list made or deleted a coupling link.
        let mut kept_over_a_link = 0;
        let mut last = fresh_network(&*first);
        for _ in 0..150 {
            let mut b = batch(&design);
            let quiet = numbers.below(3) == 0;
            let write = |b: &mut TestBatch, n: &mut Numbers| {
                if quiet {
                    random_quiet_write(b, n)
                } else {
                    random_structural_write(b, n)
                }
            };
            let mark = (numbers.below(4) == 0).then(|| b.mark());
            for _ in 0..1 + numbers.below(6) {
                write(&mut b, &mut numbers);
            }
            if let Some(mark) = mark {
                b.go_back(mark);
                if numbers.below(2) == 0 {
                    write(&mut b, &mut numbers);
                }
            }
            if numbers.below(8) == 0 {
                b.discard();
                continue;
            }
            let receipt = b.commit().unwrap();
            assert!(receipt.consumer_failures.is_empty(), "seed {seed}");
            committed += u64::from(receipt.committed);
            deletes += receipt
                .changes
                .entries
                .iter()
                .filter(|e| matches!(e, Change::RecordDeleted { .. } | Change::LinkDeleted { .. }))
                .count();
            let now = design.view();

            // The counts: moved forward, never counted again, and equal to a fresh count.
            for which in COUNTS {
                assert_eq!(
                    views.count(&*now, which).unwrap(),
                    fresh_count(&*now, which),
                    "seed {seed}: {which:?}"
                );
            }
            assert_eq!(views.builds(Derived::Counts), COUNTS.len() as u64);

            // The network: kept when the commit left it as it was, built again when it did not, and equal to a
            // fresh one either way.
            let (built_before, measured_before) = (
                views.builds(Derived::Network),
                views.builds(Derived::Centrality),
            );
            let network = views.network(&*now).unwrap();
            let fresh = fresh_network(&*now);
            assert_eq!(as_network(&network), fresh, "seed {seed}");
            let again = views.builds(Derived::Network) - built_before;
            assert_eq!(
                again == 1,
                fresh != last || makes_or_deletes_a_record_of_the_network(&receipt.changes.entries),
                "seed {seed}: built again exactly when the list changed the network: {:?}",
                receipt.changes.entries
            );
            if again == 1 {
                rebuilt += 1;
            } else if receipt.committed {
                kept += 1;
                kept_over_a_link +=
                    usize::from(makes_or_deletes_a_coupling_link(&receipt.changes.entries));
            }
            largest = largest.max(network.link_count());

            // The centrality: kept and dropped with the network, and equal to one worked out fresh.
            let measure = views.centrality(&*now).unwrap();
            assert_eq!(views.builds(Derived::Centrality) - measured_before, again);
            assert!(Arc::ptr_eq(measure.network(), &network));
            let expected = fresh_centrality(&fresh.0, &fresh.1);
            for (id, score) in measure.iter() {
                assert!(
                    (score - expected[id]).abs() < 1e-12,
                    "seed {seed}: {id} scores {score}, fresh {}",
                    expected[id]
                );
            }
            assert_eq!(measure.scores().len(), expected.len());
            highest = measure.scores().iter().copied().fold(highest, f64::max);
            // And bit for bit the measure `views` works out fresh from this view, kept or built again.
            #[cfg(feature = "stand-in")]
            {
                use views::Kept as _;
                let anew = views::stand_in::StandInKept::over(&*now)
                    .with_network(common::network_definition())
                    .centrality()
                    .unwrap();
                let bits = |scores: &[f64]| scores.iter().map(|s| s.to_bits()).collect::<Vec<_>>();
                assert_eq!(bits(measure.scores()), bits(anew.scores()), "seed {seed}");
            }
            last = fresh;
        }
        assert!(committed > 50, "seed {seed}: {committed} commits");
        assert!(
            kept > 10 && rebuilt > 20,
            "seed {seed}: the network was kept at {kept} commits and built again after {rebuilt}"
        );
        in_all.0 += kept;
        in_all.1 += kept_over_a_link;
        in_all.2 += rebuilt;
        assert!(deletes > 40, "seed {seed}: {deletes} deletes");
        assert!(largest > 5, "seed {seed}: at most {largest} links");
        assert!(
            highest > 0.3,
            "seed {seed}: no record scored above {highest}"
        );
    }
    println!(
        "  the network kept at {} commits, of them {} whose list made or deleted a coupling link; built again \
         after {}",
        in_all.0, in_all.1, in_all.2
    );
    assert!(in_all.1 > 20, "{}", in_all.1);
}

/// One random write among four requirements and three functions that are all there: a coupling link put or
/// deleted between a function and a requirement, of the type that says the function satisfies it, of another type,
/// and of that type the other way; between two requirements; and to a requirement from a review record and from a
/// record of a type the network leaves out. A write the design refuses leaves the batch as it was.
fn random_joining_write(b: &mut TestBatch, n: &mut Numbers) {
    let r = |n: &mut Numbers| format!("req:{}", n.below(4));
    let c = |n: &mut Numbers| format!("cap:{}", n.below(3));
    let put = |b: &mut TestBatch, link_type: &str, from: &str, to: &str| {
        let properties = if link_type == "SATISFIES" {
            props(&[("coverage", "full")])
        } else {
            Properties::new()
        };
        b.put_link(link_type, type_of(from), from, type_of(to), to, properties)
            .map(|_| ())
    };
    let _ = match n.below(22) {
        0..=2 => put(b, "SATISFIES", &c(n), &r(n)),
        3..=5 => put(b, "DEPENDS_ON", &c(n), &r(n)),
        6..=8 => put(b, "DEPENDS_ON", &r(n), &c(n)),
        9 | 10 => put(b, "DEPENDS_ON", &r(n), &r(n)),
        11 => put(b, "GOVERNED_BY", &r(n), "decision:ack:gap-0"),
        12 => put(b, "DEPENDS_ON", "epoch:0", &r(n)),
        13..=15 => b.delete_link("SATISFIES", &c(n), &r(n)).map(|_| ()),
        16..=18 => b.delete_link("DEPENDS_ON", &c(n), &r(n)).map(|_| ()),
        19 | 20 => b.delete_link("DEPENDS_ON", &r(n), &c(n)).map(|_| ()),
        _ => b.delete_link("DEPENDS_ON", &r(n), &r(n)).map(|_| ()),
    };
}

/// For each two records of the network that a coupling link joins, how many join them and whether one goes each
/// way, in the test's own words: read from every coupling link of the view.
fn joined(view: &dyn Reader, ids: &[String]) -> BTreeMap<(String, String), (u32, bool)> {
    let mut joined: BTreeMap<(String, String), (u32, BTreeSet<bool>)> = BTreeMap::new();
    for t in COUPLING {
        for link in view.links_of_type(t).expect("links") {
            let link = link.expect("a link");
            if link.from != link.to && ids.contains(&link.from) && ids.contains(&link.to) {
                let forward = link.from < link.to;
                let pair = if forward {
                    (link.from, link.to)
                } else {
                    (link.to, link.from)
                };
                let at = joined.entry(pair).or_default();
                at.0 += 1;
                at.1.insert(forward);
            }
        }
    }
    joined
        .into_iter()
        .map(|(pair, (links, ways))| (pair, (links, ways.len() == 2)))
        .collect()
}

/// Two records of the network are neighbours while any coupling link joins them (2026-12-17). Through real
/// commits, with every record there from the start, so that only links decide: the network and the measure are
/// kept at every commit that leaves each two records neighbours or not as they were, and built again at every
/// other; a second link between two neighbours, of another type or the other way, and the deletion of one of
/// several, keep both; and what is kept equals what is built fresh.
fn after_any_sequence_of_batches_two_records_are_neighbours_while_any_coupling_link_joins_them(
    backend: Backend,
) {
    let (mut commits, mut kept, mut kept_over_a_link, mut rebuilt) = (0, 0, 0, 0);
    let (mut joined_by_several, mut joined_both_ways, mut highest) = (0, 0, 0.0f64);
    for seed in 1..=6 {
        let design = backend.design();
        let views = Views::register(&design, definitions()).unwrap();
        let mut b = batch(&design);
        for i in 0..4 {
            let id = format!("req:{i}");
            b.put_record("Requirement", &id, req(&id), Expect::New)
                .unwrap();
        }
        for i in 0..3 {
            b.put_record(
                "Capability",
                &format!("cap:{i}"),
                props(&[("name", "Do it"), ("description", "Does it.")]),
                Expect::New,
            )
            .unwrap();
        }
        b.put_record(
            "Decision",
            "decision:ack:gap-0",
            decision("proposed"),
            Expect::New,
        )
        .unwrap();
        b.put_record(
            "DesignEpoch",
            "epoch:0",
            props(&[("name", "E")]),
            Expect::New,
        )
        .unwrap();
        b.commit().unwrap();
        let first = design.view();
        assert_eq!(views.centrality(&*first).unwrap().scores(), [0.0; 7]);
        let mut last = fresh_network(&*first);
        let mut numbers = Numbers(0x00a0 + seed);
        for _ in 0..160 {
            let mut b = batch(&design);
            for _ in 0..1 + numbers.below(3) {
                random_joining_write(&mut b, &mut numbers);
            }
            let receipt = b.commit().unwrap();
            assert!(receipt.consumer_failures.is_empty(), "seed {seed}");
            if !receipt.committed {
                continue;
            }
            commits += 1;
            let entries = &receipt.changes.entries;
            assert!(
                !makes_or_deletes_a_record_of_the_network(entries),
                "only links are written"
            );
            let now = design.view();
            let (built_before, measured_before) = (
                views.builds(Derived::Network),
                views.builds(Derived::Centrality),
            );
            let network = views.network(&*now).unwrap();
            let fresh = fresh_network(&*now);
            assert_eq!(as_network(&network), fresh, "seed {seed}");
            let again = views.builds(Derived::Network) - built_before;
            assert_eq!(
                again == 1,
                fresh != last,
                "seed {seed}: built again exactly when two records became neighbours or stopped being: {entries:?}"
            );
            let measure = views.centrality(&*now).unwrap();
            assert_eq!(views.builds(Derived::Centrality) - measured_before, again);
            assert!(Arc::ptr_eq(measure.network(), &network));
            let expected = fresh_centrality(&fresh.0, &fresh.1);
            for (id, score) in measure.iter() {
                assert!((score - expected[id]).abs() < 1e-12, "seed {seed}: {id}");
            }
            #[cfg(feature = "stand-in")]
            {
                use views::Kept as _;
                let anew = views::stand_in::StandInKept::over(&*now)
                    .with_network(common::network_definition())
                    .centrality()
                    .unwrap();
                let bits = |scores: &[f64]| scores.iter().map(|s| s.to_bits()).collect::<Vec<_>>();
                assert_eq!(bits(measure.scores()), bits(anew.scores()), "seed {seed}");
            }
            highest = measure.scores().iter().copied().fold(highest, f64::max);
            if again == 1 {
                rebuilt += 1;
            } else {
                kept += 1;
                kept_over_a_link += usize::from(makes_or_deletes_a_coupling_link(entries));
            }
            let joined = joined(&*now, &fresh.0);
            assert_eq!(joined.len(), fresh.1.len());
            joined_by_several += usize::from(joined.values().any(|(links, _)| *links > 1));
            joined_both_ways += usize::from(joined.values().any(|(_, both)| *both));
            last = fresh;
        }
    }
    println!(
        "  commits: {commits}; the network kept: {kept}, of them over a coupling link made or deleted: \
         {kept_over_a_link}; built again: {rebuilt}; commits that left two records joined by several links: \
         {joined_by_several}, by one each way: {joined_both_ways}; the highest score: {highest:.3}"
    );
    assert!(commits > 500, "{commits}");
    assert!(kept_over_a_link > 300, "{kept_over_a_link}");
    assert!(rebuilt > 200, "{rebuilt}");
    assert!(joined_by_several > 500, "{joined_by_several}");
    assert!(joined_both_ways > 500, "{joined_both_ways}");
    assert!(highest > 0.5, "{highest}");
}

/// The ids chained to `end` built fresh from a view, in the test's own words: for each row of the table, the ids
/// its steps lead back to from the end, one step at a time, over every link of the step's types; and the end
/// itself. The one path that reads every link.
fn fresh_chained(view: &dyn Reader, table: &Chains, end: &str) -> BTreeSet<String> {
    let mut all = BTreeSet::from([end.to_string()]);
    for row in &table.rows {
        let mut at = BTreeSet::from([end.to_string()]);
        for step in row.iter().rev() {
            let mut further = BTreeSet::new();
            for link_type in step {
                for link in view.links_of_type(link_type).expect("links") {
                    let link = link.expect("a link");
                    if at.contains(&link.to) {
                        further.insert(link.from);
                    }
                }
            }
            at = further;
        }
        all.extend(at);
    }
    all
}

/// One random write over what an increment's plan is made of: an increment put, opened, closed or deleted; a
/// requirement, a capability, a file or a check put or deleted; a link of each of the table's four types put or
/// deleted; a link of another type. A write the design refuses leaves the batch as it was.
fn random_plan_write(b: &mut TestBatch, n: &mut Numbers) {
    let r = |n: &mut Numbers| format!("req:{}", n.below(6));
    let c = |n: &mut Numbers| format!("cap:{}", n.below(4));
    let a = |n: &mut Numbers| format!("art:{}", n.below(4));
    let v = |n: &mut Numbers| format!("ver:{}", n.below(2));
    let e = |n: &mut Numbers| format!("epoch:{}", n.below(3));
    // A requirement or a capability: what is scheduled, and what a file realizes or a check verifies.
    let item = |n: &mut Numbers| {
        if n.below(2) == 0 {
            format!("req:{}", n.below(6))
        } else {
            format!("cap:{}", n.below(4))
        }
    };
    let link = |b: &mut TestBatch, link_type: &str, from: &str, to: &str, p: Properties| {
        b.put_link(link_type, type_of(from), from, type_of(to), to, p)
            .map(|_| ())
    };
    let _ = match n.below(36) {
        0..=2 => {
            let id = r(n);
            b.put_record("Requirement", &id, req(&id), Expect::Either)
                .map(|_| ())
        }
        3 => b.delete_record("Requirement", &r(n)).map(|_| ()),
        4..=6 => b
            .put_record(
                "Capability",
                &c(n),
                props(&[("name", "Do it"), ("description", "Does it.")]),
                Expect::Either,
            )
            .map(|_| ()),
        7 => b.delete_record("Capability", &c(n)).map(|_| ()),
        8 | 9 => b
            .put_record(
                "Artifact",
                &a(n),
                props(&[("name", "a file")]),
                Expect::Either,
            )
            .map(|_| ()),
        10 => b.delete_record("Artifact", &a(n)).map(|_| ()),
        11 => b
            .put_record(
                "Verification",
                &v(n),
                props(&[("name", "a check")]),
                Expect::Either,
            )
            .map(|_| ()),
        12 | 13 => {
            let status = ["planned", "planned", "arrived"][n.below(3) as usize];
            b.put_record(
                "DesignEpoch",
                &e(n),
                props(&[("name", "An increment"), ("status", status)]),
                Expect::Either,
            )
            .map(|_| ())
        }
        14 | 15 => {
            let status = ["planned", "arrived", "deferred"][n.below(3) as usize];
            b.change_record("DesignEpoch", &e(n), props(&[("status", status)]))
                .map(|_| ())
        }
        16 => b
            .change_record("DesignEpoch", &e(n), props(&[("name", "Renamed")]))
            .map(|_| ()),
        17 => b.delete_record("DesignEpoch", &e(n)).map(|_| ()),
        18..=22 => link(b, "SCHEDULED_FOR", &item(n), &e(n), Properties::new()),
        23 => b.delete_link("SCHEDULED_FOR", &item(n), &e(n)).map(|_| ()),
        24..=26 => link(b, "SATISFIES", &c(n), &r(n), props(&[("coverage", "full")])),
        27 => b.delete_link("SATISFIES", &c(n), &r(n)).map(|_| ()),
        28..=30 => link(b, "REALIZES", &a(n), &item(n), Properties::new()),
        31 => b.delete_link("REALIZES", &a(n), &item(n)).map(|_| ()),
        32 | 33 => link(b, "VERIFIES", &v(n), &item(n), Properties::new()),
        34 => b.delete_link("VERIFIES", &v(n), &item(n)).map(|_| ()),
        _ => link(b, "DEPENDS_ON", &r(n), &r(n), Properties::new()),
    };
}

/// The check interface 5 asks for, for the ids chained to a record: after any sequence of batches, the result held
/// for each open increment equals the one built fresh from the view. Each open increment is asked about after every
/// commit, so from its first ask its result is held and changed in place at each commit. The ids are set against
/// the test's own reading of every link. What a result says made it is the rule's name and version as the table
/// gives them, and the commit of the view. A result held before a commit, whose record the commit's list does not
/// name, is answered after it with no read and no build.
fn after_any_sequence_of_batches_the_ids_chained_to_each_open_increment_equal_those_built_fresh(
    backend: Backend,
) {
    let table = chains_definition();
    let ids_of = |result: &ChainedTo| -> BTreeSet<String> {
        let ids: BTreeSet<String> = result.ids().map(str::to_string).collect();
        assert_eq!(ids.len(), result.count());
        ids
    };
    let (mut compared, mut carried, mut built_again, mut largest, mut changed) = (0, 0, 0, 0, 0);
    for seed in 1..=8 {
        let design = backend.design();
        let views = Views::register(&design, definitions()).unwrap();
        let mut numbers = Numbers(seed);
        // The ids each open increment held after the commit before, by the increment's id.
        let mut held: std::collections::BTreeMap<String, BTreeSet<String>> = Default::default();
        let mut committed = 0;
        for _ in 0..160 {
            let mut b = batch(&design);
            let mark = (numbers.below(5) == 0).then(|| b.mark());
            for _ in 0..1 + numbers.below(6) {
                random_plan_write(&mut b, &mut numbers);
            }
            if let Some(mark) = mark {
                b.go_back(mark);
                random_plan_write(&mut b, &mut numbers);
            }
            if numbers.below(10) == 0 {
                b.discard();
                continue;
            }
            let receipt = b.commit().unwrap();
            assert!(receipt.consumer_failures.is_empty(), "seed {seed}");
            committed += u64::from(receipt.committed);
            let now = design.view();
            let mut open = std::collections::BTreeMap::new();
            for n in 0..3 {
                let end = format!("epoch:{n}");
                let planned = now
                    .record("DesignEpoch", &end)
                    .unwrap()
                    .is_some_and(|record| {
                        record.properties.get("status") == Some(&Value::String("planned".into()))
                    });
                if !planned {
                    continue;
                }
                let counter = ReadCounter::new();
                let builds = views.builds(Derived::ChainedTo);
                let result = views
                    .chained_to(&*design.counted(counter.clone()), &end)
                    .unwrap();
                let ids = ids_of(&result);
                // What was read of the design: every ask but the one for the kept results themselves.
                let read = counter.total() - counter.get(ReadKind::Derived);
                assert_eq!(
                    ids,
                    fresh_chained(&*now, &table, &end),
                    "seed {seed}, {end}"
                );
                assert_eq!(
                    result.made_by(),
                    MadeBy {
                        rule: table.rule,
                        version: table.version,
                        current_at: now.commit_number(),
                    },
                    "seed {seed}, {end}"
                );
                compared += 1;
                largest = largest.max(ids.len());
                // Whether this commit's list names the increment's own record.
                let named = receipt.changes.entries.iter().any(|entry| {
                    matches!(entry,
                        Change::RecordCreated { id, .. }
                        | Change::RecordChanged { id, .. }
                        | Change::RecordDeleted { id, .. } if *id == end)
                });
                match held.get(&end) {
                    Some(before) if !named => {
                        assert_eq!(
                            (read, views.builds(Derived::ChainedTo)),
                            (0, builds),
                            "seed {seed}, {end}: held before the commit, it is answered with no read and no build"
                        );
                        carried += 1;
                        changed += u64::from(*before != ids);
                    }
                    Some(_) => {}
                    None => {
                        assert_eq!(views.builds(Derived::ChainedTo), builds + 1);
                        assert_eq!(counter.get(ReadKind::LinksIn), read);
                        built_again += 1;
                    }
                }
                open.insert(end, ids);
            }
            held = open;
        }
        assert!(committed > 60, "seed {seed}: {committed} commits");
    }
    // The sequences are of the kind that tells: plans grew, most results were carried from one commit to the next
    // and many of those were changed on the way, and some were built again after an increment closed and opened.
    println!(
        "  results compared: {compared}; held from the commit before: {carried}, of them changed: {changed}; built \
         on the ask: {built_again}; the most ids chained to one increment: {largest}"
    );
    assert!(compared > 800, "{compared}");
    assert!(carried > 500, "{carried}");
    assert!(changed > 100, "{changed}");
    assert!(built_again > 20, "{built_again}");
    assert!(largest > 6, "{largest}");
}

on_both_backends!(
    after_any_sequence_of_batches_the_withdrawn_set_equals_the_one_built_fresh_from_a_view,
    a_view_taken_before_a_commit_reads_the_withdrawn_set_as_it_was,
    a_consumer_that_fails_does_not_fail_the_write_and_its_result_built_again_equals_a_fresh_one,
    when_views_itself_fails_to_move_its_set_forward_the_write_stands_and_the_set_is_built_again,
    after_any_sequence_of_batches_the_counts_the_network_and_the_centrality_equal_the_ones_built_fresh_from_a_view,
    after_any_sequence_of_batches_two_records_are_neighbours_while_any_coupling_link_joins_them,
    after_any_sequence_of_batches_the_ids_chained_to_each_open_increment_equal_those_built_fresh,
);
