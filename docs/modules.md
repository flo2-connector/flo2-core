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

On 2026-12-03 the owner settled seven more points (section 5, last table). Four more interface documents were
written with them (13 to 16, section 4), so that an allowed use between two modules has a document. No module was
added and no "may use" list changed.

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
  same way (decided on 2026-12-03). So is the hash an id is made with (decided on 2026-12-14): it is held once,
  where `checks` and `kinds` each held a copy.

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
- **No unit evaluates a line of reasoning** (decided on 2026-12-03: the evaluator is not carried, to start). The
  guards on a reasoning link and the note that a line is stored and not evaluated are kept here in the unit
  "typed links and their review", and the kept-record rule in the verification unit (decided on 2026-12-03;
  interface 4, section 9).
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
- **May use:** `graph`, `kinds`, `checks`, `exchange`. It reaches another design only through a
  "find a design by its id" interface that `host` provides.
- **Why `exchange` and `kinds`** (decided on 2026-12-04): it asks `exchange` for the content fingerprint of a
  design's export, which is how it tells whether a pinned design has moved; and it makes its own records
  through the kind's functions, as `checks` does, so the registered rules apply to every write. `views` was taken
  off this list on 2026-12-05, when `hub` was designed in detail and was found to ask nothing of it ([detailed design 9](detailed-design/09-hub.md),
  choice H6).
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
  short and grouped by the module that does their work (decided on 2026-12-05,
  [detailed design 11](detailed-design/11-tools.md)). It also holds the tool list.
- **May use:** every module above except `host` and `callpath`.
- **Also offers:** the one "put a design together" function: take the store `host` has opened (interface 7,
  section 3), make the open design, register each kind's rules, attach the derived results and the text index. It
  is here because `tools` is the one module below `host` that may use all of those.
- **Also holds:** the lookup of a design's lessons, for `get_skill` and for `describe_schema` asked about one
  tool (decided on 2026-12-03). It joins the fixed text from `skills` with the lessons it reads through `graph`,
  because `skills` may use nothing. The tool list carries no lessons.
- **Hands on to `callpath`:** the opening instructions, beside the tool list (decided on 2026-12-04).
  `callpath` answers a new connection with them and may not use `skills`.
- **Does the work for:** `find_tools`.
- **Tool count:** 66 (the 44 starting tools, the seventeen, the delete tool, and the four hub tools).

### callpath

- **Job:** the steps around every call, as an ordered list of separate stages: send the call to another member of
  a hub when asked, check the arguments, work out who is calling, check they may write, open and commit the batch,
  cut a write's reply to a receipt, attach hints, hold the reply to its size limit.
- **May use:** `tools`, `hub`, `graph`, `kinds`.
- **Also holds:** the table of hints already offered, for each design and each caller's seat, or its connection
  when it sends none (decided on 2026-12-03 and 2026-12-05). An entry is dropped when its batch ends, 25 calls or
  15 minutes as in reflow2, and the table has a fixed largest size: 4,096 entries, the one used longest ago going
  first when it is full (interface 7, section 8; [detailed design 12](detailed-design/12-callpath.md)).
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
- **Where it listens** (decided on 2026-12-04): hosted, only on the machine's own loopback address, unless the
  operator names another. That is what flo2.io does today, and it is what answers the requirement that only
  the gateway can reach flo2-core's port.
- **Ways to start** (decided on 2026-12-05, [detailed design 13](detailed-design/13-host.md)): serve one design
  over stdio; serve many designs over HTTP behind flo2.io; run one tool, an import or an export from the shell. A
  second session on the same design on one machine goes through a holder that the program starts itself and that
  only the person's account can reach (choice R7). reflow2 has more than a dozen.

### plugin packaging (not a crate)

- **Job:** the files that make flo2-core installable as a plugin, in Claude Code's plugin format and in the Agent
  Plugins spec. They name the built program and say how to start it.
- **Files, not code.** It is an item beside the thirteen crates, not a fourteenth: it uses no module and no
  module uses it.
- **Answers:** the requirement that flo2-core ships as a plugin in both formats.
- **What the files name** (decided on 2026-12-05, detailed design 13, choice R9): one server, the program
  `flo2-core` found on the PATH, started with no arguments, so its design is at `./.flo2/graph`. The program is
  installed beside the plugin by a script that checks its checksum; the plugin carries no program, skills or
  hooks.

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

Four more were added on 2026-12-03, after a count found sixteen allowed uses between two modules that no document
covered. The owner agreed that they be written. Each says in its status line that nothing in it is newly agreed.

13. **What a kind offers:** what `kinds` offers `tools`, `callpath`, `checks` and `hub` when they call it.
14. **Derived results:** what `views` offers `kinds`, `checks`, `search` and `tools` (`hub` taken off on 2026-12-05).
15. **Text search:** what `search` offers `kinds` and `tools`.
16. **The skill texts:** what `skills` offers `tools`.

These four cover twelve of the sixteen. One of the twelve, `hub` with `views`, was covered only by a line saying
that no document stated the use; on 2026-12-05, when `hub` was designed in detail, it was found unused and taken off
`hub`'s list. Four
more uses are a line in an existing document: `tools` with `store` (interface 1, section 1), `tools` with `hub`
(interface 8, section 1), `tools` with `exchange` and `hub` with `exchange` (interface 11, section 1, for
both). The last was settled by the owner on 2026-12-04 (section 5).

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
| The reasoning code | the shared evaluator is not carried, to start; the guards on a link, the small questions about a step and the kept-record rule are kept, in `kinds`; a read and an import each say that a line of reasoning is stored and not evaluated | the `kinds` entry; interfaces 4, 6, 10 and 11; [the reasoning rules](reasoning-rules.md), section 5 |
| Where a design's lessons are delivered | beside a skill's text in `get_skill`, and beside one tool's description when `describe_schema` is asked about that tool; the tool list stays without lessons | the `tools` entry; interface 10; [where reflow2's code goes](where-reflow2s-code-goes.md), section 3.7 |
| Where the kept reasoning parts sit | the note on a read is registered for every record type; the guards and the note sit in the unit "typed links and their review" and the kept-record rule in the verification unit, with no unit of their own | the `kinds` entry; interface 4, section 9 |
| The usage file, and the memory of hints already offered | the usage file is left out, to start; the memory is a table in the running program, for each design and each caller's seat | interface 7, section 8; [the checks](checks.md), section 7 |
| How the designs are moved from reflow2 | every design is imported from the shell, by a path; who runs it on the host is left until there is a program | interface 11, section 8 |
| Which tools the 100-at-once load calls | each tool's share is its share of real use, counted from flo2.io's call log | [the checks](checks.md), sections 5 and 12 |

Settled by the owner on 2026-12-03, later the same day:

| Point | Decided | Where it shows |
|---|---|---|
| The split of reads and writes in the 100-at-once load | the measured split, 43% reads and 57% writes, in place of 80% and 20% | [the checks](checks.md), section 5 |
| A tool whose share comes to less than one call in the run of the load | it is called once, so that all 66 are exercised | [the checks](checks.md), section 5 |
| The limits the run of the load starts from | flo2.io's present ones: 64 open designs, and 15 minutes unused. The lasting limits are still set from the run | [the checks](checks.md), sections 5 and 7; interface 8, section 8 |
| The table of hints already offered | `callpath` holds it; an entry is dropped when its batch ends (25 calls or 15 minutes, as in reflow2); the table has a fixed largest size, set on 2026-12-05 at 4,096 entries, the one used longest ago going first when it is full | the `callpath` entry; interface 7, section 8; [detailed design 12](detailed-design/12-callpath.md) |
| How a call across a hub's members stands to the limit on open designs | left open until `hub` is designed in detail | interface 8, section 8; [the checks](checks.md), section 12 |
| Identity and encryption at the two outward call interfaces | flo2-core asks for neither at either one; and a requirement was added that, hosted, only the gateway can reach flo2-core's port | interfaces 10 and 12; [the checks](checks.md), section 2, row 14 |
| The sixteen allowed uses with no document | four more interface documents (13 to 16), and a line in interfaces 1, 8 and 11 | section 4 |

Settled by the owner on 2026-12-04. Five points that the four new documents and the design's own checks had
raised were put to him, each with a recommendation, and he took each. No "may use" list is changed.

| Point | Settled as | Where it is written |
|---|---|---|
| Why `hub` may use `exchange` | it stays on the list: `hub` asks it for the content fingerprint of a design's export, to tell whether a pinned design has moved | interface 8, section 8; interface 11, section 1 |
| What `hub` asks of `kinds` | it makes its own records through the kind's constructor, as `checks` does | interface 13, section 2 |
| What `hub` asks of `views` | nothing; `views` taken off `hub`'s list (decided 2026-12-05) | [detailed design 9](detailed-design/09-hub.md), choice H6 |
| How the opening instructions reach a new connection | `tools` hands them on to `callpath`, beside the tool list | interface 16, section 2; interface 7, section 3 |
| Which module adds the lines of the opening text that are not fixed (found while carrying out the above, and put to the owner the same day) | `callpath`, from the session's facts | interface 16, section 6; interface 9, section 3 |
| Where a finding's steps are checked against the skill names | in the handler of `record_finding` in `tools`, before it calls the finding unit (decided 2026-12-05) | [detailed design 10](detailed-design/10-skills.md), choice S4 |
| What satisfies "hosted, only the gateway can reach flo2-core's port" | hosted, `host` listens only on the machine's own loopback address unless the operator names another | the `host` entry; interface 12, section 9 |
| The design's warning that every path between modules runs through `tools` | acknowledged as intended. The modules are linked into one program, so `tools` is not a point where a running system fails. It is the module most touched by any change, and that is watched as it grows | the design |

Not decided here:

- The points each interface document lists as not decided.
- Which on-disk store is the lasting choice. The storage boundary is drawn so that it can be changed.
- Speed limits for the tools added to the starting 44.
