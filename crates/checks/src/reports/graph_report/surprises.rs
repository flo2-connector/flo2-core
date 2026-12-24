//! The links that join otherwise distant parts: a coupling between two communities of three records or more, most
//! surprising first.
//!
//! Drawn from reflow2 0.105.0's `surprises.rs` (`surprising_connections`, `LATERAL_COUPLING`, `RESOLUTION`,
//! `MIN_COMMUNITY`, `ASYMMETRY_REASON`), with its words, and `structure.rs` (`communities`, `degree_of`), over the
//! design network: a record's degree is how many records it is linked to, and its community is found with each pair
//! weighted by how many links join it (`crate::communities`).

use schema::names;
use std::collections::{BTreeMap, HashMap, HashSet};

use graph::Reader;
use serde::Serialize;
use views::{Kept, Network};

use crate::ChecksError;
use crate::communities::{leiden, weighted_links};
use crate::gaps::common::into;
use crate::gaps::stands::Stands;
use crate::shared::live_records;

/// The link types that couple two parts sideways.
const LATERAL_COUPLING: [&str; 2] = [names::link::DEPENDS_ON, names::link::PART_OF_FLOW];

/// The resolution the communities are found at.
const RESOLUTION: f64 = 1.0;

/// The fewest records a community must hold for a link into it to count.
const MIN_COMMUNITY: usize = 3;

/// The asymmetry of degree from which a peripheral record reaching a hub is named.
const ASYMMETRY_REASON: f64 = 0.4;

/// One surprising coupling (reflow2's `SurprisingConnection`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SurprisingConnection {
    /// Where it starts.
    pub from_id: String,
    /// Where it ends.
    pub to_id: String,
    /// Its link type, or `CONSUMES/PROVIDES` for a shared contract.
    pub edge_type: String,
    /// The community it starts in.
    pub from_community: usize,
    /// The community it ends in.
    pub to_community: usize,
    /// How surprising it is.
    pub surprise: f64,
    /// Why.
    pub reasons: Vec<&'static str>,
    /// The contract it runs through, for a shared contract.
    pub via: Option<String>,
}

/// A coupling found, before it is scored.
struct Candidate {
    from_id: String,
    to_id: String,
    edge_type: String,
    from_c: usize,
    to_c: usize,
    lo_deg: usize,
    hi_deg: usize,
    via: Option<String>,
}

/// The two in order.
fn ordered<T: Ord + Clone>(a: &T, b: &T) -> (T, T) {
    if a <= b {
        (a.clone(), b.clone())
    } else {
        (b.clone(), a.clone())
    }
}

/// Every surprising coupling, most surprising first (reflow2's `surprising_connections`).
pub(crate) fn surprising_connections(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<Vec<SurprisingConnection>, ChecksError> {
    let net: std::sync::Arc<Network> = views.network()?;
    let coupling = kinds::common::definitions::network_definition().coupling_types;
    let found = leiden(&weighted_links(view, &net, &coupling)?, RESOLUTION);
    let community: BTreeMap<&str, usize> = net
        .ids()
        .iter()
        .map(String::as_str)
        .zip(found.labels.iter().copied())
        .collect();
    let mut size: HashMap<usize, usize> = HashMap::new();
    for &c in community.values() {
        *size.entry(c).or_default() += 1;
    }
    let substantial = |c: usize| size.get(&c).copied().unwrap_or(0) >= MIN_COMMUNITY;
    let degree = |id: &str| net.index_of(id).map_or(0, |i| net.neighbours(i).len());
    let stands = Stands::of(view, Some(views));
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut seen: HashSet<(String, String, String)> = HashSet::new();
    let mut pair_bridges: HashMap<(usize, usize), usize> = HashMap::new();
    for (&id, &c_from) in &community {
        for l in view.links_out(id, None)? {
            let l = l?;
            if !LATERAL_COUPLING.contains(&l.link_type.as_str()) {
                continue;
            }
            let Some(&c_to) = community.get(l.to.as_str()) else {
                continue;
            };
            if c_from == c_to || !substantial(c_from) || !substantial(c_to) {
                continue;
            }
            // A coupling of something nobody wants any more surprises nobody.
            if stands.not_wanted(&l.from)?.is_some() || stands.not_wanted(&l.to)?.is_some() {
                continue;
            }
            let (a, b) = ordered(&l.from, &l.to);
            if !seen.insert((a, b, l.link_type.clone())) {
                continue;
            }
            let (d_from, d_to) = (degree(&l.from), degree(&l.to));
            *pair_bridges.entry(ordered(&c_from, &c_to)).or_default() += 1;
            candidates.push(Candidate {
                from_id: l.from,
                to_id: l.to,
                edge_type: l.link_type,
                from_c: c_from,
                to_c: c_to,
                lo_deg: d_from.min(d_to),
                hi_deg: d_from.max(d_to),
                via: None,
            });
        }
    }
    for iface in live_records(view, views, names::record::INTERFACE)? {
        let providers = into(view, &iface.id, names::link::PROVIDES)?;
        let consumers = into(view, &iface.id, names::link::CONSUMES)?;
        for consumer in &consumers {
            for provider in &providers {
                if consumer.from == provider.from {
                    continue;
                }
                let (Some(&c_from), Some(&c_to)) = (
                    community.get(consumer.from.as_str()),
                    community.get(provider.from.as_str()),
                ) else {
                    continue;
                };
                if c_from == c_to || !substantial(c_from) || !substantial(c_to) {
                    continue;
                }
                if stands.not_wanted(&consumer.from)?.is_some()
                    || stands.not_wanted(&provider.from)?.is_some()
                {
                    continue;
                }
                let (a, b) = ordered(&consumer.from, &provider.from);
                if !seen.insert((a, b, iface.id.clone())) {
                    continue;
                }
                let (d_from, d_to) = (degree(&consumer.from), degree(&provider.from));
                *pair_bridges.entry(ordered(&c_from, &c_to)).or_default() += 1;
                candidates.push(Candidate {
                    from_id: consumer.from.clone(),
                    to_id: provider.from.clone(),
                    edge_type: "CONSUMES/PROVIDES".to_string(),
                    from_c: c_from,
                    to_c: c_to,
                    lo_deg: d_from.min(d_to),
                    hi_deg: d_from.max(d_to),
                    via: Some(iface.id.clone()),
                });
            }
        }
    }
    let mut out: Vec<SurprisingConnection> = candidates
        .into_iter()
        .map(|c| {
            let mut reasons = vec!["bridges separate communities"];
            let mut surprise = 1.0;
            let total = (c.lo_deg + c.hi_deg) as f64;
            let asymmetry = if total > 0.0 {
                (c.hi_deg - c.lo_deg) as f64 / total
            } else {
                0.0
            };
            surprise += asymmetry;
            if c.lo_deg <= 2 && asymmetry >= ASYMMETRY_REASON {
                reasons.push("peripheral node reaches a hub");
            }
            let bridges = pair_bridges
                .get(&ordered(&c.from_c, &c.to_c))
                .copied()
                .unwrap_or(1);
            surprise += 1.0 / bridges as f64;
            if bridges == 1 {
                reasons.push("sole bridge between these communities");
            }
            if c.via.is_some() {
                reasons.push("coupled through a shared contract");
            }
            SurprisingConnection {
                from_id: c.from_id,
                to_id: c.to_id,
                edge_type: c.edge_type,
                from_community: c.from_c,
                to_community: c.to_c,
                surprise,
                reasons,
                via: c.via,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        b.surprise
            .partial_cmp(&a.surprise)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.from_id.cmp(&b.from_id))
            .then(a.to_id.cmp(&b.to_id))
    });
    Ok(out)
}
