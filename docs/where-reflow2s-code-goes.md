# Where reflow2's code goes: its files against the thirteen modules

**Status: a first pass, made on 2026-12-02 and revised on 2026-12-03, and a proposal.** The owner asked for a table from reflow2's files to
flo2-core's thirteen modules, so that each module's interface document can say which code it draws on. This is
that table. Only the rows marked "named" repeat something already agreed; every other row is either measured or a
judgment made by reading, and says which. reflow2 was read as source only, at its tag `v0.105.0`: nothing in it
was built, run or changed. No flo2-core code exists.

Revised on 2026-12-03 for four rulings of the owner: the two small helpers (section 3.3), the reports about a
saved copy (section 3.5), the reasoning family (section 3.1, with [the list of reasoning rules](reasoning-rules.md))
and where a design's lessons are delivered (section 3.7).

It is built on [what the 66 kept tools reach](what-the-66-tools-reach.md), which says which files come over, and
on the [module list](modules.md), which says which module does the work for each tool.

**Changed on 2026-12-14.** The owner added a fourteenth module, `reconcile`, and eight tools to the kept ones. The
table below is as measured for the thirteen modules and the 66 tools; it is not measured again. What it gives to
`checks` of `drift.rs` and of the last part of `verify.rs` (the comparison of a test run) is `reconcile`'s, with
`coverage.rs`, which no kept tool reached before; `measure.rs` is not carried, to start
([detailed design 14](detailed-design/14-reconcile.md), section 7).

**Changed on 2027-01-01.** The owner added a seventeenth, `sysml`. Nothing of reflow2 goes to it: reflow2 has no SysML.

**Changed on 2026-12-31.** The owner added a sixteenth, `calc`. Nothing of reflow2 goes to it: reflow2 works out no
number.

**Changed on 2026-12-30.** The owner added a fifteenth, `planning`. What the table gives to `checks` and to `kinds` of
reflow2's work on increments goes to it instead ([detailed design 15](detailed-design/15-planning.md), section 7).

## 1. How it was made, and how far to trust it

Every file that a kept tool reaches (168 files: 101 in the library,
67 in the server) has one row. A row names the one module most of the file's
reached code goes to, and the other modules that take a part of it. Each row says on what basis:

| Basis | What it means | Files | Reached lines |
|---|---|---:|---:|
| named | The module list or an interface document already names this file, or the place it belongs. | 43 | 14,765 |
| measured | At least 90% of the file's reached lines are reached only through the tools of that one module. | 43 | 15,174 |
| read | A judgment, made from the file's opening comment, the names of its reached functions, and which tools reach them. | 50 | 12,198 |
| decided | A choice the owner has made. For most of these files it leaves the code out, to start. For the two small helpers (section 3.3), the lessons file (section 3.7) and the kept parts of the reasoning family (section 3.1) it names where they go. | 26 | 10,803 |
| proposed | It serves a way of starting the program that is not among the three the module list proposes. | 6 | 632 |

The column "the measure" gives the evidence beside each judgment: the module whose tools alone reach the largest
share of the file's reached lines, or "shared" when most of those lines are reached by the tools of two or more
modules.

The limits:

- **Everything that limits the reach measurement limits this.** Names are matched by reading text, not by the
  compiler; only lines inside functions are counted; the figures are the low ones.
- **A file is counted whole under its first module.** So the totals per module in section 2 are rough. A file that
  splits is marked, and section 3.2 lists the large ones.
- **The measure sees the work a tool's handler calls, not the steps around a call.** `callpath`, `host` and the
  hub's `member` routing sit above the handlers. Their rows are named by an interface document or judged from
  reading, and the line counts beside them are small for that reason, not because the code is small.
- **"Measured" is strong for `checks` and `kinds` and weak elsewhere.** Those two modules have 45 of the 66 tools
  between them. A lower layer such as `graph` or `store` is reached by nearly every tool, so no one module's tools
  reach it alone, and its rows rest on the module list or on reading.
- **Some links in the map of calls are false** (section 3.6). The audit that found them was not exhaustive.
- **A row is where the code's subject belongs, not a plan to copy the file.** Code is brought over piece by piece
  against its tests, and the new structure comes first.

The scripts that made the table are kept outside this repository.

## 2. The summary

| Goes to | Library files | Library lines reached | Server files | Server lines reached |
|---|---:|---:|---:|---:|
| `store` | 8 | 1,176 | 0 | 0 |
| `schema` | 6 | 898 | 0 | 0 |
| `graph` | 9 | 3,438 | 0 | 0 |
| `search` | 3 | 715 | 0 | 0 |
| `views` | 1 | 42 | 0 | 0 |
| `kinds` | 13 | 4,125 | 2 | 330 |
| `checks` | 36 | 14,710 | 3 | 277 |
| `exchange` | 4 | 1,240 | 3 | 792 |
| `hub` | 4 | 1,042 | 4 | 965 |
| `skills` | 0 | 0 | 2 | 201 |
| `tools` | 1 | 20 | 25 | 10,308 |
| `callpath` | 2 | 94 | 7 | 1,564 |
| `host` | 1 | 87 | 5 | 390 |
| The reasoning family: not carried, to start, but for 405 lines | 11 | 8,713 | 0 | 0 |
| Not carried, to start | 2 | 695 | 16 | 1,750 |
| **All** | 101 | 36,995 | 67 | 16,577 |

Read with the limits above: `checks` is where most of the library lands (40% of
what comes over), as the module list expected. `kinds` is second among the modules. The reasoning family is larger than
`kinds`; by the owner's ruling of 2026-12-03 all but 405 of its lines are not carried, to start (section 3.1). `views` is small because flo2-core works those results out in a new way, and
`callpath` and `host` are small because the measure does not see them.

The eleven schema files are data, not code, and are not in the table. They go to `schema`, as already decided.
The skill texts are data too: fourteen of them go to `skills`, and two more since the owner kept where-does-it-go
and build-gate on 2026-12-18, sixteen in all; four more, on arguments and proofs, on
2026-12-25.

## 3. What the table found

### 3.1 The reasoning family is about a quarter of the library the kept tools reach, and most of it is not carried

11 library files, 8,713 reached lines, 24% of the library's 36,995:
steps from premises to a conclusion, how a record reads because of them, proven equivalence, hypothesis tests read
from a kept record, failed routes, and the map of a proof search. The tools that argue a line of reasoning are
left out, but the kept tools still reach this code:

- when a record is read, reflow2 works out how it reads from the steps that rest on it. 54 of the 66 tools reach
  some of `inference.rs`, and 19 reach at least half of it: the tools that read a record and the reports;
- `add_verification` reaches 712 of the 792 lines reached in `hypothesis.rs`, and the same 19 reach more than half;
- `record_finding` reaches all 946 lines reached in `search_map.rs`; no other tool reaches more than 15.

[Interface 4](interfaces/04-a-kinds-rules.md) left the reasoning rules undecided until the owner had their list,
with the acceptance checks that depend on each. That list is [the reasoning rules](reasoning-rules.md). It finds
that more than half of this code is one shared evaluator, so keeping it or not is in effect one choice.

**Decided by the owner on 2026-12-03: the evaluator is not carried, to start.** Of the 8,713 lines, 405
come over, all to `kinds`: the guards that run when a link is written and the small questions they ask (210), the
kept-record rule (137), and the question "does this record take part in a line of reasoning" (58). The other
8,308 do not. A record that takes part in a line of reasoning is still stored, exported and
imported without loss; a read of it says that flo2-core stores the line and does not evaluate it, and the import
report counts the steps a file holds with the same note. Every reply that in reflow2 says a record reads as
supported or refuted differs here, and the reflow2 tests that assert it become named differences. The evaluator
can be added later as one unit; [the reasoning rules](reasoning-rules.md), section 4, says where each group would
go.

**Changed on 2026-12-24.** The evaluator came over, as one unit of `checks` (`reasoning/`), and the replies read it:
a record says how it reads, a write what it refuted, a report what the reasoning owes. The note is gone. What of the
8,308 lines is still not here is the map of a proof search. Four parts came on 2026-12-25: `add_inference`, which is
in the typed links' unit of `kinds` (`typed_links/step.rs`) beside the guards it asks; `reasoning_report`, whose
reading is in `reasoning/` beside the evaluator and whose page is `tools`'; a statistical test is written by the
check unit of `kinds` (`verification/hypothesis_test.rs`, `verification/record_test.rs`), and a premise held in
another design is read by `far.rs` of `checks`, with what the server reads before a call in `hub`.

The table keeps the eleven files together under one heading. Four of them have a part that is carried, and their
rows say how many lines.

### 3.2 Files that split across modules

39 files, apart from the handler files, have parts that go to more than one module. The large ones:

| File | Reached | First module | Parts also go to |
|---|---:|---|---|
| `detect.rs` (library) | 5,683 | `checks` | `kinds` |
| `graph.rs` (library) | 1,480 | `graph` | `kinds`, `tools` |
| `service.rs` (server) | 1,343 | `tools` | `callpath`, `host` |
| `temporal.rs` (library) | 890 | `kinds` | `checks`, `graph` |
| `depends.rs` (library) | 635 | `hub` | `checks` |
| `identity.rs` (library) | 595 | `graph` | `host`, `kinds` |
| `owed.rs` (library) | 557 | `checks` | `kinds` |
| `budget.rs` (library) | 489 | `kinds` | `checks` |
| `provenance.rs` (library) | 433 | `graph` | `exchange`, `tools` |
| `saved_design.rs` (server) | 408 | `exchange` | `hub` |
| `foundation/store/engine/mod.rs` (library) | 385 | `store` | `graph` |
| `relate.rs` (library) | 332 | `kinds` | `checks` |
| `structure.rs` (library) | 322 | `checks` | `views` |
| `hierarchy.rs` (library) | 316 | `checks` | `kinds` |
| `node_edges.rs` (library) | 314 | `graph` | `views` |
| `verify.rs` (library) | 309 | `checks` | `kinds` |

The eleven handler files split by design: a handler stays in `tools`, and a rule written inside it goes to the
module that does the work. `tools/capture.rs` alone holds 15 kept handlers and 2,466 reached lines.

### 3.3 The two small helpers get no module of their own

- `dates.rs` (73 lines): calendar arithmetic, used by code that goes to `kinds`, `search` and `checks`.
- `sanitize.rs` (37 lines reached): strips hidden instructions out of incoming text. Import uses it, and stage 3
  of the steps around a call does the same job for a write.

The only modules that all of their users may use are `graph` and, through it, `schema`. **Decided by the owner on
2026-12-03:** no fourteenth crate. Calendar arithmetic sits beside the definition of a property's value in
`schema` and is handed on by `graph`, as was decided for values. The cleaning of text sits in `graph`, offered
with the write batch, since both of its users write through one. No module's "may use" list changes.

### 3.4 Code that reflow2 runs inside a check, and flo2-core gives to `hub` and `host`

In reflow2, `propagate_from` carries a change's spread into another design itself, so its handler reaches the code
that finds and opens a design: `registry_http.rs`, `registry.rs`, `discover.rs`, `opening.rs`, and most of what is
reached in `provenance.rs`. The measure therefore shows those files as reached "only through the tools of
`checks`". The module list already says otherwise: `checks` may not use `hub` or `host`; carrying a change from
one member to the next is `hub`'s job, and finding a design by its id is offered by `host`
([interface 8](interfaces/08-find-a-design-by-its-id.md)). Those rows follow the module list, not the measure.

The module list's `hub` entry named `tools/exchange.rs` as a file the hub draws from. At 0.105.0 that file holds
the handlers of `import_graph`, `export_graph`, two `kinds` tools and 16 tools that are left out; none of the
hub's four tools is in it. Their handlers are in `tools/built.rs` and `tools/capture.rs`, and the work they call
is in `depends.rs`, `flowdown.rs` and `crosslink.rs`. The entry is corrected.

### 3.5 Files that only make sense where the program can see this machine's files

7 files that come over, 1,362 reached lines, read or write files on the machine the program runs on: the saved
copy of a design, git, a registered file's checksum, a project's own settings. Hosted, no tool opens a file by a
path ([interface 12](interfaces/12-what-the-gateway-sends.md)), so this code comes over for the local way of
running only, if at all. They are marked "local" in the tables:
`saved_design.rs`, `git.rs`, `mcp_http.rs`, `nudge.rs`, `measure.rs`, `sync.rs`, `wall_check.rs`.

[Interface 11](interfaces/11-the-import-and-export-file.md) already decided that no export file is kept current
after writes, to start, and that the finding that a design was never exported is left out with it.

**Decided by the owner on 2026-12-03:** the rest of what reflow2 does with a saved copy goes the same way, to
start. That is what the store holds that the saved copy does not (`unexported.rs`, and the part of `compare.rs`
that is reached), whether the shared copy moved since the session last looked (`sync_debt.rs`), and the reading
of the file in a code folder that names its design (`pointer.rs`). With no copy kept current there is nothing for
them to compare against. `loop_status` reports the first three today, so its reply differs from reflow2's there,
and the reflow2 tests that assert them become named differences. Any of them can be added later, with the export
file kept current.

7 local files are under "not carried" for these reasons: `unexported.rs`, `sync_debt.rs`, `compare.rs`, `call_export.rs`, `export_standing.rs`, `pointer.rs`, `auto_export.rs`.

### 3.6 False links in the map of calls

Following paths through the map showed links that are two functions sharing a name, not a call:

- **A handler's `edges.classify(...)`** is the function that sorts the links a constructor drew. The map also
  matched it, from 5 functions in the handler files, to a function of the same name in the read-only client, which pulled in the
  proxy and the shared server.
- **7 links run from the library to the server.** The library cannot call the server at all, so every one is
  false:

| Library function | Matched to, in the server |
|---|---|
| `DesignGraph::set_artifact_checksums_with` in `bulk.rs` | `ReflowService::set_artifact_checksum` in `tools/built.rs` |
| `DesignGraph::changes_that_may_have_fixed` in `detect.rs` | `SettleWatch::before` in `settles.rs` |
| `DesignGraph::record_hypothesis_test` in `hypothesis.rs` | `Mode::named` in `one_shot.rs` |
| `store_has_content` in `identity.rs` | `BearerConfig::metadata` in `bearer.rs` |
| `DesignGraph::test_read` in `inference.rs` | `Mode::named` in `one_shot.rs` |
| `DesignGraph::graph_report` in `report.rs` | `ReflowService::dimension_drifts` in `tools/coherence.rs` |
| `DesignGraph::debt_since` in `report.rs` | `ReflowService::detect_gaps` in `tools/coherence.rs` |

With all of them cut, the server's low figure falls from 16,577 to 15,818 lines (759 fewer, 5%); the
library's is unchanged at 36,995. The lines that go: `shared.rs` 333, `proxy.rs` 100, `read_only_client.rs` 91, `tools/coherence.rs` 91, `profile.rs` 43, `mcp_http.rs` 41, `tools/built.rs` 20, `one_shot.rs` 19, `bearer.rs` 12, `service.rs` 6, `content_policy.rs` 3.

7 files are reached through these links and nothing else: `shared.rs`, `proxy.rs`, `read_only_client.rs`, `profile.rs`, `one_shot.rs`, `bearer.rs`, `content_policy.rs`. All but `one_shot.rs`
belong to things flo2-core does not carry, to start. The lines lost in `tools/coherence.rs` and `tools/built.rs`
are the handlers of two tools that are left out.

The figures elsewhere in this document and in the reach document are the uncut ones. The audit was made by
following paths and by the one rule that the library cannot call the server; a false link inside one crate would
not be caught by it, so others may exist.

### 3.7 Smaller points

- **Lessons cannot live in `skills`.** `lessons.rs` (167 lines) reads the lessons a design holds; `skills` may
  use nothing. **Decided by the owner on 2026-12-03:** a design's lessons are carried in the two places that are
  read for each call, beside a skill's text in `get_skill` and beside one tool's description when
  `describe_schema` is asked about that tool. Neither touches the fixed tool list, which stays without lessons as
  decided on 2026-12-02. The handler in `tools` joins the fixed text from `skills` with the lessons it reads
  through `graph`, and a finding's `steps` are still checked against the fixed list of names when it is written.
  This is weaker than reflow2, which also puts a tool's lessons on the tool list: here a lesson about a tool
  arrives only when the agent asks about that tool.
- **The text index sits under the store in reflow2** (`foundation/store/engine/fulltext.rs`). The module list
  says `store` draws from `foundation/store/`; this one file goes to `search`.
- **Five graph algorithms beside the two the owner ruled on** (`paths`, `cuts`, `scc`, `cycles`, `components`)
  are reached only by reports, so the table puts them in `checks` with the reports that use them.

## 4. The table

### `store`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `foundation/store/engine/mod.rs` | 385 of 562 | `graph` | named | shared 81% | The storage engine. Its check of each write against the schema moves up into `graph` (interface 1). |
| `foundation/store/engine/batch.rs` | 204 of 204 |  | named | shared 100% | A batch committed whole or not at all. |
| `foundation/store/engine/scan.rs` | 155 of 155 |  | named | shared 61% | Scans. |
| `foundation/store/keys.rs` | 135 of 146 |  | named | shared 79% | The layout of the keys. |
| `foundation/store/backend.rs` | 117 of 348 |  | named | `checks` 81% | The storage operations and their two backends. |
| `foundation/store/engine/nodes.rs` | 83 of 196 | `graph` | named | shared 89% | Records as keyed values. |
| `foundation/store/engine/edges.rs` | 53 of 112 |  | named | shared 100% | Links as keyed values. |
| `foundation/store/cache.rs` | 44 of 79 |  | named | shared 61% | The read cache. |

### `schema`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `vocabulary.rs` | 337 of 592 |  | read | shared 92% | What the schema accepts, for `describe_schema`. |
| `foundation/core/schema.rs` | 332 of 676 |  | named | shared 90% | Checks one record or link against the schema. |
| `nodes.rs` | 76 of 87 |  | read | `checks` 58% | The names of record and link types as constants, and a small property builder. |
| `dates.rs` | 73 of 83 | `graph` | decided | shared 100% | Calendar arithmetic. Decided on 2026-12-03: it sits in `schema` beside the definition of a property's value, and `graph` hands it on to the code in `kinds`, `search` and `checks` that uses it. |
| `foundation/core/value.rs` | 54 of 54 |  | named | shared 100% | The definition of a property's value. |
| `schema.rs` | 26 of 177 |  | named | `kinds` 54% | Loads the schema files. |

### `graph`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `graph.rs` | 1,480 of 2,138 | `kinds`, `tools` | named | shared 55% | The open design. Its storage half goes to `graph`; its helpers for particular link types go to `kinds`; opening goes to the "put a design together" function in `tools`. |
| `identity.rs` | 595 of 637 | `host`, `kinds` | read | shared 69% | The design's own name and id. Finding the store on disk goes to `host`; whether a seat is still live goes to `kinds`. |
| `provenance.rs` | 433 of 472 | `exchange`, `tools` | read | `checks` 80% | Which program version wrote the store, checked on open. A weak judgment: it could sit with opening, in `tools`. Mostly reached because `propagate_from` opens another design. |
| `node_edges.rs` | 314 of 314 | `views` | read | `graph` 74% | One record's links, read back. In flo2-core the neighbours come from `views`. |
| `twins.rs` | 262 of 285 | `exchange` | named | shared 82% | Paired-link upkeep. Its one-time repair of old data goes to `exchange`. |
| `foundation/store/engine/stamps.rs` | 162 of 277 |  | named | shared 50% | The times written on a record. Interface 1 moves them out of the store and into `graph`. |
| `bulk.rs` | 136 of 200 |  | read | shared 37% | Many records or links written in one call. |
| `sanitize.rs` | 37 of 58 |  | decided | `exchange` 100% | Strips hidden instructions out of text that comes in. Decided on 2026-12-03: `graph` offers it with the write batch, so import (`exchange`) and stage 3 (`callpath`) both reach it. |
| `graph_read.rs` | 19 of 57 |  | named | shared 100% | Reads of the open design. |

### `search`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `foundation/store/engine/fulltext.rs` | 292 of 304 | `store` | read | `checks` 69% | Keeps the text index in step with the store. It sits under `foundation/store/` in reflow2, but full-text search is `search`'s job. |
| `foundation/text.rs` | 263 of 314 |  | read | shared 53% | The text index itself. |
| `search.rs` | 160 of 170 | `kinds` | read | shared 100% | `search_design`. The near-match check in `kinds` also searches. |

### `views`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `graphalg/betweenness.rs` | 42 of 42 |  | named | `checks` 100% | The centrality measure, kept as a derived result (the owner's ruling). |

### `kinds`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `temporal.rs` | 890 of 992 | `checks`, `graph` | read | shared 41% | Change over time (change event and snapshot unit). `arrival_delta` is a check. Keeping a replaced value on every revise is reached by most write tools. |
| `artifact.rs` | 606 of 707 |  | measured | `kinds` 93% | Registered files and their checksums (artifact and checksums unit). |
| `budget.rs` | 489 of 613 | `checks` | read | shared 73% | A budget summed down its parts (constraint and targets unit). The sum is worked out when a record is read, and by reports. |
| `supersede.rs` | 391 of 391 |  | measured | `kinds` 100% | A new record that replaces an older one says so: the near-match choice, kept. |
| `balance.rs` | 376 of 729 |  | measured | `kinds` 99% | What a release took away beside what it added (epoch and release unit). |
| `relate.rs` | 332 of 373 | `checks` | read | `kinds` 72% | Relating a new record to what is already there (typed links and their review unit). |
| `intent.rs` | 290 of 304 |  | named | shared 76% | The guards that intent moves only on the owner's word. About 40 tools reach them. Interface 4 keeps them for every record type. |
| `operate.rs` | 275 of 477 |  | measured | `kinds` 100% | Operation records. Reached through `draw_edges` and the release tools. |
| `flow.rs` | 193 of 656 |  | read | `kinds` 100% | Flows. Reached through `draw_edges` (typed links unit). |
| `claims.rs` | 112 of 214 |  | read | `kinds` 61% | Claims on a part of the design (claims and seats unit). |
| `alternatives.rs` | 78 of 266 | `checks` | read | `kinds` 74% | The options weighed under a decision (decision unit). |
| `genesis.rs` | 76 of 76 |  | measured | `kinds` 100% | Starting a project (project start unit). |
| `close_increment.rs` | 17 of 483 |  | read | shared 100% | Closing an increment (`planning`; the epoch and release unit of `kinds` until 2026-12-30). 17 lines are reached. |

**Server**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `prose_currency.rs` | 177 of 177 |  | measured | `kinds` 100% | Says when a status has moved past the prose that describes it. |
| `measure.rs` | 153 of 178 | `checks` | read | shared 100% | Local. Measures a registered file's checksum (artifact and checksums unit). |

### `checks`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `detect.rs` | 5,683 of 5,891 | `kinds` | measured | `checks` 92% | Gap detection: the largest file that comes over. About 200 lines are near-match checks that constructors use. |
| `report.rs` | 1,572 of 1,608 |  | measured | `checks` 96% | `graph_report`. |
| `heal.rs` | 1,263 of 2,486 |  | measured | `checks` 99% | Structural defects. About half is reached: the tools that repair are left out. |
| `closure.rs` | 631 of 648 |  | read | `checks` 90% | The closure report. |
| `propagate.rs` | 574 of 580 |  | measured | `checks` 100% | `propagate_from`: what a change reaches. |
| `owed.rs` | 557 of 565 | `kinds` | read | `checks` 64% | Which kept computations a change says must be run again. |
| `drift.rs` | 402 of 421 |  | measured | `checks` 100% | `reconcile_artifacts`: what the design says was built against the files. |
| `maturity.rs` | 352 of 352 |  | measured | `checks` 100% | Where a design sits between function and structure. |
| `structure.rs` | 322 of 337 | `views` | measured | `checks` 100% | The design as a network, for the defect checks. flo2-core keeps neighbours as a derived result in `views`. |
| `hierarchy.rs` | 316 of 338 | `kinds` | read | `checks` 57% | The parent-and-part spine and its defects. The guard on a new parent link is used by constructors. |
| `verify.rs` | 309 of 863 | `kinds` | read | `checks` 63% | Verification. What is reached is mostly two reads that reports use; the write side belongs to the verification unit. |
| `open_increments.rs` | 287 of 326 |  | measured | `checks` 100% | Increments planned and never closed. |
| `confirm.rs` | 277 of 277 |  | measured | `checks` 99% | When each claim was last checked against reality. |
| `graphalg/communities.rs` | 270 of 270 |  | named | `checks` 100% | The finding of communities (the owner's ruling). |
| `allocate.rs` | 198 of 278 |  | measured | `checks` 100% | Scores how functions are spread over components. |
| `arrival.rs` | 182 of 189 |  | read | `checks` 73% | Whether something the design pointed at has since been built. |
| `granularity.rs` | 167 of 167 |  | measured | `checks` 100% | Whether the build separates what the design separates. |
| `scope.rs` | 163 of 188 |  | measured | `checks` 100% | Runs the checks over one part of a design. |
| `surprises.rs` | 162 of 162 |  | measured | `checks` 100% | Links that join otherwise distant parts. |
| `repair.rs` | 136 of 146 |  | measured | `checks` 100% | What still rests on a patch. |
| `edge_prose.rs` | 117 of 126 |  | measured | `checks` 100% | Whether the note on a link has gone stale. |
| `dimensions.rs` | 97 of 181 |  | measured | `checks` 100% | A quality measure per record, and how it drifts. |
| `graphalg/paths.rs` | 96 of 116 |  | measured | `checks` 100% | A graph algorithm. Not one of the two the owner ruled on; only reports reach it. |
| `loop_closure.rs` | 92 of 92 |  | measured | `checks` 100% | Whether a real result ever came back into the design. |
| `awaiting.rs` | 80 of 80 |  | measured | `checks` 100% | Built work whose record still waits for the owner's word. |
| `graphalg/cuts.rs` | 73 of 73 |  | measured | `checks` 100% | A graph algorithm. Not one of the two the owner ruled on; only reports reach it. |
| `graphalg/scc.rs` | 62 of 62 |  | measured | `checks` 100% | A graph algorithm. Not one of the two the owner ruled on; only reports reach it. |
| `frontier.rs` | 43 of 135 |  | measured | `checks` 100% | Where an adoption that can be resumed stands. |
| `graphalg/cycles.rs` | 43 of 43 |  | measured | `checks` 100% | A graph algorithm. Not one of the two the owner ruled on; only reports reach it. |
| `graphalg/graph.rs` | 43 of 108 | `views` | measured | `checks` 100% | The network the graph algorithms run on. In flo2-core a check reads neighbours from `views`, so little of it may be needed. |
| `agent.rs` | 38 of 132 |  | measured | `checks` 100% | Turns a gap into a question, for `gap_to_prompt`. |
| `graphalg/components.rs` | 37 of 37 |  | measured | `checks` 100% | A graph algorithm. Not one of the two the owner ruled on; only reports reach it. |
| `stop.rs` | 26 of 51 | `callpath` | measured | `checks` 100% | A long read stops when its caller says so. |
| `stats.rs` | 21 of 21 |  | measured | `checks` 100% | Two statistics functions used by one check. |
| `llm.rs` | 12 of 100 |  | measured | `checks` 100% | 12 lines reached through `gap_to_prompt`. |
| `fielded.rs` | 7 of 228 |  | measured | `checks` 100% | Its own tool is left out. 7 lines shared with `reconcile_artifacts` are reached. |

**Server**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `nudge.rs` | 183 of 201 |  | measured | `checks` 100% | Local. Whether this project has a reminder at the end of a session. `loop_status` says it. |
| `time_budget.rs` | 70 of 137 | `callpath` | measured | `checks` 100% | How long `loop_status` may take. |
| `wall_check.rs` | 24 of 84 |  | measured | `checks` 100% | Local. A walk over code files that checks an import boundary. 24 lines are reached. |

### `exchange`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `export.rs` | 665 of 1,170 |  | read | `exchange` 70% | The whole design as one document, and back again. |
| `item_layout.rs` | 322 of 328 |  | read | shared 62% | The saved design laid out as one file per record and one per link. Its reading is in `exchange` since 2026-12-22 (build 8, step 12), for a design pinned on a person's own machine; its writing is not carried. |
| `narrowing.rs` | 207 of 640 |  | named | `checks` 71% | What a schema change took away, and the conversion each one shipped. The module list puts one-time conversions in `exchange`. |
| `sync.rs` | 46 of 90 |  | measured | `exchange` 100% | Local. Writing over a saved design that moved in the meantime. |

**Server**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `saved_design.rs` | 408 of 408 | `hub` | read | `exchange` 65% | Local. Reads the saved copy of a design from this machine. For a pinned design that is `host`'s since 2026-12-22 (build 8, step 12). |
| `git.rs` | 281 of 473 |  | measured | `exchange` 100% | Local. Reads git for `export_graph`. |
| `export_write.rs` | 103 of 108 |  | measured | `exchange` 100% | Writes the export. |

### `hub`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `depends.rs` | 635 of 800 | `checks` | read | shared 80% | Naming another design and its version, and comparing against it. The comparison is also reached from two reports. |
| `flowdown.rs` | 254 of 254 |  | read | `hub` 83% | Sending a requirement or decision to another design, and receiving it there. |
| `crosslink.rs` | 125 of 125 |  | read | shared 100% | A reference to a record in another design. |
| `seam.rs` | 28 of 482 | `checks` | read | shared 100% | Where two linked designs disagree. Its report is left out; 28 lines are reached. |

**Server**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `upstream.rs` | 371 of 386 |  | named | `hub` 51% | How each design a hub names stands to it. |
| `mcp_http.rs` | 267 of 354 | `exchange` | read | shared 82% | Local. The client that asks another server about a design. Hosted, no tool reaches out to another server. 41 of its reached lines are a false link. |
| `service/far.rs` | 201 of 226 | `checks` | read | `checks` 100% | Carries a change's spread into another design. |
| `service/view.rs` | 126 of 1,177 | `callpath` | named | `checks` 100% | A hub's view and the `member` routing. The routing sits above the handlers, so most of the file is not seen by the measure. |

### `skills`

**Server**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `skills.rs` | 176 of 199 |  | named | `skills` 59% | The skill texts and the opening instructions, as data. |
| `skill_variants.rs` | 25 of 86 |  | read | `skills` 100% | Variants of a skill's text. |

### `tools`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `open_timing.rs` | 20 of 42 | `host` | read | `checks` 100% | How long each step of opening a design took. Opening is the "put a design together" function. |

**Server**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `tools/capture.rs` | 2,466 of 3,331 | `kinds`, `hub`, `graph` | named | `kinds` 79% | 15 kept handlers and 32 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `service.rs` | 1,343 of 2,401 | `callpath`, `host` | read | `checks` 34% | The server's centre. What is below a handler is mostly shared helpers for arguments and replies; the write gate goes to `callpath`. |
| `tools/query.rs` | 1,229 of 1,892 | `graph`, `kinds`, `schema`, `search` | named | `graph` 57% | 12 kept handlers and 3 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `tools/coherence.rs` | 1,142 of 1,638 | `checks` | named | `checks` 98% | 7 kept handlers and 28 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `tools/temporal_tools.rs` | 935 of 1,068 | `kinds`, `checks` | named | `kinds` 99% | 6 kept handlers and 8 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `tools/built.rs` | 692 of 780 | `kinds`, `hub`, `checks` | named | `kinds` 55% | 7 kept handlers and 5 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `tools/exchange.rs` | 317 of 1,088 | `exchange`, `kinds` | named | `exchange` 72% | 4 kept handlers and 16 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `tools/assure.rs` | 276 of 544 | `kinds`, `checks` | named | `kinds` 94% | 3 kept handlers and 15 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `tools/ask.rs` | 262 of 388 | `checks`, `kinds` | named | `checks` 51% | 4 kept handlers and 2 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `tools/operate_tools.rs` | 217 of 500 | `kinds` | named | `kinds` 100% | 2 kept handlers and 17 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `bulk_edges.rs` | 200 of 200 | `kinds` | read | `kinds` 84% | The table through which `draw_edges` runs each typed link tool's own body. |
| `tools/skills_tools.rs` | 191 of 376 | `skills`, `graph` | named | `skills` 85% | 3 kept handlers and 4 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `lessons.rs` | 167 of 167 | `skills` | decided | shared 77% | The lessons a design holds for a tool or a skill. Decided on 2026-12-03: delivered beside a skill's text in `get_skill`, and beside one tool's description when `describe_schema` is asked about that tool; not added to the tool list. It cannot live in `skills`, which may use nothing, because it reads the design. |
| `describe_tool.rs` | 151 of 219 |  | read | `schema` 100% | A tool described in full. |
| `find_relations.rs` | 121 of 129 |  | measured | `tools` 100% | The link types ranked beside the tools by `find_tools`. |
| `nulls.rs` | 109 of 141 | `kinds` | read | `kinds` 100% | A null in an argument unsets the value, at every constructor. |
| `settles.rs` | 105 of 177 | `kinds` | read | shared 67% | Which calls settle intent, declared once and published on the tool. |
| `field_terms.rs` | 92 of 92 |  | read | `tools` 65% | A field's own words for the record types, in the index of `find_tools`. |
| `schema_budget.rs` | 77 of 96 | `schema` | read | `schema` 100% | Holds the reply of `describe_schema` to a size. |
| `writers.rs` | 71 of 71 |  | read | `graph` 76% | Which tool writes which record type, read from one map. |
| `tools/claims_tools.rs` | 51 of 161 | `kinds` | named | `kinds` 100% | 3 kept handlers and 2 of tools left out. The handler stays in `tools`; the rules inside it go to the module that does the work. |
| `drawn_edges.rs` | 44 of 82 |  | read | `kinds` 100% | Names each link a constructor drew, in its reply. |
| `dto.rs` | 19 of 19 |  | read | shared 100% | The shapes a record and a link take in a reply. |
| `include_edges.rs` | 17 of 111 |  | read | `graph` 100% | The option of `get_node` that asks for a record's links. |
| `revise_route.rs` | 14 of 107 |  | read | shared 100% | Tells a caller which tool changes an existing record. |

### `callpath`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `acting.rs` | 91 of 113 | `graph` | read | shared 97% | Which agent a write went through. Stage 4 works it out; the batch in `graph` writes it. |
| `attribution.rs` | 3 of 29 | `graph` | read | shared 100% | Who a write was for. Stage 7 credits the writer. 3 lines are reached. |

**Server**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `arguments.rs` | 701 of 782 |  | named | `kinds` 87% | Checks a call's arguments (stage 2). |
| `reply_budget.rs` | 683 of 701 |  | named | shared 75% | Holds a reply to its size limit (stage 10). |
| `write_sanitize.rs` | 64 of 133 |  | named | `exchange` 100% | Cleans hidden characters out of a write's text (stage 3). |
| `service/unit.rs` | 56 of 92 |  | named | shared 52% | One write batch for each call (stages 5 and 7). |
| `receipt.rs` | 37 of 186 |  | named | shared 100% | A write's reply cut to a receipt (stage 8). |
| `cues.rs` | 17 of 419 |  | named | shared 100% | Hints (stage 9). 17 of 419 lines are below a handler. |
| `caller.rs` | 6 of 194 |  | named | shared 100% | Who is calling (stage 4). 6 of 194 lines are below a handler. |

### `host`

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `discover.rs` | 87 of 87 | `hub` | named | `checks` 100% | Says what design lives at a path. Interface 8 gives finding a design to `host`. Reached only because `propagate_from` opens another design. |

**Server**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `registry_http.rs` | 285 of 671 |  | named | `checks` 98% | Chooses the design for each session over HTTP (interface 8). Reached only because `propagate_from` opens another design. |
| `registry.rs` | 58 of 144 |  | named | `checks` 95% | Maps a design's id to where it is kept (interface 8). |
| `one_shot.rs` | 19 of 338 |  | read | shared 100% | Reached only through a false link. Running one tool from the shell. It sits above the handlers, so the measure cannot see it. |
| `opening.rs` | 15 of 18 |  | read | `checks` 100% | Whether an open may create a store. |
| `drain.rs` | 13 of 375 |  | read | `checks` 100% | A server told to stop finishes its calls first. |

### The reasoning family: not carried, to start, but for 405 lines

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `inference.rs` | 4,876 of 5,646 | `kinds` | decided | shared 87% | A stated step from premises to a conclusion, and how a record reads because of it. The second largest file the kept tools reach. Decided on 2026-12-03: 167 of the reached lines are carried (the guards on a link, the small questions about a step, and "does this record take part in a line of reasoning"); the evaluator is not carried, to start. |
| `search_map.rs` | 946 of 1,131 |  | decided | `kinds` 98% | The map of a proof search. Reached through `record_finding`. Decided on 2026-12-03: not carried, to start. |
| `hypothesis.rs` | 792 of 792 |  | decided | shared 58% | A statistical test read from its kept record. `add_verification` reaches nine tenths of it; 18 other tools reach more than half when they read a record. Decided on 2026-12-03: not carried, to start. `add_verification` loses the one argument that feeds it. |
| `inference/ruling.rs` | 419 of 419 |  | decided | shared 85% | A ruling on a step. Decided on 2026-12-03: not carried, to start. |
| `reason_to_exist.rs` | 380 of 380 |  | decided | shared 65% | Reasoning attached to the structure it justifies. Decided on 2026-12-03: not carried, to start. |
| `reasoning.rs` | 354 of 1,230 |  | decided | `checks` 80% | A line of reasoning read back. Its own tool is left out; what is reached is reached through reports. Decided on 2026-12-03: not carried, to start. |
| `failed_route.rs` | 270 of 334 | `kinds` | decided | shared 53% | A route that was tried and fails, kept as a record. Decided on 2026-12-03: 79 of the reached lines are carried, with the guards on a link; the rest is not carried, to start. |
| `kept_record.rs` | 225 of 225 | `kinds` | decided | shared 96% | A computed fact counts only through its kept record. Decided on 2026-12-03: kept. 137 of the reached lines are carried, to the verification unit of `kinds`; the rest needs the evaluator and is not carried, to start. |
| `inference/memo.rs` | 180 of 210 | `kinds` | decided | shared 92% | Remembers a reading while one call lasts. Decided on 2026-12-03: 22 of the reached lines are carried, with the question "does this record take part in a line of reasoning"; the rest is not carried, to start. |
| `equivalence.rs` | 158 of 158 |  | decided | shared 85% | Two statements proven equivalent, and the check for a circular line. Decided on 2026-12-03: not carried, to start. |
| `far.rs` | 113 of 124 |  | decided | `checks` 71% | A premise held in another design. Decided on 2026-12-03: not carried, to start. Carried since 2026-12-25. |

### Not carried, to start

Rows marked "decided" are left out by a choice the owner has made: no signed tokens to start, one reply shape,
no notice of removal yet, no composed check, no export file kept current after writes, and with it no report
that compares the design with a saved copy and no reading of a file that names a folder's design. Rows marked
"proposed" serve a way of starting that is not among the three the module list proposes, where reflow2 has
more than a dozen.

**Library**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `unexported.rs` | 454 of 477 |  | decided | `checks` 100% | Local. What the store holds that the saved copy does not, grouped by who wrote it. Decided on 2026-12-03: not carried, to start. |
| `compare.rs` | 241 of 585 |  | decided | `checks` 100% | Local. Comparing two designs is left out. What is reached is the comparison that says what the store holds that the saved copy does not. Decided on 2026-12-03: not carried, to start. |

**Server**

| File | Reached, of lines in functions | Parts also go to | Basis | The measure | What it is |
|---|---:|---|---|---|---|
| `sync_debt.rs` | 356 of 426 |  | decided | shared 86% | Local. Whether the shared saved copy moved since this session last looked. Decided on 2026-12-03: not carried, to start. |
| `shared.rs` | 347 of 413 |  | decided | `kinds` 96% | Reached only through a false link. One server per design shared by every session on a machine. Carried after all, decided on 2026-12-05 ([detailed design 13](detailed-design/13-host.md), choice R7): the holder in `host`, on a socket only the person's account can open. |
| `call_export.rs` | 239 of 334 |  | decided | `checks` 100% | Local. A writing call from the shell keeps the export file current. Interface 11: not to start. |
| `deprecation.rs` | 224 of 821 |  | decided | shared 60% | The notice of removal. Not built until there is something to remove. |
| `export_standing.rs` | 190 of 193 |  | decided | `checks` 100% | Local. The finding that a design was never exported. Interface 11 leaves it out with the export file kept current. |
| `proxy.rs` | 110 of 569 |  | decided | `kinds` 91% | Reached only through a false link. Passing calls on to another server. Carried after all, decided on 2026-12-05 (detailed design 13, choice R7): a session's input and output passed to the holder, in `host`. |
| `read_only_client.rs` | 91 of 300 |  | proposed | `kinds` 100% | Reached only through a false link. A client that may only read. flo2-core proposes no such way of starting. |
| `client_setup.rs` | 68 of 295 | `hub` | proposed | `hub` 100% | The setup command. One small function, the address a design is served at, is used by the hub's code. |
| `profile.rs` | 46 of 122 |  | decided | `kinds` 93% | Reached only through a false link. Reply shapes per client. flo2-core has one reply shape. |
| `pointer.rs` | 38 of 219 |  | decided | `checks` 100% | Local. The file in a code folder that names its design. Decided on 2026-12-03: flo2-core does not read one, to start. |
| `bearer.rs` | 12 of 1,052 |  | decided | `checks` 100% | Reached only through a false link. Signed-token checking. None to start: the gateway is trusted. |
| `client_measure.rs` | 12 of 578 |  | proposed | `checks` 100% | The remote client measuring files on this machine. flo2-core proposes no such way of starting. |
| `auto_export.rs` | 7 of 182 |  | decided | shared 57% | Local. Keeps an export file current after writes. Interface 11: not to start. 7 lines are reached. |
| `latent.rs` | 4 of 327 |  | proposed | `checks` 100% | The server for a folder that has no design. flo2-core proposes no such way of starting. |
| `content_policy.rs` | 3 of 75 |  | decided | `kinds` 100% | Reached only through a false link. Part of reply shapes per client. flo2-core has one reply shape. |
| `service/composed.rs` | 3 of 515 |  | decided | shared 100% | The composed check across designs, left out on the owner's word. |

## 5. Files no kept tool reaches

The reach document lists them all, and says of each whether it stays behind, is in doubt or is outside the tools.
For the library files there is nothing to add here: none has a module. The server files are different, because
the steps around a call and the ways of starting are above every handler, so "not reached" says nothing about
them. From reading:

| Server file | Lines in functions | Would go to | What it is |
|---|---:|---|---|
| `main.rs` | 1,988 | `host` | Starts the program in each of its ways of running. |
| `service/tracked.rs` | 438 | `hub`, `callpath` and `host` | Reads the designs a design pins from their export files, on a person's own machine. Not carried, to start; carried on the owner's word of 2026-12-22 (build 8, step 12): where a call is aimed and the merged reply in `hub`, the stages in `callpath`, the files in `host`. |
| `degraded.rs` | 255 | `host` | The server that starts when a design cannot be opened. |
| `file_handles.rs` | 219 | `host` | Raises the open-file limit for a server holding many designs. |
| `usage.rs` | 217 | not carried, to start | The usage record (stage 11). Decided on 2026-12-03: left out, to start. The memory of hints already offered, which reflow2 reads from this file's tail, is a table in the running program (interface 7, section 8). |
| `host_gate.rs` | 145 | `host` | The list of host names the HTTP door answers to. |
| `checkpoint.rs` | 139 | `host` | Copies every design a server holds without stopping it. |
| `said_once.rs` | 139 | not carried, to start | A reasoning read-back says each reason once. The read-back is not carried, to start (section 3.1). |
| `readiness.rs` | 81 | `host` | The two addresses that say whether the server is ready. |
| `request_size.rs` | 73 | `host` | The largest request the HTTP door takes. |
| `handshake.rs` | 59 | `host` | Who connected and what was agreed, written to disk. |
| `verbs.rs` | 59 | `host` | Running one tool from the shell, split into read and write. |
| `tools/ingest_tools.rs` | 56 | not carried, to start | Handlers of tools that are left out. |
| `enum_schema.rs` | 45 | `tools` | A tool's published arguments name their legal values. |
| `tool_listing.rs` | 16 | `tools` | Where the tool list is built. |
| `runtime.rs` | 6 | `host` | The async runtime. |

The 23 library files with function lines that no kept tool reaches hold 6,602 lines. The largest are
`merge.rs` (1,144), `ingest.rs` (1,001), `touch.rs` (488), `derived.rs` (402), `readiness.rs` (380), `compose.rs` (330).

## 6. What this settles, and what it does not

It settles nothing by itself: it is a proposal. What it gives:

- each module's interface document can now name the reflow2 files it draws on, and which of them split;
- the order of bringing code over can be planned by module, with the sizes of section 2;
- the reasoning family's size was known before [the list of reasoning rules](reasoning-rules.md) was made.

Settled since, by the owner on 2026-12-03:

- **Where the two helpers go** (section 3.3): calendar arithmetic in `schema`, the cleaning of text in `graph`.
- **The reports about a saved copy, and reading a file that names a folder's design** (section 3.5): not carried,
  to start.
- **The reasoning family** (section 3.1): the evaluator is a unit of `checks` since 2026-12-24, and 405 lines of
  guards and small rules went to `kinds` before it.
- **A design's lessons** (section 3.7): carried with `get_skill` and with `describe_schema` asked about one tool.

Not settled:

- **Every row marked "read".** Each is one reader's judgment and is checked again when that module's code is
  brought over against its tests.
- **Types and constants**, which the measure does not follow.
