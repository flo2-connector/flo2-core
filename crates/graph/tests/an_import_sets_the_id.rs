//! An import batch may set the design's id, written with its commit (detailed design 8, section 3, step 2): an
//! empty design takes the id of the file it imports inside the batch, so a batch let go of leaves the id as it was.

mod common;

use std::time::Duration;

use common::design_named;
use graph::{Design, GraphError, Identity, WriterFacts};

const WAIT: Duration = Duration::from_secs(1);

#[test]
fn an_import_batch_sets_the_id_with_its_commit_and_a_discarded_one_leaves_it() {
    let (design, store) = design_named("00000000000000aa", "a design");

    let mut b = design
        .import_batch(WAIT, WriterFacts::nobody("a test"), false)
        .unwrap();
    b.set_id("the-file-s-id").unwrap();
    b.discard();
    assert_eq!(design.identity().id, "00000000000000aa");

    let mut b = design
        .import_batch(WAIT, WriterFacts::nobody("a test"), false)
        .unwrap();
    let mark = b.mark();
    b.set_id("gone-back").unwrap();
    b.go_back(&mark);
    b.set_id("the-file-s-id").unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed, "a new id alone is a commit");
    assert_eq!(
        design.identity(),
        Identity::new("the-file-s-id", "a design")
    );

    drop(design);
    let reopened = Design::from_store(schema::the_schema(), store, None).unwrap();
    assert_eq!(reopened.identity().id, "the-file-s-id");
}

#[test]
fn an_ordinary_batch_cannot_set_the_id() {
    let (design, _) = design_named("00000000000000aa", "a design");
    let mut b = design.batch(WAIT, WriterFacts::nobody("a test")).unwrap();
    assert!(matches!(
        b.set_id("another"),
        Err(GraphError::WrongBatch { .. })
    ));
}
