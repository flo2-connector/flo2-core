//! Which open increments a walk's radius reaches, on stand-ins: the reading behind the field `increments_reached`
//! of `propagate_from`'s reply (interface 6, section 3; interface 10, section 11; detailed design 7, "The open
//! increments a change's radius reaches").
//!
//! The reading is worked out from the walk already made: an increment whose own record is in the radius is found
//! with no read, and only the records at the depth the walk was held to are read by the one reading of what touches
//! an increment. That rests on the walk's table of links, so the last test here holds it: on generated designs, at
//! each depth from 0 to the default, it names exactly the increments the one reading names when it is asked of every
//! record of the radius.
//!
//! The stand-in counts each ask, so what the reading reads is held ask by ask.

use std::collections::BTreeSet;

use checks::ChecksError;
use checks::reports::increment::{Open, current, touched};
use checks::reports::propagate::{
    BlastRadius, DEFAULT_DEPTH, ImpactDirection, ImpactedNode, IncrementsReached,
    increments_reached, propagate_from,
};
use graph::stand_in::StandInReader;
use graph::{Properties, ReadKind, Value, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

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

/// The walk `propagate_from` makes from `seeds`, held to `depth` links.
fn walked(design: &StandInReader, seeds: &[&str], depth: usize) -> BlastRadius {
    let seeds: Vec<String> = seeds.iter().map(|s| s.to_string()).collect();
    let kept =
        StandInKept::over(design).with_network(kinds::common::definitions::network_definition());
    propagate_from(design, &kept, "a-design", &seeds, depth).unwrap()
}

/// The reading of a walk from `seeds`, held to `depth` links.
fn read(design: &StandInReader, seeds: &[&str], depth: usize) -> Option<IncrementsReached> {
    increments_reached(design, &walked(design, seeds, depth)).unwrap()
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

/// What the reading asked of the design: every ask, and those of them for a record's links out.
fn asks_of(design: &StandInReader, radius: &BlastRadius) -> (u64, u64) {
    let (all, out) = (
        design.counter().total(),
        design.counter().get(ReadKind::LinksOut),
    );
    increments_reached(design, radius).unwrap();
    (
        design.counter().total() - all,
        design.counter().get(ReadKind::LinksOut) - out,
    )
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
        let before = design.counter().total();
        assert_eq!(increments_reached(&design, &radius).unwrap(), None);
        assert_eq!(
            design.counter().total() - before,
            1,
            "one ask, which finds nothing"
        );
        assert_eq!(design.counter().get(ReadKind::RecordsByProperty), 1);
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
        let field = increments_reached(&design, &radius).unwrap().unwrap();
        assert_eq!(field.records_in_radius, records, "{seeds:?} to {depth}");
        assert_eq!(field.records_in_radius, known + radius.impacted.len());
        assert_eq!(field.links_not_read, None);
    }
}

// =================================================================================================================
// The last depth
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

#[test]
fn only_the_records_at_the_last_depth_are_read_and_only_while_an_increment_is_to_be_found() {
    let design = built();
    // Two links down the chain: the one record at the last depth is read, its links of four types, and the two
    // records nearer than it are not. The ask of the index for the open increments is the fifth.
    let radius = walked(&design, &["req:far-1"], 2);
    assert_eq!(asks_of(&design, &radius), (5, 4));
    // One link down: the one record at the last depth, which touches nothing.
    let radius = walked(&design, &["req:far-1"], 1);
    assert_eq!(asks_of(&design, &radius), (5, 4));
    // No link walked: the seeds are the last depth. The file's four, two for its capability, and one for the
    // requirement that capability satisfies.
    let radius = walked(&design, &["art:keeps"], 0);
    assert_eq!(asks_of(&design, &radius), (8, 7));
    // A walk that ends before the depth it was given has no record at the last depth: the ask of the index is all,
    // though one open increment is not found.
    let radius = walked(&design, &["req:kept"], DEFAULT_DEPTH);
    assert!(radius.impacted.iter().all(|n| n.distance < DEFAULT_DEPTH));
    assert_eq!(
        reaches(&design, &["req:kept"], DEFAULT_DEPTH),
        ["epoch:now"]
    );
    assert_eq!(asks_of(&design, &radius), (1, 0));
    // Every open increment found by its own record: nothing is read, whatever is at the last depth.
    let radius = walked(&design, &["epoch:next", "epoch:now"], 0);
    assert_eq!(asks_of(&design, &radius), (1, 0));
    let radius = walked(&design, &["req:kept", "q:which"], 1);
    for own in ["epoch:next", "epoch:now"] {
        assert!(radius.impacted.iter().any(|n| n.node_id == own), "{own}");
    }
    assert_eq!(asks_of(&design, &radius), (1, 0));
    // One found by its own record and one not: the records at the last depth are read for the one still to find.
    let radius = walked(&design, &["req:kept"], 1);
    let ids: BTreeSet<&str> = radius.impacted.iter().map(|n| n.node_id.as_str()).collect();
    assert_eq!(ids, BTreeSet::from(["cap:keeps", "epoch:now"]));
    // The capability's four and one for the requirement it satisfies; the increment's own four.
    assert_eq!(asks_of(&design, &radius), (1 + 5 + 4, 9));
}

/// A walk's answer made by hand: these seeds, and these records reached, each at a distance.
fn radius_of(seeds: &[&str], reached: &[(String, usize)], max_depth: usize) -> BlastRadius {
    BlastRadius {
        seeds: seeds.iter().map(|s| s.to_string()).collect(),
        unknown_seeds: Vec::new(),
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
        redo_list: None,
    }
}

#[test]
fn more_records_at_the_last_depth_than_the_limit_are_not_read_and_the_answer_says_so() {
    let design = built();
    let many = |n: usize| -> Vec<(String, usize)> {
        let mut reached: Vec<(String, usize)> =
            (0..n - 1).map(|i| (format!("req:row-{i:05}"), 2)).collect();
        // One of them is scheduled for an open increment, and a nearer record is an open increment's own.
        reached.push(("req:far-3".to_string(), 2));
        reached.push(("epoch:now".to_string(), 1));
        reached
    };
    // At the limit the links are read, and the scheduled record names its increment.
    let radius = radius_of(&["req:nothing"], &many(graph::LIST_LIMIT), 2);
    let field = increments_reached(&design, &radius).unwrap().unwrap();
    assert_eq!(field.links_not_read, None);
    assert_eq!(field.records_in_radius, graph::LIST_LIMIT + 2);
    let named: Vec<&str> = field.reached.iter().map(|o| o.epoch_id.as_str()).collect();
    assert_eq!(named, ["epoch:next", "epoch:now"]);
    // One past it they are not: the increment whose own record is in the radius is named, the other is not, the
    // answer says how many records were at the last depth, and nothing but the index was asked.
    let radius = radius_of(&["req:nothing"], &many(graph::LIST_LIMIT + 1), 2);
    let field = increments_reached(&design, &radius).unwrap().unwrap();
    assert_eq!(field.links_not_read, Some(graph::LIST_LIMIT + 1));
    assert_eq!(field.records_in_radius, graph::LIST_LIMIT + 3);
    let named: Vec<&str> = field.reached.iter().map(|o| o.epoch_id.as_str()).collect();
    assert_eq!(named, ["epoch:now"]);
    assert_eq!(asks_of(&design, &radius), (1, 0));
    // The limit counts the records at the last depth, not the radius: as many again nearer than that are not
    // counted, and with every open increment found by its own record the limit is never met.
    let mut nearer: Vec<(String, usize)> = (0..graph::LIST_LIMIT + 1)
        .map(|i| (format!("req:row-{i:05}"), 1))
        .collect();
    nearer.push(("req:far-3".to_string(), 2));
    let field = increments_reached(&design, &radius_of(&["req:nothing"], &nearer, 2))
        .unwrap()
        .unwrap();
    assert_eq!(field.links_not_read, None);
    let named: Vec<&str> = field.reached.iter().map(|o| o.epoch_id.as_str()).collect();
    assert_eq!(named, ["epoch:next"]);
    let mut found = many(graph::LIST_LIMIT + 1);
    found.push(("epoch:next".to_string(), 1));
    let field = increments_reached(&design, &radius_of(&["req:nothing"], &found, 2))
        .unwrap()
        .unwrap();
    assert_eq!(field.links_not_read, None);
    assert_eq!(field.reached.len(), 2);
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
        (ReadKind::LinksOut, link::SCHEDULED_FOR),
    ] {
        let design = built().failing(read, Some(of), "the disk is gone");
        let told = increments_reached(&design, &radius);
        assert!(matches!(told, Err(ChecksError::Storage(_))), "{told:?}");
    }
}

// =================================================================================================================
// The last depth names what the whole radius names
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

/// A design made from `numbers`, with the ids of its records and how many open increments it holds. Every link
/// ends at records the design holds, as a store's links do.
fn generated(numbers: &mut Numbers) -> (StandInReader, Vec<String>, usize) {
    let mut design = StandInReader::new();
    let mut ids: Vec<String> = Vec::new();
    let mut epochs: Vec<String> = Vec::new();
    for n in 0..2 + numbers.below(3) {
        let id = format!("epoch:open-{n}");
        design = epoch(design, &id, Some("planned"));
        epochs.push(id);
    }
    design = epoch(design, "epoch:arrived", Some("arrived"));
    design = with(design, record::RELEASE, "rel:one");
    let scheduled_for: Vec<String> = epochs
        .iter()
        .cloned()
        .chain(["epoch:arrived".to_string(), "rel:one".to_string()])
        .collect();
    for n in 0..24 + numbers.below(24) {
        let (record_type, prefix) = TYPES[numbers.below(TYPES.len())];
        let id = format!("{prefix}:{n}");
        design = with(design, record_type, &id);
        ids.push(id);
    }
    // Few links for the records there are, so that a walk of one link, of two and of five end in different places.
    for _ in 0..ids.len() + numbers.below(ids.len() / 2) {
        let from = &ids[numbers.below(ids.len())];
        if numbers.below(6) == 0 {
            let to = &scheduled_for[numbers.below(scheduled_for.len())];
            design = linked(design, link::SCHEDULED_FOR, from, to);
        } else {
            let to = &ids[numbers.below(ids.len())];
            if from != to {
                design = linked(design, BETWEEN[numbers.below(BETWEEN.len())], from, to);
            }
        }
    }
    // And now and then a link from one epoch to another, as the line is drawn.
    if numbers.below(2) == 0 {
        design = linked(design, link::PRECEDES, &epochs[0], &epochs[1]);
    }
    ids.extend(scheduled_for);
    (design, ids, epochs.len())
}

#[test]
fn the_last_depth_names_exactly_the_increments_the_whole_radius_names() {
    let mut numbers = Numbers(0x2026_1216_0005_0001);
    let (mut walks, mut named_some, mut by_the_last_depth, mut left_unnamed) = (0, 0, 0, 0);
    for made in 0..240 {
        let (design, ids, epochs) = generated(&mut numbers);
        let open: Vec<Open> = current(&design, None, None).unwrap().open;
        assert_eq!(open.len(), epochs);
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
                let field = increments_reached(&design, &radius).unwrap().unwrap();
                // The one reading, asked of every record of the radius.
                let whole: BTreeSet<String> = radius
                    .seeds
                    .iter()
                    .filter(|s| !radius.unknown_seeds.contains(s))
                    .cloned()
                    .chain(radius.impacted.iter().map(|n| n.node_id.clone()))
                    .collect();
                let by_the_whole = touched(&design, &whole, &BTreeSet::new(), &open).unwrap();
                let named: BTreeSet<String> =
                    field.reached.iter().map(|o| o.epoch_id.clone()).collect();
                assert_eq!(
                    named, by_the_whole,
                    "design {made}, seeds {seeds:?}, depth {depth}: the field (left) and the one reading over \
                     the whole radius (right)"
                );
                assert_eq!(field.records_in_radius, whole.len());
                assert_eq!(field.links_not_read, None);
                walks += 1;
                if !named.is_empty() {
                    named_some += 1;
                }
                if named.iter().any(|id| !whole.contains(id)) {
                    by_the_last_depth += 1;
                }
                if named.len() < open.len() {
                    left_unnamed += 1;
                }
            }
        }
    }
    // The designs are of the kind that tells the two apart: many walks name an increment, many name one only by
    // the reading of the last depth, and many leave one unnamed.
    println!(
        "  walks: {walks}; named an increment: {named_some}; named one only by the last depth: \
         {by_the_last_depth}; left one unnamed: {left_unnamed}"
    );
    assert_eq!(walks, 240 * 3 * (DEFAULT_DEPTH + 1));
    assert!(named_some > 400, "{named_some} of {walks} walks named one");
    assert!(
        by_the_last_depth > 100,
        "{by_the_last_depth} of {walks} walks named an increment whose own record was not in the radius"
    );
    assert!(left_unnamed > 400, "{left_unnamed} of {walks}");
}
