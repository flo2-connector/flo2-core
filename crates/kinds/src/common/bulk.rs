//! A bulk write's words (detailed design 6, section 2): an item that failed, the refusal of a batch with a failure
//! in it, and what a check of the whole batch says. One copy, read by every bulk write: `set_artifact_checksums`
//! and `add_change_event` with checksums here, `create_nodes` in `tools`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/bulk.rs` (`BulkFailure`) and `crates/reflow2-mcp/src/
//! service.rs` (`bulk_result_noting`).

use serde::Serialize;

/// An item that was not written (reflow2's `BulkFailure`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub index: usize,
    pub id: String,
    pub error: String,
}

/// What a check of a batch in which every item passed says (`check_only`).
pub(crate) const CHECKED_ALL_PASS: &str =
    "every item validated; send the same batch without check_only to write it";

/// What a check of a batch with a failure in it says (`check_only`).
pub(crate) const CHECKED_SOME_FAIL: &str = "fix the listed items and send the WHOLE batch again — a bulk write is all or \
     nothing, so the valid items are not written until every item passes";

/// reflow2's refusal of a bulk write with a failure in it, every failure listed (`bulk_result`).
pub fn rejected_words(failures: &[Failure]) -> String {
    let summary: Vec<String> = failures
        .iter()
        .map(|f| format!("[{}] {}: {}", f.index, f.id, f.error))
        .collect();
    format!(
        "nothing was written — {} of the items failed and a bulk write is all or nothing, so the valid items were \
         discarded too: fix the listed items and send the WHOLE batch again (or send it with `check_only: true` \
         first to validate without writing). Every failure is listed so you can fix them together: {}",
        failures.len(),
        summary.join("; ")
    )
}

/// The note a check of a batch carries.
pub fn checked_note(failures: &[Failure]) -> &'static str {
    if failures.is_empty() {
        CHECKED_ALL_PASS
    } else {
        CHECKED_SOME_FAIL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_lists_every_failure_in_reflow2s_words() {
        let failures = vec![
            Failure {
                index: 1,
                id: "giz:a".into(),
                error: "Unknown node type: Gizmo".into(),
            },
            Failure {
                index: 2,
                id: "env:half".into(),
                error:
                    "Validation error on EnvironmentRule.statement: required property is missing"
                        .into(),
            },
        ];
        assert_eq!(
            rejected_words(&failures),
            "nothing was written — 2 of the items failed and a bulk write is all or nothing, so the valid items \
             were discarded too: fix the listed items and send the WHOLE batch again (or send it with \
             `check_only: true` first to validate without writing). Every failure is listed so you can fix them \
             together: [1] giz:a: Unknown node type: Gizmo; [2] env:half: Validation error on \
             EnvironmentRule.statement: required property is missing"
        );
        assert_eq!(checked_note(&failures), CHECKED_SOME_FAIL);
        assert_eq!(checked_note(&[]), CHECKED_ALL_PASS);
    }
}
