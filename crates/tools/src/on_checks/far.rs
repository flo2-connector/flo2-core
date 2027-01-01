//! What an open design is asked for another that rests on it, and which references it rests on itself: `checks`' readings,
//! asked with the results kept for the design (interface 8, section 3). And what it says of the designs it pins, and what
//! it holds already of what was written in another.

use std::collections::BTreeMap;
use std::sync::Arc;

use checks::far::{FarReading, Reference};
use checks::reports::drawn::Drawn;
use checks::reports::loop_status::LoopStatusError;
use checks::reports::open_now::OpenNow;
use checks::{ChecksError, Until};
use graph::{Beside, GraphError, Reader, StopSignal};
use hub::far::AnswersForOthers;
use hub::place::{SaysOfOthers, Stands};
use hub::twice::HoldsAlike;
use kinds::common::held_elsewhere::{HeldAlike, Written};
use kinds::common::pin::Pin;
use views::Results as _;

use crate::assemble::Assembled;
use crate::below::Below;
use crate::served::Opened as _;

/// Every reference to another design's record the design keeps, as `kinds` reads them.
pub(super) fn every_reference<B: Below>(view: &dyn Reader) -> Result<Vec<Reference>, GraphError> {
    let kept = B::kept_references(view)?.into_iter();
    let read = kept.map(|(id, design, record)| Reference { id, design, record });
    Ok(read.collect())
}

impl<B: Below> AnswersForOthers for Assembled<B> {
    type View = B::View;

    fn view(&self, stop: StopSignal, beside: Option<Beside>) -> B::View {
        self.seen(stop, beside)
    }

    fn references(&self, view: &Self::View) -> Result<Arc<Vec<Reference>>, ChecksError> {
        B::reasoning_references(view, &*self.views().kept_of(view), every_reference::<B>)
    }

    fn stands_for(
        &self,
        view: &Self::View,
        id: &str,
    ) -> Result<Option<(String, String)>, GraphError> {
        B::reference_target(view, id)
    }

    fn read_for_another(
        &self,
        view: &Self::View,
        records: &[String],
    ) -> Result<Vec<FarReading>, ChecksError> {
        B::read_for_another(view, &*self.views().kept_of(view), &self.id(), records)
    }
}

impl<B: Below> SaysOfOthers for Assembled<B> {
    fn called(&self) -> String {
        B::identity(self.design()).name
    }

    fn pins_of(&self, view: &Self::View) -> Result<Vec<Pin>, GraphError> {
        B::pins(view)
    }

    fn records(&self, view: &Self::View) -> Result<BTreeMap<String, String>, ChecksError> {
        B::records(view)
    }

    fn accepted(&self, view: &Self::View, id: &str) -> Result<bool, ChecksError> {
        Ok(B::acknowledgement(view, id)?.is_some())
    }

    fn open_now(&self, view: &Self::View) -> Result<OpenNow, ChecksError> {
        B::open_now(view, &*self.views().kept_of(view), None, Until::none())
    }

    fn stands(&self, view: &Self::View, until: Until) -> Result<Stands, ChecksError> {
        let kept = self.views().kept_of(view);
        // What is open first: it is the most asked for, and the rest says itself what it had no time for.
        let open = B::open_now(view, &*kept, None, until)?;
        let owed = match B::loop_status_for(view, &*kept, None, until) {
            Ok(owed) => owed,
            Err(LoopStatusError::Checks(why)) => return Err(why),
            Err(LoopStatusError::NoSuchContributor(_)) => return Err(ChecksError::Stopped),
        };
        Ok(Stands {
            open,
            unproven_capabilities: owed.unproven_capabilities,
            unsurfaced_gaps: owed.unsurfaced_gaps,
            structural_defects: owed.structural_defects,
        })
    }

    fn drawn(&self, view: &Self::View) -> Result<Drawn, ChecksError> {
        B::drawn(view, &*self.views().kept_of(view))
    }
}

impl<B: Below> HoldsAlike for Assembled<B> {
    fn held_alike(
        &self,
        view: &Self::View,
        from: &str,
        written: &[Written],
    ) -> Result<Vec<HeldAlike>, String> {
        B::held_alike(view, self.search(), &self.id(), from, written)
    }
}
