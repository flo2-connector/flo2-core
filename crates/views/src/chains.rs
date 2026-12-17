//! The ids chained to a record (detailed design 4, `chains.rs`): every id from which a chain of links, of the kinds
//! a table names, leads to one record. It is kept for one record at a time, the record at the chains' end, from the
//! first ask for that record on, and changed in place at each commit.
//!
//! What a chain is, which records are ends and how long an end's result is held are handed in by `kinds`, as data
//! (choice V1): [`Chains`]. This file names no record type, no link type and no value of a property.
//!
//! **What is held for one end.** Every id on the way, with how it got there: at each place of the table, how many
//! links hold the id at that place; and, for each id whose links are asked about, the answer to each ask, which is
//! the ids at the first end of the links of one type into it. The ids chained to the end are those held at a place
//! that is a whole row, and the end itself. It is the answers a reading from the end makes, kept: with s ids one
//! link from the end and c ids two links from it, in a table shaped like `kinds`' own, that is 1 + 3s + 2c asks,
//! each made once for one id and one link type.
//!
//! **How it is changed at a commit.** An entry of the list that makes or deletes a link of one of the table's types
//! changes one held answer, when the link's second end is an id whose links of that type were asked about, and
//! nothing otherwise. No entry is read for it. An id that the change newly puts at a place is asked about, once for
//! each link type the next places cross: those are the asks a build would make for that id, and they are the only
//! reads. An id that the change takes from its last place has its answers dropped, with no read. A link whose
//! properties changed, and a record made, changed or deleted, change nothing: a link is followed by its type and its
//! two ids, whatever its ends hold. The one exception is the end's own record: when an entry makes or deletes it,
//! or changes the property that says an end is held, the record is read, and the result is let go unless the
//! record still holds the value.
//!
//! **What a result says of itself** ([`MadeBy`]): the name of the rule that made it and that rule's version, both
//! as the definition gives them, and the commit it is current at. A result changed in place says the commit the list
//! made. A test holds a result changed in place equal to one built fresh, the three among what is compared.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use graph::{Change, ChangeList, CommitNumber, GraphError, Reader, Value};

/// Which chains of links lead to a record, and which records they are followed to: a table `kinds` writes, handed
/// in as data (choice V1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chains {
    /// The name of the rule the table is, as a result says it ([`MadeBy`]).
    pub rule: &'static str,
    /// The rule's version: a number raised with any change to the table, or to how it is read, that changes what a
    /// result holds for some design.
    pub version: u32,
    /// The record type of the records at the chains' end.
    pub end_type: String,
    /// The property of an end that says whether a result is held for it.
    pub property: String,
    /// The value that property holds while a result is held for the end.
    pub value: String,
    /// The chains. Each row is one chain: its steps in order from the id at its start to the end, each step the
    /// link types that may be crossed at it.
    pub rows: Vec<Vec<Vec<String>>>,
}

/// What a kept result says of itself: the rule that made it, that rule's version, and the commit it is current at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MadeBy {
    /// The rule's name.
    pub rule: &'static str,
    /// The rule's version.
    pub version: u32,
    /// The commit the result is current at: the commit of the view it was built from, or of the last list it was
    /// changed by.
    pub current_at: CommitNumber,
}

/// One place of the table: what is left of a row from some step on. The end itself is the first place; every other
/// place is one step further from the end than the place it follows.
#[derive(Debug)]
struct Stage {
    /// The link types crossed to come here from one place further, as places in [`Laid::types`]; sorted.
    step: Vec<usize>,
    /// The places one step further from the end.
    further: Vec<usize>,
    /// Whether a row starts here, so that an id held here is chained to the end.
    whole: bool,
}

/// The table laid out for reading from the end: its link types, each once, and its places. Rows that end alike share
/// their places, so a link is asked about once however many rows cross it.
#[derive(Debug)]
struct Laid<'a> {
    types: Vec<&'a str>,
    stages: Vec<Stage>,
}

impl<'a> Laid<'a> {
    fn of(table: &'a Chains) -> Self {
        let mut types: Vec<&'a str> = Vec::new();
        let mut stages = vec![Stage {
            step: Vec::new(),
            further: Vec::new(),
            whole: true,
        }];
        for row in &table.rows {
            let mut at = 0;
            for crossed in row.iter().rev() {
                let mut step: Vec<usize> = crossed
                    .iter()
                    .map(|link_type| {
                        types
                            .iter()
                            .position(|known| *known == link_type.as_str())
                            .unwrap_or_else(|| {
                                types.push(link_type.as_str());
                                types.len() - 1
                            })
                    })
                    .collect();
                step.sort_unstable();
                step.dedup();
                let known = stages[at]
                    .further
                    .iter()
                    .copied()
                    .find(|&further| stages[further].step == step);
                at = match known {
                    Some(further) => further,
                    None => {
                        stages.push(Stage {
                            step,
                            further: Vec::new(),
                            whole: false,
                        });
                        let made = stages.len() - 1;
                        stages[at].further.push(made);
                        made
                    }
                };
            }
            stages[at].whole = true;
        }
        Laid { types, stages }
    }

    /// Where `link_type` is among the table's types, if it is one.
    fn type_at(&self, link_type: &str) -> Option<usize> {
        self.types.iter().position(|known| *known == link_type)
    }

    /// The places an id comes to through a link of the type at `link` into an id held as `held` says: one step
    /// further than each place that id is held at, where the step crosses the type.
    fn further_by<'s>(&'s self, held: &'s [u32], link: usize) -> impl Iterator<Item = usize> + 's {
        held.iter()
            .zip(&self.stages)
            .filter(|(count, _)| **count > 0)
            .flat_map(|(_, stage)| stage.further.iter().copied())
            .filter(move |&further| self.stages[further].step.contains(&link))
    }

    /// Whether the links of the type at `link` into an id held as `held` says are asked about.
    fn asks(&self, held: &[u32], link: usize) -> bool {
        self.further_by(held, link).next().is_some()
    }

    /// Whether an id held as `held` says is chained to the end.
    fn chained(&self, held: &[u32]) -> bool {
        held.iter()
            .zip(&self.stages)
            .any(|(count, stage)| *count > 0 && stage.whole)
    }
}

/// One id on the way to an end.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    /// For each place of the table, how many links hold the id there: none, and it is not at that place.
    held: Vec<u32>,
    /// The answers held for this id, in order of link type: the ids at the first end of the links of one type into
    /// it. One is held for each link type crossed to a place one step further than a place the id is at.
    into: Vec<(usize, BTreeSet<Arc<str>>)>,
    /// Whether the id is chained to the end: held at a place where a row starts.
    chained: bool,
}

/// Everything held for one end.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Chain {
    nodes: HashMap<Arc<str>, Arc<Node>>,
    /// How many ids are chained to the end, the end among them.
    chained: usize,
}

/// What a list of changes and the result held do not agree on: a link taken from an id that was not held. The
/// result is then not moved forward, and is built again on its next ask.
fn out_of_step() -> GraphError {
    GraphError::Storage("the ids held do not agree with the list of changes".to_string())
}

impl Chain {
    /// Carry out `work` and everything that follows from it. Each piece of work puts one more link under an id at
    /// a place, or takes one away. An id newly at a place is asked about through `reader`, and the ids its links
    /// come from are put one place further; an id no longer at a place has them taken from there.
    fn settle(
        &mut self,
        laid: &Laid<'_>,
        reader: &dyn Reader,
        mut work: Vec<(usize, Arc<str>, bool)>,
    ) -> Result<(), GraphError> {
        while let Some((stage, id, add)) = work.pop() {
            if add {
                let slot = self.nodes.entry(Arc::clone(&id)).or_insert_with(|| {
                    Arc::new(Node {
                        held: vec![0; laid.stages.len()],
                        into: Vec::new(),
                        chained: false,
                    })
                });
                let node = Arc::make_mut(slot);
                node.held[stage] += 1;
                if node.held[stage] > 1 {
                    continue;
                }
                if !node.chained && laid.chained(&node.held) {
                    node.chained = true;
                    self.chained += 1;
                }
                for &further in &laid.stages[stage].further {
                    for &link in &laid.stages[further].step {
                        let at = match node.into.binary_search_by_key(&link, |(held, _)| *held) {
                            Ok(at) => at,
                            Err(at) => {
                                let mut ends: BTreeSet<Arc<str>> = BTreeSet::new();
                                for found in reader.links_in(&id, Some(laid.types[link]))? {
                                    ends.insert(Arc::from(found?.from));
                                }
                                node.into.insert(at, (link, ends));
                                at
                            }
                        };
                        work.extend(
                            node.into[at]
                                .1
                                .iter()
                                .map(|from| (further, Arc::clone(from), true)),
                        );
                    }
                }
            } else {
                let Some(slot) = self.nodes.get_mut(&id) else {
                    return Err(out_of_step());
                };
                let node = Arc::make_mut(slot);
                if node.held[stage] == 0 {
                    return Err(out_of_step());
                }
                node.held[stage] -= 1;
                if node.held[stage] > 0 {
                    continue;
                }
                for &further in &laid.stages[stage].further {
                    for &link in &laid.stages[further].step {
                        if let Ok(at) = node.into.binary_search_by_key(&link, |(held, _)| *held) {
                            work.extend(
                                node.into[at]
                                    .1
                                    .iter()
                                    .map(|from| (further, Arc::clone(from), false)),
                            );
                        }
                    }
                }
                let held = &node.held;
                node.into.retain(|(link, _)| laid.asks(held, *link));
                if node.chained && !laid.chained(&node.held) {
                    node.chained = false;
                    self.chained -= 1;
                }
                if node.held.iter().all(|count| *count == 0) {
                    self.nodes.remove(&id);
                }
            }
        }
        Ok(())
    }

    /// Whether the links of the type at `link` into `id` are asked about, so that one made or deleted changes what
    /// is held.
    fn asked(&self, id: &str, link: usize) -> bool {
        self.nodes
            .get(id)
            .is_some_and(|node| node.into.iter().any(|(held, _)| *held == link))
    }

    /// A link of the type at `link` from `from` into `to` was made (`made`) or deleted: the answer held for `to`
    /// is changed, and `from` is put at, or taken from, each place the link leads to.
    fn linked(
        &mut self,
        laid: &Laid<'_>,
        reader: &dyn Reader,
        link: usize,
        from: &str,
        to: &str,
        made: bool,
    ) -> Result<(), GraphError> {
        let Some(slot) = self.nodes.get_mut(to) else {
            return Ok(());
        };
        let node = Arc::make_mut(slot);
        let Ok(at) = node.into.binary_search_by_key(&link, |(held, _)| *held) else {
            return Ok(());
        };
        let ends = &mut node.into[at].1;
        let from: Arc<str> = if made {
            // A link the answer holds already was read from the view after the commit, when its second end was
            // newly asked about.
            if ends.contains(from) {
                return Ok(());
            }
            let from: Arc<str> = Arc::from(from);
            ends.insert(Arc::clone(&from));
            from
        } else {
            match ends.take(from) {
                Some(from) => from,
                None => return Ok(()),
            }
        };
        let work: Vec<(usize, Arc<str>, bool)> = laid
            .further_by(&node.held, link)
            .map(|further| (further, Arc::clone(&from), made))
            .collect();
        self.settle(laid, reader, work)
    }
}

/// The ids chained to one record: every id from which a chain of the table leads to it, and the record's own id.
/// Cloned, it is the same result, and nothing is copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainedTo {
    made_by: MadeBy,
    chain: Arc<Chain>,
}

impl ChainedTo {
    /// Whether `id` is chained to the record: the record's own id, or an id a chain of the table leads from.
    pub fn contains(&self, id: &str) -> bool {
        self.chain.nodes.get(id).is_some_and(|node| node.chained)
    }

    /// How many ids are chained to the record, its own among them.
    pub fn count(&self) -> usize {
        self.chain.chained
    }

    /// The ids chained to the record, each once, in no order.
    pub fn ids(&self) -> impl Iterator<Item = &str> + '_ {
        self.chain
            .nodes
            .iter()
            .filter(|(_, node)| node.chained)
            .map(|(id, _)| &**id)
    }

    /// The rule that made this result, that rule's version, and the commit the result is current at.
    pub fn made_by(&self) -> MadeBy {
        self.made_by
    }
}

impl Chains {
    /// The ids chained to the record `end`, read from `view`. Any reader serves: a view, or a stand-in in a test.
    pub(crate) fn build(&self, view: &dyn Reader, end: &str) -> Result<ChainedTo, GraphError> {
        let laid = Laid::of(self);
        let mut chain = Chain::default();
        chain.settle(&laid, view, vec![(0, Arc::from(end), true)])?;
        Ok(ChainedTo {
            made_by: MadeBy {
                rule: self.rule,
                version: self.version,
                current_at: view.commit_number(),
            },
            chain: Arc::new(chain),
        })
    }

    /// The results held, as of the commit `list` made: each changed in place by the entries that change it, read
    /// through any reader of the design after the commit, and one let go when its end's record no longer says it is
    /// held. A result no entry changes is the one held before, and nothing of it is copied.
    pub(crate) fn forward(
        &self,
        before: &BTreeMap<String, ChainedTo>,
        list: &ChangeList,
        after: &dyn Reader,
    ) -> Result<BTreeMap<String, ChainedTo>, GraphError> {
        if before.is_empty() {
            return Ok(BTreeMap::new());
        }
        let laid = Laid::of(self);
        let mut held: BTreeMap<String, ChainedTo> = before
            .iter()
            .map(|(end, was)| {
                let now = ChainedTo {
                    made_by: MadeBy {
                        current_at: list.after,
                        ..was.made_by
                    },
                    chain: Arc::clone(&was.chain),
                };
                (end.clone(), now)
            })
            .collect();
        for entry in &list.entries {
            match entry {
                Change::LinkCreated {
                    link_type,
                    from,
                    to,
                }
                | Change::LinkDeleted {
                    link_type,
                    from,
                    to,
                } => {
                    let Some(link) = laid.type_at(link_type) else {
                        continue;
                    };
                    let made = matches!(entry, Change::LinkCreated { .. });
                    for result in held.values_mut() {
                        // Looked at before anything is copied: a result this link is nothing to stays the one
                        // every earlier view holds.
                        if result.chain.asked(to, link) {
                            Arc::make_mut(&mut result.chain)
                                .linked(&laid, after, link, from, to, made)?;
                        }
                    }
                }
                Change::RecordDeleted { record_type, id } if *record_type == self.end_type => {
                    held.remove(id);
                }
                // An end's record made, or the property that says it is held changed: the record is read, and the
                // result let go unless it holds the value.
                Change::RecordCreated { record_type, id }
                | Change::RecordChanged {
                    record_type, id, ..
                } if *record_type == self.end_type && held.contains_key(id) => {
                    let said_again = match entry {
                        Change::RecordChanged { properties, .. } => {
                            properties.contains(&self.property)
                        }
                        _ => true,
                    };
                    if said_again && !self.is_held_for(after, id)? {
                        held.remove(id);
                    }
                }
                _ => {}
            }
        }
        Ok(held)
    }

    /// Whether the record `end` holds the value that says a result is held for it.
    fn is_held_for(&self, view: &dyn Reader, end: &str) -> Result<bool, GraphError> {
        Ok(view.record(&self.end_type, end)?.is_some_and(|record| {
            record.properties.get(&self.property) == Some(&Value::String(self.value.clone()))
        }))
    }
}

#[cfg(test)]
mod tests {
    use graph::stand_in::StandInReader;
    use graph::{Changes, Properties, ReadKind, props};

    use super::*;
    use crate::state::{Builds, Derived, ViewsState};
    use crate::{Definitions, NetworkDefinition, ViewsError, Withdrawn};

    // The names of a made-up design: no schema is read here, and the table is the only place a type is named.
    const GOAL: &str = "Goal";
    const STATE: &str = "state";
    const OPEN: &str = "open";
    const SHUT: &str = "shut";
    const PLACED: &str = "PLACED";
    const MEETS: &str = "MEETS";
    const MAKES: &str = "MAKES";
    const PROVES: &str = "PROVES";
    /// Two link types the table does not name.
    const NEEDS: &str = "NEEDS";
    const NOTES: &str = "NOTES";

    /// A table of four chains: what is placed for a goal; what meets that; and what makes or proves either.
    fn table() -> Chains {
        let step =
            |types: &[&str]| -> Vec<String> { types.iter().map(|t| t.to_string()).collect() };
        Chains {
            rule: "what leads to a goal",
            version: 7,
            end_type: GOAL.into(),
            property: STATE.into(),
            value: OPEN.into(),
            rows: vec![
                vec![step(&[PLACED])],
                vec![step(&[MEETS]), step(&[PLACED])],
                vec![step(&[MAKES, PROVES]), step(&[PLACED])],
                vec![step(&[MAKES, PROVES]), step(&[MEETS]), step(&[PLACED])],
            ],
        }
    }

    fn definitions() -> Definitions {
        Definitions {
            withdrawn: Withdrawn {
                by_type: "Ruling".into(),
                property: STATE.into(),
                value: "taken".into(),
                link_type: "DROPS".into(),
            },
            network: NetworkDefinition {
                member_types: vec![GOAL.into()],
                coupling_types: vec![NEEDS.into()],
                review_prefix: "ruling:seen:".into(),
            },
            chains: table(),
        }
    }

    /// A made-up design, kept as the test changes it: the goals with the state each reads, and every link by its
    /// type and its two ids. A stand-in reader is made from it for each commit.
    #[derive(Debug, Clone, Default)]
    struct Model {
        goals: BTreeMap<String, &'static str>,
        links: BTreeSet<(&'static str, String, String)>,
    }

    impl Model {
        fn goal(mut self, id: &str, state: &'static str) -> Self {
            self.goals.insert(id.to_string(), state);
            self
        }

        fn link(mut self, link_type: &'static str, from: &str, to: &str) -> Self {
            self.links
                .insert((link_type, from.to_string(), to.to_string()));
            self
        }

        fn reader(&self) -> StandInReader {
            let mut reader = StandInReader::new();
            for (id, state) in &self.goals {
                reader =
                    reader.with_record(GOAL, id, props! {"name" => id.as_str(), STATE => *state});
            }
            for (link_type, from, to) in &self.links {
                reader = reader.with_link(link_type, from, to, Properties::new());
            }
            reader
        }

        /// The ids chained to `end`, in the test's own words: for each row, the ids its steps lead back to from
        /// the end, one step at a time, over every link of the design; and the end itself.
        fn chained_to(&self, table: &Chains, end: &str) -> BTreeSet<String> {
            let mut all = BTreeSet::from([end.to_string()]);
            for row in &table.rows {
                let mut at = BTreeSet::from([end.to_string()]);
                for step in row.iter().rev() {
                    at = self
                        .links
                        .iter()
                        .filter(|(link_type, _, to)| {
                            step.iter().any(|crossed| crossed == link_type) && at.contains(to)
                        })
                        .map(|(_, from, _)| from.clone())
                        .collect();
                }
                all.extend(at);
            }
            all
        }
    }

    fn ids_of(result: &ChainedTo) -> BTreeSet<String> {
        let ids: BTreeSet<String> = result.ids().map(str::to_string).collect();
        assert_eq!(
            ids.len(),
            result.count(),
            "each id is given once and counted"
        );
        for id in &ids {
            assert!(result.contains(id), "{id}");
        }
        ids
    }

    fn set(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    fn made(link_type: &str, from: &str, to: &str) -> Change {
        Change::LinkCreated {
            link_type: link_type.into(),
            from: from.into(),
            to: to.into(),
        }
    }

    fn deleted(link_type: &str, from: &str, to: &str) -> Change {
        Change::LinkDeleted {
            link_type: link_type.into(),
            from: from.into(),
            to: to.into(),
        }
    }

    fn list(after: u64, entries: Vec<Change>) -> ChangeList {
        ChangeList {
            before: CommitNumber::new(after - 1),
            after: CommitNumber::new(after),
            entries,
        }
    }

    /// One goal's plan: two things placed for it, one thing that meets the first, and what makes and proves them.
    /// Beside it, a thing not placed for the goal, with what meets it and what makes that.
    fn one_plan() -> Model {
        Model::default()
            .goal("goal:now", OPEN)
            .link(PROVES, "check:keeps", "part:keeps")
            .link(PLACED, "need:kept", "goal:now")
            .link(MAKES, "file:stores", "part:stores")
            .link(MAKES, "file:keeps", "part:keeps")
            .link(MEETS, "part:keeps", "need:kept")
            .link(PLACED, "part:stores", "goal:now")
            .link(MEETS, "part:new", "need:new")
            .link(MAKES, "file:new", "part:new")
            .link(NEEDS, "need:kept", "need:new")
    }

    #[test]
    fn the_ids_chained_to_a_record_are_built_in_1_and_3s_and_2c_asks_and_say_what_made_them() {
        let model = one_plan();
        let reader = model.reader();
        let built = table().build(&reader, "goal:now").unwrap();
        assert_eq!(
            ids_of(&built),
            set(&[
                "goal:now",
                "need:kept",
                "part:stores",
                "part:keeps",
                "file:keeps",
                "check:keeps",
                "file:stores"
            ])
        );
        assert_eq!(ids_of(&built), model.chained_to(&table(), "goal:now"));
        // Two things placed and one that meets one of them: 1 + 3 * 2 + 2 * 1 asks, every one for links in.
        let counter = reader.counter();
        assert_eq!((counter.total(), counter.get(ReadKind::LinksIn)), (9, 9));
        // The three a result says of itself: the rule and its version as the table gives them, and the commit of
        // the reader it was built from.
        assert_eq!(
            built.made_by(),
            MadeBy {
                rule: "what leads to a goal",
                version: 7,
                current_at: reader.commit_number(),
            }
        );
        // What is not chained: a thing placed for nothing, and an id no link names.
        assert!(!built.contains("need:new"));
        assert!(!built.contains("part:new"));
        assert!(!built.contains("nobody"));

        // A record nothing leads to is chained to by itself alone, in one ask.
        let alone = table().build(&reader, "goal:none").unwrap();
        assert_eq!(ids_of(&alone), set(&["goal:none"]));
        assert_eq!(counter.total(), 10);
    }

    #[test]
    fn an_id_on_the_way_is_chained_only_where_a_row_starts() {
        // One row of two steps, and no row of its second step alone: the id one link from the end is on the way
        // and is not chained to the end.
        let two_steps = Chains {
            rows: vec![vec![vec![MEETS.to_string()], vec![PLACED.to_string()]]],
            ..table()
        };
        let model = one_plan();
        let built = two_steps.build(&model.reader(), "goal:now").unwrap();
        assert_eq!(ids_of(&built), set(&["goal:now", "part:keeps"]));
        assert!(!built.contains("need:kept"));
        assert_eq!(ids_of(&built), model.chained_to(&two_steps, "goal:now"));
        // A table with no row: the end alone, and nothing is asked.
        let reader = model.reader();
        let none = Chains::default().build(&reader, "goal:now").unwrap();
        assert_eq!(ids_of(&none), set(&["goal:now"]));
        assert_eq!(reader.counter().total(), 0);
    }

    /// One step of [`a_link_made_or_deleted_changes_one_answer_and_reads_only_what_is_new`]: the result held is
    /// moved by `entries` to the design `model` now is, and is the one built fresh from it. Answers how many asks
    /// the move made, whether anything was copied, and the result.
    fn moved(
        held: &ChainedTo,
        model: &Model,
        commit: u64,
        entries: Vec<Change>,
    ) -> (u64, bool, ChainedTo) {
        let table = table();
        let after = model.reader();
        let before = BTreeMap::from([("goal:now".to_string(), held.clone())]);
        let now = table
            .forward(&before, &list(commit, entries), &after)
            .unwrap()
            .remove("goal:now")
            .expect("the result is still held");
        let asks = after.counter().total();
        assert_eq!(asks, after.counter().get(ReadKind::LinksIn));
        let fresh = table.build(&after, "goal:now").unwrap();
        assert_eq!(now.chain, fresh.chain, "commit {commit}");
        assert_eq!(ids_of(&now), model.chained_to(&table, "goal:now"));
        assert_eq!(
            now.made_by(),
            MadeBy {
                rule: "what leads to a goal",
                version: 7,
                current_at: CommitNumber::new(commit),
            }
        );
        let copied = !Arc::ptr_eq(&held.chain, &now.chain);
        (asks, copied, now)
    }

    #[test]
    fn a_link_made_or_deleted_changes_one_answer_and_reads_only_what_is_new() {
        let mut model = one_plan();
        let held = table().build(&model.reader(), "goal:now").unwrap();
        assert_eq!(held.count(), 7);

        // A link of a type the table does not name; a link of one it names, into an id that is not on the way; a
        // link whose properties changed; and a record changed: nothing is read and nothing is copied.
        model =
            model
                .link(NOTES, "need:kept", "goal:now")
                .link(MAKES, "file:other", "part:elsewhere");
        let entries = vec![
            made(NOTES, "need:kept", "goal:now"),
            made(MAKES, "file:other", "part:elsewhere"),
            Change::LinkChanged {
                link_type: PLACED.into(),
                from: "need:kept".into(),
                to: "goal:now".into(),
            },
            Change::RecordChanged {
                record_type: "Thing".into(),
                id: "need:kept".into(),
                properties: vec![STATE.into()],
            },
            Change::RecordChanged {
                record_type: GOAL.into(),
                id: "goal:now".into(),
                properties: vec!["name".into()],
            },
        ];
        let (asks, copied, held) = moved(&held, &model, 2, entries);
        assert_eq!((asks, copied), (0, false));

        // A thing newly placed for the goal, which another thing meets: three asks for the thing and two for what
        // meets it, the asks a build makes for the two, and what makes the second comes with them.
        model = model.link(PLACED, "need:new", "goal:now");
        let (asks, copied, held) =
            moved(&held, &model, 3, vec![made(PLACED, "need:new", "goal:now")]);
        assert_eq!((asks, copied), (5, true));
        assert_eq!(held.count(), 10);
        assert!(held.contains("file:new"));

        // One more thing that meets a placed thing: two asks.
        model = model.link(MEETS, "part:two", "need:kept");
        let (asks, _, held) = moved(&held, &model, 4, vec![made(MEETS, "part:two", "need:kept")]);
        assert_eq!(asks, 2);

        // One more thing that makes it: nothing is asked of an id no row leads on from.
        model = model.link(MAKES, "file:two", "part:two");
        let (asks, _, held) = moved(&held, &model, 5, vec![made(MAKES, "file:two", "part:two")]);
        assert_eq!(asks, 0);
        assert_eq!(held.count(), 12);

        // The thing is placed no more: it goes, with what met it and what made that, and nothing is read.
        model
            .links
            .remove(&(PLACED, "need:new".into(), "goal:now".into()));
        let (asks, _, held) = moved(
            &held,
            &model,
            6,
            vec![deleted(PLACED, "need:new", "goal:now")],
        );
        assert_eq!(asks, 0);
        assert_eq!(held.count(), 9);
        assert!(!held.contains("need:new") && !held.contains("file:new"));

        // An id on the way twice over: what meets a placed thing is placed itself. One ask, for the one link type
        // it was not asked about before. Then it meets the thing no more, and stays, placed, with what makes it.
        model = model.link(PLACED, "part:keeps", "goal:now");
        let (asks, _, held) = moved(
            &held,
            &model,
            7,
            vec![made(PLACED, "part:keeps", "goal:now")],
        );
        assert_eq!(asks, 1);
        model
            .links
            .remove(&(MEETS, "part:keeps".into(), "need:kept".into()));
        let (asks, _, held) = moved(
            &held,
            &model,
            8,
            vec![deleted(MEETS, "part:keeps", "need:kept")],
        );
        assert_eq!(asks, 0);
        assert!(held.contains("part:keeps") && held.contains("file:keeps"));
        assert_eq!(held.count(), 9);

        // A whole chain made in one list, its links in the order furthest from the goal first, and then deleted
        // in one list, nearest first.
        model = model
            .link(MAKES, "file:far", "part:far")
            .link(MEETS, "part:far", "need:far")
            .link(PLACED, "need:far", "goal:now");
        let chain = [
            (MAKES, "file:far", "part:far"),
            (MEETS, "part:far", "need:far"),
            (PLACED, "need:far", "goal:now"),
        ];
        let entries = chain
            .iter()
            .map(|(t, from, to)| made(t, from, to))
            .collect();
        let (asks, _, held) = moved(&held, &model, 9, entries);
        assert_eq!(asks, 5);
        assert!(held.contains("file:far"));
        for (link_type, from, to) in chain {
            model.links.remove(&(link_type, from.into(), to.into()));
        }
        let entries = chain
            .iter()
            .rev()
            .map(|(t, from, to)| deleted(t, from, to))
            .collect();
        let (asks, _, held) = moved(&held, &model, 10, entries);
        assert_eq!(asks, 0);
        assert_eq!(held.count(), 9);
    }

    #[test]
    fn a_result_is_let_go_when_its_record_no_longer_says_it_is_held() {
        let table = table();
        let changed = |id: &str, property: &str| Change::RecordChanged {
            record_type: GOAL.into(),
            id: id.into(),
            properties: vec![property.into()],
        };
        let mut model = one_plan().goal("goal:next", OPEN).goal("goal:gone", OPEN);
        let reader = model.reader();
        let mut held = BTreeMap::new();
        for end in ["goal:now", "goal:next", "goal:gone", "goal:unmade"] {
            held.insert(end.to_string(), table.build(&reader, end).unwrap());
        }

        // One goal reads shut, one is deleted, and one that no record held is made, shut. The fourth has another
        // property changed, and is read by nobody.
        model.goals.insert("goal:next".into(), SHUT);
        model.goals.remove("goal:gone");
        model.goals.insert("goal:unmade".into(), SHUT);
        let after = model.reader();
        let entries = vec![
            changed("goal:next", STATE),
            Change::RecordDeleted {
                record_type: GOAL.into(),
                id: "goal:gone".into(),
            },
            Change::RecordCreated {
                record_type: GOAL.into(),
                id: "goal:unmade".into(),
            },
            changed("goal:now", "name"),
            // A record of another type that holds a goal's id is not the goal.
            Change::RecordDeleted {
                record_type: "Thing".into(),
                id: "goal:now".into(),
            },
        ];
        let now = table.forward(&held, &list(2, entries), &after).unwrap();
        assert_eq!(now.keys().collect::<Vec<_>>(), ["goal:now"]);
        // Two records read, to see what each says now; the deleted one and the one whose name changed are not.
        let counter = after.counter();
        assert_eq!((counter.total(), counter.get(ReadKind::Record)), (2, 2));

        // A goal that reads open again holds nothing until it is asked about, and is then built.
        model.goals.insert("goal:next".into(), OPEN);
        let reopened = table
            .forward(
                &now,
                &list(3, vec![changed("goal:next", STATE)]),
                &model.reader(),
            )
            .unwrap();
        assert_eq!(reopened.keys().collect::<Vec<_>>(), ["goal:now"]);
    }

    #[test]
    fn the_state_holds_a_result_for_each_record_asked_about_and_moves_it_with_the_rest() {
        let defs = definitions();
        let (state, builds) = (ViewsState::default(), Builds::default());
        let mut model = one_plan().goal("goal:next", OPEN);
        let before = model.reader();
        let now = state
            .chained_to(&before, &defs.chains, "goal:now", &builds)
            .unwrap();
        let next = state
            .chained_to(&before, &defs.chains, "goal:next", &builds)
            .unwrap();
        assert_eq!((now.count(), next.count()), (7, 1));
        assert_eq!(builds.get(Derived::ChainedTo), 2);
        // Asked again, each is read from its slot: no read, no build, and the same result.
        let reads = before.counter().total();
        let again = state
            .chained_to(&before, &defs.chains, "goal:now", &builds)
            .unwrap();
        assert!(Arc::ptr_eq(&again.chain, &now.chain));
        assert_eq!(before.counter().total(), reads);
        assert_eq!(builds.get(Derived::ChainedTo), 2);

        // A commit that places a thing for the second goal: that result is changed, the first is the one held.
        model = model.link(PLACED, "need:new", "goal:next");
        let after = model.reader();
        let changes = Changes::List(list(2, vec![made(PLACED, "need:new", "goal:next")]));
        let moved = state.moved_forward(&changes, &after, &defs).unwrap();
        let reads = after.counter().total();
        assert_eq!(
            reads, 5,
            "the asks a build makes for the thing and for what meets it"
        );
        let now_after = moved
            .chained_to(&after, &defs.chains, "goal:now", &builds)
            .unwrap();
        let next_after = moved
            .chained_to(&after, &defs.chains, "goal:next", &builds)
            .unwrap();
        assert_eq!(after.counter().total(), reads, "both were held, moved");
        assert_eq!(builds.get(Derived::ChainedTo), 2);
        assert!(Arc::ptr_eq(&now_after.chain, &now.chain));
        assert_eq!(now_after.made_by().current_at, CommitNumber::new(2));
        assert_eq!(
            ids_of(&next_after),
            set(&["goal:next", "need:new", "part:new", "file:new"])
        );
        assert_eq!(
            next_after.chain,
            defs.chains.build(&after, "goal:next").unwrap().chain
        );
        // The state before is as it was: a view of the commit before still answers from it.
        let held_before = state
            .chained_to(&before, &defs.chains, "goal:next", &builds)
            .unwrap();
        assert_eq!(held_before, next);
        assert_eq!(held_before.count(), 1);

        // "Everything may have changed" empties the slot and reads nothing; the next ask builds.
        let everything = Changes::EverythingMayHaveChanged {
            before: CommitNumber::new(2),
            after: CommitNumber::new(3),
        };
        let reads = after.counter().total();
        let emptied = moved.moved_forward(&everything, &after, &defs).unwrap();
        assert_eq!(after.counter().total(), reads);
        emptied
            .chained_to(&after, &defs.chains, "goal:next", &builds)
            .unwrap();
        assert_eq!(builds.get(Derived::ChainedTo), 3);

        // A state that holds no such result has none to move, and reads nothing.
        let empty = ViewsState::default();
        assert!(empty.moved_forward(&changes, &after, &defs).is_ok());
        assert_eq!(after.counter().total() - reads, 6, "the one build above");
    }

    #[test]
    fn a_read_that_fails_or_is_stopped_fails_the_build_or_the_move_by_name_and_holds_nothing() {
        let defs = definitions();
        let (state, builds) = (ViewsState::default(), Builds::default());
        let words = "the disk failed under the links";
        let model = one_plan();

        let failing = model
            .reader()
            .failing(ReadKind::LinksIn, Some(MEETS), words);
        let failed = state
            .chained_to(&failing, &defs.chains, "goal:now", &builds)
            .unwrap_err();
        assert_eq!(
            failed,
            ViewsError::NotBuilt {
                result: Derived::ChainedTo,
                failure: GraphError::Storage(words.to_string()),
            }
        );
        assert_eq!(
            failed.to_string(),
            format!("the ids chained to a record could not be built from the view: {words}")
        );
        let stopped = model.reader();
        stopped.stop();
        assert_eq!(
            state
                .chained_to(&stopped, &defs.chains, "goal:now", &builds)
                .unwrap_err(),
            ViewsError::NotBuilt {
                result: Derived::ChainedTo,
                failure: GraphError::Stopped,
            }
        );
        assert_eq!(builds.get(Derived::ChainedTo), 0);

        // Nothing was held by a failed build: asked through a reader that answers, it is built from it.
        let reader = model.reader();
        let held = state
            .chained_to(&reader, &defs.chains, "goal:now", &builds)
            .unwrap();
        assert_eq!(held.count(), 7);

        // A move that has to read, through a reader that fails or is stopped: the state is not moved forward, and
        // the failure names the result.
        let after = model.clone().link(PLACED, "need:new", "goal:now");
        let changes = Changes::List(list(2, vec![made(PLACED, "need:new", "goal:now")]));
        let failing = after
            .reader()
            .failing(ReadKind::LinksIn, Some(MEETS), words);
        let failed = state.moved_forward(&changes, &failing, &defs).unwrap_err();
        assert_eq!(
            failed,
            ViewsError::NotMovedForward {
                result: Derived::ChainedTo,
                failure: words.to_string(),
            }
        );
        assert_eq!(
            failed.to_string(),
            format!("the ids chained to a record could not be moved forward: {words}")
        );
        let stopped = after.reader();
        stopped.stop();
        assert_eq!(
            state.moved_forward(&changes, &stopped, &defs).unwrap_err(),
            ViewsError::NotMovedForward {
                result: Derived::ChainedTo,
                failure: GraphError::Stopped.to_string(),
            }
        );
        // The state that was to be moved is as it was.
        assert_eq!(
            state
                .chained_to(&reader, &defs.chains, "goal:now", &builds)
                .unwrap(),
            held
        );

        // A list that deletes a link the result does not hold from an id it asked about changes nothing; one
        // that takes an id from a place it is not at would mean the list and the result disagree, and cannot be
        // made by a list: every link the result holds was read or was an entry.
        let nothing = Changes::List(list(2, vec![deleted(MEETS, "part:never", "need:kept")]));
        let same = state.moved_forward(&nothing, &reader, &defs).unwrap();
        assert_eq!(
            same.chained_to(&reader, &defs.chains, "goal:now", &builds)
                .unwrap()
                .chain,
            held.chain
        );
    }

    /// Numbers that look random and are the same on every run: a generator of 64 bits (xorshift), from a seed.
    struct Numbers(u64);

    impl Numbers {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, n: usize) -> usize {
            usize::try_from(self.next() % n as u64).unwrap()
        }
    }

    /// The link types a generated list draws: the table's four, the first of them twice, and two it does not name.
    const DRAWN: [&str; 7] = [PLACED, PLACED, MEETS, MAKES, PROVES, NEEDS, NOTES];

    fn goal_id(numbers: &mut Numbers) -> String {
        format!("goal:{}", numbers.below(4))
    }

    /// An id of a generated design: a thing, a goal, or an id no record holds.
    fn any_id(numbers: &mut Numbers) -> String {
        match numbers.below(12) {
            0 => goal_id(numbers),
            1 => format!("nobody:{}", numbers.below(3)),
            _ => format!("thing:{}", numbers.below(14)),
        }
    }

    /// What one generated list did, for the counts the test holds at its end.
    #[derive(Debug, Default)]
    struct Did {
        chain_made: bool,
        chain_deleted: bool,
    }

    /// One list of changes, made to `model` as it is written: a few changes drawn from every kind the result reads
    /// and every kind it does not. A goal's record is changed at most once in a list, as a commit's list has it.
    fn a_list(numbers: &mut Numbers, model: &mut Model, commit: u64) -> (ChangeList, Did) {
        let mut entries = Vec::new();
        let mut did = Did::default();
        let mut goals_changed = BTreeSet::new();
        let make = |model: &mut Model,
                    entries: &mut Vec<Change>,
                    t: &'static str,
                    from: &str,
                    to: &str| {
            if from != to && model.links.insert((t, from.to_string(), to.to_string())) {
                entries.push(made(t, from, to));
            }
        };
        let delete = |model: &mut Model,
                      entries: &mut Vec<Change>,
                      link: &(&'static str, String, String)| {
            if model.links.remove(link) {
                entries.push(deleted(link.0, &link.1, &link.2));
            }
        };
        for _ in 0..1 + numbers.below(5) {
            match numbers.below(20) {
                // A link made: of any type, between any two ids, and for the first type most often into a goal.
                0..=6 => {
                    let link_type = DRAWN[numbers.below(DRAWN.len())];
                    let from = any_id(numbers);
                    let to = if link_type == PLACED && numbers.below(5) > 0 {
                        goal_id(numbers)
                    } else {
                        any_id(numbers)
                    };
                    make(model, &mut entries, link_type, &from, &to);
                }
                // A link deleted.
                7..=10 => {
                    if !model.links.is_empty() {
                        let at = numbers.below(model.links.len());
                        let link = model.links.iter().nth(at).cloned().expect("a link");
                        delete(model, &mut entries, &link);
                    }
                }
                // A link whose properties changed, and a record that is no goal changed.
                11 => {
                    if let Some(link) = model.links.iter().next() {
                        entries.push(Change::LinkChanged {
                            link_type: link.0.into(),
                            from: link.1.clone(),
                            to: link.2.clone(),
                        });
                    }
                    entries.push(Change::RecordChanged {
                        record_type: "Thing".into(),
                        id: any_id(numbers),
                        properties: vec![STATE.into()],
                    });
                }
                // A whole chain made in one list, its three links in any order.
                12 | 13 => {
                    let (file, part, need, goal) = (
                        any_id(numbers),
                        any_id(numbers),
                        any_id(numbers),
                        goal_id(numbers),
                    );
                    let by = [MAKES, PROVES][numbers.below(2)];
                    let mut chain = vec![
                        (by, file, part.clone()),
                        (MEETS, part, need.clone()),
                        (PLACED, need, goal),
                    ];
                    chain.rotate_left(numbers.below(3));
                    if numbers.below(2) == 0 {
                        chain.swap(0, 1);
                    }
                    for (t, from, to) in &chain {
                        make(model, &mut entries, t, from, to);
                    }
                    did.chain_made = true;
                }
                // A whole chain deleted in one list: a thing placed for a goal, every link into it and every link
                // into what those come from, in any order.
                14 | 15 => {
                    let placed: Vec<_> = model
                        .links
                        .iter()
                        .filter(|(t, _, _)| *t == PLACED)
                        .cloned()
                        .collect();
                    if !placed.is_empty() {
                        let first = placed[numbers.below(placed.len())].clone();
                        let into = |model: &Model, id: &str| -> Vec<_> {
                            model
                                .links
                                .iter()
                                .filter(|(_, _, to)| to == id)
                                .cloned()
                                .collect()
                        };
                        let mut chain = vec![first.clone()];
                        for near in into(model, &first.1) {
                            chain.extend(into(model, &near.1));
                            chain.push(near);
                        }
                        let by = numbers.below(chain.len());
                        chain.rotate_left(by);
                        for link in &chain {
                            delete(model, &mut entries, link);
                        }
                        did.chain_deleted = true;
                    }
                }
                // A goal's record: made, read open or shut, another property changed, or deleted with its links
                // first.
                _ => {
                    let id = goal_id(numbers);
                    if !goals_changed.insert(id.clone()) {
                        continue;
                    }
                    let changed = |property: &str| Change::RecordChanged {
                        record_type: GOAL.into(),
                        id: id.clone(),
                        properties: vec![property.into()],
                    };
                    match (model.goals.get(&id).copied(), numbers.below(6)) {
                        (None, _) => {
                            let state = [OPEN, OPEN, SHUT][numbers.below(3)];
                            model.goals.insert(id.clone(), state);
                            entries.push(Change::RecordCreated {
                                record_type: GOAL.into(),
                                id: id.clone(),
                            });
                        }
                        (Some(_), 0) => {
                            let at: Vec<_> = model
                                .links
                                .iter()
                                .filter(|(_, from, to)| *from == id || *to == id)
                                .cloned()
                                .collect();
                            for link in &at {
                                delete(model, &mut entries, link);
                            }
                            model.goals.remove(&id);
                            entries.push(Change::RecordDeleted {
                                record_type: GOAL.into(),
                                id: id.clone(),
                            });
                        }
                        (Some(_), 1) => entries.push(changed("name")),
                        (Some(was), _) => {
                            let state = if was == OPEN { SHUT } else { OPEN };
                            model.goals.insert(id.clone(), state);
                            entries.push(changed(STATE));
                        }
                    }
                }
            }
        }
        (list(commit, entries), did)
    }

    /// The rule interface 5 asks of every result moved forward: after any sequence of lists, a result changed in
    /// place equals the one built fresh from the design after, in everything it holds and in what it says made it;
    /// its ids are the ids the test works out in its own words; and it says the commit the last list made. A
    /// result is let go exactly when its goal's record was made, deleted or had its state changed, and does not
    /// read open after. A list with no link of the table's types made reads no link.
    #[test]
    fn after_any_sequence_of_lists_a_result_changed_in_place_equals_one_built_fresh() {
        let table = table();
        let (mut compared, mut changed, mut gained, mut lost, mut let_go) = (0, 0, 0, 0, 0);
        let (mut chains_made, mut chains_deleted, mut carried, mut asks_at_moves) = (0, 0, 0, 0);
        for seed in 1..=40u64 {
            let mut numbers = Numbers(0x2026_1217_0000_0000 + seed);
            let mut model = Model::default().goal("goal:0", OPEN).goal("goal:1", OPEN);
            let mut held: BTreeMap<String, ChainedTo> = BTreeMap::new();
            for commit in 2..=90u64 {
                // Every goal that reads open is asked about, as the program asks: one not held is built.
                let reader = model.reader();
                for (goal, state) in &model.goals {
                    if *state == OPEN && !held.contains_key(goal) {
                        held.insert(goal.clone(), table.build(&reader, goal).unwrap());
                    }
                }
                let (list, did) = a_list(&mut numbers, &mut model, commit);
                chains_made += usize::from(did.chain_made);
                chains_deleted += usize::from(did.chain_deleted);
                let after = model.reader();
                let moved = table.forward(&held, &list, &after).unwrap();
                let asks = after.counter().get(ReadKind::LinksIn);
                asks_at_moves += asks;
                let makes_a_link = list.entries.iter().any(|entry| {
                    matches!(entry, Change::LinkCreated { link_type, .. }
                        if table.rows.iter().flatten().flatten().any(|t| t == link_type))
                });
                assert!(
                    makes_a_link || asks == 0,
                    "seed {seed}, commit {commit}: {asks} asks for a list that makes no link of the table's"
                );
                for (end, was) in &held {
                    let record_changed = list.entries.iter().any(|entry| match entry {
                        Change::RecordCreated { record_type, id }
                        | Change::RecordDeleted { record_type, id } => {
                            record_type == GOAL && id == end
                        }
                        Change::RecordChanged {
                            record_type,
                            id,
                            properties,
                        } => {
                            record_type == GOAL
                                && id == end
                                && properties.iter().any(|p| p == STATE)
                        }
                        _ => false,
                    });
                    let still_held = !record_changed || model.goals.get(end) == Some(&OPEN);
                    let Some(now) = moved.get(end) else {
                        assert!(
                            !still_held,
                            "seed {seed}, commit {commit}: {end} was let go"
                        );
                        let_go += 1;
                        continue;
                    };
                    assert!(
                        still_held,
                        "seed {seed}, commit {commit}: {end} is still held"
                    );
                    let fresh = table.build(&after, end).unwrap();
                    assert_eq!(
                        now.chain, fresh.chain,
                        "seed {seed}, commit {commit}, {end}"
                    );
                    assert_eq!(
                        (now.made_by().rule, now.made_by().version),
                        (fresh.made_by().rule, fresh.made_by().version)
                    );
                    assert_eq!(now.made_by().current_at, list.after);
                    let ids = ids_of(now);
                    assert_eq!(
                        ids,
                        model.chained_to(&table, end),
                        "seed {seed}, commit {commit}, {end}"
                    );
                    let before = ids_of(was);
                    compared += 1;
                    if Arc::ptr_eq(&was.chain, &now.chain) {
                        assert_eq!(before, ids);
                        carried += 1;
                    } else {
                        changed += 1;
                    }
                    gained += usize::from(ids.difference(&before).next().is_some());
                    lost += usize::from(before.difference(&ids).next().is_some());
                }
                held = moved;
            }
        }
        // The sequences are of the kind that tells: results were changed, gained ids and lost them, and were let
        // go; whole chains were made and deleted in one list; and most moves copied nothing.
        println!(
            "  results compared: {compared}; changed in place: {changed}; carried with nothing copied: {carried}; \
             gained ids: {gained}; lost ids: {lost}; let go: {let_go}; whole chains made: {chains_made}, deleted: \
             {chains_deleted}; asks at the moves: {asks_at_moves}"
        );
        assert!(compared > 5_000, "{compared}");
        assert!(changed > 800, "{changed}");
        assert!(carried > 1_000, "{carried}");
        assert!(gained > 300, "{gained}");
        assert!(lost > 300, "{lost}");
        assert!(let_go > 100, "{let_go}");
        assert!(chains_made > 200 && chains_deleted > 200);
    }
}
