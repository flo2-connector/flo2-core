//! A hub kept on a person's own machine is read whole (interface 8, section 3, "A design that pins others"; the first step
//! of the increment "a hub on one machine is read whole, linked and seen"): a made-up hub of 24 designs, more than reflow2
//! reads in one pass, pinned by their exports, every other one a folder of one file for each record, by paths written
//! from the hub's own folder. It is asked by the program's one-shot call alone, started in a folder that is not the hub's;
//! then its folder is copied to another place and the first is taken away, as on another machine, and asked again. The page of
//! a hub (the third step) is asked for in the same way, and read as the file it is.

#![cfg(feature = "rocksdb")]

use std::path::Path;

use serde_json::{Value, json};

#[path = "shared/a_client.rs"]
#[allow(dead_code)]
mod a_client;
use a_client::{Folder, Session, one_call};

const MEMBERS: usize = 24;

fn id(n: usize) -> String {
    format!("{:016x}", 0xb000 + n)
}

/// Where the export of member `n` is, from the hub's folder.
fn path(n: usize) -> String {
    match n % 2 {
        0 => format!("designs/m{n:02}/graph.json"),
        _ => format!("designs/m{n:02}"),
    }
}

/// The export of member `n` in the hub's folder: one file, or a folder of them.
fn write_member(hub: &Path, n: usize) {
    let folder = hub.join(format!("designs/m{n:02}"));
    let properties =
        json!({"name": format!("Valve {n}"), "statement": format!("Valve {n} opens.")});
    let record =
        json!({"node_type": "Requirement", "node_id": "req:opens", "properties": properties});
    if n.is_multiple_of(2) {
        std::fs::create_dir_all(&folder).unwrap();
        let document = json!({"graph_id": id(n), "nodes": [record], "edges": []});
        std::fs::write(folder.join("graph.json"), document.to_string()).unwrap();
    } else {
        std::fs::create_dir_all(folder.join("nodes/Requirement")).unwrap();
        let stamp = json!({"graph_id": id(n), "schema_version": 1});
        std::fs::write(folder.join("design.json"), stamp.to_string()).unwrap();
        let at = folder.join("nodes/Requirement/opens.json");
        std::fs::write(at, record.to_string()).unwrap();
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let there = to.join(entry.file_name());
        match entry.path() {
            folder if folder.is_dir() => copy(&folder, &there),
            file => drop(std::fs::copy(file, there).unwrap()),
        }
    }
}

/// The findings of this kind.
fn of_kind(report: &Value, kind: &str) -> usize {
    let findings = report["findings"].as_array().unwrap();
    findings.iter().filter(|f| f["kind"] == kind).count()
}

/// Every member reads as it was when it was pinned, a search is over all of them, and one is opened by its id.
fn is_read_whole(hub: &Path, from: &Path) {
    let store = hub.join(".flo2/graph");
    let ask = |tool: &str, args: Value| one_call(from, &store, tool, &args);
    let report = ask("upstream_status", json!({}));
    assert_eq!(of_kind(&report, "unchanged"), MEMBERS, "{report}");
    assert_eq!(report["watched"], MEMBERS);
    assert_eq!(report.get("not_read"), None, "{report}");
    let search = json!({"query": "valve", "tracked_designs": true, "limit": 50});
    let found = ask("search_design", search);
    let searched = found["designs_searched"].as_array().unwrap();
    assert_eq!(searched.len(), MEMBERS + 1, "{found}");
    assert_eq!(found["not_searched"], json!([]), "{found}");
    // A search of the hub's own design names each as one whose file is there.
    let own = ask(
        "search_design",
        json!({"query": "valve", "budget_chars": 60_000}),
    );
    let named = own["not_searched"].as_array().unwrap();
    let there = |pin: &&Value| {
        pin["why"]
            .as_str()
            .unwrap()
            .starts_with("pinned by its committed export at")
    };
    assert_eq!(named.iter().filter(there).count(), MEMBERS, "{own}");
    let last = ask(
        "get_node",
        json!({"id": "req:opens", "member": id(MEMBERS - 1)}),
    );
    assert_eq!(
        last["node"]["properties"]["statement"],
        format!("Valve {} opens.", MEMBERS - 1)
    );
}

#[test]
fn a_hub_of_more_than_sixteen_designs_is_read_whole_from_another_folder_and_after_it_is_copied() {
    let folder = Folder::new("a hub is read whole");
    let [hub, copied, elsewhere] = ["hub", "copied", "elsewhere"].map(|name| folder.0.join(name));
    std::fs::create_dir_all(&elsewhere).unwrap();
    for n in 0..MEMBERS {
        write_member(&hub, n);
    }
    let store = hub.join(".flo2/graph");
    let mut session = Session::start(&elsewhere, &["--graph-path", store.to_str().unwrap()]);
    let mut pin = |n: usize, at: &str| {
        let args = json!({"id": format!("dep:{n:02}"), "name": format!("member {n}"), "source": "kept beside the hub",
            "version": "v1", "graph_id": id(n), "design_export": at, "relation": ["part_of"]});
        let answer = session.call("external_dependency", &args, None);
        let reply = &answer["result"]["structuredContent"];
        assert_eq!(reply["node_id"], format!("dep:{n:02}"), "{answer}");
        assert_eq!(reply.get("export_baseline"), None, "{answer}");
    };
    for n in 0..MEMBERS {
        pin(n, &path(n));
    }
    session.stop();
    is_read_whole(&hub, &elsewhere);

    copy(&hub, &copied);
    std::fs::remove_dir_all(&hub).unwrap();
    is_read_whole(&copied, &elsewhere);
    is_read_whole(&copied, &copied);
}

/// A pin written from the root of the first machine's disk finds nothing on the second. It is not guessed at: the finding
/// names the path from the hub's own folder, and the pin put right with it holds the baseline it had.
#[test]
fn a_pin_by_a_path_of_the_first_machine_says_how_it_is_written_and_keeps_its_baseline() {
    let folder = Folder::new("a pin of the first machine");
    let [hub, copied] = ["hub", "copied"].map(|name| folder.0.join(name));
    write_member(&hub, 0);
    let whole = hub.join(path(0));
    let declared = json!({"id": "dep:00", "name": "member 0", "source": "kept beside the hub", "version": "v1",
        "graph_id": id(0), "design_export": whole, "relation": ["part_of"]});
    one_call(
        &folder.0,
        &hub.join(".flo2/graph"),
        "external_dependency",
        &declared,
    );
    copy(&hub, &copied);
    std::fs::remove_dir_all(&hub).unwrap();

    let ask =
        |tool: &str, args: Value| one_call(&folder.0, &copied.join(".flo2/graph"), tool, &args);
    let report = ask("upstream_status", json!({}));
    assert_eq!(of_kind(&report, "missing"), 1, "{report}");
    let detail = report["findings"][0]["detail"].as_str().unwrap();
    assert!(
        detail.contains(&format!("written as `{}`", path(0))),
        "{detail}"
    );
    let put_right =
        json!({"node_id": "dep:00", "field": "design_export", "old": whole, "new": path(0)});
    ask("replace_text", put_right);
    let report = ask("upstream_status", json!({}));
    assert_eq!(of_kind(&report, "unchanged"), 1, "{report}");
}

/// Reported from use as F-006 (2026-12-31): after each write in a member an agent carried the export's hash into the hub's pin
/// by hand, for the tool that takes it asked for the pin's whole text again, and nothing said the hash was that tool's.
/// The id alone takes it again, and a hash written by hand is refused by each writer that could, naming the call.
#[test]
fn a_pin_is_refreshed_by_its_id_and_its_hash_is_written_by_no_other_tool() {
    let folder = Folder::new("a pin is refreshed");
    let hub = folder.0.join("hub");
    write_member(&hub, 0);
    let store = hub.join(".flo2/graph");
    let ask = |tool: &str, args: Value| one_call(&folder.0, &store, tool, &args);
    let version = "v1, and all a person wrote of it".repeat(40);
    ask(
        "external_dependency",
        json!({"id": "dep:00", "name": "member 0", "source": "kept beside the hub", "version": version,
            "graph_id": id(0), "design_export": path(0), "relation": ["part_of"], "note": "Ann looks after it."}),
    );
    let stored = || ask("get_node", json!({"node_id": "dep:00"}))["node"]["properties"].clone();
    let before = stored();

    let record = json!({"node_type": "Requirement", "node_id": "req:shuts", "properties": {"name": "It shuts",
        "statement": "The valve shuts."}});
    let document = json!({"graph_id": id(0), "nodes": [record], "edges": []});
    std::fs::write(hub.join(path(0)), document.to_string()).unwrap();
    let moved = ask("upstream_status", json!({}));
    assert_eq!(of_kind(&moved, "moved"), 1, "{moved}");

    // By hand, through each writer that takes any property: refused, with the call that does it, and nothing moves.
    let mut session = Session::start(&folder.0, &["--graph-path", store.to_str().unwrap()]);
    let by_hand = json!({"design_export_hash": "sha256:made-up"});
    let node = json!({"node_type": "Resource", "id": "dep:00", "props": by_hand});
    let held = before["design_export_hash"].clone();
    for (tool, args) in [
        ("create_node", node.clone()),
        ("create_nodes", json!({"nodes": [node]})),
        (
            "replace_text",
            json!({"node_id": "dep:00", "field": "design_export_hash", "old": held, "new": "sha256:made-up"}),
        ),
    ] {
        let answer = session.call(tool, &args, None);
        let words = answer["error"]["message"].as_str().unwrap_or_default();
        assert!(
            words.contains("`external_dependency` with"),
            "{tool}: {words}"
        );
        assert!(words.contains("dep:00"), "{tool}: {words}");
    }
    session.stop();
    assert_eq!(stored(), before);

    // By its id: the hash is taken again and all else stands as it was written.
    ask(
        "external_dependency",
        json!({"id": "dep:00", "design_export_seen_at": "2026-12-31"}),
    );
    let report = ask("upstream_status", json!({}));
    assert_eq!(of_kind(&report, "unchanged"), 1, "{report}");
    let mut after = stored();
    assert_ne!(after["design_export_hash"], before["design_export_hash"]);
    assert_eq!(after["design_export_seen_at"], "2026-12-31");
    after["design_export_hash"] = before["design_export_hash"].clone();
    after
        .as_object_mut()
        .unwrap()
        .remove("design_export_seen_at");
    assert_eq!(after, before);
    // The whole record sent back as it was read is no change of the hash.
    ask(
        "create_node",
        json!({"node_type": "Resource", "id": "dep:00", "props": stored()}),
    );
}

/// The done test of "how the designs of a hub stand to one another is asked for together, on one machine" (interface 10,
/// section 11, `stands_to_others`), by the one-shot call alone, on a hub of four members: one whose place nobody said, one
/// that is the design of a part drawn in the hub, one with no export, and one that is no design.
#[test]
fn a_hub_says_who_has_no_place_and_which_part_a_design_is_until_it_is_answered() {
    let folder = Folder::new("how its designs stand");
    let hub = folder.0.join("hub");
    let [unplaced, a_part, no_export] = [0, 2, 4];
    write_member(&hub, unplaced);
    write_member(&hub, a_part);
    let ask = |tool: &str, args: Value| one_call(&folder.0, &hub.join(".flo2/graph"), tool, &args);
    let pin = |n: usize, more: Value| {
        let mut args = json!({"id": format!("dep:{n:02}"), "name": format!("member {n}"), "source": "beside the hub",
            "version": "v1", "graph_id": id(n)});
        args.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        ask("external_dependency", args);
    };
    ask(
        "add_component",
        json!({"id": "cmp:gate", "name": "The gate", "description": "It holds the water back."}),
    );
    pin(unplaced, json!({"design_export": path(unplaced)}));
    pin(
        a_part,
        json!({"design_export": path(a_part), "relation": ["part_of"]}),
    );
    pin(no_export, json!({"relation": ["uses"]}));
    let library = json!({"id": "dep:library", "name": "a library", "source": "somebody else's", "version": "1.0"});
    ask("external_dependency", library);

    let owed = ask("loop_status", json!({}));
    let field = &owed["stands_to_others"];
    let designs = |list: &str| -> Vec<String> {
        let rows = field[list].as_array().unwrap().iter();
        rows.map(|row| row["design"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(designs("not_placed"), [id(unplaced)], "{owed}");
    assert_eq!(designs("not_tied"), [id(a_part)], "{owed}");
    assert_eq!(designs("not_read"), [id(no_export)], "{owed}");
    assert!(!field.to_string().contains("library"), "{owed}");
    assert_eq!(owed["clean"], false);
    let lines = |status: &Value| {
        let next = status["next"].as_array().unwrap().iter();
        let of = |line: &&Value| {
            let line = line.as_str().unwrap();
            line.starts_with("NO PLACE") || line.starts_with("A PART WITH A DESIGN")
        };
        next.filter(of).count()
    };
    assert_eq!(lines(&owed), 2, "{owed}");
    // The member's own loop is told, from the hub, that it has no place.
    let member = ask("loop_status", json!({"member": id(unplaced)}));
    assert_eq!(member["stands_to_others"]["not_placed_count"], 1);

    // The person's answers: one belongs to nothing, and the other is the gate.
    let answer = json!({"gap_id": field["not_placed"][0]["answer_under"], "affected_ids": [id(unplaced)],
        "reason": "It stands by itself."});
    ask("acknowledge_gaps", json!({"gaps": [answer]}));
    let tie = json!({"edge_type": "CONTAINS", "from_type": "Component", "from_id": "cmp:gate",
        "to_type": "Resource", "to_id": "dep:02"});
    ask("create_edges", json!({"edges": [tie]}));
    let answered = ask("loop_status", json!({}));
    let field = answered["stands_to_others"].as_object().unwrap();
    let keys: Vec<&String> = field.keys().collect();
    assert_eq!(keys, ["how", "not_read", "not_read_count"], "{answered}");
    assert_eq!(lines(&answered), 0, "{answered}");
}

/// The done test of "a hub shows which of its designs are tied together, and by what" (interface 10, section 11,
/// `designs_tied`), by the one-shot call alone: a dam's record names a pull request of a farm, a record of the hub both, and
/// nobody said that the two belong together.
#[test]
fn a_hub_shows_which_of_its_designs_the_records_tie_together() {
    let folder = Folder::new("which designs are tied");
    let hub = folder.0.join("hub");
    let ask = |tool: &str, args: Value| one_call(&folder.0, &hub.join(".flo2/graph"), tool, &args);
    let (dam, farm, road) = (id(0), id(2), id(4));
    let members = [(&dam, "dam"), (&farm, "farm"), (&road, "road")];
    let member = |design: &str, called: &str, record: Value| {
        let at = hub.join("designs").join(called);
        std::fs::create_dir_all(&at).unwrap();
        let document = json!({"graph_id": design, "nodes": [record], "edges": []});
        std::fs::write(at.join("graph.json"), document.to_string()).unwrap();
    };
    let change = |id: &str, name: &str, says: &str| {
        let properties = json!({"name": name, "summary": says, "change_type": "refactor"});
        json!({"node_type": "ChangeEvent", "node_id": id, "properties": properties})
    };
    member(
        &dam,
        "dam",
        change(
            "chg:gate",
            "The new gate",
            "It goes in after valley/farm#7.",
        ),
    );
    member(
        &farm,
        "farm",
        change("chg:sluice", "The sluice", "It opens at dawn."),
    );
    member(
        &road,
        "road",
        change("chg:tar", "Tar", "No other is named."),
    );
    for (design, called) in members {
        ask(
            "external_dependency",
            json!({"id": format!("dep:{called}"), "name": format!("The {called}"), "version": "v1", "graph_id": design,
                "source": format!("https://github.com/valley/{called}"), "relation": ["uses"],
                "design_export": format!("designs/{called}/graph.json")}),
        );
    }
    let tied = |status: Value| status.get("designs_tied").cloned();
    let field = tied(ask("loop_status", json!({}))).expect("two are tied");
    assert_eq!(
        (&field["count"], &field["no_design_says_so"]),
        (&json!(1), &json!(1)),
        "{field}"
    );
    let row = &field["first"][0];
    assert_eq!(
        row["designs"],
        json!([{"design": dam, "name": "The dam"}, {"design": farm, "name": "The farm"}])
    );
    assert_eq!(
        row["first"],
        json!([{"id": format!("{dam}:chg:gate"), "name": "The new gate"}])
    );
    assert_eq!(row["pull_requests"]["first"], json!(["valley/farm#7"]));
    assert_eq!((&row["records"], &row["linked"]), (&json!(1), &json!(0)));

    // A record of the hub that names both ties them too, in the very next reply; and a member's own reply holds nothing.
    ask(
        "create_node",
        json!({"node_type": "ChangeEvent", "id": "chg:both", "props": {"name": "Both land together",
            "summary": "farm#7 and dam#2 land together.", "change_type": "refactor"}}),
    );
    let field = tied(ask("loop_status", json!({}))).expect("two are tied");
    assert_eq!(field["first"][0]["records"], 2, "{field}");
    assert_eq!(field["first"][0]["pull_requests"]["count"], 2, "{field}");
    assert_eq!(tied(ask("loop_status", json!({"member": dam}))), None);
}

/// The done test of the page of a hub (interface 10, section 11, "`graph_report`: the argument `page`"), by the one-shot call
/// alone, on a hub of four members: one whose place nobody said, one that is the design of a part drawn in the hub, one with
/// no export, and one that is no design. The same call makes it again.
#[test]
fn a_page_shows_a_hub_of_four_with_the_way_from_a_part_into_its_own_design() {
    let folder = Folder::new("the page of a hub");
    let hub = folder.0.join("hub");
    let [unplaced, a_part, no_export] = [0, 2, 4];
    write_member(&hub, unplaced);
    write_member(&hub, a_part);
    let ask = |tool: &str, args: Value| one_call(&folder.0, &hub.join(".flo2/graph"), tool, &args);
    ask(
        "add_component",
        json!({"id": "cmp:gate", "name": "The gate", "description": "It holds the water back."}),
    );
    for (n, more) in [
        (unplaced, json!({"design_export": path(unplaced)})),
        (
            a_part,
            json!({"design_export": path(a_part), "relation": ["part_of"]}),
        ),
        (no_export, json!({"relation": ["uses"]})),
    ] {
        let mut args = json!({"id": format!("dep:{n:02}"), "name": format!("member {n}"), "source": "beside the hub",
            "version": "v1", "graph_id": id(n)});
        let more = more.as_object().unwrap().clone();
        args.as_object_mut().unwrap().extend(more);
        ask("external_dependency", args);
    }
    let library = json!({"id": "dep:library", "name": "a library", "source": "somebody else's", "version": "1.0"});
    ask("external_dependency", library);
    let tie = json!({"edge_type": "CONTAINS", "from_type": "Component", "from_id": "cmp:gate",
        "to_type": "Resource", "to_id": "dep:02"});
    ask("create_edges", json!({"edges": [tie]}));
    ask(
        "add_decision",
        json!({"id": "dec:oak", "name": "Oak", "decision": "The gate is of oak.", "status": "proposed"}),
    );
    let rule = json!({"id": "con:oil", "name": "Oil", "statement": "Oil the gate every spring."});
    ask("add_constraint", rule);

    let call = json!({"page": {"path": "hub.html", "lists": ["decisions", "rules"]}});
    let reply = ask("graph_report", call.clone())["page"].take();
    // The path is read from the folder the program was started in.
    let page = std::fs::read_to_string(folder.0.join("hub.html")).unwrap();
    assert_eq!(reply["bytes"], page.len(), "{reply}");
    assert_eq!(reply["no_place"][0]["design"], id(unplaced), "{reply}");
    assert_eq!(reply["not_read"][0]["design"], id(no_export), "{reply}");
    let (_, rest) = page
        .split_once("<script type=\"application/json\" id=\"designs\">")
        .unwrap();
    let held: Value = serde_json::from_str(rest.split_once("</script>").unwrap().0).unwrap();
    let designs = held["designs"].as_array().unwrap();
    let of = |n: usize| designs.iter().find(|d| d["id"] == id(n)).unwrap();
    assert_eq!(designs.len(), 4, "{held}");
    assert_eq!(designs[0]["row"], 0);
    assert_eq!(of(a_part)["row"], 1);
    assert_eq!(of(unplaced)["row"], Value::Null);
    assert_eq!(of(no_export)["not_read"], true);
    assert_eq!(of(no_export)["name"], format!("member {no_export}"));
    let gate = &designs[0]["parts"][0];
    assert_eq!(gate["name"], "The gate");
    assert_eq!(gate["told_in"], json!([id(a_part)]));
    let names = designs[0]["names"].as_array().unwrap();
    let no_design = |pin: &&Value| pin["design"].is_null();
    assert_eq!(names.iter().filter(no_design).count(), 1);
    // What nobody accepted is not listed as decided.
    assert_eq!(designs[0]["decisions"], json!([]));
    assert_eq!(
        designs[0]["rules"][0]["words"],
        "Oil the gate every spring."
    );

    let again = ask("graph_report", call)["page"].take();
    assert_eq!(again["replaced_a_page"], true, "{again}");
    assert_eq!(again.get("shows_more_than_before"), None, "{again}");

    // How each design stands, of the hub and of those read from their exports; and the hub's own exported file, which a write
    // leaves behind.
    let export = folder.0.join("hub.json");
    ask(
        "export_graph",
        json!({"path": export.to_str().unwrap(), "overwrite": true}),
    );
    ask(
        "add_capability",
        json!({"id": "cap:shuts", "name": "It shuts", "description": "The gate shuts.", "status": "realized"}),
    );
    ask(
        "graph_report",
        json!({"page": {"path": "hub.html", "lists": ["standing"]}}),
    );
    let page = std::fs::read_to_string(folder.0.join("hub.html")).unwrap();
    let (_, rest) = page
        .split_once("<script type=\"application/json\" id=\"designs\">")
        .unwrap();
    let held: Value = serde_json::from_str(rest.split_once("</script>").unwrap().0).unwrap();
    let designs = held["designs"].as_array().unwrap();
    let owed = ask("loop_status", json!({}));
    let own = &designs[0]["standing"];
    assert_eq!(own["unproven_capabilities"], 1, "{own}");
    for count in [
        "unproven_capabilities",
        "unsurfaced_gaps",
        "structural_defects",
    ] {
        assert_eq!(own[count], owed[count], "{count}: {own}");
    }
    assert_eq!(designs[0]["exported_file"], "behind");
    for design in &designs[1..] {
        assert_eq!(design.get("exported_file"), None, "{design}");
        let read = design.get("not_read").is_none();
        assert_eq!(design["standing"].is_object(), read, "{design}");
    }
}
