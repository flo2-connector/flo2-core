# Interface 3: read view and write batch

**Status: proposed on 2026-12-02. Not agreed by the owner yet, except the points in section 7 that the owner
settled on 2026-12-02.** It is one of the interface documents that section 4 of the [module list](../modules.md)
calls for. It says what `graph` offers every module above it.

**Built:** `graph` holds code, since build 1 of 8.

It is built on [reflow2 as found](../reflow2-as-found.md), sections 1, 2, 5 and 8, and on interfaces
[1 (storage)](01-storage.md) and [2 (schema)](02-schema.md).

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `graph` | the records and links of one design, as a read view or a write batch |
| Uses | `views`, `search` | read, to build and to answer |
| Uses | `kinds` | read, and write through a batch |
| Uses | `checks` | read only, through the read asks of section 3 and nothing else of a view, so it runs on anything that answers them (added 2026-12-16) |
| Uses | `reconcile` | read only, through a trait of its own that holds four of the read asks of section 3 (interface 17, section 3; added 2026-12-14) |
| Uses | `exchange` | read for an export; write through an import batch |
| Uses | `hub` | read, and write through a batch |
| Uses | `tools` | hands a view or a batch to the modules that do a tool's work |
| Uses | `callpath` | opens the batch for a call and commits or discards it |

This is rule 2 of the module list made concrete: a tool is handed **a read view or a write batch of one design
and nothing wider**. No key, stored byte or store is offered here.

```mermaid
flowchart TB
  above["views, search, kinds, checks, exchange, hub, tools, callpath"]
  gr["graph"]
  schema["schema"]
  store["store"]
  above -- "ask for a view; ask for a batch; read; write; commit or discard" --> gr
  gr -- "records, links, stamps, a receipt, refusals" --> above
  gr -- "check this write" --> schema
  gr -- "take a view; commit" --> store
```

## 2. The three things handed out

| Thing | What it is | How many at once |
|---|---|---|
| **An open design** | one design whose store is open; the thing a view or a batch is asked of | one per design in a process |
| **A read view** | the design as it stood at one commit number | any number; none makes a writer wait |
| **A write batch** | the design plus the writes made so far in this batch, not yet committed | one per design |

**A record** is: its type, its id, and its properties (a map from a property's name to a value, as interface 2
defines a value). **A link** is: its type, the id of the record it leaves, the id of the record it enters, and
its properties.

## 3. What crosses

### Opening a design

Whoever opens a design hands `graph` the schema the design is read and written by, with the place of its store (or
the store itself, already open) and, for a store just made, the design's id and name. The design keeps that schema
for as long as it is open; a view and a batch read it from the design. `graph` names no schema of its own: it does
not ask `schema` for the one built into the program (added 2026-12-15 on the owner's word; before that `graph` read
the program's schema itself in twenty places, and could be tried with no other). In the program as built, `tools`
hands in the program's one schema when it puts a design together.

**How `graph` holds its store (added 2026-12-16).** `graph` reaches its store through the two traits `store`
writes ([interface 1](01-storage.md), section 3): it holds the open store as one and each view of it as the other,
and makes every read and every commit through them. So the store handed to "open a design on a store already
open" is anything that answers the trait for an open store: `store`'s own store in the program, and in a test of
`graph` also `store`'s stand-in, whose read or commit a test makes fail. This widens that one ask and changes no
other: a caller that hands in `store`'s own store is written as before, and no module above `graph` sees the
traits. `graph` names `store`'s own store in two places only. Opening a design on a place opens one there. Closing
a design hands back the store it was opened on, to close it or open it again; a design opened on another form of a
store has none to hand back and is handed back itself, as it is when another handle or an open batch still holds
it.

### Asked of an open design

| Ask | Given | Answer |
|---|---|---|
| A read view | nothing | a view of the last commit; never waits |
| A write batch | ordinary or import (section 4, rule 6); how long to wait; for an ordinary batch, the writer's facts, which `graph` keeps with the batch and reads none of (interface 4) | a batch, or "busy" when another batch is still open after the wait |
| The design's identity | nothing | its id and name |

### Asked of a read view (and of a write batch, which answers the same asks)

| Ask | Given | Answer |
|---|---|---|
| The commit number | nothing | the number this view is as of. It is `graph`'s own type, made from `store`'s, so that a consumer above `graph` can hold a number and name it when it asks for the lists after it (settled 2026-12-15) |
| One record | its type and id | the record, or "absent" |
| One record, type not known | its id | the record; "absent"; or the list of types, when more than one type holds that id |
| The records of one type | the type | a stream of records |
| How many records | a type, or none for all types | a number; no record is read |
| The links out of a record | its id; optionally a link type | a stream of links; a link type is narrowed by the key, not after the read |
| The links into a record | its id; optionally a link type | the same |
| The far ends of one type's links into a record, at most a number of them | its id, the link type, and the most to answer | the id each link leaves, in order of id, at most that many, and whether there are more. A view reads them from the links' keys alone: it passes over at most one key more than the most asked for, however many such links the record has, and copies no value. A batch answers through the links themselves, which it must, since it reads its own writes. Counted as an ask for the links into a record (added 2026-12-17, for the reading a write's reply makes within its allowance; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11) |
| One link | its type and both ends | the link, or "absent" |
| Every link of one type | the type | a stream of links |
| Records by an indexed property | a type, a property, a value | a stream of records |
| Whether one record's indexed property holds a value | its type and id, the property and the value | yes or no; no where there is no such record. A view reads the one index key that says so: one stored item where it is there and none where it is not, and it is counted as an ask by an indexed property. A batch reads the record, since it reads its own writes (added 2026-12-23, for the same reading as the far ends above: whether a requirement on its path is marked `dropped`) |
| A record's stamps | its type and id | when it was created, when it last changed, and whether those times were written here or came in with an import; and, since 2026-12-17, when its words last changed and when it last answered, each absent when none was recorded (rule 9) |
| A record's content hash | its type and id | reflow2's hash of its properties, stamps left out, or "absent" (added 2026-12-05, detailed design 3, choice G8) |
| The full-text properties of a type | the type | their names (handed on from `schema`, because `search` may not use `schema`) |
| The full-text mark | nothing | the short text that changes whenever any full-text property is added or dropped (handed on from `schema` in the same way; added 2026-12-05, detailed design 5, choice T2) |
| A derived result | which one | what `views` attached to this view (interface 5) |
| Whether it is stopped | nothing | whether a stop signal put around it has been raised; "no" from anything that has none. A write batch answers it from the signal put around the batch (since 2026-12-20, below). It reads nothing (one of the read asks since 2026-12-16; a view was asked it before, as said below) |
| What was put beside it | nothing | what whoever holds it put there for the length of one call (below), or nothing. It reads nothing (added 2026-12-25) |
| Hold the design | nothing | nothing. A reading that is about to ask for nearly every record and link of the design, many of them again and again, says so first; a read view then reads them once and answers from memory, the same records and links in the same order, for as long as it lasts, and the view of the next commit starts from what this one held, unless other open designs needed the room; anything else that answers these asks does nothing (added 2026-12-23, build 8, step 10; [detailed design 3](../detailed-design/03-graph.md), section 6) |

Asked of a read view only, and none of the read asks the trait holds: **the runs marked** (rule 14). Given nothing,
it answers the commit at which each run named last ran, and how many records of each type the design's commits have
made since then; a run never marked answers none. It reads one stored item, the design's `meta` as the view's commit
holds it, and the read counter does not count it (added 2026-12-18).

Two things can be put around a view by whoever holds it, and one beside it (below):

- **A read counter**: it counts each kind of ask. Step 4 uses it to hold a tool to a number of reads, which does
  not change from one machine to the next the way a duration does.
- **A stop signal**: when it is raised, the next pull on any stream of this view ends with "stopped". This is how
  a call that has run past its time is ended without holding anything. The view can also be asked whether its
  signal is raised, which reads nothing: work that reads nothing for a while, such as the centrality measure's
  count of pairs, asks it between steps and ends as "stopped" (added on the owner's word of 2026-12-07).

A stop signal can be put around a write batch too, by whoever holds it (added 2026-12-20, when `callpath` began to
put a served call's signal there; interface 9, rule 7). Once it is raised, the next pull on any stream of the batch,
and of the view the batch writes over, ends with "stopped", and the batch answers that it is stopped. Whether the
batch is then committed is its holder's to say: `callpath` discards it.

**What a call found elsewhere is put beside its view or its batch (added 2026-12-25).** A call may hold something that a
module reading through the view needs, and that no module between them has a use for: what the design's reasoning
rests on in other designs ([interface 8](08-find-a-design-by-its-id.md), section 3). Whoever holds the view or the batch
puts it there, whole, as a value `graph` neither looks at nor keeps, and the module that knows its type asks the reader
for it. A view that has something beside it is a copy: the design's own view of the same commit has nothing, so it is
gone when the call is, and no result kept for a commit can come to hold it.

**The read asks can be handed over alone (added 2026-12-16).** The asks of the table above are one trait in the
code, answered alike by a view and by a batch. A module that only reads may take that trait and no view: `checks`
does (interface 6, section 3), as a kind's read rule always has (interface 4). It then runs on anything that answers
the asks. Whether the stop signal is raised is one of the asks for that reason: a module handed the asks alone has
no view to ask. Whatever answers the asks can also be printed, so that what holds one can be shown in a failure.
`views` and `search` are still handed a view, because each needs more of it than the asks (a state attached to it;
the lists of changes after a commit number; a copy with a stop signal around it), and inside each the work that only
reads takes the trait (added 2026-12-16; interface 14, section 2, and interface 15, section 2).

**A stand-in reader, for tests only (added 2026-12-16).** `graph` ships one more thing that answers the read asks: a
design held in memory, with no store, built only when the build switch `stand-in` is on. A module
turns the switch on for its tests alone, so no program is built with it. It is given its records, its links, a
record's stamps, and the names of a type's full-text properties (the last added 2026-12-16, for the tests of
`search`). It can be told to fail one kind of read, for one type or for every type, with a storage failure in
words the test chooses, and to raise its stop signal before any read or as the n-th ask is made. It counts each ask
by kind as a read counter does, a stream of it ends with "stopped" as a view's does, and a record's content hash is
worked out by `graph`'s own function.

What the stand-in does not do. What it is given is checked against no schema, so it holds designs `graph` would refuse
(a type no schema declares, a link whose ends are missing). It has no clock: a record's stamps are the ones it was
given, and a record given none has no time recorded. Given no schema, an ask for a type it holds nothing of answers
"none" where a view fails on a type the schema does not know; records by a property are found for any property and any
value; it knows only the full-text properties it was given, and its full-text mark is empty; and the links at a record
come in the order of their type's name, where a view orders the types by their stored codes. **Given a schema (added
2026-12-23), it answers each of those as a view does**, the refusals in the same words. It runs a kind's read rules only
as a view of a stand-in design they were registered with. It writes nothing, and its commit number never changes. Made
by itself it is at commit 1, holds no list of changes and has no place for a derived result, so `views` works each one
out again at every ask (interface 14, section 2, has a stand-in of its own). Since 2026-12-23 it is also what a view of
the stand-in design is, and then it has its commit's number, the lists of changes and a place for each in-step
consumer's state ([interface 5](05-list-of-changes.md), section 5, "A stand-in for the open design"). For writing one
content after another, a record or a link can be taken out of it, a record with its links; and a counter or a stop
signal is put around a copy of it as around a view.

### Asked of a write batch only

| Ask | Given | Answer |
|---|---|---|
| Put a record | type, id, properties; one of: must be new, must exist, either | done, with the names of any undeclared properties; or a refusal |
| Change some properties of a record | type, id, the properties to set, the properties to remove | done; or a refusal: "does not exist" when there is no such record. A change never creates a record; a kind that revises or creates does that itself ([detailed design 6](../detailed-design/06-kinds.md), decided 2026-12-08) |
| Delete a record | type, id | done; its links are deleted with it, guarded by the record's own rules and not by each link's (interface 4, section 3; owner's word of 2026-12-11) |
| Put a link | type; both ends, each an id and its record type; properties | done; or a refusal: "does not exist", naming the type, when no record of that type holds an end's id. `graph` never works a type out from an id; the caller says it, as reflow2's core is told it (decided 2026-12-08) |
| Whether a link would be refused as a paired copy | type, both ends' ids; the ends need not exist | the refusal putting it would meet for putting a paired property's copy out of step (rule 8), or none; nothing is written, and an unknown link type is none, left for the put to name (added 2026-12-11, for `create_edges`, which names every such item before it writes any) |
| Delete a link | type, both ends | done; or "absent" |
| Mark a record as having answered | type, id | done: the record's answer time is written, and nothing else of it; or a refusal: "does not exist" when there is no such record. No property changes, so the commit's list of changes holds no entry for it, no record is named for the writer's credit and no rule runs. It is written on every ask, whether or not anything of the record changed (rule 9; added 2026-12-17, for the three kinds' units that say a file or a check answered, interface 13, section 2) |
| Mark a point | nothing | a mark |
| Go back to a mark | a mark | every write since the mark is undone |
| Commit | nothing | a receipt: the new commit number, the list of changes (interface 5), the undeclared properties met |
| Discard | nothing | nothing is written |
| The view the batch writes over | nothing | a read view of the commit the batch was opened on, without any of the batch's writes, so a write tool that first runs a report reads the design as it stood (added 2026-12-13, for `acknowledge_gaps` and `gap_to_prompt`, which run the checks before they write) |
| The records this batch named | nothing | every record a put, change or delete named so far, changed or not, for the writer's credit (added 2026-12-05, detailed design 3, choice G3) |
| Set the design's name | the name | done; written into `meta` with the commit, beside the design's id (added 2026-12-05, [detailed design 11](../detailed-design/11-tools.md), choice L6, for `design_identity` with `label`) |
| Say that a run ran | the run's name | done: the commit marks it in `meta` (rule 14), and commits even when the batch writes nothing else. Going back to a mark of the batch does not take it back; a discarded batch marks nothing (added 2026-12-18) |

A batch that is let go of without a commit is discarded.

**The write asks can be handed over alone (added 2026-12-23, on the owner's word).** The asks a kind makes of a batch are
one trait beside the read asks, `Writer`: put, change and delete a record, put and delete a link, mark a record as having
answered, mark a point and go back to it, the writer's facts, the records named, and what the design held before the
batch's writes. It is a read ask too, since a batch reads its own writes. A module that writes takes it as
`&mut dyn Writer` and names no batch: `kinds` does, and so does every rule (interface 4). Opening a batch, committing it
and letting it go are not in it, since they are its opener's, and neither is what only `exchange` or `tools` asks: an
import's writes, the design's name and id, a run marked, a link's refusal asked ahead of its put.

**What only an import asks is a trait of its own (added 2026-12-26).** `ImportWriter` is `Writer` and four asks more:
put an imported record, put an imported link, set the design's id, and the report of what the batch met. `exchange`
reads a document into a `&mut dyn ImportWriter`, handed what the design held before beside it, and names no batch but in
the one function that opens it. A batch opened for an ordinary write refuses the three that write, as `Batch`'s own
functions do.

**A stand-in batch, for tests only (added 2026-12-23).** The stand-in design (interface 5, section 5) opens one, when it
was given a schema, and there can be one at a time, as of the real design. It answers `Writer` and the read asks, makes
every check of an ordinary write in the order and the words of a real one, by `graph`'s own functions and the schema's,
runs the rules registered with its design by the same functions, keeps a paired property and its link in step, and gives
a record its times from the design's clock by the same functions, the words and the answer time later than every one the
design held. Its commit makes the list of changes in the order first written and tells the design's consumers. It holds
no key and no encoded value, and a read made to fail fails what is asked of it and not the reads its own checks make.
Since 2026-12-26 the stand-in design opens an import batch too, which answers `ImportWriter` and keeps rules 6, 7 and 13
below as the real one does, for the tests of `exchange`. It is one thing with the stand-in design and not a second
stand-in beside it: a kind's write, the commit and the list a consumer is handed are then one path in a test as in the
program.

## 4. Rules that hold

1. **A view answers every ask as of one commit number.** Records, links, stamps and derived results read through
   one view agree with each other. A view is never changed by a later commit.
2. **A batch reads its own writes.** A read asked of a batch sees the committed design plus what the batch has
   written so far. Nothing outside the batch sees those writes before the commit.
3. **A commit is whole or not at all**, and is on disk when the receipt is returned (how firmly on disk is the
   open point in interface 1).
4. **One batch per design at a time.** A second ask for a batch waits, up to the time it was given, then answers
   "busy". Asking for a read view never waits.
5. **Every ordinary write is checked against the schema** (interface 2) and refused if the check refuses it. A
   kind's own rules run at the points interface 4 names. `graph` itself holds no rule about any one kind of
   record.
6. **An import batch is the one exception.** Only the rules registered to run on an import run in it (interface
   4, rule 3; changed 2026-12-05, [detailed design 8](../detailed-design/08-exchange.md), choice X2), and the stamps the import file carries are
   kept instead of new ones (rule 9 says what is kept of the two times added on 2026-12-17). Everything it is
   given is checked against the schema and every fault is listed. It keeps what the schema faults only when
   `exchange` asks it to. The tool `import_graph` does not ask, so one fault refuses the whole import, as in
   reflow2 0.105.0 (interface 11). Only `exchange` opens an import batch. A check in step 4 holds that no other
   module does. A record put in an import batch by an ordinary put, and new to the design, is one the import makes
   itself, such as the snapshot of what it replaced (interface 11, section 4, rule 11): it is written here and now, and
   gets the stamps of any write (2026-12-23).
7. **A link's ends must exist when the link is put** in an ordinary batch (a record put earlier in the same batch
   counts), because the check of a link needs the types at both ends. An import batch skips a link whose end is in
   neither the file nor the design and names it in the report, as reflow2 does; the rest is imported. Rules 6 and
   7 were reworded on 2026-12-02, on the owner's word.
8. **A property that is paired with a link is kept in step by `graph`.** Where the schema says a property and a
   link are two copies of one relation, writing the record writes the link in the same batch. Putting such a link
   directly is refused when it disagrees with the property, and is an ordinary put, writing nothing new, when it
   agrees; deleting it directly is refused while the property still names its far end. That is reflow2 0.105.0's
   rule; the agreeing put was refused here until the owner's word of 2026-12-06.
9. **Stamps are written by `graph`, not by the caller.** A property under a reserved stamp name in a caller's
   write is refused. A write that changes nothing keeps the record's stamps.

   **Two more times are kept beside the two reflow2 keeps (added 2026-12-17; increment "a change leaves something
   owed", step 1).** reflow2 0.105.0 has neither, and the two it has are written exactly as before.
   - *When the record's words last changed* (`server_words_changed_at`). The words are the values of the type's
     full-text properties, the ones `schema` names and `search` reads: `graph` names no property itself. A record
     first written gets the time. A write that changes the value of a full-text property moves it, and so does a
     wording that returns to an earlier one, since the value changed again. A write that changes only a status,
     another property that is not full-text, or a link leaves it alone, and so does a write that changes nothing.
   - *When the record last answered* (`server_answered_at`). It is written when a kind asks ("Mark a record as
     having answered", section 3) and at no other time. What an answer is, and which records answer, is the
     kind's to say (interface 13, section 2).
   - *Neither time goes back within a design.* A write gives either as the later of the clock and one microsecond
     past the newest such time the design holds, and that newest time is kept in `meta` with the commit that wrote
     it. So with the clock set back, or after a file brought a time from a clock that runs ahead, the next time is
     still later than every one before it, in this run of the program and after the design is opened again. The
     time of creation and of the last change follow the clock as they always did.
   - *A record stored before 2026-12-17 has neither*, and reads as it did: the value's first byte holds one bit
     for each time that follows, and a value written before holds neither of the two new bits. A status-only write
     leaves such a record with no words time; the first write that changes its words gives it one.
   - *An import* keeps a words or an answer time the file brings when it reads as a time `graph` writes (UTC, to
     the microsecond, as `format_stamp_time` gives it), and raises the design's newest to it. One that does not
     read so is not believed: the record's words are taken as changed at the import, and it has no answer time. A
     file that brings neither leaves a record the design already held with the ones it had, gives it a new words
     time when the import changed its words, and gives a record new to the design none. So a design brought in
     from reflow2 holds no such time until its words are next changed here. A file carries the two only when its
     export was asked for them by name ([interface 11](11-the-import-and-export-file.md), section 3, rule 4).
   - *Both names are reserved*, as the other three are: a property under either in a caller's write is refused,
     in words of its own, since reflow2's words for the other three speak of a time written when a node is created
     or its content changes. reflow2 0.105.0 would keep such a property as one the schema does not declare; that
     is a row of interface 10's table of differences (section 8).
10. **Opening a design scans nothing** (rule 6 of the module list). The design's identity is read from the store
    itself, by one key. Anything reflow2 repaired by scanning at open is done at import instead.
11. **A stream uses bounded memory** and keeps its view alive until it is let go of.
12. **An id is any text without a zero byte.** That is reflow2's rule, kept so that every existing id imports.
13. **A property that names a record must name one the design holds, and a link may join a record to itself only
    where the schema allows it.** Both are checked on every ordinary write, as reflow2 does; a record put earlier
    in the same batch counts. An import batch keeps what it is given and names it in the report. Added on the
    owner's word of 2026-12-05 (detailed design 3, section 9).
14. **A run is marked in `meta`, with what the design's commits have made.** Each commit counts, by type, the
    records its list of changes says it made, and adds them to a count `meta` keeps. A batch told that a run of some
    name ran commits even when it writes nothing else, its list of changes then empty, and its commit writes in
    `meta` the commit's number beside that name, with the count as it stands after the commit, in place of the run's
    last mark. An import batch's commit clears every mark, since what was run on the design was not run on what the
    import brought; an import that writes nothing changes nothing. A view answers the marks and the count from the
    `meta` of its own commit. `graph` names no run and no type: the caller names both. A design written before holds
    no mark, and counts from its next commit. Added on 2026-12-18, for the loop's reading of whether a carrier back
    from the build is overdue ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11).

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| Type not known | any ask naming a record or link type | the name asked for |
| Refused by the schema | a write in an ordinary batch | the first refusal: type, property, reason, in reflow2's words |
| Refused by a kind's rule | a write in an ordinary batch | the kind's refusal, passed up unchanged (its words are the tool's behaviour) |
| Already exists, or does not exist | a put that said "must be new" or "must exist"; a link whose end is missing | which record |
| A paired link written directly | putting a link that disagrees with its property, or deleting one the property still names | which property rules it |
| Names no record | a write in an ordinary batch whose record-naming property names nothing the design holds | the type, the property and the id named, in reflow2's words |
| A link to itself where the schema forbids it | putting a link in an ordinary batch | the link type |
| Written under a schema version not known, newer or not | opening a design (since 2026-12-22; a newer one before) | the version the design has, and every version the program knows |
| Busy | asking for a batch | how long was waited |
| Stopped | a pull on a stream after the stop signal | nothing |
| Not indexed | records by a property that is not indexed, or by a value of a kind the index does not hold (added 2026-12-15) | the type and the property |
| Storage failed | any ask | the store's message, unchanged |

A failure inside a batch leaves the batch open and unchanged by the failed write. The holder decides whether to go
back to a mark, discard, or go on.

## 6. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered (reflow2 as found) |
|---|---|---|
| One type, `DesignGraph`, holds storage and 69% of the library's functions | `graph` holds records and links only; a kind's rules live in `kinds`, reports in `checks` | section 1; section 5 |
| A tool is handed the whole design object and the whole service | a tool is handed a view or a batch | section 1 |
| One lock per design; a long read makes a write wait | a view holds nothing a writer waits on | section 8, row 1 |
| Opening scans every record once and every link twice | opening reads one key | section 2 |
| Finding a record from its id alone asks each of the 28 record types in turn | `graph` keeps "which type has this id" as a key, written with the record | none in reflow2 as found; read from `graph.rs` for this document. Decided, section 7 |
| The design's id is kept in a file beside the store, because the id starts every key | it is kept in the store, because one store holds one design | section 2 |
| A link's properties are written three times; one of the three copies is never scanned | the layout is `graph`'s own to choose, by measurement | section 2, the key-space table |
| Nested batches inside the storage engine | marks inside one batch | none; it keeps what the callers need and takes the engine out of it |
| An import writes through the same functions as any write, with a mode that says whose stamps to keep | two ways to open a batch, chosen where the batch is opened | the `exchange` entry of the module list |

## 7. Decided by the owner, and not decided

Decided on 2026-12-02:

- **Which module puts an open design together.** Opening a design means: open the store (`store`), make the open
  design (`graph`), register each kind's rules (`kinds`), attach the derived results (`views`) and the text index
  (`search`). `host` holds the open designs but may use only `callpath`, `hub` and `store`, so it cannot name the
  others. `tools`, the one module below `host` that may use all of them, offers a single "put a design together"
  function, and `callpath` passes it up to `host`. The other way was to let `host` use `graph`, `kinds`, `views`
  and `search` directly, which would have widened the agreed module list.
- **Where "which type has this id" lives.** In `graph`, as a plain key written with the record. Reading one record
  by its id alone needs it, and it has to be right the instant a design opens. `views` keeps what takes working
  out: neighbours, and counts beyond what a key count gives. The module list's `graph` and `views` entries were
  changed to say so.
- **What an import batch keeps.** Rules 6 and 7, as reworded: it keeps what the schema faults only when `exchange`
  asks, and `import_graph` does not ask.
- **A stamp carries no seal.** reflow2's seal is a keyed mark that shows a stamp was written by the server. `graph`
  already records which kind of batch wrote a record's times, and that is the same distinction without a key to
  keep (interface 11, section 8).
- **A write that leaves a record unchanged does not show in the list of changes.**
- **How a property's value is written, and which values "records by an indexed property" can be asked for.**
  reflow2's way is kept: the properties are written as one MessagePack map, and text, whole-number and
  true-or-false values are indexed. It is changed only if a measurement asks for it (interface 2, section 7).
  Asked by a property that is not indexed, or by a value of another kind (a decimal number, a list, a map,
  nothing), the answer is the failure "not indexed", never a scan (settled 2026-12-15).

Decided on 2026-12-05, with [detailed design 3](../detailed-design/03-graph.md):

- **The layout of keys.** Eight key spaces; a link's properties are written once, and the copies kept by its ends
  carry keys only; every key looked up by a record's id begins with an 8-byte hash of the id (choice G1). Set again
  if the 100-at-once run asks for it.
- **Rule 13, two failures and two asks** (the content hash, the records a batch named) are added.

Decided on 2026-12-05, with [detailed design 5](../detailed-design/05-search.md):

- **A view answers the full-text mark**, so that the text index can tell whether it was built over the same
  properties without asking `schema`.

Decided on 2026-12-05, with [detailed design 8](../detailed-design/08-exchange.md):

- **Which rules run in an import batch** (choice X2): only those registered to run on an import too (rule 6).

Decided on 2026-12-05, with [detailed design 11](../detailed-design/11-tools.md):

- **A batch may set the design's name** (choice L6), so that `design_identity` with `label` keeps reflow2's
  behaviour now that the name is kept in `meta` and not in a file beside the store.

Decided on 2026-12-05, with [detailed design 12](../detailed-design/12-callpath.md):

- **How long asking for a batch waits** (choice P1): `callpath` gives up to 10 seconds, less if the call's stop
  signal is raised first, and does not try again. The caller is told that another write held the design, that
  nothing was written, and to send the call again. The number is checked by the load run.

Decided on 2026-12-07, while building build 3:

- **A view can be asked whether its stop signal is raised** (section 3). Choice V5 of
  [detailed design 4](../detailed-design/04-views.md) has the stop signal end a centrality build that runs past its
  call's time, and the count of pairs reads nothing, so it could not see the signal through a stream.

Not decided: nothing on this interface's own list.

## 8. What a check of this interface would show

For step 4.

- A view taken before a commit reads the same records, links, counts and derived results after it.
- A read inside a batch sees the batch's writes; a view taken at the same moment does not.
- Going back to a mark undoes exactly the writes since it.
- A second batch asked for while one is open answers "busy" after its wait, and a view asked for at the same time
  answers at once.
- Opening a design of 10,000 records reads a fixed, small number of keys (counted at the store).
- Narrowing links by type reads only links of that type (counted at the store).
- On a store that fails (a design opened on `store`'s stand-in; added 2026-12-16): a read that fails at the store
  comes back as "storage failed" in the store's words, for one record, a count, a stream's ask and a stream's
  first pull; a commit that fails at the store gives the batch's caller that failure, leaves the commit number
  where it was, shows nothing of the batch in the next view, rings no bell and lets the writer go; a scan that
  fails part-way hands out the records before it, then the failure, and the stream ends; a read that fails while
  a batch is written fails that write, and nothing is committed; a design is not opened on a store whose first
  read or first commit fails.
- An import batch runs only the rules registered to run on an import: it stores a record that another of a kind's
  rules refuses in an ordinary batch, refuses an author link in someone else's name, and keeps the stamps it came
  with.
- The two times of rule 9 (added 2026-12-17; `crates/graph/tests/words_and_answers.rs`, on both stores, and the
  tests of `graph`'s `stamps.rs` and `open.rs`): a record first written holds its words time; a write of its
  status, of another property that is not full-text, or of a link leaves that time; a write of a full-text
  property moves it, and a wording that returns to an earlier one moves it again; a mark of an answer writes the
  answer time, makes no entry in the list of changes, names no record and leaves the content hash and the other
  times, and a second mark moves the time again; with the clock set back six hours each new time is later than
  every one before it, across a close and an open too, while the time of the last change follows the clock back;
  a record stored before the two times reads with neither, byte for byte as it was written; an import brings
  both back and raises the design's newest to them, and a time that does not read as one is not believed; a
  property under either name is refused.
- The stand-in batch and the real one, given the same writes, answer the same (added 2026-12-23;
  `crates/graph/tests/the_stand_in_batch.rs`, on both stores): 6,000 random writes, more than half of them refusals, under a
  rule at each of the six points, with marks gone back to, batches thrown away and a clock that goes back as well as on.
  After each write the answer or the refusal, every record with its times, its content hash and its reading in full, every
  link in its order and the records named are the same; and so are each commit's receipt, its list in its order, and the
  view after it. The import batch is held the same way (added 2026-12-26): 3,000 random writes, imported and ordinary,
  with and without keeping what is faulted, and beside all of the above the report of what the batch met and the design's id.
- An import through `import_graph` with one record the schema faults writes nothing and lists that record.
- Only `exchange` opens an import batch (read from the crates' sources).
- Writing a record with a paired property writes its link; putting that link directly is refused where it
  disagrees with the property and writes nothing where it agrees; deleting it directly is refused.

## 9. The names in the code

Every name `graph` makes public, beside what it belongs to in this document, but for two groups stated where they
belong: the names of a kind's rules are in [interface 4](04-a-kinds-rules.md), section 11, and the names of the
list of changes and its consumers in [interface 5](05-list-of-changes.md), section 10. A test reads these sections
and fails when they and the module's public names differ, either way (`crates/host/tests/public_names.rs`; `graph`
came under it on 2026-12-15). A name that is in none of the three is private to the module. Each name has one path.
Changing what `graph` offers means changing these tables in the same pull request.

A module above `graph` may not use `schema` or `store` itself (the module rule), so `graph` hands on what its own
asks are worded in: a value and a property map, the date and hash helpers, and the two things a store is opened
with.

| What it belongs to | Names in `graph` |
|---|---|
| An open design (section 2) | `graph::Design` |
| Opening a design: on a store at a place, on a store already open (anything that answers `store`'s trait for an open store, since 2026-12-16), and in memory for tests (section 3) | `graph::Design::open`, `graph::Design::from_store`, `graph::Design::in_memory` |
| Before a store is opened for writing: whether the design there is under a schema version the program knows, asked with nothing written (added 2026-12-22, [detailed design 3](../detailed-design/03-graph.md), section 3) | `graph::Design::look_first` |
| What a design's store is opened with: the eight key spaces, and `store`'s own place and way of opening, handed on | `graph::key_spaces`, `graph::Place`, `graph::OpenMode` |
| Closing a design and handing its store back (`store`'s own store; a design opened on another form of a store is handed back itself) | `graph::Design::into_store` |
| Copying a design's store while the design stays open, for `host`'s copy of every design ([detailed design 13](../detailed-design/13-host.md); added 2026-12-22, build 8, step 5): `store`'s "copy while open" ([interface 1](01-storage.md), section 3), asked through the design that holds the store | `graph::Design::copy_while_open` |
| Asked of an open design: a read view, a write batch, an import batch, its identity (section 3) | `graph::Design::view`, `graph::Design::batch`, `graph::Design::import_batch`, `graph::Design::identity`, `graph::Identity`, `graph::Identity::new` |
| The number of the design's last commit | `graph::Design::commit_number` |
| For the checks that count: what the store reports of itself, how many batches were opened, and a clock a test sets | `graph::Design::store_stats`, `graph::Design::batches_opened`, `graph::Design::set_clock`, `graph::Clock`, `graph::format_stamp_time` |
| A record, a link, and what their properties are made of (`schema`'s own, handed on; `props` writes a property map out) | `graph::Record`, `graph::Link`, `graph::Properties`, `graph::Value`, `graph::props` |
| `schema`'s date and hash helpers, handed on | `graph::dates`, `graph::fnv1a` |
| A commit number | `graph::CommitNumber`, `graph::CommitNumber::ZERO`, `graph::CommitNumber::new`, `graph::CommitNumber::get` |
| A read view, and every read ask of section 3, answered alike by a view and a batch | `graph::View`, `graph::Reader` |
| A stream of records or links, one record by its id alone, and a record read in full with what its read rules added | `graph::Stream`, `graph::ById`, `graph::ById::one`, `graph::Reading` |
| The far ends of one type's links into a record, at most a number of them, and whether there are more (section 3; added 2026-12-17) | `graph::Ends` |
| A record's stamps: the reserved names, the times, and whether they were written here or came with an import. The two names reflow2 0.105.0 does not know, for when a record's words last changed and when it last answered, are `STAMP_WORDS` and `STAMP_ANSWERED` (added 2026-12-17, rule 9) | `graph::Stamps`, `graph::StampOrigin`, `graph::STAMP_CREATED`, `graph::STAMP_CHANGED`, `graph::STAMP_NAMES`, `graph::STAMP_WORDS`, `graph::STAMP_ANSWERED` |
| A record's content hash | `graph::content_hash` |
| A read counter, put around a view or a batch (section 3) | `graph::ReadCounter`, `graph::ReadCounter::new`, `graph::ReadCounter::get`, `graph::ReadCounter::total`, `graph::ReadKind`, `graph::View::with_counter`, `graph::Batch::set_counter` |
| A stop signal, put around a view or a batch (section 3; around a batch since 2026-12-20); and the same signal raised of itself too at a time, for one design's part of a call to every design of a hub, with whether that time stopped a reader (since 2026-12-22) | `graph::StopSignal`, `graph::StopSignal::new`, `graph::StopSignal::raise`, `graph::StopSignal::is_raised`, `graph::StopSignal::with_time`, `graph::StopSignal::time_stopped_it`, `graph::View::with_stop`, `graph::View::is_stopped`, `graph::Batch::set_stop` |
| What a call puts beside a view or a batch, and what is found there (section 3; added 2026-12-25) | `graph::Beside`, `graph::Beside::of`, `graph::Beside::get`, `graph::View::with_beside`, `graph::Batch::set_beside` |
| A stand-in reader, for tests only, behind the build switch `stand-in` (section 3): a design held in memory, given its records, links, stamps and full-text properties, told which read fails and when it is stopped, and its count of asks (added 2026-12-16); a record or a link taken out of it, and a counter or a stop signal put around a copy (added 2026-12-23) | `graph::stand_in::StandInReader`, `graph::stand_in::StandInReader::new`, `graph::stand_in::StandInReader::with_record`, `graph::stand_in::StandInReader::with_link`, `graph::stand_in::StandInReader::without_record`, `graph::stand_in::StandInReader::without_link`, `graph::stand_in::StandInReader::with_counter`, `graph::stand_in::StandInReader::with_stop`, `graph::stand_in::StandInReader::with_beside`, `graph::stand_in::StandInReader::with_stamps`, `graph::stand_in::StandInReader::with_fulltext`, `graph::stand_in::StandInReader::with_schema`, `graph::stand_in::StandInReader::failing`, `graph::stand_in::StandInReader::stopped_from_read`, `graph::stand_in::StandInReader::stop`, `graph::stand_in::StandInReader::counter` |
| A write batch, and the writer's facts an ordinary one is opened with (interface 9) | `graph::Batch`, `graph::WriterFacts`, `graph::WriterFacts::nobody`, `graph::Established`, `graph::Batch::writer_facts` |
| The write asks a kind makes of a batch, answered alike by a batch and by its stand-in (section 3; added 2026-12-23) | `graph::Writer` |
| The further asks of an import, answered alike by an import batch and by its stand-in (section 3; added 2026-12-26) | `graph::ImportWriter` |
| A stand-in batch, for tests only, behind the build switch `stand-in` (section 3; added 2026-12-23), which the stand-in design opens (interface 5) | `graph::stand_in::StandInBatch`, `graph::stand_in::StandInBatch::commit`, `graph::stand_in::StandInBatch::discard`, `graph::stand_in::StandInBatch::set_counter`, `graph::stand_in::StandInBatch::set_stop`, `graph::stand_in::StandInBatch::set_beside`, `graph::stand_in::StandInBatch::view_before_writes`, `graph::stand_in::StandInBatch::changes_so_far` |
| Put, change and delete a record | `graph::Batch::put_record`, `graph::Expect`, `graph::Batch::change_record`, `graph::Batch::delete_record`, `graph::WriteOutcome` |
| Put and delete a link, and whether a link would be refused as a paired copy | `graph::Batch::put_link`, `graph::Batch::delete_link`, `graph::Batch::paired_link_refusal` |
| Mark a point and go back to it | `graph::Batch::mark`, `graph::Mark`, `graph::Batch::go_back` |
| Mark a record as having answered (section 3 and rule 9; added 2026-12-17) | `graph::Batch::mark_answered` |
| A run marked, and what the design's commits made since (section 3 and rule 14; added 2026-12-18) | `graph::Batch::mark_ran`, `graph::View::runs`, `graph::Runs`, `graph::Runs::ran_at`, `graph::Runs::made_since` |
| Commit and discard | `graph::Batch::commit`, `graph::Receipt`, `graph::Batch::discard` |
| The view the batch writes over, what it has changed against it so far (as its commit would list it; added 2026-12-25), the records it named, and setting the design's name | `graph::Batch::view_before_writes`, `graph::Batch::changes_so_far`, `graph::Batch::records_named`, `graph::Batch::set_name` |
| An import batch only (section 4, rules 6, 7 and 13): an imported record and link with the times they bring, the design's id taken from the file, and what the import met | `graph::Batch::put_imported_record`, `graph::Batch::put_imported_link`, `graph::ImportedTimes`, `graph::ImportWrite`, `graph::Batch::set_id`, `graph::Batch::import_report`, `graph::ImportReport`, `graph::ImportFault` |
| Hidden characters removed from text, for stage 3 of the call path ([interface 7](07-a-tool.md), section 4) and an import ([interface 11](11-the-import-and-export-file.md), section 4, rule 7); kept as reflow2 has it ([detailed design 3](../detailed-design/03-graph.md)) | `graph::sanitize_text`, `graph::SanitizeReport`, `graph::SanitizeReport::total`, `graph::SanitizeReport::is_clean`, `graph::SanitizeReport::merge`, `graph::SanitizeReport::describe` |
| A failure (section 5), and a kind's refusal in its own words | `graph::GraphError`, `graph::GraphError::refused` |

## 10. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
graph::Batch::change_record(&mut self, record_type: &str, id: &str, set: Properties, remove: &[String]) -> Result<WriteOutcome, GraphError>
graph::Batch::changes_so_far(&self) -> Result<Vec<Change>, GraphError>
graph::Batch::commit(self) -> Result<Receipt, GraphError>
graph::Batch::delete_link(&mut self, link_type: &str, from: &str, to: &str) -> Result<bool, GraphError>
graph::Batch::delete_record(&mut self, record_type: &str, id: &str) -> Result<bool, GraphError>
graph::Batch::discard(self)
graph::Batch::go_back(&mut self, mark: &Mark)
graph::Batch::import_report(&self) -> &ImportReport
graph::Batch::mark(&self) -> Mark
graph::Batch::mark_answered(&mut self, record_type: &str, id: &str) -> Result<(), GraphError>
graph::Batch::mark_ran(&mut self, name: &str)
graph::Batch::paired_link_refusal(&self, link_type: &str, from: &str, to: &str) -> Result<Option<GraphError>, GraphError>
graph::Batch::put_imported_link(&mut self, link_type: &str, from_type: &str, from: &str, to_type: &str, to: &str, properties: Properties) -> Result<ImportWrite, GraphError>
graph::Batch::put_imported_record(&mut self, record_type: &str, id: &str, properties: Properties, times: Option<ImportedTimes>) -> Result<ImportWrite, GraphError>
graph::Batch::put_link(&mut self, link_type: &str, from_type: &str, from: &str, to_type: &str, to: &str, properties: Properties) -> Result<WriteOutcome, GraphError>
graph::Batch::put_record(&mut self, record_type: &str, id: &str, properties: Properties, expect: Expect) -> Result<WriteOutcome, GraphError>
graph::Batch::records_named(&self) -> &[(String, String)]
graph::Batch::set_beside(&mut self, beside: Beside)
graph::Batch::set_counter(&mut self, counter: ReadCounter)
graph::Batch::set_id(&mut self, id: impl Into<String>) -> Result<(), GraphError>
graph::Batch::set_name(&mut self, name: impl Into<String>)
graph::Batch::set_stop(&mut self, stop: StopSignal)
graph::Batch::view_before_writes(&self) -> &View
graph::Batch::writer_facts(&self) -> &WriterFacts
graph::ById::one(self) -> Option<Record>
graph::Beside::get<T: Any + Send + Sync>(&self) -> Option<&T>
graph::Beside::of<T: Any + Send + Sync>(what: T) -> Self
graph::CommitNumber::get(self) -> u64
graph::CommitNumber::new(n: u64) -> Self
graph::Design::batch(&self, wait: Duration, facts: WriterFacts) -> Result<Batch, GraphError>
graph::Design::batches_opened(&self) -> u64
graph::Design::commit_number(&self) -> CommitNumber
graph::Design::copy_while_open(&self, into: &Path) -> Result<CommitNumber, GraphError>
graph::Design::from_store(schema: &'static Schema, store: impl OpenStore, new: Option<Identity>) -> Result<Design, GraphError>
graph::Design::identity(&self) -> Identity
graph::Design::import_batch(&self, wait: Duration, facts: WriterFacts, keep_faulted: bool) -> Result<Batch, GraphError>
graph::Design::in_memory(schema: &'static Schema, id: impl Into<String>, name: impl Into<String>) -> Result<Design, GraphError>
graph::Design::into_store(self) -> Result<Store, Design>
graph::Design::look_first(schema: &'static Schema, place: &Place) -> Result<(), GraphError>
graph::Design::open(schema: &'static Schema, place: &Place, mode: OpenMode, new: Option<Identity>) -> Result<Design, GraphError>
graph::Design::set_clock(&self, clock: Clock)
graph::Design::store_stats(&self) -> StoreStats
graph::Design::view(&self) -> View
graph::GraphError::refused(message: impl Into<String>) -> Self
graph::Identity::new(id: impl Into<String>, name: impl Into<String>) -> Self
graph::ReadCounter::get(&self, kind: ReadKind) -> u64
graph::ReadCounter::new() -> Self
graph::ReadCounter::total(&self) -> u64
graph::Reader::beside(&self) -> Option<&Beside>
graph::Reader::commit_number(&self) -> CommitNumber
graph::Reader::content_hash(&self, record_type: &str, id: &str) -> Result<Option<String>, GraphError>
graph::Reader::count_records(&self, record_type: Option<&str>) -> Result<u64, GraphError>
graph::Reader::derived(&self, consumer: ConsumerId) -> Option<DerivedState>
graph::Reader::ends_in(&self, id: &str, link_type: &str, most: usize) -> Result<Ends, GraphError>
graph::Reader::fulltext_mark(&self) -> &'static str
graph::Reader::fulltext_properties(&self, record_type: &str) -> Result<&'static [String], GraphError>
graph::Reader::hold_links(&self)
graph::Reader::holds_value(&self, record_type: &str, id: &str, property: &str, value: &Value) -> Result<bool, GraphError>
graph::Reader::is_stopped(&self) -> bool
graph::Reader::link(&self, link_type: &str, from: &str, to: &str) -> Result<Option<Link>, GraphError>
graph::Reader::links_in(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError>
graph::Reader::links_of_type(&self, link_type: &str) -> Result<Stream<'_, Link>, GraphError>
graph::Reader::links_out(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError>
graph::Reader::reading(&self, record_type: &str, id: &str) -> Result<Option<Reading>, GraphError>
graph::Reader::record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError>
graph::Reader::record_by_id(&self, id: &str) -> Result<ById, GraphError>
graph::Reader::records_by_property(&self, record_type: &str, property: &str, value: &Value) -> Result<Stream<'_, Record>, GraphError>
graph::Reader::records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError>
graph::Reader::stamps(&self, record_type: &str, id: &str) -> Result<Option<Stamps>, GraphError>
graph::Runs::made_since(&self, name: &str, record_type: &str) -> Option<u64>
graph::Runs::ran_at(&self, name: &str) -> Option<CommitNumber>
graph::SanitizeReport::describe(&self) -> String
graph::SanitizeReport::is_clean(&self) -> bool
graph::SanitizeReport::merge(&mut self, other: &SanitizeReport)
graph::SanitizeReport::total(&self) -> usize
graph::StopSignal::is_raised(&self) -> bool
graph::StopSignal::new() -> Self
graph::StopSignal::raise(&self)
graph::StopSignal::time_stopped_it(&self) -> bool
graph::StopSignal::with_time(&self, ends: Instant) -> Self
graph::View::is_stopped(&self) -> bool
graph::View::runs(&self) -> Result<Runs, GraphError>
graph::View::with_beside(&self, beside: Beside) -> View
graph::View::with_counter(&self, counter: ReadCounter) -> View
graph::View::with_stop(&self, stop: StopSignal) -> View
graph::ImportWriter::import_report(&self) -> &ImportReport
graph::ImportWriter::put_imported_link(&mut self, link_type: &str, from_type: &str, from: &str, to_type: &str, to: &str, properties: Properties) -> Result<ImportWrite, GraphError>
graph::ImportWriter::put_imported_record(&mut self, record_type: &str, id: &str, properties: Properties, times: Option<ImportedTimes>) -> Result<ImportWrite, GraphError>
graph::ImportWriter::set_id(&mut self, id: String) -> Result<(), GraphError>
graph::Writer::before_writes(&self) -> &dyn Reader
graph::Writer::change_record(&mut self, record_type: &str, id: &str, set: Properties, remove: &[String]) -> Result<WriteOutcome, GraphError>
graph::Writer::delete_link(&mut self, link_type: &str, from: &str, to: &str) -> Result<bool, GraphError>
graph::Writer::delete_record(&mut self, record_type: &str, id: &str) -> Result<bool, GraphError>
graph::Writer::go_back(&mut self, mark: &Mark)
graph::Writer::mark(&self) -> Mark
graph::Writer::mark_answered(&mut self, record_type: &str, id: &str) -> Result<(), GraphError>
graph::Writer::put_link(&mut self, link_type: &str, from_type: &str, from: &str, to_type: &str, to: &str, properties: Properties) -> Result<WriteOutcome, GraphError>
graph::Writer::put_record(&mut self, record_type: &str, id: &str, properties: Properties, expect: Expect) -> Result<WriteOutcome, GraphError>
graph::Writer::records_named(&self) -> &[(String, String)]
graph::Writer::writer_facts(&self) -> &WriterFacts
graph::WriterFacts::nobody(why: impl Into<String>) -> Self
graph::content_hash(properties: &Properties) -> String
graph::fnv1a(input: &str) -> u64
graph::format_stamp_time(secs: i64, micros: u32) -> String
graph::key_spaces() -> Vec<KeySpace>
graph::sanitize_text(input: &str) -> (Cow<'_, str>, SanitizeReport)
graph::stand_in::StandInBatch::changes_so_far(&self) -> Vec<Change>
graph::stand_in::StandInBatch::commit(self) -> Result<Receipt, GraphError>
graph::stand_in::StandInBatch::discard(self)
graph::stand_in::StandInBatch::set_beside(&mut self, beside: Beside)
graph::stand_in::StandInBatch::set_counter(&mut self, counter: ReadCounter)
graph::stand_in::StandInBatch::set_stop(&mut self, stop: StopSignal)
graph::stand_in::StandInBatch::view_before_writes(&self) -> &StandInReader
graph::stand_in::StandInReader::counter(&self) -> &ReadCounter
graph::stand_in::StandInReader::failing(self, read: ReadKind, type_name: Option<&str>, message: &str) -> Self
graph::stand_in::StandInReader::new() -> Self
graph::stand_in::StandInReader::stop(&self)
graph::stand_in::StandInReader::stopped_from_read(self, n: u64) -> Self
graph::stand_in::StandInReader::with_beside(&self, beside: Beside) -> Self
graph::stand_in::StandInReader::with_counter(&self, counter: ReadCounter) -> Self
graph::stand_in::StandInReader::with_fulltext(self, record_type: &str, names: &[&str]) -> Self
graph::stand_in::StandInReader::with_link(self, link_type: &str, from: &str, to: &str, properties: Properties) -> Self
graph::stand_in::StandInReader::with_record(self, record_type: &str, id: &str, properties: Properties) -> Self
graph::stand_in::StandInReader::with_schema(self, schema: &'static schema::Schema) -> Self
graph::stand_in::StandInReader::with_stamps(self, record_type: &str, id: &str, stamps: Stamps) -> Self
graph::stand_in::StandInReader::with_stop(&self, stop: StopSignal) -> Self
graph::stand_in::StandInReader::without_link(self, link_type: &str, from: &str, to: &str) -> Self
graph::stand_in::StandInReader::without_record(self, record_type: &str, id: &str) -> Self
```
