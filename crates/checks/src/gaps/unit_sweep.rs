//! The units the design's numbers are in. Every constraint's limit, every contribution to one, and every boundary
//! quantity is swept: those that state no unit, the design that has not said what unit system it is done in, and,
//! once it has, those in a unit outside it. Units are compared by exact spelling, and nothing is converted.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_unit_sweep`), with its words and severities, except where they
//! point to a tool: reflow2's `constrains` is run here as a `draw_edges` item (interface 10, rule 7 and section 8).

use schema::names;
use std::collections::BTreeSet;

use graph::Value;

use super::common::{out_of, text};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The unit sweep.
#[derive(Debug)]
pub(crate) struct UnitSweep;

/// One number the sweep read: the record it belongs to, what it is, and its unit when one is stated.
struct Bearing {
    id: String,
    what: String,
    unit: Option<String>,
}

/// A unit as stated: text, trimmed, not empty.
fn clean(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// The records the bearings belong to, each once, in order.
fn ids_of(items: &[&Bearing]) -> Vec<String> {
    let set: BTreeSet<&str> = items.iter().map(|b| b.id.as_str()).collect();
    set.into_iter().map(str::to_string).collect()
}

impl Check for UnitSweep {
    fn name(&self) -> &'static str {
        "unit_sweep"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::QuantityWithoutUnit,
            FindingName::UnitSystemUndeclared,
            FindingName::UnitOutsideDeclaredSystem,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let stands = Stands::of(view, Some(views));
        let mut bearings: Vec<Bearing> = Vec::new();
        for c in live_records(view, views, names::record::CONSTRAINT)? {
            let has_limit = c.properties.get("limit").and_then(Value::as_f64).is_some();
            let unit = clean(c.properties.get("unit"));
            if has_limit || unit.is_some() {
                bearings.push(Bearing {
                    id: c.id.clone(),
                    what: format!("the limit of '{}'", c.id),
                    unit,
                });
            }
            for l in out_of(view, &c.id, names::link::CONSTRAINS)? {
                if stands.not_wanted(&l.to)?.is_some() {
                    continue;
                }
                let has = l
                    .properties
                    .get("contribution")
                    .and_then(Value::as_f64)
                    .is_some();
                let unit = clean(l.properties.get("unit"));
                if has || unit.is_some() {
                    bearings.push(Bearing {
                        id: l.to.clone(),
                        what: format!("the contribution of '{}' to '{}'", l.to, c.id),
                        unit,
                    });
                }
            }
        }
        for i in live_records(view, views, names::record::INTERFACE)? {
            let Some(Value::List(items)) = i.properties.get("units") else {
                continue;
            };
            for it in items {
                let Some(s) = it.as_str() else { continue };
                let s = s.trim();
                if s.is_empty() || s == "none" {
                    continue;
                }
                let (q, unit) = match s.split_once('=') {
                    Some((q, u)) => (
                        q.trim().to_string(),
                        Some(u.trim().to_string()).filter(|u| !u.is_empty()),
                    ),
                    None => (s.to_string(), None),
                };
                bearings.push(Bearing {
                    id: i.id.clone(),
                    what: format!("'{q}' on boundary '{}'", i.id),
                    unit,
                });
            }
        }
        if bearings.is_empty() {
            return Ok(Ran::Findings(Vec::new()));
        }
        let mut found = Vec::new();

        let unitless: Vec<&Bearing> = bearings.iter().filter(|b| b.unit.is_none()).collect();
        if !unitless.is_empty() {
            found.push(Finding::new(
                FindingName::QuantityWithoutUnit,
                Scope::Project,
                0.5,
                format!("{} quantity(ies) carry a number and no unit", unitless.len()),
                format!(
                    "A number nobody has said the unit of cannot be compared with anything, and a rollup that adds \
                     it is trusting a guess. Say what each is IN — add_constraint with `unit` for a limit, a \
                     `draw_edges` item `constrains` with `unit` for a contribution — rather than reading it off the \
                     quantity's name; a suffix convention is exactly the thing nobody compares. Missing: {}.",
                    unitless
                        .iter()
                        .map(|b| b.what.clone())
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
                ids_of(&unitless),
                2,
                format!(
                    "{} unit-bearing field(s) swept (Constraint.limit, CONSTRAINS.contribution, Interface.units); {} \
                     state no unit.",
                    bearings.len(),
                    unitless.len()
                ),
            ));
        }

        let mut system: Option<(Vec<String>, bool, BTreeSet<String>)> = None;
        for r in live_records(view, views, names::record::DESIGN_RULE)? {
            if text(&r.properties, "category") != Some("unit_system") {
                continue;
            }
            let enforced = r
                .properties
                .get("enforced")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let mut units = BTreeSet::new();
            if let Some(Value::List(items)) = r.properties.get("units") {
                for it in items {
                    if let Some(s) = it.as_str() {
                        let u = s.split_once('=').map_or(s, |(_, u)| u).trim();
                        if !u.is_empty() {
                            units.insert(u.to_string());
                        }
                    }
                }
            }
            if units.is_empty() {
                continue;
            }
            match &mut system {
                None => system = Some((vec![r.id.clone()], enforced, units)),
                Some((ids, e, set)) => {
                    ids.push(r.id.clone());
                    *e |= enforced;
                    set.extend(units);
                }
            }
        }
        let Some((rule_ids, enforced, declared)) = system else {
            found.push(Finding::new(
                FindingName::UnitSystemUndeclared,
                Scope::Project,
                0.45,
                format!(
                    "This design carries {} quantity(ies) and has not said what units it is done in",
                    bearings.len()
                ),
                "Declare the unit system as a rule the project follows — a DesignRule with `category: \
                 unit_system` and `units` naming the unit per quantity KIND (`mass=kg`, `length=mm`, `energy=eV`), \
                 because real designs are legitimately mixed — and say, as for any rule, whether breaking it stops \
                 the build. From then on every limit, contribution and boundary quantity is checked against it. The \
                 Mars Climate Orbiter's review board found the systems-engineering function not robust enough to \
                 catch a unit mismatch; this is that review, made mechanical. Never infer the system from the \
                 numbers already present.",
                Vec::new(),
                2,
                format!(
                    "{} unit-bearing field(s) in the design; 0 live DesignRule(s) of category `unit_system` carrying \
                     `units`.",
                    bearings.len()
                ),
            ));
            return Ok(Ran::Findings(found));
        };

        let outside: Vec<&Bearing> = bearings
            .iter()
            .filter(|b| b.unit.as_ref().is_some_and(|u| !declared.contains(u)))
            .collect();
        if outside.is_empty() {
            return Ok(Ran::Findings(found));
        }
        let mut affected = ids_of(&outside);
        affected.extend(rule_ids.iter().cloned());
        let offending: BTreeSet<String> = outside.iter().filter_map(|b| b.unit.clone()).collect();
        found.push(Finding::new(
            FindingName::UnitOutsideDeclaredSystem,
            Scope::Project,
            if enforced { 0.8 } else { 0.6 },
            format!(
                "{} quantity(ies) are in a unit outside the declared system: {}",
                outside.len(),
                offending.iter().cloned().collect::<Vec<_>>().join(", ")
            ),
            format!(
                "The design's unit system ({}) declares {}; these do not use it: {}. Either the number is in the \
                 wrong unit — convert it, and say so in its `basis` — or the system is incomplete and the kind \
                 belongs in the rule's `units`. Both are the person's call; flo2-core converts nothing, because a tool \
                 that converted units would be the thing that hid the mismatch. Units compare by exact spelling: \
                 two spellings of one unit are two answers until somebody says they are one.",
                rule_ids.join(", "),
                declared.iter().cloned().collect::<Vec<_>>().join(", "),
                outside
                    .iter()
                    .map(|b| format!("{} in `{}`", b.what, b.unit.clone().unwrap_or_default()))
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
            affected,
            2,
            format!(
                "{} unit-bearing field(s) swept; {} declared unit(s); {} outside; rule enforced: {}.",
                bearings.len(),
                declared.len(),
                outside.len(),
                enforced
            ),
        ));
        Ok(Ran::Findings(found))
    }
}
