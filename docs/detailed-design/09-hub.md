# Detailed design 9: `hub`

**Status: agreed by the owner on 2026-12-05** ("Yes, I agree with the six choices and five changes", to every
recommendation of section 4 and the changes of section 9). It is the ninth of the thirteen detailed designs
([the order](README.md)). It says how `hub` keeps [interface 8 (find a design by its id)](../interfaces/08-find-a-design-by-its-id.md),
on top of `graph`, `kinds`, `checks` and `exchange` as their detailed designs ([3](03-graph.md), [6](06-kinds.md),
[7](07-checks.md), [8](08-exchange.md)) were agreed.

**Built:** `hub` holds code, since build 4 of 8.

`hub` holds the two writes of intent handed between designs (`flowdown.rs`) and, built on 2026-12-22, the finder's
shape (`finder.rs`; build 8, step 1), the pins (`pins.rs`; step 2), where a call on a hub is aimed, its clock and
its replies put together (`aim.rs`, `clock.rs`, `together.rs`; step 3), and a change's spread carried from one
design into the others (`walk.rs`; step 4). Since 2026-12-25 it also reads what a design's reasoning rests on in others
(`far.rs`), and since 2026-12-27 how the designs a call may read stand to one another (`place.rs`), and since 2026-12-28 what a page of them is drawn from (`picture.rs`). Since step 12 of the same day `pins.rs`, `aim.rs` and `together.rs` also
hold what a design that pins others does on a person's own machine (section 3, "A design that pins others").

It is built on those documents; on the `hub` entry of the [module list](../modules.md); and on reflow2 0.105.0's
source, read for this document: the handlers of `external_dependency`, `upstream_status`, `receive_from_design`
and `send_to_design` (`reflow2-mcp/src/tools/built.rs`, `capture.rs`), `upstream.rs`, `service/view.rs` (the hub
view: aiming, routing, putting replies together, the merged search), `service/far.rs` (carrying a change's spread
into other designs, and reading a premise held in one), and the library files `depends.rs`, `flowdown.rs` and `crosslink.rs`.

## 1. What `hub` is for

Working across designs: saying where a call on a hub is aimed and putting the replies together; the four tools
that record and check how one design stands to another; carrying a change's spread from one member to the next.
It reaches another design only through the finder `host` provides, and makes no network call and reads no file
(interface 8, rule 1): an export file a pin names is `host`'s to open, behind the finder.

It provides interface 8. It uses `graph`, `kinds` (its two writes), `checks` (`propagate_from` on a member) and
`exchange` (the content fingerprint).

**What it uses is handed to it** (since 2026-12-26, when it became a module tested alone; section 8). By the owner's rule
of 2026-12-15, plain data goes in wherever it fits, and a trait only where a module must read as it goes:

| What `hub` needs | How it comes | From |
|---|---|---|
| this design's pins, references, and what was received and sent | as plain data, read before the call (`KeptOfOthers`, or the pins alone) | the handler in `tools`, which has `kinds` read them; `callpath` and `host` ask `tools` for the pins |
| to write a pin, or a hand-off received or sent | the function that does it (`Declares`, `Receives`, `SentFrom`), and the batch as something `hub` passes on and cannot look into | the handler, from the units of `kinds` |
| a found design's fingerprint | the function that works it out (`Fingerprints`) | the handler, from `exchange` |
| a found design's records | any reader (`graph::Reader`) | the finder |
| an open design, for a walk, for what another rests on or for what it says of others | the traits `Walkable`, `AnswersForOthers` and `SaysOfOthers`, since what is read depends on what was found | `tools` |

So the source of `hub` names no store, no view, no batch and no function of `kinds`, `checks` or `exchange` that reads or
writes a design; what it names of them is values, and rules of their arguments alone.

## 2. Its parts

One crate, `hub`.

| File | Holds | Drawn from |
|---|---|---|
| `finder.rs` | the finder's shape, declared here and supplied by `host` (decided 2026-12-02) | — |
| `aim.rs` | where a call is aimed: a `member` argument; an id that starts with a member's id and a colon; the tools that never leave the hub; a write naming no member stays on the hub; a read goes to every readable member; refusals | `service/view.rs` `aim`, `take_member`, `NOT_VIEWED` |
| `clock.rs` | the one clock of a call to every design, and of a change's spread: when it ends, and what the reply says of it (added 2026-12-22, build 8, step 3) | `time_budget.rs` `ViewBudget` |
| `together.rs` | putting the replies together: each id a member holds marked with its design (reflow2's rules for which fields are marked); a call to every member listed by design, with those not reached and why; the merged search (choice H5) | `service/view.rs` `prefix_reply`, `merged_search_payload` |
| `pins.rs` | `external_dependency` and `upstream_status`: the baseline, the findings; and the pinned designs a search did not look in. The pin record itself is written and read by `kinds` (its `common/pin.rs`) | `depends.rs`, `upstream.rs`, `crosslink.rs` |
| `flowdown.rs` | `receive_from_design` and `send_to_design`, through the functions of `kinds` it is handed (choice H1): which unit writes a hand-off | `flowdown.rs`, `crosslink.rs` |
| `picture.rs` | what a page of a design and those it pins is drawn from: which are read, what was read of each or why not, and the row each stands in (added 2026-12-28) | none: reflow2 0.105.0 has none of it |
| `twice.rs` | what the hub's other designs hold already of what a write made: which are asked, on what clock, and what they answered; what that asks of an open design, as a trait `tools` answers (added 2026-12-28) | none: reflow2 0.105.0 has none of it |
| `walk.rs` | carrying `propagate_from`'s spread into the hub's designs a change reaches (choice H2): which are entered, from where, and in what order; what a walk asks of an open design, as a trait `tools` answers | `service/far.rs` `walk_on`; reflow2-core `far.rs` `references_into` |
| `place.rs` | how the designs a call may read stand to one another, as their pins say it: who names a design, and which member of a hub none names; what that asks of an open design, as a trait `tools` answers (added 2026-12-27) | none: reflow2 0.105.0 has none of it |
| `names_others.rs` | what the records of one design name of other designs, by a pull request, an id or a link, read of an open design and of an export by one rule (added 2027-01-01) | none: reflow2 0.105.0 has none of it |
| `tied.rs` | which designs of a hub the records tie together, and by what: whose each name is, the adding up, and what either design says of the other (added 2027-01-01) | none: reflow2 0.105.0 has none of it |

```mermaid
flowchart TB
  cp["callpath: runs the tool on each design named"]
  tl["tools: the four handlers, and an open design"]
  subgraph hb["hub"]
    aim["aim.rs"]
    clock["clock.rs"]
    tog["together.rs"]
    pins["pins.rs"]
    flow["flowdown.rs"]
    walk["walk.rs"]
    place["place.rs"]
    tied["tied.rs"]
    names["names_others.rs"]
  end
  finder["the finder, from host"]
  kd["kinds: the writes, and what a design keeps of others"]
  ck["checks: a walk of one design"]
  ex["exchange: a design's content fingerprint"]
  cp --> aim
  cp --> clock
  tog --> clock
  cp --> tog
  tl --> pins
  tl --> flow
  cp --> walk
  cp --> place
  cp --> tied
  tied --> names
  tied --> finder
  tl --> walk
  tl --> place
  aim --> finder
  pins --> finder
  walk --> finder
  place --> finder
  tl -- "hands over what each does" --> kd
  tl -- "the same" --> ex
  tl -- "the same" --> ck
  walk --> clock
  walk --> tog
```

## 3. How each ask is carried out

### The finder

Built on 2026-12-22 (build 8, step 1), in `finder.rs`. `Finder<D>` is the three asks of interface 8, section 3, as a
trait: `members`, `find` and `is_here` (with `may_read`, `pins`, `exports` and `readable` since). `D` is what a found design is, and there are two, since `hub` may not name
the open design `tools` puts together:

- **`Finder` of an open design**, which `host` supplies and `callpath` holds. `aim.rs` needs only `members` and
  `is_here`, so it takes a finder of any `D`; `callpath` finds the design and runs the stages on it.
- **`Finder` of a read view** (`graph::View`), which the tools of `hub` are handed. `pins.rs` takes this one, as a finder
  of any reader: it has the view's fingerprint worked out, and reads a far record through it (choice H4).

`find` is a plain function that waits: `host` opens a design on tasks of its own and does the waiting on the call's
thread. It is given when the call's clock ends, so a call across members never waits past it for one that opens
slowly (choices H2 and H3). What it answers holds the design open until it is dropped, so holding one member at a
time (choice H3) is letting go of one answer before asking for the next. A write that asks while its batch is open
keeps every other writer of its design waiting for as long as the other design takes to open, so
`external_dependency` gives its find a clock: five seconds, half of what another write waits for its turn
([detailed design 12](12-callpath.md), choice P1), counted from the ask and not from when the call arrived, since the
call may have waited for its own turn.

`Alone` is the empty finder, of a call that has reached no design.

Two asks were added on 2026-12-22 (build 8, step 12) for a person's own machine, each answered with nothing hosted:
`pins`, the designs one pins, which stage 1 needs before it can say where a call is aimed; and `exports`, the export
files by their paths. A found design comes through `find` as a hub's member does, so the tools of `hub`, the marks and
the stages needed nothing new. `exports` is beside it because a found design is an import of its file and a watch is of
the file itself: an import fills in defaults and leaves out a link to nothing, which would make a file nobody touched
read as moved; a file an import refuses is still watched; and a pin is watched at its own path, whatever design is
there, which no id can ask for.

### Where a call is aimed, and the replies put together

reflow2's rules, in its order: a `member` argument first (the hub's own id answers on the hub alone, with a
note; a design that is not a readable member is refused; a second member named in the arguments is refused);
then an id anywhere in the arguments that starts with a member's id and a colon; then the tools that never leave
the hub (interface 8, rule 8); then a write, which stays on the hub; then a read, which goes to the hub and each
readable member in the order the host names them, one after another, under one clock (25 seconds unless the tool
is given a time). Members not reached in time are named, and the reply is still given. Ids in a member's reply are
marked with its design by reflow2's rules: fields named `id`, ending `_id` or `_ids`, the ends of link sentences,
and a value that is an id the member holds or the call passed; never a design's own id, a name or prose.

Built on 2026-12-22 (build 8, step 3), in `aim.rs`, `clock.rs` and `together.rs`. `hub` may not name a tool's entry
or the protocol's types, so `callpath` hands it what matters of the tool (`Asked`: its name, whether it writes,
whether it stays on the hub) and each design's answer as data, words or a refusal (`Part`), and turns what it puts
together into the protocol's reply. The marks are taken off the arguments in the one walk that finds which members
they name: a call that names two is refused, so it does not matter that both are off. Which of the 76 stay on the
hub was compared, on the same day, with reflow2's own list (`NOT_VIEWED`): 13 of its 31 are among the 76, and no
tool that reads and names another design itself is left out, which reflow2's own test asks of its list.
`upstream_status`, which asks the finder, is not on the list and runs on every design, as in reflow2. An id is
looked up in the member's view once for a reply, and a merged search keeps each design's own order among its equal
scores, and the order the designs were asked in between designs.

### `external_dependency`

Writes the pin record as reflow2 does: the dependency's name, version, source, components, features, the design
it names, how it stands to this one (`part_of` or `uses`, and the interfaces a `uses` crosses), and a link to it
from the project. A re-declaration keeps what it leaves out, as in reflow2. A watch target is recorded with the
fingerprint taken when it is declared, worked out by `exchange` from a read view of the pinned design given by
the finder (choice H4). A design the finder does not give is recorded with "not reached", and where it could be
read. Hosted, a `design_export` path is refused in reflow2's words.

Built on 2026-12-22 (build 8, step 2). The record is written by `kinds` (`common/pin.rs`), since `hub` writes none of
its own; the handler hands `hub` that function, with the pins as they stand in the batch (since 2026-12-26). What a declaration may not say is asked before another design is looked for. The reply's `address_baseline`
is reflow2's, taken or not; not taken, its state is `not_observed`, with the finder's words. On a person's own machine
a `design_export` path is recorded and not read, and the reply says so in `export_baseline`, a field reflow2 has no
need of, since it reads the file there. As in reflow2, a declaration made again while the design cannot be reached
drops the fingerprint it held, the reply's `revision` names what went, and a snapshot keeps it.

**A pin already here needs only its `id`** (2026-12-31; reported from use, F-006). `name`, `source` and `version` are
kept when left out, as all else is, and the fingerprint is taken again. For an id that is no pin yet, what is missing is
named and nothing is looked for. The day is dropped with a fingerprint that moved unless the call gives one, since
flo2-core takes no clock. The generic writers refuse to change a fingerprint: the rule is `kinds`'
(`fingerprint_by_hand` in `common/pin.rs`), asked by `create_node`, `create_nodes` and `replace_text`.

### `upstream_status`

For each pinned design, the finder is asked for it, until the call's time is over (at most 16 until 2026-12-28, as in
reflow2). If it gives it, its fingerprint
is worked out from a read view and compared with the one kept; each reference to a record in it is checked
against that view, so a far end that has gone is found whether the pin was by file or by address (more than
reflow2 can do for a pin by address). If the finder does not give it, the finding says it was not reached and
where it could be read. reflow2's findings and their names are kept; the kept fingerprint is never moved by this
tool.

Built on 2026-12-22 (build 8, step 2). The finding for a design not reached is `not_observed`, reflow2's own for
something nobody could look at, with the finder's words after reflow2's sentence, which names the place. Five of
reflow2's findings are never given: `missing`, `unreadable`, `unreachable` and `refused` say what a file or a server
answered, and here every one of them is `not_observed` with why; and `graph_id_mismatch` cannot be, since a design
is found by the id the pin names. A pin that names a design and nowhere to watch it stays `not_watched`, as in
reflow2: it holds no fingerprint, so reading the design would settle nothing.

**All of them, by time and not by count** (2026-12-28). The clock is asked before each design and the design it ends
before is named in `not_read`; `callpath` does the same in a search over the pinned designs. The reading of one
export is not cut short, so a pass may go over by one. What was read is kept by a program that stays open ([detailed
design 13](13-host.md), "The designs a design pins"), so there the next pass goes further.

**A path of another machine** (2026-12-28). When nothing is at a path from the root of the disk, `pins.rs` asks the
finder's `exports` where the end of that path names something in the design's own folder, longest end first, and
reads what each holds: the first that is an export of the pinned design is named in the finding, in a declaration's
note, and in the refusal of a call aimed at it. It is offered and not read in the other's place.

**On a person's own machine** (built on 2026-12-22, build 8, step 12) both tools look at the export file the pin names,
by its path and not by an id, through the finder's `exports`; the export may be a folder of one file for each record and
link, which is `host`'s to read, and why one was not read is said here (`NotALayout`), in reflow2's words. The
fingerprint is the hash `exchange` works out from the document. `missing`, `unreadable` and `graph_id_mismatch` are given there, in reflow2's words; the first two are counted
with `not_observed` in the note, as reflow2 counts them. A pin at a server is `not_observed`. A baseline not taken of a
file is said in `export_baseline`, with its state. The declaration reads the file inside its batch, as it finds a design
there; another writer waits for that read, which is of one file and no import.

### A design that pins others

Built on 2026-12-22 (build 8, step 12), for a person's own machine. `Pins` is what a design pins, each design once, by
the first pin that names it (reflow2's `pins_of`); `Pinned::readable` says whether a pin's export can be read as that
design, or reflow2's state and why (its `read_document`); `aim_at_pins` says where a call that names one is aimed (its
`serve`); `Answers::over_pins` is the reply to a search over them (its `search`), made of the merged search of a hub's
view; and `links_to_nothing` is the look at a write's links into pinned designs (its
`far_nodes_not_in_their_export`), which `callpath` asks before the batch opens. The marks are a hub's: `take_marks_off`
with the pinned designs' ids, and `Its` on what comes back.

### The designs a search did not look in

Built on 2026-12-22 (build 8, step 2). `not_searched` names every design this one pins, on every search and not only
when `tracked_designs` is asked, with where it could be read and why it was not searched, in reflow2's words. The
handler of `search_design` asks it, since the search reads this design alone, and tells it whether an export file is
there: `hub` touches no file, and hosted nobody looks.

### `receive_from_design` and `send_to_design`

reflow2's writes, made by functions of the requirement and decision units of `kinds` (choice H1): the reference
record `xref:<design>:<record>`, the proposed requirement with where it came from, the link for a piece or a
derived requirement, the author or approver link. `send_to_design` with `moved` needs the owner's signature and
refuses a requirement still satisfied here, as in reflow2. Neither reads the other design, as in reflow2; the two
are called in the two designs, one after the other, and are not one write (interface 8, rule 4).

### Carrying a change's spread into other members

After `propagate_from`'s walk of one design of a hub, `hub` looks for the hub's other designs that keep a reference
into what the walk reached, and has the walk go on from those references in each, once for each design, as reflow2
does. The radii are marked with their designs and listed under `across_designs`. Choice H2 sets how the designs are
held while it runs.

Built on 2026-12-22 (build 8, step 4), in `walk.rs`. The rules a client sees are interface 8's (section 3, "A
change's spread carried on"; rule 11).

- **`callpath` carries it, and no handler is handed a way to another design for it.** `propagate_from` is a tool of
  `checks`, not one of the four that are handed the finder, and the finder those four are handed gives read views,
  while the ranking of a walk's rows is a result `views` keeps for an open design. The finder that gives open
  designs is `callpath`'s. So `callpath` has the walk of the call's own design made (`tools`' `set_out`), lets that
  design go, asks `carry_on` here for the rest, and hands the handler what came of it (`Carried`), in a kind of
  handler of its own (`Handler::ReadsCarried`). The handler puts it on the reply before the reply is held to its
  size, as reflow2 does: that is why the walk is carried on before the handler and not after it.
- **`hub` may not name the open design, nor `views`.** What it asks of a design is the trait `Walkable`: a view, the
  references it keeps, and the walk from some seeds, with the open increments that walk reaches. `tools`, which puts an
  open design together, answers it with the walk of `checks` and the results kept for that design, and with the
  references as `kinds` reads them. So the module list stands as it is: `hub` uses `checks` for what a walk answers,
  `kinds` for the references a design keeps, and `graph`. What a view is, is the answering design's own type
  (`AnswersForOthers::View`), so a test answers with a stand-in reader (since 2026-12-26).
- **A reply made again walks nothing again.** The walk made before is the one the reply is made from, so when a reply
  is asked for again to fit its size, neither this design nor another is walked a second time.
- **What is reached** is each seed, held or not, and each record the radius lists. With them go the steps and the
  conclusions the evaluator follows past the depth, as in reflow2 (since 2026-12-24).
- **What could not be read** is a row for each design the walk came from, as in reflow2. In a call on every design
  it is asked for again by the walk that sets out from the next one; the references already read are kept for all of
  them.
- **What was not reached in time** stands beside `across_designs` and not in it, under the names a read of every
  design has for it (`not_reached`, `time_budget`), since the rows of `across_designs` give way to the size of a
  reply and carry no id to be named by when they do.

**What it costs.** The walk of each design entered, which has the 5 seconds of `propagate_from` as its limit on a
design of the everyday size ([docs/checks.md](../checks.md), section 5), nearly all of it the centrality measure the
first time; for each design not entered, one read of its references by the index of a Resource's type; and for a
design that is not open, its opening. Measured on 2026-12-22 on made-up designs: 12.1 seconds over the hub and five
more of the everyday size the first time, and 0.02 again; sixty designs of 1,000 records asked and none entered,
0.01.

### How the designs a call may read stand to one another

Built on 2026-12-27, in `place.rs`, for `loop_status`' field `stands_to_others`. The rules a client sees are interface 8's
(section 3) and interface 10's (section 11).

- **The same three modules as a walk, for the same reason.** The finder that gives open designs is `callpath`'s, so it has
  the designs read (`places`) and hands the handler plain data (`Places`), in a kind of handler of its own
  (`Handler::ReadsPlaced`). What is asked of an open design is the trait `SaysOfOthers`: its name, its pins, and whether a
  finding was accepted in it. `tools` answers it.
- **What is made of the pins is `hub`'s**: who names a design, which member has no place, and whether what was read could be
  all. `tools` makes the words of the reply, and the id of the answer "it belongs to nothing" is `checks`'
  (`belongs_to_nothing_id`), beside the ids of the findings, since it is accepted as one is.
- **An open design is read on every call; what a closed one said is kept** (`Finder::said_when_closed`, which `host`
  answers; [detailed design 13](13-host.md), section 3). First built with nothing kept, on a measure of walks through one
  hub. On flo2.io a caller may read about 98 designs, and 64 are held open at once: at a design's own address each call
  closed the designs the next one needed and opened them all again, 3.5 and 5.5 seconds where the call had taken 0.2 to 0.4
  (its log, 27 December 2026). A register of what open designs say would be right only until one is written to. What a
  closed one said cannot change while it is closed, and its files show whether another program wrote to it.
- **On a person's own machine** (added 2026-12-28) no other design is opened for it. The export of each design the hub pins is read
  as `upstream_status` reads it, and `Exported` holds its pins beside its id, its fingerprint and the ids of its records. The
  design the call came to is found by its id like any other, from what is open.
- **The hub itself is always read**, since what a person answered in it is asked too, and that is no pin.
- **What is open in each design is a second pass** (`open_across`, added 2026-12-28, for `open_now` of `loop_status`), run when
  the call is of the hub itself or of every design. It could have been read with the pins, in one opening of each design. It takes many times as
  long, and one clock over both would leave a design's place unknown, and `clean` false, because its open work was slow to
  read. `says_as_it_closes` reads it as a design is closed, so a closed one is not opened for it; when that fails it is left
  out of what is kept, and read when it is asked.

### What ties a hub's designs together

Built on 2027-01-01, in `names_others.rs` and `tied.rs`, for `designs_tied` of `loop_status`. The rules are interface 10's (section 11)
and how they are shared out interface 8's (section 3).

- **The whole function is here.** First the reading of a record stood in `checks`, which reads texts, and was asked for through
  `tools`. The owner asked on 1 January 2027 whether the function was built inside its own module, and it was not: what a record
  names of other designs serves working across designs and nothing else. So it came here, and what is asked of `checks` is what
  every reader of a text asks. `callpath` asks for the answer and `tools` puts it into words, as with every other field.
- **Two steps, because one design cannot do it alone.** A member's record names `#163` of a repository, and only the hub's pins say
  whose that is. So a record's reading keeps what the text says, and `tied.rs` matches it with all the pins and all the ids.
- **One rule for an open design and an export.** Both readings end in the same function of one record, and a test gives both
  the same records.
- **What is read of an export is read as it is opened**, beside its pins and its ids, so the file is gone through once for a call.
- **Not stored.** Links written into the hub's design would have to be kept right as texts change, and would read as somebody's word.
- **A list ties nothing.** Of 1,203 records of one hub of 29 designs, 33 named two or three designs, three named 25 or more, and
  none a number between. Each of those three would have tied every design to every other.
- **Not behind a gateway.** There each design would be opened for it, as `open_across` does, for a count nobody waits for.

### What a page is drawn from

Built on 2026-12-28, in `picture.rs`, for `graph_report`'s `page`. The rules are interface 8's (section 3) and what a person sees
interface 10's (section 11).

- **The same three modules, and asked for by the handler.** The other two readings of this kind are made before the handler runs.
  This one reads every record of a kind in every design, and `graph_report` without `page` needs none of it, so the handler is
  handed a function to ask with (`Handler::ReadsPictured`), which can give the picture and nothing else: no way to a design.
- **Not a third reading of `place.rs`.** `places` answers how designs stand whatever reads clean, on five seconds of its own, and
  is asked on every `loop_status`. A page needs what is in them too, waits as long as a call may, and says no design has a place
  when it could not look. The two read the same pins through the same trait, so what one says of a pin the other does.
- **How each design stands is read in the same pass** (2026-12-29), where it is asked for, since a design is held once and an export
  is read once. A page without some of its designs is worse than one without some of its counts, so the counts have half the time.
- **The rows are worked out here**, as the longest way down from the first design, so that a drawing needs no rule of its own and
  two drawings of one page cannot differ.

### What another design holds already

Built on 2026-12-28, in `twice.rs`, for the reply field `held_elsewhere` of a write. The rules are interface 8's (section 3) and
what a client sees interface 10's (section 11).

- **Asked after the write, never in it.** The write's batch is held while nothing else is read, so a slow design can hold up no
  other writer, and a finding can refuse nothing. The design written to is let go before another is opened (choice H3).
- **The asking is handed what was written, not the design.** `kinds` reads the new records in their own design into plain data
  (`Written`), and asks another design's text index with that. So no function reads two designs, and a test needs two small ones.
- **Whom to ask is read from the pins.** Through a hub it is the members; for a design called straight, `places` says who names it.
  Asking every design a caller may read would compare designs that have nothing to do with one another.

### A premise another design holds

A step may rest on a record another design holds, by a reference to it. Built on 2026-12-25, in `far.rs`: before a call
runs on a design, each such record is read in its own design, and what it reads is put beside what the call reads
through. The rules a client sees are interface 8's (section 3, "What a design's reasoning rests on elsewhere").

- **Three modules have a part, and none learns of one it may not use.** `checks` says which references the reasoning
  rests on and what a record reads for another design, on a view and nothing else, and finds the readings beside the
  view it is handed. `hub` groups the references by design, finds each through the finder, lets it go, and says why one
  was not read; it names neither the open design nor `views`, so it asks through a trait, `AnswersForOthers`, which
  `tools` answers. `callpath` has it done for each design a call runs on, and puts the answer beside the view or batch.
- **Why beside the view.** The readings could have been an argument of every handler and every report, or a view of a
  kind of its own. As it is, `checks` is tested alone, with readings a test makes and a stand-in reader; a write's
  batch and the fields put on its reply after the commit read by them too; and no handler can forget to hand them on,
  which would give a claim two readings in two replies.
- **What is kept with the view is not mixed with it.** A view keeps what is worked out for its commit, for every
  later call. What rests on a reading of another design is not that commit's: it changes when the other design does,
  and with who asks. So where readings stand beside the view, the evaluator's tables and every result of the whole
  reasoning are kept with the readings, by the commit and the result's name, and go with the call. What is read off
  the design alone, the list of its references among it, stays with the view. A test names the four files of `checks`
  that keep with the view themselves, so that a new one has to say which it is. The readings of one design are never put
  beside another: a walk that hands them on hands on a copy with nothing kept.
- **In a walk** the design entered is compared before and after the change, so what it rests on is read first. reflow2
  reads that inside the call the walk is part of, where the readings of the design it set out from are in force; so a
  record of that design, which an entered one rests on, is read there with what it rests on itself. That is kept, and it
  is seen in reflow2's answers: a claim of the field on the bakery's, in the test's designs, is unknown when asked for
  alone, and is said to have held when the change comes from the bakery.
- **What a write names is read before it.** The first step that rests on a record of another design would otherwise
  say the record was not reached, and the next read would read it, as in reflow2. So for a write `callpath` hands on
  what the arguments name (`NamedElsewhere`: the id of a reference, or a design and a record there), found in one
  pass over them; what the design does not rest on yet is read with the rest, and `checks` is told which those are.
  The alternative was to read again after the write, inside its transaction: a design would then be found, and its
  clock waited for, while the batch holds off every other writer.
- **It costs** what each design rested on takes to read, on every call, since nothing of it is kept. Section 5 of
  [docs/checks.md](../checks.md) has it measured. A design that rests on none reads one index once for its commit.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| H1 | Which rules the two writes of `hub` meet (decided on 2026-12-04 that they go "through the kind's constructor, so the rules every other write meets apply", with the near-match check and the owner's-word rule named; interface 13 left open whether reflow2 does the same) | the public constructors, so a received requirement meets the near-match check (as decided); functions of the kind's units that write what reflow2 writes, meeting the registered rules every write meets, without the near-match check | **Functions of the kind's units that write what reflow2 writes, as for `checks` (choice C3).** The registered rules still run: the owner's word is needed to move a requirement out, a signature in someone else's name is refused. The near-match check does not run on a received requirement, as in reflow2 | Read from the source: reflow2's `receive_from_design` calls the plain requirement constructor and runs no near-match check, and the received requirement always lands proposed, so it settles nothing. A received requirement carries the sending design's words; refusing it because it reads like one already here would stop the hand-off, and the tool has no `distinct_from` to get past it. This changes part of the 2026-12-04 decision, and says so (section 9) |
| H2 | How members are held while a change's spread is carried into them | reflow2's way, which opens every member of the hub once for each design the walk enters, with no clock of its own when the call was aimed at one member; each member asked once per call and held only while it is walked, under the call's one clock always | **Each member's references read once per call and kept, each member walked at most once in a walk and held only while it is read or walked, under the call's one clock** (25 seconds, as a call to every member has). Corrected on 2026-12-22, when it was built: "each member asked once per call" would lose a member that refers only to a design the walk comes to later, which is let go before the walk knows; it is opened a second time, to be walked | The same members are entered, from the same references, so the same spread is found. reflow2 opens members over and over and can run without a time limit; here the open-design limit and the clock both hold |
| H3 | How a call across a hub's members stands to the limit on open designs (interface 8, section 8, left to now); and whether the caller may stop it early | the limit must be larger than the largest hub; one member is held at a time; a caller may stop a call early once enough is found | **One member held at a time, and let go before the next is asked, so a hub of any size needs one place under the limit. No early stop by the caller**: the clock is the only early stop, as in reflow2 | reflow2 already reads one design at a time. A member that cannot be opened is named as not reached. A search merged by score needs every member's hits to be right, so stopping early would give a different answer |
| H4 | How a pinned design reaches `exchange` for its fingerprint (interface 8, section 8, left to now) | `hub` asks for an export through the finder and hands it over; `hub` hands `exchange` a read view of the pinned design, and `exchange` works out the fingerprint of what an export of that view would be | **A read view, through the finder** | The fingerprint is of the content, worked out the same way either way (interface 11, rule 3), so it is the same number; a view needs no document built in memory. The same view lets `upstream_status` check each reference's far end |
| H5 | How the hits of several members are put in one list (interface 15, section 7, left to `hub`) | by each design's own score, as reflow2 does; scores made comparable first | **By each design's own score, as reflow2 does**: each design asked with the caller's limit, sorted by score highest first, ties in the order the hub then its members were asked, the list cut to the limit and what was cut counted | It gives the same list as reflow2, which the acceptance check compares. Scores from two indexes are not strictly comparable, and reflow2 says nothing to the contrary; making them so would change every merged search |
| H6 | What `hub` asks of `views` (left until now, by the owner's word of 2026-12-04) | something; nothing | **Nothing, and `views` taken off `hub`'s "may use" list** | Read from the source: none of reflow2's cross-design code reads counts, the withdrawn set, the design network or the centrality. `propagate_from` on a member is `checks`', which reads `views` itself. A use nobody makes is a use a later change can make by mistake |

## 5. Failures

Interface 8, section 6, as written, with reflow2's words. Also:

| Failure | When | What it carries |
|---|---|---|
| A path is not served here | hosted, `external_dependency` with `design_export` | reflow2's words |
| Reading a design the finder gave fails | `external_dependency`, `upstream_status` | the same as a design not reached, with the failure's words; a call that was stopped ends as stopped, and a write writes nothing |
| Not reached | `upstream_status`, for a design the finder does not give, or once the clock is spent | the design, why, and where it could be read |
| Not walked | a change's spread, for a design that is not served, cannot be opened now, or fails while it is read | a row of `across_designs`: the design, the one the walk came from, and why; the walk goes on elsewhere |
| Not reached in time | a change's spread, once the clock is spent | the design, whether its turn had begun, and where the change goes on in it when that is known; and the clock |
| Refused by a kind's rule | the two writes | the kind's refusal, unchanged |

## 6. Threads, memory and disk

- **Threads:** none of its own. Members are asked one after another on the caller's thread (decided
  2026-12-02).
- **Memory:** one member's view at a time (H3); the replies being put together; for a change's spread, the ids of the
  references each design keeps, until the call ends; and while a pinned design's
  fingerprint is worked out, the document its export would be, one at a time. Choice H4 gives a view's needing no such
  document as its reason, and it is so for the finder, which hands over no document; `exchange` makes one inside, so
  that the fingerprint and an export's hash come from one function (built 2026-12-22, build 8, step 2).
- **Disk and network:** none (interface 8, rule 1). The finder gives what the host holds, or has read of an export file.
- **Set by measurement:** the time of a search across the largest hub on flo2.io; whether reading members at once
  is worth it (decided to measure first, 2026-12-02).

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| `service/view.rs`: aiming, routing, marking ids, putting replies together, the merged search, the one clock | kept; the replies' shape unchanged |
| `service/view.rs`: running the member's call on a fresh session of its own | `callpath` runs the stages (interface 8) |
| `depends.rs`, `upstream.rs`: the pin, its watch, `upstream_status`'s findings | kept; the design is read through the finder, not a file or the network (decided 2026-12-02) |
| `upstream.rs`: fetching an export over the network with a stored key | not carried (interface 8, rule 1) |
| `upstream.rs`: reading a pinned export file from disk | kept on a person's own machine since 2026-12-22 (build 8, step 12): the file is opened by `host`, and what it says is judged here. Not hosted, where in reflow2 a pin that already held a path would still have been read from the server's disk |
| `flowdown.rs`, `crosslink.rs` | the writes, by functions of the kind's units (H1) |
| `service/far.rs` `walk_on` | kept, each design's references read once (H2). `carry_walk_on`, which puts what it found on the reply, is the handler's in `tools` |
| `service/far.rs` `far_readings`, `read_far_ends`, `refusal_words` (before every call, the reading of each premise held in another design) | kept since 2026-12-25, in `far.rs`. `FarScoped`, which hands the readings on by the thread a call runs on, is not: they stand beside the view or the batch |
| `service/tracked.rs` (a local design searching its pins' export files, and a read aimed at one) | kept since 2026-12-22 (build 8, step 12; not carried until then, decided 2026-12-02): the pins, the aim and the merged reply here, the stages run by `callpath`, the files read and kept by `host`. reflow2 keeps nothing of a file between calls |
| `service/composed.rs` (one composed check over a design and those it pins) | not carried: `compose_and_analyse` is not kept (decided 2026-12-02) |

## 8. Tests

The planned checks of interface 8 run against `hub` with `host`'s finder over designs in the in-memory store.

**`hub` is tested alone** (since 2026-12-26): `crates/hub/tests/alone/` and the tests in its sources ask every function it
offers with nothing real below, on `graph`'s stand-in reader and on stand-ins of their own for the finder, the export
files, an open design, and each function handed in. They hold which design is asked for and in what order, that no second
one is held while one is, that nothing is written after a refusal or a stop, and what is said of a design not reached.
`crates/host/tests/tested_alone.rs` reads that they name nothing real. The tests below hold the same rules to reflow2's
answers over real designs.

Its other tests:

- a search across a hub of real exported designs gives the same hits, in the same order, with the same marked
  ids, as reflow2 0.105.0 (H5);
- a call to every member with the clock run out names the members not reached and holds at most one member at a time
  (H3). Both built on 2026-12-22 (build 8, step 3) in `crates/host/tests/reflow2_hub.rs`, the first on made-up
  designs, beside reflow2 0.105.0's answers to 157 calls ([interface
  8](../interfaces/08-find-a-design-by-its-id.md), section 9);
- a change's spread carried into members finds the same entries as reflow2, reading each member's references once
  and walking each once (H2). Built on 2026-12-22 (build 8, step 4) in `crates/host/tests/reflow2_hub_walk.rs`,
  beside reflow2 0.105.0's answers to 72 calls ([interface 8](../interfaces/08-find-a-design-by-its-id.md), section
  9), with what the walk says of a design not reached in time or that cannot be opened;
- `upstream_status` on a pin whose design has changed reports it moved, and one whose far record is gone reports
  it stale (H4). Built on 2026-12-22 (build 8, step 2), beside reflow2 0.105.0's answers to 90 calls of the two tools
  and of `search_design` on made-up designs with pins (`crates/tools/tests/reflow2_pins.rs`);
- on a person's own machine, 214 calls on a design that pins others answer as reflow2 0.105.0 answered them. Built on
  2026-12-22 (build 8, step 12) in `crates/host/tests/reflow2_local_pins.rs`, on the program itself;
- a received requirement that reads like one already here is written, proposed (H1);
- the sources of `hub` name no file, socket or network library (read from the crate). Built on 2026-12-22 (build 8,
  step 1): `crates/hub/tests/its_sources.rs`. The finder `host` supplies is held by the tests interface 8, section 9,
  names.

## 9. Changes this asks of interface documents

All five were made on the owner's word of 2026-12-05.

1. **Interface 13, rule 6 and section 7, and interface 8, section 8 (2026-12-04): the rules `hub`'s writes meet.**
   Made: they are made by functions of the kind's units that write what reflow2 writes (H1); the registered
   rules run; the near-match check does not run on a received requirement, as in reflow2. The open point of
   interface 13, section 7, is listed as decided: reflow2 does not run the same rules.
2. **Interface 13, section 2, "Asked by `hub`".** Made: the two writes named (record a received requirement,
   record where a requirement or decision went) in place of "make a record of this kind".
3. **Interface 8, section 8: the limit on open designs and a call across members; how a pinned design reaches
   `exchange`; what `hub` asks of `views`; whether a caller may stop a call to every member early.** Made:
   listed as decided by H3, H4, H6 and H3.
4. **Interface 15, section 7: whether a score means the same in two designs.** Made: listed as decided by H5, in section 6, with nothing left open in section 7.
5. **Interface 14, sections 1 and 7, and the module list's `hub` entry: `views` taken off `hub`'s "may use"
   list** (H6). Made on the owner's word: the module list's `hub` entry, its list of interface documents and its
   table of what was decided; interface 14's sides, diagram and open points.

The first changes what the owner decided on 2026-12-04, because reflow2 was read and does otherwise.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **H1:** `hub`'s two writes made as reflow2 makes them, with the registered rules and without the near-match
   check on a received requirement.
2. **H2:** a change's spread carried into each member once, under the call's one clock (how a member is asked,
   corrected on 2026-12-22 when it was built: section 4).
3. **H3:** one member held at a time; no early stop by the caller.
4. **H4:** a pinned design's fingerprint from a read view through the finder.
5. **H5:** a merged search ordered by each design's own score, as reflow2.
6. **H6:** nothing asked of `views`, and `views` off `hub`'s list.
7. **Section 9:** the five changes to interfaces 13, 8, 15 and 14 and the module list, made.
