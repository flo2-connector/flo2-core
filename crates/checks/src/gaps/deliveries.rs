//! Whether a requirement is delivered, as every report and check asks it: by its functions, by a step of reasoning that
//! concludes it and holds, or by the requirements it was split into.
//!
//! There is one answer, [`Deliveries::standing`], and no way past it. A design that holds no step is read by its links
//! alone ([`super::delivery::WithoutSteps`]), which costs what it did before there was an evaluator; one that holds a step
//! is read by the evaluator ([`Reasoning::standing`]), which asks the same links and the steps beside them. A step that is
//! asked for in a batch, which keeps no counts, is looked for once.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`requirement_is_delivered`, `requirement_delivered_by`). What differs is what a
//! link covers and what was withdrawn, as [`super::delivery`] says.

use std::cell::OnceCell;
use std::collections::BTreeSet;

use graph::Reader;
use schema::names;
use views::{Count, Kept};

use super::delivery::{Gone, Said, ShowsLess, Standing, WithoutSteps};
use super::stands::{Apart, NotWanted, Stands};
use crate::check::ChecksError;
use crate::reasoning::{Reasoning, Through};

/// The one reading of delivery, whatever asks it. What it works out is kept with the view, by the links' own reading and
/// by the evaluator, so the reports asked of one commit work it out once between them.
pub(crate) struct Deliveries<'a> {
    view: &'a dyn Reader,
    kept: Option<&'a dyn Kept>,
    links: WithoutSteps<'a>,
    /// The evaluator, once it was first needed; none in a design that holds no step.
    steps: OnceCell<Option<Reasoning<'a>>>,
}

impl<'a> Deliveries<'a> {
    /// The reading of `view`. A batch, and a reading held to a few stored items, hand in nothing kept: what withdraws a
    /// record is then read from the record's own links.
    pub(crate) fn of(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Self {
        Self {
            view,
            kept,
            links: WithoutSteps::of(view, kept),
            steps: OnceCell::new(),
        }
    }

    /// The evaluator, where the design holds a step.
    fn steps(&self) -> Result<Option<&Reasoning<'a>>, ChecksError> {
        if let Some(steps) = self.steps.get() {
            return Ok(steps.as_ref());
        }
        let steps = match holds_a_step(self.view, self.kept)? {
            true => Some(Reasoning::of_the_design(self.view, self.kept)?),
            false => None,
        };
        Ok(self.steps.get_or_init(|| steps).as_ref())
    }

    /// The reading of what stands, which this one is made from.
    pub(crate) fn stands(&self) -> Stands<'a> {
        self.links.stands()
    }

    /// Whether an accepted decision has withdrawn the record.
    pub(crate) fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        self.links.is_withdrawn(id)
    }

    /// Why the requirement is wanted by nobody; none while it is wanted.
    pub(crate) fn not_wanted(&self, id: &str) -> Result<Option<NotWanted>, ChecksError> {
        self.links.not_wanted(id)
    }

    /// Why an item of this type is wanted by nobody: any may be withdrawn, and only a requirement dropped.
    pub(crate) fn item_not_wanted(
        &self,
        item_type: &str,
        id: &str,
    ) -> Result<Option<NotWanted>, ChecksError> {
        self.links.item_not_wanted(item_type, id)
    }

    /// The requirements this one was split into, those that stand and those that were withdrawn or dropped.
    pub(crate) fn pieces(&self, id: &str) -> Result<Apart, ChecksError> {
        self.links.pieces(id)
    }

    /// The same of a requirement whose delivery is read by them: none for one a step concludes, whose split says nothing of
    /// it.
    pub(crate) fn pieces_it_rests_on(&self, id: &str) -> Result<Apart, ChecksError> {
        match self.is_concluded(id)? {
            true => Ok(Apart::default()),
            false => self.links.pieces(id),
        }
    }

    /// Whether the function is built and a passing check covers it, by a file and a check that stand.
    pub(crate) fn built_and_checked(&self, function: &str) -> Result<bool, ChecksError> {
        self.links.built_and_checked(function)
    }

    /// The functions behind the requirement that are to be asked about, whether they are built
    /// ([`super::planned::whether_built`]), in order of id; the ones withdrawn or only promised are not among them.
    pub(crate) fn to_ask_whether_built(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let said = self.said_by_its_links(id)?;
        let mut functions = Vec::new();
        for function in said.all.into_iter().chain(said.part).chain(said.nothing) {
            if super::planned::whether_built(self.stands(), &function)?.is_some() {
                functions.push(function);
            }
        }
        functions.sort();
        functions.dedup();
        Ok(functions)
    }

    /// Whether the requirement would read delivered, or would once its links said how much they cover, were a function
    /// that is to be asked about built: one said to cover all of it, or whose link says nothing. One split into others
    /// does when each of them reads so or waits so, and one of them waits; read to `depth` splits down.
    pub(crate) fn waits_on_whether_built(
        &self,
        id: &str,
        depth: usize,
    ) -> Result<bool, ChecksError> {
        let said = self.said_by_its_links(id)?;
        for function in said.all.iter().chain(&said.nothing) {
            if super::planned::whether_built(self.stands(), function)?.is_some() {
                return Ok(true);
            }
        }
        if depth == 0 {
            return Ok(false);
        }
        let mut one_waits = false;
        for piece in self.pieces(id)?.stand {
            if self.waits_on_whether_built(&piece, depth - 1)? {
                one_waits = true;
            } else if !matches!(
                self.standing(&piece)?,
                Standing::Delivered(_) | Standing::NotSaid(_)
            ) {
                return Ok(false);
            }
        }
        Ok(one_waits)
    }

    /// What the links into the requirement say of how much each covers.
    pub(crate) fn said_by_its_links(&self, id: &str) -> Result<Said, ChecksError> {
        self.links.said_by_its_links(id)
    }

    /// Whether a step that stands concludes the requirement: it is then satisfied, and delivered by the step's rule.
    pub(crate) fn is_concluded(&self, id: &str) -> Result<bool, ChecksError> {
        match self.steps()? {
            Some(steps) => steps.is_concluded(id),
            None => Ok(false),
        }
    }

    /// How the requirement stands.
    pub(crate) fn standing(&self, id: &str) -> Result<Standing, ChecksError> {
        match self.steps()? {
            Some(steps) => steps.standing(id),
            None => self.links.standing(id),
        }
    }

    /// Whether the requirement is delivered (reflow2's `requirement_is_delivered`).
    pub(crate) fn is_delivered(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(matches!(self.standing(id)?, Standing::Delivered(_)))
    }

    /// The way a requirement that reads delivered is: `by` is what [`Standing::Delivered`] holds.
    pub(crate) fn through(&self, id: &str, by: &[String]) -> Result<Through, ChecksError> {
        if let Some(steps) = self.steps()? {
            return steps.through(id);
        }
        let first = by.first().map_or("", String::as_str);
        Ok(
            match self
                .view
                .record(names::record::REQUIREMENT, first)?
                .is_some()
            {
                true => Through::Pieces,
                false => Through::Functions,
            },
        )
    }

    /// The steps that deliver a requirement, each in a clause with how its premises stand by its rule.
    pub(crate) fn concluded_by(&self, steps: &[String]) -> Result<Vec<String>, ChecksError> {
        let Some(reasoning) = self.steps()? else {
            return Ok(Vec::new());
        };
        steps
            .iter()
            .map(|step| reasoning.as_what_concludes(step))
            .collect()
    }

    /// What an accepted decision has withdrawn that a requirement which is not delivered rested on. Of one that a step
    /// concludes, no piece is among it.
    pub(crate) fn gone_from(&self, id: &str) -> Result<Gone, ChecksError> {
        let mut gone = self.links.gone_from(id)?;
        if self.is_concluded(id)? {
            gone.pieces.clear();
            gone.dropped_pieces.clear();
        }
        Ok(gone)
    }

    /// The withdrawn and the dropped pieces a requirement reads delivered without: `by` is what [`Standing::Delivered`]
    /// holds. None when its own functions, or a step, deliver it.
    pub(crate) fn delivered_without(&self, id: &str, by: &[String]) -> Result<Gone, ChecksError> {
        let steps = self.steps()?;
        self.links.delivered_without(id, by, |piece| match steps {
            Some(steps) => steps.is_delivered_if_wanted(piece),
            None => self.links.is_delivered_if_wanted(piece),
        })
    }

    /// The passing checks that make a delivered requirement read so, and say what they did not show: `by` is what
    /// [`Standing::Delivered`] holds. A function rests on its own passing checks or, with none, on those of the parts it is
    /// allocated to, which is what makes it read checked; a requirement it was split into rests on that one's, and a step on
    /// those beneath its premises, a check that is itself a premise among them.
    pub(crate) fn rests_on(
        &self,
        id: &str,
        by: &[String],
    ) -> Result<BTreeSet<ShowsLess>, ChecksError> {
        let Some(steps) = self.steps()? else {
            return self.links.rests_on(by);
        };
        let beneath = steps.comes_down_to(id)?;
        let mut found = BTreeSet::new();
        for function in &beneath.functions {
            found.extend(self.links.shows_less(function)?);
        }
        for check in &beneath.checks {
            let check = self.view.record(names::record::VERIFICATION, check)?;
            found.extend(check.as_ref().and_then(ShowsLess::of));
        }
        Ok(found)
    }
}

/// Whether the design holds a step of reasoning, withdrawn or not: by its count where counts are kept, and else by whether
/// there is a first one.
pub(crate) fn holds_a_step(
    view: &dyn Reader,
    kept: Option<&dyn Kept>,
) -> Result<bool, ChecksError> {
    Ok(match kept {
        Some(kept) => kept.count(Count::Records(names::record::INFERENCE))? > 0,
        None => view
            .records_of_type(names::record::INFERENCE)?
            .next()
            .transpose()?
            .is_some(),
    })
}
