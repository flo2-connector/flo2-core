# Interface 6: a check

**Status: proposed on 2026-12-02. On that day the owner agreed the points listed as decided in section 8; the
rest is not agreed yet.** It is one of the interface documents that section 4
of the [module list](../modules.md) calls for. It says what a unit of `checks` takes and what it returns, and how
a report is made of checks.

**Built:** `checks` holds code, since build 5 of 8.

It is built on [reflow2 as found](../reflow2-as-found.md), sections 4 and 8, on a reading of reflow2 0.105.0's
source for this document, and on interfaces [3 (read view and write batch)](03-read-view-and-write-batch.md),
[4 (a kind's rules)](04-a-kinds-rules.md) and [5 (list of changes)](05-list-of-changes.md).

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `checks` | the checks, each its own unit, and the reports that are named sets of them |
| Uses | `tools` | the handlers of the fourteen report tools ask for a report |
| Uses | `planning` | asks whether a planned thing is delivered, and answers what three reports say of increments (since 2026-12-30) |
| Uses | `hub` | carries a report or a change's spread from one member of a hub to the next |

A check itself uses `graph` (a read view), `views` (derived results), `schema` (which types exist and how a link
reads) and `kinds` (what a kind says about one of its records, for example whether a decision has been
discontinued).

```mermaid
flowchart TB
  tools["tools: a report tool's handler"]
  hub["hub"]
  report["checks: a report"]
  check["checks: one check"]
  shared["shared results of this run"]
  view["a read view, with its read counter and stop signal"]
  tools -- "run this report, with these arguments" --> report
  hub -- "run this report on a member" --> report
  report -- "run" --> check
  check -- "findings, did not look, cannot know, or stopped" --> report
  check -- "reads" --> view
  check -- "asks for" --> shared
  shared -- "reads once" --> view
  report -- "the reply, and what was not computed" --> tools
```

## 2. The three things in `checks`

| Thing | What it is |
|---|---|
| **A check** | one unit. It looks for one thing that is missing or wrong in a design, and returns findings |
| **A shared result** | something several checks need and none should work out twice: counts by type, the set of discontinued records. In reflow2 the evaluation of the lines of reasoning is a third; flo2-core does not carry it, to start (section 8), and this is the place it would take |
| **A report** | a named set of checks, the order they run in, and how the result is cut to the size and time allowed |

Not every report tool is a set of checks. `propagate_from` walks outward from the records it is given, and
`graph_report` and `arrival_delta` each read the design their own way. Each of those is a report with its own
unit of work in place of checks. The rules in section 5 hold for all of them.

**A finding** is what reflow2 calls a gap, with the same fields, because the tools' replies carry them:

| Field | What it holds |
|---|---|
| id | `gap:` and 16 hex digits, worked out from the check's name and the ids the finding is about (rule 4) |
| source | the name of what was found. reflow2 0.105.0 has 73 such names, raised by 53 detecting functions |
| scope | project, phase, component or capability |
| severity | a number from 0 to 1 |
| title, description | prose |
| affected ids | the records the finding is about |
| suggested depth | how far around those records to look |
| evidence | what was read that shows it |

## 3. What crosses

### Asked of one check

| Ask | Given | Answer |
|---|---|---|
| What are you | nothing | its name; the names of the findings it can raise; the shared results it needs; the record types that must be present for it to apply |
| Run | a read view with a read counter and a stop signal; the shared results of this run | one of three answers, and its type makes it say which: it looked, with its findings (none is a good answer); it did not look, with what is missing; or it cannot know, with what the design does not say. Or "stopped" |

**What a check is handed, in the code (added 2026-12-16).** The read view reaches a check as the read asks of
interface 3 and nothing else of a view, and the results the design keeps current reach it as the kept results of
that view, asked with no view (interface 14, section 2). Both are traits, so a check, a run of checks and a report
take anything that answers them, and a check asks whether its call was stopped through the read asks. In the program
that is a read view and what `views` keeps for it, which the handler hands over together. In `checks`' own tests it
is the stand-in each of `graph` and `views` ships for tests, with no store and no open design.

### Asked of the shared results

| Ask | Given | Answer |
|---|---|---|
| A shared result | which one | the result, worked out on first ask from the view and kept for the rest of the run; or read from `views` when it is one the design keeps current |

### Asked of `checks` for another design (added 2026-12-25)

A step may rest on a record of another design, by a reference to it. `checks` opens no design and does not use `hub`.
It says which references to read, reads a record for another design's sake, and finds what was read beside the view it
is handed (interface 3, section 3). `hub` asks both, through `tools`
([interface 8](08-find-a-design-by-its-id.md), section 3, "What a design's reasoning rests on elsewhere").

| Ask | Given | Answer |
|---|---|---|
| Which references does its reasoning rest on | a read view, and the kept results of it; what `kinds` says of the references a design keeps | each reference that is a premise of a step, what a step concludes, or either end of a contradiction: its id here, the other design's id and the record's id there |
| What do these records read, for a reference to them in another design | a read view of the design that holds them, and the kept results of it; its id; the records' ids | one reading each: whether it was read, is no longer there (stale) or could not be read (unreachable); holds, fails or unknown, and why; how far it is shown there; and what it holds only under there, each marked with the design |

A reference none of the readings covers is unknown, and never holds. Where a call was handed readings, what is worked out
from them is kept with them and not with the view.

### Asked of `checks` by a handler

| Ask | Given | Answer |
|---|---|---|
| Run a report | which report; a read view, and the kept results of it (interface 14, section 2; added 2026-12-16); the tool's arguments (the size allowed, a region and depth, the time allowed); when the call arrived | the reply's content, and a list of what was not computed and why |
| Record an acknowledgement | a write batch; the findings' ids; the reason; the owner's signature | done: an accepted decision per finding, a link to it from each record the finding is about, and the signature link, all or none |
| Record the questions a finding raised | a write batch; the finding; the answers | done: a question and its links |
| Which functions a write left built with no requirement behind them | the same view; the entries of the write's list of changes (interface 5) | nothing, when none reads so. Otherwise each function (a Capability record) that reads `realized` or `verified`, has no SATISFIES link out of it to a requirement still wanted, is not withdrawn, is under no open deferral and whose finding `unmotivated_capability` is not acknowledged, among the functions the entries show the write changed something of: a function made, or one whose `status` changed; the `from` end of a SATISFIES link deleted; the record a deleted OBSOLETES link ended at, and the records a Decision whose `status` changed is drawn OBSOLETES to; the functions that satisfy a requirement the write left withdrawn or dropped (since 2026-12-24); the subject of a deferral marker the write deleted, changed, invalidated or withdrew, or whose ending record stands again (since 2026-12-24); and the record whose finding an acknowledging Decision acknowledges, when that decision's `status` changed, it was withdrawn (since 2026-12-24), or the GOVERNED_BY link from the record to it was deleted. Each is answered with its id, its name as an item is shown and its status, in order of id. It is the reading of the gap check `unmotivated_capabilities`, by the one function that check asks, so a function answered here is one that check names on a design that holds a requirement ([detailed design 7](../detailed-design/07-checks.md), "A function built with no requirement behind it"). Asked by `tools` for `callpath`'s stage 12, after the two rows above, on a design with an open increment; it writes nothing. Designed 2026-12-17 and built with the eighth step of the increment "increments have teeth" |
| Which functions a write left with no module delivering them | the same view; the entries of the write's list of changes (interface 5) | the ids, in order of id, of each function (a Capability record) the write made, whose ALLOCATED_TO or PART_OF_FLOW link it deleted, or whose component or flow it withdrew (since 2026-12-24), that has neither link out of it to a component or a flow that stands, is not withdrawn and whose finding `unallocated_capability` is not acknowledged, on a design that holds a component or a flow; none, when there are none; and, beside them, the components and flows that delivered one of them and were withdrawn. It is the reading of the gap check `unallocated_capabilities`, by the functions that check asks, its condition for asking at all included, so a function answered here is one that check names. A function the write made is read from the entries: it holds only the links the write drew. Asked by `tools` for `callpath`'s stage 12, on every design; it writes nothing ([detailed design 7](../detailed-design/07-checks.md), "A function no module delivers"). Built on 2026-12-18 with step 7 of the increment "a change leaves something owed" |
| What stands unanswered behind a source (added 2026-12-17, with step 1 of the increment "a change leaves something owed"; a write's reply asks it since step 3 of the increment, through `tools` after the write's commit, and the gap list and the loop's reading ask it with step 4) | a read view; the table of the direct thread and, for one source, what withdraws a record, both `kinds`' data ([interface 13](13-what-a-kind-offers.md), section 2, "Asked by `checks`"); then either one source by its type and id with an allowance of stored items, or the kept results of the view and the time allowed, for the whole design. And, for a write's reply, the commit's list of changes, from which the sources to read are named | for one source: nothing, when the record is no source by the table, is an acknowledging decision, holds no words time, is withdrawn, or has nothing unanswered behind it. Otherwise the source, when its words last changed, and each item behind it that has not answered since, with the time it last answered if it ever did. An item is a file or a check at the start of a row of the table that leads to the source; it is unanswered while its answer time is absent or not later than the source's words time, so a tie reads unanswered. A withdrawn record is neither crossed nor listed, a requirement marked `dropped` is not crossed on the way to a decision, an item whose standing the table rules out is not listed, and a record on the path between an item and the source is never listed. For one source the walk reads within its allowance, counted in the stored items the store reads: before each ask it reserves the most the ask can read and makes no ask it cannot afford, and afterwards it takes off what was read (a record's times 1, a record 1 when it is there, each far end of a link 1, nothing for what is not there). It asks for the links into a record through `graph`'s limited ask, which passes over at most one key more than it is asked for (interface 3, section 3). Where the allowance ends the walk, the answer holds what was found by then and says there may be more; a walk ended before its first item answers the source with no item and "more". What is left of the allowance is handed back, so one allowance holds the readings of one write. The sources a write named are its records of a kind of source that it created, or changed in their words or in the standing they are told by, the changed first, acknowledging decisions left out; naming them reads nothing. For the whole design: every source with at least one item, in the order of the table's kinds of source and then of id, uncapped; kept with the view for one commit under a name of its own (interface 14, section 2), so a second ask at that commit reads nothing; stopped, with nothing kept, when the call's time is used. Worked out on each ask from the two times `graph` keeps (interface 3, rule 9) and never stored as a mark. [Detailed design 7](../detailed-design/07-checks.md), "What stands unanswered behind a source" |
| What is not said of how much is delivered (added 2026-12-23, on the owner's word that a part is never read as the whole; asked by the handlers of the five reports that say what is delivered) | a read view, with the kept results of it and the time allowed for the whole design; or the ids of what is scheduled for one moment | the requirements that would read delivered if what satisfies them were all of it, one row each, with the functions the question is about and the id that records "together they are all of it"; those covered in part, the same way; those that wait only on a requirement they were split into; the passing checks behind delivered requirements that say what they did not show, one row each, with those requirements; the requirements, not delivered, that rested on something withdrawn, or whose pieces were marked `dropped`, one row each, with the functions, checks, files, components or pieces; the requirements that read delivered without a withdrawn or a dropped piece, the same way; and how many links say nothing. The whole design's answer is kept with the view for one commit, and one stopped for time is not given at all |
| Whether an acknowledgement says that several functions are all of a requirement together (added 2026-12-23; asked by the handler of `acknowledge_gaps`, for its reply) | a view, the id it was given under and the ids it names | the requirement and those functions, or nothing |
| The two answers a person gives in words to what stands unanswered (added 2026-12-17, with step 2 of the increment "a change leaves something owed"; asked by the handler of `acknowledge_gaps`, for its reply) | for the two ids: a source, an item for the first of them, and the time the source's words last changed. To tell an acknowledgement as an answer: a view, the table of the direct thread, the id the acknowledgement was given under and the ids it names | the id under which "looked at, no change needed" is recorded for one item behind one source, and the id under which "wording only" is recorded for every item behind one source: each `gap:` and 16 hex digits, as a finding's id is, and each holds the source's words time, so an answer holds for the words it was given on. The reading above carries both on its rows. It looks the acknowledgement up for an item it would otherwise list, the source's first and then the item's, and leaves the item out while the acknowledging decision is accepted; nothing marks the item. "Wording only" covers every item behind the source until its words next change, a file drawn behind it afterwards included. And whether an acknowledgement is one of the two as the design now stands, and which: it is when one of the ids it names is a source that holds a words time and stands, and its id is that source's own or its id for another of the ids named. [Detailed design 7](../detailed-design/07-checks.md), "Two answers given in words" |

### Asked by `planning`, and asked of it (added 2026-12-30)

Everything about increments is the module `planning`'s since that day, and what a handler asks about them is in
[interface 18](18-increments.md). Two things cross between it and `checks`, each as a trait of `checks`:

| Ask | Given | Answer |
|---|---|---|
| Whether a planned thing is delivered (`ReadsDelivery`) | a read view, with the kept results of it where the caller has them; a record's id | the one reading of delivery that every report here asks: how a requirement stands, whether a function is built and checked, why a thing is wanted by nobody, and the questions that reading leaves open |
| What the reports say of increments (`ReadsPlans`) | the view and the kept results a report was given; for what is open now, the increment the session holds and the time allowed | every open increment, for `loop_status` and `graph_report`; and the open increments as they stand now, for what is open in the design. `checks` may not use `planning`, so the handler hands the report who answers |

The reading of delivery is one function's (`gaps::delivery::Deliveries::standing`, private to `checks`, worked out once for
a commit): how a requirement stands, by
what its links say of how much they cover. Every row above and every report that says what is delivered asks it, so two
of them do not disagree on a requirement (2026-12-23, the owner's word that a part is never read as the whole, and, the
same day, that what an accepted decision has withdrawn no longer counts, and that a requirement marked `dropped`
reads as a withdrawn one;
[detailed design 7](../detailed-design/07-checks.md), "What a link covers").

## 4. The fourteen tools

Twelve until 2026-12-14. That day the owner moved `reconcile_artifacts` to the module `reconcile` before it was
built ([interface 17](17-the-design-compared-with-what-the-outside-reports.md)), and added `choices_in_doubt` and
`repair_report`. `reasoning_report` is the fourteenth since 2026-12-25.

| Tool | Reads or writes | Made of |
|---|---|---|
| `detect_gaps` | reads | every check |
| `loop_status` | reads | a floor that is always worked out, then five timed sections in a fixed order: the confirmation ledger, reasoning, loop closure, gaps, defects. The reasoning section says what the reasoning of the design still owes, with its lines in `next`; it is absent on a design that holds no step (since 2026-12-24; from 2026-12-05 until then a fixed reading that the reasoning was not evaluated) |
| `what_next`, `closure_report`, `open_questions`, `unclaimed_findings`, `graph_report`, `arrival_delta` | read | their own units. Which of them run checks is read from the source when each is brought over. Since 2026-12-16 `what_next`'s handler also asks, beside the bands, what is next in the current increment (section 3); the tool's own report is unchanged |
| `propagate_from` | reads | a walk outward from the given records, to a depth (5 unless asked); and then, on a design with an open increment, a reading of which open increments the walk's radius reaches (section 3; built 2026-12-16) |
| `acknowledge_gaps` | writes | records an acknowledgement for each finding it is given |
| `gap_to_prompt` | writes once answers are supplied | one finding turned into questions |
| `choices_in_doubt` | reads | its own unit (build 5 step 15): every check with a failed run or recorded failing, every unresolved drift event and every open defect finding, each walked up two links to the accepted decisions that govern what it reaches. Every such decision comes back, in id order, with the news and the path that led to it; nothing is ranked and nothing is re-opened |
| `repair_report` | reads | its own unit (build 5 step 15): the live changes recorded as a repair, counted by what each author said (the cause corrected, a symptom contained, or nothing), with each standing patch beside the fix it stands in for. `loop_status` carries its two counts in one line |
| `reasoning_report` | reads | its own unit (2026-12-25): a line of reasoning read back whole, from one claim or over the design, each claim as the evaluator reads it for `get_node`, with what the whole rests on, what of it cites no source, what is contested and what has no support |

## 5. Rules that hold

1. **A check reads through the view it is handed and through nothing else.** It holds nothing a writer waits on,
   so a long report never delays a write.
2. **A check writes nothing.** The two tools that write do it afterwards, through a write batch and through the
   constructors of `kinds` (interface 4), so the owner's-word rule is the same one every other write meets.
3. **A check that stops or fails loses only itself.** The report carries on, and names the check in what was not
   computed: which section, what it would have said, which call gives it, why it did not run, and whether it had
   started. **A check that did not look never answers that it found none** (2027-01-01; the knowledge graph template's rule
   on absence). It did not look when it passes over records it would otherwise judge, because something it needs is not in
   the design. One whose own subject the design does not hold has looked, and there is none. The run keeps of every check
   which it was (`checks::WhetherLooked`), and three reports say it.
4. **A finding's id is fixed by what it is about.** It is the check's finding name and the sorted affected ids,
   put through the same hash reflow2 uses. A finding that counts a whole population uses the name and the word for
   the whole in place of the ids, so it keeps its id as the population grows. The ids must equal reflow2's,
   because an acknowledgement is a stored decision whose id is made from the finding's id, and it has to go on
   matching after an import.
5. **A finding is open until an accepted acknowledgement of it exists.** An acknowledgement has no end date. When
   the records a finding is about change, its id changes, and it is open again.
6. **Parking is read, not kept by `checks`.** A link that parks a record under an accepted decision is a record
   of the design; the checks that honour it read it like anything else.
7. **Checks run in a fixed order, and a report's reply is the same for the same view and arguments.**
8. **A shared result is worked out at most once in a run.**
9. **Size is cut in a fixed order.** For findings: first no more than 8 affected ids per finding; then the
   description, evidence and affected ids are dropped from every finding; then only the most severe are kept. The
   total count and the count by source are always whole. Asking for a region runs every check and keeps the
   findings that touch the region (depth 2 unless asked).
10. **Time is counted from when the call arrived**, which the session says (interface 9). `loop_status` works out
    its floor whatever the time, then runs its sections in order until the time is used (20 seconds unless asked),
    and names the rest as not computed.

## 6. Failures

| Failure | When | What it carries |
|---|---|---|
| Stopped | the stop signal was raised while a check was reading | which check; it becomes an entry in "not computed" |
| A check failed | a check met a failure of its own | which check and why; an entry in "not computed" |
| Refused by a kind's rule | recording an acknowledgement on a design served for others where nothing establishes the caller, or naming an approver who is not the caller the gateway named (with a caller established and no approver named, it is recorded with a note, as reflow2 does; corrected 2026-12-05, and on 2026-12-13 on the owner's word: on a person's own machine it is recorded with the note; built with build 7, step 5) | the kind's refusal, unchanged |
| Storage failed | any read | the store's message, unchanged; the report fails |

## 7. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered (reflow2 as found) |
|---|---|---|
| One function calls every detecting function in turn, inside the type that owns the design | each check is a unit that can be built, run and tested alone | section 1; the `checks` entry of the module list |
| A report holds the design's one lock for as long as it reads | a report reads a view | section 8, row 1 |
| The findings, and what the checks share, are kept until any write, then dropped | what the design keeps current comes from `views`; the rest is worked out once per run | section 2; section 8 |
| A stop is asked at a checkpoint before each detecting function | the stop signal ends the read the check is waiting on | none; a check that is slow inside one read can also be stopped |

## 8. Decided by the owner, and not decided

Decided on 2026-12-02:

- **The defects come over as checks of this shape.** `loop_status`'s last section reports defects, of 11
  categories in reflow2 0.105.0, from a separate part of the library, with fields of their own (a suggested fix,
  and whether the repair is a judgement). `detect_defects`, the tool that reports them alone, is not one of the
  75. They come over as checks whose finding carries the defect's fields, because `loop_status` shows them.
- **A finding set is kept with the view it was worked out on**, and dropped when that view is let go of. Moving
  individual findings forward from the list of changes would be faster and is much harder to get right; it is
  left until a measurement asks for it. (Built with build 5, step 11, on 2026-12-15. Until then each report
  worked every check out again on every call: on a design of the everyday size `open_questions` took 4.6 s
  where reflow2 took 0.01 s after its first. The whole run of the gap checks and the whole run of the defect
  checks are each kept under a name with `views`, interface 14, section 2, and dropped at the next commit. A
  run that was stopped, ran out of time or had a check fail is not kept.)
- **Checks run one after another, to start**, so that the order of the reply is plainly fixed. A view can be
  read from several threads, so this can change; it is measured before it is changed.
- **The finding of communities lands here.** It is one of reflow2's graph algorithms, and it comes over with the
  report that uses it. The centrality measure becomes a derived result in `views` (the module list).

Decided on 2026-12-03:

- **The evaluation of the lines of reasoning is not carried, to start**
  ([the reasoning rules](../reasoning-rules.md), section 5). The checks that need it do not come over: the three
  kinds of gap about reasoning are never raised, `loop_status` has no reasoning figures, and no report says how
  a claim reads. Each is a named difference from reflow2. The rule that a computed check counts only through its
  kept record is kept: `kinds` holds it, and the checks that use it read it. The shared result keeps its place,
  so adding the evaluator later changes no check's shape.

Decided on 2026-12-05, with [detailed design 7](../detailed-design/07-checks.md):

- **Which checks come over** (choice C1). All 48 of reflow2's 51 gap checks that do not need the evaluator, and
  every defect check without the parts that need it. The two whose helpers sit in files not otherwise carried
  (duplicate links; a check's criteria changed after its data) come over with those helpers. A requirement is
  counted as delivered through its satisfying and decomposing links only, never through a line of reasoning, a
  named difference. `create_node` and an import can make a record of any kind, so no check is left out for want
  of a tool.
- **The finding that a design has never been exported** is left out, as decided with
  [interface 11](11-the-import-and-export-file.md) (no export file is kept current, to start).
- **What the reasoning section of `loop_status` shows** (choice C5): section 4 says.
- **An acknowledgement without the owner's signature** is refused on a design served for others where nothing
  establishes the caller; when a caller is established and names no approver, and on a person's own machine, it is
  recorded with a note, as reflow2 records it (section 6, corrected from "refused", and on 2026-12-13 on the owner's
  word; [interface 13](13-what-a-kind-offers.md), rule 6). Checked against reflow2 served for others with build 7,
  step 5 (interface 13, section 8).

## 9. What a check of this interface would show

For step 4.

- For a real exported design, each check that comes over returns the same findings, with the same ids, as
  reflow2 0.105.0. The checks that do not come over are named (section 8).
- An acknowledgement made in reflow2 and imported still closes its finding. *Checked with build 5, step 7:
  `crates/tools/tests/reflow2_defects.rs` imports a design acknowledged in reflow2 and finds three defects, two of
  them open.*
- A report asked on one view while a batch commits answers for the view, and the write did not wait. *Checked on
  2026-12-15: `crates/tools/tests/a_stopped_check_and_a_commit_during_a_report.rs` holds a run of every gap check
  open, a stream of its view half read, while a batch given no time to wait commits, in memory and on disk; the
  run and the three reports asked on the older view afterwards answer as the same design does where nothing was
  written.*
- A check made to stop leaves the others' findings in the reply, and is named as not computed. *Checked on
  2026-12-15 in the same file: a made-up check that fails, and one stopped as its caller goes, are put at every
  place among the gap checks. No served call has a stop signal around its view yet, so only a made-up check is
  stopped this way today.* *Checked for real checks on 2026-12-16: `crates/checks/tests/runs_on_stand_ins.rs` runs
  three gap checks on a stand-in reader whose stop signal is raised before the run, and again part-way through
  it.*
- `loop_status` with no time left still returns its floor. *Checked with build 5, step 8:
  `crates/tools/tests/reflow2_loop_status.rs` compares ten calls reflow2 answered with no time given.*
- A reply cut for size still carries the whole count and the count by source. *Checked with build 5, part 1: the
  tests of `crates/checks/src/size.rs`.*
- Each check, at 1,000 and at 10,000 records, stays within a number of reads set for it (read counter). *Checked
  with build 5, step 11: `crates/tools/tests/reads_of_the_checks.rs` runs each gap check and each defect check alone
  at both sizes and holds its asks for a whole type to a fixed number and its asks one record at a time to a number
  for each 1,000 records (detailed design 7, section 6).*
- What stands unanswered behind a source is read as its table of cases says, one source at a time and over the
  whole design alike; a tie reads unanswered; a source with no words time costs one ask; the walk for one source
  makes the same asks behind ten functions and behind a hundred; each record's links and times are asked once in a
  reading of the whole design; and the reading follows a made-up table of made-up types, so it names none of its
  own. *Checked on 2026-12-17: `crates/checks/tests/unanswered_behind_a_source.rs`, eleven tests on stand-ins.*
- An answer given in words clears what it was given for and nothing else: "looked at" one item behind one
  source, "wording only" every item behind one source and a file drawn behind it later; either lapses when the
  source's words change again, with its decision still held; a decision no longer accepted does not clear; the
  answers are looked up only for what would be listed; and an acknowledgement is told as an answer from its id
  and the ids it names. *Checked on 2026-12-17: nine more tests in the same file, on stand-ins, and six through
  the served tool on a real design, `crates/tools/tests/answers_in_words.rs`.*

## 10. The names in the code

Every name `checks` makes public, beside what it belongs to in this document. A test reads this section and fails
when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; `checks` came under
it on 2026-12-15). A name that is not here is private to the module. Each name has one path. Changing what `checks`
offers means changing this table in the same pull request.

A check itself is not public: the list of every gap check and the list of every defect check are, and a run is
asked of a list. What a report is made of, where no other module names it, is not public either: a report's reply
is written out whole, and only the parts `tools` or a test names are here.

| What it belongs to | Names in `checks` |
|---|---|
| One check: what it reads, and what it answers when it ran (section 2) | `checks::Check`, `checks::Reading`, `checks::Ran` |
| A finding, how wide it is, and what it is about: every name a finding can carry, as reflow2's replies word it | `checks::Finding`, `checks::Finding::new`, `checks::Scope`, `checks::FindingName`, `checks::FindingName::ALL`, `checks::FindingName::as_str`, `checks::FindingName::from_name` |
| Every gap check, in reflow2's order | `checks::gaps::ALL` |
| A run of checks, until the call's time is used: what it found, and what it did not compute (section 3; section 5, rule 10) | `checks::run_checks`, `checks::Until`, `checks::Until::none`, `checks::Until::is_past`, `checks::Found`, `checks::NotComputed`, `checks::NotComputed::line` |
| Of each check asked, whether it looked, did not look or cannot know, and why (section 5, rule 3; added 2027-01-01) | `checks::WhetherLooked`, `checks::WhetherLooked::not_finished`, `checks::Ran::found_none` |
| Whether a planned thing is delivered, handed on to `planning` (section 3, "Asked by `planning`, and asked of it"; added 2026-12-30): the trait it asks, what makes the reading over a view, how a requirement stands, why a thing is wanted by nobody, and how deep a split is read | `checks::delivered::ReadsDelivery`, `checks::delivered::delivery`, `checks::delivered::Reads`, `checks::delivered::NotWanted`, `checks::delivered::SPLIT_DEPTH` |
| What three reports ask of increments (the same part of section 3): the trait, what is answered of the open ones as they stand now, one of them by its name, and the ones a walk's radius reaches, which `hub` carries from design to design | `checks::plans::ReadsPlans`, `checks::plans::IncrementsNow`, `checks::plans::Open`, `checks::plans::IncrementsReached` |
| What a record is called where it is named in a list, and a name cut to a size | `checks::name_as_shown`, `checks::cut_name` |
| The acknowledged findings set apart from the open ones | `checks::set_acknowledged_apart`, `checks::SetApart`, `checks::Acknowledgement` |
| The accepted acknowledgement of one finding, if one stands; and the id a person's answer is given under that a member of a hub belongs to nothing (added 2026-12-27), or that no part here is a design that is a part of this one, or that a record belongs here and to no design below (both added 2026-12-28), or that a part given many functions is right as one box (added 2026-12-30) | `checks::belongs_here_id`, `checks::one_box_is_right_id`, `checks::acknowledgement`, `checks::belongs_to_nothing_id`, `checks::no_part_is_it_id` |
| What several checks of one run share, each worked out at most once | `checks::Shared`, `checks::Shared::new`, `checks::Shared::index`, `checks::Shared::population`, `checks::SharedResult`, `checks::Population`, `checks::is_a_statement`, `checks::takes_part_in_reasoning` |
| A list of findings cut to the size of a reply, the size when the caller names none, and what a cut reply tells its reader to do | `checks::cut_to_size`, `checks::FindingList`, `checks::DEFAULT_REPLY_BUDGET_CHARS`, `checks::NARROW_WITH_SCOPE` |
| A failure of `checks` (section 6) | `checks::ChecksError` |
| The defect checks: every one in reflow2's order, a run of them, a defect with its kind and how serious it is, and the defects no acknowledgement covers | `checks::defects::ALL`, `checks::defects::DefectCheck`, `checks::defects::run_defects`, `checks::defects::FoundDefects`, `checks::defects::Defect`, `checks::defects::Defect::new`, `checks::defects::Category`, `checks::defects::Category::as_str`, `checks::defects::Severity`, `checks::defects::open` |
| What a defect carries beside itself: a record several defects of one kind name, and a stored item the schema refuses | `checks::defects::Hub`, `checks::defects::StoredRefusal`, `checks::defects::RefusedItem`, `checks::defects::RefusedBy` |
| For `detect_gaps`, `acknowledge_gaps` and `gap_to_prompt`: one part of the design's findings, and which findings a `parks` ruling clears | `checks::reports::gaps::region`, `checks::reports::gaps::in_scope`, `checks::reports::gaps::Scoped`, `checks::reports::gaps::holds`, `checks::reports::gaps::DEFAULT_SCOPE_DEPTH`, `checks::reports::gaps::parks`, `checks::reports::gaps::parks_route`, `checks::reports::gaps::PARKING_READERS` |
| For `propagate_from`: what a change reaches, as a walk from its seeds, from a recorded change, or carried on from another design | `checks::reports::propagate::propagate_from`, `checks::reports::propagate::DEFAULT_DEPTH`, `checks::reports::propagate::reached`, `checks::reports::propagate::change_seeds`, `checks::reports::propagate::propagate_arriving`, `checks::reports::propagate::Arriving`, `checks::reports::propagate::BlastRadius`, `checks::reports::propagate::BlastRadius::summarize`, `checks::reports::propagate::Summary`, `checks::reports::propagate::ImpactedNode`, `checks::reports::propagate::Hop`, `checks::reports::propagate::ImpactDirection` |
| For `propagate_from`: what a change asks to be redone, and the links whose note still uses words a record has dropped | `checks::reports::propagate::RedoList`, `checks::reports::propagate::RedoRow`, `checks::reports::propagate::stale_edge_evidence`, `checks::reports::propagate::StaleEdgeEvidence`, `checks::reports::propagate::EdgeProseReport`, `checks::reports::propagate::NO_PRIOR_STATE` |
| For `loop_status`: what the loop owes, its five sections, and why it could not be given | `checks::reports::loop_status::loop_status_for`, `checks::reports::loop_status::LoopStatus`, `checks::reports::loop_status::LoopStatusError`, `checks::reports::loop_status::LoopScope`, `checks::reports::loop_status::LoopSection`, `checks::reports::loop_status::LOOP_SECTIONS`, `checks::reports::loop_status::GapOnOwnedGround`, `checks::reports::loop_status::QuestionPutTo` |
| For `loop_status` and `graph_report`: the digest of the design's checks, the open increments, and the reader's lens; and the sentence on the lens `get_skill` gives beside a skill's text (since build 6, step 3). What each of the readings answers is named here too, since 2026-12-27 | `checks::reports::loop_status::VerificationRecency`, `checks::reports::loop_status::InvalidatedCheck`, `checks::reports::loop_status::OpenIncrements`, `checks::reports::loop_status::OpenIncrements::by_id`, `checks::reports::loop_status::OpenIncrements::listed`, `checks::reports::loop_status::OpenIncrement`, `checks::reports::loop_status::OpenIncrement::line`, `checks::reports::loop_status::OpenIncrementsById`, `checks::reports::loop_status::IncrementId`, `checks::reports::loop_status::SinceMoved`, `checks::reports::loop_status::DONE_BUT_NOT_CLOSED`, `checks::reports::loop_status::OVERTAKEN`, `checks::reports::loop_status::EMPTY`, `checks::reports::loop_status::READS`, `checks::reports::loop_status::ReaderLens`, `checks::reports::loop_status::digest`, `checks::reports::loop_status::attention_ids`, `checks::reports::loop_status::needing_attention`, `checks::reports::loop_status::invalidated_verifications`, `checks::reports::loop_status::OPEN_INCREMENTS_LISTED`, `checks::reports::loop_status::reader_lens`, `checks::reports::loop_status::lens_field`, `checks::reports::loop_status::lens_line` |
| For the reads and writes that say something of a line of reasoning: what a record says of its part in one, what a claim reads in a sentence, what the claim that argues for a link reads, what a step just written reads, which records a step may read by their intent or by their delivery, what a change does to it, what the design's still owes, and which claims a write turned refuted; each is put in a reply as it serializes | `checks::reports::reasoning::Readings`, `checks::reports::reasoning::Readings::of`, `checks::reports::reasoning::Readings::of_a_claim`, `checks::reports::reasoning::Readings::of_a_record`, `checks::reports::reasoning::Readings::of_a_link`, `checks::reports::reasoning::Readings::of_a_step`, `checks::reports::reasoning::says_both_intent_and_delivery`, `checks::reports::reasoning::OfAStep`, `checks::reports::reasoning::OfARecord`, `checks::reports::reasoning::OfALink`, `checks::reports::reasoning::OfAChange`, `checks::reports::reasoning::OfAChange::steps_and_conclusions`, `checks::reports::reasoning::OfTheDesign`, `checks::reports::reasoning::TurnedRefuted`, `checks::reports::reasoning::turned_refuted` |
| What a design's reasoning rests on in others (section 3): the references it rests on, what a record reads for another design, and those readings put beside what a call reads through, or beside a view of one more design | `checks::far::references`, `checks::far::Reference`, `checks::far::read_for_another`, `checks::far::FarReading`, `checks::far::FarReading::unreachable`, `checks::far::FarState`, `checks::far::FarReadings`, `checks::far::FarReadings::of`, `checks::far::FarReadings::naming`, `checks::far::FarReadings::beside`, `checks::far::beside_another_design` |
| Where a text about a line of reasoning is said in other words than reflow2's: its words and ours, for the comparisons | `checks::REASONING_SAID_OTHERWISE` |
| For `open_questions` | `checks::reports::questions::open_questions_for`, `checks::reports::questions::AskedRecord`, `checks::reports::questions::EvidenceLink` |
| For `what_next` | `checks::reports::what_next::what_next`, `checks::reports::what_next::WhatNext`, `checks::reports::what_next::RankedDecision`, `checks::reports::what_next::AssignedDecision`, `checks::reports::what_next::ShapingDecision`, `checks::reports::what_next::DEFAULT_LIMIT` |
| For `unclaimed_findings` | `checks::reports::unclaimed::unclaimed_findings_near`, `checks::reports::unclaimed::UnclaimedFindings`, `checks::reports::unclaimed::UnclaimedFinding` |
| For `graph_report`: the design rolled up, and the same as Markdown | `checks::reports::graph_report::graph_report`, `checks::reports::graph_report::GraphReport`, `checks::reports::graph_report::ConfirmationSummary`, `checks::reports::graph_report::markdown` |
| For `closure_report` | `checks::reports::closure::closure_report`, `checks::reports::closure::ClosureReport`, `checks::reports::closure::ClosureReading`, `checks::reports::closure::ClosurePhase`, `checks::reports::closure::ClosureLeg`, `checks::reports::closure::ClosureVerdict`, `checks::reports::closure::ClosureHole`, `checks::reports::closure::ClosureCriterion`, `checks::reports::closure::CLOSURE_LEGS` |
| For `choices_in_doubt` | `checks::reports::doubt::choices_in_doubt`, `checks::reports::doubt::DoubtReport`, `checks::reports::doubt::DecisionInDoubt`, `checks::reports::doubt::BadNews`, `checks::reports::doubt::DoubtEvidence` |
| For `repair_report` | `checks::reports::repair::repair_report`, `checks::reports::repair::RepairReport`, `checks::reports::repair::StandingPatch` |
| For `reasoning_report`: which part is asked for, the page of claims with what the whole comes to, how many claims a page holds, and two reasons a page says once | `checks::reports::reasoning_report::reasoning_report`, `checks::reports::reasoning_report::Asked`, `checks::reports::reasoning_report::ReasoningReport`, `checks::reports::reasoning_report::DEFAULT_LIMIT`, `checks::reports::reasoning_report::MAX_LIMIT`, `checks::reports::reasoning_report::CITED_UNVERIFIED`, `checks::reports::reasoning_report::EVIDENCE_UNVERIFIED` |
| For the field `open_now` of `loop_status` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-28): what is open in a design now, as plain data; the increment at work, a record as it is named, a count with the first few, something that waits for a person, and open work with the day it last moved; whether nothing is open; what has not moved since a day; and how many of each are named | `checks::reports::open_now::open_now`, `checks::reports::open_now::OpenNow`, `checks::reports::open_now::OpenNow::is_nothing`, `checks::reports::open_now::LastMoved`, `checks::reports::open_now::LastMoved::of`, `checks::reports::open_now::LastMoved::before`, `checks::reports::open_now::AtWork`, `checks::reports::open_now::Item`, `checks::reports::open_now::Listed`, `checks::reports::open_now::Waits`, `checks::reports::open_now::Moved`, `checks::reports::open_now::LISTED`, `checks::reports::open_now::day_of`, `checks::reports::open_now::Item::of`, `checks::reports::open_now::Item::called` |
| For the member `built_with_no_requirement` of a write's `increment` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11), asked by `tools` after a write's commit: which functions the write left built with no requirement behind them, and what it answers (section 3). Designed 2026-12-17 and built with the eighth step of the increment "increments have teeth" | `checks::reports::functions::built_with_no_requirement`, `checks::reports::functions::BuiltWithNoRequirement`, `checks::reports::functions::BuiltFunction` |
| For the field `with_no_module` of a write's reply ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11), asked by `tools` after a write's commit: which functions the write left with no module delivering them (section 3). Built on 2026-12-18 with step 7 of the increment "a change leaves something owed" | `checks::reports::functions::with_no_module`, `checks::reports::functions::WithNoModule` |
| For the field `stands_to_others` of `loop_status` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-28): the designs that are a part of this one and that no part here is said to be, and what is said of one | `checks::reports::not_tied::not_tied`, `checks::reports::not_tied::NotTied` |
| For the field `one_box` of `detect_gaps` and `loop_status` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-30): the parts given many functions with no parts inside them, how many are many, and how many functions are given to a part at all | `checks::reports::many_functions::many_functions`, `checks::reports::many_functions::OneBox`, `checks::reports::many_functions::ManyFunctions`, `checks::reports::many_functions::MANY`, `checks::reports::many_functions::MANY_OF_A_FEW` |
| For the fields `each_budget` of `closure_report` and `budgets_moved` of a write's reply ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-31): how each budget stands, and which budgets a write moved | `checks::reports::budgets::of_the_design`, `checks::reports::budgets::moved`, `checks::reports::budgets::BudgetStands`, `checks::reports::budgets::BudgetMoved`, `checks::reports::budgets::Was` |
| For the fields `numbers_with_no_origin` of `loop_status` and `origin_not_said` of a write's reply ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-31): the decisions that state a number no record joined to them gives, of the design and of those a write touched, and which number an answer is about | `checks::reports::numbers_with_no_origin::of_the_design`, `checks::reports::numbers_with_no_origin::of_the_write`, `checks::reports::numbers_with_no_origin::answered`, `checks::reports::numbers_with_no_origin::NoOrigin`, `checks::reports::numbers_with_no_origin::NumberAsked` |
| For the fields `names_not_linked` of a write's reply and `named_in_text` of `get_node` and of `loop_status` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-31): the records whose text names others by exact id and no link joins, of the design, of those a write wrote and of one record, and which of some records name one, and every record that names the design a pin is of | `checks::reports::named_in_text::of_the_design`, `checks::reports::named_in_text::of_the_write`, `checks::reports::named_in_text::of_the_record`, `checks::reports::named_in_text::that_name`, `checks::reports::named_in_text::that_name_the_design_pinned`, `checks::reports::named_in_text::Names`, `checks::reports::named_in_text::Named` |
| For what a design's records name of other designs, asked by `hub` ([interface 8](08-find-a-design-by-its-id.md), section 3; 2027-01-01): the pull requests and issues a text names, each to be matched where the repositories are known; the repositories some pins give, and the design one is of; what in a text is written as an id; and whether an id is an acknowledging decision's | `checks::reports::pull_requests::asked`, `checks::reports::pull_requests::Asked`, `checks::reports::pull_requests::Repositories`, `checks::reports::pull_requests::Repositories::of`, `checks::reports::pull_requests::Repositories::design_of`, `checks::reports::named_in_text::written_as_ids`, `checks::is_an_acknowledgement` |
| For the field `not_said_of_requirements` of `loop_status` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-31): what the accepted requirements do not say of who asked for them, why, how they are checked, which need they lead up to and, since 2027-01-01, what they came from where they say that it was something, whether the design states a need at all, and what an answer is about | `checks::reports::not_said_of_requirements::not_said_of_requirements`, `checks::reports::not_said_of_requirements::answered`, `checks::reports::not_said_of_requirements::NotSaid`, `checks::reports::not_said_of_requirements::Unexplained`, `checks::reports::not_said_of_requirements::Unsaid`, `checks::reports::not_said_of_requirements::Unsaid::ALL`, `checks::reports::not_said_of_requirements::Unsaid::name`, `checks::reports::not_said_of_requirements::Answered` |
| For the fields `rested_on_what_ended` of a write's reply and `rests_on_what_ended` of `loop_status` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-31): the beliefs a write ended with everything that rested on each, those that something still rests on, and what an answer is about | `checks::reports::beliefs::BELIEF`, `checks::reports::beliefs::ended_by_the_write`, `checks::reports::beliefs::still_rested_on`, `checks::reports::beliefs::answered`, `checks::reports::beliefs::Ended`, `checks::reports::beliefs::Rested` |
| For the fields `a_risk_happened` of a write's reply and `risks` of `loop_status` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-31): the risks a write said happened with everything each threatened, what the risks of a design ask, and what an answer is about | `checks::reports::risks::happened_by_the_write`, `checks::reports::risks::risks`, `checks::reports::risks::answered_of_a_risk`, `checks::reports::risks::Risks`, `checks::reports::risks::ToAsk`, `checks::reports::risks::Watched`, `checks::reports::risks::InThisIncrement`, `checks::reports::risks::Lack`, `checks::reports::risks::Lack::ALL`, `checks::reports::risks::Lack::name`, `checks::reports::risks::Happened`, `checks::reports::risks::AnsweredOfARisk` |
| For the fields `no_longer_shown` and `shown_or_claimed` of `loop_status` and `graph_report` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-31): what a failed run took back, and which functions a check that can be run again shows | `checks::reports::what_checks_show::no_longer_shown`, `checks::reports::what_checks_show::shown_or_claimed`, `checks::reports::what_checks_show::NoLongerShown`, `checks::reports::what_checks_show::Unshown`, `checks::reports::what_checks_show::ShownOrClaimed`, `checks::reports::what_checks_show::Claimed` |
| For the field `rests_on_what_was_settled` of a write's reply ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-31): the decisions a write settles, what rests directly on each, and from how much on the person is asked first | `checks::reports::rests_on::settled`, `checks::reports::rests_on::RestsOn`, `checks::reports::rests_on::RestsOn::is_much`, `checks::reports::rests_on::Resting`, `checks::reports::rests_on::ASKED_FROM` |
| For the field `works_within` of `propagate_from` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-30): what a change is to keep within, the parts of its functions, what those may use and their interfaces | `checks::reports::works_within::works_within`, `checks::reports::works_within::WorksWithin`, `checks::reports::works_within::PartAt`, `checks::reports::works_within::FunctionAt`, `checks::reports::works_within::InterfaceOf`, `checks::reports::works_within::Called` |
| For the field `work_elsewhere` of `detect_gaps` and `loop_status` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-30): the functions whose work sits in parts other than their own, where it sits, and of how many that cannot be told; and the id a person's answer is given under that it is meant | `checks::reports::work_elsewhere::work_elsewhere`, `checks::reports::work_elsewhere::WorkElsewhere`, `checks::reports::work_elsewhere::WorkedElsewhere`, `checks::reports::work_elsewhere::Elsewhere`, `checks::meant_to_be_in_id` |
| For the fields `may_belong_lower` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-28): the requirements that may belong wholly to one design below, by which sign; and what one write made that may | `checks::reports::lives_lower::lives_lower`, `checks::reports::lives_lower::written_lower`, `checks::reports::lives_lower::LivesLower`, `checks::reports::lives_lower::Sign` |
| For the page `graph_report` writes ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "`graph_report`: the argument `page`"; 2026-12-28): what is shown of one design to somebody who does not run the program, as plain data: what it is about, its parts, each with the one it is in and the pins of the designs it is told in, and what is decided, required and ruled in it now | `checks::reports::drawn::drawn`, `checks::reports::drawn::Drawn`, `checks::reports::drawn::Part`, `checks::reports::drawn::Said` |
| For the field `causes_not_looked_for` of `loop_status` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-28): every finding of a defect that says nobody has looked for its cause, and what is said of one | `checks::reports::causes_not_looked_for::causes_not_looked_for`, `checks::reports::causes_not_looked_for::Owed` |
| For what stands unanswered behind a source (section 3; 2026-12-17, with step 1 of the increment "a change leaves something owed"): one source and its items, one item, the reading of one source within an allowance, and the reading of the whole design. Since step 3 of the increment, for a write's reply: the allowance of stored items the reading of one write holds to, with what is left of it, and the sources a write's list of changes names | `checks::reports::behind::Unanswered`, `checks::reports::behind::UnansweredItem`, `checks::reports::behind::unanswered_behind`, `checks::reports::behind::unanswered_in_design`, `checks::reports::behind::Allowance`, `checks::reports::behind::Allowance::of`, `checks::reports::behind::Allowance::left`, `checks::reports::behind::sources_changed` |
| For the field `delivery_standing` of five reports ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-23): what is not said of how much is delivered, of the whole design and of what is scheduled, what of it lies in one part of the design, a requirement asked about, a function the question names, a check that shows less, and an acknowledgement told as the answer that several functions are all of it | `checks::reports::said_of_delivery::in_the_design`, `checks::reports::said_of_delivery::of_these`, `checks::reports::said_of_delivery::SaidOfDelivery`, `checks::reports::said_of_delivery::SaidOfDelivery::is_empty`, `checks::reports::said_of_delivery::SaidOfDelivery::within`, `checks::reports::said_of_delivery::Asked`, `checks::reports::said_of_delivery::AFunction`, `checks::reports::said_of_delivery::Less`, `checks::reports::said_of_delivery::Withdrawn`, `checks::reports::said_of_delivery::together_answer`; since 2026-12-28 a function of which it is asked whether it is built, and an acknowledgement told as the answer that it is still planned: `checks::reports::said_of_delivery::Planned`, `checks::reports::said_of_delivery::still_planned_answer`; since 2027-01-01 a requirement handed to a part and to no function, with the part and the functions it has: `checks::reports::said_of_delivery::HandedToAPart`, `checks::reports::said_of_delivery::APart` |
| For the two answers given in words (section 3; 2026-12-17, with step 2 of the increment "a change leaves something owed"): the id of each answer, an acknowledgement told as one of them, and the telling | `checks::reports::behind::item_answer_id`, `checks::reports::behind::wording_only_answer_id`, `checks::reports::behind::RecordedAnswer`, `checks::reports::behind::recorded_answer` |

## 11. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
checks::Check::applies_when(&self) -> &'static [&'static str]
checks::Check::name(&self) -> &'static str
checks::Check::needs(&self) -> &'static [SharedResult]
checks::Check::raises(&self) -> &'static [FindingName]
checks::Check::run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError>
checks::Finding::new(name: FindingName, scope: Scope, severity: f64, title: impl Into<String>, description: impl Into<String>, affected_ids: Vec<String>, suggested_depth: u8, evidence: impl Into<String>) -> Self
checks::FindingName::as_str(self) -> &'static str
checks::FindingName::from_name(name: &str) -> Option<FindingName>
checks::NotComputed::line(&self) -> String
checks::Ran::found_none() -> Self
checks::Shared::index(&self, view: &dyn Reader) -> Result<&BTreeMap<String, String>, ChecksError>
checks::Shared::new() -> Self
checks::Shared::population(&self, view: &dyn Reader, views: &dyn Kept) -> Result<Population, ChecksError>
checks::Until::is_past(&self) -> bool
checks::Until::none() -> Self
checks::WhetherLooked::not_finished(&self) -> usize
checks::acknowledgement(view: &dyn Reader, id: &str) -> Result<Option<Acknowledgement>, ChecksError>
checks::belongs_here_id(id: &str) -> String
checks::belongs_to_nothing_id(design: &str) -> String
checks::cut_name(name: &str) -> Option<String>
checks::cut_to_size(findings: Vec<Finding>, budget_chars: usize, next_step: &str) -> FindingList
checks::defects::Category::as_str(self) -> &'static str
checks::defects::Defect::new(category: Category, severity: Severity, message: String, suggested_fix_type: Option<&'static str>, repair_is_a_judgement: Option<String>, affected_ids: Vec<String>) -> Self
checks::defects::DefectCheck::category(&self) -> Category
checks::defects::DefectCheck::name(&self) -> &'static str
checks::defects::DefectCheck::run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError>
checks::defects::open(view: &dyn Reader, defects: Vec<Defect>) -> Result<Vec<Defect>, ChecksError>
checks::defects::run_defects(view: &dyn Reader, views: &dyn Kept, checks: &[&dyn DefectCheck], until: Until, call: &str) -> Result<FoundDefects, ChecksError>
checks::delivered::ReadsDelivery::has_landed(&self, record: &Record) -> Result<bool, ChecksError>
checks::delivered::ReadsDelivery::how_many_stand_in(&self, id: &str, link_type: &str) -> Result<usize, ChecksError>
checks::delivered::ReadsDelivery::how_many_stand_out(&self, id: &str, link_type: &str) -> Result<usize, ChecksError>
checks::delivered::ReadsDelivery::is_asked_whether_built(&self, function: &str) -> Result<bool, ChecksError>
checks::delivered::ReadsDelivery::is_built(&self, function: &str) -> Result<bool, ChecksError>
checks::delivered::ReadsDelivery::is_checked_somewhere(&self, function: &str) -> Result<bool, ChecksError>
checks::delivered::ReadsDelivery::is_concluded(&self, id: &str) -> Result<bool, ChecksError>
checks::delivered::ReadsDelivery::is_parked(&self, id: &str) -> Result<bool, ChecksError>
checks::delivered::ReadsDelivery::is_withdrawn(&self, id: &str) -> Result<bool, ChecksError>
checks::delivered::ReadsDelivery::item_not_wanted(&self, item_type: &str, id: &str) -> Result<Option<NotWanted>, ChecksError>
checks::delivered::ReadsDelivery::not_wanted(&self, id: &str) -> Result<Option<NotWanted>, ChecksError>
checks::delivered::ReadsDelivery::pieces_that_stand(&self, id: &str) -> Result<Vec<String>, ChecksError>
checks::delivered::ReadsDelivery::rests_on_less(&self, id: &str, by: &[String]) -> Result<bool, ChecksError>
checks::delivered::ReadsDelivery::standing(&self, id: &str) -> Result<Reads, ChecksError>
checks::delivered::ReadsDelivery::to_ask_whether_built(&self, id: &str) -> Result<Vec<String>, ChecksError>
checks::delivered::ReadsDelivery::waits_on_whether_built(&self, id: &str, depth: usize) -> Result<bool, ChecksError>
checks::delivered::delivery<'a>(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Box<dyn ReadsDelivery + 'a>
checks::far::FarReading::unreachable(design: &str, record: &str, why: String) -> Self
checks::far::FarReadings::beside(self) -> Beside
checks::far::FarReadings::naming(self, named: BTreeSet<String>) -> Self
checks::far::FarReadings::of(readings: impl IntoIterator<Item = (String, FarReading)>) -> Self
checks::far::beside_another_design(beside: &Beside) -> Option<Beside>
checks::far::read_for_another(view: &dyn Reader, kept: &dyn Kept, design: &str, records: &[String]) -> Result<Vec<FarReading>, ChecksError>
checks::far::references(view: &dyn Reader, kept: &dyn Kept, every_reference: fn(&dyn Reader) -> Result<Vec<Reference>, GraphError>) -> Result<Arc<Vec<Reference>>, ChecksError>
checks::is_an_acknowledgement(id: &str) -> bool
checks::is_a_statement(properties: &Properties) -> bool
checks::name_as_shown(record: &Record) -> (Option<String>, bool)
checks::meant_to_be_in_id(id: &str, part: &str) -> String
checks::no_part_is_it_id(design: &str) -> String
checks::one_box_is_right_id(id: &str) -> String
checks::plans::ReadsPlans::increments_now(&self, view: &dyn Reader, kept: &dyn Kept, held: Option<&str>, until: Until) -> Result<IncrementsNow, ChecksError>
checks::plans::ReadsPlans::open_increments(&self, view: &dyn Reader, kept: &dyn Kept) -> Result<OpenIncrements, ChecksError>
checks::reports::behind::Allowance::left(&self) -> usize
checks::reports::behind::Allowance::of(stored_items: usize) -> Self
checks::reports::behind::item_answer_id(source: &str, item: &str, words: &str) -> String
checks::reports::behind::recorded_answer(view: &dyn Reader, thread: &[ThreadSource], gap_id: &str, affected: &[String]) -> Result<Option<RecordedAnswer>, ChecksError>
checks::reports::behind::sources_changed(view: &dyn Reader, thread: &[ThreadSource], changes: &ChangeList) -> Result<Vec<(String, String)>, ChecksError>
checks::reports::behind::unanswered_behind(view: &dyn Reader, withdrawn: &Withdrawn, thread: &[ThreadSource], source_type: &str, source: &str, allowance: &mut Allowance) -> Result<Option<Unanswered>, ChecksError>
checks::reports::behind::unanswered_in_design(view: &dyn Reader, views: &dyn Kept, thread: &[ThreadSource], until: Until) -> Result<Arc<Vec<Unanswered>>, ChecksError>
checks::reports::behind::wording_only_answer_id(source: &str, words: &str) -> String
checks::reports::causes_not_looked_for::causes_not_looked_for(view: &dyn Reader, kept: &dyn Kept, until: Until) -> Result<Vec<Owed>, ChecksError>
checks::reports::beliefs::answered<'a>(answer_under: &str, named: &'a [String]) -> Option<(&'a str, &'a str)>
checks::reports::beliefs::ended_by_the_write(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<Ended>, ChecksError>
checks::reports::beliefs::still_rested_on(view: &dyn Reader, kept: &dyn Kept, until: Until) -> Result<Vec<Ended>, ChecksError>
checks::reports::budgets::moved(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<BudgetMoved>, ChecksError>
checks::reports::budgets::of_the_design(view: &dyn Reader, kept: &dyn Kept) -> Result<Vec<BudgetStands>, ChecksError>
checks::reports::closure::closure_report(view: &dyn Reader, views: &dyn Kept) -> Result<ClosureReport, ChecksError>
checks::reports::doubt::choices_in_doubt(view: &dyn Reader, views: &dyn Kept) -> Result<DoubtReport, ChecksError>
checks::reports::drawn::drawn(view: &dyn Reader, kept: &dyn Kept) -> Result<Drawn, ChecksError>
checks::reports::functions::built_with_no_requirement(view: &dyn Reader, changes: &[Change]) -> Result<Option<BuiltWithNoRequirement>, ChecksError>
checks::reports::functions::with_no_module(view: &dyn Reader, changes: &[Change]) -> Result<WithNoModule, ChecksError>
checks::reports::gaps::holds(view: &dyn Reader, seed: &str) -> Result<bool, ChecksError>
checks::reports::gaps::in_scope(open: Vec<Finding>, seed: &str, depth: usize, region: &BTreeSet<String>, budget_chars: usize) -> Scoped
checks::reports::gaps::parks(gap_source: &str) -> bool
checks::reports::gaps::parks_route() -> &'static str
checks::reports::gaps::region(view: &dyn Reader, seed: &str, depth: usize) -> Result<BTreeSet<String>, ChecksError>
checks::reports::graph_report::graph_report(view: &dyn Reader, views: &dyn Kept, plans: &dyn ReadsPlans) -> Result<GraphReport, ChecksError>
checks::reports::graph_report::markdown(r: &GraphReport) -> String
checks::reports::lives_lower::lives_lower(view: &dyn Reader, views: &dyn Kept) -> Result<Vec<LivesLower>, ChecksError>
checks::reports::lives_lower::written_lower(view: &dyn Reader, changes: &[Change]) -> Result<Vec<LivesLower>, ChecksError>
checks::reports::loop_status::OpenIncrement::line(&self) -> String
checks::reports::loop_status::OpenIncrements::by_id(&self, at_most: usize) -> OpenIncrementsById
checks::reports::loop_status::OpenIncrements::listed(&self, at_most: usize) -> OpenIncrements
checks::reports::loop_status::attention_ids(status: &LoopStatus) -> Vec<&str>
checks::reports::loop_status::digest(all: &[VerificationRecency], invalidated: &[InvalidatedCheck]) -> Result<Value, serde_json::Error>
checks::reports::loop_status::invalidated_verifications(view: &dyn Reader, ids: &[&str]) -> Result<Vec<InvalidatedCheck>, ChecksError>
checks::reports::loop_status::lens_field(lens: &ReaderLens) -> String
checks::reports::loop_status::lens_line(lens: &ReaderLens) -> String
checks::reports::loop_status::loop_status_for(view: &dyn Reader, views: &dyn Kept, contributor: Option<&str>, until: Until, plans: &dyn ReadsPlans) -> Result<LoopStatus, LoopStatusError>
checks::reports::loop_status::needing_attention(all: &[VerificationRecency]) -> Vec<&str>
checks::reports::loop_status::reader_lens(view: &dyn Reader) -> Result<ReaderLens, ChecksError>
checks::reports::many_functions::many_functions(view: &dyn Reader, views: &dyn Kept) -> Result<OneBox, ChecksError>
checks::reports::named_in_text::of_the_design(view: &dyn Reader, until: Until) -> Result<Vec<Names>, ChecksError>
checks::reports::named_in_text::of_the_record(reader: &dyn Reader, of: &Record) -> Result<Option<Names>, ChecksError>
checks::reports::named_in_text::of_the_write(after: &dyn Reader, changes: &[Change]) -> Result<Vec<Names>, ChecksError>
checks::reports::named_in_text::that_name(reader: &dyn Reader, id: &str, candidates: &[(String, String)]) -> Result<Vec<Named>, ChecksError>
checks::reports::named_in_text::that_name_the_design_pinned(view: &dyn Reader, id: &str, until: Until) -> Result<Vec<Named>, ChecksError>
checks::reports::named_in_text::written_as_ids(text: &str) -> Vec<&str>
checks::reports::pull_requests::Repositories::design_of(&self, asked: &Asked) -> Option<(&str, String)>
checks::reports::pull_requests::Repositories::of(pins: &[Pin]) -> Self
checks::reports::pull_requests::asked(text: &str) -> Vec<Asked>
checks::reports::not_tied::not_tied(view: &dyn Reader) -> Result<Vec<NotTied>, ChecksError>
checks::reports::not_said_of_requirements::Unsaid::name(self) -> &'static str
checks::reports::not_said_of_requirements::answered(answer_under: &str, named: &[String]) -> Option<Answered>
checks::reports::not_said_of_requirements::not_said_of_requirements(view: &dyn Reader, kept: &dyn Kept, until: Until) -> Result<NotSaid, ChecksError>
checks::reports::numbers_with_no_origin::answered(view: &dyn Reader, answer_under: &str, named: &[String]) -> Result<Option<(String, String)>, ChecksError>
checks::reports::numbers_with_no_origin::of_the_design(view: &dyn Reader, kept: &dyn Kept, until: Until) -> Result<Vec<NoOrigin>, ChecksError>
checks::reports::numbers_with_no_origin::of_the_write(after: &dyn Reader, changes: &[Change]) -> Result<Vec<NoOrigin>, ChecksError>
checks::reports::rests_on::RestsOn::is_much(&self) -> bool
checks::reports::rests_on::settled(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<RestsOn>, ChecksError>
checks::reports::risks::Lack::name(self) -> &'static str
checks::reports::risks::answered_of_a_risk(answer_under: &str, named: &[String]) -> Option<AnsweredOfARisk>
checks::reports::risks::happened_by_the_write(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<Happened>, ChecksError>
checks::reports::risks::risks(view: &dyn Reader, kept: &dyn Kept, increment: Option<&str>, until: Until) -> Result<Risks, ChecksError>
checks::reports::open_now::Item::called(id: &str, name: &str) -> Self
checks::reports::open_now::Item::of(record: &Record) -> Self
checks::reports::open_now::LastMoved::before(&self, day: &str) -> (usize, Vec<Moved>)
checks::reports::open_now::LastMoved::of(moved: Vec<Moved>) -> Self
checks::reports::open_now::OpenNow::is_nothing(&self) -> bool
checks::reports::open_now::day_of(said: &str) -> Option<String>
checks::reports::open_now::open_now(view: &dyn Reader, kept: &dyn Kept, held: Option<&str>, until: Until, plans: &dyn ReadsPlans) -> Result<OpenNow, ChecksError>
checks::reports::propagate::BlastRadius::summarize(&self) -> Summary
checks::reports::propagate::change_seeds(view: &dyn Reader, change: &str) -> Result<Option<Vec<String>>, ChecksError>
checks::reports::propagate::propagate_arriving(view: &dyn Reader, views: &dyn views::Kept, here: &str, from: &str, interfaces: &[String], max_depth: usize) -> Result<Option<Arriving>, ChecksError>
checks::reports::propagate::propagate_from(view: &dyn Reader, views: &dyn views::Kept, here: &str, seeds: &[String], max_depth: usize) -> Result<BlastRadius, ChecksError>
checks::reports::propagate::reached(view: &dyn Reader, seeds: &[String], max_depth: usize) -> Result<BTreeSet<String>, ChecksError>
checks::reports::propagate::stale_edge_evidence(view: &dyn Reader, id: &str) -> Result<EdgeProseReport, ChecksError>
checks::reports::questions::open_questions_for(view: &dyn Reader, views: &dyn Kept, asked_of: Option<&str>) -> Result<Vec<AskedRecord>, ChecksError>
checks::reports::reasoning::OfAChange::steps_and_conclusions(&self) -> impl Iterator<Item = &str>
checks::reports::reasoning::Readings::of(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Result<Self, ChecksError>
checks::reports::reasoning::Readings::of_a_claim(&self, id: &str) -> Result<String, ChecksError>
checks::reports::reasoning::Readings::of_a_link(&self, link: &Link) -> Result<Option<OfALink>, ChecksError>
checks::reports::reasoning::Readings::of_a_record(&self, record: &Record) -> Result<OfARecord, ChecksError>
checks::reports::reasoning::Readings::of_a_step(&self, id: &str) -> Result<Option<OfAStep>, ChecksError>
checks::reports::reasoning::says_both_intent_and_delivery(record: &Record) -> bool
checks::reports::reasoning::turned_refuted(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<TurnedRefuted>, ChecksError>
checks::reports::reasoning_report::reasoning_report(view: &dyn Reader, kept: &dyn Kept, asked: Asked<'_>) -> Result<Option<ReasoningReport>, ChecksError>
checks::reports::repair::repair_report(view: &dyn Reader, views: &dyn Kept) -> Result<RepairReport, ChecksError>
checks::reports::said_of_delivery::SaidOfDelivery::is_empty(&self) -> bool
checks::reports::said_of_delivery::SaidOfDelivery::within(&self, region: &BTreeSet<String>) -> Self
checks::reports::said_of_delivery::in_the_design(view: &dyn Reader, kept: &dyn Kept, until: Until) -> Result<Arc<SaidOfDelivery>, ChecksError>
checks::reports::said_of_delivery::of_these<'a>(view: &dyn Reader, kept: &dyn Kept, ids: impl IntoIterator<Item = &'a str>) -> Result<SaidOfDelivery, ChecksError>
checks::reports::said_of_delivery::still_planned_answer(view: &dyn Reader, gap_id: &str, affected: &[String]) -> Result<Option<String>, ChecksError>
checks::reports::said_of_delivery::together_answer(view: &dyn Reader, gap_id: &str, affected: &[String]) -> Result<Option<(String, Vec<String>)>, ChecksError>
checks::reports::unclaimed::unclaimed_findings_near(view: &dyn Reader, change_event_ids: &[&str]) -> Result<UnclaimedFindings, ChecksError>
checks::reports::what_checks_show::no_longer_shown(view: &dyn Reader, kept: &dyn Kept, until: Until) -> Result<Vec<NoLongerShown>, ChecksError>
checks::reports::what_checks_show::shown_or_claimed(view: &dyn Reader, kept: &dyn Kept, until: Until) -> Result<ShownOrClaimed, ChecksError>
checks::reports::what_next::what_next(view: &dyn Reader, views: &dyn Kept, limit: usize) -> Result<WhatNext, ChecksError>
checks::reports::work_elsewhere::work_elsewhere(view: &dyn Reader, views: &dyn Kept) -> Result<WorkElsewhere, ChecksError>
checks::reports::works_within::works_within(view: &dyn Reader, views: &dyn Kept, seeds: &[String]) -> Result<WorksWithin, ChecksError>
checks::run_checks(view: &dyn Reader, views: &dyn Kept, checks: &[&dyn Check], until: Until, call: &str) -> Result<Found, ChecksError>
checks::set_acknowledged_apart(view: &dyn Reader, findings: Vec<Finding>) -> Result<SetApart, ChecksError>
checks::takes_part_in_reasoning(view: &dyn Reader, id: &str) -> Result<bool, ChecksError>
```
