# Interface 15: text search

**Status: proposed on 2026-12-03. On that day the owner agreed that this document be written. It settles nothing
new: each line is taken from the document it cites and is as agreed, or as little agreed, as it is there.** It is
one of the four interface documents added to section 4 of the [module list](../modules.md) when a count showed
that sixteen allowed uses between modules had no document. It says what `search` offers the two modules that may
use it.

**Built:** `search` holds code, since build 3 of 8.

It is built on interfaces [2 (schema)](02-schema.md),
[3 (read view and write batch)](03-read-view-and-write-batch.md), [4 (a kind's rules)](04-a-kinds-rules.md),
[5 (list of changes)](05-list-of-changes.md), [7 (a tool)](07-a-tool.md) and
[8 (find a design by its id)](08-find-a-design-by-its-id.md), and on the `search` entry of the module list.

**How it stands to interface 5.** Interface 5 is how the text index is kept current after a batch commits. This
document is the other half: what a module asks of the index.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `search` | full-text search over the prose of one design's records |
| Uses | `tools` | the handler of `search_design` asks for hits; "put a design together" attaches the text index, and "take a design apart" waits for it (interface 7, section 3) |
| Uses | `kinds` | the near-match check asks for records that read like a new one (interface 4, section 7) |

```mermaid
flowchart TB
  tools["tools: the handler of search_design"]
  kinds["kinds: the near-match check"]
  search["search"]
  index["the text index, following behind"]
  view["a read view"]
  views["views: a hit's linked records"]
  tools -- "search this view for these words" --> search
  kinds -- "which records of this type read like this text" --> search
  search -- "catches up to the view's commit number, then asks" --> index
  search -- "reads the hits' records" --> view
  search -- "reads the hits' neighbours" --> views
  search -- "hits, in order of score" --> tools
```

## 2. What crosses

### Asked by `tools`

| Ask | Given | Answer |
|---|---|---|
| Attach the text index | the open design being put together; the definitions `kinds` wrote (the link types of a hit's linked records; added 2026-12-05; and every record type the schema declares, added 2026-12-07); where the index is kept, beside the store or in memory (added 2026-12-07, with [interface 7](07-a-tool.md)) | done: `search` is registered as a consumer that follows behind (interface 5, section 3) |
| Has the index confirmed the last commit | an open design being taken apart | yes, once it has (interface 7, section 3) |
| Search | a read view; the arguments of `search_design` | hits in order of score, and among equal scores in order of record id, then type (added 2026-12-07), each with its record and its linked records |

### Asked by `kinds`

| Ask | Given | Answer |
|---|---|---|
| Records that read like this text | a read view or a batch; the text; how many to ask for; when given a batch, the batch's own records (added 2026-12-05) | the records of every type that read alike, as many as asked, in order of score (among equal scores the committed before the batch's, then by record id and type; added 2026-12-07), each with its type and marked as committed or from the batch; the new record is one of the batch's, so its own score comes back too. Which types may refuse is the asker's to judge (changed 2026-12-05, detailed design 6, choice K2) |

The index holds committed records only. The batch's own records are scored as if they were in it: their
documents and words are counted in the scoring statistics, and each is scored with the same weights. `search`
gives the scores; the constructor's rule judges them ([interface 13](13-what-a-kind-offers.md), rule 7; decided
2026-12-05, below).

**`search` reads through the read asks (added 2026-12-16).** Inside `search`, the work that only reads takes the
read asks of interface 3 and names no view: writing every record of the types with full-text properties to the
index when it is rebuilt; replacing or removing the document of each record a list of changes names; reading each
hit's record and its linked records; and comparing what the index's last commit carried with the design's id and
the full-text mark. Counting the records that belong in the index takes the read asks and the kept results of one
view (interface 14, section 2). So that work is tested alone against the stand-ins of interfaces 3 and 14, with a
read made to fail or the reader stopped, and with lists written by hand.

**What `search` is attached to (2026-12-23).** `search` names no open design, no read view of `graph` and nothing of
`views` but what it asks of it. Following a design is asked through the traits of interface 5 (section 5, "What each
consumer asks"): its id, its newest view, the lists after a commit number, and the commit number confirmed. The counts
and a hit's linked records are asked of the results `views` offers a module that holds them (interface 14, section 2).
In the program they are answered by `graph`'s open design and by `views`, and in the tests by the stand-ins those two
modules ship. Attaching and every ask are called as before; the ask "search" is given a view of one commit, so a batch
cannot be handed in, and "records that read like this text" is given either.

**The one ask a kind makes, as a trait (added 2026-12-23).** `kinds` asks one thing of `search`, "records that read like
this text", and is handed whatever answers it: `search`'s attached index in the program, and in a test a stand-in
`search` ships behind the build switch `stand-in`. The stand-in has no index. It reads the records of the types it was told
through the reader it is asked with, weighs them and the batch's own by the same measure (BM25, over the same words), and
answers in the same order with the same scores, but for the last digits, for texts of 40 words or fewer (an index keeps the
length of a longer one rounded). It can be told to fail, to report a rebuild, and to name a record the design no longer
holds, as an index does until it has taken a delete in.

## 3. Rules that hold

1. **A search answers for the view it is asked on.** The index may be behind; asked on a view at commit number N,
   `search` first catches up to N. A search therefore reflects every commit before that view (interface 5,
   rule 5).
2. **A write does not wait for the index.** The index is told after the commit, off the writer's path, and is not
   committed on every write (interface 5, section 3; the module list).
3. **Which properties are searched is handed on by `graph`.** `search` may not use `schema`; a view answers "the
   full-text properties of a type" (interface 3, section 3). A property's value and calendar arithmetic reach it
   the same way (interface 2, section 3). Which record types there are is handed in by `kinds`, with the
   definitions, when the index is attached (added 2026-12-07, section 6).
4. **A hit's linked records come from `views`**, as of the same commit ([interface 14](14-derived-results.md)).
5. **After a stop without warning the index replays the lists it has not confirmed.** Nothing is rebuilt by
   scanning, and no marker has to be written at close (interface 5, rule 6).
6. **An index that fails does not fail a write.** It is dropped, reported and built again from a view (interface
   5, rules 2 and 7).
7. **`search` knows one design.** A search across a hub's members is run on each member by `callpath`, and `hub`
   puts the hits in one list in order of score (interface 8, section 3; built 2026-12-22, build 8, step 3).
8. **Any words are a query.** They are read as plain words, as in reflow2, with no query grammar; words that hold
   no searchable word answer no hits, and are not refused (added 2026-12-05).

## 4. Failures

| Failure | When | What it carries |
|---|---|---|
| The index could not catch up | a search, when a list it needs is no longer kept | none to the caller: the index is built again from a view, and that it was is reported (interface 5, rule 7) |
| Storage failed, or stopped | any read | the failure, unchanged |

## 5. Different from reflow2 0.105.0

| In reflow2 | Here | Where it is said |
|---|---|---|
| The text index is committed on every write outside a batch, and before a search inside one | it follows behind and catches up when a search needs it | interface 5, section 7 |
| The index is trusted at open only if a marker written at close matches; otherwise it is rebuilt by scanning | the lists not yet confirmed are replayed; no marker | interface 5, section 7 |
| A hit's linked records cost about 27 link scans for each hit | kept, decided on 2026-12-24: asked of `views`, 28 reads each narrowed by its key | interface 5, section 7 |
| The near-match check commits the index so that a search sees the batch | the check searches the index as of the last commit, with the batch's own records scored as if they were in it | interface 4, section 8; section 6 below |
| Among equal scores, hits come in the order their documents were written in the index | in order of record id, then type, so which tied hits a limit keeps is the same on every index of the design | section 6, decided 2026-12-07 |

## 6. Decided by the owner

Decided on 2026-12-02 (recorded in the documents cited): the near-match check also compares against the batch's
own records; the size of the index's writing buffer for each open design, 50 MB in reflow2, is one of the memory
points read during the 100-at-once load ([the checks](../checks.md), section 8, finding 71).

Decided on 2026-12-03:

- **That this document be written**, with interfaces 13, 14 and 16. No "may use" list is changed by it.

Decided on 2026-12-05, with [detailed design 5](../detailed-design/05-search.md):

- **Which library holds the index** (choice T1): Tantivy 0.26, the release reflow2 0.105.0 builds with, with
  reflow2's document shape and analyzer unchanged. A newer release is a later step of its own.
  *Corrected on 2026-12-07, on the owner's word:* reflow2 0.105.0 builds with Tantivy 0.27.0 (its `Cargo.lock`; it
  moved to 0.27 at v0.86.0), not 0.26, which was misread; 0.27.0 is also Tantivy's latest release. Choice T1, the
  release reflow2 0.105.0 builds with, stands, and `search` is built on 0.27.0 ([detailed design
  5](../detailed-design/05-search.md), section 4).
- **Where the index is kept** (choice T2): one index per design, in its own directory beside the design's store
  (in memory for the in-memory store). Each index commit carries the commit number it is at, the design's id, the
  full-text mark and the document format; at open, if all four match, the lists after that number are replayed,
  and anything else is a rebuild, reported.
- **How the near-match check scores a record that is not in the index** (choice T5): with the batch's own records
  counted in the scoring statistics, as section 2 says.
- **What attaching is given**: the definitions `kinds` wrote, as `views` is given them (interface 14).
- **No query is refused** (rule 8). reflow2 never refused one; the failure this document listed is removed.

Decided on 2026-12-05, with [detailed design 6](../detailed-design/06-kinds.md):

- **The near-match ask searches records of every type** (choice K2), as reflow2 asks its index for 12 hits of
  any type and only then sets aside the other types; searching one type would change which records are named.

Decided on 2026-12-05, with [detailed design 9](../detailed-design/09-hub.md):

- **Whether a score means the same in two designs** (choice H5). The hits of several members are put in one list
  by each design's own score, as reflow2 does, ties in the order the designs were asked. Scores from two indexes are not strictly comparable; making them so would change
  every merged search, which the acceptance check compares with reflow2's.

Decided on 2026-12-07, on the owner's word ("Yes to your recommendations for the 4 questions"), after
`search_design` was compared with reflow2 0.105.0 on flo2.io's 82 designs:

- **The design-id clause is kept.** Each document carries the design's id and every search requires it, as in
  reflow2. An index holds one design, so the clause narrows nothing; it adds to every score the weight of a term
  every document holds, which was the only difference in score from reflow2 on all 82 designs. Detailed design 5,
  choice T2, had dropped it on the reading that it changed no score.
- **Among equal scores, hits are in order of record id, then type**, in a search and in the near-match ask (after
  the committed before the batch's there). Tantivy keeps tied documents in the order they were written, which
  differs between two indexes of one design, so the comparison with reflow2 reads hits of equal score as a group.
- **The record types are handed in by `kinds`' definitions unit** (rule 3), which may use `schema`.
- **The index is kept beside the store**, `host` handing the store's place to the function that puts a design
  together ([interface 7](07-a-tool.md), section 3); a store opened for reading only keeps its index in memory.

## 7. Not decided

Nothing. The last open point, whether a score means the same in two designs, was decided with `hub`
(section 6).

## 8. What a check of this interface would show

For step 4. That a search on a view at commit N finds a record written in commit N, and that a stop between the
commit and the index loses nothing, are points of interface 5 and are not repeated.

- For a real exported design, `search_design` returns the same hits with the same scores as reflow2 0.105.0, on an
  index rebuilt fresh in both, for a set of queries; in the same order but among equal scores, which reflow2 leaves
  in its index's order. *Changed on the owner's word of 2026-12-07;* it said: "returns the same hits in the same
  order as reflow2 0.105.0 for a set of queries." Measured on flo2.io's 82 designs on 2026-12-07: on 8 of them,
  reflow2's long-kept index scored differently from one rebuilt fresh (7 of the 8 held deleted documents), so the
  comparison is made on fresh ones.
- An index built again, as after a restore or an import, finds the same records for the same words, and may give them
  other scores and so another order: the index kept before also weighed what was since reworded or deleted, as the
  long-kept ones above did. Held by the key reads (added 2026-12-23; [the checks](../checks.md), section 6).
- Hits of equal score come in the same order from two indexes built from the same records in opposite orders, and a
  limit keeps the same ones (added 2026-12-27).
- A new requirement that reads like a committed one is refused in reflow2's words, and the refusal names the same
  record.
- A search reads a hit's linked records without a link scan of its own (read counter).
- A write does not wait for the index: writes are committed while the index is stopped with its writer open, and
  the next search waits for it and finds what was written. *Changed on the owner's word of 2026-12-15;* it said:
  "A write's time is the same with the index made slow (measured), and the next search still finds what was
  written." The timed form failed once on a busy disk with nothing wrong in `search` (five writes took 2.4 s
  against a 2 s bound), so the check now stops the index at a gate and reads no clock.
- The sources of `search` name `graph` and `views` and no other module (read from the crate). Its tests alone may name `schema`, and only as `schema::the_schema()`, to open a design (added 2026-12-15: `graph` is handed its schema). Its tests also turn on the `stand-in` feature of `graph` and of `views` (added 2026-12-16), which are the same two modules and name no other.
- The reading of a rebuild, of a list taken in and of a search's hits runs on the stand-in reader of interface 3
  with no store and no open design: the index filled from it holds one document for each record of a type with
  full-text properties; a read that fails part-way fails the work with the storage failure's words, and the index
  keeps what its last commit held; and a hit whose record the reader does not hold is named as stale (added
  2026-12-16; unit tests of `search`).
- Every ask of this document runs on the stand-in design of interface 5 and the stand-in results of interface 14, with
  nothing real below `search`: following, catching up, replaying after a stop, each reason for a rebuild, a design that
  cannot give its lists or be read, a take-in that panics, and a design let go. The checks that ran on a design in
  memory run there, and on RocksDB as before; and the same writes committed to the stand-ins and to the real ones in
  memory give the same hits with the same scores, the same linked and stale records and the same index commits (added
  2026-12-23; `crates/search/tests`, the last in `the_real_design.rs`).
- The stand-in for the one ask of a kind and an index over the same records name as many records of 60 growing designs,
  with the same scores within a thousandth, with and without a batch's own records (added 2026-12-23; the same file).

## 9. The names in the code

Every name `search` makes public, beside what it belongs to in this document. A test reads this section and fails
when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; added 2026-12-14).
A name that is not here is private to the module. Changing what `search` offers means changing this table in the
same pull request.

| What it belongs to | Names in `search` |
|---|---|
| Attach the text index (section 2) | `search::Search`, `search::Search::attach`, `search::Definitions`, `search::IndexPlace`, `search::IndexPlace::beside` |
| Has the index confirmed the last commit, and letting go of a design being taken apart (section 2) | `search::Search::wait_confirmed`, `search::Search::let_go` |
| Search (section 2) | `search::Search::search`, `search::Hit`, `search::SearchResult` |
| Records that read like this text (section 2), and the ask as a trait, which `search` and its stand-in answer (added 2026-12-23) | `search::Search::read_alike`, `search::ReadsAlike`, `search::ReadAlike`, `search::Alike`, `search::BatchRecord` |
| The index was built again, reported beside the answer (section 4; interface 5, rule 7) | `search::Rebuilt`, `search::Why` |
| Storage failed, or stopped (section 4) | `search::SearchError` |
| A stand-in for that one ask, for tests only, behind the build switch `stand-in` (section 2; added 2026-12-23) | `search::stand_in::StandInSearch`, `search::stand_in::StandInSearch::over`, `search::stand_in::StandInSearch::with_alike`, `search::stand_in::StandInSearch::with_rebuilt`, `search::stand_in::StandInSearch::failing` |
| Read or set by a test, and used by no module | `search::Search::rebuilds`, `search::Search::index_commits`, `search::Search::at`, `search::Search::hold`, `search::Search::gate`, `search::Search::at_the_gate` |

## 10. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
search::IndexPlace::beside(store: &graph::Place) -> IndexPlace
search::ReadsAlike::read_alike(&self, reader: &dyn Reader, text: &str, how_many: usize, batch: &[BatchRecord]) -> Result<ReadAlike, SearchError>
search::Search::at(&self) -> Option<CommitNumber>
search::Search::at_the_gate(&self) -> usize
search::Search::attach(design: &(impl TellsFollowers + Clone + 'static), definitions: Definitions, place: &IndexPlace, views: impl views::Results + 'static) -> Result<Search, SearchError>
search::Search::gate(&self, closed: bool)
search::Search::hold(&self, held: bool)
search::Search::index_commits(&self) -> u64
search::Search::let_go(&self)
search::Search::read_alike<R: Reader + ?Sized>(&self, reader: &R, text: &str, how_many: usize, batch: &[BatchRecord]) -> Result<ReadAlike, SearchError>
search::Search::rebuilds(&self) -> u64
search::Search::search(&self, view: &dyn CommitView, words: &str, record_type: Option<&str>, limit: usize, stop: Option<&StopSignal>) -> Result<SearchResult, SearchError>
search::Search::wait_confirmed(&self) -> Result<CommitNumber, SearchError>
search::stand_in::StandInSearch::failing(self, message: &str) -> Self
search::stand_in::StandInSearch::over(record_types: &[String]) -> Self
search::stand_in::StandInSearch::with_alike(self, record_type: &str, id: &str, score: f32) -> Self
search::stand_in::StandInSearch::with_rebuilt(self, rebuilt: Rebuilt) -> Self
```
