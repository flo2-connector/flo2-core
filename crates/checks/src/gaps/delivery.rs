//! Whether a requirement is delivered, said once ([`Deliveries::standing`]) for every report and check that says it: a realized
//! capability that a passing check covers is said to cover all of it, or it was split into requirements that are all
//! delivered.
//!
//! Since 2026-12-23, on the owner's word, a part is never read as the whole (interface 10, section 8; detailed design
//! 7, "What a link covers"). A SATISFIES link says how much of the requirement it covers in its `coverage`. One that
//! says `partial` or `planned` delivers nothing alone, wherever delivery is read; reflow2 0.105.0 reads it so in one
//! report and not in the others. One that says nothing is read as not said, where reflow2 reads it as all of it. Several
//! functions that are each a part deliver the requirement when a person has said that together they are all of it: the
//! answer is an accepted acknowledgement under the id [`together_id`] makes. What a check did not show is in its
//! `does_not_show`, and [`Deliveries::rests_on`] says which of those a delivered requirement rests on.
//!
//! Since the same day, on the owner's word too, a function an accepted decision has withdrawn delivers nothing, in any
//! report: reflow2 0.105.0 leaves it out of one report's reading of the requirement itself and counts it everywhere else.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`requirement_is_delivered`, `requirement_delivered_by_within`,
//! `requirement_directly_delivered_by`), `graph.rs` (`decomposed_children`) and `detect.rs`
//! (`capability_is_realized`, `realized_via_component`). A requirement a step of reasoning concludes is counted
//! through its satisfying and decomposing links only, as every other one is: reflow2 reads the step's rule instead,
//! which needs the evaluator (detailed design 7, choice C1, a named difference).

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, LazyLock, Mutex};

use super::common::{checked_somewhere, into, out_of, passing_checks, text};
use crate::check::ChecksError;
use crate::run::acknowledgement;
use graph::Reader;
use kinds::verification::DOES_NOT_SHOW;
use schema::names;
use views::{Kept, Withdrawn};

/// How deep a split is followed before the answer is no (reflow2's bound of 64).
pub(crate) const SPLIT_DEPTH: usize = 64;

/// The requirements this one was split into, by id (reflow2's `decomposed_children`).
pub(crate) fn decomposed_children(view: &dyn Reader, id: &str) -> Result<Vec<String>, ChecksError> {
    let mut kids: Vec<String> = into(view, id, names::link::DECOMPOSES)?
        .into_iter()
        .map(|l| l.from)
        .collect();
    kids.sort();
    Ok(kids)
}

/// Whether the capability is built: a file realizes it, or a component it is allocated to (reflow2's
/// `capability_is_realized`).
pub(crate) fn capability_is_realized(view: &dyn Reader, cap: &str) -> Result<bool, ChecksError> {
    if !into(view, cap, names::link::REALIZES)?.is_empty() {
        return Ok(true);
    }
    for a in out_of(view, cap, names::link::ALLOCATED_TO)? {
        if !into(view, &a.to, names::link::REALIZES)?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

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
}

/// What withdraws a record, `kinds`' definition, made once.
static WITHDRAWN: LazyLock<Withdrawn> =
    LazyLock::new(|| kinds::common::definitions::view_definitions().withdrawn);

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

/// What one commit's readings have worked out of delivery so far, by id: how a requirement stands, and whether a function
/// is built and checked.
#[derive(Debug, Default)]
struct Known {
    standings: Mutex<HashMap<String, (Standing, usize)>>,
    done: Mutex<HashMap<String, bool>>,
    /// What the passing checks of a function say they did not show.
    less: Mutex<HashMap<String, Vec<ShowsLess>>>,
}

/// The one reading of delivery, whatever asks it. Each requirement's standing is worked out once: by one report, and,
/// where the results kept with the view are handed in, by all the reports asked of one commit between them, since `views`
/// drops what is kept at the next.
pub(crate) struct Deliveries<'a> {
    view: &'a dyn Reader,
    kept: Option<&'a dyn Kept>,
    known: Arc<Known>,
}

impl<'a> Deliveries<'a> {
    /// The reading of `view`. A batch, and a reading held to a few stored items, hand in nothing kept: what withdraws a
    /// function is then read from the function's own links.
    pub(crate) fn of(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Self {
        let known = kept.map(|kept| match views::kept::<Known>(kept, KEPT) {
            Some(known) => known,
            None => views::keep(kept, KEPT, Arc::new(Known::default())),
        });
        Self {
            view,
            kept,
            known: known.unwrap_or_default(),
        }
    }

    /// Whether an accepted decision has withdrawn the record.
    pub(crate) fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(match self.kept {
            Some(kept) => kept.is_withdrawn(id)?,
            None => WITHDRAWN.is_withdrawn_in(self.view, id)?,
        })
    }

    /// Whether the function is built and a passing check covers it.
    pub(crate) fn built_and_checked(&self, function: &str) -> Result<bool, ChecksError> {
        if let Some(done) = lock(&self.known.done).get(function) {
            return Ok(*done);
        }
        let done =
            checked_somewhere(self.view, function)? && capability_is_realized(self.view, function)?;
        lock(&self.known.done).insert(function.to_string(), done);
        Ok(done)
    }

    /// What the links into the requirement say; a link that says `planned` is a promise and is in no list. A function an
    /// accepted decision has withdrawn is in none of the three, whatever its link says: it covers nothing (the owner's
    /// word of 2026-12-23), and the question and its answer are about the functions that stand.
    pub(crate) fn said_by_its_links(&self, id: &str) -> Result<Said, ChecksError> {
        let mut said = Said::default();
        for l in into(self.view, id, names::link::SATISFIES)? {
            let coverage = text(&l.properties, "coverage");
            if coverage == Some("planned") || self.is_withdrawn(&l.from)? {
                continue;
            }
            match coverage {
                Some("full") => said.all.push(l.from),
                Some("partial") => said.part.push(l.from),
                _ => said.nothing.push(l.from),
            }
        }
        for list in [&mut said.all, &mut said.part, &mut said.nothing] {
            list.sort();
            list.dedup();
        }
        Ok(said)
    }

    /// The functions built and checked for the requirement that an accepted decision has withdrawn, in order of id, but
    /// for one whose link says that it is a part, or a promise: without the decision each would make it read delivered,
    /// or be asked about.
    pub(crate) fn withdrawn_from(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let mut withdrawn = Vec::new();
        for l in into(self.view, id, names::link::SATISFIES)? {
            let a_part = matches!(text(&l.properties, "coverage"), Some("partial" | "planned"));
            if !a_part && self.is_withdrawn(&l.from)? && self.built_and_checked(&l.from)? {
                withdrawn.push(l.from);
            }
        }
        withdrawn.sort();
        withdrawn.dedup();
        Ok(withdrawn)
    }

    /// How the requirement stands.
    pub(crate) fn standing(&self, id: &str) -> Result<Standing, ChecksError> {
        Ok(self.within(id, SPLIT_DEPTH)?.0)
    }

    /// What delivers the requirement, when it is delivered: the realized and checked capabilities said to cover all of it,
    /// or, with none, the requirements it was split into, all delivered; each in order of id (reflow2's
    /// `requirement_delivered_by`).
    pub(crate) fn delivered_by(&self, id: &str) -> Result<Option<Vec<String>>, ChecksError> {
        Ok(match self.standing(id)? {
            Standing::Delivered(by) => Some(by),
            _ => None,
        })
    }

    /// Whether the requirement is delivered (reflow2's `requirement_is_delivered`).
    pub(crate) fn is_delivered(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self.delivered_by(id)?.is_some())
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

    /// reflow2's `requirement_delivered_by_within`, with what the links say, and with the functions an accepted decision has
    /// withdrawn left out, of the requirement and of what it was split into.
    fn worked_out(&self, id: &str, depth: usize) -> Result<(Standing, Option<usize>), ChecksError> {
        let view = self.view;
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
            return Ok((Standing::Delivered(by), Some(1)));
        }
        let (part, nothing) = (done(&said.part)?, done(&said.nothing)?);
        let mut parts: Vec<String> = said.part.iter().chain(&said.nothing).cloned().collect();
        parts.sort();
        parts.dedup();
        // Asked only when one of them is built and checked: until then the answer changes nothing.
        let any_done = !part.is_empty() || !nothing.is_empty();
        let together = any_done && acknowledgement(view, &together_id(id, &parts))?.is_some();
        if together && part.len() + nothing.len() == parts.len() {
            return Ok((Standing::Delivered(parts), Some(1)));
        }
        let children = decomposed_children(view, id)?;
        let (mut not_said, mut in_part, mut not) = (Vec::new(), Vec::new(), false);
        let mut levels = Some(1);
        for child in &children {
            let (standing, below) = self.within(child, depth - 1)?;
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
        if !together && !nothing.is_empty() {
            return Ok((
                Standing::NotSaid(Waiting {
                    functions: parts,
                    pieces: Vec::new(),
                }),
                levels,
            ));
        }
        if pieces_not_said {
            return Ok((
                Standing::NotSaid(Waiting {
                    functions: Vec::new(),
                    pieces: not_said,
                }),
                levels,
            ));
        }
        // A function said to cover all of it, and not built yet, is where the rest is to come from.
        if !together && !part.is_empty() && said.all.is_empty() {
            return Ok((
                Standing::InPart(Waiting {
                    functions: parts,
                    pieces: Vec::new(),
                }),
                levels,
            ));
        }
        if pieces_in_part {
            in_part.extend(not_said);
            in_part.sort();
            return Ok((
                Standing::InPart(Waiting {
                    functions: Vec::new(),
                    pieces: in_part,
                }),
                levels,
            ));
        }
        Ok((Standing::Not, levels))
    }

    /// The passing checks that make a delivered requirement read so, and say what they did not show: `by` is what
    /// [`Standing::Delivered`] holds. A function rests on its own passing checks or, with none, on those of the parts it is
    /// allocated to, which is what makes it read checked; a requirement it was split into rests on that one's.
    pub(crate) fn rests_on(&self, by: &[String]) -> Result<BTreeSet<ShowsLess>, ChecksError> {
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

    /// What the passing checks of the function say they did not show, or, with none of its own, those of its parts.
    fn shows_less(&self, function: &str) -> Result<Vec<ShowsLess>, ChecksError> {
        if let Some(less) = lock(&self.known.less).get(function) {
            return Ok(less.clone());
        }
        let mut checks = passing_checks(self.view, function)?;
        if checks.is_empty() {
            for part in out_of(self.view, function, names::link::ALLOCATED_TO)? {
                checks.extend(passing_checks(self.view, &part.to)?);
            }
        }
        let mut less = Vec::new();
        for check in checks {
            if let Some(said) = text(&check.properties, DOES_NOT_SHOW).map(str::trim)
                && !said.is_empty()
            {
                less.push(ShowsLess {
                    does_not_show: said.to_string(),
                    verification: check.id,
                });
            }
        }
        lock(&self.known.less).insert(function.to_string(), less.clone());
        Ok(less)
    }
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
