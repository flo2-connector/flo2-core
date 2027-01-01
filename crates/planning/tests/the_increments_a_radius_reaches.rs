//! Which open increments a walk's radius reaches, on stand-ins: the reading behind the field `increments_reached`
//! of `propagate_from`'s reply (interface 18, section 2; interface 10, section 11; detailed design 7, "The open
//! increments a change's radius reaches").
//!
//! The reading is made from the increments' side: for each open increment the ids that touch it are read from the
//! increment, by the table of chains a write's reading (`touched`) is driven from, and set against the ids of the
//! radius. Since 2026-12-17 those ids are `views`' to keep: the reading asks the kept results for them, which read
//! an increment's plan the first time it is asked about and hold it. Nothing is asked of the radius's records. The
//! tests here hold that the reading names exactly what `touched` names: for any ids, the ids no record holds among
//! them, and over whole walks at each depth from 0 to the default, on generated designs whose links have ends no
//! record holds.
//!
//! The stand-ins count each ask, so what the reading reads is held ask by ask: the first time, the plans of the
//! open increments whose own record the radius does not hold, and nothing of the radius; and asked again of the
//! same kept results, the index and nothing else.

#[path = "shared/as_it_runs.rs"]
mod as_it_runs;
use std::collections::BTreeSet;

use checks::ChecksError;
use checks::plans::IncrementsReached;
use checks::plans::Open;
use checks::reports::propagate::{
    BlastRadius, DEFAULT_DEPTH, ImpactDirection, ImpactedNode, propagate_from,
};
use checks::reports::reasoning::OfAChange;
use graph::stand_in::StandInReader;
use graph::{Properties, ReadKind, Value, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

use planning::increment::touched;

use as_it_runs::{current, increments_reached};

fn with(design: StandInReader, record_type: &str, id: &str) -> StandInReader {
    design.with_record(record_type, id, props! {"name" => id})
}

fn epoch(design: StandInReader, id: &str, status: Option<&str>) -> StandInReader {
    let mut properties = props! {"name" => id};
    if let Some(status) = status {
        properties.insert("status".into(), Value::from(status));
    }
    design.with_record(record::DESIGN_EPOCH, id, properties)
}

fn linked(design: StandInReader, link_type: &str, from: &str, to: &str) -> StandInReader {
    design.with_link(link_type, from, to, Properties::new())
}

/// The kept results over `design`, holding nothing yet, with the table of chains as `kinds` hands it to `views`.
fn kept_of(design: &StandInReader) -> StandInKept<'_> {
    StandInKept::over(design).with_chains(kinds::common::definitions::chains_definition())
}

/// The walk `propagate_from` makes from `seeds`, held to `depth` links.
fn walked(design: &StandInReader, seeds: &[&str], depth: usize) -> BlastRadius {
    let seeds: Vec<String> = seeds.iter().map(|s| s.to_string()).collect();
    let kept =
        StandInKept::over(design).with_network(kinds::common::definitions::network_definition());
    propagate_from(design, &kept, "a-design", &seeds, depth).unwrap()
}

/// The reading of a walk from `seeds`, held to `depth` links.
fn read(design: &StandInReader, seeds: &[&str], depth: usize) -> Option<IncrementsReached> {
    increments_reached(design, &kept_of(design), &walked(design, seeds, depth)).unwrap()
}

/// The ids of the increments a walk from `seeds` reaches, held to `depth` links.
fn reaches(design: &StandInReader, seeds: &[&str], depth: usize) -> Vec<String> {
    read(design, seeds, depth)
        .expect("the design holds an open increment")
        .reached
        .into_iter()
        .map(|o| o.epoch_id)
        .collect()
}

/// What the reading asked of the design the first time, with nothing kept: every ask, and those of them for the
/// links into an id, but for the one ask of each open increment that says whether it was withdrawn. It asks for the
/// links out of none: nothing is asked of a record of the radius. And asked again of the same kept results, it
/// answers the same and asks the index and nothing else: a plan is read once.
fn asks_of(design: &StandInReader, radius: &BlastRadius) -> (u64, u64) {
    let kept = kept_of(design);
    let open = current(design, None, None).unwrap().open.len() as u64;
    let (all, into, out) = (
        design.counter().total(),
        design.counter().get(ReadKind::LinksIn),
        design.counter().get(ReadKind::LinksOut),
    );
    let first = increments_reached(design, &kept, radius).unwrap();
    let asked = (
        design.counter().total() - all - open,
        design.counter().get(ReadKind::LinksIn) - into - open,
    );
    let again = increments_reached(design, &kept, radius).unwrap();
    assert_eq!(again, first, "asked again, the answer is the same");
    assert_eq!(
        design.counter().total() - all - open - asked.0,
        1 + open,
        "asked again, the index is asked, and whether each increment it finds was withdrawn, and no plan is read a \
         second time"
    );
    assert_eq!(
        design.counter().get(ReadKind::LinksOut),
        out,
        "the reading asked for the links out of a record"
    );
    asked
}

/// Two open increments, an epoch that arrived and a release:
///
/// - `epoch:now` holds the requirement `req:kept` and the capability `cap:stores`. `cap:keeps` satisfies the
///   requirement; the file `art:keeps` realizes that capability and the check `ver:keeps` verifies it; the file
///   `art:stores` realizes `cap:stores`;
/// - `epoch:next` holds the question `q:which`, the requirement `req:far-3` and the capability `cap:far`;
/// - `req:far-1` depends on `req:far-2`, which depends on `req:far-3`: a chain that ends at a scheduled record;
/// - `cmp:near` depends on the file `art:far`, which realizes `cap:far`: a chain that ends at a file that delivers a
///   scheduled capability;
/// - `req:old` is scheduled for `epoch:done`, which arrived, and `req:shipped` for the release `rel:one`;
/// - the recorded change `chg:one` is drawn CHANGED to `q:which`;
/// - `req:nothing` is tied to nothing.
fn built() -> StandInReader {
    let mut design = StandInReader::new();
    design = epoch(design, "epoch:now", Some("planned"));
    design = epoch(design, "epoch:next", Some("planned"));
    design = epoch(design, "epoch:done", Some("arrived"));
    for (record_type, id) in [
        (record::RELEASE, "rel:one"),
        (record::REQUIREMENT, "req:kept"),
        (record::CAPABILITY, "cap:keeps"),
        (record::ARTIFACT, "art:keeps"),
        (record::VERIFICATION, "ver:keeps"),
        (record::CAPABILITY, "cap:stores"),
        (record::ARTIFACT, "art:stores"),
        (record::QUESTION, "q:which"),
        (record::REQUIREMENT, "req:far-1"),
        (record::REQUIREMENT, "req:far-2"),
        (record::REQUIREMENT, "req:far-3"),
        (record::COMPONENT, "cmp:near"),
        (record::ARTIFACT, "art:far"),
        (record::CAPABILITY, "cap:far"),
        (record::REQUIREMENT, "req:old"),
        (record::REQUIREMENT, "req:shipped"),
        (record::CHANGE_EVENT, "chg:one"),
        (record::REQUIREMENT, "req:nothing"),
    ] {
        design = with(design, record_type, id);
    }
    for (link_type, from, to) in [
        (link::SCHEDULED_FOR, "req:kept", "epoch:now"),
        (link::SCHEDULED_FOR, "cap:stores", "epoch:now"),
        (link::SATISFIES, "cap:keeps", "req:kept"),
        (link::REALIZES, "art:keeps", "cap:keeps"),
        (link::VERIFIES, "ver:keeps", "cap:keeps"),
        (link::REALIZES, "art:stores", "cap:stores"),
        (link::SCHEDULED_FOR, "q:which", "epoch:next"),
        (link::SCHEDULED_FOR, "req:far-3", "epoch:next"),
        (link::SCHEDULED_FOR, "cap:far", "epoch:next"),
        (link::DEPENDS_ON, "req:far-1", "req:far-2"),
        (link::DEPENDS_ON, "req:far-2", "req:far-3"),
        (link::DEPENDS_ON, "cmp:near", "art:far"),
        (link::REALIZES, "art:far", "cap:far"),
        (link::SCHEDULED_FOR, "req:old", "epoch:done"),
        (link::SCHEDULED_FOR, "req:shipped", "rel:one"),
        (link::CHANGED, "chg:one", "q:which"),
    ] {
        design = linked(design, link_type, from, to);
    }
    design
}

// =================================================================================================================
// The cases
// =================================================================================================================

#[test]
fn a_design_with_no_open_increment_answers_nothing_and_is_asked_once_of_the_index() {
    // No epoch at all; then epochs that arrived, were closed, or state no status, which reads as arrived.
    let none = with(StandInReader::new(), record::REQUIREMENT, "req:a");
    let mut closed = with(StandInReader::new(), record::REQUIREMENT, "req:a");
    closed = epoch(closed, "epoch:done", Some("arrived"));
    closed = epoch(closed, "epoch:put-off", Some("deferred"));
    closed = epoch(closed, "epoch:unstated", None);
    for scheduled in ["epoch:done", "epoch:put-off", "epoch:unstated"] {
        closed = linked(closed, link::SCHEDULED_FOR, "req:a", scheduled);
    }
    for design in [none, closed] {
        let radius = walked(&design, &["req:a"], DEFAULT_DEPTH);
        // The walk asks the index too, for this design's pins of others.
        let before = design.counter().total();
        let index_before = design.counter().get(ReadKind::RecordsByProperty);
        assert_eq!(
            increments_reached(&design, &kept_of(&design), &radius).unwrap(),
            None
        );
        assert_eq!(
            design.counter().total() - before,
            1,
            "one ask, which finds nothing"
        );
        assert_eq!(
            design.counter().get(ReadKind::RecordsByProperty) - index_before,
            1
        );
    }
}

#[test]
fn a_radius_reaches_an_increment_by_its_record_what_is_scheduled_for_it_and_what_delivers_that() {
    let design = built();
    for (seeds, depth, reached) in [
        // A seed scheduled for an increment, whose own record is one link out; and with no link walked.
        (&["req:kept"][..], DEFAULT_DEPTH, &["epoch:now"][..]),
        (&["req:kept"], 0, &["epoch:now"]),
        // An increment's own record as the seed.
        (&["epoch:next"], 0, &["epoch:next"]),
        // What delivers a scheduled item, with no link walked: a capability that satisfies a scheduled requirement,
        // a file that realizes that capability, a check that verifies it, and a file of a scheduled capability.
        (&["cap:keeps"], 0, &["epoch:now"]),
        (&["art:keeps"], 0, &["epoch:now"]),
        (&["ver:keeps"], 0, &["epoch:now"]),
        (&["art:stores"], 0, &["epoch:now"]),
        // The same at each depth short of the increment's own record, and past it.
        (&["art:keeps"], 1, &["epoch:now"]),
        (&["art:keeps"], 2, &["epoch:now"]),
        (&["art:keeps"], 3, &["epoch:now"]),
        (&["art:keeps"], DEFAULT_DEPTH, &["epoch:now"]),
        // Two increments, in order of id whatever the order of the seeds.
        (
            &["q:which", "req:kept"],
            DEFAULT_DEPTH,
            &["epoch:next", "epoch:now"],
        ),
        (&["req:kept", "q:which"], 0, &["epoch:next", "epoch:now"]),
        // None: a record tied to nothing, one scheduled for an epoch that arrived, and one for a release.
        (&["req:nothing"], DEFAULT_DEPTH, &[]),
        (&["req:old"], DEFAULT_DEPTH, &[]),
        (&["req:shipped"], DEFAULT_DEPTH, &[]),
        (&["req:old", "req:shipped", "req:nothing"], 0, &[]),
        // A seed no record holds is no record of the radius.
        (&["req:nobody-wrote"], DEFAULT_DEPTH, &[]),
        (&["req:nobody-wrote", "req:kept"], 0, &["epoch:now"]),
        // A change event in the radius is read as any record: what it is drawn CHANGED to is not in the radius.
        (&["chg:one"], DEFAULT_DEPTH, &[]),
        (&["chg:one", "req:nothing"], 0, &[]),
    ] {
        assert_eq!(
            reaches(&design, seeds, depth),
            reached,
            "{seeds:?} to {depth}"
        );
    }
}

#[test]
fn the_radius_is_counted_whole_each_record_once() {
    let design = built();
    // The seed alone; the seed and what the walk reached; a seed given twice; and a seed no record holds, which is
    // not counted.
    for (seeds, depth, records) in [
        (&["req:nothing"][..], DEFAULT_DEPTH, 1),
        (&["req:far-1"], 0, 1),
        (&["req:far-1"], 1, 2),
        (&["req:far-1"], 2, 3),
        (&["req:far-1", "req:far-1"], 2, 3),
        (&["req:nobody-wrote"], DEFAULT_DEPTH, 0),
        (&["req:nobody-wrote", "req:far-1"], 1, 2),
    ] {
        let radius = walked(&design, seeds, depth);
        let known = radius
            .seeds
            .iter()
            .filter(|s| !radius.unknown_seeds.contains(s))
            .collect::<BTreeSet<_>>()
            .len();
        let field = increments_reached(&design, &kept_of(&design), &radius)
            .unwrap()
            .unwrap();
        assert_eq!(field.records_in_radius, records, "{seeds:?} to {depth}");
        assert_eq!(field.records_in_radius, known + radius.impacted.len());
    }
}

// =================================================================================================================
// The depth a walk was held to
// =================================================================================================================

#[test]
fn a_record_at_the_last_depth_names_an_increment_whose_own_record_the_walk_did_not_reach() {
    let design = built();
    // The chain is walked two links, to the requirement scheduled for the increment: the increment's own record is
    // one link past it, and the walk says one record lies beyond the depth.
    let radius = walked(&design, &["req:far-1"], 2);
    let ids: Vec<&str> = radius.impacted.iter().map(|n| n.node_id.as_str()).collect();
    assert_eq!(ids, ["req:far-2", "req:far-3"]);
    assert_eq!(radius.truncated_beyond_depth, 1);
    assert_eq!(reaches(&design, &["req:far-1"], 2), ["epoch:next"]);
    // One link short of that requirement nothing in the radius touches an increment.
    assert_eq!(reaches(&design, &["req:far-1"], 1), [""; 0]);
    // One link further the increment's own record is in the radius.
    let radius = walked(&design, &["req:far-1"], 3);
    assert!(radius.impacted.iter().any(|n| n.node_id == "epoch:next"));
    assert_eq!(reaches(&design, &["req:far-1"], 3), ["epoch:next"]);
}

#[test]
fn a_file_at_the_last_depth_that_realizes_a_scheduled_function_names_its_increment() {
    let design = built();
    // The walk is held to one link and ends at the file: neither the capability the file realizes nor the increment
    // the capability is scheduled for is in the radius.
    let radius = walked(&design, &["cmp:near"], 1);
    let ids: Vec<&str> = radius.impacted.iter().map(|n| n.node_id.as_str()).collect();
    assert_eq!(ids, ["art:far"]);
    assert_eq!(reaches(&design, &["cmp:near"], 1), ["epoch:next"]);
    // With no link walked the seed is at the last depth, and it delivers nothing.
    assert_eq!(reaches(&design, &["cmp:near"], 0), [""; 0]);
    // The file itself as a seed, with no link walked and with one.
    assert_eq!(reaches(&design, &["art:far"], 0), ["epoch:next"]);
    assert_eq!(reaches(&design, &["art:far"], 1), ["epoch:next"]);
}

// =================================================================================================================
// What is read
// =================================================================================================================

#[test]
fn the_plans_of_the_increments_still_to_find_are_read_once_and_no_record_of_the_radius() {
    let design = built();
    // What each plan costs, read to its end: `epoch:next` holds three scheduled items and nothing satisfies one,
    // 1 + 3 * 3; `epoch:now` holds two and one capability satisfies one of them, 1 + 3 * 2 + 2 * 1. The ask of the
    // index for the open increments is one more, on every call. A plan is read whole the first time its increment
    // is asked about, whether the radius touches it or not, and is then kept (`asks_of` holds that the second call
    // reads none).
    let (next, now) = (10, 9);
    // Two links down the chain, to the requirement scheduled for `epoch:next`: neither increment's own record is in
    // the radius, and both plans are read.
    let radius = walked(&design, &["req:far-1"], 2);
    assert_eq!(reaches(&design, &["req:far-1"], 2), ["epoch:next"]);
    assert_eq!(asks_of(&design, &radius), (1 + next + now, next + now));
    // One link down: the radius touches neither, and both plans are read.
    let radius = walked(&design, &["req:far-1"], 1);
    assert_eq!(asks_of(&design, &radius), (1 + next + now, next + now));
    // A file as the one seed, no link walked: both plans, `epoch:now`'s with the file in it.
    let radius = walked(&design, &["art:keeps"], 0);
    assert_eq!(reaches(&design, &["art:keeps"], 0), ["epoch:now"]);
    assert_eq!(asks_of(&design, &radius), (1 + next + now, next + now));
    // A walk that ends before the depth it was given, and holds `epoch:now`'s own record: that increment costs
    // nothing, and the plan of the one not reached is read all the same.
    let radius = walked(&design, &["req:kept"], DEFAULT_DEPTH);
    assert!(radius.impacted.iter().all(|n| n.distance < DEFAULT_DEPTH));
    assert_eq!(
        reaches(&design, &["req:kept"], DEFAULT_DEPTH),
        ["epoch:now"]
    );
    assert_eq!(asks_of(&design, &radius), (1 + next, next));
    // Every open increment found by its own record: nothing is read, whatever else the radius holds.
    let radius = walked(&design, &["epoch:next", "epoch:now"], 0);
    assert_eq!(asks_of(&design, &radius), (1, 0));
    let radius = walked(&design, &["req:kept", "q:which"], 1);
    for own in ["epoch:next", "epoch:now"] {
        assert!(radius.impacted.iter().any(|n| n.node_id == own), "{own}");
    }
    assert_eq!(asks_of(&design, &radius), (1, 0));
    // One found by its own record and one not: the plan of the one still to find, and nothing for the other.
    let radius = walked(&design, &["req:kept"], 1);
    let ids: BTreeSet<&str> = radius.impacted.iter().map(|n| n.node_id.as_str()).collect();
    assert_eq!(ids, BTreeSet::from(["cap:keeps", "epoch:now"]));
    assert_eq!(asks_of(&design, &radius), (1 + next, next));
}

/// A walk's answer made by hand: these seeds, and these records reached, each at a distance.
fn radius_of(seeds: &[&str], reached: &[(String, usize)], max_depth: usize) -> BlastRadius {
    BlastRadius {
        seeds: seeds.iter().map(|s| s.to_string()).collect(),
        unknown_seeds: Vec::new(),
        unlinked_seeds: Vec::new(),
        impacted: reached
            .iter()
            .map(|(id, distance)| ImpactedNode {
                node_id: id.clone(),
                node_type: record::REQUIREMENT.to_string(),
                distance: *distance,
                direction: ImpactDirection::Lateral,
                via: Vec::new(),
                crosses_risk_edge: false,
                crosses_published_boundary: false,
                centrality: 0.0,
                design: None,
            })
            .collect(),
        max_depth,
        truncated_beyond_depth: 0,
        boundary_crossings: Vec::new(),
        design: "a-design".into(),
        interfaces_reached: Vec::new(),
        continue_in: Vec::new(),
        reasoning: OfAChange::default(),
        redo_list: None,
    }
}

#[test]
fn a_radius_of_any_size_is_read_whole_and_costs_what_a_small_one_costs() {
    let design = built();
    let named = |radius: &BlastRadius| -> Vec<String> {
        increments_reached(&design, &kept_of(&design), radius)
            .unwrap()
            .unwrap()
            .reached
            .into_iter()
            .map(|o| o.epoch_id)
            .collect()
    };
    let many = |n: usize| -> Vec<(String, usize)> {
        let mut reached: Vec<(String, usize)> =
            (0..n - 1).map(|i| (format!("req:row-{i:05}"), 2)).collect();
        // One of them is scheduled for an open increment, and a nearer record is an open increment's own.
        reached.push(("req:far-3".to_string(), 2));
        reached.push(("epoch:now".to_string(), 1));
        reached
    };
    // 10,000 records at the depth the walk was held to, and 10,001: the size at which the reading of the last depth
    // stopped reading. Both name both increments, and each costs what the same radius costs without its rows: the
    // index, and the plan of `epoch:next`, whose own record the radius does not hold, 10. `epoch:now`'s own record
    // is in the radius, and nothing is read for it.
    for at_the_depth in [graph::LIST_LIMIT, graph::LIST_LIMIT + 1] {
        let radius = radius_of(&["req:nothing"], &many(at_the_depth), 2);
        let field = increments_reached(&design, &kept_of(&design), &radius)
            .unwrap()
            .unwrap();
        assert_eq!(field.records_in_radius, at_the_depth + 2);
        assert_eq!(
            named(&radius),
            ["epoch:next", "epoch:now"],
            "{at_the_depth}"
        );
        assert_eq!(asks_of(&design, &radius), (1 + 10, 10), "{at_the_depth}");
    }
    let small = radius_of(
        &["req:nothing"],
        &[("req:far-3".to_string(), 2), ("epoch:now".to_string(), 1)],
        2,
    );
    assert_eq!(named(&small), ["epoch:next", "epoch:now"]);
    assert_eq!(asks_of(&design, &small), (1 + 10, 10));
    // As many again nearer than the depth, and no increment's own record: both plans, 10 and 9, as for the same
    // radius of two records.
    let mut nearer: Vec<(String, usize)> = (0..graph::LIST_LIMIT + 1)
        .map(|i| (format!("req:row-{i:05}"), 1))
        .collect();
    nearer.push(("req:far-3".to_string(), 2));
    let radius = radius_of(&["req:nothing"], &nearer, 2);
    assert_eq!(named(&radius), ["epoch:next"]);
    assert_eq!(asks_of(&design, &radius), (1 + 10 + 9, 10 + 9));
    // With every open increment's own record in it, the index alone.
    let mut found = many(graph::LIST_LIMIT + 1);
    found.push(("epoch:next".to_string(), 1));
    let radius = radius_of(&["req:nothing"], &found, 2);
    assert_eq!(named(&radius), ["epoch:next", "epoch:now"]);
    assert_eq!(asks_of(&design, &radius), (1, 0));
}

/// The asks, counted, for the cases the cost is said in (detailed design 7, "What it reads"): with s ids scheduled
/// for an increment and c ids that satisfy one of those, an increment whose own record the radius does not hold
/// costs 1 + 3s + 2c the first time it is asked about, whether the radius reaches it or not, and nothing after;
/// and one whose own record is in the radius costs nothing.
#[test]
fn the_asks_are_the_plans_of_the_increments_not_reached_whatever_the_radius_holds() {
    // The shape of the timing design's two: an increment with one scheduled requirement that `c` capabilities
    // satisfy, beside one that nothing is scheduled for.
    for c in [0, 1, 3] {
        let mut design = epoch(StandInReader::new(), "epoch:holds-one", Some("planned"));
        design = epoch(design, "epoch:holds-none", Some("planned"));
        design = with(design, record::REQUIREMENT, "req:one");
        design = with(design, record::REQUIREMENT, "req:apart");
        design = linked(design, link::SCHEDULED_FOR, "req:one", "epoch:holds-one");
        for n in 0..c {
            let id = format!("cap:{n}");
            design = with(design, record::CAPABILITY, &id);
            design = linked(design, link::SATISFIES, &id, "req:one");
        }
        // The first one's own record in the radius: the index, and one ask that finds nothing for the other.
        let radius = radius_of(&["epoch:holds-one"], &[], 0);
        assert_eq!(asks_of(&design, &radius), (2, 1), "{c}");
        // Its requirement and not its record: its plan, 1 + 3 * 1 + 2c, and the one ask for the other.
        let radius = radius_of(&["req:one"], &[], 0);
        assert_eq!(asks_of(&design, &radius), (6 + 2 * c, 5 + 2 * c), "{c}");
        let field = increments_reached(&design, &kept_of(&design), &radius)
            .unwrap()
            .unwrap();
        assert_eq!(field.reached.len(), 1, "{c}: {field:?}");
        // Neither: the same asks, 1 + 3 * 1 + 2c among them.
        let radius = radius_of(&["req:apart"], &[], 0);
        assert_eq!(asks_of(&design, &radius), (6 + 2 * c, 5 + 2 * c), "{c}");
        let field = increments_reached(&design, &kept_of(&design), &radius)
            .unwrap()
            .unwrap();
        assert!(field.reached.is_empty(), "{c}: {field:?}");
    }
    // Five open increments of 40 scheduled requirements each and a radius that reaches none: 121 asks for each
    // when nothing satisfies a requirement, and 201 when one capability satisfies each. The same for a radius of
    // one record and for one of 10,000.
    for (satisfied, each) in [(false, 121), (true, 201)] {
        let mut design = with(StandInReader::new(), record::REQUIREMENT, "req:apart");
        for e in 0..5 {
            let increment = format!("epoch:{e}");
            design = epoch(design, &increment, Some("planned"));
            for n in 0..40 {
                let item = format!("req:{e}-{n:02}");
                design = with(design, record::REQUIREMENT, &item);
                design = linked(design, link::SCHEDULED_FOR, &item, &increment);
                if satisfied {
                    let by = format!("cap:{e}-{n:02}");
                    design = with(design, record::CAPABILITY, &by);
                    design = linked(design, link::SATISFIES, &by, &item);
                }
            }
        }
        let rows: Vec<(String, usize)> = (0..graph::LIST_LIMIT)
            .map(|i| (format!("req:row-{i:05}"), 1))
            .collect();
        for radius in [
            radius_of(&["req:apart"], &[], DEFAULT_DEPTH),
            radius_of(&["req:apart"], &rows, DEFAULT_DEPTH),
        ] {
            assert_eq!(
                asks_of(&design, &radius),
                (1 + 5 * each, 5 * each),
                "satisfied: {satisfied}, {} records reached",
                radius.impacted.len()
            );
        }
    }
}

#[test]
fn an_increment_is_named_with_its_name_cut_as_the_current_increments_reading_cuts_it() {
    let long = "An increment whose name runs well past the seventy-six characters a list of increments shows of it";
    let mut design = StandInReader::new().with_record(
        record::DESIGN_EPOCH,
        "epoch:long",
        props! {"name" => long, "status" => "planned"},
    );
    design = with(design, record::REQUIREMENT, "req:a");
    design = linked(design, link::SCHEDULED_FOR, "req:a", "epoch:long");
    let field = read(&design, &["req:a"], 0).unwrap();
    assert_eq!(field.reached, current(&design, None, None).unwrap().open);
    assert!(field.reached[0].name_cut);
    assert_ne!(field.reached[0].name, long);
}

#[test]
fn a_read_that_fails_fails_the_reading() {
    let radius = walked(&built(), &["req:far-1"], 2);
    for (read, of) in [
        (ReadKind::RecordsByProperty, record::DESIGN_EPOCH),
        (ReadKind::LinksIn, link::SCHEDULED_FOR),
    ] {
        let design = built().failing(read, Some(of), "the disk is gone");
        let told = increments_reached(&design, &kept_of(&design), &radius);
        assert!(matches!(told, Err(ChecksError::Storage(_))), "{told:?}");
    }
}

// =================================================================================================================
// The increments' side names what `touched` names
// =================================================================================================================

/// Numbers that look random and are the same on every run: a generator of 64 bits (xorshift), from a seed.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }
}

/// The record types a generated design holds, each with the prefix of its ids. Open increments, an epoch that
/// arrived and a release are made beside them.
const TYPES: [(&str, &str); 8] = [
    (record::REQUIREMENT, "req"),
    (record::CAPABILITY, "cap"),
    (record::ARTIFACT, "art"),
    (record::VERIFICATION, "ver"),
    (record::QUESTION, "q"),
    (record::DECISION, "dec"),
    (record::COMPONENT, "cmp"),
    (record::CHANGE_EVENT, "chg"),
];

/// The link types drawn between any two records of a generated design. The four the reading follows are each given
/// more than once, so that they are drawn more often; the rest are links the walk crosses, each of its pruning rules'
/// links among them, and two it does not cross.
const BETWEEN: [&str; 17] = [
    link::SATISFIES,
    link::SATISFIES,
    link::REALIZES,
    link::REALIZES,
    link::VERIFIES,
    link::VERIFIES,
    link::DEPENDS_ON,
    link::DEPENDS_ON,
    link::DECOMPOSES,
    link::GOVERNED_BY,
    link::PREMISE_OF,
    link::CONCLUDES,
    link::CONTRADICTS,
    link::CONSTRAINS,
    link::BLOCKS,
    link::CHANGED,
    link::CONTAINS,
];

/// A generated design.
struct Generated {
    /// The design, with its links that have an end no record holds.
    design: StandInReader,
    /// The same design less those links: every link ends at records the design holds, as a store's links do.
    ends_held: StandInReader,
    /// The ids of its records, the epochs and the release last.
    ids: Vec<String>,
    /// The ids no record holds that a link of it names.
    nobody: Vec<String>,
    /// How many open increments it holds.
    epochs: usize,
}

/// A design made from `numbers`, and from `loose` its links that have an end no record holds. Those are drawn from
/// numbers of their own, so that the design less them is the design `numbers` alone gives.
fn generated(numbers: &mut Numbers, loose: &mut Numbers) -> Generated {
    let mut records: Vec<(&str, String, Option<&str>)> = Vec::new();
    let mut links: Vec<(&str, String, String)> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    let mut epochs: Vec<String> = Vec::new();
    for n in 0..2 + numbers.below(3) {
        let id = format!("epoch:open-{n}");
        records.push((record::DESIGN_EPOCH, id.clone(), Some("planned")));
        epochs.push(id);
    }
    records.push((
        record::DESIGN_EPOCH,
        "epoch:arrived".to_string(),
        Some("arrived"),
    ));
    records.push((record::RELEASE, "rel:one".to_string(), None));
    let scheduled_for: Vec<String> = epochs
        .iter()
        .cloned()
        .chain(["epoch:arrived".to_string(), "rel:one".to_string()])
        .collect();
    for n in 0..24 + numbers.below(24) {
        let (record_type, prefix) = TYPES[numbers.below(TYPES.len())];
        let id = format!("{prefix}:{n}");
        records.push((record_type, id.clone(), None));
        ids.push(id);
    }
    // Few links for the records there are, so that a walk of one link, of two and of five end in different places.
    for _ in 0..ids.len() + numbers.below(ids.len() / 2) {
        let from = &ids[numbers.below(ids.len())];
        if numbers.below(6) == 0 {
            let to = &scheduled_for[numbers.below(scheduled_for.len())];
            links.push((link::SCHEDULED_FOR, from.clone(), to.clone()));
        } else {
            let to = &ids[numbers.below(ids.len())];
            if from != to {
                links.push((
                    BETWEEN[numbers.below(BETWEEN.len())],
                    from.clone(),
                    to.clone(),
                ));
            }
        }
    }
    // And now and then a link from one epoch to another, as the line is drawn.
    if numbers.below(2) == 0 {
        links.push((link::PRECEDES, epochs[0].clone(), epochs[1].clone()));
    }
    // The links with an end no record holds: an id nobody holds that is scheduled, so that a chain's last link
    // starts at it; a record that satisfies, realizes or verifies such an id, so that a chain passes through it;
    // and such an id that delivers a record.
    let nobody: Vec<String> = (0..4).map(|n| format!("nobody:{n}")).collect();
    let delivers = [link::SATISFIES, link::REALIZES, link::VERIFIES];
    let mut loose_links: Vec<(&str, String, String)> = Vec::new();
    for _ in 0..6 + loose.below(6) {
        let stranger = nobody[loose.below(nobody.len())].clone();
        let held = ids[loose.below(ids.len())].clone();
        loose_links.push(match loose.below(5) {
            0 | 1 => (
                link::SCHEDULED_FOR,
                stranger,
                scheduled_for[loose.below(scheduled_for.len())].clone(),
            ),
            2 | 3 => (delivers[loose.below(delivers.len())], held, stranger),
            _ => (delivers[loose.below(delivers.len())], stranger, held),
        });
    }
    let made = |with_loose: bool| -> StandInReader {
        let mut design = StandInReader::new();
        for (record_type, id, status) in &records {
            design = match status {
                Some(_) => epoch(design, id, *status),
                None => with(design, record_type, id),
            };
        }
        for (link_type, from, to) in links
            .iter()
            .chain(loose_links.iter().filter(|_| with_loose))
        {
            design = linked(design, link_type, from, to);
        }
        design
    };
    let (design, ends_held) = (made(true), made(false));
    let epochs = epochs.len();
    ids.extend(scheduled_for);
    Generated {
        design,
        ends_held,
        ids,
        nobody,
        epochs,
    }
}

/// The ids of a walk's radius: each seed a record holds and each record reached.
fn whole_radius(radius: &BlastRadius) -> BTreeSet<String> {
    radius
        .seeds
        .iter()
        .filter(|s| !radius.unknown_seeds.contains(s))
        .cloned()
        .chain(radius.impacted.iter().map(|n| n.node_id.clone()))
        .collect()
}

/// The 4,320 walks: on 240 generated designs, from three sets of seeds each and at each depth from 0 to the
/// default, the reading names exactly the increments `touched` names when it is asked of every record of the
/// radius. The designs hold links with an end no record holds, which the walk passes over and both readings follow:
/// a reading that leaned on a link ending at records, as the one this replaces did, fails here.
#[test]
fn the_increments_side_names_exactly_what_touched_names_over_the_whole_radius() {
    let mut numbers = Numbers(0x2026_1216_0005_0001);
    let mut loose = Numbers(0x2026_1216_0006_0002);
    let (mut walks, mut named_some, mut not_by_its_own_record, mut left_unnamed) = (0, 0, 0, 0);
    let mut changed_by_a_loose_link = 0;
    for made in 0..240 {
        let Generated {
            design,
            ends_held,
            ids,
            epochs,
            ..
        } = generated(&mut numbers, &mut loose);
        let open: Vec<Open> = current(&design, None, None).unwrap().open;
        assert_eq!(open.len(), epochs);
        // One set of kept results for the design, as the program holds one for a view: each increment's ids are
        // read for the first walk that asks and are the ones every later walk is set against.
        let kept = kept_of(&design);
        for _ in 0..3 {
            // One seed or two, of the design's own records, an epoch or the release now and then among them; and
            // now and then one more that no record holds.
            let mut seeds: Vec<&str> = Vec::new();
            for _ in 0..1 + numbers.below(2) {
                seeds.push(ids[numbers.below(ids.len())].as_str());
            }
            if numbers.below(5) == 0 {
                seeds.push("req:nobody-wrote");
            }
            for depth in 0..=DEFAULT_DEPTH {
                let radius = walked(&design, &seeds, depth);
                let field = increments_reached(&design, &kept, &radius)
                    .unwrap()
                    .unwrap();
                // The one reading, asked of every record of the radius.
                let whole = whole_radius(&radius);
                let by_the_whole = touched(&design, &whole, &BTreeSet::new(), &open).unwrap();
                let named: BTreeSet<String> =
                    field.reached.iter().map(|o| o.epoch_id.clone()).collect();
                assert_eq!(
                    named, by_the_whole,
                    "design {made}, seeds {seeds:?}, depth {depth}: the field (left) and the one reading over \
                     the whole radius (right)"
                );
                assert_eq!(field.records_in_radius, whole.len());
                walks += 1;
                if !named.is_empty() {
                    named_some += 1;
                }
                if named.iter().any(|id| !whole.contains(id)) {
                    not_by_its_own_record += 1;
                }
                if named.len() < open.len() {
                    left_unnamed += 1;
                }
                // Whether a link with an end no record holds changes what the radius touches.
                if by_the_whole != touched(&ends_held, &whole, &BTreeSet::new(), &open).unwrap() {
                    changed_by_a_loose_link += 1;
                }
            }
        }
    }
    // The designs are of the kind that tells: many walks name an increment, many name one whose own record is
    // not in the radius, many leave one unnamed, and on some a link with an end no record holds is what names it.
    println!(
        "  walks: {walks}; named an increment: {named_some}; named one whose own record is not in the radius: \
         {not_by_its_own_record}; left one unnamed: {left_unnamed}; named through a link with an end no record \
         holds: {changed_by_a_loose_link}"
    );
    assert_eq!(walks, 240 * 3 * (DEFAULT_DEPTH + 1));
    assert!(named_some > 400, "{named_some} of {walks} walks named one");
    assert!(
        not_by_its_own_record > 100,
        "{not_by_its_own_record} of {walks} walks named an increment whose own record was not in the radius"
    );
    assert!(left_unnamed > 400, "{left_unnamed} of {walks}");
    assert!(
        changed_by_a_loose_link > 100,
        "{changed_by_a_loose_link} of {walks} walks touched an increment through a link with an end no record holds"
    );
}

/// Forward equals back through the door `tools` uses: for any ids, the reading names what `touched` names for
/// them. The radius is made by hand, of one id for every id the design names and of sets drawn at random, the ids
/// no record holds among them, so nothing of a walk is in it.
#[test]
fn for_any_ids_the_reading_names_what_touched_names() {
    let mut numbers = Numbers(0x2026_1216_0006_0003);
    let mut loose = Numbers(0x2026_1216_0006_0004);
    let (mut radii, mut named_some, mut named_for_nobody) = (0, 0, 0);
    for made in 0..240 {
        let Generated {
            design,
            ids,
            nobody,
            ..
        } = generated(&mut numbers, &mut loose);
        let open: Vec<Open> = current(&design, None, None).unwrap().open;
        let kept = kept_of(&design);
        let every: Vec<&String> = ids.iter().chain(&nobody).collect();
        let mut sets: Vec<BTreeSet<String>> = every
            .iter()
            .map(|id| BTreeSet::from([(*id).clone()]))
            .collect();
        for _ in 0..8 {
            let mut set = BTreeSet::new();
            for _ in 0..2 + numbers.below(12) {
                set.insert(every[numbers.below(every.len())].clone());
            }
            sets.push(set);
        }
        for set in sets {
            let seeds: Vec<&str> = set.iter().map(String::as_str).collect();
            let radius = radius_of(&seeds, &[], 0);
            let field = increments_reached(&design, &kept, &radius)
                .unwrap()
                .unwrap();
            let named: BTreeSet<String> =
                field.reached.iter().map(|o| o.epoch_id.clone()).collect();
            assert_eq!(
                named,
                touched(&design, &set, &BTreeSet::new(), &open).unwrap(),
                "design {made}, ids {set:?}: the field (left) and the one reading of those ids (right)"
            );
            assert_eq!(field.records_in_radius, set.len());
            radii += 1;
            if !named.is_empty() {
                named_some += 1;
                if set.len() == 1 && set.iter().all(|id| nobody.contains(id)) {
                    named_for_nobody += 1;
                }
            }
        }
    }
    println!(
        "  radii: {radii}; named an increment: {named_some}; of one id no record holds, and named one: \
         {named_for_nobody}"
    );
    assert!(radii > 10_000, "{radii}");
    assert!(named_some > 1_000, "{named_some} of {radii}");
    assert!(named_for_nobody > 50, "{named_for_nobody}");
}
