# Detailed design 3: `graph`

**Status: agreed by the owner on 2026-12-05** ("I agree with the eight choices and the four interface changes",
to every recommendation of section 4 and the changes of section 9). It is the third of the thirteen detailed designs
([the order](README.md)). It says how `graph` keeps [interface 3 (read view and write batch)](../interfaces/03-read-view-and-write-batch.md),
[interface 4 (a kind's rules)](../interfaces/04-a-kinds-rules.md) and
[interface 5 (list of changes)](../interfaces/05-list-of-changes.md), on top of `store` and `schema` as their
detailed designs were agreed ([1](01-store.md), [2](02-schema.md)).

**Built:** `graph` holds code, since build 1 of 8.

**Built on a shared module since 2026-12-27** (the owner's word that the shared modules come first). What any
program can use of it moved to [flo2-connector/modules](https://github.com/flo2-connector/modules), whose [detailed
design 3](https://github.com/flo2-connector/modules/blob/main/docs/detailed-design/03-graph.md) says how the keys
are laid out and how each ask is carried out. This document says what stays here, and keeps the owner's eight
choices with what each was weighed against, the measurements behind them, and what comes from reflow2.

It is built on those five documents; on the `graph` entry of the [module list](../modules.md); on
[where reflow2's code goes](../where-reflow2s-code-goes.md), the `graph` table; and on reflow2 0.105.0's
`graph.rs`, `graph_read.rs`, `twins.rs`, `identity.rs`, `provenance.rs`, `sanitize.rs` and
`foundation/store/engine/stamps.rs`, all read as source.

## 1. What `graph` is for

The records and links of one design, handed out as a read view or a write batch. It lays them out as keys in
`store`, checks every ordinary write against `schema`, runs the rules each kind registers at fixed points, writes
the times on a record, keeps paired properties and links in step, and on each commit builds the list of what
changed and hands it to `views` and `search`. It holds no rule about any one kind of record.

It provides interfaces 3, 4 and 5. It uses interfaces 1 and 2.

## 2. Its parts

One crate, `graph`.

| File | Holds |
|---|---|
| `lib.rs` | `settings`, which makes what a design is opened with from the schema handed in; and what the shared module offers, handed on name by name, its stand-ins behind the `stand-in` feature |
| `words.rs` | reflow2's words for each refusal, made from the reason's data; and flo2-core's where reflow2 has none: a version not known, and the two times reflow2 does not keep |
| `written_under.rs` | which version of the schema a design is written under: the one its store was made under, or a later one an accepted decision moves it to; and the records it holds of types that version does not have ([detailed design 2](02-schema.md), section 3; added 2026-12-31). Read by `kinds`' rules, `exchange`'s import and the stamp of an export |

Every type a module above names (`Design`, `View`, `Batch`, `Record`, the traits) is the shared one, handed on.
Nothing is wrapped, so a call goes straight there.

```mermaid
flowchart LR
  schema["schema: the one schema"]
  settings["lib.rs: settings"]
  words["words.rs: reflow2's words for a refusal"]
  shared["the shared graph: views, batches, lists of changes"]
  store["store"]
  users["views, search, kinds, checks, exchange, hub, tools, callpath"]
  schema --> settings --> shared --> store
  words --> settings
  users -- "asks" --> shared
```

## 3. How each ask is carried out

As [the shared detailed
design](https://github.com/flo2-connector/modules/blob/main/docs/detailed-design/03-graph.md), section 3, says. What
flo2-core's settings choose there:

| What is chosen | For a design |
|---|---|
| The version (choice G4) | one number: a new design is made under the schema's, a design opens only under one the program knows, newer or not. Only the owner's word moves it to a later one, and the one it was made under is kept beside it (2027-01-01; [detailed design 2](02-schema.md), section 3) |
| A whole number for a property declared as a number | written as that number, as reflow2 writes it |
| The two later times: when a record's words last changed, and when it last answered | kept |
| Who each record and link was last written for, and through which agent (2027-01-01; interface 3, rule 15) | kept |
| The words of a refusal | reflow2's |

**Before a program opens a design for writing** it can ask whether the version there is one it knows, with nothing
written (`Design::look_first`; `tools` asks it when a design is put together).

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| G1 | The key layout | reflow2's: three copies of a link, each holding its properties, and keys beginning with the design's id; links by their ends only, with no copy led by the link type; the layout of section 3 | **The layout of section 3**: a link's properties written once, the copies by its ends carrying keys only; every key looked up by an id beginning with an 8-byte hash of the id (the first 8 bytes of its SHA-256, the function `schema` uses for a type's code); set again if the 100-at-once run says so | A link is written once instead of three times. "Every link of one type" stays a prefix scan. The fixed-length hash lets `store` give "links out of this record" a bloom filter, so a record with no links of that kind costs no disk read; reflow2 could not, because its keys began with a design id of any length. The cost is one "get many" when a link's properties are wanted, which `store`'s choice C7 keeps for this. reflow2 as found already notes one of its three copies is never scanned |
| G2 | Where a record's stamps are kept | as properties under reserved names inside the map (reflow2); a key space of their own; at the front of the record's value | **At the front of the record's value** | Every full read of a record reads its stamps, so one get serves both. The property map then holds exactly what the caller wrote, so the content hash and "did anything change" compare the map alone, with nothing to strip out first |
| G3 | Which records the writer is credited with | those in the list of changes; every record a write named, changed or not (reflow2) | **Every record a write named, as reflow2 does** | reflow2 credits every record its write path passes, changed or not (the list it keeps in `graph.rs` as each
record is written). A list of changes leaves out a write that changed nothing (decided 2026-12-02), so the credit needs its own list |
| G4 | A design written under another version of the schema | open it anyway; refuse a newer one, as reflow2 does, open an older one and raise it to the program's at its next commit; refuse every version the program does not know, and change a design's version only on its owner's word | **Refuse every version not known, and change none** (the owner's decision of 2026-12-17; the second way from 2026-12-05 until it was built on 2026-12-22) | A design written under a newer version may hold types this program cannot name, and reading it would quietly show less than is there. An older version the program knows is held as data and stays readable, so no design has to be moved, and a program updated is no reason to change what a design says of itself |
| G5 | How the current view is swapped | a lock held only long enough to copy a pointer; the `arc-swap` crate | **A standard-library lock held only to copy a pointer** | A reader holds it for nanoseconds and never during a read, so no reader waits on a writer's work (interface 3, rule 4). It needs no new crate; `arc-swap` is the change if a measurement ever shows the lock |
| G6 | How a follow-behind consumer is told | `graph` runs a thread that hands each list over; `graph` rings a bell and the consumer takes the list in on its own time | **`graph` rings a bell and starts no thread of its own** | `search` already has to catch up before it answers (interface 5, rule 5), so it can take the lists in from that path or from its own thread. `graph` then has no thread to start, stop or wait for when a design closes |
| G7 | The limits on lists of changes | — | **A list over 10,000 entries is kept as "everything may have changed"; at most 1,000 unconfirmed lists are kept, after which the oldest is dropped and its consumer is told "everything may have changed"**; both set again from the run | A normal call writes tens of entries; only an import is large, and an import's consumers are better rebuilt from a view. The cap keeps a consumer that has stopped from growing the store without bound. Interface 5 left both numbers open |
| G8 | Where a record's content hash lives | in `kinds`, beside the one rule that compares it; in `graph`, as reflow2 keeps it in its core | **In `graph`, reflow2's function unchanged** | `kinds` compares it (a write refused when the record moved since the caller read it) and `exchange` writes it; both may use `graph`, and only one copy of the function may exist, which is reflow2's own lesson. Unchanged, the same properties give the same hash as in reflow2 |

## 5. Failures

[Interface 3](../interfaces/03-read-view-and-write-batch.md), section 5. Each refusal of `graph`'s own has a reason
of its own as data, and `words.rs` has a line for each: a reason that the shared module adds later, before it has
one here, is said in that module's plain words. A failure inside a batch leaves the batch open and as it was before
the failed write.

## 6. Threads, memory and disk

- **Threads:** `graph` starts none (choice G6). A batch is used from one thread at a time; a view from any number.
- **Waiting:** only for the writer lock, up to the time the asker gives. A reader waits on nothing (choice G5).
- **Memory:** a batch holds the writes it has made and its undo steps, so its memory grows with the batch and not
  with the design. An import of a large design is one batch, so it holds the whole import until it commits. flo2.io's
  largest design, measured on 2026-12-02, exports at about 51 MB (9,472 records, 83,024 links); the batch holds
  about that much, which the 100-at-once run is to confirm fits beside the shared store budget. A stream holds one record or link at a
  time (interface 3, rule 11).
- **A view told that nearly every record and link will be asked for holds them** (`held.rs`; 2026-12-23, build 8,
  step 10). A reading of a whole design, as the gap checks and the loop's reading are, asks for the records of a type
  and for the links at one record after another, check after check. Asked of the store, each is found by its key,
  copied out and decoded again: sampled while it answered, 85% of what `loop_status` took on the largest design. So
  such a reading first says so (`Reader::hold_links`), and the view then reads the records and the links
  once from end to end, decodes each once, and answers from memory: the same records and links in the same order, so
  nothing above can tell. A copy of a record handed out shares its properties with the one held, and is made only when
  somebody changes them (`schema::Properties`). A reading that goes over every record once, as `export_graph` does,
  does not say so.
- **What is held is carried from commit to commit** (the same day). An open design has one place for it, which all its
  views share. A commit puts a copy of the records and links it wrote there, and they are put on what is held when a view
  of that commit is first asked for anything. The lists are kept in short runs and the maps in parts, which the commits
  share, so a commit copies only the runs it changed; and a design in use is read from end to end once, and not after
  every write. The design as of the last three commits asked for is kept, for a call that began before a write. A test makes
  300 commits of every kind of write and asks each view everything both ways, from what is held and from the store.
  What is held is let go when more than 1,024 records and links have been written since a reading of the whole design
  last asked for it, when another design needs the room, and when the design is closed.
- **How much is held:** at most 256 MiB for all the designs open in the process together, as `held.rs` counts it
  (2026-12-24; for a day it was 96 MiB for each). When what they hold takes more, the design least recently asked is let
  go of first, and answers from the store, the same, until a reading of the whole of it asks again. A design a call is
  reading keeps its place, since letting go of it would free nothing. Where the others are being read and what is left is too
  little, a design's links alone are held, and where they do not fit either, nothing. What a design takes is remembered, its
  links and the whole of it, so nothing is read or let go of for what will not fit, and more is read as soon as it does. A
  design being read has the room it is known to take, so two are not begun where one fits. Links go before
  records, since they take less and to do without them costs a reading more: the records still being read of another
  design give way to them, and the last eighth of the room is kept for links. Each piece held carries its own weight and
  takes it off the count when it is freed: a piece two commits share is counted once, one that was written over or
  deleted no more, and the writes kept for the next reading are counted with the rest.
- **Disk:** a link is three keys and one value; a record is one key and one value, plus one `id_types` key and one
  `index` key per indexed property; a commit adds one list to `changes` until it is confirmed.
- **Set by measurement:** the key layout (G1), the list limits (G7), and how long a batch is waited for, which is
  `callpath`'s to give.

## 7. What comes from reflow2 0.105.0

| File | What happens to it |
|---|---|
| `graph.rs`, the storage half | kept in meaning, rewritten for views and batches: the write path's order (type, widening a whole number, the schema check, record-naming properties, then the kind's rules), the link path's order (type known first, then both ends, then the rest), and deleting a record with its links. Its helpers for particular kinds go to `kinds`; opening goes to `tools` (the module table) |
| `graph.rs`, the near-alike numbers and derived memo | not here: derived results are `views`' (interface 5) |
| `graph_read.rs` | the read counter, kept as interface 3 describes it |
| `foundation/store/engine/stamps.rs` | the clock and the time format kept; the seal and its key not carried (decided 2026-12-02); stamps moved out of the property map (G2) |
| `foundation/store/keys.rs` | not kept: the layout is section 3's (G1) |
| `twins.rs` | keeping a paired link in step on every ordinary write, and refusing a direct write that would put the copy out of step, kept. The repair at open is not carried; the one-time repair of old data goes to `exchange` |
| `identity.rs` | the design's id and name kept, in `meta` instead of a file beside the store (interface 3, section 6). Finding a store on disk goes to `host`; whether a seat is live goes to `kinds` |
| `provenance.rs` | its rule kept and widened: a design written under a schema version not known, newer or not, is refused (G4). The version is kept in `meta`, not in a file beside the store |
| `sanitize.rs` | kept unchanged, offered beside the batch |
| `bulk.rs` | kept in meaning: `create_nodes` and `create_edges` put each item through one batch, name every failure, and go back to a mark taken before the first item if any failed |
| `node_content_hash` | kept unchanged (G8) |

Not carried from `graph.rs` because no kept tool needs them: writing under a second schema for a while, and the
open-time timings and repairs (interface 3, rule 10).

## 8. Tests

What interfaces 3, 4 and 5 say their checks show is tested where the code is, in the repository of shared modules,
on record types made up for it, on the stand-in store and on RocksDB. flo2-core builds with the commit those tests
passed on.

Here (`tests/a_design_is_kept.rs`), on the record types of a design: each refusal's whole message against reflow2's; a
version not known refused, newer or not, in words that say what to do; the two later times kept, and refused as
properties; a whole number read as a number; and the content hash of a sample of records against reflow2's. What reflow2
0.105.0 answers to the same writes and reads is held by the comparisons of `tools` and `host`.

## 9. Changes this asks of interface documents

1. **Interface 3, section 4: two rules reflow2 keeps on every write are not written there.** A property the schema
   declares as naming a record must name a record the design holds, and a link the schema says may not join a
   record to itself is refused when both ends are one record. Made: rule 13, with the words "an import batch keeps
   what it is given and names it in the report", as reflow2's restore does; "names no record" and "a link to
   itself" added to section 5's failures.
2. **Interface 3, section 3: two asks are used and not listed.** "A record's content hash" (G8), on a view and a
   batch; and "the records this batch named" (G3), on a batch, which interface 4 says `callpath` hands to the
   credit. Made: both rows added.
3. **Interface 3, section 7: the layout of keys** is settled by G1, and listed as decided.
4. **Interface 5, section 8: the size limit and the number of lists kept** are settled by G7, and listed as
   decided with G6.

None changes what an interface already promised; each adds or settles. All four were made on the owner's word
of 2026-12-05.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **G1:** a link's properties written once, and keys looked up by an id beginning with an 8-byte hash of it.
2. **G2:** a record's stamps at the front of its value, outside the property map.
3. **G3:** the writer credited with every record a write named, changed or not, as reflow2 does.
4. **G4:** a design written by a newer schema refused at open, as reflow2 does. Ruled again on 2026-12-17: every
   version not known refused, and a design's version changed only on its owner's word.
5. **G5:** the current view swapped under a standard-library lock held only to copy a pointer.
6. **G6:** `graph` starts no thread; a follow-behind consumer is told and takes the list in on its own time.
7. **G7:** 10,000 entries and 1,000 unconfirmed lists as the starting limits.
8. **G8:** the content hash kept in `graph`, unchanged from reflow2.
9. **Section 9:** the four changes to interfaces 3 and 5, made.
