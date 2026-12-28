//! `loop_status`' field `causes_not_looked_for`: the findings of a defect that say nobody has looked for the cause (interface
//! 10, section 11; detailed design 6). The shapes and every sentence are here, each once.

use checks::reports::causes_not_looked_for::Owed;
use checks::{ChecksError, Until};
use serde_json::{Value, json};
use views::Kept;

use crate::below::Below;

/// The field of `loop_status`' reply.
pub(crate) const FIELD: &str = "causes_not_looked_for";

/// How many are shown; the count is whole.
const SHOWN: usize = 5;

/// What the field says beside `clean`.
pub(crate) const CLEAN_NOTE: &str = "A defect whose cause nobody has looked for is owed one, so the design does not read \
                                     clean: `clean` is false, whatever `next` lists.";

/// What clears a row.
pub(crate) const HOW: &str = "Read `get_skill` `root-cause`, walk its steps, and call `record_finding` on the same id with \
                              `root_cause` {\"looked_for\": true, \"candidates\": [...]}. A repair does not clear it: it says \
                              what was done and not why it broke. A finding that has ended (`valid_to`) is not listed.";

/// What is said in place of all of it when the call's time was used up.
const NOT_COMPUTED: &str = "The time of the call ran out before the findings were read, so it is not known whether a cause is \
                            owed. Call again with a larger `time_budget_ms`.";

fn field(owed: &[Owed]) -> Option<Value> {
    if owed.is_empty() {
        return None;
    }
    let shown = &owed[..owed.len().min(SHOWN)];
    Some(json!({
        "count": owed.len(),
        "items": shown,
        "not_shown": owed.len() - shown.len(),
        "reads_clean": false,
        "clean_note": CLEAN_NOTE,
        "how": HOW,
    }))
}

/// The field for `loop_status`, or none when nothing is owed.
pub(crate) fn on_the_loop<B: Below>(
    view: &B::View,
    kept: &dyn Kept,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    match B::causes_not_looked_for(view, kept, until) {
        Ok(owed) => Ok(field(&owed)),
        Err(ChecksError::Stopped) => Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_five_are_shown_and_all_are_counted() {
        let owed: Vec<Owed> = (0..7)
            .map(|i| Owed {
                finding_id: format!("fact:{i}"),
                name: None,
                subject_id: "cmp:a".into(),
            })
            .collect();
        assert_eq!(field(&[]), None);
        let f = field(&owed).unwrap();
        assert_eq!((&f["count"], &f["not_shown"]), (&json!(7), &json!(2)));
        assert_eq!(f["items"].as_array().unwrap().len(), 5);
        assert_eq!(
            f["items"][0],
            json!({"finding_id": "fact:0", "subject_id": "cmp:a"})
        );
    }

    #[test]
    fn the_sentences_are_the_interfaces_word_for_word() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md");
        let document = std::fs::read_to_string(path).expect("interface 10 reads");
        for sentence in [CLEAN_NOTE, HOW, NOT_COMPUTED] {
            assert!(document.contains(&format!("\n{sentence}\n")), "{sentence}");
        }
    }
}
