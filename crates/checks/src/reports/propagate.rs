//! `propagate_from`: what a change to some records reaches (detailed design 7, section 3, "`propagate_from`").
//!
//! reflow2's walk: breadth first over each record's links, with reflow2's table of which link types carry a change
//! up, down, sideways or not at all ([`direction`]), its pruning rules, depth 5 unless asked, ranked by distance,
//! then whether a risk link was crossed, then the centrality measure from `views` (choice V5), then id ([`walk`]).
//! The design's pins say which other designs the change goes on into ([`pins`]); a walk into one is `hub`'s
//! (interface 8). The redo list is reflow2's second walk with no depth limit ([`redo`]), and one recorded change's
//! spread also reads the notes on links that still use words its records dropped ([`stale_wording`]).
//!
//! Which open increments the walk's radius reaches is flo2-core's own, a reading made from the walk's answer and no
//! part of the walk ([`increments`]).
//!
//! The fields that need the reasoning evaluator are not carried (decided 2026-12-03): the steps a change breaks,
//! objections returning, checks gone stale, rulings lost, reasons to exist and arguments lost, and equivalents
//! reached. The walk's own rules for a line of reasoning are carried, since they read links and nothing more.
//!
//! Drawn from reflow2 0.105.0: `crates/reflow2-core/src/propagate.rs`, `nodes.rs` (`ImpactDirection`,
//! `structural_rule`), `owed.rs` (the redo list), `edge_prose.rs`, `depends.rs` (`declared_dependencies`) and
//! `graph.rs` (`published_interfaces`, `node_type_index`, the adjacency's order).

pub(crate) mod direction;
pub(crate) mod increments;
pub(crate) mod pins;
pub(crate) mod radius;
pub(crate) mod redo;
pub(crate) mod stale_wording;
pub(crate) mod walk;

pub use direction::ImpactDirection;
pub use increments::{IncrementsReached, increments_reached};
pub use radius::{BlastRadius, Hop, ImpactedNode, Summary};
pub use redo::{RedoList, RedoRow};
pub use stale_wording::{EdgeProseReport, NO_PRIOR_STATE, StaleEdgeEvidence, stale_edge_evidence};
pub use walk::{
    Arriving, DEFAULT_DEPTH, change_seeds, propagate_arriving, propagate_from, reached,
};
