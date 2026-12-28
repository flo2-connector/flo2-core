//! How much of the design is confirmed, checked, built and delivered: the certainty of its requirements and its
//! verification, realization and delivery coverage, each a count, never a finding.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`certainty_of`, `requirement_certainty_breakdown`,
//! `verification_coverage`, `realization_coverage`, `delivery_coverage`), `verify.rs` (`capability_verification`,
//! `has_runnable_passing_verification`) and `detect.rs` (`owner_claims_built`). A requirement a step of reasoning
//! concludes counts among the satisfied, and is delivered by the step's rule.
//!
//! What an accepted decision has withdrawn is in none of these counts, neither among what is counted nor among what
//! it is counted of (the owner's word of 2026-12-23); reflow2 counts it as any other, but for one reading of
//! delivery. Neither is a requirement marked `dropped`. In the certainty of the requirements, whose four counts are
//! every requirement, both are among those decided out.

use graph::Reader;
use schema::names;
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{into, text};
use crate::gaps::deliveries::Deliveries;
use crate::gaps::delivery::Standing;
use crate::gaps::stands::Stands;
use crate::gaps::unrealized_capabilities::a_component_says_it_is_built;
use crate::shared::live_records;

/// How firmly the requirements stand, from each one's status and provenance (reflow2's `CertaintyBreakdown`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CertaintyBreakdown {
    /// Accepted or met: the user said yes.
    pub user_confirmed: usize,
    /// Stated and not yet confirmed.
    pub asserted: usize,
    /// Read back out of an existing system and not yet confirmed.
    pub recovered: usize,
    /// Deferred, dropped or withdrawn: decided out.
    pub settled_out: usize,
    /// Of those, how many an accepted decision has withdrawn. flo2-core's own (interface 10, section 11), and absent when
    /// it is none.
    #[serde(skip_serializing_if = "is_zero")]
    pub withdrawn: usize,
}

/// How much of the design carries its own check (reflow2's `VerificationCoverage`).
#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Serialize)]
pub struct VerificationCoverage {
    /// Every capability that stands.
    pub capabilities: usize,
    /// With a passing check of its own.
    pub capabilities_verified: usize,
    /// With none of its own, and a component it is allocated to has one.
    pub capabilities_component_verified: usize,
    /// Of the verified, how many rest on a check a file implements.
    pub capabilities_verified_by_runnable_check: usize,
    /// Every artifact that stands.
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
#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Serialize)]
pub struct RealizationCoverage {
    /// Every capability that stands.
    pub capabilities: usize,
    /// A file realizes it, or a component it is allocated to.
    pub realized: usize,
    /// Not realized, and a component it is allocated to is marked built.
    pub built_but_unmodelled: usize,
    /// Marked `planned` with nothing of its own, and a file realizes a component it is allocated to: counted in neither of
    /// the two above. flo2-core's own (interface 10, section 11), absent when there is none.
    #[serde(skip_serializing_if = "is_zero")]
    pub planned_with_a_built_part: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// How much of the intent is delivered, worked out from its links (reflow2's `DeliveryCoverage`). The last four counts are
/// flo2-core's own (interface 10, section 11), each absent when it is none, so a design whose links all say how much
/// they cover reads as it does in reflow2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DeliveryCoverage {
    /// Every requirement neither dropped nor withdrawn.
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
pub(crate) fn requirement_certainty(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<CertaintyBreakdown, ChecksError> {
    let mut n = [0usize; 4];
    let mut withdrawn = 0usize;
    for r in view.records_of_type(names::record::REQUIREMENT)? {
        let r = r?;
        let at = match views.is_withdrawn(&r.id)? {
            true => {
                withdrawn += 1;
                3
            }
            false => certainty(&r.properties),
        };
        n[at] += 1;
    }
    Ok(CertaintyBreakdown {
        user_confirmed: n[0],
        asserted: n[1],
        recovered: n[2],
        settled_out: n[3],
        withdrawn,
    })
}

/// Whether a passing check verifies the record and a file implements that check, both standing (reflow2's
/// `has_runnable_passing_verification`).
fn has_runnable_passing_check(stands: Stands<'_>, id: &str) -> Result<bool, ChecksError> {
    for check in stands.passing_checks(id, &mut Vec::new())? {
        let files = stands.far_ends(&check.id, names::link::IMPLEMENTS)?;
        if !files.stand.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The verification coverage (reflow2's `verification_coverage`).
pub(crate) fn verification_coverage(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<VerificationCoverage, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut v = VerificationCoverage {
        capabilities: 0,
        capabilities_verified: 0,
        capabilities_component_verified: 0,
        capabilities_verified_by_runnable_check: 0,
        artifacts: 0,
        artifacts_verified: 0,
    };
    for cap in live_records(view, views, names::record::CAPABILITY)? {
        v.capabilities += 1;
        if stands.is_checked(&cap.id)? {
            v.capabilities_verified += 1;
            if has_runnable_passing_check(stands, &cap.id)? {
                v.capabilities_verified_by_runnable_check += 1;
            }
            continue;
        }
        for part in stands.near_ends(&cap.id, names::link::ALLOCATED_TO)?.stand {
            if stands.is_checked(&part)? {
                v.capabilities_component_verified += 1;
                break;
            }
        }
    }
    for art in live_records(view, views, names::record::ARTIFACT)? {
        v.artifacts += 1;
        if stands.is_checked(&art.id)? {
            v.artifacts_verified += 1;
        }
    }
    Ok(v)
}

/// The realization coverage (reflow2's `realization_coverage`).
pub(crate) fn realization_coverage(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<RealizationCoverage, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut c = RealizationCoverage {
        capabilities: 0,
        realized: 0,
        built_but_unmodelled: 0,
        planned_with_a_built_part: 0,
    };
    for cap in live_records(view, views, names::record::CAPABILITY)? {
        c.capabilities += 1;
        if stands.is_built(&cap.id)? {
            c.realized += 1;
        } else if stands.is_built_but_for(&cap.id, &mut Vec::new(), &mut Vec::new())? {
            c.planned_with_a_built_part += 1;
        } else if a_component_says_it_is_built(stands, &cap.id)? {
            c.built_but_unmodelled += 1;
        }
    }
    Ok(c)
}

/// The delivery coverage (reflow2's `delivery_coverage`). How each requirement stands is the one reading of delivery
/// (`gaps::delivery`).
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
        let standing = deliveries.standing(&req.id)?;
        if matches!(standing, Standing::NotWanted(_)) {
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
        // One that a step concludes is carried by the step's rule, and so is it with a split.
        if all
            || !deliveries.pieces(&req.id)?.stand.is_empty()
            || deliveries.is_concluded(&req.id)?
        {
            d.satisfied += 1;
        } else if nothing {
            d.satisfied_not_said += 1;
        }
        let by = match standing {
            Standing::Delivered(by) => by,
            Standing::NotSaid(_) => {
                d.not_said += 1;
                continue;
            }
            Standing::InPart(_) => {
                d.in_part += 1;
                continue;
            }
            Standing::Not | Standing::NotWanted(_) => continue,
        };
        if text(&req.properties, "provenance").unwrap_or("authored") == "inferred" {
            d.inferred_only += 1;
        } else {
            d.delivered += 1;
        }
        if !deliveries.rests_on(&req.id, &by)?.is_empty() {
            d.on_a_check_that_shows_less += 1;
        }
    }
    Ok(d)
}
