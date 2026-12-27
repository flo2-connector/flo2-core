//! A function a write left built with no requirement behind it, as a client is told it (interface 10, section 11,
//! "Every write: what `increment` says of a function built with no requirement"; detailed design 11, "A function
//! built with no requirement is named"). It is the eighth step of the increment "increments have teeth"
//! (2026-12-17): a function marked built with no requirement behind it is named in the reply to the write, in one
//! line; the gap that lists it keeps listing it; and the write is never refused.
//!
//! One thing is made here: the member `built_with_no_requirement` of a write's `increment`, which
//! [`crate::increment::after_a_write`] puts in when the write left a function so. Which functions those are is
//! `checks`' one reading (`checks::reports::functions`), made with the function the gap check
//! `unmotivated_capabilities` is made with, so a function the line names is one `detect_gaps` lists on every
//! design that holds a requirement; on one that holds none the check answers nothing and the line is still said
//! (interface 10, section 11, choice 85). The shape of an item and the sentence are here, each once.
//!
//! No handler knows of it and no tool is named in the code: the reading is of the write's list of changes, so a
//! tool served later is read the same way. reflow2 0.105.0 has none of this, and on a design with no open
//! increment the member is never there.

use crate::below::Below;
use checks::ChecksError;
use checks::reports::functions::BuiltFunction;
use graph::{ChangeList, Reader};
use schema::names;
use serde_json::{Map, Value};

/// The name of the member of a write's `increment`.
pub(crate) const FIELD: &str = "built_with_no_requirement";

/// How many functions the member names.
const SHOWN: usize = 10;

/// The one sentence the member holds, the same for one function and for many, whichever tool wrote. It names the
/// call that draws the link as flo2-core draws it: a `satisfies` item of `draw_edges`.
const LINE: &str = "Built, with no requirement behind it: no SATISFIES link runs from it. Ask the person which \
                    need each one serves, or whether it should go. Draw the link with a `satisfies` item of \
                    draw_edges, after add_requirement when the design lacks the need; write no requirement from \
                    the function's own description. The write was made as sent.";

/// One function as the member names it: its id, its type, its name and its status, with `name_cut` beside the name
/// only when it was cut. The name is left out when the record holds none.
fn item(found: &BuiltFunction) -> Value {
    let mut entry = Map::new();
    entry.insert("item_id".into(), found.id.as_str().into());
    entry.insert("item_type".into(), names::record::CAPABILITY.into());
    if let Some(name) = &found.name {
        entry.insert("name".into(), name.as_str().into());
        if found.name_cut {
            entry.insert("name_cut".into(), true.into());
        }
    }
    entry.insert("status".into(), found.status.as_str().into());
    Value::Object(entry)
}

/// The member of a write's `increment`, or nothing: the functions this write left built with no requirement behind
/// them, and the one line. `list` is the list of changes of the write's commit. Which of its entries matter is
/// `checks`' to know, and a list that holds none of them is answered from the list alone, with nothing read.
pub(crate) fn after_a_write<B: Below>(
    view: &dyn Reader,
    list: &ChangeList,
) -> Result<Option<Value>, ChecksError> {
    Ok(B::built_with_no_requirement(view, &list.entries)?.map(|found| member(&found.functions)))
}

/// The member's shape, from what `checks` answered: the count whole, the first ten in order of id, how many are
/// left out when any are, and the line.
fn member(found: &[BuiltFunction]) -> Value {
    let mut member = Map::new();
    member.insert("count".into(), found.len().into());
    member.insert(
        "items".into(),
        found
            .iter()
            .take(SHOWN)
            .map(item)
            .collect::<Vec<_>>()
            .into(),
    );
    if found.len() > SHOWN {
        member.insert("not_shown".into(), (found.len() - SHOWN).into());
    }
    member.insert("line".into(), LINE.into());
    Value::Object(member)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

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

    fn found(id: &str, name: Option<&str>, cut: bool, status: &str) -> BuiltFunction {
        BuiltFunction {
            id: id.into(),
            name: name.map(str::to_string),
            name_cut: cut,
            status: status.into(),
        }
    }

    /// The sentence is the one interface 10 gives, word for word, and it is one line.
    #[test]
    fn the_sentence_is_the_one_the_interface_gives() {
        let given = the_interfaces_sentences(
            "Every write: what `increment` says of a function built with no requirement",
        );
        assert_eq!(given, vec![LINE.to_string()]);
        assert!(!LINE.contains('\n'));
        assert!(
            LINE.chars().count() <= 350,
            "{} characters",
            LINE.chars().count()
        );
    }

    /// Every tool the sentence names is served, and the item it names is one `draw_edges` runs.
    #[test]
    fn every_tool_the_sentence_names_is_served() {
        for tool in ["draw_edges", "add_requirement"] {
            assert!(LINE.contains(tool), "{tool}");
            assert!(
                crate::list::captured_entry(tool).is_some(),
                "{tool} is not served"
            );
        }
        assert!(LINE.contains("`satisfies` item of draw_edges"));
        let takes = crate::link_tools::schema_of("satisfies").expect("draw_edges runs `satisfies`");
        for argument in ["from_id", "to_id"] {
            assert!(takes["properties"].get(argument).is_some(), "{argument}");
        }
    }

    /// The member's shape: the count whole, ten functions at most with what is left out counted, a name left out
    /// when there is none and marked when it was cut, the status, and the line.
    #[test]
    fn the_member_holds_the_functions_and_the_line() {
        let one = member(&[found(
            "cap:a",
            Some("A write is flushed"),
            false,
            "realized",
        )]);
        assert_eq!(
            one,
            json!({
                "count": 1,
                "items": [{"item_id": "cap:a", "item_type": "Capability", "name": "A write is flushed",
                           "status": "realized"}],
                "line": LINE,
            })
        );
        let many: Vec<BuiltFunction> = (0..12)
            .map(|n| found(&format!("cap:{n:02}"), None, false, "verified"))
            .collect();
        let cut = member(&many);
        assert_eq!(cut["count"], 12);
        assert_eq!(cut["items"].as_array().unwrap().len(), 10);
        assert_eq!(cut["not_shown"], 2);
        assert_eq!(
            cut["items"][0],
            json!({"item_id": "cap:00", "item_type": "Capability", "status": "verified"})
        );
        assert_eq!(cut["items"][9]["item_id"], "cap:09");
        assert_eq!(
            item(&found("cap:b", Some("A long na…"), true, "realized")),
            json!({"item_id": "cap:b", "item_type": "Capability", "name": "A long na…", "name_cut": true,
                   "status": "realized"})
        );
    }
}
