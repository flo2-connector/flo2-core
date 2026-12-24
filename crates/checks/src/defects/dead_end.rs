//! A dead end: a Component the design network links to nothing. An assembly, a Component that contains another, is
//! left alone: containment is not one of the network's links, and an assembly speaks through its parts. No
//! mechanical repair: a part linked to nothing may stand alone.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`detect_structural_defects`, its dead-end rule), with its words.

use schema::names;

use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::stands::Stands;

/// The dead-end check.
#[derive(Debug)]
pub(crate) struct DeadEnd;

const REPAIR: &str = "No mechanical repair. Wiring this component to something \
                      would invent a coupling; whether it is genuinely standalone \
                      or was left unwired by mistake is a judgement.";

impl DefectCheck for DeadEnd {
    fn name(&self) -> &'static str {
        "dead_end"
    }

    fn category(&self) -> Category {
        Category::DeadEnd
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let view = reading.view;
        let stands = Stands::of(view, Some(reading.views));
        let net = reading.views.network()?;
        let mut found = Vec::new();
        for i in 0..net.len() {
            let id = net.id(i);
            if net.record_type(i) != names::record::COMPONENT || stands.is_withdrawn(id)? {
                continue;
            }
            // What nobody wants any more connects a part to nothing (the owner's word of 2026-12-23).
            let mut gone = 0;
            for &n in net.neighbours(i) {
                if stands.not_wanted(net.id(n))?.is_none() {
                    break;
                }
                gone += 1;
            }
            if gone < net.neighbours(i).len() {
                continue;
            }
            let mut is_an_assembly = false;
            for child in stands.near_ends(id, names::link::CONTAINS)?.stand {
                if view.record(names::record::COMPONENT, &child)?.is_some() {
                    is_an_assembly = true;
                    break;
                }
            }
            if is_an_assembly {
                continue;
            }
            found.push(Defect::new(
                Category::DeadEnd,
                Severity::Warning,
                match gone {
                    0 => format!("component '{id}' is not connected to anything"),
                    n => format!(
                        "component '{id}' is not connected to anything that stands ({n} withdrawn or dropped)"
                    ),
                },
                None,
                Some(REPAIR.to_string()),
                vec![id.to_string()],
            ));
        }
        Ok(found)
    }
}
