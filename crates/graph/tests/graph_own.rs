//! `graph`'s own tests (detailed design 3, section 8), beside the checks of its interfaces; and the design's
//! identity across opens (detailed design 13, R2).

mod common;

use std::time::Duration;

use common::{all, batch, design, design_and_store, design_named, req};
use graph::{
    Beside, Design, Expect, GraphError, Identity, Properties, ReadCounter, ReadKind, Reader,
    StopSignal, Value, WriterFacts, content_hash, key_spaces, props,
};
use store::stand_in::StandInStore;
use store::{Direction, KeyRange, OpenStore as _};

// ---- identity ----------------------------------------------------------------------------------------------

#[test]
fn a_design_keeps_its_identity_across_opens_and_refuses_another() {
    let (design, store) = design_named("00000000000000aa", "first name");
    let mut b = design
        .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
        .unwrap();
    b.set_name("second name");
    b.commit().unwrap();
    drop(design);
    let reopened = Design::from_store(schema::the_schema(), store.clone(), None).unwrap();
    assert_eq!(
        reopened.identity(),
        Identity::new("00000000000000aa", "second name")
    );
    // The same id given again opens it, and keeps the stored name.
    drop(reopened);
    let again = Design::from_store(
        schema::the_schema(),
        store.clone(),
        Some(Identity::new("00000000000000aa", "other")),
    )
    .unwrap();
    assert_eq!(again.identity().name, "second name");
    // Another id is refused.
    drop(again);
    let refused = Design::from_store(
        schema::the_schema(),
        store,
        Some(Identity::new("00000000000000bb", "x")),
    );
    assert!(matches!(
        refused,
        Err(GraphError::IdentityMismatch { ref stored, ref given })
            if stored == "00000000000000aa" && given == "00000000000000bb"
    ));
}

#[test]
fn a_store_with_no_identity_is_given_one_in_its_first_commit_or_refused() {
    let empty = StandInStore::new(&key_spaces()).unwrap();
    assert!(matches!(
        Design::from_store(schema::the_schema(), empty, None),
        Err(GraphError::NoIdentity)
    ));
    let empty = StandInStore::new(&key_spaces()).unwrap();
    assert_eq!(empty.last_commit_number().get(), 0);
    let design = Design::from_store(
        schema::the_schema(),
        empty,
        Some(Identity::new("00000000000000cc", "new")),
    )
    .unwrap();
    assert_eq!(design.view().commit_number().get(), 1);
    assert_eq!(design.identity(), Identity::new("00000000000000cc", "new"));
    // A store opened without the design's key spaces is refused.
    let wrong = StandInStore::new(&[]).unwrap();
    assert!(matches!(
        Design::from_store(
            schema::the_schema(),
            wrong,
            Some(Identity::new("00000000000000dd", "x"))
        ),
        Err(GraphError::Storage(_))
    ));
}

// ---- writes ------------------------------------------------------------------------------------------------

#[test]
fn a_write_that_changes_nothing_makes_no_entry_keeps_the_stamps_and_still_names_the_record() {
    let design = design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    let stamps = design
        .view()
        .stamps("Requirement", "req:a")
        .unwrap()
        .unwrap();

    let mut b = batch(&design);
    // The same properties, with the schema's default given outright.
    let mut same = req("A");
    same.insert("status".into(), "proposed".into());
    b.put_record("Requirement", "req:a", same, Expect::Existing)
        .unwrap();
    b.change_record("Requirement", "req:a", props! {"priority" => "medium"}, &[])
        .unwrap();
    assert_eq!(
        b.records_named(),
        [
            ("Requirement".to_string(), "req:a".to_string()),
            ("Requirement".to_string(), "req:a".to_string())
        ]
    );
    let receipt = b.commit().unwrap();
    assert!(!receipt.committed);
    assert!(receipt.changes.entries.is_empty());
    assert_eq!(
        design.view().stamps("Requirement", "req:a").unwrap(),
        Some(stamps)
    );
}

/// Every key and value of every key space, as a store view reads them.
fn everything(store: StandInStore) -> Vec<(String, Vec<u8>, Vec<u8>)> {
    let view = store.view().unwrap();
    let mut all = Vec::new();
    for space in key_spaces() {
        for item in view
            .scan(space.name(), KeyRange::all(), Direction::Forwards)
            .unwrap()
        {
            let (key, value) = item.unwrap();
            all.push((space.name().to_string(), key, value));
        }
    }
    all
}

#[test]
fn the_same_record_written_two_ways_stores_the_same_bytes() {
    let write = |assessment: Properties| {
        let (design, store) = design_and_store();
        let mut b = batch(&design);
        b.put_record("Requirement", "req:a", req("A"), Expect::New)
            .unwrap();
        b.put_record("DimensionAssessment", "dim:1", assessment, Expect::New)
            .unwrap();
        b.commit().unwrap();
        (design, store)
    };
    let mut one = Properties::new();
    one.insert("target_id".into(), "req:a".into());
    one.insert("dimension".into(), "reliability".into());
    one.insert("score".into(), Value::Int(1));
    let mut two = Properties::new();
    two.insert("score".into(), Value::Float(1.0));
    two.insert("dimension".into(), "reliability".into());
    two.insert("target_id".into(), "req:a".into());
    let (one, stored_one) = write(one);
    let (_, stored_two) = write(two);
    // The whole number was widened to a decimal number, and the paired link drawn.
    let record = one
        .view()
        .record("DimensionAssessment", "dim:1")
        .unwrap()
        .unwrap();
    assert_eq!(record.properties["score"], Value::Float(1.0));
    assert_eq!(
        all(one.view().links_out("dim:1", Some("ASSESSED_ON"))).len(),
        1
    );
    assert_eq!(everything(stored_one), everything(stored_two));
}

#[test]
fn each_refusal_comes_back_in_reflow2s_words() {
    let design = design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    let refused = |e: Result<graph::WriteOutcome, GraphError>| e.unwrap_err().to_string();
    assert_eq!(
        refused(b.put_record("Nothing", "x", props! {}, Expect::New)),
        "Unknown node type: Nothing"
    );
    assert_eq!(
        refused(b.put_link(
            "NOTHING",
            "Requirement",
            "req:a",
            "Requirement",
            "req:a",
            props! {}
        )),
        "Unknown edge type: NOTHING"
    );
    assert_eq!(
        refused(b.change_record("Requirement", "req:none", props! {}, &[])),
        "Node not found: Requirement req:none"
    );
    assert_eq!(
        refused(b.put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:a",
            "Requirement",
            "req:none",
            props! {}
        )),
        "Node not found: Requirement req:none"
    );
    // An end named under a type the schema does not declare does not exist under it, in reflow2's words.
    assert_eq!(
        refused(b.put_link(
            "DEPENDS_ON",
            "Gizmo",
            "req:a",
            "Requirement",
            "req:a",
            props! {}
        )),
        "Node not found: Gizmo req:a"
    );
    assert_eq!(
        refused(b.put_record("Requirement", "req:a", req("A"), Expect::New)),
        "Node already exists: Requirement req:a"
    );
    assert_eq!(
        refused(b.put_record("Requirement", "req:b", props! {"name" => "B"}, Expect::New)),
        "Validation error on Requirement.statement: required property is missing"
    );
    assert_eq!(
        refused(b.change_record(
            "Requirement",
            "req:a",
            props! {},
            &["statement".to_string()]
        )),
        "Validation error on Requirement.statement: `statement` is REQUIRED on Requirement and cannot be \
         unset: a null here would leave a node the schema cannot read. Omit the field to keep the stored \
         value, or pass a value."
    );
    let stamp = refused(b.change_record(
        "Requirement",
        "req:a",
        props! {"server_created_at" => "2020-01-01T00:00:00.000000Z"},
        &[],
    ));
    assert!(
        stamp.starts_with(
            "Validation error on Requirement.server_created_at: REFUSED: `server_created_at` is a stamp"
        ),
        "{stamp}"
    );
    let dangling = refused(b.put_record(
        "Question",
        "q:1",
        props! {"question" => "Why?", "asked_of" => "con:nobody"},
        Expect::New,
    ));
    assert!(
        dangling.starts_with(
            "Validation error on Question.asked_of: 'con:nobody' names no node in this design."
        ),
        "{dangling}"
    );
    let itself = b
        .put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:a",
            "Requirement",
            "req:a",
            props! {},
        )
        .unwrap_err();
    assert!(matches!(itself, GraphError::LinksToItself { .. }));
    assert!(
        itself
            .to_string()
            .starts_with("Validation error on edge DEPENDS_ON.endpoints: 'req:a' cannot be joined to itself by DEPENDS_ON"),
        "{itself}"
    );
    // None of them wrote anything.
    let receipt = b.commit().unwrap();
    assert_eq!(receipt.changes.entries.len(), 1);
}

#[test]
fn an_id_with_a_zero_byte_and_a_lookup_on_a_property_not_indexed_are_refused() {
    let design = design();
    let mut b = batch(&design);
    assert!(matches!(
        b.put_record("Requirement", "req:\0", req("A"), Expect::New),
        Err(GraphError::BadId { .. })
    ));
    b.discard();
    let view = design.view();
    assert!(matches!(
        view.records_by_property("Requirement", "statement", &"x".into()),
        Err(GraphError::NotIndexed { .. })
    ));
    assert!(matches!(
        view.records_by_property("Requirement", "name", &Value::Float(1.0)),
        Err(GraphError::NotIndexed { .. })
    ));
}

// ---- reads -------------------------------------------------------------------------------------------------

#[test]
fn the_content_hash_equals_reflow2s_for_each_record_of_a_sample() {
    // Expected values computed outside Rust: SHA-256 of the properties as compact JSON with sorted keys.
    let design = design();
    let mut b = batch(&design);
    b.put_record(
        "Requirement",
        "req:a",
        props! {"name" => "Auth", "statement" => "Users sign in."},
        Expect::New,
    )
    .unwrap();
    b.put_record(
        "Requirement",
        "req:b",
        props! {"name" => "Ünïcode — dash", "statement" => "中文 text", "status" => "accepted", "priority" => "high"},
        Expect::New,
    )
    .unwrap();
    b.put_record(
        "DimensionAssessment",
        "dim:1",
        props! {"target_id" => "cmp:a", "dimension" => "reliability", "score" => 0.5, "confidence" => 1},
        Expect::New,
    )
    .unwrap();
    b.commit().unwrap();
    let view = design.view();
    let hash = |t: &str, id: &str| view.content_hash(t, id).unwrap().unwrap();
    assert_eq!(
        hash("Requirement", "req:a"),
        "sha256:3ba27fe880f5d1f6c8599c9f3b6edaf765f791326bae8cd2bec553c50516e1e9"
    );
    assert_eq!(
        hash("Requirement", "req:b"),
        "sha256:c33c4537b1c78c7f6c1b98580708c9ef83c25a2476ce90539ccefa128d54a7ed"
    );
    assert_eq!(
        hash("DimensionAssessment", "dim:1"),
        "sha256:afd0c4564a1223df67697c59c9dca9bc05ae094995dbec90aa2fb7b23ef642c9"
    );
    let mut lists = Properties::new();
    lists.insert("name".into(), "Lists".into());
    lists.insert("tags".into(), Value::List(vec!["a".into(), "b".into()]));
    lists.insert("flag".into(), true.into());
    lists.insert("nothing".into(), Value::Null);
    lists.insert("n".into(), Value::Int(-42));
    assert_eq!(
        content_hash(&lists),
        "sha256:1afbc31a6942fc8c4528ce07c2d06eb89d0e7a05a6b37938c78aab6f2613a887"
    );
}

#[test]
fn a_read_counter_counts_each_ask_and_a_stop_signal_stops_a_stream() {
    let design = design();
    let mut b = batch(&design);
    for i in 0..600 {
        b.put_record("Requirement", &format!("req:{i:03}"), req("R"), Expect::New)
            .unwrap();
    }
    b.commit().unwrap();
    let counter = ReadCounter::new();
    let view = design.view().with_counter(counter.clone());
    view.record("Requirement", "req:001").unwrap();
    view.record_by_id("req:002").unwrap();
    assert_eq!(counter.total(), 2);
    assert_eq!(counter.get(ReadKind::Record), 1);

    let stop = StopSignal::new();
    let view = design.view().with_stop(stop.clone());
    let mut stream = view.records_of_type("Requirement").unwrap();
    assert!(stream.next().unwrap().is_ok());
    stop.raise();
    assert!(matches!(stream.next(), Some(Err(GraphError::Stopped))));
}

/// What a call puts beside a view or a batch is met by whoever reads through it, and by nobody who reads the design
/// another way, before or after; nothing of it is written.
#[test]
fn what_is_put_beside_a_view_or_a_batch_is_that_ones_alone() {
    let design = design();
    let said = |reader: &dyn Reader| reader.beside().and_then(|b| b.get::<u8>().copied());
    let view = design.view().with_beside(Beside::of(7_u8));
    assert_eq!(said(&view), Some(7));
    assert_eq!(said(&view.with_stop(StopSignal::new())), Some(7));
    assert_eq!(view.beside().unwrap().get::<u16>(), None, "of another type");
    assert_eq!(said(&design.view()), None);
    let mut b = batch(&design);
    assert_eq!(said(&b), None);
    b.set_beside(Beside::of(8_u8));
    b.put_record("Requirement", "req:1", req("R"), Expect::New)
        .unwrap();
    assert_eq!(said(&b), Some(8));
    b.commit().unwrap();
    assert_eq!(said(&design.view()), None);
    assert_eq!(said(&batch(&design)), None);
}

/// A stop signal with a time of its own (interface 3, section 3): it is raised of itself once the time has passed and
/// stops a stream as one raised by hand does; it says so only when a reader asked after that, so what was read to its
/// end before is known to be whole; raising the signal it was made from raises it, and its time raises nothing else.
#[test]
fn a_stop_signal_with_a_time_stops_a_stream_once_it_has_passed_and_says_whether_it_did() {
    let design = design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    let call = StopSignal::new();
    let past = std::time::Instant::now();
    let later = past + std::time::Duration::from_secs(600);
    let read = |signal: &StopSignal| {
        let view = design.view().with_stop(signal.clone());
        view.records_of_type("Requirement").unwrap().next()
    };
    let timed = call.with_time(later);
    assert!(matches!(read(&timed), Some(Ok(_))));
    assert!(!timed.time_stopped_it());
    let ended = call.with_time(past);
    assert!(!ended.time_stopped_it(), "nobody has asked it since");
    assert!(matches!(read(&ended), Some(Err(GraphError::Stopped))));
    assert!(ended.time_stopped_it() && ended.clone().time_stopped_it());
    assert!(
        !call.is_raised() && !timed.is_raised(),
        "it raised no other"
    );
    call.raise();
    assert!(timed.is_raised() && !timed.time_stopped_it());
}

/// A stop signal put around a batch (interface 3, section 3; interface 9, rule 7): once raised, the next pull on a
/// stream of the batch, and of the view it writes over, ends with "stopped", and the batch answers that it is
/// stopped. Before it is raised, both read as they would with none.
#[test]
fn a_stop_signal_put_around_a_batch_stops_its_streams_and_the_view_it_writes_over() {
    let design = design();
    let mut b = batch(&design);
    for i in 0..10 {
        b.put_record("Requirement", &format!("req:{i:03}"), req("R"), Expect::New)
            .unwrap();
    }
    b.commit().unwrap();

    let mut b = batch(&design);
    assert!(!b.is_stopped(), "a batch with no signal around it");
    let stop = StopSignal::new();
    b.set_stop(stop.clone());
    assert!(!b.is_stopped(), "a signal not yet raised");
    assert_eq!(b.records_of_type("Requirement").unwrap().count(), 10);
    let mut stream = b.records_of_type("Requirement").unwrap();
    let mut before = b
        .view_before_writes()
        .records_of_type("Requirement")
        .unwrap();
    assert!(stream.next().unwrap().is_ok());
    assert!(before.next().unwrap().is_ok());
    stop.raise();
    assert!(b.is_stopped());
    assert!(b.view_before_writes().is_stopped());
    assert!(matches!(stream.next(), Some(Err(GraphError::Stopped))));
    assert!(matches!(before.next(), Some(Err(GraphError::Stopped))));
    drop((stream, before));
    b.discard();
}
