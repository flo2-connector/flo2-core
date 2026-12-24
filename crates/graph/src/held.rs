//! The records and links of a design held in memory, read and decoded once, for a reading that asks for nearly all of
//! them again and again (detailed design 3, section 6; build 8, step 10, and 2026-12-23).
//!
//! A reading of a whole design, as the gap checks and the loop's reading are, asks for the records of a type and for the
//! links at one record after another, check after check. Asked of the store, each answer is found by its key, copied out
//! and decoded again: eight tenths of what `loop_status` took. So such a reading says so first
//! ([`crate::Reader::hold_links`]), and at the next ask the view reads the two key spaces that hold records and links
//! once from end to end, decodes each value once, and answers from memory: the same records and links in the store's key
//! order. A reading that goes over every record once, as an export does, does not ask for it.
//!
//! What a view holds is carried to the view of the next commit: that one keeps what the commit wrote, and puts it on the
//! first time it is asked for anything. Nothing is copied but what a commit changed and the short run it stands
//! in; the two views share the rest. A writer keeps a copy of its own few writes and does no more.

use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasher, RandomState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use store::StoreView;

use crate::layout::{CODE_LEN, Layout, Space};
use crate::stamps::{decode_properties, decode_record};
use crate::view::Source;
use crate::{GraphError, Properties};

/// The most memory held for one design, as it is counted here. The links are held first; the records of a design whose
/// records do not fit beside them are read from the store, and so are the links of one whose links alone take more.
const MOST_HELD: usize = 96 * 1024 * 1024;

/// How many records and links may be written after a reading of the whole design before the next such reading. Past
/// that no such reading is being made, or an import has written most of the design anew: what was held is let go.
const MOST_WRITTEN: usize = 1024;

/// A type's code, as the keys hold it.
type Code = [u8; CODE_LEN];

/// One key a commit wrote and its value, or that it was deleted.
pub(crate) type WrittenKey = (Space, Vec<u8>, Option<Vec<u8>>);

/// What one view holds, and where it comes from.
pub(crate) struct Held {
    /// Set by a reading that is about to ask for nearly everything.
    wanted: AtomicBool,
    most: usize,
    /// What is held, once read or carried; `None` when it could not be read, which the asks that go on to the store
    /// then say.
    design: Made,
    /// What an earlier view held, and what every commit since has written.
    behind: Option<Behind>,
    /// How many records and links were written since a reading last asked for the design to be held.
    written_since: usize,
}

/// A design held, once it has been made.
type Made = Arc<OnceLock<Option<HeldDesign>>>;

#[derive(Clone)]
struct Behind {
    held: Made,
    written: Vec<Arc<Vec<WrittenKey>>>,
}

impl Held {
    pub(crate) fn new() -> Self {
        Self::at_most(MOST_HELD)
    }

    pub(crate) fn at_most(most: usize) -> Self {
        Held {
            wanted: AtomicBool::new(false),
            most,
            design: Arc::default(),
            behind: None,
            written_since: 0,
        }
    }

    /// Hold the design from the next ask on.
    pub(crate) fn hold(&self) {
        self.wanted.store(true, Ordering::Relaxed);
    }

    /// Whether the view after a commit that writes so many records and links has anything to carry.
    pub(crate) fn is_carried_past(&self, written: usize) -> bool {
        let wanted = self.wanted.load(Ordering::Relaxed);
        let since = if wanted { 0 } else { self.written_since };
        (wanted || self.behind.is_some()) && since + written <= MOST_WRITTEN
    }

    /// What the view after a commit that wrote `written` holds: nothing yet, and what to make it from when asked.
    /// `written` is `None` when nothing is carried past that commit.
    pub(crate) fn after(&self, written: Option<Vec<WrittenKey>>) -> Held {
        let next = Held::at_most(self.most);
        let Some(written) = written else {
            return next;
        };
        let since = if self.wanted.load(Ordering::Relaxed) {
            0
        } else {
            self.written_since
        } + written.len();
        let mut behind = match &self.behind {
            // Not asked anything since: the next view starts where this one would have.
            Some(behind) if self.design.get().is_none() => behind.clone(),
            _ => Behind {
                held: Arc::clone(&self.design),
                written: Vec::new(),
            },
        };
        behind.written.push(Arc::new(written));
        Held {
            behind: Some(behind),
            written_since: since,
            ..next
        }
    }

    /// The design as it is held, when it is or is to be; made now, when it has not been. It is made for a view that was
    /// told to hold it, and for any whose earlier view held it, since what was written since is little to put on. A
    /// second reader that comes while it is made waits for it: it is read from end to end once for as long as the
    /// design is open and read.
    pub(crate) fn design(
        &self,
        layout: Layout,
        view: &(dyn StoreView + 'static),
    ) -> Option<&HeldDesign> {
        if self.design.get().is_none() {
            let wanted = self.wanted.load(Ordering::Relaxed);
            if !wanted && !self.behind.as_ref().is_some_and(Behind::is_made) {
                return None;
            }
            self.design.get_or_init(|| {
                self.carried(layout)
                    .or_else(|| HeldDesign::read(layout, view, self.most).ok())
            });
        }
        self.design.get()?.as_ref()
    }

    /// What the view behind held, with what was written since put on.
    fn carried(&self, layout: Layout) -> Option<HeldDesign> {
        let behind = self.behind.as_ref()?;
        let mut design = behind.held.get()?.clone()?;
        for (space, key, value) in behind.written.iter().flat_map(|commit| commit.iter()) {
            design.write(layout, *space, key, value.as_deref()).ok()?;
        }
        (design.takes <= self.most).then_some(design)
    }
}

impl Behind {
    fn is_made(&self) -> bool {
        self.held.get().is_some_and(Option::is_some)
    }
}

/// A design's links and records, decoded. A copy shares all of it.
#[derive(Clone)]
pub(crate) struct HeldDesign {
    /// `None` when they take more than may be held.
    pub(crate) links: Option<HeldLinks>,
    /// `None` when they do not fit beside the links.
    pub(crate) records: Option<HeldRecords>,
    /// About how many bytes the two take.
    pub(crate) takes: usize,
}

#[derive(Clone, Default)]
pub(crate) struct HeldRecords {
    /// Each type's records in order of id.
    of_type: BTreeMap<Code, Shelf<Arc<str>, Properties>>,
    /// By id: each type that holds a record with it, and that record.
    by_id: Shared<Vec<(Code, Properties)>>,
}

#[derive(Clone, Default)]
pub(crate) struct HeldLinks {
    /// Each type's links in order of the record they leave and then the one they enter.
    of_type: BTreeMap<Code, Shelf<FromTo, Properties>>,
    ends: Shared<LinksAt>,
}

/// The record a link leaves and the one it enters.
type FromTo = (Arc<str>, Arc<str>);

/// The links at one record, each way: by type and then by the record at the other end.
#[derive(Clone, Default)]
struct LinksAt {
    out: Arc<Vec<HeldEnd>>,
    into: Arc<Vec<HeldEnd>>,
}

#[derive(Clone)]
pub(crate) struct HeldEnd {
    pub(crate) code: Code,
    pub(crate) other: Arc<str>,
    pub(crate) properties: Properties,
}

/// About what one id, one record and one link take beside their bytes: the entries of the lists and the maps, and, of
/// properties that hold anything, their names and the map itself.
const ID: usize = 120;
const RECORD: usize = 900;
const LINK: usize = 120;
const PROPERTIES: usize = 800;

fn link_takes(value: &[u8]) -> usize {
    // An empty map is one byte.
    LINK + if value.len() > 1 {
        value.len() + PROPERTIES
    } else {
        0
    }
}

impl HeldDesign {
    /// Everything the view holds that fits in `most`.
    fn read(
        layout: Layout,
        view: &(dyn StoreView + 'static),
        most: usize,
    ) -> Result<Self, GraphError> {
        let mut design = HeldDesign {
            links: Some(HeldLinks::default()),
            records: Some(HeldRecords::default()),
            takes: 0,
        };
        let mut links_take = 0;
        for space in [Space::Links, Space::Records] {
            for item in view.scan_under(space, Vec::new(), true)? {
                let (key, value) = item?;
                design.write(layout, space, &key, Some(&value.unwrap_or_default()))?;
                if design.takes > most {
                    // What does not fit is let go, and the rest of it not read.
                    match space {
                        Space::Links => design.links = None,
                        _ => design.records = None,
                    }
                    design.takes = links_take;
                    break;
                }
            }
            if design.links.is_none() {
                design.records = None;
                break;
            }
            links_take = design.takes;
        }
        Ok(design)
    }

    /// Put on one key a commit wrote, or take off one it deleted.
    fn write(
        &mut self,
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
                        records.put(code, id, decode_record(value)?.1);
                        self.takes += value.len() + RECORD + ID + id.len();
                    }
                    None => records.take(code, id),
                }
            }
            (Space::Links, _, Some(links)) => {
                let (code, from, to) = layout.parse_link_key(key)?;
                match value {
                    Some(value) => {
                        links.put(code, from, to, decode_properties(value)?);
                        self.takes += link_takes(value);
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
    fn put(&mut self, code: Code, id: &str, properties: Properties) {
        let (id, held) = self.by_id.entry(id);
        match held.iter_mut().find(|(c, _)| *c == code) {
            Some((_, was)) => *was = properties.clone(),
            None => held.push((code, properties.clone())),
        }
        self.of_type.entry(code).or_default().put(id, properties);
    }

    fn take(&mut self, code: Code, id: &str) {
        let (key, held) = self.by_id.entry(id);
        held.retain(|(c, _)| *c != code);
        if held.is_empty() {
            self.by_id.remove(id);
        }
        if let Some(shelf) = self.of_type.get_mut(&code) {
            shelf.take(&key);
        }
    }

    /// The properties of the record of this type and id.
    pub(crate) fn get(&self, code: Code, id: &str) -> Option<&Properties> {
        let held = self.by_id.get(id)?;
        held.iter().find(|(c, _)| *c == code).map(|(_, p)| p)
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
            .map(|(id, properties)| (id.as_ref(), properties))
    }

    pub(crate) fn count(&self, code: Code) -> u64 {
        self.of_type
            .get(&code)
            .map_or(0, |shelf| shelf.len() as u64)
    }
}

impl HeldLinks {
    fn put(&mut self, code: Code, from: &str, to: &str, properties: Properties) {
        let end = |other: &Arc<str>| HeldEnd {
            code,
            other: Arc::clone(other),
            properties: properties.clone(),
        };
        let from = self.ends.entry(from).0;
        let (to, at) = self.ends.entry(to);
        put_end(Arc::make_mut(&mut at.into), end(&from));
        put_end(Arc::make_mut(&mut self.ends.entry(&from).1.out), end(&to));
        self.of_type
            .entry(code)
            .or_default()
            .put((from, to), properties);
    }

    fn take(&mut self, code: Code, from: &str, to: &str) {
        let (from, at) = self.ends.entry(from);
        take_end(Arc::make_mut(&mut at.out), code, to);
        let (to, at) = self.ends.entry(to);
        take_end(Arc::make_mut(&mut at.into), code, &from);
        for id in [&from, &to] {
            if self
                .ends
                .get(id)
                .is_some_and(|at| at.out.is_empty() && at.into.is_empty())
            {
                self.ends.remove(id);
            }
        }
        if let Some(shelf) = self.of_type.get_mut(&code) {
            shelf.take(&(from, to));
        }
    }

    /// The links out of or into a record, of one type when one is given: by type code and then by the other end.
    pub(crate) fn at(&self, id: &str, code: Option<Code>, outgoing: bool) -> &[HeldEnd] {
        let Some(at) = self.ends.get(id) else {
            return &[];
        };
        let ends = if outgoing { &at.out } else { &at.into };
        let Some(code) = code else {
            return ends;
        };
        let from = ends.partition_point(|end| end.code < code);
        let to = from + ends[from..].partition_point(|end| end.code == code);
        &ends[from..to]
    }

    /// The properties of the one link of this type between these two.
    pub(crate) fn get(&self, code: Code, from: &str, to: &str) -> Option<&Properties> {
        let ends = &self.ends.get(from)?.out;
        let at = place(ends, code, to).ok()?;
        Some(&ends[at].properties)
    }

    /// The links of a type, in order of the record they leave and then the one they enter.
    pub(crate) fn of_type(&self, code: Code) -> impl Iterator<Item = (&str, &str, &Properties)> {
        let shelf = self.of_type.get(&code);
        shelf
            .into_iter()
            .flat_map(Shelf::iter)
            .map(|((from, to), properties)| (from.as_ref(), to.as_ref(), properties))
    }
}

/// Where the link of this type with this other end is, or where it would be.
fn place(ends: &[HeldEnd], code: Code, other: &str) -> Result<usize, usize> {
    ends.binary_search_by(|end| (end.code, end.other.as_ref()).cmp(&(code, other)))
}

fn put_end(ends: &mut Vec<HeldEnd>, end: HeldEnd) {
    match place(ends, end.code, &end.other) {
        Ok(at) => ends[at] = end,
        Err(at) => ends.insert(at, end),
    }
}

fn take_end(ends: &mut Vec<HeldEnd>, code: Code, other: &str) {
    if let Ok(at) = place(ends, code, other) {
        ends.remove(at);
    }
}

/// How many entries stand on one board of a shelf before it is made two.
const BOARD: usize = 256;

/// Entries in order of their keys, on boards two shelves can share: a change copies the board it is on and no other.
#[derive(Clone)]
struct Shelf<K, V> {
    /// None of them empty.
    boards: Vec<Arc<Vec<(K, V)>>>,
}

impl<K, V> Default for Shelf<K, V> {
    fn default() -> Self {
        Shelf { boards: Vec::new() }
    }
}

impl<K: Ord + Clone, V: Clone> Shelf<K, V> {
    /// The board `key` is on or would be put on.
    fn board(&self, key: &K) -> usize {
        self.boards
            .partition_point(|board| board.first().is_some_and(|(first, _)| first <= key))
            .saturating_sub(1)
    }

    fn put(&mut self, key: K, value: V) {
        let at = self.board(&key);
        let Some(board) = self.boards.get_mut(at) else {
            self.boards.push(Arc::new(vec![(key, value)]));
            return;
        };
        let entries = Arc::make_mut(board);
        match entries.binary_search_by(|(k, _)| k.cmp(&key)) {
            Ok(there) => entries[there].1 = value,
            Err(there) => entries.insert(there, (key, value)),
        }
        if entries.len() > BOARD {
            // Entries that come in order fill each board they leave behind.
            let keep = if at + 1 == self.boards.len() {
                BOARD
            } else {
                BOARD / 2
            };
            let rest = Arc::make_mut(&mut self.boards[at]).split_off(keep);
            self.boards.insert(at + 1, Arc::new(rest));
        }
    }

    fn take(&mut self, key: &K) {
        let at = self.board(key);
        let Some(board) = self.boards.get_mut(at) else {
            return;
        };
        if let Ok(there) = board.binary_search_by(|(k, _)| k.cmp(key)) {
            let entries = Arc::make_mut(board);
            entries.remove(there);
            if entries.is_empty() {
                self.boards.remove(at);
            }
        }
    }

    fn iter(&self) -> impl Iterator<Item = &(K, V)> {
        self.boards.iter().flat_map(|board| board.iter())
    }

    fn len(&self) -> usize {
        self.boards.iter().map(|board| board.len()).sum()
    }
}

/// How many parts a map by id is kept in.
const PARTS: usize = 64;

/// A map by id in parts two maps can share: a change copies the part it is in and no other.
#[derive(Clone)]
struct Shared<V> {
    parts: Vec<Arc<HashMap<Arc<str>, V, RandomState>>>,
    hasher: RandomState,
}

impl<V> Default for Shared<V> {
    fn default() -> Self {
        let hasher = RandomState::new();
        Shared {
            parts: (0..PARTS)
                .map(|_| Arc::new(HashMap::with_hasher(hasher.clone())))
                .collect(),
            hasher,
        }
    }
}

impl<V: Clone + Default> Shared<V> {
    fn part(&self, id: &str) -> usize {
        // The high bits: the map itself uses the low ones and the seven highest.
        (self.hasher.hash_one(id) >> 32) as usize % PARTS
    }

    fn get(&self, id: &str) -> Option<&V> {
        self.parts[self.part(id)].get(id)
    }

    /// The id as the map holds it and what is held for it, empty when nothing was.
    fn entry(&mut self, id: &str) -> (Arc<str>, &mut V) {
        let part = self.part(id);
        let part = Arc::make_mut(&mut self.parts[part]);
        let key = match part.get_key_value(id) {
            Some((key, _)) => Arc::clone(key),
            None => Arc::from(id),
        };
        (Arc::clone(&key), part.entry(key).or_default())
    }

    fn remove(&mut self, id: &str) {
        let part = self.part(id);
        Arc::make_mut(&mut self.parts[part]).remove(id);
    }
}
