//! Whether the build separates what the design separates: the files that realize unusually many capabilities for
//! this design. An observation, never a defect: which side is wrong is the owner's to say.
//!
//! Drawn from reflow2 0.105.0's `granularity.rs` (`granularity_report`, `median`, `UNUSUAL_AT`,
//! `MIN_DISTINCTIONS`, `MIN_POPULATION`), with its words; only what `graph_report` reads is kept: the observations
//! and the median.

use schema::names;
use std::collections::{BTreeMap, BTreeSet};

use graph::Reader;
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{out_of, text};

/// How many standard deviations above the mean a file must sit to be observed.
const UNUSUAL_AT: f64 = 2.0;

/// The fewest capabilities a file must realize to be observed.
const MIN_DISTINCTIONS: usize = 3;

/// The fewest files realizing a capability below which nothing is said.
const MIN_POPULATION: usize = 5;

/// One file that holds as one thing what the design holds as several (reflow2's `GranularityObservation`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GranularityObservation {
    /// The file's Artifact.
    pub artifact_id: String,
    /// Its name, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its location, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// How many capabilities it realizes.
    pub realizes_capabilities: usize,
    /// Which, in order of id.
    pub capability_ids: Vec<String>,
    /// How many files realize at least as many.
    pub at_or_above: usize,
    /// How many standard deviations above the mean it sits.
    pub unusual: f64,
    /// Why it is observed, in sentences.
    pub reasons: Vec<String>,
}

/// The files observed, most unusual first, and the median number of capabilities a file realizes.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Granularity {
    /// The observations.
    pub observations: Vec<GranularityObservation>,
    /// The median, 0 when too few files realize a capability.
    pub median: f64,
}

/// The median of sorted counts (reflow2's `median`).
fn median(sorted: &[usize]) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let mid = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        (sorted[mid - 1] + sorted[mid]) as f64 / 2.0
    } else {
        sorted[mid] as f64
    }
}

/// The granularity reading (reflow2's `granularity_report`).
pub(crate) fn granularity(view: &dyn Reader, views: &dyn Kept) -> Result<Granularity, ChecksError> {
    let mut capability_ids: BTreeSet<String> = BTreeSet::new();
    for cap in view.records_of_type(names::record::CAPABILITY)? {
        let id = cap?.id;
        if !views.is_withdrawn(&id)? {
            capability_ids.insert(id);
        }
    }
    let mut per_artifact: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut names: BTreeMap<String, (Option<String>, Option<String>)> = BTreeMap::new();
    for art in view.records_of_type(names::record::ARTIFACT)? {
        let art = art?;
        // What an accepted decision withdrew, a function or a file, is built and distinguished no more.
        if views.is_withdrawn(&art.id)? {
            continue;
        }
        let mut caps: Vec<String> = out_of(view, &art.id, names::link::REALIZES)?
            .into_iter()
            .map(|l| l.to)
            .filter(|to| capability_ids.contains(to))
            .collect();
        if !caps.is_empty() {
            caps.sort();
            names.insert(
                art.id.clone(),
                (
                    text(&art.properties, "name").map(str::to_string),
                    text(&art.properties, "location").map(str::to_string),
                ),
            );
            per_artifact.insert(art.id, caps);
        }
    }
    let population = per_artifact.len();
    let mut counts: Vec<usize> = per_artifact.values().map(Vec::len).collect();
    counts.sort_unstable();
    if population < MIN_POPULATION {
        return Ok(Granularity {
            observations: Vec::new(),
            median: 0.0,
        });
    }
    let n = counts.len() as f64;
    let mean = counts.iter().sum::<usize>() as f64 / n;
    let variance = counts
        .iter()
        .map(|&c| {
            let d = c as f64 - mean;
            d * d
        })
        .sum::<f64>()
        / (n - 1.0);
    let sd = variance.sqrt();
    let med = median(&counts);
    if sd == 0.0 {
        return Ok(Granularity {
            observations: Vec::new(),
            median: med,
        });
    }
    let mut observations = Vec::new();
    for (artifact_id, capability_ids) in &per_artifact {
        let realizes = capability_ids.len();
        let unusual = (realizes as f64 - mean) / sd;
        if unusual < UNUSUAL_AT || realizes < MIN_DISTINCTIONS {
            continue;
        }
        let at_or_above = counts.iter().filter(|&&c| c >= realizes).count();
        let mut reasons = vec![
            format!(
                "The design distinguishes {realizes} capabilities here; the build holds them in one artifact, so \
                 it separates none of them."
            ),
            format!(
                "The median registered artifact realizes {med} capability(ies), across a population of \
                 {population}."
            ),
        ];
        if at_or_above == 1 {
            reasons.push(
                "No other artifact in this design realizes as many, so this is not the design's normal coarseness \
                 — it is one place that did not follow the rest."
                    .to_string(),
            );
        } else {
            reasons.push(format!(
                "{at_or_above} artifacts realize at least this many."
            ));
        }
        let (name, location) = names.get(artifact_id).cloned().unwrap_or_default();
        observations.push(GranularityObservation {
            artifact_id: artifact_id.clone(),
            name,
            location,
            realizes_capabilities: realizes,
            capability_ids: capability_ids.clone(),
            at_or_above,
            unusual,
            reasons,
        });
    }
    observations.sort_by(|a, b| {
        b.unusual
            .partial_cmp(&a.unusual)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.artifact_id.cmp(&b.artifact_id))
    });
    Ok(Granularity {
        observations,
        median: med,
    })
}
