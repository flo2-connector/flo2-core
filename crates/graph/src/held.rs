//! The links of a design held in memory for a view that is asked for very many of them (detailed design 3, section 6;
//! build 8, step 10).
//!
//! A reading of a whole design, as the gap checks and the loop's reading are, asks for the links at one record after
//! another, check after check. Each ask opened a cursor in the store and then read each link's value by its key: with
//! 83,000 links, more than half of what `detect_gaps` and `loop_status` took. So a view counts what it is asked of the
//! three key spaces that hold links, and past [`ASKS_BEFORE_HOLDING`] it reads them once from end to end and answers from
//! memory, in the store's key order, with the same bytes. A call that asks a little, as nearly every call does, never
//! comes to it. A view never changes, so what is held is right for as long as the view is; the view of the next commit
//! starts with nothing held.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use store::StoreView;

use crate::GraphError;
use crate::layout::Space;
use crate::view::{KvStream, Source};

/// The asks after which the links are held. Reading them all takes about as long as this many asks on the largest
/// design there is, so a view that stops short of it has lost nothing.
const ASKS_BEFORE_HOLDING: usize = 8192;

/// The most memory held for one view. A design whose links take more is read from the store, as before.
const MOST_HELD: usize = 64 * 1024 * 1024;

/// What a view holds of its links, and what it was asked before it held them.
pub(crate) struct HeldLinks {
    asks: AtomicUsize,
    asks_before: usize,
    most: usize,
    /// The three key spaces, once read; `None` when they take more than `most`, or could not be read, which the asks
    /// that go on to the store then say.
    held: OnceLock<Option<[Keys; 3]>>,
    /// Taken by the one reader that reads them. Another that comes meanwhile goes to the store and does not wait.
    reading: Mutex<()>,
}

impl HeldLinks {
    pub(crate) fn new() -> Self {
        Self::after(ASKS_BEFORE_HOLDING, MOST_HELD)
    }

    pub(crate) fn after(asks_before: usize, most: usize) -> Self {
        HeldLinks {
            asks: AtomicUsize::new(0),
            asks_before,
            most,
            held: OnceLock::new(),
            reading: Mutex::new(()),
        }
    }

    /// The keys of `space` as they are held, when it is a space of links and they are. The ask is counted, and the one
    /// that passes the number reads them.
    pub(crate) fn of(&self, space: Space, view: &(dyn StoreView + 'static)) -> Option<&Keys> {
        let place = SPACES.iter().position(|held| *held == space)?;
        if let Some(held) = self.held.get() {
            return held.as_ref().map(|spaces| &spaces[place]);
        }
        if self.asks.fetch_add(1, Ordering::Relaxed) < self.asks_before {
            return None;
        }
        let _the_one_that_reads = self.reading.try_lock().ok()?;
        self.held
            .get_or_init(|| self.read(view).unwrap_or_default())
            .as_ref()
            .map(|spaces| &spaces[place])
    }

    fn read(&self, view: &(dyn StoreView + 'static)) -> Result<Option<[Keys; 3]>, GraphError> {
        let mut left = self.most;
        let mut held: [Keys; 3] = Default::default();
        for (space, keys) in SPACES.into_iter().zip(&mut held) {
            for item in view.scan_under(space, Vec::new(), space == Space::Links)? {
                let (key, value) = item?;
                let value = value.unwrap_or_default();
                let Some(rest) = left.checked_sub(key.len() + value.len() + ENTRY) else {
                    return Ok(None);
                };
                left = rest;
                keys.push(&key, &value);
            }
        }
        Ok(Some(held))
    }
}

/// The key spaces held.
const SPACES: [Space; 3] = [Space::Links, Space::LinksOut, Space::LinksIn];

/// What one key takes beside its bytes.
const ENTRY: usize = size_of::<(u32, u32)>();

/// The keys of one key space, in order, with their values.
#[derive(Default)]
pub(crate) struct Keys {
    /// Every key and its value, one after another.
    bytes: Vec<u8>,
    /// Where each key begins, and where its value does. The value runs to the next key.
    begins: Vec<(u32, u32)>,
}

impl Keys {
    // `MOST_HELD` is far below what 32 bits count.
    fn push(&mut self, key: &[u8], value: &[u8]) {
        let begins = self.bytes.len();
        self.bytes.extend_from_slice(key);
        self.bytes.extend_from_slice(value);
        self.begins
            .push((begins as u32, (begins + key.len()) as u32));
    }

    fn key(&self, at: usize) -> &[u8] {
        let (key, value) = self.begins[at];
        &self.bytes[key as usize..value as usize]
    }

    fn value(&self, at: usize) -> &[u8] {
        let ends = self
            .begins
            .get(at + 1)
            .map_or(self.bytes.len(), |(next, _)| *next as usize);
        &self.bytes[self.begins[at].1 as usize..ends]
    }

    /// The place of the first key that is `key` or after it.
    fn from(&self, key: &[u8]) -> usize {
        let (mut low, mut high) = (0, self.begins.len());
        while low < high {
            let middle = low + (high - low) / 2;
            if self.key(middle) < key {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }

    /// The value at `key`.
    pub(crate) fn get(&self, key: &[u8]) -> Option<Vec<u8>> {
        let at = self.from(key);
        (at < self.begins.len() && self.key(at) == key).then(|| self.value(at).to_vec())
    }

    /// The keys under `prefix`, in order, with their values when asked for.
    pub(crate) fn under(&self, prefix: Vec<u8>, values: bool) -> KvStream<'_> {
        let from = self.from(&prefix);
        Box::new(
            (from..self.begins.len())
                .take_while(move |at| self.key(*at).starts_with(&prefix))
                .map(move |at| {
                    let value = values.then(|| self.value(at).to_vec());
                    Ok((self.key(at).to_vec(), value))
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_found_and_walked_in_order_as_a_store_walks_them() {
        let mut keys = Keys::default();
        let all: [(&[u8], &[u8]); 5] = [
            (b"a", b"1"),
            (b"ab", b""),
            (b"ab\0", b"3"),
            (b"b", b"44"),
            (b"\xff", b"5"),
        ];
        for (key, value) in all {
            keys.push(key, value);
        }
        for (key, value) in all {
            assert_eq!(keys.get(key), Some(value.to_vec()));
        }
        for absent in [&b""[..], b"aa", b"c", b"\xff\xff"] {
            assert_eq!(keys.get(absent), None);
        }
        let under = |prefix: &[u8]| -> Vec<(Vec<u8>, Option<Vec<u8>>)> {
            keys.under(prefix.to_vec(), true)
                .map(Result::unwrap)
                .collect()
        };
        let some = |from: usize, to: usize| -> Vec<(Vec<u8>, Option<Vec<u8>>)> {
            all[from..to]
                .iter()
                .map(|(k, v)| (k.to_vec(), Some(v.to_vec())))
                .collect()
        };
        assert_eq!(under(b""), some(0, 5));
        assert_eq!(under(b"a"), some(0, 3));
        assert_eq!(under(b"ab"), some(1, 3));
        assert_eq!(under(b"\xff"), some(4, 5));
        assert!(under(b"c").is_empty());
        assert!(
            keys.under(b"a".to_vec(), false)
                .all(|k| k.unwrap().1.is_none())
        );
    }
}
