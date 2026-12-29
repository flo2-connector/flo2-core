# Detailed design 7: `checks`

**Status: agreed by the owner on 2026-12-05** ("yes, I agree with the six choices and the five interface
changes", to every recommendation of section 4 and the changes of section 9). It is the seventh of the thirteen
detailed designs ([the order](README.md)). It says how `checks` keeps [interface 6 (a check)](../interfaces/06-a-check.md), on top of
`graph`, `views` and `kinds` as their detailed designs ([3](03-graph.md), [4](04-views.md), [6](06-kinds.md)) were
agreed.

**Built:** `checks` holds code, since build 5 of 8.

It is built on those documents; on the `checks` entry of the [module list](../modules.md); on
[where reflow2's code goes](../where-reflow2s-code-goes.md) and [the reasoning rules](../reasoning-rules.md); and on
reflow2 0.105.0's source, read for this document: the handlers of the twelve tools (`coherence.rs`, `ask.rs`,
`assure.rs`, `built.rs`, `temporal_tools.rs` in `reflow2-mcp/src/tools/`), and the library files they call:
`detect.rs` (the gap checks, finding ids, acknowledgements, questions), `heal.rs` (the defects), `report.rs`
(`loop_status`, `graph_report`, `what_next`), `scope.rs`, `propagate.rs`, `owed.rs`, `confirm.rs`,
`loop_closure.rs`, `open_increments.rs`, `closure.rs`, `drift.rs`, `structure.rs`, `surprises.rs` and
`graphalg/communities.rs`.

**Changed on 2026-12-14.** The owner moved `reconcile_artifacts` to a new module, `reconcile`, before it was built
([detailed design 14](14-reconcile.md)), and added `choices_in_doubt` and `repair_report` to this module's tools,
which became thirteen; `reasoning_report` is the fourteenth since 2026-12-25. Sections 1 to 3 below are changed for
it. The two added reports were built on 2026-12-15 (build 5 step 15; section 3, "As built").

## 1. What `checks` is for

The reports that read a whole design, for fourteen tools: `detect_gaps`, `loop_status`, `what_next`, `graph_report`,
`propagate_from`, `arrival_delta`, `closure_report`, `open_questions`, `unclaimed_findings`, `acknowledge_gaps`,
`gap_to_prompt`, `choices_in_doubt`, `repair_report` and `reasoning_report`. A check reads one view and returns
findings; a report is a named set of checks, or a unit of its own.

It provides interface 6. It uses `graph` (a read view), `views` (derived results), `schema` and `kinds` (what a
kind says about one of its records, and the three writes of section 3).

**How `checks` reads (added 2026-12-16).** Every function of `checks` that reads takes the read asks of `graph` as a
trait (`&dyn graph::Reader`) and the kept results of the same view as a trait (`&dyn views::Kept`, interface 14,
section 2). None names the view type or `views`' own handle. What a check is handed (`Reading`) holds the two, with
the shared results of its run. A handler in `tools` hands over its view and `views.of(view)`. Whether the call was
stopped is asked of the reader. A finding set is kept through the kept results' slot for a result its user keeps, so
it is kept with the view as before.

## 2. Its parts

One crate, `checks`.

| Part | Holds | Drawn from |
|---|---|---|
| `finding.rs` | the finding and its fields; its id (FNV-1a of the check's name and the sorted affected ids, or `|aggregate` for the 18 finding names that count a whole population); the order (findings with affected records first, then severity, then id); cutting to size | `detect.rs` types, `gap_id`, `budget_gaps` |
| `shared.rs` | the shared results of one run (section 3) | `detect.rs` `population`, `breaches_not_closed`; the memo of `graph.rs` |
| `gaps/` | one unit for each of the 51 gap checks (choice C1), in reflow2's order; the three on a line of reasoning are in one file, `lines_of_reasoning.rs`; `delivery.rs` and `deliveries.rs` say whether a requirement is delivered | the 51 detecting functions of `detect.rs` and the helpers they call |
| `defects/` | the defect checks, each a unit (`DefectCheck`) whose finding carries the defect's fields (decided 2026-12-02), their run (`run_defects`) and which are open | `heal.rs`, and `narrowing.rs`'s recheck of stored items |
| `reports/` | the reports (twelve as designed; `reconcile_artifacts` among them went to `reconcile` on 2026-12-14, and `choices_in_doubt` and `repair_report` joined in step 15, and `reasoning_report` on 2026-12-25): `detect_gaps` (with region), `loop_status` (floor and five sections), `what_next`, `graph_report` (JSON and markdown), `propagate_from` (the walk and the redo list), `arrival_delta`, `closure_report`, `open_questions`, `unclaimed_findings`, `reconcile_artifacts`, and the read halves of `acknowledge_gaps` and `gap_to_prompt` | `report.rs`, `scope.rs`, `propagate.rs`, `owed.rs`, `confirm.rs`, `loop_closure.rs`, `open_increments.rs`, `closure.rs`, `drift.rs`, `temporal.rs` |
| `reasoning/` | how a claim in a line of reasoning reads (section 3, "How a line of reasoning reads") | `inference.rs`, `inference_memo.rs`, `inference_ruling.rs`, and what they read of `hypothesis.rs`, `kept_record.rs`, `equivalence.rs`, `failed_route.rs` |
| `reads.rs` | what is read for a rule that is `kinds`' or `views`' (section 3, "What is read for a rule of another module"; added 2026-12-26) | what those rules read in reflow2 |
| `communities.rs` | reflow2's Leiden communities, used by the surprising-couplings part of `graph_report` (decided 2026-12-02) | `graphalg/communities.rs`, `surprises.rs` |

The public types:

| Type | What it is |
|---|---|
| `Check` | a unit: what it is (its name, the finding names it raises, the shared results it needs, the record types it applies to) and `run` |
| `Finding` | the fields of interface 6, section 2 |
| `Defect` | a defect check's finding: reflow2's defect fields (kind, severity, words, the repair or why it is a judgement, the records, the records other defects of its kind share, and a stored item the schema refuses) |
| `Report` | a report's reply content and its list of what was not computed |
| `NotComputed` | which section or check, what it would have said, which call gives it, why, and whether it had started |
| `ChecksError` | the failures of section 5 |

```mermaid
flowchart TB
  tools["tools: a report tool's handler"]
  hub["hub: a report on a member"]
  subgraph ck["checks"]
    reports["reports: fourteen"]
    gaps["gap checks: 48"]
    defects["defect checks"]
    shared["shared results of one run"]
    found["finding sets, kept with the view"]
  end
  vw["views: counts, withdrawn set, design network, centrality"]
  gr["graph: a read view, with its read counter and stop signal"]
  kd["kinds: what a kind says; the three writes"]
  tools --> reports
  hub --> reports
  reports --> gaps
  reports --> defects
  gaps --> shared
  defects --> shared
  reports --> found
  shared --> vw
  gaps --> gr
  defects --> gr
  reports --> kd
```

## 3. How each ask is carried out

### A run of checks

A report asks for the finding set of its view. If the view already has one, it is used: it is kept with the view
and dropped when the view is let go of (decided 2026-12-02), so `loop_status`, `graph_report`, `open_questions`
and `gap_to_prompt` asked on one view work the checks out once between them, as reflow2's memo did between
writes (built with step 11: `views` holds the set under a name, interface 14, and drops it at the next commit;
a run that did not finish is not kept). Otherwise each check runs in order, one after another, on the caller's
thread. Before each, the report
asks whether the call has been stopped or its time is used; a check that stops or fails is named in what was not
computed, and the rest go on. After the gap checks, reflow2's post-pass that joins an unallocated and an
unrealized finding on one capability runs, and the set is sorted.

A finding with an accepted acknowledgement (the decision `decision:ack:` and the finding's id without `gap:`) is
taken out of the set, as reflow2 does. Parking is read by the checks that honour it, from the record's governing
link. (A file is found by `orphan_node` when nothing says what it is for; since 2026-12-23, on the owner's word, a
link to its author does not say it, where reflow2 counts it as one that does.) reflow2 lists eleven names as readers
of parking, ten gap checks' and the defect check `orphan_node`'s; `detect_gaps` marks their rows `parks: true` and
gives the parking sentence once, and `gap_to_prompt` phrases such a finding from its description with the sentence
after it.

### The shared results of one run

Worked out on first ask, kept for the run (interface 6, rule 8):

- from `views`: the counts by type, the withdrawn set, the design network and the centrality measure;
- worked out here: the population (how many records of each kind the checks compare against); the breaches
  not yet closed, which reflow2 works out twice in one `loop_status` (once in its floor, once in the gaps
  section); whether the design holds a line of reasoning, which reflow2 works out four times in one run.

### `loop_status`

The floor first, always, with no time limit, as in reflow2: questions, decisions put to someone, capabilities
claiming a result without a passing check, drift without a disposition, follow-ups, deferrals, breaches, owed
computations, repairs, open increments, the digest of checks, and, for one contributor, what awaits their word.
Then the five sections in order (the confirmation ledger, reasoning, loop closure, gaps, defects), each only while
time is left (20 seconds unless asked, counted from when the call arrived). The reasoning section
is what the reasoning still owes, absent on a design with no step (choice C5).

### `detect_gaps` with a region

reflow2 works out the region as the seed's contained records, and what `propagate_from` reaches from them to the
depth asked, 2 unless asked. For a Project seed the records include the lines of reasoning it holds: every step,
its premises and conclusion, and what contradicts any of them, but for those another Project contains. Choice C2
keeps that set and drops the ranking it does not use (`reports::propagate::reached`). A finding is in the region
when any record it is about is; the reply counts what was left out, says when the region holds over half of the
findings that could be in any region, and says when the seed has no links, as reflow2's does.

### `propagate_from`

reflow2's walk: breadth first over each record's links, with reflow2's table of which link types are walked up,
down, sideways or not at all, its pruning rules, depth 5 unless asked, ranked by distance, then whether a risk link
was crossed, then the centrality measure from `views` (decided 2026-12-05, choice V5), then id. The redo list is
reflow2's second walk with no depth limit. What the change does to the lines of reasoning (inferences, objections
returning, checks gone stale, rulings lost, reasons to exist lost, arguments lost, equivalents reached) is asked of
the evaluator with the same seeds, and stands beside the walk (since 2026-12-24). A walk into another design is
`hub`'s (interface 8): on a hub's address the walk of the call's own design is made here as on any other, and `hub`
has the same walk made in each design it goes on into, from the references that design keeps, each within this
tool's 5 seconds on a design of the everyday size and all of them under the call's one clock ([detailed design
9](09-hub.md), "Carrying a change's spread into other members"; built 2026-12-22, build 8, step 4). A pin says where
the change goes on, in `continue_in`, and carries nothing on by itself.

Which open increments the walk's radius reaches is a reading made after the walk, from its answer, and no part
of the walk: "The open increments a change's radius reaches", below (built 2026-12-16).

### The two writes (`acknowledge_gaps`, `gap_to_prompt`)

The report reads; the write goes through `kinds` (interface 6, rule 2), in a function of the kind's unit that does
exactly what reflow2 writes (choice C3):

| Tool | Unit | What is written, as reflow2 writes it |
|---|---|---|
| `acknowledge_gaps` | decision | for each finding: the accepted decision `decision:ack:<hex>`, named "Reviewed: {gap id}", with the reason; a governing link from each affected record that exists; the approver's signature when named. All or none. Refused while an accepted decision has withdrawn the decision of that id, naming the one to take back (since 2026-12-24): a second one there would answer nothing. Unsigned: recorded with a note on a person's own machine, and refused when the design is served for others and the gateway names nobody, as reflow2 does (corrected on the owner's word of 2026-12-13) |
| `gap_to_prompt`, its second pass | question and answer | the question `question:<hex>` with the finding's id, the wording, who it was put to and its place in a batch; links to the evidence and the affected records |

`reconcile_artifacts` was the third of these writes until 2026-12-14. Its comparison and what it records are now
`reconcile`'s, written through the same functions of `kinds` by its handler
([detailed design 14](14-reconcile.md); interface 17).

### The other reports

`what_next`, `graph_report` (with its markdown form), `arrival_delta`, `closure_report`, `open_questions` and
`unclaimed_findings` are carried as reflow2 has them, reading through the view, with the exceptions of choices C4
and C6.

### The current increment, and what a write touched

Designed on 2026-12-16, with the third step of the increment "increments have teeth", and built with that step.
Two readings, asked by `tools` for `callpath`'s stage 12 after a write's commit
([interface 6](../interfaces/06-a-check.md), section 3; [detailed design 12](12-callpath.md), "Stage 12"). Neither
is a report or a check: they run no check, take no kept results and no shared results, are never cut to a size,
and write nothing. They live in `reports/`, in a file of their own beside `arrival.rs` and `loop_status/`, whose
readings they share. reflow2 0.105.0 has neither.

**Which increment is current.** The open increments are the DesignEpoch records whose `status` reads `planned`,
asked of the index, since `status` is an indexed property; `loop_status` finds them by passing over every
DesignEpoch, as reflow2 does, and is left as it is.

The line is the owner's (2026-12-16; [interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md),
section 11, "The line"), and one function makes it, with one answer for one design:

1. For each open increment, the epochs a chain of PRECEDES links leads to from it are found by the walk
   `loop_status` makes for "overtaken": the links out of the increment, then out of each epoch they end at, open
   or not, each epoch once. The links out of one epoch are asked once for the whole working-out, however many
   increments reach it.
2. Each increment's key is its `sequence` (one with none after every one that has one; a value that is not a
   whole number is read as none), then the time the store recorded its making (one with none first), then its
   id. The last two are `loop_status`' order of the open increments.
3. The increments are placed one at a time: among those not yet placed that no other unplaced open increment
   reaches by step 1, the one with the lowest key. If none is free, PRECEDES runs in a circle among what is left,
   and what is left is placed by key. Nothing fails.

`loop_status` and `graph_report` keep listing the open increments by making and id, which is reflow2's reply
and does not move. With one open increment there is no line to make, and neither the times nor the links are
read.

What it reads: the `sequence` of each open increment is in the record the index gave; the time each was made is
one read each; and one ask for the PRECEDES links out of each epoch reached from an open increment. So it grows
with the number of epochs the open increments lead to, and not with the design.

The current increment is the one the session said, when it is among the open ones. Otherwise it is the first in
the line that has unfinished work. Unfinished work is read as `unfinished_items` reads it, by the same function
for one scheduled item (`scheduled_item`), so there is no second working-out of delivery. The difference is
where it stops: `unfinished_items` reads every item of an increment, for `close_increment` and `arrival_delta`,
and this reading stops at an increment's first unfinished item, since it needs only whether there is one. It
reads the schedule links into the increment one at a time, as the view gives them, and does not gather them into
the plan first: gathered first, every write paid one lookup for each item scheduled for the current increment,
which the measurement of what a write reads outside its handler showed (2026-12-16). A link from an id no record
holds is passed over, as the plan passes it over. A test holds that the answer is the one the whole list of
unfinished items gives.

The answer also says what became of an id the session said that is not among the open increments: no
DesignEpoch holds it, or the status it reads now, `arrived` for an epoch that states none.

**Which open increments a write touched.** Handed the ids a write's list of changes names, which of them are
change events, and the open increments already read. For each id it reads the links out of it of four types, and
follows them toward the increments:

| The id is | Read | It touches |
|---|---|---|
| an open increment's own id | nothing | that increment |
| a scheduled item | its SCHEDULED_FOR links | each open increment one ends at |
| a file or a check | its REALIZES and VERIFIES links, then the SCHEDULED_FOR and SATISFIES links of each record they end at | each open increment such a record is scheduled for, and each one a requirement it satisfies is scheduled for |
| a capability | its SATISFIES links, then the SCHEDULED_FOR links of each requirement they end at | each open increment such a requirement is scheduled for |
| a change event (since step 4, below) | its CHANGED links, before the rest | whatever each record they end at touches, read by the rows above |

The id's type is not looked up: the four asks are made for every id, and a type that has no such link answers
with none. This is `loop_status`' reading of what moves an open increment (`what_moves`: the item, the files
that realize it, the capabilities that satisfy a requirement and their files), turned around to start from the
written record, with the checks that verify added beside the files. A test holds the two together: for every
item scheduled for an open increment, each id `what_moves` gives is read here as touching that increment. The
part a capability is allocated to and the requirements a requirement was split into are not followed.

An open increment named by its own id is found first, with no read, and the reading stops once every open
increment is touched: with one open increment, at the first id that touches it.

**The four chains are one table, read from either end.** Designed on 2026-12-16, built on 2026-12-17. A record
touches an open increment when it is the increment's own record, or when one of four chains of links leads from
it to the increment. Until then the chains were written into the code of `touched`, which follows them forward.
They are one table: four rows, each the steps of one chain in order from the record to the increment, and each
step the link types that may be crossed at it. As first built it was private to `reports/increment.rs`. Since
later on 2026-12-17 it is written in `kinds`, in its definitions unit, beside the status an open increment reads
(`TOUCHING_CHAINS` and `OPEN_STATUS`), because a second module reads it: `views` is handed the same rows as data,
with that status, and keeps the ids that touch each open increment ([detailed design 4](04-views.md), "The ids
chained to a record"). `checks` names the two as `CHAINS` and `PLANNED` and writes neither again.

| Chain | The links crossed, from the record to the increment | The record is, as a rule |
|---|---|---|
| 1 | SCHEDULED_FOR | a scheduled item |
| 2 | SATISFIES, then SCHEDULED_FOR | a capability that satisfies a scheduled requirement |
| 3 | REALIZES or VERIFIES, then SCHEDULED_FOR | a file or a check of a scheduled item |
| 4 | REALIZES or VERIFIES, then SATISFIES, then SCHEDULED_FOR | a file or a check of a capability that satisfies a scheduled requirement |

```text
pub const TOUCHING_CHAINS: [&[&[&str]]; 4] = [
    &[&[SCHEDULED_FOR]],
    &[&[SATISFIES], &[SCHEDULED_FOR]],
    &[&[REALIZES, VERIFIES], &[SCHEDULED_FOR]],
    &[&[REALIZES, VERIFIES], &[SATISFIES], &[SCHEDULED_FOR]],
];
```

Two readings are driven from it, and neither names a link type of its own.

Forward, from records, is `touched`. For each id it crosses each row's steps in order, by the links out of the
id, and keeps the open increments the last step ends at. Its name, its arguments, its answers and what it asks
are as they were: an ask is made once for one id and one link type in a reading, so it is still four asks for
each id, two more for each record it realizes or verifies, and one more for each requirement satisfied. The table
above this one says the same in a write's words. A change event is still read first, with what it is drawn
CHANGED to (below): CHANGED is no row, since it leads to a record and not toward an increment. The counted
cases of `crates/checks/tests/the_current_increment.rs` stand as they are, and they are what holds the forward
reading unchanged.

Back, from an increment, is the ids chained to its record, which `views` keeps and `checks` asks through the
kept results:

```text
views::Kept::chained_to(&self, end: &str) -> Result<ChainedTo, ViewsError>
```

Asked with an open increment's id, it answers the ids that touch the increment: the increment's own id, and
every id a row leads back to. A row is crossed from its last step to its first, by the links into each id.
`views` reads them the first time an increment is asked about, whole, and from then on changes them in place at
each commit, so a later ask reads nothing. With s ids scheduled for the increment and c ids that satisfy one of
those, the first ask makes, each once for one id and one link type: one ask for the SCHEDULED_FOR links into the
increment; one for the SATISFIES links into each of the s; two for the REALIZES and the VERIFIES links into
each of the s; and two for the REALIZES and the VERIFIES links into each of the c. That is 1 + 3s + 2c asks.

As first built, on 2026-12-17, the reading back was a function of `checks`, `touching`, which gave the ids one
after another in a fixed order and read only as far as it was asked, and nothing was kept: every call read the
plans again. It stood for less than a day and is gone, with its type `Touching` ("The open increments a
change's radius reaches", "What it replaced").

An id is chained to an increment's record exactly when `touched` names that increment for the id. Both cross
the same rows over the same links, one from the record's end and one from the increment's, and both follow a
link by its type and its two ids, whatever its ends hold. So the two agree on any set of links, one with an end
no record holds included, and neither leans on the store's rule that a link ends at records. A row added to the
table is read both ways from the day it is added. A test holds the two equal on generated designs ("The open
increments a change's radius reaches", "Its checks").

The two do read a link from opposite ends: `touched` among the links out of its first end, the reading back
among the links into its second. That a link is found from both its ends is `graph`'s to hold. Its generated
write sequences hold that after every commit, beside the rule that a link ends at records, built with this
([detailed design 3](03-graph.md), section 8).

`tools` asks `touched`, and asks `increments_reached` below, which is the one caller of the reading back in
`checks`. `what_moves` stays `loop_status`' own and is not driven from the table: it answers what reflow2
answers, per scheduled item and by the item's type, and the test that what it gives is read here as touching
stands.

**A change event reaches what it changed** (added on 2026-12-16, with the fourth step of the increment; it
changes the reading step 3 built). A change event is about the records it is drawn CHANGED to, and those links
are written once: `add_change_event` called again with the event's id and only a `rationale` commits the event's
record alone, and a link written again unchanged is in no list of changes
([detailed design 3](03-graph.md)). Read from the list alone, such a write named the event's id, which is
scheduled nowhere and delivers nothing, so a revise of a change that is in an open increment was read as
touching none. So the reading is also handed which ids are change events. `tools` tells them from the list
with no read: the id of each ChangeEvent record entry created or changed, and the `from` end of each CHANGED
link entry created or changed. Then, before the walk and unless every open increment is already touched by its
own record:

1. for each change event, the CHANGED links out of it are asked, once;
2. each record one ends at joins the ids, unless it is among them already. One that is an open increment's own
   record touches it with no further read;
3. the walk then reads the ids the list named and the ones reached, each once.

The far ends join the ids before the walk so that no record's links are asked twice: on the call that first
records a change they are among the ids already, as the ends of the links the call drew, and the only cost is
the one ask. On a revise each record the change is drawn to is read as any id is. A write that names no change
event is handed none and reads what it read before. INVALIDATES, to the findings a change answers, is not
followed, and neither is a finding's link to what it is about: a finding touches an increment on the call that
draws its link to a scheduled item, and a later revise of the finding alone does not
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, choice 22).

What this gives `tools` for `add_change_event`'s reply, with no reading of its own: the open increments the
recorded change touches, on the first recording and on every revise (interface 10, section 11, "A recorded
change").

A SCHEDULED_FOR link that ends at a Release, or at an epoch that is not open, touches nothing. An id no record
holds any more, because the write deleted it, has no links left to read; the links the write deleted with it are
in the list of changes, and their other ends are read like any other id.

Failures: a read that fails or is stopped fails the reading, and `tools` says so in the field (`not_read`).
Neither reading has a part that can be left out and named as not computed.

As built on 2026-12-16: `reports/increment.rs` (`current`, `touched`). Its checks run on stand-ins, with no store
and no other module's code under test: `crates/checks/tests/the_current_increment.rs` holds each case of the current
increment, the line (PRECEDES against the order of making, `sequence` as the tie, a circle), what a write touches, a
change event read with what it is drawn CHANGED to (step 4), and what each reading reads, counted; the file's own
tests hold the placing, that whatever `what_moves` gives is read as touching, and that the reading stopped at the
first unfinished item answers as the whole list does.

### A function built with no requirement behind it

Designed on 2026-12-17, with the eighth step of the increment "increments have teeth", and built with that step. One
reading, asked two ways: by the gap check `unmotivated_capabilities` in a run, of every function of the design, and
by `tools` after a write's commit, of the few functions the write changed something of, for the member
`built_with_no_requirement` of the field `increment`
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every write: what `increment`
says of a function built with no requirement"). reflow2 0.105.0 has the check and not the second ask. Nothing the
check answers changes with this step.


**What the inputs hold**, read from the code on 2026-12-17 before this was designed, since the reading is made from
them.

- **The check** is the unit `gaps/unmotivated_capabilities.rs`, drawn from reflow2's
  `detect_unmotivated_capabilities`. It answers nothing on a design that holds no Requirement record, by the count
  of the shared population, which counts every record of the type. Otherwise it reads every Capability that is not
  withdrawn, leaves out one whose id is the subject of an open deferral, and raises `unmotivated_capability` for
  each that has no SATISFIES link out of it: one narrow ask, stopped at the first link. It reads no status, of the
  function or of what the link ends at, and follows no DECOMPOSES link. (Since 2026-12-24 a requirement that was
  withdrawn or dropped is none behind it, and is not counted either: "Where a report is about something else",
  below.) Its finding is about the one function, so
  the finding's id is made from that function's id alone.
- **Withdrawn** is the kept set of `views`, as `kinds` defines it: an OBSOLETES link from a Decision whose `status`
  reads `accepted` ([detailed design 4](04-views.md)). A function that another function replaced is not withdrawn
  by that: its OBSOLETES link comes from a Capability.
- **An open deferral** is read by `open_deferrals` in `gaps/common.rs`, which reads every TemporalFact: one whose
  `fact_type` reads `deferred_derivation`, that holds no `valid_to`, and that no INVALIDATES link ends at. Since
  2026-12-24 one that was withdrawn is none, and a link from a record that was withdrawn ends none. Its
  subject is its `subject_id`. The schema indexes `subject_id`, refuses a served write whose `subject_id` names no
  record, and pairs the property with a HAS_TEMPORAL_FACT link from the subject to the fact, which `graph` keeps in
  step with it.
- **An acknowledgement** is the accepted decision whose id is made from the finding's id (`acknowledgement`, in
  `run.rs`): one record read by its id, and, since 2026-12-24, one ask of whether it was withdrawn where it is
  there. `acknowledge_gaps` writes that decision and a GOVERNED_BY link to it from each record the finding is about
  (`decision/acknowledge.rs` in `kinds`), so a write that deletes the decision holds those links in its list of
  changes, deleted before the record.

- **A function becomes built** by a write that makes a Capability record with `status` `realized` or `verified`, or
  changes that property. The owner's-word gate does not cover the type, and `kinds` lets any status follow any
  other. Among the served tools those are `set_capability_status`, `add_capability`, `create_node`, `create_nodes`,
  `replace_text` and `import_graph`; no other served tool writes a Capability record.
- **The requirement goes from behind a function** when its last SATISFIES link is deleted: by `delete_edge`, by
  `delete_node` of the requirement, whose links are deleted with it and are entries of the list before the record's,
  and by `add_capability` with `replaces`, which moves the replaced function's SATISFIES links to the new one
  (`common/near_match.rs` in `kinds`) and leaves the replaced one its stored status. A requirement that is dropped
  or withdrawn keeps its links.
- **The list of changes** names each record made, changed or deleted, with the names of the properties that
  changed, and each link made, changed or deleted, with its type and both ends
  ([interface 5](../interfaces/05-list-of-changes.md)). It holds no value, so what a record reads after the write
  is read from the view.

**The test is one function.** `satisfies_nothing`, in the check's own unit: handed what reads which records stand and a
function's id, whether no SATISFIES link runs out of it to a requirement still wanted, stopped at the first that
is. The check's
`run` asks it of each function it reads, and the reading after a write asks it of each built function it looks at.
What "a requirement behind it" means is therefore written once, and a change to it changes the finding and the line
together. The same unit gives the id of the finding it raises for one function (`finding_for`), so the id the check
writes and the id the reading asks the acknowledgement of are made in one place.


**What is left alone is asked by one function each, in two ways.** A run reads the whole design, so it asks sets
built once. A reading after a write looks at a few functions, and building a set for them would be a scan, which
stage 12 does not make ([interface 7](../interfaces/07-a-tool.md), rule 10). So each of the three is one function
that says what the word means, asked of a set in a run and of the one record after a write:

| What | In a run of the check | After a write | The one function |
|---|---|---|---|
| Withdrawn | the kept set, `Kept::is_withdrawn` | `reads::is_withdrawn`, of the definition `kinds` gives (`views`' own `Withdrawn::is_withdrawn_in` until 2026-12-26): one narrow ask for the OBSOLETES links into the function, and the record at the other end of each | `Withdrawn::withdraws` says whether the record at the other end withdraws, and is the function `views` builds the kept set by and moves it forward with ([detailed design 4](04-views.md), section 3) |
| Under an open deferral | `deferred_subjects`, the subjects of `open_deferrals`, which reads every TemporalFact | `under_open_deferral`, new in `gaps/common.rs`: one ask of the index for the TemporalFact records whose `subject_id` is the function's id, and the test below of each | `is_open_deferral`, new in `gaps/common.rs`: of one TemporalFact, whether it is an open deferral marker. `open_deferrals` asks it of each fact it reads, where it made the same three tests in line |
| Its finding acknowledged | `set_acknowledged_apart`, by the handler, after the run | `acknowledgement`, of the id `finding_for` gives for the function: one record | `acknowledgement`, as it stands. The id is made by the function that makes a finding's id, through `finding_for` of the check's own unit |

The two ways of asking for a deferral differ in one case, and it is stated as it is. `open_deferrals` reads
`subject_id` with the spaces around it taken off, as reflow2 does, and the index holds the value as stored. So for a
marker whose stored `subject_id` has spaces around a function's id, the run leaves that function out and the reading
after a write does not find the marker, and the line is said for a function `detect_gaps` does not list. A served
write stores such a value only where a record's own id is written with those spaces, since the value must be a
record's id; an import keeps any value, and reports one that names no record. Whether the reading can agree with the
run here at no more cost was worked through on 2026-12-17. It cannot: from the function's side such a marker is
found only by reading every TemporalFact, since no ask of the index answers a value that is the id with spaces
around it; and the HAS_TEMPORAL_FACT link `graph` keeps with the property runs from the record the stored value
names, when it names one, so asking for that link out of the function finds no marker the index does not. The other
side is closed at no cost: a function whose own id is empty or has a space at either end is never in the run's set
of subjects, which holds each with the spaces taken off, and `under_open_deferral` answers no for it without a read.


**The reading after a write.** One public function, in a file of its own, `reports/functions.rs`, where a second
reading of a function after a write can sit beside it (interface 10, section 11, choice 90):

- `built_with_no_requirement`, handed a reader and the entries of the write's list of changes. It answers nothing
  when no function reads so, and otherwise every such function in order of id, each with its id, its name as an
  item is shown (cut as an open increment's name is) and its status. `tools` shows the first ten.

It is handed the entries and not a list of ids, where `touched` is handed ids `tools` picked: which entries matter
is what the reading reads, and that is this module's to know. In order:

1. **Which functions are looked at, from the entries alone.** The id of each Capability record made; the id of each
   Capability record changed whose changed properties hold `status`; the `from` end of each SATISFIES link deleted;
   the `to` end of each OBSOLETES link deleted; the `from` end of each HAS_TEMPORAL_FACT link deleted; and the
   `from` end of each GOVERNED_BY link deleted whose `to` end is the decision that acknowledges that record's
   finding, which is told from the two ids alone, since an acknowledging decision's id is made from the finding's.
2. **Which more, at one read each.** For each Decision record changed whose changed properties hold `status`: the
   OBSOLETES links out of it, one narrow ask, and the record each ends at; and, when its id is an acknowledgement's
   (`is_an_acknowledgement`, beside the function that makes that id), the GOVERNED_BY links into it, one narrow ask,
   and the `from` end of each whose finding it acknowledges. For each requirement the write left dropped or
   withdrawn, the `from` end of each SATISFIES link into it: its `status` moved, an OBSOLETES link was made to it, or
   the decision one leaves was accepted (since 2026-12-24). For a deferral marker or an acknowledgement withdrawn the
   same way, what it set aside; and for a record that stands again, the subject of each fact it INVALIDATES. For
   each TemporalFact record changed whose changed properties hold `valid_to` or `fact_type`, and for the `to` end of
   each INVALIDATES link made: the TemporalFact of that id, one read, and the record its `subject_id` names
   (`subject_of`, in `gaps/common.rs`).

3. **Each id once, in order of id.** The Capability of that id is read: one read. With none, or with a `status`
   that is neither `realized` nor `verified`, the id is done. Then `satisfies_nothing`; then withdrawn; then the
   deferral; then the acknowledgement; each only when the one before did not settle it.
4. **What is left is the answer.**

Step 1 reads nothing. An id that is no function costs the one read that finds no Capability: the `from` end of a
SATISFIES link may be a part or a file, since the schema lets any record satisfy. The entries the first two steps
read are the ones `views` reads to move the withdrawn set forward (the ends of OBSOLETES links, and the links out of
a decision that changed), narrowed to what can bring a function back: a link deleted, and a decision whose status
moved. A link drawn, but an OBSOLETES link to a requirement, and a decision or a marker made, can only set a function
aside, and a function set aside is not named. An acknowledgement taken back is read the same way: the decision
moved away from `accepted`, or deleted, its links going first.


What it does not read: how many requirements the design holds, which the check reads to stay silent on a design
with none (interface 10, section 11, choice 85); of what a SATISFIES link ends at, more than whether it is withdrawn
or dropped; and the function's parent.

**What it reads.** With f functions looked at, b of them built, and n of those with no SATISFIES link:

| For | What is read |
|---|---|
| a write whose entries name none of the above | nothing |
| each of the f | one record by its id |
| each of the b | its SATISFIES links, until one ends at a requirement still wanted: for each, one narrow ask for the OBSOLETES links into it, one record for each found, and one ask of the index whether it is dropped |
| each of the n | one narrow ask for the OBSOLETES links into it, and one record for each link found; one ask of the index for the TemporalFact records that name it, and for each open marker found two narrow asks, for the INVALIDATES and the OBSOLETES links into it; one record by its id, the acknowledgement, and when it is there one narrow ask for the OBSOLETES links into it |
| each Decision whose `status` changed | one narrow ask for its OBSOLETES links; and, when its id is an acknowledgement's, one narrow ask for the GOVERNED_BY links into it |
| each TemporalFact whose `valid_to` or `fact_type` changed, and each INVALIDATES link made | one record by its id |

It grows with what the write named and never with the size of the design. No type is read through and nothing is
counted. The check reads what it read before the step: the same asks in the same order, through the one function.

**Failures.** After a write, a read that fails or is stopped fails the reading, and `tools` says so in the field's
`not_read`, as for any failure of that stage; the write stands. In a run nothing changes.

**Its time.** Measured on 2026-12-17 with a release build, on the made-up design of the timing run
(`crates/host/tests/tool_timing.rs`: 9,636 records and 84,261 links, with an open increment). The step gives that
run one call more, made last: `add_capability` making a function `realized` with no requirement named, whose reply
holds the line. The same test was run six times with the step and five times on the tree without it, the two trees
in turn for the last five runs. The call took 0.026 to 0.031 s with the step and 0.025 to 0.029 s without it, and
its reply grew from 2,166 bytes to 2,676 by the member. No other timed call moved by more than it moves from one run
to the next: `detect_gaps`, whose check now asks `satisfies_nothing`, took 1.21 to 1.32 s with the step and 1.18 to
1.28 s without it; `add_change_event` 0.006 to 0.014 s and 0.007 to 0.014 s; `replace_text` 0.003 to 0.004 s and
0.003 s; and the accept that names no increment 0.008 to 0.014 s and 0.014 to 0.017 s.

**Its checks.** Nine tests on stand-ins, with no store
(`crates/checks/tests/a_function_built_with_no_requirement.rs`), over one made-up design of eighteen functions, one
for each line of a table of cases. Each line is read as the table says: a function built with nothing behind it is
answered, with its status, and one with a requirement, one that is `planned`, one that is `in_progress`, one
withdrawn, one under an open deferral and one whose finding is acknowledged are not. One test holds the two ways of
asking together: handed an entry for every function, the reading answers exactly the built functions among the open
findings `unmotivated_capability` of a run of the check on the same design, id for id. A function is looked at for
each entry of the list above and for no other: an edit of its description, a link drawn and a decision made answer
nothing and read nothing. The last SATISFIES link deleted answers the function and one of two deleted does not, and
a requirement deleted answers each built function it alone stood behind, in order of id. Each of the three ways a
function is set aside is answered by the write that takes it back. A name is cut as an increment's is and left out
when the record holds none. What each case reads is counted, ask by ask: five for a built function with nothing
behind it, two with a requirement, one for a record that is not built or is no function. And a read that fails fails
the reading, in the storage failure's words. The check's own findings are held to reflow2's as before
(`crates/tools/tests/reflow2_findings.rs`), and its reads as before (`crates/tools/tests/reads_of_the_checks.rs`).


**What it asks of the interface documents.** [Interface 6](../interfaces/06-a-check.md) names the reading and what
it answers, and says how it is called. [Interface 14](../interfaces/14-derived-results.md) already names
`Withdrawn::is_withdrawn_in`: the increment's seventh step made that function public for its own reading after a
write, and this step asks the same function and adds nothing there. Interface 10 sets the member out, in sections 8
to 11. None changes what a caller of a kept tool is answered.

### The open increments a change's radius reaches

Designed and built on 2026-12-16, with the fifth step of the increment "increments have teeth"
(`reports/propagate/increments.rs`). A third reading beside the two above, asked by `propagate_from`'s handler
once the walk has answered, for the field `increments_reached` of its reply
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`propagate_from`: the reply
field `increments_reached`"). Like them it is no report and no check: it runs no check, is never cut to a size
and writes nothing. It takes the kept results for one thing, since 2026-12-17: the ids that touch each open
increment. reflow2 0.105.0 has none of it.

**How it reads was designed again on 2026-12-16, and built again the day after.** The step built a reading made
from the walk's side, which read the links of the records at the walk's last depth. It had a bound and a
dependence: past 10,000 records at the last depth the links were not read, and the answer was the whole
radius's only while the walk crossed every link the reading follows and every link ended at records. The
owner's word of the same day is that a limit a design states is addressed, not accepted. So the reading is made
from the increments' side: the ids that touch each open increment, set against the radius. It has no bound and
rests on neither of the two. This part is that reading, as built. "What it replaced", near its end, says what
the step's reading did.

**The ids it reads are kept, since later on 2026-12-17.** As built that morning, the reading read the plan of
every open increment its walk did not reach on every call, and this part said so as what the reading costs: 805
asks for five plans of 40 items and 8,001 for one of 2,000, again at each call. That is a cost a design states,
and the same word of the owner holds for it. So the ids that touch an open increment are `views`' to keep
([detailed design 4](04-views.md), "The ids chained to a record"): read whole the first time an increment is
asked about, changed in place at each commit by the list of changes, and let go when the increment closes. The
reading here asks for them and sets them against the radius. What it names is what it named. What a call reads
after the first is the ask of the index.

**What the walk hands back**, read from the code on 2026-12-16, since the reading is made from it.

- `propagate_from` answers a `BlastRadius` that holds the walk whole: the seeds as given; those of them no
  record holds (`unknown_seeds`), which are not walked from and are not refused; and every record reached
  (`impacted`), each once, by its first and shortest path, with its type and its distance, nearest first. The
  seeds are not among the records reached. Nothing in `checks` cuts it.
- What a client is shown is cut in `tools`, after the walk: the summary unless `full` is asked, the rows from
  `offset` on with `full`, and either held to `budget_chars` by withholding whole rows. The handler holds the
  whole `BlastRadius` until then.
- The walk has three ways in, and each ends in the same `BlastRadius`: seeds; one recorded change's id alone,
  for which the handler asks `change_seeds` and walks from the records the change is drawn CHANGED to, so the
  change event is neither a seed nor, as a rule, a record reached; and `propagate_arriving`, which walks from
  where this design's pins say a change enters, or answers nothing when they name no way in.
- CHANGED is not in the table of links the walk crosses (`direction.rs`) and is not one of the schema's
  inference links, so the walk never crosses it.

The reading takes the ids from it and nothing else: the seeds a record holds and the records reached. It does
not use a record's distance, the depth the walk was held to, the count the walk keeps of what lies past that
depth, or which links the walk crosses.

**The reading.** One function, beside the walk whose answer it reads. Its name and its arguments are as built:

```text
checks::reports::propagate::increments_reached(view: &dyn Reader, kept: &dyn Kept, radius: &BlastRadius) -> Result<Option<IncrementsReached>, ChecksError>
```

`IncrementsReached` holds the open increments reached (`reached`), each as the `Open` the current increment's
reading already gives (its id, its name cut as `loop_status` cuts it, and whether it was cut), in order of id;
and how many records the radius holds (`records_in_radius`). It holds nothing else: the member `links_not_read`
of the step's reading is removed, and so is the constant `READ_AT_MOST`. It answers nothing on a design with no
open increment. The
walk's own function, its arguments and `BlastRadius` are as they were: the walk is reflow2's, `detect_gaps`
asks the same walk for a region, and a field put into `BlastRadius` would be written out with reflow2's reply.
`kept` is the kept results of the view (interface 14), which `tools` hands in for the view of the call, and a
test hands in as a stand-in.

1. **The open increments** are asked of the index, as `current` asks them: the DesignEpoch records whose
   `status` reads `planned`, in order of id. `current` and this reading ask through one function of
   `reports/increment.rs`, private to `checks` (`open_records`), so "open" is said once. Neither the line nor
   unfinished work is read: no increment is current for a read. With none, the answer is nothing, and that ask
   is all that was read.
2. **The radius** is gathered with no read: the id of each seed that is not among `unknown_seeds`, once however
   often it was given, and of each record reached. How many they are is `records_in_radius`.
3. **An open increment whose own record is in the radius** is reached, and nothing is asked for it. When that
   is every open increment, nothing is asked beyond step 1.
4. **For each other open increment, in order of id, the kept results are asked for the ids that touch it**
   (`Kept::chained_to`; above, "The four chains are one table, read from either end"). The radius reaches the
   increment when one of those ids is an id of the radius. The smaller of the two sets is gone through and
   each of its ids looked up in the other, with no read: the radius's ids among the increment's, or the
   increment's among the radius's.

**It is the one reading, from its other end.** The radius reaches an increment when one of its records touches
it, as `touched` reads touching. An id is among those kept for an increment exactly when `touched` names that
increment for the id. So step 4 finds an id of the radius among an increment's ids exactly when `touched`,
asked of every record of the radius, names the increment. Nothing in that leans on the walk: the radius is a
set of ids, however it was walked and wherever it stopped. Nothing in it leans on what a link's ends hold. And
no number holds it: a radius of any size is set against the increments' ids, id by id, with no read.

**Why no change event is followed.** For a write, `touched` is told which ids are change events and reads each
with the records it is drawn CHANGED to. CHANGED is no row of the table, so the ids kept for an increment do
not hold a change event for what the records it changed touch, and a change event in the radius is read as any
record is. That is the answer wanted here. A radius holds a change event only as a record the walk reached, or as one
seed among several, and the walk went no further from it along CHANGED; following it would name increments
that are not in the radius. For one recorded change asked alone the seeds are the records it CHANGED, so what
`touched` would reach through the event is in the radius already.

**What it reads.** With k open increments. For one of them, s is how many ids are scheduled for it and c how
many ids satisfy one of those.

| When | What is read |
|---|---|
| Always | one ask of the index: the DesignEpoch records whose `status` reads `planned`; and for each one narrow ask for the OBSOLETES links into it, since one that was withdrawn is not open (2026-12-24) |
| k is 0 | nothing more. The reply holds no field: one ask that finds nothing is the whole cost on a design with no open increment |
| the own record of each of the k is in the radius | nothing more |
| Otherwise, for each open increment whose own record is not in the radius, the first time it is asked about | its plan, whole, by `views`: one ask for the SCHEDULED_FOR links into it; one for the SATISFIES links into each of the s ids; two for the REALIZES and the VERIFIES links into each of the s; and two for the REALIZES and the VERIFIES links into each of the c. An ask is made once for one id and one link type: 1 + 3s + 2c, whether the radius reaches the increment or not |
| The same, every time after | nothing more |

Nothing is asked of a record of the radius. So the reading does not grow with the radius, with the depth the
walk was held to or with the design; and after the first ask about each open increment it does not grow with
the plans either. "The first time" is the first ask since the design was opened or since the increment was last
made open. It is also the first ask after a commit of more than 10,000 entries, which `graph` hands over as
"everything may have changed" (a large import is one), and after a moving forward that failed: after either,
every kept result is built again on its next ask.

**What a write pays.** The kept ids are changed inside each commit, by `views`, from the commit's list of
changes ([detailed design 4](04-views.md), "Changing it in place"). A commit that names no link of the table's
four types and no increment's record pays one look at each of its entries. A link of one of the four types
made into an id that a kept plan holds is asked what a build would ask of what is new: an item scheduled for an
open increment whose ids are kept costs the commit three asks, and two more for each record that satisfies it.
A link deleted costs no ask. An increment that closes lets its ids go with one read of its record. The cost
follows what the write itself changes of a plan, and neither the plan's size nor the design's.

**What that is in numbers.** A design with five open increments of 40 scheduled items each, and a change that
reaches none of them. The first call reads, beside the ask of the index, 605 asks when no capability satisfies
a scheduled requirement, and 1,005 when one satisfies each item: 121 to 201 for each increment, and two more
for each further capability. Each ask is for the links of one type into one id. Every call after it reads the
ask of the index. A write that schedules one more requirement, which one capability satisfies, for one of the
five reads five asks at its commit.

Set beside the reading of the last depth, which the step first built: that one read nothing when the walk
ended before the depth it was given, and four asks and more for each record at the last depth where the walk
was cut off by it, 2,700 and more on the walk below that holds 675 there, at every call. On that design this
one makes 59 asks beside the ask of the index, and two more for each capability that satisfies a scheduled
requirement there, once: one ask for each of the 19 open increments nothing is scheduled for, and 40 for the
plan of the one that thirteen items are scheduled for.

**What it costs in time, with the ids kept**, measured on the afternoon of 2026-12-17 on the test machine with
a release build, by the timing run's second test (`crates/host/tests/tool_timing.rs`,
`propagate_from_reads_the_plans_of_open_increments_of_real_size`): two runs on the code before the ids were
kept, which is the reading of that morning, and three after. The machine was slower than in the morning's runs
further down: before the change an ask took 10.4 and 10.6 millionths of a second that afternoon, where the
morning's took 7 to 9. So each figure here is set against the same afternoon's, and not against the tables
below.

The designs are the three of that test (further down): the made-up design of the everyday size with five open
increments of 40 scheduled items each; the same with one more of 2,000 items, read as arrived; and the same
with that one open. After the change each also holds 401 requirements, each satisfied by a function that a file
realizes and scheduled for nothing, 1,203 records, which the run's timed writes schedule for the fifth
increment; no walk of the run starts in that increment. So the designs hold 11,345 and 16,346 records after,
against 10,142 and 15,143 before. Each figure is the least of seven calls after a first call, over the runs:

| The timed call | Five of 40, before | after | And the large one arrived, before | after | And the large one open, before | after |
|---|---|---|---|---|---|---|
| from a record tied to nothing, which reaches none | 0.015 s | 0.009 to 0.010 s | 0.026 to 0.027 s | 0.022 to 0.023 s | 0.110 to 0.112 s | 0.022 to 0.023 s |
| from an item of one of the five, to 5 links | 0.018 s | 0.014 to 0.015 s | 0.030 s | 0.027 to 0.028 s | 0.115 to 0.116 s | 0.027 to 0.028 s |
| from a release, to 2 links | 0.220 to 0.221 s | 0.227 to 0.254 s | 0.235 to 0.243 s | 0.235 to 0.245 s | 0.321 to 0.323 s | 0.236 to 0.247 s |

With the large plan open, a walk that does not reach it took 0.083 and 0.085 s longer than with that increment
arrived, at every call, before. With the ids kept the two differ by -0.0003, 0.0004 and 0.0004 s in the three
runs, which is less than one call differs from the next. On the first design the walk that reaches nothing
paid for the 805 asks of the five plans at each call, and no longer does: 0.015 s before and 0.009 to 0.010 s
after, on a design that holds 1,203 records more.

**The first ask about a plan**, timed alone. The design the program left is opened again in the test's own
process, as the program opens it, and `views` is asked once for the ids that touch one increment: seven opens
for each plan, on each design that holds it, in each of the three runs. Every ask is a first ask, on a design
just opened:

| The plan | Asks | Ids kept | Stored items read | Least of seven | Most of seven |
|---|---|---|---|---|---|
| 40 scheduled items, 20 of them satisfied by a function | 161 | 101 | 202 | 0.0018 to 0.0021 s | 0.0023 to 0.0040 s |
| 441 scheduled items, 421 of them satisfied: the fifth increment after the run's writes | 2,166 | 1,304 | 2,608 | 0.022 to 0.025 s | 0.027 to 0.028 s |
| 2,000 scheduled items, 1,000 of them satisfied | 8,001 | 5,001 | 10,002 | 0.082 to 0.090 s | 0.089 to 0.101 s |

That is 10.3 to 11.3 millionths of a second for each ask with the keeping of what it found, where an ask alone
took 10.4 to 10.6 that afternoon. So the first ask about a plan costs what one call's reading of that plan
cost before, 0.083 to 0.085 s for the plan of 2,000, and it is paid once.

**Why this is the proper way.** The first ask about an increment reads its plan whole, also when the radius
holds an id the read would come to early. Three things decide it.

- What is kept has to be whole to be changed in place. A commit's list of changes names links, and whether a
  link chains anything to the increment is known only when the id it leads into is known to be in the plan or
  not. A read that stopped at the first id found in the radius knows that for the ids it came to and for no
  other, so what it held could not be carried over the next commit, and nothing would be kept.
- Stopping early saved asks only on a call whose radius reaches the increment, and only the asks after the
  one that found it; a call that reaches none of the plan read it whole anyway, at every call. Read whole
  once, the plan costs at most what one such call cost, 0.002 s for 40 items and 0.082 to 0.101 s for 2,000,
  and every call after it that does not hold the increment's own record costs a look-up and no read.
- It falls on the first call after a design is opened, or after an increment is made open, and the first
  `propagate_from` after an open also works out the centrality measure: 2.67 to 2.91 s for that call on these
  designs in the three runs. Beside it the five plans of 40 items are 0.010 s, and the plan of 2,000 is 0.09 s
  more, three hundredths of the call. At 10.3 to 11.3 millionths of a second for each ask, half a second of a
  first call is 44,000 to 48,500 asks, which is 11,000 to 12,000 scheduled items of this shape open at once,
  at four asks for each item. Before, plans of that size cost half a second at every call.

**A write that schedules many items at once**, timed by the same test. One call of `draw_edges` schedules 200
requirements for the fifth increment, each satisfied by a function that a file realizes. It is made once
before any call has asked about an increment, so nothing is kept and its commit changes no kept ids; and once
more, with 200 other requirements of the same shape, after the walks, when the increment's ids are kept. That
commit asks what a build asks for each item, five asks, 1,000 in all. Over the three designs in the three runs:
0.027 to 0.035 s with nothing kept and 0.037 to 0.049 s with the ids kept. Pair by pair the second took 0.011
to 0.021 s longer in eight of the nine and 0.002 s in the ninth, which is 55 to 105 millionths of a second for
each item scheduled. A walk from an item so scheduled, and from a file two links behind one, then names the
increment, from the ids as that commit left them. What those walks take is in "The walk after a write that
leaves the network as it was", below.

What such a write reads from the store, counted once on 2026-12-17 by a call added to `reads_do_not_grow.rs`
for the count and not kept in it: 100 requirements, each satisfied by one function, scheduled in one call for
an open increment. With nothing kept the call read 825 stored items, 225 of them outside its handler; with the
increment's ids kept, 1,227 and 627. That is four stored items more for each item scheduled, the same at
1,000 and at 10,000 records. One item scheduled the same way reads 29 stored items outside its handler, under
the 48 that a call of fixed size is held to ([interface 7](../interfaces/07-a-tool.md), section 9), and the
largest over the 102 calls that file measures is still 40. A call that writes many items reads outside its
handler in step with what it writes, with the ids kept or not: the reading after a write already asks about
each id the write names. What the kept ids add is the asks a build would make for those items, made once, in
the commit that schedules them. Letting the increment's ids go at such a write instead would move the cost to
the next call and make it the whole plan: 8,001 asks for the plan of 2,000 after one item more.

**The walk after a write that leaves the network as it was**, timed by the same test on the evening of
2026-12-17. As the afternoon's change left it, the walk after either of those writes worked the centrality
measure out again, as a first call does: `views` dropped the design network and the measure at any link of a
coupling type made or deleted, and SCHEDULED_FOR is one. But a link that schedules an item ends at the
increment's record, and the network holds no increment, so the network after such a write is the network
before it. Since that evening `views` keeps both through every write that leaves the network as it was
([detailed design 4](04-views.md), section 3, "When the network is kept"), and the test holds each walk after
its scheduling writes to the tool's limit of 5 s. The test also times one item scheduled alone, a record made
that the network holds (a requirement tied to nothing), and the walk after each.

Before is the code of the afternoon under the same test: one whole run that afternoon and one more of the first
design, and one whole run that evening. After is two runs that evening, one before and one after the evening's
run of before. The machine was quicker in the evening:
the first call of a session took 2.69 to 2.88 s in the afternoon's runs and 2.25 to 2.38 s in the evening's,
before and after alike. Over the three designs:

| The timed call | Before, the afternoon | Before, the evening | After, the evening, two runs |
|---|---|---|---|
| the walk after a write that schedules 200 items | 2.60 to 2.79 s | 2.13 to 2.19 s | 0.009 to 0.022 s |
| one item scheduled, the ids kept | 0.013 to 0.016 s | 0.005 to 0.027 s | 0.002 to 0.006 s |
| the walk after it | 2.63 to 2.77 s | 2.15 to 2.16 s | 0.009 to 0.022 s |
| a record made that the network holds | 0.012 to 0.016 s | 0.005 to 0.013 s | 0.004 to 0.008 s |
| the walk after it | 2.60 to 2.69 s | 2.15 to 2.24 s | 2.15 to 2.28 s |
| the write that schedules 200 items, the ids kept | 0.038 to 0.047 s | 0.034 to 0.045 s | 0.033 to 0.039 s |
| the first call of the session | 2.69 to 2.88 s | 2.25 to 2.33 s | 2.25 to 2.38 s |

The walk after a scheduling write now takes what the same walk takes at any other time on that design, 0.009 s
on the first and 0.021 to 0.022 s on the two larger. What the commit does to tell is one look at each entry of
its list and no read, and the writes show no cost from it: the times of a write differ more from one run to
the next than from before to after. On the timing run's first test, the made-up design of the everyday size, the
first `propagate_from` took 2.27 s before that evening and 2.36 and 2.13 s after, and every limit is met.

The walk after a record of the network is made is as it was, 2.15 to 2.28 s: the network gained a record, and
both are built again. So is the walk after a link that makes two records neighbours or parts two. That is the
subject of the next change of the same increment.

What the walk reads from the store is held too (`reads_do_not_grow.rs`): the walk after one item is scheduled
reads the 169 stored items the same walk read before the write, at 1,000 and at 10,000 records, and none outside
its handler. In `tools`, a design asked after each of 19 writes answers every call as a design given the same
writes and never asked, the centrality of every row with it, and builds the network and the measure again
after exactly the 7 writes that change the network (`propagate_increments.rs`,
`after_each_write_the_network_and_the_measure_kept_answer_as_those_worked_out_fresh`).

**The first call, and how `views` is compiled.** The first `propagate_from` after a design is opened is the
dearest call there is, and the centrality measure is nearly all of it. Timed alone in the test's own process,
six times each on the timing run's first design: the measure took 2.53 to 2.55 s on the code before this
change and 2.73 to 2.74 s after it, though no line of the measure changed. The file added to `views` changed
how the compiler split the crate into units, and the measure's inner loop with it. With `views` compiled as
one unit in a release build (`Cargo.toml`, `[profile.release.package.views]`) it took 2.53 to 2.56 s. Through
the program, on that design, the first call took 2.60 to 2.65 s in six runs before the change, 2.83 and 2.87 s
in two runs after it as the crate was first compiled, and 2.63 to 2.72 s in six runs with the setting. The
walks after the first call are the same before and after: 0.57 to 0.62 s from a release to 5 links, 0.21 to
0.23 s to 2 links and 0.36 to 0.40 s to 3. None of this was timed on the hosting box.

**What the reading cost while it kept nothing**, measured on the morning of 2026-12-17 on the test machine with
a release build, by the timing run (`crates/host/tests/tool_timing.rs`), three runs on the code before the
reading was changed and three after. "After" in this part, down to "What was weighed and not taken", is the
reading made from the increments' side that read the plans on every call; it stood until that afternoon.
Before is the reading of the last depth: the tree with the increment's sixth step in it and without this
change, run under the same timing tests. No other job was running on the machine.

**Each ask takes 7 to 9 millionths of a second**: 7.8, 7.2 and 9.1 in the three runs. The five plans of 40
below, read to their end, are 805 asks and 0.005 to 0.007 s. A plan of 2,000 scheduled items that the change
does not reach is 8,001 asks and 0.058 to 0.073 s. A call spends 0.5 s on this reading when the plans its walk
does not reach come to 55,000 to 69,000 asks, which is 13,700 to 17,300 scheduled items of the shape below, at
four asks for each item. Three runs earlier the same day, while another job was building on the machine, gave
9.3 to 9.9 millionths of a second for each ask, 0.075 to 0.079 s for the plan of 2,000, and 12,600 to 13,400
scheduled items for 0.5 s.

On the timing run's made-up design of the everyday size: 9,636 records and 84,261 links. It holds 20 open
increments, as the run counts them: 18 of the made-up design's own and one of the run's, which nothing is
scheduled for, and one of the run's that thirteen items are scheduled for. The thirteen are the run's seed, a
requirement a capability satisfies, and twelve requirements nothing satisfies, six of them in a chain of
needs, which the increment's sixth step scheduled for it on 2026-12-16 for `what_next`. So no walk finds
every open increment, and the reading reads on every call. The four timed calls, with what each walk held as
the run prints it:

| The timed call | Records reached | At the depth it was held to | Open increments named | Before | After |
|---|---|---|---|---|---|
| the run's own call, from the seed, the first after the design is opened | 16 | 0 | 1 | 2.19 to 2.24 s | 2.12 to 2.21 s |
| from a release, to 5 links | 3,616 | 675 | 0 | 0.45 to 0.51 s | 0.44 to 0.51 s |
| from a release, to 2 links | 990 | 338 | 0 | 0.18 to 0.19 s | 0.17 to 0.19 s |
| from a release, to 3 links | 2,310 | 1,320 | 0 | 0.31 to 0.33 s | 0.29 to 0.33 s |

The difference is less than one run differs from the next. The run's own call reaches 16 records and ends
before its depth, and its time is the centrality measure's. The three walks from a release are the walk and
the reading alone, with the measure kept from the first call. On them the reading of the last depth read the
links of 338 to 1,320 records. This one asks once for each of the 19 open increments nothing is scheduled for
and reads the plan of thirteen items to its end, since those walks reach none of the thirteen: 59 asks beside
the ask of the index, and two more for each capability that satisfies the seed.

On plans of real size, which the timing run's second test makes
(`propagate_from_reads_the_plans_of_open_increments_of_real_size`). The same made-up design, with its own open
increments read as arrived, is given five open increments of 40 scheduled items each: 20 requirements, each
satisfied by a function that a file realizes, and 20 functions, each realized by a file. With 40 scheduled
items and 20 records that satisfy one of them, a plan read to its end is 161 asks, so a walk that reaches none
of the five is 806 asks with the ask of the index. That is the first design, of 10,142 records. The second
holds one increment more, of 2,000 scheduled items in the same shape, read as arrived: 15,143 records, and
the same 806 asks, since a plan that is not open is not read. The third is the second with that increment
open, which no walk of the run reaches: 8,001 asks more, 8,807 in all. The plans are tied to nothing else in
the design. This test does not schedule the twelve requirements of the sixth step, so its designs are as they
were before that step. Three walks are timed on each, seven calls each after a first call that works out the
centrality measure. Each figure is the least of the seven, over the three runs:

| The timed call | Open increments named | Five of 40, before | after | And the large one arrived, before | after | And the large one open, before | after |
|---|---|---|---|---|---|---|---|
| from a record tied to nothing, which reaches none | 0 | 0.005 to 0.006 s | 0.012 s | 0.014 s | 0.021 to 0.024 s | 0.014 to 0.015 s | 0.081 to 0.094 s |
| from an item of one of the five, to 5 links | 1 | 0.009 to 0.010 s | 0.014 s | 0.018 s | 0.023 to 0.027 s | 0.018 s | 0.084 to 0.097 s |
| from a release, to 2 links | 0 | 0.170 to 0.198 s | 0.171 to 0.173 s | 0.180 to 0.190 s | 0.181 to 0.207 s | 0.181 to 0.207 s | 0.241 to 0.245 s |

The second and third designs hold the same records and links, so on the first walk, which reaches no record,
the third less the second is the time of the 8,001 asks of the large plan and of nothing else: 0.062, 0.058
and 0.073 s in the three runs, which is 7.8, 7.2 and 9.1 millionths of a second for each ask. Before the
change the two do not differ, since that reading read no plan. On the first design, before and after differ
by the 805 asks of the five plans, which a walk that ends before its depth did not pay before: 0.005 to 0.007
s in the three runs, which is what 805 asks come to at the time for each ask above.

A call on the larger design is slower before the change too, by about 0.009 s on a walk that reaches nothing:
0.005 to 0.006 s at 10,142 records and 0.014 to 0.015 s at 15,143. That is not this reading's, which read
nothing on that walk before the change. It is the redo list's (`reports/propagate/redo.rs`), which on every
call reads every file record of the design and asks for the links out of each, and the large increment adds
2,000 files: 4 to 5 millionths of a second for each file. That is read from the code and fits the figures; it
was not timed apart from the rest of the call. This change does not alter the redo list.

What the tool reads from the store (`reads_do_not_grow.rs`), counted at 1,000 and at 10,000 records. The
walk that file already made reads 519 stored items at both sizes, as it did with the reading of the last
depth: its design holds one open increment, and the walk holds that increment's own record, so either reading
asks the index and nothing more. A second walk was added to the file for this reading (2026-12-17), from a
record that does not reach the increment, so that the increment's plan of four scheduled items is read to its
end. It reaches 19 records and names no increment, and the call reads 185 stored items, the walk's own among
them, at both sizes; the file holds the two counts equal.

The limit of 5 seconds is for the hosting box ([checks.md](../checks.md), section 5). Neither reading has been
timed there.

What was measured for the reading of the last depth when it was built, on 2026-12-16 on the same machine, by
the timing run on the first of those designs as it then was, with the seed alone scheduled for its increment,
so that the run's own call reached 2 records. Nineteen of its open increments are never found, so that reading
read each record at the last depth to the end. Each figure is three runs before the step and three after, the
first call four before:

| The timed call | Records reached | At the last depth | Before | After |
|---|---|---|---|---|
| the run's own call, from a requirement, the first after the design is opened | 2 | 0 | 2.29 to 2.66 s | 2.27 to 2.36 s |
| from a release, to 5 links | 3,616 | 675 | 0.48 to 0.60 s | 0.49 to 0.53 s |
| from a release, to 2 links | 990 | 338 | 0.17 to 0.23 s | 0.17 to 0.21 s |
| from a release, to 3 links | 2,310 | 1,320 | 0.34 to 0.38 s | 0.33 to 0.36 s |

The difference was less than one run differs from the next. What `host` counts `propagate_from` reading on its
design rose from 517 stored items to 519 with that step, the same at 1,000 and at 10,000 records, for the ask
of the index.

**What was weighed and not taken.**

- Asking `touched` of every record of the radius, which was the step's first design. It is exact and rests on
  nothing, and it costs four asks and more for each record of the radius: 14,000 and more for the walk of
  3,616 records above. It stays as what the tests set this reading against.
- Keeping the reading of the last depth and reading however many records are there. The bound would go and the
  dependence would stay: the answer would still rest on the walk's table of links and on what a link's ends
  hold.
- The walk's private set of ids one link past its depth, which would show an open increment's id there with
  no read. An epoch is put there by any link the walk crosses, a DEPENDS_ON or an inference link as much as a
  SCHEDULED_FOR, and those do not touch it. The set stays private to the walk.

Weighed on 2026-12-17 for keeping the ids, and not taken:

- Keeping them in `checks`, in the slot a user of `views` keeps a result in with its view (interface 14). That
  slot is emptied by every commit, so the first call after any write would read every plan again: it would
  save the calls between two writes and nothing else.
- Keeping them in `views` and dropping an increment's ids whenever a commit names a link of its plan. The next
  call would then read the plan whole: 8,001 asks for the plan of 2,000 items after a write that scheduled one
  more, where changing them in place costs that write five.
- Working out what to change from the reading `tools` makes after a write (`touched`, for the reply's
  `increment`). It is not made for every commit: an import and a list too long to hand over are not read by
  it, and a close shows there only as a status. And it names increments, not the ids that came or went. The
  list of changes inside the commit is the one thing every commit has and that names each link.
- Stopping the first read of a plan at the first id found in the radius, as the reading of that morning did.
  What is then held is a part of the plan, and a part cannot be changed in place: the next list of changes may
  name a link into an id the read never came to. "Why this is the proper way", above, has the numbers.

**What it replaced.** Two readings. The later one first: as built on the morning of 2026-12-17, the reading
was made from the increments' side as now, and kept nothing. A function of `reports/increment.rs`, `touching`,
gave the ids that touch an increment one after another in a fixed order, reading as it was asked for the next,
and `increments_reached` took them until one was an id of the radius. An increment the radius reached by a
scheduled item cost one ask, and one it did not reach cost its whole plan, at every call. `touching` and its
type `Touching` are removed. The two tests that held its order, how far it read and what a failed read gave
are replaced by those below; the test that held it equal to `touched`, id for id, is kept and now asks the
kept ids.

Before that, the reading the step built on 2026-12-16, which stood for a day. An open increment whose
own record was in the radius was found with no read, as now. Then, for the open increments still not found,
only the records at the last depth were read: the records reached whose distance was `max_depth`, or the seeds
a record holds when `max_depth` was 0. They were handed to `touched` with no change events. With more than
10,000 of them, which is `graph`'s `LIST_LIMIT`, they were not read: the increments found by their own record
were the answer, and a member `links_not_read` said how many records were at the last depth.

That named what `touched` names over the whole radius for two reasons. The walk's table (`direction.rs`) holds
SCHEDULED_FOR, REALIZES, VERIFIES and SATISFIES, each both ways, and no pruning rule stops the walk at one of
them, so the walk has crossed every link the reading follows from every record nearer than the last depth. And
the store refuses a link to an id no record holds and deletes a record's links with it, so the walk, which
passes over a far end no record holds, passes over none. A test held the first on 240 generated designs whose
every link ended at records. The step's design had weighed reading from the increments' side and not taken it,
as a second reading of what touches an increment that could come to differ from the first. The one table both
readings are driven from is the answer to that.

Failures: a read that fails or is stopped fails the reading, and the handler fails the call with it, as it
does for a failed read of the walk (section 5, "Storage failed"). No part of it can be left out and named as
not computed.

**Its checks.** Designed on 2026-12-16 with the reading, and built with it. The tests of `checks` run on
stand-ins, with no store.

In `reports/increment.rs`, the file's own tests, which see `CHAINS`. Since 2026-12-17 they ask the kept ids
of the stand-in for the kept results, given the table as `kinds` hands it to `views`:

- **Forward equals back, id for id.** On 240 generated designs, for every open increment: the ids kept for it
  are exactly the ids for which `touched`, asked of that one id, names the increment.
  It is asked of every id the design names: each record's id, and each id that is an end of a link and that no
  record holds. The designs draw SCHEDULED_FOR, SATISFIES, REALIZES and VERIFIES between any two ids, with
  links of other types among them, and one end in six is an id no record holds: at the first end of a link, at
  its second and so in the middle of a chain. The test counts the links with such an end and the ids for which
  such a link changes what `touched` names, and fails when either count is small. As run on 2026-12-17: 3,246
  links with such an end, 445 ids for which one changes what is named, and 3,161 ids given in all.
- **Each row is read both ways.** For each row of `CHAINS` and each choice of link type at each step, a design
  made from the row: the id at its start touches the increment by both readings, and with any one link of the
  chain taken away, by neither. It is made from the table, so a row added later is tested with no new test.
- **The kept ids of one plan, beside the rule's name and version** (2026-12-17, in place of the test of the
  order `touching` gave the ids in). On one plan of two scheduled items: the seven ids kept, the rule's name, its
  version, 1, and 9 asks, every one for links in. It is the test that fails when a change to the table, or to
  how `views` reads it, changes what is kept, and its words say to raise the version with such a change.
- **A read that fails** fails the ask for the kept ids as "could not be built", naming the result (2026-12-17,
  in place of the test that a failed read was given in an id's place).
- Kept as it is: whatever `what_moves` gives is read as touching.

In `crates/checks/tests/the_current_increment.rs`: nothing changes. Every case and every count of asks stands,
which is what holds `touched` unchanged.

In `crates/checks/tests/the_increments_a_radius_reaches.rs`, through `increments_reached` alone. Each case
the file held for the reading of the last depth, kept or replaced:

| The case before | Kept or replaced | Why |
|---|---|---|
| a design with no open increment answers nothing and is asked once of the index | kept as it is | the first ask is the same |
| a radius reaches an increment by its record, what is scheduled for it and what delivers that (21 walks) | kept as it is | every answer is the same |
| the radius is counted whole, each record once | kept, less its line that reads `links_not_read` | the member is gone |
| a record at the last depth names an increment whose own record the walk did not reach | kept as it is | the answer is the same; it is no longer a case apart, and stays as one a client meets |
| a file at the last depth that realizes a scheduled function names its increment | kept as it is | the same |
| only the records at the last depth are read, and only while an increment is to be found (asks counted on seven walks) | replaced: the plans of the increments still to find are read, and no record of the radius | what it held is no longer how the reading reads. The same seven walks, counted again (below), and no walk asks for the links out of any record |
| more records at the last depth than the limit are not read, and the answer says so | replaced: a radius of any size is read whole, and costs what a small one costs | the bound is gone. The same four radii made by hand, each of 10,000 records and more: each names every increment a record of it touches, which for the second is one more than the reading of the last depth named, and each costs what it costs without its 10,000 rows: 2 asks, 2, 11 and 1. With the ids kept, later that day: 11, 11, 20 and 1 the first time, and 1 asked again |
| an increment is named with its name cut as the current increment's reading cuts it | kept as it is | the same |
| a read that fails fails the reading | kept, the second failing read now one of the links into an increment | the reading asks for no links out |
| the last depth names exactly the increments the whole radius names (240 generated designs, three sets of seeds, depths 0 to 5: 4,320 walks) | restated: the increments' side names exactly what `touched` names over the whole radius | the same 4,320 walks and the same assertion. The designs are the same and now also hold links with an end no record holds, drawn from numbers of their own, and the test counts the walks on which such a link changes what `touched` names and fails when they are few. The three counts it held stay. As run on 2026-12-17, of the 4,320 walks: 2,809 name an increment, 1,515 name one whose own record is not in the radius, 3,755 leave one unnamed, and on 638 a link with an end no record holds changes what is named. Run on the reading of the last depth, the test fails at its first design, on a walk of four links that names two increments where `touched` names three |

The seven walks counted again, on the file's made-up design, as every ask and those of them for links in. The
third column is the reading of the morning of 2026-12-17, which kept nothing; the fourth is the first call
with the ids kept. Asked again of the same kept results, each of the seven is 1 ask, the index, and 0 for
links in, and answers the same, which the test holds for every counted case of the file:

| The walk | The reading of the last depth | From the increments' side, nothing kept | With the ids kept, the first call | What the first call reads |
|---|---|---|---|---|
| a chain of two links to a scheduled requirement, `epoch:next`'s | 5, of them 4 for links out | 11, of them 10 for links in | 20, of them 19 for links in | both plans, 10 and 9: neither increment's own record is in the radius |
| the same chain cut one link short | 5, 4 | 20, 19 | 20, 19 | both plans |
| a file as the one seed, no link walked | 8, 7 | 19, 18 | 20, 19 | both plans, `epoch:now`'s with the file in it |
| a walk that ends before its depth and holds `epoch:now`'s own record | 1, 0 | 11, 10 | 11, 10 | `epoch:next`'s plan |
| both increments' own records as the seeds | 1, 0 | 1, 0 | 1, 0 | nothing |
| both own records reached at one link | 1, 0 | 1, 0 | 1, 0 | nothing |
| one own record reached, the other increment not | 10, 9 | 11, 10 | 11, 10 | `epoch:next`'s plan |

New in the same file:

- **For any ids, the reading names what `touched` names.** On 240 generated designs, a radius made by hand
  from one id, for every id the design names, and from eight sets of ids drawn at random, ids no record holds
  among them: the increments named are those `touched` names for the same ids. This is forward equals back
  through the door `tools` uses. Since the ids are kept, one set of kept results is held for each design, as
  the program holds one for a view, so every radius of a design after the first is set against ids already
  held. As run on 2026-12-17: 12,553 radii, of which 4,149 name an increment, 409 of them a radius of one id
  that no record holds.
- **The asks are counted for the cases of the cost.** An increment with one scheduled requirement that c
  capabilities satisfy, for c of 0, 1 and 3, beside one with nothing scheduled, which is the shape of the
  timing design's two: a radius that holds the first one's own record is 2 asks, the index and one for the
  empty increment; one that holds the requirement and not the record is 6 + 2c, the plan whole (it was 3
  while the read stopped at the first id found); one that touches neither is 6 + 2c. Five open increments of
  40 scheduled items each and a radius that reaches none: 606 asks with no capability and 1,006 with one for
  each item, the index among them, and the same for a radius of one record and of 10,001. Each is the first
  call; asked again of the same kept results each is the ask of the index.

In `crates/tools`:

- `on_checks/propagate.rs`: the test of the sentence went with the sentence, and so did the reader of it out
  of interface 10 and the assertion that `LIST_LIMIT` is 10,000. The test of the field's shape stays and
  holds that the field's members are exactly `count`, `items` and `records_in_radius`, for a radius of one
  record and of 10,003.
- `tests/propagate_increments.rs`: the worked example of interface 10 is unchanged, its five writes, its seven
  calls and the seven fields, none of which ever held the member removed. Every other case stays, the record
  and the file at the depth a walk was held to among them. New: no reply of the 52 calls of every shape holds
  a member of the field beside the three.
- `tests/shared/added.json` and `tests/added_one_place.rs` do not change: the row names the field and not its
  members.
- `tests/propagate_increments.rs`, with the ids kept (2026-12-17): one design is asked six calls after each of
  27 writes, so its ids are kept from the first call on and changed in place by every write after; a second
  design is given the same writes with no call between them, so its ids are read fresh. Every reply of the
  first is the reply of the second, whole, after each write. The writes schedule items and take them out of a
  plan, make and delete what satisfies, realizes and verifies them, close an increment, change its plan while
  it is closed and open it again, delete a scheduled item with its links and delete an increment; some change
  nothing of a plan. As run: 144 replies that hold the field, 17 writes after which some call's field changed,
  16 different fields; and the design asked all along built an increment's ids three times, once for each of
  its two increments and once more for the one that closed and opened again.

In `crates/host`: what `propagate_from` reads from the store is counted again (`reads_do_not_grow.rs`), with
one walk added that does not reach the open increment and so reads its plan, held to the same count at 1,000
and at 10,000 records. And the timing run has its second test (`tool_timing.rs`), as "What it costs in time,
with the ids kept" says. With the ids kept (2026-12-17), `reads_do_not_grow.rs` makes three calls more after
that walk, each held to one count at both sizes and to the bound on what a call reads outside its handler: a
write that names nothing of a plan, the same walk again, and one item scheduled for the increment. And the
second timing test times the first ask about a plan alone, the walks with every plan kept, and a write that
schedules 200 items at once. Later that day a fourth call was added, the same walk after the item was
scheduled, held to read what the walk before the write read; and the timing test holds the walks after its
scheduling writes to the tool's limit ("The walk after a write that leaves the network as it was", above). In
`crates/tools`, `propagate_increments.rs` has one test more for the network and the measure kept, named there.

In `crates/views`: the result itself, built and changed in place, on stand-ins and through real commits
([detailed design 4](04-views.md), section 8).

In the shared `graph`: after each commit of the generated write sequences, every link ends at records and is found
from both its ends ([detailed design 3](03-graph.md), section 8).

### What is next in the current increment

Built on 2026-12-16, with the sixth step of the increment "increments have teeth". A fourth reading beside the three
above, asked by `what_next`'s handler beside the bands, for the field `current_increment` of its reply
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`what_next`: the reply field
`current_increment`"). Like them it is no report and no check: it runs no check, takes no kept results, and writes
nothing. reflow2 0.105.0 has none of it.

`what_next`'s own function, its arguments and `WhatNext` are as they were. The bands are reflow2's reply; the
comparison on real designs asks that function and sets its answer beside reflow2's whole (`tools/compare-next.py`);
and a field put into `WhatNext` would be written out with reflow2's reply.

**What the inputs hold**, read from the code on 2026-12-16 before this was built, since the reading is made from
them.

- `what_next` (`reports/what_next.rs`) reads every Decision and every Requirement, and the links of the open and the
  accepted decisions. It answers `WhatNext`, nine fields declared in reflow2's order, of which `limit` cuts `ranked`
  and `shaping`. Nothing in it reads an increment: a SCHEDULED_FOR link is read only to add two points to a
  decision's score.
- `current` (`reports/increment.rs`) finds the open increments by one ask of the index and whether each was
  withdrawn, takes what was said when it is among them, and otherwise goes down the line asking `any_unfinished` of
  each increment, which stops at an increment's first unfinished item. It answers which increment is current, and
  nothing of what it read of it.
- `unfinished_items` (`reports/arrival.rs`) reads one increment's plan whole, each item by `scheduled_item`, and
  answers the unfinished items, each as its type, its id and its claim's modality, with how many are delivered and
  how many were withdrawn, a question by its status or any item by an accepted decision, and which requirements are
  marked `dropped`. An item of the plan as it stands is still pointed at the increment, so of `arrival_delta`'s
  outcomes only three can arise: delivered, discontinued for what was withdrawn or dropped, and outstanding.
- A test of `reports/increment.rs` holds that `any_unfinished` answers what the whole list says: true exactly when
  `unfinished_items` lists an item.
- Delivery has a case for three of the five types a schedule link may leave from (`item_is_delivered`): a
  Requirement, a Capability and a Question. A Verification and a Decision are read as not delivered, whatever their
  status.
- The needs among a set of items are read in `kinds`, by the function the critical path of `plan_epoch`'s reply is
  made from (`epoch/plan.rs`, `needs_among`): each item's DEPENDS_ON links out that end at another item of the set.
  The same file finds a circle among them and names it from its least id.
- The order `plan_epoch` was given the steps in is stored nowhere: a schedule link holds its modality and, when
  given, when it was recorded.
- `live_plan` looks each scheduled item up by its id, to learn its type and to pass over a link from an id no record
  holds, and hands the record on to nobody. A name is therefore a read of its own.

**The reading.** One function, in `reports/increment.rs` beside `current`:

```text
checks::reports::increment::next_in_current(view: &dyn Reader, held: Option<&str>, show: usize) -> Result<Option<NextInCurrent>, ChecksError>
```

`held` is the increment the session holds for this design, if it holds one; a read sends none of its own. `show` is
how many unfinished items are named, the handler's `limit`. It answers nothing on a design with no open increment
when the session holds nothing. When the session holds an id, which on such a design is no longer an open increment,
it answers there too: `NextInCurrent` then holds the `Current` with no increment open, none current, and what the id
reads now (`held_not_open`), and nothing scheduled, so that the read can say what a write says there. Otherwise
`NextInCurrent` holds the `Current` that `current` answers for the same view and the same held id, and, when an
increment is current, what is scheduled for it (`Scheduled`): how many items are delivered, how many were
withdrawn and how many are unfinished; the first `show` unfinished items in the order of their needs (`NextItem`),
each with its id, its type, what it is called as it is shown, when it holds that, and whether it was cut; and the
circle, when the needs run in one.

1. **Which increment is current is worked out in one place, which `current` shares.** `current` and this reading go
   through one private function (`decided`) for everything that decides it: the open increments, what was said and
   whether it is still open, and the line. They differ in one thing, which each hands in: how an increment of the
   line is asked for its unfinished work. `current` asks `any_unfinished`, which stops at the first unfinished item,
   since a write needs only whether there is one. This reading asks `unfinished_items`, whole, and the function
   hands back what it answered for the increment that turns out current. So there is no second reading of "current",
   and a test holds, on 300 designs made from numbers and every id a session may hold on each, that the two
   functions answer the same `Current`.
2. **No increment's work is read twice.** An increment before the current one in the line holds nothing unfinished,
   so either function reads it whole. The current one is read whole, once, and that reading is the counts and the
   list. When the session's increment is current the line is not read, and `unfinished_items` is asked of that
   increment once. Asking `current` and then `unfinished_items` would read the current increment's items up to its
   first unfinished one a second time.
3. **The counts** are that reading's: `delivered` and `withdrawn` as it counts them, and the unfinished as it lists
   them. A test holds, on designs made from numbers, that the unfinished items are exactly the ones `arrival_delta`
   reads `outstanding` for the same increment, and that the three counts are its delivered, its discontinued and its
   outstanding.
4. **The order is asked of `kinds`**, handed the ids of the unfinished items (`kinds::epoch::plan::order_of_needs`):
   handed, since 2026-12-26, where the DEPENDS_ON links of each run, too:
   the ids in the order their needs give, each placed once every item it needs among them is placed, the least id
   first among those free; and, when no item is free, the rest in order of id, with one circle among them
   ([interface 13](../interfaces/13-what-a-kind-offers.md), section 2). `kinds` reads the needs by the function the
   critical path reads them by, so a need is read in one place. Only the unfinished items are handed over: a need of
   a delivered item is met, and its links are not asked.
5. **The names** are read last, for the first `show` items of the order and no other: the record's `name`, or a
   Question's `question`, cut by the one function that cuts an increment's name. Those are the two properties the
   schema names the five schedulable types by: `name` is required of a Requirement, a Capability, a Verification and
   a Decision, and `question` of a Question, which has no `name`. The store refuses an ordinary write of such a
   record without it and refuses its being unset; an import that keeps what the schema faults can bring one without
   it, and a blank value is not refused. A record that holds neither, or holds it blank, is given no name
   (`NextItem`'s `name` is then nothing), and the handler leaves the member out: an item is never named by an empty
   string. `checks` has a function that answers what a record is called for a finding's words, its `name` or else
   its id (`gaps::common::name_of`); it is not used here, since it does not know a Question's `question` and would
   give every Question its id, which the item already holds as `item_id`.

**What it reads.** With k open increments, and u unfinished items in the current one:

| When | What is read |
|---|---|
| Always | one ask of the index: the DesignEpoch records whose `status` reads `planned`; and for each one narrow ask for the OBSOLETES links into it (2026-12-24) |
| k is 0, and the session holds nothing | nothing more. The reply holds no field: one ask that finds nothing is the whole cost on a design with no open increment |
| k is 0, and the session holds an id | one record by that id, the row below, and nothing more: the reading answers what it reads now, for the field's `no_longer` |
| The session holds an id that is not among the k | one record by that id, as `current` reads it, to say what it reads now. The answer is handed on in `Current`, and the handler says it in `no_longer`, as a write does |
| The session's increment is among the k | no line. That increment's plan, as two rows below |
| Otherwise, with k above 1 | the line, as after a write: the time each of the k was made, and one ask for the PRECEDES links out of each epoch a chain of them reaches |
| For each increment in the line, up to and including the current one | one ask for the schedule links into it; one lookup of each scheduled item by its id; the reading of delivery for each item; and, for each item not delivered, one ask for its SCHEDULED_FOR links out |
| For the current increment | one ask for the DEPENDS_ON links out of each of its u unfinished items; and one record for each item shown, at most `show` |

It is what the reading after a write reads on the same design (above), with the current increment read whole where a
write stops at its first unfinished item, the last row more, and nothing of what a write touched. So it grows with
the open increments and with what is scheduled for those up to the current one, and not with the size of the design.
Of `show` it follows only the names. A test holds the asks kind by kind on a design of three open increments, and
that showing two items reads two records more and nothing else.

**What it costs**, measured on 2026-12-17 on the test machine, before the step on a copy of the commit it started
from and after it.

What it reads: `host` counts what `what_next` reads on a design of 1,000 records and on one of 10,000, and holds it
as a report that reads the whole design, at most eleven times as much on the larger (`reads_do_not_grow.rs`). When
`what_next` is asked there the design holds an increment planned with four steps. The reading adds 59 stored items,
the same number at both sizes:

| `what_next` reads | At 1,000 records | At 10,000 records |
|---|---:|---:|
| before the step | 1,022 | 10,022 |
| after it | 1,081 | 10,081 |

What it costs in time: the timing run (`crates/host/tests/tool_timing.rs`), a release build, on the made-up design
of the everyday size, 9,636 records and 84,261 links. For this step the design's first open increment was given
twelve requirements no capability satisfies, six of them each needing the one before, beside the one item it held,
so that the reading does all of its work: 13 items scheduled, none delivered, 4 named and 9 counted as not shown.
The design is the same before and after. Three runs each:

| `what_next` | The reply | Run 1 | Run 2 | Run 3 |
|---|---|---:|---:|---:|
| before the step | 2,462 bytes, no `current_increment` | 0.016 s | 0.016 s | 0.016 s |
| after it | 2,961 bytes, with the field | 0.018 s | 0.018 s | 0.017 s |

So the reading costs about two thousandths of a second there. `what_next` has no time limit of its own
([checks.md](../checks.md), section 5). The two timed writes, which read the current increment after their commit,
took 0.003 to 0.030 s in the six runs, before and after alike.

**What was weighed and not taken.** Putting the list into `WhatNext`: it would be written out with reflow2's reply,
and the comparison on real designs would see it. Ordering every scheduled item and then leaving out the delivered
ones: one ask more for each delivered item, and an order made of needs that are already met. Reading the needs in
`checks`: a second reading of what a need is, beside the one the critical path is made from. A limit on how many
scheduled items are read: a write has none on the same reading, and the counts would then be of a part.

Failures: a read that fails or is stopped fails the reading, and the handler fails the call with it (section 5,
"Storage failed"). No part of it can be left out and named as not computed.

**Its checks.** On stand-ins, with no store, beside the three readings' own
(`crates/checks/tests/what_is_next_in_the_increment.rs`, 18 tests): a design with no open increment costs the one
ask and answers nothing for a session that holds nothing, and answers what a held id reads now, arrived, closed or
gone, for one that holds one; open increments with none current; the increment worked out and the increment said,
each with its counts; an increment that was said and is closed, has arrived or is gone; each of the five types,
delivered and not, and a withdrawn question counted apart; a link from an id no record holds passed over; the order
on a chain, on two chains that meet, with a need of a delivered or a withdrawn item, with a need of a record outside
the increment, and with no need at all; a circle, and an item that waits on one; `show` 0, below and above the
number unfinished, with the counts whole in each; a name cut, a Question named by its `question`, an empty name
passed over for the question beside it, and a record with no name or a blank one given none; what is read, kind by
kind; that a read that fails fails the reading; and the two agreements on designs made from numbers, with `current`
and with `arrival_delta`. The order itself is also tested in `kinds`, on a design the tools' units wrote
(`epoch/plan.rs`).

### A function no module delivers

Built on 2026-12-18, with step 7 of the increment "a change leaves something owed", for the owner's choice of
2026-12-16 on new functionality. One reading, asked two ways: by the gap check `unallocated_capabilities` in a run,
of every function of the design, and by `tools` after a write's commit, of the few functions the write made or took
a module from, for the field `with_no_module` of a write's reply
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the reply field
`with_no_module`"). reflow2 0.105.0 has the check and not the second ask. Nothing the check answers changes with
this step.

**What the inputs hold**, read from the code on 2026-12-18 before this was built.

- **The check** is the unit `gaps/unallocated_capabilities.rs`, drawn from reflow2's
  `detect_unallocated_capabilities`. It answers nothing on a design that holds no Component record and no Flow
  record, by the counts of the shared population, which count every record of each type. Otherwise it reads every
  Capability that is not withdrawn and raises `unallocated_capability` for each that has no ALLOCATED_TO link and no
  PART_OF_FLOW link out of it, whatever each would end at. It reads no deferral and no status. Its finding is about
  the one function, so the finding's id is made from that function's id alone.
- **Withdrawn** and **an acknowledgement** are read as for a function built with no requirement (above).
- **A module that was withdrawn** delivers nothing, since 2026-12-24 (above, "Every other type"): the check and the
  field read it so by the one function, and the field names the module.
- **A function is made with no module** by `add_capability` with no `allocated_to`, `create_node`, `create_nodes`
  and `import_graph`; `add_capability` with `allocated_to`, and a link drawn in the same write, give it one.
- **A function loses its module** when its last ALLOCATED_TO or PART_OF_FLOW link is deleted: by `delete_edge`, and
  by `delete_node` of the component or the flow, whose links are deleted with it and are entries of the list before
  the record's. `add_capability` with `replaces` moves SATISFIES links only, so it takes no module from the function
  it replaces; `add_component` with `replaces` moves each ALLOCATED_TO link into the replaced component to the new
  one (`inherited_links` in `kinds`' `common/near_match.rs`), so the functions it moves are read and found with a
  module.
- **A record's links.** A link is drawn only between records that are there, and a record deleted takes its links
  with it ([interface 3](../interfaces/03-read-view-and-write-batch.md)). So a function the write created holds only
  the links the list shows the write drew.

**What is built.** The check's reading is said once, in the check's unit, and both ask it:
`provided_by_no_part`, at most two narrow asks of a function's own links, each stopped at the first;
`asks_on`, the check's condition for asking at all, from the counts; `holds_a_part`, the same condition read
without a count, the first record of each of the two types; and `finding_for`, the finding's id for one function.
The check asks the first two, as it did before in its own lines. The second ask is
`reports::functions::with_no_module`, beside `built_with_no_requirement` (interface 10, choice 90, which planned
it there). Handed the view after the commit and the entries of the write's list of changes, it answers the ids of
the functions to name, in order of id, or none.

- **Which functions** come from the entries: a Capability created; the `from` end of an ALLOCATED_TO or PART_OF_FLOW
  link deleted; and, since 2026-12-24, the `from` end of each such link into a component or a flow that the write
  withdrew, by an OBSOLETES link drawn to it or by the `status` of the decision one leaves. The entries also say
  whether the write drew such a link from a function, drew an OBSOLETES link to one, or made a component or a flow.
- **A function the write made** is answered from the entries: provided by a part when the write drew such a link
  from it to one that stands, which is one narrow ask a part, and withdrawn only if the write drew an OBSOLETES link
  to it, when the withdrawal is read as `views` defines it. Its acknowledgement is read: one record by its id.
- **A function that lost a link** is read: whether a Capability record is there under its id, `provided_by_no_part`,
  what withdraws it, and its acknowledgement.
- **Whether the design holds a module** is asked once, after the first function that would be named, with
  `holds_a_part`, and not at all when the write made a component or a flow. When it holds neither, none is named.

So the field names a function exactly when the check, run on the same commit, raises its finding open: the same
functions say it, the check's condition included. An open deferral does not set a function aside, as it does not
in the check. A write that takes back what set a function aside, a withdrawal or an acknowledgement, does not name
it (interface 10, choice 99).

**What it reads.** Nothing is scanned (interface 7, rule 10): for each function the write made, one record by its
id, and nothing more unless the write drew an OBSOLETES link to it; for each that lost a link, one record, at most
two narrow asks of its links, the links that withdraw it and one record; and at most two records once, for whether
the design holds a module. Measured on 2026-12-18 at the store, on a design in a store on disk: 2 stored items for a
write that made one function with no module, and 2 for one that made seven, since an acknowledgement that is not
there costs nothing.

Its tests: the unit tests of `tools::with_no_module` and `crates/tools/tests/a_function_with_no_module.rs`
([detailed design 11](11-tools.md), "An addition on every write"), which set the field beside what `detect_gaps`
lists after every write; the check's own tests are as they were.

### A cause nobody has looked for

Built on 2026-12-28, on the owner's word. `reports/causes_not_looked_for.rs` reads every finding once and answers with those
whose `root_cause` says that nobody looked ([detailed design 6](06-kinds.md), "Whether the cause of a defect was looked
for"), in order of id. Left out is one that has ended, or that an accepted decision has withdrawn, itself or by its subject.
One a change has answered stays: a repair does not say why the thing broke. It is asked by `loop_status`' handler alone, for
its field `causes_not_looked_for` ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11). Stopped
by the call's time it answers nothing, since a part of the answer would read as the whole. Like the others it is no check
and writes nothing, and reflow2 0.105.0 has none of it. Its tests: `crates/checks/tests/a_cause_not_looked_for_is_owed.rs`.

### A part and the design it has of its own

Built on 2026-12-28. `reports/not_tied.rs` answers with the designs a pin says are a part of this one, where this design has
parts, no part holds the pin, and no person said that no part is it: a `CONTAINS` link from a part to the pin is what says so, as
the page that draws a hub reads it. It is asked by `loop_status` and `open_questions` for the field `stands_to_others`
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11). It reads the pins by their index, the first
part there is, and the links into each pin of a part. Like the others it is no check and writes nothing, and reflow2 0.105.0 has
none of it. Its tests: `crates/checks/tests/a_part_and_its_own_design.rs`.

### What may belong to a design below

Built on 2026-12-28, for the owner's accepted requirement that what belongs wholly to one design below is put to a person as a
candidate to move down. `reports/lives_lower.rs` answers with the requirements two signs point at, and with what one write made
that the first of them points at ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11,
`may_belong_lower`).

- **A sign is not a proof, so nothing is concluded from one.** Of the 11 requirements the name pointed at in a real hub, read
  by hand on 2026-12-28, about a third belonged lower. So it is a question the agent reads through and puts to a person, it
  leaves `clean` alone, and "it stays here" ends it.
- **The second sign is what the design itself says**: every function that satisfies the requirement is allocated to the part that
  holds that design's pin, or inside it. It points at nothing while no part holds a pin (`not_tied` asks for those).
- **Any tier.** It reads this design's own pins and records, so it is the same on a hub and on a part of a part.
- **At a write** the pins are read, by their index, only when the write made one of the three types, and the first sign alone is
  read: nothing satisfies what was just made.

Like the others it is no check and writes nothing, and reflow2 0.105.0 has none of it. Its tests:
`crates/checks/tests/what_may_belong_to_a_design_below.rs`.

### What is shown of a design to somebody who does not run it

Built on 2026-12-28. `reports/drawn.rs` answers with what a page shows of one design ([interface
10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`graph_report`: the argument `page`"), as plain data and
with no word of its own: what the design's project calls it and says it is about; its parts, each in the first part that holds it, a circle of parts cut where
it closes; the pins a part holds, which say that it is told in a design of its own; and the decisions, the requirements and the
rules that stand, with the day a person accepted each. What an accepted decision has withdrawn is nowhere, by the one reading
every report uses. Who may see which of it is not known here: `tools` takes out what the person holds back. Its tests:
`crates/checks/tests/what_is_drawn.rs`.

### What is open now

Built on 2026-12-28, on the owner's word. `reports/open_now.rs` puts together, for `loop_status`' field `open_now`
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11), what a person who runs or mends the thing a
design describes asks first. Each part is a reading that stands elsewhere, called and not written again, so the two cannot
differ: the current increment (`increment.rs`), an increment with nothing left (`step.rs`), a cause nobody looked for
(`causes_not_looked_for.rs`), a defect that reads open and whether a change may have fixed it
(`gaps/defect_overtaken_by_change.rs`, whose loop became `open_defects`), an open question (`questions.rs`), and a decision
someone was asked to settle (`loop_status.rs`, whose loop became `assigned_decisions`). Its own is when a piece of open work
last moved: for an increment the newest change that named something scheduled for it, or something that delivers it, as
`changes_since_it_moved` counts them; for a broken thing the day it was recorded or its record changed.

**It answers days and not ages.** The answer is kept while a design is closed (detailed design 9), so an age would grow
wrong in it. `LastMoved::before` is asked with a day when the reply is made. It writes nothing, and stopped by its time it
answers nothing. Its tests: `crates/checks/tests/what_is_open_now.rs`.

### When a step of an increment reads done

Built on 2026-12-28. `reports/step.rs` holds what a scheduled check and a scheduled decision need to read delivered, and
`reports/arrival.rs` asks it in `item_is_delivered`, the one function every report of delivery asks, so `arrival_delta`,
the open increments, `what_next` and `close_increment` say the same ([interface
10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`add_change_event`: the argument `finishes`").

- **A check** reads done when it passes, **a decision that is no idea** when it is accepted, and one turned down or replaced
  is owed nothing. That much is the owner's word of 2026-12-17.
- **An idea** reads done by what it became: every requirement and function it EVOLVES_INTO that is scheduled for the same
  moment is delivered, and there is at least one. It is accepted before anything of it is built. What it became is asked
  only for a Requirement or a Capability, whose own reading asks no idea, so the reading ends.

Three readings beside it are asked by `tools` alone. `steps_read` says of each step named, for every open increment it is
scheduled for, what is missing. `steps_not_named` goes from the records a change CHANGED along the same chains that say
which increment a write touches (`increment.rs`, `scheduled_near`), and answers the steps on the way that do not read done
and were not named. `nothing_left` answers which of the increments given are open and have every step done. None is a check,
none writes, and reflow2 0.105.0 has none of them. Their tests: `crates/checks/tests/a_step_reads_done.rs`, and through the
program `crates/host/tests/a_finished_step_reads_done.rs`.

Rejected: *a status "finished" on the step*, which would be a second source of truth beside the evidence and a new version
of the schema; *closing the increment when its last step is done*, since closing is the owner's; *reading it from git*,
which a design of a wall has not.

### What is accepted and scheduled for nothing

Built on 2026-12-17, with the seventh step of the increment "increments have teeth". A fifth reading beside the four
above, for two things a client sees ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section
11): the member `accepted_unscheduled` of a write's `increment`, asked by `tools` after a write's commit, and the
field `accepted_unscheduled` of `loop_status`'s and `graph_report`'s replies, asked by their handlers. Like the
others it is no report and no check: it runs no check and writes nothing. reflow2 0.105.0 has none of it. It is a
module of its own, `reports/unscheduled.rs`.

`loop_status`'s own function, `LoopStatus`, `open_increments` and `graph_report`'s function are as they were. They
are reflow2's replies; the comparisons on real designs ask those functions and set their answers beside reflow2's
whole (`tools/compare-loop.py`, `tools/compare-graph.py`); and a count put into `OpenIncrements` would be written
out with reflow2's reply.

**What the inputs hold**, read from the code on 2026-12-17 before this was designed, since the reading is made from
them.

- **What accepts.** A Requirement's `status` is one of `proposed`, `accepted`, `deferred`, `dropped` and `met`; a
  Decision's is one of `proposed`, `accepted`, `deferred`, `contested`, `superseded` and `rejected`. Both are
  indexed. Six served tools can leave one at `accepted`: `set_requirement_status` and `add_requirement`
  (`kinds::requirement`), `set_decision_status` and `add_decision` (`kinds::decision`), and `create_node` and
  `create_nodes`, gated by the owner's word (`kinds`' `owners_word.rs`). `replace_text` refuses an edit that would
  settle, `receive_from_design` lands a record at `proposed`, and `answer_question` moves no requirement and no
  decision.
- **What an idea is.** The brainstorm skill records an idea as a Decision with `kind` `exploratory`. `kind` is
  `exploratory`, `choice` or not set, it is indexed, and no status move reads or changes it: an accepted idea is
  still a Decision whose `kind` reads `exploratory`. What an idea became is drawn EVOLVES_INTO from it.
- **What may be scheduled.** SCHEDULED_FOR runs from a Requirement, Capability, Question, Verification or Decision
  to a DesignEpoch or a Release, with `modality` `expected` or `required`. `schedule_for` (`kinds`'
  `typed_links/schedule.rs`) writes it to any such moment, open or not, and adding a link is never refused for the
  plan's sake; only changing or removing one asks for the plan on record.
- **What reads delivered.** `item_is_delivered` (`reports/arrival.rs`): a Requirement by `requirement_is_delivered`
  (`gaps/delivery.rs`), which needs a capability that satisfies it, realized and checked, or requirements it was
  split into, all delivered; a Capability checked and realized, or delivered by a model; a Question answered. A
  Verification and a Decision never read delivered. This reading asks delivery through that one function and nowhere
  else, for a requirement and for an idea alike, so a change to what reads delivered is made there and reaches this
  reading with no change here. The function is opened to the rest of the crate for it, and its body is as it was.
- **What the open-increments reading holds.** `open_increments` (`reports/loop_status/open_increments.rs`) answers
  reflow2's `OpenIncrements`: the counts (`open`, `done_but_not_closed`, `overtaken`, `empty`, `no_signal`,
  `never_moved`, `deferred`, and three about recorded changes), the oldest ten in full, and `full_list`, which
  points at `graph_report` with `include_open_increments`. Every member is reflow2's. `loop_status` adds a line to
  `next` for open increments and does not count them against `clean`.
- **What leaves a requirement alone.** The check for requirements nothing satisfies
  (`gaps/unsatisfied_requirements.rs`) passes over one that an accepted ruling parks (`is_parked`), that a step of
  reasoning concludes (`is_concluded`), or that is a statement of a line of reasoning (`is_a_statement`), and reads
  only records no accepted decision has withdrawn.
- **What an idea's heir having landed reads.** The check for an idea overtaken by what it became
  (`gaps/decision_overtaken_by_promotion.rs`, `promotion_has_landed`): the record has arrived on its own type's
  terms, or it is a requirement that reads `accepted`.

**Held.** A record is held when a SCHEDULED_FOR link leaves it to a moment still to come: a DesignEpoch whose
`status` reads `planned` or `deferred`, or a Release whose `status` reads `planned`. One narrow ask gives the
record's schedule links. A moment among the open increments the caller has in hand reads `planned` with no read; any
other is read once, by its id.

**One record.** Asked of a record that reads `accepted`, in this order, stopping at the first that answers. The
order puts the cheapest asks first, and the ones a newly accepted record most often stops at.

| Step | A Requirement | An idea (a Decision whose `kind` reads `exploratory`) |
|---|---|---|
| 1 | it is held: not listed | it is held: not listed |
| 2 | a capability that SATISFIES it is held, and no accepted decision has withdrawn the capability: not listed. One ask for the links into it, one for each capability's schedule links, and one more for a capability that is held, to say whether it is withdrawn | a record it became (EVOLVES_INTO) is held, or has landed by `promotion_has_landed`, and is not withdrawn: not listed. One ask for the links out of it; for each heir its type and record, one ask for its schedule links, the reading of whether it has landed, and one more for an heir that answers, to say whether it is withdrawn |
| 3 | a requirement it was split into (DECOMPOSES) is held, or carried by steps 2 and 3 in turn, and is not withdrawn: not listed. One ask for the links into it; each requirement is looked at once, to the depth delivery reads a split to (`SPLIT_DEPTH`, the one number, in `gaps/delivery.rs`) | |
| 4 | it reads delivered, by `item_is_delivered`: not listed. Asked only when step 2 found a capability or step 3 a requirement, since delivery is read from those two | it reads delivered, by `item_is_delivered`: not listed. No Decision reads delivered today, and the ask reads nothing |
| 5 | it is left alone: a statement (from the record in hand), parked (one ask), concluded (one ask): not listed | it is parked (one ask): not listed |
| 6 | an accepted decision has withdrawn it: not listed | the same |
| | otherwise it is listed | otherwise it is listed |

A record of another type, a Requirement at another status, and a Decision whose `kind` is not `exploratory`, are
never listed. Each of the existing readings it uses is used as it stands: `item_is_delivered`,
`decomposed_children`, `is_parked`, `is_concluded`, `is_a_statement` and `promotion_has_landed`, the first and the
last opened to the rest of the crate. A name is shown by the function that shows an increment's item
(`name_as_shown`, in `reports/increment.rs`, which `next_in_current` uses too). No second reading of any of them is
made.

**Withdrawn: one function, asked two ways.** Whether an accepted decision has withdrawn a record is one definition,
`kinds`', and one function over it, `views::Withdrawn::is_withdrawn_in`, which reads the links of the withdrawing
type into one record (`checks` makes that reading itself since 2026-12-26, by the same rule: "What is read for a
rule of another module", below). The set `views` keeps is that function's answers, built by a scan the first time it
is asked for and moved forward at each commit by asking the function of each record the commit may have changed
([detailed design 4](04-views.md), section 3). The reports ask the kept set (`Kept::is_withdrawn`), as every reading
of `loop_status` does. After a write nothing may be scanned ([interface 7](../interfaces/07-a-tool.md), rule 10), so
for the few records a write accepted `checks` takes the definition from `kinds`
(`kinds::common::definitions::view_definitions`) and asks the function itself, one record at a time. The two differ
in what they are handed, a kept result or a reader, and that is the whole of the difference: no second function says
what withdrawn means. Inside the module one private type (`Withdrawal`) holds which of the two is asked, so the
reading itself is written once.

**A withdrawn carrier carries nothing.** A capability that satisfies a requirement, a requirement another was split
into, and a record an idea became, each answer for the record only while no accepted decision has withdrawn them,
and a requirement only while it is not marked `dropped` (2026-12-23). It is asked only of one that would otherwise
answer, so a record nothing carries costs nothing more for it. A test holds it for a capability, for a split and for
an heir.

**The two asks.**

- `unscheduled_among`, for a write. It is handed the view after the commit, the records the write left newly
  settled, each by type and id, and the open increments already read. With no record or no open increment it reads
  nothing. It reads each record, passes over one that does not read `accepted` or is a Decision that is not an idea,
  asks the steps above of the rest, and answers those that are listed, in order of id, each with its type and its
  name as cut. `tools` finds the records in the list of changes, every Requirement and Decision the commit made or
  whose `status` it changed, less those the same commit scheduled for an open increment, and cuts the answer to ten;
  `checks` reads the list of changes nowhere. So a record made or moved that does not read `accepted` costs its one
  read here.
- `accepted_unscheduled`, for the reports. It is handed the view, the kept results, how many to show and the call's
  time. It asks the index three times: for the open increments, and answers nothing when there is none; for the
  Requirements whose `status` reads `accepted`; and for the Decisions whose `kind` reads `exploratory`, of which it
  passes over those that do not read `accepted`. It asks the steps above of each in order of id, and answers the
  whole count and the first `show`. It looks at the call's time before each record, as a run looks between checks,
  and when the time is used it answers that it was not computed, with a count of none: a count of a part would read
  as the whole. The handler asks only on a design with an open increment, which it knows from the count reflow2's
  reading already made: on a design with none this reading is not asked and reads nothing.

**What it reads.** For a requirement nothing carries yet: the record, and six narrow asks (its schedule links; the
links into it that satisfy it, split it, conclude it and withdraw it; its GOVERNED_BY links). For an idea that has
become nothing yet: the record, and four (its schedule links, its EVOLVES_INTO links, its GOVERNED_BY links, the
links that withdraw it). That is seven asks and five, and a test counts them kind by kind. More only for what
carries the record: one ask for each capability or requirement that does, one more for one that is held, one record
for each moment not already in hand, and the readings of delivery and of landing as they stand. A record that is
scheduled for an open increment in hand costs two: the record and its schedule links. On a report the withdrawn set
is read from `views` and costs no ask of the store once it is built. So after a write the reading grows with what
the write accepted and with what carries it, and on a report with the accepted requirements and the ideas of the
design. It never reads a record of any other kind, and no other reading of `loop_status` is made slower by it.

**What it costs in time**, measured on 2026-12-17 on the test machine with a release build, by the timing run
(`crates/host/tests/tool_timing.rs`), on the made-up design of the everyday size, 9,636 records and 84,261 links.
For this step the design was given 100 accepted requirements and 25 accepted ideas that nothing carries, and one
requirement that is satisfied and waits to be accepted. With what it held already, 143 records are accepted and
scheduled for nothing. The design is the same before and after. Four runs each, two before and two after, and the
same again:

| The timed call | The reply before | The reply after | Before | After |
|---|---|---|---|---|
| `loop_status`, the first after the design is opened | 30,801 bytes | 32,261 bytes, with the field | 1.74 to 1.97 s | 1.88 to 1.93 s |
| `loop_status`, asked again | 30,801 bytes | 32,261 bytes | 0.106 to 0.118 s | 0.116 to 0.136 s |
| `graph_report` | 62,507 bytes | 63,967 bytes, with the field | 0.60 to 0.67 s | 0.65 to 0.68 s |
| `set_requirement_status`, a requirement accepted with no increment named | 1,602 bytes | 2,753 bytes, with the ask | 0.013 to 0.015 s | 0.015 to 0.017 s |

The first `loop_status` runs the gap checks, and its two sides differ by less than one run differs from the next:
1.88 s and 1.91 s on the average of four. Asked again, with the checks' results kept, the reading of 143 records
costs about 0.015 s. `graph_report` costs about 0.02 s more, and the accepting write 0.002 s. The two sides were run
in turn because a first series, three before and then three after, was crossed by another job on the machine:
`propagate_from` and `detect_gaps`, which this step does not touch, moved in it as far as `loop_status` did, so that
series says nothing of the step.

**Failures.** After a write, a read that fails is said in the field's `not_read`, as any failure of that stage is:
the write stands. On a report, a read that fails fails the call in the storage failure's words, as a failed read of
the open increments does. Time used up is not a failure: it is `not_computed`.

**Its checks.** On stand-ins, with no store (`crates/checks/tests/accepted_and_scheduled_for_nothing.rs`, ten tests
over one design that holds a record for each line of the reading, 37 records looked at and 11 listed): each line,
for a requirement and for an idea, listed and not, read for the whole design; the same records read one by one as a
write names them, to the same answer; a moment of each status, for an epoch and for a release; a capability that
carries, one that is scheduled for nothing and one that is withdrawn; a requirement split one deep and two deep, and
one split into a withdrawn requirement; an idea whose heir is scheduled, is an accepted requirement, is a proposed
one and is withdrawn; a decision that is a choice, and decisions with no kind; the count whole and the list cut at
`show`, in order of id; a name cut and a name left out; a design with no open increment, asked nothing after one ask
of the index; what a write reads, kind by kind, for a bare requirement, a bare idea, a scheduled record and a record
that is not accepted; that the whole design is found by four asks of the index with no type read through; time
used, which counts nothing; and a read that fails, which fails the reading.

**What is read for a rule of another module** (2026-12-26). `checks` is tested alone, with nothing of `kinds` or
`views` reading a design below it, so where a rule is theirs `checks` reads the records and the links, in
`reads.rs`, and hands them to a function of theirs that reads nothing:

| What is read | What it is handed to |
|---|---|
| the Resource an id names, when the id may be a reference | `typed_links::may_stand_for_another`, `typed_links::stands_for` |
| the pins of other designs, by the index | `common::pin::Pin::read` |
| the claims of a moment, and the type each item is held under | `typed_links::schedule::modality_of_claim` |
| a record's snapshots, and the epoch each is pinned to | `common::keep_prior::keeps_earlier_content`, `oldest_first` |
| the DEPENDS_ON links of each item | `epoch::plan::order_of_needs` |
| the Projects that stand | `typed_links::spine::ladder_of` |
| the functions, files and checks linked to a component, those that stand | `artifact::ComponentBuild::of` |
| the withdrawing links into a record, and the record each leaves | `views::Withdrawn::withdraws` |

`kinds` makes the same readings for its own tools. `reads/held_to_kinds.rs` asks both of 300 made-up designs and
holds the answers alike, and holds `checks` to no more asks than `kinds` makes. That test names the real modules on
purpose and is not among those that run `checks` alone.

### What stands unanswered behind a source

Built on 2026-12-17, as the second part of step 1 of the increment "a change leaves something owed"
(`reports/behind.rs`; interface 6, section 3). The first part made `graph` keep two times beside every record:
when its words last changed, and when it last answered ([detailed design 3](03-graph.md)). This part reads them.
When the words of a requirement, an accepted decision or an interface change, the files and checks behind it have
not answered that change until each answers again, and the reading says which have not. The increment's own
record calls this what is owed; `checks` already has a reading under that word, the kept outputs owed a re-run
in `loop_status`, so this one is named for what it reads, here and in the code.

It is no report and no check: it runs no check and writes nothing. No tool asked for it in this step, so no reply
changed. Step 3 of the increment asks it after a write, for the write's reply (set out after this part under "What a
write left unanswered"), and step 4 (2026-12-18) asks it over the whole design for the gap list, the loop's reading
and an export that does not carry the two times, each in a field of its own ([detailed design 11](11-tools.md),
"What stands unanswered, in three replies").
Step 2 added the two answers a person gives in words, set out under "Two answers given in words".

**The rule.** An item is unanswered behind a source while its answer time is absent, or is not later than the
source's words time. A tie reads unanswered. The times are text in one form, UTC to the microsecond, so comparing
the text compares the times. A source that holds no words time has nothing unanswered behind it: it was stored, or
brought in from reflow2, before the time was kept, and reads so until its words next change here. Nothing is
stored: the answer is worked out from the two times on each ask, so it cannot fall behind the design.

**Which records.** The direct thread is `kinds`' table ([detailed design 6](06-kinds.md), "The direct thread"):
for each kind of source, the rows that lead to it from an item that answers. The reading is handed the table and
follows it. It names no record type, no link type and no value of its own, and a test hands it a table of made-up
types to hold that; the answers in words it asks of `checks`' own reading of an acknowledgement, which is
reflow2's (`run.rs`). One thing it does know: an acknowledging decision is never a source, and it tells one by its
id, with the test `checks` already has for one, before it reads anything. The table could not say that, since
the form of an id is no type and no value.

**How one source is read.** A row is written from its item to the source, and every link on the thread is stored
that way, so the reading crosses a row back from the source by the links into each id: the row's last step first,
then the one before, until the row's first step, whose far ends are the row's items. What it does at each record:

| The record | What is asked | What follows |
|---|---|---|
| the source | its times, one ask | no words time: nothing more is read |
| | its record, when the table tells sources of its kind apart by a value | not standing as a source: nothing more is read |
| | whether it is withdrawn | withdrawn: nothing more is read |
| a record on the path | whether it is withdrawn; and, of a record a decision governs, whether it is a requirement marked `dropped` (2026-12-23) | either: not crossed. Otherwise the links into it for the next step |
| a record a row ends at | its times, as a record of the row's item type | no such record: no item (a governed requirement where a governed file is looked for; a link left with nothing at its end). Answered later than the words: not listed |
| an item that would be listed | whether it is withdrawn; and its record, when the table names a standing that ends an item of its type | either: not listed |

The links into one id for one link type are asked once in a reading, and a record's times once, however many rows
and sources cross it; the rows of one source share their last steps, and many requirements share one function.
An item reached by two rows is listed once. The items come in order of id.

**One source, within an allowance** (`unanswered_behind`; changed with step 3 of the increment). For a write's
reply, where the reading must not grow with what stands behind the source. It is handed the source's type and id,
what withdraws a record (`kinds`' definition, read from each record's own links, since after a write the kept set
may not be built), and an allowance of stored items (`Allowance`), counted as the store counts what it reads: the
values it copies out and the keys it passes over. Before each ask the walk reserves the most the ask can read, and
an ask it cannot afford is not made; afterwards it takes off what the ask read: a record's times 1, a record 1 when
it is there, each far end of a link 1, and nothing for a record or a link that is not there. Whether a requirement
is dropped is read from the one index key that says so (`Reader::holds_value`): 1 when it is, and nothing when it is
not, so with nothing dropped the walk reaches as far as before that was asked. The links into a record are asked
through `graph`'s limited ask (`Reader::ends_in`): the far ends only, read from the links' keys, at most the number
asked for and one key more to tell whether there are more, and no value copied, so the walk asks for one end fewer
than it has left. When the allowance ends the walk, the answer holds what was found by then, in order of id, and
says so (`more`); a walk ended before its first item answers the source with no item and `more` set. What is left of
the allowance is handed back, so one allowance is handed on from source to source and holds the readings of one
write. Handed an allowance with nothing left it reads nothing and answers nothing, and the caller says the source
was not read. So the store reads no more for one write's reading than the allowance held, whatever stands behind its
sources: 1b's cap bounded what the walk took and not what the store read (one ask read links in chunks of 256, and
the cap at each step let the asks grow with its square), and the allowance replaces it.

The whole-design reading asks the links through the same limited ask, with no number to stop at, since it never
needed what a link says: what it reads of the store is the links' keys, where it read their values before.

A record that holds no words time costs the one ask for its times, and a type the table names no source of, or
an acknowledging decision's id, costs nothing.

**The whole design** (`unanswered_in_design`). Every source with at least one item, in the order of the table's
kinds of source and then of id, with no allowance. A kind of source told apart by a value it must read is found
through the index, one ask for each value, so the decisions that are not accepted are never read; any other kind
by one pass over its type. Whether a record is withdrawn is asked of the set `views` keeps. The call's time is
looked at before each source, and a reading out of time fails as stopped, as one whose view is stopped does.

**Kept for one commit.** The whole-design result is kept with its view under a name of its own, through the trait
the kept results are asked by (interface 14, section 2), so the stand-in holds it as `views` does. A second ask
at the same commit reads nothing. What is kept is the result beside the table it was read by, and an ask with
another table is worked out and not answered from it. Every commit lets go of it, and that includes a commit that
only marks an answer and changes no property ([detailed design 3](03-graph.md), "A commit whose list of changes is
empty"): a result kept across such a commit would go on listing an item after it answered. A reading that failed
or was stopped keeps nothing.

**Its cases.**

| The case | What the reading says |
|---|---|
| an item or a source was deleted | nothing: a deleted record takes its links with it, so it is on no thread |
| a function was deleted | the files behind it are no longer behind the source; the function left behind a deleted requirement is named by the reading of a function built with no requirement behind it |
| a source withdrawn by an accepted decision | no source; if the withdrawal is taken back, what stands behind it reads by the times as they are |
| a decision that is no longer accepted | no source; accepted again, the same |
| a requirement that reads `dropped` | no source. Proposed, accepted, deferred and met are sources |
| a function with no file | crossed, with nothing behind it to list; the gap check `unrealized_capabilities` names it |
| a function withdrawn | not crossed, so its files are not behind the source through it |
| a file or a check withdrawn, or a check that reads `superseded` | no item |
| an item behind two sources | read against each source's own words time, and listed behind each it has not answered |
| a wording that returns to an earlier one | unanswered: the words time moved |
| a record first written | it holds a words time, so a file drawn behind it later reads unanswered until it answers |

**Failures.** A read that fails fails the reading with the storage failure's words, and a stopped view or a call
out of time fails it as stopped. Nothing is kept either way.

**Its time.** Measured on 2026-12-17 with a release build and the store on disk
(`crates/tools/tests/unanswered_timing.rs`, run by hand as its note says), on the made-up design of the everyday
size, 9,636 records and 84,261 links, in three states. The times are put into the file the design is imported
from, under the two names an import brings back as a record's times. Each state was read twice as a first ask at
its commit, and `detect_gaps` was called twice on the same design as the call path calls it.

| The state | The whole-design reading | Sources and items listed | Asks | Stored items read | `detect_gaps` |
|---|---|---|---|---|---|
| as imported: no record holds a words time | 0.012 and 0.009 s | none | 2,261: two types passed over, one ask of the index, 2,256 for a record's times | 6,970 | 1.323 and 1.323 s |
| every requirement, decision and interface holds a words time, and no file or check ever answered | 0.072 and 0.070 s | 195 sources, 345 items | 17,689: the same three, 2,898 for a record's times, 8,879 for the links into a record, 81 for a check's record | 9,444 | 1.290 and 1.274 s |
| the same, and every file and check answered later | 0.069 and 0.069 s | none | 17,254: as the row above without what the items listed there cost, the 81 among it | 9,365 | 1.271 and 1.281 s |

`detect_gaps`' limit is 5 seconds, so the reading at its most is about a twentieth of what `detect_gaps` takes
today and about a seventieth of its limit. Asked again at the same commit it is answered from what is kept, in a
few millionths of a second. The withdrawn set, which `views` builds on its first ask whoever asks, took 0.004 s
and is not counted in the reading. Reading one id at a time is therefore kept; the other form weighed, one pass
over every link of each type on the thread in place of the asks at each id, was not built, since it would read
all 84,261 links to find the few thousand on a thread. Before the rows for a file that describes a source were
added the same run took 0.055 to 0.057 s in the two states with words times, with 6,281 asks for links: the rows
cost one ask more at each source.

What the made-up design does not show is a design with many more files and checks behind each source: it lists
345 items behind 195 of 2,256 sources. The reading's cost follows the links on the thread, so the real design
of that size is timed with the comparison of real designs, and its figure is written here then.

**Its checks.** Eleven tests on stand-ins, with no store and no clock
(`crates/checks/tests/unanswered_behind_a_source.rs`, which holds nine more since step 2), most over one made-up
design that holds a record for
each line of a table of cases: behind a requirement, a file that answered later, at the same instant, earlier
and never, a check on the function, on a file and drawn straight to the requirement, a check that ran since, a
superseded check, a withdrawn file, a file behind a withdrawn function, a function with no file, a link left by
a file the design does not hold, a file that documents the requirement and one that documented it and answered
since, and files that specify and document the function, a check's own file and a file a run left, which are not
the direct hop; a requirement at each standing, one with no words time and one withdrawn; a decision at each
standing, governing a file, a check, a function and a requirement, with a file that documents the decision and
one that documents the requirement it governs, and an acknowledging decision; and an interface with a part at
each end, a file that documents it, one that specifies it, one that specifies a part, and a function given to a
part. The tests hold: that the whole design is read as the table says, only files and checks
listed; the rule at one microsecond either side of a tie; that a source with no words time costs one ask; that
one source at a time and the whole design answer alike; a source by its standing; an item behind two sources;
the allowance, with the same asks made behind ten functions and behind a hundred, counted kind by kind, and one
allowance handed on from source to source; that each record's
links and times are asked once in a whole reading, counted; that the result is kept through the trait and a
second ask reads nothing; that a made-up table of made-up types is followed; and each failure. Three more tests
beside the table in `kinds` hold the table itself.

### Two answers given in words

Built on 2026-12-17, as step 2 of the increment "a change leaves something owed" (`reports/behind.rs`;
[interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`acknowledge_gaps`: the reply
field `recorded_answers`", sets out what a client sends and is answered). A file answers by a checksum accepted
and a check by a run recorded. A person answers in words, in one of two ways: "looked at, no change needed", for
one item behind one source, and "wording only", for every item behind one source. Both are given through
`acknowledge_gaps` as it is, with no argument more: the id the tool is handed is the answer.

**The two ids** (`item_answer_id`, `wording_only_answer_id`). Each is `gap:` and 16 hex digits of the hash a
finding's id is made with, over a name no finding has, the records, and the time the source's words last
changed: the item and the source for one item, the source alone for "wording only". One private function makes
both. The reading carries them on its rows, an item's on the item and the source's on the source's entry, so
steps 3 and 4 hand them out with what they list and a caller hands one back.

**The reading looks the answer up, and nothing marks the item.** `acknowledge_gaps` writes what reflow2 0.105.0
writes for any acknowledgement: the accepted decision `decision:ack:` and the id's digits, its links and its
signature (section 3, "The two writes"). The reading asks `checks`' own reading of an acknowledgement
(`run::acknowledgement`: one record by its id, which must read `accepted`) for an item it would otherwise list.
The other way considered was to move the item's answer time when the tool is called. It was not taken, for four
reasons: the answer time is one time on an item and an answer in words is given behind one source, so a marked
item would read answered behind every other source whose words had changed; "wording only" would have to walk
the whole thread inside a write; a marked time could not be told from an accepted checksum in the file; and the
tool's writes would no longer be reflow2's.

**The rule, in the order the reading applies it.** An item reaches this point only when it would be listed: it
has not answered since the words changed, it is not withdrawn, and its standing does not end it.

| Step | What is asked | What follows |
|---|---|---|
| 1 | once for a source, when its first such item is found: the acknowledgement under the source's "wording only" id | accepted: nothing stands unanswered behind the source, and the walk ends there |
| 2 | for the item: the acknowledgement under the item's id for this source | accepted: the item is not listed |
| 3 | nothing | the item is listed, with its id |

So a source with nothing unanswered behind it costs no ask more, a source answered "wording only" costs one,
and any other source costs one and one more for each item that would be listed. Within an allowance a lookup
is an ask like any other: it is made only when one stored item is left to pay for it, and a decision that is not
there costs nothing.

**"Wording only" covers every item behind the source until its words next change, a file drawn behind it
afterwards included.** The id is of the source and its words, not of the items that stood behind it that day.

**An answer holds for the words it was given on, and lapses with nothing deleted.** The words time is in the
id, and `graph` never lets it go back within a design ([detailed design 3](03-graph.md)). When the words change
again the reading makes another id and finds no decision under it, so everything behind the source stands
unanswered again; the decision that recorded the earlier answer stays in the design. A wording that returns to
an earlier one has a new words time, so the earlier answer does not come back with it.

**Its cases.**

| The case | What the reading says |
|---|---|
| the same answer given twice | still cleared: the tool rewrites the one decision, and a call that changes nothing of it commits nothing |
| an answer with no approver | cleared; the tool's reply carries its note about nobody's name, as for any acknowledgement |
| the decision that recorded an answer no longer reads `accepted` | not cleared; accepted again, cleared again |
| that decision deleted | not cleared |
| "looked at" for an item behind two sources | cleared behind the one it was given for; unanswered behind the other |
| an id made for earlier words, given after the words changed | an acknowledgement like any other: it clears nothing |
| an item answered in words that then answers by a checksum or a run | answered by its time; the decision stays and is not asked |
| the acknowledging decision itself | never a source, though it is accepted and governs the records it names (told by its id) |

**Whether an acknowledgement is an answer** (`recorded_answer`, for the tool's reply). The handler of
`acknowledge_gaps` asks it for each acknowledgement it wrote, with the id and the ids the call named. It is an
answer when one of those ids is a source by the table that holds a words time and stands, and the id handed in
is that source's "wording only" id or its id for another of them as the item. It reads the times of each id
named, once for each kind of source until one holds it, and the record of one that proves a source told apart by
a value: what it reads follows the call's own list. An id whose source the call does not name is not told as an
answer, though the reading still finds the decision by its id; the interface asks a caller to name the source.

**Kept for one commit, as before.** The whole-design result leaves out what is answered in words. Writing an
acknowledgement is a commit, and every commit lets go of what is kept, so the next ask reads the design again and
finds the decision. `crates/tools/tests/answers_in_words.rs` holds that on a real design: the result kept before
the call is not the one answered after it.

**Its time.** The lookups add record reads to the whole-design reading. Measured on 2026-12-17 on the made-up
design of the everyday size in the state where no file or check ever answered, release build, store on disk,
two runs each, before the step and with it:

| | Seconds | Asks | Of them one record at a time | Stored items read |
|---|---|---|---|---|
| before the step | 0.070 and 0.086 s | 17,689 | 81 | 9,444 |
| with the step | 0.071 and 0.084 s | 18,229 | 621 | 9,444 |

The 540 asks more are one for each of the 195 sources listed and one for each of the 345 items. No decision is
held under any of those ids, and a record that is not there costs the store nothing it counts, so the stored
items read are the same. The time is within what two runs differ by. `detect_gaps` took 1.29 s beside it, of
the 5 s it is allowed.

`acknowledge_gaps` is not among the calls `reads_do_not_grow.rs` measures, and what this step adds to it is read
inside its handler, so the most any call reads outside its handler is unchanged.

**Its checks.** Nine tests on stand-ins in `crates/checks/tests/unanswered_behind_a_source.rs`: each row carries
the id its answer is recorded under; "looked at" clears one item behind one source and no other, and marks no
time; "wording only" clears every item and a file drawn later; an answer lapses when the words time moves, with
the decision still held, and clears again under the new id; a decision at each status that is not `accepted`
does not clear; the lookups are made only for what would be listed, counted; an answered item is not listed and
its answer costs one stored item; the kept result leaves out what is answered; and which acknowledgements are told
as answers.
Six tests through the served tool on a real design in `crates/tools/tests/answers_in_words.rs`: each answer
recorded and cleared, with the reply's field; the lapse after `replace_text`, the stale id and the renewed one;
a decision no longer accepted; that an answer is written as any acknowledgement is and every other reply is as
it was; and an answer with and without an approver.

### What a write left unanswered

Built on 2026-12-17, as step 3 of the increment "a change leaves something owed" (`reports/behind.rs`, asked by
`tools`' `left_unanswered.rs` from `callpath`'s stage 12;
[interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the reply field
`left_unanswered`", sets out the field). A write that changed a source's words names, in its reply, what it left
unanswered behind that source. `checks` gives the two parts of
the reading: which records of the write's list of changes are sources to read, and what stands unanswered behind
each within one allowance of stored items.

**Which sources** (`sources_changed`). From the commit's list of changes: a record of a kind of source in the
table that the write created, or changed in one of its type's full-text properties or in the property the table
tells a source by. The changed first and then the created, each in the order of the list, each named once, and an
acknowledging decision never. It reads nothing: which properties are full text is the schema's, handed on by the
view. Whether such a record stands as a source is left to the reading, which reads the record anyway. A link the
write drew behind a source whose words it did not change is not looked for: the whole-design reading names it,
and step 4 serves that in the gap list and the loop's reading (the field `unanswered`).

**One allowance for the write** (`Allowance`). The owner's number is 96 stored items. `tools` keeps two of them back
for a read view's first looks (the first ask of a view into a key space reads one key to learn whether it holds
anything there, and the reading asks into two, the records and the links into a record), makes the allowance of the
other 94, and hands it from source to source; what one source's reading leaves is what the next may read. A source
come to with nothing left is not read: `tools` counts it among the sources not read. The walk's costs are the
store's own counts, so what the store reads for the field, first looks and all, is never more than 96; a test holds
that at the store on every write it makes (`crates/tools/tests/what_a_write_left_unanswered.rs`). An ask is made
only with one stored item left to pay for it, even an ask that finds nothing.

**What 96 buys.** By the costs above, one source reads its times and its record, 2, and then: a function 1; a file
behind it 2, its link's key and its times; a check 3, with its record for its standing; an item answered in words 1
more, its decision; nothing for an ask that finds nothing. So the 94 read, in full, a requirement with 45 files
behind one function, or with 30 functions of one file each, or eighteen requirements of one function and one file
each in one write. A source past that reads `or_more`. Measured on 2026-12-17
(`crates/tools/tests/what_a_write_left_unanswered.rs`, release build, two runs, the same in each): a requirement
with one function and one, five and twenty-five files behind it takes 7, 15 and 55 of the allowance, and the store
reads 6, 14 and 54 for it, the one fewer being a first look another reader of the commit had made; five requirements
of one function and one file each, in one write, take 27 and read 26. Across the calls of
`crates/host/tests/reads_do_not_grow.rs` the most taken is 12, by a write that makes five requirements, the same at
1,000 and at 10,000 records.

**The whole-design reading, with the limited ask.** The whole-design reading asks the links into each source and
each function through `ends_in` too since this step, so it passes over keys and copies no value out where it copied
out each link's before. On the made-up design of the everyday size, release build, store on disk, two runs each:
where no file or check ever answered, 0.068 and 0.064 s, 8,383 stored items read (0.072 and 0.074 s and 9,444 before
the step); where every file and check answered later, 0.064 and 0.064 s, 8,304 (0.078 and 0.070 s and 9,365 before);
as imported, 0.010 and 0.009 s and 6,970, as before. The asks are the same, 18,229, 17,254 and 2,261, and so is what
is listed. `detect_gaps` took 1.25 to 1.29 s beside it, of the 5 s it is allowed.

### What a link covers

Built on 2026-12-23, on the owner's word after flo2-core was accepted: a part is never read as the whole. A requirement of
any one of fourteen parts read as delivered on trials of eight, because what nobody said was read as done, in three places:
a link with no `coverage` was read as all of the need; the readings of an increment did not read `coverage` at all, so a
link that said `partial` delivered there; and what a trial did not show was prose. reflow2 0.105.0 reads all three so.

**One function decides** (`gaps/delivery.rs`, `Deliveries::standing`): a requirement is delivered, with what delivers it; not said;
covered in part; or not delivered. In order:

1. a function whose link says `full`, built and checked: delivered, by every one that is so. One is enough, as before;
2. the functions whose links say `partial` or nothing, with an accepted acknowledgement that together they are all of it,
   and every one built and checked: delivered, by them;
3. a requirement split into others, each delivered: delivered, by them;
4. a function whose link says nothing, built and checked: **not said**;
5. a split of which some pieces are not said and the others delivered: not said, through those pieces;
6. a function whose link says `partial`, built and checked, and none that is to cover all of it: **in part**;
7. a split of which some pieces are in part and the others at least not said: in part, through those pieces;
8. otherwise not delivered. A link that says `planned` is a promise and is read nowhere, and a function that says nothing
   and is not built changes nothing yet.

`graph_report`, `arrival_delta`, `close_increment`, the open increments, `what_next`'s current increment and the one a
write is told, `closure_report`, the word `loop_status` says is awaited, `decomposition_coverage`, the check for an overtaken
idea and `unresolved_setup` all ask it, so two reports of one requirement agree. `unsatisfied_requirements`, the design
phase of `closure_report`, the check on a requirement marked `met` and the maturity's function band ask whether anything
serves a need at all, not whether it is delivered, and read a link whatever it says of how much.

**A function marked planned** (the owner's word of 2026-12-28). reflow2 0.105.0 reads a function built and checked when a part
it is allocated to has a file and a passing check, and never reads the function's own status: a function planned today for
a part that has stood for months reads built the moment it is allocated. `stands.rs` decides, once, for every reader:
`Stands::says_planned_and_shows_nothing` is true of a function marked `planned`, or with no status, with neither a file nor a
passing check of its own that stands; `is_built`, `is_checked_somewhere` and `WithoutSteps::done` then count nothing of its
parts. The reading that a check on a need, an increment or a claim makes of a function is one of the three, so all agree.
`unrealized_capabilities` goes on asking whether any file is there at all, since "nothing builds it" is not known of such
a function either.

What to say of it was measured before it was built, on a copy of 98 designs: 65 of 1,983 functions read so, 55 of them with
nothing of their own, and by their names a good part of those are built and had their status never moved. `planned` is the
default, so "not built" would assert what nobody chose. So it is asked: `gaps/planned.rs` says of which functions
(`whether_built`: would read built and checked by its parts, and is neither withdrawn, parked nor answered) and makes the id
the answer "it is still planned" is kept under, of the function and the parts that are built or checked.
`said_of_delivery.rs` gathers them for the reports, one reading of the design's functions beside the one of its
requirements, and `unfinished_items` names those behind an item, for the refusal of a close. It adds nothing to `clean`.
`accepted_unscheduled` leaves out a requirement that waits on that answer, as it leaves out one whose links do not say how
much they cover: listed there, it would be said to be unbuilt after all. Once the answer is "still planned" it is listed.

**What an accepted decision has withdrawn no longer counts** (the owner's word of 2026-12-23, in two steps: first a
function, his answer to what the step above left open; then whatever else is withdrawn). reflow2 0.105.0 leaves a
withdrawn record out of some readings and counts it in the others. What withdraws a record is `kinds`' one
definition, an OBSOLETES link from an accepted decision: asked of the set `views` keeps in a report, and read from
the record's own links where there is none, in a batch and in the reading after a write. It is asked last, of what
would otherwise count.

**One place answers each question.** `gaps/stands.rs` (`Stands`) says whether a check passes and stands, whether a
function is built by a file that stands, which pieces of a split stand, and whether a requirement is wanted at all
(`not_wanted`, below); no report and no check works it out itself. (How built a component reads is `kinds`' own,
`component_build`, and left a withdrawn function, file and check out already.) `Deliveries` is made from it, and
says whether a requirement is wanted: `standing` answers `NotWanted` before it reads a link, a fifth answer beside
delivered, not said, in part and not, so that every caller has to say what it does with one. What follows, in each:

- **A function** is in no list of what the links into a requirement say (`said_by_its_links`), so in none of the
  eight steps.
- **A requirement** is in no count of what is to be delivered. In `graph_report`'s certainty, whose four counts are
  every requirement, it is `settled_out`: decided out, as a dropped one is.
- **A piece of a split** is passed over: the whole is delivered when every piece that stands is.
- **A whole with no piece left** is read as one that was never split. Read by the rule for a split it would be
  delivered by nothing, since each of no pieces is; and it cannot read as withdrawn, since nobody withdrew it. The
  need stands, so it reads by its own functions, and with none it is not delivered and `unsatisfied_requirement`
  asks what will.
- **A check** that was withdrawn is not passing, for the function, for the part it is allocated to, for a rule, a
  published contract or a limit; and it asks for nothing: no form to run, no attention, no place in `never_run`.
- **A file** that was withdrawn builds nothing, ships nothing, and is no form of a check.
- **An item of an increment**, of any type, reads `discontinued`, the word `arrival_delta` has for what somebody has
  said drops and the reading of a question that was withdrawn. Outstanding would hold the increment open for ever
  over a thing nobody wants; delivered would claim what was taken back; and leaving it out would hide that the plan
  changed. So it stays on the list with `withdrawn: true` and a note, is counted as withdrawn, and is owed nothing;
  the items left decide whether the increment is done, and with none left it is empty, and not ready to cut.
- **The counts of functions, files and checks** (`graph_report`'s coverages, bands and ledger; `loop_status`' claims
  with no check) leave a withdrawn one out of both sides of the share. Left in the whole only, a function retired
  with its file and its check would read as one more function with nothing built.

A finding raised because what answered it was withdrawn says so in its evidence (`that_stands`), so it does not read
as if nothing had ever been there. `decomposition_coverage` is about the pieces that stand, and its id is made of
them, so a split that lost a piece is asked about again. `unresolved_setup` waits for no requirement that was
withdrawn.

One reading is of what happened and not of what counts, and reads a withdrawn check as before: whether a real run
ever came back, and whether one ever failed (`loop_closure`, but for the number of checks that claim an outcome now).
Its sentence is "none has ever reported a failure", which a decision made since cannot make true. Since 2026-12-29 a
computed check's kept result is read for what it says and not only for being there (`kept_record::kept_run`), so one
that reads failing is a failure that came back; and where no run failed and somebody marked a check failing, the sentence
counts those checks beside it (interface 10, section 8).

`reports/said_of_delivery.rs` says it where it is why a requirement reads as it does. A requirement that is not
delivered is listed with what it rested on and was withdrawn (`gone_from`): a function built and checked for it,
whose link said it was all of the need or said nothing; the check, the file or the component that made such a function
so; or every one of its pieces. A piece is listed in place of the requirement split into it. A function withdrawn
with its check and its file is named alone, and is read as built and checked with them. One that is deferred, parked
or withdrawn itself is not listed, and neither is one the open question is about, or one a part of is delivered:
those rows say what to do next. A whole that reads delivered only because a piece was withdrawn is listed apart
(`delivered_without`). `closure_report`'s hole names what was withdrawn. What was withdrawn is kept with whether the
function is built and checked, so nothing is read again to say it.

What is as it was: what a change moves in an increment (`what_moves`, `touched`).

**Where a report is about something else than delivery** (2026-12-24, on the same word). Every place in `checks`,
`tools` and `kinds` that reads a requirement, a function, a check, a file or a decision for a report or a check was
gone over. A record that is withdrawn, or dropped, does not count when it (a) would be asked about, listed as owing or
part of a total of what there is, or (b) would be why something else reads better or worse. Both are asked of `Stands`:

- **Lists and totals.** `unlinked_intent` and `unreviewed_ideas` take the list and the total from the same
  `live_records`. `Population`, what the gap checks compare against, takes off the requirements, functions, files and
  checks nobody wants (`Stands::how_many_not_wanted`, which reads the withdrawing links and the index and no type
  through). So a design whose only check, file, function or requirement was withdrawn reads as one that has none: the
  question about the whole phase is asked, with what was withdrawn in its evidence, and the questions asked only once
  there is one are not. `what_next` counts them as retired, and raises no open decision for them.
- **A decision that parks, governs, settles or answers** is one that reads so and was not itself withdrawn
  (`Stands::decision_reading`): `is_parked`, `encoding_undecided`, `kpp_contradicted`, `common_governor`, the
  decisions leg of `closure_report`, `finding_arrived`, `choices_in_doubt`.
- **A file** withdrawn is no alternative of a decision, no kept record of a check, no kept output owed a re-run or
  that makes another owed, and holds nobody's instructions.
- **A requirement** withdrawn or dropped is behind no function (`satisfies_nothing`), so the function is one nothing
  asks for, in the gap and in the line a write says.
- **A budget** (`gaps/budget.rs`) is of the contributors that are wanted, of any type, and the sweeps for a source and
  a unit read the same ones. A breach, a violation, a compliance or a defect found in a record nobody wants is none.
- **A defect of a pair or a group**: a contradiction, a duplicate, a dependency loop, an expected follow-up is raised
  while both ends are wanted, and an island while something of it is.

**Every other type** (2026-12-24, on the same word). The same two questions, asked by the same `Stands`, of the records
those lists leave:

- **A component, a flow or an interface.** A component that was withdrawn provides no function
  (`provided_by_no_part`), and makes none built or checked by its files, its checks or its own status; a function that
  rested on one says so (`Done::parts`, `Gone::parts`). It couples nothing (`seam_sets`), supplies and uses no
  contract, is at no level, makes nothing an assembly, and is in no dead end and no single point of failure, whose two
  walks take the network without the withdrawn records (`structure.rs`). A withdrawn interface declares no seam, joins
  no two parts of a budget's longest way, and is no published boundary for the walk of a change to stop at.
- **A release, an environment, an increment.** A withdrawn release is in no count, and one is pinned by an increment and
  deployed to an environment that stand. A withdrawn increment is not open (`open_records`, `open_increments`), a
  session that names it is told so (`NotOpen::Withdrawn`), and a record scheduled only for it is scheduled for nothing.
- **A fact, a divergence, a reading.** A withdrawn deferral, follow-up, defect or divergence is none, and what
  INVALIDATES a fact or a check does so while it stands (`finding_is_closed`, `is_open_deferral`,
  `invalidated_verifications`, and `kinds`' `claim_age`). A divergence is asked about while something it is of is
  wanted (`is_of_nothing_wanted`). A follow-up on a record that was withdrawn stays: it is a person's own sentence.
- **A step of reasoning** concludes, and takes a premise, while it stands; a design of reasoning is one by such steps.
- **A number** whose stated source is the id of a withdrawn record has no source, and the finding says which.
- **A contributor** who was withdrawn is no reader of a report.
- **`Population`** takes every type it counts from the same call (`Shared::not_wanted`), once a run.
- **An acknowledgement** that was withdrawn silences nothing (`acknowledgement`, in `run.rs`): the finding is open.

What reads them on purpose: what says a relation was drawn or reviewed; history (what a change touched, `loop_closure`,
the fixes swept, what was released); what a change reaches; record-keeping (a dangling link, a record the schema
refuses); a listing that marks each (`scan_nodes`, the roll of the checks, `node_counts`); and the design network, which
is how the records are joined, with the groups `graph_report` finds in it.

**A requirement marked `dropped` reads as a withdrawn one** (the owner's word of the same day). Until then each
reading that left one out compared the status itself, and the readings of delivery, of an increment and of a split
did not. `Stands::not_wanted` answers why a requirement is wanted by nobody, `Withdrawn` or `Dropped`, the first
when it is both, and `Standing::NotWanted` carries it. Everything said above of a requirement, of a piece of a
split, of a whole with no piece left and of an item of an increment holds for a dropped one through that one answer,
and `shared::live_records`, which the gap checks go through, leaves it out as it leaves out a withdrawn one. The
status is compared in one more place for this, the direct thread's table, which says such a requirement is no source
([detailed design 6](06-kinds.md)). Two readings group `dropped` with other words and are as they were: the
certainty of the requirements (`settled_out`), and the status `defects/duplicate.rs` picks the survivor of a pair by.

- **Where a report says why, it says `dropped`.** `Apart` and `Gone` hold the dropped pieces apart from the
  withdrawn; an item of `arrival_delta` holds `dropped: true`, an increment counts `dropped`, and a close is told
  their ids (`Unfinished::dropped`), since `kinds` works no delivery out. No sentence says that a decision withdrew
  one.
- **Marked back, it counts again.** Nothing is written when a requirement is dropped but its status, so nothing has
  to be taken back.
- **What it reads.** In a report the ids of the dropped requirements are asked of the index once and kept with the
  view. Where nothing is kept, in a batch and after a write, the one index key of the requirement is asked.
- Only a requirement has the status. `deferred` is another one, still wanted, and reads as it did.

**The answer that several are all of it** is an acknowledgement, as the two answers in words are (above): its id is made
of the requirement and of those functions, so it lapses when one is drawn or taken off. It is looked up only when one of
the functions is built and checked, one record by its id.

**What a delivered requirement rests on** (`rests_on`): the passing checks of the functions that deliver it, or, for one
with none of its own, of the parts it is allocated to, which is how it reads checked; through pieces, theirs. Each that
holds `does_not_show` is named.

**What is not said, over the design** (`reports/said_of_delivery.rs`) is a reading beside the reports and no check: a
finding for each link of a design moved from reflow2 would bury every other, and reflow2's counts would move with it. One
row is one requirement; every count is whole; and the reading is kept with the view, so the reports asked of one commit
make it once. `accepted_unscheduled` leaves out a requirement that is not said: it owes an answer and no place in an
increment.

**Other ways looked at.** *Reading an unsaid link as `partial`*: it answers for the person, the other way round, and the
need would read as owing work nobody named. *Refusing a link without `coverage`*: reflow2's calls would fail, and an agent
would write `full` to pass. *A finding for each requirement*: above. *Two parts are the whole when nothing else is
linked*: what is left out is exactly what nobody drew. *Clearing `does_not_show` on the next passing run*: silence would be
read as a showing.

**Worked out once for a commit** (2026-12-23). How a requirement stands was asked again by each reading: `closure_report`
asked it of every requirement, and of the pieces once more for the requirement split into them; its field
`delivery_standing` asked all of it again; and what withdrew each function was read record by record. `Deliveries` keeps
three small tables with the view, by `views::keep`, as the gap checks' findings are: how each requirement stands, whether
each function is built and checked, and what its checks did not show. They are filled as they are asked, so
`arrival_delta` fills only its own moment's, and the reports asked of one commit share them; the next commit starts with
none. A standing is kept with how many levels of a split it was read from, and answered only where the bound of 64 would
have reached as far, so an answer never depends on what was asked before. `closure_report` also says that it is about to
ask for nearly every link (`hold_links`), as `loop_status` and the checks do.

Measured on 2026-12-23, release build, store on disk, the machine to itself, on a made-up design of 9,545 records and
21,498 links with 2,000 requirements and about 6,000 SATISFIES links, five sessions turn about, each report asked after a
write; the median in seconds:

| Links | Report | Before a part was told from the whole | After | Now |
|---|---|---|---|---|
| say nothing | `closure_report` | 1.22 | 2.70 | 0.11 |
| | `graph_report` | 1.70 | 2.27 | 1.08 |
| | `loop_status` | 0.47 | 0.68 | 0.52 |
| | `detect_gaps` | 0.26 | 0.42 | 0.33 |
| | `arrival_delta` | 0.08 | 0.33 | 0.07 |
| | `what_next` | 0.09 | 0.20 | 0.06 |
| say `full` | `closure_report` | 1.14 | 1.72 | 0.12 |
| | `graph_report` | 1.66 | 2.07 | 1.65 |
| | `loop_status` | 0.51 | 0.60 | 0.52 |
| | `detect_gaps` | 0.26 | 0.35 | 0.33 |
| | `arrival_delta` | 0.08 | 0.17 | 0.11 |
| | `what_next` | 0.09 | 0.11 | 0.08 |

**Its checks.** `crates/checks/tests/a_part_is_never_read_as_the_whole.rs`, on stand-ins: every report asked of each
case, and held to the others, with a function withdrawn and without; and `what_is_withdrawn_no_longer_counts.rs`
beside it, the same for a requirement, a piece, a check, a file and an item of an increment.
`what_is_dropped_reads_as_withdrawn.rs`: a dropped requirement, a dropped piece, every piece dropped, a dropped
item, the gap checks, the way to a decision and what an idea became; and each marked back.
`what_nobody_wants_is_in_no_report.rs`: every reading that is about something else than delivery, with the record
wanted, withdrawn and, where it is a requirement, dropped.
`what_is_withdrawn_of_every_type_is_in_no_report.rs`: the same for a record of every other type, and the write that
withdraws a module, a deferral or an acknowledgement.
`crates/tools/tests/a_part_and_the_whole.rs`, through the served tools: the question, its answers and the writes;
and, for the difference read in the recorded replies as they are, that it can still fail.
`crates/host/tests/the_acceptance_pass.rs`: every recorded report of reflow2's asked again with each silent link
said to cover all, which must be reflow2's answer in every field.

### How a line of reasoning reads

`reasoning/` works out what a claim comes to from what lies beneath it (2026-12-24, the first of nine steps that
bring reflow2's evaluator over). A step, an Inference, takes records as premises and concludes one by a rule: all,
any, k of n, or an immediate grasp. A claim holds, fails, or is unknown, and unknown always says why. A claim that
loses its support is unsupported, which is unknown and never false; only what holds against a claim refutes it.

**Who asks it** (since the fourth step, 2026-12-24). Every reply that says something of a line of reasoning, and
each asks here, so no two can disagree about a claim:

- `reports/reasoning.rs` is what the handlers of `tools` are handed: `Readings` for `get_node`, a full
  `scan_nodes` and `add_inference` (what a record says, what the argument for a link reads, and what the step just
  written does), and `turned_refuted`, which `tools` asks of every write;
- `propagate_from` serves what the change does to the reasoning, and `loop_status` what the design's still owes,
  with its lines in `next`;
- the three findings are gap checks, the contradiction check leaves alone what the evaluator reads as no defect, and
  the single points of a line of reasoning are among the single points of failure;
- every report and check that says whether a requirement is delivered asks `Deliveries`, which asks the steps ("The
  seam with delivery", below).

The test `who_asks_the_unit_is_known` reads the source of `checks` and holds the list of files outside
the unit that name it, so a new one is added on purpose.

**One evaluator for one reply.** A reply makes one and asks it for all it says. What one works out with nothing
counted as lost is kept with the view by `views::keep`, under one name, and is dropped with the view when its commit
is no longer the newest; a write asks its own batch, before and after, and keeps nothing. A design that holds no
step, no contradiction and no statement pays a few asks a call to find that there is none, and none that grow with
the design: `get_node` the count of the steps, which is kept, and of a requirement what governs it, which gives its
reason to exist; a write whether the design holds a contradiction
(`crates/tools/tests/a_design_without_reasoning.rs`, against what the same calls read before).

**What a write says is what the next read says** (the owner's word of 2026-12-25). A reply that says how a record
reads says what `get_node`, or `reasoning_report` for a claim, says of it in the next call. So a handler asks last,
once the call has written everything, of the same batch and by the same evaluator, and what the write names of
another design is read before it ([detailed design 9](09-hub.md)). Two tests hold it: after every write of every
captured design (`crates/tools/tests/a_reply_is_the_next_read.rs`), and on the program, over its input and output
and hosted, with the steps that rest on another design's records (`crates/host/tests/a_reply_is_the_next_read.rs`).

**What a write turned refuted.** Every write is asked, in its own transaction, once its handler is done and before the
commit (`now_refuted`, reflow2's words and flo2-core's reach; the owner's word of 2026-12-25). Only a contradiction
refutes, so in a design that holds none a write makes no evaluator: it asks for a first one and stops.

**What it is handed.** `Reasoning::of` takes a view, the results kept with the view where there are any, and a trait
of the unit's own, `Outside`, for what is known outside the reasoning: whether a record was withdrawn, what delivers
a requirement, whether a function is built and checked, how a budget reads, whether a finding was acknowledged.
`TheDesign` answers it by the readings every report asks (`Deliveries`, `Stands`, the budget). A test hands in a
table.

**What it answers.** What a claim reads, and with some records counted as lost; what a premise reads in a step, by
its owner's intent or by delivery; what a step yields, with its lines, its cases, its generalization, the
independence it states, whether it only restates its conclusion, and the periods it was held for; what a claim's
chain yields beside its owner's word; what stands against a claim or a step; how a check stands to the claims it was
run against; and how a requirement stands with the steps that conclude it read too.

| File | Holds | Drawn from reflow2 0.105.0 |
|---|---|---|
| `mod.rs` | what the unit answers | the public asks of `inference.rs` |
| `rules.rs` | the three values, the rules over them, what a premise is read as, the bound of 64 levels | `inference.rs` `Truth`, `combine`, `ReadsAs` |
| `lines.rs` | what a claim holds under, line by line: at most 32 lines, 256 combinations | `inference.rs` `Condition`, `minimal_lines`, `cross_lines`, `k_of_n_lines` |
| `reading.rs` | what each reading says, and when a field is left out | `inference.rs`, `inference_ruling.rs`, the served structs |
| `says.rs` | what a record's properties say of its part in an argument | `inference.rs`, its property helpers |
| `outside.rs` | the trait for what is known outside, and the design's own answers | methods of reflow2's one graph type |
| `links.rs` | the structure read off the links, with no truth asked | `inference.rs`, `inference_ruling.rs` |
| `memo.rs` | what is kept, and when it answers again | `inference_memo.rs` |
| `circles.rs`, `rounds.rs`, `watch.rs` | the circles met, what their claims come to in rounds, and where a rule does not let that be told | nothing: reflow2 walks |
| `truth.rs`, `own.rs` | a claim: what stands against it over its own reading; its own reading by type | `inference.rs` `node_reading`, `own_truth`, `concluded_by_steps`, `falsum_*`; `failed_route.rs` |
| `intent.rs` | a requirement, a function or an interface as its owner's intent | `inference.rs` `intent_truth` |
| `sources.rs`, `checks.rs` | cited results and evidence; checks, their kept records, conditions and statistical tests | `inference.rs`; `reasoning.rs` `cited_sources`; `kept_record.rs`; `hypothesis.rs` |
| `step.rs`, `gates.rs` | a step: its rule, its lines, the objections to it; its cases, its rule's record, its generalization | `inference.rs` `step_reading`, `generalization_reading` |
| `independence.rs`, `circular.rs`, `periods.rs` | what is read of the step asked for alone | `inference.rs`; `equivalence.rs` |
| `objections.rs`, `rulings.rs` | objections, replies that concede, and the owner's rulings on results | `inference.rs`; `inference_ruling.rs` |
| `one_record.rs` | all that one record says, in one ask | reflow2's server, `decorate` |
| `beneath.rs` | the walks to the ground, over numbers | `inference.rs` `foundations_walk`, `proof_chain_walk`, `claimants_of` |
| `foundations.rs`, `proof.rs` | what a claim rests on in the end; how far it is shown | `inference.rs` `foundations_reading`, `proof_reading` |
| `statement.rs`, `failed_route.rs` | how a statement reads by its kind; a route that failed, whole | `inference.rs` `statement_reading`; `failed_route.rs` |
| `reason_to_exist.rs`, `argued.rs` | the decisions that govern a requirement; what the argument for a link reads | `reason_to_exist.rs`; `reasoning.rs` `ClaimTruth` |
| `tested.rs` | a statistical test, read; its record and its lock are read by the check unit of `kinds`, which writes them | `hypothesis.rs` `test_reading` |
| `far.rs` | a premise another design holds, and what a record here reads for a reference to it in another | `far.rs`; `inference.rs` `far_read` |
| `refuted.rs` | what a write turned refuted | `inference.rs` `refuted_since`, `refutation_state` |
| `reach.rs` | every record that may read otherwise once some have changed | none: flo2-core's own |
| `change.rs` | what a change does to the lines of reasoning, as one value: its parts, the checks gone stale, the rulings lost, the equivalents reached | `propagate.rs` `BlastRadius`; `inference.rs` `InferenceWalk`; `inference_ruling.rs` `rulings_lost`; `equivalence.rs` `equivalents_of` |
| `walk.rs`, `what_if.rs` | how far the change reaches, round by round, and the objections it brings back; the design as it reads with some records lost | `inference.rs` `inference_walk_full`, `walk_read`, `without_dropped` |
| `impact.rs` | what it does to each step reached and leaves its claim with | `inference.rs` `InferenceImpact` |
| `reason_lost.rs`, `whole.rs` | the reasons to exist and the arguments it costs; what is read off a whole design once for its commit | `reason_to_exist.rs` |
| `ground_up.rs` | every step of a design, read once, and the passes over all of them | new here |
| `debt.rs`, `owed.rs` | what the reasoning still owes, as `loop_status` serves it, and the lines it says of it; how each part is worked out | `reasoning.rs` `ReasoningDebt`, `reasoning_debt_computed`; `report.rs` `loop_status` |
| `not_as_stated.rs`, `findings.rs` | the finding that reasoning is not as stated; those of a status that claims too much and of steps nobody confirmed | `inference.rs` `assumptions`, `generalizations_that_do_not_hold`; `equivalence.rs` `circular_steps`; `detect.rs` |
| `single_points.rs` | the records every line of a claim rests on | `inference.rs` `reasoning_single_points`; `heal.rs` |
| `delivered.rs` | what delivers a requirement and in which way, and what that comes down to | `report.rs` `requirement_delivered_by`; `awaiting.rs` |

**The three differences** are the owner's. A requirement that a step rests on as delivered reads by this module's
own rule ("What a link covers"): one delivered in part, or not said to be delivered, is unknown and names what it
waits on, where reflow2 reads it as delivered. And what an accepted decision has withdrawn counts nowhere: a step
concludes, takes up and discharges nothing, and an objection, a conceding reply or a ruling is neither counted nor
listed, where reflow2 reads the step as one that fails and lists the objection as answered. A withdrawn premise
still fails its step, as in reflow2: what rested on it has lost it. And a claim more than 64 steps above its ground
always reads unknown, whatever was asked first (the owner's word of 2026-12-24), where reflow2 says that it holds
when a claim nearer the ground was read before it ("Depth", below). Everything else reads as reflow2 reads it, in
its words, but where they call the program by its name.

**The seam with delivery.** The two ask each other: a claim may be a requirement, and a requirement may be delivered
by a step that concludes it. `Deliveries::standing_with` takes whoever reads the steps (`AsksSteps`): first the
requirement's own functions; then, when a step that stands concludes it, the steps that hold outright, and never its
pieces; else its pieces, each asked of the evaluator. What a report asks is `Deliveries`, in `gaps/deliveries.rs`,
which always reads the steps; the answer from the functions alone is `WithoutSteps`, in `gaps/delivery.rs`, which
only the evaluator and `Deliveries` can name, held by the compiler and by a test. What is worked out with the steps
is kept by the evaluator and never among the tables of `WithoutSteps`, so the two answers cannot be taken for each
other. One count of levels runs through both.

**Circles.** A claim met again while it is being read has no verdict, a step met again rests on its own conclusion,
and a requirement met again while its delivery is read delivers nothing. What a claim reads can so depend on what
was being read when it was asked. Each reading is kept with exactly that: the entries it was cut on and those it
asked about and found off the stack. It answers again only where both agree, which is when working it out would take
the same path. The cost is held by tests that count reads and not time: a fan of 24 layers closed on one claim, which
has sixteen million paths through it, takes under 1,000 reads, and a design of 56 steps shaped like reflow2's own test
of it under 3,000.

**Rivals** (2026-12-25). Claims that all go against each other could each be reached in as many ways as there are
orders of the others: walked, eight took a tenth of a second and ten eleven, and a kept reading answered for one
set of claims on the stack alone. What a claim comes to there is not walked but worked out in rounds, in
`rounds.rs`: every claim of the circle is read once from what the others came to in the round before, with nothing
decided at first, until a round changes nothing. The evaluator reads them, so there is no second rule. The answers
are those of the walk, for these reasons:

- unknown lies below holding and below failing, and nearly every rule keeps that order: more known beneath never
  takes back what was decided. What the rounds come to is then the least answer the rules agree on. A walk gives no
  more than that, and no less: what one round decides was made from what was decided in earlier ones, so a walk that
  follows it down comes to no claim twice;
- a claim on the stack matters to another only if the rounds decided it and the other was made from it. Where it is
  so, the rounds are gone through again with that one held at unknown. Among rivals of which none is decided it is
  never so.

Some rules do not keep the order, and `watch.rs` watches for them as each claim is read:

| the rule | does more known keep what was decided |
|---|---|
| all, any, k of n, a case split, the record of a step's rule | yes |
| a check's conditions, a test's assumptions, delivery | yes |
| what is given, cited, evidence, a bridge, counted as lost, an accepted decision, a contradiction | the same whatever the circle comes to |
| an objection | yes: unknown it contests, and then it refutes or is answered |
| a reply that grants an objection, a ruling on a result | yes, but where the objection is answered on its own |
| a supposition | no: it holds inside the argument until it reads refuted outside |
| a ruling on a hypothesis | no: the hypothesis holds under itself until the ruling is in force |
| a contradiction read as a premise, where the claim it is bears on it | no: the two are one entry of the stack, and a walk at the one does not come to the other |
| an objection derived under a refuted supposition | no, where something else of the circle bears on it |
| the scope of an objection, a generalization | no, where a claim can still come to hold on one more line |

Where one of these is met with something decided in the circle, or with something outside it that an earlier round
had too few levels to know, the claim is left open: it is walked as before, and so is what rests on it, unless that
comes to the same either way. The rounds are gone through twice, so that no claim holds up the reason it was decided
for. Only what a claim comes to is taken from the rounds: its truth, its lines, and whether it rests on a refuted
supposition. The words of a reading are put together by the evaluator for the claim that was asked.

No circle is looked for before there is a sign of one: a record read for a third time because the stack was another,
or objections followed three deep. Then what each record asks about is found by reading it twice, told first that
all of it is unknown and then that all of it holds, and everything beneath is looked through once.

What stays slow, and grows with the number of ways round as before: a circle of support, which no write lets in and
an import can bring, for the whole reading of a claim says which disputes hold it up and that is not a least answer;
and a circle in which claims stay open and each goes against many. An open claim among rivals leaves the others
settled wherever a settled one stands against them too. The one case of this found by trying circles of twelve
shapes needs a circle longer than the 64 levels: rivals that each rest on a hypothesis, where the owner's signed
rulings on the evidence refute the hypotheses and most of the rivals go against the rulings themselves. With 32
rivals it is read in a tenth of a second, and with 34, whose circle no longer fits the levels, it runs until its
call is stopped, and is then an error and never a value.

`every_reading_is_what_the_plain_walk_reads` holds all this to the rule itself. The walk stays in the tests, with
nothing kept and no circle looked for, and designs drawn by chance, of up to seven claims and five steps with every
rule above in them, are read both ways: every claim, step, objection, chain, delivery and record, whole, in an order
drawn by chance, with and without a record lost, and with few levels left. 200 are drawn at each run of the tests,
and `WALKED` draws others: whoever changes a rule of the evaluator, or what `watch.rs` watches, draws a million, for
a rule that is watched wrongly shows in one of some hundred thousand. The smallest designs found so are kept as
cases of their own. `rivals_are_read_in_time` counts the readings worked out for 10 and for 40 rivals of five kinds.

**Depth.** A chain is followed for 64 levels, and past them it is unknown and says so: a claim with 63 steps beneath
it holds, and the next one up does not. A reading is kept with how many levels it needed, and answers only where as
many are left. One that met the bound answers for the levels it was asked with and no other, for how far beneath it
the bound was met does not say what it reads one level nearer. reflow2 hands a reading kept at one depth to an ask
at another, so past the bound its answer can depend on what was asked first; here it cannot, and the owner decided
that it stays so (2026-12-24).

So in a chain longer than the bound each claim walks its 64 levels again. The walk costs no reads: the evaluator
keeps each record and each list of links it has read, so that reading every claim of a chain costs nine reads a step
whatever its length, held by a test on 250 and 2,000 steps. The walks that go down to the ground, what fixes a
variable a step generalizes over and what a ruling rests on, are made once for a step and once for a ruling.

**What is kept, and for how long.** With the view, by `views::keep`, for its commit: the readings with nothing
counted as lost, whole questions that met the bound among them, and which records some step discharges, which is one
read of every step. A table's lock is never held while anything is worked out. The links and records read, and what
is read with records counted as lost, are kept by the one asker. A design whose count of steps is zero is asked for
none.

**Reading a whole line back** (2026-12-25), which `reasoning_report` answers with (`reports/reasoning_report.rs`).
The report judges nothing: every verdict in it is asked of this unit, in the same words `get_node` has, and a test
sets each claim of the captured designs beside its own record and beside every step that takes it up. What is worked
out here for it alone, in files of `reasoning/`:

| File | What it gives |
|---|---|
| `read_back.rs` | which claims are read, and in what order: from every claim nothing else of the reasoning rests on, or from the claim named, breadth first, 500 at most, and by id what was not read |
| `claim.rs` | one claim whole: its reading, its words, the steps that conclude it, what it argues for, its equivalents, its sources, what stands against it |
| `routes.rs` | the failed routes toward the claims read |
| `prediction_order.rs` | whether a prediction was written before its result, by the times this program recorded and never by a date somebody typed |
| `assumptions.rs` | what is assumed, where, and what discharges it |

What an accepted decision has withdrawn begins no line, is in no list of what is owed and is no failed route, by the
rule above; a step that rests on it still names it. The report is worked out whole, and `tools` cuts it to a page
and a size (`on_checks/reasoning_report.rs`): whole claims, the lists of the whole held to what is left, a claim
larger than the size as its head and its parts, each reason said once.

The map of a proof search is not carried (the owner's word). A step is written by `kinds`
([detailed design 6](06-kinds.md), "A step of a line of reasoning written whole"), which holds the
names of the rules and of the ways an assumption is held; which records carry both an intent and a delivery is said here,
and handed to it.

**A premise another design holds** (2026-12-25). It reads as it reads there, by a reading the call was handed beside
its view (`far.rs` of the crate; [detailed design 9](09-hub.md), "A premise another design holds"): it holds, fails
or is unknown as it does there, a claim that rests on it is no more proven than it is there, and what it holds only
under there is carried as a citation nobody verified here. A reference no reading was handed for is unknown, with
why. A write is handed readings of what it names as well (`FarReadings::naming`); one of those counts only where the
design read, with what the write has done to it, rests on the reference, so that a reading before the write and one
after it are each what a call of its own would give. The unit opens nothing and says which references to read
(`checks::far::references`), and what a record of this design reads for one in another
(`checks::far::read_for_another`).

What rests on such a reading is this call's and no other's, so where a call was handed any, what the paragraph above
says is kept with the view is kept with the readings instead, by the commit and the name, and goes when they do.

**What a change does to it.** `Reasoning::change` answers what happens to the lines of reasoning when the records
handed in no longer hold, which is the question to ask before an edit (2026-12-24, half of the second step). It
answers one value with seven parts, each left out when there is none of it, under the names and in the fields
reflow2's `propagate_from` serves them by:

- `inferences`: each step reached, with what the change does to the step (`weakened`, `unsupported`, `broken`,
  `unknown`), what the claim it concludes read before and is left with, the other steps that still hold that claim,
  those the change does not touch, and which of its premises are lost;
- `reasons_to_exist_lost` and `arguments_lost`: the requirements governed by a decision left without support, and the
  links whose `argued_by` names a claim left without it;
- `objections_returning`: the objections a lost reply had answered;
- `checks_gone_stale`: the checks run against a condition that no longer holds;
- `rulings_lost`: the owner's rulings on results that lose their force, with what of each was taken;
- `equivalents_reached`: what is recorded as equivalent to something the change touches, which does not move by it.

The walk goes in rounds, as reflow2's does. It reaches the steps that rest on what is lost, reads what they conclude
with everything lost so far, counts as lost each claim that held and holds no more, and goes on from there until a
round finds nothing. It stops where a claim stands on another line. A claim that holds only under an assumption that
was dropped is reached and not lost, so a step that discharges the assumption keeps what it concludes.

What counts nowhere is not in it: a withdrawn step is not reached, and a withdrawn reply, ruling, check, decision,
statement or requirement is not listed; nor is a requirement marked `dropped`, which every report reads as withdrawn.
`propagate_from` puts these parts in its reply under those names (since the fourth step).

**What a change costs.** From a seed that takes no part in a line of reasoning the walk goes nowhere: the seed is
asked for a few lists of its own links. What no link of a record says is read off the whole design, once for its
commit: which steps name it as their rule, which decisions rule on a result, and which links it argues for, so every
step and every link of three types. A design with no step reads no step. A walk reads each record and each list of
links once however many claims it asks about, held by tests that count reads: a change to every claim of a chain, on
100 and 500 steps, takes a number of reads that grows with the chain, and so it does where every claim has a second
route and somebody claims the ground. The list of steps is by its nature as long as what the change reaches. In a
chain that is at most the 64 levels of the bound, for a claim past them did not hold before.

**Its checks** are in the unit (`reasoning/tests/`), on stand-ins, since nothing outside the crate can name it: each
kind of premise, objections, replies and rulings, circles asked in every order, a chain past the bound on a thread
of two megabytes of stack, what was withdrawn, and delivery in part. Those that carry a case of reflow2's library
tests name it.
`every_step_and_every_ground_reads_as_reflow2_read_it` puts the unit's readings beside what reflow2 0.105.0 answered on
133 designs (docs/checks.md): all 735 steps whole, 790 records that claims rest on, eight checks' conditions and ten
arguments for a link, text for text. It names the 14 records that differ: 13 by the rule of delivery and one by a withdrawn
step. One named that no longer differs fails it too.
`every_change_does_to_the_reasoning_what_reflow2_said_it_does` does the same for a change: the 556 captured answers of
`propagate_from`, the seven parts whole. It names the 13 that differ. Eight are the rule of delivery, and each reads as
reflow2 read it once its links are said to cover the whole. One is a withdrawn step and one a withdrawn decision. Three
are changes in a chain longer than the bound, where reflow2's walk hands a reading kept at one depth to an ask at
another and says that claims past the bound held, which its own reading of the same steps, asked alone, gives as
unknown: the owner's third difference.

#### What one record says

`Reasoning::record_reading` takes a record and gives all it says of its part in a line of reasoning (the second of the
nine steps, one half of it). It serializes as reflow2's `get_node` serves the same: a part that does not apply is
absent, never empty or a stand-in. What a later step puts in a reply it so takes whole, without knowing its parts:

- `check_conditions` and `test_reading`, for a check;
- `inference_reading`, for a step;
- `reason_to_exist`, for a requirement that decisions govern: each with its owner's word, what its chain yields beside
  that word, and what the chain rests on. It says nothing of whether the requirement is delivered;
- `foundations` and `proof_status`, for a record that a step concludes. `foundations_and_proof` is one sentence, given
  when every foundation listed holds and no line to the claim does;
- `statement_reading`, for a record that says its kind of statement, and `failed_route`, for a route that failed.

`Reasoning::argument_for` reads the claim a link names in `argued_by`. A claim that holds only under something reads
`conditional` there, and one that holds through evidence `supported`: neither is said to hold.

**What a write turned refuted.** `turned_refuted` is handed the design before the write, the design after it, and what
the write changed. reflow2 watches the records a write itself objects to, so it misses a claim that a change further
off refutes: the reply to an objection withdrawn, the test an objection rests on run again. Here `reached_from` walks
from what changed to every record whose reading rests on it, over the design after the write. That is enough, though
the write may have taken links away: a reading that differs came by the same links, in both designs, as far as the
first record that did change, and both ends of a link that is gone count as changed. What no link says is looked up:
the steps that name a rule or what covers their cases, what a step discharges, now or before the write, the checks
whose record is at a place, now or before, and those whose criteria were locked. Two things are read of a changed
record itself and not of how it reads, so they are followed from it alone: what type a step's conclusion is, and
whether a step stands, which says of each record it takes up whether that is in a line of reasoning, and so a
condition of a check. Each record reached that something contradicts is read after the write, and those refuted are
read before it too, each through a `Reasoning` of its own that is handed no kept results, for what was kept is not
true of a batch that has changed. A hypothesis that its owner's ruling refutes is among them, though the result goes
against what was derived under it and not against it. A claim newly refuted by an objection comes with how to keep
both as an open dispute. One refuted by a ruling does not.

The table of links the walk follows has to go with the evaluator, so it is held to it, on designs drawn by chance with
budgets, functions, files, tests, governing decisions, findings and withdrawals around the argument:
`every_record_a_reading_asks_for_reaches_it` keeps the id of every record a reading asks for, and each of them must
reach what it was asked for, but for what is read of an assumption on the way to no ruling;
`what_a_write_turned_refuted_is_what_asking_everything_says` compares the answer with asking every record of the design
before the write and after it. `WALKED` draws others for both, and whoever changes the walk or a rule of the evaluator
draws some thousands. On 2026-12-25 the 300 of a usual run held, and 3,000 others showed what the walk still missed: a
step withdrawn that alone put a condition of a check in a line of reasoning. Then 6,000 of the first and 7,000 of the
second held.

**Where the differences show.** A claim that rests on a requirement delivered in part is not shown, and that
foundation reads unknown. A withdrawn step is on no way to the ground: a claim that only such a step concluded has no
foundations and no proof status, and is itself a foundation of what rests on it. An argument for a link is circular
when it rests on the requirement the link delivers and that holds on no other ground. Here that includes a function
that is only together with others all of the requirement, since each of them is needed; reflow2 takes any second
function for another ground. A budget or a criterion that was withdrawn is not said of a test. A withdrawn decision
that governs a requirement is still listed, as in reflow2: what rested on it has lost its reason.

**What it costs.** A record outside all reasoning costs at most three reads, and says nothing. The walks to the ground
give each record a number and read its links once for each asker, so that everything every claim and every step of a chain says
costs 17 reads a step at any length, the record's own read among them, held by a test on 125 and 1,000 steps. The
walk itself passes over the numbers of the whole chain for each claim, for each claim's foundations lie at its end. The
walks keep a list of their own, so no length of chain takes more stack.

**Its checks.** `every_record_says_what_reflow2_said_of_it` compares each part whole with what reflow2 answered for
1,936 records of the 133 designs, and fails where one of the two serves a part the other does not: 735 steps, 719
foundations, 712 proof statuses, 540 statements, 83 sentences on foundations and proof, 31 failed routes, 31 tests, 19
reasons to exist, eight checks' conditions, and 11 arguments for a link. It names the 26 parts, of 17 records, that
differ: 20 by the rule of delivery and six by a withdrawn step. No
captured answer holds what a write turned refuted; its tests carry the cases of reflow2's own server tests.

#### What a whole design owes on its reasoning

What is asked of all the reasoning at once, as values that no reply gives yet (the third of the nine steps):

- `Reasoning::debt` is what `loop_status` serves as `reasoning`: how many steps nobody has confirmed, premises
  nobody cited, claims shown and not proven, places where the reasoning is not as it says it is, and what has lost
  its reason, each with the first twenty ids. `ReasoningDebt::next` gives the lines said of it. A design with no
  step that stands has no debt, which is not a debt of nothing.
- `conclusion_does_not_follow`, `unconfirmed_reasoning` and `reasoning_not_as_stated` give the findings of those
  names. They are not in `gaps::ALL`: the next step puts them there.
- `single_points` gives each record that every line of a claim rests on, as the defect `single_point_of_failure`,
  and `is_no_defect` says which contradictions are the reasoning at work: an objection that is answered or conceded,
  that refutes, or that stands with its reason given. The checks for defects do not ask either yet.
- `delivered` says what delivers a requirement, by which way: functions, steps or pieces. The way is told because
  what a report says of a function, that it is built and checked, is not true of a step.
  `delivered_and_awaiting_word` lists the delivered requirements still `proposed`, and `comes_down_to` the functions
  and the checks beneath a delivery, through its steps and pieces, which is where a report must ask what the checks
  did not show.

**One pass, not a walk from each claim.** reflow2 walks down from every claim for most of these. Here each step is
read once, with what it concludes and takes up, and what lies far beneath a claim is found for all claims together:
up from the unconfirmed steps to all that rests on one, up from what another design withdrew, over the recorded
equivalences once to number the classes they make. The debt and the finding of what is not as stated are made of one
reading, kept for the commit.

What is still walked is walked for few: down from each step that discharges an assumption, from both ends of a
stated independence, and from each step that generalizes. For the single points a claim must be read again with a
record lost to know that it falls. Each record that the lines of some claim share is lost once, and every claim that
shares it is read then, so that what lies beneath them is read once for the record and not once for each claim.

**What it costs.** Timed in a release build with the machine to itself, on RocksDB, for the debt and the three
findings together: a chain of 500 steps takes 0.16 seconds, of 1,000 steps 0.35, and of 2,000 steps 0.75, and the
same where every claim says it is met. Nearly all of it is the rule of the 64 levels: a claim past them is worked
out over all of them again. With a second line to every claim, 4,000 steps, it is 1.3 seconds. The made-up design of
`load.py reasoning`, with its long chain and its circles, takes 0.86. The dearest are a design of 2,000 steps each
of which generalizes over a variable, 3.0 seconds, and one of 2,000 each of which states an independence, 5.9, since
each of those is a walk of its own. The single points take under a millisecond where no claim has two lines, and 1.2
seconds on 2,000 steps in ladders 60 rungs high, in which every claim has two lines and shares all that lies beneath
it. No test times anything: the reads are counted, on 80 and 400 steps, and grow with the chain. A design with no
step is asked for nothing at all.

**Where the differences show.** A withdrawn step, premise, claim or check, and a requirement marked `dropped`,
are in no count and no list. A design whose every step was withdrawn has no debt. A claim that only a withdrawn step
concluded is a premise nobody cited. A claim past the 64 steps is unknown in all of them, so it is in no count of
what is shown.

**Its checks.** `a_whole_design_owes_what_reflow2_said_it_did` holds it to what reflow2 answered on the 133 designs:
126 debts field for field and their 162 lines, 197 findings and four single points, each whole with its id, which
253 contradictions are left as defects, by their text, since two claims that object to each other share an id, how
many requirements are delivered, and which is the first that is not. It names
the 38 parts, in six designs, that differ: 18 by the rule of delivery, 14 by what is withdrawn or dropped, two by
both, and four by the bound of 64 levels. That the passes find what each record says of itself when it is read alone
is held on the same designs.

### As built, build 5 of 8

Built in parts, one pull request each, every check compared with reflow2 0.105.0 (the plan is on build 5's record
in the design).

**The groundwork (first part, 2026-12-12).** `names.rs` holds reflow2's 74 finding names, generated from
`GapSource::as_str` and `is_aggregate` (18 count a whole population); `finding.rs` the finding, its id (FNV-1a), the
ids of the records that acknowledge it and that record it was asked, reflow2's order and its post-pass for findings
with a shared cause; `size.rs` the cutting to size; `check.rs` the `Check` trait (its name, the names it raises, the
shared results it needs, the record types it applies when, and `run`); `shared.rs` one run's shared results (the
population, read from `views`' counts, and whether the design is a line of reasoning); `not_computed.rs` reflow2's
entry for what was not computed, which here can also name a single check (`why` `failed`); and `run.rs` the run: the
checks in order, each asking first whether the call was stopped or its time used, a stopped or failed check named
and the rest carried on, a storage failure failing the run, then the acknowledged findings set apart. The finding
set kept with the view comes with the first report served (`detect_gaps`), with the region.

The first check is phase coverage (six findings about the whole design). Two of reflow2's sentences name tools
flo2-core does not keep, and are said otherwise, each a row of interface 10, section 8: the note on findings with a
shared cause names `allocate` as a `draw_edges` item, and the note of a list cut to size no longer points to
`design_regions`.

**How each check is compared.** `crates/tools/tests/reflow2_findings.rs` imports designs made for the purpose, each
as reflow2 0.105.0 exported it, runs the checks brought over so far, and compares the open findings with reflow2's
`detect_gaps` reply on the same design, row for row, on the names the checks here raise; reflow2's words that
flo2-core says otherwise are applied to its rows first (the list `findings` of
`crates/tools/tests/shared/said_otherwise.json`, the one place those words are kept). `tools/compare-findings.py`
does the same, from the same file, on any export file through `crates/tools/examples/findings.rs`, printing counts
only, so it runs on flo2.io's real designs from the nightly backup as the round trip did (decided 2026-12-06). On
the backup of 04:13 UTC on 2026-12-12 (82 designs), phase coverage found 89 findings in 47 designs, each equal to reflow2's row for row and in
the same order, with nothing left uncomputed.

**`propagate_from` (second part, 2026-12-12).** `reports/propagate/` holds the walk and the tool's reading of it:
`direction.rs`, reflow2's table of the 21 link types a change crosses and which way, the five risk links, and the
schema's inference links, walked both ways; `walk.rs`, the walk in reflow2's steps, with its pruning rules along a line
of reasoning, the ranking, which design each row is and where the change goes on, a change carried on from another
design (`arriving_from`) and a recorded change's seeds; `pins.rs`, this design's pins of others,
which `kinds` reads since 2026-12-22 (its `common/pin.rs`); `radius.rs`, the
reply's rows and reflow2's summary of them; `redo.rs`, the redo list; and `stale_wording.rs`, the links whose notes
still use words a changed record dropped since its latest snapshot, read beside one recorded change's spread. The
handler, `tools/src/on_checks/propagate.rs`, is reflow2's: the three ways in, the summary unless `full`, pages of
`impacted`, and the reply held to its size by whole rows.

reflow2 builds a record's links from one scan of its links keyed (from, type, to): out of a record by type then the
record at the other end, into it by the record at the other end then type. `views` keeps links into a record by type
first, so the walk sorts each record's links itself; the first path found to a record, and the link it names, are
then reflow2's. `crates/tools/tests/reflow2_propagate.rs` imports five designs reflow2 0.105.0 made for the purpose
and compares 59 replies, refusals and replies held to a small size among them, field for field; five of reflow2's
carry the reasoning fields, which are left out of the comparison (interface 10, section 8). On the backup of 04:13
UTC on 2026-12-12 (82 designs), 8,781 calls asked of both programs over stdio (each of 30 records alone, in summary,
in full and to depth 2; pairs; replies held to their default and to a small size; pages; up to three recorded changes
alone and among other seeds; a change carried on from each design a pin names, and from none), 8,560 answered the
same, field for field. The other 221 are replies held to a size, each where reflow2's reply carried the reasoning
fields: with room spent on them it holds back more rows and shortens more sentences. Asked with room for everything,
every walk, every redo list and every recorded change's stale wording was the same.

**Thirteen gap checks, from unsatisfied requirements to the unit sweep (third part, 2026-12-12).** One unit each in
`gaps/`, after phase coverage and in reflow2's order: `unsatisfied_requirements`, `unmotivated_capabilities`,
`possible_duplicates`, `suspected_duplicate_edges`, `unallocated_capabilities`, `unallocated_components`,
`quality_target_unstated`, `unrealized_capabilities`, `unverified_capabilities`, `unverified_enforced_rules`,
`compliance_gaps`, `artifact_standard` and `unit_sweep`, raising 18 of the names. What several read is in
`gaps/common.rs`, carried with them from reflow2's other files: whether an accepted ruling parks a record, whether a
step of reasoning concludes it, whether a passing check verifies it, the records under an open deferral, and the
pairs recorded equivalent (`equivalence.rs`'s `equivalent_pairs`, the one helper of that file a check needs).
Where reflow2's words point to a tool, the sentence is said otherwise or left out, each a row of interface 10,
section 8: `complies_with`, `violates_rule` and `constrains` are named as `draw_edges` items, a standard is recorded
with `create_node`, the sentence on `propose_allocation` and `evaluate_allocation` is left out, and a violation is
triaged by drawing its link again with `create_edge` (the owner's word of 2026-12-12). reflow2's `detect_gaps` marks
the rows of eleven names `parks: true`; the mark is the tool's, so the comparisons check it and take it off, and it
comes with `detect_gaps`.

`crates/tools/tests/reflow2_findings.rs` compares them on 28 more designs made to reach each branch (154 of
reflow2's rows), and on part 1's ten (36 rows, now that more names are raised), field for field and in place. On
the backup of 04:13 UTC on 2026-12-12 (82 designs), the fourteen checks found 1,543 findings in 63 designs, each
equal to reflow2's in place, with nothing left uncomputed. Two findings can share an id, one pair being found by
both duplicate checks, so `tools/compare-findings.py` now compares rows in place as well as by id.

**Fifteen gap checks, from quantity provenance to interface pairing (fourth part, 2026-12-12).** One unit each in
`gaps/`, after the unit sweep and in reflow2's order: `quantity_provenance`, `closure_criterion`,
`published_surface_carries_no_intent`, `encoding_undecided`, `repo_know_how`, `failing_verifications`,
`blocked_verifications`, `criteria_changed_after_data`, `unresolved_drift`, `unreleased_components`,
`releases_without_epoch`, `releases_without_manifest`, `status_contradictions`, `understated_statuses` and
`interface_pairing`, raising 18 more of the names. Quantity provenance carries `closure.rs`'s sweep with it. What a
statistical test's criteria read is in `gaps/hypothesis.rs`, only what the check needs of reflow2's `hypothesis.rs`
(the record and the lock themselves are read by `kinds::verification::hypothesis_test` since 2026-12-25): the lock
taken when the data were attached, the test's own criteria when its record reads, and each record the lock names; a
record of a type the schema does not know reads as absent, as in reflow2. How built a component reads is `kinds`'
`ComponentBuild`, the reading `get_node` serves, made of what `checks` has read. Where reflow2's words point to a
tool, the sentence is said otherwise or left out, each a row of interface 10, section 8: `constrains`, `documents`
and `deploy_to` are named as `draw_edges` items; a requirement is marked published, a rule's steps set and a
component's status moved with `create_node`; the sentences naming `closure_report` and `reconcile_artifacts` are
left out until each is served, and the names-only-served check fails then so that they are put back (those naming
`closure_report` went back with step 9); and the words for `export_surface`, `set_requirement_designation`,
`add_design_rule`, `ci-gate`, `release_report`, the establish-taxonomy skill, `reconcile_deployment` and
`reconcile_verification` are said otherwise or left out. The owner's word of 2026-12-12 settled four of these: the
published-surface, conventions and manifest findings' words, and holding the `closure_report` sentence.

`crates/tools/tests/reflow2_findings.rs` compares them on 29 more designs made to reach each branch (200 of
reflow2's rows), and on the earlier parts' designs (37 and 167 rows, now that more names are raised). On the backup of
04:13 UTC on 2026-12-12 (82 designs), the twenty-nine checks found 1,794 findings in 67 designs, each
equal to reflow2's in place, with nothing left uncomputed.

**Nineteen gap checks, from undeclared seams to incomplete published contracts (fifth part, 2026-12-13).** One unit
each in `gaps/`, after interface pairing and in reflow2's order: `undeclared_seams`, `declining_dimensions`,
`hierarchy_gaps`, `undecided_decision_points`, `unreviewed_ideas`, `unlinked_intent`, `unvalidated_capabilities`,
`kpp_violations`, `decomposition_coverage`, `change_axis_unstated`, `fix_without_recorded_cause`,
`defect_overtaken_by_change`, `open_breaches`, `decision_overtaken_by_promotion`, `settled_decision_named_open`,
`prohibitions_in_prose`, `internal_only_delivery`, `unverified_published_contracts` and
`incomplete_published_contracts`, raising 27 more of the names; with them all 48 gap checks of choice C1 are here.
Three private units carry what several of them read: `gaps/budget.rs`, the verdict of reflow2's `budget_report` and
`worst_path` that the key performance parameter and open breaches checks read, without the notes the report explains
itself with (the owner's word of 2026-12-13); `gaps/delivery.rs`, whether a requirement is delivered, read through
its satisfying and decomposing links only, which was choice C1's named difference until 2026-12-24, when it came to
read the steps too, and is read by decomposition coverage and decisions overtaken by a promotion, the two gap checks
C1 names; and `gaps/fix_sweep.rs`, the changes that may have fixed a defect, with those an acknowledgement judged
not to be its fix. The open breaches check leaves alone the defects the defect-overtaken check asks about, as
reflow2's does, by reading that check's findings. The ladder of levels is `kinds`' own (`spine::ladder_of`, handed
the Projects), and a name still reading as open is `kinds`' `name_leads_with_open`. Where reflow2's words point to a
tool, the sentence is said otherwise, each a row of interface 10, section 8: `provides`, `consumes`, `contains`,
`invalidates` and `constrains` are named as `draw_edges` items; an interface, an artifact's audience and an
interface's designation and agreement axes are set with `create_node`; a decision point is settled with
`set_decision_status` and OBSOLETES drawn with `review_relations`; intent is linked with `review_relations` alone; a
must-fix rule violation is written again with `create_edge`; the breach evidence says "the budget of" for
`budget_report`; and `what_next` was left out until it was served, and put back then (step 8). The owner's word of
2026-12-13 settled four of these: carrying the budget verdict, the decision-point and linked-intent words, and the
rule-violation words.

`crates/tools/tests/reflow2_findings.rs` compares them on 27 more designs made to reach each branch (266 of reflow2's
rows), and on the earlier parts' designs (37, 177 and 216 rows, now that more names are raised). On the backup of
04:16 UTC on 2026-12-13 (82 designs), the forty-eight checks found 2,755 findings in 68 designs, each equal to
reflow2's in place, with nothing left uncomputed.

**`detect_gaps`, `acknowledge_gaps` and `gap_to_prompt` (step 6, 2026-12-13).** `reports/gaps.rs` holds the region
(the seed's contained records, the reasoning a Project holds, and `propagate_from`'s walk without its ranking,
`reports::propagate::reached`), the scoped reply with reflow2's counts and notes, the eleven parking readers and the
parking sentence. The handlers are `tools`' `on_checks/gaps.rs`. The two writes run the checks on the commit their
batch writes over (`graph`'s batch now hands that view out, interface 3) and write through `kinds`: the decision
unit's `acknowledge::record_acknowledgement` and the question unit's `record_put_for_finding`, as reflow2's
`acknowledge_gap_by` and `record_asked_question` write. A refusal can now carry data beside its words, as reflow2's
does (`reason: gap_closed`, interface 7). Every check runs on each call: the finding set kept with the view is not
built yet. On the owner's word of 2026-12-13: an acknowledgement naming nobody is recorded with reflow2's note on a
person's own machine, and its refusal when served for others came with build 7 (interface 13 corrected); the
parking sentence leaves out `swept.parked`, a field of `detect_defects`, which is not kept, and held its clause on
`closure_report` until that tool was served (step 9); the read limits of the questions `checks` asks of `kinds` came with
step 11 (interface 13, section 8). `crates/tools/tests/reflow2_gaps.rs` makes reflow2's 86 calls on five designs made for the purpose
(regions of two projects at four depths and three budgets, acknowledgements and questions in every case reflow2
distinguishes) and answers each as reflow2 did, but for the named differences of interface 10, section 8.
On the backup of 04:16 UTC on 2026-12-13 (82 designs), every Project and Component, 1,334 seeds in all, was asked
at depth 2 on both sides (`tools/compare-regions.py`, counts only): each region was the size of reflow2's and held
the same findings in the same order, with nothing left uncomputed (the owner's word of 2026-12-13).

**The defect checks, part 1 (step 7, 2026-12-13).** `defects/` holds seven of reflow2's eleven kinds, in its order:
dangling references (of a record and of a link), stored items the schema refuses, untriaged reports, orphans,
contradictions, duplicates and set-ups nothing followed through. The four that read the design's networks are part 2 (the
owner's word of 2026-12-13). A
defect check is a `DefectCheck`, and its finding is a `Defect`, with reflow2's fields; `run_defects` runs them as
`run_checks` runs the gap checks (a check stopped, out of time or failed is named under `defects` and the rest go on),
then marks the records each defect shares with others of its kind and sorts by id; `open` sets the acknowledged apart
by the same `decision:ack:` record a finding's acknowledgement is. The shared results gained the type of every record
by id (reflow2's index), read by six of the seven. The stored-item recheck is carried now (the owner's word of
2026-12-13): each record and link is judged by the schema's own checks after the widening an import gives it; the
import already stores the older author link and link type in their newer forms, so those two steps of reflow2's
preparation find nothing here, and a link from a record to itself is not judged, as reflow2's recheck does not judge
it. The widening, the reader of record-naming properties and the replacement hints, which `graph`, `kinds` and
`exchange` each held a copy of, are now `schema`'s `hints.rs`, read by all four (detailed design 2). A contradiction
between records of which either is in a line of reasoning (a step concludes it, it is a premise of one, or it is a
statement) and whose link states its reason is left alone, as reflow2 leaves it, without the evaluator; what the
evaluator itself decides (a standing refutation, an attack that does not stand) was the named difference of
2026-12-03, and is asked of it since 2026-12-24. `crates/tools/tests/reflow2_defects.rs` compares the open defects
with reflow2's `detect_defects` on four designs made to reach each branch, some through an edited export for what
reflow2's writes refuse (37 rows of these kinds). On the backup of 04:16 UTC on 2026-12-13 (82 designs),
`tools/compare-defects.py` (counts only) found all 344 of reflow2's open defects of these kinds, equal field for
field, and one more, explained: a set-up whose requirement reflow2 counts as delivered through a line of reasoning
(choice C1). reflow2 shortens its rows' words to fit the reply's budget, so the comparison asks it for room for
everything.

**The defect checks, part 2 (step 7, 2026-12-13).** The four that read the design's networks complete `defects/`:
islands (`unthreaded_cluster`, once the design has a Component, leaving out an island a containment link joins to
the main body or one of parked ideas only), single points of failure, loops of dependency and dead ends. Islands and
dead ends read the design network `views` keeps. A single point of failure is measured on the network of a design's
parts (`kinds`' `part_network_definition`: Component, Interface, Resource, Environment and the files that make them),
built on each run and not kept (the owner's choice of 2026-12-13), asked of the kept results (`Kept::network_by`;
detailed design 4). A loop is found on who depends on whom, through DEPENDS_ON or a contract one provides and
the other consumes. `defects/structure.rs` holds the walks, ported step for step from reflow2's `graphalg`
(the groups of a network, the records whose loss cuts it, the groups that reach each other, the first cycle a walk
meets), because which cycle names a loop, and so its words, follows the order each walk takes. A single point of a
line of reasoning is the evaluator's (decided 2026-12-03; here since 2026-12-24, with the words that say which
claims rest on it). `crates/tools/tests/reflow2_defects.rs` now compares all
eleven kinds on eight designs (76 rows); four reach every branch of these four (islands that tie the body's size,
contained, parked or mixed; a contract left alone for being a library or data medium, a part that provides only such
contracts, a file that cuts; loops through one contract, two foundation contracts, two run-time ones, direct links,
mixed, and a part depending on itself). reflow2 sends a kind's repair once when its rows share it; a row that offers a
fix never has one, so the comparisons put the kind's repair back only on a row that offers none. On the backup of
04:16 UTC on 2026-12-13 (82 designs), `tools/compare-defects.py` found 1,204 of reflow2's 1,213 open defects equal
field for field; the other nine are single points of a line of reasoning, and flo2-core's one more is part 1's
explained set-up, so nothing differs unexplained.

**Three of the other reports, step 8 part 1 (2026-12-13).** `reports/what_next.rs` ranks the open decisions into
reflow2's four bands (marked by an approver, ranked by score, one unexplored, and the accepted decisions shaping the
most of the live design), with its score and words; a decision an accepted decision has withdrawn is in none of them
and counts toward nothing, the count that picks the unexplored decision included (choice C6, extended by the owner on
2026-12-13). The approver link is read by `kinds`' `authored_roles` and `role_via`, now public, and `loop_status` will
read its assigned decisions the same way. `reports/unclaimed.rs` finds the open findings the named changes reached
through the records they changed, and `reports/questions.rs` the questions still open, whole or for one person, with
the open findings read from the gap checks less the acknowledged ones. `what_next` and `unclaimed_findings` are served;
`open_questions` is served with `loop_status` in part 2, because its empty answer reads `loop_status` to say whether
anything else is owed. `crates/tools/tests/reflow2_next.rs` replays six designs reflow2 answered (32 answers of the two
served tools, and six question lists and refusals read from `checks`), with the withdrawn decisions' design compared
to reflow2's answer on the same design without them. On the backup of 04:16 UTC on 2026-12-13 (82 designs),
`tools/compare-next.py` found every `unclaimed_findings` answer (5,716 recorded changes, 1,117 candidates) and every
list of open questions, whole and for each of 293 contributors, equal to reflow2's; of 164 `what_next` answers, 142
are equal, and the other 22, on designs holding withdrawn decisions, are what reflow2 answers once those decisions are
removed, so nothing differs unexplained.

**`loop_status` and `open_questions`, step 8 part 2 (2026-12-13).** `reports/loop_status.rs` gives reflow2's report:
the floor, always, then the five sections in its order, each only while the call's time is left, a section not worked
out named in `not_computed` with its counts null. Its pieces are a module each under `reports/loop_status/`: the
follow-ups (`follow_ups.rs`), the repairs (`repair.rs`), the kept outputs owed a re-run and what rests on them
(`owed.rs`, reading the redo list's links), the open increments (`open_increments.rs`), the record a check keeps of a
run (`kept_record.rs`), every check with when it last ran and its digest (`recency.rs`), the confirmation ledger's
count (`confirm.rs`), whether a real result ever came back (`loop_closure.rs`), what awaits an owner's word
(`awaiting.rs`) and the lens (`lens.rs`); the deferrals and the open breaches are the gap checks' own, made public.
The reasoning section is a fixed reading, `{steps, note}`, on a design that holds steps and absent on one that holds
none (choice C5, and the owner's word of 2026-12-13; since 2026-12-24 it is what the reasoning owes, reflow2's own).
The handler adds the checks' digest, `served_by` with the program's version and whether its file was replaced
(`host` reads the kernel's mark on each call; choice C4), the caller's counts of its calls before this one, the
lens and the time block, then holds the reply to its size; the other blocks of reflow2's reply are not carried
(interface 10, section 8). `callpath` hands every handler the call's arrival, the counts, whether the design is
served for reading only, the seat and the program's state, read once per call (`Given::session`); `time_budget_ms`
stays among `loop_status`' own arguments. `open_questions` is served with it: an empty answer says, from the same
report under the same time, whether anything else is owed. `crates/tools/tests/reflow2_loop_status.rs` replays five
designs reflow2 answered (exported with their creation stamps, which the open increments order changes by): 32
answers equal to reflow2's once the named differences are applied, 9 held to a size equal in their counts and lists'
lengths, and 7 refusals in reflow2's words; on the design holding a step of reasoning, reflow2's finding about it
and the requirement it reads as delivered through the step are taken off its answer (choice C1).
`crates/tools/tests/reflow2_next.rs` now compares part 1's nine `open_questions` answers whole, from the served
tool. On the backup of 04:16 UTC on 2026-12-13 (82 designs), `tools/compare-loop.py` asked both for the whole loop
and for each contributor, 375 answers, with all the time and room they asked for, and neither left a section
uncomputed: 141 are equal to reflow2's; 138 differ only in the lines reflow2 appends to `next` for its findings on
other designs, which flo2-core does not carry, every other field equal; and the 96 on the 26 designs holding steps
of reasoning differ only where the evaluator reads (the gaps and defects it raises and what it reads as delivered,
and the `clean`, scope and lines that follow from them; choice C1). Nothing differs unexplained.

**`graph_report`, step 9 part 1 (2026-12-14).** `reports/graph_report.rs` gives reflow2's report: what the design
holds, its open gaps and defects with the gaps to look at first, every check with when it last ran, and the open
increments, with a module each under `reports/graph_report/` for how the functions are spread over the parts
(`allocation.rs`), how much is confirmed, checked, built and delivered (`coverage.rs`), the files that hold several
things the design keeps apart (`granularity.rs`), where the design sits between function and structure
(`maturity.rs`), the links that join distant parts (`surprises.rs`) and the document a person reads (`markdown.rs`).
`communities.rs` is reflow2's Leiden, step for step, because which community a record lands in follows the order
each step takes; no step is random. Every gap and defect check runs to the end, as reflow2's report takes no time
limit, and a check that fails is named under `not_computed` in place of failing the call (interface 10, section 8).
The handler adds the checks' digest in place of the whole list unless it is asked for, the open increments by id
unless asked for, and `served_by` as `loop_status` gives it; what reflow2 reads of a saved copy is not carried
(choice C4). `loop_status`' two pointers to `graph_report` went back with it.
`crates/tools/tests/reflow2_graph_report.rs` replays four designs reflow2 answered: 20 answers equal to reflow2's
once the named differences are applied, 8 documents equal, 8 held to a size equal in their counts and lists'
lengths, and 12 refusals in reflow2's words. On the backup of 04:15 UTC on 2026-12-14 (83 designs),
`tools/compare-graph.py` asked both for the report as it comes, with everything it can list, and as the document,
249 answers: 170 are equal to reflow2's; 78, on the 26 designs holding steps of reasoning, differ only where the
evaluator reads (the gaps and defects it raises and what it reads as delivered; choice C1); and one differs only in
the last digit of `allocation.modularity`, where reflow2's own number moves between its own calls on one design
(interface 10, section 8). Nothing differs unexplained.

**`closure_report` and `arrival_delta`, step 9 parts 2 and 3 (2026-12-14).** `reports/closure.rs` reads the five
legs twice, for the build and for the design, against the criterion the design's first project declares one on
(`closure_legs` and `closure_threshold`): traceability from the delivery line's own reading and, for the design,
from a capability allocated to a part with a check planned; budgets from `gaps/budget.rs`, with the declared margin,
and measured numbers for the build; seams from the seam sets the undeclared-seams check reads; decisions from what
is scheduled for a planned increment under a decision still proposed; provenance from the sweep the
quantity-provenance check makes. With no criterion the legs are shown and no verdict is given; a leg the criterion
counts with nothing to run on does not close it. The sentences the findings held back until this tool was served are
back (interface 10, section 8), and the names-only-served check's two entries for them are gone.
`reports/arrival.rs` reads a moment's plan from `kinds`' two readers, the ones a delete of a schedule is held to:
the baseline is the moment's first snapshot, or what is scheduled now when the plan never moved, every later
snapshot is the trail, and each item of the baseline reads delivered, deferred, discontinued or outstanding. It
refuses an id that names nothing and a record that is neither an increment nor a release, in reflow2's words. One
note names `create_node` where reflow2 names a tool that is not kept, and the reason a path budget cannot be judged
names `depends_on` as a `draw_edges` item (interface 10, section 8). Neither tool takes a time limit, and neither
reply is held to a size, as in reflow2. `crates/tools/tests/reflow2_closure_and_arrival.rs` replays 34 designs
reflow2 answered, made for the purpose (every leg closing and not, a criterion at four thresholds, a leg with
nothing to run on, one design for each sentence a hole says, a plan that moved, with questions, a release and an
increment set aside, and a release held under an id that begins with a pinned design's id): 35 closure reports and
10 arrival comparisons equal to reflow2's once the named differences are applied, 5 refusals in reflow2's words, and
the one call reflow2 refuses as aimed at the pinned design, answered here on the release the design holds.
`tools/compare-closure.py` sets both beside reflow2 on any export and prints counts only; on the 137 designs of the
repository's captures, as they are and again with a criterion of all five legs at 60 declared on each, 135 closure
reports, 54 arrival comparisons and 227 refusals are equal and the one call aimed at a pinned design is answered
here, but for the two designs holding steps of reasoning, which differ only in what the traceability leg reads as
delivered (choice C1). On the 83 designs of the same backup, each way: 68 closure reports are equal and the 15 on
designs holding steps of reasoning differ only in that leg; 990 arrival comparisons and 159 refusals are equal; and
2 arrival comparisons, both on one design, are refused by reflow2 and answered here. Found with the root-cause
steps, on counts and the shape of reflow2's sentence alone: that design pins another at a server and holds two
releases under ids that begin with the pinned design's id and a colon; reflow2 reads such an id as a call aimed at
the pinned design, for every tool and whether or not the design holds the record (its `service/tracked.rs`), and
with no export file to read it refuses. The routing was not carried here, so the release was read; the comparison
counts it apart as `aimed_at_a_pin`, and the capture's last design pins it. Nothing differs unexplained. Since
2026-12-22 (build 8, step 12) the program aims such a call as reflow2 does, on a person's own machine, before the
handler (detailed design 12, "A design that pins others"); the replay of these captures calls the handler itself, and
still reads the release. Sent with `member` as null, the call reads the record this design holds, in both programs.

**Step 15, the choices in doubt and the repairs (2026-12-15).** `reports/doubt.rs` and `reports/repair.rs` are
reflow2's `doubt.rs` and `repair.rs`, with its words and its field names; `tools` serves them as `choices_in_doubt`
and `repair_report`, the 61st and 62nd tools served, both reading tools.

`choices_in_doubt` gathers the bad news a design holds: a check whose last compared run failed, or else one
recorded failing; a drift event not resolved, once for each record it depends on; and a defect finding that is
not closed and names its subject. A withdrawn check is no news, and neither is a drift or a finding about a record
that was withdrawn or dropped; nothing is walked through such a record (the owner's word of 2026-12-23, built the day
after; reflow2 reads them all). Each piece of news is walked up from the record it is about, two links at most,
along what verifies, realizes, satisfies, is allocated to or depends on, in that order; wherever the walk stands on
a record governed by an accepted decision, the news is listed under that decision with the path that led there. A
decision that is proposed, rejected or superseded is passed over. The reply lists the decisions in id order, each
with its news in the order found and `held_up`, the checks under it that a real run found passing and nobody
withdrew, counted on every read and never stored; then what each piece of news says, stated once; how many pieces of
each kind were found; and the news that reached no accepted decision. There is no threshold and no ranking, and
nothing is re-opened: that is the owner's act. Its note says which empty an empty answer is. The reply is held to
the size asked with the cutting reflow2 uses for it, which shortens lists and names `get_node` for a record in full.

`repair_report` reads the live changes whose type is a repair (a defect fix or a test-failure fix; a change an
accepted decision withdrew is not counted) and counts them by what each author said: the cause corrected, a symptom
contained, or nothing, and of those that said nothing, how many gave their reason after the fact. Each containment
is listed, in id order, with the fix it stands in for, or with reflow2's words where none was recorded. Its note
has four readings: nothing to examine; nobody has said; a floor and not a total; and a complete total. It takes no
argument and its reply is not cut to size. `loop_status`' repairs line, which carries its two counts, points to it
again in reflow2's words, and `add_change_event`'s description of `repair` names it again (interface 10, section 8).

What each reads (as built; `crates/host/tests/reads_do_not_grow.rs` holds each to the same number of stored items
at 1,000 and at 10,000 records, set with step 11): `repair_report` reads the changes once.
`choices_in_doubt` reads the checks, the drift events and the findings once each; for each drift event its
dependencies, and for each finding its closing links; from each piece of news five kinds of link at each record the
walk reaches within two links, and the decisions that govern each; and for each decision listed, what it governs
and the checks of those. Neither reads more because the design holds more of any other type
(`crates/host/tests/reads_do_not_grow.rs`).

`crates/tools/tests/reflow2_doubt_and_repair.rs` replays eight designs reflow2 answered, made for the purpose
(repairs labelled every way, withdrawn and not; bad news of every kind reaching choices by every road, and failing
to): 8 repair reports and 13 answers on the choices in doubt equal to reflow2's field for field, at four reply
sizes, and 5 refusals in reflow2's words. No difference from reflow2 shows in a reply. Two more tests join the
tools: a failed run recorded through `reconcile_verification` puts the choice above its check in doubt until a run
passes, and a repair labelled through `add_change_event` is counted and its patch listed. A last test holds the
shapes only an import brings (an empty name, a finding whose subject is gone or empty, a finding with neither a
name nor a statement): reflow2 made no such design to answer on, so what is expected there is read from its source.
**All of build 5 on real designs (2026-12-15).** With every tool of build 5 served, each comparison was made again
on the 83 designs of flo2.io's backup of 04:14 UTC on 2026-12-15, on the laptop, counts only:

| Compared | With | On the 83 designs |
|---|---|---|
| the open findings of `detect_gaps` | `tools/compare-findings.py` | 2,955 rows on each side, none unequal, none on one side only, in reflow2's order on every design |
| `detect_gaps` with a region | `tools/compare-regions.py`, depth 2 | 1,385 seeds (every Project and Component): each region the size of reflow2's, with the same findings |
| the defects | `tools/compare-defects.py` | 1,224 of reflow2's 1,233 equal field for field; the other 9 are single points of failure in a line of reasoning (the evaluator, not carried); flo2-core's one more is part 1's explained set-up |
| `loop_status` | `tools/compare-loop.py` | 378 answers: 144 equal, 138 differing only in the blocks on other designs, 96 only where the evaluator reads |
| `what_next`, `unclaimed_findings`, the open questions | `tools/compare-next.py` | `what_next`: 142 answers equal and 24 equal to reflow2's answer without the withdrawn decisions; `unclaimed_findings`: 83 equal (5,812 recorded changes, 1,136 candidates); the open questions: 83 equal, and 295 asked of one contributor equal |
| `graph_report` | `tools/compare-graph.py` | 249 answers: 170 equal, 78 differing only where the evaluator reads (choice C1), 1 only in the last digit of the modularity |
| `closure_report`, `arrival_delta` | `tools/compare-closure.py`, as the designs are and again with a criterion declared | each way: 68 closure reports equal and 15 differing only in the traceability leg on designs holding steps of reasoning; 991 arrival comparisons and 159 refusals equal; 2 calls aimed at a pinned design |
| `repair_report`, `choices_in_doubt`, `coverage_report`, `reconcile_artifacts`, `reconcile_verification` | `tools/compare-served.py`, through the program itself | 830 calls: 786 replies equal whole, and 44 refusals in the same words (the 22 designs holding no registered file send `reconcile_artifacts` an empty list, which both refuse) |

Nothing differs unexplained, and nothing was left uncomputed. For the last row the outside's evidence is made up
from the design itself, the same for both programs, and nothing is recorded: for every registered file in turn its
recorded checksum, another checksum, gone, and not measured (3,849 files); for every check in turn passed, failed,
skipped and blocked (1,731 checks), by check, as a complete run and by test file; and a sweep of every second
registered location with three paths nothing claims.

The first run of that day reported 68 unequal findings and 164 differing `graph_report` answers that were none of
flo2-core's. Found with the root-cause steps, on designs made for the purpose: the scripts kept their own copies of
reflow2's words that flo2-core says otherwise, beside the copies the tests kept, and steps 13 to 16, which put back
the sentences held until their tools were served, changed the tests' copies only; the tests run on every change,
and the scripts only when somebody compares real designs. The words are now kept once, in
`crates/tools/tests/shared/said_otherwise.json`, which the tests and the scripts both read, and
`crates/tools/tests/said_otherwise_one_place.rs` fails when a script holds words of its own. With the one list, the
numbers above came on the second run. What the test does not hold: the scripts' other constants (the names of
fields left out of a comparison, the names of the checks whose rows carry a parking mark) are still written in
each script.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| C1 | Which checks come over (interface 6, section 8, not decided) | every gap and defect check reflow2 runs, minus those that need the evaluator (decided 2026-12-03); also leave out the two whose helpers live in files not carried; also leave out checks about kinds of record no kept tool makes | **All 48 gap checks that do not need the evaluator, and every defect check, minus the parts that need it. The two whose helpers sit in files not carried (duplicate links, and a check's criteria changed after its data) come over with those helpers, about 180 lines that read links and nothing more. The two gap checks and the "awaits your word" list that count a requirement as delivered through a line of reasoning count it through its satisfying and decomposing links only**, a named difference. **Until 2026-12-24, when the evaluator came: since then all 51 gap checks are here, and what a step concludes is counted as delivered where its step holds** | `create_node` and an import can make a record of any kind, so no kind is out of reach of a kept tool, and every check a design's records can raise is one the acceptance check can compare. The two helpers are plain link reads that happen to live in files whose other contents need the evaluator. The three reasoning gap checks were left out on 2026-12-03 |
| C2 | The region of `detect_gaps` asked for one part of a design | reflow2's call of `propagate_from`, which also works out the centrality of the whole design to rank rows the region never uses; the same walk, with no ranking | **The same walk, with no ranking** | It returns the same set of records, so the same findings; the centrality is the costliest result `views` keeps (choice V5) |
| C3 | How the three writes go through `kinds` | through the public constructors (`add_decision`, `ask_question`); through a function of each unit that writes what reflow2 writes | **A function of each unit, writing exactly what reflow2 writes** | reflow2 writes these with fixed ids made from the finding's id, and without the near-match check or the arguments of the public tools; going through `add_decision` would change the ids and add refusals reflow2 does not have, and an acknowledgement made in reflow2 must still close its finding after an import (interface 6, section 9) |
| C4 | What `loop_status` and `graph_report` read outside the design | carry reflow2's reads (the project's files measured, the person's own agent settings for the session-end nudge, other designs' export files, the state of the saved copy, the running program's file date); none in `checks` | **None in `checks`.** The version of the running program and whether it is stale come from `host` through the caller's facts, and the handler adds them. The rest is not carried: measuring files (decided 2026-12-05, choice K6), the saved copy and the export files (decided 2026-12-03), and the session-end nudge, which reads the settings of whoever runs the server. Since 2026-12-27 `loop_status` gives reflow2's `members_unlinked`, which reads this design's own pins, and says how the design stands to the others: `callpath` has those read and hands the handler what they say (detailed design 9, `place.rs`), so `checks` still reads nothing outside the design | Hosted, the server's own files and home folder say nothing about the caller's project. Each left-out field is a named difference in the reply |
| C5 | What `loop_status`'s reasoning section shows, with the evaluator not carried (interface 6, section 4, left to now) | leave the field out; mark it not computed (which would make `clean` false in every design); a fixed reading that the reasoning is stored and not evaluated | **The field, with a fixed reading that flo2-core stores lines of reasoning and does not evaluate them, counted in neither `clean` nor `next`**. **Until 2026-12-24, when the evaluator came: since then the field is what the reasoning still owes, with its lines in `next`, as reflow2 has it** | Leaving it out changes the reply's shape for a client that reads it; "not computed" would say every design owes something no call can give. The reading matches the note a record's read carries (decided 2026-12-03) |
| C6 | Two things reflow2 does that look unintended | keep both; change both; change one | **Keep `acknowledge_gaps` taking any finding id; change `what_next` to leave out withdrawn decisions**, a named difference; on 2026-12-13 the owner extended it to every band and to the count that picks the unexplored decision | An acknowledgement of a finding no check raises today is how one survives a retired check or an import, and reflow2 keeps such acknowledgements on purpose (`reviewed_gaps`). `what_next` is the one report that reads decisions without leaving out the withdrawn ones; recommending a withdrawn decision as the next to settle is wrong, and every other report already leaves them out |

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| Stopped | the call was stopped, or its time used, while a check or section ran | which; an entry in what was not computed; the floor of `loop_status` is never stopped |
| A check failed | a check met a failure of its own | which and why; an entry in what was not computed |
| Refused by a kind's rule | one of the three writes | the kind's refusal, unchanged |
| A finding is not open | `gap_to_prompt` given an id no check raises now | reflow2's refusal ("no open gap has the id …") |
| Storage failed | any read | the failure, unchanged; the report fails |

## 6. Threads, memory and disk

- **Threads:** none of its own. Checks run one after another on the caller's thread (decided 2026-12-02).
- **Memory:** a finding set per view while the view is held, and the shared results of one run. Nothing between
  views.
- **Disk:** none. `checks` opens no file (C4).
- **Reads:** most checks read every record of one or more types, as reflow2's do; the read counter holds each to
  a limit at 1,000 and 10,000 records (interface 6, section 9). One check compares every pair of components
  (possible duplicates), which is work and not reads.
- **Set by measurement (build 5, step 11):** each check's read limit, in three numbers: how many times it asks for
  a whole type (every record of a type, every link of a type, a count), which is the same at both sizes; how many of
  those ask for every link of a type; and how many asks it makes one record at a time for each 1,000 records the
  design holds. `crates/tools/tests/reads_of_the_checks.rs` holds the 48 gap checks and the 11 defect checks to them,
  each run alone on a made-up design of about 1,000 records and one of about 10,000 with the same make-up, and holds
  one whole run of each kind too: the gap checks ask for a whole type 81 times and make at most 17,704 asks one
  record at a time for each 1,000 records; the defect checks 215 times and 3,080. The most any one check asks is
  `unlinked_intent`'s (5,168 for each 1,000 records), which asks for several kinds of link at every record of
  four types. A check that comes to read
  more fails there until its number is judged again. The reports that read the whole design are held to growing no
  faster than the design (`crates/host/tests/reads_do_not_grow.rs`: on the design ten times larger each reads at
  most eleven times as many stored items). The time of a whole run on flo2.io's largest design, and of
  `propagate_from`, is with the timings of docs/checks.md, section 5; `propagate_from`'s first call after a write,
  which waits for the centrality (choice V5), was timed on a real design of the everyday size: 3.9 s on a
  four-core laptop, about 3 s of it the centrality, and 0.9 s when asked again ([checks.md](../checks.md),
  section 5). A report asked again on an unchanged design reads a share of its first ask, the findings being
  kept with the view: `detect_gaps` nothing, `loop_status` and `open_questions` a twentieth, `graph_report` a
  third.

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| `detect.rs`: 51 detecting functions, the finding names, ids, order, cutting to size, acknowledgements, questions | all 51 checks and the rest of it kept (C1); the three reasoning checks since 2026-12-24 |
| `detect.rs`: the finding that a design has never been exported, raised from outside the checks | not carried: no export file is kept current, and this finding goes with it (decided with interface 11) |
| `heal.rs`: the defect sweep | the defect checks, without the parts that read the standing of a contradiction or a single point of a line of reasoning (decided 2026-12-03) |
| `report.rs`, `owed.rs`, `confirm.rs`, `loop_closure.rs`, `open_increments.rs`, `repair.rs`, `awaiting.rs`, `frontier.rs` | `loop_status`'s floor and sections; the reasoning section what the reasoning owes, since 2026-12-24 (C5) |
| `scope.rs` | the region, with no ranking (C2) |
| `propagate.rs`, `owed.rs` (the redo list), `edge_prose.rs` | `propagate_from`, the centrality read from `views` |
| `surprises.rs`, `graphalg/communities.rs` | kept; reflow2's Leiden is already deterministic (no random restarts), so the same design gives the same communities |
| `equivalence.rs` `equivalent_pairs`; `hypothesis.rs` `tests_with_moved_criteria` and what it calls | the two helpers carried with their checks (C1); nothing else in those files |
| `inference.rs` `is_concluded`, `takes_part_in_reasoning`, `is_a_reasoning_design` | one-link reads, carried with the checks that ask them |
| the memo cleared on every write | the finding set kept with the view (decided 2026-12-02) |
| the clock read at named points | the stop signal and time of the call (interface 7) |
| `detect.rs` `acknowledge_gap_by`, `record_asked_question`; `drift.rs` `write_drift_event` | functions of the decision, question and artifact units of `kinds` (C3) |
| the handler's reads of files, settings, export files and the program's own file | not in `checks` (C4) |

## 8. Tests

The planned checks of interface 6 run against `checks` on `graph`, `views` and `kinds` with the in-memory store.
Its own tests:

- for flo2.io's real exported designs, each check that comes over returns the same findings, with the same ids,
  as reflow2 0.105.0; the differences named here (C4, C6, and the owner's three on a line of reasoning) are the only
  ones;
- an acknowledgement made in reflow2 and imported closes its finding (C3);
- `detect_gaps` for a region returns the same findings as reflow2 for the same seed and depth, and works out no
  centrality (C2);
- `loop_status` with no time left returns its floor; a check made to stop is named, and the others' findings are
  in the reply;
- a reply cut for size still carries the whole count and the count by source;
- each check's read count at 1,000 and 10,000 records, held to its limit (`crates/tools/tests/reads_of_the_checks.rs`,
  build 5, step 11);
- every gap check, every defect check and `propagate_from`'s report run on the stand-ins `graph` and `views` ship
  for tests, with no store and no open design (`crates/checks/tests/runs_on_stand_ins.rs`, added 2026-12-16): three
  gap checks find what a made-up design holds and nothing where nothing is missing; a read that fails fails the run
  in the store's words; a reader stopped before the run starts no check, and one stopped part-way loses the check it
  stopped and those after it; a run that finished is kept and read nothing the second time; the defect checks fail
  without a network and run with one; and the blast radius carries each record's centrality;
- what is accepted and scheduled for nothing, on stand-ins (2026-12-17;
  `crates/checks/tests/accepted_and_scheduled_for_nothing.rs`; section 3, "What is accepted and scheduled for
  nothing"), and its timing on the made-up design of the timing run, which is given accepted requirements and ideas
  scheduled for nothing so that `loop_status` is timed with the reading at work;
- the two answers given in words (2026-12-17, step 2 of the increment: nine tests on stand-ins in the file of the
  next bullet, and six through the served tool in `crates/tools/tests/answers_in_words.rs`; section 3, "Two
  answers given in words");
- what stands unanswered behind a source, on stand-ins (2026-12-17;
  `crates/checks/tests/unanswered_behind_a_source.rs`, eleven tests; section 3, "What stands unanswered behind a
  source"), and its timing beside `detect_gaps` on the made-up design of the everyday size in three states
  (`crates/tools/tests/unanswered_timing.rs`, run by hand);
- the sources of `checks` name no file, session or other design (read from the crate).

## 9. Changes this asks of interface documents

All five were made on the owner's word of 2026-12-05.

1. **Interface 6, section 8: "which checks come over".** Settled by C1. Made: listed as decided.
2. **Interface 6, section 8: "the finding that a design has never been exported".** Interface 11 already
   decided that no export file is kept current and that this finding is left out with it. Made: listed as
   decided, citing interface 11.
3. **Interface 6, section 4: the reasoning section of `loop_status`.** Settled by C5. Made: the table says
   what the section shows.
4. **Interface 6, section 6, and interface 13, rule 6: an acknowledgement without the owner's signature.** Both
   say it is refused. reflow2 refuses it only when the call has nobody established; when a caller is established
   and names no approver, it records the acknowledgement with a note (its rule for `acknowledge_gaps`). Made:
   both say so, as reflow2 does, and interface 13's planned check says the same.
5. **Interface 13, section 2: what `checks` asks of `kinds`.** Made: the three writes of C3 listed by name
   (record an acknowledgement, record a question put for a finding, record a drift event) in place of "make a
   record of this kind".

None changes what an interface promised a caller, except the fourth, which corrects a line that did not match
reflow2.

**Step 7 of the increment "increments have teeth", 2026-12-17.** The step asks three more: interface 6 names the two
asks of "What is accepted and scheduled for nothing" and what they answer, in `checks::reports::unscheduled`
(sections 10 and 11); interface 13 names `kinds::typed_links::schedule::schedule_accepted`; and interface 14 names
`views::Withdrawn::is_withdrawn_in`. Each is an ask more, and none changes what an interface promised a caller.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **C1:** all 48 gap checks and the defect checks that do not need the evaluator (all 51 since 2026-12-24), with
   the two helpers they need; delivery through a line of reasoning not counted.
2. **C2:** a region worked out by the same walk, with no ranking.
3. **C3:** the three writes through functions of the kind's units that write what reflow2 writes.
4. **C4:** nothing read outside the design; the program's version from `host`.
5. **C5:** the reasoning section a fixed reading, counted in neither `clean` nor `next` (until 2026-12-24).
6. **C6:** `acknowledge_gaps` kept taking any id; `what_next` leaves out withdrawn decisions, from every band and count
   (extended 2026-12-13).
7. **Section 9:** the five changes to interfaces 6 and 13, made.
