//! The tool list (detailed design 11, choices L1 and L2; interface 7, section 2).
//!
//! `list.json` is reflow2 0.105.0's served `tools/list` entry for each of the 66 kept tools, captured
//! once from `reflow2-mcp 0.105.0 --profile full` and identical to reflow2's own snapshots in
//! `tools/toolsnaps/`. A client is shown exactly what reflow2 showed: name, title, description,
//! marks, arguments and the settling declaration. A tool is listed only once its handler is built.

use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::{Map, Value};

const LIST_JSON: &str = include_str!("../list.json");

/// Whether a tool reads or writes (interface 7, section 2: always stated).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// The tool is handed a read view.
    Reads,
    /// The tool is handed a write batch.
    Writes,
}

/// One tool's entry, as reflow2 0.105.0 served it.
#[derive(Debug, Clone, Deserialize)]
pub struct Entry {
    /// The tool's name.
    pub name: String,
    /// Its title.
    #[serde(default)]
    pub title: Option<String>,
    /// Its description.
    pub description: String,
    /// Its marks (`readOnlyHint`, `destructiveHint`, ...).
    #[serde(default)]
    pub annotations: Map<String, Value>,
    /// Its arguments, in the form they are checked.
    #[serde(rename = "inputSchema")]
    pub input_schema: Map<String, Value>,
    /// The settling declaration and any other `_meta` reflow2 served.
    #[serde(rename = "_meta", default)]
    pub meta: Option<Map<String, Value>>,
}

impl Entry {
    /// Reads or writes, from the read-only mark reflow2 serves on every tool.
    pub fn access(&self) -> Access {
        match self.annotations.get("readOnlyHint") {
            Some(Value::Bool(true)) => Access::Reads,
            _ => Access::Writes,
        }
    }

    /// The entry as reflow2 served it: the arguments with the aliases the check reads taken out
    /// (choice L1: captured in the checked form, served with the aliases taken out).
    pub fn as_served(&self) -> Value {
        let mut out = Map::new();
        if let Some(meta) = &self.meta {
            out.insert("_meta".into(), Value::Object(meta.clone()));
        }
        out.insert(
            "annotations".into(),
            Value::Object(self.annotations.clone()),
        );
        out.insert(
            "description".into(),
            Value::String(self.description.clone()),
        );
        out.insert(
            "inputSchema".into(),
            Value::Object(crate::arguments::strip_internal(&self.input_schema)),
        );
        out.insert("name".into(), Value::String(self.name.clone()));
        if let Some(title) = &self.title {
            out.insert("title".into(), Value::String(title.clone()));
        }
        Value::Object(out)
    }
}

#[derive(Deserialize)]
struct ListFile {
    tools: Vec<Entry>,
}

/// Every one of the 66 entries captured from reflow2 0.105.0, in the order it served them.
pub fn captured() -> &'static [Entry] {
    static LIST: OnceLock<Vec<Entry>> = OnceLock::new();
    LIST.get_or_init(|| {
        serde_json::from_str::<ListFile>(LIST_JSON)
            .expect("list.json is reflow2 0.105.0's served list, checked by this crate's tests")
            .tools
    })
}

/// The captured entry of one tool.
pub fn captured_entry(name: &str) -> Option<&'static Entry> {
    captured().iter().find(|e| e.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_capture_holds_the_66_kept_tools_once_each() {
        let names: std::collections::BTreeSet<&str> =
            captured().iter().map(|e| e.name.as_str()).collect();
        assert_eq!(captured().len(), 66);
        assert_eq!(names.len(), 66);
        assert!(
            names.contains("add_requirement")
                && names.contains("get_node")
                && names.contains("draw_edges")
        );
        assert!(
            !names.contains("use_another_tool"),
            "the tool that calls another by name is not kept"
        );
    }

    #[test]
    fn the_capture_is_the_checked_form_and_the_served_form_strips_it() {
        let has = |v: &Value| v.to_string().contains("x-reflow2-");
        let checked: Vec<&str> = captured()
            .iter()
            .filter(|e| has(&Value::Object(e.input_schema.clone())))
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(
            checked.len(),
            20,
            "20 of the 66 take an alias or a name that is not a field: {checked:?}"
        );
        assert!(checked.contains(&"get_node"));
        for entry in captured() {
            assert!(
                !has(&entry.as_served()),
                "`{}` is served with an internal mark",
                entry.name
            );
        }
    }

    #[test]
    fn every_keyword_and_format_is_one_the_check_understands() {
        // reflow2 enforced this on its whole surface (`arguments.rs`): a schema construct the check
        // does not read cannot ship silently unchecked.
        use crate::arguments::{ANNOTATIONS, CHECKED, FORMATS};
        fn walk(v: &Value, at: &str, faults: &mut Vec<String>) {
            let Value::Object(map) = v else { return };
            for (key, sub) in map {
                match key.as_str() {
                    "properties" | "$defs" => {
                        if let Value::Object(children) = sub {
                            for (name, child) in children {
                                walk(child, &format!("{at}/{key}/{name}"), faults);
                            }
                        }
                    }
                    "items" | "additionalProperties" => walk(sub, &format!("{at}/{key}"), faults),
                    "format" => {
                        if !sub.as_str().is_some_and(|f| FORMATS.contains(&f)) {
                            faults.push(format!("{at}: format {sub}"));
                        }
                    }
                    k if CHECKED.contains(&k) || ANNOTATIONS.contains(&k) => {}
                    other => faults.push(format!("{at}: keyword `{other}`")),
                }
            }
        }
        let mut faults = Vec::new();
        for entry in captured() {
            walk(
                &Value::Object(entry.input_schema.clone()),
                &entry.name,
                &mut faults,
            );
        }
        assert!(faults.is_empty(), "the check does not read: {faults:?}");
    }

    #[test]
    fn reads_and_writes_follow_reflow2s_read_only_mark() {
        assert_eq!(captured_entry("get_node").unwrap().access(), Access::Reads);
        assert_eq!(
            captured_entry("add_requirement").unwrap().access(),
            Access::Writes
        );
    }
}
