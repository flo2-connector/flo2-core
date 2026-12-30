//! Whether a thing that was planned is delivered, handed on to a module above that asks it: `planning`, for the items of
//! an increment.
//!
//! The one reading of delivery is `gaps/deliveries.rs`, which every report and check here asks. What it keeps while it
//! reads, and the evaluator behind it, are this module's own, so another module is handed the trait [`ReadsDelivery`]:
//! what it may ask, each answered by the reading that stands. Nothing is worked out here.

use graph::{Reader, Record};
use views::Kept;

use crate::check::ChecksError;
use crate::gaps::common::{is_concluded, is_parked};
use crate::gaps::decision_overtaken_by_promotion::promotion_has_landed;
use crate::gaps::deliveries::Deliveries;
use crate::gaps::delivery::Standing;
use crate::gaps::planned::whether_built;

pub use crate::gaps::delivery::SPLIT_DEPTH;
pub use crate::gaps::stands::NotWanted;

/// How a requirement stands, by what its links and the steps that conclude it say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reads {
    /// Delivered, by these: functions, steps, or the requirements it was split into; in order of id.
    Delivered(Vec<String>),
    /// Not delivered, and it would be if what does not say how much it covers were all of it.
    NotSaid,
    /// Not delivered: what is built and checked for it covers a part of it.
    InPart,
    /// Withdrawn by an accepted decision, or marked `dropped`.
    NotWanted,
    /// Not delivered.
    Not,
}

/// What another module may ask of the reading of delivery. Every ask is about one record, by its id.
pub trait ReadsDelivery {
    /// Whether an accepted decision has withdrawn the record.
    fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError>;

    /// Why the requirement is wanted by nobody; none while it is wanted.
    fn not_wanted(&self, id: &str) -> Result<Option<NotWanted>, ChecksError>;

    /// Why an item of this type is wanted by nobody: any may be withdrawn, and only a requirement dropped.
    fn item_not_wanted(&self, item_type: &str, id: &str) -> Result<Option<NotWanted>, ChecksError>;

    /// How the requirement stands.
    fn standing(&self, id: &str) -> Result<Reads, ChecksError>;

    /// Whether the requirement, which reads delivered by `by`, rests on a passing check that says what it did not show.
    fn rests_on_less(&self, id: &str, by: &[String]) -> Result<bool, ChecksError>;

    /// The requirements this one was split into that stand, in order of id.
    fn pieces_that_stand(&self, id: &str) -> Result<Vec<String>, ChecksError>;

    /// Whether the function is built, by a file that stands or by the parts it is allocated to.
    fn is_built(&self, function: &str) -> Result<bool, ChecksError>;

    /// Whether a passing check that stands covers the function, or a part it is allocated to.
    fn is_checked_somewhere(&self, function: &str) -> Result<bool, ChecksError>;

    /// Whether it is to be asked if the function, marked `planned`, is built.
    fn is_asked_whether_built(&self, function: &str) -> Result<bool, ChecksError>;

    /// The functions behind the requirement that are to be asked about so, in order of id.
    fn to_ask_whether_built(&self, id: &str) -> Result<Vec<String>, ChecksError>;

    /// Whether the requirement would read delivered were a function that is asked about so built; read to `depth` splits
    /// down.
    fn waits_on_whether_built(&self, id: &str, depth: usize) -> Result<bool, ChecksError>;

    /// Whether an accepted decision parks the record.
    fn is_parked(&self, id: &str) -> Result<bool, ChecksError>;

    /// Whether a step of reasoning that stands concludes the record.
    fn is_concluded(&self, id: &str) -> Result<bool, ChecksError>;

    /// Whether the record, which an idea became, has landed: it has arrived, or it is a requirement accepted.
    fn has_landed(&self, record: &Record) -> Result<bool, ChecksError>;

    /// How many of the records a link of the type runs to from `id` stand.
    fn how_many_stand_out(&self, id: &str, link_type: &str) -> Result<usize, ChecksError>;

    /// How many of the records a link of the type runs from into `id` stand.
    fn how_many_stand_in(&self, id: &str, link_type: &str) -> Result<usize, ChecksError>;
}

/// The reading of delivery over `view`. A batch, and a reading held to a few stored items, hand in nothing kept: what
/// withdraws a record is then read from the record's own links.
pub fn delivery<'a>(
    view: &'a dyn Reader,
    kept: Option<&'a dyn Kept>,
) -> Box<dyn ReadsDelivery + 'a> {
    Box::new(HandedOn {
        view,
        deliveries: Deliveries::of(view, kept),
    })
}

struct HandedOn<'a> {
    view: &'a dyn Reader,
    deliveries: Deliveries<'a>,
}

impl ReadsDelivery for HandedOn<'_> {
    fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        self.deliveries.is_withdrawn(id)
    }

    fn not_wanted(&self, id: &str) -> Result<Option<NotWanted>, ChecksError> {
        self.deliveries.not_wanted(id)
    }

    fn item_not_wanted(&self, item_type: &str, id: &str) -> Result<Option<NotWanted>, ChecksError> {
        self.deliveries.item_not_wanted(item_type, id)
    }

    fn standing(&self, id: &str) -> Result<Reads, ChecksError> {
        Ok(match self.deliveries.standing(id)? {
            Standing::Delivered(by) => Reads::Delivered(by),
            Standing::NotSaid(_) => Reads::NotSaid,
            Standing::InPart(_) => Reads::InPart,
            Standing::NotWanted(_) => Reads::NotWanted,
            Standing::Not => Reads::Not,
        })
    }

    fn rests_on_less(&self, id: &str, by: &[String]) -> Result<bool, ChecksError> {
        Ok(!self.deliveries.rests_on(id, by)?.is_empty())
    }

    fn pieces_that_stand(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        Ok(self.deliveries.pieces(id)?.stand)
    }

    fn is_built(&self, function: &str) -> Result<bool, ChecksError> {
        self.deliveries.stands().is_built(function)
    }

    fn is_checked_somewhere(&self, function: &str) -> Result<bool, ChecksError> {
        self.deliveries.stands().is_checked_somewhere(function)
    }

    fn is_asked_whether_built(&self, function: &str) -> Result<bool, ChecksError> {
        Ok(whether_built(self.deliveries.stands(), function)?.is_some())
    }

    fn to_ask_whether_built(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        self.deliveries.to_ask_whether_built(id)
    }

    fn waits_on_whether_built(&self, id: &str, depth: usize) -> Result<bool, ChecksError> {
        self.deliveries.waits_on_whether_built(id, depth)
    }

    fn is_parked(&self, id: &str) -> Result<bool, ChecksError> {
        is_parked(self.view, id)
    }

    fn is_concluded(&self, id: &str) -> Result<bool, ChecksError> {
        is_concluded(self.view, id)
    }

    fn has_landed(&self, record: &Record) -> Result<bool, ChecksError> {
        promotion_has_landed(&self.deliveries, &record.record_type, record)
    }

    fn how_many_stand_out(&self, id: &str, link_type: &str) -> Result<usize, ChecksError> {
        Ok(self
            .deliveries
            .stands()
            .near_ends(id, link_type)?
            .stand
            .len())
    }

    fn how_many_stand_in(&self, id: &str, link_type: &str) -> Result<usize, ChecksError> {
        Ok(self
            .deliveries
            .stands()
            .far_ends(id, link_type)?
            .stand
            .len())
    }
}
