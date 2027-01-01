//! How a name, an id and a piece of text are written in SysML, and a name for each thing that no other beside it has.
//!
//! An element goes by two names: its id, as the short name in `<'…'>`, and its own name. Everything here refers to an
//! element by its id, which only one record has. The one exception is a port's type, which the standard looks up by name.

use std::collections::BTreeSet;

/// The names this module and the standard's library use where a design's own names could hide them: nothing of a design's
/// is called one of these.
const OURS: &[&str] = &[
    super::gather::REQUIREMENTS,
    super::gather::OUTSIDE_RULES,
    super::gather::INTERFACES,
    super::gather::FUNCTIONS,
    super::gather::STRUCTURE,
    super::gather::PLACES,
    super::gather::PEOPLE,
    super::gather::CHECKS,
    super::gather::LINKS,
    super::gather::NOTES,
    "actual",
    "limit",
    "contribution",
    "ISQ",
    "SI",
    "USCustomaryUnits",
    "ModelingMetadata",
    "RiskMetadata",
    "CauseAndEffect",
    "VerificationCases",
    // What every part and every action has already.
    "self",
    "start",
    "done",
];

/// `words` on one line, with what a name cannot hold made a space.
fn one_line(words: &str) -> String {
    words
        .split(|c: char| c.is_control() || c.is_whitespace())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A name in quotes.
pub(crate) fn quoted(name: &str) -> String {
    format!("'{}'", name.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// An id as the short name of its element.
pub(crate) fn short(id: &str) -> String {
    let id = one_line(id);
    if OURS.contains(&id.as_str()) {
        format!("{id} (id)")
    } else {
        id
    }
}

/// A text value in quotes.
pub(crate) fn string(words: &str) -> String {
    let mut out = String::with_capacity(words.len() + 2);
    out.push('"');
    for c in words.trim().chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Words as a `doc`, which ends at the first `*/`.
pub(crate) fn doc(words: &str) -> String {
    let words: String = words
        .trim()
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect();
    let mut safe = words.replace("*/", "* /");
    if safe.ends_with('*') {
        safe.push(' ');
    }
    format!("doc /* {safe} */")
}

/// The names taken in one namespace.
#[derive(Debug, Default)]
pub(crate) struct Taken(BTreeSet<String>);

impl Taken {
    /// Take the short names first, so that no name is another element's id.
    pub(crate) fn ids<'a>(ids: impl Iterator<Item = &'a str>) -> Self {
        Taken(ids.map(short).collect())
    }

    /// A name for the element `id`, called `name` in the design: that name when it is free here, and otherwise the name
    /// with the id behind it. The second answer says whether it is the name as it was.
    pub(crate) fn name(&mut self, name: &str, id: &str) -> (String, bool) {
        let name = one_line(name);
        if !name.is_empty() && !OURS.contains(&name.as_str()) && self.0.insert(name.clone()) {
            return (name, true);
        }
        let with_id = match name.is_empty() {
            true => format!("({})", one_line(id)),
            false => format!("{name} ({})", one_line(id)),
        };
        (self.numbered(&with_id), name.is_empty())
    }

    /// `name`, or `name 2`, `name 3` when it is taken: for the names this module gives.
    pub(crate) fn numbered(&mut self, name: &str) -> String {
        let name = one_line(name);
        let mut n = 1_u64;
        loop {
            let tried = if n == 1 {
                name.clone()
            } else {
                format!("{name} {n}")
            };
            if !OURS.contains(&tried.as_str()) && self.0.insert(tried.clone()) {
                return tried;
            }
            n += 1;
        }
    }
}
