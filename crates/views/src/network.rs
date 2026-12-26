//! The design network (detailed design 4, `network.rs`; choice V3): the records and links that count for the
//! design's structure, records in sorted id order, links undirected. The centrality measure is worked out over it,
//! and the checks that need it (islands, single points of failure, communities) read it.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/structure.rs` (`build_network_of`, `is_review_record`): a
//! record is a member when its type is one the definition names and its id does not carry the review records'
//! prefix; a link counts when its type couples records and both its ends are members. And from
//! `graphalg/graph.rs` (`GraphBuilder::build`, undirected): a link and its reverse are one link, two links between
//! the same records are one, and a link from a record to itself is dropped. The records are in sorted id order,
//! which is reflow2's order too, because the finding of communities breaks ties by it (section 7). Which types
//! those are is handed in by `kinds` as data (choice V1).
//!
//! Moved forward by being kept or dropped (section 3). It is kept when a commit's list leaves the network as it
//! was: no record of the network is made or deleted, and no two records become neighbours or stop being
//! neighbours. It is dropped otherwise, and built again on the next ask. A link of a coupling type that is made or
//! deleted leaves the network as it was when one of its ends is no record of the network, when it joins a record to
//! itself, or when another link of a coupling type joins the same two records before and after. To tell the last,
//! the kept network is held beside a count: how many links join each pair of neighbours that more than one joins
//! ([`KeptNetwork`]). The answer is worked out from the list and what is kept, and nothing is read for it.

use std::collections::BTreeMap;
use std::sync::Arc;

use graph::{Change, ChangeList, CommitView, GraphError, Reader};

use crate::{Views, ViewsError};

/// Which records and links make up the design network, as `kinds`' unit "typed links and their review" defines it
/// (detailed design 4, section 3; choice V1).
// The definition names the member types (detailed design 4, sections 3 and 7, as the owner settled it on
// 2026-12-07): `views` may use only `graph`, and `graph` lists no record types, so from a list of the types left out
// `views` could not find the rest. `kinds` works them out from the schema's types less reflow2's list of the ones
// left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkDefinition {
    /// The record types whose records are members: every type but reflow2's list of the ones left out
    /// (`NON_DESIGN_TYPES`). Named in full because `views` may use only `graph`, which lists no types.
    pub member_types: Vec<String>,
    /// The link types that couple two members: reflow2's fixed list of the links a change's spread walks
    /// (`is_traceability_edge`). CONTAINS is not one.
    pub coupling_types: Vec<String>,
    /// The id prefix of a review record, left out whatever its type (reflow2: `decision:ack:`). Empty leaves none
    /// out.
    pub review_prefix: String,
}

impl NetworkDefinition {
    fn is_review_record(&self, id: &str) -> bool {
        !self.review_prefix.is_empty() && id.starts_with(&self.review_prefix)
    }

    /// The coupling types, each once, in the order they are named.
    fn coupling_types_once(&self) -> Vec<&str> {
        let mut once: Vec<&str> = Vec::with_capacity(self.coupling_types.len());
        for link_type in &self.coupling_types {
            if !once.contains(&link_type.as_str()) {
                once.push(link_type);
            }
        }
        once
    }
}

/// By two records' places in a network, the lower first: how many links of a coupling type join them, in either
/// direction, for each pair that more than one joins. Two neighbours not named here are joined by one.
type JoinedMoreThanOnce = BTreeMap<(usize, usize), u32>;

/// The design network as `views` keeps it from one commit to the next: the network, and how many links join each
/// pair of its records that more than one joins. The count is what tells a link deleted that leaves two records
/// neighbours from one that does not; no answer of `views` holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeptNetwork {
    pub(crate) network: Arc<Network>,
    joined_more_than_once: Arc<JoinedMoreThanOnce>,
}

impl KeptNetwork {
    /// The whole network and its counts, from `view`: [`Network::build`], with the links counted as they are
    /// read.
    pub(crate) fn build(view: &dyn Reader, def: &NetworkDefinition) -> Result<Self, GraphError> {
        let (network, joined_more_than_once) = Network::build_counted(view, def)?;
        Ok(KeptNetwork {
            network: Arc::new(network),
            joined_more_than_once: Arc::new(joined_more_than_once),
        })
    }

    /// How many links of a coupling type join the records at `pair`, the lower place first.
    pub(crate) fn joined(&self, pair: (usize, usize)) -> u32 {
        if self
            .network
            .neighbours(pair.0)
            .binary_search(&pair.1)
            .is_err()
        {
            return 0;
        }
        self.joined_more_than_once.get(&pair).copied().unwrap_or(1)
    }

    /// This network as of the commit `list` made, when the list leaves it as it was: the same network, nothing of
    /// it copied, and the counts as the list leaves them. `None` when the list changes the network or may have:
    /// it is then dropped, and built again on its next ask. Nothing is read.
    ///
    /// A record made or deleted of a member type, unless its id is a review record's, drops it: either the
    /// network gains or loses a record, or the id is held by records of two member types and which of them the
    /// network names cannot be told from the list. A link of a coupling type made or deleted is counted when
    /// both its ends are records of the network and are two records. The records of the network are the same
    /// before and after a list that passes the first test, so the kept network answers which ids are. The
    /// network is dropped when a pair's count comes from nothing to something or from something to nothing, and
    /// when a count would fall below nothing, which a commit's list cannot do to a count that is right.
    pub(crate) fn forward(
        &self,
        def: &NetworkDefinition,
        list: &ChangeList,
    ) -> Option<KeptNetwork> {
        let mut changed: BTreeMap<(usize, usize), i64> = BTreeMap::new();
        for entry in &list.entries {
            match entry {
                Change::RecordCreated { record_type, id }
                | Change::RecordDeleted { record_type, id } => {
                    if def.member_types.contains(record_type) && !def.is_review_record(id) {
                        return None;
                    }
                }
                Change::LinkCreated {
                    link_type,
                    from,
                    to,
                }
                | Change::LinkDeleted {
                    link_type,
                    from,
                    to,
                } => {
                    if from == to || !def.coupling_types.contains(link_type) {
                        continue;
                    }
                    let (Some(from), Some(to)) =
                        (self.network.index_of(from), self.network.index_of(to))
                    else {
                        continue;
                    };
                    let by = if matches!(entry, Change::LinkCreated { .. }) {
                        1
                    } else {
                        -1
                    };
                    *changed.entry((from.min(to), from.max(to))).or_default() += by;
                }
                Change::RecordChanged { .. } | Change::LinkChanged { .. } => {}
            }
        }
        // The counts are copied only when one changes.
        let mut counts: Option<JoinedMoreThanOnce> = None;
        for (pair, by) in changed {
            if by == 0 {
                continue;
            }
            let was = i64::from(self.joined(pair));
            let now = u32::try_from(was + by).ok()?;
            if (was == 0) != (now == 0) {
                return None;
            }
            let counts = counts.get_or_insert_with(|| (*self.joined_more_than_once).clone());
            if now > 1 {
                counts.insert(pair, now);
            } else {
                counts.remove(&pair);
            }
        }
        Some(KeptNetwork {
            network: Arc::clone(&self.network),
            joined_more_than_once: match counts {
                Some(counts) => Arc::new(counts),
                None => Arc::clone(&self.joined_more_than_once),
            },
        })
    }
}

/// The design network as of one commit: its records in sorted id order, each with its type, and its links,
/// undirected, as each record's neighbours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Network {
    ids: Vec<String>,
    types: Vec<String>,
    /// Each record's neighbours by their place in `ids`, sorted, each once, never the record itself.
    neighbours: Vec<Vec<usize>>,
}

impl Network {
    /// The whole network, from `view`: the records of each member type, then the links of each coupling type.
    /// One stream per type named, so the reads do not grow with the number of records. The design network is built
    /// here and kept (`Views::network`); a caller that needs a network of another definition has it built here, on its
    /// ask and kept no longer than its ask (`Kept::network_by`: `checks`' network of a design's parts). Any reader
    /// serves: a view, a batch, or a stand-in in a test.
    pub fn build(view: &dyn Reader, def: &NetworkDefinition) -> Result<Network, GraphError> {
        Ok(Network::build_counted(view, def)?.0)
    }

    /// [`Network::build`], and beside the network how many links join each pair of its records that more than
    /// one joins, by the two records' places, the lower first. A coupling type the definition names twice is read
    /// once, so a link is counted once.
    fn build_counted(
        view: &dyn Reader,
        def: &NetworkDefinition,
    ) -> Result<(Network, JoinedMoreThanOnce), GraphError> {
        // An id held by records of two member types is one record of the network, of the type named first.
        let mut members: BTreeMap<String, String> = BTreeMap::new();
        for record_type in &def.member_types {
            for record in view.records_of_type(record_type)? {
                let record = record?;
                if !def.is_review_record(&record.id) {
                    members
                        .entry(record.id)
                        .or_insert_with(|| record_type.clone());
                }
            }
        }
        let (ids, types): (Vec<String>, Vec<String>) = members.into_iter().unzip();
        let mut neighbours = vec![Vec::new(); ids.len()];
        for link_type in def.coupling_types_once() {
            for link in view.links_of_type(link_type)? {
                let link = link?;
                if let (Ok(from), Ok(to)) =
                    (ids.binary_search(&link.from), ids.binary_search(&link.to))
                    && from != to
                {
                    neighbours[from].push(to);
                    neighbours[to].push(from);
                }
            }
        }
        // A record's place is among another's neighbours once for each link that joins the two.
        let mut joined_more_than_once = BTreeMap::new();
        for (at, each) in neighbours.iter_mut().enumerate() {
            each.sort_unstable();
            for run in each.chunk_by(|a, b| a == b) {
                if run.len() > 1 && at < run[0] {
                    let links = u32::try_from(run.len()).unwrap_or(u32::MAX);
                    joined_more_than_once.insert((at, run[0]), links);
                }
            }
            each.dedup();
        }
        Ok((
            Network {
                ids,
                types,
                neighbours,
            },
            joined_more_than_once,
        ))
    }

    /// How many records the network holds.
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// Whether the network holds no record.
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// The records' ids, sorted. A record's place here is its index in every other answer.
    pub fn ids(&self) -> &[String] {
        &self.ids
    }

    /// The id of the record at `index`.
    pub fn id(&self, index: usize) -> &str {
        &self.ids[index]
    }

    /// The type of the record at `index`.
    pub fn record_type(&self, index: usize) -> &str {
        &self.types[index]
    }

    /// The index of the record `id`, or `None` when it is not a record of the network.
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.ids
            .binary_search_by(|probe| probe.as_str().cmp(id))
            .ok()
    }

    /// The records linked to the record at `index`, by index, sorted.
    pub fn neighbours(&self, index: usize) -> &[usize] {
        &self.neighbours[index]
    }

    /// Each link once, as the indexes of its two records, the lower first, in index order.
    pub fn links(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.neighbours.iter().enumerate().flat_map(|(i, each)| {
            each.iter()
                .copied()
                .filter(move |&j| i < j)
                .map(move |j| (i, j))
        })
    }

    /// How many links the network holds.
    pub fn link_count(&self) -> usize {
        self.neighbours.iter().map(Vec::len).sum::<usize>() / 2
    }

    /// Each record's neighbours, by index: what the centrality is worked out over.
    pub(crate) fn adjacency(&self) -> &[Vec<usize>] {
        &self.neighbours
    }

    /// A network of the ids `links` names, each of the type "test", for the tests of the measure.
    #[cfg(test)]
    pub(crate) fn from_links(links: &[(&str, &str)]) -> Network {
        let mut ids: Vec<String> = links
            .iter()
            .flat_map(|(a, b)| [a.to_string(), b.to_string()])
            .collect();
        ids.sort_unstable();
        ids.dedup();
        let mut neighbours = vec![Vec::new(); ids.len()];
        for (a, b) in links {
            let (from, to) = (
                ids.binary_search(&a.to_string()).unwrap(),
                ids.binary_search(&b.to_string()).unwrap(),
            );
            if from != to {
                neighbours[from].push(to);
                neighbours[to].push(from);
            }
        }
        for each in &mut neighbours {
            each.sort_unstable();
            each.dedup();
        }
        Network {
            types: vec!["test".to_string(); ids.len()],
            ids,
            neighbours,
        }
    }
}

impl Views {
    /// The design network as of `view`'s commit (interface 14, section 2): built on the first ask on a view, read on
    /// every later one, and kept across a commit that leaves it as it was. Another caller asking at the same time
    /// waits for the one build (choice V4); a build that is stopped or fails fills nothing, and fails the ask by
    /// name.
    pub fn network(&self, view: &dyn CommitView) -> Result<Arc<Network>, ViewsError> {
        self.state(view)
            .network(view, &self.definitions.network, &self.builds)
    }
}

#[cfg(test)]
mod tests {
    use graph::stand_in::StandInReader;
    use graph::{CommitNumber, Properties};

    use super::*;

    // The names of a made-up design: no schema is read here, and the definition is the only place a type is named.
    const PART: &str = "Part";
    const PIECE: &str = "Piece";
    const NOTE: &str = "Note";
    const JOINS: &str = "JOINS";
    const HOLDS: &str = "HOLDS";
    const CITES: &str = "CITES";

    fn definition() -> NetworkDefinition {
        NetworkDefinition {
            member_types: vec![PART.into(), PIECE.into()],
            coupling_types: vec![JOINS.into(), HOLDS.into()],
            review_prefix: "review:".into(),
        }
    }

    /// Four parts in a row, a joined to b by one link, b to c by two of two types, c to d by one each way; a
    /// review record and a note, each joined to a part, which the network leaves out.
    fn design() -> StandInReader {
        let mut design = StandInReader::new();
        for id in ["part:a", "part:b", "part:c", "part:d", "review:one"] {
            design = design.with_record(PART, id, Properties::new());
        }
        design = design.with_record(NOTE, "note:one", Properties::new());
        for (link_type, from, to) in [
            (JOINS, "part:a", "part:b"),
            (JOINS, "part:b", "part:c"),
            (HOLDS, "part:b", "part:c"),
            (JOINS, "part:c", "part:d"),
            (JOINS, "part:d", "part:c"),
            (JOINS, "review:one", "part:a"),
            (HOLDS, "part:a", "note:one"),
            (CITES, "part:a", "part:d"),
        ] {
            design = design.with_link(link_type, from, to, Properties::new());
        }
        design
    }

    fn made(link_type: &str, from: &str, to: &str) -> Change {
        Change::LinkCreated {
            link_type: link_type.into(),
            from: from.into(),
            to: to.into(),
        }
    }

    fn deleted(link_type: &str, from: &str, to: &str) -> Change {
        Change::LinkDeleted {
            link_type: link_type.into(),
            from: from.into(),
            to: to.into(),
        }
    }

    fn list(entries: Vec<Change>) -> ChangeList {
        ChangeList {
            before: CommitNumber::new(1),
            after: CommitNumber::new(2),
            entries,
        }
    }

    /// How many links join the two records, as the kept network holds it.
    fn joined(kept: &KeptNetwork, a: &str, b: &str) -> u32 {
        let (a, b) = (
            kept.network.index_of(a).expect("a record of the network"),
            kept.network.index_of(b).expect("a record of the network"),
        );
        kept.joined((a.min(b), a.max(b)))
    }

    #[test]
    fn the_links_that_join_two_records_are_counted_as_the_network_is_built() {
        let def = definition();
        let kept = KeptNetwork::build(&design(), &def).unwrap();
        assert_eq!(*kept.network, Network::build(&design(), &def).unwrap());
        assert_eq!(kept.network.ids(), ["part:a", "part:b", "part:c", "part:d"]);
        assert_eq!(kept.network.link_count(), 3);
        // One link, two of two types, one each way; and no link of a coupling type between a and d.
        assert_eq!(joined(&kept, "part:a", "part:b"), 1);
        assert_eq!(joined(&kept, "part:b", "part:c"), 2);
        assert_eq!(joined(&kept, "part:c", "part:d"), 2);
        assert_eq!(joined(&kept, "part:d", "part:c"), 2);
        assert_eq!(joined(&kept, "part:a", "part:d"), 0);
        assert_eq!(kept.joined_more_than_once.len(), 2);

        // A coupling type the definition names twice is read once: each link is counted once, and the network is
        // the same.
        let twice = NetworkDefinition {
            coupling_types: vec![JOINS.into(), HOLDS.into(), JOINS.into()],
            ..definition()
        };
        assert_eq!(KeptNetwork::build(&design(), &twice).unwrap(), kept);
    }

    #[test]
    fn a_list_that_leaves_the_network_as_it_was_keeps_it_with_nothing_copied() {
        let def = definition();
        let reader = design();
        let kept = KeptNetwork::build(&reader, &def).unwrap();
        let reads = reader.counter().total();
        let record = |record_type: &str, id: &str| Change::RecordCreated {
            record_type: record_type.into(),
            id: id.into(),
        };
        // Each of these leaves every record of the network and every pair of neighbours as it was, and changes no
        // count: the kept network is the same one, and so are its counts.
        for (why, entries) in [
            ("nothing", vec![]),
            (
                "a link of a type that does not couple",
                vec![
                    made(CITES, "part:a", "part:c"),
                    deleted(CITES, "part:a", "part:d"),
                ],
            ),
            (
                "a coupling link to a record of a type left out",
                vec![
                    made(JOINS, "part:b", "note:one"),
                    deleted(HOLDS, "part:a", "note:one"),
                ],
            ),
            (
                "a coupling link to and from a review record",
                vec![
                    made(HOLDS, "part:b", "review:one"),
                    deleted(JOINS, "review:one", "part:a"),
                ],
            ),
            (
                "a coupling link to an id no record holds",
                vec![
                    made(JOINS, "part:a", "nobody:one"),
                    made(JOINS, "nobody:two", "part:a"),
                ],
            ),
            (
                "a coupling link from a record to itself",
                vec![
                    made(JOINS, "part:a", "part:a"),
                    deleted(HOLDS, "part:b", "part:b"),
                ],
            ),
            (
                "a record of a type left out, and a review record, made and deleted",
                vec![
                    record(NOTE, "note:two"),
                    record(PART, "review:two"),
                    Change::RecordDeleted {
                        record_type: PIECE.into(),
                        id: "review:one".into(),
                    },
                    Change::RecordDeleted {
                        record_type: NOTE.into(),
                        id: "part:a".into(),
                    },
                ],
            ),
            (
                "a record and a link whose properties changed",
                vec![
                    Change::RecordChanged {
                        record_type: PART.into(),
                        id: "part:a".into(),
                        properties: vec!["name".into()],
                    },
                    Change::LinkChanged {
                        link_type: JOINS.into(),
                        from: "part:a".into(),
                        to: "part:b".into(),
                    },
                ],
            ),
            (
                "the one link that joins two records deleted, and another made between them, in one list",
                vec![
                    deleted(JOINS, "part:a", "part:b"),
                    made(HOLDS, "part:b", "part:a"),
                ],
            ),
        ] {
            let moved = kept
                .forward(&def, &list(entries))
                .unwrap_or_else(|| panic!("{why}: dropped"));
            assert!(Arc::ptr_eq(&moved.network, &kept.network), "{why}");
            assert!(
                Arc::ptr_eq(&moved.joined_more_than_once, &kept.joined_more_than_once),
                "{why}"
            );
        }
        assert_eq!(reader.counter().total(), reads, "nothing is read");
    }

    #[test]
    fn a_link_made_or_deleted_between_two_neighbours_changes_their_count_and_keeps_the_network() {
        let def = definition();
        let kept = KeptNetwork::build(&design(), &def).unwrap();

        // A second link between a and b, the other way and of the other type: still neighbours, joined by two.
        let two = kept
            .forward(&def, &list(vec![made(HOLDS, "part:b", "part:a")]))
            .expect("kept");
        assert!(Arc::ptr_eq(&two.network, &kept.network));
        assert_eq!(joined(&two, "part:a", "part:b"), 2);
        assert_eq!(
            joined(&kept, "part:a", "part:b"),
            1,
            "the one before is as it was"
        );
        // A third, and then each deleted: the network stands until the last goes.
        let three = two
            .forward(&def, &list(vec![made(HOLDS, "part:a", "part:b")]))
            .expect("kept");
        assert_eq!(joined(&three, "part:a", "part:b"), 3);
        let two = three
            .forward(&def, &list(vec![deleted(JOINS, "part:a", "part:b")]))
            .expect("kept");
        assert_eq!(joined(&two, "part:a", "part:b"), 2);
        let one = two
            .forward(&def, &list(vec![deleted(HOLDS, "part:b", "part:a")]))
            .expect("kept");
        assert_eq!(joined(&one, "part:a", "part:b"), 1);
        assert!(Arc::ptr_eq(&one.network, &kept.network));
        assert_eq!(one.joined_more_than_once, kept.joined_more_than_once);
        assert_eq!(
            one.forward(&def, &list(vec![deleted(HOLDS, "part:a", "part:b")])),
            None,
            "the last link between them deleted: they are neighbours no longer"
        );

        // One of the two links between b and c deleted, and one of the two between c and d: each pair is joined by
        // one, and no pair is named as joined by more.
        let fewer = kept
            .forward(
                &def,
                &list(vec![
                    deleted(HOLDS, "part:b", "part:c"),
                    deleted(JOINS, "part:d", "part:c"),
                ]),
            )
            .expect("kept");
        assert_eq!(joined(&fewer, "part:b", "part:c"), 1);
        assert_eq!(joined(&fewer, "part:c", "part:d"), 1);
        assert!(fewer.joined_more_than_once.is_empty());
    }

    #[test]
    fn a_list_that_changes_the_network_or_may_have_drops_it() {
        let def = definition();
        let kept = KeptNetwork::build(&design(), &def).unwrap();
        let record = |made: bool, record_type: &str, id: &str| {
            let (record_type, id) = (record_type.to_string(), id.to_string());
            if made {
                Change::RecordCreated { record_type, id }
            } else {
                Change::RecordDeleted { record_type, id }
            }
        };
        for (why, entries) in [
            (
                "two records that were not neighbours joined",
                vec![made(JOINS, "part:a", "part:d")],
            ),
            (
                "the one link between two neighbours deleted",
                vec![deleted(JOINS, "part:a", "part:b")],
            ),
            (
                "both links between two neighbours deleted in one list",
                vec![
                    deleted(JOINS, "part:b", "part:c"),
                    deleted(HOLDS, "part:b", "part:c"),
                ],
            ),
            (
                "a record of a member type made",
                vec![record(true, PIECE, "piece:new")],
            ),
            (
                "a record of the network deleted, its link first",
                vec![
                    deleted(JOINS, "part:a", "part:b"),
                    record(false, PART, "part:a"),
                ],
            ),
            // The network names one record for the id, of the type the definition names first; whether that
            // changes cannot be told from the list, so the network is dropped.
            (
                "a record of a second member type made under an id the network holds",
                vec![record(true, PIECE, "part:a")],
            ),
            (
                "a record of a member type deleted under an id the network holds",
                vec![record(false, PIECE, "part:b")],
            ),
            // No commit's list does this to a count that is right: the network is dropped and not trusted.
            (
                "more links deleted between two neighbours than join them",
                vec![
                    deleted(JOINS, "part:a", "part:b"),
                    deleted(HOLDS, "part:a", "part:b"),
                ],
            ),
            (
                "a link deleted between two records that are not neighbours",
                vec![deleted(JOINS, "part:a", "part:d")],
            ),
        ] {
            assert_eq!(kept.forward(&def, &list(entries)), None, "{why}");
        }
    }
}
