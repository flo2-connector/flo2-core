//! Interface 13 (`docs/interfaces/13-what-a-kind-offers.md`), section 8: the three points read from the crates'
//! sources. A record of a kind is written through a unit of `kinds`, by the tools the module list gives `kinds` and
//! by `hub`; and `kinds` uses no code of a session, a connection or a gateway (that point reads so on the owner's
//! word of 2026-12-12: quoting reflow2's words about the gateway, and reading how a writer was established, stay
//! allowed).

use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every `.rs` file under `dir`, with its text, sorted by path.
fn sources(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.expect("a folder entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                let text = read(&path);
                out.push((path, text));
            }
        }
    }
    out.sort();
    out
}

/// The calls that write a record or a link straight through a batch (interface 3).
const BATCH_WRITES: &[&str] = &[
    ".put_record(",
    ".change_record(",
    ".put_imported_record(",
    ".delete_record(",
    ".put_link(",
    ".put_imported_link(",
    ".delete_link(",
    ".set_name(",
    ".set_id(",
];

/// The lines of these sources that write straight through a batch, as `file:line: text`.
fn writes_through_the_batch(files: &[(PathBuf, String)]) -> Vec<String> {
    let root = workspace_root();
    let mut found = Vec::new();
    for (path, text) in files {
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if BATCH_WRITES.iter().any(|call| code.contains(call)) {
                let shown = path.strip_prefix(&root).unwrap_or(path).display();
                found.push(format!("{shown}:{}: {}", n + 1, line.trim()));
            }
        }
    }
    found
}

/// The backquoted names of the `kinds` entry's "Does the work for (38 tools)" line in `docs/modules.md`.
fn kinds_tools(modules_md: &str) -> Vec<String> {
    let start = modules_md
        .find("### kinds")
        .expect("the module list has a kinds entry");
    let entry = &modules_md[start..];
    let line = entry
        .find("**Does the work for (38 tools):**")
        .expect("the kinds entry says which 38 tools it does the work for");
    let rest = &entry[line..];
    let end = rest[2..].find("\n- **").map_or(rest.len(), |i| i + 2);
    rest[..end]
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// The handler `tools/src/served.rs` names for a tool, as its path (`crate::on_kinds::...`), when it is served.
fn handler_path(served_rs: &str, tool: &str) -> Option<String> {
    let listing = served_rs
        .split("#[cfg(test)]")
        .next()
        .expect("served.rs has its list first");
    let at = listing.find(&format!("\"{tool}\","))?;
    let after = &listing[at..];
    let handler = after.find("Handler::")?;
    let open = after[handler..].find('(')? + handler + 1;
    let close = after[open..].find(')')? + open;
    Some(after[open..close].trim().to_string())
}

/// The functions of other `tools` modules a handler of `on_kinds` may call: none of them writes.
const ON_KINDS_MAY_CALL: &[&str] = &[
    // The words of a link the schema does not allow between two types.
    "crate::on_links::invalid_pair_detail",
];

#[test]
fn each_tool_the_module_list_gives_kinds_reaches_its_record_through_a_unit_of_kinds() {
    let root = workspace_root();
    let tools = kinds_tools(&read(&root.join("docs/modules.md")));
    assert_eq!(tools.len(), 38, "the kinds entry names 38 tools: {tools:?}");
    let served_rs = read(&root.join("crates/tools/src/served.rs"));
    // The two on an increment are served by the handlers over `planning`, whose writes are `kinds`' too (2026-12-30).
    let on_planning_rs = read(&root.join("crates/tools/src/on_planning.rs"));
    let (mut not_yet_served, mut through_planning) = (Vec::new(), Vec::new());
    for tool in &tools {
        match handler_path(&served_rs, tool) {
            Some(path) => assert!(
                path.starts_with("crate::on_kinds::"),
                "`{tool}`'s handler is {path}, outside the handlers of kinds' tools"
            ),
            None if handler_path(&on_planning_rs, tool).is_some() => {
                through_planning.push(tool.as_str())
            }
            None => not_yet_served.push(tool.as_str()),
        }
    }
    assert_eq!(through_planning, ["plan_epoch", "close_increment"]);
    // Of the three for claims and seats, `mint_seat` is served since build 6 step 5, and `claim_region` and
    // `release_claim` since build 7 step 6. The three for a part and an interface, added on 2026-12-14, are served
    // since build 5 step 16, and `close_increment`, added the same day, since the first step after build 5.
    assert!(
        not_yet_served.is_empty(),
        "the kinds tools not served yet: {not_yet_served:?}"
    );

    for dir in ["crates/tools/src/on_planning", "crates/planning/src"] {
        let files = sources(&root.join(dir));
        assert!(!files.is_empty());
        let found = writes_through_the_batch(&files);
        assert!(
            found.is_empty(),
            "an increment is written past `kinds`:\n{}",
            found.join("\n")
        );
    }

    let on_kinds = sources(&root.join("crates/tools/src/on_kinds"));
    assert!(!on_kinds.is_empty());
    let found = writes_through_the_batch(&on_kinds);
    assert!(
        found.is_empty(),
        "a handler of kinds' tools writes straight through the batch:\n{}",
        found.join("\n")
    );
    for (path, text) in &on_kinds {
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for module in ["crate::on_graph", "crate::on_links", "crate::on_hub"] {
                if let Some(at) = code.find(module) {
                    let called: String = code[at..]
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
                        .collect();
                    assert!(
                        ON_KINDS_MAY_CALL.contains(&called.as_str()),
                        "{}:{}: `{called}` is another module's handler code",
                        path.display(),
                        n + 1
                    );
                }
            }
        }
    }
}

#[test]
fn no_source_of_hub_writes_a_record_straight_through_the_batch() {
    let root = workspace_root();
    let mut files = sources(&root.join("crates/hub/src"));
    assert!(!files.is_empty());
    let handlers = root.join("crates/tools/src/on_hub.rs");
    files.push((handlers.clone(), read(&handlers)));
    let found = writes_through_the_batch(&files);
    assert!(
        found.is_empty(),
        "hub writes straight through the batch:\n{}",
        found.join("\n")
    );
}

/// The words of an identifier: its snake_case parts and its CamelCase humps, lower-cased. An acronym before a word
/// is a word of its own (`HTTPGateway` is "http" and "gateway").
fn words_of(identifier: &str) -> Vec<String> {
    let mut words = Vec::new();
    for part in identifier.split('_').filter(|p| !p.is_empty()) {
        let chars: Vec<char> = part.chars().collect();
        let mut word = String::new();
        for (i, &c) in chars.iter().enumerate() {
            let before = i.checked_sub(1).map(|j| chars[j]);
            let after = chars.get(i + 1);
            let starts_a_word = c.is_uppercase()
                && before.is_some_and(|b| {
                    b.is_lowercase()
                        || b.is_ascii_digit()
                        || (b.is_uppercase() && after.is_some_and(|a| a.is_lowercase()))
                });
            if starts_a_word {
                words.push(std::mem::take(&mut word));
            }
            word.extend(c.to_lowercase());
        }
        words.push(word);
    }
    words
}

/// Whether an identifier names a session, a connection or a gateway, or the protocol's SDK, as code. A word that
/// only holds one of them (`Supersession`) does not.
fn names_such_code(identifier: &str) -> bool {
    words_of(identifier).iter().any(|word| {
        [
            "session",
            "sessions",
            "connection",
            "connections",
            "gateway",
            "gateways",
            "rmcp",
        ]
        .contains(&word.as_str())
    })
}

/// The identifiers of a line of code, its comment left out.
fn identifiers(code: &str) -> Vec<&str> {
    code.split("//")
        .next()
        .unwrap_or("")
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect()
}

#[test]
fn kinds_uses_no_session_connection_or_gateway_code() {
    let root = workspace_root();
    // No such crate: kinds' dependencies are the modules it may use and two serialisation crates.
    let manifest = read(&root.join("crates/kinds/Cargo.toml"));
    let dependencies: Vec<&str> = manifest
        .split("[dependencies]")
        .nth(1)
        .expect("kinds has dependencies")
        .split("\n[")
        .next()
        .unwrap_or("")
        .lines()
        .filter_map(|line| line.split('=').next())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect();
    assert_eq!(
        dependencies,
        [
            "graph",
            "views",
            "search",
            "calc",
            "schema",
            "serde",
            "serde_json"
        ],
        "kinds' dependencies"
    );

    // No such module or type, and no use of one. A `use` is read whole, over as many lines as it takes.
    for (path, text) in sources(&root.join("crates/kinds/src")) {
        let lines: Vec<&str> = text.lines().collect();
        let mut n = 0;
        while n < lines.len() {
            let at = format!("{}:{}", path.display(), n + 1);
            let code = lines[n].trim_start();
            for pair in identifiers(code).windows(2) {
                if ["mod", "struct", "enum", "trait", "type"].contains(&pair[0]) {
                    assert!(
                        !names_such_code(pair[1]),
                        "{at}: kinds declares `{} {}`",
                        pair[0],
                        pair[1]
                    );
                }
            }
            if code.starts_with("use ")
                || code.starts_with("pub use ")
                || code.starts_with("pub(crate) use ")
            {
                let mut statement = String::new();
                while n < lines.len() {
                    statement.push_str(lines[n].split("//").next().unwrap_or(""));
                    statement.push(' ');
                    if lines[n].contains(';') {
                        break;
                    }
                    n += 1;
                }
                for identifier in identifiers(&statement) {
                    assert!(
                        !names_such_code(identifier),
                        "{at}: kinds uses `{identifier}`: {statement}"
                    );
                }
            }
            n += 1;
        }
    }
}

#[test]
fn an_identifier_names_such_code_only_by_a_whole_word() {
    assert!(names_such_code("Session"));
    assert!(names_such_code("CallerSession"));
    assert!(names_such_code("gateway_facts"));
    assert!(names_such_code("rmcp"));
    assert!(!names_such_code("Supersession"));
    assert!(!names_such_code("Established"));
    assert!(names_such_code("HTTPGateway"));
    assert_eq!(words_of("HTTPGateway_seen"), ["http", "gateway", "seen"]);
}
