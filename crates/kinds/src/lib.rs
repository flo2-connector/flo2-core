//! `kinds`: Everything particular to one kind of record or link, one unit per kind.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use.

pub mod artifact;
pub mod common;
pub mod decision;
pub mod requirement;
pub mod typed_links;

pub use common::definitions::{search_definitions, settle_definitions, view_definitions};
