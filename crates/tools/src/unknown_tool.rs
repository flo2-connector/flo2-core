//! What a refusal of a tool name nothing serves says of the name: the tool that makes a record type it names, how a
//! record is changed when it guesses at an update, and the nearest names served.
//!
//! From reflow2 0.105.0, `crates/reflow2-mcp/src/revise_route.rs`, whose words these are (the owner's word of
//! 2026-12-23; interface 10, section 8, for the one sentence said otherwise). Only tools served here are named.

use crate::writers;

/// How to change a record that is there already. reflow2 has a tool for each link, and says to call it again; here a
/// link is drawn again with `draw_edges`.
const REVISE_ROUTE: &str = "No tool is named for updating, because the constructors do it: \
     to change a node that already exists, call the add_* tool that creates its type \
     (add_requirement, add_decision, add_artifact, add_component, …) again with the same id and \
     only the fields you are changing — it revises the node in place and keeps every field you \
     do not pass, and its reply's `revision` block says what moved. A relation is revised the \
     same way, by drawing it again with draw_edges for the same pair. For a type with no constructor of \
     its own, create_node with the same id does the same. Each such tool's summary begins \
     \"Create or revise\".";

/// Whether a name nothing serves is a guess at a tool that updates.
fn guesses_an_update(name: &str) -> bool {
    let lower = name.to_lowercase();
    let first = lower.split(['_', '-']).next().unwrap_or("");
    matches!(
        first,
        "update" | "edit" | "modify" | "patch" | "upsert" | "revise" | "amend"
    ) || matches!(
        lower.as_str(),
        "set"
            | "set_node"
            | "set_nodes"
            | "set_property"
            | "set_properties"
            | "set_props"
            | "set_field"
            | "set_fields"
            | "set_node_properties"
            | "set_node_property"
    )
}

/// The words of a type's name: `TemporalFact` is `temporal`, `fact`.
fn type_words(record_type: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in record_type.chars() {
        if c.is_uppercase() || out.is_empty() {
            out.push(String::new());
        }
        if let Some(word) = out.last_mut() {
            word.extend(c.to_lowercase());
        }
    }
    out
}

/// The record types a guessed name names, with the tools that make each: `add_temporal_fact` and `record_fact` name
/// `TemporalFact`. The name's words, less the verbs a guess puts round them, are the type's words or the end of them.
fn types_named(name: &str) -> Vec<(&'static str, Vec<&'static str>)> {
    const AROUND: &[&str] = &[
        "add", "create", "new", "record", "make", "write", "set", "update", "put", "insert",
        "upsert", "edit", "get", "node", "nodes", "entry", "item",
    ];
    let rest: Vec<String> = name
        .to_lowercase()
        .split(['_', '-'])
        .filter(|w| !w.is_empty() && !AROUND.contains(w))
        .map(|w| {
            w.strip_suffix('s')
                .filter(|one| one.len() > 2)
                .unwrap_or(w)
                .to_string()
        })
        .collect();
    if rest.is_empty() {
        return Vec::new();
    }
    writers::node_types_written()
        .into_iter()
        .filter(|record_type| type_words(record_type).ends_with(&rest))
        .map(|record_type| (record_type, writers::constructors_of(record_type)))
        .filter(|(_, tools)| !tools.is_empty())
        .collect()
}

/// What to say of a tool name nothing serves: that it is not served, and what it was near.
pub fn refused(name: &str) -> String {
    if crate::on_planning::LEFT_OUT.contains(&name) {
        return format!(
            "no tool named `{name}` is served here: this flo2-core is built without planning, which has it."
        );
    }
    let near = crate::on_the_rest::nearest_served(name);
    let nearest = if near.is_empty() {
        String::new()
    } else {
        format!(" The nearest served names: {}.", near.join(", "))
    };
    let route = if guesses_an_update(name) {
        format!(" {REVISE_ROUTE}")
    } else {
        String::new()
    };
    let typed: String = types_named(name)
        .into_iter()
        .map(|(record_type, tools)| {
            let tools: Vec<String> = tools.iter().map(|t| format!("`{t}`")).collect();
            format!(
                " It names a node type: `{record_type}` is created by {}.",
                tools.join(" or ")
            )
        })
        .collect();
    format!("no tool named `{name}` is served.{typed}{route}{nearest}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_types_name_is_split_into_its_words() {
        assert_eq!(type_words("TemporalFact"), ["temporal", "fact"]);
        assert_eq!(type_words("Decision"), ["decision"]);
    }

    #[test]
    fn a_guess_at_an_update_is_known_and_a_setter_served_is_not_one() {
        for guess in [
            "update_node",
            "update",
            "set_node",
            "edit_node",
            "update_artifact",
        ] {
            assert!(guesses_an_update(guess), "{guess}");
        }
        for other in ["get_nodes", "settle", "set_requirement_status", "add_thing"] {
            assert!(!guesses_an_update(other), "{other}");
        }
    }

    #[test]
    fn what_a_name_was_near_names_only_served_tools() {
        let said = refused("update_requirement");
        assert!(
            said.starts_with(
                "no tool named `update_requirement` is served. It names a node type: `Requirement` is created by \
                 `add_requirement`. No tool is named for updating"
            ),
            "{said}"
        );
        let near = refused("set_node");
        let names = near
            .split_once("The nearest served names: ")
            .unwrap()
            .1
            .trim_end_matches('.');
        let names: Vec<&str> = names.split(", ").collect();
        assert_eq!(names.len(), 5, "{near}");
        for name in names {
            assert!(crate::list::captured_entry(name).is_some(), "{name}");
        }
        assert_eq!(
            refused("no_such_tool"),
            "no tool named `no_such_tool` is served."
        );
    }
}
