# Interface 8: find a design by its id

**Status: proposed on 2026-12-02. On that day the owner agreed the points listed as decided in section 8; the rest
is not agreed yet.** It is one of the interface documents that section 4 of the [module list](../modules.md) calls
for. It says what `host` offers `hub` so that a call can reach another design of the same hub, and how a call is
sent to one member or to all of them.

**Built:** `hub` holds code, since build 4 of 8. More of this document comes in build 8 of 8: where a call on
a hub is aimed with the replies put together, and a change's spread into other members. So far `hub` holds its four
tools (section 5), the finder's shape, and what a search says of the pinned designs it did not look in.

Built on 2026-12-22 (build 8, step 1): the finder (sections 2 and 3). Its shape is `hub`'s, `host` supplies one for
each call, `callpath` carries it with the call's facts, and the tools of `hub` are handed it.

Built on 2026-12-22 (build 8, step 2): `external_dependency` and `upstream_status`, which ask the finder for the
design a pin names (section 5), and rule 9 for a search of one design.

It is built on [reflow2 as found](../reflow2-as-found.md), section 3, on a reading of reflow2 0.105.0's source for
this document, and on interfaces [3 (read view and write batch)](03-read-view-and-write-batch.md),
[7 (a tool)](07-a-tool.md) and [9 (a session)](09-a-session.md).

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `host` | holds the open designs, and makes a finder for each call |
| Uses | `hub` | says where a call is aimed, asks the finder for the designs, and puts the replies together |
| Carries | `callpath` | takes the finder from the session, hands it to `hub`, and runs the tool on each design `hub` names |

`hub` may not use `tools` or `callpath`, so it cannot run a tool. It says **where**; `callpath` runs the tool
**there**, through the same stages as any call (interface 7).

`tools` may use `hub`, for one thing: the handlers of the four tools of section 5 are in `tools`, as every
handler is, and they call `hub` for the part of the work that is about another design. Added on 2026-12-03, so
that this allowed use is written down.

`hub` may use `exchange` and `kinds`, each for one thing (decided on 2026-12-04; section 8). It asks `exchange`
for the content fingerprint of a design's export, to tell whether a pinned design has moved
([interface 11](11-the-import-and-export-file.md), section 1). It makes its own records through the kind's
constructor ([interface 13](13-what-a-kind-offers.md), section 2).

**Where the shape is declared.** `host` may use `hub`, and `hub` may not use `host` (the module list). So the
finder's shape, the three asks of section 3, is declared in `hub`, and `host` supplies what stands behind it.
The owner agreed this on 2026-12-02: it keeps every use between modules one-way, with no new module.

```mermaid
sequenceDiagram
  participant H as host
  participant C as callpath
  participant U as hub
  participant T as a tool's handler
  H->>C: a call, its session, and a finder for this call
  C->>U: where is this call aimed (the tool's entry, the arguments, the finder)
  U->>H: find this design (through the finder)
  H-->>U: an open design, or "not here"
  U-->>C: the designs to run on, and the arguments for each
  loop each design named
    C->>T: the stages of interface 7, on that design
    T-->>C: a reply
  end
  C->>U: put these replies together
  U-->>C: one reply, with each id marked with its design
  C-->>H: the reply
```

## 2. The finder

A finder is made by `host` for one call and is good for that call only. It is **already narrowed to the designs
this caller may read on this call**. `hub` cannot ask it for anything else, so the check that a caller may read a
member cannot be left out by a mistake in `hub`.

It is handed on narrowed once more. The finder `callpath` holds gives an open design, which the stages run on. The
one a tool of `hub` is handed gives a read view of the design found, with the call's stop signal around it
([interface 9](09-a-session.md), rule 7), so no handler can write in another design (rule 4), and a call that is
stopped stops reading there too. Built on 2026-12-22 (build 8, step 1). So that one shape serves both, what a
found design is, is the finder's own type: `hub` may not name what `tools` puts together.

Hosted, the narrowing comes from what the gateway sends with the call
([interface 12](12-what-the-gateway-sends.md)): the members of this hub, and the designs the caller may read. A
hub does not store its member list. On a person's own machine there is one design and no gateway, and the finder
is empty, to start (section 8): it has no members, finds nothing, and knows only which design the call came to.

## 3. What crosses

### Asked of the finder by `hub`

| Ask | Given | Answer |
|---|---|---|
| The members | nothing | the ids of this hub's members the caller may read, in the order the host named them, each once, the hub itself left out; and the ids of members the caller may not read. Or that the design is no hub: the call named no member list. A hub whose list is empty is a hub still |
| Find a design | its id; and when the call's clock ends, for a call that has one (rule 5) | an open design (interface 3), which stays open while it is held; "not here"; "cannot be opened now"; or "not in time". Each refusal carries its words |
| Is this the design the call came to | an id | yes or no |

The asker waits for the answer. `host` opens a design on tasks of its own, and a call runs on a thread it may block,
so the waiting is `host`'s, behind a plain function. It ends when the design is open, when the call's clock ends
("not in time"), or when the call is stopped ("cannot be opened now"). An open given up this way still runs to its
end, so the next ask finds the design open. A call whose clock has ended, or that was stopped, opens nothing. Built
on 2026-12-22 (build 8, step 1), where the clock was added to the ask: reflow2 counts a member's open in the time
of a call across members, and without it one slow open would run past the clock of rule 5.

### Asked of `hub` by `callpath`

| Ask | Given | Answer |
|---|---|---|
| Where is this call aimed | the tool's entry (reads or writes; runs on any member or on the hub only); the arguments; the finder | one of the aims below |
| Put these replies together | the aim; each design's reply, or why it has none | one reply |

| Aim | When | What `callpath` then does |
|---|---|---|
| This design | the design is no hub; or the tool runs on the hub only; or the tool writes and names no member | runs the tool once, here |
| One member | the call names it, by a `member` argument or by an id that starts with the member's id and a colon | runs the tool once on that member, with the mark taken off the arguments |
| Every readable member | a tool that reads, on a hub, naming no member | runs the tool on the hub, then on each member in turn |
| Refused | the arguments name two designs; a member is named and the caller cannot read it or it is not a member; a member is named where there is no hub | answers the refusal; nothing runs |

### What `hub` puts in the reply

| Aim | The reply |
|---|---|
| One member | the member's reply, with each id it holds marked with the member's id, and a note saying which design answered |
| Every readable member | the replies listed by design; for `search_design`, one list of hits in order of score. Designs that were not reached are named, with why |

## 4. Rules that hold

1. **`hub` reaches another design only through the finder.** It opens no store, reads no folder, and makes no
   network call.
2. **The finder never gives out a design the caller may not read**, and gives the same answer, "not here", for a
   design that does not exist and one the caller may not read. A design the gateway listed as readable, and not
   served, is "not here" too, and its words say so, as reflow2's do: that tells the caller nothing they may not
   know.
3. **A call on a member runs as the same caller.** `callpath` runs the member's stages with the same session
   facts, so the member's own checks (is the writer a contributor there) are the ones that
   decide. The owners the host named for the hub are not carried to a member.
4. **A write lands in one design.** A write that names no member lands in the hub's own design. A write whose
   arguments name two designs is refused, and nothing runs. A relation across designs is a record in one of them
   that names the other.
5. **A call to every member has one clock.** The time allowed (25 seconds in reflow2) is counted from when the
   call arrived. Members not reached in time are named as not reached; the reply is still given.
6. **Each member is read on its own view.** A reply across members is not as of one moment: each part is as of
   that member's last commit when it was read.
7. **A found design is held only for the call.** `host` does not close a design that is held. When all the
   designs a host may have open are busy, the finder answers "cannot be opened now", and that member is named as
   not reached.
8. **Some tools never leave the hub's own design**: the ones about the server itself (`get_instructions`,
   `get_skill`, `find_tools`, `describe_schema`), import and export, releases, claims and seats, and
   `send_to_design` and `receive_from_design`. Each tool's entry says so (interface 7).
9. **A search says what it did not search.** A design that is pinned and not a readable member is named in the
   reply, with where it could be read and why it was not. Built on 2026-12-22 (build 8, step 2) for a search of one
   design, which names every design it pins (`not_searched`), whether or not the pinned designs were asked for. A
   pin that names no design's id is a library, and is not named.

## 5. The four tools of `hub`

| Tool | Reads or writes | What it needs from another design |
|---|---|---|
| `external_dependency` | writes | the pinned design's content, for the fingerprint it records, when the finder gives it. It records, in this design, which other design is used, at which version, and where it can be read; a design not given is recorded all the same, and the reply says no fingerprint was taken and why |
| `upstream_status` | reads | each pinned design's current content, to say whether it has moved since it was pinned (at most 16 in reflow2). It is read through the finder when the pinned design is one the finder gives (section 8), and is said not to have been looked at when it is not |
| `send_to_design` | writes | nothing live. It records in the sending design where a requirement or decision went |
| `receive_from_design` | writes | nothing live. It makes a proposed requirement that names the design and the record it came from |

**How the first two ask, as built on 2026-12-22 (build 8, step 2).** A pinned design is asked for by the id its pin
names (`graph_id`), whatever place the pin says it is watched at, and is held only while its fingerprint is worked
out and the records this design's links point to in it are looked for. A pin that names no design's id is read
nowhere, and both tools say so. `external_dependency` asks while its own batch is open, so it waits at most five
seconds, half of what another write waits for its turn. `upstream_status` asks for at most 16, one after another,
under the call's one clock of rule 5. Whatever the finder does not give reads `not_observed`, with the finder's own
words, and never as unchanged; a link into it reads as one whose other end is unknown. An error in reading a design
the finder did give is said the same way, and a call that was stopped ends there.

## 6. Failures

| Failure | When | What the caller is told |
|---|---|---|
| Not here | a named member is not a member, does not exist, or may not be read | the id asked for, and that nothing ran |
| Cannot be opened now | the host is at its limit of open designs and all are busy | named as not reached; or, for a call aimed at that one member, to try again |
| Two designs named | the arguments carry ids of two members | both ids; that a write lands in one design; nothing ran |
| A member named where there is no hub | a `member` argument on a design with no members | that this design is not a hub |
| Out of time | a call to every member | the members not reached, and the time allowed |
| Will not reach out | a tool is asked to read a design at a network address, where the way of running does not allow it | which design, and where it could be read |

## 7. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered |
|---|---|---|
| The hub is handed a whole fresh session of the member's service and runs the call function on it | `hub` is handed an open design; `callpath` runs the stages | reflow2 as found, section 1: one type owns every tool |
| The handle that gives out a member authorises nothing; the check sits in the service, before the handle is used | the finder is narrowed before `hub` sees it | none; read from the source for this document |
| Routing and the steps around a call are parts of one function | `hub` answers where; `callpath` runs | the `hub` and `callpath` entries of the module list |
| Each open design has its own service and its own sessions | one host, one set of stages, an open design per design | reflow2 as found, section 3, hosting |
| A design that pins others can stand in for a hub on one machine, read from export files in the folder | not to start: a local design is one design, and its finder is empty (section 8) | reflow2 as found, section 3: more than a dozen ways to start |

## 8. Decided by the owner, and not decided

Decided on 2026-12-02:

- **Where the finder's shape is declared.** In `hub`; `host` supplies what stands behind it (section 1).
- **Who runs a call aimed at a member.** `hub` says where, and `callpath` runs the tool there (sections 1 and 3).
- **What the finder holds on a person's own machine.** Nothing, to start: a local design is one design, and working
  across designs is done through flo2.io. reflow2 reads the designs a design pins from their export files, so a
  search can cover them without a host. That needs export files kept beside the design
  ([interface 11](11-the-import-and-export-file.md)), which is also not done to start. It is a loss against
  reflow2 for a person working without flo2.io, and the owner accepted it as the starting point.
- **`upstream_status` reads a pinned design through the finder, when the finder gives it.** Otherwise the tool says
  the design was not reached and where it could be read. reflow2 0.105.0 has no way to read a design held by the
  same host from inside the program (read from its source on 2026-12-02). It reads a pinned design from an export
  file named by a path, or fetches it from its address over the network; hosted it does not reach out, so a design
  pinned by its address comes back as refused. Reading it through the finder is more than reflow2 does. Built on
  2026-12-22 (build 8, step 2), on the owner's decision of that day that this is the one place where flo2-core
  answers better than reflow2 here ([interface 10](10-the-tools-as-a-client-sees-them.md), section 8).
- **Members are read one after another, to start**, so the order of the reply is fixed. Reading them at once
  would use the one clock better; it is measured before it is changed.

Decided on 2026-12-04. The owner was given a recommendation on each and took it:

- **`hub` keeps `exchange` on its list, and the reason is written down.** To tell whether a pinned design has
  moved, `upstream_status` compares a content fingerprint worked out from that design's export with the one
  kept when the design was pinned; `external_dependency` takes the one that is kept. Read from reflow2
  0.105.0's source: the fingerprint is worked out from the export that came back, and the one written inside
  the export is not trusted. The other way was to take `exchange` off `hub`'s list, and was not taken.
- **`hub` makes its records through the kind's own constructor**, as `checks` does, so the rules every other
  write meets apply to these too. They are the proposed requirement `receive_from_design` makes and the record
  `send_to_design` keeps of where a requirement or decision went (section 5;
  [interface 13](13-what-a-kind-offers.md), section 2).
- **What `hub` asks of `views` is left until `hub` is designed in detail**, as the limit on open designs was
  ([interface 14](14-derived-results.md), section 7).

No "may use" list is changed by these.

Not decided:

- **The limit on open designs, and when an unused one is closed** (8, and 15 minutes, in reflow2). They are
  `host`'s own, set when the requirement to serve 100 people at once is measured. Read from flo2.io's logs on
  2026-12-03 ([the checks](../checks.md), section 12): flo2.io sets the limit to 64, about 105 unused designs are
  closed a day, and twelve times in under six days 22 to 31 were closed in the same second. What opened those
  together was not established. A call across a hub's members would fit; if that is it, the limit has to be
  larger than the largest hub's member list, or such a call has to manage with fewer members open at once.
  Decided on 2026-12-03: the run of the load starts from 64 designs and 15 minutes, and the lasting limits are
  set from what it shows. How a call across a hub's members stands to the limit: decided below.

Decided on 2026-12-05, with [detailed design 9](../detailed-design/09-hub.md):

- **A call across a hub's members holds one member at a time** (choice H3), and lets it go before the next is
  asked, so a hub of any size needs one place under the limit on open designs. A change's spread carried into
  members asks each member once per call, under the call's one clock (choice H2).
- **A caller may not stop a call to every member early** (choice H3). The clock is the only early stop, as in
  reflow2; a search merged by score needs every member's hits.
- **How a pinned design reaches `exchange`** (choice H4): `hub` hands `exchange` a read view of the pinned design,
  found through the finder, and the fingerprint is worked out from it as from an export; the same view lets
  `upstream_status` check that each reference's far end still exists.
- **What `hub` asks of `views`** (choice H6): nothing. None of reflow2's cross-design code reads a derived result,
  and `views` is taken off `hub`'s "may use" list ([interface 14](14-derived-results.md); the module list).
- **The rules `hub`'s two writes meet** (choice H1): the registered rules, and not the near-match check, as in
  reflow2. This changes the 2026-12-04 point above ([interface 13](13-what-a-kind-offers.md), section 6).

## 9. What a check of this interface would show

For step 4.

- A caller who may read two of a hub's three members gets replies from those two, and the third is named as not
  readable and never opened (counted at `host`). Built as far as the finder goes on 2026-12-22 (build 8, step 1):
  the two are found, the third is named as not readable, refused and never opened, by `host`'s count of opens
  (`crates/host/src/session.rs`, `a_member_the_call_did_not_list_is_refused_and_never_opened`). The replies come
  with where a call is aimed.
- The same call made through a hub with a member named, and made on that member directly, gives the same reply
  apart from the marks on the ids.
- A write through a hub that names a member is credited to the caller in that member, and is refused there when
  the caller is not one of its contributors.
- A call whose arguments name two members is refused and changes neither.
- A call to every member that runs out of time names the members not reached and still replies.
- `hub`'s sources name no store, no folder and no network library (read from the crate). Built on 2026-12-22 (build
  8, step 1): `crates/hub/tests/its_sources.rs`, which also reads the crate's dependencies, and holds that a source
  or a manifest that names one is found.

Built with the first two tools on 2026-12-22 (build 8, step 2), in `crates/tools/tests/reflow2_pins.rs`: both tools,
and a search on a design with pins, answer as reflow2 0.105.0 answered 90 captured calls, on the same pinned designs,
but for the differences interface 10, section 8, names, and never hold two designs at once; what the finder does not
give is never read as unchanged; and the two clocks of section 5 are the ones each find is given. Over HTTP, behind a
stand-in for the gateway, a pinned design is read when the call lists it and not when it does not
(`crates/host/tests/over_http.rs`,
`a_pinned_design_is_read_when_the_gateway_lists_it_and_said_not_to_have_been_when_it_does_not`).

Built with the finder on 2026-12-22, beside those points, in the tests of `crates/host/src/session.rs`:

- a found design is held until it is let go, and a hub needs one place under the limit for its members
  (`a_found_design_is_held_until_it_is_let_go_and_a_hub_needs_one_place_for_its_members`; rule 7);
- a find waits no longer than the call's clock or its stop signal, and with either ended opens nothing
  (`a_find_waits_no_longer_than_the_calls_clock_or_its_stop_signal`; rule 5);
- a tool of `hub` is handed read views, each held, with the call's stop signal
  (`a_tool_of_hub_is_handed_read_views_held_and_stopped_with_the_call`), and no other tool is handed the finder
  (`crates/tools/tests/through_tools_alone_and_proposals_apart.rs`,
  `every_served_tool_is_handed_only_what_its_access_says`);
- on a person's own machine the finder is empty, whatever the caller lists
  (`on_a_persons_own_machine_the_finder_is_empty`; section 8).

## 10. The names in the code

Every name `hub` makes public, beside what it belongs to in this document. A test reads this section and fails
when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; added 2026-12-14).
A name that is not here is private to the module. Changing what `hub` offers means changing this table in the
same pull request.

The four tools (section 5) and the finder (sections 2 and 3) are built so far. What `callpath` asks of `hub` (section
3) gets its names here when it is built.

| What it belongs to | Names in `hub` |
|---|---|
| The finder: the three asks, which `host` answers (section 3) | `hub::finder::Finder` |
| A found design, held open until it is let go (section 3; rule 7) | `hub::finder::Held` |
| The members, those the caller may read and those they may not | `hub::finder::Members` |
| Why a design was not found, and its words (sections 3 and 6) | `hub::finder::NotFound`, `hub::finder::NotFound::words` |
| The empty finder, of a call on a person's own machine (section 8) | `hub::finder::Alone`, `hub::finder::Alone::on` |
| The time a call across designs is allowed (rule 5) | `hub::finder::CALL_TIME` |
| `external_dependency`: what it is given, what it wrote, and whether it took the fingerprint (section 5) | `hub::pins::external_dependency`, `hub::pins::ExternalDependency`, `hub::pins::Declaration`, `hub::pins::Baseline` |
| `upstream_status`: what it answers, its findings, how each pinned design stands to this one, and what the pass had no room for (section 5) | `hub::pins::upstream_status`, `hub::pins::UpstreamReport`, `hub::pins::UpstreamFinding`, `hub::pins::MemberRelation`, `hub::pins::NotRead` |
| The pinned designs a search did not look in, where each could be read, and the sentence beside them (rule 9) | `hub::pins::not_searched`, `hub::pins::not_searched_note`, `hub::pins::NotSearched`, `hub::pins::ReadAt` |
| `receive_from_design`: what it is given and what it answers (section 5) | `hub::flowdown::receive_from_design`, `hub::flowdown::ReceiveFromDesign`, `hub::flowdown::Received` |
| `send_to_design`: what it is given and what it answers (section 5) | `hub::flowdown::send_to_design`, `hub::flowdown::SendToDesign`, `hub::flowdown::Sent` |
| Which handing over it is: a requirement moved, a piece of one, or what a decision makes the receiver do (section 5) | `hub::flowdown::Handoff` |

## 11. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
hub::finder::Alone::on(here: &str) -> Self
hub::finder::Finder::find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<D>>, NotFound>
hub::finder::Finder::is_here(&self, id: &str) -> bool
hub::finder::Finder::members(&self) -> Option<Members>
hub::finder::Held::design(&self) -> &D
hub::finder::NotFound::words(&self) -> &str
hub::flowdown::receive_from_design(batch: &mut Batch, this_design: &str, args: ReceiveFromDesign) -> Result<Received, Refused>
hub::flowdown::send_to_design(batch: &mut Batch, this_design: &str, args: SendToDesign) -> Result<Sent, Refused>
hub::pins::external_dependency(batch: &mut Batch, others: &dyn Finder<View>, args: ExternalDependency) -> Result<Declaration, Refused>
hub::pins::not_searched<R: Reader + ?Sized>(reader: &R, is_there: impl Fn(&str) -> Option<bool>) -> Result<Vec<NotSearched>, GraphError>
hub::pins::not_searched_note(count: usize) -> String
hub::pins::upstream_status(view: &View, others: &dyn Finder<View>, arrived: Instant) -> Result<UpstreamReport, GraphError>
```
