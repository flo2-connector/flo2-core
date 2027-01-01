//! Each check stays within a number of reads set for it, at 1,000 and at 10,000 records (interface 6, section 9;
//! detailed design 7, section 8). Build 5, step 11.
//!
//! Most checks read every record of one or more types, as reflow2's do, so a check reads more on a larger design
//! by its nature. What is held is how much more. Each check is run alone, with a read counter around its view, on
//! a design of about 1,000 records and on one of about 10,000 with the same make-up, and three things are held:
//!
//! - what it asks about a whole type (every record of a type, every link of a type, a count) is a fixed number of
//!   asks, the same at both sizes, set for it in `LIMITS`;
//! - what it asks one record at a time (a record, one record's links, records by an indexed property, or whether
//!   a kept result holds one record) is at most the number set for it in `LIMITS` for each 1,000 records the
//!   design holds;
//! - no check asks for every link of a type more than its set number of times, so none finds one record's
//!   neighbours by reading the links of the whole design (interface 14, section 8, its third point, for a check).
//!
//! The same is held for one whole run of the gap checks and one of the defect checks, as the reports make them,
//! where what several checks share is worked out once.
//!
//! The design is the one `shared/scaled_design.rs` makes: the made-up designs reflow2's answers were captured on
//! for the gap checks and the defect checks, set side by side under one project record and copied, each copy under
//! ids of its own, until the size is reached. So every type a check reads is there, in the cases reflow2
//! distinguishes, and each grows with the design.
//!
//! A check run alone is given a run's shared results new, so what several checks share is counted against each
//! that asks.
//! The kept results are asked once before anything is counted: what a first ask builds is that ask's cost
//! (`reads_do_not_grow.rs` prints it).

use std::collections::BTreeMap;

use checks::{Reading, Shared};
use graph::{ReadCounter, ReadKind};
use serde_json::Value;
use tools::assemble::Assembled;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::imported;

#[path = "shared/scaled_design.rs"]
mod scaled_design;
use scaled_design::document;

/// The asks that read a whole type.
const WHOLE: [ReadKind; 3] = [
    ReadKind::RecordsOfType,
    ReadKind::LinksOfType,
    ReadKind::CountRecords,
];

/// The asks made one record at a time. A derived result is among them: a check asks a kept result about one record
/// (whether it is withdrawn), or asks for one whole (the design network) once.
const ONE_AT_A_TIME: [ReadKind; 9] = [
    ReadKind::Derived,
    ReadKind::Record,
    ReadKind::RecordById,
    ReadKind::LinksOut,
    ReadKind::LinksIn,
    ReadKind::Link,
    ReadKind::RecordsByProperty,
    ReadKind::Stamps,
    ReadKind::ContentHash,
];

/// What one check asked: of a whole type, of every link of a type among those, and one record at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    whole: u64,
    links_of_type: u64,
    one_at_a_time: u64,
    total: u64,
}

fn asked(counter: &ReadCounter) -> Asked {
    Asked {
        whole: WHOLE.iter().map(|k| counter.get(*k)).sum(),
        links_of_type: counter.get(ReadKind::LinksOfType),
        one_at_a_time: ONE_AT_A_TIME.iter().map(|k| counter.get(*k)).sum(),
        total: counter.total(),
    }
}

/// Every gap check and every defect check, each run alone on `open`, then one whole run of each: its name and what
/// it asked.
fn measured(open: &Assembled) -> Vec<(String, Asked)> {
    // The kept results are asked once before anything is counted.
    let warm = Shared::new();
    let view = open.design().view();
    let reading = Reading {
        view: &view,
        views: &open.views().of(&view),
        shared: &warm,
    };
    for check in checks::gaps::ALL {
        check.run(&reading).expect("a gap check ran");
    }
    for check in checks::defects::ALL {
        check.run(&reading).expect("a defect check ran");
    }

    let mut out = Vec::new();
    for check in checks::gaps::ALL {
        let counter = ReadCounter::new();
        let view = open.design().view().with_counter(counter.clone());
        let shared = Shared::new();
        check
            .run(&Reading {
                view: &view,
                views: &open.views().of(&view),
                shared: &shared,
            })
            .expect("a gap check ran");
        out.push((format!("gap: {}", check.name()), asked(&counter)));
    }
    for check in checks::defects::ALL {
        let counter = ReadCounter::new();
        let view = open.design().view().with_counter(counter.clone());
        let shared = Shared::new();
        check
            .run(&Reading {
                view: &view,
                views: &open.views().of(&view),
                shared: &shared,
            })
            .expect("a defect check ran");
        out.push((format!("defect: {}", check.name()), asked(&counter)));
    }

    // One whole run of each, as the reports make them.
    let counter = ReadCounter::new();
    let view = open.design().view().with_counter(counter.clone());
    checks::run_checks(
        &view,
        &open.views().of(&view),
        checks::gaps::ALL,
        checks::Until::none(),
        "detect_gaps",
    )
    .expect("the gap checks ran");
    out.push(("run: every gap check".to_string(), asked(&counter)));
    let counter = ReadCounter::new();
    let view = open.design().view().with_counter(counter.clone());
    checks::defects::run_defects(
        &view,
        &open.views().of(&view),
        checks::defects::ALL,
        checks::Until::none(),
        "loop_status",
    )
    .expect("the defect checks ran");
    out.push(("run: every defect check".to_string(), asked(&counter)));
    out
}

/// The numbers set for each check, and for one whole run of each kind: its asks of a whole type, how many of those
/// ask for every link of a type, and its asks one record at a time for each 1,000 records of the design. Set to
/// what was measured on 2026-12-15 (a check that comes to read more fails here until its number is judged again);
/// each run prints what it measures beside them. Judged again on 2026-12-24, when what is withdrawn stopped counting where
/// a report is about something else than delivery: a check that compares against how many records there are asks once for
/// every withdrawing link, and one that reads what a link ends at asks whether that is withdrawn. Judged again the same
/// day, when that came to hold for a record of every type: the check of what is coupled, of levels, of trends, of dead
/// ends and of single points of failure each ask it of the records they had taken by a link or from the network.
/// Judged again on 2026-12-31, when a failed run came to take the claim back: the four checks that say no passing check verifies
/// a record read that record's checks once more, for the day one of them failed, where they have a finding and nowhere else.
const LIMITS: &[(&str, u64, u64, u64)] = &[
    ("gap: phase_coverage", 1, 1, 60),
    ("gap: unsatisfied_requirements", 2, 1, 667),
    ("gap: unmotivated_capabilities", 3, 1, 517),
    ("gap: possible_duplicates", 2, 1, 768),
    ("gap: suspected_duplicate_edges", 2, 2, 46),
    ("gap: unallocated_capabilities", 2, 1, 382),
    ("gap: unallocated_components", 3, 1, 781),
    ("gap: quality_target_unstated", 2, 1, 151),
    ("gap: unrealized_capabilities", 2, 1, 655),
    ("gap: unverified_capabilities", 2, 1, 533),
    ("gap: unverified_enforced_rules", 2, 1, 94),
    ("gap: compliance_gaps", 1, 0, 74),
    ("gap: artifact_standard", 4, 1, 173),
    ("gap: unit_sweep", 3, 0, 214),
    ("gap: quantity_provenance", 1, 0, 185),
    ("gap: closure_criterion", 3, 1, 217),
    ("gap: published_surface_carries_no_intent", 2, 0, 199),
    ("gap: encoding_undecided", 4, 0, 837),
    ("gap: repo_know_how", 4, 1, 167),
    ("gap: failing_verifications", 1, 0, 83),
    ("gap: blocked_verifications", 1, 0, 67),
    ("gap: criteria_changed_after_data", 1, 0, 74),
    ("gap: unresolved_drift", 1, 0, 21),
    ("gap: unreleased_components", 2, 0, 655),
    ("gap: releases_without_epoch", 2, 0, 68),
    ("gap: releases_without_manifest", 1, 0, 74),
    ("gap: status_contradictions", 2, 0, 334),
    ("gap: understated_statuses", 3, 0, 1195),
    ("gap: interface_pairing", 2, 1, 194),
    ("gap: undeclared_seams", 2, 0, 582),
    ("gap: declining_dimensions", 1, 0, 216),
    ("gap: hierarchy_gaps", 3, 0, 849),
    ("gap: undecided_decision_points", 1, 0, 140),
    ("gap: unreviewed_ideas", 2, 0, 727),
    ("gap: unlinked_intent", 4, 0, 5358),
    ("gap: unvalidated_capabilities", 1, 0, 248),
    ("gap: kpp_violations", 1, 0, 250),
    // This one and the next that asks whether a requirement is delivered also ask, of each function whose link says a part
    // or nothing, whether a decision withdrew it (2026-12-23).
    ("gap: decomposition_coverage", 1, 0, 397),
    // The three of a line of reasoning read what the evaluator worked out and keeps with the view (2026-12-24).
    ("gap: conclusions_that_do_not_follow", 0, 0, 3),
    ("gap: unconfirmed_reasoning", 0, 0, 3),
    ("gap: reasoning_not_as_stated", 1, 1, 16),
    ("gap: change_axis_unstated", 1, 0, 43),
    ("gap: fix_without_recorded_cause", 1, 0, 177),
    ("gap: defect_overtaken_by_change", 1, 0, 289),
    ("gap: open_breaches", 4, 0, 605),
    ("gap: decision_overtaken_by_promotion", 1, 0, 259),
    ("gap: settled_decision_named_open", 1, 0, 97),
    ("gap: prohibitions_in_prose", 5, 0, 573),
    // It asks of each function that satisfies a requirement whether a decision withdrew it (2026-12-23), as the check on
    // statuses does for a requirement marked `met`.
    ("gap: internal_only_delivery", 2, 0, 463),
    ("gap: unverified_published_contracts", 1, 0, 65),
    ("gap: incomplete_published_contracts", 1, 0, 42),
    // Since 2026-12-31 the schema has one record type more, the risk: a check that goes through every type asks for one more
    // whole type each time it does, which a larger design does not add to.
    ("defect: dangling_reference", 62, 4, 0),
    ("defect: refused_by_schema", 129, 71, 0),
    ("defect: untriaged_report", 30, 0, 127),
    ("defect: orphan_node", 53, 0, 1753),
    // Of each contradiction that is left, it asks what the two ends read in their lines of reasoning (2026-12-24).
    ("defect: contradiction", 30, 1, 208),
    ("defect: duplicate", 31, 2, 87),
    ("defect: unresolved_setup", 30, 1, 78),
    ("defect: unthreaded_cluster", 30, 0, 1277),
    ("defect: single_point_of_failure", 26, 21, 356),
    ("defect: circular_dependency", 30, 1, 316),
    ("defect: dead_end", 0, 0, 478),
    // A whole run asks twice more than its checks do: whether a finding set is kept with the view, and to keep its own.
    ("run: every gap check", 83, 4, 19481),
    ("run: every defect check", 219, 101, 4640),
];

#[test]
fn each_check_stays_within_the_reads_set_for_it_at_both_sizes() {
    let (stamp, small_doc, small_count) = document(1_000);
    let (_, large_doc, large_count) = document(10_000);
    let small = measured(&imported(&stamp, &small_doc));
    let large = measured(&imported(&stamp, &large_doc));
    assert_eq!(small.len(), large.len());
    println!("records: {small_count} and {large_count}");
    println!(
        "{:<52} {:>6} {:>6} {:>8} {:>8} {:>10}",
        "check", "whole", "links", "one@1k", "one@10k", "per 1,000"
    );
    let limits: BTreeMap<&str, (u64, u64, u64)> = LIMITS
        .iter()
        .map(|(n, w, l, o)| (*n, (*w, *l, *o)))
        .collect();
    let mut wrong = Vec::new();
    let per_thousand = |asks: u64, records: usize| (asks * 1_000).div_ceil(records as u64);
    for ((name, s), (_, l)) in small.iter().zip(&large) {
        let rate = per_thousand(s.one_at_a_time, small_count)
            .max(per_thousand(l.one_at_a_time, large_count));
        println!(
            "{name:<52} {:>6} {:>6} {:>8} {:>8} {rate:>10}",
            l.whole, l.links_of_type, s.one_at_a_time, l.one_at_a_time
        );
        if s.whole != l.whole {
            wrong.push(format!(
                "{name}: {} asks of a whole type at {small_count} records, {} at {large_count}",
                s.whole, l.whole
            ));
        }
        if s.total != s.whole + s.one_at_a_time || l.total != l.whole + l.one_at_a_time {
            wrong.push(format!("{name}: an ask of a kind this test does not sort"));
        }
        let Some(&(whole, links, each)) = limits.get(name.as_str()) else {
            wrong.push(format!("{name}: no number of reads is set for it"));
            continue;
        };
        if l.whole > whole {
            wrong.push(format!(
                "{name}: {} asks of a whole type, {whole} set",
                l.whole
            ));
        }
        if l.links_of_type > links {
            wrong.push(format!(
                "{name}: asks for every link of a type {} times, {links} set",
                l.links_of_type
            ));
        }
        if rate > each {
            wrong.push(format!(
                "{name}: {rate} asks about one record for each 1,000 records, {each} set"
            ));
        }
    }
    for name in limits.keys() {
        if !small.iter().any(|(n, _)| n == name) {
            wrong.push(format!(
                "{name}: a number is set for a check that is not run"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How many links of the types in `link_types` the document draws at each record: out of it or into it.
fn links_at(doc: &Value, link_types: &[&str], into: bool) -> BTreeMap<String, u64> {
    let mut at = BTreeMap::new();
    for edge in doc["edges"].as_array().expect("edges") {
        if link_types.contains(&edge["edge_type"].as_str().expect("a link type")) {
            let end = if into {
                &edge["to_id"]
            } else {
                &edge["from_id"]
            };
            *at.entry(end.as_str().expect("an end").to_string())
                .or_default() += 1;
        }
    }
    at
}

/// The three questions `checks` asks of a kind that read the design, asked of every record of `doc`: the most each
/// read for one record, and how many records gave it something to read. Each is held to its number as it is asked.
fn questions_asked(open: &Assembled, doc: &Value) -> [(u64, usize); 3] {
    let snapshots = links_at(doc, &["HAS_SNAPSHOT"], false);
    let evidence = links_at(doc, &["ALLOCATED_TO", "REALIZES", "VERIFIES"], true);
    let mut most = [(0, 0); 3];
    // The withdrawn set is asked once before anything is counted: what a first ask builds is that ask's cost.
    open.views()
        .is_withdrawn(&open.design().view(), "nothing")
        .expect("the withdrawn set");
    for node in doc["nodes"].as_array().expect("nodes") {
        let id = node["node_id"].as_str().expect("an id");

        // A reference's target: one read of one record, and none for an id that is not a reference.
        let counter = ReadCounter::new();
        let view = open.design().view().with_counter(counter.clone());
        let target = kinds::typed_links::reference_target(&view, id).expect("asked");
        assert!(
            counter.total() <= 1,
            "{id}: a reference's target read {}",
            counter.total()
        );
        assert_eq!(counter.total(), counter.get(ReadKind::Record), "{id}");
        most[0] = (
            most[0].0.max(counter.total()),
            most[0].1 + usize::from(target.is_some()),
        );

        // A record's kept earlier versions: its snapshot links once, then for each version kept the snapshot, its
        // epoch link and its epoch.
        let counter = ReadCounter::new();
        let view = open.design().view().with_counter(counter.clone());
        let kept = kinds::common::keep_prior::snapshots_of(&view, id).expect("asked");
        let drawn = snapshots.get(id).copied().unwrap_or(0);
        assert_eq!(
            kept.len() as u64,
            drawn,
            "{id}: every version kept is found"
        );
        assert!(
            counter.total() <= 1 + 3 * drawn,
            "{id}: its {drawn} kept versions read {}",
            counter.total()
        );
        assert_eq!(
            counter.get(ReadKind::RecordsOfType) + counter.get(ReadKind::LinksOfType),
            0,
            "{id}"
        );
        most[1] = (
            most[1].0.max(counter.total()),
            most[1].1 + usize::from(drawn > 0),
        );

        // How built a component is: three kinds of link into it once each, then for each such link whether its
        // far end is withdrawn and that record.
        if node["node_type"] == "Component" {
            let counter = ReadCounter::new();
            let view = open.design().view().with_counter(counter.clone());
            kinds::artifact::component_build(&open.views().of(&view), &view, id).expect("asked");
            let drawn = evidence.get(id).copied().unwrap_or(0);
            assert!(
                counter.total() <= 3 + 2 * drawn,
                "{id}: its {drawn} links of evidence read {}",
                counter.total()
            );
            assert_eq!(
                counter.get(ReadKind::RecordsOfType) + counter.get(ReadKind::LinksOfType),
                0,
                "{id}"
            );
            most[2] = (
                most[2].0.max(counter.total()),
                most[2].1 + usize::from(drawn > 0),
            );
        }
    }
    most
}

/// Interface 13, section 8: a question `checks` asks of a kind stays within a number of reads set for it. The
/// numbers, set with build 5, step 11: a reference's target, one read; a record's kept earlier versions, one read
/// and three for each version kept; how built a component is, three reads and two for each capability, file or
/// check linked to it. None reads a whole type, and none reads more because the design holds more.
#[test]
fn a_question_the_checks_ask_of_a_kind_stays_within_the_reads_set_for_it() {
    let (stamp, small_doc, small_count) = document(1_000);
    let (_, large_doc, large_count) = document(10_000);
    let small = questions_asked(&imported(&stamp, &small_doc), &small_doc);
    let large = questions_asked(&imported(&stamp, &large_doc), &large_doc);
    println!("records: {small_count} and {large_count}");
    for (name, (s, l)) in [
        "a reference's target",
        "a record's kept earlier versions",
        "how built a component is",
    ]
    .iter()
    .zip(small.iter().zip(&large))
    {
        println!(
            "{name:<36} most read for one record: {} and {}; records with something to read: {} and {}",
            s.0, l.0, s.1, l.1
        );
        assert!(
            s.1 > 0 && l.1 > s.1,
            "{name}: the designs give it something to read"
        );
        assert_eq!(
            s.0, l.0,
            "{name}: the most read for one record, at both sizes"
        );
    }
}
