//! The answer to a new connection (detailed design 12, "A connection opens"; file `opening.rs`).
//!
//! The program's own name and version; the protocol version, chosen by the SDK as reflow2 0.105.0's
//! does by default (a client's own version when it is a known one, otherwise the newest); and the
//! opening text. Nothing is written when a connection opens (choice P4).

use rmcp::model::{Implementation, InitializeResult, ServerCapabilities};

/// The program's name, as a client sees it on a person's own machine.
pub(crate) const PROGRAM_NAME: &str = "flo2-core";

/// reflow2's warning for a design held only in memory, in its words, first in the opening text.
pub(crate) const HELD_IN_MEMORY: &str = "🛑 THIS DESIGN IS EPHEMERAL. It lives only in this server's memory and is GONE \
     when the process stops — nothing is written to disk and nothing will be \
     recovered. Anything you want to keep must be written out with `export_graph` and \
     a `path` before this server stops. This is a scratch or measurement surface, not \
     a design under version control.\n\n";

/// The answer to a new connection. `fixed` is the opening text's fixed part, which `tools` makes from what `skills`
/// holds and hands over beside the tool list (interface 16, section 2; since build 6 of 8, step 3). The lines that
/// depend on how the program runs go in front of it: on a person's own machine, a design held only in memory is
/// warned of first, and nothing else is added there.
pub(crate) fn answer(
    program_version: &str,
    fixed: Option<&str>,
    held_in_memory: bool,
) -> InitializeResult {
    let mut text = String::new();
    if held_in_memory {
        text.push_str(HELD_IN_MEMORY);
    }
    if let Some(fixed) = fixed {
        text.push_str(fixed);
    }
    let result = InitializeResult::new(ServerCapabilities::builder().enable_tools().build())
        .with_server_info(Implementation::new(PROGRAM_NAME, program_version));
    if text.is_empty() {
        result
    } else {
        result.with_instructions(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_names_the_program_and_offers_tools() {
        let v = serde_json::to_value(answer("0.1.0", None, false)).unwrap();
        assert_eq!(v["serverInfo"]["name"], "flo2-core");
        assert_eq!(v["serverInfo"]["version"], "0.1.0");
        assert!(v["capabilities"]["tools"].is_object());
        assert!(v.get("instructions").is_none());
    }

    /// The fixed part is what `tools` hands over (interface 16, rule 6: `callpath` never asks `skills`), and on a
    /// person's own machine the only line put in front of it is the warning for a design held in memory, as reflow2
    /// 0.105.0 puts it (`crates/tools/tests/reflow2_skills_and_instructions.rs` sets the fixed part beside reflow2's).
    #[test]
    fn the_opening_text_is_the_fixed_part_with_the_warning_in_front_when_held_in_memory() {
        let program = crate::Program::new("0.1.0").unwrap();
        let v = serde_json::to_value(program.opening(false)).unwrap();
        assert_eq!(v["instructions"], tools::opening::fixed_text());
        let v = serde_json::to_value(program.opening(true)).unwrap();
        assert_eq!(
            v["instructions"],
            format!("{HELD_IN_MEMORY}{}", tools::opening::fixed_text())
        );
    }

    #[test]
    fn a_design_held_in_memory_is_warned_of_first() {
        let v = serde_json::to_value(answer("0.1.0", Some("rest"), true)).unwrap();
        let text = v["instructions"].as_str().unwrap();
        assert!(text.starts_with("🛑 THIS DESIGN IS EPHEMERAL."));
        assert!(text.ends_with("rest"));
    }
}
