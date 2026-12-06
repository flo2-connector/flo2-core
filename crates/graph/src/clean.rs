// From reflow2 0.105.0 crates/reflow2-core/src/sanitize.rs, kept unchanged (detailed design 3, section 3).
//! The cleaning of hidden instructions out of incoming text, offered beside the write batch.
//!
//! `graph` does not call it on a write: `exchange` (an import) and `callpath` (the cleaning stage of a call) do
//! (decided 2026-12-03). Three kinds of hidden character are removed, and what was removed is reported by kind:
//!
//! - **Unicode tag characters** (U+E0001, U+E0020 to U+E007F): an invisible alphabet.
//! - **Bidirectional overrides** (U+202A to U+202E, U+2066 to U+2069): they change how text renders without
//!   changing what it says.
//! - **Hidden formatting** (zero-width space and non-joiner, the direction marks, soft hyphen, byte-order mark,
//!   Mongolian vowel separator, U+2060 to U+2064).
//!
//! The zero-width joiner (U+200D) is kept on purpose: it joins the parts of an emoji sequence. Nothing is removed
//! silently: every pass reports what it took out. No markup is stripped: a design may say `a < b`.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

/// What one cleaning pass removed, by kind.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizeReport {
    /// Unicode tag characters: effectively never innocent.
    pub unicode_tag: usize,
    /// Bidirectional override and isolate controls.
    pub bidi_control: usize,
    /// Zero-width and hidden formatting characters.
    pub hidden_formatting: usize,
}

impl SanitizeReport {
    /// Characters removed, of every kind.
    pub fn total(&self) -> usize {
        self.unicode_tag + self.bidi_control + self.hidden_formatting
    }

    /// Nothing was removed.
    pub fn is_clean(&self) -> bool {
        self.total() == 0
    }

    /// Add another pass into this one, for a tally over many texts.
    pub fn merge(&mut self, other: &SanitizeReport) {
        self.unicode_tag += other.unicode_tag;
        self.bidi_control += other.bidi_control;
        self.hidden_formatting += other.hidden_formatting;
    }

    /// One line naming the kinds removed, for a warning a person reads. Empty when clean.
    pub fn describe(&self) -> String {
        let mut parts = Vec::new();
        if self.unicode_tag > 0 {
            parts.push(format!("{} unicode tag character(s)", self.unicode_tag));
        }
        if self.bidi_control > 0 {
            parts.push(format!("{} bidi control character(s)", self.bidi_control));
        }
        if self.hidden_formatting > 0 {
            parts.push(format!(
                "{} hidden formatting character(s)",
                self.hidden_formatting
            ));
        }
        parts.join(", ")
    }
}

enum Class {
    Tag,
    Bidi,
    Hidden,
}

/// Which kind a character belongs to, or `None` for ordinary text.
fn classify(c: char) -> Option<Class> {
    match c {
        '\u{E0001}' | '\u{E0020}'..='\u{E007F}' => Some(Class::Tag),
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => Some(Class::Bidi),
        // U+200D (the zero-width joiner) is not here: it is part of emoji sequences.
        '\u{200B}'
        | '\u{200C}'
        | '\u{200E}'
        | '\u{200F}'
        | '\u{00AD}'
        | '\u{FEFF}'
        | '\u{180E}'
        | '\u{2060}'..='\u{2064}' => Some(Class::Hidden),
        _ => None,
    }
}

/// Remove the hidden characters from `input`, and say what was removed. Clean text comes back borrowed, so
/// cleaning every field of an honest document costs one pass and nothing else.
pub fn sanitize_text(input: &str) -> (Cow<'_, str>, SanitizeReport) {
    let mut report = SanitizeReport::default();
    if !input.chars().any(|c| classify(c).is_some()) {
        return (Cow::Borrowed(input), report);
    }
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match classify(c) {
            None => out.push(c),
            Some(Class::Tag) => report.unicode_tag += 1,
            Some(Class::Bidi) => report.bidi_control += 1,
            Some(Class::Hidden) => report.hidden_formatting += 1,
        }
    }
    (Cow::Owned(out), report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_is_returned_borrowed_and_untouched() {
        let (out, report) = sanitize_text("a < b, and Vec<Component>");
        assert!(matches!(out, Cow::Borrowed(_)));
        assert!(report.is_clean());
        assert_eq!(report.describe(), "");
    }

    #[test]
    fn each_kind_is_removed_and_counted() {
        let text = "ok\u{E0041}\u{E0042}\u{202E}x\u{200B}y\u{200D}z";
        let (out, report) = sanitize_text(text);
        assert_eq!(out, "okxy\u{200D}z");
        assert_eq!(
            report,
            SanitizeReport {
                unicode_tag: 2,
                bidi_control: 1,
                hidden_formatting: 1
            }
        );
        assert_eq!(
            report.describe(),
            "2 unicode tag character(s), 1 bidi control character(s), 1 hidden formatting character(s)"
        );
        let mut tally = SanitizeReport::default();
        tally.merge(&report);
        tally.merge(&report);
        assert_eq!(tally.total(), 8);
    }
}
