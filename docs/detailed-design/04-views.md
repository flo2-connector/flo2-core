# Detailed design 4: `views`

**Status: agreed by the owner on 2026-12-05** ("Yes, agree with all 6", to every recommendation of section 4 and
the changes of section 9). It is the fourth of the thirteen detailed designs
([the order](README.md)). It says how `views` keeps [interface 14 (derived results)](../interfaces/14-derived-results.md),
and how it takes part in [interface 5 (list of changes)](../interfaces/05-list-of-changes.md) as the one in-step
consumer, on top of `graph` as its [detailed design](03-graph.md) was agreed.

**Built:** `views` holds code, since build 1 of 8.

It is built on those documents; on the `views` entry of the [module list](../modules.md); on interface 4,
section 9, and interface 6, section 8, which name results the rules and checks need; and on reflow2 0.105.0's
`graph.rs` (its derived memo and adjacency), `detect.rs` (the discontinued set), `structure.rs` (the design
network) and `graphalg/betweenness.rs`, all read as source.

## 1. What `views` is for

The results worked out from a design's records and links that more than one module reads, kept as of one commit
and moved forward by each list of changes, so that no caller scans the design to find them. It writes nothing and
holds no rule about any one kind of record.

It provides interface 14. It uses `graph` (interfaces 3 and 5).

## 2. Its parts

One crate, `views`, with one optional part, built for tests only: the stand-ins for the kept results and, since
2026-12-23, for the results a module holds (`stand_in.rs`, behind the `stand-in` feature; added 2026-12-16).

| File | Holds |
|---|---|
| `lib.rs` | the public types below; registering as the in-step consumer |
| `state.rs` | the state `graph` attaches to a view: one slot per result, each empty or holding the result as of that view's commit; and moving every held slot forward by a list of changes, or dropping it, each result by the step its own file holds (corrected 2026-12-16: this table listed a file `forward.rs`, which the code never had) |
| `neighbours.rs` | a record's neighbours, read from the view (choice V2) |
| `counts.rs` | records per type and links per type |
| `discontinued.rs` | the set of records a rule says are withdrawn, from the definition `kinds` hands in (choice V1): built, and moved forward, from any reader (since 2026-12-16) |
| `network.rs` | the design network, from the definition `kinds` hands in (choice V3); and a network of any other definition, built on the ask and not kept (`Network::build`, public since build 5 step 7, for `checks`' network of a design's parts; from any reader since 2026-12-16; asked through `Kept::network_by` since 2026-12-26). Since 2026-12-17 also whether a commit's list leaves the kept network as it was, and the count of links between two neighbours that tells it (`KeptNetwork`, private) |
| `centrality.rs` | reflow2's betweenness centrality over the design network: its numbers to the last bit (choice V5), worked out without its lists made anew for every source (build 5, step 11), and with neighbours kept as sets (2026-12-23) |
| `chains.rs` | the ids chained to a record, by the table of chains `kinds` hands in: built whole on the first ask for a record, and changed in place by each list of changes (section 3, "The ids chained to a record"; added 2026-12-17) |
| `stand_in.rs` | with the `stand-in` feature only: a stand-in that answers the kept results over any reader, for the tests of a module that reads them (section 3; added 2026-12-16); and one that answers `Results`, for the tests of `search` and of `kinds` (added 2026-12-23) |

The public types:

| Type | What it is |
|---|---|
| `Views` | the consumer registered with an open design, holding the definitions it was handed |
| `Definitions` | the kind-specific definitions `kinds` hands in once (choice V1), as data |
| `Neighbour` | a link's type, the record at the other end, and the direction |
| `Network` | the design network: its records in sorted id order and its links, undirected |
| `ViewsError` | the failures of section 5 |
| `Kept` | the kept results of one view, asked with no view: a trait, which a reading module takes (added 2026-12-16) |
| `KeptOf` | `Views` with one view: what `Views::of` answers, and what answers `Kept` in the program (added 2026-12-16) |
| `Results` | the derived results as a module that holds them asks about whichever view it reads: a trait, which `search` takes and `Views` answers (added 2026-12-23) |
| `Chains` | the table of chains `kinds` hands in, as data: the rule's name and version, the record type a result is held for with the property and value that say so, and the rows (added 2026-12-17) |
| `ChainedTo` | the ids chained to one record as of one commit, with what made it (added 2026-12-17) |
| `MadeBy` | what made a result: the rule's name, the rule's version, and the commit the result is current at (added 2026-12-17) |

What `graph` attaches to each view, without reading it, is `ViewsState`, and it is private to `views` (corrected
2026-12-16: the table above listed it as public). Interface 14, section 9, lists every public name.

```mermaid
flowchart TB
  readers["kinds, checks, search, tools"]
  kinds["kinds: definitions, once"]
  subgraph vw["views"]
    state["state.rs: one slot per result"]
    fwd["state.rs, with each result: move forward or drop"]
    res["counts, discontinued, network, centrality, chains"]
    nb["neighbours.rs: read from the view"]
  end
  gr["graph: view, list of changes"]
  kinds --> vw
  readers --> state
  readers --> nb
  state --> res
  gr -- "list, view before, view after, state before" --> fwd
  fwd -- "state after" --> gr
  res --> gr
  nb --> gr
```

## 3. How each ask is carried out

### Attaching, once

When `tools` puts a design together, it asks `kinds` for the definitions and hands them to `views`, which
registers with `graph` as the in-step consumer (interface 5, section 3). The definitions are data, fixed for the
life of the open design:

| Definition | What it says | Written by |
|---|---|---|
| The withdrawn set | the record type whose accepted status withdraws (Decision), the property and value that mean accepted (`status`, `accepted`), and the link type that names what is withdrawn (`OBSOLETES`) | the definitions unit of `kinds` (detailed design 6) |
| The table of chains (added 2026-12-17) | the rule's name and its version (`the ids that touch an open increment`, 1); the record type a result is held for (DesignEpoch), with the property and value that say one is held (`status`, `planned`); and the rows, each the steps of one chain in order toward that record, each step the link types that may be crossed at it: four rows over SCHEDULED_FOR, SATISFIES, REALIZES and VERIFIES | the definitions unit of `kinds` (detailed design 6), which writes the rows once: `checks` drives its reading from a record toward an increment from the same rows ([detailed design 7](07-checks.md), "The four chains are one table, read from either end") |
| The design network | the link types that couple records (reflow2's fixed list of the links a change's spread walks, in its `nodes.rs`; CONTAINS is not one), the record types that are members (every type of the schema but reflow2's list of those left out: Project, DesignEpoch, TemporalFact, Snapshot, ChangeEvent, DimensionAssessment, DimensionObservation, Fragment, DriftEvent), and the id prefix of review records left out (`decision:ack:`) | the definitions unit of `kinds` (detailed design 6), from the same list of coupling links the unit "typed links and their review" keeps for a change's spread |

Changed on the owner's word of 2026-12-07, while building build 3. The network's definition names its member
types; it said "the record types left out", which `views` could not use, because it may use only `graph` and
`graph` lists no record types (section 7 already said "the member types"). Both definitions are written in `kinds`'
definitions unit, as detailed design 6 lists it; the table said the decision unit and the typed-links unit.

### The state, and building a result

`ViewsState` has one slot per kept result. A slot starts empty. The first ask on a view builds the result from that
view and fills the slot; every later ask on the same view reads it. A design that is never asked for a result pays
nothing, and opening scans nothing (interface 14, rule 3). The slot of the ids chained to a record holds one result
for each record asked about, and each is built on the first ask for that record (since 2026-12-17).

Two callers asking for the same empty slot on one view: the first builds, the others wait for it (choice V4). A
build that is stopped or fails fills nothing, and the next ask builds again.

**A commit does not wait for a build** (2026-12-23, build 8, step 10). What a slot holds has a lock of its own, taken
only to read it or to put it there, and the one caller that builds holds another. Until then one lock did for both, so
moving the state forward at a commit waited for whatever was being built: with 100 callers at once, a write to the
largest design, 7 milliseconds in the middle, took up to 4.0 seconds while a `propagate_from` worked the centrality
measure out, and every write behind it waited too ([checks.md](../checks.md), section 5). When a commit leaves the
network as it was, its state shares the measure's slot, so a measure being worked out as the commit is made serves the
asks of both.

### Moving forward at each commit

`graph` calls `views` with the list of changes, the view before, the view after and the state before. For each
slot that holds a result:

| Result | Moved forward how | Cost on the writer's path |
|---|---|---|
| Records per type, links per type | each created entry adds one, each deleted entry takes one away | one step per entry |
| The withdrawn set | for each entry that names a record of the withdrawing type, or a link of the withdrawing link type, the records it names are looked at again through the view after | a few reads per such entry |
| The design network | kept when the list leaves the network as it was: no record of the network is made or deleted, and no two records become neighbours or stop being neighbours ("When the network is kept", below; since 2026-12-17). Otherwise dropped | one look per entry, and no read |
| Centrality | kept or dropped with the design network | none |
| The ids chained to a record (added 2026-12-17) | changed in place, for each record a result is held for: a link created or deleted, of a type the table names, into an id the result holds, adds or takes away what that link chains; a record of the table's record type that is deleted, or made or changed so that it no longer holds the value, lets its result go | one look per entry; no read for a link deleted; for a link created, the asks a build makes for each id that is new to the result, through the view after |

An empty slot stays empty. "Everything may have changed" empties every slot (interface 5, rule 7). A slot whose
moving forward fails empties every slot, and the failure is reported naming the result; the commit stands
(interface 5, rule 2), and each result is built again on its next ask. An in-step consumer answers `graph` with a
state or a failure, not both (interface 5, section 5), so one slot cannot be emptied while the others are kept.
(Changed on the owner's word of 2026-12-07; it said that only the failing slot is emptied.) `views` reads
through the views it is handed and writes nothing (interface 14, rule 5).

**When the network is kept** (2026-12-17). The network is its records and, for each, its neighbours. A commit's
list leaves it as it was unless it makes or deletes a record of the network, or makes two records neighbours, or
parts two that were. Until that day the test was by type alone: any record made or deleted of a member type and
any link made or deleted of a coupling type dropped the network and the measure, though most such writes leave
both as they were. The test is now exact, worked out from the list and from what is kept, with no read
(`KeptNetwork::forward` in `network.rs`):

| An entry of the list | What it does to the network | Kept |
|---|---|---|
| A link of a coupling type, made or deleted, with an end that is no record of the network: a record of a type left out, a review record, or an id no record holds | nothing | yes |
| A link of a coupling type from a record to itself | nothing: the network holds no such link | yes |
| A link of a coupling type made between two neighbours: a second type, or the other way | nothing: they are neighbours once | yes, and their count goes up by one |
| A link of a coupling type deleted between two neighbours that another still joins | nothing | yes, and their count goes down by one |
| A link of a coupling type made between two records of the network that were not neighbours | they are neighbours now | no |
| The last link of a coupling type between two neighbours deleted | they are neighbours no longer | no |
| A record made or deleted of a type left out, or a review record, whatever its type | nothing | yes |
| A record made or deleted of a member type that is no review record | the network gains or loses a record; or the id is held by records of two member types, and which the network names cannot be told from the list | no |
| A record or a link whose properties changed; a link of a type that does not couple | nothing | yes |

A list is taken whole: each pair's links made and deleted are added up first, so one link taken away and another
put between the same two records in one commit keeps the network.

To tell a deleted link that parts two neighbours from one that does not, the network is held beside a count
(`KeptNetwork`, private to `views`): for each two neighbours that more than one link joins, how many do, in
either direction and of any coupling type. It is counted as the network is built, from the same links and with
no read more, and changed with each list that changes it; the network itself is never copied. Which ids are
records of the network is asked of the kept network: a list that passes the test on records leaves them the
same, so the network kept before answers for the design after.

When the list cannot tell, the network is dropped and never kept: a slower answer is allowed, a stale one is
not. That is the case of an id under two member types, in the table; and of a count that would fall below
nothing, which no commit's list does to a count that is right. Dropped, the network and the measure are built
again on the next ask, as before.

A link that does make or part two neighbours, and a record of the network made or deleted, still drop both, and
the next `propagate_from` works the measure out again. That is the subject of the next change of the same
increment.

What it is in time, on the test machine on 2026-12-17: the walk after a write that schedules items for an
increment, a link that ends at a record the network leaves out, took 2.13 to 2.79 s before, the measure worked
out again, and takes 0.009 to 0.022 s since, which is what any walk after the first takes
([detailed design 7](07-checks.md), "The walk after a write that leaves the network as it was").

### The asks

| Ask | Answered by |
|---|---|
| A record's neighbours | reading the view's links out of and into the record, through `graph` (choice V2). Holds no state |
| A count | the counts slot: records of one type, or links of one type |
| The withdrawn set, or whether one record is withdrawn | the withdrawn slot |
| The design network | the network slot (choice V3) |
| The centrality measure | the centrality slot, built from the network slot |
| The ids chained to a record | the slot of the chained ids: the result held for that record, built on the first ask for it |

**The kept results of one view (added 2026-12-16).** `Views::of` answers, for a view, one value (`KeptOf`) that
holds `Views` and that view and answers the trait `Kept`: a count, whether a record is withdrawn, the design
network, the centrality measure, the ids chained to a record (since 2026-12-17), and the slot for a result its
user keeps, each asked with no view. Each is the ask
above on that view, through the same slots; `KeptOf` holds no state. A module that takes `&dyn Kept` runs on it and
on the stand-in alike. `checks` takes it everywhere, and `kinds` where it works out how much of a component is
built.

**The stand-in, for tests only (added 2026-12-16).** `stand_in.rs` is built only with the `stand-in` feature, which
a module turns on under its `[dev-dependencies]`. `StandInKept` is put over any `&dyn graph::Reader` and answers
`Kept`. With a network definition it builds the design network by `Network::build` and the centrality measure by the
function `Views` uses, on the first ask, and holds them; it counts by the counts slot's own code, which takes any
reader since this change. It is told which ids are withdrawn and reads no decision, unless it is given what
withdraws a record (below); it can be told a count to answer, and nothing in it is moved forward. Interface 14,
section 2, says the same to a caller.

Given what withdraws a record (`StandInKept::with_withdrawn_by`, added 2026-12-16 with the paragraph below), it
works the withdrawn set out from its reader by `Withdrawn::build`, the function `Views` uses, on the first ask, and
holds it. A build that fails or is stopped holds nothing and fails the ask naming the withdrawn set. The ids it was
told still count: told some and given the definition, a record is withdrawn when either says so.

Given the table of chains (`StandInKept::with_chains`, added 2026-12-17), it builds the ids chained to a record from
its reader by `Chains::build`, the function `Views` uses, on the first ask for that record, and holds them. Given no
table the ask fails as "could not be built", and so does a build that fails or is stopped, which holds nothing.

**The results a module holds, worked out by the definitions (2026-12-23).** `kinds` asks the results it is handed how much
of a component is built and whether a record is withdrawn, and both answers hang on the definitions it writes itself.
`StandInResults::with_definitions` takes those definitions, and the kept results it makes over a view at each ask are then
given the withdrawn rule, the network and the table of chains, by the three functions above. So `kinds` is tested on its
own definitions with nothing real below it, and the building is still done by the functions `Views` uses.

**How `views` reads (added 2026-12-16).** Every function of `views` that builds a result or moves one forward takes
the read asks of `graph` as a trait (`&dyn graph::Reader`) and no view: the four slots of `ViewsState` (the withdrawn
set, a count, the network, the centrality measure, which asks the reader whether it is stopped), the state moved
forward by a list, and the withdrawn set's own building and moving forward. The network and the counts already read
this way. So each is tested alone against the stand-in reader `graph` ships, with a read made to fail or the reader
stopped, and with a list of changes written by hand.

**What `views` is attached to (2026-12-23).** Until this day two places named `graph`'s own types: `Views::register` an
open design, and the asks of `Views` a read view, so no ask could be made without a real design. Each now takes a trait
`graph` states for its consumers (interface 5, section 5): `register` a `TellsInStep`, and `is_withdrawn`, `count`,
`network`, `centrality`, `chained_to`, `kept`, `keep` and `of` a `CommitView`, the read asks with a place for the state.
Only a view of one commit is a `CommitView`: every copy of it, and the next commit, sees the state attached, and a
batch cannot be handed in. The consumer `graph` calls at each commit is handed the view before and the view after as
readers. No caller changed: `graph`'s open design and its view answer the traits. On the stand-in design `graph` ships,
every ask is made with nothing real below.

**What a module that holds `Views` asks (2026-12-23).** `search` holds the results and asks about whichever view it
reads. What it asks is the trait `Results`: the kept results of a view (`kept_of`, answered by `Views::of`), and a
record's neighbours in any reader (`neighbours`). `StandInResults`, in `stand_in.rs`, answers it with a `StandInKept`
made over the view at each ask, so it attaches nothing and holds nothing from one ask to the next, and with the
function `neighbours` itself; told how many records of a type there are, it answers that of every view.

Nothing a caller sees changed: each ask is called as it was, and each result is built by the same reads in the same
order.

**Whether one record is withdrawn, with no set** (2026-12-17, with step 7 of the increment "increments have teeth").
The definition of what withdraws a record (`Withdrawn`) offers the reading it moves the set forward with: handed any
reader and a record's id, whether a record of the withdrawing type that holds the accepted value links to it by the
withdrawing link type (`Withdrawn::is_withdrawn_in`, in `discontinued.rs`, private until this step). It asks once
for the links of the withdrawing type into the record, and reads the record at the other end of each. It builds
nothing, keeps nothing and counts no build. It is for a reading that looks at a few records after a write, where
building the set would be a scan: `checks` asks it, of the definition `kinds` gives, for the records a write left
accepted ([detailed design 7](07-checks.md), "What is accepted and scheduled for nothing"), and since step 8 of the
same increment, the same day, for a function a write left built with nothing behind it (the same document, "A
function built with no requirement behind it"). There is one function for whether a record is withdrawn and not two:
the kept set is this function's answers, built once by a scan and moved forward at each commit by asking it of each
record the commit may have changed. A test holds that on the stand-in designs of `discontinued.rs`, record by
record, before a commit and after it, and counts what one ask reads: one ask for the links, one record for each
link, and no type read through.

Since 2026-12-26 `checks` makes that reading itself, so that it can be tested alone, and asks `views` the one thing
that is `views`' to say: whether a record it has read withdraws what it links to (`Withdrawn::withdraws`, which
`is_withdrawn_in` and the building of the set ask too). A test of `checks` holds the two readings to one answer and
to as many asks.

### The ids chained to a record

Designed and built on 2026-12-17. For one record, every id from which a chain of links of the table leads to the
record, and the record's own id. It is the first result `views` changes in place, id by id, where the others are
counted, looked at again record by record, or dropped. `checks` asks it for each open increment, to say which of
them a change's radius reaches ([detailed design 7](07-checks.md), "The open increments a change's radius
reaches"): there the record is an increment, and the ids chained to it are the ids that touch it.

**`views` names nothing of a design.** The table reaches it as data (`Chains`, choice V1), written in `kinds`: the
rule's name and version, the record type, the property and the value that say a result is held for a record, and
the rows. No record type, link type or status word is written in the sources of `views`; its unit tests run the
code on a table of made-up names. A row is the steps of one chain in order toward the record, and a step is the
link types that may be crossed at it. A link is followed by its type and its two ids, whatever its ends hold, so an
id no record holds is chained as any other.

**How a result is held.** The rows are laid out from the record's end as stages. Stage 0 is the record itself, and
each further stage is the ids reached by crossing, backward, the last steps of some row; rows that end alike share
their stages. The table's four rows make four stages beside stage 0: what is scheduled for the record; what
satisfies that; what realizes or verifies what is scheduled; and what realizes or verifies what satisfies. For each
id the result holds:

- at which stages the id is, as a count for each stage of the links that put it there (its support);
- for each link type that leads on from a stage the id is at, the ids the one ask for the links of that type into
  the id found (the answer of that ask, held);
- whether it is chained: it is at a stage where a row starts, or it is the record itself.

An ask is made once for one id and one link type, whatever stages need it, as the reading it replaces made it.

**Building.** From the record at stage 0, each id that is new to a stage is asked for the links into it of each
type that leads on from that stage and that it has not been asked for; each id found gains one support at the
stage beyond, and is asked in its turn when that stage is new to it. For the table as written, with s ids
scheduled for the record and c ids that satisfy one of those, that is 1 + 3s + 2c asks, each for the links of one
type into one id: the reading read to its end. The result is built whole. A result read in part could not be kept:
the next list of changes may name a link into an id the build never asked about, and nothing held would say
whether that link chains anything.

**Changing it in place.** At a commit the state before holds a result for some records, and the list of changes is
gone through once, entry by entry, in its order:

| Entry | What it does to a result |
|---|---|
| A link created, of a type the table names, into an id the result holds and has asked for that type | the id at the link's first end is added to the held answer, and gains support at each stage the link leads to from the stages its second end is at. When a stage is new to it, it is asked what a build asks of an id new to that stage, through the view after the commit, and what it finds is settled the same way |
| A link deleted, of such a type, into such an id | the id at its first end is taken out of the held answer and loses that support. An id whose support at a stage falls to nothing leaves the stage, and what it supported from there loses support in its turn. Nothing is read: every answer needed is held |
| A link whose properties changed | nothing. A chain is its links' types and ends, and no property of a link is read |
| A record of the table's record type deleted | the result held for it is let go |
| A record of that type made, or changed in the property the table names | the record is read through the view after, and the result held for it is let go unless it holds the value |
| Any other entry | one look at its type, and nothing more |

A link into an id that no result holds, or that a result holds but has no stage to lead on from by that type,
changes nothing and is passed over after one look. A result an entry changes is copied once in that commit, its
map of ids by one pointer for each id and each id's own entry when it changes, so the state before stays as it
was for the views of the commit before. A result no entry changes is the same value in the state after, with the
commit it is current at moved to the list's. "Everything may have changed" empties the slot, as it does every
slot. An entry that does not agree with what is held (a link deleted that no held answer has) fails the moving
forward, by name, and every slot is emptied as for any result (above).

So a result is never dropped because a plan changed. It is let go when its record is deleted or no longer holds
the value, which is an increment that closed, and it is built again on the first ask after the record holds the
value again.

**What made it.** Each result says three things (`MadeBy`): the rule's name and the rule's version, which are the
table's, written in `kinds` beside the rows; and the commit the result is current at, which is the view's it was
built from, and after each commit the commit the list moved it to. A reader so holds an answer it can tell from
another rule's and from an earlier commit's. A change of the rows that changes what is chained is a change of
the version, and a test of `checks` holds the name, the version and the ids of one plan together
(`reports/increment.rs`).

**What it costs**, as measured on 2026-12-17, is in [detailed design 7](07-checks.md), "The open increments a
change's radius reaches", "What it costs in time, with the ids kept": the first ask about a plan of 40
scheduled items, of 2,000, and a write that schedules 200 items at once for an increment whose ids are kept.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| V1 | Where a result that one kind defines gets its definition | written in `views` with the type names in it; handed to `views` by `kinds`, as data, when the design is put together | **Handed in by `kinds`, as data** | `views` may use only `graph`, so it cannot check a type name against the schema, and interface 14 says it holds no kind's rule. `kinds` may use `views` and `schema`. The definitions are a few names, so they stay data and not code: `views` still runs no kind's code. This settles an open point of interface 14 (section 9) |
| V2 | Where a record's neighbours come from | an in-memory copy of every link both ways, built on first ask and moved forward (reflow2's adjacency); read from the view's keys on each ask | **Read from the view's keys, with no in-memory copy, to start**; a copy is added only if the 100-at-once run or a check's speed limit asks for it | reflow2 built its copy because a link read there cost about 4 ms (measured 2026-09-11). In `graph`'s agreed layout a record's links are one short prefix scan under a bloom filter, and the properties one "get many". A whole copy of flo2.io's largest design (83,024 links) would be held in memory for every open design that asks once |
| V3 | Whether the design network is a derived result | each check builds it per run (reflow2); `views` keeps it, and the centrality and the checks that need it (islands, single points of failure, communities) read it | **`views` keeps it** | One definition of which records and links make up the network, in one place. reflow2 builds it again for each such check and for the centrality. It changes only when a member record or a coupling link is made or deleted |
| V4 | Two callers asking for the same result at once | each builds its own; the first builds and the rest wait | **The first builds and the rest wait** | The centrality is the costly one (V5); building it twice at once doubles the cost when the load is highest. A stopped or failed build keeps nothing, so a waiting caller then builds for itself |
| V5 | The centrality measure | reflow2's exact measure, unchanged (Brandes, undirected, normalized, over the design network); an approximate one | **reflow2's exact measure, dropped when the network changes and built again on the next ask**; measured on flo2.io's largest design in the 100-at-once run | Its numbers rank `propagate_from`'s reply, and an acceptance check may compare them with reflow2's. It cannot be moved forward cheaply, so it is dropped. Its cost grows with records times links: reflow2 measured about 4.3 s on 4,176 records and 24,242 links (2026-09-11). flo2.io's largest design has about 2.3 times the records and 3.4 times the links, so it may come near flo2.io's 30-second limit. That is not measured; the run measures it, and the stop signal ends a build that runs past its call's time |
| V6 | Which results there are to start | — | **Counts, the withdrawn set, the design network and the centrality; neighbours as an ask with no state**. The map of which snapshot holds which earlier content is added when the rule that needs it is brought over, as interface 4 says | They are the ones the module list, interface 4 and interface 6 name. reflow2 also kept its gap and defect findings and whole `loop_status` passes; in flo2-core those are `checks`', kept with the view they were worked out on (interface 6, section 8) |

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| A result could not be built | an ask on an empty slot | which result, and the failure met (storage failed, stopped) |
| No such result | an ask for a result `views` does not keep | which one; a fault in the build, not in any design |
| Moving forward failed | at a commit | which result; every slot is emptied and the commit stands (changed 2026-12-07) |

## 6. Threads, memory and disk

- **Threads:** none that last. A build runs on the caller's thread; moving forward runs on the writer's, inside
  the commit (interface 5, section 4). The centrality measure of a network of 512 records or more is worked out on the
  caller's thread and up to three more that end with it (since 2026-12-23, below).
- **Waiting:** a caller waits only for another caller's build of the same result on the same view (V4).
- **Memory:** a filled slot is held as long as some view holding it is held. Counts are a few numbers per type;
  the withdrawn set is a set of ids; the network is the member records and coupling links of one design, and
  beside it one number for each two neighbours that more than one link joins (added 2026-12-17); the centrality
  is one number per member record. The ids chained to a record are, for each record asked about, one
  entry for each id chained to it and each id on the way: its support at each stage and the answers held for it,
  which between them hold each link of the record's chains once (added 2026-12-17). Nothing is held for a design
  that never asks.
- **Disk:** none. `views` keeps nothing in the store; after a restart every slot starts empty.
- **Set by measurement:** whether neighbours need an in-memory copy (V2), and the centrality's cost (V5).
- **Measured with build 5, step 11 (2026-12-15):** the centrality's cost, on a design of the everyday size (9,498
  records, 83,086 links, two thirds of them a release's links to what it ships), on a four-core laptop, not
  flo2.io's box. Worked out reflow2's way it took about 9.3 s, about four tenths of it making and freeing a list
  of lists for every source. It is now worked out from one flat run of neighbours with working lists made once:
  about 3.1 s, the same numbers to the last bit, which a test holds on made-up networks. It is paid by the first
  `propagate_from` after every write that changes the network; the times of the tools are in
  [checks.md](../checks.md), section 5. Working it out on several threads would divide it by the cores, and can
  be done with the same bits (the sources worked out side by side, their shares added in the sources' order);
  that changes "threads: none of its own" above and is the owner's to decide. The owner decided on 2026-12-15 that it
  stays on one thread unless the first `propagate_from` takes over 5 seconds on flo2.io's box. Alone on that box it
  took 3.8 to 4.3 seconds that day, so it stayed on one.
- **On several threads since 2026-12-23** (build 8, step 10). With 100 callers at once, in the rehearsal on
  processors held to the box's speed and not on the box itself, one thread put `propagate_from` over its limit: 76% of
  its calls within the 5 seconds, 95% within 6.2 ([checks.md](../checks.md), section 5). A network of fewer than 512
  records is worked out on the caller's thread alone. A larger one is worked out on the caller's and up to three more,
  as many as the machine lets the program use: each takes the next run of sources (32, or fewer where what their walks
  give would take over 2 MiB), walks from each with working lists of its own, and adds what the walks gave when those of every source before
  the run have been added. So every sum is added to in the sources' order, whatever the threads do, and the numbers
  are the same to the last bit, which the test holds on one, two, three and seven threads. The stop signal is asked by
  the caller's thread, and ends them all. Timed by hand on a network the size of the everyday design's, on the test
  machine: 6.6 s on one thread, 3.2 on two and 1.6 on four. Added walk by walk instead of run by run, four threads
  went in step and took 1.9. A record's place is held in 16 bits where the network has fewer than 65,535, which took
  an eighth off the time on four threads whose processors had other work.
- **Fewer walks, and shorter ones, since 2026-12-23** (build 8, step 10). Sampled under the load, the measure was a
  quarter of all the program did. It is still reflow2's, to the last bit; three things in how it is worked out changed.
  *A record's neighbours are kept as sets of 64 places*, and so is what a walk has reached: of the links at a record a
  walk wants only those that lead one step on, or one step back, and one look at two sets leaves out the rest, 64 at a
  time. *A record linked to one other is no source of its own*: the walk from the other gives every record the same,
  added up in the same order, but for the other itself, whose share is added up again from its neighbours'. On the
  design of the largest one's size a quarter of the records are linked to one other. Such a walk is kept until the
  last record that needs it has had it, in at most 40 MiB for the whole process, however many designs' measures are
  worked out at once; where there is no room it is made again. The test holds the numbers to reflow2's own way with no
  room, with little and with all it needs.
  *Nor is a record with the same neighbours as the one just before it* (2026-12-24), as files of one release are: neither
  lies on a path of the other's walk, and their first neighbour reaches the one or the other at the same place in the
  order, so the walk of the one before is its own, as it is. Where another record stands between the two in that order,
  sums would be added up in another order and last digits could move, so each then has a walk of its own.
  This takes the place of the 16-bit places above: a set names its 64 places in 12 bytes, whatever the network's size.
- **A result its user keeps (added with build 5, step 11):** a slot per name beside the four, holding what a
  user of `views` worked out from the view (`checks`' finding sets, interface 6, section 8). `views` neither
  reads nor moves it: the state of the next commit starts with none.

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| `graph.rs`: the derived memo, dropped whole on any write | replaced by one slot per result, moved forward by the list of changes |
| `graph.rs`: the adjacency | not carried, to start (V2) |
| `graph.rs`: the type index | not here: `graph` keeps "which type has this id" as a key (decided 2026-12-02) |
| `graph.rs`: the kept whole results and gap and defect findings | not here: `checks` (interface 6) |
| `graph.rs`: the build counters (`betweenness_builds` and the rest) | kept as one build counter per result, for tests (section 8) |
| `detect.rs`: `discontinued_ids` | its meaning kept, from the definition handed in (V1); moved forward instead of a scan of every decision |
| `structure.rs`: the design network, its member types and the review-record prefix | the building kept, the member types and prefix handed in as data (V1, V3). Its sorted order of records is kept, because the finding of communities breaks ties by it |
| `graphalg/betweenness.rs` | kept unchanged (V5) |
| `graphalg/graph.rs`, the network the algorithms run on | the part the network and centrality need |

## 8. Tests

The planned checks of interfaces 5 and 14 run against `views` on `graph`'s stand-in design, with nothing real below it
(since 2026-12-23; on `graph` with the in-memory store until then), and on `graph` over RocksDB
(`crates/host/tests/tested_alone.rs` reads which files name nothing real). `tests/the_real_design.rs` holds the
stand-in and the real design in memory to one behaviour: after each of 60 commits of the same random writes, on six
seeds, `views` gives the same answers on both and has built each result as often. `tests/a_design_that_fails.rs` holds
what no real design in memory can be asked for: a read that fails at a commit or an ask, for each result; a commit with
no list; a view with no place for the state; a design already put together; and what a user keeps with a view. Its own
tests:

- after any random sequence of batches, each held result equals the same result built fresh from the view (the
  check interface 5 asks for), for counts, the withdrawn set and the network;
- a result asked twice on one view is built once (by its build counter), and a design never asked builds none;
- two callers asking at once on one view: one build;
- a stopped build fills nothing, and the next ask builds;
- the centrality equals reflow2 0.105.0's on a sample design; and, bit for bit, reflow2's own way of working it
  out on made-up networks, in at most two thirds of its time (added with build 5, step 11; the time is run by
  hand in a release build);
- a result kept by a user is answered on a later view of the same commit and gone after a commit (added with
  build 5, step 11; held where it is used, by `crates/host/tests/reads_do_not_grow.rs`);
- the network's records come out in the same order in two runs, so the communities found from it do too;
- with the `stand-in` feature: over a view of a real design the stand-in answers the network, the centrality measure
  and the counts that `Views` answers on that view; it builds the network and the measure once; a count is counted
  once, and one it was given is answered as given; the withdrawn set is what it was told, and a kept result is the
  first kept; and a result that cannot be built, for want of a definition or because the reader is stopped, fails
  the ask by name (added 2026-12-16);
- given what withdraws a record, the stand-in works the withdrawn set out from its reader once, answers what `Views`
  answers on the same view, counts the ids it was told as well, and fails the ask by name when the build fails or
  is stopped (added 2026-12-16);
- given the definitions of `kinds`, the stand-in for the results a module holds answers the built reading of a component
  and whether a record is withdrawn as `Views` registered with them does (`crates/kinds/tests/the_real_design.rs`; added
  2026-12-23);
- on `graph`'s stand-in reader, with no store and no open design (unit tests in `state.rs` and `discontinued.rs`,
  added 2026-12-16): the withdrawn set built from a made-up design; the set moved forward by a list written by hand
  equal to the set built fresh from the reader after; every slot built once and held; a state moved forward equal
  to one built fresh, with the network kept or dropped as the list says; a read that fails failing the build, or
  the moving forward, by name with the storage failure's words, and filling no slot; and a stopped reader building
  nothing, the centrality measure ended before its first source with no read made;
- when the network is kept (added 2026-12-17). On `graph`'s stand-in reader and made-up names (unit tests in
  `network.rs`): the links that join two records are counted as the network is built, a coupling type named
  twice read once; a list of each kind that leaves the network as it was keeps the same network and the same
  counts, nothing copied and nothing read; a link made or deleted between two neighbours changes their count and
  keeps the network until the last goes; and a list that changes the network, or may have, drops it. In
  `state.rs`, after any sequence of lists: a network kept is the one held, equals the one built fresh from the
  design after with its counts, its counts are the test's own, and the measure kept with it equals one worked
  out fresh bit for bit; it is kept exactly when the list makes or deletes no record of it and leaves the fresh
  network the same; and no list reads anything. On 40 generated sequences of 119 lists each, as run on
  2026-12-17: 4,760 lists, the network kept over 3,581 and dropped by 1,179, of them 147 dropped in doubt with
  the network the same; 581 kept with a count changed; 2,563 kept over a list that made or deleted a coupling
  link, 527 with one made the other way, 502 of a second type, 204 from a record to itself, 407 with one link
  taken away and another put; 3,390 lists on a design with one id under two member types; 16,425 scores
  compared bit for bit. Through real commits on both stores (`tests/list_of_changes.rs`): the test of the
  counts, the network and the measure now holds the network built again exactly when its list made or deleted
  a record of the network or left the fresh network different (284 commits kept it, 40 of them over a coupling
  link made or deleted, and 344 built it again), and with the `stand-in` feature the measure bit for bit; and a
  second test, with every record there from the start, writes only links between four requirements and three
  functions, of the type that says a function satisfies a requirement, of another type, the other way, between
  requirements, and from a review record and a record of a type left out (627 commits on each store: the
  network kept at 376, each over a coupling link made or deleted, and built again after 251; 602 commits left
  two records joined by several links and 600 by one each way);
- the ids chained to a record (added 2026-12-17). On `graph`'s stand-in reader and a table of made-up names (unit
  tests in `chains.rs`): a result is built in 1 + 3s + 2c asks, every one for the links into an id, and says the
  rule's name, its version and the commit; an id on the way is chained only where a row starts; a link made or
  deleted changes one held answer and reads only what a build would ask of the ids that are new, and a deletion
  reads nothing; a result is let go when its record is deleted or no longer holds the value, and a change of
  another property keeps it; the state holds a result for each record asked about and moves each with the rest; a
  read that fails or is stopped fails the build or the moving forward by name and holds nothing; and after any
  sequence of lists a result changed in place equals one built fresh, as its ids, its supports and its held
  answers, on 40 generated sequences of 89 commits each (5,606 results compared as run on 2026-12-17: 1,618
  changed in place, 844 times an id gained and 729 times lost, 743 results let go, whole chains made 963 times
  and deleted 829). Through real commits on both stores (`tests/list_of_changes.rs`): after any sequence of
  batches the ids held for each open increment equal those read by the test's own reading of every link, say the
  commit of the view, and are answered with no read and no build when the commit named nothing of their record
  (1,171 results compared on each store, 1,036 of them held from the commit before and 138 of those changed, 112
  built on the ask). With the `stand-in` feature: over a view of a design, after three commits, the stand-in
  given the table answers the result `Views` built before them and changed in place since, the same in
  everything it holds and in what made it; and given no table, or a stopped reader, the ask fails by name;
- the crate's sources name no module but `graph`. Its tests alone may name `schema`, and only as `schema::the_schema()`, to open a design (added 2026-12-15: `graph` is handed its schema). Its tests also turn on `graph`'s `stand-in` feature (added 2026-12-16), which is the same module and names no other.

## 9. Changes this asks of interface 14

1. **Section 7, "who writes a result that only one kind needs":** settled by V1. Made: moved to section 6, and
   section 1 now says that `kinds` writes the definitions and `tools` hands them to `views` when it attaches the
   derived results (uses the module list already allows).
2. **Section 2, the asks:** Made: "the design network" (V3) and "the withdrawn set" added, and the counts named
   (records per type, links per type).
3. **Section 7, "the whole list of derived results":** settled to start by V6. Made: listed as decided, with the
   snapshot map still added when its rule is brought over. (Later the same day, with detailed design 6, choice K3,
   the owner agreed that the snapshot map is not needed: a record's snapshots are read by an indexed property.)

None changes what interface 14 already promised. All three were made on the owner's word of 2026-12-05.

One change to interface 3 came from building build 3, on the owner's word of 2026-12-07: a view can be asked
whether its stop signal is raised, so that the centrality build, whose count of pairs reads nothing, stops between
sources (choice V5).

With the ids chained to a record (2026-12-17), made: section 1 names the result and the table `kinds` writes;
section 2 holds the ask, what the stand-in does given the table, and that the kept results of one view answer
seven asks; section 8 holds its checks; and sections 9 and 10 list the names and how each function is called.

## 10. Left for the owner

From 2026-12-17, with the ids chained to a record, which was designed and built on the owner's rule of 2026-12-16
that a limit a design states is addressed and not accepted:

- **That the ids chained to a record are kept by `views` and changed in place** is put to the owner with the pull
  request that holds it. The other ways weighed are in [detailed design 7](07-checks.md), "The open increments a
  change's radius reaches", "What was weighed and not taken".
- **Whether the four older results say what made them too.** The ids chained to a record say the rule's name, its
  version and the commit they are current at. Giving the counts, the withdrawn set, the design network and the
  centrality measure the same three is a change to what each of their asks answers, and to the slot for a result
  a user keeps, and is the owner's to decide: it is not made here.

Of the choices of 2026-12-05 nothing is left. The owner ruled that day and took each recommendation:

1. **V1:** the definitions a kind owns are handed to `views` by `kinds`, as data.
2. **V2:** neighbours read from the view's keys, with no in-memory copy, to start.
3. **V3:** the design network kept by `views`, for the centrality and the checks.
4. **V4:** one build per result per view; other callers wait for it.
5. **V5:** reflow2's exact centrality, dropped when the network changes; its cost on the largest design measured
   in the 100-at-once run.
6. **V6:** counts, the withdrawn set, the network and the centrality to start.
7. **Section 9:** the three changes to interface 14, made.

Building build 3 raised four more points, and on 2026-12-07 the owner took each recommendation: a view can be asked
whether its stop signal is raised (interface 3); a failure moving one result forward empties every slot (section
3); the network's definition names its member types; and every definition is written in `kinds`' definitions
unit.
