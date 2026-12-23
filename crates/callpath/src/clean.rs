//! Stage 3: a write's text cleaned of hidden characters; an id holding one refused (detailed design
//! 12, file `clean.rs`). Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/write_sanitize.rs`
//! (`clean_arguments`), with `graph`'s cleaning function. The document of an import is `exchange`'s to clean.

use graph::{SanitizeReport, sanitize_text};
use serde_json::{Value, json};

/// Write tools whose arguments are NOT cleaned here, each with its reason.
/// `import_graph` carries a whole export, or the path of one, whose texts
/// `exchange` cleans as it reads them, by the same function, and reports
/// on in the import's own reply; reflow2 stores it as given.
pub(crate) const NOT_CLEANED: &[&str] = &["import_graph"];

/// At most this many field paths are named in a reply; the rest are counted.
const FIELDS_SHOWN: usize = 20;

#[derive(Default)]
struct Found {
    report: SanitizeReport,
    fields: Vec<String>,
}

/// Does `s` read as a node or contributor id (`type:slug`, `who:ajs`,
/// `<graph_id>:req:x`)? No whitespace, a `:` after a short prefix of letters,
/// digits, `_`, `-` or `.`.
fn reads_as_id(s: &str) -> bool {
    if s.is_empty() || s.chars().any(char::is_whitespace) {
        return false;
    }
    match s.split_once(':') {
        Some((prefix, rest)) => {
            !prefix.is_empty()
                && !rest.is_empty()
                && prefix
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        }
        None => false,
    }
}

fn child(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

fn walk(value: &mut Value, path: &str, found: &mut Found) -> Result<(), String> {
    match value {
        Value::String(s) => {
            let (clean, report) = sanitize_text(s);
            if report.is_clean() {
                return Ok(());
            }
            if reads_as_id(&clean) {
                return Err(format!(
                    "`{path}` holds {} inside what reads as an id ({:?} once they are removed). \
                     An id is never cleaned, because the cleaned id would name a different node \
                     from the one written, and the two read the same. Send it again without them.",
                    report.describe(),
                    clean
                ));
            }
            let clean = clean.into_owned();
            *s = clean;
            found.report.merge(&report);
            found.fields.push(path.to_string());
        }
        Value::Array(items) => {
            for (i, item) in items.iter_mut().enumerate() {
                walk(item, &format!("{path}[{i}]"), found)?;
            }
        }
        Value::Object(map) => {
            for (key, item) in map.iter_mut() {
                walk(item, &child(path, key), found)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn block(found: &Found, kinds_key: &str, note: &str) -> Value {
    let shown: Vec<&String> = found.fields.iter().take(FIELDS_SHOWN).collect();
    let mut out = json!({ "fields": shown, "note": note });
    out[kinds_key] = json!(found.report);
    if found.fields.len() > FIELDS_SHOWN {
        out["fields_not_shown"] = json!(found.fields.len() - FIELDS_SHOWN);
    }
    out
}

/// Clean a write tool's arguments in place. `Ok(None)`: nothing was hidden.
/// `Ok(Some(block))`: the `sanitized` block the reply carries. `Err(message)`:
/// an id held hidden characters, and the call is refused with this message.
pub(crate) fn clean_arguments(
    arguments: &mut serde_json::Map<String, Value>,
) -> Result<Option<Value>, String> {
    let mut found = Found::default();
    for (key, value) in arguments.iter_mut() {
        walk(value, key, &mut found)?;
    }
    if found.report.is_clean() {
        return Ok(None);
    }
    Ok(Some(block(
        &found,
        "stripped",
        &format!(
            "Hidden characters were removed before this was stored: {}. They make text read \
             differently to a person than to a machine, so this server stores none of them in \
             what a write sends; the zero-width joiner emoji use is kept. The text as stored \
             is the text you sent without them.",
            found.report.describe()
        ),
    )))
}
