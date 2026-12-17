# Interface 5: list of changes

**Status: proposed on 2026-12-02. Not agreed by the owner yet, except the points listed as decided in section 8,
which the owner settled on 2026-12-02.** It is one of the interface documents that section 4 of the
[module list](../modules.md) calls for. It says what `graph` gives `views` and `search` when a batch commits, and
what they give back.

**Built:** `graph` holds code, since build 1 of 8.

It is built on [reflow2 as found](../reflow2-as-found.md), sections 2 and 8, and on
[interface 3 (read view and write batch)](03-read-view-and-write-batch.md).

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `graph` | builds the list of what a batch changed, and tells each consumer |
| Uses | `views` | keeps its derived results current from each list |
| Uses | `search` | keeps the text index current from each list |

This is rule 4 of the module list made concrete: derived results are **kept current from each committed batch's
list of changes** and are not thrown away on a write.

The writer is handed the list too, in the receipt its commit answers with
([interface 3](03-read-view-and-write-batch.md), section 3), and until 2026-12-16 nothing above `graph` read it
there. Stage 12 of `callpath` is designed to: it reads a write's own list for which records and links the write
named, and so learns whether the write touched an open increment
([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; built with the third step of the increment
"increments have teeth"). It is not a consumer: it registers nothing, keeps no state with `graph` and is told
nothing. It reads the one receipt of its own commit, after the commit, and asks nothing new of `graph`. The
commit of an import is `exchange`'s, so no receipt of it reaches `callpath`, and an import's list is not read.

Since 2026-12-17, with the eighth step of the same increment: the stage's reading also takes from the list which
functions the write made or moved the `status` of, which links it deleted or drew, and which decisions and deferral
markers it changed, that can leave a function with nothing behind it and nothing setting it aside, to say when the
write left a function built with no requirement behind it (interface 10, section 11). For that it reads the names of
the properties a record entry says changed. It is still not a consumer.

## 2. The list

One list per commit. It holds:

- the commit number before and the commit number after;
- the entries, in the order the batch made them, each one of:

| Entry | What it carries |
|---|---|
| Record created | its type and id |
| Record changed | its type and id, and the names of the properties that changed |
| Record deleted | its type and id |
| Link created | its type and both ends |
| Link changed | its type and both ends |
| Link deleted | its type and both ends |

An entry says **which** record or link, not what it holds. A consumer that needs the old or the new content reads
it: it is handed a view of the design as it was before the commit and a view as it is after.

Several writes to one record in one batch come out as one entry. A record created and deleted in the same batch
does not appear. Deleting a record lists each of its links as deleted, before the record.

## 3. Two kinds of consumer

| Kind | Who | When it is told | What that buys |
|---|---|---|---|
| **In step** | `views` | before the new view is handed to anyone | records, links and derived results read through one view are all as of one commit number |
| **Follows behind** | `search` | after the commit, off the writer's path | a write does not wait for the text index |

A consumer registers once, when the design is put together, and says which kind it is.

## 4. What happens at a commit

```mermaid
sequenceDiagram
  participant W as writer (a batch)
  participant G as graph
  participant S as store
  participant V as views (in step)
  participant X as search (follows behind)
  W->>G: commit
  G->>G: build the list of changes
  G->>S: commit the writes and the list, as one batch
  S-->>G: new commit number
  G->>V: list, view before, view after, your state before
  V-->>G: your state after
  G->>G: swap in the new view with the new state
  G-->>W: receipt
  G-)X: list, view before, view after
  X-)G: caught up to this commit number
```

1. The batch is closed. Each kind's rules have run (interface 4). `graph` builds the list.
2. `graph` commits to the store: the batch's writes **and the list itself**, as one commit.
3. `graph` takes a view at the new commit number and calls each in-step consumer with the list, the view before,
   the view after, and that consumer's state as of the commit before. The consumer returns its state as of this
   commit.
4. `graph` makes the new view the current one, with every in-step consumer's new state attached, in one swap.
   Anyone who asks for a view from now on gets the new one. Anyone holding the old view keeps the old state.
5. The writer gets its receipt, and the next batch may open.
6. Each follow-behind consumer is told. When it has taken the list in, it confirms the commit number it has
   reached.

## 5. What crosses

### From `graph` to a consumer

| What | When |
|---|---|
| The list, the view before, the view after | every commit, in commit order, with none left out |
| The consumer's own state as of the commit before (in-step consumers only) | with the list |
| "Everything may have changed" in place of a list | when a list is over a size limit (an import), or a list is missing |

### From a consumer back to `graph`

| What | Who | When |
|---|---|---|
| Its new state, which `graph` attaches to the new view without knowing what is in it | in step | answering the call |
| "Caught up to commit number N" | follows behind | after taking a list in |
| "I failed" | either | in place of the above |

### Asked of `graph` by a consumer

| Ask | Answer |
|---|---|
| The lists after commit number N | each stored list in order, or "everything may have changed" if one is no longer kept |

## 6. Rules that hold

1. **Lists arrive in commit order with none left out.** A consumer never sees commit 12's list before commit 11's.
2. **A derived result never fails a write.** By the time a consumer is called the commit is on disk. If a
   consumer fails, its state is dropped, the failure is reported, and the state is built again from a view the
   next time it is asked for. A consumer that panics has failed in the same way: `graph` catches the panic and
   reports it with the panic's words (owner's word, 2026-12-06).
3. **A consumer with no state is not called.** It builds its state from a view the first time it is needed. So a
   design that is opened and never asked for a derived result pays for none, and opening scans nothing.
4. **An in-step consumer does not write to the design** and does not ask for a batch. It reads the two views and
   returns.
5. **A follow-behind consumer may be behind, and must not answer behind.** Asked a question on a view at commit
   number N, it first catches up to N. A search therefore always reflects every commit before the view it is
   asked on.
6. **A list is kept in the store until every follow-behind consumer has confirmed it.** After the program stops
   without warning, a consumer asks for the lists after the last commit number it holds and replays them. Nothing
   is rebuilt by scanning, and nothing has to be written at close to make the next open quick. A list is written
   only when a follow-behind consumer is known: one registered now, or one whose confirmed number the store holds
   from before. With none, no list is kept. A confirmation is written with the next commit, not in a commit of its
   own, so after a stop without warning a consumer can be handed a list it had already confirmed (settled 2026-12-15).
7. **"Everything may have changed" always works.** A consumer that is given it, or that finds it holds a commit
   number the store does not know, builds again from a view. That is the one path that scans, and it is reported
   when it is taken.
8. **Derived results answer for committed state.** Inside a batch, a module reads through the batch (interface 3),
   which sees the batch's own writes; a derived result read there is as of the last commit.

## 7. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered (reflow2 as found) |
|---|---|---|
| Any write, even one staged in a batch and later discarded, drops every derived result; the next call rebuilds by full scan | each derived result is moved forward by the list | section 2; section 8 |
| A derived result can be read while a batch is half written | derived results are as of a commit, and swap in with the view | section 2 |
| The text index is committed on every write outside a batch, and before a search inside one | the index follows behind and catches up when a search needs it | section 8 |
| The text index is trusted at open only if a marker written at close matches; otherwise it is rebuilt by scanning | the lists not yet confirmed are replayed; no marker | section 2, the text index's marker |
| A search hit's linked records cost about 27 link scans per hit | `search` reads them from `views`, which is as of the same commit | section 8 |

## 8. Decided by the owner, and not decided

Decided on 2026-12-02:

- **The near-match check inside a batch.** Before a new record is made, its kind's rule searches for an existing
  one that reads alike. The text index does not hold the batch's own uncommitted records, so a second near-alike
  record made in the same batch would be missed by the index alone. The rule therefore also compares against the
  records the batch has made so far, which it reads through the batch. reflow2 pays for the same thing by
  committing the index before every such search. Which acceptance checks depend on the exact result is a step-4
  matter.
- **`views` does not follow behind, to start.** Every derived result is moved forward when a batch commits. A
  result that is costly to move forward and seldom read may follow behind later, only if a measurement asks for
  it.
- **A write that leaves a record unchanged makes no entry** (also in interface 3).

Decided on 2026-12-05, with [detailed design 3](../detailed-design/03-graph.md), choice G7:

- **The limits.** A list of more than 10,000 entries is kept as "everything may have changed", and at most 1,000
  unconfirmed lists are kept, after which the oldest is dropped and its consumer is told "everything may have
  changed". Both are starting numbers, set again from the 100-at-once run.
- **How a follow-behind consumer is told** (choice G6). `graph` starts no thread: it tells the consumer a list is
  ready, and the consumer takes it in on its own time, at the latest before it answers (rule 5).

Not decided:

- **Other follow-behind consumers.** reflow2 keeps an export file current after writes. Whether flo2-core does is
  a matter for the import and export file's document; this interface would carry it without change.

## 9. What a check of this interface would show

For step 4.

- After any sequence of batches, each derived result equals the same result built fresh from a view (run over
  many random sequences).
- A view taken before a commit still reads the derived results as they were before it.
- A consumer made to fail does not fail the write; its result is built again and equals the fresh one.
- A consumer that panics is reported as failed, and the write stands.
- With the program killed between the store's commit and the index taking the list in, the next search is correct
  and no scan was made (counted at the store).
- A search asked on a view at commit N finds a record written in commit N.
- A write's time does not grow with the size of the design for a fixed-size batch (measured at 1,000 and at 10,000
  records), on the RocksDB store. The in-memory store, for tests and scratch, copies each changed key space at a
  commit and is not held to it (owner's word, 2026-12-06; detailed design 1).

## 10. The names in the code

The names `graph` makes public for the list of changes and its consumers, beside what each belongs to in this
document. The rest of `graph`'s names are in [interface 3](03-read-view-and-write-batch.md), section 9, which says
how the test reads these sections (`crates/host/tests/public_names.rs`; `graph` came under it on 2026-12-15).

| What it belongs to | Names in `graph` |
|---|---|
| One commit's list and its entries (section 2) | `graph::ChangeList`, `graph::ChangeList::is_empty`, `graph::Change` |
| What a consumer is handed for one commit: the list, or "everything may have changed"; and the size over which a list is handed on that way | `graph::Changes`, `graph::Changes::after`, `graph::LIST_LIMIT` |
| An in-step consumer: registering it, the state it keeps with a view, and its failure at a commit (sections 3 to 5) | `graph::InStepConsumer`, `graph::Design::register_in_step`, `graph::ConsumerId`, `graph::DerivedState`, `graph::View::attach_derived`, `graph::ConsumerFailure` |
| A follow-behind consumer: registering it with its bell, and "caught up to commit number N" | `graph::Design::register_follower`, `graph::FollowerId`, `graph::Bell`, `graph::Design::confirm` |
| The lists after commit number N, and how many unconfirmed lists are kept | `graph::Design::lists_after`, `graph::View::lists_after`, `graph::ListsAfter`, `graph::LISTS_KEPT` |

## 11. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
graph::ChangeList::is_empty(&self) -> bool
graph::Changes::after(&self) -> CommitNumber
graph::Design::confirm(&self, follower: FollowerId, through: CommitNumber)
graph::Design::lists_after(&self, after: CommitNumber) -> Result<ListsAfter, GraphError>
graph::Design::register_follower(&self, name: &str, bell: Bell) -> Result<FollowerId, GraphError>
graph::Design::register_in_step(&self, consumer: Arc<dyn InStepConsumer>) -> Result<ConsumerId, GraphError>
graph::InStepConsumer::move_forward(&self, changes: &Changes, before: &View, after: &View, state: &DerivedState) -> Result<DerivedState, String>
graph::InStepConsumer::name(&self) -> &str
graph::View::attach_derived(&self, consumer: ConsumerId, state: DerivedState) -> DerivedState
graph::View::lists_after(&self, after: CommitNumber) -> Result<crate::ListsAfter, GraphError>
```
