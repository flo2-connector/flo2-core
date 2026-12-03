# flo2-core: modules and what each may use

**Status: the module list and the direction of use between modules were agreed by the owner on 2026-12-02.** It is
step 3 of the order of work, first pass: the modules, what each one is for, and which way the dependencies run. The
interface documents (one per boundary, listed in section 4) are proposals; each says in its own status line which
of its points the owner has agreed. No code exists.

Later on 2026-12-02 the owner settled five points the first interface documents raised. Four of them change entries
below (`schema`, `graph`, `views`, `tools`, `callpath`, `host`); no module was added and no "may use" list changed.
They are listed in section 5.

In step 4, the same day, the owner ruled on where reflow2's graph algorithms land (the `views` and `checks`
entries), on the wording of the `exchange` entry, and on which steps around a call are kept. Section 5 lists
these too.

It is built on [reflow2 as found](reflow2-as-found.md). Each choice below names the finding it answers.

## 1. The rules of the structure

Seven rules. Each is a response to something seen in reflow2 0.105.0.

| # | Rule | What it answers in reflow2 as found |
|---|---|---|
| 1 | **One crate per module, and a module uses only the modules its entry lists.** Cargo refuses a cycle between crates, so the compiler keeps the layers. | 59 of 124 library files call each other in one cycle (section 1). |
| 2 | **No type owns everything.** A tool is handed a read view or a write batch of one design and nothing wider. | `DesignGraph` owns 69% of the library; `ReflowService` owns all 200 tools (section 1). |
| 3 | **A rule about one kind of record lives with that kind**: its constructor, its status moves, its guards and what is worked out when it is read. | Rules for one kind sit inside the general create, link and read functions, so a plain read reaches 4,000 lines of reasoning code (section 5). |
| 4 | **Derived results are kept current from each committed batch's list of changes.** They are not thrown away on a write. | Any write drops every derived result; the next call rebuilds by full scan (section 2). |
| 5 | **A read works on a point-in-time view and holds nothing a writer waits on.** One writer per design at a time; a write is one batch, whole or not at all. | One lock per design, held by long reads on the worker threads (sections 2 and 8). |
| 6 | **Opening a design scans nothing.** One-time conversions of old data happen at import. | Every open scans all records once and all links twice (section 2). |
| 7 | **Each step around a call is its own stage**, and no stage scans records or touches a file on the calling thread. | The agent lookup scans every contributor and the usage file is opened on every call (section 3). |

Rules 4 to 7 are structure chosen so the speed limits can be met. Whether they are met is measured when building,
not claimed here.

## 2. The modules

Thirteen modules. An arrow reads "uses".

```mermaid
flowchart TB
  host["host: the protocol, the ways it runs, many designs in one process"]
  callpath["callpath: the steps around every call"]
  tools["tools: one handler per tool, and the tool list"]
  skills["skills: the kept skill texts"]
  hub["hub: working across designs"]
  checks["checks: the whole-design reports, one check per unit"]
  exchange["exchange: import and export"]
  kinds["kinds: one unit per kind of record"]
  views["views: derived results, kept current"]
  gr["graph: records and links of one design"]
  search["search: full-text search"]
  schema["schema: the record types and link types"]
  store["store: keyed storage and batches"]

  host --> callpath --> tools
  host --> hub
  tools --> skills
  tools --> hub
  tools --> checks
  tools --> exchange
  tools --> kinds
  hub --> checks
  hub --> exchange
  checks --> kinds
  checks --> views
  kinds --> views
  kinds --> search
  exchange --> gr
  views --> gr
  search --> gr
  search --> views
  gr --> schema
  gr --> store
```

Arrows a module has through another are left off the picture (for example `tools` also uses `graph`). The full
list is in each entry below.

### store

- **Job:** keep and return keyed values for one design, commit a batch whole or not at all, and give a
  point-in-time view to read from.
- **May use:** nothing.
- **Different from reflow2:** a scan returns a stream, not one list; a count does not read values; the link type is
  filtered by the key. Two backends to start: in memory (for tests) and RocksDB.
- **Draws from:** `foundation/store/`, which is already nearly a clean lower layer.

### schema

- **Job:** say what the 28 record types and 71 link types are, and check one record or link against them.
- **May use:** nothing.
- **Does the work for:** `describe_schema`.
- **Draws from:** the 11 schema files and their checks. The files are a copy taken at reflow2 0.105.0; a later
  change to reflow2's schema is brought across on purpose, as a recorded change.
- **Also holds:** the definition of a property's value. `graph` hands it on as part of a record, so a module that
  may use `graph` and not `schema` still reads values. Calendar arithmetic sits beside it and is handed on the
  same way (decided on 2026-12-03).

### graph

- **Job:** the records and links of one design: read one, list one type, write, link, delete, and the design's
  identity. It hands out a read view and a write batch, and on commit it gives out the batch's list of changes.
  It keeps which type each id has, as a key written with the record, so a record can be read by its id alone the
  instant a design opens.
- **May use:** `store`, `schema`.
- **Holds no rule about any one kind of record.** It offers a place for a kind to register its rules (see `kinds`).
- **Also offers:** the cleaning of hidden instructions out of incoming text, with the write batch, so that import
  (`exchange`) and the cleaning stage of the steps around a call (`callpath`) both reach it (decided on
  2026-12-03).
- **Does the work for:** `get_node`, `scan_nodes`, `create_node`, `create_nodes`, `create_edge`, `create_edges`,
  `delete_edge`, `delete_node`, `replace_text`, `design_identity`.
- **Draws from:** the storage half of `graph.rs` and `graph_read.rs`, paired-link upkeep.

### search

- **Job:** full-text search over the prose of records, kept in step with the store from each batch's list of
  changes.
- **May use:** `graph`, `views`.
- **Does the work for:** `search_design`.
- **Different from reflow2:** no index commit on every write; a hit's linked records come from `views`, not from
  about 27 link scans per hit.

### views

- **Job:** the results worked out from the records and kept current: each record's neighbours, counts beyond
  what a count of keys gives, and the centrality measure, which reflow2 also keeps as a derived result.
- **May use:** `graph`.
- **Answers:** rule 4.

### kinds

- **Job:** everything that is particular to one kind of record or link, one unit per kind. A unit holds the kind's
  constructor, its status moves, its guards (for example: intent moves only on the owner's word; the near-match
  check before a new record), and what is worked out when the record is read.
- **May use:** `graph`, `schema`, `views`, `search`.
- **Units, to start:** requirement, capability, decision, constraint and targets, verification, finding, artifact
  and checksums, change event and snapshot, epoch and release, question and answer, typed links and their review,
  claims and seats, project start.
- **Does the work for (33 tools):** `add_requirement`, `set_requirement_status`, `set_requirement_lineage`,
  `add_capability`, `set_capability_status`, `add_decision`, `set_decision_status`, `add_constraint`,
  `set_closure_criterion`, `set_quality_target`, `add_verification`, `set_verification_status`, `record_finding`,
  `add_artifact`, `link_artifact`, `set_artifact_checksums`, `add_change_event`, `snapshot_before_change`,
  `add_epoch`, `plan_epoch`, `add_release`, `release_includes_all`, `ask_question`, `answer_question`, `genesis`,
  `draw_edges`, `governed_by`, `realizes`, `authored_by`, `review_relations`, `claim_region`, `release_claim`,
  `mint_seat`.
- **Answers:** rule 3. `graph` compiles without `kinds`, and at run time only the rules of the kind being read or
  written are run.

### checks

- **Job:** the reports that read a whole design. Each check is its own unit that takes a read view and returns
  findings; a report is a named set of checks. The finding of communities, one of reflow2's graph algorithms,
  lives here with the report that uses it.
- **May use:** `graph`, `schema`, `views`, `kinds`.
- **Does the work for (12 tools):** `loop_status`, `graph_report`, `detect_gaps`, `gap_to_prompt`,
  `acknowledge_gaps`, `propagate_from`, `arrival_delta`, `closure_report`, `what_next`, `unclaimed_findings`,
  `reconcile_artifacts`, `open_questions`.
- **How reflow2's code comes over:** one check at a time, each against its own tests. Half of what the starting
  tools reach sits behind four of these tools, so this is where most of the brought-over code lands.

### exchange

- **Job:** bring a design in and write one out, without losing anything. One-time conversions of old data are done
  here.
- **May use:** `graph`, `schema`.
- **Does the work for:** `import_graph`, `export_graph`.
- **Why it is apart from `kinds`:** an import runs no kind's rules; what the schema faults is refused, as reflow2
  does.

### hub

- **Job:** working across designs: which designs a hub names and how each stands to it, sending a requirement or
  decision down to a part, a reference to a record in another design, and carrying a search or a change's spread
  from one member to the next.
- **May use:** `graph`, `views`, `kinds`, `checks`, `exchange`. It reaches another design only through a
  "find a design by its id" interface that `host` provides.
- **Does the work for:** `external_dependency`, `upstream_status`, `receive_from_design`, `send_to_design`, and the
  `member` argument that sends any tool to one member of a hub. `compose_and_analyse` (the composed check across
  three or more designs) is left out, on the owner's word of 2026-12-02.
- **Draws from:** in the server `service/view.rs`, `upstream.rs` and `service/far.rs`; in the library
  `depends.rs`, `flowdown.rs` and `crosslink.rs`. The handlers of its four tools are in `tools/built.rs` and
  `tools/capture.rs`. (Corrected on 2026-12-02: this line named `tools/exchange.rs`, which holds the handlers of
  import and export and of tools that are left out.) The table for every module is in
  [where reflow2's code goes](where-reflow2s-code-goes.md).

### skills

- **Job:** the fourteen kept skill texts and the opening instructions, as data.
- **May use:** nothing.
- **Does the work for:** `get_skill`, `get_instructions`.

### tools

- **Job:** one handler per tool: the tool's name, its published arguments, and the reply it builds. Handlers are
  short and grouped by family (read, write, link, report, across designs). It also holds the tool list.
- **May use:** every module above except `host` and `callpath`.
- **Also offers:** the one "put a design together" function: open the store, make the open design, register each
  kind's rules, attach the derived results and the text index. It is here because `tools` is the one module below
  `host` that may use all of those.
- **Does the work for:** `find_tools`.
- **Tool count:** 66 (the 44 starting tools, the seventeen, the delete tool, and the four hub tools).

### callpath

- **Job:** the steps around every call, as an ordered list of separate stages: send the call to another member of
  a hub when asked, check the arguments, work out who is calling, check they may write, open and commit the batch,
  cut a write's reply to a receipt, attach hints, hold the reply to its size limit.
- **May use:** `tools`, `hub`, `graph`, `kinds`.
- **Passes up to `host`:** the "put a design together" function that `tools` offers, so `host` can open a design
  without naming the modules a design is made of.
- **Which of reflow2's steps are kept:** a step is kept when an acceptance check depends on it. The steps no
  acceptance check depends on are listed for the owner in step 4, not carried over by default.

### host

- **Job:** speak the protocol through the official Rust SDK and run the program in its ways of starting. Hosted,
  it holds many designs in one process, opens and closes them, takes the caller's name from the gateway, and
  limits calls in flight.
- **May use:** `callpath`, `hub`, `store`. It opens a design through the "put a design together" function that
  `callpath` passes up; it does not use `graph`, `kinds`, `views` or `search`.
- **Ways to start, proposed:** serve one design over stdio; serve many designs over HTTP behind flo2.io; run one
  tool, an import or an export from the shell. reflow2 has more than a dozen.

### plugin packaging (not a crate)

- **Job:** the files that make flo2-core installable as a plugin, in Claude Code's plugin format and in the Agent
  Plugins spec. They name the built program and say how to start it.
- **Files, not code.** It is an item beside the thirteen crates, not a fourteenth: it uses no module and no
  module uses it.
- **Answers:** the requirement that flo2-core ships as a plugin in both formats.

## 3. What lies outside flo2-core, and where it meets it

| Outside | Meets flo2-core at | Through |
|---|---|---|
| A coding agent on a person's machine | `host` | the protocol over stdio |
| flo2.io's gateway, on behalf of a signed-in person | `host` | the protocol over HTTP; the gateway names the caller |
| A design exported from reflow2 | `exchange` | reflow2's export file |
| The files of the project a design describes | `kinds` (artifact and checksums) | checksums the caller sends, or files read locally |
| Another design of the same hub | `hub` | "find a design by its id", provided by `host` |
| A person installing the plugin | plugin packaging | the plugin files, which start `host` over stdio |

## 4. The boundaries, each to get one interface document

1. **Storage:** what `store` offers `graph`.
2. **Schema:** what `schema` offers `graph`, `kinds`, `checks` and `exchange`.
3. **Read view and write batch:** what `graph` offers every module above it.
4. **A kind's rules:** what a unit of `kinds` registers with `graph`, and when each is run.
5. **List of changes:** what `graph` gives `views` and `search` when a batch commits.
6. **A check:** what a unit of `checks` takes and returns.
7. **A tool:** what a handler in `tools` offers `callpath`.
8. **Find a design by its id:** what `host` offers `hub`.
9. **A session:** what `host` tells `callpath` about the caller and the connection.

And the three outward ones: the tools as a client sees them (names, arguments, replies), the import and export
file, and what the gateway sends.

## 5. Decided after the first pass, and not decided here

Settled by the owner on 2026-12-02, after the first four interface documents raised them:

| Point | Decided | Where it shows |
|---|---|---|
| Which module puts an open design together | `tools` offers one function; `callpath` passes it up to `host` | the `tools`, `callpath` and `host` entries; interface 3 |
| Where "which type has this id" lives | in `graph`, as a key written with the record | the `graph` and `views` entries; interface 3 |
| Where the schema files live | copied into flo2-core at reflow2 0.105.0; later changes come across on purpose | the `schema` entry; interface 2 |
| Where a property's value is defined | in `schema`, handed on by `graph`; no fourteenth crate | the `schema` entry; interface 2 |
| The near-match check inside a batch | the kind's rule also compares against the records the batch has made so far | interface 5; interface 4 when written |

Settled by the owner in step 4, later the same day:

| Point | Decided | Where it shows |
|---|---|---|
| Where reflow2's graph algorithms land | the finding of communities in `checks`, with the report that uses it; the centrality measure as a derived result in `views` | the `checks` and `views` entries |
| What an import does about a kind's rules | it runs none; what the schema faults is refused, as reflow2 does | the `exchange` entry; interface 11 |
| Which steps around a call are kept | the receipt, the reply-size limit, the cleaned-text note and hints are kept; lessons are not added to tool descriptions, to start; the notice of removal is not built until there is something to remove | interfaces 7 and 10; [the checks](checks.md), section 7 |
| How the 100-people-at-once requirement is measured | as one defined load, with its pass mark | [the checks](checks.md), section 5 |

Settled by the owner on 2026-12-03, after the table from reflow2's files to the modules raised them:

| Point | Decided | Where it shows |
|---|---|---|
| Where reflow2's two small helper files go | no fourteenth crate: calendar arithmetic in `schema`, beside the value of a property, handed on by `graph`; the cleaning of incoming text in `graph`, offered with the write batch | the `schema` and `graph` entries; interface 2; [where reflow2's code goes](where-reflow2s-code-goes.md), section 3.3 |
| The reports that compare the design with a saved copy, and reading a file that names a folder's design | not carried, to start; they go the way of the export file kept current | interface 11; [where reflow2's code goes](where-reflow2s-code-goes.md), section 3.5 |

Not decided here:

- The points each interface document lists as not decided.
- Whether the reasoning code is kept. Its list is made, with a recommendation
  ([the reasoning rules](reasoning-rules.md)).
- Whether `get_skill` and `describe_schema` carry a design's lessons
  ([where reflow2's code goes](where-reflow2s-code-goes.md), section 3.7).
- Which on-disk store is the lasting choice. The storage boundary is drawn so that it can be changed.
- Whether the usage file is kept. It waits on one answer ([the checks](checks.md), section 7).
- Speed limits for the tools added to the starting 44.
