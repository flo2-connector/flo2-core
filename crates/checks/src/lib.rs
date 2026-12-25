//! `checks`: The reports that read a whole design, one check per unit.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use. Interface 6 says what a
//! check takes and returns; detailed design 7 says how this crate keeps it.

mod check;
mod communities;
pub mod defects;
mod finding;
pub mod gaps;
mod names;
mod not_computed;
// Nothing asks it yet: the reports, the gaps and the record page do from the next steps of its plan on. Without this one
// line every item of it, and what it alone uses of the others, would be named as dead.
#[allow(dead_code)]
mod reasoning;
pub mod reports;
mod run;
mod shared;
mod size;

pub use check::{Check, ChecksError, Ran, Reading};
pub use finding::{Finding, Scope};
pub use names::FindingName;
pub use not_computed::NotComputed;
pub use run::{Acknowledgement, Found, SetApart, Until, run_checks, set_acknowledged_apart};
pub use shared::{Population, Shared, SharedResult, is_a_statement, takes_part_in_reasoning};
pub use size::{DEFAULT_REPLY_BUDGET_CHARS, FindingList, NARROW_WITH_SCOPE, cut_to_size};
