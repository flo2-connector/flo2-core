//! What is at the path of an export on a person's own machine: one file that holds the whole design, or a folder that
//! holds it as one file for each record and each link, which reflow2 0.105.0 writes too (interface 8, section 3;
//! detailed design 13, file `export_files.rs`; build 8, step 12). Here it is looked at, by which a change of it is
//! noticed, and read into a document; `exports.rs` says when, and keeps what was read.
//!
//! **A folder is looked at file by file.** Its own time moves when a file in it is added, taken away or replaced, and
//! not when one is written in place, so a look asks the system about every file: its place, its size, its two times and
//! which file it is, taken together into one mark. No file is opened for it.
//!
//! **What is read of a folder** is what reflow2 reads (`crates/reflow2-mcp/src/saved_design.rs`, `read_items` and
//! `walk`): `design.json`, and every file under `nodes` and `edges`, in the order of their names, whose folders are
//! walked down. A name that begins with a dot is passed over, and nothing else in the folder is looked at. A link is
//! followed, to a file and to a folder. reflow2 has none of the bounds of [`Most`], and opens a pipe and waits.

use std::fs::{File, Metadata};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use callpath::session::Stop;
use hub::finder::{NotALayout, Unread};

use crate::below::Below;

/// The file that names the design a folder holds.
const STAMP: &str = "design.json";
/// The folders of its records and of its links.
const ITEMS: [&str; 2] = ["nodes", "edges"];

/// The most that is read of an export.
#[derive(Debug, Clone, Copy)]
pub struct Most {
    /// Bytes: of the file, or of a folder's files together.
    pub bytes: u64,
    /// Of a folder, files and folders in it, whatever their names.
    pub files: usize,
    /// Of a folder, how deep under `nodes` and `edges` folders are walked down. reflow2 writes them one deep.
    pub deep: usize,
}

/// What the system says of an export, by which a change of it is noticed.
#[derive(Debug, Clone)]
pub struct Mark {
    /// How large it is; of a folder, its files together.
    pub bytes: u64,
    /// When it was last written; of a folder, the latest of all in it.
    changed: Option<SystemTime>,
    /// On Unix, when its content or its record last changed, and which file it is: a file put in another's place has the
    /// times it came with. Of a folder, the latest of all in it, and which folder it is.
    record: (i64, i64, u64, u64),
    /// Of a folder, every file in it with its place and its own mark, taken together.
    files: Option<u64>,
}

impl PartialEq for Mark {
    /// Of a folder, its files say it all: its latest time moves too for a name in it that is passed over.
    fn eq(&self, other: &Self) -> bool {
        (self.bytes, self.files) == (other.bytes, other.files)
            && (self.files.is_some()
                || (self.changed, self.record) == (other.changed, other.record))
    }
}

impl Eq for Mark {}

impl Mark {
    fn of(meta: &Metadata) -> Self {
        #[cfg(unix)]
        let record = {
            use std::os::unix::fs::MetadataExt as _;
            (meta.ctime(), meta.ctime_nsec(), meta.dev(), meta.ino())
        };
        #[cfg(not(unix))]
        let record = (0, 0, 0, 0);
        Self {
            bytes: meta.len(),
            changed: meta.modified().ok(),
            record,
            files: None,
        }
    }

    /// Whether it had been still for `settles` when it was read at `read`: any later change shows.
    pub fn still(&self, read: SystemTime, settles: Duration) -> bool {
        let since = |then: SystemTime| read.duration_since(then).is_ok_and(|d| d >= settles);
        let (seconds, nanos, ..) = self.record;
        let recorded = UNIX_EPOCH
            + Duration::new(
                u64::try_from(seconds).unwrap_or_default(),
                u32::try_from(nanos).unwrap_or_default(),
            );
        self.changed.is_some_and(since) && (cfg!(not(unix)) || since(recorded))
    }

    /// Take the times of one thing in this folder.
    fn or_later(&mut self, one: &Self) {
        self.changed = self.changed.max(one.changed);
        let (.., device, folder) = self.record;
        let later = (self.record.0, self.record.1).max((one.record.0, one.record.1));
        self.record = (later.0, later.1, device, folder);
    }
}

/// An export as it was looked at.
#[derive(Debug)]
pub struct Seen {
    pub mark: Mark,
    folder: Option<Folder>,
}

/// What a folder holds of a design, in the order it is read.
#[derive(Debug)]
struct Folder {
    named: bool,
    items: Vec<(PathBuf, Is)>,
}

/// What is at a place in a folder.
#[derive(Debug)]
enum Is {
    /// A file; or what could not be looked at, which says why when it is opened.
    AFile,
    /// A pipe, a socket or a device.
    NotAFile,
    /// A folder that could not be listed, and why.
    NotListed(String),
}

/// Look at what is at `at`, and open no file. Nothing there, or a link to nothing, is an export missing; a pipe or a
/// device is not read, since a read of one may not end.
pub fn look(at: &Path, most: Most, stop: &Stop) -> Result<Seen, Unread> {
    match std::fs::metadata(at) {
        Ok(meta) if meta.is_file() => Ok(Seen {
            mark: Mark::of(&meta),
            folder: None,
        }),
        Ok(meta) if meta.is_dir() => Walk::over(at, &meta, most, stop),
        Ok(_) => Err(Unread::NotAFile),
        // reflow2 asks whether the path exists, and any failure to say so is a no.
        Err(_) => Err(Unread::Missing),
    }
}

/// A look at a folder, on its way.
struct Walk<'a> {
    at: &'a Path,
    most: Most,
    stop: &'a Stop,
    mark: Mark,
    all: DefaultHasher,
    looked_at: usize,
    items: Vec<(PathBuf, Is)>,
}

impl<'a> Walk<'a> {
    fn over(at: &'a Path, meta: &Metadata, most: Most, stop: &'a Stop) -> Result<Seen, Unread> {
        // The folder's own times say nothing: what else is in it is not the design's.
        let mark = Mark {
            bytes: 0,
            changed: Some(UNIX_EPOCH),
            record: {
                let (.., device, folder) = Mark::of(meta).record;
                (0, 0, device, folder)
            },
            files: None,
        };
        let mut walk = Self {
            at,
            most,
            stop,
            mark,
            all: DefaultHasher::new(),
            looked_at: 0,
            items: Vec::new(),
        };
        let named = std::fs::metadata(at.join(STAMP)).ok();
        walk.take(Path::new(STAMP), named.as_ref());
        if named.as_ref().is_some_and(|meta| !openable(meta)) {
            return Err(Unread::NotALayout(NotALayout::NotAFile(STAMP.into())));
        }
        for top in ITEMS {
            if let Ok(meta) = std::fs::metadata(at.join(top)) {
                walk.mark.or_later(&Mark::of(&meta));
                walk.list(PathBuf::from(top), 0)?;
            }
        }
        let mut mark = walk.mark;
        if mark.bytes > most.bytes {
            return Err(Unread::TooLarge {
                bytes: mark.bytes,
                most: most.bytes,
            });
        }
        mark.files = Some(walk.all.finish());
        Ok(Seen {
            mark,
            folder: Some(Folder {
                named: named.is_some(),
                items: walk.items,
            }),
        })
    }

    /// Take the file at `place` into the mark; without `meta`, it could not be looked at.
    fn take(&mut self, place: &Path, meta: Option<&Metadata>) {
        place.as_os_str().hash(&mut self.all);
        meta.is_some().hash(&mut self.all);
        if let Some(meta) = meta {
            let one = Mark::of(meta);
            (one.bytes, one.changed, one.record).hash(&mut self.all);
            self.mark.bytes = self.mark.bytes.saturating_add(one.bytes);
            self.mark.or_later(&one);
        }
    }

    /// Everything in the folder at `place`, which is `deep` under the first, by name.
    fn list(&mut self, place: PathBuf, deep: usize) -> Result<(), Unread> {
        if deep > self.most.deep {
            return Err(Unread::NotALayout(NotALayout::TooDeep {
                most: self.most.deep,
                place: said(&place),
            }));
        }
        let mut found = Vec::new();
        let listed = std::fs::read_dir(self.at.join(&place)).and_then(|entries| {
            for entry in entries {
                let entry = entry?;
                self.looked_at += 1;
                if self.looked_at > self.most.files || self.stop.is_raised() {
                    break;
                }
                let name = entry.file_name();
                if !name.to_str().is_some_and(|name| name.starts_with('.')) {
                    found.push((name, entry));
                }
            }
            Ok(())
        });
        if self.stop.is_raised() {
            return Err(Unread::Stopped);
        }
        if self.looked_at > self.most.files {
            return Err(Unread::NotALayout(NotALayout::TooMany {
                most: self.most.files,
            }));
        }
        if let Err(why) = listed {
            self.take(&place, None);
            self.items.push((place, Is::NotListed(why.to_string())));
            return Ok(());
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, entry) in found {
            if self.stop.is_raised() {
                return Err(Unread::Stopped);
            }
            let place = place.join(name);
            // What an entry says of itself is of a link and not of what it leads to.
            let meta = match entry.metadata() {
                Ok(meta) if meta.is_symlink() => std::fs::metadata(self.at.join(&place)),
                meta => meta,
            };
            match meta {
                Ok(meta) if meta.is_dir() => {
                    self.mark.or_later(&Mark::of(&meta));
                    self.list(place, deep + 1)?;
                }
                meta => {
                    let meta = meta.ok();
                    self.take(&place, meta.as_ref());
                    let is = match meta {
                        Some(meta) if !openable(&meta) => Is::NotAFile,
                        _ => Is::AFile,
                    };
                    self.items.push((place, is));
                }
            }
        }
        Ok(())
    }
}

/// Whether an open of it ends: of a folder it does, and says that it is one.
fn openable(meta: &Metadata) -> bool {
    meta.is_file() || meta.is_dir()
}

/// A place in a folder, as reflow2 writes it.
fn said(place: &Path) -> String {
    place.to_string_lossy().replace('\\', "/")
}

impl Seen {
    /// Whether the design is one file for each record and each link.
    pub fn is_a_folder(&self) -> bool {
        self.folder.is_some()
    }

    /// The document at `at`, of which at most `most` bytes are read, and nothing more once the call is stopped.
    pub fn read<B: Below>(
        &self,
        below: &B,
        at: &Path,
        most: u64,
        stop: &Stop,
    ) -> Result<B::Export, Unread> {
        match &self.folder {
            None => read_a_file(below, at, self.mark.bytes, most),
            Some(folder) => folder.read(below, at, most, stop),
        }
    }
}

/// The document of the file at `at`, of so many `bytes` when it was looked at.
fn read_a_file<B: Below>(below: &B, at: &Path, bytes: u64, most: u64) -> Result<B::Export, Unread> {
    let could_not = |e: std::io::Error| Unread::CouldNot(e.to_string());
    if bytes > most {
        return Err(Unread::TooLarge { bytes, most });
    }
    let mut text = String::new();
    // One byte more than may be read is asked for, so a file that has grown since is known to be too large.
    File::open(at)
        .map_err(could_not)?
        .take(most.saturating_add(1))
        .read_to_string(&mut text)
        .map_err(could_not)?;
    let bytes = text.len() as u64;
    if bytes > most {
        return Err(Unread::TooLarge { bytes, most });
    }
    below.read_export(&text).map_err(Unread::NotAnExport)
}

impl Folder {
    /// The document of its files, or the first thing wrong, in the order reflow2 finds it.
    fn read<B: Below>(
        &self,
        below: &B,
        at: &Path,
        most: u64,
        stop: &Stop,
    ) -> Result<B::Export, Unread> {
        let not = |why| Unread::NotALayout(why);
        let mut read = 0;
        let mut content = Vec::new();
        let mut hold = |place: &Path, content: &mut Vec<u8>| {
            if stop.is_raised() {
                return Err(Unread::Stopped);
            }
            content.clear();
            let left = most.saturating_sub(read);
            read += File::open(at.join(place))
                .and_then(|file| file.take(left.saturating_add(1)).read_to_end(content))
                .map_err(|e| {
                    not(NotALayout::CouldNot {
                        act: "read",
                        place: said(place),
                        why: e.to_string(),
                    })
                })? as u64;
            if read > most {
                return Err(Unread::TooLarge { bytes: read, most });
            }
            Ok(())
        };
        let mut files = B::ExportFiles::default();
        if self.named {
            hold(Path::new(STAMP), &mut content)?;
            below
                .name_export(&mut files, &content)
                .map_err(|e| not(NotALayout::NotAStamp(e)))?;
        }
        for (place, is) in &self.items {
            if let Is::NotListed(why) = is {
                return Err(not(NotALayout::CouldNot {
                    act: "list",
                    place: said(place),
                    why: why.clone(),
                }));
            }
            let name = said(place);
            if !name.ends_with(".json") {
                return Err(not(NotALayout::NotAnItemFile(name)));
            }
            if matches!(is, Is::NotAFile) {
                return Err(not(NotALayout::NotAFile(name)));
            }
            hold(place, &mut content)?;
            below
                .add_to_export(&mut files, &name, &content)
                .map_err(|e| not(NotALayout::NotAnItem(e)))?;
        }
        if !self.named {
            return Err(not(NotALayout::NoStamp));
        }
        below
            .export_of(files)
            .map_err(|e| not(NotALayout::NotOneDesign(e)))
    }
}
