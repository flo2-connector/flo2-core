# Detailed design 14: `reconcile`

**Status: agreed by the owner on 2026-12-14.** He decided that day that the module exists and which three tools it
holds, agreed its entry in the module list in six pieces, and took every recommendation of section 4 ("go with
your recommendations", for the last three). One choice comes back to him once it can be shown (section 10). It is
the fourteenth detailed design ([the order](README.md)), added after step 5 was closed with the thirteenth. It says
how `reconcile` keeps [interface 17 (the design compared with what the outside reports)](../interfaces/17-the-design-compared-with-what-the-outside-reports.md),
on top of `graph` as its detailed design ([3](03-graph.md)) was agreed. The crate holds the module's read ask and
no comparison yet (section 3, "As built").

It is built on interface 17; on interfaces [3 (read view and write batch)](../interfaces/03-read-view-and-write-batch.md),
[7 (a tool)](../interfaces/07-a-tool.md) and [13 (what a kind offers)](../interfaces/13-what-a-kind-offers.md); on the
`reconcile` entry of the [module list](../modules.md); on detailed designs [3 (`graph`)](03-graph.md),
[6 (`kinds`)](06-kinds.md), [7 (`checks`)](07-checks.md) and [11 (`tools`)](11-tools.md); and on reflow2 0.105.0's
source, read for this document: `drift.rs`, `verify.rs` (the comparison of a test run, at its end) and
`coverage.rs` in the library, and the handlers of the three tools in `reflow2-mcp/src/tools/built.rs` and
`assure.rs`. Nothing of reflow2 was run for it.

## 1. What `reconcile` is for

The three comparisons of one design with what the caller reports from outside it, for `reconcile_artifacts`,
`reconcile_verification` and `coverage_report`. It provides interface 17. It uses `graph`, and of `graph` only
four read asks of interface 3.

## 2. Its parts

One crate, `reconcile`.

| Part | Holds | Drawn from |
|---|---|---|
| `lib.rs` | the read ask: a trait with the four reads of interface 17, section 3, answered by everything that answers `graph`'s read ask (choice E1) | new |
| `files.rs` | the comparison of the registered files: how one observation is judged, the direction when what a file implements was assessed, the order, what was not observed | `drift.rs`: `reconcile_artifacts`, `DriftKind`, `DriftDirection`, `severity_rank` |
| `run.rs` | the comparison of a test run: test files turned into checks, how one outcome is judged, the order, which earlier drift events the run answers | `verify.rs`: `reconcile_verification`, `resolve_observed_files`, `agrees`, `outcome_rank` |
| `paths.rs` | what the design claims of a list of paths: one form for a path, what a claim covers, the roll-up to regions | `coverage.rs`, whole |
| `record.rs` | the list of what is to be recorded, and its four items | the write halves of `drift.rs` and `verify.rs`, as data |
| `ids.rs` | a drift event's id for a file and for a check, made with the hash `graph` hands on (choice E5) | `drift_event_id`, `verification_event_id` |
| `says.rs` | the answers it is handed (withdrawn; the one form of a checksum; whether two agree) as one small trait | new; in reflow2 these are calls into the type that owns the design |

Only `lib.rs` exists so far. The public types the other parts bring, as proposals: what was observed
(`ObservedFile`, `ObservedOutcome`, `ObservedTestFile`, `ObservedPath`); the three answers (`FilesCompared`,
`RunCompared`, `PathsCompared`); a divergence of each kind; `ToRecord` and its four items; `WhatTheKindsSay`; and
the module's failure.

What arrives in other crates with the comparisons:

| Crate | What | Why |
|---|---|---|
| `kinds`, artifact and checksums unit | a function that writes a drift event once and draws its link; a function that marks a file confirmed on a date | interface 13 already lists "record a drift event" for this unit, and the unit already resolves a file's drift events |
| `kinds`, verification unit | a function that stamps a check as compared with a run; a function that marks a drift event resolved | a check's fields are that unit's |
| `tools` | `on_reconcile.rs`, three handlers; a row for `reconcile_verification` in the table of which tool writes which record type | handlers are grouped by the module that does their work (detailed design 11) |

```mermaid
flowchart TB
  handler["tools: a handler of on_reconcile"]
  subgraph rec["reconcile"]
    files["files: the registered files"]
    run["run: a test run"]
    paths["paths: a list of paths"]
    torecord["record: what is to be recorded"]
  end
  reads["the read ask: four reads"]
  says["what the kinds say"]
  kinds["kinds: writes each item through the batch"]
  handler --> files
  handler --> run
  handler --> paths
  files --> reads
  run --> reads
  paths --> reads
  files --> says
  files --> torecord
  run --> torecord
  torecord --> handler
  handler --> kinds
```

## 3. How each ask is carried out

### Compare the registered files

Each observation is judged in the order of interface 17, section 5: no such file registered; absent and withdrawn;
absent; checksums agree; they differ on a file that says its content changes; they differ; a checksum is missing.
Where what the file was seen to implement was assessed, a second divergence gives the direction (understated,
overstated). For a complete sweep every Artifact is read once and those not observed are named. The divergences
are put in reflow2's order, the records a change's spread starts from are collected, and the list of what is to be
recorded is made: a drift event for each divergence that records, and a date for each file that matched, when the
caller gave a time.

### Compare a test run

Test files are turned into checks first, and only when test files were given (choice E10): a file covers a check
whose `location` it is, or a check that a registered file at that location implements; a check covered by several
files takes the worst outcome. Then each outcome is judged against the check's recorded status. For a complete run
every Verification is read once and those not reached are named. The unresolved drift events of the type
`status_mismatch` are read, and each one about a check this run reached, whose divergence the run no longer shows,
is to be marked resolved, whether or not recording was asked (choice E7). When recording was asked, every check the
run reached is to be stamped and every divergence gets a drift event.

### Say what the design claims of a list of paths

One read of every Artifact, for its `location` and `granularity`; one pass over the paths; the roll-up of the
unclaimed paths to regions, largest first, each with at most three examples. Nothing is to be recorded.

### What the handler does around each

It refuses `reconcile_artifacts` with no observation before the module is asked (choice E6). It makes "what the
kinds say" from the decision kind and the artifact unit. It asks for the comparison with the view it holds. It has
`kinds` write each item of what is to be recorded, through the batch. It adds `reconcile_artifacts`' `measurement`
block, and holds that one reply to its size (choice E12).

### As built

Build 5 step 12 states the module: the crate, with the read ask and a test in which a stand-in of two lists answers
the four reads with no store opened. No comparison is built. `reconcile_artifacts` arrives in step 10,
`reconcile_verification` in step 13 and `coverage_report` in step 14.

## 4. Choices

| # | Choice | Ways it could go | Taken | Why |
|---|---|---|---|---|
| E1 | What `reconcile` reads through | `graph`'s view itself, as `checks` does; `graph`'s read ask, so that anything answering it will do; a trait of its own with only its four reads | **A trait of its own. Decided by the owner on 2026-12-14** | the compiler holds the module to the four reads, a test's stand-in is four functions, and everything that answers `graph`'s read ask answers it with no change to `graph` |
| E2 | Who writes what a comparison finds | `reconcile` writes through the batch; it calls `kinds`' functions with the batch; it returns a list and the handler has `kinds` write it | **Returns a list. Decided on 2026-12-14** | this is how the writes of `checks`' tools are made as built. The reply does not depend on the writes: every id and list in it is known before anything is written. A batch cannot be stood in for |
| E3 | How "withdrawn" and the checksum comparison reach it | calls into `kinds` (then `views` too); handed in as answers; worked out from links | **Handed in. Decided on 2026-12-14** | "withdrawn" is answered from a derived result through `graph`'s own view, which a stand-in is not. Working it out here would put a decision's rule outside `kinds` (rule 3 of the module list) |
| E4 | The shape of a divergence | the finding of `checks`; reflow2's three shapes | **reflow2's three shapes. Decided on 2026-12-14** | the replies carry them, and none has a finding's id, source, scope or depth |
| E5 | Where the hash for a drift event's id comes from | a fourth copy here; one copy lower down that all hand on; the handler works the id out | **One copy, in `schema`, handed on by `graph`. Decided on 2026-12-14** | `checks` and `kinds` each held a copy; `host` keeps its own, because it may use neither. Ids must equal reflow2's (interface 17, rule 6) |
| E6 | `reconcile_artifacts` with no observation | carry reflow2's measuring for a person's own machine; refuse with reflow2's words for a server that holds no folder; answer with an empty comparison | **Refuse, in the handler. Decided on 2026-12-14** | nothing is measured, to start (detailed design 6, choice K6). An empty comparison would read like one that found nothing |
| E7 | `reconcile_verification` marks earlier drift events resolved when recording was not asked | keep; resolve only when asked | **Keep. Decided on 2026-12-14** | reflow2 means it, and a kept tool keeps its behaviour (interface 10, section 2). It is why the tool is always a writing one |
| E8 | A call that only looks still takes the design's one batch | keep both `reconcile_` tools as writing tools, as reflow2 marks them; serve a look on a read view | **Keep, and measure before changing. Decided on 2026-12-14** | reflow2 marks both as writing and refuses both on a design served for reading only. A look that waited for no batch would be a change of behaviour |
| E9 | Finding the earlier drift events a run answers | read every DriftEvent, as reflow2; ask for the DriftEvents whose `drift_type` is `status_mismatch` by the indexed property | **As reflow2, to start. Decided on 2026-12-14** | the indexed read gives the same events with fewer reads, and it is a fifth read: it would be added to the read ask of E1 on the owner's word, once a measurement asks |
| E10 | Turning test files into checks when no test file was given | read every check and its links anyway, as reflow2; skip it | **Skip it. Decided on 2026-12-14** | the reply is the same; a read not made |
| E11 | A check named both by its id and by a test file is compared twice | keep; merge the two lists first, the worse outcome winning | **Keep, to start. Decided on 2026-12-14**; decided again with reflow2's reply in front of the owner | reflow2 joins the lists without merging. It looks unintended; changing it is a named difference |
| E12 | The size of the replies | cut only `reconcile_artifacts`, as reflow2; cut all three | **As reflow2. Decided on 2026-12-14** | `coverage_report` names every excluded path, so its reply grows with the sweep; a limit for it is one of the speed limits not yet set |

## 5. Failures

As interface 17, section 8.

| Failure | Comes from | The caller is told |
|---|---|---|
| Stopped | the view's stop signal, raised while a stream was read | the comparison ended; nothing is to be recorded, and there is no part answer |
| Storage failed | any read | the store's message, unchanged |
| An answer of the kinds failed | asking whether a record is withdrawn | that failure, unchanged |
| Bad arguments | the check of arguments, before the handler | which argument, as for every tool |
| Nothing to reconcile | the handler: `reconcile_artifacts` with no observation | reflow2's words for a server that does not hold the project's files |
| Refused by a kind's rule | `kinds`, writing an item | the kind's refusal; the batch is discarded |
| Served for reading only | the steps around a call, for either `reconcile_` tool | refused as every writing tool is |

## 6. Threads, memory and disk

- **Threads:** none of its own. A comparison runs on the caller's thread.
- **Memory:** the evidence and the answer of one call; for a list of paths, the regions. Nothing between calls.
- **Disk:** none. `reconcile` opens no file.
- **Reads:** three reads of every record of one type (Artifact, Verification, DriftEvent); the rest by id or by a
  record's links of one type.
- **Set by measurement:** how many reads each comparison is held to at 1,000 and at 10,000 records; the time of
  `coverage_report` for a sweep of a size to be chosen.

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| `drift.rs`: `reconcile_artifacts` and what it calls | the comparison of the files; its writes become items of the list |
| `drift.rs`: `write_drift_event`, `stamp_confirmed` | functions of the artifact unit of `kinds` (E2) |
| `drift.rs`: `drift_summary`, the counting twin `loop_status` reads | not carried: it serves the block of `loop_status` that reports measured files, which is not carried |
| `verify.rs`, its last part: `reconcile_verification`, `resolve_observed_files` | the comparison of a run; its writes become items of the list |
| `verify.rs`: `stamp_reconciled`, and the writes of a drift event and of `resolved` | functions of the verification unit of `kinds` (E2) |
| `coverage.rs`, whole | the comparison of a list of paths. No kept tool reached this file before |
| `nodes::fnv1a`, the hash an id is made with | held once in `schema` and handed on by `graph` (E5) |
| `measure.rs`, and the measuring branch of the handler | not carried, to start (E6) |
| the script that turns a test runner's output into the list by file | outside flo2-core: it runs on the caller's side |
| the handlers' holding of the write side for the whole call | the comparison reads a view (rule 5 of the module list) |

## 8. Tests

- **The checks of interface 17, section 11.** The first list runs on `reconcile` alone, with the stand-ins of its
  section 7: no store, no other module's code, no file. The second runs joined, in `tools`, on the in-memory store.
- **Its own.** Each choice of section 4 that names a difference from reflow2 has a test that shows the difference
  and nothing more.
- **The comparison with reflow2**, as the other tools have it: designs made for the purpose, exported by reflow2
  0.105.0, with reflow2's replies captured; and a count-only comparison on real exported designs, for which the
  evidence is made up from the design itself (each registered file observed as present with its recorded checksum,
  then with another), since no real sweep or test run comes with an export.
- **Built so far:** the stand-in of two lists answers the four reads, and a reader of `graph` is handed on as it
  is (checked by the compiler).

## 9. Changes this asks of interface documents

Made with this document, on the owner's decisions of 2026-12-14:

1. **Interface 3, section 1:** a row for `reconcile` among the modules that use a read view (read only).
2. **Interface 6:** `reconcile_artifacts` leaves the tools of `checks`, with its ask and its row.
3. **Interface 13, section 2:** "record a drift event" is asked by a handler for `reconcile`, not by `checks`, and
   three asks join it: mark a file confirmed, stamp a check as compared, mark a drift event resolved.
4. **Interface 10:** the count of kept tools, and the reason given where a sentence is left out because one of
   the eight returning tools was not kept.
5. **Detailed design 7:** the parts table, the section on the writes, and the row of what comes from `drift.rs`.
6. **Detailed design 11:** the handler groups and the split of the tool count.

## 10. Left for the owner

Every choice of section 4 is decided. Two come back to the owner later:

- **E11**, once `reconcile_verification` is built and reflow2's reply to a check named twice can be shown.
- **E9**, if a measurement asks for the indexed read: it would be a fifth read of the read ask.
