//! What this design holds that may belong wholly to one design below it, as two replies say it: the field
//! `may_belong_lower` which `callpath`'s stage 12 puts on the reply of a write that made such a record (interface 10,
//! section 11, "Every write: the reply field `may_belong_lower`"), and the rows of the same name in `loop_status`'
//! `stands_to_others` (the same section; [`crate::stands_to_others`]). Part 3 of the increment "a thing is written once in
//! the design it is about".
//!
//! It is not a handler. `checks` reads which records those are and by which sign
//! (`checks::reports::lives_lower`), and the words are here, each once. The sign is a reason to ask and never an answer:
//! nothing moves without the person's word, no write is refused or failed for it, and `clean` stays as it is.
//!
//! **What a write's reading may read** is held with the rest of what a call reads outside its handler
//! (`crates/host/tests/reads_do_not_grow.rs`): nothing for a write that made no requirement, decision or finding; the
//! design's pins, by their index, for one that did; and the record made and its links where the design has parts with
//! designs of their own.
//!
//! reflow2 0.105.0 has none of this.

use checks::belongs_here_id;
use checks::reports::lives_lower::{LivesLower, Sign};
use graph::Reader;
use serde_json::{Value, json};

use crate::below::Below;
use crate::increment::Wrote;

/// The field, on a write's reply and in `stands_to_others`.
pub const FIELD: &str = "may_belong_lower";

/// How many records the field of a write's reply names; the count is whole.
const SHOWN: usize = 5;

/// What a write's reply says of the records it names.
const NOTE: &str = "The write was made as sent. Each of these names one design below this one and no other, which is a sign \
                    and not a proof. Read it: where it is wholly about that design, say so to the person and ask to have \
                    it there and not here. On a yes, a requirement goes with receive_from_design there, then \
                    send_to_design here, kind `moved`; a decision or a finding made just now is written there, then \
                    delete_node takes it out here. Where it spans more than that design, it stays.";

/// What `stands_to_others` says of its rows.
pub(crate) const HOW: &str = "Each requirement in `may_belong_lower` may belong wholly to the design its row names: `why` is a \
                              sign and not a proof. Read each, and put them to the person together, each with what you \
                              propose: that it goes there, or that it stays. On a yes, receive_from_design there, then \
                              send_to_design here, kind `moved`, so that it stands once; a function here that \
                              satisfies it goes there first, or the move is refused. Where it stays, \
                              `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the requirement's id in \
                              `affected_ids`, the person as `approver`, and their words as `reason`: it is not asked again.";

fn why(sign: Sign) -> &'static str {
    match sign {
        Sign::NamesIt => "its name names that design, and nothing in it names another below",
        Sign::DeliveredThere => {
            "everything that satisfies it is allocated to the part that is that design"
        }
    }
}

/// The field of a write's reply, or nothing. An import, whose changes `callpath` is not handed, and a write of more than
/// [`graph::LIST_LIMIT`] changes, are not read. A reading that fails does not fail the write, which has committed: the
/// field holds `not_read`, with the failure, alone.
pub fn after_a_write<B: Below>(view: &dyn Reader, wrote: &Wrote) -> Option<Value> {
    let list = match wrote {
        Wrote::Changes(list) if list.entries.len() <= graph::LIST_LIMIT => list,
        _ => return None,
    };
    match B::written_lower(view, &list.entries) {
        Ok(found) if found.is_empty() => None,
        Ok(found) => Some(field(&found)),
        Err(failure) => Some(json!({ "not_read": format!(
            "Whether what this write made belongs to a design below could not be read: {failure}. The write was made as sent."
        )})),
    }
}

fn field(found: &[LivesLower]) -> Value {
    let records: Vec<Value> = found
        .iter()
        .take(SHOWN)
        .map(|one| {
            json!({
                "node_id": one.id,
                "node_type": one.record_type,
                "design": one.design,
                "called": one.called,
            })
        })
        .collect();
    json!({"count": found.len(), "records": records, "note": NOTE})
}

/// A row of `stands_to_others`.
pub(crate) fn asked_row(one: &LivesLower) -> Value {
    json!({
        "node_id": one.id,
        "name": one.name,
        "design": one.design,
        "called": one.called,
        "why": why(one.sign),
        "answer_under": belongs_here_id(&one.id),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a_row(id: &str, sign: Sign) -> LivesLower {
        LivesLower {
            id: id.into(),
            record_type: "Requirement".into(),
            name: "The dam holds".into(),
            design: "1111111111111111".into(),
            called: "The dam".into(),
            sign,
        }
    }

    /// The sentence of a write's reply is the one interface 10 gives, word for word, and the tools it names are served.
    #[test]
    fn the_note_is_the_one_the_interface_gives_and_names_served_tools() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"
        );
        let document = std::fs::read_to_string(path).expect("interface 10");
        for says in [NOTE, HOW] {
            assert!(!says.contains('\n'));
            assert!(
                document.contains(&format!("```text\n{says}\n```")),
                "{says}"
            );
            for tool in ["receive_from_design", "send_to_design"] {
                assert!(says.contains(tool), "{tool}");
                assert!(crate::list::captured_entry(tool).is_some(), "{tool}");
            }
        }
        assert!(crate::list::captured_entry("delete_node").is_some());
        assert!(crate::list::captured_entry("acknowledge_gaps").is_some());
    }

    #[test]
    fn a_writes_field_counts_all_and_names_five_and_a_row_says_by_which_sign() {
        let many: Vec<LivesLower> = (0..7)
            .map(|n| a_row(&format!("req:{n}"), Sign::NamesIt))
            .collect();
        let field = field(&many);
        assert_eq!(
            (&field["count"], field["records"].as_array().unwrap().len()),
            (&json!(7), 5)
        );
        assert_eq!(
            field["records"][0],
            json!({"node_id": "req:0", "node_type": "Requirement", "design": "1111111111111111", "called": "The dam"})
        );
        let row = asked_row(&a_row("req:0", Sign::DeliveredThere));
        assert_eq!(row["answer_under"], belongs_here_id("req:0"));
        assert!(
            row["why"]
                .as_str()
                .unwrap()
                .contains("allocated to the part")
        );
    }
}
