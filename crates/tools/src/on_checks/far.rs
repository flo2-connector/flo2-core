//! What an open design is asked for another that rests on it, and which references it rests on itself: `checks`' readings,
//! asked with the results kept for the design (interface 8, section 3).

use std::sync::Arc;

use checks::ChecksError;
use checks::far::{FarReading, Reference};
use graph::{Beside, GraphError, Reader, StopSignal};
use hub::far::AnswersForOthers;
use kinds::common::design_reference::kept_references;
use kinds::typed_links::reference_target;
use views::Results as _;

use crate::assemble::Assembled;
use crate::below::Below;
use crate::served::Opened as _;

/// Every reference to another design's record the design keeps, as `kinds` reads them.
pub(super) fn every_reference(view: &dyn Reader) -> Result<Vec<Reference>, GraphError> {
    let kept = kept_references(view)?.into_iter();
    let read = kept.map(|(id, design, record)| Reference { id, design, record });
    Ok(read.collect())
}

impl<B: Below> AnswersForOthers for Assembled<B> {
    type View = B::View;

    fn view(&self, stop: StopSignal, beside: Option<Beside>) -> B::View {
        self.seen(stop, beside)
    }

    fn references(&self, view: &Self::View) -> Result<Arc<Vec<Reference>>, ChecksError> {
        checks::far::references(view, &*self.views().kept_of(view), every_reference)
    }

    fn stands_for(
        &self,
        view: &Self::View,
        id: &str,
    ) -> Result<Option<(String, String)>, GraphError> {
        reference_target(view, id)
    }

    fn read_for_another(
        &self,
        view: &Self::View,
        records: &[String],
    ) -> Result<Vec<FarReading>, ChecksError> {
        checks::far::read_for_another(view, &*self.views().kept_of(view), &self.id(), records)
    }
}
