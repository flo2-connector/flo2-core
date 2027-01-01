//! Whether a requirement is delivered, by its links: a realized capability that a passing check covers is said to cover all
//! of it, or it was split into requirements that are all delivered.
//!
//! Since 2026-12-23, on the owner's word, a part is never read as the whole (interface 10, section 8; detailed design
//! 7, "What a link covers"). A SATISFIES link says how much of the requirement it covers in its `coverage`. One that
//! says `partial` or `planned` delivers nothing alone, wherever delivery is read; reflow2 0.105.0 reads it so in one
//! report and not in the others. One that says nothing is read as not said, where reflow2 reads it as all of it. Several
//! functions that are each a part deliver the requirement when a person has said that together they are all of it: the
//! answer is an accepted acknowledgement under the id [`together_id`] makes. What a check did not show is in its
//! `does_not_show`, and [`super::deliveries::Deliveries::rests_on`] says which of those a delivered requirement rests on.
//!
//! Since the same day, on the owner's word too, what an accepted decision has withdrawn no longer counts, in any report: a
//! function delivers nothing, a requirement is not among those to be delivered ([`Standing::Withdrawn`]), a piece of a
//! split is not needed for the whole, a check does not count as passing and a file not as built. What stands is asked of
//! [`super::stands`]. A requirement whose pieces were all withdrawn is read as one that was never split: they deliver it
//! no more, and the need stands, so it reads by its own functions, and with none it is not delivered. A requirement
//! marked `dropped` reads as a withdrawn one in all of this.
//!
//! This file reads what the links say. A requirement that a step of reasoning concludes is delivered by the step's rule
//! (since 2026-12-24), which the evaluator reads (`crate::reasoning`): it asks [`WithoutSteps::standing_with`], and whoever
//! tells a person whether a requirement is delivered asks [`super::deliveries::Deliveries`], which reads both.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`requirement_is_delivered`, `requirement_delivered_by_within`,
//! `requirement_directly_delivered_by`).

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use super::common::{into, text};
use super::stands::{Apart, NotWanted, Stands};
use crate::check::ChecksError;
use crate::run::acknowledgement;
use graph::{Reader, Record};
use kinds::verification::DOES_NOT_SHOW;
use schema::names;
use views::Kept;

/// How deep a split is followed before the answer is no (reflow2's bound of 64).
pub const SPLIT_DEPTH: usize = 64;

/// How a requirement stands, by what its links say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Standing {
    /// Delivered, by these: the functions said to cover all of it, or the requirements it was split into; in order of
    /// id.
    Delivered(Vec<String>),
    /// Not delivered, and it would be if what does not say how much it covers were all of it.
    NotSaid(Waiting),
    /// Not delivered: what is built and checked for it covers a part of it.
    InPart(Waiting),
    /// Not delivered.
    Not,
    /// An accepted decision has withdrawn the requirement itself, or it is marked `dropped`: it is not among those
    /// to be delivered, whatever was built for it.
    NotWanted(NotWanted),
}

/// What a requirement that is not said to be covered waits on: its own functions, or the requirements it was split into.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Waiting {
    /// The functions whose link says nothing, or says a part, in order of id: the question is about these together.
    /// Empty when it waits on its pieces alone.
    pub functions: Vec<String>,
    /// The pieces that are not said to be covered, or are covered in part, in order of id.
    pub pieces: Vec<String>,
}

/// What the SATISFIES links into a requirement say of how much each covers, each list in order of id.
#[derive(Debug, Default)]
pub(crate) struct Said {
    /// `full`.
    pub all: Vec<String>,
    /// `partial`.
    pub part: Vec<String>,
    /// Nothing.
    pub nothing: Vec<String>,
    /// `planned`: a promise, which covers nothing.
    pub promised: Vec<String>,
}

impl Said {
    /// Whatever its link says, in order of id within each list.
    pub(crate) fn by_any(&self) -> impl Iterator<Item = &String> {
        [&self.all, &self.part, &self.nothing, &self.promised]
            .into_iter()
            .flatten()
    }
}

/// What the functions of one requirement make of it, before its pieces are read.
#[derive(Debug, Default)]
struct Own {
    /// Those that deliver it by themselves; with any, the rest is not worked out.
    by: Vec<String>,
    /// Those whose link says a part, or nothing.
    parts: Vec<String>,
    /// One that says nothing is built and checked, and nobody has said that together they are all of it.
    not_said: bool,
    /// One that says a part is, none is to cover all of it, and nobody has said so either.
    in_part: bool,
}

/// What reads the steps of reasoning while a requirement's delivery is read ([`WithoutSteps::standing_with`]): the
/// evaluator, which counts the levels of both and knows which readings a circle cut short.
pub(crate) trait AsksSteps {
    /// The steps concluding the requirement that hold outright, in order of id; none at all when no step that stands
    /// concludes it.
    fn steps_that_hold(&mut self, requirement: &str) -> Result<Option<Vec<String>>, ChecksError>;

    /// How a requirement this one was split into stands, one level further down.
    fn standing_of(&mut self, piece: &str) -> Result<Standing, ChecksError>;
}

/// The id under which "together they are all of it" is recorded for a requirement and the functions that each cover a
/// part of it, or do not say: an acknowledgement written under it says so (`acknowledge_gaps`). It is made of the ids, so
/// another function drawn to the requirement, or one taken off, makes another id, and the question is open again.
pub(crate) fn together_id(requirement: &str, functions: &[String]) -> String {
    let functions: BTreeSet<&str> = functions.iter().map(String::as_str).collect();
    let functions: Vec<&str> = functions.into_iter().collect();
    format!(
        "gap:{:016x}",
        graph::fnv1a(&format!(
            "together_all_of_it|{requirement}|{}",
            functions.join(",")
        ))
    )
}

/// The name what is known of delivery is kept under with its view.
const KEPT: &str = "checks: how each requirement stands";

/// What one commit's readings have worked out of delivery so far, by id: how a requirement stands, whether it is
/// wanted, and whether a function is built and checked.
#[derive(Debug, Default)]
struct Known {
    not_wanted: Mutex<HashMap<String, Option<NotWanted>>>,
    standings: Mutex<HashMap<String, (Standing, usize)>>,
    done: Mutex<HashMap<String, Done>>,
    /// What the passing checks of a function say they did not show.
    less: Mutex<HashMap<String, Vec<ShowsLess>>>,
}

/// Whether a function is built and a passing check covers it, by what stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Done {
    /// It is.
    pub done: bool,
    /// It is not, and it would be if these were not withdrawn: the passing checks. Empty when a check that stands covers
    /// it, and with `files` when it would not be done with them either.
    pub checks: Vec<String>,
    /// The same of the files that realize it.
    pub files: Vec<String>,
    /// The same of the components it is allocated to, which such a check covers or such a file realizes.
    pub parts: Vec<String>,
}

/// What a requirement that is not delivered rested on and no longer counts, each list in order of id. All but the
/// last were withdrawn by an accepted decision.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Gone {
    /// The functions built and checked for it.
    pub functions: Vec<String>,
    /// The passing checks of the functions that stand.
    pub checks: Vec<String>,
    /// The files that realize the functions that stand.
    pub files: Vec<String>,
    /// The components the functions that stand are allocated to, which made them built or checked.
    pub parts: Vec<String>,
    /// The requirements it was split into, when none of them stands: those that were withdrawn.
    pub pieces: Vec<String>,
    /// The others of them, marked `dropped`.
    pub dropped_pieces: Vec<String>,
}

impl Gone {
    /// Whether there is none.
    pub(crate) fn is_empty(&self) -> bool {
        self.withdrawn().is_empty() && self.dropped_pieces.is_empty()
    }

    /// Every one an accepted decision has withdrawn, in the order above.
    pub(crate) fn withdrawn(&self) -> Vec<&str> {
        [
            &self.functions,
            &self.checks,
            &self.files,
            &self.parts,
            &self.pieces,
        ]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect()
    }
}

/// What the links of a requirement say of its delivery, with no step of reasoning read. No report asks it: it does not
/// know that a step may deliver a requirement. [`super::deliveries::Deliveries`] is what they ask, and the only two that
/// name this are that one and what the evaluator is handed ([`crate::reasoning::outside`]); a test holds the two.
///
/// Each requirement's standing is worked out once: by one report, and, where the results kept with the view are handed
/// in, by all the reports asked of one commit between them, since `views` drops what is kept at the next.
pub(crate) struct WithoutSteps<'a> {
    view: &'a dyn Reader,
    stands: Stands<'a>,
    known: Arc<Known>,
}

impl<'a> WithoutSteps<'a> {
    /// The reading of `view`. A batch, and a reading held to a few stored items, hand in nothing kept: what withdraws a
    /// record is then read from the record's own links.
    pub(crate) fn of(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Self {
        let known = kept.map(|kept| match views::kept::<Known>(kept, KEPT) {
            Some(known) => known,
            None => views::keep(kept, KEPT, Arc::new(Known::default())),
        });
        Self {
            view,
            stands: Stands::of(view, kept),
            known: known.unwrap_or_default(),
        }
    }

    /// The reading of what stands, which this one is made from.
    pub(crate) fn stands(&self) -> Stands<'a> {
        self.stands
    }

    /// Whether an accepted decision has withdrawn the record.
    pub(crate) fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        self.stands.is_withdrawn(id)
    }

    /// Why the requirement is wanted by nobody; none while it is wanted.
    pub(crate) fn not_wanted(&self, id: &str) -> Result<Option<NotWanted>, ChecksError> {
        if let Some(known) = lock(&self.known.not_wanted).get(id) {
            return Ok(*known);
        }
        let found = self.stands.not_wanted(id)?;
        lock(&self.known.not_wanted).insert(id.to_string(), found);
        Ok(found)
    }

    /// Why an item of this type is wanted by nobody: any may be withdrawn, and only a requirement dropped.
    pub(crate) fn item_not_wanted(
        &self,
        item_type: &str,
        id: &str,
    ) -> Result<Option<NotWanted>, ChecksError> {
        if item_type == names::record::REQUIREMENT {
            return self.not_wanted(id);
        }
        Ok(self.is_withdrawn(id)?.then_some(NotWanted::Withdrawn))
    }

    /// The requirements this one was split into, those that stand and those that were withdrawn or dropped.
    pub(crate) fn pieces(&self, id: &str) -> Result<Apart, ChecksError> {
        self.stands.pieces_by(id, |piece| self.not_wanted(piece))
    }

    /// Whether the function is built and a passing check covers it, by a file and a check that stand.
    pub(crate) fn built_and_checked(&self, function: &str) -> Result<bool, ChecksError> {
        Ok(self.done(function)?.done)
    }

    /// Whether the function is built and checked, and, when it is not, what was withdrawn that made it so.
    fn done(&self, function: &str) -> Result<Done, ChecksError> {
        if let Some(done) = lock(&self.known.done).get(function) {
            return Ok(done.clone());
        }
        let mut found = Done::default();
        let checked = self.stands.is_checked_somewhere_but_for(
            function,
            &mut found.checks,
            &mut found.parts,
        )?;
        if checked {
            found.checks.clear();
            found.parts.clear();
        }
        if checked || !(found.checks.is_empty() && found.parts.is_empty()) {
            let mut parts = Vec::new();
            let built = self
                .stands
                .is_built_but_for(function, &mut found.files, &mut parts)?;
            if built {
                found.files.clear();
            } else if found.files.is_empty() && parts.is_empty() {
                // Nothing was ever built for it: no withdrawal is why it is not done.
                found.checks.clear();
                found.parts.clear();
            } else {
                found.parts.append(&mut parts);
            }
            // What its part shows does not say that a function marked `planned` is built (the owner's word of 2026-12-28).
            found.done =
                checked && built && !self.stands.says_planned_and_shows_nothing(function)?;
        }
        for list in [&mut found.checks, &mut found.files, &mut found.parts] {
            list.sort();
            list.dedup();
        }
        lock(&self.known.done).insert(function.to_string(), found.clone());
        Ok(found)
    }

    /// What the links into the requirement say; a link that says `planned` is a promise and stands apart. A function an
    /// accepted decision has withdrawn is in none of the four, whatever its link says: it covers nothing (the owner's
    /// word of 2026-12-23), and the question and its answer are about the functions that stand.
    pub(crate) fn said_by_its_links(&self, id: &str) -> Result<Said, ChecksError> {
        let mut said = Said::default();
        for l in into(self.view, id, names::link::SATISFIES)? {
            let coverage = text(&l.properties, "coverage");
            if self.is_withdrawn(&l.from)? {
                continue;
            }
            match coverage {
                Some("full") => said.all.push(l.from),
                Some("partial") => said.part.push(l.from),
                Some("planned") => said.promised.push(l.from),
                _ => said.nothing.push(l.from),
            }
        }
        for list in [
            &mut said.all,
            &mut said.part,
            &mut said.nothing,
            &mut said.promised,
        ] {
            list.sort();
            list.dedup();
        }
        Ok(said)
    }

    /// What an accepted decision has withdrawn that a requirement which is not delivered rested on: the functions
    /// built and checked for it; the checks, the files and the parts that made a function that stands so; and its
    /// pieces, when none of them stands, the dropped ones too. A function whose link says that it is a part, or a
    /// promise, is passed over: it did not make the requirement read delivered. Whether a withdrawn function was
    /// built and checked is read with whatever was withdrawn beside it.
    pub(crate) fn gone_from(&self, id: &str) -> Result<Gone, ChecksError> {
        let mut gone = Gone::default();
        for l in into(self.view, id, names::link::SATISFIES)? {
            if matches!(text(&l.properties, "coverage"), Some("partial" | "planned")) {
                continue;
            }
            let of = self.done(&l.from)?;
            if !of.done && of.checks.is_empty() && of.files.is_empty() && of.parts.is_empty() {
                continue;
            }
            if self.is_withdrawn(&l.from)? {
                gone.functions.push(l.from);
            } else {
                gone.checks.extend(of.checks);
                gone.files.extend(of.files);
                gone.parts.extend(of.parts);
            }
        }
        let pieces = self.pieces(id)?;
        if pieces.stand.is_empty() {
            gone.pieces = pieces.withdrawn;
            gone.dropped_pieces = pieces.dropped;
        }
        for list in [
            &mut gone.functions,
            &mut gone.checks,
            &mut gone.files,
            &mut gone.parts,
            &mut gone.pieces,
            &mut gone.dropped_pieces,
        ] {
            list.sort();
            list.dedup();
        }
        Ok(gone)
    }

    /// The withdrawn and the dropped pieces a requirement reads delivered without: `by` is what
    /// [`Standing::Delivered`] holds. Only the pieces that are not `delivered` themselves are among them, since with
    /// another the whole would read delivered all the same; and none when its own functions, or a step, deliver it.
    pub(super) fn delivered_without(
        &self,
        id: &str,
        by: &[String],
        delivered: impl Fn(&str) -> Result<bool, ChecksError>,
    ) -> Result<Gone, ChecksError> {
        let pieces = self.pieces(id)?;
        if !by.iter().any(|b| pieces.stand.contains(b)) {
            return Ok(Gone::default());
        }
        let not_delivered = |pieces: Vec<String>| -> Result<Vec<String>, ChecksError> {
            let mut without = Vec::new();
            for piece in pieces {
                if !delivered(&piece)? {
                    without.push(piece);
                }
            }
            without.dedup();
            Ok(without)
        };
        Ok(Gone {
            pieces: not_delivered(pieces.withdrawn)?,
            dropped_pieces: not_delivered(pieces.dropped)?,
            ..Gone::default()
        })
    }

    /// Whether its links would deliver the requirement, were it wanted.
    pub(super) fn is_delivered_if_wanted(&self, id: &str) -> Result<bool, ChecksError> {
        let (standing, _) = self.by_its_links(id, SPLIT_DEPTH)?;
        Ok(matches!(standing, Standing::Delivered(_)))
    }

    /// How the requirement stands by its links alone: the whole answer only in a design that holds no step.
    pub(super) fn standing(&self, id: &str) -> Result<Standing, ChecksError> {
        Ok(self.within(id, SPLIT_DEPTH)?.0)
    }

    /// The standing, and how many levels of a split it was read from; none when it met the bound on how deep one is
    /// followed, and then it holds for this depth alone and is not kept. One kept is answered only where the levels left
    /// would have reached as far, so the answer is the same whatever was asked before.
    fn within(&self, id: &str, depth: usize) -> Result<(Standing, Option<usize>), ChecksError> {
        if let Some((standing, levels)) = lock(&self.known.standings).get(id)
            && *levels <= depth
        {
            return Ok((standing.clone(), Some(*levels)));
        }
        if depth == 0 {
            return Ok((Standing::Not, None));
        }
        let (standing, levels) = self.worked_out(id, depth)?;
        if let Some(levels) = levels {
            let known = (standing.clone(), levels);
            lock(&self.known.standings).insert(id.to_string(), known);
        }
        Ok((standing, levels))
    }

    /// Whether the requirement is wanted at all, and then how it stands by its links.
    fn worked_out(&self, id: &str, depth: usize) -> Result<(Standing, Option<usize>), ChecksError> {
        if let Some(why) = self.not_wanted(id)? {
            return Ok((Standing::NotWanted(why), Some(1)));
        }
        self.by_its_links(id, depth)
    }

    /// reflow2's `requirement_delivered_by_within`, with what the links say, and with whatever an accepted decision has
    /// withdrawn, and whatever is dropped, left out, of the requirement and of what it was split into.
    fn by_its_links(
        &self,
        id: &str,
        depth: usize,
    ) -> Result<(Standing, Option<usize>), ChecksError> {
        let own = self.by_its_functions(id)?;
        if !own.by.is_empty() {
            return Ok((Standing::Delivered(own.by), Some(1)));
        }
        let children = self.pieces(id)?.stand;
        by_its_pieces(own, children, |piece| self.within(piece, depth - 1))
    }

    /// The functions that deliver the requirement by themselves, in order of id: those said to cover all of it that are
    /// built and checked, or those that together are said to be all of it (reflow2's
    /// `requirement_directly_delivered_by`). Neither the requirement's pieces nor its steps are read.
    pub(crate) fn delivered_by_its_functions(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        Ok(self.by_its_functions(id)?.by)
    }

    /// How the requirement stands where the steps of reasoning that conclude it are read too, as reflow2 reads them:
    /// its own functions first; then, when a step that stands concludes it, the steps that hold and never its pieces;
    /// else its pieces, each asked of `steps`. Nothing of it is kept here: `steps` knows what a circle cut short.
    pub(crate) fn standing_with(
        &self,
        id: &str,
        steps: &mut dyn AsksSteps,
    ) -> Result<Standing, ChecksError> {
        if let Some(why) = self.not_wanted(id)? {
            return Ok(Standing::NotWanted(why));
        }
        let own = self.by_its_functions(id)?;
        if !own.by.is_empty() {
            return Ok(Standing::Delivered(own.by));
        }
        let children = match steps.steps_that_hold(id)? {
            Some(holding) if !holding.is_empty() => return Ok(Standing::Delivered(holding)),
            Some(_) => Vec::new(),
            None => self.pieces(id)?.stand,
        };
        let read = |piece: &str| Ok((steps.standing_of(piece)?, None));
        Ok(by_its_pieces(own, children, read)?.0)
    }

    /// What the requirement's own functions say of it.
    fn by_its_functions(&self, id: &str) -> Result<Own, ChecksError> {
        let said = self.said_by_its_links(id)?;
        let done = |functions: &[String]| -> Result<Vec<String>, ChecksError> {
            let mut done = Vec::new();
            for function in functions {
                if self.built_and_checked(function)? {
                    done.push(function.clone());
                }
            }
            Ok(done)
        };
        let by = done(&said.all)?;
        if !by.is_empty() {
            return Ok(Own {
                by,
                ..Own::default()
            });
        }
        let (part, nothing) = (done(&said.part)?, done(&said.nothing)?);
        let mut parts: Vec<String> = said.part.iter().chain(&said.nothing).cloned().collect();
        parts.sort();
        parts.dedup();
        // Asked only when one of them is built and checked: until then the answer changes nothing.
        let any_done = !part.is_empty() || !nothing.is_empty();
        let together = any_done && acknowledgement(self.view, &together_id(id, &parts))?.is_some();
        if together && part.len() + nothing.len() == parts.len() {
            return Ok(Own {
                by: parts,
                ..Own::default()
            });
        }
        Ok(Own {
            by: Vec::new(),
            parts,
            not_said: !together && !nothing.is_empty(),
            // A function said to cover all of it, and not built yet, is where the rest is to come from.
            in_part: !together && !part.is_empty() && said.all.is_empty(),
        })
    }

    /// The passing checks that make a requirement of a design that holds no step read delivered, and say what they did not
    /// show: `by` is what [`Standing::Delivered`] holds. A requirement it was split into rests on that one's.
    pub(super) fn rests_on(&self, by: &[String]) -> Result<BTreeSet<ShowsLess>, ChecksError> {
        let view = self.view;
        let mut found = BTreeSet::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut to_read: Vec<String> = by.to_vec();
        while let Some(id) = to_read.pop() {
            if !seen.insert(id.clone()) {
                continue;
            }
            if view.record(names::record::REQUIREMENT, &id)?.is_some() {
                if let Standing::Delivered(by) = self.standing(&id)? {
                    to_read.extend(by);
                }
                continue;
            }
            found.extend(self.shows_less(&id)?);
        }
        Ok(found)
    }

    /// What the passing checks of the function say they did not show, or, with none of its own, those of the parts it is
    /// allocated to, which is then what makes it read checked.
    pub(super) fn shows_less(&self, function: &str) -> Result<Vec<ShowsLess>, ChecksError> {
        if let Some(less) = lock(&self.known.less).get(function) {
            return Ok(less.clone());
        }
        let withdrawn = &mut Vec::new();
        let mut checks = self.stands.passing_checks(function, withdrawn)?;
        if checks.is_empty() {
            let parts = self.stands.near_ends(function, names::link::ALLOCATED_TO)?;
            for part in parts.stand {
                checks.extend(self.stands.passing_checks(&part, withdrawn)?);
            }
        }
        let less: Vec<_> = checks.iter().filter_map(ShowsLess::of).collect();
        lock(&self.known.less).insert(function.to_string(), less.clone());
        Ok(less)
    }
}

/// How a requirement stands that its own functions do not deliver, by them and by the requirements it was split into,
/// each read by `read`, with how many levels it was read from.
fn by_its_pieces(
    own: Own,
    children: Vec<String>,
    mut read: impl FnMut(&str) -> Result<(Standing, Option<usize>), ChecksError>,
) -> Result<(Standing, Option<usize>), ChecksError> {
    let (mut not_said, mut in_part, mut not) = (Vec::new(), Vec::new(), false);
    let mut levels = Some(1);
    for child in &children {
        let (standing, below) = read(child)?;
        levels = levels
            .zip(below)
            .map(|(so_far, below)| so_far.max(below + 1));
        match standing {
            Standing::Delivered(_) => {}
            Standing::NotSaid(_) => not_said.push(child.clone()),
            Standing::InPart(_) => in_part.push(child.clone()),
            Standing::Not => {
                not = true;
                break;
            }
            // Such a piece is not needed for the whole, and is not among these.
            Standing::NotWanted(_) => {}
        }
    }
    if !children.is_empty() && !not && not_said.is_empty() && in_part.is_empty() {
        let mut children = children;
        children.dedup();
        return Ok((Standing::Delivered(children), levels));
    }
    // What it was split into decides nothing while one piece is not delivered.
    let pieces_not_said = !not && !not_said.is_empty() && in_part.is_empty();
    let pieces_in_part = !not && !in_part.is_empty();
    let by_functions = |functions| Waiting {
        functions,
        pieces: Vec::new(),
    };
    let by_pieces = |pieces| Waiting {
        functions: Vec::new(),
        pieces,
    };
    let standing = if own.not_said {
        Standing::NotSaid(by_functions(own.parts))
    } else if pieces_not_said {
        Standing::NotSaid(by_pieces(not_said))
    } else if own.in_part {
        Standing::InPart(by_functions(own.parts))
    } else if pieces_in_part {
        in_part.extend(not_said);
        in_part.sort();
        Standing::InPart(by_pieces(in_part))
    } else {
        Standing::Not
    };
    Ok((standing, levels))
}

fn lock<T>(of: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    of.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A passing check that says what it did not show.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ShowsLess {
    /// The check.
    pub verification: String,
    /// What it did not show, in its own words.
    pub does_not_show: String,
}

impl ShowsLess {
    /// What the check says it did not show; none when it says nothing.
    pub(super) fn of(check: &Record) -> Option<Self> {
        let said = text(&check.properties, DOES_NOT_SHOW).map(str::trim)?;
        (!said.is_empty()).then(|| Self {
            verification: check.id.clone(),
            does_not_show: said.to_string(),
        })
    }
}
