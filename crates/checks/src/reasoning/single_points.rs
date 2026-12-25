//! The single points of failure of a whole design's reasoning: a record that every line of a claim rests on, so that the
//! claim falls with it however many lines it seems to have. Each is a value of the kind the defect checks give, and the
//! checks that run ([`crate::defects`]) do not hold them yet.
//!
//! Only a claim that holds on two lines or more is asked, since one line promises no second; and only a record that some
//! step concludes is named, since what every line starts from is the foundation and no weak point. Of several that lie
//! beneath each other the nearest to the claim is named, because the others fall with it. Each is tried and not guessed:
//! the claim is read again with the record counted as lost.
//!
//! What each line rests on is walked for each such claim. A record that several claims are to be tried without is lost
//! once for all of them, so that what they share beneath them is read once for it and not once for each claim.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`reasoning_single_points`) and the part of `heal.rs` that reports them,
//! with their words. Nothing differs but what a claim reads.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::ground_up::{Place, Steps};
use super::links::Reasoning;
use super::rules::{DEPTH, Truth};
use super::truth::Evaluation;
use super::what_if::WhatIf;
use crate::check::ChecksError;
use crate::defects::{Category, Defect, Severity};

const A_JUDGEMENT: &str = "No mechanical repair. A line that does not rest on it is new reasoning, or the shared step is \
     the foundation every line needs — which only the owner can say.";

/// A claim that holds on two lines or more.
struct Asked<'s> {
    claim: &'s str,
    lines: Vec<Place>,
    /// The records that every line rests on and some step concludes, nearest to the claim first.
    shared: Vec<&'s str>,
    /// Those of them without which the claim does not hold.
    needed: HashSet<&'s str>,
}

impl Reasoning<'_> {
    /// Every single point of failure of the reasoning, claim after claim in order of id.
    pub(crate) fn single_points(&self) -> Result<Vec<Defect>, ChecksError> {
        let steps = self.steps()?;
        let mut asked = Vec::new();
        for claim in &steps.conclusions {
            if steps.concluding(claim).len() < 2 {
                continue;
            }
            self.goes_on()?;
            let lines = self.lines_that_hold(claim, steps)?;
            if lines.len() > 1 {
                asked.push(Asked {
                    claim,
                    shared: shared_by(&lines, claim, steps),
                    lines,
                    needed: HashSet::new(),
                });
            }
        }
        self.try_without(&mut asked)?;
        let mut found = Vec::new();
        for of in &asked {
            self.goes_on()?;
            for point in nearest(of, steps) {
                found.push(reported(point, of.claim, &of.lines, steps));
            }
        }
        Ok(found)
    }

    /// Lose each record that lines share, and read again each claim whose lines share it.
    fn try_without(&self, asked: &mut [Asked<'_>]) -> Result<(), ChecksError> {
        let mut sharing: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (place, of) in asked.iter().enumerate() {
            for id in &of.shared {
                sharing.entry(id).or_default().push(place);
            }
        }
        for (id, claims) in sharing {
            let without = WhatIf::losing(self, BTreeSet::from([id.to_string()]));
            for place in claims {
                self.goes_on()?;
                if without.truth(asked[place].claim)? != Truth::Holds {
                    asked[place].needed.insert(id);
                }
            }
        }
        Ok(())
    }

    /// The steps that conclude the claim and hold; none when the claim itself does not hold.
    fn lines_that_hold(&self, claim: &str, steps: &Steps) -> Result<Vec<Place>, ChecksError> {
        let mut evaluation = Evaluation::new(self);
        let mut lines = Vec::new();
        if evaluation.truth(claim, DEPTH)?.truth != Truth::Holds {
            return Ok(lines);
        }
        for line in steps.concluding(claim) {
            if evaluation.step(&steps.all[*line].id, DEPTH)?.verdict == Truth::Holds {
                lines.push(*line);
            }
        }
        Ok(lines)
    }
}

/// The records every one of the lines rests on and some step concludes, nearest first.
fn shared_by<'s>(lines: &[Place], claim: &str, steps: &'s Steps) -> Vec<&'s str> {
    let mut carries: HashMap<&str, usize> = HashMap::new();
    let mut nearest_first = Vec::new();
    for line in lines {
        nearest_first = steps.records_beneath(&[*line]);
        for id in &nearest_first {
            *carries.entry(id).or_default() += 1;
        }
    }
    nearest_first.retain(|id| {
        *id != claim && carries[id] == lines.len() && !steps.concluding(id).is_empty()
    });
    nearest_first
}

/// Of the records the claim needs, those that lie beneath no other of them, in order of id.
fn nearest<'s>(of: &Asked<'s>, steps: &Steps) -> BTreeSet<&'s str> {
    let mut beneath_a_point: HashSet<&str> = HashSet::new();
    let mut points = BTreeSet::new();
    for id in of.shared.iter().filter(|id| of.needed.contains(*id)) {
        if beneath_a_point.contains(id) {
            continue;
        }
        let beneath: HashSet<&str> = steps
            .records_beneath(steps.concluding(id))
            .into_iter()
            .collect();
        // In a circle each is beneath the other, and when both are points neither is the nearest.
        let in_a_circle = beneath.contains(id)
            && of.needed.iter().any(|other| {
                other != id
                    && beneath.contains(other)
                    && steps.records_beneath(steps.concluding(other)).contains(id)
            });
        if !in_a_circle {
            points.insert(*id);
        }
        beneath_a_point.extend(beneath.into_iter().filter_map(|b| of.needed.get(b)));
    }
    points
}

fn reported(point: &str, claim: &str, lines: &[Place], steps: &Steps) -> Defect {
    let lines: Vec<&str> = lines.iter().map(|l| steps.all[*l].id.as_str()).collect();
    Defect::new(
        Category::SinglePointOfFailure,
        Severity::Warning,
        format!(
            "every line of reasoning concluding '{claim}' ({}) rests on '{point}' — losing it leaves '{claim}' \
             unsupported: a single point of failure in the reasoning",
            lines.join(", ")
        ),
        None,
        Some(A_JUDGEMENT.to_string()),
        vec![point.to_string(), claim.to_string()],
    )
}
