//! Whether a carrier back from the build is overdue, as the loop's reading says it (interface 10, section 11,
//! "`loop_status`: the reply field `carriers_overdue`"; detailed design 11; step 6 of the increment "a change leaves
//! something owed").
//!
//! Three carriers bring back what the build found: the comparison of the registered files with the design
//! (`reconcile_artifacts`), the feeding back of test results (`reconcile_verification`), and the finding of files
//! nobody registered (`coverage_report`). flo2-core runs none of them itself. The two that write mark each complete,
//! recording run in the design's `meta` (`record_events` and `exhaustive` both true), an empty one included
//! ([`graph::Batch::mark_ran`]), under their own tool's name: a look writes nothing of the design and a partial
//! sweep covers only what it was handed, so neither marks. The third
//! is a read and leaves nothing: it is counted from build 6, where the push recipe that runs all three is placed.
//!
//! The loop's reading reads the marks from its view's commit, one stored item, and counts the change records made
//! since each carrier last ran: the records of type `ChangeEvent` the design's commits made after the one it ran at.
//! A carrier that never ran on this design is counted against every change record the design holds, one count of
//! keys. Past [`CHANGES_BEFORE_OVERDUE`] a carrier is overdue. When neither is, no field is there and the reply is
//! reflow2's. The shapes and every sentence are here, each once.

use graph::{GraphError, Reader};
use schema::names;
use serde_json::{Value, json};

/// The field of `loop_status`' reply.
pub(crate) const FIELD: &str = "carriers_overdue";

/// The name `reconcile_artifacts` marks its runs under: the comparison of the registered files with the design.
pub(crate) const FILES_RECONCILED: &str = "reconcile_artifacts";

/// The name `reconcile_verification` marks its runs under: the feeding back of test results.
pub(crate) const CHECKS_RECONCILED: &str = "reconcile_verification";

/// How many change records may be made since a carrier last ran before it is overdue: it is overdue at one more.
/// The agent's number, open to the owner's objection (2026-12-18).
pub(crate) const CHANGES_BEFORE_OVERDUE: u64 = 10;

/// What the field says beside `clean`.
const CLEAN_NOTE: &str = "A carrier back from the build is overdue, so the design does not read clean. `clean` is \
                          reflow2's reading and does not count it until flo2-core is through build 8.";

/// What the field says of its rows.
const HOW: &str = "Each row is a tool that brings back what the build found: `reconcile_artifacts` compares the \
                   registered files with the design, and `reconcile_verification` feeds the test results back. \
                   `changes_since` counts the change records made since the tool last ran on this design, or every \
                   change record the design holds when it never ran here (`never_ran`). It is overdue when \
                   `changes_since` is more than `limit`. Only a complete, recording run clears its row \
                   (`record_events` and `exhaustive` both true), one that finds nothing included; a look or a \
                   partial sweep does not.";

/// The field for `loop_status`, or none when neither carrier is overdue. Reads the view's marks, one stored item,
/// and, for a carrier that never ran, how many change records the design holds.
pub(crate) fn on_the_loop(view: &graph::View) -> Result<Option<Value>, GraphError> {
    let runs = view.runs()?;
    let mut held: Option<u64> = None;
    let mut rows = Vec::new();
    let mut overdue_any = false;
    for tool in [FILES_RECONCILED, CHECKS_RECONCILED] {
        let (changes, never_ran) = match runs.made_since(tool, names::record::CHANGE_EVENT) {
            Some(made) => (made, false),
            None => {
                let all = match held {
                    Some(all) => all,
                    None => {
                        let all = view.count_records(Some(names::record::CHANGE_EVENT))?;
                        held = Some(all);
                        all
                    }
                };
                (all, true)
            }
        };
        let overdue = changes > CHANGES_BEFORE_OVERDUE;
        overdue_any |= overdue;
        let mut row = json!({"tool": tool, "changes_since": changes, "overdue": overdue});
        if never_ran {
            row["never_ran"] = json!(true);
        }
        rows.push(row);
    }
    if !overdue_any {
        return Ok(None);
    }
    Ok(Some(json!({
        "limit": CHANGES_BEFORE_OVERDUE,
        "carriers": rows,
        "reads_clean": false,
        "clean_note": CLEAN_NOTE,
        "how": HOW,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The part of interface 10 under a heading, up to the next heading of its level.
    fn under(document: &str, heading: &str) -> String {
        let start = document
            .find(heading)
            .unwrap_or_else(|| panic!("interface 10 has no heading {heading}"));
        let rest = &document[start + heading.len()..];
        let end = rest.find("\n### ").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    #[test]
    fn the_sentences_and_the_limit_are_the_interfaces_word_for_word() {
        let document = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"),
        )
        .expect("interface 10 reads");
        let part = under(
            &document,
            "### `loop_status`: the reply field `carriers_overdue`",
        );
        let blocks: Vec<&str> = part
            .split("```text\n")
            .skip(1)
            .filter_map(|rest| rest.split("\n```").next())
            .collect();
        assert_eq!(blocks, [CLEAN_NOTE, HOW]);
        assert!(
            part.contains(&format!(
                "more than {CHANGES_BEFORE_OVERDUE} change records"
            )),
            "interface 10 states the limit"
        );
    }
}
