//! A change's spread carried through a hub, beside reflow2 0.105.0's answers to the same calls of `propagate_from`
//! (build 8 of 8, step 4; interface 8, sections 3 and 9; detailed design 9, "Carrying a change's spread into other
//! members", and choices H2 and H3).
//!
//! `captured/a_walk_on_a_hub.json` holds nine made-up designs, each as reflow2 exported it, and 72 calls reflow2 answered
//! on 2026-12-22, served over HTTP behind a stand-in for the trusted gateway, with none named, and on a person's own
//! machine. The hub keeps a reference to the tank, the valve to the hub, the tank to the valve and the gauge, which the
//! host names first, to the tank: a circle, two designs in a row, and one reached only from a design come to later. Two
//! more are pinned by the hub, one across an interface it uses and one as a part, and are not entered for it; one is not
//! readable, one not served, one refers to what a line of reasoning comes to, and one to what no walk reaches.
//!
//! Each call is made here through the call path, on the same designs in memory, as `reflow2_hub.rs` makes its own. Every
//! difference is one interface 10, section 8, names, made on reflow2's side by [`as_answered_here`] and counted.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use callpath::session::{CallFacts, Counts, WayOfRunning};
use callpath::{OpenDesign, Program};
use hub::finder::{Finder, Held, Members, NotFound};
use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};

#[path = "shared/on_a_hub.rs"]
#[allow(dead_code)]
mod on_a_hub;
#[path = "../../tools/tests/shared/scaled_design.rs"]
#[allow(dead_code)]
mod scaled_design;
use on_a_hub::{Folder, HUB, called, connection, difference, facts, without_added};

#[cfg(feature = "rocksdb")]
#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;

#[cfg(feature = "rocksdb")]
#[path = "shared/hub_over_the_protocol.rs"]
mod hub_over_the_protocol;

const CAPTURED: &str = include_str!("captured/a_walk_on_a_hub.json");

const VALVE: &str = "1111111111111111";
const TANK: &str = "2222222222222222";
/// The gauge, which the host names before the tank it refers to.
const EARLY: &str = "3333333333333333";
const USED: &str = "4444444444444444";
const PART: &str = "5555555555555555";
const REASON: &str = "8888888888888888";
const LOOSE: &str = "9999999999999999";
/// The members of most calls, in the order the host names them.
const VIEW: [&str; 7] = [EARLY, VALVE, TANK, USED, PART, REASON, LOOSE];

const TOOL: &str = "propagate_from";

/// The field flo2-core adds, in a reply and in each other design's radius.
const FIELD: &str = "increments_reached";

/// What reflow2's reply carries that needs its evaluator (interface 10, section 8).
const NOT_CARRIED: [&str; 7] = [
    "inferences",
    "reasons_to_exist_lost",
    "arguments_lost",
    "objections_returning",
    "checks_gone_stale",
    "rulings_lost",
    "equivalents_reached",
];

/// How many times each named difference was met.
#[derive(Debug, Default, PartialEq)]
struct Differences {
    /// A reply, or a radius in it, holds what the evaluator says.
    evaluated: usize,
    /// A design is entered at the conclusion of a step whose premise the walk reached, when the conclusion itself lies
    /// past the depth: only the evaluator follows a line of reasoning past it.
    past_the_depth: usize,
    /// On our side: a radius of another design says which open increments it reaches.
    increments: usize,
    /// A read of every design is held to its size as one reply; reflow2 holds each design's own (since 2026-12-24).
    held: usize,
}

/// A read of every design at a size its reply is over: which designs answered, and not what is left of each here, which
/// `reflow2_hub.rs` holds. The words the reply says of it are taken off.
fn held_as_one(data: &mut Value) {
    let designs: Vec<Value> = data["by_design"]
        .as_object()
        .unwrap()
        .keys()
        .map(|id| json!(id))
        .collect();
    data["by_design"] = json!({ "designs": designs });
    let note = data["view_note"].as_str().unwrap();
    let ours = note.find(" The designs' replies together were over");
    data["view_note"] = json!(note[..ours.unwrap_or(note.len())]);
}

/// Each design's own part of a reply: the reply itself, or each under `by_design`.
fn parts(data: &mut Value) -> Vec<&mut Value> {
    if data.get("by_design").is_some() {
        let parts = data["by_design"].as_object_mut().unwrap();
        return parts.values_mut().collect();
    }
    vec![data]
}

/// The radius of each design a part was carried into.
fn radii(part: &mut Value) -> Vec<&mut Value> {
    let rows = part.get_mut("across_designs").and_then(Value::as_array_mut);
    rows.into_iter()
        .flatten()
        .filter_map(|row| row.get_mut("radius"))
        .collect()
}

/// Our answer as the capture keeps one, with the field flo2-core adds taken off, wherever a walk holds it.
fn as_kept(answer: &Result<CallToolResult, ErrorData>, met: &mut Differences) -> Value {
    let reply = match answer {
        Err(e) => return json!({"error": {"code": e.code.0, "message": e.message}}),
        Ok(reply) => reply,
    };
    let mut result = serde_json::to_value(reply).unwrap();
    // The protocol's own mark on a reply, which rmcp leaves out for the version these calls were made in.
    result.as_object_mut().unwrap().remove("resultType");
    if reply.is_error == Some(true) {
        return json!({ "result": result });
    }
    let text = result["content"][0]["text"].as_str().unwrap();
    let sentence = text.split("\n\n").next().unwrap();
    result["content"] = if sentence.starts_with("This reply is a VIEW") {
        json!([sentence])
    } else {
        json!(["<the data>"])
    };
    if result["structuredContent"]["view_note"]
        .as_str()
        .is_some_and(|note| note.contains("held_to_a_share"))
    {
        met.held += 1;
        held_as_one(&mut result["structuredContent"]);
        return json!({ "result": result });
    }
    for part in parts(&mut result["structuredContent"]) {
        for radius in radii(part) {
            let field = radius.as_object_mut().unwrap().remove(FIELD);
            met.increments += usize::from(field.is_some());
        }
        *part = without_added(TOOL, part.take());
    }
    json!({ "result": result })
}

/// reflow2's answer with the differences interface 10, section 8, names, and no other.
fn as_answered_here(theirs: &Value, met: &mut Differences) -> Value {
    let mut answer = json!({});
    for name in ["error", "result"] {
        if let Some(part) = theirs.get(name) {
            answer[name] = part.clone();
        }
    }
    let Some(data) = answer.pointer_mut("/result/structuredContent") else {
        return answer;
    };
    let size = theirs["args"]["budget_chars"].as_u64();
    if data.get("by_design").is_some()
        && size.is_some_and(|size| data.to_string().len() as u64 > size)
    {
        held_as_one(data);
        return answer;
    }
    for part in parts(data) {
        let rows = part.get("across_designs").and_then(Value::as_array);
        if theirs["args"]["max_depth"] == json!(1)
            && let Some(at) = rows.and_then(|r| r.iter().position(|r| r["design"] == REASON))
        {
            met.past_the_depth += 1;
            let row = part["across_designs"].as_array_mut().unwrap().remove(at);
            let through = row["entered_at"].as_array().unwrap();
            let crossings = part["boundary_crossings"].as_array_mut().unwrap();
            crossings.retain(|id| !through.contains(id));
        }
        let mut walks = radii(part);
        let mut evaluated = 0;
        let mut take_off = |walk: &mut Value| {
            let before = walk.as_object().map(serde_json::Map::len);
            if let Some(walk) = walk.as_object_mut() {
                walk.retain(|field, _| !NOT_CARRIED.contains(&field.as_str()));
            }
            evaluated += usize::from(walk.as_object().map(serde_json::Map::len) != before);
        };
        walks.iter_mut().for_each(|walk| take_off(walk));
        take_off(part);
        met.evaluated += evaluated;
    }
    answer
}

#[test]
fn a_change_through_a_hub_reaches_what_it_reaches_in_reflow2() {
    let file: Value = serde_json::from_str(CAPTURED).unwrap();
    let program = Program::new(callpath::VERSION).unwrap();
    let folder = Folder::of(&program, &file["designs"], &file["stamp"]);
    let mut met = Differences::default();
    let mut found = Vec::new();
    let mut compared = 0;
    for run in file["runs"].as_array().unwrap() {
        let (name, way) = (run["run"].as_str().unwrap(), run["way"].as_str().unwrap());
        let connection = connection(match way {
            "own" => WayOfRunning::OwnMachine,
            "gateway" => WayOfRunning::Hosted {
                gateway: Some("flo2.io".into()),
            },
            _ => WayOfRunning::Hosted { gateway: None },
        });
        for c in run["calls"].as_array().unwrap() {
            let label = c["label"].as_str().unwrap();
            let facts = facts(&folder, way, &c["meta"]);
            let counts = Counts::default();
            let (ours, _) = called(
                &program,
                &folder,
                TOOL,
                &c["args"],
                &connection,
                &facts,
                &counts,
            );
            let ours = as_kept(&ours, &mut met);
            let theirs = as_answered_here(c, &mut met);
            found.extend(difference(&ours, &theirs, &format!("{name} / {label}")));
            compared += 1;
        }
    }
    assert!(
        found.is_empty(),
        "{} differ\n{}",
        found.len(),
        found.join("\n")
    );
    assert_eq!(compared, 72, "every captured call is made");
    assert_eq!(
        folder.most_held.load(Ordering::SeqCst),
        1,
        "one design is held at a time, the one a call is aimed at among them"
    );
    assert_eq!(
        met,
        Differences {
            evaluated: 2,
            past_the_depth: 1,
            increments: 26,
            held: 1,
        }
    );
}

/// The designs of the capture behind the gateway, and calls on the hub.
struct Hub {
    program: Program,
    folder: Arc<Folder>,
}

impl Hub {
    fn new() -> Self {
        Self::allowing(None)
    }

    /// With this much time for a walk, in place of its own 25 seconds.
    fn allowing(time: Option<Duration>) -> Self {
        let mut program = Program::new(callpath::VERSION).unwrap();
        if let Some(time) = time {
            program = program.allowing_every_design(time);
        }
        let file: Value = serde_json::from_str(CAPTURED).unwrap();
        Self {
            folder: Folder::of(&program, &file["designs"], &file["stamp"]),
            program,
        }
    }

    fn facts(&self, view: &[&str]) -> CallFacts {
        let readable: Vec<&str> = view.iter().copied().chain([HUB]).collect();
        let meta = json!({
            "reflow2/view_graph_ids": view, "reflow2/readable_graph_ids": readable,
        });
        facts(&self.folder, "gateway", &meta)
    }

    /// The reply's data, and each find made for it: the design's id, and until when it might wait.
    fn ask(&self, a: Value, facts: &CallFacts) -> (Value, Vec<(String, Option<Instant>)>) {
        let way = WayOfRunning::Hosted {
            gateway: Some("flo2.io".into()),
        };
        let connection = connection(way);
        let counts = Counts::default();
        let (answer, _) = called(
            &self.program,
            &self.folder,
            TOOL,
            &a,
            &connection,
            facts,
            &counts,
        );
        let asked = std::mem::take(&mut *self.folder.asked.lock().unwrap());
        (answer.unwrap().structured_content.unwrap(), asked)
    }
}

/// The same calls made on the program itself (build 8, step 7): hosted over HTTP behind the gateway, with no gateway, and
/// over the input and output of a program that holds the one design.
#[cfg(feature = "rocksdb")]
#[test]
fn a_change_through_a_hub_reaches_over_the_protocol_what_it_reaches_in_reflow2() {
    let file: Value = serde_json::from_str(CAPTURED).unwrap();
    let mut found = Vec::new();
    let mut made = 0;
    let runs = file["runs"].as_array().unwrap().iter();
    hub_over_the_protocol::each_call(&file, runs, |run, c, answer| {
        let label = c["label"].as_str().unwrap();
        let ours = as_kept(&answer, &mut Differences::default());
        let theirs = as_answered_here(c, &mut Differences::default());
        found.extend(difference(&ours, &theirs, &format!("{run} / {label}")));
        made += 1;
    });
    assert!(
        found.is_empty(),
        "{} differ\n{}",
        found.len(),
        found.join("\n")
    );
    assert_eq!(made, 72, "every captured call is made");
}

/// How often `design` was asked for.
fn times(asked: &[(String, Option<Instant>)], design: &str) -> usize {
    asked.iter().filter(|(id, _)| id == design).count()
}

/// The designs of a reply's `across_designs`, in order.
fn entered(reply: &Value) -> Vec<&str> {
    let rows = reply["across_designs"].as_array().unwrap();
    rows.iter().map(|r| r["design"].as_str().unwrap()).collect()
}

/// Choice H2: each design's references are read once for a call and kept, so the gauge, which is asked before the walk
/// has come to the tank it refers to, is entered from the tank with one more ask, and a design entered as soon as it is
/// read is asked for once; a reply made again to fit its size asks for nothing again; and a call on every design reads
/// each one's references once, whichever designs its walks set out from.
#[test]
fn each_designs_references_are_read_once_and_each_is_walked_once() {
    let hub = Hub::new();
    let facts = hub.facts(&VIEW);
    let (whole, asked) = hub.ask(json!({"seed_ids": ["req:h1"], "member": HUB}), &facts);
    assert_eq!(entered(&whole), [VALVE, TANK, EARLY]);
    for (design, wanted) in [
        (VALVE, 1),
        (TANK, 2),
        (EARLY, 2),
        (USED, 1),
        (PART, 1),
        (REASON, 1),
        (LOOSE, 1),
        // The walk set out from the hub, so its references are not asked for.
        (HUB, 0),
    ] {
        assert_eq!(times(&asked, design), wanted, "{design}: {asked:?}");
    }
    // From the valve: the valve to walk it, let go, and again to answer; and the same when the reply is made again.
    let from_the_valve = |budget: Option<u64>| {
        let mut a = json!({"seed_ids": ["req:a1"], "member": VALVE});
        if let Some(budget) = budget {
            a["budget_chars"] = json!(budget);
        }
        let (reply, asked) = hub.ask(a, &facts);
        let designs: Vec<String> = asked.into_iter().map(|(id, _)| id).collect();
        (reply, designs)
    };
    let (whole, asked) = from_the_valve(None);
    assert_eq!(entered(&whole), [TANK, HUB, EARLY]);
    assert_eq!((&asked[0][..], &asked[asked.len() - 1][..]), (VALVE, VALVE));
    assert_eq!(asked.iter().filter(|id| *id == VALVE).count(), 2);
    let (held, asked_again) = from_the_valve(Some(2500));
    let note = held["view_note"].as_str().unwrap();
    assert!(note.contains("the design was asked at"), "{note}");
    assert_eq!(asked_again, asked);
    // From every design: two asks for each member's own turn, one to read its references, one for each walk into it.
    let (every, asked) = hub.ask(json!({"seed_ids": ["req:h1"]}), &facts);
    assert_eq!(entered(&every["by_design"][HUB]), [VALVE, TANK, EARLY]);
    for (design, wanted) in [(VALVE, 3), (TANK, 4), (EARLY, 4), (USED, 3), (HUB, 1)] {
        assert_eq!(times(&asked, design), wanted, "{design}: {asked:?}");
    }
    assert_eq!(hub.folder.most_held.load(Ordering::SeqCst), 1);
}

/// The hub's own finder, but that `member`, once found `before` times, opens only when the call's clock has ended.
#[derive(Debug)]
struct Late {
    lists: Arc<dyn Finder<OpenDesign>>,
    member: &'static str,
    before: AtomicUsize,
}

impl Finder<OpenDesign> for Late {
    fn members(&self) -> Option<Members> {
        self.lists.members()
    }

    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<OpenDesign>>, NotFound> {
        if id == self.member {
            if self.before.load(Ordering::SeqCst) == 0 {
                let by = by.expect("a design a walk may enter is asked for under the call's clock");
                std::thread::sleep(by.saturating_duration_since(Instant::now()));
                return Err(NotFound::NotInTime("not open in time".into()));
            }
            self.before.fetch_sub(1, Ordering::SeqCst);
        }
        self.lists.find(id, by)
    }

    fn is_here(&self, id: &str) -> bool {
        self.lists.is_here(id)
    }
}

/// Choices H2 and H3: a walk has one clock whatever design the call was aimed at. A design it did not come to in time is
/// named, with whether its turn had begun and where the change goes on in it when that is known, and never left out;
/// the call's own design is answered whole, and is asked for under no clock.
#[test]
fn a_design_the_walk_does_not_come_to_in_time_is_named() {
    let named = |reply: &Value| -> Vec<(String, bool, Value)> {
        let rows = reply["not_reached"].as_array().unwrap();
        rows.iter()
            .map(|r| {
                assert_eq!(r["why"], "budget");
                let design = r["design"].as_str().unwrap().to_string();
                (design, r["started"] == json!(true), r["entered_at"].clone())
            })
            .collect()
    };
    let from_the_hub = json!({"seed_ids": ["req:h1"], "member": HUB});
    let from_the_valve = json!({"seed_ids": ["req:a1"], "member": VALVE});
    let whole: [&[&str]; 2] = [&[VALVE], &[]];
    // The tank opens too late to be read, so whether it, and the gauge after it, refers to what was reached is not
    // known; or it was read, and opens too late to be walked, when the gauge has been read and does not wait on it.
    let unread = vec![
        (TANK.to_string(), true, Value::Null),
        (EARLY.to_string(), false, Value::Null),
    ];
    let not_walked = vec![(
        TANK.to_string(),
        true,
        json!([format!("{TANK}:xref:{VALVE}:req:a1")]),
    )];
    for (before, wanted) in [(0, unread), (1, not_walked)] {
        for ((a, own), entered_by) in [(&from_the_hub, 3), (&from_the_valve, 7)].iter().zip(whole) {
            // The tank is entered from the valve as soon as it is read, so nothing keeps it from being walked.
            if before == 1 && a["member"] == json!(VALVE) {
                continue;
            }
            let hub = Hub::allowing(Some(Duration::from_secs(1)));
            let facts = hub.facts(&[VALVE, TANK, EARLY]);
            let lists = Arc::clone(&facts.finder);
            let late = facts.with_finder(Arc::new(Late {
                lists,
                member: TANK,
                before: AtomicUsize::new(before),
            }));
            let (reply, asked) = hub.ask((*a).clone(), &late);
            assert_eq!(named(&reply), wanted, "{a}: {reply}");
            assert_eq!(entered(&reply), entered_by, "{a}: {reply}");
            assert_eq!(reply["total_impacted"], json!(own), "{a}: {reply}");
            let clock = &reply["time_budget"];
            assert_eq!(
                (&clock["budget_ms"], &clock["complete"]),
                (&json!(1000), &json!(false))
            );
            for (design, by) in &asked {
                let own = a["member"] == json!(design);
                assert_eq!(by.is_none(), own, "{design} of {a}: {asked:?}");
            }
        }
    }
    // Held to a size that gives up rows of the designs entered, each is named still.
    let hub = Hub::allowing(Some(Duration::ZERO));
    let facts = hub.facts(&VIEW);
    let mut small = from_the_hub.clone();
    small["budget_chars"] = json!(600);
    let (reply, asked) = hub.ask(small, &facts);
    let designs: Vec<String> = named(&reply).into_iter().map(|(id, _, _)| id).collect();
    assert_eq!(designs, VIEW, "{reply}");
    assert_eq!(asked, [], "a clock that has ended opens nothing");
    // A call on every design: the walk of the hub's own takes the clock to its end, and the hub is answered still.
    let (every, _) = hub.ask(json!({"seed_ids": ["req:h1"]}), &facts);
    assert_eq!(every["by_design"][HUB]["total_impacted"], json!(3));
    assert_eq!(every["not_reached"].as_array().unwrap().len(), VIEW.len());
    // With time for everything, nothing is said of a clock.
    let hub = Hub::new();
    let (reply, _) = hub.ask(from_the_hub, &hub.facts(&VIEW));
    assert!(reply.get("not_reached").is_none() && reply.get("time_budget").is_none());
}

/// The hub's own finder on a host with no place for `member`, once it was found `before` times.
#[derive(Debug)]
struct NoPlace {
    lists: Arc<dyn Finder<OpenDesign>>,
    member: &'static str,
    before: AtomicUsize,
}

impl Finder<OpenDesign> for NoPlace {
    fn members(&self) -> Option<Members> {
        self.lists.members()
    }

    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<OpenDesign>>, NotFound> {
        if id == self.member {
            if self.before.load(Ordering::SeqCst) == 0 {
                return Err(NotFound::NotNow(format!(
                    "design {id} could not be read right now: every design is busy."
                )));
            }
            self.before.fetch_sub(1, Ordering::SeqCst);
        }
        self.lists.find(id, by)
    }

    fn is_here(&self, id: &str) -> bool {
        self.lists.is_here(id)
    }
}

/// Interface 8, section 6: a design that cannot be opened now is a row that says why, to be read or to be walked, and
/// the walk goes on elsewhere.
#[test]
fn a_design_that_cannot_be_opened_now_is_a_row_that_says_why() {
    for (before, entered_by) in [(0, [TANK, VALVE, TANK].to_vec()), (1, vec![VALVE, TANK])] {
        let hub = Hub::new();
        let facts = hub.facts(&[TANK, VALVE]);
        let lists = Arc::clone(&facts.finder);
        let facts = facts.with_finder(Arc::new(NoPlace {
            lists,
            member: TANK,
            before: AtomicUsize::new(before),
        }));
        let (reply, _) = hub.ask(json!({"seed_ids": ["req:h1"], "member": HUB}), &facts);
        assert_eq!(entered(&reply), entered_by, "{reply}");
        for row in reply["across_designs"].as_array().unwrap() {
            let why = format!("design {TANK} could not be read right now: every design is busy.");
            assert_eq!(row.get("not_walked").is_some(), row["design"] == TANK);
            if row["design"] == TANK {
                assert_eq!(row["not_walked"], why);
            }
        }
    }
}

/// Interface 10, section 11: each other design's radius names the open increments of that design it reaches, their ids
/// marked with it, on the terms of the reply's own field: outside the size a reply is held to, and absent on a design
/// with none.
#[test]
fn each_other_designs_radius_names_the_open_increments_it_reaches() {
    let hub = Hub::new();
    let facts = hub.facts(&VIEW);
    let a = json!({"seed_ids": ["req:a1"], "member": VALVE});
    let (whole, _) = hub.ask(a.clone(), &facts);
    assert_eq!(whole.get(FIELD), None, "the valve holds no open increment");
    let rows = whole["across_designs"].as_array().unwrap();
    assert_eq!(rows[0]["design"], TANK);
    let wanted = json!({
        "count": 1,
        "items": [{"epoch_id": format!("{TANK}:epoch:next"), "name": "The next one"}],
        "records_in_radius": 4,
    });
    assert_eq!(rows[0]["radius"][FIELD], wanted, "{whole}");
    for row in &rows[1..] {
        assert_eq!(row["radius"].get(FIELD), None, "{row}");
    }
    let mut small = a;
    small["budget_chars"] = json!(2500);
    let (held, _) = hub.ask(small, &facts);
    let rows = held["across_designs"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{held}");
    assert_eq!(rows[0]["radius"][FIELD], wanted, "{held}");
}

/// What a walk over several designs takes, on made-up designs open in memory: five of the everyday size, each referring
/// to the one before, and a hub with sixty small members that refer to nothing it reaches. A time changes from one
/// machine to the next, so it is run by hand, on a release build, and what it measured is written into docs/checks.md:
/// `cargo test -p host --release --test reflow2_hub_walk -- --ignored --nocapture`.
#[test]
#[ignore = "a timing, run by hand on a release build: see this test's note"]
fn what_a_walk_over_several_designs_takes() {
    let program = Program::new(callpath::VERSION).unwrap();
    let id = |n: usize| {
        if n == 0 {
            HUB.to_string()
        } else {
            format!("{n:016x}")
        }
    };
    let refers = |doc: &mut Value, from: &str, design: &str, record: &str| {
        let xref = format!("xref:{design}:{record}");
        doc["nodes"].as_array_mut().unwrap().push(
            json!({"node_type": "Resource", "node_id": xref, "properties": {
            "name": record, "resource_type": "design-node-reference", "design_graph_id": design,
            "design_node_id": record}}),
        );
        let link =
            json!({"edge_type": "DEPENDS_ON", "from_id": from, "to_id": xref, "properties": {}});
        doc["edges"].as_array_mut().unwrap().push(link);
    };
    let timed = |label: &str, folder: &Arc<Folder>, view: &[String], a: Value| {
        let readable: Vec<String> = view.iter().cloned().chain([HUB.to_string()]).collect();
        let meta = json!({"reflow2/view_graph_ids": view, "reflow2/readable_graph_ids": readable});
        let facts = facts(folder, "gateway", &meta);
        let connection = connection(WayOfRunning::Hosted {
            gateway: Some("flo2.io".into()),
        });
        let counts = Counts::default();
        let began = Instant::now();
        let (answer, _) = called(&program, folder, TOOL, &a, &connection, &facts, &counts);
        let took = began.elapsed().as_secs_f64();
        let reply = answer.unwrap().structured_content.unwrap();
        let rows = reply["across_designs"].as_array().map_or(0, Vec::len);
        let late = reply["not_reached"].as_array().map_or(0, Vec::len);
        println!("TIME {label}: {took:.2} s, {rows} other designs entered, {late} not reached");
        reply
    };
    // Six of the everyday size: the hub, and five in a row behind it.
    let large = || {
        let (stamp, doc, _, _) = scaled_design::document_linked_as_the_everyday(9_500);
        (stamp, doc)
    };
    let (stamp, mut doc) = large();
    let links = doc["edges"].as_array().unwrap();
    let satisfied = links
        .iter()
        .find(|e| e["edge_type"] == "SATISFIES")
        .unwrap();
    let seed = satisfied["to_id"].as_str().unwrap().to_string();
    let mut exports = serde_json::Map::new();
    doc["graph_id"] = json!(id(0));
    exports.insert(id(0), doc.clone());
    for n in 1..6 {
        let mut next = large().1;
        next["graph_id"] = json!(id(n));
        refers(&mut next, &seed, &id(n - 1), &seed);
        exports.insert(id(n), next);
    }
    let folder = Folder::of(&program, &Value::Object(exports), &stamp);
    let row: Vec<String> = (1..6).map(id).collect();
    let on_the_hub = json!({"seed_ids": [seed], "member": HUB});
    timed("the hub alone, first", &folder, &[], on_the_hub.clone());
    timed("the hub alone, again", &folder, &[], on_the_hub.clone());
    let whole = timed(
        "over five more in a row, first",
        &folder,
        &row,
        on_the_hub.clone(),
    );
    assert_eq!(whole["across_designs"].as_array().unwrap().len(), 5);
    timed("over five more in a row, again", &folder, &row, on_the_hub);
    timed(
        "from every one of the six",
        &folder,
        &row,
        json!({"seed_ids": [seed]}),
    );
    // The hub as before, and sixty small members, each with references to a record it does not reach.
    let mut exports = serde_json::Map::from_iter([(id(0), doc)]);
    for n in 1..61 {
        let (_, mut small, _) = scaled_design::document(300);
        small["graph_id"] = json!(id(n));
        let from = small["nodes"].as_array().unwrap().iter();
        let from = from.filter(|r| r["node_type"] == "Requirement");
        let from: Vec<String> = from
            .map(|r| r["node_id"].as_str().unwrap().to_string())
            .collect();
        for (i, from) in from.iter().take(20).enumerate() {
            refers(&mut small, from, HUB, &format!("req:not-reached-{i}"));
        }
        exports.insert(id(n), small);
    }
    let folder = Folder::of(&program, &Value::Object(exports), &stamp);
    let sixty: Vec<String> = (1..61).map(id).collect();
    let a = json!({"seed_ids": [seed], "member": HUB});
    timed(
        "the hub of sixty small ones, alone",
        &folder,
        &[],
        a.clone(),
    );
    timed(
        "the hub of sixty small ones, the walk entering none",
        &folder,
        &sixty,
        a,
    );
}
