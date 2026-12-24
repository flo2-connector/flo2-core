//! Parts that depend on each other in a loop: through DEPENDS_ON, or through a contract one provides and the other
//! consumes. A loop is named by the first cycle a walk of its group meets, from its least id. Its words say what it
//! runs through, because a coarse contract model and a real tangle read alike: one contract that both ends provide
//! and consume is likely one Interface standing for two. Critical, but for a loop of contracts alone, every one a
//! library or data medium: two parts that read and write the same formats depend on each other at no point in time.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`detect_structural_defects`, its circular-dependency rule) and
//! `structure.rs` (`dependency_pairs`, `circular_dependencies`), with its words.

use schema::names;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use graph::Reader;

use super::common::links_from_held;
use super::single_point_of_failure::is_a_foundation;
use super::structure::Directed;
use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::stands::Stands;

/// The circular-dependency check.
#[derive(Debug)]
pub(crate) struct CircularDependency;

impl DefectCheck for CircularDependency {
    fn name(&self) -> &'static str {
        "circular_dependency"
    }

    fn category(&self) -> Category {
        Category::CircularDependency
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        let index = reading.shared.index(view)?;
        let mut found = Vec::new();
        for cycle in loops(view, Stands::of(view, Some(reading.views)), index)? {
            let mut affected = cycle.path.clone();
            affected.sort();
            let path = if cycle.path.len() == 1 {
                format!("'{}' depends on itself", cycle.path[0])
            } else {
                format!("{} → {}", cycle.path.join(" → "), cycle.path[0])
            };
            let via = if cycle.via.is_empty() {
                String::new()
            } else {
                format!(" via {}", cycle.via.join(", "))
            };
            let basis = match (cycle.contracts_only, cycle.via.len(), cycle.via.first()) {
                (true, 1, Some(contract)) => format!(
                    " — every hop runs through the SAME contract, '{contract}', and no DEPENDS_ON \
                     edge is involved. One Interface standing for two contracts (what is read vs \
                     what is written) produces this shape without any code depending on anything \
                     — check the model before changing code"
                ),
                (true, _, _) if cycle.foundation_media_only => format!(
                    " — every hop is a contract{via}, and EVERY ONE is a library/data medium — \
                     something read or linked against, not called across at run time. Two parts \
                     that read and write the same formats form this loop without depending on \
                     each other at run time. No DEPENDS_ON edge is involved"
                ),
                (true, _, _) => {
                    format!(" — every hop is a contract{via}; no DEPENDS_ON edge is involved")
                }
                (false, 0, _) => " — every hop is a direct DEPENDS_ON edge".to_string(),
                (false, _, _) => format!(" — mixed: direct DEPENDS_ON edges and contracts{via}"),
            };
            let severity = if cycle.contracts_only && cycle.foundation_media_only {
                Severity::Warning
            } else {
                Severity::Critical
            };
            found.push(Defect::new(
                Category::CircularDependency,
                severity,
                format!("circular dependency: {path}{basis}"),
                Some("break_cycle"),
                None,
                affected,
            ));
        }
        Ok(found)
    }
}

/// One loop: the ids along it from its least, the contracts it runs through, whether no hop is a DEPENDS_ON link,
/// and whether every contract is a foundation.
struct Loop {
    path: Vec<String>,
    via: Vec<String>,
    contracts_only: bool,
    foundation_media_only: bool,
}

/// Who depends on whom: each DEPENDS_ON link out of a held record, and each consumer of a contract on each other
/// record that provides it, with the contracts each pair runs through (reflow2's `dependency_pairs`). What is withdrawn
/// or dropped depends on nothing and nothing on it.
struct Dependencies {
    pairs: Vec<(String, String)>,
    direct: HashSet<(String, String)>,
    contract: BTreeMap<(String, String), BTreeSet<String>>,
}

fn dependencies(
    view: &dyn Reader,
    stands: Stands<'_>,
    index: &BTreeMap<String, String>,
) -> Result<Dependencies, ChecksError> {
    let mut pairs: BTreeSet<(String, String)> = BTreeSet::new();
    let mut direct = HashSet::new();
    let mut contract: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for l in links_from_held(view, index, names::link::DEPENDS_ON)? {
        if stands.not_wanted(&l.from)?.is_some() || stands.not_wanted(&l.to)?.is_some() {
            continue;
        }
        pairs.insert((l.from.clone(), l.to.clone()));
        direct.insert((l.from, l.to));
    }
    for (id, record_type) in index {
        if record_type != names::record::INTERFACE {
            continue;
        }
        if stands.is_withdrawn(id)? {
            continue;
        }
        let providers = stands.far_ends(id, names::link::PROVIDES)?.stand;
        let consumers = stands.far_ends(id, names::link::CONSUMES)?.stand;
        for c in &consumers {
            for p in &providers {
                if c != p {
                    let pair = (c.clone(), p.clone());
                    pairs.insert(pair.clone());
                    contract.entry(pair).or_default().insert(id.clone());
                }
            }
        }
    }
    Ok(Dependencies {
        pairs: pairs.into_iter().collect(),
        direct,
        contract,
    })
}

/// Every loop, sorted: each record that depends on itself, and one cycle of each group of two or more that reach
/// each other (reflow2's `circular_dependencies`).
fn loops(
    view: &dyn Reader,
    stands: Stands<'_>,
    index: &BTreeMap<String, String>,
) -> Result<Vec<Loop>, ChecksError> {
    let deps = dependencies(view, stands, index)?;
    if deps.pairs.is_empty() {
        return Ok(Vec::new());
    }
    let mut all = Directed::default();
    for (from, to) in &deps.pairs {
        all.add(from);
        all.add(to);
    }
    for (from, to) in &deps.pairs {
        all.link(from, to);
    }
    let mut cycles: Vec<Vec<String>> = deps
        .pairs
        .iter()
        .filter(|(from, to)| from == to)
        .map(|(from, _)| vec![from.clone()])
        .collect();
    for group in all.strong_groups() {
        if group.len() < 2 {
            continue;
        }
        let members: HashSet<usize> = group.iter().copied().collect();
        let mut ids: Vec<&str> = group.iter().map(|&i| all.id(i)).collect();
        ids.sort_unstable();
        let mut sub = Directed::default();
        for id in &ids {
            sub.add(id);
        }
        for &i in &group {
            for j in all.out_of(i) {
                if members.contains(&j) {
                    sub.link(all.id(i), all.id(j));
                }
            }
        }
        if let Some(path) = sub.first_loop() {
            let mut path: Vec<String> = path.iter().map(|&i| sub.id(i).to_string()).collect();
            if let Some(start) = path
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.cmp(b.1))
                .map(|(i, _)| i)
            {
                path.rotate_left(start);
            }
            cycles.push(path);
        }
    }
    cycles.sort();
    let mut out = Vec::new();
    for path in cycles {
        let mut via: BTreeSet<String> = BTreeSet::new();
        let mut any_direct = false;
        for i in 0..path.len() {
            let hop = (path[i].clone(), path[(i + 1) % path.len()].clone());
            if let Some(contracts) = deps.contract.get(&hop) {
                via.extend(contracts.iter().cloned());
            }
            if deps.direct.contains(&hop) {
                any_direct = true;
            }
        }
        let mut foundation_media_only = !via.is_empty();
        for id in &via {
            if !is_a_foundation(view, id)? {
                foundation_media_only = false;
                break;
            }
        }
        out.push(Loop {
            path,
            via: via.into_iter().collect(),
            contracts_only: !any_direct,
            foundation_media_only,
        });
    }
    Ok(out)
}
