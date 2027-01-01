//! No check says "none found" where it did not look (interface 6, rule 3; the knowledge graph template's rule on
//! absence): each gap check is run on made-up designs that leave out what it needs, and says so.

use std::collections::BTreeMap;

use checks::reports::propagate::propagate_from;
use checks::reports::unclaimed::unclaimed_findings_near;
use checks::{Ran, Until, WhetherLooked, run_checks};
use graph::stand_in::StandInReader;
use graph::{Properties, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

fn looked(design: &StandInReader) -> (WhetherLooked, usize) {
    let kept = StandInKept::over(design)
        .with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    let found = run_checks(
        design,
        &kept,
        checks::gaps::ALL,
        Until::none(),
        "detect_gaps",
    )
    .unwrap();
    assert!(found.not_computed.is_empty());
    (found.looked, found.findings.len())
}

/// Each check that did not look, with its reason.
fn reasons(looked: &WhetherLooked) -> BTreeMap<String, String> {
    let mut by_check = BTreeMap::new();
    for (because, checks) in &looked.did_not_look {
        for check in checks {
            let twice = by_check.insert(check.clone(), because.clone());
            assert!(twice.is_none(), "{check} is named twice");
        }
    }
    by_check
}

/// The checks that pass over records when something else is missing, and what each says on a design that holds nothing.
/// A check that is not here looks at whatever the design holds. A new check that needs something more belongs here.
const NEEDS_MORE: [(&str, &str); 14] = [
    ("closure_criterion", "no Requirement that stands"),
    ("conclusions_that_do_not_follow", "no Inference"),
    (
        "quality_target_unstated",
        "no Requirement and no Capability that stands",
    ),
    ("reasoning_not_as_stated", "no Inference"),
    ("releases_without_epoch", "no DesignEpoch that stands"),
    (
        "unallocated_capabilities",
        "no Component and no Flow that stands",
    ),
    ("unallocated_components", "no Component that stands"),
    ("unconfirmed_reasoning", "no Inference"),
    (
        "unlinked_intent",
        "fewer than six open Requirements and accepted Decisions",
    ),
    ("unmotivated_capabilities", "no Requirement that stands"),
    ("unrealized_capabilities", "no Artifact that stands"),
    ("unreleased_components", "no Release that stands"),
    ("unsatisfied_requirements", "no Capability that stands"),
    ("unverified_capabilities", "no Verification that stands"),
];

#[test]
fn on_a_design_that_holds_nothing_each_check_that_needs_something_says_what() {
    let (looked, _) = looked(&StandInReader::new());
    let said = reasons(&looked);
    let expected: BTreeMap<String, String> = NEEDS_MORE
        .iter()
        .map(|(check, because)| (check.to_string(), because.to_string()))
        .collect();
    assert_eq!(said, expected);
    assert_eq!(looked.checks, checks::gaps::ALL.len());
    assert_eq!(looked.looked + said.len(), looked.checks);
    assert_eq!(looked.not_finished(), 0);
}

/// The case the owner was shown on 2026-12-17: functions, and no requirement in the design. The check for a function
/// nobody asked for finds none because it did not look; with one requirement it looks, and finds them.
#[test]
fn a_function_nobody_asked_for_is_never_read_as_none_where_the_design_holds_no_requirement() {
    let functions = |d: StandInReader| {
        d.with_record(
            record::CAPABILITY,
            "cap:swing",
            props! {"name" => "The gate swings"},
        )
    };
    let without = functions(StandInReader::new());
    let (said, _) = looked(&without);
    assert_eq!(
        reasons(&said)
            .get("unmotivated_capabilities")
            .map(String::as_str),
        Some("no Requirement that stands")
    );

    let with = functions(StandInReader::new()).with_record(
        record::REQUIREMENT,
        "req:quiet",
        props! {"name" => "The gate is quiet"},
    );
    let (said, _) = looked(&with);
    assert!(!reasons(&said).contains_key("unmotivated_capabilities"));
    assert!(!reasons(&said).contains_key("unsatisfied_requirements"));
}

/// Releases that do not say what they include: which parts are left out of them cannot be known, and that is its own
/// answer.
#[test]
fn releases_that_include_nothing_leave_the_question_open() {
    let design = StandInReader::new()
        .with_record(
            record::RELEASE,
            "rel:first",
            props! {"name" => "First", "version" => "1"},
        )
        .with_record(record::COMPONENT, "cmp:gate", props! {"name" => "The gate"});
    let (said, _) = looked(&design);
    assert_eq!(
        said.cannot_know,
        BTreeMap::from([(
            "no Release says what it includes".to_string(),
            vec!["unreleased_components".to_string()]
        )])
    );
    assert_eq!(
        reasons(&said)
            .get("releases_without_manifest")
            .map(String::as_str),
        Some("no Release says what it includes")
    );

    let says = design.with_link(link::INCLUDES, "rel:first", "cmp:gate", Properties::new());
    let (said, _) = looked(&says);
    assert!(said.cannot_know.is_empty());
}

/// Checks the run did not reach are counted apart: they are neither looked nor passed over.
#[test]
fn a_run_out_of_time_says_that_no_check_looked() {
    let design = StandInReader::new();
    let kept = StandInKept::over(&design);
    let past = Until(Some(std::time::Instant::now()));
    let found = run_checks(&design, &kept, checks::gaps::ALL, past, "detect_gaps").unwrap();
    assert_eq!(found.looked.looked, 0);
    assert_eq!(found.looked.not_finished(), checks::gaps::ALL.len());
    assert_eq!(found.not_computed.len(), checks::gaps::ALL.len());
}

/// The rule in the code itself: a check that hands back nothing says which of the two it means, so an empty list is
/// written in one place only.
#[test]
fn no_check_hands_back_an_empty_list_without_saying_that_it_looked() {
    assert_eq!(Ran::found_none(), Ran::Findings(Vec::new()));
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/gaps");
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let bare: String = text.split_whitespace().collect();
        for written in ["Ran::Findings(Vec::new())", "Ran::Findings(vec![])"] {
            assert!(
                !bare.contains(written),
                "{}: say `Ran::found_none()` when the check looked, or `Ran::DidNotLook` with what is missing",
                path.display()
            );
        }
    }
}

/// What a change reaches is asked from records the caller names. One that nothing joins to anything is told apart from one
/// whose links lead nowhere further: of the first, nobody knows what it affects.
#[test]
fn a_record_nothing_is_linked_to_is_no_record_that_affects_nothing() {
    let design = StandInReader::new()
        .with_record(record::COMPONENT, "cmp:gate", props! {"name" => "The gate"})
        .with_record(
            record::COMPONENT,
            "cmp:hinge",
            props! {"name" => "The hinge"},
        )
        .with_record(record::COMPONENT, "cmp:lamp", props! {"name" => "The lamp"})
        .with_record(record::CONTRIBUTOR, "who:ada", props! {"name" => "Ada"})
        .with_link(link::DEPENDS_ON, "cmp:gate", "cmp:hinge", Properties::new())
        .with_link(link::AUTHORED_BY, "cmp:lamp", "who:ada", Properties::new());
    let kept = StandInKept::over(&design)
        .with_withdrawn_by(kinds::common::definitions::withdrawn_definition())
        .with_network(kinds::common::definitions::network_definition());
    let from = |seeds: &[&str]| {
        let seeds: Vec<String> = seeds.iter().map(|s| s.to_string()).collect();
        propagate_from(&design, &kept, "a-design", &seeds, 5).unwrap()
    };
    // Who wrote it down is no way a change goes.
    let alone = from(&["cmp:lamp"]);
    assert_eq!(
        (alone.impacted.len(), alone.unlinked_seeds),
        (0, vec!["cmp:lamp".to_string()])
    );
    let beside = from(&["cmp:hinge", "cmp:lamp", "cmp:none"]);
    assert_eq!(beside.unlinked_seeds, ["cmp:lamp"]);
    assert_eq!(beside.unknown_seeds, ["cmp:none"]);
    assert_eq!(beside.impacted.len(), 1);
    // Both ends named: nothing further is reached, and both were looked from.
    let both = from(&["cmp:gate", "cmp:hinge"]);
    assert_eq!((both.impacted.len(), both.unlinked_seeds.len()), (0, 0));
}

/// A change that names nothing it changed gives no record to read the findings of.
#[test]
fn a_change_that_names_nothing_it_changed_is_named_beside_the_findings() {
    let design = StandInReader::new()
        .with_record(record::COMPONENT, "cmp:gate", props! {"name" => "The gate"})
        .with_record(
            record::CHANGE_EVENT,
            "chg:oiled",
            props! {"name" => "Oiled"},
        )
        .with_record(
            record::CHANGE_EVENT,
            "chg:bare",
            props! {"name" => "Something"},
        )
        .with_link(link::CHANGED, "chg:oiled", "cmp:gate", Properties::new());
    let found = unclaimed_findings_near(&design, &["chg:oiled", "chg:bare", "chg:none"]).unwrap();
    assert_eq!(found.changed_nothing_named, ["chg:bare"]);
    assert_eq!(found.unknown_events, ["chg:none"]);
    assert_eq!(found.subjects_examined, 1);
}
