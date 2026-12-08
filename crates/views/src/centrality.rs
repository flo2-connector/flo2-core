//! The centrality measure (detailed design 4, `centrality.rs`; choice V5): reflow2's betweenness centrality over
//! the design network, unchanged. Brandes' algorithm, unweighted, undirected, normalized: one number per record of
//! the network, how often it lies on the shortest paths between two others.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/graphalg/betweenness.rs` (`betweenness_centrality`,
//! `rescale`) and `graphalg/paths.rs` (`bfs`), as `structure.rs` calls them for `propagate_from`'s ranking:
//! `betweenness_centrality(&graph, false, true)`. The steps and their order are reflow2's, so the numbers are the
//! same to the last bit: sources in index order, each record's neighbours in index order, the dependencies summed
//! back in the reverse of the order they were reached. reflow2's weighted variant (Dijkstra over link costs) is not
//! carried: the design network is unweighted, and reflow2 never asks for it here (section 7, "the part the network
//! and centrality need").
//!
//! It cannot be moved forward cheaply, so it is dropped whenever the design network is, and built again from the
//! network on the next ask (choice V5).

use std::collections::VecDeque;
use std::sync::Arc;

use graph::View;

use crate::network::Network;
use crate::{Derived, Views, ViewsError};

/// The centrality measure as of one commit: one number per record of the design network it was worked out over.
#[derive(Debug, Clone, PartialEq)]
pub struct Centrality {
    network: Arc<Network>,
    scores: Vec<f64>,
}

impl Centrality {
    /// The measure over `network`; `None` when `stopped` answers true between two sources (choice V5).
    pub(crate) fn over(network: Arc<Network>, stopped: &dyn Fn() -> bool) -> Option<Centrality> {
        let scores = betweenness_until(network.adjacency(), true, stopped)?;
        Some(Centrality { network, scores })
    }

    /// The number of the record `id`, or `None` when it is not a record of the network.
    pub fn of(&self, id: &str) -> Option<f64> {
        self.network.index_of(id).map(|i| self.scores[i])
    }

    /// Every record's number, in the network's order (its records in sorted id order).
    pub fn scores(&self) -> &[f64] {
        &self.scores
    }

    /// The network the measure was worked out over.
    pub fn network(&self) -> &Arc<Network> {
        &self.network
    }

    /// Each record's id and number, in sorted id order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> + '_ {
        self.network
            .ids()
            .iter()
            .map(String::as_str)
            .zip(self.scores.iter().copied())
    }
}

// Choice V5: the stop signal ends a build that runs past its call's time. The count of pairs reads nothing, so it
// asks the view whether its signal is raised between sources (interface 3, section 3; settled by the owner on
// 2026-12-07).
impl Views {
    /// The centrality measure as of `view`'s commit (interface 14, section 2): built from the design network on the
    /// first ask on a view, read on every later one. Another caller asking at the same time waits for the one build
    /// (choice V4); a build that is stopped or fails fills nothing, and fails the ask by name.
    pub fn centrality(&self, view: &View) -> Result<Arc<Centrality>, ViewsError> {
        self.state(view)
            .centrality(view, &self.definitions.network, &self.builds)
            .map_err(|e| match e {
                // The network is built on the way to the measure: a failure there is this ask's failure.
                ViewsError::NotBuilt { failure, .. } => ViewsError::NotBuilt {
                    result: Derived::Centrality,
                    failure,
                },
                other => other,
            })
    }
}

/// Single-source shortest paths from `s` by breadth-first search: each record's distance, its number of shortest
/// paths, the records one step before it on one, and the order they were reached in (reflow2's `bfs`, tracking
/// paths). Every link costs one.
struct Sssp {
    sigma: Vec<f64>,
    preds: Vec<Vec<usize>>,
    order: Vec<usize>,
}

/// Two path lengths closer than this are equal (reflow2's `EPS`; breadth-first distances are whole numbers).
const EPS: f64 = 1e-9;

fn shortest_paths(adjacency: &[Vec<usize>], s: usize) -> Sssp {
    let n = adjacency.len();
    let mut dist = vec![f64::INFINITY; n];
    let mut sigma = vec![0.0; n];
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut order = Vec::new();

    dist[s] = 0.0;
    sigma[s] = 1.0;
    let mut queue = VecDeque::new();
    queue.push_back(s);

    while let Some(v) = queue.pop_front() {
        order.push(v);
        for &w in &adjacency[v] {
            // First discovery of w: set its distance and enqueue.
            if dist[w].is_infinite() {
                dist[w] = dist[v] + 1.0;
                queue.push_back(w);
            }
            // w found on (another) shortest path through v.
            if (dist[w] - (dist[v] + 1.0)).abs() < EPS {
                sigma[w] += sigma[v];
                preds[w].push(v);
            }
        }
    }

    Sssp {
        sigma,
        preds,
        order,
    }
}

/// Betweenness centrality of every record of an undirected network given as each record's neighbours (reflow2's
/// `betweenness_centrality` with `weighted` false). An empty network gives an empty list. `stopped` is asked before
/// each source; when it answers true, the work ends and gives `None`.
pub(crate) fn betweenness_until(
    adjacency: &[Vec<usize>],
    normalized: bool,
    stopped: &dyn Fn() -> bool,
) -> Option<Vec<f64>> {
    let n = adjacency.len();
    if n == 0 {
        return Some(Vec::new());
    }

    let mut cb = vec![0.0; n];
    for s in 0..n {
        if stopped() {
            return None;
        }
        let sssp = shortest_paths(adjacency, s);
        // Brandes dependency accumulation, walking nodes in reverse finalization (non-increasing distance) order.
        let mut delta = vec![0.0; n];
        for &w in sssp.order.iter().rev() {
            for &v in &sssp.preds[w] {
                delta[v] += (sssp.sigma[v] / sssp.sigma[w]) * (1.0 + delta[w]);
            }
            if w != s {
                cb[w] += delta[w];
            }
        }
    }

    rescale(&mut cb, n, normalized);
    Some(cb)
}

/// reflow2's rescaling for an undirected network: `normalized` divides by the count of ordered endpoint pairs
/// `(n-1)(n-2)`, which also removes the double counting of each unordered pair; otherwise each score is halved.
fn rescale(cb: &mut [f64], n: usize, normalized: bool) {
    if normalized {
        if n > 2 {
            let scale = 1.0 / ((n - 1) as f64 * (n - 2) as f64);
            for c in cb.iter_mut() {
                *c *= scale;
            }
        }
        // n <= 2: every score is already 0; nothing to scale.
    } else {
        for c in cb.iter_mut() {
            *c *= 0.5;
        }
    }
}

#[cfg(test)]
mod tests {
    //! reflow2 0.105.0's own tests of `betweenness_centrality`, unweighted, on networks built as `views` builds
    //! them (records in sorted id order).

    use super::*;

    /// The measure never stopped, as reflow2's tests ask for it.
    fn betweenness(adjacency: &[Vec<usize>], normalized: bool) -> Vec<f64> {
        betweenness_until(adjacency, normalized, &|| false).expect("never stopped")
    }

    /// A network of the ids named by `links`, each link undirected.
    fn network(links: &[(&str, &str)]) -> Network {
        Network::from_links(links)
    }

    fn score(net: &Network, cb: &[f64], id: &str) -> f64 {
        cb[net.index_of(id).expect("a record of the network")]
    }

    fn undirected_path_abc() -> Network {
        // a - b - c. b is on the only shortest path between a and c.
        network(&[("a", "b"), ("b", "c")])
    }

    #[test]
    fn an_empty_network_has_no_scores() {
        assert!(betweenness(&[], true).is_empty());
    }

    #[test]
    fn the_middle_of_a_path_counts_its_one_pair_once_unnormalized() {
        let g = undirected_path_abc();
        let cb = betweenness(g.adjacency(), false);
        // Only the pair (a,c) has a between node, b. Unordered count once => 1.
        assert!((score(&g, &cb, "b") - 1.0).abs() < 1e-9, "{cb:?}");
        assert!(score(&g, &cb, "a").abs() < 1e-9);
        assert!(score(&g, &cb, "c").abs() < 1e-9);
    }

    #[test]
    fn the_middle_of_a_path_scores_one_normalized() {
        let g = undirected_path_abc();
        let cb = betweenness(g.adjacency(), true);
        // n=3: scale = 1/((3-1)(3-2)) = 1/2. Raw ordered count for b is 2 (a->c and c->a), so normalized = 1.0.
        assert!((score(&g, &cb, "b") - 1.0).abs() < 1e-9, "{cb:?}");
    }

    #[test]
    fn the_centre_of_a_star_lies_between_every_pair_of_leaves() {
        let g = network(&[("hub", "a"), ("hub", "b"), ("hub", "c")]);
        let cb = betweenness(g.adjacency(), false);
        // 3 unordered leaf pairs all pass through hub => 3.0.
        assert!((score(&g, &cb, "hub") - 3.0).abs() < 1e-9, "{cb:?}");
        for leaf in ["a", "b", "c"] {
            assert!(score(&g, &cb, leaf).abs() < 1e-9);
        }
    }

    #[test]
    fn two_equal_shortest_paths_split_the_credit() {
        // Square a-b, a-c, b-d, c-d. Between a and d there are two equal shortest paths (via b, via c), so b and c
        // each get half credit.
        let g = network(&[("a", "b"), ("a", "c"), ("b", "d"), ("c", "d")]);
        let cb = betweenness(g.adjacency(), false);
        assert!((score(&g, &cb, "b") - 0.5).abs() < 1e-9, "{cb:?}");
        assert!((score(&g, &cb, "c") - 0.5).abs() < 1e-9, "{cb:?}");
    }
}
