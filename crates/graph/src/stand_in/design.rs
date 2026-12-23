//! A stand-in for an open design that commits, for tests: what `views` and `search` ask of one (interface 5), with no
//! store, no schema and no batch. Each commit is handed the whole design as it is to stand, and the list of changes is
//! worked out from what differs.
//!
//! What it does as a [`Design`](crate::Design) does:
//!
//! - a consumer is registered until the first view or commit is asked for, and refused after it;
//! - at each commit an in-step consumer that attached a state to the view before is handed the list, both views and
//!   that state; what it answers is attached to the view after, and when it fails its state is dropped, the failure
//!   is reported in the receipt and the commit stands;
//! - then the new view is handed out, and each follower's bell is rung with the new commit number;
//! - a list over [`LIST_LIMIT`](crate::LIST_LIMIT) entries is handed on as "everything may have changed";
//! - a commit that changes nothing commits nothing: no number, no list, no call, no bell. One that changes only the
//!   times of a record ([`StandInReader::with_stamps`]), as a wording changed and changed back does, or an answer
//!   marked, is a commit whose list has no entry;
//! - a view held across a commit answers as it did, its derived state with it.
//!
//! What a test tells it, at any time, for every view of the design, also one already handed out:
//!
//! - **a kind of read fails** ([`StandInDesign::fail`]), or **asking for the lists of changes fails**
//!   ([`StandInDesign::fail_lists`]), until [`StandInDesign::mend`];
//! - **a list is no longer kept** ([`StandInDesign::forget_lists_through`]);
//! - **a commit says "everything may have changed"** with a list of any length ([`StandInDesign::commit_with_no_list`]).
//!
//! What it does not do:
//!
//! - **It refuses no write**: no schema, no rule, no link refused for a missing end. A test that wants a write refused
//!   leaves it out.
//! - **The entries of a list come in one order**, not the order of the writes: links deleted, records deleted, records
//!   created, records changed, links created, links changed, each by type and id. A record deleted still comes after
//!   its links.
//! - **It keeps every list** until it is told to forget one, whether a follower is registered or not, and a follower's
//!   confirmation only records the number ([`StandInDesign::confirmed`]).
//! - **It does not catch a consumer that panics**: the test fails there.
//! - **It is one writer's.** Two threads that commit at once take turns; there is no wait to run out.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};

use super::{Contents, Failing, StandInReader};
use crate::changes::{
    Bell, Change, ChangeList, Changes, CommitView, ConsumerFailure, ConsumerId, DerivedState,
    FollowerId, InStepConsumer, ListsAfter, TellsFollowers, TellsInStep,
};
use crate::open::lock;
use crate::view::{ReadCounter, ReadKind};
use crate::{CommitNumber, GraphError, Properties, Receipt};

/// The lists of changes of one design, by the commit that made each, and the failure asking for them meets.
#[derive(Debug, Clone, Default)]
pub(super) struct Lists {
    kept: BTreeMap<u64, Changes>,
    failing: Option<String>,
}

impl Lists {
    /// The lists after commit `after` through commit `last`.
    pub(super) fn between(
        &self,
        after: CommitNumber,
        last: CommitNumber,
    ) -> Result<ListsAfter, GraphError> {
        if after >= last {
            return Ok(ListsAfter::Lists(Vec::new()));
        }
        if let Some(message) = &self.failing {
            return Err(GraphError::Storage(message.clone()));
        }
        let lists: Option<Vec<Changes>> = (after.get() + 1..=last.get())
            .map(|n| self.kept.get(&n).cloned())
            .collect();
        Ok(lists.map_or(ListsAfter::EverythingMayHaveChanged, ListsAfter::Lists))
    }
}

/// The consumers registered, and whether more may be.
#[derive(Default)]
struct Consumers {
    in_step: Vec<Arc<dyn InStepConsumer>>,
    followers: Vec<(String, Arc<Bell>)>,
    sealed: bool,
}

struct Shared {
    id: String,
    /// Held through a commit, so that two take turns.
    writer: Mutex<()>,
    consumers: Mutex<Consumers>,
    current: Mutex<Arc<StandInReader>>,
    /// The number each follower last confirmed, by its name.
    confirmed: Mutex<BTreeMap<String, CommitNumber>>,
}

/// An open design held in memory that commits, and tells the consumers registered with it. The module's own
/// documentation says what it does as a design does and what it does not do. Cloned, it is the same design.
#[derive(Clone)]
pub struct StandInDesign {
    shared: Arc<Shared>,
}

impl fmt::Debug for StandInDesign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StandInDesign")
            .field("id", &self.shared.id)
            .field("commit_number", &self.current().commit)
            .finish()
    }
}

impl StandInDesign {
    /// A design of this id that holds what `holding` holds, at commit 1, with no list of changes, as a design just made
    /// or one opened again whose lists are gone. A read `holding` was told to fail fails here too.
    pub fn new(id: &str, holding: StandInReader) -> Self {
        StandInDesign::at(
            id,
            StandInReader {
                commit: CommitNumber::new(1),
                ..holding
            },
            BTreeMap::new(),
        )
    }

    fn at(id: &str, holding: StandInReader, confirmed: BTreeMap<String, CommitNumber>) -> Self {
        StandInDesign {
            shared: Arc::new(Shared {
                id: id.to_string(),
                writer: Mutex::default(),
                consumers: Mutex::default(),
                current: Mutex::new(Arc::new(holding)),
                confirmed: Mutex::new(confirmed),
            }),
        }
    }

    /// This design as the next run of the program opens it: what it holds, its commit number, its lists of changes and
    /// what its followers confirmed, with no consumer registered, no derived state, no ask counted and none made to
    /// fail.
    pub fn reopened(&self) -> Self {
        let last = self.current();
        let kept = lock(&last.lists).kept.clone();
        let holding = StandInReader {
            held: Arc::clone(&last.held),
            commit: last.commit,
            lists: Arc::new(Mutex::new(Lists {
                kept,
                failing: None,
            })),
            ..StandInReader::new()
        };
        StandInDesign::at(
            &self.shared.id,
            holding,
            lock(&self.shared.confirmed).clone(),
        )
    }

    fn current(&self) -> Arc<StandInReader> {
        Arc::clone(&lock(&self.shared.current))
    }

    /// The first view or commit asked for fixes the consumers: the view gets a place for each one's state.
    fn seal(&self) {
        let mut consumers = lock(&self.shared.consumers);
        if !consumers.sealed {
            consumers.sealed = true;
            let mut current = lock(&self.shared.current);
            let slots = places(&consumers);
            *current = Arc::new(StandInReader {
                slots,
                ..current.copy()
            });
        }
    }

    /// The view of the last commit.
    pub fn view(&self) -> Arc<StandInReader> {
        self.seal();
        self.current()
    }

    /// Commit: `write` is handed what the design holds and answers what it is to hold.
    pub fn commit(&self, write: impl FnOnce(StandInReader) -> StandInReader) -> Receipt {
        self.committed(write, Changes::handed_on)
    }

    /// Commit as [`StandInDesign::commit`] does, and hand on "everything may have changed" in place of the list, as a
    /// design does for a list over the limit. The receipt still holds the list.
    pub fn commit_with_no_list(
        &self,
        write: impl FnOnce(StandInReader) -> StandInReader,
    ) -> Receipt {
        self.committed(write, |list| Changes::EverythingMayHaveChanged {
            before: list.before,
            after: list.after,
        })
    }

    fn committed(
        &self,
        write: impl FnOnce(StandInReader) -> StandInReader,
        handed_on: impl FnOnce(&ChangeList) -> Changes,
    ) -> Receipt {
        let _one_at_a_time = lock(&self.shared.writer);
        let before = self.view();
        let held = write(before.copy()).held;
        let mut receipt = Receipt {
            commit: before.commit,
            committed: false,
            changes: ChangeList {
                before: before.commit,
                after: before.commit,
                entries: entries(&before.held, &held),
            },
            undeclared: Vec::new(),
            consumer_failures: Vec::new(),
        };
        if before.held == held {
            return receipt;
        }
        receipt.commit = CommitNumber::new(before.commit.get() + 1);
        receipt.committed = true;
        receipt.changes.after = receipt.commit;
        let changes = handed_on(&receipt.changes);
        lock(&before.lists)
            .kept
            .insert(receipt.commit.get(), changes.clone());

        // The consumers are let go of before any is called: a bell may ask the design for its view.
        let (in_step, bells, slots) = {
            let consumers = lock(&self.shared.consumers);
            let bells: Vec<_> = consumers.followers.iter().map(|(_, b)| b.clone()).collect();
            (consumers.in_step.clone(), bells, places(&consumers))
        };
        let after = StandInReader {
            held,
            commit: receipt.commit,
            slots,
            ..before.copy()
        };
        for (at, consumer) in in_step.iter().enumerate() {
            let Some(state) = before.slots.get(at).and_then(|slot| slot.get()) else {
                continue;
            };
            match consumer.move_forward(&changes, &*before, &after, state) {
                Ok(state) => {
                    after.attach_derived(ConsumerId(at), state);
                }
                Err(failure) => receipt.consumer_failures.push(ConsumerFailure {
                    consumer: consumer.name().to_string(),
                    failure,
                }),
            }
        }
        *lock(&self.shared.current) = Arc::new(after);
        for bell in bells {
            bell(receipt.commit);
        }
        receipt
    }

    /// From now on every ask of the kind `read` answers `GraphError::Storage(message)`, on every view of this design:
    /// with a `type_name`, only the asks that name that record type or link type ([`StandInReader::failing`]).
    pub fn fail(&self, read: ReadKind, type_name: Option<&str>, message: &str) {
        lock(&self.current().failing).push(Failing {
            read,
            type_name: type_name.map(str::to_string),
            message: message.to_string(),
        });
    }

    /// From now on asking any view for the lists after a commit before its own answers `GraphError::Storage(message)`.
    pub fn fail_lists(&self, message: &str) {
        lock(&self.current().lists).failing = Some(message.to_string());
    }

    /// No read and no ask for the lists of changes is made to fail any more.
    pub fn mend(&self) {
        let current = self.current();
        lock(&current.failing).clear();
        lock(&current.lists).failing = None;
    }

    /// The lists of changes through commit `through` are no longer kept: asked for one of them, a view answers
    /// "everything may have changed".
    pub fn forget_lists_through(&self, through: CommitNumber) {
        lock(&self.current().lists)
            .kept
            .retain(|commit, _| *commit > through.get());
    }

    /// The commit number the follower called `name` last confirmed, in this life of the design or one before.
    pub fn confirmed(&self, name: &str) -> Option<CommitNumber> {
        lock(&self.shared.confirmed).get(name).copied()
    }

    /// The count of the asks made of every view of this design, but the copies a counter was put around.
    pub fn counter(&self) -> ReadCounter {
        self.current().counter.clone()
    }

    fn registering<T>(
        &self,
        what: impl FnOnce() -> String,
        add: impl FnOnce(&mut Consumers) -> T,
    ) -> Result<T, GraphError> {
        let mut consumers = lock(&self.shared.consumers);
        if consumers.sealed {
            return Err(GraphError::RegisteredTooLate { what: what() });
        }
        Ok(add(&mut consumers))
    }
}

/// An empty place for each in-step consumer's state.
fn places(consumers: &Consumers) -> Arc<Vec<OnceLock<DerivedState>>> {
    let places = consumers.in_step.iter().map(|_| OnceLock::new());
    Arc::new(places.collect())
}

impl TellsInStep for StandInDesign {
    fn register_in_step(
        &self,
        consumer: Arc<dyn InStepConsumer>,
    ) -> Result<ConsumerId, GraphError> {
        let name = consumer.name().to_string();
        self.registering(
            || format!("the consumer `{name}`"),
            |consumers| {
                consumers.in_step.push(consumer);
                ConsumerId(consumers.in_step.len() - 1)
            },
        )
    }
}

impl TellsFollowers for StandInDesign {
    fn design_id(&self) -> String {
        self.shared.id.clone()
    }

    fn register_follower(&self, name: &str, bell: Bell) -> Result<FollowerId, GraphError> {
        self.registering(
            || format!("the follower `{name}`"),
            |consumers| {
                consumers.followers.push((name.to_string(), Arc::new(bell)));
                FollowerId(consumers.followers.len() - 1)
            },
        )
    }

    fn newest(&self) -> Arc<dyn CommitView> {
        self.view()
    }

    fn confirm(&self, follower: FollowerId, through: CommitNumber) {
        let name = lock(&self.shared.consumers)
            .followers
            .get(follower.0)
            .map(|(name, _)| name.clone());
        if let Some(name) = name {
            let mut confirmed = lock(&self.shared.confirmed);
            let held = confirmed.entry(name).or_default();
            *held = (*held).max(through);
        }
    }
}

/// What differs between two contents, as the entries of a list of changes.
fn entries(before: &Contents, after: &Contents) -> Vec<Change> {
    let link = |make: fn(String, String, String) -> Change, key: &(String, String, String)| {
        make(key.0.clone(), key.1.clone(), key.2.clone())
    };
    let gone = |key: &&(String, String, String)| !after.links.contains_key(*key);
    let new = |key: &&(String, String, String)| !before.links.contains_key(*key);
    let mut entries: Vec<Change> = before
        .links
        .keys()
        .filter(gone)
        .map(|key| {
            link(
                |link_type, from, to| Change::LinkDeleted {
                    link_type,
                    from,
                    to,
                },
                key,
            )
        })
        .collect();
    for (record_type, id) in before.records.keys() {
        if !after
            .records
            .contains_key(&(record_type.clone(), id.clone()))
        {
            entries.push(Change::RecordDeleted {
                record_type: record_type.clone(),
                id: id.clone(),
            });
        }
    }
    let mut changed = Vec::new();
    for (key, (now, _)) in &after.records {
        let (record_type, id) = key.clone();
        match before.records.get(key) {
            None => entries.push(Change::RecordCreated { record_type, id }),
            Some((was, _)) if was != now => changed.push(Change::RecordChanged {
                record_type,
                id,
                properties: names_that_differ(was, now),
            }),
            Some(_) => {}
        }
    }
    entries.extend(changed);
    entries.extend(after.links.keys().filter(new).map(|key| {
        link(
            |link_type, from, to| Change::LinkCreated {
                link_type,
                from,
                to,
            },
            key,
        )
    }));
    for (key, now) in &after.links {
        if before.links.get(key).is_some_and(|was| was != now) {
            entries.push(link(
                |link_type, from, to| Change::LinkChanged {
                    link_type,
                    from,
                    to,
                },
                key,
            ));
        }
    }
    entries
}

/// The names of the properties that differ, sorted.
fn names_that_differ(was: &Properties, now: &Properties) -> Vec<String> {
    let names: std::collections::BTreeSet<&String> = was.keys().chain(now.keys()).collect();
    names
        .into_iter()
        .filter(|name| was.get(*name) != now.get(*name))
        .cloned()
        .collect()
}
