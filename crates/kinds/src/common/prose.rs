//! Prose that a status move may have left behind (detailed design 6, section 2, `common/prose.rs`): a status that
//! has moved past the prose written under it; a settled question whose prose, in the records it governs or its
//! own, still reads open; a decision's name that still reads open; and a prose field that swallowed the call's next
//! argument.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/prose_currency.rs` (`EXCERPT_CHARS`, `PROSE_FIELDS`,
//! `currency_note`, `excerpt`, `OPEN_QUESTION_MARKERS`, `GOVERNED_PROSE_FIELDS`, `open_question_markers`,
//! `OpenProse`, `open_prose`, `settled_question_block`, `excerpt_around`, `name_still_reads_open`), its
//! `tools/capture.rs` (`prior_status`, `governed_open_prose`) and reflow2-core `detect.rs`
//! (`name_leads_with_open`), and `tools/capture.rs`' `absorbed_markup`. Nothing here judges the prose: each block quotes
//! it and says only a person can tell.

use graph::{ById, GraphError, Properties, Reader, Value};
use serde::Serialize;

/// How much of a record's prose a block quotes (reflow2's `EXCERPT_CHARS`).
pub const EXCERPT_CHARS: usize = 240;

/// The fields a status move's prose is read from, the first non-blank one (reflow2's `PROSE_FIELDS`).
const PROSE_FIELDS: [&str; 2] = ["description", "statement"];

/// The phrases that say a question is still open (reflow2's `OPEN_QUESTION_MARKERS`).
const OPEN_QUESTION_MARKERS: [&str; 11] = [
    "not yet decided",
    "to be decided",
    "not been decided",
    "undecided",
    "still open",
    "remains open",
    "open question",
    "not settled",
    "awaiting a decision",
    "awaiting the owner",
    "proposed, awaiting",
];

/// The fields a governed record's prose is read from, the first non-blank one, before its name (reflow2's
/// `GOVERNED_PROSE_FIELDS`).
const GOVERNED_PROSE_FIELDS: [&str; 4] = ["statement", "description", "decision", "rationale"];

fn text<'a>(properties: &'a Properties, field: &str) -> Option<&'a str> {
    properties.get(field).and_then(Value::as_str)
}

/// A record's status before a move (reflow2's `prior_status`): none when the record or its status is absent.
pub fn prior_status<R: Reader + ?Sized>(
    reader: &R,
    record_type: &str,
    id: &str,
) -> Result<Option<String>, GraphError> {
    Ok(reader
        .record(record_type, id)?
        .and_then(|r| text(&r.properties, "status").map(str::to_string)))
}

/// The prose written under a status the record has since moved past (reflow2's `currency_note`, as the reply's
/// `prose_currency`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProseCurrency {
    pub field: &'static str,
    pub written_under_status: String,
    pub status_now: String,
    pub excerpt: String,
    pub note: String,
}

/// Whether the status moved past prose the call did not touch (reflow2's `currency_note`): the status the record
/// holds now differs from `prior`, and its description, or else its statement, is not blank.
pub fn prose_currency(properties: &Properties, prior: Option<&str>) -> Option<ProseCurrency> {
    let now = text(properties, "status")?;
    let prior = prior?;
    if prior == now {
        return None;
    }
    let (field, prose) = PROSE_FIELDS.iter().find_map(|f| {
        let s = text(properties, f)?;
        (!s.trim().is_empty()).then_some((*f, s))
    })?;
    Some(ProseCurrency {
        field,
        written_under_status: prior.to_string(),
        status_now: now.to_string(),
        excerpt: excerpt(prose),
        note: format!(
            "`status` moved {prior} -> {now}, and this call did not touch `{field}` — so that prose was written \
             while the status was {prior}. It is quoted above so you can judge it here rather than in another \
             call. DOES IT STILL READ TRUE? Nothing checks this: a status and a description are two claims in one \
             node, and only a person can say whether they still agree."
        ),
    })
}

/// The prose, trimmed, cut at [`EXCERPT_CHARS`] characters with reflow2's mark (`excerpt`).
fn excerpt(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= EXCERPT_CHARS {
        return trimmed.to_string();
    }
    let head: String = trimmed.chars().take(EXCERPT_CHARS).collect();
    format!("{head}… (cut at {EXCERPT_CHARS} chars)")
}

/// Which of the open-question phrases a text holds, in the list's order, case ignored (reflow2's
/// `open_question_markers`).
pub fn open_question_markers(prose: &str) -> Vec<&'static str> {
    let low = prose.to_lowercase();
    OPEN_QUESTION_MARKERS
        .iter()
        .copied()
        .filter(|m| low.contains(m))
        .collect()
}

/// A record whose prose still says a question is open (reflow2's `OpenProse`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenProse {
    pub node_id: String,
    pub node_type: String,
    pub field: &'static str,
    pub markers: Vec<&'static str>,
    pub excerpt: String,
}

/// Whether a record's prose says a question is open (reflow2's `open_prose`): its first non-blank prose field, then
/// its name, the first that holds a phrase.
pub fn open_prose(node_id: &str, node_type: &str, properties: &Properties) -> Option<OpenProse> {
    let body = GOVERNED_PROSE_FIELDS.iter().find_map(|f| {
        let s = text(properties, f)?;
        (!s.trim().is_empty()).then_some((*f, s))
    });
    let name = text(properties, "name")
        .filter(|s| !s.trim().is_empty())
        .map(|s| ("name", s));
    [body, name]
        .into_iter()
        .flatten()
        .find_map(|(field, prose)| {
            let markers = open_question_markers(prose);
            let first = *markers.first()?;
            Some(OpenProse {
                node_id: node_id.to_string(),
                node_type: node_type.to_string(),
                field,
                excerpt: excerpt_around(prose, first),
                markers,
            })
        })
}

/// The prose around the first phrase that matched, [`EXCERPT_CHARS`] characters, marked where cut (reflow2's
/// `excerpt_around`). Kept as reflow2 has it: the phrase is found in the lowercased text and its place is used in
/// the original, which differs only where lowercasing changes the number of characters.
fn excerpt_around(prose: &str, marker: &str) -> String {
    let trimmed = prose.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= EXCERPT_CHARS {
        return trimmed.to_string();
    }
    let low: Vec<char> = trimmed.to_lowercase().chars().collect();
    let m: Vec<char> = marker.chars().collect();
    let at = low
        .windows(m.len())
        .position(|w| w == m.as_slice())
        .unwrap_or(0);
    let half = EXCERPT_CHARS / 2;
    let start = at.saturating_sub(half).min(chars.len() - EXCERPT_CHARS);
    let end = start + EXCERPT_CHARS;
    let body: String = chars[start..end].iter().collect();
    let head = if start > 0 { "…" } else { "" };
    let tail = if end < chars.len() { "…" } else { "" };
    format!("{head}{body}{tail}")
}

/// The records a decision governs whose prose still reads open (reflow2's `governed_open_prose`), read by the
/// decision's incoming GOVERNED_BY links. A record whose id more than one type holds is passed over, as reflow2's
/// resolver refuses it.
pub fn governed_open_prose<R: Reader + ?Sized>(
    reader: &R,
    decision_id: &str,
) -> Result<Vec<OpenProse>, GraphError> {
    let mut hits = Vec::new();
    for link in reader.links_in(decision_id, Some("GOVERNED_BY"))? {
        let link = link?;
        let ById::One(record) = reader.record_by_id(&link.from)? else {
            continue;
        };
        if let Some(hit) = open_prose(&link.from, &record.record_type, &record.properties) {
            hits.push(hit);
        }
    }
    Ok(hits)
}

/// The reply's `settled_question_prose` (reflow2's `settled_question_block`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SettledQuestionProse {
    pub governs: Vec<OpenProse>,
    pub decision_id: String,
    pub note: String,
}

/// The block for a decision just accepted whose governed records, or its own prose, still read open; none when
/// nothing does.
pub fn settled_question_block(
    decision_id: &str,
    hits: Vec<OpenProse>,
) -> Option<SettledQuestionProse> {
    if hits.is_empty() {
        return None;
    }
    let n = hits.len();
    Some(SettledQuestionProse {
        governs: hits,
        decision_id: decision_id.to_string(),
        note: format!(
            "`{decision_id}` is now accepted, and {n} node(s) it governs still carry prose asserting the question \
             is open — quoted above with the phrase that matched, so you can judge it here rather than in another \
             call. DOES THAT PROSE STILL READ TRUE? Nothing checks this and nothing here claims the text is wrong: \
             prose that QUOTES an old question, or leaves a DIFFERENT one open, is a correct node and looks \
             identical from the outside. Only a person can tell. If it has been overtaken, the settled answer \
             belongs in the node where the next reader will meet it — a paragraph saying a question is open \
             outlives the decision that closed it, and the next session believes the paragraph."
        ),
    })
}

/// Whether a name leads with the open-question convention (reflow2-core's `name_leads_with_open`): its first word
/// is OPEN or PROPOSED in capitals, or it begins "open question" in any case.
pub fn name_leads_with_open(name: &str) -> bool {
    let t = name.trim_start();
    let first: String = t.chars().take_while(|c| c.is_alphanumeric()).collect();
    if first == "OPEN" || first == "PROPOSED" {
        return true;
    }
    t.to_lowercase().starts_with("open question")
}

/// The reply's `name_still_reads_open` (reflow2's `name_still_reads_open`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NameStillReadsOpen {
    pub name: String,
    pub status: &'static str,
    pub note: &'static str,
}

/// An accepted decision whose name still reads as an open question; none otherwise.
///
/// reflow2's note also names `what_next` among what lists decisions by name, a kept tool not served yet, so it is
/// left out until it is (interface 10, rule 7); the check of the tools' words holds this place until then. Its
/// offer to rename the decision now with `replace_text` came back when that tool was served, on 2026-12-11.
pub fn name_still_reads_open(
    name: Option<&str>,
    status: Option<&str>,
) -> Option<NameStillReadsOpen> {
    if status != Some("accepted") {
        return None;
    }
    let name = name?;
    if !name_leads_with_open(name) {
        return None;
    }
    Some(NameStillReadsOpen {
        name: name.to_string(),
        status: "accepted",
        note: "This decision is `accepted` and its NAME still begins as an open question — a copy of its status \
               written when it was one, which no settle act updates. Anything that lists decisions by name \
               (search, a hub, where-am-i) will present a settled question as open. Retitle it in the settling \
               call: pass `name` to set_decision_status. Or rename it now with replace_text on field `name`. \
               Nothing is renamed for you — the name is the owner's record.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props(pairs: &[(&str, &str)]) -> Properties {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
            .collect()
    }

    /// reflow2's `name_tests`.
    #[test]
    fn the_convention_is_matched_and_a_decision_about_opening_is_not() {
        assert!(name_leads_with_open("OPEN — does X hold?"));
        assert!(name_leads_with_open("  OPEN: which store?"));
        assert!(name_leads_with_open("Open question — which store?"));
        assert!(!name_leads_with_open("Open the API to partners"));
        assert!(!name_leads_with_open("OPENING the second site"));
        assert!(!name_leads_with_open("We keep it OPEN — for now"));
        assert!(name_still_reads_open(Some("OPEN — x?"), Some("accepted")).is_some());
        assert!(name_still_reads_open(Some("OPEN — x?"), Some("proposed")).is_none());
        assert!(name_still_reads_open(Some("OPEN — x?"), Some("deferred")).is_none());
        assert!(name_still_reads_open(Some("Chosen: x"), Some("accepted")).is_none());
    }

    #[test]
    fn a_status_move_quotes_the_prose_written_under_the_old_status() {
        let p = props(&[
            ("status", "realized"),
            ("description", "  Planned for spring.  "),
        ]);
        let note = prose_currency(&p, Some("planned")).unwrap();
        assert_eq!(note.field, "description");
        assert_eq!(note.excerpt, "Planned for spring.");
        assert!(note.note.starts_with(
            "`status` moved planned -> realized, and this call did not touch `description`"
        ));
        assert!(prose_currency(&p, Some("realized")).is_none(), "no move");
        assert!(prose_currency(&p, None).is_none(), "no prior status");
        let long = "x".repeat(300);
        let p = props(&[("status", "realized"), ("statement", &long)]);
        assert!(
            prose_currency(&p, Some("planned"))
                .unwrap()
                .excerpt
                .ends_with("… (cut at 240 chars)")
        );
    }

    #[test]
    fn open_prose_reads_the_first_prose_field_then_the_name() {
        let p = props(&[
            ("statement", "This is still open, awaiting the owner."),
            ("name", "Store"),
        ]);
        let hit = open_prose("req:a", "Requirement", &p).unwrap();
        assert_eq!(hit.field, "statement");
        assert_eq!(hit.markers, ["still open", "awaiting the owner"]);
        let p = props(&[
            ("statement", "Settled."),
            ("name", "Open question: which store?"),
        ]);
        assert_eq!(
            open_prose("req:a", "Requirement", &p).unwrap().field,
            "name"
        );
        let long = format!("{} not yet decided {}", "a".repeat(300), "b".repeat(300));
        let hit = open_prose("req:a", "Requirement", &props(&[("statement", &long)])).unwrap();
        assert!(hit.excerpt.starts_with('…') && hit.excerpt.ends_with('…'));
        assert!(hit.excerpt.contains("not yet decided"));
    }
}

/// A prose field that swallowed the tool call's next argument, so that argument never arrived (reflow2's
/// `AbsorbedMarkup`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AbsorbedMarkup {
    /// The prose field the markup landed in.
    pub field: &'static str,
    /// The arguments this tool declares, named inside that field, and absent from the call: what was lost.
    pub lost: Vec<&'static str>,
    pub note: String,
}

/// The first prose field that names, as tool-call markup, an argument of this tool the call did not give (reflow2's
/// `capture::absorbed_markup`). It keys on the loss, not on the markup, so prose that quotes markup on purpose is
/// not flagged; it warns and never refuses. `fields` is each prose argument of the tool with what the call gave.
pub fn absorbed_markup(fields: &[(&'static str, Option<&str>)]) -> Option<AbsorbedMarkup> {
    for (field, value) in fields {
        let Some(value) = value else { continue };
        let lost: Vec<&'static str> = fields
            .iter()
            .filter(|(_, v)| v.is_none())
            .map(|(name, _)| *name)
            .filter(|name| {
                value.contains(&format!("<parameter name=\"{name}\""))
                    || value.contains(&format!("<{name}>"))
                    || value.contains(&format!("</{name}>"))
            })
            .collect();
        if !lost.is_empty() {
            let names = lost.join("`, `");
            return Some(AbsorbedMarkup {
                field,
                note: format!(
                    "`{field}` CONTAINS WHAT LOOKS LIKE THE OPENING OF `{names}`, AND `{names}` DID NOT ARRIVE — so \
                     this call probably malformed its own tool-call markup and that parameter was swallowed into the \
                     prose. THE NODE WAS WRITTEN ANYWAY and is exactly as you see it; nothing was refused. Read \
                     `{field}` back: if it ends in tool-call markup, re-send this call with `{names}` as its own \
                     parameter. A node whose `{names}` is missing because it was swallowed reads as one somebody \
                     chose not to write, and no detector can tell those apart."
                ),
                lost,
            });
        }
    }
    None
}
