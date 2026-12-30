# Interface 18: increments

**Status: the module `planning`, what it may use and where it is cut from `checks`, `kinds` and `tools` were agreed by the
owner on 2026-12-30. What this document says beyond that is not agreed yet.** It is the interface document of the
fifteenth module of the [module list](../modules.md). It says what `planning` is asked about the increments of a design,
what it answers, and what it asks of the modules below it.

**Built:** `planning` holds code, since build 8 of 8.

The asks of section 2 were `checks`' until that day and are listed as they stood in [interface 6 (a check)](06-a-check.md);
and the two writes were `kinds`', as they stood in [interface 13](13-what-a-kind-offers.md);
none of them answers otherwise than it did. [Detailed design 15](../detailed-design/15-planning.md) says how each is
carried out.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `planning` | the readings of a design's increments, their steps and the order those are done in; planning an increment with its steps, and closing one that will not be finished |
| Uses | `tools` | its handlers ask for a reading or a write, and hand `checks`' reports the one who answers them about increments |
| Asks through a trait | `checks` | three of its reports ask what the open increments are (`ReadsPlans`, interface 6, section 3) |

`planning` itself uses `graph` (the read asks of a view, [interface 3](03-read-view-and-write-batch.md)), `schema` (the names
of the types, [interface 2](02-schema.md)), `views` (the kept results, [interface 14](14-derived-results.md)), `kinds` (rules
of plain data, what is on the record of a plan, and the write of every record and link, [interface 13](13-what-a-kind-offers.md)) and `checks` (whether a planned
thing is delivered, and the shapes its reports show). No other module uses it, and `kinds` keeps the rules that hold a
plan from being lost, so a flo2-core built without `planning` keeps them. Such a build is made by leaving out the cargo
feature `planning` of `host`: its handlers then say that no increment is read ([detailed design
11](../detailed-design/11-tools.md), section 3, "What a build without `planning` says").

## 2. What crosses

### Asked of `planning` by a handler

| Ask | Given | Answer |
|---|---|---|
| What was planned for a moment, against what was delivered | a read view and its kept results; the moment, an increment or a release, by type and id | reflow2's `arrival_delta`: the plan first recorded for the moment, or what is scheduled now when none was, with what became of each item; what was scheduled later; every recorded state of the plan; and which required items are missing |
| Which items scheduled for an increment are unfinished | the design as the writing call finds it, read through its batch; the increment's id | each item `arrival_delta` would read outstanding, as its type, its id and its claim's modality, with how many scheduled items are delivered and how many were withdrawn (a question by its status, and since 2026-12-23 any item by an accepted decision), which are requirements marked `dropped` (2026-12-23), and which of them would be delivered if what satisfies them were all of it (2026-12-23). Asked by `close_increment`'s handler, which hands the answer to the close (the next row); it writes nothing (added 2026-12-16, the first step after build 5) |
| Close an increment that will not be finished | a write batch; the tool's arguments; the items scheduled for the increment that are unfinished, with how many are delivered and withdrawn and which are marked `dropped`, which the handler asked by the row above | what the close wrote: the increment's new status, the change event, the snapshot if one was filed, the counts, and each item's fate; or a refusal in reflow2's words, every problem with the answers named at once (added 2026-12-16, the first step after build 5) |
| Plan an increment with its steps | a write batch; the epoch's arguments, as for "make a record of this kind"; the steps the call gave, each a record's id, its type and modality if given, and the ids it needs first, which the handler took out of the call's arguments | the epoch as written, and the increment's plan: what this call scheduled and the needs it drew, each marked when it was already there, how many items the increment holds, and its longest chain of needs; or a refusal: the epoch's own in reflow2's words, the steps' in flo2-core's, every problem with the steps named at once and nothing written (added 2026-12-16, the increment "increments have teeth", step 2; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11) |
| Which increment is current | a read view of the design as a write left it; the id this call sent as the increment worked on, if it sent one; the one the session said before, if it holds one | the open increments in the line (PRECEDES first, then `sequence`, then the order `loop_status` lists them in; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "The line"), and which of them is current: the one the session said, when it still reads `planned`; otherwise the first in the line with an item the row above would read unfinished, found by reading each increment in the line only as far as its first unfinished item; or none. An id that is an open increment is taken as said, the one sent before the one held. With it, for the id sent and for the id held, what one that is not open reads: no such increment, or its status. Asked by `tools` for `callpath`'s stage 12 ([interface 7](07-a-tool.md), section 3); it is no report, takes no kept results and writes nothing. Designed on 2026-12-16, built with the third step of the increment "increments have teeth" |
| Which open increments a write touched | the same view; the ids the write's list of changes names: each record entry's id and both ends of each link entry (interface 5); which of those ids are change events, told from the same list with no read: the id of each ChangeEvent record entry created or changed, and the `from` end of each CHANGED link entry created or changed (added 2026-12-16, with the fourth step of the increment "increments have teeth"); the open increments from the row above | the open increments touched, by id: those whose own record is among the ids, or for which one of the ids is scheduled, or realizes or verifies a scheduled item, or satisfies a scheduled requirement, or realizes or verifies a capability that satisfies one ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "What a write touches"). A change event reaches what it changed: the CHANGED links out of each change event are asked once, before the rest, and each record one ends at is read as one of the ids, so a change event sent again with none of what it changed is read as the change it is. It reads the links out of each id and follows them toward the increments, never the increments' whole plans, and no further once every open increment is touched. Asked and built with the row above |
| Which open increments a walk's radius reaches | a read view; the kept results of that view (added 2026-12-17); the answer of `propagate_from`'s walk, whole, of which the ids alone are read: its seeds, those of them no record holds, and every record it reached | nothing, on a design with no open increment. Otherwise the open increments the radius reaches, each with its id and its name as the reading of the current increment gives them, in order of id; and how many records the radius holds (each seed that a record holds and each record reached, each once). The radius reaches an increment when one of its records touches it, by the reading of the row above and no second one. It is read from the increments' side (designed 2026-12-16, built 2026-12-17): an increment whose own record is in the radius is found with no read, and for each other open increment the ids that touch it, by the one table of chains the row above is driven from, are set against the radius. Those ids are asked of the kept results, which the ask is given beside the view since later on 2026-12-17: `views` reads an increment's plan whole the first time it is asked about and keeps its ids current at each commit ([interface 14](14-derived-results.md), section 2, "The ids chained to a record"), so a call after the first reads the index and no plan. As built that morning the reading kept nothing, and read the plans its walk did not reach on every call. No change event is followed: the walk does not cross CHANGED, so what a change event in the radius changed is not in the radius. Nothing is asked of the radius's records and no number of them is too many; a test holds that this names what the reading of the row above names over the whole radius. As the step first built it on 2026-12-16 the records at the walk's last depth were read instead, 10,000 of them at most, and past that the answer said how many were not read; that reading is replaced, on the owner's word of that day that a limit a design states is addressed. Asked by `propagate_from`'s handler after the walk, for the field `increments_reached` of its reply ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11); it is no report, asks the kept results for those ids and for nothing else, and writes nothing. The walk's own function and what it answers are unchanged. Built on 2026-12-16, with the fifth step of the increment "increments have teeth"; its names are in sections 7 and 8 ([detailed design 15](../detailed-design/15-planning.md), "The open increments a change's radius reaches") |
| What is next in the current increment | a read view; the increment the session holds for this design, if it holds one; how many unfinished items to name | nothing, on a design with no open increment, unless the session holds an id that is no longer an open increment: then that no increment is current and what that id reads now, as the row "Which increment is current" answers it, so the read can say it as a write does. Otherwise which increment is current, as the row "Which increment is current" answers it for the same view and the same held id, with nothing sent: the two are worked out by one function, and this ask keeps what that working-out read of the current increment where the other stops at its first unfinished item. With it, when an increment is current: how many items are scheduled for it, and how many of them are delivered, are withdrawn, are marked `dropped` and are unfinished, by the reading of the row "Which items scheduled for an increment are unfinished" and no second one; the first of the unfinished items, as many as were asked for, in the order their needs give, which `kinds` answers ([interface 13](13-what-a-kind-offers.md), section 2), each with its id, its type, and what it is called (its `name`, or a Question's `question`), cut as an increment's name is; and the circle, when the needs among the unfinished items run in one. Asked by `what_next`'s handler beside the bands, for the field `current_increment` of its reply ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11); it is no report, takes no kept results and writes nothing, and `what_next`'s own function and what it answers are unchanged. A record that holds neither a name nor a question, or holds it blank, is given no name: never an empty one. Built on 2026-12-16, with the sixth step of the increment "increments have teeth"; its names are in sections 7 and 8 ([detailed design 15](../detailed-design/15-planning.md), "What is next in the current increment") |
| What a step is missing to read done | a read view; the steps, by id, or a change event and the steps it named | each step, for every open increment it is scheduled for, with what is missing; or the open steps the change touches and does not name |
| Which open increments have nothing left | a read view; the increments, by id | those whose every step reads done or is wanted no more, at least one done, each with how many are done |
| What is accepted and scheduled for nothing | a read view; the records a write left newly accepted with the open increments; or the kept results, how many to show and the time allowed | the accepted requirements and ideas among them, or in the whole design, that no increment or release still to come holds, and that nothing else answers for |

### Asked of `planning` by the reports of `checks`

| Ask | Given | Answer |
|---|---|---|
| Every open increment | a read view and its kept results | reflow2's `open_increments`: each with how much of it is delivered, how long since it moved, and its signs, oldest first |
| The open increments as they stand now | the same; the increment the session holds; the time allowed | the one being worked on with what is next in it, the ones with every step done, the one that moved last, and when each other one last moved |

### Asked by `planning` of the modules below it

One trait, `Below`. The program's answer is `AsItRuns`; a test answers it itself.

| Ask | Given | Answered by |
|---|---|---|
| The reading of delivery over a view | the view, and the kept results where the caller has them | `checks`, as its trait `ReadsDelivery` |
| What is scheduled for a moment now | the view, the moment | `kinds`: the reader a delete of a schedule is held to |
| The snapshots that keep a record's earlier content | the view, the record | `kinds`, oldest first |
| Whether a moment's plan is on the record, and the decisions that have withdrawn a moment | the view, the moment | `kinds` |
| Plan or revise the epoch, with this module's checks asked between its checks and its write | a batch, the epoch's arguments, the ask | `kinds` |
| Schedule an item; draw what one needs first; sign as the approver, and whether they may; file a snapshot; say what a change event changed and pin it | a batch, and what each names | `kinds`, each by the body its own tool runs |
| Take items off a moment | a batch, the moment, the items | `kinds`, which looks first that the whole plan is on the record |

## 3. Rules that hold

1. **A reading writes nothing, and a write goes through `kinds`.** Every check of a write runs before the first record or link
   is written, one refusal names every problem, and no link is put or taken off past a rule `kinds` keeps.
2. **It works out no delivery.** Whether a thing is delivered is `checks`' one reading, asked and never repeated.
3. **What is current is worked out once**, by one function every reading shares, so two replies do not name different
   increments.
4. **It keeps nothing between calls.** What the session holds is handed in.
5. **It counts items and no time.** No duration, date to come or person is read or answered. The day a piece of work last
   moved is one a record already says.
6. **A design with no increment is answered at the cost of the one ask that finds none.**

## 4. Failures

| Failure | When | What it carries |
|---|---|---|
| Stopped | the call was stopped while a read ran, or its time was used in the reading of what stands now | nothing; no part of an answer is given |
| Storage failed | any read | the store's message, unchanged |
| The plan a snapshot holds cannot be read | `arrival_delta` | why, as reflow2 words it |
| A write is refused | planning an increment, or closing one | every problem at once, in the words a client reads; nothing is written |

## 5. Different from reflow2 0.105.0

Nothing by this module's making. The differences in what these readings say are listed in
[interface 10](10-the-tools-as-a-client-sees-them.md), section 8, as they were.

## 6. Decided by the owner, and not decided

Decided on 2026-12-30: the module exists, holds everything about increments, may use the five modules named above, is
used by `tools` alone, and flo2-core can be built without it; durations, dates and people are not in it.

Not decided: what this document says beyond that.

## 7. The names in the code

Every name `planning` makes public, beside what it belongs to in this document. A test reads this section and fails when it
and the module's public names differ, either way (`crates/host/tests/public_names.rs`). A name that is not here is private
to the module.

| What it belongs to | Names in `planning` |
|---|---|
| What it asks of the modules below, and the program's answer (section 2) | `planning::Below`, `planning::AsItRuns` |
| What `checks`' reports ask (section 2) | `planning::open_increments::open_increments`, `planning::now::increments_now` |
| For the field `increments_reached` of `propagate_from`'s reply ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11), asked by its handler after the walk: which open increments the walk's radius reaches, with how many records the radius holds (section 3) | `planning::reached::increments_reached` |
| For `arrival_delta`, and its reading of one increment's unfinished items for `close_increment` | `planning::arrival::arrival_delta`, `planning::arrival::unfinished_items`, `planning::arrival::ArrivalDelta`, `planning::arrival::ScheduledItem`, `planning::arrival::ScheduleOutcome`, `planning::arrival::PlanRevision`, `planning::arrival::BaselineSource` |
| `plan_epoch` with an increment's steps: a step as the call gives it, what the call wrote, and the increment's plan as the reply says it | `planning::plan::plan`, `planning::plan::Step`, `planning::plan::Planned`, `planning::plan::IncrementPlan`, `planning::plan::ScheduledStep`, `planning::plan::NeedDrawn` |
| `close_increment`: an increment closed as deferred, dropped or superseded, each unfinished item's answer, what is read as unfinished, and what the close wrote | `planning::close::close`, `planning::close::CloseIncrement`, `planning::close::LeftoverAnswer`, `planning::close::Unfinished`, `planning::close::Closed`, `planning::close::LeftoverOutcome` |
| For the field `increment` of a write's reply ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11), asked by `tools` after a write's commit: which increment is current, with the open increments it was worked out from and what an id reads that is not an open increment; whether the design itself tells that it is the one worked on; and which open increments a write touched (section 3) | `planning::increment::current`, `planning::increment::told_by_the_design`, `planning::increment::touched`, `planning::increment::Current`, `planning::increment::NotOpen` |
| For the field `current_increment` of `what_next`'s reply ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11), asked by `what_next`'s handler beside the bands: what is next in the current increment; what it answers, with what is scheduled for the current increment and one unfinished item as it is named (section 3) | `planning::increment::next_in_current`, `planning::increment::NextInCurrent`, `planning::increment::Scheduled`, `planning::increment::NextItem` |
| For the member `accepted_unscheduled` of a write's `increment` and the field `accepted_unscheduled` of `loop_status`'s and `graph_report`'s replies ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11; 2026-12-17, with step 7 of the increment "increments have teeth"): which of the records a write left newly accepted are scheduled for nothing, asked by `tools` after a write's commit; every accepted requirement and idea of the design that is scheduled for nothing, asked by the two handlers, which answers nothing on a design with no open increment; and what they answer ([detailed design 15](../detailed-design/15-planning.md), "What is accepted and scheduled for nothing") | `planning::unscheduled::unscheduled_among`, `planning::unscheduled::accepted_unscheduled`, `planning::unscheduled::AcceptedUnscheduled`, `planning::unscheduled::UnscheduledItem` |
| For a step of an increment ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "`add_change_event`: the argument `finishes`"; 2026-12-28), asked by `tools`: each step named, for every open increment it is scheduled for, with what it is missing to read done; the open steps a change touches and does not name; and the open increments with nothing open left, each with how many of its steps are done | `planning::step::steps_read`, `planning::step::steps_not_named`, `planning::step::nothing_left`, `planning::step::Step`, `planning::step::Missing` |
| For the member `sooner` of a write's `increment` ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "Every write: what `increment` says of work that is moved sooner"; 2026-12-30), asked by `tools` after a write's commit with the design as the write found it: what the write put before work it stood after, every unfinished step that needs, in an order they can be done in, which of them wait on nothing, the longest chain, the increments pushed back, and for how many no need is recorded; none when it moved nothing sooner | `planning::sooner::sooner`, `planning::sooner::Sooner`, `planning::sooner::NeededFirst`, `planning::sooner::Named` |
| For a write that says the session goes on to another increment ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the argument `working_on`"; 2026-12-30), asked by `tools` before the commit, of the design as the write will leave it: the increment the session leaves, with how many of its steps are done, when it is finished, open and not marked as waiting for a person; none when the session may go on | `planning::leaving::left_unmarked`, `planning::leaving::Unmarked` |

## 8. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what it is
given, in order, and what it answers. A test reads this section and fails when it and the code differ, either way
(`crates/host/tests/public_names.rs`).

```text
planning::Below::approved_by(batch: &mut dyn Writer, epoch_id: &str, who: &str, acted_at: Option<&str>) -> Result<Result<(), String>, GraphError>
planning::Below::changed(batch: &mut dyn Writer, event: &str, record_type: &str, id: &str) -> Result<(), Refused>
planning::Below::delivery<'a>(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Box<dyn ReadsDelivery + 'a>
planning::Below::may_approve(batch: &dyn Writer, who: &str, tool: &str) -> Result<Result<(), String>, GraphError>
planning::Below::need(batch: &mut dyn Writer, args: DependsOn) -> Result<Linked, Refused>
planning::Below::pin(batch: &mut dyn Writer, event: &str, at: &str) -> Result<(), Refused>
planning::Below::plan_is_recorded(view: &dyn Reader, moment: &str) -> Result<bool, Refused>
planning::Below::plan_of(view: &dyn Reader, moment: &str) -> Result<Plan, GraphError>
planning::Below::plan_the_epoch(batch: &mut dyn Writer, args: AddEpoch, nulled: &[String], ask: &mut Asks<'_>) -> Result<Written, Refused>
planning::Below::record_scope_change(batch: &mut dyn Writer, id: &str, change: ScopeChange<'_>) -> Result<String, Refused>
planning::Below::schedule(batch: &mut dyn Writer, args: ScheduleFor) -> Result<Linked, Refused>
planning::Below::set_closed(batch: &mut dyn Writer, epoch: &Record, status: &str, reason: Option<&str>, superseded_by: Option<&str>) -> Result<(), Refused>
planning::Below::snapshot(batch: &mut dyn Writer, at: &str, epoch: &Record) -> Result<String, GraphError>
planning::Below::snapshots_of(view: &dyn Reader, id: &str) -> Result<Vec<Record>, GraphError>
planning::Below::take_off(batch: &mut dyn Writer, moment: &str, items: &[&str]) -> Result<(), Refused>
planning::Below::withdrawn_by(view: &dyn Reader, moment: &str) -> Result<Option<String>, GraphError>
planning::arrival::arrival_delta<B: Below>(view: &dyn Reader, kept: &dyn Kept, target_type: &str, target_id: &str) -> Result<ArrivalDelta, ChecksError>
planning::arrival::unfinished_items<B: Below>(view: &dyn Reader, epoch_id: &str) -> Result<Unfinished, ChecksError>
planning::close::close<B: Below>(batch: &mut dyn Writer, args: CloseIncrement, unfinished: &Unfinished) -> Result<Closed, Refused>
planning::increment::current<B: Below>(view: &dyn Reader, sent: Option<&str>, held: Option<&str>) -> Result<Current, ChecksError>
planning::increment::next_in_current<B: Below>(view: &dyn Reader, kept: &dyn Kept, held: Option<&str>, show: usize) -> Result<Option<NextInCurrent>, ChecksError>
planning::increment::told_by_the_design<B: Below>(view: &dyn Reader, epoch_id: &str) -> Result<bool, ChecksError>
planning::increment::touched(view: &dyn Reader, ids: &BTreeSet<String>, events: &BTreeSet<String>, open: &[Open]) -> Result<BTreeSet<String>, ChecksError>
planning::leaving::left_unmarked<B: Below>(view: &dyn Reader, from: &str, to: &str) -> Result<Option<Unmarked>, ChecksError>
planning::now::increments_now<B: Below>(view: &dyn Reader, kept: &dyn Kept, held: Option<&str>, until: Until) -> Result<IncrementsNow, ChecksError>
planning::open_increments::open_increments<B: Below>(view: &dyn Reader, kept: &dyn Kept) -> Result<OpenIncrements, ChecksError>
planning::plan::plan<B: Below>(batch: &mut dyn Writer, args: AddEpoch, nulled: &[String], steps: Vec<Step>) -> Result<Planned, Refused>
planning::reached::increments_reached<B: Below>(view: &dyn Reader, kept: &dyn Kept, radius: &BlastRadius) -> Result<Option<IncrementsReached>, ChecksError>
planning::sooner::sooner<B: Below>(before: &dyn Reader, after: &dyn Reader, list: &ChangeList) -> Result<Option<Sooner>, ChecksError>
planning::step::nothing_left<B: Below>(view: &dyn Reader, ids: &BTreeSet<String>) -> Result<Vec<(String, usize)>, ChecksError>
planning::step::steps_not_named<B: Below>(view: &dyn Reader, event: &str, named: &BTreeSet<String>) -> Result<Vec<Step>, ChecksError>
planning::step::steps_read<B: Below>(view: &dyn Reader, ids: &[String]) -> Result<Vec<Step>, ChecksError>
planning::unscheduled::accepted_unscheduled<B: Below>(view: &dyn Reader, views: &dyn Kept, show: usize, until: Until) -> Result<Option<AcceptedUnscheduled>, ChecksError>
planning::unscheduled::unscheduled_among<B: Below>(view: &dyn Reader, accepted: &[(String, String)], open: &[Open]) -> Result<Vec<UnscheduledItem>, ChecksError>
```
