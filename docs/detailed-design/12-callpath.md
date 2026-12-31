# Detailed design 12: `callpath`

**Status: agreed by the owner on 2026-12-05** ("yes, i agree with the six choices and the seven changes", to every
recommendation of section 4 and the changes of section 9). It is the twelfth of the thirteen detailed designs
([the order](README.md)). It says how `callpath` keeps [interface 9 (a session)](../interfaces/09-a-session.md),
its side of [interface 7 (a tool)](../interfaces/07-a-tool.md), and its part of
[interface 10 (the tools as a client sees them)](../interfaces/10-the-tools-as-a-client-sees-them.md), on top of
the eleven modules whose detailed designs were agreed ([1](01-store.md) to [11](11-tools.md)).

**Built:** `callpath` holds code, since build 1 of 8.

The caller the gateway names came with build 7. Built on 2026-12-22 (build 8, step 1): the finder, carried with the
call's facts and handed to the tools of `hub` (section 3, "The finder"); and (step 3) a call on a hub, aimed and run
on each design it names (section 3, "A call across a hub's members"); and (step 4) a change's spread carried into a
hub's other designs (section 3, "A change's spread carried on"); and (step 12) a call on a design that pins others, on
a person's own machine (section 3, "A design that pins others").

**Added on 2026-12-16.** A stage that is not reflow2's, stage 12: every write's reply says which open increment
is current and whether the write touched it (the increment "increments have teeth", step 3). It is designed here
and built with that step: section 3, "Stage 12: the increment a write was for". The six choices of section 4
and the seven changes of section 9 are as the owner agreed them on 2026-12-05, and this adds to neither.

It is built on those documents; on the `callpath` entry of the [module list](../modules.md); on interfaces
[3](../interfaces/03-read-view-and-write-batch.md), [4](../interfaces/04-a-kinds-rules.md),
[8](../interfaces/08-find-a-design-by-its-id.md), [12](../interfaces/12-what-the-gateway-sends.md),
[13](../interfaces/13-what-a-kind-offers.md) and [16](../interfaces/16-the-skill-texts.md); and on reflow2
0.105.0's source, read for this document: in `reflow2-mcp/src`, `service.rs` (`call_tool` and
`call_tool_unshaped`, the answer to a new connection, the listing, the checks of the writer and the acting
agent, the read-only refusal, the counts), `service/unit.rs` (the write unit of a call), `service/view.rs` (a call
across a hub's members), `service/far.rs`, `service/tracked.rs`, `arguments.rs`, `write_sanitize.rs`,
`receipt.rs`, `cues.rs`, `usage.rs`, `reply_budget.rs`, `caller.rs`, `handshake.rs`, `profile.rs`,
`tool_listing.rs`, `time_budget.rs`, `deprecation.rs`, `content_policy.rs` and `registry_http.rs`; and
reflow2-core's `attribution.rs`, `acting.rs`, `identity.rs` (seats) and `graph.rs` (finding a named contributor).

## 1. What `callpath` is for

The steps around every call, as a list of separate stages, and the answer a new connection gets. It is the only
module that sees a session. It decides what each fact of the session allows, and hands on only a narrowed part:
the caller's facts to a handler, the writer's facts to a batch, the finder to `hub` (interface 9, rule 6).

It provides interface 9 to `host`: the session's shape is declared here and `host` fills it in (decided
2026-12-02). With `tools` and `host` it provides interface 10. It uses `tools` (the list, the check of a call's
arguments, the handlers, the opening text, putting a design together), `hub` (where a call is aimed, and the
replies put together), `graph` (the view, the batch, the cleaning function) and `kinds` (checking the writer, and
crediting the writer). It passes "put a design together" up to `host` unchanged.

## 2. Its parts

One crate, `callpath`.

| File | Holds | Drawn from |
|---|---|---|
| `session.rs` | the session's shape: the facts said once for a connection and with every call, each with how it was established (interface 9); the three narrowed parts it hands on; and, since 2026-12-16, the connection's memory of the increment, handed with every call's facts: for each design the connection has written to, what it said it is working on and its count of writes outside the increments (section 3, "Stage 12: the increment a write was for") | the per-session fields of reflow2's service, and the per-call facts `call_tool` sets; `caller.rs` |
| `opening.rs` | the answer to a new connection: the program's name and version, the protocol versions answered, the opening text (the fixed part from `tools`, and the lines that vary) | `service.rs` `get_info` and `handshake_instructions`; `handshake.rs`; `caller.rs` `handshake_note` |
| `listing.rs` | the tool list in one of `tools`' two fixed forms, in the protocol's own types, both made once at start (choice P6) | `service.rs` `list_tools`; `service/view.rs` `declare_member`; `tool_listing.rs` |
| `stages.rs` | a call: the stages in order, each its own function, each handing the next what it found; stage 12 is one of them (added 2026-12-16), and reflow2 0.105.0 has no such stage | `service.rs` `call_tool`, `call_tool_unshaped` |
| `aim.rs` | stage 1: asks `hub` where the call is aimed, runs stages 4 to 9 on each design named, hands the replies to `hub` to put together, under one clock (choice P5); does the same on a person's own machine for the designs one pins (added 2026-12-22, build 8, step 12; `service/tracked.rs`); and carries a change's spread on through `hub`, before the handler runs (added 2026-12-22, build 8, step 4); and has `hub` read what the design's reasoning rests on in others, before that (added 2026-12-25) | `service/view.rs` `serve`, `route`, `on_one`; `service/far.rs` `carry_walk_on`, `far_readings` |
| `below.rs` | the trait `Below`: everything the stages ask of the modules below, in one place (added 2026-12-26; section 3, "What the stages ask of the modules below") | none: reflow2's service calls its core itself |
| `as_it_runs.rs` | `AsItRuns`, which answers `Below` with `tools`, `hub` and `kinds`, and what `host` opens a design with; the one file here that names an open design, a served tool or a function that reads one (added 2026-12-26) | none |
| `general.rs` | stage 2's own part: the general arguments taken out after `tools` has checked them (`member`, `echo`, `budget_chars`, `check_only`, `time_budget_ms`), each tool taking the ones its entry declares | `receipt.rs` (`echo`); `service.rs` |
| `clean.rs` | stage 3: `graph`'s cleaning function run over a write's text; an id that holds a hidden character refused; the cleaned-text note | `write_sanitize.rs` |
| `caller.rs` | stage 4: who is calling, as this way of running allows; for a write, the read-only refusal and `kinds`' check of the writer and the acting agent; the held-back hints read from the table | `caller.rs`; `service.rs` `writes_for_precheck`, `acting_agent_precheck`, `write_lock` |
| `batch.rs` | stages 5 and 7: a view, or a batch with the writer's facts and its wait (choice P1); then the writer's credit and the commit, or the discard | `service/unit.rs`; reflow2-core `attribution.rs` |
| `receipt.rs` | stage 8: a write's reply cut to a receipt, unless `echo` asks for the record | `receipt.rs` |
| `offered.rs` | stage 9, and the table of hints held back (choices P2, P3): at most three chosen by `tools`' ranks, the block at the end of the reply, their names in the notes | `cues.rs` |
| `size.rs` | stage 10: the hints block never pushes a reply over its size; through a hub, a reply over its size with what the hub adds is asked for again, smaller. As built it has no file of its own: the first is made with the block (`offered.rs`, below), and the second is `aim.rs`'s, which has what the hub adds | `cues.rs` `attach_block`; `service/view.rs` `within_budget` |
| `reply.rs` | a handler's answer, or a stage's refusal, made into the protocol's reply or error, in interface 10's shapes (choice P6) | `service.rs` `json_result`, `dyno_err` |
| `counts.rs` | each caller's counts of reads and writes on a connection | `service.rs` `count_call` |

```mermaid
flowchart TB
  hostm["host: a connection, a session, a call"]
  subgraph cp["callpath"]
    open["opening.rs and listing.rs"]
    once["stages 1 to 3, once: aim, check, clean"]
    each["stages 4 to 9, on each design named: caller, view or batch, handler, commit, receipt, hints"]
    last["stage 10, once: the size"]
    table["offered.rs: the hints held back"]
  end
  tl["tools: list, check, handlers, opening text"]
  hb["hub: where, and the replies put together"]
  gph["graph: view, batch, cleaning"]
  kd["kinds: check and credit the writer"]
  hostm --> open
  hostm --> once --> each --> last
  each --- table
  open --> tl
  once --> tl
  once --> hb
  each --> gph
  each --> kd
  each --> tl
  last --> hb
```

## 3. How each ask is carried out

### A connection opens

Asked by `host` with the connection's facts. The answer:

- **The program's name and version**: flo2-core's own. Read from flo2's source: flo2.io's gateway answers a
  connection with its own name, so this name is seen only on a person's own machine.
- **The protocol version**: the ones reflow2 0.105.0 answers (decided 2026-12-02), as its protocol library does
  by default: a client's own version is answered when it is one of the five known and still opens with a
  handshake; otherwise the newest with a handshake, 2025-11-25.
- **The opening text**: the fixed part, which `tools` hands over beside the list (decided 2026-12-04), and the
  lines that vary, in reflow2's words. A design held only in memory gets reflow2's warning that nothing is kept.
  Behind a gateway, reflow2's line naming the gateway; hosted with no gateway named, reflow2's line that the design
  is served for others without knowing who is calling; on a person's own machine, nothing. reflow2's line on
  whether the person's agent has a reminder at the end of a session is not carried: it is read from the settings
  of whoever runs the server, and `loop_status`'s same field was left out for that reason (detailed design 7,
  choice C4). Its line for a server that checks signed tokens is not carried (interface 12).

Nothing is written when a connection opens (choice P4). The client's name and version stay in the session while
the connection lasts.

### Listing the tools

One of `tools`' two fixed forms (choice L2): the hub's form when the design called is a hub and the call names
the members the caller may read (interface 12, section 3); the plain form otherwise. Both are made into the
protocol's types once at start. For a client on protocol 2026-07-28 or later, the two caching fields reflow2 adds,
with reflow2's values. There is no 44-tool listing (decided 2026-12-02).

### A call: the stages

Interface 7, section 4, in order. On a design that is not a hub, "each design" below is the one design.

| # | Stage | Here |
|---|---|---|
| 1 | Find the tool; ask `hub` where the call is aimed | A name the list does not hold is refused in reflow2's words. `hub` answers with an aim (interface 8): this design, one member, or every readable member, or a refusal |
| 2 | Check the arguments; take out the general ones | `tools` checks the arguments against the form it served, and decodes them; every fault comes back in one reply marked as an error. Then `general.rs` takes out the general arguments. A bad `echo` is refused in reflow2's words |
| 3 | Clean a write's text | Writes only, and not `import_graph`, which `exchange` cleans (decided 2026-12-03; built 2026-12-23, until when it stored a document as given). One walk with `graph`'s function. An id that holds a hidden character is refused, not cleaned, as reflow2 does, because cleaning it would name a different record. What was cleaned becomes the note attached at the end, at most 20 places, as reflow2 lists them |
| 4 | Who is calling; may they write | The caller's facts are built from the session: who the call writes for and how that was established, the acting agent only when the call or the gateway names it (decided 2026-12-02), the seat, the counts, the way of running, the owners as the host names them, the program's version, and the hints held back on this call, read from the table. For a write: served for reading only is refused; otherwise `kinds` checks the writer and the acting agent (section 9, change 3). A write with nobody named runs and credits nobody, as in reflow2; signing and settling intent are `kinds`' rules (interface 4) |
| 5 | A view, or a batch | A read gets a view, with the stop signal put around it. A write asks `graph` for an ordinary batch with the writer's facts and waits up to 10 seconds (choice P1). "Check only" gets a batch that is always discarded. `get_instructions`, `find_tools` and `mint_seat` need nothing of the design. `import_graph` is handed the open design for `exchange` (interface 7, rule 4) |
| 6 | Run the handler | Handed its decoded arguments, the view or the batch, the caller's facts, the size allowed for the reply and, for the four tools of `hub`, the finder; on a hub, `propagate_from` is handed its walk and what that was carried into, made before stage 5. The answer of a write goes through `tools` once more, with the batch it wrote in, which puts on it the numbers the write set off (`worked_out::said`, since 2026-12-31) and what it turned refuted (`now_refuted::said`; every write since 2026-12-25), and not that of a "check only", which writes nothing |
| 7 | Commit or discard | A reply to a call that says the session goes on to another increment is first asked of `tools` (`increment::refused`, since 2026-12-30), with the batch where it is to be kept and the design as it stands where it is not: when the one the session leaves is finished and not marked the batch is discarded and the call refused; `import_graph`, which has no batch here, is asked before its handler. Then, a reply on a batch: `kinds` credits the writer for the records the batch named, then the batch is committed. A failed credit fails the batch (interface 13). Anything else, and every "check only", is discarded |
| 8 | A write's receipt | A write's reply that is not an error, unless `echo` asks for the record: values over 200 characters given by their size, the fields at risk kept whole, and reflow2's note on how to get the record back |
| 9 | Hints | From the hints read off the finished reply, at most three, by `tools`' ranks as reflow2 chooses them, in a block of at most 600 characters at the end of the reply, their names in the notes under reflow2's name for them. None on a list, a refusal, or a reply already over its size. Then the table records what was offered and what this call acted on |
| 10 | Hold the reply to its size | The size is `budget_chars`, or 30,000 characters, as in reflow2. A handler holds its own reply to it (detailed design 11); this stage keeps the block from pushing it over. Through a hub, see below |

| 12 | The increment a write was for | A write that replied, after stage 8 and before stage 9. `tools` is asked what the reply says about the increment, with the tool's name, what the commit changed and what the session holds; the field `increment` is put on the reply. flo2-core's own, set out below (added 2026-12-16) |

reflow2's stage 11, a line about the call in a usage file, is not carried (decided 2026-12-03).

After the reply, the connection's counts move: each call once, refused or not, and an unknown tool as a read, as
reflow2 counts them.

### A call across a hub's members

Stages 1 to 3 run once, on the hub, against the hub's form of the list (choice P5). Stages 4 to 9 run on each
design `hub` names, with the same session facts (interface 8, rule 3): the member's own check of the writer, its
own view or batch, its own entry in the hints table. The owners the host named for the hub are not handed to a
member. `hub` puts the replies together (detailed design 9): a member that refused or failed becomes its part's
error, in reflow2's form. One clock covers the call, 25 seconds unless the tool is given a time, counted from when
the call arrived; members are held one at a time (choice H3).

Stage 10 runs once. When the call ran on the hub alone or on one member, the reply is measured with what the hub
adds (the marks on ids and the note). If that is over the size, the design is asked again with a smaller size,
at most four times, as reflow2 does. A read on every member is held to the size as one reply, and so is the list of
hits (choice H5).

**As built** (build 8, step 3, on 2026-12-22; `aim.rs`, with `stages.rs`):

- **Stage 1 is handed the call's facts**, for the finder among them says whether the design is a hub. `member` is
  taken out first, before the tool is looked for, as in reflow2, so it is never read as the tool's own argument;
  then the tool is found; then the arguments are walked once, on a hub alone, and `hub` says where. `prepare` takes
  the facts for this, and every caller of it hands them. A call refused for where it is aimed ran nowhere, and is
  not counted on the connection or for the hints, as in reflow2.
- **What stages 2 to 4 find is kept with the call (`Checked`), and is run on each design from a copy.** A call aimed
  at a member that is refused by them, for its arguments or a hidden character, is that member's to refuse: the
  member is found first, as in reflow2, so one that is not served here says so, and the ids in the refusal's words
  are marked.
- **On a member** the facts are the call's own but for two (`CallFacts::on_a_member`): the owners the gateway named
  are left out, and the finder says the design is no hub. The writer, the seat, the memory of the increment and the
  stop signal go with it. The finder still finds other designs, so a tool of `hub` that runs on a member reads the
  designs that member pins; the member and one such design are then held together, the most a call through a hub
  holds.
- **The clock of a read of every design** is `hub`'s (`hub::clock`), and each design's read is given the call's stop
  signal raised of itself too when the clock ends (`StopSignal::with_time`; interface 3), so a slow member cannot
  take the whole answer with it. Whether the time stopped a read is what the signal says of itself, and not how late
  the answer came. When the clock had ended before the hub's own turn, on a call that waited long, the hub is read
  all the same, as in reflow2: the design a call came to is always read.
- **Stage 10 through a hub** asks a design again from what it answered, and not from what it was asked, as reflow2
  does: a design lists whole rows, so its reply sits anywhere up to a row below what it was asked, and lowering the
  ask would spend that room and change nothing. A write is never asked again. `get_instructions`, the one tool of
  the 76 whose reply is a whole document unless a size is named, is held to one only then.
- **The reply of every design is one reply, and is held to one size** (since 2026-12-24; interface 8, section 3). Until
  then each design was given the whole size and nothing held what they came to, so flo2.io refused `graph_report`,
  `detect_gaps` and `loop_status` over a hub of twelve. The share of the size is not enough alone, for a report has a
  least size it does not go below. So it is done in two steps, and only on a reply that is over: `ask_for_a_share` asks
  each design that is over its share again, at the share less what the marks on its ids add, while the clock runs;
  then `tools::answer::budget::hold_every_design` holds the whole, by leaving out whole fields. A tool that takes no
  size, a document, and `propagate_from`, whose walk was carried over the hub once, are not asked again.
- **`host` is told once a call aimed at a member has run on it** (interface 8, section 3), so what it keeps beside
  the store follows an import, as it does for the design a call came to.

### What a design's reasoning rests on elsewhere

Built on 2026-12-25, in `aim.rs`, for each design a call runs on, before stage 5
([interface 8](../interfaces/08-find-a-design-by-its-id.md), section 3; [detailed design 9](09-hub.md), "A premise
another design holds"). `hub` is asked what the design's reasoning rests on in others, and the answer is kept in the call
(`Checked::beside`). For a write that may reach other designs, what its arguments name there is asked for too: one
pass over them, counted as stage 4's (interface 7, rule 11), and made for no read and no import. Every view and batch the stages
open on that design is given it: the handler's, and those of stage 12, which read the design as the write left it.
Nothing is asked for `describe_schema`, `find_tools`, `get_instructions`, `get_skill` and `search_design`, whose
replies say nothing of any reasoning.

A member is let go while the others are read, and found again; the design the call came to is `host`'s, and stays open.
What was read for a design is kept for the call, so a reply made again to fit its size reads nothing twice. A call to
every design reads under its clock; one aimed at a design has none, but for its walk.

### A change's spread carried on

Built on 2026-12-22 (build 8, step 4), in `aim.rs`. A call of `propagate_from` on a hub, aimed at any design of it
or at all, is carried on into the others ([interface 8](../interfaces/08-find-a-design-by-its-id.md), section 3;
[detailed design 9](09-hub.md), "Carrying a change's spread into other members", which says why it is carried here).
Before stage 5 on each design the call runs on:

1. The design's walk is made, by a function `tools` offers (`tools::on_checks::propagate::set_out`), which looks at
   the arguments by their names and walks none of them (interface 7, rule 11). It makes none for a change arriving
   from another design, nor for a call the handler refuses.
2. A member is let go, so that one is held at a time (choice H3). The walk is carried on through the call's finder
   (`hub::walk::carry_on`), one for the call, so the references a design keeps are read once whichever designs it runs
   on. Its clock is the call's to every design, or, for a call aimed at one, a clock of the same 25 seconds counted
   from when the call arrived; its stop signal is the call's, raised of itself when that clock ends.
3. The member is found again, and the stages run on it with what was found kept in the call (`Checked::carried`).
   The handler of a kind of its own (`Handler::ReadsCarried`) is handed it, and stage 10's asking again hands it the
   same.

A walk that fails on the design itself is that design's answer. In a call to every design the hub is answered even
when its walk has taken the clock to its end, and the members left are then named as not reached. The size of the
reply is measured without `increments_reached`, which is outside it (interface 10, section 11), so a reply through a
hub is held as reflow2 holds it on a design with open increments too.

### A design that pins others

Built on 2026-12-22 (build 8, step 12), in `aim.rs`, for a person's own machine, where a design that pins others stands in
for a hub, for reading only ([interface 8](../interfaces/08-find-a-design-by-its-id.md), section 3).

- **Stage 1** asks the finder for the pins only when they can matter: for a call that sent `member`, and for a read. A
  search with `tracked_designs: true` is over them all, and its other arguments are not looked at for a mark; any other
  read's arguments are walked once, their marks taken off, and `hub` says where. A write that sent no `member` is this
  design's, with its ids as they came, and its arguments are not walked. `export_graph` with a path counts as a write,
  for it writes a file.
- **A read aimed at a pinned design** runs the stages on the design the finder gives, held until its reply is marked, as
  on a hub's member, with its note. Its reply is not asked again for the note's sake, as in reflow2. The design is found
  before the arguments are judged, so one whose file is missing says so first.
- **A search over the pins** runs on this design, then on each pinned one whose export reads, one held at a time, at
  most 16. There is no clock, as in reflow2; a call that is stopped reads no more files. The list is held to no size of
  its own: each design's hits are held to the size the call named, as in reflow2.
- **Whatever runs on a pinned design runs for reading only** (`Checked::only_reading`): the session it is told of is
  read only, and it is served no file to write.
- **A write's links into pinned designs** are looked for in their exports at stage 4 (`hub::pins::links_to_nothing`),
  after the writer is checked and before the batch opens, so no other writer waits for a file. It looks at two of the
  arguments by their names, `links` and `related_to`, and walks nothing (interface 7, rule 11).

### The finder

Built on 2026-12-22 (build 8, step 1). `host` makes a finder for each call ([interface
8](../interfaces/08-find-a-design-by-its-id.md), section 2) and puts it among the call's facts, `CallFacts::finder`;
a call that is given none has the empty one. It gives an open design, so the stages can be run on a member as on any
design. Stage 6 hands it to the tools of `hub`, and to no other: `tools` marks those four with a handler of their
own kind (`Handler::ReadsAcross` and `Handler::WritesAcross`), so which tools may reach another design is held by
the type. What such a handler is handed is `CallFacts::others`, the same finder giving a read view in place of the
open design, with the call's stop signal around it (interface 9, rule 7). Each view keeps its design open until the
handler lets it go. Stages 5 to 7 are the same for every tool that reads, and for every tool that writes, whether or
not it is handed the finder. `propagate_from`, whose walk goes on into other designs, is not handed it: `callpath`
carries that walk itself (above).

Since step 3 of the same day stage 1 asks it whether the design is a hub, and who its members are, and the call's
stages run on each member it gives (above).

### Checking and crediting the writer

Both are asked of `kinds`. The check (section 9, change 3) reads one contributor by its id. If there is none, it
reads an actor by that id, for reflow2's words that the id is of the wrong kind. If a name was given in place of
an id, it finds the contributors by `name`, an indexed property, as detailed design 6 already lists, for
reflow2's hint. The acting agent is a contributor by its id, of the kind "automated agent". Nothing is scanned
(interface 9, section 8). The credit is asked once per batch, before the commit (interface 4).

### Waiting for a batch, and "busy"

`graph`'s batch waits up to the time it is given, then answers "busy" (interface 3, rule 4). `callpath` gives 10
seconds, or less if the stop signal is raised first (choice P1). The caller is then told, in a reply marked as an
error, that another write on this design held it for 10 seconds, that nothing was written, and to send the same
call again. `callpath` does not try again. A read never waits.

### The table of hints held back

reflow2 holds back six end-of-batch hints (`detect_gaps`, the detect-and-ask skill, `detect_defects`, the
check-health skill, `loop_status`, `governed_by`) from a caller who was offered one within its last 25 calls and
15 minutes and has not called it since. Here the same rule is kept in a table in the running program, shared by
every open design.

- **Key**: the design and the seat; or the design and the connection, when no seat is sent (choice P3).
- **What an entry holds**: how many calls the key has made on the design, and for each of the six, the call and
  the time it was last offered and whether a later call acted on it. Every call of the key counts, reads too, as
  reflow2 counts every line of a session. Calling the tool a hint names, or reading the skill it names, acts on
  it.
- **Size** (choice P2): at most 4,096 entries. An entry not used for 15 minutes holds nothing back and is dropped.
  When the table is full, the entry used longest ago goes first.
- **Locking**: one short lock, held only to read or change one entry, never across a handler.

**Built in build 6, step 4.** The table is `crates/callpath/src/offered.rs`; stage 9 runs in `stages.rs`, after
stages 8 and 12 and the cleaned-text note, and asks `tools` (`tools::hints`) for the hints the reply offers, read
off the reply as the handler built it and before the receipt cuts it, as reflow2 reads them, and for the block in
what is left of the reply's size (`budget_chars`, or 30,000 characters). The block is made in `tools` and not
here, since a hint to a skill says the size of its text and `callpath` may not use `skills`; `size.rs` has no file
of its own, as the room is worked out with the block. Four of reflow2's six end-of-batch hints are held, as
flo2-core keeps neither `detect_defects` nor the check-health skill. A connection is named by a number the session
handle takes when it is made (`session::Increments`), so the calls over one connection share one entry when no
seat is sent. reflow2 counts every call its session made, refused ones too (its usage file records each). A call
refused before a design is named for it (an unknown tool, an argument the tool does not take, a write served for
reading only) has no entry, so it is counted for its caller on the connection (`session::Counts`) and the entry of the
caller's next call over the same connection adds it to the 25; over another connection a seat's refusals are not
counted, as they were that connection's.

### Stage 12: the increment a write was for

Designed on 2026-12-16, with the third step of the increment "increments have teeth", and built with that step.
What a client sees of it, the argument `working_on` and the reply field `increment`, is
[interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11. This part says where it sits,
what it is handed, and exactly what it reads.

**Where it sits.** Every write's reply passes one place: the call path, between the handler's answer and the
reply's making. So the field is put on there, once, and no handler knows of it. It is a stage of its own, since a
stage does one thing (interface 7, rule 9): stage 8 cuts a reply and stage 9 offers what to call next, and this
is neither. It runs after stage 8, so the receipt never sees the field, and before stage 9. It runs for a tool
that writes whose handler answered with a reply, check-only calls included, and for nothing else. It can be left
out as stages 3 and 8 can (`Program::leaving_out`), and a reply made without it is the same reply less the one
field.

**The module list is kept as it stands.** `callpath` may use `tools`, `hub`, `graph` and `kinds`, and not
`checks`, where the readings of the open increments and of delivery are. So the stage asks one function of
`tools` (interface 7, section 3), as stage 2 asks `tools` to check the arguments, and `tools` asks `checks`.
`callpath` holds what is its own: the taking of the general argument, the list of changes of the commit it made,
the session's memory, and the putting of the field on the reply. The words of the field are `tools`', as the
words of a hint are. No "may use" list changes, and `kinds` has no part in it.

Since 2026-12-30 the stage hands on one view more: the design as the write found it, taken when the write's batch is
opened, before the handler runs. Nobody else writes while a batch is open, so it is what the write began from. Taking a
view copies nothing, and it is read only when the write moved planned work (interface 10, section 11, "Every write: what
`increment` says of work that is moved sooner"). A call that wrote nothing hands none.

**What each stage hands it.**

| From | What |
|---|---|
| Stage 2 | what the call sent for `working_on`: nothing (left out, or null), an id (spaces around it taken off), or "clear" (empty, or spaces only). It is taken out of the arguments by its name after `tools` has checked them, as `echo` is, so it reaches neither stage 3 nor the handler. One more take from the map; no pass over the arguments is added (interface 7, rule 11) |
| Stage 7 | what the write changed: the list of changes in the receipt of its commit (interface 5), which `callpath` dropped until now; or "nothing", for a commit that held no change, a check-only call and every discard; or "not read", for `import_graph`, whose commit is `exchange`'s, and for a list of more than 10,000 entries |
| The session | what it holds for this design (below), read at the start of the stage and written at its end |
| Stage 1 | the name of the tool the call ran (since 2026-12-16, with the fourth step of the increment): `tools` puts two members more in the field on `add_change_event`'s reply ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "A recorded change"). The stage hands the name on and reads nothing from it |

**What it does, in order.**

1. It takes a read view of the design, after the commit. With other sessions writing at the same moment the view
   may already hold a later commit than the call's own; the reading is of the design as it then stands.
2. It asks `tools` with the view, the tool's name, what the write changed, what the call sent and what the
   session holds.
3. It is answered the field, or nothing, and what the session holds from now on. It puts the field on the reply
   under `increment` and keeps what the session holds.

If the reading fails, the write has been committed and the call is not failed for it: the field then says so in
`not_read`, and what the session holds is left as it was. A stop signal raised after the commit is read the same
way.

**What it reads.** Nothing is scanned (interface 7, rule 10). Every read is through the view, so none makes a
writer wait. A write on a design with k open increments reads, outside its handler:

| When | What is read |
|---|---|
| Always | one ask of the index: the DesignEpoch records whose `status` reads `planned` (`status` is an indexed property). It copies out the k open increments, each with its name; and for each one narrow ask for the OBSOLETES links into it, since one that was withdrawn is not open (2026-12-24) |
| k is 0, and nothing was sent or is held | nothing more. The field is absent. This is the whole cost on a design with no open increment: one ask that finds nothing |
| An id was sent, or the session holds one, and it is not among the k | one record by that id, to say whether it is gone or which status it reads |
| The session said an increment that is among the k | nothing more: it is current as said |
| Otherwise, with k above 0 | for the line, when k is above 1: the time each of the k was made (one read each), and one ask for the PRECEDES links out of each epoch a chain of them reaches from an open increment, each epoch once ([detailed design 7](07-checks.md), "The current increment, and what a write touched"). Then, for each increment in the line up to and including the first that has unfinished work: one ask for the schedule links into it, one lookup of each scheduled item's type, and `checks`' reading of delivery for its items one by one, stopping at the first that is unfinished. An increment before the current one in the line is read whole, since every item of it has to be found delivered or withdrawn |
| The write changed something, k is above 0, and the list was read | an open increment the list names by its own id is touched with no read. Then, for each id the list names (each record entry's id, both ends of each link entry, each id once), until every one of the k is touched: four narrow asks for the links out of it, of the types SCHEDULED_FOR, REALIZES, VERIFIES and SATISFIES. For each record it realizes or verifies: two more, for that record's SCHEDULED_FOR and SATISFIES links. For each requirement reached by a SATISFIES link: one more, for its SCHEDULED_FOR links. Whether an increment found this way is open is read from the k already in hand. With one open increment the reading stops at the first id that touches it |
| The same, and the list names a change event: a ChangeEvent record created or changed, or a CHANGED link created or changed (since 2026-12-16, step 4) | before the ids are read, unless every one of the k is already touched by its own record: one narrow ask for each such event, for the CHANGED links out of it. Each record one ends at that is not among the ids already is then read as an id is, with the asks of the row above. On the call that first records a change they are all among the ids, so the cost is the one ask; on a revise of a change event it is that ask and the reading of each record the change is drawn to |

So the reads grow with the number of open increments, with the epochs their PRECEDES links lead to, with what is
scheduled for those up to the current one, with what the write itself named, and for a write that names a change
event with the records that change is drawn to, and never with the size of the design. The usual design, with a
handful of open increments and the current one first or second in the line, reads a few tens of stored items for a
write of one record. The longest reading is a design that keeps many open increments whose work is all delivered
ahead of the current one: each is read whole on every write, until it is marked arrived or closed, which
`loop_status` already asks for by listing it as done and not closed.

**What the stage reads for an accepted record** (2026-12-17). The seventh step of the increment puts one member more
in the field, `accepted_unscheduled`, on the reply of a write that left a requirement or an idea newly accepted and
scheduled for nothing ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every
write: what `increment` says of an accepted record"). The stage hands `tools` what it handed before, and `tools`
reads more only in the last of these four cases, where k is the number of open increments:

| When | What more is read |
|---|---|
| k is 0 | nothing: the field is absent, or holds only what is said of `working_on` |
| The list of changes shows no Requirement and no Decision made, or with its `status` changed | nothing: the list is in hand |
| It shows one, and shows it scheduled in the same commit for an open increment | nothing: that is a record the call placed with `scheduled_for`, and the list shows the link |
| It shows one that the commit did not schedule | the record, to see that it reads `accepted`, and for a Decision that its `kind` reads `exploratory`: one read, and no more for a record that is not both. Then, for a requirement nothing carries yet, six narrow asks: its SCHEDULED_FOR links, the links into it of the types SATISFIES, DECOMPOSES and CONCLUDES and of the type that withdraws, and its GOVERNED_BY links. For an idea that has become nothing yet, four: its SCHEDULED_FOR, EVOLVES_INTO and GOVERNED_BY links, and the links that withdraw it. For each capability or requirement that carries a requirement, and each record an idea became, one ask more for its schedule links, and one more for one that would carry, to say whether it is withdrawn; for each moment a schedule link names that is not one of the k, one record; and the readings of delivery and of landing only where something carries the record ([detailed design 7](07-checks.md), "What is accepted and scheduled for nothing") |

So a write that makes no requirement and no decision, and moves the status of none, reads what it read before; a
write that accepts and names its increment reads what it read before; a write that makes one, or moves its status,
and does not leave it newly accepted work reads one stored item more; and a write that accepts and names none reads
seven stored items more for a bare requirement and five for a bare idea, for each record it accepted. That grows
with what the write itself accepted and with what carries it, never with the size of the design. Nothing is scanned:
whether an accepted decision has withdrawn the record is read from the record's own links by the function `views`
moves its kept set forward with, not from the set, since building that set is a scan
([detailed design 4](04-views.md), section 3). `reads_do_not_grow.rs` makes three calls more on its design with open
increments, each at both sizes. Measured on 2026-12-17, the same at 1,000 and at 10,000 records: an accept that
names an increment reads 45 stored items in all, 34 of them outside its handler; an accept of a requirement that
names none reads 47, 39 of them outside; and an idea made accepted that names none reads 37, 31 of them outside. The
most any call reads outside its handler is still 40, by `replace_text`, which makes no record and moves no status
and so reads nothing more; that is over the 94 calls now measured, and the bound of 48 is kept. Of the 91 calls
measured before the step, set beside the same test run on the tree as it was (2026-12-17), 78 read what they read
and 13 read more outside the handler. Four read one stored item more: `add_decision` 15 to 16, `create_nodes` 28 to
29, `receive_from_design` 35 to 36 and `set_requirement_status` 37 to 38, each the one record the stage reads for a
requirement or a decision that a write made or moved and did not leave newly accepted work. Nine read two more,
`release_includes_all` 15 to 17 and eight calls of `replace_text` 33 to 35. They are made after the accept that
names its increment, which leaves the test's open increment one item more for the stage to read: with that one
accept taken out of the test they read 15 and 33, as before the step. In time, on the made-up design of the timing
run, a requirement accepted with no increment named took 0.013 to 0.015 s before the step and 0.015 to 0.017 s after
it, the reply grown from 1,602 bytes to 2,753 by the ask ([detailed design 7](07-checks.md) has the runs).

**One read the stage takes over from the next call** (found while building, 2026-12-16). A view finds once for
each of the store's key spaces whether it holds nothing there, at one key read, and every view of the same commit
shares what was found ([detailed design 3](03-graph.md)). The stage is the first to read the view a commit left,
so it pays that key for each key space it reads first, and the next call's handler, on the same commit, reads
that one less. A handler therefore reads the same or one stored item fewer with the stage in the path than with
it left out, never more, and `host`'s test of the two holds exactly that. The look itself is made by one reader
at a time since the same day: the text index's follower reads that view at the same moment on its own thread, and
before, each of the two could find the space not yet looked at and look, so the count of what a call reads moved
by one from run to run.

**What the stage reads for a function a write left built.** Designed on 2026-12-17 and built with the eighth step of
the increment, which puts one member more in the field, `built_with_no_requirement`, on the reply of a write that
left a function built with no requirement behind it
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every write: what `increment`
says of a function built with no requirement"). The stage hands `tools` what it handed before, and nothing of the
stage itself changes: `tools` asks `checks` with the view and the entries of the list of changes the stage already
hands over. With k open increments, the reading adds to the table above:


| When | What more is read |
|---|---|
| k is 0, a write that changed nothing, and a list that was not read | nothing: the reading is not made |
| The list shows no Capability made or with its `status` changed, no SATISFIES, OBSOLETES or HAS_TEMPORAL_FACT link deleted, no GOVERNED_BY link deleted that ran to the decision acknowledging its `from` end's finding, no Decision with its `status` changed, no TemporalFact with its `valid_to` or `fact_type` changed, and no INVALIDATES link made | nothing: the list is in hand. Which decision acknowledges a record's finding is told from the two ids |
| For each function the list shows that way | its record, by its id: one read. One that is no Capability, or is neither `realized` nor `verified`, is read no further |
| It is built | one narrow ask for the SATISFIES links out of it, stopped at the first |
| It has none | one narrow ask for the OBSOLETES links into it and one record for each link found; one ask of the index for the TemporalFact records whose `subject_id` is its id, and two narrow asks for the INVALIDATES and the OBSOLETES links into each open marker found; and one record by its id, the acknowledgement of its finding, and what withdrew it when it is there |
| For each Decision whose `status` changed | one narrow ask for the OBSOLETES links out of it, and each record one ends at is read as a function is; and, when the decision's id is an acknowledgement's, one narrow ask for the GOVERNED_BY links into it, and each record it governs whose finding it acknowledges is read as a function is |
| For each TemporalFact whose `valid_to` or `fact_type` changed, and each INVALIDATES link made | one record by its id, and the record its `subject_id` names is read as a function is |

So a write that makes no function and moves no function's status, deletes none of those links, moves no decision and
touches no deferral marker reads what it read before. A write that marks one function built reads one record and one
narrow ask more when a requirement is behind it, and one record, two narrow asks, one ask of the index and one
record more when none is. A write that deletes a requirement reads that much for each function the requirement stood
behind, which grows with the write's own list of changes and never with the size of the design. Nothing is scanned
(interface 7, rule 10): whether an accepted decision has withdrawn the function is read from the function's own
links by the function `views` moves its kept set forward with, since building that set is a scan
([detailed design 4](04-views.md), section 3); a deferral is asked of the index by the function's id, where the
check reads every marker; and the number of requirements the design holds is not read
([detailed design 7](07-checks.md), "A function built with no requirement behind it"). The bound on what a call
reads outside its handler stays at 48 stored items: the call that stands highest, `replace_text` at 40, replaces
words in the statement of a record that is no function, shows none of the entries above, and reads nothing more.
`reads_do_not_grow.rs` makes four calls more on its design with open increments, each at 1,000 and at 10,000
records, and holds each to the same number at both sizes and to the bound: `set_capability_status` to `realized` on
a function that satisfies a requirement, `delete_edge` of that function's last SATISFIES link,
`set_capability_status` to `verified` on the same function with nothing behind it, and `add_capability` making a
function `realized` with no `satisfies`. Measured on 2026-12-17, the same at 1,000 and at 10,000 records: the first
reads 43 stored items in all, 39 of them outside its handler; the second 31, 30 of them outside; the third 41, 37 of
them outside; and the fourth 31, all of them outside. Set beside the same test run on the tree without the step, the
first reads three stored items more, the function's record and the one link found with its key, and each of the
others one more, the function's record: an ask that finds nothing reads no stored item, and for a function with
nothing behind it and nothing setting it aside every ask after the record finds nothing. The most any call reads
outside its handler is still 40, by `replace_text`, over the 98 calls now measured, and none of the 94 calls
measured before the step reads more than it did. In time, on the made-up design of the timing run, a function made
built with no requirement named took 0.025 to 0.029 s before the step and 0.026 to 0.031 s after it, the reply grown
from 2,166 bytes to 2,676 by the member ([detailed design 7](07-checks.md) has the runs).


**Nothing is kept between writes, apart from the session's memory.** A kept answer to "which increment is
current" was looked at and left out. Every committed write moves the commit number, and whether a write changed
what is delivered cannot be told without reading what the reading of delivery reads: a check set to passed, a
file registered, a link drawn two records away from the item. So a kept answer would have to be thrown away at
every write, which is each time it would be used. A session that says its increment with `working_on` skips the
working-out, and that is the cheap way for a session that makes many writes on a design with many open
increments.

**The session's memory.** It is the session's, so it is the connection's (interface 9, rule 8): made empty by
`host` when the connection opens, handed with each call's facts, gone when the connection ends. It is not the
running program's and not a thread's: a program serving many connections keeps one for each.

- **Key**: the caller and the design's id. The caller is the seat the call sends, or the connection when it sends none,
  as in the table of hints (P3): a gateway sends the calls of many callers over one connection (since 2026-12-28;
  before, the key was the design alone, and on flo2.io what one caller said was applied to the others). A caller that
  reaches several designs, through a hub's members or hosted, has an entry for each.
- **What an entry holds**: the increment the session said, if it said one; the increment the count runs against;
  the count, none to three; whether the ask has been put since the count was last at none. The shape is
  `tools`', which works out the next entry from the last; `callpath` keeps it and does not look inside.
- **Size**: at most 1,024 entries for one connection; past that the entry written longest ago goes first. An entry
  is a seat, three ids and two small numbers, so at most about 0.3 MB. It was 64 while the key was the design alone; a
  hub of 24 designs with 40 callers over one connection has 960.
- **Locking**: one lock of the connection's own, held for the stage: from reading the entry to keeping the next
  one. Two writes of one connection on one design are therefore counted one after the other, in the order their
  stages run. The stage only reads the design, through a view, so the lock makes no writer wait and no other
  connection waits on it. It is never held across a handler.
- **A call made with `--call` from the shell** is handed an empty memory that is dropped with the call.

**Across a hub's members** (built 2026-12-22, build 8, step 3): the stage runs on each design the call is aimed at,
with stages 4 to 9, and `working_on` names an increment of the design aimed at. A write aimed at one member is
counted on that member's entry.

### Stage 12: what a write left unanswered

Built on 2026-12-17, with step 3 of the increment "a change leaves something owed". What a client sees of it, the
reply field `left_unanswered`, is [interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11.
It is not a stage of its own: it is the second thing stage 12 does, for the same writes and from the same list of
changes, so leaving stage 12 out leaves out both fields, and nothing more is handed to the stage for it.

**What it does.** After the field `increment` is put on, the stage takes a read view of the design and asks
`tools` (`left_unanswered::after_a_write`) with the view and what the write changed: the list of changes, or
"nothing", or "not read" for an import and a list of more than 10,000 entries. It is answered the field or
nothing, and puts the field on the reply under `left_unanswered`. No write fails here: the commit is made, and a
reading that fails is said in the field's `not_read`.

**What it reads, counted apart.** The reading holds to an allowance of its own, 96 stored items for the whole write
(`tools::left_unanswered::ALLOWANCE`), two of them kept back for the view's first looks, and makes no ask it cannot
afford. The call's trace counts it apart (`Trace::left_unanswered_reads`), beside what the handler read and what the
reading of the increment read, as what the reading took of its allowance: its own count, and not what the store read
while it ran, since the text index's follower reads the same commit on its own thread at the same moment and what it
reads would fall to one or the other as the threads ran. What a call reads less its handler and less this reading is
held to the bound, and this reading to the allowance (`crates/host/tests/reads_do_not_grow.rs`). A write that
changed no source's words reads nothing for it: the list of changes is in hand, and which properties are full text
is the schema's. Measured on 2026-12-17, the same at 1,000 and at 10,000 records: what the reading took of its
allowance is at most 12, by `create_nodes` making five requirements, then 11 by `replace_text` on a requirement with
one function and three files behind it; `replace_text` on a requirement with nothing behind it takes 4,
`add_requirement` 4, and each other write that changed a source's words or standing 3 to 5. Less the reading,
`replace_text` on a requirement with nothing behind it reads 33 outside its handler and with three files behind it
35. In time, release build, two runs, on the made-up design of the timing run: `replace_text` on a requirement 0.003
and 0.003 s, within its limit of 1 s, and `add_requirement` making a requirement 0.024 and 0.021 s.

**The bound, by the records a call writes** (2026-12-17). The trace counts the records the commit made, changed or
deleted, from its list of changes (`Trace::records_written`). A call may read outside its handler, less stage 12's
reading, at most 48 stored items for the first record its commit makes, changes or deletes and 8 more for each
further one, the records counted from its list of changes. Reads still never grow with the design, only with how
many records the caller asked to write; lowering the cost of each further record belongs to the planned limit fix on
large writes. Measured on 2026-12-17, the same at 1,000 and at 10,000 records
(`crates/host/tests/reads_do_not_grow.rs`): `create_nodes` making 1, 2, 5 and 10 requirements reads 31, 36, 51 and
76 outside its handler, 5 for each further record; making a mix of a requirement, a function and files, 31, 36, 48
and 68, 4 to 5 for each; and `set_artifact_checksums` accepting 1, 2, 5 and 10 files, whose list of changes names
two records for each file, reads 43, 58, 103 and 178 for 2, 4, 10 and 20 records, 7.5 for each. So 8, the smallest
whole number that holds a write of any size at 7.5 for each further record: 7 holds every call measured, but not an
accept of 14 files or more.

### Stage 12: a function no module delivers

Built on 2026-12-18, with step 7 of the increment "a change leaves something owed". What a client sees of it, the
reply field `with_no_module`, is [interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11.
It is the third thing stage 12 does, for the same writes and from the same list of changes, so leaving stage 12 out
leaves out all three fields, and nothing more is handed to the stage for it.

**What it does.** After `left_unanswered`, the stage takes a read view of the design and asks `tools`
(`with_no_module::after_a_write`) with the view and what the write changed. It is answered the field or nothing,
and puts the field on the reply under `with_no_module`. An import and a list of more than 10,000 entries are
answered nothing. No write fails here: a reading that fails is said in the field's `not_read`.

**What it reads, within the bound.** Unlike `left_unanswered`, its reading is not counted apart: what it reads is
part of what a call reads outside its handler, held to 48 stored items for the first record a commit makes, changes
or deletes and 8 for each further one (`crates/host/tests/reads_do_not_grow.rs`). It reads a fixed number for each
function the write made or took a module from, and two at most once (detailed design 7, "A function no module
delivers"). Measured on 2026-12-18. The reading itself reads 2 stored items for a write that made one function with
no module and 2 for one that made seven, counted at the store on the small designs of
`a_function_with_no_module.rs`: an acknowledgement that is not there costs nothing, and whether the design holds a
module costs two. Outside the handler, the same at 1,000 and at 10,000 records (`reads_do_not_grow.rs`),
`add_capability` making a function with no module reads 35, and with its module 35; `delete_edge` taking a
function's one module reads 35; `create_nodes` making 1, 2, 5 and 10 functions with none reads 35, 40, 55 and 80, 5
for each further record, within 8; and a mix of a requirement, a function and files reads 31, 38, 50 and 70 where it
read 31, 36, 48 and 68 before the field, two more wherever a function is made with no module. Over the 128 calls
measured, the call nearest its bound is still `set_capability_status`, 39 of 48. In time, release build, one run on
the made-up design of the timing run (9,636 records, `tool_timing.rs`): `add_capability` making a function with no
module, its reply naming it, 0.068 s, within the limit of 1 second the owner gave the tool that day, as the other
writes have (docs/checks.md, section 5).

### Stage 12: what may belong to a design below

Built on 2026-12-28, with part 3 of the increment "a thing is written once in the design it is about": the reply field
`may_belong_lower` ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11). After `with_no_module`, the
stage asks `tools` (`may_belong_lower::after_a_write`) with a view and what the write changed, and puts what it answers on the
reply. It is read within the bound on what a call reads outside its handler: nothing for a write that made no requirement,
decision or finding, and one ask of an index in a design that pins no other.

### After the stages: what another design holds already

Built on 2026-12-28, with part 2 of the increment "a thing is written once in the design it is about". What a client sees of it,
the reply field `held_elsewhere`, is [interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11.

It is not a part of stage 12, because the stages run on one design and this asks the others. The stages tell what the write made
(`run_on_telling`, from the commit's list of changes, nothing read). `aim.rs`, which holds the finder, then reads those records
in the design they were made in, lets it go, asks `hub::twice::held_elsewhere`, and puts the field on the reply. A write that
made no requirement, decision or function reads nothing for it. It is left out with stage 12, so a comparison with reflow2 that
leaves that stage out sees the reply as it was.

### What a handler is handed of the session's increment

Built on 2026-12-16, with the sixth step of the increment "increments have teeth". `what_next`'s reply names the
current increment and what is next in it ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md),
section 11, "`what_next`: the reply field `current_increment`"), and the current increment is the one the session
said, while that is open. `what_next` reads, so stage 12 does not run for it, and before this step nothing a handler
is handed said what the session said.

**What was added.** When the caller's facts are built for the handler (stage 4, in its part that has the design,
where the seat is put among them), one fact more is put there: the open increment the session said it is working on,
for the design the call is on, if the connection's memory holds one for that caller and design (`Increments::said_for`, read in
`run_traced`). It is handed on every call, to a tool that reads and to one that writes, as the seat is;
`what_next`'s handler is the one that reads it.

- **It is read and not changed.** The entry for the design is looked up under the connection's lock and the id it
  holds is copied out. The entry is left where it is in the memory's order, so a read does not make a design the one
  written to last, and no count is moved. Stage 12 stays the one place that changes what a session holds.
- **`callpath` still does not look inside an entry.** `tools` offers what an entry holds of this, the id the session
  said ([detailed design 11](11-tools.md), "A second added field on a read"), as it works out the next entry from
  the last.
- **It is the session's word as it stands when the call arrives.** A write's own `working_on` is taken at its stage
  12, after its handler ran, so a write's handler is handed what the session said before the call. No handler of a
  write reads it.
- **It is not the argument.** `working_on` is taken out of a write's arguments at stage 2 as before, reaches no
  handler and is not cleaned. What is handed is what the session holds once an earlier write's `working_on` was
  taken: an id that named an open increment on that call.
- **An increment that is no longer open is handed all the same.** Whether it still reads `planned` is `checks`' to
  read, in the one working-out of the current increment. The handler says what became of it, in the sentence a write
  says, and since nothing here is changed by a read it is handed again on the next one: it is said on every read
  until the session's next write, whose stage 12 says it once and lets it go.
- **What it reads.** Nothing of the store: one short lock of the connection's own, held to copy one id out, never
  across a handler.
- **A call made with `--call` from the shell** is handed an empty memory, so it is handed no increment.

**Its tests**, in `host`'s tests, which go through the call path (`the_current_increment.rs`, five tests more): what
a connection says with `working_on` on a write is the increment `what_next` answers inside on that connection, named
as the write's own reply named it, while another connection on the same design, a call handed no memory and a call
through the shell are answered with the one worked out; a `what_next` between two writes outside the increments
moves no count, and the third write is still the one that is asked; a session whose increment arrived is answered by
`what_next` with the one worked out and with `no_longer`, however often it asks, its next write says the same
sentence, once, and no read after that says it; an increment one connection named and a second connection closed is
said on the first connection's `what_next`, which reads `by: worked_out`, and not on the second's; one connection on
two designs is answered for each apart; and the export and `loop_status` are the same before and after `what_next`
is asked, so nothing is stored. The most any call reads outside its handler is what it was before the fact was
handed: 40 stored items, of the 48 allowed, over the 91 calls `reads_do_not_grow.rs` measured then.

**This session's own seat (added on 2026-12-21, build 7 of 8, step 6).** In the same part of stage 4, two facts more
are put among the caller's facts for `claim_region`'s handler ([interface 9](../interfaces/09-a-session.md), section
2). The first is this session's own seat, made once for each connection from the machine's name, the process's
number and the connection's number (`Increments::connection`), as reflow2 makes one for each session; none when the
protocol version settled is 2026-07-28 or later, which keeps no session (reflow2's `identity_is_per_request`, read
in stage 1 from the connection). The second is how to ask whether a seat the program made for a connection is held
still: `callpath` keeps a register of those seats in the running program, never written, each held while a handle on
its connection lasts and let go when the last goes, as reflow2's register of its sessions' seats is kept
(`session::hold_seat`, `session::seat_held`). A claim carries the seat the call passes, else the session's own,
never the one the gateway names, as in reflow2; a seat this program made reads `live` while its connection lasts and
`gone` after (`crates/host/tests/the_stages.rs::with_no_seat_named_each_connection_claims_under_its_own`).

### The stop signal, and the time a call may take

The stop signal comes in the session: it is raised when the client cancels, the connection drops, or the call's
time is over. `callpath` puts it around the view or the batch before the handler runs (interface 9, rule 7). The
times are reflow2's, to start: `loop_status` 20 seconds unless it is given `time_budget_ms`; a call across a
hub's members 25 seconds. No other call has a time of its own until the measurement of interface 12, section 6,
sets one. Each clock starts when the call arrived.

Built on 2026-12-20, with build 6's checks. The signal is a field of the call's facts, `CallFacts::stop`, of the
type `callpath::session::Stop`, which `host` raises and `callpath` hands to `graph`. Stage 5 puts it around a
read's view (`View::with_stop`) and around a write's batch, which puts it around the view the batch writes over
too (`Batch::set_stop`). After the handler, a write whose signal is raised is discarded before the writer's credit
and the commit, and answered with an internal failure saying it was stopped and nothing was written; rmcp sends no
answer to a cancelled call, so no client reads it. A signal raised after the commit changes nothing (stage 12, as
said above). An import is handed the open design and opens its batch in `exchange`, so stage 5 hands it the
signal too, as the fourth argument of `tools::served::Handler::Imports`; `tools` puts it in
`exchange::ImportOptions::stop`, and `exchange::import` puts it around the import batch and the view it writes
over, looks at it before each record and link of the file (a record is read by its id, and a point read does not
look at the signal), and, raised before the commit, lets the batch go and ends with `GraphError::Stopped`, which
stage 5 answers in the words of a stopped write. A check stopped the same way ends the same way.

Root cause of what was missing until then: interface 9 listed the stop signal among the facts said with every call,
and rule 7 had `callpath` put it around the view or the batch, but the facts' type held no signal, stage 5 took
`design.view()` and `design.batch(...)` bare, `graph` kept `Batch::set_stop` private with nothing calling it, and
`host` never read the cancellation rmcp gives each call. The pieces had been built at `graph`'s level and in the
checks (`crates/tools/tests/a_stopped_check_and_a_commit_during_a_report.rs`), and the wiring had been left for
hosting in build 7 (`crates/host/src/stopping.rs`), while a cancellation on a person's own machine is rmcp's from
build 1. A cancelled read therefore read on to its end, and a cancelled write committed with its answer dropped.

### Putting a design together

`tools`' function, passed up to `host` unchanged (interface 7, section 3).

### What the stages ask of the modules below

Added on 2026-12-26, so that `callpath` is tested with nothing real below it (the owner's requirement of 2026-12-23).
No client sees a difference: every reply is as it was.

The stages hold what is `callpath`'s own: the order, what each fact of the session allows, one batch committed or let go
once, one design held at a time, one clock. What they need done by another module they ask through two traits:

- **`tools::served::Opened`, an open design.** It says what a view, a batch, the derived results and the text index are,
  and offers a view under a stop signal, a batch with the writer's facts, the commit and the letting go. `tools` declares
  it, since a handler is handed those four things, and answers it for the design it puts together.
- **`below::Below`, everything else.** The served tools and the words for a name none of them has; the check and the credit
  of the writer; the fields a write's reply carries; and `hub`'s ask of what a design's reasoning rests on elsewhere, its
  walks through a change's spread, and its marks on another design's reply.

`Program` is generic over `Below`, and stands for `Program<AsItRuns>` where nothing else is said, so `host` writes what it
wrote. `Program::new` and `Program::leaving_out` make that one; `Program::over` makes the call path over any other answer.

`as_it_runs.rs` is the joining file: each of its functions hands an ask on in one expression and decides nothing, so there
is nothing in it that a test with nothing real below would have had to see. `crates/host/tests/tested_alone.rs` reads it for
a branch, a loop or a second statement and fails on one, and fails when another file of `callpath`, or a test of `callpath`
alone, names what it makes. The checks over the real modules (section 8) hold the joining itself.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| P1 | How long a write waits for the design, and whether `callpath` tries again (interfaces 3 and 7, not decided) | reflow2's way: wait with no limit, never "busy", never again; wait until the stop signal; a fixed wait, then "busy"; a fixed wait and one more try | **Wait up to 10 seconds, then answer "busy". Never try again inside.** The answer is a reply marked as an error, the shape reflow2 gives every refusal before anything ran | reflow2 waits with no limit, so behind flo2.io a write stuck behind a long one ends at the gateway's 30-second limit with no word from the design. A wait well under that always answers, and says what happened. 10 seconds is ten writes at the agreed one-second limit. At the agreed load (20 calls a second over 25 designs, 57% of them writes) a design sees about one write every two seconds, so a wait is rare and short. Trying again is a longer wait under another name; the caller can send the call again, and the reply tells it to. The number is checked by the load run |
| P2 | The largest size of the hints table, and which entry goes first when it is full (module list and interface 7: set here) | a fixed number for each open design; one table for the program with a fixed number of entries | **One table, at most 4,096 entries. An entry unused for 15 minutes is dropped; when full, the entry used longest ago goes first** | After 15 minutes unused an entry holds nothing back (reflow2's own window), so dropping it changes nothing a caller sees. The load run has 100 callers; 4,096 is forty times that. A table per design would multiply by the 64 designs open at once. Losing an entry is what a restart does, which was accepted on 2026-12-03: a hint may be offered once more. At most about 1.2 MB |
| P3 | Whose memory of hints a caller that sends no seat has | each hint each time, as written on 2026-12-03; the connection stands in for the seat | **The connection, when no seat is sent** | On a person's own machine nothing sends a seat, so under the 2026-12-03 wording every local caller is offered every end-of-batch hint on every write. reflow2 holds them back there: one program, one session, one seat. A connection is one caller's (interface 9, rule 8). Hosted, flo2.io sends a seat and nothing changes. A client that makes each call on its own connection (protocol 2026-07-28) is offered each hint each time, as the 2026-12-03 wording says. It changes a decided sentence in three documents (section 9, change 5) |
| P4 | Whether the client's name is recorded when a connection opens (interface 9, not decided) | as reflow2: a file beside the store and a line in the usage file; kept in the session only; kept in the session and handed to handlers | **Kept in the session while the connection lasts, written nowhere, and handed to no handler** | Read from reflow2's source: the file and the line are read by `usage_report`, which is not one of the 66. Otherwise the client's name chose a reply's shape (not carried, 2026-12-02) and guessed the acting agent (dropped, 2026-12-02). No handler of the 66 reads it. Hosted, reflow2 writes that file on the server's disk beside each design. Interface 7 lists it among the caller's facts; it comes out (section 9, change 6) |
| P5 | Which stages run once and which on each design, in a call across a hub's members | reflow2's way: the whole call again on a fresh session of each member; stages 1 to 3 once, 4 to 9 on each design with the same session, 10 once | **1 to 3 once, 4 to 9 on each design, 10 once** | Once the member's mark is taken off, the arguments are the same on every design, so checking and cleaning them again finds nothing new (interface 7, rule 11: each stage reads the arguments once). The writer's check, the view or batch and the hints are each design's own (interface 8, rule 3). reflow2's fresh session makes a member's `loop_status` say "not counted", and leaves a call aimed at one member uncounted on the hub's connection. Here the counts are the connection's: a named difference in `loop_status`'s `counted` through a hub |
| P6 | Where the replies are made into the protocol's types (choice L7 put the protocol's SDK in `callpath` and `host` only) | `callpath` answers in the SDK's types and `host` carries them; `callpath` answers in types of its own and `host` turns them into the SDK's | **`callpath` answers in the SDK's types; `host` carries them and holds the connections** | Stages 9 and 10, and the replies `hub` puts together, measure and shape what the client receives: the notes, the block, the size. Done on the SDK's own reply, what is measured is what is sent; turned later, the measuring would be of a copy. `host` stays the only module with the transport, the sessions and the gateway; `callpath` uses only the SDK's message types. Both crates name the SDK, which L7 already accepted |

## 5. Failures

Interface 7, section 6, and interface 9, section 5, with the shapes of interface 10 and reflow2's words:

| Failure | Stage | Shape | What it carries |
|---|---|---|---|
| The tool is not known | 1 | protocol error, bad arguments | reflow2's words, naming `find_tools` |
| Aimed at two designs, or at a design that is not a readable member | 1 | protocol error, bad arguments | reflow2's words ("REFUSED, and nothing ran: …") |
| `member` sent to a design that is not a hub | 1 | reply marked as an error | reflow2's words |
| The arguments do not fit | 2 | reply marked as an error | every fault, in reflow2's template |
| `echo` is not one of its values | 2 | reply marked as an error | reflow2's words |
| An id holds a hidden character | 3 | reply marked as an error | reflow2's words, naming the place |
| A write on a design served for reading only | 4 | protocol error, bad request | reflow2's words |
| The writer or the acting agent cannot be recorded | 4 | reply marked as an error | reflow2's words: who, why, and that nothing was written |
| Busy | 5 | reply marked as an error | how long was waited; nothing was written; send the call again (P1) |
| Stopped | any read | as each tool reports it | `loop_status` and a call across members name what they did not reach, as in reflow2 |
| The handler refused, found its arguments make no sense, or met a failure | 6 | protocol error | the handler's words, unchanged (detailed design 11) |
| The credit failed | 7 | protocol error, internal failure | the failure; nothing was written |
| The commit failed | 7 | protocol error, internal failure | reflow2's words: the call succeeded, nothing was written, send it again |
| The increment could not be read after the commit | 12 | none: the reply is the write's own, not marked as an error | the field `increment` holds `not_read` with the failure; the write stands (added 2026-12-16) |

## 6. Threads, memory and disk

- **Threads:** none of its own. A call runs on the task `host` gives it. A call across members asks them one after
  another, on the same task, under one clock.
- **Waiting:** for a batch only, up to 10 seconds (P1); and for the table's short lock, never held across a
  handler. Never on a file. Stage 12 holds the connection's own lock while it reads through a view, which no
  writer and no other connection waits on.
- **Memory:** the hints table, at most about 1.2 MB (P2); the two forms of the list in the protocol's types, made
  once. For each connection, its session, and in it the memory of the increment: at most 1,024 entries, each a
  seat, three ids and two small numbers (stage 12). For each call, its arguments, its view or batch, and its reply.
- **Disk:** none. No file is opened, read or written (P4; stage 11 not carried).
- **Set by measurement:** the 10-second wait (P1) and the 4,096 entries (P2), with the load run; a time for every
  call (interface 12, section 6).

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| `service.rs` `call_tool` and `call_tool_unshaped` (75 and 435 lines) | `stages.rs`, as separate stages |
| `profile.rs`: the tool that calls another, and the 44-tool listing | not carried (decided 2026-12-02) |
| `content_policy.rs`: a reply shaped by the client's name | not carried (decided 2026-12-02) |
| `service/tracked.rs`: a design pinned by its export file, read for a call; a copy of every call's arguments | kept on a person's own machine since 2026-12-22 (build 8, step 12, on the owner's word of that day; not carried until then), in `aim.rs`: the file is read behind the finder, by `host`. The copy of the arguments is not made |
| `deprecation.rs`: on every call a copy of the arguments, walked up to 18 times after the reply | not carried until there is something to remove (decided 2026-12-02); when it is built it walks the arguments once (interface 7, rule 11) |
| `arguments.rs`: the check | `tools`' (detailed design 11); stage 2 asks for it |
| `receipt.rs`: `echo` and cutting a reply | `general.rs` and `receipt.rs` |
| `write_sanitize.rs` | the function is `graph`'s (detailed design 3); `clean.rs` runs it |
| `caller.rs`: four ways a caller is known | three: a person's own machine, hosted behind a gateway, hosted with none. The signed token is not carried (interface 12) |
| `service.rs` `effective_acting_agent`: every contributor scanned for the client's name, on every call | not carried (decided 2026-12-02) |
| `service.rs` `writes_for_precheck`, `acting_agent_precheck`; reflow2-core `require_contributor` | `kinds`' check of the writer (section 9, change 3), asked by `caller.rs`; the name hint read by an index, not a scan |
| `service/unit.rs`: the lock taken at a handler's first write, with no limit on the wait | `batch.rs`: the batch opened before the handler, waited for up to 10 seconds (P1) |
| reflow2-core `attribution.rs`: the credit drawn when the call lets go, a failure only printed | `kinds`' credit before the commit; a failure fails the batch (decided 2026-12-05) |
| `service/far.rs`: before every call behind a gateway, the design's references to other designs read, and each far design read | kept since 2026-12-25: `hub`'s to do (`hub::far`) and `aim.rs`'s to ask for, but for the five tools that say nothing of any reasoning; what was read stands beside the view or the batch, and not on the thread the call runs on (section 3, "What a design's reasoning rests on elsewhere") |
| `cues.rs`: the usage file's last 256 KB read and parsed before every write; the block chosen and attached | `offered.rs`: the table in its place (P2, P3); the choosing and the block kept; the ranks in `tools`' `hints.rs` |
| `usage.rs`: a line about every call, written on the call's own thread | not carried (decided 2026-12-03) |
| `handshake.rs`: the client's name in a file beside the store, and a usage line, when a connection opens | not carried (P4) |
| `nudge.rs`: the line on a session-end reminder in the opening text | not carried (as choice C4) |
| the read-hint memory, the write counter that refreshes it, and the export started after a commit | not carried: a read carries no `loop_hint` (detailed design 11), and no export file is kept |
| `service/view.rs`: `serve`, `route`, `on_one`, `within_budget`, `reply_value` | where a call is aimed and how replies are put together are `hub`'s (detailed design 9); running each design and asking again within the size are `aim.rs` and `size.rs` (P5) |
| `time_budget.rs`: 20 seconds for `loop_status`, 25 for a call across members | kept |
| `registry_http.rs`: the "busy" answers when a design cannot be opened | `host`'s |
| `service.rs` `count_call` | `counts.rs`: every call counted once, for its caller on its connection (P5) |
| the program's name, `reflow2-mcp` | flo2-core's own name; seen only on a person's own machine |

## 8. Tests

The planned checks of interface 9 (section 8), and those of interfaces 7 and 10 that are about the stages, run
with `tools` over designs in the in-memory store.

**`callpath` is tested alone** (since 2026-12-26): `crates/callpath/tests/alone/` and the test in `receipt.rs` ask every
function it offers with nothing real below, on `graph`'s stand-in design and on tools, a finder and an answer to `Below` of
their own. They hold what each stage hands the next; that a refused, failed, stopped or `check_only` write lets its batch go
and one that replied is credited and committed once; what each way of running lets a session say; where a call on a hub is
aimed, that one design is held at a time, and what is said of a design not reached; and the size of the reply. The tests
below hold the same rules to reflow2's answers over real designs.

Its other tests:

- what the designs of a hub say of one another is read once for a call of `loop_status` or `open_questions`, before a design
  is held, and handed to each design it runs on (2026-12-27; `crates/callpath/tests/alone/on_a_hub.rs`);
- every recorded call is answered as reflow2 0.105.0 answered it with the whole path between the client and the
  handler, over the program's input and output and hosted behind a stand-in for the gateway (built 2026-12-22, build
  8, step 7, `crates/host/tests/the_acceptance_pass.rs`); a call that is refused changes nothing in the design,
  whichever stage or handler refuses it; and behind the gateway no call signs in the name of anyone but its caller
  (`crates/host/tests/as_reflow2s_tests_ask.rs`);
- with any one stage marked "step 4" in interface 7 left out, every other stage's tests still pass (interface 7,
  rule 9);
- a counter of the passes over a call's arguments reads one for each stage that reads them, on a plain design and
  through a hub, where each design's handler is handed them once (interface 7, rule 11; P5; built 2026-12-22, build
  8, step 3, `crates/host/tests/reflow2_hub.rs`, `stages_1_to_3_run_once_and_the_rest_on_each_design`);
- a change's spread is carried on once for a call and handed to each making of its reply, with one design held at a
  time and under one clock (built 2026-12-22, build 8, step 4, `crates/host/tests/reflow2_hub_walk.rs`);
- a call on a design that pins others is aimed as reflow2 aims it, on a person's own machine (built 2026-12-22, build 8,
  step 12, `crates/host/tests/reflow2_local_pins.rs`), and hosted it is not
  (`crates/host/tests/over_http.rs`, `hosted_no_path_a_pin_names_is_ever_opened`);
- a write behind a batch held for 11 seconds is answered "busy" after 10, and the commit number has not moved; one
  held for 2 seconds runs (P1);
- with the table full, a new key drops the entry used longest ago, and an entry unused for 15 minutes is gone (P2);
- over one connection that sends no seat, an end-of-batch hint offered on a write is held back on the next write,
  and offered again once the call it names is made, as reflow2 does over one session (P3);
- opening a connection leaves the disk as it was, and no handler's arguments name the client (read from the types)
  (P4);
- through a hub, a member's `loop_status` reads the connection's counts, and a call aimed at one member is counted
  once (P5; built 2026-12-22, in the same file's comparison with reflow2 0.105.0);
- what is measured for the size is the reply as sent: when a handler's reply fits, the reply the client receives
  fits (P6);
- each failure of section 5 has its shape and reflow2's words;
- the crate opens no file, and its sources do not name `skills` (interface 16, rule 6).

For stage 12, designed on 2026-12-16 and built with the third step of the increment "increments have teeth",
in `host`'s tests, which go through the call path:

- with stage 12 left out, every other stage's tests still pass, and for each tool that writes the reply made with
  the stage is the reply made without it and the one field more (`the_stages.rs`; interface 7, rule 9);
- on a design with no open increment no reply holds the field; and no refusal, no reply marked as an error and no
  read holds it on any design;
- `working_on` reaches no handler and is not cleaned: a call that sends it is answered as the same call without
  it, the field apart, and the count of passes over the arguments is the same with it and without it;
- three writes in a row outside the increments are asked on the third and not on the fourth; a write that
  touches an open increment, or plans or closes one, brings the count back, and three more are asked again;
- two connections on one design count and are asked apart, and what one says with `working_on` the other does
  not see; one connection on two designs keeps a count and what it said for each. Both are held through `Program`:
  two memories on one open design, and one memory on two open designs, for the program had no hub path then
  (`the_current_increment.rs`). Since the holder of build 6 (2026-12-18), two sessions on one design are two
  connections to it, and that is held over the program's input and output too (`the_holder.rs`). Over the
  program's input and output one session is told the increment on every write and asked once (`over_stdio.rs`);
- a write that changed nothing, a check-only call and a refused call move no count; `import_graph` answers with
  `touched` null;
- what the stage reads is counted in the trace beside what the handler read. On a design with no open increment it
  is one ask of the index, at 1,000 records and at 10,000. On a design with open increments it is the same number at
  both sizes. `reads_do_not_grow.rs` plans increments among the calls it measures, so the writes after them read
  more outside the handler than before. Measured on 2026-12-16, over its 91 calls, the same at 1,000 and at 10,000
  records: at most 40 stored items outside a handler, by `replace_text` on a design with an open increment, held to
  at most 48. With stage 12 left out the most was 26, by `close_increment`, and the bound was 32. Measured again on
  2026-12-17 with the three accepts of the increment's seventh step, over 94 calls, the same at both sizes: still at
  most 40, by `replace_text`, and 34, 39 and 31 for the three;
- the six timed tools are timed with the stage in the path, on a design that holds an open increment the record
  written to is scheduled for, against the limits of [the checks](../checks.md), section 5 (`tool_timing.rs`);
  each of the two writes must say its increment for its time to count.

For what the fourth step of the same increment added, a recorded change, built on 2026-12-16:

- over the script that calls every served tool that writes, on a design with an open increment, the reply of
  `add_change_event` holds `change_touches` and, for a change in no open increment, the one line, and no other
  tool's reply holds either member (`the_current_increment.rs`);
- nothing is stored for what the stage says, so no report can count it: a change inside the open increment, one
  outside every open increment and a revise of each are recorded on two designs alike, through the call path
  and through the call path with stage 12 left out. `loop_status` then answers the same on both, byte for byte
  but for the time the call took, `clean` with the rest, and the two exports are the same bytes
  (`the_current_increment.rs`). On the design with the stage, the revise that sends only a `rationale` is
  answered `touched` true and names the increment;
- what the one ask more costs, measured the same day in `reads_do_not_grow.rs` at 1,000 and at 10,000 records:
  `add_change_event`, which draws two CHANGED links there, reads 46 stored items where it read 43;
  `snapshot_before_change` 39 where it read 36; `set_artifact_checksums` 35 where it read 33. These are the
  calls of that test that write a change event or one of its CHANGED links. The most read outside a handler is
  still 40, by `replace_text`, and the bound of 48 stands.

For what the eighth step of the same increment added, a function built with no requirement, built with that step:

- over one script of thirteen writes about functions, which holds every served tool that can mark a function built
  in a write whose changes are read and each way a requirement goes from behind a built one, run on a design with an
  open increment and on one with none: no write is refused; with an open increment each reply made with the stage is
  the reply made with the stage left out and the one field more, and the field names the functions the script says;
  with none each reply is byte for byte the reply with the stage left out, and no reply holds the member
  (`the_current_increment.rs`);
- nothing is stored for the line: the same calls made through the call path, and through the call path with stage 12
  left out, leave two designs whose exports are the same bytes and that answer `detect_gaps` the same, and
  `detect_gaps` keeps listing each function left so in `unmotivated_capability`, on both
  (`the_current_increment.rs`);

- what the reading costs, in `reads_do_not_grow.rs` at 1,000 and at 10,000 records: the four calls set out in
  section 3, each the same at both sizes. Measured on 2026-12-17, over 98 calls: 39, 30, 37 and 31 stored items
  outside the handler for the four, which is three, one, one and one more than with the step left out; still at most
  40, by `replace_text`, within the bound of 48; and no other call reads more.

- what a commit reads to keep the ids that touch an open increment current, which `views` does inside the commit
  since 2026-12-17 ([detailed design 4](04-views.md), "The ids chained to a record"), in `reads_do_not_grow.rs`
  at 1,000 and at 10,000 records. Three calls more, made after a walk has asked about the open increment, so its
  ids are kept: a write that names nothing of a plan reads 35 stored items outside its handler; one item scheduled
  for the increment, a requirement a function satisfies, reads 29, the commit's asks for the two ids that are new
  among them; and the walk asked again reads none outside its handler and 169 in all, where it read 189 while it
  read the plan. Each is the same at both sizes. Over the 102 calls then measured the most is still 40, by
  `replace_text`, within the bound of 48. A 103rd call was added later that day, the same walk once more after
  the item was scheduled: it reads 169 stored items again and none outside its handler, at both sizes, because the
  link that schedules an item leaves the design network as it was and `views` keeps the network and the measure
  through it ([detailed design 4](04-views.md), section 3, "When the network is kept").

- the bound by the records a call writes, 2026-12-17: a call may read outside its handler, less stage 12's
  reading, at most 48 stored items for the first record its commit makes, changes or deletes and 8 more for each
  further one, the records counted from its list of changes. Reads still never grow with the design, only with how
  many records the caller asked to write; lowering the cost of each further record belongs to the planned limit fix
  on large writes. Over the 121 calls then measured, at both sizes, no call is held apart; the call nearest its
  bound is `set_capability_status`, 39 of 48 for one record. Measured on 2026-12-17, the same at 1,000 and at 10,000
  records (`crates/host/tests/reads_do_not_grow.rs`): `create_nodes` making 1, 2, 5 and 10 requirements reads 31,
  36, 51 and 76 outside its handler, 5 for each further record; making a mix of a requirement, a function and files,
  31, 36, 48 and 68, 4 to 5 for each; and `set_artifact_checksums` accepting 1, 2, 5 and 10 files, whose list of
  changes names two records for each file, reads 43, 58, 103 and 178 for 2, 4, 10 and 20 records, 7.5 for each. So
  8, the smallest whole number that holds a write of any size at 7.5 for each further record: 7 holds every call
  measured, but not an accept of 14 files or more.

As built on 2026-12-16: stage 12 is a function of `stages.rs` and can be left out as stages 3 and 8 can
(`StepFour::Increment`); the memory is `session::Increments`, which `host` makes once for a connection and hands
with every call's facts (`CallFacts::with_increments`). The checks are `host`'s `the_current_increment.rs`
(a script of calls that makes every one of the 49 served tools that write, run with the stage and with it left
out, on a design with no open increment and on one with one; a tool served later that writes fails it until the
script calls it), `the_stages.rs`, `over_stdio.rs`, `reads_do_not_grow.rs`, and `callpath`'s own test of the
memory's size.

As built with build 4's checks (2026-12-12). Each stage is its own function in `stages.rs`. The two stages marked
"step 4" that are built, 3 and 8, can be left out with `Program::leaving_out`, for rule 9's check; the program runs
`Program::new`, every stage kept. Stage 3's note of what was cleaned is attached on its own, so it does not ride on
stage 8. A stage walks the arguments only through `Arguments::walk`, which counts the pass, and handing them to the
handler is stage 6's pass. A call can be run with a `Trace` (`prepare_traced`, `run_traced`): the stages run, the
passes over the arguments, the credits asked, the commits and discards, and what the store read while the handler
ran. Every call with `check_only` true is discarded by the call path, whatever its handler answered (interface 7,
rule 5). The checks are `host`'s tests `the_stages.rs` (interface 7, section 9; interface 13, section 8) and
`reads_do_not_grow.rs` (what a call reads outside its handler, at 1,000 and at 10,000 records: the same at both
sizes for each of the 57 calls measured, at most 21 stored items, by `set_artifact_checksums`, held to at most 32);
the read counter is the store's, as `reads_do_not_grow.rs` already used it.

## 9. Changes this asks of interface documents

All seven were made on the owner's word of 2026-12-05.

1. **Interface 10, section 3: which refusals take which shape.** The table gives a reply marked as an error only
   to arguments that do not fit. Read from reflow2 0.105.0's source, the same shape carries every refusal made
   before a handler runs: a writer or an acting agent the design cannot record, an id holding a hidden
   character, a bad `echo`, and `member` sent to a design that is not a hub. "Busy" joins them (P1). The
   protocol error row gains `hub`'s refusals of where a call is aimed: two designs named, or a design that is not
   a readable member.
2. **Interface 9, section 5: a write with nobody named.** The row says such a write is refused. reflow2 refuses no
   write for want of a name: it runs and credits nobody, and only signing or settling intent is refused, by the
   owner's-word rules (interface 4, rule 3), as interface 12, rule 3 says ("reads and proposals work"). The row
   becomes "intent settled or signed with nobody named", raised by `kinds`. Section 7: the client's name,
   decided (P4).
3. **Interface 13, section 2: one more ask from `callpath`, "check the writer"**: a read view, who the write is
   for, and the acting agent; done, or the refusal in reflow2's words. Interface 7 (stage 4) and interface 9
   (rule 1) say `callpath` checks the writer "through `kinds`", and interface 13 lists no ask for it. A dated note
   in the agreed [detailed design 6](06-kinds.md) says that `common/credit.rs` answers it, from reflow2's
   `require_writes_for` and `require_acting_agent`.
4. **Interfaces 3 and 7: how long a batch is waited for, and no second try** (P1), moved to decided; interface 7's
   "busy" row says 10 seconds.
5. **The hints table** (P2, P3): interface 7, section 8; interface 10, section 9; the hints lines of
   [the checks](../checks.md); and the module list's "not decided" line. Each says the size and which entry goes
   first, and that the connection stands in for a seat that is not sent, with a dated note where it changes the
   2026-12-03 sentence "a caller that sends no seat is offered each hint each time".
6. **Interface 7, section 3: the client's name taken out of the caller's facts** (P4).
7. **Interface 7, section 4, stage 1**: "run the rest once for each design it names" becomes "stages 2 and 3 run
   once; stages 4 to 9 run for each design it names; stage 10 runs once, on what `hub` puts together" (P5).

The first two correct lines that do not match reflow2. None of the others changes what a client is promised,
apart from P3, which holds back on a person's own machine the hints reflow2 holds back there.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **P1:** a write waits up to 10 seconds for its batch, then "busy"; no second try.
2. **P2:** one hints table of at most 4,096 entries; an unused entry dropped after 15 minutes; the one used
   longest ago first when full.
3. **P3:** the connection stands in for a seat that is not sent.
4. **P4:** the client's name kept in the session only, written nowhere, handed to no handler.
5. **P5:** in a call across a hub's members, stages 1 to 3 once, 4 to 9 on each design, 10 once.
6. **P6:** `callpath` answers in the protocol SDK's types; `host` carries them.
7. **Section 9:** the seven changes, to interfaces 10, 9, 13, 3 and 7, the checks, the module list, and a dated
   note in detailed design 6, made.
