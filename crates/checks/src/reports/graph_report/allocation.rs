//! How the capabilities are spread over the components: the share of their dependencies that stays inside one
//! component, the capabilities pulled harder by another component than their own, and the components every route
//! between others runs through.
//!
//! Drawn from reflow2 0.105.0's `allocate.rs` (`current_allocation_map`, `capability_dependencies`,
//! `evaluate_allocation`, `misplaced`, `component_group_count`, `god_components`) and the summary its `report.rs`
//! reads (`AllocationSummary`). A capability allocated to several components is placed in the first by id, as
//! reflow2 places it. reflow2 finds the god-components among the cut points of the network of components with
//! `cut_structure`; here a component is a cut point when its loss leaves more groups than there were, which is the
//! same set.

use schema::names;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use graph::{Reader, Value};
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::out_of;
use crate::gaps::stands::Stands;

/// The allocation at a glance (reflow2's `AllocationSummary`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AllocationSummary {
    /// Components holding at least one capability.
    pub component_count: usize,
    /// The share of dependency weight inside one component, or nothing when there is no partition to score.
    pub modularity: Option<f64>,
    /// Components carrying any coupling.
    pub components_with_coupling: usize,
    /// Capabilities coupled more strongly to another component than to their own.
    pub misplaced_count: usize,
    /// Components whose loss splits the rest into two groups or more, in order of id.
    pub god_components: Vec<String>,
}

/// One dependency between two allocated capabilities, with its weight (1 when none is stated).
struct Dep {
    a: String,
    b: String,
    weight: f64,
}

/// The allocation of the design, when it has a component, or nothing (reflow2's `evaluate_allocation`, read as
/// `graph_report` reads it). A withdrawn function is in no component and pulls on nothing, and a withdrawn component
/// holds none.
pub fn allocation(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<Option<AllocationSummary>, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let component = names::record::COMPONENT;
    let not_wanted = stands.how_many_not_wanted(&[component])?;
    let not_wanted = not_wanted.get(component).copied().unwrap_or(0);
    if view.count_records(Some(component))? <= not_wanted {
        return Ok(None);
    }
    let mut cap_to_comp: BTreeMap<String, String> = BTreeMap::new();
    for cap in view.records_of_type(names::record::CAPABILITY)? {
        let cap = cap?;
        if stands.is_withdrawn(&cap.id)? {
            continue;
        }
        let mut parts = stands.near_ends(&cap.id, names::link::ALLOCATED_TO)?.stand;
        if !parts.is_empty() {
            let comp = parts.swap_remove(0);
            cap_to_comp.insert(cap.id, comp);
        }
    }
    let mut deps = Vec::new();
    for cap in cap_to_comp.keys() {
        for l in out_of(view, cap, names::link::DEPENDS_ON)? {
            if !cap_to_comp.contains_key(&l.to) {
                continue;
            }
            let weight = l
                .properties
                .get("weight")
                .and_then(Value::as_f64)
                .unwrap_or(1.0);
            deps.push(Dep {
                a: l.from,
                b: l.to,
                weight,
            });
        }
    }
    let mut internal: BTreeMap<&str, f64> = BTreeMap::new();
    let mut external: BTreeMap<&str, f64> = BTreeMap::new();
    let mut cross: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut total_internal = 0.0;
    let mut total_external = 0.0;
    for d in &deps {
        let (ca, cb) = (cap_to_comp[&d.a].as_str(), cap_to_comp[&d.b].as_str());
        if ca == cb {
            *internal.entry(ca).or_default() += d.weight;
            total_internal += d.weight;
        } else {
            *external.entry(ca).or_default() += d.weight;
            *external.entry(cb).or_default() += d.weight;
            total_external += d.weight;
            cross.insert((ca.min(cb), ca.max(cb)));
        }
    }
    let components: BTreeSet<&str> = cap_to_comp.values().map(String::as_str).collect();
    let participating: BTreeSet<&str> = internal.keys().chain(external.keys()).copied().collect();
    let components_with_coupling = participating.len();
    let total = total_internal + total_external;
    let modularity = if total == 0.0 || components_with_coupling < 2 {
        None
    } else {
        Some(total_internal / total)
    };
    Ok(Some(AllocationSummary {
        component_count: components.len(),
        modularity,
        components_with_coupling,
        misplaced_count: misplaced(&cap_to_comp, &deps),
        god_components: god_components(&components, &cross),
    }))
}

/// How many capabilities another component pulls harder than their own (reflow2's `misplaced`).
fn misplaced(cap_to_comp: &BTreeMap<String, String>, deps: &[Dep]) -> usize {
    let mut pull: BTreeMap<&str, BTreeMap<&str, f64>> = BTreeMap::new();
    for d in deps {
        let (ca, cb) = (cap_to_comp[&d.a].as_str(), cap_to_comp[&d.b].as_str());
        *pull.entry(&d.a).or_default().entry(cb).or_default() += d.weight;
        *pull.entry(&d.b).or_default().entry(ca).or_default() += d.weight;
    }
    let mut count = 0;
    for (cap, by_comp) in &pull {
        let own = cap_to_comp[*cap].as_str();
        let own_pull = by_comp.get(own).copied().unwrap_or(0.0);
        let mut best: Option<(&str, f64)> = None;
        for (comp, w) in by_comp {
            if *comp == own {
                continue;
            }
            let stronger = match best {
                None => true,
                Some((bc, bw)) => *w > bw || (*w == bw && *comp < bc),
            };
            if stronger {
                best = Some((comp, *w));
            }
        }
        if best.is_some_and(|(_, w)| w > own_pull) {
            count += 1;
        }
    }
    count
}

/// The groups the links join among `nodes`, leaving out `masked`: how many there are, and how many hold two or more.
fn groups(
    nodes: &BTreeSet<&str>,
    adj: &HashMap<&str, Vec<&str>>,
    masked: Option<&str>,
) -> (usize, usize) {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let (mut all, mut two_or_more) = (0, 0);
    for &start in nodes {
        if Some(start) == masked || !seen.insert(start) {
            continue;
        }
        let mut stack = vec![start];
        let mut size = 0;
        while let Some(n) = stack.pop() {
            size += 1;
            for &m in adj.get(n).map(Vec::as_slice).unwrap_or(&[]) {
                if Some(m) != masked && seen.insert(m) {
                    stack.push(m);
                }
            }
        }
        all += 1;
        if size >= 2 {
            two_or_more += 1;
        }
    }
    (all, two_or_more)
}

/// The components whose loss cuts the network of components into more groups, and leaves two groups of two or more
/// (reflow2's `god_components`).
fn god_components(components: &BTreeSet<&str>, cross: &BTreeSet<(&str, &str)>) -> Vec<String> {
    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    for &(a, b) in cross {
        adj.entry(a).or_default().push(b);
        adj.entry(b).or_default().push(a);
    }
    let (whole, _) = groups(components, &adj, None);
    let mut god = Vec::new();
    for &c in components {
        let (without, two_or_more) = groups(components, &adj, Some(c));
        if without > whole && two_or_more >= 2 {
            god.push(c.to_string());
        }
    }
    god
}
