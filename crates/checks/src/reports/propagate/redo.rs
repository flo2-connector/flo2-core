//! The redo list: what a change to parts, quantities, kept outputs or decisions asks to be re-run, re-decided,
//! rebuilt and redrawn, grouped by kind (reflow2 0.105.0 `crates/reflow2-core/src/owed.rs`, `redo_list` and the
//! `RedoWalk` it runs, with `is_input_edge`, `output_kind` and `input_edges_by_output`).
//!
//! A second walk from the seeds, with no depth limit, along the links that say one record was made from or rests on
//! another: a kept output's inputs (a DEPENDS_ON link carrying `used_basis`, which `add_artifact`'s `inputs` draws),
//! what a kept output documents or is a premise of, the check that produces it, a limit whose `limit_source` it is,
//! the parts a reached decision governs or a reached limit bounds, the parts that depend on a reached part, the
//! quantities describing a part that kept outputs took, and the model files and drawings of a part. Nothing is
//! re-run here; the list says what must be.

use schema::names;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use graph::{Link, Reader, Value};
use serde::Serialize;

use super::walk::Types;
use crate::ChecksError;

/// The property that marks a DEPENDS_ON link as a kept output's input.
pub(crate) const USED_BASIS: &str = "used_basis";

/// One row of a redo list.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RedoRow {
    pub node_id: String,
    pub node_type: String,
    pub name: String,
    /// Links from the nearest seed along the redo walk.
    pub distance: usize,
    /// The record it was reached through.
    pub via: String,
    /// Why it is on the list, in a sentence.
    pub because: String,
}

/// What a change asks to be redone, each group nearest first.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct RedoList {
    /// Kept computations to re-run.
    pub computations: Vec<RedoRow>,
    /// Decisions, limits and checks resting on those computations.
    pub decisions_and_limits: Vec<RedoRow>,
    /// Parts to redo.
    pub parts: Vec<RedoRow>,
    /// Quantities describing a changed part, whose computations follow.
    pub quantities: Vec<RedoRow>,
    /// Model files of those parts.
    pub models: Vec<RedoRow>,
    /// Drawings and renders of those parts, or made from those models or outputs.
    pub drawings: Vec<RedoRow>,
    /// What the list can and cannot say.
    pub note: &'static str,
}

impl RedoList {
    fn is_empty(&self) -> bool {
        self.computations.is_empty()
            && self.decisions_and_limits.is_empty()
            && self.parts.is_empty()
            && self.quantities.is_empty()
            && self.models.is_empty()
            && self.drawings.is_empty()
    }
}

/// reflow2's note, in its words.
pub(crate) const REDO_NOTE: &str = "Read from the links the design records, each group by its own: \
     `computations`, a kept output that took a reached record as an input (add_artifact \
     `inputs`); `decisions_and_limits`, what a reached kept output DOCUMENTS or is a PREMISE_OF, \
     the check that PRODUCES it, a limit whose limit_source it is; `parts`, a part GOVERNED_BY a \
     reached decision, CONSTRAINED by a reached limit, or that DEPENDS_ON a reached part or \
     output; `quantities`, a quantity that CONSTRAINS a reached part and that kept outputs took \
     as an input; `models` and `drawings`, an Artifact of that kind that REALIZES or DOCUMENTS a \
     reached part (the link drawn from the file to the part), or that took a reached record as \
     an input. A drawing or model is redrawn, not a reason to redo the other parts it shows. It \
     is only as right as those links: a dependency nobody drew is not on it. flo2-core re-runs and \
     redraws nothing; it says what must be.";

/// Whether a link is a kept output's input.
pub(crate) fn is_input_link(l: &Link) -> bool {
    l.link_type == names::link::DEPENDS_ON && l.properties.contains_key(USED_BASIS)
}

/// `computation`, `drawing` or `model`, from an Artifact's `artifact_type`.
pub(crate) fn output_kind(artifact_type: Option<&str>) -> &'static str {
    match artifact_type {
        Some("drawing" | "diagram" | "asset") => "drawing",
        Some("model") => "model",
        _ => "computation",
    }
}

fn text<'a>(p: &'a graph::Properties, k: &str) -> Option<&'a str> {
    p.get(k).and_then(Value::as_str)
}

/// Every kept output's input links, by the output's id.
pub(crate) fn input_links_by_output(
    view: &dyn Reader,
) -> Result<BTreeMap<String, Vec<Link>>, ChecksError> {
    let mut out: BTreeMap<String, Vec<Link>> = BTreeMap::new();
    let ids: Vec<String> = view
        .records_of_type(names::record::ARTIFACT)?
        .map(|r| r.map(|r| r.id))
        .collect::<Result<_, _>>()?;
    for id in ids {
        let mut ins: Vec<Link> = Vec::new();
        for l in view.links_out(&id, Some(names::link::DEPENDS_ON))? {
            let l = l?;
            if is_input_link(&l) {
                ins.push(l);
            }
        }
        ins.sort_by(|a, b| a.to.cmp(&b.to));
        if !ins.is_empty() {
            out.insert(id, ins);
        }
    }
    Ok(out)
}

fn kind_of(view: &dyn Reader, id: &str) -> Result<Option<&'static str>, ChecksError> {
    Ok(view
        .record(names::record::ARTIFACT, id)?
        .map(|r| output_kind(text(&r.properties, "artifact_type"))))
}

/// A record's links of one type, in reflow2's adjacency order: out by the id at the other end, in by the id at the
/// other end.
pub(crate) fn out_of(
    view: &dyn Reader,
    id: &str,
    link_type: &str,
) -> Result<Vec<Link>, ChecksError> {
    let mut links: Vec<Link> = view
        .links_out(id, Some(link_type))?
        .collect::<Result<_, _>>()?;
    links.sort_by(|a, b| a.to.cmp(&b.to));
    Ok(links)
}

pub(crate) fn into(view: &dyn Reader, id: &str, link_type: &str) -> Result<Vec<Link>, ChecksError> {
    let mut links: Vec<Link> = view
        .links_in(id, Some(link_type))?
        .collect::<Result<_, _>>()?;
    links.sort_by(|a, b| a.from.cmp(&b.from));
    Ok(links)
}

/// The redo walk's state.
struct RedoWalk<'a, 'v> {
    view: &'v dyn Reader,
    types: &'a mut Types<'v>,
    list: RedoList,
    seen: BTreeSet<String>,
    queue: VecDeque<(String, usize)>,
}

impl RedoWalk<'_, '_> {
    fn row(
        &mut self,
        id: &str,
        from: &str,
        d: usize,
        because: String,
    ) -> Result<RedoRow, ChecksError> {
        let node_type = self.types.of(id)?.unwrap_or_default();
        let name = self
            .view
            .record(&node_type, id)?
            .and_then(|r| text(&r.properties, "name").map(str::to_string))
            .unwrap_or_default();
        Ok(RedoRow {
            node_id: id.to_string(),
            node_type,
            name,
            distance: d,
            via: from.to_string(),
            because,
        })
    }

    /// Reach `id` from `from`: list it in its group and walk on from it.
    fn reach(
        &mut self,
        id: &str,
        from: &str,
        d: usize,
        because: String,
    ) -> Result<(), ChecksError> {
        if !self.seen.insert(id.to_string()) {
            return Ok(());
        }
        let row = self.row(id, from, d, because)?;
        let group = if row.node_type == names::record::ARTIFACT {
            match kind_of(self.view, id)?.unwrap_or("computation") {
                "drawing" => &mut self.list.drawings,
                "model" => &mut self.list.models,
                _ => &mut self.list.computations,
            }
        } else if row.node_type == names::record::COMPONENT {
            &mut self.list.parts
        } else {
            &mut self.list.decisions_and_limits
        };
        group.push(row);
        self.queue.push_back((id.to_string(), d));
        Ok(())
    }
}

/// The redo list of a change to `seeds`; `None` when it reaches nothing of the kind (reflow2's `redo_list`).
pub fn redo_list(view: &dyn Reader, seeds: &[String]) -> Result<Option<RedoList>, ChecksError> {
    let mut types = Types::new(view);
    let inputs = input_links_by_output(view)?;
    let mut consumers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (out, links) in &inputs {
        for l in links {
            consumers.entry(l.to.clone()).or_default().push(out.clone());
        }
    }
    let mut limit_sources: Vec<(String, String)> = Vec::new();
    for c in view.records_of_type(names::record::CONSTRAINT)? {
        let c = c?;
        if let Some(s) = text(&c.properties, "limit_source") {
            limit_sources.push((c.id.clone(), s.to_string()));
        }
    }
    let mut queue = VecDeque::new();
    for s in seeds {
        if types.of(s)?.is_some() {
            queue.push_back((s.clone(), 0));
        }
    }
    let mut w = RedoWalk {
        view,
        types: &mut types,
        list: RedoList {
            note: REDO_NOTE,
            ..RedoList::default()
        },
        seen: seeds.iter().cloned().collect(),
        queue,
    };

    while let Some((id, d)) = w.queue.pop_front() {
        let ty = w.types.of(&id)?.unwrap_or_default();
        let next = d + 1;
        for c in consumers.get(&id).cloned().unwrap_or_default() {
            w.reach(&c, &id, next, format!("it took {id} as an input"))?;
        }
        if ty == names::record::ARTIFACT {
            let kind = kind_of(view, &id)?;
            if !matches!(kind, Some("model" | "drawing")) {
                for l in out_of(view, &id, names::link::DOCUMENTS)? {
                    w.reach(&l.to, &id, next, format!("{id} documents it"))?;
                }
            }
            for l in out_of(view, &id, names::link::PREMISE_OF)? {
                w.reach(&l.to, &id, next, format!("{id} is a premise of it"))?;
            }
            for l in into(view, &id, names::link::DEPENDS_ON)? {
                if !is_input_link(&l) {
                    w.reach(&l.from, &id, next, format!("it depends on {id}"))?;
                }
            }
            for l in into(view, &id, names::link::PRODUCES)? {
                w.reach(&l.from, &id, next, format!("{id} is its kept record"))?;
            }
            for (c, src) in &limit_sources {
                if src == &id {
                    w.reach(c, &id, next, format!("its limit came from {id}"))?;
                }
            }
        } else if ty == names::record::DECISION {
            for l in into(view, &id, names::link::GOVERNED_BY)? {
                if w.types.of(&l.from)?.as_deref() == Some(names::record::COMPONENT) {
                    w.reach(&l.from, &id, next, format!("it is governed by {id}"))?;
                }
            }
        } else if ty == names::record::CONSTRAINT {
            if d > 0 {
                for l in out_of(view, &id, names::link::CONSTRAINS)? {
                    if w.types.of(&l.to)?.as_deref() == Some(names::record::COMPONENT) {
                        w.reach(&l.to, &id, next, format!("it is bounded by {id}"))?;
                    }
                }
            }
        } else if ty == names::record::COMPONENT {
            for l in into(view, &id, names::link::DEPENDS_ON)? {
                if w.types.of(&l.from)?.as_deref() == Some(names::record::COMPONENT) {
                    w.reach(&l.from, &id, next, format!("it depends on {id}"))?;
                }
            }
            for l in into(view, &id, names::link::CONSTRAINS)? {
                let q = l.from.as_str();
                let is_quantity = view
                    .record(names::record::CONSTRAINT, q)?
                    .is_some_and(|c| c.properties.contains_key("limit"));
                if is_quantity && consumers.contains_key(q) && w.seen.insert(q.to_string()) {
                    let row = w.row(
                        q,
                        &id,
                        next,
                        format!("it describes {id}, and kept outputs took it as an input"),
                    )?;
                    w.list.quantities.push(row);
                    for c in consumers.get(q).cloned().unwrap_or_default() {
                        w.reach(&c, q, next + 1, format!("it took {q} as an input"))?;
                    }
                }
            }
            for (link_type, verb) in [
                (names::link::REALIZES, "realizes"),
                (names::link::DOCUMENTS, "documents"),
            ] {
                for l in into(view, &id, link_type)? {
                    if matches!(kind_of(view, &l.from)?, Some("model" | "drawing")) {
                        w.reach(&l.from, &id, next, format!("it {verb} {id}"))?;
                    }
                }
            }
        }
    }
    let mut list = w.list;
    for g in [
        &mut list.computations,
        &mut list.decisions_and_limits,
        &mut list.parts,
        &mut list.quantities,
        &mut list.models,
        &mut list.drawings,
    ] {
        g.sort_by(|a, b| a.distance.cmp(&b.distance).then(a.node_id.cmp(&b.node_id)));
    }
    Ok((!list.is_empty()).then_some(list))
}
