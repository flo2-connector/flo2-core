//! The reports (detailed design 7, section 2): each reads the view, as reflow2's has it. Build 5 brings them over in
//! parts, starting with `propagate_from`'s walk, which `detect_gaps`' region is.

pub mod gaps;
pub mod propagate;
