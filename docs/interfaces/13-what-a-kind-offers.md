# Interface 13: what a kind offers

**Status: proposed on 2026-12-03. On that day the owner agreed that this document be written. It settles nothing
new: each line is taken from the document it cites and is as agreed, or as little agreed, as it is there.** It is
one of the four interface documents added to section 4 of the [module list](../modules.md) when a count showed
that sixteen allowed uses between modules had no document. It says what the modules that may use `kinds` ask of
it directly.

**Built:** `kinds` holds code, since build 1 of 8.

Build 7 of 8 built the checks that need a caller the gateway names: that an approver is the caller, and no settle
with nobody established (step 4); and an acknowledgement on a design served for others recorded, or refused, as
reflow2 does it there (step 5, 2026-12-21; section 8, point 5).

It is built on interfaces [4 (a kind's rules)](04-a-kinds-rules.md), [6 (a check)](06-a-check.md),
[7 (a tool)](07-a-tool.md) and [8 (find a design by its id)](08-find-a-design-by-its-id.md), and on the `kinds`
entry of the module list.

**How it stands to interface 4.** Interface 4 is what `kinds` registers with `graph`, and when `graph` runs it.
This document is the other half: what another module asks of a kind by calling it.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `kinds` | each kind's constructor and status moves, the writer's credit, and what a kind says about one of its records |
| Uses | `tools` | its handlers call a kind's constructor or status move; it has every unit register its rules, once, when it puts a design together |
| Uses | `callpath` | asks for the writer's credit, once per batch, before the commit |
| Uses | `checks` | asks what a kind says about one of its records, and writes through a kind's constructor |
| Uses | `planning` | asks what is on the record of a moment's plan and what has withdrawn a moment, uses rules of plain data (the days, which status is an open increment's), and writes an increment, its steps and its close through the functions of the epoch, the schedule, the change event and the signature ([interface 18](18-increments.md); added 2026-12-30) |
| Uses | `sysml` | the formula of a kept calculation ([interface 20](20-a-design-in-sysml.md); added 2027-01-01) |
| Uses | `hub` | makes its own records through a kind's functions, as `checks` does (decided on 2026-12-04; section 2). Since 2026-12-26 the handler in `tools` hands it those functions, and what `kinds` read for it |

```mermaid
flowchart TB
  tools["tools: a handler"]
  callpath["callpath"]
  checks["checks"]
  hub["hub"]
  kinds["kinds: one unit per kind"]
  batch["a write batch or a read view (interface 3)"]
  tools -- "make this record; move this status; draw this link" --> kinds
  callpath -- "credit the writer of this batch" --> kinds
  checks -- "what does this kind say about this record" --> kinds
  hub -- "make this record" --> kinds
  kinds -- "reads and writes" --> batch
  kinds -- "fields for the reply, or a refusal in the kind's words" --> tools
```

## 2. What crosses

### Asked by a handler in `tools`

| Ask | Given | Answer |
|---|---|---|
| Register your rules | the open design being put together | done (interface 4, section 4). Asked once for each unit |
| The definitions | nothing | the definitions `views` and `search` need, as data: the withdrawn set, the design network and, since 2026-12-17, the table of chains by which a record touches an open increment for `views`, the link types of a hit's linked records for `search`. `tools` hands them on when it attaches each (added 2026-12-05); and the network of a design's parts, which `checks` builds through `views` on each run (added 2026-12-13, build 5 step 7) |
| Make a record of this kind | a write batch, which carries the writer's facts; the tool's arguments | the record, and named fields for the reply; or a refusal in the kind's own words |
| Move a status | a write batch; the record; the status asked for; the tool's arguments | the same |
| State what an interface's consumer must agree with | a write batch; the interface's id; the fields given | the record as stored, every field not given kept; or a refusal: the interface is not there (added 2026-12-15, build 5 step 16) |
| Draw a typed link | a write batch; both ends; the tool's arguments | the same. For `draw_edges`, every item is checked and nothing is written if one fails |
| Plan or revise an epoch, with the caller's own checks in between | a write batch; the epoch's arguments, as for "make a record of this kind"; an ask of the caller's | the epoch as written; or a refusal: the epoch's own, or then the caller's, which is asked once every check here has passed, handed the batch and the status the epoch will read, and nothing written either way (2026-12-30; asked by `planning`, [interface 18](18-increments.md)) |
| Take items off a moment | a write batch; the moment; the items | done, each item's schedule link gone; or a refusal, in the words of the rule that a delete does not lose a plan, while no snapshot of the moment holds its whole plan as it stands, with nothing taken off (2026-12-30; asked by `planning`'s close) |

These are the 37 tools the module list gives to `kinds` (33 until 2026-12-14). Which rules run in a constructor, and which are
registered with `graph` so that `create_node` meets them too, is the table in interface 4, section 7.

**What "a write batch" and "a read view" are here (2026-12-23).** Every ask of this section is given them as what they are
asked for and not as `graph`'s own types: the write asks a kind makes of a batch (`Writer`, [interface
3](03-read-view-and-write-batch.md), section 3), and the read asks. "The text index" is the one ask a kind makes of it
([interface 15](15-text-search.md), section 2), and the derived results are the ones a module holds ([interface
14](14-derived-results.md), section 2). `tools` hands in the batch, the view, the results and the index it has, as before.

**Marked as having answered (added 2026-12-17; increment "a change leaves something owed", step 1).** No ask is
added and none changes what it is given or what it answers. Three of the units' writes also ask `graph` to mark a
record as having answered ([interface 3](03-read-view-and-write-batch.md), section 3 and rule 9), a time kept beside
the record and outside its properties, which no reply shows:

| A record | is marked when | and not when |
|---|---|---|
| A file | a checksum is accepted for it, by `set_artifact_checksums` or with a change event that carries checksums, which go through one function; the same checksum accepted again, which changes nothing of the file, marks it again. And when it is given its first checksum, by `add_artifact` or by `link_artifact` | the call only checked; the call was rejected for another item; a re-link sent the checksum the file holds or wrote another over it (what a moved checksum meant is said with `set_artifact_checksums`); a comparing pass found the file as the design holds it and marked it confirmed, since a file nobody changed has not answered a change of what it realizes |
| A check | a run's outcome is recorded for it, `passing` or `failing`, by `set_verification_status` or by `add_verification` with a status; the same run recorded again with the values the check holds marks it again | the status recorded is `planned`, `blocked`, `skipped` or `superseded`; a revise states no status |
| A check | it is stamped as compared with a real run that passed or failed it ("Stamp a check as compared", below), on every recording pass | the run skipped it or was blocked on it; the pass only looked |

A mark changes no property, so it makes no entry in the commit's list of changes. A write that used to commit
nothing, because it found everything as it stood, now commits the time alone: a run recorded with the same
values, a checksum accepted again, a recording pass of `reconcile_verification` made twice. The reading of the
times, which says what stands unanswered behind a source, is `checks`'
([interface 6](06-a-check.md), section 3), by the table of the direct thread `kinds` hands it (below, "Asked by
`checks`").

### Asked by `callpath`

| Ask | Given | Answer |
|---|---|---|
| Credit the writer | the batch; the records the batch touched; the writer's facts | done: `kinds` draws the author links through the batch, before the commit (interface 4, section 4) |
| Check the writer, before a write's batch is opened | a read view; who the write is for; the acting agent, if one is named | done; or the refusal in reflow2's words: no contributor has that id (with reflow2's hint when a name was given in place of an id), the id is an actor's where a contributor is needed, or the acting agent is not a contributor of the kind "automated agent". It reads by id and by the indexed `name`, and scans nothing (added 2026-12-05, [detailed design 12](../detailed-design/12-callpath.md)) |

### Asked by `checks`

| Ask | Given | Answer |
|---|---|---|
| What does this kind say about this record | a read view; the record | the kind's answer, for example whether a decision has been discontinued (interface 6, section 1) |
| Does this computed check count | a read view; the verification | whether it has its kept record. `kinds` holds the rule, and the checks that use it read it (interface 6, section 8) |
| Record an acknowledgement | a write batch; the findings' ids and reasons; the approver, if named | done: what reflow2 writes for `acknowledge_gaps`, by the decision unit (decided 2026-12-05, [detailed design 7](../detailed-design/07-checks.md), choice C3) |
| Record a question put for a finding | a write batch; the finding's id, the question and its evidence | done: what reflow2 writes on `gap_to_prompt`'s second pass, by the question unit (the same) |
| Whether a moment's plan is on the record, and what has withdrawn a moment | a read view; the moment | whether its latest snapshot holds its plan as it stands, or it has none; and the accepted decisions that have withdrawn it, as a refusal names them (2026-12-30; asked by `planning`) |

| The direct thread (added 2026-12-17, with the second part of step 1 of the increment "a change leaves something owed") | nothing: it is data, handed to `checks` by whoever asks for the reading | for each kind of source (a requirement that is not dropped, a decision while it is accepted, an interface) the rows that lead to it from an item that answers, a file or a check (what builds it, what checks it, and a file that documents or specifies it directly, the owner's choice of 2026-12-17): the item's type, the values of its standing with which it is no item, and the link types crossed at each step from the item to the source. `checks` reads what stands unanswered behind a source by it and names no record or link type of its own ([interface 6](06-a-check.md), section 3; [detailed design 6](../detailed-design/06-kinds.md), section 3, "The direct thread", which sets out every row) |

### Asked by a handler in `tools`, for `reconcile`

`reconcile` may not use `kinds` and writes nothing: it returns what is to be recorded, and the handler asks these
of `kinds` ([interface 17](17-the-design-compared-with-what-the-outside-reports.md), sections 3 and 5; decided
2026-12-14). The first was listed under `checks` until `reconcile_artifacts` moved. The first two are built
(build 5 step 10, 2026-12-15: the artifact unit's `drift.rs`), and the two checksum answers of the last row are
public for the handler. The two of the verification unit are built too (step 13, 2026-12-15: its
`reconciled.rs`), and "record a drift event" draws the link to a check as it does to a file.

| Ask | Given | Answer |
|---|---|---|
| Record a drift event | a write batch; the event's id, what it is about and what drifted; the file or check it depends on, if any | done: what reflow2 writes for a divergence, once, with its link, by the artifact unit |
| Mark a file confirmed | a write batch; the file; the caller's time | done: the date the file was last confirmed, by the artifact unit |
| Stamp a check as compared | a write batch; the check; the outcome; the caller's time, if given | done: the outcome, the time, and the time of a failed run apart, by the verification unit. The check's status is not touched |
| Mark a drift event resolved | a write batch; the event | done: the event marked resolved, by the verification unit |
| Is this record withdrawn; do these two checksums agree | a read view and a record's id; two checksums | the two answers `reconcile` is handed, from the decision kind and the artifact unit |

### Asked by `hub`

**Handed to it (2026-12-26).** `hub` still says which of these is asked, and when; it no longer names the function that
does it. The handler in `tools` hands it the three that write, and has the last row read before `hub` is called, so that
`hub` is tested with a stand-in for each. What is written, the refusals and their order did not change. A few small rules
of words alone `hub` calls itself: whether a pin may be declared as it is given, and the id a reference has.

| Ask | Given | Answer |
|---|---|---|
| Record a received requirement | a write batch; the requirement's id, name and words; the design and record it came from; the kind of hand-off; the sender, if named | done: what reflow2 writes for `receive_from_design`, by the requirement unit: the reference record, the proposed requirement with where it came from, its link for a piece or a derived requirement, the sender's author link (decided 2026-12-05, [detailed design 9](../detailed-design/09-hub.md), choice H1) |
| Record where a requirement or decision went | a write batch; the record; the design and record it went to; the kind of hand-off; the approver, if named | done: what reflow2 writes for `send_to_design`, by the requirement and decision units; a requirement moved out needs the owner's signature and is refused while still satisfied here (the same) |
| Write a pin (added 2026-12-22, build 8, step 2) | a write batch; the pin: the dependency's name, source, version and parts, the design it names, how it stands to this one, and where it is watched, with the fingerprint `hub` took | what reflow2 writes for `external_dependency`: the pin, revised when it is here, with its watch and its relation written whole, and a link to it from the project; the record, and what a revise moved. Or a refusal in reflow2's words, which `hub` also asks for before it looks for another design |
| The pins, the references and what was handed over (the same) | a read view | every pin of another design, which `checks` reads for its walk too; of the interfaces a pin names, the ones not here; every reference to a record in another design, with its links; every requirement received, and everything sent |

## 3. Rules that hold

1. **A unit reads and writes through the batch or view it is handed, and through nothing else** (interface 4,
   section 2).
2. **A refusal is passed up unchanged.** Its words are the tool's behaviour (interface 4, rule 4).
3. **A unit is handed the writer's facts, never the session** (interface 4, rule 9).
4. **The writer's credit is drawn inside the batch, before the commit, and its failure fails the batch**
   (interface 4, rule 10 and section 9).
5. **A question from `checks` writes nothing** (interface 6, rules 1 and 2).
6. **A write made for a report, or by `hub`, meets the same rules as any other write.** An acknowledgement that
   names no approver is recorded with a note, as reflow2 records it, by the decision kind, in its own words, on a
   person's own machine; it is refused when the design is served for others and the gateway names nobody, as reflow2
   refuses it there (interface 6, section 6; corrected 2026-12-05 from "refused", and on 2026-12-13, on the owner's
   word, from "refused when the call has nobody established": reflow2 0.105.0 refuses only when it is served for
   others, and records the acknowledgement with its note on a local design, where no writer is named). Behind the
   trusted gateway, with the caller established and no approver named, it is recorded with the same note, as reflow2
   records it there (built with build 7, step 5). A requirement `hub` makes meets the registered rules every write
   meets, and not the near-match check, as in reflow2 (decided on 2026-12-05,
   [detailed design 9](../detailed-design/09-hub.md), choice H1, changing the 2026-12-04 wording that named the
   near-match check). An acknowledgement whose id an accepted decision has withdrawn is refused, and nothing is
   written: it would answer nothing, and the refusal names the decision to take back first (2026-12-24, on the owner's
   word of the day before).
7. **The near-match check is the constructor's.** It asks `search` ([interface 15](15-text-search.md)) and also
   compares against the records the batch has made so far (interface 4, section 9).
8. **A unit does not scan.** Where it needs more than a key, a record's links or an indexed property give, it
   reads a derived result ([interface 14](14-derived-results.md); interface 4, rule 7). The exceptions are the
   reads listed in [detailed design 6](../detailed-design/06-kinds.md), section 6, each of one type and counted against a limit (added
   2026-12-05). Interface 4, rule 7, for registered rules, has no exceptions.

## 4. Failures

| Failure | When | What it carries |
|---|---|---|
| Refused by a kind's rule | a constructor, a status move or a typed link | the kind's refusal, unchanged |
| The credit failed | `callpath` asks for the writer's credit | the failure met; the batch fails with it |
| The writer or the acting agent cannot be recorded | `callpath` asks to check the writer | reflow2's words; no batch is opened and nothing is written |
| Storage failed, or stopped | any read or write | the failure, unchanged |

## 5. Different from reflow2 0.105.0

| In reflow2 | Here | Where it is said |
|---|---|---|
| Rules for one kind sit inside the general create, link and read functions | each rule is a unit's own, in its constructor or registered at a point | interface 4, section 8 |
| Every handler is a method of the one service type, and is handed the whole of it | a handler is handed a view or a batch and the caller's facts, and calls the kind's unit | interface 7, section 7 |
| The writer's credit is drawn when the call lets go of the design, and a failure there is only printed | it is asked for by `callpath` before the commit, and fails the batch | interface 4, section 8 |
| `close_increment` works out for itself which items scheduled for the increment are unfinished | the handler asks `planning` for the reading, `arrival_delta`'s, and hands the answer to its close (added 2026-12-16; `planning`'s since 2026-12-30) | [interface 18](18-increments.md), section 2; [detailed design 15](../detailed-design/15-planning.md), section 3 |
| `plan_epoch` writes the epoch and nothing else | given steps, `planning` also schedules each for the increment and draws the needs between them, through the bodies of `schedule_for` and `depends_on`; with none it writes what reflow2 writes (added 2026-12-16; `planning`'s since 2026-12-30) | section 2; [detailed design 15](../detailed-design/15-planning.md), section 3; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11 |
| The four tools that accept a requirement or a decision write the record and its signature, and nothing else | given `scheduled_for`, the tool's handler asks the schedule unit, after the accepting unit has answered and in the same batch, to schedule the accepted record for the open increment named, through the body of `schedule_for`; with none it writes what reflow2 writes (2026-12-17, with step 7 of the increment "increments have teeth") | section 2; [detailed design 6](../detailed-design/06-kinds.md), section 3, "Accepting into an increment"; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11 |

## 6. Decided by the owner

Decided on 2026-12-03:

- **That this document be written**, with interfaces 14, 15 and 16, so that every allowed use between two modules
  has a document. No "may use" list is changed by it.

Decided on 2026-12-04:

- **`hub` makes its records through the kind's own constructor**, as `checks` does, so the same rules apply to
  every write (section 2; rule 6). No "may use" list is changed by it.

Decided on 2026-12-05, with [detailed design 6](../detailed-design/06-kinds.md):

- **The shape in which a unit is asked** (choice K1): a typed function for each tool, with an arguments type of
  its own, and one "register your rules" and one "the definitions" for all units. The handler in `tools` reads
  the tool's JSON into the arguments type.
- **What `kinds` writes for `views` and `search`**: "the definitions" (section 2), as decided with detailed
  designs 4 and 5 (choices V1 and T6).
- **The reads of every record of one type that a unit may make** (choice K4), listed in rule 8.

Decided on 2026-12-05, with [detailed design 7](../detailed-design/07-checks.md):

- **The three writes of `checks` are functions of the kind's units** (choice C3), each writing exactly what
  reflow2 writes, with reflow2's fixed ids; not the public constructors, whose ids and refusals differ (section 2).
- **The two writes of `hub`** (with [detailed design 9](../detailed-design/09-hub.md), choice H1): functions of the requirement and decision
  units that write what reflow2 writes. Read from reflow2 0.105.0's source: `receive_from_design` runs no
  near-match check, and the received requirement always lands proposed, so it settles nothing; `send_to_design`
  with `moved` needs the owner's signature. The registered rules run on both. This changes the 2026-12-04 point
  above, which named the near-match check.
- **An unsigned acknowledgement** is recorded with reflow2's note on a person's own machine, and refused when the
  design is served for others and the gateway names nobody (rule 6, corrected 2026-12-13).

Decided on 2026-12-05, with [detailed design 12](../detailed-design/12-callpath.md):

- **`callpath` asks `kinds` to check the writer** (section 2), before a write's batch is opened. Interfaces 7
  (stage 4) and 9 (rule 1) said `callpath` checks the writer through `kinds`, and this document listed no ask
  for it.

## 7. Not decided

- **Which questions `checks` asks of each kind.** Each is listed when the check that asks it is brought over
  (interface 6, section 8).

## 8. What a check of this interface would show

For step 4.

- Each of the 37 tools the module list gives to `kinds` reaches its record through a unit of `kinds`; no handler
  writes such a record straight through the batch (read from the crates' sources).
- `callpath` asks for the writer's credit exactly once for each batch it commits (counted).
- A write naming a writer the design does not hold is refused before its batch is opened, and the read counter
  shows no read of every contributor.
- A question `checks` asks of a kind leaves the commit number as it was (*checked with build 5, step 6:
  `the_checks_leave_the_commit_number_where_it_was`*), and stays within a number of reads set for it (read
  counter; *checked with build 5, step 11, the owner's word of 2026-12-13: a reference's target, one read; a
  record's kept earlier versions, one read and three for each version kept; how built a component is, three reads
  and two for each capability, file or check linked to it. None asks for a whole type, and each reads the same at
  1,000 and at 10,000 records: `a_question_the_checks_ask_of_a_kind_stays_within_the_reads_set_for_it`*).
- An acknowledgement recorded by a report tool with no approver named, on a person's own machine, is recorded with
  reflow2's note (*checked with build 5, step 6, against reflow2's own replies*); on a design served for others
  where the gateway names nobody, it is refused in reflow2's words (*checked with build 7, step 5, on 2026-12-21,
  against reflow2 0.105.0 served for others over HTTP*). The two were the other way round until 2026-12-13 (the
  owner's word). The second half waited for build 7, the first to serve designs for others. As checked: behind the
  trusted gateway, an approver must be the caller it named, and one naming anyone else is refused before anything is
  written; with the caller established and no approver named, the acknowledgement is written, credited to the caller
  and signed by nobody, and the reply carries reflow2's note; a call the gateway names nobody on, and any call to a
  program started with no gateway named, is refused, signed or not, with nothing written; and a check only of such a
  call lists the same refusals
  (`crates/host/tests/over_http.rs::an_acknowledgement_served_for_others_is_recorded_and_refused_as_reflow2_does`,
  31 calls captured from reflow2, with each acknowledgement as stored; and the decision unit's own test,
  `served_for_others_an_acknowledgement_is_signed_by_the_caller_or_by_nobody`).
- A second acknowledgement of a finding is refused while the first is withdrawn, writes nothing, and is recorded once
  the withdrawal is taken back (the decision unit's
  `a_second_acknowledgement_is_refused_while_the_first_is_withdrawn`).
- No source of `hub` writes a requirement, a decision or another kind's record straight through the batch (read
  from the crate).
- A file whose checksum is accepted, or which is given its first, is marked as having answered, and the same
  checksum accepted again moves the time; a check whose run is recorded as `passing` or `failing` is marked, and
  the same values recorded again move the time; a check a real run passed or failed is marked on every recording
  pass; and none of the cases in the table's last column marks anything (*checked 2026-12-17 by the units' own
  tests in `checksums.rs`, `register.rs`, `verification.rs` and `reconciled.rs`*).
- Everything the direct thread names is in the schema, every row of it can be drawn, a file that describes a
  source is behind it by the direct hop only, and behind what a decision governs stands what builds and checks
  behind a requirement (*checked 2026-12-17 by three tests beside the table, in `common/definitions.rs`*).
- Every function of section 10 is asked with nothing real below `kinds`: a write through the stand-in batch, a reading of
  the stand-in view and results, the near-match check on the stand-in for the index; a read that fails is told from a
  refusal, and an index that fails refuses nothing. The same asks on the real design, results and index leave the same
  records, times and links (added 2026-12-23; `crates/kinds/tests`, and the tests beside each unit).
- `kinds` uses no code of a session, a connection or a gateway: no such crate, module or type (read from its
  dependencies and its imports). Quoting reflow2's words about the gateway, and reading how a writer was
  established, are not such code.

*Changed on the owner's word of 2026-12-12* (build 4's check sets): the last point said "The sources of `kinds` name
no session, connection or gateway (read from the crate)". As worded it would fail on what is allowed: `kinds`
quotes reflow2's refusal words about the trusted gateway, and its signature rule reads whether the gateway named
the caller, a fact `graph` hands in, not a session. The fourth and fifth points moved to builds 5 and 7 the same
day, since what they check comes with those builds.

## 9. The names in the code

Every name `kinds` makes public, beside the unit it belongs to. A test reads this section and fails when it and
the module's public names differ, either way (`crates/host/tests/public_names.rs`; `kinds` came under it on
2026-12-15). A name that is not here is private to the module. Each name has one path: a name is written by the
unit that defines it, and no unit hands on another's. Changing what `kinds` offers means changing this table in
the same pull request.

A unit's constructor takes its arguments as one type and answers with another, so most rows hold a function, the
type it is handed and the type it answers with. Two units each have a type named `Drawn`: the one among the shared parts holds the sentences a reply says of
links drawn, and the one among the typed links holds what `draw_edges` answers.

| What it belongs to | Names in `kinds` |
|---|---|
| Registering every unit's rules once, while a design is put together ([interface 4](04-a-kinds-rules.md), rule 6), and a unit's refusal (section 4) | `kinds::Refused`, `kinds::register_rules` |
| The unit of a Requirement: `add_requirement`, `set_requirement_status`, `set_requirement_lineage`, and where a failed check routes | `kinds::requirement::AddRequirement`, `kinds::requirement::Added`, `kinds::requirement::LOOP_HINT`, `kinds::requirement::SetRequirementLineage`, `kinds::requirement::SetRequirementStatus`, `kinds::requirement::StatusMoved`, `kinds::requirement::add`, `kinds::requirement::route_to`, `kinds::requirement::set_lineage`, `kinds::requirement::set_status` |
| A Requirement handed to another design and received from one (`send_to_design`, `receive_from_design`) | `kinds::requirement::handoff::Handoff`, `kinds::requirement::handoff::Handoff::as_str`, `kinds::requirement::handoff::ReceiveFromDesign`, `kinds::requirement::handoff::Received`, `kinds::requirement::handoff::SendToDesign`, `kinds::requirement::handoff::Sent`, `kinds::requirement::handoff::receive`, `kinds::requirement::handoff::received`, `kinds::requirement::handoff::send`, `kinds::requirement::handoff::sent` |
| The pin of another design: its shape, its watch, reading the pins and writing one (section 2, "Asked by `hub`"; added 2026-12-22) | `kinds::common::pin::DESIGN_DEPENDENCY`, `kinds::common::pin::Declared`, `kinds::common::pin::MEMBER_RELATIONS`, `kinds::common::pin::Pin`, `kinds::common::pin::Pin::is`, `kinds::common::pin::Pin::of`, `kinds::common::pin::Pin::read`, `kinds::common::pin::Pin::watch`, `kinds::common::pin::Watch`, `kinds::common::pin::WatchedAt`, `kinds::common::pin::WatchedAt::place`, `kinds::common::pin::declare`, `kinds::common::pin::fingerprint_by_hand`, `kinds::common::pin::interfaces_not_here`, `kinds::common::pin::may_declare`, `kinds::common::pin::pins`, `kinds::common::pin::stated` |
| The references a design keeps to records in other designs, with their links (the same) | `kinds::common::design_reference::Reference`, `kinds::common::design_reference::ReferenceLink`, `kinds::common::design_reference::references` |
| The same references without their links, each by its id, the other design's and the record's there: for a change's spread carried into a design from another (interface 8, section 3; added 2026-12-22, build 8, step 4) | `kinds::common::design_reference::kept_references` |
| The id a design keeps the reference to a record of another design by, for what a write names there (interface 8, section 3; added 2026-12-25) | `kinds::common::design_reference::reference_id` |
| The other design such an id is of, for what a hub's records name (interface 8, section 3; added 2027-01-01); and whether the records of a type are of the design that holds them, and not people, pins, references or what was kept of a record | `kinds::common::design_reference::design_of_reference`, `kinds::common::design_reference::is_of_the_design_itself` |
| Which version of its source a design describes: said, and read back ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "`reconcile_artifacts`: the argument `source`"; added 2026-12-28) | `kinds::common::described_source::DescribedSource`, `kinds::common::described_source::DESCRIBED_SOURCE`, `kinds::common::described_source::described_sources`, `kinds::common::described_source::describe_source`, `kinds::common::described_source::described_source_id` |
| The unit of a Capability: `add_capability`, `set_capability_status`, and the hints its replies end with | `kinds::capability::AddCapability`, `kinds::capability::Added`, `kinds::capability::SetCapabilityStatus`, `kinds::capability::StatusMoved`, `kinds::capability::THREAD_DRAWN_HINT`, `kinds::capability::WIRE_SATISFIES_HINT`, `kinds::capability::add`, `kinds::capability::set_status` |
| The unit of a Component: `add_component` | `kinds::component::AddComponent`, `kinds::component::Added`, `kinds::component::add` |
| The unit of an Interface: `add_interface`, `set_interface_spec` | `kinds::interface::AddInterface`, `kinds::interface::Added`, `kinds::interface::SetInterfaceSpec`, `kinds::interface::add`, `kinds::interface::set_spec` |
| The unit of a Constraint: `add_constraint` | `kinds::constraint::AddConstraint`, `kinds::constraint::Added`, `kinds::constraint::LOOP_HINT`, `kinds::constraint::Target`, `kinds::constraint::add` |
| The unit of a calculation (added 2026-12-31): the `calculation` of `add_constraint` and the `calculations` of `add_decision`, what the reply says of each, and what a batch's writes set off ([detailed design 6](../detailed-design/06-kinds.md), section 3, "A number worked out, and kept in step") | `kinds::calculation::Followed`, `kinds::calculation::InputOf`, `kinds::calculation::ToWorkOut`, `kinds::calculation::WorkedOut`, `kinds::calculation::followed` |
| The formula of a kept calculation, as a person reads it, asked by `sysml` ([interface 20](20-a-design-in-sysml.md); added 2027-01-01) | `kinds::calculation::formula_kept` |
| The unit of a Decision: `add_decision`, `set_decision_status`, `set_quality_target`, sending one on, and whether a status reads discontinued | `kinds::decision::AddDecision`, `kinds::decision::DecisionAdded`, `kinds::decision::SetDecisionStatus`, `kinds::decision::SetQualityTarget`, `kinds::decision::StatusMoved`, `kinds::decision::add`, `kinds::decision::discontinued`, `kinds::decision::landing_hint`, `kinds::decision::send`, `kinds::decision::set_quality_target`, `kinds::decision::set_status` |
| The accepted Decision that acknowledges a finding, as the report tools record it ([interface 6](06-a-check.md), section 4) | `kinds::decision::acknowledge::Acknowledge`, `kinds::decision::acknowledge::record_acknowledgement` |
| The unit of a Question: `ask_question`, `answer_question`, and the question that records a finding was put to someone | `kinds::question::AnswerQuestion`, `kinds::question::AnswerQuestion::named`, `kinds::question::Answered`, `kinds::question::AskQuestion`, `kinds::question::Asked`, `kinds::question::PutForFinding`, `kinds::question::answer`, `kinds::question::ask`, `kinds::question::record_put_for_finding` |
| The unit of a finding: `record_finding` | `kinds::finding::RecordFinding`, `kinds::finding::Recorded`, `kinds::finding::record` |
| Whether the cause of a defect was looked for (2026-12-28; [detailed design 6](../detailed-design/06-kinds.md)): the property that holds the answer, the answer as it is read and written, and why a finding may not be written without it, asked by `tools` in the general record writes; `checks` reads the answer | `kinds::root_cause::ROOT_CAUSE`, `kinds::root_cause::DEFECT`, `kinds::root_cause::FEWEST_CANDIDATES`, `kinds::root_cause::RootCause`, `kinds::root_cause::RootCause::kept`, `kinds::root_cause::RootCause::of`, `kinds::root_cause::Candidate`, `kinds::root_cause::Standing`, `kinds::root_cause::refused`; and where a finding that is no defect says what a cause is (2026-12-30) `kinds::root_cause::cause_said` |
| The moves of a record's status, kept on the record by the write itself (2027-01-01; [detailed design 6](../detailed-design/06-kinds.md)): the property that holds them, and what a line says where nobody was named | `kinds::status_moves::STATUS_MOVES`, `kinds::status_moves::UNKNOWN` |
| What a person said of undoing a decision that much rests on (2026-12-31; [detailed design 6](../detailed-design/06-kinds.md)): the property that holds the answer, and the answer as it is read and written. When it is asked for is `tools`' to say | `kinds::undoing::IF_UNDONE`, `kinds::undoing::IfUndone`, `kinds::undoing::IfUndone::kept`, `kinds::undoing::IfUndone::of` |
| The unit of a Verification: `add_verification`, `set_verification_status` | `kinds::verification::AddVerification`, `kinds::verification::Added`, `kinds::verification::SetVerificationStatus`, `kinds::verification::StatusMoved`, `kinds::verification::VerifyTarget`, `kinds::verification::DOES_NOT_SHOW`, `kinds::verification::add`, `kinds::verification::set_status` |
| A statistical test on a Verification, as its record is read and as it is written; `checks` reads the first | `kinds::verification::hypothesis_test::AlphaSpent`, `kinds::verification::hypothesis_test::CriteriaLock`, `kinds::verification::hypothesis_test::CriteriaLock::attached_at`, `kinds::verification::hypothesis_test::CriteriaLock::fields`, `kinds::verification::hypothesis_test::CriteriaLock::holds_its_own`, `kinds::verification::hypothesis_test::CriteriaLock::its_own`, `kinds::verification::hypothesis_test::CriteriaLock::of`, `kinds::verification::hypothesis_test::CriteriaLock::records`, `kinds::verification::hypothesis_test::CriteriaLock::shown`, `kinds::verification::hypothesis_test::HypothesisTest`, `kinds::verification::hypothesis_test::HypothesisTest::is_held`, `kinds::verification::hypothesis_test::HypothesisTest::level`, `kinds::verification::hypothesis_test::HypothesisTest::n_shown`, `kinds::verification::hypothesis_test::HypothesisTest::named`, `kinds::verification::hypothesis_test::HypothesisTest::not_rejected`, `kinds::verification::hypothesis_test::HypothesisTest::of`, `kinds::verification::hypothesis_test::HypothesisTest::own_criteria`, `kinds::verification::hypothesis_test::HypothesisTest::p_shown`, `kinds::verification::hypothesis_test::HypothesisTest::supported`, `kinds::verification::hypothesis_test::LockedField`, `kinds::verification::hypothesis_test::EVIDENCE_NOT_PROOF`, `kinds::verification::record_test::AssumptionWritten`, `kinds::verification::record_test::TestRecorded` |
| What a comparison with the outside stamps on a Verification and marks on a drift, for `reconcile` ([interface 17](17-the-design-compared-with-what-the-outside-reports.md)) | `kinds::verification::reconciled::mark_drift_resolved`, `kinds::verification::reconciled::stamp_compared` |
| Whether a check failed when it last ran, whatever its status says, and the mark a run that skipped it after that leaves (2026-12-31) | `kinds::verification::reconciled::failed_when_it_last_ran`, `kinds::verification::reconciled::NOT_PASSED_SINCE` |
| How built a Component is, read from its files and checks, as `checks` and `views` ask it (section 2) | `kinds::artifact::BuildState`, `kinds::artifact::BuiltReading`, `kinds::artifact::ComponentBuild`, `kinds::artifact::ComponentBuild::has_evidence`, `kinds::artifact::ComponentBuild::of`, `kinds::artifact::ComponentBuild::reading`, `kinds::artifact::ComponentBuild::state`, `kinds::artifact::Evidence`, `kinds::artifact::built_reading`, `kinds::artifact::component_build`, `kinds::artifact::is_built_status` |
| The unit of an Artifact: `add_artifact`, `link_artifact`, `realizes` | `kinds::artifact::register::AddArtifact`, `kinds::artifact::register::Added`, `kinds::artifact::register::InputArg`, `kinds::artifact::register::LINK_LOOP_HINT`, `kinds::artifact::register::LinkArtifact`, `kinds::artifact::register::Linked`, `kinds::artifact::register::Realizes`, `kinds::artifact::register::RecordedInput`, `kinds::artifact::register::add_artifact`, `kinds::artifact::register::link_artifact`, `kinds::artifact::register::realizes` |
| An Artifact's checksums: `set_artifact_checksums`, a checksum's one spelling, and whether two agree | `kinds::artifact::checksums::Accept`, `kinds::artifact::checksums::Accepted`, `kinds::artifact::checksums::Checksums`, `kinds::artifact::checksums::NOT_MEASURED`, `kinds::artifact::checksums::SetChecksums`, `kinds::artifact::checksums::canonical_checksum`, `kinds::artifact::checksums::checksums_agree`, `kinds::artifact::checksums::set_artifact_checksums` |
| A drift between a file and its record, as `reconcile` records it, and a file marked confirmed ([interface 17](17-the-design-compared-with-what-the-outside-reports.md), rule 7) | `kinds::artifact::drift::DependsOn`, `kinds::artifact::drift::DriftEvent`, `kinds::artifact::drift::mark_confirmed`, `kinds::artifact::drift::record_drift_event` |
| The unit of a ChangeEvent: `add_change_event`, `snapshot_before_change`, `pin_at_epoch`, what a recorded change changed, and a change of scope recorded under an id of its own, for the close of an increment | `kinds::change_event::AddChangeEvent`, `kinds::change_event::Affected`, `kinds::change_event::AnswerArg`, `kinds::change_event::ChangeAdded`, `kinds::change_event::ChangeFile`, `kinds::change_event::Finishes`, `kinds::change_event::Recorded`, `kinds::change_event::ScopeChange`, `kinds::change_event::SnapshotBeforeChange`, `kinds::change_event::UNDATED`, `kinds::change_event::add_change_event`, `kinds::change_event::changed`, `kinds::change_event::pin_at_epoch`, `kinds::change_event::record_scope_change`, `kinds::change_event::snapshot_before_change` |
| The unit of claims and seats: `mint_seat`, a seat and whether a claim carrying it can be followed (2026-12-18, build 6 of 8, step 5); `claim_region`, a claim taken with its seat and answered with the liveness of that seat, and `release_claim` (2026-12-21, build 7 of 8, step 6) | `kinds::claims::Seat`, `kinds::claims::mint_seat`, `kinds::claims::Liveness`, `kinds::claims::Here`, `kinds::claims::seat_liveness`, `kinds::claims::ClaimRegion`, `kinds::claims::Claim`, `kinds::claims::claim_region`, `kinds::claims::release_claim` |
| The unit of a DesignEpoch and of a Release: `add_epoch`, `add_release`, whether a status reads closed and which do, an epoch set closed, and `plan_epoch`'s epoch with a caller's own checks before its write | `kinds::epoch::AddEpoch`, `kinds::epoch::AddRelease`, `kinds::epoch::Written`, `kinds::epoch::add`, `kinds::epoch::add_release`, `kinds::epoch::is_closed_status`, `kinds::epoch::CLOSED_STATUSES`, `kinds::epoch::plan_asking`, `kinds::epoch::set_closed`, `kinds::epoch::Asks` |
| `release_includes_all`: a Release's whole manifest in one call | `kinds::epoch::includes_all::Disposition`, `kinds::epoch::includes_all::Entry`, `kinds::epoch::includes_all::IncludesAll`, `kinds::epoch::includes_all::Manifest`, `kinds::epoch::includes_all::Outcome`, `kinds::epoch::includes_all::SnapshotReport`, `kinds::epoch::includes_all::StoredAs`, `kinds::epoch::includes_all::includes_all` |
| How a design starts: `genesis`, the first epoch's id, and `set_closure_criterion` with its five legs | `kinds::project_start::CLOSURE_LEGS`, `kinds::project_start::GENESIS_EPOCH_ID`, `kinds::project_start::Genesis`, `kinds::project_start::SetClosureCriterion`, `kinds::project_start::Started`, `kinds::project_start::genesis`, `kinds::project_start::set_closure_criterion` |
| The typed links: registering their rules, and what a reference to another design's record points at | `kinds::typed_links::DESIGN_NODE_REFERENCE`, `kinds::typed_links::reference_target`, `kinds::typed_links::may_stand_for_another`, `kinds::typed_links::stands_for`, `kinds::typed_links::register`; and whether a link that satisfies a requirement says how much of it (added 2026-12-23): `kinds::typed_links::says_nothing_of_coverage` |
| `draw_edges`: many typed links in one call, each run as its own tool, all or nothing | `kinds::typed_links::draw::Drawn`, `kinds::typed_links::draw::Drew`, `kinds::typed_links::draw::Failure`, `kinds::typed_links::draw::Item`, `kinds::typed_links::draw::RUNS`, `kinds::typed_links::draw::draw_edges`, `kinds::typed_links::draw::draw_one` |
| The typed link tools `draw_edges` runs that are not served on their own: each one's arguments and its body | `kinds::typed_links::link_tools::Allocate`, `kinds::typed_links::link_tools::Answers`, `kinds::typed_links::link_tools::CalibratedAgainst`, `kinds::typed_links::link_tools::CompliesWith`, `kinds::typed_links::link_tools::Constrains`, `kinds::typed_links::link_tools::Consumes`, `kinds::typed_links::link_tools::Contains`, `kinds::typed_links::link_tools::Decomposes`, `kinds::typed_links::link_tools::DependsOn`, `kinds::typed_links::link_tools::DeployTo`, `kinds::typed_links::link_tools::Documents`, `kinds::typed_links::link_tools::Imposes`, `kinds::typed_links::link_tools::Invalidates`, `kinds::typed_links::link_tools::Linked`, `kinds::typed_links::link_tools::OperatesIn`, `kinds::typed_links::link_tools::OwnedBy`, `kinds::typed_links::link_tools::PerformedIn`, `kinds::typed_links::link_tools::PinAtEpoch`, `kinds::typed_links::link_tools::Precedes`, `kinds::typed_links::link_tools::Provides`, `kinds::typed_links::link_tools::ReleaseIncludes`, `kinds::typed_links::link_tools::RequireResource`, `kinds::typed_links::link_tools::Satisfies`, `kinds::typed_links::link_tools::ViolatesRule`, `kinds::typed_links::link_tools::allocate`, `kinds::typed_links::link_tools::answers`, `kinds::typed_links::link_tools::calibrated_against`, `kinds::typed_links::link_tools::complies_with`, `kinds::typed_links::link_tools::constrains`, `kinds::typed_links::link_tools::consumes`, `kinds::typed_links::link_tools::contains`, `kinds::typed_links::link_tools::decomposes`, `kinds::typed_links::link_tools::depends_on`, `kinds::typed_links::link_tools::deploy_to`, `kinds::typed_links::link_tools::documents`, `kinds::typed_links::link_tools::imposes`, `kinds::typed_links::link_tools::invalidates`, `kinds::typed_links::link_tools::operates_in`, `kinds::typed_links::link_tools::owned_by`, `kinds::typed_links::link_tools::performed_in`, `kinds::typed_links::link_tools::pin_at_epoch`, `kinds::typed_links::link_tools::precedes`, `kinds::typed_links::link_tools::provides`, `kinds::typed_links::link_tools::release_includes`, `kinds::typed_links::link_tools::require_resource`, `kinds::typed_links::link_tools::satisfies`, `kinds::typed_links::link_tools::violates_rule` |
| `governed_by` and `authored_by` | `kinds::typed_links::govern::AuthoredBy`, `kinds::typed_links::govern::Governed`, `kinds::typed_links::govern::GovernedBy`, `kinds::typed_links::govern::Parks`, `kinds::typed_links::govern::authored_by`, `kinds::typed_links::govern::governed_by` |
| `schedule_for`; a moment's plan as it stands and as a snapshot holds it, whether it is on the record, and items taken off one whose plan is; and what has withdrawn a moment | `kinds::typed_links::schedule::Plan`, `kinds::typed_links::schedule::ScheduleFor`, `kinds::typed_links::schedule::live_plan`, `kinds::typed_links::schedule::modality_of_claim`, `kinds::typed_links::schedule::schedule_for`, `kinds::typed_links::schedule::snapshot_plan`, `kinds::typed_links::schedule::plan_is_recorded`, `kinds::typed_links::schedule::take_off_a_recorded_plan`, `kinds::typed_links::schedule::moment_withdrawn_by` |
| For `scheduled_for` on the four accepting tools: scheduling a record that reads `accepted` for an open increment (2026-12-17; [detailed design 6](../detailed-design/06-kinds.md), section 3, "Accepting into an increment") | `kinds::typed_links::schedule::schedule_accepted` |
| `move_component` and `contain_component`, and the rungs of the containment spine | `kinds::typed_links::spine::ContainComponent`, `kinds::typed_links::spine::DEFAULT_RUNGS`, `kinds::typed_links::spine::MoveComponent`, `kinds::typed_links::spine::Moved`, `kinds::typed_links::spine::contain_component`, `kinds::typed_links::spine::ladder`, `kinds::typed_links::spine::ladder_of`, `kinds::typed_links::spine::move_component` |
| `part_of_flow` | `kinds::typed_links::flow_step::PartOfFlow`, `kinds::typed_links::flow_step::part_of_flow` |
| `review_relations`, and the relations a review may judge | `kinds::typed_links::review::REVIEW_RELATIONS`, `kinds::typed_links::review::Review`, `kinds::typed_links::review::ReviewLink`, `kinds::typed_links::review::Reviewed`, `kinds::typed_links::review::review` |
| `add_inference`: a step of a line of reasoning written whole, or refused with nothing written (2026-12-25); and the names of the rules a step may state and of the ways an assumption is held, which `checks` reads by | `kinds::typed_links::step::AddInference`, `kinds::typed_links::step::StepWritten`, `kinds::typed_links::step::write`, `kinds::typed_links::reasoning::HELD_AS`, `kinds::typed_links::reasoning::RULES` |
| The rule that a signature is the caller's own, by the name `graph` reports it under | `kinds::typed_links::signature::SIGNATURE_RULE` |
| The rule that intent is settled only by a caller the server established, by the name `graph` reports it under, with the settling type after it in brackets (since build 7 of 8, step 4) | `kinds::typed_links::signature::SETTLE_RULE` |
| The definitions `views` and `search` are handed as data when a design is put together, and the table an import settles with ([interface 14](14-derived-results.md); [interface 15](15-text-search.md)) | `kinds::common::definitions::COUPLING_LINKS`, `kinds::common::definitions::LEFT_OUT`, `kinds::common::definitions::OPERATING_TYPES`, `kinds::common::definitions::REVIEW_RELATIONS`, `kinds::common::definitions::TOUCHING_CHAINS`, `kinds::common::definitions::OPEN_STATUS`, `kinds::common::definitions::chains_definition`, `kinds::common::definitions::network_definition`, `kinds::common::definitions::part_network_definition`, `kinds::common::definitions::search_definitions`, `kinds::common::definitions::settle_definitions`, `kinds::common::definitions::view_definitions`, `kinds::common::definitions::withdrawn_definition` |
| The direct thread: what stands behind each kind of source and answers when its words change, handed to `checks` as data (section 2, "Asked by `checks`"; added 2026-12-17) | `kinds::common::definitions::DIRECT_THREAD`, `kinds::common::definitions::ThreadSource`, `kinds::common::definitions::ThreadRow`, `kinds::common::definitions::ThreadItem` |
| The writer's credit and the writer's check, as `callpath` asks them once for each batch (section 2) | `kinds::common::credit::check_writer`, `kinds::common::credit::credit` |
| The owner's word: which stored values settle intent, who may settle them, and the signature a settling write needs | `kinds::common::owners_word::NOBODYS_NAME`, `kinds::common::owners_word::SETTLING`, `kinds::common::owners_word::SettleWhen`, `kinds::common::owners_word::SettleWhen::settles`, `kinds::common::owners_word::Settling`, `kinds::common::owners_word::Unsigned`, `kinds::common::owners_word::approver_must_exist`, `kinds::common::owners_word::authored_by`, `kinds::common::owners_word::authored_roles`, `kinds::common::owners_word::gate`, `kinds::common::owners_word::newly_settles`, `kinds::common::owners_word::owner_can_settle`, `kinds::common::owners_word::require_contributor`, `kinds::common::owners_word::role_via`, `kinds::common::owners_word::settles_intent`, `kinds::common::owners_word::settling_property`, `kinds::common::owners_word::sign_as_approver` |
| The near-match check before a new record of a kind is made: what was searched, what was kept, and a caller's judgement that two are distinct | `kinds::common::near_match::Checked`, `kinds::common::near_match::JudgedDistinct`, `kinds::common::near_match::Kept`, `kinds::common::near_match::NearMatch`, `kinds::common::near_match::SearchFirst`, `kinds::common::near_match::SearchFirst::speaks`, `kinds::common::near_match::Supersession`, `kinds::common::near_match::judged_distinct`, `kinds::common::near_match::search_first` |
| What another design of the hub holds already (added 2026-12-28; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11): how close is close enough; which types say a thing once for a hub; what a write made that could be held twice; and the records of another design that say the same | `kinds::common::held_elsewhere::CLOSE`, `kinds::common::held_elsewhere::said_once`, `kinds::common::held_elsewhere::Written`, `kinds::common::held_elsewhere::written`, `kinds::common::held_elsewhere::HeldAlike`, `kinds::common::held_elsewhere::held_alike` |
| Keeping a revised record's earlier content, and reading the kept versions back | `kinds::common::keep_prior::Coverage`, `kinds::common::keep_prior::ReplacedField`, `kinds::common::keep_prior::Revision`, `kinds::common::keep_prior::Revision::edge_aware`, `kinds::common::keep_prior::ShortenedField`, `kinds::common::keep_prior::preserve_prior`, `kinds::common::keep_prior::revision_of`, `kinds::common::keep_prior::snapshots_of`, `kinds::common::keep_prior::keeps_earlier_content`, `kinds::common::keep_prior::oldest_first`, `kinds::common::keep_prior::snapshot_state` |
| Whether a record is as it was read (added 2026-12-28): the digits of the hash of its content, what has changed since its content's digits began so, as far as a kept version shows it, and the moment a write's own versions are kept at | `kinds::common::keep_prior::content_digits`, `kinds::common::keep_prior::changed_since`, `kinds::common::keep_prior::PRESERVE_EPOCH` |
| Keeping what one import replaced, as a revise's is kept, and what was done with one record's (added 2026-12-23; [interface 11](11-the-import-and-export-file.md), section 4, rule 11). `tools` hands it to `exchange` | `kinds::common::keep_prior::BeforeAnImport`, `kinds::common::keep_prior::BeforeAnImport::keep`, `kinds::common::keep_prior::Kept` |
| A record's fields: one required to create it, a record not found, revising or creating, and a null that unsets nothing | `kinds::common::fields::Required`, `kinds::common::fields::Required::get`, `kinds::common::fields::not_found`, `kinds::common::fields::revise_or_create`, `kinds::common::fields::source_note`, `kinds::common::fields::refuse_what_a_null_cannot_unset` |
| The type of the record an id names, when a call leaves it out | `kinds::common::resolve::Unresolved`, `kinds::common::resolve::first_type_holding`, `kinds::common::resolve::resolve`, `kinds::common::resolve::type_named_by_prefix` |
| A reply's sentences for the links a call drew and the ones already there | `kinds::common::drawn::Drawn`, `kinds::common::drawn::Drawn::classify`, `kinds::common::drawn::Drawn::drew`, `kinds::common::drawn::Drawn::extend`, `kinds::common::drawn::Drawn::found`, `kinds::common::drawn::Drawn::is_empty`, `kinds::common::drawn::sentence` |
| A bulk write's words: an item that failed, and the refusal that names every one | `kinds::common::bulk::Failure`, `kinds::common::bulk::checked_note`, `kinds::common::bulk::rejected_words` |
| Prose a status move may have left behind, as a reply and a check read it | `kinds::common::prose::AbsorbedMarkup`, `kinds::common::prose::EXCERPT_CHARS`, `kinds::common::prose::NameStillReadsOpen`, `kinds::common::prose::OpenProse`, `kinds::common::prose::ProseCurrency`, `kinds::common::prose::SettledQuestionProse`, `kinds::common::prose::absorbed_markup`, `kinds::common::prose::name_leads_with_open`, `kinds::common::prose::name_still_reads_open`, `kinds::common::prose::prose_currency` |
| How old a record's claim is, and what overturned it | `kinds::common::claim_age::claim_age` |
| Who acted, said where a reply shows who wrote something: the member flo2-core puts beside reflow2's fields where an author link or a question's answer names no agent, and whether a contributor is an agent (since build 7 of 8, step 7; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11) | `kinds::common::who_acted::MEMBER`, `kinds::common::who_acted::UNKNOWN_AGENT`, `kinds::common::who_acted::WhoActed`, `kinds::common::who_acted::is_an_agent`, `kinds::common::who_acted::is_an_agent_record`, `kinds::common::who_acted::of_answer`, `kinds::common::who_acted::of_author_link`, `kinds::common::who_acted::on_link`, `kinds::common::who_acted::on_record` |
| Who a record or a link was last written for and the agent it went through, in the words a reply says it in, with "unknown" where nobody was named (added 2027-01-01; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11) | `kinds::common::last_written::LastWritten`, `kinds::common::last_written::UNKNOWN`, `kinds::common::last_written::of` |

## 10. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
kinds::artifact::ComponentBuild::has_evidence(&self) -> bool
kinds::artifact::ComponentBuild::of(capabilities: Vec<Evidence>, files: Vec<Evidence>, checks: Vec<Evidence>) -> Self
kinds::artifact::ComponentBuild::reading(&self) -> BuiltReading
kinds::artifact::ComponentBuild::state(&self) -> BuildState
kinds::artifact::built_reading(views: &dyn Results, view: &dyn CommitView, component_id: &str) -> Result<BuiltReading, ViewsError>
kinds::artifact::checksums::canonical_checksum(checksum: &str) -> String
kinds::artifact::checksums::checksums_agree(a: &str, b: &str) -> bool
kinds::artifact::checksums::set_artifact_checksums(batch: &mut dyn Writer, args: SetChecksums) -> Result<Checksums, Refused>
kinds::artifact::component_build(views: &dyn Kept, view: &dyn Reader, component_id: &str) -> Result<ComponentBuild, ViewsError>
kinds::artifact::drift::mark_confirmed(batch: &mut dyn Writer, artifact_id: &str, at: &str) -> Result<bool, Refused>
kinds::artifact::drift::record_drift_event(batch: &mut dyn Writer, event: &DriftEvent<'_>) -> Result<bool, Refused>
kinds::artifact::is_built_status(status: Option<&str>) -> bool
kinds::artifact::register::add_artifact(batch: &mut dyn Writer, args: AddArtifact, nulled: &[String]) -> Result<Added, Refused>
kinds::artifact::register::link_artifact(batch: &mut dyn Writer, args: LinkArtifact, target_type: &str) -> Result<Linked, Refused>
kinds::artifact::register::realizes(batch: &mut dyn Writer, artifact_id: &str, target_type: &str, target_id: &str, completeness: Option<&str>, conformance: Option<&str>) -> Result<Properties, GraphError>
kinds::calculation::followed(batch: &dyn Writer, asked_for: &[&str]) -> Result<Vec<Followed>, GraphError>
kinds::calculation::formula_kept(artifact: &Record) -> Option<&str>
kinds::capability::add(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: AddCapability, nulled: &[String]) -> Result<Added, Refused>
kinds::capability::set_status(batch: &mut dyn Writer, args: SetCapabilityStatus) -> Result<StatusMoved, Refused>
kinds::change_event::add_change_event(batch: &mut dyn Writer, args: AddChangeEvent, nulled: &[String]) -> Result<ChangeAdded, Refused>
kinds::change_event::changed(batch: &mut dyn Writer, change_event_id: &str, target_type: &str, target_id: &str, action: &str) -> Result<(), Refused>
kinds::change_event::pin_at_epoch(batch: &mut dyn Writer, record_type: &str, id: &str, epoch_id: &str) -> Result<(), Refused>
kinds::change_event::record_scope_change(batch: &mut dyn Writer, id: &str, change: ScopeChange<'_>) -> Result<String, Refused>
kinds::change_event::snapshot_before_change(batch: &mut dyn Writer, args: SnapshotBeforeChange) -> Result<Recorded, Refused>
kinds::claims::claim_region(batch: &mut dyn Writer, claim: &ClaimRegion<'_>, liveness: impl FnOnce(&str) -> Liveness) -> Result<Claim, Refused>
kinds::claims::mint_seat(machine: &str, process: u32, made_from: &str, serves_many: bool) -> Seat
kinds::claims::release_claim(batch: &mut dyn Writer, contributor_id: &str, seed_id: &str) -> Result<bool, Refused>
kinds::claims::seat_liveness(seat: &str, here: Here<'_>, running: impl Fn(u32) -> Option<bool>) -> Liveness
kinds::common::bulk::checked_note(failures: &[Failure]) -> &'static str
kinds::common::bulk::rejected_words(failures: &[Failure]) -> String
kinds::common::claim_age::claim_age<R: Reader + ?Sized>(reader: &R, record: &Record, today: &str) -> Result<ClaimAge, GraphError>
kinds::common::credit::check_writer<R: Reader + ?Sized>(reader: &R, facts: &WriterFacts) -> Result<Result<(), String>, GraphError>
kinds::common::credit::credit(batch: &mut dyn Writer) -> Result<(), GraphError>
kinds::common::definitions::chains_definition() -> Chains
kinds::common::definitions::network_definition() -> NetworkDefinition
kinds::common::definitions::part_network_definition() -> NetworkDefinition
kinds::common::definitions::search_definitions() -> search::Definitions
kinds::common::definitions::settle_definitions() -> &'static [Settling]
kinds::common::definitions::view_definitions() -> views::Definitions
kinds::common::definitions::withdrawn_definition() -> Withdrawn
kinds::common::described_source::describe_source(batch: &mut dyn Writer, source: &DescribedSource) -> Result<(), Refused>
kinds::common::described_source::described_source_id(name: &str) -> String
kinds::common::described_source::described_sources<R: Reader + ?Sized>(reader: &R) -> Result<Vec<DescribedSource>, GraphError>
kinds::common::design_reference::design_of_reference(id: &str) -> Option<&str>
kinds::common::design_reference::is_of_the_design_itself(record_type: &str) -> bool
kinds::common::design_reference::kept_references<R: Reader + ?Sized>(reader: &R) -> Result<Vec<(String, String, String)>, GraphError>
kinds::common::design_reference::reference_id(design: &str, record: &str) -> String
kinds::common::design_reference::references<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Reference>, GraphError>
kinds::common::drawn::Drawn::classify<R: Reader + ?Sized>(&mut self, reader: &R, from: &str, link_type: &str, to: &str) -> Result<bool, GraphError>
kinds::common::drawn::Drawn::drew(&mut self, from: &str, link_type: &str, to: &str)
kinds::common::drawn::Drawn::extend(&mut self, other: Drawn)
kinds::common::drawn::Drawn::found(&mut self, from: &str, link_type: &str, to: &str)
kinds::common::drawn::Drawn::is_empty(&self) -> bool
kinds::common::drawn::sentence(from: &str, link_type: &str, to: &str) -> String
kinds::common::fields::Required::get(&self, name: &str) -> &str
kinds::common::fields::not_found(record_type: &str, id: &str) -> String
kinds::common::fields::refuse_what_a_null_cannot_unset(record_type: &str, nulled: &[String]) -> Result<(), String>
kinds::common::fields::revise_or_create(batch: &mut dyn Writer, record_type: &str, id: &str, set: Properties) -> Result<Option<Record>, GraphError>
kinds::common::fields::source_note<R: graph::Reader + ?Sized>(reader: &R, record: &Record, source_given: bool) -> Result<Option<String>, GraphError>
kinds::common::held_elsewhere::held_alike(reader: &dyn Reader, search: &dyn ReadsAlike, design: &str, from: &str, written: &[Written]) -> Result<Vec<HeldAlike>, String>
kinds::common::held_elsewhere::said_once(record_type: &str) -> bool
kinds::common::held_elsewhere::written(reader: &dyn Reader, record_type: &str, id: &str) -> Result<Option<Written>, GraphError>
kinds::common::keep_prior::BeforeAnImport::keep(&mut self, batch: &mut dyn Writer, prior: &Record, now: &Properties) -> Result<Kept, GraphError>
kinds::common::keep_prior::Revision::edge_aware(&mut self, edges_drawn: usize)
kinds::common::keep_prior::changed_since(reader: &dyn Reader, now: &Record, mark: &str) -> Result<Option<Vec<String>>, GraphError>
kinds::common::keep_prior::content_digits(properties: &Properties) -> String
kinds::common::keep_prior::keeps_earlier_content(snapshot_id: &str) -> bool
kinds::common::keep_prior::oldest_first(snapshots: Vec<(Record, Option<i64>)>) -> Vec<Record>
kinds::common::keep_prior::preserve_prior(batch: &mut dyn Writer, prior: &Record, now: &Properties) -> Result<(), GraphError>
kinds::common::keep_prior::revision_of<R: Reader + ?Sized>(reader: &R, prior: &Record, now: &Properties) -> Result<Revision, GraphError>
kinds::common::keep_prior::snapshot_state(batch: &mut dyn Writer, epoch: &str, record_type: &str, id: &str, state: &Properties) -> Result<String, GraphError>
kinds::common::keep_prior::snapshots_of<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<Vec<Record>, GraphError>
kinds::common::last_written::of<R: Reader + ?Sized>(reader: &R, writer: &LastWriter) -> Result<LastWritten, GraphError>
kinds::common::near_match::SearchFirst::speaks(&self) -> bool
kinds::common::near_match::judged_distinct(batch: &dyn Writer, id: &str, stored: &[String], judged: &[String]) -> Result<Option<JudgedDistinct>, GraphError>
kinds::common::near_match::search_first(batch: &dyn Writer, search: &dyn ReadsAlike, new: &BatchRecord, text: &str) -> Result<Checked, GraphError>
kinds::common::owners_word::SettleWhen::settles(&self, value: Option<&Value>) -> bool
kinds::common::owners_word::approver_must_exist(batch: &dyn Writer, approver: Option<&str>, tool: &str) -> Result<Result<(), String>, GraphError>
kinds::common::owners_word::authored_by(batch: &mut dyn Writer, from_type: &str, from_id: &str, who: &str, role: &str, acted_at: Option<&str>) -> Result<Result<(), String>, GraphError>
kinds::common::owners_word::authored_roles(props: &Properties) -> Vec<String>
kinds::common::owners_word::gate(tool: &str, settles: bool, approver: Option<&str>, what: &str, unsigned: Unsigned) -> Result<Option<&'static str>, String>
kinds::common::owners_word::newly_settles(record_type: &str, id: &str, stored: Option<&Properties>, after: &Properties) -> Option<String>
kinds::common::owners_word::owner_can_settle(batch: &dyn Writer) -> Result<bool, GraphError>
kinds::common::owners_word::require_contributor<R: Reader + ?Sized>(reader: &R, id: &str, tool: &str, verb: &str) -> Result<Result<(), String>, GraphError>
kinds::common::owners_word::role_via(props: &Properties, role: &str) -> Vec<String>
kinds::common::owners_word::settles_intent(record_type: &str, properties: &Properties) -> bool
kinds::common::owners_word::settling_property(record_type: &str) -> Option<&'static Settling>
kinds::common::owners_word::sign_as_approver(batch: &mut dyn Writer, record_type: &str, id: &str, approver: Option<&str>, acted_at: Option<&str>) -> Result<Result<(), String>, GraphError>
kinds::common::pin::Pin::is(&self, relation: &str) -> bool
kinds::common::pin::Pin::of(record: Record) -> Option<Self>
kinds::common::pin::Pin::read(record: Record) -> Self
kinds::common::pin::Pin::watch(&self) -> Option<Watch<'_>>
kinds::common::pin::WatchedAt::place(&self) -> &'a str
kinds::common::pin::declare(batch: &mut dyn Writer, pin: &Pin) -> Result<Declared, Refused>
kinds::common::pin::fingerprint_by_hand(record_type: &str, id: &str, prior: Option<&Properties>, after: &Properties) -> Option<String>
kinds::common::pin::interfaces_not_here<R: Reader + ?Sized>(reader: &R, pin: &Pin) -> Result<Vec<String>, GraphError>
kinds::common::pin::may_declare(pin: &Pin) -> Result<(), Refused>
kinds::common::pin::pins<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Pin>, GraphError>
kinds::common::pin::stated(text: &Option<String>) -> Option<&str>
kinds::common::prose::absorbed_markup(fields: &[(&'static str, Option<&str>)]) -> Option<AbsorbedMarkup>
kinds::common::prose::name_leads_with_open(name: &str) -> bool
kinds::common::prose::name_still_reads_open(name: Option<&str>, status: Option<&str>) -> Option<NameStillReadsOpen>
kinds::common::prose::prose_currency(properties: &Properties, prior: Option<&str>) -> Option<ProseCurrency>
kinds::common::resolve::first_type_holding<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<Option<String>, GraphError>
kinds::common::resolve::resolve<R: Reader + ?Sized>(reader: &R, given: Option<&str>, id: &str, field: &str) -> Result<String, Unresolved>
kinds::common::resolve::type_named_by_prefix(id: &str) -> Option<(&str, Option<&'static str>)>
kinds::common::who_acted::is_an_agent<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<bool, GraphError>
kinds::common::who_acted::is_an_agent_record(record: &Record) -> bool
kinds::common::who_acted::of_answer(status: Option<&str>, answer: Option<&str>, answered_by: Option<&str>, answered_via: Option<&str>, answerer_is_an_agent: bool) -> Option<WhoActed>
kinds::common::who_acted::of_author_link(props: &Properties, contributor_is_an_agent: bool) -> Option<WhoActed>
kinds::common::who_acted::on_link<R: Reader + ?Sized>(reader: &R, link: &Link) -> Result<Option<WhoActed>, GraphError>
kinds::common::who_acted::on_record<R: Reader + ?Sized>(reader: &R, record: &Record) -> Result<Option<WhoActed>, GraphError>
kinds::component::add(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: AddComponent, nulled: &[String]) -> Result<Added, Refused>
kinds::constraint::add(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: AddConstraint, nulled: &[String]) -> Result<Added, Refused>
kinds::decision::acknowledge::record_acknowledgement(batch: &mut dyn Writer, ack: &Acknowledge) -> Result<String, Refused>
kinds::decision::add(batch: &mut dyn Writer, search: &dyn ReadsAlike, this_design: &str, args: AddDecision, nulled: &[String]) -> Result<DecisionAdded, Refused>
kinds::decision::discontinued(views: &dyn Results, view: &dyn CommitView, id: &str) -> Result<bool, ViewsError>
kinds::decision::landing_hint(status: Option<&str>, owner_can_settle: bool, ask_question_served: bool) -> String
kinds::decision::send(batch: &mut dyn Writer, this_design: &str, args: crate::requirement::handoff::SendToDesign) -> Result<crate::requirement::handoff::Sent, Refused>
kinds::decision::set_quality_target(batch: &mut dyn Writer, args: SetQualityTarget) -> Result<Record, Refused>
kinds::decision::set_status(batch: &mut dyn Writer, args: SetDecisionStatus) -> Result<StatusMoved, Refused>
kinds::epoch::add(batch: &mut dyn Writer, args: AddEpoch, nulled: &[String], planned: bool) -> Result<Written, Refused>
kinds::epoch::add_release(batch: &mut dyn Writer, args: AddRelease, nulled: &[String]) -> Result<Written, Refused>
kinds::epoch::includes_all::includes_all(batch: &mut dyn Writer, args: IncludesAll) -> Result<Manifest, Refused>
kinds::epoch::is_closed_status(status: &str) -> bool
kinds::epoch::plan_asking(batch: &mut dyn Writer, args: AddEpoch, nulled: &[String], ask: &mut Asks<'_>) -> Result<Written, Refused>
kinds::epoch::set_closed(batch: &mut dyn Writer, epoch: &Record, status: &str, reason: Option<&str>, superseded_by: Option<&str>) -> Result<(), Refused>
kinds::finding::record(batch: &mut dyn Writer, args: RecordFinding, nulled: &[String]) -> Result<Recorded, Refused>
kinds::interface::add(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: AddInterface, nulled: &[String]) -> Result<Added, Refused>
kinds::interface::set_spec(batch: &mut dyn Writer, args: SetInterfaceSpec) -> Result<Record, Refused>
kinds::project_start::genesis(batch: &mut dyn Writer, args: Genesis) -> Result<Started, Refused>
kinds::project_start::set_closure_criterion(batch: &mut dyn Writer, args: SetClosureCriterion) -> Result<Record, Refused>
kinds::question::AnswerQuestion::named(&self) -> Option<&str>
kinds::question::answer(batch: &mut dyn Writer, named: &str, args: AnswerQuestion) -> Result<Answered, Refused>
kinds::question::ask(batch: &mut dyn Writer, args: AskQuestion) -> Result<Asked, Refused>
kinds::question::record_put_for_finding(batch: &mut dyn Writer, put: &PutForFinding) -> Result<String, Refused>
kinds::register_rules(design: &dyn RunsRules, made_under: Option<u32>) -> Result<(), GraphError>
kinds::requirement::add(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: AddRequirement, nulled: &[String]) -> Result<Added, Refused>
kinds::requirement::handoff::Handoff::as_str(self) -> &'static str
kinds::requirement::handoff::receive(batch: &mut dyn Writer, this_design: &str, args: ReceiveFromDesign) -> Result<Received, Refused>
kinds::requirement::handoff::received<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Received>, GraphError>
kinds::requirement::handoff::send(batch: &mut dyn Writer, this_design: &str, args: SendToDesign) -> Result<Sent, Refused>
kinds::requirement::handoff::sent<R: Reader + ?Sized>(reader: &R) -> Result<Vec<Sent>, GraphError>
kinds::requirement::route_to(properties: &Properties) -> Option<String>
kinds::requirement::set_lineage(batch: &mut dyn Writer, args: SetRequirementLineage) -> Result<Record, Refused>
kinds::requirement::set_status(batch: &mut dyn Writer, args: SetRequirementStatus) -> Result<StatusMoved, Refused>
kinds::root_cause::RootCause::kept(&self) -> Result<Value, String>
kinds::root_cause::RootCause::of(properties: &Properties) -> Option<Self>
kinds::root_cause::cause_said(record_type: &str, before: Option<&Properties>, after: &Properties) -> Option<String>
kinds::root_cause::refused(record_type: &str, before: Option<&Properties>, after: &Properties) -> Option<String>
kinds::undoing::IfUndone::kept(&self) -> Result<Value, String>
kinds::undoing::IfUndone::of(properties: &Properties) -> Option<Self>
kinds::typed_links::draw::draw_edges(batch: &mut dyn Writer, items: &[Item], unfit: &[Option<String>], check_only: bool) -> Result<Drawn, Refused>
kinds::typed_links::draw::draw_one(batch: &mut dyn Writer, tool: &str, arguments: &Json) -> Result<Drew, Refused>
kinds::typed_links::flow_step::part_of_flow(batch: &mut dyn Writer, a: PartOfFlow) -> Result<Linked, Refused>
kinds::typed_links::govern::authored_by(batch: &mut dyn Writer, args: AuthoredBy) -> Result<Link, Refused>
kinds::typed_links::govern::governed_by(batch: &mut dyn Writer, args: GovernedBy) -> Result<Governed, Refused>
kinds::typed_links::link_tools::allocate(batch: &mut dyn Writer, a: Allocate) -> Result<Linked, Refused>
kinds::typed_links::link_tools::answers(batch: &mut dyn Writer, a: Answers) -> Result<Linked, Refused>
kinds::typed_links::link_tools::calibrated_against(batch: &mut dyn Writer, a: CalibratedAgainst) -> Result<Linked, Refused>
kinds::typed_links::link_tools::complies_with(batch: &mut dyn Writer, a: CompliesWith) -> Result<Linked, Refused>
kinds::typed_links::link_tools::constrains(batch: &mut dyn Writer, a: Constrains) -> Result<Linked, Refused>
kinds::typed_links::link_tools::consumes(batch: &mut dyn Writer, a: Consumes) -> Result<Linked, Refused>
kinds::typed_links::link_tools::contains(batch: &mut dyn Writer, a: Contains) -> Result<Linked, Refused>
kinds::typed_links::link_tools::decomposes(batch: &mut dyn Writer, a: Decomposes) -> Result<Linked, Refused>
kinds::typed_links::link_tools::depends_on(batch: &mut dyn Writer, a: DependsOn) -> Result<Linked, Refused>
kinds::typed_links::link_tools::deploy_to(batch: &mut dyn Writer, a: DeployTo) -> Result<Linked, Refused>
kinds::typed_links::link_tools::documents(batch: &mut dyn Writer, a: Documents) -> Result<Linked, Refused>
kinds::typed_links::link_tools::imposes(batch: &mut dyn Writer, a: Imposes) -> Result<Linked, Refused>
kinds::typed_links::link_tools::invalidates(batch: &mut dyn Writer, a: Invalidates) -> Result<Linked, Refused>
kinds::typed_links::link_tools::operates_in(batch: &mut dyn Writer, a: OperatesIn) -> Result<Linked, Refused>
kinds::typed_links::link_tools::owned_by(batch: &mut dyn Writer, a: OwnedBy) -> Result<Linked, Refused>
kinds::typed_links::link_tools::performed_in(batch: &mut dyn Writer, a: PerformedIn) -> Result<Linked, Refused>
kinds::typed_links::link_tools::pin_at_epoch(batch: &mut dyn Writer, a: PinAtEpoch) -> Result<Linked, Refused>
kinds::typed_links::link_tools::precedes(batch: &mut dyn Writer, a: Precedes) -> Result<Linked, Refused>
kinds::typed_links::link_tools::provides(batch: &mut dyn Writer, a: Provides) -> Result<Linked, Refused>
kinds::typed_links::link_tools::release_includes(batch: &mut dyn Writer, a: ReleaseIncludes) -> Result<Linked, Refused>
kinds::typed_links::link_tools::require_resource(batch: &mut dyn Writer, a: RequireResource) -> Result<Linked, Refused>
kinds::typed_links::link_tools::satisfies(batch: &mut dyn Writer, a: Satisfies) -> Result<Linked, Refused>
kinds::typed_links::link_tools::violates_rule(batch: &mut dyn Writer, a: ViolatesRule) -> Result<Linked, Refused>
kinds::typed_links::may_stand_for_another(id: &str) -> bool
kinds::typed_links::reference_target<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<Option<(String, String)>, GraphError>
kinds::typed_links::register(design: &dyn RunsRules) -> Result<(), GraphError>
kinds::typed_links::review::review(batch: &mut dyn Writer, this_design: &str, args: Review) -> Result<Reviewed, Refused>
kinds::typed_links::says_nothing_of_coverage(link: &graph::Link) -> bool
kinds::typed_links::schedule::live_plan<R: Reader + ?Sized>(reader: &R, target_id: &str) -> Result<Plan, GraphError>
kinds::typed_links::schedule::modality_of_claim(claim: &graph::Link) -> String
kinds::typed_links::schedule::moment_withdrawn_by<R: Reader + ?Sized>(reader: &R, id: &str) -> Result<Option<String>, GraphError>
kinds::typed_links::schedule::plan_is_recorded<R: Reader + ?Sized>(reader: &R, target_id: &str) -> Result<bool, Refused>
kinds::typed_links::schedule::schedule_accepted(batch: &mut dyn Writer, item_type: &str, item_id: &str, epoch_id: &str) -> Result<(), Refused>
kinds::typed_links::schedule::schedule_for(batch: &mut dyn Writer, a: ScheduleFor) -> Result<Linked, Refused>
kinds::typed_links::schedule::snapshot_plan(snapshot: &Record) -> Result<Plan, String>
kinds::typed_links::schedule::take_off_a_recorded_plan(batch: &mut dyn Writer, target_id: &str, items: &[&str]) -> Result<(), Refused>
kinds::typed_links::spine::contain_component(batch: &mut dyn Writer, a: ContainComponent) -> Result<Moved, Refused>
kinds::typed_links::spine::ladder<R: Reader + ?Sized>(reader: &R) -> Result<Vec<String>, graph::GraphError>
kinds::typed_links::spine::ladder_of(projects: Vec<Record>) -> Vec<String>
kinds::typed_links::spine::move_component(batch: &mut dyn Writer, a: MoveComponent) -> Result<Moved, Refused>
kinds::typed_links::stands_for(record: &Record) -> Option<(String, String)>
kinds::typed_links::step::write(batch: &mut dyn Writer, args: &AddInference, nulled: &[String], says_both: &dyn Fn(&Record) -> bool) -> Result<StepWritten, Refused>
kinds::verification::add(batch: &mut dyn Writer, args: AddVerification, nulled: &[String], reads: &dyn Fn(&dyn Reader, &str) -> Result<String, Refused>) -> Result<Added, Refused>
kinds::verification::hypothesis_test::CriteriaLock::attached_at(&self) -> Option<&str>
kinds::verification::hypothesis_test::CriteriaLock::fields(&self) -> Vec<LockedField>
kinds::verification::hypothesis_test::CriteriaLock::holds_its_own(&self) -> bool
kinds::verification::hypothesis_test::CriteriaLock::its_own(&self, criterion: &str) -> Option<String>
kinds::verification::hypothesis_test::CriteriaLock::of(properties: &Properties) -> Option<Self>
kinds::verification::hypothesis_test::CriteriaLock::records(&self) -> BTreeSet<String>
kinds::verification::hypothesis_test::CriteriaLock::shown(value: Option<&Value>) -> Option<String>
kinds::verification::hypothesis_test::HypothesisTest::is_held(properties: &Properties) -> bool
kinds::verification::hypothesis_test::HypothesisTest::level(&self) -> Option<f64>
kinds::verification::hypothesis_test::HypothesisTest::n_shown(&self) -> String
kinds::verification::hypothesis_test::HypothesisTest::named(&self) -> String
kinds::verification::hypothesis_test::HypothesisTest::not_rejected(&self) -> String
kinds::verification::hypothesis_test::HypothesisTest::of(properties: &Properties) -> Option<Result<Self, String>>
kinds::verification::hypothesis_test::HypothesisTest::own_criteria(&self) -> BTreeMap<&'static str, Option<String>>
kinds::verification::hypothesis_test::HypothesisTest::p_shown(&self) -> String
kinds::verification::hypothesis_test::HypothesisTest::supported(&self) -> String
kinds::verification::reconciled::failed_when_it_last_ran(check: &Properties) -> bool
kinds::verification::reconciled::mark_drift_resolved(batch: &mut dyn Writer, event_id: &str) -> Result<bool, Refused>
kinds::verification::reconciled::stamp_compared(batch: &mut dyn Writer, verification_id: &str, outcome: &str, at: Option<&str>) -> Result<bool, Refused>
kinds::verification::set_status(batch: &mut dyn Writer, args: SetVerificationStatus) -> Result<StatusMoved, Refused>
```
