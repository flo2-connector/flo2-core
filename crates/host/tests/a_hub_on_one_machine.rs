//! A hub kept on a person's own machine is read whole (interface 8, section 3, "A design that pins others"; the first step
//! of the increment "a hub on one machine is read whole, linked and seen"): a made-up hub of 24 designs, more than reflow2
//! reads in one pass, pinned by their exports, every other one a folder of one file for each record, by paths written
//! from the hub's own folder. It is asked by the program's one-shot call alone, started in a folder that is not the hub's;
//! then its folder is copied to another place and the first is taken away, as on another machine, and asked again.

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
