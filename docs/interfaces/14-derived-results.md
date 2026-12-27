# Interface 14: derived results

**Status: proposed on 2026-12-03. On that day the owner agreed that this document be written. It settles nothing
new: each line is taken from the document it cites and is as agreed, or as little agreed, as it is there.** It is
one of the four interface documents added to section 4 of the [module list](../modules.md) when a count showed
that sixteen allowed uses between modules had no document. It says what the modules that may use `views` ask of
it.

**Built:** `views` holds code, since build 1 of 8.

It is built on interfaces [3 (read view and write batch)](03-read-view-and-write-batch.md),
[4 (a kind's rules)](04-a-kinds-rules.md), [5 (list of changes)](05-list-of-changes.md) and
[6 (a check)](06-a-check.md), and on the `views` entry of the module list.

**How it stands to interface 5.** Interface 5 is how `graph` keeps `views` current when a batch commits. This
document is the other half: how a module reads what `views` keeps.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `views` | the results worked out from the records and kept current: each record's neighbours, counts beyond what a count of keys gives, the centrality measure, and the ids chained to a record (added 2026-12-17) |
| Uses | `kinds` | a rule reads a derived result where reflow2 scans a whole type (interface 4, rule 7); and writes, as data, the definitions of the results one kind defines (the withdrawn set, the design network, and since 2026-12-17 the table of chains), which `tools` hands to `views` (decided 2026-12-05) |
| Uses | `checks` | a shared result that the design keeps current is read from `views` (interface 6, section 3) |
| Uses | `search` | a hit's linked records (interface 5, section 7) |
| Uses | `tools` | attaches the derived results when it puts a design together (interface 7, section 3), handing `views` the definitions `kinds` wrote |

```mermaid
flowchart TB
  kinds["kinds: a rule"]
  checks["checks: a shared result"]
  search["search: a hit's linked records"]
  tools["tools: put a design together"]
  views["views"]
  view["a read view, with what views attached to it"]
  tools -- "attach the derived results, once" --> views
  kinds -- "this result, on this view" --> views
  checks -- "this result, on this view" --> views
  search -- "this record's neighbours, on this view" --> views
  views -- "reads its state from" --> view
  views -- "the answer, as of the view's commit number" --> kinds
```

## 2. What crosses

### Asked by `tools`, once

| Ask | Given | Answer |
|---|---|---|
| Attach the derived results | the open design being put together; the definitions `kinds` wrote, as data, fixed for the life of the open design | done: `views` is registered as the in-step consumer of the list of changes (interface 5, section 3) |

### Asked by a module that reads

Every ask is given a read view. `graph` attaches the state of `views` to each view without knowing what is in it
(interface 5, section 5), and a view answers "a derived result" with what was attached (interface 3, section 3).
`views` is what reads that state and answers the question.

| Ask | Given | Answer |
|---|---|---|
| A record's neighbours | a read view; the record; optionally, the link types to follow (added 2026-12-05, detailed design 5) | the records linked to it: for each, the link's type and the direction (added 2026-12-05) |
| A count | a read view; which count: records of one type, or links of one type | a number (named 2026-12-05) |
| The withdrawn set | a read view; or a read view and one record | the records an accepted decision withdraws; or whether that one is withdrawn (added 2026-12-05) |
| The design network | a read view | the records and links that count for structure, records in sorted id order, links undirected (added 2026-12-05) |
| The centrality measure | a read view | the measure, one number per record of the design network |
| A network of another definition | a read view, or anything else that answers the read asks of interface 3 (widened 2026-12-16); the definition (member types, coupling link types, the review prefix) | that network, built on the ask and not kept: what the network of a design's parts is built from (added 2026-12-13, build 5 step 7, the owner's choice that `checks` works it out on each run) |
| A result its user keeps with the view | a read view; a name; and, to keep one, the result | what was kept under that name on that view, or nothing; keeping answers the one kept, the first when two were kept at once. `views` does not read it or move it forward: after any commit nothing is kept, and its user works it out again (added 2026-12-15, build 5 step 11: the finding sets of `checks`, interface 6, section 8; since 2026-12-17 also `checks`' reading of what stands unanswered behind each source, interface 6, section 3, which is let go of by a commit that only marks an answer, as by any other) |
| The ids chained to a record | a read view; the record | every id from which a chain of links of the table `kinds` wrote leads to the record, and the record's own id; with what made the answer: the rule's name, the rule's version, and the commit it is current at (added 2026-12-17; the paragraph "The ids chained to a record", below) |
| Another derived result | a read view; which one | that result |
| The kept results of one view | a read view | one thing that answers seven of the asks above for that view, with no view named again (added 2026-12-16; the paragraph below; seven since 2026-12-17, with the ids chained to a record) |

**The kept results of one view, asked with no view (added 2026-12-16).** A module can be handed the kept results of
one view as one thing, and ask it seven of the asks above without naming the view again: a count, whether one
record is withdrawn, the design network, the centrality measure, the ids chained to a record (since 2026-12-17),
what its user kept under a name, and to keep a result there. `views` answers that thing for a view, and each ask of
it is the ask of the table above on that view: nothing else is built, held or moved forward. It is a trait in the
code, so a module that takes it runs on anything that answers the seven asks, and whatever answers them can be
printed. `checks` reads the kept results this way and no
other (interface 6, section 3). `kinds` takes it in one place, where it works out how much of a component is built,
which a check asks too. A record's neighbours and a network of another definition are not among the seven: each is
given what it reads from. `tools` and the rest of `kinds` go on naming `views` itself.

**A stand-in for the kept results, for tests only (added 2026-12-16).** `views` ships one more thing that answers
the seven asks, built only when the build switch `stand-in` is on, which a module turns on for its tests alone, so no
program is built with it. It is put over anything that answers the read asks of interface 3, with no open design and
nothing registered. What it works out as `views` does, by `views`' own code: given a network definition, the design
network and the centrality measure, each built from that reader on the first ask and held; a count, counted from the
reader on the first ask for its type and held; and a result kept under a name, where the first kept wins. What it
only stores: the withdrawn set is the ids it is told, and it reads no decision, unless it is given what withdraws a
record (the next paragraph); a count it is given is answered as given, whatever the reader holds. What it does not
do: given no network definition it has no network, and the asks for the network and the centrality measure fail as
"could not be built"; nothing is moved forward, because no list of changes reaches it; and it counts no build.
Given the table of chains (added 2026-12-17), it works the ids chained to a record out as `views` does, by `views`'
own code, from that reader on the first ask for the record, and holds them; given no table that ask fails as "could
not be built".

Given what withdraws a record, the stand-in works the withdrawn set out (added 2026-12-16). It is handed the
definition `kinds` writes for `views` (the withdrawing type, the property and value that mean accepted, the link
type), and then builds the set from its reader by `views`' own code, on the first ask, and holds it; a build that
fails or is stopped holds nothing and fails the ask as "could not be built", naming the withdrawn set. Neither way
of saying what is withdrawn wins over the other: told some ids and given the definition, a record is withdrawn when
either says so. Given no definition it reads no decision, as before.

**The ids chained to a record (added 2026-12-17).** `kinds` writes one more definition as data, the table of
chains: the name of the rule it is and the rule's version; a record type, with the property and the value that say
a result is held for a record of it; and rows, each the steps of one chain of links in order toward such a record,
each step the link types that may be crossed at it. `views` holds no type of a design in its own code: every name
is in the table. Asked for a record, `views` answers every id from which a row leads to the record, and the
record's own id. A link is followed by its type and its two ids, whatever its ends hold.

The first ask for a record reads its chains whole, from the record back, by one ask for the links of one type into
one id for each id on the way. The answer is then kept for that record, and at each commit `views` changes it in
place by the list of changes: a link of the table made or deleted into an id the answer holds adds or takes away
what that link chains, with no read for a link deleted, and for a link made the asks a first read would make for the
ids that are new. A later ask reads nothing. The answer is let go when its record is deleted or no longer holds the
value the table names, and built again on the first ask after it holds the value once more. It is not let go
because the chains changed.

Each answer says what made it: the rule's name and the rule's version, as the table gives them, and the commit the
answer is current at. The answer can be asked whether it holds an id, how many ids it holds, and for the ids. The
one table written to start is what touches an open increment: DesignEpoch records whose `status` reads `planned`,
and four rows over SCHEDULED_FOR, SATISFIES, REALIZES and VERIFIES, which `checks` asks for the field
`increments_reached` (interface 6, section 3). How it is held and changed is in
[detailed design 4](../detailed-design/04-views.md), "The ids chained to a record".

**The design network and the measure across a commit (2026-12-17).** Neither ask changed in what it is given or
what it answers. What changed is when the two are built again. They are kept through every commit whose list
leaves the network as it was: no record of the network made or deleted, and no two records made neighbours or
parted. Until that day any record made or deleted of a member type and any coupling link made or deleted dropped
both. A coupling link to a record the network leaves out, a second link between two neighbours and the deletion of
one of several now keep both, and the next ask reads nothing. A commit that does change the network drops both, to
be built again on the next ask; that is the subject of the next change of the same increment. How the list is
read is in [detailed design 4](../detailed-design/04-views.md), section 3, "When the network is kept".

**`views` builds and moves forward through the read asks (added 2026-12-16).** Inside `views`, every function that
builds a result or moves one forward reads through the read asks of interface 3 and names no view: the withdrawn
set, a count, the design network, the centrality measure (which asks only whether its reader is stopped), the ids
chained to a record (since 2026-12-17), and the whole state moved forward by a list of changes. So that work is
tested alone against the stand-in reader of interface 3, with a read made to fail, the reader stopped, and a list
written by hand.

**What `views` is registered with, and what it is asked about (2026-12-23).** `views` names no open design and no read
view of `graph`. It is registered with whatever tells it of each commit in step, and asked about a view of one commit;
both are traits of interface 5 (section 5, "What each consumer asks"), answered in the program by `graph`'s open design
and its read view, and in the tests by the stand-ins `graph` ships. Every ask of the table above is called as before.
The asks are given a view of one commit because the state of `views` is attached to it, and nothing else can have one:
a batch cannot be handed in. So registering, every ask, the state moved forward or dropped at a commit and a design
that fails are tested alone.

**The results a module holds (added 2026-12-23).** `search` holds the results of `views` and asks about whichever view
it reads: how many records of a type its newest view holds, and the linked records of a hit in the view it was asked on.
What it asks is a trait of two asks, answered by `views` in the program: the kept results of a view (the one thing of
the paragraph above, for that view), and a record's neighbours in anything that answers the read asks. `views` ships a
stand-in for it, behind the same build switch `stand-in`: the kept results of a view are then the stand-in above, made
over the view at each ask, neighbours are read by `views`' own function, and a count of records it is given is answered
as given. Given the definitions `kinds` hands in, it works out the withdrawn set, the network and the chains of whatever view
it is asked about; `kinds` holds the results this way too, for a component's built reading and whether a record is
withdrawn (both since 2026-12-23).

**The list to start is the one above (decided 2026-12-05).** Interface 4, section 9, names one more that the
rules need, which snapshot holds which earlier content; it is added when the rule that needs it is brought over.

## 3. Rules that hold

1. **An answer is as of the view's commit number.** Records, links and derived results read through one view are
   all as of one commit (interface 5, section 3).
2. **Inside a batch, a derived result is as of the last commit.** It does not see the batch's own writes
   (interface 5, rule 8).
3. **A result that has never been asked for costs nothing.** It is built from a view the first time it is
   needed, and opening a design scans nothing (interface 5, rule 3).
4. **A derived result never fails a write.** One that fails is dropped, reported, and built again the next time
   it is asked for (interface 5, rule 2).
5. **`views` writes nothing to the design** (interface 5, rule 4).
6. **`views` does not follow behind, to start.** Every result is moved forward when a batch commits (interface 5,
   section 8).
7. **A result is worked out from records and links alone.** `views` may use only `graph` (the module list), so it
   calls no kind's rule and reads no schema file of its own.
8. **A module that can read a derived result does not scan for the same thing** (interface 4, rule 7; the
   `search` entry of the module list).

## 4. Failures

| Failure | When | What it carries |
|---|---|---|
| A result could not be built | the first ask, or the ask after a failure | which result, and the failure met (storage failed, stopped) |
| No such result | a module asks for a result `views` does not keep | which one. A fault in the build, not in any design |

## 5. Different from reflow2 0.105.0

| In reflow2 | Here | Where it is said |
|---|---|---|
| Any write drops every derived result, and the next call rebuilds it by a full scan | each result is moved forward by the list of changes | interface 5, section 7 |
| A derived result can be read while a batch is half written | a result is as of a commit and arrives with the view | interface 5, section 7 |
| The discontinued mark scans every decision; keeping earlier content scans every snapshot | both read a derived result | interface 4, section 8 |
| A search hit's linked records cost about 27 link scans for each hit | kept, decided on 2026-12-24: `search` asks `views` for them, 28 reads each narrowed by its key | interface 5, section 7 |

## 6. Decided by the owner

Decided on 2026-12-02 (recorded in the documents cited): `views` does not follow behind, to start; "which type
has this id" is `graph`'s and not a derived result; the centrality measure is a derived result here.

Decided on 2026-12-03:

- **That this document be written**, with interfaces 13, 15 and 16. No "may use" list is changed by it.

Decided on 2026-12-04:

- **What `hub` asks of `views` is left until `hub` is designed in detail.** `views` stays on `hub`'s list.
  (Settled on 2026-12-05, with [detailed design 9](../detailed-design/09-hub.md), choice H6: nothing, and `views` is taken off `hub`'s
  list.)

Decided on 2026-12-05, with [detailed design 4](../detailed-design/04-views.md):

- **Who writes a result that only one kind needs** (choice V1). `kinds` writes its definition as data (a few type,
  property and link names), and `tools` hands it to `views` when it attaches the derived results. `views` still
  runs no kind's code and reads no schema (rule 7).
- **The list of derived results, to start** (choice V6): counts, the withdrawn set, the design network (choice V3)
  and the centrality measure; a record's neighbours is an ask that keeps no state (choice V2). The snapshot map
  this line once said would be added later is not needed: decided with detailed design 6 (choice K3), a record's
  snapshots are read by their `target_id`, an indexed property.

Settled on 2026-12-15, with build 5, step 11, and accepted by the owner the same day:

- **A user of `views` can keep a result with the view it worked it out on** (section 2). The owner decided on
  2026-12-02 that a finding set is kept with its view (interface 6, section 8); it had not been built, and every
  report worked every check out again on every call. A view's kept state is attached by `graph` to its in-step
  consumer, which is `views`, so the slot is offered here, to any user, under a name. The other way considered
  was a second in-step consumer for `checks`, with a handle of its own passed to every tool beside `views`. The
  slot is smaller and changes no other interface. `views` does not read what is kept and moves nothing forward.

Decided on 2026-12-05, with [detailed design 5](../detailed-design/05-search.md):

- **A record's neighbours can be asked along chosen link types**, as a search hit's linked records are read
  (interface 15, rule 4).

## 7. Not decided

- **Whether a handler in `tools` reads a derived result itself**, for example a record's neighbours for
  `get_node`. It is read from reflow2's source when each handler is brought over.

## 8. What a check of this interface would show

For step 4. That each result equals the same result built fresh is a point of interface 5 and is not repeated.

- With two views held at once, one from before a commit and one from after, each answers a derived result as of
  its own commit number.
- A design that is opened and never asked for a derived result scans nothing; one that is asked twice scans at
  most once (counted at the store).
- A rule of `kinds`, a check and a search hit that each need a record's neighbours make no link scan of their own
  (read counter). *Checked for a search hit with build 3: it makes the link reads the ask for a record's neighbours
  makes and no other. Checked for a rule and a check with build 5, step 11, as each is built: where one needs a
  record's links it asks for that one record's, narrowed by the key, which is all the ask for a record's neighbours
  does (choice V2 keeps no copy of the links), and none finds them by reading every link of a type. No source of
  `kinds` asks for every link of a type but `release_includes_all` (`crates/host/tests/whole_type_reads.rs`), and
  each check's asks for every link of a type are a fixed number, the same at 1,000 and at 10,000 records
  (`crates/tools/tests/reads_of_the_checks.rs`).*
- A result made to fail fails the ask by name, fails no write, and is right on the next ask.
- The sources of `views` name no module but `graph` (read from the crate). Its tests alone may name `schema`, and only as `schema::the_schema()`, to open a design (added 2026-12-15: `graph` is handed its schema). Its tests also turn on `graph`'s `stand-in` feature (added 2026-12-16), which is the same module and names no other.
- Building each result, and moving the state forward by a list, run on the stand-in reader of interface 3 with no
  store and no open design: each equals the same result built fresh, and a read that fails or a reader that is
  stopped fails the build by name (added 2026-12-16; unit tests of `views`).
- Every ask of this document runs on the stand-in design of interface 5, with nothing real below `views`: registering,
  each result held, moved forward, dropped and built again, a read that fails at a commit or at an ask, a commit that
  hands on "everything may have changed", a result a user keeps, and a design opened again. The checks of interface 5
  and of this section that ran on a design in memory run there, and on RocksDB as before; and the same writes
  committed to the stand-in and to the real design in memory get the same answers from `views`, with the same number of
  builds (added 2026-12-23; `crates/views/tests`, the last in `the_real_design.rs`).
- The ids chained to a record, held and changed in place, equal the ids read fresh: after any sequence of lists
  written at random, on the stand-in reader and a table of made-up names; and after any sequence of batches through
  real commits, on both stores, for every open increment, where a result held before a commit that names nothing of
  its record is answered after it with no read and no build. Each answer says the rule's name, its version and the
  commit of the view (added 2026-12-17; unit tests of `views`, and `crates/views/tests/list_of_changes.rs`).
- The sources of `views` hold no record type, link type or status word of a design: the table of chains reaches
  it as data, and its unit tests run on made-up names (added 2026-12-17; read from the crate).
- The design network and the centrality measure are kept through a commit exactly when its list leaves the
  network as it was, and what is kept equals what is built fresh, the measure bit for bit: after any sequence of
  lists written at random on the stand-in reader, where one id may be held by records of two member types and
  two records may be joined by several links, of two types and both ways; and after any sequence of batches
  through real commits, on both stores. No list is read for it (added 2026-12-17; unit tests of `views`, and
  `crates/views/tests/list_of_changes.rs`).

## 9. The names in the code

Every name `views` makes public, beside what it belongs to in this document. A test reads this section and fails
when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; added 2026-12-14).
A name that is not here is private to the module. Changing what `views` offers means changing this table in the
same pull request.

| What it belongs to | Names in `views` |
|---|---|
| Attach the derived results, with the definitions `kinds` wrote (section 2) | `views::Views`, `views::Views::register`, `views::Definitions` |
| A record's neighbours (section 2) | `views::neighbours`, `views::Neighbour`, `views::Neighbour::link_type`, `views::Neighbour::other`, `views::Direction`, `views::Direction::word` |
| A count (section 2) | `views::Views::count`, `views::Count` |
| The withdrawn set, and what withdraws a record as `kinds` defines it (section 2) | `views::Views::is_withdrawn`, `views::Withdrawn` |
| Whether one record is withdrawn, read from that record's own links with no set built: the one function that says what withdrawn means, which the kept set is built from and moved forward with, offered to a reading that looks at a few records after a write (2026-12-17, with step 7 of the increment "increments have teeth"; [detailed design 4](../detailed-design/04-views.md), section 3) | `views::Withdrawn::is_withdrawn_in`; and, of a record the caller has read itself, whether that record withdraws what it links to (added 2026-12-26, for `checks`): `views::Withdrawn::withdraws` |
| The design network, and reading one (section 2) | `views::Views::network`, `views::Network`, `views::Network::len`, `views::Network::is_empty`, `views::Network::ids`, `views::Network::id`, `views::Network::record_type`, `views::Network::index_of`, `views::Network::neighbours`, `views::Network::links`, `views::Network::link_count` |
| A network of another definition (section 2). A module that is handed the kept results asks them for it, by the function `network_by` of the trait (added 2026-12-26), and it is built on each ask and not kept | `views::Network::build`, `views::NetworkDefinition` |
| The centrality measure (section 2) | `views::Views::centrality`, `views::Centrality`, `views::Centrality::of`, `views::Centrality::scores`, `views::Centrality::iter`, `views::Centrality::network` |
| A result its user keeps with the view (section 2) | `views::Views::kept`, `views::Views::keep` |
| The ids chained to a record (section 2): the table `kinds` writes, the ask, the answer and what can be asked of it, and what made it (added 2026-12-17) | `views::Chains`, `views::Views::chained_to`, `views::ChainedTo`, `views::ChainedTo::contains`, `views::ChainedTo::count`, `views::ChainedTo::ids`, `views::ChainedTo::made_by`, `views::MadeBy` |
| The kept results of one view, asked with no view (section 2): the seven asks as a trait, what `views` answers them with for a view, and a kept result of one type asked through it (added 2026-12-16) | `views::Kept`, `views::Views::of`, `views::KeptOf`, `views::kept`, `views::keep` |
| The results a module holds and asks about whichever view it reads (section 2; added 2026-12-23) | `views::Results` |
| A stand-in for them, for tests only, behind the build switch `stand-in` (section 2; added 2026-12-23) | `views::stand_in::StandInResults`, `views::stand_in::StandInResults::new`, `views::stand_in::StandInResults::with_records`, `views::stand_in::StandInResults::with_definitions` |
| A stand-in for the kept results, for tests only, behind the build switch `stand-in` (section 2): put over a reader, and given a network definition, the withdrawn ids, what withdraws a record, a count to answer, and since 2026-12-17 the table of chains (added 2026-12-16) | `views::stand_in::StandInKept`, `views::stand_in::StandInKept::over`, `views::stand_in::StandInKept::with_chains`, `views::stand_in::StandInKept::with_network`, `views::stand_in::StandInKept::with_withdrawn`, `views::stand_in::StandInKept::with_withdrawn_by`, `views::stand_in::StandInKept::with_count` |
| A result could not be built, and which result (section 4) | `views::ViewsError`, `views::Derived`, `views::Derived::name` |
| Read by a test: how many times a result was built from a view (section 8) | `views::Views::builds` |

## 10. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
views::Centrality::iter(&self) -> impl Iterator<Item = (&str, f64)> + '_
views::Centrality::network(&self) -> &Arc<Network>
views::Centrality::of(&self, id: &str) -> Option<f64>
views::Centrality::scores(&self) -> &[f64]
views::ChainedTo::contains(&self, id: &str) -> bool
views::ChainedTo::count(&self) -> usize
views::ChainedTo::ids(&self) -> impl Iterator<Item = &str> + '_
views::ChainedTo::made_by(&self) -> MadeBy
views::Derived::name(self) -> &'static str
views::Direction::word(self) -> &'static str
views::Kept::centrality(&self) -> Result<Arc<Centrality>, ViewsError>
views::Kept::chained_to(&self, end: &str) -> Result<ChainedTo, ViewsError>
views::Kept::count(&self, which: Count<'_>) -> Result<u64, ViewsError>
views::Kept::is_withdrawn(&self, id: &str) -> Result<bool, ViewsError>
views::Kept::keep_any(&self, name: &'static str, result: Arc<dyn Any + Send + Sync>) -> Arc<dyn Any + Send + Sync>
views::Kept::kept_any(&self, name: &'static str) -> Option<Arc<dyn Any + Send + Sync>>
views::Kept::network(&self) -> Result<Arc<Network>, ViewsError>
views::Kept::network_by(&self, definition: &NetworkDefinition) -> Result<Network, ViewsError>
views::Neighbour::link_type(&self) -> &str
views::Neighbour::other(&self) -> &str
views::Network::build(view: &dyn Reader, def: &NetworkDefinition) -> Result<Network, GraphError>
views::Network::id(&self, index: usize) -> &str
views::Network::ids(&self) -> &[String]
views::Network::index_of(&self, id: &str) -> Option<usize>
views::Network::is_empty(&self) -> bool
views::Network::len(&self) -> usize
views::Network::link_count(&self) -> usize
views::Network::links(&self) -> impl Iterator<Item = (usize, usize)> + '_
views::Network::neighbours(&self, index: usize) -> &[usize]
views::Network::record_type(&self, index: usize) -> &str
views::Results::kept_of<'a>(&'a self, view: &'a dyn CommitView) -> Box<dyn Kept + 'a>
views::Results::neighbours(&self, reader: &dyn Reader, id: &str, link_types: Option<&[String]>) -> Result<Vec<Neighbour>, ViewsError>
views::Views::builds(&self, result: Derived) -> u64
views::Views::centrality(&self, view: &dyn CommitView) -> Result<Arc<Centrality>, ViewsError>
views::Views::chained_to(&self, view: &dyn CommitView, end: &str) -> Result<ChainedTo, ViewsError>
views::Views::count(&self, view: &dyn CommitView, which: Count<'_>) -> Result<u64, ViewsError>
views::Views::is_withdrawn(&self, view: &dyn CommitView, id: &str) -> Result<bool, ViewsError>
views::Views::keep<T: Any + Send + Sync>(&self, view: &dyn CommitView, name: &'static str, result: Arc<T>) -> Arc<T>
views::Views::kept<T: Any + Send + Sync>(&self, view: &dyn CommitView, name: &'static str) -> Option<Arc<T>>
views::Views::network(&self, view: &dyn CommitView) -> Result<Arc<Network>, ViewsError>
views::Views::of<'a>(&'a self, view: &'a dyn CommitView) -> KeptOf<'a>
views::Views::register(design: &dyn TellsInStep, definitions: Definitions) -> Result<Self, GraphError>
views::Withdrawn::is_withdrawn_in(&self, view: &dyn Reader, id: &str) -> Result<bool, GraphError>
views::Withdrawn::withdraws(&self, by: &graph::Record) -> bool
views::keep<T: Any + Send + Sync>(of: &dyn Kept, name: &'static str, result: Arc<T>) -> Arc<T>
views::kept<T: Any + Send + Sync>(of: &dyn Kept, name: &'static str) -> Option<Arc<T>>
views::neighbours<R: Reader + ?Sized>(reader: &R, id: &str, link_types: Option<&[String]>) -> Result<Vec<Neighbour>, ViewsError>
views::stand_in::StandInKept::over(reader: &'a dyn Reader) -> Self
views::stand_in::StandInKept::with_chains(self, definition: Chains) -> Self
views::stand_in::StandInKept::with_count(self, which: Count<'_>, n: u64) -> Self
views::stand_in::StandInKept::with_network(self, definition: NetworkDefinition) -> Self
views::stand_in::StandInKept::with_withdrawn(self, ids: &[&str]) -> Self
views::stand_in::StandInKept::with_withdrawn_by(self, definition: Withdrawn) -> Self
views::stand_in::StandInResults::new() -> Self
views::stand_in::StandInResults::with_definitions(self, definitions: Definitions) -> Self
views::stand_in::StandInResults::with_records(self, record_type: &str, n: u64) -> Self
```
