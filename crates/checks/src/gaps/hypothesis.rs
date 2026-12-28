//! How the criteria locked when a statistical test's data were first attached read now. The criteria-changed check asks
//! for it, and the evaluator of a line of reasoning.
//!
//! Drawn from reflow2 0.105.0's `hypothesis.rs` (`ChangeWhen`, `criteria_changes`, `changes_to`), with its words. The
//! test's record and its lock are read as the write that records them reads them: both are `kinds`' own
//! (`kinds::verification::hypothesis_test`).

use graph::{Properties, Reader, Reason};
use kinds::verification::hypothesis_test::{CriteriaLock, HypothesisTest, LockedField};
use schema::names;

use super::common::{into, out_of, text};
use crate::check::ChecksError;

/// One criterion that differs from the lock.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CriterionChange {
    /// The record the criterion lives in: the test itself, or a record its lock names.
    pub criterion: String,
    /// The field.
    pub field: String,
    /// What it said when the data were attached.
    pub at_data: Option<String>,
    /// What it says now.
    pub now: Option<String>,
    /// The date the lock gives the data, when it gives one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached_at: Option<String>,
    /// The recorded changes to the record the criterion lives in, in order of id.
    pub changed_when: Vec<ChangeWhen>,
    /// The sentence saying so.
    pub says: String,
}

/// A recorded change to a criterion.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ChangeWhen {
    /// The record of the change.
    pub change_event: String,
    /// Its date, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detected_at: Option<String>,
    /// The epoch it was made in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epoch: Option<String>,
    /// Whether its date is the day of the data or later: none when either has no date.
    pub after_the_data: Option<bool>,
}

fn quoted(v: &Option<String>) -> String {
    match v {
        Some(s) => format!("“{s}”"),
        None => "nothing".to_string(),
    }
}

/// The recorded changes to a record, in order of their ids, each with its date and epoch when it has them and whether it
/// came on the day of the data or later.
fn changes_to(
    view: &dyn Reader,
    id: &str,
    attached_at: Option<&str>,
) -> Result<Vec<ChangeWhen>, ChecksError> {
    let day = |date: &str| date.chars().take(10).collect::<String>();
    let mut out = Vec::new();
    for l in into(view, id, names::link::CHANGED)? {
        let Some(ce) = view.record(names::record::CHANGE_EVENT, &l.from)? else {
            continue;
        };
        let detected_at = text(&ce.properties, "detected_at")
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let epochs = out_of(view, &l.from, names::link::AT_EPOCH)?;
        out.push(ChangeWhen {
            change_event: l.from,
            epoch: epochs.into_iter().next().map(|l| l.to),
            after_the_data: detected_at
                .as_deref()
                .zip(attached_at)
                .map(|(changed, attached)| day(changed) >= day(attached)),
            detected_at,
        });
    }
    out.sort_by(|a, b| a.change_event.cmp(&b.change_event));
    Ok(out)
}

/// Each criterion of test `id` that differs from its lock (reflow2's `criteria_changes`; the criteria not locked are
/// read apart, by the lock's own records). A test with no lock, or one that does not read as JSON, has none.
pub fn criteria_changes(
    view: &dyn Reader,
    id: &str,
    properties: &Properties,
) -> Result<Vec<CriterionChange>, ChecksError> {
    let Some(lock) = CriteriaLock::of(properties) else {
        return Ok(Vec::new());
    };
    let attached_at = lock.attached_at().map(str::to_string);
    let when = match &attached_at {
        Some(a) => format!("when its data were attached ({a})"),
        None => "when its data were attached (the attaching write gave no date)".to_string(),
    };
    let mut changes = Vec::new();
    // A record that is missing or refused has no criteria to compare.
    if let Some(Ok(test)) = HypothesisTest::of(properties)
        && lock.holds_its_own()
    {
        for (k, v_now) in test.own_criteria() {
            let v_then = lock.its_own(k);
            if v_then != v_now {
                changes.push(CriterionChange {
                    criterion: id.to_string(),
                    field: format!("hypothesis_test.{k}"),
                    says: format!(
                        "the test's {k} in its kept record was {} {when}, and the record attached now says {}: the \
                         test was run again under a changed criterion",
                        quoted(&v_then),
                        quoted(&v_now)
                    ),
                    at_data: v_then,
                    now: v_now,
                    attached_at: attached_at.clone(),
                    changed_when: Vec::new(),
                });
            }
        }
    }
    for LockedField {
        record_type,
        id: cid,
        field: f,
        said: then,
    } in lock.fields()
    {
        // reflow2 reads a record of a type it does not know as absent; this view refuses the type.
        let current = match view.record(&record_type, &cid) {
            Ok(r) => r,
            Err(e) => match e.reason() {
                Some(Reason::RecordTypeNotKnown(_) | Reason::BadId { .. }) => None,
                _ => return Err(e.into()),
            },
        };
        let now = current
            .as_ref()
            .and_then(|c| CriteriaLock::shown(c.properties.get(&f)));
        if then == now && current.is_some() {
            continue;
        }
        let changed_when = changes_to(view, &cid, attached_at.as_deref())?;
        let dated = if changed_when.is_empty() {
            " No ChangeEvent records when it changed: the design shows only that it differs from the lock."
                .to_string()
        } else {
            format!(
                " Changed by {}.",
                changed_when
                    .iter()
                    .map(|c| match &c.detected_at {
                        Some(d) => format!("{} ({d})", c.change_event),
                        None => format!("{} (undated)", c.change_event),
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let says = if current.is_none() {
            format!(
                "{cid}, a criterion of this test, said {} in `{f}` {when} and is gone now.{dated}",
                quoted(&then)
            )
        } else {
            format!(
                "{cid}'s `{f}` was {} {when} and is {} now: changed after the data.{dated}",
                quoted(&then),
                quoted(&now)
            )
        };
        changes.push(CriterionChange {
            criterion: cid,
            field: f,
            at_data: then,
            now,
            attached_at: attached_at.clone(),
            changed_when,
            says,
        });
    }
    Ok(changes)
}
