# Interface 4: a kind's rules

**Status: proposed on 2026-12-02. Not agreed by the owner yet, except the points listed as decided in section 9,
which the owner settled on 2026-12-02.** It is one of the interface documents that section 4 of the
[module list](../modules.md) calls for. It says what a unit of `kinds` registers with `graph`, when each registered
rule is run, and what a rule may do when it runs.

**Built:** `graph` holds code, since build 1 of 8.

It is built on [reflow2 as found](../reflow2-as-found.md), sections 1 and 5, on a reading of reflow2 0.105.0's
source for this document, and on interfaces [2 (schema)](02-schema.md),
[3 (read view and write batch)](03-read-view-and-write-batch.md) and [5 (list of changes)](05-list-of-changes.md).

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `graph` | a place where a kind registers its rules, and the fixed points of a write or a read at which it runs them |
| Uses | `kinds` | each unit registers the rules of its kind |
| Uses | `tools` | registers every unit once, when it puts a design together; its handlers call a kind's constructor or status move |
| Uses | `callpath` | opens the batch with the writer's facts, and asks for the writer's credit before the commit |

This is rule 3 of the module list made concrete: **a rule about one kind of record lives with that kind**, and
`graph` holds none. `graph` compiles without `kinds`.

```mermaid
flowchart TB
  tools["tools: a handler"]
  kinds["kinds: one unit per kind"]
  gr["graph: a batch or a view"]
  tools -- "make this record; move this status" --> kinds
  kinds -- "registers its rules, once" --> gr
  kinds -- "reads and writes through the batch" --> gr
  gr -- "runs a registered rule at its point" --> kinds
  kinds -- "go ahead, a refusal, more writes, or fields for the reply" --> gr
```

## 2. The two places a kind's rule lives

| Place | Run when | Why it is there |
|---|---|---|
| **In the kind's own constructor or status move** | the kind's own tool is called (`add_requirement`, `set_decision_status`, and the like) | the rule belongs to that tool's behaviour and to no other tool |
| **Registered with `graph`** | any ordinary write or any full read of that kind, whichever tool makes it | the rule must hold however the record is reached, including through `create_node`, `create_edge`, `delete_node` and `get_node` |

Only the second place is an interface between modules, and it is what sections 3 to 6 describe. The first is plain
use of `graph` by `kinds` through interface 3. It is set out in section 7 because the two together are what
reflow2 does around a write, and each of reflow2's rules has to land in one place or the other.

## 3. The points at which `graph` runs a registered rule

| Point | When | The rule is handed | It may |
|---|---|---|---|
| Before a record is put | an ordinary batch is asked to put or change a record | the batch, to read; the record as it would be stored; the record as it is stored now, if any; the writer's facts | refuse |
| Before a link is put | an ordinary batch is asked to put a link | the batch, to read; the link; both end records; the writer's facts | refuse |
| Before a record is deleted | an ordinary batch is asked to delete a record | the batch, to read; the record | refuse |
| Before a link is deleted | an ordinary batch is asked to delete a link by itself. A link deleted with the record at one of its ends is guarded by that record's rules instead, as in reflow2 (owner's word of 2026-12-11) | the batch, to read; the link; the writer's facts | refuse |
| After a write | the write above has been made in the batch | the batch, to read and write; what was written; the writer's facts | add writes to the same batch; give named fields for the reply |
| When a record is read in full | a handler asks for a record's reading (in reflow2: `get_node` and `scan_nodes`) | a read view; the record | give named fields for the reply |

A rule registers for one record type, for one link type, or for every type. "Every type" has to be said on
purpose; reflow2 has one such rule, the mark that a record has been discontinued.

**The batch is handed to a rule as the write asks of interface 3 (`Writer`), not by its type (2026-12-23).** Rules are
kept as a list of functions, and no such function can be generic, so the trait is handed as `&dyn Writer`, or
`&mut dyn Writer` after a write. The stand-in batch runs the same rules, by the same function of `graph`.

**The writer's facts** are three things about the call that opened the batch: who the write is for, how that was
established, and the agent acting for them, if one was named. They come from the session (interface 9). `graph`
keeps them with the batch and hands them to a rule. It reads none of them itself.

## 4. What crosses

### From `kinds` to `graph`, once

| Ask | Given | Answer |
|---|---|---|
| Register a rule | the point; the type it is for (or every type); the rule; whether it runs on an import too (added 2026-12-05) | done. Asked only while a design is being put together |

### From `graph` to a rule, at each point

| Point | Answer the rule gives |
|---|---|
| Any "before" point | go ahead, or a refusal in the kind's own words |
| After a write | named fields for the reply, or none; it has written what it adds through the batch |
| When a record is read in full | a set of named fields and their values, or none |

### From `callpath`, once per batch

| Ask | Given | Answer |
|---|---|---|
| Credit the writer | the batch; the records the batch touched; the writer's facts | done: `kinds` draws the author links through the batch, before the commit |

## 5. Rules that hold

1. **Rules are registered once, when the design is put together, and the set never changes after.** Every design
   in one build of the program has the same rules. The set is fixed when the one putting the design together says
   so, or at the first view or batch asked for, whichever comes first: a view handed out must have a place for
   each in-step consumer's state (settled 2026-12-15).
2. **Only the rules registered for the type being written or read are run.** Putting a requirement runs the
   requirement's rules and no other kind's.
3. **Only the rules registered to run on an import run in an import batch** (interface 3, rule 6). They are the
   ones reflow2 0.105.0 runs at its one record write and one link write, which its import goes through too:
   a signature in someone else's name is refused; intent settled when the call has nobody established is refused; a link that would make a line of reasoning circular, give a step a second conclusion, or make a failed route support something is refused; and an acting agent is recorded beside an author link. A record that any other of today's rules would refuse still imports. (Changed on 2026-12-05,
   [detailed design 8](../detailed-design/08-exchange.md), choice X2, from "no rule runs", which would have let a hosted import forge a
   signature.)
4. **A refusal is passed up unchanged.** Its words are the tool's behaviour. The write it refused is not in the
   batch, and the batch stays open, as interface 3 says of any failed write.
5. **A "before" rule reads and does not write.** An "after" rule writes through the same batch. What it writes is
   checked against the schema and by the "before" rules, and starts no "after" rule of its own, so one write
   cannot set off a chain.
6. **The rules of one point run in the order they were registered, and stop at the first refusal.** The order is
   fixed, so the same write gets the same refusal every time.
7. **A rule does not scan.** It reads by key, by the links of a record, by an indexed property, or from a derived
   result (interface 5). What a reflow2 rule finds by scanning a whole type becomes a derived result in `views`.
   The read counter of interface 3 is what holds a rule to this in step 4.
8. **A read rule adds fields and changes none.** It never alters a stored property in the reply, never writes,
   and is not run by a scan of ids, a count or a search.
9. **A rule is handed the writer's facts, never the session.** Nothing about the connection, the client or the
   gateway reaches `kinds` through this interface.
10. **The writer's credit is drawn inside the batch, before the commit**, so a record and its author link are
    committed together or not at all.

## 6. Failures

| Failure | When | What it carries |
|---|---|---|
| Refused by a kind's rule | a "before" point | the kind's refusal, unchanged |
| A rule's own write was refused | after a write | the refusal of the added write; the first write is undone with it, by going back to a mark |
| A rule failed | any point | which rule, and the failure it met (storage failed, stopped) |
| Registered too late | a rule is offered after the design was put together | which rule. A fault in the build, not in any design |

## 7. Where each of reflow2's rules lands

Read from reflow2 0.105.0. "Constructor" means the kind's own constructor or status move, called by the tool's
handler; "registered" means one of the points in section 3.

| What reflow2 does | Lands | May refuse | May add writes | May add to the reply |
|---|---|---|---|---|
| A field is required to create a record and optional to revise it; a null on a required field is refused | constructor | yes | no | no |
| An unknown status, a second baseline on one artifact, or a content hash that has moved since the caller read it, is refused | constructor | yes | no | no |
| The near-match check: a new requirement, rule, capability, component or decision that reads like an existing one of its type is refused unless the caller says it is distinct or names what it replaces; for an interface or a constraint the match is only reported | constructor | yes | yes (the replacement link, and the links the new record inherits) | yes |
| The earlier content of a revised record is kept as a snapshot, when nothing already holds it | constructor | no | yes | yes |
| A write that would settle intent is refused, or recorded with a note, when it carries no owner's signature | constructor, and registered before a record is put, so `create_node` meets the same rule | yes | yes (the approver's signature link) | yes |
| A status move: requirement, decision, capability, verification | constructor | yes | yes (the signature link, where the move needs the owner) | yes |
| A signature link that names anyone but the caller is refused; a signature may not be removed by anyone but its signer. One goes with its record when the record is deleted, as in reflow2 (owner's word of 2026-12-11) | registered, before a link is put and before a link is deleted | yes | no | no |
| The acting agent is recorded beside the person it acted for | registered, after a write | no | yes | no |
| A link that would make a line of reasoning circular, or give a step a second conclusion, is refused | registered, before a link is put. Kept without the evaluator (decided on 2026-12-03) | yes | no | no |
| A link is watched for refuting something that stood before it, and the reply says what it refuted | not carried, to start (decided on 2026-12-03, with the reasoning evaluator). If the evaluator is added: registered, after a link is put, so `create_edge` says it too | no | no | yes |
| A typed link's own guard (for example: a ruling that parks something that can never be parked) | constructor of that link tool | yes | no | no |
| Deleting a record or a link that would lose a plan not on the record is refused | registered, before a link is deleted (a schedule link) and before a record is deleted (each type a schedule link joins, so the record's links, which go without their own rules, are guarded by it) (built 2026-12-11). A close (`close_increment`) puts the increment's plan on the record itself and then takes its items off through the unit that owns this rule, which lets that one delete through, as reflow2's close does (built 2026-12-16) | yes | no | no |
| `draw_edges`: every item is checked, every failure is named, and nothing is written if one fails | constructor, using a mark in the batch | yes | no | yes |
| What is worked out when a record is read: discontinued; a component's built reading; and others. A requirement's reason to exist and a verification's test reading need the reasoning evaluator and are not carried, to start (decided on 2026-12-03) | registered, when a record is read in full | no | no | yes |
| The records a write touched are credited to the caller with author links | called by `callpath` before the commit | no | yes | no |

Two things reflow2 does at these points belong elsewhere here. Keeping a paired property and its link in step is
`graph`'s (interface 3, rule 8), because the schema says which pairs exist. Dropping the derived results after a
commit does not happen: they are moved forward by the list of changes (interface 5).

## 8. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered (reflow2 as found) |
|---|---|---|
| Rules for one kind sit inside the general create, link and read functions | each rule is a unit's own, in its constructor or registered at a point | section 5 |
| A plain read of one record reaches the reasoning code, whatever its type | only the read rules of that record's type run, and the reasoning evaluator is not carried, to start (decided on 2026-12-03). One small rule gives a record that takes part in a line of reasoning a note that the line is stored and not evaluated; it looks at that record's own links and properties only (section 9) | section 5, the first coupling |
| Making any link starts the watch for refutations | no link starts it: the watch is not carried, to start (decided on 2026-12-03). If the evaluator is added, the watch is a rule registered for the link types that can refute, and reads a derived result | section 5, the second coupling |
| The near-match check writes the new record first, searches, and deletes the record again if the caller has not chosen | the check is scored before the write, the new record given to `search` as one of the batch's own, so a refused record is never written (decided 2026-12-05, detailed design 6, choice K2) | none; it removes a write and a delete that could itself fail |
| The text index is committed before the near-match search, so the search sees the batch | the check searches the index as of the last commit and also compares against the records the batch has made | section 8; interface 5 |
| The discontinued mark scans every decision; keeping earlier content scans every snapshot | the discontinued mark reads the withdrawn set from `views`; earlier content is found by the snapshots' `target_id`, an indexed property (decided 2026-12-05, detailed design 6, choice K3) | section 5; section 8 |
| The writer's credit is drawn when the call lets go of the design, and a failure there is only printed | it is drawn inside the batch and fails the batch | none; a record and its author link no longer part company |

## 9. Decided by the owner, and not decided

Decided on 2026-12-02:

- **The near-match check also compares against the batch's own records.** The text index holds committed records
  only (interface 5), so the check searches the index and also compares the new record against each record the
  batch has made so far, which it reads through the batch. A second near-alike record in one batch is caught, as
  it is in reflow2.

- **Which registered rules are kept for kinds that have no unit.** The module list names thirteen units, and none
  is for a line of reasoning. `create_node` and `create_edge` can still make those records and links, and an
  imported design may hold them. The rules that protect a signature and the owner's word are kept for every
  record type. The reasoning rules (a circular line, a second conclusion, the refutation watch) were not decided
  by this. They were listed for the owner, with the acceptance checks that depend on them, in
  [the reasoning rules](../reasoning-rules.md), and ruled on the next day (below).
- **A read rule that fails does not fail the read.** The reply is given without that rule's fields and says so,
  so a fault in one reading cannot hide a record.
- **The writer's credit failing fails the batch** (section 8, last row). reflow2 lets the writes stand and
  prints the loss.

Decided on 2026-12-03:

- **The reasoning evaluator is not carried, to start, and the guards are kept.** The guards on a link (a
  circular line, a second conclusion), with the small questions they ask about a step, are registered rules that
  run before a link is put (section 7). The rule that a computed check counts only through its kept record is
  kept with the verification kind, and `checks` reads it. The refutation watch, a requirement's reason to exist
  and a verification's test reading need the evaluator and are not carried, to start. No unit evaluates a line
  of reasoning. `create_node` and `create_edge` can still make those records and links, and an imported design
  keeps them. The list, with the lines carried and what the choice costs, is
  [the reasoning rules](../reasoning-rules.md), section 5.
- **A read says so.** A record that takes part in a line of reasoning carries one note, when it is read in
  full, that flo2-core stores the line and does not evaluate it. The rule asks one question of the record's own
  links and properties and scans nothing (rule 7); it adds a field and changes none (rule 8).
- **Where the kept parts sit**, decided later the same day. The note on a read is registered for every record
  type, because a record of any type can be a premise. It is the second rule registered for every type, after
  the discontinued mark (section 3), and a plain read of any record then still runs one small rule that looks at
  that record's links, and never the evaluator. The guards and the note sit in the unit "typed links and their
  review", and the kept-record rule in the verification unit, with no unit of their own.

Decided on 2026-12-05, with [detailed design 5](../detailed-design/05-search.md), choice T5:

- **How the near-match check scores a record that is not in the index.** `search` scores the batch's own records
  as if they were in the index (their documents and words counted in the scoring statistics), and the hits come
  back with the new record's own score, so reflow2's comparison is kept without writing the record into the
  index ([interface 15](15-text-search.md), section 2).

Decided on 2026-12-05, with [detailed design 6](../detailed-design/06-kinds.md):

- **Which derived results the rules need.** The withdrawn set (decided with detailed design 4, choice V6). Which
  snapshot holds which earlier content needs none: a record's snapshots are read by their `target_id`, an indexed
  property (choice K3). Any other is added to `views` when the rule that needs it is brought over.
- **The near-match check is scored before the write** (choice K2), as section 8 says.

Decided on 2026-12-05, with [detailed design 8](../detailed-design/08-exchange.md):

- **Which rules run in an import batch** (choice X2): the four of rule 3, each registered to run on an import too
  (section 4).

## 10. What a check of this interface would show

For step 4.

- Putting a record of one kind runs no rule of another kind (counted where the rules are run).
- The same refusal comes back whether a record is made through its own tool or through `create_node`, for each
  rule registered before a record is put.
- A refused write leaves the batch as it was, and the batch can go on.
- An import batch stores a record that a registered rule would refuse, unless that rule is registered to run on an
  import too; an imported author link in someone else's name is refused.
- Two near-alike records made in one batch: the second is refused, in reflow2's words.
- No rule reads every record of a type (held with the read counter, at 1,000 and at 10,000 records). *Checked with
  build 5, step 11 (moved on the owner's word of 2026-12-12): every write of `kinds` is made at both sizes and reads
  the same number of stored items (`crates/host/tests/reads_do_not_grow.rs`), and the sources of `kinds` are read
  for every ask for a whole type, each of which must be on the short named list of detailed design 6, section 6
  (`crates/host/tests/whole_type_reads.rs`), so that a path no call of the test takes is held too.*
- A record and its author link are both present after a commit, and both absent after a discard.
- A read of one record gives the same extra fields as reflow2 0.105.0 gives for the same record of the same
  design.

How the second point is checked, as built (2026-12-12): `kinds` registers no rule to run before a record is put. A
record's guards, the owner's word and the near-match check, are its units' code, and reflow2 words them with each
tool's own name; the replay of reflow2's captures holds those words for each tool. The six rules it registers to run
before a link is put (the signature is the caller's own, and the reasoning guards) are checked the same way the
point says: each rule's own words, from a plain put, come back whole from every tool that can draw that link, read
from the design's rule set so a rule registered later without a case fails the check. Since build 7 of 8, step 4
(2026-12-21), `kinds` registers four rules to run before a record is put, one for each type whose value settles
intent: where nothing establishes the caller, no write settles. Each is checked the same way, through `create_node`
and `create_nodes`, in the same test (`crates/tools/tests/a_rule_on_every_route.rs`).

## 11. The names in the code

The names `graph` makes public for a kind's rules, beside what each belongs to in this document. The rest of
`graph`'s names are in [interface 3](03-read-view-and-write-batch.md), section 9, which says how the test reads
these sections (`crates/host/tests/public_names.rs`; `graph` came under it on 2026-12-15).

What `kinds` itself makes public, the function that registers every unit's rules among it, is in
[interface 13](13-what-a-kind-offers.md), section 9.

| What it belongs to | Names in `graph` |
|---|---|
| One rule: its name, the type it is registered for, and whether it runs on an import too (sections 2 and 3) | `graph::Rule`, `graph::Rule::name`, `graph::Scope`, `graph::Scope::of`, `graph::Rule::on_import_too` |
| The six points a rule runs at | `graph::Rule::before_record_put`, `graph::Rule::before_link_put`, `graph::Rule::before_record_delete`, `graph::Rule::before_link_delete`, `graph::Rule::after_write`, `graph::Rule::when_read` |
| What a rule is handed: the record or link about to be put, and what was written | `graph::RecordPut`, `graph::LinkPut`, `graph::Written`, `graph::Written::type_name` |
| The named fields a rule adds to a reply | `graph::Fields` |
| Registering a rule while a design is put together, and the seal after which none is taken; and the first as a trait, which the open design and its stand-in answer (added 2026-12-23) | `graph::Design::register_rule`, `graph::Design::seal`, `graph::RunsRules` |
| The registered rules, and how many times each has run (section 10, counted where the rule runs) | `graph::Design::rules`, `graph::RuleSet`, `graph::RuleSet::len`, `graph::RuleSet::is_empty`, `graph::RuleSet::listed`, `graph::RuleSet::runs` |

## 12. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
graph::Design::register_rule(&self, rule: Rule) -> Result<(), GraphError>
graph::Design::rules(&self) -> Option<&RuleSet>
graph::Design::seal(&self)
graph::Rule::after_write(name: impl Into<String>, scope: Scope, rule: impl Fn(&mut dyn Writer, &Written, &WriterFacts) -> Result<Fields, GraphError> + Send + Sync + 'static) -> Rule
graph::Rule::before_link_delete(name: impl Into<String>, scope: Scope, rule: impl Fn(&dyn Writer, &Link, &WriterFacts) -> Result<(), GraphError> + Send + Sync + 'static) -> Rule
graph::Rule::before_link_put(name: impl Into<String>, scope: Scope, rule: impl Fn(&dyn Writer, &LinkPut<'_>) -> Result<(), GraphError> + Send + Sync + 'static) -> Rule
graph::Rule::before_record_delete(name: impl Into<String>, scope: Scope, rule: impl Fn(&dyn Writer, &Record) -> Result<(), GraphError> + Send + Sync + 'static) -> Rule
graph::Rule::before_record_put(name: impl Into<String>, scope: Scope, rule: impl Fn(&dyn Writer, &RecordPut<'_>) -> Result<(), GraphError> + Send + Sync + 'static) -> Rule
graph::Rule::name(&self) -> &str
graph::Rule::on_import_too(self) -> Rule
graph::Rule::when_read(name: impl Into<String>, scope: Scope, rule: impl Fn(&dyn Reader, &Record) -> Result<Fields, GraphError> + Send + Sync + 'static) -> Rule
graph::RuleSet::is_empty(&self) -> bool
graph::RuleSet::len(&self) -> usize
graph::RuleSet::listed(&self) -> Vec<(&str, &'static str, Option<&str>)>
graph::RuleSet::runs(&self, name: &str) -> u64
graph::RunsRules::register_rule(&self, rule: Rule) -> Result<(), GraphError>
graph::Scope::of(type_name: impl Into<String>) -> Scope
graph::Written::type_name(&self) -> &str
```
