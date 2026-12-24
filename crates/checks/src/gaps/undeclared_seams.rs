//! Parts coupled with no contract written down: pairs of components joined by DEPENDS_ON with no Interface that one
//! provides and the other consumes. One finding for the whole design.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_undeclared_seams`) and `maturity.rs` (`seam_sets`, read with
//! no altitude), with its severity and most of its words. reflow2's say to record a contract with `add_interface`
//! plus `provides`/`consumes`; `add_interface` is named as reflow2 names it since it is served (build 5 step 16),
//! and the two links are named as the `draw_edges` items flo2-core runs them as (interface 10, rule 7 and
//! section 8).

use schema::names;
use std::collections::{BTreeMap, BTreeSet};

use super::common::{component_label, into, out_of};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::SharedResult;

/// The undeclared-seams check.
#[derive(Debug)]
pub(crate) struct UndeclaredSeams;

/// How many pairs the description names before it counts the rest.
const SHOWN: usize = 6;

/// Two ids in order.
fn pair(a: &str, b: &str) -> (String, String) {
    if a < b {
        (a.to_string(), b.to_string())
    } else {
        (b.to_string(), a.to_string())
    }
}

/// The component pairs coupled by DEPENDS_ON, and those an Interface declares (one provides it, the other consumes
/// it): reflow2's `seam_sets` at no altitude, which counts every record. Here a withdrawn part couples nothing and a
/// withdrawn Interface declares nothing (the owner's word of 2026-12-23). A pair declared with a withdrawn part in it
/// stays among the declared, where no caller finds it: each looks there for a coupled pair.
#[allow(clippy::type_complexity)]
pub(crate) fn seam_sets(
    stands: Stands<'_>,
) -> Result<(BTreeSet<(String, String)>, BTreeSet<(String, String)>), ChecksError> {
    let mut provided: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut consumed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let view = stands.view();
    for i in view.records_of_type(names::record::INTERFACE)? {
        let i = i?;
        if stands.is_withdrawn(&i.id)? {
            continue;
        }
        for l in into(view, &i.id, names::link::PROVIDES)? {
            provided.entry(i.id.clone()).or_default().insert(l.from);
        }
        for l in into(view, &i.id, names::link::CONSUMES)? {
            consumed.entry(i.id.clone()).or_default().insert(l.from);
        }
    }
    let mut declared = BTreeSet::new();
    for (iid, ps) in &provided {
        if let Some(cs) = consumed.get(iid) {
            for p in ps {
                for c in cs {
                    if p != c {
                        declared.insert(pair(p, c));
                    }
                }
            }
        }
    }
    let mut couplings = BTreeSet::new();
    for c in view.records_of_type(names::record::COMPONENT)? {
        let c = c?;
        if stands.is_withdrawn(&c.id)? {
            continue;
        }
        for l in out_of(view, &c.id, names::link::DEPENDS_ON)? {
            if l.to != c.id
                && view.record(names::record::COMPONENT, &l.to)?.is_some()
                && !stands.is_withdrawn(&l.to)?
            {
                couplings.insert(pair(&c.id, &l.to));
            }
        }
    }
    Ok((couplings, declared))
}

impl Check for UndeclaredSeams {
    fn name(&self) -> &'static str {
        "undeclared_seams"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::UndeclaredSeam]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let view = reading.view;
        let (couplings, declared) = seam_sets(Stands::of(view, Some(reading.views)))?;
        if couplings.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        let undeclared: Vec<(String, String)> = couplings.difference(&declared).cloned().collect();
        if undeclared.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        let mut affected: Vec<String> = Vec::new();
        for (a, b) in &undeclared {
            for id in [a, b] {
                if !affected.contains(id) {
                    affected.push(id.clone());
                }
            }
        }
        affected.sort();
        let n = undeclared.len();
        let named: Vec<String> = undeclared
            .iter()
            .map(|(a, b)| {
                format!(
                    "{} ↔ {}",
                    component_label(view, a),
                    component_label(view, b)
                )
            })
            .collect();
        let sample = if n > SHOWN {
            format!("{}, and {} more", named[..SHOWN].join("; "), n - SHOWN)
        } else {
            named.join("; ")
        };
        Ok(Ran::Findings(vec![Finding::new(
            FindingName::UndeclaredSeam,
            Scope::Project,
            0.45,
            format!("{n} pair(s) of parts depend on each other with no contract written down"),
            format!(
                "{sample} — each of these pairs is coupled in the design, and nothing records what passes between \
                 them. What is the contract on each: what crosses the boundary, in which direction, over what? \
                 Record it with add_interface plus the `draw_edges` items `provides` and `consumes`, or acknowledge \
                 that these boundaries are held somewhere other than the design.",
            ),
            affected,
            2,
            format!(
                "Component pairs with a DEPENDS_ON edge and no Interface carrying BOTH a PROVIDES and a CONSUMES \
                 between them ({n} of {} coupling(s)): {}.",
                couplings.len(),
                undeclared
                    .iter()
                    .map(|(a, b)| format!("{a} ↔ {b}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )]))
    }
}
