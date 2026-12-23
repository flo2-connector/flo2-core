//! The list of changes: what one commit changed, kept in the store until every follow-behind consumer has taken it
//! in, and handed to each consumer (interface 5).
//!
//! An entry says which record or link changed, never what it holds: a consumer that needs the content reads it
//! from the view before the commit or the view after it.

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{CommitNumber, Design, GraphError, Reader, View};

/// A list over this many entries is kept, and handed on, as "everything may have changed" (choice G7).
pub const LIST_LIMIT: usize = 10_000;

/// At most this many lists not yet confirmed by every follow-behind consumer are kept; past it the oldest is
/// dropped, and a consumer that asks for it is told "everything may have changed" (choice G7).
pub const LISTS_KEPT: u64 = 1_000;

/// One entry of a list of changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    /// A record that did not exist before the commit and does after it.
    RecordCreated { record_type: String, id: String },
    /// A record whose properties changed: the names of those that changed, sorted.
    RecordChanged {
        record_type: String,
        id: String,
        properties: Vec<String>,
    },
    /// A record that existed before the commit and does not after it.
    RecordDeleted { record_type: String, id: String },
    /// A link that did not exist before the commit and does after it.
    LinkCreated {
        link_type: String,
        from: String,
        to: String,
    },
    /// A link whose properties changed.
    LinkChanged {
        link_type: String,
        from: String,
        to: String,
    },
    /// A link that existed before the commit and does not after it.
    LinkDeleted {
        link_type: String,
        from: String,
        to: String,
    },
}

impl Change {
    /// Whether this is a link deleted that has `id` at either end.
    fn is_link_deleted_at(&self, id: &str) -> bool {
        matches!(self, Change::LinkDeleted { from, to, .. } if from == id || to == id)
    }
}

/// One commit's list of changes: the commit number before and after, and the entries in the order the batch made
/// them. Several writes to one record in one batch come out as one entry; a record created and deleted in the same
/// batch does not appear; a record deleted is preceded by each of its links, deleted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeList {
    /// The commit number before the commit.
    pub before: CommitNumber,
    /// The commit number the commit made.
    pub after: CommitNumber,
    /// The entries.
    pub entries: Vec<Change>,
}

impl ChangeList {
    /// Whether the list has no entry.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// What a consumer is handed for one commit: the list, or "everything may have changed" in its place (a list over
/// [`LIST_LIMIT`], or one no longer kept).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Changes {
    /// The commit's list.
    List(ChangeList),
    /// Build again from a view (interface 5, rule 7).
    EverythingMayHaveChanged {
        before: CommitNumber,
        after: CommitNumber,
    },
}

impl Changes {
    /// The list as a consumer is handed it: itself, or "everything may have changed" when it is over the limit.
    pub(crate) fn handed_on(list: &ChangeList) -> Changes {
        if list.entries.len() > LIST_LIMIT {
            Changes::EverythingMayHaveChanged {
                before: list.before,
                after: list.after,
            }
        } else {
            Changes::List(list.clone())
        }
    }

    /// The commit number the commit made.
    pub fn after(&self) -> CommitNumber {
        match self {
            Changes::List(list) => list.after,
            Changes::EverythingMayHaveChanged { after, .. } => *after,
        }
    }

    pub(crate) fn encode(&self) -> Result<Vec<u8>, GraphError> {
        rmp_serde::to_vec_named(self)
            .map_err(|e| GraphError::Storage(format!("a list of changes does not write: {e}")))
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Changes, GraphError> {
        rmp_serde::from_slice(bytes).map_err(|e| {
            GraphError::Storage(format!("a stored list of changes does not read: {e}"))
        })
    }
}

/// What a follow-behind consumer is answered when it asks for the lists after a commit number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListsAfter {
    /// Every list after that number, in commit order, with none left out.
    Lists(Vec<Changes>),
    /// One of them is no longer kept: build again from a view (interface 5, rule 7).
    EverythingMayHaveChanged,
}

/// The state an in-step consumer keeps with a view, which `graph` attaches without knowing what is in it.
pub type DerivedState = Arc<dyn Any + Send + Sync>;

/// A consumer told of every commit before the new view is handed to anyone (`views`; interface 5, section 3).
pub trait InStepConsumer: Send + Sync {
    /// The consumer's name, for a failure's report.
    fn name(&self) -> &str;

    /// Move a state forward by one commit: handed the list (or "everything may have changed"), the view before the
    /// commit, the view after it, and the state as of the commit before. Answers the state as of this commit, or
    /// why it failed; a failure drops the state and never fails the commit (interface 5, rule 2). It reads the two
    /// views and writes nothing (rule 4), so it is given them as the read asks and no more (2026-12-23): a consumer
    /// is then tested with a stand-in on both sides of a commit.
    fn move_forward(
        &self,
        changes: &Changes,
        before: &dyn Reader,
        after: &dyn Reader,
        state: &DerivedState,
    ) -> Result<DerivedState, String>;
}

/// The open design as an in-step consumer asks it, once, while the design is put together (`views`). [`Design`]
/// answers it, and so does the stand-in design of the tests.
pub trait TellsInStep {
    /// Register `consumer`: it is told of every commit before the new view is handed out ([`InStepConsumer`]).
    /// Answers the id its state is attached under. Refused after the seal.
    fn register_in_step(&self, consumer: Arc<dyn InStepConsumer>)
    -> Result<ConsumerId, GraphError>;
}

/// The open design as a follow-behind consumer asks it (`search`): to be told after each commit, and then, on its own
/// time, for the lists it has not taken in. [`Design`] answers it, and so does the stand-in design of the tests.
pub trait TellsFollowers: Send + Sync {
    /// The design's id.
    fn design_id(&self) -> String;

    /// Register the consumer called `name`, with the bell rung after each commit. The lists of changes are kept until
    /// it confirms them. Refused after the seal.
    fn register_follower(&self, name: &str, bell: Bell) -> Result<FollowerId, GraphError>;

    /// The view of the last commit. Never waits on a writer.
    fn newest(&self) -> Arc<dyn CommitView>;

    /// The consumer has taken in every list through `through`.
    fn confirm(&self, follower: FollowerId, through: CommitNumber);
}

/// The design as of one commit, as its consumers ask it: every read ask, and the two a view answers and a batch does
/// not. A module that takes one cannot be handed a batch, whose own writes no derived result and no list of changes
/// holds. [`View`] answers it, and so does the stand-in reader of the tests.
pub trait CommitView: Reader {
    /// Attach an in-step consumer's state to this view, when none is attached yet; answers the state now attached
    /// ([`View::attach_derived`]).
    fn attach_derived(&self, consumer: ConsumerId, state: DerivedState) -> DerivedState;

    /// The lists of changes after commit number `after`, through this view's commit, or "everything may have changed"
    /// ([`View::lists_after`]).
    fn lists_after(&self, after: CommitNumber) -> Result<ListsAfter, GraphError>;
}

// Each is answered by the function of the same name, or the one beside it: nothing is done here.
impl TellsInStep for Design {
    fn register_in_step(
        &self,
        consumer: Arc<dyn InStepConsumer>,
    ) -> Result<ConsumerId, GraphError> {
        Design::register_in_step(self, consumer)
    }
}

impl TellsFollowers for Design {
    fn design_id(&self) -> String {
        self.identity().id
    }

    fn register_follower(&self, name: &str, bell: Bell) -> Result<FollowerId, GraphError> {
        Design::register_follower(self, name, bell)
    }

    fn newest(&self) -> Arc<dyn CommitView> {
        Arc::new(self.view())
    }

    fn confirm(&self, follower: FollowerId, through: CommitNumber) {
        Design::confirm(self, follower, through);
    }
}

impl CommitView for View {
    fn attach_derived(&self, consumer: ConsumerId, state: DerivedState) -> DerivedState {
        View::attach_derived(self, consumer, state)
    }

    fn lists_after(&self, after: CommitNumber) -> Result<ListsAfter, GraphError> {
        View::lists_after(self, after)
    }
}

/// Which in-step consumer a derived state belongs to, as its registration answered it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConsumerId(pub(crate) usize);

/// Which follow-behind consumer, as its registration answered it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FollowerId(pub(crate) usize);

/// The bell `graph` rings for a follow-behind consumer after each commit, with the new commit number. It must
/// return at once: the consumer takes the list in on its own time (choice G6).
pub type Bell = Box<dyn Fn(CommitNumber) + Send + Sync>;

/// An in-step consumer that failed at a commit: its state was dropped, and the commit stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerFailure {
    /// The consumer's name.
    pub consumer: String,
    /// What it answered.
    pub failure: String,
}

impl fmt::Display for ConsumerFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} failed to move its state forward, and will build it again: {}",
            self.consumer, self.failure
        )
    }
}

/// Put each record deleted after every link deleted that has it at an end (interface 5, section 2), keeping every
/// other entry in the order made.
pub(crate) fn links_before_their_records(entries: Vec<Change>) -> Vec<Change> {
    if !entries
        .iter()
        .any(|e| matches!(e, Change::RecordDeleted { .. }))
    {
        return entries;
    }
    let mut pending: Vec<Option<Change>> = entries.into_iter().map(Some).collect();
    let mut out = Vec::with_capacity(pending.len());
    for i in 0..pending.len() {
        let Some(entry) = pending[i].take() else {
            continue;
        };
        if let Change::RecordDeleted { id, .. } = &entry {
            for later in pending.iter_mut().skip(i + 1) {
                if later.as_ref().is_some_and(|e| e.is_link_deleted_at(id)) {
                    out.extend(later.take());
                }
            }
        }
        out.push(entry);
    }
    out
}

/// The fewest "every key under this prefix" steps that delete the lists numbered `low` to `high`, both included:
/// `store` offers a prefix, not a range, so the range is cut into blocks that each share all but their last bytes.
// Confirmed lists are deleted by prefix (detailed design 3, "Lists of changes kept, and replayed"). A range of
// commit numbers is one prefix only when it is a whole aligned block of 256^k numbers, and `store` offers no range
// delete, so the range is cut into the fewest such blocks.
pub(crate) fn prefixes_covering(low: u64, high: u64) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    if low > high {
        return out;
    }
    let mut n = u128::from(low);
    let high = u128::from(high);
    while n <= high {
        let mut dropped = 0usize;
        while dropped < 8 {
            let size = 1u128 << (8 * (dropped + 1));
            if n % size != 0 || n + size - 1 > high {
                break;
            }
            dropped += 1;
        }
        let bytes = (n as u64).to_be_bytes();
        out.push(bytes[..8 - dropped].to_vec());
        n += 1u128 << (8 * dropped);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec_deleted(id: &str) -> Change {
        Change::RecordDeleted {
            record_type: "Requirement".into(),
            id: id.into(),
        }
    }

    fn link_deleted(from: &str, to: &str) -> Change {
        Change::LinkDeleted {
            link_type: "DEPENDS_ON".into(),
            from: from.into(),
            to: to.into(),
        }
    }

    #[test]
    fn a_deleted_records_links_come_before_it() {
        let made = vec![
            rec_deleted("a"),
            link_deleted("b", "c"),
            link_deleted("a", "b"),
            link_deleted("c", "a"),
        ];
        assert_eq!(
            links_before_their_records(made),
            vec![
                link_deleted("a", "b"),
                link_deleted("c", "a"),
                rec_deleted("a"),
                link_deleted("b", "c"),
            ]
        );
    }

    #[test]
    fn a_range_of_lists_is_covered_by_whole_blocks_exactly() {
        for (low, high) in [(1u64, 1u64), (1, 37), (250, 1030), (0, 65_535), (256, 511)] {
            let prefixes = prefixes_covering(low, high);
            let covered = |n: u64| {
                let key = n.to_be_bytes();
                prefixes.iter().any(|p| key.starts_with(p))
            };
            for n in low.saturating_sub(300)..=high + 300 {
                assert_eq!(
                    covered(n),
                    (low..=high).contains(&n),
                    "{low}..={high} at {n}"
                );
            }
        }
        assert_eq!(prefixes_covering(256, 511).len(), 1);
        assert!(prefixes_covering(5, 4).is_empty());
    }

    #[test]
    fn a_list_over_the_limit_is_handed_on_as_everything() {
        let entry = Change::RecordCreated {
            record_type: "Requirement".into(),
            id: "r".into(),
        };
        let mut list = ChangeList {
            before: CommitNumber::new(1),
            after: CommitNumber::new(2),
            entries: vec![entry; LIST_LIMIT],
        };
        assert!(matches!(Changes::handed_on(&list), Changes::List(_)));
        list.entries.push(list.entries[0].clone());
        assert_eq!(
            Changes::handed_on(&list),
            Changes::EverythingMayHaveChanged {
                before: CommitNumber::new(1),
                after: CommitNumber::new(2)
            }
        );
        let stored = Changes::handed_on(&list).encode().unwrap();
        assert_eq!(Changes::decode(&stored).unwrap(), Changes::handed_on(&list));
    }
}
