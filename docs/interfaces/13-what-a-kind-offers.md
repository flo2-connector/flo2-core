# Interface 13: what a kind offers

**Status: proposed on 2026-12-03. On that day the owner agreed that this document be written. It settles nothing
new: each line is taken from the document it cites and is as agreed, or as little agreed, as it is there.** It is
one of the four interface documents added to section 4 of the [module list](../modules.md) when a count showed
that sixteen allowed uses between modules had no document. It says what the modules that may use `kinds` ask of
it directly. No code exists.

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
| Uses | `hub` | makes its own records through a kind's constructor, as `checks` does (decided on 2026-12-04; section 2) |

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
| The definitions | nothing | the definitions `views` and `search` need, as data: the withdrawn set and the design network for `views`, the link types of a hit's linked records for `search`. `tools` hands them on when it attaches each (added 2026-12-05); and the network of a design's parts, which `checks` builds through `views` on each run (added 2026-12-13, build 5 step 7) |
| Make a record of this kind | a write batch, which carries the writer's facts; the tool's arguments | the record, and named fields for the reply; or a refusal in the kind's own words |
| Move a status | a write batch; the record; the status asked for; the tool's arguments | the same |
| State what an interface's consumer must agree with | a write batch; the interface's id; the fields given | the record as stored, every field not given kept; or a refusal: the interface is not there (added 2026-12-15, build 5 step 16) |
| Draw a typed link | a write batch; both ends; the tool's arguments | the same. For `draw_edges`, every item is checked and nothing is written if one fails |

These are the 37 tools the module list gives to `kinds` (33 until 2026-12-14). Which rules run in a constructor, and which are
registered with `graph` so that `create_node` meets them too, is the table in interface 4, section 7.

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

| Ask | Given | Answer |
|---|---|---|
| Record a received requirement | a write batch; the requirement's id, name and words; the design and record it came from; the kind of hand-off; the sender, if named | done: what reflow2 writes for `receive_from_design`, by the requirement unit: the reference record, the proposed requirement with where it came from, its link for a piece or a derived requirement, the sender's author link (decided 2026-12-05, [detailed design 9](../detailed-design/09-hub.md), choice H1) |
| Record where a requirement or decision went | a write batch; the record; the design and record it went to; the kind of hand-off; the approver, if named | done: what reflow2 writes for `send_to_design`, by the requirement and decision units; a requirement moved out needs the owner's signature and is refused while still satisfied here (the same) |

## 3. Rules that hold

1. **A unit reads and writes through the batch or view it is handed, and through nothing else** (interface 4,
   section 2).
2. **A refusal is passed up unchanged.** Its words are the tool's behaviour (interface 4, rule 4).
3. **A unit is handed the writer's facts, never the session** (interface 4, rule 9).
4. **The writer's credit is drawn inside the batch, before the commit, and its failure fails the batch**
   (interface 4, rule 10 and section 9).
5. **A question from `checks` writes nothing** (interface 6, rules 1 and 2).
6. **A write made for a report, or by `hub`, meets the same rules as any other write.** An acknowledgement
   that names no approver is recorded with a note, as reflow2 records it, by the decision kind, in its own words,
   on a person's own machine; it is refused when the design is served for others and the gateway names nobody,
   as reflow2 refuses it there (interface 6, section 6; corrected 2026-12-05 from "refused", and on 2026-12-13,
   on the owner's word, from "refused when the call has nobody established": reflow2 0.105.0 refuses only when
   it is served for others, and records the acknowledgement with its note on a local design, where no writer is
   named). A requirement `hub` makes meets the registered rules every write meets, and not the near-match check, as in
   reflow2 (decided on 2026-12-05, [detailed design 9](../detailed-design/09-hub.md), choice H1, changing the 2026-12-04 wording that named the
   near-match check).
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
- An acknowledgement recorded by a report tool with no approver named, on a person's own machine, is recorded
  with reflow2's note (*checked with build 5, step 6, against reflow2's own replies*); on a design served for
  others where the gateway names nobody, it is refused in reflow2's words (*checked with build 7, which serves
  designs for others*). The two were the other way round until 2026-12-13 (the owner's word).
- No source of `hub` writes a requirement, a decision or another kind's record straight through the batch (read
  from the crate).
- `kinds` uses no code of a session, a connection or a gateway: no such crate, module or type (read from its
  dependencies and its imports). Quoting reflow2's words about the gateway, and reading how a writer was
  established, are not such code.

*Changed on the owner's word of 2026-12-12* (build 4's check sets): the last point said "The sources of `kinds` name
no session, connection or gateway (read from the crate)". As worded it would fail on what is allowed: `kinds`
quotes reflow2's refusal words about the trusted gateway, and its signature rule reads whether the gateway named
the caller, a fact `graph` hands in, not a session. The fourth and fifth points moved to builds 5 and 7 the same
day, since what they check comes with those builds.
