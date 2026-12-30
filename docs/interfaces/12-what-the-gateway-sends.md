# Interface 12: what the gateway sends

**Status: proposed on 2026-12-02. On that day the owner agreed the points listed as decided in section 9; the rest
is not agreed yet.** It is one of the three outward interface documents that section 4 of the
[module list](../modules.md) calls for. It says what flo2.io's gateway sends flo2-core with a call, what flo2-core
takes on trust from it, and what it answers.

**Built:** `host` holds code, since build 1 of 8.

Build 7 built all that the gateway sends. Hosted, `host` takes reflow2's hosted flags, listens over HTTP on the
address the operator names, bound as reflow2 binds it (build 7, step 1), and serves each design of the folder at its
own address, found by its identity file, opened once, held until each reply it is giving has been handed back, and
closed when unused or when room is needed, answering "no such design" with 404 and "try again" with 503 and a wait,
in reflow2's words (build 7, step 2); and passes each request through the layers of section 5 in reflow2's order,
with its status codes and words, the size before any design is opened, at most the set number of calls at once, and
each session known only at the design address it was opened at (build 7, step 3); and reads each call's metadata as
sections 3 and 4 say, the caller, the seat and the owners taken only behind the trusted gateway, nothing signed or
settled with none named, nothing kept between calls, each call's finder narrowed to the designs listed, and a call's
time with its stop (build 7, step 4); the acting agent taken for every write, a write naming none answered, shown
over HTTP (build 7, step 7); and makes a design, and a copy of one, as the gateway has them made (build 7, step 9;
[detailed design 13](../detailed-design/13-host.md), the "As built" parts of section 3, and its section 8); all of
it shown through an unchanged copy of the gateway itself (build 7, step 10; section 10).

It is built on the requirement that flo2-core runs hosted behind flo2.io, on
[reflow2 as found](../reflow2-as-found.md), section 3, on a reading of reflow2 0.105.0's source for this document,
and on interfaces [8 (find a design by its id)](08-find-a-design-by-its-id.md), [9 (a session)](09-a-session.md)
and [10 (the tools as a client sees them)](10-the-tools-as-a-client-sees-them.md).

## 1. The sides

| Side | Who | What it does at this boundary |
|---|---|---|
| Provides | flo2-core's `host`, started to serve many designs over HTTP | answers calls on the designs under one folder |
| Uses | flo2.io's gateway | signs people in, decides which designs each may reach, and makes each call for them |

A person's client never reaches flo2-core directly when hosted. It reaches the gateway.

```mermaid
sequenceDiagram
  participant P as a person's client
  participant G as flo2.io's gateway
  participant H as flo2-core: host
  participant C as flo2-core: callpath
  P->>G: a tool call, signed in
  G->>G: who is this, and which designs may they reach
  G->>H: the call, at the design's address, with the caller named beside it
  H->>H: checks the address, the size, and that the design can be opened
  H->>C: the call and its session (interface 9)
  C-->>H: a reply
  H-->>G: the reply
  G-->>P: the reply, with what the gateway adds
```

## 2. Where a call is sent

Each design has its own address: a path that holds the design's id as one segment. The id is only ever an id. A
path to a file, or a segment that tries to climb out of the folder, is answered as "no such design", so the
address is not a second way to reach a file.

| Path | Answer |
|---|---|
| a design's address | the protocol, for that design |
| the two probe paths | whether the program is alive, and whether it is ready to serve |
| anything else | not found |

## 3. What the gateway sends beside a call

These travel in the call's own metadata, as the protocol provides, and **not** in HTTP headers. Each is read from
the call it came with and is never remembered for the next.

| Sent | What it is | What flo2-core does with it |
|---|---|---|
| Who the call writes for | a contributor's id | the session's "who the call writes for", established as "the gateway said so" (interface 9) |
| The acting agent | the id of a contributor that is an automated agent | taken for every write the call makes and recorded beside the person; it grants nothing (interface 4). A call that names none is never refused for it, and a reply that shows its writer says "unknown agent" (interface 10, section 11) |
| The designs the caller may read | a list of design ids, on every call | narrows the finder (interface 8). A call without it reaches no other design |
| The hub's members the caller may read | a list of design ids, on a call to a hub | the members the hub's view covers (interface 8). A call without it is served on the one design alone. Sent when the tools are listed too, it is what makes the list a hub's (interface 10, rule 3; both since 2026-12-22, build 8, step 3) |
| The design's owners | a list of contributors' ids | used only to decide whether to offer a hint about settling; nothing is written from it and it grants nothing |
| The seat | a short handle for the caller, at most 128 printing characters | the key under which flo2-core remembers, for this design and this caller, which hints it has offered, so that one is not repeated within a batch (interface 7, section 8). It is kept in memory and written to no file. A seat that is not well formed is treated as not sent, and a caller with no seat is offered each hint each time |

What flo2-core sends back that the gateway reads: the settling declaration on each settling tool in the tool list,
and the names of the hints attached to a reply (interface 10).

What the gateway adds on its own, which flo2-core neither sends nor sees: a block about the signed-in person on
replies, and the signature on a settling call, which it fills in as the caller from the settling declaration.

## 4. What is taken on trust

flo2-core is told, when it is started, the name of the one gateway in front of it. From then on:

1. **The gateway's word is the only word on who is calling.** A statement a session made about itself is not
   used.
2. **flo2-core cannot check two things, and says so.** It cannot check that the gateway replaced a "who the call
   writes for" that a client sent, and it cannot check that nothing but the gateway reaches its port. Both are
   properties of how flo2.io is set up, and naming the gateway at start is the operator's statement that they
   hold.
3. **Started hosted with no gateway named, nobody can sign.** Reads and proposals work; no call can settle intent,
   and the refusal says what was not set.
4. **Every signature a call writes is the caller's own.** One naming anyone else is refused, and nothing is
   written (interface 4).

## 5. What a request passes, in order

| # | Layer | Refuses with |
|---|---|---|
| 1 | The probes are answered first, whatever else is wrong | none |
| 2 | The host name the request was sent to must be one the operator listed | 403, naming the host and the hosts allowed; 400 when the request names no host, or one that is not a host name |
| 3 | The request must not be over the size allowed (4 MiB unless set; in reflow2 it may be set from 64 KiB to 512 MiB). Checked before any design is opened ([detailed design 13](../detailed-design/13-host.md)) | 413, with the limit |
| 4 | The address must name a design in the folder. An id outside 1 to 128 letters, digits, `-` or `_`, the rule flo2.io's gateway keeps, is not looked up | 404 |
| 5 | There must be room for another call (added 2026-12-05, [detailed design 13](../detailed-design/13-host.md), choice R5) | after up to 5 seconds' wait for room, 503 with a wait of 5 seconds |
| 6 | The design must be open, or able to be opened now | 503, with how many seconds to wait (5 in reflow2) |
| 7 | The call goes to `callpath`, with its session | a reply or a refusal (interface 10) |

An answer given before the request's body was read (layers 1 to 3, and any answer to a body on a method that has none
read) says `Connection: close`: send nothing more on that connection. The rest of the body is taken and dropped, so
the answer arrives also at a client that sends its whole request before it reads (added 2026-12-30).

A request that is being answered when the program is told to stop is finished before it stops. reflow2 has one
more layer, between 2 and 3, when it checks signed tokens itself (section 9).

## 6. Limits the gateway can meet

| Limit | In reflow2 0.105.0 | Here |
|---|---|---|
| Designs open at once | 8 unless set; flo2.io sets 64 | set when the requirement to serve 100 people at once is measured (section 5 of the module list). Read from flo2.io's logs on 2026-12-03: twelve times in under six days the engine closed 22 to 31 unused designs in the same second, so far more than 8 are open together in real use ([the checks](../checks.md), section 12). 64 to start (decided on 2026-12-05, [detailed design 13](../detailed-design/13-host.md), choice R5), set again by the run |
| An unused design is closed after | 15 minutes | the same question. From the same reading, about 105 unused designs are closed a day. 15 minutes to start (decided on 2026-12-05, choice R5), set again by the run |
| Calls in flight | no limit | 128 at once to start; a request past that waits up to 5 seconds for room, then is answered 503 with a wait of 5 seconds (decided on 2026-12-05, choice R5); set again by the run |
| A call's time | no general limit; a few reports stop themselves | every call has a stop signal (interface 9). Hosted, 300 seconds to start, the longest flo2.io's gateway waits for any call (its export when it copies a design); none on a person's own machine (decided on 2026-12-05, choice R5); set again by the run |
| An answer already sent is kept, for a client that lost it, for | 60 seconds | the same unless set; `--replies-kept` sets another time, or none (added 2026-12-23, [detailed design 13](../detailed-design/13-host.md), section 3) |
| The size of a request | 4 MiB | the same. Four real designs' export files are over it; the owner decided on 2026-12-02 that such a design is imported from the shell by a path, so the limit is not raised (interface 11, section 8) |

## 7. Rules that hold

1. **One program serves every design in one folder, and never reaches outside it.**
2. **A call reaches one design, the one its address names.** Reaching another is done only through the finder,
   for the designs the gateway listed on that call (interface 8).
3. **Nothing the gateway sends is kept after the call.** The next call must say it again. So a person's rights
   can change between two calls and the second call already has the new ones. One thing is remembered, by the
   owner's decision of 2026-12-03: the seat, only as the key under which the hints already offered are kept
   (section 3). It grants nothing.
4. **"Try again" is told apart from "no such design".** A design that cannot be opened now is 503 with a wait,
   never 404, so a gateway does not tell a person their design is gone when it is only busy.
5. **What flo2-core refuses for the gateway's sake, it refuses in words a person can act on**, because the
   gateway passes the refusal on.
6. **Hosted, no tool opens a file by a path or reaches out to another server** (interface 9).

## 8. Different from reflow2 0.105.0

| In reflow2 | Here | Why |
|---|---|---|
| Each open design has its own protocol service and its own table of sessions | one protocol service and one table of sessions for every design; a session belongs to the design address it was opened at, and its id sent to another address is answered 404, as reflow2 answers it (settled on 2026-12-21, built in build 7, step 3) | reflow2 as found, section 3; interface 9 |
| The engine can also check a signed token itself, with the operator's mapping from token to contributor | trusted gateway only, to start (section 9) | fewer ways to start (reflow2 as found, section 3: 57 flags) |
| A request to an unknown path is answered with the list of every design in the folder | "not found", with no list (section 9) | the list names designs to whoever asked |
| A hub's member is reached by making a fresh session on the member's own service | `hub` is handed an open design by the finder (interface 8) | interface 8 |
| Closing a design ends every session on it, and the gateway makes a new one | closing a design ends no session; the next call on it reopens the design | a session belongs to its address, which outlives the design's close (row 1); [detailed design 13](../detailed-design/13-host.md), choice R3 |
| A design counts as in use until its answer's first bytes leave, so one whose call is still running can be closed to make room | a design is held until each call's reply has been handed back | detailed design 13, choice R4 |
| A profile asked for in the address gives a shorter listing | the one listing, whatever is asked | the shorter listing was not carried (decided on 2026-12-02) |

## 9. Decided by the owner, and not decided

flo2.io's gateway is a separate product, and it has to agree with each of these.

Decided on 2026-12-02:

- **The names the metadata travels under, and the shape of the address.** reflow2's names begin with its own name,
  and its addresses have a fixed shape. flo2-core keeps both exactly, to start. flo2.io's gateway can then be
  pointed at reflow2 or at flo2-core for a given design without a change to the gateway, which is what makes a
  side-by-side trial possible. New names can be added beside the old ones later, and the old ones retired only
  after a release that says so.
- **flo2-core does not check signed tokens itself.** flo2.io signs people in; a second way in is a second thing to
  keep safe. Decided to start with, and on 2026-12-22 as the rule: flo2-core is a component, and does only what needs
  an understanding of the design. Signing in, encryption, and who may reach the server or open a design are for a
  trusted component in front of it, flo2.io's gateway or another.
- **An unknown path answers "not found"**, and how an address is formed, with no list of designs.
- **Which protocol versions are answered** (also interface 9). The versions reflow2 0.105.0 answers, which already
  include one in which each call stands alone.

Decided on 2026-12-03:

- **flo2-core asks for no proof of identity and no encryption of its own at this interface.** It believes the
  gateway named at start. With that, a requirement was added: hosted, nothing but the gateway can reach
  flo2-core's port. That is a property of the host's setup and is checked there (section 4, point 2). It matches
  flo2.io today, where the engine listens on the machine's own loopback address only. Mutual TLS between the
  gateway and flo2-core was the other way, and was not taken.

Decided on 2026-12-04:

- **Hosted, `host` listens only on the machine's own loopback address unless the operator names another.**
  This is what answers the requirement above: with nothing set, no other machine can reach the port. An
  operator who names another address has taken on keeping everything but the gateway away from it, and the
  inspection of the host's setup ([the checks](../checks.md), section 2, row 14) is what shows whether they
  have.

Decided on 2026-12-05, with [detailed design 13](../detailed-design/13-host.md):

- **The layout of the folder and the identity file beside each store are kept** (choice R1), so flo2.io's making,
  copying, finding and trashing of designs work unchanged.
- **The layer "room for another call"** (section 5) and **the starting limits** of section 6 (choice R5).
- **A design is held until each call's reply has been handed back** (choice R4), and **closing a design ends no
  session** (choice R3).
- **The size is checked before any design is opened** (section 5).

Not decided:

- **Whether the gateway goes on speaking to one engine per design or one for all.** That is flo2.io's choice; this
  interface is the same either way.

Read from reflow2 0.105.0's source on 2026-12-02, after this document was first written:

- **An unlisted host name is answered 403**, in plain text that names the host asked for, the hosts allowed, and
  the setting that would admit it. A request that names no host, or one that is not a host name, is answered 400.
  This document first said 400 for both; section 5 now says what the source says.
- **A session is keyed by an id the protocol library issues** when a connection opens, which the client sends back
  with each request. A request that is not an opening one and carries no id is answered 400, and one whose id is
  not known 404. reflow2 keeps one table of ids for each open design, so an id issued at one design's address is
  not known at another's. Here one table serves every design, and a session is known only at the address it was
  opened at, so the answer is the same (section 8).
- **Five protocol versions are answered**, from 2024-11-05 to 2026-07-28. The last is the one in which each call
  stands alone and no id is issued. The list is the protocol library's own, at the version reflow2 pins.

## 10. What a check of this interface would show

For step 4.

- flo2.io's gateway, unchanged, pointed at flo2-core: a signed-in person lists the tools, reads, writes and
  settles, and each write is credited to them. Built over HTTP on 2026-12-21 (build 7, step 4), with the metadata
  the gateway sends: `crates/host/tests/over_http.rs`,
  `behind_the_gateway_the_caller_is_the_one_it_names_and_a_signature_naming_another_is_refused`, where the caller
  is the one the metadata names, its seat and the design's owners are taken, a signature naming another is refused
  in reflow2's words with nothing written, and the opening carries reflow2's line naming the gateway, as flo2.io's
  upgrade check reads it. The acting agent the metadata names is taken for every write: the writer's credit, an
  approval, a link drawn and an answer each carry it beside the person; the same writes naming no agent are answered,
  and a reply that shows their writer says "unknown agent". Built on 2026-12-21 (build 7, step 7):
  `behind_the_gateway_the_agent_it_names_is_taken_for_every_write_and_a_write_naming_none_is_not_refused`, in the
  same file.
  **The gateway itself, unchanged, was pointed at flo2-core on 2026-12-22** (build 7, step 10):
  a trial run by hand, kept with the gateway in flo2's private repository, runs a copy of it at flo2's commit 286440f
  on made-up designs, and asks at its own public door. A signed-in person listed the tools, wrote, read back, and had a
  decision and a requirement accepted; each was credited to her as its writer and its approver, with the agent the
  gateway names beside her. The gateway read the settling declaration of each tool and sent both settling calls
  signed as her, where the chat had named no approver. The same call sent straight to flo2-core, with nobody named
  or naming her as its approver, was refused and wrote nothing, and so was one through the gateway signed as
  somebody else.
- A person who may not read a design is refused by the gateway, at both of its doors, and flo2-core is never asked
  for that design (added 2026-12-22). Shown the same day by the same trial: no request for it reached
  flo2-core and no file of its store changed, and both did once a person who may read it asked.
- A call for a member the gateway did not list as readable is refused, and that member is never opened. Built on
  2026-12-21 (build 7, step 4), with the store's count of opens: `crates/host/src/session.rs`,
  `a_member_the_call_did_not_list_is_refused_and_never_opened`. Since 2026-12-22 (build 8, step 1) a hub's tools are
  handed the same finder, and since step 2 two of them read a pinned design through it: one the call lists is read,
  and one it does not is not (`crates/host/tests/over_http.rs`). Since step 3 a call aimed at such a member is
  refused in the same words, and a read of every design names it and does not ask it (the same file,
  `a_call_on_a_hub_is_aimed_and_a_read_runs_on_each_member_the_call_may_read`).
- Nothing of a design the caller may not read comes back from any tool, a hub's reads included: no record, no count,
  no hint, and not whether it is there (added 2026-12-23). Built the same day (build 8, step 8):
  `crates/host/tests/a_marked_record.rs`, where every tool the list names is called with arguments made from what the
  list says it takes, so a tool added later is called too, and each answer is held to the one given where no such
  design is served.
- With no gateway named at start, a settling call is refused and a read is answered. Built on 2026-12-21 (build 7,
  step 4): `crates/host/tests/over_http.rs`, `with_no_gateway_a_call_reads_and_proposes_and_cannot_sign_or_settle`.
- Nothing the gateway sends with one call is seen by the next (section 3; added 2026-12-21). Built the same day:
  `crates/host/tests/over_http.rs`, `what_the_gateway_sent_with_one_call_is_not_seen_by_the_next`, and
  `crates/host/src/session.rs`, `what_one_call_named_is_not_seen_by_the_next`.
- A call past its time is stopped, and a write not committed writes nothing (detailed design 13, choice R5; added
  2026-12-21). Built the same day, with a time of 1 second and the debug seam `FLO2_CORE_TEST_CALL_DELAY`:
  `crates/host/tests/over_http.rs`, `a_call_past_its_time_is_stopped_and_writes_nothing`.
- A request over the size limit is answered 413 and reaches no design. Built on 2026-12-21 (build 7, step 3):
  `crates/host/tests/over_http.rs`,
  `a_host_not_listed_no_host_an_over_size_request_and_a_bad_id_are_refused_before_any_design_is_opened`, where the
  design at the address is opened only by the request that passes every layer, and, with the store's count of
  opens, `crates/host/src/door.rs`,
  `each_layer_answers_in_order_and_nothing_is_opened_before_the_address_and_the_room`.
- With every open design busy, a call for another is answered 503 with a wait, and succeeds when tried again.
  Built on 2026-12-21 (build 7, step 2), in the test named under the point on a slow call, below.
- The same call sent twice with different readable lists is answered each time by the list it carried. Built for
  the finder on 2026-12-21 (build 7, step 4): in `a_member_the_call_did_not_list_is_refused_and_never_opened`, a
  design is reached by a call that listed it and refused to one that did not, or sent no list.
- 100 callers at once, across designs, are served within the limits set for the requirement (measured, section 5
  of the module list).
- The host's setup is inspected: flo2-core's port cannot be reached from another machine (the requirement added
  on 2026-12-03). flo2-core cannot check this itself. The trial of the gateway makes the inspection of the machine it
  runs on (2026-12-22): `ss -ltn` lists the port once, at 127.0.0.1, and a connection to the machine's own other
  address is refused, where a listener bound there is accepted. From a second machine it was refused the same day,
  where a listener on every address at the same port was accepted. The host flo2.io runs on is inspected when it is
  moved.
- With a limit of one open design and a slow call on it, a request for another design is answered 503, and the
  slow call's reply arrives (added 2026-12-05, detailed design 13, choice R4). Built on 2026-12-21 (build 7, step
  2): `crates/host/tests/over_http.rs`,
  `when_every_open_design_is_held_the_answer_is_503_with_a_wait_and_the_request_succeeds_when_sent_again`, where the
  request sent again once the reply has been handed back is answered.
- The program, started on a new folder's named place and sent one opening with its input then closed, ends with
  0 and leaves a store and an identity file whose id fits the gateway's rule, as flo2.io makes a design (added
  2026-12-05, choice R2). Built on 2026-12-22 (build 7, step 9), in `crates/host/tests/over_http.rs`, where a design
  made so while the program serves the folder is served at its address with no restart, and one whose folder is
  removed is no such design
  (`a_design_made_while_the_program_runs_is_served_with_no_restart_and_one_removed_is_no_such_design`).
  Made by the gateway itself, with flo2-core as its engine's program, on the same day, in that trial: it
  was served at once, and to its owner alone.
- A copy of a design, made as flo2.io makes one, is a design of its own, with its own id, the original's records and
  links, and one entry more that says where it came from, credited to the person who copied it; the original is
  unchanged (added 2026-12-22). Built the same day:
  `a_copy_made_as_flo2_io_makes_one_is_a_design_of_its_own_with_the_same_records`. For a person the original does
  not hold the gateway calls `add_contributor`, which is not one of the tools kept here, and it does the same before a
  first write in any design that does not hold the person or the agent, a new one above all: that write is then refused
  by the gateway, and nothing is changed. The owner decided on 2026-12-22 that the gateway will record them with
  `create_node`, which both engines serve; until it does, they are recorded in the design beforehand, as they were
  when the gateway itself made such a copy in that trial.
- A request to a host name the operator did not list is answered 403, and one naming no host 400; an unknown path
  is answered "not found" with no list of designs; an address segment that climbs out of the folder, and an id
  outside the gateway's rule, are answered as "no such design"; none opens a design. Built on 2026-12-21 (build 7,
  steps 2 and 3): in the two tests named under the point on the size limit, above, and
  `a_request_for_no_design_is_not_found_and_nothing_is_written` and
  `an_unknown_id_a_real_design_outside_the_folder_and_a_climbing_path_are_no_such_design`.
- The probes are answered first, as reflow2 answers them, whatever host is named (added 2026-12-21). Built the same
  day: `the_probes_answer_first_as_reflow2_answers_them_whatever_host_is_named`.
- Past the set number of calls at once, a request waits up to 5 seconds for room, is answered 503 with a wait of 5
  seconds, opens nothing, and is answered when sent again (added 2026-12-05, detailed design 13, choice R5). Built
  on 2026-12-21:
  `past_the_calls_at_once_a_request_waits_5_seconds_then_is_told_to_wait_and_is_answered_when_sent_again`.
- A session's id sent to another design's address is answered 404, and a close sent there closes nothing, and is
  answered 404 too since 2026-12-22 (added 2026-12-21, when it was settled that a session belongs to the design
  address it was opened at). Built the same day:
  `a_session_is_known_only_at_the_design_address_it_was_opened_at`.
- After an import gives a design a new id, its old address answers until the design closes, as in reflow2 0.105.0,
  and the design is then found under its new id (added 2026-12-21). Built the same day:
  `after_an_import_gives_a_design_a_new_id_the_old_address_answers_until_the_design_closes`.
