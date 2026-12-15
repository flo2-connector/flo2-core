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

/// A record no shortest path from the source has reached.
const UNREACHED: u32 = u32::MAX;

/// Betweenness centrality of every record of an undirected network given as each record's neighbours (reflow2's
/// `betweenness_centrality` with `weighted` false, over its `bfs`). An empty network gives an empty list. `stopped`
/// is asked before each source; when it answers true, the work ends and gives `None`.
///
/// The numbers are reflow2's to the last bit: the same sources in the same order, each record reached in the same
/// order, and each sum added to in the same order. How they are worked out is not reflow2's (build 5, step 11).
/// reflow2 made, for every source, a list of lists of the records one step before each record, and new lists of
/// distances, path counts and shares; measured on a design of the everyday size (about 9,500 records and 83,000
/// links), about four tenths of the time went on making and freeing them. Here the neighbours are laid out once in
/// one run of numbers, the working lists are made once and only what the last source reached is cleared, and the
/// records one step before a record are found again from the distances: a neighbour is one step before a record
/// exactly when its distance is one less.
pub(crate) fn betweenness_until(
    adjacency: &[Vec<usize>],
    normalized: bool,
    stopped: &dyn Fn() -> bool,
) -> Option<Vec<f64>> {
    let n = adjacency.len();
    if n == 0 {
        return Some(Vec::new());
    }
    // A record's place is held in 32 bits: half the memory to walk for every link. A design with more records than
    // that holds is far past what one process can read, so it is worked out the plain way and not refused.
    if n >= UNREACHED as usize {
        return plain::betweenness_until(adjacency, normalized, stopped);
    }

    // Every record's neighbours, one after another, and where each record's begin.
    let mut begins: Vec<usize> = Vec::with_capacity(n + 1);
    let mut neighbours: Vec<u32> = Vec::with_capacity(adjacency.iter().map(Vec::len).sum());
    for each in adjacency {
        begins.push(neighbours.len());
        neighbours.extend(each.iter().map(|&w| w as u32));
    }
    begins.push(neighbours.len());
    let of = |v: u32| &neighbours[begins[v as usize]..begins[v as usize + 1]];

    let mut cb = vec![0.0; n];
    let mut dist: Vec<u32> = vec![UNREACHED; n];
    // The number of shortest paths from the source to each record.
    let mut sigma: Vec<f64> = vec![0.0; n];
    let mut delta: Vec<f64> = vec![0.0; n];
    // The records the source reaches, in the order they were reached: the queue of the search, and then, read
    // backwards, the order the shares are gathered in.
    let mut order: Vec<u32> = Vec::with_capacity(n);

    for s in 0..n as u32 {
        if stopped() {
            return None;
        }
        for &v in &order {
            dist[v as usize] = UNREACHED;
            sigma[v as usize] = 0.0;
            delta[v as usize] = 0.0;
        }
        order.clear();

        // Breadth-first from the source; every link costs one.
        dist[s as usize] = 0;
        sigma[s as usize] = 1.0;
        order.push(s);
        let mut next = 0;
        while next < order.len() {
            let v = order[next];
            next += 1;
            let beyond = dist[v as usize] + 1;
            let paths = sigma[v as usize];
            for &w in of(v) {
                // First discovery of w: set its distance and put it in the queue.
                if dist[w as usize] == UNREACHED {
                    dist[w as usize] = beyond;
                    order.push(w);
                }
                // w found on (another) shortest path through v.
                if dist[w as usize] == beyond {
                    sigma[w as usize] += paths;
                }
            }
        }

        // Brandes dependency accumulation, walking records in reverse order of reaching them (non-increasing
        // distance). A neighbour one step nearer the source is one step before w on a shortest path.
        for &w in order.iter().rev() {
            let at = dist[w as usize];
            if at > 0 {
                let before = at - 1;
                let through = 1.0 + delta[w as usize];
                let paths = sigma[w as usize];
                for &v in of(w) {
                    if dist[v as usize] == before {
                        delta[v as usize] += (sigma[v as usize] / paths) * through;
                    }
                }
            }
            if w != s {
                cb[w as usize] += delta[w as usize];
            }
        }
    }

    rescale(&mut cb, n, normalized);
    Some(cb)
}

/// reflow2's own way of working the measure out, list for list: what [`betweenness_until`] is held equal to, bit
/// for bit, by this module's tests, and what works out a network too large for 32-bit places.
mod plain {
    use std::collections::VecDeque;

    use super::rescale;

    /// Single-source shortest paths from `s` by breadth-first search: each record's number of shortest paths, the
    /// records one step before it on one, and the order they were reached in (reflow2's `bfs`, tracking paths).
    /// Every link costs one.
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

    pub(super) fn betweenness_until(
        adjacency: &[Vec<usize>],
        normalized: bool,
        stopped: &dyn Fn() -> bool,
    ) -> Option<Vec<f64>> {
        let n = adjacency.len();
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

    /// Neighbours as `views` builds them: every link both ways, sorted, each once, no record linked to itself.
    /// `links` of them among `records`, picked by a fixed rule so that the test is the same on every run.
    fn made_up(records: usize, links: usize, seed: u64) -> Vec<Vec<usize>> {
        let mut state = seed;
        let mut next = move |below: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((state >> 33) as usize) % below
        };
        let mut adjacency = vec![Vec::new(); records];
        for _ in 0..links {
            // Every fourth link goes to one of a few records, as a release's links do in a real design.
            let a = next(records);
            let b = if next(4) == 0 {
                next(records.min(5))
            } else {
                next(records)
            };
            if a != b {
                adjacency[a].push(b);
                adjacency[b].push(a);
            }
        }
        for each in &mut adjacency {
            each.sort_unstable();
            each.dedup();
        }
        adjacency
    }

    #[test]
    fn the_numbers_are_reflow2s_to_the_last_bit() {
        let shapes = [
            (1, 0),
            (2, 1),
            (3, 2),
            (12, 6), // several islands, and records with no link
            (40, 30),
            (40, 200),  // many shortest paths of equal length
            (150, 160), // long ways round
            (300, 2_500),
        ];
        for (i, (records, links)) in shapes.into_iter().enumerate() {
            let adjacency = made_up(records, links, 17 + i as u64);
            for normalized in [true, false] {
                let ours =
                    betweenness_until(&adjacency, normalized, &|| false).expect("never stopped");
                let plain = plain::betweenness_until(&adjacency, normalized, &|| false)
                    .expect("never stopped");
                let bits = |scores: &[f64]| scores.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                assert_eq!(
                    bits(&ours),
                    bits(&plain),
                    "{records} records, {links} links, normalized {normalized}"
                );
            }
            assert!(betweenness_until(&adjacency, true, &|| true).is_none());
        }
    }

    /// The measure takes at most two thirds of the time of reflow2's own way of working it out, on a network shaped
    /// like a design's (a few records linked to very many), in the same run so that the machine does not matter.
    /// Watched failing before the measure was worked out this way: the two were one function. Measured on
    /// 2026-12-15: on a design of the everyday size 9.3 s before and 3.1 s after; on this test's network, which is
    /// much smaller, 247 ms and 131 ms in a release build. In a build that is not optimised the two are closer
    /// still (1,025 ms and 809 ms), so this is run by hand in a release build, with the timing of the tools:
    /// `cargo test -p views --release --lib -- --ignored --nocapture`.
    #[test]
    #[ignore = "a timing: run by hand in a release build, with the timing of the tools (docs/checks.md, section 5)"]
    fn the_measure_takes_two_thirds_of_the_time_of_reflow2s_own_way() {
        let adjacency = made_up(1_200, 10_500, 5);
        let shortest = |work: &dyn Fn()| {
            (0..3)
                .map(|_| {
                    let start = std::time::Instant::now();
                    work();
                    start.elapsed()
                })
                .min()
                .unwrap_or_default()
        };
        let mut ours = std::time::Duration::MAX;
        let mut plain = std::time::Duration::MAX;
        // The two take turns, so that a busy moment on the machine falls on both.
        for _ in 0..3 {
            ours = ours.min(shortest(&|| {
                std::hint::black_box(betweenness_until(&adjacency, true, &|| false));
            }));
            plain = plain.min(shortest(&|| {
                std::hint::black_box(plain::betweenness_until(&adjacency, true, &|| false));
            }));
        }
        println!(
            "TIME the measure on 1,200 records and about 10,000 links: {:.0} ms, reflow2's own way {:.0} ms",
            ours.as_secs_f64() * 1e3,
            plain.as_secs_f64() * 1e3
        );
        assert!(
            ours * 3 <= plain * 2,
            "the measure took {ours:?}; reflow2's own way took {plain:?}, which is less than one and a half times as long"
        );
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
