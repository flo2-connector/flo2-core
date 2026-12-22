//! The one clock of a call to every design of a hub (interface 8, rule 5; detailed design 9, choice H3): what the
//! call is allowed, counted from when it arrived, so the hub's own turn is spent from it as every member's is. A
//! change's spread carried into other designs has it too, whatever design the call was aimed at (choice H2).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/time_budget.rs` (`ViewBudget`), in its words. reflow2 lets the
//! server's operator set the time besides (`REFLOW2_HUB_VIEW_BUDGET_MS`); that is not carried, as the like setting of
//! `loop_status` is not (interface 10, section 8).

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::finder::CALL_TIME;

/// What a call to every design is allowed beyond the time its own tool was given (`loop_status`' `time_budget_ms`):
/// the margin reflow2 keeps between its two defaults, 25 seconds and 20.
const MARGIN: Duration = Duration::from_secs(5);

/// The clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    arrived: Instant,
    allowed: Duration,
    by_argument: bool,
}

impl Clock {
    /// The clock of a call that arrived at `arrived`: [`CALL_TIME`], or, when the call gave its own tool a time,
    /// that time in milliseconds and the margin.
    pub fn start(arrived: Instant, asked_ms: Option<u64>) -> Self {
        Self {
            arrived,
            allowed: asked_ms.map_or(CALL_TIME, |ms| {
                Duration::from_millis(ms).saturating_add(MARGIN)
            }),
            by_argument: asked_ms.is_some(),
        }
    }

    /// The same clock with this much allowed: for a check of what a call out of time answers.
    pub fn allowing(self, allowed: Duration) -> Self {
        Self { allowed, ..self }
    }

    /// When it ends. A time too large to add is no end at all: a century.
    pub fn ends(&self) -> Instant {
        self.arrived
            .checked_add(self.allowed)
            .unwrap_or_else(|| self.arrived + Duration::from_secs(100 * 365 * 24 * 3600))
    }

    /// Whether it has ended: a design not begun by then is not begun.
    pub fn spent(&self) -> bool {
        self.arrived.elapsed() >= self.allowed
    }

    /// The reply's `time_budget`, when `not_reached` of the hub's `designs` designs were not reached in time.
    pub(crate) fn block(&self, not_reached: usize, designs: usize) -> Value {
        self.said(
            not_reached == 0,
            &format!(
                "This answer is PARTIAL: {not_reached} of the {designs} designs of this view were not reached in \
                 time — the hub's time budget ran out first — and are named in `not_reached`, each with the call \
                 that reaches it alone. Nothing they hold is in this answer, and no count here covers them. Every \
                 other design answered in full. An open already begun goes on, so the same call made again may \
                 reach more."
            ),
        )
    }

    /// The `time_budget` of a change's spread that did not come to every design it may go on into.
    pub(crate) fn of_a_walk(&self) -> Value {
        self.said(
            false,
            "The walk into this hub's other designs is PARTIAL: the call's time ran out first. This design's own \
             radius is whole. Of a design named in `not_reached` nothing is known but what its row says: with \
             `entered_at`, the change goes on there from those references; without it, whether the change goes on \
             there was not looked at. What lies past such a design is not looked at either.",
        )
    }

    fn said(&self, complete: bool, note: &str) -> Value {
        let ms = |d: Duration| u64::try_from(d.as_millis()).unwrap_or(u64::MAX);
        json!({
            "budget_ms": ms(self.allowed),
            "set_by": if self.by_argument { "argument" } else { "default" },
            "elapsed_ms": ms(self.arrived.elapsed()),
            "complete": complete,
            "note": note,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_runs_from_when_the_call_arrived_and_follows_the_time_the_tool_was_given() {
        let arrived = Instant::now();
        let clock = Clock::start(arrived, None);
        assert_eq!(clock.ends(), arrived + Duration::from_secs(25));
        assert!(!clock.spent());
        let asked = Clock::start(arrived, Some(9_000));
        assert_eq!(asked.ends(), arrived + Duration::from_secs(14));
        assert_eq!(asked.block(1, 3)["set_by"], "argument");
        assert!(Clock::start(arrived, Some(u64::MAX)).ends() > arrived + Duration::from_secs(1));
        // A call that has waited longer than it is allowed starts with its clock spent.
        let waited = arrived.checked_sub(Duration::from_secs(26)).unwrap();
        assert!(Clock::start(waited, None).spent());
        assert!(clock.allowing(Duration::ZERO).spent());
    }
}
