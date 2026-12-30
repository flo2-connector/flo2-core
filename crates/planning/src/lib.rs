//! `planning`: Everything about increments: planning one with its steps and what each needs first, closing one that will
//! not be finished, which one is current and what is next in it, what is done, what a close must answer for, what a moment was planned to hold and what came of it, which open increments a change
//! touches or reaches, and what is accepted and held by none, and what work that is moved sooner needs first.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use. Interface 18 says what it
//! offers; detailed design 15 says how this crate keeps it. Durations, dates and people are not in it.

pub mod arrival;
mod as_it_runs;
mod below;
pub mod close;
pub mod increment;
pub mod leaving;
mod needs;
pub mod now;
pub mod open_increments;
pub mod plan;
pub mod reached;
mod reads;
pub mod sooner;
pub mod step;
pub mod unscheduled;

pub use as_it_runs::AsItRuns;
pub use below::Below;
