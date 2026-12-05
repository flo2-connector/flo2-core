# Interface 1: storage

**Status: proposed on 2026-12-02. On 2026-12-04 the owner agreed the store's detailed design
([detailed design 1](../detailed-design/01-store.md)), which settles the points of section 7 it names and changed
two lines here; the rest is as proposed.** It is one of the interface documents that section 4
of the [module list](../modules.md) calls for. It says what crosses the boundary under `store`, in each direction,
and the rules that hold there. No code exists.

It is built on [reflow2 as found](../reflow2-as-found.md), sections 2 and 8.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `store` | keeps keyed values for one design, in memory or on disk |
| Uses | `graph` | reads and writes one design's records and links through it |
| Uses | `host` | opens and closes a store, copies it while it is open, sets the memory limit |

No other module sees this interface. A module above `graph` never holds a key or a stored byte.

`tools` may use `store` (the module list), and does so only in passing: its "put a design together" function is
handed a store that `host` has opened and passes it to `graph` ([interface 7](07-a-tool.md), section 3). It asks
nothing of the store itself. Added on 2026-12-03, so that this allowed use is written down.

```mermaid
flowchart LR
  host["host"] -- "open, close, copy while open, memory limit" --> store["store"]
  gr["graph"] -- "take a view; get, scan, count; commit a batch" --> store
  store -- "values, streams, commit numbers, failures" --> gr
```

## 2. What `store` knows

- **One store holds one design.**
- A store holds **key spaces**: named maps from a key to a value, kept in key order. Keys and values are bytes.
  Order is plain byte order.
- The user names the key spaces when it opens the store, and says how each is read: by whole key, by a
  fixed-length prefix, or in key order (decided 2026-12-04). `store` does not know what a record or a link is, what
  the parts of a key mean, or anything about the schema. How keys are laid out is `graph`'s own business and is
  not part of any interface.
- A store has a **commit number**: a whole number that goes up with every commit that changed something. It is
  kept in the store, so it reads the same after a close and an open.
- A store has a **format number**, written when it is made. A program that meets a higher format number than it
  knows refuses to open the store.

## 3. What crosses

### From `host`

| Ask | Given | Answer |
|---|---|---|
| Open | a place (a folder, or "in memory"); each key space's name and how it is read, named by `graph`; one of: make new, open existing, open read-only | a store |
| Close | the store | returns when everything committed is on disk; nothing is owed at the next open |
| Copy while open | the store; an empty place | a complete copy as of one commit number, usable as a store |
| Set the memory limit | a size, once per process | every store in the process shares the one limit |
| Memory in use | nothing | the size in use and the limit |

### From `graph`: reading

Every read is asked of a **view**: the store as it stood at one commit number.

| Ask | Given | Answer |
|---|---|---|
| Take a view | nothing | a view of the last commit, and its commit number |
| Get | a key space, a key | the value, or "absent" |
| Get many | a key space, a list of keys | a value or "absent" for each, in the order asked |
| Scan | a key space; a key prefix, or a first and last key; forwards or backwards | a stream of key and value pairs, in key order |
| Scan keys | the same | a stream of keys; no value is copied out |
| Count | a key space, a key prefix | how many keys; no value is copied out |

A key and its value sit in the same block on disk, so a key scan and a count still read the blocks the values are
in. A count that must be fast is kept as a value of its own by `views` (decided 2026-12-04).

### From `graph`: writing

| Ask | Given | Answer |
|---|---|---|
| Commit | a batch: an ordered list of "put this value at this key", "delete this key" and "delete every key under this prefix", across any of the key spaces | the new commit number |
| Last commit number | nothing | the number |

There is no write outside a batch.

### Back up to the user

Values, streams, commit numbers, and failures (section 5). Nothing else: `store` never calls into a module above it.

## 4. Rules that hold

1. **A view never changes.** Nothing committed after it was taken is seen through it. It can be held on any
   thread for as long as the holder likes, and holding one never makes a commit wait. A view held for a long time
   costs disk space, not waiting.
2. **A commit is whole or not at all.** Its steps apply in the order given. "Delete every key under this prefix"
   also removes a value the same batch put there earlier; a value put after it stays.
3. **One commit at a time for a store.** A second commit waits for the first. (`graph` allows one writer for a
   design, so this wait is not expected in practice.)
4. **A batch that changes nothing commits nothing** and answers with the current commit number.
5. **A stream uses bounded memory.** It reads from the store as the user pulls, keeps its view alive, and stops
   reading when the user lets go of it.
6. **Deleting a key that is absent is not a failure. Naming a key space the store was not opened with is.**
7. **Every ask may wait on the disk.** `store` does not know about the server's worker threads; the caller chooses
   which thread waits. This is what lets rule 7 of the module list be kept above it.
8. **Both backends keep every rule here**: in memory (for tests) and RocksDB. One set of checks is run against
   both. The in-memory backend's commit number starts at zero each time, and it refuses "copy while open".

## 5. Failures

| Failure | When |
|---|---|
| The place is not what the open asked for | "make new" where a store exists; "open existing" where none does |
| The store is held by another process | open |
| The format number is higher than this program knows | open |
| A write was asked of a read-only store | commit |
| The key space is not one the store was opened with | any ask |
| The disk or the stored data failed | any ask; the backend's own message is passed up unchanged |

After a failed commit nothing of the batch is in the store.

## 6. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered (reflow2 as found) |
|---|---|---|
| A prefix scan returns everything as one list | a scan is a stream | section 8, row 4 |
| A count reads every value | a count reads keys only | section 8, row 4 |
| A link type is filtered after the scan | a prefix can be any length, so `graph` puts the link type in the key and scans a longer prefix | section 8, row 4 |
| Reads and writes share one lock on the open design | reads go through a view that a commit does not wait on | section 8, row 1 |
| Put and delete exist outside a batch | every write is a batch | section 2, "each write call is one batch" |
| The storage engine checks each write against the schema and stamps times | `store` knows neither; both move up into `graph` | section 1: the store's two upward references |
| A 10,000-entry read cache behind a single lock | no cache in `store` beyond the backend's own | section 8, last row |
| One store can hold several designs; the design's id starts every key | one store, one design | none; it removes a way to open a design under the wrong name and find it empty |
| Six key spaces fixed in the store, one of them unused | the key spaces are named by `graph` at open | section 2, the key-space table |
| A write sequence and a random anchor, kept for the text index alone | one commit number, for any user | section 2, the text index's marker |

## 7. Not decided

- **Which on-disk store is the lasting choice.** RocksDB, through the `rocksdb` crate at its latest release when
  building starts (decided 2026-12-04). This interface is what a different one would have to keep.

Settled on 2026-12-04 by the store's detailed design (its section 4): each commit is forced onto the disk if the
100-at-once run shows the speed limits still hold; the memory limit and the open files per store start from
reflow2's numbers and are set again from that run; "get many" is kept to start and dropped if the run shows no
gain.

Settled on 2026-12-05 by `host`'s detailed design ([detailed design 13](../detailed-design/13-host.md), choice R5): **a view is held no
longer than the call that holds it.** Hosted, a call's time is 300 seconds to start, set again by the 100-at-once
run; on a person's own machine a call has no time limit. `store`'s count of views held and the age of the oldest
are shown at `host`'s readiness address.

## 8. What a check of this interface would show

For step 4. Each is run against both backends unless it says otherwise.

- A view taken before a commit still reads the old values after it.
- A batch whose commit is cut off (the process is killed, RocksDB only) leaves all of it or none of it.
- "Delete every key under this prefix" removes an earlier put of the same batch and keeps a later one.
- A count and a key scan copy no value out (counted at the backend).
- A scan of far more keys than fit the memory limit completes in bounded memory (RocksDB only).
- The commit number is the same after a close and an open, and higher after any commit that changed something.
