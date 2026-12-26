//! The check of interface 5 (`docs/interfaces/05-list-of-changes.md`), section 9, for what `graph` alone can show:
//! with a toy in-step consumer and a toy follow-behind consumer in place of `views` and `search`. Each check runs on
//! both store backends (`<check>::in_memory`, and `<check>::on_rocksdb` with `graph`'s `rocksdb` feature). The
//! same points with `views`' own derived result are checked in `crates/views/tests`.
//!
//! The generated sequences of the first check also hold a fact of the store after every commit (2026-12-16;
//! interface 3, rule 7; detailed design 3, section 8): a link ends at records, and is found from both its ends.
//!
//! Not here: the two points about the text index (killed between the store's commit and the index taking the list
//! in; a search on a view at commit N finding a record written in it) moved to build 3 as a check of their own, on
//! the owner's word of 2026-12-06.

mod common;

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{Backend, all, batch, cap, on_both_backends, req};
use graph::{
    ById, Change, Changes, CommitNumber, ConsumerId, DerivedState, Design, Expect, ImportWrite,
    InStepConsumer, LISTS_KEPT, ListsAfter, Reader, View, WriterFacts, props,
};

/// Every record of the three types the sequences write, by its type and id, and every link out of them, as one
/// sorted set. A record is held by its type as well as its id, since one id may be held by records of two types.
type Contents = BTreeSet<String>;

const TYPES: [&str; 3] = ["Requirement", "TemporalFact", "Capability"];

fn link_line(link_type: &str, from: &str, to: &str) -> String {
    format!("{link_type} {from} -> {to}")
}

fn record_line(record_type: &str, id: &str) -> String {
    format!("{record_type} {id}")
}

/// The set built fresh from a view: the one path that scans.
fn fresh(view: &dyn Reader) -> Contents {
    let mut set = Contents::new();
    for record_type in TYPES {
        for record in all(view.records_of_type(record_type)) {
            for link in all(view.links_out(&record.id, None)) {
                set.insert(link_line(&link.link_type, &link.from, &link.to));
            }
            set.insert(record_line(record_type, &record.id));
        }
    }
    set
}

/// What the store holds of its links, read from the view a commit left (interface 3, rule 7). Every link the view
/// lists, of every link type the schema names, has a record at each end. Each of those links is among the links out
/// of its first end and among the links into its second. And every link out of or into a record the view holds is
/// among the links listed.
fn every_link_ends_at_records_and_is_found_from_both_its_ends(view: &View, said: &str) {
    let mut listed = BTreeSet::new();
    for link_type in schema::the_schema().link_types() {
        for link in all(view.links_of_type(link_type)) {
            let line = link_line(&link.link_type, &link.from, &link.to);
            for end in [&link.from, &link.to] {
                assert!(
                    !matches!(view.record_by_id(end).unwrap(), ById::Absent),
                    "{said}: {line} ends at {end}, which no record holds"
                );
            }
            assert!(
                all(view.links_out(&link.from, Some(link_type)))
                    .iter()
                    .any(|l| l.to == link.to),
                "{said}: {line} is not among the links out of its first end"
            );
            assert!(
                all(view.links_in(&link.to, Some(link_type)))
                    .iter()
                    .any(|l| l.from == link.from),
                "{said}: {line} is not among the links into its second end"
            );
            listed.insert(line);
        }
    }
    for record_type in TYPES {
        for record in all(view.records_of_type(record_type)) {
            for link in all(view.links_out(&record.id, None))
                .into_iter()
                .chain(all(view.links_in(&record.id, None)))
            {
                let line = link_line(&link.link_type, &link.from, &link.to);
                assert!(
                    listed.contains(&line),
                    "{said}: {line}, at the record {}, is not among the links of its type",
                    record.id
                );
            }
        }
    }
}

/// An in-step consumer whose state is the set, moved forward by each list alone (it reads neither view).
#[derive(Default)]
struct Mirror {
    calls: AtomicU64,
    fail_next: Mutex<bool>,
    panic_next: Mutex<bool>,
}

impl InStepConsumer for Mirror {
    fn name(&self) -> &str {
        "mirror"
    }

    fn move_forward(
        &self,
        changes: &Changes,
        _before: &dyn Reader,
        after: &dyn Reader,
        state: &DerivedState,
    ) -> Result<DerivedState, String> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if std::mem::take(&mut *self.fail_next.lock().unwrap()) {
            return Err("made to fail".into());
        }
        if std::mem::take(&mut *self.panic_next.lock().unwrap()) {
            panic!("made to panic");
        }
        let mut set = state.downcast_ref::<Contents>().ok_or("not a set")?.clone();
        let Changes::List(list) = changes else {
            return Ok(Arc::new(fresh(after)));
        };
        for entry in &list.entries {
            match entry {
                Change::RecordCreated { record_type, id } => {
                    set.insert(record_line(record_type, id));
                }
                Change::RecordDeleted { record_type, id } => {
                    set.remove(&record_line(record_type, id));
                }
                Change::LinkCreated {
                    link_type,
                    from,
                    to,
                } => {
                    set.insert(link_line(link_type, from, to));
                }
                Change::LinkDeleted {
                    link_type,
                    from,
                    to,
                } => {
                    set.remove(&link_line(link_type, from, to));
                }
                Change::RecordChanged { .. } | Change::LinkChanged { .. } => {}
            }
        }
        Ok(Arc::new(set))
    }
}

fn state_of(view: &View, id: ConsumerId) -> Option<Contents> {
    view.derived(id)
        .map(|s| s.downcast_ref::<Contents>().expect("a set").clone())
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

/// One random write: a record put, deleted or changed; a link put or deleted; a fact put whose paired property
/// draws a link; or a record of another type put under an id a requirement may hold, or deleted from under it (an
/// id may be held by records of several types: detailed design 3, choice G1). A write the design refuses (a link
/// to a missing record, say) leaves the batch as it was.
fn random_write(b: &mut graph::Batch, numbers: &mut Numbers) {
    let name = |n: u64| format!("req:{n}");
    let (x, y) = (name(numbers.below(10)), name(numbers.below(10)));
    let _ = match numbers.below(10) {
        0 | 1 => b
            .put_record("Requirement", &x, req(&x), Expect::Either)
            .map(|_| ()),
        2 => b.delete_record("Requirement", &x).map(|_| ()),
        3 => b
            .put_link(
                "DEPENDS_ON",
                "Requirement",
                &x,
                "Requirement",
                &y,
                props! {},
            )
            .map(|_| ()),
        4 => b.delete_link("DEPENDS_ON", &x, &y).map(|_| ()),
        5 => b
            .put_record(
                "TemporalFact",
                &format!("fact:{}", numbers.below(4)),
                props! {"subject_id" => x},
                Expect::Either,
            )
            .map(|_| ()),
        6 => b
            .delete_record("TemporalFact", &format!("fact:{}", numbers.below(4)))
            .map(|_| ()),
        7 => b
            .change_record(
                "Requirement",
                &x,
                props! {"priority" => ["low", "high"][numbers.below(2) as usize]},
                &[],
            )
            .map(|_| ()),
        8 => b
            .put_record("Capability", &x, cap(&x), Expect::Either)
            .map(|_| ()),
        _ => b.delete_record("Capability", &x).map(|_| ()),
    };
}

/// The writes of one import batch: a requirement as an import gives it, a link from it to another requirement, and
/// a link from it to an id that neither the batch nor the design holds. Answers how many of the links were skipped
/// for an end no record holds, as an import skips them.
fn imported_writes(b: &mut graph::Batch, numbers: &mut Numbers) -> u64 {
    let name = |n: u64| format!("req:{n}");
    let (x, y) = (name(numbers.below(10)), name(numbers.below(10)));
    let _ = b.put_imported_record("Requirement", &x, req(&x), None);
    let mut skipped = 0;
    for to in [y, "req:nobody-holds".to_string()] {
        if to == x {
            continue;
        }
        let put = b.put_imported_link(
            "DEPENDS_ON",
            "Requirement",
            &x,
            "Requirement",
            &to,
            props! {},
        );
        if matches!(put, Ok(ImportWrite::Skipped)) {
            skipped += 1;
        }
    }
    skipped
}

fn after_any_sequence_of_batches_each_derived_result_equals_the_one_built_fresh(backend: Backend) {
    // What the sequences made, over every seed: imported links skipped for an end no record holds, records deleted
    // with links at them, and ids held by records of two types when a commit was done.
    let (mut skipped, mut deleted_with_links, mut held_twice) = (0, 0, 0);
    for seed in 1..=8 {
        let design = backend.design();
        let mirror = Arc::new(Mirror::default());
        let id = design.register_in_step(mirror.clone()).unwrap();
        let view = design.view();
        view.attach_derived(id, Arc::new(fresh(&view)));
        let mut numbers = Numbers(seed);
        let mut committed = 0;
        for at in 0..150 {
            let b = if numbers.below(10) == 0 {
                // Now and then an import batch in place of an ordinary one.
                let mut b = design
                    .import_batch(
                        Duration::from_secs(5),
                        WriterFacts::nobody("an import"),
                        false,
                    )
                    .unwrap();
                skipped += imported_writes(&mut b, &mut numbers);
                b
            } else {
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
                b
            };
            let so_far = b.changes_so_far().unwrap();
            let receipt = b.commit().unwrap();
            assert!(receipt.consumer_failures.is_empty(), "seed {seed}");
            // What the batch said it had changed is what its commit lists.
            assert_eq!(so_far, receipt.changes.entries, "seed {seed}, batch {at}");
            committed += u64::from(receipt.committed);
            let entries = &receipt.changes.entries;
            // A record deleted in this commit whose links the same commit lists as deleted.
            let has_link_deleted = |id: &String| {
                entries.iter().any(|entry| {
                    matches!(entry, Change::LinkDeleted { from, to, .. } if from == id || to == id)
                })
            };
            deleted_with_links += entries
                .iter()
                .filter(|entry| matches!(entry, Change::RecordDeleted { id, .. } if has_link_deleted(id)))
                .count();
            let now = design.view();
            // Moved forward at every commit, never attached again: the state is there, and equals the fresh one.
            assert_eq!(state_of(&now, id), Some(fresh(&now)), "seed {seed}");
            // And the store's own fact about its links holds after this commit as after every other.
            every_link_ends_at_records_and_is_found_from_both_its_ends(
                &now,
                &format!("seed {seed}, batch {at}"),
            );
            held_twice += (0..10)
                .filter(|n| {
                    matches!(
                        now.record_by_id(&format!("req:{n}")).unwrap(),
                        ById::Several(_)
                    )
                })
                .count();
        }
        assert_eq!(
            mirror.calls.load(Ordering::Relaxed),
            committed,
            "seed {seed}"
        );
        assert!(committed > 50, "seed {seed}: {committed} commits");
    }
    // The sequences made the writes the fact is about: without them it would be held of nothing.
    println!(
        "  imported links skipped: {skipped}; records deleted with links at them: {deleted_with_links}; ids held \
         by records of two types, counted at each commit: {held_twice}"
    );
    assert!(skipped > 0, "no imported link was skipped");
    assert!(
        deleted_with_links > 0,
        "no record was deleted with links at it"
    );
    assert!(held_twice > 0, "no id was held by records of two types");
}

fn a_view_taken_before_a_commit_reads_the_derived_results_as_they_were(backend: Backend) {
    let design = backend.design();
    let mirror = Arc::new(Mirror::default());
    let id = design.register_in_step(mirror.clone()).unwrap();
    let view = design.view();
    view.attach_derived(id, Arc::new(fresh(&view)));
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.put_record("Requirement", "req:b", req("B"), Expect::New)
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
    b.commit().unwrap();

    let held = design.view();
    let as_it_was = state_of(&held, id).expect("moved forward");
    assert_eq!(as_it_was, fresh(&held));
    let mut numbers = Numbers(7);
    for _ in 0..20 {
        let mut b = batch(&design);
        for _ in 0..3 {
            random_write(&mut b, &mut numbers);
        }
        b.commit().unwrap();
    }
    b = batch(&design);
    b.delete_record("Requirement", "req:a").unwrap();
    b.commit().unwrap();
    let now = design.view();
    assert_ne!(state_of(&now, id), Some(as_it_was.clone()));
    assert_eq!(state_of(&now, id), Some(fresh(&now)));
    // The view held across those commits reads its derived result, and the records under it, as they were.
    assert_eq!(state_of(&held, id), Some(as_it_was.clone()));
    assert_eq!(fresh(&held), as_it_was);
}

/// What the store does today, held as a fact and not as a wish (2026-12-17). An id may be held by records of two
/// types, and a link is kept by its type and its two ids, with no word of which type's record an end was written
/// for. So a record deleted from under an id takes every link at that id with it, the links written for the other
/// type's record among them, and the commit's list names each link deleted. reflow2 0.105.0 does the same. The
/// rule that a link ends at records still holds after it: the id still holds a record, and no link is left at it.
fn a_record_deleted_from_under_an_id_takes_the_links_at_that_id_with_it(backend: Backend) {
    let design = backend.design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.put_record("Requirement", "req:b", req("B"), Expect::New)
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
    // A second record under the first one's id, of another type.
    b.put_record("Capability", "req:a", cap("A"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    let before = design.view();
    assert!(matches!(
        before.record_by_id("req:a").unwrap(),
        ById::Several(_)
    ));
    assert_eq!(all(before.links_of_type("DEPENDS_ON")).len(), 1);

    let mut b = batch(&design);
    b.delete_record("Capability", "req:a").unwrap();
    let receipt = b.commit().unwrap();
    let after = design.view();
    // The requirement is still there, alone under the id, and the link written for it is gone.
    assert!(matches!(
        after.record_by_id("req:a").unwrap(),
        ById::One(record) if record.record_type == "Requirement"
    ));
    assert!(all(after.links_of_type("DEPENDS_ON")).is_empty());
    assert!(all(after.links_out("req:a", None)).is_empty());
    assert!(all(after.links_in("req:b", None)).is_empty());
    assert!(receipt.changes.entries.iter().any(|entry| matches!(
        entry,
        Change::LinkDeleted { link_type, from, to }
            if link_type == "DEPENDS_ON" && from == "req:a" && to == "req:b"
    )));
    every_link_ends_at_records_and_is_found_from_both_its_ends(&after, "after the delete");
}

fn a_consumer_with_no_state_is_not_called(backend: Backend) {
    let design = backend.design();
    let mirror = Arc::new(Mirror::default());
    let id = design.register_in_step(mirror.clone()).unwrap();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    assert_eq!(mirror.calls.load(Ordering::Relaxed), 0);
    assert!(design.view().derived(id).is_none());
}

fn a_consumer_made_to_fail_does_not_fail_the_write_and_its_result_built_again_equals_the_fresh_one(
    backend: Backend,
) {
    let design = backend.design();
    let mirror = Arc::new(Mirror::default());
    let id = design.register_in_step(mirror.clone()).unwrap();
    let view = design.view();
    view.attach_derived(id, Arc::new(fresh(&view)));
    *mirror.fail_next.lock().unwrap() = true;

    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed);
    assert_eq!(receipt.consumer_failures.len(), 1);
    assert_eq!(receipt.consumer_failures[0].consumer, "mirror");
    assert_eq!(receipt.consumer_failures[0].failure, "made to fail");

    // The write stands; the state was dropped and is built again from the view when next asked for.
    let now = design.view();
    assert_eq!(now.commit_number(), receipt.commit);
    assert!(now.record("Requirement", "req:a").unwrap().is_some());
    assert!(now.derived(id).is_none());
    now.attach_derived(id, Arc::new(fresh(&now)));
    assert_eq!(state_of(&now, id), Some(fresh(&now)));
    // From there it is moved forward again, and stays equal to the fresh one.
    let mut b = batch(&design);
    b.put_record("Requirement", "req:b", req("B"), Expect::New)
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:b",
        "Requirement",
        "req:a",
        props! {},
    )
    .unwrap();
    assert!(b.commit().unwrap().consumer_failures.is_empty());
    let now = design.view();
    assert_eq!(state_of(&now, id), Some(fresh(&now)));
}

/// A consumer that panics is a consumer that failed (owner's word, 2026-12-06): the write stands and its commit is
/// answered, the failure is reported with the panic's words, and the state is built again when next asked for.
fn a_consumer_that_panics_is_reported_as_failed_and_the_write_stands(backend: Backend) {
    let design = backend.design();
    let mirror = Arc::new(Mirror::default());
    let id = design.register_in_step(mirror.clone()).unwrap();
    let view = design.view();
    view.attach_derived(id, Arc::new(fresh(&view)));
    *mirror.panic_next.lock().unwrap() = true;

    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed);
    assert_eq!(receipt.consumer_failures.len(), 1);
    assert_eq!(receipt.consumer_failures[0].consumer, "mirror");
    assert_eq!(
        receipt.consumer_failures[0].failure,
        "panicked: made to panic"
    );

    let now = design.view();
    assert_eq!(now.commit_number(), receipt.commit);
    assert!(now.record("Requirement", "req:a").unwrap().is_some());
    assert!(now.derived(id).is_none());
    // The next batch opens: the writer was let go of.
    now.attach_derived(id, Arc::new(fresh(&now)));
    let mut b = batch(&design);
    b.put_record("Requirement", "req:b", req("B"), Expect::New)
        .unwrap();
    assert!(b.commit().unwrap().consumer_failures.is_empty());
    let now = design.view();
    assert_eq!(state_of(&now, id), Some(fresh(&now)));
}

/// A follow-behind consumer's bell: the commit numbers it was rung with.
fn bell(rung: &Arc<Mutex<Vec<u64>>>) -> graph::Bell {
    let rung = Arc::clone(rung);
    Box::new(move |n: CommitNumber| rung.lock().unwrap().push(n.get()))
}

fn lists(answer: ListsAfter) -> Vec<Changes> {
    match answer {
        ListsAfter::Lists(lists) => lists,
        ListsAfter::EverythingMayHaveChanged => panic!("a list is missing"),
    }
}

fn write_one(design: &Design, id: &str) -> CommitNumber {
    let mut b = batch(design);
    b.put_record("Requirement", id, req(id), Expect::New)
        .unwrap();
    b.commit().unwrap().commit
}

fn lists_arrive_in_commit_order_with_none_left_out_and_the_bell_rings_after_each_commit(
    backend: Backend,
) {
    let design = backend.design();
    let rung = Arc::new(Mutex::new(Vec::new()));
    design.register_follower("search", bell(&rung)).unwrap();
    let start = design.view().commit_number();
    let numbers: Vec<u64> = ["req:a", "req:b", "req:c"]
        .iter()
        .map(|id| write_one(&design, id).get())
        .collect();
    assert_eq!(*rung.lock().unwrap(), numbers);
    let got = lists(design.lists_after(start).unwrap());
    assert_eq!(
        got.iter().map(|c| c.after().get()).collect::<Vec<_>>(),
        numbers
    );
    let Changes::List(first) = &got[0] else {
        panic!("a list")
    };
    assert_eq!(
        first.entries,
        [Change::RecordCreated {
            record_type: "Requirement".into(),
            id: "req:a".into()
        }]
    );
    // From a later number, only the later lists.
    let later = lists(design.lists_after(CommitNumber::new(numbers[1])).unwrap());
    assert_eq!(later.len(), 1);
    // A number from before any list was kept: build again from a view.
    assert_eq!(
        design.lists_after(CommitNumber::ZERO).unwrap(),
        ListsAfter::EverythingMayHaveChanged
    );
}

fn a_list_is_kept_until_every_follower_confirms_it_and_a_view_held_across_its_deletion_still_reads_it(
    backend: Backend,
) {
    let design = backend.design();
    let rung = Arc::new(Mutex::new(Vec::new()));
    let search = design.register_follower("search", bell(&rung)).unwrap();
    let start = design.view().commit_number();
    let first = write_one(&design, "req:a");
    let second = write_one(&design, "req:b");
    let held = design.view();

    // Confirmed through the second, written with the next commit, which deletes the two lists.
    design.confirm(search, second);
    let third = write_one(&design, "req:c");
    assert_eq!(
        design.lists_after(start).unwrap(),
        ListsAfter::EverythingMayHaveChanged
    );
    let kept = lists(design.lists_after(second).unwrap());
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].after(), third);
    // The view held across that commit still reads them.
    let old = lists(held.lists_after(start).unwrap());
    assert_eq!(
        old.iter().map(Changes::after).collect::<Vec<_>>(),
        [first, second]
    );
}

fn after_a_stop_without_warning_a_follower_replays_the_lists_after_its_last_confirmed_number(
    backend: Backend,
) {
    let design = backend.design();
    let search = design
        .register_follower("search", Box::new(|_| {}))
        .unwrap();
    let a = write_one(&design, "req:a");
    design.confirm(search, a);
    write_one(&design, "req:b");
    write_one(&design, "req:c");
    // The program stops before the follower takes the last two lists in; the next open finds them.
    let (reopened, _) = design.reopen();
    let rung = Arc::new(Mutex::new(Vec::new()));
    reopened.register_follower("search", bell(&rung)).unwrap();
    let replay = lists(reopened.lists_after(a).unwrap());
    assert_eq!(replay.len(), 2);
    // Lists are still written after the reopen for the follower confirmed before it.
    write_one(&reopened, "req:d");
    assert_eq!(lists(reopened.lists_after(a).unwrap()).len(), 3);
}

fn no_more_than_the_lists_kept_are_held_unconfirmed(backend: Backend) {
    let design = backend.design();
    design
        .register_follower("search", Box::new(|_| {}))
        .unwrap();
    let start = design.view().commit_number();
    let mut last = start;
    for i in 0..LISTS_KEPT + 5 {
        last = write_one(&design, &format!("req:{i}"));
    }
    assert_eq!(
        design.lists_after(start).unwrap(),
        ListsAfter::EverythingMayHaveChanged
    );
    let kept = CommitNumber::new(last.get() - LISTS_KEPT);
    assert_eq!(
        lists(design.lists_after(kept).unwrap()).len() as u64,
        LISTS_KEPT
    );
}

fn a_list_over_the_limit_is_handed_on_as_everything_may_have_changed(backend: Backend) {
    let design = backend.design();
    let mirror = Arc::new(Mirror::default());
    let id = design.register_in_step(mirror.clone()).unwrap();
    design
        .register_follower("search", Box::new(|_| {}))
        .unwrap();
    let view = design.view();
    view.attach_derived(id, Arc::new(fresh(&view)));
    let start = view.commit_number();
    let mut b = design
        .import_batch(
            Duration::from_secs(1),
            WriterFacts::nobody("an import"),
            false,
        )
        .unwrap();
    for i in 0..=graph::LIST_LIMIT {
        let id = format!("req:{i:05}");
        b.put_imported_record("Requirement", &id, req(&id), None)
            .unwrap();
    }
    let receipt = b.commit().unwrap();
    assert_eq!(receipt.changes.entries.len(), graph::LIST_LIMIT + 1);
    let got = lists(design.lists_after(start).unwrap());
    assert!(matches!(
        got[0],
        Changes::EverythingMayHaveChanged { after, .. } if after == receipt.commit
    ));
    // The in-step consumer was handed the same, and built from the view.
    let now = design.view();
    assert_eq!(
        state_of(&now, id).map(|s| s.len()),
        Some(graph::LIST_LIMIT + 1)
    );
}

on_both_backends!(
    after_any_sequence_of_batches_each_derived_result_equals_the_one_built_fresh,
    a_view_taken_before_a_commit_reads_the_derived_results_as_they_were,
    a_record_deleted_from_under_an_id_takes_the_links_at_that_id_with_it,
    a_consumer_with_no_state_is_not_called,
    a_consumer_made_to_fail_does_not_fail_the_write_and_its_result_built_again_equals_the_fresh_one,
    a_consumer_that_panics_is_reported_as_failed_and_the_write_stands,
    lists_arrive_in_commit_order_with_none_left_out_and_the_bell_rings_after_each_commit,
    a_list_is_kept_until_every_follower_confirms_it_and_a_view_held_across_its_deletion_still_reads_it,
    after_a_stop_without_warning_a_follower_replays_the_lists_after_its_last_confirmed_number,
    no_more_than_the_lists_kept_are_held_unconfirmed,
    a_list_over_the_limit_is_handed_on_as_everything_may_have_changed,
);
