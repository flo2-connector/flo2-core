# Detailed design 1: `store`

**Status: agreed by the owner on 2026-12-04** ("Yes to all", to every recommendation of section 4 and both
changes of section 9). It is the first of the thirteen detailed designs
([the order](README.md)). It says how `store` keeps [interface 1 (storage)](../interfaces/01-storage.md).

**Built:** `store` holds code, since build 1 of 8. More of this document comes in build 8 of 8: the numbers set from
the 100-at-once run (choices C3 and C6).

It is built on interface 1; on the `store` entry of the [module list](../modules.md); on reflow2 0.105.0's
`foundation/store/` (read as source, `backend.rs`, `keys.rs`, `cache.rs`); and on what reflow2's own design has
already measured and decided about RocksDB: one memory budget shared by every open store (2026-09-27), and the
plan of 2026-11-22 to use RocksDB the way its big users do (one key per link, kept results written in the same
batch, a shared cache, snapshots for long reads, checkpoints for the backup). Most of that plan lands in `graph`
and `views`; what lands here is the store those modules need.

## 1. What `store` is for

It keeps keyed values for one design, commits a batch whole or not at all, and gives a view of one commit to read
from. It knows nothing of records, links or the schema.

- **Provides:** [interface 1](../interfaces/01-storage.md), to `graph` (reads and commits) and `host` (open, close,
  copy, memory limit). `tools` only passes an opened store on to `graph`. `graph` reaches it through two traits
  written here (added 2026-12-16; section 2).
- **Uses:** nothing.

## 2. Its parts

One crate, `store`, with three files and one optional dependency, and one more file built for tests only: the
stand-in store (`stand_in.rs`, behind the `stand-in` feature; added 2026-12-16).

| File | Holds |
|---|---|
| `lib.rs` | the public types below, the two traits the module above reaches a store through (added 2026-12-16), and the checks shared by both backends (key space known, batch not empty) |
| `memory.rs` | the in-memory backend |
| `rocks.rs` | the RocksDB backend, compiled only with the crate's `rocksdb` feature, so a test of any module above can build without the RocksDB compile (about ten minutes in reflow2) |
| `stand_in.rs` | with the `stand-in` feature only: the in-memory store with a read or a commit made to fail, for the tests of `graph` (section 3, "Through the two traits"; added 2026-12-16) |

The public types:

| Type | What it is |
|---|---|
| `Store` | an open store. Inside, an `enum` of the two backends, not a trait object: two backends are known, and a match costs nothing. Until 2026-12-16 that was the whole choice, and `graph` named this type. It still holds inside `store`: the two backends are an `enum`, and `Store` picks between them by a match. What changed is the way in from above: `graph` now reaches a store through the trait `OpenStore`, which `Store` answers (added 2026-12-16), because a test must be able to put a stand-in in the store's place with a storage failure put in, and an `enum` closed inside `store` lets nothing else stand there |
| `OpenStore` | a trait: every ask of an open store but opening one. `Store` answers it, and so does the stand-in (added 2026-12-16) |
| `KeySpace` | a name and how it is read: by whole key, by a fixed-length prefix, or in key order (choice C5) |
| `OpenMode` | make new, open existing, or open read-only |
| `Place` | a folder, or "in memory" |
| `View` | the store as it stood at one commit number. Can be sent to any thread and held as long as wanted. Inside, an `enum` of the two backends' views, as `Store` is |
| `StoreView` | a trait: every ask of a view. `View` answers it, and so does the stand-in's view (added 2026-12-16) |
| `Batch` | an ordered list of put, delete and delete-every-key-under-a-prefix |
| `Scan` | a stream of key and value pairs (or keys alone), pulled by the user, holding its `View`. With the `stand-in` feature it can also be made over another form's own stream, which it ends after the first failure (added 2026-12-16) |
| `CommitNumber` | a whole number that goes up by one with each commit that changed something |
| `StoreError` | the failures of section 5 |

```mermaid
flowchart TB
  host["host: open, close, copy, memory limit"]
  gr["graph: views, scans, commits"]
  subgraph store["store"]
    lib["lib.rs: Store, View, the two traits, Batch, Scan, CommitNumber, StoreError"]
    mem["memory.rs: copy-on-write maps"]
    rocks["rocks.rs: RocksDB, behind a feature"]
    meta["reserved key space: commit number, format number"]
  end
  host --> lib
  gr --> lib
  lib --> mem
  lib --> rocks
  rocks --> meta
  mem --> meta
```

## 3. How each ask is carried out

### Open

`graph` names its key spaces; `host` gives the place and the mode. The store adds one key space of its own, kept
from every user, which holds the commit number and the format number.

- **RocksDB:** one column family per key space, plus the reserved one. "Make new" refuses a folder that holds a
  store; "open existing" refuses one that does not. RocksDB's lock file is what makes a second process's open
  fail; its error is turned into "held by another process". "Read-only" opens with RocksDB's read-only mode. A
  format number higher than this program's is refused before anything else is read. Opening for writing changes files
  and adds the key spaces a store lacks, so a folder is first opened read-only and its format number read there: one
  with none, reflow2's own store among them, or a later one is refused with every file as it was
  (`crates/store/src/rocks.rs`, `another_programs_store_is_refused_and_left_byte_for_byte_as_it_was` and
  `a_store_made_by_a_later_format_is_refused_before_anything_is_read`). Until 2026-12-22 the key spaces were added
  first, and reflow2 could no longer open a design flo2-core had refused.
- **In memory:** one ordered map per key space. Its commit number starts at zero each time.

Opening reads two keys, and for writing the format number once more. It scans nothing, as rule 6 of the module list
asks.

### Take a view

- **RocksDB:** a RocksDB snapshot, with the commit number read through it. The crate (`rocksdb` 0.25) ties a
  snapshot's lifetime to the database it came from, so a view that can go to any thread and be held as long as
  wanted keeps the database and the snapshot together in one owned value. That is done with the `self_cell` crate,
  whose own `unsafe` code keeps an owner and a value borrowing from it together: the workspace forbids unsafe
  code, and `store` writes none (settled 2026-12-15, in place of the one small `unsafe` block first designed). A test
  checks that a view outlives every handle the caller had (section 8).
- **In memory:** every key space is a map behind a shared pointer. A view takes a copy of the pointers, not of the
  maps. A commit makes new maps for the key spaces it changed and swaps them in; a view taken before keeps the old
  ones. **The cost:** while any view holds the old maps (and `graph` always holds its current view), each changed
  key space is copied whole, so a write here takes time in proportion to the design's size. Measured in build 2:
  the same small batch took 6.1 ms at 1,000 records and 19.4 ms at 10,000 in memory, against 6.8 and 7.0 ms on
  RocksDB. The in-memory store is for tests and for scratch, so interface 5's write-time clause is held on RocksDB
  only (owner's word, 2026-12-06).

Taking a view never waits on a commit, and a commit never waits on a view (rule 1).

### Get, get many, scan, scan keys, count

All are asked of a view.

- **Get** reads one key. **Get many** asks RocksDB for many keys in one call (choice C7 says whether it stays).
- **Scan** is a RocksDB iterator bounded by the prefix or the first and last key, reading through the view's
  snapshot. It is pulled as the user asks, so its memory stays bounded (rule 5).
- **Scan keys** and **count** do not copy any value out. RocksDB keeps a key and its value side by side on disk,
  so the blocks holding the values are still read. This is a correction to interface 1 (section 9, first row): a
  count that must be fast is kept as a value of its own by `views`, not counted here.

### Commit

1. The batch's steps become one RocksDB write batch, in the order given. "Delete every key under this prefix" is
   one range delete (choice C4).
2. If the batch changes nothing, nothing is written and the current commit number is answered (rule 4).
3. Otherwise the commit number goes up by one, and the new number is written in the same write batch, into the
   reserved key space (choice C2). So the number and the change land together or not at all.
4. The write batch is written with the write-ahead log on. Whether each commit is forced onto the disk before it
   answers is choice C3.
5. The new commit number is answered.

One commit at a time for a store (rule 3): a commit takes the store's write lock for the length of steps 3 to 5.

### Through the two traits, and the stand-in (added 2026-12-16)

**The earlier choice, and what changed.** `Store` was designed as an `enum` of the two backends and not a trait
object, and `graph` held a `Store` and a `View` by those types. That left no way to put anything else in the
store's place: a test of `graph` could not make the disk fail, so nothing showed what `graph` does when a read or a
commit fails. On 2026-12-16 the asks were written down as two traits, `OpenStore` and `StoreView`, which `Store`
and `View` answer by calling their own asks. The `enum`s stay inside, where the two backends are known and a match
costs nothing; the traits are the way in from the module above.

- **What each trait holds.** `OpenStore`: the key spaces, whether it is read-only, take a view, commit, the last
  commit number, close, copy while open, and what the store reports of itself. `StoreView`: the commit number,
  get, get many, scan, scan keys and count. Open is not in a trait: it is how a `Store` is made. The value types
  and `StoreError` are used by both traits as they are.
- **Held as trait objects.** `graph` holds `Arc<dyn OpenStore>` and `Arc<dyn StoreView>`, not a type argument: a
  type argument on an open design would have to be written by every module above `graph`. So each ask is in a form
  with no type argument: "get many" takes `&[Vec<u8>]`, which is what `graph` has in hand, where `View`'s own
  takes anything that reads as bytes; "copy while open" takes a path; "close" takes the store in its box; and
  "take a view" answers a shared view, because a view is cloned by every reader of one commit and a trait object
  cannot say that it clones.
- **Threads and printing.** Both traits ask for `Send`, `Sync` and `Debug`, as `Store` and `View` have them.
  `OpenStore` also asks for `Any`, so that `graph` can take `store`'s own `Store` back out of the trait object
  when a design is closed and its store handed back to `host`. Another form of a store cannot be handed back as a
  `Store`, and `graph` hands the design back in that case.
- **Scans.** A scan asked through the trait is the same `Scan` or `KeyScan`: one indirect call for the ask and
  none for each entry pulled. So that another form of a view can answer a scan, `Scan::over` and `KeyScan::over`
  make one over any stream that can be sent to another thread, and the scan lets the stream go after its first
  failure or its end, which keeps "after a failure it ends" whatever it is given.
- **That third form of a scan is built only with the `stand-in` feature.** It was first built always, and the
  timing run showed the reading tools that scan most running slower. Four builds were timed in turn, six runs
  each: the build before; this change to `store` alone, with `graph` as it was and so no ask through a trait; the
  same with the third form taken out; and the whole change. With the third form in the build and `graph`
  untouched, the loop reading took 1.669 s against 1.641 s without it and 1.626 s before, and the graph report
  0.577 s against 0.566 s and 0.561 s. So about half of what the whole change cost came from a form of scan the
  program never makes. Why a form that is never made costs a pull anything was not found (no profiler could be
  run on the test machine). The stand-in is the one other form there is, so the third form is built with its
  feature and the program's scans are the two backends' own, as before.
- **The cost.** One indirect call for each ask, and one more pointer to follow for a view. Measured with the
  third form out of the program, six runs of each build taken in turn on a design of 9,636 records and 84,261
  links on disk: the six tools that have a time limit did not move beyond the spread between runs; the loop
  reading took about 0.03 s more (1.627 s to 1.659 s), the graph report about 0.01 s more (0.563 s to 0.573 s)
  and the closure report about 0.005 s more (0.133 s to 0.138 s).

**The stand-in.** `StandInStore` holds a `Store` made in memory and a list of the failures a test asked for, both
behind one shared pointer, so a clone is the same store: the test keeps one and hands `graph` the other. Each read
of its view first asks the list, then asks the in-memory view. A key space the store was not made with is refused
before the list is asked, and a batch with no step or with an unknown key space is answered before a failing
commit is counted, so the stand-in refuses what the store refuses in the same order. A scan made to fail part-way
is the in-memory scan wrapped by `Scan::over`. Interface 1, section 3, says what it does not do.

### Close, copy while open, memory limit

- **Close** flushes and drops the database; it answers when everything committed is on disk.
- **Copy while open** is a RocksDB checkpoint into the empty place: hard links where the place is on the same
  disk, copies where not. It answers with the commit number the copy holds. The in-memory backend refuses it. A
  commit waits while a copy is taken, and a view does not. Of a store opened for reading only, RocksDB's checkpoint
  leaves out the commits that are only in the write-ahead log, as a killed program leaves them, and says nothing
  (found on 2026-12-22, build 8, step 5, when `host` came to use the copy). So the log is copied beside the tables,
  the copy is opened to read the commit number it holds, and one that holds less than was read from the store is
  refused (`crates/store/tests/check_interface.rs`,
  `a_copy_of_a_store_opened_for_reading_only_holds_the_commits_that_are_only_in_its_log`).
- **Memory limit:** as reflow2 does since 2026-09-27, one block cache for the whole process, with every store's
  write buffers charged to it, so one number bounds both across all open designs. Set once, before the first
  store opens. "Memory in use" reads the cache's figure.
- **Making room** (added 2026-12-23, build 8, step 10; `rocks.rs`, `make_room`). The write buffers have half the
  budget. RocksDB itself writes out only the store that is being written to, so what every other open store holds
  stays. Each commit therefore asks first, across every store open for writing in the process: from three quarters of
  the share the stores that hold the most are written out in the background, and over the share the commit waits while
  they are, each once. A store being closed waits for whoever is making room, so a closed store is let go.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-04, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| C1 | The on-disk store and its Rust crate | RocksDB through the `rocksdb` crate; RocksDB through `rust-rocksdb`; another store | **RocksDB through the `rocksdb` crate, at its latest release when building starts** (0.25 in reflow2) | The module list names RocksDB to start. reflow2 kept the `rocksdb` crate on 2026-10-02 once upstream resumed releasing, and parked the switch. flo2-core reads nothing reflow2 stored: designs come over through the export file (decided 2026-12-03), so the key layout and the crate version are flo2-core's own, with nothing to migrate |
| C2 | The commit number | RocksDB's own sequence number; a counter of `store`'s own written in each commit | **A counter of its own, in the reserved key space, written in the same batch** | RocksDB's number goes up once per step, not once per commit, so it has gaps, and interface 5 orders lists of changes by a number with no gaps. The in-memory backend has no such number at all. A counter of its own is the same in both |
| C3 | When a commit counts as on disk | the operating system decides (reflow2 today); forced onto the disk before answering | **Measure both in the 100-at-once run; force each commit onto the disk if the speed limits still hold, otherwise leave it to the operating system and say so in the operator's notes** | Forcing is what keeps a commit after a power cut. Whether it fits the speed limits on flo2.io's disk is not known; the run answers it. Either way the write-ahead log is on, so a crash of the program alone loses nothing. Until the run, which is build 8's, each commit is forced onto the disk, and `set_commit_durability` is the switch the run uses (settled 2026-12-15). In the rehearsal on the test machine on 2026-12-23 forcing cost a write 5 to 7 milliseconds at the 95%, against a limit of 1 second: it is put forward to stand ([checks.md](../checks.md), section 5) |
| C4 | How "delete every key under this prefix" is done | one range delete; one delete per key | **One range delete, kept only if the check that a view held across it still reads the old values passes** | A range delete is one step however many keys it covers. reflow2's source has a comment that RocksDB's range deletes "interact badly with older snapshots"; nothing in reflow2's design records a measurement of it, and flo2-core holds views for long reads. So the check of interface 1 decides it, against the RocksDB version used |
| C5 | How a key space is tuned | the same settings for every key space; `graph` says how each is read | **`graph` says how each key space is read** (by whole key, by a fixed-length prefix, or in key order), and `store` turns that into RocksDB settings: a bloom filter for the first two, a prefix extractor for the second | It is how RocksDB's big users tune it, and reflow2's plan of 2026-11-22 (part f) asks for it. `store` still knows nothing of what a key means: it is told a read pattern, not a layout. reflow2 could not use a prefix extractor because its keys began with a design id of any length; flo2-core's keys hold no design id (one store, one design), so `graph` can give fixed-length prefixes |
| C6 | The starting numbers | — | **reflow2's: a 128 MB shared budget, a 4 MB write buffer per key space, 64 open files per store**; each set again from the 100-at-once run. A write buffer takes its memory 64 KiB at a time since 2026-12-23 (section 6). With these the run on flo2.io's box met the pass mark on 2026-12-24, the stores sharing 128 MB at the most ([the checks](../checks.md), section 5) | They are reflow2's defaults, chosen and measured on 2026-09-27. Interface 1 already says these are set by measurement |
| C7 | Whether "get many" stays | keep; drop | **Keep it to start, and drop it if the run shows no gain over separate gets** | Interface 1 says the same. Reading the records at the far end of many links is a common step, and RocksDB answers many keys faster in one call. No gain was seen in the rehearsal of 2026-12-23 on the test machine ([checks.md](../checks.md), section 5); the run on flo2.io's box decides |

## 5. Failures

| Failure | Where it comes from | What the caller is told |
|---|---|---|
| The place is not what the open asked for | the mode against what is in the folder | which mode, and what was found |
| Held by another process | RocksDB's lock file | the folder |
| The format number is higher than this program knows | the reserved key space | both numbers |
| A write asked of a read-only store | the open mode | the store is read-only |
| An unknown key space | any ask | its name |
| The disk or the stored data failed | RocksDB | RocksDB's message, unchanged |
| The in-memory backend refuses the ask | "copy while open", in memory | which ask |
| The memory limit is already fixed | setting it a second time, or after a store has opened | the limit in force |
| The key spaces cannot be kept | an open given an empty or repeated name, or a prefix length of zero | the reason |

The last three were added on 2026-12-15: two the design named only in prose, the third an open it had not
foreseen.

After a failed commit nothing of the batch is in the store: RocksDB writes a write batch whole or not at all, and
the commit number is in the same batch.

## 6. Threads, memory and disk

- **Every ask may wait on the disk** and runs on the thread that asks. `store` starts no thread of its own beyond
  RocksDB's background flushing and compaction.
- **A held view holds disk space, not memory**: RocksDB keeps the files the snapshot needs until it is let go.
  How long a view may be held is set by `host` (interface 1, section 7); `store` reports the number of views held
  and the age of the oldest, so the limit can be set from what is seen.
- **Memory** is the one shared budget of section 3, plus RocksDB's index and filter blocks, which are charged to
  the same cache.
- **What a write buffer takes at its first write** (2026-12-23, build 8, step 10; choice C6). RocksDB gives a write
  buffer an eighth of its full size at once unless told otherwise, 512 KiB here, and a design has nine key spaces with
  `store`'s own. With 25 designs open and a little written in each, that was up to 112 MiB of the 128, nearly all of
  it empty and none of it to be let go, so the blocks read had no room: every reading of a whole design read its
  blocks out of the files again. Found in the load of 100 callers at once ([checks.md](../checks.md), section 5) and
  shown in two ways: with a budget of 1,024 MB in place of 128 the slow readings were four times as fast, for 45 MiB
  more memory; and with the budget as it was and 64 KiB taken at a time, they were as fast again, for 110 MiB less.
- **Open files**: the per-store number times the number of open designs. `host` checks the process's file limit
  against it at start, as reflow2 does.

## 7. What comes from reflow2 0.105.0

| reflow2 | Here |
|---|---|
| `backend.rs`: the shared memory budget, the per-family write buffer, the open-file cap, the bloom filters, the checkpoint, the batch of put, delete and range delete | kept, as section 3 says |
| `backend.rs`: six column families fixed in the store, one unused | not kept: `graph` names the key spaces |
| `backend.rs`: put and delete outside a batch; a prefix scan returning one list | not kept: every write is a batch; a scan is a stream |
| `backend.rs`: the write sequence and the search index's random anchor | replaced by the one commit number |
| `keys.rs`: the next-prefix helper | kept, for the range delete's upper bound |
| `keys.rs`: the key layout with the design's id first | not kept: the layout is `graph`'s, and holds no design id |
| `cache.rs`: the 10,000-entry read cache behind one lock | not kept: RocksDB's block cache is the cache |

## 8. Tests

**The planned check for interface 1** runs as one set of tests against both backends, as its section 8 lists:

- a view taken before a commit still reads the old values after it;
- a batch cut off by killing the process leaves all of it or none of it (RocksDB only);
- "delete every key under this prefix" removes an earlier put of the same batch and keeps a later one;
- a scan of far more keys than the memory limit completes in bounded memory (RocksDB only);
- the commit number is the same after a close and an open, and one higher after a commit that changed something.

**Tests of this design's own choices:**

- a view held across a range delete still reads the old values, under the RocksDB version used (choice C4);
- a view sent to another thread and held after every other handle is dropped still reads correctly (the
  `self_cell` value of section 3);
- the commit number has no gaps over many commits, and a batch that changes nothing leaves it as it was (C2);
- a second process's open fails as "held by another process";
- a store made by a later format is refused before anything is read, with every file as it was;
- the shared budget holds with many stores open (memory in use stays at or under it;
  `crates/store/tests/shared_budget.rs`). With the settings C6 started from it did not: with twelve stores open the
  write buffers held 33.7 MB, all of it pinned, against a 16 MiB share and a 32 MiB limit, and the test was kept and
  not run. The two causes are above, the 512 KiB each write buffer took and RocksDB writing out only the store that is
  written to, and since both were answered on 2026-12-23 it runs with the others.

**Tests of the two traits and the stand-in (added 2026-12-16):**

- asked through the two traits, a store and a view answer as they do when asked directly, on both backends;
- with the `stand-in` feature, a scan made over another stream hands it out and ends after the first failure;
- with the `stand-in` feature: with no failure asked for the stand-in answers as the in-memory store does; a
  chosen kind of read fails in the test's words and the others answer; from the n-th read on every read fails and
  a scan asked for before reads on; a scan made to fail part-way hands out its entries, then the failure, then
  ends; the n-th commit fails and writes nothing, and the ones around it go through; cloned, it is the same store.

**Measured in the 100-at-once run:** forcing each commit onto the disk or not (C3); the starting numbers (C6);
get many against separate gets (C7).

## 9. Changes this asks of interface 1

Both made on the owner's word of 2026-12-04.

| Interface 1 says | Proposed | Why |
|---|---|---|
| "Scan keys … no value is read"; "Count … no value is read"; the check "a count and a key scan read no values" | **no value is copied out**, and every key passed over is counted beside the values (owner's word, 2026-12-06); a count that must be fast is kept by `views` | RocksDB keeps a key and its value in the same block on disk, so reading the keys reads the blocks the values are in |
| Open is given "the key spaces" | open is given **each key space's name and how it is read** (choice C5) | So RocksDB can be tuned per key space without `store` learning what a key means |

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-04 and took each recommendation:

1. **C1:** RocksDB through the `rocksdb` crate, at its latest release when building starts.
2. **C2:** a commit number of `store`'s own, written in the same batch as the change.
3. **C3:** measure, and force each commit onto the disk if the speed limits still hold.
4. **C4:** one range delete, kept only if the view check passes.
5. **C5:** `graph` says how each key space is read, and `store` tunes RocksDB from that.
6. **C6 and C7:** start from reflow2's numbers and keep "get many", each set again from the run.
7. **Section 9:** the two changes to interface 1.
