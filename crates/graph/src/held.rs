//! The records and links of a design held in memory, read and decoded once, for a reading that asks for nearly all of
//! them again and again (detailed design 3, section 6; build 8, step 10, and 2026-12-23).
//!
//! A reading of a whole design, as the gap checks and the loop's reading are, asks for the records of a type and for the
//! links at one record after another, check after check. Asked of the store, each answer is found by its key, copied out
//! and decoded again: eight tenths of what `loop_status` took. So such a reading says so first
//! ([`crate::Reader::hold_links`]), and the view reads the two key spaces that hold records and links once from end to
//! end, decodes each value once, and answers from memory: the same records and links in the store's key order. A reading
//! that goes over every record once, as an export does, does not ask for it.
//!
//! An open design has one place for what is held of it ([`Held`]), which every view of it shares. What was read at one
//! commit is carried to the next: the place keeps what each commit wrote, and it is put on the first time a view of a
//! later commit is asked for anything. Nothing is copied but what a commit changed and the short run it stands in; the
//! two share the rest. A writer keeps a copy of its own few writes and does no more.
//!
//! The designs open in one process share one room ([`Room`]). When what they hold between them takes more, the design
//! least recently asked is let go of first, and is read from the store, with the same answers, until a reading of the whole
//! of it asks again. Every piece held carries its own weight ([`Weight`]) and takes it off the count when it is freed, so
//! a piece two commits share is counted once and one that was replaced not at all.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::hash::{BuildHasher, RandomState};
use std::ops::Deref;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, Weak};

use store::StoreView;

use crate::layout::{CODE_LEN, Layout, Space};
use crate::open::lock;
use crate::stamps::{decode_properties, decode_record};
use crate::view::Source;
use crate::{GraphError, Properties, Value};

/// The most memory held for all the designs open in one process, as it is counted here.
///
/// Set by measurement (2026-12-24): a design of the largest size takes 64 MiB, and with eight of them all in use, in a
/// container of 1 GiB, this leaves a third of it free.
const MOST_HELD: usize = 256 * 1024 * 1024;

/// How many records and links may be written after a reading of the whole design before the next such reading. Past
/// that no such reading is being made, or an import has written most of the design anew: what was held is let go.
const MOST_WRITTEN: usize = 1024;

/// What is held is kept as of the last commit it was asked at and so many before it, for the calls that began before a
/// write. They share all but what was written between them.
const COMMITS_KEPT: usize = 3;

/// A type's code, as the keys hold it.
type Code = [u8; CODE_LEN];

/// One key a commit wrote and its value, or that it was deleted.
pub(crate) type WrittenKey = (Space, Vec<u8>, Option<Vec<u8>>);

// =================================================================================================================
// The room the open designs share, and what each piece in it weighs
// =================================================================================================================

/// The memory the designs open in one process may hold between them.
pub(crate) struct Room {
    most: usize,
    taken: AtomicUsize,
    /// One more each time a design is asked for what it holds: what says which was asked last.
    asks: AtomicU64,
    designs: Mutex<Vec<Weak<Held>>>,
    /// Taken while it is settled how much of a design is read, so that two are not given the same room.
    settling: Mutex<()>,
    /// The bytes of the records now being read, of designs whose reading is not done.
    records_coming: AtomicUsize,
}

impl Room {
    /// The one room of this process.
    pub(crate) fn of_the_process() -> Arc<Room> {
        static ROOM: LazyLock<Arc<Room>> = LazyLock::new(|| Room::of(MOST_HELD));
        Arc::clone(&ROOM)
    }

    pub(crate) fn of(most: usize) -> Arc<Room> {
        Arc::new(Room {
            most,
            taken: AtomicUsize::new(0),
            asks: AtomicU64::new(0),
            designs: Mutex::default(),
            settling: Mutex::default(),
            records_coming: AtomicUsize::new(0),
        })
    }

    /// Whether what is held fits, once every design that has to be let go of for `asking` has been: the least recently
    /// asked first, and none that a call is reading, since that would free nothing.
    fn fits(&self, asking: &Held) -> bool {
        self.fits_in(self.most, asking)
    }

    /// Whether the records fit that are being read for `asking`. They leave the last of the room to links.
    fn fits_records(&self, asking: &Held) -> bool {
        self.fits_in(self.most - self.for_links(), asking)
    }

    /// The part of the room that no records are read into. With the room full of records, a call that comes for a design
    /// no other is reading would have not even its links.
    fn for_links(&self) -> usize {
        self.most / 8
    }

    fn fits_in(&self, most: usize, asking: &Held) -> bool {
        while self.taken.load(Ordering::Relaxed) > most {
            let mut others = self.others(asking);
            others.sort_by_key(|held| held.asked.load(Ordering::Relaxed));
            if !others.iter().any(|held| held.let_go_unless_in_use()) {
                return self.taken.load(Ordering::Relaxed) <= most;
            }
        }
        true
    }

    /// Whether links fit that are being read for `asking`: they go before the records still being read of any design, which
    /// give way, as [`Room::fits_records`] then says to their reader. Links take less, and to do without them costs more.
    fn fits_links(&self, asking: &Held) -> bool {
        let coming = self.records_coming.load(Ordering::Relaxed);
        self.taken.load(Ordering::Relaxed).saturating_sub(coming) <= self.most || self.fits(asking)
    }

    #[cfg(test)]
    pub(crate) fn taken(&self) -> usize {
        self.taken.load(Ordering::Relaxed)
    }

    /// The most `asking` could take besides, were every design let go of that no call is reading and that is not being
    /// read from the store. One that is takes what it will when it is done.
    fn left_for(&self, asking: &Held) -> usize {
        let takes = |held: &Held| {
            let now = held.count.takes.load(Ordering::Relaxed);
            let will = held.will_take.load(Ordering::Relaxed);
            let stays = held.is_in_use() || will > 0;
            if stays { now.max(will) } else { 0 }
        };
        let others = self.others(asking);
        let taken = others.iter().map(|held| takes(held)).sum::<usize>() + takes(asking);
        self.most.saturating_sub(taken)
    }

    fn others(&self, asking: &Held) -> Vec<Arc<Held>> {
        let designs = lock(&self.designs);
        let open = designs.iter().filter_map(Weak::upgrade);
        open.filter(|held| !std::ptr::eq(Arc::as_ptr(held), asking))
            .collect()
    }
}

/// How many bytes are held of one design, whatever holds them, and the room they are in.
struct Count {
    room: Arc<Room>,
    takes: AtomicUsize,
    /// The design's count, when this is the count of one reading of it: what is there from other readings, and is freed
    /// while this one goes on, does not tell how large the design is.
    of: Option<Arc<Count>>,
}

impl Count {
    fn of_a_reading(design: &Arc<Count>) -> Arc<Count> {
        Arc::new(Count {
            room: Arc::clone(&design.room),
            takes: AtomicUsize::new(0),
            of: Some(Arc::clone(design)),
        })
    }

    /// The numbers one piece is on.
    fn all(&self) -> impl Iterator<Item = &AtomicUsize> {
        let design = self.of.as_deref().map(|design| &design.takes);
        [&self.takes, &self.room.taken].into_iter().chain(design)
    }
}

/// The bytes one piece takes, on the design's count and the room's for as long as the piece is there.
struct Weight {
    count: Arc<Count>,
    bytes: usize,
}

impl Weight {
    fn new(count: &Arc<Count>, bytes: usize) -> Self {
        for number in count.all() {
            number.fetch_add(bytes, Ordering::Relaxed);
        }
        Weight {
            count: Arc::clone(count),
            bytes,
        }
    }

    fn becomes(&mut self, bytes: usize) {
        if bytes != self.bytes {
            *self = Weight::new(&self.count, bytes);
        }
    }
}

impl Drop for Weight {
    fn drop(&mut self) {
        for number in self.count.all() {
            number.fetch_sub(self.bytes, Ordering::Relaxed);
        }
    }
}

/// What the allocator and the counts around one allocation take, about.
const AROUND: usize = 40;

/// A list or a map, and what it takes without what it points to.
trait Weighs {
    fn bytes(&self) -> usize;
}

impl<T> Weighs for Vec<T> {
    fn bytes(&self) -> usize {
        self.capacity() * size_of::<T>() + AROUND
    }
}

/// A piece with its weight. A copy is a piece of its own and is weighed again.
struct Weighed<T> {
    piece: T,
    weight: Weight,
}

impl<T: Weighs> Weighed<T> {
    fn new(count: &Arc<Count>, piece: T) -> Self {
        let weight = Weight::new(count, piece.bytes());
        Weighed { piece, weight }
    }

    fn change<R>(&mut self, change: impl FnOnce(&mut T) -> R) -> R {
        let given = change(&mut self.piece);
        self.weight.becomes(self.piece.bytes());
        given
    }
}

impl<T: Weighs + Clone> Clone for Weighed<T> {
    fn clone(&self) -> Self {
        Weighed::new(&self.weight.count, self.piece.clone())
    }
}

impl<T> Deref for Weighed<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.piece
    }
}

/// Properties held, shared by every list they stand in. Most links have none, and those take nothing.
#[derive(Clone, Default)]
pub(crate) struct Kept(Option<Arc<(Properties, Weight)>>);

impl Kept {
    /// `stored` is how many bytes the store keeps them in, and `beside` what else is to be counted with them.
    fn new(count: &Arc<Count>, properties: Properties, stored: usize, beside: usize) -> Self {
        /// How many names a node of the map holds, and how many it is left with when names come in order.
        const NODE: usize = 11;
        const LEFT: usize = 6;
        let names = properties.len();
        if names + beside == 0 {
            return Kept(None);
        }
        let nodes = names.div_ceil(LEFT) * (NODE * size_of::<(String, Value)>() + AROUND);
        // Each name and each value is an allocation of its own; the bytes in them are the ones stored.
        let bytes = stored + names * AROUND + nodes + 2 * AROUND + beside;
        Kept(Some(Arc::new((properties, Weight::new(count, bytes)))))
    }

    pub(crate) fn properties(&self) -> &Properties {
        static NONE: Properties = Properties::new();
        self.0.as_ref().map_or(&NONE, |kept| &kept.0)
    }
}

// =================================================================================================================
// What is held of one design
// =================================================================================================================

/// The one place for what is held of an open design.
pub(crate) struct Held {
    count: Arc<Count>,
    /// When it was last asked, by the room's count of asks.
    asked: AtomicU64,
    /// About how many bytes the design's links take, held, and about how many the whole of it; nothing until it has been
    /// read once.
    links: AtomicUsize,
    whole: AtomicUsize,
    /// What it will take when the reading now under way is done; nothing when there is none.
    will_take: AtomicUsize,
    /// Whether there is anything to ask for: looked at before any lock is taken.
    holds: AtomicBool,
    /// Taken by the one that reads the design or carries it to a later commit; another that wants it waits, so it is
    /// read from end to end once for as long as it is held. Neither a commit nor a view that finds what it asks for
    /// takes it.
    making: Mutex<()>,
    /// Never held while anything is read, made or freed at length.
    now: Mutex<Now>,
    /// A copy is with each view that reads what is held.
    in_use: Arc<()>,
}

#[derive(Default)]
struct Now {
    /// The design as of the last commits it was asked at, the earliest first.
    designs: Vec<(u64, Arc<HeldDesign>)>,
    /// What each commit after the earliest of them wrote, or after the one now being read.
    written: VecDeque<(u64, Arc<Weighed<OneCommits>>)>,
    /// The commit the design is being read at.
    reading: Option<u64>,
    /// The last commit made since the design was opened.
    latest: u64,
    /// How many records and links were written since a reading last asked for the design to be held.
    written_since: usize,
}

/// How much of a design is held, or is to be.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Much {
    Nothing,
    Links,
    Whole,
}

/// How much of a design is to be read. The design has its room while this is there.
struct Settled<'a> {
    held: &'a Held,
    much: Much,
}

impl Drop for Settled<'_> {
    fn drop(&mut self) {
        self.held.will_take.store(0, Ordering::Relaxed);
    }
}

/// The records being read of one design, on the room's count of them until the reading is done.
struct RecordsComing<'a> {
    room: &'a Room,
    bytes: usize,
}

impl RecordsComing<'_> {
    fn are(&mut self, bytes: usize) {
        let coming = &self.room.records_coming;
        coming.fetch_add(bytes, Ordering::Relaxed);
        coming.fetch_sub(self.bytes, Ordering::Relaxed);
        self.bytes = bytes;
    }
}

impl Drop for RecordsComing<'_> {
    fn drop(&mut self) {
        self.are(0);
    }
}

/// What one commit wrote.
struct OneCommits(Vec<WrittenKey>);

impl Weighs for OneCommits {
    fn bytes(&self) -> usize {
        let in_each = self.0.iter().map(|(_, key, value)| {
            key.capacity() + value.as_ref().map_or(0, Vec::capacity) + 2 * AROUND
        });
        self.0.bytes() + in_each.sum::<usize>()
    }
}

/// What a view reads: the design held, which no one lets go of while the view is there.
#[derive(Clone)]
pub(crate) struct InUse {
    design: Arc<HeldDesign>,
    _held: Arc<()>,
}

impl Deref for InUse {
    type Target = HeldDesign;

    fn deref(&self) -> &HeldDesign {
        &self.design
    }
}

impl Now {
    fn at(&self, commit: u64) -> Option<&Arc<HeldDesign>> {
        let (_, design) = self.designs.iter().find(|(at, _)| *at == commit)?;
        Some(design)
    }
}

impl Held {
    pub(crate) fn in_room(room: &Arc<Room>) -> Arc<Self> {
        let held = Arc::new(Held {
            count: Arc::new(Count {
                room: Arc::clone(room),
                takes: AtomicUsize::new(0),
                of: None,
            }),
            asked: AtomicU64::new(0),
            links: AtomicUsize::new(0),
            whole: AtomicUsize::new(0),
            will_take: AtomicUsize::new(0),
            holds: AtomicBool::new(false),
            making: Mutex::default(),
            now: Mutex::default(),
            in_use: Arc::default(),
        });
        let mut designs = lock(&room.designs);
        designs.retain(|held| held.strong_count() > 0);
        designs.push(Arc::downgrade(&held));
        held
    }

    /// What is held as of this commit, for a view that did not ask for it to be: what is there, or what was written
    /// since put on it.
    pub(crate) fn take(&self, layout: Layout, commit: u64) -> Option<InUse> {
        if !self.holds.load(Ordering::Acquire) {
            return None;
        }
        self.is_asked();
        if let Some(design) = lock(&self.now).at(commit) {
            return Some(self.used(design));
        }
        let _making = lock(&self.making);
        self.carried(layout, commit)
    }

    /// A reading of the whole design is under way: what is held of it goes on being carried.
    pub(crate) fn is_wanted(&self) {
        self.is_asked();
        lock(&self.now).written_since = 0;
    }

    /// The design as of this commit, held from now on: read from end to end now, when it is not held.
    pub(crate) fn hold(
        &self,
        layout: Layout,
        commit: u64,
        view: &(dyn StoreView + 'static),
    ) -> Option<InUse> {
        let making = lock(&self.making);
        let settled = self.settle_how_much();
        if let Some(design) = self.carried(layout, commit)
            && design.holds() >= settled.much
        {
            return Some(design);
        }
        let mut now = lock(&self.now);
        if now.latest > commit {
            // An earlier commit than the last is read for the one that asks, and what is held stays as it is.
            drop((now, making));
            let design = HeldDesign::read(layout, view, self, settled.much).ok()?;
            return Some(self.used(&Arc::new(design)));
        }
        let gone = self.empty(&mut now);
        now.reading = Some(commit);
        drop(now);
        drop(gone);
        let design = HeldDesign::read(layout, view, self, settled.much);
        let design = design.ok().map(Arc::new);
        let mut now = lock(&self.now);
        // Unless it was let go of while it was read, by a commit that wrote too much for it to be carried on.
        if now.reading.take() == Some(commit) {
            match &design {
                Some(design) => {
                    now.designs.push((commit, Arc::clone(design)));
                    self.holds.store(true, Ordering::Release);
                }
                None => now.written.clear(),
            }
        }
        drop(now);
        Some(self.used(&design?))
    }

    /// Whether what a commit writes is to be kept, when it writes so many records and links.
    pub(crate) fn is_carried_past(&self, written: usize) -> bool {
        let now = lock(&self.now);
        (!now.designs.is_empty() || now.reading.is_some())
            && now.written_since + written <= MOST_WRITTEN
    }

    /// The design is at this commit now, which wrote `written`: `None` when it is not to be kept.
    pub(crate) fn after(&self, commit: u64, written: Option<Vec<WrittenKey>>) {
        let mut now = lock(&self.now);
        now.latest = commit;
        let kept = match written {
            Some(written) if !now.designs.is_empty() || now.reading.is_some() => {
                now.written_since += written.len();
                let written = Weighed::new(&self.count, OneCommits(written));
                now.written.push_back((commit, Arc::new(written)));
                true
            }
            _ => false,
        };
        drop(now);
        if !kept || !self.count.room.fits(self) {
            self.let_go();
        }
    }

    /// What is held as of this commit: as it is there, or the last before it with what was written since put on. Asked by
    /// the one that has `making`.
    fn carried(&self, layout: Layout, commit: u64) -> Option<InUse> {
        let (from, earlier, written) = {
            let now = lock(&self.now);
            if let Some(design) = now.at(commit) {
                return Some(self.used(design));
            }
            let mut before = now.designs.iter().rev().filter(|(at, _)| *at < commit);
            let (from, earlier) = before.next()?.clone();
            let since = now.written.iter();
            let since = since.filter(|(at, _)| (from + 1..=commit).contains(at));
            let written: Vec<_> = since.map(|(_, written)| Arc::clone(written)).collect();
            (from, earlier, written)
        };
        // Every commit between them, or something was written that is not known here.
        if written.len() as u64 != commit - from {
            return None;
        }
        let mut design = (*earlier).clone();
        for (space, key, value) in written.iter().flat_map(|commit| commit.0.iter()) {
            let put = design.write(&self.count, layout, *space, key, value.as_deref());
            put.ok()?;
        }
        drop((earlier, written));
        if !self.count.room.fits(self) {
            drop(design);
            self.let_go();
            return None;
        }
        let design = Arc::new(design);
        let mut gone = Vec::new();
        let mut now = lock(&self.now);
        if !now.designs.is_empty() {
            now.designs.push((commit, Arc::clone(&design)));
            now.designs.sort_by_key(|(at, _)| *at);
            if now.designs.len() > COMMITS_KEPT {
                gone.push(now.designs.remove(0));
            }
            let first = now.designs[0].0;
            now.written.retain(|(at, _)| *at > first);
        }
        drop(now);
        drop(gone);
        Some(self.used(&design))
    }

    #[cfg(test)]
    pub(crate) fn takes(&self) -> usize {
        self.count.takes.load(Ordering::Relaxed)
    }

    #[cfg(test)]
    pub(crate) fn whole(&self) -> usize {
        self.whole.load(Ordering::Relaxed)
    }

    /// As if so many bytes were being read of this design, `as_records` or not, while `meanwhile` is done.
    #[cfg(test)]
    pub(crate) fn while_reading(&self, bytes: usize, as_records: bool, meanwhile: impl FnOnce()) {
        let _taken = Weight::new(&self.count, bytes);
        let room = &self.count.room;
        let mut coming = RecordsComing { room, bytes: 0 };
        coming.are(if as_records { bytes } else { 0 });
        meanwhile();
    }

    fn is_asked(&self) {
        let ask = self.count.room.asks.fetch_add(1, Ordering::Relaxed);
        self.asked.store(ask + 1, Ordering::Relaxed);
    }

    fn used(&self, design: &Arc<HeldDesign>) -> InUse {
        InUse {
            design: Arc::clone(design),
            _held: Arc::clone(&self.in_use),
        }
    }

    /// How much of the design there may be room for, as far as it is known what it takes: its lists take an eighth more while
    /// they are read. Settled before any other design is let go of for it, which would be for nothing. The room is the
    /// design's for as long as what is given back is there.
    fn settle_how_much(&self) -> Settled<'_> {
        let read = |takes: &AtomicUsize| {
            let takes = takes.load(Ordering::Relaxed);
            takes + takes / 8
        };
        let (links, whole) = (read(&self.links), read(&self.whole));
        let _one = lock(&self.count.room.settling);
        let left = self.count.room.left_for(self);
        let for_links = self.count.room.for_links();
        let (much, takes) = if whole <= left.saturating_sub(for_links) {
            (Much::Whole, whole)
        } else if links <= left {
            (Much::Links, links)
        } else {
            (Much::Nothing, 0)
        };
        // One, where it is not known: that the design is being read is.
        self.will_take.store(takes.max(1), Ordering::Relaxed);
        Settled { held: self, much }
    }

    fn is_in_use(&self) -> bool {
        Arc::strong_count(&self.in_use) > 1
    }

    /// Nothing is held from now on. What was is given back, to be freed when no lock is held.
    fn empty(&self, now: &mut Now) -> Now {
        self.holds.store(false, Ordering::Release);
        let (latest, written_since) = (now.latest, now.written_since);
        std::mem::replace(
            now,
            Now {
                latest,
                written_since,
                ..Now::default()
            },
        )
    }

    pub(crate) fn let_go(&self) {
        let gone = self.empty(&mut lock(&self.now));
        drop(gone);
    }

    /// Let go of what is held here; false when there is nothing, or when a call is reading it or making it.
    fn let_go_unless_in_use(&self) -> bool {
        let Ok(_making) = self.making.try_lock() else {
            return false;
        };
        let idle = self.holds.load(Ordering::Acquire) && !self.is_in_use();
        if idle {
            self.let_go();
        }
        idle
    }
}

/// A design's links and records, decoded. A copy shares all of it.
#[derive(Clone)]
pub(crate) struct HeldDesign {
    /// `None` when there is no room for them.
    pub(crate) links: Option<HeldLinks>,
    /// `None` when there is no room for them beside the links.
    pub(crate) records: Option<HeldRecords>,
}

#[derive(Clone)]
pub(crate) struct HeldRecords {
    /// Each type's records in order of id.
    of_type: BTreeMap<Code, Shelf<Arc<str>>>,
    /// By id: each type that holds a record with it, and that record.
    by_id: Shared<Vec<(Code, Kept)>>,
}

#[derive(Clone)]
pub(crate) struct HeldLinks {
    /// Each type's links in order of the record they leave and then the one they enter.
    of_type: BTreeMap<Code, Shelf<FromTo>>,
    ends: Shared<LinksAt>,
}

/// The record a link leaves and the one it enters.
type FromTo = (Arc<str>, Arc<str>);

/// The links at one record, each way: by type and then by the record at the other end. `None` when there are none.
#[derive(Clone, Default)]
struct LinksAt {
    out: Option<Arc<Weighed<Vec<HeldEnd>>>>,
    into: Option<Arc<Weighed<Vec<HeldEnd>>>>,
}

#[derive(Clone)]
pub(crate) struct HeldEnd {
    pub(crate) code: Code,
    pub(crate) other: Arc<str>,
    pub(crate) kept: Kept,
}

impl HeldDesign {
    /// As `much` of what the view holds as was settled, and as there is room for: the links first, and then the records.
    fn read(
        layout: Layout,
        view: &(dyn StoreView + 'static),
        held: &Held,
        much: Much,
    ) -> Result<Self, GraphError> {
        let count = &Count::of_a_reading(&held.count);
        let room = &held.count.room;
        let taken = || count.takes.load(Ordering::Relaxed);
        let mut design = HeldDesign {
            links: None,
            records: None,
        };
        if much >= Much::Links {
            design.links = Some(HeldLinks::new(count));
            let fits = || room.fits_links(held);
            if let Some(would_take) = design.fill(layout, view, count, Space::Links, fits)? {
                design.links = None;
                held.links.store(would_take, Ordering::Relaxed);
                // What the records take is not known; at the least, it is not tried before there is as much for them.
                held.whole.fetch_max(2 * would_take, Ordering::Relaxed);
                return Ok(design);
            }
            design.links.iter_mut().for_each(HeldLinks::settle);
            held.links.store(taken(), Ordering::Relaxed);
        }
        if much == Much::Whole {
            design.records = Some(HeldRecords::new(count));
            let links = taken();
            let mut coming = RecordsComing { room, bytes: 0 };
            let fits = || {
                coming.are(taken().saturating_sub(links));
                room.fits_records(held)
            };
            if let Some(would_take) = design.fill(layout, view, count, Space::Records, fits)? {
                design.records = None;
                held.whole.store(links + would_take, Ordering::Relaxed);
                return Ok(design);
            }
            design.records.iter_mut().for_each(HeldRecords::settle);
            held.whole.store(taken(), Ordering::Relaxed);
        }
        Ok(design)
    }

    /// Read one key space from end to end for as long as what is read `fits`. When it does not, the rest is only measured,
    /// and about how much all of it would take is given back: as much more than it is stored in as what was read took.
    fn fill(
        &mut self,
        layout: Layout,
        view: &(dyn StoreView + 'static),
        count: &Arc<Count>,
        space: Space,
        mut fits: impl FnMut() -> bool,
    ) -> Result<Option<usize>, GraphError> {
        let taken = || count.takes.load(Ordering::Relaxed);
        let (before, mut stored) = (taken(), 0);
        let mut items = view.scan_under(space, Vec::new(), true)?;
        while let Some(item) = items.next() {
            let (key, value) = item?;
            let value = value.unwrap_or_default();
            stored += key.len() + value.len();
            self.write(count, layout, space, &key, Some(&value))?;
            if !fits() {
                let takes = taken().saturating_sub(before);
                let mut rest = 0;
                for item in items {
                    let (key, value) = item?;
                    rest += key.len() + value.map_or(0, |value| value.len());
                }
                // The first of the lists take far more than the rest. Told from those alone, it is told too small and not
                // too large, which would not be found out: it is tried again when as much as this fits.
                let more = takes as f64 / stored.max(1) as f64;
                let more = if rest / 8 > stored {
                    more.min(1.0)
                } else {
                    more
                };
                return Ok(Some(takes + (rest as f64 * more) as usize));
            }
        }
        Ok(None)
    }

    fn holds(&self) -> Much {
        match (&self.links, &self.records) {
            (Some(_), Some(_)) => Much::Whole,
            (Some(_), None) => Much::Links,
            _ => Much::Nothing,
        }
    }

    /// Put on one key a commit wrote, or take off one it deleted.
    fn write(
        &mut self,
        count: &Arc<Count>,
        layout: Layout,
        space: Space,
        key: &[u8],
        value: Option<&[u8]>,
    ) -> Result<(), GraphError> {
        match (space, &mut self.records, &mut self.links) {
            (Space::Records, Some(records), _) => {
                let (code, id) = layout.parse_record_key(key)?;
                match value {
                    Some(value) => {
                        // The id is counted here, once for each of the two maps it is a key of.
                        let id_takes = 2 * (id.len() + AROUND);
                        let properties = decode_record(value)?.1;
                        let kept = Kept::new(count, properties, value.len(), id_takes);
                        records.put(count, code, id, kept);
                    }
                    None => records.take(code, id),
                }
            }
            (Space::Links, _, Some(links)) => {
                let (code, from, to) = layout.parse_link_key(key)?;
                match value {
                    Some(value) => {
                        let properties = decode_properties(value)?;
                        let kept = Kept::new(count, properties, value.len(), 0);
                        links.put(count, code, from, to, kept);
                    }
                    None => links.take(code, from, to),
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl HeldRecords {
    fn new(count: &Arc<Count>) -> Self {
        HeldRecords {
            of_type: BTreeMap::new(),
            by_id: Shared::new(count),
        }
    }

    fn put(&mut self, count: &Arc<Count>, code: Code, id: &str, kept: Kept) {
        let id = self.by_id.change(id, |id, held| {
            match held.iter_mut().find(|(c, _)| *c == code) {
                Some((_, was)) => *was = kept.clone(),
                None => held.push((code, kept.clone())),
            }
            Arc::clone(id)
        });
        self.of_type.entry(code).or_default().put(count, id, kept);
    }

    fn take(&mut self, code: Code, id: &str) {
        let (id, is_none) = self.by_id.change(id, |id, held| {
            held.retain(|(c, _)| *c != code);
            (Arc::clone(id), held.is_empty())
        });
        if is_none {
            self.by_id.remove(&id);
        }
        if let Some(shelf) = self.of_type.get_mut(&code) {
            shelf.take(&id);
        }
    }

    /// Give back the room the lists grew into and do not need, once all of them have been read.
    fn settle(&mut self) {
        self.of_type.values_mut().for_each(Shelf::settle);
        self.by_id.settle(Vec::shrink_to_fit);
    }

    /// The properties of the record of this type and id.
    pub(crate) fn get(&self, code: Code, id: &str) -> Option<&Properties> {
        let held = self.by_id.get(id)?;
        let (_, kept) = held.iter().find(|(c, _)| *c == code)?;
        Some(kept.properties())
    }

    /// The code of every type that holds a record with this id.
    pub(crate) fn types_of(&self, id: &str) -> impl Iterator<Item = Code> + '_ {
        self.by_id.get(id).into_iter().flatten().map(|(c, _)| *c)
    }

    /// The records of a type, in order of id.
    pub(crate) fn of_type(&self, code: Code) -> impl Iterator<Item = (&str, &Properties)> {
        let shelf = self.of_type.get(&code);
        shelf
            .into_iter()
            .flat_map(Shelf::iter)
            .map(|(id, kept)| (id.as_ref(), kept.properties()))
    }

    pub(crate) fn count(&self, code: Code) -> u64 {
        self.of_type
            .get(&code)
            .map_or(0, |shelf| shelf.len() as u64)
    }
}

impl HeldLinks {
    fn new(count: &Arc<Count>) -> Self {
        HeldLinks {
            of_type: BTreeMap::new(),
            ends: Shared::new(count),
        }
    }

    fn put(&mut self, count: &Arc<Count>, code: Code, from: &str, to: &str, kept: Kept) {
        let end = |other: &Arc<str>| HeldEnd {
            code,
            other: Arc::clone(other),
            kept: kept.clone(),
        };
        let from = self.ends.change(from, |id, _| Arc::clone(id));
        let to = self.ends.change(to, |id, at| {
            put_end(count, &mut at.into, end(&from));
            Arc::clone(id)
        });
        self.ends
            .change(&from, |_, at| put_end(count, &mut at.out, end(&to)));
        self.of_type
            .entry(code)
            .or_default()
            .put(count, (from, to), kept);
    }

    fn take(&mut self, code: Code, from: &str, to: &str) {
        let from = self.ends.change(from, |id, at| {
            take_end(&mut at.out, code, to);
            Arc::clone(id)
        });
        let to = self.ends.change(to, |id, at| {
            take_end(&mut at.into, code, &from);
            Arc::clone(id)
        });
        for id in [&from, &to] {
            let at = self.ends.get(id);
            if at.is_some_and(|at| at.out.is_none() && at.into.is_none()) {
                self.ends.remove(id);
            }
        }
        if let Some(shelf) = self.of_type.get_mut(&code) {
            shelf.take(&(from, to));
        }
    }

    /// Give back the room the lists grew into and do not need, once all of them have been read.
    fn settle(&mut self) {
        self.of_type.values_mut().for_each(Shelf::settle);
        self.ends.settle(|at| {
            for ends in [&mut at.out, &mut at.into].into_iter().flatten() {
                Arc::make_mut(ends).change(Vec::shrink_to_fit);
            }
        });
    }

    /// The links out of or into a record, of one type when one is given: by type code and then by the other end.
    pub(crate) fn at(&self, id: &str, code: Option<Code>, outgoing: bool) -> &[HeldEnd] {
        let Some(at) = self.ends.get(id) else {
            return &[];
        };
        let Some(ends) = (if outgoing { &at.out } else { &at.into }) else {
            return &[];
        };
        let Some(code) = code else {
            return ends;
        };
        let from = ends.partition_point(|end| end.code < code);
        let to = from + ends[from..].partition_point(|end| end.code == code);
        &ends[from..to]
    }

    /// The properties of the one link of this type between these two.
    pub(crate) fn get(&self, code: Code, from: &str, to: &str) -> Option<&Properties> {
        let ends = self.ends.get(from)?.out.as_ref()?;
        let at = place(ends, code, to).ok()?;
        Some(ends[at].kept.properties())
    }

    /// The links of a type, in order of the record they leave and then the one they enter.
    pub(crate) fn of_type(&self, code: Code) -> impl Iterator<Item = (&str, &str, &Properties)> {
        let shelf = self.of_type.get(&code);
        shelf
            .into_iter()
            .flat_map(Shelf::iter)
            .map(|((from, to), kept)| (from.as_ref(), to.as_ref(), kept.properties()))
    }
}

/// Where the link of this type with this other end is, or where it would be.
fn place(ends: &[HeldEnd], code: Code, other: &str) -> Result<usize, usize> {
    ends.binary_search_by(|end| (end.code, end.other.as_ref()).cmp(&(code, other)))
}

fn put_end(count: &Arc<Count>, ends: &mut Option<Arc<Weighed<Vec<HeldEnd>>>>, end: HeldEnd) {
    let ends = ends.get_or_insert_with(|| Arc::new(Weighed::new(count, Vec::new())));
    Arc::make_mut(ends).change(|ends| match place(ends, end.code, &end.other) {
        Ok(at) => ends[at] = end,
        Err(at) => ends.insert(at, end),
    });
}

fn take_end(at: &mut Option<Arc<Weighed<Vec<HeldEnd>>>>, code: Code, other: &str) {
    let Some(ends) = at else {
        return;
    };
    if let Ok(there) = place(ends, code, other) {
        Arc::make_mut(ends).change(|ends| ends.remove(there));
    }
    if ends.is_empty() {
        *at = None;
    }
}

/// How many entries stand on one board of a shelf before it is made two.
const BOARD: usize = 256;

type Board<K> = Arc<Weighed<Vec<(K, Kept)>>>;

/// Entries in order of their keys, on boards two shelves can share: a change copies the board it is on and no other.
#[derive(Clone)]
struct Shelf<K> {
    /// None of them empty.
    boards: Vec<Board<K>>,
}

impl<K> Default for Shelf<K> {
    fn default() -> Self {
        Shelf { boards: Vec::new() }
    }
}

impl<K: Ord + Clone> Shelf<K> {
    /// The board `key` is on or would be put on.
    fn board(&self, key: &K) -> usize {
        self.boards
            .partition_point(|board| board.first().is_some_and(|(first, _)| first <= key))
            .saturating_sub(1)
    }

    fn put(&mut self, count: &Arc<Count>, key: K, kept: Kept) {
        let at = self.board(&key);
        let Some(board) = self.boards.get_mut(at) else {
            let board = Weighed::new(count, vec![(key, kept)]);
            self.boards.push(Arc::new(board));
            return;
        };
        let board = Arc::make_mut(board);
        board.change(
            |entries| match entries.binary_search_by(|(k, _)| k.cmp(&key)) {
                Ok(there) => entries[there].1 = kept,
                Err(there) => entries.insert(there, (key, kept)),
            },
        );
        if board.len() > BOARD {
            // Entries that come in order fill each board they leave behind.
            let keep = if at + 1 == self.boards.len() {
                BOARD
            } else {
                BOARD / 2
            };
            let rest = Arc::make_mut(&mut self.boards[at]).change(|entries| {
                let rest = entries.split_off(keep);
                entries.shrink_to_fit();
                rest
            });
            self.boards
                .insert(at + 1, Arc::new(Weighed::new(count, rest)));
        }
    }

    fn take(&mut self, key: &K) {
        let at = self.board(key);
        let Some(board) = self.boards.get_mut(at) else {
            return;
        };
        if let Ok(there) = board.binary_search_by(|(k, _)| k.cmp(key)) {
            let board = Arc::make_mut(board);
            board.change(|entries| entries.remove(there));
            if board.is_empty() {
                self.boards.remove(at);
            }
        }
    }

    fn settle(&mut self) {
        for board in &mut self.boards {
            Arc::make_mut(board).change(Vec::shrink_to_fit);
        }
    }

    fn iter(&self) -> impl Iterator<Item = &(K, Kept)> {
        self.boards.iter().flat_map(|board| board.iter())
    }

    fn len(&self) -> usize {
        self.boards.iter().map(|board| board.len()).sum()
    }
}

/// How many parts a map by id is kept in.
const PARTS: usize = 64;

/// One part of a map by id.
type Part<V> = HashMap<Arc<str>, V, RandomState>;

impl<V: InMap> Weighs for Part<V> {
    fn bytes(&self) -> usize {
        // A table is an eighth larger than what it says it has room for, with a byte beside each place.
        let places = self.capacity() + self.capacity() / 7;
        places * (size_of::<(Arc<str>, V)>() + 1) + self.len() * V::BESIDE + AROUND
    }
}

/// What stands in a map by id.
trait InMap: Clone + Default {
    /// What an entry takes beside its place in the table and is not weighed by itself.
    const BESIDE: usize;
}

impl InMap for Vec<(Code, Kept)> {
    const BESIDE: usize = size_of::<(Code, Kept)>() + AROUND;
}

impl InMap for LinksAt {
    const BESIDE: usize = 0;
}

/// A map by id in parts two maps can share: a change copies the part it is in and no other.
#[derive(Clone)]
struct Shared<V: InMap> {
    parts: Vec<Arc<Weighed<Part<V>>>>,
    hasher: RandomState,
}

impl<V: InMap> Shared<V> {
    fn new(count: &Arc<Count>) -> Self {
        let hasher = RandomState::new();
        let part = || Weighed::new(count, HashMap::with_hasher(hasher.clone()));
        Shared {
            parts: (0..PARTS).map(|_| Arc::new(part())).collect(),
            hasher,
        }
    }

    fn part(&self, id: &str) -> usize {
        // The high bits: the map itself uses the low ones and the seven highest.
        (self.hasher.hash_one(id) >> 32) as usize % PARTS
    }

    fn get(&self, id: &str) -> Option<&V> {
        self.parts[self.part(id)].get(id)
    }

    /// Change what is held for an id, empty when nothing was; `change` is told the id as the map holds it.
    fn change<R>(&mut self, id: &str, change: impl FnOnce(&Arc<str>, &mut V) -> R) -> R {
        let part = self.part(id);
        Arc::make_mut(&mut self.parts[part]).change(|part| {
            let key = match part.get_key_value(id) {
                Some((key, _)) => Arc::clone(key),
                None => Arc::from(id),
            };
            change(&Arc::clone(&key), part.entry(key).or_default())
        })
    }

    fn remove(&mut self, id: &str) {
        let part = self.part(id);
        Arc::make_mut(&mut self.parts[part]).change(|part| part.remove(id));
    }

    fn settle(&mut self, settle: impl Fn(&mut V)) {
        for part in &mut self.parts {
            Arc::make_mut(part).change(|part| part.values_mut().for_each(&settle));
        }
    }
}
