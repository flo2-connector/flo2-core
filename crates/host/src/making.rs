//! A new design's id and its identity file (detailed design 13, choices R1 and R2).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/identity.rs`: where the file sits (beside the
//! store's real folder, as `<store>.id.json`), its four fields, how an id is minted, and the default
//! name. flo2.io's minter, copies, design files and trash read this file, so its place and fields are
//! kept exactly.

use std::io::Write as _;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The identity file's four fields, as reflow2 writes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentityFile {
    /// The design's id: 16 lower-case hexadecimal characters.
    pub graph_id: String,
    /// The name the design was made with. The name in use is the one `design_identity` sets.
    pub label: String,
    /// How the id came to be: minted, or adopted from the file an import into an empty design read.
    pub origin: Origin,
    /// Which program wrote the file.
    pub minted_by: String,
}

/// How an id came to be (reflow2's two values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// Minted for a store that held no design.
    Minted,
    /// Taken from the file an import into an empty design read (reflow2's `adopt_on_import`).
    Adopted,
}

/// The store's real path: symbolic links resolved for every part that exists, so two spellings of
/// one folder find one identity file.
pub fn store_real_path(graph_path: &Path) -> PathBuf {
    if let Ok(real) = std::fs::canonicalize(graph_path) {
        return real;
    }
    let absolute = if graph_path.is_absolute() {
        graph_path.to_path_buf()
    } else {
        match std::env::current_dir() {
            Ok(cwd) => cwd.join(graph_path),
            Err(_) => return graph_path.to_path_buf(),
        }
    };
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(name) => {
                out.push(name);
                if let Ok(real) = std::fs::canonicalize(&out) {
                    out = real;
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Where the identity file of the store at `graph_path` is: `<real store>.id.json`.
pub fn identity_path(graph_path: &Path) -> PathBuf {
    beside(graph_path, ".id.json")
}

/// Where the note of the file the design was last exported to is: `<real store>.export.json` (`tools::exported_file`).
pub fn export_note_path(graph_path: &Path) -> PathBuf {
    beside(graph_path, ".export.json")
}

fn beside(graph_path: &Path, ending: &str) -> PathBuf {
    let store = store_real_path(graph_path);
    match store.file_name() {
        Some(name) => {
            let mut sibling = name.to_os_string();
            sibling.push(ending);
            store.with_file_name(sibling)
        }
        None => PathBuf::from(format!("{}{ending}", store.display())),
    }
}

/// A new id: a 64-bit FNV-1a hash of the time, the process and the place, as 16 hexadecimal
/// characters (reflow2's form, which flo2.io's gateway accepts).
pub fn mint(graph_path: &Path) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let place = store_real_path(graph_path);
    let seed = format!("{nanos}|{}|{}", std::process::id(), place.display());
    format!("{:016x}", fnv1a(seed.as_bytes()))
}

/// The key a design's holder is met by (detailed design 13, choice R7): the same hash of the store's real path, as 16
/// hexadecimal characters. The place names it and not the design's id: a design not yet made has no id, and a folder
/// copied whole holds the same id as the one it was copied from.
pub fn place_key(real_place: &Path) -> String {
    use std::os::unix::ffi::OsStrExt as _;
    format!("{:016x}", fnv1a(real_place.as_os_str().as_bytes()))
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The name a new design is given: the project folder's name, skipping the store's own folders
/// (`graph`, `.flo2`, `.reflow2`), so `<project>/.flo2/graph` is called `project`.
pub fn default_label(graph_path: &Path) -> String {
    let place = store_real_path(graph_path);
    let mut cursor = place.as_path();
    while let Some(name) = cursor.file_name().and_then(|n| n.to_str()) {
        if name != "graph" && name != ".flo2" && name != ".reflow2" {
            return name.to_string();
        }
        match cursor.parent() {
            Some(parent) => cursor = parent,
            None => break,
        }
    }
    "design".to_string()
}

/// The design's own folder, for the store at `graph_path`: the one that holds the store's folder (`.flo2`, `.reflow2`),
/// or, of a store kept in neither, the one it is in. A path in a pin is read from it first (interface 8, section 3).
pub fn own_folder(graph_path: &Path) -> Option<PathBuf> {
    let place = store_real_path(graph_path);
    let mut folder = place.parent()?;
    while folder.ends_with(".flo2") || folder.ends_with(".reflow2") {
        folder = folder.parent()?;
    }
    Some(folder.to_path_buf())
}

/// The identity file of the store at `graph_path`, if one is there and can be read.
pub fn read(graph_path: &Path) -> std::io::Result<Option<IdentityFile>> {
    let path = identity_path(graph_path);
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).map(Some).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{}: {e}", path.display()),
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Write the identity file, once. A file already there is never written over: it may be the only
/// record of the design's id (R2: written once and never rewritten).
pub fn write_once(graph_path: &Path, identity: &IdentityFile) -> std::io::Result<()> {
    let path = identity_path(graph_path);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    let text = serde_json::to_string_pretty(identity).map_err(std::io::Error::other)?;
    file.write_all(text.as_bytes())?;
    file.write_all(b"\n")?;
    file.sync_all()
}

/// The identity file once an import into an empty design has given the design the file's id: the id, and
/// `adopted`, as reflow2's `adopt_on_import` writes them; the name and the writer kept. Written whole beside the old
/// one and moved over it, so a stop leaves one or the other.
// The one rewrite detailed design 13 allows (owner's word, 2026-12-06): the design's own record (the truth, choice
// R1) changes with the import, and the next start would refuse a file naming the old id. reflow2 rewrites the file
// then (origin `adopted`), and so does this: only when the design's own id changed under a write, which only that
// import does.
pub fn adopted(graph_path: &Path, graph_id: &str, label: &str) -> std::io::Result<()> {
    let mut identity = read(graph_path)?.unwrap_or_else(|| from_record(graph_id, label));
    identity.graph_id = graph_id.to_string();
    identity.origin = Origin::Adopted;
    let path = identity_path(graph_path);
    let beside = path.with_extension("json.new");
    {
        let mut file = std::fs::File::create(&beside)?;
        let text = serde_json::to_string_pretty(&identity).map_err(std::io::Error::other)?;
        file.write_all(text.as_bytes())?;
        file.write_all(b"\n")?;
        file.sync_all()?;
    }
    std::fs::rename(&beside, &path)
}

/// The identity file of a design whose store has none: its id and name read from the store's own record (detailed
/// design 13: a stop between the first commit and the file leaves a store with no file, and on a person's own
/// machine the file is written again from `meta` at the next start).
pub fn from_record(graph_id: &str, label: &str) -> IdentityFile {
    IdentityFile {
        graph_id: graph_id.to_string(),
        label: label.to_string(),
        origin: Origin::Minted,
        minted_by: format!("flo2-core {}", env!("CARGO_PKG_VERSION")),
    }
}

/// A new identity for the store at `graph_path`: a minted id and the default name.
pub fn new_identity(graph_path: &Path) -> IdentityFile {
    IdentityFile {
        graph_id: mint(graph_path),
        label: default_label(graph_path),
        origin: Origin::Minted,
        minted_by: format!("flo2-core {}", env!("CARGO_PKG_VERSION")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_sixteen_lower_case_hexadecimal_characters() {
        let id = mint(Path::new("/tmp/somewhere/.flo2/graph"));
        assert_eq!(id.len(), 16);
        assert!(
            id.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
    }

    #[test]
    fn an_adopted_id_rewrites_the_file_keeping_its_name() {
        let dir = std::env::temp_dir().join(format!("flo2-core-adopted-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let place = dir.join("graph");
        let first = new_identity(&place);
        write_once(&place, &first).unwrap();
        adopted(&place, "abcdabcdabcdabcd", "ignored").unwrap();
        let now = read(&place).unwrap().unwrap();
        assert_eq!(now.graph_id, "abcdabcdabcdabcd");
        assert_eq!(now.origin, Origin::Adopted);
        assert_eq!(now.label, first.label);
        assert!(!identity_path(&place).with_extension("json.new").exists());
        std::fs::remove_file(identity_path(&place)).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn the_identity_file_sits_beside_the_store() {
        let p = identity_path(Path::new("/nonexistent-root/project/.flo2/graph"));
        assert_eq!(
            p,
            PathBuf::from("/nonexistent-root/project/.flo2/graph.id.json")
        );
    }

    #[test]
    fn the_default_name_is_the_project_folder() {
        assert_eq!(
            default_label(Path::new("/nonexistent-root/my-project/.flo2/graph")),
            "my-project"
        );
        assert_eq!(
            default_label(Path::new("/nonexistent-root/other/.reflow2/graph")),
            "other"
        );
    }

    #[test]
    fn the_file_holds_reflow2s_four_fields_and_is_written_once() {
        let dir = std::env::temp_dir().join(format!("flo2-core-making-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let graph = dir.join("graph");
        let identity = new_identity(&graph);
        write_once(&graph, &identity).unwrap();
        let text = std::fs::read_to_string(identity_path(&graph)).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, ["graph_id", "label", "minted_by", "origin"]);
        assert_eq!(value["origin"], "minted");
        assert!(
            write_once(&graph, &new_identity(&graph)).is_err(),
            "a second write is refused"
        );
        assert_eq!(read(&graph).unwrap().unwrap(), identity);
        std::fs::remove_file(identity_path(&graph)).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }
}
