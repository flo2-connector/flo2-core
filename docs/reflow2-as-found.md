# reflow2 as found: what the starting tools depend on

Step 2 of flo2-core's order of work: a read-only look at reflow2's structure before any module of flo2-core is designed. Nothing here proposes a module, an interface or a line of flo2-core code; the last section lists the questions this look raises for step 3.

- **What was read:** reflow2 at release 0.105.0 (commit `00d8f0edf`), source only. Nothing was built or run, and reflow2 was not changed.
- **Date:** 2026-12-02.
- **The starting tools:** the 44 tools of reflow2's short list (`LITE_TOOLS` in `crates/reflow2-mcp/src/profile.rs`), without the tool that calls any other tool by name.

## How this was measured, and how far to trust it

Three sources, each with its own limit.

1. **A script over the source text** found every function in both crates, which other functions each one calls, and from there which functions each tool's handler can reach. It reads text, not compiled code, so every reach figure is given as a pair: a **low** figure that follows only calls the script could resolve with little doubt, and a **high** figure that follows every function a call might mean. The truth lies between them. Under a stricter rule still (a method call counts only when one type in the whole workspace has a method of that name) the starting tools reach 29,812 library lines, 54%; that is a floor. Types and constants are not followed. Of reflow2's four macros, one is followed: the table through which `draw_edges` runs the bodies of 30 typed link tools, the only macro that turns a name into a call. Test code is left out.
2. **Two cited readings** of the storage layer and of the server's request path, each claim tied to a file and line. A sample of the citations was checked against the source and held.
3. **Counts** of files, lines, tests and skill texts.

"Lines" below means lines of code inside functions, without comments, blank lines or tests, unless it says otherwise.

One limit matters more than the rest: a tool's reach is measured **from its handler down**. The steps the server runs around every call (section 3) are counted separately, because the handler does not call them.

## 1. Layout

Two crates and nothing else.

| | Server (`reflow2-mcp`) | Library (`reflow2-core`) |
|---|---:|---:|
| Source files | 85 | 132 |
| Raw source lines | about 73,800 | about 106,500 |
| Code lines (no comments, blanks or tests) | about 42,500 | about 65,000 |
| Functions | 1,463 | 1,949 |
| Lines inside functions | 34,381 | 55,170 |
| Test files beside the source | 262 (about 89,400 lines) | 264 (about 90,200 lines) |

About four in ten raw source lines are comments or blank. The test code is about as large as the source.

```mermaid
flowchart TB
  client["A client: a coding agent over stdio, or a chat through a gateway over HTTP"]
  subgraph server["Server crate (reflow2-mcp)"]
    main["main.rs: start-up flags and more than a dozen ways to start"]
    hosting["Hosting: host check, sign-in check, size limit, one router per design"]
    pipeline["service.rs: the steps around every call"]
    handlers["tools/*.rs: 200 tool handlers in 12 files"]
    skills["36 skill texts compiled into the program"]
  end
  subgraph library["Library crate (reflow2-core)"]
    dg["DesignGraph: one type, 861 functions spread over 84 files"]
    analysis["Analysis: gaps, reasoning, repair, reports, change spread"]
    foundation["Foundation: storage engine, key layout, read cache, schema, text index"]
  end
  rocks[("RocksDB store")]
  text[("Tantivy text index")]
  memory[("In-memory maps")]
  client --> main --> hosting --> pipeline --> handlers
  handlers --> dg
  handlers --> skills
  dg <--> analysis
  dg --> foundation
  foundation --> rocks
  foundation --> text
  foundation --> memory
```

### One type holds most of each crate

- In the library, **`DesignGraph` owns 861 of 1,949 functions and 69% of the lines** (38,123 of 55,170), written across 84 files. Storage, record constructors, every analysis and every report are methods of this one type.
- In the server, **`ReflowService` owns 344 functions and 32% of the lines**, across 16 files; another 49% are free functions. All 200 tools are methods of this one type. `service.rs` alone is 10,859 raw lines, and about 56% of it is the 200 request types.

### The files do not form layers

Following which file calls which:

One wrongly resolved call can join two groups of files, so the cycle figures use the strictest rule, with the looser figure beside it.

- **Library:** 59 of 124 files call each other in one cycle, and those 59 hold 73% of the lines (40,062 of 55,170); on the looser rule, 67 files and 74%. The cycle holds `graph.rs`, `graph_read.rs` and the analysis files (`detect.rs`, `inference.rs`, `heal.rs`, `report.rs`, `temporal.rs`, `twins.rs`, `intent.rs` and about 45 more).
- **The store is nearly a clean lower layer.** Everything under `foundation/` refers to the rest of the library in two places only, both in `foundation/store/engine/stamps.rs` (a date helper and the graph file's content hash). That one upward call is what puts the engine's files inside the cycle. The graph algorithms (`graphalg/`) refer to nothing outside their own folder.
- **Server:** between 22 and 35 of 83 files are in one cycle (28% to 63% of the lines), depending on the rule. On either rule it holds `service.rs`, the files under `service/`, the many-designs host, the proxy and the two reduced start-up surfaces.

So above the store there is no point in the library where a line can be drawn with "everything below does not know about anything above".

## 2. How a design is stored and opened

### The store

One trait, `KvBackend` (`foundation/store/backend.rs`), with six operations: get, put, delete, scan by key prefix, delete by key prefix, and commit a batch. Two implementations: in-memory maps and RocksDB. RocksDB and the text index are build-time options of the library; the server turns RocksDB on by default.

Six key spaces. Keys are text segments joined by a zero byte:

| Key space | Key | Value |
|---|---|---|
| Records | design, type, id | the record's properties |
| Links | design, link type, from, to | the link's properties |
| Links going out | design, from, link type, to | the link's properties again |
| Links coming in | design, to, link type, from | the link's properties again |
| Property index | design, type, property, value, id | empty |
| Embeddings | (unused by anything outside the foundation) | raw numbers |

Property maps are stored as MessagePack. A link's properties are written three times. Only text, whole-number and true/false values are indexed.

The schema is 11 YAML files compiled into the program: **28 record types and 71 link types**. Every write is checked against it (required properties, value types, allowed values, allowed end types for a link). Properties the schema does not name are accepted and reported.

Full-text search is a Tantivy index in a folder beside the store. It cannot join a RocksDB batch, so it is kept in step by a marker written when the store closes; without a matching marker the index is rebuilt from a full scan at the next open.

### Opening a design

```mermaid
flowchart LR
  a["Load schema"] --> b["Check identity"] --> c["Open RocksDB and the text index"] --> d["Count records per type"] --> e["Scan every record: build the type index"] --> f["Scan every link: first migration"] --> g["Scan every link: second migration"] --> h["Repair paired links"] --> i["Rebuild the text index if its marker does not match"]
```

The records themselves stay on disk and are read as needed. What is held in memory is a set of derived results (which type each id has, the neighbour lists, a centrality measure, the found gaps and defects). **Any write, including one staged inside an open batch, throws all of them away**, and the next call that needs one rebuilds it from a full scan.

### How the server holds an open design

One open design is one `DesignGraph` behind one read-write lock.

- A read takes the lock for reading. A write takes it for writing at its first write and holds it until the call ends.
- Each write call is one batch: it commits whole or not at all.
- Handlers do their work on the server's ordinary worker threads while holding the lock. Only opening a design and taking a checkpoint are moved off to blocking threads.
- So one long whole-design read (a gap scan, a status report) holds off every writer to that design until it finishes.

## 3. The path of a call

Every tool call, whichever tool, passes through the same steps in `service.rs` before and after its handler. The handler itself is typically short: the 44 starting handlers together are about 3,500 lines.

```mermaid
flowchart TB
  subgraph before["Before the handler"]
    b1["Rewrite a call made through the call-another-tool tool"]
    b2["Choose the reply shape for this client"]
    b3["Route to another design of a hub, when asked"]
    b4["Check the arguments against the tool's published schema"]
    b5["Writes: clean hidden characters; take out the echo setting"]
    b6["Work out who is calling and which agent is acting"]
    b7["Writes: check the caller may write; open one batch"]
    b8["Answer refusals: unknown tool, bad arguments, unknown writer"]
  end
  h["The tool's handler: take the lock, call DesignGraph, build the reply"]
  subgraph after["After the handler"]
    a1["Writes: commit or drop the batch; wake the file export"]
    a2["Collect follow-up hints from the reply"]
    a3["Count the call; append one line to the usage file"]
    a4["Writes: cut the reply down to a receipt"]
    a5["Attach hints, cleaned-text notes and any deprecation notice"]
    a6["Shape the reply for this client"]
  end
  b1 --> b2 --> b3 --> b4 --> b5 --> b6 --> b7 --> b8 --> h --> a1 --> a2 --> a3 --> a4 --> a5 --> a6
```

### Work done on every call, whatever the tool

Seen in the source; none of it timed here.

- The arguments are copied and walked several times: for the schema check, for the deprecation notice (once for each of 12 entries), and, on a server that is not hosting many designs, to look for references to other designs.
- Working out the acting agent takes the design's lock and **scans every contributor record**, on reads as well as writes.
- The reply is walked once to collect hints and serialised again to measure it.
- The usage file is opened, appended to and closed on the worker thread. Each write also reads up to 256 KiB from the end of that file.
- A write takes the lock two more times for its permission checks before it takes it to write.
- For a client the server does not recognise, the reply's content is serialised twice.
- Listing the tools takes the lock, scans every recorded lesson, decorates all 200 tools and only then filters down to the short list.

### Hosting

Over HTTP a request passes, in order: a shutdown tracker, health probes, a host-name check, a sign-in check (a signed token, or a trusted gateway that names the caller), a size limit (4 MiB by default), then either one design's service or a router that picks the design from the URL.

- Hosted, one process holds many designs under one folder. Each open design has its own service and its own sessions. **At most 8 designs are open at once by default**; an unused one closes after 15 minutes; when all 8 are busy a newcomer is told to retry.
- There is no limit on connections or on calls in flight, and no time limit on a call in general. A few whole-design reports stop themselves on a clock (20 s, or 25 s through a hub).
- State is kept per session (seat, counters, acting agent, tool list), per design (write counter, export task), per process (sign-in caches, settings) and in files beside the store (usage, client name, server record).

### Starting

`main.rs` has 57 flags and more than a dozen branches: serve over stdio or HTTP, serve many designs, serve one design to several sessions, proxy to a remote server, run one tool from the shell, import, export, compare and merge, set up a client, and others.

## 4. What the 44 starting tools reach

| | Library | Server (handlers down) |
|---|---:|---:|
| Lines inside functions | 55,170 | 34,381 |
| Reached by the 44 starting tools (low to high) | 33,955 to 36,152 (**62% to 66%**) | 14,782 to 16,574 (43% to 48%) |
| Reached by the tools outside the starting set (low) | 48,198 (87%) | 15,089 |
| Reached by all tools together (low to high) | 50,969 to 52,387 | 21,898 to 23,178 |
| Reached only by tools outside the starting set (low) | 17,014 (31%) | 7,116 |

**The starting tools are 22% of the tools and reach about 62% of the library.** Cutting to the 44 does not by itself make the code small.

### Four tools carry half of that

| Starting set | Library lines reached (low) | Share of the library |
|---|---:|---:|
| All 44 | 33,955 | 62% |
| Without `loop_status`, `graph_report`, `detect_gaps`, `propagate_from` | 17,216 | 31% |
| Also without the constructors and link reviewers that check for near-matches and reasoning (`add_decision`, `add_requirement`, `add_verification`, `add_capability`, `record_finding`, `review_relations`, `draw_edges`) | 14,329 | 26% |

### Each tool

Low figures, library and server together. "Only this tool" is code no other starting tool reaches.

| Tool | Functions reached | Lines reached | Lines only this tool brings | Library files touched |
|---|---:|---:|---:|---:|
| `loop_status` | 862 | 24,706 | 3,730 | 76 |
| `graph_report` | 714 | 20,409 | 1,787 | 66 |
| `detect_gaps` | 510 | 15,375 | 0 | 54 |
| `propagate_from` | 662 | 13,947 | 3,043 | 58 |
| `add_decision` | 601 | 13,126 | 404 | 50 |
| `draw_edges` | 625 | 12,693 | 2,123 | 47 |
| `add_requirement` | 571 | 12,188 | 297 | 47 |
| `record_finding` | 486 | 10,734 | 1,216 | 39 |
| `get_node` | 393 | 9,307 | 407 | 40 |
| `add_verification` | 445 | 9,106 | 417 | 39 |
| `review_relations` | 425 | 8,906 | 0 | 43 |
| `scan_nodes` | 348 | 8,244 | 97 | 35 |
| `add_capability` | 406 | 7,198 | 160 | 34 |
| `create_edge` | 316 | 6,796 | 112 | 37 |
| `create_edges` | 308 | 6,687 | 97 | 37 |
| `arrival_delta` | 253 | 5,688 | 153 | 30 |
| `add_change_event` | 307 | 5,396 | 510 | 29 |
| `set_artifact_checksums` | 222 | 3,566 | 0 | 27 |
| `replace_text` | 209 | 3,333 | 127 | 25 |
| `link_artifact` | 209 | 3,250 | 249 | 26 |
| `release_includes_all` | 208 | 3,224 | 520 | 27 |
| `add_artifact` | 203 | 3,171 | 353 | 27 |
| `set_decision_status` | 206 | 3,122 | 0 | 26 |
| `add_epoch` | 197 | 2,942 | 50 | 26 |
| `plan_epoch` | 194 | 2,892 | 46 | 25 |
| `set_requirement_status` | 196 | 2,860 | 0 | 25 |
| `add_release` | 193 | 2,844 | 58 | 26 |
| `set_verification_status` | 187 | 2,669 | 0 | 26 |
| `set_capability_status` | 185 | 2,646 | 37 | 25 |
| `set_requirement_lineage` | 181 | 2,590 | 10 | 25 |
| `release_claim` | 180 | 2,556 | 16 | 26 |
| `search_design` | 150 | 2,434 | 0 | 23 |
| `governed_by` | 138 | 1,982 | 0 | 23 |
| `claim_region` | 133 | 1,846 | 168 | 24 |
| `export_graph` | 96 | 1,774 | 933 | 13 |
| `describe_schema` | 98 | 1,728 | 562 | 7 |
| `authored_by` | 119 | 1,718 | 0 | 21 |
| `realizes` | 121 | 1,693 | 0 | 22 |
| `find_tools` | 62 | 994 | 458 | 6 |
| `delete_edge` | 65 | 780 | 16 | 18 |
| `get_skill` | 37 | 552 | 201 | 11 |
| `design_identity` | 28 | 451 | 60 | 3 |
| `get_instructions` | 7 | 169 | 161 | 0 |
| `mint_seat` | 8 | 68 | 15 | 2 |

The tools fall into bands: four whole-design reports (13,900 to 24,700 lines each); thirteen constructors, link writers and readers that carry checks or computed readings (5,400 to 13,100); fifteen plain writers and the search (2,400 to 3,600, over about 26 library files each); six narrow ones near 1,700 to 2,000; and six under 1,000.

### Little is shared by everything

Of the functions the 44 reach, only 68 (672 lines) are reached by 30 or more of them, and 422 (8,574 lines) by 10 or more. There is no thick common base under the handlers; the common part is the path around the handler (section 3) and the basic store path.

### The largest library files

| Library file | Lines in functions | Reached by the starting tools | Share |
|---|---:|---:|---:|
| `detect.rs` | 5,891 | 5,265 | 89% |
| `inference.rs` | 5,646 | 4,876 | 86% |
| `heal.rs` | 2,486 | 1,263 | 50% |
| `graph.rs` | 2,138 | 1,394 | 65% |
| `report.rs` | 1,608 | 1,360 | 84% |
| `reasoning.rs` | 1,230 | 354 | 28% |
| `export.rs` | 1,170 | 210 | 17% |
| `merge.rs` | 1,144 | 0 | 0% |
| `search_map.rs` | 1,131 | 946 | 83% |
| `ingest.rs` | 1,001 | 0 | 0% |
| `temporal.rs` | 992 | 890 | 89% |
| `verify.rs` | 863 | 222 | 25% |
| `depends.rs` | 800 | 511 | 63% |
| `hypothesis.rs` | 792 | 792 | 100% |
| `balance.rs` | 729 | 376 | 51% |
| `artifact.rs` | 707 | 606 | 85% |

Library files of 150 lines or more that the starting tools reach almost entirely: `hypothesis.rs` (792), `propagate.rs` (580), `owed.rs` (565), `unexported.rs` (477), `inference/ruling.rs` (419), `supersede.rs` (391), `reason_to_exist.rs` (380), `structure.rs` (337), `item_layout.rs` (328), `node_edges.rs` (314), `foundation/store/engine/fulltext.rs` (304), `confirm.rs` (277), `graphalg/communities.rs` (270), `kept_record.rs` (225), `foundation/store/engine/batch.rs` (204), `arrival.rs` (189), `granularity.rs` (167), `surprises.rs` (162), `equivalence.rs` (158), `foundation/store/engine/scan.rs` (155).

### What the starting tools do not reach

- **Not reached even on the high figure** (15 library files, 3,233 lines): `ingest.rs` (1,001), `compose.rs` (330), `preserve.rs` (299), `ility.rs` (287), `inference/deep_walks.rs` (236), `neighbourhood.rs` (207), `prediction_order.rs` (191), `coverage.rs` (151), `consumption.rs` (120), `regions.rs` (85), `manual_work.rs` (83), `genesis.rs` (76), `foundation/store/engine/embeddings.rs` (73), `fuzzy.rs` (72), `graphalg/error.rs` (22).
- **Not reached on the low figure, possibly reached on the high one:** `merge.rs` (1,144), `touch.rs` (488), `derived.rs` (402), `readiness.rs` (380), `topic.rs` (317), `fork.rs` (246), `fielded.rs` (228), `corpus.rs` (200), `doubt.rs` (166), `agent.rs` (132), `relation_coverage.rs` (102), `llm.rs` (100), `sanitize.rs` (58).
- **Barely reached:** `closure.rs` 7%, `seam.rs` 5%, `close_increment.rs` 3%, `drift.rs` 13%, `export.rs` 17%, `verify.rs` 25%, `reasoning.rs` 28%.

In the server, the code used only by tools outside the starting set includes the cross-design tools (compare, merge, certify, compose), the ingest tools, and the reasoning report's repeat-removal.

## 5. Three couplings worth knowing

Each was traced by the script and then confirmed by reading the source.

**A plain read computes verdicts.** `get_node` passes every record through a "decorate" step (`tools/query.rs`). Depending on the record's type, that step works out whether a component is built, whether a reasoning step holds, what a statement's standing is, what a test says, and why a requirement exists. That is how `get_node` and `scan_nodes` each reach about 4,000 lines of `inference.rs`, plus the hypothesis-test, budget and gap code. The cost at run time depends on the record's type; the dependency in the code is always there.

**Drawing a link watches for refutations.** `create_edge` records which statements the new link might attack before writing it, and reports afterwards which ones now read as refuted. That path reaches about 3,200 lines of `inference.rs`.

**The plainest write is still wide.** `set_requirement_lineage` changes one property. Its handler is 10 lines and it reaches about 2,590 lines in 25 library files: the graph type, the intent checks, the engine and its batch, paired-link upkeep, link guards that live in the reasoning code, time stamps, and the acting-agent lookup. `delete_edge`, at 780 lines, is the closest thing to the bare store path.

The common thread: rules that belong to one kind of record sit inside the general create, link and read functions, so every tool that uses those functions depends on all of the rules.

## 6. The skills and the starting tools

reflow2 serves 36 skill texts from inside the program. Matching tool names in those texts:

- **35 of the 36 skills name at least one tool outside the starting set.** Only the feedback-triage skill names starting tools alone.
- Together they name **106 different tools outside the starting set**. The most named: `answers` (18 skills), `documents` (14), `satisfies` (10), `genesis` (9), `constrains`, `reconcile_artifacts`, `add_constraint`, `snapshot_before_change` (8 each), `coverage_report`, `add_inference`, `reasoning_report` (7 each).
- **19 of those 106 are typed link tools that a starting tool already runs.** `draw_edges` takes a list of typed links and runs each one through that link tool's own body, checks included. It runs 30 link tools this way, 27 of them outside the starting set, and the skills name 19 of the 27 (among them `answers`, `documents`, `satisfies` and `constrains`). For those the skill text names something the starting set can do, under another name.
- Four starting tools are named by no skill: `design_identity`, `draw_edges`, `release_includes_all`, `set_requirement_lineage`.

In reflow2 this works because the short list keeps a tool that calls any other tool by name. Without that tool, a skill text that names an outside tool names something that cannot be called.

### Record types the starting tools can create

The starting set has no general create-a-record tool. Its constructors create **9 of the 28 record types**: requirement, capability, decision, verification, artifact, change event, design epoch, release and dated finding. It has no tool that creates any of the other 19, among them project, constraint, design rule, question, component, interface, flow, actor, environment, resource, contributor and reasoning step. (Links of any type can be drawn with `create_edge`.) Designs that hold those records can still be read and searched with the starting tools.

## 7. The tests

| | Library tests | Server tests |
|---|---:|---:|
| Test files | 264 | 262 |
| Tests | about 2,270 | about 1,275 |
| Tests written inside source files | 289 | 327 |
| How they drive the code | 249 files call `DesignGraph` methods directly | 208 files call handler methods on `ReflowService` inside the test process; 31 run the built program |

- The library's tests are written against `DesignGraph`'s methods, which are internal structure, not the tools' behaviour.
- The server's tests check behaviour, but most reach it by calling methods of the one service type, not through the protocol.
- By the tool names in each server test's own body: 395 tests name only starting tools, 274 mix starting and outside tools, 193 name only outside tools, and 413 name no tool. Counting each file's shared set-up code, only 245 use starting tools alone, because set-up commonly creates projects, components and contributors with outside tools.
- Every starting tool is named in at least one server test except `arrival_delta`.

This is a text match on names; it sorts the tests roughly and does not say what each test asserts.

## 8. What stands in the way of speed and scale, as seen in the source

Observed in the code. None of it was timed in this step.

| What | Where it bites |
|---|---|
| One lock per design; a write holds it for its whole call; long reads run on the worker threads holding it | Many people on one design at once |
| At most 8 designs open in a process by default; no limit on calls in flight | Many people on many designs at once |
| Every derived result is dropped on any write and rebuilt by full scan | Any report or check that follows a write |
| A prefix scan returns everything as one list; counting reads every value; the link-type filter runs after the scan although the key could do it | Every neighbour lookup, every count |
| Every open scans all records once and all links twice, and rebuilds the text index if the process did not close cleanly | Opening a design |
| A text-index commit on every write outside a batch, and before a search inside one (the constructors' near-match check does this) | Every constructor |
| A search does about 27 link scans for each hit (13 kinds of link, both directions, plus one for claims) | `search_design` |
| The acting-agent lookup scans every contributor on every call | Every call |
| The usage file is opened and appended on every call; each write re-reads its tail | Every call |
| The file export re-exports and re-hashes the whole design after each burst of writes | Designs that keep an exported copy |
| A fixed 50 MB text-writer buffer per open design; one shared 128 MiB RocksDB cache; one global mutex on a 10,000-entry read cache | Memory and contention with many open designs |

## 9. Questions this raises for step 3

These are for the module and interface design to answer. None is answered here. Questions 3, 4 and 5 were put to the owner the same day and answered after this look was written; flo2-core's design holds the answers.

1. **The four whole-design reports.** Half of what the starting tools reach comes from `loop_status`, `graph_report`, `detect_gaps` and `propagate_from`. Their behaviour is to be kept. Is the analysis behind them brought over as it is, or is each check brought over one at a time against its tests?
2. **Readings computed on read, and watches on write.** These are part of the tools' behaviour, so they stay. Where do rules that belong to one kind of record live, so that a plain read or write does not depend on all of them?
3. **Which skills are kept.** A tool joins the starting set only when a kept skill cannot run without it. 35 of 36 skills name outside tools, 106 in all. The list of kept skills has to come first.
4. **Records the starting tools cannot create.** Lossless import means all 28 record types and 71 link types are stored and read. Is creating the other 19 types in scope, through added tools, a general constructor, or not at all?
5. **Which tests become the acceptance checks.** The library's tests are tied to `DesignGraph`'s methods and will not carry over unchanged to a new structure. The server's tests carry over in meaning, but most call the service type directly and many set up with outside tools.
6. **The steps around every call.** Receipts, hints, deprecation notices, the usage file, per-client reply shapes and hub routing all change what a caller sees. Which of them are part of "each kept tool keeps its behaviour"?
7. **The store.** The existing seam is narrow (six operations) and the store folder is nearly free of upward references. The obstacles in section 8 sit mostly above it: the lock, the derived results, the scans, the index commits.
8. **Hosting.** One lock per design and 8 open designs per process is the starting point for the requirement to serve 100 people at once.
9. **Ways to start.** Which of the start-up branches does flo2-core need?

## Not established

- Any timing. This step read code; it measured no call.
- Exact reach. The low and high figures bound it; a compiler-based call graph would settle it.
- The reach of the steps around every call, as a line count.
- What each test asserts, and so exactly which tests are acceptance checks for the 44.
- Whether any handler lets go of the lock part-way through a long analysis.
- How often designs are reopened when hosted.
- The cost of argument handling inside the protocol library, and its connection time limits.
