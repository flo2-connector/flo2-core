//! A reading kept with what it depends on, so that a circle is worked out once for each way into it.
//!
//! A claim met again while it is itself being read has no verdict, so what a claim reads can depend on which claims
//! and steps are being read when it is asked. A reading is kept with exactly that: the entries of the stack it was cut
//! on (`on`), and every entry it asked about and found off the stack (`off`). It is handed back only where the stack
//! agrees on each of them, which is when working it out again would take the same path. Without this a circle is read
//! again for every path that leads to it, which grows exponentially with the chain above it.
//!
//! How deep a reading reached is kept too, and it is handed back only where the levels left would have reached as far.
//! One that met the bound on depth holds for the levels it was asked with alone, and is handed back for those only. How
//! far beneath it the bound was met does not say what it reads one level nearer or further, so no other ask may have
//! it: in a chain longer than the bound each claim is worked out over the levels beneath it again. That walk costs no
//! reads of the design, since [`super::links::Reasoning`] keeps the links and the records it has read. Such a reading
//! is shared where it answers the question that was asked, since every question starts with the same levels, and else
//! stays with its own evaluation: nobody else comes to it with the same levels left.
//!
//! Where a circle has many ways round, one reading can be kept for each set of its claims on the stack. Such a circle is
//! worked out in rounds instead ([`super::circles`]), and what is still walked in it is found again by that set.
//!
//! Drawn from reflow2 0.105.0's `inference_memo.rs` (`Shared`, `Kept`, `Frame`, `Stacks::agree`, `Tracker`,
//! `VARIANTS_CAP`). What differs: reflow2 shares its readings through a value of the thread for as long as a report
//! runs, keyed by the graph's address; here they are kept with the view for its commit and can be asked from several
//! threads. reflow2 answers a reading kept at one depth to an ask at another, so past the bound its answer can depend
//! on what was asked first; here it cannot, which is the third named difference of this unit. And how delivery reads, and
//! what a contradiction is derived under, are kept by the same rule, since each is part of the same circles.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use super::circles::Circles;
use super::reading::Read;
use crate::gaps::delivery::Standing;

/// What is being read, as the stack holds it: the id's number and which reading of it.
pub(super) type Key = u32;

/// Which reading of a record is on the stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stack {
    /// Its truth as a claim.
    Claim = 0,
    /// Its verdict as a step.
    Step = 1,
    /// Whether it is delivered.
    Delivery = 2,
    /// What a contradiction shows as a premise. On the stack it is the claim itself; this number is its own only where
    /// the two are read side by side ([`super::rounds`]).
    Derivation = 3,
}

/// The entry the stack holds while this one is read.
pub(super) fn on_the_stack(node: Key) -> Key {
    if node & 3 == Stack::Derivation as u32 {
        node & !3
    } else {
        node
    }
}

/// How many readings of one record are looked through for one that agrees with the stack.
const VARIANTS_CAP: usize = 16;

/// How many readings of the records of circles are found again by the stack itself, for one kind of reading. It bounds
/// the room they take, and no answer: past it one is worked out again.
const BY_STACK_CAP: usize = 32_768;

/// One reading, with what it depends on.
#[derive(Debug)]
pub(super) struct Kept<T> {
    pub(super) value: T,
    /// The entries it was cut on: each must be on the stack again.
    on: Box<[Key]>,
    /// The entries it found off the stack, in order: none may be on it.
    off: Box<[Key]>,
    /// How many levels must be left for it to be read so.
    reach: Reach,
}

/// How deep a reading went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reach {
    /// It needs this many levels, and with as many or more it reads the same.
    Levels(usize),
    /// It met the bound: it holds for this many levels left and no other.
    CutShortAt(usize),
}

impl Reach {
    fn answers_at(self, depth: usize) -> bool {
        match self {
            Reach::Levels(needed) => needed <= depth,
            Reach::CutShortAt(at) => at == depth,
        }
    }
}

/// The entries of a circle that are on the stack, in order.
pub(super) type Held = Box<[Key]>;

/// The kept readings of one kind.
pub(super) type Table<T> = Mutex<Readings<T>>;

/// The readings of one kind, by what each depends on, and those of a circle by the entries of it on the stack too: a
/// record of a circle can read otherwise for each set of them, and is then found without looking through the others.
#[derive(Debug)]
pub(super) struct Readings<T> {
    variants: HashMap<Key, Vec<Arc<Kept<T>>>>,
    by_stack: HashMap<(Key, Held), Arc<Kept<T>>>,
}

impl<T> Default for Readings<T> {
    fn default() -> Self {
        Self {
            variants: HashMap::new(),
            by_stack: HashMap::new(),
        }
    }
}

/// The kept readings of each kind, for one set of records counted as lost.
#[derive(Debug, Default)]
pub(super) struct Tables {
    /// What each claim reads.
    pub(super) claims: Table<Read>,
    /// What each contradiction reads as a premise.
    pub(super) derivations: Table<Read>,
    /// How each requirement stands, the steps that conclude it read too.
    pub(super) deliveries: Table<Standing>,
    /// The circles met.
    pub(super) circles: Circles,
}

/// What is kept for a whole view: the readings with nothing lost, the numbers of the ids, and which steps discharge each
/// record that some step does.
#[derive(Debug, Default)]
pub(super) struct Known {
    numbers: Mutex<HashMap<String, u32>>,
    pub(super) tables: Arc<Tables>,
    pub(super) discharged: OnceLock<BTreeMap<String, Vec<String>>>,
    pub(super) whole: super::whole::Whole,
}

impl Known {
    pub(super) fn key(&self, id: &str, stack: Stack) -> Key {
        let mut numbers = lock(&self.numbers);
        let number = match numbers.get(id) {
            Some(n) => *n,
            None => {
                let n = numbers.len() as u32;
                numbers.insert(id.to_string(), n);
                n
            }
        };
        number << 2 | stack as u32
    }
}

/// What one reading under way has asked about.
#[derive(Debug)]
struct Frame {
    /// The entries it found on the stack, and those it found off it, as they came.
    on: Vec<Key>,
    off: Vec<Key>,
    /// The fewest levels left anywhere beneath it.
    lowest: usize,
    /// It met the bound on depth.
    cut_short: bool,
}

impl Frame {
    fn at(depth: usize) -> Self {
        Self {
            on: Vec::new(),
            off: Vec::new(),
            lowest: depth + 1,
            cut_short: false,
        }
    }
}

/// The stack of one evaluation, and what each reading on it has asked about.
#[derive(Debug)]
pub(super) struct Tracker {
    stack: HashSet<Key>,
    frames: Vec<Frame>,
    /// The readings with this evaluation's records lost that no bound cut short.
    shared: Arc<Tables>,
    /// Those that met the bound, for this evaluation alone.
    own: Tables,
    /// What the whole question is about, when it is on the stack without being read itself.
    begun_at: Option<Key>,
    /// It keeps nothing: the rule itself, for the tests to hold what is kept to.
    #[cfg(test)]
    pub(super) forgets: bool,
}

impl Tracker {
    pub(super) fn new(shared: Arc<Tables>) -> Self {
        Self {
            stack: HashSet::new(),
            frames: vec![Frame::at(usize::MAX - 1)],
            shared,
            own: Tables::default(),
            begun_at: None,
            #[cfg(test)]
            forgets: false,
        }
    }

    /// What is kept for every evaluation with the same records lost.
    pub(super) fn shared(&self) -> &Arc<Tables> {
        &self.shared
    }

    /// Ask what a record is made from or what stands against it, without reading the record.
    pub(super) fn begin_at(&mut self, key: Key) {
        self.push(key);
        self.begun_at = Some(key);
    }

    pub(super) fn begun_at(&self) -> Option<Key> {
        self.begun_at
    }

    /// Whether the entry is on the stack, where the reading under way does not depend on the answer.
    pub(super) fn holds(&self, key: Key) -> bool {
        self.stack.contains(&key)
    }

    /// The reading under way depends on these being on the stack, and on these being off it.
    pub(super) fn depends(&mut self, on: &[Key], off: &[Key]) {
        let top = self.top();
        top.on.extend(on);
        top.off.extend(off);
    }

    /// It was answered with `depth` levels left, and would be with no fewer than `needed`.
    pub(super) fn needs_levels(&mut self, depth: usize, needed: usize) {
        let top = self.top();
        top.lowest = top.lowest.min(depth + 1 - needed);
    }

    /// It was answered for just as many levels as are left.
    pub(super) fn is_cut_short(&mut self) {
        self.top().cut_short = true;
    }

    /// Read something whose dependence on the stack is nobody's: only how many levels it took is told, and whether it
    /// met the bound.
    pub(super) fn begin_apart(&mut self, depth: usize) {
        self.frames.push(Frame::at(depth));
    }

    /// End it.
    pub(super) fn end_apart(&mut self, depth: usize) -> (usize, bool) {
        let frame = self.frames.pop();
        frame.map_or((0, true), |f| (depth + 1 - f.lowest, f.cut_short))
    }

    fn top(&mut self) -> &mut Frame {
        let last = self.frames.len() - 1;
        &mut self.frames[last]
    }

    /// Whether the entry is on the stack; the reading under way depends on the answer.
    pub(super) fn is_on(&mut self, key: Key) -> bool {
        let on = self.stack.contains(&key);
        if on {
            self.top().on.push(key);
        } else {
            self.top().off.push(key);
        }
        on
    }

    /// Put an entry on the stack, with no reading kept for it.
    pub(super) fn push(&mut self, key: Key) {
        self.stack.insert(key);
    }

    /// Take it off again.
    pub(super) fn pop(&mut self, key: Key) {
        self.stack.remove(&key);
    }

    /// Whether any level is left. The reading under way reached this deep, and with none left it was cut short.
    pub(super) fn reaches(&mut self, depth: usize) -> bool {
        let top = self.top();
        if depth == 0 {
            top.cut_short = true;
        } else {
            top.lowest = top.lowest.min(depth);
        }
        depth > 0
    }

    /// The reading under way asked another evaluation, of the design as it stands: how deep that one reached counts for
    /// it too, and nothing of either stack does for the other.
    pub(super) fn also_reached(&mut self, other: &Tracker) {
        let (lowest, cut_short) = (other.frames[0].lowest, other.frames[0].cut_short);
        let top = self.top();
        top.lowest = top.lowest.min(lowest);
        top.cut_short |= cut_short;
    }

    /// A reading of `key` kept from before that reads the same with the stack as it is and `depth` levels left.
    pub(super) fn recall<T: Clone>(
        &mut self,
        key: Key,
        depth: usize,
        table: fn(&Tables) -> &Table<T>,
    ) -> Option<T> {
        #[cfg(test)]
        if self.forgets {
            return None;
        }
        let answers = |kept: &&Arc<Kept<T>>| kept.reach.answers_at(depth) && self.agrees(kept);
        let mut stack = None;
        let found = [&*self.shared, &self.own].into_iter().find_map(|tables| {
            let kept = lock(table(tables));
            let variants = kept.variants.get(&key)?;
            if let Some(found) = variants.iter().find(answers) {
                return Some(Arc::clone(found));
            }
            if kept.by_stack.is_empty() {
                return None;
            }
            let stack = stack.get_or_insert_with(|| self.of_its_circle(key));
            let found = kept.by_stack.get(&(key, stack.clone()?))?;
            answers(&found).then(|| Arc::clone(found))
        })?;
        self.took(&found, depth);
        Some(found.value.clone())
    }

    /// The entries of the circle `key` lies in that are on the stack, in order; none when no circle of it is known.
    fn of_its_circle(&self, key: Key) -> Option<Held> {
        let circle = self.shared.circles.of(key)?;
        let mut on: Vec<Key> = self.stack.iter().copied().collect();
        on.retain(|k| circle.has(*k));
        on.sort_unstable();
        Some(on.into())
    }

    /// How many readings of `key` are kept that would answer with `depth` levels left, and do not for the stack alone.
    /// There is none but for a circle.
    pub(super) fn disagreeing<T>(
        &self,
        key: Key,
        depth: usize,
        table: fn(&Tables) -> &Table<T>,
    ) -> usize {
        let of = |tables: &Tables| {
            let kept = lock(table(tables));
            let variants = kept.variants.get(&key).into_iter().flatten();
            variants
                .filter(|kept| kept.reach.answers_at(depth) && !self.agrees(kept))
                .count()
        };
        of(&self.shared) + of(&self.own)
    }

    /// Whether every entry the reading was cut on is on the stack, and none it found off the stack is on it.
    fn agrees<T>(&self, kept: &Kept<T>) -> bool {
        kept.on.iter().all(|k| self.stack.contains(k))
            && !self.stack.iter().any(|k| kept.off.binary_search(k).is_ok())
    }

    /// The reading under way took this one, asked with `depth` levels left: it depends on all that this one did.
    fn took<T>(&mut self, kept: &Kept<T>, depth: usize) {
        let top = self.top();
        top.on.extend(kept.on.iter().copied());
        top.off.extend(kept.off.iter().copied());
        match kept.reach {
            Reach::Levels(needed) => top.lowest = top.lowest.min(depth + 1 - needed),
            Reach::CutShortAt(_) => top.cut_short = true,
        }
    }

    /// Begin the reading of `key`: it is on the stack until [`Self::close`].
    pub(super) fn open(&mut self, key: Key, depth: usize) {
        self.stack.insert(key);
        self.frames.push(Frame::at(depth));
    }

    /// End it, and keep what it read with what it depended on.
    pub(super) fn close<T: Clone>(
        &mut self,
        key: Key,
        depth: usize,
        value: &T,
        table: fn(&Tables) -> &Table<T>,
    ) {
        self.stack.remove(&key);
        let Some(frame) = self.frames.pop() else {
            return;
        };
        let (mut on, mut off) = (frame.on, frame.off);
        on.retain(|k| self.stack.contains(k));
        for entries in [&mut on, &mut off] {
            entries.sort_unstable();
            entries.dedup();
        }
        let kept = Arc::new(Kept {
            value: value.clone(),
            on: on.into(),
            off: off.into(),
            reach: if frame.cut_short {
                Reach::CutShortAt(depth)
            } else {
                Reach::Levels(depth + 1 - frame.lowest)
            },
        });
        self.took(&kept, depth);
        let is_the_question = self.frames.len() == 1 && self.stack.is_empty();
        let tables = if frame.cut_short && !is_the_question {
            &self.own
        } else {
            &*self.shared
        };
        #[cfg(test)]
        if self.forgets {
            return;
        }
        let of_its_circle = self.of_its_circle(key);
        let mut table = lock(table(tables));
        let variants = table.variants.entry(key).or_default();
        if variants.len() < VARIANTS_CAP {
            variants.push(kept);
        } else if let Some(stack) = of_its_circle
            && table.by_stack.len() < BY_STACK_CAP
        {
            table.by_stack.insert((key, stack), kept);
        }
    }
}

/// The table, whatever a reading that failed under it left: each holds whole readings only.
pub(super) fn lock<T>(of: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn splits(tables: &Tables) -> &Table<Standing> {
        &tables.deliveries
    }

    const NOT: Standing = Standing::Not;

    #[test]
    fn a_reading_cut_on_a_circle_is_handed_back_only_on_the_stack_it_was_cut_on() {
        let mut t = Tracker::new(Arc::default());
        let (above, below) = (4, 8);
        t.open(above, 9);
        t.open(below, 8);
        assert!(t.reaches(8));
        assert!(t.is_on(above), "the circle comes back to the one above");
        t.close(below, 8, &NOT, splits);
        assert!(
            t.recall(below, 8, splits).is_some(),
            "the stack is the same"
        );
        t.close(above, 9, &NOT, splits);
        assert!(
            t.recall(below, 8, splits).is_none(),
            "the one above is no longer being read"
        );
        assert!(
            t.recall(above, 9, splits).is_some(),
            "a whole circle depends on nothing on the stack"
        );
    }

    #[test]
    fn a_reading_that_found_an_entry_off_the_stack_is_not_handed_back_while_it_is_on_it() {
        let mut t = Tracker::new(Arc::default());
        let (claim, asked) = (4, 8);
        t.open(claim, 9);
        assert!(!t.is_on(asked));
        t.close(claim, 9, &NOT, splits);
        assert!(t.recall(claim, 9, splits).is_some());
        t.push(asked);
        assert!(t.recall(claim, 9, splits).is_none());
        t.pop(asked);
        assert!(t.recall(claim, 9, splits).is_some());
    }

    #[test]
    fn a_reading_is_handed_back_only_where_as_many_levels_are_left() {
        let mut t = Tracker::new(Arc::default());
        t.open(4, 9);
        assert!(t.reaches(9) && t.reaches(7), "three levels are read");
        t.close(4, 9, &NOT, splits);
        assert!(t.recall(4, 3, splits).is_some());
        assert!(t.recall(4, 2, splits).is_none());
    }

    #[test]
    fn a_reading_that_met_the_bound_is_kept_for_its_own_depth_and_shared_only_as_a_whole_question()
    {
        let shared: Arc<Tables> = Arc::default();
        let mut t = Tracker::new(Arc::clone(&shared));
        t.open(8, 2);
        t.open(4, 1);
        assert!(t.reaches(1) && !t.reaches(0));
        t.close(4, 1, &NOT, splits);
        assert!(t.recall(4, 1, splits).is_some());
        assert!(t.recall(4, 2, splits).is_none());
        t.close(8, 2, &NOT, splits);
        let mut another = Tracker::new(shared);
        assert!(another.recall(4, 1, splits).is_none());
        assert!(another.recall(8, 2, splits).is_some());
        assert!(another.recall(8, 3, splits).is_none());
    }
}
