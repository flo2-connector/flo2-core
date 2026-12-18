//! The checks of the texts made when the program is built (detailed design 10, sections 2 and 5).
//!
//! `build.rs` reads this file and fails the build when a text names, in backquotes, one of reflow2 0.105.0's tool
//! names that is not listed: not one of the kept tools, not one of the names `draw_edges` takes as items, and not
//! one of the argument names below (choice S2; interface 16, rule 3); or when its marking of hosted and local lines
//! is malformed (reflow2's `problems`). The lib reads it only for its tests.

use std::collections::BTreeSet;

use crate::variants::{END, HOSTED, In, LOCAL};

/// reflow2 tool names a text uses as the name of an argument, never as a tool: the name, and whose argument it is.
/// The skill text changes, section 1, leaves an argument's name as it is (`verifies`, `answers`); `answers` is also
/// a `draw_edges` item, so it passes as one.
pub const ARGUMENTS: &[(&str, &str)] = &[(
    "verifies",
    "the argument of `add_verification` that names what a check verifies",
)];

/// Every backquoted word of `text` that is one of reflow2's tool names and is not `listed`, each with its line, in
/// the order found. A backquoted span is read within its line, as Markdown writes one; each word in it is read, so
/// `` `propagate_from` `` and `` `get_skill root-cause` `` are both read.
pub fn unlisted(
    text: &str,
    reflow2: &BTreeSet<String>,
    listed: &BTreeSet<String>,
) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        for span in line.split('`').skip(1).step_by(2) {
            for word in span.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
                if reflow2.contains(word) && !listed.contains(word) {
                    out.push((i + 1, word.to_string()));
                }
            }
        }
    }
    out
}

/// What is wrong with a text's marking, each with its line: empty when it is well formed (reflow2's `problems`).
pub fn problems(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    // The block open, if one is: the line it opened at, the side being read, and how many lines each side holds.
    let mut open: Option<(usize, In, usize, usize)> = None;
    let mut frontmatter_end = 0;
    let lines: Vec<&str> = text.lines().collect();
    if lines.first() == Some(&"---") {
        frontmatter_end = lines
            .iter()
            .skip(1)
            .position(|l| *l == "---")
            .map_or(0, |p| p + 2);
    }
    for (i, line) in lines.iter().enumerate() {
        let n = i + 1;
        let marker = matches!(*line, LOCAL | HOSTED | END);
        if !marker && line.contains("<!-- reflow2:") {
            out.push(format!(
                "line {n}: a reflow2 marker must stand alone on its line, exactly as written: {line:?}"
            ));
            continue;
        }
        if marker && i < frontmatter_end {
            out.push(format!("line {n}: a marker inside the frontmatter"));
            continue;
        }
        match (*line, open) {
            (LOCAL, None) => open = Some((n, In::Local, 0, 0)),
            (LOCAL, Some((at, ..))) => out.push(format!(
                "line {n}: a block opened inside the one opened at line {at}"
            )),
            (HOSTED, Some((at, In::Local, l, h))) => open = Some((at, In::Hosted, l, h)),
            (HOSTED, _) => out.push(format!(
                "line {n}: `{HOSTED}` with no `{LOCAL}` open before it"
            )),
            (END, Some((at, In::Hosted, l, h))) => {
                if l == 0 && h == 0 {
                    out.push(format!("line {at}: a block with nothing on either side"));
                }
                open = None;
            }
            (END, _) => out.push(format!(
                "line {n}: `{END}` with no `{LOCAL}` … `{HOSTED}` before it"
            )),
            (_, Some((at, side, l, h))) if !line.trim().is_empty() => {
                open = Some(match side {
                    In::Local => (at, side, l + 1, h),
                    _ => (at, side, l, h + 1),
                });
            }
            _ => {}
        }
    }
    if let Some((at, ..)) = open {
        out.push(format!(
            "line {at}: a block that is never closed with `{END}`"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::variants::render;

    const MARKED: &str = "a\n<!-- reflow2:local -->\nhere\n<!-- reflow2:hosted -->\nthere\n<!-- reflow2:end -->\nb\n";

    #[test]
    fn a_well_formed_marking_has_no_problem() {
        assert!(problems(MARKED).is_empty(), "{:?}", problems(MARKED));
    }

    #[test]
    fn a_side_may_be_empty_and_a_block_may_not_be() {
        let local_only =
            "<!-- reflow2:local -->\nstep\n<!-- reflow2:hosted -->\n<!-- reflow2:end -->\n";
        assert!(problems(local_only).is_empty());
        assert_eq!(render(local_only, true), "");
        let empty = "<!-- reflow2:local -->\n\n<!-- reflow2:hosted -->\n<!-- reflow2:end -->\n";
        assert_eq!(problems(empty).len(), 1);
    }

    #[test]
    fn a_malformed_marking_is_named_by_line() {
        for (text, said) in [
            ("<!-- reflow2:local -->\nx\n", "never closed"),
            (
                "<!-- reflow2:hosted -->\nx\n<!-- reflow2:end -->\n",
                "no `<!-- reflow2:local -->`",
            ),
            (
                "<!-- reflow2:local -->\n<!-- reflow2:local -->\n",
                "opened inside",
            ),
            ("x <!-- reflow2:local -->\n", "stand alone"),
            (
                "---\n<!-- reflow2:local -->\n---\n",
                "inside the frontmatter",
            ),
            ("<!-- reflow2:end -->\n", "with no"),
        ] {
            let found = problems(text);
            assert!(
                found.iter().any(|p| p.contains(said)),
                "{text:?}: {found:?}"
            );
        }
    }

    fn set(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|n| (*n).to_string()).collect()
    }

    /// Three of reflow2's tool names: one kept, one `draw_edges` item, and one flo2-core does not keep.
    fn reflow2() -> BTreeSet<String> {
        set(&["get_node", "satisfies", "add_flow", "verifies"])
    }

    fn listed() -> BTreeSet<String> {
        let mut listed = set(&["get_node", "satisfies"]);
        listed.extend(ARGUMENTS.iter().map(|(name, _)| (*name).to_string()));
        listed
    }

    #[test]
    fn a_text_naming_a_tool_that_is_not_listed_fails_with_its_line_and_name() {
        let bad = "Read it with `get_node`.\nThen call `add_flow` and draw a `satisfies` item.\n";
        assert_eq!(
            unlisted(bad, &reflow2(), &listed()),
            vec![(2, "add_flow".to_string())]
        );
    }

    #[test]
    fn a_draw_edges_item_an_argument_and_a_bare_word_pass() {
        let good = "A `satisfies` item of `draw_edges`; `add_verification` with `verifies`.\nadd_flow, unquoted, is a word.\n";
        assert!(unlisted(good, &reflow2(), &listed()).is_empty());
        for (name, why) in ARGUMENTS {
            assert!(!why.is_empty(), "{name} says whose argument it is");
        }
    }

    #[test]
    fn each_word_of_a_span_is_read() {
        assert_eq!(
            unlisted("`get_node then add_flow`\n", &reflow2(), &listed()),
            vec![(1, "add_flow".to_string())]
        );
    }
}
