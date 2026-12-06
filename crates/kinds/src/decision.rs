//! The decision unit's read mark (detailed design 6, section 2): whether an accepted decision has
//! withdrawn a record.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/detect.rs` (`is_discontinued`,
//! `discontinued_ids`): a record is discontinued when an ACCEPTED Decision OBSOLETES it. The unit hands
//! that definition to `views` as data (choice V1), and `views` keeps the withdrawn set current. Build 1
//! reads the mark for one record, as `get_node` does; the decision unit's writes come with build 4.

use graph::View;
use views::{Views, ViewsError, Withdrawn};

/// The record type of a decision.
pub const DECISION: &str = "Decision";

/// The link an accepted decision withdraws a record with.
pub const OBSOLETES: &str = "OBSOLETES";

/// What withdraws a record, handed to `views` when a design is put together.
pub fn withdrawn_definition() -> Withdrawn {
    Withdrawn {
        by_type: DECISION.into(),
        property: "status".into(),
        value: "accepted".into(),
        link_type: OBSOLETES.into(),
    }
}

/// Whether an accepted decision has withdrawn the record `id`, as of `view`'s commit.
pub fn discontinued(views: &Views, view: &View, id: &str) -> Result<bool, ViewsError> {
    views.is_withdrawn(view, id)
}
