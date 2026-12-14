//! `checks`: The reports that read a whole design, one check per unit.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use. Interface 6 says what a
//! check takes and returns; detailed design 7 says how this crate keeps it.

pub mod check;
pub mod communities;
pub mod defects;
pub mod finding;
pub mod gaps;
pub mod names;
pub mod not_computed;
pub mod reports;
pub mod run;
pub mod shared;
pub mod size;

pub use check::{Check, ChecksError, Ran, Reading};
pub use defects::{Defect, DefectCheck, FoundDefects, run_defects};
pub use finding::{Finding, Scope};
pub use names::FindingName;
pub use not_computed::NotComputed;
pub use run::{Acknowledgement, Found, SetApart, Until, run_checks, set_acknowledged_apart};
pub use shared::{Population, Shared, SharedResult};
pub use size::{FindingList, cut_to_size};
