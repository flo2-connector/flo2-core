//! The module rule (docs/modules.md, rule 1; docs/checks.md, requirement 7): a module uses only the
//! modules its entry lists.
//!
//! Cargo already refuses a cycle between crates, and the compiler refuses a use of a crate that is not
//! a dependency. What neither refuses is a dependency added to a crate's manifest that the module
//! list does not allow. This test reads the "May use" line of every module in `docs/modules.md`, which
//! stays the one place the rule is written, and fails when any crate's manifest names a module
//! outside it, or when a module and a crate do not match one to one.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

/// Every module of the list, in the order the list gives them, with the modules it may use.
fn allowed_uses(modules_md: &str) -> Vec<(String, BTreeSet<String>)> {
    let mut order: Vec<(String, Option<String>)> = Vec::new();
    let mut in_modules = false;
    for line in modules_md.lines() {
        if line.starts_with("## ") {
            in_modules = line.starts_with("## 2.");
            continue;
        }
        if !in_modules {
            continue;
        }
        if let Some(rest) = line.strip_prefix("### ") {
            let name = rest.split_whitespace().next().unwrap_or("").to_string();
            // "plugin packaging (not a crate)" is files, not a module.
            if !rest.contains("not a crate") {
                order.push((name, None));
            }
            continue;
        }
        if let Some(pos) = line.find("**May use:**") {
            let text = line[pos + "**May use:**".len()..].trim().to_string();
            let last = order
                .last_mut()
                .expect("a May use line sits under a module heading");
            assert!(
                last.1.is_none(),
                "module `{}` has two May use lines",
                last.0
            );
            last.1 = Some(text);
        }
    }
    let names: Vec<String> = order.iter().map(|(n, _)| n.clone()).collect();
    let mut out = Vec::new();
    for (i, (name, text)) in order.iter().enumerate() {
        let text = text
            .as_deref()
            .unwrap_or_else(|| panic!("module `{name}` has no May use line in docs/modules.md"));
        let mut uses = BTreeSet::new();
        if text.starts_with("nothing") {
            // uses nothing
        } else if let Some(except) = text.strip_prefix("every module above except") {
            // `tools`: every module listed before it, minus the named ones.
            let excluded = backquoted(except);
            for above in &names[..i] {
                if !excluded.contains(above) {
                    uses.insert(above.clone());
                }
            }
        } else {
            // The names before the first full stop that ends the sentence.
            let first_sentence = text.split(". ").next().unwrap_or(text);
            uses = backquoted(first_sentence);
        }
        out.push((name.clone(), uses));
    }
    out
}

fn backquoted(text: &str) -> BTreeSet<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// The workspace crates a manifest depends on, in any dependency section.
fn module_dependencies(manifest: &str, modules: &BTreeSet<String>) -> BTreeSet<String> {
    let mut deps = BTreeSet::new();
    let mut in_deps = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_deps = line.ends_with("dependencies]");
            continue;
        }
        if !in_deps || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let name = line
            .split(['=', '.'])
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches('"');
        if modules.contains(name) {
            deps.insert(name.to_string());
        }
    }
    deps
}

#[test]
fn every_crate_uses_only_the_modules_its_entry_lists() {
    let root = workspace_root();
    let modules_md = fs::read_to_string(root.join("docs/modules.md")).expect("docs/modules.md");
    let allowed: BTreeMap<String, BTreeSet<String>> =
        allowed_uses(&modules_md).into_iter().collect();
    assert_eq!(
        allowed.len(),
        14,
        "the module list names fourteen modules: {:?}",
        allowed.keys()
    );

    let crates: BTreeSet<String> = fs::read_dir(root.join("crates"))
        .expect("crates/")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("Cargo.toml").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let modules: BTreeSet<String> = allowed.keys().cloned().collect();
    assert_eq!(crates, modules, "one crate per module, and no other crate");

    let mut breaches = Vec::new();
    for (module, may_use) in &allowed {
        let manifest =
            fs::read_to_string(root.join("crates").join(module).join("Cargo.toml")).unwrap();
        for dep in module_dependencies(&manifest, &modules) {
            if !may_use.contains(&dep) {
                breaches.push(format!("`{module}` uses `{dep}`, which its entry does not list (it may use: {may_use:?})"));
            }
        }
    }
    assert!(
        breaches.is_empty(),
        "the module rule is broken:\n{}",
        breaches.join("\n")
    );
}

#[test]
fn the_rule_is_read_as_the_list_writes_it() {
    // A guard on the parser itself: three entries read by hand from docs/modules.md.
    let root = workspace_root();
    let modules_md = fs::read_to_string(root.join("docs/modules.md")).unwrap();
    let allowed: BTreeMap<String, BTreeSet<String>> =
        allowed_uses(&modules_md).into_iter().collect();
    let set = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    assert_eq!(allowed["store"], set(&[]));
    assert_eq!(allowed["graph"], set(&["store", "schema"]));
    assert_eq!(allowed["host"], set(&["callpath", "hub", "store"]));
    assert_eq!(
        allowed["tools"],
        set(&[
            "store",
            "schema",
            "graph",
            "search",
            "views",
            "kinds",
            "checks",
            "reconcile",
            "exchange",
            "hub",
            "skills"
        ])
    );
}

#[test]
fn a_use_the_list_does_not_allow_is_caught() {
    // The check must fail on a breach, not only pass on a clean tree.
    let modules = ["store", "schema", "graph"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let manifest = "[package]\nname = \"store\"\n\n[dependencies]\ngraph = { path = \"../graph\" }\nserde = \"1\"\n";
    let deps = module_dependencies(manifest, &modules);
    assert!(
        deps.contains("graph"),
        "a path dependency on another module is seen"
    );
    assert!(!deps.contains("serde"), "an outside crate is not a module");
}
