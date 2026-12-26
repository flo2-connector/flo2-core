# The reasoning rules: what the 66 kept tools still reach, and what depends on it

**Status: a first pass, made on 2026-12-03, and ruled on by the owner the same day.**
[Interface 4](interfaces/04-a-kinds-rules.md) left the reasoning rules undecided until the owner had their list,
with the acceptance checks that depend on each. This is that list. It was put to the owner with a recommendation,
and the owner took it on 2026-12-03: **flo2-core does not carry the shared evaluator, to start** (section 5). The
measurements are still a first pass, and section 6 says what is not done. reflow2 was read as source only, at its
tag `v0.105.0`: nothing in it was built, run or changed. No flo2-core code exists.

It is built on [what the 66 kept tools reach](what-the-66-tools-reach.md) and on
[where reflow2's code goes](where-reflow2s-code-goes.md), section 3.1.

## 1. What "the reasoning code" is

In reflow2 a design can hold a **line of reasoning**: a step says that some records (its premises) support one
other record (its conclusion). From those steps reflow2 works out how each record reads: supported, refuted,
contested or conditional. A proof, an argument for and against, and a statistical test are all written this way.

flo2-core has already left out the tools and skills that write and report a line of reasoning:

- `add_inference` (writes a step), `reasoning_report` and `detect_defects` are not among the 66 kept tools
  (`reasoning_report`, but for its map of a proof search, and `add_inference` are kept since 2026-12-25);
- the three proof and argument skills are left out (they and design-a-phenomenon are served since 2026-12-25, on the
  owner's word: [the skill text changes](skill-text-changes.md), section 11).

**Three kept skills still have a step that writes one.** In reflow2 0.105.0 the brainstorm skill, the
intent-capture skill and the root-cause skill each tell the agent to record a consequential "this follows from
those" as a chain of steps with `add_inference` (in root-cause: the observations as premises and the cause as the
conclusion). The owner's ruling on the tool list already says a step that uses a left-out tool is dropped or
reworded, so what is decided here also decides what those three steps become (section 5). The three steps are back since
2026-12-25, with the tool they name.

A step can still arrive in a flo2-core design in two ways: it is made with the general tools (`create_node`,
`create_edge`, `draw_edges`), or it comes in with an imported design. Both are kept, so the records themselves
are stored, exported and imported without loss whatever is decided here. **The question is only what flo2-core
works out from them.**

The kept tools still reach 8,713 lines of reasoning code in 11 library files, 24% of the library that comes
over, because reflow2 runs it inside ordinary calls: when any record is read, when any link is written, and in
every whole-design report.

## 2. How it was measured, and how far to trust it

- **The code.** Every function in the 11 reasoning files that is called from outside them, by code a kept tool
  reaches, is an entry point: 58 of them. For each, the script follows the calls inside the 11 files and
  counts the lines reached. The entry points are put into eleven groups by what they do (section 4).
- **The tests.** reflow2's server has 1,600 test functions. A test is counted for a rule when the test, or a
  helper it calls, contains a word that only that rule puts in a reply (for example `statement_reading` or
  `now_refuted`).

The limits:

- **Everything that limits the reach measurement limits this.** Names are matched by reading text, not by the
  compiler; only lines inside functions are counted; the figures are the low ones.
- **Lines are counted inside the 11 files only.** What a group calls outside them (reading records, the text
  index) is in the other modules' figures.
- **The test counts are word matches, a guide and not a hand reading.** A test can be counted under several
  rules. A rule with no word of its own in a reply cannot be counted this way (section 4.7). The word for a kept
  record also matches the statistical-test files, so that row is too high.
- **A test that mentions a word may not depend on the rule.** The count that matters most is the tests that call
  only kept tools: those could be restated for flo2-core as they stand.

## 3. The main finding: it is one choice, not eleven

**4,687 of the 8,713 lines (54%) are pulled in by four or more of the eleven groups.**
They are one evaluator: the code that works out how a claim reads now, from every step that reaches it. Almost
every reasoning rule a client can see calls it.

| | Entry points | Lines |
|---|---:|---:|
| Stand without the evaluator | 33 | 1,343 (15%) |
| Need the evaluator | 25 | 7,370 (85%) |
| All | 58 | 8,713 |

So the groups in section 4 are not eleven independent choices. If the evaluator is kept, each group costs little
more to keep. If it is not, only the small rules in the first row can stay.

By file:

| File | Reached lines | Stand without the evaluator | Need it |
|---|---:|---:|---:|
| `equivalence.rs` | 158 | 8 | 150 |
| `failed_route.rs` | 270 | 79 | 191 |
| `far.rs` | 113 | 56 | 57 |
| `hypothesis.rs` | 792 | 401 | 391 |
| `inference.rs` | 4,876 | 566 | 4,310 |
| `inference/memo.rs` | 180 | 68 | 112 |
| `inference/ruling.rs` | 419 | 0 | 419 |
| `kept_record.rs` | 225 | 137 | 88 |
| `reason_to_exist.rs` | 380 | 0 | 380 |
| `reasoning.rs` | 354 | 21 | 333 |
| `search_map.rs` | 946 | 7 | 939 |

### What the tests say

| | Tests |
|---|---:|
| Server tests in reflow2 0.105.0 | 1,600 |
| Mention a reasoning word | 217 |
| ... and call at least one kept tool | 210 |
| ... and call only kept tools | 59 |
| ... and also call a reasoning tool outside the 66 | 101 |
| ... and call `add_inference` | 77 |

The 59 tests that call only kept tools are the ones that could be restated for
flo2-core as they stand. Of the other 158,
101 call a reasoning tool flo2-core does not have
(77 of them `add_inference`): to keep one, it would be rewritten to make its steps with
`create_node` and `create_edge`.

### What flo2.io holds today

From the per-design counts kept from the measurement of 2026-12-02 ([the checks](checks.md), section 10; counts
only, no design or person named):

| | |
|---|---:|
| Designs in the backup | 80 |
| Designs that hold at least one step | 26 |
| Steps in all, and links from a premise to a step | 584 and 2,022 |
| Of those 26: designs with no capability, component or interface record | 20 |
| Of those 26: designs that also hold capabilities, components or interfaces | 6 (2 of them hold three steps or fewer) |

Steps are 2% of the 31,857 records, and 492 of the 584 sit in
designs that are an argument or a proof and nothing else. The 6 designs of a system hold 92
between them; the largest design on flo2.io, of 9,472 records, holds 3.

From flo2.io's call log, read as counts only on 2026-12-02 (41,251 design-tool calls from 2026-09-24 to
2026-12-02):

| Tool | Calls | Days with a call | Last call |
|---|---:|---:|---|
| `add_inference` | 659 | 12 | 2026-11-25 |
| `reasoning_report` | 159 | 12 | 2026-11-25 |

Writing a step is not rare (2% of all calls), and it is concentrated: 12
days in ten weeks, where `add_requirement` was called on 67. That is the pattern of a few sessions of
proof and argument work, not of everyday design work.

## 4. The eleven groups

Each group says what it does, when reflow2 runs it, how big it is, which reflow2 server tests look for it, what a
client would see change without it, and what was recommended. The owner accepted every recommendation on
2026-12-03, so each is marked "Decided". The test table columns are: tests that mention the
word; of those, tests that call a kept tool; tests that call only kept tools; tests that call `add_inference`.

### 4.1 Guards on a link

**What it does.** Refuses a link that would make a line of reasoning circular (a conclusion supporting its own
premise), refuses a second conclusion on one step, refuses a link that would let a route recorded as failed
support, conclude or object to anything, and rewrites a step's generated name when its premises change.

**When it runs.** Before any link is written, and when one is deleted, whatever tool does it.

**Size.** 4 entry points; pulls 210 lines of the reasoning files,
184 of them pulled by nothing else; 43 of the 66 tools reach it. It does not need the evaluator.

| What a test looks for | Tests | Kept tool | Only kept | `add_inference` | Note |
|---|---:|---:|---:|---:|---|
| The refusal of a circular link | 1 | 1 | 0 | 1 |  |
| The refusal of a second conclusion | 0 | 0 | 0 | 0 | library tests only |
| A failed route | 14 | 13 | 0 | 11 | shared with 4.4 |

**Without it.** `create_edge` would store a circular line or a step with two conclusions. flo2-core would then
hold, and export, a design that reflow2 refuses to write.

**Decided: kept.** It is small, it stands alone, and it keeps what flo2-core stores sound for any program
that does evaluate it. It goes to `kinds`, as registered rules that run before a link is put
([interface 4](interfaces/04-a-kinds-rules.md), sections 3 and 7).

### 4.2 Small questions about a step

**What it does.** Three one-line questions: is this record a failed route, which records are a step's premises,
which is its conclusion.

**Size.** 3 entry points; pulls 26 lines of the reasoning files,
0 of them pulled by nothing else; 54 of the 66 tools reach it. It does not need the evaluator.

**Decided: kept**, with 4.1, which uses it. It goes to `kinds`.

### 4.3 The refutation watch

**What it does.** After a write, says which claims now read refuted that did not before the write.

**When it runs.** After every write that puts a link, in the step around the call.

**Size.** 4 entry points; pulls 4,618 lines of the reasoning files,
101 of them pulled by nothing else; 19 of the 66 tools reach it. It needs the evaluator.

| What a test looks for | Tests | Kept tool | Only kept | `add_inference` | Note |
|---|---:|---:|---:|---:|---|
| `now_refuted` in a write reply | 5 | 5 | 2 | 1 |  |

**Without it.** A write reply no longer carries `now_refuted`.

**Decided: not carried, to start; it goes with the evaluator** (section 5). If the evaluator is added later, it is a registered rule in `kinds` that runs
after a batch. It came with the evaluator on 2026-12-24, asked by the tools and not as a rule, and since 2026-12-25
every write is asked.

### 4.4 How one record reads

**What it does.** When a record is read, adds what the reasoning says about it: how a claim reads
(`statement_reading`), how a step reads (`inference_reading`), whether a claim is proved and what it rests on
(`proof_status`, `foundations`), the argument recorded for why a part exists (`reason_to_exist`), the conditions
a check holds under (`check_conditions`), how a failed route reads (`failed_route`), and the argument on a link.

**When it runs.** On every `get_node`, and on each record a list or search returns in full.

**Size.** 9 entry points; pulls 5,915 lines of the reasoning files,
114 of them pulled by nothing else; 19 of the 66 tools reach it. It needs the evaluator; this group is the main reason a plain read reaches the
reasoning code at all (the first coupling in [reflow2 as found](reflow2-as-found.md)).

| What a test looks for | Tests | Kept tool | Only kept | `add_inference` | Note |
|---|---:|---:|---:|---:|---|
| `statement_reading` | 16 | 16 | 3 | 11 |  |
| `inference_reading` | 27 | 27 | 2 | 25 |  |
| `proof_status` or `foundations` | 30 | 30 | 3 | 24 |  |
| `reason_to_exist` | 4 | 3 | 0 | 0 |  |
| `check_conditions` | 0 | 0 | 0 | 0 |  |
| The argument on a link | 5 | 4 | 0 | 1 |  |

**Without it.** `get_node` returns the record and its links as stored, with none of those fields.

**Decided: not carried, to start; it goes with the evaluator.** If the evaluator is added later, each is a read rule in `kinds` for the record types it
applies to, so a read of any other type no longer reaches it.

### 4.5 What a change does to the reasoning

**What it does.** When `propagate_from` walks outward from a changed record, adds the steps the change reaches,
the reasons to exist and arguments that are lost, and the records proved equivalent to a changed one.

**When it runs.** In `propagate_from`.

**Size.** 4 entry points; pulls 5,428 lines of the reasoning files,
574 of them pulled by nothing else; 19 of the 66 tools reach it. It needs the evaluator.

| What a test looks for | Tests | Kept tool | Only kept | `add_inference` | Note |
|---|---:|---:|---:|---:|---|
| `inferences`, `reasons_to_exist_lost`, `arguments_lost` or `equivalents_reached` | 9 | 9 | 3 | 5 |  |

**Without it.** `propagate_from` still follows every link as stored, a step's links among them, and no longer
says what reasoning is lost.

**Decided: not carried, to start; it goes with the evaluator.** If the evaluator is added later, it goes to `checks`, with `propagate_from`.

### 4.6 Whole-design checks of the reasoning

**What it does.** Finds, over the whole design: conclusions that do not follow, reasoning nobody has confirmed,
reasoning that is not as its author stated it, circular steps already stored, generalizations that do not hold,
assumptions and how each is held, and single records a whole line rests on.

**When it runs.** In `detect_gaps`, `gap_to_prompt`, `open_questions`, `graph_report` and `loop_status` (its
`reasoning` section).

**Size.** 18 entry points; pulls 6,219 lines of the reasoning files,
559 of them pulled by nothing else; 19 of the 66 tools reach it. It needs the evaluator, except for the plain listings (assumptions, stated
independence, equivalent pairs).

| What a test looks for | Tests | Kept tool | Only kept | `add_inference` | Note |
|---|---:|---:|---:|---:|---|
| The gap `conclusion_does_not_follow` | 2 | 2 | 1 | 1 |  |
| The gap `unconfirmed_reasoning` | 1 | 1 | 0 | 1 |  |
| The gap `reasoning_not_as_stated` | 3 | 3 | 0 | 3 |  |
| The `reasoning` section of `loop_status` | 9 | 9 | 0 | 9 |  |
| Assumptions | 8 | 7 | 0 | 7 |  |

**Without it.** Those three kinds of gap are never raised, and `loop_status` has no reasoning figures.

**Decided: not carried, to start; it goes with the evaluator.** If the evaluator is added later, each is a check in `checks`, and the evaluation is the
shared result [interface 6](interfaces/06-a-check.md) already names.

### 4.7 Delivery through a step

**What it does.** Counts a requirement as delivered when a step that holds concludes it, as well as when a
capability satisfies it.

**When it runs.** Wherever a report works out which requirements are delivered.

**Size.** 3 entry points; pulls 4,097 lines of the reasoning files,
0 of them pulled by nothing else; 19 of the 66 tools reach it. It needs the evaluator. No test can be counted by a word: a requirement delivered
this way reads the same in a reply as one delivered by a capability.

**Without it.** A requirement that only a step concludes reads as not delivered. A design of a system, where
capabilities deliver requirements, reads the same as before.

**Decided: not carried, to start; it goes with the evaluator.** If the evaluator is added later, it goes to `checks`.

### 4.8 A statistical test read from a kept record

**What it does.** `add_verification` takes an optional `hypothesis_block`: the hypothesis test held in a
calculator's kept record. Given one, it records the test on the check: its assumptions, what it spends of a
shared error budget, and a lock on its criteria once data is attached. A read then says how the test reads, and a
check reports criteria that moved after the data.

**When it runs.** In `add_verification`, on a read of that check, and in gap detection.

**Size.** 4 entry points; pulls 4,406 lines of the reasoning files,
329 of them pulled by nothing else; 19 of the 66 tools reach it. Recording and reading the test need the evaluator; reading the block and finding
moved criteria do not.

| What a test looks for | Tests | Kept tool | Only kept | `add_inference` | Note |
|---|---:|---:|---:|---:|---|
| A hypothesis test or `test_reading` | 17 | 17 | 5 | 6 |  |
| The gap `criteria_changed_after_data` | 4 | 4 | 3 | 1 |  |

**Without it.** `add_verification` has no `hypothesis_block`; a read carries no `test_reading`; the
moved-criteria gap is never raised.

**Decided: not carried, to start; it goes with the evaluator.** This is the one group that changes an argument
of a kept tool: `add_verification` no longer takes its `hypothesis_block`, and about
5 tests that could have been restated as they stand become named
differences. If the evaluator is added later, it goes to `kinds`, with the check kind.

### 4.9 A computed check and its kept record

**What it does.** Says whether a check is a computed one whose calculator record is kept. The loop figures count
such a check as a result that came back, where a status somebody typed is only a claim.

**When it runs.** In `loop_status`, `graph_report` and `open_questions`.

**Size.** 1 entry point; pulls 137 lines of the reasoning files,
8 of them pulled by nothing else; 3 of the 66 tools reach it. It does not need the evaluator.

| What a test looks for | Tests | Kept tool | Only kept | `add_inference` | Note |
|---|---:|---:|---:|---:|---|
| A kept record | 22 | 22 | 4 | 8 | too high: the word also matches the statistical-test files |

**Without it.** A design whose checks are all computed ones reads as if no result had ever come back.

**Decided: kept.** It is not reasoning in the sense of sections 4.3 to 4.8: it is a rule about one kind of
record, it is small, and the calculators that work beside a design depend on it. It goes to `kinds`, with the
check kind, and `checks` reads it.

### 4.10 The value of a round of a proof search

**What it does.** When `record_finding` records the end of a round of a proof search, writes how every claim on
the path to the target reads at that moment.

**When it runs.** In `record_finding`, only for a finding of that one type.

**Size.** 2 entry points; pulls 5,974 lines of the reasoning files,
948 of them pulled by nothing else; 19 of the 66 tools reach it. It needs the evaluator, and it pulls more code that nothing else uses than any
other group.

| What a test looks for | Tests | Kept tool | Only kept | `add_inference` | Note |
|---|---:|---:|---:|---:|---|
| A search round | 4 | 3 | 0 | 3 |  |

**Without it.** `record_finding` stores a search-round finding as any other finding.

**Decided: left out.** This would have been left out whatever was decided about the evaluator. It serves the proof skills, which are
already left out, and no test that calls only kept tools looks for it.

### 4.11 Reading a line of reasoning for another design

**What it does.** When a step in one design of a hub names a premise held in another, reads how that far record
stands, and lists the references a design's reasoning makes into other designs.

**When it runs.** Before every call on a design whose reasoning names a record of another, and when `propagate_from`
follows links into another design.

**Size.** 6 entry points; pulls 4,699 lines of the reasoning files,
80 of them pulled by nothing else; 52 of the 66 tools reach it. Reading the far record needs the evaluator; listing the references does not.

| What a test looks for | Tests | Kept tool | Only kept | `add_inference` | Note |
|---|---:|---:|---:|---:|---|
| Reasoning that crosses designs in a hub | 1 | 1 | 0 | 1 |  |

**Without it.** A link into another design is still stored, shown and followed by the hub. The far record's
standing in a line of reasoning is not worked out.

**Decided: not carried, to start.** The evaluator came on 2026-12-24 (section 5), and this on 2026-12-25, as a later
step of the same plan: such a premise reads as it reads in its own design, by reflow2's rules and in its words
([interface 8](interfaces/08-find-a-design-by-its-id.md), section 3, "What a design's reasoning rests on elsewhere").

## 5. The ruling

**Decided by the owner on 2026-12-03: flo2-core does not carry the evaluator, to start.** It keeps the guards on
a link (4.1, 4.2) and the kept-record rule (4.9), 347 lines, and the small question "does this record
take part in a line of reasoning" (58 more), which the note on a read needs: 405 of the
8,713 lines. The other 8,308 do not come over. It was put to the owner as a recommendation
with the reasons and costs below, and the owner took it ("go with both your recommendations").

Why:

1. **It follows the choices already made.** The tool that writes a step, the report that reads a line of
   reasoning and the three skills that teach it are left out. Keeping the evaluator would keep more than a fifth
   of the library that comes over for records flo2-core has no tool of their own to write.
2. **It is the largest single cut on offer, and it removes the first coupling** found in the step-back look: a
   plain read no longer reaches the evaluator.
3. **reflow2 stays.** A design that argues or proves keeps the engine that evaluates it. Of the
   26 designs on flo2.io that hold a step, 20 hold nothing of a system design, and
   they hold 492 of the 584 steps.
4. **It can come back as one unit.** Because the evaluator is one piece, adding it later is adding one unit to
   `kinds` and its checks to `checks`; no module's "may use" list changes, and interface 6 keeps the place for
   its result. Section 4 says where each group would go.

What it costs:

- **26 of the 80 designs on flo2.io read differently in flo2-core**: their steps are
  kept, and nothing says how a claim reads. For 20 of them that is the whole point of the design,
  so they stay with reflow2. 6 designs of a system hold 92 steps between them.
- **Three kept skills each change a step** (section 1). The brainstorm and intent-capture skills drop the step
  that records a consequential choice as a chain. The root-cause skill keeps recording the cause as a dated
  finding with its cause link and the evidence for it, which `record_finding` already does, and drops the chain.
  This is the cost that touches everyday work: a cause or a choice is recorded with its evidence in words, and
  nothing re-checks it when a premise changes. (The three have their step back since 2026-12-25.)
- **About 59 reflow2 tests that could be restated as they stand become named
  differences**, and about 151 more that would have needed
  rewriting are not restated. Both are word counts (section 2).
- **One argument of `add_verification` goes**: its `hypothesis_block` (4.8). (It is taken since 2026-12-25.)
- **The tool that writes a step does not join the tool list.** A step can still be written with `create_node` and
  `create_edge`, and it still arrives by import. (It joined on 2026-12-25, with the eighth of the nine steps below.)

Two things came with it, so that the loss was never silent: a read of a record that takes part in a line of
reasoning said that the line is stored and not evaluated, and an import's report counted the steps a file holds with
the same note.

**Changed on 2026-12-24: the evaluator is carried.** The owner asked for it, in nine steps; with the fourth the
replies read a line of reasoning by the rules above, and the note on a read is gone. The import's report still
counts the steps, and says which reads say how they read. The evaluator is a unit of `checks` ([detailed design
7](detailed-design/07-checks.md), section 3, "How a line of reasoning reads"), with three differences, the owner's
own ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 8, its last rows). With the fifth step
`add_verification` takes its `hypothesis_block` again (4.8): what is written of a test is in `kinds`, with the check
kind, and what the check then reads is asked of the evaluator. The table below is what was carried before it, and where
it stands.

Where the carried parts go:

| Part | Lines | Goes to | How |
|---|---:|---|---|
| The guards on a link, with the small questions they ask (4.1, 4.2) | 210 | `kinds` | registered rules that run before a link is put ([interface 4](interfaces/04-a-kinds-rules.md), sections 3 and 7) |
| The kept-record rule (4.9) | 137 | `kinds`, with the check kind | `checks` reads it |
| "Does this record take part in a line of reasoning" | 58 | `kinds` | the small question the note on a citation asks; until 2026-12-24 also a read rule that gave the note |
| The count of steps in an import | 0 | `exchange` | a count of the records of the step type, made as the file is read. It needs none of the reasoning code |

**Decided by the owner later on 2026-12-03:** two points of placement that the first recommendation did not
name. They were put to the owner by name, and the owner took both.

- The note on a read is registered **for every record type**, because a record of any type can be a premise.
  Interface 4 asks that "every type" be said on purpose; this is its second such rule, after the mark that a
  record is discontinued. A plain read of any record then still ran one small rule that looks at that record's
  links, and never the evaluator. (Gone on 2026-12-24 with the note.)
- There is no unit of `kinds` for a line of reasoning. The guards and the note sit in the unit "typed links and
  their review"; the kept-record rule sits in the verification unit.

## 6. What this settles, and what it does not

Settled by the owner on 2026-12-03:

- the evaluator and every group that needs it are not carried, to start (4.3 to 4.8, 4.11; until 2026-12-24, section
  5, and 4.11 until 2026-12-25);
- the guards on a link, the small questions and the kept-record rule are kept (4.1, 4.2, 4.9);
- the value of a round of a proof search is left out (4.10);
- a read and an import each say that a line of reasoning is stored and not evaluated (until 2026-12-24, section 5);
- the three skill steps change as section 5 says, and `add_verification` loses one argument;
- where the kept parts sit: the note on a read ran for every record type, and the parts sit in two existing
  units of `kinds` (section 5).

It rests on what this list gave the owner:

- what the reasoning code does, in eleven groups, and which calls run it;
- that the eleven are in effect one choice, because 54% of the code is one shared evaluator;
- which reflow2 tests look for each rule, as word counts;
- how many designs on flo2.io hold a step today, and how often a step was written;
- that three kept skills have a step that writes one.

Not settled: nothing on this list.

Not done:

- No test was read by hand. Before any test is named a difference, the tests in its row are read.
- The three skill texts are not edited yet. They are edited when the skills are brought over.
- The count of designs is from the backup of 2026-12-02; it is taken again before any design is moved, with the
  rest of that measurement.
- The reply fields named here were read from reflow2's source and tests, not from a running server.
