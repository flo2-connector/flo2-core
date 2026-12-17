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

One crate, `views`, with one optional part, built for tests only: the stand-in for the kept results
(`stand_in.rs`, behind the `stand-in` feature; added 2026-12-16).

| File | Holds |
|---|---|
| `lib.rs` | the public types below; registering as the in-step consumer |
| `state.rs` | the state `graph` attaches to a view: one slot per result, each empty or holding the result as of that view's commit; and moving every held slot forward by a list of changes, or dropping it, each result by the step its own file holds (corrected 2026-12-16: this table listed a file `forward.rs`, which the code never had) |
| `neighbours.rs` | a record's neighbours, read from the view (choice V2) |
| `counts.rs` | records per type and links per type |
| `discontinued.rs` | the set of records a rule says are withdrawn, from the definition `kinds` hands in (choice V1): built, and moved forward, from any reader (since 2026-12-16) |
| `network.rs` | the design network, from the definition `kinds` hands in (choice V3); and a network of any other definition, built on the ask and not kept (`Network::build`, public since build 5 step 7, for `checks`' network of a design's parts; from any reader since 2026-12-16) |
| `centrality.rs` | reflow2's betweenness centrality over the design network: its numbers to the last bit (choice V5), worked out without its lists made anew for every source (build 5, step 11) |
| `stand_in.rs` | with the `stand-in` feature only: a stand-in that answers the kept results over any reader, for the tests of a module that reads them (section 3; added 2026-12-16) |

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

What `graph` attaches to each view, without reading it, is `ViewsState`, and it is private to `views` (corrected
2026-12-16: the table above listed it as public). Interface 14, section 9, lists every public name.

```mermaid
flowchart TB
  readers["kinds, checks, search, tools"]
  kinds["kinds: definitions, once"]
  subgraph vw["views"]
    state["state.rs: one slot per result"]
    fwd["state.rs, with each result: move forward or drop"]
    res["counts, discontinued, network, centrality"]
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
| The design network | the link types that couple records (reflow2's fixed list of the links a change's spread walks, in its `nodes.rs`; CONTAINS is not one), the record types that are members (every type of the schema but reflow2's list of those left out: Project, DesignEpoch, TemporalFact, Snapshot, ChangeEvent, DimensionAssessment, DimensionObservation, Fragment, DriftEvent), and the id prefix of review records left out (`decision:ack:`) | the definitions unit of `kinds` (detailed design 6), from the same list of coupling links the unit "typed links and their review" keeps for a change's spread |

Changed on the owner's word of 2026-12-07, while building build 3. The network's definition names its member
types; it said "the record types left out", which `views` could not use, because it may use only `graph` and
`graph` lists no record types (section 7 already said "the member types"). Both definitions are written in `kinds`'
definitions unit, as detailed design 6 lists it; the table said the decision unit and the typed-links unit.

### The state, and building a result

`ViewsState` has one slot per kept result. A slot starts empty. The first ask on a view builds the result from that
view and fills the slot; every later ask on the same view reads it. A design that is never asked for a result pays
nothing, and opening scans nothing (interface 14, rule 3).

Two callers asking for the same empty slot on one view: the first builds, the others wait for it (choice V4). A
build that is stopped or fails fills nothing, and the next ask builds again.

### Moving forward at each commit

`graph` calls `views` with the list of changes, the view before, the view after and the state before. For each
slot that holds a result:

| Result | Moved forward how | Cost on the writer's path |
|---|---|---|
| Records per type, links per type | each created entry adds one, each deleted entry takes one away | one step per entry |
| The withdrawn set | for each entry that names a record of the withdrawing type, or a link of the withdrawing link type, the records it names are looked at again through the view after | a few reads per such entry |
| The design network | kept if no entry creates or deletes a record of a member type or a link of a coupling type; otherwise dropped | one look per entry |
| Centrality | kept or dropped with the design network | none |

An empty slot stays empty. "Everything may have changed" empties every slot (interface 5, rule 7). A slot whose
moving forward fails empties every slot, and the failure is reported naming the result; the commit stands
(interface 5, rule 2), and each result is built again on its next ask. An in-step consumer answers `graph` with a
state or a failure, not both (interface 5, section 5), so one slot cannot be emptied while the others are kept.
(Changed on the owner's word of 2026-12-07; it said that only the failing slot is emptied.) `views` reads
through the views it is handed and writes nothing (interface 14, rule 5).

### The asks

| Ask | Answered by |
|---|---|
| A record's neighbours | reading the view's links out of and into the record, through `graph` (choice V2). Holds no state |
| A count | the counts slot: records of one type, or links of one type |
| The withdrawn set, or whether one record is withdrawn | the withdrawn slot |
| The design network | the network slot (choice V3) |
| The centrality measure | the centrality slot, built from the network slot |

**The kept results of one view (added 2026-12-16).** `Views::of` answers, for a view, one value (`KeptOf`) that
holds `Views` and that view and answers the trait `Kept`: a count, whether a record is withdrawn, the design
network, the centrality measure, and the slot for a result its user keeps, each asked with no view. Each is the ask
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

**Whether one record is withdrawn, asked after a write.** Designed on 2026-12-17 and built with the eighth step of
the increment "increments have teeth". The definition of what withdraws a record (`Withdrawn`) offers to other
modules the reading it moves the set forward with: `Withdrawn::is_withdrawn_in`, handed a reader and a record's id,
answers whether a record of the withdrawing type that holds the accepted value links to it by the withdrawing link
type. It asks once for the links of that type into the record and reads the record at the other end of each. It
builds nothing and keeps nothing. `checks` asks it, of the definition `kinds` gives, for a function a write left
built with nothing behind it ([detailed design 7](07-checks.md), "A function built with no requirement behind it"),
where building the set would be a scan. The function is made public and nothing else of `views` changes: the kept
set is still built by asking it of each record and moved forward by asking it of each record a commit may have
changed, so there is one function for whether a record is withdrawn and not two. A test holds that on the stand-in
designs of `discontinued.rs`: the function and the built set answer the same, record by record, and one ask reads
one ask for the links and one record for each link. The seventh step of the same increment, built beside this one
and merged before it, makes the same function public for its own reading after a write. The step merged second finds
it public and changes nothing in `views`.

**How `views` reads (added 2026-12-16).** Every function of `views` that builds a result or moves one forward takes
the read asks of `graph` as a trait (`&dyn graph::Reader`) and no view: the four slots of `ViewsState` (the withdrawn
set, a count, the network, the centrality measure, which asks the reader whether it is stopped), the state moved
forward by a list, and the withdrawn set's own building and moving forward. The network and the counts already read
this way. So each is tested alone against the stand-in reader `graph` ships, with a read made to fail or the reader
stopped, and with a list of changes written by hand. Two places still name the real view, and each needs it:

- **The asks of `Views`** (`is_withdrawn`, `count`, `network`, `centrality`, `kept`, `keep`) take a view, because
  the state is attached to it: only a view of `graph` can have a state attached, and every copy of that view, and
  the next commit, then sees it.
- **The consumer `graph` calls at each commit** is handed the view before and the view after, in a call whose
  shape is `graph`'s (interface 5, section 5). It hands the view after on to the moving forward as a reader.

Nothing a caller sees changed: no public name took another argument, and each result is built by the same reads in
the same order.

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

- **Threads:** none of its own. A build runs on the caller's thread; moving forward runs on the writer's, inside
  the commit (interface 5, section 4).
- **Waiting:** a caller waits only for another caller's build of the same result on the same view (V4).
- **Memory:** a filled slot is held as long as some view holding it is held. Counts are a few numbers per type;
  the withdrawn set is a set of ids; the network is the member records and coupling links of one design; the
  centrality is one number per member record. Nothing is held for a design that never asks.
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
  that changes "threads: none of its own" above and is the owner's to decide.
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

The planned checks of interfaces 5 and 14 run against `views` on `graph` with the in-memory store. Its own tests:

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
- on `graph`'s stand-in reader, with no store and no open design (unit tests in `state.rs` and `discontinued.rs`,
  added 2026-12-16): the withdrawn set built from a made-up design; the set moved forward by a list written by hand
  equal to the set built fresh from the reader after; every slot built once and held; a state moved forward equal
  to one built fresh, with the network kept or dropped as the list says; a read that fails failing the build, or
  the moving forward, by name with the storage failure's words, and filling no slot; and a stopped reader building
  nothing, the centrality measure ended before its first source with no read made;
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

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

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
