//! The designs a design pins, read from their exports on a person's own machine (interface 8, sections 2 and 5;
//! detailed design 13, file `exports.rs`; build 8, step 12): the finder of a call there, and what is kept of the
//! exports it read, so one that has not changed is not read again on the next call. An export is a file, or a folder
//! that holds the design as one file for each record and link; `export_files.rs` looks at either and reads it.
//!
//! **Reading only.** A file is opened to be read, and nothing of a pinned design is ever written: the design made of
//! one is in memory, `callpath` runs only reads on it, and nobody closes it to a disk. A path is read from the design's
//! own folder, and where nothing is there from the session's working folder, as reflow2 reads it against its own
//! (`callpath::Folders`); a link is followed. Hosted, none of this is made: `session.rs` supplies the finder there, and it
//! opens no path.
//!
//! **What is kept, and for how long.** Of each export read: what a watch needs of it (its design's id, its fingerprint
//! and the ids of its records), and, once a call was aimed at it or searched it, the design itself, open in memory. An
//! export is looked at on every ask, and read again when anything the system says of it has moved: its size, its two
//! times, or which file it is; of a folder, that of any file in it, or which files they are. One changed within
//! [`SETTLES`] of being read is read again whatever they say, since a second change inside one tick of a clock shows in
//! none of them. At most [`MOST_FILES`] exports are remembered, and designs are kept open for at most [`MOST_KEPT`]
//! bytes of files: past that a design is read for its call and let go. One not asked for in [`UNUSED`] gives up its
//! room, and all are let go with the design that pins them.
//!
//! **A folder is read at rest.** A program that writes one replaces its files one by one, so a read in the middle finds
//! some of the design it held and some of the one it will hold, and each file of either is whole and true to its own
//! hash. So a folder is looked at before it is read and after, and read again when the two looks differ; and it is not
//! read until nothing in it has changed for [`QUIET`]. One still changing after [`WAITS`] is not read, and the call says
//! so. A folder whose writer stopped half way and stays so is at rest: nothing in it says that it is half of two.
//!
//! reflow2 0.105.0 (`crates/reflow2-mcp/src/service/tracked.rs`, `upstream.rs`) keeps nothing between calls, reads an
//! export of any size, and reads a folder as it finds it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use callpath::Folders;
use callpath::session::Stop;
use hub::finder::{Exported, Held, Members, NotFound, Unread};
use hub::pins::Pins;
use store::{OpenMode, Place};

use crate::below::{Below, Design};
use crate::export_files::{Mark, Most, Seen, look};

/// The most that is read of one export. In bytes, over twice the largest design export measured (51 MB, interface 11,
/// section 8). In files, about as many as so many bytes hold: a short link's file, with its hash, is some 240 bytes.
pub const MOST: Most = Most {
    bytes: 128 * 1024 * 1024,
    files: 500_000,
    deep: 8,
};

/// How many bytes of files the designs kept open between calls may come from. An open design takes about six bytes of
/// memory for each of its file's (measured 2026-12-22 on four made-up designs of 10,000 records and 9,999 links, 6.9 MB
/// each), so at this bound they take some 400 MB.
pub const MOST_KEPT: u64 = 64 * 1024 * 1024;

/// How many exports are remembered.
pub const MOST_FILES: usize = 64;

/// How long a design kept open goes unasked for before another may take its room, as an unused design of a hosted folder
/// is closed.
pub const UNUSED: Duration = Duration::from_secs(15 * 60);

/// How long after its last change a file is taken at its word: longer than the coarsest clock of a file system in use
/// (two seconds).
pub const SETTLES: Duration = Duration::from_secs(2);

/// How long nothing in a folder has changed before it is read: many times what a program takes from one file to the
/// next as it writes one.
pub const QUIET: Duration = Duration::from_millis(250);

/// How long a folder that keeps changing is waited for: as long as a declaration, which keeps other writers of its design
/// waiting, waits for a design another machine holds.
pub const WAITS: Duration = Duration::from_secs(5);

/// An export as it was read at rest: the document or why there is none, the mark it had, and whether that can be trusted
/// to show the next change.
type AtRest<E> = (Result<E, Unread>, Mark, bool);

/// What was read of an export.
#[derive(Debug)]
struct Kept<D> {
    mark: Mark,
    /// Whether the mark can be trusted to show the next change.
    still: bool,
    says: Result<Arc<Exported>, Unread>,
    /// The design, open in memory, or why it could not be: made when a call first asks for it.
    design: Option<Result<Arc<D>, String>>,
    used: Instant,
}

impl<D> Clone for Kept<D> {
    /// A copy holds the same design.
    fn clone(&self) -> Self {
        Self {
            mark: self.mark.clone(),
            still: self.still,
            says: self.says.clone(),
            design: self.design.clone(),
            used: self.used,
        }
    }
}

impl<D> Kept<D> {
    /// How many bytes of files its open design counts for.
    fn weighs(&self) -> u64 {
        if matches!(self.design, Some(Ok(_))) {
            self.mark.bytes
        } else {
            0
        }
    }
}

/// The export files read for one design of a person's own machine, shared by its sessions.
#[derive(Debug)]
pub struct Exports<B: Below> {
    /// The modules below, which read an export and make its design.
    below: B,
    kept: Mutex<BTreeMap<PathBuf, Kept<B::Design>>>,
    /// Held while a file is read and its design made, so one file at a time is in memory beside what is kept, and two
    /// calls that ask for the same one read it once.
    reading: Mutex<()>,
    bounds: Bounds,
    /// How many times an export was read, and a design made of one: for a check that neither happens again for nothing.
    reads: AtomicU64,
    opens: AtomicU64,
    /// How many times what is at a path was looked at, which of a folder asks after every file in it.
    looks: AtomicU64,
}

/// What an [`Exports`] holds itself to: the program's bounds, unless a test gives its own.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bounds {
    pub(crate) most: Most,
    pub(crate) most_kept: u64,
    pub(crate) settles: Duration,
    pub(crate) quiet: Duration,
    pub(crate) waits: Duration,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            most: MOST,
            most_kept: MOST_KEPT,
            settles: SETTLES,
            quiet: QUIET,
            waits: WAITS,
        }
    }
}

impl<B: Below> Exports<B> {
    /// None read yet, within the program's bounds.
    pub fn of(below: B) -> Self {
        Self::within(below, Bounds::default())
    }

    pub(crate) fn within(below: B, bounds: Bounds) -> Self {
        Self {
            below,
            kept: Mutex::default(),
            reading: Mutex::default(),
            bounds,
            reads: AtomicU64::new(0),
            opens: AtomicU64::new(0),
            looks: AtomicU64::new(0),
        }
    }

    /// Let everything go: the design that pins them is closed. A call that still reads one keeps it until it is done.
    pub fn let_go(&self) {
        self.lock().clear();
    }

    /// How many files are remembered now.
    #[cfg(test)]
    pub fn remembered(&self) -> usize {
        self.lock().len()
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<PathBuf, Kept<B::Design>>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What is kept of the file, while the file is as it was when it was read.
    fn as_kept(&self, at: &Path, mark: &Mark) -> Option<Kept<B::Design>> {
        let mut kept = self.lock();
        let one = kept
            .get_mut(at)
            .filter(|one| one.still && one.mark == *mark)?;
        one.used = Instant::now();
        Some(one.clone())
    }

    /// What the file at `at` holds.
    fn says(&self, at: &Path, stop: &Stop) -> Result<Arc<Exported>, Unread> {
        self.look(at, stop, false)?.says
    }

    /// The design the file at `at` holds, open in memory; or why it could not be made of it.
    fn open(&self, at: &Path, stop: &Stop) -> Result<Result<Arc<B::Design>, String>, Unread> {
        let kept = self.look(at, stop, true)?;
        kept.says?;
        Ok(kept
            .design
            .unwrap_or_else(|| Err("no design was made of it".into())))
    }

    /// The export at `at`: as it is kept when it has not changed, and read otherwise; with its design made when it is
    /// `wanted` and the export holds one.
    fn look(&self, at: &Path, stop: &Stop, wanted: bool) -> Result<Kept<B::Design>, Unread> {
        let enough =
            |kept: &Kept<B::Design>| !wanted || kept.design.is_some() || kept.says.is_err();
        if let Some(kept) = self.as_kept(at, &self.seen(at, stop)?.mark).filter(enough) {
            return Ok(kept);
        }
        let _one_at_a_time = self.reading.lock().unwrap_or_else(PoisonError::into_inner);
        if stop.is_raised() {
            return Err(Unread::Stopped);
        }
        // Another call may have read it meanwhile.
        let seen = self.seen(at, stop)?;
        if let Some(kept) = self.as_kept(at, &seen.mark).filter(enough) {
            return Ok(kept);
        }
        let (export, mark, still) = self.at_rest(at, seen, stop)?;
        let says = export.as_ref().map_err(Clone::clone).and_then(|export| {
            let says = self.below.says(export);
            if says.graph_id.is_empty() {
                return Err(Unread::NamesNoDesign);
            }
            Ok(Arc::new(says))
        });
        let design = match (&export, &says) {
            (Ok(export), Ok(says)) if wanted => {
                self.opens.fetch_add(1, Ordering::Relaxed);
                let made = make(&self.below, export, &says.graph_id, stop);
                if stop.is_raised() {
                    return Err(Unread::Stopped);
                }
                Some(made)
            }
            _ => None,
        };
        let kept = Kept {
            mark,
            still,
            says,
            design,
            used: Instant::now(),
        };
        self.keep(at, &kept);
        Ok(kept)
    }

    /// What is at `at` now. An export that is gone, or that is not read, gives up what was kept of it.
    fn seen(&self, at: &Path, stop: &Stop) -> Result<Seen, Unread> {
        self.looks.fetch_add(1, Ordering::Relaxed);
        look(at, self.bounds.most, stop).inspect_err(|why| {
            if *why != Unread::Stopped {
                self.lock().remove(at);
            }
        })
    }

    /// Read what was `seen` at `at`. A folder is read when it has been quiet, and again when it was changed meanwhile.
    fn at_rest(&self, at: &Path, mut seen: Seen, stop: &Stop) -> Result<AtRest<B::Export>, Unread> {
        let Bounds {
            most,
            settles,
            quiet,
            waits,
            ..
        } = self.bounds;
        let until = Instant::now() + waits;
        loop {
            let read = SystemTime::now();
            let folder = seen.is_a_folder();
            let mut newer = None;
            if folder && !seen.mark.still(read, quiet) {
                wait(quiet, stop)?;
                newer = Some(self.seen(at, stop)?).filter(|now| now.mark != seen.mark);
            }
            let newer = match newer {
                Some(newer) => newer,
                None => {
                    self.reads.fetch_add(1, Ordering::Relaxed);
                    let export = seen.read(&self.below, at, most.bytes, stop);
                    if matches!(export, Err(Unread::Stopped)) {
                        return Err(Unread::Stopped);
                    }
                    let after = self.seen(at, stop);
                    let same = after.as_ref().is_ok_and(|after| after.mark == seen.mark);
                    if same || !folder {
                        let still = same && seen.mark.still(read, settles);
                        return Ok((export, seen.mark, still));
                    }
                    after?
                }
            };
            if Instant::now() >= until {
                return Err(Unread::BeingWritten);
            }
            seen = newer;
        }
    }

    /// Keep what was read in place of what was kept of the same file, within the bounds. A design there is no room for
    /// is not kept, and what is kept is not let go for it: of more files than fit, read in turn by each search, the
    /// ones that fit stay.
    fn keep(&self, at: &Path, read: &Kept<B::Design>) {
        let mut kept = self.lock();
        kept.remove(at);
        for old in kept.values_mut().filter(|old| old.used.elapsed() >= UNUSED) {
            old.design = None;
        }
        let mut one = read.clone();
        let taken: u64 = kept.values().map(Kept::weighs).sum();
        if taken.saturating_add(one.weighs()) > self.bounds.most_kept {
            one.design = None;
        }
        if kept.len() >= MOST_FILES {
            let oldest = kept
                .iter()
                .min_by_key(|(_, one)| one.used)
                .map(|(at, _)| at.clone());
            if let Some(oldest) = oldest {
                kept.remove(&oldest);
            }
        }
        kept.insert(at.to_path_buf(), one);
    }
}

/// Wait for so long, or until the call is stopped.
fn wait(long: Duration, stop: &Stop) -> Result<(), Unread> {
    let until = Instant::now() + long;
    loop {
        if stop.is_raised() {
            return Err(Unread::Stopped);
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(());
        }
        std::thread::sleep(left.min(Duration::from_millis(20)));
    }
}

/// The design `export` holds, open in memory under the id it names.
fn make<B: Below>(
    below: &B,
    export: &B::Export,
    id: &str,
    stop: &Stop,
) -> Result<Arc<B::Design>, String> {
    let store = below
        .open(&Place::Memory, OpenMode::MakeNew)
        .map_err(|e| e.to_string())?;
    let named = Some((id.to_string(), id.to_string()));
    let design = below.put_together(&Place::Memory, store, named)?;
    below.put_into(export, &design, stop)?;
    Ok(Arc::new(design))
}

/// The export files one call may read: with where its paths are read from, and its stop signal.
#[derive(Debug)]
struct ForACall<B: Below> {
    exports: Arc<Exports<B>>,
    folders: Folders,
    stop: Stop,
}

impl<B: Below> ForACall<B> {
    /// Where `path` is: the first of its places where something is, and the last where nothing is at any.
    fn at(&self, path: &str) -> PathBuf {
        let mut places = self.folders.places(path);
        let last = places.pop().unwrap_or_default();
        let there = |at: &PathBuf| at.try_exists().unwrap_or(true);
        places.into_iter().find(there).unwrap_or(last)
    }
}

impl<B: Below> hub::finder::Exports for ForACall<B> {
    fn read(&self, path: &str) -> Result<Arc<Exported>, Unread> {
        self.exports.says(&self.at(path), &self.stop)
    }

    fn in_its_own_folder(&self, path: &str) -> Vec<String> {
        let (Some(own), true) = (&self.folders.own, Path::new(path).is_absolute()) else {
            return Vec::new();
        };
        let names: Vec<&str> = path
            .split('/')
            .filter(|name| !name.is_empty() && *name != ".")
            .collect();
        // A step back names nothing by itself.
        let from = names
            .iter()
            .rposition(|name| *name == "..")
            .map_or(0, |n| n + 1);
        (from..names.len())
            .map(|n| names[n..].join("/"))
            .filter(|end| own.join(end).exists())
            .collect()
    }
}

/// An export as a call has just looked at it, for who asks what it holds.
#[derive(Debug)]
struct Looked<'a, B: Below> {
    /// The path asked for, and what was found there.
    path: &'a str,
    found: &'a Result<Kept<B::Design>, Unread>,
    /// For any other path.
    exports: &'a ForACall<B>,
}

impl<B: Below> hub::finder::Exports for Looked<'_, B> {
    fn read(&self, path: &str) -> Result<Arc<Exported>, Unread> {
        match self.found {
            _ if path != self.path => self.exports.read(path),
            Ok(kept) => kept.says.clone(),
            Err(unread) => Err(unread.clone()),
        }
    }

    fn in_its_own_folder(&self, path: &str) -> Vec<String> {
        self.exports.in_its_own_folder(path)
    }
}

/// The finder of a call on a person's own machine that has reached the design (interface 8, section 2). It serves no
/// hub: it finds the designs that one pins, each read from its export, and no other.
#[derive(Debug)]
pub struct Finder<B: Below> {
    here: Arc<B::Design>,
    exports: ForACall<B>,
}

impl<B: Below> Finder<B> {
    /// The finder of a call on `here`, whose pins' paths are read from `folders`, with the call's stop signal.
    pub fn for_call(
        here: Arc<B::Design>,
        exports: Arc<Exports<B>>,
        folders: Folders,
        stop: Stop,
    ) -> Self {
        Self {
            here,
            exports: ForACall {
                exports,
                folders,
                stop,
            },
        }
    }
}

/// A design, held until this is dropped: one that is pinned, in memory, or the one the call came to.
#[derive(Debug)]
struct Pinned<D>(Arc<D>);

impl<D: Design> Held<D> for Pinned<D> {
    fn design(&self) -> &D {
        &self.0
    }
}

impl<B: Below> hub::finder::Finder<B::Design> for Finder<B> {
    fn members(&self) -> Option<Members> {
        None
    }

    /// The design of this id: the one the call came to, or the one in the export of the first pin that names it. It waits
    /// for no clock: the file is this machine's own.
    fn find(&self, id: &str, _by: Option<Instant>) -> Result<Box<dyn Held<B::Design>>, NotFound> {
        if self.here.id() == id {
            return Ok(Box::new(Pinned(Arc::clone(&self.here))));
        }
        let pins = self.here.pins().map_err(NotFound::NotNow)?;
        let Some(pin) = pins.named(id) else {
            return Err(NotFound::NotHere(format!(
                "design {id} was not read: this program serves one design on a person's own machine, and reaches \
                 besides it only the ones it pins by their exports."
            )));
        };
        let ForACall { exports, stop, .. } = &self.exports;
        // It is looked at once: a look at a folder asks after every file in it.
        let named = pin.read_at.export.as_deref().unwrap_or_default();
        let at = self.exports.at(named);
        let found = match named {
            "" => Err(Unread::Missing),
            _ => exports.look(&at, stop, false),
        };
        let path = pin.readable(&Looked {
            path: named,
            found: &found,
            exports: &self.exports,
        })?;
        let made = match found.map(|kept| kept.design) {
            Ok(Some(made)) => Ok(made),
            _ => exports.open(&at, stop),
        };
        match made {
            // Another design's file was put there since the pin was looked at.
            Ok(Ok(design)) if design.id() != id => Err(NotFound::NotNow(format!(
                "design {id} could not be read right now: the export at {path} changed while it was read"
            ))),
            Ok(Ok(design)) => Ok(Box::new(Pinned(design))),
            Ok(Err(why)) => Err(NotFound::NotRead {
                state: "unreadable",
                why: format!("the export at {path} could not be loaded: {why}"),
            }),
            Err(unread) => Err(NotFound::NotRead {
                state: unread.state(),
                why: unread.words(path),
            }),
        }
    }

    fn is_here(&self, id: &str) -> bool {
        self.here.id() == id
    }

    fn pins(&self) -> Option<Result<Pins, String>> {
        Some(self.here.pins())
    }

    fn exports(&self) -> Option<&dyn hub::finder::Exports> {
        Some(&self.exports)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AsItRuns;
    use callpath::{Export, OpenDesign};
    use hub::finder::{Finder as _, NotALayout};
    use serde_json::json;
    use std::fs::File;

    const ONE: &str = "bbbbbbbbbbbbbbbb";

    /// A folder of the test's own, taken away with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("flo2-core-exports-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        /// The file `name`, holding the design `id` with one requirement that says `says`.
        fn put(&self, name: &str, id: &str, says: &str) -> PathBuf {
            let at = self.0.join(name);
            let requirement = json!({"name": "It opens", "statement": says});
            let node =
                json!({"node_type": "Requirement", "node_id": "req:a", "properties": requirement});
            let document = json!({"graph_id": id, "nodes": [node], "edges": []});
            std::fs::write(&at, document.to_string()).unwrap();
            at
        }
    }

    /// An export that is a folder, at `name` in this one, of the design [`ONE`] with `records` requirements that say
    /// `says`, each in a file as reflow2 writes it.
    fn lay(folder: &Folder, name: &str, records: usize, says: &str) -> PathBuf {
        let at = folder.0.join(name);
        std::fs::create_dir_all(at.join("nodes/Requirement")).unwrap();
        let stamp = json!({"graph_id": ONE, "schema_version": 1});
        std::fs::write(at.join("design.json"), stamp.to_string()).unwrap();
        for n in 0..records {
            put_item(&at, n, says);
        }
        at
    }

    /// Where the file of record `n` is.
    fn item(at: &Path, n: usize) -> PathBuf {
        at.join(format!("nodes/Requirement/{n}.json"))
    }

    /// The file of record `n`, put in place whole, as reflow2 does it.
    fn put_item(at: &Path, n: usize, says: &str) {
        let properties = json!({"name": format!("Need {n}"), "statement": says});
        let node = json!({"node_type": "Requirement", "node_id": format!("req:{n}"), "properties": properties});
        let written = at.join("nodes/Requirement/.one.tmp");
        std::fs::write(&written, node.to_string()).unwrap();
        std::fs::rename(written, item(at, n)).unwrap();
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The real modules below.
    fn real() -> AsItRuns {
        AsItRuns::new().unwrap()
    }

    /// Files taken at their word at once, with room for `kept` bytes of them.
    fn trusting(kept: u64) -> Exports<AsItRuns> {
        within(Bounds {
            settles: Duration::ZERO,
            quiet: Duration::ZERO,
            most_kept: kept,
            ..Bounds::default()
        })
    }

    fn within(bounds: Bounds) -> Exports<AsItRuns> {
        Exports::within(real(), bounds)
    }

    fn counts(exports: &Exports<AsItRuns>) -> (u64, u64) {
        (
            exports.reads.load(Ordering::Relaxed),
            exports.opens.load(Ordering::Relaxed),
        )
    }

    fn says(exports: &Exports<AsItRuns>, at: &Path) -> Result<Arc<Exported>, Unread> {
        exports.says(at, &Stop::default())
    }

    fn open(exports: &Exports<AsItRuns>, at: &Path) -> Arc<OpenDesign> {
        exports.open(at, &Stop::default()).unwrap().unwrap()
    }

    fn backdated(at: &Path) {
        let file = File::options().write(true).open(at).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000))
            .unwrap();
    }

    /// A file that has not changed is read once for what it says, and once more when its design is first asked for;
    /// changed, it is read on the next ask, though it is as long as it was and has the time it had.
    #[test]
    fn a_file_is_read_again_when_it_has_changed_and_not_before() {
        let folder = Folder::new("again");
        let at = folder.put("b.json", ONE, "It opens in 1 second.");
        backdated(&at);
        let exports = trusting(MOST_KEPT);
        let first = says(&exports, &at).unwrap();
        for _ in 0..3 {
            assert_eq!(says(&exports, &at).unwrap(), first);
        }
        assert_eq!(counts(&exports), (1, 0));
        let design = open(&exports, &at);
        assert_eq!(design.id(), ONE);
        for _ in 0..3 {
            assert!(Arc::ptr_eq(&open(&exports, &at), &design));
            says(&exports, &at).unwrap();
        }
        assert_eq!(counts(&exports), (2, 1));

        // Written in place, and then another file put in its place: the length and the time say nothing.
        folder.put("b.json", ONE, "It opens in 2 second.");
        backdated(&at);
        let second = says(&exports, &at).unwrap();
        assert_ne!(second.content_hash, first.content_hash);
        assert_eq!(counts(&exports), (3, 1));
        let other = folder.put("other.json", ONE, "It opens in 3 second.");
        backdated(&other);
        std::fs::rename(&other, &at).unwrap();
        assert_ne!(
            says(&exports, &at).unwrap().content_hash,
            second.content_hash
        );
        assert!(!Arc::ptr_eq(&open(&exports, &at), &design));
    }

    /// A file that changed a moment ago is not taken at its word: a second change inside one tick of the clock would
    /// show in nothing the system says of it.
    #[test]
    fn a_file_that_has_just_changed_is_read_on_every_ask() {
        let folder = Folder::new("just-changed");
        let at = folder.put("b.json", ONE, "It opens.");
        let exports = Exports::of(real());
        for reads in 1..=3 {
            says(&exports, &at).unwrap();
            assert_eq!(counts(&exports).0, reads);
        }
    }

    /// Of more designs than there is room for, the ones kept stay, and another is made for each call that asks for it;
    /// one that is gone, and all of them when the design that pins them is closed, are let go.
    #[test]
    fn what_is_kept_is_bounded_and_let_go() {
        let folder = Folder::new("bounded");
        let one = folder.put("b.json", ONE, "It opens.");
        let two = folder.put("c.json", "cccccccccccccccc", "It opens.");
        let bytes = std::fs::metadata(&one).unwrap().len();
        let exports = trusting(bytes);
        let first = open(&exports, &one);
        assert_eq!(open(&exports, &two).id(), "cccccccccccccccc");
        assert_eq!(open(&exports, &two).id(), "cccccccccccccccc");
        assert!(Arc::ptr_eq(&open(&exports, &one), &first));
        assert_eq!(counts(&exports), (3, 3), "the second is made for each call");
        let weighs =
            |exports: &Exports<AsItRuns>| exports.lock().values().map(Kept::weighs).sum::<u64>();
        assert_eq!(weighs(&exports), bytes);

        std::fs::remove_file(&one).unwrap();
        assert_eq!(says(&exports, &one).unwrap_err(), Unread::Missing);
        assert_eq!(weighs(&exports), 0);
        assert_eq!(first.id(), ONE, "a call that holds it still reads it");
        open(&exports, &two);
        exports.let_go();
        assert!(exports.lock().is_empty());

        for n in 0..=MOST_FILES {
            let at = folder.put(&format!("{n}.json"), ONE, "It opens.");
            says(&exports, &at).unwrap();
        }
        assert_eq!(exports.lock().len(), MOST_FILES);
        assert!(!exports.lock().contains_key(&folder.0.join("0.json")));
    }

    /// What is no file of a size that is read is not opened, and the ask ends: a pipe nobody writes to would never
    /// answer a read.
    #[test]
    fn what_is_no_file_or_too_large_is_not_opened_and_the_ask_ends() {
        let folder = Folder::new("no-file");
        let at = folder.put("b.json", ONE, "It opens.");
        let bytes = std::fs::metadata(&at).unwrap().len();
        // Its whole length is said, which is known before any of it is read.
        let most = bytes - 5;
        let exports = within(Bounds {
            most: Most {
                bytes: most,
                ..MOST
            },
            ..Bounds::default()
        });
        assert_eq!(
            says(&exports, &at).unwrap_err(),
            Unread::TooLarge { bytes, most }
        );
        let nothing = folder.0.join("nothing.json");
        assert_eq!(says(&exports, &nothing).unwrap_err(), Unread::Missing);
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&nothing, folder.0.join("dangling")).unwrap();
            let dangling = says(&exports, &folder.0.join("dangling"));
            assert_eq!(dangling.unwrap_err(), Unread::Missing);
            let pipe = folder.0.join("pipe");
            let made = std::process::Command::new("mkfifo").arg(&pipe).status();
            assert!(made.unwrap().success());
            let (send, answered) = std::sync::mpsc::channel();
            std::thread::spawn(move || send.send(says(&exports, &pipe)));
            let answer = answered.recv_timeout(Duration::from_secs(20));
            assert_eq!(answer.expect("the ask ends").unwrap_err(), Unread::NotAFile);
        }
    }

    /// A call that was stopped reads nothing more, and keeps nothing half made.
    #[test]
    fn a_stopped_call_reads_no_file() {
        let folder = Folder::new("stopped");
        let at = folder.put("b.json", ONE, "It opens.");
        let exports = trusting(MOST_KEPT);
        let stop = Stop::default();
        stop.raise();
        assert_eq!(exports.says(&at, &stop).unwrap_err(), Unread::Stopped);
        assert_eq!(counts(&exports), (0, 0));
        assert!(exports.lock().is_empty());
    }

    /// A folder is read once while nothing in it changes, and again when any file in it is written in place, replaced,
    /// added or taken away, though it is as long as it was and has the time it had; and not for what is no part of the
    /// design.
    #[test]
    fn a_folder_is_read_again_when_any_file_in_it_has_changed_and_not_before() {
        let folder = Folder::new("folder-again");
        let at = lay(&folder, "b", 3, "It opens in 1 second.");
        let exports = trusting(MOST_KEPT);
        let mut last = says(&exports, &at).unwrap();
        assert_eq!((last.graph_id.as_str(), last.ids.len()), (ONE, 3));
        let mut reads = 1;
        let mut asked = |changes: bool, what: &str| {
            let now = says(&exports, &at).unwrap();
            reads += u64::from(changes);
            assert_eq!(counts(&exports).0, reads, "{what}");
            assert_eq!(now.content_hash != last.content_hash, changes, "{what}");
            last = now;
        };
        asked(false, "nothing changed");
        std::fs::write(at.join("README.md"), "x").unwrap();
        std::fs::write(at.join("nodes/Requirement/.0.json.tmp"), "{").unwrap();
        asked(false, "beside the design, and a hidden name in it");

        let held = std::fs::read_to_string(item(&at, 1)).unwrap();
        let time = std::fs::metadata(item(&at, 1)).unwrap().modified().unwrap();
        let folder_time = |at: &Path| {
            std::fs::metadata(at.join("nodes/Requirement"))
                .unwrap()
                .modified()
        };
        let before = folder_time(&at).unwrap();
        std::fs::write(item(&at, 1), held.replace("1 second", "2 second")).unwrap();
        let file = File::options().write(true).open(item(&at, 1)).unwrap();
        file.set_modified(time).unwrap();
        assert_eq!(folder_time(&at).unwrap(), before, "its folder says nothing");
        asked(true, "written in place, as long and with its time");
        put_item(&at, 1, "It opens in 3 second.");
        asked(true, "replaced");
        put_item(&at, 9, "It opens.");
        asked(true, "added");
        std::fs::remove_file(item(&at, 0)).unwrap();
        asked(true, "taken away");
        std::fs::rename(item(&at, 9), at.join("nodes/9.json")).unwrap();
        let _ = says(&exports, &at).unwrap();
        assert_eq!(counts(&exports).0, 6, "at another place");
        #[cfg(unix)]
        {
            let one = folder.put("one.json", ONE, "It opens.");
            std::fs::write(&one, held.replace("1 second", "4 second")).unwrap();
            std::fs::remove_file(item(&at, 1)).unwrap();
            std::os::unix::fs::symlink(&one, item(&at, 1)).unwrap();
            let linked = says(&exports, &at).unwrap();
            std::fs::write(&one, held.replace("1 second", "5 second")).unwrap();
            assert_ne!(
                says(&exports, &at).unwrap().content_hash,
                linked.content_hash
            );
        }

        let design = open(&exports, &at);
        assert!(Arc::ptr_eq(&open(&exports, &at), &design));
        std::fs::remove_dir_all(&at).unwrap();
        assert_eq!(says(&exports, &at).unwrap_err(), Unread::Missing);
        assert!(exports.lock().is_empty());
    }

    /// While a program writes one design over another, file by file, every ask is answered with the one or the other, or
    /// that it is being written; never with some of each, unless the writer itself stood still for [`QUIET`], as one that
    /// stopped half way does. A busy machine holds a writer up for that long now and then, so what it did is measured.
    #[test]
    fn a_folder_being_written_is_never_read_as_some_of_two_designs() {
        const RECORDS: usize = 60;
        let folder = Folder::new("being-written");
        let at = lay(&folder, "b", RECORDS, "It opens.");
        let exports = Exports::of(real());
        let first = says(&exports, &at).unwrap().content_hash.clone();
        let second = lay(&folder, "after", RECORDS, "It shuts.");
        let second = says(&exports, &second).unwrap().content_hash.clone();
        let (begun, begins) = std::sync::mpsc::channel();
        let written = Arc::new(Mutex::new(Vec::new()));
        let writes = {
            let (at, written) = (at.clone(), Arc::clone(&written));
            std::thread::spawn(move || {
                for n in 0..RECORDS {
                    put_item(&at, n, "It shuts.");
                    written.lock().unwrap().push(Instant::now());
                    let _ = begun.send(());
                    std::thread::sleep(Duration::from_millis(10));
                }
            })
        };
        begins.recv_timeout(Duration::from_secs(20)).unwrap();
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            let now = says(&exports, &at).unwrap().content_hash.clone();
            if now != first && now != second {
                let mut times = written.lock().unwrap().clone();
                times.push(Instant::now());
                let stood_still = times.windows(2).map(|two| two[1] - two[0]).max();
                assert!(stood_still >= Some(QUIET), "some of each: {stood_still:?}");
            }
            if now == second {
                break;
            }
            assert!(Instant::now() < until, "the second is read in time");
        }
        writes.join().unwrap();
    }

    /// One that changes for as long as it is waited for is not read, and the ask ends; nothing of it is kept.
    #[test]
    fn a_folder_that_keeps_changing_is_not_read_and_the_ask_ends() {
        let folder = Folder::new("keeps-changing");
        let at = lay(&folder, "b", 3, "It opens.");
        let exports = within(Bounds {
            waits: Duration::from_millis(400),
            ..Bounds::default()
        });
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let writes = {
            let (at, done) = (at.clone(), done.clone());
            std::thread::spawn(move || {
                while !done.load(Ordering::Relaxed) {
                    put_item(&at, 1, "It shuts.");
                    std::thread::sleep(Duration::from_millis(5));
                }
            })
        };
        let (send, answered) = std::sync::mpsc::channel();
        let asks = {
            let at = at.clone();
            std::thread::spawn(move || send.send((says(&exports, &at), exports.lock().is_empty())))
        };
        let answer = answered.recv_timeout(Duration::from_secs(20));
        done.store(true, Ordering::Relaxed);
        writes.join().unwrap();
        let (said, nothing_kept) = answer.expect("the ask ends");
        asks.join().unwrap().unwrap();
        assert_eq!(said.unwrap_err(), Unread::BeingWritten);
        assert!(nothing_kept);
    }

    /// A folder that changed after it was looked at, and before its files were read, is read again.
    #[test]
    fn a_folder_changed_while_it_was_read_is_read_again() {
        let folder = Folder::new("changed-meanwhile");
        let at = lay(&folder, "b", 3, "It opens.");
        let exports = trusting(MOST_KEPT);
        let stop = Stop::default();
        let seen = exports.seen(&at, &stop).unwrap();
        put_item(&at, 1, "It shuts.");
        let (export, mark, _) = exports.at_rest(&at, seen, &stop).unwrap();
        assert_eq!(counts(&exports).0, 2);
        assert_eq!(mark, exports.seen(&at, &stop).unwrap().mark);
        let now = says(&exports, &at).unwrap();
        assert_eq!(export.unwrap().says(), *now);
    }

    /// The bounds on a folder: how large its files are together, how many there are, how deep, and what is no file.
    /// Each ask ends, and says which.
    #[cfg(unix)]
    #[test]
    fn a_folder_over_a_bound_is_not_read_and_the_ask_ends() {
        let folder = Folder::new("folder-bounds");
        let at = lay(&folder, "b", 3, "It opens.");
        let within = |most: Most| {
            within(Bounds {
                most,
                quiet: Duration::ZERO,
                ..Bounds::default()
            })
        };
        let not = |why| Unread::NotALayout(why);
        // `nodes`' one folder and the three files in it.
        assert!(says(&within(Most { files: 4, ..MOST }), &at).is_ok());
        let few = says(&within(Most { files: 3, ..MOST }), &at);
        assert_eq!(few.unwrap_err(), not(NotALayout::TooMany { most: 3 }));
        let bytes = bytes_of(&at);
        assert!(says(&within(Most { bytes, ..MOST }), &at).is_ok());
        let most = bytes - 1;
        let heavy = within(Most {
            bytes: most,
            ..MOST
        });
        let too_large = Unread::TooLarge { bytes, most };
        assert_eq!(says(&heavy, &at).unwrap_err(), too_large);
        assert_eq!(counts(&heavy).0, 0, "known before any file is opened");
        // Files that have grown since they were looked at are held to it as they are read.
        let seen = look(&at, MOST, &Stop::default()).unwrap();
        let grown = seen.read(&real(), &at, most, &Stop::default());
        assert_eq!(grown.unwrap_err(), too_large);

        std::os::unix::fs::symlink(".", at.join("nodes/round")).unwrap();
        let round = says(&within(MOST), &at).unwrap_err();
        let Unread::NotALayout(NotALayout::TooDeep { most: 8, place }) = &round else {
            panic!("{round:?}")
        };
        assert_eq!(*place, format!("nodes{}/Requirement", "/round".repeat(8)));
        std::fs::remove_file(at.join("nodes/round")).unwrap();

        for place in ["nodes/Requirement/7.json", "design.json"] {
            let _ = std::fs::remove_file(at.join(place));
            let made = std::process::Command::new("mkfifo")
                .arg(at.join(place))
                .status();
            assert!(made.unwrap().success());
            let (send, answered) = std::sync::mpsc::channel();
            let (asks, of) = (within(MOST), at.clone());
            std::thread::spawn(move || send.send(says(&asks, &of)));
            let answer = answered.recv_timeout(Duration::from_secs(20));
            let why = answer.expect("the ask ends").unwrap_err();
            assert_eq!(why, not(NotALayout::NotAFile(place.into())));
        }
    }

    /// The bytes of a folder's files together.
    fn bytes_of(at: &Path) -> u64 {
        look(at, MOST, &Stop::default()).unwrap().mark.bytes
    }

    /// A stopped call looks at no more of a folder, reads no more of its files and waits no longer; and what was kept
    /// stays kept.
    #[test]
    fn a_stopped_call_reads_no_more_of_a_folder() {
        let folder = Folder::new("folder-stopped");
        let at = lay(&folder, "b", 3, "It opens.");
        let exports = trusting(MOST_KEPT);
        let stop = Stop::default();
        let seen = exports.seen(&at, &stop).unwrap();
        says(&exports, &at).unwrap();
        stop.raise();
        assert_eq!(
            seen.read(&real(), &at, MOST.bytes, &stop).unwrap_err(),
            Unread::Stopped
        );
        assert_eq!(look(&at, MOST, &stop).unwrap_err(), Unread::Stopped);
        assert_eq!(exports.says(&at, &stop).unwrap_err(), Unread::Stopped);
        assert_eq!(exports.lock().len(), 1);
        let begun = Instant::now();
        let long = Duration::from_secs(20);
        assert_eq!(wait(long, &stop).unwrap_err(), Unread::Stopped);
        assert!(begun.elapsed() < long);
    }

    /// What a folder of 10,000 records and 9,999 links costs, beside the same design in one file: to look at it, which
    /// is all an ask costs while nothing in it changes, and to read it. Run by hand, in a release build.
    #[test]
    #[ignore = "a measurement, run by hand"]
    fn what_a_folder_of_ten_thousand_records_costs() {
        let folder = Folder::new("costs");
        let says_this =
            "The pump opens the valve when the tank is full, and shuts it when it is not. "
                .repeat(6);
        let at = lay(&folder, "b", 10_000, &says_this);
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        for n in 0..10_000 {
            let text = std::fs::read_to_string(item(&at, n)).unwrap();
            nodes.push(serde_json::from_str::<serde_json::Value>(&text).unwrap());
            if n > 0 {
                let edge = json!({"edge_type": "DEPENDS_ON", "from_id": format!("req:{n}"), "to_id": "req:0",
                    "properties": {}});
                let place = at.join(format!("edges/{:02x}/{n}.json", n % 256));
                std::fs::create_dir_all(place.parent().unwrap()).unwrap();
                std::fs::write(place, edge.to_string()).unwrap();
                edges.push(edge);
            }
        }
        let by = |v: &serde_json::Value, name: &str| v[name].as_str().unwrap().to_string();
        nodes.sort_by_key(|n| by(n, "node_id"));
        edges.sort_by_key(|e| by(e, "from_id"));
        let file = folder.0.join("b.json");
        let document = json!({"graph_id": ONE, "nodes": nodes, "edges": edges});
        std::fs::write(&file, serde_json::to_string_pretty(&document).unwrap()).unwrap();
        let exports = trusting(MOST_KEPT);
        let timed = |what: &str, act: &dyn Fn()| {
            for _ in 0..5 {
                let begun = Instant::now();
                act();
                println!(
                    "TIME {what}: {:.1} ms",
                    begun.elapsed().as_secs_f64() * 1000.0
                );
            }
        };
        let (stop, real) = (Stop::default(), real());
        for (what, at) in [("folder", &at), ("file", &file)] {
            println!(
                "TIME {what}: {} bytes",
                look(at, MOST, &stop).unwrap().mark.bytes
            );
            timed(&format!("{what}, looked at"), &|| {
                look(at, MOST, &stop).unwrap();
            });
            timed(&format!("{what}, read"), &|| {
                let seen = look(at, MOST, &stop).unwrap();
                seen.read(&real, at, MOST.bytes, &stop).unwrap().says();
            });
            says(&exports, at).unwrap();
            timed(&format!("{what}, asked again"), &|| {
                says(&exports, at).unwrap();
            });
        }
        assert_eq!(says(&exports, &at).unwrap(), says(&exports, &file).unwrap());
    }

    /// The finder finds the design that pins others' designs, each by the first pin that names it, against the
    /// session's folder, and nothing else; and the design it gives is the export's, which nothing is written to.
    #[test]
    fn a_call_finds_what_its_design_pins_and_nothing_else() {
        let folder = Folder::new("finds");
        let at = folder.put("b.json", ONE, "It opens.");
        folder.put("d.json", "eeeeeeeeeeeeeeee", "It drains.");
        let held = std::fs::read(&at).unwrap();
        let pin = |id: &str, design: &str, path: &str| {
            let properties = json!({"name": id, "resource_type": "design-dependency", "version": "v1",
                "dependency_graph_id": design, "design_export": path});
            json!({"node_type": "Resource", "node_id": id, "properties": properties})
        };
        let nodes = json!([
            pin("dep:1", ONE, "b.json"),
            pin("dep:2", ONE, "nothing.json"),
            pin("dep:3", "dddddddddddddddd", "d.json"),
        ]);
        let hub = json!({"graph_id": "aaaaaaaaaaaaaaaa", "nodes": nodes, "edges": []});
        let hub = Export::read(&hub.to_string()).unwrap();
        let hub = make(&real(), &hub, "aaaaaaaaaaaaaaaa", &Stop::default()).unwrap();
        let finder = Finder::for_call(
            hub,
            Arc::new(trusting(MOST_KEPT)),
            Folders {
                own: None,
                working: Some(folder.0.clone()),
            },
            Stop::default(),
        );
        assert_eq!(finder.members(), None);
        assert!(finder.is_here("aaaaaaaaaaaaaaaa") && !finder.is_here(ONE));
        let pins = finder.pins().unwrap().unwrap();
        assert_eq!(pins.pinned.len(), 2, "each design once");
        assert_eq!(finder.find(ONE, None).unwrap().design().id(), ONE);
        // The design the call came to is found as it stands, from no file.
        let here = finder.find("aaaaaaaaaaaaaaaa", None).unwrap();
        assert_eq!(here.design().id(), "aaaaaaaaaaaaaaaa");
        let looks =
            |finder: &Finder<AsItRuns>| finder.exports.exports.looks.load(Ordering::Relaxed);
        let before = looks(&finder);
        assert_eq!(finder.find(ONE, None).unwrap().design().id(), ONE);
        assert_eq!(looks(&finder), before + 1, "kept, it is looked at once");
        for (id, state, says) in [
            (
                "dddddddddddddddd",
                "unreadable",
                "holds design eeeeeeeeeeeeeeee",
            ),
            ("eeeeeeeeeeeeeeee", "", "was not read"),
        ] {
            let why = finder.find(id, None).unwrap_err();
            assert!(why.words().contains(says), "{why:?}");
            let given = match &why {
                NotFound::NotRead { state, .. } => *state,
                _ => "",
            };
            assert_eq!(given, state, "{why:?}");
        }
        assert_eq!(std::fs::read(&at).unwrap(), held);
    }
}
