//! The two times `graph` keeps beside a record's creation and last change (interface 3, section 3 and rule 9;
//! detailed design 3, "When a record's words last changed, and when it last answered"): when its words last
//! changed, and when it last answered. Each check runs on both store backends.
//!
//! - A record first written gets its words time; a write that changes a status or another property that is not
//!   full-text leaves it alone; a write that changes a full-text property moves it, and so does a wording that
//!   returns to an earlier one.
//! - Marking an answer writes the answer time and nothing else: no entry in the commit's list of changes, no record
//!   named, the content hash and the other times as they were. It is written again on every ask.
//! - Neither time goes back: with the clock set back, and across a close and an open, each write's time is later
//!   than every one before it, while the two older times follow the clock as they always did.
//! - An import brings both times back, and the design's newest is raised to them.

mod common;

use std::sync::Arc;
use std::time::Duration;

use common::{Backend, batch, entries, on_both_backends, req};
use graph::{
    Change, Design, Expect, GraphError, ImportedTimes, Reader, StampOrigin, Stamps, WriterFacts,
    format_stamp_time, props,
};

fn stamps(design: &Design, id: &str) -> Stamps {
    design
        .view()
        .stamps("Requirement", id)
        .unwrap()
        .expect("the record is there")
}

/// Set the design's clock to one time, whatever is asked of it.
fn clock_at(design: &Design, time: &str) {
    let time = time.to_string();
    design.set_clock(Arc::new(move || time.clone()));
}

fn a_record_first_written_gets_its_words_time_and_only_a_change_of_its_words_moves_it(
    backend: Backend,
) {
    let design = backend.design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    let made = stamps(&design, "req:a");
    assert_eq!(
        made.words, made.created,
        "nothing newer held: the clock's time"
    );
    assert_eq!(made.answered, None);

    // A status, a priority: the record changed, its words did not.
    let mut b = batch(&design);
    b.change_record(
        "Requirement",
        "req:a",
        props! {"status" => "accepted", "priority" => "high"},
        &[],
    )
    .unwrap();
    let receipt = b.commit().unwrap();
    assert_eq!(receipt.changes.entries.len(), 1);
    let after_status = stamps(&design, "req:a");
    assert!(after_status.changed > made.changed);
    assert_eq!(after_status.words, made.words);

    // A link drawn from it changes nothing of the record.
    let mut b = batch(&design);
    b.put_record("Requirement", "req:b", req("B"), Expect::New)
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:a",
        "Requirement",
        "req:b",
        props! {},
    )
    .unwrap();
    b.commit().unwrap();
    assert_eq!(stamps(&design, "req:a"), after_status);

    // A full-text property: the words time moves, by a put of the whole record as by a change of one property.
    let mut b = batch(&design);
    b.change_record(
        "Requirement",
        "req:a",
        props! {"statement" => "A holds, within two seconds."},
        &[],
    )
    .unwrap();
    b.commit().unwrap();
    let reworded = stamps(&design, "req:a");
    assert!(reworded.words > after_status.words);
    assert_eq!(reworded.words, reworded.changed);

    // The wording returns to the earlier one: the words changed again, and the time moves again.
    let mut b = batch(&design);
    b.change_record(
        "Requirement",
        "req:a",
        props! {"statement" => "A holds."},
        &[],
    )
    .unwrap();
    b.commit().unwrap();
    let returned = stamps(&design, "req:a");
    assert!(returned.words > reworded.words);

    // The same words written again change nothing, and no time moves.
    let mut b = batch(&design);
    b.change_record(
        "Requirement",
        "req:a",
        props! {"statement" => "A holds."},
        &[],
    )
    .unwrap();
    assert!(!b.commit().unwrap().committed);
    assert_eq!(stamps(&design, "req:a"), returned);

    // A full-text property and another in one write: one new time for the words.
    let mut b = batch(&design);
    b.change_record(
        "Requirement",
        "req:a",
        props! {"name" => "A, renamed", "priority" => "low"},
        &[],
    )
    .unwrap();
    b.commit().unwrap();
    assert!(stamps(&design, "req:a").words > returned.words);
}

fn marking_an_answer_writes_its_time_and_nothing_else_and_makes_no_entry_in_the_list(
    backend: Backend,
) {
    let design = backend.design();
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    let made = stamps(&design, "req:a");
    let hash = design.view().content_hash("Requirement", "req:a").unwrap();
    let commit = design.view().commit_number().get();

    let mut b = batch(&design);
    b.mark_answered("Requirement", "req:a").unwrap();
    assert!(
        b.records_named().is_empty(),
        "no record is named for the writer"
    );
    // The batch reads its own mark.
    assert!(
        b.stamps("Requirement", "req:a")
            .unwrap()
            .unwrap()
            .answered
            .is_some()
    );
    let receipt = b.commit().unwrap();
    assert!(receipt.committed, "the time is stored");
    assert_eq!(receipt.commit.get(), commit + 1);
    assert_eq!(
        entries(&receipt.changes),
        Vec::<String>::new(),
        "no property changed"
    );
    let marked = stamps(&design, "req:a");
    assert!(marked.answered > made.words);
    assert_eq!(
        (
            &marked.created,
            &marked.changed,
            &marked.words,
            marked.origin
        ),
        (&made.created, &made.changed, &made.words, made.origin)
    );
    assert_eq!(
        design.view().content_hash("Requirement", "req:a").unwrap(),
        hash
    );

    // Marked again with nothing else changed: the time moves again.
    let mut b = batch(&design);
    b.mark_answered("Requirement", "req:a").unwrap();
    assert!(b.commit().unwrap().changes.entries.is_empty());
    let again = stamps(&design, "req:a");
    assert!(again.answered > marked.answered);

    // In one batch with a change of the record: one entry, for the change, and both times written.
    let mut b = batch(&design);
    b.mark_answered("Requirement", "req:a").unwrap();
    b.change_record("Requirement", "req:a", props! {"status" => "accepted"}, &[])
        .unwrap();
    let receipt = b.commit().unwrap();
    assert_eq!(
        receipt.changes.entries,
        vec![Change::RecordChanged {
            record_type: "Requirement".into(),
            id: "req:a".into(),
            properties: vec!["status".into()],
        }]
    );
    let both = stamps(&design, "req:a");
    assert!(both.answered > again.answered && both.changed > again.changed);
    assert_eq!(both.words, made.words);

    // A mark gone back on is not written; a record that is not there, and a type not known, are refused.
    let mut b = batch(&design);
    let mark = b.mark();
    b.mark_answered("Requirement", "req:a").unwrap();
    b.go_back(&mark);
    assert!(matches!(
        b.mark_answered("Requirement", "req:nobody"),
        Err(GraphError::DoesNotExist { .. })
    ));
    assert!(matches!(
        b.mark_answered("Nothing", "req:a"),
        Err(GraphError::RecordTypeNotKnown(_))
    ));
    assert!(!b.commit().unwrap().committed);
    assert_eq!(stamps(&design, "req:a"), both);
}

fn with_the_clock_set_back_the_two_newer_times_still_go_forward_and_the_older_two_follow_the_clock(
    backend: Backend,
) {
    let design = backend.design();
    let noon = format_stamp_time(1_796_515_200 + 12 * 3600, 0);
    let morning = format_stamp_time(1_796_515_200 + 6 * 3600, 0);
    clock_at(&design, &noon);
    let mut b = batch(&design);
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    b.put_record("Requirement", "req:b", req("B"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    let a = stamps(&design, "req:a");
    let made_b = stamps(&design, "req:b");
    assert_eq!(a.words.as_deref(), Some(noon.as_str()));
    // The clock stood still between the two: the second is one microsecond past the first.
    assert_eq!(
        made_b.words,
        Some(format_stamp_time(1_796_515_200 + 12 * 3600, 1))
    );
    assert_eq!(
        made_b.created.as_deref(),
        Some(noon.as_str()),
        "the older times are the clock's"
    );

    // The clock goes back six hours. An answer on one record and a change of words on the other are each later
    // than everything before them; the time of the last change follows the clock back, as it always did.
    clock_at(&design, &morning);
    let mut b = batch(&design);
    b.mark_answered("Requirement", "req:a").unwrap();
    b.change_record(
        "Requirement",
        "req:b",
        props! {"statement" => "B holds, still."},
        &[],
    )
    .unwrap();
    b.commit().unwrap();
    let answered = stamps(&design, "req:a").answered;
    let b_now = stamps(&design, "req:b");
    assert!(answered > made_b.words);
    assert!(b_now.words > answered);
    assert_eq!(b_now.changed.as_deref(), Some(morning.as_str()));
    assert!(b_now.changed < b_now.created);

    // Closed and opened again, with the clock still back: what `meta` kept holds the next time forward too.
    let (design, _) = design.reopen();
    clock_at(&design, &morning);
    let mut b = batch(&design);
    b.mark_answered("Requirement", "req:b").unwrap();
    b.commit().unwrap();
    let later = stamps(&design, "req:b").answered;
    assert!(later > b_now.words);

    // A batch let go of keeps nothing: the next time is still past the newest one committed.
    let mut b = batch(&design);
    b.mark_answered("Requirement", "req:a").unwrap();
    b.discard();
    let mut b = batch(&design);
    b.mark_answered("Requirement", "req:a").unwrap();
    b.commit().unwrap();
    assert!(stamps(&design, "req:a").answered > later);

    // The clock ahead again: the clock's own time is taken.
    let evening = format_stamp_time(1_796_515_200 + 18 * 3600, 0);
    clock_at(&design, &evening);
    let mut b = batch(&design);
    b.mark_answered("Requirement", "req:a").unwrap();
    b.commit().unwrap();
    assert_eq!(
        stamps(&design, "req:a").answered.as_deref(),
        Some(evening.as_str())
    );
}

fn an_import_brings_both_times_back_and_raises_the_designs_newest_to_them(backend: Backend) {
    let design = backend.design();
    // The file's times are from a clock a year ahead of this design's.
    let ahead = |micros: u32| format_stamp_time(1_796_515_200 + 365 * 86_400, micros);
    let times = ImportedTimes {
        created: Some("2025-01-01T00:00:00.000000Z".into()),
        changed: Some("2025-02-01T00:00:00.000000Z".into()),
        words: Some(ahead(5)),
        answered: Some(ahead(9)),
    };
    let import = |design: &Design| {
        design
            .import_batch(Duration::from_secs(1), WriterFacts::nobody("a test"), false)
            .unwrap()
    };
    let mut b = import(&design);
    b.put_imported_record("Requirement", "req:x", req("X"), Some(times.clone()))
        .unwrap();
    // A file that knows neither newer time: a record new to the design gets none.
    let older_only = ImportedTimes {
        created: Some("2025-01-01T00:00:00.000000Z".into()),
        ..ImportedTimes::default()
    };
    b.put_imported_record("Requirement", "req:y", req("Y"), Some(older_only.clone()))
        .unwrap();
    b.put_imported_record("Requirement", "req:z", req("Z"), None)
        .unwrap();
    b.commit().unwrap();
    assert_eq!(
        stamps(&design, "req:x"),
        Stamps {
            created: times.created.clone(),
            changed: times.changed.clone(),
            words: times.words.clone(),
            answered: times.answered.clone(),
            origin: StampOrigin::Imported,
        }
    );
    for id in ["req:y", "req:z"] {
        let got = stamps(&design, id);
        assert_eq!((got.words, got.answered), (None, None), "{id}");
    }

    // The next write here is given a time past the newest the file brought, though this design's clock is a
    // year behind it; and so it is after a close and an open.
    let mut b = batch(&design);
    b.mark_answered("Requirement", "req:y").unwrap();
    b.commit().unwrap();
    assert_eq!(stamps(&design, "req:y").answered, Some(ahead(10)));
    let (design, _) = design.reopen();
    let mut b = batch(&design);
    b.change_record("Requirement", "req:z", props! {"name" => "Z, renamed"}, &[])
        .unwrap();
    b.commit().unwrap();
    let z = stamps(&design, "req:z");
    assert_eq!(z.words, Some(ahead(11)));
    assert!(z.changed < z.words, "the older time is this clock's");

    // The same file again, over records the design now holds: a file that brings neither newer time leaves the
    // ones a record has, and gives a new words time only where it changed the words.
    let mut b = import(&design);
    b.put_imported_record("Requirement", "req:y", req("Y"), Some(older_only.clone()))
        .unwrap();
    b.put_imported_record("Requirement", "req:z", req("Z"), None)
        .unwrap();
    b.commit().unwrap();
    assert_eq!(stamps(&design, "req:y").answered, Some(ahead(10)));
    let z = stamps(&design, "req:z");
    assert_eq!(
        (z.words, z.created, z.changed),
        (Some(ahead(12)), None, None),
        "its name went back to the file's: its words changed"
    );

    // A newer time in a file that does not read as a time is not believed: the words are taken as changed now,
    // and the answer is dropped.
    let mut b = import(&design);
    let unreadable = ImportedTimes {
        words: Some("2026-12-17".into()),
        answered: Some("yesterday".into()),
        ..ImportedTimes::default()
    };
    b.put_imported_record("Requirement", "req:x", req("X"), Some(unreadable))
        .unwrap();
    b.commit().unwrap();
    let x = stamps(&design, "req:x");
    assert_eq!((x.words, x.answered), (Some(ahead(13)), None));
}

/// A record an import makes that its file does not state, such as the snapshot of what it replaced, is written here and
/// now: it has the times of any write, and does not read as brought.
fn a_record_an_import_makes_itself_is_stamped_as_written_here(backend: Backend) {
    let design = backend.design();
    let mut b = design
        .import_batch(Duration::from_secs(1), WriterFacts::nobody("a test"), false)
        .unwrap();
    b.put_imported_record("Requirement", "req:x", req("X"), None)
        .unwrap();
    b.put_record("Requirement", "req:made", req("Made"), Expect::New)
        .unwrap();
    b.commit().unwrap();
    let brought = stamps(&design, "req:x");
    assert_eq!(
        (brought.created, brought.origin),
        (None, StampOrigin::Imported)
    );
    let made = stamps(&design, "req:made");
    assert_eq!(made.origin, StampOrigin::Written);
    assert!(made.created.is_some() && made.changed.is_some() && made.words.is_some());
}

fn a_property_under_either_newer_name_is_refused_in_words_of_its_own(backend: Backend) {
    let design = backend.design();
    let mut b = batch(&design);
    for name in ["server_words_changed_at", "server_answered_at"] {
        let mut given = req("A");
        given.insert(name.into(), "2026-12-17T09:00:00.000000Z".into());
        let refused = b
            .put_record("Requirement", "req:a", given, Expect::New)
            .unwrap_err();
        assert_eq!(
            refused.to_string(),
            format!(
                "Validation error on Requirement.{name}: REFUSED: `{name}` is a time flo2-core keeps itself, from \
                 its own clock, beside the two stamps reflow2 records, and a write cannot set or move it. Leave \
                 it out; date what you observed in the node's own fields (reported_at, valid_from, acted_at) \
                 instead."
            )
        );
    }
    b.put_record("Requirement", "req:a", req("A"), Expect::New)
        .unwrap();
    for name in ["server_words_changed_at", "server_answered_at"] {
        assert!(matches!(
            b.change_record("Requirement", "req:a", props! {name => "x"}, &[]),
            Err(GraphError::StampNamed { .. })
        ));
        assert!(matches!(
            b.change_record("Requirement", "req:a", props! {}, &[name.to_string()]),
            Err(GraphError::StampNamed { .. })
        ));
    }
    assert_eq!(
        (graph::STAMP_WORDS, graph::STAMP_ANSWERED),
        ("server_words_changed_at", "server_answered_at")
    );
    for name in [graph::STAMP_WORDS, graph::STAMP_ANSWERED] {
        assert!(graph::STAMP_NAMES.contains(&name));
    }
}

on_both_backends!(
    a_record_first_written_gets_its_words_time_and_only_a_change_of_its_words_moves_it,
    marking_an_answer_writes_its_time_and_nothing_else_and_makes_no_entry_in_the_list,
    with_the_clock_set_back_the_two_newer_times_still_go_forward_and_the_older_two_follow_the_clock,
    an_import_brings_both_times_back_and_raises_the_designs_newest_to_them,
    a_record_an_import_makes_itself_is_stamped_as_written_here,
    a_property_under_either_newer_name_is_refused_in_words_of_its_own,
);
