//! Interface 5 (`docs/interfaces/05-list-of-changes.md`), section 9, last point: a write's time does not grow with
//! the size of the design, for a batch of fixed size. Measured at 1,000 and at 10,000 records, on `graph`'s open
//! design over each store backend (a stand-in says nothing about time), with `views` registered and its withdrawn
//! set held, so the time includes moving the derived result forward as every commit does.
//!
//! A time, not a count, so it is left out of the ordinary run. Run it alone, in release, on a quiet machine:
//!
//! ```text
//! cargo test --release -p views --features rocksdb --test write_time -- --ignored --nocapture --test-threads 1
//! ```
//!
//! The pass rule: the median of 31 timed writes on the design of 10,000 records is at most 1.5 times the median on
//! the design of 1,000, after 5 untimed writes on each. The two designs are written in turn, so a slow spell of
//! the machine falls on both. The rule is held on RocksDB only (owner's word, 2026-12-06): the in-memory store
//! copies each changed key space whole at a commit while a view holds it, so a write there grows with the design
//! (detailed design 1, "In memory"). In memory the times are printed and not held.

mod common;

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use common::{as_views_answers, decision, definitions, props, req};
use graph::{Batch, Design, Expect, Properties, Reader, WriterFacts};
use views::Views;

const SMALL: usize = 1_000;
const LARGE: usize = 10_000;
const WARM_UP: usize = 5;
const TIMED: usize = 31;
const MOST: f64 = 1.5;
/// How many records the fixed batch makes, and how many it changes.
const MADE: usize = 50;

fn record_id(i: usize) -> String {
    format!("req:{i:05}")
}

/// An ordinary batch, for nobody named.
fn batch(design: &Design) -> Batch {
    design
        .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
        .expect("a batch")
}

/// `design`, new, filled with `size` requirements, one in a hundred withdrawn by an accepted decision, half of them
/// depending on the next. Answers the `views` registered with it.
fn grown(design: &Design, size: usize) -> Views {
    let views = Views::register(design, definitions()).unwrap();
    let mut b = batch(design);
    for i in 0..size {
        b.put_record("Requirement", &record_id(i), req("R"), Expect::New)
            .unwrap();
    }
    for i in 0..size / 2 {
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            &record_id(i),
            "Requirement",
            &record_id(i + 1),
            Properties::new(),
        )
        .unwrap();
    }
    for k in 0..size / 100 {
        let id = format!("dec:{k}");
        b.put_record("Decision", &id, decision("accepted"), Expect::New)
            .unwrap();
        b.put_link(
            "OBSOLETES",
            "Decision",
            &id,
            "Requirement",
            &record_id(k * 100),
            Properties::new(),
        )
        .unwrap();
    }
    b.commit().unwrap();
    // Asked once, so the withdrawn set is held and moved forward at every commit from here on.
    let (set, _) = as_views_answers(&views, &design.view(), &[record_id(0)]);
    assert_eq!(set, BTreeSet::from([record_id(0)]));
    views
}

/// The fixed batch: 50 requirements made, each depending on a record spread across the design; 50 records
/// changed; one decision made, accepted, withdrawing one of the new records. Timed from asking for the batch to the
/// receipt. Then, untimed, what it made is deleted, so the design keeps its size.
fn timed_write(design: &Design, size: usize, run: usize) -> Duration {
    let started = Instant::now();
    let mut b = batch(design);
    for j in 0..MADE {
        let id = format!("new:{j:02}");
        b.put_record("Requirement", &id, req("New"), Expect::New)
            .unwrap();
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            &id,
            "Requirement",
            &record_id(j * size / MADE),
            Properties::new(),
        )
        .unwrap();
        b.change_record(
            "Requirement",
            &record_id(j * size / MADE + 1),
            props(&[("priority", ["low", "high"][run % 2])]),
            &[],
        )
        .unwrap();
    }
    b.put_record("Decision", "dec:new", decision("accepted"), Expect::New)
        .unwrap();
    b.put_link(
        "OBSOLETES",
        "Decision",
        "dec:new",
        "Requirement",
        "new:00",
        Properties::new(),
    )
    .unwrap();
    let receipt = b.commit().unwrap();
    let took = started.elapsed();
    assert!(receipt.committed && receipt.consumer_failures.is_empty());

    let mut b = batch(design);
    for j in 0..MADE {
        b.delete_record("Requirement", &format!("new:{j:02}"))
            .unwrap();
    }
    b.delete_record("Decision", "dec:new").unwrap();
    b.commit().unwrap();
    took
}

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn a_writes_time_does_not_grow_with_the_size_of_the_design(
    backend: &str,
    [small, large]: [&Design; 2],
    held: bool,
) {
    let small_views = grown(small, SMALL);
    let large_views = grown(large, LARGE);
    assert_eq!(
        large.view().count_records(Some("Requirement")).unwrap(),
        LARGE as u64
    );
    let (mut on_small, mut on_large) = (Vec::new(), Vec::new());
    for run in 0..WARM_UP + TIMED {
        let s = timed_write(small, SMALL, run);
        let l = timed_write(large, LARGE, run);
        if run >= WARM_UP {
            on_small.push(s);
            on_large.push(l);
        }
    }
    // The withdrawn set was moved forward at every commit, never built again, and is right.
    for (design, views, size) in [(small, &small_views, SMALL), (large, &large_views, LARGE)] {
        let view = design.view();
        assert_eq!(
            view.count_records(Some("Requirement")).unwrap(),
            size as u64
        );
        let ids: Vec<String> = (0..size).step_by(100).map(record_id).collect();
        let (set, built) = as_views_answers(views, &view, &ids);
        assert!(!built);
        assert_eq!(set, common::fresh_withdrawn(&view));
    }
    let spread = |times: &[Duration]| {
        let mut sorted = times.to_vec();
        sorted.sort();
        (sorted[0], sorted[sorted.len() - 1])
    };
    let (small_low, small_high) = spread(&on_small);
    let (large_low, large_high) = spread(&on_large);
    let (small_median, large_median) = (median(on_small), median(on_large));
    let ratio = large_median.as_secs_f64() / small_median.as_secs_f64();
    println!(
        "{backend}: {SMALL} records: median {small_median:?} (from {small_low:?} to {small_high:?}); \
         {LARGE} records: median {large_median:?} (from {large_low:?} to {large_high:?}); \
         ratio {ratio:.2}, at most {MOST}"
    );
    assert!(
        !held || ratio <= MOST,
        "{backend}: a write on {LARGE} records took {ratio:.2} times one on {SMALL} (median {large_median:?} \
         against {small_median:?}); at most {MOST} is allowed"
    );
}

#[test]
#[ignore = "a time: run alone, in release, on a quiet machine (see the file's head)"]
fn a_writes_time_in_memory_is_printed_and_not_held() {
    let new = || {
        Design::in_memory(
            graph::settings(schema::the_schema()),
            "0123456789abcdef",
            "test",
        )
        .unwrap()
    };
    a_writes_time_does_not_grow_with_the_size_of_the_design("Memory", [&new(), &new()], false);
}

#[cfg(feature = "rocksdb")]
#[test]
#[ignore = "a time: run alone, in release, on a quiet machine (see the file's head)"]
fn a_writes_time_does_not_grow_with_the_size_of_the_design_on_rocksdb() {
    let [small, large] = [common::OnDisk::new(), common::OnDisk::new()];
    let designs = [small.design(), large.design()];
    a_writes_time_does_not_grow_with_the_size_of_the_design("RocksDb", designs, true);
}
