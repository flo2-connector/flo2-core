//! What holds the stand-in design `graph` ships and `graph`'s real open design to one behaviour under `views`
//! (the shared `graph`'s `tests/the_stand_in_design.rs` holds the two to one behaviour of their own), and the asks of `views`
//! a real batch may make. Every other check of `views` in this folder runs on the stand-in, and on the real design
//! over RocksDB where the check says so (`common/mod.rs`).

mod common;

use std::collections::BTreeSet;
use std::time::Duration;

use common::{COUPLING, definitions, props};
use graph::stand_in::{StandInDesign, StandInReader};
use graph::{Batch, CommitView, Design, Expect, Properties, Reader as _, WriterFacts};
use views::{Count, Derived, Kept, Views, neighbours};

fn batch(design: &Design) -> Batch {
    design
        .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
        .expect("a batch")
}

/// A small generator of numbers, seeded, so each run writes the same sequences.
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

const REQUIREMENTS: [&str; 4] = ["req:0", "req:1", "req:2", "req:3"];
const CAPABILITIES: [&str; 3] = ["cap:0", "cap:1", "cap:2"];
const DECISIONS: [&str; 2] = ["dec:0", "dec:1"];
const EPOCHS: [&str; 2] = ["epoch:0", "epoch:1"];

fn type_of(id: &str) -> &'static str {
    match &id[..3] {
        "req" => "Requirement",
        "cap" => "Capability",
        "dec" => "Decision",
        _ => "DesignEpoch",
    }
}

/// One write to both: a record put, changed or deleted; a link put or deleted. What the real batch refuses, a link
/// with an end that is missing, is left out of the stand-in too, so each is then to hold the same.
fn write(b: &mut Batch, held: StandInReader, n: &mut Numbers) -> StandInReader {
    let id = match n.below(4) {
        0 => n.one_of(&REQUIREMENTS),
        1 => n.one_of(&CAPABILITIES),
        2 => n.one_of(&DECISIONS),
        _ => n.one_of(&EPOCHS),
    };
    let (link_type, from, to) = match n.below(5) {
        0 => (
            "SATISFIES",
            n.one_of(&CAPABILITIES),
            n.one_of(&REQUIREMENTS),
        ),
        1 => (
            "DEPENDS_ON",
            n.one_of(&REQUIREMENTS),
            n.one_of(&CAPABILITIES),
        ),
        2 => ("OBSOLETES", n.one_of(&DECISIONS), n.one_of(&REQUIREMENTS)),
        3 => ("SCHEDULED_FOR", n.one_of(&REQUIREMENTS), n.one_of(&EPOCHS)),
        _ => ("SCHEDULED_FOR", n.one_of(&CAPABILITIES), n.one_of(&EPOCHS)),
    };
    match n.below(9) {
        0..=3 => {
            let status = match type_of(id) {
                "Decision" => n.one_of(&["proposed", "accepted"]),
                "DesignEpoch" => n.one_of(&["planned", "arrived"]),
                _ => "",
            };
            let name = n.one_of(&["One", "Two"]);
            let given = match type_of(id) {
                "Requirement" => props(&[("name", name), ("statement", "It holds.")]),
                "Capability" => props(&[("name", name), ("description", "Does it.")]),
                "Decision" => {
                    props(&[("name", name), ("decision", "It goes."), ("status", status)])
                }
                _ => props(&[("name", name), ("status", status)]),
            };
            b.put_record(type_of(id), id, given, Expect::Either)
                .unwrap();
            // The schema fills some properties in, and the clock the times: both hold what the batch then holds.
            let now = b.record(type_of(id), id).unwrap().unwrap().properties;
            let times = b.stamps(type_of(id), id).unwrap().unwrap();
            held.with_record(type_of(id), id, now)
                .with_stamps(type_of(id), id, times)
        }
        4 => {
            b.delete_record(type_of(id), id).unwrap();
            held.without_record(type_of(id), id)
        }
        5..=7 => {
            let put = b.put_link(
                link_type,
                type_of(from),
                from,
                type_of(to),
                to,
                Properties::new(),
            );
            match put {
                Ok(_) => {
                    let now = b.link(link_type, from, to).unwrap().unwrap().properties;
                    held.with_link(link_type, from, to, now)
                }
                Err(_) => held,
            }
        }
        _ => {
            b.delete_link(link_type, from, to).unwrap();
            held.without_link(link_type, from, to)
        }
    }
}

/// Every answer `views` gives of `view`, in words.
fn every_answer(views: &Views, view: &dyn CommitView) -> Vec<String> {
    let kept = views.of(view);
    let mut said = vec![format!("commit {}", view.commit_number())];
    for t in ["Requirement", "Capability", "Decision", "DesignEpoch"] {
        said.push(format!("{t}: {}", kept.count(Count::Records(t)).unwrap()));
    }
    for t in COUPLING {
        said.push(format!("{t}: {}", kept.count(Count::Links(t)).unwrap()));
    }
    let network = kept.network().unwrap();
    said.push(format!(
        "{:?} {:?}",
        network.ids(),
        network.links().collect::<Vec<_>>()
    ));
    let measure = kept.centrality().unwrap();
    said.push(format!("{:?}", measure.scores()));
    for id in REQUIREMENTS {
        said.push(format!(
            "{id}: withdrawn {}",
            kept.is_withdrawn(id).unwrap()
        ));
        let linked = neighbours(view, id, None).unwrap();
        said.push(format!("{linked:?}"));
    }
    for id in EPOCHS {
        let chained = kept.chained_to(id).unwrap();
        let ids: BTreeSet<&str> = chained.ids().collect();
        said.push(format!("{ids:?}, made by {:?}", chained.made_by()));
    }
    said
}

/// The same writes, committed to the stand-in and to the real design in memory: `views` answers the same of each,
/// commit after commit, having built and moved forward the same results, and a view of each held from before still
/// answers as it did.
#[test]
fn views_answers_the_same_on_the_stand_in_design_as_on_the_real_one_after_the_same_commits() {
    let (mut commits, mut withdrawn, mut chained) = (0, 0, 0);
    for seed in 1..=6 {
        let real = Design::in_memory(
            graph::settings(schema::the_schema()),
            "0123456789abcdef",
            "test",
        )
        .unwrap();
        let stand_in = StandInDesign::new("0123456789abcdef", StandInReader::new());
        let on_real = Views::register(&real, definitions()).unwrap();
        let on_stand_in = Views::register(&stand_in, definitions()).unwrap();
        let mut numbers = Numbers(seed);
        let mut held_before = None;
        for round in 0..60 {
            let mut b = batch(&real);
            let mut receipt = None;
            let writes = 1 + numbers.below(5);
            let of_stand_in = stand_in.commit(|mut held| {
                for _ in 0..writes {
                    held = write(&mut b, held, &mut numbers);
                }
                receipt = Some(b.commit().unwrap());
                held
            });
            let of_real = receipt.expect("committed");
            assert_eq!(
                of_stand_in.committed, of_real.committed,
                "seed {seed}, round {round}"
            );
            assert_eq!(of_stand_in.commit, of_real.commit);
            assert!(
                of_real.consumer_failures.is_empty() && of_stand_in.consumer_failures.is_empty()
            );
            commits += u64::from(of_real.committed);

            let said = every_answer(&on_real, &real.view());
            assert_eq!(
                every_answer(&on_stand_in, &*stand_in.view()),
                said,
                "seed {seed}, round {round}"
            );
            withdrawn += usize::from(said.iter().any(|line| line.ends_with("withdrawn true")));
            chained += on_real.chained_to(&real.view(), "epoch:0").unwrap().count() - 1;
            for result in [
                Derived::Counts,
                Derived::Withdrawn,
                Derived::Network,
                Derived::Centrality,
                Derived::ChainedTo,
            ] {
                assert_eq!(
                    on_stand_in.builds(result),
                    on_real.builds(result),
                    "seed {seed}, round {round}: {result} built as often"
                );
            }
            if round == 20 {
                held_before = Some((real.view(), stand_in.view(), said));
            }
        }
        let (of_real, of_stand_in, said) = held_before.expect("held at round 20");
        assert_eq!(every_answer(&on_real, &of_real), said);
        assert_eq!(every_answer(&on_stand_in, &*of_stand_in), said);
    }
    println!(
        "  commits: {commits}, with a record withdrawn: {withdrawn}, ids chained in all: {chained}"
    );
    assert!(commits > 200, "{commits}");
    assert!(withdrawn > 40, "{withdrawn}");
    assert!(chained > 40, "{chained}");
}

/// The stand-in for the kept results answers what `Views` answers of a view of the real design. The stand-in is
/// there with the `stand-in` feature on, which every run of the whole workspace turns on.
#[cfg(feature = "stand-in")]
#[test]
fn the_stand_in_for_the_kept_results_answers_as_views_does_on_a_real_view() {
    use common::{chains_definition, network_definition};
    use views::stand_in::StandInKept;

    let design = Design::in_memory(
        graph::settings(schema::the_schema()),
        "0123456789abcdef",
        "test",
    )
    .unwrap();
    let views = Views::register(&design, definitions()).unwrap();
    let mut numbers = Numbers(11);
    for _ in 0..30 {
        let mut b = batch(&design);
        for _ in 0..4 {
            write(&mut b, StandInReader::new(), &mut numbers);
        }
        b.commit().unwrap();
        let view = design.view();
        let real = views.of(&view);
        let stand_in = StandInKept::over(&view)
            .with_network(network_definition())
            .with_withdrawn_by(definitions().withdrawn)
            .with_chains(chains_definition());
        assert_eq!(stand_in.network(), real.network());
        let definition = network_definition();
        assert_eq!(
            stand_in.network_by(&definition),
            real.network_by(&definition)
        );
        assert_eq!(stand_in.centrality(), real.centrality());
        for which in [Count::Records("Requirement"), Count::Links("SATISFIES")] {
            assert_eq!(stand_in.count(which), real.count(which));
        }
        for id in REQUIREMENTS {
            assert_eq!(stand_in.is_withdrawn(id), real.is_withdrawn(id));
        }
        for id in EPOCHS {
            assert_eq!(stand_in.chained_to(id), real.chained_to(id));
        }
    }
}

/// A record's neighbours are asked of any reader: of a batch too, which reads its own writes.
#[test]
fn a_batch_is_asked_for_a_records_neighbours_as_a_view_is_and_sees_its_own_links() {
    let design = Design::in_memory(
        graph::settings(schema::the_schema()),
        "0123456789abcdef",
        "test",
    )
    .unwrap();
    let mut b = batch(&design);
    for id in ["req:a", "req:b"] {
        b.put_record("Requirement", id, common::req(id), Expect::New)
            .unwrap();
    }
    b.commit().unwrap();
    let mut b = batch(&design);
    b.put_link(
        "CONTRADICTS",
        "Requirement",
        "req:b",
        "Requirement",
        "req:a",
        Properties::new(),
    )
    .unwrap();
    let found = |reader: &dyn graph::Reader| neighbours(reader, "req:a", None).unwrap().len();
    assert_eq!((found(&b), found(&design.view())), (1, 0));
}
