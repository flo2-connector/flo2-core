//! What the properties of a record say of its part in a line of reasoning: its kind of statement, whether it is taken
//! as given, its grade, the variables it names.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`list_prop`, `fixed_variable`, `statement_kind`, `is_evidence`,
//! `is_cited_result`, `is_falsum`, `named_variables`, `is_taken_as_given`, `is_not_read`, `source_grade_too_weak`,
//! `grade_said`, `claimed_by`, `superseded_by_surface`), with its answers and its words. Nothing differs.

use std::collections::BTreeSet;

use graph::{Properties, Value};

pub(super) use crate::gaps::common::text;

/// The kinds that are a result cited from elsewhere when they are taken as given: somebody proved it. A proposition
/// taken as given is a position the argument starts from.
const CITED_KINDS: [&str; 3] = ["theorem", "lemma", "corollary"];

/// The kinds that are taken as given unless they say otherwise. They fix what the words mean.
const VOCABULARY: [&str; 3] = ["definition", "axiom", "method_rule"];

/// A text property with the spaces around it taken off, when it is not empty.
pub(super) fn trimmed<'a>(properties: &'a Properties, key: &str) -> Option<&'a str> {
    text(properties, key)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// A list property, sorted, each once; one text counts as a list of one.
pub(super) fn list(properties: &Properties, key: &str) -> Vec<String> {
    let items: Vec<&str> = match properties.get(key) {
        Some(Value::List(items)) => items.iter().filter_map(Value::as_str).collect(),
        Some(Value::String(one)) => vec![one],
        _ => Vec::new(),
    };
    let said: BTreeSet<&str> = items
        .into_iter()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    said.into_iter().map(str::to_string).collect()
}

/// The kind of statement the record says it is.
pub(super) fn kind(properties: &Properties) -> Option<&str> {
    text(properties, "statement_kind")
}

/// Whether the record is a report, a study or a measurement: it holds as evidence.
pub(super) fn is_evidence(properties: &Properties) -> bool {
    kind(properties) == Some("evidence")
}

/// Whether the record says that a formal statement models a claim of another field. It is listed apart from what cites no
/// source: what rests on it holds as far as it models what it is taken to.
pub(super) fn is_a_bridge(properties: &Properties) -> bool {
    kind(properties) == Some("bridge")
}

/// Whether the record is a contradiction derived inside an argument.
pub(super) fn is_falsum(properties: &Properties) -> bool {
    kind(properties) == Some("falsum")
}

/// Whether the record is a definition, an axiom or a rule of method.
pub(super) fn is_vocabulary(properties: &Properties) -> bool {
    kind(properties).is_some_and(|k| VOCABULARY.contains(&k))
}

/// Whether the record is a stated foundation the reasoning starts from.
pub(super) fn is_taken_as_given(properties: &Properties) -> bool {
    properties
        .get("taken_as_given")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| is_vocabulary(properties))
}

/// Whether the record is a result cited from elsewhere.
pub(super) fn is_cited_result(properties: &Properties) -> bool {
    kind(properties).is_some_and(|k| CITED_KINDS.contains(&k)) && is_taken_as_given(properties)
}

/// Whether a person or a checker confirmed the step.
pub(super) fn is_confirmed(step: &Properties) -> bool {
    matches!(text(step, "confirmed_how"), Some("person" | "checker"))
}

/// The named party who claims it.
pub(super) fn claimed_by(properties: &Properties) -> Option<&str> {
    trimmed(properties, "claimed_by")
}

/// The published surface at which the design it was copied from withdrew it.
pub(super) fn withdrawn_at_surface(properties: &Properties) -> Option<&str> {
    text(properties, "superseded_by_surface")
}

/// The variable an entry of `fixes` names: `n` for `n=40`.
pub(super) fn fixed_variable(entry: &str) -> &str {
    entry.split_once('=').map_or(entry, |(name, _)| name).trim()
}

/// The variables the record names; none when it does not say, which leaves it open. An empty list says it names none.
pub(super) fn named_variables(properties: &Properties) -> Option<BTreeSet<String>> {
    if !matches!(
        properties.get("variables"),
        Some(Value::List(_) | Value::String(_))
    ) {
        return None;
    }
    let mut names: BTreeSet<String> = list(properties, "variables").into_iter().collect();
    names.extend(
        list(properties, "fixes")
            .iter()
            .map(|f| fixed_variable(f).to_string()),
    );
    Some(names)
}

/// The grade of a piece of evidence and the confidence of a judgement in words. It changes no truth.
pub(super) fn grade(properties: &Properties) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(r) = text(properties, "source_reliability") {
        parts.push(format!("source reliability {r}"));
    }
    if let Some(c) = text(properties, "information_credibility") {
        parts.push(format!("information credibility {c}"));
    }
    if let Some(d) = text(properties, "reported_at") {
        parts.push(format!("reported {d}"));
    }
    if let Some(c) = text(properties, "confidence") {
        parts.push(format!("{c} confidence"));
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// Whether a source file checks what it documents: a checksum pins the version, somebody read it, and its grade is
/// not one of D to F or 4 to 6.
pub(super) fn is_a_pinned_source(file: &Properties) -> bool {
    text(file, "checksum").is_some_and(|c| !c.is_empty())
        && !is_not_read(file)
        && too_weakly_graded(file).is_none()
}

/// Why the grade of a source is too weak for it to check what it documents: its reliability is D to F, or its credibility
/// 4 to 6. None for one with a better grade, or with none.
pub(super) fn too_weakly_graded(file: &Properties) -> Option<String> {
    let said = |key: &str| text(file, key).map(str::trim);
    let (reliability, credibility) = (said("source_reliability"), said("information_credibility"));
    let first = |of: Option<&str>| {
        of.and_then(|s| s.chars().next())
            .map(|c| c.to_ascii_uppercase())
    };
    let is_weak = matches!(first(reliability), Some('D' | 'E' | 'F'))
        || matches!(first(credibility), Some('4' | '5' | '6'));
    let mut grade: Vec<String> = Vec::new();
    grade.extend(reliability.map(|r| format!("source reliability {r}")));
    grade.extend(credibility.map(|c| format!("information credibility {c}")));
    is_weak.then(|| {
        format!(
            "graded {}: too weak to check a citation against, so what it documents reads no stronger than unverified",
            grade.join(", ")
        )
    })
}

/// Whether the source is named and nobody read it.
pub(super) fn is_not_read(file: &Properties) -> bool {
    file.get("not_read").and_then(Value::as_bool) == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::props;

    #[test]
    fn a_definition_is_taken_as_given_unless_it_says_otherwise() {
        assert!(is_taken_as_given(
            &props! { "statement_kind" => "definition" }
        ));
        assert!(!is_taken_as_given(
            &props! { "statement_kind" => "definition", "taken_as_given" => false }
        ));
        assert!(!is_taken_as_given(
            &props! { "statement_kind" => "theorem" }
        ));
        let cited = props! { "statement_kind" => "theorem", "taken_as_given" => true };
        assert!(is_cited_result(&cited));
    }

    #[test]
    fn a_record_that_does_not_say_its_variables_leaves_them_open() {
        assert_eq!(named_variables(&props! { "fixes" => "n=40" }), None);
        let none = props! { "variables" => Value::List(Vec::new()) };
        assert_eq!(named_variables(&none), Some(BTreeSet::new()));
        let both = props! { "variables" => "m", "fixes" => "n = 40" };
        assert_eq!(
            named_variables(&both),
            Some(BTreeSet::from(["m".to_string(), "n".to_string()]))
        );
    }

    #[test]
    fn a_source_checks_nothing_unread_unpinned_or_weakly_graded() {
        assert!(is_a_pinned_source(&props! { "checksum" => "sha256:1" }));
        for weak in [
            props! { "name" => "x" },
            props! { "checksum" => "" },
            props! { "checksum" => "sha256:1", "not_read" => true },
            props! { "checksum" => "sha256:1", "source_reliability" => "d" },
            props! { "checksum" => "sha256:1", "information_credibility" => " 5" },
        ] {
            assert!(!is_a_pinned_source(&weak), "{weak:?}");
        }
    }
}
