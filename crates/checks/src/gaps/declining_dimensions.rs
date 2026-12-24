//! A quality reading that keeps falling: a record whose observations on one dimension, in the order they were
//! made, trend down. One finding for each record and dimension.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_declining_dimensions`), `dimensions.rs` (`dimension_drifts`,
//! `dimension_drift`) and `stats.rs` (`linear_regression_slope`, `mean`), with its words and severity.

use schema::names;
use std::collections::BTreeSet;

use super::common::text;
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope, finding_id};
use crate::names::FindingName;
use crate::shared::SharedResult;
use graph::Value;

/// The declining-dimensions check.
#[derive(Debug)]
pub(crate) struct DecliningDimensions;

/// The quality dimensions a reading is taken on, by their keys (reflow2's `Dimension`).
const DIMENSIONS: [&str; 9] = [
    "reliability",
    "performance",
    "maintainability",
    "security",
    "scalability",
    "observability",
    "testability",
    "coupling",
    "maturity",
];

/// A slope smaller than this either way is stable.
const DRIFT_EPSILON: f64 = 0.01;

/// One record's trend on one dimension (reflow2's `DimensionDrift`).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct DimensionDrift {
    /// The record read.
    pub target_id: String,
    /// The dimension, by its key.
    pub dimension: &'static str,
    /// How many readings it has on it.
    pub observation_count: usize,
    /// Their mean.
    pub rollup_score: f64,
    /// The least-squares slope over them, in the order they were made.
    pub slope: f64,
    /// `improving`, `stable` or `declining`.
    pub direction: &'static str,
    /// The first reading.
    pub first_score: f64,
    /// The last reading.
    pub last_score: f64,
}

/// The least-squares slope of the points, or nothing for fewer than two or no spread (reflow2's
/// `linear_regression_slope`).
fn linear_regression_slope(points: &[(f64, f64)]) -> Option<f64> {
    if points.len() < 2 {
        return None;
    }
    let n = points.len() as f64;
    let sum_x: f64 = points.iter().map(|(x, _)| x).sum();
    let sum_y: f64 = points.iter().map(|(_, y)| y).sum();
    let sum_xy: f64 = points.iter().map(|(x, y)| x * y).sum();
    let sum_xx: f64 = points.iter().map(|(x, _)| x * x).sum();
    let denom = n * sum_xx - sum_x * sum_x;
    if denom.abs() < 1e-12 {
        return None;
    }
    Some((n * sum_xy - sum_x * sum_y) / denom)
}

/// The mean, or nothing for no values (reflow2's `mean`).
fn mean(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    Some(xs.iter().sum::<f64>() / xs.len() as f64)
}

/// The trend of one record on one dimension, from the observations it HAS (reflow2's `dimension_drift`).
fn drift(
    stands: Stands<'_>,
    target_id: &str,
    dimension: &'static str,
) -> Result<Option<DimensionDrift>, ChecksError> {
    let view = stands.view();
    let mut series: Vec<(String, f64)> = Vec::new();
    let readings = stands.near_ends(target_id, names::link::HAS_OBSERVATION)?;
    for id in readings.stand {
        let Some(obs) = view.record(names::record::DIMENSION_OBSERVATION, &id)? else {
            continue;
        };
        if text(&obs.properties, "dimension") != Some(dimension) {
            continue;
        }
        if let Some(score) = obs.properties.get("score").and_then(Value::as_f64) {
            let at = text(&obs.properties, "observed_at")
                .unwrap_or("")
                .to_string();
            series.push((at, score));
        }
    }
    if series.is_empty() {
        return Ok(None);
    }
    series.sort_by(|a, b| a.0.cmp(&b.0));
    let scores: Vec<f64> = series.iter().map(|(_, s)| *s).collect();
    let rollup_score = mean(&scores).unwrap_or(0.0);
    let points: Vec<(f64, f64)> = scores
        .iter()
        .enumerate()
        .map(|(i, &s)| (i as f64, s))
        .collect();
    let slope = linear_regression_slope(&points).unwrap_or(0.0);
    let direction = if slope > DRIFT_EPSILON {
        "improving"
    } else if slope < -DRIFT_EPSILON {
        "declining"
    } else {
        "stable"
    };
    Ok(Some(DimensionDrift {
        target_id: target_id.to_string(),
        dimension,
        observation_count: scores.len(),
        rollup_score,
        slope,
        direction,
        first_score: scores[0],
        last_score: scores[scores.len() - 1],
    }))
}

/// Every record's trend on every dimension it has readings on, the steepest fall first, then by record and dimension
/// (reflow2's `dimension_drifts`). A record nobody wants any more has no trend, and a reading that was withdrawn is in
/// none.
pub(crate) fn dimension_drifts(stands: Stands<'_>) -> Result<Vec<DimensionDrift>, ChecksError> {
    let view = stands.view();
    let mut seen: BTreeSet<(String, &'static str)> = BTreeSet::new();
    for obs in view.records_of_type(names::record::DIMENSION_OBSERVATION)? {
        let obs = obs?;
        let (Some(t), Some(d)) = (
            text(&obs.properties, "target_id"),
            text(&obs.properties, "dimension")
                .and_then(|d| DIMENSIONS.into_iter().find(|k| *k == d)),
        ) else {
            continue;
        };
        seen.insert((t.to_string(), d));
    }
    let mut drifts = Vec::new();
    for (target_id, dimension) in seen {
        if stands.not_wanted(&target_id)?.is_some() {
            continue;
        }
        if let Some(d) = drift(stands, &target_id, dimension)? {
            drifts.push(d);
        }
    }
    drifts.sort_by(|a, b| {
        a.slope
            .partial_cmp(&b.slope)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.target_id.cmp(&b.target_id))
            .then(a.dimension.cmp(b.dimension))
    });
    Ok(drifts)
}

impl Check for DecliningDimensions {
    fn name(&self) -> &'static str {
        "declining_dimensions"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::DecliningDimension]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let drifts = dimension_drifts(Stands::of(reading.view, Some(reading.views)))?;
        let mut found = Vec::new();
        for d in drifts {
            // As reflow2 reads it: a slope that is not a number is neither improving nor declining.
            if d.direction != "declining" {
                continue;
            }
            let dim = d.dimension;
            let mut finding = Finding::new(
                FindingName::DecliningDimension,
                Scope::Capability,
                (0.4 + d.slope.abs()).clamp(0.4, 0.9),
                format!("{dim} of '{}' is declining", d.target_id),
                format!(
                    "The {dim} of '{}' has slipped from {:.2} to {:.2} over {} readings — worth reviewing before \
                     it erodes further.",
                    d.target_id, d.first_score, d.last_score, d.observation_count
                ),
                vec![d.target_id.clone()],
                2,
                format!(
                    "{dim} drift slope {:.3} over {} observations (rollup {:.2}).",
                    d.slope, d.observation_count, d.rollup_score
                ),
            );
            finding.id = finding_id(
                FindingName::DecliningDimension,
                &[d.target_id.clone(), dim.to_string()],
            );
            found.push(finding);
        }
        Ok(Ran::Findings(found))
    }
}
