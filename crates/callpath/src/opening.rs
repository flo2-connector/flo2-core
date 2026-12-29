//! The answer to a new connection (detailed design 12, "A connection opens"; file `opening.rs`).
//!
//! The program's own name and version; the protocol version, chosen by the SDK as reflow2 0.105.0's
//! does by default (a client's own version when it is a known one, otherwise the newest); and the
//! opening text. Nothing is written when a connection opens (choice P4).

use rmcp::model::{Implementation, InitializeResult, ServerCapabilities};

use crate::session::WayOfRunning;

/// The program's name, as a client sees it on a person's own machine.
pub(crate) const PROGRAM_NAME: &str = "flo2-core";

/// reflow2's warning for a design held only in memory, in its words, first in the opening text.
pub(crate) const HELD_IN_MEMORY: &str = "🛑 THIS DESIGN IS EPHEMERAL. It lives only in this server's memory and is GONE \
     when the process stops — nothing is written to disk and nothing will be \
     recovered. Anything you want to keep must be written out with `export_graph` and \
     a `path` before this server stops. This is a scratch or measurement surface, not \
     a design under version control.\n\n";

/// What makes a hosted program one served for others, in reflow2's phrase for `--registry-root` (`caller.rs`,
/// `CallerRule::for_serving`).
pub(crate) const SERVED_FOR_OTHERS: &str = "`--registry-root` serves designs for other people";

/// The line a session is told first after any warning, on how the caller is established, in reflow2 0.105.0's words
/// (`caller.rs`, `handshake_note`): behind the trusted gateway, its name, which flo2.io's upgrade check reads in the
/// opening (`ops/flo2-reflow2-upgrade`, `BEHIND A TRUSTED GATEWAY (\`flo2.io\`)`); hosted with none named, that
/// nothing can be signed or settled; on a person's own machine, nothing. reflow2's line for a server that checks
/// signed tokens is not carried (interface 12).
pub(crate) fn caller_note(way: &WayOfRunning) -> String {
    match way {
        WayOfRunning::OwnMachine => String::new(),
        WayOfRunning::Hosted {
            gateway: Some(name),
        } => format!(
            "🔏 SERVED FOR OTHERS BEHIND A TRUSTED GATEWAY (`{name}`), which names the caller on each call. Every \
             signature a call writes (AUTHORED_BY, author or approver) is the caller's own: one naming anyone else is \
             REFUSED, and nothing is written. Sign as yourself.\n\n"
        ),
        WayOfRunning::Hosted { gateway: None } => format!(
            "🔏 SERVED FOR OTHERS ({SERVED_FOR_OTHERS}) WITHOUT KNOWING WHO IS CALLING: reads and proposals work, and \
             nothing can be signed or settled (an approver, an accepted or deferred decision, a requirement past \
             proposed, a rule's `enforced`) — each is REFUSED, and nothing is written.\n\n"
        ),
    }
}

/// The answer to a new connection. `fixed` is the opening text's fixed part, which `tools` makes from what `skills`
/// holds and hands over beside the tool list (interface 16, section 2; since build 6 of 8, step 3). The lines that
/// depend on how the program runs go in front of it, in reflow2's order: a design held only in memory is warned of
/// first, then, hosted, how the caller is established (since build 7 of 8, step 4).
pub(crate) fn answer(
    program_version: &str,
    fixed: Option<&str>,
    held_in_memory: bool,
    way: &WayOfRunning,
) -> InitializeResult {
    let mut text = String::new();
    if held_in_memory {
        text.push_str(HELD_IN_MEMORY);
    }
    text.push_str(&caller_note(way));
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

    fn hosted(gateway: Option<&str>) -> WayOfRunning {
        WayOfRunning::Hosted {
            gateway: gateway.map(str::to_string),
        }
    }

    fn connection(way: WayOfRunning) -> crate::session::Connection {
        crate::session::Connection {
            way,
            allows: crate::session::Allows {
                open_files: false,
                reach_out: false,
                read_only: false,
            },
            protocol_version: None,
            client: None,
            program_version: "0.1.0",
            program_stale: None,
            through_shell: false,
            working_folder: None,
            design_folder: None,
            export_note: None,
            serves_many: true,
            machine: "a-machine".into(),
        }
    }

    #[test]
    fn the_answer_names_the_program_and_offers_tools() {
        let v =
            serde_json::to_value(answer("0.1.0", None, false, &WayOfRunning::OwnMachine)).unwrap();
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
        let own = connection(WayOfRunning::OwnMachine);
        let v = serde_json::to_value(program.opening(&own, false)).unwrap();
        assert_eq!(v["instructions"], tools::opening::fixed_text());
        let v = serde_json::to_value(program.opening(&own, true)).unwrap();
        assert_eq!(
            v["instructions"],
            format!("{HELD_IN_MEMORY}{}", tools::opening::fixed_text())
        );
    }

    /// Hosted, the opening says how the caller is established, word for word as reflow2 0.105.0's `handshake_note`
    /// says it, after any warning and before the fixed part, as reflow2's `handshake_instructions` orders them; the
    /// gateway's line holds what flo2.io's upgrade check looks for (build 7 of 8, step 4).
    #[test]
    fn hosted_the_opening_says_how_the_caller_is_established_in_reflow2s_words() {
        let program = crate::Program::new("0.1.0").unwrap();
        let behind =
            serde_json::to_value(program.opening(&connection(hosted(Some("flo2.io"))), false))
                .unwrap();
        let text = behind["instructions"].as_str().unwrap();
        let gateway_line = "🔏 SERVED FOR OTHERS BEHIND A TRUSTED GATEWAY (`flo2.io`), which names the caller on each \
             call. Every signature a call writes (AUTHORED_BY, author or approver) is the caller's own: one naming \
             anyone else is REFUSED, and nothing is written. Sign as yourself.\n\n";
        assert_eq!(
            text,
            format!("{gateway_line}{}", tools::opening::fixed_text())
        );
        assert!(text.contains("BEHIND A TRUSTED GATEWAY (`flo2.io`)"));

        let none = serde_json::to_value(program.opening(&connection(hosted(None)), false)).unwrap();
        assert_eq!(
            none["instructions"].as_str().unwrap(),
            format!(
                "🔏 SERVED FOR OTHERS (`--registry-root` serves designs for other people) WITHOUT KNOWING WHO IS \
                 CALLING: reads and proposals work, and nothing can be signed or settled (an approver, an accepted \
                 or deferred decision, a requirement past proposed, a rule's `enforced`) — each is REFUSED, and \
                 nothing is written.\n\n{}",
                tools::opening::fixed_text()
            )
        );
        // After the warning for a design held in memory, as reflow2 orders them.
        let both = answer("0.1.0", Some("rest"), true, &hosted(Some("flo2.io")));
        let both = serde_json::to_value(both).unwrap();
        assert_eq!(
            both["instructions"].as_str().unwrap(),
            format!("{HELD_IN_MEMORY}{gateway_line}rest")
        );
    }

    #[test]
    fn a_design_held_in_memory_is_warned_of_first() {
        let v = serde_json::to_value(answer(
            "0.1.0",
            Some("rest"),
            true,
            &WayOfRunning::OwnMachine,
        ))
        .unwrap();
        let text = v["instructions"].as_str().unwrap();
        assert!(text.starts_with("🛑 THIS DESIGN IS EPHEMERAL."));
        assert!(text.ends_with("rest"));
    }
}
