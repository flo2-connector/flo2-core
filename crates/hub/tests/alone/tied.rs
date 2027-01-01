//! Which designs of a hub the records tie together, and by what: on stand-ins for the finder, the exports and the hub's own
//! design. A mill pins a dam, a farm and others, each of a repository of its own.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use checks::reports::pull_requests::asked;
use graph::stand_in::StandInReader;
use graph::{Properties, StopSignal, props};
use hub::far::Until;
use hub::finder::{Exported, Members};
use hub::names_others::{NamesOthers, is_its_own_work, of_the_design, of_the_records};
use hub::pins::Pins;
use hub::tied::{A_LIST, NAMED, Pair, Said, Tied, tied};
use kinds::common::pin::Pin;

use crate::stand_ins::{Files, Finds, HELD, Open, exported};

const PINNED: [(&str, &str); 7] = [
    ("dam", "dam.json"),
    ("farm", "farm.json"),
    ("road", "road.json"),
    ("well", "well.json"),
    ("barn", "barn.json"),
    ("kiln", "kiln.json"),
    ("gate", "gate.json"),
];

fn pin(of: &str, at: Option<&str>, relation: &[&str]) -> Pin {
    Pin {
        id: format!("dep:{of}"),
        name: format!("the {of}"),
        source: format!("https://example.org/valley/{of}"),
        graph_id: Some(of.into()),
        design_export: at.map(str::to_string),
        relation: relation.iter().map(ToString::to_string).collect(),
        ..Pin::default()
    }
}

/// A record that says `text`, linked to these designs.
fn says(id: &str, text: &str, ids: &[&str], linked: &[&str]) -> NamesOthers {
    let set = |of: &[&str]| -> BTreeSet<String> { of.iter().map(ToString::to_string).collect() };
    NamesOthers {
        id: id.into(),
        name: format!("about {id}"),
        requests: asked(text),
        ids: set(ids),
        linked: set(linked),
    }
}

/// The hub, holding `own`, and its pinned designs, each holding one record of its own and naming these.
fn hub(own: StandInReader, names: Vec<(&'static str, Vec<NamesOthers>)>) -> Finds<Open> {
    let pins: Vec<(&str, &[&str])> = PINNED.iter().map(|(of, _)| (*of, &[][..])).collect();
    let design = Open {
        id: "H".into(),
        holds: own,
        pins,
        ..Open::default()
    };
    let mut finds = Finds::with([("H", design)]);
    let files = PINNED.iter().map(|(of, at)| {
        let named = names.iter().find(|(its, _)| its == of);
        let export = Exported {
            names_others: named.map(|(_, names)| names.clone()).unwrap_or_default(),
            ..exported(
                of,
                "now",
                &[&format!("req:of-the-{of}"), "req:in-all", "who:ann"],
            )
        };
        (*at, Ok(export))
    });
    finds.files = Some(Files(files.collect()));
    let pins = PINNED.iter().map(|(of, at)| pin(of, Some(at), &[]));
    finds.pins = Some(Pins::of("H".into(), pins.collect()));
    finds
}

fn in_time() -> Until {
    Until {
        by: Some(Instant::now() + Duration::from_secs(60)),
        stop: StopSignal::new(),
    }
}

fn read(finds: &Finds<Open>) -> Tied {
    tied(finds, "H", &in_time()).expect("the hub pins designs")
}

fn of(pair: &Pair) -> (&str, &str, usize, usize) {
    let [one, other] = &pair.designs;
    (&one.0, &other.0, pair.records, pair.linked)
}

fn pairs(tied: &Tied) -> Vec<(&str, &str, usize, usize)> {
    tied.pairs.iter().map(of).collect()
}

/// A fact the hub holds.
fn fact(id: &str, text: &str) -> StandInReader {
    StandInReader::new().with_record("TemporalFact", id, props! {"statement" => text})
}

/// A record of one design ties it to each design it names: by a pull request, by the id of a record only that one holds, by
/// an id that begins with the design's, or by a link.
#[test]
fn a_record_ties_its_design_to_each_it_names_in_each_way() {
    let names = vec![
        (
            "dam",
            vec![
                says("chg:a", "after valley/farm#7", &[], &[]),
                says("chg:b", "", &["req:of-the-farm"], &[]),
                says("chg:c", "", &["road:req:x", "xref:well:req:y"], &[]),
                says("chg:d", "see farm PR 7 and farm#9", &[], &["farm"]),
            ],
        ),
        ("farm", vec![says("fact:e", "waits for dam#1", &[], &[])]),
    ];
    let said = read(&hub(StandInReader::new(), names));
    assert_eq!(
        pairs(&said),
        [
            ("dam", "farm", 4, 1),
            ("dam", "road", 1, 0),
            ("dam", "well", 1, 0)
        ]
    );
    let first = &said.pairs[0];
    assert_eq!(first.designs[0].1, "the dam");
    assert_eq!(
        first.pull_requests,
        ["valley/farm#7", "valley/dam#1", "valley/farm#9"],
        "the most often named is first"
    );
    let named: Vec<(&str, &str)> = first
        .first
        .iter()
        .map(|tie| (tie.design.as_str(), tie.id.as_str()))
        .collect();
    assert_eq!(named.len(), NAMED);
    assert_eq!(
        named,
        [("dam", "chg:a"), ("dam", "chg:d"), ("farm", "fact:e")],
        "those that name a pull request are first"
    );
    assert!(said.not_read.is_empty() && said.lists == 0);
}

/// What could be of more than one design, or of none the hub pins, ties nothing; nor does a design name itself, or a person.
#[test]
fn what_is_of_no_one_design_ties_nothing() {
    let names = vec![(
        "dam",
        vec![
            says(
                "chg:a",
                "dam#4, a fork's other/farm#7, and bridge#2",
                &[],
                &["dam", "H"],
            ),
            says(
                "chg:b",
                "",
                &["req:in-all", "who:ann", "10:30", "dam:req:x", "road:"],
                &[],
            ),
        ],
    )];
    assert!(read(&hub(StandInReader::new(), names)).pairs.is_empty());
}

/// A person in one design alone is still no work of it.
#[test]
fn an_id_that_is_apart_ties_nothing() {
    let names = vec![("dam", vec![says("chg:a", "", &["who:bo"], &[])])];
    let mut finds = hub(StandInReader::new(), names);
    let files = finds.files.as_mut().unwrap();
    let farm = files.0.get_mut("farm.json").unwrap().as_mut().unwrap();
    farm.ids.insert("who:bo".into());
    assert_eq!(pairs(&read(&finds)), [("dam", "farm", 1, 0)]);
    let files = finds.files.as_mut().unwrap();
    let farm = files.0.get_mut("farm.json").unwrap().as_mut().unwrap();
    farm.apart.insert("who:bo".into());
    assert!(read(&finds).pairs.is_empty());
}

/// A record of the hub ties the designs it names to one another, and not to the hub; it is linked where both links are drawn.
#[test]
fn a_record_of_the_hub_ties_the_designs_it_names_to_one_another() {
    let own = fact("fact:one", "farm#7 and dam#2 land together")
        .with_record("TemporalFact", "fact:two", Properties::new())
        .with_record("TemporalFact", "fact:only", props! {"statement" => "dam#3"})
        .with_record(
            "Resource",
            "dep:dam",
            props! {"description" => "farm#1 dam#1"},
        )
        .with_record("Resource", "xref:farm:req:x", Properties::new())
        .with_link("ABOUT_ENTITY", "fact:two", "dep:dam", Properties::new())
        .with_link(
            "DEPENDS_ON",
            "xref:farm:req:x",
            "fact:two",
            Properties::new(),
        );
    let said = read(&hub(own, Vec::new()));
    assert_eq!(pairs(&said), [("dam", "farm", 2, 1)]);
    assert_eq!(
        said.pairs[0].pull_requests,
        ["valley/dam#2", "valley/farm#7"]
    );
    assert_eq!(said.pairs[0].first[0].design, "H");
}

/// A record that names more designs than a few is a list of them: counted, and tying none.
#[test]
fn a_list_of_designs_ties_none_of_them() {
    let naming = |how_many: usize| {
        let named = PINNED.iter().take(how_many);
        let text: Vec<String> = named.map(|(of, _)| format!("{of}#1")).collect();
        read(&hub(fact("fact:list", &text.join(" ")), Vec::new()))
    };
    let few = naming(A_LIST);
    assert_eq!((few.pairs.len(), few.lists), (A_LIST * (A_LIST - 1) / 2, 0));
    let list = naming(A_LIST + 1);
    assert_eq!((list.pairs.len(), list.lists), (0, 1));
}

/// What either design's pins say of the other is given, and a pin that does not say how is told from none.
#[test]
fn what_either_design_says_of_the_other_is_given() {
    let names = vec![("dam", vec![says("chg:a", "farm#7 road#1 well#2", &[], &[])])];
    let mut finds = hub(StandInReader::new(), names);
    let files = finds.files.as_mut().unwrap();
    let mut pins = |at: &str, pins: Vec<Pin>| {
        files.0.get_mut(at).unwrap().as_mut().unwrap().pins = pins;
    };
    pins(
        "dam.json",
        vec![pin("farm", None, &["uses"]), pin("road", None, &[])],
    );
    pins("farm.json", vec![pin("dam", None, &["part_of"])]);
    let said: Vec<Vec<Said>> = read(&finds).pairs.into_iter().map(|p| p.said).collect();
    let by = |by: &str, relation: &[&str]| Said {
        by: by.into(),
        relation: relation.iter().map(ToString::to_string).collect(),
    };
    assert_eq!(
        said,
        [
            vec![by("dam", &["uses"]), by("farm", &["part_of"])],
            vec![by("dam", &[])],
            vec![]
        ]
    );
}

/// A design that could not be read is named with why, and the others stand; where the hub itself was not read, it is named, and
/// nothing is said of any two.
#[test]
fn a_design_that_was_not_read_is_named() {
    let names = vec![("dam", vec![says("chg:a", "farm#7", &[], &[])])];
    let mut finds = hub(StandInReader::new(), names);
    finds.files.as_mut().unwrap().0.remove("farm.json");
    let said = read(&finds);
    assert_eq!(
        pairs(&said),
        [("dam", "farm", 1, 0)],
        "its repository is known"
    );
    assert_eq!(said.not_read.len(), 1);
    assert_eq!(said.not_read[0].0, "farm");

    let late = Until {
        by: Some(Instant::now() - Duration::from_millis(1)),
        stop: StopSignal::new(),
    };
    let finds = hub(fact("fact:one", "farm#7 and dam#2"), Vec::new());
    let said = tied(&finds, "H", &late).unwrap();
    assert!(said.pairs.is_empty());
    assert_eq!(said.not_read.len(), 1);
    assert_eq!(
        said.not_read[0].0, "H",
        "the hub itself was not read through"
    );
}

/// Behind a gateway, without exports, and where nothing is pinned, nothing is read.
#[test]
fn nothing_is_read_where_there_is_no_hub_on_a_persons_own_machine() {
    let none = |change: fn(&mut Finds<Open>)| {
        let mut finds = hub(StandInReader::new(), Vec::new());
        change(&mut finds);
        assert_eq!(tied(&finds, "H", &in_time()), None);
        assert!(finds.log.lock().unwrap().is_empty());
    };
    none(|finds| finds.members = Some(Members::default()));
    none(|finds| finds.files = None);
    none(|finds| finds.pins = None);
    none(|finds| finds.pins = Some(Pins::of("H".into(), Vec::new())));
}

/// An open design and the records of its export are read by one rule.
#[test]
fn an_open_design_and_its_export_name_the_same() {
    let own = fact(
        "fact:one",
        "farm#7, req:mine and req:theirs; see req:theirs",
    )
    .with_record(
        "Requirement",
        "req:mine",
        props! {"name" => "Mine", "source" => "dam PR 3"},
    )
    .with_record("Requirement", "req:quiet", props! {"name" => "No one else"})
    .with_record(
        "Decision",
        "decision:ack:x",
        props! {"rationale" => "farm#8"},
    )
    .with_record("Contributor", "who:ann", props! {"name" => "ann, farm#9"})
    .with_record("Resource", "xref:road:req:z", Properties::new())
    .with_link(
        "DEPENDS_ON",
        "req:mine",
        "xref:road:req:z",
        Properties::new(),
    );
    use graph::Reader as _;
    let mut records: Vec<graph::Record> = HELD
        .iter()
        .flat_map(|of| own.records_of_type(of).unwrap().map(Result::unwrap))
        .collect();
    let here = records
        .iter()
        .map(|r| (r.id.clone(), r.record_type.clone()))
        .collect();
    let found = of_the_design(&own, &here, &[], checks::Until::none()).unwrap();
    let ids: Vec<&str> = found.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, ["fact:one", "req:mine"]);
    assert!(is_its_own_work("Decision", "decision:oak"));
    assert!(!is_its_own_work("Decision", "decision:ack:x"));
    assert_eq!(found[1].name, "Mine");
    assert_eq!(found[1].requests, asked("dam#3"));
    assert!(found[1].linked.contains("road"));
    assert_eq!(found[0].name, "fact:one", "one with no name goes by its id");
    assert_eq!(found[0].ids, BTreeSet::from(["req:theirs".to_string()]));

    records.sort_by(|a, b| a.id.cmp(&b.id));
    let all = records.iter().map(|r| r.id.clone()).collect();
    let each = records
        .iter()
        .map(|r| (r.record_type.as_str(), r.id.as_str(), &r.properties));
    let links = [("req:mine", "xref:road:req:z")].into_iter();
    assert_eq!(of_the_records(each, &all, &[], links), found);
}
