//! The tool list in the protocol's own types, made once at start (detailed design 12, file
//! `listing.rs`, choice P6; detailed design 11, choice L2).
//!
//! Each entry is made into the SDK's tool type from the form reflow2 served, through the type's own
//! reading of it, so every field reflow2 served (title, marks, arguments, `_meta`) reaches the client
//! unchanged.

use rmcp::model::{ListToolsResult, Tool};
use tools::list::Entry;

/// The two forms of the list, each made once: the plain form, and a hub's, which also gives every tool `member`
/// (detailed design 11, choice L2).
#[derive(Debug, Clone)]
pub struct Listing {
    plain: Vec<Tool>,
    on_a_hub: Vec<Tool>,
}

/// One entry, in one of its two forms, as the protocol's tool.
fn carried(entry: &Entry, form: serde_json::Value) -> Result<Tool, String> {
    serde_json::from_value(form).map_err(|e| {
        format!(
            "the entry of `{}` is not a tool the protocol can carry: {e}",
            entry.name
        )
    })
}

impl Listing {
    /// Make the list, in both forms, from the entries of the tools that are served, in their order.
    pub fn new<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Result<Self, String> {
        let (mut plain, mut on_a_hub) = (Vec::new(), Vec::new());
        for entry in entries {
            plain.push(carried(entry, entry.as_served())?);
            on_a_hub.push(carried(entry, entry.as_served_on_a_hub())?);
        }
        Ok(Self { plain, on_a_hub })
    }

    /// The tools, in the protocol's reply.
    pub fn result(&self) -> ListToolsResult {
        ListToolsResult::with_all_items(self.plain.clone())
    }

    /// The tools in a hub's form, in the protocol's reply: the form given when the design called is a hub whose
    /// members the caller may read (choice L2). Which form a call is given is `hub`'s aim, served from build 8 of 8.
    pub fn result_on_a_hub(&self) -> ListToolsResult {
        ListToolsResult::with_all_items(self.on_a_hub.clone())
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
        assert_eq!(listing.tools().len(), 74);
        for (tool, entry) in listing.tools().iter().zip(tools::list::captured()) {
            assert_eq!(
                serde_json::to_value(tool).unwrap(),
                entry.as_served(),
                "{}",
                entry.name
            );
        }
    }

    #[test]
    fn every_captured_entry_reaches_a_hubs_client_in_its_hub_form() {
        let listing = Listing::new(tools::list::captured()).unwrap();
        let on_a_hub = serde_json::to_value(listing.result_on_a_hub()).unwrap();
        let on_a_hub = on_a_hub["tools"].as_array().unwrap();
        assert_eq!(on_a_hub.len(), 74);
        for (tool, entry) in on_a_hub.iter().zip(tools::list::captured()) {
            assert_eq!(tool, &entry.as_served_on_a_hub(), "{}", entry.name);
        }
    }
}
