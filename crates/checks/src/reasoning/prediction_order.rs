//! Which came first, a prediction or the result that tests it: read from the times the design itself recorded, and said
//! beside the reading it leaves untouched.
//!
//! A result tests a prediction where a step takes both up as premises, which is support, or where the result contradicts a
//! claim. The only times read are the stamps of the two records. A date a caller typed is never one, and a time that came
//! in with an import, or was never recorded, is said and not compared.
//!
//! Drawn from reflow2 0.105.0's `prediction_order.rs`, with its words but for the program's name. What differs is the second
//! named difference of this unit: what an accepted decision has withdrawn tests nothing, and nothing tests it.

use std::collections::BTreeSet;

use graph::{StampOrigin, Stamps};
use schema::names::{link, record};

use super::links::Reasoning;
use super::says;
use super::words::ours;
use crate::check::ChecksError;

/// What the id of a release's own snapshot of the design's statuses begins with: it keeps no record's wording.
const STATUSES_OF_A_RELEASE: &str = "snap:release-status:";

/// How a prediction stands in time against the result that tests it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Order {
    /// Its wording as it stands was recorded before the result.
    StatedBeforeTheResult,
    StatedAfterTheResult,
    /// Recorded before the result, and changed after it.
    RevisedAfterTheResult,
    /// Changed after the result, and when it was first stated is not recorded here.
    ChangedAfterTheResult,
    #[serde(rename = "order_not_recorded")]
    NotRecorded,
    ImportedNotRecordedHere,
}

/// One prediction beside one result that tests it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub(crate) struct OrderReading {
    pub prediction: String,
    pub result: String,
    /// `supports` or `contests`.
    pub bears: &'static str,
    /// The step that weighs them, for a result that supports.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    pub order: Order,
    pub reads: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prediction_stated_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prediction_changed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_recorded_at: Option<String>,
    /// The snapshot that keeps the wording the prediction had when the result was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earlier_wording_in: Option<String>,
}

/// Whether the record holds any time at all.
fn has_a_time(stamps: &Stamps) -> bool {
    stamps.created.is_some() || stamps.changed.is_some()
}

/// Whether the times were recorded here, as the design was written.
fn is_recorded_here(stamps: &Stamps) -> bool {
    stamps.origin == StampOrigin::Written && has_a_time(stamps)
}

/// The order of the two, and the sentence that says it.
pub(super) fn order(prediction: &Stamps, result: &Stamps) -> (Order, String) {
    if !(is_recorded_here(prediction) && is_recorded_here(result)) {
        let came_in = |s: &Stamps| !is_recorded_here(s) && has_a_time(s);
        return if came_in(prediction) || came_in(result) {
            (
                Order::ImportedNotRecordedHere,
                "the order is not read: a time it needs was recorded somewhere else (an import or a design copy \
                 carried it here), and this server cannot vouch for it"
                    .to_string(),
            )
        } else {
            (
                Order::NotRecorded,
                ours!(written_before_its_writes_were_stamped).to_string(),
            )
        };
    }
    let (Some(result_at), Some(changed)) =
        (result.created.as_deref(), prediction.changed.as_deref())
    else {
        return (
            Order::NotRecorded,
            "the order is not recorded: the result's recording was not stamped".to_string(),
        );
    };
    if changed < result_at {
        return (
            Order::StatedBeforeTheResult,
            format!(
                "stated before the result: its wording was recorded at {changed}, the result at {result_at}"
            ),
        );
    }
    match prediction.created.as_deref() {
        Some(created) if created < result_at => (
            Order::RevisedAfterTheResult,
            format!(
                "revised after the result: first stated at {created}, before the result ({result_at}), and its content \
                 changed at {changed}, after it"
            ),
        ),
        Some(created) => (
            Order::StatedAfterTheResult,
            format!(
                "stated after the result (post hoc): recorded at {created}, after the result ({result_at})"
            ),
        ),
        None => (
            Order::ChangedAfterTheResult,
            format!(
                "changed after the result: its content changed at {changed}, after the result ({result_at}); when it \
                 was first stated is not recorded here"
            ),
        ),
    }
}

impl Reasoning<'_> {
    /// Every prediction and the result that tests it: among the premises of `steps`, for results that support, and against
    /// `claims`, for results that contest. In order of the prediction and the result.
    pub(crate) fn prediction_order<'c>(
        &self,
        steps: &BTreeSet<String>,
        claims: impl IntoIterator<Item = &'c str>,
    ) -> Result<Vec<OrderReading>, ChecksError> {
        let mut out = Vec::new();
        for step in steps {
            let (mut results, mut predictions) = (Vec::new(), Vec::new());
            for premise in self.premises(step)? {
                if self.is_a_result(&premise.id)? {
                    results.push(premise.id);
                } else if self.get(record::REQUIREMENT, &premise.id)?.is_some()
                    && !self.counts_nowhere(&premise.id)?
                {
                    predictions.push(premise.id);
                }
            }
            for result in &results {
                for prediction in &predictions {
                    out.extend(self.read_order(prediction, result, "supports", Some(step))?);
                }
            }
        }
        for claim in claims {
            if self.counts_nowhere(claim)? {
                continue;
            }
            for l in self.into(claim, link::CONTRADICTS)? {
                if self.is_a_result(&l.from)? {
                    out.extend(self.read_order(claim, &l.from, "contests", None)?);
                }
            }
        }
        out.sort_by(|a, b| {
            (&a.prediction, &a.result, a.bears, &a.step).cmp(&(
                &b.prediction,
                &b.result,
                b.bears,
                &b.step,
            ))
        });
        out.dedup();
        Ok(out)
    }

    /// Whether the record is a piece of evidence that counts.
    fn is_a_result(&self, id: &str) -> Result<bool, ChecksError> {
        let is_evidence = self
            .held(id)?
            .is_some_and(|r| says::is_evidence(&r.properties));
        Ok(is_evidence && !self.counts_nowhere(id)?)
    }

    fn stamps(&self, id: &str) -> Result<Option<Stamps>, ChecksError> {
        Ok(match self.type_of(id)? {
            Some(of) => self.view.stamps(&of, id)?,
            None => None,
        })
    }

    fn read_order(
        &self,
        prediction: &str,
        result: &str,
        bears: &'static str,
        step: Option<&String>,
    ) -> Result<Option<OrderReading>, ChecksError> {
        let (Some(p), Some(r)) = (self.stamps(prediction)?, self.stamps(result)?) else {
            return Ok(None);
        };
        let (order, mut reads) = order(&p, &r);
        let mut earlier_wording_in = None;
        if matches!(
            order,
            Order::RevisedAfterTheResult | Order::ChangedAfterTheResult
        ) && let Some(result_at) = r.created.as_deref()
        {
            earlier_wording_in = self.wording_kept_since(prediction, result_at)?;
            reads.push_str(&match &earlier_wording_in {
                Some(kept_in) => format!(
                    "; the wording it had when the result was recorded is kept in {kept_in}"
                ),
                None => "; no snapshot this server recorded keeps the wording it had when the result was recorded"
                    .to_string(),
            });
        }
        let here = |of: &Stamps, time: &Option<String>| match is_recorded_here(of) {
            true => time.clone(),
            false => None,
        };
        Ok(Some(OrderReading {
            prediction: prediction.to_string(),
            result: result.to_string(),
            bears,
            step: step.cloned(),
            order,
            reads,
            prediction_stated_at: here(&p, &p.created),
            prediction_changed_at: here(&p, &p.changed),
            result_recorded_at: here(&r, &r.created),
            earlier_wording_in,
        }))
    }

    /// The earliest snapshot of the record made here at `at` or after it: a snapshot keeps the wording a change replaced.
    fn wording_kept_since(&self, id: &str, at: &str) -> Result<Option<String>, ChecksError> {
        let mut earliest: Option<(String, String)> = None;
        for l in self.out_of(id, link::HAS_SNAPSHOT)? {
            if l.to.starts_with(STATUSES_OF_A_RELEASE) {
                continue;
            }
            let Some(stamps) = self.view.stamps(record::SNAPSHOT, &l.to)? else {
                continue;
            };
            if !is_recorded_here(&stamps) {
                continue;
            }
            let Some(created) = stamps.created.filter(|created| created.as_str() >= at) else {
                continue;
            };
            if earliest.as_ref().is_none_or(|(first, _)| created < *first) {
                earliest = Some((created, l.to));
            }
        }
        Ok(earliest.map(|(_, id)| id))
    }
}
