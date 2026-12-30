//! The needs among an increment's items, worked out of the links the caller has read: the order they give, the longest
//! chain of them, and the circle they run in when they do (detailed design 15, "The order the needs give"). A need is a
//! DEPENDS_ON link from an item to the item it needs first, and it counts when both its ends are among the items.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use graph::{GraphError, Link, Reader};
use schema::names;

/// The needs among a set of items: for each item that needs another of the set, the ones it needs.
pub(crate) type Needs = BTreeMap<String, BTreeSet<String>>;

/// The hops of a circle of needs, each item needing the next and the last the first: "'a' needs 'b', 'b' needs 'a'".
pub(crate) fn hops(circle: &[String]) -> String {
    (0..circle.len())
        .map(|i| format!("'{}' needs '{}'", circle[i], circle[(i + 1) % circle.len()]))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A circle said from its least id, so that one circle has one name.
fn from_its_least(mut circle: Vec<String>) -> Vec<String> {
    if let Some(least) = (0..circle.len()).min_by_key(|i| &circle[*i]) {
        circle.rotate_left(least);
    }
    circle
}

/// Of the records `item` depends on, the others among `items`; none when there is none.
fn among(
    items: &BTreeSet<String>,
    item: &str,
    ends: impl IntoIterator<Item = String>,
) -> Option<BTreeSet<String>> {
    let among: BTreeSet<String> = ends
        .into_iter()
        .filter(|needed| needed != item && items.contains(needed))
        .collect();
    (!among.is_empty()).then_some(among)
}

/// The DEPENDS_ON links among `items`: each item's links out, keeping those that end at another of them. A link to
/// a record outside the set is not followed, so the reading never leaves the increment.
pub(crate) fn needs_among<R: Reader + ?Sized>(
    reader: &R,
    items: &BTreeSet<String>,
) -> Result<Needs, GraphError> {
    let mut needs = Needs::new();
    for item in items {
        let out: Vec<Link> = reader
            .links_out(item, Some(names::link::DEPENDS_ON))?
            .collect::<Result<_, _>>()?;
        if let Some(among) = among(items, item, out.into_iter().map(|link| link.to)) {
            needs.insert(item.clone(), among);
        }
    }
    Ok(needs)
}

/// The shortest way along the needs from `from` to `to`, both named, or `None` when there is none. Among ways of
/// one length, the one met first reading each item's needs in the order of their ids.
fn way(needs: &Needs, from: &str, to: &str) -> Option<Vec<String>> {
    let mut came_from: BTreeMap<&str, &str> = BTreeMap::new();
    let mut seen: BTreeSet<&str> = BTreeSet::from([from]);
    let mut next: VecDeque<&str> = VecDeque::from([from]);
    while let Some(at) = next.pop_front() {
        if at == to {
            let mut back = vec![at.to_string()];
            let mut at = at;
            while let Some(before) = came_from.get(at) {
                back.push((*before).to_string());
                at = *before;
            }
            back.reverse();
            return Some(back);
        }
        for needed in needs.get(at).into_iter().flatten() {
            if seen.insert(needed.as_str()) {
                came_from.insert(needed.as_str(), at);
                next.push_back(needed.as_str());
            }
        }
    }
    None
}

/// The circle a need from `item` to `needed` is part of, when the needs lead from `needed` back to `item`: each
/// item needing the next and the last the first, said from its least id.
pub(crate) fn circle_through(needs: &Needs, item: &str, needed: &str) -> Option<Vec<String>> {
    let mut back = way(needs, needed, item)?;
    back.pop();
    let mut circle = vec![item.to_string()];
    circle.append(&mut back);
    Some(from_its_least(circle))
}

/// One circle of needs that passes through one of `items`, read in the order given: the first need of the first
/// item that the needs lead back from, each item needing the next and the last the first, said from its least id.
fn a_circle_among<'a>(needs: &Needs, items: impl Iterator<Item = &'a str>) -> Option<Vec<String>> {
    items
        .flat_map(|item| {
            needs
                .get(item)
                .into_iter()
                .flatten()
                .map(move |needed| (item, needed.as_str()))
        })
        .find_map(|(item, needed)| circle_through(needs, item, needed))
}

/// Some items in the order their needs give ([`order_of_needs`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct NeedsOrder {
    /// Every item handed in, once: first the ones the needs order, each after every item it needs; then, when the
    /// needs run in a circle, the ones they do not order, by id.
    pub(crate) order: Vec<String>,
    /// One circle among the items the needs do not order: each item needing the next and the last the first, said
    /// from its least id. Empty when the needs order every item.
    pub(crate) circle: Vec<String>,
}

/// `items` in the order their needs give. A need is a DEPENDS_ON link from an item to the item it needs first, and it
/// counts when both its ends are among `items`: `depends_on` is where those links of each item run, read by the
/// caller, and one that ends at itself or outside the set is passed over. The items are placed one at a time: each
/// time, among those not yet placed whose every need is placed, the one whose id comes first. So no item comes before
/// one it needs, and one set always gives one order. When items are left and none is free, the needs run in a circle
/// among what is left: those are placed in order of id, and one circle among them is answered. Nothing is refused and
/// nothing is written; the sentence a reply says of a circle is the caller's.
pub(crate) fn order_of_needs(
    items: &BTreeSet<String>,
    depends_on: BTreeMap<String, BTreeSet<String>>,
) -> NeedsOrder {
    let needs: Needs = depends_on
        .into_iter()
        .filter(|(item, _)| items.contains(item))
        .filter_map(|(item, ends)| Some((item.clone(), among(items, &item, ends)?)))
        .collect();
    // How many of its needs each item still waits on, and the items that wait on each item.
    let mut waits_on: BTreeMap<&str, usize> = items.iter().map(|i| (i.as_str(), 0)).collect();
    let mut needed_by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (item, needed) in &needs {
        waits_on.insert(item.as_str(), needed.len());
        for one in needed {
            needed_by
                .entry(one.as_str())
                .or_default()
                .push(item.as_str());
        }
    }
    let mut free: BTreeSet<&str> = waits_on
        .iter()
        .filter(|(_, left)| **left == 0)
        .map(|(item, _)| *item)
        .collect();
    let mut found = NeedsOrder::default();
    while let Some(item) = free.pop_first() {
        found.order.push(item.to_string());
        waits_on.remove(item);
        for waiting in needed_by.get(item).into_iter().flatten() {
            if let Some(left) = waits_on.get_mut(waiting) {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    free.insert(*waiting);
                }
            }
        }
    }
    if !waits_on.is_empty() {
        // What is left waits on a circle, or is on one. By id, which is the map's order.
        found.circle = a_circle_among(&needs, waits_on.keys().copied()).unwrap_or_default();
        found
            .order
            .extend(waits_on.keys().map(|item| (*item).to_string()));
    }
    found
}

/// What the needs among an increment's items give for its critical path.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Chain {
    /// The longest chain, from the item that needs nothing in it to the item that waits on all of it.
    Longest(Vec<String>),
    /// No item needs another.
    NoNeed,
    /// The needs run in a circle: its items, each needing the next and the last the first.
    Circle(Vec<String>),
}

/// The longest chain of needs among `items`, counted in items; among chains of one length, the one whose ids come
/// first when the two lists are compared id by id. Each item is placed once every item that needs it is placed, and
/// keeps the longest chain that goes on from it through the items that need it: its length and the item that
/// follows. Two chains of one length from one item differ first in the item that follows, so the least id there
/// settles a tie, and no list is kept for each item.
pub(crate) fn chain_of(needs: &Needs, items: &BTreeSet<String>) -> Chain {
    if needs.is_empty() {
        return Chain::NoNeed;
    }
    let mut waiting: BTreeMap<&str, usize> = items.iter().map(|i| (i.as_str(), 0)).collect();
    for needed in needs.values().flatten() {
        *waiting.entry(needed.as_str()).or_default() += 1;
    }
    let mut onward: BTreeMap<&str, (usize, Option<&str>)> =
        items.iter().map(|i| (i.as_str(), (1, None))).collect();
    let mut placeable: Vec<&str> = waiting
        .iter()
        .filter(|(_, left)| **left == 0)
        .map(|(item, _)| *item)
        .collect();
    let mut placed = 0usize;
    while let Some(item) = placeable.pop() {
        placed += 1;
        let length = onward.get(item).map_or(1, |(length, _)| *length) + 1;
        for needed in needs.get(item).into_iter().flatten() {
            let held = onward.entry(needed.as_str()).or_insert((1, None));
            if length > held.0 || (length == held.0 && held.1.is_some_and(|next| item < next)) {
                *held = (length, Some(item));
            }
            let left = waiting.entry(needed.as_str()).or_default();
            *left = left.saturating_sub(1);
            if *left == 0 {
                placeable.push(needed.as_str());
            }
        }
    }
    if placed < waiting.len() {
        // What is left waits on itself. The least id on a circle is the least of its own circle.
        let left = waiting
            .iter()
            .filter(|(_, left)| **left > 0)
            .map(|(item, _)| *item);
        return Chain::Circle(a_circle_among(needs, left).unwrap_or_default());
    }
    // The longest, and among equals the least first id: the lists differ there.
    let mut first: Option<(&str, usize)> = None;
    for (item, (length, _)) in &onward {
        if first.is_none_or(|(_, longest)| *length > longest) {
            first = Some((item, *length));
        }
    }
    let mut chain = Vec::new();
    let mut at = first.map(|(item, _)| item);
    while let Some(item) = at {
        chain.push(item.to_string());
        at = onward.get(item).and_then(|(_, next)| *next);
    }
    Chain::Longest(chain)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| (*id).to_string()).collect()
    }

    #[test]
    fn of_two_chains_of_one_length_the_one_whose_ids_come_first_is_given() {
        let needs = |pairs: &[(&str, &str)]| -> (Needs, BTreeSet<String>) {
            let mut needs = Needs::new();
            let mut items = BTreeSet::new();
            for (item, needed) in pairs {
                needs
                    .entry((*item).to_string())
                    .or_default()
                    .insert((*needed).to_string());
                items.insert((*item).to_string());
                items.insert((*needed).to_string());
            }
            (needs, items)
        };
        let chain = |pairs: &[(&str, &str)]| {
            let (needs, items) = needs(pairs);
            chain_of(&needs, &items)
        };
        // Two chains of three from one first item: they differ in the second, and `b` comes before `c`.
        assert_eq!(
            chain(&[("b", "a"), ("z", "b"), ("c", "a"), ("d", "c")]),
            Chain::Longest(ids(&["a", "b", "z"]))
        );
        // Two chains of two with different first items.
        assert_eq!(
            chain(&[("x", "m"), ("y", "k")]),
            Chain::Longest(ids(&["k", "y"]))
        );
        // Two chains of three that end in one item: they differ in the first.
        assert_eq!(
            chain(&[("end", "p"), ("end", "q"), ("p", "s"), ("q", "r")]),
            Chain::Longest(ids(&["r", "q", "end"]))
        );
        // The longer wins whatever its ids.
        assert_eq!(
            chain(&[("b", "a"), ("y", "z"), ("x", "y")]),
            Chain::Longest(ids(&["z", "y", "x"]))
        );
        // A circle, said from its least id, with an item outside it that needs one of its items.
        assert_eq!(
            chain(&[("n", "m"), ("m", "k"), ("k", "n"), ("a", "k")]),
            Chain::Circle(ids(&["k", "n", "m"]))
        );
        let (none, items) = needs(&[]);
        assert_eq!(chain_of(&none, &items), Chain::NoNeed);
        // A long chain is read item by item, with no call inside a call.
        let long: Vec<String> = (0..20_000).map(|n| format!("step:{n:05}")).collect();
        let pairs: Vec<(&str, &str)> = long
            .windows(2)
            .map(|w| (w[1].as_str(), w[0].as_str()))
            .collect();
        assert_eq!(chain(&pairs), Chain::Longest(long.clone()));
    }

    #[test]
    fn the_order_of_needs_places_each_item_after_what_it_needs_and_the_least_id_first() {
        // Where each item's links run, handed in whole: the ends outside the set too, and one that ends at itself.
        let mut links = vec![
            ("cap:written", "cap:opens"),
            ("cap:read", "cap:written"),
            ("req:kept", "cap:opens"),
            ("req:kept", "cap:elsewhere"),
            ("cap:opens", "cap:opens"),
        ];
        let order = |links: &[(&str, &str)], list: &[&str]| {
            let items: BTreeSet<String> = ids(list).into_iter().collect();
            let ends = |item: &String| -> BTreeSet<String> {
                let out = links.iter().filter(|(from, _)| from == item);
                out.map(|(_, to)| (*to).to_string()).collect()
            };
            order_of_needs(&items, items.iter().map(|i| (i.clone(), ends(i))).collect())
        };
        let four = ["cap:read", "cap:written", "cap:opens", "req:kept"];
        // The one that opens first, then the least id among the two that are free, and the one it frees before the
        // requirement, by id.
        assert_eq!(
            order(&links, &four),
            NeedsOrder {
                order: ids(&["cap:opens", "cap:written", "cap:read", "req:kept"]),
                circle: vec![],
            }
        );
        // A need counts only when both its ends are handed in.
        assert_eq!(
            order(&links, &["cap:read", "cap:written"]).order,
            ids(&["cap:written", "cap:read"])
        );
        assert_eq!(
            order(&links, &["req:kept", "cap:written"]).order,
            ids(&["cap:written", "req:kept"])
        );
        // No need among them: by id. None is no order.
        assert_eq!(
            order(&links, &["req:held", "cap:b", "no:such", "cap:a"]).order,
            ids(&["cap:a", "cap:b", "no:such", "req:held"])
        );
        assert_eq!(order(&links, &[]), NeedsOrder::default());
        // A circle among three, an item that waits on it, and two the needs still order: the free ones first, the rest
        // by id, and the circle said from its least id.
        links.extend([("cap:opens", "cap:read"), ("cap:b", "cap:a")]);
        let all = [&four[..], &["cap:a", "cap:b"]].concat();
        assert_eq!(
            order(&links, &all),
            NeedsOrder {
                order: ids(&[
                    "cap:a",
                    "cap:b",
                    "cap:opens",
                    "cap:read",
                    "cap:written",
                    "req:kept"
                ]),
                circle: ids(&["cap:opens", "cap:read", "cap:written"]),
            }
        );
    }

    /// A need of an item outside the set, a need that ends outside it, and one that ends where it begins count for
    /// nothing.
    #[test]
    fn needs_that_leave_the_set_are_passed_over() {
        let items: BTreeSet<String> = ids(&["a", "b", "c"]).into_iter().collect();
        let depends_on: BTreeMap<String, BTreeSet<String>> = [
            ("a", vec!["b", "elsewhere"]),
            ("b", vec!["b"]),
            ("elsewhere", vec!["c"]),
        ]
        .into_iter()
        .map(|(item, ends)| (item.to_string(), ids(&ends).into_iter().collect()))
        .collect();
        let found = order_of_needs(&items, depends_on);
        assert_eq!(found.order, ["b", "a", "c"]);
        assert!(found.circle.is_empty());
    }
}
