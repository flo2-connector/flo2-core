//! `move_component` and `contain_component`: a Component put under one parent on the containment spine, every
//! other parent it had detached and named (detailed design 6, section 2, the unit "typed links and their review").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`move_component_on`,
//! `contain_component_on`), their request types in `service.rs`, and reflow2-core `hierarchy.rs` (`move_component`,
//! `MoveOutcome`, `Ladder`, `DEFAULT_RUNGS`, `decomposition_ladder`, `component_level`) and `graph.rs`
//! (`contain_component`). `contain_component` is a move with its ends the other way round, as in reflow2: a child
//! has one parent on the spine. How the two levels relate is said, never enforced. Where reflow2's note on the
//! levels sends the reader to `hierarchy_issues`, it says what is true and does not name it: that tool is not kept
//! (interface 10, rule 7; the owner's word of 2026-12-09). Its pointer to `add_component` was left out until that
//! tool was served, and is back since build 5 step 16.

use schema::names;
use serde::Deserialize;

use graph::{Properties, Reader, Record, Value, Writer};

use crate::Refused;
use crate::common::fields::not_found;
use crate::common::near_match::withdrawn;

/// The ladder a design has when its Project declares none, bottom first (reflow2's `DEFAULT_RUNGS`).
pub const DEFAULT_RUNGS: [&str; 5] = [
    "component",
    "subsystem",
    "system",
    "system_of_systems",
    "enterprise",
];

/// `move_component`'s arguments: the Component to move, and the one that contains it afterwards.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct MoveComponentReq", deny_unknown_fields)]
pub struct MoveComponent {
    #[serde(alias = "from_id", alias = "node_id")]
    pub child_id: String,
    #[serde(alias = "to_id", alias = "parent_id")]
    pub new_parent_id: String,
}

/// `contain_component`'s arguments: the parent first, then the child.
#[derive(Debug, Clone, Deserialize)]
#[serde(expecting = "struct ContainComponentReq", deny_unknown_fields)]
pub struct ContainComponent {
    #[serde(alias = "parent_id", alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "child_id")]
    pub to_id: String,
}

/// What a move did (reflow2's `MoveOutcome`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// The Component that moved.
    pub child_id: String,
    /// Its parent now.
    pub new_parent_id: String,
    /// Every parent detached by the move, sorted. Empty when the component had none.
    pub detached: Vec<String>,
    /// The new parent already contained it, so only the other parents came off.
    pub already_there: bool,
    /// How the two levels relate, when the parent is not exactly one rung above the child.
    pub level_note: Option<String>,
    /// When a parent was detached: that the containment is design history, and the call that keeps it.
    pub history_note: Option<String>,
}

/// This design's ladder, bottom first: the first Project by id that declares `decomposition_levels` and that no
/// accepted decision has withdrawn, or [`DEFAULT_RUNGS`] (reflow2's `decomposition_ladder`, which asks no Project
/// whether it stands). The hierarchy gap check reads it too.
pub fn ladder<R: Reader + ?Sized>(reader: &R) -> Result<Vec<String>, graph::GraphError> {
    let mut projects = Vec::new();
    for project in reader.records_of_type(names::record::PROJECT)? {
        let project = project?;
        if !withdrawn(reader, &project.id)? {
            projects.push(project);
        }
    }
    Ok(ladder_of(projects))
}

/// The ladder a design's Projects declare, of those that stand: the first by id that declares
/// `decomposition_levels`, or [`DEFAULT_RUNGS`].
pub fn ladder_of(mut projects: Vec<Record>) -> Vec<String> {
    projects.sort_by(|a, b| a.id.cmp(&b.id));
    for project in projects {
        if let Some(Value::List(items)) = project.properties.get("decomposition_levels") {
            let rungs: Vec<String> = items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            if !rungs.is_empty() {
                return rungs;
            }
        }
    }
    DEFAULT_RUNGS.iter().map(|r| (*r).to_string()).collect()
}

/// A Component's declared level, or the bottom of the default ladder (reflow2's `component_level`).
fn level_of<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<String, Refused> {
    Ok(reader
        .record(names::record::COMPONENT, id)?
        .and_then(|r| {
            r.properties
                .get("level")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_else(|| DEFAULT_RUNGS[0].to_string()))
}

/// How the parent's level stands to the child's on `rungs`, when it is not exactly one rung above.
fn level_note(rungs: &[String], parent: (&str, &str), child: (&str, &str)) -> Option<String> {
    let ((parent_id, parent_level), (child_id, child_level)) = (parent, child);
    let rank = |level: &str| rungs.iter().position(|r| r == level);
    match (rank(parent_level), rank(child_level)) {
        (Some(p), Some(c)) => match p as i64 - c as i64 {
            1 => None,
            0 => Some(format!(
                "'{parent_id}' and '{child_id}' are both at level '{child_level}', so this containment is a \
                 level_mismatch — a parent should sit exactly one rung above its child. Set the levels with \
                 add_component."
            )),
            d if d < 0 => Some(format!(
                "'{parent_id}' (level '{parent_level}') sits BELOW '{child_id}' (level '{child_level}') — the \
                 containment is inverted, a level_mismatch."
            )),
            _ => Some(format!(
                "'{parent_id}' (level '{parent_level}') is more than one rung above '{child_id}' (level \
                 '{child_level}') — a missing_intermediate_level."
            )),
        },
        (parent_rank, child_rank) => {
            let off: Vec<&str> = [
                parent_rank.is_none().then_some(parent_level),
                child_rank.is_none().then_some(child_level),
            ]
            .into_iter()
            .flatten()
            .collect();
            Some(format!(
                "no level advice: {} is not a rung on this design's ladder ({}). The move was made, and this is an \
                 unknown_level.",
                off.join(" and "),
                rungs.join(" ▸ ")
            ))
        }
    }
}

/// Put `child_id` under `new_parent_id` on the spine, detaching every other parent it has, whatever type holds it
/// (reflow2's `move_component`). Both must be Components; a component never contains itself.
pub fn move_component(batch: &mut dyn Writer, a: MoveComponent) -> Result<Moved, Refused> {
    let (child_id, new_parent_id) = (a.child_id, a.new_parent_id);
    if child_id == new_parent_id {
        return Err(Refused::Refusal(format!(
            "Validation error on {}.move_component: '{child_id}' cannot contain itself.",
            names::record::COMPONENT
        )));
    }
    for (role, id) in [("child", &child_id), ("new parent", &new_parent_id)] {
        if batch.record(names::record::COMPONENT, id)?.is_none() {
            return Err(Refused::Refusal(not_found(
                &format!("{} ({role})", names::record::COMPONENT),
                id,
            )));
        }
    }

    let parents: Vec<String> = batch
        .links_in(&child_id, Some(names::link::CONTAINS))?
        .map(|l| l.map(|l| l.from))
        .collect::<Result<_, _>>()?;
    let mut detached = Vec::new();
    for parent in parents {
        if parent == new_parent_id {
            continue;
        }
        batch.delete_link(names::link::CONTAINS, &parent, &child_id)?;
        detached.push(parent);
    }
    detached.sort();

    let already_there = batch
        .link(names::link::CONTAINS, &new_parent_id, &child_id)?
        .is_some();
    if !already_there {
        batch.put_link(
            names::link::CONTAINS,
            names::record::COMPONENT,
            &new_parent_id,
            names::record::COMPONENT,
            &child_id,
            Properties::new(),
        )?;
    }

    let child_level = level_of(&*batch, &child_id)?;
    let parent_level = level_of(&*batch, &new_parent_id)?;
    let rungs = ladder(&*batch)?;
    let level_note = level_note(
        &rungs,
        (&new_parent_id, &parent_level),
        (&child_id, &child_level),
    );
    let history_note = (!detached.is_empty()).then(|| {
        let names = detached
            .iter()
            .map(|p| format!("'{p}'"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "Detached {names} from '{child_id}'. That containment is design history: if this move is not already \
             on the record, snapshot_before_change against '{child_id}' preserves it — taken BEFORE the edit it \
             captures the previous parent, and taken after it captures this one."
        )
    });
    Ok(Moved {
        child_id,
        new_parent_id,
        detached,
        already_there,
        level_note,
        history_note,
    })
}

/// A parent Component CONTAINS a child, any other parent of the child detached (reflow2's `contain_component_on`,
/// which moves the child under the parent).
pub fn contain_component(batch: &mut dyn Writer, a: ContainComponent) -> Result<Moved, Refused> {
    move_component(
        batch,
        MoveComponent {
            child_id: a.to_id,
            new_parent_id: a.from_id,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, put, refusal};
    use graph::stand_in::StandInDesign;

    fn component(d: &StandInDesign, id: &str, level: Option<&str>) {
        let mut fields = vec![("name", id), ("purpose", id)];
        if let Some(level) = level {
            fields.push(("level", level));
        }
        put(d, names::record::COMPONENT, id, &fields);
    }

    fn moved(child: &str, parent: &str) -> MoveComponent {
        MoveComponent {
            child_id: child.into(),
            new_parent_id: parent.into(),
        }
    }

    #[test]
    fn a_move_detaches_every_other_parent_and_names_each() {
        let (d, _search) = design();
        component(&d, "comp:a", None);
        component(&d, "comp:b", None);
        component(&d, "comp:sub", Some("subsystem"));
        put(&d, "Project", "proj:a", &[("name", "P")]);
        let mut b = batch(&d);
        let first = contain_component(
            &mut b,
            ContainComponent {
                from_id: "comp:sub".into(),
                to_id: "comp:a".into(),
            },
        )
        .unwrap();
        assert!(first.detached.is_empty() && !first.already_there);
        assert_eq!(first.level_note, None, "a subsystem sits one rung above");
        assert_eq!(first.history_note, None);
        b.put_link(
            "CONTAINS",
            "Project",
            "proj:a",
            names::record::COMPONENT,
            "comp:a",
            Properties::new(),
        )
        .unwrap();

        let second = move_component(&mut b, moved("comp:a", "comp:b")).unwrap();
        assert_eq!(second.detached, ["comp:sub", "proj:a"]);
        assert!(
            second
                .history_note
                .as_deref()
                .unwrap()
                .starts_with("Detached 'comp:sub', 'proj:a' from 'comp:a'.")
        );
        assert!(
            second
                .level_note
                .as_deref()
                .unwrap()
                .ends_with("a parent should sit exactly one rung above its child. Set the levels with add_component.")
        );
        let parents: Vec<String> = b
            .links_in("comp:a", Some("CONTAINS"))
            .unwrap()
            .map(|l| l.unwrap().from)
            .collect();
        assert_eq!(parents, ["comp:b"]);

        let again = move_component(&mut b, moved("comp:a", "comp:b")).unwrap();
        assert!(again.already_there && again.detached.is_empty());
        b.discard();
    }

    #[test]
    fn the_levels_are_ranked_on_the_designs_own_ladder_and_one_off_it_is_said() {
        let rungs: Vec<String> = ["part", "assembly", "machine"]
            .iter()
            .map(|r| (*r).to_string())
            .collect();
        assert_eq!(
            level_note(&rungs, ("m", "machine"), ("p", "part")).unwrap(),
            "'m' (level 'machine') is more than one rung above 'p' (level 'part') — a missing_intermediate_level."
        );
        assert_eq!(
            level_note(&rungs, ("p", "part"), ("a", "assembly")).unwrap(),
            "'p' (level 'part') sits BELOW 'a' (level 'assembly') — the containment is inverted, a level_mismatch."
        );
        assert_eq!(level_note(&rungs, ("a", "assembly"), ("p", "part")), None);
        assert_eq!(
            level_note(&rungs, ("m", "machine"), ("c", "component")).unwrap(),
            "no level advice: component is not a rung on this design's ladder (part ▸ assembly ▸ machine). The \
             move was made, and this is an unknown_level."
        );

        let (d, _search) = design();
        put(&d, "Project", "proj:a", &[("name", "P")]);
        let mut b = batch(&d);
        assert_eq!(ladder(&b).unwrap(), DEFAULT_RUNGS);
        let declared = Value::List(rungs.iter().cloned().map(Value::String).collect());
        b.put_record(
            "Project",
            "proj:b",
            Properties::from_iter([
                ("name".to_string(), Value::String("Q".into())),
                ("decomposition_levels".to_string(), declared),
            ]),
            graph::Expect::New,
        )
        .unwrap();
        assert_eq!(
            ladder(&b).unwrap(),
            rungs,
            "the first Project by id that declares one"
        );
        b.discard();
    }

    #[test]
    fn a_component_never_contains_itself_and_both_ends_must_be_components() {
        let (d, _search) = design();
        component(&d, "comp:a", None);
        put(
            &d,
            "Requirement",
            "req:a",
            &[("name", "A"), ("statement", "A")],
        );
        let mut b = batch(&d);
        assert_eq!(
            refusal(move_component(&mut b, moved("comp:a", "comp:a"))),
            "Validation error on Component.move_component: 'comp:a' cannot contain itself."
        );
        assert!(
            refusal(move_component(&mut b, moved("req:a", "comp:a")))
                .starts_with("Node not found: Component (child) req:a. IF YOU ISSUED")
        );
        assert!(
            refusal(move_component(&mut b, moved("comp:a", "comp:none")))
                .starts_with("Node not found: Component (new parent) comp:none.")
        );
        b.discard();
    }
}
