# flo2-core: the checks

**Status: proposed on 2026-12-02. The owner has not agreed this document.** It is step 4 of the order of work, first
pass: a planned check for each requirement, before anything is built. Every check here is **planned**. None has
been run, because no code exists.

It is built on the requirements in the design, on the [module list](modules.md), on the last section of each of
the twelve [interface documents](interfaces/), on [reflow2 as found](reflow2-as-found.md), and on a count of
reflow2 0.105.0's server tests taken for this document (section 6).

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
| 2 | Each kept tool keeps its name, arguments and behaviour | Each tool's published arguments equal reflow2 0.105.0's | test, acceptance | for each of the 66, the arguments a client is told about are the same as reflow2 0.105.0 publishes |
| | | The acceptance suite | test, acceptance | each kept tool, called as a client calls it, replies as reflow2 0.105.0 does (section 6) |
| 3 | Every design on flo2.io can be imported without losing anything | Every flo2.io design goes in and comes out with the same content hash | test, acceptance | nothing was lost or changed on the way through |
| | | Every flo2.io design's export is checked against the 0.105.0 schema, before building | measurement, system | whether any real design holds something the import tool would refuse, which decides whether "keep everything" is built (section 7) |
| | | The check set of interface 11 | test, integration | the nine points of that document |
| 4 | It does a few things well and is small enough to explain | The one page is read back by a fresh agent and by one person | demonstration, acceptance | someone new can say what it does after reading the one page |
| 5 | It holds its budgets at the everyday size and serves 100 people at once | The six tool limits and opening are met at the everyday size | measurement, system | section 5 |
| | | The same timings are taken on the owner's largest stored design | measurement, system | how the times grow with size. It has no pass mark until the owner sets one |
| | | 100 callers at once are served on the present box | measurement, system | the requirement's second half. Three things it needs are not yet defined (section 7) |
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
| 7 | [A tool](interfaces/07-a-tool.md) | integration | 7 | section 9 |
| 8 | [Find a design by its id](interfaces/08-find-a-design-by-its-id.md) | integration | 6 | section 9 |
| 9 | [A session](interfaces/09-a-session.md) | integration | 6 | section 8 |
| 10 | [The tools as a client sees them](interfaces/10-the-tools-as-a-client-sees-them.md) | integration | 6 | section 10 |
| 11 | [The import and export file](interfaces/11-the-import-and-export-file.md) | integration | 9 | section 9 |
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
   tool list and the tool that calls another; a reply shaped by the client's name. Each such test becomes a
   **named difference**: it is listed with the decision that removed it, and is not restated.
5. **Some reflow2 tests assert things not yet decided** (section 7). Each is an acceptance case if the thing is
   kept and a named difference if it is not.

## 7. Not yet defined, and the owner's to say

A check cannot be finished until these are said. None is assumed here.

**About the acceptance suite**

- **Guessing the acting agent from the client's name.** The owner decided it is dropped unless an acceptance check
  depends on it. The count found seven tests that do, all in one file. So either those seven are named differences,
  or the guess is kept.
- **The four additions around a reply that are still open** (interface 10): hints for what to call next (about 58
  tests of kept tools touch them), lessons added to tool descriptions (about 11), the usage file (about 8), the
  notice of removal (about 11).
- **A field reflow2 adds to five kept tools' replies** that says a record now reads as refuted. It belongs to the
  proof and argument work, whose three skills were left out. Kept, or a named difference.
- **Whether tool descriptions are taken word for word** (interface 10; proposed: yes, to start).

**About speed and load**

- **What "100 people at once" means as a load**: calls per second, the share of reads and writes, and across how
  many designs.
- **Which of the owner's stored designs is the largest**, for the stress case. It is looked up, by counts only.
- **A pass mark for the stress case**, if there is to be one.
- **Limits for the seventeen tools that joined.**
- **The time and memory limits for importing 10,000 records** (interface 11).
- **The fixed numbers for "reads do not grow"**, set when the first module is built.

**About the import measurement**

- **How every flo2.io design is exported and checked**, given that some belong to other people. Proposed: counts
  only, no content printed. It needs the owner's word before it is run.
- **Whether `export_graph` refuses a path when hosted** (interface 11; proposed: refused).
- **Whether an imported record is credited to the caller** (interface 11). It can be settled by importing a file
  into reflow2 0.105.0 itself and reading the result.

**About "done"**

- **What share of the design must close for flo2-core to be called done.** The owner has said what is handed over
  and that done means the agreed tools pass, the speed limits are met and someone new can explain it from the one
  page. The share is not said.
- **Who the one person is** for the reading back of the one page.

**About the record**

- **How a program in the repository reads the design**, which is held on flo2.io, for the check that every changed
  file has its change record.
- **The points each interface document still lists as not decided.** They are in the documents and are not
  repeated here.

## 8. Not done in this first pass

- **The table for requirement 12 is not made.** That check is an analysis: each finding of
  [reflow2 as found](reflow2-as-found.md) is set beside the rule of the module list or the row of an interface
  document that answers it, or is named as not answered. Each interface document already names the finding it
  answers, row by row, in its section "Different from reflow2 0.105.0"; the table that gathers them, finding by
  finding, has not been written.
- **No check has a file yet.** A check gets a file when the module it checks is built. Until then its place is the
  design and this document.
- **The acceptance suite's cases are not listed one by one.** Section 6 gives their size. The list is made tool by
  tool as each module is built, and each case names the reflow2 test it restates.
