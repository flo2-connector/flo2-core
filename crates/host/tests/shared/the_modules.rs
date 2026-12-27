//! Where each module's crate and documents are, for the tests that read a module's source: a folder of `crates/`, or,
//! for a module kept in the repository of shared modules, the copy cargo keeps of the commit `Cargo.toml` names. So a
//! module that moved there is held to the same rules, on the very source flo2-core is built with.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The repository of the modules flo2-core shares with other programs.
pub const SHARED: &str = "https://github.com/flo2-connector/modules";

/// How the paragraph begins that a document leaves behind when it moves with its module: a link follows, whose text
/// is the document's place in the other repository.
const MOVED: &str = "**Kept with the module:** [";

fn cargo(root: &Path, arguments: &[&str]) -> String {
    let program = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(program)
        .args(arguments)
        .current_dir(root)
        .output()
        .unwrap_or_else(|e| panic!("cargo {arguments:?} cannot be run: {e}"));
    assert!(
        out.status.success(),
        "cargo {arguments:?} failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("cargo answers in UTF-8")
}

/// How `Cargo.toml` names a shared module that one of flo2-core's own is built on and shares its name with: `schema`
/// here keeps what is about designs, and takes the shared `schema` as `shared_schema`.
pub const BUILT_ON: &str = "shared_";

/// The modules flo2-core is built with from the shared repository, by the name `Cargo.toml` takes each under, with its
/// crate's folder in cargo's copy.
pub fn shared(root: &Path) -> &'static BTreeMap<String, PathBuf> {
    static FOUND: OnceLock<BTreeMap<String, PathBuf>> = OnceLock::new();
    FOUND.get_or_init(|| {
        let version = cargo(root, &["-vV"]);
        let machine = version
            .lines()
            .find_map(|line| line.strip_prefix("host: "))
            .expect("cargo names the machine it runs on");
        // The packages this machine builds without the optional parts: every other one is one the build may not have
        // fetched, and would be fetched here.
        let answer = cargo(
            root,
            &[
                "metadata",
                "--format-version",
                "1",
                "--locked",
                "--no-default-features",
                "--filter-platform",
                machine,
            ],
        );
        let answer: serde_json::Value =
            serde_json::from_str(&answer).expect("cargo metadata is JSON");
        let from = format!("git+{SHARED}?");
        answer["packages"]
            .as_array()
            .expect("cargo metadata lists the packages")
            .iter()
            .filter(|package| {
                package["source"]
                    .as_str()
                    .is_some_and(|source| source.starts_with(&from))
            })
            .map(|package| {
                let text = |field: &str| package[field].as_str().expect("a package's field");
                let folder = Path::new(text("manifest_path"))
                    .parent()
                    .expect("a manifest is in a folder");
                let name = text("name");
                let own = root.join("crates").join(name).join("Cargo.toml").is_file();
                let taken_as = if own { BUILT_ON } else { "" };
                (format!("{taken_as}{name}"), folder.to_path_buf())
            })
            .collect()
    })
}

/// Every module's crate folder, by the module's name: those of `crates/`, and the shared ones. A shared one that a
/// module here is built on is a part of that module, held to the rules of its own repository.
pub fn crate_folders(root: &Path) -> BTreeMap<String, PathBuf> {
    let mut found = shared(root).clone();
    found.retain(|name, _| !name.starts_with(BUILT_ON));
    for entry in fs::read_dir(root.join("crates")).expect("crates/ can be listed") {
        let folder = entry.expect("a folder entry can be read").path();
        if !folder.join("Cargo.toml").is_file() {
            continue;
        }
        let name = folder
            .file_name()
            .expect("a folder has a name")
            .to_string_lossy()
            .into_owned();
        assert!(
            !found.contains_key(&name),
            "`{name}` has a folder in crates/ and is taken from {SHARED}: keep one"
        );
        found.insert(name, folder);
    }
    found
}

/// The place, in the shared repository, of a document that moved there with its module.
pub fn moved_to(document: &str) -> Option<&str> {
    let line = document.lines().find_map(|line| line.strip_prefix(MOVED))?;
    let (place, link) = line
        .split_once("](")
        .expect("the place is a link's text, and its address follows");
    assert!(
        link.starts_with(&format!("{SHARED}/blob/main/{place})")),
        "the link of a document that moved leads to {place} in {SHARED}: {line}"
    );
    Some(place)
}

/// A document's text: its own, or, when it moved with its module, the one kept beside the code flo2-core is built
/// with.
pub fn document(root: &Path, path: &Path) -> String {
    let read = |path: &Path| {
        fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("{} cannot be read: {e}", path.display()))
    };
    let own = read(path);
    let Some(place) = moved_to(&own) else {
        return own;
    };
    let (_, a_crate) = shared(root)
        .first_key_value()
        .unwrap_or_else(|| panic!("{} moved, and no module is shared", path.display()));
    let top = a_crate
        .ancestors()
        .nth(2)
        .expect("a shared crate sits two folders below its repository's top");
    read(&top.join(place))
}
