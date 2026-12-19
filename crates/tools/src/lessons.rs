//! A design's lessons for one step: a skill or a tool (detailed design 11, "A design's lessons", choice L4).
//!
//! Drawn from reflow2 0.105.0's `crates/reflow2-mcp/src/lessons.rs` (`Lesson`, `lessons_by_step`, `cut`). A lesson
//! is a recorded fact or a design rule whose `steps` name the step, still in force: a fact or rule with an end date
//! (`valid_to`) has stopped being true and is not served. Each is given with its id, its type, its name, its
//! statement cut to a paragraph, what a fact is hung on and when it holds from; newest first, then by id.
//!
//! Two handlers ask: `get_skill`, beside a skill's text, and `describe_schema` asked about one tool, beside the tool's
//! description (decided 2026-12-03). The tool list carries none (interface 10, section 9). The read is the two
//! types read whole through the call's view, counted as every read of it is (choice L4): reflow2 reads the same two
//! types on each of those calls. Nothing is kept between calls.

use schema::names;
use serde::Serialize;

use graph::{GraphError, Reader, Value};

/// One lesson as it is delivered: enough to act on, with the id to read more (reflow2's `Lesson`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Lesson {
    /// The record's id.
    pub id: String,
    /// `TemporalFact` or `DesignRule`.
    pub node_type: String,
    /// Its name, or its id when it has none.
    pub name: String,
    /// The statement, cut to a paragraph: `get_node` gives the whole.
    pub statement: String,
    /// For a fact, the record it is hung on; a rule stands on its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hung_on: Option<String>,
    /// When it holds from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<String>,
}

/// How much of a statement is given (reflow2's `STATEMENT_CHARS`).
const STATEMENT_CHARS: usize = 600;

/// The lessons whose `steps` name one of `steps`, still in force, newest first and then by id. A lesson is given once
/// for each time its `steps` name one of them, as reflow2 gives it once for each time it names the step.
pub(crate) fn for_step(view: &dyn Reader, steps: &[&str]) -> Result<Vec<Lesson>, GraphError> {
    let mut out = Vec::new();
    for record_type in [names::record::TEMPORAL_FACT, names::record::DESIGN_RULE] {
        for record in view.records_of_type(record_type)? {
            let record = record?;
            let Some(Value::List(named)) = record.properties.get("steps") else {
                continue;
            };
            let times = named
                .iter()
                .filter_map(Value::as_str)
                .filter(|s| steps.contains(s))
                .count();
            if times == 0 {
                continue;
            }
            // A fact or a rule with an end date has stopped being true: serving it would teach what the design has
            // already taken back.
            if record
                .properties
                .get("valid_to")
                .and_then(Value::as_str)
                .is_some_and(|v| !v.trim().is_empty())
            {
                continue;
            }
            let text = |key: &str| {
                record
                    .properties
                    .get(key)
                    .and_then(Value::as_str)
                    .map(str::to_string)
            };
            let lesson = Lesson {
                id: record.id.clone(),
                node_type: record_type.to_string(),
                name: text("name").unwrap_or_else(|| record.id.clone()),
                statement: cut(&text("statement").unwrap_or_default(), STATEMENT_CHARS),
                hung_on: text("subject_id"),
                valid_from: text("valid_from"),
            };
            out.extend(std::iter::repeat_n(lesson, times));
        }
    }
    // Newest first, so the lesson learned last week outranks the one from June; one with no date comes last.
    out.sort_by(|a, b| {
        b.valid_from
            .cmp(&a.valid_from)
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(out)
}

/// A statement of more than `max` characters, cut there and saying where the rest is (reflow2's `cut`).
fn cut(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let head: String = s.chars().take(max).collect();
    format!("{head}… (get_node for the rest)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_statement_is_cut_and_says_where_the_rest_is() {
        assert_eq!(cut("short", 600), "short");
        let long = "é".repeat(601);
        let out = cut(&long, 600);
        assert!(out.ends_with("… (get_node for the rest)"));
        assert_eq!(
            out.chars().count(),
            600 + "… (get_node for the rest)".chars().count()
        );
        assert_eq!(cut(&"x".repeat(600), 600), "x".repeat(600));
    }
}
