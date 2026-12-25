//! What a step's own structure asks of it beside its premises: that the cases it splits on are declared exhaustive,
//! that the record stating its rule holds, and that nothing fixes the variable it generalizes over.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (those parts of `step_reading`, and `generalization_reading`), with its
//! words. Nothing differs.

use std::collections::BTreeSet;
use std::rc::Rc;

use super::lines::Condition;
use super::links::Reasoning;
use super::reading::{CasesReading, FixedBy, GeneralizationReading, RuleNodeReading, StepReading};
use super::rules::Truth;
use super::says;
use super::step::{Stated, Work};
use super::truth::Evaluation;
use crate::check::ChecksError;

/// What lies beneath a step that says something of the variables it generalizes over.
#[derive(Default)]
pub(super) struct Fixed {
    fixed_by: Vec<FixedBy>,
    mentioned_by: Vec<String>,
}

impl Evaluation<'_, '_> {
    /// A case split holds only when a record declares its cases exhaustive, and while that record holds: the owner's
    /// word or a checker's, never a judgement made here.
    pub(super) fn cases_hold(
        &mut self,
        stated: &Stated,
        depth: usize,
        reading: &mut StepReading,
        work: &mut Work,
    ) -> Result<(), ChecksError> {
        if stated.cases.is_empty() {
            return Ok(());
        }
        let cases = stated.cases.join(", ");
        let (truth, why) = match &stated.cases_exhaustive {
            None => (
                None,
                format!(
                    "it splits on the cases {cases} and nothing declares them exhaustive: name the record saying they \
                     cover every possibility in `cases_exhaustive` (the owner's word, or a checker's)"
                ),
            ),
            // A supposition holds inside the argument, and is carried until a step discharges it.
            Some(by) if self.of.is_supposition(by)? => {
                work.beside.push(vec![Condition::assuming(by)]);
                self.holds_under(&[Condition::assuming(by)]);
                (
                    Some(Truth::Holds),
                    format!(
                        "the cases {cases} are declared exhaustive by {by}, a disjunction assumed in the argument: \
                         read as assumed here, so the split holds under it until a step discharges it"
                    ),
                )
            }
            Some(by) => {
                let r = self.truth(by, depth - 1)?;
                reading.lines_capped |= r.lines_capped;
                work.beside.push(r.lines);
                (
                    Some(r.truth),
                    format!(
                        "the cases {cases} are declared exhaustive by {by}, which {}: {}",
                        r.truth.as_str(),
                        r.why
                    ),
                )
            }
        };
        let declared = truth.is_some();
        let gate = truth.unwrap_or(Truth::Unknown);
        if gate != Truth::Holds {
            work.gated = true;
            if reading.verdict == Truth::Holds || gate == Truth::Fails {
                reading.verdict = gate;
            }
            let needs = if declared {
                "while its cases are"
            } else {
                "when its cases are declared"
            };
            reading.noting(format!("a case split holds only {needs} exhaustive; {why}"));
        }
        reading.cases = Some(CasesReading {
            cases: stated.cases.clone(),
            declared,
            exhaustive_by: stated.cases_exhaustive.clone(),
            truth,
            why,
        });
        Ok(())
    }

    /// A step holds only while the record that states its rule does. What that holds under is carried like a
    /// premise's; it is never a premise.
    pub(super) fn rule_holds(
        &mut self,
        stated: &Stated,
        depth: usize,
        reading: &mut StepReading,
        work: &mut Work,
    ) -> Result<(), ChecksError> {
        let Some(id) = &stated.rule_node else {
            return Ok(());
        };
        let r = self.truth(id, depth - 1)?;
        reading.lines_capped |= r.lines_capped;
        if r.truth == Truth::Holds {
            work.beside.push(r.lines);
        } else {
            work.gated = true;
            if reading.verdict == Truth::Holds {
                reading.verdict = Truth::Unknown;
            }
            reading.noting(format!(
                "its rule {id} does not hold ({}): {}; a step holds only while its rule does",
                r.truth.as_str(),
                r.why
            ));
        }
        reading.rule_node = Some(RuleNodeReading {
            id: id.clone(),
            truth: r.truth,
            why: r.why,
        });
        Ok(())
    }
}

impl Reasoning<'_> {
    /// Check the step's generalization over the variables, `open` being the assumptions still open at it.
    pub(super) fn generalizes(
        &self,
        over: &[String],
        open: &BTreeSet<String>,
        reading: &mut StepReading,
        work: &mut Work,
    ) -> Result<(), ChecksError> {
        let g = self.generalization(&reading.inference, over, open)?;
        if !g.holds {
            let mut reasons: Vec<String> = g
                .fixed_by
                .iter()
                .map(|f| format!("{} fixes {}", f.id, f.fixes.join(", ")))
                .collect();
            reasons.extend(g.named_by_open_assumptions.iter().map(|f| {
                format!(
                    "{} is an assumption still open at this step and names {}",
                    f.id,
                    f.fixes.join(", ")
                )
            }));
            reasons.extend(g.undeclared_open_assumptions.iter().map(|a| {
                format!(
                    "{a} is an assumption still open at this step and declares no `variables`, so whether it names \
                     one cannot be told (an empty list says it names none)"
                )
            }));
            work.gated = true;
            if reading.verdict == Truth::Holds {
                reading.verdict = Truth::Unknown;
            }
            reading.noting(format!(
                "it generalizes over {}, and {}: a step generalizes only over a variable nothing it rests on fixes \
                 and no assumption still open at it names (discharge the assumption first, on this step or one \
                 beneath it)",
                over.join(", "),
                reasons.join("; ")
            ));
        }
        reading.generalization = Some(g);
        Ok(())
    }

    fn generalization(
        &self,
        step: &str,
        over: &[String],
        open: &BTreeSet<String>,
    ) -> Result<GeneralizationReading, ChecksError> {
        let fixed = self.fixed_beneath(step, over)?;
        let mut named_by_open_assumptions = Vec::new();
        let mut undeclared_open_assumptions = Vec::new();
        for id in open {
            let held = self.held(id)?;
            let Some(names) = held.and_then(|r| says::named_variables(&r.properties)) else {
                undeclared_open_assumptions.push(id.clone());
                continue;
            };
            let named: Vec<String> = over
                .iter()
                .filter(|v| names.contains(*v))
                .cloned()
                .collect();
            if !named.is_empty() {
                named_by_open_assumptions.push(FixedBy {
                    id: id.clone(),
                    fixes: named,
                });
            }
        }
        Ok(GeneralizationReading {
            over: over.to_vec(),
            holds: fixed.fixed_by.is_empty()
                && named_by_open_assumptions.is_empty()
                && undeclared_open_assumptions.is_empty(),
            fixed_by: fixed.fixed_by.clone(),
            named_by_open_assumptions,
            undeclared_open_assumptions,
            mentioned_by: fixed.mentioned_by.clone(),
        })
    }

    /// What lies beneath the step and fixes or mentions one of the variables it generalizes over. It is a walk to the
    /// ground and rests on the links alone, so it is made once for a step.
    fn fixed_beneath(&self, step: &str, over: &[String]) -> Result<Rc<Fixed>, ChecksError> {
        if let Some(fixed) = self.fixed.borrow().get(step) {
            return Ok(Rc::clone(fixed));
        }
        let is_one = |name: &str| over.iter().any(|v| v == name);
        let mut found = Fixed::default();
        for id in self.beneath_step(step)? {
            let Some(r) = self.held(&id)? else {
                continue;
            };
            let mut fixes = says::list(&r.properties, "fixes");
            fixes.retain(|f| is_one(says::fixed_variable(f)));
            if !fixes.is_empty() {
                found.fixed_by.push(FixedBy {
                    id: id.clone(),
                    fixes,
                });
            }
            if says::list(&r.properties, "variables")
                .iter()
                .any(|v| is_one(v))
            {
                found.mentioned_by.push(id);
            }
        }
        let found = Rc::new(found);
        self.fixed
            .borrow_mut()
            .insert(step.to_string(), Rc::clone(&found));
        Ok(found)
    }
}
