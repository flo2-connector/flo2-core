//! What an accepted decision has withdrawn counts in no report and no check, whatever its type (the owner's word of
//! 2026-12-23; interface 10, section 8; detailed design 7, "What a link covers"). The file beside this one,
//! `what_nobody_wants_is_in_no_report.rs`, holds requirements, functions, files, checks and decisions; this one holds
//! the rest: parts and contracts, releases and environments, increments, facts and divergences, readings, steps of
//! reasoning, contributors, and the acknowledgement of a finding.

#[path = "shared/one_thread.rs"]
mod one_thread;

use checks::defects::Category;
use checks::reports::arrival::ScheduleOutcome;
use checks::reports::closure::closure_report;
use checks::reports::doubt::choices_in_doubt;
use checks::reports::functions::{built_with_no_requirement, with_no_module};
use checks::reports::gaps::region;
use checks::reports::increment::{NotOpen, current};
use checks::reports::loop_status::{
    invalidated_verifications, loop_status_for, open_increments, reader_lens,
};
use checks::reports::propagate::propagate_from;
use checks::reports::unclaimed::unclaimed_findings_near;
use checks::reports::unscheduled::accepted_unscheduled;
use checks::reports::what_next::{DEFAULT_LIMIT, what_next};
use checks::{FindingName, Until, set_acknowledged_apart};
use graph::stand_in::StandInReader;
use graph::{Change, Reader, Value, props};
use one_thread::*;
use schema::names::{link, record};

/// How the band of the maturity reading stands: how many of how many.
fn band(name: &'static str) -> impl Fn(&StandInReader) -> (usize, usize) {
    move |d| {
        let bands = report(d).maturity.bands;
        let band = bands.iter().find(|b| b.name == name).unwrap();
        (band.present, band.population)
    }
}

/// The findings of the name, and whether each says what no longer stands.
fn asked_saying_so(name: FindingName) -> impl Fn(&StandInReader) -> (usize, bool) {
    move |d| {
        let found = findings(d, name);
        let said = found
            .iter()
            .all(|f| f.evidence.contains("that stands (1 that"));
        (found.len(), said)
    }
}

/// One function in one part.
fn placed(d: StandInReader) -> StandInReader {
    let d = functions(parts(d, &["cmp:a"]), &["cap:f"]);
    with(d, link::ALLOCATED_TO, "cap:f", "cmp:a")
}

/// A function whose only part was withdrawn is one no part provides, in the gap check, in the reading of the design's
/// maturity and in the reading of its parts; one with another part left is provided.
#[test]
fn a_withdrawn_part_provides_nothing() {
    let one = || parts(placed(new()), &["cmp:other"]);
    let two = || with(one(), link::ALLOCATED_TO, "cap:f", "cmp:other");
    let unallocated = || asked_saying_so(FindingName::UnallocatedCapability);
    each(one, "cmp:a", unallocated(), (0, true), (1, true));
    each(two, "cmp:a", unallocated(), (0, true), (0, true));
    each(one, "cmp:a", band("allocation"), (1, 1), (0, 1));
    each(two, "cmp:a", band("allocation"), (1, 1), (1, 1));

    // By a flow, as by a component.
    let flowing = || {
        let d = named(
            functions(parts(new(), &["cmp:a"]), &["cap:f"]),
            record::FLOW,
            "flow:a",
            props! {},
        );
        with(d, link::PART_OF_FLOW, "cap:f", "flow:a")
    };
    each(flowing, "flow:a", unallocated(), (0, true), (1, true));

    // With its last part withdrawn a design has none: the whole phase is asked about, and no function by name.
    let last = |d: &StandInReader| {
        (
            findings(d, FindingName::UnallocatedCapability).len(),
            report(d).allocation.is_some(),
        )
    };
    each(|| placed(new()), "cmp:a", last, (0, true), (0, false));
    each(
        || placed(design()),
        "cmp:a",
        asked(FindingName::ConceptWithoutDesign),
        0,
        1,
    );

    // The part a function is counted in is one that stands.
    let grouped = |d: &StandInReader| report(d).allocation.unwrap().component_count;
    each(two, "cmp:a", grouped, 1, 1);
    let both = || {
        let d = functions(two(), &["cap:g"]);
        with(d, link::ALLOCATED_TO, "cap:g", "cmp:other")
    };
    each(both, "cmp:a", grouped, 2, 1);
    // A function whose only part was withdrawn is in no group.
    let apart = || {
        let d = functions(one(), &["cap:g"]);
        with(d, link::ALLOCATED_TO, "cap:g", "cmp:other")
    };
    each(apart, "cmp:a", grouped, 2, 1);

    // A requirement whose function has a check planned is traced through a part that stands.
    let traced = || {
        let d = with(
            requirement(placed(new()), REQ),
            link::SATISFIES,
            "cap:f",
            REQ,
        );
        let d = named(d, record::VERIFICATION, "ver:f", props! {});
        with(d, link::VERIFIES, "ver:f", "cap:f")
    };
    let trace = |d: &StandInReader| {
        let design = closure_report(d, &kept(d)).unwrap().design;
        (design.legs[0].closed, design.legs[0].swept)
    };
    each(traced, "cmp:a", trace, (1, 1), (0, 1));
}

/// The reply to the write that withdraws a part names the functions it leaves with none, and a function made and drawn
/// to a part that was withdrawn is one no part provides.
#[test]
fn a_write_that_withdraws_a_part_names_the_functions_it_leaves() {
    let design = || parts(placed(new()), &["cmp:other"]);
    let gone = || without(design(), &["cmp:a"]);
    let none: Vec<String> = Vec::new();
    // The functions named, beside the withdrawn parts that delivered them where there are any.
    let left = |d: &StandInReader, changes: &[Change]| {
        let found = with_no_module(d, changes).unwrap();
        let modules = found.withdrawn_modules.into_iter();
        let gone: Vec<String> = found.functions;
        gone.into_iter().chain(modules).collect::<Vec<_>>()
    };
    let drawn = |link_type: &str, from: &str, to: &str| Change::LinkCreated {
        link_type: link_type.into(),
        from: from.into(),
        to: to.into(),
    };
    let made = |record_type: &str, id: &str| Change::RecordCreated {
        record_type: record_type.into(),
        id: id.into(),
    };
    let withdraws = || drawn(link::OBSOLETES, "dec:no-cmp:a", "cmp:a");
    let moved = || status_moved(record::DECISION, "dec:no-cmp:a");
    assert_eq!(left(&gone(), &[withdraws()]), ["cap:f", "cmp:a"]);
    assert_eq!(left(&gone(), &[moved()]), ["cap:f", "cmp:a"]);
    // A decision only proposed withdraws nothing, and one that says nothing of its status took nothing away.
    let proposed = decision(gone(), "dec:no-cmp:a", "proposed");
    assert_eq!(left(&proposed, &[withdraws()]), none);
    assert_eq!(left(&proposed, &[moved()]), none);
    let renamed = Change::RecordChanged {
        record_type: record::DECISION.into(),
        id: "dec:no-cmp:a".into(),
        properties: vec!["name".into()],
    };
    assert_eq!(left(&gone(), &[renamed]), none);
    // With another part left it is provided, and with no part left at all the design asks nothing of the kind.
    let two = with(gone(), link::ALLOCATED_TO, "cap:f", "cmp:other");
    assert_eq!(left(&two, &[withdraws()]), none);
    assert_eq!(
        left(&without(placed(new()), &["cmp:a"]), &[withdraws()]),
        none
    );

    let entries = [
        made(record::CAPABILITY, "cap:f"),
        drawn(link::ALLOCATED_TO, "cap:f", "cmp:a"),
    ];
    assert_eq!(left(&design(), &entries), none);
    assert_eq!(left(&gone(), &entries), ["cap:f", "cmp:a"]);
    // A part made and withdrawn by the one write is no part the design holds.
    let whole = [
        made(record::COMPONENT, "cmp:a"),
        made(record::CAPABILITY, "cap:f"),
        withdraws(),
    ];
    assert_eq!(left(&without(placed(new()), &["cmp:a"]), &whole), none);
    assert_eq!(left(&placed(new()), &whole[..2]), ["cap:f"]);
}

fn status_moved(record_type: &str, id: &str) -> Change {
    Change::RecordChanged {
        record_type: record_type.into(),
        id: id.into(),
        properties: vec!["status".into()],
    }
}

/// A part that was withdrawn makes no function built or checked: the delivery, its reports, and the field that says
/// what was withdrawn, which names the part.
#[test]
fn a_withdrawn_part_makes_no_function_built_or_checked() {
    let through = || {
        let d = with(
            parts(
                functions(scheduled(requirement(design(), REQ), REQ), &[]),
                &["cmp:a", "cmp:b"],
            ),
            link::DEPENDS_ON,
            "cmp:b",
            "cmp:a",
        );
        let d = named(
            d,
            record::CAPABILITY,
            "cap:f",
            props! {"status" => "realized"},
        );
        let d = d.with_link(link::SATISFIES, "cap:f", REQ, props! {"coverage" => "full"});
        let d = with(d, link::ALLOCATED_TO, "cap:f", "cmp:a");
        let d = named(d, record::ARTIFACT, "art:a", props! {});
        let d = named(
            d,
            record::VERIFICATION,
            "ver:a",
            props! {"status" => "passing"},
        );
        let d = with(d, link::REALIZES, "art:a", "cmp:a");
        with(d, link::VERIFIES, "ver:a", "cmp:a")
    };
    each(
        through,
        "cmp:a",
        |d| counted(d, "through a part"),
        (1, 1),
        (0, 1),
    );
    each(
        through,
        "cmp:a",
        |d| said(d).0,
        vec![],
        row(REQ, &["cmp:a"]),
    );
    each(
        through,
        "cmp:a",
        asked(FindingName::UnverifiedCapability),
        0,
        1,
    );
    each(
        through,
        "cmp:a",
        asked(FindingName::UnrealizedCapability),
        0,
        1,
    );
    let confirmed = |d: &StandInReader| {
        let of = report(d).confirmation;
        of.map_or(0, |c| c.drifting + c.confirmed + c.unexamined)
    };
    each(through, "cmp:a", confirmed, 1, 0);
    // The file of a part, withdrawn while the part stands, is no built thing to examine either.
    each(through, "art:a", confirmed, 1, 0);

    // Built by a file of its own, and checked only through the part.
    let by_the_part = || {
        let d = named(through(), record::ARTIFACT, "art:own", props! {});
        with(d, link::REALIZES, "art:own", "cap:f")
    };
    each(
        by_the_part,
        "cmp:a",
        |d| counted(d, "checked through a part"),
        (1, 1),
        (0, 1),
    );
    each(
        by_the_part,
        "cmp:a",
        |d| said(d).0,
        vec![],
        row(REQ, &["cmp:a"]),
    );
    let checked_by_a_part = |d: &StandInReader| {
        let of = report(d).verification;
        of.capabilities_component_verified
    };
    each(by_the_part, "cmp:a", checked_by_a_part, 1, 0);

    // What a check of the withdrawn part did not show is held against no function that another part delivers.
    let two = || {
        let d = with(by_the_part(), link::ALLOCATED_TO, "cap:f", "cmp:b");
        let d = named(
            d,
            record::VERIFICATION,
            "ver:a",
            props! {"status" => "passing", "does_not_show" => "The cold start."},
        );
        let d = named(
            d,
            record::VERIFICATION,
            "ver:b",
            props! {"status" => "passing"},
        );
        with(d, link::VERIFIES, "ver:b", "cmp:b")
    };
    let less = |d: &StandInReader| {
        let line = report(d).delivery.unwrap();
        (line.delivered, line.on_a_check_that_shows_less)
    };
    each(two, "cmp:a", less, (1, 1), (1, 0));
}

/// A part that says it is built speaks for a function while it stands.
#[test]
fn a_withdrawn_part_says_nothing_of_its_functions() {
    let says = || {
        let d = named(
            placed(design()),
            record::COMPONENT,
            "cmp:a",
            props! {"status" => "realized"},
        );
        let d = parts(d, &["cmp:b"]);
        with(
            named(
                named(d, record::ARTIFACT, "art:x", props! {}),
                record::CAPABILITY,
                "cap:f",
                props! {"status" => "realized"},
            ),
            link::REALIZES,
            "art:x",
            "cmp:b",
        )
    };
    let read = |d: &StandInReader| {
        let asked = findings(d, FindingName::UnrealizedCapability);
        (asked.len(), report(d).realization.built_but_unmodelled)
    };
    each(says, "cmp:a", read, (0, 1), (1, 0));
}

/// The seams: a withdrawn part couples nothing, and a withdrawn contract declares nothing.
#[test]
fn a_withdrawn_part_or_contract_is_no_seam() {
    let coupled = || {
        let d = with(
            parts(new(), &["cmp:a", "cmp:b"]),
            link::DEPENDS_ON,
            "cmp:a",
            "cmp:b",
        );
        let d = named(d, record::INTERFACE, "if:x", props! {});
        with(
            with(d, link::PROVIDES, "cmp:b", "if:x"),
            link::CONSUMES,
            "cmp:a",
            "if:x",
        )
    };
    let undeclared = || asked(FindingName::UndeclaredSeam);
    let seams = |d: &StandInReader| {
        let leg = leg(d, "seams");
        (leg.closed, leg.swept)
    };
    each(coupled, "if:x", undeclared(), 0, 1);
    each(coupled, "if:x", seams, (1, 1), (0, 1));
    each(coupled, "if:x", band("seams"), (1, 1), (0, 1));
    for part in ["cmp:a", "cmp:b"] {
        each(coupled, part, undeclared(), 0, 0);
        each(coupled, part, seams, (1, 1), (0, 0));
        each(coupled, part, band("seams"), (1, 1), (0, 0));
        let bare = || {
            with(
                parts(new(), &["cmp:a", "cmp:b"]),
                link::DEPENDS_ON,
                "cmp:a",
                "cmp:b",
            )
        };
        each(bare, part, undeclared(), 1, 0);
    }

    // Who supplies a contract and who relies on it.
    let supplied = || asked_saying_so(FindingName::UnprovidedInterface);
    let used = || asked_saying_so(FindingName::UnconsumedInterface);
    each(coupled, "cmp:b", supplied(), (0, true), (1, true));
    each(coupled, "cmp:a", used(), (0, true), (1, true));
}

/// The levels: a part or a Project that was withdrawn is at none, and declares none.
#[test]
fn a_withdrawn_part_is_at_no_level() {
    let two = || {
        let mut d = parts(new(), &["cmp:child"]);
        for id in ["cmp:p", "cmp:q"] {
            d = named(d, record::COMPONENT, id, props! {"level" => "module"});
            d = with(d, link::CONTAINS, id, "cmp:child");
        }
        d
    };
    each(two, "cmp:p", asked(FindingName::MultipleParents), 1, 0);
    each(two, "cmp:child", asked(FindingName::MultipleParents), 1, 0);

    let odd = || {
        named(
            new(),
            record::COMPONENT,
            "cmp:x",
            props! {"level" => "deck"},
        )
    };
    each(odd, "cmp:x", asked(FindingName::UnknownLevel), 1, 0);
    let laddered = || {
        let rungs = Value::List(vec!["deck".into(), "ship".into()]);
        named(
            odd(),
            record::PROJECT,
            "proj:p",
            props! {"decomposition_levels" => rungs},
        )
    };
    each(laddered, "proj:p", asked(FindingName::UnknownLevel), 0, 1);

    // A part contained by a Project that stands is under something.
    let under = || {
        let d = named(
            new(),
            record::COMPONENT,
            "cmp:m",
            props! {"level" => "subsystem"},
        );
        let d = named(d, record::PROJECT, "proj:p", props! {});
        with(d, link::CONTAINS, "proj:p", "cmp:m")
    };
    each(under, "proj:p", asked(FindingName::OrphanLevel), 0, 1);
}

/// A contract published across designs is a boundary the walk of a change says it crosses, while it stands. The walk
/// reaches the withdrawn one all the same.
#[test]
fn a_withdrawn_contract_is_no_boundary() {
    let across = || {
        let d = parts(new(), &["cmp:a", "cmp:b"]);
        let d = named(
            d,
            record::INTERFACE,
            "if:x",
            props! {"designation" => "published"},
        );
        with(
            with(d, link::PROVIDES, "cmp:a", "if:x"),
            link::CONSUMES,
            "cmp:b",
            "if:x",
        )
    };
    let crossed = |d: &StandInReader| {
        let seeds = ["cmp:a".to_string()];
        let radius = propagate_from(d, &kept(d), "here", &seeds, 3).unwrap();
        let reached = radius.impacted.iter().any(|n| n.node_id == "if:x");
        assert!(reached, "{radius:?}");
        radius.boundary_crossings.len()
    };
    each(across, "if:x", crossed, 1, 0);
}

/// What a line of reasoning holds is held elsewhere only by a Project that stands.
#[test]
fn a_withdrawn_project_holds_no_reasoning() {
    let two = || {
        let mut d = requirement(new(), "req:claim");
        for id in ["proj:one", "proj:two"] {
            d = named(d, record::PROJECT, id, props! {});
        }
        let d = named(d, record::INFERENCE, "inf:step", props! {});
        let d = with(d, link::CONCLUDES, "inf:step", "req:claim");
        with(d, link::CONTAINS, "proj:two", "inf:step")
    };
    let held = |d: &StandInReader| region(d, "proj:one", 0).unwrap().contains("inf:step");
    each(two, "proj:two", held, false, true);
}

/// A change that was withdrawn fixed nothing and answered nothing, and a defect of what nobody wants asks for no fix.
#[test]
fn a_withdrawn_change_fixes_nothing() {
    let changed = |changes: &[(&str, &str)]| {
        let more =
            props! {"fact_type" => "defect", "subject_id" => "cap:f", "valid_from" => "2026-12-01"};
        let d = functions(new(), &["cap:f", "cap:g"]);
        let mut d = named(d, record::TEMPORAL_FACT, "fact:bad", more);
        d = named(d, record::ARTIFACT, "art:shared", props! {});
        for of in ["cap:f", "cap:g"] {
            d = with(d, link::REALIZES, "art:shared", of);
        }
        for (id, what) in changes {
            let more = props! {"change_type" => "defect_fix", "detected_at" => "2026-12-05"};
            d = named(d, record::CHANGE_EVENT, id, more);
            d = with(d, link::CHANGED, id, what);
        }
        d
    };
    let overtaken = asked(FindingName::DefectOvertakenByChange);
    each(
        || changed(&[("chg:fix", "cap:f")]),
        "cap:f",
        &overtaken,
        1,
        0,
    );
    each(
        || changed(&[("chg:fix", "cap:f")]),
        "chg:fix",
        &overtaken,
        1,
        0,
    );
    // One that touched only a file shared with another function is named as not offered, while it stands.
    let shared = || changed(&[("chg:fix", "cap:f"), ("chg:shared", "art:shared")]);
    let names_it = |d: &StandInReader| {
        let found = findings(d, FindingName::DefectOvertakenByChange);
        assert_eq!(found.len(), 1);
        format!("{:?}", found[0]).contains("chg:shared")
    };
    each(shared, "chg:shared", names_it, true, false);

    let arrived = || {
        let more = props! {"fact_type" => "measurement"};
        let d = named(new(), record::TEMPORAL_FACT, "fact:f", more);
        let d = named(
            decision(d, "dec:idea", "proposed"),
            record::CHANGE_EVENT,
            "chg:answer",
            props! {},
        );
        let d = with(d, link::EVOLVES_INTO, "dec:idea", "fact:f");
        with(d, link::MITIGATES, "chg:answer", "fact:f")
    };
    each(
        arrived,
        "chg:answer",
        asked(FindingName::DecisionOvertakenByPromotion),
        1,
        0,
    );
}

/// What a withdrawn record INVALIDATES stands: a check's standing, and the age of a claim.
#[test]
fn a_withdrawn_claim_overturns_nothing() {
    let claimed = || {
        let d = named(
            new(),
            record::VERIFICATION,
            "ver:v",
            props! {"status" => "passing"},
        );
        let d = named(d, record::CHANGE_EVENT, "chg:says", props! {});
        with(d, link::INVALIDATES, "chg:says", "ver:v")
    };
    let checks = |d: &StandInReader| invalidated_verifications(d, &["ver:v"]).unwrap().len();
    each(claimed, "chg:says", checks, 1, 0);
    let by = |d: &StandInReader| {
        let check = d.record(record::VERIFICATION, "ver:v").unwrap().unwrap();
        let age = kinds::common::claim_age::claim_age(d, &check, "2026-12-24");
        age.unwrap().superseded_by
    };
    each(claimed, "chg:says", by, Some("chg:says".into()), None);
}

/// An assembly is one by a part that stands inside it.
#[test]
fn a_withdrawn_part_makes_no_assembly() {
    let inside = || {
        let d = functions(parts(new(), &["cmp:whole", "cmp:in"]), &["cap:f"]);
        let d = with(d, link::CONTAINS, "cmp:whole", "cmp:in");
        with(d, link::ALLOCATED_TO, "cap:f", "cmp:in")
    };
    let empty = |d: &StandInReader| {
        let found = findings(d, FindingName::UnallocatedComponent);
        found.into_iter().flat_map(|f| f.affected_ids).collect()
    };
    each(
        inside,
        "cmp:in",
        empty,
        Vec::<String>::new(),
        vec!["cmp:whole".to_string()],
    );
}

/// The defects of structure: a withdrawn part ends nowhere, joins nothing and is the one way through nothing, and what
/// is joined only to what was withdrawn is joined to nothing.
#[test]
fn a_withdrawn_part_is_in_no_defect_of_structure() {
    let ends = || broken(Category::DeadEnd);
    let ids =
        |of: &[&str]| -> Vec<Vec<String>> { of.iter().map(|id| vec![id.to_string()]).collect() };
    each(
        || parts(new(), &["cmp:a", "cmp:b"]),
        "cmp:a",
        ends(),
        ids(&["cmp:a", "cmp:b"]),
        ids(&["cmp:b"]),
    );
    each(|| placed(new()), "cap:f", ends(), vec![], ids(&["cmp:a"]));
    each(
        || {
            with(
                parts(new(), &["cmp:a", "cmp:b"]),
                link::CONTAINS,
                "cmp:a",
                "cmp:b",
            )
        },
        "cmp:b",
        ends(),
        ids(&["cmp:b"]),
        ids(&["cmp:a"]),
    );

    // Two groups of two, joined through one part.
    let joined = || {
        let mut d = parts(new(), &["cmp:a", "cmp:b", "cmp:mid", "cmp:x", "cmp:y"]);
        for (from, to) in [
            ("cmp:a", "cmp:b"),
            ("cmp:b", "cmp:mid"),
            ("cmp:mid", "cmp:x"),
            ("cmp:x", "cmp:y"),
        ] {
            d = with(d, link::DEPENDS_ON, from, to);
        }
        d
    };
    let single = || broken(Category::SinglePointOfFailure);
    each(joined, "cmp:mid", single(), ids(&["cmp:mid"]), vec![]);
    each(joined, "cmp:a", single(), ids(&["cmp:mid"]), vec![]);
    // A second way round is one while the part it goes by stands.
    let round = || {
        let d = parts(joined(), &["cmp:round"]);
        let d = with(d, link::DEPENDS_ON, "cmp:b", "cmp:round");
        with(d, link::DEPENDS_ON, "cmp:round", "cmp:x")
    };
    each(round, "cmp:round", single(), vec![], ids(&["cmp:mid"]));
    // A part that offers only a library is one while no contract that stands says otherwise.
    let library = || {
        let d = named(
            joined(),
            record::INTERFACE,
            "if:lib",
            props! {"medium" => "library"},
        );
        with(d, link::PROVIDES, "cmp:mid", "if:lib")
    };
    each(library, "if:lib", single(), vec![], ids(&["cmp:mid"]));

    let island = || {
        let d = functions(
            parts(new(), &["cmp:a"]),
            &["cap:1", "cap:x", "cap:y", "cap:z"],
        );
        let d = with(d, link::DEPENDS_ON, "cap:x", "cap:y");
        let d = with(d, link::DEPENDS_ON, "cap:y", "cap:z");
        with(d, link::ALLOCATED_TO, "cap:1", "cmp:a")
    };
    let apart = |d: &StandInReader| broken(Category::UnthreadedCluster)(d).len();
    each(island, "cmp:a", apart, 1, 0);

    let told = || {
        let d = named(new(), record::ARTIFACT, "art:report", props! {});
        let more = props! {"category" => "methodology"};
        let d = named(d, record::DESIGN_RULE, "rule:triage", more);
        with(d, link::GOVERNED_BY, "art:report", "rule:triage")
    };
    let waits = |d: &StandInReader| broken(Category::UntriagedReport)(d).len();
    each(told, "rule:triage", waits, 1, 0);
}

/// The releases: one that was withdrawn is in no count, one is pinned by an increment that stands, and has reached an
/// environment that stands.
#[test]
fn a_withdrawn_release_increment_or_environment_ships_nothing() {
    let shipped = |status: &'static str| {
        move || {
            let d = named(new(), record::DESIGN_EPOCH, "epoch:one", props! {});
            let d = named(d, record::DESIGN_EPOCH, "epoch:two", props! {});
            let d = named(d, record::RELEASE, "rel:a", props! {"status" => status});
            let d = named(d, record::ENVIRONMENT, "env:live", props! {});
            let d = with(d, link::AT_EPOCH, "rel:a", "epoch:one");
            let d = with(d, link::DEPLOYED_TO, "rel:a", "env:live");
            let d = named(d, record::RELEASE, "rel:b", props! {"status" => "deployed"});
            let d = with(d, link::AT_EPOCH, "rel:b", "epoch:two");
            with(functions(d, &["cap:f"]), link::INCLUDES, "rel:b", "cap:f")
        }
    };
    each(
        shipped("deployed"),
        "rel:a",
        band("operation"),
        (1, 2),
        (0, 1),
    );
    each(
        shipped("deployed"),
        "env:live",
        band("operation"),
        (1, 2),
        (0, 2),
    );
    let unpinned = || asked_saying_so(FindingName::ReleaseWithoutEpoch);
    each(
        shipped("deployed"),
        "epoch:one",
        unpinned(),
        (0, true),
        (1, true),
    );
    // One only planned is asked about once it is deployed somewhere.
    let nowhere = || without(shipped("planned")(), &["epoch:one"]);
    each(
        nowhere,
        "env:live",
        asked(FindingName::ReleaseWithoutEpoch),
        1,
        0,
    );
    let without_manifest = || asked(FindingName::ReleaseWithoutManifest);
    each(shipped("deployed"), "env:live", without_manifest(), 1, 0);
    each(shipped("deployed"), "epoch:one", without_manifest(), 1, 0);
    each(
        shipped("planned"),
        "env:live",
        asked(FindingName::UnderstatedStatus),
        1,
        0,
    );
}

/// The increments: one that was withdrawn is not open, in every report that lists the open ones, and what was to
/// happen in it is scheduled for nothing.
#[test]
fn a_withdrawn_increment_is_not_open() {
    let planned = |mut d: StandInReader, ids: &[&str]| {
        for id in ids {
            d = named(d, record::DESIGN_EPOCH, id, props! {"status" => "planned"});
        }
        d
    };
    let two = || {
        let d = marked(
            planned(new(), &["epoch:one", "epoch:two"]),
            &[REQ],
            "accepted",
        );
        let d = with(d, link::PRECEDES, "epoch:one", "epoch:two");
        scheduled(d, REQ)
    };
    let listed = |d: &StandInReader| {
        let of = open_increments(d, &kept(d)).unwrap();
        let rows = of.increments.iter();
        rows.map(|i| (i.epoch_id.clone(), i.precedes, i.preceded_by))
            .collect::<Vec<_>>()
    };
    let row = |id: &str, precedes, preceded_by| (id.to_string(), precedes, preceded_by);
    each(
        two,
        "epoch:one",
        listed,
        vec![row("epoch:one", 1, 0), row("epoch:two", 0, 1)],
        vec![row("epoch:two", 0, 0)],
    );
    each(
        two,
        "epoch:two",
        listed,
        vec![row("epoch:one", 1, 0), row("epoch:two", 0, 1)],
        vec![row("epoch:one", 0, 0)],
    );
    let working = |d: &StandInReader| current(d, None, None).unwrap().current;
    each(two, "epoch:one", working, Some("epoch:one".into()), None);
    let sent = |d: &StandInReader| {
        let now = current(d, Some("epoch:one"), Some("epoch:one")).unwrap();
        (now.sent_not_open, now.held_not_open)
    };
    each(
        two,
        "epoch:one",
        sent,
        (None, None),
        (Some(NotOpen::Withdrawn), Some(NotOpen::Withdrawn)),
    );
    // One that is closed as well says how it closed, as it did.
    let closed = without(
        named(
            two(),
            record::DESIGN_EPOCH,
            "epoch:one",
            props! {"status" => "done"},
        ),
        &["epoch:one"],
    );
    assert_eq!(sent(&closed).0, Some(NotOpen::Reads("done".into())));

    let owing = |d: &StandInReader| {
        let of = accepted_unscheduled(d, &kept(d), 5, Until::none()).unwrap();
        of.map_or(0, |of| of.count)
    };
    each(two, "epoch:one", owing, 0, 1);

    let raised = || {
        let d = with(
            decision(two(), "dec:open", "proposed"),
            link::GOVERNED_BY,
            REQ,
            "dec:open",
        );
        planned(d, &["epoch:three"])
    };
    let holds_up = |d: &StandInReader| {
        let next = what_next(d, &kept(d), DEFAULT_LIMIT).unwrap();
        let one = next.ranked.into_iter().next().unwrap();
        one.because.iter().any(|w| w.contains("scheduled"))
    };
    each(raised, "epoch:one", holds_up, true, false);
}

/// An item moved to an increment that was withdrawn is due nowhere, and one moved to an increment that stands is due
/// there.
#[test]
fn an_item_is_not_due_in_a_withdrawn_increment() {
    let moved = || {
        let held = concat!(
            r#"[{"direction":"in","edge_type":"SCHEDULED_FOR","other_type":"Requirement","#,
            r#""other_id":"req:whole","properties":{"modality":"required"}}]"#
        );
        let more = props! {"status" => "planned"};
        let mut d = requirement(new(), REQ);
        for id in ["epoch:one", "epoch:two"] {
            d = named(d, record::DESIGN_EPOCH, id, more.clone());
        }
        let d = named(d, record::SNAPSHOT, "snap:one", props! {"edges" => held});
        let d = with(d, link::HAS_SNAPSHOT, "epoch:one", "snap:one");
        with(d, link::SCHEDULED_FOR, REQ, "epoch:two")
    };
    let due = |d: &StandInReader| {
        let item = arrival(d).items.remove(0);
        item.outcome
    };
    let there = ScheduleOutcome::Deferred {
        now_due_at: vec!["epoch:two".into()],
    };
    each(
        moved,
        "epoch:two",
        due,
        there,
        ScheduleOutcome::Discontinued,
    );
}

/// The facts: a deferral, a follow-up, a finding, or what closed one, says so while it stands.
#[test]
fn a_withdrawn_fact_is_none_and_a_withdrawn_claim_closes_none() {
    let fact = |d: StandInReader, kind: &'static str| {
        let more = props! {"fact_type" => kind, "subject_id" => "cap:f"};
        named(d, record::TEMPORAL_FACT, "fact:f", more)
    };
    let status = |d: &StandInReader| loop_status_for(d, &kept(d), None, Until::none()).unwrap();
    let ended = |build: &dyn Fn() -> StandInReader| {
        let d = named(build(), record::CHANGE_EVENT, "chg:c", props! {});
        with(d, link::INVALIDATES, "chg:c", "fact:f")
    };

    let later = || {
        fact(
            functions(requirement(new(), REQ), &["cap:f"]),
            "deferred_derivation",
        )
    };
    let deferred = |d: &StandInReader| {
        (
            status(d).deferrals_open,
            findings(d, FindingName::UnmotivatedCapability).len(),
        )
    };
    each(later, "fact:f", deferred, (1, 0), (0, 1));
    each(later, "cap:f", deferred, (1, 0), (0, 0));
    each(|| ended(&later), "chg:c", deferred, (0, 1), (1, 0));

    let follow = || fact(functions(new(), &["cap:f"]), "follow_up");
    let open = |d: &StandInReader| status(d).follow_ups_open;
    each(follow, "fact:f", open, 1, 0);
    // A person's own sentence: what becomes of it is theirs to say.
    each(follow, "cap:f", open, 1, 1);
    each(|| ended(&follow), "chg:c", open, 0, 1);

    let defect = || fact(functions(new(), &["cap:f"]), "defect");
    let breaches = |d: &StandInReader| status(d).breaches_open;
    each(defect, "fact:f", breaches, 1, 0);
    each(|| ended(&defect), "chg:c", breaches, 0, 1);

    let changed = |build: &dyn Fn() -> StandInReader| {
        let d = named(build(), record::CHANGE_EVENT, "chg:near", props! {});
        with(d, link::CHANGED, "chg:near", "cap:f")
    };
    let near = |d: &StandInReader| {
        let of = unclaimed_findings_near(d, &["chg:near"]).unwrap();
        of.candidates.len()
    };
    each(|| changed(&defect), "fact:f", near, 1, 0);
    each(|| changed(&|| ended(&defect)), "chg:c", near, 0, 1);
}

/// The bad news behind a settled choice is news while its own record stands.
#[test]
fn withdrawn_news_is_none() {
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
    let news = |d: &StandInReader| {
        let found = choices_in_doubt(d, &kept(d)).unwrap().evidence_found;
        found.values().sum::<usize>()
    };
    each(about, "fact:bad", news, 2, 1);
    each(about, "drift:d", news, 2, 1);
}

/// The divergences: one that was withdrawn, or is of nothing that stands, asks nobody anything.
#[test]
fn a_withdrawn_divergence_asks_nothing() {
    let drifted = || {
        let d = delivered(design(), "a", REQ);
        let d = named(d, record::ARTIFACT, "art:b", props! {});
        let d = named(d, record::DRIFT_EVENT, "drift:d", props! {});
        with(d, link::DEPENDS_ON, "drift:d", "art:a")
    };
    let read = |d: &StandInReader| {
        let of = loop_status_for(d, &kept(d), None, Until::none()).unwrap();
        (
            findings(d, FindingName::UnresolvedDrift).len(),
            of.undispositioned_drift,
            report(d).confirmation.map_or(0, |c| c.drifting),
        )
    };
    each(drifted, "drift:d", read, (1, 1, 1), (0, 0, 0));
    each(drifted, "art:a", read, (1, 1, 1), (0, 0, 0));
    let of_two = || with(drifted(), link::DEPENDS_ON, "drift:d", "art:b");
    each(of_two, "art:b", read, (1, 1, 1), (1, 1, 1));

    // A kept record that drifted is none to compare a run against, while the divergence stands.
    let computed = || {
        let more = props! {"status" => "passing", "computed" => true};
        let d = named(new(), record::VERIFICATION, "ver:calc", more);
        let more = props! {"checksum" => "abc"};
        let d = named(d, record::ARTIFACT, "art:record", more);
        let d = with(d, link::DOCUMENTS, "art:record", "ver:calc");
        let d = named(
            d,
            record::DRIFT_EVENT,
            "drift:r",
            props! {"drift_type" => "checksum_change"},
        );
        with(d, link::DEPENDS_ON, "drift:r", "art:record")
    };
    let again = |d: &StandInReader| report(d).verifications[0].has_executable_form;
    each(computed, "drift:r", again, false, true);
}

/// The readings on a quality: one that was withdrawn is in no trend, and what nobody wants has none.
#[test]
fn a_withdrawn_reading_is_in_no_trend() {
    let falling = || {
        let mut d = functions(new(), &["cap:f"]);
        for (id, at, score) in [("obs:1", "2026-01-01", 0.9), ("obs:2", "2026-02-01", 0.2)] {
            let more = props! {"target_id" => "cap:f", "dimension" => "reliability", "observed_at" => at, "score" => score};
            d = named(d, record::DIMENSION_OBSERVATION, id, more);
            d = with(d, link::HAS_OBSERVATION, "cap:f", id);
        }
        d
    };
    let trends = |d: &StandInReader| {
        (
            findings(d, FindingName::DecliningDimension).len(),
            report(d).declining.len(),
        )
    };
    each(falling, "obs:2", trends, (1, 1), (0, 0));
    each(falling, "cap:f", trends, (1, 1), (0, 0));
}

/// The numbers: a source that was withdrawn is none, a withdrawn contract joins no two parts of a budget, and a
/// constraint that was withdrawn binds no sentence.
#[test]
fn a_withdrawn_source_or_contract_is_behind_no_number() {
    let limited = |key: &'static str| {
        move || {
            let mut limit = props! {"limit" => 5.0};
            let mut part = props! {"contribution" => 3.0};
            let (named_by, other) = match key {
                "limit" => (&mut limit, &mut part),
                _ => (&mut part, &mut limit),
            };
            let (name, others) = match key {
                "limit" => ("limit_source", "source"),
                _ => ("source", "limit_source"),
            };
            named_by.extend(props! {name => "ver:measured"});
            other.extend(props! {others => "the datasheet"});
            let d = named(new(), record::VERIFICATION, "ver:measured", props! {});
            let d = parts(named(d, record::CONSTRAINT, "con:c", limit), &["cmp:a"]);
            d.with_link(link::CONSTRAINS, "con:c", "cmp:a", part)
        }
    };
    let unsourced = |d: &StandInReader| {
        let found = findings(d, FindingName::QuantityWithoutSource);
        let said = found
            .iter()
            .all(|f| f.description.contains("withdrew its source 'ver:measured'"));
        (found.len(), said)
    };
    each(
        limited("limit"),
        "ver:measured",
        unsourced,
        (0, true),
        (1, true),
    );
    each(
        limited("part"),
        "ver:measured",
        unsourced,
        (0, true),
        (1, true),
    );

    let forbidden = || {
        let more = props! {"statement" => "It must never open by itself"};
        let d = named(new(), record::REQUIREMENT, "req:door", more);
        let d = named(d, record::CONSTRAINT, "con:shut", props! {});
        with(d, link::CONSTRAINS, "con:shut", "req:door")
    };
    each(
        forbidden,
        "con:shut",
        asked(FindingName::ProhibitionInProse),
        0,
        1,
    );

    // Judged along the longest way, two parts joined by a contract add up while the contract stands.
    let budget = || {
        let more = props! {"limit" => 5.0, "composition" => "path"};
        let d = named(new(), record::CONSTRAINT, "con:way", more);
        let mut d = named(
            parts(d, &["cmp:a", "cmp:b"]),
            record::INTERFACE,
            "if:x",
            props! {},
        );
        for part in ["cmp:a", "cmp:b"] {
            let adds = props! {"contribution" => 3.0};
            d = d.with_link(link::CONSTRAINS, "con:way", part, adds);
        }
        with(
            with(d, link::PROVIDES, "cmp:b", "if:x"),
            link::CONSUMES,
            "cmp:a",
            "if:x",
        )
    };
    let breaches = |d: &StandInReader| {
        let of = loop_status_for(d, &kept(d), None, Until::none()).unwrap();
        of.breaches_open
    };
    each(budget, "if:x", breaches, 1, 0);
}

/// The steps of reasoning: a record is in a line of reasoning by a step that stands.
#[test]
fn a_withdrawn_step_concludes_nothing() {
    let argued = || {
        let d = named(
            requirement(new(), "req:claim"),
            record::INFERENCE,
            "inf:step",
            props! {},
        );
        with(d, link::CONCLUDES, "inf:step", "req:claim")
    };
    let read = |d: &StandInReader| {
        (
            findings(d, FindingName::ConceptWithoutDesign).len(),
            loop_status_for(d, &kept(d), None, Until::none())
                .unwrap()
                .reasoning
                .is_some(),
        )
    };
    each(argued, "inf:step", read, (0, true), (1, false));
    // Beside a function the conclusion is a requirement like another, and nothing satisfies it once the step is gone.
    let beside = || functions(argued(), &["cap:f"]);
    each(
        beside,
        "inf:step",
        asked(FindingName::UnsatisfiedRequirement),
        0,
        1,
    );

    let against = || {
        let d = named(
            functions(new(), &["cap:a", "cap:b"]),
            record::INFERENCE,
            "inf:step",
            props! {},
        );
        let d = with(d, link::PREMISE_OF, "cap:a", "inf:step");
        d.with_link(
            link::CONTRADICTS,
            "cap:a",
            "cap:b",
            props! {"evidence" => "it says so"},
        )
    };
    let count = |d: &StandInReader| broken(Category::Contradiction)(d).len();
    each(against, "inf:step", count, 0, 1);
    // The same where the step concludes one of the two.
    let concluded = || {
        let d = named(
            functions(new(), &["cap:a", "cap:b"]),
            record::INFERENCE,
            "inf:step",
            props! {},
        );
        let d = with(d, link::CONCLUDES, "inf:step", "cap:a");
        d.with_link(
            link::CONTRADICTS,
            "cap:a",
            "cap:b",
            props! {"evidence" => "it says so"},
        )
    };
    each(concluded, "inf:step", count, 0, 1);
}

/// The people a report is written for are the contributors that stand.
#[test]
fn a_withdrawn_contributor_is_no_reader() {
    let two = || {
        let d = named(new(), record::CONTRIBUTOR, "who:ann", props! {});
        named(d, record::CONTRIBUTOR, "who:ben", props! {})
    };
    let readers = |d: &StandInReader| {
        let lens = reader_lens(d).unwrap();
        lens.with_background.len() + lens.without_background.len() + lens.names.len()
    };
    let one = readers(&named(new(), record::CONTRIBUTOR, "who:ann", props! {}));
    each(two, "who:ben", readers, 2 * one, one);
}

/// An acknowledgement that was withdrawn silences nothing, for a gap, a defect and the reading of a write; and the
/// write that withdraws it, or a deferral, names the function it had set aside.
#[test]
fn a_withdrawn_acknowledgement_silences_nothing() {
    let gap = FindingName::UnmotivatedCapability;
    let built = || {
        named(
            requirement(new(), REQ),
            record::CAPABILITY,
            "cap:f",
            props! {"status" => "realized"},
        )
    };
    let id = findings(&built(), gap).remove(0).id;
    let ack = id.replacen("gap:", "decision:ack:", 1);
    let answered = || {
        with(
            decision(built(), &ack, "accepted"),
            link::GOVERNED_BY,
            "cap:f",
            &ack,
        )
    };
    let open = |d: &StandInReader| {
        let apart = set_acknowledged_apart(d, findings(d, gap)).unwrap();
        (apart.open.len(), apart.acknowledged.len())
    };
    each(answered, &ack, open, (0, 1), (1, 0));

    let left = |d: &StandInReader, change: Change| {
        let left = built_with_no_requirement(d, &[change]).unwrap();
        let left = left.map_or(Vec::new(), |of| of.functions);
        left.into_iter().map(|f| f.id).collect::<Vec<_>>()
    };
    let withdraws = |id: &str| Change::LinkCreated {
        link_type: link::OBSOLETES.into(),
        from: format!("dec:no-{id}"),
        to: id.to_string(),
    };
    let none: Vec<String> = Vec::new();
    let gone = without(answered(), &[&ack]);
    assert_eq!(left(&gone, withdraws(&ack)), ["cap:f"]);
    assert_eq!(
        left(
            &gone,
            status_moved(record::DECISION, &format!("dec:no-{ack}"))
        ),
        ["cap:f"]
    );

    let later = || {
        let more = props! {"fact_type" => "deferred_derivation", "subject_id" => "cap:f"};
        named(built(), record::TEMPORAL_FACT, "fact:later", more)
    };
    let gone = without(later(), &["fact:later"]);
    assert_eq!(left(&later(), withdraws("fact:later")), none);
    assert_eq!(left(&gone, withdraws("fact:later")), ["cap:f"]);

    // The change that ended the deferral, back again: it ends it again.
    let ended = || {
        let d = named(later(), record::CHANGE_EVENT, "chg:c", props! {});
        with(d, link::INVALIDATES, "chg:c", "fact:later")
    };
    let undrawn = Change::LinkDeleted {
        link_type: link::OBSOLETES.into(),
        from: "dec:no-chg:c".into(),
        to: "chg:c".into(),
    };
    assert_eq!(left(&ended(), undrawn), ["cap:f"]);
    let proposed = decision(without(ended(), &["chg:c"]), "dec:no-chg:c", "proposed");
    let moved = status_moved(record::DECISION, "dec:no-chg:c");
    assert_eq!(left(&proposed, moved), ["cap:f"]);
}

/// The phases a design is asked about are read from the records that stand, whatever their type, and the evidence says
/// what was withdrawn.
#[test]
fn a_design_whose_last_of_a_type_is_withdrawn_has_none() {
    let whole = || {
        let d = delivered(placed(design()), "a", REQ);
        let d = named(d, record::DESIGN_RULE, "rule:a", props! {});
        named(d, record::RESOURCE, "res:a", props! {})
    };
    let withdrew = "that stand (1 that an accepted decision withdrew)";
    for (name, id) in [
        (FindingName::ConceptWithoutDesign, "cmp:a"),
        (FindingName::BuildWithoutGovernance, "rule:a"),
        (FindingName::NoDeployOperate, "res:a"),
    ] {
        let read = |d: &StandInReader| {
            let found = findings(d, name);
            (
                found.len(),
                found.iter().all(|f| f.evidence.contains(withdrew)),
            )
        };
        each(whole, id, read, (0, true), (1, true));
    }
}
