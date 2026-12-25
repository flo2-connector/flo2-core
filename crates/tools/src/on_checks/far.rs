//! What an open design is asked for another that rests on it, and which references it rests on itself: `checks`' readings,
//! asked with the results kept for the design (interface 8, section 3).

use std::sync::Arc;

use checks::ChecksError;
use checks::far::{FarReading, Reference};
use graph::{GraphError, Reader};
use hub::far::AnswersForOthers;
use kinds::common::design_reference::kept_references;

use crate::assemble::Assembled;

/// Every reference to another design's record the design keeps, as `kinds` reads them.
fn every_reference(view: &dyn Reader) -> Result<Vec<Reference>, GraphError> {
    let kept = kept_references(view)?.into_iter();
    let read = kept.map(|(id, design, record)| Reference { id, design, record });
    Ok(read.collect())
}

impl AnswersForOthers for Assembled {
    fn view(&self) -> graph::View {
        self.design().view()
    }

    fn references(&self, view: &graph::View) -> Result<Arc<Vec<Reference>>, ChecksError> {
        checks::far::references(view, &self.views().of(view), every_reference)
    }

    fn read_for_another(
        &self,
        view: &graph::View,
        records: &[String],
    ) -> Result<Vec<FarReading>, ChecksError> {
        checks::far::read_for_another(view, &self.views().of(view), &self.id(), records)
    }
}
