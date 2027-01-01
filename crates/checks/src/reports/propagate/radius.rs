//! What a walk answers, in reflow2 0.105.0's fields (`crates/reflow2-core/src/propagate.rs`, `BlastRadius`,
//! `BlastRadiusSummary` and the rows they hold). What the change does to the lines of reasoning is one value here, whose
//! parts are fields of the reply, each left out when there is nothing in it.

use std::collections::BTreeMap;

use serde::Serialize;

use super::direction::ImpactDirection;
use super::redo::RedoList;
use crate::reports::reasoning::OfAChange;

/// One link a change crossed to reach a record, and how.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hop {
    /// The link's type.
    pub edge_type: String,
    /// Which way the change travelled across it.
    pub direction: ImpactDirection,
    /// The link's `from` end, as stored (not the way it was walked).
    pub from_id: String,
    /// The link's `to` end, as stored.
    pub to_id: String,
    /// Whether it is a risk link.
    pub is_risk: bool,
}

/// A record the change reaches, and why.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ImpactedNode {
    pub node_id: String,
    pub node_type: String,
    /// Links from the nearest seed (1 is direct).
    pub distance: usize,
    /// How the last link of its shortest path carried the change.
    pub direction: ImpactDirection,
    /// The links from a seed to it: the explanation.
    pub via: Vec<Hop>,
    /// Whether any link on `via` is a risk link.
    pub crosses_risk_edge: bool,
    /// Whether the path passed through a published interface.
    pub crosses_published_boundary: bool,
    /// Its centrality in the design network (normalized 0 to 1), from `views`; 0 when it is not in the network.
    pub centrality: f64,
    /// The other design it belongs to, when it is not this design's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<String>,
}

/// Another design the change goes on into, named from this design's own pins.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Continuation {
    /// That design's id.
    pub design: String,
    /// Its name, as the pin gives it.
    pub name: String,
    /// The pin that names it.
    pub dependency: String,
    /// `uses` or `part_of`, from the pin.
    pub relation: String,
    /// `across` (into a peer this design uses) or `down` (into a part).
    pub direction: &'static str,
    /// The ids to walk from there; empty when this design holds nothing of it to start from, which `why` says.
    pub seeds: Vec<String>,
    /// Why the change goes on there.
    pub why: String,
}

/// How a change from another design enters this one, read from this design's pin of it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Arrival {
    pub dependency: String,
    pub name: String,
    pub relation: String,
    /// `across` (from a peer this design uses) or `up` (from one of its parts).
    pub direction: &'static str,
    pub seeds: Vec<String>,
    pub why: String,
}

/// What a change reaches, whole: every row with its links.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BlastRadius {
    /// The seeds, as given.
    pub seeds: Vec<String>,
    /// Seeds no record has.
    pub unknown_seeds: Vec<String>,
    /// Seeds no link a change crosses joins to another record: what a change to them affects is not known. It is not in the
    /// report as it is written out: who answers with it says so in words.
    #[serde(skip)]
    pub unlinked_seeds: Vec<String>,
    /// The records reached, nearest first.
    pub impacted: Vec<ImpactedNode>,
    /// The depth the walk was held to.
    pub max_depth: usize,
    /// How many records sit one link past the depth: a lower bound of what lies beyond, never a total.
    pub truncated_beyond_depth: usize,
    /// The published interfaces the walk passed through, sorted.
    pub boundary_crossings: Vec<String>,
    /// The design the walk ran in.
    pub design: String,
    /// Every interface the walk stood on or reached, published or not, seeds included, sorted.
    pub interfaces_reached: Vec<String>,
    /// The other designs to go on into.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub continue_in: Vec<Continuation>,
    /// What the change does to the lines of reasoning, a field for each part there is any of.
    #[serde(flatten)]
    pub reasoning: OfAChange,
    /// What the change asks to be re-run, re-decided, rebuilt and redrawn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redo_list: Option<RedoList>,
}

/// How many records sit `distance` links out.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DistanceBand {
    pub distance: usize,
    pub count: usize,
}

/// A record one link from a seed, with that link.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RingNode {
    pub node_id: String,
    pub node_type: String,
    pub direction: ImpactDirection,
    pub edge_type: String,
    pub is_risk: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<String>,
}

/// A record reached across a risk link, wherever it sits.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RiskCrossing {
    pub node_id: String,
    pub node_type: String,
    pub distance: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<String>,
}

/// What a change reaches, as a session reads it first: counts by distance, the records one link out, and every risk
/// crossing. Every record is counted; only the links that reached each are left to the whole form.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Summary {
    pub seeds: Vec<String>,
    pub unknown_seeds: Vec<String>,
    pub total_impacted: usize,
    pub counts_by_distance: Vec<DistanceBand>,
    pub direct_ring: Vec<RingNode>,
    pub risk_crossings: Vec<RiskCrossing>,
    pub boundary_crossings: Vec<String>,
    pub max_depth: usize,
    pub truncated_beyond_depth: usize,
    pub design: String,
    pub interfaces_reached: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub continue_in: Vec<Continuation>,
    #[serde(flatten)]
    pub reasoning: OfAChange,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redo_list: Option<RedoList>,
}

impl BlastRadius {
    /// The summary (reflow2's `summarize`).
    pub fn summarize(&self) -> Summary {
        let mut bands: BTreeMap<usize, usize> = BTreeMap::new();
        for n in &self.impacted {
            *bands.entry(n.distance).or_insert(0) += 1;
        }
        let direct_ring = self
            .impacted
            .iter()
            .filter(|n| n.distance == 1)
            .filter_map(|n| {
                let hop = n.via.last()?;
                Some(RingNode {
                    node_id: n.node_id.clone(),
                    node_type: n.node_type.clone(),
                    direction: n.direction,
                    edge_type: hop.edge_type.clone(),
                    is_risk: hop.is_risk,
                    design: n.design.clone(),
                })
            })
            .collect();
        let risk_crossings = self
            .impacted
            .iter()
            .filter(|n| n.crosses_risk_edge)
            .map(|n| RiskCrossing {
                node_id: n.node_id.clone(),
                node_type: n.node_type.clone(),
                distance: n.distance,
                design: n.design.clone(),
            })
            .collect();
        Summary {
            seeds: self.seeds.clone(),
            unknown_seeds: self.unknown_seeds.clone(),
            total_impacted: self.impacted.len(),
            counts_by_distance: bands
                .into_iter()
                .map(|(distance, count)| DistanceBand { distance, count })
                .collect(),
            direct_ring,
            risk_crossings,
            boundary_crossings: self.boundary_crossings.clone(),
            max_depth: self.max_depth,
            truncated_beyond_depth: self.truncated_beyond_depth,
            design: self.design.clone(),
            interfaces_reached: self.interfaces_reached.clone(),
            continue_in: self.continue_in.clone(),
            reasoning: self.reasoning.clone(),
            redo_list: self.redo_list.clone(),
        }
    }
}
