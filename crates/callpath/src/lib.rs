//! `callpath`: The steps around every call, as an ordered list of separate stages.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use.

pub mod session;

pub mod clean;
pub mod listing;
pub mod opening;
pub mod receipt;
pub mod reply;
pub mod stages;

pub use stages::{
    OpenDesign, Program, Ready, Stage, StepFour, Trace, VERSION, key_spaces, put_together,
};
