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

use checks::reports::said_of_delivery::in_the_design;
use exchange::{ExportDocument, ImportOptions};
use graph::{Reader, WriterFacts};
use serde_json::Value;
use tools::on_checks::{findings, names_raised};
use tools::{assemble::Assembled, key_spaces, put_together};

const PHASE_COVERAGE: &str = include_str!("captured/findings_phase_coverage.json");
const UNSATISFIED_TO_UNIT_SWEEP: &str =
    include_str!("captured/findings_unsatisfied_to_unit_sweep.json");
const QUANTITY_PROVENANCE_TO_INTERFACE_PAIRING: &str =
    include_str!("captured/findings_quantity_provenance_to_interface_pairing.json");
const UNDECLARED_SEAMS_TO_INCOMPLETE_PUBLISHED_CONTRACTS: &str =
    include_str!("captured/findings_undeclared_seams_to_incomplete_published_contracts.json");

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;

#[path = "shared/said_otherwise.rs"]
#[allow(dead_code)]
mod said_otherwise;
use said_otherwise::said_otherwise;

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
            let its_own_name = said_otherwise("the program calls itself flo2-core");
            let findings = said_otherwise("findings").iter().chain(its_own_name);
            for (theirs, ours) in findings.chain(checks::REASONING_SAID_OTHERWISE) {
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
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("findings"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

fn compare(capture: &str, captured: &str) -> usize {
    let captured: Value = serde_json::from_str(captured).unwrap();
    let raised: Vec<&str> = names_raised().iter().map(|n| n.as_str()).collect();
    let mut compared = 0;
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        let view = open.design().view();
        let found = findings::<tools::AsItRuns>(&view, open.views()).unwrap();
        assert!(found.not_computed.is_empty(), "{name}");
        let ours = checks::cut_to_size(found.open, 10_000_000, checks::NARROW_WITH_SCOPE);
        let ours: Vec<Value> = ours
            .items
            .iter()
            .map(|r| serde_json::to_value(r).unwrap())
            .collect();
        let mut reply = d["detect_gaps"].clone();
        replay::put_in_place(capture, name, "detect_gaps", &mut reply);
        let mut theirs: Vec<Value> = reply["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| raised.contains(&i["gap_source"].as_str().unwrap()))
            .cloned()
            .map(as_flo2_core_says)
            .collect();
        // A split that waits on an answer does not read delivered here (interface 10, section 8, since 2026-12-23).
        let said = in_the_design(&view, &open.views().of(&view), checks::Until::none()).unwrap();
        let mut waits = said.not_said_through_pieces.clone();
        waits.extend(said.not_said.iter().map(|asked| asked.requirement.clone()));
        // Nor does one that rests on a function marked `planned` whose part is built, nor what was split into such a one
        // (the same section, since 2026-12-28).
        let mut asked: Vec<String> = said
            .whether_built
            .iter()
            .flat_map(|of| of.requirements.clone())
            .collect();
        while let Some(id) = asked.pop() {
            let wholes = view.links_out(&id, Some("DECOMPOSES")).unwrap();
            asked.extend(wholes.map(|l| l.unwrap().to));
            waits.insert(id);
        }
        if replay::a_split_that_waits(&mut theirs, &waits)
            + replay::an_idea_whose_heir_waits(&ours, &mut theirs, &waits)
            > 0
        {
            theirs.sort_by_key(|row| ours.iter().position(|other| other["id"] == row["id"]));
        }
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
    // Every check brought over so far is compared on them: 40 of reflow2's rows carry a name raised here, three of
    // them of a line of reasoning.
    assert_eq!(compare("findings_phase_coverage", PHASE_COVERAGE), 40);
}

#[test]
fn the_checks_from_unsatisfied_requirements_to_the_unit_sweep_find_what_reflow2_finds() {
    // Twenty-eight designs, a few for each of the thirteen checks, made to reach each of their branches: what is
    // left alone (met, dropped, parked, concluded, withdrawn, deferred, a statement of reasoning, a mirror), what
    // a check waits for before it asks, and each wording of each finding. One finding of reflow2's fewer: a design
    // with fewer than five files of a program is not asked where its agents' instructions are
    // (`answered_otherwise.json`).
    assert_eq!(
        compare(
            "findings_unsatisfied_to_unit_sweep",
            UNSATISFIED_TO_UNIT_SWEEP
        ),
        179
    );
}

#[test]
fn the_checks_from_quantity_provenance_to_interface_pairing_find_what_reflow2_finds() {
    // Twenty-nine designs, a few for each of the fifteen checks, made to reach each of their branches: what is left
    // alone (sourced, governed, said, delivered, registered, resolved, shipped, pinned, concluded, withdrawn,
    // required from outside, a mirror, a line of reasoning), what a check waits for before it asks, each way a
    // test's criteria can move after its data, and each wording of each finding. Two findings of reflow2's fewer: of a
    // design whose one requirement is marked `dropped` nothing is asked as a whole (`answered_otherwise.json`).
    assert_eq!(
        compare(
            "findings_quantity_provenance_to_interface_pairing",
            QUANTITY_PROVENANCE_TO_INTERFACE_PAIRING
        ),
        218
    );
}

#[test]
fn the_checks_from_undeclared_seams_to_incomplete_published_contracts_find_what_reflow2_finds() {
    // Twenty-seven designs, a few for each of the nineteen checks, made to reach each of their branches: what is
    // left alone (declared, stable, sound, noted, parked, related, linked, validated, within, closed, judged,
    // resolved, waived, withdrawn, not yet taken up, lower-case, constrained, consumer-facing, verified, complete),
    // what a check waits for before it asks, each way a budget is judged, each way a change is offered as a
    // defect's fix or set aside, and each wording of each finding. One finding of reflow2's fewer: with the
    // requirement marked `dropped` left out it is about too few (`answered_otherwise.json`).
    assert_eq!(
        compare(
            "findings_undeclared_seams_to_incomplete_published_contracts",
            UNDECLARED_SEAMS_TO_INCOMPLETE_PUBLISHED_CONTRACTS
        ),
        266
    );
}
