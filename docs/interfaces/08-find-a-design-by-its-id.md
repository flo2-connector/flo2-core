# Interface 8: find a design by its id

**Status: proposed on 2026-12-02. On that day the owner agreed the points listed as decided in section 8; the rest
is not agreed yet.** It is one of the interface documents that section 4 of the [module list](../modules.md) calls
for. It says what `host` offers `hub` so that a call can reach another design of the same hub, and how a call is
sent to one member or to all of them.

**Built:** `hub` holds code, since build 4 of 8.

Built on 2026-12-22 (build 8, step 1): the finder (sections 2 and 3). Its shape is `hub`'s, `host` supplies one for
each call, `callpath` carries it with the call's facts, and the tools of `hub` are handed it.

Built on 2026-12-22 (build 8, step 2): `external_dependency` and `upstream_status`, which ask the finder for the
design a pin names (section 5), and rule 9 for a search of one design.

Built on 2026-12-22 (build 8, step 3): where a call on a hub is aimed, the tool run there, and the replies put
together (section 3), with rules 3 to 6 and 8, and rule 9 for a search of every design.

Built on 2026-12-22 (build 8, step 4): a change's spread carried from one design of a hub into the others (section
3, "A change's spread carried on"; rule 11).

Built on 2026-12-22 (build 8, step 12): on a person's own machine, the designs a design pins, read from their export
files (section 3, "A design that pins others, on a person's own machine"; section 5; rule 12).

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
hub does not store its member list.

On a person's own machine there is one design and no gateway. The finder has no members, and finds the designs that
one design pins, each read from the export file its pin names, open in memory and for reading only (since 2026-12-22,
build 8, step 12, on the owner's word of that day; until then it found nothing). What it may find is what the design
itself says it pins: nothing a call lists adds to it. A call that has reached no design, because none is made yet, has
the empty finder.

## 3. What crosses

### Asked of the finder by `hub`

| Ask | Given | Answer |
|---|---|---|
| The members | nothing | the hub's own id, and the ids of its members as the host named them, in its order, each once, the hub itself left out: all of them, those the caller may read, and those the caller may not. Or that the design is no hub: the call named no member list. A hub whose list is empty is a hub still |
| Find a design | its id; and when the call's clock ends, for a call that has one (rule 5) | an open design (interface 3), which stays open while it is held; "not here"; "cannot be opened now"; or "not in time". Each refusal carries its words |
| Is this the design the call came to | an id | yes or no |
| May the caller read this design | an id | yes or no, as the host said with the call; or that no other design is reached by its id at all, whatever a call says: on a person's own machine, and where no gateway is trusted. Asked before a design is looked for whose name the caller did not give, so that all that is said of one they may not read is that. Added 2026-12-25 |
| Every design the caller may read | nothing | their ids, each once, in the order the host sent them with the call; or that none is reached by its id, or that no list was sent. Added 2026-12-27 |
| What a design said of the others when it was closed | an id | which designs are a part of it and which it uses, as its pins said it, without opening it; or nothing: for one the caller may not read, one that is open, one not closed here since the program started, and one whose store was written since. It is then found and read. Added 2026-12-27 |
| The designs this one pins | nothing | on a person's own machine, the id of the design the call came to and the designs it pins by their ids, each once, by the first pin that names it, with where each could be read; or why they could not be read. Nothing hosted, where a pin is no way to another design. Added 2026-12-22 (build 8, step 12) |
| The export files pins name | nothing; then a path, as a pin writes it | on a person's own machine, what the file there holds, or the folder of one file for each record and link: its design's id, its content hash as worked out from it, the ids of its records, and the designs it pins; or why it was not read. Nothing hosted: no path is ever opened there, whatever a pin says. Added 2026-12-22 (build 8, step 12) |

The asker waits for the answer. `host` opens a design on tasks of its own, and a call runs on a thread it may block,
so the waiting is `host`'s, behind a plain function. It ends when the design is open, when the call's clock ends
("not in time"), or when the call is stopped ("cannot be opened now"). An open given up this way still runs to its
end, so the next ask finds the design open. A call whose clock has ended, or that was stopped, opens nothing. Built
on 2026-12-22 (build 8, step 1), where the clock was added to the ask: reflow2 counts a member's open in the time
of a call across members, and without it one slow open would run past the clock of rule 5.

A found design takes one ask more, from `callpath`: that a call aimed at it has run. `host` keeps an identity file
beside each store, which follows the design's own record: an import into an empty design gives it the file's id. It
does so for a member as it does for the design a call came to, and what it cannot do is the call's answer. Built on
2026-12-22 (build 8, step 3), when an import could first be aimed at a member.

**Two asks and not one, for an export.** A design found is open, and an open design is what an import made of its
file: defaults are filled in, older forms are brought up to date, and a link to nothing is left out. So its content
hash need not be the file's, and a file the schema faults is no design at all, though reflow2 watches it. A watch, a
declaration and a link therefore ask what the file holds; a read and a search ask for the design.

### Asked of `hub` by `callpath`

| Ask | Given | Answer |
|---|---|---|
| Take `member` as sent | the value of the argument | the id it names, or nothing; or a refusal when it is not an id |
| Take the marks off the arguments | the arguments; the hub's members | the members the arguments name, and the ids that carried a mark |
| Where is this call aimed | the tool's name, whether it writes, and whether it stays on the hub; the member sent; the members named; the hub's members | one of the aims below |
| Where is this call aimed on a design that pins others | the tool's name, and whether it writes, a file to a path included; the member sent; the pinned designs the arguments name; the pins | here, with the note its reply carries when `member` named the design itself; one pinned design; or a refusal |
| Does a write link to nothing | the design; the export files; the write's arguments | nothing; or the refusal that names each record a pinned design's export does not hold |
| The clock of a call to every design | when the call arrived; the time it gave its tool, if it gave one | when the clock ends, and whether it has |
| Mark a member's reply | the member; a view of it; the ids the call passed with its mark | the reply, or the words of a refusal, with the member's ids marked |
| Put these replies together | each design's reply, or why it has none, or that it was not reached in time; and, of a search over the designs one pins, those it did not search, with why | one reply, and the sentence of text beside it |
| Read what a design's reasoning rests on elsewhere | the finder, the clock if the call has one, and the stop signal; the design, which the finder gave or the call came to | what to put beside the view or batch the call reads through; nothing, where its reasoning rests on no other design |
| How the designs a call may read stand to one another | the finder; the id of the design the call came to; when to stop | what each of them says of the others; which a person said belong to nothing; each not read, with why; or nothing, where no other design is reached |
| What another design holds already | the finder; the design the call came to and the one written to; what was written; when to stop | each record another design holds that says the same, the closest first; each design not asked, with why |
| Carry a change's spread on | the finder, the clock and the stop signal of the call; the walk of the design the call runs on, made before (`propagate_from`'s alone) | what the walk came to in the hub's other designs |

| Aim | When | What `callpath` then does |
|---|---|---|
| This design | the design is no hub; or `member` names the hub itself; or the call names no member, and the tool stays on the hub or writes | runs the tool once, here. The reply carries a note when `member` named the hub, and when the tool stays on the hub, which says how to aim it at a member |
| One member | the call names it, by a `member` argument or by an id that starts with the member's id and a colon, whatever the tool | runs the tool once on that member, with the mark taken off the arguments |
| Every readable member | a tool that reads, on a hub, naming no member | runs the tool on the hub, then on each member in turn |
| Refused | the arguments name two designs; a member is named and the caller cannot read it or it is not a member; a member is named where there is no hub | answers the refusal; nothing runs |

These are asked in reflow2 0.105.0's order: `member`; then a mark on an id, in any argument at any depth; then the
tools that stay on the hub; then a write; and then a read. `member` is taken out before the arguments are checked,
and before the tool is looked for. On a call with no list of members, `member` is refused before anything runs, in a
reply marked as an error; as null it is left out on a person's own machine, and refused hosted. A call that carried
a list of members this program does not take (no gateway was named, or it serves one design on a person's own
machine) runs on the one design, its reply says why no hub is served, and a `member` that names another design is
refused. That reason is among the call's facts ([interface 9](09-a-session.md), section 2), for the finder says only
that there is no hub.

### What `hub` puts in the reply

| Aim | The reply |
|---|---|
| One member | the member's reply, with each id it holds marked with the member's id, and a note saying which design answered (`view_note`). A refusal has the ids in its words marked, and no note |
| Every readable member | the replies listed by design (`by_design`), the hub first; for `search_design`, one list of hits in order of score, each naming its design. A design that refused, or could not be opened, has its words in its place (`error`; in a search, `failed`); one not reached in time is named with whether its turn had begun and the call that reaches it alone (`not_reached`), beside the clock (`time_budget`); and a member the caller may not read is named (`unreachable`) and not asked. The sentence of text beside the reply says whose it is |

**A reply of every readable member is held to one size** (since 2026-12-24): `budget_chars`, or 30,000 characters,
or 27,000 for a tool that takes no size, such as `closure_report`. One that fits is as it was. Over it, each design
has a fair share, and what a short reply leaves goes to the others. A design over its share is asked again at it,
while there is time, so that its tool shortens its own reply by its own rules. What is still over keeps whole
fields, the smallest first, and says so under `held_to_a_share`: `full_chars`, `left_out` (each field that is not
here, with how many entries a list has) and the `call` that answers all of it. No design is left out, no number is
changed and no list is cut short there; a document (`text`) is cut at the end of a line. A size too small to name
every design is passed, and a hub with no other design answers as that design does. `get_instructions` is held only
to a size the call names.

**Which texts are ids** is reflow2's rule. By the name of the field: `id`, a name that ends in `_id`, each text of a
list under a name that ends in `_ids`, and both ends of a link said as a sentence (`drawn`, `edges_drawn`,
`edges_already_present`). And by what the member holds: any whole text that is the id of a record of its, or that
the call passed with its mark, whatever it stands under. Never a design's own id, a name, prose, an id of another
design's that the same object names, or what a change's spread carried from another design.

### What a design's reasoning rests on elsewhere (added 2026-12-25)

A step may take as its premise a reference, the record `xref:<design>:<record>` that stands for a record of another
design. Before a call runs on a design, each such record is read in its own design, by that design's own reasoning, and
the readings are put beside what the call reads through (interface 3, section 3). So every reply that says something of the
reasoning reads them, a write's too, and no handler is handed a way to another design. This is what reflow2 0.105.0
does, in its words.

| The record | What the reference reads |
|---|---|
| was read | what it reads there: it holds, fails or is unknown, with why. A claim here is no more proven than what it rests on there, and what that holds only under is named with its design |
| is not there any more | unknown: the reference is stale |
| is in a design the caller may not read | unknown: the design is not among those the call may read. It is not looked for, so whether it is served is not said, nor anything it holds |
| is in a design that is not served, or could not be opened or read | unknown, with why |

- **Where.** Behind a trusted gateway alone, by the list of designs it says the caller may read, at a hub's address or
  any other design's. On a person's own machine, and where no gateway is trusted, no other design is reached and the
  reference says so.
- **A write that names a record elsewhere** has it read too, though nothing rested on it before (the owner's word of
  2026-12-25; reflow2 reads only what the design rested on before the call). What it names is any text in its
  arguments that is the id of a reference, and any `other_design` with its `other_id`. The reading counts from the
  moment the design as the write leaves it rests on the reference, so the reply says what the next read says. A read
  names nothing so, since it changes nothing, and an import does not, whose reply says of no claim how it reads.
- **One step away.** A design read for another is handed no readings of its own: what it rests on elsewhere is unknown
  there. So two designs that rest on each other are each read once, and it ends. In a change's spread carried on, what an
  entered design rests on is read with the readings of the design the walk set out from, as in reflow2.
- **What it costs.** A design whose reasoning rests on no other asks for none, unless a write on it names one.
  Otherwise each other design is found once for a design the call runs on, and each record read once, however often
  the reply is made again for its size. Nothing is read for the five tools whose replies say nothing of any
  reasoning: `describe_schema`, `find_tools`, `get_instructions`, `get_skill` and `search_design`.
- **One design is held at a time** (choice H3): the one the call runs on is let go while the others are read, unless it is
  the one the call came to, which `host` holds.
- **No clock of its own.** A call to every design, and a walk carried on, have the clock of rule 5, and a design whose
  turn it ends is not reached in time. A call aimed at one design has none, as in reflow2.
- **Nothing is kept past the call**, and nothing read across is written into either design.

### How the designs a call may read stand to one another (added 2026-12-27)

A design says that another is a part of it, or is used by it, on its pin of that design (`external_dependency`' `relation`).
So what a design is a part of is written in the other design. `loop_status` says who names a design, and through a hub's
address which members no other design names ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11,
"`loop_status`: the reply field `stands_to_others`"); `open_questions` with none open says whether that is owed.

| The call came to | Which designs are read | What can have no place |
|---|---|---|
| a hub | the hub, then each member the caller may read, in the host's order | each of those members |
| any other design, where the host sent the list of what the caller may read | each design on the list but the one the call came to | none: which hub it is in is not known there |
| a design on a person's own machine that pins others (since 2026-12-28) | that design, then each it pins, by the pins its export holds, none of them opened | each it pins |
| any other on a person's own machine, or where no gateway is trusted, or no list was sent | none | none |

- **What is read** of each: its name, and its pins that name a design; and of the hub, whether a person accepted, under the
  id made from a member's id, that the member belongs to nothing. A design's pin of itself says nothing.
- **A member has a place** once a pin of any other design read names it `part_of` or `uses`. Its own pins do not place it: that
  it uses another says what the other is to it. A pin with no relation says nothing.
- **`callpath` has them read once for a call**, before any design it is aimed at is held, and hands the two handlers what was
  read and no way to another design. One design is held at a time (choice H3).
- **A clock of its own, of 5 seconds**, from when the reading starts; the clock of rule 5 runs on meanwhile. A design not read
  by then, or that could not be opened or read, is named with why, and never said to have no place.
- **A member the caller may not read** is not looked for. A pin that names it is not read either, but by its id beside the
  members with no place, so that an answer that may not be whole says so.
- **On a person's own machine** a design that pins others is their hub. One with no export, or whose export does not read, is named
  as not read, with why: where a pin says how it stands it has a place all the same. A dependency that is no design, a library or
  a code repository of somebody else's, is none of them, and nothing is asked of it.
- **Nothing is kept past the call**, and nothing is written.

**What is open in each** is read too when `loop_status` is asked of the hub itself or of every design (added 2026-12-28; interface 10, section 11,
"`loop_status`: the reply field `open_now`"): of the hub, then of each member the caller may read. It is a second reading,
after the first has ended and with a clock of its own, again 5 seconds, since it takes longer: when it runs out, designs are
named as not read, and what was read of their places stands. In the reply of every design it stands beside `by_design`. On any
other call nothing is read of another design for it.

### What ties a hub's designs together (added 2027-01-01)

`loop_status` on a hub on a person's own machine says which two of its designs the records tie together
([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "`loop_status`: the reply field `designs_tied`", which has the
rules). All of it is `hub`'s:

- **What a record names outside its own design** is read by one rule, from the hub's own design as it is open and from a pinned
  design's export (`names_others`). It is kept as the text says it, since one design does not pin every other: whose a pull request
  or an id is cannot be told there.
- **Whose each is** is worked out from the hub's pins and from the ids every pinned design holds, and then added up (`tied`).
- **From `checks`** it takes what every other reader of a text takes: the pull requests a text names, what in it is written as an
  id, and which design a repository is of. Each works on the text it is given and reads no design.
- **Of the open design** it asks its pins and the type of every record by id, as it asks the rest (`SaysOfOthers`).
- **Whoever opens an export** hands on what `hub` reads from its records, in `Exported`.
- **Nothing is read behind a gateway**, or where nothing is pinned. Nothing is kept past the call, and nothing is written.

### What a page is drawn from (added 2026-12-28)

`graph_report` with `page` writes one file that shows a design and those it pins
([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "`graph_report`: the argument `page`"). It is read as the
table above reads a hub: the design the call runs on, then each its pins name, one held at a time; on a person's own machine a
pinned design is read from its export.

- **Of each design** `hub` has what is drawn of it, which `checks` works out, and its pins that say something of a design or of
  what is no design. A pin of the design itself is none.
- **It is called** what its own project record calls it; without one, what whoever serves it calls it; and without that, as for
  one read from its export, what the pin calls it. An id is no name for a person to read.
- **A design that only a pinned one names** is there by the name that pin gives it and is not looked for: the hub does not pin
  it, so nothing says where it is.
- **The row a design stands in** is one below the lowest of those that name it `part_of` or `uses`; the design asked of is the
  first, and one nobody names has none. Where designs name each other in a circle, the link that closes it moves nothing.
- **A design that could not be read** is there with why. The one the page is of has to be read: when it cannot be, there is no
  picture. The clock is a call's own (rule 5); a design not read by its end is named so, and a call that was stopped has none.
- **How each design stands** is read with it where the handler asks for that too (added 2026-12-29): what is open in the design and
  what `loop_status` counts as owed. It is worked out for the first half of the time there is and no longer. A design it was not
  worked out for is drawn all the same, and says none.
- **It is read only when the handler asks**, after it has looked at what the call says. Nothing is kept past the call.

### What another design holds already (added 2026-12-28)

After a write that made a requirement, a decision or a function, the hub's other designs are asked whether they hold a record
that says the same ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the reply field
`held_elsewhere`"). `callpath` asks, once the write is done and the design it was made in is let go.

- **On a call to a hub**: the hub and each member the caller may read, but the one written to.
- **On a call straight to a design behind a trusted gateway**: the designs it names as a part or as used, those that name it so,
  and what those name besides. A design nobody ties to it is not asked, though the caller may read it.
- **On a person's own machine**: each design it pins, read from its export. A pin that gives no way to its design is passed over;
  `upstream_status` says that of it.
- **One design is held at a time**, and all of them within 3 seconds from the end of the write (`TWICE_TIME`). A design not read
  in that time, or that failed, is named with why. An open given up on goes on, so the next call finds it open.
- **Nothing is written** in any design, and the write stands whatever is found.

### A change's spread carried on

`propagate_from` walks one design. On a hub, whatever design the call runs on, the walk goes on from there, as in
reflow2 0.105.0. The designs it may enter are the hub's own and each member the caller may read, in the order the
host names them. It enters one that keeps a **reference** to a record the walk reached, or to a seed it was given
though no record holds it: a reference is the record `xref:<design>:<record>` that a link into another design is
drawn to. The walk there starts from those references, to the same depth, and goes on from there; each design is
entered once, and the one the walk set out from is not entered again, so a circle ends.

**A pin carries nothing on by itself.** That a design uses an interface of another, or has it as a part, is said in
each radius's `continue_in`, and the caller carries it on with `arriving_from`, as in reflow2; a call with
`arriving_from` stays in its design.

**Who carries it.** `callpath`, before the tool's handler runs. The walk of another design needs the results kept
for it, which only an open design has, and the finder that gives open designs is `callpath`'s; the handler is handed
what was found and nothing by which to reach a design, so which tools are handed the finder stays the four of
section 5. `hub` says which designs are entered and from where. What it asks of an open design is a trait of its
own, which `tools` answers with the walk of `checks` and the results `views` keeps, so no module asks for one that
is not on its list.

| In the reply | What it holds |
|---|---|
| `across_designs` | one row for each design entered: the design; the one the walk came from (`from_design`); the references it went on through (`entered_at`); why; and the `radius` there, its summary, every id marked with its design. A design that is not served here, or could not be read, has a row that says why (`not_walked`), once for each design the walk came from. Empty when the walk goes on nowhere, and absent on a call that came through no hub |
| `boundary_crossings` | besides the call's own design's, each reference the walk went on through |
| `not_reached`, `time_budget` | only when the clock ended first: each design not reached in time, whether its turn had begun, and `entered_at` when it was read and not walked; and the clock |

A member the caller may not read is not named, and neither is the hub's own design when the list of what the caller
may read leaves it out, as in reflow2. The rows are held to the size the reply is, given up whole from the end; what
was not reached in time is never given up.

### A design that pins others, on a person's own machine

Built on 2026-12-22 (build 8, step 12). There is no hub there, and reflow2 0.105.0 lets a design that pins others stand
in for one, for reading only: a hub of designs kept on one machine is a design with a pin to each one's export. So does
flo2-core, in reflow2's words but where [interface 10](10-the-tools-as-a-client-sees-them.md), section 8, says.

| The call | What it does |
|---|---|
| names no other design | runs on the design it came to, and nowhere else: a read does not go to the pinned designs of itself, as it goes to a hub's members |
| a read that names a pinned design, by `member` or by an id that begins with the pinned design's id and a colon | runs on that design alone, read from its export. The mark is taken off the arguments and put on the ids of the reply, by the rules of a hub's member, and `view_note` says which design answered, from which file, as of when it was taken |
| `search_design` with `tracked_designs: true` | runs on the design and on each one it pins, one after another, until the call's time is over (rule 5), and answers one list of hits in order of score, each with its `design`. `read_from` and `design_names` say what was read; `not_searched` names each pinned design that was not, with its `state` and why |
| a write that names a pinned design by `member`, and an export to a path with the same | is refused, and nothing runs: an export is another design's record, read here and never written |
| any other write | is this design's own, whatever its ids begin with |
| `member` as null | names nothing, and nothing else in the call is read as naming a design either |
| names two designs, or by `member` a design that is not pinned, or a pinned design that cannot be read | is refused, with the state and why |

| `state` | The pinned design was not read because |
|---|---|
| `missing` | nothing is at the path |
| `unreadable` | the file could not be read as a design; or it holds another design than the pin says; or an import refuses it, as it does an id that holds a hidden character since 2026-12-23 |
| `not_reached` | its pin names a server and no file |
| `nowhere` | its pin names neither |
| `not_read` | the call's time was over before its turn |
| `not_followed` | it is pinned by a design that was searched, and not by this one |

**Where a path is** (changed 2026-12-28). A path that does not begin at the root of the disk is read from the
design's own folder, the one that holds its store's folder (`.flo2` or `.reflow2`; of a store kept in neither, the
folder it is in). Where nothing is there, it is read against the folder of the program the session started
([interface 9](09-a-session.md), section 2), the one place reflow2 looks. So a pin written from the design's own
folder names its file from wherever the program is started, and in a copy of that folder on another machine. Links
are followed. Whatever is found is held to the id the pin names, so a path that now names another design's file says
so and is not read as the one pinned.

A path from the root of the disk names one place. When nothing is there, and the design's own folder holds an export
of the pinned design under the end of that path, as a copied hub's does, `missing` says so and how the pin is
written to be read there; `replace_text` on the pin's `design_export`, with the path that is there as `old`, writes
it and keeps the baseline. It is not read in the other's place: it may be an older copy, and which one is watched is
the pin's to say.

**How many are read** (changed 2026-12-28). All of them, one after another, within the call's 25 seconds (rule 5),
by `upstream_status` and by a search. reflow2 reads sixteen. What the bound is for is time, and sixteen says little
of it: on a hub of 28 designs, reading sixteen exports took 0.05 seconds, and a search of them 0.32. A design whose
turn did not come is named: `not_read` in both, and its finding is `not_observed`, never `unchanged`.

**What a file may be.** It is one .json file of at
most 128 MiB, over twice the largest export measured ([interface 11](11-the-import-and-export-file.md), section 8), or
a folder; what is neither is not opened, since a read of it might never end. Whichever program wrote it is read, and its
schema version is compared with nothing. One a later reflow2 wrote is watched, and refused as an import when it is to be
searched or read, as in reflow2; a folder does not say which reflow2 wrote it. What a file holds is data, as any design's
text is. Read or searched, it shows no hidden character, for an import takes them out; it is watched by the file as it
stands ([interface 11](11-the-import-and-export-file.md), section 4, rule 7; 2026-12-23).

**An export that is a folder** (built the same day) is the form in which reflow2 0.105.0 saves a design so that git
merges it: `design.json` with the design's id, a file under `nodes` for each record, and one under `edges` for each link,
each with a hash of its own content. It is read as reflow2 reads it for a pin ([interface
11](11-the-import-and-export-file.md), section 1), so its fingerprint is the one of the same design in one file, and
the answers are the same but for the path they name.

| What is found in the folder | What becomes of it, as in reflow2 |
|---|---|
| a file whose content does not match its own hash, or that sits at another place than its content's | it is read as it is, and nothing is said: a pin watches what is there, and a hand edit reads as a move, as in one file. reflow2 says both when it imports a folder, and in its build gate |
| a file that does not parse, cut short or left in conflict by a merge; one with a name nobody knows in it; one that is no record and no link; one not named `.json` | the folder is `unreadable`, with the first such file named and why |
| one record or one link in two files | `unreadable`, with both named: to take either would drop the other |
| no `design.json`, or one that is no such file | `unreadable` |
| a name that begins with a dot, and anything beside `design.json`, `nodes` and `edges` | not looked at |
| a link | followed, to a file or to a folder |

Its bounds are this program's own, for reflow2 has none, and each is said in the words after the state `unreadable`: 128
MiB in all its files; 500,000 files and folders; folders eight deep under `nodes` and `edges`, which is where a link back
to a folder it is in is stopped; and no pipe, socket or device among them.

**A folder is not read while it is being written.** reflow2 writes one file by file, so in the middle it holds some of
one design and some of another, each file whole. It is read once nothing in it has changed for a quarter of a second,
and again if it changed while it was read; one still changing after five seconds is `unreadable`, and the words say that
it was being written. reflow2 reads what it finds. A folder whose writer stopped half way is at rest, and is read as it
is, by both: no file of it says what the others should be, and the next export by the program that wrote it puts it
right.

**The size of a reply.** A reply from the hub alone with a note, or from one member, is held to the size the call
named, or to the one every reply is held to, with what `hub` adds counted: over it, the design is asked again at
what it answered less what was over, at most four times, and the note says so. A write is never run twice. In a read
of every design each reply is held to the size on its own, and a search's one list is held to it whole, hits given
up from its end.

## 4. Rules that hold

1. **`hub` reaches another design only through the finder.** It opens no store, reads no folder, and makes no
   network call. An export file a pin names is opened by `host`, on a person's own machine alone.
2. **The finder never gives out a design the caller may not read**, and gives the same answer, "not here", for a
   design that does not exist and one the caller may not read. A design the gateway listed as readable, and not
   served, is "not here" too, and its words say so, as reflow2's do: that tells the caller nothing they may not
   know.
3. **A call on a member runs as the same caller.** `callpath` runs the member's stages with the same session facts,
   so the member's own checks (is the writer a contributor there) are the ones that decide. The owners the host
   named for the hub are not carried to a member, and there the finder says that the design is no hub: it still
   finds what the caller may read, for the tools of `hub`.
4. **A write lands in one design.** A write that names no member lands in the hub's own design. A write whose
   arguments name two designs is refused, and nothing runs. A relation across designs is a record in one of them
   that names the other.
5. **A call to every member has one clock.** The time allowed is 25 seconds, or, when the call gave its tool a time
   (`loop_status`' `time_budget_ms`), that time and 5 seconds, as in reflow2. It is counted from when the call
   arrived. Members not reached in time are named as not reached; the reply is still given. A read that is running
   when the clock ends stops at its next pull, and its design is named as not reached; one read to its end by then
   is answered. A call aimed at one member has no clock of its own, but for a change's spread carried on from it
   (rule 11). reflow2 lets the operator set the 25 seconds; that is not carried ([interface
   10](10-the-tools-as-a-client-sees-them.md), section 8). A pass over the designs one pins, and a search over them
   on a person's own machine, have the 25 seconds too: a design whose turn comes after is named and not read, and
   one begun is read to its end (since 2026-12-28).
6. **Each member is read on its own view.** A reply across members is not as of one moment: each part is as of
   that member's last commit when it was read.
7. **A found design is held only for the call.** `host` does not close a design that is held. When all the
   designs a host may have open are busy, the finder answers "cannot be opened now", and that member is named as
   not reached.
8. **Some tools never leave the hub's own design unless the call names a member**: the ones about the server itself
   (`get_instructions`, `get_skill`, `find_tools`, `describe_schema`), import and export (`import_graph`,
   `export_graph`), releases (`add_release`, `release_includes_all`), claims and seats (`claim_region`,
   `release_claim`, `mint_seat`), and `send_to_design` and `receive_from_design`. They are the 13 of the 76 that
   reflow2 0.105.0 keeps on the hub, and each tool's entry says so (interface 7). A member the call names, by
   `member` or by a mark, is where any tool runs, these too. Until 2026-12-22 this rule said import never leaves the
   hub, and reflow2's does when it is aimed: an import into a member is a write there, under the member's own rules
   on who may write, and nothing makes it less safe than the same import at the member's own address.
9. **A search says what it did not search.** A design that is pinned and not a readable member is named in the
   reply, with where it could be read and why it was not. Built on 2026-12-22 (build 8, step 2) for a search of one
   design, which names every design it pins (`not_searched`), whether or not the pinned designs were asked for. A
   pin that names no design's id is a library, and is not named.
   A search of every design of a hub names, once each and with the first design that pins it, the pinned designs
   that are neither among those searched nor members, in reflow2's words for such a search. Built on 2026-12-22
   (build 8, step 3).
10. **An id that begins with a member's id and a colon names that member's record**, on a call to the hub, and never
    one of the hub's own. A design may hold a record under such an id: no write is refused for it, and none can be
    made through the hub, since a write that carries the mark goes to the member. Such a record is read, and
    changed, by a call sent with no list of members, at the same address. That is reflow2's behaviour, read from its
    source and seen in its answers (`crates/host/tests/reflow2_hub.rs`), and it settles the question left open in
    [interface 10](10-the-tools-as-a-client-sees-them.md), section 8, on 2026-12-14. The mark of a design that is
    pinned and is no member of the hub means nothing: such an id is this design's. On a person's own machine, where a
    design that pins others stands in for a hub, the mark of a pinned design is that design's in a read, as here, and in
    a write the id is this design's; a record this design holds under such an id is read by the same call with `member`
    sent as null.
11. **A change's spread is carried under one clock, one design held at a time, each asked for its references once.**
    The clock is the 25 seconds of rule 5, counted from when the call arrived, whatever design the call was aimed
    at; the walk of the design it is aimed at, and its reply, are outside it. That design is let go while the walk
    is carried on, and found again to answer. The references a design keeps are read once for a call and kept, so a
    design that refers only to one the walk comes to later is entered then. A design not reached in time is named,
    never dropped. Built on 2026-12-22 (build 8, step 4).
12. **An export file is read again when it has changed, and not before.** What was read is kept between calls, by the
    program that serves the design, within a bound of its own ([detailed design 13](../detailed-design/13-host.md),
    section 3, "The designs a design pins"), and the file is looked at on every ask, or every file of a folder: a change
    is seen on the next call.
    Nothing is written to it or beside it. Built on 2026-12-22 (build 8, step 12).

## 5. The four tools of `hub`

| Tool | Reads or writes | What it needs from another design |
|---|---|---|
| `external_dependency` | writes | the pinned design's content, for the fingerprint it records, when the finder gives it. It records, in this design, which other design is used, at which version, and where it can be read; a design not given is recorded all the same, and the reply says no fingerprint was taken and why |
| `upstream_status` | reads | each pinned design's current content, to say whether it has moved since it was pinned. It is read through the finder when the pinned design is one the finder gives (section 8), and is said not to have been looked at when it is not |
| `send_to_design` | writes | nothing live. It records in the sending design where a requirement or decision went |
| `receive_from_design` | writes | nothing live. It makes a proposed requirement that names the design and the record it came from |

**How the first two ask, as built on 2026-12-22 (build 8, step 2).** A pinned design is asked for by the id its pin
names (`graph_id`), whatever place the pin says it is watched at, and is held only while its fingerprint is worked
out and the records this design's links point to in it are looked for. A pin that names no design's id is read
nowhere, and both tools say so. `external_dependency` asks while its own batch is open, so it waits at most five
seconds, half of what another write waits for its turn. `upstream_status` asks for each, one after another, under
the call's one clock of rule 5 (at most 16 until 2026-12-28, as in reflow2). What this design keeps of others, its
pins and its references, the handler in `tools` has `kinds` read, and hands to `hub` as it was read (since
2026-12-26; section 8). Whatever the finder does not give reads `not_observed`, with the finder's own words, and
never as unchanged; a link into it reads as one whose other end is unknown. An error in reading a design the finder
did give is said the same way, and a call that was stopped ends there.

**On a person's own machine** (built on 2026-12-22, build 8, step 12) both read the export file the pin names, whatever
design the pin says it holds, or names none, as reflow2 does. The fingerprint is the file's content hash worked out from
the file, so a baseline reflow2 took of it still holds in a design brought over with its pins. `external_dependency`
records it as `design_export_hash`; when the file cannot be read the reply's `export_baseline` says so, with the state, which
reflow2 leaves to be found. `upstream_status` gives reflow2's findings: `missing`, `unreadable`, and
`graph_id_mismatch` for a file that holds another design. A pin at a server is not looked at (`not_observed`): the
program makes no network call.

**A link into a pinned design is looked for as it is drawn**, there too: `review_relations` and `add_decision` refuse,
before anything is written, a link whose `other_id` the export of the pinned `other_design` does not hold. A link into a
design whose file cannot be read, or that is pinned at a server or not at all, is drawn, and `upstream_status` says that
its other end is unknown.

## 6. Failures

| Failure | When | What the caller is told |
|---|---|---|
| Not here | a named member is not a member, does not exist, or may not be read | the id asked for, and that nothing ran. In a read of every design, a member listed as readable and not served here is named with those words |
| Cannot be opened now | the host is at its limit of open designs and all are busy | named as not reached; or, for a call aimed at that one member, to try again |
| Two designs named | the arguments carry ids of two members | both ids; that a write lands in one design; nothing ran |
| A member named where there is no hub | a `member` argument on a design with no members | that this design is not a hub; or, when the call carried a list of members this program does not take, why it serves none |
| What follows a design's record failed | a call aimed at a member gave it another id, and `host` could not write that beside its store | why, in place of the answer; the call itself was made |
| Out of time | a call to every member; a change's spread carried on | the members not reached, and the time allowed |
| A design a change's spread may go on into cannot be read | it is not served here, or cannot be opened now, or reading it fails | a row that says why, in place of its radius; the walk goes on elsewhere |
| The walk a change's spread sets out on fails | reading the design the call is aimed at | the failure, as for any read |
| An export was not read | it is missing, unreadable or too large, a folder that was being written, or it holds another design | the state and why (section 3); the call goes on wherever it can: a search over the other designs, a declaration recorded, a link drawn |
| Will not reach out | a tool is asked to read a design at a network address, where the way of running does not allow it | which design, and where it could be read |

## 7. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered |
|---|---|---|
| The hub is handed a whole fresh session of the member's service and runs the call function on it | `hub` is handed an open design; `callpath` runs the stages | reflow2 as found, section 1: one type owns every tool |
| The handle that gives out a member authorises nothing; the check sits in the service, before the handle is used | the finder is narrowed before `hub` sees it | none; read from the source for this document |
| Routing and the steps around a call are parts of one function | `hub` answers where; `callpath` runs | the `hub` and `callpath` entries of the module list |
| Each open design has its own service and its own sessions | one host, one set of stages, an open design per design | reflow2 as found, section 3, hosting |
| A pinned design's export is read whole, and a design made of it, for every call that asks | what was read is kept while the file has not changed (rule 12) | none; a hub of fourteen designs would be read whole for each search |

## 8. Decided by the owner, and not decided

Decided on 2026-12-02:

- **Where the finder's shape is declared.** In `hub`; `host` supplies what stands behind it (section 1).
- **Who runs a call aimed at a member.** `hub` says where, and `callpath` runs the tool there (sections 1 and 3).
- **What the finder holds on a person's own machine.** Nothing, to start: a local design is one design, and working
  across designs is done through flo2.io. It was a loss against reflow2 for a person working without flo2.io, and the
  owner accepted it as the starting point. **Changed on his word of 2026-12-22:** the designs a design pins are read
  from their export files there, as reflow2 reads them, for a hub of designs kept on one machine. Built the same day
  (build 8, step 12; section 3).
- **Hosted, `upstream_status` reads a pinned design through the finder, when the finder gives it.** Otherwise the tool
  says the design was not reached and where it could be read. reflow2 0.105.0 has no way to read a design held by the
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
  members reads each member's references once per call, and enters each at most once in a walk, under the call's one
  clock (choice H2, whose words were corrected on 2026-12-22, when it was built: a member asked once and let go would
  be lost when it refers only to a design the walk comes to later).
- **A caller may not stop a call to every member early** (choice H3). The clock is the only early stop, as in
  reflow2; a search merged by score needs every member's hits.
- **How a pinned design reaches `exchange`** (choice H4): `hub` hands `exchange` a read view of the pinned design,
  found through the finder, and the fingerprint is worked out from it as from an export; the same view lets
  `upstream_status` check that each reference's far end still exists.
- **`hub` is handed what it does not reach itself** (2026-12-26). What a design keeps of others comes as `kinds` read it,
  and the functions that write a pin or a hand-off (`kinds`') and work out a fingerprint (`exchange`'s) are given with
  the call, by the handler in `tools`. `hub` names no view and no batch, so its rules are tested with nothing real below
  them. What each tool answers did not change.
- **What `hub` asks of `views`** (choice H6): nothing. None of reflow2's cross-design code reads a derived result,
  and `views` is taken off `hub`'s "may use" list ([interface 14](14-derived-results.md); the module list).
- **The rules `hub`'s two writes meet** (choice H1): the registered rules, and not the near-match check, as in
  reflow2. This changes the 2026-12-04 point above ([interface 13](13-what-a-kind-offers.md), section 6).

## 9. What a check of this interface would show

For step 4.

- A caller who may read two of a hub's three members gets replies from those two, and the third is named as not
  readable and never opened (counted at `host`). Built as far as the finder goes on 2026-12-22 (build 8, step 1):
  the two are found, the third is named as not readable, refused and never opened, by `host`'s count of opens
  (`crates/host/src/session.rs`, `a_member_the_call_did_not_list_is_refused_and_never_opened`). The replies were
  built the same day (build 8, step 3), as below.
- The same call made through a hub with a member named, and made on that member directly, gives the same reply
  apart from the marks on the ids.
- A write through a hub that names a member is credited to the caller in that member, and is refused there when
  the caller is not one of its contributors.
- A call whose arguments name two members is refused and changes neither.
- A call to every member that runs out of time names the members not reached and still replies.
- `hub`'s sources name no store, no folder and no network library (read from the crate). Built on 2026-12-22 (build
  8, step 1): `crates/hub/tests/its_sources.rs`, which also reads the crate's dependencies, and holds that a source
  or a manifest that names one is found.

Built with where a call is aimed on 2026-12-22 (build 8, step 3), in `crates/host/tests/reflow2_hub.rs`: every point
above but the last, which came with step 1.

- 157 calls reflow2 0.105.0 answered over HTTP behind a stand-in for the gateway, on five made-up designs, are
  answered alike, but for the differences interface 10, section 8, names, each counted: every way of aiming a call;
  reads of every design, with a member not readable and one not served here; searches in one list; replies held to a
  size; writes, each found afterwards in the design it was aimed at and in no other; an import into a member;
  refusals; no time left; and calls sent with no list of members, with no gateway named, and on a person's own
  machine (`every_call_on_a_hub_is_answered_as_reflow2_answers_it`);
- one walk over the arguments by each of stages 1 to 3 whichever designs a call runs on, and each call counted once
  (`stages_1_to_3_run_once_and_the_rest_on_each_design`); the clock each find is given
  (`every_member_is_asked_for_under_one_clock_and_the_one_a_call_is_aimed_at_under_none`), and what a call out of
  time answers (`a_call_that_runs_out_of_time_names_the_members_not_reached_and_still_answers`);
- a member that cannot be opened now named with why (`a_member_that_cannot_be_opened_now_is_named_with_why`); a
  pinned design read from a member (`a_tool_that_runs_on_a_member_reads_the_designs_that_member_pins`); and `host`
  told that a call has run on a member (`host_is_told_that_a_call_has_run_on_the_member_it_was_aimed_at`);
- over HTTP, with room for two open designs, a hub of three members it may read and one it may not, a write in a
  member credited to the caller, and an import into a member that the next open finds by its new id
  (`crates/host/tests/over_http.rs`, `a_call_on_a_hub_is_aimed_and_a_read_runs_on_each_member_the_call_may_read`);
- and what the tests of the parts hold: the aims, the marks, the clock and the replies put together, in `hub`'s own;
  what of a call's facts goes with it to a member, in `crates/callpath/src/session.rs`; why no hub is served, in
  `crates/host/src/session.rs`; and, in `crates/host/src/local.rs`, that on a person's own machine `member` may name
  the one design and no other.

Built with a change's spread on 2026-12-22 (build 8, step 4), in `crates/host/tests/reflow2_hub_walk.rs`:

- which designs name one and which member none names, one design held at a time, a design not read, and the clock ended
  (`crates/hub/tests/alone/places.rs`); and a hub of three designs over HTTP, one with no place until it is recorded, or said
  to belong to nothing (`crates/host/tests/over_http.rs`,
  `a_design_of_a_hub_with_no_place_is_named_until_its_place_is_recorded`; 2026-12-27); and a hub on a person's own machine
  (`crates/host/tests/a_hub_on_one_machine.rs`; 2026-12-28);
- 72 calls of `propagate_from` that reflow2 0.105.0 answered over HTTP behind a stand-in for the gateway, on nine
  made-up designs, are answered alike, but for the differences interface 10, section 8, names, each counted: from
  the hub, a member and every design; two designs in a row and a circle; a design that refers only to one come to
  later; one the hub pins by an interface or as a part, which is not entered for it; one not readable, one not
  served, and a hub the list of the readable leaves out; a recorded change; `arriving_from` and `interfaces`; a
  change that reaches nothing; replies held to a size; and no hub served
  (`a_change_through_a_hub_reaches_what_it_reaches_in_reflow2`);
- each design's references are read once for a call, however often its reply is made and on every design it runs on,
  and one design is held at a time (`each_designs_references_are_read_once_and_each_is_walked_once`);
- a design not reached in time is named, under a clock a call aimed at one member has too, and the call's own design
  is answered whole (`a_design_the_walk_does_not_come_to_in_time_is_named`); one that cannot be opened now is a row
  that says why (`a_design_that_cannot_be_opened_now_is_a_row_that_says_why`);
- over HTTP, with one place beside the hub, the spread of a change in one member is carried into another and into
  the hub (`crates/host/tests/over_http.rs`,
  `a_call_on_a_hub_is_aimed_and_a_read_runs_on_each_member_the_call_may_read`).

Built with a premise another design holds on 2026-12-25, in `crates/host/tests/reflow2_premises_elsewhere.rs`:

- 185 calls that reflow2 0.105.0 answered on five made-up designs, over HTTP behind a stand-in for the gateway, with
  no gateway and on a person's own machine, are answered alike through the call path and over the protocol, but for
  two reports that count what is marked dropped;
- a design whose reasoning rests on no other is the only one found for a call on it; one whose reasoning does has each
  design it rests on found once; and one design is held at a time
  (`a_design_is_reached_only_where_a_claim_rests_on_it_and_once_for_a_call`);
- what one call read is not there for the next (`what_was_read_of_another_design_is_not_kept_past_the_call`);
- a design the caller may not read is not looked for, and reads as one that is not served does
  (`nothing_of_a_design_the_caller_may_not_read_is_said`).

Built with the first two tools on 2026-12-22 (build 8, step 2), in `crates/tools/tests/reflow2_pins.rs`: both tools,
and a search on a design with pins, answer as reflow2 0.105.0 answered 90 captured calls, on the same pinned designs,
but for the differences interface 10, section 8, names, and never hold two designs at once; what the finder does not
give is never read as unchanged; and the two clocks of section 5 are the ones each find is given. Over HTTP, behind a
stand-in for the gateway, a pinned design is read when the call lists it and not when it does not
(`crates/host/tests/over_http.rs`,
`a_pinned_design_is_read_when_the_gateway_lists_it_and_said_not_to_have_been_when_it_does_not`).

Built with the pins of a design on a person's own machine on 2026-12-22 (build 8, step 12):

- 214 calls reflow2 0.105.0 answered over stdio on made-up designs, made again on the program itself, started in a folder
  of its own, are answered alike, but for the differences interface 10, section 8, names, each counted
  (`crates/host/tests/reflow2_local_pins.rs`,
  `every_call_on_a_design_that_pins_others_is_answered_as_reflow2_answers_it`): every way of naming a pinned design,
  every kind of read of one, searches over all of them, writes refused; each state of a file, in all four tools that
  read one; links looked for as they are drawn; a file that changes, goes and comes back; and more pins than are read;
- 282 calls more on designs reflow2's own export saved both ways are answered alike, but that a baseline not
  taken is said (in the same file, `a_design_pinned_by_a_folder_of_one_file_for_each_record_is_answered_as_reflow2_answers_it`):
  the same calls with each design pinned by its file and by its folder, a design with the baselines reflow2 took of the
  folders, and each state of a folder;
- in the same file, what the program does where reflow2 has nothing to compare
  (`a_file_reflow2_would_read_or_wait_on_is_named_with_why_and_the_call_goes_on`), and that neither a file nor its folder
  is written to (`nothing_is_written_to_a_pinned_design_or_beside_it`);
- how long what was read is kept, and its bounds, in the tests of `crates/host/src/exports.rs`; and, hosted, that no path
  a pin names is opened (`crates/host/tests/over_http.rs`,
  `hosted_no_path_a_pin_names_is_ever_opened`).

Built with the finder on 2026-12-22, beside those points, in the tests of `crates/host/src/session.rs`:

- a found design is held until it is let go, and a hub needs one place under the limit for its members
  (`a_found_design_is_held_until_it_is_let_go_and_a_hub_needs_one_place_for_its_members`; rule 7);
- a find waits no longer than the call's clock or its stop signal, and with either ended opens nothing
  (`a_find_waits_no_longer_than_the_calls_clock_or_its_stop_signal`; rule 5);
- a tool of `hub` is handed read views, each held, with the call's stop signal
  (`a_tool_of_hub_is_handed_read_views_held_and_stopped_with_the_call`), and no other tool is handed the finder
  (`crates/tools/tests/through_tools_alone_and_proposals_apart.rs`,
  `every_served_tool_is_handed_only_what_its_access_says`);
- on a person's own machine what the caller lists gives the finder nothing
  (`on_a_persons_own_machine_what_a_caller_lists_gives_the_finder_nothing`; section 2).

## 10. The names in the code

Every name `hub` makes public, beside what it belongs to in this document. A test reads this section and fails
when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; added 2026-12-14).
A name that is not here is private to the module. Changing what `hub` offers means changing this table in the
same pull request.

The four tools (section 5), the finder (sections 2 and 3) and what `callpath` asks of `hub` (section 3) are built.

| What it belongs to | Names in `hub` |
|---|---|
| The finder: the asks of section 3, which `host` answers | `hub::finder::Finder` |
| The export files pins name, what one holds, and why one was not read (sections 3 and 5) | `hub::finder::Exports`, `hub::finder::Exported`, `hub::finder::Unread`, `hub::finder::NotALayout`, `hub::finder::Unread::state`, `hub::finder::Unread::words` |
| The designs one pins, on a person's own machine (section 3) | `hub::pins::Pins`, `hub::pins::Pins::of`, `hub::pins::Pins::named`, `hub::pins::Pins::as_members`, `hub::pins::Pinned`, `hub::pins::Pinned::readable`, `hub::pins::Pinned::not_searched` |
| A found design, held open until it is let go (section 3; rule 7) | `hub::finder::Held` |
| The hub and its members, those the caller may read and those they may not | `hub::finder::Members` |
| Why a design was not found, and its words (sections 3 and 6) | `hub::finder::NotFound`, `hub::finder::NotFound::words` |
| The empty finder, of a call that has reached no design (section 2) | `hub::finder::Alone` |
| The time a call across designs is allowed, and the clock of a call to every design (rule 5) | `hub::finder::CALL_TIME`, `hub::clock::Clock`, `hub::clock::Clock::start`, `hub::clock::Clock::allowing`, `hub::clock::Clock::ends`, `hub::clock::Clock::spent` |
| Where a call is aimed (section 3): the argument's name; the argument as sent; the marks taken off the arguments, and what they named, with the one argument whose names carry marks too (added 2026-12-28); what of the tool matters; and the aim | `hub::aim::MEMBER`, `hub::aim::AS_READ`, `hub::aim::member_sent`, `hub::aim::take_marks_off`, `hub::aim::Named`, `hub::aim::Asked`, `hub::aim::aim`, `hub::aim::Aim` |
| Where a call is aimed on a design that pins others, and what it is told when the one it was aimed at was not read (section 3) | `hub::aim::aim_at_pins`, `hub::aim::AimAtPins`, `hub::aim::pinned_not_read` |
| What a call is told where there is no hub, and where one is not served (section 6) | `hub::aim::no_hub`, `hub::aim::hub_not_served`, `hub::aim::alone` |
| The marks on a member's reply, and the notes on it (section 3) | `hub::together::Its`, `hub::together::Its::new`, `hub::together::Its::mark`, `hub::together::Its::mark_words`, `hub::together::ran_on`, `hub::together::read_from_its_export`, `hub::together::held_to` |
| The replies of every design put together (section 3), and what a search through a hub says of `tracked_designs` | `hub::together::Answers`, `hub::together::Answers::new`, `hub::together::Answers::answered`, `hub::together::Answers::not_reached`, `hub::together::Answers::by_design`, `hub::together::Answers::merged_search`, `hub::together::Answers::over_pins`, `hub::together::Answers::search_sentence`, `hub::together::Part`, `hub::together::TRACKED_DESIGNS` |
| What a design's reasoning rests on elsewhere (section 3): what is asked of an open design, which `tools` answers; what a write names of other designs; what one call has read, how long that may take, and the reading of it for the design the call came to and for one the finder gave | `hub::far::AnswersForOthers`, `hub::far::FarEnds`, `hub::far::far_ends_of_a_call`, `hub::far::NamedElsewhere`, `hub::far::NamedElsewhere::in_arguments`, `hub::far::far_ends_of_a_write`, `hub::far::known`, `hub::far::Until`, `hub::far::read_for_the_one_here`, `hub::far::read_for_one_held` |
| How the designs a call may read stand to one another (section 3): the reading and how long it may take; what is asked of an open design, which `tools` answers; what each design says, and the reading of it; a design that names another; and what is made of them | `hub::place::places`, `hub::place::PLACES_TIME`, `hub::place::SaysOfOthers`, `hub::place::Says`, `hub::place::says`, `hub::place::Names`, `hub::place::Places`, `hub::place::Places::named_by`, `hub::place::Places::is_a_part_elsewhere`, `hub::place::Places::not_placed`, `hub::place::Places::is_partial` |
| What is open in a hub's designs (section 3): the reading and how long it may take; what was read, with a design's own; and what is kept of a design as it is closed | `hub::place::open_across`, `hub::place::OPEN_TIME`, `hub::place::OpenAcross`, `hub::place::OpenIn`, `hub::place::says_as_it_closes` |
| What ties a hub's designs together (section 3; 2027-01-01): the reading; the pairs, what ties each and what either says of the other; the most designs a record names before it is a list, and how many records a pair names | `hub::tied::tied`, `hub::tied::Tied`, `hub::tied::Pair`, `hub::tied::Tie`, `hub::tied::Said`, `hub::tied::A_LIST`, `hub::tied::NAMED` |
| What a design's records name of other designs (the same): a record and what it names, of an open design and of the records of an export; and which records are a design's own work | `hub::names_others::NamesOthers`, `hub::names_others::of_the_design`, `hub::names_others::of_the_records`, `hub::names_others::is_its_own_work` |
| What a page is drawn from (section 3; 2026-12-28): the reading; each design with the row it stands in; what was read of one, or why it was not; and what a pin says | `hub::picture::picture`, `hub::picture::Picture`, `hub::picture::Shown`, `hub::picture::Read`, `hub::picture::Pinned`, `hub::place::Stands` |
| What another design holds already (section 3; 2026-12-28): the reading and how long it may take; what is asked of an open design, which `tools` answers; and what the others answered | `hub::twice::held_elsewhere`, `hub::twice::TWICE_TIME`, `hub::twice::HoldsAlike`, `hub::twice::HeldElsewhere`, `hub::twice::HeldIn` |
| What a pin leaves unsaid of how its design stands to this one (section 5), for `loop_status`' `members_unlinked` | `hub::pins::unlinked` |
| A change's spread carried on (section 3; rule 11): the walks of a call, and one carried on; what is asked of an open design, which `tools` answers; a walk of one design; that walk with what it was carried into, which the tool's handler is handed; and each design's entry | `hub::walk::walks_of_a_call`, `hub::walk::Walks`, `hub::walk::carry_on`, `hub::walk::Walkable`, `hub::walk::Reached`, `hub::walk::Carried`, `hub::walk::Carried::starting`, `hub::walk::Across`, `hub::walk::Entry` |
| `external_dependency`: what it is given, what it wrote, and whether it took the fingerprint (section 5) | `hub::pins::external_dependency`, `hub::pins::ExternalDependency`, `hub::pins::Declaration`, `hub::pins::Baseline` |
| What `hub` is handed for the two (section 8): what a design keeps of others, how a pin is written, and how a fingerprint is worked out | `hub::pins::KeptOfOthers`, `hub::pins::Declares`, `hub::pins::Fingerprints` |
| `upstream_status`: what it answers, its findings, how each pinned design stands to this one, and what the pass had no room for (section 5) | `hub::pins::upstream_status`, `hub::pins::UpstreamReport`, `hub::pins::UpstreamFinding`, `hub::pins::MemberRelation`, `hub::pins::NotRead` |
| The pinned designs a search did not look in, where each could be read, and the sentence beside them (rule 9) | `hub::pins::not_searched`, `hub::pins::not_searched_note`, `hub::pins::NotSearched`, `hub::pins::ReadAt` |
| A write's links into a pinned design that name no record there (section 5) | `hub::pins::links_to_nothing` |
| `receive_from_design`: what it is given and what it answers (section 5) | `hub::flowdown::receive_from_design`, `hub::flowdown::ReceiveFromDesign`, `hub::flowdown::Received` |
| `send_to_design`: what it is given and what it answers (section 5) | `hub::flowdown::send_to_design`, `hub::flowdown::SendToDesign`, `hub::flowdown::Sent` |
| Which handing over it is: a requirement moved, a piece of one, or what a decision makes the receiver do (section 5) | `hub::flowdown::Handoff` |
| How the units of `kinds` write a hand-off, received and sent, handed in for the two (section 8) | `hub::flowdown::Receives`, `hub::flowdown::Sends`, `hub::flowdown::SentFrom` |

## 11. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
hub::aim::aim(asked: &Asked<'_>, member: Option<&str>, named: &Named, members: &Members) -> Result<Aim, String>
hub::aim::aim_at_pins(asked: &Asked<'_>, member: Option<&str>, named: &Named, pins: &Pins) -> Result<AimAtPins, String>
hub::aim::alone(here: &str, why: &str) -> String
hub::aim::hub_not_served(member: &str, why: &str) -> String
hub::aim::member_sent(sent: Option<Value>) -> Result<Option<String>, String>
hub::aim::no_hub(tool: &str) -> String
hub::aim::pinned_not_read(tool: &str, design: &str, state: &str, why: &str) -> String
hub::aim::take_marks_off(arguments: &mut Map<String, Value>, members: &Members) -> Named
hub::clock::Clock::allowing(self, allowed: Duration) -> Self
hub::clock::Clock::ends(&self) -> Instant
hub::clock::Clock::spent(&self) -> bool
hub::clock::Clock::start(arrived: Instant, asked_ms: Option<u64>) -> Self
hub::far::AnswersForOthers::read_for_another(&self, view: &Self::View, records: &[String]) -> Result<Vec<FarReading>, ChecksError>
hub::far::AnswersForOthers::references(&self, view: &Self::View) -> Result<Arc<Vec<Reference>>, ChecksError>
hub::far::AnswersForOthers::stands_for(&self, view: &Self::View, id: &str) -> Result<Option<(String, String)>, GraphError>
hub::far::AnswersForOthers::view(&self, stop: StopSignal, beside: Option<Beside>) -> Self::View
hub::far::NamedElsewhere::in_arguments(args: &Map<String, Value>) -> Self
hub::far::far_ends_of_a_call<D>(finder: &dyn Finder<D>) -> FarEnds<'_, D>
hub::far::far_ends_of_a_write<D>(finder: &dyn Finder<D>, named: NamedElsewhere) -> FarEnds<'_, D>
hub::far::known<D: AnswersForOthers>(far: &FarEnds<'_, D>, id: &str) -> Option<Beside>
hub::far::read_for_one_held<D: AnswersForOthers>(far: &mut FarEnds<'_, D>, id: &str, held: Box<dyn Held<D>>, until: &Until) -> Result<Box<dyn Held<D>>, NotFound>
hub::far::read_for_the_one_here<D: AnswersForOthers>(far: &mut FarEnds<'_, D>, id: &str, design: &D, until: &Until) -> Result<Option<Beside>, NotFound>
hub::finder::Exports::in_its_own_folder(&self, path: &str) -> Vec<String>
hub::finder::Exports::read(&self, path: &str) -> Result<Arc<Exported>, Unread>
hub::finder::Finder::exports(&self) -> Option<&dyn Exports>
hub::finder::Finder::find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<D>>, NotFound>
hub::finder::Finder::is_here(&self, id: &str) -> bool
hub::finder::Finder::may_read(&self, id: &str) -> Option<bool>
hub::finder::Finder::members(&self) -> Option<Members>
hub::finder::Finder::pins(&self) -> Option<Result<Pins, String>>
hub::finder::Finder::readable(&self) -> Option<Vec<String>>
hub::finder::Finder::said_when_closed(&self, id: &str) -> Option<Says>
hub::finder::Held::design(&self) -> &D
hub::finder::Held::follow_the_record(&self) -> Result<(), String>
hub::finder::NotFound::words(&self) -> &str
hub::finder::Unread::state(&self) -> &'static str
hub::finder::Unread::words(&self, path: &str) -> String
hub::flowdown::receive_from_design<B>(batch: &mut B, this_design: &str, receive: Receives<B>, args: ReceiveFromDesign) -> Result<Received, Refused>
hub::flowdown::send_to_design<B>(batch: &mut B, this_design: &str, units: &SentFrom<B>, args: SendToDesign) -> Result<Sent, Refused>
hub::names_others::is_its_own_work(record_type: &str, id: &str) -> bool
hub::names_others::of_the_design(view: &dyn Reader, here: &BTreeMap<String, String>, pins: &[Pin], until: checks::Until) -> Result<Vec<NamesOthers>, ChecksError>
hub::names_others::of_the_records<'a>(records: impl Iterator<Item = (&'a str, &'a str, &'a Properties)>, ids: &BTreeSet<String>, pins: &[Pin], links: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<NamesOthers>
hub::pins::Pinned::not_searched(&self, state: &'static str, why: String) -> NotSearched
hub::picture::picture<D: SaysOfOthers>(finder: &dyn Finder<D>, here: &str, standing: bool, until: &Until) -> Result<Picture, String>
hub::pins::Pinned::readable(&self, exports: &dyn Exports) -> Result<&str, NotFound>
hub::pins::Pins::as_members(&self) -> Members
hub::pins::Pins::named(&self, id: &str) -> Option<&Pinned>
hub::pins::Pins::of(here: String, pins: Vec<Pin>) -> Self
hub::pins::external_dependency<D: Reader, B>(batch: &mut B, pins: Vec<Pin>, others: &dyn Finder<D>, fingerprint: Fingerprints<D>, declare: Declares<B>, args: ExternalDependency) -> Result<Declaration, Refused>
hub::pins::links_to_nothing<'a>(pins: impl FnOnce() -> Result<Vec<Pin>, GraphError>, exports: &dyn Exports, argument: impl Fn(&str) -> Option<&'a serde_json::Value>) -> Result<Option<String>, GraphError>
hub::pins::not_searched(pins: Vec<Pin>, is_there: impl Fn(&str) -> Option<bool>) -> Vec<NotSearched>
hub::pins::not_searched_note(count: usize, through_a_hub: bool) -> String
hub::pins::unlinked(pins: &[Pin], interfaces_not_here: &BTreeMap<String, Vec<String>>) -> Vec<String>
hub::pins::upstream_status<D: Reader>(kept: KeptOfOthers, others: &dyn Finder<D>, fingerprint: Fingerprints<D>, arrived: Instant) -> Result<UpstreamReport, GraphError>
hub::place::Places::is_a_part_elsewhere(&self, design: &str, but: &str) -> bool
hub::place::Places::is_partial(&self, here: &str) -> bool
hub::place::Places::named_by(&self, design: &str) -> Vec<Names<'_>>
hub::place::Places::not_placed(&self, here: &str) -> Vec<&Says>
hub::place::SaysOfOthers::accepted(&self, view: &Self::View, id: &str) -> Result<bool, ChecksError>
hub::place::SaysOfOthers::called(&self) -> String
hub::place::SaysOfOthers::drawn(&self, view: &Self::View) -> Result<Drawn, ChecksError>
hub::place::SaysOfOthers::open_now(&self, view: &Self::View) -> Result<OpenNow, ChecksError>
hub::place::SaysOfOthers::pins_of(&self, view: &Self::View) -> Result<Vec<Pin>, GraphError>
hub::place::SaysOfOthers::records(&self, view: &Self::View) -> Result<BTreeMap<String, String>, ChecksError>
hub::place::SaysOfOthers::stands(&self, view: &Self::View, until: checks::Until) -> Result<Stands, ChecksError>
hub::place::open_across<D: SaysOfOthers>(finder: &dyn Finder<D>, until: &Until) -> Option<OpenAcross>
hub::place::places<D: SaysOfOthers>(finder: &dyn Finder<D>, here: &str, until: &Until) -> Option<Places>
hub::place::says<D: SaysOfOthers>(design: &D, view: &D::View, id: &str) -> Result<Says, ChecksError>
hub::place::says_as_it_closes<D: SaysOfOthers>(design: &D, view: &D::View, id: &str) -> Result<Says, ChecksError>
hub::tied::tied<D: SaysOfOthers>(finder: &dyn Finder<D>, here: &str, until: &Until) -> Option<Tied>
hub::together::Answers::answered(&mut self, design: &str, part: Part)
hub::together::Answers::by_design(self) -> (Value, String)
hub::together::Answers::merged_search(&self, tracked: Option<&str>) -> Value
hub::together::Answers::new(tool: &'a str, members: &'a Members, clock: Clock) -> Self
hub::together::Answers::not_reached(&mut self, design: &str, begun: bool)
hub::together::Answers::over_pins(&self, pins: &Pins, searched: &[&Pinned], unsearched: Vec<NotSearched>) -> (Value, String)
hub::together::Answers::search_sentence(&self, reply: &Value) -> String
hub::together::Its::mark(&mut self, reply: &mut Value)
hub::together::Its::mark_words(&mut self, words: &str) -> String
hub::together::Its::new(member: &'a str, view: &'a dyn Reader, passed: &'a BTreeSet<String>) -> Self
hub::together::held_to(note: &str, size: usize, asked: usize) -> String
hub::together::ran_on(member: &str) -> String
hub::together::read_from_its_export(design: &str, path: &str) -> String
hub::twice::HoldsAlike::held_alike(&self, view: &Self::View, from: &str, written: &[Written]) -> Result<Vec<HeldAlike>, String>
hub::twice::held_elsewhere<D: HoldsAlike>(finder: &dyn Finder<D>, here: &str, of: &str, written: &[Written], until: &Until) -> HeldElsewhere
hub::walk::Carried::starting(from: Reached) -> Self
hub::walk::Walkable::kept_references(&self, view: &Self::View) -> Result<Vec<Reference>, GraphError>
hub::walk::Walkable::walk(&self, view: &Self::View, seeds: &[String], max_depth: usize) -> Result<Reached, ChecksError>
hub::walk::carry_on<D: Walkable>(walks: &mut Walks<'_, D>, far: &mut FarEnds<'_, D>, start: &mut Carried)
hub::walk::walks_of_a_call<D>(finder: &dyn Finder<D>, clock: Clock, stop: StopSignal) -> Option<Walks<'_, D>>
```
