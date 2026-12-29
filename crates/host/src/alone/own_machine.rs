//! A person's own design: when it is made, opened and closed, and one call on it.

use std::path::Path;

use callpath::session::Counts;
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};

use super::stand_in::{Held, StandIn, held_at, put_at};
use super::{Folder, args, named};
use crate::below::Design as _;
use crate::local::{Asking, Closing, Making, NotOpened, OwnDesign, call};
use crate::session::{facts_on_own_machine, own_machine};

fn waiting(below: &StandIn, place: &Path, making: Making, read_only: bool) -> OwnDesign<StandIn> {
    OwnDesign::waiting(below.clone(), place.to_path_buf(), making, read_only)
}

fn ask(own: &OwnDesign<StandIn>, tool: &str, given: Value) -> Result<CallToolResult, ErrorData> {
    let asking = Asking {
        place: Path::new("the/place/given"),
        connection: &own_machine(false, false),
        facts: &facts_on_own_machine(None),
        counts: &Counts::default(),
    };
    call(own, tool, args(given), &asking)
}

fn words(answer: &CallToolResult) -> String {
    json!(answer.content).to_string()
}

#[test]
fn a_read_makes_no_design_the_first_write_makes_it_and_a_later_start_finds_it() {
    let (below, folder) = (StandIn::default(), Folder::new("first-write"));
    let place = folder.store("one");
    let own = waiting(&below, &place, Making::AtFirstWrite, false);
    own.open_now(false).unwrap();
    assert!(!own.is_open());
    let read = ask(&own, "read", json!({"key": "a"})).unwrap();
    assert_eq!(read.is_error, Some(true));
    let said = words(&read);
    assert!(
        said.contains("There is no design at the/place/given yet") && said.contains("first write"),
        "{said}"
    );
    // One refused before it needs a design makes none either.
    let typo = ask(&own, "write", json!({"typo": 1})).unwrap();
    assert_eq!(typo.is_error, Some(true));
    assert!(!own.is_open() && !place.exists());

    ask(&own, "write", json!({"key": "a", "text": "It opens."})).unwrap();
    assert!(own.is_open());
    let id = named(&place);
    assert_eq!(held_at(&place).unwrap().graph_id, id);
    own.close().unwrap();
    assert!(!below.is_open(&place));
    own.close().unwrap();

    let own =
        OwnDesign::at_start(below.clone(), place.clone(), Making::AtFirstWrite, false).unwrap();
    let read = ask(&own, "read", json!({"key": "a"})).unwrap();
    let said = read.structured_content.unwrap();
    assert_eq!(said, json!({"id": id, "text": "It opens."}));
}

#[test]
fn a_program_that_may_not_make_one_makes_none_and_says_so() {
    let (below, folder) = (StandIn::default(), Folder::new("never"));
    let place = folder.store("one");
    let own = waiting(&below, &place, Making::Never, true);
    own.open_now(false).unwrap();
    assert!(own.for_call(true).unwrap().is_none());
    let write = ask(&own, "write", json!({"key": "a", "text": "It opens."})).unwrap();
    assert!(words(&write).contains("nothing will make one"));
    assert!(!place.exists());
}

/// What an open comes to, by what is below: held by another process is told apart from every other failure, since a
/// holder waits for the one and not for the other.
#[test]
fn a_store_another_process_holds_is_told_apart_from_one_that_fails() {
    let (below, folder) = (StandIn::default(), Folder::new("held"));
    folder.design(&below, "one");
    let place = folder.store("one");
    let first = waiting(&below, &place, Making::Never, false);
    first.open_now(false).unwrap();
    let second = waiting(&below, &place, Making::Never, false);
    let held = second.open_now(false).unwrap_err();
    assert!(matches!(&held, NotOpened::Held(_)), "{held:?}");
    assert!(held.words().contains("could not be opened"));
    first.close().unwrap();
    for ask in ["look_first", "open", "put_together"] {
        below.fail(ask, "the disk said no");
        let failed = second.open_now(false).unwrap_err();
        assert!(
            matches!(&failed, NotOpened::Failed(why) if why.contains("the disk said no")),
            "{ask}: {failed:?}"
        );
        below.mend(ask);
        assert!(!below.is_open(&place), "{ask}");
    }
    second.open_now(false).unwrap();
}

/// A first write that meets another program making the design at the same place waits, and is written into the design
/// that one made: none is made twice, and no write is refused for having come second (F-001).
#[test]
fn a_first_write_beside_another_waits_and_goes_into_the_design_that_one_made() {
    let (below, folder) = (StandIn::default(), Folder::new("beside"));
    let place = folder.store("one");
    let second = waiting(&below, &place, Making::AtFirstWrite, false);
    second.open_now(false).unwrap();
    // The first has made it by the time the second writes, and holds it a while longer.
    let id = folder.design(&below, "one");
    let first = waiting(&below, &place, Making::Never, false);
    first.open_now(false).unwrap();
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(200));
        first.close().unwrap();
    });
    let written = second.for_call(true).unwrap().unwrap();
    letting_go.join().unwrap();
    assert_eq!(written.id(), id);
    assert_eq!(named(&place), id);
}

/// A store in which nothing was ever written holds no design: a read says there is none, and the first write, or a start
/// that makes one, makes the design there.
#[test]
fn a_store_whose_maker_was_stopped_before_the_first_record_gets_its_design() {
    let (below, folder) = (StandIn::default(), Folder::new("nothing-written"));
    for (name, making) in [("write", Making::AtFirstWrite), ("start", Making::AtStart)] {
        let place = folder.store(name);
        put_at(&place, &Held::default());
        let reader = waiting(&below, &place, Making::Never, true);
        reader.open_now(false).unwrap();
        assert!(!reader.is_open() && !below.is_open(&place), "{name}");
        let own = waiting(&below, &place, making, false);
        own.open_now(making == Making::AtStart).unwrap();
        assert_eq!(own.is_open(), making == Making::AtStart, "{name}");
        let id = own.for_call(true).unwrap().unwrap().id();
        assert_eq!(named(&place), id, "{name}");
        assert_eq!(held_at(&place).unwrap().graph_id, id, "{name}");
    }
}

/// Programs take turns at opening a design: one that is opening it or making it is waited for, so that nobody looks at
/// a design half made and takes it for another program's. A turn ends with the opening, and one that cannot be taken at
/// all stops nothing.
#[test]
fn a_design_is_opened_and_made_in_turn_and_the_turn_ends_with_the_opening() {
    let (below, folder) = (StandIn::default(), Folder::new("turns"));
    let id = folder.design(&below, "one");
    let place = folder.store("one");
    let file = place.with_extension("turn");
    let another = std::fs::File::create(&file).unwrap();
    another.try_lock().unwrap();
    let own = waiting(&below, &place, Making::AtFirstWrite, false).in_turn(file.clone());
    let opens = below.asked("open");
    let held = own.open_now(false).unwrap_err();
    assert!(matches!(&held, NotOpened::Held(_)), "{held:?}");
    assert!(held.words().contains("another process is opening it"));
    assert_eq!(below.asked("open"), opens, "the store was not looked at");
    another.unlock().unwrap();
    own.open_now(false).unwrap();
    another
        .try_lock()
        .expect("the turn is over while the design is open");
    own.close().unwrap();

    // A first write waits for the turn too, and makes the design once it has it.
    let new = folder.store("new");
    let first = waiting(&below, &new, Making::AtFirstWrite, false).in_turn(file);
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(held_at(&new).is_none(), "nothing is made out of turn");
        another.unlock().unwrap();
    });
    assert!(first.for_call(true).unwrap().is_some());
    letting_go.join().unwrap();

    let nowhere = folder.store("no/such/folder").join("turn");
    let without = waiting(&below, &place, Making::Never, false).in_turn(nowhere);
    without.open_now(false).unwrap();
    assert_eq!(without.for_call(false).unwrap().unwrap().id(), id);
}

/// The store's own record is the truth: a file that names another id is refused, and one that is missing is written from
/// the record, but not by a program that is for reading only.
#[test]
fn the_identity_file_is_held_to_the_record_and_written_from_it_when_it_is_missing() {
    let (below, folder) = (StandIn::default(), Folder::new("identity"));
    let id = folder.design(&below, "one");
    let place = folder.store("one");
    let file = crate::making::identity_path(&place);
    let note = crate::making::export_note_path(&place);
    assert_eq!(note.parent(), file.parent(), "both are beside the store");
    assert!(note.to_string_lossy().ends_with(".export.json"), "{note:?}");
    std::fs::remove_file(&file).unwrap();
    let looks = below.asked("look_first");
    let reading = waiting(&below, &place, Making::Never, true);
    reading.open_now(false).unwrap();
    assert!(!file.exists());
    assert_eq!(below.asked("look_first"), looks, "nothing is to be written");
    reading.close().unwrap();
    let writing = waiting(&below, &place, Making::Never, false);
    writing.open_now(false).unwrap();
    assert_eq!(named(&place), id);
    writing.close().unwrap();
    let another = Held {
        graph_id: "ffffffffffffffff".to_string(),
        ..held_at(&place).unwrap()
    };
    put_at(&place, &another);
    let why = writing.open_now(false).unwrap_err().words();
    assert!(
        why.contains(&id) && why.contains("ffffffffffffffff"),
        "{why}"
    );
    assert_eq!(named(&place), id, "the file is never rewritten");
}

#[test]
fn a_design_a_call_holds_is_not_closed_and_a_close_that_fails_is_said() {
    let (below, folder) = (StandIn::default(), Folder::new("busy"));
    folder.design(&below, "one");
    let place = folder.store("one");
    let own = waiting(&below, &place, Making::Never, false);
    assert_eq!(own.try_close(), Closing::NothingOpen);
    own.open_now(false).unwrap();
    let held = own.for_call(false).unwrap();
    assert_eq!(own.try_close(), Closing::Busy);
    assert!(own.is_open(), "and it goes on being served");
    drop(held);
    assert_eq!(own.try_close(), Closing::Closed);
    assert!(!below.is_open(&place));
    for ask in ["take_apart", "close"] {
        own.open_now(false).unwrap();
        below.fail(ask, "the disk said no");
        let said = own.try_close();
        assert!(
            matches!(&said, Closing::Failed(why) if why.contains("the disk said no")),
            "{ask}: {said:?}"
        );
        own.open_now(false).unwrap();
        assert!(own.close().unwrap_err().contains("the disk said no"));
        below.mend(ask);
    }
    own.open_now(false).unwrap();
    let held = own.for_call(false).unwrap();
    assert_eq!(own.close().unwrap_err(), "a call still holds the design");
    drop(held);
}

/// A call's answers pass through as they are: refused before it ran, refused as it ran, and answered. An import that
/// gives the design another id has the identity file follow it.
#[test]
fn a_calls_answer_is_handed_back_and_an_import_is_followed_by_the_identity_file() {
    let (below, folder) = (StandIn::default(), Folder::new("calls"));
    let id = folder.design(&below, "one");
    let place = folder.store("one");
    let own = waiting(&below, &place, Making::Never, false);
    own.open_now(false).unwrap();
    let unknown = ask(&own, "nothing", json!({})).unwrap_err();
    assert_eq!(unknown.message, "no tool here is called nothing");
    let refused = ask(&own, "write", json!({"key": "a"})).unwrap_err();
    assert_eq!(refused.message, "a record says something");
    let none = ask(&own, "read", json!({"key": "a"})).unwrap();
    assert!(words(&none).contains("there is no such record"));
    let document = json!({"graph_id": "bbbbbbbbbbbbbbbb", "name": "Another", "version": 1});
    ask(&own, "import_graph", json!({"document": document})).unwrap();
    assert_ne!(named(&place), id);
    assert_eq!(named(&place), "bbbbbbbbbbbbbbbb");
    let now = own.for_call(false).unwrap().unwrap();
    assert_eq!((now.id(), now.name()), (named(&place), "Another".into()));
    drop(now);
    own.close().unwrap();
    waiting(&below, &place, Making::Never, false)
        .open_now(false)
        .unwrap();
}
