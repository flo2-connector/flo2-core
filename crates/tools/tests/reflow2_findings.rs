//! The gap checks brought over so far find what reflow2 0.105.0 finds, with the same ids and words.
//!
//! `captured/findings_phase_coverage.json` holds, for ten designs made for the purpose, each design as reflow2
//! 0.105.0 exported it and its `detect_gaps` reply with room for everything, captured from its program on 2026-12-12
//! with the design in memory (one schema stamp is kept for all ten). Each design is imported here, the gap checks
//! run on it, the acknowledged findings set apart, and the open ones cut to the same size; reflow2's reply, kept to
//! the names the checks here can raise, must equal it row for row. Each later part of build 5 adds its checks and its
//! designs: `captured/findings_unsatisfied_to_unit_sweep.json` holds part 3's twenty-eight, and
//! `captured/findings_quantity_provenance_to_interface_pairing.json` part 4's twenty-nine, captured the same way on
//! 2026-12-12, and `captured/findings_undeclared_seams_to_incomplete_published_contracts.json` part 5's twenty-seven,
//! captured the same way on 2026-12-13.

use std::time::Duration;

use exchange::{ExportDocument, ImportOptions};
use graph::WriterFacts;
use serde_json::Value;
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::on_checks::{findings, names_raised};

const PHASE_COVERAGE: &str = include_str!("captured/findings_phase_coverage.json");
const UNSATISFIED_TO_UNIT_SWEEP: &str =
    include_str!("captured/findings_unsatisfied_to_unit_sweep.json");
const QUANTITY_PROVENANCE_TO_INTERFACE_PAIRING: &str =
    include_str!("captured/findings_quantity_provenance_to_interface_pairing.json");
const UNDECLARED_SEAMS_TO_INCOMPLETE_PUBLISHED_CONTRACTS: &str =
    include_str!("captured/findings_undeclared_seams_to_incomplete_published_contracts.json");

/// reflow2's words that flo2-core says otherwise in a finding, each a named difference (interface 10, section 8),
/// applied to reflow2's rows before they are compared.
const SAID_OTHERWISE: &[(&str, &str)] = &[
    (
        "One `allocate` call (this capability -> its component)",
        "One `draw_edges` item `allocate` (this capability -> its component)",
    ),
    // `propose_allocation` and `evaluate_allocation` are not kept: the sentence about them is left out.
    (
        " `propose_allocation` mechanises the PERFORMANCE answer only, and clusters capability-to-capability \
         `DEPENDS_ON`, which most designs have never declared — check it has edges to work with before trusting \
         it, and `evaluate_allocation` reports `modularity: null` when it has nothing to run on.",
        "",
    ),
    // `complies_with`, `violates_rule` and `constrains` are run here as `draw_edges` items.
    (
        "Say which element complies (complies_with, carrying the evidence when it was demonstrated), or flag what \
         does not (violates_rule).",
        "Say which element complies (a `draw_edges` item `complies_with`, carrying the evidence when it was \
         demonstrated), or flag what does not (a `draw_edges` item `violates_rule`).",
    ),
    (
        "For each, either complies_with the standard",
        "For each, either a `draw_edges` item `complies_with` to the standard",
    ),
    (
        "or violates_rule saying what format",
        "or a `draw_edges` item `violates_rule` saying what format",
    ),
    (
        "constrains with `unit` for a contribution",
        "a `draw_edges` item `constrains` with `unit` for a contribution",
    ),
    // `add_environment_rule` is not kept: a standard is recorded with `create_node`.
    (
        "Record it with add_environment_rule (rule_type `standard`, with `authority`, `reference` and `checker`) \
         and say the Project complies_with it.",
        "Record it with create_node with type `EnvironmentRule` (rule_type `standard`, with `authority`, \
         `reference` and `checker`) and say the Project complies with it (a `draw_edges` item `complies_with`).",
    ),
    // `set_violation_status` is not kept: a violation is triaged by drawing its link again (the owner's word of
    // 2026-12-12).
    (
        "Triage it with set_violation_status: `confirmed`",
        "Triage it by drawing the link again with create_edge, its `status` set and its other properties sent \
         again: `confirmed`",
    ),
    // `constrains`, `documents` and `deploy_to` are run here as `draw_edges` items.
    (
        "constrains with `source` beside the contribution",
        "a `draw_edges` item `constrains` with `source` beside the contribution",
    ),
    (
        "and `documents` to the Project",
        "and a `draw_edges` item `documents` to the Project",
    ),
    (
        "(deploy_to with the true status)",
        "(a `draw_edges` item `deploy_to` with the true status)",
    ),
    // `closure_report` and `reconcile_artifacts` are kept and not served yet: the sentences naming them are left out
    // until they are (the owner's word of 2026-12-12, for `closure_report`).
    (
        " Until then closure_report reads 'no closure criterion stated' and offers no verdict; it never closes on \
         silence and never supplies a default.",
        "",
    ),
    (
        " From then on the design can say the adapter exists and reconcile_artifacts notices when it drifts.",
        "",
    ),
    // `export_surface` and `set_requirement_designation` are not kept: the finding says what holds without them,
    // and a requirement is marked with `create_node` (the owner's word of 2026-12-12).
    (
        "a consumer mirroring this design gets contracts",
        "a consumer of this design gets contracts",
    ),
    (
        "`export_surface` carries published Interfaces, the artifacts that specify them, published Requirements and \
         the Project. ",
        "",
    ),
    (
        "so everything a consumer mirrors is structure",
        "so what it offers a consumer is structure",
    ),
    (
        " Measured on reflow2 itself 2026-09-22, a real consumer's mirror held 22 nodes and not one Requirement, \
         Capability or Decision.",
        "",
    ),
    (
        "with `set_requirement_designation` —",
        "with `create_node` (type `Requirement`, its id, `designation: published`) —",
    ),
    // The establish-taxonomy skill is not kept.
    (" (the establish-taxonomy skill)", ""),
    // A rule is delivered by `get_skill` and by `describe_schema` asked about one tool, its steps are set with
    // `create_node`, and `ci-gate` is not kept (the owner's word of 2026-12-12).
    (
        "get_skill and the tool list carry a rule ONLY",
        "get_skill, and describe_schema asked about one tool, carry a rule ONLY",
    ),
    (
        "(add_design_rule again with the same id)",
        "(create_node with type `DesignRule` and the same id, which keeps what it does not name)",
    ),
    (
        "adopt, link-artifacts, root-cause, ci-gate —",
        "adopt, link-artifacts, root-cause —",
    ),
    // `reconcile_deployment` and `reconcile_verification` are not kept.
    (
        " or fix the deployment, then reconcile_deployment again.",
        " or fix the deployment.",
    ),
    (
        ", or fix the thing under test, then reconcile_verification again.",
        ", or fix the thing under test.",
    ),
    // `release_report` is not kept (the owner's word of 2026-12-12).
    (
        "so release_report answers with an empty manifest and “does",
        "so “does",
    ),
    // `add_component` is not kept: a component's status is moved with `create_node`.
    (
        "Move each one with `add_component` — its id and `status`",
        "Move each one with `create_node` — type `Component`, its id and `status`",
    ), // `add_interface` is not kept: an interface is recorded with `create_node`, its links with `draw_edges` items.
    (
        "Record it with add_interface plus provides/consumes, or",
        "Record it with create_node (type `Interface`) and the `draw_edges` items `provides` and `consumes`, or",
    ),
    // `contains` is run here only as a `draw_edges` item.
    (
        "contain it under the Project with `contains` —",
        "contain it under the Project with a `draw_edges` item `contains` —",
    ),
    // `analyze_alternatives` and `collapse_decision` are not kept (the owner's word of 2026-12-13).
    (
        "Compare them with analyze_alternatives, then collapse_decision to settle it.",
        "Compare them, then settle it: set_decision_status to accepted, and draw OBSOLETES from the chosen alternative to each other one with review_relations.",
    ),
    // The link-ideas skill and `relation_candidates` are not kept (the owner's word of 2026-12-13).
    (
        "with the link-ideas skill (relation_candidates, then review_relations),",
        "with review_relations,",
    ),
    // `budget_report` is not kept.
    ("budget_report('", "The budget of '"),
    ("') = Exceeded:", "' reads Exceeded:"),
    // `invalidates` is run here only as a `draw_edges` item.
    (
        "(the `invalidates` tool)",
        "(a `draw_edges` item `invalidates`)",
    ),
    (
        "— the `invalidates` tool —",
        "— a `draw_edges` item `invalidates` —",
    ),
    // `set_violation_status` is not kept: the link is written again with `create_edge` (the owner's word of 2026-12-13).
    (
        "call `set_violation_status` with `status` `rejected` and `resolved_at` (the date it was fixed):",
        "write the VIOLATES_RULE link again with `create_edge`, its `props` carrying `status` `rejected` and `resolved_at` (the date it was fixed) beside every property it already has, since a link written again keeps none it is not given:",
    ),
    (
        "`set_violation_status` `confirmed` records",
        "`status` `confirmed` written the same way records",
    ),
    // `what_next` is kept and not served yet: it is left out until it is.
    (
        "(search results, what_next, a hub,",
        "(search results, a hub,",
    ),
    // `constrains` is run here only as a `draw_edges` item.
    (
        "a Constraint can `constrains` what it binds",
        "a Constraint can CONSTRAIN what it binds",
    ),
    (
        "and draw `constrains` to what it binds",
        "and join it to what it binds with a `draw_edges` item `constrains`",
    ),
    // `set_artifact_intent`, `set_interface_designation` and `set_interface_spec` are not kept: the property is set with `create_node`.
    (
        "`set_artifact_intent(audience: consumer)`",
        "`create_node` (type `Artifact`, its id, `audience: consumer`)",
    ),
    (
        "with set_interface_designation, or",
        "with create_node (type `Interface`, its id, `designation: published`), or",
    ),
    (
        "published surface, set_interface_designation says so.",
        "published surface, create_node (type `Interface`, its id, `designation: internal`) says so.",
    ),
    (
        "with set_interface_spec.",
        "with create_node (type `Interface`, its id, and each axis).",
    ),
];

/// The names whose rows reflow2's `detect_gaps` marks `parks: true`, a ruling that parks being the way to say their
/// state is deliberate (`heal::PARKING_READERS`, read by `lift_parks_route`). The mark is the tool's, not a check's:
/// it is checked here and taken off, and is carried with `detect_gaps`.
const PARKS_MARKED: &[&str] = &[
    "decision_overtaken_by_promotion",
    "defect_overtaken_by_change",
    "fix_without_recorded_cause",
    "open_breach",
    "orphan_node",
    "prohibition_in_prose",
    "settled_decision_named_open",
    "unallocated_component",
    "unlinked_intent",
    "unreviewed_ideas",
    "unsatisfied_requirement",
];

fn as_flo2_core_says(mut row: Value) -> Value {
    let name = row["gap_source"].as_str().unwrap().to_string();
    let marked = row
        .as_object_mut()
        .unwrap()
        .remove("parks")
        .is_some_and(|v| v == Value::Bool(true));
    assert_eq!(
        marked,
        PARKS_MARKED.contains(&name.as_str()),
        "{name}: parks"
    );
    for field in ["title", "description", "evidence"] {
        if let Some(text) = row[field].as_str() {
            let mut text = text.to_string();
            for (theirs, ours) in SAID_OTHERWISE {
                text = text.replace(theirs, ours);
            }
            row[field] = Value::from(text);
        }
    }
    row
}

fn imported(stamp: &Value, export: &Value) -> Assembled {
    let mut doc = export.clone();
    doc["stamp"] = stamp.clone();
    let doc: ExportDocument = serde_json::from_value(doc).unwrap();
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    let open = put_together(
        &store::Place::Memory,
        store,
        Some(("5555555555555555".into(), "findings".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        WriterFacts::nobody("findings"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

fn compare(captured: &str) -> usize {
    let captured: Value = serde_json::from_str(captured).unwrap();
    let raised: Vec<&str> = names_raised().iter().map(|n| n.as_str()).collect();
    let mut compared = 0;
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        let view = open.design().view();
        let found = findings(&view, open.views()).unwrap();
        assert!(found.not_computed.is_empty(), "{name}");
        let ours = checks::cut_to_size(found.open, 10_000_000, checks::size::NARROW_WITH_SCOPE);
        let ours: Vec<Value> = ours
            .items
            .iter()
            .map(|r| serde_json::to_value(r).unwrap())
            .collect();
        let theirs: Vec<Value> = d["detect_gaps"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| raised.contains(&i["gap_source"].as_str().unwrap()))
            .cloned()
            .map(as_flo2_core_says)
            .collect();
        for (i, (o, t)) in ours.iter().zip(&theirs).enumerate() {
            for field in [
                "gap_source",
                "id",
                "affected_ids",
                "title",
                "description",
                "evidence",
            ] {
                assert_eq!(o[field], t[field], "{name}, row {i}: {field}");
            }
        }
        assert_eq!(ours, theirs, "{name}");
        compared += theirs.len();
    }
    compared
}

#[test]
fn the_phase_coverage_check_finds_what_reflow2_finds() {
    // Ten designs: empty, structure only, concept only, built without conventions, every phase, a flow as the
    // structure, two lines of reasoning (by their steps, and by a project's domain), a reasoning domain beside a
    // capability, and a finding acknowledged in reflow2.
    // Every check brought over so far is compared on them: 37 of reflow2's rows carry a name raised here.
    assert_eq!(compare(PHASE_COVERAGE), 37);
}

#[test]
fn the_checks_from_unsatisfied_requirements_to_the_unit_sweep_find_what_reflow2_finds() {
    // Twenty-eight designs, a few for each of the thirteen checks, made to reach each of their branches: what is
    // left alone (met, dropped, parked, concluded, withdrawn, deferred, a statement of reasoning, a mirror), what
    // a check waits for before it asks, and each wording of each finding.
    assert_eq!(compare(UNSATISFIED_TO_UNIT_SWEEP), 177);
}

#[test]
fn the_checks_from_quantity_provenance_to_interface_pairing_find_what_reflow2_finds() {
    // Twenty-nine designs, a few for each of the fifteen checks, made to reach each of their branches: what is left
    // alone (sourced, governed, said, delivered, registered, resolved, shipped, pinned, concluded, withdrawn,
    // required from outside, a mirror, a line of reasoning), what a check waits for before it asks, each way a
    // test's criteria can move after its data, and each wording of each finding.
    assert_eq!(compare(QUANTITY_PROVENANCE_TO_INTERFACE_PAIRING), 216);
}

#[test]
fn the_checks_from_undeclared_seams_to_incomplete_published_contracts_find_what_reflow2_finds() {
    // Twenty-seven designs, a few for each of the nineteen checks, made to reach each of their branches: what is
    // left alone (declared, stable, sound, noted, parked, related, linked, validated, within, closed, judged,
    // resolved, waived, withdrawn, not yet taken up, lower-case, constrained, consumer-facing, verified, complete),
    // what a check waits for before it asks, each way a budget is judged, each way a change is offered as a defect's
    // fix or set aside, and each wording of each finding.
    assert_eq!(
        compare(UNDECLARED_SEAMS_TO_INCOMPLETE_PUBLISHED_CONTRACTS),
        266
    );
}
