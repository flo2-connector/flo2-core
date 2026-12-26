//! What `checks` reads for a rule of `kinds` or `views` is what those modules read for themselves: each reading of
//! [`super`] and theirs, asked of the same made-up designs, answer alike, and `checks` asks the design no more than
//! they do. These tests name the real modules below on purpose, so they are not among those that run `checks` alone.

use std::collections::BTreeSet;

use graph::stand_in::StandInReader;
use graph::{Properties, Reader, Value, props};
use kinds::common::definitions::view_definitions;
use kinds::common::{keep_prior, pin, resolve};
use kinds::typed_links::{reference_target, schedule, spine};
use schema::names::{link, record};
use views::stand_in::StandInKept;

/// A sequence of numbers that is the same on every run.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % n
    }

    fn one_of<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len())]
    }
}

const TYPES: [&str; 10] = [
    record::ARTIFACT,
    record::CAPABILITY,
    record::COMPONENT,
    record::DECISION,
    record::DESIGN_EPOCH,
    record::PROJECT,
    record::REQUIREMENT,
    record::RESOURCE,
    record::SNAPSHOT,
    record::VERIFICATION,
];

/// The ids the made-up designs use. One of each group begins as a reference, a release's status snapshot, or a later
/// revision of a snapshot does, since a rule reads the id.
const IDS: [&str; 14] = [
    "a",
    "b",
    "c",
    "d",
    "e",
    "f",
    "xref:other:req:a",
    "xref:other:req:b",
    "snap:one:a",
    "snap:one:a:r2",
    "snap:one:a:r10",
    "snap:two:a",
    "snap:release-status:one",
    "held-by-none",
];

/// A made-up design: records of every type a reading asks for, with each value it looks at sometimes there, and links
/// between any two ids, some of which no record holds.
fn made_up(numbers: &mut Numbers) -> StandInReader {
    let mut design = StandInReader::new();
    for id in &IDS[..13] {
        // Now and then two types hold one id.
        for _ in 0..1 + usize::from(numbers.below(6) == 0) {
            // An id that reads as a reference or a snapshot is most often one.
            let record_type = match numbers.below(4) {
                1.. if id.starts_with("xref:") => record::RESOURCE,
                1.. if id.starts_with("snap:") => record::SNAPSHOT,
                _ => TYPES[numbers.below(TYPES.len())],
            };
            design = design.with_record(record_type, id, properties(numbers));
        }
    }
    let links = [
        link::ALLOCATED_TO,
        link::AT_EPOCH,
        link::DEPENDS_ON,
        link::HAS_SNAPSHOT,
        link::OBSOLETES,
        link::REALIZES,
        link::SCHEDULED_FOR,
        link::VERIFIES,
    ];
    let mut drawn = BTreeSet::new();
    for _ in 0..70 {
        let of = numbers.one_of(&links);
        let from = numbers.one_of(&IDS);
        let to = match of {
            link::HAS_SNAPSHOT => numbers.one_of(&IDS[8..]),
            _ => numbers.one_of(&IDS),
        };
        if !drawn.insert((of, from, to)) {
            continue;
        }
        let claim = match numbers.below(3) {
            0 => props! {"modality" => "required"},
            1 => props! {"modality" => "expected"},
            _ => Properties::new(),
        };
        design = design.with_link(of, from, to, claim);
    }
    design
}

fn properties(numbers: &mut Numbers) -> Properties {
    let mut p = Properties::new();
    let mut put = |key: &str, value: Value| {
        p.insert(key.into(), value);
    };
    let status = numbers.one_of(&["", "accepted", "realized", "verified", "passing", "planned"]);
    if !status.is_empty() {
        put("status", Value::from(status));
    }
    if numbers.below(2) == 0 {
        put("sequence", Value::from(numbers.below(3) as i64));
    }
    match numbers.below(4) {
        0 => put("decomposition_levels", Value::List(Vec::new())),
        1 => put(
            "decomposition_levels",
            Value::List(vec![Value::from("part"), Value::from("whole")]),
        ),
        _ => {}
    }
    let resource = numbers.one_of(&["", "design-dependency", "design-node-reference"]);
    if !resource.is_empty() {
        put("resource_type", Value::from(resource));
    }
    put(
        "design_graph_id",
        Value::from(numbers.one_of(&["", "other"])),
    );
    if numbers.below(4) > 0 {
        put("design_node_id", Value::from("req:a"));
    }
    put("member_relation", Value::from("uses, part_of"));
    p
}

/// What `ours` and `theirs` answer of `design`, held alike, and that ours asked it no more.
fn alike<T: PartialEq + std::fmt::Debug>(
    design: &StandInReader,
    what: &str,
    ours: impl Fn(&dyn Reader) -> T,
    theirs: impl Fn(&dyn Reader) -> T,
) -> T {
    let asked = || design.counter().total();
    let before = asked();
    let answer = ours(design);
    let between = asked();
    assert_eq!(answer, theirs(design), "{what}");
    assert!(
        between - before <= asked() - between,
        "{what}: asked {} times, and {} by the module whose rule it is",
        between - before,
        asked() - between
    );
    answer
}

#[test]
fn what_is_read_for_a_rule_is_what_the_module_of_the_rule_reads() {
    let mut numbers = Numbers(20_261_226);
    let definition = view_definitions().withdrawn;
    // How many answers said something, so that no reading is held alike on nothing.
    let mut said = [0usize; 8];
    for round in 0..300 {
        let design = &made_up(&mut numbers);
        let pins = alike(
            design,
            "the pins",
            |v| super::pins(v).unwrap(),
            |v| pin::pins(v).unwrap(),
        );
        said[0] += pins.len();
        for id in IDS {
            let at = |what: &str| format!("round {round}, {what} of {id}");
            let held = alike(
                design,
                &at("the type"),
                |v| super::type_holding(v, id).unwrap(),
                |v| resolve::first_type_holding(v, id).unwrap(),
            );
            said[1] += usize::from(held.is_some());
            let withdrawn = alike(
                design,
                &at("the withdrawal"),
                |v| super::is_withdrawn(v, &definition, id).unwrap(),
                |v| definition.is_withdrawn_in(v, id).unwrap(),
            );
            said[2] += usize::from(withdrawn);
            let elsewhere = alike(
                design,
                &at("the reference"),
                |v| super::stands_elsewhere_for(v, id).unwrap(),
                |v| reference_target(v, id).unwrap(),
            );
            said[3] += usize::from(elsewhere.is_some());
            let plan = alike(
                design,
                &at("the plan"),
                |v| super::plan_of(v, id).unwrap(),
                |v| schedule::live_plan(v, id).unwrap(),
            );
            said[4] += plan.len();
            let snapshots = alike(
                design,
                &at("the snapshots"),
                |v| super::snapshots_of(v, id).unwrap(),
                |v| keep_prior::snapshots_of(v, id).unwrap(),
            );
            said[5] += usize::from(snapshots.len() > 1);
        }
        // Two that read the kept set too, whose asks are not the design's.
        let kept = StandInKept::over(design).with_withdrawn_by(definition.clone());
        let ladder = super::ladder(design, &kept).unwrap();
        assert_eq!(ladder, spine::ladder(design).unwrap(), "round {round}");
        said[6] += usize::from(ladder != spine::DEFAULT_RUNGS);
        for id in IDS {
            let build = super::component_build(design, &kept, id).unwrap();
            let theirs = kinds::artifact::component_build(&kept, design, id).unwrap();
            assert_eq!(build, theirs, "round {round}, {id}");
            said[7] += usize::from(build.has_evidence());
        }
    }
    assert!(said.iter().all(|n| *n > 20), "{said:?}");
}
