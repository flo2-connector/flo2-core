# Detailed design 13: `host`

**Status: agreed by the owner on 2026-12-05** ("yes, agree with the the nine choices and the six changes", to
every recommendation of section 4 and the changes of section 9). It is the last of the thirteen detailed designs
([the order](README.md)). It says how `host` keeps [interface 12 (what the gateway sends)](../interfaces/12-what-the-gateway-sends.md),
fills in [interface 9 (a session)](../interfaces/09-a-session.md) for `callpath`, stands behind the finder of
[interface 8](../interfaces/08-find-a-design-by-its-id.md), and makes the asks of
[interface 1 (storage)](../interfaces/01-storage.md) that are `host`'s. It is built on top of the twelve modules
whose detailed designs were agreed ([1](01-store.md) to [12](12-callpath.md)). Plugin packaging, which is not a
crate, is written here too (section 3, the last part).

**Built:** `host` holds code, since build 1 of 8. More of this document comes in build 8 of 8: the
numbers set from the 100-at-once run. Running hosted, behind the gateway, came with build 7: the hosted flags and the
listener, the folder of designs, the door, each call's metadata, the stop, the container and the release files. The
copy of every design while the program runs was built on 2026-12-22 (build 8, step 5).

It is built on those documents; on the `host` and plugin packaging entries of the [module list](../modules.md); and
on reflow2 0.105.0's source, read for this document:

- in `reflow2-mcp/src`: `main.rs` (3,999 lines: every way of starting, the flags, the stop),
  `registry_http.rs` (1,615 lines: the designs held at once, the door, the busy answers), `registry.rs`,
  `drain.rs`, `file_handles.rs`, `host_gate.rs`, `request_size.rs`, `readiness.rs`, `checkpoint.rs`, `shared.rs`,
  `caller.rs`, `one_shot.rs` and `runtime.rs`;
- in `reflow2-core/src`: `identity.rs` and the store's `backend.rs`;
- the protocol library reflow2 locks, rmcp 3.12.0: its HTTP service and its table of sessions; and, for R3, the
  list of protocol versions in rmcp 3.12.1, its latest release on 2026-12-05; rmcp 3.17.0, taken on
  2026-12-22; and rmcp 3.17.1, taken on 2027-01-01;
- reflow2's release files at v0.105.0: the container image's recipe, the install script and the two set-up
  scripts.

flo2.io's side was read from flo2's main branch: the gateway's client for the engine and its handling of
failures; how it makes a design, copies one, finds a design's folder and moves one to the trash; and the two
operations scripts that start the engine and check it.

## 1. What `host` is for

`host` is the program's outside. It:

- runs the program in each way of starting (section 3);
- speaks the protocol through the official Rust library, rmcp, and holds every connection and every session;
- hosted, finds each design in one folder by its id, opens it, holds it for each call, and closes it when it is
  unused or when room is needed;
- reads what the gateway, or the connection, says about the caller, and fills in a session for `callpath`;
- hosted, limits how many calls run at once and how long one may take;
- stops cleanly.

It never looks inside a design. It may use `callpath` (to answer each connection and each call, and to have a
design put together), `hub` (the finder's shape, which it fills in) and `store` (open, close, copy while open, the
memory limit). It does not use `graph`, `kinds`, `views` or `search`.

## 2. Its parts

One crate, `host`, which builds the one program, `flo2-core`.

| File | What it holds | From reflow2 0.105.0 |
|---|---|---|
| `main.rs` | reads the command line, picks the way of running, sets the memory limit once, starts the runtime | `main.rs` `run`; `runtime.rs` |
| `command.rs` | the flags and settings (choice R8); a flag the chosen way does not read is refused before anything opens | `main.rs` `Cli`; `one_shot.rs`, the checks of a command line |
| `local.rs` | a person's own machine: the design held by one process, made or opened, each call run on it; a session served; and a session's input and output passed through the holder (R7) | `main.rs`, the input-and-output way; `proxy.rs` |
| `holder.rs` | the background holder of one design for every session of one account on one machine: where it is met, who holds it, each connection a session, a call from the shell (R7) | `shared.rs` |
| `shell.rs` | one tool, an import or an export from the shell, through `callpath` (R8); the exit codes | `main.rs` `--call`, `--import`, `--export` |
| `exports.rs` | on a person's own machine, the designs a design pins, read from their export files: the finder of a call there, and what is kept of the files it read (added 2026-12-22, build 8, step 12) | `service/tracked.rs` `read`; `upstream.rs` `observe_one` |
| `export_files.rs` | what is at the path of such an export, one file or a folder of one file for each record and link: a look at it, by which a change is noticed, and the reading of it (added 2026-12-22, build 8, step 12) | `saved_design.rs` `read_items`, `walk` |
| `merging.rs` | git's merge driver for an export: the three files read, the result written over ours, and what a person has to choose, with the commands that finish it (added 2026-12-29) | `main.rs` `--merge-driver`, `--merge-apply` |
| `setting_up.rs` | the files an agent needs, Claude Code or VS Code's with no MCP, written into a repository, refreshed and taken out (added 2026-12-30) | `reflow2_init.py` |
| `hook.rs` | what that agent is told by its hook, at the start of a session and before its end (added 2026-12-30) | `reflow2 hook vscode` |
| `making.rs` | a new store made: the id minted, the identity file written (R1, R2) | `identity.rs` (library), the minting and the file |
| `folder.rs` | a design found in the folder by its identity file (R1) | `registry.rs` `discover` |
| `designs.rs` | hosted, the designs open at once: one open per design, the limit, the least recently used closed, the idle sweep, the holds (R4, R5) | `registry_http.rs`, the router and its slots |
| `door.rs` | the HTTP layers of interface 12, section 5, in order, then the protocol service | `registry_http.rs` `call`; `host_gate.rs`; `request_size.rs` |
| `probes.rs` | the two addresses that say whether the program is alive and ready | `readiness.rs` |
| `session.rs` | a session filled in from the connection and from each call's metadata (interface 9); the finder for each call (interface 8) | `caller.rs`; the metadata reads in `service.rs`; `registry_http.rs` `RegistryHandle` |
| `stopping.rs` | the stop (R6) | `drain.rs` |
| `backup.rs` | a copy of every design while the program runs, when SIGUSR1 asks | `checkpoint.rs`; the copy in `registry_http.rs` |
| `files.rs` | the open-file limit raised and checked at start | `file_handles.rs` |
| `threads.rs` | the threads calls run on, and the stack each is given | `runtime.rs` |
| `below.rs` | the traits `Below` and `Design`: everything `host` asks of the modules below, in one place (added 2026-12-27; section 3, "What `host` asks of the modules below") | none: reflow2's server holds its engine directly |
| `as_it_runs.rs` | `AsItRuns`, which answers them with `callpath` and `store`; the one file here that opens a real store, puts a real design together or runs a call on one, and `main.rs` alone starts on it (added 2026-12-27) | none |
| `alone/` | the tests of `host` with nothing real below it, and the stand-in they run on (added 2026-12-27; section 8) | none |

```mermaid
flowchart TB
  client["a client, or flo2.io's gateway"]
  door["door.rs: probes, host name, size, address, room for a call"]
  designs["designs.rs: open, hold, close"]
  folder["folder.rs: find by the identity file"]
  making["making.rs: a new store and its file"]
  session["session.rs: the session and the finder"]
  local["local.rs and holder.rs: a person's own machine"]
  shell["shell.rs: one call from the shell"]
  callpath["callpath: the stages around each tool"]
  store["store: open, close, copy, memory"]
  client -- "HTTP, hosted" --> door
  client -- "input and output" --> local
  door --> designs
  designs --> folder
  designs --> store
  local --> making
  shell --> making
  making --> store
  door --> session
  local --> session
  shell --> session
  session --> callpath
```

## 3. How each ask is carried out

### What `host` asks of the modules below

Added on 2026-12-27, so that `host` is tested with nothing real below it (the owner's requirement of 2026-12-23).
`below.rs` states every ask as one trait, `Below`, and what `host` looks at in an open design as another, `Design`:

- **of `store`:** look first whether a place may be opened for writing, open it, copy a store while it is open, close
  it; set the memory every store shares, and say what of it is used;
- **of `callpath`, a design:** put one together over a store, new or as it is, and take it apart again; its id, its
  name, its pins, what it says of other designs, the counts of its store, and a copy of it while it is open;
- **of `callpath`, an export:** read one from a text or from the files of a folder, say what it holds, and import it into
  a design in memory;
- **of `callpath`, a call:** the answer to a connection, the two forms of the tool list, whether a tool writes, the
  words for one that is not served, the stages that need no design, and the rest on an open one.

What is handed across are the modules' own values: a place, a refusal of the store, a session's facts, what a call
answered. The finder is not here: it is `hub`'s trait, which `host` answers in `session.rs` and `exports.rs`.

`as_it_runs.rs` is the joining file: each of its functions hands an ask on in one expression and decides nothing. Every
other file is written over the trait, and `main.rs` starts the program on the real modules. What `host` decides is
therefore its own to test: which refusal of a store is waited for and which is said, when a design is closed, that a store
is let go after a failure, which id the identity file follows.

### The ways of starting

| Way | Started as | What it serves |
|---|---|---|
| A person's own machine | `flo2-core`; the place is `--graph-path`, by default `./.flo2/graph` (choice R9) | one design over the program's input and output, passed through the holder, so a second session on the same design shares it (R7) |
| Hosted | `flo2-core --registry-root DIR --http ADDR`, with the gateway named | every design in one folder over HTTP, each at `/g/<id>/` |
| The shell | `flo2-core --call TOOL --args …`, `--import FILE`, or `--export` | one call through `callpath`, printed; then the program ends |

The holder is started by the program itself, never by a person (R7).

**Who the caller is.** On a person's own machine, directly or through the holder, the caller's word is taken
(interface 9, rule 3). Hosted with the gateway named (`--http-trusted-gateway`, or `REFLOW2_TRUSTED_GATEWAY` as
flo2.io sets it), the gateway names the caller. Hosted with none named, nobody can sign or settle intent.
Signed tokens are not checked (interface 12, decided on 2026-12-02).

**Where it listens, hosted:** only on the machine's own loopback address unless the operator names another
(decided on 2026-12-04). The container image names `0.0.0.0:8080` inside the container, as reflow2's does, and
the machine publishes that port on its own loopback address only; flo2.io does this with `127.0.0.1:8900`. The
inspection of the host's setup ([the checks](../checks.md), section 2, row 14) is what shows it.

**As built** (build 7 of 8, step 1, on 2026-12-21; `crates/host/src/command.rs`, `door.rs`, `session.rs`):

- **The hosted flags, under reflow2 0.105.0's names.** `--registry-root`, `--http`, `--http-allow-host`,
  `--http-trusted-gateway` (or `REFLOW2_TRUSTED_GATEWAY`), `--http-max-request-bytes` (or
  `REFLOW2_HTTP_MAX_REQUEST_BYTES`), `--registry-max-open`, `--registry-idle`, `--shutdown-grace` and
  `--store-memory`, each read and refused as reflow2 reads and refuses it, in its words: a size from 64KiB to
  512MiB, 4MiB unless set; an idle time with `s`, `m` or `h`, a bare number minutes, 15m unless set, `0` never; a
  grace with a bare number in seconds, 5s unless set; at least 8 MB of store memory used, 128 unless set. The
  designs open at once start at 64, choice R5's number and flo2.io's, where reflow2 starts at 8 (named in R5 and
  in [interface 12](../interfaces/12-what-the-gateway-sends.md), section 6). The two added flags:
  `--calls-at-once`, 128 unless set, at least 1; `--call-time`, 300s unless set, read as the grace is, and `0`,
  which would be no bound, refused. A third since 2026-12-23: `--replies-kept`, 60s unless set, read as the grace is,
  `0` keeping none (section 3, "Sessions and the protocol library"). `--store-memory` sets the memory every store
  shares before anything can open one.
- **Hosted is `--registry-root` with `--http`.** `--registry-root` alone is refused in reflow2's words. A flag the
  way a command line asks for does not read is refused by name, in the form reflow2 gives a one-shot mode's
  refusal: a hosted flag given to `--call`, `--import`, `--hold` or a session over the input and output, and
  `--graph-path` given with `--registry-root`. Only the command line's words are refused: a setting taken from the
  environment is left alone, so flo2.io, which sets `REFLOW2_TRUSTED_GATEWAY` for every program it starts, makes a
  design as it did. Before this step, each of these flags was refused as unknown.
- **Where it listens.** `--http` is bound exactly as given, as reflow2 binds it, and has no default. A port alone
  (`8900`, `:8900`) names no host and is refused as reflow2 refuses it, with the bind's failure in reflow2's
  shape: `could not bind 8900`, then `Caused by:` and what the system said. So the loopback address is listened on
  when the operator names it, as flo2.io names `127.0.0.1:8900` and its tests `127.0.0.1:0`, and the decision of
  2026-12-04 is kept by the operator's command line and shown by the inspection of the host's setup
  ([the checks](../checks.md), section 2, row 14). Port 0 takes the port the system hands out.
- **What the operator is told**, on the error output, in reflow2's order and words with `flo2-core:` for
  `reflow2:`: the caller rule; the size, when it is not 4 MiB; the warning when it is bound off the machine and no
  host is allowed; and the line flo2.io's gateway reads the port from, `serving over HTTP at
  http://127.0.0.1:N/ — address a design as /g/<graph_id>/.`, with the real port. A last line says what step 1
  serves, and the numbers read for the steps to come.
- **The protocol service.** One rmcp streamable HTTP service, with one table of sessions, served by hyper on
  each connection, as reflow2 serves it. Until the door's layers come (step 3), rmcp's own checks stand in for two
  of them, set from the same flags and answered in rmcp's words: the host names (the loopback names and each
  `--http-allow-host`, 403 otherwise) and the size (413).
- **Where step 1 stops.** No design is found or opened: the folder of designs comes with step 2, the door's
  layers and the probes with step 3, the gateway's metadata with step 4, and the stop with its grace with step 8.
  So the opening, the listing, the discovery and every call are refused, naming the address the request came to
  and the step that finds designs, and nothing is read or written. A request is never dropped, and nothing is
  answered as if a design were there. The first stop signal ends the program with 0: nothing is open to let finish
  or to close.
- **Read from rmcp 3.12.1's source for this step.** One `StreamableHttpService` serves every address: it does not
  look at the path. Each message it hands on carries the HTTP request's parts (`tower.rs` 1679, 2219, 2304, 2426),
  extensions a layer in front of it added included, and they reach the handler as the call's extensions. So one
  service can serve many designs, each call's design carried in its request, as this section assumes (section 3,
  "Sessions and the protocol library"); the step-1 refusal reads the address from there. A session is made by the
  one factory at its opening, so the handler is one for each session, not for each design. rmcp's table of
  sessions is the whole service's, so an id issued at one design's address would be known at every other.
- **Settled for step 3, on 2026-12-21: a session belongs to the design address it was opened at.** The door
  keeps, beside each session id, the address its opening came to, and a request at another address with that id is
  answered 404, as reflow2, with a table of sessions for each design, answers it. Closing a design still ends no
  session (choice R3): its next call at the same address opens the design again. Built with step 3 (section 3, "A
  request, hosted", its "As built").

**Different from reflow2 0.105.0 on the command line**, from this step. Each changes what a command line starts,
never a tool's answer, and each flag was refused as unknown before it.

| In reflow2 | Here | Why |
|---|---|---|
| `--http` without `--registry-root` serves one design over HTTP | refused, saying `--registry-root` names the folder | flo2-core has three ways of running (section 3); one design is served on a person's own machine over the input and output, through the holder |
| `--store-memory` is read in every way of running | read hosted only; refused by name elsewhere, saying why | on a person's own machine the holder holds the store for every session, so one run cannot set its memory |
| With no gateway named, the warning offers `--http-oidc-issuer` or `--http-trusted-gateway` | it offers `--http-trusted-gateway` only | signed tokens are not checked (interface 12, decided on 2026-12-02), so the flag it would name does not exist |
| The designs open at once start at 8 | 64 | named in choice R5 and interface 12, section 6 |

### A request, hosted

The layers of interface 12, section 5, in order, with the one this design adds (change 2):

1. **The probes**, answered first. `/healthz` answers "alive". `/readyz` answers "ready: the design is served",
   then the line with the open files, and the two headers that carry those numbers. These are reflow2's words,
   kept because the container's health check asks `/readyz`. Two lines are added: the number of views held and the
   age of the oldest (interface 1), and what is used of each limit (since 2026-12-23).
2. **The host name.** The loopback names, plus each `--http-allow-host`. The answer is 403 or 400, in reflow2's
   words.
3. **The size.** A request that states a length over the limit is refused at once; one that states none is
   counted as it is read, and refused at the limit. Either way it is answered 413, with the limit, **before any
   design is opened**. reflow2 checks the size inside each design's protocol service, so the design is opened
   first (`main.rs` 3426-3428).
4. **The address.** `/g/<id>/` or `/g/<id>`. The id must be 1 to 128 letters, digits, `-` or `_`, the rule
   flo2.io's gateway keeps; anything else is not looked up. An id the folder does not hold, or any other path, is
   answered 404 "not found", with how an address is formed and no list of designs (decided on 2026-12-02).
5. **Room for another call (added).** At most the set number of requests are answered at once (R5). A request
   past it waits up to 5 seconds for room, then is answered 503 with a wait of 5 seconds, saying the server is
   at its limit of calls at once.
6. **The design open, or able to be opened now.** If not, the answer is 503 with a wait, in reflow2's words: 5
   seconds when the server is stopping, when every open design is held and the limit is reached, or when a copy
   for a backup is running; 30 seconds after a failed open.
7. **The protocol service**, then `callpath`, with the session.

A request that is being answered when the program is told to stop is finished before it stops (R6).

**As built** (build 7 of 8, step 3, on 2026-12-21; `crates/host/src/door.rs`, `probes.rs`, `folder.rs`,
`designs.rs`). Drawn from reflow2 0.105.0's `readiness.rs`, `file_handles.rs`, `host_gate.rs`, `request_size.rs`,
`registry_http.rs` and the order `main.rs` puts them in (`serve_http`, lines 3425-3501), with their status codes
and words, `flo2-core` where reflow2 names itself:

- **The order.** Each request passes the probes, the host gate, the size, the address, the room for a call, then
  the open and the hold, and only then rmcp. reflow2's order is the probes, the host gate, the router (the address
  and the open), then the size inside each design's protocol service; the size moves in front of the address and
  of any open, as this section decided. A test with the store's count of opens shows that a request refused 403,
  400, 413 or 404, an id outside the rule included, and one given no room open nothing
  (`crates/host/src/door.rs`, `each_layer_answers_in_order_and_nothing_is_opened_before_the_address_and_the_room`).
- **The probes** (`probes.rs`, reflow2's `readiness.rs` 52-206). `GET` or `HEAD` at `/healthz` answers 200
  `alive`; at `/readyz`, 200 `ready: the design is served`, reflow2's answer for a folder of designs, which is ready
  when it is up, then reflow2's line of the files open against the open-file limit, with the headers
  `x-reflow2-open-files` and `x-reflow2-open-file-limit` under reflow2's names, for the monitors that read them.
  The count is read from `/proc/self/fd` on Linux and is `unknown` elsewhere, and the limit with `getrlimit`, as
  reflow2 reads them (`file_handles.rs` 343-379). The third line, the one this design adds, is `views held: N`,
  with `, the oldest for S s` when any is held, summed over every open design. The fourth, added on 2026-12-23
  (build 8, step 10) so that a run and an operator read the limits from outside, is `designs open: N of M; calls
  being answered: N of M, N waiting for room; memory the stores share: N of M MiB`. Each answer is plain text with
  `nosniff` and `no-store`, as reflow2's. Another method at either address goes through the layers as any request
  does, as in reflow2.
- **What is written is sent at once** (`door.rs`, `sent_at_once`; 2026-12-23, build 8, step 10). rmcp answers a call
  with the head and a first event, and then the event that holds the reply. Unless told otherwise the system keeps a
  second small part back until the client has acknowledged the first, and a client puts that off for up to 40
  milliseconds. On a connection used again, as the gateway uses its own, the reads that take 1 to 3 milliseconds then
  took 41, one in twenty to one in a hundred of them in the load of 100 callers and most of them when calls follow
  each other. Every connection is now told to send what is written as it is written: the slowest 1 in 100 of
  `get_node`'s calls went from 41 milliseconds to 4 to 6. reflow2 leaves it as the system has it.
- **The host gate** (`host_gate.rs` 100-252). The loopback names and each `--http-allow-host`, extended and never
  replaced; the host compared without regard to case, its brackets trimmed; an allowed name with no port admits
  every port, one with a port that port only; a request with no `Host` header checked by its own address. Refused
  403 in reflow2's words, naming the host asked for, the hosts allowed and the flag that would admit it, each
  echoed at most 200 characters; 400 for no host, a host that is not text, or one that is not a host name. Each
  different host refused is logged once, up to 32, then one line says the rest are not. rmcp's own check is off,
  as reflow2 turns it off (`main.rs` 3426-3428), so the gate is the one owner of the rule.
- **The size** (`request_size.rs` 109-118). A `POST` whose stated length is over `--http-max-request-bytes` is
  answered 413 before a byte of its body is read; one with no stated length, or a shorter one, is counted as it is
  read, as rmcp counts it, and answered 413 as soon as it passes the limit, in reflow2's words, which name the
  limit, the flag and the setting. A body that cannot be read is answered as rmcp answers it, 500 with what failed.
  rmcp reads the body of a `POST` only, so another method's body is not read. rmcp's own limit is set to the same
  number, and a 413 of its own, which the door's check comes first to, would be given reflow2's words.
- **An answer given before the body is read** (added 2026-12-30): a 403 or 400 for the host, a 413, or any answer to
  a request with a body the door does not read; hyper's own answer to a head it cannot read ends the same way. It
  says `Connection: close`, since what is left of the body stands before any next request on that connection. Then
  the program closes its own side, and reads and drops what still comes until the client closes, sends nothing for 5
  seconds, or 30 seconds have passed, nginx's two times for the same. Before this, neither was done. The next
  request on such a connection failed each time (40 of 40 with 64 KiB or more unread), and Node's `fetch`, sending 2
  and 8 MiB to be refused 413, met a broken connection in place of the answer in 149 of 160 tries. Through a relay
  that added the header alone it still lost 149 of 160; through one that also read the rest it lost none of 160
  (measured on 2026-12-30, Node 18 and 22). As built, the same client met its answer in 160 of 160. A request read
  whole keeps its connection, refused or not. A stop does not wait for the rest of a request already answered.
- **The address.** As step 2 built it, with the id rule: an id of 1 to 128 letters, digits, `-` or `_` is looked
  for by its identity file; any other is not, and is answered 404 in the words reflow2 gives an id it does not hold,
  with the count of what is found and not served from the folder's last reading. A design that holds a place in the
  table is at its address whatever its identity file now names, as in reflow2, whose table answers an open design
  by the id it was opened under.
- **Room for a call.** One count of `--calls-at-once` for the whole program. A request past it waits up to 5
  seconds for room, then is answered 503 with `Retry-After: 5`: `flo2-core could not serve design '<id>' right
  now: this server is answering its limit of N call(s) at once, and no room came within 5 seconds — '<id>' was not
  reached. Try again in a few seconds; if this keeps happening, raise --calls-at-once or run a second server.`,
  in the words of reflow2's answer when every open design is held. A request takes its room before its design is
  opened. The room travels with the request, beside the hold: anything but a call lets it go when rmcp has
  answered, and a call keeps it until `callpath` has handed back its reply, so a call running counts, though its
  answer's first bytes have left.
- **A session belongs to the design address it was opened at.** rmcp's table of sessions is wrapped
  (`ByAddress`): while rmcp answers a request, the door names the address it came to, the wrapper notes the address
  of each session opened, and a session is known only there. So a session id sent to another address is answered
  404 `Not Found: Session not found`, rmcp's own answer, as reflow2's table of sessions for that design answers it,
  for a call and for an event stream alike, and a close sent there closes nothing, as reflow2's other table finds
  nothing to close: answered 202 until 2026-12-22, and since rmcp 3.17.0 the same 404. Closing a design still ends no
  session (choice R3). What rmcp ends, after 5 minutes unused or on a close, is forgotten as the next session opens.
- **After an import gives an empty design the document's id** (read in reflow2 0.105.0's `registry_http.rs`
  543-747 and `reflow2-core`'s `identity.rs` 1407-1423). reflow2 rewrites the identity file and leaves the design
  open in its table under the id it was opened at, so the old address goes on answering, its sessions with it,
  until the design is closed, unused or to make room. The new address finds the design by the rewritten file and
  tries to open a store this process already holds, which fails: 503 with a wait of 30 seconds, remembered for 30
  seconds. Once the design is closed, the old address is no such design, and the new one opens it. flo2-core does
  the same: the table answers the old address while the design is open, the store refuses a second open, and the
  failed open is remembered as step 2 built it; the old address's sessions are not ended by the close, and their
  next call is answered as no such design, as reflow2 answers a new session there
  (`crates/host/tests/over_http.rs`,
  `after_an_import_gives_a_design_a_new_id_the_old_address_answers_until_the_design_closes`).
- **What the operator is told** now names the layers and the calls at once in its last line, and each host refused,
  as above.

### Finding a design (R1)

- **The layout is reflow2's.** Each design is `<folder>/<name>/.reflow2/graph`, with an identity file beside the
  store at `<folder>/<name>/.reflow2/graph.id.json`. flo2.io reads that file to learn a new design's id, to find
  a design's folder, to copy a design and to move one to the trash (read from its source). So the layout is
  kept, and the gateway and its tools work unchanged.
- **A design is known by the `graph_id` in its identity file.** The folder's direct children are read again only
  when a request names an id that is not yet known, as reflow2 does. No store is opened to find one, so the rule
  that opening a design scans nothing (interface 3, rule 10) holds.
- **The store's own record is the truth.** On open, the id in the store's `meta` must equal the file's. If it
  does not, the design is not served, the refusal names both ids, and the log says which folder.
- **One open per design.** Two requests for the same design wait on the same open. The open runs on the blocking
  pool. A failed open is remembered for 30 seconds, then tried again, as in reflow2. An open has no time limit of
  its own: it scans nothing, so it is short, and the request waiting for it is bounded by its call's time.

### Making a new design (R2)

- **When.** On a person's own machine, a store is made at start **when the command line names its place** and
  nothing is there. flo2.io makes a design this way: it starts the program on a new folder's place, sends one
  opening, closes the input, and then reads the identity file (read from its source). On the default place, the
  store is made at **the first write**, so the plugin, started in any folder, makes nothing there until the
  person writes a design (R9). From the shell, a write makes one and a read never does. Hosted, a request never
  makes one.
- **How.** `host` mints the id: 16 lower-case hexadecimal characters, reflow2's form (a hash of the time, the
  process and the place). It fits the gateway's rule. The name is the project folder's name, as in reflow2.
  `host` makes the store (interface 1, "make new"). It then hands the id and the name with "put a design
  together", so `graph` writes them in the store's first commit (change 1). Last, it writes the identity file.
- **The identity file** holds reflow2's four fields: `graph_id`, `label`, `origin` (`minted`) and `minted_by`.
  It is written once, and rewritten only when an import gives an empty design the file's id (detailed design 8
  keeps reflow2's adoption): then `host` writes it again with that id and origin `adopted`, beside the old one and
  renamed over it, as reflow2 0.105.0 does, so the file goes on naming the id its store holds. Decided on the
  owner's word of 2026-12-06. Only the id is read back, by flo2-core and by flo2.io; the design's
  name in use is the one in `meta`, which `design_identity` sets.
- **The order** means that a file always names a store that exists. A stop between the commit and the file leaves
  a store with no file. On a person's own machine the file is written again from `meta` at the next start.
  Hosted, such a store is not served, and the log names it.
- **A stop while the store itself is being made** leaves RocksDB's files with no format number. Since 2026-12-29 `store`
  marks a folder while it makes a store there, so such a folder is told from another program's: a read says there is no
  design, and the next write makes one there. Until then it was refused for good. A folder left so by a version before
  has no mark, and is still refused.
- **A stop before the first commit** leaves a store in which nothing was ever written. It holds no design: a read says
  there is none, and the next write, or a start that makes one, makes the design in that store. Until 2026-12-29 every
  call was refused for good, with "the store holds no design's identity" (5 of 68 kills aimed at that moment). Held by
  `a_design_whose_maker_was_stopped_before_its_first_record_is_made_by_the_next_write` (`crates/host/tests/the_holder.rs`)
  and `a_store_whose_maker_was_stopped_before_the_first_record_gets_its_design` (`crates/host/src/alone/own_machine.rs`).

### Sessions and the protocol library (R3)

- **rmcp at its latest release when building starts: 3.12.1 on 2026-12-05.** It answers the same five protocol
  versions as 3.12.0, the version reflow2 locks, which are the ones reflow2 answers (interface 9, decided on
  2026-12-02); compared in both releases' source (`ProtocolVersion::KNOWN_VERSIONS`, `model.rs`). Each later
  release is taken at the monthly dependency review (requirement 11), with a change that says which versions it
  then answers. Changed on the owner's word of 2026-12-05 ("go with your recommendation for all 3"): this first said 3.12.0, which requirement 9 (the latest
  official SDK) does not allow.
- **Hosted, one protocol service and one table of sessions for the whole program** (interface 12, section 8),
  with rmcp's own settings, as reflow2 has them:
  - a session for every protocol version before 2026-07-28, opened with an id that the client sends back (a
    request with none is answered 400, one with an unknown id 404); none in 2026-07-28, where each call stands
    alone;
  - replies as event streams, with a keep-alive every 15 seconds;
  - an answer kept for 60 seconds after it was sent, so that a client whose connection broke before it had read it
    can ask for it again by the last event it read; `--replies-kept` sets another time, or none (since 2026-12-23,
    below);
  - a session unused for 5 minutes is ended, and an opening must arrive within 60 seconds. Since rmcp 3.17.0 a
    session is in use while its client still waits for a call's answer or holds an event stream open.

  rmcp's own check of the host name is off, because layer 2 is the one check. Its size limit is set from the same
  setting as layer 3.
- **rmcp 3.17.0, its latest release on 2026-12-22.** Built on 2026-12-22 (build 8, step 6). Read for it: the
  changelog of the five releases since 3.12.1, and the difference between the two sources in what flo2-core uses. It
  answers the same five protocol versions, with the same error codes, the same limits on a body and a line, and the
  same settings unless set (the four above). No crate is added and no other moves: `rmcp` no longer asks for `sha2`,
  which `schema`, `graph` and `exchange` still use. Its build script is unchanged and sets git hooks in its own
  repository only. What a client can see, each held by `crates/host/tests/over_http.rs`, or read in the source where
  it says so:
  - **a tool's arguments sent as null are refused**, -32602 with ``null value not allowed for field `arguments` ``.
    The protocol's schema gives `arguments` as an object or left out; left out, a call is answered as before
    (`null_arguments_and_a_header_sent_twice_are_refused_and_arguments_left_out_are_not`). A `tools/call` that does
    not read as one is answered -32602 with why, where it was answered -32601, as a method not known (read);
  - **`Mcp-Session-Id` or `MCP-Protocol-Version` sent twice is refused 400**, though both say the same: a program in
    between could read the other one (the same test);
  - **a close of a session not known is answered 404**, where it was answered 202, as the protocol asks of every
    request with such an id (`a_session_is_known_only_at_the_design_address_it_was_opened_at`);
  - **a session lasts while its client waits on it.** A call that ran past the 5 minutes, which `--call-time` can
    allow, had its session ended under it and its answer lost (read);
  - **a session that is over is out of the table at once**, and a request with its id is answered 404, where it waited
    for the calls still running (read);
  - **an event stream taken up again after a break sends what came after the last event read**, and no longer that
    event a second time (read);
  - **a close is acknowledged once the session has ended**, so nothing is written on its streams afterwards (read).

  In the version of 2026-07-28 a call standing alone is answered as before, and rmcp now states a reply's `resultType`
  where a handler left it out; flo2-core's replies already carried it. rmcp's own answer to a list asked for with a
  cursor nobody issued is for lists its macros make, and flo2-core writes its list itself, so that list is unchanged.
  rmcp cancels a call as section 3's "The stop signal" says, and a cancellation is read as before. Over the program's
  input and output, a message over 64 KiB no longer keeps its buffer until the connection ends.
- **rmcp 3.17.1, its latest release on 2027-01-01** (released on 2026-12-28). Read for it: its changelog, and the
  difference between the two sources in what flo2-core uses. No other crate moves. What a client can see, each held by
  a test, or read in the source where it says so:
  - **a request that comes as its session ends is answered 404**, where it was answered 500, so that a client opens a
    new one. rmcp asks the table of sessions which of its refusals mean that, and a table that does not say is taken to
    mean none; so the program's own table passes the question on to rmcp's
    (`a_request_for_a_session_that_has_just_ended_is_known_as_one_with_no_session`, in `door.rs`);
  - **in the version of 2026-07-28 a notification need not name its method in a header**; it was refused 400, and some
    clients send none. One named otherwise than its body is still refused
    (`a_notification_need_not_name_its_method_in_a_header_and_the_last_event_is_sent_once`, in `over_http.rs`);
  - **`Last-Event-ID` sent twice is refused 400**, as a session's header is (the same test);
  - **over input and output, a notification that does not read as one is passed over**, where it was answered -32600,
    which the protocol forbids (`a_notification_that_does_not_read_as_one_is_not_answered`, in `over_stdio.rs`);
  - **a handler that panics is answered with an internal error** (read). A tool's call was already answered so by `host`,
    which runs each call on a thread of its own; this covers the rest of a request's way.

  Its mend for sessions restored from a store beside the program changes nothing here: flo2-core sets none.
- **What the answers kept cost** (2026-12-23, build 8, step 10). rmcp holds a finished answer as the message it was
  made as, which takes three times its length or more, and by time alone, whatever it adds up to. Measured on the test
  machine, whole exports asked for one after another, as docker counts the memory:

  | A burst of | Kept 60 s | Kept 10 s | Not kept |
  |---|---:|---:|---:|
  | 40 exports of 8.6 MiB, four at a time, in 4 seconds | 1,080 MiB | 1,068 | 245 |
  | 12 exports of 44 MiB, two at a time, in 7 to 9 seconds | 1,819 MiB | 1,782 | 498 |
  | the first, in a container of 1 GiB | ended for memory after 36 | after 36 | all 40 answered, 217 MiB |
  | the second, in a container of 1 GiB | ended for memory after 4 | after 4 | all 12 answered, 500 MiB |

  So a shorter time does not help: a burst is over sooner than any time that would serve a client to come back.
  Nothing on flo2.io needs an answer kept: its gateway is the one client, never asks for an answer again, and reads a
  write back when its answer is lost. A client that does ask, once its answer is let go, is given an empty stream, as
  rmcp answers after the 60 seconds today. **The time stays 60 seconds unless set**, since that is what reflow2 has;
  a container of flo2.io's is to be started with `--replies-kept 0` (proposed to the owner; choice R5). Held by
  `crates/host/tests/over_http.rs::an_answer_already_sent_is_given_again_for_as_long_as_it_is_kept`.
- **The design for each call is the one its request's address names.** rmcp hands each message the HTTP request
  it came in (`tower.rs` 2219, 2304), and the door puts the design's hold there (R4).
- **Closing a design ends no session**, since a session belongs to the design address it was opened at, not to
  the design while it is open (settled on 2026-12-21). reflow2 ends every session on a design it closes, and
  flo2.io's gateway then makes a new one. Here its next call on the same session reopens the design.
- **On a person's own machine**, there is one session for each connection to the holder; a program passes its
  input and output through one.

### What a session is filled in with (interface 9)

- **Once for a connection:** the way of running, and what it allows. Hosted, no tool opens a file by a path or
  reaches another server. Each way serves for reading only under `--read-only`. Then the protocol version agreed,
  the client's name and version, and the program's version, with whether the program file on disk has changed
  since it started (detailed design 7, choice C4).
- **With each call:**
  - the open design;
  - from the call's metadata, under reflow2's names (interface 12, decided on 2026-12-02): `reflow2/writes_for`,
    `reflow2/acting_agent`, `reflow2/readable_graph_ids`, `reflow2/view_graph_ids`, `reflow2/design_owners` and
    `reflow2/seat`, each with how it was established. A seat over 128 printing characters is treated as not sent;
  - the finder, narrowed to the designs listed as readable; on a person's own machine, the empty one;
  - the stop signal;
  - the connection's counts;
  - the connection's memory of the increment: made empty when the connection opens, kept beside the counts while
    it lasts, and dropped with it. `host` does not look inside it. A call made with `--call` is handed an empty
    one (designed 2026-12-16, built with the third step of the increment "increments have teeth";
    [detailed design 12](12-callpath.md), "Stage 12: the increment a write was for").
- **A profile asked for in the address is ignored.** flo2.io's gateway asks for two listings, "lite" and "full".
  Both get the one listing, because the shorter listing was not carried (decided on 2026-12-02).

**As built** (build 7 of 8, step 4, on 2026-12-21; `crates/host/src/session.rs`, `door.rs`; with
`crates/callpath/src/session.rs`, `opening.rs`, `stages.rs`, `crates/graph/src/lib.rs` and
`crates/kinds/src/typed_links/signature.rs`, `common/owners_word.rs`, `decision/acknowledge.rs`). Drawn from
reflow2 0.105.0's `reflow2-mcp/src/caller.rs` (`CallerRule`: `writes_for`, `host_names_owner_and_seat`, `signer`,
`handshake_note`), `reflow2-mcp/src/service.rs` (the metadata keys and their readers, 500-620; `call_tool`;
`handshake_instructions`, 10524-10552) and `reflow2-core/src/intent.rs` (`Signer`, `may_sign`,
`check_signature_write`, `check_signature_removal`, `check_settle_write`), in their words, and read against
flo2.io's gateway at 286440f (`services/edge-gateway/src/reflow2-client.ts` 145-160 and 431-437, which put the
keys in each call's `params._meta`, the owners only when there are any; `ops/flo2-reflow2-upgrade` 460, which looks
for the gateway's line in the opening):

- **Each call's facts come from its own metadata** (`session.rs`, `facts_hosted`), read where rmcp hands it: the
  call's `_meta`, or the request's. Nothing of it is kept between calls: the connection holds the way of running,
  its counts and its memory of the increment, and nothing the gateway sent.
- **Behind the trusted gateway** (`--http-trusted-gateway`, or `REFLOW2_TRUSTED_GATEWAY`), the caller is the one
  `reflow2/writes_for` names, trimmed, and nobody else; `reflow2/acting_agent` names the agent acting for them;
  the seat (`reflow2/seat`, trimmed, kept when not empty, at most 128 characters and with no control character) and
  the design's owners (`reflow2/design_owners`, its text entries trimmed and not empty) are taken, and only here.
  The owners are handed with the writer's facts (`graph::Established::Gateway`, with the gateway's name), so the
  advisory rule on who can give the owner's word reads them before the design's own record, as reflow2's
  `call_can_give_the_owners_word` does. A caller the design does not know is refused before anything is written,
  by the writer's check every way of running has, in reflow2's words.
- **A signature is the caller's own.** Behind the gateway, an author link that names anyone but the caller, or the
  removal of one, is refused in reflow2's words, naming the gateway and how it named the caller, and nothing is
  written. The rule is registered in `kinds`, so every route that writes reaches it, and the handlers that write
  several things ask it before their first write (`approver_must_exist`, and the acknowledgement of a finding).
- **Where nothing establishes the caller**, a call can read and propose, and cannot sign or settle: with no
  gateway named at start, whatever the call claims, its own word credits the write and signs nothing; behind the
  gateway, a call it names nobody on. An approver added, removed or re-dated, and a value that settles intent (a
  requirement past proposed; a decision accepted, deferred or contested; a rule's `enforced`; an increment
  deferred, dropped or superseded; by tool or import), are each refused in reflow2's words (`nobody_signs`), which
  quote why: reflow2's sentence for a gateway that named nobody, or for a program with no gateway named. The seat
  and the owners are not read there, since only a gateway may name them.
- **The opening says how the caller is established**, word for word as reflow2's `handshake_note`, after the
  warning for a design held only in memory and before the fixed part, as reflow2 orders them: behind the gateway,
  `🔏 SERVED FOR OTHERS BEHIND A TRUSTED GATEWAY (\`flo2.io\`), …`, which flo2.io's upgrade check reads; with
  none named, `🔏 SERVED FOR OTHERS (…) WITHOUT KNOWING WHO IS CALLING: …`. On a person's own machine nothing is
  added, as before. `callpath::Program::opening` takes the connection for this.
- **A call's finder** (`session.rs`, `Finder`) is made for the call from its metadata and let go with it: narrowed
  to `reflow2/readable_graph_ids` and, for a hub, `reflow2/view_graph_ids`. A design it did not list is refused
  before anything is opened, in reflow2's words (`not_readable`), as is any design when no list was sent; with no
  gateway named it reaches no other design, whatever the call claims (reflow2's `other_design_named`, its third
  check). A design listed is held through the same table as any request, and one listed and not here is said to be
  not served. Since 2026-12-22 (build 8, step 1) it answers the shape `hub` declares and is put among the call's
  facts, as the next part says; until then each call made its own and only its tests asked it.
- **A call's time** (`door.rs`, choice R5). The door notes when each request reached it, and a call's time,
  `--call-time`, 300 seconds unless set, runs from then. At its end the call's stop signal is raised, as a client's
  cancellation raises it, and the operator is told which tool on which design ran past it. A read stops at its
  next pull, and a write still running is discarded at its commit, so nothing is written, answered with
  `callpath`'s refusal, whose words now say the call's time ran out among its causes. A call that ended first lets
  its timer go.
- **What the operator is told** now names the caller the gateway names, or that nobody can sign or settle, and the
  call's time, in its last line.

**Different from reflow2 0.105.0 in reading a call**, from step 4. None changes a tool's answer.

| In reflow2 | Here | Why |
|---|---|---|
| A call's time is not bounded | `--call-time`, 300 seconds unless set; at its end the stop signal is raised, and a write not committed writes nothing | choice R5; the refusal is `callpath`'s own (interface 9, rule 7), and its words add the time among the causes |
| A caller is also established by a signed token (`--http-oidc-issuer`), and the opening has a line for it | only the trusted gateway, or nobody | signed tokens are not checked (interface 12, decided on 2026-12-02). The refusals for a program with no gateway name the token's flag, as reflow2's words do, since they are a tool's answer |
| The finder is asked by a hub's tools, and every call to the hub reads the readable list | the same rules and words, handed to a hub's tools since 2026-12-22 (build 8, step 1), asked by two of the four, `external_dependency` and `upstream_status`, since step 2, and by a call aimed at a member or at every design since step 3 | the rest of what asks it, a change's spread, comes with a later step of build 8 of 8 (interface 8) |

**The finder, as built** (build 8 of 8, step 1, on 2026-12-22; `crates/host/src/session.rs`, `designs.rs`,
`door.rs`, `local.rs`, `main.rs`, with the shape in `crates/hub/src/finder.rs`):

- **`Finder` answers `hub`'s three asks** ([interface 8](../interfaces/08-find-a-design-by-its-id.md), section 3),
  with the rules and words it had: the refusals before anything is opened, then the design held through the same
  table as any request (`designs.rs`, `Hold`). The door makes one for each call and puts it among the call's facts
  (`CallFacts::with_finder`). The members are named once each, as reflow2 names them, and a call that carried no
  member list is told apart from a hub whose list is empty.
- **A hub's address** (build 8, step 3, the same day). A client that asks for the tools is given the hub's form of
  the list when the gateway sent a hub's members with the asking (`session.rs`, `is_a_hub`; `door.rs`,
  `list_tools`), which it reads from the metadata alone: no design is opened for it. A call that carried such a list
  where no hub is served, with no gateway named or on a person's own machine, is told why, in reflow2's words, which
  are put among its facts (`CallFacts::hub_not_served`).
- **What a closed design said of the others** (`said_when_closed`, added 2026-12-27; `designs.rs`, `Kept`). As a design is
  closed to make room or for being unused, which designs it names as a part, which it uses and what is open in it (since
  2026-12-28) are read off it and kept,
  with the name, size and time of each file of its store as the close left them. It is answered only while the design has
  no place in the table and those files are the same: a store opened to be written makes new files, so what another program
  writes there is never missed, and the design is then opened and read. What is kept is dropped when the design is opened.
  A copy of a closed design may change its files and changes nothing it says, so it is kept again once the copy has ended.
  One that took another id while it was open is not kept, nor is anything at a stop. A test opens five designs under a limit
  of two and counts the opens of the second asking: none.
- **A member's identity file follows its record.** What the finder gives remembers the design's id when it was
  found, and `callpath` says when a call has run on it (`Held::follow_the_record`): an import into an empty member
  writes the id it took beside its store, as the door does for the design a call came to (`designs.rs`,
  `follow_the_record`).
- **The wait.** Opening is asynchronous, and a call runs on a thread of the blocking pool, so the finder waits there
  for the runtime to open the design. It waits no longer than the clock the asker gives it, and looks every 25
  milliseconds whether the call's stop signal is raised, so a call past its time, cancelled, or met by a stop of the
  program, waits for no design. The open, once begun, runs to its end on its own task (R4).
- **Threads for it.** A waiting call keeps its own thread, and the open it waits for needs one more. The runtime
  has 512 threads that may block unless told otherwise, and `--calls-at-once` may be set above that, so hosted it is
  given room for two for each call at once, and never fewer than 512 (`door.rs`, `blocking_threads`). A thread is
  made only when it is needed. Each is given a stack of 16 MiB, reflow2 0.105.0's (added 2026-12-24,
  `threads.rs`): the 2 MiB a thread gets when nobody says ended reflow2's whole process on a line of reasoning about
  2,000 steps deep, and here too one process serves every design. A stack is address space, so memory is used only
  for the pages a call touches.
- **On a person's own machine** the finder is `exports.rs`' own, whatever the caller lists: made once the design the call
  came to is made or open (`local.rs`), before the call's arguments are looked at when it is open already, for `member`
  and an id may name a design that one pins. Until there is a design it is the empty one (`hub::finder::Alone`).

### The designs a design pins

Built on 2026-12-22 (build 8, step 12), in `exports.rs`, for a person's own machine
([interface 8](../interfaces/08-find-a-design-by-its-id.md), section 3 and rule 12). Hosted, none of it is made:
`session.rs` supplies the finder there, which opens no path.

- **What is asked.** Of a file by its path, what it says: its design's id, its content hash and its records' ids. Of a
  pinned design by its id, the design itself, imported into a store in memory with its rules, its derived results and
  its text index, all of it taken in before it is handed over. The first needs no import, and `upstream_status`, a
  declaration and a link ask no more.
- **Where a path is.** In the design's own folder first (`making.rs`, `own_folder`), and where nothing is there in
  the working folder of the program the session started, which the holder is told, so two sessions in two folders
  each read their own (the first since 2026-12-28; [interface 8](../interfaces/08-find-a-design-by-its-id.md),
  section 3, "Where a path is"). The rule is one function of `tools` (`Folders::places`), which `search_design` asks
  too when it says which files are there. What is kept is by the whole path. Links are followed. A pipe or a device
  is not opened, and a file over 128 MiB is not read. An export may be a folder (below).
- **How long what was read is kept.** By the program that has the design open, for all its sessions, until the file
  changes or goes, or the design is closed. On every ask the system is asked about the file: its length, when it was
  last written, and, on Unix, when its record last changed and which file it is. Any of them moved, it is read again.
  A file that changed less than two seconds before it was read is read again on the next ask whatever they say, since a
  second change within one tick of a file system's clock shows in none of them. So a change is seen on the next call,
  and a file at rest is read once for what it says and once more when a design is first made of it.
- **How much.** What 64 files say, the one asked for longest ago going first. Designs are kept open for at most 64 MiB of
  files; one that would go over is made for its call and let go, and those kept stay, so a search over more than fits
  does not make every one of them again each time. A design nobody asked for in 15 minutes gives up its room when
  another file is read. Measured on 2026-12-22 on four made-up designs of 10,000 records and 9,999 links, 6.9 MB each:
  about six bytes of memory for each of the file's, so some 400 MB at the bound.
- **One file at a time is read**, by whichever call asks; a second call that asks for the same one waits and finds it
  kept. A call that is stopped reads no more, and the import of a file ends with it.
- **Nothing is written**: no lock, no mark and no index beside the file.

**An export that is a folder** of one file for each record and each link (built the same day; `export_files.rs`) is kept
and let go by the same rules, with these of its own:

- **How it is read.** `design.json`, then every file under `nodes` and `edges`, folders walked down, in the order of
  their names, which is reflow2's order: the first thing wrong is the one it names. Each file is opened, read, handed to
  `exchange` through `callpath`, and closed, so beside the document one file is in memory at a time. Links are followed;
  a name that begins with a dot is passed over.
- **Its bounds.** 128 MiB in its files together, known from the look before any is opened, and held to again as they are
  read; 500,000 files and folders, about as many as so many bytes hold, since a short link's file is some 240 bytes;
  folders eight deep, where reflow2 writes them one deep, so a link back to a folder it is in ends there; and a pipe, a
  socket or a device among the files is not opened. The call's stop signal is asked before each entry and each file.
- **How a change is seen.** The time of a folder moves when a file in it is added, taken away or replaced, and not when
  one is written in place, as an editor may do it. So on every ask the folder is listed and the system is asked about each
  file, and nothing is opened: each file's place, length, two times and which file it is go into one 64-bit sum, kept
  with the folder's whole length and its latest time. Any file changed, added, taken away or put in another's place
  moves the sum. Watching the folder through the system instead would cost less at rest, and misses changes: its queue
  overflows, and a folder on another machine tells nothing. reflow2's own cheap look, at the times of the folders alone,
  cannot see a file written in place, as it says itself.
- **What that costs.** Measured on 2026-12-22 on the test machine, in a release build, on a made-up design of 10,000
  records and 9,999 links, 6.4 MB in 20,000 files: a look takes 32 ms, which is what an ask costs while nothing in the
  folder changes, and it grows with the number of files (1.6 microseconds each); reading it all takes 176 ms, where the
  same design in one file takes 52 ms and a look at that file takes no time to speak of. A call looks at an export it has
  kept once: `find` takes what the file says and the design from one look.
- **It is read at rest.** reflow2 writes such a folder file by file, each put in its place whole, so in the middle it
  holds some of one design and some of another with nothing wrong in any file: the hash each carries is its own, and
  shows a hand edit and not a mix. So a folder in which something changed less than 250 ms ago is waited for and looked at
  again; it is looked at once more when it has been read; and when two looks differ it is all done again. One still
  changing after five seconds is not read, and the call is told so. What is left is a writer that stops for more than
  250 ms between two files, or for good: that folder is at rest as far as anyone can see, and is read as it is found, as
  reflow2 reads it. A writer still at work is seen on the next ask.

**As built** (build 7 of 8, step 5, on 2026-12-21; `crates/kinds/src/decision/acknowledge.rs`, with the rules of
step 4 in `typed_links/signature.rs` and `common/owners_word.rs`, and the writer's facts
`crates/callpath/src/stages.rs` hands each batch). An acknowledgement of a finding (`acknowledge_gaps`) on a design
served for others is recorded, or refused, as reflow2 0.105.0 does it there (`reflow2-core/src/detect.rs`,
`acknowledge_gap_by`; `reflow2-mcp/src/tools/coherence.rs`, `acknowledge_gaps`; `reflow2-core/src/intent.rs`,
`may_sign` and `check_settle_write`), compared with reflow2 itself served the same way:

- **Behind the trusted gateway, an approver must be the caller.** The approver must first be a contributor of the
  design, then the caller the gateway named, each asked before anything is written; one naming anyone else is
  refused in reflow2's words, and in a batch of several, nothing of the batch is written.
- **With the caller established and no approver named**, the acknowledgement is written, credited to the caller as
  its author and signed by nobody, and the reply carries reflow2's note on acknowledgements that carry nobody's
  name, as on a person's own machine. reflow2 refuses a settle only where nothing establishes the caller.
- **Where nothing establishes the caller**, behind a gateway that named nobody on the call or on a program started
  with no gateway named, an acknowledgement is refused whether it names an approver or not: an unsigned one by the
  rule on settled intent, since the accepted decision it makes settles intent; a signed one by the question its
  unit asks before its first write. Each refusal is reflow2's, quoting why, and a check only lists the same.

Nothing in the call path or the decision unit changed for this step: step 4's rules and writer's facts already
answer as reflow2 answers. The step adds the comparison with reflow2's own answers and the unit's own test.

### Holding a design for a call, and closing it (R4, R5)

- **A hold** is taken in the door when a request is routed to a design, and travels with the request.
  - For a call, it is let go when `callpath` has handed back the reply, not when the reply's first bytes leave.
  - For anything else, it is let go when rmcp has answered.
  - A design with a hold is never closed (interface 8, rule 7).
- **A call across a hub's members** opens each member through the same table. Each member counts against the
  limit and is held only for the call. A member that cannot be opened now is named as not reached (interface 8).
- **At the limit,** the least recently used design with no hold is closed to make room. If every design is held,
  the answer is 503.
- **Unused designs** are closed after the idle time by a sweep that runs every minute. A request that needs room
  also sweeps.
- **Closing** asks the store to close: it returns when everything committed is on disk (interface 1). The text
  index needs nothing written at close (interface 15, rule 5).

In reflow2, a design counts as in use until the first bytes of its answer leave (`registry_http.rs` 1190-1195).
With replies as event streams, those bytes leave as soon as the call is queued (rmcp `tower.rs` 2232-2243). So a
design whose call is still running counts as unused, and can be closed to make room. Its sessions are then ended.
Its store is freed only when the call lets go of it, so a new open of it waits up to 30 seconds or answers 503,
"closed and a request is still finishing". Whether the running call's reply is still delivered was not
established.

**As built** (build 7 of 8, step 2, on 2026-12-21; `crates/host/src/folder.rs`, `designs.rs`, `door.rs`,
`session.rs`). Drawn from reflow2 0.105.0's `registry.rs`, `registry_http.rs` and the `--registry-root` way of
`main.rs`, and from `reflow2-core`'s `discover.rs`, with their words, `flo2-core` where reflow2 names itself:

- **Finding a design** (`folder.rs`, R1). A request at `/g/<id>/`, `/g/<id>` or a path below it names the design
  `<id>`, split as reflow2 splits it. The folder's direct children are read for `<folder>/<name>/.reflow2/graph`
  and the identity file beside it, and a design is known by the id the file names; no store is opened to find one.
  The folder is read again only when a request names an id not known, or one whose identity file no longer names
  it, as when flo2.io moves a design to its trash. An id that is a path (it holds `/` or `\`, or is `.` or `..`)
  is refused before anything is read, and an id the folder does not hold, a real design's id outside the folder
  included, is refused the same way whatever was sent: 404, in reflow2's words, with nothing about what is there.
  An identity file whose store is gone is refused by name, as reflow2 refuses it.
- **What is found and not served is never dropped.** A store with no identity file, one whose file cannot be read,
  and a file whose store is gone are each named at start, with what was read there and what would fix it, and an
  unknown id's refusal says how many there are. At start the operator is told, in reflow2's order and words, what
  is under the folder, then how designs are held (`Designs open ON DEMAND …`), then the caller rule, then the
  listener's lines.
- **Each design opened once** (`designs.rs`). The table is held only for its bookkeeping. Each design has a lock of
  its own for its open, so requests for one design that come at once wait on one open, and requests for other
  designs wait on none of it; the open runs on the blocking pool. The open, and a close made to give it room, each
  run as a task of their own, so a request given up while it waits leaves neither half done. A request naming no
  design takes no place, so it pushes no real one out. On open, the store's own record must name the id its identity
  file named: otherwise the design is not served, the refusal names both ids, the log names the folder, and the
  store is let go at once. A store that is not there is refused as an identity file whose store is gone.
- **A failed open is remembered for 30 seconds**, and each request for the design in that time gets the same
  refusal, 503 with `Retry-After: 30`, with no second open; the next request after that tries again. The log says
  each open, and each failed one with why and its folder.
- **The hold** (R4). A request is handed a hold, which the door puts in the request's extensions before it hands the
  request to rmcp. rmcp hands the HTTP request's parts to each message, extensions included, so a call reads its
  design from there. The door lets its own clone go when rmcp has answered; a call takes a clone onto the blocking
  pool and lets it go when `callpath` has handed back its reply. The design is held until the last clone is
  dropped, and a hold lets its design go before it is counted as gone.
- **At the limit** (`--registry-max-open`), the least recently used design with no hold is closed to make room. When
  every open design is held, the answer is 503 with `Retry-After: 5`, in reflow2's words: `this server holds its
  limit of N open design(s) and every one is serving a request right now …`.
- **Unused designs** are closed by a sweep that runs every quarter of `--registry-idle`, between 1 second and 1
  minute, as reflow2's does: every minute at the 15 minutes to start. Each request also sweeps before it looks for
  room, as in reflow2. A failed open older than 30 seconds is swept too.
- **Closing** closes the store on the blocking pool (interface 1), and the log says so in reflow2's line,
  `closed design <id> (<why>); 0 session(s) ended.`: no session is ended (R3). An open of a design being closed
  waits for its close to end, up to reflow2's 30 seconds, and then answers 503 in reflow2's words, so a store is
  never opened twice in the program.
- **A hosted session** (`session.rs`, interface 9). Each session rmcp opens, and each request in the protocol
  version where each call stands alone, is served by a handler of its own, with the connection's facts: running
  hosted, where no tool opens a file by a path or reaches another server, as reflow2 serves its hosted designs
  (`without_tree`, `without_reaching_out`); for reading only under `--read-only`; serving other sessions too. Its
  counts and its memory of the increment are its own. Until the gateway's metadata is read (step 4), the caller's
  word is taken as on a person's own machine; since step 4 it is read as section 3, "What a session is filled in
  with", says in its "As built".
- **An import that gives an empty design a new id** rewrites the identity file beside it, as on a person's own
  machine (section 3, "Making a new design"), so the next open finds the design under its new id.
- **A test's seam**, in debug builds only, as reflow2's `REFLOW2_TEST_OPEN_DELAY`: `FLO2_CORE_TEST_CALL_DELAY`,
  as `<tool>=<milliseconds>`, keeps a call of that tool running, and its design held, for that long, and says so
  in the log. A release build has no such seam.
- **Where step 2 stops.** The probes answer 501, saying they come with step 3. rmcp's own checks of the host name
  (403) and the size (413) still stand in for the door's layers, and run after the design is held, so until step 3
  a request they refuse opens its design first. A session id issued at one design's address is still answered at
  another, as section 3 settles for step 3. The calls at once and a call's time are read and not yet applied
  (steps 3 and 4). The first stop signal ends the program: a store open then is let go as the process ends, with
  everything committed on disk (interface 1), and the close within the grace comes with step 8.

**Different from reflow2 0.105.0 in the folder of designs**, from step 2. None changes a tool's answer.

| In reflow2 | Here | Why |
|---|---|---|
| A refusal starts `reflow2 could not attach to design` or `reflow2 could not serve design` | `flo2-core could not …`, the rest in reflow2's words | the program's own name, as on the operator's lines (step 1) |
| A path not under `/g/` is answered with the list of every design in the folder | how a design is addressed, with no list | decided on 2026-12-02 (interface 12, section 9) |
| An unknown id's refusal says the stores not served are listed "on a GET of / and in its startup log" | "in its startup log" | the same decision: no request is given a list |
| The folder is read again for every design opened | only for an id not known, or one whose identity file no longer names it | section 3, "Finding a design" |
| A design counts as in use until its answer's first bytes leave | until each call's reply has been handed back | R4 |
| Closing a design ends every session on it | it ends none; the session's next call opens the design again | R3 |
| A design closed is let go, and its reopen waits on the store's last holder | the close closes the store, and a reopen waits for the close | the store is closed within the program, not when the last request lets go |

**Different from reflow2 0.105.0 in the door**, from step 3. None changes a tool's answer, and each is a request
no client of the gateway sends but by mistake. Three rows are rmcp's own since 3.17.0 (2026-12-22, build 8, step 6), and
the last two since 3.17.1 (2027-01-01); reflow2 0.105.0 is built with 3.12.0.

| In reflow2 | Here | Why |
|---|---|---|
| The size is checked inside each design's protocol service: a request over it sent to no design or to an id not held is answered 404, one to a design that cannot be opened now 503, and one with a wrong `Accept` or `Content-Type` 406 or 415, each before its body is counted | 413, before the address, any open, and rmcp's own checks | section 3, layer 3: the size is checked before any design is opened (decided on 2026-12-05) |
| Every id is looked for in the folder | an id outside 1 to 128 letters, digits, `-` or `_` is not, and is answered in the words of an id not held; a design whose identity file names such an id is not served | section 3, layer 4: the rule flo2.io's gateway keeps, whose minted ids are 16 hexadecimal characters |
| No limit on the requests answered at once | `--calls-at-once`, 128 unless set; past it, a wait of up to 5 seconds, then 503 with a wait of 5 seconds | choice R5 |
| A tool's arguments sent as null are read as left out | -32602, naming the field, over HTTP and over input and output alike | the protocol's schema allows an object or nothing |
| `Mcp-Session-Id` or `MCP-Protocol-Version` sent twice: the first is read | 400, naming the header | two readers of one request could read two ways |
| A close of a session not known is answered 202 | 404, `Not Found: Session not found` | the protocol's answer to every request with such an id |
| `/readyz` answers two lines | a third, the views held and the age of the oldest | interface 1, section 7 |
| `/readyz` says nothing of the limits | a fourth line: the designs open, the calls being answered and waiting, and the memory the stores share, each against its limit | choice R5: the limits are set, and watched, from what is seen (2026-12-23) |
| What is written on a connection waits for the client's acknowledgement of what was written before | it is sent at once | an answer is written in two parts, and the second waited up to 40 milliseconds (2026-12-23) |
| The host gate's answers and log lines start `reflow2` | `flo2-core` | the program's own name, as on the operator's lines (step 1) |
| `Last-Event-ID` sent twice: the first is read | 400, naming the header | as for a session's header above |
| A notification that does not read as one, over input and output, is answered -32600 | it is passed over | the protocol has no answer to a notification |

### The stop signal, and a call's time

The stop signal is raised:

- by rmcp, when the client sends a cancellation. flo2.io's gateway sends one when it gives up after 30 seconds,
  then reads a write back;
- by `host`, when the call's time is over: hosted, 300 seconds to start (R5); on a person's own machine, never;
- by `host`, when the program is stopping (R6).

Read from rmcp 3.12.1's source on 2026-12-20 (`service.rs`, its serve loop): each call is handed a cancellation of
its own, which rmcp cancels when the client sends `notifications/cancelled` for the call, and, when the connection's
input ends, once the calls still running have answered or 5 seconds have passed. Those 5 seconds, the same in
3.17.0, are R6's grace
(section "Stopping", step 2): when a person's own input closes, the calls still running are let finish within it,
then have their stop signals raised, as R6 has every way of running stop. rmcp sends no answer to a call the client
cancelled. Built the same day, with build 6's checks: `host` makes a stop signal for each call
(`callpath::session::Stop`, in the call's facts), and while the call runs, a task waits on rmcp's cancellation of
it and raises the signal (`local.rs`, which every session goes through, the holder's included). A call from the
shell has no client to cancel it, and nothing raises its signal. That a cancelled write writes nothing is held over
the program's input and output (`crates/host/tests/over_stdio.rs::a_write_the_client_cancels_writes_nothing`); that
a cancelled read stops reading, with the read counter, through the stages `host` runs
(`crates/host/tests/the_stages.rs::a_cancelled_call_stops_reading_and_writes_nothing`), and that a cancelled import
or check writes nothing and stops reading
(`crates/host/tests/the_stages.rs::a_cancelled_import_writes_nothing_and_a_cancelled_check_ends`).

A view lasts no longer than its call, so the call's time bounds how long a view is held. That answers interface
1's open point (change 3). Hosted, the call's time is applied since build 7 of 8, step 4: the door notes when a
request reached it, and a task beside the call raises its stop signal when the time is over, or when rmcp cancels
the call, whichever comes first (section 3, "What a session is filled in with", its "As built"). On a person's own
machine, a call's time is never set.

### Two sessions on one design, on a person's own machine (R7)

Built on 2026-12-18, with build 6 of 8 (`crates/host/src/holder.rs`, `crates/host/src/local.rs`; held in
`crates/host/tests/the_holder.rs`).

- **The store lets one process open it** (RocksDB's lock).
  - Every session goes through a holder. The first program to start on a design that has no holder starts one:
    `flo2-core --graph-path P --hold`, detached: in a process group of its own, with no input or output, and the
    root folder as its working folder, so it keeps no folder of the person's in use. P is the store's place,
    absolute, with every link resolved.
  - The holder listens on a local socket that only the person's account can open:
    `<runtime folder>/flo2-core-<account number>/<place key>.sock`. The runtime folder is `XDG_RUNTIME_DIR`, or the
    temporary folder. The `flo2-core-<account number>` folder is made with owner-only rights. The socket is kept out
    of the design's own folder because a socket's path is limited to about 104 characters; one longer than 103
    bytes is refused, naming the two settings that shorten it.
  - Every session's program connects and passes its input and output through. The holder serves each connection
    as its own session (interface 9, rule 8), with the facts the program would have had serving the design itself:
    for reading only when the program was started so, and the program's working folder, against which a relative
    path a tool is sent is read (interface 9, section 2).
  - Since step 5 of build 6 (2026-12-18), each session the holder serves, and each shell call it serves, is also
    told that the process serves other sessions too, and the machine's name, which `host` reads once (interface 9,
    section 2). `mint_seat`, served beside the holder from that step, reads from the first that a claim carrying a
    seat it mints cannot be followed, as reflow2 says of a seat minted on its shared server; a shell call that opened
    the design itself serves only that call, and is told the process does not.
- **Two programs starting at once.** Each may start a holder. A holder takes a lock on its log for as long as it
  runs: the one that gets it is the holder, and any other ends at once, with 0. Every program waits up to 30 seconds
  for the socket, as reflow2 waits for its shared server.
- **The holder stops 60 seconds after its last session leaves.** Opening scans nothing, so starting again is
  cheap. reflow2's shared server stays up for 2 hours.
- **A shell call on a held design goes through the holder.** reflow2 copies the whole store into a temporary
  folder to read it, and refuses a write.
- **The holder's log** goes beside its socket, as `<place key>.log`.
- **Why a socket and not a port.** reflow2's shared server listens on a loopback port, and treats whoever connects
  as the person (`caller.rs` 88-117, `main.rs` 3066). So any account on the machine that finds the port can write
  as them. Only the person's account can open the socket.

**Decided while building it, on 2026-12-18.** Where this section was silent, or had to be read again, the holder
was built as follows. None of it changes a tool's answer.

- **Named by the place, not by the design's id.** The socket and the log are named by the place key: a hash of the
  store's real path, as 16 hexadecimal characters (reflow2's hash, as `host` mints an id). This section first said
  `<id>.sock`. A design on the default place has no id until its first write, and a folder copied whole holds the
  same id as the one it was copied from: named by the id, a session in the copy would join the original's holder
  and write into the original. reflow2 met the same with its record of a shared server, and checks the store's path
  it records for the same reason (`shared.rs`, `is_for_this_graph`).
- **The account by its number.** `<user>` is the account's number, as the system states it for a socket, not the
  name in `USER`, which the account can set to anything.
- **A folder that is not the account's alone is never used.** The folder must be a folder, not a link, belong to
  the account, and give other accounts no rights. Otherwise the program ends saying why, and nothing is opened or
  made. The socket and the log are given owner-only rights when they are made.
- **Each side checks the other.** The holder refuses a connection whose account, as the system states it for the
  socket, is another, and says so in its log. A program refuses a socket served by another account, and sends it
  nothing.
- **The lock on the log settles who holds the design**, not a check followed by a start, which two programs could
  both pass. The system lets the lock go when the holder ends, however it ends, so a holder that died leaves
  nothing that stops the next: the next removes the socket it left. reflow2 lets the store's lock settle it; here
  the store is not held while no session is on it (the next point), so the log is locked instead.
- **The holder keeps its files where they are met.** A cleaner of the temporary folder, or a person, may remove the
  socket, the log or the whole folder while the holder runs. The holder holds a shared lock on its folder, which a
  cleaner that honours such locks (systemd's) passes by. And every second, and before it waits for a connection,
  it looks that its socket and its log are still the files it made, by their device and number on it. One removed
  or replaced is made again at the same path, with owner-only rights; a folder removed is made again with the same
  checks as at the start. Its log says what it made again. A program started meanwhile finds no socket and starts
  a holder, as it does when none runs, and goes on knocking: that holder finds the log locked and ends, or, where
  the log was removed too and it locks the new one first, finds the running holder of the same design among the
  system's processes and ends, leaving the log to it. So the running holder serves the new session, on the same
  design, within the 30 seconds a program waits, and the sessions on it go on as they were. A holder that finds
  the new log locked on three looks in a row, by another holder that stays, leaves the design to that one: it takes
  no new session, does not touch that one's socket, and ends when its own sessions have left.
- **The store is held only while a session is on it.** The holder opens the store when a session joins, and lets
  it go when the last one leaves, once no call holds it, and only then closes that session's connection. So a
  program ends only once the store is free, as a program that opened the store itself did. flo2.io makes and copies
  a design this way: it starts the program on a new folder's place, closes its input, and expects the engine that
  serves designs to open the store next (read from flo2's `minter.ts` and `copies.ts`). With the store held for the
  60 seconds after, that engine could not open it. The holder itself stays the 60 seconds, so a session started in
  that time does not start a program again. `FLO2_CORE_HOLDER_IDLE`, in seconds, sets another time; the tests
  shorten it, so a holder they start does not outlive them.
- **A session that joins while another process holds the store** waits for it up to 30 seconds, as a program waits
  for the socket; a call from the shell that opened the store a moment before is such a process. Any other failure
  to open is answered at once, and the program ends with the store's words, as it did when it opened the store
  itself.
- **A program whose file differs from the holder's**, by its size or its time of change (reflow2 found that a
  version alone does not tell two builds apart, `shared.rs`, `Rendezvous`), finds a holder with no session ending:
  that holder lets the store go and ends, and one of the new program's takes its place. A holder with sessions goes
  on serving them, and the new session too, which `loop_status` tells that the program serving it is not the one
  installed (interface 9, section 2).
- **The shell never starts a holder.** A call from the shell goes through the holder when one answers, as a session
  of one call, and opens the design itself otherwise, as it did before. So flo2.io's timing script, which runs
  `--read-only --call` beside the engine that holds the store, works as it did. A program started with
  `--read-only` goes through the holder like any other, and its session is served for reading only.
- **A call from the shell that opens the design itself waits its turn.** Another process may have the store for a
  moment: most often a second call from the shell, since an agent with only a shell sends several at once. Since
  2026-12-29 the call asks again until the store is free, for up to 30 seconds, as the holder does, and looks for a
  holder each time, since one may have started meanwhile. A first write that meets another program making the design at
  the same place waits the same, and then writes into the design that one made. Nothing of the call has run while it
  waits, so asking again repeats nothing. Until then both were refused at once: only the holder waited (reported from
  use as F-001). A call for reading only takes no lock on the store and does not wait for one that is held. Held by
  `calls_from_the_shell_at_once_with_no_holder_wait_their_turn_and_each_is_answered` (`crates/host/tests/the_holder.rs`).
- **Programs take turns at opening a design.** The store reads a folder's format number before it asks for the folder's
  lock, so that a folder another program made is left as it was. A design being made has its files a moment before
  that number, so a call that looked then took it for another program's: of 64 first writes started eight at a time,
  56 were refused so (measured on 2026-12-29). So a holder or a call from the shell first locks `<place key>.turn`,
  beside the socket, while it opens a design or makes one whole, and lets it go before the design is used. A turn that
  is taken is waited for as a held store is. Where that file cannot be locked, the design is opened without a turn.
- **A call from the shell through the holder ends only once the store is free**, as a session's program does, when no
  other session is on the design. Since 2026-12-22 it waits for the holder to close its connection, for up to 30
  seconds, and says in its error output when the holder has not. Until then it ended as soon as its answer had come,
  while the store was still being closed, so a script that copied or removed the design's folder next could meet a
  store file being written. Held by `a_call_from_the_shell_through_a_holder_ends_only_once_the_store_is_free`
  (`crates/host/tests/the_holder.rs`).
- **The log holds the latest holder's lines**: a holder empties it when it takes the lock. Each line starts with the
  time, in seconds since 1970. It says when the holder started, on which socket and for which place; a connection
  refused, and why; a file it made again; and when and why it stopped.
- **What a program and its holder say.** A program says first, on one line, how it was started: a session or one
  call from the shell, the place as it was given it (which a reply naming the place names), whether for reading
  only, whether the design is to be made now, its working folder, its program, and for a call the tool and its
  arguments. The holder answers on one line: joined; refused, with why; replaced; stopping, for a program to knock
  again; or the call's reply. A session's messages then pass as they are.

**What it costs, measured on 2026-12-18** on the test machine (8 cores; the tests' build; `the_holder.rs`, the last
test):

| What | Time |
|---|---|
| A program started on a new design, with no holder running: the holder started, the design made, the session joined | 1.72 s |
| A program started on a design whose holder has it open | 0.018 s |
| A program started on a design whose holder runs but has let it go: the design opened again | 0.092 s |
| `get_node` through the holder, over the program's input and output, 1,000 records | median 1.0 ms, 95th 1.6 ms |
| `get_node` in the process that opened the design, the same design | median 0.28 ms, 95th 0.39 ms |

A call through the holder costs about 0.7 ms more than one in the process that holds the design: two more hops
over a local socket, and the program's own reading and writing. The limit on opening the design (1 second,
`docs/checks.md`, section 5) is now met through the holder: on a release build, on the test machine the same day,
`crates/host/tests/tool_timing.rs` timed opening the everyday-size design at 0.068 s, a holder started and the
design opened, and every tool limit it holds was met. No other limit is stated for a start or a call through the
holder, so the times above are measured, not held to a number.

### Stopping (R6)

On the first stop signal (SIGTERM or SIGINT), or, on a person's own machine, when the input closes:

1. no new connection is taken. Hosted, a request that arrives is answered 503, "this server is stopping", in
   reflow2's words;
2. calls running are let finish, for up to the grace (5 seconds, `--shutdown-grace`);
3. each call still running has its stop signal raised, and the event streams are ended;
4. every store is closed, within 2 seconds, and the program ends with 0.

A second signal ends it at once, with 1. A container is given 10 seconds to stop unless told otherwise, so 5 and 2
fit. The holder stops the same way on a signal, and when its last session has been gone for 60 seconds.

reflow2 stops this way only when it serves over HTTP. On its input-and-output way it has no handler, so a signal
ends it with no close (`main.rs` 2856-2864), and a call running then is cut off with no reply. reflow2 then
rebuilds its text index by a full scan at the next open. Here nothing is rebuilt (interface 15, rule 5), but a
write whose reply was cut off still leaves the agent to read it back.

**As built, hosted** (build 7 of 8, step 8, on 2026-12-21; `crates/host/src/stopping.rs`, `door.rs`, `designs.rs`).
Drawn from reflow2 0.105.0's `drain.rs` (`serve_until_stopped`, `Work`, `Tracked`, `Report`, `CLOSE_BOUND`), the
second signal of its `main.rs` (`serve_http`, lines 3636-3642) and the stopping router of its `registry_http.rs`
(`close_all`, and the refusal in `service_for`), in their order and words, `flo2-core` where reflow2 names itself:

- **The first signal**, SIGTERM or SIGINT. The listener is let go, so a new connection is refused at once, and
  the operator is told `stopping (SIGTERM) — no new connections; N request(s) in progress get up to 5s to
  finish.` Each connection finishes the exchange it is in, then closes.
- **The grace.** Every request that is not a GET counts as in progress from its arrival until its answer's body
  has been sent, as reflow2 counts it: a GET is the event stream a session keeps open, which would hold every stop
  for the whole grace. The stop waits until none is in progress, or the grace has run out.
- **The stop signals.** Then every session and stream ends: rmcp's cancellation of the whole service, as reflow2's
  `end_streams`. rmcp cancels each call still running with it (its serve loop's cancellation is the parent of
  each call's, `service.rs`), and the task beside each call raises its stop signal, as it does for a client's
  cancellation (section 3, "The stop signal, and a call's time"). A read stops reading and a write not committed
  writes nothing.
- **The close.** From here the folder of designs opens nothing: a request that reaches a design, or names any id
  that is not shaped as a path, is answered 503 with a wait of 5 seconds, `this server is stopping. Try again in a
  few seconds, when it or its replacement is up.`, reflow2's words. Every design is taken out of the table, and
  each is closed once the requests holding it have let it go, each on its own and all within 2 seconds of the end
  of the grace. Each is said in reflow2's line, `closed design <id> (the server is stopping); N session(s) ended.`,
  N the sessions opened at its address. A design still held at the end of the 2 seconds is not closed by the
  program; its store is let go as the process ends, with everything committed on disk (interface 1), and the
  operator is told which. One whose close had begun and not ended by then, on a slow disk say, ends the same way and is
  said apart from it, `not finished closing after 2s, though no request held it`; so is one whose close failed (since
  2026-12-31; both read as held before). How often a close waits for the disk is the store's
  ([the modules' detailed design 1](https://github.com/flo2-connector/modules/blob/main/docs/detailed-design/01-store.md),
  section 3, "Close").
- **The end.** The program says what was done, in reflow2's sentence: the requests that finished within the grace
  or were cut off, the sessions ended, the designs closed and whether every store was released cleanly, and the
  connections still open. It ends with 0.
- **A second signal**, at any point after the first, ends the program at once with 1, saying `SIGINT while stopping
  — exiting now, without draining.` Both signals are taken from the start, before the line that says where the
  program listens, so neither is missed.
- **The program's last step** (`stopping.rs`, `end_now`; 2026-12-28). However it stops, hosted or on a person's own
  machine, the program ends without running what its libraries registered for an ordinary exit. The close of a store
  may still be running on another thread, when a second signal comes or the 2 seconds have run out, and an ordinary
  exit takes RocksDB's own statics down under it: the program then ends by an abort in place of its exit code. It was
  rare (3 of 529 ends by a second signal under use). With the process held for a second at its last step it was 121
  of 123, and 0 of 126 since. Two tests hold the condition: the system's loader says that nothing was taken down.
- **The open-file limit** (`files.rs`, reflow2's `file_handles.rs`), before anything is opened: section 6.

Held over the program itself (`crates/host/tests/over_http.rs`, with the `rocksdb` feature, on Unix), each waiting
on events, never on how fast the machine is: a call running at the signal is answered, no new connection is
taken, and the program ends with 0 having closed the design and ended its session
(`a_call_running_at_the_stop_is_answered_no_new_connection_is_taken_and_the_program_ends_with_0`); a write still
running when a grace of 1 second runs out is stopped and writes nothing, and its design is closed within 2 seconds
with every store released cleanly
(`a_call_still_running_when_the_grace_runs_out_is_stopped_writes_nothing_and_its_design_is_closed`); and a second
signal ends the program with 1 within a grace of 60 seconds (`a_second_signal_ends_the_program_at_once_with_1`).
The debug seam that keeps a call running for a test (`FLO2_CORE_TEST_CALL_DELAY`) lets it go once its stop signal
is raised, so the test of the cut-off waits on that event. The unit tests of `stopping.rs` (the counts, the
durations and the sentences), of `designs.rs`
(`the_stop_closes_each_design_once_let_go_names_one_still_held_and_opens_nothing_more`) and of `door.rs`
(`once_the_stop_has_closed_every_design_a_request_is_told_the_server_is_stopping`) hold the rest.

**Where reflow2 0.105.0 and the four steps above differ, reflow2 was followed**, and the steps' sentences are kept
as the owner decided them, for the owner to amend:

- Step 1 says that, hosted, a request that arrives is answered 503. In reflow2 a request that arrives after the
  first signal finds no listener: its connection is refused. The 503 "this server is stopping" is given only once
  the grace has run out and the close begun, to a request already taken in that reaches a design. A request taken
  in before the signal is served as any other while the grace runs.
- Step 4 says every store is closed within 2 seconds. In reflow2, as here, a store still held by a call at the end
  of the 2 seconds is not closed by the program: it is let go as the process ends, and the operator is told which.
  Nothing committed is lost (interface 1).

**Different from reflow2 0.105.0 in the stop.** None changes a tool's answer.

| In reflow2 | Here | Why |
|---|---|---|
| Each design's sessions are its own, ended when it closes | one table of sessions for the program (R3): the stop ends every session, and the line of each design counts those opened at its address; a session at the address of a design closed earlier, while the program ran, is counted in the total only | choice R3 |
| A waiting change is written through to the export, and said | nothing is written | the export after each write is not carried (section 7) |
| The handlers for a second signal are made once the first has come, in a task of their own, so a second signal sent in that moment can be lost | both signals are taken from the start, and the second is never lost | a supervisor that has decided must be heard |
| The stores are waited for one after another, against one bound | each design is waited for and closed on its own, against the same bound | a design still held takes none of the others' time |
| A request whose body is still arriving holds its design, so the stop says the design was "still held" and it closes as the process ends | the body is read whole before the design is taken, so the design is closed cleanly and the stop says so; the connection is dropped, as in reflow2 | a client that is slow, or gone, keeps no store open (seen on both programs, stopped live on 2026-12-22) |
| A store whose close did not end within 2 seconds, or failed, is said to be "still held" | each is said as what it was; "still held" is said of a design a request holds | the operator is not sent looking for a request that was not there (2026-12-31) |
| On macOS, `kern.maxfilesperproc` is read with `sysctlbyname` | the same number is read from the system's `sysctl` program | the workspace forbids `unsafe` code |

### A copy of every design while it is open

Kept from reflow2: with `--checkpoint-dir DIR` (or `REFLOW2_CHECKPOINT_DIR`), the signal SIGUSR1 copies every design.
An open design is copied with the store's "copy while open" (interface 1); a closed one is copied from the disk while
opens of it wait. Each copy is a whole store as of one commit, under `DIR/<time>/<folder>/graph`, with the design's
identity file beside it (corrected on 2026-12-22: this section said `DIR/<time>/<name>/`). flo2.io does not use it
today: its nightly backup stops the engine. With it, that nightly stop could end. That is flo2.io's choice.

**As built** (build 8 of 8, step 5, on 2026-12-22; `crates/host/src/backup.rs`, `designs.rs`, `door.rs`,
`command.rs`; `graph::Design::copy_while_open`). Drawn from reflow2 0.105.0's `checkpoint.rs` and from
`checkpoint_all`, `checkpoint_one`, `copy_unheld` and `copy_identity` of its `registry_http.rs`, with their layout,
their result file, their order and their words:

- **What is written.** `DIR` is made when it is missing. A set is begun as `DIR/<stamp>.partial/`, the stamp the
  time it began, UTC, as `2026-12-22T041500Z`, with `-2` and so on when that second has a set already. In it each
  design has a folder named as the one that holds it under `--registry-root`, holding `graph`, the store, and
  `graph.id.json`, its identity file. `result.json` is written beside them last, and then the set is renamed
  `DIR/<stamp>`. So a folder without `.partial` is a whole set. Everything in a set is put on the disk before it is
  renamed. The program never deletes a set, whole or not: what to keep is the backup's to decide.
- **`result.json`** holds reflow2's fields: `stamp`, `took_ms`, `copied`, `failed`, and `designs`, each with
  `folder`, `graph_id`, `was_open`, `took_ms`, `ok`, and `error` when it could not be copied. One field is added,
  `made_by` (`flo2-core 0.1.0`), because of the next point.
- **The store in a copy is flo2-core's own.** reflow2 cannot open it, and flo2-core opens no store of reflow2's. A
  design is restored by putting `graph` and `graph.id.json` in its `.reflow2` folder, with the program stopped or
  the design's folder new, and serving it with flo2-core. A set made by reflow2 is restored by reflow2. What moves a
  design between the two is an export and an import. The text index is not in a copy, as in reflow2, and is built
  again at the copy's first open.
- **Whether a restored design answers as it did** is asked with the key reads (build 8, step 9; [the
  checks](../checks.md), section 6), the questions a design must always answer, by the script beside their list. No
  tool and no flag was added for it. It needs `python3` and the program:
  1. Before the copy, ask the design where it is served and keep its answers:
     `python3 -I tools/key-reads/key_reads.py ask http://127.0.0.1:PORT/g/ID/ --to before.json`. The file holds the
     design's words, as a backup does, and only its owner may read it.
  2. Make the copy, and restore it into a new folder as above, not where it lies among the copies: opening a store
     builds its text index beside it.
  3. Compare: `python3 -I tools/key-reads/key_reads.py compare before.json AFTER --carried copy`, where AFTER is the
     restored design's address on a program that serves it, or the folder `.reflow2/graph` it was put in, which the
     program then opens as on a person's own machine (`--program` says where the program is).

  It says apart whether the data is whole, whether what came in is valid and whether the answers agree, and ends with
  0 when all three are so, 1 when one is not and 2 when it could not ask. It prints counts, content hashes and the names
  of reads and of fields, and nothing a design says, so it can be run on real designs. A design written to between the
  first step and the copy holds more than it was asked about, and the script says where: ask when nobody writes, or
  hold the content hash of the copy against the one in the answers. Two things are rightly otherwise after a restore,
  and `reads.json` names them: a search's scores, and so the order of its hits, since the text index is built again
  ([interface 15](../interfaces/15-text-search.md), section 8), and what the program says of its own calls and clock.
- **An open design** is held for its copy, so it is not closed under it. Reads go on. A commit on it waits until its
  copy has ended, as in reflow2, and its call is then answered. On the same mount as the designs a copy links the
  store's tables and copies only what is small, so the wait is short. On another mount, two mounts of one disk in a
  container among them, every byte is copied, and the wait is as long as that takes. A copy is not a use: the idle
  sweep closes the design when it would have.
- **A closed design** is not opened as a design. Its store is opened for the copy, from the disk, and closed again;
  a request that would open the design waits up to 30 seconds for that, then is answered 503 with a wait of 5
  seconds, in reflow2's words. Nothing of the design is read or written; RocksDB tidies its own files in the store,
  as at any open. A design this program would refuse to open, for the schema version it is written under, is copied
  too, its store opened for reading only, so the set lacks no design and no file of it is changed
  (`a_design_under_a_version_not_known_is_copied_with_every_file_as_it_was`).
- **The limit of designs open at once** counts the one store a copy opens. When there is no room, the least recently
  used design with no hold is closed, as for a request. When every design is held, the copy waits up to 30 seconds
  for one to be let go, and the design is then named as not copied. A request that finds the last of the room taken
  by a copy waits for the copy, and is not told to come again. One set is made at a time, one design after another.
- **One that cannot be copied** is named in `result.json` with why, is said in the log, and leaves nothing in the
  set; the others are copied, and the set is whole. So a reader looks at `failed`, not only at the name. It happens
  when another program holds the store, when the store does not open, when an import gives the design another id
  while it is copied, when the disk has no room, or when its folder is itself named `result.json`. A store that is
  found and not served (section 3, "Finding a design") is not in the result, as in reflow2, and is named in the log.
- **Room on the disk** is asked for before each copy: the size of the whole store, or of what is not in a finished
  table where a file of the store can be linked at `DIR`, which is tried and not guessed. Without it the design is
  named as not copied, with both numbers, and nothing of it is written.
- **No set at all**, and a line in the log, when `DIR` or the set's folder cannot be made, when the folder of
  designs cannot be read, or when `result.json` cannot be written. What there is stays `.partial`.
- **A signal during a copy** is one more ask, and any number of them are one: another set is made when the first has
  ended, as in reflow2.
- **With no `DIR`** the signal is logged, in reflow2's words, and the program goes on. It is taken before the folder
  of designs is read. Until this step it ended the program, which is what the system does with a signal nobody
  takes. On a person's own machine the program does not take it, as reflow2's server of one design does not, and
  there the flag is refused by name (R8).
- **A stop during a copy** begins at once, with its grace, and no further design is copied. The set stays
  `.partial`, with no `result.json`, and the log says how many designs it holds. The copy of one design that is
  under way cannot be cut short: it goes on beside the grace, and is waited for with the closing of the designs,
  within the same 2 seconds.
- **A program started with `--read-only`** holds each store open for reading only, and its copies are whole too.
  RocksDB leaves the last commits out of such a copy, without saying so, when they are only in its log, as after a
  kill; `store` puts the log in ([detailed design 1](01-store.md), section 3).

A debug seam, `FLO2_CORE_TEST_COPY_DELAY`, as `<graph id>=<milliseconds>`, holds a design's copy before it begins,
for a test. A release build has no such seam.

**Different from reflow2 0.105.0 in the copy of every design.** None changes a tool's answer.

| In reflow2 | Here | Why |
|---|---|---|
| A stop during a copy can finish the set under its whole name, with each design not reached named as failed | the set stays `.partial` | a set that holds part of the designs because the program was stopped must not read as a finished one |
| `DIR` may be inside the folder of designs; its own test puts it there | refused at start, before anything listens, links followed | a copy among the designs is a design's file to whatever reads that folder: a backup of the folder would hold the copies too. For hard links, `DIR` is put beside the folder on the same mount |
| No look at the room on the disk | asked for before each copy | a disk filled by a backup is one no design can be written on |
| The store opened for a copy is not counted against the limit of designs open at once | counted | `--registry-max-open` bounds what the program holds |
| A design is looked for among the open ones by the id its file names, so one that an import gave another id while open is copied from the disk, which its own open store refuses | looked for by its store, and copied through the store it holds; the copy's identity file names the id its store holds | a design that is open and served is copied, whatever its file says |
| A design that failed leaves an empty folder, or a store with no identity file, in the set | nothing | nothing in a set reads as a copy that is not one |
| A folder of designs that cannot be read gives a whole set of none | no set | it would read as a copy of everything |
| `result.json` does not say which program wrote it | `made_by` | the store inside opens with that program alone |

### The shell (R8)

- **`--call TOOL --args JSON`** (or `-` for the input, or `@PATH` for a file): one call through `callpath`, as on
  a person's own machine. With `--read-only`, it refuses a write. It prints the reply's structured content as one
  line of JSON. It ends with:
  - 0 for a reply;
  - 2 for a reply marked as an error, and for a command line that cannot be read;
  - 1 for anything refused before the tool ran.

  reflow2's 3 ("written, but its export failed") has no use, since nothing is exported after a write (interface
  11). flo2.io's script that times `loop_status` runs `--read-only --graph-path … --call` and judges 0, 1 and 2
  (read from its source); that is kept.
- **`--import FILE`** (or `-`): the `import_graph` tool through `callpath`, with the path. So the write's batch,
  the writer's checks and the cleaning all apply. What was taken out of the document, and which records' earlier
  content was kept and where, are said on the error stream beside reflow2's lines (2026-12-23). reflow2's shell
  import calls the library directly and skips them (`main.rs` 2374-2387).
- **`--export`**: the `export_graph` tool through `callpath`, with the document printed.
- **`--merge-driver BASE OURS THEIRS [PATH]`**, with `--decide ID=SIDE` (`merging.rs`; added 2026-12-29, asked for from use as
  F-003): two exports joined for git ([interface 11](../interfaces/11-the-import-and-export-file.md), section 6a). It opens no
  design, and so runs beside a session. 0 when the result is in OURS, 1 when a person has to choose or a file cannot be read.
  reflow2's own way to finish a conflict is a second flag, `--merge-apply`, whose printed command empties the file it is
  about to read; here the same flag finishes it, on files taken from git's index.

### Setting a repository up for an agent

Added on 2026-12-30 (`setting_up.rs`, `hook.rs`), on the owner's word to keep reflow2's three ways of setting up. In VS Code
an organisation may block MCP. The agent then reaches the design with `--call`, and has to be told so.

- **`flo2-core --set-up vscode-terminal`**, at the top of a repository, writes under `.github/`, for the team to commit: an
  instructions file; one hook file; a stub for each served skill, with the description an agent matches on and the command that
  reads the text; and one for each slash command that is another name of a skill, or one tool. It adds `.flo2/` to
  `.gitignore`. Run again after an update, it refreshes them, and removes the stub of a skill served no longer.
  `--preview` says all of it and writes nothing. `--take-out vscode-terminal` removes the files and leaves `.gitignore`.
- **Whose a file is.** Each Markdown file carries a line with a fingerprint of the rest of it. Where that fits, whatever the
  line ends, the file is flo2-core's; edited, or without the line, it is somebody's, is left alone, and is named. The
  hook file is JSON and has no room for one, so it is flo2-core's while it is what flo2-core writes. So a release that writes
  another hook file has to know this one too.
- **What it only says.** The approval rule in a person's own settings, the merge driver in a clone, and the install are
  the person's; no file in a repository may set them. The rule covers every call: the owner does not want to be asked about each
  change (2026-12-29).
- **VS Code's own rules**, from its documentation as read on 2026-12-30. A skill is a slash command too, and prompt files run
  only in its older runtime, which is to go by February 2027; so no prompt file is written. A skill's name is its folder's,
  and a description over 1,024 characters leaves the skill out, so a longer one is cut at the end of a sentence. The two
  runtimes give an event named with a capital the same fields, read `timeoutSec` alike, and read a hook's answer in different
  places.
- **`flo2-core --hook vscode`** answers in both places. `SessionStart`: what `loop_status` says is owed, eight things at most,
  and how the exported file stands, or how to get a design where there is none. `Stop`: the agent is held once, and only when
  the design changed after its exported file was written, with the command that writes it. It opens the design for reading, makes
  none, and never fails an agent's session: what goes wrong is said at the start and holds nobody at the end.

**For Claude Code** (added on 2026-12-30, on the owner's word), `flo2-core --set-up claude-code` does the same for an agent that
has MCP. What differs:

- **What it writes.** `.claude/skills/<name>/SKILL.md` for each skill and each slash command; the hooks in
  `.claude/settings.json`; and the server, `flo2-core` with no arguments, in `.mcp.json`. There is no instructions file: the
  server gives its instructions as it connects.
- **The person alone starts each command.** The agent is told of the skills as it connects, so a second list would only take
  room from its work.
- **The two JSON files are often there already.** One that is there is never written again, since writing it would put
  every line of it in another order. One that holds flo2-core's lines among its own is as it should be; for one that does not,
  the lines to add are printed. So a later release that changes these lines says them, and a person changes them.
- **`flo2-core --hook claude-code`** says what the other hook says, with tools in place of commands, and answers in the one
  place Claude Code reads. The line in the settings ends quietly where flo2-core is not installed.
- **Not in the plugin** (R9), whose commands would be named `/flo2-core:where`.

| In reflow2 | Here | Why |
|---|---|---|
| `reflow2 init` writes Claude Code's hooks into `.claude/settings.local.json`, for one person | into `.claude/settings.json`, for the team, and never into a file that is there | the line names no path of one computer, and what is somebody's is left alone |
| that hook counts edits made without the design, and changes whose spread was not looked at | neither | detailed design 7, choice C4 |
| `reflow2 init . --harness vscode-cli`, `reflow2 update`, `reflow2 init --remove`, `--check` | `--set-up vscode-terminal`, the same again, `--take-out`, `--preview` | flo2-core is one program, with flags and no verbs (R8) |
| `reflow2 read` and `reflow2 write`, so that a rule lets reads through | one rule for `flo2-core`; `--read-only` before `--call` for who wants the other | the owner's word |
| a prompt file for each slash command | a skill the person alone starts | prompt files are going |
| the hook at the end writes the export, and asks for the loop when it was not looked at | the agent is told to write it, and to look | nothing is exported by itself (F-002) |
| the setup records where the export is kept, in `.reflow2.toml` | nothing: the last file exported to is the one followed | interface 10, `exported_file` |

### The plugin files (R9)

- **Claude Code's format.** `.claude-plugin/plugin.json`, at the root of the repository, names one server,
  `flo2-core`, started as `flo2-core` with no arguments. The default place, `./.flo2/graph`, is made at the first
  write (R2). The plugin's version is the program's.
- **The agent plugins spec.** Its manifest names the same command. Its file name and fields are taken from the
  spec's version current when the files are written. Each format's own validator runs in the build checks
  ([the checks](../checks.md), section 2, row 10).
- **No skills, hooks or commands in the plugin.** The skills are served by the program (interface 16), and the
  line that nudged at a session's end was not carried (detailed design 7, choice C4).
- **The program is found on the PATH.** An install script fetches the release for the machine and checks its
  checksum, as reflow2's does, for four targets: Linux and macOS, on x86-64 and ARM. The plugin carries no
  program.

**As built** (build 6 of 8, step 8, on 2026-12-18):

- **Claude Code's files.** `.claude-plugin/plugin.json` holds the server in its `mcpServers`: the command
  `flo2-core` and nothing else. There is no `.mcp.json` at the root, since Claude Code would also read that file as
  the servers of anyone working on this repository. Claude Code 2.1.349 was seen to start the server on the PATH,
  with no arguments, in the folder its session works in, so the design is `./.flo2/graph` there.
- **The Agent Plugins files.** `plugin.json` and `mcp.json`, at the root of the repository, follow version 1.0.0
  of the specification, its newest published version on 2026-12-18. The specification's repository also holds
  1.1.0, marked as a working draft, whose schemas differ from 1.0.0's only in the version they name. `mcp.json`
  names the server `flo2-core`, of type `stdio`, with the command `flo2-core`. `plugin.json` says what
  `.claude-plugin/plugin.json` says, apart from the server, which this format keeps in `mcp.json`.
- **The validators.** The check on GitHub runs `claude plugin validate` from Claude Code's npm package, version
  2.1.349. It warns that the repository's own `CLAUDE.md` is not loaded by a plugin, which is so and is meant: that
  file is for people working on the repository. So the step does not pass `--strict`; it holds that the validator
  found no error, that its one warning is that one, and that the plugin provides one server, `flo2-core` over
  stdio with no arguments. The specification ships schemas and no program, so `tools/check-agent-plugin.py`
  validates both files against the 1.0.0 schemas, copied unchanged into `tools/agent-plugins/`, and checks the
  rules of the text that a schema cannot hold: both files name the same version, and the command is one token.
- **The install script**, `tools/install.sh`. It fetches `flo2-core-<machine>.tar.gz` and `checksums.txt` from
  the release (the latest, or the tag `FLO2_CORE_VERSION` names), where the machine is `linux-x86_64`,
  `linux-arm64`, `macos-x86_64` or `macos-arm64`, and each archive holds the one program, `flo2-core`. The
  archive is installed only when its sum is the one `checksums.txt` names: where reflow2's script installs
  without checking when a release has no `checksums.txt`, this one installs nothing. The program goes to
  `~/.local/bin` (or `FLO2_CORE_BIN_DIR`) and must answer `--version` before it replaces anything; the program it
  replaces is kept beside it under its version, as reflow2's script keeps its own. `--from` installs from a copy
  on the machine: a program built there, or a folder holding a release's files, whose sum is checked as a
  download's is. So the check installs without a release. Since 2026-12-29 a download that stalls, or whose connection
  fails, is given up after 30 seconds (`FLO2_CORE_STALL` sets another time) and asked for again, twice, each time in
  words, and then refused with nothing installed. Until then one that stalled was waited for without end, with nothing
  said (reported from use as F-005). A file that is not there is refused at once. Held by
  `crates/host/tests/the_installer.rs`.
- **The release files the script fetches** are made by `.github/workflows/release.yml` (build 7 of 8, step 9,
  written on 2026-12-21). Since 2026-12-29 the owner makes a release by merging its pull request: one titled
  `Release` and the version, which raises the version in `Cargo.toml`, `Cargo.lock`, `plugin.json` and
  `.claude-plugin/plugin.json` and says, under the heading `## Notes for the release`, what is new and what a person has to
  do. On the pull request the workflow holds it to that title and those notes and builds all of it, publishing nothing; on
  the merge it does the same again, and makes the tag, `v` and the version, with the release at the end. The notes stand
  over GitHub's own list of the merged pull requests. A push to `main` that leaves the version as it was publishes nothing,
  and one that raises it otherwise fails (`tools/release-of.sh`, held by `crates/host/tests/the_release.rs`). A tag pushed by
  hand still publishes, as it alone did until then; the workflow first holds that it names the version `Cargo.toml` gives
  the workspace. It then builds the program with its default features, RocksDB
  among them, on four of GitHub's machines, each the machine the program is for, with nothing cross-compiled:
  `linux-x86_64` on `ubuntu-22.04`, `linux-arm64` on `ubuntu-22.04-arm`, `macos-x86_64` on `macos-15-intel` and
  `macos-arm64` on `macos-15` (GitHub has retired its `macos-13` and `macos-14` machines). Linux is built on 22.04,
  as reflow2's is, so the program runs on the C library of Ubuntu 22.04, Debian 12 and later. Each build runs the
  program, which must answer `--version` with the tag's version, packs it, and installs the archive with
  `tools/install.sh --from` on the same machine, its sum checked. Once all four pass, `checksums.txt` is written.
  The last job, the only one that may write to the repository, pushes the container image and makes the release as a draft holding the four
  archives and `checksums.txt`, holds that all five are there, and only then publishes it, so the latest release
  never lacks a file. A tag with a hyphen, such as `v0.2.0-rc.1`, is published as a pre-release, which the script
  does not take as the latest. The files are packed and summed by `tools/pack-release.sh`, where their names are
  written once; `crates/host/tests/the_plugin.rs` makes a release's files with the same script and installs them. A
  pull request that changes the workflow, `tools/pack-release.sh`, `tools/install.sh` or a file in `docker/` builds
  the four and keeps them as the run's artifacts, never as a release. Since 2026-12-22 the container image is built
  from the two Linux programs and tried before the release is made (below).
- **The place on a person's own machine is `./.flo2/graph`**, not reflow2's `./.reflow2/graph`. So a project that
  has a reflow2 design keeps it untouched beside the new one during a trial. Hosted keeps reflow2's layout, for
  the gateway (R1).
- **The container image** is made as reflow2's is: user 1000, the folder `/data`, port 8080 inside, a health
  check that asks `/readyz`. Its entry passes `--registry-root "$REFLOW2_REGISTRY_ROOT" --http 0.0.0.0:8080`. So
  flo2.io's start command works unchanged.

**As built, the container** (build 7 of 8, step 9, on 2026-12-22; `docker/Dockerfile`, `docker/entry.sh`,
`docker/build.sh`, `docker/smoke.sh`), drawn from reflow2 0.105.0's `Dockerfile`, `docker/build.sh` and
`docker/smoke.sh`:

- **What it holds.** Ubuntu 22.04, the system the release's Linux programs are built on, and the program, copied in
  from a program already built and never compiled in the recipe. The account and its group are 1000:1000, `/data` is
  a volume that account owns, port 8080 is named, and `MALLOC_ARENA_MAX` is 2. The health check asks `/readyz` in
  bash, with reflow2's own line and times, since the image holds no HTTP client.
- **The entry**, `docker/entry.sh`, is a script that ends by becoming the program, so a stop sent to the container
  reaches the program itself. It passes `--registry-root` with the folder `REFLOW2_REGISTRY_ROOT` names, then
  whatever follows the image's name in `docker run`, then `--http` with `REFLOW2_BIND` (`0.0.0.0:8080` unless set),
  and `--http-allow-host` when `REFLOW2_ALLOW_HOST` is set, as reflow2's entry does. The program reads
  `REFLOW2_TRUSTED_GATEWAY`, `REFLOW2_HTTP_MAX_REQUEST_BYTES` and, since build 8, step 5, `REFLOW2_CHECKPOINT_DIR`
  itself. Any other setting is left alone, so one that flo2-core does not know stops nothing.
- **flo2.io's start command.** Its `docker run` line (`ops/flo2-reflow2-upgrade`) works unchanged but for the
  image's name: `--ulimit`, `-p 127.0.0.1:8900:8080`, `-v <folder>:/data`, the settings
  `REFLOW2_REGISTRY_ROOT=/data` and `REFLOW2_TRUSTED_GATEWAY=flo2.io`, `--user 1000:1000`, and, after the image,
  `--registry-max-open 64`. Around that line, the same script and others of flo2's name the engine's program and its
  answer: they copy `/usr/local/bin/reflow2-mcp` out of the image, compare `--version` with `reflow2-mcp <version>`,
  and look for the engine by the image's repository. Here the program is `/usr/local/bin/flo2-core` and answers
  `flo2-core <version>`, so those names change when flo2.io is moved, which waits for the owner's word.
- **`docker/build.sh`** makes the image from a program given to it, or from one it builds from the checkout, and
  hands docker only the files the recipe reads. It runs the program on the base first, since a program built on a
  newer system ends as the container starts: on Ubuntu 22.04, else on 24.04, saying that such an image only
  tries the packaging. The release names the base and allows no other.
- **`docker/smoke.sh`** shows that an image serves, in containers bound to `127.0.0.1`: started with nothing said,
  it is healthy and answers `/readyz` from outside; started with flo2.io's settings, arguments, account and
  open-file limit, it serves a design made before it started and one made while it ran, each made with the image's
  program as flo2.io makes one, the opening naming the gateway and a write on one not seen on the other;
  `docker stop` closes both designs and ends it with 0; and one call is answered from a container whose own files cannot be
  written, as flo2.io's nightly timing makes one.
- **In the release** (`.github/workflows/release.yml`), the image is built from the program in each Linux archive
  and tried with `docker/smoke.sh`, on x86-64 and on ARM, each on a machine of its own kind, before anything is
  published; an image that does not serve stops the release. Until 0.4.0 it was pushed to no registry.
- **Published** since the release after 0.4.0, on the owner's word of 2026-12-30: `ghcr.io/flo2-connector/flo2-core`, tagged
  with the version and, but for a pre-release, `latest`. `docker/publish.sh` makes one name of the two images that were tried,
  so each computer fetches its own, and reads it back. The release's notes name it by its digest, since a tag can be moved.
  A version that is out is given no other image. The same script runs on every pull request that builds the release's files, on a
  registry that lives as long as the job, and what it pushed is fetched and started. GitHub makes a new package private; its
  owner opens it once, by hand, and the release warns until that is done.
- **Without a container**, the test
  `the_containers_entry_starts_the_program_with_flo2_ios_settings_and_arguments` (`crates/host/tests/over_http.rs`)
  runs the entry on every check, so a flag it passes and the program does not take fails there first. reflow2
  published five images that ended at once for that reason.

**Different from reflow2 0.105.0 in the container.** None changes a tool's answer.

| In reflow2 | Here | Why |
|---|---|---|
| With `REFLOW2_REGISTRY_ROOT` not set, one design is made and served over HTTP at `REFLOW2_GRAPH_PATH`, `/data/graphs/default/graph` unless set | with it not set, every design in `/data` is served; and with `REFLOW2_GRAPH_PATH` set and no folder named, the entry ends with 1, saying to name the folder in `REFLOW2_REGISTRY_ROOT` | flo2-core does not serve one design over HTTP (the table of the command line, above). Serving another folder than the one asked for would show the design as missing |
| The entry is a line of shell in the recipe | a script beside it, `docker/entry.sh` | the check runs the same file, with no container |
| `docker/smoke.sh` makes its two designs by serving each alone from a container | it makes them as flo2.io's gateway does, one of them while the container serves | one design is not served over HTTP; and that is how flo2.io makes them |
| The program is `reflow2-mcp` | `flo2-core` | its name |
| The image is published with each release | it is built and tried, and pushed nowhere | publishing it is the owner's decision |

**Decided while building it, on 2026-12-20** (build 6 of 8, step 9, under the owner's standing word of 2026-12-14
on the gaps found in building). The specification says that a client which is given no working folder for a
plugin's server starts it in the plugin's own folder (version 1.0.0, section 7.2.1), and names that folder to it
as `PLUGIN_ROOT` (section 9.1). `mcp.json` gives no working folder, since a project's folder cannot be written into
a file every project shares. So such a client would start flo2-core in the plugin's folder, and the default place
would put one design there for every project the plugin serves. Claude Code starts the server in the folder its
session works in, and names the plugin's folder as `CLAUDE_PLUGIN_ROOT`.

- **What.** Started with no place named (no `--graph-path`) in a folder that is the plugin's own, or below it, by
  `PLUGIN_ROOT` or `CLAUDE_PLUGIN_ROOT` and both paths made real, the program keeps no design there. It answers
  the client's `initialize` itself, as the server would, then asks the client for its folders (`roots/list`, the
  MCP roots) once the client has said the session is open, and keeps the design at `./.flo2/graph` in the first
  folder named. The session then goes through the holder of that place (R7), as any other: the opening, and what
  the client sent while it was asked, are handed on, and the holder's answer to the opening is not passed back a
  second time. The first folder must be a `file:` address of a folder on this machine outside the plugin's.
- **With no folder.** A client that names no `roots` in its `initialize`, answers the ask with an error or with
  no folder, names one that does not do, or does not answer within 30 seconds (the holder's own wait), is served
  the tools with no design: every tool is listed, and every call is refused before it runs, saying that the
  program was started in its plugin's folder, which every project shares, so it keeps no design there; why it
  found no folder; that nothing was read and nothing was written; and to start it in the project's folder or name
  the place with `--graph-path`. The same is said in the program's error output. A call from the shell started
  there (`--call`, `--import`) has no client to ask: it is refused before anything is opened, and ends with 1.
- **Why.** The plugin's folder is shared by every project, and may be replaced on an update, so a design kept
  there would be one design for every project, lost with the plugin. The client knows the project's folders and
  MCP gives a way to ask for them, so no tool and no argument is added. A client that started the program in a
  project's folder is never asked anything, so Claude Code is unaffected.
- **What was not chosen.** Keeping the design in the plugin's data folder (`PLUGIN_DATA`): it is one folder for
  every project, as the plugin's own is. Refusing the opening itself: the client would show the server as failed,
  with no words of why, where a refusal of each call says it to the agent. Telling the plugin's folder by the
  plugin's files found in the working folder: a project that holds a copy of the plugin's files, as this
  repository does, would be read as the plugin. Following a client's later change of its folders
  (`notifications/roots/list_changed`): the design a session holds does not move while it runs; a new session asks
  again.
- **What it does not reach.** MCP's version of 2026-07-28 has no opening handshake and marks roots as deprecated.
  A client that speaks it and starts the program in the plugin's folder gets the refusal above, which says how to
  start it.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| R1 | How a design is found in the folder, hosted (`identity.rs` gave finding to `host`; detailed design 3) | reflow2's identity file beside each store, read at request time; one index file for the folder; folders named by the id; open each store to read its id | **Keep reflow2's layout and identity file.** The file is read to find a design; the id in the store is the truth, and the two must agree | flo2.io makes, copies, finds and trashes designs by that file, so the gateway and its tools work unchanged. No store is opened to find one. An index file or folders named by id would change flo2.io |
| R2 | When and how a new design is made | reflow2's way: at start on any place with no store, unless told not to; only at start on a named place; only at the first write | **At start on a named place; at the first write on the default place; never hosted by a request; never by a read.** `host` mints a 16-character id, `graph` writes it in the first commit, then the identity file is written | flo2.io makes a design by starting the program on a named place. A plugin started in every folder must not make a design in each. reflow2 avoids that with a second flag and a separate server for a folder with no design; this needs neither |
| R3 | The protocol library, and how sessions are kept | rmcp at reflow2's version, with its settings; rmcp at its latest; another library | **rmcp at its latest release when building starts (3.12.1 on 2026-12-05; 3.17.0 since 2026-12-22; 3.17.1 since 2027-01-01), and each later one at the monthly review, with its own settings; one service and one table of sessions for the whole program; closing a design ends no session** | Requirement 9 asks for the latest release, and 3.12.1 answers the same five versions as reflow2's 3.12.0 (changed on the owner's word of 2026-12-05; first written as 3.12.0). The same five versions and the same exchange flo2.io's gateway handles today. One table is what interface 12 already says |
| R4 | When a design counts as busy | reflow2's way: until its answer's first bytes leave; until each call's reply has been handed back | **Until each call's reply has been handed back** | In reflow2 a design whose call is still running can be closed to make room, and its sessions ended |
| R5 | The starting numbers, hosted | each could start from reflow2's (no limit where it has none), or from flo2.io's | **64 designs open at once; closed after 15 minutes unused; 128 calls at once, a request past that waiting up to 5 seconds and then told to wait; a call's time 300 seconds; 4 MiB a request.** A view lasts no longer than its call. Each is set again by the run of 100 callers at once | 64 and 15 minutes are what flo2.io runs, and the run starts from them (decided on 2026-12-03). 300 seconds is the longest flo2.io waits for any call (the export when it copies a design). 128 is above the 100 callers the requirement names; it is a guess until the run. **Rehearsed on the test machine on 2026-12-23** (build 8, step 10): 64 designs, 15 minutes and 128 calls are put forward to stand, in a container of 1 GiB too, with no finished answer kept behind flo2.io's gateway; each with its measurement in [the checks](../checks.md), section 5. **Run on flo2.io's box on 2026-12-24:** with 64 designs open the pass mark is met, 37 calls in flight at the most; with 8 the same load is not served |
| R6 | How the program stops | reflow2's way: let calls finish, then close, when serving over HTTP, and no handler otherwise; the same stop for every way of running | **The same stop for every way of running:** no new calls, calls let finish for up to 5 seconds, their stop signals raised, every store closed within 2 seconds | A person's harness may end its server with a signal. A call running then is answered, not cut off; a write whose reply is lost leaves the agent to read it back. One stop for every way is one thing to test |
| R7 | Two sessions on one design, on a person's own machine | reflow2's way: a shared server on a loopback port, up for 2 hours; a holder on a socket only the person's account can open; no sharing, with the second session told another holds the design | **A holder on a socket only the person's account can open, stopping 60 seconds after its last session.** The code-placement document proposed no such way; this reverses that | reflow2's set-up scripts turn sharing on for every project, so two sessions in one folder work today. Its port lets any account on the machine write as the person. Without sharing, a second session could not use the design at all |
| R8 | The flags, and the shell | keep reflow2's 55 flags; keep only those the three ways need, under reflow2's names; new names | **Keep 18, under reflow2's names (section 7), and add two for the new limits** (a third, `--replies-kept`, added on 2026-12-23)**.** The shell's import and export run the tools through `callpath` | flo2.io's start command, its making and copying of designs, and its timing script work unchanged. The shell no longer skips the checks a tool call makes |
| R9 | The plugin, and the place on a person's own machine | the program inside the plugin; the program on the PATH, installed by a script; a start script that fetches it. The place: reflow2's `.reflow2/graph`, or a new one | **The program on the PATH, installed by a script that checks its checksum; the plugin names it and carries no skills or hooks. The place is `./.flo2/graph`** | The plugin stays small and is the same on every machine. A new place leaves a project's reflow2 design untouched during a trial. The name is the owner's to choose |

## 5. Failures

| Failure | When | What the caller is told |
|---|---|---|
| Not an address of a design | any path that is not `/g/<id>/`, or an id outside the rule | 404, how an address is formed, no list |
| No such design | an id the folder does not hold | 404, that no design of that id is served here |
| A design found and not served | its identity file is missing or unreadable, or names another id than its store | 404, why; the log names the folder |
| Over the size | over 4 MiB unless set | 413, with the limit; no design opened |
| At the limit of calls | no room after 5 seconds | 503, wait 5 seconds |
| At the limit of designs | every open design held | 503, wait 5 seconds, in reflow2's words |
| A copy for a backup is running | on that design, not open, and not over in 30 seconds | 503, wait 5 seconds, in reflow2's words |
| The open failed | the store could not be opened or put together | 503, wait 30 seconds; remembered for 30 seconds |
| Stopping | after the first signal: a new connection is refused; once the grace has run out, a request taken in before it that reaches a design | 503, wait 5 seconds, "this server is stopping", in reflow2's words |
| A session not known, or none sent | rmcp's check | 404, or 400 |
| A design written under a schema version not known, newer or not | before its store is opened | the design is not served; its version and the ones known are named, and no file of it is changed (detailed design 3, choice G4; since 2026-12-22) |
| No design yet, on a person's own machine | a read of the design on the default place before the first write | a reply marked as an error: no design here yet, and the first write makes one at that place. Nothing is made. `get_instructions`, `get_skill`, `find_tools` and `describe_schema` are answered, on an empty design in memory that goes with the answer: they say how to work with a design, and the skill that starts one is among them. Until 2026-12-30 they were refused too, after reflow2's `--only-if-present` (measured 2026-12-18), which offers a tool of its own to start a design where flo2-core has none; an ordinary reflow2 session answers them |
| Started in the plugin's own folder, and the client names no folder | no `roots` in its `initialize`, an error, no folder, one that is not a folder on this machine or is the plugin's, or no answer in 30 seconds (R9) | every tool is listed; every call is refused before it runs, saying where the program was started, why no folder was found, that nothing was read or written, and how to start it. Nothing is made |
| A call from the shell in the plugin's own folder | `--call` or `--import` with no place named (R9) | refused before anything is opened, saying to run it in the project's folder or name the place; ends with 1 |
| The holder cannot be reached | no answer on its socket after 30 seconds | the program ends, naming the socket and the log |
| The holder could not start | the holder a program started ended with a failure | the program ends at once, with the last lines of the holder's log, naming the socket and the log |
| The holder's folder is not the account's alone | it is not a folder, belongs to another account, or other accounts may open it | the program ends saying which, and that nothing was opened; nothing is made |
| The socket's path is too long | over 103 bytes | the program ends, naming the path and the two settings that shorten it |
| A connection from another account | at the holder | refused, and said in the holder's log; the account's program is sent nothing |
| The store is held by another process | when a session joins the holder, when a call from the shell opens the design itself, or when a first write makes it | waited for up to 30 seconds; then refused with the store's words, and a program that was joining ends |
| The holder ends a session first | the holder stopped on a signal, or ended | the program ends, naming the holder's log |
| The holder's socket, log or folder is removed while it runs | a look, every second and before each wait for a connection | made again at the same path, for this account alone, and said in the log; the sessions on the holder go on, and a program started meanwhile joins it |
| Too few open files allowed | at start | a warning with the numbers, never a refusal, as in reflow2 |

## 6. Threads, memory and disk

- **Threads.** One async runtime with one worker for each core and 16 MiB stacks, as reflow2 has. Opens, closes
  and copies run on the blocking pool. So does each call, which may wait there for another design to open: hosted,
  the pool has room for two threads for each call at once (section 3, "The finder, as built").
- **Memory.** The one store budget for the whole process (128 MB to start; detailed design 1, choice C6), set once
  before any store opens; and each open design's text index (detailed design 5). `host` holds the table of open
  designs, rmcp's table of sessions, and one hold for each call. On a person's own machine, what was read of the export
  files a design pins, within the bounds of section 3, "The designs a design pins", and one more file while it is read.
- **Disk.** `host` writes the identity file when it makes a store, the holder's socket and log in the runtime
  folder, and the copies asked for by SIGUSR1. Nothing else. reflow2 also writes, beside each store, a version
  stamp, a sync record, the client's record, a usage file, and the shared server's record and log. None of these
  is written here.
- **Open files.** At start, the soft limit is raised to the hard one, and a warning is given if designs × (64 + 12)
  + 32 is over it: reflow2's arithmetic, where 64 is each store's open files (detailed design 1, choice C6).
  flo2.io sizes its container's limit by its own arithmetic: 84 for each design and 256 for the process, with
  half kept free. Built on 2026-12-21 (build 7 of 8, step 8; `crates/host/src/files.rs`, from reflow2 0.105.0's
  `file_handles.rs`): hosted only, as in reflow2, before the folder is read; the raise said when it changed
  something or failed, and the warning in reflow2's words, naming the three numbers, the remedy, and how many
  designs fit; the files open now, read for `/readyz` from the same file. Its unit tests are reflow2's, with
  flo2.io's numbers of 2026-10-28, and the raise run in the test's own process on Linux.

## 7. What comes from reflow2 0.105.0

| reflow2 | Here |
|---|---|
| `main.rs`: 55 flags and 23 settings read from the environment, more than a dozen ways of running | three ways and the holder (R8). Kept under reflow2's names: `--graph-path`, `--read-only`, `--call`, `--args`, `--import`, `--accept-newer`, `--export`, `--registry-root`, `--http`, `--http-allow-host`, `--http-trusted-gateway`, `--http-max-request-bytes`, `--registry-max-open`, `--registry-idle`, `--checkpoint-dir`, `--shutdown-grace`, `--store-memory`, `--version`; and the settings `REFLOW2_TRUSTED_GATEWAY`, `REFLOW2_HTTP_MAX_REQUEST_BYTES`, `REFLOW2_CHECKPOINT_DIR` and `RUST_LOG`. Added: `--calls-at-once`, `--call-time`, `--replies-kept`, and `--hold`, which only the program uses; and the setting `FLO2_CORE_HOLDER_IDLE`, the holder's time after its last session (R7) |
| `registry.rs`, `registry_http.rs`: the folder, the slots, the busy answers | kept (R1, R5), with the hold until each reply is handed back (R4), the size checked before an open, no list of designs in a 404, and no session ended when a design closes (R3) |
| `host_gate.rs`, `request_size.rs`, `readiness.rs` | kept, with their words; `/readyz` gains a line on the views held and one on the limits |
| `drain.rs` | kept, for every way of running (R6) |
| `file_handles.rs` | kept |
| `checkpoint.rs` | kept (`backup.rs`), but for the differences section 3 names |
| `shared.rs`, `proxy.rs` | the holder, on a socket only the person's account can open (R7) |
| `caller.rs` | the local and trusted-gateway rules kept; the rule for a hosted program with no gateway kept (nobody can sign); signed tokens not carried |
| `identity.rs` (library): minting, the identity file | kept for making a design (R2); the id and the name live in `meta` (detailed design 3) |
| `one_shot.rs`: the shell | `--call`, `--import`, `--export`, through `callpath` (R8) |
| `runtime.rs` | kept |
| `Dockerfile`, `docker/build.sh`, `docker/smoke.sh` | `docker/` (section 3, "The plugin files", its container) |
| `docker/publish-index.sh`, `docker/image-release-notes.sh` | not carried: no image is published |

Not carried, each a way of running or a flag that the three ways do not need:

- the remote attachment and its set-up of a key;
- the design held in memory only;
- the shared server's flags, replaced by the holder;
- the server for a folder that has no design, and the flag that asks for it: a folder with no design makes its
  store at the first write instead (R2);
- the pointer file to a remote design;
- comparing two exports, and merging them but for git (the merge driver was not carried either, until 2026-12-29);
- the snapshot export;
- describing and listing the tools from the shell;
- the two verbs for reading and writing from the shell;
- the export written after each write;
- the reply shapes per client and the 44-tool listing (decided on 2026-12-02);
- checking signed tokens, with its six flags (decided on 2026-12-02).

## 8. Tests

- **flo2.io's gateway, unchanged, against flo2-core:** interface 12, section 10, the points about the gateway
  itself. Built on 2026-12-22 (build 7, step 10) as a trial that is run by hand. flo2 is private, so the trial is kept
  with the gateway, in flo2's own repository, and only what it showed is written here. It runs the gateway at commit
  286440f, with flo2-core on a folder of made-up designs, started with flo2.io's setting. A relay between the two
  passes each request on and notes it. It prints one line for each of six points and ends with 1 when any is not
  shown. Run on that day, it showed all six:
  - a signed-in person lists the tools, reads, writes and settles, each write credited to her with the agent beside
    her; no sign-in, one made for another address and an old one are answered 401;
  - the gateway signs a settling call the chat left unsigned; the same call straight to flo2-core with nobody named
    is refused, and so is one signed as another through the gateway;
  - a person who may not read a design is refused, no request for it reaches flo2-core, and its store is not
    touched;
  - the port is bound to 127.0.0.1 only, and a connection to the machine's own other address is refused;
  - a design the gateway makes is served at once, and a write in it is credited once its people are recorded in it;
  - a copy the gateway makes, for a person the original holds, is a design of its own, and the original is
    unchanged.

  It was tried on set-ups that should fail: with no gateway named at flo2-core's start the points on settling and on
  the copy are not shown, with the second person let in the point on refusing him is not, and a copy of flo2 at
  another commit is not run at all.
- **What that trial found flo2.io has to settle before it is pointed at flo2-core**, beside the program's and the
  image's names (section 3, "As built, the container"):
  - `add_contributor`: the gateway calls it before a write in a design that does not hold the person or the agent,
    so in every design it has just made, and in a copy for a person the original does not hold. Each such write is
    then refused by the gateway and changes nothing. The owner decided on 2026-12-22 that the gateway will call
    `create_node` there, which both engines serve, and that flo2-core gets no tool for it;
  - its own lists of the engine's tools and skills, made from reflow2 0.105.0's: of the 30 skills it tells a chat
    of, flo2-core answers 14, and it offers a chat every tool reflow2 serves to one, those flo2-core does not have
    included, each of which flo2-core refuses by name;
  - a reply's text at a design's own address, where the gateway passes a reply on as it is. reflow2 puts the data in
    the text too for a client it does not know, as it does not know the gateway; flo2-core gives every client one
    shape (interface 10, section 8), with the data in `structuredContent` and a sentence in the text that says so. A
    client that reads only the text finds no data there. The connector's own address is not affected: the gateway
    writes those replies itself;
  - SIGUSR1, which ended flo2-core, where reflow2 0.105.0 logs it and goes on. Settled on 2026-12-22 (build 8, step
    5): it copies every design, or is logged (section 3), and there is nothing left for flo2.io to settle. flo2.io
    sends none today. Should its backup use it, the folder for the copies is outside the folder of designs, and a
    copy is restored by flo2-core. Its start command mounts the folder of designs alone, and a second mount for the
    copies would have every byte copied; one mount of the folder that holds both lets a copy be hard links.
- **flo2.io's gateway's own tests, for information** (2026-12-22, the same commit, on nodejs.org's node 22, with a
  made-up design in place of flo2's own): against reflow2 0.105.0, 1,968 tests, of which 1,959 passed, 6 were
  skipped and 3 failed, those that read a document of flo2's that was not taken. Against flo2-core 1,537 passed and
  426 failed: 360 for want of `add_contributor`, 42 because they serve one design over HTTP, and the rest on that
  document, and on tools and an evaluation of reasoning that flo2-core does not have. With a stand-in in front of
  flo2-core for those first two and for five more of the tools it does not serve, 1,777 passed, and no failure was a
  difference in a kept tool's answer that these documents do not already settle or leave to build 8.
- **Making as flo2.io makes** (built on 2026-12-22, build 7, step 9; `crates/host/tests/over_http.rs`, with the
  `rocksdb` feature, from flo2's `minter.ts`):
  - the program started on a new folder's named place, sent one opening, with its input then closed, answers it and
    ends with 0, and leaves a store and an identity file whose id fits the gateway's rule (the `make` that every
    hosted test makes its designs with);
  - a design made while the hosted program runs is served at its address with no restart, and one whose folder is
    removed, as the trash removes it, is no such design and is not made again by being asked for
    (`a_design_made_while_the_program_runs_is_served_with_no_restart_and_one_removed_is_no_such_design`).
- **Copying as flo2.io copies** (built the same day, from flo2's `copies.ts`): the original exported over HTTP, a
  new design made, and, over the input and output, `import_graph` by a path, `get_node`, and `add_change_event` with
  `reflow2/writes_for`. The copy keeps its own id, holds every record and link of the original and the one entry
  more, by the person who copied it, and is served at its own address by the program that was running; the original
  is unchanged (`a_copy_made_as_flo2_io_makes_one_is_a_design_of_its_own_with_the_same_records`). When the original
  does not hold the person, `copies.ts` calls `add_contributor`, which is not one of the tools kept here.
  The owner decided on 2026-12-22 that the gateway will call `create_node` instead. Until it does, the person is
  recorded in the original beforehand, and a copy for anyone else is refused at that call and removed whole by
  `copies.ts`.
- **Taking a design into a file as flo2 does** (built the same day, from flo2's `ops/flo2-design-copy`): an export
  taken over HTTP, imported from the shell into a new store and exported over a file, keeps the design's id and its
  content hash (`a_design_taken_from_the_engine_through_the_shell_keeps_its_id_and_its_content_hash`).
- **The upgrade check:** an opening sent to `/g/<id>/` is answered 200, with the line that names the trusted
  gateway. Built on 2026-12-21, with each call's metadata (below).
- **The container** (built on 2026-12-22, build 7, step 9): its entry, run without a container, in the test named in
  section 3; and the image itself, by `docker/smoke.sh`, in the release's workflow.
- **A held design is not closed:** with a limit of one design and a slow call on it, a request for another design
  is answered 503, and the slow call's reply arrives. Built on 2026-12-21, with the folder of designs (below).
- **Closing a design ends no session:** after an idle close, the next call on the same session is answered and
  reopens the design. Built on 2026-12-21, with the folder of designs (below).
- **An over-size request is answered 413**, and no design is opened (count of opens). Built on 2026-12-21, with the
  door (below).
- **At the limit of calls,** a request is answered 503 after 5 seconds, and is answered when sent again. Built on
  2026-12-21, with the door (below).
- **The stop:**
  - a call running at the signal is answered (built on 2026-12-21, hosted, build 7, step 8: section 3,
    "Stopping (R6)", its "As built");
  - a second signal ends the program with 1 (built the same day, hosted);
  - on the input-and-output way, a call running when the signal comes, or when the input closes, is answered
    before the program ends.
- **A dropped connection:** whether the call's stop signal is raised (the read counter stops rising). This
  settles the open point of section 3. Settled on 2026-12-20 from rmcp's source (section 3); a cancellation the
  client sends is held by the two tests named there.
- **The holder** (built on 2026-12-18, `crates/host/tests/the_holder.rs`):
  - two sessions on one design both read and write, and the store is free once the last has gone;
  - another account on the machine cannot connect. No second account is at hand where the tests run, so the test
    holds what keeps one out: the folder's and the socket's rights, and that a folder other accounts may open is
    refused. The holder's check of who connects is read in its source;
  - the holder ends its idle time after the last session leaves, and not while a session is on it;
  - programs started at once make one holder, and share one design;
  - a shell call on a held design goes through it, served for reading only when the shell was started so, and a
    shell call with no holder running starts none;
  - calls from the shell started at once with no holder each wait their turn and are answered, on a design that is
    there and where the first of them makes it;
  - a relative path a tool is sent names a file in the folder of the program the caller started;
  - a socket removed while a session is on the holder, and then its whole folder, are made again, and a session
    started after each joins the same holder and the same design;
  - what a session says with `working_on`, and its count, are its own (interface 9, section 8);
  - a start and a call through the holder are timed (section 3).
- **The plugin in a folder with no design:** a read makes no store; the first write makes it (built on
  2026-12-18, `crates/host/tests/the_plugin.rs`: `get_node`, `scan_nodes` and `search_design` leave the project
  folder empty, and `add_requirement` makes `./.flo2/graph`). Since build 6, step 3, `get_instructions`, `get_skill`
  and `describe_schema` asked about one tool are refused there too, in the words of section 5, and leave the folder
  empty, as reflow2 0.105.0 answers none of them where there is no design.
- **The shell:**
  - it ends with 0, 1 and 2 as section 3 says;
  - `--import` refuses what `import_graph` refuses, such as an id with a hidden character.
- **The plugin:** both validators pass, and an install gives a working server ([the checks](../checks.md),
  section 2, row 10). Built on 2026-12-18:
  - the two validators run in the check on GitHub, as section 3 says (`.github/workflows/check.yml`);
  - both formats name one server, started as `flo2-core` with no arguments, and nothing else, and the plugin's
    version is the program's (`crates/host/tests/the_plugin.rs`);
  - the program the check builds is installed by `tools/install.sh` into an empty folder, from the program and
    from a release's files whose sum is checked; a sum that differs installs nothing; the installed program,
    started by the plugin's own command line and found on the PATH, lists its tools over its input and output
    (the same test).
- **Started in the plugin's own folder** (built on 2026-12-20, `crates/host/tests/the_plugin.rs`, the test
  `started_in_its_plugin_folder_the_design_is_kept_in_the_clients_first_folder`). The installed program, started
  by `mcp.json`'s command line in a copy of the plugin's files named by `PLUGIN_ROOT`:
  - asks for the client's folders once the session is open, and answers a call the client sent while it waited;
  - keeps the design in the first folder, at `./.flo2/graph`, and writes nothing into the plugin's folder;
  - is joined by a second session started the same way, which reads the first one's write back, and whose own
    write the first reads;
  - offered no folder, lists every tool and refuses a read and a write, in the words of section 5, writing
    nothing; and a shell call there is refused and ends with 1.
  The unit tests of `crates/host/src/roots.rs` hold how a `file:` address is read and which folder is taken.
- **Two sessions through the installed plugin, started as Claude Code starts it** (built on 2026-12-20, the same
  file): with `CLAUDE_PLUGIN_ROOT` naming another folder and the program started in the project's folder, the
  first write makes the design there, a second session reads it back and writes, and the first reads that back;
  nothing is asked of the client and nothing is written into the plugin's folder.
- **The hosted flags and the listener** (built on 2026-12-21, build 7, step 1):
  - each flag's reading and refusals, its default, and the refusal of a flag the way asked for does not read
    (the unit tests of `crates/host/src/command.rs`); the caller rule and its line (`session.rs`); where it
    listens, a port alone refused, and what the operator is told (`door.rs`);
  - over the program itself (`crates/host/tests/over_http.rs`): port 0 is taken and the printed line carries the
    real port, read as the gateway's fixture reads it; loopback is bound when named, 0.0.0.0 only when named, with
    the warning, and a port alone is refused as reflow2 refuses it; a request over HTTP gets step 1's refusal,
    naming its address, and nothing is
    written; a bad value, a folder with no address and an address with no folder are refused before anything
    listens; and a setting from the environment is left alone by the shell, where the same flag on the command
    line is refused.
- **The folder of designs** (built on 2026-12-21, build 7, step 2), with designs made in a folder of the test's own
  as flo2.io makes them, over the program itself (`crates/host/tests/over_http.rs`, which needs the `rocksdb`
  feature for these):
  - two designs in one folder are each served at their own address, a write on one is not seen on the other, and
    the reply to `get_node` over HTTP is the one the shell's `--call` gives on the same design
    (`two_designs_in_one_folder_are_each_served_at_their_own_address_and_a_write_on_one_is_not_seen_on_the_other`);
  - an unknown id, a real design's id from outside the folder, a folder's name and a path that climbs out of the
    folder are no such design, and open nothing
    (`an_unknown_id_a_real_design_outside_the_folder_and_a_climbing_path_are_no_such_design`; with no store, in
    either feature set, `a_request_for_no_design_is_not_found_and_nothing_is_written`);
  - at a limit of one, a second design closes the first when it is not held, and the first session's next call
    opens its design again (`at_the_limit_of_one_a_second_design_closes_the_first_when_it_is_not_held`);
  - **a held design is not closed**: with a limit of one design and a slow call on it, a request for another design
    is answered 503 with a wait of 5 seconds, the slow call's reply arrives, and the request sent again is answered
    (`when_every_open_design_is_held_the_answer_is_503_with_a_wait_and_the_request_succeeds_when_sent_again`);
  - a failed open is answered 503 with a wait of 30 seconds, and not tried again within them
    (`a_failed_open_is_remembered_and_not_tried_again_within_30_seconds`);
  - **closing a design ends no session**: after the idle sweep closes it, the next call on the same session is
    answered and opens the design again (`the_idle_sweep_closes_a_design_and_closing_it_ends_no_session`);
  - the unit tests of `folder.rs` (finding by the identity file, a path refused, what is found and not served, a
    design moved) and of `designs.rs` (one open for requests that come at once, the limit and the busy answer, a
    hold's clones, a failed open remembered, the sweep, a record naming another id), and the path split in
    `door.rs`.
- **The door** (built on 2026-12-21, build 7, step 3), over the program itself (`crates/host/tests/over_http.rs`;
  the four that make a design need the `rocksdb` feature):
  - the probes answer first, as reflow2 answers them, to a host no allowlist names; any other method at their
    address goes through the layers (`the_probes_answer_first_as_reflow2_answers_them_whatever_host_is_named`);
  - at a real design's address, a host not listed is answered 403 and logged, a request with no host 400, a stated
    length over the limit 413 with none of its body sent, an over-size request to no design 413 too, and an id
    outside the rule and one not held 404, and the design is opened only by the request that passes every layer
    (`a_host_not_listed_no_host_an_over_size_request_and_a_bad_id_are_refused_before_any_design_is_opened`);
  - an answer given before the body is read arrives whole with 8 MiB still to come, and says the connection closes,
    for a host not listed, no host, a length stated over the limit, a body that grows past it, a method whose body is
    not read and a probe; a client that asks before it sends is refused and not told to go on; a request read whole
    keeps its connection (`an_answer_given_before_the_body_is_read_arrives_and_says_the_connection_closes`);
  - with one call at once and a slow call running, a request for another design waits 5 seconds, is answered 503
    with a wait of 5 seconds, opens nothing, and is answered when sent again once the slow reply has arrived
    (`past_the_calls_at_once_a_request_waits_5_seconds_then_is_told_to_wait_and_is_answered_when_sent_again`);
  - a session's id at another design's address is answered 404 for a call and for an event stream, a close sent
    there closes nothing and is answered 404 too, and closed at its own address it is gone
    (`a_session_is_known_only_at_the_design_address_it_was_opened_at`);
  - after an import gives a design a new id, its old address answers until the design closes and is then no such
    design, the new address is answered 503 with a wait of 30 seconds while the old one holds the store, and once
    started again the design is served under its new id
    (`after_an_import_gives_a_design_a_new_id_the_old_address_answers_until_the_design_closes`);
  - the unit tests of `door.rs`: the host gate's matching and words, kept from reflow2's own tests; the size,
    stated and counted, and a body that cannot be read; the room, waited for and refused; and the layers in order,
    with the store's count of opens; of `probes.rs`, the answers and their headers; and of `folder.rs`, the id rule.
- **Each call's metadata** (built on 2026-12-21, build 7, step 4), over the program itself
  (`crates/host/tests/over_http.rs`, each with the `rocksdb` feature), and in `session.rs` and `opening.rs`:
  - behind the gateway, the caller is the one the metadata names, its seat and the design's owners are taken, a
    signature naming another, by a tool's approver or an author link, is refused in reflow2's words with nothing
    written, and the opening carries reflow2's line naming the gateway
    (`behind_the_gateway_the_caller_is_the_one_it_names_and_a_signature_naming_another_is_refused`);
  - with no gateway named, a read and a proposal work, and a settle and an approver are refused in reflow2's words,
    and the opening says so (`with_no_gateway_a_call_reads_and_proposes_and_cannot_sign_or_settle`);
  - what one call named, the caller and the seat, is not seen by the next on the same session
    (`what_the_gateway_sent_with_one_call_is_not_seen_by_the_next`);
  - a write held past a call's time of 1 second is stopped, the operator is told, and nothing is written
    (`a_call_past_its_time_is_stopped_and_writes_nothing`);
  - the unit tests of `session.rs`: the facts behind the gateway, with one that names nobody, and with none named,
    and nothing kept from one call to the next; and a member the call did not list refused and never opened, with
    the store's count of opens (`a_member_the_call_did_not_list_is_refused_and_never_opened`), with the finder's
    other tests since 2026-12-22 (build 8, step 1; [interface 8](../interfaces/08-find-a-design-by-its-id.md),
    section 9, names them), and of `door.rs`, the threads there are room for; of `opening.rs`, the
    caller's line in reflow2's words and order; and of `kinds`, a proposal written and nothing signed or settled
    where nothing establishes the caller.
- **The designs a design pins** (built on 2026-12-22, build 8, step 12), in the tests of `exports.rs`: a file at rest is
  read once, and one written in place, or replaced, with the length and the time it had is read again
  (`a_file_is_read_again_when_it_has_changed_and_not_before`); one that has just changed is read on every ask
  (`a_file_that_has_just_changed_is_read_on_every_ask`); the bounds, and what is let go
  (`what_is_kept_is_bounded_and_let_go`; in `local.rs`,
  `the_exports_read_are_kept_with_the_design_and_let_go_when_it_is_closed`); a pipe is not opened and the ask ends
  (`what_is_no_file_or_too_large_is_not_opened_and_the_ask_ends`); a stopped call reads none
  (`a_stopped_call_reads_no_file`); and what the finder finds (`a_call_finds_what_its_design_pins_and_nothing_else`).
  Of a folder: read once at rest, and again when any file in it is written in place, replaced, added or taken away
  (`a_folder_is_read_again_when_any_file_in_it_has_changed_and_not_before`); never read as some of two designs, while one
  is written over the other (`a_folder_being_written_is_never_read_as_some_of_two_designs`,
  `a_folder_changed_while_it_was_read_is_read_again`, `a_folder_that_keeps_changing_is_not_read_and_the_ask_ends`); its
  bounds (`a_folder_over_a_bound_is_not_read_and_the_ask_ends`); and the stop signal
  (`a_stopped_call_reads_no_more_of_a_folder`). What a look and a read cost is measured by hand
  (`what_a_folder_of_ten_thousand_records_costs`).
  Over the program itself, the comparison with reflow2 0.105.0 and that nothing is written
  (`crates/host/tests/reflow2_local_pins.rs`), and hosted that no path is opened (`crates/host/tests/over_http.rs`,
  `hosted_no_path_a_pin_names_is_ever_opened`).
- **A hub's address** (built on 2026-12-22, build 8, step 3), in `crates/host/tests/over_http.rs`,
  `a_call_on_a_hub_is_aimed_and_a_read_runs_on_each_member_the_call_may_read`: the list of tools a client is given
  with a hub's members sent and without; a read of every design with room for two open and three members; a write in
  a member; a member the call did not list refused; and an import into a member, whose identity file names the id it
  took. The comparison with reflow2 0.105.0, through the call path, is `crates/host/tests/reflow2_hub.rs`
  ([interface 8](../interfaces/08-find-a-design-by-its-id.md), section 9).
- **An acknowledgement served for others** (built on 2026-12-21, build 7, step 5): 31 calls reflow2 0.105.0 was
  captured answering over HTTP, behind a stand-in for the trusted gateway and with no gateway named, on two made-up
  designs, each sent with the `_meta` the gateway sends
  (`crates/host/tests/captured/acknowledgements_served_for_others.json`), made again over the program itself, every
  reply and refusal and each acknowledgement as stored, its links and its signature, reflow2's
  (`crates/host/tests/over_http.rs::an_acknowledgement_served_for_others_is_recorded_and_refused_as_reflow2_does`);
  and the decision unit's own test of the three cases
  (`served_for_others_an_acknowledgement_is_signed_by_the_caller_or_by_nobody`).
- **A copy of every design** (built on 2026-12-22, build 8, step 5), over the program itself
  (`crates/host/tests/over_http.rs`, the first three with the `rocksdb` feature):
  - on SIGUSR1 a design that is open and being written to, and one that is not open, are copied; every write made
    meanwhile is answered; each copy opens with the program from the shell, the closed design's with the content
    hash it had, the open one's with the hash of a commit made after the signal and before the last
    (`a_copy_of_every_design_is_taken_on_the_signal_while_one_is_written_to_and_opens_as_it_was`);
  - a stop while an open design, and while a closed one, is being copied: the call running is answered within the
    grace, every store is let go, the program ends with 0, and the set is `.partial` with no result
    (`a_stop_during_a_copy_leaves_no_whole_set_and_the_call_running_is_answered`);
  - three signals during a copy make one more set, after it
    (`a_second_signal_during_a_copy_makes_one_more_set_after_it`);
  - with no folder for the copies the signal is logged, twice, and the program answers
    (`with_nowhere_to_put_a_copy_the_signal_is_logged_and_the_program_goes_on`);
  - a folder for the copies inside the folder of designs is refused before anything listens, from the flag and from
    the setting, and nothing is made (`a_folder_for_the_copies_inside_the_folder_of_designs_is_refused_at_start`);
  - the unit tests of `backup.rs`: the layout, the fields of the result and the identity files; designs that cannot
    be copied named, with the rest copied; no room on the disk; a design whose file names another id than it holds;
    a program serving for reading only; a folder of designs that cannot be read; the refused folders, links and
    climbing paths among them; the stamp; and of `designs.rs`: an open that waits for a copy, the limit with a copy
    counted, and a copy that is not a use.
- **A copy answers as the design did** (built on 2026-12-23, build 8, step 9; `crates/host/tests/the_key_reads.rs`,
  with the script of section 3): a made-up design with a record of every type and a link of every type is served
  behind the gateway and written to, one commit at a time, and asked the key reads after each write. It is copied on
  SIGUSR1 while that goes on, the program is stopped, and the copy is restored into a new folder and served: it gives
  the answers the design gave at the commit the copy holds, and the design itself, started again, those it gave last
  (`a_copy_made_while_writes_go_on_answers_as_the_design_did_and_so_does_the_design_started_again`). On a person's own
  machine: `a_store_served_by_a_second_start_answers_as_it_did` and
  `a_design_exported_and_imported_answers_as_it_did_but_for_what_the_file_does_not_hold`. A record, a link, a time or
  a sentence lost on the way is said, and nothing the design holds is printed
  (`what_is_lost_on_the_way_is_said_and_what_a_design_says_is_not`).
- **100 callers at once,** across designs, within the limits; the run sets R5's numbers.

**`host` is tested alone** (since 2026-12-27): `crates/host/src/alone/`, in the source since a program offers nothing to a
test outside it. The stand-in is a store that is a folder with one file in it, a design that is what the file holds, and
a call path with six tools. It counts and names what it is asked, fails an ask when a test tells it to, and refuses to
open a store twice. On it run the designs held at once, a person's own design, a design's pins read from their exports,
the finder of a hosted call, the door with whole sessions through it, a session over a pipe, the holder with a call and a
session joined to it, the copy of every design, and the shell. Each ask that opens, closes, copies or puts together is
made to fail, and the test says what the caller is told and that no store is left open. The tests on the real modules
stay as they are. Seven functions act on the process itself, its signals, its input and output and its environment;
`crates/host/tests/tested_alone.rs` lists them, and the tests that start the program hold them.

Tried on faults put in on purpose, one at a time (2026-12-27), these tests noticed each that changes what the program
does: a refused store left open, the wrong design closed for room, a store opened for writing that may not be, the identity
file not followed, a call not stopped at its time, a hub's list not given, and a design not let go by the holder.

## 9. Changes this asks of interface documents

All six were made on 2026-12-05, on the owner's word.

1. **[Interface 7](../interfaces/07-a-tool.md), section 3, "put a design together":** for a store that `host` has
   just made, it is also given the new design's id and name, which `graph` writes in the first commit (R2). A
   dated note goes in [detailed design 3](03-graph.md), section 3 (opening, step 2), saying where they come from.
2. **[Interface 12](../interfaces/12-what-the-gateway-sends.md):**
   - section 5 gains the layer "room for another call" (R5), and says the size is checked before any design is
     opened;
   - section 6's last column gets the starting numbers (R5);
   - section 8 gains three rows: a design's close ends no session; a design is held until its replies are handed
     back; a profile asked for in the address gets the one listing;
   - section 9 gets a decided block;
   - section 10 gets the checks of a held design not closed, and of making a design on a named place.
3. **[Interface 1](../interfaces/01-storage.md), section 7:** "how long a view may be held" is answered: no longer
   than its call, and, hosted, 300 seconds to start (R5).
4. **[Interface 9](../interfaces/09-a-session.md), section 2:**
   - "the way of running" names the holder: on a person's own machine, directly or through the holder, with the
     same facts (R7);
   - the stop signal's row gives the call's time (R5).
5. **[The module list](../modules.md):**
   - `host`'s "ways to start" becomes the three ways, plus the holder (R7);
   - plugin packaging's entry says what the files name, and that the program is installed beside them (R9).
6. **[The code-placement document](../where-reflow2s-code-goes.md):** the rows of `shared.rs` and `proxy.rs`, now
   "flo2-core proposes no such way of starting", become the holder, in `host` (R7). This applies only if R7 is
   taken as recommended.
7. **[Interface 7](../interfaces/07-a-tool.md), section 3, "put a design together"** (made on 2026-12-07, on the
   owner's word): `host` also hands the place it opened the store at, so the text index is kept beside the store
   ([detailed design 5](05-search.md), choice T2) and an open does not build it again from every record. A store
   opened for reading only keeps its index in memory.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation: the nine choices of section 4 (R1 to R9)
and the six changes of section 9. R3 was corrected afterwards, on the owner's word of 2026-12-05 ("go with your recommendation for all 3"):
rmcp is taken at its latest release, not at reflow2's 3.12.0 (section 3). What is still open is a measurement, not a choice: whether rmcp raises a
call's stop signal when its connection drops (section 3). The run of 100 callers at once on flo2.io's box on 2026-12-24
bore out the starting numbers of R5.
