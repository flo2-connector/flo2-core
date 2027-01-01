//! `export_graph` with `format` `sysml`: the design as SysML version 2 text, with what the text does not hold (interface 20;
//! interface 10, section 11). A build without the module `sysml` puts `without_sysml.rs` in this file's place, which offers
//! the same name.

use serde_json::json;
use views::Results;

use crate::answer::Answer;
use crate::below::Below;
use crate::on_exchange::{Replaced, replace_text};
use crate::served::GivenOf;

/// The answer: the text and its report, or, with a `path` the caller may write, the file's receipt and the report.
pub(crate) fn export<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    path: Option<&str>,
) -> Answer {
    let made = match B::in_sysml(view, &*given.views.kept_of(view), &given.design.name) {
        Ok(made) => made,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let Some(path) = path else {
        return Answer::data(json!({"sysml": made.text, "report": made.report}));
    };
    match replace_text(given, path, &made.text) {
        Ok(Replaced { at, wrote }) => Answer::data(json!({
            "path": at,
            "bytes": made.text.len(),
            "wrote": wrote,
            "report": made.report,
        })),
        Err(refused) => refused,
    }
}
