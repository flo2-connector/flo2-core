# Detailed design 15: `planning`

**Status: the module, what it may use and where it is cut from `checks`, `kinds` and `tools` were agreed by the owner on
2026-12-30.** It is the fifteenth detailed design ([the order](README.md)). It says how `planning` keeps
[interface 18 (increments)](../interfaces/18-increments.md), on top of `checks`, `kinds`, `views` and `graph` as their
detailed designs ([7](07-checks.md), [6](06-kinds.md), [4](04-views.md), [3](03-graph.md)) were agreed.

**Built:** `planning` holds code, since build 8 of 8.

The sections of section 3 on the readings were written for `checks`, where the code stood until the day this module was
made, and moved here with it, their measurements and their dates as they were. Where one says "`checks`" of what it
reads, it is this module now, by the first part of section 3.

## 1. What `planning` is for

Everything flo2-core does about increments, in one place with one interface. The readings: which increment is current and
what is next in it, what of an increment is done, what a close must answer for, what a moment was planned to hold and what
came of it, which open increments a change touches or reaches, and what is accepted and held by none. The writes: planning
an increment with its steps and what each needs first, and closing one that will not be finished. The handlers of its tools
follow in a change of their own. Durations, dates and people are not in it.

It provides interface 18. It uses `graph` (the read asks), `schema` (the names of the types), `views` (the kept results),
`kinds` (rules of plain data, what is on the record of a plan, and the write of every record and link) and `checks`
(whether a thing is delivered, and the shapes three of its reports show). `tools` alone uses it.

## 2. Its parts

One crate, `planning`.

| Part | Holds |
|---|---|
| `increment.rs` | which increment is current, what is next in it, whether the design tells it, and what a write touched |
| `plan.rs` | `plan_epoch` with an increment's steps: the checks of the steps, the writes, and the plan the reply says |
| `close.rs` | `close_increment`: every unfinished item answered for, and the change event that says what became of each |
| `needs.rs` | what the needs among some items give: their order, the longest chain, a circle |
| `arrival.rs` | a moment's plan against what was delivered, and what of one increment is unfinished |
| `step.rs` | what a step is missing to read done, and which open increments have nothing left |
| `sooner.rs` | what a write moved sooner, what that needs first, and what is pushed back |
| `open_increments.rs` | every open increment, with how much of it is delivered and when it moved |
| `now.rs` | the open increments as they stand now, for what is open in a design |
| `reached.rs` | which open increments a walk's radius reaches |
| `unscheduled.rs` | what is accepted and scheduled for nothing |
| `reads.rs` | the small reads several of these make |
| `below.rs` | the trait `Below`: what this module asks of `checks` and `kinds` |
| `as_it_runs.rs` | `AsItRuns`: that trait answered by the real modules, and the trait `checks`' reports ask answered by this one |

```mermaid
flowchart TB
  tools["tools: a handler"]
  subgraph pl["planning"]
    readings["the readings"]
    writes["the writes: plan, close"]
    below["Below: what it asks"]
    runs["AsItRuns: the real answers"]
  end
  reports["checks: loop_status, graph_report, what is open now"]
  delivered["checks: is it delivered"]
  kd["kinds: a plan, its snapshots, each write"]
  gr["graph: a read view"]
  tools --> readings
  tools --> writes
  tools --> reports
  reports -- "ReadsPlans" --> runs
  runs --> readings
  readings --> below
  writes --> below
  below --> runs
  runs --> delivered
  runs --> kd
  readings --> gr
```

## 3. How each ask is carried out

### What it asks of the modules below, and what `checks` asks of it

Whether a thing is delivered is one function's to say, in `checks`, and every report asks it. This module asks it too and
works out none of it: `Below::delivery` answers `checks`' trait `ReadsDelivery`, made where the reading was made before,
so a reading costs the asks it cost. The other asks of `Below` are `kinds`'. Four read: what is scheduled for a moment now,
the snapshots that keep a moment's earlier plans, whether the plan as it stands is on the record, and which decisions have
withdrawn a moment. They are the readers a delete of a schedule is held to, so the plan a delete protects and the plan a
report reads are one. The rest write, each one record or link of one kind with its rules: the epoch, a schedule link, a
need, a signature, a snapshot, what a change event changed and where it is pinned, and items taken off a moment. So this
module decides what to write, and no link of it is put past a rule of `kinds`.

`Below` has no `self`: each reading is a function over a type that answers it, and the program names `AsItRuns`. That
file is one ask handed on in each function and decides nothing, which `crates/host/tests/tested_alone.rs` holds.

Three reports of `checks` say something of increments, and `checks` may not use this module. It states what it wants as a
trait, `ReadsPlans`, and `tools` hands each of the three reports `AsItRuns`. A test of `checks` hands them a stand-in with
no increment in it.

`tools` can be built without this module (the cargo feature `planning`, on by default; built on 2026-12-30). Its handlers
of increments stand together in one folder for that, and one file stands in their place without it, which answers
`ReadsPlans` with none and says so in the replies ([detailed design 11](11-tools.md), section 3, "What a build without
`planning` says").

### The current increment, and what a write touched

Designed on 2026-12-16, with the third step of the increment "increments have teeth", and built with that step.
Two readings, asked by `tools` for `callpath`'s stage 12 after a write's commit
([interface 6](../interfaces/06-a-check.md), section 3; [detailed design 12](12-callpath.md), "Stage 12"). Neither
is a report or a check: they run no check, take no kept results and no shared results, are never cut to a size,
and write nothing. They live in `increment.rs`. reflow2 0.105.0 has neither.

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
step the link types that may be crossed at it. As first built it was private to `increment.rs`. Since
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
cases of `crates/planning/tests/the_current_increment.rs` stand as they are, and they are what holds the forward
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

As built on 2026-12-16: `increment.rs` (`current`, `touched`). Its checks run on stand-ins, with no store
and no other module's code under test: `crates/planning/tests/the_current_increment.rs` holds each case of the current
increment, the line (PRECEDES against the order of making, `sequence` as the tie, a circle), what a write touches, a
change event read with what it is drawn CHANGED to (step 4), and what each reading reads, counted; the file's own
tests hold the placing, that whatever `what_moves` gives is read as touching, and that the reading stopped at the
first unfinished item answers as the whole list does.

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

- `what_next` (`checks`' `reports/what_next.rs`) reads every Decision and every Requirement, and the links of the open and the
  accepted decisions. It answers `WhatNext`, nine fields declared in reflow2's order, of which `limit` cuts `ranked`
  and `shaping`. Nothing in it reads an increment: a SCHEDULED_FOR link is read only to add two points to a
  decision's score.
- `current` (`increment.rs`) finds the open increments by one ask of the index and whether each was
  withdrawn, takes what was said when it is among them, and otherwise goes down the line asking `any_unfinished` of
  each increment, which stops at an increment's first unfinished item. It answers which increment is current, and
  nothing of what it read of it.
- `unfinished_items` (`arrival.rs`) reads one increment's plan whole, each item by `scheduled_item`, and
  answers the unfinished items, each as its type, its id and its claim's modality, with how many are delivered and
  how many were withdrawn, a question by its status or any item by an accepted decision, and which requirements are
  marked `dropped`. An item of the plan as it stands is still pointed at the increment, so of `arrival_delta`'s
  outcomes only three can arise: delivered, discontinued for what was withdrawn or dropped, and outstanding.
- A test of `increment.rs` holds that `any_unfinished` answers what the whole list says: true exactly when
  `unfinished_items` lists an item.
- Delivery has a case for three of the five types a schedule link may leave from (`item_is_delivered`): a
  Requirement, a Capability and a Question. A Verification and a Decision are read as not delivered, whatever their
  status.
- The needs among a set of items are read by the function the critical path of `plan_epoch`'s reply is made from
  (`needs.rs`, `needs_among`): each item's DEPENDS_ON links out that end at another item of the set.
  The same file finds a circle among them and names it from its least id.
- The order `plan_epoch` was given the steps in is stored nowhere: a schedule link holds its modality and, when
  given, when it was recorded.
- `live_plan` looks each scheduled item up by its id, to learn its type and to pass over a link from an id no record
  holds, and hands the record on to nobody. A name is therefore a read of its own.

**The reading.** One function, in `increment.rs` beside `current`:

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
4. **The order is one function's**, handed the ids of the unfinished items (`needs.rs`, `order_of_needs`; in `kinds`
   until 2026-12-30): handed, since 2026-12-26, where the DEPENDS_ON links of each run, too:
   the ids in the order their needs give, each placed once every item it needs among them is placed, the least id
   first among those free; and, when no item is free, the rest in order of id, with one circle among them
   ("Planning an increment with its steps", below). A need is counted by the rule the critical path counts one by. Only the
   unfinished items are handed over: a need of a delivered item is met, and its links are not asked.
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
(`crates/planning/tests/what_is_next_in_the_increment.rs`, 18 tests): a design with no open increment costs the one
ask and answers nothing for a session that holds nothing, and answers what a held id reads now, arrived, closed or
gone, for one that holds one; open increments with none current; the increment worked out and the increment said,
each with its counts; an increment that was said and is closed, has arrived or is gone; each of the five types,
delivered and not, and a withdrawn question counted apart; a link from an id no record holds passed over; the order
on a chain, on two chains that meet, with a need of a delivered or a withdrawn item, with a need of a record outside
the increment, and with no need at all; a circle, and an item that waits on one; `show` 0, below and above the
number unfinished, with the counts whole in each; a name cut, a Question named by its `question`, an empty name
passed over for the question beside it, and a record with no name or a blank one given none; what is read, kind by
kind; that a read that fails fails the reading; and the two agreements on designs made from numbers, with `current`
and with `arrival_delta`. The order itself is also tested in `needs.rs`.

### The open increments a change's radius reaches

Designed and built on 2026-12-16, with the fifth step of the increment "increments have teeth"
(`reached.rs`). A third reading beside the two above, asked by `propagate_from`'s handler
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
   `increment.rs`, private to `checks` (`open_records`), so "open" is said once. Neither the line nor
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
nothing on that walk before the change. It is the redo list's (`checks`' `reports/propagate/redo.rs`), which on every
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
was made from the increments' side as now, and kept nothing. A function of `increment.rs`, `touching`,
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

In `increment.rs`, the file's own tests, which see `CHAINS`. Since 2026-12-17 they ask the kept ids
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

In `crates/planning/tests/the_current_increment.rs`: nothing changes. Every case and every count of asks stands,
which is what holds `touched` unchanged.

In `crates/planning/tests/the_increments_a_radius_reaches.rs`, through `increments_reached` alone. Each case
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

### When a step of an increment reads done

Built on 2026-12-28. `step.rs` holds what a scheduled check and a scheduled decision need to read delivered, and
`arrival.rs` asks it in `item_is_delivered`, the one function every report of delivery asks, so `arrival_delta`,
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
none writes, and reflow2 0.105.0 has none of them. Their tests: `crates/planning/tests/a_step_reads_done.rs`, and through the
program `crates/host/tests/a_finished_step_reads_done.rs`.

Rejected: *a status "finished" on the step*, which would be a second source of truth beside the evidence and a new version
of the schema; *closing the increment when its last step is done*, since closing is the owner's; *reading it from git*,
which a design of a wall has not.

### Work that is moved sooner

Built on 2026-12-30, the first thing this module does that was done nowhere before ([interface
10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every write: what `increment` says of work that is
moved sooner"). `sooner.rs` is handed two views, the design as the write found it and as its commit left it, and the
commit's list of changes.

1. From the list, with no read: the items it shows scheduled, and whether it shows an increment made, its `sequence` or its
   `status` changed, or a PRECEDES link drawn or taken away. With neither the answer is none.
2. The line of open increments on each view, by the one function that works the current increment out (`increment::line`).
   Where the list shows nothing the line is worked out from, the two are one and it is read once.
3. An increment has come sooner when one with unfinished work that stood before it stands after it; an item, when it has
   moved to an increment that stood before its first one, or was in none and is now before one with unfinished work. What
   is not outstanding, by the reading every count of an increment is made from (`arrival::scheduled_item`), is passed over.
   Which increments have unfinished work is asked only of those that were passed.
4. From what was moved, along DEPENDS_ON, through every unfinished step to the last. Each step is read once, however
   many need it. For a requirement the needs of the functions that satisfy it are its own, since the work is theirs.
5. The order, the longest chain and a circle are `needs.rs`'s, which gives `plan_epoch`'s critical path from the same.

Rejected: *the tools that schedule each saying it of themselves*, since an order is also changed by a `sequence`, by a
PRECEDES link and by a close; *comparing with what the session last saw*, which would be a second memory of the plan;
*naming only the longest chain*, which hides the work that is on no chain; *a bound on how many are named*, since a list
that leaves something out says that the work can be done sooner than it can; *refusing an order that cannot be carried out
as it stands*, since the order is the owner's and what is missing may be put right in the next call.

Its tests: `crates/planning/tests/alone/moved_sooner.rs`, on the stand-in, and through the program
`crates/host/tests/work_is_moved_sooner.rs`.

### Going on from an increment that is finished

Built on 2026-12-30 ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the
argument `working_on`"). `leaving.rs` answers one question: a session that said `from` now says `to`; does it leave `from`
finished and not marked? It asks, and stops at the first that says no: whether both are open; whether every step of `from`
reads done, by `nothing_left`, which stops at the first unfinished item, so an increment still at work costs little; and
whether a question about it was put to a person and is not answered.

**The mark "finished, and waiting for the owner" is that question.** The schema lets a question be about any record, says
who it was put to and whether it was answered, and every list of what waits for a person reads it already. So the mark says
for whom it waits and what they are asked, goes when they answer, and is in no way read as complete.

Rejected: *a status of the increment for it*, which is a new version of the schema, would have to be told apart from
`planned` by every reading of an open increment, and says neither whom it waits for nor what for; *a property on the
increment*, for the last two reasons; *marking it from the last step*, since closing is the owner's; *holding every write
until it is marked*, since a finding or a fix has to be written down whatever the plan says.

Its tests: `crates/planning/tests/alone/left_unmarked.rs`, on the stand-in, and through the program
`crates/host/tests/an_increment_is_marked_first.rs`.

### What is accepted and scheduled for nothing

Built on 2026-12-17, with the seventh step of the increment "increments have teeth". A fifth reading beside the four
above, for two things a client sees ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section
11): the member `accepted_unscheduled` of a write's `increment`, asked by `tools` after a write's commit, and the
field `accepted_unscheduled` of `loop_status`'s and `graph_report`'s replies, asked by their handlers. Like the
others it is no report and no check: it runs no check and writes nothing. reflow2 0.105.0 has none of it. It is a
module of its own, `unscheduled.rs`.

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
- **What reads delivered.** `item_is_delivered` (`arrival.rs`): a Requirement by `requirement_is_delivered`
  (`gaps/delivery.rs`), which needs a capability that satisfies it, realized and checked, or requirements it was
  split into, all delivered; a Capability checked and realized, or delivered by a model; a Question answered. A
  Verification and a Decision never read delivered. This reading asks delivery through that one function and nowhere
  else, for a requirement and for an idea alike, so a change to what reads delivered is made there and reaches this
  reading with no change here. The function is opened to the rest of the crate for it, and its body is as it was.
- **What the open-increments reading holds.** `open_increments` (`open_increments.rs`) answers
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
(`name_as_shown`, in `checks`' `shown.rs`, which `next_in_current` uses too). No second reading of any of them is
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

**Its checks.** On stand-ins, with no store (`crates/planning/tests/accepted_and_scheduled_for_nothing.rs`, ten tests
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
| the DEPENDS_ON links of each item | `order_of_needs`, this module's since 2026-12-30 |
| the Projects that stand | `typed_links::spine::ladder_of` |
| the functions, files and checks linked to a component, those that stand | `artifact::ComponentBuild::of` |
| the withdrawing links into a record, and the record each leaves | `views::Withdrawn::withdraws` |

`kinds` makes the same readings for its own tools. `reads/held_to_kinds.rs` asks both of 300 made-up designs and
holds the answers alike, and holds `checks` to no more asks than `kinds` makes. That test names the real modules on
purpose and is not among those that run `checks` alone.

### Closing an increment that will not be finished (`close_increment`)

Designed in detail when built, on 2026-12-16 (the first step after build 5). It is in
`close.rs` (in `kinds` until 2026-12-30), drawn from reflow2 0.105.0's `close_increment.rs`, its handler in
`temporal_tools.rs` and its request types in `service.rs`, in reflow2's order and words.

A planned increment is closed as `deferred` (still meant, later), `dropped` (no longer meant, with the reason) or
`superseded` (by the increment `superseded_by` names). The close is the owner's word, so `approver` is required and
must be a contributor of the design. Every item scheduled for the increment and not finished is answered for,
once: it `moves` to another open increment, it is `dropped` from this one with its reason, or, on a deferral only,
it `stays`. An item that is delivered, was withdrawn or is marked `dropped` needs no answer and is counted in the
reply. Several increments are folded into one by superseding each with it and moving their items there.

Every check runs before the first write, in this order: the way of closing and the approver; the increment (there,
and `planned`); the reason a drop needs; the successor (named only for a supersession, there, another increment,
not itself closed; one that arrived is allowed); every answer, with every problem named in one refusal (an item
answered twice, one not scheduled here, one that is not unfinished, staying on anything but a deferral, moving
nowhere, to the increment being closed, to one that is not there or is not `planned`, dropped with no reason, and
every unfinished item left unanswered); and the place the close is recorded. A refused close writes nothing.

**The plan is on the record before an item leaves.** When an item moves or is dropped and the increment's latest
snapshot does not hold its plan as it stands (`kinds`' reading, the one a delete is held to), the close needs
`recorded_in`, an epoch that arrived, and files the plan's snapshot there itself. `recorded_in` is checked whenever it is
given, and the close's record is pinned to it. The items that leave are then taken off together, by one function of
`kinds`, which looks for itself that the whole plan is on the record before the first of them goes
([detailed design 6](06-kinds.md), section 3).

What is written: the snapshot, when one is needed; for an item that moves, a schedule link to where it goes with
the modality it had here and the day the close was made, unless it is already scheduled there, when that claim is
left as it is, and its link here taken off once every item that moves has its new one; for an item dropped from the
increment, its link here taken off and nothing else, so the item keeps its own status; the increment's status, with `close_reason` and
`superseded_by` as this call gives them and never an earlier close's; the approver's signature on the increment;
and one change event of type `scope_change`, named `chg:<the increment's id without "epoch:">-closed-as-<how>`
(numbered `-2`, `-3` when the increment was reopened and closed the same way again), whose summary says how it
closed and what became of every unfinished item, with a `CHANGED` link to the increment, to each item that moved
or was dropped and to each increment that took one. The reply names the increment, its new status, the change
event, the snapshot when one was filed, how many scheduled items were delivered, withdrawn and marked `dropped`, and
each answer.

**Which items are unfinished is this module's reading** (`arrival::unfinished_items`), the one `arrival_delta` makes. The
handler in `tools` asks it of the design as the call finds it and hands the answer to the close. So a close and
`arrival_delta` cannot come to read delivery two ways, and choice C1 of `checks` holds here too: a requirement a step of
reasoning concludes is read as delivered through its capabilities only.

Where reflow2's refusals point to a tool flo2-core does not keep, they point to what does the work here
(interface 10, rule 7 and section 8): an increment already closed is reopened with `add_epoch` and
`status: planned`, where reflow2 names `set_epoch_status`; an item still owed in an increment that arrived is
moved with a `draw_edges` item `schedule_for`, where reflow2 names the tool; and an approver who is not there is
recorded as a Contributor first, where reflow2 names `add_contributor`, as every approver check here says. With
the tool served, the three refusals of a closing status by `add_epoch` name `close_increment` again, in reflow2's
words.

The tests (`crates/tools/tests/reflow2_close_increment.rs`) import five designs reflow2 made in memory and make
the 237 calls it answered, in order: 30 closes answered, 104 refused and 100 reads back (the increment, the
close's record, the changes, the snapshots and `arrival_delta`), each reflow2's field for field but for the three
differences above; the three reopenings among them are made with `add_epoch`, and what the increment then holds
is compared. The module's own are `tests/an_increment_is_closed.rs`, over the real modules, and one in `tests/alone`.

### Planning an increment with its steps (`plan_epoch` with `steps`)

Built on 2026-12-16 (the increment "increments have teeth", step 2). It is in `plan.rs` (in `kinds` until 2026-12-30), and
what the needs give is worked out in `needs.rs`. reflow2 0.105.0's `plan_epoch` takes no steps, so this part has no source in reflow2: its words and its order are flo2-core's own, written after
`close_increment`'s, whose way of checking it follows. The argument, every refusal's words and the reply's new
field are set out in [interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, and are not
said again here.

**One function does `plan_epoch`'s whole work**, `plan`. It is given the batch, the epoch's arguments as `kinds`' `add`
takes them (reflow2's `AddEpochReq`, unchanged, one type for `add_epoch` and `plan_epoch`), the arguments sent as
null, and the steps: a list, empty when the call gave none. It answers what `add` answers, the epoch as written,
and beside it the increment's plan. A step is an id, a type when the call gives one, a modality when it gives one,
and the ids it needs first. The handler in `tools` takes `steps` out of the call's arguments before it reads the
epoch's and before it reads which were sent as null, so the epoch's arguments type stays reflow2's and a null for
`steps` unsets nothing.

**Every check runs before the first write**, in this order:

1. **The epoch's own checks**, as `add` makes them, in reflow2's order and words: a status that would close the
   increment, a new epoch with no sequence, the fields required to create, the kind of epoch, a status `plan_epoch`
   would not leave, and the schema's check of each value. So a call that reflow2 refuses is refused in the same
   words whatever its steps hold. `add` checks and then writes; so that the steps can be checked between the two,
   `kinds` offers it with an ask in between (`epoch::plan_asking`), and `add` itself is the same for `add_epoch`. One
   refusal of `add`'s comes after its write, as reflow2 makes it: a null that unsets nothing (one sent for `status`, or for a property the schema keeps additive). It reads nothing
   of the design, so the shared parts offer it on its own (`common/fields.rs`, `refuse_what_a_null_cannot_unset`,
   which `unset_nulled` asks as before), and with a step given it is asked here, before the steps are read, so that
   the epoch's own refusals all come first. With no step it is asked where reflow2 asks it.
2. **The increment is open.** With at least one step, the status the call would leave on the increment must be
   `planned`: a new epoch lands so, and one that exists keeps the status it has. An increment that arrived or was
   closed is refused its steps, on its own, before a step is looked at.
3. **Each step, in the order given**: its id is not empty; it is not given twice (a step given again is read where
   it is given first, and the problem is said once); its type, given or worked out from the id by the key `graph`
   keeps, is one a SCHEDULED_FOR link may leave from, read from the schema as the typed links
   unit of `kinds` reads it for its delete rule; a record of that type holds the id; its modality is one of the two; and, when
   the step is already scheduled for the increment, the modality given is the one the claim has. Which items are
   already scheduled is read once, before the first step, as the plan stands (`typed_links::schedule::live_plan`,
   the reading a delete is held to and `arrival_delta` makes).
4. **Each need of each step, in the order given**: its id is not empty; it is not the step itself; it is another
   step of this call or an item already scheduled for the increment; and the schema lets a DEPENDS_ON link join
   the two types, which it does for every pair today.
5. **No circle.** The needs already drawn are read: for each item that is scheduled for the increment or is a
   step of this call, its DEPENDS_ON links out, keeping those that end at another such item. With this call's
   needs laid over them, a circle that one of the call's new needs is part of is a problem. A circle that was
   there before, and that none of the call's needs touches, is not this call's to refuse: the reply says it.

Checks 3 to 5 gather every problem and refuse once, naming them all, as a close names every problem with its
answers. A refused call writes nothing, the epoch included.

**What is written, and through what.** The epoch, by `add`'s write, as before. Then, for each step not already
scheduled, the schedule link, through `typed_links::schedule::schedule_for`, the body a `draw_edges` item
`schedule_for` runs, handed both types so it works out nothing again, the step's modality or `expected`, and no
`recorded_at`. Then, for each need not already drawn, the DEPENDS_ON link from the step to what it needs, through
`typed_links::link_tools::depends_on`, the body a `draw_edges` item `depends_on` runs, handed both types and no
`argued_by`. So a link drawn here is the link those two draw, and every rule registered on a link's put runs on
it. A step already scheduled and a need already drawn are not written again, which also leaves a need's other
properties (a weight, a claim that argues for it) as they are. Nothing is deleted and no modality is changed:
adding to a plan is free of the rule that a plan be on the record (`schedule_for`'s own words), so the call needs
no snapshot. The writer's credit is the epoch's, as before: the call writes links to its steps, not the steps.

**The plan in the reply** is read last, through the batch, so it holds this call's writes: how many items are
scheduled for the increment (`live_plan` again), and the longest chain of needs among them, read from each item's
DEPENDS_ON links out again. For the chain a need is any DEPENDS_ON link between two items scheduled for the
increment, whoever drew it, since a link does not say who drew it; a link to a record outside the increment is not
followed. The chain is worked out on those items alone: the longest one, and among equals the one whose ids come
first, id by id. It is worked out item by item with no call inside a call, so a long chain costs no depth: an item
is placed once every item that needs it is placed, and keeps the length of the longest chain that goes on from it
and the item that follows; two chains of one length from one item differ first in the item that follows, so the
least id there settles a tie and no list is kept for each item. With nothing scheduled, with no need among what is
scheduled, or with a circle among the needs, no chain is given and one sentence says why. The reading is one
function over a reader. The increment's sixth step asks the same needs for another answer, the order they give
(below), and reads them through it; the chain itself stays private to the module.

**The order the needs give** (built on 2026-12-16, with the sixth step of the increment). The step that puts the
current increment on `what_next`'s reply asks for the unfinished items of an increment in the order of their needs
("What is next in the current increment", above). It is one more function beside the plan's own reading (`needs.rs`,
`order_of_needs`, answering `NeedsOrder`): handed a set of ids
and where the DEPENDS_ON links of each run (read by the caller since 2026-12-26, and by this function until then),
it counts a need by the rule the chain counts one by, and answers the ids in order with the circle that holds some
of them up, when there is one. An item is placed once every item it needs among the set is placed, and among those
free the least id is placed first; so no item comes before one it needs, and one set always gives one order. When
items are left and none is free, the needs run in a circle: what is left is placed in order of id, nothing is
refused, and one circle among them is answered, each item needing the next and the last the first, from its least
id. The chain's reading and this one find that circle by one function. It reads nothing itself: the caller makes one
ask for each id, its DEPENDS_ON links out, and reads no record. It writes nothing and words nothing: the sentence a
reply says of a circle is `tools`'. A test holds the order on the worked example's steps, with no need,
with a need whose other end is not handed in, and with a circle and an item that waits on it.

**Why DEPENDS_ON.** The schema's links were read for one that says "this one needs that one first" between two
records that can be scheduled (a requirement, a capability, a question, a check, a decision). PRECEDES joins two
epochs only. BLOCKS and CAUSES join any two records but say something else: that one stalls another, that one
brings another about. DEPENDS_ON says "the source needs the target", joins any two types, refuses a record to
itself, and is already what the design's other readings follow: a change's walk, the circular dependency the
checks find, a budget summed along a path. So no link type and no property is added, the schema files stay as
copied from reflow2, and a design with planned steps exports as one reflow2 reads. What follows from the choice:
a need between two capabilities that are each allocated to a part counts in the coupling `graph_report` weighs,
as any dependency between them does.

**No rule is registered.** The checks above are the call's own. A need drawn between two scheduled items by
`create_edge` or by a `draw_edges` item is not held to them: a circle made that way is not refused, as it is not
in reflow2, and is said by the reply's sentence and found by the circular-dependency check.

**What the call reads.** Nothing of a whole type, no search and no derived result. With no steps: the links
scheduled for the increment, one ask, as many links as it holds items; for each of those items its record by id
(`live_plan` reads it to pass over a link whose item is gone) and its DEPENDS_ON links out, one ask each. With
steps, beside that: each step's record, one read; each step's DEPENDS_ON links out, one ask, in which a need already
drawn is seen, so no need's link is read on its own; what the two link functions read to put a link; and, once the
writes are made, the plan and each item's links out again for the reply. So the reads grow with the steps given,
with the items scheduled for this increment and with the DEPENDS_ON links out of those items, and not with the size
of the design: a step in the middle of a long chain of dependencies costs its own links, and the chain is not
walked. A new increment with no steps reads one empty list more than before.

The tests. The module's own (`tests/an_increment_is_planned.rs`, over the real modules on the stand-in design, with
one in `tests/alone`; the arithmetic in `needs.rs`): the worked example's plan; every problem a call
can hold named in one refusal, in its words, with the batch left as it was, the epoch's own fields included; one
wrong step among good ones; an increment that is not open; the epoch's own refusals first; a step and a need already
there left as they were, with their other properties; a circle the call would close and one that was there before;
the chain (the longest, each kind of tie, no need, a circle, a chain of twenty thousand); and the words for a pair
of types the link does not join, which no call reaches while the schema's DEPENDS_ON joins any two, read against a
link type that does hold its ends. In `tools` (`crates/tools/tests/plan_epoch_steps.rs`), each call made as the call
path makes it: the worked example of interface 10 read out of the document and answered field for field, and sent
again, when nothing is committed; a call with no steps, a null or an empty list answered as reflow2 answers it once
`plan` is taken off; the refusals a call can reach, with nothing committed after each; and a step that does not fit
its published description refused before the call runs. The calls reflow2 answered for `plan_epoch` are replayed as
before and compared with `plan` taken off ([detailed design 11](11-tools.md), "What flo2-core adds to a reflow2
tool"). `crates/host/tests/reads_do_not_grow.rs` holds a call with steps to the same reads on a design ten times
larger, and `crates/host/tests/over_stdio.rs` makes one through the whole program.

## 4. Choices

| # | Choice | Ways it could go | What was done, and why |
|---|---|---|---|
| P1 | How `checks`' reports come to say something of increments | `checks` uses `planning`; `tools` adds the field to the reply; `checks` states a trait | the trait. The first is a circle, since `planning` asks `checks` what is delivered. The second would put half of a report's own field in a handler |
| P2 | Where the shapes of the open increments stand | here; in `checks` | in `checks`: its reports show them, and two are held by `hub`, which may not use this module |
| P3 | Which half moves first | the writes; the readings | the readings: `checks` used two values of `kinds`' writes, so the writes could not leave `kinds` before the readings left `checks` |
| P4 | How the module is tested alone | the tests that moved, alone; a stand-in for all it asks | a stand-in for `Below`, from the first change, as the rule for a new module asks |
| P5 | How the steps come to be checked between the epoch's checks and its write | `kinds` offers its checks and its write apart; `kinds` asks the caller in between | asks in between: one function is offered instead of two that must be called in one order, and nobody else holds an epoch checked and not written |
| P6 | Who sees to it that the plan is on the record before items leave | the close, which is taken at its word; `kinds` | `kinds` (the owner's agreement of 2026-12-30): the rule and the look stand in one unit, and a build without this module has no way past the rule |

## 5. Failures

As `checks`' ([detailed design 7](07-checks.md), section 5): a read that fails or is stopped fails the reading with
`ChecksError`, the store's words unchanged, and no part of an answer is given. A write is refused with `kinds::Refused`, in
the words a client reads, before anything is written, or fails with the store's words; either way the batch is not
committed. `increments_now` is also stopped when its
time is past, and what is accepted and scheduled for nothing then says that it was not computed.

## 6. Threads, memory and disk

It starts no thread, opens nothing and keeps nothing between calls. What touches each open increment is kept by `views`.

## 7. What comes from reflow2 0.105.0

`temporal.rs` (`arrival_delta`, `scheduled_item`, `item_is_delivered`), `close_increment.rs` and `open_increments.rs`,
with their words. The rest is flo2-core's own.

## 8. Tests

- **Alone**, on a stand-in for `Below` and the stand-in design of `graph`: `crates/planning/tests/alone/`.
- **Over the real modules**, still on the stand-in design: the other files of `crates/planning/tests/`, ten of which moved
  from `checks` with the code, and the two on the writes from `kinds`; only how they call it changed.
- **The replies**: the tests of `tools` and the acceptance pass of `host`, none of which changed in what it expects.

## 9. Changes this asks of interface documents

Interface 6 gives up the asks about increments, which interface 18 now lists, and gains the two traits of section 3.
Interface 13 gives up the two writes and the order of needs, and lists what this module asks for them.

## 10. Left for the owner

Nothing in this step.
