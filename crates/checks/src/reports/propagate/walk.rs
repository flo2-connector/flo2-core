//! The walk (reflow2 0.105.0 `crates/reflow2-core/src/propagate.rs`, `propagate_from`, `owning_design`,
//! `arrival_seeds`, `propagate_arriving`, `propagate_change`), in reflow2's steps and order.
//!
//! Breadth first from the seeds. A record's links are taken out first, by link type then the id at the other end,
//! then in, by the id at the other end then link type: the order of reflow2's adjacency, which it builds from one
//! scan of its links keyed by (from, type, to), so the first path found to a record, and the link it names, are
//! reflow2's. A record is listed once, by its first (shortest) path; it is walked on again the first time another
//! way along a line of reasoning reaches it, so a pruning rule never hides what lies past it.
//!
//! Three pruning rules, reflow2's, read links only:
//!
//! - along a line of reasoning (PREMISE_OF, CONCLUDES), a path that went down to what rests on a statement never
//!   turns up to grounds, nor the other way, and a path gone up never crosses a CONTRADICTS;
//! - a path that set out from a statement of a line of reasoning and climbed a DECOMPOSES to its parent never goes
//!   back down to the parent's other parts;
//! - a path that left a check for what it checks (VERIFIES, upstream) never crosses a GOVERNED_BY.

use schema::names;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use graph::{Link, Reader, Value};

use super::direction::{ImpactDirection, RISK_LINKS, direction_for, inference_links};
use super::pins::{Pin, members};
use super::radius::{Arrival, BlastRadius, Continuation, Hop, ImpactedNode};
use super::redo::redo_list;
use crate::ChecksError;
use crate::gaps::stands::Stands;
use crate::reads::{stands_elsewhere_for, type_holding};
use crate::reports::reasoning::Readings;

/// The depth a walk is held to unless asked (reflow2's `PropagateOptions::default`).
pub const DEFAULT_DEPTH: usize = 5;

/// Which way a path has gone along a line of reasoning: not at all, up to the grounds, or down to what rests on
/// them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Neither,
    Up,
    Down,
}

/// One path of the walk. The links it took are the ones its record is listed with ([`Listed`]); a seed took none.
struct Item {
    id: String,
    depth: usize,
    crosses_risk: bool,
    crosses_boundary: bool,
    way: Way,
    /// Whether the path set out from a statement of a line of reasoning.
    reasoned: bool,
    /// Whether it has climbed a DECOMPOSES since.
    climbed: bool,
}

/// A record the walk listed, and the ways it has been walked on in.
struct Listed {
    node: ImpactedNode,
    ways: Vec<Way>,
}

/// The type each id is held under, read once per id (reflow2's `node_type_index`: on an id held under several
/// types, the first in the order of their names).
pub(crate) struct Types<'a> {
    view: &'a dyn Reader,
    known: HashMap<String, Option<String>>,
}

impl<'a> Types<'a> {
    pub(crate) fn new(view: &'a dyn Reader) -> Self {
        Types {
            view,
            known: HashMap::new(),
        }
    }

    pub(crate) fn of(&mut self, id: &str) -> Result<Option<String>, ChecksError> {
        Ok(self.known(id)?.map(str::to_string))
    }

    /// [`Types::of`], not copied: the walk asks it at every link.
    fn known(&mut self, id: &str) -> Result<Option<&str>, ChecksError> {
        if !self.known.contains_key(id) {
            let t = type_holding(self.view, id)?;
            self.known.insert(id.to_string(), t);
        }
        Ok(self.known.get(id).and_then(Option::as_deref))
    }
}

/// A record's links in reflow2's adjacency order: out by (type, to), then in by (from, type).
pub(crate) fn links_in_reflow2s_order(
    view: &dyn Reader,
    id: &str,
) -> Result<(Vec<Link>, Vec<Link>), ChecksError> {
    let mut out: Vec<Link> = view.links_out(id, None)?.collect::<Result<_, _>>()?;
    out.sort_by(|a, b| (&a.link_type, &a.to).cmp(&(&b.link_type, &b.to)));
    let mut inn: Vec<Link> = view.links_in(id, None)?.collect::<Result<_, _>>()?;
    inn.sort_by(|a, b| (&a.from, &a.link_type).cmp(&(&b.from, &b.link_type)));
    Ok((out, inn))
}

/// The links a change crosses out of `id`, each with whether it was walked forward: the record at its other end is then
/// the one it enters, and otherwise the one it leaves.
fn impact_neighbours(
    view: &dyn Reader,
    id: &str,
    inference: &[String],
) -> Result<Vec<(bool, Hop)>, ChecksError> {
    let (out, inn) = links_in_reflow2s_order(view, id)?;
    let mut found = Vec::new();
    for (links, forward) in [(out, true), (inn, false)] {
        for l in links {
            if let Some(direction) = direction_for(&l.link_type, forward, inference) {
                found.push((
                    forward,
                    Hop {
                        is_risk: RISK_LINKS.contains(&l.link_type.as_str()),
                        edge_type: l.link_type,
                        direction,
                        from_id: l.from,
                        to_id: l.to,
                    },
                ));
            }
        }
    }
    Ok(found)
}

/// The published interfaces, by id: designated `published` or `both`, an interface with no designation read as
/// `internal` (reflow2's `published_interfaces`). One that an accepted decision withdrew is a boundary no more: the
/// walk still reaches it and names it, and crosses none there.
fn published_interfaces(view: &dyn Reader) -> Result<BTreeSet<String>, ChecksError> {
    let stands = Stands::of(view, None);
    let mut out = BTreeSet::new();
    for record in view.records_of_type(names::record::INTERFACE)? {
        let record = record?;
        let d = record
            .properties
            .get("designation")
            .and_then(Value::as_str)
            .unwrap_or("internal");
        if (d == "published" || d == "both") && !stands.is_withdrawn(&record.id)? {
            out.insert(record.id);
        }
    }
    Ok(out)
}

/// What the breadth-first walk from `seeds` found, before it is ranked.
struct Walked<'a> {
    types: Types<'a>,
    unknown_seeds: Vec<String>,
    unlinked_seeds: Vec<String>,
    boundary_crossings: BTreeSet<String>,
    visited: HashMap<String, Listed>,
    beyond_depth: HashSet<String>,
}

/// The ids a change to `seeds` reaches within `max_depth` links, by reflow2's walk and its pruning rules, without
/// the ranking: the set `detect_gaps` asked for one part of a design keeps (detailed design 7, choice C2). The seeds
/// themselves are not in it.
pub fn reached(
    view: &dyn Reader,
    seeds: &[String],
    max_depth: usize,
) -> Result<BTreeSet<String>, ChecksError> {
    Ok(walk(view, seeds, max_depth)?.visited.into_keys().collect())
}

/// The walk itself: breadth first from `seeds`, each record listed once by its first path.
fn walk<'a>(
    view: &'a dyn Reader,
    seeds: &[String],
    max_depth: usize,
) -> Result<Walked<'a>, ChecksError> {
    let inference = inference_links();
    let mut types = Types::new(view);
    let seed_set: HashSet<&str> = seeds.iter().map(String::as_str).collect();
    let mut unknown_seeds = Vec::new();
    for s in seeds {
        if types.of(s)?.is_none() {
            unknown_seeds.push(s.clone());
        }
    }
    let published = published_interfaces(view)?;
    let mut boundary_crossings: BTreeSet<String> = BTreeSet::new();
    let mut visited: HashMap<String, Listed> = HashMap::new();
    let mut unlinked_seeds = Vec::new();
    let mut queue: VecDeque<Item> = VecDeque::new();
    let mut beyond_depth: HashSet<String> = HashSet::new();

    for s in seeds {
        if types.of(s)?.is_some() {
            queue.push_back(Item {
                id: s.clone(),
                depth: 0,
                crosses_risk: false,
                crosses_boundary: false,
                way: Way::Neither,
                reasoned: crate::shared::takes_part_in_reasoning(view, s)?,
                climbed: false,
            });
        }
    }

    while let Some(item) = queue.pop_front() {
        let from_a_check = visited.get(&item.id).is_some_and(|listed| {
            listed.node.via.iter().any(|h| {
                h.edge_type == names::link::VERIFIES && h.direction == ImpactDirection::Upstream
            })
        });
        let mut linked = false;
        for (forward, hop) in impact_neighbours(view, &item.id, &inference)? {
            let other = if forward { &hop.to_id } else { &hop.from_id };
            let Some(node_type) = types.known(other)? else {
                continue;
            };
            linked = true;
            if seed_set.contains(other.as_str()) {
                continue;
            }
            let reasoning_hop =
                hop.edge_type == names::link::PREMISE_OF || hop.edge_type == names::link::CONCLUDES;
            let next_way = if reasoning_hop {
                match (item.way, hop.direction) {
                    (Way::Up, ImpactDirection::Downstream)
                    | (Way::Down, ImpactDirection::Upstream) => continue,
                    (_, ImpactDirection::Upstream) => Way::Up,
                    (_, _) => Way::Down,
                }
            } else if hop.edge_type == names::link::CONTRADICTS && item.way == Way::Up {
                continue;
            } else {
                item.way
            };
            let decomposes = hop.edge_type == names::link::DECOMPOSES;
            if item.reasoned
                && item.climbed
                && decomposes
                && hop.direction == ImpactDirection::Downstream
            {
                continue;
            }
            let next_climbed =
                item.climbed || (decomposes && hop.direction == ImpactDirection::Upstream);
            if hop.edge_type == names::link::GOVERNED_BY && from_a_check {
                continue;
            }
            if let Some(Listed { node: seen, ways }) = visited.get_mut(other) {
                if !ways.contains(&next_way) {
                    ways.push(next_way);
                    queue.push_back(Item {
                        id: other.clone(),
                        depth: seen.distance,
                        crosses_risk: seen.crosses_risk_edge,
                        crosses_boundary: seen.crosses_published_boundary,
                        way: next_way,
                        reasoned: item.reasoned,
                        climbed: next_climbed,
                    });
                }
                continue;
            }
            let next_depth = item.depth + 1;
            let next_crosses = item.crosses_risk || hop.is_risk;
            if next_depth > max_depth {
                if !beyond_depth.contains(other) {
                    beyond_depth.insert(other.clone());
                }
                continue;
            }
            let at_boundary = published.contains(other);
            if at_boundary {
                boundary_crossings.insert(other.clone());
            }
            let next_boundary = item.crosses_boundary || at_boundary;
            let so_far = visited.get(&item.id).map_or(&[][..], |l| &l.node.via);
            let mut via = Vec::with_capacity(so_far.len() + 1);
            via.extend_from_slice(so_far);
            let (other, direction) = (other.clone(), hop.direction);
            via.push(hop);
            let node = ImpactedNode {
                node_id: other.clone(),
                node_type: node_type.to_string(),
                distance: next_depth,
                direction,
                crosses_risk_edge: next_crosses,
                crosses_published_boundary: next_boundary,
                centrality: 0.0,
                design: None,
                via,
            };
            let ways = vec![next_way];
            visited.insert(other.clone(), Listed { node, ways });
            queue.push_back(Item {
                id: other,
                depth: next_depth,
                crosses_risk: next_crosses,
                crosses_boundary: next_boundary,
                way: next_way,
                reasoned: item.reasoned,
                climbed: next_climbed,
            });
        }
        // A seed is taken from the queue once, at depth 0, and nothing else is.
        if item.depth == 0 && !linked {
            unlinked_seeds.push(item.id);
        }
    }

    beyond_depth.retain(|id| !visited.contains_key(id));
    Ok(Walked {
        types,
        unknown_seeds,
        unlinked_seeds,
        boundary_crossings,
        visited,
        beyond_depth,
    })
}

/// What a change to `seeds` reaches, to `max_depth` links (reflow2's `propagate_from`). `here` is the design's own
/// id, which the reply names.
pub fn propagate_from(
    view: &dyn Reader,
    views: &dyn views::Kept,
    here: &str,
    seeds: &[String],
    max_depth: usize,
) -> Result<BlastRadius, ChecksError> {
    // The walk asks for the links at each record it reaches, and the centrality for every link there is.
    view.hold_links();
    let Walked {
        mut types,
        unknown_seeds,
        unlinked_seeds,
        boundary_crossings,
        visited,
        beyond_depth,
    } = walk(view, seeds, max_depth)?;

    let centrality = views.centrality()?;
    let mut impacted: Vec<ImpactedNode> = visited.into_values().map(|l| l.node).collect();
    for node in &mut impacted {
        node.centrality = centrality.of(&node.node_id).unwrap_or(0.0);
    }
    impacted.sort_by(|a, b| {
        a.distance
            .cmp(&b.distance)
            .then(b.crosses_risk_edge.cmp(&a.crosses_risk_edge))
            .then(
                b.centrality
                    .partial_cmp(&a.centrality)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
            .then(a.node_id.cmp(&b.node_id))
    });

    // Which design each row is, and where the change goes on, from this design's own pins.
    let members = members(view)?;
    let mut used_interface_owner: HashMap<&str, &str> = HashMap::new();
    for m in &members {
        if m.is("uses") {
            let gid = m.graph_id.as_deref().unwrap_or_default();
            for i in &m.interfaces {
                used_interface_owner.insert(i.as_str(), gid);
            }
        }
    }
    for n in impacted.iter_mut() {
        n.design = owning_design(view, &n.node_id, &n.node_type, &used_interface_owner)?
            .filter(|d| d != here);
    }
    let mut interfaces_reached: BTreeSet<String> = BTreeSet::new();
    for s in seeds {
        if types.of(s)?.as_deref() == Some(names::record::INTERFACE) {
            interfaces_reached.insert(s.clone());
        }
    }
    for n in &impacted {
        if n.node_type == names::record::INTERFACE {
            interfaces_reached.insert(n.node_id.clone());
        }
    }
    let interfaces_reached: Vec<String> = interfaces_reached.into_iter().collect();
    let mut continue_in = Vec::new();
    for m in &members {
        continue_in.extend(continuations(
            view,
            &mut types,
            m,
            seeds,
            &impacted,
            &interfaces_reached,
        )?);
    }

    Ok(BlastRadius {
        seeds: seeds.to_vec(),
        unknown_seeds,
        unlinked_seeds,
        impacted,
        max_depth,
        truncated_beyond_depth: beyond_depth.len(),
        boundary_crossings: boundary_crossings.into_iter().collect(),
        design: here.to_string(),
        interfaces_reached,
        continue_in,
        reasoning: {
            let seeds: Vec<&str> = seeds.iter().map(String::as_str).collect();
            Readings::of(view, Some(views))?.of_a_change(&seeds)?
        },
        redo_list: redo_list(view, seeds)?,
    })
}

/// Where the change goes on into the member `m` names, if it does.
fn continuations(
    view: &dyn Reader,
    types: &mut Types<'_>,
    m: &Pin,
    seeds: &[String],
    impacted: &[ImpactedNode],
    interfaces_reached: &[String],
) -> Result<Vec<Continuation>, ChecksError> {
    let gid = m.graph_id.as_deref().unwrap_or_default();
    // A reference reached here starts the walk there at the record it stands for, not at its own id.
    let mut theirs: BTreeSet<String> = BTreeSet::new();
    for n in impacted.iter().filter(|n| n.design.as_deref() == Some(gid)) {
        theirs.insert(match stands_elsewhere_for(view, &n.node_id) {
            Ok(Some((_, far))) => far,
            _ => n.node_id.clone(),
        });
    }
    for i in m
        .interfaces
        .iter()
        .filter(|i| interfaces_reached.contains(i))
    {
        theirs.insert(i.clone());
    }
    let theirs: Vec<String> = theirs.into_iter().collect();
    let continuation =
        |relation: &str, direction: &'static str, seeds: Vec<String>, why: String| Continuation {
            design: gid.to_string(),
            name: m.name.clone(),
            dependency: m.id.clone(),
            relation: relation.to_string(),
            direction,
            seeds,
            why,
        };
    let mut out = Vec::new();
    if m.is("uses") && !theirs.is_empty() {
        out.push(continuation(
            "uses",
            "across",
            theirs.clone(),
            format!(
                "The radius reached what this design uses of '{}' ({}). Carry it on there from the \
                 same ids.",
                m.name,
                theirs.join(", ")
            ),
        ));
    }
    // The pin counts only when the walk reached it directly: every pin hangs off the design's Project, so a walk
    // that reached the Project reaches every pin through it.
    let mut pin_reached = seeds.iter().any(|s| s == &m.id);
    if !pin_reached {
        for n in impacted.iter().filter(|n| n.node_id == m.id) {
            if let Some(h) = n.via.last()
                && types.of(&h.from_id)?.as_deref() != Some(names::record::PROJECT)
            {
                pin_reached = true;
            }
        }
    }
    if m.is("part_of") && (pin_reached || !theirs.is_empty()) {
        let why = if theirs.is_empty() {
            format!(
                "The radius reached this design's pin of its part '{}', and nothing mirrored from it is \
                 here to seed with. In '{}', propagate from what the change touches there.",
                m.name, m.name
            )
        } else {
            format!(
                "The radius reached what this design holds of its part '{}'. Carry it on there from the \
                 same ids.",
                m.name
            )
        };
        out.push(continuation("part_of", "down", theirs, why));
    }
    Ok(out)
}

/// The design a record belongs to, when that can be said: an interface a `uses` pin names belongs to that
/// member; a reference to a record in another design is that design's; a mirrored record says where it came from.
/// `None` reads as this design's own (reflow2's `owning_design`).
fn owning_design(
    view: &dyn Reader,
    id: &str,
    record_type: &str,
    used_interface_owner: &HashMap<&str, &str>,
) -> Result<Option<String>, ChecksError> {
    if record_type == names::record::INTERFACE
        && let Some(g) = used_interface_owner.get(id)
    {
        return Ok(Some((*g).to_string()));
    }
    let Some(record) = view.record(record_type, id)? else {
        return Ok(None);
    };
    let text = |k: &str| record.properties.get(k).and_then(Value::as_str);
    if text("resource_type") == Some(kinds::typed_links::DESIGN_NODE_REFERENCE) {
        return Ok(text("design_graph_id").map(str::to_string));
    }
    Ok(text("mirrored_from")
        .or_else(|| text("mirror_of"))
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string))
}

/// A walk carried on from another design, and how it entered.
#[derive(Debug, Clone, PartialEq)]
pub struct Arriving {
    /// The ways in, from this design's pins of the other.
    pub arrivals: Vec<Arrival>,
    /// The walk from there.
    pub radius: BlastRadius,
}

/// Where a change from the design `from` enters this one, read from this design's own pins of it (reflow2's
/// `arrival_seeds`): across each interface a `uses` pin names that the change reached there and this design holds;
/// up through the pin when `from` is a part of this design, from what here requires it. reflow2's sentence for a part
/// nothing here requires points to `require_resource`, which flo2-core runs only as a `draw_edges` item, so it says
/// so (interface 10, rule 7 and section 8).
fn arrival_seeds(
    view: &dyn Reader,
    from: &str,
    interfaces: &[String],
) -> Result<Vec<Arrival>, ChecksError> {
    let mut types = Types::new(view);
    let mut out = Vec::new();
    for d in super::pins::pins(view)? {
        if d.graph_id.as_deref() != Some(from) {
            continue;
        }
        if d.is("uses") {
            let mut seeds = Vec::new();
            for i in d.interfaces.iter().filter(|i| interfaces.contains(i)) {
                if view.record(names::record::INTERFACE, i)?.is_some() {
                    seeds.push(i.clone());
                }
            }
            if !seeds.is_empty() {
                out.push(Arrival {
                    dependency: d.id.clone(),
                    name: d.name.clone(),
                    relation: "uses".into(),
                    direction: "across",
                    why: format!(
                        "This design uses '{}' across {}, which the change there reached.",
                        d.name,
                        seeds.join(", ")
                    ),
                    seeds,
                });
            }
        }
        if d.is("part_of") {
            let mut requirers: BTreeSet<String> = BTreeSet::new();
            for l in view.links_in(&d.id, Some(names::link::REQUIRES_RESOURCE))? {
                let l = l?;
                if types.of(&l.from)?.as_deref() != Some(names::record::PROJECT) {
                    requirers.insert(l.from);
                }
            }
            let requirers: Vec<String> = requirers.into_iter().collect();
            let (seeds, why) = if requirers.is_empty() {
                (
                    vec![d.id.clone()],
                    format!(
                        "'{}' is a part of this design, and nothing here records what requires it \
                         (a `draw_edges` item `require_resource`), so the radius starts at this design's \
                         pin of it.",
                        d.name
                    ),
                )
            } else {
                (
                    requirers.clone(),
                    format!(
                        "'{}' is a part of this design, so a change in it reaches what here requires it: \
                         {}.",
                        d.name,
                        requirers.join(", ")
                    ),
                )
            };
            out.push(Arrival {
                dependency: d.id.clone(),
                name: d.name.clone(),
                relation: "part_of".into(),
                direction: "up",
                seeds,
                why,
            });
        }
    }
    Ok(out)
}

/// A change from the design `from` carried on into this one (reflow2's `propagate_arriving`); `None` when nothing
/// here names `from`. The walk's own `continue_in` leaves out `from`, which the change has already been in.
pub fn propagate_arriving(
    view: &dyn Reader,
    views: &dyn views::Kept,
    here: &str,
    from: &str,
    interfaces: &[String],
    max_depth: usize,
) -> Result<Option<Arriving>, ChecksError> {
    let arrivals = arrival_seeds(view, from, interfaces)?;
    if arrivals.is_empty() {
        return Ok(None);
    }
    let seeds: Vec<String> = arrivals
        .iter()
        .flat_map(|a| a.seeds.iter().cloned())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let mut radius = propagate_from(view, views, here, &seeds, max_depth)?;
    radius.continue_in.retain(|c| c.design != from);
    Ok(Some(Arriving { arrivals, radius }))
}

/// The records a recorded change CHANGED, in the order its links are read: the seeds of its spread (reflow2's
/// `propagate_change`). `None` when no ChangeEvent has the id.
pub fn change_seeds(view: &dyn Reader, change: &str) -> Result<Option<Vec<String>>, ChecksError> {
    if view.record(names::record::CHANGE_EVENT, change)?.is_none() {
        return Ok(None);
    }
    let mut out = Vec::new();
    for l in view.links_out(change, Some(names::link::CHANGED))? {
        out.push(l?.to);
    }
    Ok(Some(out))
}
