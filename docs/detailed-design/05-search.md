# Detailed design 5: `search`

**Status: agreed by the owner on 2026-12-05** ("Yes, agree with the 7 choices and 6 interface changes", to every
recommendation of section 4 and the changes of section 9). It is the fifth of the thirteen detailed designs
([the order](README.md)). It says how `search` keeps [interface 15 (text search)](../interfaces/15-text-search.md),
and how it takes part in [interface 5 (list of changes)](../interfaces/05-list-of-changes.md) as the one consumer
that follows behind, on top of `graph` and `views` as their detailed designs ([3](03-graph.md), [4](04-views.md))
were agreed.

**Built:** `search` holds code, since build 3 of 8.

It is built on those documents; on the `search` entry of the [module list](../modules.md); on interface 4,
sections 7 to 9 (the near-match check); and on reflow2 0.105.0's `foundation/text.rs` (the index over Tantivy),
`foundation/store/engine/fulltext.rs` (search, rebuild and the index's voucher), `search.rs` (what a hit carries)
and `reflow2-mcp/src/tools/capture.rs` (the near-match check), all read as source, and on Tantivy 0.26.2's own
source for the two points marked so below (read again in 0.27.0, the release used: see the correction under
section 4).

## 1. What `search` is for

Full-text search over the prose of one design's records, ranked by BM25, kept in step with the store from each
list of changes without the writer waiting for it. It holds no rule about any one kind of record.

It provides interface 15. It uses `graph` (interfaces 3 and 5) and `views` (interface 14).

## 2. Its parts

One crate, `search`, with one optional part, built for tests only: the stand-in for the one ask a kind makes
(`stand_in.rs`, behind the `stand-in` feature; added 2026-12-23). It depends on Tantivy (choice T1).

| File | Holds |
|---|---|
| `lib.rs` | the public types below; registering as the consumer that follows behind |
| `index.rs` | one design's Tantivy index: the document shape, reading a query, committing with the commit number (from reflow2's `text.rs`) |
| `follow.rs` | taking lists in: the worker, catching up before an ask, confirming to `graph` (choices T3, T4); apart from those, which records the lists name, and replacing or removing each one's document from any reader (since 2026-12-16) |
| `rebuild.rs` | building the index again from a view, when it cannot be trusted (choices T2, T7); apart from that, writing every record with full-text properties to the index from any reader, and counting the records that belong in it (since 2026-12-16) |
| `hits.rs` | a search: hits in order of score, each with its record and its linked records (choice T6), read from any reader (since 2026-12-16) |
| `near.rs` | scoring text against the committed records with the batch's own records counted (choice T5) |
| `stand_in.rs` | with the `stand-in` feature only: answers the same ask over any reader, with no index, for the tests of `kinds` (section 3; added 2026-12-23) |

The public types:

| Type | What it is |
|---|---|
| `Search` | the consumer registered with an open design, holding its index and the definitions it was handed |
| `Definitions` | what `kinds` writes and `tools` hands in once, as data: the link types a hit's linked records are read along, how many at most, and every record type the schema declares, which a rebuild reads through (choice T6; the third said here 2026-12-16, in the code since 2026-12-07) |
| `Hit` | a record's id and type, its score, the record as read through the view, and its linked records |
| `SearchResult` | the hits, the ids the index named that the view does not hold, the limit, and how many records were searched |
| `BatchRecord` | a record of the open batch, given to `near.rs` as its type, id and full-text values |
| `ReadsAlike` | a trait: the one ask a kind makes, which records read like a text. `Search` answers it, and so does the stand-in (added 2026-12-23) |
| `SearchError` | the failures of section 5 |

```mermaid
flowchart TB
  tools["tools: search_design; attach, once"]
  kinds["kinds: the near-match check"]
  subgraph sr["search"]
    hits["hits.rs: hits, records, linked records"]
    near["near.rs: score with the batch counted"]
    follow["follow.rs: take lists in, catch up"]
    rebuild["rebuild.rs: build from a view"]
    idx["index.rs: one Tantivy index per design"]
  end
  gr["graph: views, lists of changes"]
  vw["views: neighbours, counts"]
  disk["the index directory, beside the store"]
  tools --> hits
  kinds --> near
  hits --> follow
  near --> follow
  follow --> idx
  rebuild --> idx
  gr -- "a list is ready" --> follow
  follow -- "confirmed up to N" --> gr
  hits --> vw
  hits --> gr
  idx --> disk
```

## 3. How each ask is carried out

### Attaching, once

When `tools` puts a design together, it hands `search` the definitions `kinds` wrote and the place of the design's
store, which `host` hands `tools` with the store (interface 7, section 3; added 2026-12-07, on the owner's word; a
store opened for reading only keeps its index in memory). `search` opens the index kept beside the store (choice
T2), reads the commit number its last commit carried,
and registers with `graph` as the consumer that follows behind, from that commit number (interface 5, section 3).
`graph` then holds for it every list after that number. Opening reads no record (interface 3, rule 10).

The definitions are data, fixed for the life of the open design:

| Definition | What it says | Written by |
|---|---|---|
| A hit's linked records | the link types they are read along (reflow2's review relations and DECOMPOSES), and at most 8 per hit | the unit "typed links and their review" of `kinds`, which keeps the review relations |
| The record types | every record type the schema declares: what a rebuild reads through and choice T7 counts (added 2026-12-07, on the owner's word) | `kinds`' definitions unit, which may use `schema` |

Both are written in `kinds`' definitions unit, as detailed design 6 lists it, beside `views`' definitions, and the
review relations are kept there (added 2026-12-07, as [detailed design 4](04-views.md) was corrected that day); the
table said the typed-links unit.

### Taking a list in

`graph` tells `search` a list is ready (detailed design 3, choice G6). The worker (choice T3) takes in every list
of that design that is ready, in order:

1. It reads the newest view.
2. For each entry: a record created or changed, of a type that has full-text properties, has its document
   replaced by one built from the record as the newest view holds it; a record deleted has its document removed;
   link entries are passed over. A record the newest view no longer holds is removed.
3. It commits the index once, carrying the newest view's commit number, the design's id, the full-text mark and
   the document format (choice T2).
4. It confirms that commit number to `graph`, which may then drop the lists up to it (interface 5, rule 6).

Reading through the newest view, and not the view of each list, means the index never holds a record as it stood
at a commit between two lists. An index taken in this way may be ahead of an older view; section 3, "Search",
says how that is kept from showing.

"Everything may have changed", a commit number the store does not know, or an index that cannot be trusted at
open, is a rebuild: every record of every type with full-text properties is read through the newest view, the
index is cleared and written, and committed as in step 3. The rebuild is reported (interface 5, rule 7).

### Catching up before an ask

Asked on a view at commit number N, `search` first makes sure its index is at N or later. If the worker has not
got there, the caller's thread takes the ready lists in itself, under the same lock as the worker, so the two never
do it twice (interface 5, rule 5).

### Search

The handler of `search_design` gives a view, the words, an optional record type and a limit.

1. Catch up to the view's commit number.
2. Read the words as reflow2 does: split by the analyzer the text field uses (Tantivy's default: split on what is
   not a letter or digit, drop tokens over 40 bytes, lower case), one term per token, any term enough to match,
   ranked by BM25. Nothing is read as query grammar, so a colon or a parenthesis is only text. Words with no token
   in them match nothing, and that is no hits, not a failure.
3. Take the top hits up to the limit, of the type if one was given. Every search also requires the design's id,
   as reflow2's does (choice T2, changed 2026-12-07). Among equal scores, hits are in order of record id, then type:
   when the hit at the limit is tied with one beyond it, more are collected until the tie is passed, so which tied
   hits are kept never depends on the order documents were written in (decided 2026-12-07).
4. Read each hit's record through the view. One the view does not hold goes in the result's `stale` list, as in
   reflow2; when the index is ahead of an older view this is where a record deleted after it shows.
5. Read each hit's linked records from `views` (choice T6), along the link types handed in, at most 8, outgoing
   first, then by link type, then by id, as reflow2 orders them.
6. Answer the hits, `stale`, the limit, and how many records the index searched.

If no hit came back, the count of documents is compared with the count of records of the types with full-text
properties, which `views` keeps (detailed design 4, choice V6). If they differ the index is rebuilt and the search
asked again, and the rebuild is reported (choice T7).

### Records that read like this text

`kinds`' near-match check gives a view or a batch, the text, and the batch's own records of types with full-text
properties (`BatchRecord`). `search` catches up to the batch's base commit and scores the text against the
committed records with the batch's records counted as if they were in the index, and scores the batch's records
the same way (choice T5). Each of the batch's documents is counted as holding the design's id, and given that
term's weight, as reflow2's committed one was (added 2026-12-07). It answers both, each hit marked as committed or
from the batch, in order of score; among equal scores the committed before the batch's, then by record id and type
(added 2026-12-07). The
check's rule (half the new record's own score, 12 hits asked, 6 reported, 12 words at least, which match may
refuse) stays in `kinds`, as interface 4 says.

### Has the index confirmed the last commit

Asked by `tools` when it takes a design apart: the worker takes in what is ready, and the answer is given when
the commit number confirmed equals the store's last.

### How `search` reads (added 2026-12-16)

The work that only reads is apart from the work that follows the design, and takes the read asks of `graph` as a
trait (`&dyn graph::Reader`) and no view:

| The reading | Where | What it is given |
|---|---|---|
| Every record of every type with full-text properties, written to the index (the reading of a rebuild) | `fill`, in `rebuild.rs` | a reader, the call's stop signal if it has one, the record types, an open writer |
| How many records belong in the index (choice T7) | `searchable`, in `rebuild.rs` | a reader, for which types have full-text properties; the kept results of one view (`&dyn views::Kept`), for the counts; the record types |
| Which records the lists name, each once | `touched`, in `follow.rs` | the lists |
| Each record named replaced from the newest view, or removed (step 2 of taking a list in) | `replace`, in `follow.rs` | a reader, the records named, an open writer |
| Whether the index's last commit was made for this design, format and full-text mark (choice T2) | `check`, in `follow.rs` | what the last commit carried, the design's id, a reader |
| Each hit's record and its linked records, and the stale ids (steps 4 and 5 of a search) | `read_hits`, in `hits.rs` | a reader, the results of `views`, for the linked records, what the index found, the definitions |

None of them commits the index: `fill` and `replace` write to a writer their caller opened, and a read that fails
or is stopped part-way fails them with that failure, unchanged; the caller then returns before its commit and lets
the writer go, so the index keeps what its last commit held. A search itself, and taking a list in, also take the
view they only read as a reader. All six are private to `search`. Each is tested against the stand-in reader
`graph` ships, and `searchable` against the stand-in for the kept results that `views` ships, with a read made to
fail or the reader stopped, an index in a folder of its own, and lists written by hand.

**What `search` follows and asks (2026-12-23).** Until this day `search` held `graph`'s open design and `views`' own
`Views`, and 11 of its 12 functions needed one. What it asks of the two is now taken as traits each of them states:

- **The design followed** is a `graph::TellsFollowers`: its id, registering with a bell, its newest view, and the
  commit number confirmed. The newest view is a `graph::CommitView`: the read asks, and the lists after a commit
  number. `Search::attach` takes any design that answers the first, keeps a handle of its own on it, and lets that go
  with `let_go`.
- **The results of `views`** are a `views::Results`: the counts of the newest view, for choice T7, and a hit's
  neighbours.
- **The ask "search"** takes a `graph::CommitView`, of which only the read asks are used: a batch, which holds what the
  index does not, cannot be handed in.
- **A rebuild** looks at the call's stop signal itself, before each record it pulls, as a view with a signal around it
  does; until then it put the signal around a copy of the view.

`graph`'s open design and `Views` answer them in the program, so no caller changed; the stand-ins the two modules ship
answer them in the tests.

**The ask of a kind, and its stand-in (2026-12-23, on the owner's word).** `kinds` asks one thing of `search`: which
records read like the text of one about to be written. It takes whatever answers the trait `ReadsAlike`, which `Search`
does by its own function of the same name. `StandInSearch` answers it in a test. It has no index: at each ask it reads the
records of the types it was told through the reader it is handed, puts the batch's own in the place of the committed ones
they replace, and works BM25 out over them with the index's two constants, its words and the weight the design's own id
adds to every score. It differs from an index in three things, each because it reads and an index remembers:

- a committed record the batch wrote again is weighed by its new words, where an index has the old ones until the commit;
- a record the batch deleted is not named, where an index names it until the commit (`with_alike` names one, for a test of
  what a kind then does);
- the length of a text of more than 40 words is not rounded, so scores there differ a little.

It can be told to fail at each ask, and to report that an index was built again.

One thing follows from the read asks and is shown by a test, not changed: a stop signal ends a stream, and taking a
list in reads each record by its type and id, with no stream. So a stopped reader does not end a list being taken
in. A rebuild, which reads streams, does end.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

**Corrected on 2026-12-07, on the owner's word:** reflow2 0.105.0 builds with Tantivy **0.27.0** (its `Cargo.lock`;
it moved to 0.27 at v0.86.0), not 0.26, which was misread; 0.27.0 is also Tantivy's latest release. Choice T1, the
release reflow2 0.105.0 builds with, stands, and `search` is built on 0.27.0.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| T1 | Which library holds the index | Tantivy, the release reflow2 0.105.0 builds with (0.26); Tantivy's latest; SQLite's full-text tables; BM25 written over the store's own keys | **Tantivy 0.26, with reflow2's document shape and analyzer unchanged**; a newer release is a later step of its own, after the acceptance check passes | Interface 15's check asks for the same hits in the same order as reflow2 for real designs. Only the same library, analyzer and document shape give the same scores. The order the full-text values are joined in does not change a score, so schema's sorted names (choice S4) cost nothing here. *Changed 2026-12-23:* the index keeps no word's position, which reflow2's does; no score reads one (section 6, "What merging costs") |
| T2 | Where the index is kept, and how it knows it matches the store | reflow2's voucher (a random anchor written into the store, a voucher in the index's commit, a separate file saying what fields it was built over, and a trust record in memory); the commit number, carried in each index commit | **One index per design, in its own directory beside the design's store (in memory for the in-memory store). Each index commit carries the commit number it is at, the design's id, the full-text mark and the document format.** At open, if all four match, the lists after that number are replayed; anything else is a rebuild, reported | Interface 5 already keeps every list until the index confirms it (rule 6), so the commit number is all the index needs to know where it stands. A store restored from an older backup holds commit numbers behind the index's, which interface 5 rule 7 turns into a rebuild. It replaces reflow2's voucher, store anchor, trust record and built-over file. One index per design drops reflow2's design-id field from each document, which changes no score. *Changed on the owner's word of 2026-12-07:* the field is kept, and every search requires it, as in reflow2. It changes every score by the weight of a term every document holds, ln(1 + 0.5 / (N + 0.5)) for N documents, and that was the only difference in score from reflow2 on flo2.io's 82 designs |
| T3 | When lists are taken in | only before an ask; a thread per open design; one worker thread for the process, and before an ask | **One worker thread for the process, taking in each design's ready lists together with one index commit; and on the caller's thread before an ask if the worker is behind.** The number of workers is set by the 100-at-once run | Only before an ask, a design written and never searched would pile up lists to the 1,000 limit and then rebuild (decided 2026-12-05, choice G7). A thread per design does not scale with many open designs. An index commit writes to disk, so taking several lists in under one commit is the saving reflow2 could not have, because it committed on every write |
| T4 | The index's writer | held for the whole time a design is open, with Tantivy's default threads (reflow2: a 50 MB budget, which Tantivy splits over 3 indexing threads, for every open design); opened only while lists are taken in, with one indexing thread | **Opened only while lists are taken in or a rebuild runs, with one indexing thread and reflow2's 50 MB budget to start**; the budget and the cost of opening a writer are measured in the 100-at-once run | With one worker (T3), at most one writer is open at a time, so the budget is held once and not once per open design. The writer's budget is already a point the 100-at-once run reads (decided 2026-12-02). Tantivy's thread count is read from its source (`Index::writer`, 0.26.2) |
| T5 | How the near-match check scores a record that is not in the index | write the batch's text into the index before the check (reflow2); a fixed score threshold; a throwaway index in memory; score with the batch's records counted in the BM25 statistics | **Score with the batch's records counted**: the search runs on the committed index with statistics that add the batch's records (documents, tokens, and which terms they hold), and each batch record is scored with the same weights. Tantivy offers this as a published hook (`Bm25StatisticsProvider`, read in 0.26.2's source) | The index holds committed records only (interface 15, section 2), so reflow2's way cannot be kept, and a refused write would leave its text behind. reflow2 measured one topic scoring 4.48 and 35.75 for two phrasings, so no fixed threshold works; the check compares with the new record's own score, which this keeps. A throwaway index's scores do not compare with the main one's. This settles an open point of interface 15 (section 7) |
| T6 | What a hit carries, and where its linked records come from | `search` fills every field reflow2's hit has (name, excerpt, status, kind, age and what overturned it, the route a failed route was to, the design a reference stands for); `search` gives the record and its linked records, and the handler in `tools` shapes the rest | **`search` gives the id, type, score, the record as read through the view, and the linked records from `views` along the link types `kinds` hands in; the handler shapes the rest**, with `kinds` where a field is a kind's rule | Each of the other fields is a rule about one kind of record (an age reads a claim's dates and its INVALIDATES links; a failed route and a reference are kinds of statement and record), and `search` may use only `graph` and `views`. Linked records come from `views` as interface 15, rule 4, says, so a hit costs no link scan of its own |
| T7 | A search that finds nothing, from an index that does not hold what the store holds | refuse, naming both counts (reflow2, which rebuilds at open and refuses after); rebuild and search again | **Rebuild from the view and search again, reported**; the call's stop signal ends a rebuild that runs past its time | reflow2 compares counts only on an empty result, because "nothing matched" is the answer a caller acts on. Here the counts come from `views` at no scan, and a rebuild is the one path interface 5 (rule 7) allows, so the caller gets an answer and not a refusal |

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| Rebuilt | a catch-up or a search found the index could not be trusted | none to the caller: reported beside the answer, with why (the lists it needed were dropped, the store did not know its commit number, the full-text mark changed, or the counts differed). In `search_design`'s reply this is `index_rebuilt`, one sentence for each rebuild, present only on the answer whose ask rebuilt (named on the owner's word of 2026-12-07; interface 10, section 8) |
| The index could not be read | at open | none to the caller: the directory is set aside and the index rebuilt, as reflow2 does, and reported |
| The index is held by another program | at open | a refusal naming the directory: another program is writing this design's index, and it is never taken from it |
| Storage failed, or stopped | any read, or a rebuild | the failure, unchanged; a stopped rebuild keeps nothing, and the next ask rebuilds |
| The index failed to take a list in | the worker | none to a writer (interface 15, rule 6): the index is marked untrusted, and the next ask rebuilds |

Interface 15 lists one more, "the words asked for cannot be read as a query". reflow2 has no such refusal, and
this design keeps that (section 9).

## 6. Threads, memory and disk

- **Threads:** one worker for the process (T3). A search, a near-match and a catch-up run on the caller's thread.
  A rebuild runs on whichever thread found it was needed.
- **Waiting:** a writer never waits for the index (interface 15, rule 2). A search waits for its own catch-up, and
  for a rebuild another caller started on the same design.
- **Memory:** the writer's budget, once at a time (T4); Tantivy's reader for each open design; the definitions.
- **Disk:** one index directory per design, beside its store. Its size is not measured yet; flo2.io's largest
  export is about 51 MB, which bounds the prose it holds.
- **Set by measurement:** the number of workers (T3), the writer's budget and the cost of opening a writer (T4),
  and how long a rebuild of flo2.io's largest design takes. Opening a writer and letting it go takes 0.6 ms of
  processor time (measured 2026-12-23), so choice T4 stands on it.

### What merging costs (measured 2026-12-23)

Each index commit that holds a document adds a segment, and Tantivy merges eight segments of one layer into one. Its
rule puts every segment of fewer than 10,000 documents in the same layer, so a design smaller than that is written
again whole at every seventh such commit. On a made-up design of 9,506 records, 210 commits, most of one record,
started 28 merges, and those wrote 267,574 documents.

| Of one commit on that design | Processor time |
|---|---|
| as it was | 65.6 ms |
| with no positions kept | 44.8 ms |
| a commit that changes no document, as after a link is written | 1.1 ms |

Under the load of 100 callers for two minutes (`tools/load`), the index's own threads were seen running 4,595 times in
25,528 samples of the processor as it was, and 2,676 times in 18,201 with no positions kept. The index of the largest
design took 9.9 MB on the disk, and takes 4.3.

- **The index keeps no positions of words.** Only a search for a phrase reads them, and none is made here. The scores
  are the same to the last bit: BM25 reads how many documents there are, how long each is, and how often each holds
  the word. An index made with positions is opened as it is and keeps them until it is built again. It is not built
  again for this, because that would change its scores: the documents deleted since would no longer count. A program
  from before that day finds other fields in a new index, and builds it again.
- **When segments merge is left as it was, because the scores depend on it.** A deleted document counts in a search's
  scores until its segment is merged. The same 210 commits under a rule that seldom writes the largest segment again
  took 8.1 ms where today's rule took 40.0 in the same run (both with positions), and gave other scores, by up to 2.8
  in a hundred; in 500 of 1,118 asks the records named or their order differed.

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| `text.rs`: the document shape, the analyzer, reading a query as plain words, the reader that reloads only on its own commits, committing with a payload, setting aside an unreadable index | kept (T1, T2); the design-id field is dropped (T2). *Changed 2026-12-07:* the design-id field and its clause are kept too |
| `text.rs`: the read-only open for a second program, the file of what an index was built over | not carried: one program holds every design (the module list, `host`), and the full-text mark rides in the commit (T2) |
| `fulltext.rs`: the voucher, the store anchor, the trust record, vouching on close | replaced by the commit number in each index commit (T2) |
| `fulltext.rs`: the rebuild | kept in `rebuild.rs`, reading through a view instead of a scan of the store |
| `fulltext.rs`: the count compared on an empty result | kept, with a rebuild in place of the refusal (T7), the counts from `views` |
| `engine/mod.rs`: publishing a batch's text before a search inside the batch | not carried (T5) |
| `search.rs`: `SearchResult` (hits, stale, limit, searched) | kept |
| `search.rs`: the hit's name, excerpt, status, kind, age and route | to the handler in `tools`, with `kinds` (T6) |
| `search.rs`: `linked_records` | from `views`, along the link types handed in; reflow2's order and limit of 8 kept (T6) |
| `capture.rs`: the near-match check's rule and its numbers | to `kinds` (interface 4); `search` only scores (T5) |

## 8. Tests

The planned checks of interfaces 5 and 15 run against `search` on `graph` with the in-memory store and with
RocksDB. Its own tests:

- reflow2 0.105.0's tests of the index (`text.rs` and `fulltext_tests.rs`) that are about the index and not the
  voucher, carried over;
- for flo2.io's real exported designs, the same hits in the same order, with the same scores, as reflow2 0.105.0
  for a set of queries, on an index built fresh in both; among equal scores the order here is by record id
  (changed 2026-12-07), and the comparison reads hits of equal score as a group;
- the near-match check on a replay of real captures names the same records as reflow2 did (T5);
- an index that keeps positions, as those made before 2026-12-23 do, is opened as it is, and after the same 60
  commits, merges among them, answers the same words with the same documents and scores, to the last bit, as one
  without (added 2026-12-23);
- killed between the store's commit and the index commit, the next open replays the missing lists and rebuilds
  nothing; with an index from an older backup it rebuilds, and says so;
- many lists taken in make one index commit (T3);
- an open design with nothing to take in holds no writer, and a writer runs one indexing thread (T4);
- an empty search on an index short of the store rebuilds and finds the record (T7);
- on the stand-ins `graph` and `views` ship, with no store and no open design (unit tests in `rebuild.rs`,
  `follow.rs` and `hits.rs`, added 2026-12-16): an index filled from a made-up design holds one document for each
  record of a type with full-text properties, and none for a type with none; a read that fails part-way through a
  fill, or the reader stopped, fails it with that failure, and the index keeps what its last commit held; the
  records that belong in the index are counted for the types with full-text properties only; the records two lists
  name are each named once; each is replaced from the reader or removed when it is gone, and a read that fails
  commits nothing; the index is checked against the design's id, the format and the reader's full-text mark; and
  hits are read from the reader, each with its record and its linked records, one whose record is gone named as
  stale, and a read that fails failing the search with the storage failure's words;
- since 2026-12-23 every check of `crates/search/tests` that runs in memory runs on the stand-in design of `graph` and
  the stand-in results of `views`, so with nothing real below `search` (`crates/host/tests/tested_alone.rs` reads that
  from the files), and on the real two over RocksDB as before. `a_design_that_fails.rs` holds what a design in memory
  could not be asked for: the ask for the lists failing, a record or a type that cannot be read while a list is taken
  in or an index rebuilt, a list forgotten or handed on as "everything may have changed", counts that differ or fail, a
  take-in that panics on the worker's thread, and a design let go or already put together. `the_real_design.rs` holds
  the stand-ins and the real two in memory to one behaviour: 60 commits of the same random writes, the same words asked
  of both, and the same hits to the last bit of their scores, linked records, stale ids, index commits and rebuilds;
- with the `stand-in` feature: the stand-in for a kind's ask and an index over the same records name as many records, and
  the same ones, with scores within a thousandth, after each of 60 commits of short random texts, with and without records
  of a batch, one of them in the place of a committed record; and it fails, and names a record that is not there, when told
  to (`the_real_design.rs`; added 2026-12-23);
- the crate's sources name `graph` and `views` and no other module. Its tests alone may name `schema`, and only as `schema::the_schema()`, to open a design (added 2026-12-15: `graph` is handed its schema). Its tests also turn on the `stand-in` feature of `graph` and of `views` (added 2026-12-16), which are the same two modules and name no other.

## 9. Changes this asks of interface documents

All six were made on the owner's word of 2026-12-05.

1. **Interface 15, section 4: "the words asked for cannot be read as a query".** reflow2 never refuses a query:
   any input is read as plain words, and one with no word in it matches nothing. Made: the row removed, and rule 8
   added to section 3, that words with no searchable word answer no hits.
2. **Interface 15, sections 2 and 7: how the near-match check scores a record not in the index.** Settled by T5.
   Made: the ask "records that read like this text" is also given the batch's own records, and answers them too,
   marked; the sentence that this comparison is the constructor's own now says `search` scores and the
   constructor's rule judges; the open point moved to section 6. The same open point in interface 4, section 9,
   is marked decided there too.
3. **Interface 15, section 7: where the index is kept and which library holds it.** Settled by T1 and T2. Made:
   listed as decided.
4. **Interface 15, section 2: what attaching is given.** Made: the definitions `kinds` wrote (the link types of a
   hit's linked records), as with `views`.
5. **Interface 14, section 2: a record's neighbours along chosen link types.** Made: the ask is given, optionally,
   the link types.
6. **Interface 3, section 3: the full-text mark.** Made: a view answers it, handed on from `schema` as the
   full-text properties are.

None changes what an interface already promised except the first, which removes a failure reflow2 never had.

Left open, and not `search`'s: whether a score means the same in two designs (interface 15, section 7). It is
`hub`'s, which puts several members' hits in one list, and is settled with `hub`'s detailed design.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **T1:** Tantivy 0.26 with reflow2's document shape and analyzer; a newer release later, on its own. (Corrected
   on 2026-12-07: the release reflow2 0.105.0 builds with is 0.27.0; see section 4.)
2. **T2:** one index per design beside its store, each index commit carrying its commit number, the design's id,
   the full-text mark and the format; replay at open, otherwise rebuild.
3. **T3:** one worker thread for the process taking lists in, and the caller catching up when it is behind.
4. **T4:** the writer opened only while lists are taken in, one indexing thread, 50 MB to start.
5. **T5:** the near-match check's scores worked out with the batch's records counted.
6. **T6:** a hit carries its record and its linked records; the handler in `tools` shapes the rest.
7. **T7:** an empty search on an index short of the store rebuilds and searches again.
8. **Section 9:** the six changes to interfaces 15, 14 and 3, made.

Decided on 2026-12-07, on the owner's word ("Yes to your recommendations for the 4 questions"), after `search_design`
was compared with reflow2 0.105.0 on flo2.io's 82 designs (every score reflow2's less one amount per design; every
other difference among hits of equal score):

9. **T2, the design-id field:** kept, and required by every search, as in reflow2; the document format is 2.
10. **Equal scores:** in order of record id, then type, in a search and in the near-match ask.
11. **The record types:** handed in by `kinds`' definitions unit.
12. **Where the index is kept:** beside the store, `host` handing the store's place to `tools` (interface 7).
