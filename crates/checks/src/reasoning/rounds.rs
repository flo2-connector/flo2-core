//! What the claims of a circle come to, worked out in rounds: each round reads every one of them once, by the evaluator
//! itself, from what the rounds before made of the others, until one changes nothing. Nothing is decided at first.
//!
//! They are gone through twice. A claim can be decided too soon, by a rule that what is decided later turns, and what
//! follows from it can come to hold it up: each then rests on the other, and nothing on the ground. The first time finds
//! what everything comes to. The second time a claim waits wherever such a rule was given something that is not decided
//! yet and will be ([`super::watch`]). What comes to the same again was made from the ground up; the rest is left open,
//! and the rounds begin again with that known.
//!
//! The bound of 64 levels stays what it is. Where no way through the circle can use the levels up, all rounds are read
//! with as many as there are. Where one could, a round is read with as many levels as its number, and asks for what the
//! others came to with one less, as a walk does: what a claim comes to then is told with the levels it takes.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use super::circles::{Asks, Circle};
use super::lines::Condition;
use super::memo::{Key, Stack, Tracker, on_the_stack};
use super::reading::Read;
use super::rules::Truth;
use super::truth::Evaluation;
use super::watch::{Open, Watch};
use crate::check::ChecksError;
use crate::gaps::delivery::Standing;

/// What a claim comes to, as far as anything above it is decided by it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Comes {
    /// Unknown, and as an objection it stands.
    Unknown,
    /// Unknown, and as an objection it no longer counts: what it was derived under is refuted.
    Undone,
    /// `undone` where it is a step that was defeated and rests on a refuted supposition too, which what rests on the step
    /// is told.
    Fails {
        undone: bool,
    },
    Holds(Vec<Condition>),
}

impl Comes {
    fn of(read: &Read) -> Self {
        let undone = !read.refuted_under.is_empty();
        match read.truth {
            Truth::Holds => Comes::Holds(read.lines.clone()),
            Truth::Fails => Comes::Fails { undone },
            Truth::Unknown if undone => Comes::Undone,
            Truth::Unknown => Comes::Unknown,
        }
    }

    /// What it comes to, as one of the things it may come to.
    fn may_be(&self) -> Open {
        Open {
            holds: matches!(self, Comes::Holds(_)),
            fails: matches!(self, Comes::Fails { .. }),
            undone: matches!(self, Comes::Undone | Comes::Fails { undone: true }),
        }
    }

    fn read(&self) -> Read {
        let refuted = || [String::new()].into();
        match self {
            Comes::Unknown => Read::unknown(""),
            Comes::Undone => Read::unknown("").under_refuted(refuted()),
            Comes::Fails { undone: false } => Read::plain(Truth::Fails, ""),
            Comes::Fails { undone: true } => Read::plain(Truth::Fails, "").under_refuted(refuted()),
            Comes::Holds(lines) => Read::with_lines(Truth::Holds, "", lines.clone(), false),
        }
    }
}

/// One claim of the circle as the rounds left it.
#[derive(Debug, Clone)]
pub(super) struct Settled {
    comes: Comes,
    /// The round that decided it, and so the levels it takes.
    round: usize,
    /// The entries it was made from, in order.
    made_from: Vec<Key>,
    /// All that any line beneath it holds under; none when that is not known.
    widest: Option<Condition>,
    /// It is decided, and something beneath it rests on a refuted supposition ([`Watch::may_be_undone`]).
    may_be_undone: bool,
}

impl Settled {
    pub(super) fn made_from(&self) -> &[Key] {
        &self.made_from
    }

    pub(super) fn read(&self) -> Read {
        self.comes.read()
    }
}

/// For how many levels what the rounds found is right.
#[derive(Debug, Clone, Copy)]
enum Levels {
    /// For this many and more, which no way through the circle uses up.
    From(usize),
    /// For each number up to this one, a claim being decided from as many levels as the round that decided it; and for
    /// every number when the rounds came to an end.
    Each { up_to: usize, ended: bool },
}

impl Default for Levels {
    fn default() -> Self {
        Levels::Each {
            up_to: 0,
            ended: false,
        }
    }
}

/// What the claims of a circle come to with some of it held at unknown.
#[derive(Debug, Default)]
pub(super) struct Table {
    settled: HashMap<Key, Settled>,
    levels: Levels,
}

impl Table {
    pub(super) fn answers_at(&self, depth: usize) -> bool {
        match self.levels {
            Levels::From(needed) => needed <= depth,
            Levels::Each { up_to, ended } => ended || depth <= up_to,
        }
    }

    /// The claim as it was settled; none when it was left open.
    pub(super) fn settled(&self, node: Key) -> Option<&Settled> {
        self.settled.get(&node)
    }

    /// Whether it is decided with this many levels left, and not unknown.
    pub(super) fn decides(&self, of: &Settled, depth: usize) -> bool {
        of.comes != Comes::Unknown
            && match self.levels {
                Levels::From(_) => true,
                Levels::Each { .. } => of.round <= depth,
            }
    }

    /// Tell the reading under way how many levels its answer took.
    pub(super) fn tell_levels(&self, of: &Settled, depth: usize, track: &mut Tracker) {
        match self.levels {
            Levels::From(needed) => track.needs_levels(depth, needed),
            Levels::Each { ended, .. } => {
                if !ended {
                    // With more levels than the rounds went to, it can come to something else.
                    track.is_cut_short();
                } else if self.decides(of, depth) {
                    track.needs_levels(depth, of.round);
                } else if of.comes != Comes::Unknown {
                    track.is_cut_short();
                }
            }
        }
    }
}

/// What the evaluator is at when it does not walk: finding what a record asks about, or reading one in a round.
pub(super) enum Round {
    Asking(Box<Asking>),
    Reading(Box<Reading>),
}

/// Every ask is told the same, and written down.
pub(super) struct Asking {
    told: Truth,
    /// The record asked about and the steps being read on the way.
    pub(super) within: Vec<Key>,
    pub(super) asks: Asks,
}

/// A round under way.
pub(super) struct Reading {
    pub(super) circle: Arc<Circle>,
    settled: HashMap<Key, Settled>,
    /// What the rounds came to when they were gone through before.
    before: Option<HashMap<Key, Settled>>,
    open: HashMap<Key, Open>,
    /// Whether each round is read with as many levels as its number, or all with the same.
    each_level: bool,
    /// The levels the record under way was asked with, and the most that one ask of the circle was below them.
    depth: usize,
    step_down: usize,
    /// What lies outside the circle comes to by the levels it was asked with, and what goes back on it with more.
    outside: HashMap<Key, BTreeMap<usize, Comes>>,
    wavering: HashSet<Key>,
    pub(super) watch: Watch,
}

impl Reading {
    /// What the round before made of one of the circle; none for a record outside it.
    fn answer(&mut self, node: Key, depth: usize, track: &Tracker) -> Option<Read> {
        if !self.circle.is_of_it(node) {
            return track.holds(on_the_stack(node)).then(|| Read::unknown(""));
        }
        self.watch.of_the_circle = true;
        self.step_down = self.step_down.max(self.depth - depth);
        if track.holds(on_the_stack(node)) {
            return Some(Read::unknown(""));
        }
        if let Some(open) = self.open.get(&node) {
            self.watch.open = self.watch.open.or(*open);
            self.watch.widest = None;
            return Some(Read::unknown(""));
        }
        let Some(settled) = self.settled.get(&node) else {
            return Some(Read::unknown(""));
        };
        match &settled.widest {
            Some(widest) => self.watch.holds_under(std::slice::from_ref(widest)),
            None => self.watch.widest = None,
        }
        if settled.comes == Comes::Unknown || (self.each_level && settled.round > depth) {
            if let Some(later) = self.before.as_ref().and_then(|before| before.get(&node)) {
                self.watch.later = self.watch.later.or(later.comes.may_be());
            }
            return Some(Read::unknown(""));
        }
        self.watch.may_be_undone |= settled.may_be_undone;
        self.watch.made_from.extend(&settled.made_from);
        self.watch.made_from.push(on_the_stack(node));
        Some(settled.read())
    }

    /// Whether what this one outside the circle comes to was not known yet with fewer levels.
    pub(super) fn is_known_by_its_levels(&self, node: Key) -> bool {
        let by_level = self.outside.get(&node);
        by_level.is_some_and(|by| by.values().any(|comes| *comes == Comes::Unknown))
    }

    /// What was read outside the circle, which is the same whatever of the circle is on the stack.
    fn was_told(&mut self, node: Key, depth: usize, read: &Read, foreseen: bool) {
        self.watch.holds_under(&read.lines);
        if self.circle.has(on_the_stack(node)) {
            // The same record is of the circle by another reading of it, so it can be on the stack.
            self.watch.made_from.push(on_the_stack(node));
        }
        if self.each_level && !self.wavering.contains(&node) {
            let by_level = self.outside.entry(node).or_default();
            by_level.insert(depth, Comes::of(read));
            let mut decided = by_level.values().skip_while(|c| **c == Comes::Unknown);
            let first = decided.next();
            if decided.any(|c| Some(c) != first) {
                self.wavering.insert(node);
            }
        }
        if self.wavering.contains(&node) || !foreseen {
            self.watch.open = Open::ANYTHING;
            self.watch.widest = None;
        }
    }
}

/// One record read in a round.
struct Worked {
    comes: Comes,
    watch: Watch,
    /// The levels it took outside the circle, and whether they were too few.
    levels: usize,
    cut_short: bool,
}

impl<'r, 'a> Evaluation<'r, 'a> {
    /// Another evaluation of the same question, with nothing on its stack.
    fn beside(&self, round: Round) -> Self {
        let tables = Arc::clone(self.track.shared());
        let mut other = Evaluation::with(self.of, self.lost, tables);
        other.round = Some(round);
        other
    }

    /// Everything the record asks about when it is read: what it asks when all it is told is unknown, and when all of it
    /// holds. No rule asks more when it is told anything between.
    pub(super) fn what_it_asks(
        &self,
        node: Key,
        id: &str,
        depth: usize,
    ) -> Result<Asks, ChecksError> {
        let mut asks = Asks::default();
        for told in [Truth::Unknown, Truth::Holds] {
            let mut asking = self.beside(Round::Asking(Box::new(Asking {
                told,
                within: vec![node],
                asks,
            })));
            asking.work_out(node, id, depth)?;
            asks = match asking.round {
                Some(Round::Asking(asked)) => asked.asks,
                _ => Asks::default(),
            };
        }
        asks.links.sort_unstable();
        asks.links.dedup();
        asks.nodes.sort_unstable();
        asks.nodes.dedup();
        Ok(asks)
    }

    /// Read the record itself, and not what is kept of it.
    fn work_out(&mut self, node: Key, id: &str, depth: usize) -> Result<Read, ChecksError> {
        let entry = on_the_stack(node);
        self.track.push(entry);
        let read = if node == self.key(id, Stack::Derivation) {
            self.derived(id, depth)?
        } else if node == self.key(id, Stack::Delivery) {
            let standing = self.standing_by_its_steps(id, depth)?;
            self.is_delivered_or_not();
            as_a_read(&standing)
        } else {
            self.worked_out(id, depth)?
        };
        self.track.pop(entry);
        Ok(read)
    }

    /// The answer to an ask that is made in a round, or while what a record asks about is found; none where the record
    /// lies outside the circle and is to be read as ever.
    pub(super) fn answer_in_a_round(&mut self, node: Key, id: &str, depth: usize) -> Option<Read> {
        match self.round.as_mut()? {
            Round::Asking(asking) => {
                let from = asking.within.last().copied().unwrap_or(node);
                asking.asks.links.push((from, node));
                asking.asks.nodes.push((node, id.to_string()));
                Some(match asking.told {
                    Truth::Holds => Read::plain(Truth::Holds, ""),
                    _ => Read::unknown(""),
                })
            }
            Round::Reading(reading) => reading.answer(node, depth, &self.track),
        }
    }

    /// Read a record outside the circle as ever, while a round is under way.
    pub(super) fn ask_outside<T>(
        &mut self,
        node: Key,
        depth: usize,
        ask: impl FnOnce(&mut Self) -> Result<T, ChecksError>,
        as_read: impl FnOnce(&T) -> Read,
    ) -> Result<T, ChecksError> {
        let round = self.round.take();
        let answer = ask(self);
        self.round = round;
        let answer = answer?;
        let foreseen = self.track.shared().circles.knows(node);
        if let Some(Round::Reading(reading)) = &mut self.round {
            reading.was_told(node, depth, &as_read(&answer), foreseen);
        }
        Ok(answer)
    }

    /// Go over the circle in rounds, with these of it held at unknown. With `each_level` a round is read with as many
    /// levels as its number, up to `depth`; without, every one with `depth`, and there is no answer when a way through
    /// the circle could use those up.
    pub(super) fn in_rounds(
        &self,
        circle: &Arc<Circle>,
        held: &[Key],
        depth: usize,
        each_level: bool,
    ) -> Result<Option<Table>, ChecksError> {
        let mut nodes: Vec<&(Key, String)> = circle
            .nodes
            .iter()
            .filter(|(node, _)| held.binary_search(&on_the_stack(*node)).is_err())
            .collect();
        // A need asks for its own delivery with no level between, so that is read first.
        nodes.sort_by_key(|(node, _)| *node & 3 != Stack::Delivery as u32);
        let mut rounds = Rounds {
            nodes,
            by: self.beside(Round::Reading(Box::new(Reading {
                circle: Arc::clone(circle),
                settled: HashMap::new(),
                before: None,
                open: HashMap::new(),
                each_level,
                depth,
                step_down: 1,
                outside: HashMap::new(),
                wavering: HashSet::new(),
                watch: Watch::default(),
            }))),
            depth,
            each_level,
        };
        for entry in held {
            if self.track.begun_at() == Some(*entry) {
                rounds.by.track.begin_at(*entry);
            } else {
                rounds.by.track.push(*entry);
            }
        }
        loop {
            match rounds.go()? {
                Went::Again => {}
                Went::TooFew => return Ok(None),
                Went::Through(_) if rounds.reading()?.before.is_none() => {
                    let reading = rounds.reading()?;
                    reading.before = Some(std::mem::take(&mut reading.settled));
                }
                Went::Through(_) if rounds.comes_to_less()? => {}
                Went::Through(levels) => {
                    let Some(Round::Reading(reading)) = rounds.by.round else {
                        return Ok(None);
                    };
                    let Reading {
                        mut settled, open, ..
                    } = *reading;
                    settled.retain(|node, _| !open.contains_key(node));
                    return Ok(Some(Table { settled, levels }));
                }
            }
        }
    }
}

/// How going over a circle ended.
enum Went {
    /// More of it is open than was thought: it begins again.
    Again,
    /// A way through it may use up the levels.
    TooFew,
    Through(Levels),
}

/// Going over a circle.
struct Rounds<'c, 'r, 'a> {
    nodes: Vec<&'c (Key, String)>,
    by: Evaluation<'r, 'a>,
    depth: usize,
    each_level: bool,
}

impl Rounds<'_, '_, '_> {
    fn reading(&mut self) -> Result<&mut Reading, ChecksError> {
        match &mut self.by.round {
            Some(Round::Reading(reading)) => Ok(reading),
            // The evaluator puts a round back whatever it read meanwhile.
            _ => Err(ChecksError::Stopped),
        }
    }

    /// Read one record of the circle in the round under way.
    fn work_out(&mut self, node: Key, id: &str, depth: usize) -> Result<Worked, ChecksError> {
        let reading = self.reading()?;
        reading.watch = Watch::default();
        reading.depth = depth;
        self.by.track.begin_apart(depth);
        let read = self.by.work_out(node, id, depth)?;
        let (levels, cut_short) = self.by.track.end_apart(depth);
        let mut watch = std::mem::take(&mut self.reading()?.watch);
        watch.holds_under(&read.lines);
        watch.open.undone |= read.truth == Truth::Unknown && watch.is_undone_with_more_held();
        Ok(Worked {
            comes: Comes::of(&read),
            watch,
            levels,
            cut_short,
        })
    }

    /// Whether the second time through came to less than the first, and then what it did not come to is open and it
    /// begins again.
    fn comes_to_less(&mut self) -> Result<bool, ChecksError> {
        let each_level = self.each_level;
        let reading = self.reading()?;
        let before = reading.before.take().unwrap_or_default();
        let mut less = false;
        for (node, was) in &before {
            let same = reading.settled.get(node).is_some_and(|now| {
                now.comes == was.comes && (!each_level || now.round == was.round)
            });
            if !same && !reading.open.contains_key(node) {
                reading.open.insert(*node, Open::ANYTHING);
                less = true;
            }
        }
        if !less {
            reading.before = Some(before);
        }
        Ok(less)
    }

    /// Go through the rounds, from nothing decided until one changes nothing.
    fn go(&mut self) -> Result<Went, ChecksError> {
        let begun: HashMap<Key, Settled> = self
            .nodes
            .iter()
            .map(|(node, _)| {
                let nothing = Settled {
                    comes: Comes::Unknown,
                    round: 0,
                    made_from: Vec::new(),
                    widest: Some(Condition::default()),
                    may_be_undone: false,
                };
                (*node, nothing)
            })
            .collect();
        let reading = self.reading()?;
        reading.settled = begun;
        let mut last_decided = 0;
        for round in 1.. {
            let depth = if self.each_level { round } else { self.depth };
            let mut opened: Vec<(Key, Open)> = Vec::new();
            let (mut changed, mut levels, mut cut_short) = (false, 0, false);
            for at in 0..self.nodes.len() {
                let (node, id) = self.nodes[at];
                let worked = self.work_out(*node, id, depth)?;
                levels = levels.max(worked.levels);
                cut_short |= worked.cut_short;
                let Worked { comes, watch, .. } = worked;
                let reading = self.reading()?;
                let is_open = reading.open.contains_key(node);
                // Each sees at once what those before it came to: a round may go further so, and no less far.
                let Some(was) = reading.settled.get_mut(node) else {
                    continue;
                };
                if is_open || !watch.open.is_settled() {
                    // An open one may come to what it does with any number of levels.
                    opened.push((*node, watch.open.or(comes.may_be())));
                } else if comes != Comes::Unknown && watch.made_from.contains(&on_the_stack(*node))
                {
                    // A contradiction as a premise was made from the claim it is, or the claim from it: a walk that is at
                    // the one does not come to the other.
                    opened.push((*node, Open::ANYTHING));
                } else if was.comes != Comes::Unknown && comes != was.comes {
                    // What was decided is taken back, so a rule it is made by did not keep the order.
                    opened.push((*node, Open::ANYTHING));
                    changed = true;
                } else if was.comes == Comes::Unknown && comes != Comes::Unknown && !watch.waits {
                    was.comes = comes;
                    was.round = round;
                    was.made_from = watch.made_from;
                    was.made_from.sort_unstable();
                    was.made_from.dedup();
                    last_decided = round;
                    changed = true;
                }
                let may_be_undone = watch.refuted || watch.may_be_undone;
                if may_be_undone
                    && !was.may_be_undone
                    && was.comes != Comes::Unknown
                    && !was.made_from.is_empty()
                {
                    was.may_be_undone = true;
                    changed = true;
                }
                let wider = match (&was.widest, &watch.widest) {
                    (Some(was), Some(now)) => Some(was.clone().and(now)),
                    _ => None,
                };
                if wider != was.widest {
                    was.widest = wider;
                    changed = true;
                }
            }
            let each_level = self.each_level;
            let reading = self.reading()?;
            let taken_back = opened.iter().any(|(_, open)| *open == Open::ANYTHING);
            // With no end to the levels only the last round counts: each before it had less to go by.
            let counts = each_level || !changed || taken_back;
            let mut more = false;
            for (node, open) in opened.into_iter().filter(|_| counts) {
                let known = reading.open.entry(node).or_default();
                more |= known.or(open) != *known;
                *known = known.or(open);
            }
            if more {
                reading.before = None;
                return Ok(Went::Again);
            }
            let step_down = reading.step_down;
            if self.each_level {
                if !changed && !cut_short && last_decided + step_down <= round {
                    return Ok(Went::Through(Levels::Each {
                        up_to: round,
                        ended: true,
                    }));
                }
                if round == self.depth {
                    return Ok(Went::Through(Levels::Each {
                        up_to: round,
                        ended: false,
                    }));
                }
            } else if cut_short {
                return Ok(Went::TooFew);
            } else if !changed {
                let needed = step_down * self.nodes.len() + levels + 1;
                return Ok(if needed <= self.depth {
                    Went::Through(Levels::From(needed))
                } else {
                    Went::TooFew
                });
            }
        }
        Ok(Went::TooFew)
    }
}

/// A requirement's delivery as what a claim comes to: it holds when it is delivered.
pub(super) fn as_a_read(standing: &Standing) -> Read {
    match standing {
        Standing::Delivered(_) => Read::plain(Truth::Holds, ""),
        _ => Read::unknown(""),
    }
}

/// The delivery a claim's reading in a round stands for.
pub(super) fn as_a_standing(read: &Read) -> Standing {
    match read.truth {
        Truth::Holds => Standing::Delivered(Vec::new()),
        _ => Standing::Not,
    }
}
