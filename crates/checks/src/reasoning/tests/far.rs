//! A premise that stands for a record of another design: what it reads by the reading a call was handed, what a design
//! answers for a reference to one of its own, and that nothing read of another design is kept with a view.
//!
//! Two made-up designs held in memory: a dam, whose engineers show that its wall is sound, and a village below it that
//! rests its own claim on that.

use std::time::Duration;

use graph::stand_in::StandInDesign;
use graph::{Beside, GraphError, Properties, Reader, WriterFacts, props};
use schema::names::record;
use views::stand_in::StandInKept;

use super::super::rules::Truth::{self, Fails, Holds, Unknown};
use super::Design;
use crate::far::{
    FarReading, FarReadings, FarState, Reference, beside_another_design, read_for_another,
    references,
};
use crate::reasoning::Reasoning;

const WALL: &str = "xref:dam:req:wall-is-sound";

fn step(confirmed: bool) -> Properties {
    let mut says = props! { "rule" => "all" };
    if confirmed {
        says.extend(props! { "confirmed_how" => "person", "confirmed_by" => "who:a" });
    }
    says
}

/// The dam: one step from a stated foundation to the claim that the wall is sound.
fn dam(confirmed: bool) -> Design {
    Design::new()
        .given("req:rock-holds", "axiom")
        .with(record::REQUIREMENT, "req:wall-is-sound", Properties::new())
        .step_saying(
            "inf:wall",
            step(confirmed),
            &["req:rock-holds"],
            "req:wall-is-sound",
        )
}

/// The village: a claim that one confirmed step concludes from a reference to the dam's record.
fn village(record_there: &str) -> Design {
    let xref = format!("xref:dam:{record_there}");
    Design::new()
        .reference(&xref, "dam", record_there)
        .with(
            record::REQUIREMENT,
            "req:village-is-safe",
            Properties::new(),
        )
        .step_saying("inf:safe", step(true), &[&xref], "req:village-is-safe")
}

impl Design {
    fn reference(self, id: &str, design: &str, there: &str) -> Self {
        self.with(
            record::RESOURCE,
            id,
            props! {
                "resource_type" => "design-node-reference",
                "design_graph_id" => design,
                "design_node_id" => there
            },
        )
    }

    /// What the record reads for a reference to it in another design.
    fn for_another(&self, id: &str) -> FarReading {
        self.ask(|r| r.read_for_another("dam", id).unwrap())
    }

    /// This design as a call reads it that was handed these readings.
    fn handed(&self, readings: impl IntoIterator<Item = (String, FarReading)>) -> Self {
        Design(self.0.with_beside(FarReadings::of(readings).beside()))
    }

    fn status(&self, id: &str) -> &'static str {
        let read = |r: &Reasoning<'_>| r.proof(id, &r.truth(id).unwrap()).unwrap().unwrap().status;
        self.ask(read).as_str()
    }
}

fn read(truth: Truth, proof_status: &'static str, holds_only_if: &[&str]) -> FarReading {
    FarReading {
        design: "dam".into(),
        record: "req:wall-is-sound".into(),
        state: FarState::Read,
        truth,
        why: "as the dam has it".into(),
        proof_status: Some(proof_status),
        holds_only_if: holds_only_if.iter().map(|id| id.to_string()).collect(),
    }
}

/// reflow2: `with_nothing_handed_in_a_reference_reads_unreachable_never_holding`.
#[test]
fn with_nothing_handed_in_it_is_unknown_and_says_so() {
    let village = village("req:wall-is-sound");
    assert_eq!(village.truth(WALL), Unknown);
    let why = village.why(WALL);
    assert!(
        why.starts_with("flo2-core reads another design's truth only")
            && why.contains("(unreachable)")
    );
    assert_eq!(village.status("req:village-is-safe"), "unproven");
    // Handed readings of others, it says which was not read.
    let handed = village.handed([]);
    assert_eq!(handed.truth(WALL), Unknown);
    assert_eq!(
        handed.why(WALL),
        "unreachable: design dam was not read on this call, so req:wall-is-sound there is unknown here, never read as \
         holding"
    );
}

/// A write is handed readings of what it names too. Until something rests on the reference it reads as the next call would
/// read it, which is handed nothing for it; from then on it reads what was handed.
#[test]
fn what_a_write_names_counts_once_the_reasoning_rests_on_it() {
    let reading = |record: &str| {
        let reading = dam(true).for_another("req:wall-is-sound");
        (format!("xref:dam:{record}"), reading)
    };
    let named = |readings: Vec<(String, FarReading)>| {
        let of = FarReadings::of(readings);
        of.naming([WALL.to_string()].into()).beside()
    };
    let without_a_step = || {
        Design::new()
            .reference(WALL, "dam", "req:wall-is-sound")
            .with(
                record::REQUIREMENT,
                "req:village-is-safe",
                Properties::new(),
            )
    };
    // Nothing else is read: the next call would reach no other design at all.
    let alone = || {
        Design(
            without_a_step()
                .0
                .with_beside(named(vec![reading("req:wall-is-sound")])),
        )
    };
    assert_eq!(alone().truth(WALL), Unknown);
    assert!(
        alone()
            .why(WALL)
            .starts_with("flo2-core reads another design's truth only")
    );
    // Another reference is read: the next call would say which was not.
    let height = "xref:dam:req:height";
    let beside = named(vec![reading("req:wall-is-sound"), reading("req:height")]);
    let with_another = without_a_step().reference(height, "dam", "req:height");
    let with_another = Design(with_another.0.with_beside(beside));
    assert_eq!(with_another.truth(height), Holds);
    assert!(
        with_another
            .why(WALL)
            .starts_with("unreachable: design dam was not read on this call")
    );
    // The step is written: it holds, as it does there.
    let written = alone().step_saying("inf:safe", step(true), &[WALL], "req:village-is-safe");
    assert_eq!(written.truth(WALL), Holds);
    assert_eq!(written.status("req:village-is-safe"), "proven");
    // So does an objection drawn from it.
    let objected = alone().objects(WALL, "req:village-is-safe");
    assert_eq!(objected.truth("req:village-is-safe"), Fails);
}

/// reflow2: `a_far_theorem_shown_there_holds_here_and_the_claim_is_shown` and
/// `a_far_theorem_proven_there_lets_a_confirmed_line_here_be_proven`.
#[test]
fn it_holds_as_it_holds_there_and_is_no_more_proven_than_it_is_there() {
    for (confirmed, status) in [(false, "shown"), (true, "proven")] {
        let reading = dam(confirmed).for_another("req:wall-is-sound");
        assert_eq!(reading.state, FarState::Read);
        assert_eq!(reading.proof_status, Some(status));
        let village = village("req:wall-is-sound").handed([(WALL.to_string(), reading)]);
        assert_eq!(village.truth(WALL), Holds);
        let why = village.why(WALL);
        assert!(why.starts_with("in design dam, where req:wall-is-sound lives, it holds: "));
        assert!(
            why.ends_with(&format!("(its proof there: {status})")),
            "{why}"
        );
        assert_eq!(village.status("req:village-is-safe"), status);
        // The debt of the whole design counts the claim by the same rule.
        let shown = village.ask(|r| r.debt().unwrap().unwrap().shown_not_proven);
        assert_eq!(shown, usize::from(!confirmed));
    }
}

/// reflow2: `what_the_far_result_holds_only_under_makes_the_claim_conditional_here`.
#[test]
fn what_it_holds_only_under_there_makes_the_claim_conditional_here() {
    let reading = read(Holds, "conditional", &["dam:req:survey"]);
    let village = village("req:wall-is-sound").handed([(WALL.to_string(), reading)]);
    assert_eq!(village.status("req:village-is-safe"), "conditional");
    assert!(
        village
            .why("req:village-is-safe")
            .contains("dam:req:survey")
    );
    // Read off the dam itself: an assumption no step discharges.
    let supposed = dam(true)
        .statement("req:no-quake", "hypothesis")
        .assumes("inf:wall", "req:no-quake");
    let reading = supposed.for_another("req:wall-is-sound");
    assert_eq!(reading.holds_only_if, ["dam:req:no-quake"]);
    assert_eq!(reading.proof_status, Some("conditional"));
}

#[test]
fn what_is_only_supported_there_is_evidence_here() {
    let reading = read(Holds, "supported", &[]);
    let village = village("req:wall-is-sound").handed([(WALL.to_string(), reading)]);
    assert_eq!(village.status("req:village-is-safe"), "supported");
}

/// reflow2: `a_far_node_the_far_design_no_longer_holds_reads_stale` and `a_far_node_that_fails_there_fails_here`.
#[test]
fn one_that_is_gone_is_unknown_and_one_that_fails_there_fails_here() {
    let reading = dam(true).for_another("req:gone");
    assert_eq!(reading.state, FarState::Stale);
    let near = village("req:gone").handed([("xref:dam:req:gone".to_string(), reading)]);
    assert_eq!(near.truth("xref:dam:req:gone"), Unknown);
    assert!(
        near.why("xref:dam:req:gone")
            .starts_with("stale: design dam no longer holds req:gone")
    );
    assert_eq!(near.status("req:village-is-safe"), "unproven");

    let refuted = dam(true)
        .given("req:crack", "finding")
        .objects("req:crack", "req:wall-is-sound");
    let reading = refuted.for_another("req:wall-is-sound");
    let near = village("req:wall-is-sound").handed([(WALL.to_string(), reading)]);
    assert_eq!(near.truth(WALL), Fails);
    assert_eq!(near.truth("req:village-is-safe"), Unknown);
}

fn every_reference(view: &dyn Reader) -> Result<Vec<Reference>, GraphError> {
    let mut found = Vec::new();
    for held in view.records_of_type(record::RESOURCE)? {
        let held = held?;
        if let Some((design, record)) = kinds::typed_links::stands_for(&held) {
            let id = held.id;
            found.push(Reference { id, design, record });
        }
    }
    Ok(found)
}

/// A record whose design could not be read is unknown here and says why, and the readings a call was handed say the
/// same put beside a view of another design.
#[test]
fn one_that_could_not_be_read_says_why_beside_any_design() {
    let why = "the dam is closed for the night";
    let not_read = FarReading::unreachable("dam", "req:wall-is-sound", why.to_string());
    let first = village("req:wall-is-sound").handed([(WALL.to_string(), not_read)]);
    assert_eq!(first.truth(WALL), Unknown);
    assert!(first.why(WALL).contains(why), "{}", first.why(WALL));

    let beside = beside_another_design(first.0.beside().unwrap()).unwrap();
    let other = Design(village("req:wall-is-sound").0.with_beside(beside));
    assert_eq!(other.why(WALL), first.why(WALL));
    // What a caller put there for another module is not a reading.
    assert!(beside_another_design(&Beside::of(7_u8)).is_none());
}

/// reflow2: `the_references_a_design_reasons_from_are_listed_for_the_server_to_read`.
#[test]
fn only_the_references_its_reasoning_rests_on_are_listed() {
    let design = village("req:wall-is-sound")
        .reference("xref:dam:req:height", "dam", "req:height")
        .reference("xref:dam:req:crack", "dam", "req:crack")
        .objects("xref:dam:req:crack", "req:village-is-safe");
    let of = |id: &str| Reference {
        id: format!("xref:dam:{id}"),
        design: "dam".into(),
        record: id.into(),
    };
    let kept = StandInKept::over(&design.0);
    let found = references(&design.0, &kept, every_reference).unwrap();
    assert_eq!(*found, [of("req:crack"), of("req:wall-is-sound")]);
}

/// A result kept with the view is met by every later call of the same commit, and none of them may meet what another call
/// read of the dam.
#[test]
fn what_rests_on_a_far_reading_is_kept_with_the_call_and_never_with_the_view() {
    let near = village("req:wall-is-sound");
    let kept = StandInKept::over(&near.0);
    let reads = |design: &Design| {
        let reasoning = Reasoning::of_the_design(&design.0, Some(&kept)).unwrap();
        reasoning.truth("req:village-is-safe").unwrap().truth
    };
    let holds = near.handed([(WALL.to_string(), read(Holds, "proven", &[]))]);
    assert_eq!(reads(&holds), Holds);
    assert_eq!(reads(&near), Unknown, "a call that reached no other design");
    let fails = near.handed([(WALL.to_string(), read(Fails, "unproven", &[]))]);
    assert_eq!(reads(&fails), Unknown);
    assert_eq!(
        reads(&holds),
        Holds,
        "and the first call still reads its own"
    );
    // Within one call, what was worked out is worked out once.
    let asked = || holds.0.counter().total();
    let before = asked();
    reads(&holds);
    let again = asked() - before;
    assert!(again < before, "{again} asks, {before} the times before");
}

/// Two designs that rest on each other: each is read by itself, with no readings of the other, so both end.
#[test]
fn a_circle_between_two_designs_ends_after_one_reading_of_each() {
    let dam = Design::new()
        .reference(
            "xref:village:req:village-is-safe",
            "village",
            "req:village-is-safe",
        )
        .with(record::REQUIREMENT, "req:wall-is-sound", Properties::new())
        .step(
            "inf:wall",
            "all",
            &["xref:village:req:village-is-safe"],
            "req:wall-is-sound",
        );
    let reading = dam.for_another("req:wall-is-sound");
    assert_eq!((reading.state, reading.truth), (FarState::Read, Unknown));
    let near = village("req:wall-is-sound").handed([(WALL.to_string(), reading)]);
    assert_eq!(near.truth("req:village-is-safe"), Unknown);
    assert!(
        near.why(WALL)
            .starts_with("in design dam, where req:wall-is-sound lives, it is unknown: ")
    );
}

/// A design's own open batch reads by the readings the call was handed, as the view it writes over does.
#[test]
fn a_batch_reads_by_the_readings_beside_it() {
    let village = village("req:wall-is-sound")
        .0
        .with_settings(graph::settings(schema::the_schema()));
    let design = StandInDesign::new("village", village);
    let facts = WriterFacts::nobody("a test");
    let mut batch = design.batch(Duration::from_secs(1), facts).unwrap();
    let reading = read(Holds, "proven", &[]);
    batch.set_beside(FarReadings::of([(WALL.to_string(), reading)]).beside());
    let reasoning = Reasoning::of_the_design(&batch, None).unwrap();
    assert_eq!(reasoning.truth("req:village-is-safe").unwrap().truth, Holds);
}

#[test]
fn what_a_design_answers_for_another_is_asked_in_one_go() {
    let dam = dam(true);
    let kept = StandInKept::over(&dam.0);
    let ids = ["req:wall-is-sound".to_string(), "req:gone".to_string()];
    let read = read_for_another(&dam.0, &kept, "dam", &ids).unwrap();
    let states: Vec<FarState> = read.iter().map(|r| r.state).collect();
    assert_eq!(states, [FarState::Read, FarState::Stale]);
}
