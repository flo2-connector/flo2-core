//! The reports (detailed design 7, section 2): each reads the view, as reflow2's has it. Build 5 brings them over in
//! parts, starting with `propagate_from`'s walk, which `detect_gaps`' region is, then `open_questions`,
//! `unclaimed_findings` and `what_next`, then `loop_status`, then `graph_report`, and last `choices_in_doubt` and
//! `repair_report`.

pub mod behind;
pub mod beliefs;
pub mod budgets;
pub mod causes_not_looked_for;
pub mod closure;
pub mod doubt;
pub mod drawn;
pub mod functions;
pub mod gaps;
pub mod graph_report;
pub mod lives_lower;
pub mod loop_status;
pub mod many_functions;
pub mod named_in_text;
pub mod not_said_of_requirements;
pub mod not_tied;
pub mod numbers_with_no_origin;
pub mod open_now;
pub mod propagate;
pub mod pull_requests;
pub mod questions;
pub mod reasoning;
pub mod reasoning_report;
pub mod repair;
pub mod rests_on;
pub mod risks;
pub mod said_of_delivery;
pub mod unclaimed;
pub mod what_checks_show;
pub mod what_next;
pub mod work_elsewhere;
pub mod works_within;
