//! Hosted, a copy of every design while the program runs, taken when SIGUSR1 asks for one (detailed design 13, file
//! `backup.rs`, section 3, "A copy of every design while it is open").
//!
//! Drawn from reflow2 0.105.0's `checkpoint.rs`, and from `checkpoint_all` and `copy_identity` of its
//! `registry_http.rs`, with their layout, their result file and their words, `flo2-core` where reflow2 names itself.
//! Only the program that holds a store open can take a consistent copy of it, so a backup has to ask the program. It
//! asks with a signal, which nothing reaches over the network, and reads the answer from the disk:
//!
//! - the copies land in `<dir>/<stamp>.partial/<design folder>/graph`, each with the design's identity file,
//!   `graph.id.json`, beside it. `<design folder>` is the folder under `--registry-root` that holds the design's
//!   `.reflow2`;
//! - [`RESULT_FILE`] is written beside them, naming every design, whether it was open, how long its copy took, and
//!   any that could not be copied, with why;
//! - only then is `<stamp>.partial` renamed `<stamp>`, so a folder without `.partial` is a whole set.
//!
//! The program never deletes a set. **What is copied is flo2-core's own store**, which reflow2 cannot open: a design
//! is restored from a copy by flo2-core, and the result file names the program that wrote the set.
//!
//! Without `--checkpoint-dir` the signal is logged and nothing else happens. Until 2026-12-22 it ended the program,
//! which is what the system does with a signal nobody takes.
//!
//! Three things differ from reflow2, each named in detailed design 13: a stop leaves the set `.partial`, where
//! reflow2 finishes it with the designs not reached as failed; a folder for the copies inside the folder of designs
//! is refused at start; and a copy asks first whether the disk has room for what it will write.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::Serialize;
use store::{OpenMode, Place};
use tokio::sync::watch;

use crate::below::{Below, Design as _};
use crate::designs::{Designs, ForACopy};
use crate::making;

/// The setting `--checkpoint-dir` may also be given by, as in reflow2.
const SETTING: &str = "REFLOW2_CHECKPOINT_DIR";

/// The file written beside the copies, last before the set is given its name.
const RESULT_FILE: &str = "result.json";

/// The ending of a set not yet whole.
const PARTIAL: &str = ".partial";

/// How long a copy waits for a close of its design to end, or for room to open one more store (the wait of an open,
/// `designs.rs`).
const WAIT: Duration = Duration::from_secs(30);

/// Said of a design whose copy the program's stop came before.
const STOPPING: &str = "this server is stopping";

/// One design's copy, as [`RESULT_FILE`] lists it: reflow2's fields.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DesignCopied {
    /// The folder under the folder of designs that holds it, which is also the folder of its copy in the set.
    pub(crate) folder: String,
    pub(crate) graph_id: String,
    /// Whether the program held the design open: then the copy was taken through the store it holds, otherwise from
    /// the store on disk.
    pub(crate) was_open: bool,
    took_ms: u64,
    pub(crate) ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) error: Option<String>,
}

/// One whole set, as [`RESULT_FILE`] holds it: reflow2's fields, and the program that wrote it.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct CheckpointRun {
    /// The set's folder name: when it began, UTC.
    stamp: String,
    took_ms: u64,
    pub(crate) copied: usize,
    pub(crate) failed: usize,
    pub(crate) designs: Vec<DesignCopied>,
    /// The program whose stores these are, and so the one that opens them. Not one of reflow2's fields.
    made_by: String,
}

/// Whether the copies may go into `dir`: not inside the folder of designs, nor inside a design's own folder when that
/// is a link to somewhere else, since a copy there would be a design's file to whatever reads the folder. Links are
/// followed. reflow2 takes such a folder; here it is refused at start, in words.
pub fn refused(dir: &Path, designs: &Path) -> Option<String> {
    let real = making::store_real_path(dir);
    let folders = crate::folder::read(designs)
        .by_id
        .into_values()
        .filter_map(|store| Some(store.parent()?.parent()?.to_path_buf()));
    let inside = std::iter::once(designs.to_path_buf())
        .chain(folders)
        .find(|folder| real.starts_with(making::store_real_path(folder)))?;
    Some(format!(
        "--checkpoint-dir (or {SETTING}) names {}, which is inside {}, where the designs are kept. A copy is never \
         written among the designs: name a folder beside it. On the same mount as the designs a copy is hard links \
         and takes almost no room. Nothing was opened and nothing was written.",
        dir.display(),
        inside.display()
    ))
}

/// SIGUSR1, taken from the moment this is made: from then on it no longer ends the program.
#[derive(Debug)]
pub struct Asked {
    #[cfg(unix)]
    taken: Option<tokio::signal::unix::Signal>,
}

impl Asked {
    /// Take SIGUSR1 now. When it cannot be taken, the operator is told, in reflow2's words.
    pub fn take() -> Self {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            let taken = signal(SignalKind::user_defined1())
                .inspect_err(|e| {
                    eprintln!(
                        "flo2-core: WARNING — could not listen for SIGUSR1, so a backup cannot ask this server for \
                         checkpoints: {e}"
                    );
                })
                .ok();
            Self { taken }
        }
        #[cfg(not(unix))]
        {
            Self {}
        }
    }

    /// The next SIGUSR1. Signals sent while a copy runs are one more ask, taken once it has ended, as in reflow2.
    async fn next(&mut self) {
        #[cfg(unix)]
        if let Some(taken) = &mut self.taken
            && taken.recv().await.is_some()
        {
            return;
        }
        std::future::pending().await
    }
}

/// What a set is made of: the designs, where they are, where the copies go, and the stop.
#[derive(Debug, Clone)]
pub struct Backup<B: Below> {
    pub designs: Designs<B>,
    /// The folder of designs (`--registry-root`).
    pub root: PathBuf,
    /// Every design served for reading only (`--read-only`): a closed one is opened for reading only for its copy.
    pub read_only: bool,
    /// Where the sets go (`--checkpoint-dir`).
    pub dir: Option<PathBuf>,
    /// The bytes free at a place: [`free_at`], or a test's own answer.
    pub free: fn(&Path) -> io::Result<u64>,
    /// Turns true when the program is told to stop.
    pub stop: watch::Receiver<bool>,
}

impl<B: Below> Backup<B> {
    /// The line for the operator at start, in reflow2's words.
    pub fn at_start(&self) -> String {
        match &self.dir {
            Some(dir) => format!(
                "flo2-core: SIGUSR1 takes a checkpoint of every design this server serves into {} \
                 (--checkpoint-dir). A copy is opened by flo2-core, not by reflow2.",
                dir.display()
            ),
            None => "flo2-core: SIGUSR1 is logged and does nothing: no --checkpoint-dir was given."
                .to_string(),
        }
    }

    /// Answer SIGUSR1 until the program is told to stop: each ask takes one set, one at a time, and says what it did
    /// (reflow2's `answer_signal`). When a stop comes during a copy this ends once that one copy has let its store
    /// go, so the program can wait for it.
    pub async fn answer(self, mut asked: Asked) {
        loop {
            tokio::select! {
                biased;
                () = stopped(self.stop.clone()) => return,
                () = asked.next() => {}
            }
            let Some(dir) = &self.dir else {
                eprintln!(
                    "flo2-core: SIGUSR1 received, and nothing was copied: this server was started without \
                     --checkpoint-dir (or {SETTING}), so it has nowhere to put a checkpoint."
                );
                continue;
            };
            match self.one_set(dir).await {
                Ok(Set::Whole(at, run)) => eprintln!(
                    "flo2-core: checkpointed the designs this server serves: set={} copied={} failed={} took_ms={}",
                    at.display(),
                    run.copied,
                    run.failed,
                    run.took_ms
                ),
                // Said where the stop was seen, at once.
                Ok(Set::Stopped) => return,
                Err(e) => {
                    eprintln!("flo2-core: SIGUSR1: no checkpoint set was written: {e}");
                }
            }
        }
    }

    /// One set of every design in the folder, under `dir` (reflow2's `checkpoint_all`): whole, or not under its name.
    /// A design that cannot be copied is named in the result, and the others are still copied.
    pub(crate) async fn one_set(&self, dir: &Path) -> Result<Set, String> {
        // A folder that cannot be read holds no design as far as `folder::read` can say: an empty set would read as
        // a whole one.
        std::fs::read_dir(&self.root).map_err(|e| {
            format!(
                "the folder of designs {} could not be read: {e}",
                self.root.display()
            )
        })?;
        let mut set = Pending::begin(dir)?;
        let found = crate::folder::read(&self.root);
        for store in &found.unserved {
            // Not in the result, as in reflow2, which copies what it serves. Said here, so it is not missed.
            eprintln!(
                "flo2-core: WARNING — found and NOT copied, since it is not served: {}",
                store.sentence()
            );
        }
        let of = found.by_id.len();
        for (id, store) in found.by_id {
            let began = Instant::now();
            let named = folder_of(&store);
            let (folder, place) = (
                named.to_string_lossy().into_owned(),
                set.partial.join(named),
            );
            let (was_open, outcome) = if folder == RESULT_FILE {
                (
                    false,
                    Err(format!(
                        "its folder has the name of the set's own {RESULT_FILE}, so its copy has no place in a set"
                    )),
                )
            } else {
                match self.one_design(&id, &store, &place, &mut set).await {
                    Some(answer) => answer,
                    None => {
                        self.say_stopped(&set, of);
                        set.last_copy_ends().await;
                        return Ok(Set::Stopped);
                    }
                }
            };
            if let Err(why) = &outcome {
                eprintln!("flo2-core: design {id} ({folder}) was not copied: {why}");
            }
            set.designs.push(DesignCopied {
                folder,
                graph_id: id,
                was_open,
                took_ms: ms(began.elapsed()),
                ok: outcome.is_ok(),
                error: outcome.err(),
            });
        }
        // The stop came with the last copy: a stopping program gives no set its name.
        if *self.stop.borrow() {
            self.say_stopped(&set, of);
            return Ok(Set::Stopped);
        }
        let (at, run) = set.finish()?;
        Ok(Set::Whole(at, run))
    }

    /// Copy the design `id` into `place`, its folder in the set: whether it was open, and whether it was copied.
    /// `None` when the program was told to stop first; a copy that had begun then goes on, and is `set.copying`.
    async fn one_design(
        &self,
        id: &str,
        store: &Path,
        place: &Path,
        set: &mut Pending,
    ) -> Option<(bool, Result<(), String>)> {
        let ready = tokio::select! {
            biased;
            () = stopped(self.stop.clone()) => return None,
            ready = self.designs.for_a_copy(id, store, WAIT) => ready,
        };
        let ready = match ready {
            Ok(ready) => ready,
            Err((was_open, why)) => return Some((was_open, Err(why))),
        };
        let was_open = matches!(ready, ForACopy::Open(_));
        let work = Work {
            below: self.designs.below().clone(),
            #[cfg(debug_assertions)]
            id: id.to_string(),
            place: place.to_path_buf(),
            read_only: self.read_only,
            free: self.free,
            stop: self.stop.clone(),
        };
        let copying = set
            .copying
            .insert(tokio::task::spawn_blocking(move || work.copy(ready)));
        let outcome = tokio::select! {
            biased;
            () = stopped(self.stop.clone()) => return None,
            outcome = copying => outcome,
        };
        set.copying = None;
        let outcome = outcome.unwrap_or_else(|e| Err(format!("the copy task failed: {e}")));
        Some((was_open, outcome))
    }

    fn say_stopped(&self, set: &Pending, of: usize) {
        eprintln!(
            "flo2-core: the server is stopping, so the copy of every design ends here, with {} of {of} copied. {} is \
             not a whole set, and is left as it is.",
            set.designs.iter().filter(|d| d.ok).count(),
            set.partial.display()
        );
    }
}

/// Ends when the program is told to stop.
async fn stopped(mut stop: watch::Receiver<bool>) {
    // An error is the sender gone, which is the program ending too.
    let _ = stop.wait_for(|stop| *stop).await;
}

/// What an ask came to.
#[derive(Debug)]
pub(crate) enum Set {
    /// A whole set, where it is and what it holds.
    Whole(PathBuf, CheckpointRun),
    /// The program was told to stop first.
    Stopped,
}

/// One design's copy, on the blocking pool.
struct Work<B: Below> {
    below: B,
    #[cfg(debug_assertions)]
    id: String,
    place: PathBuf,
    read_only: bool,
    free: fn(&Path) -> io::Result<u64>,
    stop: watch::Receiver<bool>,
}

impl<B: Below> Work<B> {
    /// Copy the store and its identity file into the design's folder in the set. `ready` is let go when this ends,
    /// with the store opened for the copy already closed.
    fn copy(self, ready: ForACopy<B>) -> Result<(), String> {
        #[cfg(debug_assertions)]
        held_for_a_test(&self.id, &self.stop);
        if *self.stop.borrow() {
            return Err(STOPPING.to_string());
        }
        std::fs::create_dir(&self.place)
            .map_err(|e| format!("could not make {}: {e}", self.place.display()))?;
        self.fill_its_folder(&ready).inspect_err(|_| {
            // Nothing of it stays in the set to read as a copy. The folder was made just now, by this.
            let _ = std::fs::remove_dir_all(&self.place);
        })
    }

    fn fill_its_folder(&self, ready: &ForACopy<B>) -> Result<(), String> {
        let store = match ready {
            ForACopy::Open(hold) => hold.store(),
            ForACopy::Closed(claim) => claim.store(),
        };
        room_for(store, &self.place, self.free)?;
        let into = self.place.join("graph");
        let id = match ready {
            ForACopy::Open(hold) => {
                let before = hold.design().id();
                hold.design().copy_while_open(&into)?;
                let after = hold.design().id();
                if before != after {
                    return Err(format!(
                        "an import gave it the id {after} while it was being copied, so which id its copy holds is \
                         not known. The next copy takes it whole."
                    ));
                }
                Some((after, hold.design().name()))
            }
            ForACopy::Closed(_) => {
                self.copied_from_the_disk(store, &into)?;
                None
            }
        };
        copy_identity(store, &into, id)?;
        sync_folder(&into)?;
        sync_folder(&self.place)
    }

    /// The copy of a design that is not open: its store opened as a request would open it, and closed again. Nothing
    /// of the design is written; RocksDB tidies its own files, as at any open (reflow2's `checkpoint_store_at`). One
    /// this program would refuse, for the schema version it is written under, is opened for reading only, so it is in
    /// the set and no file of it is changed.
    fn copied_from_the_disk(&self, store: &Path, into: &Path) -> Result<(), String> {
        let place = Place::Folder(store.to_path_buf());
        let mode = if self.read_only || self.below.look_first(&place).is_err() {
            OpenMode::ReadOnly
        } else {
            OpenMode::OpenExisting
        };
        let store = self.below.open(&place, mode).map_err(|e| e.to_string())?;
        let copied = self.below.copy_store(&store, into);
        let closed = self.below.close(store);
        copied.map_err(|e| e.to_string())?;
        closed.map_err(|e| format!("it was copied, and its store could not be closed: {e}"))
    }
}

/// The identity file of the design at `store` beside its copy at `into`, so the copy opens as the same design
/// (reflow2's `copy_identity`). `now` is the id and the name an open design holds: an import into an empty design
/// gives it another id, and its file is written again just after, so a file still naming the old one is put right in
/// the copy.
fn copy_identity(store: &Path, into: &Path, now: Option<(String, String)>) -> Result<(), String> {
    let from = making::identity_path(store);
    let to = making::identity_path(into);
    let copied = || -> io::Result<()> {
        std::fs::copy(&from, &to)?;
        if let Some((id, name)) = now
            && making::read(into)?.is_none_or(|file| file.graph_id != id)
        {
            making::adopted(into, &id, &name)?;
        }
        std::fs::File::open(&to)?.sync_all()
    };
    copied().map_err(|e| {
        format!(
            "the store was copied, and its identity file {} could not be copied beside it: {e}",
            from.display()
        )
    })
}

/// A set being written (reflow2's `Pending`).
#[derive(Debug)]
struct Pending {
    stamp: String,
    partial: PathBuf,
    began: Instant,
    designs: Vec<DesignCopied>,
    /// The copy running now.
    copying: Option<tokio::task::JoinHandle<Result<(), String>>>,
}

impl Pending {
    /// Begin a set under `dir`, made when it is missing, named by the time now, with a number when a set of that
    /// second is there already.
    fn begin(dir: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(dir).map_err(|e| {
            format!(
                "could not make the checkpoint folder {}: {e}",
                dir.display()
            )
        })?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let base = utc_stamp(now);
        for n in 1..1000 {
            let stamp = if n == 1 {
                base.clone()
            } else {
                format!("{base}-{n}")
            };
            let partial = dir.join(format!("{stamp}{PARTIAL}"));
            if dir.join(&stamp).exists() || partial.exists() {
                continue;
            }
            std::fs::create_dir(&partial).map_err(|e| {
                format!("could not make the set's folder {}: {e}", partial.display())
            })?;
            return Ok(Self {
                stamp,
                partial,
                began: Instant::now(),
                designs: Vec::new(),
                copying: None,
            });
        }
        Err(format!(
            "a thousand checkpoint sets are already named {base} in {}",
            dir.display()
        ))
    }

    /// Wait for the copy that was running when the program was told to stop, which holds a store open.
    async fn last_copy_ends(&mut self) {
        if let Some(copying) = self.copying.take() {
            let _ = copying.await;
        }
    }

    /// Write [`RESULT_FILE`] and give the set its name. Everything in the set is on the disk before the name is, so
    /// a name without `.partial` is a whole set after a power cut too.
    fn finish(self) -> Result<(PathBuf, CheckpointRun), String> {
        let failed = self.designs.iter().filter(|d| !d.ok).count();
        let run = CheckpointRun {
            stamp: self.stamp.clone(),
            took_ms: ms(self.began.elapsed()),
            copied: self.designs.len() - failed,
            failed,
            designs: self.designs,
            made_by: format!("flo2-core {}", callpath::VERSION),
        };
        let body = serde_json::to_vec_pretty(&run).map_err(|e| e.to_string())?;
        let result = self.partial.join(RESULT_FILE);
        written(&result, &body)
            .map_err(|e| format!("could not write {}: {e}", result.display()))?;
        sync_folder(&self.partial)?;
        let whole = self.partial.with_file_name(&self.stamp);
        std::fs::rename(&self.partial, &whole).map_err(|e| {
            format!(
                "could not rename {} to {}: {e}",
                self.partial.display(),
                whole.display()
            )
        })?;
        if let Some(dir) = whole.parent() {
            sync_folder(dir)?;
        }
        Ok((whole, run))
    }
}

fn written(path: &Path, body: &[u8]) -> io::Result<()> {
    use std::io::Write as _;
    let mut file = std::fs::File::create(path)?;
    file.write_all(body)?;
    file.sync_all()
}

/// The names in `folder` put on the disk.
fn sync_folder(folder: &Path) -> Result<(), String> {
    #[cfg(unix)]
    std::fs::File::open(folder)
        .and_then(|f| f.sync_all())
        .map_err(|e| format!("could not put {} on the disk: {e}", folder.display()))?;
    #[cfg(not(unix))]
    let _ = folder;
    Ok(())
}

/// The folder under the folder of designs that holds the store at `store`, `<root>/<folder>/.reflow2/graph`.
fn folder_of(store: &Path) -> &OsStr {
    store
        .ancestors()
        .nth(2)
        .and_then(Path::file_name)
        .unwrap_or_default()
}

/// Refuse a copy the disk at `place` has no room for, before anything is written: a disk filled by a backup is one a
/// design can no longer be written on. What it writes is the whole store, or, where a file of the store can be given
/// a second name at `place`, only what is not in a finished table: RocksDB links those and copies the rest.
fn room_for(
    store: &Path,
    place: &Path,
    free: impl Fn(&Path) -> io::Result<u64>,
) -> Result<(), String> {
    let measured = || -> io::Result<(u64, u64)> {
        // Tried, not worked out from the disk's number: two mounts of one disk refuse a link between them.
        let trial = place.join("link-trial");
        let links = std::fs::hard_link(store.join("CURRENT"), &trial).is_ok();
        if links {
            std::fs::remove_file(&trial)?;
        }
        let mut needed = 0;
        for file in std::fs::read_dir(store)? {
            let file = file?;
            if !(links && file.path().extension().is_some_and(|e| e == "sst")) {
                needed += match file.metadata() {
                    Ok(about) => about.len(),
                    // An open store drops a file it no longer needs while this reads.
                    Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
                    Err(e) => return Err(e),
                };
            }
        }
        Ok((needed, free(place)?))
    };
    let (needed, free) = measured().map_err(|e| {
        format!(
            "the room its copy needs at {} could not be read: {e}",
            place.display()
        )
    })?;
    if needed > free {
        return Err(format!(
            "its copy needs {needed} bytes and the disk at {} has {free} free. Nothing of it was copied.",
            place.display()
        ));
    }
    Ok(())
}

/// The bytes the disk at `place` has free for this program.
pub fn free_at(place: &Path) -> io::Result<u64> {
    #[cfg(unix)]
    {
        let disk = rustix::fs::statvfs(place)?;
        Ok(disk.f_bavail.saturating_mul(disk.f_frsize))
    }
    #[cfg(not(unix))]
    {
        let _ = place;
        Ok(u64::MAX)
    }
}

fn ms(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}

/// Seconds since 1970-01-01 as `YYYY-MM-DDTHHMMSSZ`, reflow2's `utc_stamp`: a name a folder can have anywhere.
fn utc_stamp(secs: u64) -> String {
    let (days, of_day) = (secs / 86_400, secs % 86_400);
    // The day's date, counted from 0000-03-01 so a leap day ends a year (reflow2's `civil_from_days`).
    let z = days + 719_468;
    let (era, day_of_era) = (z / 146_097, z % 146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * from_march + 2) / 5 + 1;
    let month = if from_march < 10 {
        from_march + 3
    } else {
        from_march - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}{:02}{:02}Z",
        of_day / 3600,
        of_day % 3600 / 60,
        of_day % 60
    )
}

/// A test's way to hold a design's copy before it begins, with the design held or claimed (debug builds only, as
/// `FLO2_CORE_TEST_CALL_DELAY` holds a call): `FLO2_CORE_TEST_COPY_DELAY=<graph id>=<milliseconds>`. A stop ends it.
/// A release build has no such seam.
#[cfg(debug_assertions)]
fn held_for_a_test(id: &str, stop: &watch::Receiver<bool>) {
    let Ok(spec) = std::env::var("FLO2_CORE_TEST_COPY_DELAY") else {
        return;
    };
    let Some(ms) = spec.split(',').find_map(|one| {
        let (named, ms) = one.split_once('=')?;
        (named.trim() == id).then(|| ms.trim().parse::<u64>().ok())?
    }) else {
        return;
    };
    eprintln!("flo2-core: a test holds the copy of design {id} for {ms} ms.");
    let until = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < until && !*stop.borrow() {
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_is_named_by_the_time_as_reflow2_names_one() {
        for (secs, stamp) in [
            (0, "1970-01-01T000000Z"),
            (951_827_696, "2000-02-29T123456Z"),
            (1_798_675_199, "2026-12-30T235959Z"),
            (4_107_542_400, "2100-03-01T000000Z"),
        ] {
            assert_eq!(utc_stamp(secs), stamp);
        }
    }

    #[test]
    fn a_folder_for_the_copies_is_refused_inside_the_folder_of_designs_however_it_is_named() {
        let dir = std::env::temp_dir().join(format!("flo2-core-inside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (designs, elsewhere) = (dir.join("designs"), dir.join("elsewhere"));
        std::fs::create_dir_all(&designs).unwrap();
        let store = crate::folder::store_under(&elsewhere);
        std::fs::create_dir_all(&store).unwrap();
        making::write_once(&store, &making::from_record("aaaaaaaaaaaaaaaa", "a")).unwrap();
        let why = refused(&designs.join("copies"), &designs).expect("refused");
        assert!(
            why.starts_with("--checkpoint-dir (or REFLOW2_CHECKPOINT_DIR) names ")
                && why.contains("Nothing was opened and nothing was written."),
            "{why}"
        );
        assert!(refused(&designs, &designs).is_some(), "the folder itself");
        assert!(
            refused(&elsewhere.join("../designs/x"), &designs).is_some(),
            "a path that climbs back in"
        );
        for beside in ["copies", "designs-copies"] {
            assert_eq!(refused(&dir.join(beside), &designs), None, "{beside}");
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(&designs, dir.join("link")).unwrap();
            assert!(refused(&dir.join("link/copies"), &designs).is_some());
            // A design whose folder is a link to another place: its own folder takes no copy either.
            assert_eq!(refused(&elsewhere.join("copies"), &designs), None);
            symlink(&elsewhere, designs.join("a")).unwrap();
            assert!(refused(&elsewhere.join("copies"), &designs).is_some());
        }
        assert!(!designs.join("copies").exists(), "nothing was made");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(all(test, unix, feature = "rocksdb"))]
mod on_disk {
    use super::*;
    use crate::AsItRuns;
    use crate::designs::Settings;
    use crate::designs::tests::{
        closed_and_removed, designs, files_below, made, real, scratch, written_under,
    };
    use crate::folder::store_under;
    use store::Store;

    /// What asks for a set of `designs`, whose folder is `root`, into `<root>-copies`; and what tells it to stop.
    fn backup(designs: &Designs<AsItRuns>, root: &Path) -> (Backup<AsItRuns>, watch::Sender<bool>) {
        let (tell, stop) = watch::channel(false);
        let mut dir = root.as_os_str().to_os_string();
        dir.push("-copies");
        let dir = PathBuf::from(dir);
        let _ = std::fs::remove_dir_all(&dir);
        let backup = Backup {
            designs: designs.clone(),
            root: root.to_path_buf(),
            read_only: false,
            dir: Some(dir),
            free: free_at,
            stop,
        };
        (backup, tell)
    }

    async fn whole(backup: &Backup<AsItRuns>) -> (PathBuf, CheckpointRun) {
        let dir = backup.dir.clone().unwrap();
        match backup.one_set(&dir).await.expect("a set") {
            Set::Whole(at, run) => (at, run),
            Set::Stopped => panic!("nobody told it to stop"),
        }
    }

    /// A design under a schema version this program does not know is never served, and no file of it is changed
    /// (detailed design 3, choice G4). It is still copied, since a backup without it would be missing a design, and
    /// its files are as they were afterwards.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_design_under_a_version_not_known_is_copied_with_every_file_as_it_was() {
        let root = scratch("backup-version");
        made(&root, "later");
        let store = store_under(&root.join("later"));
        written_under(&store, 1, 2);
        let before = files_below(&root);
        let d = designs(&root, 8, None);
        let (backup, _tell) = backup(&d, &root);
        let (at, run) = whole(&backup).await;
        assert_eq!((run.copied, run.failed), (1, 0), "{run:?}");
        assert!(files_below(&root) == before, "a file of it changed");
        // The copy is the design: put back to the version known, it opens with its last commit.
        let copy = at.join("later/graph");
        written_under(&copy, 2, 1);
        written_under(&store, 2, 1);
        assert_eq!(opened(&copy), opened(&store));
        closed_and_removed(&d, &root).await;
        std::fs::remove_dir_all(backup.dir.unwrap()).unwrap();
    }

    /// The id and the last commit of the design a copy holds, opened as this program opens a design, and the id its
    /// identity file names.
    fn opened(copy: &Path) -> (String, u64, String) {
        let place = Place::Folder(copy.to_path_buf());
        let store = Store::open(&place, &callpath::key_spaces(), OpenMode::OpenExisting).unwrap();
        let commit = store.last_commit_number().get();
        let design = callpath::put_together(&place, store, None).unwrap();
        let id = design.id();
        design.take_apart().unwrap().close().unwrap();
        (id, commit, making::read(copy).unwrap().unwrap().graph_id)
    }

    /// The layout and the result file are reflow2's: every design, open or not, in one set, each with its identity
    /// file, and a design that was not open is not open afterwards.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_set_holds_every_design_open_or_not_with_reflow2s_result_beside_them() {
        let root = scratch("backup-set");
        let (a, b) = (made(&root, "first"), made(&root, "second"));
        let d = designs(&root, 8, None);
        drop(d.hold(&a).await.unwrap());
        let (backup, _tell) = backup(&d, &root);
        let (at, run) = whole(&backup).await;
        assert_eq!((run.copied, run.failed), (2, 0), "{run:?}");
        assert_eq!(d.open_count().await, 1, "copying opens no design");
        assert_eq!(at.parent(), backup.dir.as_deref());
        for (folder, id) in [("first", &a), ("second", &b)] {
            let place = at.join(folder);
            let mut held: Vec<_> = std::fs::read_dir(&place)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            held.sort();
            assert_eq!(held, ["graph", "graph.id.json"]);
            assert_eq!(
                std::fs::read(place.join("graph.id.json")).unwrap(),
                std::fs::read(making::identity_path(&store_under(&root.join(folder)))).unwrap()
            );
            let (held, _, named) = opened(&place.join("graph"));
            assert_eq!((&held, &named), (id, id));
        }
        let result: serde_json::Value =
            serde_json::from_slice(&std::fs::read(at.join("result.json")).unwrap()).unwrap();
        assert_eq!(result["stamp"], at.file_name().unwrap().to_str().unwrap());
        assert_eq!(
            result["made_by"],
            format!("flo2-core {}", callpath::VERSION)
        );
        let names = |v: &serde_json::Value| -> Vec<String> {
            v.as_object().unwrap().keys().cloned().collect()
        };
        let mut fields = names(&result);
        fields.sort();
        assert_eq!(
            fields,
            ["copied", "designs", "failed", "made_by", "stamp", "took_ms"]
        );
        for one in result["designs"].as_array().unwrap() {
            let mut fields = names(one);
            fields.sort();
            assert_eq!(fields, ["folder", "graph_id", "ok", "took_ms", "was_open"]);
            assert_eq!(one["ok"], true);
            let first = one["graph_id"] == a.as_str();
            assert_eq!(one["was_open"], first);
            assert_eq!(one["folder"], if first { "first" } else { "second" });
        }
        // Another set beside it, under a name of its own even within the same second.
        let (again, _) = whole(&backup).await;
        assert_ne!(again, at);
        assert!(at.join("result.json").is_file(), "the first is kept");
        std::fs::remove_dir_all(backup.dir.unwrap()).unwrap();
        closed_and_removed(&d, &root).await;
    }

    /// One that cannot be copied is named with why, open or not, leaves nothing in the set, and the rest are done.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_design_that_cannot_be_copied_is_named_and_the_rest_are_copied() {
        let root = scratch("backup-failed");
        let good = made(&root, "good");
        let broken = made(&root, "broken");
        let held = made(&root, "held");
        std::fs::write(
            store_under(&root.join("broken")).join("CURRENT"),
            "MANIFEST-999999\n",
        )
        .unwrap();
        // Another holder of the store, as a program started on it from the shell is.
        let holding = Store::open(
            &Place::Folder(store_under(&root.join("held"))),
            &callpath::key_spaces(),
            OpenMode::OpenExisting,
        )
        .unwrap();
        let d = designs(&root, 8, None);
        let (backup, _tell) = backup(&d, &root);
        let (at, run) = whole(&backup).await;
        assert_eq!((run.copied, run.failed), (1, 2), "{run:?}");
        for one in &run.designs {
            assert_eq!(one.ok, one.graph_id == good, "{one:?}");
            assert_eq!(one.error.is_none(), one.ok);
            assert_eq!(at.join(&one.folder).exists(), one.ok, "{one:?}");
        }
        let why = |id: &str| {
            let one = run.designs.iter().find(|one| one.graph_id == id).unwrap();
            one.error.clone().unwrap()
        };
        assert!(why(&held).contains("held by another process"), "{run:?}");
        assert!(!why(&broken).is_empty());
        let (id, ..) = opened(&at.join("good").join("graph"));
        assert_eq!(id, good);
        holding.close().unwrap();
        std::fs::remove_dir_all(backup.dir.unwrap()).unwrap();
        closed_and_removed(&d, &root).await;
    }

    /// With no room on the disk nothing of a design is copied, open or not, and the set says why. The room asked for
    /// is the whole store where its files cannot be linked, and less where they can.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_copy_the_disk_has_no_room_for_is_refused_before_anything_is_written() {
        let root = scratch("backup-room");
        let (a, _) = (made(&root, "first"), made(&root, "second"));
        let d = designs(&root, 8, None);
        drop(d.hold(&a).await.unwrap());
        let (mut backup, _tell) = backup(&d, &root);
        backup.free = |_| Ok(10);
        let (at, run) = whole(&backup).await;
        assert_eq!((run.copied, run.failed), (0, 2), "{run:?}");
        for one in &run.designs {
            let why = one.error.as_deref().unwrap();
            assert!(
                why.starts_with("its copy needs ")
                    && why.ends_with(" has 10 free. Nothing of it was copied."),
                "{why}"
            );
        }
        let left: Vec<_> = std::fs::read_dir(&at).unwrap().collect();
        assert_eq!(left.len(), 1, "the result file alone: {left:?}");

        let store = store_under(&root.join("second"));
        let linked = backup.dir.clone().unwrap().join("room");
        std::fs::create_dir_all(&linked).unwrap();
        let tables: u64 = std::fs::read_dir(&store)
            .unwrap()
            .map(|f| f.unwrap())
            .filter(|f| f.path().extension().is_some_and(|e| e == "sst"))
            .map(|f| f.metadata().unwrap().len())
            .sum();
        let all: u64 = std::fs::read_dir(&store)
            .unwrap()
            .map(|f| f.unwrap().metadata().unwrap().len())
            .sum();
        assert!(tables > 0 && tables < all);
        room_for(&store, &linked, |_| Ok(all - tables)).expect("the tables are linked");
        room_for(&store, &linked, |_| Ok(all - tables - 1)).unwrap_err();
        assert_eq!(std::fs::read_dir(&linked).unwrap().count(), 0);
        // Where no link can be made, here because the place is not there, the whole store is needed.
        let gone = linked.join("gone");
        room_for(&store, &gone, |_| Ok(all)).unwrap();
        room_for(&store, &gone, |_| Ok(all - 1)).unwrap_err();
        std::fs::remove_dir_all(backup.dir.unwrap()).unwrap();
        closed_and_removed(&d, &root).await;
    }

    /// An import into an empty design gives it another id while it is open. Its copy is taken through the store the
    /// program holds, though the folder now names it by an id the program did not open it by, and opens under the id
    /// its store holds, though its identity file still names another.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_design_open_under_another_id_than_its_file_names_is_copied_under_the_id_it_holds() {
        let root = scratch("backup-id");
        let a = made(&root, "first");
        let d = designs(&root, 8, None);
        let hold = d.hold(&a).await.unwrap();
        making::adopted(hold.store(), "ffffffffffffffff", "x").unwrap();
        let (backup, _tell) = backup(&d, &root);
        let (at, run) = whole(&backup).await;
        assert_eq!((run.copied, run.failed), (1, 0), "{run:?}");
        assert!(run.designs[0].was_open);
        let (id, _, named) = opened(&at.join("first").join("graph"));
        assert_eq!((&id, &named), (&a, &a));
        drop(hold);
        std::fs::remove_dir_all(backup.dir.unwrap()).unwrap();
        closed_and_removed(&d, &root).await;
    }

    /// A program started with `--read-only` holds each design for reading only, and its copies are whole too.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_program_serving_for_reading_only_copies_every_design() {
        let root = scratch("backup-read-only");
        let (a, b) = (made(&root, "first"), made(&root, "second"));
        let settings = Settings {
            read_only: true,
            max_open: 8,
            idle: None,
        };
        let d = Designs::new(real(), root.clone(), settings);
        drop(d.hold(&a).await.unwrap());
        let (mut backup, _tell) = backup(&d, &root);
        backup.read_only = true;
        let (at, run) = whole(&backup).await;
        assert_eq!((run.copied, run.failed), (2, 0), "{run:?}");
        for (folder, id) in [("first", a), ("second", b)] {
            let (copied, commit, _) = opened(&at.join(folder).join("graph"));
            assert_eq!(copied, id);
            let (_, original, _) = opened_read_only(&root.join(folder));
            assert_eq!(commit, original);
        }
        std::fs::remove_dir_all(backup.dir.unwrap()).unwrap();
        closed_and_removed(&d, &root).await;
    }

    fn opened_read_only(design: &Path) -> (String, u64, String) {
        let at = store_under(design);
        let place = Place::Folder(at.clone());
        let store = Store::open(&place, &callpath::key_spaces(), OpenMode::ReadOnly).unwrap();
        let commit = store.last_commit_number().get();
        store.close().unwrap();
        let named = making::read(&at).unwrap().unwrap().graph_id;
        (named.clone(), commit, named)
    }

    /// A folder of designs that cannot be read gives no set: an empty one would read as a copy of everything.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_folder_of_designs_that_cannot_be_read_gives_no_set() {
        let root = scratch("backup-unread");
        let d = designs(&root, 8, None);
        let (backup, _tell) = backup(&d, &root);
        std::fs::remove_dir(&root).unwrap();
        let dir = backup.dir.clone().unwrap();
        let why = backup.one_set(&dir).await.unwrap_err();
        assert!(why.starts_with("the folder of designs "), "{why}");
        assert!(!dir.exists());
    }
}
