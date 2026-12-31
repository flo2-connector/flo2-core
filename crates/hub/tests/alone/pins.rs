//! The pins: `external_dependency`, `upstream_status`, what a search did not look in, and a write's links into a pinned
//! design. The words of each are held to reflow2's elsewhere; here, which is said when.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use graph::stand_in::StandInReader;
use graph::{GraphError, Properties, ReadKind, Record, StopSignal};
use hub::finder::{CALL_TIME, Exported, Exports, NotFound, Unread};
use hub::pins::{
    Declaration, ExternalDependency, KeptOfOthers, Pinned, Pins, UpstreamReport,
    external_dependency, links_to_nothing, not_searched, not_searched_note, unlinked,
    upstream_status,
};
use kinds::Refused;
use kinds::common::design_reference::Reference;
use kinds::common::pin::{Declared, Pin};
use kinds::requirement::handoff::{Received, Sent};
use serde_json::json;

use crate::stand_ins::{Files, Finds, at, exported, fingerprint, taken};

const B: &str = "bbbbbbbbbbbbbbbb";
const ADDRESS: &str = "https://designs.example/b";

fn some(text: &str) -> Option<String> {
    Some(text.to_string())
}

fn pin(id: &str, design: &str) -> Pin {
    Pin {
        id: id.into(),
        name: format!("the pin {id}"),
        version: "v1".into(),
        graph_id: some(design),
        ..Pin::default()
    }
}

/// A pin watched at an address, with the state its baseline was taken of.
fn watched(id: &str, design: &str, seen: Option<&str>) -> Pin {
    Pin {
        design_address: some(ADDRESS),
        design_address_hash: seen.map(|state| format!("hash of {state}")),
        ..pin(id, design)
    }
}

/// A pin watched at an export file.
fn by_file(id: &str, design: &str, path: &str, seen: Option<&str>) -> Pin {
    Pin {
        design_export: some(path),
        design_export_hash: seen.map(|state| format!("hash of {state}")),
        ..pin(id, design)
    }
}

// ---- external_dependency --------------------------------------------------------------------------------------------

#[test]
fn a_pin_already_here_is_declared_again_by_its_id_alone_and_a_new_one_is_not() {
    let by_id = |id: &str| serde_json::from_value::<ExternalDependency>(json!({"id": id})).unwrap();
    let held = Pin {
        source: "where it comes from".into(),
        ..watched("dep:b", B, Some("one"))
    };
    let others = Finds::with([(B, at("two", &[]))]);
    let (answer, written) = declared(std::slice::from_ref(&held), &others, by_id("dep:b"));
    assert!(answer.unwrap().address_baseline.unwrap().taken);
    let taken_again = Pin {
        design_address_hash: some("hash of two"),
        ..held.clone()
    };
    assert_eq!(written, [taken_again]);
    // What is not here yet has nothing to keep: refused by name, with nothing looked for and nothing written.
    let others = Finds::with([(B, at("two", &[]))]);
    let half = ExternalDependency {
        name: some("C"),
        ..by_id("dep:c")
    };
    let (answer, written) = declared(&[held], &others, half);
    let Err(Refused::Refusal(words)) = answer else {
        panic!("{answer:?}")
    };
    assert!(words.contains("'dep:c' is no pin here yet"), "{words}");
    assert!(
        words.contains("needs `source`, `version`, not given"),
        "{words}"
    );
    assert!(written.is_empty() && taken(&others.log).is_empty());
}

/// The pins written, in the place of a batch.
type Written = Vec<Pin>;

fn declare(batch: &mut Written, pin: &Pin) -> Result<Declared, Refused> {
    batch.push(pin.clone());
    Ok(Declared {
        record: Record {
            record_type: "Resource".into(),
            id: pin.id.clone(),
            properties: Properties::new(),
        },
        revision: None,
    })
}

fn asking(id: &str) -> ExternalDependency {
    serde_json::from_value(json!({"id": id, "name": "B", "source": "a design", "version": "v1"}))
        .unwrap()
}

/// A declaration, made on these pins with these designs to be found, and what it wrote.
fn declared(
    pins: &[Pin],
    others: &Finds<StandInReader>,
    args: ExternalDependency,
) -> (Result<Declaration, Refused>, Written) {
    let mut batch = Written::new();
    let answer = external_dependency(
        &mut batch,
        pins.to_vec(),
        others,
        fingerprint,
        declare,
        args,
    );
    (answer, batch)
}

#[test]
fn a_declaration_takes_the_fingerprint_of_the_design_it_reaches_and_writes_one_pin() {
    let others = Finds::with([(B, at("one", &["req:a", "req:b"]))]);
    let args = ExternalDependency {
        graph_id: some(B),
        design_address: some(ADDRESS),
        ..asking("dep:b")
    };
    let before = Instant::now();
    let (answer, written) = declared(&[], &others, args);
    let baseline = answer.unwrap().address_baseline.unwrap();
    assert_eq!((baseline.taken, baseline.nodes), (true, Some(2)));
    assert_eq!(baseline.fingerprint, some("hash of one"));
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].design_address_hash, some("hash of one"));
    assert_eq!(
        taken(&others.log),
        [format!("find {B}"), format!("let go {B}")]
    );
    // It waits for five seconds, counted from the ask, for every other writer waits with it.
    let by = others.by.lock().unwrap().unwrap();
    assert!(by >= before + Duration::from_secs(5) && by <= Instant::now() + Duration::from_secs(5));
}

#[test]
fn a_declaration_made_again_keeps_what_it_leaves_out_and_the_day_only_while_it_is_true() {
    let held = Pin {
        design_address_seen_at: some("2026-01-02"),
        components: vec!["frame".into()],
        relation: vec!["uses".into()],
        interfaces: vec!["ifc:a".into()],
        ..watched("dep:b", B, Some("one"))
    };
    let another = pin("dep:a", "cccccccccccccccc");
    for (state, day) in [("one", some("2026-01-02")), ("two", None)] {
        let others = Finds::with([(B, at(state, &[]))]);
        let pins = [another.clone(), held.clone()];
        let (answer, written) = declared(&pins, &others, asking("dep:b"));
        assert!(answer.unwrap().address_baseline.unwrap().taken);
        let now = &written[0];
        assert_eq!(now.graph_id, some(B));
        assert_eq!(
            (&now.components, &now.relation),
            (&held.components, &held.relation)
        );
        assert_eq!(now.interfaces, held.interfaces);
        assert_eq!(now.design_address, held.design_address);
        assert_eq!(now.design_address_hash, Some(format!("hash of {state}")));
        assert_eq!(now.design_address_seen_at, day, "{state}");
    }
    // Naming the other place drops this one, and a blank place stops the watch.
    let others = Finds {
        files: Some(Files(BTreeMap::from([(
            "b.json",
            Ok(exported(B, "one", &[])),
        )]))),
        ..Finds::default()
    };
    let to_a_file = ExternalDependency {
        design_export: some("b.json"),
        ..asking("dep:b")
    };
    let (answer, written) = declared(std::slice::from_ref(&held), &others, to_a_file);
    let answer = answer.unwrap();
    assert!(answer.address_baseline.is_none() && answer.export_baseline.is_none());
    assert_eq!(written[0].design_address, None);
    assert_eq!(written[0].design_export_hash, some("hash of one"));
    let stopped = ExternalDependency {
        design_address: some(""),
        ..asking("dep:b")
    };
    let (answer, written) = declared(&[held], &others, stopped);
    assert!(answer.unwrap().address_baseline.is_none());
    assert_eq!(written[0].watch(), None);
}

#[test]
fn a_declaration_that_may_not_be_made_looks_for_no_design_and_writes_nothing() {
    let others = Finds::with([(B, at("one", &[]))]);
    let in_two_places = ExternalDependency {
        design_export: some("b.json"),
        design_address: some(ADDRESS),
        ..asking("dep:b")
    };
    let of_no_version = ExternalDependency {
        version: some(" "),
        graph_id: some(B),
        design_address: some(ADDRESS),
        ..asking("dep:b")
    };
    for (args, says) in [
        (in_two_places, "not both"),
        (of_no_version, "Resource.version"),
    ] {
        let (answer, written) = declared(&[], &others, args);
        let Err(Refused::Refusal(words)) = answer else {
            panic!("refused")
        };
        assert!(words.contains(says), "{words}");
        assert!(written.is_empty() && taken(&others.log).is_empty());
    }
}

/// A design nobody reached is declared all the same, with no fingerprint, and the reply says why; a call that was stopped
/// writes nothing.
#[test]
fn a_declaration_of_a_design_not_reached_says_so_and_a_stopped_one_writes_nothing() {
    let args = |graph_id: Option<&str>| ExternalDependency {
        graph_id: graph_id.map(Into::into),
        design_address: some(ADDRESS),
        ..asking("dep:b")
    };
    let broken = at("one", &[]).failing(ReadKind::RecordsOfType, None, "the disk said no");
    let busy = Finds {
        not_found: BTreeMap::from([(B.into(), NotFound::NotNow("every design is busy".into()))]),
        ..Finds::default()
    };
    for (others, id, why) in [
        (Finds::default(), Some(B), format!("{B} is not here")),
        (Finds::default(), None, "names no design's id".into()),
        (busy, Some(B), "every design is busy".into()),
        (
            Finds::with([(B, broken)]),
            Some(B),
            format!("design {B} could not be read right now: "),
        ),
    ] {
        let (answer, written) = declared(&[], &others, args(id));
        let baseline = answer.unwrap().address_baseline.unwrap();
        assert_eq!(
            (baseline.taken, baseline.state),
            (false, Some("not_observed"))
        );
        let said = baseline.note.unwrap();
        assert!(said.contains(&why), "{said}");
        assert_eq!(written[0].design_address_hash, None);
        assert_eq!(written[0].design_address, some(ADDRESS));
    }
    let raised = StopSignal::new();
    raised.raise();
    let others = Finds::with([(B, at("one", &["req:a"]).with_stop(raised))]);
    let (answer, written) = declared(&[], &others, args(Some(B)));
    assert_eq!(answer, Err(GraphError::Stopped.into()));
    assert!(written.is_empty());
}

#[test]
fn a_declaration_says_why_an_export_file_gave_no_fingerprint() {
    let others = Finds {
        files: Some(Files(BTreeMap::from([
            ("cut.json", Err(Unread::NotAnExport("EOF".into()))),
            ("late.json", Err(Unread::Stopped)),
        ]))),
        ..Finds::<StandInReader>::default()
    };
    let args = |path: &str| ExternalDependency {
        graph_id: some(B),
        design_export: some(path),
        ..asking("dep:b")
    };
    for (path, state, why) in [
        ("none.json", "missing", "there is no file at none.json."),
        ("cut.json", "unreadable", "cut.json is not a"),
    ] {
        let (answer, written) = declared(&[], &others, args(path));
        let answer = answer.unwrap();
        assert!(answer.address_baseline.is_none());
        let baseline = answer.export_baseline.unwrap();
        assert_eq!((baseline.taken, baseline.state), (false, Some(state)));
        let said = baseline.note.unwrap();
        assert!(
            said.contains(why) && said.contains("until the file reads"),
            "{said}"
        );
        assert_eq!(written.len(), 1);
    }
    let (answer, written) = declared(&[], &others, args("late.json"));
    assert_eq!(answer, Err(GraphError::Stopped.into()));
    assert!(written.is_empty() && taken(&others.log).is_empty());
}

// ---- upstream_status ------------------------------------------------------------------------------------------------

fn status(kept: KeptOfOthers, others: &Finds<StandInReader>) -> UpstreamReport {
    upstream_status(kept, others, fingerprint, Instant::now()).unwrap()
}

/// Each finding's kind and what it is about, in the report's order.
fn found(report: &UpstreamReport) -> Vec<(&str, &str)> {
    let findings = report.findings.iter();
    findings.map(|f| (f.dependency.as_str(), f.kind)).collect()
}

#[test]
fn each_pin_reads_moved_unchanged_never_seen_not_observed_or_not_watched_and_a_library_nothing() {
    let peer = |pin: Pin| Pin {
        relation: vec!["part_of".into()],
        ..pin
    };
    let kept = KeptOfOthers {
        pins: vec![
            peer(watched("dep:changed", "1111", Some("old"))),
            peer(watched("dep:gone", "2222", Some("old"))),
            Pin {
                graph_id: None,
                ..pin("dep:library", "")
            },
            peer(watched("dep:new", "3333", None)),
            peer(watched("dep:same", "4444", Some("now"))),
            peer(pin("dep:unwatched", "5555")),
        ],
        ..KeptOfOthers::default()
    };
    let now = || at("now", &[]);
    let others = Finds::with([("1111", now()), ("3333", now()), ("4444", now())]);
    let arrived = Instant::now();
    let report = upstream_status(kept, &others, fingerprint, arrived).unwrap();
    assert_eq!(
        found(&report),
        [
            ("dep:changed", "moved"),
            ("dep:gone", "not_observed"),
            ("dep:new", "never_seen"),
            ("dep:same", "unchanged"),
            ("dep:unwatched", "not_watched"),
        ]
    );
    assert_eq!((report.designs_declared, report.watched), (5, 4));
    assert!(report.note.starts_with("1 of 4 watched"), "{}", report.note);
    let states: Vec<&str> = report
        .members
        .iter()
        .map(|m| m.record_state.as_str())
        .collect();
    assert_eq!(
        states,
        [
            "moved",
            "not_observed",
            "never_seen",
            "unchanged",
            "not_watched"
        ]
    );
    // Each is waited for until the call's own clock ends, and none is looked for twice.
    assert_eq!(*others.by.lock().unwrap(), Some(arrived + CALL_TIME));
    let asked = taken(&others.log);
    assert_eq!(asked.iter().filter(|a| a.starts_with("find")).count(), 4);
}

/// What nobody has said is a finding too: how a pinned design stands to this one, and what a change crosses to it.
#[test]
fn a_pin_that_a_change_could_not_follow_is_said() {
    let uses = |id: &str, interfaces: &[&str]| Pin {
        relation: vec!["uses".into()],
        interfaces: interfaces.iter().map(ToString::to_string).collect(),
        ..pin(id, B)
    };
    let kept = KeptOfOthers {
        pins: vec![
            pin("dep:silent", B),
            uses("dep:bare", &[]),
            uses("dep:whole", &["ifc:a"]),
            uses("dep:missing", &["ifc:a", "ifc:none"]),
        ],
        interfaces_not_here: BTreeMap::from([("dep:missing".into(), vec!["ifc:none".into()])]),
        ..KeptOfOthers::default()
    };
    // `loop_status` asks for these alone, with no design looked at.
    let alone = unlinked(&kept.pins, &kept.interfaces_not_here);
    let report = status(kept, &Finds::default());
    let relations: Vec<_> = found(&report)
        .into_iter()
        .filter(|(_, kind)| *kind != "not_watched")
        .collect();
    assert_eq!(
        relations,
        [
            ("dep:silent", "relation_not_stated"),
            ("dep:bare", "no_interface_to_follow"),
            ("dep:missing", "no_interface_to_follow"),
        ]
    );
    let of_the_relations: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.kind != "not_watched")
        .collect();
    // One question of two pins is one line; what one pin alone leaves unsaid is said in that report's words.
    assert_eq!(alone.len(), 3, "{alone:?}");
    for (line, finding) in alone.iter().zip(&of_the_relations) {
        assert_eq!(*line, finding.detail);
    }
    assert!(
        report
            .findings
            .last()
            .unwrap()
            .detail
            .contains("no Interface ifc:none")
    );
    assert!(
        report
            .note
            .contains("3 member design(s) are linked by nothing")
    );
    assert_eq!(report.members[0].relation, ["not stated"]);
}

/// Several pins that leave the same unsaid are one question, asked once, where the first of them stands; one whose
/// interfaces are not here is a question of its own.
#[test]
fn pins_that_leave_the_same_unsaid_are_one_line() {
    let uses = |id: &str, interfaces: &[&str]| Pin {
        relation: vec!["uses".into()],
        interfaces: interfaces.iter().map(ToString::to_string).collect(),
        ..pin(id, B)
    };
    let pins = [
        uses("dep:1", &[]),
        pin("dep:2", B),
        uses("dep:3", &["ifc:none"]),
        uses("dep:4", &[]),
        uses("dep:5", &["ifc:gone"]),
        pin("dep:6", B),
        uses("dep:7", &["ifc:here"]),
    ];
    let missing = |id: &str, gone: &str| (id.to_string(), vec![gone.to_string()]);
    let not_here = BTreeMap::from([missing("dep:3", "ifc:none"), missing("dep:5", "ifc:gone")]);
    let lines = unlinked(&pins, &not_here);
    assert_eq!(lines.len(), 4, "{lines:?}");
    assert!(lines[0].starts_with("2 pinned designs are recorded as peers this design USES"));
    assert!(lines[1].starts_with("2 pinned designs do not say how they stand to this design"));
    for (line, both) in [
        (&lines[0], [&pins[0], &pins[3]]),
        (&lines[1], [&pins[1], &pins[5]]),
    ] {
        for pin in both {
            assert!(line.contains(&format!("'{}' ({B})", pin.name)), "{line}");
        }
    }
    assert!(lines[2].contains("no Interface ifc:none"));
    assert!(lines[3].contains("no Interface ifc:gone"));
}

fn link(id: &str, design: &str, record: &str, seen: Option<&str>) -> Reference {
    Reference {
        id: id.into(),
        design: design.into(),
        node_id: record.into(),
        node_type: None,
        name: format!("the link {id}"),
        fingerprint_at_link: seen.map(|state| format!("hash of {state}")),
        links: Vec::new(),
    }
}

#[test]
fn each_link_into_another_design_reads_by_what_was_seen_there() {
    let links = [
        ("xref:holds", B, "req:a", Some("now")),
        ("xref:moved", B, "req:a", Some("old")),
        ("xref:stale", B, "req:left", Some("now")),
        ("xref:unbaselined", B, "req:a", None),
        ("xref:unreached", "2222", "req:a", Some("now")),
        ("xref:unwatched", "3333", "req:a", Some("now")),
        ("xref:undeclared", "4444", "req:a", Some("now")),
    ];
    let kept = KeptOfOthers {
        pins: vec![
            watched("dep:b", B, Some("now")),
            watched("dep:gone", "2222", None),
            pin("dep:unwatched", "3333"),
        ],
        references: links.map(|(id, d, r, seen)| link(id, d, r, seen)).to_vec(),
        ..KeptOfOthers::default()
    };
    let report = status(kept, &Finds::with([(B, at("now", &["req:a"]))]));
    let links: Vec<_> = found(&report)
        .into_iter()
        .filter(|(id, _)| id.starts_with("xref:"))
        .collect();
    assert_eq!(
        links,
        [
            ("xref:moved", "link_far_end_moved"),
            ("xref:stale", "link_far_end_stale"),
            ("xref:unbaselined", "link_unbaselined"),
            ("xref:unreached", "link_far_end_unreachable"),
            ("xref:undeclared", "link_into_undeclared_design"),
        ]
    );
    assert_eq!(report.references.len(), 7);
}

#[test]
fn what_was_sent_here_waits_on_the_owner_by_the_design_that_sent_it() {
    let received = |id: &str, from: &str, status: &str| Received {
        requirement_id: id.into(),
        name: String::new(),
        status: status.into(),
        kind: "piece".into(),
        from_design: from.into(),
        from_node_id: "req:origin".into(),
    };
    let gone = Sent {
        node_id: "req:mine".into(),
        kind: "moved".into(),
        to_design: B.into(),
        to_node_id: "req:theirs".into(),
        reference: "xref:theirs".into(),
    };
    let kept = KeptOfOthers {
        received: vec![
            received("req:1", "2222", "proposed"),
            received("req:2", "1111", "proposed"),
            received("req:3", "2222", "accepted"),
            received("req:4", "2222", "proposed"),
        ],
        sent: vec![gone.clone()],
        ..KeptOfOthers::default()
    };
    let report = status(kept, &Finds::default());
    assert_eq!(
        found(&report),
        [
            ("received:1111", "received_waiting"),
            ("received:2222", "received_waiting"),
        ]
    );
    assert!(report.findings[1].detail.starts_with("2 requirement(s)"));
    assert!(report.findings[1].detail.contains("req:1, req:4"));
    assert_eq!((report.received.len(), report.sent), (4, vec![gone]));
    assert!(report.note.starts_with("Nothing is declared"));
}

/// Every pinned design is read, however many there are; and one the call's time leaves out is named, never as unchanged.
#[test]
fn a_pass_reads_every_pinned_design_and_names_the_ones_its_time_left_out() {
    let kept = || KeptOfOthers {
        pins: (0..40)
            .map(|n| watched(&format!("dep:{n:02}"), B, Some("now")))
            .collect(),
        ..KeptOfOthers::default()
    };
    let watch = |report: &UpstreamReport, kind: &str| {
        report.findings.iter().filter(|f| f.kind == kind).count()
    };
    let others = Finds::with([(B, at("now", &[]))]);
    let report = status(kept(), &others);
    assert_eq!(taken(&others.log).len(), 2 * 40, "each found and let go");
    assert_eq!((watch(&report, "unchanged"), report.not_read), (40, None));

    let over = Instant::now().checked_sub(CALL_TIME).unwrap();
    let report = upstream_status(kept(), &others, fingerprint, over).unwrap();
    assert!(taken(&others.log).is_empty(), "none was asked for");
    assert_eq!(watch(&report, "not_observed"), 40);
    let left = report.not_read.unwrap();
    assert_eq!((left.count, left.dependencies.len()), (40, 40));
    assert_eq!(left.dependencies[16], "the pin dep:16");
    assert!(left.note.contains("25 seconds"), "{}", left.note);
}

/// Exports that say nothing of a design's own folder offer no other place for a path.
#[test]
fn exports_that_know_no_folder_of_the_design_offer_no_other_place() {
    #[derive(Debug)]
    struct Bare;
    impl Exports for Bare {
        fn read(&self, _path: &str) -> Result<Arc<Exported>, Unread> {
            Err(Unread::Missing)
        }
    }
    let path = "/another/machine/hub/designs/b.json";
    assert!(Bare.in_its_own_folder(path).is_empty());
    let pin = by_file("dep:b", B, path, Some("now"));
    let bare = Pins::of("aaaaaaaaaaaaaaaa".into(), vec![pin]);
    let why = bare.pinned[0].readable(&Bare).unwrap_err();
    assert!(!why.words().contains("written as"), "{why:?}");
}

/// A path from the root of another machine's disk: where the design's own folder holds that design's export under the end
/// of the path, the finding says how the pin is written. Nothing is read in its place, and another design is not offered.
#[test]
fn a_path_of_another_machine_says_where_the_export_stands_here() {
    let files = Files(BTreeMap::from([
        ("designs/b.json", Ok(exported(B, "now", &[]))),
        (
            "designs/c.json",
            Ok(exported("cccccccccccccccc", "now", &[])),
        ),
        ("designs/cut.json", Err(Unread::NotAFile)),
    ]));
    let others = Finds {
        files: Some(files),
        ..Finds::with([])
    };
    let there = |name: &str| format!("/another/machine/hub/designs/{name}.json");
    let kept = KeptOfOthers {
        pins: ["b", "c", "cut", "none"]
            .map(|name| by_file(&format!("dep:{name}"), B, &there(name), Some("now")))
            .to_vec(),
        ..KeptOfOthers::default()
    };
    let report = status(kept, &others);
    for f in report
        .findings
        .iter()
        .filter(|f| f.kind != "relation_not_stated")
    {
        assert_eq!(f.kind, "missing", "{f:?}");
        assert_eq!(
            f.detail.contains("written as `designs/b.json`"),
            f.dependency == "dep:b",
            "{f:?}"
        );
    }
    // A call aimed at it, and a declaration of it, say so too.
    let pinned = Pinned {
        design: B.into(),
        dependency: "dep:b".into(),
        read_at: hub::pins::ReadAt {
            export: Some(there("b")),
            address: None,
        },
        ..Pinned::default()
    };
    let why = pinned.readable(others.files.as_ref().unwrap()).unwrap_err();
    assert!(
        why.words().contains("written as `designs/b.json`"),
        "{why:?}"
    );
    let args = ExternalDependency {
        graph_id: some(B),
        design_export: some(&there("b")),
        ..asking("dep:b")
    };
    let (answer, _) = declared(&[], &others, args);
    let note = answer.unwrap().export_baseline.unwrap().note.unwrap();
    assert!(note.contains("written as `designs/b.json`"), "{note}");
}

/// On a person's own machine it is the file a pin names that is looked at, and no design is asked for.
#[test]
fn an_export_file_reads_in_reflow2s_states_and_an_address_is_not_looked_at() {
    let kept = KeptOfOthers {
        pins: vec![
            by_file("dep:another", B, "another.json", Some("now")),
            by_file("dep:cut", B, "cut.json", Some("now")),
            by_file("dep:moved", B, "b.json", Some("old")),
            by_file("dep:none", B, "none.json", Some("now")),
            by_file("dep:same", B, "b.json", Some("now")),
            watched("dep:served", B, Some("now")),
        ],
        references: vec![link("xref:left", B, "req:left", None)],
        ..KeptOfOthers::default()
    };
    let others = Finds {
        files: Some(Files(BTreeMap::from([
            ("b.json", Ok(exported(B, "now", &["req:a"]))),
            ("another.json", Ok(exported("cccccccccccccccc", "now", &[]))),
            ("cut.json", Err(Unread::NotAFile)),
        ]))),
        ..Finds::with([(B, at("now", &[]))])
    };
    let report = status(kept, &others);
    let found: Vec<_> = found(&report)
        .into_iter()
        .filter(|(_, kind)| *kind != "relation_not_stated")
        .collect();
    assert_eq!(
        found,
        [
            ("dep:another", "graph_id_mismatch"),
            ("dep:cut", "unreadable"),
            ("dep:moved", "moved"),
            ("dep:none", "missing"),
            ("dep:same", "unchanged"),
            ("dep:served", "not_observed"),
            ("xref:left", "link_far_end_stale"),
        ]
    );
    assert!(taken(&others.log).is_empty());
}

/// Stopped while a design is read, the whole answer ends; a reading that fails is that design's alone.
#[test]
fn a_stop_ends_the_pass_and_a_reading_that_fails_does_not() {
    let kept = |record: &str| KeptOfOthers {
        pins: vec![watched("dep:b", B, Some("now"))],
        references: vec![link("xref:a", B, record, Some("now"))],
        ..KeptOfOthers::default()
    };
    let raised = StopSignal::new();
    raised.raise();
    let stopped = Finds::with([(B, at("now", &["req:a"]).with_stop(raised))]);
    let answer = upstream_status(kept("req:a"), &stopped, fingerprint, Instant::now());
    assert_eq!(answer, Err(GraphError::Stopped));

    let broken = at("now", &["req:a"]).failing(ReadKind::RecordById, None, "the disk said no");
    let report = status(kept("req:a"), &Finds::with([(B, broken)]));
    assert_eq!(found(&report)[0], ("dep:b", "not_observed"));
    assert!(report.findings[0].detail.contains("the disk said no"));
}

// ---- the pins a design keeps ----------------------------------------------------------------------------------------

/// Two pins of one design, a library, and one that names nowhere.
fn several() -> Vec<Pin> {
    vec![
        by_file("dep:1", " 1111 ", "one.json", None),
        watched("dep:2", "2222", None),
        Pin {
            graph_id: some(" "),
            ..pin("dep:library", "")
        },
        pin("dep:nowhere", "3333"),
        watched("dep:twice", "1111", None),
    ]
}

#[test]
fn a_search_names_each_pinned_design_it_did_not_look_in_and_why() {
    for (is_there, why) in [
        (None, "which a server holding many designs does not read"),
        (Some(true), "search that design itself"),
        (Some(false), "which is missing"),
    ] {
        let named = not_searched(several(), |path| {
            assert_eq!(path, "one.json");
            is_there
        });
        let designs: Vec<&str> = named.iter().map(|n| n.design.as_str()).collect();
        assert_eq!(designs, ["1111", "2222", "3333", "1111"]);
        assert!(named[0].why.contains(why), "{}", named[0].why);
        assert!(named[1].why.contains(ADDRESS));
        assert!(named[2].why.contains("nowhere to read it"));
        assert!(named.iter().all(|n| n.state.is_none()));
    }
    assert!(
        not_searched_note(2, false).starts_with("This search covered THIS design only. It pins 2")
    );
    assert!(not_searched_note(1, true).contains("`designs_searched`, and they pin 1"));
}

#[test]
fn a_design_pins_each_other_design_once_and_each_is_read_from_its_own_export_or_says_why_not() {
    let pins = Pins::of("aaaa".into(), several());
    let ids: Vec<&str> = pins.pinned.iter().map(|p| p.design.as_str()).collect();
    assert_eq!(ids, ["1111", "2222", "3333"]);
    assert_eq!(pins.named("1111").unwrap().dependency, "dep:1");
    assert!(pins.named("4444").is_none());
    let members = pins.as_members();
    assert_eq!(
        (members.hub.as_str(), &members.named),
        ("aaaa", &members.readable)
    );
    assert!(members.not_readable.is_empty());

    let there = |design: &str| {
        Files(BTreeMap::from([(
            "one.json",
            Ok(exported(design, "now", &[])),
        )]))
    };
    let state = |pin: &Pinned, files: &Files| match pin.readable(files) {
        Ok(path) => path.to_string(),
        Err(NotFound::NotRead { state, .. }) => state.to_string(),
        Err(other) => panic!("{other:?}"),
    };
    let [one, served, nowhere] = pins.pinned.as_slice() else {
        panic!("three")
    };
    assert_eq!(state(one, &there("1111")), "one.json");
    assert_eq!(state(one, &there("9999")), "unreadable");
    assert_eq!(state(one, &Files::default()), "missing");
    assert_eq!(state(served, &Files::default()), "not_reached");
    assert_eq!(state(nowhere, &Files::default()), "nowhere");
    let left = one.not_searched("not_read", "16 were read".into());
    assert_eq!(
        (left.design.as_str(), left.state),
        ("1111", Some("not_read"))
    );
}

/// A link into a design pinned by an export that reads must name a record there. The pins are read only for a write that
/// links into another design.
#[test]
fn a_write_that_links_to_nothing_in_a_pinned_design_is_refused() {
    let files = Files(BTreeMap::from([(
        "one.json",
        Ok(exported("1111", "now", &["req:a"])),
    )]));
    let asked = Cell::new(0);
    let refused = |links: serde_json::Value| {
        let args = json!({ "links": links, "related_to": "no list" });
        let pins = || {
            asked.set(asked.get() + 1);
            Ok(several())
        };
        links_to_nothing(pins, &files, |name| args.get(name)).unwrap()
    };
    let to = |design: &str, id: &str| json!({"other_design": design, "other_id": id});
    assert_eq!(
        refused(json!([{"other_id": "req:here"}, to(" ", "req:a")])),
        None
    );
    assert_eq!(asked.get(), 0);
    assert_eq!(
        refused(json!([
            to("1111", "req:a"),
            to("2222", "req:x"),
            to("9999", "req:x")
        ])),
        None
    );
    assert_eq!(asked.get(), 1);
    let words = refused(json!([to(" 1111 ", "req:left"), to("1111", "req:a")])).unwrap();
    assert!(
        words.starts_with("Nothing was written: 1 link(s)"),
        "{words}"
    );
    assert!(
        words.contains("req:left is not in design 1111's"),
        "{words}"
    );

    let args = json!({"links": [to("1111", "req:a")]});
    let failed = links_to_nothing(|| Err(GraphError::Stopped), &files, |name| args.get(name));
    assert_eq!(failed, Err(GraphError::Stopped));
}
