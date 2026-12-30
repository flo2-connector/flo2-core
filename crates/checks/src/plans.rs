//! What three reports here say of a design's increments, asked of whoever reads them: `loop_status`, `graph_report` and
//! what is open now. The module `planning` answers it. The shapes of the answers are these reports' own
//! ([`OpenIncrements`], and the parts of [`crate::reports::open_now::OpenNow`]), so a report reads the same whoever
//! answers. Two shapes more are here because `hub`, which carries a change from one design into another, holds them and
//! may not use `planning`: [`Open`] and [`IncrementsReached`].

use graph::Reader;
use views::Kept;

use crate::reports::loop_status::OpenIncrements;
use crate::reports::open_now::{AtWork, Listed, Moved};
use crate::{ChecksError, Until};

/// One open increment: its id, and its name as `loop_status` shows it where it lists the open increments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The increment's id.
    pub epoch_id: String,
    /// Its name, cut as `loop_status` cuts it; empty when it has none.
    pub name: String,
    /// Whether the name was cut.
    pub name_cut: bool,
}

/// The open increments a walk's radius reaches, with what they were worked out from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncrementsReached {
    /// The open increments the radius reaches, in order of id.
    pub reached: Vec<Open>,
    /// How many records the radius holds: each seed that a record holds and each record the walk reached, each
    /// once.
    pub records_in_radius: usize,
}

/// The open increments as they stand now, for [`crate::reports::open_now::open_now`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IncrementsNow {
    /// The one being worked on.
    pub at_work: Option<AtWork>,
    /// The one that moved last, when it is another than that one.
    pub moved_last: Option<Moved>,
    /// Those with every step done.
    pub to_close: Listed,
    /// When each of the others that was begun last moved, in any order.
    pub moved: Vec<Moved>,
}

/// Who reads the increments of a design.
pub trait ReadsPlans {
    /// Every open increment, oldest first, none cut from the list.
    fn open_increments(
        &self,
        view: &dyn Reader,
        kept: &dyn Kept,
    ) -> Result<OpenIncrements, ChecksError>;

    /// The open increments as they stand now. `held` is the increment the session said it works on, if it holds one.
    /// Stopped when `until` is past, since a part of the answer would read as the whole.
    fn increments_now(
        &self,
        view: &dyn Reader,
        kept: &dyn Kept,
        held: Option<&str>,
        until: Until,
    ) -> Result<IncrementsNow, ChecksError>;
}
