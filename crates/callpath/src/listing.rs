//! The tool list in the protocol's own types, made once at start (detailed design 12, file
//! `listing.rs`, choice P6; detailed design 11, choice L2).
//!
//! Each entry is made into the SDK's tool type from the form reflow2 served, through the type's own
//! reading of it, so every field reflow2 served (title, marks, arguments, `_meta`) reaches the client
//! unchanged.

use rmcp::model::{ListToolsResult, Tool};
use tools::list::Entry;

/// The plain form of the list, made once.
#[derive(Debug, Clone)]
pub struct Listing {
    plain: Vec<Tool>,
}

impl Listing {
    /// Make the list from the entries of the tools that are served, in their order.
    pub fn new<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Result<Self, String> {
        let mut plain = Vec::new();
        for entry in entries {
            let tool: Tool = serde_json::from_value(entry.as_served()).map_err(|e| {
                format!(
                    "the entry of `{}` is not a tool the protocol can carry: {e}",
                    entry.name
                )
            })?;
            plain.push(tool);
        }
        Ok(Self { plain })
    }

    /// The tools, in the protocol's reply.
    pub fn result(&self) -> ListToolsResult {
        ListToolsResult::with_all_items(self.plain.clone())
    }

    /// The tools.
    pub fn tools(&self) -> &[Tool] {
        &self.plain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_captured_entry_reaches_the_client_exactly_as_reflow2_served_it() {
        let listing = Listing::new(tools::list::captured()).unwrap();
        assert_eq!(listing.tools().len(), 66);
        for (tool, entry) in listing.tools().iter().zip(tools::list::captured()) {
            assert_eq!(
                serde_json::to_value(tool).unwrap(),
                entry.as_served(),
                "{}",
                entry.name
            );
        }
    }
}
