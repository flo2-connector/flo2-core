//! The arguments of each typed link tool `draw_edges` runs: what an item's arguments are checked against before its
//! tool's body runs (detailed design 11; reflow2 0.105.0 `crates/reflow2-mcp/src/tools/query.rs`, `draw_edges`).
//!
//! reflow2 checks an item against the input schema its tool router holds for the item's tool: the aliases are in it
//! and the `echo` its tool list adds is not, so an item that passes `echo` is refused. `link_tools.json` holds those
//! 30 schemas as reflow2's program held them; none is served here. Three of the tools are also served on their own
//! (`governed_by`, `authored_by`, `realizes`); the other 27 are reached only as items.
//!
//! A refusal quotes the opening of a field's description, so the descriptions are edited as the served list's are
//! (interface 10, rule 7; `crate::list::EDITS`): a tool flo2-core does not keep is not named, and a sentence saying
//! a line of reasoning is read beside a link is taken out, as flo2-core does not evaluate one. The names of the typed
//! link tools it runs stay: they are what `draw_edges` takes as items. Each edit is held to finding reflow2's words
//! once.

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
    // A link that does not say how much it covers is not read as all of it, in any report (the owner's word of
    // 2026-12-23; interface 10, section 8).
    (
        "satisfies",
        "The\ndelivery line counts only a `full` (or unstated) satisfier: a capability that only partly\nmeets a need \
         does not deliver it, and before 2026-09-16 this field was declared on the\nedge, unreachable from this tool, \
         and every SATISFIES read as full (bhome).",
        "Every\nreading of delivery counts only a `full` satisfier: a capability that only partly meets a\nneed does \
         not deliver it, and one whose link does not say reads as not said. Say it as the\nperson said it. Drawing \
         the link again with it keeps everything else the link holds.",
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
    (
        "constrains",
        "participates but unstated; budget_report reports it, never zeroes it.\n",
        "participates but unstated.\n",
    ),
    (
        "constrains",
        "one that goes stale, and `budget_report` lists an undated measurement\nrather than treating it as fresh. \
         An estimate",
        "one that goes stale. An estimate",
    ),
    (
        "constrains",
        "this is a measurement; a number with no source is named\nby budget_report as unsourced.",
        "this is a measurement.",
    ),
    (
        "part_of_flow",
        "(`flow:…`, from `add_flow`) the capability",
        "(`flow:…`) the capability",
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

/// The 30 schemas exactly as `link_tools.json` holds them.
fn as_captured() -> Vec<LinkTool> {
    serde_json::from_str::<LinkToolsFile>(LINK_TOOLS_JSON)
        .expect(
            "link_tools.json is reflow2 0.105.0's router schemas, checked by this crate's tests",
        )
        .tools
}

/// A schema with the served list's edits for its tool, where its words are found, and then this module's.
fn edited(mut tool: LinkTool) -> LinkTool {
    let mut texts = Vec::new();
    crate::list::descriptions_in(&mut tool.input_schema, &mut texts);
    for text in texts {
        for (name, words, ours) in crate::list::EDITS.iter().chain(EDITS).copied() {
            if name == tool.name {
                *text = text.replace(words, ours);
            }
        }
    }
    if tool.name == "decomposes" {
        name_the_ends_of_a_split_as_they_are(&mut tool.input_schema);
    }
    tool
}

/// `decomposes` takes the piece as `from_id` and the whole as `to_id`. reflow2 0.105.0 also reads `parent_id` for the
/// first and `child_id` for the second, which records the whole as a piece of its piece; here each is the other's
/// (the owner's word of 2026-12-23; interface 10, section 8).
fn name_the_ends_of_a_split_as_they_are(input_schema: &mut Map<String, Value>) {
    for (end, theirs, ours) in [
        ("from_id", "parent_id", "child_id"),
        ("to_id", "child_id", "parent_id"),
    ] {
        let names = input_schema
            .get_mut("properties")
            .and_then(|p| p.get_mut(end))
            .and_then(|p| p.get_mut(crate::arguments::ALIASES))
            .and_then(Value::as_array_mut)
            .expect("reflow2's schema gives both ends other names");
        let name = names
            .iter_mut()
            .find(|name| name.as_str() == Some(theirs))
            .expect("reflow2 has the two the wrong way round");
        *name = Value::from(ours);
    }
}

/// Every typed link tool `draw_edges` runs, with its arguments, edited.
pub fn link_tools() -> &'static [LinkTool] {
    static TOOLS: OnceLock<Vec<LinkTool>> = OnceLock::new();
    TOOLS.get_or_init(|| as_captured().into_iter().map(edited).collect())
}

/// The arguments `tool` takes as a `draw_edges` item, when `draw_edges` runs it.
pub(crate) fn schema_of(tool: &str) -> Option<&'static Map<String, Value>> {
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
        for &(tool, words, ours) in EDITS {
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
    fn an_item_is_checked_without_echo_and_with_its_aliases() {
        let allocate = schema_of("allocate").unwrap();
        let properties = allocate["properties"].as_object().unwrap();
        assert!(!properties.contains_key("echo"));
        assert_eq!(
            properties["from_id"]["x-reflow2-aliases"],
            serde_json::json!(["capability_id", "node_id"])
        );
        assert!(schema_of("frobnicate").is_none());
    }

    #[test]
    fn the_piece_of_a_split_is_the_child_and_the_whole_its_parent() {
        let named = |tool: &str, end: &str| {
            schema_of(tool).unwrap()["properties"][end]["x-reflow2-aliases"].clone()
        };
        assert_eq!(
            named("decomposes", "from_id"),
            serde_json::json!(["child_id", "node_id"])
        );
        assert_eq!(
            named("decomposes", "to_id"),
            serde_json::json!(["parent_id"])
        );
        // A part inside another is drawn from the whole, so there the names are reflow2's.
        assert_eq!(
            named("contain_component", "from_id"),
            serde_json::json!(["parent_id", "node_id"])
        );
    }
}
