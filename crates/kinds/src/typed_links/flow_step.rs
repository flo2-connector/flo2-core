//! `part_of_flow`: a Capability made a step of a Flow, with the parts the step puts together and the joins it makes,
//! all or nothing (detailed design 6, section 2, the unit "typed links and their review").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`part_of_flow_on`), `PartOfFlowReq` in
//! `service.rs`, `drawn_edges.rs`, and reflow2-core `flow.rs` (`part_of_flow`, `draw_flow_step`,
//! `what_is_wrong_with`, `distinct`, `article`). Every id is checked before anything is written, and each one that
//! is wrong is named, with what it is, in one refusal. reflow2 then checks the two ends of each part's and join's
//! link once more as it draws it; after the first check that cannot refuse, so it is not done twice here. A part or
//! join an earlier call named and this one leaves out is kept.

use schema::names;
use std::collections::BTreeSet;

use serde::Deserialize;

use graph::{ById, Link, Properties, Reader, Value, Writer};

use super::link_tools::Linked;
use crate::Refused;
use crate::common::drawn::Drawn;

/// `part_of_flow`'s arguments.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct PartOfFlowReq", deny_unknown_fields)]
pub struct PartOfFlow {
    #[serde(alias = "from_id", alias = "node_id")]
    pub capability_id: String,
    #[serde(alias = "to_id")]
    pub flow_id: String,
    #[serde(default)]
    pub step_order: Option<i64>,
    #[serde(default)]
    pub puts_together: Vec<String>,
    #[serde(default)]
    pub closes: Vec<String>,
}

/// `a` or `an`, for a type name.
fn article(word: &str) -> &'static str {
    match word.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

/// The ids in the order given, each once.
fn distinct(ids: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    ids.iter()
        .filter(|id| seen.insert(id.as_str()))
        .cloned()
        .collect()
}

/// What is wrong with `id` as a `want`: nothing when a `want` holds it; otherwise what it is, or that it names
/// nothing (reflow2's `what_is_wrong_with`).
fn what_is_wrong_with<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
    want: &str,
) -> Result<Option<String>, Refused> {
    if reader.record(want, id)?.is_some() {
        return Ok(None);
    }
    let holders = match reader.record_by_id(id)? {
        ById::Absent => Vec::new(),
        ById::One(record) => vec![record.record_type],
        ById::Several(types) => types,
    };
    Ok(Some(if holders.is_empty() {
        format!("'{id}' names nothing in this design (it must be a {want})")
    } else {
        format!(
            "'{id}' is {} {}, not {} {want}",
            article(&holders[0]),
            holders.join(" and "),
            article(want)
        )
    }))
}

/// A link from the step, keeping what it already holds, with the given properties laid over them.
fn keeping(
    batch: &mut dyn Writer,
    link_type: &str,
    (from, (to_type, to)): (&str, (&str, &str)),
    given: Option<(&str, Value)>,
) -> Result<Link, Refused> {
    let mut properties: Properties = batch
        .link(link_type, from, to)?
        .map(|l| l.properties)
        .unwrap_or_default();
    if let Some((key, value)) = given {
        properties.insert(key.to_string(), value);
    }
    batch.put_link(
        link_type,
        names::record::CAPABILITY,
        from,
        to_type,
        to,
        properties,
    )?;
    batch.link(link_type, from, to)?.ok_or_else(|| {
        Refused::Failure(format!(
            "the {link_type} from '{from}' to '{to}' was not stored"
        ))
    })
}

/// A Capability PART_OF_FLOW a Flow, with one PUTS_TOGETHER to each part and one CLOSES to each join (reflow2's
/// `part_of_flow_on` over `draw_flow_step`). The reply names every link to a part or join, drawn or already there,
/// as it stood before the call.
pub fn part_of_flow(batch: &mut dyn Writer, a: PartOfFlow) -> Result<Linked, Refused> {
    let mut edges = Drawn::default();
    let mut seen = BTreeSet::new();
    for (relation, ids) in [
        (names::link::PUTS_TOGETHER, &a.puts_together),
        (names::link::CLOSES, &a.closes),
    ] {
        for id in ids {
            if seen.insert((relation, id.as_str())) {
                edges.classify(&*batch, &a.capability_id, relation, id)?;
            }
        }
    }
    let parts = distinct(&a.puts_together);
    let joins = distinct(&a.closes);
    let order = a.step_order.map(|n| ("step_order", Value::Int(n)));
    let step = (&*a.capability_id, (names::record::FLOW, &*a.flow_id));
    if parts.is_empty() && joins.is_empty() {
        let link = keeping(batch, names::link::PART_OF_FLOW, step, order)?;
        return Ok(Linked::Step { link, edges });
    }

    let mut wrong: Vec<(&str, String)> = Vec::new();
    for (arg, id, want) in [
        (
            "capability_id",
            a.capability_id.as_str(),
            names::record::CAPABILITY,
        ),
        ("flow_id", a.flow_id.as_str(), names::record::FLOW),
    ] {
        if let Some(what) = what_is_wrong_with(&*batch, id, want)? {
            wrong.push((arg, what));
        }
    }
    for (arg, ids, want) in [
        ("puts_together", &parts, names::record::COMPONENT),
        ("closes", &joins, names::record::INTERFACE),
    ] {
        for id in ids {
            if let Some(what) = what_is_wrong_with(&*batch, id, want)? {
                wrong.push((arg, what));
            }
        }
    }
    if !wrong.is_empty() {
        let mut args: Vec<&str> = Vec::new();
        for (arg, _) in &wrong {
            if !args.contains(arg) {
                args.push(arg);
            }
        }
        let each: Vec<String> = wrong
            .iter()
            .map(|(arg, what)| format!("{arg}: {what}"))
            .collect();
        return Err(Refused::Refusal(format!(
            "Validation error on edge PART_OF_FLOW.{}: NOTHING WAS WRITTEN — {}. A step names the parts it puts \
             together in `puts_together` (Component ids) and the joins it makes in `closes` (Interface ids); fix \
             each one named and send the whole call again.",
            args.join(", "),
            each.join("; ")
        )));
    }

    let link = keeping(batch, names::link::PART_OF_FLOW, step, order)?;
    for part in &parts {
        keeping(
            batch,
            names::link::PUTS_TOGETHER,
            (&a.capability_id, (names::record::COMPONENT, part)),
            None,
        )?;
    }
    for join in &joins {
        keeping(
            batch,
            names::link::CLOSES,
            (&a.capability_id, (names::record::INTERFACE, join)),
            None,
        )?;
    }
    Ok(Linked::Step { link, edges })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::stand_in::StandInDesign;
    use search::stand_in::StandInSearch;

    fn step(capability: &str, flow: &str, parts: &[&str], joins: &[&str]) -> PartOfFlow {
        PartOfFlow {
            capability_id: capability.into(),
            flow_id: flow.into(),
            step_order: Some(2),
            puts_together: parts.iter().map(|p| (*p).to_string()).collect(),
            closes: joins.iter().map(|j| (*j).to_string()).collect(),
        }
    }

    fn the_design() -> (StandInDesign, StandInSearch) {
        let (d, s) = design();
        put(
            &d,
            "Capability",
            "cap:a",
            &[("name", "A"), ("description", "A")],
        );
        put(&d, "Flow", "flow:a", &[("name", "F")]);
        for id in ["comp:a", "comp:b"] {
            put(&d, "Component", id, &[("name", id), ("purpose", id)]);
        }
        put(&d, "Interface", "if:a", &[("name", "I")]);
        (d, s)
    }

    #[test]
    fn a_step_draws_its_parts_and_joins_once_and_names_what_was_there() {
        let (d, _search) = the_design();
        let mut b = batch(&d);
        let first = part_of_flow(
            &mut b,
            step("cap:a", "flow:a", &["comp:a", "comp:a"], &["if:a"]),
        )
        .unwrap();
        let Linked::Step { link, edges } = first else {
            panic!("{first:?}")
        };
        assert_eq!(link.properties["step_order"], Value::Int(2));
        assert_eq!(
            edges.drawn,
            ["cap:a PUTS_TOGETHER comp:a", "cap:a CLOSES if:a"]
        );
        let again =
            part_of_flow(&mut b, step("cap:a", "flow:a", &["comp:a", "comp:b"], &[])).unwrap();
        let Linked::Step { edges, .. } = again else {
            panic!("{again:?}")
        };
        assert_eq!(edges.drawn, ["cap:a PUTS_TOGETHER comp:b"]);
        assert_eq!(edges.already_present, ["cap:a PUTS_TOGETHER comp:a"]);
        assert!(
            b.link("CLOSES", "cap:a", "if:a").unwrap().is_some(),
            "a join left out is kept"
        );
        b.discard();
    }

    #[test]
    fn every_wrong_id_is_named_with_what_it_is_and_nothing_is_written() {
        let (d, _search) = the_design();
        let mut b = batch(&d);
        let words = refusal(part_of_flow(
            &mut b,
            step("cap:a", "flow:a", &["if:a", "comp:none"], &["comp:a"]),
        ));
        assert_eq!(
            words,
            "Validation error on edge PART_OF_FLOW.puts_together, closes: NOTHING WAS WRITTEN — puts_together: \
             'if:a' is an Interface, not a Component; puts_together: 'comp:none' names nothing in this design (it \
             must be a Component); closes: 'comp:a' is a Component, not an Interface. A step names the parts it \
             puts together in `puts_together` (Component ids) and the joins it makes in `closes` (Interface ids); \
             fix each one named and send the whole call again."
        );
        assert!(b.link("PART_OF_FLOW", "cap:a", "flow:a").unwrap().is_none());
        b.discard();
    }
}
