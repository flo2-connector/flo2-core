//! The kept outputs owed a re-run or a redraw, and what rests on them.
//!
//! A kept output is an Artifact registered with its inputs: a DEPENDS_ON link to each, carrying what it used
//! (`value_used` and `unit_used` for a quantity, `checksum_used` for another output). It is owed when a quantity it
//! used now holds another value or unit, when an output it used was re-run, or when an output it used is itself
//! owed, one step further for each. A record rests on a stale number when an owed output documents it, is a premise
//! of it, it depends on the output, a check produced the output as its kept record, or its limit came from it.
//! Nothing is re-run here.
//!
//! Drawn from reflow2 0.105.0's `owed.rs` (`OwedBecause`, `OwedComputation`, `RestingOnStale`, `OwedReport`,
//! `show_number`, `with_unit`, `input_moved`, `owed_computations`, `resting_on`). reflow2 reads
//! every Artifact and Constraint, a withdrawn one included; here one that was withdrawn is owed nothing, makes nothing
//! owed, and is not listed as resting on a stale number (the owner's word of 2026-12-23).

use schema::names;
use std::collections::{BTreeMap, VecDeque};

use graph::{Link, Properties, Reader, Value};
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::record_by_id;
use crate::gaps::stands::Stands;
use crate::reports::propagate::redo::{
    input_links_by_output, into, is_input_link, out_of, output_kind,
};

/// Why an output is owed, input by input.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OwedBecause {
    /// The input that moved or is owed.
    pub input_id: String,
    /// The name the output gave the input, when it gave one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// `quantity_changed`, `input_re_run` or `input_owed`.
    pub reason: &'static str,
    /// What the output used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
    /// What the input holds now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub now: Option<String>,
}

/// One kept output owed a re-run or a redraw.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OwedComputation {
    /// The output.
    pub artifact_id: String,
    /// Its name.
    pub name: String,
    /// `computation`, `model` or `drawing`.
    pub kind: &'static str,
    /// How many steps from the change: 1 when an input of its own moved.
    pub distance: usize,
    /// Why, input by input.
    pub because: Vec<OwedBecause>,
}

/// A record resting on an owed output.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RestingOnStale {
    /// The record.
    pub node_id: String,
    /// Its type.
    pub node_type: String,
    /// Its name.
    pub name: String,
    /// The owed outputs it rests on.
    pub rests_on: Vec<String>,
    /// How: `documents`, `premise`, `depends_on`, `check_record`, `limit_source`.
    pub how: Vec<&'static str>,
    /// One more than the nearest owed output's distance.
    pub distance: usize,
}

/// The owed outputs, nearest first, and what rests on them.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(crate) struct OwedReport {
    /// The owed outputs.
    pub computations: Vec<OwedComputation>,
    /// The records resting on them.
    pub resting_on_stale_numbers: Vec<RestingOnStale>,
}

/// A number as reflow2 writes it: a whole number without a fraction.
pub(crate) fn show_number(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn with_unit(v: Option<f64>, unit: Option<&str>) -> Option<String> {
    v.map(|v| match unit {
        Some(u) if !u.trim().is_empty() => format!("{} {u}", show_number(v)),
        _ => show_number(v),
    })
}

fn text<'a>(p: &'a Properties, k: &str) -> Option<&'a str> {
    p.get(k).and_then(Value::as_str)
}

fn number(p: &Properties, k: &str) -> Option<f64> {
    p.get(k).and_then(Value::as_f64)
}

/// Whether the input a link names moved since the output used it.
fn input_moved(view: &dyn Reader, l: &Link) -> Result<Option<OwedBecause>, ChecksError> {
    let input = text(&l.properties, "input").map(str::to_string);
    if let Some(q) = view.record(names::record::CONSTRAINT, &l.to)? {
        let used = number(&l.properties, "value_used");
        let used_unit = text(&l.properties, "unit_used");
        let now = number(&q.properties, "limit");
        let now_unit = text(&q.properties, "unit");
        let unit_moved =
            matches!((used_unit, now_unit), (Some(a), Some(b)) if a.trim() != b.trim());
        if used != now || unit_moved {
            return Ok(Some(OwedBecause {
                input_id: l.to.clone(),
                input,
                reason: "quantity_changed",
                was: with_unit(used, used_unit),
                now: with_unit(now, now_unit),
            }));
        }
        return Ok(None);
    }
    if let Some(a) = view.record(names::record::ARTIFACT, &l.to)? {
        let used = text(&l.properties, "checksum_used");
        let now = text(&a.properties, "checksum");
        if used != now {
            return Ok(Some(OwedBecause {
                input_id: l.to.clone(),
                input,
                reason: "input_re_run",
                was: used.map(str::to_string),
                now: now.map(str::to_string),
            }));
        }
    }
    Ok(None)
}

/// The owed outputs and what rests on them (reflow2's `owed_computations`). An output that was withdrawn is owed no
/// re-run, and is no reason for one: it is left out as an output and as an input of another.
pub(crate) fn owed_computations(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<OwedReport, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut inputs = BTreeMap::new();
    for (out, links) in input_links_by_output(view)? {
        if stands.is_withdrawn(&out)? {
            continue;
        }
        let mut standing = Vec::with_capacity(links.len());
        for l in links {
            if !stands.is_withdrawn(&l.to)? {
                standing.push(l);
            }
        }
        inputs.insert(out, standing);
    }
    if inputs.is_empty() {
        return Ok(OwedReport::default());
    }
    let mut consumers: BTreeMap<String, Vec<(String, Option<String>)>> = BTreeMap::new();
    let mut because: BTreeMap<String, Vec<OwedBecause>> = BTreeMap::new();
    let mut distance: BTreeMap<String, usize> = BTreeMap::new();
    let mut queue = VecDeque::new();
    for (out, links) in &inputs {
        for l in links {
            consumers.entry(l.to.clone()).or_default().push((
                out.clone(),
                text(&l.properties, "input").map(str::to_string),
            ));
            if let Some(b) = input_moved(view, l)? {
                because.entry(out.clone()).or_default().push(b);
            }
        }
        if because.contains_key(out) {
            distance.insert(out.clone(), 1);
            queue.push_back(out.clone());
        }
    }
    while let Some(id) = queue.pop_front() {
        let d = distance[&id];
        for (c, input) in consumers.get(&id).cloned().unwrap_or_default() {
            let reasons = because.entry(c.clone()).or_default();
            if !reasons.iter().any(|b| b.input_id == id) {
                reasons.push(OwedBecause {
                    input_id: id.clone(),
                    input,
                    reason: "input_owed",
                    was: None,
                    now: None,
                });
            }
            if !distance.contains_key(&c) {
                distance.insert(c.clone(), d + 1);
                queue.push_back(c);
            }
        }
    }
    let mut computations = Vec::new();
    for (id, d) in &distance {
        let n = view.record(names::record::ARTIFACT, id)?;
        let props = n.as_ref().map(|n| &n.properties);
        computations.push(OwedComputation {
            artifact_id: id.clone(),
            name: props
                .and_then(|p| text(p, "name"))
                .unwrap_or_default()
                .to_string(),
            kind: output_kind(props.and_then(|p| text(p, "artifact_type"))),
            distance: *d,
            because: because.remove(id).unwrap_or_default(),
        });
    }
    computations.sort_by(|a, b| {
        a.distance
            .cmp(&b.distance)
            .then(a.artifact_id.cmp(&b.artifact_id))
    });
    let resting = resting_on(stands, &distance, &inputs)?;
    Ok(OwedReport {
        computations,
        resting_on_stale_numbers: resting,
    })
}

fn resting_on(
    stands: Stands<'_>,
    outputs: &BTreeMap<String, usize>,
    inputs: &BTreeMap<String, Vec<Link>>,
) -> Result<Vec<RestingOnStale>, ChecksError> {
    let view = stands.view();
    let mut rows: BTreeMap<String, RestingOnStale> = BTreeMap::new();
    let mut note =
        |node_id: &str, on: &str, how: &'static str, d: usize| -> Result<(), ChecksError> {
            // What nobody wants any more rests on nothing.
            if stands.not_wanted(node_id)?.is_some() {
                return Ok(());
            }
            if !rows.contains_key(node_id) {
                let node_type = record_by_id(view, node_id)?
                    .map(|r| r.record_type)
                    .unwrap_or_default();
                rows.insert(
                    node_id.to_string(),
                    RestingOnStale {
                        node_id: node_id.to_string(),
                        node_type,
                        name: String::new(),
                        rests_on: Vec::new(),
                        how: Vec::new(),
                        distance: d + 1,
                    },
                );
            }
            let r = rows.get_mut(node_id).expect("just inserted");
            if !r.rests_on.iter().any(|x| x == on) {
                r.rests_on.push(on.to_string());
            }
            if !r.how.contains(&how) {
                r.how.push(how);
            }
            r.distance = r.distance.min(d + 1);
            Ok(())
        };
    let mut limit_sources: Vec<(String, String)> = Vec::new();
    for c in view.records_of_type(names::record::CONSTRAINT)? {
        let c = c?;
        if let Some(s) = text(&c.properties, "limit_source") {
            limit_sources.push((c.id.clone(), s.to_string()));
        }
    }
    for (out, d) in outputs {
        for l in out_of(view, out, names::link::DOCUMENTS)? {
            if !outputs.contains_key(&l.to) {
                note(&l.to, out, "documents", *d)?;
            }
        }
        for l in out_of(view, out, names::link::PREMISE_OF)? {
            note(&l.to, out, "premise", *d)?;
        }
        for l in into(view, out, names::link::DEPENDS_ON)? {
            if !is_input_link(&l) && !inputs.contains_key(&l.from) {
                note(&l.from, out, "depends_on", *d)?;
            }
        }
        for l in into(view, out, names::link::PRODUCES)? {
            note(&l.from, out, "check_record", *d)?;
        }
        for (c, src) in &limit_sources {
            if src == out {
                note(c, out, "limit_source", *d)?;
            }
        }
    }
    let mut out: Vec<RestingOnStale> = rows.into_values().collect();
    for r in out.iter_mut() {
        if r.node_type.is_empty() {
            continue;
        }
        if let Some(n) = view.record(&r.node_type, &r.node_id)? {
            r.name = text(&n.properties, "name").unwrap_or_default().to_string();
        }
    }
    out.sort_by(|a, b| a.distance.cmp(&b.distance).then(a.node_id.cmp(&b.node_id)));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::show_number;

    #[test]
    fn a_whole_number_is_written_without_a_fraction() {
        assert_eq!(show_number(5.0), "5");
        assert_eq!(show_number(2.5), "2.5");
    }
}
