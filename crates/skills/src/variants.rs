//! The hosted or local version of a line that differs where the program runs (detailed design 10, section 2):
//! reflow2's marking, kept.
//!
//! Drawn from reflow2 0.105.0's `skill_variants.rs`. A line that reads differently when the program is served for
//! others is written both ways in its text, between three markers each on a line of its own:
//!
//! ```text
//! <!-- reflow2:local -->
//! the line as it reads on a person's own machine
//! <!-- reflow2:hosted -->
//! the line as it reads behind flo2.io
//! <!-- reflow2:end -->
//! ```
//!
//! A text with no marked block is served as it is, byte for byte. Of the sixteen texts only build-gate holds one, as
//! reflow2's ci-gate does: how the committed export is made, on a person's own machine and on a server run for
//! others.
//! `build.rs` reads this file too, and refuses a malformed marking (`crate::check::problems`).

/// The marker that opens a block, and its local side.
pub const LOCAL: &str = "<!-- reflow2:local -->";
/// The marker that starts a block's hosted side.
pub const HOSTED: &str = "<!-- reflow2:hosted -->";
/// The marker that closes a block.
pub const END: &str = "<!-- reflow2:end -->";

/// Where a line stands, as the text is read.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum In {
    Both,
    Local,
    Hosted,
}

/// The text as it reads where it is served: each marked block's lines for that side, the markers gone.
pub fn render(text: &str, hosted: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = In::Both;
    for line in text.split_inclusive('\n') {
        match line.trim_end_matches(['\n', '\r']) {
            LOCAL => at = In::Local,
            HOSTED => at = In::Hosted,
            END => at = In::Both,
            _ => {
                let keep = match at {
                    In::Both => true,
                    In::Local => !hosted,
                    In::Hosted => hosted,
                };
                if keep {
                    out.push_str(line);
                }
            }
        }
    }
    out
}

/// Whether a text has a marked block at all.
pub fn has_variants(text: &str) -> bool {
    text.lines().any(|l| l == LOCAL)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MARKED: &str = "a\n<!-- reflow2:local -->\nhere\n<!-- reflow2:hosted -->\nthere\n<!-- reflow2:end -->\nb\n";

    #[test]
    fn each_side_reads_its_own_lines_and_neither_reads_a_marker() {
        assert_eq!(render(MARKED, false), "a\nhere\nb\n");
        assert_eq!(render(MARKED, true), "a\nthere\nb\n");
        assert!(has_variants(MARKED));
    }

    #[test]
    fn unmarked_text_is_served_unchanged_both_ways() {
        let plain = "---\nname: x\n---\nbody\nno newline at the end";
        assert_eq!(render(plain, false), plain);
        assert_eq!(render(plain, true), plain);
        assert!(!has_variants(plain));
    }
}
