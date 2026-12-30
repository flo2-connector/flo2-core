//! `graph_report` with `page` (interface 10, section 11, "`graph_report`: the argument `page`"), over a picture handed to it:
//! what goes on the page, what is held back, which file is replaced, and what the reply says.

use std::path::PathBuf;

use checks::reports::drawn::{Drawn, Part, Said};
use checks::reports::open_now::{Item, LastMoved, Listed, Moved, OpenNow};
use graph::stand_in::StandInReader;
use hub::picture::{Picture, Pinned, Read, Shown};
use hub::place::Stands;
use serde_json::{Value, json};
use tools::answer::Answer;
use tools::served::Files;

use crate::stand_ins::{Way, call_by, data, holding};

/// The id of the design of these tests, and of two it pins.
const HERE: &str = "0123456789abcdef";
const DAM: &str = "1111111111111111";
const LOCK: &str = "2222222222222222";

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let at = std::env::temp_dir().join(format!(
            "flo2-core-tools-page-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&at).unwrap();
        Folder(at)
    }

    fn holds(&self) -> usize {
        std::fs::read_dir(&self.0).unwrap().count()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn said(id: &str, words: &str) -> Said {
    Said {
        id: id.into(),
        name: format!("name of {id}"),
        words: words.into(),
        accepted_on: Some("2026-05-06".into()),
    }
}

fn pin(id: &str, design: Option<&str>) -> Pinned {
    Pinned {
        id: id.into(),
        name: format!("name of {id}"),
        design: design.map(str::to_string),
        part_of: design.is_some(),
        uses: false,
    }
}

/// How the mill stands: a thing broken, and work that moved last long ago and lately.
fn stands() -> Stands {
    let moved = |on: &str| Moved {
        item: Item::default(),
        on: on.into(),
    };
    let broken = Item {
        id: "tst:secret-crack".into(),
        name: Some("A crack nobody is to hear of".into()),
    };
    Stands {
        open: OpenNow {
            broken: Listed {
                count: 4,
                first: vec![broken],
            },
            waiting: 3,
            moved: LastMoved::of(vec![moved("2026-12-20"), moved("2026-01-02")]),
            ..OpenNow::default()
        },
        unproven_capabilities: 2,
        unsurfaced_gaps: Some(5),
        structural_defects: None,
    }
}

/// A mill with a wheel and its axle, whose dam is a design of its own; the dam names a lock nobody read.
fn mill() -> Picture {
    let part = |id: &str, within: Option<&str>, told_in: &[&str]| Part {
        id: id.into(),
        name: format!("name of {id}"),
        purpose: "It turns.".into(),
        within: within.map(str::to_string),
        told_in: told_in.iter().map(ToString::to_string).collect(),
    };
    let own = Drawn {
        name: None,
        about: Some("A mill </script> on the river.".into()),
        parts: vec![
            part("cmp:axle", Some("cmp:wheel"), &[]),
            part("cmp:dam", None, &[DAM]),
            part("cmp:wheel", None, &[]),
        ],
        decided: vec![said("dec:oak", "Oak it is, and cmp:wheel is of ash.")],
        required: vec![said("req:grinds", "It grinds.")],
        ruled: vec![said("rul:oil", "Oil it daily.")],
    };
    let shown = |design: &str, name: &str, row, read| Shown {
        design: design.into(),
        name: name.into(),
        row,
        belongs_to_nothing: false,
        read,
        stands: (design == HERE).then(|| Box::new(stands())),
    };
    let dam = Drawn {
        decided: vec![said("dec:stone", "Of stone.")],
        ..Drawn::default()
    };
    Picture {
        designs: vec![
            shown(
                HERE,
                "The mill",
                Some(0),
                Read::Yes(
                    Box::new(own),
                    vec![pin("dep:dam", Some(DAM)), pin("dep:library", None)],
                ),
            ),
            shown(
                DAM,
                "The dam",
                Some(1),
                Read::Yes(Box::new(dam), vec![pin("dep:lock", Some(LOCK))]),
            ),
            shown(
                LOCK,
                "The lock",
                Some(2),
                Read::No("it is at /home/somebody/lock.json".into()),
            ),
        ],
    }
}

fn asked(folder: &Folder, files: Files, args: Value) -> Answer {
    let way = Way {
        files,
        folder: Some(folder.0.clone()),
        picture: Some(mill()),
        ..Way::default()
    };
    call_by(&holding(StandInReader::new()), "graph_report", args, &way)
}

fn page(folder: &Folder, page: Value) -> Value {
    data(asked(folder, Files::Served, json!({ "page": page })))["page"].take()
}

fn refused(folder: &Folder, page: Value) -> String {
    match asked(folder, Files::Served, json!({ "page": page })) {
        Answer::BadArguments(words) => words,
        other => panic!("{other:?}"),
    }
}

/// The designs' content as the page holds it.
fn content(folder: &Folder, name: &str) -> Value {
    let text = std::fs::read_to_string(folder.0.join(name)).unwrap();
    let (_, rest) = text
        .split_once("<script type=\"application/json\" id=\"designs\">")
        .unwrap();
    serde_json::from_str(rest.split_once("</script>").unwrap().0).unwrap()
}

#[test]
fn a_page_holds_the_picture_and_only_the_lists_asked_for() {
    let folder = Folder::new("lists");
    let reply = page(&folder, json!({"path": "mill.html"}));
    assert_eq!(reply["path"], "mill.html");
    assert_eq!(reply["replaced_a_page"], false);
    assert_eq!(
        reply["designs"],
        json!([{"design": HERE, "name": "The mill", "parts": 3}, {"design": DAM, "name": "The dam", "parts": 0}])
    );
    assert_eq!(
        reply["not_read"],
        json!([{"design": LOCK, "name": "The lock", "why": "it is at /home/somebody/lock.json"}])
    );
    assert_eq!(reply["no_place"], json!([]));
    let text = std::fs::read_to_string(folder.0.join("mill.html")).unwrap();
    assert_eq!(reply["bytes"], text.len());
    assert!(text.contains("<title>The mill</title>"));
    for held_back in [
        "Oak it is",
        "It grinds.",
        "Oil it daily",
        "Of stone",
        "/home/somebody",
    ] {
        assert!(!text.contains(held_back), "{held_back}");
    }
    let held = content(&folder, "mill.html");
    assert_eq!(held["version"], 1);
    assert_eq!(held["made_on"], "2026-12-27");
    assert_eq!(held["of"], HERE);
    let mill = &held["designs"][0];
    assert_eq!(mill["about"], "A mill </script> on the river.");
    assert_eq!(mill["parts"][1]["told_in"], json!([DAM]));
    assert_eq!(mill["parts"][0]["within"], "cmp:wheel");
    assert_eq!(mill["names"][1]["design"], Value::Null);
    assert!(mill.get("decisions").is_none(), "{mill}");
    assert_eq!(held["designs"][2]["not_read"], true);
    assert_eq!(held["designs"][2]["row"], 2);

    let reply = page(
        &folder,
        json!({"path": "mill.html", "lists": ["rules", "decisions"]}),
    );
    assert_eq!(reply["replaced_a_page"], true);
    assert_eq!(reply["lists"], json!(["decisions", "rules"]));
    assert_eq!(reply["designs"][0]["decisions"], 1);
    assert_eq!(reply["designs"][0]["rules"], 1);
    assert!(reply["designs"][0].get("requirements").is_none());
    let more = reply["shows_more_than_before"].as_str().unwrap();
    assert!(more.contains("it lists decisions and rules now"), "{more}");
    let held = content(&folder, "mill.html");
    assert_eq!(
        held["designs"][1]["decisions"],
        json!([{"id": "dec:stone", "name": "name of dec:stone", "words": "Of stone.", "accepted_on": "2026-05-06"}])
    );
    // Made again as it was, it shows no more.
    let again = page(
        &folder,
        json!({"path": "mill.html", "lists": ["rules", "decisions"]}),
    );
    assert!(again.get("shows_more_than_before").is_none(), "{again}");
}

#[test]
fn how_each_design_stands_is_on_the_page_in_counts_and_only_where_it_is_asked() {
    let folder = Folder::new("standing");
    page(&folder, json!({"path": "p.html"}));
    let held = content(&folder, "p.html");
    assert!(held["designs"][0].get("standing").is_none(), "{held}");

    let reply = page(&folder, json!({"path": "p.html", "lists": ["standing"]}));
    assert_eq!(reply["lists"], json!(["standing"]));
    assert_eq!(reply["designs"][0]["standing"], true);
    assert_eq!(reply["designs"][1]["standing"], false);
    let more = reply["shows_more_than_before"].as_str().unwrap();
    assert!(more.contains("it lists standing now"), "{more}");
    let held = content(&folder, "p.html");
    assert_eq!(held["version"], 1);
    assert_eq!(
        held["designs"][0]["standing"],
        json!({"broken": 4, "cause_not_looked_for": 0, "fix_not_confirmed": 0, "to_close": 0, "waits_for_a_person": 3,
            "not_moved": 1, "unproven_capabilities": 2, "unsurfaced_gaps": 5, "structural_defects": null})
    );
    // Read and not worked out in time is not the same as nothing owed; and one not read says neither.
    let dam = held["designs"][1].as_object().unwrap();
    assert_eq!(dam.get("standing"), Some(&Value::Null));
    assert!(held["designs"][2].get("standing").is_none(), "{held}");
    // This design was never exported to a file.
    assert!(held["designs"][0].get("exported_file").is_none(), "{held}");
    // Counts and no names: nothing held back comes onto the page this way.
    let text = std::fs::read_to_string(folder.0.join("p.html")).unwrap();
    assert!(!text.contains("crack"));
}

#[test]
fn what_is_left_out_is_not_on_the_page_and_what_still_names_it_is_told() {
    let folder = Folder::new("left-out");
    let every = json!(["decisions", "requirements", "rules"]);
    let reply = page(
        &folder,
        json!({"path": "p.html", "lists": every, "leave_out":
            ["cmp:wheel", "cmp:axle", "rul:oil", "dep:library", format!("{DAM}:dec:stone")]}),
    );
    // The axle went with the wheel it is in.
    assert_eq!(reply["left_out"], 5, "{reply}");
    assert_eq!(
        reply["named_still"],
        json!([{"left_out": "cmp:wheel", "named_in_design": HERE, "record": "dec:oak"}])
    );
    let held = content(&folder, "p.html");
    assert_eq!(held["left_out"], 5);
    let mill = &held["designs"][0];
    assert_eq!(mill["parts"].as_array().unwrap().len(), 1);
    assert_eq!(mill["rules"], json!([]));
    assert_eq!(mill["names"].as_array().unwrap().len(), 1);
    assert_eq!(held["designs"][1]["decisions"], json!([]));

    // A design goes with all of it, with the ties to it, and with what nothing but it named.
    let reply = page(
        &folder,
        json!({"path": "p.html", "lists": every, "leave_out": [DAM]}),
    );
    let more = reply["shows_more_than_before"].as_str().unwrap();
    assert!(
        more.contains("5 things were left out of it and 2 are now"),
        "{more}"
    );
    let held = content(&folder, "p.html");
    assert_eq!(held["designs"].as_array().unwrap().len(), 1);
    let left = held["designs"][0].to_string();
    assert!(!left.contains(DAM), "{left}");

    // A slip of the pen would show what was meant to be held back.
    let before = std::fs::read_to_string(folder.0.join("p.html")).unwrap();
    for (slip, says) in [
        ("cmp:whel", "\"cmp:whel\", which is no design"),
        (HERE, "the design the page is of"),
        ("", "which is no design"),
    ] {
        let words = refused(&folder, json!({"path": "p.html", "leave_out": [slip]}));
        assert!(words.contains(says), "{words}");
        assert!(words.contains("Nothing was written"), "{words}");
    }
    let after = std::fs::read_to_string(folder.0.join("p.html")).unwrap();
    assert_eq!(before, after);
}

#[test]
fn only_a_page_is_replaced_and_no_file_is_written_where_none_may_be() {
    let folder = Folder::new("files");
    std::fs::write(folder.0.join("mine.html"), "<!doctype html>\nmine").unwrap();
    let words = refused(&folder, json!({"path": "mine.html"}));
    assert!(words.contains("is no page flo2-core wrote"), "{words}");
    let mine = std::fs::read_to_string(folder.0.join("mine.html")).unwrap();
    assert_eq!(mine, "<!doctype html>\nmine");
    assert!(refused(&folder, json!({"path": " "})).contains("say where the page goes"));
    assert!(refused(&folder, json!({"path": "p.html", "list": []})).contains("unknown field"));
    let ask = json!({"page": {"path": "p.html"}});
    let Answer::NotAllowed(words) = asked(&folder, Files::ReadOnly, ask.clone()) else {
        panic!("read only writes no file");
    };
    assert!(words.contains("READ-ONLY"), "{words}");
    let Answer::BadArguments(words) = asked(&folder, Files::NotServed, ask) else {
        panic!("no path is served");
    };
    assert!(words.contains("a path is not served here"), "{words}");
    for beside in [
        json!({"page": {"path": "p.html"}, "format": "markdown"}),
        json!({"page": {"path": "p.html"}, "include_verifications": true}),
    ] {
        let Answer::BadArguments(words) = asked(&folder, Files::Served, beside) else {
            panic!("it stands alone");
        };
        assert!(words.contains("Pass `page` alone"), "{words}");
    }
    assert_eq!(folder.holds(), 1);
    let Answer::Failure(words) = asked(
        &folder,
        Files::Served,
        json!({"page": {"path": "nowhere/p.html"}}),
    ) else {
        panic!("there is no such folder");
    };
    assert!(
        words.contains("cannot write the page to nowhere/p.html"),
        "{words}"
    );
}
