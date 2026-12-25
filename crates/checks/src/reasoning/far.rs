//! A premise that stands for a record of another design: what it reads here by the reading the call was handed
//! ([`crate::far`]), and what a record of this design reads for a reference to it in another.
//!
//! Read there, it has its truth there, and what it holds only under there is carried as a citation nobody verified here.
//! One that is only supported there is evidence here too. One the other design no longer holds, or that could not be read,
//! is unknown and never holds.
//!
//! Drawn from reflow2 0.105.0's `far.rs` (`far_premise`, `read_for_another_design`, `NOT_REACHED_HERE`) and `inference.rs`
//! (`far_read`), with their words, but for the program's name.

use graph::Record;
use schema::names::record;

use super::lines::Condition;
use super::links::Reasoning;
use super::reading::Read;
use super::rules::Truth;
use super::words::ours;
use crate::check::ChecksError;
use crate::far::{FarReading, FarState, handed};

impl Reasoning<'_> {
    /// What a record that stands for one in another design reads; none for any other.
    pub(super) fn elsewhere(&self, of: &Record) -> Result<Option<Read>, ChecksError> {
        if of.record_type != record::RESOURCE {
            return Ok(None);
        }
        Ok(self.far_premise(&of.id)?.as_ref().map(as_it_reads_there))
    }

    /// The reading the reference has on this call: the one handed in, or that it could not be reached. None for an id that
    /// is no reference to another design.
    fn far_premise(&self, id: &str) -> Result<Option<FarReading>, ChecksError> {
        let Some((design, record)) = kinds::typed_links::reference_target(self.view, id)? else {
            return Ok(None);
        };
        let Some(readings) = handed(self.view) else {
            let why = ours!(no_other_design_is_reached).to_string();
            return Ok(Some(FarReading::unreachable(&design, &record, why)));
        };
        Ok(Some(readings.get(id).cloned().unwrap_or_else(|| {
            let why = format!(
                "unreachable: design {design} was not read on this call, so {record} there is unknown here, never \
                 read as holding"
            );
            FarReading::unreachable(&design, &record, why)
        })))
    }

    /// Whether the premise stands for a record of another design that is not proven there, so that no line resting on it is
    /// proven here.
    pub(super) fn is_unproven_elsewhere(&self, premise: &str) -> bool {
        handed(self.view)
            .and_then(|readings| readings.get(premise))
            .is_some_and(FarReading::leaves_unproven)
    }

    /// What the record reads in this design, `here`, for a reference to it in another.
    pub(crate) fn read_for_another(&self, here: &str, id: &str) -> Result<FarReading, ChecksError> {
        if self.type_of(id)?.is_none() {
            let why = format!(
                "stale: design {here} no longer holds {id}, so the reference names nothing there and is never read \
                 as holding. Link to what it became, or remove the link"
            );
            return Ok(FarReading {
                state: FarState::Stale,
                ..FarReading::unreachable(here, id, why)
            });
        }
        let read = self.truth(id)?;
        let proof = self.proof(id, &read)?;
        let line = read.lightest();
        let mut holds_only_if: Vec<String> = line
            .assumes
            .iter()
            .chain(&line.unverified)
            .map(|id| format!("{here}:{id}"))
            .collect();
        holds_only_if.sort();
        holds_only_if.dedup();
        Ok(FarReading {
            design: here.to_string(),
            record: id.to_string(),
            state: FarState::Read,
            truth: read.truth,
            proof_status: proof.map(|p| p.status.as_str()),
            holds_only_if,
            why: read.why,
        })
    }
}

/// The far record's reading, as a premise here takes it.
fn as_it_reads_there(far: &FarReading) -> Read {
    if far.state != FarState::Read {
        return Read::unknown(&far.why);
    }
    let holds = match far.truth {
        Truth::Holds => "holds",
        Truth::Fails => "fails",
        Truth::Unknown => "is unknown",
    };
    let proof = far
        .proof_status
        .map(|status| format!(" (its proof there: {status})"))
        .unwrap_or_default();
    let mut line = Condition {
        unverified: far.holds_only_if.iter().cloned().collect(),
        ..Condition::default()
    };
    if far.proof_status == Some("supported") {
        line.evidential
            .insert(format!("xref:{}:{}", far.design, far.record));
    }
    Read::one(
        far.truth,
        format!(
            "in design {}, where {} lives, it {holds}: {}{proof}",
            far.design, far.record, far.why
        ),
        line,
    )
}
