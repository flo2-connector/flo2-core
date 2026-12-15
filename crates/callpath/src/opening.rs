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

/// The answer to a new connection. `fixed` is the opening text's fixed part, which `tools` takes
/// from `skills` (interface 16; not in build 1, so `None` until then).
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

    #[test]
    fn a_design_held_in_memory_is_warned_of_first() {
        let v = serde_json::to_value(answer("0.1.0", Some("rest"), true)).unwrap();
        let text = v["instructions"].as_str().unwrap();
        assert!(text.starts_with("🛑 THIS DESIGN IS EPHEMERAL."));
        assert!(text.ends_with("rest"));
    }
}
