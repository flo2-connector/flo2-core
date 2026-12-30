//! The rules of `kinds` that a module above asks of what it has read itself: each is handed values and reads nothing, so
//! no design stands behind these tests, not even a stand-in's.

use graph::{Link, Properties, Record, Value, props};
use kinds::artifact::{BuildState, ComponentBuild};
use kinds::common::keep_prior::{keeps_earlier_content, oldest_first};
use kinds::common::pin::Pin;
use kinds::typed_links::schedule::modality_of_claim;
use kinds::typed_links::spine::{DEFAULT_RUNGS, ladder_of};
use kinds::typed_links::{DESIGN_NODE_REFERENCE, may_stand_for_another, stands_for};

fn record(record_type: &str, id: &str, properties: Properties) -> Record {
    Record {
        record_type: record_type.to_string(),
        id: id.to_string(),
        properties,
    }
}

/// A capability, a file and a check each count by their own status, once, in order of id.
#[test]
fn a_components_build_is_worked_out_of_the_evidence_handed_in() {
    let of = |list: &[(&str, Option<&str>)]| -> Vec<(String, Option<String>)> {
        list.iter()
            .map(|(id, status)| ((*id).to_string(), status.map(str::to_string)))
            .collect()
    };
    let build = ComponentBuild::of(
        of(&[
            ("cap:b", Some("verified")),
            ("cap:a", Some("realized")),
            ("cap:c", None),
            ("cap:b", Some("verified")),
        ]),
        of(&[("art:a", Some("planned")), ("art:b", Some("realized"))]),
        of(&[("ver:a", Some("failing")), ("ver:b", Some("passing"))]),
    );
    assert_eq!(build.capabilities_allocated, ["cap:a", "cap:b", "cap:c"]);
    assert_eq!(build.capabilities_built, ["cap:a", "cap:b"]);
    assert_eq!(build.files_built, ["art:b"]);
    assert_eq!(build.checks_passing, ["ver:b"]);
    assert_eq!(build.state(), BuildState::PartlyBuilt);
    let nothing = ComponentBuild::of(of(&[("cap:a", None)]), Vec::new(), Vec::new());
    assert!(!nothing.has_evidence());
}

/// By the sequence of the epoch, then the revision as a number, then the id; a release's status snapshot keeps no
/// earlier content.
#[test]
fn snapshots_are_put_oldest_first() {
    let snapshot = |id: &str, sequence| (record("Snapshot", id, Properties::new()), sequence);
    let ordered = oldest_first(vec![
        snapshot("snap:e:x:r10", Some(2)),
        snapshot("snap:e:x:r2", Some(2)),
        snapshot("snap:e:x", Some(2)),
        snapshot("snap:late:x", Some(3)),
        snapshot("snap:b", None),
        snapshot("snap:a", Some(0)),
        snapshot("snap:before", Some(-1)),
    ]);
    let ordered: Vec<&str> = ordered.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ordered,
        [
            "snap:before",
            "snap:a",
            "snap:b",
            "snap:e:x",
            "snap:e:x:r2",
            "snap:e:x:r10",
            "snap:late:x"
        ]
    );
    assert!(keeps_earlier_content("snap:e:x"));
    assert!(!keeps_earlier_content("snap:release-status:rel:one"));
}

#[test]
fn a_pin_a_reference_and_a_claim_are_read_from_the_record_or_the_link_alone() {
    let pin = Pin::read(record(
        "Resource",
        "dep:other",
        props! {"name" => "Other", "dependency_graph_id" => "g", "member_relation" => "uses, part_of"},
    ));
    assert_eq!((pin.id.as_str(), pin.name.as_str()), ("dep:other", "Other"));
    assert_eq!(pin.graph_id.as_deref(), Some("g"));
    assert!(pin.is("uses") && pin.is("part_of") && !pin.is("supersedes"));

    assert!(may_stand_for_another("xref:g:req:a") && !may_stand_for_another("req:a"));
    let reference = |kind: &str, there: &str| {
        let said =
            props! {"resource_type" => kind, "design_graph_id" => "g", "design_node_id" => there};
        stands_for(&record("Resource", "xref:g:req:a", said))
    };
    assert_eq!(
        reference(DESIGN_NODE_REFERENCE, "req:a"),
        Some(("g".to_string(), "req:a".to_string()))
    );
    assert_eq!(reference(DESIGN_NODE_REFERENCE, " "), None);
    assert_eq!(reference("design-dependency", "req:a"), None);

    let claim = |properties| {
        modality_of_claim(&Link {
            link_type: "SCHEDULED_FOR".to_string(),
            from: "cap:a".to_string(),
            to: "epoch:one".to_string(),
            properties,
        })
    };
    assert_eq!(claim(props! {"modality" => "required"}), "required");
    assert_eq!(claim(Properties::new()), "expected");
}

/// The first Project by id that declares rungs, whatever order they are handed in; reflow2's five when none does.
#[test]
fn the_ladder_is_the_first_a_project_declares() {
    let project = |id: &str, rungs: Option<&[&str]>| {
        let mut properties = Properties::new();
        if let Some(rungs) = rungs {
            let rungs = rungs.iter().map(|r| Value::from(*r)).collect();
            properties.insert("decomposition_levels".into(), Value::List(rungs));
        }
        record("Project", id, properties)
    };
    let declared = vec![
        project("proj:c", Some(&["leaf", "tree"])),
        project("proj:b", Some(&["part", "whole"])),
        project("proj:a", Some(&[])),
    ];
    assert_eq!(ladder_of(declared), ["part", "whole"]);
    assert_eq!(ladder_of(vec![project("proj:a", None)]), DEFAULT_RUNGS);
    assert_eq!(ladder_of(Vec::new()), DEFAULT_RUNGS);
}
