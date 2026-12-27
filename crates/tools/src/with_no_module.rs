//! A function no module delivers: the field `with_no_module`, which `callpath`'s stage 12 puts on the reply of a
//! write that made a function, or took the last module from one, and left no module delivering it (interface 10,
//! section 11, "Every write: the reply field `with_no_module`"; detailed design 11, "An addition on every write";
//! step 7 of the increment "a change leaves something owed", the owner's choice of 2026-12-16 on new
//! functionality).
//!
//! It is not a handler. `callpath` may not use `checks`, where the reading is, so its stage asks the one function
//! here, [`after_a_write`], after a write's commit and outside the handler. Handed a read view and what the write
//! changed, it hands the list's entries to `checks` (`checks::reports::functions::with_no_module`), which reads as
//! the gap check `unallocated_capabilities` reads, with that check's own functions, and answers the field. Its shape
//! and its one sentence are here, each once. Nothing is kept and nothing is written.
//!
//! **What it may read.** What it reads is held with the rest of what a call reads outside its handler: 48 stored
//! items for the first record a commit makes, changes or deletes, and 8 for each further one
//! (`crates/host/tests/reads_do_not_grow.rs`). A function the write made is read from the list of changes but for
//! its acknowledgement, one record by its id; a function that lost a link is read at its own links; and whether the
//! design holds a module at all is asked once.
//!
//! reflow2 0.105.0 has none of this. No write is refused or failed for it, and a write that left no function
//! without a module holds no such field, so its reply is what it was.

use checks::reports::functions::WithNoModule;
use graph::Reader;
use serde_json::{Value, json};

use crate::increment::Wrote;

/// The field a write's reply holds when the write left a function that no module delivers.
pub const FIELD: &str = "with_no_module";

/// How many functions the field names by id; the count is whole.
const SHOWN: usize = 5;

/// The one sentence the field holds while no module of theirs was withdrawn, the same for one function and for many,
/// whichever tool wrote. It names the question the owner chose, a new module or which existing one, and the calls
/// that answer it as flo2-core serves them: an `allocate` item of `draw_edges`, after `add_component` for a new
/// module.
const QUESTION: &str = "No module delivers these functions: no ALLOCATED_TO link to a component and no \
                        PART_OF_FLOW link to a flow runs from them. Ask the person, for each, whether a new module \
                        should deliver it or which existing one does. Draw the link with an `allocate` item of \
                        draw_edges, after add_component for a new module. The write was made as sent.";

/// The sentence in its place when a module that delivered one of them was withdrawn (the owner's word of 2026-12-23:
/// what an accepted decision has withdrawn no longer counts). The modules are named in the member it names.
const QUESTION_WITHDRAWN: &str = "No module delivers these functions: an accepted decision withdrew each module in \
                                  `withdrawn_modules`, a withdrawn module delivers nothing, and no ALLOCATED_TO or \
                                  PART_OF_FLOW link runs from them to one that stands. Ask the person, for each, \
                                  whether a new module should deliver it, which existing one does, or whether it goes \
                                  too. Draw the link with an `allocate` item of draw_edges, after add_component for a \
                                  new module. The write was made as sent.";

/// The field, or nothing: the functions this write left with no module delivering them, counted, the first five by
/// id, and the question. An import, whose changes `callpath` is not handed, and a write of more than
/// [`graph::LIST_LIMIT`] changes, are not read and hold no field. A reading that fails does not fail the write,
/// which has committed: the field holds `not_read`, with the failure, alone.
pub fn after_a_write(view: &dyn Reader, wrote: &Wrote) -> Option<Value> {
    let list = match wrote {
        Wrote::Changes(list) if list.entries.len() <= graph::LIST_LIMIT => list,
        _ => return None,
    };
    match checks::reports::functions::with_no_module(view, &list.entries) {
        Ok(found) if found.functions.is_empty() => None,
        Ok(found) => Some(field(&found)),
        Err(failure) => Some(json!({ "not_read": not_read(&failure.to_string()) })),
    }
}

/// The field's shape, from what `checks` answered.
fn field(found: &WithNoModule) -> Value {
    let ids = &found.functions;
    let mut field = json!({
        "count": ids.len(),
        "ids": ids.iter().take(SHOWN).collect::<Vec<_>>(),
        "question": QUESTION,
    });
    if !found.withdrawn_modules.is_empty() {
        let modules = found.withdrawn_modules.iter().take(SHOWN);
        field["withdrawn_modules"] = modules.cloned().collect();
        field["question"] = QUESTION_WITHDRAWN.into();
    }
    field
}

/// The sentence of a reading that failed, with the failure.
fn not_read(failure: &str) -> String {
    format!(
        "Whether a module delivers the functions this write changed could not be read: {failure}. The write was \
         made as sent."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sentences the interface gives under a heading of section 11, each in a block of its own, in its order.
    fn the_interfaces_sentences(heading: &str) -> Vec<String> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"
        );
        let document = std::fs::read_to_string(path).expect("interface 10");
        let heading = format!("\n### {heading}\n");
        let part = &document[document.find(&heading).expect("the part") + heading.len()..];
        let part = &part[..part.find("\n### ").unwrap_or(part.len())];
        part.split("```text\n")
            .skip(1)
            .map(|rest| rest.split("\n```").next().unwrap().to_string())
            .collect()
    }

    /// The sentence is the one interface 10 gives, word for word, and it is one line.
    #[test]
    fn the_question_is_the_one_the_interface_gives() {
        let given = the_interfaces_sentences("Every write: the reply field `with_no_module`");
        assert_eq!(given, [QUESTION, QUESTION_WITHDRAWN]);
        for (question, at_most) in [(QUESTION, 350), (QUESTION_WITHDRAWN, 450)] {
            assert!(!question.contains('\n'));
            let long = question.chars().count();
            assert!(long <= at_most, "{long} characters");
        }
    }

    /// Every tool the sentence names is served, and the item it names is one `draw_edges` runs, from a function to a
    /// component.
    #[test]
    fn every_tool_the_question_names_is_served() {
        for tool in ["draw_edges", "add_component"] {
            assert!(QUESTION.contains(tool), "{tool}");
            assert!(QUESTION_WITHDRAWN.contains(tool), "{tool}");
            assert!(
                crate::list::captured_entry(tool).is_some(),
                "{tool} is not served"
            );
        }
        assert!(QUESTION.contains("`allocate` item of draw_edges"));
        let takes = crate::link_tools::schema_of("allocate").expect("draw_edges runs `allocate`");
        for argument in ["from_id", "to_id"] {
            assert!(takes["properties"].get(argument).is_some(), "{argument}");
        }
    }

    /// The field's shape: the count whole, five ids at most, in the order given, and the question.
    #[test]
    fn the_field_holds_the_count_the_first_five_and_the_question() {
        let found = |functions: &[String], withdrawn: &[&str]| WithNoModule {
            functions: functions.to_vec(),
            withdrawn_modules: withdrawn.iter().map(ToString::to_string).collect(),
        };
        assert_eq!(
            field(&found(&["cap:a".to_string()], &[])),
            json!({"count": 1, "ids": ["cap:a"], "question": QUESTION})
        );
        let many: Vec<String> = (0..7).map(|n| format!("cap:{n:02}")).collect();
        assert_eq!(
            field(&found(&many, &[])),
            json!({"count": 7, "ids": ["cap:00", "cap:01", "cap:02", "cap:03", "cap:04"], "question": QUESTION})
        );
        assert_eq!(
            field(&found(&["cap:a".to_string()], &["comp:gone"])),
            json!({
                "count": 1,
                "ids": ["cap:a"],
                "withdrawn_modules": ["comp:gone"],
                "question": QUESTION_WITHDRAWN
            })
        );
    }

    /// A write that wrote nothing, and an import, hold no field, and nothing is read for them.
    #[test]
    fn nothing_and_an_import_hold_no_field() {
        let view = graph::stand_in::StandInReader::new();
        assert_eq!(after_a_write(&view, &Wrote::Nothing), None);
        assert_eq!(after_a_write(&view, &Wrote::NotRead), None);
    }
}
