//! The gap checks (detailed design 7, choice C1): 48 of reflow2 0.105.0's 51 detecting functions, one unit each, in
//! reflow2's order. The three about lines of reasoning need the evaluator and do not come over (decided 2026-12-03).
//! They are brought over in parts; [`ALL`] lists those here so far, in reflow2's order.

pub mod phase_coverage;

use crate::check::Check;

/// The gap checks brought over so far, in the order reflow2's `all_gaps` runs them.
pub static ALL: &[&dyn Check] = &[&phase_coverage::PhaseCoverage];
