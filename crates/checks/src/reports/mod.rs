//! The reports (detailed design 7, section 2): each reads the view, as reflow2's has it. Build 5 brings them over in
//! parts, starting with `propagate_from`'s walk, which `detect_gaps`' region is, then `open_questions`,
//! `unclaimed_findings` and `what_next`, then `loop_status`.

pub mod gaps;
pub mod loop_status;
pub mod propagate;
pub mod questions;
pub mod unclaimed;
pub mod what_next;
