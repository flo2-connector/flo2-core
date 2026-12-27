//! A component's built reading (detailed design 6, section 2, the artifact unit): how much of it the design
//! shows built, worked out when it is read and never written.
//!
//! Restated from reflow2 0.105.0 `crates/reflow2-core/tests/built_work_reads_as_built.rs`, calling flo2-core's
//! `kinds::artifact` over the stand-in design and results (since 2026-12-23). reflow2's fifth test there (`understated_status_agrees_with_the_
//! reading`) reads gap detection, which comes with `checks`, and is not restated here. Hand-made fixtures only.

use std::time::Duration;

use graph::stand_in::{StandInDesign, StandInReader};
use graph::{Expect, Properties, Reader as _, Value, Writer as _, WriterFacts, props};
use kinds::artifact::{BuildState, built_reading, component_build};
use views::Results as _;
use views::stand_in::StandInResults;

/// The type of the one record holding `id`: a link is put with each end's type (owner's word of 2026-12-08).
fn type_of<R: graph::Reader + ?Sized>(reader: &R, id: &str) -> String {
    match reader.record_by_id(id).unwrap() {
        graph::ById::One(record) => record.record_type,
        other => panic!("{id} is not held by one record: {other:?}"),
    }
}

struct Fixture {
    design: StandInDesign,
    results: StandInResults,
}

fn fixture() -> Fixture {
    let nothing = StandInReader::new().with_settings(graph::settings(schema::the_schema()));
    let definitions = kinds::common::definitions::view_definitions();
    Fixture {
        design: StandInDesign::new("6666666666666666", nothing),
        results: StandInResults::new().with_definitions(definitions),
    }
}

type Row = (&'static str, String, Properties);

impl Fixture {
    /// Write the records, then the links, in one batch.
    fn put(&self, records: Vec<Row>, links: &[(&str, &str, &str)]) {
        let mut batch = self
            .design
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap();
        for (t, id, p) in records {
            batch.put_record(t, &id, p, Expect::New).unwrap();
        }
        for (t, from, to) in links {
            let (ft, tt) = (type_of(&batch, from), type_of(&batch, to));
            batch
                .put_link(t, &ft, from, &tt, to, Properties::new())
                .unwrap();
        }
        batch.commit().unwrap();
    }

    fn build(&self, id: &str) -> kinds::artifact::ComponentBuild {
        let view = self.design.view();
        component_build(&*self.results.kept_of(&*view), &*view, id).unwrap()
    }

    fn stored_status(&self, id: &str) -> Option<String> {
        self.design
            .view()
            .record("Component", id)
            .unwrap()
            .and_then(|r| {
                r.properties
                    .get("status")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
    }
}

fn component(id: &str, status: Option<&str>) -> Row {
    let mut p = props! {"name" => id, "purpose" => "hosts the thing"};
    if let Some(s) = status {
        p.insert("status".into(), Value::String(s.into()));
    }
    ("Component", id.to_string(), p)
}

fn cap(id: &str, status: &str) -> Row {
    (
        "Capability",
        id.to_string(),
        props! {"name" => id, "description" => "does the thing", "status" => status},
    )
}

fn artifact(id: &str, status: &str) -> Row {
    (
        "Artifact",
        id.to_string(),
        props! {"name" => id, "location" => format!("src/{id}.rs"), "status" => status},
    )
}

fn check(id: &str, status: &str) -> Row {
    (
        "Verification",
        id.to_string(),
        props! {"name" => id, "method" => "test", "status" => status},
    )
}

#[test]
fn a_component_whose_capabilities_are_all_realized_reads_built_and_its_status_is_unchanged() {
    let f = fixture();
    f.put(
        vec![
            component("cmp:engine", Some("planned")),
            cap("cap:a", "realized"),
            cap("cap:b", "verified"),
        ],
        &[
            ("ALLOCATED_TO", "cap:a", "cmp:engine"),
            ("ALLOCATED_TO", "cap:b", "cmp:engine"),
        ],
    );
    let build = f.build("cmp:engine");
    assert_eq!(build.state(), BuildState::Built, "{build:?}");
    assert_eq!(build.capabilities_allocated, ["cap:a", "cap:b"]);
    assert_eq!(build.capabilities_built, ["cap:a", "cap:b"]);

    let reading = built_reading(&f.results, &*f.design.view(), "cmp:engine").unwrap();
    assert_eq!(reading.reads_as, BuildState::Built);
    assert_eq!(reading.capabilities_allocated, 2);
    assert_eq!(reading.capabilities_built, 2);
    assert_eq!(reading.files_built, 0);
    assert_eq!(reading.checks_passing, 0);
    // `reads_as` goes on the wire in snake case (`built`, `partly_built`, `not_built`): `tools`' tests of
    // `get_node` and `scan_nodes` read it there.
    assert_eq!(
        f.stored_status("cmp:engine").as_deref(),
        Some("planned"),
        "the reading is worked out beside the stored status and never writes it"
    );
}

#[test]
fn a_component_with_no_built_evidence_reads_not_built() {
    let f = fixture();
    f.put(
        vec![
            component("cmp:idle", None),
            cap("cap:planned", "planned"),
            cap("cap:going", "in_progress"),
            // A file nobody has said is built, and a check that does not pass, are not evidence of a build.
            artifact("art:stub", "planned"),
            check("ver:red", "failing"),
        ],
        &[
            ("ALLOCATED_TO", "cap:planned", "cmp:idle"),
            ("ALLOCATED_TO", "cap:going", "cmp:idle"),
            ("REALIZES", "art:stub", "cmp:idle"),
            ("VERIFIES", "ver:red", "cmp:idle"),
        ],
    );
    let before = f.stored_status("cmp:idle");
    let build = f.build("cmp:idle");
    assert_eq!(build.state(), BuildState::NotBuilt, "{build:?}");
    assert_eq!(build.capabilities_allocated.len(), 2);
    assert!(build.capabilities_built.is_empty());
    assert!(build.files_built.is_empty());
    assert!(build.checks_passing.is_empty());
    assert_eq!(
        f.stored_status("cmp:idle"),
        before,
        "the status is as it was"
    );

    // And a component with nothing at all, and an id no record holds.
    f.put(vec![component("cmp:empty", Some("planned"))], &[]);
    assert_eq!(f.build("cmp:empty").state(), BuildState::NotBuilt);
    assert_eq!(f.build("cmp:nowhere").state(), BuildState::NotBuilt);
}

#[test]
fn a_component_with_some_of_its_function_built_reads_partly_built() {
    let f = fixture();
    f.put(
        vec![
            component("cmp:half", Some("planned")),
            cap("cap:done", "realized"),
            cap("cap:todo", "planned"),
            // A realized file on the part itself, while a function it hosts is still unbuilt.
            component("cmp:file", Some("planned")),
            cap("cap:unbuilt", "planned"),
            artifact("art:main", "realized"),
            // A part that hosts no function and has a passing check of its own.
            component("cmp:checked", Some("planned")),
            check("ver:green", "passing"),
        ],
        &[
            ("ALLOCATED_TO", "cap:done", "cmp:half"),
            ("ALLOCATED_TO", "cap:todo", "cmp:half"),
            ("ALLOCATED_TO", "cap:unbuilt", "cmp:file"),
            ("REALIZES", "art:main", "cmp:file"),
            ("VERIFIES", "ver:green", "cmp:checked"),
        ],
    );
    let build = f.build("cmp:half");
    assert_eq!(build.state(), BuildState::PartlyBuilt, "{build:?}");
    assert_eq!(build.reading().capabilities_built, 1);
    assert_eq!(build.reading().capabilities_allocated, 2);

    let build = f.build("cmp:file");
    assert_eq!(build.state(), BuildState::PartlyBuilt, "{build:?}");
    assert_eq!(build.files_built, ["art:main"]);

    let build = f.build("cmp:checked");
    assert_eq!(build.state(), BuildState::Built, "{build:?}");
    assert_eq!(build.checks_passing, ["ver:green"]);
}

#[test]
fn a_withdrawn_capability_is_neither_built_nor_waiting() {
    let f = fixture();
    f.put(
        vec![
            component("cmp:x", Some("planned")),
            cap("cap:kept", "realized"),
            cap("cap:withdrawn", "planned"),
            (
                "Decision",
                "dec:drop-it".to_string(),
                props! {"name" => "drop it", "decision" => "withdraw cap:withdrawn", "status" => "accepted"},
            ),
        ],
        &[
            ("ALLOCATED_TO", "cap:kept", "cmp:x"),
            ("ALLOCATED_TO", "cap:withdrawn", "cmp:x"),
            ("OBSOLETES", "dec:drop-it", "cap:withdrawn"),
        ],
    );
    let build = f.build("cmp:x");
    assert_eq!(
        build.capabilities_allocated,
        ["cap:kept"],
        "a capability an accepted decision withdrew is not the part's function any more"
    );
    assert_eq!(build.state(), BuildState::Built, "{build:?}");
}
