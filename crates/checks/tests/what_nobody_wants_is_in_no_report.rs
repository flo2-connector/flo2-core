//! What an accepted decision has withdrawn counts in no report and no check, whatever its type, and neither does a
//! requirement marked `dropped` (the owner's word of 2026-12-23; interface 10, section 8; detailed design 7, "What a
//! link covers"). The two files beside this one hold how a requirement is delivered; this one holds the readings that
//! are about something else: what is listed and counted, what governs and answers, what a budget adds up, and what is
//! broken. Each is asked of a design on stand-ins three times: while the record stands, once it is withdrawn, and,
//! where it is a requirement, once it is dropped, which must read as withdrawn does.

#[path = "shared/one_thread.rs"]
mod one_thread;

use checks::defects::{self, Category, run_defects};
use checks::reports::closure::{ClosureLeg, closure_report};
use checks::reports::doubt::choices_in_doubt;
use checks::reports::functions::built_with_no_requirement;
use checks::reports::loop_status::loop_status_for;
use checks::reports::what_next::{DEFAULT_LIMIT, what_next};
use checks::{FindingName, Until};
use graph::stand_in::StandInReader;
use graph::{Change, Properties, props};
use one_thread::*;
use schema::names::{link, record};

fn new() -> StandInReader {
    StandInReader::new()
}

fn named(d: StandInReader, t: &str, id: &str, more: Properties) -> StandInReader {
    let mut properties = props! {"name" => id.to_string()};
    properties.extend(more);
    d.with_record(t, id, properties)
}

fn decision(d: StandInReader, id: &str, status: &str) -> StandInReader {
    named(
        d,
        record::DECISION,
        id,
        props! {"status" => status.to_string()},
    )
}

fn functions(mut d: StandInReader, ids: &[&str]) -> StandInReader {
    for id in ids {
        d = named(d, record::CAPABILITY, id, props! {});
    }
    d
}

fn parts(mut d: StandInReader, ids: &[&str]) -> StandInReader {
    for id in ids {
        d = named(d, record::COMPONENT, id, props! {});
    }
    d
}

/// `read` answers `stands` of the design as it is, and `gone` once `id` is withdrawn, or is dropped where it is a
/// requirement.
#[track_caller]
fn each<T: PartialEq + std::fmt::Debug>(
    build: impl Fn() -> StandInReader,
    id: &str,
    read: impl Fn(&StandInReader) -> T,
    stands: T,
    gone: T,
) {
    assert_eq!(read(&build()), stands, "{id} stands");
    assert_eq!(read(&without(build(), &[id])), gone, "{id} is withdrawn");
    if id.starts_with("req:") {
        let dropped = marked(build(), &[id], "dropped");
        assert_eq!(read(&dropped), gone, "{id} is dropped");
    }
}

/// How many findings of the name there are.
fn asked(name: FindingName) -> impl Fn(&StandInReader) -> usize {
    move |d| findings(d, name).len()
}

/// What the defects of the category are about.
fn broken(category: Category) -> impl Fn(&StandInReader) -> Vec<Vec<String>> {
    move |d| {
        let run = run_defects(d, &kept(d), defects::ALL, Until::none(), "loop_status").unwrap();
        let of = run.defects.into_iter().filter(|f| f.category == category);
        of.map(|f| f.affected_ids).collect()
    }
}

fn leg(d: &StandInReader, name: &str) -> ClosureLeg {
    let report = closure_report(d, &kept(d)).unwrap();
    report.legs.into_iter().find(|l| l.leg == name).unwrap()
}

/// The list of what is joined to nothing is as long as its total says, never longer: both are read from the records
/// that stand.
#[test]
fn a_list_and_its_total_are_of_the_same_records() {
    let intent = || {
        let mut d = new();
        for n in 0..5 {
            d = requirement(d, &format!("req:{n}"));
        }
        decision(decision(d, "dec:a", "accepted"), "dec:b", "accepted")
    };
    let said = |d: &StandInReader| {
        let one = findings(d, FindingName::UnlinkedIntent).remove(0);
        (one.affected_ids.len(), one.title)
    };
    let title = |n: usize, of: usize| {
        let of = format!("{n} of {of} requirement(s) and accepted decision(s)");
        (n, format!("{of} connect to no other intent"))
    };
    assert_eq!(said(&intent()), title(7, 7));
    // The decision that withdraws one is an accepted decision too, and joined to what it withdrew.
    assert_eq!(said(&without(intent(), &["req:1"])), title(6, 7));
    assert_eq!(said(&without(intent(), &["dec:a", "req:1"])), title(5, 7));
    assert_eq!(said(&marked(intent(), &["req:1"], "dropped")), title(6, 6));

    let ideas = || decision(decision(new(), "dec:a", "proposed"), "dec:b", "proposed");
    let said = |d: &StandInReader| {
        let one = findings(d, FindingName::UnreviewedIdeas).remove(0);
        (one.affected_ids, one.title)
    };
    let title = |ids: &[&str]| {
        let n = ids.len();
        let ids = ids.iter().map(ToString::to_string).collect();
        (ids, format!("{n} of {n} open idea(s) connect to nothing"))
    };
    each(
        ideas,
        "dec:a",
        said,
        title(&["dec:a", "dec:b"]),
        title(&["dec:b"]),
    );
}

/// `what_next`: what a decision governs is live while it is wanted, whatever its type; and an open decision is raised
/// by nothing that is not.
#[test]
fn a_decision_shapes_and_is_raised_by_what_is_wanted() {
    let types = [
        (record::REQUIREMENT, "req:x"),
        (record::CAPABILITY, "cap:x"),
        (record::ARTIFACT, "art:x"),
        (record::VERIFICATION, "ver:x"),
    ];
    let governed = |status: &str| {
        let mut d = decision(new(), "dec:choice", status);
        d = named(d, record::DESIGN_EPOCH, "epoch:one", props! {});
        for (t, id) in types {
            d = with(
                named(d, t, id, props! {}),
                link::GOVERNED_BY,
                id,
                "dec:choice",
            );
            d = with(d, link::SCHEDULED_FOR, id, "epoch:one");
        }
        d
    };
    let shaping = |d: &StandInReader| {
        let next = what_next(d, &kept(d), DEFAULT_LIMIT).unwrap();
        let one = next.shaping.into_iter().next().unwrap();
        assert_eq!(one.decision_id, "dec:choice");
        assert_eq!(one.shapes.len(), one.governs_live);
        (one.governs_live, one.governs_retired)
    };
    let score = |d: &StandInReader| {
        let next = what_next(d, &kept(d), DEFAULT_LIMIT).unwrap();
        next.ranked.first().map_or(0, |one| one.score)
    };
    for (_, id) in types {
        each(|| governed("accepted"), id, shaping, (4, 0), (3, 1));
        each(|| governed("proposed"), id, score, 12, 9);
    }

    let against = || {
        let d = marked(
            decision(new(), "dec:idea", "proposed"),
            &["req:a"],
            "accepted",
        );
        with(d, link::CONTRADICTS, "dec:idea", "req:a")
    };
    each(against, "req:a", score, 2, 0);
}

/// A ruling that parks, an encoding decision, a decision that shapes what a key parameter binds, one that settles a
/// contradiction and one still open over a scheduled item: each does so while it stands.
#[test]
fn a_decision_that_was_withdrawn_governs_nothing() {
    let parked = || {
        let d = decision(design(), "dec:parks", "accepted");
        functions(d, &["cap:other"]).with_link(
            link::GOVERNED_BY,
            REQ,
            "dec:parks",
            props! {"ruling" => "parks"},
        )
    };
    let unmet = asked(FindingName::UnsatisfiedRequirement);
    each(parked, "dec:parks", unmet, 0, 1);

    let encoded = || {
        let mut d = decision(new(), "dec:how", "accepted");
        for (id, kind) in [
            ("req:1", Some("functional")),
            ("req:2", Some("functional")),
            ("req:3", None),
        ] {
            let more = kind.map_or(props! {}, |kind| props! {"kind" => kind});
            d = named(d, record::REQUIREMENT, id, more);
        }
        with(d, link::GOVERNED_BY, "req:3", "dec:how")
    };
    each(
        encoded,
        "dec:how",
        asked(FindingName::EncodingUndecided),
        0,
        1,
    );

    let kpp = || {
        let d = functions(decision(new(), "dec:shapes", "accepted"), &["cap:a"]);
        let d = named(d, record::CONSTRAINT, "con:k", props! {"category" => "kpp"});
        let d = with(d, link::CONSTRAINS, "con:k", "cap:a");
        with(d, link::GOVERNED_BY, "cap:a", "dec:shapes")
    };
    each(kpp, "dec:shapes", asked(FindingName::KppContradicted), 1, 0);
    each(kpp, "cap:a", asked(FindingName::KppUnbound), 0, 1);
    let unbound = findings(&without(kpp(), &["cap:a"]), FindingName::KppUnbound);
    assert!(unbound[0].evidence.contains("that stands (1 that"));

    let settled = || {
        let d = functions(
            decision(new(), "dec:settles", "accepted"),
            &["cap:a", "cap:b"],
        );
        let d = with(d, link::GOVERNED_BY, "cap:a", "dec:settles");
        let d = with(d, link::GOVERNED_BY, "cap:b", "dec:settles");
        with(d, link::CONTRADICTS, "cap:a", "cap:b")
    };
    let count = |d: &StandInReader| broken(Category::Contradiction)(d).len();
    each(settled, "dec:settles", count, 0, 1);

    let open = || {
        with(
            decision(design(), "dec:open", "proposed"),
            link::GOVERNED_BY,
            REQ,
            "dec:open",
        )
    };
    let decided = |d: &StandInReader| leg(d, "decisions").closed;
    each(open, "dec:open", decided, 0, 1);
}

/// The alternatives of a decision are the files that stand.
#[test]
fn a_withdrawn_file_is_no_alternative() {
    let point = || {
        let mut d = decision(new(), "dec:which", "proposed");
        for id in ["art:a", "art:b"] {
            d = with(
                named(d, record::ARTIFACT, id, props! {}),
                link::GOVERNED_BY,
                id,
                "dec:which",
            );
        }
        d
    };
    each(
        point,
        "art:a",
        asked(FindingName::UndecidedDecisionPoint),
        1,
        0,
    );
}

/// A finding is answered by a decision that stands, or led to a decision or a requirement that is wanted; and what
/// anticipates, is anticipated, or was grown into is wanted too.
#[test]
fn what_nobody_wants_answers_no_finding_and_is_waited_for_by_nobody() {
    let finding = |d: StandInReader| {
        let d = named(
            d,
            record::TEMPORAL_FACT,
            "fact:f",
            props! {"fact_type" => "measurement"},
        );
        let d = decision(functions(d, &["cap:first"]), "dec:idea", "proposed");
        let d = with(d, link::EVOLVES_INTO, "dec:idea", "fact:f");
        with(d, link::ANTICIPATES, "cap:first", "fact:f")
    };
    let overtaken = |d: &StandInReader| {
        let waits = broken(Category::UnresolvedSetup)(d).len();
        (
            findings(d, FindingName::DecisionOvertakenByPromotion).len(),
            waits,
        )
    };
    let answered = || {
        let d = decision(finding(new()), "dec:answer", "accepted");
        with(d, link::MITIGATES, "dec:answer", "fact:f")
    };
    each(answered, "dec:answer", overtaken, (1, 0), (0, 1));
    let led = || {
        with(
            requirement(finding(new()), "req:led"),
            link::TRIGGERS,
            "fact:f",
            "req:led",
        )
    };
    each(led, "req:led", overtaken, (1, 0), (0, 1));

    let waits = || {
        with(
            functions(new(), &["cap:a", "cap:b"]),
            link::ANTICIPATES,
            "cap:a",
            "cap:b",
        )
    };
    let count = |d: &StandInReader| broken(Category::UnresolvedSetup)(d).len();
    each(waits, "cap:a", count, 1, 0);
    each(waits, "cap:b", count, 1, 0);
    let grew = || {
        with(
            functions(waits(), &["cap:c"]),
            link::EVOLVES_INTO,
            "cap:b",
            "cap:c",
        )
    };
    each(grew, "cap:c", count, 0, 1);
}

/// `loop_status` lists no withdrawn decision as one a person is to settle, as `what_next` does not.
#[test]
fn a_withdrawn_decision_is_nobodys_to_settle() {
    let assigned = || {
        let d = named(new(), record::CONTRIBUTOR, "who:ann", props! {});
        decision(d, "dec:hers", "proposed").with_link(
            link::AUTHORED_BY,
            "dec:hers",
            "who:ann",
            props! {"role" => "approver"},
        )
    };
    let hers = |d: &StandInReader| {
        let of = loop_status_for(d, &kept(d), None, Until::none()).unwrap();
        assert_eq!(of.assigned_decisions.len(), of.unsettled_assigned_decisions);
        of.unsettled_assigned_decisions
    };
    each(assigned, "dec:hers", hers, 1, 0);
}

/// What was withdrawn adds nothing to a budget, and its number is asked no source and no unit.
#[test]
fn a_budget_adds_up_what_is_wanted() {
    let budget = |category: &'static str| {
        let d = functions(requirement(new(), "req:a"), &["cap:b"]);
        let more =
            props! {"category" => category, "limit" => 5.0, "unit" => "kg", "limit_source" => "x"};
        let mut d = named(d, record::CONSTRAINT, "con:mass", more);
        for id in ["req:a", "cap:b"] {
            d = d.with_link(
                link::CONSTRAINS,
                "con:mass",
                id,
                props! {"contribution" => 4.0},
            );
        }
        d
    };
    let closes = |d: &StandInReader| {
        let why = leg(d, "budgets")
            .worst
            .map(|hole| hole.why)
            .unwrap_or_default();
        (why.contains("exceeded"), why.contains("1 of 1"))
    };
    let affected = |name: FindingName| {
        move |d: &StandInReader| {
            let found = findings(d, name);
            found
                .into_iter()
                .flat_map(|f| f.affected_ids)
                .collect::<Vec<_>>()
        }
    };
    let ids = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    for (gone, left) in [("req:a", "cap:b"), ("cap:b", "req:a")] {
        each(
            || budget("kpp"),
            gone,
            asked(FindingName::KppBreached),
            1,
            0,
        );
        each(
            || budget("design"),
            gone,
            asked(FindingName::OpenBreach),
            1,
            0,
        );
        each(
            || budget("design"),
            gone,
            closes,
            (true, false),
            (false, true),
        );
        for name in [
            FindingName::QuantityWithoutSource,
            FindingName::QuantityWithoutUnit,
        ] {
            each(
                || budget("design"),
                gone,
                affected(name),
                ids(&["cap:b", "req:a"]),
                ids(&[left]),
            );
        }
    }
}

/// A breach is of something wanted, and a rule is met or broken by something wanted.
#[test]
fn what_nobody_wants_breaks_nothing_and_meets_nothing() {
    let breach = asked(FindingName::OpenBreach);
    let defect = || {
        let more = props! {"fact_type" => "defect", "subject_id" => "cap:a"};
        named(
            functions(new(), &["cap:a"]),
            record::TEMPORAL_FACT,
            "fact:bad",
            more,
        )
    };
    each(defect, "cap:a", &breach, 1, 0);
    let violates = || {
        let d = named(
            functions(new(), &["cap:a"]),
            record::CONSTRAINT,
            "con:c",
            props! {},
        );
        with(d, link::VIOLATES, "cap:a", "con:c")
    };
    each(violates, "cap:a", &breach, 1, 0);

    let rule = |link_type: &'static str, status: &'static str| {
        let d = named(
            functions(new(), &["cap:a"]),
            record::ENVIRONMENT_RULE,
            "rule:code",
            props! {},
        );
        d.with_link(link_type, "cap:a", "rule:code", props! {"status" => status})
    };
    each(
        || rule(link::VIOLATES_RULE, "rejected"),
        "cap:a",
        &breach,
        1,
        0,
    );
    let read = |d: &StandInReader| {
        let unanswered = findings(d, FindingName::UncheckedCompliance);
        for one in &unanswered {
            assert!(
                one.evidence.contains("(1 from one withdrawn"),
                "{}",
                one.evidence
            );
        }
        (
            findings(d, FindingName::OpenViolation).len(),
            unanswered.len(),
        )
    };
    each(
        || rule(link::VIOLATES_RULE, "proposed"),
        "cap:a",
        read,
        (1, 0),
        (0, 1),
    );
    each(
        || rule(link::COMPLIES_WITH, "met"),
        "cap:a",
        read,
        (0, 0),
        (0, 1),
    );
}

/// The parts are compared, and grouped, by the functions that stand.
#[test]
fn a_withdrawn_function_is_in_no_part() {
    let shared = || {
        let mut d = functions(
            parts(new(), &["cmp:a", "cmp:b"]),
            &["cap:1", "cap:2", "cap:3"],
        );
        for function in ["cap:1", "cap:2"] {
            for part in ["cmp:a", "cmp:b"] {
                d = with(d, link::ALLOCATED_TO, function, part);
            }
        }
        d
    };
    each(shared, "cap:1", asked(FindingName::PossibleDuplicate), 1, 0);

    let held = || {
        with(
            functions(parts(new(), &["cmp:a", "cmp:b"]), &["cap:1", "cap:2"]),
            link::ALLOCATED_TO,
            "cap:1",
            "cmp:a",
        )
    };
    let empty = |d: &StandInReader| {
        let found = findings(d, FindingName::UnallocatedComponent);
        let said = found[0].evidence.contains("that stands (1 that");
        (found[0].title.contains("(2 parts)"), said)
    };
    each(held, "cap:1", empty, (false, false), (true, true));

    let coupled = || {
        let d = functions(parts(new(), &["cmp:a", "cmp:b"]), &["cap:1", "cap:2"]);
        let d = with(d, link::ALLOCATED_TO, "cap:1", "cmp:a");
        let d = with(d, link::ALLOCATED_TO, "cap:2", "cmp:b");
        with(d, link::DEPENDS_ON, "cap:1", "cap:2")
    };
    let grouping = |d: &StandInReader| {
        let of = report(d).allocation.unwrap();
        (
            of.component_count,
            of.components_with_coupling,
            of.misplaced_count,
        )
    };
    each(coupled, "cap:2", grouping, (2, 2, 2), (1, 0, 0));
}

/// A withdrawn file tells no agent anything.
#[test]
fn a_withdrawn_file_holds_nobodys_instructions() {
    let told = || {
        let mut d = named(new(), record::PROJECT, "proj:p", props! {});
        for n in 0..6 {
            d = named(d, record::ARTIFACT, &format!("art:{n}"), props! {});
        }
        d.with_link(
            link::DOCUMENTS,
            "art:0",
            "proj:p",
            props! {"doc_kind" => "agent_instructions"},
        )
    };
    each(
        told,
        "art:0",
        asked(FindingName::AgentInstructionsUnregistered),
        0,
        1,
    );
}

/// A function whose every requirement is withdrawn or dropped is one nothing asks for, in the gap check and in the
/// reply to the write that withdrew it; with one left it is asked for.
#[test]
fn a_requirement_nobody_wants_is_behind_no_function() {
    let behind = || {
        let d = named(
            requirement(requirement(new(), "req:a"), "req:b"),
            record::CAPABILITY,
            "cap:f",
            props! {"status" => "realized"},
        );
        with(d, link::SATISFIES, "cap:f", "req:a")
    };
    let unasked = asked(FindingName::UnmotivatedCapability);
    each(behind, "req:a", &unasked, 0, 1);
    each(
        || with(behind(), link::SATISFIES, "cap:f", "req:b"),
        "req:a",
        &unasked,
        0,
        0,
    );
    let evidence = |d: StandInReader| {
        findings(&d, FindingName::UnmotivatedCapability)
            .remove(0)
            .evidence
    };
    assert!(evidence(without(behind(), &["req:a"])).contains("SATISFIES that stands (1 that"));
    assert!(
        evidence(marked(behind(), &["req:a"], "dropped"))
            .contains("SATISFIES that stands (1 marked")
    );

    let left = |d: &StandInReader, change: Change| {
        let left = built_with_no_requirement(d, &[change]).unwrap();
        left.map_or(Vec::new(), |of| {
            of.functions.into_iter().map(|f| f.id).collect()
        })
    };
    let moved = |t: &str, id: &str| Change::RecordChanged {
        record_type: t.to_string(),
        id: id.to_string(),
        properties: vec!["status".to_string()],
    };
    let drawn = || Change::LinkCreated {
        link_type: link::OBSOLETES.to_string(),
        from: "dec:no-req:a".to_string(),
        to: "req:a".to_string(),
    };
    let none: Vec<String> = Vec::new();
    let withdrawn = without(behind(), &["req:a"]);
    assert_eq!(left(&withdrawn, drawn()), ["cap:f"]);
    assert_eq!(
        left(&withdrawn, moved(record::DECISION, "dec:no-req:a")),
        ["cap:f"]
    );
    let dropped = marked(behind(), &["req:a"], "dropped");
    assert_eq!(
        left(&dropped, moved(record::REQUIREMENT, "req:a")),
        ["cap:f"]
    );
    // A decision that is only proposed withdraws nothing, and a requirement that was accepted is still wanted.
    let proposed = decision(without(behind(), &["req:a"]), "dec:no-req:a", "proposed");
    assert_eq!(left(&proposed, drawn()), none);
    assert_eq!(
        left(&proposed, moved(record::DECISION, "dec:no-req:a")),
        none
    );
    let accepted = marked(behind(), &["req:a"], "accepted");
    assert_eq!(left(&accepted, moved(record::REQUIREMENT, "req:a")), none);
}

/// How many of a kind the checks compare against is how many are wanted: with its only requirement, file or check
/// gone a design has none, and one with its only function gone is again a line of reasoning.
#[test]
fn the_checks_compare_against_what_is_wanted() {
    let whole = || {
        with(
            parts(delivered(requirement(new(), REQ), "a", REQ), &["cmp:a"]),
            link::ALLOCATED_TO,
            "cap:a",
            "cmp:a",
        )
    };
    each(whole, REQ, asked(FindingName::DesignWithoutIntent), 0, 1);
    each(whole, "art:a", asked(FindingName::DesignWithoutBuild), 0, 1);
    each(
        whole,
        "ver:a",
        asked(FindingName::BuildWithoutVerification),
        0,
        1,
    );
    // One that is both is taken off once.
    let both = marked(
        without(requirement(whole(), "req:other"), &[REQ]),
        &[REQ],
        "dropped",
    );
    assert!(findings(&both, FindingName::DesignWithoutIntent).is_empty());

    let argued = || {
        let d = named(
            requirement(new(), "req:claim"),
            record::INFERENCE,
            "inf:step",
            props! {},
        );
        functions(
            with(d, link::CONCLUDES, "inf:step", "req:claim"),
            &["cap:a"],
        )
    };
    each(
        argued,
        "cap:a",
        asked(FindingName::ConceptWithoutDesign),
        1,
        0,
    );
}

/// The defects: no contradiction, duplicate, loop, report to triage or island is of something nobody wants.
#[test]
fn no_defect_is_of_what_nobody_wants() {
    let pair = |link_type: &'static str| {
        move || {
            let d = functions(requirement(new(), "req:a"), &["cap:b"]);
            d.with_link(link_type, "req:a", "cap:b", props! {"basis" => "asserted"})
        }
    };
    for (link_type, category) in [
        (link::CONTRADICTS, Category::Contradiction),
        (link::DUPLICATES, Category::Duplicate),
    ] {
        let count = |d: &StandInReader| broken(category)(d).len();
        each(pair(link_type), "req:a", count, 1, 0);
        each(pair(link_type), "cap:b", count, 1, 0);
    }
    let suspected = || {
        let d = functions(requirement(new(), "req:a"), &["cap:b"]);
        d.with_link(
            link::DUPLICATES,
            "req:a",
            "cap:b",
            props! {"basis" => "suspected"},
        )
    };
    each(
        suspected,
        "req:a",
        asked(FindingName::PossibleDuplicate),
        1,
        0,
    );
    each(
        suspected,
        "cap:b",
        asked(FindingName::PossibleDuplicate),
        1,
        0,
    );

    let round = || {
        let d = functions(new(), &["cap:a", "cap:b"]);
        with(
            with(d, link::DEPENDS_ON, "cap:a", "cap:b"),
            link::DEPENDS_ON,
            "cap:b",
            "cap:a",
        )
    };
    let by_contract = || {
        let mut d = parts(new(), &["cmp:a", "cmp:b"]);
        for (id, from, to) in [("if:1", "cmp:a", "cmp:b"), ("if:2", "cmp:b", "cmp:a")] {
            d = named(d, record::INTERFACE, id, props! {});
            d = with(with(d, link::PROVIDES, from, id), link::CONSUMES, to, id);
        }
        d
    };
    let loops = |d: &StandInReader| broken(Category::CircularDependency)(d).len();
    each(round, "cap:a", loops, 1, 0);
    each(round, "cap:b", loops, 1, 0);
    each(by_contract, "cmp:a", loops, 1, 0);
    each(by_contract, "if:1", loops, 1, 0);

    let told = || {
        let d = named(new(), record::ARTIFACT, "art:report", props! {});
        let d = named(
            d,
            record::DESIGN_RULE,
            "rule:triage",
            props! {"category" => "methodology"},
        );
        with(d, link::GOVERNED_BY, "art:report", "rule:triage")
    };
    each(
        told,
        "art:report",
        |d| broken(Category::UntriagedReport)(d).len(),
        1,
        0,
    );

    // A main body of three, and an island of two: it is left alone once both of them are gone.
    let island = || {
        let d = functions(
            parts(new(), &["cmp:a"]),
            &["cap:1", "cap:2", "cap:x", "cap:y"],
        );
        let d = with(
            with(d, link::ALLOCATED_TO, "cap:1", "cmp:a"),
            link::ALLOCATED_TO,
            "cap:2",
            "cmp:a",
        );
        with(d, link::DEPENDS_ON, "cap:x", "cap:y")
    };
    let apart = |d: &StandInReader| {
        let clusters = broken(Category::UnthreadedCluster)(d);
        clusters
            .iter()
            .any(|ids| ids.contains(&"cap:x".to_string()))
    };
    assert!(apart(&island()));
    assert!(apart(&without(island(), &["cap:x"])));
    assert!(!apart(&without(island(), &["cap:x", "cap:y"])));
}

/// The bad news behind the settled choices: a withdrawn check is none, nothing is walked from or through what nobody
/// wants, a withdrawn choice is in no doubt, and a check is counted under a choice by what the choice still governs.
#[test]
fn bad_news_is_of_what_is_wanted() {
    let news = || {
        let d = decision(requirement(new(), "req:need"), "dec:choice", "accepted");
        let d = functions(d, &["cap:f"]);
        let d = named(
            d,
            record::VERIFICATION,
            "ver:bad",
            props! {"status" => "failing"},
        );
        let d = named(
            d,
            record::VERIFICATION,
            "ver:good",
            props! {"last_reconciled_outcome" => "passed"},
        );
        let d = with(d, link::GOVERNED_BY, "req:need", "dec:choice");
        let d = with(d, link::SATISFIES, "cap:f", "req:need");
        let d = with(d, link::VERIFIES, "ver:good", "req:need");
        with(d, link::VERIFIES, "ver:bad", "cap:f")
    };
    let doubt = |d: &StandInReader| {
        let report = choices_in_doubt(d, &kept(d)).unwrap();
        let found: usize = report.evidence_found.values().sum();
        let nowhere = report.evidence_reaching_no_decision.len();
        (report.decisions.len(), found, nowhere)
    };
    each(news, "ver:bad", doubt, (1, 1, 0), (0, 0, 0));
    each(news, "cap:f", doubt, (1, 1, 0), (0, 1, 1));
    each(news, "req:need", doubt, (1, 1, 0), (0, 1, 1));
    each(news, "dec:choice", doubt, (1, 1, 0), (0, 1, 1));

    let about = || {
        let d = with(
            decision(functions(new(), &["cap:f"]), "dec:choice", "accepted"),
            link::GOVERNED_BY,
            "cap:f",
            "dec:choice",
        );
        let more = props! {"fact_type" => "defect", "subject_id" => "cap:f"};
        let d = named(d, record::TEMPORAL_FACT, "fact:bad", more);
        with(
            named(d, record::DRIFT_EVENT, "drift:d", props! {}),
            link::DEPENDS_ON,
            "drift:d",
            "cap:f",
        )
    };
    each(about, "cap:f", doubt, (1, 2, 0), (0, 0, 0));

    let held = |d: &StandInReader| choices_in_doubt(d, &kept(d)).unwrap().decisions[0].held_up;
    let two = || {
        let d = with(
            functions(news(), &["cap:g"]),
            link::GOVERNED_BY,
            "cap:g",
            "dec:choice",
        );
        let d = named(
            d,
            record::VERIFICATION,
            "ver:g",
            props! {"last_reconciled_outcome" => "passed"},
        );
        with(d, link::VERIFIES, "ver:g", "cap:g")
    };
    each(two, "cap:g", held, 2, 1);
}

/// The kept outputs: one that was withdrawn is owed no re-run, makes nothing else owed, and rests on nothing.
#[test]
fn a_withdrawn_output_is_owed_nothing() {
    let used = || props! {"used_basis" => "recorded", "checksum_used" => "old"};
    let outputs = || {
        let mut d = new();
        for id in ["art:in", "art:mid", "art:out"] {
            d = named(d, record::ARTIFACT, id, props! {"checksum" => "new"});
        }
        let d = d.with_link(link::DEPENDS_ON, "art:mid", "art:in", used());
        let same = props! {"used_basis" => "recorded", "checksum_used" => "new"};
        let d = d.with_link(link::DEPENDS_ON, "art:out", "art:mid", same);
        with(
            requirement(d, "req:told"),
            link::DOCUMENTS,
            "art:out",
            "req:told",
        )
    };
    let owed = |d: &StandInReader| {
        let of = loop_status_for(d, &kept(d), None, Until::none()).unwrap();
        (of.computations_owed, of.stale_number_dependents)
    };
    each(outputs, "art:out", owed, (2, 1), (1, 0));
    each(outputs, "art:mid", owed, (2, 1), (0, 0));
    each(outputs, "art:in", owed, (2, 1), (0, 0));
    each(outputs, "req:told", owed, (2, 1), (2, 0));
}

/// A withdrawn file is no check's kept record.
#[test]
fn a_withdrawn_file_is_no_kept_record() {
    let computed = || {
        let more = props! {"status" => "passing", "computed" => true};
        let d = named(new(), record::VERIFICATION, "ver:calc", more);
        let d = named(
            d,
            record::ARTIFACT,
            "art:record",
            props! {"checksum" => "abc"},
        );
        with(d, link::DOCUMENTS, "art:record", "ver:calc")
    };
    let read = |d: &StandInReader| {
        let of = loop_status_for(d, &kept(d), None, Until::none()).unwrap();
        let again = report(d).verifications[0].has_executable_form;
        (again, of.loop_closure.unwrap().compared_to_a_run)
    };
    each(computed, "art:record", read, (true, 1), (false, 0));
}

/// A coupling between two groups is surprising while both of its ends are wanted.
#[test]
fn a_coupling_of_what_nobody_wants_surprises_nobody() {
    let groups = || {
        let mut d = new();
        for group in ["a", "b"] {
            let ids: Vec<String> = (0..4).map(|n| format!("cap:{group}{n}")).collect();
            for id in &ids {
                d = functions(d, &[id]);
            }
            for (at, from) in ids.iter().enumerate() {
                for to in &ids[at + 1..] {
                    d = with(d, link::DEPENDS_ON, from, to);
                }
            }
        }
        with(d, link::DEPENDS_ON, "cap:a0", "cap:b0")
    };
    let count = |d: &StandInReader| report(d).surprising.len();
    each(groups, "cap:a0", count, 1, 0);
    each(groups, "cap:b0", count, 1, 0);
    let by_contract = || {
        let d = named(
            parts(groups(), &["cmp:a", "cmp:b"]),
            record::INTERFACE,
            "if:x",
            props! {},
        );
        let d = with(
            with(d, link::PROVIDES, "cmp:a", "if:x"),
            link::CONSUMES,
            "cmp:b",
            "if:x",
        );
        ["a", "b"].iter().fold(d, |d, group| {
            (0..4).fold(d, |d, n| {
                let (function, part) = (format!("cap:{group}{n}"), format!("cmp:{group}"));
                with(d, link::ALLOCATED_TO, &function, &part)
            })
        })
    };
    each(by_contract, "cap:a0", count, 2, 1);
    each(by_contract, "cmp:a", count, 2, 1);
    each(by_contract, "cmp:b", count, 2, 1);
}

/// Where the last requirement, file or check is withdrawn, the design reads as one that has none: the question about
/// the whole phase is asked, and its evidence says what was withdrawn. The questions asked only once there is one are
/// not.
#[test]
fn a_design_whose_last_one_is_withdrawn_has_none() {
    let whole = || {
        with(
            delivered(parts(design(), &["cmp:a"]), "a", REQ),
            link::ALLOCATED_TO,
            "cap:a",
            "cmp:a",
        )
    };
    let phase = |name: FindingName, words: &'static str| {
        move |d: &StandInReader| {
            let found = findings(d, name);
            (
                found.len(),
                found.iter().all(|f| f.evidence.contains(words)),
            )
        }
    };
    let withdrew = "that stand (1 that an accepted decision withdrew)";
    for (name, id, words) in [
        (FindingName::BuildWithoutVerification, "ver:a", withdrew),
        (FindingName::DesignWithoutBuild, "art:a", withdrew),
        (
            FindingName::DesignWithoutIntent,
            REQ,
            "that stand (1 withdrawn or marked dropped)",
        ),
    ] {
        each(whole, id, phase(name, words), (0, true), (1, true));
    }
    let bare = |d: StandInReader| without(d, &["ver:a"]);
    assert_eq!(
        findings(&bare(whole()), FindingName::UnverifiedCapability).len(),
        0
    );
}
