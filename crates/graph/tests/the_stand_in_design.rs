//! The stand-in design `graph` ships (`graph::stand_in::StandInDesign`) and `graph`'s open design are held to one
//! behaviour here: the same writes are committed to both, and everything a consumer of the lists of changes is told or
//! can ask is compared (interface 5). `views` and `search` are tested on the stand-in, so what differs here would be
//! wrong there. What the stand-in says it does not do (`src/stand_in/design.rs`) is not compared: the order of a list's
//! entries is put aside, and a write the real design refuses is given to neither.
#![cfg(feature = "stand-in")]

mod common;

use std::sync::{Arc, Mutex};

use common::{Backend, all, batch, cap, on_both_backends, req};
use graph::stand_in::{StandInDesign, StandInReader};
use graph::{
    Batch, Change, Changes, CommitNumber, CommitView, ConsumerId, DerivedState, Expect,
    InStepConsumer, LIST_LIMIT, ListsAfter, Reader, Receipt, TellsFollowers, TellsInStep, props,
};

/// A list with its entries in one order, whatever order they were made in.
fn sorted(changes: &Changes) -> (String, Vec<String>) {
    match changes {
        Changes::List(list) => {
            let mut entries: Vec<String> = list.entries.iter().map(|e| format!("{e:?}")).collect();
            entries.sort();
            (format!("{} to {}", list.before, list.after), entries)
        }
        Changes::EverythingMayHaveChanged { before, after } => {
            (format!("{before} to {after}, everything"), Vec::new())
        }
    }
}

/// What a view holds, in words: every record with its properties and every link.
fn contents(view: &dyn Reader) -> Vec<String> {
    let mut held = Vec::new();
    for t in ["Capability", "Requirement"] {
        held.extend(
            all(view.records_of_type(t))
                .iter()
                .map(|r| format!("{r:?}")),
        );
    }
    for t in ["DEPENDS_ON", "SATISFIES"] {
        let mut links: Vec<String> = all(view.links_of_type(t))
            .iter()
            .map(|l| format!("{l:?}"))
            .collect();
        links.sort();
        held.extend(links);
    }
    held
}

/// An in-step consumer that writes down what it is told, and whose state is what the view after held. It fails when a
/// capability called `cap:fails` is made.
#[derive(Default)]
struct Told(Mutex<Vec<String>>);

impl InStepConsumer for Told {
    fn name(&self) -> &str {
        "told"
    }

    fn move_forward(
        &self,
        changes: &Changes,
        before: &dyn Reader,
        after: &dyn Reader,
        state: &DerivedState,
    ) -> Result<DerivedState, String> {
        let state = state
            .downcast_ref::<Vec<String>>()
            .ok_or("not its own state")?;
        assert_eq!(*state, contents(before), "the state is the view before's");
        self.0.lock().unwrap().push(format!(
            "{:?}, between commits {} and {}",
            sorted(changes),
            before.commit_number(),
            after.commit_number()
        ));
        let made = |id: &str| {
            before.record("Capability", id).unwrap().is_none()
                && after.record("Capability", id).unwrap().is_some()
        };
        if made("cap:fails") {
            return Err("told to fail".into());
        }
        Ok(Arc::new(contents(after)))
    }
}

/// What one of the two designs has told its consumers, and the asks both answer.
struct Side<'a> {
    in_step: &'a dyn TellsInStep,
    followed: &'a dyn TellsFollowers,
    told: Arc<Told>,
    state: ConsumerId,
    rung: Arc<Mutex<Vec<u64>>>,
    follower: graph::FollowerId,
}

impl<'a> Side<'a> {
    fn new<D: TellsInStep + TellsFollowers>(design: &'a D) -> Self {
        let told = Arc::new(Told::default());
        let rung = Arc::new(Mutex::new(Vec::new()));
        let bell = Arc::clone(&rung);
        Side {
            in_step: design,
            followed: design,
            state: design.register_in_step(told.clone()).unwrap(),
            told,
            follower: design
                .register_follower(
                    "search",
                    Box::new(move |n| bell.lock().unwrap().push(n.get())),
                )
                .unwrap(),
            rung,
        }
    }

    /// Everything there is to compare after a commit, in words.
    fn says(&self) -> Vec<String> {
        let view = self.followed.newest();
        let mut said = vec![
            format!("{} at {}", self.followed.design_id(), view.commit_number()),
            format!("told {:?}", self.told.0.lock().unwrap()),
            format!("rung {:?}", self.rung.lock().unwrap()),
            format!("holds {:?}", contents(&*view)),
            format!("state {:?}", self.held(&*view)),
        ];
        for after in 0..=view.commit_number().get() + 1 {
            said.push(match view.lists_after(CommitNumber::new(after)).unwrap() {
                ListsAfter::Lists(lists) => {
                    format!(
                        "after {after}: {:?}",
                        lists.iter().map(sorted).collect::<Vec<_>>()
                    )
                }
                ListsAfter::EverythingMayHaveChanged => format!("after {after}: everything"),
            });
        }
        said
    }

    fn held(&self, view: &dyn CommitView) -> Option<Vec<String>> {
        let state = view.derived(self.state)?;
        Some(
            state
                .downcast_ref::<Vec<String>>()
                .expect("its own")
                .clone(),
        )
    }

    /// Attach the state for the newest view, as a consumer does the first time it is asked. The first attached stays.
    fn attach(&self) {
        let view = self.followed.newest();
        let fresh: DerivedState = Arc::new(contents(&*view));
        let attached = view.attach_derived(self.state, Arc::clone(&fresh));
        let other: DerivedState = Arc::new(0u8);
        assert!(Arc::ptr_eq(
            &attached,
            &view.attach_derived(self.state, other)
        ));
        assert_eq!(self.held(&*view), Some(contents(&*view)));
    }
}

/// The real design's batch, and what the stand-in is to hold, written to together.
struct Both {
    real: Batch,
    held: StandInReader,
}

impl Both {
    fn put(mut self, record_type: &str, id: &str, properties: graph::Properties) -> Self {
        self.real
            .put_record(record_type, id, properties, Expect::Either)
            .unwrap();
        // The schema fills some properties in, and the clock the times: both are to hold what the batch then holds. A
        // record changed and changed back in one batch holds what it held, and other times.
        let now = self
            .real
            .record(record_type, id)
            .unwrap()
            .unwrap()
            .properties;
        let times = self.real.stamps(record_type, id).unwrap().unwrap();
        self.held = self
            .held
            .with_record(record_type, id, now)
            .with_stamps(record_type, id, times);
        self
    }

    fn link(
        mut self,
        link_type: &str,
        [from_type, from]: [&str; 2],
        [to_type, to]: [&str; 2],
    ) -> Self {
        let put = self
            .real
            .put_link(link_type, from_type, from, to_type, to, props! {});
        if put.is_ok() {
            let now = self
                .real
                .link(link_type, from, to)
                .unwrap()
                .unwrap()
                .properties;
            self.held = self.held.with_link(link_type, from, to, now);
        }
        self
    }

    fn unlink(mut self, link_type: &str, from: &str, to: &str) -> Self {
        self.real.delete_link(link_type, from, to).unwrap();
        self.held = self.held.without_link(link_type, from, to);
        self
    }

    fn delete(mut self, record_type: &str, id: &str) -> Self {
        self.real.delete_record(record_type, id).unwrap();
        self.held = self.held.without_record(record_type, id);
        self
    }
}

/// Commit the same writes to both, and compare what the two receipts say.
fn commit(
    real: &graph::Design,
    stand_in: &StandInDesign,
    write: impl FnOnce(Both) -> Both,
) -> Receipt {
    let mut of_real = None;
    let of_stand_in = stand_in.commit(|held| {
        let both = write(Both {
            real: batch(real),
            held,
        });
        of_real = Some(both.real.commit().unwrap());
        both.held
    });
    let of_real = of_real.unwrap();
    let said = |r: &Receipt| {
        (
            r.commit,
            r.committed,
            sorted(&Changes::List(r.changes.clone())),
            r.consumer_failures.clone(),
        )
    };
    assert_eq!(said(&of_stand_in), said(&of_real));
    of_stand_in
}

fn after_the_same_commits_both_designs_have_told_their_consumers_the_same(backend: Backend) {
    let real = backend.design();
    let stand_in = StandInDesign::new("0123456789abcdef", StandInReader::new());
    let (r, s) = (Side::new(&*real), Side::new(&stand_in));
    // No commit made both began, so nothing is compared before the first; the lists begin after it.
    let first = |both: Both| {
        both.put("Requirement", "req:0", req("req:0"))
            .put("Capability", "cap:0", cap("cap:0"))
            .link(
                "SATISFIES",
                ["Capability", "cap:0"],
                ["Requirement", "req:0"],
            )
    };
    commit(&real, &stand_in, first);
    r.attach();
    s.attach();

    let mut n = 7u64;
    let mut below = |most: u64| {
        n = n
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (n >> 33) % most
    };
    let (mut nothing, mut empty, mut deleted_with_links) = (0, 0, 0);
    for round in 0..160 {
        let receipt = commit(&real, &stand_in, |mut both| {
            for _ in 0..below(4) {
                let (x, y) = (format!("req:{}", below(5)), format!("req:{}", below(5)));
                let c = format!("cap:{}", below(3));
                both = match below(9) {
                    0 | 1 => both.put("Requirement", &x, req(&x)),
                    2 => both.put(
                        "Requirement",
                        &x,
                        req(["Renamed", "Again"][below(2) as usize]),
                    ),
                    3 => both.put("Capability", &c, cap(&c)),
                    4 => both.delete("Requirement", &x),
                    5 => both.link("SATISFIES", ["Capability", &c], ["Requirement", &x]),
                    6 => both.link("DEPENDS_ON", ["Requirement", &x], ["Requirement", &y]),
                    7 => both.unlink("SATISFIES", &c, &x),
                    _ => both.delete("Capability", &c),
                };
            }
            both
        });
        nothing += usize::from(!receipt.committed);
        empty += usize::from(receipt.committed && receipt.changes.is_empty());
        deleted_with_links += usize::from(
            receipt
                .changes
                .entries
                .iter()
                .any(|e| matches!(e, Change::RecordDeleted { .. }))
                && receipt
                    .changes
                    .entries
                    .iter()
                    .any(|e| matches!(e, Change::LinkDeleted { .. })),
        );
        assert_eq!(s.says(), r.says(), "after round {round}");
    }
    println!(
        "  commits that changed nothing: {nothing}; with no entry: {empty}; that deleted a record with its links: \
         {deleted_with_links}"
    );
    assert!(
        nothing > 5 && deleted_with_links > 5,
        "{nothing}, {deleted_with_links}"
    );
    assert!(empty > 0, "a wording changed and changed back");

    // A consumer that fails: both report it, drop its state, and do not call it again until it attaches one.
    let calls = s.told.0.lock().unwrap().len();
    commit(&real, &stand_in, |b| {
        b.put("Capability", "cap:fails", cap("Fails"))
    });
    assert_eq!(s.says(), r.says());
    assert_eq!(s.held(&*s.followed.newest()), None);
    commit(&real, &stand_in, |b| b.delete("Capability", "cap:fails"));
    assert_eq!(s.says(), r.says());
    assert_eq!(s.told.0.lock().unwrap().len(), calls + 1);

    // Confirmed, the real design lets go of the lists with its next commit; the stand-in when it is told to.
    let through = s.followed.newest().commit_number();
    for side in [&r, &s] {
        side.followed.confirm(side.follower, through);
        side.followed.confirm(side.follower, CommitNumber::new(3));
    }
    assert_eq!(stand_in.confirmed("search"), Some(through), "never back");
    commit(&real, &stand_in, |b| {
        b.put("Requirement", "req:0", req("After"))
    });
    stand_in.forget_lists_through(through);
    assert_eq!(s.says(), r.says());

    // Too late for both, in the same words.
    let late = |side: &Side| {
        let consumer = Arc::new(Told::default());
        let in_step = side.in_step.register_in_step(consumer).unwrap_err();
        let follower = side.followed.register_follower("late", Box::new(|_| {}));
        (in_step, follower.unwrap_err())
    };
    assert_eq!(late(&s), late(&r));
}

/// A list over the limit is handed on, and kept, as "everything may have changed": to both consumers, by both designs.
/// The stand-in does the same for a short list when a test asks for it.
fn a_list_over_the_limit_is_handed_on_by_both_as_everything(backend: Backend) {
    let real = backend.design();
    let stand_in = StandInDesign::new("0123456789abcdef", StandInReader::new());
    let (r, s) = (Side::new(&*real), Side::new(&stand_in));
    commit(&real, &stand_in, |b| {
        b.put("Requirement", "req:0", req("0"))
    });
    r.attach();
    s.attach();
    commit(&real, &stand_in, |mut both| {
        for i in 0..=LIST_LIMIT {
            both = both.put("Capability", &format!("cap:{i:05}"), cap("C"));
        }
        both
    });
    let told = |side: &Side| side.told.0.lock().unwrap().clone();
    assert_eq!(told(&s), told(&r));
    assert!(told(&s)[0].contains("2 to 3, everything"), "{:?}", told(&s));
    let lists = |side: &Side| {
        side.followed
            .newest()
            .lists_after(CommitNumber::new(2))
            .unwrap()
    };
    assert_eq!(lists(&s), lists(&r));

    let receipt = stand_in.commit_with_no_list(|d| d.with_record("Requirement", "req:1", req("1")));
    assert_eq!(receipt.changes.entries.len(), 1, "the writer is told");
    assert!(told(&s)[1].contains("3 to 4, everything"), "{:?}", told(&s));
}

on_both_backends!(
    after_the_same_commits_both_designs_have_told_their_consumers_the_same,
    a_list_over_the_limit_is_handed_on_by_both_as_everything,
);

/// What a test tells the stand-in, which no real design is told: a read or the ask for the lists fails, on every view
/// of the design, until it is mended; and opened again, it holds what it held and none of its consumers.
#[test]
fn the_stand_in_fails_and_is_mended_and_opened_again_as_it_is_told() {
    let design = StandInDesign::new(
        "0123456789abcdef",
        StandInReader::new().with_record("Requirement", "req:0", req("0")),
    );
    let side = Side::new(&design);
    let held = design.view();
    side.attach();
    design.commit(|d| d.with_record("Requirement", "req:1", req("1")));
    let words = "the disk is gone";
    design.fail(graph::ReadKind::CountRecords, Some("Requirement"), words);
    design.fail_lists(words);
    let failed = || graph::GraphError::Storage(words.to_string());
    for view in [&held, &design.view()] {
        assert_eq!(view.count_records(Some("Requirement")), Err(failed()));
        assert_eq!(view.count_records(Some("Capability")), Ok(0));
    }
    assert_eq!(
        design.view().lists_after(CommitNumber::new(1)),
        Err(failed())
    );
    // Nothing is asked for when nothing came after.
    assert!(design.view().lists_after(CommitNumber::new(2)).is_ok());
    design.mend();
    assert_eq!(held.count_records(None), Ok(1));
    assert_eq!(design.view().count_records(None), Ok(2));

    side.followed.confirm(side.follower, CommitNumber::new(2));
    let again = design.reopened();
    assert_eq!(again.confirmed("search"), Some(CommitNumber::new(2)));
    assert_eq!(again.counter().total(), 0);
    let next = Side::new(&again);
    assert_eq!(
        next.held(&*next.followed.newest()),
        None,
        "no state from before"
    );
    assert_eq!(contents(&*again.view()), contents(&*design.view()));
    let lists = |d: &StandInDesign| d.view().lists_after(CommitNumber::new(1)).unwrap();
    assert_eq!(lists(&again), lists(&design));
    again.commit(|d| d.without_record("Requirement", "req:0"));
    assert_eq!(
        design.view().commit_number(),
        CommitNumber::new(2),
        "two lives"
    );
}
