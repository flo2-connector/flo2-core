//! One tool from the shell (detailed design 13, choice R8): `--call TOOL --args JSON|-|@PATH`; and `--import
//! FILE|-`, which runs the `import_graph` tool, so the shell's import checks and refuses what the tool does.
//!
//! The call goes through `callpath`, as on a person's own machine: in the holder when one holds the design
//! (choice R7), and on the design this program opens itself otherwise, waiting its turn when another process has the
//! store; a call from the shell never starts a holder.
//! The reply's structured content is printed as one line of JSON. The exit codes are reflow2 0.105.0's, measured
//! from its shell on 2026-12-05 on a scratch store:
//!
//! - 0: a reply;
//! - 2: a reply marked as an error (arguments that do not fit are one: reflow2 prints the refusal as
//!   a JSON string and ends with 2), and a command line the parser cannot read (the parser's own);
//! - 1: anything refused before the tool ran (an unknown tool, a handler's refusal, `--args` that
//!   is not JSON), with the words on the error stream after `Error: `.

use std::io::Read as _;
use std::path::Path;
use std::time::Instant;

use callpath::session::Counts;
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value};

use crate::below::Below;
use crate::holder::{ASK_AGAIN, OneCall, WAIT};
use crate::local::{Asking, Making, NotOpened, OwnDesign, call};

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

/// Where the shell's call goes: the design at `place`, as `making` and `read_only` allow.
#[derive(Debug, Clone, Copy)]
pub struct Design<'a> {
    /// The place as the command line gave it, or the default.
    pub place: &'a Path,
    /// When a design may be made there.
    pub making: Making,
    /// `--read-only`.
    pub read_only: bool,
}

/// One call from the shell, through the holder when one holds the design, and on the design opened here otherwise,
/// which is closed again before the answer is handed back: `Err` is refused before the tool ran.
///
/// Another process may have the store for a moment, most often another call from the shell. So this asks again until it
/// is free, for as long as the holder waits for the same, and knocks for a holder each time, since one may have started
/// meanwhile. Nothing of the call has run by then, so asking again repeats nothing.
pub fn one_call<B: Below>(
    below: &B,
    design: Design<'_>,
    tool: &str,
    args: Map<String, Value>,
) -> Result<Result<CallToolResult, ErrorData>, String> {
    let until = Instant::now() + WAIT;
    let own = loop {
        let turn = match crate::holder::one_call(design.place, tool, &args, design.read_only) {
            OneCall::Answered(answer) => return Ok(answer),
            OneCall::Refused(words) => return Err(words),
            OneCall::NoHolder(turn) => turn,
        };
        let own = OwnDesign::waiting(
            below.clone(),
            design.place.to_path_buf(),
            design.making,
            design.read_only,
        )
        .in_turn(turn);
        match own.open_now(design.making == Making::AtStart) {
            Ok(()) => break own,
            Err(NotOpened::Held(_)) if Instant::now() < until => std::thread::sleep(ASK_AGAIN),
            Err(why) => return Err(why.words()),
        }
    };
    let connection = crate::session::own_machine(design.read_only, true);
    let facts = crate::session::facts_on_own_machine(None);
    let counts = Counts::default();
    let asking = Asking {
        place: design.place,
        connection: &connection,
        facts: &facts,
        counts: &counts,
    };
    let answer = call(&own, tool, Some(args), &asking);
    own.close()?;
    Ok(answer)
}

/// One call from the shell: printed, and how it ended. The design is made by a write, never by a read
/// (detailed design 13, choice R2).
pub fn run<B: Below>(below: &B, design: Design<'_>, tool: &str, args: Option<&str>) -> Ending {
    let args = match read_arguments(args) {
        Ok(args) => args,
        Err(words) => return refused(&words),
    };
    if below.writes(tool).is_none() {
        // reflow2's shell words for a tool it does not serve, with the served tools named.
        return refused(&format!(
            "{} --call takes a served tool name;{}",
            below.not_served(tool),
            below.where_to_look().trim_start_matches('.')
        ));
    }
    match one_call(below, design, tool, args) {
        Err(words) => refused(&words),
        Ok(Ok(result)) => {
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
        Ok(Err(e)) => refused(&e.message),
    }
}

/// `--import FILE` (or `-`, the input): the `import_graph` tool through `callpath`, with the path, or with the
/// document read from the input; what it did said on the error stream in reflow2's lines, with this program's
/// name. Nothing is printed on the output.
pub fn import<B: Below>(below: &B, design: Design<'_>, source: &str, accept_newer: bool) -> Ending {
    let mut args = Map::new();
    if source == "-" {
        let mut raw = String::new();
        if let Err(e) = std::io::stdin().read_to_string(&mut raw) {
            return refused(&format!(
                "failed to read the design from stdin\n\nCaused by:\n    {e}"
            ));
        }
        match serde_json::from_str::<Value>(&raw) {
            Ok(Value::Object(document)) => {
                args.insert("document".into(), Value::Object(document));
            }
            Ok(_) => {
                return refused(
                    "stdin is not a flo2-core or reflow2 export document\n\nCaused by:\n    not one JSON object",
                );
            }
            Err(e) => {
                return refused(&format!(
                    "stdin is not a flo2-core or reflow2 export document\n\nCaused by:\n    {e}"
                ));
            }
        }
    } else {
        args.insert("path".into(), Value::String(source.to_string()));
    }
    if accept_newer {
        args.insert("accept_newer".into(), Value::Bool(true));
    }
    match one_call(below, design, "import_graph", args) {
        Err(words) => refused(&words),
        Ok(Ok(result)) => match serde_json::to_value(&result) {
            Ok(value) if result.is_error != Some(true) => {
                let report = value.get("structuredContent").cloned().unwrap_or_default();
                say_what_landed(&report, design.place);
                Ending::Reply
            }
            Ok(value) => refused(printed(&value).trim_matches('"')),
            Err(e) => refused(&format!("the reply could not be printed: {e}")),
        },
        // An import the document's faults refuse reads as reflow2's did: the import failed, caused by them.
        Ok(Err(e)) if e.message.starts_with("Validation error on GraphExport") => {
            refused(&format!(
                "failed to import the design\n\nCaused by:\n    {}",
                e.message.replace('\n', "\n    ")
            ))
        }
        Ok(Err(e)) => refused(&e.message),
    }
}

fn strings(report: &Value, key: &str) -> Vec<String> {
    report
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|i| i.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn counts(report: &Value, key: &str) -> Vec<(String, u64)> {
    report
        .get(key)
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .map(|(k, n)| (k.clone(), n.as_u64().unwrap_or(0)))
                .collect()
        })
        .unwrap_or_default()
}

/// reflow2's lines for what an import from the shell did, including what did not land.
fn say_what_landed(report: &Value, place: &Path) {
    let name = "flo2-core";
    if let Some(adopted) = report.get("adopted_identity").and_then(Value::as_str) {
        eprintln!(
            "{name}: this store was empty, so it takes the imported design's name ({adopted})"
        );
    }
    eprintln!(
        "{name}: imported {} node(s) and {} edge(s) into {}",
        report["nodes_written"].as_u64().unwrap_or(0),
        report["edges_written"].as_u64().unwrap_or(0),
        place.display()
    );
    if let Some(note) = report.get("integrity_note").and_then(Value::as_str) {
        eprintln!("{name}: WARNING — {note}");
    }
    let materialized = counts(report, "materialized");
    if !materialized.is_empty() {
        let total: u64 = materialized.iter().map(|(_, n)| n).sum();
        eprintln!(
            "{name}: this import materialised {total} value(s) the document did not state — reflow2 0.105.0's \
             schema defaults and migrations, by Type.property:"
        );
        for (key, n) in &materialized {
            eprintln!("  {n}x {key}");
        }
    }
    if let Some(note) = report.get("removed_note").and_then(Value::as_str) {
        eprintln!("{name}: {note}");
        for (key, n) in counts(report, "properties_removed") {
            eprintln!("  {n}x {key} removed");
        }
    }
    // Two lines of flo2-core's own (the owner's word of 2026-12-23; interface 10, section 8).
    if let Some(note) = report["hidden_characters"]["note"].as_str() {
        eprintln!("{name}: {note} They were in:");
        for field in strings(&report["hidden_characters"], "fields") {
            eprintln!("  {field}");
        }
        if let Some(more) = report["hidden_characters"]["fields_not_shown"].as_u64() {
            eprintln!("  … and {more} more");
        }
    }
    if let Some(note) = report["prior_state_preserved"]["note"].as_str() {
        eprintln!("{name}: {note}");
        for kept in ["nodes", "not_preserved_nodes"] {
            let rows = report["prior_state_preserved"][kept].as_array();
            for row in rows.into_iter().flatten() {
                let id = row["node_id"].as_str().unwrap_or_default();
                let where_or_why = row["why"]
                    .as_str()
                    .map_or_else(|| strings(row, "preserved_in").join(", "), str::to_string);
                eprintln!("  {id}: {where_or_why}");
            }
        }
    }
    let changed = counts(report, "properties_changed");
    if !changed.is_empty() {
        eprintln!("{name}: values that changed on nodes the store already held, by Type.property:");
        for (key, n) in &changed {
            eprintln!("  {n}x {key}");
        }
    }
    let skipped = strings(report, "skipped_edges");
    if !skipped.is_empty() {
        eprintln!(
            "{name}: {} edge(s) had endpoints not in the document and not already in the graph, so they were \
             not written:",
            skipped.len()
        );
        for edge in &skipped {
            eprintln!("  {edge}");
        }
    }
    let dangling = strings(report, "dangling_node_refs");
    if !dangling.is_empty() {
        eprintln!(
            "{name}: {} node reference(s) in this document resolve to nothing. The node(s) were written — an \
             import restores what a design already held — but the reference cannot be walked:",
            dangling.len()
        );
        for r in &dangling {
            eprintln!("  {r}");
        }
    }
    let loops = strings(report, "self_loops_kept");
    if !loops.is_empty() {
        // reflow2's words; the pointer to `delete_edge` came back with the tool on 2026-12-11 (interface 10, rule 7).
        eprintln!(
            "{name}: {} edge(s) from a node to itself on a relation that cannot hold to itself were kept as the \
             document holds them; nothing rests on them, and delete_edge removes each:",
            loops.len()
        );
        for k in &loops {
            eprintln!("  {k}");
        }
    }
    let migrated = strings(report, "migrated_edges");
    if !migrated.is_empty() {
        eprintln!(
            "{name}: {} edge(s) were written as the edge they meant:",
            migrated.len()
        );
        for m in &migrated {
            eprintln!("  {m}");
        }
    }
    if let Some(repairs) = report.get("twin_repairs") {
        let [moved, removed, retired, added] =
            ["moved", "removed", "retired_properties", "added"].map(|k| strings(repairs, k));
        let total = moved.len() + removed.len() + retired.len() + added.len();
        eprintln!(
            "{name}: repaired {total} relation(s) stored twice so the copy matches its authority: {} derived \
             edge(s) added, {} moved to the edge that means it, {} removed, {} retired stored value(s) removed:",
            added.len(),
            moved.len(),
            removed.len(),
            retired.len()
        );
        let lines: Vec<&String> = moved
            .iter()
            .chain(&removed)
            .chain(&retired)
            .chain(&added)
            .collect();
        const SHOWN: usize = 20;
        for line in lines.iter().take(SHOWN) {
            eprintln!("  {line}");
        }
        if lines.len() > SHOWN {
            eprintln!(
                "  … and {} more (the import_graph tool's `twin_repairs` lists them all)",
                lines.len() - SHOWN
            );
        }
    }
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
