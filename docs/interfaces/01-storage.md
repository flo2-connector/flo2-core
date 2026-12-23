# Interface 1: storage

**Status: proposed on 2026-12-02. On 2026-12-04 the owner agreed the store's detailed design
([detailed design 1](../detailed-design/01-store.md)), which settles the points of section 7 it names and changed
two lines here; the rest is as proposed.** It is one of the interface documents that section 4
of the [module list](../modules.md) calls for. It says what crosses the boundary under `store`, in each direction,
and the rules that hold there.

**Built:** `store` holds code, since build 1 of 8.

It is built on [reflow2 as found](../reflow2-as-found.md), sections 2 and 8.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `store` | keeps keyed values for one design, in memory or on disk |
| Uses | `graph` | reads and writes one design's records and links through it |
| Uses | `host` | opens and closes a store, copies it while it is open, sets the memory limit |

No other module sees this interface. A module above `graph` never holds a key or a stored byte.

`graph` reaches the store through two traits `store` writes, never by the store's own type (added 2026-12-16;
section 3, "The asks as two traits").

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
  knows refuses to open the store. Nothing is written in a folder before its format number is known: a store another
  program made, or a later version, is refused and left as it was (2026-12-22).

## 3. What crosses

### From `host`

| Ask | Given | Answer |
|---|---|---|
| Open | a place (a folder, or "in memory"); each key space's name and how it is read, named by `graph`; one of: make new, open existing, open read-only | a store |
| Close | the store | returns when everything committed is on disk; nothing is owed at the next open |
| Copy while open | the store; an empty place | a complete copy as of one commit number, usable as a store |
| Set the memory limit | a size, once per process | every store in the process shares the one limit |
| Memory in use | nothing | the size in use and the limit |
| Set whether a commit is forced onto the disk | "forced before the commit answers" or "left to the operating system", for every store of the process | nothing. A forced commit survives a power cut; one left to the system survives a crash of the program alone. Forced is what holds when nothing is set (detailed design 1, choice C3) |

The memory limit that holds when none was set, and the number of table files one store keeps open, are
constants `store` states, so that `host` can check the process's limits against the numbers a store really uses
(detailed design 1, choice C6).

### From `graph`: reading

Every read is asked of a **view**: the store as it stood at one commit number.

| Ask | Given | Answer |
|---|---|---|
| Take a view | nothing | a view of the last commit, and its commit number |
| Get | a key space, a key | the value, or "absent" |
| Get many | a key space, a list of keys | a value or "absent" for each, in the order asked |
| Scan | a key space; a key prefix, or a first and last key, both included (settled 2026-12-15); forwards or backwards | a stream of key and value pairs, in key order |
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

### About the store itself

| Ask | Given | Answer |
|---|---|---|
| Key spaces | nothing | the key spaces the store was opened with, each with its name and how it is read |
| Is it read-only | nothing | whether the store refuses commits |
| What it reports of itself | nothing | the views held right now and how long the oldest has been held; the values copied out and the keys passed over since the store opened |

`graph` asks the first when it opens a design, to see that the store has the key spaces it needs. The counts of
values copied out and keys passed over are what the check "reads do not grow with the size of the design" reads.

### The asks as two traits (added 2026-12-16)

`store` writes the asks above down as two traits, and `graph` reaches a store through them and in no other way.

| Trait | What answers it | The asks it holds |
|---|---|---|
| `OpenStore` | an open store | its key spaces; whether it is read-only; take a view; commit; the last commit number; close; copy while open; what it reports of itself |
| `StoreView` | a view of a store | the commit number it stands at; get; get many; scan; scan keys; count |

Together they hold every ask of an open store and of a view. They do not hold what a trait cannot: **open**, which
is how a store is made; the values that cross (a key space, a batch, a key range, a direction, a commit number, the
store's report of itself); the failures of section 5; and the settings of the whole process (the memory limit,
whether a commit is forced onto the disk). All of those stay as they were.

- **`store`'s own store and view answer the two traits**, each ask as it answers it when asked directly. Nothing
  about how a store is opened, closed or copied by `host` changes: `host` still names the store itself.
- **`graph` holds its store and each view of it as the traits.** It names `store`'s own store in two places only:
  where a design is opened on a place (it opens the store there), and where a closed design hands its store back
  ([interface 3](03-read-view-and-write-batch.md), section 3).
- **Each ask has a form that leaves no type to the caller**, so that a store and a view can be held without
  knowing which form of store is behind them. "Get many" takes its keys as a list of byte strings; "copy while
  open" takes a path; a view is handed out shared, since many readers hold one. A scan answers the same two
  streams as before: another form of a view makes one over its own stream of pairs or of keys, and the stream ends
  after the first failure whatever it was given. Making a scan over another stream is built only with the
  `stand-in` feature, because the stand-in is the one other form there is: the program's scans are the two
  backends' own, as they were.
- **The cost** is one indirect call for each ask of a store or a view: one for a get, one for a "get many", one
  for a scan however many entries are pulled from it. Measured on 2026-12-16 against the build before, on the test
  machine, a design of 9,636 records and 84,261 links on disk, six runs of each taken in turn: the six tools that
  have a time limit did not move beyond the spread between runs; the loop reading took about 0.03 s more (1.63 s
  to 1.66 s), the graph report about 0.01 s more (0.56 s to 0.57 s) and the closure report about 0.005 s more
  (0.133 s to 0.138 s).
- **Why.** So that another form of a store can stand where the real one does. The first is the stand-in below: no
  real store can be made to fail when a test wants it to, so what `graph` does when the disk fails could not be
  shown before.

### A stand-in store, for tests only (added 2026-12-16)

`store` ships one more thing that answers the two traits: the in-memory store with failures put in, built only
when the build switch `stand-in` is on. `graph` turns the switch on for its tests alone, so no program is built
with it. A test keeps one handle on it and gives another to `graph`; they are the same store. The test tells it, at
any time:

- that one kind of read fails (get, get many, scan, scan keys or count), in one key space or in all;
- that every read fails from the n-th on, counted from when it was told;
- that a scan hands out so many entries, then fails, then ends;
- that the n-th commit fails: nothing of its batch is written and the commit number does not move, and the commits
  before and after it go through;
- that nothing fails any more.

Each failure is "the disk or the stored data failed" (section 5), carrying words the test chooses, unchanged.
With no failure asked for it answers exactly as the in-memory store does, because inside it is one.

What the stand-in does not do. It keeps nothing on disk: it refuses "copy while open", its commit number starts at
zero, and what only RocksDB shows (a commit cut off by a kill, a second process, the memory limit) it cannot show.
It does not fail of itself, and it does not say which failures a real disk gives or in what words. It fails a whole
ask, or a scan after so many entries: it hands out no damaged value, no short answer and no key out of order. A
commit it fails writes nothing: it does not stand for a commit the disk took and then reported as failed. It does
not fail taking a view, closing, or the asks about the store itself. It counts an ask, not a pull: a scan asked for
before the store went bad reads on to its end. It is not a third backend, and rule 8 is not checked against it.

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
4. **A batch that changes nothing commits nothing** and answers with the current commit number. "Changes nothing"
   is a batch with no step. One whose steps leave every value as it was (a delete of an absent key, a put of the
   value already there) is a commit and takes a number: telling the two apart would read every key of every
   commit, and `graph` decides whether anything changed before it writes (settled 2026-12-15).
5. **A stream uses bounded memory.** It reads from the store as the user pulls, keeps its view alive, and stops
   reading when the user lets go of it.
6. **Deleting a key that is absent is not a failure. Naming a key space the store was not opened with is.**
7. **Every ask may wait on the disk.** `store` does not know about the server's worker threads; the caller chooses
   which thread waits. This is what lets rule 7 of the module list be kept above it.
8. **Both backends keep every rule here**: in memory (for tests, and since 2026-12-22 for a pinned design read from
   its export, [interface 8](08-find-a-design-by-its-id.md)) and RocksDB. One set of checks is run against
   both. The in-memory backend's commit number starts at zero each time, and it refuses "copy while open". An
   in-memory place holds nothing before a store is made in it, so "open existing" and "open read-only" are refused
   there, as a place that is not what the open asked for (settled 2026-12-15).

## 5. Failures

| Failure | When |
|---|---|
| The place is not what the open asked for | "make new" where a store exists; "open existing" where none does; "open read-only" of a store that lacks a key space the open names, since a read-only open adds none (settled 2026-12-15) |
| The store is held by another process | open |
| The format number is higher than this program knows | open |
| A write was asked of a read-only store | commit |
| The key space is not one the store was opened with | any ask |
| The disk or the stored data failed | any ask; the backend's own message is passed up unchanged |
| The in-memory backend refuses the ask | "copy while open", in memory (added 2026-12-15) |
| The memory limit is already fixed | setting it a second time, or after a store has opened (added 2026-12-15) |
| The key spaces cannot be kept | an open given an empty or repeated name, or a prefix length of zero (added 2026-12-15) |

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
- A copy taken while the store is open is a whole store as of the commit number answered, and a commit made after it
  is not in it; so too of a store opened for reading only whose last commits are only in the write-ahead log (RocksDB
  only; the second added 2026-12-22, build 8, step 5).
- The commit number is the same after a close and an open, and higher after any commit that changed something.
- Asked through the two traits, a store and a view answer as they do when asked directly (added 2026-12-16).

For the stand-in store (added 2026-12-16; in memory only, since that is what it is): with no failure asked for it
answers as the in-memory store does; the kind of read it was told to fail fails in the test's words and no other
does; from the n-th read on every read fails; a scan made to fail part-way hands out its entries, then the failure,
then ends; the n-th commit fails, writes nothing and leaves the commit number where it was. What `graph` does on a
store that fails is a check of interface 3 (its section 8).

## 9. The names in the code

Every name `store` makes public, beside what it belongs to in this document. A test reads this section and fails
when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; `store` came under
it on 2026-12-15). A name that is not here is private to the module. Changing what `store` offers means changing
this table in the same pull request.

| What it belongs to | Names in `store` |
|---|---|
| A store, and a place for one (section 3, from `host`) | `store::Store`, `store::Place` |
| Open: the three ways to open, and a key space with its name and how it is read (sections 2 and 3) | `store::Store::open`, `store::OpenMode`, `store::KeySpace`, `store::KeySpace::new`, `store::KeySpace::name`, `store::KeySpace::read_by`, `store::ReadBy` |
| Close | `store::Store::close` |
| Copy while open | `store::Store::copy_while_open` |
| Set the memory limit, and the limit that holds when none was set | `store::set_memory_limit`, `store::DEFAULT_MEMORY_LIMIT` |
| Memory in use | `store::memory_in_use`, `store::MemoryUse` |
| Set whether a commit is forced onto the disk | `store::set_commit_durability`, `store::Durability` |
| The number of table files one store keeps open | `store::MAX_OPEN_FILES_PER_STORE` |
| Take a view, and the commit number it stands at (section 3, reading; rule 1) | `store::Store::view`, `store::View`, `store::View::commit_number` |
| Get, and get many | `store::View::get`, `store::View::get_many` |
| Scan and scan keys: the range asked for, the direction, and the two streams | `store::View::scan`, `store::View::scan_keys`, `store::KeyRange`, `store::KeyRange::all`, `store::KeyRange::prefix`, `store::KeyRange::between`, `store::Direction`, `store::Scan`, `store::KeyScan` |
| Count | `store::View::count` |
| A batch and its three kinds of step (section 3, writing; rules 2 and 4) | `store::Batch`, `store::Batch::new`, `store::Batch::put`, `store::Batch::delete`, `store::Batch::delete_prefix`, `store::Batch::len`, `store::Batch::is_empty` |
| Commit, and the last commit number | `store::Store::commit`, `store::Store::last_commit_number` |
| A commit number (section 2) | `store::CommitNumber`, `store::CommitNumber::ZERO`, `store::CommitNumber::get` |
| About the store itself: its key spaces, whether it is read-only, what it reports of itself | `store::Store::key_spaces`, `store::Store::is_read_only`, `store::Store::stats`, `store::StoreStats` |
| A failure, and what was found at a place that is not what the open or the copy asked for (section 5) | `store::StoreError`, `store::Found` |
| The asks as two traits, which `graph` reaches a store through: an open store, and a view of one (section 3; added 2026-12-16) | `store::OpenStore`, `store::StoreView` |
| A scan and a key scan made over another form's own stream, for whatever else answers the view trait; built only with the `stand-in` feature (section 3; added 2026-12-16) | `store::Scan::over`, `store::KeyScan::over` |
| A stand-in store, for tests only, behind the build switch `stand-in` (section 3): the in-memory store, told which kind of read fails, from which read on every read fails, after how many entries a scan fails, which commit fails, and that nothing fails any more (added 2026-12-16) | `store::stand_in::StandInStore`, `store::stand_in::StandInStore::new`, `store::stand_in::StoreRead`, `store::stand_in::StandInStore::fail`, `store::stand_in::StandInStore::fail_from_read`, `store::stand_in::StandInStore::fail_scans_after`, `store::stand_in::StandInStore::fail_commit`, `store::stand_in::StandInStore::mend` |

## 10. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
store::Batch::delete(&mut self, key_space: &str, key: impl Into<Vec<u8>>) -> &mut Self
store::Batch::delete_prefix(&mut self, key_space: &str, prefix: impl Into<Vec<u8>>) -> &mut Self
store::Batch::is_empty(&self) -> bool
store::Batch::len(&self) -> usize
store::Batch::new() -> Self
store::Batch::put(&mut self, key_space: &str, key: impl Into<Vec<u8>>, value: impl Into<Vec<u8>>) -> &mut Self
store::CommitNumber::get(self) -> u64
store::KeyRange::all() -> Self
store::KeyRange::between(first: impl Into<Vec<u8>>, last: impl Into<Vec<u8>>) -> Self
store::KeyRange::prefix(prefix: impl Into<Vec<u8>>) -> Self
store::KeyScan::over(keys: impl Iterator<Item = Result<Vec<u8>, StoreError>> + Send + 'static) -> KeyScan
store::KeySpace::name(&self) -> &str
store::KeySpace::new(name: impl Into<String>, read_by: ReadBy) -> Self
store::KeySpace::read_by(&self) -> ReadBy
store::OpenStore::close(self: Box<Self>) -> Result<(), StoreError>
store::OpenStore::commit(&self, batch: Batch) -> Result<CommitNumber, StoreError>
store::OpenStore::copy_while_open(&self, into: &Path) -> Result<CommitNumber, StoreError>
store::OpenStore::is_read_only(&self) -> bool
store::OpenStore::key_spaces(&self) -> &[KeySpace]
store::OpenStore::last_commit_number(&self) -> CommitNumber
store::OpenStore::stats(&self) -> StoreStats
store::OpenStore::view(&self) -> Result<Arc<dyn StoreView>, StoreError>
store::Scan::over(pairs: impl Iterator<Item = Result<(Vec<u8>, Vec<u8>), StoreError>> + Send + 'static) -> Scan
store::Store::close(self) -> Result<(), StoreError>
store::Store::commit(&self, batch: Batch) -> Result<CommitNumber, StoreError>
store::Store::copy_while_open(&self, into: impl AsRef<Path>) -> Result<CommitNumber, StoreError>
store::Store::is_read_only(&self) -> bool
store::Store::key_spaces(&self) -> &[KeySpace]
store::Store::last_commit_number(&self) -> CommitNumber
store::Store::open(place: &Place, key_spaces: &[KeySpace], mode: OpenMode) -> Result<Store, StoreError>
store::Store::stats(&self) -> StoreStats
store::Store::view(&self) -> Result<View, StoreError>
store::StoreView::commit_number(&self) -> CommitNumber
store::StoreView::count(&self, key_space: &str, prefix: &[u8]) -> Result<u64, StoreError>
store::StoreView::get(&self, key_space: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StoreError>
store::StoreView::get_many(&self, key_space: &str, keys: &[Vec<u8>]) -> Result<Vec<Option<Vec<u8>>>, StoreError>
store::StoreView::scan(&self, key_space: &str, range: KeyRange, direction: Direction) -> Result<Scan, StoreError>
store::StoreView::scan_keys(&self, key_space: &str, range: KeyRange, direction: Direction) -> Result<KeyScan, StoreError>
store::View::commit_number(&self) -> CommitNumber
store::View::count(&self, key_space: &str, prefix: &[u8]) -> Result<u64, StoreError>
store::View::get(&self, key_space: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StoreError>
store::View::get_many<K: AsRef<[u8]>>(&self, key_space: &str, keys: &[K]) -> Result<Vec<Option<Vec<u8>>>, StoreError>
store::View::scan(&self, key_space: &str, range: KeyRange, direction: Direction) -> Result<Scan, StoreError>
store::View::scan_keys(&self, key_space: &str, range: KeyRange, direction: Direction) -> Result<KeyScan, StoreError>
store::memory_in_use() -> MemoryUse
store::set_commit_durability(durability: Durability)
store::set_memory_limit(bytes: usize) -> Result<(), StoreError>
store::stand_in::StandInStore::fail(&self, read: StoreRead, key_space: Option<&str>, message: &str)
store::stand_in::StandInStore::fail_commit(&self, n: u64, message: &str)
store::stand_in::StandInStore::fail_from_read(&self, n: u64, message: &str)
store::stand_in::StandInStore::fail_scans_after(&self, entries: u64, key_space: Option<&str>, message: &str)
store::stand_in::StandInStore::mend(&self)
store::stand_in::StandInStore::new(key_spaces: &[KeySpace]) -> Result<StandInStore, StoreError>
```
