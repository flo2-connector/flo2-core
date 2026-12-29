# Interface 17: the design compared with what the outside reports

**Status: proposed on 2026-12-14. On that day the owner decided that the module exists and which three tools it
holds, and agreed its entry in the module list in six pieces (section 10 lists what each settled). What this
document says beyond those points is not agreed yet.** It is the interface document of the fourteenth module of
the [module list](../modules.md). It says what `reconcile` takes and what it returns, what it reads, and what it
leaves for others to write. The module's crate holds its read ask and, since 2026-12-15, the three comparisons:
of the registered files (build 5 step 10), of a test run (step 13) and of a list of paths (step 14).

**Built:** `reconcile` holds code, since build 5 of 8.

It is built on a reading of reflow2 0.105.0's source for this document (`drift.rs`, `verify.rs`
and `coverage.rs` in the library, and the three handlers in `tools/built.rs` and
`tools/assure.rs`), and on interfaces [3 (read view and write batch)](03-read-view-and-write-batch.md),
[6 (a check)](06-a-check.md), [7 (a tool)](07-a-tool.md) and
[13 (what a kind offers)](13-what-a-kind-offers.md).

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `reconcile` | three comparisons of one design with what the caller reports from outside it |
| Uses | `tools` | the handlers of the three tools ask for a comparison, and have `kinds` write what it says is to be recorded |

`reconcile` itself uses `graph`, and of `graph` only the reading of a view. It is handed, by the
handler, the two answers of `kinds` that a comparison needs. It does not use `kinds`, `views` or
`checks`.

```mermaid
flowchart TB
  caller["the caller: checksums, a test run's outcomes, a list of paths"]
  tools["tools: a handler"]
  ev["reconcile: one comparison"]
  view["a read view (interface 3)"]
  says["what the kinds say: is this record withdrawn; do these two checksums agree"]
  kinds["kinds: writes a drift event, stamps a file or a check"]
  caller -- "the evidence, as a tool's arguments" --> tools
  tools -- "compare this evidence with this design" --> ev
  ev -- "reads" --> view
  ev -- "asks" --> says
  ev -- "where they differ, and what is to be recorded" --> tools
  tools -- "record this, through the batch" --> kinds
  tools -- "the reply" --> caller
```


## 2. The things at this boundary

| Thing | What it is |
|---|---|
| **The evidence** | what the caller saw outside the design, handed in as the tool's arguments. Three kinds: what was seen of each registered file (is it there, its checksum, what it was seen to implement); what a test run reported for each check or each test file; the paths a sweep of the project saw. `reconcile` takes it as given: it measures nothing, and what is recorded from it is recorded as asserted |
| **A divergence** | one place where the evidence and the design differ. It has reflow2's fields for its tool, because the replies carry them. It is not a finding of `checks`: it has no `gap:` id, source, scope or suggested depth |
| **What is to be recorded** | a list, returned beside the reply's content. Each item is one of four: a drift event to write once; a file to mark as confirmed on a date; a check to stamp as compared with a run; a drift event to mark as resolved. `reconcile` writes none of them |
| **What the kinds say** | two answers a comparison needs and may not work out for itself, because the rule belongs to a kind: whether an accepted decision has withdrawn a record, and whether two checksums are the same content |

The three kinds of evidence are the argument `observed` of each tool. The four items are everything the two
writing tools write. "Withdrawn" is the decision kind's, and the comparison of checksums is the artifact unit's.

## 3. What crosses

### Asked of `reconcile` by a handler in `tools`

| Ask | Given | Answer |
|---|---|---|
| Compare the registered files | a read view; what the kinds say; the names of the types it reads; the observations, each: the file's id, whether it is there, its checksum if one was taken, what it was seen to implement if that was assessed; whether to say what to record; whether the list is a complete sweep; the time the caller gives, if any | the divergences, in order; how many matched; which files are to be marked confirmed, and which matched and cannot be because no time was given; the files not observed (only for a complete sweep); the records to start a change's spread from; and what is to be recorded |
| Compare a test run | a read view; the outcomes by check; the outcomes by test file; whether to say what to record; whether the run covered every check; the time the caller gives, if any | the divergences, in order; how many agreed; the ids no check has; the checks not observed (only for a complete run); the earlier drift events this run answers; the checks to be stamped; the files the design names no check for; the records to start a change's spread from; and what is to be recorded |
| Say what the design claims of a list of paths | a read view; the names of the types it reads; the paths, each with the caller's measure of its size; the paths left out on purpose; when the sweep was taken, if said | how many paths were considered, claimed and unclaimed, and their sizes; the unclaimed regions, largest first; each path left out, with the exclusion that left it out; the registered locations the sweep did not reach; the files registered as placeholders, and those registered as one unit on purpose. Nothing is to be recorded |
| Say what stands behind the files that changed (added 2026-12-28) | a read view; what the kinds say; the names of the types it reads; the files that changed since the version of its source the design describes, by the path or name the design registers them under | each file the design knows, with the registered files that cover it and what those stand behind; the files no registered file covers; the records to start a change's spread from |

Each answer has reflow2's field names, so the handler builds the reply from it without renaming. The fields are listed in section 5.

### Asked by `reconcile` of the read view it is handed

`reconcile` states these four asks as a trait of its own, and reads through that trait and nothing
else (agreed by the owner on 2026-12-14). Anything that answers `graph`'s read ask answers it: the
four are asks of interface 3, section 3, under the same names, with a link type always given. This is the whole list.

| Ask | Of which types | For |
|---|---|---|
| One record, by its type and id | Artifact; Verification | each observation of a file or a check; the file at the far end of an IMPLEMENTS link |
| The records of one type | Artifact; Verification; DriftEvent | a complete sweep or run; turning test files into checks; the claims of a list of paths; the earlier drift events a run answers |
| The links out of a record, of one type | REALIZES from a file; VERIFIES from a check; DEPENDS_ON from a drift event | where a divergence lands in the design; which check an earlier drift event is about |
| The same, for the files that changed | REALIZES, SPECIFIES, DOCUMENTS and IMPLEMENTS from a file | what a changed file stands behind |
| The links into a record, of one type | IMPLEMENTS into a check | which file is a check's test |

It asks for no batch, no commit number, no stamp, no derived result and no text search. A view
wrapped in a read counter or a stop signal is read the same way (interface 3, section 3).

### Asked by `reconcile` of what the kinds say

| Ask | Given | Answer |
|---|---|---|
| Is this record withdrawn | a record's id | whether an accepted decision has withdrawn it, as of the view the handler holds |
| The one form of a checksum | a checksum as sent or as stored | the form two checksums are compared in, and that a drift event's id is made from |
| Do these two checksums agree | two checksums in that form | yes or no; a shortened digest agrees with the whole one |

The handler makes this from `kinds`: the first from the decision kind, which reads it from the
derived result `views` keeps, the other two from the artifact unit's two functions. "Withdrawn" is asked only for a file
reported absent.

### Handed to `reconcile` with each ask: the names of the types it reads

`reconcile` may use `graph` alone, and the name of a record type or link type is held once, in `schema`'s table
(the rule a repository test holds for every module's source). So the handler, which may use `schema`, hands the
names in as plain data: for the registered files, the record type of a file and the link type to what it
implements. `views` is handed what withdraws a record the same way. Added 2026-12-15 with the first comparison
(detailed design 14, choice E13).

### Done by the handler, around the comparison

This is `tools`' side, written here so the whole of each tool can be read in one place.

| Step | What | Why |
|---|---|---|
| Before | `reconcile_artifacts` with no observation is refused, in reflow2's words for a server that does not hold the project's files; `reconcile` is not asked | nothing is measured here (decided on 2026-12-14) |
| After | each item of what is to be recorded is written by a function of the kind's unit, through the batch (interface 13) | as the writes of `checks`' tools are made today |
| After | `reconcile_artifacts` gets its `measurement` block, which here always says the observations were the caller's and nothing was measured | as reflow2's reply has it |
| After | `reconcile_artifacts`' reply is held to the size allowed, by `tools`' own cutting; the other two replies are not cut, as in reflow2 | the cutting is in `tools` |

## 4. The three tools

| Tool | Reads or writes | The evidence | Made of |
|---|---|---|---|
| `reconcile_artifacts` | writes only when asked to record | `observed`: one entry for each registered file looked at | the comparison of the registered files; then a drift event for each divergence that records, and a date on each file that matched |
| `reconcile_verification` | writes: it marks answered drift events resolved on every call, and records the rest only when asked | `observed`: one entry for each check the run reached; `observed_by_file`: the same run by test file | test files turned into checks; the comparison of the run; then the stamps, the drift events and the resolutions |
| `coverage_report` | reads | `observed`: the paths a sweep saw; `exclusions` | the comparison of the paths with the registered locations. It is about files, not about tests |

Names, arguments and behaviour are reflow2 0.105.0's, as for every kept tool (interface 10,
section 2). The arguments, read from the source:

| Tool | Arguments |
|---|---|
| `reconcile_artifacts` | `observed` (each: `artifact_id`, `present`, `checksum`, `realizes`), `budget_chars`, `record_events`, `exhaustive`, `detected_at`  |
| `reconcile_verification` | `observed` (each: `verification_id`, `outcome`), `observed_by_file` (each: `location`, `outcome`), `record_events`, `exhaustive`, `detected_at`  |
| `coverage_report` | `observed` (each: `path`, `mass`), `exclusions`, `swept_at`  |

## 5. What is read, what is returned, and what is to be recorded

### The registered files

Read: the Artifact of each observation, its `checksum` and `volatility`; its REALIZES links; every
Artifact for a complete sweep.

How one observation is judged, in this order:

| The observation | The divergence's kind | Is a drift event to be recorded |
|---|---|---|
| no Artifact has its id | `undocumented_addition` | yes, with no link |
| the file is absent, and the record is withdrawn | `expected_absence` | no |
| the file is absent | `missing_artifact` | yes |
| both checksums are there and agree | none; counted as unchanged | no; the file is to be marked confirmed |
| they differ, and the file says its content changes (`append_only`, `living`) | `expected_change` | no |
| they differ | `checksum_change` | yes |
| either checksum is missing | `no_baseline`, saying which | no |
| the file was seen to implement what the design does not record | also `understated` | yes, as an undocumented addition |
| the design records what the file was not seen to implement, alone or with the line above | also `overstated` | yes, as a mismatch with the specification |

Returned (reflow2's field names): `findings`, `unchanged`,
`confirmed`, `unconfirmed_undated`, `unobserved`, `propagation_seeds`, `recorded_events`.

To be recorded, only when asked:

| Item | What it holds |
|---|---|
| A drift event to write once | its id, `drift:` and 16 hex digits made from the kind, the file's id and, for a changed checksum, the checksum seen; its name, summary, drift type, severity, and the caller's time if given; and the file it depends on, unless no such file is registered |
| A file to mark confirmed | the file's id and the caller's time. With no time given there is no item, and the file is named in `unconfirmed_undated` |

### A test run

Read: the Verification of each observation, its `status`; its VERIFIES links when it disagrees;
every Verification for a complete run; every unresolved drift event of the type
`status_mismatch`, and its DEPENDS_ON links; and, only when test files were given, every
Verification's `location`, the IMPLEMENTS links into it, and the `location` of the Artifact at the
other end.

A test file covers a check when the check's `location` is that file, or a registered file at that
location has an IMPLEMENTS link to the check. A check covered by several files takes the worst
outcome: failed, then blocked, then skipped, then passed.

How one observation is judged:

| The observation | What it gives |
|---|---|
| no Verification has its id | the id, in `unknown_ids` |
| `passed` and the check is recorded `passing`; `failed` and `failing`; `skipped` and `skipped`; `blocked` and `blocked` | an agreement, counted |
| anything else | a divergence: what the design recorded, what the run reported, and what the check verifies |

Returned (reflow2's field names):
`findings`, `agreements`, `unknown_ids`, `rejected`, `unobserved`, `resolved_events`,
`recorded_events`, `propagation_seeds`, `stamped`, and `unmapped_locations` when test files were
given.

To be recorded:

| Item | When | What it holds |
|---|---|---|
| A drift event to mark resolved | on every call, asked to record or not | the id of each unresolved `status_mismatch` event about a check this run reached, where this run no longer shows that divergence |
| A check to stamp as compared | only when asked to record; every check the run reached, agreeing or not | the check's id, the outcome, and the caller's time if given. The verification unit writes the outcome always, the time when there is one, and the time of a failed run apart, where a later pass does not clear it. The check's `status` is not touched |
| A drift event to write once | only when asked to record; each divergence | its id, `drift:` and 16 hex digits made from the check's id, what was recorded and what was reported; its name, summary, the type `status_mismatch`, severity (high when recorded passing and reported failed), the caller's time if given; and the check it depends on |

### A list of paths

Read: every Artifact, its `location` and `granularity`, and nothing else.

Returned (reflow2's field names): `observed`, `claimed`,
`unclaimed`, `claimed_mass`, `unclaimed_mass`, `unclaimed_regions`, `excluded`,
`unobserved_locations`, `swept_at`, `pending_expansion`, `opaque_claims`.

To be recorded: nothing. The sweep is not kept.

### The files that changed since the version the design describes

Read: every Artifact, its `location`; for each that covers a file named, whether it is withdrawn, and its links of the four types
from a file to what it is about.

A registered file covers a path as it does in a list of paths, at the path itself or at a folder above it. Here the nearest one
answers: what a file says of itself comes before what is said of its folder.

Returned, for flo2-core's own argument `source` of `reconcile_artifacts` ([interface
10](10-the-tools-as-a-client-sees-them.md), section 11): `stands_behind` (each: `location`, `artifacts`, `records`), `unknown`,
`propagation_seeds`.

To be recorded: nothing here. The version a design describes is kept by the kinds ([interface 13](13-what-a-kind-offers.md)).

How a path is judged (reflow2's `coverage.rs`, as built in step 14):

1. A path, a registered location and an exclusion are each compared in one form: forward slashes, no leading
   `./`, no slash at the end. A registered file with no location, or an empty one, claims nothing.
2. A location claims a path when it is the path or a folder that holds it. `src/foo` does not claim
   `src/foobar`. An exclusion leaves a path out by the same rule.
3. A path an exclusion leaves out is listed in `excluded`, in the order seen, with the first exclusion that
   matches, and is counted nowhere else: it is not a path the sweep reported.
4. A path any location claims is counted once in `claimed`, and every location that claims it is taken as
   swept. A location no path reached is named in `unobserved_locations`, sorted, each once.
5. A path no location claims goes to the shallowest folder above it under which nothing observed is claimed; where
   every folder above it holds something claimed, it stands alone. A region carries its count of paths, their
   summed `mass` and at most three examples, the first seen. The regions come largest `mass` first, then the
   most paths, then by path, so the same sweep in another order names the same regions in the same order.
6. `pending_expansion` and `opaque_claims` name the registered files whose `granularity` says so, in id order: it
   is what the file says of itself. `swept_at` is the caller's, and absent when none was given: no clock is read.
7. Nothing is scored: there is no percentage and no threshold.

## 6. Rules that hold

1. **`reconcile` reads through the view it is handed and through nothing else.** It opens no file,
   reaches no network, runs no test and reads no clock. Every time in a reply or in what is to be
   recorded is one the caller sent.
2. **`reconcile` writes nothing.** What is to be recorded is returned, and the handler has `kinds`
   write it through the batch, so a write made for a comparison meets the same rules as any other
   write (interface 13, rule 6).
3. **The evidence is taken as given.** Nothing is measured, and nothing a comparison records says
   otherwise.
4. **Looking is not writing.** Nothing is to be recorded unless the caller asks. The one exception
   is reflow2's: a divergence of a check that a run no longer shows is marked resolved whether or
   not recording was asked.
5. **A claim is never changed here.** No item changes a file's recorded checksum or a check's
   recorded status. Changing either is the work of the tools of `kinds`.
6. **A drift event's id is fixed by what it is about**, through the same hash reflow2 uses, so the
   same divergence seen twice is one record, a different one is another, and an event recorded in
   reflow2 is still the same event after an import. The hash is held once, in `schema`, and handed on by
   `graph` (interface 2, section 3).
7. **A drift event already there is left as it is.** Writing it once is the kind's function's
   rule, checked against the batch.
8. **A list that is not complete is not evidence of absence.** What was not observed is reported
   only when the caller says the list is complete.
9. **A confirmation with no date is not written, and is named.**
10. **An absence a decision asked for is not a divergence.** It is reported apart, lowest in the
    order, and nothing is recorded for it.
11. **The answer is the same for the same view and the same evidence**, and its order is fixed:
    section 5's order for the files and the run, largest first for the regions.
12. **What a list of paths claims is reported and never scored.** There is no percentage and no
    pass mark, and a path left out on purpose is named with the exclusion that left it out.
13. **`reconcile` keeps nothing between calls.** No finding set, no memory of an earlier sweep.
14. **Every read of all the records of one type is listed in section 3 and counted against a
    limit.** There are three types: Artifact, Verification, DriftEvent.

## 7. Tested alone: what each stand-in must answer

`reconcile` is tested with nothing below it but stand-ins: no store is opened, no other module's
code runs, and no file is touched.

| Stands in for | What it must answer | How |
|---|---|---|
| The read view of `graph` | the four asks of section 3, for the types named there, from two lists the test writes: records and links. No other ask can be made of it: the trait has no other | it is `reconcile`'s own narrow trait, answered by a small type of the test's own. The four asks are worded as `graph`'s read ask words them, a stream is a plain boxed iterator, and every type they name is public in `graph`. In `reconcile` one short answer gives the trait to everything that answers `graph`'s read ask, so it needs no change to `graph` |
| The same, counting | how many times each ask was made | so the read limits of rule 14 are checked without `graph`'s read counter |
| The same, stopping or failing | "stopped", or a failure of the store, on the n-th read | so both failures of section 8 are shown. Both are plain public values of `graph`'s failure type |
| What the kinds say | "withdrawn" from a set of ids the test names; the one form and the agreement of checksums by a rule the test states | three small functions |
| The batch, and `kinds`' writes | nothing: `reconcile` returns the list of what is to be recorded, and the test compares the list | no stand-in is needed, and none is possible: a batch is one concrete type |

What the stand-ins cannot show is shown once, joined, in `tools`: that the handler with the real
`graph` and `kinds` gives reflow2's replies and writes reflow2's records (section 11, second
list). That the stand-in for the checksum functions matches the real ones is a test of the
artifact unit, where the real ones are.

## 8. Failures

| Failure | When | What it carries |
|---|---|---|
| Stopped | the stop signal was raised while a stream was read | nothing; the comparison ends and nothing is to be recorded. There is no part answer: reflow2 has none for these tools |
| Storage failed | any read | the store's message, unchanged |
| An answer of the kinds failed | asking whether a record is withdrawn | that failure, unchanged |

And at the handler, outside `reconcile`:

| Failure | When | What it carries |
|---|---|---|
| Bad arguments | an argument the tool does not declare; an observation without its required fields; an outcome that is not one of `passed`, `failed`, `skipped`, `blocked` | refused by the check of arguments before the handler runs |
| Nothing to reconcile | `reconcile_artifacts` with no observation | reflow2's words for a server that does not hold the project's files |
| Refused by a kind's rule | writing an item | the kind's refusal, unchanged; the batch is discarded, so nothing of the pass is written (interface 7, section 3) |
| The design is served for reading only | either `reconcile_` tool, looking or recording | refused as every writing tool is; `coverage_report` is served |

An id that no record has is not a failure in either comparison: it is part of the answer
(`undocumented_addition`; `unknown_ids`), and the rest of the list is still judged.

## 9. Different from reflow2 0.105.0

| In reflow2 | Here | Why |
|---|---|---|
| With no observation sent, a server that holds the project's folder measures every registered file itself | nothing is measured; no observation is refused in reflow2's own words for a server that holds no folder | the checksum comes from the caller only, to start (detailed design 6, choice K6) |
| The comparison and its writes are one function of the type that owns the design | the comparison returns what is to be recorded; a function of the kind's unit writes it | rule 3 of the module list; interface 6, rule 2 |
| Both `reconcile_` handlers hold the design's write side from the first read | the comparison reads a view and holds nothing a writer waits on; the batch is `callpath`'s, as for every writing tool | rule 5 of the module list |
| A date or a mark is set by writing the whole record again with its other properties copied | the kind's function changes the named properties only | interface 3 offers that write; the record ends the same |
| An outcome outside the four values, reaching the library, is listed in `rejected` and the rest go on | it is refused by the check of arguments, as reflow2's own description of the argument says; `rejected` stays in the reply and is empty | the published arguments list the four values |
| `reconcile_verification` reads every check, the links into each and the file at the end of each, on every call | only when test files were given | the reply is the same; a read not made |
| `reconcile_verification` reads every drift event on every call | only when the run reached a check (added as built, 2026-12-15) | a run that reached no check answers no earlier event; the reply is the same; a read not made |
| The three live in three files of the library, beside the kinds they read | one module, with one boundary | the owner's decision of 2026-12-14 |

Each line that changes what a client sees is also a row of interface 10, section 8, when it is
built. Only the first changes what a client sees.

## 10. Decided by the owner, and not decided

Decided on 2026-12-14:

- **There is a fourteenth module** for the design compared with what the outside reports, named `reconcile`.
- **It holds three tools**: `reconcile_artifacts`, which leaves `checks` before it is built, and
  `reconcile_verification` and `coverage_report`, which join the kept tools.
- **`coverage_report` is reflow2's tool of that name**: the paths a sweep saw that no registered file claims. It
  reads no test (section 4).
- **It may use `graph` alone.** What it needs of `kinds` is handed in by the handler; it uses neither `views` nor
  the finding of `checks` (sections 1 to 3).
- **The handler writes what it finds**, through four small functions of `kinds`; `reconcile` returns a list
  (rule 2; section 5).
- **It reads through a trait of its own** that holds only the four reads of section 3, and is tested alone with
  the stand-ins of section 7.
- **The project's files**: flo2-core opens none, to start. If measuring is ever carried, it sits above `kinds` and
  `reconcile`, on a person's own machine only, and hands its result in as evidence marked "measured".
- **`reconcile_artifacts` with no observation is refused** by the handler, in reflow2's words (sections 3, 8
  and 9).
- **The hash a drift event's id is made with is held once**, in `schema`, and handed on by `graph` (rule 6).
- **Three behaviours of reflow2 are kept**: a run answers earlier drift events even on a look (rule 4); both
  `reconcile_` tools are writing tools even for a look (section 8); and a check named in one call both by its id
  and by its test file is compared twice. The last looks unintended: it is kept to start, pinned by a comparison
  with reflow2, and decided with reflow2's reply in front of the owner.
- **Whether a seam between two modules becomes a trait** is decided seam by seam after a trial on `checks`. This
  module's read ask is its own seam and did not wait for the trial. *The trial was run on 2026-12-16 and the first
  two seams decided on its numbers: `checks` reads `graph` through the read asks (interface 3, section 3) and
  `views` through the kept results of one view (interface 14, section 2).*

Not decided:

- The wording of sections 5, 6, 8 and 11 beyond the points above. Each is written from a reading of reflow2
  0.105.0's source and has not been run.
- The number of reads each comparison is held to at 1,000 and at 10,000 records (rule 14; section 11). For the
  registered files it is set as built on 2026-12-15, on the agent's judgement under the owner's deferral of open
  questions: one record and one read of its links for each observation, and one read of every registered file for a
  complete sweep only, the same at 1,000 and at 10,000 records. For a test run it is set the same way, as built
  (step 13): one record for each outcome, and one read of its links when it diverges; one read of the drift events
  when the run reached a check, and one read of the links of each unresolved one of the type `status_mismatch`;
  one read of every check for a complete run; and, only when test files were given, one more read of every check,
  one of the links into each, and one record for each file that carries one out. It grows with the checks and the
  unanswered drift events, as reflow2's does, and not with the records of other types. For a list of paths it is
  set the same way, as built (step 14): one read of every registered file, whatever the size of the sweep and of the
  rest of the design.

The smaller points of [detailed design 14](../detailed-design/14-reconcile.md) were decided the same day
(its section 4): the earlier drift events a run answers are found as reflow2 finds them, test files are turned
into checks only when test files were given, and only `reconcile_artifacts`' reply is cut to size.

## 11. What a check of this interface would show

For step 4. The first list is run on `reconcile` alone, with the stand-ins of section 7. The second
is run joined, in `tools`, on the in-memory store.

Alone:

- Each row of the two tables of section 5 that judge an observation is reached by one
  observation, and gives that kind, with reflow2's words.
- The divergences come in section 5's order, and the same evidence on the same records gives the
  same answer twice.
- Each drift event's id equals the id reflow2 0.105.0 gave the same divergence (ids captured from
  reflow2 once, for the purpose).
- With recording not asked, nothing is to be recorded for the files; for a run, only resolutions.
- A file that matched with no time given has no item, and is named in `unconfirmed_undated`.
- What was not observed is empty unless the list was said to be complete.
- A check covered by two test files takes the worse outcome, and a file with no check is named in
  `unmapped_locations`.
- A drift event of a check is to be resolved when the run agrees, and is left when the run shows
  the same divergence again or did not reach the check.
- For a list of paths: a folder with nothing claimed under it is one region; a path under two
  registered locations is counted once and neither location is named as not swept; `src/foo`
  does not claim `src/foobar`; a region carries at most three examples; an excluded path is named
  with its exclusion.
- The stand-in view can be asked nothing outside section 3's list: the narrow trait holds only those four asks, so the compiler shows it.
- At 1,000 and at 10,000 records each comparison stays within a number of reads set for it
  (counted by the stand-in).
- A view made to stop ends the comparison as "stopped", with nothing to be recorded.
- `reconcile`'s manifest names `graph` and no other module (the module rule's test), and its
  sources name no file, clock, network or store (read from the crate, as the repository's check
  already reads `hub`'s).

Joined:

- On designs made for the purpose, each as reflow2 0.105.0 exported it, each of the three tools
  answers as reflow2 answered, field for field, but for the differences named in section 9.
- A recording pass made twice changes nothing of the design the second time: the second commit's list of changes
  is empty (interface 3, section 7). Since 2026-12-17 the second pass of `reconcile_verification` still commits,
  one time for each check the run passed or failed, kept beside the record and outside its properties
  ([interface 13](13-what-a-kind-offers.md), section 2, "Marked as having answered"); the second pass of
  `reconcile_artifacts` commits nothing of the design, as before. Since 2026-12-18 a complete, recording run of
  either (`record_events` and `exhaustive` both true), an empty one included, also commits its mark in the design's
  `meta`, for the loop's reading ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "`loop_status`:
  the reply field `carriers_overdue`"); such a pass that finds nothing commits a list of changes with no entry, and
  the reply is as it was. A look and a partial sweep mark nothing and commit nothing they did not commit before.
- A drift event and a stamp made by reflow2 and imported are not written again, and the event is
  resolved by a later run that agrees.
- A drift event recorded here is raised by the check for a divergence nobody has answered, and is
  no longer raised once resolved; a check stamped here changes what `loop_status` says about a
  real result coming back.
- On a design served for reading only, both `reconcile_` tools are refused and `coverage_report`
  answers.
- `reconcile_artifacts` with no observation is refused in reflow2's words, and no read of the
  design was made.
- No source of `reconcile`, and no handler, writes a drift event, a confirmation or a stamp
  straight through the batch (read from the crates' sources).

## 12. The names in the code

Every name `reconcile` makes public, beside what it belongs to in this document. A test reads this section and fails
when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; added 2026-12-14).
A name that is not here is private to the module. Changing what `reconcile` offers means changing this table in the
same pull request.

| What it belongs to | Names in `reconcile` |
|---|---|
| The four reads `reconcile` asks of a design (section 3) | `reconcile::Reads` |
| The names of the types a comparison reads, handed in (section 3) | `reconcile::Types` |
| What the kinds say (section 3) | `reconcile::WhatTheKindsSay` |
| Compare the registered files, and what was seen of one (section 3) | `reconcile::compare_files`, `reconcile::ObservedFile`, `reconcile::FilesAsked` |
| The answer for the registered files, and a divergence of a file (section 5) | `reconcile::FilesCompared`, `reconcile::FileDivergence`, `reconcile::FileKind`, `reconcile::Direction` |
| Compare a test run, and what a run reported for a check or a test file (section 3) | `reconcile::compare_run`, `reconcile::ObservedOutcome`, `reconcile::ObservedTestFile`, `reconcile::RunAsked` |
| The answer for a test run, and a divergence of a check (section 5) | `reconcile::RunCompared`, `reconcile::RunDivergence` |
| Say what the design claims of a list of paths, and a path a sweep saw (section 3) | `reconcile::compare_paths`, `reconcile::ObservedPath` |
| Say what stands behind the files that changed, and the answer (sections 3 and 5) | `reconcile::compare_changed`, `reconcile::ChangedCompared`, `reconcile::StandsBehind` |
| The answer for a list of paths, an unclaimed region and a path left out (section 5) | `reconcile::PathsCompared`, `reconcile::UnclaimedRegion`, `reconcile::ExcludedPath` |
| What is to be recorded, and what a drift event depends on (section 5) | `reconcile::ToRecord`, `reconcile::EventToWrite`, `reconcile::DependsOn` |
| Stopped, storage failed, or an answer of the kinds failed (section 8) | `reconcile::Failed` |

## 13. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
reconcile::Reads::links_in(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError>
reconcile::Reads::links_out(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError>
reconcile::Reads::record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError>
reconcile::Reads::records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError>
reconcile::WhatTheKindsSay::agree(&self, a: &str, b: &str) -> bool
reconcile::WhatTheKindsSay::one_form(&self, checksum: &str) -> String
reconcile::WhatTheKindsSay::withdrawn(&self, id: &str) -> Result<bool, Failed>
reconcile::compare_changed<R: Reads + ?Sized>(reads: &R, says: &dyn WhatTheKindsSay, types: &Types<'_>, changed: &[String]) -> Result<ChangedCompared, Failed>
reconcile::compare_files<R: Reads + ?Sized>(reads: &R, says: &dyn WhatTheKindsSay, types: &Types<'_>, observed: &[ObservedFile], asked: &FilesAsked) -> Result<FilesCompared, Failed>
reconcile::compare_paths<R: Reads + ?Sized>(reads: &R, types: &Types<'_>, observed: &[ObservedPath], exclusions: &[String], swept_at: Option<&str>) -> Result<PathsCompared, Failed>
reconcile::compare_run<R: Reads + ?Sized>(reads: &R, types: &Types<'_>, by_id: &[ObservedOutcome], by_file: &[ObservedTestFile], asked: &RunAsked) -> Result<RunCompared, Failed>
```
