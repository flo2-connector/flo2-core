//! `draw_edges`: many typed links in one call, each run through its own tool's body, all or nothing (detailed design
//! 6, section 2, the unit "typed links and their review"; interface 4's rule for `draw_edges`).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/bulk_edges.rs` (`HELPERS`, `run_helper`, `draw_one`), the
//! handler in `tools/query.rs` and reflow2-core `bulk.rs` (`atomically`). Each item names a typed link tool and carries
//! that tool's own arguments; the item runs the tool's own body, so its checks, its refusal words and its reply are
//! the tool's. Every item is tried and every failure named, in the order given; a later item reads an earlier one's
//! write, as a second call would. A failed item leaves nothing of its own behind. If any item failed, or the call
//! asked only to check, the batch goes back to where it was.
//!
//! flo2-core runs all 30 of reflow2's typed link tools ([`RUNS`]). Its refusal of a name it does not run ends, as
//! reflow2's does, by pointing to `create_edges` (back on 2026-12-11, when it was served: interface 10, rule 7). The two
//! retired link tools reflow2 still answers for (`verifies`, `gate_on`) were never flo2-core's, and are refused as
//! any other name it does not run. Whether a write turned a claim refuted is not watched: that needs the reasoning
//! evaluator (decided on 2026-12-03).

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value as Json;

use graph::Writer;

use super::flow_step::part_of_flow;
use super::govern::{AuthoredBy, Governed, GovernedBy, authored_by, governed_by};
use super::link_tools::{self as tools, Linked};
use super::schedule::schedule_for;
use super::spine::{contain_component, move_component};
use crate::Refused;
use crate::artifact::register::{Realizes, realizes_link};

/// The typed link tools `draw_edges` runs, by name, in reflow2's order: all 30 of reflow2's `HELPERS`.
pub const RUNS: &[&str] = &[
    "allocate",
    "answers",
    "authored_by",
    "calibrated_against",
    "complies_with",
    "constrains",
    "consumes",
    "contain_component",
    "contains",
    "decomposes",
    "depends_on",
    "deploy_to",
    "documents",
    "governed_by",
    "imposes",
    "invalidates",
    "move_component",
    "operates_in",
    "owned_by",
    "part_of_flow",
    "performed_in",
    "pin_at_epoch",
    "precedes",
    "provides",
    "realizes",
    "release_includes",
    "require_resource",
    "satisfies",
    "schedule_for",
    "violates_rule",
];

/// One item: a typed link tool, by name, and its own arguments (reflow2's `DrawEdgeItem`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub tool: String,
    #[serde(default)]
    pub arguments: Json,
}

/// What one item drew, as its own tool answers it.
#[derive(Debug, Clone, PartialEq)]
pub enum Drew {
    /// `governed_by`'s link, with what it says beside it.
    Governed(Governed),
    /// Any other tool's answer.
    Linked(Linked),
}

/// An item that failed: where it was, the tool it named, and the refusal in that tool's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub index: usize,
    pub tool: String,
    pub error: String,
}

/// What `draw_edges` did (reflow2's `BulkReport`).
#[derive(Debug, Clone, PartialEq)]
pub struct Drawn {
    /// Each item that ran, by its place in the call: what it drew. Empty when the call was refused.
    pub written: Vec<(usize, String, Drew)>,
    /// Each item that failed, in order.
    pub failures: Vec<Failure>,
    /// Whether the links were written: no item failed, and the call did not ask only to check.
    pub applied: bool,
    /// The call asked only to check: every item ran its checks and nothing was written.
    pub check_only: bool,
}

/// Run every item, all or nothing (reflow2's `draw_edges` over `atomically`). `unfit` holds, for each item, the
/// refusal of its arguments the call path's argument check gave, which stands in for running it. A failure below
/// the checks (the store) ends the call.
pub fn draw_edges(
    batch: &mut dyn Writer,
    items: &[Item],
    unfit: &[Option<String>],
    check_only: bool,
) -> Result<Drawn, Refused> {
    let start = batch.mark();
    let mut written = Vec::new();
    let mut failures = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let outcome = match unfit.get(index).and_then(Option::as_ref) {
            Some(refusal) => Err(Refused::Refusal(refusal.clone())),
            None => {
                let mark = batch.mark();
                let drew = draw_one(batch, &item.tool, &item.arguments);
                if drew.is_err() {
                    batch.go_back(&mark);
                }
                drew
            }
        };
        match outcome {
            Ok(drew) => written.push((index, item.tool.clone(), drew)),
            Err(Refused::Refusal(error)) => failures.push(Failure {
                index,
                tool: item.tool.clone(),
                error,
            }),
            Err(failure) => return Err(failure),
        }
    }
    let applied = !check_only && failures.is_empty();
    if !applied {
        batch.go_back(&start);
        if !check_only {
            written.clear();
        }
    }
    Ok(Drawn {
        written,
        failures,
        applied,
        check_only,
    })
}

/// A tool's arguments, read as its own call reads them, refused in reflow2's words for a `draw_edges` item.
fn parse<T: DeserializeOwned>(tool: &str, arguments: &Json) -> Result<T, Refused> {
    serde_json::from_value(arguments.clone())
        .map_err(|e| Refused::Refusal(format!("`{tool}`: failed to deserialize parameters: {e}")))
}

/// Run one typed link tool's own body (reflow2's `run_helper`).
pub fn draw_one(batch: &mut dyn Writer, tool: &str, arguments: &Json) -> Result<Drew, Refused> {
    let linked = |r: Result<Linked, Refused>| r.map(Drew::Linked);
    let moved = |r: Result<super::spine::Moved, Refused>| r.map(|m| Drew::Linked(Linked::Moved(m)));
    match tool {
        "allocate" => linked(tools::allocate(batch, parse(tool, arguments)?)),
        "answers" => linked(tools::answers(batch, parse(tool, arguments)?)),
        "authored_by" => {
            let args: AuthoredBy = parse(tool, arguments)?;
            authored_by(batch, args).map(|link| Drew::Linked(Linked::Link(link)))
        }
        "calibrated_against" => linked(tools::calibrated_against(batch, parse(tool, arguments)?)),
        "complies_with" => linked(tools::complies_with(batch, parse(tool, arguments)?)),
        "constrains" => linked(tools::constrains(batch, parse(tool, arguments)?)),
        "consumes" => linked(tools::consumes(batch, parse(tool, arguments)?)),
        "contain_component" => moved(contain_component(batch, parse(tool, arguments)?)),
        "contains" => linked(tools::contains(batch, parse(tool, arguments)?)),
        "decomposes" => linked(tools::decomposes(batch, parse(tool, arguments)?)),
        "depends_on" => linked(tools::depends_on(batch, parse(tool, arguments)?)),
        "deploy_to" => linked(tools::deploy_to(batch, parse(tool, arguments)?)),
        "documents" => linked(tools::documents(batch, parse(tool, arguments)?)),
        "governed_by" => {
            let args: GovernedBy = parse(tool, arguments)?;
            governed_by(batch, args).map(Drew::Governed)
        }
        "imposes" => linked(tools::imposes(batch, parse(tool, arguments)?)),
        "invalidates" => linked(tools::invalidates(batch, parse(tool, arguments)?)),
        "move_component" => moved(move_component(batch, parse(tool, arguments)?)),
        "operates_in" => linked(tools::operates_in(batch, parse(tool, arguments)?)),
        "owned_by" => linked(tools::owned_by(batch, parse(tool, arguments)?)),
        "part_of_flow" => linked(part_of_flow(batch, parse(tool, arguments)?)),
        "performed_in" => linked(tools::performed_in(batch, parse(tool, arguments)?)),
        "pin_at_epoch" => linked(tools::pin_at_epoch(batch, parse(tool, arguments)?)),
        "precedes" => linked(tools::precedes(batch, parse(tool, arguments)?)),
        "provides" => linked(tools::provides(batch, parse(tool, arguments)?)),
        "realizes" => {
            let args: Realizes = parse(tool, arguments)?;
            realizes_link(batch, args).map(|link| Drew::Linked(Linked::Link(link)))
        }
        "release_includes" => linked(tools::release_includes(batch, parse(tool, arguments)?)),
        "require_resource" => linked(tools::require_resource(batch, parse(tool, arguments)?)),
        "satisfies" => linked(tools::satisfies(batch, parse(tool, arguments)?)),
        "schedule_for" => linked(schedule_for(batch, parse(tool, arguments)?)),
        "violates_rule" => linked(tools::violates_rule(batch, parse(tool, arguments)?)),
        other => Err(Refused::Refusal(format!(
            "`{other}` is not a typed edge helper `draw_edges` runs. It runs: {}. For an edge no typed helper \
             draws, use `create_edges`.",
            RUNS.join(", ")
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put};
    use graph::Reader as _;
    use serde_json::json;

    fn item(tool: &str, arguments: Json) -> Item {
        Item {
            tool: tool.into(),
            arguments,
        }
    }

    #[test]
    fn every_one_of_reflow2s_thirty_is_run_in_its_order() {
        assert_eq!(RUNS.len(), 30);
        let mut sorted = RUNS.to_vec();
        sorted.sort_unstable();
        assert_eq!(sorted, RUNS, "reflow2's order is by name");
    }

    #[test]
    fn one_failed_item_writes_nothing_and_every_failure_is_named() {
        let (d, _search) = design();
        put(
            &d,
            "Capability",
            "cap:a",
            &[("name", "A"), ("description", "A")],
        );
        put(
            &d,
            "Component",
            "comp:a",
            &[("name", "A"), ("purpose", "A")],
        );
        let mut b = batch(&d);
        let drawn = draw_edges(
            &mut b,
            &[
                item("allocate", json!({"from_id": "cap:a", "to_id": "comp:a"})),
                item(
                    "allocate",
                    json!({"from_id": "cap:a", "to_id": "comp:none"}),
                ),
                item("frobnicate", json!({})),
                item(
                    "constrains",
                    json!({"constraint_id": "con:none", "target_id": "comp:a"}),
                ),
            ],
            &[None, None, None, None],
            false,
        )
        .unwrap();
        assert!(!drawn.applied);
        assert!(drawn.written.is_empty());
        let at: Vec<usize> = drawn.failures.iter().map(|f| f.index).collect();
        assert_eq!(at, [1, 2, 3]);
        assert!(
            drawn.failures[1]
                .error
                .starts_with("`frobnicate` is not a typed edge helper")
        );
        assert!(
            drawn.failures[2]
                .error
                .starts_with("Node not found: Constraint con:none."),
            "{}",
            drawn.failures[2].error
        );
        assert!(b.link("ALLOCATED_TO", "cap:a", "comp:a").unwrap().is_none());
        b.discard();
    }

    #[test]
    fn a_check_writes_nothing_and_says_what_would_be_drawn() {
        let (d, _search) = design();
        put(
            &d,
            "Capability",
            "cap:a",
            &[("name", "A"), ("description", "A")],
        );
        put(
            &d,
            "Component",
            "comp:a",
            &[("name", "A"), ("purpose", "A")],
        );
        let mut b = batch(&d);
        let drawn = draw_edges(
            &mut b,
            &[item(
                "allocate",
                json!({"from_id": "cap:a", "to_id": "comp:a"}),
            )],
            &[None],
            true,
        )
        .unwrap();
        assert!(drawn.check_only && !drawn.applied);
        assert_eq!(drawn.written.len(), 1);
        assert!(b.link("ALLOCATED_TO", "cap:a", "comp:a").unwrap().is_none());
        b.discard();
    }

    #[test]
    fn a_later_item_reads_an_earlier_ones_write_and_a_refused_argument_stands_in_for_its_item() {
        let (d, _search) = design();
        for id in ["req:a", "req:b"] {
            put(&d, "Requirement", id, &[("name", id), ("statement", id)]);
        }
        let mut b = batch(&d);
        let drawn = draw_edges(
            &mut b,
            &[
                item("decomposes", json!({"from_id": "req:a", "to_id": "req:b"})),
                item("decomposes", json!({"from_id": "req:b", "to_id": "req:a"})),
                item("allocate", json!({"from_id": "cap:a"})),
            ],
            &[None, None, Some("refused before it ran".into())],
            false,
        )
        .unwrap();
        assert_eq!(drawn.failures.len(), 2);
        assert!(drawn.failures[0].error.contains("already sits above"));
        assert_eq!(drawn.failures[1].error, "refused before it ran");
        b.discard();
    }
}
