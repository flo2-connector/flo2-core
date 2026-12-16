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
//! Moved forward by being kept or dropped: kept when no entry of a commit's list makes or deletes a record of a
//! member type or a link of a coupling type, dropped otherwise, and built again on the next ask (section 3).

use std::collections::BTreeMap;
use std::sync::Arc;

use graph::{Change, ChangeList, GraphError, Reader, View};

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
    /// Whether a commit's list may have changed the network: an entry that makes or deletes a record of a member
    /// type, or a link of a coupling type. A record or link whose properties changed does not change it.
    pub(crate) fn touched_by(&self, list: &ChangeList) -> bool {
        list.entries.iter().any(|entry| match entry {
            Change::RecordCreated { record_type, .. }
            | Change::RecordDeleted { record_type, .. } => self.member_types.contains(record_type),
            Change::LinkCreated { link_type, .. } | Change::LinkDeleted { link_type, .. } => {
                self.coupling_types.contains(link_type)
            }
            Change::RecordChanged { .. } | Change::LinkChanged { .. } => false,
        })
    }

    fn is_review_record(&self, id: &str) -> bool {
        !self.review_prefix.is_empty() && id.starts_with(&self.review_prefix)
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
    /// here and kept (`Views::network`); a caller that needs a network of another definition builds it here on its
    /// ask and keeps it no longer than its ask (`checks`' network of a design's parts, build 5 step 7). Any reader
    /// serves: a view, a batch, or a stand-in in a test.
    pub fn build(view: &dyn Reader, def: &NetworkDefinition) -> Result<Network, GraphError> {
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
        for link_type in &def.coupling_types {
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
        for each in &mut neighbours {
            each.sort_unstable();
            each.dedup();
        }
        Ok(Network {
            ids,
            types,
            neighbours,
        })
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
    pub fn network(&self, view: &View) -> Result<Arc<Network>, ViewsError> {
        self.state(view)
            .network(view, &self.definitions.network, &self.builds)
    }
}
