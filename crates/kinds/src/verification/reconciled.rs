//! What a comparison of a test run records on a check and on an earlier drift event (detailed design 6, the
//! verification unit; interface 13, section 2: "stamp a check as compared", "mark a drift event resolved").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/verify.rs` (`stamp_reconciled`, and the resolving write
//! inside `reconcile_verification`). The comparison itself is `reconcile`'s, which writes nothing and returns what
//! is to be recorded; the handler of `reconcile_verification` has these two functions write each item through the
//! batch (interface 17, rule 2). One difference, decided (interface 17, section 9): reflow2 writes the whole record
//! again with its other properties copied; here only the properties that move are changed, and the record ends the
//! same. A write that would change nothing is not made, so a pass made twice changes nothing of the design the
//! second time: its commit's list of changes is empty.
//!
//! Since 2026-12-17 a check the run passed or failed is also marked as having answered (increment "a change leaves
//! something owed", step 1): a time `graph` keeps beside the record, outside its properties, written on every
//! pass. So the second pass does commit, that time alone.

use graph::{Properties, Value, Writer};
use schema::names;

use crate::Refused;

/// The outcomes of a real run that are a verdict: the check ran. `skipped` and `blocked` say it did not.
const RAN: [&str; 2] = ["passed", "failed"];

/// Kept on a check whose run failed and that was then only skipped or blocked: it has not passed since. A property of flo2-core's
/// own, which the schema does not declare, since `last_reconciled_outcome` then says `skipped` and nothing else would tell this
/// check from one that passed in between. It goes with the next run that gives a verdict.
pub const NOT_PASSED_SINCE: &str = "not_passed_since_it_failed";

/// Whether the last run that gave the check a verdict failed. No later pass has been recorded then, whatever its `status` says.
pub fn failed_when_it_last_ran(check: &Properties) -> bool {
    check.get("last_reconciled_outcome").and_then(Value::as_str) == Some("failed")
        || check.get(NOT_PASSED_SINCE).and_then(Value::as_bool) == Some(true)
}

/// Stamp a check as compared with a real run (reflow2's `stamp_reconciled`): the outcome the run reported always;
/// the caller's time when one was given; and, for a failed run with a time, that time apart, where a later pass
/// does not clear it. The check's `status`, the design's claim, is not touched. Answers whether the check is there
/// to stamp. A check the run passed or failed is also marked as having answered, on every pass.
pub fn stamp_compared(
    batch: &mut dyn Writer,
    verification_id: &str,
    outcome: &str,
    at: Option<&str>,
) -> Result<bool, Refused> {
    let Some(check) = batch.record(names::record::VERIFICATION, verification_id)? else {
        return Ok(false);
    };
    let mut set = Properties::new();
    let mut stamp = |property: &str, value: &str| {
        if check.properties.get(property).and_then(Value::as_str) != Some(value) {
            set.insert(property.into(), Value::String(value.into()));
        }
    };
    stamp("last_reconciled_outcome", outcome);
    if let Some(at) = at {
        stamp("last_reconciled_at", at);
        if outcome == "failed" {
            stamp("last_failed_run_at", at);
        }
    }
    let mut unset = Vec::new();
    if RAN.contains(&outcome) {
        if check.properties.contains_key(NOT_PASSED_SINCE) {
            unset.push(NOT_PASSED_SINCE.to_string());
        }
    } else if failed_when_it_last_ran(&check.properties)
        && !check.properties.contains_key(NOT_PASSED_SINCE)
    {
        set.insert(NOT_PASSED_SINCE.into(), Value::Bool(true));
    }
    if !set.is_empty() || !unset.is_empty() {
        batch.change_record(names::record::VERIFICATION, verification_id, set, &unset)?;
    }
    // A real run gave the check a verdict: it answered, whether or not the run said anything new (interface 13,
    // section 2, "Marked as having answered"). A run that skipped it or was blocked gave none. The time is
    // `graph`'s own and no property moves with it.
    if RAN.contains(&outcome) {
        batch.mark_answered(names::record::VERIFICATION, verification_id)?;
    }
    Ok(true)
}

/// Mark a drift event resolved: a later run reached the check it is about and no longer shows its divergence.
/// Nothing else of the event is changed, and one already resolved is not written again. Answers whether the event
/// is there to mark.
pub fn mark_drift_resolved(batch: &mut dyn Writer, event_id: &str) -> Result<bool, Refused> {
    let Some(event) = batch.record(names::record::DRIFT_EVENT, event_id)? else {
        return Ok(false);
    };
    if event.properties.get("resolved").and_then(Value::as_bool) != Some(true) {
        let mut set = Properties::new();
        set.insert("resolved".into(), Value::Bool(true));
        batch.change_record(names::record::DRIFT_EVENT, event_id, set, &[])?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put};
    use graph::Reader as _;
    use graph::stand_in::StandInBatch;

    fn stamps(
        b: &StandInBatch,
        id: &str,
    ) -> (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ) {
        let check = b.record(names::record::VERIFICATION, id).unwrap().unwrap();
        let text = |p: &str| {
            check
                .properties
                .get(p)
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        (
            text("status"),
            text("last_reconciled_outcome"),
            text("last_reconciled_at"),
            text("last_failed_run_at"),
        )
    }

    fn some(s: &str) -> Option<String> {
        Some(s.to_string())
    }

    #[test]
    fn a_stamp_writes_the_outcome_always_the_time_when_given_and_a_failed_runs_time_apart() {
        let (d, _s) = design();
        put(
            &d,
            names::record::VERIFICATION,
            "ver:a",
            &[("name", "A"), ("status", "passing")],
        );
        let mut b = batch(&d);
        // No time: the outcome alone.
        assert!(stamp_compared(&mut b, "ver:a", "failed", None).unwrap());
        assert_eq!(
            stamps(&b, "ver:a"),
            (some("passing"), some("failed"), None, None)
        );
        // A failed run with a time.
        assert!(stamp_compared(&mut b, "ver:a", "failed", Some("day 1")).unwrap());
        assert_eq!(
            stamps(&b, "ver:a"),
            (
                some("passing"),
                some("failed"),
                some("day 1"),
                some("day 1")
            )
        );
        // A later pass moves the outcome and the time, and does not clear the failed run's time.
        assert!(stamp_compared(&mut b, "ver:a", "passed", Some("day 2")).unwrap());
        assert_eq!(
            stamps(&b, "ver:a"),
            (
                some("passing"),
                some("passed"),
                some("day 2"),
                some("day 1")
            )
        );
        // A pass with no time moves the outcome alone.
        assert!(stamp_compared(&mut b, "ver:a", "skipped", None).unwrap());
        assert_eq!(
            stamps(&b, "ver:a"),
            (
                some("passing"),
                some("skipped"),
                some("day 2"),
                some("day 1")
            )
        );
        b.commit().unwrap();

        // The same stamp again changes nothing: the commit is empty.
        let mut b = batch(&d);
        assert!(stamp_compared(&mut b, "ver:a", "skipped", Some("day 2")).unwrap());
        assert!(!b.commit().unwrap().committed);

        // A check that is not there is left alone.
        let mut b = batch(&d);
        assert!(!stamp_compared(&mut b, "ver:nobody", "passed", Some("day 3")).unwrap());
        assert!(!b.commit().unwrap().committed);
    }

    /// A run that skipped the check, or was blocked, is no pass: the failure before it stands until one is recorded.
    #[test]
    fn a_failed_run_stands_until_a_run_passes() {
        let ver = names::record::VERIFICATION;
        let (d, _s) = design();
        put(&d, ver, "ver:a", &[("name", "A"), ("status", "passing")]);
        let mut b = batch(&d);
        for (outcome, failed, kept) in [
            ("skipped", false, false),
            ("failed", true, false),
            ("skipped", true, true),
            ("blocked", true, true),
            ("failed", true, false),
            ("blocked", true, true),
            ("passed", false, false),
            ("skipped", false, false),
        ] {
            assert!(stamp_compared(&mut b, "ver:a", outcome, Some("day 1")).unwrap());
            let held = b.record(ver, "ver:a").unwrap().unwrap().properties;
            assert_eq!(failed_when_it_last_ran(&held), failed, "{outcome}");
            assert_eq!(held.contains_key(NOT_PASSED_SINCE), kept, "{outcome}");
            assert_eq!(held["status"], Value::String("passing".into()));
        }
    }

    /// A check a real run passed or failed has answered, on every pass, the same stamp again included; one the run
    /// skipped or was blocked on has not.
    #[test]
    fn a_check_the_run_passed_or_failed_is_marked_answered_on_every_pass() {
        use crate::testing::answered;
        let ver = names::record::VERIFICATION;
        let (d, _s) = design();
        put(&d, ver, "ver:a", &[("name", "A"), ("status", "passing")]);
        let mut b = batch(&d);
        for outcome in ["skipped", "blocked"] {
            assert!(stamp_compared(&mut b, "ver:a", outcome, Some("day 1")).unwrap());
            assert_eq!(answered(&b, ver, "ver:a"), None, "{outcome}");
        }
        assert!(stamp_compared(&mut b, "ver:a", "passed", Some("day 2")).unwrap());
        let first = answered(&b, ver, "ver:a").expect("a verdict");
        b.commit().unwrap();

        // The same stamp again: no property moves, the commit's list is empty, and the check answered again.
        let mut b = batch(&d);
        assert!(stamp_compared(&mut b, "ver:a", "passed", Some("day 2")).unwrap());
        let second = answered(&b, ver, "ver:a").unwrap();
        assert!(second > first);
        let receipt = b.commit().unwrap();
        assert!(receipt.committed);
        assert!(receipt.changes.entries.is_empty());

        let mut b = batch(&d);
        assert!(stamp_compared(&mut b, "ver:a", "failed", None).unwrap());
        assert!(answered(&b, ver, "ver:a").unwrap() > second);
    }

    #[test]
    fn a_drift_event_is_marked_resolved_once_and_nothing_else_of_it_moves() {
        let (d, _s) = design();
        put(
            &d,
            names::record::DRIFT_EVENT,
            "drift:1",
            &[
                ("name", "ver:a status drift"),
                ("summary", "it drifted"),
                ("drift_type", "status_mismatch"),
                ("severity", "high"),
            ],
        );
        let mut b = batch(&d);
        let before = b
            .record(names::record::DRIFT_EVENT, "drift:1")
            .unwrap()
            .unwrap();
        assert!(mark_drift_resolved(&mut b, "drift:1").unwrap());
        let after = b
            .record(names::record::DRIFT_EVENT, "drift:1")
            .unwrap()
            .unwrap();
        assert_eq!(after.properties["resolved"], Value::Bool(true));
        for (property, value) in &before.properties {
            if property != "resolved" {
                assert_eq!(&after.properties[property], value, "{property}");
            }
        }
        b.commit().unwrap();

        let mut b = batch(&d);
        assert!(mark_drift_resolved(&mut b, "drift:1").unwrap());
        assert!(!mark_drift_resolved(&mut b, "drift:nobody").unwrap());
        assert!(
            !b.commit().unwrap().committed,
            "already resolved: nothing is written"
        );
    }
}
