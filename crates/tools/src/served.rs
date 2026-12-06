//! The tools that are served, each its entry and its handler (detailed design 11, choice L2; interface
//! 7, section 2). A tool is served, and listed, only once its handler is built: build 1 of 8 serves
//! `add_requirement` and `get_node`.

use std::sync::OnceLock;

use serde_json::{Map, Value};

use crate::answer::Answer;
use crate::list::{Access, Entry, captured_entry};

/// What a handler is handed beside the design: its arguments, decoded and checked, with the general
/// arguments `callpath` takes taken out; the design's identity; the size allowed for the reply.
#[derive(Debug, Clone)]
pub struct Given<'a> {
    /// The arguments.
    pub args: Map<String, Value>,
    /// The design's identity, for the `graph_id` reflow2 puts in a record's reply.
    pub design: &'a graph::Identity,
    /// The results kept current from each commit.
    pub views: &'a views::Views,
    /// The size allowed for the reply, in characters, when the caller named one.
    pub budget_chars: Option<u64>,
}

/// A handler: a read is handed a view, a write a batch.
#[derive(Debug, Clone, Copy)]
pub enum Handler {
    /// A tool that reads.
    Reads(fn(&Given<'_>, &graph::View) -> Answer),
    /// A tool that writes.
    Writes(fn(&Given<'_>, &mut graph::Batch) -> Answer),
}

/// One served tool.
#[derive(Debug)]
pub struct Tool {
    /// Its entry, as reflow2 0.105.0 served it.
    pub entry: &'static Entry,
    /// Its handler.
    pub handler: Handler,
}

impl Tool {
    /// Reads or writes, as its entry says.
    pub fn access(&self) -> Access {
        self.entry.access()
    }
}

/// Every served tool, in the order reflow2 listed them.
pub fn served() -> &'static [Tool] {
    static SERVED: OnceLock<Vec<Tool>> = OnceLock::new();
    SERVED.get_or_init(|| {
        let handlers: [(&str, Handler); 2] = [
            (
                "add_requirement",
                Handler::Writes(crate::on_kinds::requirement::add_requirement),
            ),
            ("get_node", Handler::Reads(crate::on_graph::get_node)),
        ];
        let mut tools: Vec<Tool> = handlers
            .into_iter()
            .map(|(name, handler)| Tool {
                entry: captured_entry(name).expect("a served tool is one of the 66"),
                handler,
            })
            .collect();
        let order = |name: &str| crate::list::captured().iter().position(|e| e.name == name);
        tools.sort_by_key(|t| order(&t.entry.name));
        tools
    })
}

/// One served tool, by name.
pub fn find(name: &str) -> Option<&'static Tool> {
    served().iter().find(|t| t.entry.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_1_serves_two_tools_and_each_handler_reads_or_writes_as_its_entry_says() {
        let names: Vec<&str> = served().iter().map(|t| t.entry.name.as_str()).collect();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"add_requirement") && names.contains(&"get_node"));
        for tool in served() {
            let handler_access = match tool.handler {
                Handler::Reads(_) => Access::Reads,
                Handler::Writes(_) => Access::Writes,
            };
            assert_eq!(handler_access, tool.access(), "{}", tool.entry.name);
        }
    }
}
