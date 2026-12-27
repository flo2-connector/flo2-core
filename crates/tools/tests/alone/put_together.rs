//! A design put together, handled and taken apart: the order of it, and each failure in its own words.

use std::time::Duration;

use graph::stand_in::StandInReader;
use graph::{Beside, Expect, GraphError, Reader, StopSignal, Writer, WriterFacts, props};
use search::IndexPlace;
use store::Place;
use tools::assemble::{Assembled, put_together};
use tools::served::Opened;

use crate::stand_ins::{Shelf, StandsIn, asked, fails, holding};

fn shelf(read_only: bool) -> Shelf {
    Shelf {
        holds: StandInReader::new().with_schema(schema::the_schema()),
        read_only,
    }
}

fn on(place: &Place, read_only: bool) -> Assembled<StandsIn> {
    let new = Some(("0123456789abcdef".to_string(), "alone".to_string()));
    put_together(place, shelf(read_only), new).unwrap()
}

/// The rules and the consumers are registered before the design is sealed, and the index is attached last of them.
#[test]
fn a_design_is_put_together_in_order_and_named_as_it_was_told() {
    let open = on(&Place::Memory, false);
    let order = [
        "on_store 0123456789abcdef",
        "register_rules",
        "register_views",
        "attach_search",
        "seal",
    ];
    assert_eq!(asked(), order);
    assert_eq!(open.id(), "0123456789abcdef");
    assert_eq!(open.name(), "alone");
    let identity = open.identity();
    assert_eq!((identity.id, identity.name), (open.id(), open.name()));
    // One not told a name keeps the store's own.
    let stored = put_together::<StandsIn>(&Place::Memory, shelf(false), None).unwrap();
    assert_eq!(stored.id(), "the-stored-id");
}

/// The index is kept beside a store in a folder, and in memory for one in memory and for one opened for reading only.
#[test]
fn the_index_is_beside_a_store_that_is_written_and_in_memory_otherwise() {
    let folder = Place::Folder("/projects/a/.flo2/graph".into());
    let beside = IndexPlace::Folder("/projects/a/.flo2/graph.search".into());
    assert_eq!(on(&folder, false).search().place, beside);
    assert_eq!(on(&folder, true).search().place, IndexPlace::Memory);
    assert_eq!(on(&Place::Memory, false).search().place, IndexPlace::Memory);
}

/// Each step that fails says why, and none after it is asked.
#[test]
fn a_step_that_fails_ends_the_putting_together_in_its_words() {
    let steps = [
        "on_store",
        "register_rules",
        "register_views",
        "attach_search",
    ];
    for (at, step) in steps.into_iter().enumerate() {
        std::thread::spawn(move || {
            fails(step, "the disk is gone");
            let new = Some(("0123456789abcdef".to_string(), "alone".to_string()));
            let words = put_together::<StandsIn>(&Place::Memory, shelf(false), new).unwrap_err();
            assert!(words.contains("the disk is gone"), "{step}: {words}");
            let asked = asked();
            assert_eq!(asked.len(), at + 1, "{asked:?}");
            assert!(asked[at].starts_with(step), "{asked:?}");
        })
        .join()
        .unwrap();
    }
}

/// The index has the last commit before it lets the design go, and the store is handed back last.
#[test]
fn a_design_comes_apart_once_its_index_is_confirmed() {
    let open =
        holding(StandInReader::new().with_record("Requirement", "req:a", props! {"name" => "A"}));
    let shelf = open.take_apart().unwrap();
    assert_eq!(asked(), ["wait_confirmed", "let_go", "into_store"]);
    assert!(
        shelf
            .holds
            .record("Requirement", "req:a")
            .unwrap()
            .is_some()
    );

    let open = holding(StandInReader::new());
    fails("into_store", "something holds it");
    assert_eq!(open.take_apart().unwrap_err(), "the design is still in use");

    let open = holding(StandInReader::new());
    fails("wait_confirmed", "the index is full");
    let words = open.take_apart().unwrap_err();
    assert!(words.contains("the index is full"), "{words}");
    assert_eq!(
        asked(),
        ["wait_confirmed", "let_go", "into_store", "wait_confirmed"][3..]
    );
}

/// A view and a batch carry the call's stop signal and what is beside them; what a batch writes is there once it is
/// committed, and never when it is discarded; and what the store read is counted, keys and values together.
#[test]
fn a_view_and_a_batch_are_handed_on_with_what_the_call_puts_around_them() {
    let open =
        holding(StandInReader::new().with_record("Requirement", "req:a", props! {"name" => "A"}));
    let stop = StopSignal::default();
    let beside = || Some(Beside::of("beside".to_string()));
    let view = open.seen(stop.clone(), beside());
    assert_eq!(view.beside().unwrap().get::<String>().unwrap(), "beside");
    assert!(open.seen(stop.clone(), None).beside().is_none());

    let wait = Duration::from_secs(1);
    let facts = || WriterFacts::nobody("a test");
    let write = |stop: &StopSignal| open.write(wait, facts(), stop.clone(), beside()).unwrap();
    let mut batch = write(&stop);
    assert!(Writer::before_writes(&batch).beside().is_some());
    let named = props! {"name" => "B", "statement" => "It stands."};
    batch
        .put_record("Requirement", "req:b", named.clone(), Expect::New)
        .unwrap();
    assert!(
        open.seen(StopSignal::default(), None)
            .record("Requirement", "req:b")
            .unwrap()
            .is_none()
    );
    let changes = Assembled::<StandsIn>::commit(batch).unwrap();
    assert_eq!(changes.entries.len(), 1);
    let mut batch = write(&stop);
    batch
        .put_record("Requirement", "req:c", named, Expect::New)
        .unwrap();
    Assembled::<StandsIn>::discard(batch);
    let now = open.seen(StopSignal::default(), None);
    assert!(now.record("Requirement", "req:b").unwrap().is_some());
    assert!(now.record("Requirement", "req:c").unwrap().is_none());
    assert_eq!(asked(), ["batch", "commit", "batch", "discard"]);

    let before = open.reads();
    let _ = open
        .seen(StopSignal::default(), None)
        .record("Requirement", "req:a");
    assert!(before >= 1_000, "the keys are counted: {before}");
    assert!(open.reads() > before, "and the values");

    let batch = write(&stop);
    stop.raise();
    assert!(matches!(
        view.records_of_type("Requirement").unwrap().next(),
        Some(Err(GraphError::Stopped))
    ));
    assert!(matches!(
        batch.records_of_type("Requirement").unwrap().next(),
        Some(Err(GraphError::Stopped))
    ));
}

/// The pins a design keeps are read as it stands.
#[test]
fn the_pins_are_the_ones_it_holds() {
    let pin = props! {"name" => "Another", "resource_type" => "design-dependency", "dependency_graph_id" => "fedcba9876543210"};
    let open = holding(StandInReader::new().with_record("Resource", "dep:another", pin));
    let pins = open.pins().unwrap();
    assert_eq!(pins.len(), 1);
    assert_eq!(pins[0].id, "dep:another");
    assert_eq!(pins[0].graph_id.as_deref(), Some("fedcba9876543210"));
    assert!(holding(StandInReader::new()).pins().unwrap().is_empty());
}
