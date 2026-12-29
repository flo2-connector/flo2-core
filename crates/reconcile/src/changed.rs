//! What a design says of the files that changed since the version of its source it describes (interface 17, section 3, "Say
//! what stands behind the files that changed"): which records each stands behind, and which no registered file covers. The
//! source is not opened: the caller says what changed. It may be a repository, a set of drawings or a supplier's document,
//! as long as what changed in it can be named as the design names it.
//!
//! flo2-core's own (2026-12-28, increment "a thing is written once in the design it is about", part 4): reflow2 0.105.0 has
//! none of it.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::paths::{claims, one_form};
use crate::{Failed, Reads, Types, WhatTheKindsSay};

/// A file that changed, and what the design has behind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StandsBehind {
    /// The file, as the caller named it.
    pub location: String,
    /// The registered files that cover it, sorted: those registered under its own location, or else under the nearest
    /// folder above it.
    pub artifacts: Vec<String>,
    /// What those files stand behind, sorted, each once. Empty when nothing is linked to them.
    pub records: Vec<String>,
}

/// What the design says of the files that changed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ChangedCompared {
    /// The files the design knows, in the order they were named, each once.
    pub stands_behind: Vec<StandsBehind>,
    /// The files no registered file covers, in the order they were named, each once.
    pub unknown: Vec<String>,
    /// The records a change's spread starts from: all of `stands_behind`'s, sorted, each once.
    pub propagation_seeds: Vec<String>,
}

/// Say what stands behind each file of `changed`. One read of every registered file and, for each that covers one, its links
/// of the types in [`Types::behind`]. A registered file an accepted decision has withdrawn covers nothing. Writes nothing.
pub fn compare_changed<R: Reads + ?Sized>(
    reads: &R,
    says: &dyn WhatTheKindsSay,
    types: &Types<'_>,
    changed: &[String],
) -> Result<ChangedCompared, Failed> {
    let mut registered: Vec<(String, String)> = Vec::new();
    for file in reads.records_of_type(types.artifact)? {
        let file = file?;
        let location = file
            .properties
            .get("location")
            .and_then(graph::Value::as_str);
        if let Some(location) = location.map(one_form).filter(|l| !l.is_empty()) {
            registered.push((location, file.id));
        }
    }
    let mut out = ChangedCompared::default();
    let mut seeds = BTreeSet::new();
    let mut named = BTreeSet::new();
    for location in changed {
        let path = one_form(location);
        if location.trim().is_empty() || !named.insert(path.clone()) {
            continue;
        }
        let mut covering: Vec<&(String, String)> = Vec::new();
        for file in registered.iter().filter(|(at, _)| claims(at, &path)) {
            if !says.withdrawn(&file.1)? {
                covering.push(file);
            }
        }
        // The longest of the locations that cover it is the nearest.
        let nearest = covering.iter().map(|(at, _)| at.len()).max();
        covering.retain(|(at, _)| Some(at.len()) == nearest);
        if covering.is_empty() {
            out.unknown.push(location.clone());
            continue;
        }
        let artifacts: BTreeSet<String> = covering.iter().map(|(_, id)| id.clone()).collect();
        let mut records = BTreeSet::new();
        for artifact in &artifacts {
            for link_type in types.behind {
                for link in reads.links_out(artifact, link_type)? {
                    records.insert(link?.to);
                }
            }
        }
        seeds.extend(records.iter().cloned());
        out.stands_behind.push(StandsBehind {
            location: location.clone(),
            artifacts: artifacts.into_iter().collect(),
            records: records.into_iter().collect(),
        });
    }
    out.propagation_seeds = seeds.into_iter().collect();
    Ok(out)
}

#[cfg(test)]
mod tests;
