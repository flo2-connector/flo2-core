//! What a person's own design pins, read from the exports it names: when a file is read again, and what a failure below
//! comes to.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use callpath::Folders;
use callpath::session::Stop;
use hub::finder::{Finder as _, NotFound};
use serde_json::json;

use super::stand_in::{Held, StandIn, Whole, put_at};
use super::{Folder, args};
use crate::below::Design as _;
use crate::export_files::look;
use crate::exports::{Bounds, Exports, Finder, MOST};
use crate::local::{Making, OwnDesign};

const ONE: &str = "bbbbbbbbbbbbbbbb";
const TWO: &str = "cccccccccccccccc";

/// Files taken at their word at once.
fn exports(below: &StandIn) -> Arc<Exports<StandIn>> {
    let bounds = Bounds {
        settles: Duration::ZERO,
        quiet: Duration::ZERO,
        ..Bounds::default()
    };
    Arc::new(Exports::within(below.clone(), bounds))
}

fn export(id: &str, says: &str) -> Held {
    Held {
        graph_id: id.to_string(),
        records: [("a".to_string(), says.to_string())].into(),
        ..Held::default()
    }
}

/// A design in the folder `here` that pins these, by the paths of their exports.
fn pinning(below: &StandIn, folder: &Folder, pins: &[(&str, &str)]) -> Arc<Whole> {
    let place = folder.store("here");
    let held = Held {
        graph_id: "aaaaaaaaaaaaaaaa".to_string(),
        pins: pins
            .iter()
            .map(|(id, path)| ((*id).to_string(), (*path).to_string()))
            .collect(),
        ..Held::default()
    };
    put_at(&place, &held);
    let own = OwnDesign::at_start(below.clone(), place, Making::Never, false).unwrap();
    own.for_call(false).unwrap().unwrap()
}

fn finder(
    here: &Arc<Whole>,
    exports: &Arc<Exports<StandIn>>,
    folder: &Folder,
    stop: Stop,
) -> Finder<StandIn> {
    Finder::for_call(
        Arc::clone(here),
        Arc::clone(exports),
        Folders {
            own: None,
            working: Some(folder.0.clone()),
        },
        stop,
    )
}

fn put(at: &Path, held: &Held) {
    std::fs::write(at, json!(held).to_string()).unwrap();
}

#[test]
fn a_pinned_design_is_read_from_its_export_and_again_only_when_the_file_changed() {
    let (below, folder) = (StandIn::default(), Folder::new("pinned"));
    put(&folder.at("one.json"), &export(ONE, "It opens."));
    let here = pinning(&below, &folder, &[(ONE, "one.json")]);
    let kept = exports(&below);
    let finder = finder(&here, &kept, &folder, Stop::default());
    assert!(finder.is_here("aaaaaaaaaaaaaaaa") && !finder.is_here(ONE));
    assert_eq!(finder.pins().unwrap().unwrap().pinned.len(), 1);
    assert_eq!(finder.find(ONE, None).unwrap().design().id(), ONE);
    let (reads, made) = (below.asked("read_export"), below.asked("put_into"));
    assert_eq!(made, 1);
    for _ in 0..3 {
        finder.find(ONE, None).unwrap();
        let said = finder.exports().unwrap().read("one.json").unwrap();
        assert_eq!(said.graph_id, ONE);
    }
    assert_eq!(
        (below.asked("read_export"), below.asked("put_into")),
        (reads, made),
        "the file is as it was"
    );
    put(
        &folder.at("one.json"),
        &export(ONE, "It shuts, now and then."),
    );
    finder.find(ONE, None).unwrap();
    assert!(below.asked("read_export") > reads);
    assert_eq!(below.asked("put_into"), made + 1);
    assert_eq!(kept.remembered(), 1);
    kept.let_go();
    assert_eq!(kept.remembered(), 0);
}

#[test]
fn a_folder_is_read_as_one_export() {
    let (below, folder) = (StandIn::default(), Folder::new("pinned-folder"));
    let at = folder.at("one");
    std::fs::create_dir_all(at.join("nodes/Need")).unwrap();
    put(&at.join("design.json"), &export(ONE, "It opens."));
    std::fs::write(at.join("nodes/Need/b.json"), r#""It shuts.""#).unwrap();
    let here = pinning(&below, &folder, &[(ONE, "one")]);
    let finder = finder(&here, &exports(&below), &folder, Stop::default());
    let said = finder.exports().unwrap().read("one").unwrap();
    assert_eq!(said.ids.len(), 2, "{said:?}");
    assert_eq!(finder.find(ONE, None).unwrap().design().id(), ONE);
    std::fs::write(at.join("nodes/Need/b.json"), "no text").unwrap();
    let why = finder.find(ONE, None).unwrap_err();
    assert!(why.words().contains("nodes/Need/b.json"), "{why:?}");
}

/// What the call is told where the file is not there, is no export, holds another design, or its design cannot be made
/// below; and nothing is found that the design does not pin.
#[test]
fn what_cannot_be_read_is_named_with_why() {
    let (below, folder) = (StandIn::default(), Folder::new("unread"));
    std::fs::write(folder.at("no-export.json"), "It opens.").unwrap();
    put(&folder.at("two.json"), &export(TWO, "It opens."));
    put(
        &folder.at("fails.json"),
        &export("ffffffffffffffff", "It opens."),
    );
    let here = pinning(
        &below,
        &folder,
        &[
            ("1111111111111111", "nothing.json"),
            ("2222222222222222", "no-export.json"),
            ("3333333333333333", "two.json"),
            ("ffffffffffffffff", "fails.json"),
        ],
    );
    let finder = finder(&here, &exports(&below), &folder, Stop::default());
    for (id, says) in [
        ("1111111111111111", "nothing.json"),
        ("2222222222222222", "no-export.json"),
        ("3333333333333333", TWO),
    ] {
        let why = finder.find(id, None).unwrap_err();
        assert!(matches!(why, NotFound::NotRead { .. }), "{id}: {why:?}");
        assert!(why.words().contains(says), "{id}: {why:?}");
    }
    for ask in ["open", "put_together", "put_into"] {
        below.fail(ask, "the memory said no");
        let why = finder.find("ffffffffffffffff", None).unwrap_err();
        assert!(why.words().contains("the memory said no"), "{ask}: {why:?}");
        below.mend(ask);
        put(
            &folder.at("fails.json"),
            &export("ffffffffffffffff", &format!("It opens after {ask}.")),
        );
    }
    finder.find("ffffffffffffffff", None).unwrap();
    assert!(finder.find(TWO, None).is_err(), "it pins no such design");
    below.fail("pins", "the design said no");
    assert_eq!(finder.pins().unwrap().unwrap_err(), "the design said no");
}

#[test]
fn a_stopped_call_reads_no_export() {
    let (below, folder) = (StandIn::default(), Folder::new("stopped"));
    put(&folder.at("one.json"), &export(ONE, "It opens."));
    let here = pinning(&below, &folder, &[(ONE, "one.json")]);
    let stop = Stop::default();
    stop.raise();
    let finder = finder(&here, &exports(&below), &folder, stop);
    finder.find(ONE, None).unwrap_err();
    assert_eq!(below.asked("read_export"), 0);
}

/// A call on a person's own machine is handed this finder, and what was read is kept with the design till it is closed.
#[test]
fn a_call_finds_what_its_design_pins_and_closing_the_design_lets_it_go() {
    let (below, folder) = (StandIn::default(), Folder::new("by-a-call"));
    put(&folder.at("one.json"), &export(ONE, "It opens."));
    drop(pinning(&below, &folder, &[(ONE, "one.json")]));
    let place = folder.store("here");
    let own = OwnDesign::at_start(below.clone(), place.clone(), Making::Never, false).unwrap();
    let mut connection = crate::session::own_machine(false, false);
    connection.working_folder = Some(folder.0.clone());
    let asking = crate::local::Asking {
        place: &place,
        connection: &connection,
        facts: &crate::session::facts_on_own_machine(None),
        counts: &callpath::session::Counts::default(),
    };
    let find =
        |id: &str| crate::local::call(&own, "find", args(json!({"design": id})), &asking).unwrap();
    assert_eq!(find(ONE).structured_content.unwrap(), json!({"found": ONE}));
    assert_eq!(find(TWO).is_error, Some(true));
    own.close().unwrap();
    assert!(!below.is_open(&place));
}

/// What a look at an export says of it: a file or a folder, and whether what is at the path has been at rest long enough
/// for its times to show the next change.
#[test]
fn a_look_tells_a_folder_from_a_file_and_one_at_rest_from_one_just_changed() {
    let folder = Folder::new("look");
    let file = folder.at("one.json");
    put(&file, &export(ONE, "It opens."));
    let (now, stop) = (std::time::SystemTime::now(), Stop::default());
    let seen = look(&file, MOST, &stop).unwrap();
    assert!(!seen.is_a_folder());
    let settles = Duration::from_secs(2);
    assert!(!seen.mark.still(now, settles));
    assert!(seen.mark.still(now + Duration::from_secs(10), settles));
    std::fs::create_dir_all(folder.at("two/nodes")).unwrap();
    put(&folder.at("two/design.json"), &export(TWO, "It shuts."));
    assert!(look(&folder.at("two"), MOST, &stop).unwrap().is_a_folder());
    look(&folder.at("nothing"), MOST, &stop).unwrap_err();
}

/// A pin's path is read from the design's own folder, wherever the session works, and from the session's folder where the
/// design's own holds nothing there; and the end of a path from another machine's root is looked for in the design's own.
#[test]
fn a_pins_path_is_read_from_the_designs_own_folder_and_then_from_the_sessions() {
    let (below, folder) = (StandIn::default(), Folder::new("own-folder"));
    for name in ["here/designs", "elsewhere/designs"] {
        std::fs::create_dir_all(folder.at(name)).unwrap();
    }
    put(
        &folder.at("here/designs/one.json"),
        &export(ONE, "Its own."),
    );
    put(
        &folder.at("elsewhere/designs/one.json"),
        &export(TWO, "Another."),
    );
    put(
        &folder.at("elsewhere/designs/two.json"),
        &export(TWO, "Another."),
    );
    let away = "/another/machine/hub/designs/one.json";
    let pins = [
        (ONE, "designs/one.json"),
        (TWO, "designs/two.json"),
        ("3333333333333333", away),
    ];
    drop(pinning(&below, &folder, &pins));
    let place = folder.store("here");
    assert_eq!(
        crate::making::own_folder(&place),
        Some(std::fs::canonicalize(folder.at("here")).unwrap())
    );
    let own = OwnDesign::at_start(below.clone(), place.clone(), Making::Never, false).unwrap();
    let mut connection = crate::session::own_machine(false, false);
    connection.working_folder = Some(folder.at("elsewhere"));
    let asking = crate::local::Asking {
        place: &place,
        connection: &connection,
        facts: &crate::session::facts_on_own_machine(None),
        counts: &callpath::session::Counts::default(),
    };
    for id in [ONE, TWO] {
        let found = crate::local::call(&own, "find", args(json!({"design": id})), &asking).unwrap();
        assert_eq!(found.structured_content.unwrap(), json!({"found": id}));
    }
    let finder = Finder::for_call(
        own.for_call(false).unwrap().unwrap(),
        exports(&below),
        Folders {
            own: crate::making::own_folder(&place),
            working: connection.working_folder.clone(),
        },
        Stop::default(),
    );
    let files = finder.exports().unwrap();
    assert_eq!(files.in_its_own_folder(away), ["designs/one.json"]);
    assert!(
        files.in_its_own_folder("designs/one.json").is_empty(),
        "no root of a disk"
    );
    assert_eq!(
        files.in_its_own_folder("/a/designs/../designs/one.json"),
        ["designs/one.json"]
    );
    assert!(
        files
            .in_its_own_folder("/another/machine/none.json")
            .is_empty()
    );
}
