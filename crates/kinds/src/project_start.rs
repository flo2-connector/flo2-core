//! The project-start unit (detailed design 6, section 2): the work of `genesis`, which starts a design with its
//! Project and the genesis epoch, and of `set_closure_criterion`, which records on the Project what closure means
//! for its design.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/genesis.rs` (`GenesisOptions`, `genesis`, `project_mode_of`,
//! `existing_project_mode`), `closure.rs` (`CLOSURE_LEGS`, `set_closure_criterion`) and
//! `crates/reflow2-mcp/src/tools/capture.rs` (`GenesisReq`, `SetClosureCriterionReq`). reflow2's order of checks
//! is kept, and every one is made before anything is written (detailed design 6, section 3).
//!
//! `genesis` is guarded: once a design holds a Project it writes nothing, unless `rescan` asks it to start over, and
//! says so. Started over under the same id, the Project is put anew, so what it held and was not given again is not
//! kept, as reflow2 put it. The next steps `genesis` hands back name other tools, so they are written by its handler
//! in `tools`, which names each only while it is served (interface 10, rule 7).

use graph::{Expect, Properties, Record, Value, Writer};
use schema::names;
use serde::Deserialize;

use crate::Refused;
use crate::common::fields::not_found;
use crate::epoch::AddEpoch;

/// The id of the epoch `genesis` plants as the design's first, the anchor every later epoch follows.
pub const GENESIS_EPOCH_ID: &str = "epoch:genesis";

/// The five legs of closure, in the order reflow2's closure report walks them (`CLOSURE_LEGS`).
pub const CLOSURE_LEGS: &[&str] = &[
    "traceability",
    "budgets",
    "seams",
    "decisions",
    "provenance",
];

/// The mode a Project holds when none is stored (reflow2's `project_mode_of`), which is also the schema's default.
const FLEXIBLE: &str = "flexible";

/// `genesis`'s arguments (reflow2's `GenesisReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Genesis {
    pub project_id: String,
    pub name: String,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub objective: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub rescan: bool,
}

/// What `genesis` did, or found already there.
#[derive(Debug, Clone, PartialEq)]
pub struct Started {
    /// The Project id, as given.
    pub project_id: String,
    /// True when a Project was already there and `rescan` was not asked for: nothing was written.
    pub already_initialized: bool,
    /// The mode of the Project written, or of the first one found when nothing was written.
    pub project_mode: String,
}

/// `set_closure_criterion`'s arguments (reflow2's `SetClosureCriterionReq`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetClosureCriterion {
    #[serde(alias = "id", alias = "node_id")]
    pub project_id: String,
    pub legs: Vec<String>,
    pub threshold: f64,
}

/// Start the design through `batch` (reflow2's `genesis`): the Project, then the genesis epoch when there is none.
/// A design that already holds a Project is left as it is unless `rescan` is asked for; then the mode reported is
/// that of the first Project in id order.
pub fn genesis(batch: &mut dyn Writer, args: Genesis) -> Result<Started, Refused> {
    if !args.rescan && batch.count_records(Some(names::record::PROJECT))? > 0 {
        let first = batch
            .records_of_type(names::record::PROJECT)?
            .next()
            .transpose()?;
        return Ok(Started {
            project_id: args.project_id,
            already_initialized: true,
            project_mode: first.as_ref().map_or(FLEXIBLE.to_string(), mode_of),
        });
    }

    let mut properties = Properties::new();
    properties.insert("name".into(), Value::String(args.name));
    let optional = [
        ("domain", args.domain),
        ("objective", args.objective),
        ("mode", args.mode),
    ];
    for (field, value) in optional {
        if let Some(v) = value {
            properties.insert(field.into(), Value::String(v));
        }
    }
    batch.put_record(
        names::record::PROJECT,
        &args.project_id,
        properties,
        Expect::Either,
    )?;

    if batch
        .record(names::record::DESIGN_EPOCH, GENESIS_EPOCH_ID)?
        .is_none()
    {
        let anchor = AddEpoch {
            id: GENESIS_EPOCH_ID.into(),
            name: Some("Genesis".into()),
            epoch_type: Some("baseline".into()),
            sequence: Some(0),
            ..AddEpoch::default()
        };
        crate::epoch::add(batch, anchor, &[], false)?;
    }

    let project = stored(batch, &args.project_id, "genesis")?;
    Ok(Started {
        project_mode: mode_of(&project),
        project_id: args.project_id,
        already_initialized: false,
    })
}

/// Record on the Project which legs of closure count and the share of each that must close (reflow2's
/// `set_closure_criterion`), keeping everything else the Project holds. The Project as stored is returned.
pub fn set_closure_criterion(
    batch: &mut dyn Writer,
    args: SetClosureCriterion,
) -> Result<Record, Refused> {
    let id = args.project_id;
    let Some(existing) = batch.record(names::record::PROJECT, &id)? else {
        return Err(Refused::Refusal(not_found(names::record::PROJECT, &id)));
    };
    if args.legs.is_empty() {
        return Err(invalid(
            "closure_legs",
            format!(
                "a closure criterion names at least one leg (of {}); an empty list would make every design close",
                CLOSURE_LEGS.join(", ")
            ),
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for leg in &args.legs {
        if !CLOSURE_LEGS.contains(&leg.as_str()) {
            return Err(invalid(
                "closure_legs",
                format!(
                    "'{leg}' is not a closure leg (one of {})",
                    CLOSURE_LEGS.join(", ")
                ),
            ));
        }
        if !seen.insert(leg.as_str()) {
            return Err(invalid("closure_legs", format!("'{leg}' is named twice")));
        }
    }
    let threshold = args.threshold;
    if !(0.0..=100.0).contains(&threshold) || threshold.is_nan() {
        return Err(invalid(
            "closure_threshold",
            format!(
                "{threshold} is not a share: the threshold is the percentage of each counted leg that must close, \
                 0 to 100"
            ),
        ));
    }

    let mut properties = existing.properties;
    properties.insert(
        "closure_legs".into(),
        Value::List(args.legs.into_iter().map(Value::String).collect()),
    );
    properties.insert("closure_threshold".into(), Value::Float(threshold));
    batch.put_record(names::record::PROJECT, &id, properties, Expect::Existing)?;
    stored(batch, &id, "set_closure_criterion")
}

/// A Project's mode as stored, or `flexible` when it holds none (reflow2's `project_mode_of`).
fn mode_of(project: &Record) -> String {
    project
        .properties
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or(FLEXIBLE)
        .to_string()
}

fn stored(batch: &dyn Writer, id: &str, tool: &str) -> Result<Record, Refused> {
    batch.record(names::record::PROJECT, id)?.ok_or_else(|| {
        Refused::Failure(format!(
            "{tool}: the {} '{id}' was written and is not there",
            names::record::PROJECT
        ))
    })
}

fn invalid(property: &str, message: String) -> Refused {
    Refused::Refusal(format!(
        "Validation error on {}.{property}: {message}",
        names::record::PROJECT
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{batch, design, refusal};
    use graph::Reader as _;

    fn starting(id: &str, name: &str) -> Genesis {
        Genesis {
            project_id: id.into(),
            name: name.into(),
            ..Genesis::default()
        }
    }

    fn criterion(id: &str, legs: &[&str], threshold: f64) -> SetClosureCriterion {
        SetClosureCriterion {
            project_id: id.into(),
            legs: legs.iter().map(|l| l.to_string()).collect(),
            threshold,
        }
    }

    fn text(v: &str) -> Value {
        Value::String(v.into())
    }

    #[test]
    fn genesis_starts_a_design_once_and_writes_nothing_after() {
        let (d, _) = design();
        let mut b = batch(&d);
        let started = genesis(&mut b, starting("proj:a", "A")).unwrap();
        assert!(!started.already_initialized);
        assert_eq!(started.project_mode, "flexible");
        let project = b.record(names::record::PROJECT, "proj:a").unwrap().unwrap();
        assert_eq!(project.properties["status"], text("active"));
        let epoch = b
            .record(names::record::DESIGN_EPOCH, GENESIS_EPOCH_ID)
            .unwrap()
            .unwrap();
        assert_eq!(epoch.properties["epoch_type"], text("baseline"));
        assert_eq!(epoch.properties["sequence"], Value::Int(0));
        assert_eq!(epoch.properties["status"], text("arrived"));

        let rigid = Genesis {
            mode: Some("rigid".into()),
            ..starting("proj:b", "B")
        };
        let again = genesis(&mut b, rigid).unwrap();
        assert!(again.already_initialized);
        assert_eq!(again.project_id, "proj:b");
        assert_eq!(
            again.project_mode, "flexible",
            "the mode of the Project there"
        );
        assert!(
            b.record(names::record::PROJECT, "proj:b")
                .unwrap()
                .is_none(),
            "nothing is written"
        );
    }

    #[test]
    fn a_rescan_puts_the_project_anew_and_leaves_an_epoch_there_as_it_is() {
        let (d, _) = design();
        let mut b = batch(&d);
        let first = Genesis {
            mode: Some("rigid".into()),
            ..starting("proj:a", "A")
        };
        genesis(&mut b, first).unwrap();
        set_closure_criterion(&mut b, criterion("proj:a", &["seams"], 80.0)).unwrap();
        let again = Genesis {
            rescan: true,
            ..starting("proj:a", "A again")
        };
        let started = genesis(&mut b, again).unwrap();
        assert!(!started.already_initialized);
        assert_eq!(
            started.project_mode, "flexible",
            "a mode not given again is not kept"
        );
        let project = b.record(names::record::PROJECT, "proj:a").unwrap().unwrap();
        assert!(!project.properties.contains_key("closure_legs"));
        assert_eq!(project.properties["name"], text("A again"));
        assert_eq!(
            b.record(names::record::DESIGN_EPOCH, GENESIS_EPOCH_ID)
                .unwrap()
                .unwrap()
                .properties["name"],
            text("Genesis")
        );
    }

    #[test]
    fn the_criterion_keeps_what_the_project_holds_and_refuses_what_is_not_a_criterion() {
        let (d, _) = design();
        let mut b = batch(&d);
        let with_domain = Genesis {
            domain: Some("software".into()),
            ..starting("proj:a", "A")
        };
        genesis(&mut b, with_domain).unwrap();
        let record = set_closure_criterion(
            &mut b,
            criterion("proj:a", &["budgets", "traceability"], 50.5),
        )
        .unwrap();
        assert_eq!(
            record.properties["closure_legs"],
            Value::List(vec![text("budgets"), text("traceability")])
        );
        assert_eq!(record.properties["closure_threshold"], Value::Float(50.5));
        assert_eq!(record.properties["domain"], text("software"));

        let mut refused = |legs: &[&str], threshold: f64| {
            refusal(set_closure_criterion(
                &mut b,
                criterion("proj:a", legs, threshold),
            ))
        };
        assert_eq!(
            refused(&[], 50.0),
            "Validation error on Project.closure_legs: a closure criterion names at least one leg (of \
             traceability, budgets, seams, decisions, provenance); an empty list would make every design close"
        );
        assert_eq!(
            refused(&["speed"], 50.0),
            "Validation error on Project.closure_legs: 'speed' is not a closure leg (one of traceability, budgets, \
             seams, decisions, provenance)"
        );
        assert_eq!(
            refused(&["seams", "seams"], 50.0),
            "Validation error on Project.closure_legs: 'seams' is named twice"
        );
        assert_eq!(
            refused(&["seams"], -1.0),
            "Validation error on Project.closure_threshold: -1 is not a share: the threshold is the percentage of \
             each counted leg that must close, 0 to 100"
        );
        let words = refusal(set_closure_criterion(
            &mut b,
            criterion("proj:none", &["seams"], 50.0),
        ));
        assert!(
            words.starts_with("Node not found: Project proj:none."),
            "{words}"
        );
        assert_eq!(
            b.record(names::record::PROJECT, "proj:a")
                .unwrap()
                .unwrap()
                .properties["closure_threshold"],
            Value::Float(50.5),
            "a refusal writes nothing"
        );
    }
}
