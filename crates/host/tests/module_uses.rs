//! The module rule (docs/modules.md, rule 1; docs/checks.md, requirement 7): a module uses only the
//! modules its entry lists.
//!
//! Cargo already refuses a cycle between crates, and the compiler refuses a use of a crate that is not
//! a dependency. What neither refuses is a dependency added to a crate's manifest that the module
//! list does not allow. This test reads the "May use" line of every module in `docs/modules.md`, which
//! stays the one place the rule is written, and fails when any crate's manifest names a module
//! outside it, or when a module and a crate do not match one to one.
//!
//! A module's entry may also carry a "May use in its tests only" line (added 2026-12-15, when `graph` began to be
//! handed its schema: `views` and `search` open a design in their tests and may not use `schema` otherwise). A
//! module named there may stand under `[dev-dependencies]` and nowhere else in the manifest.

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

/// What one module's entry allows: the modules it may use, and the ones it may use in its tests only.
#[derive(Debug, Default, PartialEq)]
struct Allowed {
    uses: BTreeSet<String>,
    in_tests_only: BTreeSet<String>,
}

const TESTS_ONLY: &str = "**May use in its tests only:**";

/// Every module of the list, in the order the list gives them, with what its entry allows.
fn allowed_uses(modules_md: &str) -> Vec<(String, Allowed)> {
    let mut tests_only: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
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
        if let Some(pos) = line.find(TESTS_ONLY) {
            let text = &line[pos + TESTS_ONLY.len()..];
            let module = &order
                .last()
                .expect("a tests-only line sits under a module heading")
                .0;
            // The names before the first comma or colon that follows them: the reason comes after.
            let names = text.split(", to ").next().unwrap_or(text);
            assert!(
                tests_only
                    .insert(module.clone(), backquoted(names))
                    .is_none(),
                "module `{module}` has two tests-only lines"
            );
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
        let in_tests_only = tests_only.remove(name).unwrap_or_default();
        assert!(
            in_tests_only.is_disjoint(&uses),
            "module `{name}` lists a module both as a use and as a tests-only use"
        );
        out.push((
            name.clone(),
            Allowed {
                uses,
                in_tests_only,
            },
        ));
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

/// The workspace crates a manifest depends on. With `tests_only`, the ones under `[dev-dependencies]`, which only
/// the crate's tests are built with; without it, the ones in every other dependency section.
fn module_dependencies(
    manifest: &str,
    modules: &BTreeSet<String>,
    tests_only: bool,
) -> BTreeSet<String> {
    let mut deps = BTreeSet::new();
    let mut in_deps = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            let for_tests = line.ends_with("dev-dependencies]");
            in_deps = line.ends_with("dependencies]") && for_tests == tests_only;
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
    let allowed: BTreeMap<String, Allowed> = allowed_uses(&modules_md).into_iter().collect();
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
    for (module, entry) in &allowed {
        let manifest =
            fs::read_to_string(root.join("crates").join(module).join("Cargo.toml")).unwrap();
        let may_use = &entry.uses;
        for dep in module_dependencies(&manifest, &modules, false) {
            if !may_use.contains(&dep) {
                breaches.push(format!("`{module}` uses `{dep}`, which its entry does not list (it may use: {may_use:?})"));
            }
        }
        let in_tests = &entry.in_tests_only;
        for dep in module_dependencies(&manifest, &modules, true) {
            if !may_use.contains(&dep) && !in_tests.contains(&dep) {
                breaches.push(format!("`{module}` uses `{dep}` in its tests, which its entry does not list (it may use: {may_use:?}, and in its tests only: {in_tests:?})"));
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
    let allowed: BTreeMap<String, Allowed> = allowed_uses(&modules_md).into_iter().collect();
    let set = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    assert_eq!(allowed["store"].uses, set(&[]));
    assert_eq!(allowed["graph"].uses, set(&["store", "schema"]));
    assert_eq!(allowed["host"].uses, set(&["callpath", "hub", "store"]));
    // The tests-only line: two entries carry one, and an entry without one allows nothing more.
    assert_eq!(allowed["views"].uses, set(&["graph"]));
    assert_eq!(allowed["views"].in_tests_only, set(&["schema"]));
    assert_eq!(allowed["search"].in_tests_only, set(&["schema"]));
    assert_eq!(allowed["graph"].in_tests_only, set(&[]));
    assert_eq!(
        allowed["tools"].uses,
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
    let deps = module_dependencies(manifest, &modules, false);
    assert!(
        deps.contains("graph"),
        "a path dependency on another module is seen"
    );
    assert!(!deps.contains("serde"), "an outside crate is not a module");
}

#[test]
fn a_tests_only_use_is_allowed_in_the_tests_and_nowhere_else() {
    // The two sections are read apart, so a module allowed for the tests alone is a breach when it stands among
    // the crate's own dependencies.
    let modules = ["schema", "graph", "views"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let manifest = "[package]\nname = \"views\"\n\n[dependencies]\ngraph = { path = \"../graph\" }\n\n[dev-dependencies]\nschema = { path = \"../schema\" }\n";
    let own = module_dependencies(manifest, &modules, false);
    let tests = module_dependencies(manifest, &modules, true);
    assert_eq!(own.into_iter().collect::<Vec<_>>(), ["graph"]);
    assert_eq!(tests.into_iter().collect::<Vec<_>>(), ["schema"]);
    let moved = manifest.replace("[dev-dependencies]\n", "");
    assert!(
        module_dependencies(&moved, &modules, false).contains("schema"),
        "the same line among the crate's own dependencies is seen as its own use"
    );
}
