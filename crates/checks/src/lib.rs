//! `checks`: The reports that read a whole design, one check per unit.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use. Interface 6 says what a
//! check takes and returns; detailed design 7 says how this crate keeps it.

mod check;
mod communities;
pub mod defects;
pub mod delivered;
pub mod far;
mod finding;
pub mod gaps;
mod looked;
mod names;
mod not_computed;
mod not_there;
pub mod plans;
mod reads;
mod reasoning;
pub mod reports;
mod run;
mod shared;
mod shown;
mod size;

pub use check::{Check, ChecksError, Ran, Reading};
pub use finding::{
    Finding, Scope, belongs_here_id, belongs_to_nothing_id, is_an_acknowledgement,
    meant_to_be_in_id, no_part_is_it_id, one_box_is_right_id,
};
pub use looked::WhetherLooked;
pub use names::FindingName;
pub use not_computed::NotComputed;
pub use reasoning::REASONING_SAID_OTHERWISE;
pub use run::{
    Acknowledgement, Found, SetApart, Until, acknowledgement, run_checks, set_acknowledged_apart,
};
pub use shared::{Population, Shared, SharedResult, is_a_statement, takes_part_in_reasoning};
pub use shown::{cut_name, name_as_shown};
pub use size::{DEFAULT_REPLY_BUDGET_CHARS, FindingList, NARROW_WITH_SCOPE, cut_to_size};
