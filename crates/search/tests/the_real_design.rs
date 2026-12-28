//! What holds the stand-ins `graph` and `views` ship and the real two to one behaviour under `search`: the same writes
//! committed to the stand-in design and to `graph`'s open design in memory, with the stand-in results beside one and
//! `views` registered with the other, and the same words asked of both. Every other check of `search` in this folder
//! runs on the stand-ins, and on the real ones over RocksDB where the check says so (`common/mod.rs`).

mod common;

use std::time::Duration;

use common::{DESIGN_ID, definitions, req, searched};
use graph::stand_in::{StandInDesign, StandInReader};
use graph::{Design, Expect, Properties, Reader as _, TellsFollowers as _, WriterFacts};
use search::{IndexPlace, Search, SearchResult};
use views::stand_in::StandInResults;

fn views_of(design: &Design) -> views::Views {
    let definitions = views::Definitions {
        withdrawn: views::Withdrawn {
            by_type: "Decision".into(),
            property: "status".into(),
            value: "accepted".into(),
            link_type: "OBSOLETES".into(),
        },
        network: views::NetworkDefinition {
            member_types: vec!["Requirement".into()],
            coupling_types: vec!["DEPENDS_ON".into()],
            review_prefix: "decision:ack:".into(),
        },
        chains: views::Chains::default(),
    };
    views::Views::register(design, definitions).expect("views registered")
}

/// What a search answered, in words, the records' own properties left out: the schema fills some in on the real one.
fn said(found: &SearchResult) -> Vec<String> {
    let mut said = vec![format!(
        "{} searched, stale {:?}, rebuilt {:?}",
        found.searched, found.stale, found.rebuilt
    )];
    for hit in &found.hits {
        let linked: Vec<String> = hit
            .linked
            .iter()
            .map(|n| format!("{} {} {}", n.direction.word(), n.link_type(), n.other()))
            .collect();
        said.push(format!(
            "{} {} {} {:?} {linked:?}",
            hit.record_type,
            hit.id,
            hit.score.to_bits(),
            hit.record.properties.get("statement")
        ));
    }
    said
}

const WORDS: [&str; 6] = ["pump", "valve", "tank", "water", "alarm", "roof"];

#[test]
fn search_answers_the_same_on_the_stand_ins_as_on_the_real_design_after_the_same_commits() {
    let real = Design::in_memory(graph::settings(schema::the_schema()), DESIGN_ID, "test").unwrap();
    let on_real = {
        let views = views_of(&real);
        Search::attach(&real, definitions(), &IndexPlace::Memory, views).unwrap()
    };
    let stand_in = StandInDesign::new(DESIGN_ID, searched(StandInReader::new()));
    let results = StandInResults::new();
    let on_stand_in =
        Search::attach(&stand_in, definitions(), &IndexPlace::Memory, results).unwrap();
    // The worker is held back on both, so that both take in at the same asks.
    on_real.hold(true);
    on_stand_in.hold(true);

    let mut n = 5u64;
    let mut below = |most: usize| {
        n = n
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((n >> 33) as usize) % most
    };
    let (mut hits, mut linked, mut stale) = (0, 0, 0);
    let mut older = None;
    for round in 0..60 {
        let mut b = real
            .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
            .unwrap();
        stand_in.commit(|mut held| {
            for _ in 0..1 + below(3) {
                let (x, y) = (format!("req:{}", below(8)), format!("req:{}", below(8)));
                match below(5) {
                    0..=2 => {
                        let statement =
                            format!("The {} meets the {}.", WORDS[below(6)], WORDS[below(6)]);
                        let given = req(WORDS[below(6)], &statement);
                        b.put_record("Requirement", &x, given.clone(), Expect::Either)
                            .unwrap();
                        // Of the words alone: what the schema fills in changes no search.
                        let times = b.stamps("Requirement", &x).unwrap().unwrap();
                        held = held.with_record("Requirement", &x, given).with_stamps(
                            "Requirement",
                            &x,
                            times,
                        );
                    }
                    3 => {
                        b.delete_record("Requirement", &x).unwrap();
                        held = held.without_record("Requirement", &x);
                    }
                    _ => {
                        let of = "Requirement";
                        if b.put_link("DEPENDS_ON", of, &x, of, &y, Properties::new())
                            .is_ok()
                        {
                            held = held.with_link("DEPENDS_ON", &x, &y, Properties::new());
                        }
                    }
                }
            }
            held
        });
        b.commit().unwrap();
        // Not asked after every commit, so several lists are taken in at once now and then.
        if below(3) == 0 {
            continue;
        }
        let words = format!("{} {}", WORDS[below(6)], WORDS[below(6)]);
        let (view_of_real, view_of_stand_in) = (real.view(), stand_in.view());
        let theirs = on_real
            .search(&view_of_real, &words, None, 5, None)
            .unwrap();
        let ours = on_stand_in
            .search(&*view_of_stand_in, &words, None, 5, None)
            .unwrap();
        assert_eq!(said(&ours), said(&theirs), "round {round}: {words}");
        assert_eq!(
            on_stand_in.index_commits(),
            on_real.index_commits(),
            "round {round}"
        );
        assert_eq!(on_stand_in.rebuilds(), on_real.rebuilds());
        assert_eq!(on_stand_in.at(), on_real.at());
        hits += ours.hits.len();
        linked += ours.hits.iter().map(|h| h.linked.len()).sum::<usize>();

        let near = |search: &Search, view: &dyn graph::Reader| {
            let alike = search.read_alike(view, &words, 5, &[]).unwrap().alike;
            alike
                .iter()
                .map(|a| (a.id.clone(), a.score.to_bits()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            near(&on_stand_in, &*view_of_stand_in),
            near(&on_real, &view_of_real)
        );

        // Asked on views held from before, whose index has gone on since.
        if let Some((of_real, of_stand_in)) = older.replace((view_of_real, view_of_stand_in)) {
            let theirs = on_real.search(&of_real, &words, None, 5, None).unwrap();
            let ours = on_stand_in
                .search(&*of_stand_in, &words, None, 5, None)
                .unwrap();
            assert_eq!(
                said(&ours),
                said(&theirs),
                "round {round}, on the older view"
            );
            stale += ours.stale.len();
        }
    }
    println!(
        "  hits compared: {hits}, their linked records: {linked}, stale on an older view: {stale}"
    );
    assert!(
        hits > 60 && linked > 30 && stale > 0,
        "{hits}, {linked}, {stale}"
    );
    assert_eq!(on_stand_in.wait_confirmed(), on_real.wait_confirmed());
    assert_eq!(stand_in.design_id(), real.identity().id);
}

/// The one ask a kind makes, asked of the stand-in for the index and of an index: the same records in the same order,
/// with the same scores but for the last digits, on designs of short texts, with and without a batch's own records.
#[cfg(feature = "stand-in")]
#[test]
fn the_stand_in_for_the_index_names_the_same_records_as_an_index_with_the_same_scores() {
    use search::stand_in::StandInSearch;
    use search::{BatchRecord, ReadsAlike};

    let mut n = 11u64;
    let mut below = |most: usize| {
        n = n
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((n >> 33) as usize) % most
    };
    let common = ["the", "a", "of", "Meets", "is"];
    let mut text = |most: usize| {
        let word = |below: &mut dyn FnMut(usize) -> usize| match below(3) {
            0 => common[below(5)].to_string(),
            1 => WORDS[below(6)].to_string(),
            _ => format!("w{}", below(40)),
        };
        let count = 1 + below(most);
        let words: Vec<String> = (0..count).map(|_| word(&mut below)).collect();
        words.join([" ", ", ", "-"][below(3)])
    };
    let design = StandInDesign::new(DESIGN_ID, searched(StandInReader::new()));
    let index = Search::attach(
        &design,
        definitions(),
        &IndexPlace::Memory,
        StandInResults::new(),
    )
    .unwrap();
    let stand_in = StandInSearch::over(&definitions().record_types);
    let (mut compared, mut of_the_batch) = (0, 0);
    for round in 0..60 {
        design.commit(|held| {
            held.with_record(
                "Requirement",
                &format!("req:{round}"),
                req(&text(4), &text(30)),
            )
        });
        let own: Vec<BatchRecord> = (0..round % 4)
            .map(|k| BatchRecord {
                record_type: "Requirement".to_string(),
                // One stands in the place of a committed record.
                id: format!("req:{}", if k == 0 { round } else { 100 + k }),
                values: vec![text(4), text(30)],
            })
            .collect();
        let view = design.view();
        for asked in [text(20), "no-one holds this".to_string(), "?!".to_string()] {
            let ask = |of: &dyn ReadsAlike| of.read_alike(&*view, &asked, 12, &own).unwrap().alike;
            let (theirs, ours) = (ask(&index), ask(&stand_in));
            assert_eq!(ours.len(), theirs.len(), "round {round}: {asked}");
            for (ours, theirs) in ours.iter().zip(&theirs) {
                let apart = (ours.score - theirs.score).abs();
                assert!(
                    apart < 1e-3 * theirs.score,
                    "round {round}: {asked}: {ours:?} and {theirs:?}"
                );
            }
            // Two records whose scores differ in the last digits alone may change places.
            let named = |of: &[search::Alike]| {
                let mut ids: Vec<_> = of.iter().map(|a| (a.id.clone(), a.from_batch)).collect();
                ids.sort();
                ids
            };
            if theirs.len() < 12 {
                assert_eq!(named(&ours), named(&theirs), "round {round}: {asked}");
            }
            compared += theirs.len();
            of_the_batch += theirs.iter().filter(|a| a.from_batch).count();
        }
    }
    println!("  records named: {compared}, of the batch: {of_the_batch}");
    assert!(
        compared > 500 && of_the_batch > 30,
        "{compared}, {of_the_batch}"
    );
    let failing = StandInSearch::default().failing("the index is gone");
    assert_eq!(
        failing.read_alike(&*design.view(), "a word", 5, &[]),
        Err(search::SearchError::Index("the index is gone".to_string()))
    );
    let named = StandInSearch::default().with_alike("Requirement", "req:gone", 3.0);
    let named = named.read_alike(&*design.view(), "a word", 5, &[]).unwrap();
    assert_eq!(named.alike[0].id, "req:gone");
}
