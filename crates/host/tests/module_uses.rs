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
//!
//! A module other programs are built with too is kept in the repository of shared modules (since 2026-12-27, `store`
//! first). It is a module of the list like any other: its manifest is read in the copy cargo keeps of the commit named
//! in the workspace's `Cargo.toml`. That commit is named whole, in that one place, and is the same for every shared
//! module, since the modules of one commit are the ones tested together.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[path = "shared/the_modules.rs"]
#[allow(dead_code)]
mod the_modules;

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
        17,
        "the module list names seventeen modules: {:?}",
        allowed.keys()
    );

    let folders = the_modules::crate_folders(&root);
    let crates: BTreeSet<String> = folders.keys().cloned().collect();
    let modules: BTreeSet<String> = allowed.keys().cloned().collect();
    assert_eq!(crates, modules, "one crate per module, and no other crate");

    let mut breaches = Vec::new();
    for (module, entry) in &allowed {
        let manifest = fs::read_to_string(folders[module].join("Cargo.toml")).unwrap();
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

/// The shared modules a manifest takes, each with the commit it names, and every line that names the shared repository
/// in another form. One that a module here is built on, under its own name, says which package it is.
fn taken_from_the_shared_repository(manifest: &str) -> (BTreeMap<String, String>, Vec<String>) {
    let (mut taken, mut unread) = (BTreeMap::new(), Vec::new());
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('#') || !line.contains(the_modules::SHARED) {
            continue;
        }
        let commit = line
            .split_once(&format!(
                " = {{ git = \"{}\", rev = \"",
                the_modules::SHARED
            ))
            .and_then(
                |(name, rest)| match name.strip_prefix(the_modules::BUILT_ON) {
                    Some(module) => {
                        let end = format!("\", package = \"{module}\" }}");
                        Some((name, rest.strip_suffix(&end)?))
                    }
                    None => Some((name, rest.strip_suffix("\" }")?)),
                },
            )
            .filter(|(_, commit)| {
                commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit())
            });
        match commit {
            Some((name, commit)) => {
                taken.insert(name.to_string(), commit.to_string());
            }
            None => unread.push(line.to_string()),
        }
    }
    (taken, unread)
}

#[test]
fn the_shared_modules_are_taken_at_one_commit_named_in_one_place() {
    let root = workspace_root();
    let manifest = fs::read_to_string(root.join("Cargo.toml")).expect("the workspace's Cargo.toml");
    let (taken, unread) = taken_from_the_shared_repository(&manifest);
    assert!(
        unread.is_empty(),
        "a shared module is taken by the whole id of a commit and in no other form:\n{}",
        unread.join("\n")
    );
    let named: BTreeSet<&String> = taken.keys().collect();
    let built_with: BTreeSet<&String> = the_modules::shared(&root).keys().collect();
    assert_eq!(
        named, built_with,
        "the shared modules named in Cargo.toml are the ones flo2-core is built with"
    );
    let commits: BTreeSet<&String> = taken.values().collect();
    assert_eq!(
        commits.len(),
        1,
        "every shared module is taken at one commit: {taken:?}"
    );
    for (module, folder) in the_modules::crate_folders(&root) {
        if taken.contains_key(&module) {
            continue;
        }
        let manifest = fs::read_to_string(folder.join("Cargo.toml")).unwrap();
        assert!(
            !manifest.contains(the_modules::SHARED),
            "`{module}` names the shared repository itself: write `store.workspace = true`, so that the commit is \
             named in one place"
        );
    }
}

#[test]
fn a_shared_module_taken_in_another_form_is_caught() {
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let line = |rest: &str| format!("store = {{ git = \"{}\"{rest} }}", the_modules::SHARED);
    let (taken, unread) = taken_from_the_shared_repository(&line(&format!(", rev = \"{commit}\"")));
    assert_eq!(taken["store"], commit);
    assert!(unread.is_empty());
    // One a module here is built on, whose package must be the one its name says.
    let built_on = |package: &str| {
        line(&format!(", rev = \"{commit}\", package = \"{package}\""))
            .replace("store = ", "shared_schema = ")
    };
    let (taken, unread) = taken_from_the_shared_repository(&built_on("schema"));
    assert_eq!(taken["shared_schema"], commit);
    assert!(unread.is_empty());
    let (taken, unread) = taken_from_the_shared_repository(&built_on("store"));
    assert!(taken.is_empty() && unread.len() == 1);
    for other in [
        String::new(),
        ", branch = \"main\"".to_string(),
        ", rev = \"0123456\"".to_string(),
        format!(", rev = \"{commit}\", features = [\"rocksdb\"]"),
    ] {
        let (taken, unread) = taken_from_the_shared_repository(&line(&other));
        assert!(taken.is_empty() && unread.len() == 1, "`{other}` was taken");
    }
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
            "planning",
            "sysml",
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
