//! Verification and validation are kept apart, and each one missing is named: the systems engineering item planned
//! for build 6 ("a test confirms verification and validation are kept apart and each missing one is named").
//!
//! One made-up design, on stand-ins, holds a function for each case. A check's `kind` says which it is: a passing
//! check of kind `validation` confirms the function meets the operational intent, any other passing check that it
//! meets its specification. Three readings are held together, each as reflow2 0.105.0 makes it:
//!
//! - the gap `unverified_capability` names each function built and proven by no passing check of either kind;
//! - the gap `unvalidated_capability` names, in one finding, the functions a passing verification proves and no
//!   passing validation confirms, so a function verified and not validated is named apart from one not checked;
//! - `loop_status` counts under `unproven_capabilities` each function claimed built (`realized` or `verified`) with
//!   no passing check on it or on a module it is allocated to.
//!
//! It confirms what is already built and changes no answer.

#[path = "shared/no_plans.rs"]
mod no_plans;

use checks::reports::loop_status::loop_status_for;
use checks::{Check, Finding, FindingName, Until, run_checks};
use graph::stand_in::StandInReader;
use graph::{Properties, props};
use no_plans::NoPlans;
use schema::names::{link, record};
use views::stand_in::StandInKept;

/// What withdraws a record, as `kinds` hands it to `views` when a design is put together.
fn withdrawn_by() -> views::Withdrawn {
    kinds::common::definitions::withdrawn_definition()
}

/// What `views` keeps over `design`, with every definition `kinds` hands it when a design is put together, as the
/// loop reading reads the network and the chains too.
fn kept_whole(design: &StandInReader) -> StandInKept<'_> {
    use kinds::common::definitions::{chains_definition, network_definition};
    StandInKept::over(design)
        .with_withdrawn_by(withdrawn_by())
        .with_network(network_definition())
        .with_chains(chains_definition())
}

fn function(design: StandInReader, id: &str, status: &str) -> StandInReader {
    design.with_record(
        record::CAPABILITY,
        id,
        props! {"name" => format!("The function {id}"), "status" => status},
    )
}

/// This design with one check of this kind and status, verifying `of`.
fn check(design: StandInReader, id: &str, kind: &str, status: &str, of: &str) -> StandInReader {
    design
        .with_record(
            record::VERIFICATION,
            id,
            props! {"name" => format!("The check {id}"), "kind" => kind, "status" => status},
        )
        .with_link(link::VERIFIES, id, of, Properties::new())
}

/// The design: one function for each case, all built but the last.
fn the_design() -> StandInReader {
    let design = StandInReader::new();
    // Verified and validated: neither gap names it.
    let design = function(design, "cap:both", "realized");
    let design = check(design, "ver:both-v", "verification", "passing", "cap:both");
    let design = check(design, "ver:both-val", "validation", "passing", "cap:both");
    // Verified, not validated: built right, but the right thing.
    let design = function(design, "cap:verified-only", "realized");
    let design = check(
        design,
        "ver:v-only",
        "verification",
        "passing",
        "cap:verified-only",
    );
    // A check with no kind is read as verification, as reflow2 reads it.
    let design = function(design, "cap:no-kind", "verified");
    let design = design
        .with_record(
            record::VERIFICATION,
            "ver:no-kind",
            props! {"name" => "The check with no kind", "status" => "passing"},
        )
        .with_link(
            link::VERIFIES,
            "ver:no-kind",
            "cap:no-kind",
            Properties::new(),
        );
    // Validated only: a passing check of either kind proves it, and no verification asks for a validation.
    let design = function(design, "cap:validated-only", "realized");
    let design = check(
        design,
        "ver:val-only",
        "validation",
        "passing",
        "cap:validated-only",
    );
    // Validated, by a check that does not pass: it confirms nothing.
    let design = function(design, "cap:validation-failing", "realized");
    let design = check(
        design,
        "ver:val-failing",
        "validation",
        "failing",
        "cap:validation-failing",
    );
    let design = check(
        design,
        "ver:v-of-failing",
        "verification",
        "passing",
        "cap:validation-failing",
    );
    // Claimed built, checked by nothing.
    let design = function(design, "cap:unchecked", "realized");
    // Claimed built, its one check failing.
    let design = function(design, "cap:failing", "verified");
    let design = check(
        design,
        "ver:failing",
        "verification",
        "failing",
        "cap:failing",
    );
    // Still planned, nothing built: left alone by both gaps and not counted.
    function(design, "cap:planned", "planned")
}

/// The findings of a run of the two gap checks on `design`.
fn the_gaps(design: &StandInReader) -> Vec<Finding> {
    let wanted = ["unverified_capabilities", "unvalidated_capabilities"];
    let checks: Vec<&'static dyn Check> = checks::gaps::ALL
        .iter()
        .copied()
        .filter(|c| wanted.contains(&c.name()))
        .collect();
    assert_eq!(checks.len(), 2, "both gap checks are in the list");
    let kept = StandInKept::over(design).with_withdrawn_by(withdrawn_by());
    let found = run_checks(design, &kept, &checks, Until::none(), "detect_gaps").unwrap();
    assert_eq!(found.not_computed, Vec::new());
    found.findings
}

/// The functions each finding of this name is about, in order.
fn named_by(findings: &[Finding], name: FindingName) -> Vec<Vec<String>> {
    findings
        .iter()
        .filter(|f| f.gap_source == name)
        .map(|f| f.affected_ids.clone())
        .collect()
}

#[test]
fn a_function_not_verified_and_one_not_validated_are_each_named_by_their_own_gap() {
    let findings = the_gaps(&the_design());
    let mut unverified: Vec<String> = named_by(&findings, FindingName::UnverifiedCapability)
        .into_iter()
        .flatten()
        .collect();
    unverified.sort();
    assert_eq!(
        unverified,
        vec!["cap:failing".to_string(), "cap:unchecked".to_string()],
        "each built function no passing check proves, one finding each"
    );
    let unvalidated = named_by(&findings, FindingName::UnvalidatedCapability);
    assert_eq!(unvalidated.len(), 1, "one finding for the whole design");
    let mut unvalidated = unvalidated.into_iter().next().unwrap();
    unvalidated.sort();
    assert_eq!(
        unvalidated,
        vec![
            "cap:no-kind".to_string(),
            "cap:validation-failing".to_string(),
            "cap:verified-only".to_string(),
        ],
        "verified and not validated, a check with no kind read as verification and a failing validation \
         confirming nothing"
    );
    for apart in ["cap:failing", "cap:unchecked"] {
        assert!(
            !unvalidated.iter().any(|id| id == apart),
            "{apart} is not verified, so it is named as that and not as unvalidated"
        );
    }
    for left in ["cap:both", "cap:validated-only", "cap:planned"] {
        assert!(
            !findings
                .iter()
                .any(|f| f.affected_ids.iter().any(|id| id == left)),
            "{left} is named by neither gap"
        );
    }
}

#[test]
fn a_function_claimed_built_with_no_passing_check_is_counted() {
    let design = the_design();
    let kept = kept_whole(&design);
    let status = loop_status_for(&design, &kept, None, Until::none(), &NoPlans).unwrap();
    assert_eq!(
        status.unproven_capabilities, 2,
        "cap:unchecked and cap:failing claim built with no passing check; a planned function claims nothing"
    );
    // A module that holds a passing check proves the functions allocated to it, one hop away.
    let design = design
        .with_record(record::COMPONENT, "cmp:part", props! {"name" => "The part"})
        .with_link(
            link::ALLOCATED_TO,
            "cap:unchecked",
            "cmp:part",
            Properties::new(),
        );
    let design = check(design, "ver:part", "verification", "passing", "cmp:part");
    let kept = kept_whole(&design);
    let status = loop_status_for(&design, &kept, None, Until::none(), &NoPlans).unwrap();
    assert_eq!(
        status.unproven_capabilities, 1,
        "only cap:failing is left unproven"
    );
}
