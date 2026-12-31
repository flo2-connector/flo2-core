//! `external_dependency`, `upstream_status` and what `search_design` says of the designs a design pins, beside
//! reflow2 0.105.0's, on the same designs (build 8 of 8, step 2; interface 8, sections 5 and 8; detailed design 9,
//! section 3).
//!
//! `captured/pins.json` holds five made-up designs on which reflow2 answered 99 calls on 2026-12-22, in order, each
//! design exported before the first, and the pins and their links as each design held them after the last:
//!
//! - declared: declarations of a library and of a design with nowhere to watch it, made, made again, cleared and
//!   refused, and each way a pinned design may stand to this one;
//! - by_export: designs watched by an export file reflow2 read, there and not there, unchanged, moved, never seen,
//!   and no longer watched; links into them, whose other ends are there, gone, moved or cannot be looked at; what
//!   another design sent and what was sent to one; and searches with each kind of pin;
//! - seventeen: more pins than one pass of reflow2 reads, all of them read here;
//! - by_address: a design watched at a second reflow2, which served it over HTTP, and one at a server that answers
//!   nobody;
//! - served_for_others: the same calls behind a stand-in for the trusted gateway, where reflow2 reaches out to
//!   nobody.
//!
//! `pinned` holds the pinned designs as reflow2 exported them, by the name of a state, and each call's `held` says
//! which state of which design could be reached when it was made: from its file, or from its server. Here the finder
//! gives exactly those, as read views, whatever place a pin names. So where reflow2 read a pinned design, the two
//! answers are held to be equal, fingerprints included; and where it did not, the differences are the ones interface
//! 10, section 8, names, and [`as_answered_here`] makes them on reflow2's side, counting each.
//!
//! Beside the comparison: what the finder is asked, and what flo2-core answers where reflow2 has no answer to compare.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use graph::{Reader as _, StopSignal, View};
use hub::finder::{Finder, Held, Members, NotFound};
use serde_json::{Value, json};
use tools::assemble::Assembled;
use tools::served::{Files, Session};

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{
    AsHere, Called, call_across, captured, design_named, difference, imported, masked,
    said_as_here, with_the_hints,
};

const CAPTURED: &str = include_str!("captured/pins.json");

/// The design most pins name.
const B: &str = "bbbbbbbbbbbbbbbb";

/// The three tools whose answers are compared; the other calls set the design up, and their own tools' comparisons
/// hold their answers.
const COMPARED: [&str; 3] = ["external_dependency", "upstream_status", "search_design"];

/// Why the finder here gives no design of this id.
fn not_held(id: &str) -> String {
    format!("Design {id} is not one the caller may read on this call.")
}

/// A stand-in for `host`'s finder: the designs it holds by id, each given as a read view, with how many are held at
/// once, and until when each find might wait.
#[derive(Default)]
struct Holds<'a> {
    designs: BTreeMap<String, &'a Assembled>,
    held: Arc<AtomicUsize>,
    most_held: AtomicUsize,
    asked: Mutex<Vec<(String, Option<Instant>)>>,
    /// Put around each view it gives, as the call path puts the call's.
    stop: Option<StopSignal>,
}

impl fmt::Debug for Holds<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Holds {:?}", self.designs.keys())
    }
}

#[derive(Debug)]
struct Found {
    view: View,
    held: Arc<AtomicUsize>,
}

impl Held<View> for Found {
    fn design(&self) -> &View {
        &self.view
    }
}

impl Drop for Found {
    fn drop(&mut self) {
        self.held.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Finder<View> for Holds<'_> {
    fn members(&self) -> Option<Members> {
        None
    }

    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<View>>, NotFound> {
        self.asked.lock().unwrap().push((id.to_string(), by));
        let design = self
            .designs
            .get(id)
            .ok_or_else(|| NotFound::NotHere(not_held(id)))?;
        let now = self.held.fetch_add(1, Ordering::SeqCst) + 1;
        self.most_held.fetch_max(now, Ordering::SeqCst);
        let mut view = design.design().view();
        if let Some(stop) = &self.stop {
            view = view.with_stop(stop.clone());
        }
        Ok(Box::new(Found {
            view,
            held: Arc::clone(&self.held),
        }))
    }

    fn is_here(&self, _id: &str) -> bool {
        false
    }
}

/// The pinned designs of the capture, by the name of their state.
fn states(file: &Value) -> BTreeMap<String, Assembled> {
    file["pinned"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(state, export)| (state.clone(), imported(&file["stamp"], export)))
        .collect()
}

/// A finder holding this state of the design `B`.
fn holding<'a>(states: &'a BTreeMap<String, Assembled>, state: &str) -> Holds<'a> {
    Holds {
        designs: BTreeMap::from([(B.to_string(), &states[state])]),
        ..Holds::default()
    }
}

/// How many times each named difference was met.
#[derive(Default, Debug, PartialEq)]
struct Differences {
    /// A pinned design nobody could look at: `missing`, `unreachable` or `refused` in reflow2, `not_observed` here.
    not_observed: usize,
    /// A baseline not taken: said in other words of an address, and said at all of an export's path.
    no_baseline: usize,
    /// reflow2's words offering an export's path, which flo2-core reads nowhere.
    export_works_too: usize,
    /// reflow2's words naming a tool or a skill flo2-core does not keep.
    not_kept: usize,
    /// The note on `tracked_designs`, where reflow2 serves many designs.
    tracked: usize,
    /// A pinned design past reflow2's sixteenth, which is read here.
    past_the_sixteenth: usize,
    /// A new pin declared without its version: refused in both, here by the tool and there by the argument check, since a
    /// pin already here may leave it out.
    a_new_pin_not_whole: usize,
}

const EXPORT_WORKS_TOO: &str = " For a design still kept beside its repository, `design_export` pointing at its \
                                committed export also works.";
const MIRROR_SURFACE: &str = " (`mirror_surface`, the link-projects skill)";

/// reflow2's reply with the differences interface 10, section 8, names, and no other.
fn as_answered_here(tool: &str, theirs: &Value, met: &RefCell<Differences>) -> Value {
    let mut reply = theirs.clone();
    let mut met = met.borrow_mut();
    match tool {
        "external_dependency" => {
            let place = |reply: &Value| {
                let p = &reply["properties"];
                (
                    p["dependency_graph_id"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    p["design_address"]
                        .as_str()
                        .or(p["design_export"].as_str())
                        .unwrap_or_default()
                        .to_string(),
                )
            };
            let (design, at) = place(&reply);
            let not_taken = json!({
                "taken": false,
                "state": "not_observed",
                "note": format!(
                    "No baseline was taken: nobody looked at the design watched at {at}. {} The watch is recorded. \
                     upstream_status will report `not_observed` until the design is reached, then `never_seen` until \
                     you re-declare to take the baseline.",
                    not_held(&design)
                ),
            });
            if reply["address_baseline"]["taken"] == json!(false) {
                reply["address_baseline"] = not_taken;
                met.no_baseline += 1;
            } else if reply["properties"].get("design_export").is_some()
                && reply["properties"].get("design_export_hash").is_none()
            {
                reply["export_baseline"] = not_taken;
                met.no_baseline += 1;
            }
        }
        "upstream_status" => {
            let ids: BTreeMap<String, String> = reply["members"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|m| {
                    (
                        m["dependency"].as_str().unwrap().to_string(),
                        m["graph_id"].as_str().unwrap().to_string(),
                    )
                })
                .collect();
            let nobody = ["missing", "unreachable", "refused"];
            for f in reply["findings"].as_array_mut().unwrap() {
                let kind = f["kind"].as_str().unwrap().to_string();
                let mut detail = f["detail"].as_str().unwrap().to_string();
                if nobody.contains(&kind.as_str()) {
                    let at = f["design_address"]
                        .as_str()
                        .or(f["design_export"].as_str())
                        .unwrap();
                    detail = format!(
                        "Nobody looked at {at} on this pass, so this says nothing about whether '{}' has moved. {}",
                        f["name"].as_str().unwrap(),
                        not_held(&ids[f["dependency"].as_str().unwrap()])
                    );
                    f["kind"] = json!("not_observed");
                    met.not_observed += 1;
                }
                if kind == "link_far_end_unreachable" {
                    for state in nobody {
                        detail = detail.replace(&format!("({state})"), "(not_observed)");
                    }
                }
                if kind == "not_watched" {
                    assert!(detail.ends_with(EXPORT_WORKS_TOO));
                    detail = detail.replace(EXPORT_WORKS_TOO, "");
                    met.export_works_too += 1;
                }
                if detail.contains(MIRROR_SURFACE) {
                    detail = detail.replace(MIRROR_SURFACE, "");
                    met.not_kept += 1;
                }
                f["detail"] = json!(detail);
            }
            if reply.as_object_mut().unwrap().remove("not_read").is_some() {
                // The seventeenth pin is of the design the first sixteen are, and as it was when it was declared.
                met.past_the_sixteenth += 1;
                let first = reply["findings"][0]["detail"].as_str().unwrap();
                let detail = first.replace("'valve 1'", "'valve 17'");
                let last = &mut reply["findings"][16];
                assert_eq!(last["dependency"], "dep:17");
                last["detail"] = json!(detail);
                last["kind"] = json!("unchanged");
                reply["members"][16]["record_state"] = json!("unchanged");
                reply["note"] = json!(
                    "17 upstream design(s) watched, none moved since this design last looked. Findings that say no \
                     baseline exists are listed rather than counted as agreement."
                );
            }
            let members = reply.get_mut("members").and_then(Value::as_array_mut);
            for m in members.into_iter().flatten() {
                if nobody.contains(&m["record_state"].as_str().unwrap()) {
                    m["record_state"] = json!("not_observed");
                }
            }
        }
        "search_design" => {
            let pins = reply.get("not_searched").is_some();
            if let Some(note) = reply.get_mut("tracked_note")
                && note.as_str().unwrap().contains("many designs")
            {
                *note = json!(if pins {
                    "`tracked_designs` was not served: this server does not read the export file a pin names. This \
                     search covered this design only; `not_searched` names its pinned designs. Search them through a \
                     hub's address, which searches every member of its view."
                } else {
                    "This design pins no other design (no external_dependency here names a graph_id), so \
                     `tracked_designs` had nothing to add: the search covered this design alone."
                });
                met.tracked += 1;
            }
        }
        _ => {}
    }
    AsHere::new().named_as_here(&mut reply);
    reply
}

/// A search's reply as it is compared here, on what a search says of the pins: its hits by id, for the order of equal
/// scores is a named difference (interface 15, "Different from reflow2"); without their scores, which move with the records a
/// revise replaced in each index, and which `search_design.rs` and the comparison on real designs hold; and without
/// the report of the index made for the first search.
fn on_the_pins(tool: &str, mut reply: Value) -> Value {
    if tool == "search_design" {
        let all = reply.as_object_mut().unwrap();
        all.remove("index_rebuilt");
        let hits = all["hits"].as_array_mut().unwrap();
        for hit in hits.iter_mut() {
            hit.as_object_mut().unwrap().remove("score");
        }
        hits.sort_by_key(|h| h["node_id"].to_string());
    }
    reply
}

/// The folder a session works in, with the export files that are there: only whether a file is there is looked at.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("flo2-core-pins-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// The files of the designs `held` holds, as reflow2 read them, and no other.
    fn holds(&self, held: &Value) {
        for (id, file) in [(B, "b.json"), ("1111111111111111", "late.json")] {
            let path = self.0.join(file);
            if held.get(id).is_some() {
                std::fs::write(path, "not a design: no tool opens it").unwrap();
            } else if path.exists() {
                std::fs::remove_file(path).unwrap();
            }
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_two_tools_and_a_search_over_pins_answer_as_reflow2_does() {
    let file = captured(CAPTURED);
    let states = states(&file);
    let met = RefCell::new(Differences::default());
    let mut found = Vec::new();
    let (mut compared, mut refusals) = (0, 0);
    for d in file["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = design_named(&file, name);
        let folder = Folder::new(name);
        let files = if d["served_for_others"] == json!(true) {
            Files::NotServed
        } else {
            Files::Served
        };
        for c in d["calls"].as_array().unwrap() {
            let (tool, label) = (c["tool"].as_str().unwrap(), c["label"].as_str().unwrap());
            let place = format!("{name} / {label}");
            folder.holds(&c["held"]);
            let others = Holds {
                designs: c["held"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(id, state)| (id.clone(), &states[state.as_str().unwrap()]))
                    .collect(),
                ..Holds::default()
            };
            let session = Session {
                working_folder: Some(folder.0.clone()),
                ..Session::default()
            };
            let got = call_across(&open, tool, &c["args"], session, files, &others);
            open.search().wait_confirmed().unwrap();
            assert!(others.most_held.load(Ordering::SeqCst) <= 1, "{place}");
            if !COMPARED.contains(&tool) {
                assert!(
                    got.answer.is_ok() && c.get("reply").is_some(),
                    "{place}: {:?}",
                    got.answer
                );
                continue;
            }
            compared += 1;
            match (&got.answer, c.get("reply"), c.get("refused")) {
                (Ok(ours), Some(theirs), None) => {
                    let ours = masked(with_the_hints(tool, &c["args"], ours.clone()));
                    let theirs = masked(as_answered_here(tool, theirs, &met));
                    found.extend(difference(
                        &on_the_pins(tool, ours),
                        &on_the_pins(tool, theirs),
                        &place,
                    ));
                }
                (Err(ours), None, Some(theirs)) => {
                    refusals += 1;
                    let theirs = said_as_here(theirs.as_str().unwrap());
                    let by_the_tool = tool == "external_dependency"
                        && theirs.contains("`version` is required and was not given")
                        && ours.contains(
                            "is no pin here yet, and a new one needs `version`, not given",
                        );
                    if by_the_tool {
                        met.borrow_mut().a_new_pin_not_whole += 1;
                    } else if *ours != theirs {
                        found.push(format!("{place}:\n  ours   {ours:?}\n  theirs {theirs:?}"));
                    }
                    assert!(!got.committed, "{place}: a refusal wrote");
                }
                (ours, _, _) => found.push(format!("{place}: ours {ours:?}, theirs {c}")),
            }
        }
        // The pins, the references and the links to them as the design holds them after the last call.
        let view = open.design().view();
        let mut ours: Vec<Value> = view
            .records_of_type("Resource")
            .unwrap()
            .map(|r| {
                let r = r.unwrap();
                json!({"node_id": r.id, "node_type": r.record_type, "properties": r.properties})
            })
            .collect();
        ours.sort_by_key(|r| r["node_id"].to_string());
        let mut links: Vec<Value> = view
            .links_of_type("REQUIRES_RESOURCE")
            .unwrap()
            .map(|l| {
                let l = l.unwrap();
                json!({"edge_type": l.link_type, "from_id": l.from, "properties": l.properties, "to_id": l.to})
            })
            .collect();
        links.sort_by_key(|l| l["to_id"].to_string());
        for (ours, theirs) in [
            (json!(ours), &d["resources_after"]),
            (json!(links), &d["links_after"]),
        ] {
            found.extend(difference(&ours, theirs, &format!("{name} / after")));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
    assert_eq!((compared, refusals), (90, 8), "every captured call is made");
    assert_eq!(
        met.into_inner(),
        Differences {
            not_observed: 8,
            no_baseline: 4,
            export_works_too: 7,
            not_kept: 2,
            tracked: 2,
            past_the_sixteenth: 1,
            a_new_pin_not_whole: 1,
        }
    );
}

/// The design the calls below are made on, and the pinned design's two states.
struct Pinning {
    states: BTreeMap<String, Assembled>,
    open: Assembled,
}

impl Pinning {
    fn new() -> Self {
        let file = captured(CAPTURED);
        Self {
            states: states(&file),
            open: design_named(&file, "served_for_others"),
        }
    }

    fn asked(&self, tool: &str, args: &Value, files: Files, others: &dyn Finder<View>) -> Called {
        call_across(&self.open, tool, args, Session::default(), files, others)
    }

    /// The finding on the pin `dep:b`, asked where the program serves others.
    fn status(&self, others: &dyn Finder<View>) -> Value {
        let got = self.asked("upstream_status", &json!({}), Files::NotServed, others);
        let report = got.answer.unwrap();
        report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["dependency"] == "dep:b")
            .unwrap_or_else(|| panic!("nothing on dep:b: {report}"))
            .clone()
    }
}

fn pin(more: Value) -> Value {
    let mut args = json!({"id": "dep:b", "name": "valve", "source": "https://example.com/valve", "version": "v1",
        "graph_id": B, "relation": ["part_of"]});
    for (k, v) in more.as_object().unwrap() {
        args[k] = v.clone();
    }
    args
}

const AT: &str = "https://designs.example/g/bbbbbbbbbbbbbbbb/mcp";

/// The named difference decided on 2026-12-22: where the program serves others, reflow2 answers `refused` for every
/// design watched at an address, and flo2-core reads the one its finder gives, says whether it moved, and never moves
/// the baseline itself.
#[test]
fn served_for_others_a_pinned_design_the_finder_gives_is_read_and_said_to_have_moved_or_not() {
    let p = Pinning::new();
    let first = holding(&p.states, "b, first");
    let got = p.asked(
        "external_dependency",
        &pin(json!({"design_address": AT, "design_address_seen_at": "2026-12-01"})),
        Files::NotServed,
        &first,
    );
    let reply = got.answer.unwrap();
    let taken = &reply["address_baseline"];
    assert_eq!(
        (&taken["taken"], &taken["graph_id"], &taken["nodes"]),
        (&json!(true), &json!(B), &json!(3)),
        "{reply}"
    );
    assert_eq!(
        reply["properties"]["design_address_hash"],
        taken["fingerprint"]
    );
    assert_eq!(p.status(&first)["kind"], "unchanged");
    let moved = holding(&p.states, "b, moved");
    for _ in 0..2 {
        assert_eq!(
            p.status(&moved)["kind"],
            "moved",
            "a read moves no baseline"
        );
    }
    // Declaring again is the acknowledgement: the baseline is taken again, and its old day goes.
    let again = pin(json!({"version": "v2"}));
    p.asked("external_dependency", &again, Files::NotServed, &moved)
        .answer
        .unwrap();
    let f = p.status(&moved);
    assert_eq!(
        (&f["kind"], &f["detail"]),
        (
            &json!("unchanged"),
            &json!("'valve' is exactly as this design last saw it, on a date nobody recorded.")
        )
    );
}

/// What the finder does not give is said not to have been looked at, with why, and never to be unchanged: a pin with
/// a baseline and one without.
#[test]
fn a_design_the_finder_does_not_give_is_not_observed_with_why_and_never_unchanged() {
    let p = Pinning::new();
    let first = holding(&p.states, "b, first");
    let nobody = Holds::default();
    let declare = |others: &dyn Finder<View>| {
        p.asked(
            "external_dependency",
            &pin(json!({ "design_address": AT })),
            Files::NotServed,
            others,
        )
        .answer
        .unwrap()
    };
    declare(&first);
    let not_reached = p.status(&nobody);
    assert_eq!(not_reached["kind"], "not_observed");
    assert_eq!(
        not_reached["detail"],
        json!(format!(
            "Nobody looked at {AT} on this pass, so this says nothing about whether 'valve' has moved. {}",
            not_held(B)
        ))
    );
    // Declared again while it cannot be reached, it is declared all the same and says no baseline was taken.
    let reply = declare(&nobody);
    assert_eq!(reply["address_baseline"]["taken"], false);
    assert!(
        reply["properties"].get("design_address_hash").is_none(),
        "{reply}"
    );
    assert_eq!(p.status(&nobody)["kind"], "not_observed");
    assert_eq!(p.status(&first)["kind"], "never_seen");
}

/// Served for others no path is opened: one named on the call is refused before anything is written; one a pin
/// already holds, as an imported design's may, is watched by the design's id instead, and a search does not look
/// whether its file is there.
#[test]
fn served_for_others_a_path_is_refused_and_one_a_pin_already_holds_is_not_looked_at() {
    let p = Pinning::new();
    let first = holding(&p.states, "b, first");
    let folder = Folder::new("a-path");
    folder.holds(&json!({ B: "b, first" }));
    let path = folder.0.join("b.json").to_string_lossy().into_owned();
    let named = pin(json!({ "design_export": path }));
    let refused = p.asked("external_dependency", &named, Files::NotServed, &first);
    assert!(
        refused
            .answer
            .unwrap_err()
            .starts_with("a path is not served here; ")
            && !refused.committed
    );
    assert!(
        first.asked.lock().unwrap().is_empty(),
        "refused before a find"
    );
    // Declared where a path may be named, and then served for others.
    p.asked("external_dependency", &named, Files::Served, &first)
        .answer
        .unwrap();
    assert_eq!(p.status(&first)["kind"], "unchanged");
    let search = |files| {
        let found = p.asked("search_design", &json!({"query": "pump"}), files, &first);
        found.answer.unwrap()["not_searched"][0]["why"].to_string()
    };
    assert!(search(Files::NotServed).contains("which a server holding many designs does not read"));
    assert!(search(Files::Served).contains("search that design itself to see what it holds"));
    folder.holds(&json!({}));
    assert!(search(Files::Served).contains("which is missing"));
    assert!(search(Files::NotServed).contains("which a server holding many designs does not read"));
}

/// A pin that names no design's id cannot be read by it: it is recorded, and both tools say why nobody looked.
#[test]
fn a_pin_that_names_no_design_id_is_said_to_be_read_nowhere() {
    let p = Pinning::new();
    let first = holding(&p.states, "b, first");
    let mut args = pin(json!({"design_address": AT, "relation": []}));
    args.as_object_mut().unwrap().remove("graph_id");
    let reply = p
        .asked("external_dependency", &args, Files::NotServed, &first)
        .answer
        .unwrap();
    let why =
        "This pin names no design's id (`graph_id`), and a pinned design is read only by its id.";
    assert!(
        reply["address_baseline"]["note"]
            .as_str()
            .unwrap()
            .contains(why)
    );
    let f = p.status(&first);
    assert_eq!(f["kind"], "not_observed");
    assert!(f["detail"].as_str().unwrap().ends_with(why), "{f}");
    assert!(first.asked.lock().unwrap().is_empty());
}

/// A declaration asks while its batch is open, so it waits at most five seconds, half of what another write waits for
/// its turn; the pass over the pins waits under the call's one clock, 25 seconds from when the call arrived.
#[test]
fn a_declaration_waits_five_seconds_for_a_design_and_a_pass_waits_by_the_calls_clock() {
    let p = Pinning::new();
    let first = holding(&p.states, "b, first");
    let args = pin(json!({ "design_address": AT }));
    let before = Instant::now();
    p.asked("external_dependency", &args, Files::NotServed, &first)
        .answer
        .unwrap();
    let after = Instant::now();
    let by = first.asked.lock().unwrap()[0].1.expect("a clock");
    let five = Duration::from_secs(5);
    assert!(before + five <= by && by <= after + five);

    first.asked.lock().unwrap().clear();
    let arrived = Instant::now() - Duration::from_secs(3);
    let session = Session {
        arrived,
        ..Session::default()
    };
    call_across(
        &p.open,
        "upstream_status",
        &json!({}),
        session,
        Files::NotServed,
        &first,
    )
    .answer
    .unwrap();
    assert_eq!(
        *first.asked.lock().unwrap(),
        [(B.to_string(), Some(arrived + Duration::from_secs(25)))]
    );
}

/// A call stopped while it reads the pinned design ends there: nothing is written, and nothing is said of the design.
#[test]
fn a_call_stopped_while_it_reads_the_pinned_design_ends_and_writes_nothing() {
    let p = Pinning::new();
    let stop = StopSignal::new();
    let first = Holds {
        stop: Some(stop.clone()),
        ..holding(&p.states, "b, first")
    };
    let args = pin(json!({ "design_address": AT }));
    p.asked("external_dependency", &args, Files::NotServed, &first)
        .answer
        .unwrap();
    stop.raise();
    let changed = pin(json!({"design_address": AT, "version": "v2"}));
    for (tool, args) in [
        ("external_dependency", &changed),
        ("upstream_status", &json!({})),
    ] {
        let got = p.asked(tool, args, Files::NotServed, &first);
        assert!(got.answer.is_err(), "{tool}: {:?}", got.answer);
        assert!(!got.committed);
    }
    let view = p.open.design().view();
    let stored = view.record("Resource", "dep:b").unwrap().unwrap();
    assert_eq!(json!(stored.properties)["version"], "v1");
}
