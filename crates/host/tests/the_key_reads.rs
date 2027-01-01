//! The key reads (build 8 of 8, step 9; docs/checks.md, section 6): the questions a design must always answer, named in
//! one place, `tools/key-reads/reads.json`, with why each is there.
//!
//! Held here: every reading tool is on the list or left out with why; the made-up design they are asked on holds a record
//! of every type and a link of every type, and the answers show each; reflow2 0.105.0 was asked every one of them
//! (`crates/tools/tests/captured/key_reads.json`, whose answers `the_acceptance_pass.rs` holds flo2-core to); and a
//! design answers them the same after it is carried: in a copy made on SIGUSR1 while writes go on and restored, in a
//! file exported and imported, and when the program is started again.
//!
//! The asking and the comparing are done by the script an operator runs, `tools/key-reads/key_reads.py`, so it is what
//! is tried here. It needs `python3`. Every wait has an end, and every program started is ended with its test.

#![cfg(all(unix, feature = "rocksdb"))]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;
use a_client::{AtAddress, Folder, GATEWAY, Hosted, RunFolder, Session, make};

#[path = "../../tools/tests/shared/captures.rs"]
#[allow(dead_code)]
mod captures;
use captures::{Captured, all};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The one list.
fn the_list() -> Value {
    read_json(&repository().join("tools/key-reads/reads.json"))
}

/// What reflow2 0.105.0 was asked, on the made-up design that holds one of everything.
fn of_reflow2() -> Captured {
    let mut designs = all().into_iter().filter(|d| d.capture == "key_reads");
    let design = designs.next().expect("the capture of the key reads");
    assert!(designs.next().is_none(), "one design");
    design
}

fn texts(v: &Value, name: &str) -> Vec<String> {
    let rows = v.as_array().expect("a list").iter();
    rows.map(|row| row[name].as_str().unwrap_or_default().to_string())
        .collect()
}

/// The script, run with `args`: how it ended, and what it printed. It has two minutes.
fn script(args: &[&str]) -> (i32, String) {
    let mut child = Command::new("python3")
        .arg("-I")
        .arg(repository().join("tools/key-reads/key_reads.py"))
        .args(args)
        .env("FLO2_CORE_HOLDER_IDLE", "1")
        .env("XDG_RUNTIME_DIR", RunFolder::path())
        .env("HOSTNAME", "box-a")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("python3 runs the script");
    let mut printed = child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut said = String::new();
        std::io::Read::read_to_string(&mut printed, &mut said).map(|_| said)
    });
    let end = Instant::now() + Duration::from_secs(120);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() > end {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the script did not end: {args:?}");
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let said = reader.join().unwrap().expect("what it printed");
    (status.code().unwrap_or(-1), said)
}

const PROGRAM: [&str; 2] = ["--program", env!("CARGO_BIN_EXE_flo2-core")];

/// Ask `design` the key reads, or the calls of an earlier file of answers, into `to`.
fn ask(design: &str, to: &Path, like: Option<&Path>) {
    let to = to.to_str().unwrap();
    let mut args = vec!["ask", design, "--to", to];
    args.extend(PROGRAM);
    if let Some(like) = like {
        args.extend(["--as", like.to_str().unwrap()]);
    }
    let (status, said) = script(&args);
    assert_eq!(status, 0, "{said}");
    assert!(said.contains(" 0 of them refusals"), "{said}");
}

/// The verdict on two sets of answers: how it ended, what it printed, and what it named as rightly otherwise.
fn compared(before: &Path, after: &str, way: &str) -> (i32, String, BTreeSet<String>) {
    let mut args = vec!["compare", before.to_str().unwrap(), after, "--carried", way];
    args.extend(PROGRAM);
    let (status, said) = script(&args);
    let named = said.lines().filter_map(|line| {
        let (name, _) = line
            .strip_prefix("  rightly otherwise: ")?
            .split_once(": ")?;
        Some(name.to_string())
    });
    let named = named.collect();
    (status, said, named)
}

/// The first export in a file of answers, which carries the times.
fn export_in(answers: &Path) -> Value {
    let mut answers = read_json(answers);
    let mut answers = answers["answers"].as_array_mut().unwrap().iter_mut();
    let export = answers.find(|one| one["tool"] == "export_graph");
    export.expect("an export")["reply"].take()
}

/// The names of what is rightly otherwise `way`, by the list, but for the ones in `but`.
fn rightly(way: &str, but: &[&str]) -> BTreeSet<String> {
    let list = the_list();
    let rows = list["rightly_otherwise"].as_array().unwrap().iter();
    let rows = rows.filter(|row| row["carried"].as_array().unwrap().contains(&json!(way)));
    let names = rows.map(|row| row["name"].as_str().unwrap().to_string());
    names.filter(|name| !but.contains(&name.as_str())).collect()
}

/// What may be the same by chance: a clock.
const THE_CLOCK: &str = "how long an answer took";

/// What may be the same: the text index drops what was reworded or deleted by itself, once it has made so many commits,
/// and how many it makes for the same writes is a matter of time.
const THE_SCORES: &str = "the scores, and the order they put the hits in";

#[test]
fn every_reading_tool_is_asked_or_left_out_with_why() {
    let list = the_list();
    let names = texts(&list["reads"], "name");
    assert!((10..=30).contains(&names.len()), "{} reads", names.len());
    assert_eq!(
        names.iter().collect::<BTreeSet<_>>().len(),
        names.len(),
        "each read is named once"
    );
    for row in list["reads"].as_array().unwrap() {
        for what in ["shows", "why"] {
            assert!(row[what].as_str().is_some_and(|t| !t.is_empty()), "{row}");
        }
    }
    let asked: BTreeSet<String> = texts(&list["reads"], "tool").into_iter().collect();
    let left_out: BTreeSet<String> = texts(&list["left_out"], "tool").into_iter().collect();
    for row in list["left_out"].as_array().unwrap() {
        assert!(row["why"].as_str().is_some_and(|t| !t.is_empty()), "{row}");
    }
    let tools = read_json(&repository().join("crates/tools/list.json"));
    let tools = tools["tools"].as_array().unwrap().iter();
    let mut reading: BTreeSet<String> = tools
        .filter(|tool| tool["annotations"]["readOnlyHint"] == json!(true))
        .map(|tool| tool["name"].as_str().unwrap().into())
        .collect();
    // It is marked as one that writes because it takes a new name; asked with nothing, it only reads.
    reading.insert("design_identity".into());
    let both: BTreeSet<String> = asked.union(&left_out).cloned().collect();
    assert_eq!(both, reading, "asked or left out, and the reading tools");
    assert_eq!(asked.intersection(&left_out).count(), 0);
}

#[test]
fn reflow2_was_asked_every_key_read() {
    let folder = Folder::new("kr-calls");
    let design = of_reflow2();
    let export = folder.0.join("in.json");
    std::fs::write(&export, design.export.as_ref().unwrap().to_string()).unwrap();
    let (status, said) = script(&["calls", export.to_str().unwrap()]);
    assert_eq!(status, 0, "{said}");
    let list = the_list();
    let alone: BTreeSet<String> = list["reads"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|read| read["flo2_core_alone"].is_string())
        .map(|read| read["name"].as_str().unwrap().into())
        .collect();
    let calls: Vec<Value> = serde_json::from_str(&said).unwrap();
    let mut made: BTreeMap<String, usize> = BTreeMap::new();
    for call in &calls {
        *made
            .entry(call["read"].as_str().unwrap().into())
            .or_default() += 1;
    }
    let named = texts(&list["reads"], "name");
    let never: Vec<&String> = named.iter().filter(|n| !made.contains_key(*n)).collect();
    assert!(
        never.is_empty(),
        "reads the made-up design gives nothing to ask: {never:?}"
    );
    let ours: Vec<(&Value, &Value)> = calls
        .iter()
        .filter(|call| !alone.contains(call["read"].as_str().unwrap()))
        .map(|call| (&call["tool"], &call["args"]))
        .collect();
    let theirs: Vec<(&Value, &Value)> = design
        .calls
        .iter()
        .map(|call| (&call.call["tool"], &call.call["args"]))
        .collect();
    assert_eq!(
        ours, theirs,
        "the calls of the list and the ones reflow2 was asked: run tools/reflow2-tests/the_key_reads.py again"
    );
}

#[test]
fn the_design_they_are_asked_on_holds_one_of_everything_and_the_answers_show_it() {
    let folder = Folder::new("kr-types");
    let mut session = Session::start(&folder.0, &["--graph-path", "graph"]);
    let schema = session.call(
        "describe_schema",
        &json!({"budget_chars": 10_000_000}),
        None,
    );
    session.stop();
    let schema = &schema["result"]["structuredContent"];
    let set = |of: Vec<String>| of.into_iter().collect::<BTreeSet<_>>();
    let mut records = set(texts(&schema["node_types"], "node_type"));
    // The design is reflow2's, which has no risk: that type came with the schema's second version.
    assert!(records.remove("Risk"));
    let links = set(texts(&schema["edge_types"], "edge_type"));
    assert_eq!((records.len(), links.len()), (28, 71));
    let design = of_reflow2();
    let export = design.export.as_ref().unwrap();
    assert_eq!(set(texts(&export["nodes"], "node_type")), records);
    assert_eq!(set(texts(&export["edges"], "edge_type")), links);
    let (mut listed, mut read) = (BTreeSet::new(), BTreeSet::new());
    let mut ends: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for call in &design.calls {
        let data = &call.call["result"]["structuredContent"];
        match call.call["tool"].as_str().unwrap() {
            "scan_nodes" => listed.extend(texts(&data["items"], "node_type")),
            "get_node" => {
                read.insert(data["node"]["node_type"].as_str().unwrap().to_string());
                for link in data["edges"]["items"].as_array().unwrap() {
                    let kind = link["edge_type"].as_str().unwrap().to_string();
                    let way = link["direction"].as_str().unwrap().to_string();
                    ends.entry(kind).or_default().insert(way);
                }
            }
            _ => {}
        }
    }
    assert_eq!((&listed, &read), (&records, &records), "listed, and read");
    assert_eq!(ends.keys().cloned().collect::<BTreeSet<_>>(), links);
    let one_way: Vec<_> = ends.iter().filter(|(_, ways)| ways.len() < 2).collect();
    assert!(one_way.is_empty(), "read from one end only: {one_way:?}");
}

/// How many kinds of write there are.
const WRITES: usize = 5;

/// The `n`th write to the design while it is asked: a record made; the words of a requirement changed, which is then
/// waited on; a link drawn; a check run again, which answers for those words; the record deleted, with its link.
fn write(n: usize) -> (&'static str, Value) {
    let round = n / WRITES;
    let actor = format!("act:boat-{round}");
    match n % WRITES {
        0 => (
            "create_nodes",
            json!({"nodes": [{"node_type": "Actor", "id": actor, "props": {"name": format!("Boat {round}")}}]}),
        ),
        1 => (
            "add_requirement",
            json!({"id": "req:far", "name": "The light carries nine miles",
                   "statement": format!("The beam reaches {} sea miles.", round + 10)}),
        ),
        2 => (
            "create_edge",
            json!({"edge_type": "INTERACTS_WITH", "from_id": actor, "to_id": "cap:shine", "props": {}}),
        ),
        3 => (
            "set_verification_status",
            json!({"verification_id": "ver:night", "status": "passing", "findings": format!("Seen, {round}.")}),
        ),
        _ => ("delete_node", json!({"node_type": "Actor", "id": actor})),
    }
}

fn answered(answer: &Value) {
    let refused = answer.get("error").is_some() || answer["result"]["isError"] == json!(true);
    assert!(!refused, "{answer}");
}

/// A write on the hosted design as the gateway sends it, for the person who keeps the light.
fn written(session: &mut AtAddress, id: &str, n: usize) {
    let (tool, args) = write(n);
    let meta = json!({"reflow2/seat": "seat-1", "reflow2/readable_graph_ids": [id],
                      "reflow2/writes_for": "who:mira"});
    answered(&session.call(tool, &args, Some(&meta)));
}

const ID: &str = "00000000000010ee";

/// The captured design's document, under an id of the test's own.
fn document() -> Value {
    let mut document = of_reflow2().export.unwrap();
    document["graph_id"] = json!(ID);
    document
}

/// The set a copy was made in, whole.
fn the_set(copies: &Path) -> PathBuf {
    let sets: Vec<PathBuf> = std::fs::read_dir(copies)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(sets.len(), 1, "{sets:?}");
    assert!(sets[0].extension().is_none(), "{sets:?}");
    sets[0].clone()
}

fn copied(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let to = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copied(&entry.path(), &to);
        } else {
            std::fs::copy(entry.path(), to).unwrap();
        }
    }
}

#[test]
fn a_copy_made_while_writes_go_on_answers_as_the_design_did_and_so_does_the_design_started_again() {
    let folder = Folder::new("kr-copy");
    let (root, copies) = (folder.0.join("d"), folder.0.join("c"));
    make(&root, "light", &document());
    let hosted = Hosted::start_with(&root, Some(GATEWAY), |command| {
        command
            .arg("--checkpoint-dir")
            .arg(&copies)
            // The copy is held before it begins, so that writes are made between the signal and it.
            .env("FLO2_CORE_TEST_COPY_DELAY", format!("{ID}=1500"));
    });
    let mut session = hosted.open(ID);
    let answers = |n: usize| folder.0.join(format!("after-write-{n}.json"));
    // Before the signal, each kind of write: a record reworded and one deleted are still weighed by the text index, and
    // will not be by the one of the restored design.
    let before = WRITES - 1;
    (0..=before).for_each(|n| written(&mut session, ID, n));
    ask(&hosted.address(ID), &answers(before), None);
    hosted.signal(rustix::process::Signal::USR1);
    let whole = |line: &str| {
        line.starts_with("flo2-core: checkpointed the designs this server serves: set=")
    };
    let mut last = before;
    let mut made = false;
    let end = Instant::now() + a_client::LIMIT;
    // Each write is one commit, and the design is asked after each, so the answers of whichever the copy holds are kept.
    loop {
        last += 1;
        written(&mut session, ID, last);
        ask(&hosted.address(ID), &answers(last), None);
        if made {
            break;
        }
        made = hosted.has_said(whole);
        assert!(made || Instant::now() < end, "no copy was made");
    }
    drop(session);
    hosted.stop();

    // Restored as detailed design 13 says: the store and the identity file, in a new folder's `.reflow2`. The folder has
    // another name, and the design keeps its own.
    let set = the_set(&copies);
    let result = read_json(&set.join("result.json"));
    assert_eq!(
        (&result["copied"], &result["failed"]),
        (&json!(1), &json!(0))
    );
    let restored = folder.0.join("r");
    copied(&set.join("light"), &restored.join("again/.reflow2"));
    let hosted = Hosted::start(&restored, Some(GATEWAY));
    let address = hosted.address(ID);
    let found = folder.0.join("restored.json");
    ask(&address, &found, None);
    let hash = |answers: &Path| export_in(answers)["content_hash"].clone();
    let held = hash(&found);
    let at = (before..=last).find(|n| hash(&answers(*n)) == held);
    let at = at.expect("the copy holds one of the commits made");
    assert!(at < last, "writes went on after the copy: {at} of {last}");
    let (status, said, named) = compared(&answers(at), &address, "copy");
    println!("the copy holds write {at} of {last}\n{said}");
    assert_eq!(status, 0, "{said}");
    let (all, sure) = (
        rightly("copy", &[]),
        rightly("copy", &[THE_CLOCK, THE_SCORES]),
    );
    assert!(
        named.is_superset(&sure) && named.is_subset(&all),
        "met: {named:?}, listed: {all:?}"
    );
    hosted.stop();

    // The design itself, by a second start of the program.
    let hosted = Hosted::start(&root, Some(GATEWAY));
    let (status, said, named) = compared(&answers(last), &hosted.address(ID), "start");
    println!("the second start\n{said}");
    assert_eq!(status, 0, "{said}");
    assert!(named.is_subset(&rightly("start", &[])), "{named:?}");
    hosted.stop();
}

/// The design made on a person's own machine and written to, with the answers it then gives.
fn on_ones_own_machine(folder: &Path) -> (PathBuf, PathBuf) {
    make(folder, "light", &document());
    let store = folder.join("light/.reflow2/graph");
    let mut session = Session::start(folder, &["--graph-path", store.to_str().unwrap()]);
    for n in 0..WRITES {
        let (tool, args) = write(n);
        answered(&session.call(tool, &args, None));
    }
    session.stop();
    let before = folder.join("before.json");
    ask(store.to_str().unwrap(), &before, None);
    (store, before)
}

/// The export in a file of answers: the one with every time a record holds, or the one without.
fn exported(store: &Path, args: &Value) -> Value {
    let done = Command::new(env!("CARGO_BIN_EXE_flo2-core"))
        .arg("--graph-path")
        .arg(store)
        .args(["--call", "export_graph", "--args", &args.to_string()])
        .env("FLO2_CORE_HOLDER_IDLE", "1")
        .env("XDG_RUNTIME_DIR", RunFolder::path())
        .stdin(Stdio::null())
        .output()
        .expect("the program starts");
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    serde_json::from_slice(&done.stdout).unwrap()
}

#[test]
fn a_design_exported_and_imported_answers_as_it_did_but_for_what_the_file_does_not_hold() {
    let folder = Folder::new("kr-import");
    let (store, before) = on_ones_own_machine(&folder.0);
    let times = json!({"stamps": true, "words_and_answer_stamps": true});
    for (way, name, args) in [
        ("import", "with", times),
        ("import-without-times", "without", json!({})),
    ] {
        let file = exported(&store, &args);
        let holds = |name: &str| file.to_string().contains(name);
        for time in [
            "server_created_at",
            "server_changed_at",
            "server_words_changed_at",
            "server_answered_at",
        ] {
            assert_eq!(holds(time), way == "import", "{way}: {time}");
        }
        make(&folder.0, name, &file);
        let after = folder.0.join(name).join(".reflow2/graph");
        let (status, said, named) = compared(&before, after.to_str().unwrap(), way);
        println!("{way}\n{said}");
        assert_eq!(status, 0, "{said}");
        // Exactly those, but for what chance decides: one that is met no longer is taken off the list.
        let (all, sure) = (rightly(way, &[]), rightly(way, &[THE_CLOCK, THE_SCORES]));
        assert!(
            named.is_superset(&sure) && named.is_subset(&all),
            "met: {named:?}, listed: {all:?}"
        );
    }
}

#[test]
fn a_store_served_by_a_second_start_answers_as_it_did() {
    let folder = Folder::new("kr-start");
    let (store, before) = on_ones_own_machine(&folder.0);
    let (status, said, named) = compared(&before, store.to_str().unwrap(), "start");
    println!("{said}");
    assert_eq!(status, 0, "{said}");
    assert!(named.is_subset(&rightly("start", &[])), "{named:?}");
}

/// A design carried with something lost: the file as `lose` leaves it, imported.
fn what_is_said_of(folder: &Path, before: &Path, name: &str, mut file: Value) -> String {
    let lost = file.as_object_mut().unwrap();
    lost.remove("content_hash");
    make(folder, name, &file);
    let after = folder.join(name).join(".reflow2/graph");
    let (status, said, _) = compared(before, after.to_str().unwrap(), "import");
    assert_eq!(status, 1, "{name}: {said}");
    said
}

#[test]
fn what_is_lost_on_the_way_is_said_and_what_a_design_says_is_not() {
    let folder = Folder::new("kr-lost");
    let (store, before) = on_ones_own_machine(&folder.0);
    let file = exported(
        &store,
        &json!({"stamps": true, "words_and_answer_stamps": true}),
    );
    let without = |list: &str, gone: &dyn Fn(&Value) -> bool| {
        let mut file = file.clone();
        let items = file[list].as_array_mut().unwrap();
        let before = items.len();
        items.retain(|item| !gone(item));
        assert_eq!(before - items.len(), 1, "one of {list}");
        file
    };
    let place = |id: &str| {
        let mut nodes = file["nodes"].as_array().unwrap().iter();
        nodes.position(|node| node["node_id"] == id).unwrap()
    };
    let changed = |id: &str, property: &str, value: Value| {
        let mut file = file.clone();
        let held = &mut file["nodes"][place(id)]["properties"][property];
        assert!(
            !held.is_null() && *held != value,
            "{id} holds another {property}"
        );
        *held = value;
        file
    };
    let said = |name: &str, file: Value| what_is_said_of(&folder.0, &before, name, file);

    // Nothing links to it but one link, which goes with it.
    let record = said(
        "record",
        without("nodes", &|node| node["node_id"] == "act:pilot"),
    );
    assert!(
        record.contains("the data is whole: NO: 1 records lost, 0 more, 0 otherwise; 1 links lost"),
        "{record}"
    );
    assert!(record.contains("the answers agree: NO: "), "{record}");
    for read in [
        "the whole design (",
        "the records of each type (",
        "a record with its links (",
        "what is found by its words (",
        "where it stands (",
    ] {
        assert!(
            record.contains(&format!("  otherwise: {read}")),
            "{read}: {record}"
        );
    }

    let link = said(
        "link",
        without("edges", &|edge| {
            edge["edge_type"] == "GOVERNED_BY" && edge["from_id"] == "cap:shine"
        }),
    );
    assert!(
        link.contains("the data is whole: NO: 1 links lost, 0 more, 0 otherwise"),
        "{link}"
    );
    assert!(
        link.contains("  otherwise: a record with its links ("),
        "{link}"
    );

    let time = said(
        "time",
        changed(
            "req:seen",
            "server_changed_at",
            json!("2026-03-05T06:07:08.000009Z"),
        ),
    );
    assert!(
        time.contains("the data is whole: NO: 0 records lost, 0 more, 1 otherwise"),
        "{time}"
    );
    assert!(time.contains("  otherwise: the whole design (export_graph): reply.content_hash, reply.nodes[].properties.server_changed_at"), "{time}");

    let words = said(
        "words",
        changed("dec:oil", "rationale", json!("Oil is cheap.")),
    );
    assert!(
        words.contains("reply.items[].properties.rationale"),
        "{words}"
    );

    // It prints names of reads and of fields, and nothing the design holds.
    let ids = file["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| node["node_id"].as_str().unwrap());
    for id in ids.chain([ID, "Oil is", "pilot"]) {
        for said in [&record, &link, &time, &words] {
            assert!(!said.contains(id), "{id}: {said}");
        }
    }
}
