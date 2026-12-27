//! Stage 9 and the table of hints held back (detailed design 12, file `offered.rs`, "The table of hints held back",
//! choices P2 and P3; interface 7, section 8). Built in build 6 of 8, step 4.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service.rs` (`call_tool_unshaped`: the batch cues withheld
//! before the handler, the offers read off the reply, the block attached and the names put in `_meta`) and `cues.rs`
//! (`withheld`, `attach_block`, `attach`). What a hint is, how the hints are ranked and sized and how holding back
//! reads are `tools`' (`tools::hints`); what is kept here is when each is asked, and the table.
//!
//! reflow2 reads the last 256 KB of a usage file beside the store before every write to learn what this caller was
//! offered. Here the same memory is a table in the running program, one for every open design: at most 4,096
//! entries, each a caller on a design, the caller being its seat or, when it sends none, its connection. An entry
//! unused for 15 minutes holds nothing back and is dropped; when the table is full, the entry used longest ago goes
//! first. One short lock is held only to read or change one entry, never across a handler.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use tools::hints::{HeldBack, Memory};

use crate::session::CallFacts;

/// The most entries the table holds (choice P2).
pub(crate) const MOST: usize = 4_096;

/// An entry not used for this long holds nothing back, and is dropped (choice P2): reflow2's own window.
pub(crate) const UNUSED: Duration = tools::hints::BATCH_TIME;

/// Who a caller is, to the table: the seat it sends, or its connection when it sends none (choice P3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Seat {
    Seat(String),
    Connection(u64),
}

/// One caller on one design.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Key {
    design: String,
    caller: Seat,
}

/// A call's caller and design, with what the table reads beside them: the connection the call came over, and how
/// many of that connection's calls were refused before a design was named for them, before this call.
#[derive(Debug, Clone)]
pub(crate) struct Caller {
    key: Key,
    over: Refused,
}

impl Caller {
    /// The caller of a call, on the design `design`, over a connection that had seen `refused` calls refused before
    /// a design was named for them.
    pub(crate) fn of<D>(design: String, facts: &CallFacts<D>, refused: u64) -> Self {
        let connection = facts.increments.connection();
        let caller = match &facts.seat {
            Some(seat) => Seat::Seat(seat.clone()),
            None => Seat::Connection(connection),
        };
        Caller {
            key: Key { design, caller },
            over: Refused {
                connection,
                refused,
            },
        }
    }
}

/// How many calls of one connection were refused before a design was named for them, as last seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Refused {
    connection: u64,
    refused: u64,
}

impl Refused {
    /// The calls refused over the same connection since `seen`; none when the caller has come over another.
    fn since(self, seen: Option<Refused>) -> u64 {
        match seen {
            Some(seen) if seen.connection == self.connection => {
                self.refused.saturating_sub(seen.refused)
            }
            _ => 0,
        }
    }
}

/// One entry: what the caller was offered, when the entry was last used, and the refusals it last saw.
#[derive(Debug)]
struct Entry {
    memory: Memory,
    used: Instant,
    seen: Option<Refused>,
}

/// The table of hints held back, one for the program (choice P2).
#[derive(Debug, Default)]
pub(crate) struct Table {
    entries: Mutex<HashMap<Key, Entry>>,
}

impl Table {
    /// The end-of-batch hints held back from `key` on a call at `now` (stage 4): none for a caller the table does not
    /// hold, or holds unused for 15 minutes.
    pub(crate) fn held_back(&self, caller: &Caller, now: Instant) -> HeldBack {
        let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        match entries.get(&caller.key) {
            Some(entry) if now.saturating_duration_since(entry.used) <= UNUSED => {
                let mut memory = entry.memory.clone();
                memory.pass(caller.over.since(entry.seen));
                memory.held_back(now)
            }
            _ => HeldBack::default(),
        }
    }

    /// One call of `key`, at `now`, with the hints its reply offered (stage 9): the entry made when there is none,
    /// after the table makes room.
    pub(crate) fn record(
        &self,
        caller: Caller,
        tool: &str,
        skill: Option<&str>,
        offered: &[String],
        now: Instant,
    ) {
        let Caller { key, over } = caller;
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let stale = entries
            .get(&key)
            .is_some_and(|e| now.saturating_duration_since(e.used) > UNUSED);
        if stale {
            entries.remove(&key);
        }
        if !entries.contains_key(&key) && entries.len() >= MOST {
            make_room(&mut entries, now);
        }
        let entry = entries.entry(key).or_insert_with(|| Entry {
            memory: Memory::default(),
            used: now,
            seen: None,
        });
        // The calls refused since this caller's last, over the same connection, counted before this one.
        entry.memory.pass(over.since(entry.seen));
        entry.memory.record(tool, skill, offered, now);
        entry.used = now;
        entry.seen = Some(over);
    }

    /// How many entries the table holds.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }
}

/// Room for one entry more in a full table: every entry unused for 15 minutes dropped, and if none was, the one used
/// longest ago.
fn make_room(entries: &mut HashMap<Key, Entry>, now: Instant) {
    entries.retain(|_, e| now.saturating_duration_since(e.used) <= UNUSED);
    if entries.len() < MOST {
        return;
    }
    let oldest = entries
        .iter()
        .min_by_key(|(_, e)| e.used)
        .map(|(k, _)| k.clone());
    if let Some(oldest) = oldest {
        entries.remove(&oldest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(design: &str, seat: &str) -> Caller {
        over(design, seat, 0, 0)
    }

    /// A seat's call over `connection`, which had seen `refused` calls refused before a design was named.
    fn over(design: &str, seat: &str, connection: u64, refused: u64) -> Caller {
        Caller {
            key: Key {
                design: design.into(),
                caller: Seat::Seat(seat.into()),
            },
            over: Refused {
                connection,
                refused,
            },
        }
    }

    fn offered_gaps() -> Vec<String> {
        vec!["loop_hint/detect_gaps".into()]
    }

    #[test]
    fn a_caller_is_its_seat_or_its_connection() {
        let of = |design: &str, facts: &CallFacts| Caller::of(design.into(), facts, 0).key;
        let facts = CallFacts::nobody_named();
        let other = CallFacts::nobody_named();
        assert_ne!(of("d", &facts), of("d", &other), "two connections");
        let same = facts.clone();
        assert_eq!(of("d", &facts), of("d", &same));
        assert_ne!(of("d", &facts), of("e", &facts));
        let seated = CallFacts::nobody_named().with_seat(Some("s1"));
        let seated_elsewhere = CallFacts::nobody_named().with_seat(Some("s1"));
        assert_eq!(
            of("d", &seated),
            of("d", &seated_elsewhere),
            "one seat over two connections"
        );
    }

    #[test]
    fn a_hint_offered_is_held_back_from_that_caller_on_that_design_alone() {
        let table = Table::default();
        let now = Instant::now();
        table.record(key("d", "a"), "add_requirement", None, &offered_gaps(), now);
        assert_ne!(table.held_back(&key("d", "a"), now), HeldBack::default());
        assert_eq!(table.held_back(&key("d", "b"), now), HeldBack::default());
        assert_eq!(table.held_back(&key("e", "a"), now), HeldBack::default());
    }

    /// A call refused before a design was named counts in the 25, as reflow2 counts every call of a session: 24
    /// such refusals over the connection after the offer leave the hint held back, 25 let it go. Over another
    /// connection the seat's refusals there are not this connection's, and are not counted.
    #[test]
    fn calls_refused_before_a_design_was_named_count_in_the_25() {
        let table = Table::default();
        let now = Instant::now();
        table.record(
            over("d", "a", 1, 3),
            "add_requirement",
            None,
            &offered_gaps(),
            now,
        );
        assert_ne!(
            table.held_back(&over("d", "a", 1, 3 + 24), now),
            HeldBack::default()
        );
        assert_eq!(
            table.held_back(&over("d", "a", 1, 3 + 25), now),
            HeldBack::default()
        );
        assert_ne!(
            table.held_back(&over("d", "a", 2, 3 + 25), now),
            HeldBack::default()
        );
        // Recorded with the next call: 24 refusals and the call make 25.
        table.record(over("d", "a", 1, 3 + 24), "get_node", None, &[], now);
        assert_eq!(
            table.held_back(&over("d", "a", 1, 3 + 24), now),
            HeldBack::default()
        );
    }

    #[test]
    fn an_entry_unused_for_15_minutes_is_gone_and_a_full_table_drops_the_one_used_longest_ago() {
        let table = Table::default();
        let start = Instant::now();
        table.record(
            key("d", "a"),
            "add_requirement",
            None,
            &offered_gaps(),
            start,
        );
        let later = start + UNUSED + Duration::from_secs(1);
        assert_eq!(table.held_back(&key("d", "a"), later), HeldBack::default());
        // Its next call starts it afresh: what it was offered before is gone.
        table.record(key("d", "a"), "get_node", None, &[], later);
        assert_eq!(table.held_back(&key("d", "a"), later), HeldBack::default());

        let table = Table::default();
        for n in 0..MOST {
            let at = start + Duration::from_millis(n as u64);
            table.record(
                key("d", &n.to_string()),
                "add_requirement",
                None,
                &offered_gaps(),
                at,
            );
        }
        assert_eq!(table.len(), MOST);
        // The first caller is used again, so the second is now the one used longest ago.
        let at = start + Duration::from_secs(10);
        table.record(key("d", "0"), "get_node", None, &[], at);
        table.record(key("d", "new"), "get_node", None, &[], at);
        assert_eq!(table.len(), MOST);
        assert_ne!(table.held_back(&key("d", "0"), at), HeldBack::default());
        assert_eq!(table.held_back(&key("d", "1"), at), HeldBack::default());
        assert_ne!(table.held_back(&key("d", "2"), at), HeldBack::default());
        // Fifteen minutes on, a new caller sweeps every unused entry out.
        let much_later = at + UNUSED + Duration::from_secs(1);
        table.record(key("d", "newer"), "get_node", None, &[], much_later);
        assert_eq!(table.len(), 1);
    }
}
