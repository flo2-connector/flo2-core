//! Four faults reflow2 0.105.0 has and flo2-core stopped copying on 2026-12-23, after it was accepted, and the
//! descriptions that said what flo2-core does not do (the owner's word; interface 10, section 8). The comparisons with
//! reflow2's recorded replies read each as one narrow named difference (`shared/as_here.rs`, `shared/added.json`,
//! `shared/said_otherwise.json`, the edits of `list.rs`). Here it is shown on recorded answers, none of which is changed,
//! that each can still fail: an answer of reflow2's own, one that says more than was decided, and one that differs in
//! anything else beside it.
//!
//! What each does is held elsewhere: `crates/host/tests/the_principles.rs`, `exchange_handlers.rs`, and
//! `crates/exchange/tests/interface_11.rs`.

use serde_json::{Value, json};

#[path = "shared/as_here.rs"]
#[allow(dead_code)]
mod as_here;
use as_here::{Answer, AsHere, SoFar};

#[path = "shared/captures.rs"]
#[allow(dead_code)]
mod captures;

/// What the comparison finds of `ours` beside reflow2's recorded answer.
fn found(here: &mut AsHere, call: &Value, theirs: &Answer, ours: &Answer) -> Vec<String> {
    let nowhere = ("no capture", "no design", "no label");
    here.differences(nowhere, call, theirs, ours, &mut SoFar::default())
}

/// How many values reflow2's reply to an import says it changed or removed.
fn replaced(reply: &Value) -> u64 {
    let of = |name: &str| -> u64 {
        let by_name = reply[name].as_object().into_iter().flatten();
        by_name.filter_map(|(_, n)| n.as_u64()).sum()
    };
    of("properties_changed") + of("properties_removed")
}

#[test]
fn what_an_import_kept_is_read_only_where_reflow2_says_it_replaced_something() {
    let mut here = AsHere::new();
    let (mut kept, mut nothing) = (0, 0);
    for design in captures::all() {
        for call in &design.calls {
            if call.call["tool"] != "import_graph" {
                continue;
            }
            let theirs = Answer::captured(&call.call);
            let Answer::Reply { data, .. } = &theirs else {
                continue;
            };
            assert!(
                data.get("prior_state_preserved").is_none(),
                "{}",
                call.label
            );
            let with = |field: Option<Value>| {
                let mut ours = data.clone();
                as_here::each_text(&mut ours, &|text| here.words(text));
                if let Some(field) = field {
                    ours["prior_state_preserved"] = field;
                }
                Answer::Reply {
                    data: ours,
                    notes: Value::Null,
                }
            };
            let row = json!({"node_id": "req:a", "preserved_in": ["snap:epoch:preserved-on-write:req:a"]});
            let said = json!({"count": 1, "nodes": [row], "note": "Kept."});
            let more = replaced(data) + 1;
            let (named, unnamed) = (with(Some(said.clone())), with(None));
            let wrong = [
                json!({"count": 0, "nodes": [], "note": "Kept."}),
                json!({"count": more, "nodes": [row], "note": "Kept."}),
                json!({"count": 1, "nodes": [{"node_id": "req:a", "preserved_in": []}], "note": "Kept."}),
                json!({"count": 1, "nodes": [], "note": "Kept."}),
            ]
            .map(|field| with(Some(field)));
            let at = &call.label;
            if replaced(data) == 0 {
                assert_eq!(
                    found(&mut here, &call.call, &theirs, &unnamed),
                    Vec::<String>::new(),
                    "{at}"
                );
                assert_eq!(
                    found(&mut here, &call.call, &theirs, &named).len(),
                    1,
                    "{at}"
                );
                nothing += 1;
                continue;
            }
            assert_eq!(
                found(&mut here, &call.call, &theirs, &named),
                Vec::<String>::new(),
                "{at}"
            );
            assert_eq!(
                found(&mut here, &call.call, &theirs, &unnamed).len(),
                1,
                "{at}: kept nothing"
            );
            for wrong in &wrong {
                assert_eq!(
                    found(&mut here, &call.call, &theirs, wrong).len(),
                    1,
                    "{at}: {wrong:?}"
                );
            }
            // The field named, and another beside it that no difference names.
            let Answer::Reply {
                data: mut other,
                notes,
            } = named
            else {
                unreachable!()
            };
            other["nodes_written"] = json!(9_999);
            let other = Answer::Reply { data: other, notes };
            assert_eq!(
                found(&mut here, &call.call, &theirs, &other).len(),
                1,
                "{at}: another count"
            );
            kept += 1;
        }
    }
    println!("imports that replaced something: {kept}, that did not: {nothing}");
    assert!(kept >= 2 && nothing > 20, "{kept}, {nothing}");
    assert!(here.met["what an import replaced is kept"] >= kept);
}

/// An export after an import that replaced something holds the snapshots the import named, and the epoch they are pinned
/// to: those are taken off, and nothing else is. One that is not there is a difference, and so is a record more.
#[test]
fn an_export_is_read_without_what_the_import_before_it_kept_and_without_nothing_else() {
    let mut here = AsHere::new();
    let snap = "snap:epoch:preserved-on-write:req:a";
    let reply = |data: Value| Answer::Reply {
        data,
        notes: Value::Null,
    };
    let node = |id: &str| json!({"node_id": id, "node_type": "Requirement", "properties": {}});
    let edge = |from: &str, to: &str| json!({"edge_type": "X", "from_id": from, "to_id": to, "properties": {}});
    let imported = json!({"nodes_written": 1, "properties_changed": {"Requirement.statement": 1}});
    let mut ours = imported.clone();
    ours["prior_state_preserved"] = json!({"count": 1, "note": "Kept.",
        "nodes": [{"node_id": "req:a", "preserved_in": [snap]}]});
    let at = ("no capture", "no design", "no label");
    let import = json!({"tool": "import_graph", "args": {}});
    let export = json!({"tool": "export_graph", "args": {}});
    let theirs = reply(json!({"nodes": [node("req:a")], "edges": []}));
    let epoch = "epoch:preserved-on-write";
    let kept = [edge("req:a", snap), edge(snap, epoch)];
    for (nodes, edges, differs) in [
        (vec!["req:a", snap, epoch], kept.to_vec(), 0),
        (vec!["req:a"], vec![], 1),
        (vec!["req:a", snap, epoch, "req:b"], kept.to_vec(), 1),
        (
            vec!["req:a", snap, epoch],
            [&kept[..], &[edge("req:a", "req:c")]].concat(),
            1,
        ),
    ] {
        let mut so_far = SoFar::default();
        let first = here.differences(
            at,
            &import,
            &reply(imported.clone()),
            &reply(ours.clone()),
            &mut so_far,
        );
        assert_eq!(first, Vec::<String>::new());
        let nodes: Vec<Value> = nodes.into_iter().map(node).collect();
        let ours = reply(json!({"nodes": nodes, "edges": edges}));
        let found = here.differences(at, &export, &theirs, &ours, &mut so_far);
        assert_eq!(found.len(), differs, "{found:?}");
    }
    // With no import before it, the same export is a difference.
    let nodes: Vec<Value> = ["req:a", snap, epoch].into_iter().map(node).collect();
    let ours = reply(json!({"nodes": nodes, "edges": kept}));
    assert_eq!(found(&mut here, &export, &theirs, &ours).len(), 1);
}

/// The one recorded import whose document holds hidden characters: which kinds, how many and in which fields are
/// reflow2's, and the note says what was done with them. reflow2's own note is a difference, and so is another count.
#[test]
fn the_hidden_characters_of_an_import_are_counted_as_reflow2_counts_them() {
    let mut here = AsHere::new();
    let mut met = 0;
    for design in captures::all() {
        for call in &design.calls {
            let theirs = Answer::captured(&call.call);
            let Answer::Reply { data, notes } = &theirs else {
                continue;
            };
            if call.call["tool"] != "import_graph" || data["hidden_characters"].is_null() {
                continue;
            }
            let with = |change: &dyn Fn(&mut Value)| {
                let mut ours = data.clone();
                as_here::each_text(&mut ours, &|text| here.words(text));
                change(&mut ours["hidden_characters"]);
                Answer::Reply {
                    data: ours,
                    notes: notes.clone(),
                }
            };
            let note = data["hidden_characters"]["note"].clone();
            let same = with(&|_| {});
            let otherwise = [
                with(&|hidden| hidden["note"] = note.clone()),
                with(&|hidden| hidden["found"]["bidi_control"] = json!(7)),
                with(&|hidden| hidden["fields"] = json!(["node req:other.name"])),
            ];
            let Answer::Reply { data: said, .. } = &same else {
                unreachable!()
            };
            let said = said["hidden_characters"]["note"].as_str().unwrap();
            assert!(
                said.starts_with("Hidden characters were removed before this was stored: "),
                "{said}"
            );
            assert_eq!(
                found(&mut here, &call.call, &theirs, &same),
                Vec::<String>::new()
            );
            for otherwise in &otherwise {
                assert_eq!(
                    found(&mut here, &call.call, &theirs, otherwise).len(),
                    1,
                    "{otherwise:?}"
                );
            }
            met += 1;
        }
    }
    assert_eq!(met, 1);
}

/// The words of a finding, of an import's note and of the descriptions, each reflow2's sentence and flo2-core's: the
/// one is read as the other, and reflow2's own, or flo2-core's with one word more, is not.
#[test]
fn a_sentence_said_otherwise_is_read_as_that_and_as_nothing_else() {
    let mut here = AsHere::new();
    let call = json!({"tool": "graph_report", "args": {}});
    let refused = |words: &str| Answer::Refused {
        words: words.into(),
        code: Some(Value::Null),
    };
    let sentences = [
        (
            "release, change, provenance and epoch links do not count",
            "provenance, author and epoch",
        ),
        (
            "restore them from your last export, then import with `merge: true`",
            "`prior_state_preserved` tells of",
        ),
        (
            "Omitted: measured by the server under the project root (basis `measured`); supplied: recorded as `asserted`.",
            "flo2-core measures no file",
        ),
        (
            "it has (default 20,000, or the server's REFLOW2_LOOP_STATUS_BUDGET_MS).",
            "it has (default 20,000).",
        ),
        ("OMIT IT when the file is under the project root", ""),
    ];
    for (theirs, ours_holds) in sentences {
        let theirs = refused(theirs);
        let Answer::Refused { words, .. } = &theirs else {
            unreachable!()
        };
        let ours = here.words(words);
        if ours_holds.is_empty() {
            // A part of a sentence that is edited whole: it is reflow2's until the whole of it is met.
            assert_eq!(&ours, words);
            continue;
        }
        assert!(ours.contains(ours_holds), "{ours}");
        assert_eq!(
            found(&mut here, &call, &theirs, &refused(&ours)),
            Vec::<String>::new()
        );
        assert_eq!(
            found(&mut here, &call, &theirs, &theirs.clone()).len(),
            1,
            "{words}"
        );
        assert_eq!(
            found(
                &mut here,
                &call,
                &theirs,
                &refused(&format!("{ours} More."))
            )
            .len(),
            1
        );
    }
}

/// The argument `rationale` is on the list of what `snapshot_before_change` takes, at its place, and on no other tool's.
#[test]
fn the_reason_before_a_change_is_one_argument_of_one_tool() {
    let mut here = AsHere::new();
    let call = json!({"tool": "snapshot_before_change", "args": {}});
    let refusal = |tool: &str, takes: &str| Answer::Refused {
        words: format!(
            "`{tool}` was refused before it ran: 1 problem\n  · `why` is not a parameter of this tool; it takes {takes}."
        ),
        code: Some(Value::Null),
    };
    let theirs = refusal("snapshot_before_change", "`name`, `repair`");
    let with_it = refusal(
        "snapshot_before_change",
        "`as_read`, `name`, `rationale`, `repair`, `working_on`",
    );
    assert_eq!(
        found(&mut here, &call, &theirs, &with_it),
        Vec::<String>::new()
    );
    for takes in [
        "`as_read`, `name`, `repair`, `working_on`",
        "`name`, `rationale`, `repair`, `working_on`",
        "`as_read`, `name`, `rationale`, `reason`, `repair`, `working_on`",
    ] {
        let otherwise = refusal("snapshot_before_change", takes);
        assert_eq!(
            found(&mut here, &call, &theirs, &otherwise).len(),
            1,
            "{takes}"
        );
    }
    let theirs = refusal("add_finding", "`name`, `repair`");
    let with_it = refusal("add_finding", "`name`, `rationale`, `repair`");
    assert_eq!(found(&mut here, &call, &theirs, &with_it).len(), 1);
}

/// No description says that a tool measures a file, or reads a setting of the server's: flo2-core does neither, so the
/// caller would leave out what nothing then records. The words the four tools say in place of reflow2's name what to do.
#[test]
fn no_description_says_a_file_is_measured_or_a_setting_is_read() {
    for entry in tools::list::captured() {
        let listed = serde_json::to_string(&entry.as_served()).unwrap();
        for claim in [
            "the server measures",
            "measured by the server",
            "it is measured",
            "is measured where",
            "OMIT IT when the file",
            "OMIT `checksum`",
            "REFLOW2_",
            "FLO2_CORE_",
        ] {
            assert!(!listed.contains(claim), "{}: {claim:?}", entry.name);
        }
    }
    let of = |tool: &str| {
        serde_json::to_string(&tools::list::captured_entry(tool).unwrap().as_served()).unwrap()
    };
    for tool in [
        "add_change_event",
        "link_artifact",
        "set_artifact_checksums",
    ] {
        let listed = of(tool);
        assert!(
            listed.contains("worked out by you") && listed.contains("flo2-core measures no"),
            "{tool}"
        );
    }
    assert!(
        of("reconcile_artifacts").contains("flo2-core measures no file itself: your observations")
    );
}

/// Of 2026-12-29: a file behind the design makes `clean` false. It is taken off only where nothing else of flo2-core's
/// made it so, and only from that one member.
#[test]
fn a_file_behind_the_design_is_taken_off_only_where_it_alone_made_it_unclean() {
    let read = |tool, mut ours: Value, theirs: Value| {
        let taken = as_here::the_file_is_behind(tool, &mut ours, &theirs);
        (taken, ours)
    };
    let behind = json!({"standing": "behind", "reads_clean": false});
    let clean = json!({"clean": true});

    let ours = json!({"clean": false, "exported_file": behind});
    let (taken, read_as) = read("loop_status", ours, clean.clone());
    assert_eq!((taken, &read_as["clean"]), (true, &json!(true)));

    let current = json!({"clean": false, "exported_file": {"standing": "current"}});
    let two =
        json!({"clean": false, "exported_file": behind, "unanswered": {"reads_clean": false}});
    let not_said = json!({"clean": true, "exported_file": behind});
    for ours in [current, two, not_said] {
        assert_eq!(
            read("loop_status", ours.clone(), clean.clone()),
            (false, ours)
        );
    }

    let line = "loop owes: 1 gap(s) never asked, an exported file that is behind the design — run loop_status";
    let (taken, read_as) = read("open_questions", json!({"loop_hint": line}), json!({}));
    assert!(taken);
    assert_eq!(
        read_as["loop_hint"],
        "loop owes: 1 gap(s) never asked — run loop_status"
    );
    let more = line.replace("design —", "design and more —");
    let (_, read_as) = read("open_questions", json!({"loop_hint": more}), json!({}));
    assert_ne!(
        read_as["loop_hint"],
        "loop owes: 1 gap(s) never asked — run loop_status"
    );
}
