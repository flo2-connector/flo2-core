//! How the file a design was last exported to stands to it, on a person's own machine: the field `exported_file` of
//! `loop_status` (interface 10, section 11; reported from use as F-002, 2026-12-29). The note beside the store, the
//! field's shape and every sentence in it are here, each once.
//!
//! Where people share a design by an export kept with their project, a write leaves that file behind, and nothing said
//! so. `export_graph` with a `path`, and `import_graph` of the whole of one, leave a note beside the store: which file,
//! and the fingerprint of what it held. The loop's reading works out the file's fingerprint and the design's as they
//! are now, and the three tell a design that moved from a file somebody else changed. Times are left out of all three:
//! a file made with `stamps` holds the same design. Nothing is exported by this.
//!
//! **Which file is followed.** The last one, but a file outside the design's own folder never takes the place of one
//! inside it: a copy made elsewhere is a copy, and the project's file is the one others read.

use std::path::{Path, PathBuf};

use exchange::ExportDocument;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::below::Below;
use crate::served::{Files, GivenOf, Session};

/// The field of `loop_status`' reply.
pub(crate) const FIELD: &str = "exported_file";

const CURRENT: &str = "The file holds this design as it is now.";
const BEHIND: &str = "The design has changed since this file was written, so whoever reads the file does not see it: `clean` is \
                      false. Call `export_graph` with this `path` and `overwrite` true.";
const CHANGED: &str = "Something other than this design changed the file, a pull for example, and what it holds now is not in \
                       this design. Call `import_graph` with this `path` and `merge` true.";
const CHANGED_AND_BEHIND: &str = "Something other than this design changed the file, and the design has changed too, so each may hold \
                                  what the other does not: `clean` is false. Call `import_graph` with this `path` and `merge` true, \
                                  then `export_graph` with it and `overwrite` true.";
const MISSING: &str = "The file this design was last exported to is not there. If it was moved, export to its new place, and that \
                       one is followed.";
const UNREADABLE: &str = "The file is there and does not read as an export: a merge left half done, for example. Whether it holds \
                          this design is not known, so `clean` is false.";

/// What is kept beside the store.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Note {
    /// Where the file is: from the design's own folder when it is in it, so a project moved whole is followed.
    path: PathBuf,
    /// The fingerprint of what the file held, its times left out.
    content_hash: String,
}

/// The file at `target` holds `document` now: note it. A note that cannot be written is let go, and the one before it
/// stays, so the loop's reading says too much and never that all is well.
pub(crate) fn note(session: &Session, target: &Path, document: ExportDocument) {
    let Some(at) = &session.export_note else {
        return;
    };
    let own = own_folder(session);
    let target = std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    let path = match own.as_deref().and_then(|own| target.strip_prefix(own).ok()) {
        Some(inside) => inside.to_path_buf(),
        None => target,
    };
    if path.is_absolute() && read(at).is_some_and(|before| before.path.is_relative()) {
        return;
    }
    let note = Note {
        path,
        content_hash: document.hash_without_times(),
    };
    if let Ok(text) = serde_json::to_string(&note) {
        let _ = std::fs::write(at, text + "\n");
    }
}

/// The file at `target` was taken in whole: note what it held, when it is the file followed, or none is yet and it is
/// in the design's own folder. A file from elsewhere is somebody's to bring in and not this design's to keep.
pub(crate) fn note_taken_in(session: &Session, target: &Path, document: ExportDocument) {
    let (Some(at), Some(own)) = (&session.export_note, own_folder(session)) else {
        return;
    };
    let Ok(target) = std::fs::canonicalize(target) else {
        return;
    };
    let ours = match read(at) {
        Some(before) => std::fs::canonicalize(own.join(before.path)).is_ok_and(|p| p == target),
        None => target.starts_with(&own),
    };
    if ours {
        note(session, &target, document);
    }
}

fn own_folder(session: &Session) -> Option<PathBuf> {
    let own = session.design_folder.as_ref()?;
    // The folder of a store at a relative place is named by nothing at all.
    let own = if own.as_os_str().is_empty() {
        Path::new(".")
    } else {
        own
    };
    std::fs::canonicalize(own).ok()
}

fn read(at: &Path) -> Option<Note> {
    serde_json::from_str(&std::fs::read_to_string(at).ok()?).ok()
}

/// The field for `loop_status`; none where no path is served, or the design was never exported to a file.
pub(crate) fn on_the_loop<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
) -> Result<Option<Value>, exchange::ExchangeError> {
    if given.files == Files::NotServed {
        return Ok(None);
    }
    let Some(note) = given.session.export_note.as_deref().and_then(read) else {
        return Ok(None);
    };
    let at = own_folder(&given.session)
        .unwrap_or_default()
        .join(&note.path);
    let there = match std::fs::read_to_string(&at) {
        Ok(text) => ExportDocument::from_text(&text)
            .map(ExportDocument::hash_without_times)
            .map_err(|_| ("unreadable", UNREADABLE)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(("missing", MISSING)),
        Err(_) => Err(("unreadable", UNREADABLE)),
    };
    let (standing, says) = match there {
        Err(why) => why,
        Ok(there) => {
            let here = B::export(view, &given.design.id, false)?.hash_without_times();
            standing(&here, &there, &note.content_hash)
        }
    };
    let mut field = json!({"path": note.path, "standing": standing, "says": says});
    if !matches!(standing, "current" | "changed" | "missing") {
        field["reads_clean"] = json!(false);
    }
    Ok(Some(field))
}

/// How the file stands to the design, by the fingerprints of the design now, the file now, and the file as noted.
fn standing(here: &str, there: &str, noted: &str) -> (&'static str, &'static str) {
    if here == there {
        ("current", CURRENT)
    } else if there == noted {
        ("behind", BEHIND)
    } else if here == noted {
        ("changed", CHANGED)
    } else {
        ("changed_and_behind", CHANGED_AND_BEHIND)
    }
}

/// How the file stands to the design, in the field's one word.
pub(crate) fn standing_of(field: &Value) -> &Value {
    &field["standing"]
}

/// Whether the field keeps the design from reading clean.
pub(crate) fn is_owed(field: Option<&Value>) -> bool {
    field.is_some_and(|f| f.get("reads_clean").is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_fingerprints_tell_the_four_standings_apart() {
        assert_eq!(standing("a", "a", "z").0, "current");
        assert_eq!(standing("b", "a", "a").0, "behind");
        assert_eq!(standing("a", "b", "a").0, "changed");
        assert_eq!(standing("b", "c", "a").0, "changed_and_behind");
    }

    #[test]
    fn the_sentences_are_the_interfaces_word_for_word() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/interfaces/10-the-tools-as-a-client-sees-them.md");
        let document = std::fs::read_to_string(path).expect("interface 10 reads");
        for sentence in [
            CURRENT,
            BEHIND,
            CHANGED,
            CHANGED_AND_BEHIND,
            MISSING,
            UNREADABLE,
        ] {
            assert!(document.contains(&format!("\n{sentence}\n")), "{sentence}");
        }
    }
}
