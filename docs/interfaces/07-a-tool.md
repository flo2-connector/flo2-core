# Interface 7: a tool

**Status: proposed on 2026-12-02. On that day the owner agreed the points listed as decided in section 8; the
rest is not agreed yet.** It is one of the interface documents that section 4
of the [module list](../modules.md) calls for. It says what a handler in `tools` offers `callpath`: what a tool
declares about itself, what its handler is handed, and what it returns. It also lists the stages `callpath` puts
around a handler.

**Built:** `tools` holds code, since build 1 of 8.

It is built on [reflow2 as found](../reflow2-as-found.md), sections 1 and 3, on a reading of reflow2 0.105.0's
source for this document, and on interfaces [3 (read view and write batch)](03-read-view-and-write-batch.md),
[4 (a kind's rules)](04-a-kinds-rules.md), [8 (find a design by its id)](08-find-a-design-by-its-id.md) and
[9 (a session)](09-a-session.md).

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `tools` | the tool list, one handler per tool, and the one function that puts a design together |
| Uses | `callpath` | finds the tool, runs its stages around the handler, and passes "put a design together" up to `host` |

This is rule 2 of the module list made concrete from the other side: a handler is handed **a read view or a write
batch of one design and nothing wider**. It is never handed the server, the session, or another tool.

```mermaid
flowchart LR
  callpath["callpath: the stages around a call"]
  list["tools: the tool list"]
  handler["tools: one handler"]
  below["kinds, checks, exchange, hub, search, skills, schema"]
  callpath -- "what is this tool" --> list
  list -- "its declaration" --> callpath
  callpath -- "arguments, a view or a batch, the caller's facts, limits" --> handler
  handler -- "a reply, a refusal, or a failure" --> callpath
  handler -- "does the work through" --> below
```

## 2. What a tool declares

One entry in the tool list per tool. `callpath` reads the entry; it never reads a handler's code.

| Declared | What it is | Who reads it |
|---|---|---|
| Name, title, description | as a client sees them ([interface 10](10-the-tools-as-a-client-sees-them.md)) | the client; `find_tools` |
| The arguments | a closed description of each argument: an argument the tool does not declare is refused | `callpath`, to check a call before the handler runs; the client |
| **Reads or writes** | one of the two, always stated | `callpath`, to hand a view or open a batch |
| What it needs of the design | nothing; a read view; a write batch; or an import (section 5, rule 4) | `callpath` |
| The general arguments it takes | the size allowed for the reply; "check only"; the time allowed | `callpath` and the handler |
| Whether it destroys anything | a mark the client is shown | the client |
| Where it runs in a hub | on every design of it that the caller may read, for a tool that reads; or on the hub's own design only, unless the call names a member (interface 8, rule 8). Built on 2026-12-22 (build 8, step 3): `Entry::stays_on_the_hub` | `callpath`, which hands it to `hub` with whether the tool writes (interface 8) |
| What settles intent | which argument, at which values, carries the owner's word; where the signature goes; what happens without one | the gateway, which signs for its caller ([interface 12](12-what-the-gateway-sends.md)) |
| Whether it opens a file by a path | yes or no | `callpath`, which refuses the path where the way of running does not allow it (interface 9) |

## 3. What crosses

### Asked of the tool list by `callpath`

| Ask | Given | Answer |
|---|---|---|
| The tools | nothing | every entry, in a fixed order |
| One tool | its name | its entry and its handler, or "not known" |
| Check a call's arguments | the tool; the arguments as sent | the arguments decoded, or every fault found, in reflow2's words |
| The opening instructions | nothing | the fixed text, which `tools` takes from `skills` ([interface 16](16-the-skill-texts.md)). Decided on 2026-12-04 |
| What a write's reply says about the increment | a read view of the design as the write left it; the name of the tool called (added 2026-12-16, with the fourth step of the increment "increments have teeth": the reply of `add_change_event` holds two members more, [interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "A recorded change"); the list of changes of the write's commit (interface 5), or "nothing was changed", or "not read" for an import; what the call sent for `working_on`; what the session holds for this design (interface 9, section 2) | the reply's `increment`, or nothing on a design with no open increment; and what the session holds from now on. `tools` holds the field's shape and every sentence in it, and asks `checks` for the two readings (interface 6, section 3), since `callpath` may not use `checks`; it is not a handler, writes nothing and keeps nothing. Designed on 2026-12-16, built with the third step of the increment "increments have teeth" ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11). Added on 2026-12-17, with the eighth step of the same increment: it also asks `checks` which functions the write left built with no requirement behind them, and puts the answer in the same field as the member `built_with_no_requirement`; it is handed nothing more |

### Handed to a handler

| What | When |
|---|---|
| Its arguments, decoded and already checked | always |
| A read view of one design | the tool reads |
| A write batch of one design | the tool writes; the batch was opened by `callpath` with the writer's facts (interface 4) |
| The caller's facts: who the call is for and how that was established, the acting agent, the seat, the counts of this session's reads and writes, and what this way of running allows; the end-of-batch hints held back on this call; the design's owners as the host names them; the running program's version and whether a newer one is installed (the last three added on 2026-12-05, [detailed design 11](../detailed-design/11-tools.md); the client's name taken out on 2026-12-05, [detailed design 12](../detailed-design/12-callpath.md), as no handler reads it); and the open increment this session said it is working on, for this design, if it said one and holds it still (since 2026-12-16, with the sixth step of the increment "increments have teeth": `what_next`'s handler reads it for its reply's `current_increment`, [interface 10](10-the-tools-as-a-client-sees-them.md), section 11, and it is handed as it stands, so no handler changes what the session holds); and the folder a relative path the tool is sent is read against (since 2026-12-18, with the holder of build 6: the working folder of the program the caller started, so `import_graph` and `export_graph` read and write the file they would have, had that program served the design itself; [detailed design 13](../detailed-design/13-host.md), choice R7); and the design's own folder, from which a path in a pin is read first (since 2026-12-28: `search_design`'s handler says of each pin whether its file is there); and whether the serving process serves other sessions too, and the machine's name (since 2026-12-18, with build 6, step 5: `mint_seat`'s handler reads the first to say whether a claim carrying its seat can be followed, and starts the seat with the second, [interface 9](09-a-session.md), section 2); and this session's own seat, with whether a seat the program made for a connection is held still (since 2026-12-21, with build 7, step 6: `claim_region`'s handler gives a claim the session's own seat when the call passes none, and reads a seat's liveness by both, [interface 9](09-a-session.md), section 2) | always; a part of the session (interface 9), not the whole |
| The size allowed for the reply | always |
| When the call arrived, and the stop signal | always; already put around the view |
| The finder | only for the four tools of `hub` (interface 8). Each design it gives is a read view with the call's stop signal around it. Built on 2026-12-22 (build 8, step 1), with a handler of their own kind for those tools, so no other can be handed it |
| A walk already made, and what it was carried into in a hub's other designs | only for `propagate_from`, on a call through a hub (interface 8, section 3, "A change's spread carried on"): the walk of the design it runs on, and what was found in the others. It gives no way to reach a design. Built on 2026-12-22 (build 8, step 4), with a handler of its own kind |
| What the other designs a call may read say of one another | only for `loop_status` and `open_questions`, where a call can reach another design (interface 8, section 3, "How the designs a call may read stand to one another"). It gives no way to reach a design. Built on 2026-12-27, with a handler of its own kind |

### Returned by a handler

| Answer | Meaning | What `callpath` does |
|---|---|---|
| A reply | the content, and optional notes beside it | commits the batch, if there is one |
| A refusal | the call was understood and is not done, in the tool's own words | discards the batch |
| Bad arguments | the arguments passed the check and still make no sense together | discards the batch |
| Bad arguments, with data | the same, with data beside the words that a client can act on without reading them, as reflow2's refusal carries it (added 2026-12-13: `gap_to_prompt`'s `reason: gap_closed` and `acknowledge_gaps`' failures) | discards the batch; the data goes in the protocol error's `data` |
| A failure | something below failed | discards the batch |

How each answer is shown to a client is interface 10's.

### The one function beside the handlers

| Ask | Given | Answer |
|---|---|---|
| Put a design together | a store that `host` has opened (interface 1), and the place it opened it at (added 2026-12-07, on the owner's word: the text index is kept beside the store, [detailed design 5](../detailed-design/05-search.md), choice T2; a store opened for reading only keeps its index in memory); for a store `host` has just made, also the new design's id and name, which `graph` writes in the store's first commit (added 2026-12-05, [detailed design 13](../detailed-design/13-host.md), choice R2) | an open design, with each kind's rules registered, the derived results attached and the text index following; or the failure met |
| Take a design apart | an open design | the store, ready for `host` to close, once the text index has confirmed the last commit |

`host` holds the open design without being able to look inside it, and hands it back with each call.

## 4. The stages `callpath` puts around a handler

In order. "Needed" means another interface document depends on the stage. "Step 4" means reflow2 0.105.0 does it,
and whether flo2-core does is settled from the acceptance checks, as the module list says.

| # | Stage | Kept because |
|---|---|---|
| 1 | Find the tool. Ask `hub` where the call is aimed. Stages 2 and 3 run once; stages 4 to 9 run for each design it names; stage 10 runs once, on what `hub` puts together (decided 2026-12-05, [detailed design 12](../detailed-design/12-callpath.md), choice P5) | needed: interface 8 |
| 2 | Check the arguments; take out the general arguments that are `callpath`'s own | needed: this interface |
| 3 | Clean hidden characters out of a write's text; refuse an id that holds one. The document of an import is cleaned by `exchange` as it is read (interface 11, section 4, rule 7) | step 4 |
| 4 | Read who is calling from the session; for a write, check that the writer is a contributor of this design, that the acting agent is one, and that the design is not served for reading only | needed: interfaces 4 and 9 |
| 5 | Take a view, or open a batch with the writer's facts | needed: interface 3 |
| 6 | Run the handler | needed |
| 7 | For a write that replied: credit the writer, then commit. Otherwise discard | needed: interfaces 3 and 4 |
| 8 | Cut a write's reply to a receipt, unless the caller asked for the record back | step 4 |
| 9 | Attach hints for what to call next | step 4 |
| 10 | Hold the reply to the size allowed | step 4 |
| 11 | Append one line about the call to the usage record | not carried, to start (section 8) |
| 12 | For a write that replied: put `increment` on the reply, saying which open increment is current and whether the write touched it, and keep the session's count of writes outside the increments. On `add_change_event`'s reply the field also names every open increment the recorded change touches (since 2026-12-16, step 4 of the same increment). It runs after stage 8 and before stage 9, and has the next free number because reflow2 has no such stage | flo2-core's own, by the owner's requirement of 2026-12-16 ([interface 10](10-the-tools-as-a-client-sees-them.md), sections 9 and 11). Designed that day, built with the third step of the increment "increments have teeth" |

Settled so far, on 2026-12-02: stages 3, 8 and 10 are kept (interface 10, section 9). Stage 9 is kept (section 8).
Stage 11 is left out, to start, decided on 2026-12-03 (section 8). reflow2's notice of removal has no stage here
until there is something to remove (interface 10, section 9).

What a write says it read, `as_read`, is another general argument stage 2 takes out (since 2026-12-28). It is asked
between stages 5 and 6, in the write's batch: when a record is not as it was read, the batch is let go and the
handler does not run. An import opens its own batch, so its argument is left to it, and it asks there. What a
write's reply says of the records it wrote, `records_written`, is read from the batch before the commit and put on
after stage 8 (interface 10, section 11).

Stage 12 is the one stage that is not reflow2's. Its argument, `working_on`, is one of the general arguments
stage 2 takes out, so no handler sees it. It runs for each design a call names, as stages 4 to 9 do. It can be
left out as stages 3 and 8 can (rule 9), and a reply made with it left out is the same reply less the one field.
What it reads is set out in [detailed design 12](../detailed-design/12-callpath.md), section 3.

## 5. Rules that hold

1. **Every tool says whether it reads or writes, and there is one reading of the answer.** A tool with no answer
   does not build.
2. **A handler gets a view or a batch, not both, and never the open design.** A write tool reads through its
   batch.
3. **A handler does not commit, discard or open a batch.** `callpath` does, from the handler's answer.
4. **`import_graph` is the one exception to rule 3.** Only `exchange` opens an import batch (interface 3, rule 6),
   so for this tool `callpath` hands the open design to `exchange` through the handler, and `exchange` opens,
   commits or discards. No other tool is handed an open design. The call's stop signal is handed with it, and
   `exchange` puts it around the import batch (interface 9, rule 7; since 2026-12-20).
5. **A tool that is asked to check only gets a batch that is always discarded.** What it reports is what the same
   call would have written.
6. **A handler calls no other handler.** Work two tools share lives in the module below them.
7. **A handler does not read the clock, a file beside the store, or anything about the connection.** What it may
   know of those is in the caller's facts.
8. **The arguments are checked once, against the published description**, before the handler runs, so what a
   client is told and what is enforced cannot differ.
9. **A stage does one thing and can be left out without changing another stage.** That is rule 7 of the module
   list, and it is what lets step 4 decide the stages marked "step 4" one at a time.
10. **No stage scans records or touches a file on the calling thread** (rule 7 of the module list). The check that
    the writer is a contributor reads one record by its id. No usage line is written, to start, and stage 9's
    memory of the hints it has offered is a table in memory (section 8). Stage 12 scans nothing either: it asks
    the index for the open increments and follows links from them and from the records the write named. On a
    design with no open increment that is one ask that finds nothing. With open increments it grows with their
    number and with what is scheduled for those in the line up to the current one, and never with the size of
    the design
    ([detailed design 12](../detailed-design/12-callpath.md), section 3). Its memory is the session's
    (interface 9). Since 2026-12-17, with the eighth step of the same increment: for a function the write left
    built, it also reads that function's record and its links, and asks the index for the deferral markers that
    name it. That grows with what the write named, and it scans nothing either.
11. **Each stage reads the arguments once.** reflow2 copies and walks a call's arguments several times: for the
    schema check, once for each of its twelve removal entries, and to look for references to other designs. Here
    a stage that needs the arguments walks them once and hands on what it found; a counter of the passes checks
    it (section 9). Decided by the owner on 2026-12-02.

## 6. Failures

| Failure | Raised by | What the caller is told |
|---|---|---|
| Tool not known | stage 1 | the name asked for |
| Arguments do not fit | stage 2 | every fault, in reflow2's words |
| The writer is not a contributor of this design, or may not write | stage 4 | which rule refused, and nothing was written |
| Busy | stage 5 | another write held the design for the 10 seconds waited; nothing was written; send the call again (interface 3; decided 2026-12-05) |
| Refused, bad arguments, or a failure from the handler | stage 6 | the handler's words, unchanged |
| The commit failed | stage 7 | that nothing was written |
| Stopped | any stage reading the design | that the call ran past its time or was cancelled |

## 7. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered (reflow2 as found) |
|---|---|---|
| Every handler is a method of the one service type, and is handed the whole of it | a handler is handed a view or a batch and the caller's facts | section 1 |
| Two readings of "is this a write": one counts a tool that says nothing as a read, the other as a write | one, and saying nothing is not allowed | none; read from the source for this document |
| The steps around a call are one function of several hundred lines | a list of stages, each its own unit | section 3; rule 7 of the module list |
| A handler takes the design's lock itself | `callpath` hands the view or the batch | section 2 |
| Finding the acting agent from the client's name scans every contributor, on every call | read by an indexed property, or not done (interface 9) | section 3 |
| The usage file is opened, appended and closed on the worker thread, on every call | not written, to start; the memory stage 9 needs is a table in the running program (section 8) | section 3 |
| Listing the tools scans every recorded lesson and decorates all 200 tools before filtering | the tool list is fixed when the program is built | section 3 |

## 8. Decided by the owner, and not decided

Decided on 2026-12-02:

- **Hints are kept.** They are read off the fields of the finished reply, which is walked once for them, as in
  reflow2, and stage 9 chooses which to attach. Decided on 2026-12-19 while it was built, in place of the plan of
  2026-12-02 that a handler returns them as data ([detailed design 11](../detailed-design/11-tools.md)).
- **A check-only call starts as an ordinary batch.** A check-only batch is discarded, so it could run on a view
  with a private batch on top and never make a writer wait. Whether it should is decided by measurement.
- **Each stage reads the arguments once** (rule 11).
- **Which of the stages marked "step 4" are kept**: stages 3, 8, 9 and 10. Stage 11 is below.

Decided on 2026-12-03:

- **Stage 11, the usage line, is left out, to start, and stage 9's memory is kept in the running program.** In
  reflow2 0.105.0, on every write, stage 9 reads the tail of the usage file to learn which of six end-of-batch
  hints it has already offered this caller, and holds those back until the batch ends (25 calls or 15 minutes).
  Here that memory is a table in the running program, kept for each design and each caller's seat (interface 9),
  and no file is read or written. It costs two things. A restart forgets the table, so a hint may be offered a
  second time. A caller that sends no seat is offered each hint each time, which is what reflow2 does for a
  design that has no usage file (changed on 2026-12-05, below). `usage_report`, the file's reader, is not one of
  the 76.
- **`callpath` holds stage 9's table, and an entry is dropped when its batch ends** (25 calls or 15 minutes, as
  in reflow2). The table has a fixed largest size. The number, and which entry goes first when the table is
  full, are set when `callpath` is designed in detail (set on 2026-12-05, below).

Decided on 2026-12-04:

- **`tools` hands the opening instructions to `callpath`, beside the tool list.** `callpath` answers a new
  connection and may not use `skills`; it already takes the tool list from `tools`, and takes this text the
  same way (section 3; [interface 16](16-the-skill-texts.md), section 6). No "may use" list is changed.

Decided on 2026-12-05, with [detailed design 11](../detailed-design/11-tools.md):

- **What `find_tools` searches**: the 76, with reflow2's scoring, its index built once when the program starts
  (choice L5). Its reply keeps reflow2's fields (interface 10). Weighing words over 74 descriptions instead of
  about 200 changes some scores; for each question reflow2's own tests ask, the tool reflow2 put first among the
  74 is checked to be first here, and any that is not is listed for the owner. Built on 2026-12-18 (build 6 of 8,
  step 5): since the owner's word of that day the tools searched are the tools listed, which are the tools built,
  and the index is made the first time it is asked, from the list fixed when the program is built ([detailed
  design 11](../detailed-design/11-tools.md), section 3, "`find_tools`").
- **The caller's facts hold three more things** (section 3): the end-of-batch hints held back on this call, so
  a handler words its hint as reflow2 does (choice L3); the design's owners as the host names them, for
  reflow2's wording of an owner's hint; and the running program's version, which `checks` relies on (detailed
  design 7, choice C4).

Decided on 2026-12-05, with [detailed design 12](../detailed-design/12-callpath.md):

- **"Busy"** (choice P1): a write waits up to 10 seconds for its batch, less if the stop signal is raised
  first, and `callpath` does not try again (section 6; interface 3).
- **The table of hints held back** (choices P2 and P3): one table for the program, at most 4,096 entries. An
  entry unused for 15 minutes is dropped, as it then holds nothing back; when the table is full, the entry used
  longest ago goes first, which for that caller is what a restart does. A caller that sends no seat is
  remembered by its connection, as reflow2 remembers one session, so on a person's own machine the hints are
  held back as reflow2 holds them. A caller that makes each call on a new connection is offered each hint each
  time.
- **The client's name is not among the caller's facts** (choice P4; section 3): no handler of the 76 reads it.
- **Which stages run once in a call across a hub's members** (choice P5; section 4, stage 1).

Decided on 2026-12-05, with [detailed design 13](../detailed-design/13-host.md):

- **A new design's id and name are `host`'s** (choice R2). `host` mints the id, 16 hexadecimal characters as
  reflow2 does, and hands both with "put a design together" (section 3).

Decided on 2026-12-07, on the owner's word ("Yes to your recommendations for the 4 questions"):

- **`host` hands the store's place with the store** to "put a design together" (section 3), so the text index is
  kept beside the store, as detailed design 5 (choice T2) and detailed design 11 (step 4, "the place of the
  index") already said. A store does not say where it is, and the function was given the store alone, so the index
  was kept in memory and built again from every record at each open: measured on 2026-12-07, 2,002 stored items
  read to open a design of 1,000 records and 20,002 for 10,000; with the index beside the store, 1 at both sizes.
  It is still the one function (decided 2026-12-02); `put_together_at`, a second one added while this was open,
  is gone.

Not put to the owner, and taken from interface 1 (a store opened read-only refuses every write; section 2 and
its failures): a store opened for reading only keeps its index in memory, as before. Such an open may be a second program reading a design another one holds (flo2.io
times `loop_status` that way, [detailed design 13](../detailed-design/13-host.md), the shell), and it may not
write an index beside a store it may not change, nor take the lock of the index the holder writes.

Not decided: nothing on this interface's own list.

## 9. What a check of this interface would show

For step 4.

  - Every entry in the tool list says read or write, and a tool that reads is never handed a batch (read from the
  crates' sources and held by the types). - A call with an argument the tool does not declare is refused before the
  handler runs. - A handler's refusal leaves the design unchanged; a reply commits exactly once. - A check-only call
  changes nothing (the commit number is the same before and after). - With any one "step 4" stage left out, every
  other stage's checks still pass. - A call on a design of 10,000 records reads a fixed, small number of records
  outside its handler (read counter). With stage 12, built on 2026-12-16, a write on a design with open increments
  reads, outside its handler, the same number on a design of 1,000 records as on one of 10,000 that holds the same
  increments (at most 40 stored items over the calls measured, held to 48;
  [detailed design 12](../detailed-design/12-callpath.md), section 8). What stage 12 reads for a write's
  `left_unanswered`, since 2026-12-17, is counted apart and held to its own allowance of 96 stored items, the same
  at both sizes; the 48 holds what a call reads outside its handler less that reading
  ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11). Since the same day the 48 is for the first
  record a call's commit makes, changes or deletes, and 8 more are allowed for each further one, the records counted
  from its list of changes: reads still never grow with the design, only with how many records the caller asked to
  write; lowering the cost of each further record belongs to the planned limit fix on large writes
  (`EACH_FURTHER_RECORD` in `crates/host/tests/reads_do_not_grow.rs`). What stage 12 reads for a write's
  `with_no_module`, since 2026-12-18, is held within that bound, and not apart. What it reads for `sooner`, since
  2026-12-30, on a write that puts planned work before other planned work, grows with what that work needs and is the
  same whatever else the design holds (`crates/host/tests/work_is_moved_sooner.rs`); every other write reads nothing
  for it. - No stage walks a call's arguments
  more than once (a counter of the passes, read after the call). - Only the handler of `import_graph` is handed an
  open design (read from the crates' sources).

## 10. The names in the code

Every name `callpath` makes public outside its session facts (those are in [interface 9](09-a-session.md),
section 9), beside what it belongs to. A test reads this section and fails when it and the module's public names
differ, either way (`crates/host/tests/public_names.rs`; `callpath` came under it on 2026-12-15). A name that is
not here or there is private to the module. Each name has one path. Changing what `callpath` offers means
changing this table in the same pull request.

`host` may use `callpath` and `store` and nothing else, so five names are `tools`' own, handed on by `callpath`
for `host` to open a design with.

| What it belongs to | Names in `callpath` |
|---|---|
| The call path, made once at start, with every stage kept (section 4) | `callpath::Program`, `callpath::Program::new` |
| What the stages ask of the modules below `callpath`, answered in one place, and the call path made over any answer to it: how `callpath` is tested with nothing real below (added 2026-12-26; [detailed design 12](../detailed-design/12-callpath.md), section 3, "What the stages ask of the modules below"). `host` runs `callpath::AsItRuns`, which every generic name here stands for where no other is said | `callpath::below::Below`, `callpath::below::Argument`, `callpath::AsItRuns`, `callpath::Program::over` |
| The call path with stages marked "step 4" left out, for the check of rule 9 | `callpath::Program::leaving_out`, `callpath::StepFour` |
| The program's version, as the shell and a connection name it | `callpath::VERSION` |
| The answer to a new connection | `callpath::Program::opening` |
| The tool list, in the protocol's reply and plain ([interface 10](10-the-tools-as-a-client-sees-them.md), section 4); and in a hub's form, with `member` on every tool, which a client on a hub's address is given since build 8, step 3 (added with build 6, step 6) | `callpath::Program::list_tools`, `callpath::Program::list_tools_on_a_hub`, `callpath::listing::Listing`, `callpath::listing::Listing::new`, `callpath::listing::Listing::result`, `callpath::listing::Listing::result_on_a_hub`, `callpath::listing::Listing::tools` |
| Whether a tool writes | `callpath::Program::writes`, `callpath::Ready::writes` |
| Stages 1 to 4, which need no design, and where a call stands after them. They are handed the call's facts since 2026-12-22 (build 8, step 3), for stage 1 asks the finder among them whether the design is a hub | `callpath::Program::prepare`, `callpath::Stage`, `callpath::Ready` |
| The rest of the stages, on the open design, or on each design of a hub that the call is aimed at | `callpath::Program::run` |
| The call path with another time for a call to every design of a hub, for the check of what such a call answers once its time is over ([interface 8](08-find-a-design-by-its-id.md), rule 5; added 2026-12-22) | `callpath::Program::allowing_every_design` |
| One call on one open design, stage by stage | `callpath::Program::run_call` |
| What one call did, counted as it ran, for the checks of section 9 | `callpath::Trace`, `callpath::Program::prepare_traced`, `callpath::Program::run_traced` |
| A refusal made before the handler ran, what a refusal of an unknown tool says the name was near (added 2026-12-23), and what it says to do next ([interface 10](10-the-tools-as-a-client-sees-them.md), section 3) | `callpath::reply::refused_before_running`, `callpath::Program::not_served`, `callpath::Program::where_to_look` |
| `tools`' own, handed on for `host`: an open design put together with its rules and consumers, the key spaces a store is opened with, and whether a design is under a schema version the program knows, asked before its store is opened for writing | `callpath::OpenDesign`, `callpath::put_together`, `callpath::key_spaces`, `callpath::look_first` |
| `tools`' own, handed on for `host`: the document of an export file, for a design read from one on a person's own machine ([interface 8](08-find-a-design-by-its-id.md), section 3; added 2026-12-22, build 8, step 12), and the files of one that is a folder; and two export files joined (added 2026-12-29) | `callpath::Export`, `callpath::ExportFiles`, `callpath::Joined`, `callpath::join` |
| `tools`' own, handed on for `host`: the served skills as a set-up of an agent lists them, without their texts ([detailed design 13](../detailed-design/13-host.md), "Setting a repository up"; added 2026-12-30) | `callpath::skill_offers`, `callpath::SkillOffer` |

### The names of `tools`

Every name `tools` makes public, beside what it belongs to (`tools` came under the test on 2026-12-15). A handler
has one way in: the served list. No handler is public under a path of its own; `callpath`, a test and an example
each find it by the tool's name. Each name has one path.

| What it belongs to | Names in `tools` |
|---|---|
| The served tools, each with its entry and its handler; and one of them by name (section 2). Since 2026-12-27 the list is made over whatever answers for the modules below, and the first two are the ones the program runs | `tools::served_tools`, `tools::served_tool`, `tools::served::every_tool`, `tools::served::named`, `tools::served::Tool`, `tools::served::Tool::access`, `tools::served::Handler` |
| An open design as `callpath` handles it: what a view, a batch, the derived results and the text index of it are, taking a view, opening a batch, and committing it or letting it go (added 2026-12-26, so that `callpath` is tested on a stand-in). `tools::assemble::Assembled` is the one that runs, and the one a name generic over it stands for where no other is said | `tools::served::Opened` |
| What a handler is handed beside the design, what the session says of the call, and whether a file may be opened by a path (section 3) | `tools::served::Given`, `tools::served::GivenOf`, `tools::served::Session`, `tools::served::Files`, `tools::served::Folders`, `tools::served::Folders::places`; and, for `graph_report` alone, a way to ask for what a page is drawn from (2026-12-28), `tools::served::AsksForAPicture` |
| A handler's answer, and a reply's one sentence of text beside its data (section 3; [interface 10](10-the-tools-as-a-client-sees-them.md), section 3) | `tools::answer::Answer`, `tools::answer::Answer::data`, `tools::answer::Answer::commits`, `tools::answer::Reply`, `tools::answer::structured_only` |
| The default size a reply is held to, for a check that holds a reply to it; and, for `callpath`, which holds what comes back through a hub to its size: how a reply's size is counted, and a search of every design held to one (added 2026-12-22); and the reply of any other tool on every design held to one, the size where the tool takes none, and the share of each design (added 2026-12-24) | `tools::answer::budget::DEFAULT_REPLY_BUDGET_CHARS`, `tools::answer::budget::chars_of`, `tools::answer::budget::hold_a_merged_search`, `tools::answer::budget::hold_every_design`, `tools::answer::budget::EVERY_DESIGN_REPLY_CHARS`, `tools::answer::budget::fair_share` |
| The check of a call's arguments against the tool's declared ones, every place they do not fit, and the refusal that names them (stage 2 of section 4) | `tools::arguments::check`, `tools::arguments::Violation`, `tools::arguments::Problem`, `tools::arguments::refusal`, `tools::arguments::Transport` |
| A tool's entry as reflow2 0.105.0 served it, and in a hub's form with `member` (since build 6, step 6), whether it reads or writes, whether it stays on a hub's own design (since build 8, step 3), the captured entries, flo2-core's edits to their words ([interface 10](10-the-tools-as-a-client-sees-them.md), section 4), and the program's own name in them (since 2026-12-23), and the arguments flo2-core adds, to one tool and to every tool that writes, with the sentence that marks one (interface 10, section 11) | `tools::list::Entry`, `tools::list::Entry::access`, `tools::list::Entry::as_served`, `tools::list::Entry::as_served_on_a_hub`, `tools::list::Entry::stays_on_the_hub`, `tools::list::Access`, `tools::list::captured`, `tools::list::captured_entry`, `tools::list::EDITS`, `tools::list::OWN_NAME`, `tools::list::ADDED`, `tools::list::ADDED_MARK`, `tools::list::ADDED_ON_EVERY_WRITE` |
| An open design put together with its rules and consumers, the key spaces its store is opened with, whether it is under a schema version the program knows, and taking it apart to close (section 3; `callpath` hands the first four on to `host`). `tools::assemble::put_together` makes one over whatever answers for the modules below, and `tools::put_together` the one the program runs on (since 2026-12-27); and the pins it keeps of other designs, which `callpath` and `host` hand to `hub` ([interface 8](08-find-a-design-by-its-id.md), section 8) | `tools::assemble::Assembled`, `tools::assemble::put_together`, `tools::put_together`, `tools::key_spaces`, `tools::look_first`, `tools::assemble::Assembled::design`, `tools::assemble::Assembled::views`, `tools::assemble::Assembled::search`, `tools::assemble::Assembled::id`, `tools::assemble::Assembled::name`, `tools::assemble::Assembled::pins`, `tools::assemble::Assembled::take_apart` |
| What the tools ask of the modules below, as one trait, with what an import is asked; and the real modules' answer to it, which the program runs on (added 2026-12-27, so that `tools` is tested on a stand-in; [detailed design 11](../detailed-design/11-tools.md), section 3) | `tools::below::Below`, `tools::below::Kinds` (what they ask of `kinds`, which `Below` includes), `tools::below::Checks` (what they ask of `checks`, which it includes too), `tools::below::Plans` (what they ask of `planning`, which it includes too; empty in a build without that module), `tools::below::Translates` (what they ask of `sysml`, in the same way; added 2027-01-01), `tools::below::ReadsReasoning` (what reads a line of reasoning for them), `tools::below::ToImport`, `tools::AsItRuns` |
| The document of an export file: read from its text, what a watch or a link needs of it, and imported into a new design in memory (added 2026-12-22, build 8, step 12; `callpath` hands it on to `host`, which opens the file) | `tools::exported::Export`, `tools::exported::Export::read`, `tools::exported::Export::says`, `tools::exported::Export::put_into` |
| The files of an export that is a folder, one for each record and link, taken in one at a time and made into that document (added the same day) | `tools::exported::ExportFiles`, `tools::exported::ExportFiles::name`, `tools::exported::ExportFiles::add`, `tools::exported::ExportFiles::together` |
| Two export files joined by their texts, for git ([interface 11](11-the-import-and-export-file.md), section 6a; added 2026-12-29; `callpath` hands it on to `host`, which reads and writes the files) | `tools::exported::join`, `tools::exported::Joined` |
| The served skills as a set-up of an agent lists them: each name, when to use it, what it does, and its commands under another name (added 2026-12-30; `callpath` hands it on to `host`, which writes a short file for each) | `tools::skill_offers::skill_offers`, `tools::skill_offers::SkillOffer` |
| For the checks of [interface 10](10-the-tools-as-a-client-sees-them.md): a record's links as `get_node` lists them, read without a call | `tools::links::node_edges`, `tools::links::NodeEdges`, `tools::links::EdgeQuery`, `tools::links::EdgeDirection`, `tools::links::EdgeSide`, `tools::links::EdgeRow`, `tools::links::OtherEnd`, `tools::links::DirectionCounts`, `tools::links::AppliedFilter`, `tools::links::DominantType`, `tools::links::EdgesError`, `tools::links::DEFAULT_EDGE_LIMIT`, `tools::links::EDGE_ORDER` |
| What a name nothing serves was near, for the refusal of it (added 2026-12-23) | `tools::unknown_tool::refused` |
| For the same checks: the typed link tools `draw_edges` runs, with flo2-core's edits to their words; whether a text names a tool; and what does accept a pair of types, as a link's refusal ends | `tools::link_tools::link_tools`, `tools::link_tools::LinkTool`, `tools::link_tools::EDITS`, `tools::writers::names`, `tools::on_links::invalid_pair_detail` |
| For the comparisons with reflow2: what the gap checks find and the names they can raise, read without a call | `tools::on_checks::findings`, `tools::on_checks::Findings`, `tools::on_checks::names_raised` |
| For `propagate_from` on a hub (section 3; added 2026-12-22, build 8, step 4): the walk `callpath` carries on before the handler runs, and how much of a reply its size is held to | `tools::on_checks::propagate::set_out`, `tools::on_checks::propagate::size_held` |
| For the same comparisons: words a reply carries that a check reads the reply for | `tools::on_checks::loop_status::STALE_NEXT`, `tools::on_checks::loop_status::STALE_NOTE`, `tools::on_checks::loop_status::UNKNOWN_NEXT`, `tools::on_graph::text::MOVED_FOR_AN_OWNER` |
| What a write's reply says about the increment (section 3, "What a write's reply says about the increment"; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11): the one function `callpath`'s stage 12 asks, handed the tool's name with the rest since 2026-12-16, and the design as the write found it since 2026-12-30; what a call sent for `working_on`, and reading it from the call's arguments; what the write changed; what a session holds for one design, which `callpath` keeps and does not look inside, and the one thing it offers of it, the increment the session said, which `callpath` hands every handler since 2026-12-16; the answer in place of a write whose session goes on from an increment that is finished and not marked, asked before the commit (2026-12-30); and the names of the argument and of the field | `tools::increment::after_a_write`, `tools::increment::refused`, `tools::increment::Said`, `tools::increment::Said::of`, `tools::increment::Wrote`, `tools::increment::Held`, `tools::increment::Held::said`, `tools::increment::ARGUMENT`, `tools::increment::FIELD` |
| What a write's reply says it left unanswered (section 9; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the reply field `left_unanswered`"): the one function `callpath`'s stage 12 asks after the field `increment`, handed a view of the commit and what the write changed, which answers the field or nothing and what the reading took of its allowance; the allowance of 96 stored items, the owner's number; and the name of the field | `tools::left_unanswered::after_a_write`, `tools::left_unanswered::ALLOWANCE`, `tools::left_unanswered::FIELD` |
| What a write's reply says of a function no module delivers ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the reply field `with_no_module`"): the one function `callpath`'s stage 12 asks after the field `left_unanswered`, handed a view of the commit and what the write changed, which answers the field or nothing; and the name of the field. Built on 2026-12-18 with step 7 of the increment "a change leaves something owed" | `tools::with_no_module::after_a_write`, `tools::with_no_module::FIELD` |
| The numbers a write worked out and set off ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, `worked_out` and `worked_out_again`; added 2026-12-31), and the budgets it moved (`budgets_moved`), and the numbers with no origin of the decisions it touched (`origin_not_said`), and what rested on the beliefs it ended (`rested_on_what_ended`), and what the text it wrote names and no link joins (`names_not_linked`), and what the risks it said happened threatened (`a_risk_happened`), and what rests on a decision it settled (`rests_on_what_was_settled`): the function `callpath`'s stage 6 hands the answer of every write to before the next, which puts on it what followed the quantities the batch changed, how the budgets it moved stand, which numbers have no origin, and what rests on a decision that was settled; or refuses the write, where much does and the person was not asked | `tools::worked_out::said` |
| What a write turned refuted ([interface 10](10-the-tools-as-a-client-sees-them.md), section 8, `now_refuted`; added 2026-12-25): the one function `callpath`'s stage 6 hands the answer of every write to, with the batch it wrote in, which puts the field on it when there is any. A reading that fails is the answer in its place, and the batch is let go | `tools::now_refuted::said` |
| What a write says it read, and what its reply says it wrote ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the argument `as_read`"; added 2026-12-28): the argument's name and what the call sent under it, empty when it sent nothing; the function `callpath` asks in the write's batch before the handler runs, which answers a refusal's words or nothing; and the name of the reply field with the function that answers it, asked of the batch before the commit | `tools::as_read::ARGUMENT`, `tools::as_read::AsRead`, `tools::as_read::AsRead::of`, `tools::as_read::AsRead::is_empty`, `tools::as_read::refused`, `tools::as_read::FIELD`, `tools::as_read::written` |
| What another design of the hub holds already ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the reply field `held_elsewhere`"; added 2026-12-28): the field's name; how many records are looked for; what a write made, from its list of changes; what is looked for of it, read in the design written to; and the field, worded from what `hub` found | `tools::held_elsewhere::FIELD`, `tools::held_elsewhere::LOOKED_FOR`, `tools::held_elsewhere::Made`, `tools::held_elsewhere::Made::by`, `tools::held_elsewhere::written`, `tools::held_elsewhere::field` |
| What a write made that may belong to one design below ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the reply field `may_belong_lower`"; added 2026-12-28): the one function `callpath`'s stage 12 asks after the field `with_no_module`, handed a view of the commit and what the write changed; and the name of the field, which `loop_status` has too | `tools::may_belong_lower::after_a_write`, `tools::may_belong_lower::FIELD` |
| `kinds`' table of which stored values settle intent, as an import is handed it | `tools::on_exchange::settling` |
| `kinds`' keeping of what an import replaces, as an import is handed it (added 2026-12-23) | `tools::on_exchange::keeping_earlier` |
| The fixed part of the text a new connection is given, which `callpath` puts the lines that vary in front of (since build 6, step 3; [interface 16](16-the-skill-texts.md), section 2) | `tools::opening::fixed_text` |
| The hints a reply offers, which `callpath`'s stage 9 asks for (since build 6, step 4; [detailed design 11](../detailed-design/11-tools.md), "Hints"; [detailed design 12](../detailed-design/12-callpath.md), row 9): the hints read off a handler's reply, and their names; the block of at most three put on a reply in what is left of its size; the name the notes beside the content carry them under; what one caller was offered on one design, which `callpath`'s table keeps for each caller and design and does not look inside, with the end-of-batch hints it holds back from that caller, the record of a call and the count of calls refused before a design was named for them; how long an entry holds a hint back; and the end-of-batch hints held back on one call, handed to a handler in the session (section 3) | `tools::hints::offers`, `tools::hints::Offer`, `tools::hints::ids`, `tools::hints::put_block`, `tools::hints::NOTES_KEY`, `tools::hints::Memory`, `tools::hints::Memory::held_back`, `tools::hints::Memory::record`, `tools::hints::Memory::pass`, `tools::hints::BATCH_TIME`, `tools::hints::HeldBack` |

## 11. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request. A function of a type written over another ends with the block it stands in, `in
impl<B: Below> Program<B>`, which says what that other is held to (since 2026-12-26).

```text
callpath::Program::allowing_every_design(self, time: Duration) -> Self in impl<B: Below> Program<B>
callpath::Program::leaving_out(version: &'static str, left_out: &[StepFour]) -> Result<Self, String>
callpath::Program::list_tools(&self) -> ListToolsResult in impl<B: Below> Program<B>
callpath::Program::list_tools_on_a_hub(&self) -> ListToolsResult in impl<B: Below> Program<B>
callpath::Program::new(version: &'static str) -> Result<Self, String>
callpath::Program::not_served(&self, name: &str) -> String in impl<B: Below> Program<B>
callpath::Program::opening(&self, connection: &Connection, held_in_memory: bool) -> InitializeResult in impl<B: Below> Program<B>
callpath::Program::over(below: B, version: &'static str, left_out: &[StepFour]) -> Result<Self, String> in impl<B: Below> Program<B>
callpath::Program::prepare(&self, name: &str, args: Option<Map<String, Value>>, connection: &Connection, facts: &CallFacts<B::Design>, counts: &Counts) -> Stage<Ready<B::Design>> in impl<B: Below> Program<B>
callpath::Program::prepare_traced(&self, name: &str, args: Option<Map<String, Value>>, connection: &Connection, facts: &CallFacts<B::Design>, counts: &Counts, trace: &mut Trace) -> Stage<Ready<B::Design>> in impl<B: Below> Program<B>
callpath::Program::run(&self, design: &B::Design, ready: Box<Ready<B::Design>>, facts: &CallFacts<B::Design>) -> Result<CallToolResult, ErrorData> in impl<B: Below> Program<B>
callpath::Program::run_call(&self, design: &B::Design, name: &str, args: Option<Map<String, Value>>, connection: &Connection, facts: &CallFacts<B::Design>, counts: &Counts) -> Result<CallToolResult, ErrorData> in impl<B: Below> Program<B>
callpath::Program::run_traced(&self, design: &B::Design, ready: Box<Ready<B::Design>>, facts: &CallFacts<B::Design>, trace: &mut Trace) -> Result<CallToolResult, ErrorData> in impl<B: Below> Program<B>
callpath::Program::where_to_look(&self) -> String in impl<B: Below> Program<B>
callpath::Program::writes(&self, name: &str) -> Option<bool> in impl<B: Below> Program<B>
callpath::Ready::writes(&self) -> bool in impl<D: Opened> Ready<D>
callpath::below::Below::carry_on(&self, walks: &mut Self::Walks<'_>, far: &mut Self::Far<'_>, carried: &mut Carried)
callpath::below::Below::check_writer(&self, view: &<Self::Design as Opened>::View, facts: &WriterFacts) -> Result<Result<(), String>, GraphError>
callpath::below::Below::credit(&self, batch: &mut <Self::Design as Opened>::Batch) -> Result<(), GraphError>
callpath::below::Below::far_ends<'a>(&self, finder: &'a dyn Finder<Self::Design>, named: NamedElsewhere) -> Self::Far<'a>
callpath::below::Below::fixed_text(&self) -> &'static str
callpath::below::Below::held_elsewhere(&self, finder: &dyn Finder<Self::Design>, here: &str, of: &str, written: &[Written], until: &Until) -> HeldElsewhere
callpath::below::Below::goes_on(&self, batch: &<Self::Design as Opened>::Batch, said: &Said, held: &tools::increment::Held) -> Option<Answer>
callpath::below::Below::goes_on_as_it_is(&self, view: &<Self::Design as Opened>::View, said: &Said, held: &tools::increment::Held) -> Option<Answer>
callpath::below::Below::increment(&self, view: &<Self::Design as Opened>::View, found: Option<&<Self::Design as Opened>::View>, tool: &str, wrote: &Wrote, said: &Said, held: &tools::increment::Held) -> (Option<Map<String, Value>>, tools::increment::Held)
callpath::below::Below::known(&self, far: &Self::Far<'_>, id: &str) -> Option<Beside>
callpath::below::Below::left_unanswered(&self, view: &<Self::Design as Opened>::View, wrote: &Wrote) -> (Option<Value>, u64)
callpath::below::Below::links_to_nothing(&self, design: &Self::Design, exports: &dyn Exports, argument: Argument<'_, '_>) -> Result<Option<String>, GraphError>
callpath::below::Below::mark(&self, member: &str, view: &<Self::Design as Opened>::View, passed: &BTreeSet<String>, reply: &mut Value)
callpath::below::Below::mark_words(&self, member: &str, view: &<Self::Design as Opened>::View, passed: &BTreeSet<String>, words: &str) -> String
callpath::below::Below::may_belong_lower(&self, view: &<Self::Design as Opened>::View, wrote: &Wrote) -> Option<Value>
callpath::below::Below::not_served(&self, name: &str) -> String
callpath::below::Below::now_refuted(&self, batch: &<Self::Design as Opened>::Batch, answer: Answer) -> Answer
callpath::below::Below::open_across(&self, finder: &dyn Finder<Self::Design>, until: &Until) -> Option<OpenAcross>
callpath::below::Below::picture(&self, finder: &dyn Finder<Self::Design>, here: &str, standing: bool, until: &Until) -> Result<Picture, String>
callpath::below::Below::places(&self, finder: &dyn Finder<Self::Design>, here: &str, until: &Until) -> Option<Places>
callpath::below::Below::read_for_one_held(&self, far: &mut Self::Far<'_>, id: &str, held: Box<dyn Held<Self::Design>>, until: &Until) -> Result<Box<dyn Held<Self::Design>>, NotFound>
callpath::below::Below::read_for_the_one_here(&self, far: &mut Self::Far<'_>, id: &str, design: &Self::Design, until: &Until) -> Result<Option<Beside>, NotFound>
callpath::below::Below::read_since(&self, batch: &<Self::Design as Opened>::Batch, sent: &AsRead) -> Result<Option<String>, GraphError>
callpath::below::Below::served(&self) -> &'static [Tool<Self::Design>]
callpath::below::Below::set_out(&self, design: &Self::Design, view: &<Self::Design as Opened>::View, argument: Argument<'_, '_>) -> Result<Option<Carried>, String>
callpath::below::Below::tied(&self, finder: &dyn Finder<Self::Design>, here: &str, until: &Until) -> Option<Tied>
callpath::below::Below::walks<'a>(&self, finder: &'a dyn Finder<Self::Design>, clock: Clock, stop: StopSignal) -> Option<Self::Walks<'a>>
callpath::below::Below::with_no_module(&self, view: &<Self::Design as Opened>::View, wrote: &Wrote) -> Option<Value>
callpath::below::Below::worked_out_again(&self, batch: &<Self::Design as Opened>::Batch, answer: Answer) -> Answer
callpath::below::Below::written(&self, batch: &<Self::Design as Opened>::Batch) -> Result<Option<Value>, GraphError>
callpath::below::Below::written_once(&self, view: &<Self::Design as Opened>::View, made: &Made) -> Vec<Written>
callpath::join(base: &str, ours: &str, theirs: &str, decided: &[(String, String)]) -> Result<Joined, String>
callpath::key_spaces() -> Vec<KeySpace>
callpath::listing::Listing::new<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Result<Self, String>
callpath::listing::Listing::result(&self) -> ListToolsResult
callpath::listing::Listing::result_on_a_hub(&self) -> ListToolsResult
callpath::listing::Listing::tools(&self) -> &[Tool]
callpath::look_first(place: &Place) -> Result<(), String>
callpath::put_together(place: &Place, store: Store, new: Option<(String, String)>) -> Result<Assembled, String>
callpath::reply::refused_before_running(words: String) -> CallToolResult
callpath::skill_offers() -> Vec<SkillOffer>
tools::answer::Answer::commits(&self) -> bool
tools::answer::Answer::data(value: Value) -> Self
tools::answer::budget::chars_of(v: &Value) -> usize
tools::answer::budget::fair_share(sizes: &[usize], room: usize) -> usize
tools::answer::budget::hold_a_merged_search(reply: Value, budget: usize) -> Value
tools::answer::budget::hold_every_design(reply: Value, budget: usize, tool: &str) -> Value
tools::answer::structured_only() -> &'static str
tools::arguments::check(schema: &Map<String, Value>, args: &Map<String, Value>) -> Vec<Violation>
tools::arguments::refusal(tool: &str, violations: &[Violation], transport: Transport) -> String
tools::as_read::AsRead::is_empty(&self) -> bool
tools::as_read::AsRead::of(sent: Option<&Value>) -> Self
tools::as_read::refused<B: Below>(reader: &dyn Reader, sent: &AsRead) -> Result<Option<String>, GraphError>
tools::as_read::written<B: Below>(batch: &B::Batch) -> Result<Option<Value>, GraphError>
tools::assemble::Assembled::design(&self) -> &B::Design in impl<B: Below> Assembled<B>
tools::assemble::Assembled::id(&self) -> String in impl<B: Below> Assembled<B>
tools::assemble::Assembled::name(&self) -> String in impl<B: Below> Assembled<B>
tools::assemble::Assembled::pins(&self) -> Result<Vec<Pin>, GraphError> in impl<B: Below> Assembled<B>
tools::assemble::Assembled::search(&self) -> &B::Search in impl<B: Below> Assembled<B>
tools::assemble::Assembled::take_apart(self) -> Result<B::Store, String> in impl<B: Below> Assembled<B>
tools::assemble::Assembled::views(&self) -> &B::Views in impl<B: Below> Assembled<B>
tools::assemble::put_together<B: Below>(place: &store::Place, store: B::Store, new: Option<(String, String)>) -> Result<Assembled<B>, String>
tools::below::Below::attach_search(design: &Self::Design, place: &IndexPlace, views: Self::Views) -> Result<Self::Search, SearchError>
tools::below::Below::batch(design: &Self::Design, wait: Duration, facts: WriterFacts) -> Result<Self::Batch, GraphError>
tools::below::Below::before(batch: &Self::Batch) -> &Self::View
tools::below::Below::changes_so_far(batch: &Self::Batch) -> Result<Vec<Change>, GraphError>
tools::below::Below::commit(batch: Self::Batch) -> Result<ChangeList, GraphError>
tools::below::Below::compare_changed(batch: &Self::Batch, says: &dyn WhatTheKindsSay, types: &Types<'_>, changed: &[String]) -> Result<ChangedCompared, Failed>
tools::below::Below::compare_files(batch: &Self::Batch, says: &dyn WhatTheKindsSay, types: &Types<'_>, observed: &[ObservedFile], asked: &FilesAsked) -> Result<FilesCompared, Failed>
tools::below::Below::compare_paths(view: &Self::View, types: &Types<'_>, observed: &[ObservedPath], exclusions: &[String], swept_at: Option<&str>) -> Result<PathsCompared, Failed>
tools::below::Below::compare_run(batch: &Self::Batch, types: &Types<'_>, by_id: &[ObservedOutcome], by_file: &[ObservedTestFile], asked: &RunAsked) -> Result<RunCompared, Failed>
tools::below::Below::discard(batch: Self::Batch)
tools::below::Below::export(view: &Self::View, id: &str, stamps: bool) -> Result<ExportDocument, ExchangeError>
tools::below::Below::export_with_words_and_answers(view: &Self::View, id: &str) -> Result<ExportDocument, ExchangeError>
tools::below::Below::external_dependency(batch: &mut Self::Batch, pins: Vec<Pin>, others: &dyn Finder<Self::View>, args: ExternalDependency) -> Result<Declaration, Refused>
tools::below::Below::identity(design: &Self::Design) -> Identity
tools::below::Below::import(design: &Self::Design, import: ToImport<'_>, asks: Asks<'_>) -> Result<ImportReport, ExchangeError>
tools::below::Below::into_store(design: Self::Design) -> Option<Self::Store>
tools::below::Below::name_last_writers(view: &Self::View, document: &mut ExportDocument) -> Result<(), ExchangeError>
tools::below::Below::is_read_only(store: &Self::Store) -> bool
tools::below::Below::let_go(search: &Self::Search)
tools::below::Below::made_under(design: &Self::Design) -> Option<u32>
tools::below::Below::made_since(view: &Self::View, run: &str, record_type: &str) -> Result<Option<u64>, GraphError>
tools::below::Below::mark_ran(batch: &mut Self::Batch, name: &str)
tools::below::Below::neighbours(view: &Self::View, id: &str, link_types: Option<&[String]>) -> Result<Vec<Neighbour>, ViewsError>
tools::below::Below::on_store(store: Self::Store, new: Option<Identity>) -> Result<Self::Design, GraphError>
tools::below::Below::paired_link_refusal(batch: &Self::Batch, link_type: &str, from: &str, to: &str) -> Result<Option<GraphError>, GraphError>
tools::below::Below::receive_from_design(batch: &mut Self::Batch, here: &str, args: ReceiveFromDesign) -> Result<Received, Refused>
tools::below::Below::register_rules(design: &Self::Design) -> Result<(), GraphError>
tools::below::Below::register_views(design: &Self::Design) -> Result<Self::Views, GraphError>
tools::below::Below::seal(design: &Self::Design)
tools::below::Below::search(search: &Self::Search, view: &Self::View, words: &str, record_type: Option<&str>, limit: usize) -> Result<SearchResult, SearchError>
tools::below::Below::send_to_design(batch: &mut Self::Batch, here: &str, args: SendToDesign) -> Result<Sent, Refused>
tools::below::Below::set_beside(batch: &mut Self::Batch, beside: Beside)
tools::below::Below::set_name(batch: &mut Self::Batch, name: &str)
tools::below::Below::set_stop(batch: &mut Self::Batch, stop: StopSignal)
tools::below::Below::store_stats(design: &Self::Design) -> StoreStats
tools::below::Below::upstream_status(kept: KeptOfOthers, others: &dyn Finder<Self::View>, arrived: Instant) -> Result<UpstreamReport, GraphError>
tools::below::Below::view(design: &Self::Design) -> Self::View
tools::below::Below::wait_confirmed(search: &Self::Search) -> Result<(), SearchError>
tools::below::Below::with_beside(view: &Self::View, beside: Beside) -> Self::View
tools::below::Below::with_stop(view: &Self::View, stop: StopSignal) -> Self::View
tools::below::Checks::acknowledgement(view: &dyn Reader, id: &str) -> Result<Option<checks::Acknowledgement>, ChecksError>
tools::below::Checks::answered_of_a_number(view: &dyn Reader, answer_under: &str, named: &[String]) -> Result<Option<(String, String)>, ChecksError>
tools::below::Checks::budgets(view: &dyn Reader, kept: &dyn Kept) -> Result<Vec<reports::budgets::BudgetStands>, ChecksError>
tools::below::Checks::budgets_moved(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<reports::budgets::BudgetMoved>, ChecksError>
tools::below::Checks::built_with_no_requirement(view: &dyn Reader, changes: &[Change]) -> Result<Option<reports::functions::BuiltWithNoRequirement>, ChecksError>
tools::below::Checks::causes_not_looked_for(view: &dyn Reader, kept: &dyn Kept, until: checks::Until) -> Result<Vec<reports::causes_not_looked_for::Owed>, ChecksError>
tools::below::Checks::change_seeds(view: &dyn Reader, change: &str) -> Result<Option<Vec<String>>, ChecksError>
tools::below::Checks::choices_in_doubt(view: &dyn Reader, kept: &dyn Kept) -> Result<reports::doubt::DoubtReport, ChecksError>
tools::below::Checks::closure_report(view: &dyn Reader, kept: &dyn Kept) -> Result<reports::closure::ClosureReport, ChecksError>
tools::below::Checks::drawn(view: &dyn Reader, kept: &dyn Kept) -> Result<reports::drawn::Drawn, ChecksError>
tools::below::Checks::ended_by_the_write(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<reports::beliefs::Ended>, ChecksError>
tools::below::Checks::graph_report(view: &dyn Reader, kept: &dyn Kept) -> Result<reports::graph_report::GraphReport, ChecksError>
tools::below::Checks::happened_by_the_write(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<reports::risks::Happened>, ChecksError>
tools::below::Checks::holds_a_record(view: &dyn Reader, seed: &str) -> Result<bool, ChecksError>
tools::below::Checks::invalidated_verifications(view: &dyn Reader, ids: &[&str]) -> Result<Vec<reports::loop_status::InvalidatedCheck>, ChecksError>
tools::below::Checks::lives_lower(view: &dyn Reader, views: &dyn Kept) -> Result<Vec<reports::lives_lower::LivesLower>, ChecksError>
tools::below::Checks::loop_status_for(view: &dyn Reader, kept: &dyn Kept, contributor: Option<&str>, until: checks::Until) -> Result<reports::loop_status::LoopStatus, reports::loop_status::LoopStatusError>
tools::below::Checks::many_functions(view: &dyn Reader, views: &dyn Kept) -> Result<reports::many_functions::OneBox, ChecksError>
tools::below::Checks::named_in_text(view: &dyn Reader, until: checks::Until) -> Result<Vec<reports::named_in_text::Names>, ChecksError>
tools::below::Checks::named_in_text_by(view: &dyn Reader, of: &graph::Record) -> Result<Option<reports::named_in_text::Names>, ChecksError>
tools::below::Checks::named_in_text_of(after: &dyn Reader, changes: &[Change]) -> Result<Vec<reports::named_in_text::Names>, ChecksError>
tools::below::Checks::no_longer_shown(view: &dyn Reader, views: &dyn Kept, until: checks::Until) -> Result<Vec<reports::what_checks_show::NoLongerShown>, ChecksError>
tools::below::Checks::not_said_of_requirements(view: &dyn Reader, views: &dyn Kept, until: checks::Until) -> Result<reports::not_said_of_requirements::NotSaid, ChecksError>
tools::below::Checks::not_tied(view: &dyn Reader) -> Result<Vec<reports::not_tied::NotTied>, ChecksError>
tools::below::Checks::numbers_with_no_origin(view: &dyn Reader, views: &dyn Kept, until: checks::Until) -> Result<Vec<reports::numbers_with_no_origin::NoOrigin>, ChecksError>
tools::below::Checks::numbers_with_no_origin_of(after: &dyn Reader, changes: &[Change]) -> Result<Vec<reports::numbers_with_no_origin::NoOrigin>, ChecksError>
tools::below::Checks::open_increments(view: &dyn Reader, kept: &dyn Kept) -> Result<reports::loop_status::OpenIncrements, ChecksError>
tools::below::Checks::open_now(view: &dyn Reader, kept: &dyn Kept, held: Option<&str>, until: checks::Until) -> Result<reports::open_now::OpenNow, ChecksError>
tools::below::Checks::open_questions_for(view: &dyn Reader, kept: &dyn Kept, asked_of: Option<&str>) -> Result<Vec<reports::questions::AskedRecord>, ChecksError>
tools::below::Checks::propagate_arriving(view: &dyn Reader, kept: &dyn Kept, here: &str, from: &str, interfaces: &[String], max_depth: usize) -> Result<Option<reports::propagate::Arriving>, ChecksError>
tools::below::Checks::propagate_from(view: &dyn Reader, kept: &dyn Kept, here: &str, seeds: &[String], max_depth: usize) -> Result<reports::propagate::BlastRadius, ChecksError>
tools::below::Checks::read_for_another(view: &dyn Reader, kept: &dyn Kept, design: &str, records: &[String]) -> Result<Vec<far::FarReading>, ChecksError>
tools::below::Checks::reader_lens(view: &dyn Reader) -> Result<reports::loop_status::ReaderLens, ChecksError>
tools::below::Checks::reasoning_of<'a>(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Result<Self::Reasoning<'a>, ChecksError>
tools::below::Checks::reasoning_references(view: &dyn Reader, kept: &dyn Kept, every_reference: fn(&dyn Reader) -> Result<Vec<far::Reference>, GraphError>) -> Result<Arc<Vec<far::Reference>>, ChecksError>
tools::below::Checks::reasoning_report(view: &dyn Reader, kept: &dyn Kept, asked: reports::reasoning_report::Asked<'_>) -> Result<Option<Self::ReasoningReport>, ChecksError>
tools::below::Checks::recorded_answer(view: &dyn Reader, thread: &[ThreadSource], gap_id: &str, affected: &[String]) -> Result<Option<reports::behind::RecordedAnswer>, ChecksError>
tools::below::Checks::records(view: &dyn Reader) -> Result<BTreeMap<String, String>, ChecksError>
tools::below::Checks::region_around(view: &dyn Reader, seed: &str, depth: usize) -> Result<BTreeSet<String>, ChecksError>
tools::below::Checks::repair_report(view: &dyn Reader, kept: &dyn Kept) -> Result<reports::repair::RepairReport, ChecksError>
tools::below::Checks::risks(view: &dyn Reader, views: &dyn Kept, increment: Option<&str>, until: checks::Until) -> Result<reports::risks::Risks, ChecksError>
tools::below::Checks::run_checks(view: &dyn Reader, kept: &dyn Kept, checks: &[&dyn checks::Check], until: checks::Until, call: &str) -> Result<checks::Found, ChecksError>
tools::below::Checks::said_of_delivery(view: &dyn Reader, kept: &dyn Kept, until: checks::Until) -> Result<Arc<reports::said_of_delivery::SaidOfDelivery>, ChecksError>
tools::below::Checks::said_of_delivery_of<'a>(view: &dyn Reader, kept: &dyn Kept, ids: impl IntoIterator<Item = &'a str>) -> Result<reports::said_of_delivery::SaidOfDelivery, ChecksError>
tools::below::Checks::set_acknowledged_apart(view: &dyn Reader, findings: Vec<checks::Finding>) -> Result<checks::SetApart, ChecksError>
tools::below::Checks::settled(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<reports::rests_on::RestsOn>, ChecksError>
tools::below::Checks::shown_or_claimed(view: &dyn Reader, views: &dyn Kept, until: checks::Until) -> Result<reports::what_checks_show::ShownOrClaimed, ChecksError>
tools::below::Checks::sources_changed(view: &dyn Reader, thread: &[ThreadSource], changes: &ChangeList) -> Result<Vec<(String, String)>, ChecksError>
tools::below::Checks::stale_edge_evidence(view: &dyn Reader, id: &str) -> Result<reports::propagate::EdgeProseReport, ChecksError>
tools::below::Checks::still_planned_answer(view: &dyn Reader, gap_id: &str, affected: &[String]) -> Result<Option<String>, ChecksError>
tools::below::Checks::still_rested_on(view: &dyn Reader, views: &dyn Kept, until: checks::Until) -> Result<Vec<reports::beliefs::Ended>, ChecksError>
tools::below::Checks::that_name_in_text(view: &dyn Reader, id: &str, candidates: &[(String, String)]) -> Result<Vec<reports::named_in_text::Named>, ChecksError>
tools::below::Checks::that_name_the_design_pinned(view: &dyn Reader, id: &str, until: checks::Until) -> Result<Vec<reports::named_in_text::Named>, ChecksError>
tools::below::Checks::together_answer(view: &dyn Reader, gap_id: &str, affected: &[String]) -> Result<Option<(String, Vec<String>)>, ChecksError>
tools::below::Checks::turned_refuted(before: &dyn Reader, after: &dyn Reader, changes: &[Change]) -> Result<Vec<Self::Turned>, ChecksError>
tools::below::Checks::unanswered_behind(view: &dyn Reader, withdrawn: &views::Withdrawn, thread: &[ThreadSource], source_type: &str, source: &str, allowance: &mut reports::behind::Allowance) -> Result<Option<reports::behind::Unanswered>, ChecksError>
tools::below::Checks::unanswered_in_design(view: &dyn Reader, kept: &dyn Kept, thread: &[ThreadSource], until: checks::Until) -> Result<Arc<Vec<reports::behind::Unanswered>>, ChecksError>
tools::below::Checks::unclaimed_findings_near(view: &dyn Reader, change_event_ids: &[&str]) -> Result<reports::unclaimed::UnclaimedFindings, ChecksError>
tools::below::Checks::what_next(view: &dyn Reader, kept: &dyn Kept, limit: usize) -> Result<reports::what_next::WhatNext, ChecksError>
tools::below::Checks::with_no_module(view: &dyn Reader, changes: &[Change]) -> Result<reports::functions::WithNoModule, ChecksError>
tools::below::Checks::work_elsewhere(view: &dyn Reader, views: &dyn Kept) -> Result<reports::work_elsewhere::WorkElsewhere, ChecksError>
tools::below::Checks::works_within(view: &dyn Reader, views: &dyn Kept, seeds: &[String]) -> Result<reports::works_within::WorksWithin, ChecksError>
tools::below::Checks::written_lower(view: &dyn Reader, changes: &[Change]) -> Result<Vec<reports::lives_lower::LivesLower>, ChecksError>
tools::below::Kinds::add_artifact(batch: &mut dyn Writer, args: artifact::register::AddArtifact, nulled: &[String]) -> Result<artifact::register::Added, Refused>
tools::below::Kinds::add_capability(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: capability::AddCapability, nulled: &[String]) -> Result<capability::Added, Refused>
tools::below::Kinds::add_change_event(batch: &mut dyn Writer, args: change_event::AddChangeEvent, nulled: &[String]) -> Result<change_event::ChangeAdded, Refused>
tools::below::Kinds::add_component(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: component::AddComponent, nulled: &[String]) -> Result<component::Added, Refused>
tools::below::Kinds::add_constraint(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: constraint::AddConstraint, nulled: &[String]) -> Result<constraint::Added, Refused>
tools::below::Kinds::add_decision(batch: &mut dyn Writer, search: &dyn ReadsAlike, this_design: &str, args: decision::AddDecision, nulled: &[String]) -> Result<decision::DecisionAdded, Refused>
tools::below::Kinds::add_epoch(batch: &mut dyn Writer, args: epoch::AddEpoch, nulled: &[String], planned: bool) -> Result<epoch::Written, Refused>
tools::below::Kinds::add_inference(batch: &mut dyn Writer, args: &typed_links::step::AddInference, nulled: &[String], says_both: &dyn Fn(&Record) -> bool) -> Result<typed_links::step::StepWritten, Refused>
tools::below::Kinds::add_interface(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: interface::AddInterface, nulled: &[String]) -> Result<interface::Added, Refused>
tools::below::Kinds::add_release(batch: &mut dyn Writer, args: epoch::AddRelease, nulled: &[String]) -> Result<epoch::Written, Refused>
tools::below::Kinds::add_requirement(batch: &mut dyn Writer, search: &dyn ReadsAlike, args: requirement::AddRequirement, nulled: &[String]) -> Result<requirement::Added, Refused>
tools::below::Kinds::add_verification(batch: &mut dyn Writer, args: verification::AddVerification, nulled: &[String], reads: &dyn Fn(&dyn Reader, &str) -> Result<String, Refused>) -> Result<verification::Added, Refused>
tools::below::Kinds::answer_question(batch: &mut dyn Writer, named: &str, args: question::AnswerQuestion) -> Result<question::Answered, Refused>
tools::below::Kinds::approver_must_exist(batch: &dyn Writer, approver: Option<&str>, tool: &str) -> Result<Result<(), String>, GraphError>
tools::below::Kinds::ask_question(batch: &mut dyn Writer, args: question::AskQuestion) -> Result<question::Asked, Refused>
tools::below::Kinds::authored_by(batch: &mut dyn Writer, args: typed_links::govern::AuthoredBy) -> Result<Link, Refused>
tools::below::Kinds::built_reading(views: &dyn Results, view: &dyn CommitView, component_id: &str) -> Result<artifact::BuiltReading, ViewsError>
tools::below::Kinds::changed_since(reader: &dyn Reader, now: &Record, mark: &str) -> Result<Option<Vec<String>>, GraphError>
tools::below::Kinds::claim_age(reader: &dyn Reader, record: &Record, today: &str) -> Result<ClaimAge, GraphError>
tools::below::Kinds::claim_region(batch: &mut dyn Writer, claim: &claims::ClaimRegion<'_>, liveness: &dyn Fn(&str) -> claims::Liveness) -> Result<claims::Claim, Refused>
tools::below::Kinds::describe_source(batch: &mut dyn Writer, source: &common::described_source::DescribedSource) -> Result<(), Refused>
tools::below::Kinds::described_sources(reader: &dyn Reader) -> Result<Vec<common::described_source::DescribedSource>, GraphError>
tools::below::Kinds::discontinued(views: &dyn Results, view: &dyn CommitView, id: &str) -> Result<bool, ViewsError>
tools::below::Kinds::draw_edges(batch: &mut dyn Writer, items: &[typed_links::draw::Item], unfit: &[Option<String>], check_only: bool) -> Result<typed_links::draw::Drawn, Refused>
tools::below::Kinds::first_type_holding(reader: &dyn Reader, id: &str) -> Result<Option<String>, GraphError>
tools::below::Kinds::followed(batch: &dyn Writer, asked_for: &[&str]) -> Result<Vec<calculation::Followed>, GraphError>
tools::below::Kinds::genesis(batch: &mut dyn Writer, args: project_start::Genesis) -> Result<project_start::Started, Refused>
tools::below::Kinds::governed_by(batch: &mut dyn Writer, args: typed_links::govern::GovernedBy) -> Result<typed_links::govern::Governed, Refused>
tools::below::Kinds::held_alike(view: &dyn Reader, search: &dyn ReadsAlike, design: &str, from: &str, written: &[common::held_elsewhere::Written]) -> Result<Vec<common::held_elsewhere::HeldAlike>, String>
tools::below::Kinds::includes_all(batch: &mut dyn Writer, args: epoch::includes_all::IncludesAll) -> Result<epoch::includes_all::Manifest, Refused>
tools::below::Kinds::interfaces_not_here(reader: &dyn Reader, pin: &common::pin::Pin) -> Result<Vec<String>, GraphError>
tools::below::Kinds::is_an_agent(reader: &dyn Reader, id: &str) -> Result<bool, GraphError>
tools::below::Kinds::last_written(reader: &dyn Reader, writer: &graph::LastWriter) -> Result<common::last_written::LastWritten, GraphError>
tools::below::Kinds::keep_before_an_import(keeping: &mut Self::Keeping, batch: &mut dyn Writer, prior: &Record, now: &Properties) -> Result<common::keep_prior::Kept, GraphError>
tools::below::Kinds::kept_references(reader: &dyn Reader) -> Result<Vec<(String, String, String)>, GraphError>
tools::below::Kinds::link_artifact(batch: &mut dyn Writer, args: artifact::register::LinkArtifact, target_type: &str) -> Result<artifact::register::Linked, Refused>
tools::below::Kinds::mark_confirmed(batch: &mut dyn Writer, artifact_id: &str, at: &str) -> Result<bool, Refused>
tools::below::Kinds::mark_drift_resolved(batch: &mut dyn Writer, event_id: &str) -> Result<bool, Refused>
tools::below::Kinds::on_link(reader: &dyn Reader, link: &Link) -> Result<Option<common::who_acted::WhoActed>, GraphError>
tools::below::Kinds::on_record(reader: &dyn Reader, record: &Record) -> Result<Option<common::who_acted::WhoActed>, GraphError>
tools::below::Kinds::owner_can_settle(batch: &dyn Writer) -> Result<bool, GraphError>
tools::below::Kinds::pins(reader: &dyn Reader) -> Result<Vec<common::pin::Pin>, GraphError>
tools::below::Kinds::preserve_prior(batch: &mut dyn Writer, prior: &Record, now: &Properties) -> Result<(), GraphError>
tools::below::Kinds::realizes(batch: &mut dyn Writer, artifact_id: &str, target_type: &str, target_id: &str, completeness: Option<&str>, conformance: Option<&str>) -> Result<Properties, GraphError>
tools::below::Kinds::received(reader: &dyn Reader) -> Result<Vec<requirement::handoff::Received>, GraphError>
tools::below::Kinds::record_acknowledgement(batch: &mut dyn Writer, ack: &decision::acknowledge::Acknowledge) -> Result<String, Refused>
tools::below::Kinds::record_drift_event(batch: &mut dyn Writer, event: &artifact::drift::DriftEvent<'_>) -> Result<bool, Refused>
tools::below::Kinds::record_finding(batch: &mut dyn Writer, args: finding::RecordFinding, nulled: &[String]) -> Result<finding::Recorded, Refused>
tools::below::Kinds::record_put_for_finding(batch: &mut dyn Writer, put: &question::PutForFinding) -> Result<String, Refused>
tools::below::Kinds::reference_target(reader: &dyn Reader, id: &str) -> Result<Option<(String, String)>, GraphError>
tools::below::Kinds::references(reader: &dyn Reader) -> Result<Vec<common::design_reference::Reference>, GraphError>
tools::below::Kinds::release_claim(batch: &mut dyn Writer, contributor_id: &str, seed_id: &str) -> Result<bool, Refused>
tools::below::Kinds::require_contributor(reader: &dyn Reader, id: &str, tool: &str, verb: &str) -> Result<Result<(), String>, GraphError>
tools::below::Kinds::resolve(reader: &dyn Reader, given: Option<&str>, id: &str, field: &str) -> Result<String, common::resolve::Unresolved>
tools::below::Kinds::review_relations(batch: &mut dyn Writer, this_design: &str, args: typed_links::review::Review) -> Result<typed_links::review::Reviewed, Refused>
tools::below::Kinds::revise_or_create(batch: &mut dyn Writer, record_type: &str, id: &str, set: Properties) -> Result<Option<Record>, GraphError>
tools::below::Kinds::revision_of(reader: &dyn Reader, prior: &Record, now: &Properties) -> Result<common::keep_prior::Revision, GraphError>
tools::below::Kinds::schedule_accepted(batch: &mut dyn Writer, item_type: &str, item_id: &str, epoch_id: &str) -> Result<(), Refused>
tools::below::Kinds::sent(reader: &dyn Reader) -> Result<Vec<requirement::handoff::Sent>, GraphError>
tools::below::Kinds::set_artifact_checksums(batch: &mut dyn Writer, args: artifact::checksums::SetChecksums) -> Result<artifact::checksums::Checksums, Refused>
tools::below::Kinds::set_capability_status(batch: &mut dyn Writer, args: capability::SetCapabilityStatus) -> Result<capability::StatusMoved, Refused>
tools::below::Kinds::set_closure_criterion(batch: &mut dyn Writer, args: project_start::SetClosureCriterion) -> Result<Record, Refused>
tools::below::Kinds::set_decision_status(batch: &mut dyn Writer, args: decision::SetDecisionStatus) -> Result<decision::StatusMoved, Refused>
tools::below::Kinds::set_interface_spec(batch: &mut dyn Writer, args: interface::SetInterfaceSpec) -> Result<Record, Refused>
tools::below::Kinds::set_quality_target(batch: &mut dyn Writer, args: decision::SetQualityTarget) -> Result<Record, Refused>
tools::below::Kinds::set_requirement_lineage(batch: &mut dyn Writer, args: requirement::SetRequirementLineage) -> Result<Record, Refused>
tools::below::Kinds::set_requirement_status(batch: &mut dyn Writer, args: requirement::SetRequirementStatus) -> Result<requirement::StatusMoved, Refused>
tools::below::Kinds::set_verification_status(batch: &mut dyn Writer, args: verification::SetVerificationStatus) -> Result<verification::StatusMoved, Refused>
tools::below::Kinds::sign_as_approver(batch: &mut dyn Writer, record_type: &str, id: &str, approver: Option<&str>, acted_at: Option<&str>) -> Result<Result<(), String>, GraphError>
tools::below::Kinds::snapshot_before_change(batch: &mut dyn Writer, args: change_event::SnapshotBeforeChange) -> Result<change_event::Recorded, Refused>
tools::below::Kinds::stamp_compared(batch: &mut dyn Writer, verification_id: &str, outcome: &str, at: Option<&str>) -> Result<bool, Refused>
tools::below::Kinds::written(view: &dyn Reader, record_type: &str, id: &str) -> Result<Option<common::held_elsewhere::Written>, GraphError>
tools::below::Plans::accepted_unscheduled(view: &dyn Reader, kept: &dyn Kept, show: usize, until: checks::Until) -> Result<Option<planning::unscheduled::AcceptedUnscheduled>, ChecksError>
tools::below::Plans::arrival_delta(view: &dyn Reader, kept: &dyn Kept, target_type: &str, target_id: &str) -> Result<planning::arrival::ArrivalDelta, ChecksError>
tools::below::Plans::close_increment(batch: &mut dyn Writer, args: planning::close::CloseIncrement, unfinished: &planning::close::Unfinished) -> Result<planning::close::Closed, Refused>
tools::below::Plans::current_increment(view: &dyn Reader, sent: Option<&str>, held: Option<&str>) -> Result<planning::increment::Current, ChecksError>
tools::below::Plans::increment_told_by_the_design(view: &dyn Reader, epoch_id: &str) -> Result<bool, ChecksError>
tools::below::Plans::increments_reached(view: &dyn Reader, kept: &dyn Kept, radius: &reports::propagate::BlastRadius) -> Result<Option<checks::plans::IncrementsReached>, ChecksError>
tools::below::Plans::increments_touched(view: &dyn Reader, ids: &BTreeSet<String>, events: &BTreeSet<String>, open: &[checks::plans::Open]) -> Result<BTreeSet<String>, ChecksError>
tools::below::Plans::left_unmarked(view: &dyn Reader, from: &str, to: &str) -> Result<Option<planning::leaving::Unmarked>, ChecksError>
tools::below::Plans::moved_sooner(before: &dyn Reader, after: &dyn Reader, list: &graph::ChangeList) -> Result<Option<planning::sooner::Sooner>, ChecksError>
tools::below::Plans::next_in_current(view: &dyn Reader, kept: &dyn Kept, held: Option<&str>, show: usize) -> Result<Option<planning::increment::NextInCurrent>, ChecksError>
tools::below::Plans::nothing_left(view: &dyn Reader, ids: &BTreeSet<String>) -> Result<Vec<(String, usize)>, ChecksError>
tools::below::Plans::plan_epoch(batch: &mut dyn Writer, args: epoch::AddEpoch, nulled: &[String], steps: Vec<planning::plan::Step>) -> Result<planning::plan::Planned, Refused>
tools::below::Plans::steps_not_named(view: &dyn Reader, event: &str, named: &BTreeSet<String>) -> Result<Vec<planning::step::Step>, ChecksError>
tools::below::Plans::steps_read(view: &dyn Reader, ids: &[String]) -> Result<Vec<planning::step::Step>, ChecksError>
tools::below::Plans::unfinished_items(view: &dyn Reader, epoch_id: &str) -> Result<planning::close::Unfinished, ChecksError>
tools::below::Plans::unscheduled_among(view: &dyn Reader, accepted: &[(String, String)], open: &[checks::plans::Open]) -> Result<Vec<planning::unscheduled::UnscheduledItem>, ChecksError>
tools::below::ReadsReasoning::of_a_claim(&self, id: &str) -> Result<String, ChecksError>
tools::below::ReadsReasoning::of_a_link(&self, link: &Link) -> Result<Option<Self::OfALink>, ChecksError>
tools::below::ReadsReasoning::of_a_record(&self, record: &Record) -> Result<Self::OfARecord, ChecksError>
tools::below::ReadsReasoning::of_a_step(&self, id: &str) -> Result<Option<Self::OfAStep>, ChecksError>
tools::below::Translates::in_sysml(view: &dyn Reader, kept: &dyn Kept, named: &str) -> Result<Translated, NotTranslated>
tools::exported::Export::put_into<B: Below>(&self, design: &Assembled<B>, stop: graph::StopSignal) -> Result<(), String>
tools::exported::Export::read(text: &str) -> Result<Self, String>
tools::exported::Export::says(&self) -> Exported
tools::exported::ExportFiles::add(&mut self, place: &str, content: &[u8]) -> Result<(), String>
tools::exported::ExportFiles::name(&mut self, stamp: &[u8]) -> Result<(), String>
tools::exported::ExportFiles::together(self) -> Result<Export, String>
tools::exported::join(base: &str, ours: &str, theirs: &str, decided: &[(String, String)]) -> Result<Joined, String>
tools::held_elsewhere::Made::by(wrote: &Wrote) -> Self
tools::held_elsewhere::field(found: &HeldElsewhere, made: &Made, mark: &dyn Fn(&str) -> String) -> Option<Value>
tools::held_elsewhere::written<B: Below>(view: &dyn Reader, made: &Made) -> Vec<Written>
tools::hints::Memory::held_back(&self, now: Instant) -> HeldBack
tools::hints::Memory::pass(&mut self, calls: u64)
tools::hints::Memory::record(&mut self, tool: &str, skill: Option<&str>, offered: &[String], now: Instant)
tools::hints::ids(offers: &[Offer]) -> Vec<String>
tools::hints::offers(reply: &Map<String, Value>, called: &str) -> Vec<Offer>
tools::hints::put_block(reply: &mut Map<String, Value>, offers: &[Offer], budget: usize)
tools::increment::Held::said(&self) -> Option<&str>
tools::increment::Said::of(sent: Option<&Value>) -> Self
tools::increment::after_a_write<B: Below>(view: &dyn Reader, before: Option<&dyn Reader>, tool: &str, wrote: &Wrote, said: &Said, held: &Held) -> (Option<Map<String, Value>>, Held)
tools::increment::refused<B: Below>(view: &dyn Reader, said: &Said, held: &Held) -> Option<Answer>
tools::key_spaces() -> Vec<KeySpace>
tools::left_unanswered::after_a_write<B: Below>(view: &dyn Reader, wrote: &Wrote) -> (Option<Value>, u64)
tools::link_tools::link_tools() -> &'static [LinkTool]
tools::links::node_edges<B: Below>(view: &B::View, reasoning: &B::Reasoning<'_>, read: &Record, q: &EdgeQuery, budget_chars: usize, spent_chars: usize) -> Result<NodeEdges, EdgesError>
tools::list::Entry::access(&self) -> Access
tools::list::Entry::as_served(&self) -> Value
tools::list::Entry::as_served_on_a_hub(&self) -> Value
tools::list::Entry::stays_on_the_hub(&self) -> bool
tools::list::captured() -> &'static [Entry]
tools::list::captured_entry(name: &str) -> Option<&'static Entry>
tools::look_first(place: &Place) -> Result<(), String>
tools::may_belong_lower::after_a_write<B: Below>(view: &dyn Reader, wrote: &Wrote) -> Option<Value>
tools::now_refuted::said<B: Below>(batch: &B::Batch, answer: Answer) -> Answer
tools::on_checks::findings<B: Below>(view: &dyn CommitView, views: &dyn Results) -> Result<Findings, checks::ChecksError>
tools::on_checks::names_raised() -> Vec<checks::FindingName>
tools::on_checks::propagate::set_out<'a, B: Below>(design: &Assembled<B>, view: &B::View, arg: impl Fn(&str) -> Option<&'a Value>) -> Result<Option<Carried>, String>
tools::on_checks::propagate::size_held(reply: &Value) -> usize
tools::on_exchange::keeping_earlier<B: Below>() -> impl FnMut(&mut dyn Writer, &Record, &Properties) -> Result<EarlierContent, GraphError>
tools::on_exchange::settling() -> Vec<SettleRule>
tools::on_links::invalid_pair_detail(from_type: &str, to_type: &str) -> String
tools::opening::fixed_text() -> &'static str
tools::put_together(place: &Place, store: Store, new: Option<(String, String)>) -> Result<Assembled, String>
tools::served::Folders::places(&self, path: &str) -> Vec<std::path::PathBuf>
tools::served::Opened::commit(batch: Self::Batch) -> Result<graph::ChangeList, graph::GraphError>
tools::served::Opened::discard(batch: Self::Batch)
tools::served::Opened::identity(&self) -> graph::Identity
tools::served::Opened::index(&self) -> &Self::Search
tools::served::Opened::kept(&self) -> &Self::Views
tools::served::Opened::made_under(&self) -> Option<u32>
tools::served::Opened::reads(&self) -> u64
tools::served::Opened::seen(&self, stop: graph::StopSignal, beside: Option<graph::Beside>) -> Self::View
tools::served::Opened::whole(&self) -> &Self::Design
tools::served::Opened::write(&self, wait: std::time::Duration, facts: graph::WriterFacts, stop: graph::StopSignal, beside: Option<graph::Beside>) -> Result<Self::Batch, graph::GraphError>
tools::served::Tool::access(&self) -> Access in impl<D: Opened> Tool<D>
tools::served::every_tool<B: Below>() -> Vec<Tool<Assembled<B>>>
tools::served::named<'a, D: Opened>(tools: &'a [Tool<D>], name: &str) -> Option<&'a Tool<D>>
tools::served_tool(name: &str) -> Option<&'static Tool>
tools::served_tools() -> &'static [Tool]
tools::skill_offers::skill_offers() -> Vec<SkillOffer>
tools::unknown_tool::refused(name: &str) -> String
tools::with_no_module::after_a_write<B: Below>(view: &dyn Reader, wrote: &Wrote) -> Option<Value>
tools::worked_out::said<B: Below>(batch: &B::Batch, answer: Answer) -> Answer
tools::writers::names(text: &str, tool: &str) -> bool
```
