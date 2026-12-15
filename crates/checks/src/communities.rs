//! The finding of communities: reflow2's deterministic Leiden, over the design network with each pair of records
//! weighted by how many links join them. `graph_report`'s surprising couplings read it (decided 2026-12-02).
//!
//! Drawn step for step from reflow2 0.105.0's `graphalg/communities.rs` (`leiden`, `local_moving`, `refine`,
//! `densify`, `aggregate`, `finalize`) and `graphalg/graph.rs` (`GraphBuilder::build`, undirected, parallel links
//! summed, a link from a record to itself dropped), because which community a record lands in, and the number it is
//! given, follow the order each step takes: nodes in ascending index order, a gain tie broken toward the smallest
//! community, communities numbered by their first member. No step is random, so the same design gives the same
//! communities.

use std::collections::{HashMap, HashSet};

use graph::{Reader as _, View};
use views::Network;

use crate::ChecksError;

/// The cap on local-moving passes in one level (reflow2's `MAX_PASSES_PER_LEVEL`).
const MAX_PASSES_PER_LEVEL: usize = 100;

/// A partition of a network's records into communities.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Communities {
    /// Each record's community, by its index in the network, numbered from 0 by the community's first member.
    pub labels: Vec<usize>,
    /// How many communities there are.
    pub num_communities: usize,
    /// The partition's modularity at the resolution asked for; 0 for an empty or linkless network.
    pub modularity: f64,
}

/// The design network's links weighted by how many links join each pair: each record's neighbours by index, in
/// order, each with the number of links of a coupling type between the two, either way (reflow2's
/// `GraphBuilder::add_edge` at weight 1, summed). A link whose two ends are one record is dropped.
pub(crate) fn weighted_links(
    view: &View,
    net: &Network,
    coupling_types: &[String],
) -> Result<Vec<Vec<(usize, f64)>>, ChecksError> {
    let mut merged: HashMap<(usize, usize), f64> = HashMap::new();
    for link_type in coupling_types {
        for link in view.links_of_type(link_type)? {
            let link = link?;
            let (Some(a), Some(b)) = (net.index_of(&link.from), net.index_of(&link.to)) else {
                continue;
            };
            if a == b {
                continue;
            }
            *merged.entry((a.min(b), a.max(b))).or_insert(0.0) += 1.0;
        }
    }
    let mut adj = vec![Vec::new(); net.len()];
    for ((u, v), w) in merged {
        adj[u].push((v, w));
        adj[v].push((u, w));
    }
    for row in &mut adj {
        row.sort_by_key(|&(v, _)| v);
    }
    Ok(adj)
}

/// The communities of a network given as each node's weighted neighbours, sorted by neighbour, no node its own
/// neighbour, every weight at least 0, at `resolution` (reflow2's `leiden`).
pub(crate) fn leiden(graph: &[Vec<(usize, f64)>], resolution: f64) -> Communities {
    let n = graph.len();
    if n == 0 {
        return Communities {
            labels: Vec::new(),
            num_communities: 0,
            modularity: 0.0,
        };
    }
    let mut adj: Vec<Vec<(usize, f64)>> = graph.to_vec();
    let mut self_loops = vec![0.0f64; n];
    let two_m: f64 = (0..n).map(|u| degree(&adj[u], self_loops[u])).sum::<f64>();
    if two_m == 0.0 {
        return Communities {
            labels: (0..n).collect(),
            num_communities: n,
            modularity: 0.0,
        };
    }
    let m = two_m / 2.0;
    let mut orig_to_node: Vec<usize> = (0..n).collect();
    let mut seed: Vec<usize> = (0..n).collect();
    loop {
        let level_n = adj.len();
        let (part, _) = densify(&local_moving(&adj, &self_loops, m, resolution, &seed));
        let (refined, r) = densify(&refine(&adj, &self_loops, two_m, resolution, &part));
        if r == level_n {
            return finalize(graph, &compose(&orig_to_node, &part), m, resolution);
        }
        let (next_adj, next_self) = aggregate(&adj, &self_loops, &refined, r);
        let mut next_seed = vec![0usize; r];
        for (&rc, &pc) in refined.iter().zip(part.iter()) {
            next_seed[rc] = pc;
        }
        for o in orig_to_node.iter_mut() {
            *o = refined[*o];
        }
        adj = next_adj;
        self_loops = next_self;
        seed = next_seed;
    }
}

/// Each original node's community in `part` (reflow2's `compose`).
fn compose(orig_to_node: &[usize], part: &[usize]) -> Vec<usize> {
    orig_to_node.iter().map(|&node| part[node]).collect()
}

/// A node's weighted degree: its links' weight plus twice its self-loop (reflow2's `degree`).
fn degree(neighbours: &[(usize, f64)], self_loop: f64) -> f64 {
    neighbours.iter().map(|&(_, w)| w).sum::<f64>() + 2.0 * self_loop
}

/// One level of local moving from `seed` (reflow2's `local_moving`).
fn local_moving(
    adj: &[Vec<(usize, f64)>],
    self_loops: &[f64],
    m: f64,
    resolution: f64,
    seed: &[usize],
) -> Vec<usize> {
    let n = adj.len();
    let k: Vec<f64> = (0..n).map(|u| degree(&adj[u], self_loops[u])).collect();
    let mut comm: Vec<usize> = seed.to_vec();
    let mut tot = vec![0.0f64; n];
    for (u, &c) in comm.iter().enumerate() {
        tot[c] += k[u];
    }
    for _ in 0..MAX_PASSES_PER_LEVEL {
        let mut moved = false;
        for u in 0..n {
            let old = comm[u];
            let mut to_comm: HashMap<usize, f64> = HashMap::new();
            for &(v, w) in &adj[u] {
                *to_comm.entry(comm[v]).or_insert(0.0) += w;
            }
            tot[old] -= k[u];
            let mut best_comm = old;
            let mut best_gain = to_comm.get(&old).copied().unwrap_or(0.0)
                - resolution * tot[old] * k[u] / (2.0 * m);
            let mut candidates: Vec<usize> = to_comm.keys().copied().collect();
            candidates.sort_unstable();
            for c in candidates {
                let gain = to_comm[&c] - resolution * tot[c] * k[u] / (2.0 * m);
                if gain > best_gain {
                    best_gain = gain;
                    best_comm = c;
                }
            }
            tot[best_comm] += k[u];
            comm[u] = best_comm;
            if best_comm != old {
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    comm
}

/// `part` refined into well-connected sub-communities, each never crossing a community of `part` (reflow2's
/// `refine`).
fn refine(
    adj: &[Vec<(usize, f64)>],
    self_loops: &[f64],
    two_m: f64,
    resolution: f64,
    part: &[usize],
) -> Vec<usize> {
    let n = adj.len();
    let k: Vec<f64> = (0..n).map(|u| degree(&adj[u], self_loops[u])).collect();
    let p = part.iter().copied().max().map_or(0, |mx| mx + 1);
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); p];
    for (u, &c) in part.iter().enumerate() {
        groups[c].push(u);
    }
    let mut refined: Vec<usize> = (0..n).collect();
    let mut tot_ref: Vec<f64> = k.clone();
    let mut size: Vec<usize> = vec![1; n];
    for s_nodes in &groups {
        if s_nodes.len() <= 1 {
            continue;
        }
        let in_s: HashSet<usize> = s_nodes.iter().copied().collect();
        let mut e_cross: HashMap<usize, f64> = HashMap::new();
        let mut k_s = 0.0;
        for &u in s_nodes {
            k_s += k[u];
            let d: f64 = adj[u]
                .iter()
                .filter(|&&(v, _)| in_s.contains(&v))
                .map(|&(_, w)| w)
                .sum();
            e_cross.insert(u, d);
        }
        for &u in s_nodes {
            if size[u] != 1 {
                continue;
            }
            if e_cross[&u] * two_m < resolution * k[u] * (k_s - k[u]) {
                continue;
            }
            let mut e_to: HashMap<usize, f64> = HashMap::new();
            for &(v, w) in &adj[u] {
                if in_s.contains(&v) {
                    *e_to.entry(refined[v]).or_insert(0.0) += w;
                }
            }
            let mut candidates: Vec<usize> = e_to.keys().copied().collect();
            candidates.sort_unstable();
            let mut best = u;
            let mut best_gain = 0.0;
            for c in candidates {
                if c == u {
                    continue;
                }
                if e_cross[&c] * two_m < resolution * tot_ref[c] * (k_s - tot_ref[c]) {
                    continue;
                }
                let gain = e_to[&c] - resolution * tot_ref[c] * k[u] / two_m;
                if gain > best_gain {
                    best_gain = gain;
                    best = c;
                }
            }
            if best != u {
                let delta = e_cross[&u] - 2.0 * e_to[&best];
                refined[u] = best;
                tot_ref[best] += k[u];
                size[best] += 1;
                size[u] = 0;
                if let Some(cross) = e_cross.get_mut(&best) {
                    *cross += delta;
                }
            }
        }
    }
    refined
}

/// The communities renumbered from 0 in order of first appearance, and how many there are (reflow2's `densify`).
fn densify(comm: &[usize]) -> (Vec<usize>, usize) {
    let mut relabel = vec![usize::MAX; comm.len()];
    let mut next = 0;
    for &c in comm {
        if relabel[c] == usize::MAX {
            relabel[c] = next;
            next += 1;
        }
    }
    (comm.iter().map(|&c| relabel[c]).collect(), next)
}

/// Each refined sub-community collapsed into one node (reflow2's `aggregate`).
fn aggregate(
    adj: &[Vec<(usize, f64)>],
    self_loops: &[f64],
    labels: &[usize],
    k: usize,
) -> (Vec<Vec<(usize, f64)>>, Vec<f64>) {
    let n = adj.len();
    let mut new_self = vec![0.0f64; k];
    let mut inter: HashMap<(usize, usize), f64> = HashMap::new();
    for u in 0..n {
        let cu = labels[u];
        new_self[cu] += self_loops[u];
        for &(v, w) in &adj[u] {
            if u < v {
                let cv = labels[v];
                if cu == cv {
                    new_self[cu] += w;
                } else {
                    *inter.entry((cu.min(cv), cu.max(cv))).or_insert(0.0) += w;
                }
            }
        }
    }
    let mut new_adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); k];
    for ((a, b), w) in inter {
        new_adj[a].push((b, w));
        new_adj[b].push((a, w));
    }
    for list in new_adj.iter_mut() {
        list.sort_unstable_by_key(|&(v, _)| v);
    }
    (new_adj, new_self)
}

/// The partition, renumbered, with its modularity on the original network (reflow2's `finalize`).
fn finalize(graph: &[Vec<(usize, f64)>], labels: &[usize], m: f64, resolution: f64) -> Communities {
    let (labels, num_communities) = densify(labels);
    let mut tot = vec![0.0f64; num_communities];
    let mut intra = vec![0.0f64; num_communities];
    for (u, row) in graph.iter().enumerate() {
        let cu = labels[u];
        for &(v, w) in row {
            if v == u {
                tot[cu] += 2.0 * w;
                intra[cu] += w;
            } else {
                tot[cu] += w;
                if u < v && labels[v] == cu {
                    intra[cu] += w;
                }
            }
        }
    }
    let mut q = 0.0;
    for c in 0..num_communities {
        q += intra[c] / m - resolution * (tot[c] / (2.0 * m)).powi(2);
    }
    Communities {
        labels,
        num_communities,
        modularity: q,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two triangles joined by one link: two communities, numbered by their first member.
    #[test]
    fn two_triangles_joined_by_one_link_are_two_communities() {
        let links = [(0, 1), (0, 2), (1, 2), (3, 4), (3, 5), (4, 5), (2, 3)];
        let mut adj = vec![Vec::new(); 6];
        for (a, b) in links {
            adj[a].push((b, 1.0));
            adj[b].push((a, 1.0));
        }
        for row in &mut adj {
            row.sort_by_key(|&(v, _)| v);
        }
        let c = leiden(&adj, 1.0);
        assert_eq!(c.labels, vec![0, 0, 0, 1, 1, 1]);
        assert_eq!(c.num_communities, 2);
        assert!((c.modularity - 5.0 / 14.0).abs() < 1e-12);
    }

    /// A network with no links leaves every record alone.
    #[test]
    fn no_links_leave_every_record_its_own_community() {
        let c = leiden(&[Vec::new(), Vec::new()], 1.0);
        assert_eq!(c.labels, vec![0, 1]);
        assert_eq!(c.modularity, 0.0);
    }
}
