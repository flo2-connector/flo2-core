//! One tool from the shell (detailed design 13, choice R8): `--call TOOL --args JSON|-|@PATH`.
//!
//! The call goes through `callpath`, as on a person's own machine. The reply's structured content is
//! printed as one line of JSON. The exit codes are reflow2 0.105.0's, measured from its shell on
//! 2026-12-05 on a scratch store:
//!
//! - 0: a reply;
//! - 2: a reply marked as an error (arguments that do not fit are one: reflow2 prints the refusal as
//!   a JSON string and ends with 2), and a command line the parser cannot read (the parser's own);
//! - 1: anything refused before the tool ran (an unknown tool, a handler's refusal, `--args` that
//!   is not JSON), with the words on the error stream after `Error: `.

use std::io::Read as _;
use std::path::Path;

use callpath::Program;
use callpath::session::Counts;
use serde_json::{Map, Value};

use crate::local::{OwnDesign, call};

/// How a shell call ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// A reply.
    Reply,
    /// A reply marked as an error.
    ErrorReply,
    /// Refused before the tool ran.
    Refused,
}

impl Ending {
    /// The program's exit code.
    pub fn code(self) -> u8 {
        match self {
            Ending::Reply => 0,
            Ending::ErrorReply => 2,
            Ending::Refused => 1,
        }
    }
}

/// The arguments of `--args`: JSON text, `-` for the input, or `@PATH` for a file. No `--args` is an
/// empty object. Arguments that are not one JSON object are refused in reflow2's words.
pub fn read_arguments(args: Option<&str>) -> Result<Map<String, Value>, String> {
    let text = match args {
        None => return Ok(Map::new()),
        Some("-") => {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|e| format!("--args - could not read the input: {e}"))?;
            text
        }
        Some(arg) => match arg.strip_prefix('@') {
            Some(path) => std::fs::read_to_string(Path::new(path))
                .map_err(|e| format!("--args @{path} could not be read: {e}"))?,
            None => arg.to_string(),
        },
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(format!("--args is not a JSON object: {}", text.trim())),
        Err(e) => Err(format!("--args is not JSON ({e}): {}", text.trim())),
    }
}

/// The one line a reply is printed as: its structured content, or, with none, its text as a JSON
/// string (as reflow2 prints a refusal of arguments that do not fit).
pub fn printed(result: &Value) -> String {
    if let Some(structured) = result.get("structuredContent").filter(|v| !v.is_null()) {
        return structured.to_string();
    }
    let text: Vec<&str> = result
        .get("content")
        .and_then(Value::as_array)
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(|b| b.get("text").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    Value::String(text.join("\n")).to_string()
}

/// One call from the shell: printed, and how it ended. The design is made by a write, never by a read
/// (detailed design 13, choice R2).
pub fn run(
    program: &Program,
    own: &OwnDesign,
    tool: &str,
    args: Option<&str>,
    read_only: bool,
) -> Ending {
    let args = match read_arguments(args) {
        Ok(args) => args,
        Err(words) => return refused(&words),
    };
    let connection = crate::session::own_machine(read_only, true);
    let facts = crate::session::facts_on_own_machine(None);
    if program.writes(tool).is_none() {
        // reflow2's shell words for a tool it does not serve, with the served tools named.
        return refused(&format!(
            "no tool named `{tool}` is served. --call takes a served tool name;{}",
            callpath::reply::where_to_look().trim_start_matches('.')
        ));
    }
    let ending = match call(
        program,
        own,
        tool,
        Some(args),
        &connection,
        &facts,
        &Counts::default(),
    ) {
        Ok(result) => {
            let ending = if result.is_error == Some(true) {
                Ending::ErrorReply
            } else {
                Ending::Reply
            };
            match serde_json::to_value(&result) {
                Ok(value) => println!("{}", printed(&value)),
                Err(e) => return refused(&format!("the reply could not be printed: {e}")),
            }
            ending
        }
        Err(e) => refused(&e.message),
    };
    if let Err(why) = own.close() {
        eprintln!("Error: {why}");
        return Ending::Refused;
    }
    ending
}

fn refused(words: &str) -> Ending {
    eprintln!("Error: {words}");
    Ending::Refused
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_exit_codes_are_reflow2s() {
        assert_eq!(Ending::Reply.code(), 0);
        assert_eq!(Ending::ErrorReply.code(), 2);
        assert_eq!(Ending::Refused.code(), 1);
    }

    #[test]
    fn arguments_come_as_json_or_from_a_file_and_must_be_one_object() {
        assert_eq!(read_arguments(None).unwrap(), Map::new());
        assert_eq!(
            read_arguments(Some(r#"{"id":"req:a"}"#)).unwrap()["id"],
            "req:a"
        );
        let not_json = read_arguments(Some("not json")).unwrap_err();
        assert!(
            not_json
                .starts_with("--args is not JSON (expected ident at line 1 column 2): not json"),
            "{not_json}"
        );
        assert!(read_arguments(Some("[1]")).is_err());
        let dir = std::env::temp_dir().join(format!("flo2-core-shell-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("args.json");
        std::fs::write(&file, r#"{"id":"req:b"}"#).unwrap();
        assert_eq!(
            read_arguments(Some(&format!("@{}", file.display()))).unwrap()["id"],
            "req:b"
        );
        std::fs::remove_file(&file).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn a_reply_prints_its_structured_content_and_a_refusal_its_text() {
        let reply = json!({"structuredContent": {"node": null}, "content": [{"type": "text", "text": "x"}]});
        assert_eq!(printed(&reply), r#"{"node":null}"#);
        let refusal = json!({"content": [{"type": "text", "text": "`get_node` was refused"}], "isError": true});
        assert_eq!(printed(&refusal), r#""`get_node` was refused""#);
    }
}
