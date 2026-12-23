//! What a design does on the real store that no stand-in shows: it is opened by its place, and its store is handed
//! back. Every other check of `graph` in this folder runs on `store`'s stand-in, and on RocksDB where the check says
//! so (`common/mod.rs`); this file also holds the stand-in and the real store to the same answers for the same
//! work.

mod common;

use common::{batch, cap, design_named, req};
use graph::{Design, Expect, Reader, props};
use store::OpenStore as _;

/// Two requirements and one capability that satisfies both, in one commit.
fn fill(design: &Design) {
    let mut b = batch(design);
    b.put_record("Capability", "cap:x", cap("X"), Expect::New)
        .expect("a capability");
    for id in ["req:a", "req:b"] {
        b.put_record("Requirement", id, req(id), Expect::New)
            .expect("a requirement");
        b.put_link(
            "SATISFIES",
            "Capability",
            "cap:x",
            "Requirement",
            id,
            props! {},
        )
        .expect("a link");
    }
    b.commit().expect("committed");
}

#[test]
fn a_design_on_a_stand_in_store_works_as_on_the_real_one_and_has_no_store_to_hand_back() {
    let (design, store) = design_named("0123456789abcdef", "a made-up design");
    fill(&design);
    let real = Design::in_memory(schema::the_schema(), "0123456789abcdef", "a made-up design")
        .expect("a design on the real store");
    fill(&real);
    for d in [&design, &real] {
        let view = d.view();
        assert_eq!(view.commit_number().get(), 2);
        assert_eq!(view.count_records(None).unwrap(), 3);
        assert_eq!(view.links_out("cap:x", None).unwrap().count(), 2);
    }
    // What the store reports of itself is read through the trait, and is the same for the same work.
    let (on_stand_in, on_real) = (design.store_stats(), real.store_stats());
    assert!(on_real.values_copied_out > 0);
    assert_eq!(on_stand_in.values_copied_out, on_real.values_copied_out);
    assert_eq!(on_stand_in.keys_passed_over, on_real.keys_passed_over);
    assert_eq!(
        store.stats().values_copied_out,
        on_stand_in.values_copied_out
    );

    // The real store is handed back, to close or to open again. A stand-in is not `store::Store`: the design is
    // handed back, whole.
    let handed_back = real.into_store().expect("the real store");
    assert_eq!(handed_back.last_commit_number().get(), 2);
    let design = design
        .into_store()
        .expect_err("no `store::Store` to hand back");
    assert_eq!(design.commit_number().get(), 2);
    assert!(
        design
            .view()
            .record("Requirement", "req:a")
            .unwrap()
            .is_some()
    );
}
