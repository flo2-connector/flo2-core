//! What stands unanswered in the whole design, as the gap list, the loop's reading and an export say it (interface
//! 10, section 11, "`detect_gaps` and `loop_status`: the reply field `unanswered`" and "`export_graph`: the reply
//! field `unanswered_left_out`"; detailed design 11; step 4 of the increment "a change leaves something owed").
//!
//! Each field is made from `checks`' one reading of the whole design (`unanswered_in_design`), which is kept with
//! the view for one commit, so the three tools asked of one commit read it once. Each is read inside the tool's
//! handler. A link drawn behind a source whose words did not change shows here, and not in a write's
//! `left_unanswered`, which reads only the sources the write changed.
//!
//! The row of a source is the row a write's `left_unanswered` gives, made by the same function, so it carries the
//! ids of the two answers a person gives in words: each item's `gap_id` and the source's `wording_only_gap_id`.
//! The shapes and every sentence are here, each once. reflow2 0.105.0 has none of this, and when nothing stands
//! unanswered no field is there, so the reply is reflow2's.

use std::collections::BTreeSet;

use checks::reports::behind::{Unanswered, unanswered_in_design};
use checks::{ChecksError, Until};
use graph::Reader;
use kinds::common::definitions::DIRECT_THREAD;
use serde_json::{Map, Value, json};
use views::Kept;

use crate::left_unanswered::{HOW, row};

/// The field of `detect_gaps`' and `loop_status`' replies.
pub(crate) const FIELD: &str = "unanswered";

/// The field of `export_graph`'s reply.
pub(crate) const LEFT_OUT: &str = "unanswered_left_out";

/// How many sources the field lists at most, each with the first five items behind it.
const LISTED: usize = 5;

/// The share of `budget_chars` the field may take: the sources listed are cut, last first, until it fits. The
/// counts and `how` are always given.
const SHARE: usize = 4;

/// Where the sources not listed are read, said beside `not_shown`.
const FULL_LIST: &str = "Pass a larger `budget_chars` to list up to five sources, or call `detect_gaps` with \
                         `scope` set to a record's id to list the sources near it.";

/// What `loop_status`' field says beside `clean`.
const CLEAN_NOTE: &str = "Something stands unanswered behind a source whose words changed, so the design does not \
                          read clean. `clean` is reflow2's reading and does not count it until flo2-core is \
                          through build 8.";

/// That the call's time was used before the reading ended.
const NOT_COMPUTED: &str = "What stands unanswered behind the design's sources was not read: this call's time was \
                            used up. Ask again with a larger `time_budget_ms`.";

/// What `export_graph`'s field says.
const LEFT_OUT_HOW: &str = "The export does not carry when each record's words last changed and when it last \
                            answered, so it cannot say that these items stand unanswered behind these sources. \
                            Export with `stamps` and `words_and_answer_stamps` set to true to carry the two times, \
                            or read the items with `detect_gaps`.";

/// Which report the field is put on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Report {
    /// `detect_gaps`.
    Gaps,
    /// `loop_status`, which also says that the design does not read clean.
    Loop,
}

/// The field of `detect_gaps`' or `loop_status`' reply, or `None` when nothing stands unanswered. `region`, when
/// given, is the scope of a scoped `detect_gaps`: a source is kept when it, or an item behind it, lies in it.
/// `budget_chars` is the call's: the field takes at most a quarter of it. A reading stopped because the call's
/// time was used says so, and nothing else.
pub(crate) fn on_a_report(
    view: &dyn Reader,
    views: &dyn Kept,
    report: Report,
    region: Option<&BTreeSet<String>>,
    budget_chars: usize,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    let found = match unanswered_in_design(view, views, &DIRECT_THREAD, until) {
        Ok(found) => found,
        Err(ChecksError::Stopped) => return Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        Err(e) => return Err(e),
    };
    let kept: Vec<&Unanswered> = found
        .iter()
        .filter(|u| {
            region.is_none_or(|region| {
                region.contains(&u.source) || u.items.iter().any(|i| region.contains(&i.id))
            })
        })
        .collect();
    if kept.is_empty() {
        return Ok(None);
    }
    let mut field = Map::new();
    field.insert("source_count".into(), kept.len().into());
    field.insert(
        "item_count".into(),
        kept.iter().map(|u| u.items.len()).sum::<usize>().into(),
    );
    if report == Report::Loop {
        field.insert("reads_clean".into(), false.into());
        field.insert("clean_note".into(), CLEAN_NOTE.into());
    }
    let mut rows: Vec<Value> = kept.iter().take(LISTED).map(|u| row(u)).collect();
    loop {
        let mut whole = field.clone();
        whole.insert("sources".into(), rows.clone().into());
        if rows.len() < kept.len() {
            whole.insert("not_shown".into(), (kept.len() - rows.len()).into());
            whole.insert("full_list".into(), FULL_LIST.into());
        }
        whole.insert("how".into(), HOW.into());
        let size = serde_json::to_string(&whole).map_or(usize::MAX, |s| s.len());
        if rows.is_empty() || size <= budget_chars / SHARE {
            return Ok(Some(Value::Object(whole)));
        }
        rows.pop();
    }
}

/// The field of `export_graph`'s reply when the file does not carry the two times, or `None` when nothing stands
/// unanswered.
pub(crate) fn left_out_of_an_export(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<Option<Value>, ChecksError> {
    let found = unanswered_in_design(view, views, &DIRECT_THREAD, Until::none())?;
    if found.is_empty() {
        return Ok(None);
    }
    Ok(Some(json!({
        "source_count": found.len(),
        "item_count": found.iter().map(|u| u.items.len()).sum::<usize>(),
        "how": LEFT_OUT_HOW,
    })))
}

/// Put `field` on `reply` under `name`, when it is an object and there is a field.
pub(crate) fn put_on(reply: &mut Value, name: &str, field: Option<Value>) {
    if let (Some(reply), Some(field)) = (reply.as_object_mut(), field) {
        reply.insert(name.into(), field);
    }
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

    #[test]
    fn the_sentences_are_the_interfaces_word_for_word() {
        assert_eq!(
            the_interfaces_sentences(
                "`detect_gaps` and `loop_status`: the reply field `unanswered`"
            ),
            [CLEAN_NOTE, FULL_LIST, NOT_COMPUTED]
        );
        assert_eq!(
            the_interfaces_sentences("`export_graph`: the reply field `unanswered_left_out`"),
            [LEFT_OUT_HOW]
        );
    }
}
