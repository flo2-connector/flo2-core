# Detailed design 14: `reconcile`

**Status: agreed by the owner on 2026-12-14.** He decided that day that the module exists and which three tools it
holds, agreed its entry in the module list in six pieces, and took every recommendation of section 4 ("go with
your recommendations", for the last three). One choice comes back to him once it can be shown (section 10). It is
the fourteenth detailed design ([the order](README.md)), added after step 5 was closed with the thirteenth. It says
how `reconcile` keeps [interface 17 (the design compared with what the outside reports)](../interfaces/17-the-design-compared-with-what-the-outside-reports.md),
on top of `graph` as its detailed design ([3](03-graph.md)) was agreed. The crate holds the module's read ask and
the three comparisons: of the registered files, of a test run and of a list of paths (section 3, "As built").

**Built:** `reconcile` holds code, since build 5 of 8.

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

`lib.rs`, `files.rs`, `record.rs`, `ids.rs` and `says.rs` exist since build 5 step 10 and `run.rs` since step 13;
`paths.rs` does not yet. The public types, as built: for the registered files, what was observed and asked
(`ObservedFile`, `FilesAsked`) and the answer and a divergence (`FilesCompared`, `FileDivergence`, `FileKind`,
`Direction`); for a test run, what was reported and asked (`ObservedOutcome`, `ObservedTestFile`, `RunAsked`) and
the answer and a divergence (`RunCompared`, `RunDivergence`); what is to be recorded (`ToRecord`: a drift event
to write, `EventToWrite`, with what it depends on, `DependsOn`; a file to mark confirmed; a check to stamp; a drift
event to mark resolved); `WhatTheKindsSay`; the names of the types read (`Types`, choice E13); and the module's
failure (`Failed`). The last part brings, as proposals: `ObservedPath` and `PathsCompared`.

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
the four reads with no store opened.

Build 5 step 10 (2026-12-15) builds the comparison of the registered files and serves `reconcile_artifacts`:

- **`reconcile`**: `compare_files` judges each observation in interface 17's order with reflow2's words, and
  returns reflow2's fields and the list of what is to be recorded. A drift event's id is made in `ids.rs` with the
  hash `graph` hands on. The stand-ins of interface 17, section 7 are one file of the crate's tests
  (`stand_in.rs`): two lists that count each ask and can stop or fail on the n-th read, and three small functions
  for what the kinds say.
- **`kinds`**, the artifact unit's `drift.rs`: `record_drift_event` writes an event once and draws its link;
  `mark_confirmed` changes a file's `last_confirmed_at` and nothing else. A drift event already there is left as it
  is, resolved or not, and a file already marked with that time is not written again, so a recording pass made twice
  writes nothing of the design the second time (since 2026-12-18 a complete second pass commits only the run's mark,
  with an empty list, and one that is not complete commits nothing: detailed design 11, "Whether a carrier is
  overdue"). (A file marked confirmed is not marked as having answered, and a check stamped as compared with a run
  that passed or failed it is: interface 13, section 2, "Marked as having answered", added 2026-12-17.) The two
  checksum functions and reflow2's words for a server that holds no folder are made public for the handler.
- **`tools`**, `on_reconcile.rs`: the handler refuses no observation before any read, makes "what the kinds say"
  from the decision kind and the artifact unit, hands in the two type names, and has `kinds` write each item. The
  comparison reads through the batch the call path opened, which holds no write yet: it reads the commit the batch
  began from, and its reads are counted and stopped as the batch's are. "Withdrawn" is read from the derived result
  on the view the batch began from.
- **reflow2's words put back**: two sentences that point to `reconcile_artifacts` were left out until it was
  served (the finding on an agent's instruction file, and `loop_status`' line on the claims never checked), and
  `link_artifact`'s loop hint is given now that both tools it names are served.
- **Compared with reflow2 0.105.0**: 18 calls of `reconcile_artifacts`, 7 refusals and 19 reads back of what was
  written, on five designs made for the purpose, answer field for field as reflow2 answered. The one named
  difference (choice E6) does not show there: reflow2 held those designs in memory and held no folder either.
- **Reads**: one record and one read of its links for each observation, and one read of every registered file for a
  complete sweep only; the same at 1,000 and at 10,000 records (interface 17, section 10).

Build 5 step 13 (2026-12-15) builds the comparison of a test run and serves `reconcile_verification`:

- **`reconcile`**: `compare_run` turns test files into the checks they cover (only when test files were given,
  choice E10), judges each outcome against the check's recorded status in the order given, the outcomes named by
  id first, and returns reflow2's fields and the list of what is to be recorded: a stamp for every check reached,
  the earlier drift events this run answers, and a drift event for each divergence. It asks nothing of the kinds.
  `Types` carries five more names, and a drift event says whether it depends on a file or on a check.
- **`kinds`**, the verification unit's `reconciled.rs`: `stamp_compared` writes the outcome always, the time when
  one was given, and a failed run's time apart, and leaves the check's status alone; `mark_drift_resolved` sets an
  event's `resolved` and nothing else. Neither writes what is already so. The artifact unit's
  `record_drift_event` draws the link to a check as it does to a file.
- **`tools`**, `on_reconcile.rs`: the handler refuses nothing of its own: a run of nothing is answered, as reflow2
  answers it. The reply is not cut to size (choice E12).
- **reflow2's words put back**: the advice to run `reconcile_verification` again, on the finding for a divergence
  nobody has answered, and `loop_status`' pointer to it on the line that no real result ever came back.
- **Compared with reflow2 0.105.0**: 29 calls of `reconcile_verification`, 7 refusals and 23 reads back of what
  was written, on five designs made for the purpose, answer field for field as reflow2 answered. The three
  behaviours kept from reflow2 are among them: a look that resolves an earlier drift event, a check named by its
  id and by its test file compared twice, and a resolved event left resolved when its divergence is seen again.
- **Reads**: set as built (interface 17, section 10). One read fewer than reflow2 where a run reached no check:
  the drift events are not read then (interface 17, section 9).
- **The replay helpers** of the two comparison tests are one file (`tools/tests/shared/replay.rs`).

Build 5 step 14 (2026-12-15) builds the comparison of a list of paths and serves `coverage_report`, the third of
the module's three tools:

- **`reconcile`**, `paths.rs`: `compare_paths` reads every registered file once, for its `location` and
  `granularity`, judges each path as interface 17, section 5 says, and returns reflow2's fields. Nothing is to be
  recorded, so its answer carries no list. It asks nothing of the kinds: a withdrawn file's location still claims
  its paths, as in reflow2.
- **`tools`**, `on_reconcile.rs`: the handler is a reading one. It is handed a view, not a batch, refuses nothing
  of its own (an empty sweep is answered, as reflow2 answers it), and does not cut the reply to size (choice E12).
  It hands in the names of the types, as the other two do (choice E13).
- **reflow2's words put back**: the sentence of `graph_report`'s trajectory, on the band for what is built, that
  `coverage_report` names the files no Artifact points at.
- **Compared with reflow2 0.105.0**: 14 calls of `coverage_report`, 8 refusals and 1 read back, on two designs
  made for the purpose, answer field for field as reflow2 answered. No difference from reflow2 shows.
- **Reads**: set as built (interface 17, section 10): one, of every registered file.

## 4. Choices

| # | Choice | Ways it could go | Taken | Why |
|---|---|---|---|---|
| E1 | What `reconcile` reads through | `graph`'s view itself, as `checks` did until 2026-12-16; `graph`'s read ask, so that anything answering it will do; a trait of its own with only its four reads | **A trait of its own. Decided by the owner on 2026-12-14** | the compiler holds the module to the four reads, a test's stand-in is four functions, and everything that answers `graph`'s read ask answers it with no change to `graph` |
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
| E13 | How the names of the types it reads reach `reconcile` | `graph` hands on `schema`'s table of names, as it hands on the hash; `reconcile` is allowed `schema`; the handler hands the names in as plain data | **Handed in as plain data. Taken on 2026-12-15 by the agent, under the owner's deferral of open questions; it comes back to him if he would rather have another** | a repository test holds that a type's name in a module's source comes from `schema`'s table, and `reconcile` may use `graph` alone. Handing the names on through `graph` would put one product's words into `graph`, against the direction the owner chose on 2026-12-15 for the lower modules; `views` is already handed what withdraws a record the same way |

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
  evidence is made up from the design itself (for every registered file in turn its recorded checksum, another,
  gone, and not measured; for every check in turn each of the four outcomes; a sweep of every second registered
  location and three paths nothing claims), since no real sweep or test run comes with an export.
- **Built so far:** the stand-in of two lists answers the four reads, and a reader of `graph` is handed on as it
  is (checked by the compiler). For the registered files (build 5 step 10): the checks of interface 17, section 11
  that are about them, alone in `reconcile` (`src/files/tests.rs`, `tests/its_sources.rs`) and joined in `tools`
  (`tests/reflow2_reconcile_artifacts.rs`, with reflow2's replies in `tests/captured/reconcile_artifacts.json`);
  and the two writes in `kinds` (`artifact/drift.rs`). For a test run (step 13): the same, in
  `src/run/tests.rs`, `tools/tests/reflow2_reconcile_verification.rs` with
  `tests/captured/reconcile_verification.json`, and `kinds`' `verification/reconciled.rs`; and both tools are
  among the calls whose reads are measured on a design ten times larger (`host/tests/reads_do_not_grow.rs`). For
  a list of paths (step 14): `src/paths/tests.rs`, and `tools/tests/reflow2_coverage_report.rs` with
  `tests/captured/coverage_report.json`. The count-only comparison on real exported designs was made on
  2026-12-15 with `tools/compare-served.py`, through the program itself, on the 83 designs of flo2.io's backup of
  that day, nothing recorded: `reconcile_artifacts` asked two ways (the 61 designs holding registered files, 3,849
  in all, answered as reflow2 does, whole; the 22 holding none sent an empty list, which both refuse in the same
  words), `reconcile_verification` three ways (by check, as a complete run and by test file; 1,731 checks) and
  `coverage_report` two ways (a sweep, and the sweep dated with an exclusion): every reply equal to reflow2's.

### The files that changed since the version a design describes (2026-12-28)

`src/changed.rs` answers a fourth question, for flo2-core's own argument `source` of `reconcile_artifacts` ([interface
17](../interfaces/17-the-design-compared-with-what-the-outside-reports.md), section 3): which records stand behind each file
that changed, and which files no registered file covers.

- **It takes a list and opens nothing**, the owner's choice of 2026-12-27. So it serves whatever names its parts: a repository,
  a set of drawings, a supplier's document.
- **A path is covered as it is in a sweep** (`paths.rs`' `claims`), and the nearest registered file answers.
- **It reads every registered file once**, and the links of those that cover a file named. The four link types are handed in with
  the other names (`Types::behind`).
- **It records nothing.** The version is `kinds`' to keep ([detailed design 6](06-kinds.md), `common/described_source.rs`).

Tests: `src/changed/tests.rs`, on a stand-in of two lists.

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

One choice was taken without him, under his deferral of open questions (2026-12-14, said again 2026-12-15), and
is his to change: **E13**, how the names of the types reach `reconcile`.
