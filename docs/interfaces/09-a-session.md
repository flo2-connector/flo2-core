# Interface 9: a session

**Status: proposed on 2026-12-02. On that day the owner agreed the points listed as decided in section 7; the rest
is not agreed yet.** It is one of the interface documents that section 4 of the [module list](../modules.md) calls
for. It says what `host` tells `callpath` about the caller and the connection, once per connection and once per
call.

**Built:** `callpath` holds code, since build 1 of 8.

A session whose caller the gateway names came with build 7, step 4, on 2026-12-21, a claim honoured on another
connection that passes the same seat with its sixth step, and the stop of a call when the program stops, with its
grace, with its eighth: hosted, the way of running names the gateway, a caller is established by it or by nothing
(`Established::Gateway`, `Established::NotEstablished`), the seat and the owners are filled in behind it, and a
call's time raises the stop signal. The hints came with build 6, step 4, and the stop signal around a call's view
and batch with build 6's checks, on 2026-12-20 (section 8).

It is built on [reflow2 as found](../reflow2-as-found.md), section 3, on a reading of reflow2 0.105.0's source for
this document, and on interfaces [4 (a kind's rules)](04-a-kinds-rules.md), [7 (a tool)](07-a-tool.md),
[8 (find a design by its id)](08-find-a-design-by-its-id.md) and
[12 (what the gateway sends)](12-what-the-gateway-sends.md).

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `host` | reads what the connection and the call say, and states each fact with how it was established |
| Uses | `callpath` | decides what each fact allows, and hands on only the part each module below may see |

`callpath` hands on three narrowed parts and never the session itself: **the caller's facts** to a handler
(interface 7), **the writer's facts** to a batch (interface 4), and **the finder** to `hub` (interface 8).

**Where the shape is declared.** `host` may use `callpath`, and `callpath` may not use `host` (the module list). So
the session's shape and the four asks of section 3 are declared in `callpath`; `host` fills a session in and
asks. The owner agreed this on 2026-12-02: it keeps every use between modules one-way, with no new module.

```mermaid
flowchart TB
  client["a client, directly or through the gateway"]
  host["host: reads the connection and the call"]
  callpath["callpath: decides what the facts allow"]
  handler["a handler: the caller's facts"]
  batch["a write batch: the writer's facts"]
  hub["hub: the finder"]
  client -- "a connection, then calls" --> host
  host -- "a session: facts, each with how it was established" --> callpath
  callpath --> handler
  callpath --> batch
  callpath --> hub
```

## 2. What a session holds

### Said once, for a connection

| Fact | What it is |
|---|---|
| The way of running | on a person's own machine, directly or through the holder that serves one design to every session on that machine, with the same facts either way; or hosted behind a gateway (changed 2026-12-05, [detailed design 13](../detailed-design/13-host.md), choice R7) |
| What that way allows | whether a tool may open a file by a path; whether a tool may reach out to another server; whether the design is served for reading only |
| The protocol version agreed | as the client and the server settled it |
| The client's name and version | as the client stated them; a statement, not a proof |
| The running program's version | and whether a newer one has been installed since it started; for `loop_status` and `graph_report` (detailed design 7, choice C4). Added on 2026-12-05, with [detailed design 11](../detailed-design/11-tools.md). Through the holder, a session started by another program than the holder's is told what it is told when the program's file has been replaced: the program serving it is not the one installed (since 2026-12-18, [detailed design 13](../detailed-design/13-host.md), choice R7) |
| The working folder | the folder a relative path a tool is sent is read against: the working folder of the program the caller started, when the holder serves the session; otherwise the serving program's own, as in reflow2. So a path names the same file either way. Every sentence still names the path as it was sent. Added on 2026-12-18, with the holder ([detailed design 13](../detailed-design/13-host.md), choice R7) |
| The design's own folder | on a person's own machine, the folder that holds the design's store folder, found by `host` for each call: a path in a pin is read from it first, and from the working folder where nothing is there ([interface 8](08-find-a-design-by-its-id.md), section 3, "Where a path is"). A path a tool is sent for the call itself, as `import_graph` is, is read from the working folder alone. Hosted there is none. Added on 2026-12-28 |
| Whether the serving process serves other sessions too | yes through the holder, which serves every session on a person's own machine, and hosted; no for a call from the shell that opened the design itself. For `mint_seat`, which says from it whether a claim carrying a seat it mints can be followed, as reflow2's `serving_many_sessions` does. Added on 2026-12-18, with build 6 of 8, step 5 |
| The machine's name | as the system states it (`HOSTNAME`, else `/etc/hostname`, else `unknown-machine`, as reflow2's `machine` reads it), read once by `host`; the start of every seat `mint_seat` hands out. Added on 2026-12-18, with build 6 of 8, step 5 |
| This session's own seat | made by `callpath` once for each connection, from the machine's name, the process's number and the connection's number, as reflow2 makes one for each session; none where the protocol version settled keeps no session (2026-07-28 or later). The seat a claim carries when the call passes none; the seat the gateway names for the caller names no claim's owner, as in reflow2. `callpath` holds it in a register of the seats it made, in the running program only, for as long as the connection lasts, so a seat it made reads `live` while its connection lasts and `gone` after, as reflow2's register of its sessions' seats reads. Added on 2026-12-21, with build 7 of 8, step 6 |

### Said with every call

| Fact | What it is |
|---|---|
| The open design the call came to | held by `host`; not looked into by `host` |
| Who the call writes for | a contributor's id, or nobody |
| How that was established | the trusted gateway said so, with its name; the caller said so on a person's own machine; nobody was named, with why; or, hosted, nothing establishes who is calling (no gateway was named at start, or the gateway named nobody on this call), with why in reflow2's words, so the call can read and propose and cannot sign or settle (since build 7 of 8, step 4) |
| The acting agent | the agent making the call for that person, if one was named, and how it was established |
| The seat | the host's short handle for the caller (one agent, one person's app), never a person's name, if one was sent. At most 128 printing characters; anything else is treated as not sent |
| The design's owners, as the host names them | given as information; it grants nothing in the design (rule 5) |
| The finder | interface 8. Made by `host` for the call and already narrowed; on a person's own machine, one that finds the designs the open design pins, each from its export file, read from the two folders above (since 2026-12-22, build 8, step 12), and the empty one while there is no design yet. `callpath` hands it to the tools of `hub` with each found design as a read view that carries the call's stop signal (rule 7). Built on 2026-12-22, with build 8 of 8, step 1. Since step 4 `callpath` also carries a change's spread through it (interface 8, section 3) |
| Why no hub is served | on a call that carried a list of a hub's members which this program does not take: no gateway was named, or it serves one design on a person's own machine; with why, in reflow2's words. The finder then says that there is no hub, and the reply says why ([interface 8](08-find-a-design-by-its-id.md), section 3). Built on 2026-12-22, with build 8 of 8, step 3 |
| When the call arrived, and the stop signal | the stop signal is raised when the client cancels, the connection drops, or the call's time is over. Hosted, a call's time is 300 seconds to start; on a person's own machine there is none ([detailed design 13](../detailed-design/13-host.md), choice R5). Built on 2026-12-20, with build 6's checks: `host` makes a signal for each call and raises it when rmcp cancels the call, which rmcp does when the client sends a cancellation for it and when the connection closes, once the calls still running have had the grace to answer: the 5 seconds of R6, the stop every way of running shares (rule 7). Hosted, the call's time is applied since build 7 of 8, step 4, on 2026-12-21: it runs from when the request reached the door, and at its end `host` raises the signal ([detailed design 13](../detailed-design/13-host.md), section 3, "What a session is filled in with") |
| What the caller has done so far on this connection | the counts of its reads and writes, each seat's apart and the connection's own when no seat is sent, and whether they are counted at all (section 7) |
| What the caller has said and been asked about the increment | for each caller on the connection (the seat sent, or the connection itself when none is) and each design it has written to: the open increment it said it is working on, if it said one; the increment its count runs against; how many writes in a row have touched no open increment (none to three); and whether it has been asked since the count was last at none. `host` makes it empty when the connection opens and hands it with every call; only stage 12 of `callpath` reads and changes it. Designed on 2026-12-16 and built with the third step of the increment "increments have teeth" (section 7; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11). Since the sixth step of the same increment, built on 2026-12-16, `callpath` also reads, of this, the increment the caller said for the design a call is on, and hands it to the handler with the caller's other facts ([interface 7](07-a-tool.md), section 3), so that `what_next` answers inside the increment the session named. That read changes nothing here, and stage 12 stays the one place that does |

## 3. What crosses

| Ask | Given | Answer |
|---|---|---|
| Run this call | the tool's name; the arguments as sent; the session | a reply or a refusal, in the shape interface 10 gives |
| List the tools | the session | the tool list (interface 10) |
| A connection has opened | the connection's facts | the server's name, version and opening instructions. `callpath` takes the fixed text of the instructions from `tools`, beside the tool list, and adds the lines that depend on how the program was started and on who is calling, from the session's facts (both decided on 2026-12-04; [interface 16](16-the-skill-texts.md), section 6) |
| A connection has closed | the session | done; nothing of the session is kept |

All four are asked by `host` of `callpath`.

## 4. Rules that hold

1. **`host` establishes; `callpath` decides.** `host` never looks inside a design, so it cannot check that a
   named person is one of the design's contributors. `callpath` does, through `kinds` (interface 7, stage 4).
2. **Every fact says how it was established.** A rule that needs proof, such as the owner's signature, can tell
   "the gateway said so" from "the caller said so about itself".
3. **What a caller says about itself is trusted only as far as the way of running allows.** On a person's own
   machine the caller's word is taken, as in reflow2. Hosted, only the gateway names the caller; with no gateway
   declared, reads and proposals work and no call can sign or settle intent (interface 12).
4. **Nothing a tool needs in order to be right may live only in the session.** A session may end between any two
   calls. A claim on part of a design is a record in the design, and the seat that owns it is stored with it: the
   seat the claim tools are passed, else the session's own (since 2026-12-21, build 7, step 6). The seat the gateway
   names for the caller names no claim's owner, as in reflow2. The seat the host sends is also there for the hints,
   which are remembered for each design and each seat, or each connection when no seat is sent (interface 7, section
   8). What the session holds about the increment (section 2) keeps to this rule: it changes what a write's reply
   says, and never whether a write is made or what it writes. A session that ends loses it, and the next one starts
   from the increment the design works out, with a count of none.
5. **The host's list of owners grants nothing.** Who may settle intent is decided by the design's own
   contributors and signatures (interface 4).
6. **A handler never sees the session.** It sees the caller's facts. `kinds` sees only the writer's facts. `hub`
   sees only the finder.
7. **The stop signal reaches every read.** `callpath` puts it around the view or the batch before the handler
   runs (interface 3), and the view the batch writes over with it. Once it is raised, the next pull on a stream of
   any of them ends as "stopped", and a write whose signal is raised before its commit is discarded: nothing of it
   is written. A cancelled call's answer is not sent; rmcp drops it. Built on 2026-12-20, with build 6's checks
   (section 8). Before then a served call's view had no signal around it: the call's facts held none, `callpath`
   took the view and the batch bare, and `host` did not watch rmcp's cancellation of a call, so a cancelled call
   read on to its end and a cancelled write committed. An import opens its batch in `exchange`, inside the
   handler, so `callpath` hands the signal to the handler with the design, and `exchange` puts it around the import
   batch and the view it writes over and looks at it before each record and link of the file: an import or a check
   stopped before its commit lets its batch go, writes nothing, and ends in the words of a stopped write.
8. **A session is one caller's.** Two connections never share one, whichever design they are on. Where a gateway sends
   the calls of several callers over one connection, each seat it names is a caller, and what is kept of the increment
   is kept for each apart, as are the counts of its calls (sections 2 and 7; since 2026-12-28).

## 5. Failures

| Failure | When | What the caller is told |
|---|---|---|
| Intent settled or signed with nobody named | a write that would settle intent or sign, when the session names no one (`kinds`' owner's-word rules, interface 4) | in reflow2's words, what was not set, and that nothing was written. A write with nobody named that settles and signs nothing runs and credits nobody, as in reflow2 |
| The named writer, or the named acting agent, cannot be recorded in this design | `callpath`'s check through `kinds`, stage 4 | the id, why, and that nothing was written, in reflow2's words |
| Served for reading only, on a write | the way of running says so | that this server does not write |
| The design cannot be opened now | hosted, with every open design busy | to try again shortly (interface 12) |

Corrected on 2026-12-05, with [detailed design 12](../detailed-design/12-callpath.md): the first row said a write with nobody
named is refused. reflow2 0.105.0 refuses no write for want of a name: such a write runs and credits nobody,
and only settling intent or signing is refused, by the owner's-word rules (interface 4), as interface 12, rule 3
says ("reads and proposals work").

## 6. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered (reflow2 as found) |
|---|---|---|
| The session is fields of the service object, which every handler can read and change | a value `host` makes and `callpath` narrows | section 1 |
| Each open design has its own service and its own sessions | one host holds the sessions; a design holds none | section 3, hosting |
| The acting agent is found by scanning every contributor for the client's name, under the design's lock, on every call | taken only when the call or the gateway names it; nothing is scanned (section 7) | section 3; section 8 |
| When a connection opens, the client's name is written to a file beside the store and a line to the usage file, on the worker thread | nothing is written: no usage line (decided on 2026-12-03; interface 7, section 8), and the client's name is kept in the session only (decided on 2026-12-05, section 7) | section 3 |
| State is kept per session, per design, per process and in files beside the store | per call and per connection in the session; everything else in the design | section 3, hosting |

## 7. Decided by the owner, and not decided

Decided earlier, and repeated here because this interface depends on it: flo2-core runs on a person's own machine
and hosted behind flo2.io.

Decided on 2026-12-02:

- **Where the session's shape is declared.** In `callpath`; `host` fills a session in and asks (section 1).
- **What is kept between calls.** The counts of a caller's reads and writes are kept where a connection lasts,
  and the session says "not counted" where it does not, as reflow2 does today when it has no session. reflow2
  0.105.0 already answers a later protocol version that treats each call on its own, and `loop_status` uses the
  counts to say that a write is owed after many reads. Each seat a gateway names is counted apart, and the calls that
  name none are counted as the connection's own (the owner's word of 2026-12-28; reflow2 counts every call over a
  connection as one session's). At most 1,024 callers are remembered on a connection, and the one that called longest
  ago is let go first.
- **How the acting agent is found.** It is taken only when the call or the gateway names it. Guessing it from the
  client's name is dropped. Step 4's count found seven reflow2 0.105.0 tests that depend on the guess, all in one
  file, and the owner decided the same day that they are named differences and are not restated
  ([the checks](../checks.md), section 6).
- **Whether flo2-core checks a signed token itself.** No, to start: trusted gateway only (interface 12). reflow2
  can sit behind a trusted gateway or check a signed token on its own.
- **Which protocol versions are answered.** The ones reflow2 0.105.0 answers, so a client that works with it works
  here.

Decided on 2026-12-05, with [detailed design 11](../detailed-design/11-tools.md):

- **The session says the running program's version** (section 2). The checks design relied on it (choice C4)
  and no interface had listed it.

Decided on 2026-12-05, with [detailed design 12](../detailed-design/12-callpath.md):

- **The client's name is kept in the session while the connection lasts, written nowhere, and handed to no
  handler** (choice P4). reflow2 writes it to a file beside the store, with a usage line; read from its source,
  both are read only by `usage_report`, which is not one of the 76, and no handler of the 76 reads the name.
- **A write with nobody named runs and credits nobody**, as in reflow2 (section 5, corrected).

Decided on 2026-12-05, with [detailed design 13](../detailed-design/13-host.md):

- **Two sessions on one design on a person's own machine share it through a holder** (choice R7). The holder
  listens on a local socket that only the person's account can open, and each connection to it is a session of
  its own (rule 8). Built on 2026-12-18, with build 6: every session goes through the holder, and a connection to
  it has the facts the program would have had serving the design itself, the working folder among them
  (section 2). A socket, log or folder of the holder's removed while it runs is made again, and the sessions on it
  go on; a session started meanwhile joins the same holder ([detailed design 13](../detailed-design/13-host.md),
  choice R7).
- **A call's time** (choice R5): hosted, 300 seconds to start; on a person's own machine, none.

Settled by the owner on 2026-12-16, for the third step of the increment "increments have teeth": a session may
say it is on another increment than the one the design works out, and what it says holds for that session; the
count of writes outside the increments is the session's; and nothing of either is stored in the design.

Designed on that word, the same day, with [interface 10](10-the-tools-as-a-client-sees-them.md), section 11, and
built with that step:

- **The session that holds it is the connection** (rule 8), and nothing wider: it is not kept for the running
  program or for a thread. Over stdio a session lasts from the client's opening of the connection to
  the end of the program's input, and a program started again has forgotten it. Through the holder each
  connection has its own, so two sessions on one design are counted and asked apart. A call made from the shell
  with `--call` is a session of one call: what it says holds for that call, and it is never asked.
- **It is kept for each design apart.** A connection that reaches several designs, through a hub or hosted, says
  its increment and is counted on each design by that design's id. One connection keeps at most 1,024 entries, each a
  caller on a design, and the one written to longest ago is let go first, so a connection's memory does not grow with
  the designs it visits or the callers sent over it.
- **It is written nowhere**: not in the design, not beside the store, not in an export, not in a log.
- **On one connection each seat has its own** (since 2026-12-28). flo2.io's gateway sends every caller of a design over
  one connection and names a seat with each call. As first built, what was said was the connection's, so what one
  caller said was applied to the others, other people among them. A call that sends no seat is the connection's own.
  A seat's memory lasts as long as the connection it came over: the same seat on another connection has said nothing.
- **A call that is refused changes none of it**, and neither does a read.
- **A read is handed what the session said, and changes none of it** (built on 2026-12-16, with the sixth step of
  the same increment). The owner's requirement for that step is that `what_next` ranks first what is scheduled for
  the increment being worked on. What a session says holds for that session, so the increment it said is handed to
  every handler with the caller's facts, and `what_next`'s reads it
  ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "`what_next`: the reply field
  `current_increment`"). An increment the session said that is no longer open is said on that read, in the sentence
  a write says, and on every read after it until the session's next write, which says it once and lets it go: a read
  lets go of nothing. A session of one call has said nothing.

Not decided: nothing on this interface's own list.

## 8. What a check of this interface would show

For step 4.

- Hosted with no gateway declared, a call that names its own writer can read and propose, and cannot sign or
  settle intent. Built on 2026-12-21 (build 7 of 8, step 4), over HTTP
  (`crates/host/tests/over_http.rs::with_no_gateway_a_call_reads_and_proposes_and_cannot_sign_or_settle`), and in
  the facts `host` fills in
  (`crates/host/src/session.rs::with_no_gateway_named_the_callers_word_signs_nothing_and_no_seat_or_owner_is_read`).
- The same tool call gives the same reply on a connection that has made a hundred calls and on a new one, apart
  from the counts and a write's `increment` (since the third step of the increment "increments have teeth",
  built on 2026-12-16). Since the sixth step of that increment, built the same day, `what_next`'s
  `current_increment` is a third thing apart: it names the increment the caller said, when it said one. Built
  on 2026-12-20, over the program's input and output through the holder, on two designs written alike with no open
  increment: eleven reads and a write, made on a connection after a hundred calls and on a new one, are answered
  alike, the times the records were written and the folders set aside, except `loop_status`' `session` block,
  which holds the counts
  (`crates/host/tests/over_stdio.rs::the_same_call_gives_the_same_reply_after_a_hundred_calls_as_on_a_new_connection`).
- What one connection says with `working_on` is not seen by another connection on the same design, nor what one seat says
  by another seat on the same connection (`callers_on_one_connection_do_not_share_a_count_or_what_was_said`, in
  `crates/host/tests/the_current_increment.rs`); three writes
  outside the increments on one connection are asked there and not on the other; and a connection that closes
  and opens again starts from the increment the design works out (section 7). Built on 2026-12-16 with two
  memories on one open design, and one memory on two open designs, for the program had no hub path then
  (`crates/host/tests/the_current_increment.rs`). Since 2026-12-18, with the holder of build 6, two sessions on one
  design are two connections to it, and that is held too, over the program's input and output
  (`crates/host/tests/the_holder.rs`). The hints are held the same way since build 6, step 4: an end-of-batch
  hint offered on one connection that sends no seat is held back on the next write over it and not over another
  (detailed design 12, choice P3; `crates/host/tests/the_stages.rs`).
- A relative path a tool is sent names the same file through the holder as when the program the caller started
  serves the design itself (section 2, the working folder; `crates/host/tests/the_holder.rs`).
- A claim made on one connection is honoured on another that passes the same seat to the claim tools. Built on
  2026-12-21 (build 7, step 6), through the stages: a claim made under a seat on one connection is the claim the
  other makes again under it, and the other releases it; a seat the gateway names for one caller is the claim's on
  neither connection; and with none passed, each connection claims under its own seat, read `live` while its
  connection lasts and `gone` after (`crates/host/tests/the_stages.rs`, its tests
  `a_claim_made_on_one_connection_is_honoured_on_another_that_passes_the_same_seat` and
  `with_no_seat_named_each_connection_claims_under_its_own`).
- A cancelled call stops reading (read counter stops rising) and writes nothing. Built on 2026-12-20 (rule 7).
  Through the stages `host` runs, with the read counter: a read whose signal is raised before it reads almost
  nothing, one raised once a tenth of the read is done reads under a tenth more, and a write raised before its commit
  discards its batch and writes nothing
  (`crates/host/tests/the_stages.rs::a_cancelled_call_stops_reading_and_writes_nothing`). Over the program's input
  and output, a write of two thousand records sent with its cancellation on its heels writes none of them, no
  answer to it is sent, and the session goes on; the same write not cancelled writes them all
  (`crates/host/tests/over_stdio.rs::a_write_the_client_cancels_writes_nothing`). A batch with the signal around it
  ends its streams, and those of the view it writes over, as "stopped"
  (the shared `graph`'s `tests/graph_own.rs::a_stop_signal_put_around_a_batch_stops_its_streams_and_the_view_it_writes_over`).
  An import of a file that changes 3,000 records the design holds, raised before it or once it has read a tenth of
  what its check reads whole, writes nothing (the commit number is unchanged and every record says what it said)
  and reads under a tenth more; a check raised before it ends as stopped, having read almost nothing; the same
  import not stopped writes the file whole
  (`crates/host/tests/the_stages.rs::a_cancelled_import_writes_nothing_and_a_cancelled_check_ends`).
- No handler's source names the session (read from the crates' sources and held by the types).
- A call on a design of 10,000 contributors reads the same number of records to establish its caller as on a
  design of ten (read counter). Built for refusals on 2026-12-15, at one contributor and 1,001
  (`crates/host/tests/the_stages.rs::a_writer_the_design_does_not_hold_is_refused_before_a_batch_is_opened_and_no_contributor_is_scanned`),
  and for calls that succeed on 2026-12-20: a write naming its writer and acting agent, and a read, read the same
  outside their handlers at 10 contributors and at 10,000
  (`crates/host/tests/the_stages.rs::a_call_that_succeeds_reads_the_same_to_establish_its_caller_at_ten_contributors_and_at_ten_thousand`).

## 9. The names in the code

Every name `callpath` makes public for a session's facts, beside what it belongs to in this document; the rest of
`callpath`'s names are in [interface 7](07-a-tool.md), section 10. A test reads both sections and fails when they
and the module's public names differ, either way (`crates/host/tests/public_names.rs`; `callpath` came under it
on 2026-12-15). Changing what `callpath` offers means changing these tables in the same pull request.

| What it belongs to | Names in `callpath` |
|---|---|
| How the program is running, and what that way of running allows (section 2) | `callpath::session::WayOfRunning`, `callpath::session::Allows` |
| The facts said once, for a connection; and the two folders a path in a pin is read from, one rule for `host` and `tools`, whose it is (added 2026-12-28) | `callpath::session::Connection`, `callpath::Folders` |
| The facts said with every call; a call on a person's own machine that names nobody; the seat as sent | `callpath::session::CallFacts`, `callpath::session::CallFacts::nobody_named`, `callpath::session::CallFacts::with_seat` |
| A named contributor, and how a fact about the caller was established (rule 2) | `callpath::session::Named`, `callpath::session::Established` |
| The counts of reads and writes of each caller on a connection, where a connection lasts (section 7) | `callpath::session::Counts`, `callpath::session::Counts::count`, `callpath::session::Counts::read` |
| A connection's memory of the increment, kept for each caller and each design it writes to (section 2), and a call's facts handed that memory: `host` makes one for a connection, hands it with every call and does not look inside it | `callpath::session::Increments`, `callpath::session::CallFacts::with_increments` |
| A call's stop signal, said with every call (section 2 and rule 7): `host` makes one for each call and raises it, and asks it while the call waits for another design to open (since 2026-12-22); `callpath` puts it around the view or the batch (added 2026-12-20), and `host` around the import of a pinned design's export (added 2026-12-22) | `callpath::session::Stop`, `callpath::session::Stop::raise`, `callpath::session::Stop::is_raised`, `callpath::session::Stop::signal` |
| The finder of a call (section 2; [interface 8](08-find-a-design-by-its-id.md)): put among the call's facts by `host`, and as a tool of `hub` is handed it (added 2026-12-22) | `callpath::session::CallFacts::with_finder`, `callpath::session::CallFacts::others` |

## 10. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request. A call's facts are written over the design its finder hands out, so that
`callpath` is tested on a stand-in: `host` writes `CallFacts`, which stands for `CallFacts<OpenDesign>`.

```text
callpath::session::CallFacts::nobody_named() -> Self in impl<D: Opened> CallFacts<D>
callpath::session::CallFacts::others(&self) -> impl Finder<D::View> in impl<D: Opened> CallFacts<D>
callpath::session::CallFacts::with_finder(self, finder: Arc<dyn Finder<D>>) -> Self in impl<D> CallFacts<D>
callpath::session::CallFacts::with_increments(self, increments: Increments) -> Self in impl<D> CallFacts<D>
callpath::session::CallFacts::with_seat(self, seat: Option<&str>) -> Self in impl<D> CallFacts<D>
callpath::session::Counts::count(&self, seat: Option<&str>, wrote: bool)
callpath::session::Counts::read(&self, seat: Option<&str>) -> (u64, u64)
callpath::session::Stop::is_raised(&self) -> bool
callpath::session::Stop::raise(&self)
callpath::session::Stop::signal(&self) -> graph::StopSignal
```
