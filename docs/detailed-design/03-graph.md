# Detailed design 3: `graph`

**Status: agreed by the owner on 2026-12-05** ("I agree with the eight choices and the four interface changes",
to every recommendation of section 4 and the changes of section 9). It is the third of the thirteen detailed designs
([the order](README.md)). It says how `graph` keeps [interface 3 (read view and write batch)](../interfaces/03-read-view-and-write-batch.md),
[interface 4 (a kind's rules)](../interfaces/04-a-kinds-rules.md) and
[interface 5 (list of changes)](../interfaces/05-list-of-changes.md), on top of `store` and `schema` as their
detailed designs were agreed ([1](01-store.md), [2](02-schema.md)).

**Built:** `graph` holds code, since build 1 of 8.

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

One crate, `graph`, with one optional part, built for tests only: the stand-in reader and, since 2026-12-23, the
stand-in design and its batch (`stand_in.rs`, `stand_in/design.rs` and `stand_in/batch.rs`, behind the `stand-in`
feature; added 2026-12-16).

| File | Holds |
|---|---|
| `lib.rs` | the public types below |
| `layout.rs` | the key spaces, and how a record, a link, an index entry and a list of changes become keys and values (choice G1) |
| `open.rs` | an open design: opening, the design's identity, the schema version check (choice G4), the current view |
| `view.rs` | a read view: every read ask of interface 3, the read counter, the stop signal |
| `beside.rs` | what a call puts beside a view or a batch, for a module that reads through it: a value `graph` neither looks at nor keeps (interface 3, section 3; added 2026-12-25) |
| `held.rs` | the records and links of a design held in memory, decoded, for a view told that nearly all of them will be asked for, and carried to the view of the next commit; and the one room all open designs share for it (section 6; added 2026-12-23) |
| `batch.rs` | a write batch: the writes made so far, marks, reading through the batch, commit and discard |
| `writer.rs` | the write asks a kind makes of a batch, and what takes a kind's rules, as traits (interfaces 3 and 4; added 2026-12-23) |
| `rules.rs` | where a kind's rules are registered, and the points at which they run (interface 4); running them, the same function for a batch and for its stand-in (2026-12-23) |
| `checks.rs` | the checks every ordinary write passes that belong to no kind: the schema check, a record-naming property, a link's ends, a link to itself, a paired link (section 3) |
| `runs.rs` | the runs marked in `meta` and the count of records each type's commits made, as a view reads them (added 2026-12-18; interface 3, rule 14) |
| `stamps.rs` | the times written on a record, and which kind of batch wrote them (choice G2); since 2026-12-17 the two newer times too, and the one function that gives a time later than every one before it |
| `changes.rs` | building the list of changes, keeping it, and telling the consumers (interface 5); and what each consumer asks of the open design and of a view, as three traits (since 2026-12-23) |
| `clean.rs` | the cleaning of hidden instructions out of incoming text, offered with the batch |
| `hash.rs` | a record's content hash (choice G8), and the 8-byte hash of an id (choice G1) |
| `stand_in.rs` | with the `stand-in` feature only: a design held in memory that answers the read asks with no store, for the tests of a module that reads through the trait (section 3, "Reading"; added 2026-12-16) |
| `stand_in/batch.rs` | with the same feature only: the write batch of the stand-in design, for the tests of `kinds` and, for an import, of `exchange` (section 3, "The write asks, and the stand-in batch"; added 2026-12-23, the import on 2026-12-26) |
| `stand_in/design.rs` | with the same feature only: a design held in memory that commits and tells its consumers, for the tests of `views` and `search` (section 3, "The consumers' traits, and the stand-in design"; added 2026-12-23) |

The public types:

| Type | What it is |
|---|---|
| `Design` | an open design. Holds the store (behind `store`'s trait for an open store, since 2026-12-16), the schema, the registered rules, the consumers and the current view. For the checks it also says its last commit number and how many batches have been opened on it (added with build 4's checks, 2026-12-12) |
| `View` | the design as of one commit number, with every in-step consumer's state attached. Can go to any thread |
| `Batch` | the one write batch of a design, ordinary or import, with the writer's facts |
| `Record`, `Link` | a record (type, id, properties) and a link (type, both ends, properties) |
| `Stamps` | when a record was created and last changed, and whether by an ordinary batch or an import; since 2026-12-17 also when its words last changed and when it last answered |
| `Mark` | a point in a batch to go back to |
| `Receipt` | what a commit answers: the commit number, the list of changes, the undeclared properties met |
| `ChangeList` | one commit's list of changes (interface 5) |
| `RuleSet` | the registered rules, fixed once the design is put together; for the checks, how many times each has run, and the list of them with each one's point and type |
| `WriterFacts` | the three facts about the writer, kept with the batch and never read by `graph` |
| `GraphError` | the failures of section 5 |

```mermaid
flowchart TB
  above["kinds, views, search, checks, exchange, hub, tools, callpath"]
  subgraph gr["graph"]
    open["open.rs: Design, identity, current view"]
    view["view.rs: reads, counter, stop signal"]
    batch["batch.rs: writes so far, marks, commit"]
    rules["rules.rs: registered rules"]
    chk["checks.rs: schema, ends, paired links"]
    chg["changes.rs: list of changes, consumers"]
    lay["layout.rs: keys and values"]
  end
  sch["schema"]
  st["store"]
  above --> open
  above --> view
  above --> batch
  batch --> chk
  batch --> rules
  batch --> chg
  chk --> sch
  view --> lay
  batch --> lay
  chg --> lay
  lay --> st
```

## 3. How each ask is carried out

### The key spaces (choice G1)

`graph` names eight key spaces when it opens the store, and says how each is read (`store`'s choice C5). Every
key that is looked up by a record's id begins with an **8-byte hash of the id**, so that RocksDB's bloom filters
and prefix settings work on it (an id's own length varies). The id itself follows the hash in full, so two ids
with the same hash are still two keys. A type's code is `schema`'s 8-byte code (choice S3); reading a key back,
the code's type is asked of `schema` too (interface 2, "the type of a code"), where `graph` kept a table of its own
for the whole program until 2026-12-15.

| Key space | Key | Value | Read |
|---|---|---|---|
| `meta` | a fixed name | the design's id and name; the schema version it is written under (choice G4); each follow-behind consumer's confirmed commit number; the newest words or answer time any record was given (since 2026-12-17; absent in a design stored before, and read as none); how many records of each type the commits made, and the last run of each name marked (since 2026-12-18, interface 3, rule 14; absent in a design stored before, and read as none) | by whole key |
| `records` | type code, id | the record's stamps and its properties (choice G2) | by fixed-length prefix (one type), and by whole key |
| `id_types` | id hash, id, type code | nothing | by fixed-length prefix |
| `links` | link type code, from id, a zero byte, to id | the link's properties | by fixed-length prefix (one link type), and by whole key |
| `links_out` | from id hash, from id, a zero byte, link type code, to id | nothing | by fixed-length prefix |
| `links_in` | to id hash, to id, a zero byte, link type code, from id | nothing | by fixed-length prefix |
| `index` | type code, property name, a zero byte, the value written so that order is kept, id | nothing | in key order |
| `changes` | commit number, 8 bytes, high byte first | the list of changes | in key order |

A link's properties are written once. "The links out of a record" scans `links_out` under the record's id, or
under the id and a link type when one is given (the type is narrowed by the key, as interface 3 asks), and reads
the properties from `links` with one "get many".

### Opening a design

`tools` asks for it when it puts a design together; `host` gives the place. `tools` also hands in the schema
(added 2026-12-15): `Design::open`, `Design::in_memory` and `Design::from_store` each take it first, as a reference
that lives as long as the program, because `graph` hands type names back to its callers without copying them. The
design keeps it beside the id hash in its key layout (`layout.rs`), which every view and batch already carries, so
a type's code, a code's type, the indexed and full-text properties, the paired links and the schema's version are
all read from the design. No function of `graph` calls `the_schema()`; a check reads `graph`'s source and fails
when one does (`crates/host/tests/graph_is_handed_its_schema.rs`).

1. Open the store with the eight key spaces. In the program `host` opens it and `tools` hands it in
   (`Design::from_store`; interfaces 1 and 7): `host` may not use `graph`, so `tools` hands it the key spaces'
   names through `callpath`. `Design::open`, which takes a place and opens the store itself, is kept for the tests
   of `graph` and of the modules just above it (settled 2026-12-15).
2. Read `meta` by one key. A new store has its identity written in a first commit of its own, so it answers
   "the design's identity" from the start. (Added on 2026-12-05, with [detailed design 13](13-host.md), choice
   R2: the id and the name are the ones `host` hands with "put a design together" for a store it has just made.)
   A store written under a schema version this program does not know is refused (choice G4).
3. Take a view of the last commit. It is the current view, with no consumer state attached yet.

**A design's schema version** (the owner's decision of 2026-12-17; built on 2026-12-22, build 8, step 6). `meta` holds
the version the design is written under: the program's newest when the design was made, and that one from then on. A
commit leaves it; until 2026-12-22 the next commit raised it to the program's. The versions a program knows are listed
in `schema` ([detailed design 2](02-schema.md), section 3, "The versions of the schema", which also says what the
first new version has to decide, the way an owner moves a design among it). A design under any other, newer or not, is
refused at opening:

> this design is written under schema version 2, and this program knows schema version 1. Read under a version it was
> not written under, it could show less than is there, so it was not opened, and nothing in it was changed. Open it
> with a newer flo2-core, one that knows schema version 2.

For a version that is not newer than every one the program knows, the last sentence is "Open it with the program that
wrote it, or with a flo2-core that knows schema version 0."

**A refused design is left as it was, every file of it.** RocksDB changes a store's files when it opens it for
writing (a new log, manifest and options file), before the first key can be read. So `host`, before it opens a store
for writing, asks through `callpath` and `tools` whether the design there is under a version the program knows
(`Design::look_first`): the store is opened for reading only, with `meta` alone, and one key read. Only a version not
known is refused there. A place with no store, a store another process holds and one that does not read are left to the
open itself, which answers them in its own words, and `Design::from_store` checks the version again. The look took 7 ms
beside 37 ms for the open (the medians of 30 of each on a new design, on the test machine while it was busy, on
2026-12-22).

Two keys read in all, with `store`'s own two, and the look's one. Nothing is scanned (interface 3, rule 10). A
design is not usable until `kinds` has registered its rules and `views` and `search` have registered as consumers;
`tools` does both, then seals the rule set (interface 4, rule 1).

**How the store is held (added 2026-12-16).** An open design holds its store as `Arc<dyn store::OpenStore>`, and a
view holds its store view as `Arc<dyn store::StoreView>`: the two traits `store` writes (detailed design 1,
section 3). Every read and every commit of `graph` goes through them, at the cost of one indirect call for each
ask of the store. Before, `graph` held `store::Store` and `store::View` by type, and nothing else could stand in
their place. They are trait objects and not a type argument on `Design` and `View`, because a type argument would
have to be written by every module above `graph`.

- `Design::from_store` takes anything that answers `OpenStore` (widened from `store::Store` alone): `store::Store`
  from `tools` in the program, and `store`'s stand-in in the tests of `graph`, whose read or commit a test makes
  fail (`crates/graph/tests/a_store_that_fails.rs`). `graph` turns on `store`'s `stand-in` feature under its
  `[dev-dependencies]` and nowhere else.
- `store::Store` is named in two places: `Design::open` opens one at a place, and `Design::into_store` hands one
  back. To hand it back, `graph` asks whether the store behind the trait is `store::Store` (the trait is `Any`)
  and takes it out. A design opened on another form of a store is handed back itself: it has no `store::Store`.
- The private trait `Source` (`view.rs`), from which the logical reads are made, is answered by
  `dyn store::StoreView` where it was answered by `store::View`.

### Reading

Every read ask of interface 3 is a few gets or one prefix scan, from the view's store view (held as `store`'s
trait for a view since 2026-12-16; "Opening a design" above):

| Ask | Done as |
|---|---|
| One record | one get in `records` |
| One record, type not known | a scan of `id_types` under the id's hash and the id; then one get in `records`, or the list of types when there are several |
| The records of one type | a scan of `records` under the type code, as a stream |
| How many records | `store`'s count under the type code, or over `records`; no value is read |
| Links out of or into a record | a scan of `links_out` or `links_in`, then "get many" in `links` |
| One link | one get in `links` |
| Every link of one type | a scan of `links` under the link type code |
| Records by an indexed property | a scan of `index` under type, property and value, then "get many" in `records` |
| A record's stamps | one get in `records`; the stamps are at the front of the value |
| The full-text properties of a type | handed on from `schema` |
| A derived result | read from the state attached to the view (interface 5) |

The read counter counts each ask by kind. The stop signal is a flag shared with every stream of the view; a
stream checks it on each pull. A batch can be given one too (`Batch::set_stop`, since 2026-12-20): its streams and
those of the view it writes over then check it the same way, which is how `callpath` stops a served write
(interface 9, rule 7).

**The read asks as a trait, and the stand-in (added 2026-12-16).** The asks above are the trait `Reader`, which a
view and a batch answer. Whether the stop signal is raised is one of them: a view answers its signal, and anything
that has none answers "no", which is the trait's own answer; a batch answers the signal put around it, and "no"
when none was. A reader can be printed (`Debug`), so a
type that holds `&dyn Reader` can be. `stand_in.rs` is built only with the `stand-in` feature, which a module turns
on under its `[dev-dependencies]`: `StandInReader` holds records, links and stamps in two sorted maps and answers
every ask from them, with a read counter, a stop signal, and a list of the reads it was told to fail. It uses no
store, no key layout and no schema. Interface 3, section 3, says what it does not do. It also holds the names of
each type's full-text properties it was given (`with_fulltext`, added 2026-12-16 for the tests of `search`, whose
index is filled from them). The ask answers names that live as long as the program, as the schema's do, so the
names given are kept until the test program ends; a type given none answers none, and the full-text mark stays
empty.

**The write asks, and the stand-in batch (added 2026-12-23, on the owner's word).** The asks a kind makes of a batch are the
trait `Writer` (`writer.rs`), which `Batch` answers by its own functions of the same names, and `kinds` takes it as
`&mut dyn Writer`. `RunsRules` is its fellow for registering a rule. A batch passed where the trait is asked for is taken as
one, so no caller of `kinds` changed. *One stand-in and not two.* The stand-in design had a commit handed the whole design as it
is to stand; its batch (`stand_in/batch.rs`) is a second way to write into the same design, and both end in one commit
that works the list of changes out from what differs. A stand-in writer of its own beside the design would have had to say
again what a commit is, and a rule, a kept result and an index would each have been tested on another design than the
write. What the batch shares with the real one is `graph`'s own functions, so they cannot drift: the checks of `checks.rs`
(which read through a small trait, `Held`, since then), the running of rules (`rules.rs`), the times (`stamps.rs`), the
schema's checks and the layout's order of links. What it says again is the order of those steps, a paired link's keeping,
and the undo, and `tests/the_stand_in_batch.rs` holds those to the real batch.

**An import's asks, and the stand-in's import batch (added 2026-12-26).** What `exchange` asks of the batch beyond a
kind's asks is the trait `ImportWriter`, which `Batch` answers by its own functions. It is kept out of `Writer` because
no kind may ask it. `StandInDesign::import_batch` opens the stand-in's: the same type as its ordinary batch with the
import's switch on, as `Batch` is one type for both, and the same steps as above with the faults listed, the report, the
times a file brings (by `stamps_for_import`, `graph`'s own) and the design's id. The id of a stand-in design is written
with the commit, which commits for that alone too, as the real one does.

**The consumers' traits, and the stand-in design (added 2026-12-23).** What a consumer of the lists of changes asks is
written in `changes.rs` as three traits beside `InStepConsumer`, each holding one asker's asks: `TellsInStep`
(register, asked by `views`), `TellsFollowers` (the design's id, register, the newest view, confirm, asked by `search`)
and `CommitView`, which is `Reader` with the two asks a view answers and a batch does not (attach a consumer's state,
the lists after a commit number). `Design` answers the first two and `View` the third, each by calling the function of
the same name; `InStepConsumer::move_forward` is handed the two views as `&dyn Reader`. They stand in `graph` because
their stand-in does, and Rust lets a type answer a trait only in the crate that holds the one or the other: written in
`views` and `search`, each would have to name `graph`'s real design and its stand-in in its own source.

`StandInDesign` (`stand_in/design.rs`) answers the first two. It holds its current view, a `StandInReader`, whose
content is shared and copied only when it is changed, so a view held across a commit costs nothing. A commit is handed
what the design is to hold; the list is what differs between the two contents, deleted links before deleted records.
The rest is a commit's steps 3 to 7 below, with the same functions where there are any: the list handed on by
`Changes::handed_on`, a state attached to a place made for each consumer at the seal. The lists, the failures a test
asked for and the count of asks are shared by every view of the design. Interface 5, section 5, says what it does not
do.

A view learns, at its first read of each key space, whether its store view holds any key there (one key read at
most, once), and answers every later read of a space that holds nothing without asking the store; a batch over the
view shares what it learned. A new design, above all one a first import fills, so reads almost nothing from the
store. (Added on 2026-12-06, with the cause of the import found slower than reflow2's: each read of the empty
design looked at the store and found nothing.) The look is made by one reader at a time (2026-12-16): two
threads read the view a commit leaves at the same moment, the text index's follower and the call path's stage
that reads the increment after a write, and each could find a space not yet looked at and look, so a key was read
once or twice as the threads happened to run. A second reader now waits for what the first finds; a read of a
space already looked at takes no lock.

### A write batch

Asking for a batch takes the design's one writer lock, waiting up to the time given, else "busy". The batch holds
a view of the last commit and, over it, **the writes made so far**: for each key that has been written, its new
value or "deleted". A read through the batch looks there first and then in the view, so a batch reads its own
writes (interface 3, rule 2). A mark is the length of the batch's list of undo steps; going back to a mark plays
the steps after it backwards.

**Putting or changing a record in an ordinary batch** goes through these steps, in order. The first to refuse
stops the write, and the batch is as it was before it:

1. The type must be known.
2. A caller's property under a stamp name is refused (interface 3, rule 9).
3. Where the schema declares a property a number and the caller gave a whole number that a number holds exactly,
   it is widened to a number, as reflow2 does.
4. The schema's check of the record (interface 2): defaults filled in, every refusal listed; the first is
   returned.
5. A property the schema declares as naming a record must name one this design holds, read through the batch
   (section 9, first change).
6. The "before a record is put" rules registered for this type, in order (interface 4).
7. The write: the record's value with its stamps (section "Stamps", below), its `id_types` key on first write,
   its `index` entries changed where an indexed value moved. The record's words time is worked out here too
   (below, "When a record's words last changed, and when it last answered").
8. Its paired links are put or deleted to match its paired properties (interface 3, rule 8).
9. The "after a write" rules registered for this type. What they write passes steps 1 to 8 and starts no "after"
   rule of its own (interface 4, rule 5).

A change names a record that must exist: one that does not is refused as "does not exist", in reflow2's words
for its unset ask ("Node not found: T id"). A change never creates a record. reflow2's `upsert_node` merged or
created; that write is `kinds`' (detailed design 6, `common/fields.rs`), built on a read and a put in one batch,
so each ask of `graph` means one thing (decided 2026-12-08).

**Putting a link in an ordinary batch:** the link type must be known; both ends must exist under the record types
the caller names (read through the batch), and one that does not is refused in reflow2's words, "Node not found:
T id", a type the schema does not declare included, as reflow2 refuses it (2026-12-11); the schema's check of the link with both end types; a property naming a record must name one the design
holds; a link the schema says may not join a record to itself is refused when both ends are one record; a link
that is the paired copy of a property is refused where it disagrees with the property, and goes on where it agrees
(interface 3, rule 8, as reworded on 2026-12-06); then the "before a link is put" rules, handed both end records,
which are read only when a rule of that point covers the link type; then the three keys; then the "after" rules.
An imported link's ends are each looked up once, and the type found is handed on to the end check. (The last two
added on 2026-12-06: an import paid four end lookups and two end-record reads for every link, for rules that ran
on almost none of them.)

Each end of a link is put with its record type, as reflow2's core `create_edge` takes it. `graph` never works
out the type of an end a caller names: an id may be held by records of several types (choice G1), and taking the
first by name could check the link against a type the caller did not mean. A stored link is keyed by its two ids
alone, in reflow2 and here, so the type is used for the checks only. A caller that has only an id works its type
out with `kinds`' `common/resolve.rs` before asking. An imported link's end types are handed in by `exchange`, found
as reflow2's import finds them (detailed design 8). A paired copy's named end keeps reflow2's way: the sibling
property that names its type, else the first type holding the id (decided 2026-12-08).

**Deleting a record** runs the "before a record is deleted" rules, then deletes each of its links out and in, its
`index` entries, its `id_types` key and its record key. A link deleted with its record does not go through "before a
link is deleted": the record's own rules guard it, as reflow2 guards it (owner's word of 2026-12-11; a plan kept on a
schedule link is guarded by the rule `kinds` registers for each type such a link joins). Finding its
links is two prefix scans under its own id, so the cost follows the record's own links and not the design's size.

**An import batch** is the same with steps 6 and 9 and the link rules left out, the stamps it is given kept, and
every schema fault listed instead of the first one returned (interface 3, rule 6). (Later the same day, with
[detailed design 8](08-exchange.md), choice X2, the owner agreed that steps 6 and 9 and the link rules run, in an import
batch, only the rules registered to run on an import too: the four reflow2 runs on its import.) Only `exchange` asks for
one: the function that opens it is marked for `exchange` alone, and the step-4 check reads the crates' sources for
any other caller (interface 3, section 8). An import puts records of its own beside the file's since 2026-12-23, the
snapshots of what it replaced and the epoch they are pinned to: a new record put by the ordinary put is stamped as any
write stamps one, and is marked written, not imported.

**The records a batch named.** Every put, change or delete of a record adds its type and id to a list kept with
the batch, whether or not anything changed (choice G3). `callpath` asks for it to credit the writer before the
commit (interface 4, section 4).

### Stamps (choice G2)

A record's value starts with its stamps: when it was created, when it last changed, and whether those were
written by an ordinary batch or came with an import. The properties follow, as one MessagePack map with its names
sorted (`schema`'s choice S4). The clock is reflow2's: UTC text to the microsecond, and a test can set it.

An ordinary write that changes no property keeps the stamps it had and makes no entry in the list of changes. One
that changes something keeps the created time and writes a new changed time; a new record gets both. An import keeps
the times it brings and marks them as imported. An ordinary write that changes an imported record drops the imported
created time, as reflow2 0.105.0 does: an imported time is never turned into one this store vouches for, so the
record then reads as written here, with a changed time and no created time (settled 2026-12-15). There is no seal
(decided 2026-12-02).

### When a record's words last changed, and when it last answered

Added on 2026-12-17, as the first part of step 1 of the increment "a change leaves something owed" (interface 3,
rule 9). The increment's reading compares two times: an item is owed while the time it last answered is absent or
not later than the time its source's words last changed. This step keeps the two times; the reading is `checks`',
built with the second part of the step ([detailed design 7](07-checks.md), "What stands unanswered behind a
source").

**Where they are kept.** In the record's value, where the two older times are. The first byte of the value is a
set of flags; it held three (the times came with an import; a creation time follows; a change time follows) and
now holds two more (a words time follows; an answer time follows). Each time present is written as its length in
two bytes and its text, in the order created, changed, words, answered, and the properties follow. A value written
before this step holds neither new bit and is read as it was; a record with neither time is written byte for byte
as before. A time is 27 characters, so each of the two costs 29 bytes in a record that holds it (asserted by a
test of `stamps.rs`): a record that holds its words time is 29 bytes longer than before, and one that has also
answered 58. Every record written here from now on holds its words time. They are outside the property map, so
they are in no property a read shows, in no index entry and outside the content hash (choice G8), as the older
two are.

**When the words time is written.** In step 7 of a put or a change. The words are the values of the type's
full-text properties, which the design's schema names (`fulltext_properties`): `graph` reads the list it was
handed and names no property. A new record gets the time. A record that exists gets a new one when the write
leaves any full-text property with a value other than the one stored, an added or a removed one included; the
stored record is already read for the write, so the comparison reads nothing more. Values are compared, not
histories: a wording that returns to an earlier one changed again, and the time moves. A write that changes only
other properties keeps the time, and a write that changes nothing keeps every stamp, as before. A link holds no
stamp, so putting or deleting a link moves no time of either end.

**Marking an answer.** `Batch::mark_answered` reads the record's value through the batch, sets the answer time and
writes the value back. It adds the record to none of the batch's lists: not to the records the list of changes is
built from, not to the records named for the writer's credit; and no rule runs. It writes on every ask. A mark is
undone by going back to a batch mark, as any write is.

**A commit whose list of changes is empty.** A batch that only marks answers changes a stored value and no
property. It is committed, under a new commit number, because the time has to be stored and has to be in the
next view; and its list of changes holds no entry, because the list says which properties and links changed
and none did. Such a commit is not new: a batch that sets a design's name makes one. Now three everyday writes
make one when they find everything else as it stood: a run recorded with the values the check holds, a checksum
accepted again, and a recording pass of `reconcile_verification` made twice
([detailed design 6](06-kinds.md), "Marking a file or a check as having answered"). Each committed nothing
before. Every consumer of a list takes an empty one as it takes any other. `views` finds nothing to move, so the
counts, the withdrawn questions, the network, the centrality measure and the chained ids stay as they were, with
no read. `search` is told a list is ready and finds no record to write again.

**The result `views` keeps for one commit is let go of by such a commit, on purpose.** `views` holds one slot of
results worked out from a single view, and empties it at every commit ([detailed design 4](04-views.md)); it
does so here too, though no property changed. Keeping the slot across a commit with an empty list was weighed
and left: the reading of what stands unanswered behind each source ([detailed design 7](07-checks.md)), which
is kept in that slot, reads the answer times, so a result kept from before an answer would say that something
is still unanswered after it was answered. What it costs
is that the first report asked after such a commit is worked out again, as it is after any write.

**Neither time goes back.** `meta` holds the newest words or answer time any record of the design was given
(`newest_time`, absent until the first). A batch gives each such time as the later of the clock and one
microsecond past the newest held, in `meta` or earlier in the batch, and the commit writes the batch's newest into
`meta` in the same store batch as the records. A batch that is discarded writes nothing, so the next begins from
`meta` again. The comparison is of text, which orders as time because the format is fixed in width; a clock a
test set to text of another form is taken as it reads, the later of the two as text. The two older times are
written from the clock alone, as reflow2 writes them, and go back when the clock does. The lock a batch holds is
the design's one writer, so no two batches give times at once.

**An import.** `ImportedTimes` carries the two times beside the older two. Each is believed only when it reads as a
time `graph` writes; the design's newest is raised to each one believed. A words time that does not read as one is
replaced by a new time, and an answer time that does not is dropped: both err towards "owed". An import that
changes the words of a record the design holds is a change of words made now: the record gets a new words time
whatever the file states, so an item the design holds that answered the earlier words reads owed. A file that
brings neither time leaves a record the design holds with the times it had, and leaves a new record with none.

**What a record with no words time means.** It was stored before 2026-12-17 or imported from a file that did not
carry the time, and its words have not changed since. The reading takes a source with no words time as having
nothing unanswered behind it ([detailed design 7](07-checks.md)); `graph` only says which it is.

### Commit

1. If the batch wrote nothing, nothing is committed; the receipt carries the current commit number. A batch told
   that a run ran is not one that wrote nothing: it commits, with an empty list (added 2026-12-18).
2. The list of changes is built from the batch's writes (interface 5, section 2): one entry per record or link,
   unchanged writes left out, a record created and deleted in the batch left out, a deleted record's links listed
   before it.
3. One `store` batch: every key written whose value differs from the view's (the view's values of each key
   space's written keys read at once), the list of changes under the next commit number in `changes`, and for a
   new design its identity in `meta`. `store` commits it and answers the commit number. (Added on 2026-12-05,
   with [detailed design 11](11-tools.md), choice L6: a batch may also set the design's name, which this step
   writes into `meta` beside the id. Added on 2026-12-17: the newest words or answer time the batch gave, when it
   is later than the one `meta` holds. Added on 2026-12-18: the records the list says were made, added to `meta`'s
   count for their type; for an import batch, every run's mark cleared; and for each run the batch was told ran,
   this commit's number and the count after it, in place of its last mark. The count is read from the list built
   in step 2, so it reads nothing at the store, and `meta` is written once.)
4. Each in-step consumer (`views`) that has a state is called with the list, the view before, the view after and
   its state; it answers its new state (interface 5, section 4). A consumer that fails has its state dropped and
   the failure is reported; the commit stands (interface 5, rule 2).
5. The new view, with the new states, becomes the current view in one swap (choice G5).
6. The writer lock is let go and the receipt is answered.
7. Each follow-behind consumer (`search`) is told that a list is ready (choice G6).

### Lists of changes kept, and replayed

A commit's list is written in the same batch as its records, under the number the commit will have: `store` numbers
each commit one more than the last (its choice C2), and `graph`, holding the one writer lock, is the store's only
committer (settled 2026-12-15). A list stays in `changes` until every follow-behind consumer has confirmed its
commit number in `meta`; the confirmed lists are deleted in a later commit with "delete every key under this prefix"
steps (`store`'s choice C4). A range of commit numbers is one prefix only when it is a whole aligned block of 256^k
numbers, and `store` offers no delete of a range, so the range is cut into the fewest such blocks (settled
2026-12-15). A consumer that asks for the lists after commit number N gets them in order from a scan of `changes`,
or "everything may have changed" when one was dropped. The limits are choice G7.

### Text cleaning and the content hash

**Cleaning:** reflow2's `sanitize.rs`, kept: three kinds of hidden character are removed (Unicode tag characters,
bidirectional overrides, hidden formatting), and what was removed is reported by kind. It is offered beside the
batch as a plain function; `graph` does not call it on a write. `exchange` and `callpath` call it (decided
2026-12-03). `callpath` cleaned what a write sends with it from the start; `exchange` only counted what a document held,
as reflow2 does, until 2026-12-23, and cleans it since (interface 11, section 4, rule 7).

**A record's content hash:** reflow2's function, unchanged: SHA-256 over the properties as JSON in name order,
stamps left out, written `sha256:` and hex (choice G8).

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

Interface 3's failures, with where each comes from:

| Failure | Where |
|---|---|
| Type not known | any ask naming a type `schema` does not know |
| Refused by the schema | step 4 of a write, in reflow2's words |
| Names no record | step 5, or a link's property naming a record, in reflow2's words (section 9) |
| A link to itself where the schema forbids it | putting a link (section 9) |
| Refused by a kind's rule | a "before" rule, passed up unchanged |
| Already exists, or does not exist | a put that said "must be new" or "must exist"; a link whose end is missing |
| A paired link written directly | putting a link that disagrees with its property, or deleting one it still names |
| Busy | asking for a batch |
| Stopped | a pull on a stream after the stop signal |
| Written under a schema version not known | opening (choice G4) |
| A stamp named as a property | a write naming a reserved stamp name as a property (interface 3, rule 9) |
| An id that cannot be a key | a write whose id holds a zero byte (interface 3, rule 12; choice G1's key layout) |
| Not indexed | records by a property that is not indexed, or by a value of a kind the index does not hold |
| An added write refused | what an "after" rule wrote was refused: the first write is undone with it, and the rule is named (interface 4, section 6) |
| No identity, or another design's | opening a store that holds no identity when none is given, or one that holds another design than the one named |
| A rule for a type its point cannot be about | registering a rule (a link rule for a record type, say) |
| A batch of the wrong kind | an import write asked of an ordinary batch |
| Storage failed | any ask; `store`'s message unchanged |

The seven rows from "a stamp named as a property" on were added on 2026-12-15: the asks needed them from build 1
and the table did not name them. Two more failures come from a kind's rules and are in
[interface 4](../interfaces/04-a-kinds-rules.md), section 6: a rule that failed for a reason of its own, and a rule
registered too late.

A failure inside a batch leaves the batch open and as it was before the failed write: the steps it had made are
undone back to a mark taken at the start of that write.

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

The planned checks of interfaces 3, 4 and 5 (each document's last section) run against `graph` with the in-memory
store, and the ones that count reads at the store run against RocksDB as well. Its own tests:

- every key built by `layout.rs` reads back to what built it, for random ids that include zero-free text of any
  length and ids whose hashes collide (forced by a test hash);
- the order of `index` keys follows the order of the values, for whole numbers below and above zero;
- a write that changes nothing makes no entry, keeps the stamps, and still names the record for the credit (G3);
- the same record written with its properties in two different orders stores the same bytes (with `schema`'s S4);
- each refusal of section 5 comes back in reflow2's words, for the cases reflow2's tests already hold;
- an import batch keeps the times it was given and marks them imported;
- the two times of 2026-12-17 (`crates/graph/tests/words_and_answers.rs`, on both stores, with the tests of
  `stamps.rs` and `open.rs`): what interface 3, section 8, lists for rule 9. The test of `open.rs` writes a
  design's `meta` and one record as a program before that day wrote them, opens it, and reads the record with
  neither time and its properties whole; a status-only write then leaves it without a words time and `meta`
  without a newest time, and a change of its words gives both;
- the runs marked (2026-12-18, the tests of `runs.rs`): a batch told a run ran and writing nothing else commits
  with an empty list and is marked at its commit, and a discarded one marks nothing; what was made since a run is
  counted from each commit's list, a record made and deleted in one batch not counted, and a view held from the
  run's commit reads none made since; an import's commit clears every mark;
- an imported link reads at the store one key for each end's type and no end record when no rule asks for them,
  and a batch on a new design reads at most one key of each key space at the store; a view learns once which key
  spaces hold nothing (the cause of the import found slower than reflow2's on 2026-12-06);
- the content hash equals reflow2 0.105.0's for every record of a sample design (G8);
- a view held across a commit that deletes a range of `changes` still reads them (with `store`'s C4 check);
- opening a design written under a schema version not known is refused, newer or not, in the words of section 3, and a
  commit leaves the version as it was (G4; the tests of `open.rs`). Hosted, on a person's own machine and for reading
  only, the refusal leaves every file as it was
  (`crates/host/src/designs.rs`, `a_design_written_under_a_version_not_known_is_refused_with_every_file_as_it_was`);
- on `store`'s stand-in, a store that fails (added 2026-12-16; no real store fails when a test wants it to): a
  read that fails is "storage failed" in the store's words; a commit that fails leaves the design as it was and
  the writer free; a scan that fails part-way ends the stream with the failure; a read that fails while a batch is
  written fails the write; a design is not opened on a store whose first read or first commit fails; and a design
  on the stand-in reads and writes as one on the real store, and has no `store::Store` to hand back. Since
  2026-12-23 every check in `crates/graph/tests` that runs in memory runs on that stand-in, with no failure asked
  for, so `graph` is tested with nothing real below it but `schema`'s data (`crates/host/tests/tested_alone.rs`);
  what only the real store does is in `the_real_store.rs`, and the checks of interfaces 3 and 5 run on RocksDB too;
- with the `stand-in` feature: the stand-in reader answers each read ask from what it was given, counts each ask by
  kind, fails the read it was told to fail and no other, and once stopped (before any read, or from the n-th ask)
  ends every stream as "stopped" while one record still answers (added 2026-12-16). A type answers the full-text
  properties it was given, the ones given last, and a type given none answers none (added 2026-12-16);
- with the `stand-in` feature: the stand-in design and the open design are given the same writes and held to tell
  their consumers the same (interface 5, section 9; `crates/graph/tests/the_stand_in_design.rs`, on `store`'s stand-in
  and on RocksDB; added 2026-12-23): 160 random commits, some that change nothing, some with no entry and some that
  delete a record with its links, a consumer that fails, a confirmation, a list over the limit, and a consumer that
  comes too late. A third test holds what only the stand-in does: failing, being mended, and being opened again;
- with the `stand-in` feature: the stand-in batch and the real one, given the same writes, answer and hold the same,
  times and lists of changes among it (interface 3, section 8; `crates/graph/tests/the_stand_in_batch.rs`, on `store`'s
  stand-in and on RocksDB; added 2026-12-23), an import batch among them (added 2026-12-26); given a schema, the
  stand-in reader refuses what a view refuses, in its words, and orders links as it does; one batch at a time, and a
  rule only before the first; and a time given after the stand-in was opened again is later than every one before;
- a link ends at records, and is found from both its ends, after every commit of the generated write sequences
  (designed 2026-12-16, built 2026-12-17). The rule is interface 3's rule 7, and until then it was held case by
  case: a link to a missing end refused, an imported one skipped, a record's links deleted with it. The
  sequences are those of `crates/graph/tests/list_of_changes.rs`, the test that after any sequence of batches
  each derived result equals the one built fresh, which runs on both stores: 8 seeds of 150 batches, of
  records put, changed and deleted, links put and deleted, a property paired with a link, marks gone back to
  and batches thrown away. After each commit one function reads the new view and holds three things. Every
  link the view lists, of every link type the schema names (`links_of_type`), has a record at each end
  (`record_by_id`). Each of those links is among the links out of its first end and among the links into its
  second. And every link out of or into a record the view holds is among the links listed. The sequences
  gained two writes for it: one batch in ten is an import batch, with a requirement, a link from it to
  another and a link from it to an id that neither the batch nor the design holds, which is skipped; and a
  capability put under an id a requirement may hold, and deleted from under it. So the set the test's
  consumer keeps holds a record by its type and its id. The test fails when no sequence skipped an imported
  link, when none deleted a record with links at it, and when no commit left an id held by records of two
  types. As run on 2026-12-17, on each store: 167 imported links skipped, 216 records deleted with links at
  them, and an id found held by records of two types 2,947 times, counted at each commit. It is what the
  reading of which open increments a radius reaches leaned on until 2026-12-16 and no longer leans on
  ([detailed design 7](07-checks.md), "The open increments a change's radius reaches"); it is held here as a
  fact of the store, whoever reads it;
- a record deleted from under an id that a record of another type also holds takes every link at that id
  with it, the links written for the other record among them, and the commit's list names each (added
  2026-12-17, in the same file, on both stores). A link is kept by its type and its two ids and holds no
  word of which type's record an end was written for, as in reflow2 0.105.0, which does the same. It is
  held as what the store does today; nothing about it was changed. The rule above still holds after it: the
  id holds a record, and no link is left at it. What it costs a design is the other record's links, which
  only a design that holds one id under two types can lose.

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
