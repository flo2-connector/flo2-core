//! `tools`: One handler per tool, and the tool list.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use.
//!
//! What it asks of the modules below is one trait (`below.rs`), answered with the real ones in one file (`as_it_runs.rs`);
//! every tool is written over the trait.

pub mod list;

pub mod answer;
pub mod arguments;
mod as_it_runs;
pub mod as_read;
pub mod assemble;
mod beliefs;
pub mod below;
mod carriers;
mod cause_stated;
mod causes_not_looked_for;
mod delivery_standing;
mod designs_tied;
pub mod exported;
mod exported_file;
mod find_tools;
pub mod held_elsewhere;
pub mod hints;
pub mod increment;
pub mod left_unanswered;
mod lessons;
pub mod link_tools;
pub mod links;
mod looked;
pub mod may_belong_lower;
mod named_in_text;
mod not_said_of_requirements;
pub mod now_refuted;
mod numbers_with_no_origin;
pub mod on_checks;
pub mod on_exchange;
pub mod on_graph;
pub mod on_hub;
pub mod on_kinds;
pub mod on_links;
#[cfg(feature = "planning")]
mod on_planning;
#[cfg(not(feature = "planning"))]
#[path = "without_planning.rs"]
mod on_planning;
pub mod on_reconcile;
#[cfg(feature = "sysml")]
mod on_sysml;
#[cfg(not(feature = "sysml"))]
#[path = "without_sysml.rs"]
mod on_sysml;
pub mod on_the_rest;
mod one_box;
mod open_now;
pub mod opening;
pub mod record;
mod rests_on;
mod risks;
pub mod served;
pub mod skill_offers;
mod stands_to_others;
mod unanswered;
pub mod unknown_tool;
mod what_checks_show;
mod who_acted;
pub mod with_no_module;
mod work_elsewhere;
pub mod worked_out;
mod works_within;
pub mod writers;

pub use as_it_runs::{AsItRuns, key_spaces, look_first, put_together, served_tool, served_tools};
