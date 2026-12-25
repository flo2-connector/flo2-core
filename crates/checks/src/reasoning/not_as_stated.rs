//! Where the reasoning of a whole design is not as it says it is: an assumption no step discharges, a generalization over
//! a variable that something beneath fixes, two lines stated independent that share something, a step that only restates
//! its conclusion, a case split nothing declares complete, a contradiction derived under no assumption. And the finding
//! made of each.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`assumptions`, `generalizations_that_do_not_hold`, `stated_independence`)
//! and `detect.rs` (`detect_reasoning_not_as_stated`), with their words and their order, but where they call the program
//! by its name: that is flo2-core here. Two things differ. What an accepted decision has withdrawn, and a requirement
//! marked `dropped`, is in none of these. And the debt ([`super::owed`]) and the findings are made of one reading, kept
//! for the commit, where reflow2 reads each of these for both.

use std::collections::{BTreeMap, BTreeSet};

use super::circular::Circular;
use super::debt::ReasoningDebt;
use super::links::Reasoning;
use super::reading::{FixedBy, GeneralizationReading, IndependenceReading};
use super::rules::DEPTH;
use super::truth::Evaluation;
use super::words::ours;
use crate::check::ChecksError;
use crate::finding::{Finding, Scope};
use crate::names::FindingName;

/// An assumption no step discharges, and the steps that take it up.
#[derive(Debug)]
pub(super) struct Undischarged {
    pub(super) id: String,
    assumed_in: Vec<String>,
}

/// What the structure does not bear out of what the steps say of themselves, each list in order of id.
#[derive(Debug, Default)]
pub(super) struct NotAsStated {
    pub(super) undischarged: Vec<Undischarged>,
    /// The assumptions no step discharges that are held on purpose.
    pub(super) held_on_purpose: Vec<String>,
    pub(super) generalizations: Vec<(String, GeneralizationReading)>,
    pub(super) independence: Vec<IndependenceReading>,
}

const UNDISCHARGED: &str = concat!(
    "A step takes this up as an assumption (a supposition for the sake of argument, an induction \
     hypothesis), and no step resting on it discharges it, so every claim above it reads `conditional`, never proven. \
     Either the step that closes the argument ",
    ours!(how_an_assumption_is_discharged),
    " a reductio concluding the \
     negation, an induction step concluding the implication), or it is not an assumption but a premise the reasoning \
     really rests on. If it is held ON PURPOSE and never to be discharged, ",
    ours!(how_an_assumption_is_held),
    " `principle` (an argument's chosen starting point) or `model` (a model's idealization) — \
     and it is counted as held on purpose, not as a gap, while what rests on it still reads conditional on it."
);

const GENERALIZES: &str = "A step that generalizes over a variable holds only when nothing it rests on fixes that \
     variable — a record about one value proves nothing for an arbitrary one — and when no assumption still open at the \
     step names it: a hypothesis about F must be discharged before the proof generalizes over F (the eigenvariable \
     rule). An open assumption that declares no `variables` leaves that unanswerable. The step reads unknown, and its \
     conclusion unsupported, until the premise is replaced by one about an arbitrary value, the assumption is discharged \
     on this step or one beneath it (or declares its variables), or the step stops generalizing over it.";

const NOT_INDEPENDENT: &str = "Two lines of reasoning are stated independent, and the structure does not bear it out: \
     they rest on a common step, cited foundation or premise that nothing named in `independent_except` accounts for, so \
     losing it costs both. Name what they share there (the lines are independent apart from it), or withdraw the \
     statement.";

const CIRCULAR: &str = "A step whose premise is proven equivalent to what it concludes (an EQUIVALENT_TO edge, at any \
     distance) or is the same formula only restates the gap it would close: a lemma equivalent to a conjecture closes \
     the conjecture's hole by assuming it. Whether it begs the question is the owner's call: replace the premise with one \
     that is not equivalent, keep it and say why, or record the step as speculation that was tested and dropped.";

const CASES_OPEN: &str = concat!(
    "A proof by cases holds only when its cases cover every possibility, and that is the owner's \
     word or a checker's, never flo2-core's. The step names its `cases` and no `cases_exhaustive`, so it does not hold. \
     Name the record that says the cases are all the cases ",
    ours!(how_cases_are_exhaustive),
    " a statement taken as \
     given, a computed check, or a shown lemma), or ask the owner."
);

const INCONSISTENT: &str = "A falsum (a contradiction) is derived and no assumption open beneath it can be discharged to \
     explain it: the foundations it rests on contradict each other. Every claim the design draws from them is in question \
     until one of them is withdrawn or corrected — the owner's call.";

impl Reasoning<'_> {
    /// Where what the steps say of themselves is not borne out, read once for a commit.
    pub(super) fn not_as_stated(&self) -> Result<&NotAsStated, ChecksError> {
        if let Some(found) = self.known.whole.not_as_stated.get() {
            return Ok(found);
        }
        let found = self.read_not_as_stated()?;
        Ok(self.known.whole.not_as_stated.get_or_init(|| found))
    }

    fn read_not_as_stated(&self) -> Result<NotAsStated, ChecksError> {
        let steps = self.steps()?;
        let mut found = NotAsStated::default();
        let mut assumed_in: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for step in &steps.all {
            for premise in step.premises.iter().filter(|p| p.assumed) {
                let taken_up = assumed_in.entry(&premise.id).or_default();
                taken_up.push(step.id.clone());
            }
        }
        for (id, assumed_in) in assumed_in {
            self.goes_on()?;
            if self.counts_nowhere(id)? || self.is_discharged_above(id, &assumed_in)? {
                continue;
            }
            let id = id.to_string();
            if self.is_held_on_purpose(&id)? {
                found.held_on_purpose.push(id);
            } else {
                found.undischarged.push(Undischarged { id, assumed_in });
            }
        }
        for step in &steps.all {
            self.goes_on()?;
            if step.generalizes {
                let reading = Evaluation::new(self).step(&step.id, DEPTH)?;
                let not_holding = reading.generalization.filter(|g| !g.holds);
                let named = not_holding.map(|g| (step.id.clone(), g));
                found.generalizations.extend(named);
            }
            if step.states_independence {
                let stated = self.independence_of(&step.id)?;
                found
                    .independence
                    .extend(stated.into_iter().filter(|i| !i.holds));
            }
        }
        Ok(found)
    }

    /// Whether a step that discharges the assumption is one that takes it up, or rests on one: a walk down from each step
    /// that names it.
    fn is_discharged_above(&self, id: &str, assumed_in: &[String]) -> Result<bool, ChecksError> {
        for step in self.discharging(id)? {
            if self.rests_on_a_step_of(&step, assumed_in)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The findings of reasoning that is not as stated (reflow2's `reasoning_not_as_stated`), kind after kind.
    pub(crate) fn reasoning_not_as_stated(&self) -> Result<Vec<Finding>, ChecksError> {
        let Some(debt) = self.debt()? else {
            return Ok(Vec::new());
        };
        let stated = self.not_as_stated()?;
        let mut found = Vec::new();
        found.extend(stated.undischarged.iter().map(undischarged));
        found.extend(stated.generalizations.iter().map(not_general));
        found.extend(stated.independence.iter().map(not_independent));
        for circular in self.circular_steps()? {
            // One that was withdrawn restates nothing and is restated by nothing.
            if !self.counts_nowhere(&circular.conclusion)?
                && !self.counts_nowhere(&circular.premise)?
            {
                found.push(restating(circular));
            }
        }
        found.extend(of_the_debt(debt));
        Ok(found)
    }
}

/// More than a confirmation owed, and less than a broken build.
fn finding(
    affected: impl IntoIterator<Item = String>,
    title: String,
    description: &str,
    evidence: String,
) -> Finding {
    let affected: BTreeSet<String> = affected.into_iter().collect();
    Finding::new(
        FindingName::ReasoningNotAsStated,
        Scope::Project,
        0.5,
        title,
        description,
        affected.into_iter().collect(),
        2,
        evidence,
    )
}

fn undischarged(of: &Undischarged) -> Finding {
    let steps = of.assumed_in.iter().cloned();
    finding(
        steps.chain([of.id.clone()]),
        format!(
            "'{}' is assumed and never discharged: what rests on it holds only under it",
            of.id
        ),
        UNDISCHARGED,
        format!(
            "assumed in {}; discharged by no step",
            of.assumed_in.join(", ")
        ),
    )
}

fn not_general((step, g): &(String, GeneralizationReading)) -> Finding {
    let ids = |of: &[FixedBy]| of.iter().map(|f| f.id.clone()).collect::<Vec<_>>();
    let mut affected = vec![step.clone()];
    affected.extend(ids(&g.fixed_by));
    affected.extend(ids(&g.named_by_open_assumptions));
    affected.extend(g.undeclared_open_assumptions.iter().cloned());
    let fixes = g.fixed_by.iter();
    let mut why: Vec<String> = fixes
        .map(|f| format!("{} fixes {}", f.id, f.fixes.join(", ")))
        .collect();
    why.extend(g.named_by_open_assumptions.iter().map(|f| {
        format!(
            "{} is an assumption still open at the step and names {}",
            f.id,
            f.fixes.join(", ")
        )
    }));
    why.extend(
        g.undeclared_open_assumptions.iter().map(|a| {
            format!("{a} is an assumption still open at the step and declares no variables")
        }),
    );
    let over = g.over.join(", ");
    let title = if g.fixed_by.is_empty() {
        format!("'{step}' generalizes over {over} while an assumption still open at it names it")
    } else {
        format!("'{step}' generalizes over {over}, which something it rests on fixes")
    };
    finding(affected, title, GENERALIZES, why.join("; "))
}

fn not_independent(i: &IndependenceReading) -> Finding {
    let mut affected = vec![i.step.clone(), i.of.clone()];
    for shared in [&i.shared_steps, &i.shared_citations, &i.shared_premises] {
        affected.extend(shared.iter().cloned());
    }
    let what = if i.shared_steps.is_empty() {
        "a premise"
    } else {
        "a step"
    };
    finding(
        affected,
        format!(
            "'{}' is stated independent of '{}', and the two lines share {what}",
            i.step, i.of
        ),
        NOT_INDEPENDENT,
        i.why.clone(),
    )
}

fn restating(c: Circular) -> Finding {
    let title = format!(
        "'{}' is circular: its premise '{}' is equivalent to its conclusion '{}'",
        c.step, c.premise, c.conclusion
    );
    finding([c.step, c.conclusion, c.premise], title, CIRCULAR, c.why)
}

/// The two kinds reflow2 makes of the first that the debt names.
fn of_the_debt(debt: &ReasoningDebt) -> Vec<Finding> {
    let cases = debt.cases_not_declared_exhaustive_ids.iter().map(|step| {
        finding(
            [step.clone()],
            format!("'{step}' splits on cases that nothing declares exhaustive"),
            CASES_OPEN,
            format!("cases named on {step}; no cases_exhaustive"),
        )
    });
    let inconsistent = debt.inconsistency_ids.iter().map(|falsum| {
        finding(
            [falsum.clone()],
            format!("'{falsum}' is a contradiction derived under no assumption"),
            INCONSISTENT,
            format!("{falsum} reads inconsistent"),
        )
    });
    cases.chain(inconsistent).collect()
}
