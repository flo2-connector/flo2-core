//! The arguments of each typed link tool `draw_edges` runs: what an item's arguments are checked against before its
//! tool's body runs (detailed design 11; reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs`, `draw_edges`).
//!
//! reflow2 checks an item against the input schema its tool router holds for the item's tool: the aliases are in it
//! and the `echo` its tool list adds is not, so an item that passes `echo` is refused. `link_tools.json` holds those
//! 25 schemas as reflow2's program held them; none is served here. Three of the tools are also served on their own
//! (`governed_by`, `authored_by`, `realizes`); the other 22 are reached only as items.
//!
//! A refusal quotes the opening of a field's description, so the descriptions are edited as the served list's are
//! (interface 10, rule 7; `crate::list::EDITS`): a tool flo2-core does not keep is not named, and a sentence saying
//! a line of reasoning is read beside a link is taken out, as flo2-core does not evaluate one, and a typed link tool
//! `draw_edges` does not run yet is left out until it does (`UNTIL_RUN`). The names of the typed link tools it runs
//! stay: they are what `draw_edges` takes as items. Each edit is held to finding reflow2's words once.

use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::{Map, Value};

const LINK_TOOLS_JSON: &str = include_str!("../link_tools.json");

/// Each edit to the captured descriptions: the tool, reflow2's words, and flo2-core's.
pub const EDITS: &[(&str, &str, &str)] = &[
    (
        "depends_on",
        "that a step concludes (add_inference). Refused",
        "that a step concludes. Refused",
    ),
    (
        "depends_on",
        "design. Its verdict is read beside the edge on get_node's edges listing, and a change\nthat breaks it names \
         the edge in propagate_from. Re-drawing",
        "design. Re-drawing",
    ),
    (
        "satisfies",
        "that a step concludes (add_inference). Refused",
        "that a step concludes. Refused",
    ),
    (
        "satisfies",
        "design.\nThe claim's verdict is then read beside the edge on get_node's edges listing, and a\nchange that \
         breaks the claim names the edge in propagate_from. A claim whose premise is\nthis requirement's delivery, \
         computed along this very edge, reads as circular: argue\nfrom what delivery rests on (the capability \
         realized, its check passing) instead.\nRe-drawing",
        "design.\nRe-drawing",
    ),
    (
        "deploy_to",
        "(`env:…`, from `add_environment`) it is deployed to.",
        "(`env:…`) it is deployed to.",
    ),
    (
        "imposes",
        "(`env:…`, from `add_environment`) that imposes",
        "(`env:…`) that imposes",
    ),
    (
        "operates_in",
        "(`env:…`, from `add_environment`) it operates in.",
        "(`env:…`) it operates in.",
    ),
    (
        "pin_at_epoch",
        " — what puts it on the time axis, and without which `changelog_view` cannot bound a window.",
        " — what puts it on the time axis.",
    ),
    (
        "require_resource",
        "(`res:…`, from `add_resource`) the",
        "(`res:…`) the",
    ),
    (
        "violates_rule",
        "so a\n`rule:` node created by `add_design_rule` is REFUSED here",
        "so a\n`rule:` node that is a DesignRule is REFUSED here",
    ),
];

/// Edits that leave out a typed link tool `draw_edges` does not run yet, each with the tool it waits for. Once
/// `draw_edges` runs it, reflow2's words go back in and the entry comes out (interface 10, rule 7).
pub const UNTIL_RUN: &[(&str, &str, &str, &str)] = &[
    (
        "contains",
        "not decomposition — a Component inside another Component is `contain_component` / `move_component`.",
        "not decomposition, and not a Component inside another Component.",
        "contain_component",
    ),
    (
        "decomposes",
        "⚠️ Direction is the opposite of `contain_component`, which takes the parent\nfirst. Here the child comes \
         first:",
        "⚠️ The child comes first:",
        "contain_component",
    ),
];

#[derive(Deserialize)]
struct LinkToolsFile {
    tools: Vec<LinkTool>,
}

/// One typed link tool's arguments, as reflow2's router held them.
#[derive(Debug, Clone, Deserialize)]
pub struct LinkTool {
    /// The tool's name.
    pub name: String,
    /// Its arguments, in the form they are checked.
    #[serde(rename = "inputSchema")]
    pub input_schema: Map<String, Value>,
}

/// The 25 schemas exactly as `link_tools.json` holds them.
fn as_captured() -> Vec<LinkTool> {
    serde_json::from_str::<LinkToolsFile>(LINK_TOOLS_JSON)
        .expect(
            "link_tools.json is reflow2 0.105.0's router schemas, checked by this crate's tests",
        )
        .tools
}

/// This module's edits: `EDITS`, then `UNTIL_RUN`, as the tool, reflow2's words and flo2-core's.
fn ours() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    EDITS.iter().copied().chain(
        UNTIL_RUN
            .iter()
            .map(|&(tool, words, ours, _)| (tool, words, ours)),
    )
}

/// A schema with the served list's edits for its tool, where its words are found, and then this module's.
fn edited(mut tool: LinkTool) -> LinkTool {
    let mut texts = Vec::new();
    crate::list::descriptions_in(&mut tool.input_schema, &mut texts);
    for text in texts {
        for (name, words, ours) in crate::list::EDITS.iter().copied().chain(ours()) {
            if name == tool.name {
                *text = text.replace(words, ours);
            }
        }
    }
    tool
}

/// Every typed link tool `draw_edges` runs, with its arguments, edited.
pub fn link_tools() -> &'static [LinkTool] {
    static TOOLS: OnceLock<Vec<LinkTool>> = OnceLock::new();
    TOOLS.get_or_init(|| as_captured().into_iter().map(edited).collect())
}

/// The arguments `tool` takes as a `draw_edges` item, when `draw_edges` runs it.
pub fn schema_of(tool: &str) -> Option<&'static Map<String, Value>> {
    link_tools()
        .iter()
        .find(|t| t.name == tool)
        .map(|t| &t.input_schema)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_schemas_are_the_tools_draw_edges_runs_in_its_order() {
        let names: Vec<&str> = link_tools().iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, kinds::typed_links::draw::RUNS);
    }

    #[test]
    fn each_edit_finds_reflow2s_words_once_in_its_tool() {
        let reflow2s = as_captured();
        for (tool, words, ours) in ours() {
            let mut entry = reflow2s
                .iter()
                .find(|t| t.name == tool)
                .unwrap_or_else(|| panic!("draw_edges does not run {tool}"))
                .clone();
            let mut texts = Vec::new();
            crate::list::descriptions_in(&mut entry.input_schema, &mut texts);
            let found: usize = texts.iter().map(|t| t.matches(words).count()).sum();
            assert_eq!(found, 1, "{tool}: {words:?} is found {found} times");
            assert_ne!(words, ours, "{tool}: an edit that changes nothing");
        }
    }

    #[test]
    fn what_is_left_out_until_run_is_put_back_once_it_is() {
        for (tool, _, _, waits_for) in UNTIL_RUN {
            assert!(
                kinds::typed_links::draw::NOT_YET.contains(waits_for),
                "`draw_edges` runs `{waits_for}` now: put back reflow2's words naming it in `{tool}`'s arguments, \
                 and take the entry out of UNTIL_RUN"
            );
        }
    }

    #[test]
    fn an_item_is_checked_without_echo_and_with_its_aliases() {
        let allocate = schema_of("allocate").unwrap();
        let properties = allocate["properties"].as_object().unwrap();
        assert!(!properties.contains_key("echo"));
        assert_eq!(
            properties["from_id"]["x-reflow2-aliases"],
            serde_json::json!(["capability_id", "node_id"])
        );
        assert!(schema_of("constrains").is_none());
    }
}
