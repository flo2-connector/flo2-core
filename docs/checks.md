# flo2-core: the checks

**Status: proposed on 2026-12-02. On that day the owner settled the points section 7 lists as decided and ruled on
the nine findings of section 8 that no document answered; the rest is not agreed.** It is step 4 of the order of
work, first pass: a planned check for each requirement, before anything is built. Every check here is
**planned**, except two that need no flo2-core code and were run on 2026-12-02: the measurement of the real
flo2.io designs (section 10) and the reach of the 66 kept tools in reflow2 (section 11). No other has been run,
because no code exists.

It is built on the requirements in the design, on the [module list](modules.md), on the last section of each of
the twelve [interface documents](interfaces/), on [reflow2 as found](reflow2-as-found.md), and on a count of
reflow2 0.105.0's server tests taken for this document (section 6). Section 8, added later the same day, is the
first reading for the check of requirement 12.

## 1. How to read it

| Word | What it means here |
|---|---|
| Test | a program runs flo2-core and compares what comes back with what was expected |
| Inspection | something that exists is looked at and compared with a list |
| Measurement | a number is taken and compared with a limit |
| Analysis | a conclusion is reasoned from documents, with each step shown |
| Demonstration | a person or an agent uses it and it works |
| Review | a person reads the record and says whether a rule was kept |

| Level | What is checked |
|---|---|
| Unit | one module by itself |
| Integration | a boundary between modules, or between flo2-core and something outside it |
| System | the whole program |
| Acceptance | what the owner accepts flo2-core on |

Each check is recorded in the design beside what it checks. This document sets them out in one place. Where the
two disagree, the design is right and this document is out of date.

## 2. Each requirement and its check

| # | Requirement | Check | Method, level | What it shows |
|---|---|---|---|---|
| 1 | It is a new codebase built around the kept tools of reflow2 | The served tool list is exactly the 66 names | inspection, system | the list a client is given holds the 66 agreed names and no other; the size of the listing is measured at the same time |
| | | The reach of all 66 kept tools is measured again in reflow2 0.105.0, and its files are listed | analysis, system | which of reflow2's files the kept tools rest on, and how much of each. Run on 2026-12-02 (section 11) |
| 2 | Each kept tool keeps its name, arguments and behaviour | Each tool's published arguments equal reflow2 0.105.0's | test, acceptance | for each of the 66, the arguments a client is told about are the same as reflow2 0.105.0 publishes |
| | | The acceptance suite | test, acceptance | each kept tool, called as a client calls it, replies as reflow2 0.105.0 does (section 6) |
| 3 | Every design on flo2.io can be imported without losing anything | Every flo2.io design goes in and comes out with the same content hash | test, acceptance | nothing was lost or changed on the way through |
| | | Every flo2.io design's export is checked against the 0.105.0 schema, before building | measurement, system | whether any real design holds something the import tool would refuse, which decides whether "keep everything" is built. Run on 2026-12-02: none does (section 10) |
| | | The check set of interface 11 | test, integration | the ten points of that document |
| 4 | It does a few things well and is small enough to explain | The one page is read back by a fresh agent and by one person | demonstration, acceptance | someone new can say what it does after reading the one page |
| 5 | It holds its budgets at the everyday size and serves 100 people at once | The six tool limits and opening are met at the everyday size | measurement, system | section 5 |
| | | The same timings are taken on the owner's largest stored design | measurement, system | how the times grow with size. It has no pass mark until the owner sets one |
| | | 100 callers at once are served on the present box | measurement, system | the requirement's second half. The load and its pass mark are in section 5; the limits `host` needs come from the run |
| 6 | Its performance and scalability are optimized | The six tool limits and opening (as above) | measurement, system | section 5 |
| | | Reads do not grow with the size of the design | test, integration | a tool that reads one record reads the same number of stored items on a small design and on a large one, counted by the read counter of interface 3 |
| 7 | It is very modular | The build refuses a use the module list does not allow | test, system | a use between modules that the list does not name fails the build |
| 8 | It runs on a person's machine for a coding agent, and hosted behind flo2.io | A coding agent uses it on a person's own machine | demonstration, system | it starts over stdio and an agent reads and writes a design through it |
| | | flo2.io's gateway, unchanged, serves a design through flo2-core | demonstration, acceptance | a signed-in person lists the tools, reads, writes and settles. It is done first against a copy of the gateway away from the live site; pointing the live flo2.io at flo2-core is a deploy and waits for the owner's word |
| 9 | It is built on the latest official MCP SDK for its language | It speaks the protocol through the official Rust SDK at its latest release | inspection, system | the SDK named in the build is the official one, at its latest release on the day of the check |
| 10 | It ships as a plugin in Claude Code's format and the agent plugins spec | The plugin validates and installs in both formats | demonstration, system | each format's own validation passes, and an install gives a working server |
| 11 | Its dependencies are reviewed and updated monthly | A dated dependency review exists for each month | inspection, system | counted from the month the first code is committed |
| 12 | Its structure comes from a step-back look at reflow2's structure and architecture | Each finding of the step-back look is answered, or named as not answered | analysis, system | section 8 |
| 13 | Proper systems engineering is done on it | The order of work was kept, and every requirement has a check | review, system | requirements, then structure, then interfaces, then checks, then code; and no requirement without a check |

## 3. Each rule of the project and its check

| Rule | Check | Method, level |
|---|---|---|
| Code passes the formatter and the linter with no warnings | The formatter and the linter pass with no warnings | test, system |
| A module uses only the modules its entry lists | The build refuses a use the module list does not allow (requirement 7) | test, system |
| A file change has its change record first | Every changed registered file has its change record and its checksum | inspection, system |
| No module is written before its interfaces and checks are in the design | The review of requirement 13 | review, system |
| A requirement or decision changes status only on the owner's word | The review of requirement 13 | review, system |
| A refusal is raised and the guard is not weakened | The review of requirement 13 | review, system |

## 4. Each interface and its check set

Each interface document ends with a section, "What a check of this interface would show". That list is the check
set for the interface. It is not copied here, so that it is written in one place.

| # | Interface | Level | Points | Where the list is |
|---|---|---|---|---|
| 1 | [Storage](interfaces/01-storage.md) | unit, on both stores | 6 | section 8 |
| 2 | [Schema](interfaces/02-schema.md) | unit | 5 | section 8 |
| 3 | [Read view and write batch](interfaces/03-read-view-and-write-batch.md) | integration | 10 | section 8 |
| 4 | [A kind's rules](interfaces/04-a-kinds-rules.md) | integration | 8 | section 10 |
| 5 | [List of changes](interfaces/05-list-of-changes.md) | integration | 6 | section 9 |
| 6 | [A check](interfaces/06-a-check.md) | integration | 7 | section 9 |
| 7 | [A tool](interfaces/07-a-tool.md) | integration | 8 | section 9 |
| 8 | [Find a design by its id](interfaces/08-find-a-design-by-its-id.md) | integration | 6 | section 9 |
| 9 | [A session](interfaces/09-a-session.md) | integration | 6 | section 8 |
| 10 | [The tools as a client sees them](interfaces/10-the-tools-as-a-client-sees-them.md) | integration | 6 | section 10 |
| 11 | [The import and export file](interfaces/11-the-import-and-export-file.md) | integration | 10 | section 9 |
| 12 | [What the gateway sends](interfaces/12-what-the-gateway-sends.md) | integration | 7 | section 10 |

All twelve are tests. The three outward interfaces (10, 11, 12) are also checked by the acceptance checks of
requirements 1, 2, 3, 5 and 8 above.

A point in a check set that depends on something not yet decided in its document is written when that is decided.
Interfaces 1, 6 and 7 are proposals the owner has not agreed in any part.

## 5. The speed limits

Decided by the owner on 2026-12-02. Each is on a design the size of reflow2's own (about 9,500 records), on
flo2.io's present box, with the design already open, except the last.

| What | Limit |
|---|---|
| `get_node` | 1 second |
| `search_design` | 1 second |
| `add_change_event` | 1 second |
| `replace_text` | 1 second |
| `detect_gaps` | 5 seconds |
| `propagate_from` | 5 seconds |
| Opening the design | 1 second |

flo2's nightly timing run is the judge. The seventeen tools that joined the starting set have no limit of their own
yet.

### The load that "100 people at once" means

Decided by the owner on 2026-12-02. The numbers were put forward by the agent as a first definition that can be run
on the present box. They are not a measurement of real use, and the owner can change them.

| What | Value |
|---|---|
| Connections | 100 |
| Designs they are spread over | 25, one of them the owner's largest stored design |
| Calls | each connection makes one every 5 seconds, which is 20 a second in all |
| Reads and writes | 80% of the calls read and 20% write |
| How long | 10 minutes |
| Where | flo2.io's present box |

It passes when the limits above hold for 95% of calls, and no call is refused except with "busy" that succeeds
when tried again.

Memory is read during the run at named points. One of them is the text index's writing buffer, which in reflow2
is 50 MB for each open design (section 8, row 71). The run is also what sets the limits `host` needs: how many
designs are open at once, when an unused one is closed, and how many calls are in flight. Which tools the calls
are, and in what shares, is not said yet (section 7).

## 6. The acceptance suite, and what reflow2's tests offer it

Decided by the owner on 2026-12-02: the acceptance checks are reflow2 0.105.0's server tests that exercise a kept
tool, restated to call the tool as a client does, through the protocol, on a design set up by importing a prepared
file. The library's own tests are a source to draw on, not acceptance checks.

For this document the server tests of reflow2 0.105.0 were counted by a script that reads their source. **The
numbers below are word matches made by that script. They were not checked one test at a time, and they are a guide
to the size of the work, not a result.**

| Counted | Number |
|---|---|
| Test functions in the server crate | about 1,600 |
| Of those, tests that call at least one tool | 998 |
| Of those, tests that call at least one of the 66 kept tools | 924 |
| Of the 924, tests that call only kept tools | 365 |
| Of the 924, tests that also call a tool outside the 66, mostly to set a design up | 559 |
| Of the 924, tests that look restatable as they stand | about 652 |
| Of the 924, tests that depend on something a client call on an imported design cannot reproduce | about 272 |
| Kept tools with at least one server test | 63 of 66 |

What follows from the count:

1. **Three kept tools have no server test: `set_quality_target`, `arrival_delta` and `unclaimed_findings`.** Their
   acceptance cases are written from reflow2 0.105.0's behaviour, by calling it.
2. **Thirteen more have between one and three tests.** The suite is thin there, and a case or two is added for
   each from reflow2's behaviour.
3. **Most tests set a design up with tools outside the 66.** Setting up by import of a prepared file, as decided,
   is what makes them restatable at all.
4. **Some reflow2 tests assert things the owner has decided flo2-core does not do**: an export file kept current
   after writes and the finding that a design was never exported; a signed token checked by the engine; the short
   tool list and the tool that calls another; a reply shaped by the client's name; the acting agent guessed from
   the client's name (seven tests, all in one file); lessons added to tool descriptions (about 11 tests); the
   notice of removal, until it is built (about 11). Each such test becomes a **named difference**: it is listed
   with the decision that removed it, and is not restated.
5. **Some reflow2 tests assert things not yet decided** (section 7). Each is an acceptance case if the thing is
   kept and a named difference if it is not.

## 7. Not yet defined, and the owner's to say

A check cannot be finished until these are said. None is assumed here.

**Decided on 2026-12-02, and no longer open.** The owner was given a recommendation on each and took it.

- **Hints for what to call next are kept** (about 58 tests of kept tools touch them). A handler returns its hints
  beside the reply, as data (interface 7).
- **Lessons are not added to tool descriptions, to start** (about 11 tests become named differences). A tool
  list fixed at build cannot carry them (interface 10).
- **The notice of removal is not built until there is something to remove**, and is built before the first
  removal (about 11 tests are named differences until then).
- **Tool descriptions are taken word for word, to start** (interface 10).
- **What "100 people at once" means as a load** (section 5).
- **Hosted, `export_graph` refuses a path** (interface 11).
- **What "done" means for the design.** Every requirement and every outward interface (10, 11 and 12) has a
  passing check, and any exception is set aside by a decision that names it and says why. No share is set. It
  completes what the owner said earlier: what is handed over, and that done means the agreed tools pass, the
  speed limits are met and someone new can explain it from the one page.
- **The lines marked "Proposed:" in the interface documents** are accepted as written. Each document now lists
  them as decided.
- **The nine findings no document answered** are each ruled on (section 8).

**About the acceptance suite**

- **The usage file, and with it where the hints' "say it once" memory lives.** The owner took the recommendation
  to leave the usage file out to start (about 8 tests). The recommendation came with a check still owed. The
  check, made the same day from reflow2 0.105.0's source, found that one kept behaviour reads the file: on every
  write reflow2 reads the file's tail to learn which of six end-of-batch hints it has already offered this
  caller, and holds those back until the batch ends (25 calls or 15 minutes). With no usage file it offers each
  of them on every write, which is what reflow2 does today for a design that has no such file. So this is not
  settled. The choices: keep that memory in the session where a connection lasts, and hold nothing back where
  it does not; keep the usage file; or drop the holding back.
- **A field reflow2 adds to five kept tools' replies** that says a record now reads as refuted. It belongs to the
  proof and argument work, whose three skills were left out. Kept, or a named difference.

**About speed and load**

- **Which tools the calls of the 100-at-once load are**, and in what shares (section 5).
- **Which of the owner's stored designs is the largest**, for the stress case. It is looked up, by counts only.
- **A pass mark for the stress case**, if there is to be one.
- **Limits for the seventeen tools that joined.**
- **The time and memory limits for importing 10,000 records** (interface 11).
- **The fixed numbers for "reads do not grow"**, set when the first module is built.

**About the import measurement**

The export and check of every flo2.io design was run on 2026-12-02, and the two points it raised were decided the
same day (section 10). Still open:

- **Whether an imported record is credited to the caller** (interface 11). It can be settled by importing a file
  into reflow2 0.105.0 itself and reading the result.

**About "done"**

- **Who the one person is** for the reading back of the one page.

**About the record**

- **How a program in the repository reads the design**, which is held on flo2.io, for the check that every changed
  file has its change record.
- **The points each interface document still lists as not decided.** They are in the documents and are not
  repeated here.

## 8. The findings of the step-back look, and what answers each

This is the check for requirement 12, at a first reading. Each finding of [reflow2 as found](reflow2-as-found.md)
is set beside the rule of the [module list](modules.md) or the row of an interface document that answers it.
"Interface 3, row 4" means the fourth row of that document's table "Different from reflow2 0.105.0". A plain
"rule 5" is a rule of the module list.

**The reading was made on 2026-12-02 by the agent that also wrote the module list and the interface documents. It
is not an independent reading, and the owner has not reviewed it. The check stays planned.**

"Answered" means a document says what flo2-core does about the finding. It does not mean the answer works: the
other checks measure that once there is code. Many answers rest on interface documents that are proposals, and
interface 1 is not agreed in any part.

On 2026-12-02 the owner ruled on the nine findings that no document answered. Each row says what was ruled, and
the list after the tables gathers them.

| Status | What it means | Rows |
|---|---|---|
| Answered | a rule or a row says what flo2-core does about it | 56 |
| Kept | reflow2's way is kept as found | 9 |
| In part | the structure is answered, and a number or a choice is still open | 16 |
| To be measured | the owner ruled that it is measured, and when | 4 |
| Set aside | the owner set it aside, with the reason | 1 |
| Not answered | no document speaks to it | 0 |
| No answer needed | a fact that calls for none | 1 |
| | | **87** |

Section 8 of reflow2 as found gathers obstacles that its earlier sections describe, so some rows there point back
to an earlier row.

### Section 1: layout

| # | Finding | What answers it | Status |
|---|---|---|---|
| 1 | Two crates and nothing else | Rule 1: thirteen crates, one for each module | Answered |
| 2 | `DesignGraph` owns 69% of the library's lines: storage, constructors, every analysis and every report | Rule 2. Interface 3, rows 1 and 2: `graph` holds records and links only, and a tool is handed a view or a batch. Interface 2, row 1. Interface 6, row 1 | Answered |
| 3 | `ReflowService` owns all 200 tools, and more than half of its largest file is request types | Rule 2. The `tools` entry: one handler for each tool, grouped by family. Interface 7, row 1; interface 8, row 1; interface 9, row 1 | Answered |
| 4 | 59 of 124 library files call each other in one cycle | Rule 1: the build refuses a cycle between crates. This holds between modules. Inside one module the files may still call each other in a cycle, and no rule speaks to that | Answered |
| 5 | In the server, the service, the many-designs host, the proxy and the two reduced start-up surfaces are in one cycle | Rule 1, with `host`, `callpath`, `tools` and `hub` as separate crates. The `host` entry proposes three ways to start, and the proxy and the reduced surfaces are not among them | Answered |
| 6 | The store is nearly a clean lower layer, with two references upward | The `store` entry: it uses nothing. Interface 1, row 6: `store` neither checks the schema nor stamps times | Answered |
| 7 | The graph algorithms refer to nothing outside their own folder | Ruled on 2026-12-02. The finding of communities lands in `checks`, with the report that uses it; the centrality measure becomes a derived result in `views` (the `checks` and `views` entries of the module list; interface 6, section 8) | Answered |

### Section 2: how a design is stored and opened

| # | Finding | What answers it | Status |
|---|---|---|---|
| 8 | The store is one seam of six operations, with two implementations | The `store` entry and interface 1 | Kept |
| 9 | Six key spaces, one of them unused | Interface 1, row 9: the key spaces are named by `graph` when the store opens | Answered |
| 10 | A link's properties are written three times | Interface 3, row 7: the layout is `graph`'s own to choose, by measurement. The key layout is listed there as not decided | In part |
| 11 | Property maps are stored as MessagePack, and only text, whole-number and true-or-false values are indexed | Ruled on 2026-12-02: reflow2's way is kept, and changed only if a measurement asks. Interface 2, section 7, and interface 3, section 7, say so | Kept |
| 12 | The schema is 11 files, 28 record types and 71 link types; every write is checked; a property the schema does not name is accepted and reported | The `schema` entry and interface 2 | Kept |
| 13 | The text index sits beside the store, cannot join a batch, and is trusted only by a marker written at close; without it the index is rebuilt by a full scan | Interface 5, rows 3 and 4: the index follows behind from the list of changes, and lists not yet confirmed are replayed. Interface 1, row 10 | Answered |
| 14 | Opening a design scans every record once and every link twice, and repairs paired links | Rule 6. The `graph` entry: which type an id has is a key written with the record. Interface 3, row 4. Interface 11, row 2: the conversions are done once, at import | Answered |
| 15 | Any write throws away every derived result, and the next call rebuilds it by a full scan | Rule 4. Interface 5, rows 1 and 2. Interface 6, row 3 | Answered |
| 16 | One lock for each design; a write holds it for its whole call, and one long read holds off every writer | Rule 5. Interface 1, row 4; interface 3, row 3; interface 6, row 2; interface 11, row 3 | Answered |
| 17 | Each write call is one batch, whole or not at all | Rule 5. Interface 1, row 5 | Kept |
| 18 | Handlers do their work on the server's ordinary worker threads; only opening a design and taking a checkpoint are moved off them | The lock is answered by rule 5. No document says on which threads a handler's own long work runs, such as a report over a whole design. Interface 1, rule 7, says only that the caller chooses which thread waits on the disk, and rule 7 of the module list covers the stages around a handler, not the handler | In part |

### Section 3: the path of a call

| # | Finding | What answers it | Status |
|---|---|---|---|
| 19 | The steps around a call are parts of one function | Rule 7. The `callpath` entry. Interface 7, row 3 | Answered |
| 20 | A call made through the tool that calls another tool is rewritten first | Interface 10, row 1: there is no such tool, and all 66 are listed | Answered |
| 21 | The reply's shape is chosen by the client's name, and for a client the server does not recognise the content is serialised twice | Interface 10, row 4: one shape for every client | Answered |
| 22 | A call is routed to another design of a hub when asked | The `hub` entry. Interface 8, rows 1 and 3 | Answered |
| 23 | The arguments are checked against the tool's published schema | Interface 7, stage 2 | Kept |
| 24 | The arguments are copied and walked several times: for the schema check, once for each of 12 removal-notice entries, and to look for references to other designs | Ruled on 2026-12-02. Interface 7, rule 11: each stage reads the arguments once, checked with a counter. The notice of removal is not built to start, so its twelve passes are not made | Answered |
| 25 | On a write, hidden characters are cleaned out and the echo setting is taken out | Interface 7, stage 3. The cleaned-text note is kept, and `echo` stays an argument of every writing tool (interface 10) | Kept |
| 26 | The acting agent is found by scanning every contributor record under the design's lock, on every call | Interface 9, row 3, and interface 7, row 5. Decided on 2026-12-02: it is taken only when the call or the gateway names it, and the guess is dropped | Answered |
| 27 | A write takes the lock two more times for its permission checks | Rule 5: the checks read a view. Interface 7, stage 4 | Answered |
| 28 | Refusals are answered: unknown tool, bad arguments, unknown writer | Interface 7, section 6, and interface 10 | Kept |
| 29 | A write's batch is committed or dropped after the handler | Interface 7, stage 7 | Kept |
| 30 | After a burst of writes the whole design is exported to a file again and hashed | Interface 11, row 4: not to start, decided on 2026-12-02 | Answered |
| 31 | The reply is walked once to collect hints and serialised again to measure it | Decided on 2026-12-02: hints are kept, and a handler returns them beside the reply as data (interface 7, section 8), so the reply is not walked to collect them. Nothing speaks to the second pass that measures the reply | In part |
| 32 | The usage file is opened, appended to and closed on the worker thread on every call, and each write reads its tail again | Rule 7. Interface 7, row 6: handed to a writer of its own, if kept. Whether it is kept waits on one answer: reflow2 reads the file's tail to hold back hints it has already offered (section 7) | In part |
| 33 | A write's reply is cut down to a receipt | Kept, decided on 2026-12-02 (interface 10) | Kept |
| 34 | Hints, cleaned-text notes and any notice of removal are attached to the reply | The cleaned-text note and hints are kept. The notice of removal is not built until there is something to remove. Where the memory that holds back a hint already offered lives is open (section 7) | In part |
| 35 | Listing the tools takes the lock, scans every recorded lesson and decorates all 200 tools | Interface 7, row 7, and interface 10, row 2: the tool list is fixed when the program is built. Decided on 2026-12-02: lessons are not added to descriptions, to start | Answered |
| 36 | Over HTTP a request passes a shutdown tracker, the probes, a host-name check, a sign-in check, a size limit and a router | Interface 12, section 5. Sign-in is by the trusted gateway only, decided on 2026-12-02 | Answered |
| 37 | Each open design has its own service and its own sessions | Interface 8, row 4; interface 9, row 2; interface 12, row 1 | Answered |
| 38 | At most 8 designs are open at once, an unused one closes after 15 minutes, and a newcomer is told to retry when all are busy | Interface 12, section 6, and its rule 4: "try again" is told apart from "no such design". The load is defined (section 5); the numbers come from its run | In part |
| 39 | No limit on connections or on calls in flight, and no time limit on a call in general | The `host` entry: it limits calls in flight. Every call has a stop signal (interfaces 9 and 12). No number is set; the run of the 100-at-once load sets them (section 5) | In part |
| 40 | State is kept for each session, each design and each process, and in files beside the store | Interface 9, row 5: for each call and each connection in the session, and everything else in the design | Answered |
| 41 | 57 flags and more than a dozen ways to start | The `host` entry: three ways to start, proposed. Interface 8, row 5. Interface 12, row 2 | Answered |

### Section 4: what the starting tools reach

| # | Finding | What answers it | Status |
|---|---|---|---|
| 42 | The 44 starting tools are 22% of the tools and reach 62% to 66% of the library; cutting to the 44 does not by itself make the code small | Rules 2 and 3, and bringing the checks over one at a time, answer the structure. Requirement 4 is checked by the one page being read back. Ruled on 2026-12-02 (row 83): the lines of each module are reported as it is built. No size is set as a pass mark | In part |
| 43 | Four tools carry half of what is reached | The `checks` entry: each check is its own unit, brought over one at a time against its own tests. Interface 6, which is not agreed in any part | Answered |
| 44 | The constructors and link reviewers that check for near-matches and reasoning carry another 5% | The `kinds` entry. Interface 4, rows 4 and 5 | Answered |
| 45 | Little is shared by everything; the common part is the path around the handler and the basic store path | `callpath` and `store` are each a module of their own | Answered |
| 46 | Which library files the starting tools reach almost entirely, barely, or not at all | The reach was measured for the 44 starting tools. The list is now 66, and the reach of the 22 added tools was not measured: `genesis.rs` was not reached and `genesis` is now a kept tool; `closure.rs` was 7% reached and `closure_report` and `set_closure_criterion` are now kept. Ruled on 2026-12-02: the reach is measured again for all 66 tools before building starts, and the files that come over and the files that stay behind are listed. Run the same day: the 66 reach 67% to 70% of the library, both files come over whole, and every file is listed with its share in [what the 66 tools reach](what-the-66-tools-reach.md) (section 11) | Answered |

### Section 5: three couplings

| # | Finding | What answers it | Status |
|---|---|---|---|
| 47 | A plain read computes verdicts | Rule 3. Interface 4, row 2: only the read rules of that record's type run | Answered |
| 48 | Drawing a link watches for refutations | Interface 4, row 3: the watch is a rule registered for the link types that can refute. Whether the field that says a record now reads as refuted stays on five kept tools' replies is open (section 7) | In part |
| 49 | The plainest write is still wide | Rule 3. The `kinds` entry. Interface 4, row 1. Interface 9, row 3 | Answered |

### Section 6: the skills and the starting tools

| # | Finding | What answers it | Status |
|---|---|---|---|
| 50 | 35 of the 36 skills name a tool outside the starting set, 106 tools in all | The owner kept fourteen skills, and seventeen tools joined so that they can run. Interface 10, row 3: each text is edited to name only the 66 | Answered |
| 51 | `draw_edges` runs the bodies of 30 typed link tools | The `kinds` unit "typed links and their review". Interface 4, section 7 | Answered |
| 52 | Without the tool that calls any other, a skill that names an outside tool names something that cannot be called | Interface 10, row 3 | Answered |
| 53 | The starting tools can create 9 of the 28 record types | `create_node` and `create_nodes`, the added constructors, and `delete_node`, on the owner's word | Answered |
| 54 | Four starting tools are named by no skill | A fact. All four are kept | No answer needed |

### Section 7: the tests

| # | Finding | What answers it | Status |
|---|---|---|---|
| 55 | The library's tests are written against `DesignGraph`'s methods | Section 6 of this document: a source to draw on, not acceptance checks | Answered |
| 56 | Most server tests call methods of the service type, not the protocol | Section 6: restated to call the tool as a client does | Answered |
| 57 | Set-up commonly uses tools outside the starting set | Section 6: a design is set up by importing a prepared file | Answered |
| 58 | `arrival_delta` is named in no server test | Section 6, point 1: three kept tools have no server test, and their cases are written from reflow2's behaviour | Answered |

### Section 8: what stands in the way of speed and scale

| # | Finding | What answers it | Status |
|---|---|---|---|
| 59 | One lock for each design, held by a write for its whole call and by long reads | Row 16 | Answered |
| 60 | At most 8 designs open in a process, and no limit on calls in flight | Rows 38 and 39. The numbers come from the run of the 100-at-once load (section 5) | In part |
| 61 | Every derived result is dropped on any write and rebuilt by a full scan | Row 15 | Answered |
| 62 | A prefix scan returns everything as one list, a count reads every value, and the link type is filtered after the scan | The `store` entry. Interface 1, rows 1 to 3 | Answered |
| 63 | Every open scans all records once and all links twice, and rebuilds the text index if the process did not close cleanly | Row 14. Interface 5, row 4 | Answered |
| 64 | A text-index commit on every write outside a batch, and before a search inside one | The `search` entry. Interface 5, row 3. Interface 4, row 5 | Answered |
| 65 | A search does about 27 link scans for each hit | The `search` entry. Interface 5, row 5: a hit's linked records are read from `views` | Answered |
| 66 | The acting-agent lookup scans every contributor on every call | Row 26 | Answered |
| 67 | The usage file is opened and appended on every call | Row 32. Whether it is kept waits on one answer (section 7) | In part |
| 68 | The file export exports and hashes the whole design again after each burst of writes | Row 30 | Answered |
| 69 | One global lock on a read cache of 10,000 entries | Interface 1, row 7: no cache in `store` beyond the backend's own | Answered |
| 70 | One shared 128 MiB RocksDB cache | Interface 1, section 7, lists the size of the shared memory limit as not decided, to be measured | In part |
| 71 | A fixed 50 MB text-writer buffer for each open design | Ruled on 2026-12-02: it is one of the memory points read during the 100-at-once load (section 5) | To be measured |

### Section 9: the questions put to step 3

| # | Finding | What answers it | Status |
|---|---|---|---|
| 72 | 1. Are the four whole-design reports brought over as they are, or one check at a time? | One check at a time (the `checks` entry). Interface 6 says how, and is not agreed in any part | Answered |
| 73 | 2. Where do rules that belong to one kind of record live? | Rule 3, the `kinds` entry and interface 4 | Answered |
| 74 | 3. Which skills are kept? | Fourteen, on the owner's word | Answered |
| 75 | 4. Is creating the other 19 record types in scope? | Yes: a general constructor, the added constructors and a delete tool, on the owner's word | Answered |
| 76 | 5. Which tests become the acceptance checks? | Section 6 of this document, on the owner's word | Answered |
| 77 | 6. Which of the steps around a call are part of "each kept tool keeps its behaviour"? | Decided: the receipt, the reply-size limit, the cleaned-text note, one reply shape, hub routing, no guessing of the acting agent, hints kept, lessons on descriptions left out to start, and the notice of removal left until there is something to remove. Open: the usage file (section 7) | In part |
| 78 | 7. The store | The `store` entry and interface 1. Which on-disk store is the lasting choice is not decided | In part |
| 79 | 8. Hosting, and serving 100 people at once | Rule 5 and the `host` entry. The load that "100 people at once" means was decided on 2026-12-02 (section 5) | Answered |
| 80 | 9. Which ways to start does flo2-core need? | Three, proposed in the `host` entry | Answered |

### What the step-back look did not establish

| # | Finding | What answers it | Status |
|---|---|---|---|
| 81 | Any timing | Still not established. The limits and their judge are set (section 5); a timing is taken when there is code to time | In part |
| 82 | Exact reach, which a call graph made by the compiler would settle | Ruled on 2026-12-02: set aside. Code is brought over piece by piece against its tests, and that settles reach in practice | Set aside |
| 83 | The reach of the steps around every call, as a line count | Ruled on 2026-12-02: the lines of each module are reported as it is built. There is no pass mark unless the owner sets one | To be measured |
| 84 | What each test asserts | Section 6 counts by word match. The cases are listed one by one as each module is built | In part |
| 85 | Whether any handler lets go of the lock part-way through a long analysis | It no longer bears on the structure: under rule 5 a read holds nothing a writer waits on | Answered |
| 86 | How often designs are reopened when hosted | Ruled on 2026-12-02: read from flo2.io's logs, by counts only, when the owner gives the word. It bears on rule 6 and on when an unused design is closed. Not yet read | To be measured |
| 87 | The cost of argument handling inside the protocol library, and its connection time limits | Ruled on 2026-12-02: measured when `host` is built | To be measured |

### The nine findings no document answered, and what the owner ruled

Ruled by the owner on 2026-12-02, each on the agent's recommendation.

| Row | Finding | Ruling |
|---|---|---|
| 7 | Where reflow2's graph algorithms land | The finding of communities goes in `checks`, with the report that uses it. The centrality measure becomes a derived result in `views` |
| 11 | How a property's value is stored, and which kinds of value are indexed | reflow2's way is kept, and interfaces 2 and 3 say so. Changed only if a measurement asks |
| 24 | How many times a call's arguments are copied and walked | A rule in interface 7: each stage reads the arguments once. Checked with a counter |
| 46 | What the 22 tools added to the starting 44 reach, and which of reflow2's files come over | The reach is measured again for all 66 tools before building starts, and the files are listed. Run on 2026-12-02 (section 11) |
| 71 | The text index's writing buffer, 50 MB for each open design in reflow2 (400 MB with 8 designs open) | One of the memory points read during the 100-at-once load (section 5) |
| 82 | Exact reach, from a call graph made by the compiler | Set aside. Code is brought over piece by piece against its tests, and that settles reach in practice |
| 83 | The size of the steps around every call | The lines of each module are reported as it is built. No pass mark unless the owner sets one |
| 86 | How often a design is reopened when hosted | Read from flo2.io's logs, by counts only, when the owner gives the word. Not yet read |
| 87 | What the protocol library costs for each call's arguments, and its connection time limits | Measured when `host` is built |

## 9. Not done in this first pass

- **The table for requirement 12 has had one reading, by its own author.** Section 8 is that reading. A reading by
  someone else has not been made.
- **No check has a file yet.** A check gets a file when the module it checks is built. Until then its place is the
  design and this document.
- **The acceptance suite's cases are not listed one by one.** Section 6 gives their size. The list is made tool by
  tool as each module is built, and each case names the reflow2 test it restates.

## 10. The measurement of the real flo2.io designs, run on 2026-12-02

The owner asked for it on 2026-12-02, and it was run that day as decided: counts only, and no content of any
design, no design's name and no person's name. It is the one check in this document that needs no flo2-core code.

**How it was taken.** It read flo2.io's own backup of 04:14 UTC that morning, which is made with the design engine
stopped, so every design in it is a whole copy and the live server was not touched. The backup holds 80 designs;
one made later that day is not in it. Each design was exported by reflow2 0.105.0, the version flo2.io runs. Each
export was then imported into an empty design by reflow2 0.105.0 twice: once as a check that writes nothing, and
once for real, into a throwaway design that was exported again.

| What was counted | Result |
|---|---|
| Designs exported, each file stamped 0.105.0 and carrying a content hash | 80 of 80 |
| Records and links in all | 31,857 and 139,422 |
| Records in one design | from 4 to 9,472; the median is 108, and 22 designs hold fewer than 50 |
| Record types and link types in use | 25 of 28, and 60 of 71 |
| Faults against the 0.105.0 schema | 0, in every design |
| Links skipped because an end is missing | 0 |
| Old forms converted, and defaults filled in | 0 |
| Imported for real and exported again | 80 of 80: the same counts, the same design id and the same content hash |
| Records that arrived settled with no signature made at the import | 927, in 8 designs; reported and not refused (interface 11, section 4, point 3) |
| Imports whose report notes hidden characters in a text | 1 design |
| Export files over 4 MiB, the size a hosted request may be | 4 of 80; the largest is 51 MB, and the median is 183 KB |
| Longest export, check and import, on a laptop | 4.8, 7.5 and 9.0 seconds, all on the largest design |

**What it shows.**

- **No real design holds anything the import tool would refuse.** By the decision of 2026-12-02, "keep everything"
  is therefore not built (interface 11, section 8).
- **reflow2 0.105.0 reads back every one of its own files without loss.** That is the mark flo2-core has to meet in
  the first check of requirement 3. It is not that check: flo2-core has no code, so nothing of flo2-core was run.
- **Four designs cannot be sent in one hosted call at the present size limit.** The owner decided on
  2026-12-02 that such a design is imported from the shell, by a path, and the hosted limit stays as it is
  (interface 12, section 6). Whether the smaller designs are moved the same way is not decided.

**What it does not show.**

- No import converted an old form or filled in a default, so real designs did not exercise those paths. Their
  checks need files made for the purpose.
- It is one morning's copy. Designs change, and one was not in it. The owner decided on 2026-12-02 that the
  measurement is taken again just before designs are moved across, in the same way.

## 11. The reach of the 66 kept tools in reflow2, run on 2026-12-02

The owner ruled on 2026-12-02 that the reach is measured again for all 66 kept tools before building starts, and
asked for it the same day. It reads reflow2's source and needs no flo2-core code. The whole result, with every one
of reflow2's 215 source files in a class, is [what the 66 tools reach](what-the-66-tools-reach.md). This section is
its summary.

**How it was taken.** The script of step 2 was run again, unchanged, on reflow2 at its tag `v0.105.0`. Its output
is byte for byte what step 2 kept, so the figures for the 44 starting tools are unchanged. A second script follows
the same map of calls from the handlers of all 66 kept tools. Each figure is a pair, low to high, because names are
matched by reading text and not by the compiler.

| What was counted | Library | Server (handlers down) |
|---|---:|---:|
| Lines inside functions | 55,170 | 34,381 |
| Reached by the 44 starting tools | 33,955 to 36,152 (62% to 66%) | 14,782 to 16,574 (43% to 48%) |
| Reached by the 66 kept tools | 36,995 to 38,631 (67% to 70%) | 16,577 to 18,015 (48% to 52%) |
| What the 22 added tools bring beyond the 44 (low) | 3,040 | 1,795 |
| Reached only by the tools left out (low) | 13,974 (25%) | 5,340 (16%) |
| Reached by no tool's handler (low) | 4,201 (8%) | 12,464 (36%) |

| Class of file | Library files | Server files |
|---|---:|---:|
| Comes over whole (the kept tools reach 95% or more of it) | 39 | 11 |
| Comes over in part (30% to 95%) | 52 | 35 |
| Comes over in small part (under 30%) | 10 | 21 |
| In doubt (reached only on the high figure) | 9 | 7 |
| Stays behind (only tools left out reach it) | 9 | 2 |
| Outside the tools (no handler reaches it; not judged) | 5 | 7 |
| No function lines (types, constants or a list of modules; not judged) | 6 | 2 |
| | **130** | **85** |

**What it shows.**

- **The 22 added tools add a tenth to what the 44 reached**: 4,835 lines on 48,737, library and server together.
  The figures given when each group was decided hold: 3,897 lines for the seventeen, 61 for the tool that deletes
  a record, and 877 for the four hub tools.
- **The two files step 2 named come over whole.** `genesis.rs` was not reached and is now reached in full;
  `closure.rs` was 7% reached and is now 97%.
- **The 66 tools are a third of reflow2's tools and reach two thirds of its library.** A quarter of the library is
  reached only by tools that are left out.
- **What stays behind is mostly parts of files, not whole files.** Of the 13,974 library lines that only left-out
  tools reach, 5,670 are in files no kept tool reaches and 8,304 are inside files that come over. Only 18 library
  files stay behind or are in doubt, and 101 come over at least in part.

**What it does not show.**

- **Anything about the code outside a tool's handler**: starting the program, serving over HTTP and the steps
  around every call, 36% of the server's lines. The interface documents for `host` and `callpath` say what
  flo2-core does there, and row 83 has its size reported as those modules are built.
- **Exact reach.** The low and the high figure differ by about 3,000 lines. Row 82 set the compiler's call graph
  aside.
- **Types and constants**, which the script does not follow.
- **Which module each file's code goes to.** The module list is written by tool. A first pass at a table from
  reflow2's files to the thirteen modules, as a proposal, is in
  [where reflow2's code goes](where-reflow2s-code-goes.md). It also found twelve false links in the map of calls:
  with them cut, the server's low figure is 15,818 lines, not 16,577.
