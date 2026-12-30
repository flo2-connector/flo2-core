//! `graph_report`: the design rolled up in one read: what it holds, its open gaps and defects, the gaps to look at
//! first, every check with when it last ran, how its functions are spread over its parts, where it sits between
//! function and structure, the files that hold several things the design keeps apart, the links that join distant
//! parts, how much is confirmed, checked, built and delivered, the quality readings that keep falling, and its open
//! increments; and the same as a document a person reads (`markdown`).
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`GraphReport`, `graph_report`, `to_markdown`, `TOP_N`), with the
//! parts each submodule names. Every gap and defect check runs to the end: reflow2's report takes no time limit.
//! What the handler adds beside the report (the checks digest in place of the whole list unless asked for, the open
//! increments by id unless asked for, whether the program is current) is the handler's.

pub(crate) mod allocation;
pub(crate) mod coverage;
pub(crate) mod granularity;
pub(crate) mod markdown;
pub(crate) mod maturity;
pub(crate) mod surprises;

pub use markdown::markdown;

use graph::Reader;
use schema::names;
use serde::Serialize;
use views::Kept;

use self::allocation::AllocationSummary;
use self::coverage::{
    CertaintyBreakdown, DeliveryCoverage, RealizationCoverage, VerificationCoverage,
};
use self::granularity::GranularityObservation;
use self::maturity::MaturityProfile;
use self::surprises::SurprisingConnection;
use super::loop_status::open_increments::{OPEN_INCREMENTS_LISTED, OpenIncrements};
use super::loop_status::recency::{VerificationRecency, verification_recency};
use crate::gaps::declining_dimensions::{DimensionDrift, dimension_drifts};
use crate::gaps::stands::Stands;
use crate::plans::ReadsPlans;
use crate::run::{Until, run_checks, set_acknowledged_apart};
use crate::{ChecksError, Finding, NotComputed};

/// How many of each list the report shows (reflow2's `TOP_N`).
pub(crate) const TOP_N: usize = 5;

/// The design types, in the order a design is worked out (reflow2's `DESIGN_TYPES`).
pub(crate) const DESIGN_TYPES: [&str; 15] = [
    names::record::PROJECT,
    names::record::REQUIREMENT,
    names::record::CONSTRAINT,
    names::record::DESIGN_RULE,
    names::record::CAPABILITY,
    names::record::FLOW,
    names::record::ACTOR,
    names::record::COMPONENT,
    names::record::INTERFACE,
    names::record::DECISION,
    names::record::ARTIFACT,
    names::record::VERIFICATION,
    names::record::RELEASE,
    names::record::ENVIRONMENT,
    names::record::RESOURCE,
];

/// The confirmation counts (reflow2's `ConfirmationSummary`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ConfirmationSummary {
    /// Built capabilities a divergence against one of their files is not resolved for.
    pub drifting: usize,
    /// Examined, and nothing unresolved.
    pub confirmed: usize,
    /// Never examined.
    pub unexamined: usize,
}

/// The design rolled up (reflow2's `GraphReport`), its fields in reflow2's order.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct GraphReport {
    /// Each design type present, and how many, in the order of `DESIGN_TYPES`.
    pub node_counts: Vec<(&'static str, usize)>,
    /// Each other type present, and how many, in order of name.
    pub other_counts: Vec<(String, usize)>,
    /// How many design records.
    pub design_nodes: usize,
    /// How many records in all.
    pub total_nodes: usize,
    /// How many gaps are open.
    pub gap_count: usize,
    /// How many defects are open.
    pub defect_count: usize,
    /// The first `TOP_N` open gaps, in the order `detect_gaps` gives them.
    pub top_gaps: Vec<Finding>,
    /// How many more there are.
    pub gaps_truncated: usize,
    /// Every check, with its status and when it last ran.
    pub verifications: Vec<VerificationRecency>,
    /// How the capabilities are spread over the components, when there is a component.
    pub allocation: Option<AllocationSummary>,
    /// Where the design sits between function and structure.
    pub maturity: MaturityProfile,
    /// The files that hold several things the design keeps apart.
    pub granularity: Vec<GranularityObservation>,
    /// The median number of capabilities a file realizes.
    pub granularity_median: f64,
    /// The first `TOP_N` surprising couplings.
    pub surprising: Vec<SurprisingConnection>,
    /// How many more there are.
    pub surprising_truncated: usize,
    /// How firmly the requirements stand, when there is one.
    pub requirement_certainty: Option<CertaintyBreakdown>,
    /// How much carries its own check.
    pub verification: VerificationCoverage,
    /// How much has something built for it.
    pub realization: RealizationCoverage,
    /// How much of the intent is delivered, when there is a requirement not dropped.
    pub delivery: Option<DeliveryCoverage>,
    /// How built capabilities stand against reality, when any is built.
    pub confirmation: Option<ConfirmationSummary>,
    /// The first `TOP_N` quality readings that keep falling, steepest first.
    pub declining: Vec<DimensionDrift>,
    /// How many more there are.
    pub declining_truncated: usize,
    /// The oldest open increments, every count the whole design's.
    pub open_increments: OpenIncrements,
    /// The checks that did not run or finish, named so a shorter list is never read as a quieter design
    /// (interface 6, rule 3); empty when every one ran. reflow2 fails the whole call instead.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_computed: Vec<NotComputed>,
}

/// The report (reflow2's `graph_report`).
pub fn graph_report(
    view: &dyn Reader,
    views: &dyn Kept,
    plans: &dyn ReadsPlans,
) -> Result<GraphReport, ChecksError> {
    let mut node_counts = Vec::new();
    let mut design_nodes = 0;
    for t in DESIGN_TYPES {
        let n = count(view, t)?;
        if n > 0 {
            node_counts.push((t, n));
            design_nodes += n;
        }
    }
    let mut other_counts = Vec::new();
    let mut other_nodes = 0;
    let mut types: Vec<&str> = schema::the_schema().record_types().collect();
    types.sort_unstable();
    for t in types {
        if DESIGN_TYPES.contains(&t) {
            continue;
        }
        let n = count(view, t)?;
        if n > 0 {
            other_nodes += n;
            other_counts.push((t.to_string(), n));
        }
    }
    let verification = coverage::verification_coverage(view, views)?;
    let requirement_certainty = if count(view, names::record::REQUIREMENT)? > 0 {
        Some(coverage::requirement_certainty(view, views)?)
    } else {
        None
    };
    let realization = coverage::realization_coverage(view, views)?;
    let delivery = Some(coverage::delivery_coverage(view, views)?).filter(|d| d.requirements > 0);
    let ledger = super::loop_status::confirm::confirmation(view, views)?;
    let confirmation = (ledger.claims() > 0).then_some(ConfirmationSummary {
        drifting: ledger.drifting,
        confirmed: ledger.confirmed,
        unexamined: ledger.unexamined,
    });

    let found = run_checks(view, views, crate::gaps::ALL, Until::none(), "detect_gaps")?;
    let mut not_computed = found.not_computed;
    let mut gaps = set_acknowledged_apart(view, found.findings)?.open;
    let gap_count = gaps.len();
    let gaps_truncated = gap_count.saturating_sub(TOP_N);
    gaps.truncate(TOP_N);

    let defects = crate::defects::run_defects(
        view,
        views,
        crate::defects::ALL,
        Until::none(),
        "graph_report",
    )?;
    not_computed.extend(defects.not_computed);
    let defect_count = crate::defects::open(view, defects.defects)?.len();

    let allocation = allocation::allocation(view, views)?;
    let granularity = granularity::granularity(view, views)?;
    let maturity = maturity::maturity(view, views)?;

    let mut surprising = surprises::surprising_connections(view, views)?;
    let surprising_truncated = surprising.len().saturating_sub(TOP_N);
    surprising.truncate(TOP_N);

    let mut declining: Vec<DimensionDrift> = dimension_drifts(Stands::of(view, Some(views)))?
        .into_iter()
        .filter(|d| d.direction == "declining")
        .collect();
    let declining_truncated = declining.len().saturating_sub(TOP_N);
    declining.truncate(TOP_N);

    Ok(GraphReport {
        node_counts,
        other_counts,
        design_nodes,
        total_nodes: design_nodes + other_nodes,
        gap_count,
        defect_count,
        top_gaps: gaps,
        gaps_truncated,
        verifications: verification_recency(view, views)?,
        allocation,
        maturity,
        granularity: granularity.observations,
        granularity_median: granularity.median,
        surprising,
        surprising_truncated,
        requirement_certainty,
        verification,
        realization,
        delivery,
        confirmation,
        declining,
        declining_truncated,
        open_increments: plans
            .open_increments(view, views)?
            .listed(OPEN_INCREMENTS_LISTED),
        not_computed,
    })
}

/// How many records of one type the design holds.
fn count(view: &dyn Reader, record_type: &str) -> Result<usize, ChecksError> {
    Ok(usize::try_from(view.count_records(Some(record_type))?).unwrap_or(usize::MAX))
}
