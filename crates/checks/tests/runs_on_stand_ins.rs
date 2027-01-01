//! The checks run on stand-ins: every gap check, every defect check and the report that needs the centrality
//! measure, with no `store`, no open design and nothing registered.
//!
//! `checks` reads a design through two traits and nothing else: `graph::Reader` for its records and links, and
//! `views::Kept` for the results the design keeps current. Each of those modules ships a stand-in for its trait,
//! built only for tests (its `stand-in` feature): `graph::stand_in::StandInReader`, a design held in memory that
//! can be made to fail a read or to say it is stopped, and `views::stand_in::StandInKept`, which works out the
//! design network, the centrality measure and the counts from any reader, and is told which records are withdrawn
//! or works that out too when given what withdraws a record.
//! What each stand-in does not do is in its own documentation.

use checks::reports::propagate::{DEFAULT_DEPTH, propagate_from};
use checks::{Check, ChecksError, FindingName, Until, run_checks};
use graph::stand_in::StandInReader;
use graph::{GraphError, Properties, ReadKind, Reader, props};
use schema::names::{link, record};
use views::Kept;
use views::stand_in::StandInKept;

// =================================================================================================================
// The made-up design, and the checks picked by name
// =================================================================================================================

/// A design of these records, each a type, an id and a name, and these links, each a type and its two ends.
fn design(records: &[(&str, &str, &str)], links: &[(&str, &str, &str)]) -> StandInReader {
    let mut design = StandInReader::new();
    for (record_type, id, name) in records {
        design = design.with_record(record_type, id, props! {"name" => *name});
    }
    for (link_type, from, to) in links {
        design = design.with_link(link_type, from, to, Properties::new());
    }
    design
}

/// Three requirements, three capabilities and one file:
///
/// - `req:fast` is satisfied by `cap:cache`, which `art:cache` realizes: nothing to find;
/// - `req:offline` is satisfied by nothing;
/// - `req:old` is satisfied only by `cap:gone`, which the kept results say is withdrawn;
/// - `cap:extra` satisfies no requirement and no file realizes it.
fn tiny() -> StandInReader {
    design(
        &[
            (record::REQUIREMENT, "req:fast", "Answers fast"),
            (record::REQUIREMENT, "req:offline", "Works offline"),
            (record::REQUIREMENT, "req:old", "Prints a report"),
            (record::CAPABILITY, "cap:cache", "A cache"),
            (record::CAPABILITY, "cap:extra", "A spare part"),
            (record::CAPABILITY, "cap:gone", "A printer"),
            (record::ARTIFACT, "art:cache", "cache.rs"),
        ],
        &[
            (link::SATISFIES, "cap:cache", "req:fast"),
            (link::SATISFIES, "cap:gone", "req:old"),
            (link::REALIZES, "art:cache", "cap:cache"),
        ],
    )
}

const WITHDRAWN: &[&str] = &["cap:gone"];

const FAILURE: &str = "the stand-in's disk failed";

const PICKED: [&str; 3] = [
    "unsatisfied_requirements",
    "unmotivated_capabilities",
    "unrealized_capabilities",
];

/// The gap checks of these names, from the public list, in its order.
fn picked() -> Vec<&'static dyn Check> {
    let found: Vec<&'static dyn Check> = checks::gaps::ALL
        .iter()
        .copied()
        .filter(|c| PICKED.contains(&c.name()))
        .collect();
    assert_eq!(
        found.len(),
        PICKED.len(),
        "every check picked is in the list"
    );
    found
}

/// The kept results of `design`, with the records of [`WITHDRAWN`] withdrawn and no network definition.
fn kept_of(design: &StandInReader) -> StandInKept<'_> {
    StandInKept::over(design).with_withdrawn(WITHDRAWN)
}

/// The ids each finding of `name` is about, sorted.
fn about(found: &checks::Found, name: FindingName) -> Vec<Vec<String>> {
    let mut ids: Vec<Vec<String>> = found
        .findings
        .iter()
        .filter(|f| f.gap_source == name)
        .map(|f| f.affected_ids.clone())
        .collect();
    ids.sort();
    ids
}

fn ids(of: &[&str]) -> Vec<Vec<String>> {
    of.iter().map(|id| vec![id.to_string()]).collect()
}

// =================================================================================================================
// The tests
// =================================================================================================================

/// Three real gap checks, through `run_checks`, find what they should in the made-up design.
#[test]
fn three_gap_checks_find_what_they_should_in_a_design_held_in_memory() {
    let design = tiny();
    let kept = kept_of(&design);
    let found = run_checks(&design, &kept, &picked(), Until::none(), "detect_gaps").unwrap();

    assert_eq!(found.not_computed, Vec::new());
    // `req:offline` has no satisfier; `req:old` has one, and the kept results say it is withdrawn.
    assert_eq!(
        about(&found, FindingName::UnsatisfiedRequirement),
        ids(&["req:offline", "req:old"])
    );
    // `cap:gone` satisfies nothing live and nothing realizes it, and is left alone: it is withdrawn.
    assert_eq!(
        about(&found, FindingName::UnmotivatedCapability),
        ids(&["cap:extra"])
    );
    assert_eq!(
        about(&found, FindingName::UnrealizedCapability),
        ids(&["cap:extra"])
    );
    assert_eq!(found.findings.len(), 4);
    let offline = found
        .findings
        .iter()
        .find(|f| f.affected_ids == ["req:offline"])
        .unwrap();
    assert_eq!(
        offline.title,
        "Nothing satisfies requirement “Works offline”"
    );
    assert!(
        offline.evidence.contains("project has 3 capability(ies)"),
        "{}",
        offline.evidence
    );
}

/// The same checks on a design with nothing wrong find nothing.
#[test]
fn the_same_checks_find_nothing_where_nothing_is_missing() {
    let design = design(
        &[
            (record::REQUIREMENT, "req:fast", "Answers fast"),
            (record::CAPABILITY, "cap:cache", "A cache"),
            (record::ARTIFACT, "art:cache", "cache.rs"),
        ],
        &[
            (link::SATISFIES, "cap:cache", "req:fast"),
            (link::REALIZES, "art:cache", "cap:cache"),
        ],
    );
    let kept = StandInKept::over(&design);
    let found = run_checks(&design, &kept, &picked(), Until::none(), "detect_gaps").unwrap();
    assert_eq!(
        (found.findings, found.not_computed),
        (Vec::new(), Vec::new())
    );
    assert_eq!(found.looked.looked, PICKED.len(), "each of them looked");
}

/// A read that answers a storage failure fails the whole run, and the caller is told the store's own words.
#[test]
fn a_storage_failure_on_one_read_fails_the_run_with_the_stores_words() {
    let design = tiny().failing(ReadKind::RecordsOfType, Some(record::REQUIREMENT), FAILURE);
    let kept = kept_of(&design);
    let told = run_checks(&design, &kept, &picked(), Until::none(), "detect_gaps");
    assert_eq!(
        told,
        Err(ChecksError::Storage(
            GraphError::Storage(FAILURE.to_string()).to_string()
        ))
    );
}

/// A reader that says it is stopped before the run: no check starts, each is named as not computed because the
/// caller has gone, and nothing is read.
#[test]
fn a_stopped_reader_starts_no_check_and_names_each_as_not_computed() {
    let design = tiny();
    design.stop();
    let kept = kept_of(&design);
    let found = run_checks(&design, &kept, &picked(), Until::none(), "detect_gaps").unwrap();

    assert_eq!(found.findings, Vec::new());
    assert_eq!(found.not_computed.len(), 3);
    for (entry, name) in found.not_computed.iter().zip(PICKED) {
        assert_eq!(entry.what, format!("the {name} check"));
        assert_eq!(entry.why, "caller_gone");
        assert!(!entry.started);
        assert_eq!(entry.call, "detect_gaps");
    }
    assert_eq!(design.counter().total(), 0, "a stopped run reads nothing");
}

/// The caller goes away at the first read made after the first check has finished: the first check's findings
/// stand, the second is named as begun and stopped, the third as never begun.
#[test]
fn a_caller_gone_part_way_loses_the_check_it_stopped_and_those_after_it() {
    // How many reads the first check makes when nothing stops it: the run below makes the same ones first.
    let unstopped = tiny();
    let first = run_checks(
        &unstopped,
        &kept_of(&unstopped),
        &picked()[..1],
        Until::none(),
        "detect_gaps",
    )
    .unwrap();
    assert_eq!(first.not_computed, Vec::new());
    let reads_of_the_first = unstopped.counter().total();
    assert!(reads_of_the_first > 0);

    let design = tiny().stopped_from_read(reads_of_the_first + 1);
    let kept = kept_of(&design);
    let found = run_checks(&design, &kept, &picked(), Until::none(), "detect_gaps").unwrap();

    assert!(design.is_stopped());
    assert_eq!(
        about(&found, FindingName::UnsatisfiedRequirement),
        ids(&["req:offline", "req:old"])
    );
    let lost: Vec<(&str, &str, bool)> = found
        .not_computed
        .iter()
        .map(|e| (e.what.as_str(), e.why.as_str(), e.started))
        .collect();
    assert_eq!(
        lost,
        vec![
            ("the unmotivated_capabilities check", "caller_gone", true),
            ("the unrealized_capabilities check", "caller_gone", false),
        ]
    );
}

/// Every gap check in the public list runs against the stand-ins (none asks for the network or the centrality
/// measure), and a whole run that finished is kept: the second ask reads nothing.
#[test]
fn every_gap_check_runs_on_the_stand_ins_and_a_finished_run_is_kept() {
    let design = tiny();
    let kept = kept_of(&design);
    let first = run_checks(
        &design,
        &kept,
        checks::gaps::ALL,
        Until::none(),
        "detect_gaps",
    )
    .unwrap();
    assert_eq!(first.not_computed, Vec::new());
    for name in [
        FindingName::UnsatisfiedRequirement,
        FindingName::UnmotivatedCapability,
        FindingName::UnrealizedCapability,
    ] {
        assert!(!about(&first, name).is_empty(), "{}", name.as_str());
    }
    let reads = design.counter().total();
    assert!(reads > 0);

    let second = run_checks(
        &design,
        &kept,
        checks::gaps::ALL,
        Until::none(),
        "detect_gaps",
    )
    .unwrap();
    assert_eq!(second, first);
    assert_eq!(
        design.counter().total(),
        reads,
        "the kept run is answered, and nothing is read"
    );
}

/// What a check says of itself is so: it raises only the findings it names, and one that applies only when the design
/// holds a record of some type finds nothing where there is none.
#[test]
fn a_check_raises_only_what_it_names_and_only_where_it_applies() {
    let design = tiny();
    let kept = kept_of(&design);
    let held = [record::REQUIREMENT, record::CAPABILITY, record::ARTIFACT];
    let (mut raised, mut not_applied) = (0, 0);
    for check in checks::gaps::ALL {
        let found = run_checks(&design, &kept, &[*check], Until::none(), "detect_gaps").unwrap();
        for finding in &found.findings {
            assert!(
                check.raises().contains(&finding.gap_source),
                "{}",
                check.name()
            );
            raised += 1;
        }
        let applies_when = check.applies_when();
        if !applies_when.is_empty() && !applies_when.iter().any(|t| held.contains(t)) {
            assert_eq!(found.findings, Vec::new(), "{}", check.name());
            assert_eq!(found.looked.looked, 0, "{}", check.name());
            not_applied += 1;
        }
    }
    assert!(raised > 3 && not_applied > 0, "{raised}, {not_applied}");
}

/// The results the checks of one run share: how many records of each kind are wanted, and the type of every record. Each
/// is worked out once, and a second ask reads nothing.
#[test]
fn the_shared_results_of_a_run_are_worked_out_once() {
    // The counts read what is withdrawn off the links, so the decision that withdrew `cap:gone` is here too.
    let design = tiny()
        .with_record(
            record::DECISION,
            "dec:no-paper",
            props! {"status" => "accepted"},
        )
        .with_link(
            link::OBSOLETES,
            "dec:no-paper",
            "cap:gone",
            Properties::new(),
        );
    let kept = kept_of(&design);
    let shared = checks::Shared::new();
    let population = shared.population(&design, &kept).unwrap();
    assert_eq!(population.requirements, 3);
    assert_eq!(population.capabilities, 2, "`cap:gone` is not wanted");
    assert_eq!((population.artifacts, population.components), (1, 0));
    assert!(!population.reasoning_only);
    let index = shared.index(&design).unwrap();
    assert_eq!(index.len(), 8);
    assert_eq!(index["art:cache"], record::ARTIFACT);

    let reads = design.counter().total();
    assert_eq!(shared.population(&design, &kept).unwrap(), population);
    assert_eq!(shared.index(&design).unwrap().len(), 8);
    assert_eq!(design.counter().total(), reads);
}

/// The defect checks. Two of the eleven ask the kept results for the design network. Kept results given no
/// network definition fail the whole run, in the words of a storage failure; given the definition `kinds` writes,
/// they build the network from the stand-in reader, all eleven run, and the dead-end check finds the component
/// linked to nothing.
#[test]
fn the_defect_checks_need_a_network_and_run_when_the_stand_in_builds_one() {
    let design = design(
        &[
            (record::COMPONENT, "cmp:engine", "Engine"),
            (record::COMPONENT, "cmp:pump", "Pump"),
            (record::COMPONENT, "cmp:lone", "Left over"),
        ],
        &[(link::DEPENDS_ON, "cmp:engine", "cmp:pump")],
    );

    let without = StandInKept::over(&design);
    let told = checks::defects::run_defects(
        &design,
        &without,
        checks::defects::ALL,
        Until::none(),
        "loop_status",
    );
    assert!(matches!(told, Err(ChecksError::Storage(_))), "{told:?}");

    let with =
        StandInKept::over(&design).with_network(kinds::common::definitions::network_definition());
    let found = checks::defects::run_defects(
        &design,
        &with,
        checks::defects::ALL,
        Until::none(),
        "loop_status",
    )
    .unwrap();
    assert_eq!(found.not_computed, Vec::new());
    let dead_ends: Vec<&[String]> = found
        .defects
        .iter()
        .filter(|d| d.category == checks::defects::Category::DeadEnd)
        .map(|d| d.affected_ids.as_slice())
        .collect();
    assert_eq!(dead_ends, vec![["cmp:lone".to_string()].as_slice()]);

    // Each check, run alone, gives defects of its own kind and no other.
    for check in checks::defects::ALL {
        let one =
            checks::defects::run_defects(&design, &with, &[*check], Until::none(), "loop_status");
        for defect in one.unwrap().defects {
            assert_eq!(defect.category, check.category(), "{}", check.name());
        }
    }
}

/// Each kind of read `propagate_from` makes, made to fail, is the failure of the report in its words: no part of a walk is
/// answered as the whole of it.
#[test]
fn a_read_that_fails_under_the_walk_is_its_answer() {
    let seeds = vec!["req:fast".to_string()];
    let walk = |design: &StandInReader| {
        let kept = kept_of(design).with_network(kinds::common::definitions::network_definition());
        propagate_from(design, &kept, "a-design", &seeds, DEFAULT_DEPTH)
    };
    let sound = tiny();
    walk(&sound).unwrap();
    let mut failed = 0;
    for kind in [
        ReadKind::Record,
        ReadKind::RecordById,
        ReadKind::RecordsOfType,
        ReadKind::CountRecords,
        ReadKind::LinksOut,
        ReadKind::LinksIn,
        ReadKind::Link,
        ReadKind::LinksOfType,
        ReadKind::RecordsByProperty,
        ReadKind::Stamps,
        ReadKind::Reading,
    ] {
        if sound.counter().get(kind) == 0 {
            continue;
        }
        match walk(&tiny().failing(kind, None, "the disk is gone")) {
            Err(e) => assert!(e.to_string().contains("the disk is gone"), "{kind:?}: {e}"),
            Ok(_) => panic!("a walk that lost its {kind:?} was answered"),
        }
        failed += 1;
    }
    assert!(failed >= 3, "{failed} kinds of read");
}

/// The report that needs the centrality measure: what a change to `req:fast` reaches (`propagate_from`'s report).
/// The kept results work the measure out from the stand-in reader, and each record reached carries its number:
/// `cap:cache` lies between `req:fast` and `art:cache`, on one of the fifteen pairs that six other records make,
/// and the two ends lie between nothing. Kept results with no network cannot give the measure, and the report
/// fails.
#[test]
fn the_report_that_needs_the_centrality_measure_runs_on_the_stand_ins() {
    let design = tiny();
    let seeds = ["req:fast".to_string()];

    let kept = kept_of(&design).with_network(kinds::common::definitions::network_definition());
    let radius = propagate_from(&design, &kept, "a-design", &seeds, DEFAULT_DEPTH).unwrap();

    assert_eq!(radius.unknown_seeds, Vec::<String>::new());
    let reached: Vec<&str> = radius.impacted.iter().map(|n| n.node_id.as_str()).collect();
    assert_eq!(reached, ["cap:cache", "art:cache"]);
    let measure = kept.centrality().unwrap();
    for node in &radius.impacted {
        assert_eq!(
            Some(node.centrality),
            measure.of(&node.node_id),
            "{}",
            node.node_id
        );
    }
    let middle = radius.impacted[0].centrality;
    assert!((middle - 1.0 / 15.0).abs() < 1e-9, "{middle}");
    assert_eq!(radius.impacted[1].centrality, 0.0);

    let without = kept_of(&design);
    let told = propagate_from(&design, &without, "a-design", &seeds, DEFAULT_DEPTH);
    assert!(matches!(told, Err(ChecksError::Storage(_))), "{told:?}");
}

/// Most links of a large design say nothing of themselves, and one such link accepted stands for the next of its type
/// between the same two types. It stands for no other: a link of its type between types the schema refuses, and one
/// between the same types that says what the schema refuses, are each found, whichever comes first.
#[test]
fn a_link_accepted_for_what_it_joins_hides_no_link_the_schema_refuses() {
    let design = design(
        &[
            (record::ARTIFACT, "art:1", "one.rs"),
            (record::ARTIFACT, "art:2", "two.rs"),
            (record::CAPABILITY, "cap:a", "A function"),
            (record::CAPABILITY, "cap:b", "Another"),
            (record::REQUIREMENT, "req:a", "A need"),
        ],
        &[
            (link::REALIZES, "art:1", "cap:a"),
            (link::REALIZES, "art:1", "cap:b"),
            (link::REALIZES, "art:2", "cap:a"),
            // A file realizes a function and never a requirement.
            (link::REALIZES, "art:1", "req:a"),
            (link::REALIZES, "art:2", "req:a"),
        ],
    )
    .with_link(
        link::REALIZES,
        "art:2",
        "cap:b",
        props! {"completeness" => "somewhat"},
    );
    let kept = StandInKept::over(&design);
    let one: Vec<_> = checks::defects::ALL
        .iter()
        .copied()
        .filter(|c| c.name() == "refused_by_schema")
        .collect();
    let found =
        checks::defects::run_defects(&design, &kept, &one, Until::none(), "loop_status").unwrap();
    // The records are refused too, for what they do not say; the links are the ones with two ends.
    let mut refused: Vec<Vec<String>> = found
        .defects
        .iter()
        .map(|d| d.affected_ids.clone())
        .filter(|ids| ids.len() == 2)
        .collect();
    refused.sort();
    assert_eq!(
        refused,
        [["art:1", "req:a"], ["art:2", "cap:b"], ["art:2", "req:a"]]
    );
}
