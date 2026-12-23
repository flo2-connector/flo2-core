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

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};

use graph::CommitView;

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
    pub fn centrality(&self, view: &dyn CommitView) -> Result<Arc<Centrality>, ViewsError> {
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

/// A record's place in the network, and a count of links from a source, in as few bytes as the network allows: a walk
/// reads both for every link, and the less there is of them the more of them stay near the processor. On four threads
/// that share it with other work, the measure takes an eighth less time in 16 bits than in 32 (build 8, step 10).
trait Place: Copy + Eq + Send + Sync {
    /// The distance of a record no shortest path from the source has reached: more than any other.
    const UNREACHED: Self;
    fn of(place: usize) -> Self;
    fn at(self) -> usize;
}

impl Place for u16 {
    const UNREACHED: Self = Self::MAX;
    fn of(place: usize) -> Self {
        place as Self
    }
    fn at(self) -> usize {
        self as usize
    }
}

impl Place for u32 {
    const UNREACHED: Self = Self::MAX;
    fn of(place: usize) -> Self {
        place as Self
    }
    fn at(self) -> usize {
        self as usize
    }
}

/// The most threads one measure is worked out on: the caller's and three more. flo2.io's server has four processors,
/// and what a fifth would add is little beside what it would take from the calls answered at the same time.
const MOST_THREADS: usize = 4;

/// Fewer sources than this are walked on the caller's thread alone: a network this small takes a few milliseconds.
const SOURCES_FOR_ONE_THREAD: usize = 512;

/// What one thread keeps of its walks before it adds them. Added walk by walk, the threads went in step and mostly waited
/// for each other: on processors with other work the measure was no faster on four than on two.
const KEPT_FOR_ONE_THREAD: usize = 2 * 1024 * 1024;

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
///
/// The sources are walked on several threads (build 8, step 10): each walk needs nothing of another. A thread takes a run
/// of sources, keeps what each walk gave, and adds them when the walks of every source before the run have been added,
/// so the sums are added to in the sources' order whatever the threads do.
pub(crate) fn betweenness_until(
    adjacency: &[Vec<usize>],
    normalized: bool,
    stopped: &dyn Fn() -> bool,
) -> Option<Vec<f64>> {
    let threads = if adjacency.len() < SOURCES_FOR_ONE_THREAD {
        1
    } else {
        std::thread::available_parallelism()
            .map_or(1, std::num::NonZero::get)
            .min(MOST_THREADS)
    };
    let run = (KEPT_FOR_ONE_THREAD / size_of::<f64>() / adjacency.len().max(1)).clamp(1, 32);
    betweenness_on(threads, run, adjacency, normalized, stopped)
}

/// [`betweenness_until`] on this many threads, the caller's one of them, each taking `run` sources at a time.
fn betweenness_on(
    threads: usize,
    run: usize,
    adjacency: &[Vec<usize>],
    normalized: bool,
    stopped: &dyn Fn() -> bool,
) -> Option<Vec<f64>> {
    let n = adjacency.len();
    if n == 0 {
        return Some(Vec::new());
    }
    if stopped() {
        return None;
    }
    // A design with more records than 32 bits hold is far past what one process can read, so it is worked out the plain
    // way and not refused.
    let mut cb = if n < u16::MAX as usize {
        sums_on(threads, run, &LaidOut::<u16>::of(adjacency), stopped)?
    } else if n < u32::MAX as usize {
        sums_on(threads, run, &LaidOut::<u32>::of(adjacency), stopped)?
    } else {
        return plain::betweenness_until(adjacency, normalized, stopped);
    };
    rescale(&mut cb, n, normalized);
    Some(cb)
}

/// What every walk gave each record, added up.
fn sums_on<P: Place>(
    threads: usize,
    run: usize,
    network: &LaidOut<P>,
    stopped: &dyn Fn() -> bool,
) -> Option<Vec<f64>> {
    let sums = Sums::new(network.records());
    std::thread::scope(|scope| {
        for _ in 1..threads {
            scope.spawn(|| sums.add_every_walk(network, run, &|| false));
        }
        // The stop signal is the caller's to read; the other threads learn of it from the sums.
        sums.add_every_walk(network, run, stopped);
    });
    sums.whole()
}

/// Every record's neighbours, one after another, and where each record's begin.
struct LaidOut<P> {
    begins: Vec<usize>,
    neighbours: Vec<P>,
}

impl<P: Place> LaidOut<P> {
    fn of(adjacency: &[Vec<usize>]) -> Self {
        let mut begins: Vec<usize> = Vec::with_capacity(adjacency.len() + 1);
        let mut neighbours: Vec<P> = Vec::with_capacity(adjacency.iter().map(Vec::len).sum());
        for each in adjacency {
            begins.push(neighbours.len());
            neighbours.extend(each.iter().map(|&w| P::of(w)));
        }
        begins.push(neighbours.len());
        Self { begins, neighbours }
    }

    fn of_record(&self, v: P) -> &[P] {
        &self.neighbours[self.begins[v.at()]..self.begins[v.at() + 1]]
    }

    fn records(&self) -> usize {
        self.begins.len() - 1
    }
}

/// The sums the walks add to, each walk in its source's turn.
struct Sums {
    /// The next source no thread has taken.
    next: AtomicUsize,
    /// Set when the work is to end with nothing: the caller's stop signal, or a thread that failed.
    ended: AtomicBool,
    added: Mutex<Added>,
    turn: Condvar,
}

/// The sums as they stand, and how many sources' walks are in them.
struct Added {
    sums: Vec<f64>,
    sources: usize,
}

impl Sums {
    fn new(n: usize) -> Self {
        Self {
            next: AtomicUsize::new(0),
            ended: AtomicBool::new(false),
            added: Mutex::new(Added {
                sums: vec![0.0; n],
                sources: 0,
            }),
            turn: Condvar::new(),
        }
    }

    /// Take the next `run` sources, walk from each, and add what the walks gave in the run's turn, until none is left.
    /// `stopped` is asked before each source.
    fn add_every_walk<P: Place>(
        &self,
        network: &LaidOut<P>,
        run: usize,
        stopped: &dyn Fn() -> bool,
    ) {
        // Whatever ends this thread before its work is done, no other waits for a turn that never comes.
        let mut ends = EndsTheRest {
            sums: self,
            done: false,
        };
        let n = network.records();
        let mut walk = Walk::new(n);
        let mut gave = vec![0.0; run * n];
        loop {
            let first = self.next.fetch_add(run, Ordering::Relaxed);
            if first >= n {
                ends.done = true;
                return;
            }
            let sources = first..(first + run).min(n);
            for (source, gave) in sources.clone().zip(gave.chunks_exact_mut(n)) {
                if self.ended.load(Ordering::Relaxed) || stopped() {
                    return;
                }
                walk.from(network, P::of(source));
                gave.copy_from_slice(&walk.delta);
                // What a source is given of its own walk is not counted.
                gave[source] = 0.0;
            }
            let mut added = self.added.lock().unwrap_or_else(PoisonError::into_inner);
            while added.sources != first {
                if self.ended.load(Ordering::Relaxed) {
                    return;
                }
                added = self
                    .turn
                    .wait(added)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            // A record a walk did not reach was given nothing, and adding nothing changes no bit of a sum.
            for (_, gave) in sources.clone().zip(gave.chunks_exact(n)) {
                for (sum, gave) in added.sums.iter_mut().zip(gave) {
                    *sum += gave;
                }
            }
            added.sources = sources.end;
            drop(added);
            self.turn.notify_all();
        }
    }

    /// The sums, when every source's walk is in them and nothing ended the work.
    fn whole(self) -> Option<Vec<f64>> {
        if self.ended.into_inner() {
            return None;
        }
        let added = self
            .added
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        (added.sources == added.sums.len()).then_some(added.sums)
    }
}

/// Ends the other threads' work when the one that holds it ends before its own is done.
struct EndsTheRest<'a> {
    sums: &'a Sums,
    done: bool,
}

impl Drop for EndsTheRest<'_> {
    fn drop(&mut self) {
        if !self.done {
            // Under the lock, so that no thread is between reading the flag and waiting.
            let _held = self
                .sums
                .added
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            self.sums.ended.store(true, Ordering::Relaxed);
            self.sums.turn.notify_all();
        }
    }
}

/// One source's walk: the working lists of a thread, made once and cleared of what the last source reached.
struct Walk<P> {
    dist: Vec<P>,
    /// The number of shortest paths from the source to each record.
    sigma: Vec<f64>,
    delta: Vec<f64>,
    /// The records the source reaches, in the order they were reached, itself first: the queue of the search, and then,
    /// read backwards, the order the shares are gathered in.
    order: Vec<P>,
}

impl<P: Place> Walk<P> {
    fn new(n: usize) -> Self {
        Self {
            dist: vec![P::UNREACHED; n],
            sigma: vec![0.0; n],
            delta: vec![0.0; n],
            order: Vec::with_capacity(n),
        }
    }

    /// Walk from the source `s`: `delta` then holds what it adds to the sum of each record in `order` but itself.
    fn from(&mut self, network: &LaidOut<P>, s: P) {
        let Self {
            dist,
            sigma,
            delta,
            order,
        } = self;
        for &v in order.iter() {
            dist[v.at()] = P::UNREACHED;
            sigma[v.at()] = 0.0;
            delta[v.at()] = 0.0;
        }
        order.clear();

        // Breadth-first from the source; every link costs one.
        dist[s.at()] = P::of(0);
        sigma[s.at()] = 1.0;
        order.push(s);
        let mut next = 0;
        while next < order.len() {
            let v = order[next];
            next += 1;
            let beyond = P::of(dist[v.at()].at() + 1);
            let paths = sigma[v.at()];
            for &w in network.of_record(v) {
                // First discovery of w: set its distance and put it in the queue.
                if dist[w.at()] == P::UNREACHED {
                    dist[w.at()] = beyond;
                    order.push(w);
                }
                // w found on (another) shortest path through v.
                if dist[w.at()] == beyond {
                    sigma[w.at()] += paths;
                }
            }
        }

        // Brandes dependency accumulation, walking records in reverse order of reaching them (non-increasing
        // distance). A neighbour one step nearer the source is one step before w on a shortest path.
        for &w in order.iter().rev() {
            let at = dist[w.at()].at();
            if at > 0 {
                let before = P::of(at - 1);
                let through = 1.0 + delta[w.at()];
                let paths = sigma[w.at()];
                for &v in network.of_record(w) {
                    if dist[v.at()] == before {
                        delta[v.at()] += (sigma[v.at()] / paths) * through;
                    }
                }
            }
        }
    }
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
                let plain = plain::betweenness_until(&adjacency, normalized, &|| false)
                    .expect("never stopped");
                let bits = |scores: &[f64]| scores.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                // On as many threads as this machine gives, and on numbers of them of the test's own.
                let ours =
                    betweenness_until(&adjacency, normalized, &|| false).expect("never stopped");
                assert_eq!(
                    bits(&ours),
                    bits(&plain),
                    "{records} records, {links} links"
                );
                for (threads, run) in [(1, 1), (1, 5), (2, 1), (3, 4), (7, 32)] {
                    let ours = betweenness_on(threads, run, &adjacency, normalized, &|| false)
                        .expect("never stopped");
                    assert_eq!(
                        bits(&ours),
                        bits(&plain),
                        "{records} records, {links} links, normalized {normalized}, {threads} threads of {run}"
                    );
                }
            }
            for threads in [1, 3] {
                assert!(betweenness_on(threads, 4, &adjacency, true, &|| true).is_none());
            }
        }
    }

    /// Stopped part of the way, the work ends and gives nothing, however many threads it is on; and it ends soon: no
    /// thread waits for a turn that never comes.
    #[test]
    fn a_stop_part_of_the_way_ends_every_thread() {
        let adjacency = made_up(600, 3_000, 3);
        // Said within the caller's first run of sources, whatever share of them the other threads have taken by then.
        for threads in [1, 2, 4] {
            let asked = std::cell::Cell::new(0);
            let stopped = || {
                asked.set(asked.get() + 1);
                asked.get() > 4
            };
            assert!(betweenness_on(threads, 8, &adjacency, true, &stopped).is_none());
            assert_eq!(asked.get(), 5, "not asked again once it has said to stop");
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

    /// The time on one thread and on several, for a network the size of the everyday design's (9,500 records, a hundred
    /// and twenty of them linked to hundreds), run by hand as the timing above is.
    #[test]
    #[ignore = "a timing: run by hand in a release build, with the timing of the tools (docs/checks.md, section 5)"]
    fn the_measure_on_one_thread_and_on_several() {
        let (records, hubs, each) = (9_500, 120, 640);
        let mut adjacency = made_up(records, 12_000, 7);
        for hub in 0..hubs {
            for i in 0..each {
                let shipped = hubs + (hub * 11 + i) % 1_300;
                adjacency[hub].push(shipped);
                adjacency[shipped].push(hub);
            }
        }
        for each in &mut adjacency {
            each.sort_unstable();
            each.dedup();
        }
        for (threads, run) in [(1, 1), (1, 27), (2, 27), (4, 1), (4, 8), (4, 27)] {
            let started = std::time::Instant::now();
            std::hint::black_box(betweenness_on(threads, run, &adjacency, true, &|| false));
            println!(
                "TIME the measure on {records} records, {threads} thread(s), {run} source(s) at a time: {:.2} s",
                started.elapsed().as_secs_f64()
            );
        }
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
