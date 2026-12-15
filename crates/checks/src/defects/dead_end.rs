//! A dead end: a Component the design network links to nothing. An assembly, a Component that contains another, is
//! left alone: containment is not one of the network's links, and an assembly speaks through its parts. No
//! mechanical repair: a part linked to nothing may stand alone.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`detect_structural_defects`, its dead-end rule), with its words.

use graph::Reader as _;
use schema::names;

use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::common::out_of;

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
        let net = reading.views.network(view)?;
        let mut found = Vec::new();
        for i in 0..net.len() {
            if net.record_type(i) != names::record::COMPONENT || !net.neighbours(i).is_empty() {
                continue;
            }
            let id = net.id(i);
            let mut is_an_assembly = false;
            for l in out_of(view, id, names::link::CONTAINS)? {
                if view.record(names::record::COMPONENT, &l.to)?.is_some() {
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
                format!("component '{id}' is not connected to anything"),
                None,
                Some(REPAIR.to_string()),
                vec![id.to_string()],
            ));
        }
        Ok(found)
    }
}
