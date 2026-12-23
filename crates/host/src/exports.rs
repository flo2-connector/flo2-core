//! The designs a design pins, read from their export files on a person's own machine (interface 8, sections 2 and 5;
//! detailed design 13, file `exports.rs`; build 8, step 12): the finder of a call there, and what is kept of the files
//! it read, so a file that has not changed is not read again on the next call.
//!
//! **Reading only.** A file is opened to be read, and nothing of a pinned design is ever written: the design made of
//! one is in memory, `callpath` runs only reads on it, and nobody closes it to a disk. A path is read against the
//! session's working folder, as reflow2 reads it against its own, and a link is followed. Hosted, none of this is
//! made: `session.rs` supplies the finder there, and it opens no path.
//!
//! **What is kept, and for how long.** Of each file read: what a watch needs of it (its design's id, its fingerprint
//! and the ids of its records), and, once a call was aimed at it or searched it, the design itself, open in memory. A
//! file is looked at on every ask, and read again when anything the system says of it has moved: its size, its two
//! times, or which file it is. A file changed within [`SETTLES`] of being read is read again whatever they say, since
//! a second change inside one tick of a clock shows in none of them. At most [`MOST_FILES`] files are remembered, and
//! designs are kept open for at most [`MOST_KEPT`] bytes of files: past that a design is read for its call and let
//! go. One not asked for in [`UNUSED`] gives up its room, and all are let go with the design that pins them.
//!
//! reflow2 0.105.0 (`crates/reflow2-mcp/src/service/tracked.rs`, `upstream.rs`) keeps nothing between calls and reads
//! a file of any size.

use std::collections::BTreeMap;
use std::fs::{File, Metadata};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use callpath::session::Stop;
use callpath::{Export, OpenDesign};
use hub::finder::{Exported, Held, Members, NotFound, Unread};
use hub::pins::Pins;
use store::{OpenMode, Place, Store};

/// The largest export file that is read, in bytes: over twice the largest design export measured (51 MB, interface 11,
/// section 8).
pub const LARGEST: u64 = 128 * 1024 * 1024;

/// How many bytes of files the designs kept open between calls may come from. An open design takes about six bytes of
/// memory for each of its file's (measured 2026-12-22 on four made-up designs of 10,000 records and 9,999 links, 6.9 MB
/// each), so at this bound they take some 400 MB.
pub const MOST_KEPT: u64 = 64 * 1024 * 1024;

/// How many files are remembered.
pub const MOST_FILES: usize = 64;

/// How long a design kept open goes unasked for before another may take its room, as an unused design of a hosted folder
/// is closed.
pub const UNUSED: Duration = Duration::from_secs(15 * 60);

/// How long after its last change a file is taken at its word: longer than the coarsest clock of a file system in use
/// (two seconds).
pub const SETTLES: Duration = Duration::from_secs(2);

/// What the system says of a file, by which a change of it is noticed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Mark {
    bytes: u64,
    changed: Option<SystemTime>,
    /// On Unix, when its content or its record last changed, and which file it is: a file put in another's place has the
    /// times it came with.
    record: (i64, i64, u64, u64),
}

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
        }
    }

    /// Whether the file had been still for `settles` when it was read at `read`: any later change shows.
    fn still(&self, read: SystemTime, settles: Duration) -> bool {
        let since = |then: SystemTime| read.duration_since(then).is_ok_and(|d| d >= settles);
        let (seconds, nanos, ..) = self.record;
        let recorded = SystemTime::UNIX_EPOCH
            + Duration::new(
                u64::try_from(seconds).unwrap_or_default(),
                u32::try_from(nanos).unwrap_or_default(),
            );
        self.changed.is_some_and(since) && (cfg!(not(unix)) || since(recorded))
    }
}

/// What was read of a file.
#[derive(Debug, Clone)]
struct Kept {
    mark: Mark,
    /// Whether the mark can be trusted to show the next change.
    still: bool,
    says: Result<Arc<Exported>, Unread>,
    /// The design, open in memory, or why it could not be: made when a call first asks for it.
    design: Option<Result<Arc<OpenDesign>, String>>,
    used: Instant,
}

impl Kept {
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
pub struct Exports {
    kept: Mutex<BTreeMap<PathBuf, Kept>>,
    /// Held while a file is read and its design made, so one file at a time is in memory beside what is kept, and two
    /// calls that ask for the same one read it once.
    reading: Mutex<()>,
    settles: Duration,
    largest: u64,
    most_kept: u64,
    /// How many times a file was read, and a design made of one: for a check that neither happens again for nothing.
    reads: AtomicU64,
    opens: AtomicU64,
}

impl Default for Exports {
    fn default() -> Self {
        Self::within(SETTLES, LARGEST, MOST_KEPT)
    }
}

impl Exports {
    /// With other bounds than the program's.
    fn within(settles: Duration, largest: u64, most_kept: u64) -> Self {
        Self {
            kept: Mutex::default(),
            reading: Mutex::default(),
            settles,
            largest,
            most_kept,
            reads: AtomicU64::new(0),
            opens: AtomicU64::new(0),
        }
    }

    /// Let everything go: the design that pins them is closed. A call that still reads one keeps it until it is done.
    pub fn let_go(&self) {
        self.lock().clear();
    }

    /// How many files are remembered now.
    #[cfg(all(test, feature = "rocksdb"))]
    pub fn remembered(&self) -> usize {
        self.lock().len()
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<PathBuf, Kept>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What is kept of the file, while the file is as it was when it was read.
    fn as_kept(&self, at: &Path, mark: &Mark) -> Option<Kept> {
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
    fn open(&self, at: &Path, stop: &Stop) -> Result<Result<Arc<OpenDesign>, String>, Unread> {
        let kept = self.look(at, stop, true)?;
        kept.says?;
        Ok(kept
            .design
            .unwrap_or_else(|| Err("no design was made of it".into())))
    }

    /// The file at `at`: as it is kept when it has not changed, and read otherwise; with its design made when it is
    /// `wanted` and the file holds one.
    fn look(&self, at: &Path, stop: &Stop, wanted: bool) -> Result<Kept, Unread> {
        let enough = |kept: &Kept| !wanted || kept.design.is_some() || kept.says.is_err();
        // A file that is gone gives up what was kept of it.
        let mark_now = || {
            mark_of(at).inspect_err(|_| {
                self.lock().remove(at);
            })
        };
        if let Some(kept) = self.as_kept(at, &mark_now()?).filter(enough) {
            return Ok(kept);
        }
        let _one_at_a_time = self.reading.lock().unwrap_or_else(PoisonError::into_inner);
        if stop.is_raised() {
            return Err(Unread::Stopped);
        }
        // Another call may have read it meanwhile.
        let mark = mark_now()?;
        if let Some(kept) = self.as_kept(at, &mark).filter(enough) {
            return Ok(kept);
        }
        let read = SystemTime::now();
        self.reads.fetch_add(1, Ordering::Relaxed);
        let export = self.read(at, mark.bytes);
        let still = mark.still(read, self.settles) && mark_of(at).as_ref() == Ok(&mark);
        let says = export.as_ref().map_err(Clone::clone).and_then(|export| {
            let says = export.says();
            if says.graph_id.is_empty() {
                return Err(Unread::NamesNoDesign);
            }
            Ok(Arc::new(says))
        });
        let design = match (&export, &says) {
            (Ok(export), Ok(says)) if wanted => {
                self.opens.fetch_add(1, Ordering::Relaxed);
                let made = make(export, &says.graph_id, stop);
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

    /// The document at `at`, a file of so many `bytes`.
    fn read(&self, at: &Path, bytes: u64) -> Result<Export, Unread> {
        let could_not = |e: std::io::Error| Unread::CouldNot(e.to_string());
        let most = self.largest;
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
        Export::read(&text).map_err(Unread::NotAnExport)
    }

    /// Keep what was read in place of what was kept of the same file, within the bounds. A design there is no room for
    /// is not kept, and what is kept is not let go for it: of more files than fit, read in turn by each search, the
    /// ones that fit stay.
    fn keep(&self, at: &Path, read: &Kept) {
        let mut kept = self.lock();
        kept.remove(at);
        for old in kept.values_mut().filter(|old| old.used.elapsed() >= UNUSED) {
            old.design = None;
        }
        let mut one = read.clone();
        let taken: u64 = kept.values().map(Kept::weighs).sum();
        if taken.saturating_add(one.weighs()) > self.most_kept {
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

/// What the system says of the file at `at` now. Nothing there, or a link to nothing, is a file missing; a folder, a
/// pipe or a device is not read, since a read of one may not end.
fn mark_of(at: &Path) -> Result<Mark, Unread> {
    match std::fs::metadata(at) {
        Ok(meta) if meta.is_file() => Ok(Mark::of(&meta)),
        Ok(meta) if meta.is_dir() => Err(Unread::AFolder),
        Ok(_) => Err(Unread::NotAFile),
        // reflow2 asks whether the path exists, and any failure to say so is a no.
        Err(_) => Err(Unread::Missing),
    }
}

/// The design `export` holds, open in memory under the id it names.
fn make(export: &Export, id: &str, stop: &Stop) -> Result<Arc<OpenDesign>, String> {
    let store = Store::open(&Place::Memory, &callpath::key_spaces(), OpenMode::MakeNew)
        .map_err(|e| e.to_string())?;
    let named = Some((id.to_string(), id.to_string()));
    let design = callpath::put_together(&Place::Memory, store, named)?;
    export.put_into(&design, stop.signal())?;
    Ok(Arc::new(design))
}

/// The export files one call may read: with where its paths are read from, and its stop signal.
#[derive(Debug, Clone)]
struct ForACall {
    exports: Arc<Exports>,
    /// The session's working folder; none for a program that reads them against its own.
    folder: Option<PathBuf>,
    stop: Stop,
}

impl ForACall {
    fn at(&self, path: &str) -> PathBuf {
        match &self.folder {
            Some(folder) => folder.join(path),
            None => PathBuf::from(path),
        }
    }
}

impl hub::finder::Exports for ForACall {
    fn read(&self, path: &str) -> Result<Arc<Exported>, Unread> {
        self.exports.says(&self.at(path), &self.stop)
    }
}

/// The finder of a call on a person's own machine that has reached the design (interface 8, section 2). It serves no
/// hub: it finds the designs that one pins, each read from its export, and no other.
#[derive(Debug)]
pub struct Finder {
    here: Arc<OpenDesign>,
    exports: ForACall,
}

impl Finder {
    /// The finder of a call on `here` from a session in `folder`, with the call's stop signal.
    pub fn for_call(
        here: Arc<OpenDesign>,
        exports: Arc<Exports>,
        folder: Option<PathBuf>,
        stop: Stop,
    ) -> Self {
        Self {
            here,
            exports: ForACall {
                exports,
                folder,
                stop,
            },
        }
    }

    fn pins_here(&self) -> Result<Pins, String> {
        Pins::of(self.here.id(), &self.here.design().view()).map_err(|e| e.to_string())
    }
}

/// A pinned design, held in memory until this is dropped.
#[derive(Debug)]
struct Pinned(Arc<OpenDesign>);

impl Held<OpenDesign> for Pinned {
    fn design(&self) -> &OpenDesign {
        &self.0
    }
}

impl hub::finder::Finder<OpenDesign> for Finder {
    fn members(&self) -> Option<Members> {
        None
    }

    /// The design of this id, from the export of the first pin that names it. It waits for no clock: the file is this
    /// machine's own.
    fn find(&self, id: &str, _by: Option<Instant>) -> Result<Box<dyn Held<OpenDesign>>, NotFound> {
        let pins = self.pins_here().map_err(NotFound::NotNow)?;
        let Some(pin) = pins.named(id) else {
            return Err(NotFound::NotHere(format!(
                "design {id} was not read: this program serves one design on a person's own machine, and reaches \
                 besides it only the ones it pins by their exports."
            )));
        };
        let path = pin.readable(&self.exports)?;
        let ForACall { exports, stop, .. } = &self.exports;
        match exports.open(&self.exports.at(path), stop) {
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
        Some(self.pins_here())
    }

    fn exports(&self) -> Option<&dyn hub::finder::Exports> {
        Some(&self.exports)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hub::finder::Finder as _;
    use serde_json::json;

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

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Files taken at their word at once, with room for `kept` bytes of them.
    fn trusting(kept: u64) -> Exports {
        Exports::within(Duration::ZERO, LARGEST, kept)
    }

    fn counts(exports: &Exports) -> (u64, u64) {
        (
            exports.reads.load(Ordering::Relaxed),
            exports.opens.load(Ordering::Relaxed),
        )
    }

    fn says(exports: &Exports, at: &Path) -> Result<Arc<Exported>, Unread> {
        exports.says(at, &Stop::default())
    }

    fn open(exports: &Exports, at: &Path) -> Arc<OpenDesign> {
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
        let exports = Exports::default();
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
        let weighs = |exports: &Exports| exports.lock().values().map(Kept::weighs).sum::<u64>();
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
        let exports = Exports::within(Duration::ZERO, most, MOST_KEPT);
        assert_eq!(
            says(&exports, &at).unwrap_err(),
            Unread::TooLarge { bytes, most }
        );
        assert_eq!(says(&exports, &folder.0).unwrap_err(), Unread::AFolder);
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
        let hub = make(&hub, "aaaaaaaaaaaaaaaa", &Stop::default()).unwrap();
        let finder = Finder::for_call(
            hub,
            Arc::new(trusting(MOST_KEPT)),
            Some(folder.0.clone()),
            Stop::default(),
        );
        assert_eq!(finder.members(), None);
        assert!(finder.is_here("aaaaaaaaaaaaaaaa") && !finder.is_here(ONE));
        let pins = finder.pins().unwrap().unwrap();
        assert_eq!(pins.pinned.len(), 2, "each design once");
        assert_eq!(finder.find(ONE, None).unwrap().design().id(), ONE);
        for (id, state, says) in [
            (
                "dddddddddddddddd",
                "unreadable",
                "holds design eeeeeeeeeeeeeeee",
            ),
            ("eeeeeeeeeeeeeeee", "", "was not read"),
            ("aaaaaaaaaaaaaaaa", "", "was not read"),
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
