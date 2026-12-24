//! The graph algorithms the network defect checks read: the groups of an undirected network, the records whose loss
//! cuts it, and the loops of a directed one.
//!
//! Drawn from reflow2 0.105.0's `graphalg` (`components.rs` `connected_components`, `cuts.rs` `cut_structure`,
//! `scc.rs` `strongly_connected_components`, `cycles.rs` `find_cycle`, and `graph.rs` `GraphBuilder::build`) and
//! `structure.rs` (`nontrivial_component_count`, `nontrivial_component_count_without`), kept step for step: which
//! cycle a loop is named by, and so its words, follows the order each walk takes.

use std::collections::{BTreeSet, HashMap, VecDeque};

use views::Network;

/// The groups of records the network's links join, each a list of indexes in order, the groups in the order of
/// their first record (reflow2's `connected_components(..).groups()`).
pub(super) fn groups(net: &Network) -> Vec<Vec<usize>> {
    let n = net.len();
    let mut label = vec![usize::MAX; n];
    let mut count = 0;
    for start in 0..n {
        if label[start] != usize::MAX {
            continue;
        }
        label[start] = count;
        let mut queue = VecDeque::from([start]);
        while let Some(u) = queue.pop_front() {
            for &v in net.neighbours(u) {
                if label[v] == usize::MAX {
                    label[v] = count;
                    queue.push_back(v);
                }
            }
        }
        count += 1;
    }
    let mut out = vec![Vec::new(); count];
    for (i, &l) in label.iter().enumerate() {
        out[l].push(i);
    }
    out
}

/// How many groups of two records or more the network holds, leaving out the ones `gone` says, by index, and the record
/// at `masked` when one is named.
pub(super) fn groups_of_two_or_more(net: &Network, gone: &[bool], masked: Option<usize>) -> usize {
    let n = net.len();
    let mut seen = gone.to_vec();
    if let Some(m) = masked
        && m < n
    {
        seen[m] = true;
    }
    let mut count = 0;
    let mut stack = Vec::new();
    for start in 0..n {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let mut size = 0usize;
        while let Some(i) = stack.pop() {
            size += 1;
            for &j in net.neighbours(i) {
                if !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        if size >= 2 {
            count += 1;
        }
    }
    count
}

/// The records whose loss splits the group they are in, by index, in order (reflow2's `cut_structure`), in the network
/// without the ones `gone` says, by index.
pub(super) fn cut_records(net: &Network, gone: &[bool]) -> Vec<usize> {
    const UNVISITED: usize = usize::MAX;
    struct Frame {
        node: usize,
        parent: usize,
        next: usize,
    }
    let n = net.len();
    let mut disc = vec![UNVISITED; n];
    let mut low = vec![0usize; n];
    let mut cut = vec![false; n];
    let mut timer = 0usize;
    for start in 0..n {
        if disc[start] != UNVISITED || gone[start] {
            continue;
        }
        disc[start] = timer;
        low[start] = timer;
        timer += 1;
        let mut root_children = 0usize;
        let mut stack = vec![Frame {
            node: start,
            parent: UNVISITED,
            next: 0,
        }];
        while let Some(top) = stack.last_mut() {
            let u = top.node;
            let parent = top.parent;
            let neighbours = net.neighbours(u);
            if top.next < neighbours.len() {
                let v = neighbours[top.next];
                top.next += 1;
                if v == parent || gone[v] {
                    continue;
                }
                if disc[v] == UNVISITED {
                    disc[v] = timer;
                    low[v] = timer;
                    timer += 1;
                    if u == start {
                        root_children += 1;
                    }
                    stack.push(Frame {
                        node: v,
                        parent: u,
                        next: 0,
                    });
                } else {
                    low[u] = low[u].min(disc[v]);
                }
            } else {
                let u_low = low[u];
                stack.pop();
                if let Some(p) = stack.last().map(|f| f.node) {
                    low[p] = low[p].min(u_low);
                    if p != start && u_low >= disc[p] {
                        cut[p] = true;
                    }
                }
            }
        }
        if root_children > 1 {
            cut[start] = true;
        }
    }
    (0..n).filter(|&v| cut[v]).collect()
}

/// A directed network of ids: each id at the place it was first named, each link once, a link from an id to
/// itself dropped, each id's links out in index order (reflow2's `GraphBuilder::build(true)`).
#[derive(Debug, Default)]
pub(super) struct Directed {
    ids: Vec<String>,
    place: HashMap<String, usize>,
    out: Vec<BTreeSet<usize>>,
}

impl Directed {
    /// The place of `id`, named now when it was not before.
    pub(super) fn add(&mut self, id: &str) -> usize {
        if let Some(&i) = self.place.get(id) {
            return i;
        }
        let i = self.ids.len();
        self.ids.push(id.to_string());
        self.place.insert(id.to_string(), i);
        self.out.push(BTreeSet::new());
        i
    }

    /// A link from `from` to `to`.
    pub(super) fn link(&mut self, from: &str, to: &str) {
        let f = self.add(from);
        let t = self.add(to);
        if f != t {
            self.out[f].insert(t);
        }
    }

    /// The id at `i`.
    pub(super) fn id(&self, i: usize) -> &str {
        &self.ids[i]
    }

    /// The groups in which every id reaches every other, each a list of indexes in order, in the order Tarjan's
    /// walk closes them (reflow2's `strongly_connected_components(..).groups()`).
    pub(super) fn strong_groups(&self) -> Vec<Vec<usize>> {
        const UNVISITED: usize = usize::MAX;
        let n = self.ids.len();
        let out: Vec<Vec<usize>> = self
            .out
            .iter()
            .map(|s| s.iter().copied().collect())
            .collect();
        let mut index = vec![UNVISITED; n];
        let mut lowlink = vec![0usize; n];
        let mut on_stack = vec![false; n];
        let mut label = vec![UNVISITED; n];
        let mut path: Vec<usize> = Vec::new();
        let mut counter = 0usize;
        let mut count = 0usize;
        let mut work: Vec<(usize, usize)> = Vec::new();
        for start in 0..n {
            if index[start] != UNVISITED {
                continue;
            }
            index[start] = counter;
            lowlink[start] = counter;
            counter += 1;
            path.push(start);
            on_stack[start] = true;
            work.push((start, 0));
            while let Some(&(v, next)) = work.last() {
                if next < out[v].len() {
                    if let Some(top) = work.last_mut() {
                        top.1 += 1;
                    }
                    let w = out[v][next];
                    if index[w] == UNVISITED {
                        index[w] = counter;
                        lowlink[w] = counter;
                        counter += 1;
                        path.push(w);
                        on_stack[w] = true;
                        work.push((w, 0));
                    } else if on_stack[w] {
                        lowlink[v] = lowlink[v].min(index[w]);
                    }
                } else {
                    if lowlink[v] == index[v] {
                        while let Some(w) = path.pop() {
                            on_stack[w] = false;
                            label[w] = count;
                            if w == v {
                                break;
                            }
                        }
                        count += 1;
                    }
                    work.pop();
                    if let Some(&(parent, _)) = work.last() {
                        lowlink[parent] = lowlink[parent].min(lowlink[v]);
                    }
                }
            }
        }
        let mut groups = vec![Vec::new(); count];
        for (i, &l) in label.iter().enumerate() {
            groups[l].push(i);
        }
        groups
    }

    /// The first loop a depth-first walk from each id in order meets, as the indexes along it from where it closes
    /// (reflow2's `find_cycle`).
    pub(super) fn first_loop(&self) -> Option<Vec<usize>> {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Colour {
            White,
            Grey,
            Black,
        }
        let n = self.ids.len();
        let out: Vec<Vec<usize>> = self
            .out
            .iter()
            .map(|s| s.iter().copied().collect())
            .collect();
        let mut colour = vec![Colour::White; n];
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for start in 0..n {
            if colour[start] != Colour::White {
                continue;
            }
            colour[start] = Colour::Grey;
            stack.push((start, 0));
            while let Some(&(u, next)) = stack.last() {
                if next < out[u].len() {
                    if let Some(top) = stack.last_mut() {
                        top.1 += 1;
                    }
                    let v = out[u][next];
                    match colour[v] {
                        Colour::White => {
                            colour[v] = Colour::Grey;
                            stack.push((v, 0));
                        }
                        Colour::Grey => {
                            let from = stack.iter().position(|f| f.0 == v)?;
                            return Some(stack[from..].iter().map(|f| f.0).collect());
                        }
                        Colour::Black => {}
                    }
                } else {
                    colour[u] = Colour::Black;
                    stack.pop();
                }
            }
        }
        None
    }

    /// The links out of `i`, by index, in order.
    pub(super) fn out_of(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.out[i].iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn directed(links: &[(&str, &str)]) -> Directed {
        let mut d = Directed::default();
        for (f, t) in links {
            d.add(f);
            d.add(t);
        }
        for (f, t) in links {
            d.link(f, t);
        }
        d
    }

    #[test]
    fn a_loop_is_found_in_its_group_and_named_from_where_it_closes() {
        let d = directed(&[("a", "b"), ("b", "c"), ("c", "a"), ("c", "d")]);
        let groups = d.strong_groups();
        assert!(groups.contains(&vec![0, 1, 2]));
        assert!(groups.contains(&vec![3]));
        assert_eq!(d.first_loop(), Some(vec![0, 1, 2]));
        let tree = directed(&[("a", "b"), ("a", "c")]);
        assert_eq!(tree.first_loop(), None);
    }
}
