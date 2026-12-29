//! What the design claims of a list of paths a sweep saw (interface 17, section 5, "A list of paths"): the paths
//! no registered file claims, rolled up to the shallowest folder with nothing claimed under it and ranked by mass,
//! the paths left out by an exclusion, each with the exclusion that left it out, the registered locations the sweep
//! did not report, and the registered files that stand for a whole folder.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/coverage.rs` (`coverage_report`, `normalise`, `claims`,
//! `ancestors`, `ObservedPath`, `ExcludedPath`, `UnclaimedRegion`, `CoverageReport`), with its field names, so the
//! handler builds `coverage_report`'s reply from the answer without renaming. It reports and never scores: there
//! is no percentage and no threshold. Nothing is to be recorded: the sweep is not kept.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::{Failed, Reads, Types};

/// One path the caller's sweep saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedPath {
    /// The path as the design would record it, from the project's root.
    pub path: String,
    /// Its size in the caller's own unit (bytes, lines, entries). Used only to rank; 0 is fine.
    pub mass: u64,
}

/// A path the caller left out of the question, and the exclusion that left it out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExcludedPath {
    /// The path, in its one form.
    pub path: String,
    /// The exclusion that matched it, in its one form: the rule, not only the outcome.
    pub excluded_by: String,
}

/// A folder the design claims no part of, or a path that stands alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnclaimedRegion {
    /// The shallowest folder none of whose observed contents are claimed; the path itself when every folder above
    /// it holds something claimed.
    pub path: String,
    /// How many observed paths are under it, all unclaimed.
    pub paths: usize,
    /// Their summed mass: what the regions are ranked by.
    pub mass: u64,
    /// At most three of its paths, the first seen.
    pub examples: Vec<String>,
}

/// The answer, with reflow2's fields (its `CoverageReport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PathsCompared {
    /// How many paths were considered, after the exclusions.
    pub observed: usize,
    /// Of those, how many a registered file claims.
    pub claimed: usize,
    /// And how many none claims.
    pub unclaimed: usize,
    /// The summed mass of the claimed paths.
    pub claimed_mass: u64,
    /// The summed mass of the unclaimed paths.
    pub unclaimed_mass: u64,
    /// The unclaimed regions: the largest mass first, then the most paths, then by path.
    pub unclaimed_regions: Vec<UnclaimedRegion>,
    /// Every path left out, in the order seen, each with the exclusion that left it out.
    pub excluded: Vec<ExcludedPath>,
    /// The registered locations the sweep reported nothing under, sorted, each once: the sweep was narrower than
    /// the design, or the file is gone, which is `reconcile_artifacts`' question.
    pub unobserved_locations: Vec<String>,
    /// When the caller says the sweep was taken. `reconcile` reads no clock; an undated sweep is reported undated.
    pub swept_at: Option<String>,
    /// The registered files that say they stand in for items not yet registered one by one, in id order.
    pub pending_expansion: Vec<String>,
    /// The registered files that claim a folder as one unit on purpose, in id order.
    pub opaque_claims: Vec<String>,
}

/// A path in the one form two spellings of it are compared in: forward slashes, no leading `./`, no trailing
/// slash.
pub(crate) fn one_form(path: &str) -> String {
    let p = path.replace('\\', "/");
    let p = p.strip_prefix("./").unwrap_or(&p);
    p.trim_end_matches('/').to_string()
}

/// Whether `claim` is `path` itself or a folder that holds it. `src/foo` does not claim `src/foobar`.
pub(crate) fn claims(claim: &str, path: &str) -> bool {
    path == claim
        || path
            .strip_prefix(claim)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Every folder above a path, the shallowest first: `a/b/c.rs` gives `a`, `a/b`.
fn folders_above(path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut so_far = String::new();
    let parts: Vec<&str> = path.split('/').collect();
    for part in &parts[..parts.len().saturating_sub(1)] {
        if !so_far.is_empty() {
            so_far.push('/');
        }
        so_far.push_str(part);
        out.push(so_far.clone());
    }
    out
}

/// Say what the design claims of a list of paths (interface 17, section 3, "Say what the design claims of a list
/// of paths"). One read of every registered file, for its `location` and `granularity`, and nothing else; writes
/// nothing, and reads no clock.
pub fn compare_paths<R: Reads + ?Sized>(
    reads: &R,
    types: &Types<'_>,
    observed: &[ObservedPath],
    exclusions: &[String],
    swept_at: Option<&str>,
) -> Result<PathsCompared, Failed> {
    let mut claimed_locations: Vec<String> = Vec::new();
    let mut pending_expansion = Vec::new();
    let mut opaque_claims = Vec::new();
    for file in reads.records_of_type(types.artifact)? {
        let file = file?;
        let text = |property: &str| file.properties.get(property).and_then(graph::Value::as_str);
        if let Some(location) = text("location").map(one_form).filter(|l| !l.is_empty()) {
            claimed_locations.push(location);
        }
        // What the file says of itself: whether a folder is a settled whole or work not yet done cannot be read
        // from the paths.
        let pending = text("granularity") == Some("pending_expansion");
        let opaque = text("granularity") == Some("opaque");
        if pending {
            pending_expansion.push(file.id);
        } else if opaque {
            opaque_claims.push(file.id);
        }
    }
    let exclusions: Vec<String> = exclusions.iter().map(|e| one_form(e)).collect();

    let mut excluded = Vec::new();
    let mut claimed = 0usize;
    let mut claimed_mass = 0u64;
    let mut unclaimed: Vec<(String, u64)> = Vec::new();
    let mut unclaimed_mass = 0u64;
    let mut locations_seen: BTreeSet<&str> = BTreeSet::new();
    // The folders that hold something claimed: an unclaimed path under one of them is not rolled up into it.
    let mut holds_something_claimed: BTreeSet<String> = BTreeSet::new();

    for seen in observed {
        let path = one_form(&seen.path);
        if let Some(rule) = exclusions.iter().find(|e| claims(e, &path)) {
            excluded.push(ExcludedPath {
                path,
                excluded_by: rule.clone(),
            });
            continue;
        }
        // Every location that covers the path is marked seen, not only the first: a design may register a folder
        // as a whole and a file inside it, and neither is then named as not swept. The path is counted once.
        let mut covered = false;
        for location in claimed_locations.iter().filter(|c| claims(c, &path)) {
            locations_seen.insert(location.as_str());
            covered = true;
        }
        if covered {
            claimed += 1;
            claimed_mass = claimed_mass.saturating_add(seen.mass);
            holds_something_claimed.extend(folders_above(&path));
        } else {
            unclaimed_mass = unclaimed_mass.saturating_add(seen.mass);
            unclaimed.push((path, seen.mass));
        }
    }

    // Each unclaimed path goes to the shallowest folder above it with nothing claimed under it; where every
    // folder above holds something claimed, the path stands alone.
    let mut regions: BTreeMap<String, (usize, u64, Vec<String>)> = BTreeMap::new();
    for (path, mass) in &unclaimed {
        let region = folders_above(path)
            .into_iter()
            .find(|folder| !holds_something_claimed.contains(folder))
            .unwrap_or_else(|| path.clone());
        let entry = regions.entry(region).or_insert((0, 0, Vec::new()));
        entry.0 += 1;
        entry.1 = entry.1.saturating_add(*mass);
        if entry.2.len() < 3 {
            entry.2.push(path.clone());
        }
    }
    let mut unclaimed_regions: Vec<UnclaimedRegion> = regions
        .into_iter()
        .map(|(path, (paths, mass, examples))| UnclaimedRegion {
            path,
            paths,
            mass,
            examples,
        })
        .collect();
    // The largest silence first; ties by the number of paths, then by path, so the answer is the same twice.
    unclaimed_regions.sort_by(|a, b| {
        b.mass
            .cmp(&a.mass)
            .then(b.paths.cmp(&a.paths))
            .then(a.path.cmp(&b.path))
    });

    let mut unobserved_locations: Vec<String> = claimed_locations
        .iter()
        .filter(|c| !locations_seen.contains(c.as_str()))
        .cloned()
        .collect();
    unobserved_locations.sort();
    unobserved_locations.dedup();

    Ok(PathsCompared {
        observed: claimed + unclaimed.len(),
        claimed,
        unclaimed: unclaimed.len(),
        claimed_mass,
        unclaimed_mass,
        unclaimed_regions,
        excluded,
        unobserved_locations,
        swept_at: swept_at.map(str::to_string),
        pending_expansion,
        opaque_claims,
    })
}

#[cfg(test)]
mod tests;
