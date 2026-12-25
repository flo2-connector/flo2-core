//! What a reading in a round was made from, watched while it is made, as far as it bears on whether the rounds give what
//! a walk gives.
//!
//! There is no second rule here. The evaluator reads a claim of a circle as it reads any, and tells what it met; what is
//! watched is where a rule does not keep the order that the rounds rest on ([`super::circles`]): more known beneath may
//! take back what was decided. Rule by rule:
//!
//! - the rule of a step over its premises keeps the order, whichever it is; so do the case split, the record of the
//!   step's rule, delivery, a check's conditions and a test's assumptions, evidence and citations and bridges, which are
//!   the same whatever the circle comes to, and what is counted as lost;
//! - an objection keeps it. Unknown it contests, which leaves its target unknown; then it refutes, or is answered;
//! - a supposition does not: it holds inside the argument until it reads refuted outside, and then no longer;
//! - a reply that grants an objection keeps it, and which reply is the first to hold is of the words alone. But where the
//!   objection reads answered on its own the target holds until the reply does. So with a ruling on a result;
//! - a ruling on a hypothesis does not: the hypothesis holds under itself until the ruling is in force;
//! - a contradiction read as a premise and the claim it is are one entry of the stack, so neither is settled where it is
//!   made from the other;
//! - a claim derived under a refuted supposition no longer counts as an objection, unless a dispute is what holds it up;
//!   whether it does can go either way where more than the supposition is in the circle;
//! - what a claim holds under is decided with its truth where every line is needed. Where one more line can come in later,
//!   the claim holds and its lines are not settled. That counts where lines are read: in the scope an objection is judged
//!   by, in a delivery, and in a generalization.
//!
//! Where one of these is met with something of the circle that is decided, the claim is left open ([`Open`]), saying what
//! it may still come to, and what is made from it is open too unless it comes to the same whatever that is. A rival with
//! an open claim against it and another that stands is unknown either way, so one open claim does not open the rest.
//!
//! Where one is met with something of the circle that is not decided yet and will be, the claim waits ([`Watch::waits`]).
//! And something outside the circle that an earlier round had too few levels to know counts as something of it.

use graph::Link;

use super::lines::Condition;
use super::memo::{Key, Stack};
use super::objections::counted;
use super::reading::{ObjectionReading, Read, RulingReading};
use super::rounds::Round;
use super::rules::Truth;
use super::truth::Evaluation;
use crate::check::ChecksError;

/// What something may still come to beside unknown, where the rounds do not settle it. Nothing when they do.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Open {
    pub(super) holds: bool,
    pub(super) fails: bool,
    pub(super) undone: bool,
}

impl Open {
    pub(super) const ANYTHING: Open = Open {
        holds: true,
        fails: true,
        undone: true,
    };

    pub(super) fn is_settled(self) -> bool {
        self == Open::default()
    }

    /// As an objection it may read answered.
    pub(super) fn may_be_answered(self) -> bool {
        self.fails || self.undone
    }

    pub(super) fn or(self, other: Open) -> Open {
        Open {
            holds: self.holds || other.holds,
            fails: self.fails || other.fails,
            undone: self.undone || other.undone,
        }
    }
}

/// What a reading was made from, as far as it bears on whether the rounds settle it.
#[derive(Debug, Clone)]
pub(super) struct Watch {
    pub(super) open: Open,
    /// Something of the circle was asked.
    pub(super) of_the_circle: bool,
    /// A supposition taken up beneath it reads refuted.
    pub(super) refuted: bool,
    /// Beneath it something rests on a refuted supposition and is decided all the same, by something of the circle: with
    /// that held, the refuted supposition may be all there is.
    pub(super) may_be_undone: bool,
    /// The entries of the circle that were decided, and those they were made from.
    pub(super) made_from: Vec<Key>,
    /// All that any line beneath it holds under; none when that is not known.
    pub(super) widest: Option<Condition>,
    /// What those of the circle that were told as unknown come to in a later round, when that is known already.
    pub(super) later: Open,
    /// It is made by a rule that what comes later may turn, so it is not decided yet.
    pub(super) waits: bool,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            open: Open::default(),
            of_the_circle: false,
            refuted: false,
            may_be_undone: false,
            made_from: Vec::new(),
            widest: Some(Condition::default()),
            later: Open::default(),
            waits: false,
        }
    }
}

impl Watch {
    pub(super) fn holds_under(&mut self, lines: &[Condition]) {
        if let Some(widest) = self.widest.take() {
            self.widest = Some(lines.iter().fold(widest, Condition::and));
        }
    }

    /// Whether what is unknown by this may rest on a refuted supposition alone once more of the circle is held.
    pub(super) fn is_undone_with_more_held(&self) -> bool {
        (self.refuted && self.of_the_circle) || self.may_be_undone
    }

    fn take_up(&mut self, inner: Watch) {
        self.open = self.open.or(inner.open);
        self.of_the_circle |= inner.of_the_circle;
        self.refuted |= inner.refuted;
        self.may_be_undone |= inner.may_be_undone;
        self.made_from.extend(inner.made_from);
        self.later = self.later.or(inner.later);
        self.waits |= inner.waits;
        match inner.widest {
            Some(more) => self.holds_under(&[more]),
            None => self.widest = None,
        }
    }
}

/// What stands against something in a round.
#[derive(Default)]
struct Against {
    /// One refutes it, or is granted, whatever else the circle comes to but unknown.
    refuted: bool,
    /// That one is of the circle, or refutes it only inside what it holds under.
    by_the_circle: bool,
    /// One may refute it, and is not settled.
    may_refute: bool,
    /// One never reads answered.
    stands: bool,
    /// One is open.
    open: bool,
    /// One refutes it by nothing that what comes later may turn, and is made from this: the least of them.
    for_sure: Option<Vec<Key>>,
    /// One does as far as is known, and what comes later may turn it.
    waits: bool,
}

/// What is known of the scope that objections are judged by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    /// It is this one, or nothing where what it is the scope of is unknown.
    Settled,
    /// It is this one once all it is made from is known, and another before that.
    InTheEnd,
    /// It is any between nothing and the widest.
    Unsettled,
}

/// What an objection is judged by.
struct Judged<'w> {
    scope: Scope,
    beneath: &'w Watch,
    /// What the objection is made from.
    made_from: &'w [Key],
}

impl Against {
    fn is_sure_by(&mut self, made_from: &[Key]) {
        if self
            .for_sure
            .as_ref()
            .is_none_or(|by| by.len() > made_from.len())
        {
            self.for_sure = Some(made_from.to_vec());
        }
    }

    /// What is left open of something that reads `own` by itself, where `of` says what of that is open, and nothing is
    /// sure to refute it.
    fn leaves(&self, own: Truth, of: Open) -> Open {
        Open {
            holds: !self.stands
                && (of.holds || (own == Truth::Holds && (self.open || self.may_refute))),
            fails: of.fails || self.may_refute,
            undone: of.undone,
        }
    }
}

impl Evaluation<'_, '_> {
    fn watch(&mut self) -> Option<&mut Watch> {
        match &mut self.round {
            Some(Round::Reading(reading)) => Some(&mut reading.watch),
            _ => None,
        }
    }

    pub(super) fn is_watched(&self) -> bool {
        matches!(self.round, Some(Round::Reading(_)))
    }

    /// Watch what follows by itself; what was watched so far is handed back. None where nothing is watched.
    fn watch_apart(&mut self) -> Option<Watch> {
        self.watch().map(std::mem::take)
    }

    /// Go on with the watch from before, and hand back what was watched since.
    fn watch_again(&mut self, before: Watch) -> Watch {
        self.watch()
            .map(|watch| std::mem::replace(watch, before))
            .unwrap_or_default()
    }

    /// Whether the claim of this id is of the circle whose round is under way.
    fn is_of_the_circle(&self, id: &str, which: Stack) -> bool {
        match &self.round {
            Some(Round::Reading(reading)) => reading.circle.is_of_it(self.key(id, which)),
            _ => false,
        }
    }

    /// Whether a rule that does not keep the order may turn by what the claim comes to: it is of the circle, or was not
    /// known yet in an earlier round, for want of levels.
    fn comes_in_later(&self, id: &str) -> bool {
        match &self.round {
            Some(Round::Reading(reading)) => {
                let node = self.key(id, Stack::Claim);
                reading.circle.is_of_it(node) || reading.is_known_by_its_levels(node)
            }
            _ => false,
        }
    }

    /// It comes to the same whatever it was made from: an owner's word, a contradiction.
    pub(super) fn is_so_whatever_is_beneath(&mut self) {
        if let Some(watch) = self.watch() {
            *watch = Watch {
                widest: watch.widest.take(),
                ..Watch::default()
            };
        }
    }

    /// It is delivered or it is not: nothing else is asked of what delivers it.
    pub(super) fn is_delivered_or_not(&mut self) {
        if let Some(watch) = self.watch() {
            watch.open.fails = false;
            watch.open.undone = false;
            watch.refuted = false;
            watch.may_be_undone = false;
        }
    }

    /// A check says what its record does once its conditions hold: that it fails, it may be.
    pub(super) fn may_fail_once_it_is_known(&mut self) {
        if let Some(watch) = self.watch() {
            watch.open.fails |= watch.open.holds;
        }
    }

    /// Read something on the way that is weighed by itself, and take up what it was made from.
    pub(super) fn weighed_apart<T>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<T, ChecksError>,
    ) -> Result<T, ChecksError> {
        let before = self.watch_apart();
        let answer = read(self)?;
        if let Some(before) = before {
            let inner = self.watch_again(before);
            if let Some(watch) = self.watch() {
                watch.take_up(inner);
            }
        }
        Ok(answer)
    }

    /// Something beneath it holds under these.
    pub(super) fn holds_under(&mut self, lines: &[Condition]) {
        if let Some(watch) = self.watch() {
            watch.holds_under(lines);
        }
    }

    /// It is made from lines of which any one is enough: where they are not alike and the circle decided one, it may hold
    /// on fewer of them.
    pub(super) fn holds_on_any_of(&mut self, lines: &[&Vec<Condition>], needed: usize) {
        let alike = lines.windows(2).all(|two| two[0] == two[1]);
        if lines.len() > needed
            && !alike
            && let Some(watch) = self.watch()
            && !watch.made_from.is_empty()
        {
            watch.open.holds = true;
        }
    }

    /// What it comes to is read off the lines it holds on, so it waits until there are no more to come.
    pub(super) fn leans_on_its_lines(&mut self) {
        if let Some(watch) = self.watch() {
            watch.waits |= !watch.later.is_settled();
        }
    }

    /// A supposition was asked whether it is refuted outside the argument. It holds inside until it is.
    pub(super) fn supposition_fails(
        &mut self,
        id: &str,
        depth: usize,
    ) -> Result<bool, ChecksError> {
        let before = self.watch_apart();
        let fails = self.comes_to(id, depth)?.truth == Truth::Fails;
        if let Some(before) = before {
            let asked = self.watch_again(before);
            let may_change = asked.open.fails || (fails && self.comes_in_later(id));
            if let Some(watch) = self.watch() {
                watch.waits |= asked.later.fails;
                watch.holds_under(&[Condition::assuming(id)]);
                if may_change {
                    watch.open.holds = true;
                    watch.open.undone = true;
                }
                if fails {
                    watch.made_from.extend(asked.made_from);
                }
            }
        }
        Ok(fails)
    }

    /// The ruling in force that refutes the hypothesis, which holds under itself until one does.
    pub(super) fn ruling_that_refutes(
        &mut self,
        id: &str,
        depth: usize,
    ) -> Result<Option<Box<RulingReading>>, ChecksError> {
        let before = self.watch_apart();
        let ruling = self.ruling_on_hypothesis(id, depth)?;
        if let Some(before) = before {
            let asked = self.watch_again(before);
            let by_the_circle = ruling
                .as_ref()
                .is_some_and(|r| self.comes_in_later(&r.ruling));
            if let Some(watch) = self.watch() {
                watch.waits |= asked.later.holds;
                if asked.open.holds || by_the_circle {
                    watch.open = Open::ANYTHING;
                }
                if ruling.is_some() {
                    watch.made_from.extend(asked.made_from);
                }
            }
        }
        Ok(ruling)
    }

    /// A step of the circle is held at unknown.
    pub(super) fn met_the_circle(&mut self) {
        if let Some(watch) = self.watch() {
            watch.of_the_circle = true;
        }
    }

    /// Begin to read a step on the way: what it is made from is watched by itself.
    pub(super) fn begin_a_step(&mut self, key: Key) -> Option<Watch> {
        if let Some(Round::Asking(asking)) = &mut self.round {
            let from = asking.within.last().copied().unwrap_or(key);
            asking.asks.links.push((from, key));
            asking.within.push(key);
        }
        self.watch_apart()
    }

    /// End it. `decided` when it holds, fails or is undone.
    pub(super) fn end_a_step(&mut self, key: Key, before: Option<Watch>, decided: bool) {
        if let Some(Round::Asking(asking)) = &mut self.round {
            asking.within.pop();
        }
        let Some(before) = before else {
            return;
        };
        let mut step = self.watch_again(before);
        if let Some(Round::Reading(reading)) = &mut self.round {
            if decided && reading.circle.is_of_it(key) {
                step.made_from.push(key);
            }
            reading.watch.take_up(step);
        }
    }

    /// What a step yields is all that is asked of it: whether it fails or is unknown makes no difference.
    pub(super) fn only_what_it_yields<T>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<T, ChecksError>,
    ) -> Result<T, ChecksError> {
        let failed = self.watch().is_some_and(|watch| watch.open.fails);
        let answer = read(self)?;
        if let Some(watch) = self.watch() {
            watch.open.fails = failed;
        }
        Ok(answer)
    }

    /// A supposition taken up beneath what is being read is refuted.
    pub(super) fn rests_on_a_refuted_one(&mut self) {
        if let Some(watch) = self.watch() {
            watch.refuted = true;
        }
    }

    /// The claim's own reading with what stands against it counted, in a round.
    pub(super) fn counted_in_a_round(
        &mut self,
        own: Read,
        id: &str,
        depth: usize,
    ) -> Result<Read, ChecksError> {
        let mut beneath = self.watch_apart().unwrap_or_default();
        beneath.holds_under(&own.lines);
        beneath.open.undone |= own.truth == Truth::Unknown && beneath.is_undone_with_more_held();
        let of = beneath.open;
        let scope = if of.is_settled() {
            Scope::Settled
        } else {
            Scope::Unsettled
        };
        let (objections, against) = self.against(id, depth, &own.lines, scope, &beneath)?;
        let undone = !own.refuted_under.is_empty();
        let open = if own.truth == Truth::Fails && of.is_settled() {
            Open::default()
        } else if against.refuted {
            Open {
                undone: against.by_the_circle && (undone || of.undone),
                ..Open::default()
            }
        } else {
            let mut open = against.leaves(own.truth, of);
            open.undone |= against.may_refute && undone;
            open
        };
        let own_fails = own.truth == Truth::Fails;
        let read = counted(own, &objections);
        // Contested over support that the circle gives: with that held, the refuted supposition may be all there is.
        let mut open = open;
        let may_be_undone = beneath.refuted || beneath.may_be_undone;
        open.undone |=
            may_be_undone && read.truth == Truth::Unknown && !beneath.made_from.is_empty();
        if let Some(watch) = self.watch() {
            watch.waits = against.for_sure.is_none() && (against.waits || beneath.waits);
            watch.later = watch.later.or(beneath.later);
            watch.open = open;
            watch.refuted = false;
            watch.may_be_undone = may_be_undone;
            watch.of_the_circle |= beneath.of_the_circle;
            watch.made_from.extend(beneath.made_from);
            if let (false, Some(by)) = (own_fails, against.for_sure) {
                // Refuted by that one it fails, whatever else there is.
                watch.made_from = by;
            }
            watch.widest = beneath.widest;
        }
        Ok(read)
    }

    /// The objections to a step itself, in a round.
    pub(super) fn against_the_step_in_a_round(
        &mut self,
        id: &str,
        depth: usize,
        verdict: Truth,
        lines: &[Condition],
    ) -> Result<Vec<ObjectionReading>, ChecksError> {
        let mut beneath = self.watch_apart().unwrap_or_default();
        beneath.holds_under(lines);
        let of = beneath.open;
        let scope = match verdict {
            _ if !beneath.of_the_circle => Scope::Settled,
            Truth::Holds if of.is_settled() => Scope::InTheEnd,
            _ => Scope::Unsettled,
        };
        let (objections, against) = self.against(id, depth, lines, scope, &beneath)?;
        let mut open = if against.refuted {
            Open {
                undone: of.undone,
                ..Open::default()
            }
        } else {
            against.leaves(verdict, of)
        };
        if let Some(watch) = self.watch() {
            let of_the_circle = watch.of_the_circle || beneath.of_the_circle;
            let holds = verdict == Truth::Holds && objections.is_empty();
            open.undone |= (beneath.refuted && of_the_circle) || (beneath.may_be_undone && !holds);
            watch.waits = against.for_sure.is_none() && (against.waits || beneath.waits);
            watch.later = watch.later.or(beneath.later);
            watch.open = open;
            watch.refuted = beneath.refuted;
            watch.may_be_undone = beneath.may_be_undone;
            watch.of_the_circle = of_the_circle;
            // Whether a defeated step rests on a refuted supposition as well is told of it, so all it was made from counts.
            let by_that_alone = beneath.made_from.is_empty() && !beneath.refuted && !of.undone;
            watch.made_from.extend(beneath.made_from);
            if let (true, Some(by)) = (by_that_alone, against.for_sure) {
                watch.made_from = by;
            }
            watch.widest = beneath.widest;
        }
        Ok(objections)
    }

    /// What stands against `id`, each judged by the scope of `lines`, and what of it is settled. What the objections were
    /// made from is left on the watch.
    fn against(
        &mut self,
        id: &str,
        depth: usize,
        lines: &[Condition],
        scope: Scope,
        beneath: &Watch,
    ) -> Result<(Vec<ObjectionReading>, Against), ChecksError> {
        let mut objections = Vec::new();
        let mut against = Against::default();
        let mut all = Watch::default();
        let within = Condition::common(lines);
        for l in self.of.attacks_on(id)?.iter() {
            self.watch_apart();
            let o = self.objection(l, depth, &within, false)?;
            let asked = self.watch_apart().unwrap_or_default();
            if asked.open.is_settled() && asked.may_be_undone && o.standing == "stands" {
                // With more held it may read answered.
                against.open = true;
                against.may_refute |= o.truth == Truth::Holds;
            } else if asked.open.is_settled() {
                let judged = Judged {
                    scope,
                    beneath,
                    made_from: &asked.made_from,
                };
                self.judge(l, &o, depth, &judged, &mut against)?;
            } else {
                against.open = true;
                against.may_refute |=
                    asked.open.holds || matches!(o.standing, "refutes" | "conceded");
                against.stands |= !asked.open.may_be_answered() && o.standing != "answered";
            }
            all.of_the_circle |= asked.of_the_circle;
            all.made_from.extend(asked.made_from);
            against.waits |= asked.waits;
            objections.push(o);
        }
        objections.sort_by(|a, b| a.id.cmp(&b.id));
        self.watch_again(all);
        Ok((objections, against))
    }

    /// How far an objection that is settled itself settles what it attacks.
    fn judge(
        &mut self,
        l: &Link,
        o: &ObjectionReading,
        depth: usize,
        judged: &Judged<'_>,
        against: &mut Against,
    ) -> Result<(), ChecksError> {
        let is_of_the_circle = self.is_of_the_circle(&o.id, Stack::Claim);
        match (o.standing, &o.conceded_by) {
            ("answered", _) => {}
            (_, Some(by)) => {
                let granted_by_the_circle = self.comes_in_later(by);
                self.watch_apart();
                let alone = self.comes_to(&l.from, depth.saturating_sub(1))?;
                let later = self.watch_apart().unwrap_or_default().later;
                let answered_alone = alone.truth == Truth::Fails
                    || (alone.truth == Truth::Unknown && !alone.refuted_under.is_empty());
                if granted_by_the_circle && answered_alone {
                    against.open = true;
                    against.may_refute = true;
                } else {
                    against.refuted = true;
                    against.by_the_circle |= granted_by_the_circle;
                    if granted_by_the_circle && later.may_be_answered() {
                        against.waits = true;
                    } else {
                        against.is_sure_by(judged.made_from);
                    }
                }
            }
            ("refutes", None) => {
                let nothing = Condition::default();
                let anywhere = self.objection(l, depth, &nothing, false)?;
                let anywhere = anywhere.standing == "refutes";
                against.stands = true;
                if anywhere || judged.scope != Scope::Unsettled {
                    against.refuted = true;
                    against.by_the_circle |=
                        is_of_the_circle || (!anywhere && judged.beneath.of_the_circle);
                    if anywhere {
                        against.is_sure_by(judged.made_from);
                    } else {
                        against.waits |= !judged.beneath.later.is_settled();
                    }
                } else {
                    against.may_refute = true;
                }
            }
            _ => {
                against.stands = true;
                if o.truth == Truth::Holds && judged.scope != Scope::Settled {
                    let still = match &judged.beneath.widest {
                        Some(widest) => {
                            self.objection(l, depth, widest, false)?.standing == "stands"
                        }
                        None => false,
                    };
                    against.may_refute |= !still;
                }
            }
        }
        Ok(())
    }
}
