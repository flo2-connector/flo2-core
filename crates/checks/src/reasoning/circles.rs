//! The circles a line of reasoning closes, and what each claim of one comes to while others of it are being read.
//!
//! A claim met again while it is being read has no verdict, so what a claim of a circle reads can depend on which others
//! are being read above it. Walked, that is one reading for each set of them, which for claims that all contradict each
//! other doubles with every claim. Here it is not walked. Unknown is below holding and below failing, and nearly every
//! rule a truth is made by keeps that order: more known beneath never takes back what was decided. Where all of them do,
//! what a claim comes to with some of its circle held at unknown is the least answer the rules agree on, and rounds over
//! the circle find it ([`super::rounds`]):
//!
//! - it goes no further than the rounds do: a walk gives each claim beneath no more than the rounds did, by the order;
//! - it falls no shorter: what is decided in one round was made from what was decided in the rounds before, so a walk
//!   that follows it down comes to no claim twice.
//!
//! What was held at unknown matters only where the rounds decided it, and then only to what was made from it. So few of
//! the sets ask for rounds of their own, and none where nothing in the circle is decided, as among rivals.
//!
//! Where a rule does not keep the order for what it is given, the claim it is a rule of is left open, and so is what rests
//! on that; [`super::watch`] says where. An open claim is walked, as every claim was.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use super::memo::{Held, Key, Stack, lock, on_the_stack};
use super::reading::Read;
use super::rounds::Table;
use super::rules::DEPTH;
use super::truth::Evaluation;
use crate::check::ChecksError;

/// How many readings of one record that the stack does not agree with are kept before its circle is looked for. A small
/// circle is walked sooner than it is found.
pub(super) const WALKS_FIRST: usize = 2;

/// How many objections, each against the one before, are followed down before their circle is looked for. Rivals are found
/// near the top so, where many levels are left, and an argument that is only answered seldom goes so deep.
const OBJECTIONS_FIRST: usize = 3;

/// What one record asks about when it is read, whatever the answers are.
#[derive(Debug, Default)]
pub(super) struct Asks {
    /// The claims, derivations and deliveries, with their ids.
    pub(super) nodes: Vec<(Key, String)>,
    /// Who asks whom, the steps read on the way among them.
    pub(super) links: Vec<(Key, Key)>,
}

/// What was looked through for circles so far, with one set of records counted as lost: always with all that is asked
/// beneath it.
#[derive(Debug, Default)]
struct Looked {
    /// What each record asks about.
    asks: HashMap<Key, Vec<Key>>,
    /// Records the stack can hold while one of a circle is read that is not beneath it. One reads the same whatever is
    /// said against it or for it, as one that was withdrawn does, and more is said of it: asked what stands against it,
    /// the stack holds it all the same. And a contradiction read as a premise, whose entry is that of the claim.
    aside: Vec<Key>,
    circles: HashMap<Key, Arc<Circle>>,
}

/// The circles met so far, with one set of records counted as lost.
#[derive(Debug, Default)]
pub(super) struct Circles(Mutex<Looked>);

impl Circles {
    /// The circle this entry of the stack, or this node, was found in.
    pub(super) fn of(&self, key: Key) -> Option<Arc<Circle>> {
        lock(&self.0).circles.get(&key).cloned()
    }

    /// Whether this was looked at, and so all beneath it.
    pub(super) fn knows(&self, node: Key) -> bool {
        lock(&self.0).asks.contains_key(&node)
    }
}

/// Records that each ask about each other, through any number between.
#[derive(Debug)]
pub(super) struct Circle {
    /// Every claim, derivation, delivery and step of it.
    members: HashSet<Key>,
    /// The entries the stack holds while one of them is read.
    on_the_stack: HashSet<Key>,
    /// Its claims, derivations and deliveries with their ids, in order: what the rounds go over.
    pub(super) nodes: Vec<(Key, String)>,
    /// The entries of those of [`Looked::aside`] that are asked beneath it and are not of it.
    aside: Vec<Key>,
    /// The tables made of it, by what of it was held at unknown.
    tables: Mutex<HashMap<Held, Vec<Arc<Table>>>>,
}

impl Circle {
    /// Whether the stack holds this entry for one of the circle.
    pub(super) fn has(&self, entry: Key) -> bool {
        self.on_the_stack.contains(&entry)
    }

    pub(super) fn is_of_it(&self, node: Key) -> bool {
        self.members.contains(&node)
    }

    fn table(&self, held: &[Key], depth: usize) -> Option<Arc<Table>> {
        let tables = lock(&self.tables);
        let of = tables.get(held)?;
        of.iter().find(|t| t.answers_at(depth)).cloned()
    }

    fn keep(&self, held: &[Key], table: Arc<Table>) {
        let mut tables = lock(&self.tables);
        tables.entry(held.into()).or_default().push(table);
    }
}

impl Evaluation<'_, '_> {
    /// Look for the circle the record lies in, once it was read for `walks` stacks that this one does not agree with. All
    /// that is asked beneath it is looked through with it, once.
    pub(super) fn look_for_its_circle(
        &mut self,
        key: Key,
        id: &str,
        walks: usize,
    ) -> Result<(), ChecksError> {
        let shared = Arc::clone(self.track.shared());
        if self.of.walks_first.is_none_or(|first| walks < first) || shared.circles.knows(key) {
            return Ok(());
        }
        let mut asks: HashMap<Key, Vec<Key>> = HashMap::new();
        let mut ids: HashMap<Key, String> = HashMap::new();
        let mut aside = Vec::new();
        let mut to_ask = vec![(key, id.to_string())];
        while let Some((node, id)) = to_ask.pop() {
            if asks.contains_key(&node) || shared.circles.knows(node) {
                continue;
            }
            let found = self.what_it_asks(node, &id, DEPTH)?;
            if node == self.key(&id, Stack::Derivation)
                || (node == self.key(&id, Stack::Claim) && self.has_more_said_of_it(&id, &found)?)
            {
                aside.push(node);
            }
            asks.entry(node).or_default();
            for (from, to) in found.links {
                asks.entry(from).or_default().push(to);
            }
            to_ask.extend(found.nodes);
            ids.insert(node, id);
        }
        let groups = that_ask_each_other(key, &asks);
        let mut looked = lock(&shared.circles.0);
        looked.asks.extend(asks);
        looked.aside.extend(aside);
        for members in groups {
            let mut nodes: Vec<(Key, String)> = members
                .iter()
                .filter_map(|m| ids.get(m).map(|id| (*m, id.clone())))
                .collect();
            nodes.sort_unstable();
            let circle = Arc::new(Circle {
                on_the_stack: members.iter().map(|m| on_the_stack(*m)).collect(),
                aside: looked.aside_beneath(&members),
                nodes,
                members,
                tables: Mutex::default(),
            });
            for entry in circle.members.iter().chain(&circle.on_the_stack) {
                looked
                    .circles
                    .entry(*entry)
                    .or_insert_with(|| Arc::clone(&circle));
            }
        }
        Ok(())
    }

    /// Whether steps conclude the record or objections attack it that its own reading does not ask.
    fn has_more_said_of_it(&self, id: &str, asks: &Asks) -> Result<bool, ChecksError> {
        let asked = |key: Key| asks.links.iter().any(|(_, to)| *to == key);
        let attacks = self.of.attacks_on(id)?;
        let steps = self.of.concluding(id)?;
        Ok(attacks
            .iter()
            .any(|l| !asked(self.key(&l.from, Stack::Claim)))
            || steps.iter().any(|step| !asked(self.key(step, Stack::Step))))
    }

    /// What the claim reads, whole when its words are `said`, and else what it comes to.
    pub(super) fn asked(
        &mut self,
        id: &str,
        depth: usize,
        said: bool,
    ) -> Result<Read, ChecksError> {
        if said {
            self.truth(id, depth)
        } else {
            self.comes_to(id, depth)
        }
    }

    /// What the claim comes to: its truth, the lines it holds on, and whether only a refuted supposition takes its
    /// support. Its words are not to be served, nor what contests it: one of a circle has none.
    pub(super) fn comes_to(&mut self, id: &str, depth: usize) -> Result<Read, ChecksError> {
        if self.round.is_none() && !self.lost.contains(id) {
            let node = self.key(id, Stack::Claim);
            if self.objections_deep >= OBJECTIONS_FIRST {
                self.look_for_its_circle(node, id, usize::MAX)?;
            }
            if let Some(circle) = self.track.shared().circles.of(node)
                && let Some(read) = self.out_of_the_rounds(&circle, node, depth)?
            {
                return Ok(read);
            }
        }
        self.truth(id, depth)
    }

    /// What the rounds say the node comes to with the stack as it is; none where they leave it open.
    fn out_of_the_rounds(
        &mut self,
        circle: &Arc<Circle>,
        node: Key,
        depth: usize,
    ) -> Result<Option<Read>, ChecksError> {
        if depth == 0 {
            return Ok(None);
        }
        // Begun with none of the circle held: one on the stack counts only where what is asked was made from it.
        let (mut held, not_held): (Vec<Key>, Vec<Key>) =
            circle.aside.iter().partition(|k| self.track.holds(**k));
        self.track.depends(&held, &not_held);
        loop {
            let table = self.table_of(circle, &held, depth)?;
            let Some(settled) = table.settled(node) else {
                return Ok(None);
            };
            if !table.decides(settled, depth) {
                // What is unknown with these held is unknown with more, and on the stack it is unknown too.
                self.track.depends(&held, &[]);
                table.tell_levels(settled, depth, &mut self.track);
                return Ok(Some(Read::unknown("")));
            }
            let entry = on_the_stack(node);
            if self.track.holds(entry) {
                self.track.depends(&[entry], &[]);
                return Ok(Some(Read::unknown("")));
            }
            let made_from = settled.made_from();
            let Some(next) = made_from.iter().find(|k| self.track.holds(**k)) else {
                self.track.depends(&held, made_from);
                self.track.depends(&[], &[entry]);
                table.tell_levels(settled, depth, &mut self.track);
                return Ok(Some(settled.read()));
            };
            held.push(*next);
            held.sort_unstable();
        }
    }

    /// What the circle comes to with these of it held at unknown, for an ask with `depth` levels left.
    fn table_of(
        &mut self,
        circle: &Arc<Circle>,
        held: &[Key],
        depth: usize,
    ) -> Result<Arc<Table>, ChecksError> {
        if let Some(table) = circle.table(held, depth) {
            return Ok(table);
        }
        // Where no way through the circle can use the levels up, how many are left makes no difference.
        let table = match self.in_rounds(circle, held, depth, false)? {
            Some(table) => table,
            None => self
                .in_rounds(circle, held, depth, true)?
                .unwrap_or_default(),
        };
        let table = Arc::new(table);
        circle.keep(held, Arc::clone(&table));
        Ok(table)
    }
}

impl Looked {
    /// Those of `aside` asked beneath these.
    fn aside_beneath(&self, members: &HashSet<Key>) -> Vec<Key> {
        if self.aside.is_empty() {
            return Vec::new();
        }
        let mut seen = members.clone();
        let mut to_read: Vec<Key> = members.iter().copied().collect();
        while let Some(node) = to_read.pop() {
            let asks = self.asks.get(&node).into_iter().flatten();
            to_read.extend(asks.copied().filter(|to| seen.insert(*to)));
        }
        let beneath = self.aside.iter();
        let mut entries: Vec<Key> = beneath
            .filter(|a| !members.contains(a) && seen.contains(a))
            .map(|a| on_the_stack(*a))
            .collect();
        entries.sort_unstable();
        entries.dedup();
        entries
    }
}

/// Of all that is asked from `first` on, the groups in which each asks about every other, by Kosaraju's two walks: one
/// that sets them in the order they are done with, and one back from the last of them. One that asks about nothing that
/// asks about it is in no group.
fn that_ask_each_other(first: Key, asks: &HashMap<Key, Vec<Key>>) -> Vec<HashSet<Key>> {
    let of = |node: Key| asks.get(&node).map_or(&[][..], Vec::as_slice);
    let mut asked_by: HashMap<Key, Vec<Key>> = HashMap::new();
    let mut done_with = Vec::new();
    let mut seen = HashSet::from([first]);
    let mut on_the_way = vec![(first, 0)];
    while let Some((node, next)) = on_the_way.pop() {
        let Some(to) = of(node).get(next).copied() else {
            done_with.push(node);
            continue;
        };
        on_the_way.push((node, next + 1));
        asked_by.entry(to).or_default().push(node);
        if seen.insert(to) {
            on_the_way.push((to, 0));
        }
    }
    let mut groups = Vec::new();
    while let Some(last) = done_with.pop() {
        if !seen.remove(&last) {
            continue;
        }
        let mut group = HashSet::from([last]);
        let mut to_read = vec![last];
        while let Some(node) = to_read.pop() {
            let by = asked_by.get(&node).into_iter().flatten().copied();
            to_read.extend(by.filter(|by| seen.remove(by) && group.insert(*by)));
        }
        if group.len() > 1 || of(last).contains(&last) {
            groups.push(group);
        }
    }
    groups
}
