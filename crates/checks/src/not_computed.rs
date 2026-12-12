//! What a report did not compute this call, and why (interface 6, rule 3): which section or check, what it would have
//! said, the fields it fills, the call that gives it alone, why it did not run, and whether it had started.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`NotComputed` and its `line`), with its field names and words. reflow2
//! names a section of `loop_status`; flo2-core also names a single check that stopped or failed inside a report,
//! with `why` saying which (`budget`, `caller_gone`, or `failed`).

use serde::Serialize;

/// One entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotComputed {
    /// The section (`confirmation_ledger`, `reasoning`, `loop_closure`, `gaps`, `defects`) or check.
    pub section: String,
    /// What it is, in words.
    pub what: String,
    /// The fields it fills, null in this reply.
    pub fields: Vec<String>,
    /// The call that computes it on its own.
    pub call: String,
    /// Why it did not run: `budget` (the call's time ran out), `caller_gone` (the caller cancelled or went away), or
    /// `failed` (it met a failure of its own).
    pub why: String,
    /// Whether it had begun. What a section begun and stopped had worked out is discarded, never reported.
    pub started: bool,
    /// Where it stopped.
    pub stopped_at: String,
}

impl NotComputed {
    /// The sentence `loop_status` gives for it in its list of next steps, in reflow2's words.
    pub fn line(&self) -> String {
        let why = match self.why.as_str() {
            "caller_gone" => "the caller gave up on this call",
            _ => "this call's time budget ran out",
        };
        format!(
            "NOT COMPUTED THIS CALL — {what}: {why} {when}, so {fields} read null here and \
             nothing about them is known from this answer, which is therefore not clean. Call \
             {call} on its own; a loop_status after it, with no write in between, reads its \
             result from the server instead of computing it again (or raise `time_budget_ms`)",
            what = self.what,
            when = if self.started {
                "part-way through it"
            } else {
                "before it began"
            },
            fields = self.fields.join(", "),
            call = self.call,
        )
    }
}
