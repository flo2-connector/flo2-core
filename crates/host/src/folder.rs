//! Hosted, a design found in the folder by its identity file (detailed design 13, file `folder.rs`, choice R1).
//!
//! The folder keeps reflow2's hosted layout: each design is `<folder>/<name>/.reflow2/graph`, with its identity
//! file beside the store, `<folder>/<name>/.reflow2/graph.id.json`. flo2.io makes, copies, finds and trashes
//! designs by that file, so it is kept exactly. Drawn from reflow2 0.105.0's `registry.rs` (`discover`, `attach`,
//! the stores found and not served) and `reflow2-core`'s `discover.rs` (`describe_at`, what is said of each): their
//! words are kept, with `flo2-core` where reflow2 names itself.
//!
//! A design is known by the `graph_id` its identity file names. No store is opened to find one, so finding takes no
//! lock and writes nothing (interface 3, rule 10). The folder's direct children are read again only when a request
//! names an id that is not known, or whose identity file no longer names it (detailed design 13, "Finding a
//! design"), where reflow2 reads them for every design it opens.
//!
//! The argument is always an id. A path, or a segment that climbs out of the folder, is refused as an id that names
//! nothing, before the folder is read, as in reflow2: there is no route in by a path.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::making;

/// Why an id was not found in the folder, in reflow2's words (`registry.rs`, `AttachError`, and the belt in
/// `registry_http.rs`, `service_for`). Each is answered 404: "no such design", never "try again".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotFound {
    /// The id has the shape of a path: refused as reflow2 refuses it, before anything is read.
    NotAnId(String),
    /// No identity file under the folder names the id.
    Unknown {
        /// The id asked for.
        requested: String,
        /// How many stores were found under the folder and are not served.
        unserved: usize,
    },
    /// An identity file under the folder names the id, and its store is not there.
    StoreMissing {
        /// The id asked for.
        requested: String,
        /// Where the store should be.
        store: String,
    },
}

impl NotFound {
    /// What the caller is told, in reflow2's words.
    pub fn words(&self) -> String {
        match self {
            NotFound::NotAnId(id) => format!(
                "'{id}' is not a design id. Designs are named by graph_id, never by path — the registry maps the \
                 id to a path under its root, and a path is refused exactly as an unknown id is."
            ),
            NotFound::Unknown {
                requested,
                unserved,
            } => {
                let mut words = format!(
                    "no design named `{requested}` is registered here. A session names a design by its graph_id, \
                     and a filesystem path is not an alternative route in — list what this server holds and name \
                     one of those."
                );
                if let Some(note) = unserved_note(*unserved) {
                    words.push(' ');
                    words.push_str(&note);
                }
                words
            }
            NotFound::StoreMissing { requested, store } => format!(
                "design `{requested}` is named by an identity file under this root, but its store is not here \
                 ({store} does not exist). It is NOT opened: opening would create an empty store under that id and \
                 serve the design as empty while its data is somewhere else. {REMEDY_STORE_MISSING}"
            ),
        }
    }
}

/// The sentence an unknown id's refusal adds when stores were found and not served, so "not here" is never said of
/// a design that is here and broken (reflow2's `unserved_note`). reflow2 also lists them on a GET of `/`; here no
/// list of designs is given to a request (interface 12, decided on 2026-12-02), so the sentence names the log only.
fn unserved_note(n: usize) -> Option<String> {
    (n > 0).then(|| {
        format!(
            "This server also found {n} store{s} under its root that it cannot serve, listed with why in its \
             startup log. If the design you expect is one of them, that is why it is not reachable.",
            s = if n == 1 { "" } else { "s" }
        )
    })
}

const REMEDY_IDENTITY_MISSING: &str = "The identity file (graph.id.json) is a SIBLING of the store, not inside \
     it. If this is a container, the usual cause is a volume mounted at the store directory (…/.reflow2/graph) \
     instead of its parent (…/.reflow2) — mount the parent. Otherwise restore graph.id.json from a backup, beside \
     the store it belongs to. The root is re-read on every request, so the design is served as soon as its \
     identity is back, with no restart.";
const REMEDY_IDENTITY_UNREADABLE: &str = "Restore graph.id.json from a backup, beside the store it belongs to. \
     flo2-core will not guess which design this is.";
const REMEDY_STORE_MISSING: &str = "The store (…/.reflow2/graph) is a SIBLING of the identity file. If this is a \
     container, check that the volume holding the store is mounted; otherwise restore the store from a backup, \
     beside its identity file.";

/// What is wrong with a store found under the folder and not served (reflow2's `UnservedKind`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrong {
    /// A store is there with no identity file beside it.
    IdentityMissing,
    /// An identity file is there and cannot be read, with why.
    IdentityUnreadable(String),
    /// An identity file names this design, and the store it names is gone.
    StoreMissing {
        /// The id the file names.
        graph_id: String,
        /// The name the file gives.
        label: String,
    },
}

/// A store found under the folder that is not served, and why (reflow2's `Unserved`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unserved {
    /// The folder under the root that holds it.
    pub dir: PathBuf,
    /// What is wrong.
    pub wrong: Wrong,
}

impl Unserved {
    /// One line: where it is, what is wrong, what was read there, and what would fix it (reflow2's `sentence`,
    /// with `describe_at`'s reading).
    pub fn sentence(&self) -> String {
        let (what, reading, remedy) = match &self.wrong {
            Wrong::IdentityMissing => (
                "a store with no identity file (graph.id.json) beside it".to_string(),
                "a store is here with no identity beside it. Which design it holds cannot be answered without \
                 opening it, and opening would MINT an identity — so it is reported unnamed rather than named by \
                 the act of asking."
                    .to_string(),
                REMEDY_IDENTITY_MISSING,
            ),
            Wrong::IdentityUnreadable(why) => (
                "a store whose identity file (graph.id.json) cannot be read".to_string(),
                format!(
                    "something is here but its identity file cannot be read ({why}). Do NOT start a new design at \
                     this path until that is resolved."
                ),
                REMEDY_IDENTITY_UNREADABLE,
            ),
            Wrong::StoreMissing { graph_id, label } => (
                format!("an identity file naming design {graph_id}, whose store is not here"),
                format!(
                    "holds the design '{label}' ({graph_id}) — identity recorded, but the store itself is not here"
                ),
                REMEDY_STORE_MISSING,
            ),
        };
        format!("{}: {what} — {reading} {remedy}", self.dir.display())
    }
}

/// What one read of the folder found: each design by its id, and each store found and not served.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// The store of each design, by the id its identity file names.
    pub by_id: BTreeMap<String, PathBuf>,
    /// The stores found and not served, each with why.
    pub unserved: Vec<Unserved>,
}

/// Where the store of the design in `dir` is: `<dir>/.reflow2/graph`, reflow2's hosted layout.
pub fn store_under(dir: &Path) -> PathBuf {
    dir.join(".reflow2").join("graph")
}

/// Read every design directly under `root`, without opening any store (reflow2's `discover`). A folder that holds
/// nothing of a design is passed over; one that holds part of one is kept, with why, and never opened.
pub fn read(root: &Path) -> Found {
    let mut found = Found::default();
    let Ok(entries) = std::fs::read_dir(root) else {
        return found;
    };
    let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    dirs.sort();
    for dir in dirs {
        let store = store_under(&dir);
        // reflow2's rule for a store that is there: its path exists (`opening::store_exists`).
        let store_there = store.exists();
        let wrong = match making::read(&store) {
            Ok(Some(file)) if store_there => {
                // Two folders naming one id: the last, in the order read, is the one served, as in reflow2's map.
                // flo2.io never makes two, since every id is minted.
                found.by_id.insert(file.graph_id, store);
                continue;
            }
            Ok(Some(file)) => Wrong::StoreMissing {
                graph_id: file.graph_id,
                label: file.label,
            },
            Ok(None) if store_there => Wrong::IdentityMissing,
            Ok(None) => continue,
            Err(e) => Wrong::IdentityUnreadable(e.to_string()),
        };
        found.unserved.push(Unserved { dir, wrong });
    }
    found
}

/// Whether `id` has the shape of a path, which no design id has (reflow2's belt, `service_for`): a separator, or a
/// segment that names the folder or its parent.
pub fn is_a_path(id: &str) -> bool {
    id.contains('/') || id.contains('\\') || id == ".." || id == "."
}

/// The longest id looked up: the rule flo2.io's gateway keeps for a design's id (interface 12, section 5).
pub const LONGEST_ID: usize = 128;

/// Whether `id` keeps the rule flo2.io's gateway keeps: 1 to 128 letters, digits, `-` or `_` (detailed design 13,
/// section 3, "A request, hosted", layer 4). An id outside it is not looked up.
pub fn keeps_the_rule(id: &str) -> bool {
    (1..=LONGEST_ID).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The folder of designs, with what is known of it.
#[derive(Debug)]
pub struct Folder {
    root: PathBuf,
    /// The store of each design found so far, by its id.
    known: Mutex<HashMap<String, PathBuf>>,
    /// How many stores the last read found and does not serve; `None` before the first read.
    unserved: Mutex<Option<usize>>,
}

impl Folder {
    /// The folder at `root`, not read yet.
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            known: Mutex::new(HashMap::new()),
            unserved: Mutex::new(None),
        }
    }

    /// The store of the design `id` names. A known id whose identity file still names it is answered without
    /// reading the folder; any other is looked for in a new read of it. An id with the shape of a path is refused
    /// as reflow2 refuses it, and one outside the gateway's rule ([`keeps_the_rule`]) is refused in the words of an
    /// unknown id, which reflow2 gives it, without being looked for: the folder is read for it only to count what
    /// is found and not served, and only when it has never been read.
    pub fn find(&self, id: &str) -> Result<PathBuf, NotFound> {
        if is_a_path(id) {
            return Err(NotFound::NotAnId(id.to_string()));
        }
        if !keeps_the_rule(id) {
            let known = *self.unserved.lock().unwrap_or_else(PoisonError::into_inner);
            let unserved = known.unwrap_or_else(|| {
                let found = read(&self.root);
                self.remember(&found);
                found.unserved.len()
            });
            return Err(NotFound::Unknown {
                requested: id.to_string(),
                unserved,
            });
        }
        let cached = self
            .known
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .cloned();
        if let Some(store) = cached
            && store.exists()
            && matches!(making::read(&store), Ok(Some(file)) if file.graph_id == id)
        {
            return Ok(store);
        }
        let found = read(&self.root);
        let answer = match found.by_id.get(id) {
            Some(store) => Ok(store.clone()),
            None => Err(found
                .unserved
                .iter()
                .find_map(|u| match &u.wrong {
                    Wrong::StoreMissing { graph_id, .. } if graph_id == id => {
                        Some(NotFound::StoreMissing {
                            requested: id.to_string(),
                            store: store_under(&u.dir).display().to_string(),
                        })
                    }
                    _ => None,
                })
                .unwrap_or(NotFound::Unknown {
                    requested: id.to_string(),
                    unserved: found.unserved.len(),
                })),
        };
        self.remember(&found);
        answer
    }

    /// Keep what a read of the folder found.
    fn remember(&self, found: &Found) {
        *self.known.lock().unwrap_or_else(PoisonError::into_inner) = found
            .by_id
            .iter()
            .map(|(id, store)| (id.clone(), store.clone()))
            .collect();
        *self.unserved.lock().unwrap_or_else(PoisonError::into_inner) = Some(found.unserved.len());
    }
}

/// What the operator is told at start of what is under the folder, in reflow2's words and order: each store found
/// and not served, then what is served (reflow2's `main.rs`, the `--registry-root` way).
pub fn startup_lines(root: &Path) -> Vec<String> {
    let found = read(root);
    let root = root.display();
    let mut lines: Vec<String> = found
        .unserved
        .iter()
        .map(|u| {
            format!(
                "flo2-core: WARNING — found under {root} and NOT served: {}",
                u.sentence()
            )
        })
        .collect();
    let ids: Vec<&str> = found.by_id.keys().map(String::as_str).collect();
    lines.push(if ids.is_empty() && found.unserved.is_empty() {
        format!(
            "flo2-core: WARNING — no designs found under {root}. Serving anyway: the root is re-read on every \
             request, so a design created there later is reachable without a restart. A design is a directory \
             containing a flo2-core store."
        )
    } else if ids.is_empty() {
        format!(
            "flo2-core: WARNING — nothing under {root} can be served: {} store(s) were found and are not served \
             (named above, each with its remedy). Serving anyway: the root is re-read on every request, so each is \
             reachable as soon as it is repaired, without a restart.",
            found.unserved.len()
        )
    } else {
        format!(
            "flo2-core: serving {} design(s) from {root} — {}",
            ids.len(),
            ids.join(", ")
        )
    });
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("flo2-core-folder-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A design's files as flo2.io leaves them, with a stand-in for the store: finding never opens one.
    fn design(root: &Path, dir: &str, id: &str) -> PathBuf {
        let store = store_under(&root.join(dir));
        std::fs::create_dir_all(&store).unwrap();
        making::write_once(&store, &making::from_record(id, dir)).unwrap();
        store
    }

    #[test]
    fn a_design_is_found_by_the_id_its_identity_file_names() {
        let root = scratch("found");
        let a = design(&root, "first", "aaaaaaaaaaaaaaaa");
        let b = design(&root, "second", "bbbbbbbbbbbbbbbb");
        let folder = Folder::new(root.clone());
        assert_eq!(folder.find("aaaaaaaaaaaaaaaa").unwrap(), a);
        assert_eq!(folder.find("bbbbbbbbbbbbbbbb").unwrap(), b);
        // The folder's name is not the id.
        assert!(matches!(
            folder.find("first"),
            Err(NotFound::Unknown { .. })
        ));
        // A design made after the folder was read is found without a restart.
        let c = design(&root, "third", "cccccccccccccccc");
        assert_eq!(folder.find("cccccccccccccccc").unwrap(), c);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_path_is_refused_as_reflow2_refuses_it_and_an_unknown_id_names_nothing_that_exists() {
        let root = scratch("refused");
        design(&root, "first", "aaaaaaaaaaaaaaaa");
        let folder = Folder::new(root.join("first"));
        for path in ["..", ".", "../first", "first/.reflow2", "a\\b"] {
            let refused = folder.find(path).unwrap_err();
            assert_eq!(refused, NotFound::NotAnId(path.to_string()));
            assert_eq!(
                refused.words(),
                format!(
                    "'{path}' is not a design id. Designs are named by graph_id, never by path — the registry \
                     maps the id to a path under its root, and a path is refused exactly as an unknown id is."
                )
            );
        }
        // A real design outside the folder is refused as one that was made up.
        let unknown = folder.find("aaaaaaaaaaaaaaaa").unwrap_err();
        assert_eq!(
            unknown.words(),
            "no design named `aaaaaaaaaaaaaaaa` is registered here. A session names a design by its graph_id, and \
             a filesystem path is not an alternative route in — list what this server holds and name one of those."
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_id_outside_the_gateways_rule_is_not_looked_for_and_is_answered_as_an_unknown_id() {
        let root = scratch("rule");
        // An identity file naming an id outside the rule: the folder holds it, and it is never looked for.
        design(&root, "odd", "has.a.dot");
        std::fs::create_dir_all(store_under(&root.join("nameless"))).unwrap();
        let longest = "a".repeat(LONGEST_ID);
        let too_long = "a".repeat(LONGEST_ID + 1);
        for kept in [
            "a",
            "0123456789abcdef",
            "with-dash_and_UNDERSCORE",
            longest.as_str(),
        ] {
            assert!(keeps_the_rule(kept), "{kept}");
        }
        for broken in [
            "",
            "has.a.dot",
            "space here",
            "é",
            "a%2Fb",
            too_long.as_str(),
        ] {
            assert!(!keeps_the_rule(broken), "{broken}");
        }
        let folder = Folder::new(root.clone());
        let refused = folder.find("has.a.dot").unwrap_err();
        assert_eq!(
            refused,
            NotFound::Unknown {
                requested: "has.a.dot".to_string(),
                unserved: 1
            },
            "reflow2's words for an id it does not hold, with what is found and not served counted"
        );
        assert!(matches!(
            folder.find(&too_long),
            Err(NotFound::Unknown { .. })
        ));
        // A path is still refused as a path.
        assert_eq!(
            folder.find("..").unwrap_err(),
            NotFound::NotAnId("..".to_string())
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_store_found_and_not_served_is_named_and_never_dropped() {
        let root = scratch("unserved");
        design(&root, "good", "aaaaaaaaaaaaaaaa");
        // A store with no identity file.
        std::fs::create_dir_all(store_under(&root.join("nameless"))).unwrap();
        // An identity file whose store is gone.
        let gone = design(&root, "gone", "dddddddddddddddd");
        std::fs::remove_dir_all(&gone).unwrap();
        // A folder with nothing of a design in it is passed over.
        std::fs::create_dir_all(root.join("empty")).unwrap();
        let found = read(&root);
        assert_eq!(found.by_id.keys().collect::<Vec<_>>(), ["aaaaaaaaaaaaaaaa"]);
        assert_eq!(found.unserved.len(), 2, "{found:#?}");
        let folder = Folder::new(root.clone());
        let missing = folder.find("dddddddddddddddd").unwrap_err();
        assert!(matches!(missing, NotFound::StoreMissing { .. }));
        assert!(missing.words().starts_with(
            "design `dddddddddddddddd` is named by an identity file under this root, but its store is not here"
        ));
        let unknown = folder.find("eeeeeeeeeeeeeeee").unwrap_err().words();
        assert!(
            unknown.ends_with(
                "This server also found 2 stores under its root that it cannot serve, listed with why in its \
                 startup log. If the design you expect is one of them, that is why it is not reachable."
            ),
            "{unknown}"
        );
        let lines = startup_lines(&root);
        assert_eq!(lines.len(), 3, "{lines:#?}");
        assert!(
            lines[0].contains("NOT served: ") && lines[0].contains("gone"),
            "{lines:#?}"
        );
        assert!(lines[1].contains("a store with no identity file (graph.id.json) beside it"));
        assert!(lines[2].starts_with("flo2-core: serving 1 design(s) from "));
        assert!(lines[2].ends_with(" — aaaaaaaaaaaaaaaa"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_known_id_whose_file_now_names_another_is_looked_for_again() {
        let root = scratch("moved");
        let store = design(&root, "first", "aaaaaaaaaaaaaaaa");
        let folder = Folder::new(root.clone());
        assert_eq!(folder.find("aaaaaaaaaaaaaaaa").unwrap(), store);
        // flo2.io moves a design to its trash by moving its folder.
        std::fs::rename(root.join("first"), root.join("moved")).unwrap();
        assert_eq!(
            folder.find("aaaaaaaaaaaaaaaa").unwrap(),
            store_under(&root.join("moved"))
        );
        std::fs::remove_dir_all(root.join("moved")).unwrap();
        assert!(matches!(
            folder.find("aaaaaaaaaaaaaaaa"),
            Err(NotFound::Unknown { .. })
        ));
        assert_eq!(startup_lines(&root).len(), 1);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn what_climbs_or_names_a_folder_is_a_path_and_an_id_with_a_dot_is_not() {
        for path in ["..", ".", "a/b", "/a", "a\\b"] {
            assert!(is_a_path(path), "{path}");
        }
        for id in ["0123456789abcdef", "has.a.dot", "...", ""] {
            assert!(!is_a_path(id), "{id}");
        }
    }
}
