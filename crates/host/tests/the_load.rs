//! The load of 100 callers at once (build 8, step 10; `tools/load/`) is the one docs/checks.md, section 5 describes: its
//! calls are of every tool served and no other, shared out by the counts of the table there, its designs hold its
//! connections, and it judges the tools the table of limits names by the limits it gives. The load itself is run by
//! hand, against a program that is running.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

fn read(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn mix() -> Value {
    serde_json::from_str(&read("tools/load/mix.json")).unwrap()
}

/// The numbers of an object, by name.
fn numbers(of: &Value) -> BTreeMap<String, u64> {
    of.as_object()
        .unwrap()
        .iter()
        .map(|(name, n)| (name.clone(), n.as_u64().unwrap()))
        .collect()
}

/// The rows of a table that begin with a name in code marks: the name, and the other cells.
fn rows(section: &str) -> impl Iterator<Item = (String, Vec<&str>)> {
    section.lines().filter_map(|line| {
        let (name, rest) = line.strip_prefix("| `")?.split_once("` |")?;
        Some((name.to_string(), rest.split('|').map(str::trim).collect()))
    })
}

/// The part of docs/checks.md under the heading that holds `heading`, up to the next one.
fn section<'a>(checks: &'a str, heading: &str) -> &'a str {
    let from = checks
        .find(heading)
        .unwrap_or_else(|| panic!("a heading `{heading}`"));
    let rest = &checks[from + heading.len()..];
    &rest[..rest.find("\n#").unwrap_or(rest.len())]
}

#[test]
fn the_calls_are_of_every_tool_served_shared_out_as_the_table_counts_them() {
    let calls = numbers(&mix()["calls"]);
    let list: Value = serde_json::from_str(&read("crates/tools/list.json")).unwrap();
    let mut served: Vec<&str> = list["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    served.sort_unstable();
    assert_eq!(calls.keys().collect::<Vec<_>>(), served);

    let checks = read("docs/checks.md");
    let table: BTreeMap<String, u64> = rows(section(
        &checks,
        "### Which tools the calls of the load are",
    ))
    .map(|(tool, cells)| (tool, cells[1].replace(',', "").parse().unwrap()))
    .collect();
    assert_eq!(table.len(), 66, "the tools counted in flo2.io's call log");
    for (tool, n) in &calls {
        assert_eq!(*n, table.get(tool).copied().unwrap_or(0), "{tool}");
    }
    for (spread, on) in mix()["designs"].as_object().unwrap() {
        if let Some(on) = on.as_array() {
            assert_eq!(on.len(), 25, "{spread}: the designs");
            let connections: u64 = on.iter().map(|n| n.as_u64().unwrap()).sum();
            assert_eq!(connections, 100, "{spread}: the connections");
        }
    }
}

#[test]
fn each_tool_with_a_limit_is_judged_by_it() {
    let checks = read("docs/checks.md");
    let limits: BTreeMap<String, u64> = rows(section(&checks, "## 5. The speed limits"))
        .map(|(tool, cells)| (tool, cells[0].split(' ').next().unwrap().parse().unwrap()))
        .collect();
    assert_eq!(numbers(&mix()["limits"]), limits);
}
