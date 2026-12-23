//! How much of the design is confirmed, checked, built and delivered: the certainty of its requirements and its
//! verification, realization and delivery coverage, each a count, never a finding.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`certainty_of`, `requirement_certainty_breakdown`,
//! `verification_coverage`, `realization_coverage`, `delivery_coverage`), `verify.rs` (`capability_verification`,
//! `has_runnable_passing_verification`) and `detect.rs` (`owner_claims_built`). A requirement a step of reasoning
//! concludes is counted through its satisfying and decomposing links only, as every other one is: reflow2 reads the
//! step's rule instead, which needs the evaluator (detailed design 7, choice C1).

use graph::Reader;
use schema::names;
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{has_passing_verification, into, out_of, text};
use crate::gaps::delivery::{Deliveries, Standing, capability_is_realized, decomposed_children};

/// How firmly the requirements stand, from each one's status and provenance (reflow2's `CertaintyBreakdown`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CertaintyBreakdown {
    /// Accepted or met: the user said yes.
    pub user_confirmed: usize,
    /// Stated and not yet confirmed.
    pub asserted: usize,
    /// Read back out of an existing system and not yet confirmed.
    pub recovered: usize,
    /// Deferred or dropped: decided out.
    pub settled_out: usize,
}

/// How much of the design carries its own check (reflow2's `VerificationCoverage`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct VerificationCoverage {
    /// Every capability.
    pub capabilities: usize,
    /// With a passing check of its own.
    pub capabilities_verified: usize,
    /// With none of its own, and a component it is allocated to has one.
    pub capabilities_component_verified: usize,
    /// Of the verified, how many rest on a check a file implements.
    pub capabilities_verified_by_runnable_check: usize,
    /// Every artifact.
    pub artifacts: usize,
    /// With a passing check of its own.
    pub artifacts_verified: usize,
}

impl VerificationCoverage {
    /// Whether there is nothing to report.
    pub fn is_empty(&self) -> bool {
        self.capabilities == 0 && self.artifacts == 0
    }
}

/// How much of the design has something built for it (reflow2's `RealizationCoverage`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RealizationCoverage {
    /// Every capability.
    pub capabilities: usize,
    /// A file realizes it, or a component it is allocated to.
    pub realized: usize,
    /// Not realized, and a component it is allocated to is marked built.
    pub built_but_unmodelled: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// How much of the intent is delivered, worked out from its links (reflow2's `DeliveryCoverage`). The last four counts are
/// flo2-core's own (interface 10, section 11), each absent when it is none, so a design whose links all say how much
/// they cover reads as it does in reflow2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DeliveryCoverage {
    /// Every requirement not dropped.
    pub requirements: usize,
    /// With something said to cover all of it, or split into requirements.
    pub satisfied: usize,
    /// Covered whole by a built and checked capability, by several a person has said are all of it together, or split
    /// into requirements all delivered.
    pub delivered: usize,
    /// Delivered, but the requirement itself was recovered by inference.
    pub inferred_only: usize,
    /// Satisfying links whose coverage says partial or planned.
    pub partially_satisfied: usize,
    /// Satisfying links from a capability an accepted decision withdrew.
    pub satisfied_only_by_discontinued: usize,
    /// With something that satisfies it, whose link does not say how much of it is covered; not among `satisfied`.
    #[serde(skip_serializing_if = "is_zero")]
    pub satisfied_not_said: usize,
    /// It would read delivered if what does not say how much it covers were all of it; not among `delivered`.
    #[serde(skip_serializing_if = "is_zero")]
    pub not_said: usize,
    /// What is built and checked covers a part of it; not among `delivered`.
    #[serde(skip_serializing_if = "is_zero")]
    pub in_part: usize,
    /// Delivered, on a check that says what it did not show.
    #[serde(skip_serializing_if = "is_zero")]
    pub on_a_check_that_shows_less: usize,
}

/// A requirement's certainty, by its status and then its provenance (reflow2's `certainty_of`).
fn certainty(properties: &graph::Properties) -> usize {
    match text(properties, "status").unwrap_or("proposed") {
        "accepted" | "met" => 0,
        "deferred" | "dropped" => 3,
        _ => match text(properties, "provenance").unwrap_or("authored") {
            "inferred" | "reconciled" | "healed" => 2,
            _ => 1,
        },
    }
}

/// The certainty of every requirement (reflow2's `requirement_certainty_breakdown`).
pub(crate) fn requirement_certainty(view: &dyn Reader) -> Result<CertaintyBreakdown, ChecksError> {
    let mut n = [0usize; 4];
    for r in view.records_of_type(names::record::REQUIREMENT)? {
        n[certainty(&r?.properties)] += 1;
    }
    Ok(CertaintyBreakdown {
        user_confirmed: n[0],
        asserted: n[1],
        recovered: n[2],
        settled_out: n[3],
    })
}

/// Whether a passing check verifies the record and a file implements that check (reflow2's
/// `has_runnable_passing_verification`).
fn has_runnable_passing_verification(view: &dyn Reader, id: &str) -> Result<bool, ChecksError> {
    for l in into(view, id, names::link::VERIFIES)? {
        let passing = view
            .record(names::record::VERIFICATION, &l.from)?
            .is_some_and(|v| text(&v.properties, "status") == Some("passing"));
        if passing && !into(view, &l.from, names::link::IMPLEMENTS)?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The verification coverage (reflow2's `verification_coverage`).
pub(crate) fn verification_coverage(
    view: &dyn Reader,
) -> Result<VerificationCoverage, ChecksError> {
    let mut v = VerificationCoverage {
        capabilities: 0,
        capabilities_verified: 0,
        capabilities_component_verified: 0,
        capabilities_verified_by_runnable_check: 0,
        artifacts: 0,
        artifacts_verified: 0,
    };
    for cap in view.records_of_type(names::record::CAPABILITY)? {
        let cap = cap?;
        v.capabilities += 1;
        if has_passing_verification(view, &cap.id)? {
            v.capabilities_verified += 1;
            if has_runnable_passing_verification(view, &cap.id)? {
                v.capabilities_verified_by_runnable_check += 1;
            }
            continue;
        }
        for l in out_of(view, &cap.id, names::link::ALLOCATED_TO)? {
            if has_passing_verification(view, &l.to)? {
                v.capabilities_component_verified += 1;
                break;
            }
        }
    }
    for art in view.records_of_type(names::record::ARTIFACT)? {
        let art = art?;
        v.artifacts += 1;
        if has_passing_verification(view, &art.id)? {
            v.artifacts_verified += 1;
        }
    }
    Ok(v)
}

/// Whether a component the capability is allocated to is marked realized or verified (reflow2's
/// `owner_claims_built`).
fn owner_claims_built(view: &dyn Reader, cap: &str) -> Result<bool, ChecksError> {
    for l in out_of(view, cap, names::link::ALLOCATED_TO)? {
        if view
            .record(names::record::COMPONENT, &l.to)?
            .is_some_and(|c| matches!(text(&c.properties, "status"), Some("realized" | "verified")))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The realization coverage (reflow2's `realization_coverage`).
pub(crate) fn realization_coverage(view: &dyn Reader) -> Result<RealizationCoverage, ChecksError> {
    let mut c = RealizationCoverage {
        capabilities: 0,
        realized: 0,
        built_but_unmodelled: 0,
    };
    for cap in view.records_of_type(names::record::CAPABILITY)? {
        let cap = cap?;
        c.capabilities += 1;
        if capability_is_realized(view, &cap.id)? {
            c.realized += 1;
        } else if owner_claims_built(view, &cap.id)? {
            c.built_but_unmodelled += 1;
        }
    }
    Ok(c)
}

/// The delivery coverage (reflow2's `delivery_coverage`). How each requirement stands is the one reading of delivery
/// (`gaps::delivery`), with the functions an accepted decision withdrew left out.
pub(crate) fn delivery_coverage(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<DeliveryCoverage, ChecksError> {
    let mut d = DeliveryCoverage {
        requirements: 0,
        satisfied: 0,
        delivered: 0,
        inferred_only: 0,
        partially_satisfied: 0,
        satisfied_only_by_discontinued: 0,
        satisfied_not_said: 0,
        not_said: 0,
        in_part: 0,
        on_a_check_that_shows_less: 0,
    };
    let deliveries = Deliveries::of(view, Some(views));
    for req in view.records_of_type(names::record::REQUIREMENT)? {
        let req = req?;
        if text(&req.properties, "status").unwrap_or("proposed") == "dropped" {
            continue;
        }
        d.requirements += 1;
        let (mut all, mut nothing) = (false, false);
        for l in into(view, &req.id, names::link::SATISFIES)? {
            if views.is_withdrawn(&l.from)? {
                d.satisfied_only_by_discontinued += 1;
                continue;
            }
            match text(&l.properties, "coverage") {
                Some("partial" | "planned") => d.partially_satisfied += 1,
                Some("full") => all = true,
                _ => nothing = true,
            }
        }
        if all || !decomposed_children(view, &req.id)?.is_empty() {
            d.satisfied += 1;
        } else if nothing {
            d.satisfied_not_said += 1;
        }
        let by = match deliveries.standing(&req.id)? {
            Standing::Delivered(by) => by,
            Standing::NotSaid(_) => {
                d.not_said += 1;
                continue;
            }
            Standing::InPart(_) => {
                d.in_part += 1;
                continue;
            }
            Standing::Not => continue,
        };
        if text(&req.properties, "provenance").unwrap_or("authored") == "inferred" {
            d.inferred_only += 1;
        } else {
            d.delivered += 1;
        }
        if !deliveries.rests_on(&by)?.is_empty() {
            d.on_a_check_that_shows_less += 1;
        }
    }
    Ok(d)
}
