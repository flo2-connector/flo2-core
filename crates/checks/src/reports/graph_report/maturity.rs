//! Where the design sits between function and structure: seven bands, each the share of one population that has
//! reached it, and the frontier, the lowest. A position, never a verdict.
//!
//! Drawn from reflow2 0.105.0's `maturity.rs` (`BANDS`, `maturity_report`), with its words, and reading the seams as
//! its `seam_sets` does at module level (`undeclared_seams`' `seam_sets`). Where a band's caveat points to a tool
//! flo2-core does not keep (`seam_coverage`), that sentence is left out (interface 10, rule 7 and section 8). The
//! sentence that points to `coverage_report` was left out the same way until build 5 step 14 served it, and is
//! reflow2's again.

use schema::names;
use std::collections::{BTreeSet, HashSet};

use graph::Reader;
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{into, out_of, text};
use crate::gaps::undeclared_seams::seam_sets;

/// One band of the trajectory (reflow2's `MaturityBand`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MaturityBand {
    /// Its place, from 1.
    pub order: usize,
    /// Its name.
    pub name: &'static str,
    /// What it asks.
    pub question: &'static str,
    /// How many of the population have reached it.
    pub present: usize,
    /// How many there are to reach it.
    pub population: usize,
    /// The share, or nothing when there is no population.
    pub ratio: Option<f64>,
    /// Why there is no population, when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// When the band reads low on a design that is not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caveat: Option<&'static str>,
}

/// The whole trajectory (reflow2's `MaturityProfile`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MaturityProfile {
    /// The seven bands, in order.
    pub bands: Vec<MaturityBand>,
    /// The lowest-scoring band, when any could be measured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frontier: Option<&'static str>,
    /// The later bands that score above it.
    pub ahead_of_frontier: Vec<&'static str>,
    /// What this reading cannot see.
    pub not_observed_about: Vec<String>,
    /// How to read it.
    pub notes: Vec<String>,
}

/// Each band's name, question and caveat, in order (reflow2's `BANDS`).
const BANDS: [(&str, &str, Option<&str>); 7] = [
    (
        "intent",
        "Of the requirements still live, how many carry the user's own word — accepted or met rather than merely \
         asserted?",
        None,
    ),
    (
        "function",
        "Of the requirements still live, how many have a Capability that SATISFIES them?",
        None,
    ),
    (
        "allocation",
        "Of the capabilities, how many are placed in a Component?",
        None,
    ),
    (
        "seams",
        "Of the couplings between two Components, how many run through a declared Interface that one provides and \
         the other consumes?",
        Some(
            "Answered at MODULE level. A design that declares its contracts at a HIGHER boundary — subsystem, \
             system — reads low here and may be fully covered one altitude up.",
        ),
    ),
    (
        "realization",
        "Of the capabilities, how many have an Artifact that REALIZES them?",
        Some(
            "Counts only capabilities some Artifact points at. A file nobody has REGISTERED is invisible here, so \
             a design that is fully built and has never run link-artifacts reads low. `coverage_report` names \
             the files no Artifact points at.",
        ),
    ),
    (
        "assurance",
        "Of the capabilities, how many carry a Verification that is actually PASSING?",
        Some(
            "Counts a capability's OWN passing check. One proven only at its COMPONENT's granularity is not \
             counted, so a design that deliberately checks at the component boundary reads low while being \
             checked.",
        ),
    ),
    (
        "operation",
        "Of the releases, how many reached an Environment?",
        Some(
            "Counts releases with a DEPLOYED_TO edge to a declared Environment. A design that has never modelled an \
             Environment reads zero here however much of it is actually running.",
        ),
    ),
];

/// Why a band has no population (reflow2's `empty_reason`).
fn empty_reason(name: &str) -> String {
    match name {
        "seams" => "no two Components depend on each other, so there is no seam to declare — an absence, not a \
                    deficiency"
            .to_string(),
        "operation" => "no Release is recorded, so nothing has had the chance to reach an environment".to_string(),
        _ => format!(
            "nothing of the kind this band measures is recorded, so {name} is unmeasured rather than zero"
        ),
    }
}

/// The trajectory (reflow2's `maturity_report`).
pub fn maturity(view: &dyn Reader, views: &dyn Kept) -> Result<MaturityProfile, ChecksError> {
    let mut live = 0usize;
    let mut confirmed = 0usize;
    let mut live_ids: Vec<String> = Vec::new();
    for r in view.records_of_type(names::record::REQUIREMENT)? {
        let r = r?;
        let status = text(&r.properties, "status");
        if matches!(status, Some("dropped" | "deferred")) {
            continue;
        }
        live += 1;
        if matches!(status, Some("accepted" | "met")) {
            confirmed += 1;
        }
        live_ids.push(r.id);
    }
    let mut cap_ids: BTreeSet<String> = BTreeSet::new();
    let mut satisfied: HashSet<String> = HashSet::new();
    let mut allocated = 0usize;
    let mut realized = 0usize;
    for c in view.records_of_type(names::record::CAPABILITY)? {
        let c = c?;
        // A function an accepted decision withdrew satisfies nothing (the owner's word of 2026-12-23); the bands on the
        // functions themselves count it as they did.
        if !views.is_withdrawn(&c.id)? {
            for l in out_of(view, &c.id, names::link::SATISFIES)? {
                satisfied.insert(l.to);
            }
        }
        if !out_of(view, &c.id, names::link::ALLOCATED_TO)?.is_empty() {
            allocated += 1;
        }
        let mut built = false;
        for l in into(view, &c.id, names::link::REALIZES)? {
            if view.record(names::record::ARTIFACT, &l.from)?.is_some() {
                built = true;
                break;
            }
        }
        if built {
            realized += 1;
        }
        cap_ids.insert(c.id);
    }
    let mut assured: HashSet<String> = HashSet::new();
    for v in view.records_of_type(names::record::VERIFICATION)? {
        let v = v?;
        if text(&v.properties, "status") != Some("passing") {
            continue;
        }
        for l in out_of(view, &v.id, names::link::VERIFIES)? {
            if cap_ids.contains(&l.to) {
                assured.insert(l.to);
            }
        }
    }
    let (couplings, declared) = seam_sets(view)?;
    let covered = couplings.intersection(&declared).count();
    let mut releases = 0usize;
    let mut deployed = 0usize;
    for r in view.records_of_type(names::record::RELEASE)? {
        let r = r?;
        releases += 1;
        if !out_of(view, &r.id, names::link::DEPLOYED_TO)?.is_empty() {
            deployed += 1;
        }
    }
    let caps = cap_ids.len();
    let measured: [(usize, usize); 7] = [
        (confirmed, live),
        (
            live_ids.iter().filter(|id| satisfied.contains(*id)).count(),
            live,
        ),
        (allocated, caps),
        (covered, couplings.len()),
        (realized, caps),
        (assured.len(), caps),
        (deployed, releases),
    ];
    let bands: Vec<MaturityBand> = BANDS
        .iter()
        .zip(measured.iter())
        .enumerate()
        .map(
            |(i, ((name, question, caveat), (present, population)))| MaturityBand {
                order: i + 1,
                name,
                question,
                present: *present,
                population: *population,
                ratio: (*population > 0).then(|| *present as f64 / *population as f64),
                note: (*population == 0).then(|| empty_reason(name)),
                caveat: *caveat,
            },
        )
        .collect();
    let frontier_band = bands.iter().filter(|b| b.ratio.is_some()).min_by(|a, b| {
        a.ratio
            .partial_cmp(&b.ratio)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.order.cmp(&b.order))
    });
    let frontier = frontier_band.map(|b| b.name);
    let frontier_ratio = frontier_band.and_then(|b| b.ratio);
    let frontier_order = frontier_band.map_or(0, |b| b.order);
    let ahead_of_frontier: Vec<&'static str> = bands
        .iter()
        .filter(|b| {
            b.order > frontier_order
                && matches!((b.ratio, frontier_ratio), (Some(r), Some(f)) if r > f)
        })
        .map(|b| b.name)
        .collect();
    let mut notes = Vec::new();
    match frontier {
        Some(f) => notes.push(format!(
            "The frontier is `{f}` — the lowest-scoring band. It is a RELATIVE reading: there is no threshold here \
             to default, because where this design SHOULD be is not flo2-core's to say."
        )),
        None => notes.push(
            "Nothing could be measured: this design records none of the populations the bands count. That is an \
             empty design, not an immature one."
                .to_string(),
        ),
    }
    if !ahead_of_frontier.is_empty() {
        notes.push(format!(
            "{} band(s) score above the frontier: {}. That is NORMAL and is the pattern this reading exists to show \
             — designs get function right first and structure later, iteratively and organically. It is not work \
             done out of order.",
            ahead_of_frontier.len(),
            ahead_of_frontier.join(", ")
        ));
    }
    Ok(MaturityProfile {
        bands,
        frontier,
        ahead_of_frontier,
        not_observed_about: vec![
            "Where this design SHOULD be. A demonstrator may sit at function-first forever and be exactly right; a \
             fielded increment may not. That is a judgement about what the design is for, and flo2-core refuses to \
             default it — the same rule `dec:readiness-is-an-observation-the-threshold-is-the-judgement` holds for \
             TRL."
                .to_string(),
            "Whether these are the right seven questions. The bands are a claim about how designs mature, not a \
             measurement of one."
                .to_string(),
            "Anything unrecorded. A seam that exists in the code but was never declared is invisible here, and so \
             is a requirement nobody wrote down — this reads the design, never the subject system."
                .to_string(),
            "Quality. Every band counts whether something EXISTS, not whether it is any good: a confirmed \
             requirement may be vague, and a passing check may be weak."
                .to_string(),
        ],
        notes,
    })
}
