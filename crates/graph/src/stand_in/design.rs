//! A stand-in for an open design that commits, for tests: what `views` and `search` ask of one (interface 5) and what a
//! kind writes to and registers its rules with (interfaces 3 and 4), with no store.
//!
//! There are two ways to write to it, into the one design they share. [`StandInDesign::batch`] opens its one write batch
//! ([`StandInBatch`]), which refuses what a batch refuses; it needs a schema
//! ([`StandInReader::with_schema`]). [`StandInDesign::commit`] is handed the whole design as it is to stand and refuses
//! nothing: for a test of a consumer, which is told of changes and asks nothing about who made them. Either way the list
//! of changes is worked out from what differs, and the same commit tells the same consumers.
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
//! - a view held across a commit answers as it did, its derived state with it;
//! - a rule is registered until the first view or batch is asked for, and refused after it; the read rules add their
//!   fields to a record read in full;
//! - one batch at a time: a second ask waits as long as it was told to and then answers "busy".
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
//! - **[`StandInDesign::commit`] refuses no write**: no schema, no rule, no link refused for a missing end. A test that
//!   wants a write refused opens a batch.
//! - **The entries of the list such a commit makes come in one order**, since it is told of no order: links deleted,
//!   records deleted, records created, records changed, links created, links changed, each by type and id. A record
//!   deleted still comes after its links. The list of a batch is in the order first written.
//! - **It keeps every list** until it is told to forget one, whether a follower is registered or not, and a follower's
//!   confirmation only records the number ([`StandInDesign::confirmed`]).
//! - **It does not catch a consumer that panics**: the test fails there.
//! - **It holds a schema only when it was given one**, and then only its own: no version, no design's name, no run marked.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError, RwLock};
use std::time::Duration;

use super::{Contents, Failing, StandInBatch, StandInReader};
use crate::changes::{
    Bell, Change, ChangeList, Changes, CommitView, ConsumerFailure, ConsumerId, DerivedState,
    FollowerId, InStepConsumer, ListsAfter, TellsFollowers, TellsInStep,
};
use crate::open::lock;
use crate::rules::{Rule, RuleSet};
use crate::stamps::{Clock, system_clock};
use crate::view::{ReadCounter, ReadKind};
use crate::{CommitNumber, GraphError, Properties, Receipt, RunsRules, WriterFacts};

/// A record by its type and id, or a link by its type and both ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Key {
    Record((String, String)),
    Link((String, String, String)),
}

/// What an entry of a list of changes is about.
pub(super) fn key_of(entry: &Change) -> Key {
    match entry {
        Change::RecordCreated { record_type, id }
        | Change::RecordDeleted { record_type, id }
        | Change::RecordChanged {
            record_type, id, ..
        } => Key::Record((record_type.clone(), id.clone())),
        Change::LinkCreated {
            link_type,
            from,
            to,
        }
        | Change::LinkDeleted {
            link_type,
            from,
            to,
        }
        | Change::LinkChanged {
            link_type,
            from,
            to,
        } => Key::Link((link_type.clone(), from.clone(), to.clone())),
    }
}

/// Whether a batch or a commit is under way, and the signal that it ended.
type Writing = Arc<(Mutex<bool>, Condvar)>;

/// The one writer's turn, held by an open batch or a commit and given up when it is let go.
pub(super) struct OneWriter(Writing);

impl OneWriter {
    /// The turn, or "busy" when another held it for all of `wait`.
    fn take(writing: &Writing, wait: Duration) -> Result<Self, GraphError> {
        let open = lock(&writing.0);
        let (mut open, _) = writing
            .1
            .wait_timeout_while(open, wait, |open| *open)
            .unwrap_or_else(PoisonError::into_inner);
        if *open {
            return Err(GraphError::Busy { waited: wait });
        }
        *open = true;
        Ok(OneWriter(Arc::clone(writing)))
    }
}

impl Drop for OneWriter {
    fn drop(&mut self) {
        *lock(&self.0.0) = false;
        self.0.1.notify_one();
    }
}

/// How long [`StandInDesign::commit`] waits for its turn: long enough for any test, and not for ever.
const A_COMMITS_TURN: Duration = Duration::from_secs(60);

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

/// The consumers and rules registered, and whether more may be.
#[derive(Default)]
struct Consumers {
    rules: Vec<Rule>,
    in_step: Vec<Arc<dyn InStepConsumer>>,
    followers: Vec<(String, Arc<Bell>)>,
    sealed: bool,
}

struct Shared {
    /// Changed only by an import into a design that held none.
    id: Mutex<String>,
    writing: Writing,
    clock: RwLock<Clock>,
    /// The newest words or answer time the design holds or held.
    newest_time: Mutex<Option<String>>,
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
            .field("id", &*lock(&self.shared.id))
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
        // The rules are this design's own: none is registered yet.
        let holding = StandInReader {
            rules: Arc::default(),
            ..holding
        };
        StandInDesign {
            shared: Arc::new(Shared {
                id: Mutex::new(id.to_string()),
                writing: Writing::default(),
                clock: RwLock::new(system_clock()),
                newest_time: Mutex::new(newest_of(&holding.held)),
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
            layout: last.layout,
            commit: last.commit,
            lists: Arc::new(Mutex::new(Lists {
                kept,
                failing: None,
            })),
            ..StandInReader::new()
        };
        let reopened = StandInDesign::at(
            &lock(&self.shared.id).clone(),
            holding,
            lock(&self.shared.confirmed).clone(),
        );
        reopened.raise_newest_time(self.newest_time());
        reopened
    }

    fn current(&self) -> Arc<StandInReader> {
        Arc::clone(&lock(&self.shared.current))
    }

    /// The first view, batch or commit asked for fixes the rules and the consumers: the view gets a place for each
    /// consumer's state.
    fn seal(&self) {
        let mut consumers = lock(&self.shared.consumers);
        if !consumers.sealed {
            consumers.sealed = true;
            let mut current = lock(&self.shared.current);
            let _ = current
                .rules
                .set(RuleSet::new(std::mem::take(&mut consumers.rules)));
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
        let turn = OneWriter::take(&self.shared.writing, A_COMMITS_TURN).expect("a turn to write");
        let held = write(self.view().copy()).held;
        let receipt = self.commit_held(held, None, |entries| entries, handed_on);
        drop(turn);
        self.ring(&receipt);
        receipt
    }

    /// Commit `held` as what the design holds now: the caller has the turn to write. `in_order` puts the entries of the
    /// list in the order the writes were made. A design given another id commits, whether or not it holds anything else.
    pub(super) fn commit_held(
        &self,
        held: Arc<Contents>,
        id: Option<String>,
        in_order: impl FnOnce(Vec<Change>) -> Vec<Change>,
        handed_on: impl FnOnce(&ChangeList) -> Changes,
    ) -> Receipt {
        let before = self.view();
        let mut receipt = Receipt {
            commit: before.commit,
            committed: false,
            changes: ChangeList {
                before: before.commit,
                after: before.commit,
                entries: in_order(entries(&before.held, &held)),
            },
            undeclared: Vec::new(),
            consumer_failures: Vec::new(),
        };
        let id = id.filter(|id| *id != *lock(&self.shared.id));
        if before.held == held && id.is_none() {
            return receipt;
        }
        if let Some(id) = id {
            *lock(&self.shared.id) = id;
        }
        receipt.commit = CommitNumber::new(before.commit.get() + 1);
        receipt.committed = true;
        receipt.changes.after = receipt.commit;
        let changes = handed_on(&receipt.changes);
        lock(&before.lists)
            .kept
            .insert(receipt.commit.get(), changes.clone());
        self.raise_newest_time(newest_of(&held));

        let (in_step, slots) = {
            let consumers = lock(&self.shared.consumers);
            (consumers.in_step.clone(), places(&consumers))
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
        receipt
    }

    /// Ring each follower's bell for a commit, once the turn to write was given up. The consumers are let go of before
    /// any is called: a bell may ask the design for its view.
    pub(super) fn ring(&self, receipt: &Receipt) {
        let bells: Vec<Arc<Bell>> = {
            let consumers = lock(&self.shared.consumers);
            consumers.followers.iter().map(|(_, b)| b.clone()).collect()
        };
        for bell in bells.iter().filter(|_| receipt.committed) {
            bell(receipt.commit);
        }
    }

    /// The one write batch of this design, for a write by `facts`, as [`Design::batch`](crate::Design::batch) opens one:
    /// another batch, or a commit under way, is waited for up to `wait`. Without a schema
    /// ([`StandInReader::with_schema`]) there is nothing to check a write by, and none is opened.
    pub fn batch(&self, wait: Duration, facts: WriterFacts) -> Result<StandInBatch, GraphError> {
        self.seal();
        let Some(layout) = self.current().layout else {
            return Err(GraphError::Storage(
                "this stand-in design was given no schema to check a write by".to_string(),
            ));
        };
        let turn = OneWriter::take(&self.shared.writing, wait)?;
        Ok(StandInBatch::new(self.clone(), layout, facts, turn))
    }

    /// The one write batch of this design, for an import, as [`Design::import_batch`](crate::Design::import_batch)
    /// opens one: `exchange`'s tests read a document into it. A faulted record or link is kept only when `keep_faulted`
    /// is true.
    pub fn import_batch(
        &self,
        wait: Duration,
        facts: WriterFacts,
        keep_faulted: bool,
    ) -> Result<StandInBatch, GraphError> {
        Ok(self.batch(wait, facts)?.for_an_import(keep_faulted))
    }

    /// Set the clock a batch reads its times from.
    pub fn set_clock(&self, clock: Clock) {
        *self
            .shared
            .clock
            .write()
            .unwrap_or_else(PoisonError::into_inner) = clock;
    }

    pub(super) fn now(&self) -> String {
        self.shared
            .clock
            .read()
            .unwrap_or_else(PoisonError::into_inner)()
    }

    /// The newest words or answer time the design holds or held.
    pub(super) fn newest_time(&self) -> Option<String> {
        lock(&self.shared.newest_time).clone()
    }

    /// Hold `time` as the newest when it is later.
    pub(super) fn raise_newest_time(&self, time: Option<String>) {
        let mut newest = lock(&self.shared.newest_time);
        if time > *newest {
            *newest = time;
        }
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

/// The newest words or answer time among the records held.
fn newest_of(held: &Contents) -> Option<String> {
    let times = held.records.values();
    let times = times.flat_map(|(_, stamps)| [&stamps.words, &stamps.answered]);
    times.flatten().max().cloned()
}

/// An empty place for each in-step consumer's state.
fn places(consumers: &Consumers) -> Arc<Vec<OnceLock<DerivedState>>> {
    let places = consumers.in_step.iter().map(|_| OnceLock::new());
    Arc::new(places.collect())
}

impl RunsRules for StandInDesign {
    fn register_rule(&self, rule: Rule) -> Result<(), GraphError> {
        if let Some(layout) = self.current().layout {
            rule.check_scope(layout.schema())?;
        }
        let name = rule.name().to_string();
        self.registering(
            || format!("the rule `{name}`"),
            |consumers| consumers.rules.push(rule),
        )
    }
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
        lock(&self.shared.id).clone()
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
pub(super) fn entries(before: &Contents, after: &Contents) -> Vec<Change> {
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
