# Interface 10: the tools as a client sees them

**Status: proposed on 2026-12-02. On that day the owner agreed the points listed as decided in section 9; the rest
is not agreed yet.** It is one of the three outward interface documents that section 4 of the
[module list](../modules.md) calls for. It says what a client of flo2-core is given: the tool names, their
arguments, the shape of a reply and of a refusal, and what the tool list says about each tool.

**Built:** `tools`, `callpath` and `host` hold code, since build 1 of 8.

The lessons and the whole list of the tools built came with build 6; the two claim tools, and a settling call signed
by flo2.io's gateway unchanged, came with build 7; the last two of the 74, `external_dependency` and
`upstream_status`, with step 2 of build 8; the 75th, `reasoning_report`, on 2026-12-25, on the owner's word of the
day before; a call on a hub's address, aimed at one member or answered by every design, with a hub's list, with its
step 3; and a change's spread carried into a hub's other designs (`propagate_from`) with its step 4.

It is built on the requirement that each kept tool keeps its name, arguments and behaviour as in reflow2 0.105.0,
on [reflow2 as found](../reflow2-as-found.md), sections 3, 4 and 6, on a reading of reflow2 0.105.0's source for
this document, and on interfaces [7 (a tool)](07-a-tool.md), [9 (a session)](09-a-session.md) and
[12 (what the gateway sends)](12-what-the-gateway-sends.md).

## 1. The sides

| Side | Who | What it does at this boundary |
|---|---|---|
| Provides | flo2-core: `host` answers the connection, `callpath` shapes the reply, `tools` holds the list | serves the tools over the Model Context Protocol |
| Uses | an agent's client on a person's own machine | lists and calls the tools |
| Uses | flo2.io's gateway | lists and calls the tools for a signed-in person, and reads what each tool says about settling |

```mermaid
flowchart LR
  local["an agent's client, on a person's own machine"]
  gateway["flo2.io's gateway, for a signed-in person"]
  core["flo2-core"]
  local -- "list the tools; call a tool" --> core
  gateway -- "list the tools; call a tool, naming the caller" --> core
  core -- "the tool list; a reply or a refusal" --> local
  core -- "the tool list; a reply or a refusal" --> gateway
```

## 2. The tools

Seventy-four, as section 2 of the module list sets them out by module: sixty-six until 2026-12-14, when the
owner added eight. For each one:

- **its name** is reflow2 0.105.0's;
- **its arguments** are reflow2 0.105.0's: the same names, the same types, the same required ones, the same allowed
  values, and an argument the tool does not declare is refused. An argument flo2-core adds is optional, and every
  one is listed in section 11 (since 2026-12-16);
- **its behaviour** is reflow2 0.105.0's, as the acceptance checks of step 4 pin it down.

The published description of each tool's arguments is copied from reflow2 0.105.0 and checked against it, tool by
tool, in step 4.

### Arguments many tools share

| Argument | On | What it does | Unless asked |
|---|---|---|---|
| `echo` | every tool that writes | `receipt`: the reply says what was written. `node`: the reply carries the record back | `receipt` |
| `working_on` | every tool that writes. flo2-core's own (section 11; designed 2026-12-16, built with the third step of the increment "increments have teeth") | which open increment the session is working on, from this call on. Sent empty, the session goes back to the one the design works out | what the session said before; with nothing said, the first open increment that still has unfinished work |
| `as_read` | every tool that writes. flo2-core's own (section 11; 2026-12-28, the first step of the increment "several sessions work one plan without losing each other's work") | the marks of the records the write rests on, as they were read, `{id: mark}`. The write is refused, and nothing written, when one of them has changed since | nothing is asked, and the write's reply says when each record it replaced something in had last changed |
| `budget_chars` | tools whose reply can be long | the size the reply may be before it is cut, in a stated order | 30,000 |
| `check_only` | `import_graph`, `create_nodes`, `create_edges`, `acknowledge_gaps`, `set_artifact_checksums`, `draw_edges` | reports what the call would write, and writes nothing | off |
| `member` | every tool, in the list served for a hub (decided on 2026-12-05, [detailed design 11](../detailed-design/11-tools.md), choice L2) | which design of the hub the call is for, a member or the hub itself ([interface 8](08-find-a-design-by-its-id.md), section 3; built 2026-12-22, build 8, step 3). An id that begins with a member's id and a colon names the member too. On an address that is no hub's it is refused | the hub, or every design the caller may read, for a tool that reads |
| `time_budget_ms` | `loop_status` | how long the report may take before it names what it did not work out | 20,000 |

## 3. The reply

| Part | What it holds |
|---|---|
| The content as data | the reply itself, as one object. A list is given as a count and its items; a single value is given under one name |
| The content as text | one sentence saying what the data holds, for a client that shows text |
| Notes beside the content | what is not the answer itself: which hints were attached (section 6) |

The reply of a tool that writes also holds one field flo2-core adds beside the tool's own, `increment`: which open
increment is current, and whether the write touched it (section 11; designed 2026-12-16, built with the third step
of the increment "increments have teeth"). A read's reply never holds it, and neither does a refusal.

The reply of one tool that reads holds a field flo2-core adds: `propagate_from`'s `increments_reached`, which
names the open increments the change's radius reaches (section 11; designed 2026-12-16, built with the fifth step
of the same increment).

A second tool that reads holds one: `what_next`'s `current_increment`, which names the current increment and lists
what is scheduled for it and not yet delivered, in the order the steps' needs give (section 11; built 2026-12-16
with the sixth step of the same increment).

**A call on a hub's address** is answered by one design, or by all of them (interface 8, section 3; built
2026-12-22, build 8, step 3). One member's reply is the tool's own, each id marked with the member's id and a colon,
and a note, `view_note`, says which design answered. A read that names no member holds each design's reply under
`by_design`, or, for `search_design`, one list of hits. In both, a design that did not answer is named with why, and
the sentence of text says that the reply is several designs'. The names and words of all of these are reflow2
0.105.0's. A budget the call names, or the one every reply is held to, counts the marks and the note; for a read of
every design it is the size of all of them together, and a design whose reply is not whole says so under
`held_to_a_share` (section 8; interface 8, section 3; since 2026-12-24).
`propagate_from`'s reply also says where the change goes on in the hub's other designs, under `across_designs`,
whichever design it was aimed at (interface 8, section 3, "A change's spread carried on"; built 2026-12-22, build 8,
step 4).

A refusal comes in one of two shapes, as in reflow2, and a client can tell them apart:

| Shape | When | What it carries |
|---|---|---|
| A protocol error | the tool is not known; the call is aimed at two designs, or at a design that is not a readable member of the hub; a handler refuses, or finds its arguments make no sense together; something failed inside, a failed commit among them; a write sent to a server that serves for reading only | a kind (bad arguments, bad request, internal failure) and a message; a handler's refusal is in the tool's own words |
| A tool reply marked as an error | a refusal made before the handler runs: the arguments do not fit their published description; `echo` is not one of its values; an id holds a hidden character; the writer or the acting agent cannot be recorded in this design; `member` is sent to a design that is not a hub; another write held the design past the wait ("busy") | for arguments that do not fit, every fault, listed in one answer, in reflow2's words; for the others, reflow2's words and that nothing was written. "Busy" is flo2-core's own |

Corrected on 2026-12-05, with [detailed design 11](../detailed-design/11-tools.md): this table first said the opposite for arguments that do not fit and for a
tool's own refusal. reflow2 0.105.0 does as it is written now, read from its source: 126 places in its handler
files refuse as "bad arguments" and 12 report an internal failure, and the one reply marked as an error there
belongs to the tool that calls another, which is not kept.

Completed on 2026-12-05, with [detailed design 12](../detailed-design/12-callpath.md): the table first gave a reply marked as an error only to
arguments that do not fit. Read from reflow2 0.105.0's source, every refusal made before a handler runs takes
that shape (the dispatch in `service.rs`; `member` with no hub in `service/view.rs`), and `hub`'s refusals of
where a call is aimed are protocol errors. "Busy" is flo2-core's own: reflow2 waits for a write with no limit
(detailed design 12, choice P1).

Which refusals take which shape is reflow2 0.105.0's, tool by tool. The words of a refusal are part of a tool's
behaviour: agents read them to decide what to do next.

## 4. The tool list

What a client is given for each tool when it lists them. There are two lists, both fixed when the program is
built: the plain one, and the one served for a hub, which also gives every tool `member` (rule 3):

| Given | What it is |
|---|---|
| Name, title, description | the description is reflow2 0.105.0's, edited only where it names a tool that is not among the 76 |
| The arguments | the closed description of section 2 |
| Reads or writes; destroys or not | marks a client may show or act on (interface 7) |
| **The settling declaration** | on each tool that can settle intent: which argument does it, at which values, where the owner's signature goes, and what happens when there is none (refused, or recorded with a note). flo2.io's gateway reads this to sign as the signed-in person, so flo2-core serves it in the form reflow2 0.105.0 does, under the same name |

`create_node` and `create_nodes` carry a second form of the declaration, because whether they settle anything
depends on the record: a requirement's status, a decision's status, and whether a rule is enforced.

## 5. `describe_schema`

Interface 2 left this reply to this document. It keeps reflow2 0.105.0's arguments and reply:

| Asked with | The reply holds |
|---|---|
| nothing | every record type and every link type, with their properties |
| `node_type` | that type's properties and the links it can carry; with `required_only`, only what a new record must supply |
| `from` and `to` | which link types may join those two record types |
| `tool` | how to call that tool: its arguments, in brief, or whole with `full` |

When the reply is over the size allowed, detail is withheld before names are: first the prose, then each entry is
cut to its structure, then lists are shortened with every name still given, and the reply says which of these was
done. An id is never cut, however long, in this reply or any other.

## 6. What reflow2 adds around a reply

reflow2 0.105.0 adds each of these to a tool's reply or description. Each changes what a client sees, so each is
either part of "keeps its behaviour" or it is not, and that is settled in step 4 (question 6 of reflow2 as found).
Section 9 says which the owner has settled so far.

| What | Where a client sees it |
|---|---|
| Hints for what to call next: at most three, in a block at the end of the reply, with their names in the notes beside the content | the reply |
| A write's reply cut to a receipt, with a note saying how to get the record back | the reply |
| A note that hidden characters were cleaned out of the text sent (`sanitized`; on an import `hidden_characters`, since 2026-12-23) | the reply |
| A notice that an argument or a tool is to be removed in a later release | the reply |
| The reply shaped differently for different clients: text and data both, text as a signpost only, or no text | the reply |
| Lessons a design has recorded about a tool or a skill, added to its description or text | the tool list; `describe_schema` asked about one tool; `get_skill` |
| A line about the call in a usage file beside the store | not seen by the client; read by `usage_report`, which is not one of the 76 |

## 7. Rules that hold

1. **A kept tool's name, arguments and behaviour are reflow2 0.105.0's.** A difference is a fault unless the
   owner agreed it and it is written in section 8, in section 11 or in a later decision.
2. **What the list says of a tool is what is enforced.** The arguments are checked against the published
   description and against nothing else (interface 7, rule 8).
3. **The tool list is one of two, both fixed when the program is built**: the plain list, and the list served for a
   hub, which adds `member` to every tool, as reflow2 does. Which one a caller is given depends only on whether the
   trusted gateway sent a hub's members with the asking, an empty list among them, and listing reads no design
   (decided on 2026-12-05, [detailed design 11](../detailed-design/11-tools.md), choice L2; it said one list for
   every design until then). Served so since 2026-12-22 (build 8, step 3); until then every client was given the
   plain list.
4. **A tool that is not among the 76 is answered as not known**, with its name, as any unknown name is.
5. **Data is never cut silently.** A reply held to a size says what was withheld and how to get it; counts and ids
   are kept whole.
6. **A write says what it wrote**, and a refusal says that nothing was written.
7. **A reply never points to a tool that is not served.** While the 74 are brought over build by build, a kept tool
   not served yet is left out wherever reflow2 would name it: a refusal's pointer, `describe_schema`'s
   `written_by`, `drawn_by` and `no_typed_writer`, a hint (left out whole), a part of the sentence beside every
   reply, and the like. Once it is served it is named as reflow2 names it (decided by the owner on 2026-12-08;
   build 2's refusals already kept to it). A tool flo2-core does not keep is never named: reflow2's words are
   reworded or the part is removed (the owner's word of 2026-12-09). A check reads every string in the code and
   every description served for a name among reflow2's 200 tools (section 10), the schema's own among them since
   2026-12-22. Nor is a skill named that `get_skill` does not serve: since that day the check reads every text for
   one of reflow2's 36.
8. **What flo2-core adds to a kept tool takes nothing away.** An added argument is optional, and a call that
   leaves it out is answered as reflow2 answers it, with at most an added field beside reflow2's. An added reply
   field has a name reflow2's reply does not hold: nothing reflow2 answers is changed or removed. Every addition
   is listed in section 11, in one table, and a test holds that table to the code (the owner's accepted
   requirement for the increment "increments have teeth", the first to add an argument reflow2 does not take;
   written here on 2026-12-16).

## 8. Different from reflow2 0.105.0

| In reflow2 | Here | Why |
|---|---|---|
| About 200 tools are served. A client is listed a short list of 44 and reaches the rest through one tool that calls another tool by name | 76 tools, all listed (section 9). A tool is listed once it is built: 70 from build 6 (step 6, 2026-12-20), in reflow2's order, each entry reflow2's published one with the differences this section names; `claim_region` and `release_claim` came in build 7, and `external_dependency` and `upstream_status` in build 8, step 2 (2026-12-22), so all 74 were listed (the owner's word of 2026-12-18); `reasoning_report` is the 75th and `add_inference` the 76th, since 2026-12-25 (the owner's word of 2026-12-24) | the 76 are the whole product; the tool that calls another is not among them |
| The tool list is rebuilt for each listing, reading the design for recorded lessons | fixed at build time, and without lessons. A design's lessons are delivered with `get_skill` and with `describe_schema` asked about one tool (section 9) | reflow2 as found, section 3 |
| Descriptions, hints and skill texts name tools from all 200 | each is edited to name only the 76, or the sentence is removed. The descriptions were edited on 2026-12-09: 51 places in 27 tools, kept as a table beside reflow2's captured list, so the list stays as captured. Where a description points to `reasoning_report` for what a record says of its part in a line of reasoning, it named `get_node` until that tool was served, on 2026-12-25; where it said only `close_increment` closes an increment, it said flo2-core does not close one without its arrival yet. `close_increment` and `repair_report` are kept since 2026-12-14 and were served later: three edits that left them out stayed until each was served, because their words open a field's description and a refusal quotes that opening, which is a reply (rule 7); a fourth, past what a refusal quotes, was taken out. All three are taken out now and reflow2's words stand: `repair_report`'s when it was served (build 5 step 15, 2026-12-15), and the two in the `status` of `add_epoch` and of `plan_epoch` when `close_increment` was (the first step after build 5, 2026-12-16). `close_increment`'s own description says `add_epoch` reopens a deferred increment, where reflow2 names `set_epoch_status`. The eight new descriptions were edited the same way (6 places in 5 tools). While a kept tool was not served yet it stayed named in a description, as reflow2 has it; all 74 are served since build 8, step 2. The words of `member`, which a hub's list gives every tool, are reflow2's but one tool: reflow2 names `usage_report` among the tools `member` reaches, and it is left out (build 6, step 6). The shape of `search_design`'s reply, which reflow2 publishes and the list served since build 6, step 6, says `reasoning_report` reads a failed route; the sentence was left out until that tool was served, and is reflow2's again. Since 2026-12-22 a description names no skill of reflow2's 36 that is not served, either: 6 places in 5 tools were edited (`add_change_event` the why skill, `add_component` establish-taxonomy, `add_constraint` kpp-proposal, `delete_node` retire-from-design twice, `snapshot_before_change` impact-check, for which it names revise-design, whose first step runs `propagate_from`), and a refusal of `add_component`'s `kind`, which quotes the first 280 characters of its description, quotes on past the words left out. The table now holds 69 edits in 38 tools, ten of them made on 2026-12-23 where the words said what flo2-core does not do, or not what it does (the rows below on an import, and on what is measured) | a hint to call a tool that does not exist, or to read a skill that is not served, is a fault |
| A reply's hints, ranked by reflow2's measured rows for all 200 tools and 36 skills, include six that are held back once offered at the end of a batch, and a hint to a skill gives the size of reflow2's text | the hints are found, ranked and sized as reflow2's, read off the finished reply (built 2026-12-19, build 6 step 4). A row whose call is not kept is left out, so of the six end-of-batch hints the four whose calls are kept are given (`detect_defects` and the check-health skill are not). A hint to a skill gives the size of flo2-core's text of it ([detailed design 11](../detailed-design/11-tools.md), "Hints") | the skill texts are flo2-core's (interface 16), and no hint points to a call that is not there (rule 7) |
| The reply's text is shaped by which client is calling | one shape for every client (section 9) | reflow2 as found, section 3 |
| The sentence beside every reply of data names `list_skills`, and tells the reader to start the server with `--content-policy duplicate` | neither is said; every other word is reflow2's | `list_skills` is not one of the 74, and the flag shapes replies by client, which is not carried (confirmed 2026-12-15) |
| `reasoning_report` takes `map`, which gives a proof search as one page: its target, the holes and their routes, what was tried and what to go back to. The descriptions of that tool, of `add_decision` and of the schema send a reader to it | the argument is not offered, so a call that sends it is refused as any with an argument the tool does not take, and nothing is read. The descriptions leave the page out. All else the tool answers is reflow2's (2026-12-25) | the owner's word of 2026-12-24: the map of a proof search is not carried |
| Some texts about a line of reasoning, and some refusals of `add_inference`, which writes a step of one in one call, hold a run of spaces where a line of reflow2's source was broken, and some call the program reflow2 | each run of spaces is one space (so a premise's reason that only such a run makes longer than 100 characters stands in its row of `reasoning_report`, and not among `premise_whys`), and the program is called flo2-core. reflow2's words and ours stand side by side in one table, `crates/checks/src/reasoning/words.rs` (2026-12-24, with the evaluator). Until 2026-12-25, while `reasoning_report` and `add_inference` were not served, a text that names either pointed to `get_node` or to `create_node` with links; every such text says reflow2's words again | a run of spaces is a slip of the source, and the name is this program's |
| `record_finding` takes a round of a proof search (`fact_type` `search_round`) and writes how each claim on the path reads when it ends | refused, saying the proof-search map is not carried (detailed design 6, choice K7) | a round recorded without its reading would be wrong if the map is added later |
| A number is worked out somewhere else and typed in, and does not move when what it came from does: a kept output whose input changed is listed as owed a re-run | `add_constraint` takes a `calculation` and `add_decision` takes `calculations`, a formula over named inputs, worked out exactly and with units in the call that saves the number; the calculation is kept, and worked out again in the same write whenever a quantity it took changes, which the reply of that write says (`worked_out`, `worked_out_again`). An addition, set out whole in section 11 (2026-12-31) | the owner's word of 2026-12-30: flo2-core works out a number and keeps its record in the call that saves it |
| A contribution to a budget (`constrains`, and `add_constraint`'s `constrains`) is a number typed in; a `source` with no `contribution` beside it is left out | a `source` that is the id of a quantity of the design, with no `contribution`, is that quantity's number, told in the budget's unit; and a contribution that is the number of the quantity it names moves with it. The budget then rests on that quantity (DEPENDS_ON). A contribution that says another number is kept as it was said (2026-12-31) | the owner's requirement that a budget is added up across the parts, and that a number follows what it came from |
| `add_change_event` says what a change changed and not which step of an increment it finished, and nothing asks whether an increment with every step done is to be closed | the change names the steps it finishes in `finishes`, and the reply says of each whether it reads done and what is missing; a change that touches an open step it does not name is asked about it (`steps_not_named`); and the write that leaves an open increment with nothing open asks once whether the owner closes it (`nothing_left` of `increment`): additions, set out whole in section 11 (built 2026-12-28) | the owner's word of 2026-12-28: a finished step reads as done with nobody typing it |
| A write that puts planned work before other planned work says what it wrote, and not what that work needs first or what now comes later | the reply says it, in `sooner` of the field `increment`: every unfinished thing the work needs, in an order it can be done in, whichever increment of the design it is in; what can start now; the longest chain; the increments pushed back; and for how much of it no need is recorded. It is an addition, set out whole in section 11 (built 2026-12-30). No write is refused for it | the owner's word of 2026-12-28: an order can be changed at any time, and what that asks for is said when it is changed |
| A session goes from one increment to the next whether or not the one it leaves was marked, so one that is done stays open until somebody notices | the write that says another increment in `working_on` is refused, and nothing written, while every step of the one the session leaves is done and it is neither marked arrived nor waiting for a person's answer; the refusal says how to mark it. An addition, set out whole in section 11, "Every write: the argument `working_on`" (built 2026-12-30). It is the one refusal an increment brings: no other write is refused for it | the owner's word of 2026-12-28: an increment is marked before the next one is started |
| A check or a decision scheduled for a moment never reads delivered, so an increment that holds one is never done | a check does when it passes, a decision when it is accepted, and an idea when what it became for the same moment is delivered; a decision turned down or replaced is discontinued (built 2026-12-28; section 11, "`add_change_event`: the argument `finishes`"). In `arrival_delta`, the open increments of `loop_status` and `graph_report`, `close_increment` and `what_next` alike | the owner's word of 2026-12-17: what is scheduled counts when it is done, whatever its type |
| A finding of a defect may be recorded with nothing said of its cause, and its cause with nothing said of how it was found: the steps are asked for in words | `record_finding`, and `create_node` and `create_nodes` of a finding, are refused for a `fact_type` of `defect` until `root_cause` says that the cause was not looked for, or that it was, with three candidates at least, each with the measurement that could have ruled it out and what came back; `caused_by` is refused beside the first, and so is a change with `repair` `corrected_cause` that answers such a finding. A defect recorded before is revised as it was, and an import keeps what a file says. `loop_status` holds `causes_not_looked_for` while one is owed (section 11) | the owner's word of 2026-12-28: words that ask for the steps were read and did not hold; an answer that must be given cannot be forgotten |
| A finding that is no defect may say what the cause of something is, and nothing asks how that is known | `record_finding`, and `create_node` and `create_nodes` of a finding, write it as sent and hold `cause_stated` with the words, until `root_cause` says whether the cause was looked for. An addition, set out whole in section 11 (2026-12-30) | the owner's yes of 2026-12-30 to asking these too: in the designs read, findings that state a cause pass unasked when nobody marks them as a defect |
| `record_finding` with a cause that is not there says "The finding WAS written", and nothing was | the refusal says nothing was written, neither the finding nor its CAUSES link (detailed design 6, choice K8) | a refusal that misstates what was written misleads the caller about the design |
| A finding's `steps` must name a skill or tool reflow2 serves (36 skills, 200 tools), and the refusal points to `list_skills` | they must name one of the skills served (twenty kept since 2026-12-25, and flo2-core's own) or the 76 kept tools, served yet or not, so a lesson filed now is delivered once its skill or tool is served; the refusal names the nearest of those and no tool flo2-core does not keep (the owner's word of 2026-12-10) | skills come in build 6 of 8, and `root-cause` is the step most lessons name |
| `ask_question` asked again under its id in other words says to withdraw the old one with `withdraw_question`; `answer_question` says to draw `answers` from the record an answer became | the refusal says to withdraw the old one, naming no tool; the words say to draw `answers` with `draw_edges` (built 2026-12-11) | `withdraw_question` is not kept, and `answers` is run here only as a `draw_edges` item (rule 7) |
| `ask_question`'s `loop` says `open_questions` lists the question and `loop_status` counts it; an answer naming no question is told `open_questions` returns both ids | each tool is named only once it is served: until then the `loop` said `answer_question` closes it, and the refusal said only to pass `gap_id` or `question_id` (built 2026-12-11). Both are served since build 5 step 8 (2026-12-13), so reflow2's words are given, as are the hints of `add_requirement` and `replace_text` that name `loop_status` | a pointer to a tool that is not there sends an agent to a call that fails (rule 7) |
| `genesis`'s checklist says to link with `satisfies`, `contains` and `complies_with`, to record a standard with `add_environment_rule`, and to decide how a kind of record is encoded with the establish-taxonomy skill | the links are said to be drawn with `draw_edges`; the standard is recorded with `create_node` and type `EnvironmentRule` once `create_node` is served, and named by its record type until then; the advice stays without its pointer to the skill (built 2026-12-11) | the three link tools are run here only as `draw_edges` items, and `add_environment_rule` and the establish-taxonomy skill are not kept (rule 7, and the kept skill texts' own changes) |
| `genesis`'s checklist says not to create Components yet, and to let `detect_gaps` bring up the structure | it says not to guess at them: those the person already knows, or a guide for this kind of thing says to record first, are recorded at once, and the rest is left to `detect_gaps` (the owner's word of 2026-12-29) | a chat that had read a guide for one kind of thing, which starts from the parts, had two texts that disagreed and had to choose |
| `genesis`'s checklist ends by saying to run `detect_gaps` and ask each gap with `gap_to_prompt`, and a design already started is told to run `detect_gaps` | each tool is named only once it is served: until `detect_gaps` is, the last step is left out and a design already started is told only to skip scaffolding (built 2026-12-11) | a pointer to a tool that is not there sends an agent to a call that fails (rule 7) |
| `create_node` reads a null in `props` as unsetting the property, and `create_nodes` stores it as a value | `create_nodes` reads a null as `create_node` does: the property is unset, a required one refused, and the item's reply names it under `unset` (the owner's word of 2026-12-11) | reflow2's own description of `create_node` records a stored null as a defect, read two ways by its readers |
| `create_nodes`' refusal of items the owner's word blocks has a run of spaces in its first line, and is headed "would settle intent with nobody's name on them" when an item names an approver the design does not hold | no run of spaces; when an item names an approver the design does not hold, the heading is "were refused", each item's own line saying why (the owner's word of 2026-12-11) | the spaces are a slip in reflow2's source, and that heading misstates what went wrong |
| `delete_node` given a type the id is not held under answers `deleted: false`, and has deleted every link out of and into the record of that id | nothing is deleted, links included, and the answer is the same `deleted: false` (the owner's word of 2026-12-11) | the reply says nothing was deleted, so losing the links behind it is a silent loss |
| `delete_edge` given a link type, and `delete_node` given a record type, that the schema does not declare answer `deleted: false` | refused in reflow2's own words for an unknown type, "Unknown edge type: X" and "Unknown node type: X" (the owner's word of 2026-12-11) | "no such link" and "no such TYPE" are different facts, as `scan_nodes`' row above holds |
| `design_identity` answers `graph_id`, `label`, `origin` (minted or adopted) and `minted_by`, read from the identity file beside the store, which `label` rewrites; a design held in memory answers a note that it has no durable identity | `graph_id` and `label` only, read from the store's own record, where `label` sets the name with the call's commit (decided 2026-12-11). No design is held in memory only | the store's record is the design's identity here and the identity file is the host's alone (detailed design 13); a second source in the reply could disagree with the store |
| A capability with both an unallocated and an unrealized finding has each finding say that one `allocate` call clears them together | it says one `draw_edges` item `allocate` does (built 2026-12-12, build 5) | `allocate` is run here only as a `draw_edges` item (rule 7) |
| A finding list cut to size, for a reader who asked about the whole design, says to narrow with `scope` and that `design_regions` names the parts a design has | it says to narrow with `scope` (a component, capability or project id), without the pointer (built 2026-12-12, build 5) | `design_regions` is not kept (rule 7) |
| The finding on parts that hold no function ends by saying that `propose_allocation` works out only the performance answer and that `evaluate_allocation` reports `modularity: null` with nothing to run on | the sentence is left out (built 2026-12-12, build 5) | neither tool is kept (rule 7) |
| The findings on a code the design must meet and on the standard its drawings and models are in say to link with `complies_with` and `violates_rule`; the finding on numbers with no unit says to give a contribution its unit with `constrains` | each says to draw the link with a `draw_edges` item of that name (built 2026-12-12, build 5) | the three are run here only as `draw_edges` items (rule 7) |
| The finding on a design that has not said what standard its drawings and models are in says to record the standard with `add_environment_rule` | it says to record it with `create_node` and type `EnvironmentRule` (built 2026-12-12, build 5) | `add_environment_rule` is not kept (rule 7) |
| The finding on a violation flagged and never triaged says to triage it with `set_violation_status` | it says to draw the link again with `create_edge`, its `status` set and its other properties sent again, since a link drawn again holds the properties sent (the owner's word of 2026-12-12) | `set_violation_status` is not kept, and no kept tool sets one property of a link (rule 7) |
| The findings on numbers with no source, on what an agent's instructions are registered with, and on a recorded divergence say to link with `constrains`, `documents` and `deploy_to` | each says to draw the link with a `draw_edges` item of that name (built 2026-12-12, build 5) | the three are run here only as `draw_edges` items (rule 7) |
| The finding on a design that has not said what DONE means ends by saying what `closure_report` reads until a criterion is stated | the sentence was left out until `closure_report` was served, and is back, in reflow2's words (the owner's word of 2026-12-12; put back 2026-12-14, build 5 step 9) | no difference since step 9; the row is kept as the record of what was held (rule 7) |
| The finding on an agent's instruction file the design does not know says that, once it is registered, `reconcile_artifacts` notices when it drifts | the sentence was left out until `reconcile_artifacts` was served (built 2026-12-12, build 5), and is reflow2's again since 2026-12-15 (build 5 step 10): no difference now | `reconcile_artifacts` was kept and not served yet (rule 7) |
| The finding on published boundaries with no published requirement explains itself through what `export_surface` hands a consumer that mirrors the design, with a measurement of such a mirror on reflow2 itself, and says to mark a requirement with `set_requirement_designation` | it says what holds without either: what the design offers a consumer is structure, and nothing about what it is for; a requirement is marked with `create_node` (type `Requirement`, its id, `designation: published`) (the owner's word of 2026-12-12) | neither tool is kept (rule 7) |
| The finding on a kind of record encoded differently, or not at all, points to the establish-taxonomy skill | the pointer is left out (built 2026-12-12, build 5) | the skill is not kept (rule 7) |
| `replaces`, saying what still withdraws a replaced requirement or part (`standing`), points to the retire-from-design skill, and so does the refusal of a type that cannot say what it replaces | the pointer is left out of the first, which says already what withdraws the record; the refusal says to draw OBSOLETES to the record from an accepted Decision with `create_edge` (2026-12-22) | the skill is not kept (rule 7) |
| `describe_schema` gives the schema's own descriptions, of which three name a skill that is not kept: Capability's `status` (retire-from-design), ChangeEvent's `rationale_basis` (the why skill) and OWNED_BY's own (parallel-work) | the pointers are left out as the schema is read, so its files stay as copied ([detailed design 2](../detailed-design/02-schema.md), section 2; 2026-12-22) | the skills are not kept (rule 7) |
| `describe_schema` gives the schema's own descriptions, many of which name a tool flo2-core does not serve (16 tools: `budget_report`, `record_alias`, `register_alternative` and others), and others promise what those tools worked out | said otherwise as the schema is read, so its files stay as copied: with the skills of the row above, and the one that says what a link that states no `coverage` reads as, 51 descriptions in 54 edits, one table in `crates/schema/src/said_otherwise.rs` (88 in 94 until `reasoning_report` was served and 71 in 76 until `add_inference` was, both on 2026-12-25, and one more until work-a-proof-hole was kept, which Artifact's `refuter` names). The kept way is named where there is one (`create_node` for `record_alias`, `closure_report` and `detect_gaps` for `budget_report`, an item of `draw_edges` for a link tool), or the pointer is left out; where a description said what the proof-search map or a budget's own report would say, it leaves it out. The refusal of a link that does not fit and `find_tools`, which quote these words, say the same. No type, property, value or rule differs (2026-12-22) | the tools are not kept (rule 7), nor what they worked out (the row on reasoning above) |
| The finding on conventions delivered at no step says that `get_skill` and the tool list carry a rule where its `steps` name a step, to set the steps with `add_design_rule` again, and names `ci-gate` among the skills | it says `get_skill`, and `describe_schema` asked about one tool, carry it; the steps are set with `create_node` (type `DesignRule`, the same id). `ci-gate` was not named from the owner's word of 2026-12-12 until build-gate, which is also served as `ci-gate`, was served (build 6 step 9, 2026-12-20), and is named again, in reflow2's words | flo2-core carries a rule's lessons on those two (decided 2026-12-03), and `add_design_rule` is not kept (rule 7) |
| The finding on a recorded divergence says to run `reconcile_deployment` or `reconcile_verification` again after the fix | for `reconcile_deployment` the advice ends at the fix (built 2026-12-12, build 5); for `reconcile_verification` it is reflow2's again since 2026-12-15 (build 5 step 13) | `reconcile_deployment` is not kept (rule 7). On the owner's word of 2026-12-14 `reconcile_verification` is kept again, and its part of the advice was put back when it was served |
| The finding on a deployed release that records shipping nothing says that `release_report` answers with an empty manifest | the tool's name is left out, and the rest of the sentence stays (the owner's word of 2026-12-12) | `release_report` is not kept (rule 7) |
| The finding on components built and still `planned` says to move each one's status with `add_component` | it said to move it with `create_node` (type `Component`, its id and `status`) until `add_component` was served, and is reflow2's again since 2026-12-15 (build 5 step 16) | `add_component` was not kept when this was built (rule 7). On the owner's word of 2026-12-14 it is kept again, and reflow2's words were put back when it was served |
| The finding on parts coupled with no contract says to record one with `add_interface` plus `provides`/`consumes` | it says to record it with `add_interface` plus the `draw_edges` items `provides` and `consumes`; until `add_interface` was served it named `create_node` (type `Interface`) in its place (built 2026-12-13, build 5; `add_interface` put back 2026-12-15, build 5 step 16) | the two links are run here only as `draw_edges` items (rule 7). `add_interface` was not kept when this was built; on the owner's word of 2026-12-14 it is kept again, and its name was put back when it was served |
| `add_component`'s reply ends with a hint to run `detect_defects` (check-health) when the batch lands | no hint is given (built 2026-12-15, build 5 step 16) | `detect_defects` is not kept (rule 7); the defects are counted by `loop_status` and listed by `detect_gaps` |
| `add_interface`'s hint says the sides named are drawn, or to name them with `provided_by`/`consumed_by`, and goes on ", then run detect_defects (check-health) when the batch lands" unless the batch already said so | the hint ends before that clause (built 2026-12-15, build 5 step 16) | `detect_defects` is not kept (rule 7) |
| `add_interface`'s refusal of a side that is not there says to create it first, "or leave it out and draw `provides` later" (`consumes` for a consumer) | it says "or leave it out and draw it later with a `draw_edges` item `provides`" (`consumes` for a consumer) (built 2026-12-15, build 5 step 16) | the two links are run here only as `draw_edges` items (rule 7) |
| `close_increment`'s refusal of an increment that is already closed says "reopen it first with set_epoch_status `planned`", and its description says `set_epoch_status` reopens a deferred one | the refusal says "reopen it first with add_epoch (`status: planned`)", and the description says `add_epoch` reopens it (built 2026-12-16, the first step after build 5) | `set_epoch_status` is not kept: `add_epoch` moves an epoch's status and a move to `planned` clears the close (the owner's word of 2026-12-09; rule 7) |
| `close_increment`'s refusal of an increment that arrived says an item still owed there "is moved with schedule_for" | it says "is moved with a `draw_edges` item `schedule_for`" (built 2026-12-16) | `schedule_for` is run here only as a `draw_edges` item (rule 7) |
| `close_increment`'s refusal of an approver who is not a Contributor says "Create them with add_contributor first, or check the id." | it says "Record them as a Contributor first, or check the id.", as every approver check here does (built 2026-12-16) | `add_contributor` is not kept (rule 7) |
| `plan_epoch` takes an epoch's own fields and answers the epoch. The items an increment is to deliver are scheduled one call at a time afterwards, and what one needs first is drawn in further calls, or stays in prose | it also takes `steps`, an optional list, and its reply also holds `plan`. Each step is a record of the design, scheduled for the increment in the same call, with the needs between the steps drawn. Nothing reflow2 takes or answers is changed: an addition, set out whole in section 11 (built 2026-12-16, increment "increments have teeth", step 2) | the owner's accepted requirement that an increment's steps are given as records and each is scheduled for it in the same call, so an increment cannot be planned as a loose list in prose (rule 8) |
| No tool takes an argument that says what the caller is working on, and a write's reply says what was written and nothing about the increment it was for. The open increments are listed by `loop_status` and `graph_report`, when they are asked | every tool that writes also takes `working_on`, optional, and every write's reply also holds `increment`: which open increment is current, whether the design worked it out or the session said it, and whether the write touched it. After three writes in a row that touched no open increment, the reply asks once, in one sentence, whether to go back, add the work, start another increment or set this one aside. No write is refused for it, but for the one that goes on from an increment that is finished and not marked (since 2026-12-30, the row below), nothing is stored in the design, and on a design with no open increment the field is absent. Nothing reflow2 takes or answers is changed: an addition, set out whole in section 11 (designed 2026-12-16, increment "increments have teeth", step 3; built with that step) | the owner's accepted requirement that the person can name the increment being worked on, and that each write's reply says whether it touched that increment (rule 8) |
| `create_node` alone can be told the hash of what the caller read (`expected_content_hash`), and no read gives it. Any other write replaces what it finds, and its reply does not say when that was last changed | `create_node` takes it as reflow2 does. Every tool that writes also takes `as_read`, the marks `get_node` and `scan_nodes` give, and is refused with nothing written when a record it names has changed since; every write's reply holds `records_written`, the records it wrote, each with its mark and when it had last changed before. Set out whole in section 11 (2026-12-28) | the owner's word of 2026-12-28: several sessions work one plan, and none overwrites another's work unseen |
| A write's reply says nothing of the hub's other designs, so a need written in two of them is found by whoever happens to read both | when a write makes a requirement, a decision or a function that another design of the hub already holds, the reply names the design and the record in `held_elsewhere`. The write is never refused. Set out whole in section 11 (2026-12-28) | the owner's word of 2026-12-27: in a hub a thing is written once, in the design it is about |
| A write's reply never says that what was written belongs to a design below, and no report asks it of what stands | a new requirement, decision or finding that names one design below this one, and no other, is asked about in `may_belong_lower`; `loop_status` asks about such requirements, and those one part with its own design delivers whole, in `stands_to_others`, until a person says they stay or they go. It owes nothing and moves nothing. Set out whole in section 11 (2026-12-28) | the owner's accepted requirement of 2026-12-27, and their choice that new decisions and findings are asked about where they are written |
| Writes keep at most 64 versions of one record by themselves: after that a write is made, and its reply is the only place what it replaced appears | every version is kept, however many (2026-12-28). A write looks through the newest 64 for what it replaces, so what it reads does not grow. `snapshot_before_change` keeps the limit of 64 in one epoch | a plan several sessions keep reaches 64 in two days |
| `add_change_event`'s reply says what was recorded: the event, what it changed, the findings it answers and the checksums it accepted. Nothing in it says which increment the change belongs to | its reply's `increment` (the row above) also holds `change_touches`: every open increment the recorded change touches, each with its id and its name, the list empty when it touches none; and then `change_in_none`, the one line "This change is in no open increment." The change is recorded as sent whatever it touches: it is never a refusal, nothing is stored for it, and `loop_status` does not count it. On a design with no open increment neither is there. Nothing reflow2 takes or answers is changed: an addition, set out whole in section 11 (built 2026-12-16, increment "increments have teeth", step 4) | the owner's accepted requirement that when a change is recorded, the reply names each open increment the change touches, and says so in one line when it touches none (rule 8) |
| `set_capability_status`, `add_capability` and the generic writes mark a function built (`realized` or `verified`) whether or not a requirement is behind it, and the reply says what was written. A function nothing asked for shows only when `detect_gaps` is run, as the finding `unmotivated_capability` | the write is made as reflow2 makes it, and is never refused. On a design with an open increment, the reply's `increment` (two rows above) also holds `built_with_no_requirement` when the write left a function built with no requirement behind it: the function, by its id, its name and its status, and one line saying what to do. It is said by whichever write did it: one that made the function built, one that took the last requirement out from behind a built one, and one that took back what had set a built one aside. `detect_gaps` lists the function as before, in reflow2's words. Nothing is stored for it, and on a design with no open increment it is absent. Nothing reflow2 takes or answers is changed: an addition, set out whole in section 11. Designed 2026-12-17 and built with the step: increment "increments have teeth", step 8 | the owner's settled choice of 2026-12-16 that a function marked built with no requirement behind it is named in the reply to the write, in one line, and that the write is never refused (rule 8) |
| `add_capability` and the generic writes make a function whether or not a module delivers it, and `delete_edge` and `delete_node` take a function's last module from it, and the reply says what was written. A function no part provides shows only when `detect_gaps` is run, as the finding `unallocated_capability` | the write is made as reflow2 makes it, and is never refused. Its reply also holds `with_no_module` when the write left a function that no module delivers, on a design that holds a component or a flow: how many, the first five by id, and one sentence that asks whether a new module should deliver each or which existing one does. It is read with the gap check's own functions, so it names a function exactly where `detect_gaps` lists it. Nothing is stored for it, and whether an increment is open makes no difference. Nothing reflow2 takes or answers is changed: an addition, set out whole in section 11. Built 2026-12-18: increment "a change leaves something owed", step 7 | the owner's settled choice of 2026-12-16 that when a function is added and no module delivers it, the reply says so in one line and names the question, and the gap that lists it keeps listing it (rule 8) |
| The findings on a part floating in the spine, or at its root below its top level, say to contain it under the Project with `contains` | they say a `draw_edges` item `contains` (built 2026-12-13, build 5) | `contains` is run here only as a `draw_edges` item (rule 7) |
| The finding on a decision with two or more alternatives says to compare them with `analyze_alternatives`, then settle it with `collapse_decision` | it says to compare them, then settle it: `set_decision_status` to accepted, and OBSOLETES drawn from the chosen alternative to each other one with `review_relations`, as `collapse_decision` records it (the owner's word of 2026-12-13) | neither tool is kept (rule 7) |
| The finding on intent linked to no other intent says to work it with the link-ideas skill (`relation_candidates`, then `review_relations`) | it says to work it with `review_relations` (the owner's word of 2026-12-13) | neither the skill nor `relation_candidates` is kept (rule 7) |
| The finding on a breached key performance parameter gives as its evidence what `budget_report` answers for it | it gives what the budget of the parameter reads (built 2026-12-13, build 5) | `budget_report` is not kept (rule 7) |
| The findings on a fix with no cause, on a defect a change may have fixed, and on a defect nothing has closed say to draw INVALIDATES with the `invalidates` tool | they say a `draw_edges` item `invalidates` (built 2026-12-13, build 5) | `invalidates` is run here only as a `draw_edges` item (rule 7) |
| The finding on a rule violation ruled must-fix and not recorded fixed says to record it fixed, or waived, with `set_violation_status` | it says to write the link again with `create_edge`, `status` and `resolved_at` beside every property it already has, since a link written again keeps none it is not given (the owner's word of 2026-12-13) | `set_violation_status` is not kept, and no kept tool sets one property of a link (rule 7) |
| The finding on settled decisions still named as open questions names `what_next` among what lists decisions by name | the same; `what_next` was left out until it was served, and was put back then, with the same words in an accepted decision's settle reply (build 5 step 8, 2026-12-13) | — |
| `what_next` reads every decision, those an accepted decision has withdrawn included: one can be ranked, marked, drawn as the unexplored one or listed as shaping the design, and counts toward the scores and the count that picks the unexplored one | a withdrawn decision is in no band and counts toward nothing (detailed design 7, choice C6, which the owner's choice of 2026-12-13 extended to every band; built in build 5 step 8) | recommending a withdrawn decision is wrong, and every other report already leaves them out |
| `loop_status` adds blocks that read outside the design or keep records beside it: `behind_record`, `repaired_on_open`, `identity_on_open`, `search_index_rebuilt_on_open`, `auto_export`, `artifacts` (the registered files measured on disk), `nudge` and `nudge_advisory`, the other designs' exports (`received_waiting`, `cross_design_links`, `upstream_moved`, each finding of which is also appended to `next`), the saved copy (`sync`, `record_moved`, `unexported`, `unexported_unavailable`, `export_standing`, `ahead_of_export`), and with `since_export` what is owed beyond the committed export; each puts a line first in `next` when it is owed | none of these blocks or their lines. `since_export: true` answers `since_export_unavailable`, saying what the design holds beyond its last exported file is not listed (built 2026-12-13, build 5 step 8; reworded 2026-12-29, when the field `exported_file` came to say whether that file is behind, section 11) | `checks` reads nothing outside the design; files are not measured, and the saved copy and the session-end nudge are not carried ([detailed design 7](../detailed-design/07-checks.md), choice C4, and choice K6). What the three blocks on other designs say, `upstream_status` says, on a person's own machine from the same export files (since 2026-12-22, build 8, step 12). The fourth, `members_unlinked`, is read from the design's own pins and is given as reflow2 gives it since 2026-12-27 (the next row) |
| `loop_status`' `members_unlinked` names every pinned design whose relation nobody stated, or that is used across no interface a change could follow, each also a line of `next`; `clean` is as it was | the same, in reflow2's words and order, but one whose relation is not stated is left out where another design the call may read says it is a part of it, and where the design has no place at all, which `stands_to_others` asks (2026-12-28); and where several pins leave the same unsaid, one line names them all, where the first of them stands | asked once and answered in one design, the question is not asked again in another (the owner's requirement that a design in a hub says what it is a part of, 2026-12-27); and one question is one line, however many pins it is about (2026-12-28) |
| `loop_status` says nothing of which designs name this one, nor of a design of a hub that none names | it holds `stands_to_others` where another design names this one, where a design of the hub has no place, or where one that is a part of this one is not said to be any part here, and `clean` is then false for the last two: an addition, set out whole in section 11 (2026-12-27; on a person's own machine, and which part it is, 2026-12-28) | the same requirement |
| A design where one part is given nearly every function and holds no parts reads clean: every reading of how a design is divided needs several parts before it can speak | `detect_gaps` and `loop_status` hold `one_box` where a part with no parts inside it is given many functions, as a question for the person: `clean` and the findings are left as they are. An addition, set out whole in section 11 (2026-12-30) | the owner's requirement, accepted on 2026-12-25: the agent asks about one black box that is given many functions |
| A check that finds nothing because the design does not hold what it needs answers as one that looked and found none: a design with functions and no requirement is not told that nobody looked for functions nobody asked for | `detect_gaps`, `loop_status` and `graph_report` hold `looked`: how many checks looked, and the others by name under what is missing; the report as a document says it in a section of its own. reflow2's own sentences, its findings, `clean` and `next` are left as they are. An addition, set out whole in section 11 (2027-01-01) | the knowledge graph template's rule on absence, and the owner's choice of how it is kept (2026-12-17) |
| A reach of none from a record nothing is linked to, or from a change that names nothing it changed, reads like the reach of a change that affects nothing; and `unclaimed_findings` passes over such a change without a word | `propagate_from` and `unclaimed_findings` hold `did_not_look`: what the caller named and nothing was read from, and why. reflow2's own fields are left as they are. An addition, set out whole in section 11 (2027-01-01) | the knowledge graph template's rule on absence, and the owner's choice of how it is kept (2026-12-17) |
| No reply says that what carries a function out sits in another part than the function's own: `graph_report` counts the functions another part pulls harder, from the links between functions | `detect_gaps` and `loop_status` hold `work_elsewhere` where the things that REALIZE a function sit in other parts, or where that cannot be told, as a question for the person: `clean` and the findings are left as they are. An addition, set out whole in section 11 (2026-12-30) | the owner's requirement, accepted on 2026-12-25: a function whose work sits in parts other than its own is found and asked about |
| A number a decision states is text like any other, and nothing says whether anybody knows where it came from | the reply of a write that touched such a decision names it in `origin_not_said`, and `loop_status` names every one in `numbers_with_no_origin`, until a record joined to the decision gives it or a person said that it needs no origin. It is never refused, and `clean` and the findings are left as they are. An addition, set out whole in section 11 (2026-12-31) | the owner's accepted requirement that a decision that states a number says where the number came from, and the owner's word that it is named and never refused (2026-12-31) |
| An id in a record's text is text like any other, and a record saved without the links its own words name is answered as a complete one | the records a record's text names by exact id, where no link joins the two, are shown as linked, from the text and not confirmed, and so is the pinned design whose pull request it names: on a write's reply (`names_not_linked`), on a record read with its links and on `loop_status` (`named_in_text`). Nothing is stored or refused, and `clean` and the findings are left as they are. An addition, set out whole in section 11 (2026-12-31) | the owner's word of 2026-12-31 that flo2-core makes these links itself, marked as not confirmed, and works them out from the text |
| A decision is accepted without a word of what already rests on it: `propagate_from` tells it to whoever asks | the reply of a write that settles one says what rests directly on it, in `rests_on_what_was_settled`; with five or more built things and other decisions the write is refused until the person was asked what undoing it would cost and how far it goes, and the answer, `if_undone` of `add_decision`, is kept with the decision. An addition, set out whole in section 11 (2026-12-31) | two needs accepted from reflow2's design, which never built them (2026-12-27), and the owner's word on where the question begins (2026-12-31) |
| A requirement keeps its reason in no argument of `add_requirement`, though the record has a field for it, and nothing says which requirements have none | `add_requirement` takes `rationale`, and `loop_status` counts in `not_said_of_requirements` the accepted requirements that do not say who asked for them, why, how they are checked or which need they lead up to, and names the first five; a design that states no need is asked once whether it has one. Nothing is refused, and `clean` and the findings are left as they are. An addition, set out whole in section 11 (2026-12-31) | two accepted requirements from the systems engineering template (2026-12-17), and the owner's word on how it is asked (2026-12-31) |
| Something believed true of the world is a dated fact like any other, and nothing says what rested on it when it ends | a fact whose `fact_type` is `belief` is one. The write that ends it names everything that rested on it, in `rested_on_what_ended`, whichever tool wrote; and `loop_status` names in `rests_on_what_ended` what still rests on it directly, and does not read clean, until a person said that each stands without it. An addition, set out whole in section 11 (2026-12-31) | the owner's word on how a belief is kept (2026-12-31), on a need reflow2's design accepted and never built |
| The schema has 28 record types in one version, and what may go wrong is kept as text in some other record | flo2-core's schema has a second version, with a 29th type, `Risk`. A design made new may hold one. A design made before is written under the first version until its owner says, in an accepted decision with `moves_schema_to`, that it may hold what the second brings; until then a write of one is refused in words that say what to ask. A write that says a risk happened names what it threatened (`a_risk_happened`), and `loop_status` asks about the open ones and about what a risk that happened leaves standing (`risks`). Set out whole in section 11 (2026-12-31) | the owner's word on how a design comes to hold risks (2026-12-31); [detailed design 2](../detailed-design/02-schema.md), section 3 |
| An export's stamp says the program's version of the schema, which is every design's | the stamp says the version the design is written under, with that version's types (2026-12-31). For a design under version 1 it is reflow2's | the same |
| A check whose status says `passing` counts as passing whatever its last run said | one whose last run failed passes for nothing, in every report and gap, until a run passes: a run that skipped it is no pass, and a status set by hand is none either. No status is changed. `loop_status` and `graph_report` name what is no longer shown to work, with the check and the day, in `no_longer_shown`, and count what is only claimed in `shown_or_claimed`. Set out whole in section 11 (2026-12-31) | the owner's word on what a failed check takes back (2026-12-31) |
| `loop_status` says what the loop owes, and not in one place what is open in a design: the increment being worked on is `what_next`'s, a defect a finding's, a question `open_questions`' | it holds `open_now`, what is open in the design, or on a hub itself in each of its designs, where anything is; `clean` and `next` are as they were: an addition, set out whole in section 11 (2026-12-28) | the owner's word that a hub used to run something says what is open now (2026-12-28) |
| `loop_status` does not say which designs of a hub are worked on together | on a hub on a person's own machine it holds `designs_tied`, each two designs that records tie together, by how many and by what, where any are; `clean` and `next` are as they were: an addition, set out whole in section 11 (2027-01-01) | the owner's word that the links between a hub's designs are made as the work is recorded (2026-12-31) |
| `graph_report` answers whoever calls it, in JSON or in Markdown, about one design. Nothing shows a design, or a hub's, to somebody who does not run the program | `page` writes one page file that opens in any browser: the design and those it pins, how they stand to one another, their parts, and what is decided, required and ruled in each where the person asked for it: an addition, set out whole in section 11 (2026-12-28) | the owner's words of 2026-12-27 and 2026-12-28: people who do not run flo2-core read a hub from one page, and flo2-core writes it |
| `reconcile_artifacts` compares the registered files one by one, and nothing says which version of its source a design describes, or which files of a list no record knows | `source` keeps the version the design describes and, handed what changed since, answers which records those files stand behind and which files no record knows: an addition, set out whole in section 11 (2026-12-28) | the owner's choice of 2026-12-27: a design of something others change says how far behind its source it is, and the list of what changed is handed in |
| `loop_status`' `served_by` gives `reflow2_version`, the program file's date (`binary_mtime_unix`) and whether the file was replaced, by the kernel's mark on `/proc/self/exe` or, failing that, by its size and date against those read at start; when it was replaced or that cannot be told, `stale_note` and a line first in `next` say so and to refresh with `--stop-shared` | `served_by` gives `flo2_core_version` and `stale`: whether the program file was replaced, by the kernel's mark alone, `null` where that cannot be read; the note and the line say to restart the server (built 2026-12-13, build 5 step 8; the owner's choice of that day). Through the holder, `stale` is also true when the program a session started is another than the holder's, by its size or its time of change (built 2026-12-18, build 6 step 7; [detailed design 13](../detailed-design/13-host.md), R7) | the file's date and fingerprint are reads outside the design that the kernel's mark makes unneeded on Linux (choice C4); flo2-core has no shared server to stop |
| `loop_status`' `session.seat` is the server's own handle for the session, always present | the seat the host sent with the call, empty when none was | flo2-core names no seat of its own (interface 9) |
| `loop_status`' time is 20 seconds unless the call or the server's `REFLOW2_LOOP_STATUS_BUDGET_MS` sets another (`time_budget.set_by`: `argument`, `server` or `default`) | the call's `time_budget_ms` or 20 seconds: `set_by` is `argument` or `default` (built 2026-12-13, build 5 step 8) | a server-wide setting read from the environment is not carried; no other report reads one |
| `loop_status`' lines in `next` point to `detect_defects` and the check-health skill for the defects, to `frontier` for where a deferral resumes, to `reconcile_verification` for feeding a real run back, to `repair_report` for the patches, to `reconcile_artifacts` for the claims never checked, and say to close a follow-up or a deferral with `invalidates` and to draw `answers`; a section's `not_computed` entry names `confirmation_ledger` or `detect_defects` as its own call; the checks' digest and the open increments name `graph_report` for the full list | the defects line gives the count alone; the pointer to `frontier` is left out; the pointer to `repair_report` was left out until it was served and is reflow2's again since 2026-12-15 (build 5 step 15); the pointer to `reconcile_verification` was left out until it was served and is reflow2's again since 2026-12-15 (build 5 step 13); `invalidates` and `answers` are named as `draw_edges` items; a section whose call is not kept names `loop_status` with a larger `time_budget_ms`; the pointer to `reconcile_artifacts` was left out until it was served and is reflow2's again since 2026-12-15 (build 5 step 10); the two pointers to `graph_report` were put back when it was served (2026-12-14, build 5 step 9) | none of the five tools was kept when this was built; `reconcile_artifacts` was kept and not served until build 5 step 10; `invalidates` and `answers` are run here only as `draw_edges` items (rule 7). On the owner's word of 2026-12-14 `reconcile_verification` and `repair_report` are kept again: each pointer was put back when its tool was served (build 5, steps 13 and 15, both built) |
| `reconcile_artifacts` called with no observation measures every registered file itself, on a server that holds the project's folder, and says so under `measurement` (basis `measured`) | no observation is refused, in reflow2's own words for a server that holds no folder ("nothing to reconcile: this server does not hold the project tree …"), before the design is read; `measurement` always says the observations were the caller's (built 2026-12-15, build 5 step 10) | nothing is measured here: a checksum comes from the caller only, to start (detailed design 6, choice K6; interface 17, section 9; decided 2026-12-14) |
| `graph_report` adds, beside the report, `behind_record` (what the store holds that the saved record does not) and `export_standing` (whether a saved copy is current), and its document ends with a note when the shared record moved | neither block, and no such note; `served_by` is given as `loop_status` gives it (built 2026-12-14, build 5 step 9) | `checks` reads nothing outside the design, and the saved copy is not carried ([detailed design 7](../detailed-design/07-checks.md), choice C4) |
| `graph_report`'s trajectory says, on the band for seams, that `seam_coverage` with an `altitude` asks the question one level up, and on the band for what is built, that `coverage_report` names the files nothing points at; its document says `maturity_report` carries the full reading | the first and the third sentence are left out; the rest of each caveat is reflow2's (built 2026-12-14, build 5 step 9). The sentence on `coverage_report` is reflow2's again since 2026-12-15, when build 5 step 14 served the tool | `seam_coverage` and `maturity_report` are not kept (rule 7). On the owner's word of 2026-12-14 `coverage_report` is kept again |
| `graph_report` fails the whole call when one of the gap or defect checks behind its counts fails | it answers what ran and names each check that did not under `not_computed`, a field present only when one did not (built 2026-12-14, build 5 step 9) | a shorter list must never read as a quieter design (interface 6, rule 3), as `detect_gaps` has it |
| `graph_report`'s `allocation.modularity` differs in its last digit between reflow2's own calls on one design (measured 2026-12-14: two values in 18 calls on one real design) | one number, the same on every call, equal to one of reflow2's two (built 2026-12-14, build 5 step 9) | the weights are summed here in the order of the capabilities' ids; why reflow2's sum moves was not established |
| On a person's own machine, a design that pins others stands in for a hub, for reading only ([interface 8](08-find-a-design-by-its-id.md), section 3): it is so here since 2026-12-22 (build 8, step 12), and what differs is in this row and the six below. A pinned design's export, one file or a folder of one file for each record and link, may be of any size; a pipe or a device at the path, or in the folder, is opened, and waited on; and a folder is read as it is found, in the middle of being written too | an export over 128 MiB, what is no file and no folder, and a folder that holds such a thing, more than 500,000 files and folders, or folders more than eight deep, are not read: `unreadable`, with why in the words after reflow2's, in `upstream_status`, `external_dependency`, a search's `not_searched` and the refusal of a call aimed there. A folder is read once nothing in it has changed for a quarter of a second, and one still changing after five seconds is `unreadable` in the same way | a read that never ends would hold the call and every other that asks for a file; no design measured has an export half that large (interface 11, section 8); and a folder read while it is written would give some of one design and some of another, which nobody ever saved |
| Of the designs a design pins, `upstream_status` and a search over them read the first sixteen; the others are named in `not_read` or `not_searched` | every one is read, until the call's 25 seconds are over, and those left then are named in the same places, with those words (built 2026-12-28) | a count bounds what a pass may cost badly: sixteen exports of a hub of 28 took 0.05 seconds, and twelve designs were never looked at ([interface 8](08-find-a-design-by-its-id.md), section 3, "How many are read") |
| A pin's path that does not begin at the root of the disk is read from the folder the program was started in | it is read from the design's own folder, and where nothing is there from the folder the program was started in; and a path of another machine that finds nothing says where the export stands in the design's own folder, when it does (built 2026-12-28) | a hub's folder copied to another machine, or asked from another folder, found none of its designs ([interface 8](08-find-a-design-by-its-id.md), section 3, "Where a path is") |
| `search_design` with `tracked_designs: true` whose arguments do not fit is answered: no hits, and the same refusal under `failed` for this design and for each pinned one | it is refused once, as any call whose arguments do not fit | the arguments are checked once for a call, before any design is read (interface 7, rule 11), as they are for a search through a hub |
| A link that names a record a pinned design's export does not hold is refused by `review_relations` once the link's own ends are found, and by `add_decision` after its check for a near duplicate | it is refused before the write begins, in reflow2's words, so of a call with two faults this may be the one named first | no other writer of the design waits while a file is read ([detailed design 12](../detailed-design/12-callpath.md), "A design that pins others") |
| A pinned design's `loop_status`, read from its export, counts a session that has seen no call | its `session` holds the caller's own counts, as through a hub | a call is counted where it was made (the row on its `session` on a member, below) |
| A pinned design at a server is asked for over the network on a person's own machine, by `upstream_status` and `external_dependency`, with the key stored for that server: `unreachable`, `refused` or `unreadable` by what it answered | no server is asked: `not_observed`, with why, and never `unchanged`. A search and an aimed read say `not_reached`, as in reflow2 | flo2-core makes no network call (interface 8, rule 1; [detailed design 9](../detailed-design/09-hub.md), section 7) |
| A read through a hub is allowed 25 seconds unless the server's `REFLOW2_HUB_VIEW_BUDGET_MS` sets another, and `time_budget.set_by` says `server` when it does | 25 seconds, or `loop_status`' `time_budget_ms` and 5 more, as in reflow2: `set_by` is `argument` or `default` (built 2026-12-22, build 8, step 3). flo2.io's own setting is 25 seconds | a server-wide setting is not carried, as for `loop_status`, in the row above on its time |
| A read of every design of a hub gives each design the whole of `budget_chars` and holds nothing of what they come to together, but for `search_design`: `graph_report` over twelve designs asked at 700 characters is about 150,000 (measured 2026-12-24) | the whole reply is held to the size, and to 27,000 characters where the tool takes none: each design has a fair share, is asked again at it, and what is still over keeps whole fields and names the others under `held_to_a_share`, with the call that answers all of it (built 2026-12-24; [interface 8](08-find-a-design-by-its-id.md), section 3). A reply that fits is reflow2's | a client refuses a reply that is too long whole, and a reader who is given nothing cannot ask for less; the owner's word of 2026-12-24 |
| A reply shortened to its size cuts every text over 80 characters, an id among them, and its note says every id is untouched: at 5,000 characters `graph_report` on a design of 3,638 records, 861 of them with a longer id, cut 30 of the 163 ids it gave (measured 2026-12-24, with flo2-core, which had the same rule) | an id is whole at any length, by the field it is in or by its shape, one word with a `:` in it; prose is cut as reflow2 cuts it (built 2026-12-24) | an id that is cut names no record, and nothing can be opened by it; the owner's word of 2026-12-24 |
| When the time of a read through a hub ends while a design is answering, reflow2 lets that design's answer come, however long it takes, for its own read does not look at the clock | the read stops at its next pull, and the design is named in `not_reached` with `started: true`, the words reflow2 has for a design whose turn had begun. A read that had come to its end by then is answered (built 2026-12-22, build 8, step 3) | interface 8, rule 5: one slow member would otherwise lose the whole answer, which is what the clock is for |
| `loop_status`' `session` on a member says the session was not counted, since reflow2 runs a member's call in a session of its own, and a call aimed at a member is not counted on the hub's | it holds the caller's own counts on this connection, on any design of the hub; and each call is counted once, whichever design it ran on. A call refused for where it is aimed is not counted, as in reflow2 (built 2026-12-22, build 8, step 3) | detailed design 12, choice P5: a call is its caller's, whichever design it ran on |
| Where a gateway sends the calls of several callers over one connection, `loop_status`' `session` counts them all as one session's: its `reads` and `writes`, and with them whether a write is owed after many reads. The calls refused before a design is named count towards the hints of all of them too | each seat the gateway names is counted apart, and a call that names none is counted as the connection's own; the `note` on a caller's first two calls says that at most one call of this caller came before, where reflow2 says that the server has seen none (built 2026-12-28) | the owner's word of 2026-12-28: what a caller is told it has done is what it did itself |
| The end-of-batch hints are offered on every write to a member when the call names no seat, for the same reason | they are held back from the connection, as they are on any design; a call that names a seat, as flo2.io's gateway does, is answered as reflow2 answers it (built 2026-12-22, build 8, step 3) | detailed design 12, choice P3 |
| `arrival_delta`'s note on outstanding items whose check passes with nothing on disk realizing them says to say so with `set_capability_delivery(<id>, "model")` | it says to say so with `create_node` (type `Capability`, that id, `props` `{"delivery": "model"}`); the rest of the note is reflow2's (built 2026-12-14, build 5 step 9) | `set_capability_delivery` is not kept, and `create_node` sets the same field (rule 7) |
| `closure_report`'s reason a budget judged by its heaviest path cannot be judged says to draw DEPENDS_ON among the contributors (`depends_on`) | it names `depends_on` as a `draw_edges` item; the rest of the reason is reflow2's (built 2026-12-14, build 5 step 9) | `depends_on` is run here only as a `draw_edges` item (rule 7) |
| The finding on prohibitions written only in prose says a Constraint can `constrains` what it binds, and to draw `constrains` to it | it says a Constraint can CONSTRAIN what it binds, and to join it with a `draw_edges` item `constrains` (built 2026-12-13, build 5) | `constrains` is run here only as a `draw_edges` item (rule 7) |
| The findings on a need delivered only by internal work, on published contracts nothing verifies, on a design that publishes no boundary, and on a published contract that does not say what two systems must agree on say to set the property with `set_artifact_intent`, `set_interface_designation` and `set_interface_spec` | the first three say to set it with `create_node` (type `Artifact` or `Interface`, its id, and the property), which keeps what it does not name (built 2026-12-13, build 5); the fourth said the same until `set_interface_spec` was served, and is reflow2's again since 2026-12-15 (build 5 step 16) | none of the three was kept when this was built (rule 7). On the owner's word of 2026-12-14 `set_interface_spec` is kept again, and its pointer was put back when it was served |
| The sentence on how to park a finding, given once in `detect_gaps`' reply, in the description `gap_to_prompt` phrases a parkable finding from, and in an orphan defect's repair (counted by `loop_status` and `graph_report`; build 5 step 7), says a parked record is counted in `swept.parked`, and that closure_report's traceability leg reads the same ruling | it says a parked record is no longer listed as open, and leaves out the first clause for good; the second was left out until `closure_report` was served, and is back (the owner's word of 2026-12-13; put back 2026-12-14, build 5 step 9) | `swept.parked` is a field of `detect_defects`, which is not kept (rule 7). The words a finding is phrased from change with it, so a prompt's id, a hash of its text, is not reflow2's for a parkable finding |
| `detect_gaps` fails the whole call when one of its checks fails or runs out of time | it answers what ran and names each check that did not under `not_computed`, a field present only when one did not (built 2026-12-13, build 5). When nothing is listed and a check did not run, `empty_because` says that checks did not run, in flo2-core's own words, never that no gap is open (2026-12-15) | a shorter list must never read as a quieter design (interface 6, rule 3) |
| `acknowledge_gaps`' refusal of an approver the design does not hold says to create them with `add_contributor`; its note on acknowledgements that name nobody says `check_intent_authority` will report them | the refusal says to record them as a Contributor first; the note leaves the clause out (built 2026-12-13, build 5) | neither tool is kept (rule 7) |
| `propagate_from` carried on from a design this one has as a part, where nothing here records what requires that part, says to record it with `require_resource` | it says to record it with a `draw_edges` item `require_resource` (built 2026-12-12, build 5) | `require_resource` is run here only as a `draw_edges` item (rule 7) |
| A change's spread carried into a hub's other designs has no time limit when the call was aimed at one design; in a read of every design it has that read's | it has the 25 seconds of a read of every design, counted from when the call arrived, whichever design the call was aimed at. A design not reached by then is named in `not_reached`, with `entered_at` when it is known where the change goes on in it, beside `time_budget`, the names a read of every design uses; they are there only then. The call's own design is answered whole (built 2026-12-22, build 8, step 4) | [detailed design 9](../detailed-design/09-hub.md), choices H2 and H3 |
| A design that cannot be opened while a change's spread is carried on is asked for again each time the walk comes from another design | it is asked for once in a walk, and its row, with why, stands for each design the walk came from, as in reflow2 (built 2026-12-22, build 8, step 4) | the same choices. A host with no place is not asked over and over within one call |
| `propagate_from`'s reply says what a change reaches as records: the counts by distance, the records one link out, the risk and boundary crossings, the interfaces reached, the designs the change goes on into and what is to be redone. Nothing in it says which increments the change reaches: an increment shows only as one record among the others, when the walk reached its own record and the reply lists that row | its reply also holds `increments_reached`: every open increment the radius reaches, each with its id and its name, and how many records of the radius the field was made from. It is made from the whole walk, whatever the reply shows of it, and it is outside the size the reply is held to. It is there, with an empty list, when the radius reaches none, and absent on a design with no open increment, where the reply is reflow2's byte for byte. Nothing is stored for it, and nothing reflow2 answers is changed: an addition, set out whole in section 11 (designed 2026-12-16, built with step 5 of the increment "increments have teeth") | the owner's accepted requirement that the blast radius of a change names the open increments it reaches (rule 8) |
| `propagate_from` says what a change reaches, and nothing of what whoever makes it has to keep to | its reply holds `works_within` where the change starts from a function, a part, or what carries one out: the part each function is given to, what that part may use, and the specs of its interfaces. An addition, set out whole in section 11 (2026-12-30) | the owner's requirement, accepted on 2026-12-25: before work on a function the agent is handed its part and that part's interfaces |
| `what_next` ranks the open decisions in four bands and says nothing of an increment. What is scheduled shows only as two more points in the score of a decision that governs a scheduled record | its reply also holds `current_increment`: the current increment, by its id and its name; how many items are scheduled for it and how many of them are delivered; and the ones not yet delivered, in the order their needs give, the first `limit` of them. The current increment is the one the session said, while it is open, and otherwise the first in the line that has unfinished work: the one reading a write's `increment` is made from. The field is the first member of the reply as the program writes it. With open increments and none current it says so in one sentence; a session whose increment is no longer open is told so in `no_longer`, the sentence a write says; on a design with no open increment it is absent, and the reply is reflow2's byte for byte, unless the session holds such an increment. The four bands, their order and every other field are reflow2's, and nothing is stored for it: an addition, set out whole in section 11 (2026-12-16, with step 6 of the increment "increments have teeth") | the owner's accepted requirement that `what_next` ranks first what is scheduled for the increment being worked on, so asking what is next answers inside the plan (rule 8) |
| `set_requirement_status`, `add_requirement`, `set_decision_status` and `add_decision` accept a record and say nothing of an increment. A record is scheduled by a call of its own, and a reply never says that an accepted record is scheduled for nothing | each takes one optional argument more, `scheduled_for`: the id of an open increment, for which the record the call leaves at `accepted` is scheduled in the same call. A call that names an increment and cannot be scheduled there is refused with nothing written. On a design with an open increment, the reply of a write that leaves a requirement or an idea newly accepted and scheduled for nothing says so once, in one member of the field every write holds (`increment`), names the open increments and asks which it goes to and names the call that places it; that is said for `create_node` and `create_nodes` too. A call that sends no `scheduled_for` writes what reflow2 writes, on a design with no open increment its reply is reflow2's, and nothing is stored: an addition, set out whole in section 11 (2026-12-17, with step 7 of the increment "increments have teeth") | the owner's accepted requirement that the act of accepting names the increment the work goes to, that the person is asked once when none is given, and that nothing is guessed or placed by itself (rule 8) |
| `loop_status` lists the open increments and what is scheduled for each. `graph_report` does too. Neither says what is accepted and scheduled for none | on a design with an open increment each reply also holds `accepted_unscheduled`: how many requirements and ideas are accepted and scheduled for nothing, and the first ten of them; `graph_report` with `include_open_increments` lists every one. It is not counted against `clean` and adds no line to `next`. On a design with no open increment it is absent, and the reply is reflow2's byte for byte: an addition, set out whole in section 11 (2026-12-17, with step 7 of the increment "increments have teeth") | the owner's accepted requirement that a report lists everything accepted and scheduled for nothing, as the net behind the ask (rule 8) |
| The note on the near-match check a generic write does not run ends by pointing to `relation_candidates` | the sentence is left out (built 2026-12-11) | `relation_candidates` is not kept, and no kept tool ranks the records one may duplicate (rule 7) |
| `search_design` with `tracked_designs`, hosted, says the server holds many designs and that `not_searched` names the pinned designs | the note says the server does not read the export file a pin names, that the search covered this design only, that `not_searched` names its pinned designs, and to search them through a hub's address. Of a design that pins none the note is reflow2's own for that case on a person's own machine, that there was nothing to add; reflow2 hosted points to a list the reply does not hold. On a person's own machine the pinned designs are searched, as in reflow2, since 2026-12-22 (build 8, step 12) | hosted, no path a pin names is opened (interface 8, section 2), and a reply names nothing it does not hold (reworded 2026-12-07 and 2026-12-22) |
| **Hosted, a pinned design is reached another way.** Served for others, `upstream_status` and `external_dependency` in reflow2 reach no server, and answer `refused` for every design watched at an address | flo2-core reads the design through the finder, by the id the pin names (`graph_id`), when the call may read it, and answers as reflow2 does of one it read: `moved`, `unchanged` or `never_seen`, a link's far end gone or moved, a baseline taken (built 2026-12-22, build 8, step 2; compared with 90 captured calls, `crates/tools/tests/reflow2_pins.rs`). On a person's own machine both read the export file the pin names, as reflow2 does (step 12; `crates/host/tests/reflow2_local_pins.rs`) | the owner's decision of 2026-12-22, from the one of 2026-12-02 ([interface 8](08-find-a-design-by-its-id.md), section 8): a design held by the same server can be read there, so saying that nothing is known of it would be less than is known |
| Hosted, a pinned design that could not be read is `refused` in `upstream_status`, or, watched at a path a design came with, `missing` or `unreadable` by what is on the server's own disk | a pinned design the finder does not give is `not_observed`, reflow2's own finding for one nobody could look at: its sentence, which names the place, then why the design was not reached. It is counted, and a link into it is reported, as reflow2 does for one that could not be read. A pin that names no design's id is `not_observed` for that reason, and `graph_id_mismatch` cannot be, since a design is found by its id. On a person's own machine a file's states are reflow2's: `missing`, `unreadable` and `graph_id_mismatch` | hosted, nothing is read from a path or fetched, so nothing can be said of a file or a server; never `unchanged` ([detailed design 9](../detailed-design/09-hub.md), section 3) |
| `external_dependency` requires `name`, `source` and `version` each time, and `create_node`, `create_nodes` and `replace_text` write any value over the hash a pin keeps | **a pin already here is declared again by its `id` alone** (2026-12-31; reported from use, F-006): what is left out is kept and the hash is taken again. A pin that is not here needs all three, and a call without them is refused by name. The three generic writers refuse a call that would change `design_export_hash` or `design_address_hash` on a pin, naming `external_dependency`; the value already there sent back is let through, and an import takes the hashes its file holds | the hash says this design looked at the other as it stands, so only the call that looks may write it, and that call must be a small one |
| `external_dependency`'s `address_baseline`, when none was taken, says `unreachable`, `refused` or `unreadable`; of a design watched at an export file it says nothing, taken or not | its state is `not_observed`, and its note says why the design was not reached. Of a design watched at an export's path, `export_baseline` says when no baseline was taken, and is absent when one was: on a person's own machine with the file's state, `missing` or `unreadable`, and why (since 2026-12-22, build 8, step 12; until then no file was opened there) | a watch recorded with no baseline is said, and not left to be found |
| `upstream_status`'s finding `not_watched` ends by offering `design_export`, "pointing at its committed export also works"; `no_interface_to_follow` names `mirror_surface` and the link-projects skill | the first sentence is left out, and so are the tool's and the skill's names (2026-12-22) | flo2-core reads no export a pin names, and neither the tool nor the skill is kept |
| The text index is rebuilt only at open, and `search_design`'s reply says nothing of it | an index rebuilt for an answer is reported beside it as `index_rebuilt`: one sentence for each rebuild, with why, present only on that answer (decided 2026-12-07). In a search of every design of a hub it holds those sentences by design (2026-12-22) | the index is checked, and rebuilt if it cannot be trusted, during a call ([detailed design 5](../detailed-design/05-search.md), choice T7), and a rebuild is reported beside the answer (its section 5) |
| `scan_nodes` asked for a `node_type` the schema does not declare answers an empty list (`total` 0), though its own description of `node_type` says an unknown one "is refused rather than answered empty" | refused, in `get_node`'s words for an unknown type: that it is not a node type, the nearest names, every known type, and `describe_schema`. With `level`, reflow2's refusal of the level still comes first (decided 2026-12-07) | the description is served unchanged (rule 1), so the code keeps it; "no such type" and "none of that type" are different facts |
| Every tool reflow2 serves is there, so its replies name any of them: a refusal's pointer, the tools that write a record type (`written_by`, and `no_typed_writer` saying `create_node` does) or draw a link type (`drawn_by`) | until each kept tool is served, a reply names only the ones that are (rule 7). The writing tools come with build 4 of 8; until `create_node` was served (2026-12-11), a record type no served tool writes answered `written_by` empty with no `no_typed_writer`, and since, it says `create_node` does, as reflow2 says it (decided 2026-12-08). The import's pointer to `delete_edge` and `draw_edges`' to `create_edges` came back when each was served, later that day | a pointer to a tool that is not there sends an agent to a call that fails |
| `describe_schema` asked about one tool gives the lessons the design holds for it; with none, `none_because` says the design holds no lesson for the tool and how to record one, naming `add_design_rule`. The full form says where the lessons are (`where`): appended to the served description, as tools/list carries them | since build 6 of 8, step 3, the lessons are read, ranked and cut as reflow2's. Both forms carry them as records (`items`), and the full form's `served` is the entry as listed; the note says they are given here and not appended to the description, because the tool list is the same for every design; `none_because` names `create_node` for a design rule. From 2026-12-08 until step 3 the block said this build did not read a design's lessons yet | the tool list carries no lessons (section 9, decided 2026-12-03), so a note pointing there would send an agent to a description without them; `add_design_rule` is not kept (rule 7) |
| `get_skill` serves 36 skills, and its refusal of a name lists them | the twenty kept (interface 16): fifteen from step 3 of build 6, build-gate with them since step 9 (2026-12-20), which built its script, and since 2026-12-25 design-an-argument, design-a-proof, design-a-phenomenon and work-a-proof-hole; then flo2-core's own, bring-in-a-sysml-model and show-a-design-to-a-reader, the second also answered as `reader`. A name that is none of them, or a skill reflow2 serves and flo2-core does not keep (`impact-check`, `check-health` and the others), is refused in reflow2's words, listing those kept (the fifteen from step 3 until step 9, when `ci-gate` and `build-gate` were refused so). onboarding is served as where-does-it-go, and ci-gate as build-gate, each under both names, the reply's `name` the kept one and `requested_as` the name asked; a lesson filed under `onboarding` or `ci-gate` is given at the skill kept under it (decided 2026-12-18, choices S5 and S6 of detailed design 10). Beside the text, the reader's lens and the design's lessons are reflow2's, the lessons withheld from the end of their ranking at the size asked | the texts kept are the sixteen decided on 2026-12-02 and 2026-12-18, and the four prepared on 2026-12-25; a skill is not served before the owner has read its text and its step is built (interface 16, rule 7) |
| In a folder with no design, started so as not to make one (`--only-if-present`), reflow2 lists two tools of its own, `describe_designs` and `reflow2_start_design`, and answers every other "tool not found"; one call at a time (`--call`), it refuses a read and creates nothing | every tool is listed; a read is refused, saying there is no design at that place yet and that the first write makes one, and nothing is made. `get_instructions`, `get_skill`, `find_tools` and `describe_schema`, which say how to work with a design, are answered as on an empty one (since 2026-12-30; until then they were refused too, and nobody could read the skill that starts a design; [detailed design 13](../detailed-design/13-host.md), section 5) | neither of reflow2's two tools is kept; the plugin makes no design in a folder until the first write, so no tool asks for one to be started |
| Started with no place named, reflow2 keeps the design at `./.reflow2/graph` in the folder it was started in, whatever that folder is | started with no place named in its own plugin's folder (the folder `PLUGIN_ROOT`, or Claude Code's `CLAUDE_PLUGIN_ROOT`, names, or one below it), as a client that follows the Agent Plugins specification starts a plugin's server, flo2-core keeps no design there: once the session is open it asks the client for its folders (`roots/list`) and keeps the design at `./.flo2/graph` in the first, through the holder of that place. A client that offers none is listed every tool, and every call that needs a design is refused, saying the program was started in its plugin's folder, why it found no folder, and that nothing was read or written; a call from the shell started there is refused before it runs. Started anywhere else, as Claude Code starts it, nothing changes (built 2026-12-20, build 6 step 9; [detailed design 13](../detailed-design/13-host.md), "The plugin files (R9)") | the plugin's folder is shared by every project, so a design kept there would be one design for all of them; no tool and no argument is added |
| Several sessions on one machine share a design through a shared server on a loopback port, up for two hours, which treats whoever connects as the person; a call from the shell on a design a server holds copies the whole store to read it, and refuses a write | every session goes through a holder the program starts itself, on a socket only the person's account can open, which stops 60 seconds after its last session; a call from the shell goes through the holder when one runs, as a session of one call, reads and writes alike, and never starts one. No tool answers otherwise (built 2026-12-18, build 6 step 7; [detailed design 13](../detailed-design/13-host.md), R7) | reflow2's port lets any account on the machine that finds it write as the person |
| `get_instructions` lists a section for an agent that reaches reflow2 through a terminal command (`vscode-terminal-route`), and its note says the skills come from `list_skills` / `get_skill` | the section is not listed, and the note says the skills come from `get_skill`; every other word, the sections and the pointer beside them are reflow2's (choice S3 of detailed design 10; built in step 3 of build 6) | the terminal route is reflow2's own way of being reached; `list_skills` is not kept |
| The text a new connection is first given carries a line on whether a reminder at the end of a session is installed, and the line heading the skills points to `list_skills` and `find_skills`; the skills listed are reflow2's 36 | the line on the reminder is not carried; the heading names neither tool; the skills listed are the ones served, each with its line on when to reach for it, in the order `skills` holds them. Every other word is reflow2's (built in step 3 of build 6) | no such reminder is installed by flo2-core ([detailed design 12](../detailed-design/12-callpath.md)); neither tool is kept; a skill not served is not named (interface 16, rule 7) |
| `draw_edges` runs 30 typed link tools as items, checks an item's arguments against that tool's own and refuses them in the tool's words, points to `create_edges` for a link no helper draws, and answers the two retired ones with a notice | it runs all 30 (detailed design 6). For the 27 not served on their own, a refusal of an item's arguments says they do not fit the arguments `draw_edges` takes for that tool, without the advice about a client's tool list; an item is to be sent again, not called; the pointer to `create_edges` waits for it to be served; the retired two are names it does not run; a move's note on the levels says what the mismatch is, where reflow2 points to `hierarchy_issues` (decided 2026-12-09); its pointer to `add_component` for setting the levels was left out until that tool was served and is back since 2026-12-15 (build 5 step 16) | no list publishes those arguments, so "its published input schema" would point to nothing; a pointer to a tool that is not there sends an agent to a call that fails (rule 7) |
| A record keeps two times, when it was created and when it last changed (`server_created_at`, `server_changed_at`), and no other; a write that changes nothing of a record leaves them as they were | two more are kept beside each record, outside its properties: when its words last changed, moved by a write that changes a full-text property, and when it last answered, written when its kind says a file or a check answered (a checksum accepted, the same one again included; a run recorded as `passing` or `failing`, the same one again included; a check stamped as compared on a recording pass; [interface 13](13-what-a-kind-offers.md), section 2). The answer time is written even when nothing else of the record changes, so such a write commits with an empty list of changes, and no change record and no rule comes of it. The newest of these times is kept in the design's `meta`, so neither goes back within a design. No reply shows either time but through the fields named in the rows below, and an export asked for them by name ([interface 3](03-read-view-and-write-batch.md), rule 9; added 2026-12-17, with step 1 of the increment "a change leaves something owed") | the two times tell a file or a check that has answered since its source's words changed from one that has not, which is what the increment reads; reflow2 keeps nothing to tell it by |
| `export_graph` with `stamps` writes two times into each record, `server_created_at` and `server_changed_at`, with its seal. It keeps no time of when a record's words last changed or of when it last answered, and takes no argument that asks for one | it takes one optional argument more, `words_and_answer_stamps`: with it and `stamps`, a record that holds either of those two times carries it too, as `server_words_changed_at` and `server_answered_at`, beside the two reflow2 writes and inside the content hash; `import_graph` stores them as the record's times again and never as properties. Without the argument an export is reflow2's, with `stamps` and without, whatever times the records hold; the argument given without `stamps` carries nothing more (section 11; [interface 11](11-the-import-and-export-file.md), section 3, rule 4, and section 4, rule 9; added 2026-12-17) | the times are what the increment "a change leaves something owed" reads to say what a change left owed, and a copy of a design that lost them would read everything as owed or nothing. They are off unless asked for by name because the file made with `stamps` is the one handed to reflow2 0.105.0, which reads a file that carries the two names with no fault and keeps them as properties the schema does not declare ([interface 11](11-the-import-and-export-file.md), section 7, measured 2026-12-17) |
| A write that sets a property named `server_words_changed_at` or `server_answered_at` is an ordinary write of a property the schema does not declare, and it is stored (measured 2026-12-17 with `create_nodes`) | refused, as a write of `server_created_at` is, in words of its own: the name is a time flo2-core keeps itself and a write cannot set or move it ([interface 3](03-read-view-and-write-batch.md), rule 9; added 2026-12-17) | a caller that could write the time could mark its own work as answered. No design reflow2 wrote holds a property under either name unless it imported a flo2-core export made with `stamps`; from such a file the two arrive here as times |
| `get_node` and `export_graph` say nothing of who a record or a link was last changed for: an author link says who a record is credited to, and nothing says it of a link | each takes one optional argument more, `last_written`. With it `get_node` says beside the record's properties, and beside those of each link it lists, the person the last change was for and the agent it went through, "unknown" where nobody was named; and `export_graph` carries the same in the file, outside the content hash, for `import_graph` to keep as brought in. Without it both replies are as they were (section 11; added 2027-01-01) | every fact a design holds has somebody behind it, and a reader who doubts one has to be able to ask whom. It is shown only when it is asked for, since it names people and most reads do not need it (the owner's word of 2027-01-01) |
| `export_graph` writes a design in one form, its own JSON document | with `format` `sysml` it answers the design as SysML version 2 text and a `report` of what was left out or written in another form, or writes the text to the file `path` names. Left out or `json`, it is reflow2's export (section 11; added 2027-01-01) | whoever works in that language can be handed a design without learning this one (the owner's increment of 2027-01-01) |
| `acknowledge_gaps` records each acknowledgement as a decision under the gap id it is given, and its reply says what it wrote | the same, and an acknowledgement given under the id of an item that stands unanswered behind a source (made from the source, the item and the time the source's words last changed), or under the source's id for every item behind it, is also one of the two answers a person gives in words: while the source's words stand, the item, or every item behind the source, no longer stands unanswered, and the reply holds `recorded_answers`, naming each such answer. The tool takes no argument more. So is one given under the id that says a design of a hub belongs to nothing (`stands_to_others`, 2026-12-27). Given under any other id, the reply is reflow2's byte for byte: an addition, set out whole in section 11 (2026-12-17, with step 2 of the increment "a change leaves something owed") | the increment's detailed design, accepted by the owner on 2026-12-17: a person who looked and found nothing to change answers in words, and the answer lapses when the words change again |
| A write's reply says nothing of the files and checks behind a requirement, a decision or an interface whose words it changed | a write that changed the words of a requirement, an accepted decision or an interface holds `left_unanswered` when something behind it on the direct thread has not answered since: for each such source how many, the first five and the ids that answer them in words, read within an allowance of its own of 96 stored items; or `not_read` alone, with the reason, when what it left could not be read (an import, a write of more than 10,000 changes, a reading that failed). Every other write's reply, a read's and a refusal are as they were: an addition on every write, set out whole in section 11 (2026-12-17, with step 3 of the increment "a change leaves something owed") | the owner's choice of 2026-12-17 for the increment's step 3, an allowance of its own beside the bound on what a call reads outside its handler (section 11) |
| `detect_gaps`, `loop_status` and `export_graph` say nothing of what stands unanswered behind a source whose words changed: reflow2 keeps no time to tell it by | `detect_gaps` and `loop_status` each hold `unanswered` when something stands unanswered: how many sources and items, and the first five sources with the ids that answer them in words; on `loop_status` `clean` is then false. `export_graph` without the two times holds `unanswered_left_out`, the count its file cannot say. When nothing stands unanswered none is there, and the reply is reflow2's byte for byte: additions, set out whole in section 11 (2026-12-18, with step 4 of the increment "a change leaves something owed") | the owner's settled choices for the increment's step 4 (section 9) |
| `loop_status` says nothing of when the files were last compared with the design or the test results last fed back: reflow2 keeps no mark of either run | `loop_status` holds `carriers_overdue` when `reconcile_artifacts` or `reconcile_verification` has not run for more than 10 change records: for each of the two, how many change records were made since it last ran on this design, or every change record the design holds when it never ran here, and whether it is overdue; and `clean` is then false. Each of the two marks a complete, recording run (`record_events` and `exhaustive` both true) in the design's `meta`, an empty one included; a look or a partial sweep does not. When neither is overdue none is there, and the reply is reflow2's byte for byte: an addition, set out whole in section 11 (2026-12-18, with step 6 of the increment "a change leaves something owed") | the owner's settled choices for the increment's step 6 (section 9) |
| `loop_status` says how the design stands to its committed export only when the server was started with a setting that keeps that file current (`auto_export`, `export_standing`) | `loop_status` holds `exported_file` once the design was exported to a file on a person's own machine: which file, and whether it is current, behind, changed by something else, both, missing or unreadable; `clean` is false while it is behind or cannot be read (section 11) | the owner's word of 2026-12-29: people who read a design from its committed file were not told that it was behind (reported from use as F-002) |
| `find_tools` weighs a question's words over the descriptions of about 200 tools and counts them in `searched`; a relation's typed tools may be ones flo2-core does not serve on their own (`constrains`); `describe` points to `reflow2-mcp --describe` | the words are weighed over the tools listed (70 from build 6, the 74 since build 8, step 2, the 76 since 2026-12-25), and `searched` counts them. So for 30 of the 297 questions (29 until the 75th was listed, 31 until the 76th) reflow2's own tests ask, the tool first here is not the one reflow2 put first among the tools listed, each named with both tools in `crates/tools/tests/find_tools.rs`; and a plain tool search carries relations more often, 126 of the 185 questions reflow2's corpus asks for each tool, where reflow2 carried them for 75. A relation's typed tools are the served ones; `describe` names `describe_schema` with `tool` and no command for a shell, since a caller may have none, as a chat has none (2026-12-29) (built 2026-12-18, build 6 step 5) | [detailed design 11](../detailed-design/11-tools.md), choice L5: no description of a tool that is not kept is kept, and `--describe` is not carried |
| `loop_status`' `loop_closure` counts a computed check's kept result as a run that was compared and never as one that failed, and says of a design's runs that "none has ever reported a failure" beside checks that read failing | a computed check that reads `failing`, or whose kept record's link says `fail`, is a failure that came back: `failures_fed_back` counts it and `state` is `a_failure_came_back`. A check somebody marked `failing`, with no run on record, is still a claim and no run; where no run failed and such a check stands, `summary` says that none of those runs reported a failure and how many checks read failing by what somebody recorded. With no failing check the sentence is reflow2's word for word (2026-12-29) | found in use: one reply said both things; the owner's word of 2026-12-29 to mend it |
| `agent_instructions_unregistered` is raised once a design registers five files of any type | it is raised once five of its files are of type `code`, `test` or `config`: only such files say that there is a repository agents work in. A ring with its models, a building with its drawings and a story with its chapters are not asked. The words are reflow2's (2026-12-29) | found in use on a ring's design; flo2-core is a tool for designing anything; the owner's word of 2026-12-29 to mend it |
| `mint_seat` says a minted seat's claim reads `unknown` in `claim_report`, and to release it with `release_claim` | `claim_report` is not named: the claim is said to read `unknown`. `claim_region` and `release_claim` are named once each is served, in build 7, in reflow2's words then (built 2026-12-18, build 6 step 5); both are named since 2026-12-21, build 7 step 6, and the reply offers `claim_region` as its next call, as reflow2's does | `claim_report` is not kept, and a reply names no tool before it is served (rule 7) |
| `claim_region`'s refusal of a Contributor that is not there says to call `add_contributor` first | it says to record the Contributor first, then claim again (built 2026-12-21, build 7 step 6, `crates/tools/tests/reflow2_claims.rs`) | `add_contributor` is not kept (rule 7) |
| A record holds the status it has; a call that only moves a status keeps nothing of the one before, nor when or through whom it moved | each move is kept on the record, in its property `status_moves`: the status before and after, the day it was written, the day it took effect where the call said so, the person it was for and the agent it went through, or "unknown". It is among the `properties` of every reply that shows the record, and in an export. An addition, set out whole in section 11 (2027-01-01) | the owner's choice of 2026-12-17 and word of 2027-01-01: who moved a status, and when, can be read back |
| A reply that shows who wrote something, where no agent was named for the act, shows the person and leaves the agent out: an author link's role with no `authored_via`, `reviewed_via` or `approved_via`, a question's answer with no `answered_via`. Only the rows of decisions marked for an approver, in `what_next`'s `marked` and `loop_status`' `assigned_decisions`, say it, as `acted_through_note`: "no agent known" | the same, and one member more beside reflow2's fields, `who_acted`: for each of reflow2's agent fields left empty, its name, with "unknown agent". It is beside a link's `properties` where a reply shows an author link, beside a record's `properties` where a reply gives a question whole, and beside the answer's fields where a reply shows them one by one, in twelve tools; it is absent where every agent was named and where the writer is itself an agent. The two rows of marked decisions are reflow2's, which already say it there. Nothing stored changes and no write is refused for naming no agent: an addition, set out whole in section 11 (built 2026-12-21, build 7 step 7) | the template item the owner chose on 2026-12-17, "who acted is always said", its first stage: a blank is never read as a person, and reflow2's own fields keep reflow2's words until acceptance (rule 8) |
| A name nothing serves is refused with the tool that makes a record type it names, how a record is changed when the name guesses at an update, and the nearest names of about 200 tools | the same, in reflow2's words, with the nearest of the 76; and a link is said to be changed by drawing it again with `draw_edges`, where reflow2 says to call its tool again (built 2026-12-23, `crates/tools/src/unknown_tool.rs`; from the shell with `--call` too) | the owner's word of 2026-12-23. Until then flo2-core pointed to `find_tools` alone, and an agent that guessed `update_requirement` was not told what does it |
| The note that new words read like records already there is missing on two records of a crowded list in reflow2's own test, and is there on others like them: its search index holds earlier copies of records, which moves its scores. On a fresh copy of the same design it gives the note | it names every record the words are near, all four and all five | the owner's word of 2026-12-23: a note that comes and goes with what the index once held is one nobody can rely on |
| A hosted import that names nobody, of a requirement whose status is no status there is, is refused since it would settle intent and nobody is named to sign | it is refused since the word is not one of the statuses, which it lists | the owner's word of 2026-12-23: both write nothing, and this one says what to put right |
| The opening text says nothing of work that needs a professional's signature | it holds one sentence more, after the standing rules: "Never write what a licensed professional must sign, such as a stamped drawing, a permit or a safety certificate: record what it must meet, and who signs it." (built 2026-12-23) | the owner's requirement that the agent never authors what needs accountable sign-off, and the sentence the owner agreed on 2026-12-23 |
| A `decomposes` item of `draw_edges` takes `parent_id` for the piece and `child_id` for the whole, beside `from_id` and `to_id`, so a call in those names records the whole as a piece of its piece and marks the wrong requirement `decomposed` | `child_id` is the piece and `parent_id` the whole (built 2026-12-23). `from_id` and `to_id`, the names the tool teaches, are as in reflow2 | the owner's word of 2026-12-23: the opposite of what was said was recorded, and nothing said so |
| `add_component` without a description is refused with "pass `purpose`", the name the description is stored under, and with `purpose` it is refused because it takes no such argument | the refusal names `description`; every other word is reflow2's (built 2026-12-28) | a caller who did as it said was refused again (the owner's word of 2026-12-28) |
| `add_component` says to nest a part with `contain_component`, and `contains` takes only the Project as the holder: with a part in its place it answers that there is no Project of that id, and that the calls may have run in parallel | `add_component` says "then nest it with a `contain_component` item of `draw_edges`"; the words of an item's `tool` say that `contain_component` puts a part inside a part; and a `contains` item whose holder is a part and whose child is a part does what `contain_component` does, its reply too, so the part stands in one place. A part holding what is not a part is refused, and told of `allocate` and `create_edges`. A holder that is not there is refused as in reflow2 (built 2026-12-27) | from 2026-12-15 to 2026-12-27 `add_component` said here to nest a part with a `contains` item, which was refused. A chat did as it said, and left four parts beside the one they belong in |
| `find_tools` names, for a relation, the typed tools that draw it: each is a tool of its own | for a relation no served tool draws and an item of `draw_edges` does, `draw_with.how` names the items before `create_edge`: "a `draw_edges` item `constrains`, or create_edge with edge_type …". `typed_tools` holds served tools only, as before (built 2026-12-27) | it said "no typed tool draws it", and `create_edge` leaves a part that already stood under the Project with two holders |
| A file is found to serve nothing only when it has no link but its history: a release that ships it, a change that touched it, the note it was registered with, a moment. A link to its author counts as one that says what the file is for, so a file written for a person who is named, as every file is behind a gateway, is never found (the finding is counted by `loop_status` and `graph_report`) | the link to its author does not count either, and the finding's words name it: "release, change, provenance, author and epoch links do not count" (built 2026-12-23). Records of other types are read as in reflow2: one with any link at all is attached | the owner's word of 2026-12-23: who wrote a file does not say what it is for |
| An import over a record the design holds writes over it. The reply counts the values replaced and removed by type and property, names five records that lost one, and says to take the values back from the last export; the words themselves are kept nowhere. Every other write keeps them | what each such record held, with its links, is kept in the design in a snapshot, the one a revise takes: pinned to `epoch:preserved-on-write`, and not taken again when a snapshot already holds it, one the document brings among them. The reply holds `prior_state_preserved`: how many records, the first 10 with the snapshots that hold what each held, and how to read the rest; and any that could not be kept, with why. `removed_note` points there. A record brought in as it stands is not named, and into a design that holds none of the document's records an import stores what it always did. A check says what would be kept. The tool's description says it (built 2026-12-23) | the owner's word of 2026-12-23: nothing a design held is lost with no word of what it was ([interface 11](11-the-import-and-export-file.md), section 4, rule 11) |
| An import stores its document as given, hidden characters included, and says in `hidden_characters` which fields hold one; every other write takes them out. An id that holds one is stored too | an import takes them out as every other write does, with the same cleaning, and `hidden_characters` says of which kinds and from which fields, the first 20 named and the rest counted. An id that holds one is a fault, never cleaned: a record's own, a link's ends, the design's where an empty design would take it, and one in a property declared to name a record. So a design whose stored words hold hidden characters does not come back from an export and an import byte for byte, and its content hash is another; the reply says so. The tool's description says it (built 2026-12-23) | the owner's word of 2026-12-23: such a character makes a text read one way to a person and another to a machine, whichever way it comes in ([interface 11](11-the-import-and-export-file.md), section 4, rule 7) |
| `snapshot_before_change` records what changed, its kind and its axis, and takes no reason: why is left for a second call | it takes `rationale`, as `add_change_event` does, kept on the change event under that name. Left out, nothing is written for it, nothing is put in its place, and a change already recorded keeps the reason it has. When `name` swallowed it, the reply says so in `absorbed_markup`, as `add_change_event`'s does (built 2026-12-23): an addition, set out whole in section 11 | the owner's word of 2026-12-23: the reason is known when the change is recorded, and no default is put silently for what the caller did not say (rule 8) |
| The words of `link_artifact`, `set_artifact_checksums`, `add_change_event` and `reconcile_artifacts` say a checksum or an observation left out is measured by the server, and `loop_status`' `time_budget_ms` names a setting of the server's, `REFLOW2_LOOP_STATUS_BUDGET_MS` | the first four say that flo2-core measures no file and the caller gives the checksum, and what a call without one meets; the last names no setting (built 2026-12-23) | flo2-core measures no file and reads no such setting (the rows on `reconcile_artifacts` and on `loop_status`' time), and a description that says otherwise tells the caller to leave out what nothing then records |
| A SATISFIES link that does not say how much of the requirement it covers (`coverage`) is read as all of it, so a requirement one function touches reads delivered once that function is built and checked, in every report. The descriptions of `satisfies` and of the schema say so | it is read as not said: the requirement does not read delivered on it, in any report that says what is delivered, an increment's closing among them (`graph_report`, `arrival_delta`, `closure_report`, `loop_status`, `what_next`, `close_increment`, and the checks that read delivery). It is asked about once for each requirement, "is that all of it", in the field `delivery_standing` of five reports, and a write that draws such a link says so in one line and is never refused; `add_capability` takes `coverage` beside `satisfies`. Several functions that are each a part are all of it once a person has said so, through `acknowledge_gaps`. One function said to cover all of it, built and checked, delivers it whatever another link does not say. `graph_report`'s `delivery` counts such a requirement in `not_said`, and in `satisfied_not_said` in place of `satisfied`. Both descriptions say it (built 2026-12-23). Where every link says how much it covers, every reply is as before | the owner's word of 2026-12-23: a need of any one of several parts read as met on a trial of one, because what nobody said was read as done (section 11) |
| `arrival_delta`, the open increments of `loop_status` and `graph_report`, `closure_report`, `close_increment` and every check that asks whether a requirement is delivered do not read `coverage` at all: a link that says `partial` or `planned` delivers the whole requirement there, and `graph_report`'s delivery line alone reads it as a part | each of them reads it as `graph_report` does, through the one function that decides delivery: a part does not deliver, so the requirement is outstanding and the increment is not done. What is built for it is named as covering it in part (`in_part`), and a close that finds an item built and not said to be covered asks that first (built 2026-12-23) | the owner's word of 2026-12-23: two reports of one design said two things of one requirement |
| What a check did not show is kept in the prose of its `findings`, which nothing reads, so a requirement resting on a trial of one case in three reads delivered and nothing beside it says so | it has a field of its own, `does_not_show`, an argument of `add_verification` and `set_verification_status`, kept on the Verification under that name. A requirement that reads delivered on such a check says so wherever it does. A later passing run that says nothing of it leaves it standing, and the reply says that it stands (`still_does_not_show`); sent empty, it is taken off (built 2026-12-23): additions, set out whole in section 11. reflow2's schema does not declare the property, and reflow2 0.105.0 keeps it through an import and an export | the owner's word of 2026-12-23: a requirement that rests on such a check says so |
| A function marked `planned` reads built and checked when a part it is allocated to has a file and a passing check, whatever the function's own status says, in every report that says what is built or delivered; a need it is to cover then reads delivered | what its part shows is not counted for a function marked `planned`, or with no status, that has no file and no passing check of its own. It is not called unbuilt either, since `planned` is also what a function says when nobody has said: it is asked, once for each function, whether it is built, in the field `delivery_standing` of five reports and in the refusal to close an increment with an item behind it (section 11). `graph_report`'s `realization` counts it apart, in `planned_with_a_built_part`. The finding that nothing builds a function is raised as in reflow2, so it is not raised of such a one. A function with a file or a check of its own, and one marked `in_progress`, `realized` or `verified`, reads as in reflow2 (built 2026-12-28) | the owner's word of 2026-12-28: a plan read as built because of what its part already had; measured first over 98 designs, where 65 of 1,983 functions read so |
| The finding that nothing satisfies a requirement is silent once any link satisfies it, a link from a part alone among them. So a requirement handed straight to a part, with no function named, is asked about nowhere | the finding is raised as in reflow2, so it is silent there too, and the field `delivery_standing` of five reports asks, once for each such requirement that is not delivered, which function of that part meets it (`which_function`; section 11). A part whose own link says `full` is the answer that no function is to be named, as with a weight or a size (built 2027-01-01) | the owner's accepted requirement of 2026-12-26, that one is asked which function of the part does the work |
| A function an accepted decision has withdrawn still delivers its requirement, in every report but one: `graph_report`'s delivery line leaves it out of the requirement itself, and counts it for a requirement another was split into. So a requirement reads not delivered there, and delivered in `arrival_delta`, `closure_report`, `loop_status`, the open increments and `close_increment`. It also satisfies a requirement marked `met` where `detect_gaps` asks whether anything does, delivers it where the same tool asks for whom it is delivered, and counts in the maturity's function band | it delivers nothing and satisfies nothing, in any of them: the one function that decides delivery leaves it out, of the requirement and of what it was split into. The finding on a `met` requirement with nothing behind it says how many of its links are from what was withdrawn. Where that is why a requirement does not read delivered, `delivery_standing` names it and the function in `withdrawn`, and `closure_report`'s hole says it (built 2026-12-23). A design with no withdrawn function that is built and checked reads as before | the owner's word of 2026-12-23: every report stops counting a withdrawn function (section 11) |
| Whatever else an accepted decision has withdrawn still counts, in most reports. A withdrawn requirement is counted by `graph_report`, and reads delivered in `arrival_delta` and in its increment once something is built for it; a requirement split into others waits on a withdrawn piece; a withdrawn check counts as passing and a withdrawn file as built, everywhere but in `understated_statuses`; and a withdrawn function that is itself scheduled reads delivered | none of them counts, in any report or check. The requirement is not among those to be delivered. A withdrawn piece is not needed for the whole; when every piece was withdrawn the requirement reads as one that was never split, by its own functions, and with none it is not delivered. A check must stand to pass, and a file to build. An item of an increment, of any type, that was withdrawn reads `discontinued` in `arrival_delta`, with `withdrawn: true` and a note naming it, and counts under `withdrawn` in the open increments, `close_increment` and `current_increment`: it is owed nothing, is counted neither in `required_count` nor in `missed_obligations`, and the items left decide whether the increment is done. `graph_report`'s counts and bands on functions, files, checks and requirements leave it out of both sides of the share, and its certainty counts a withdrawn requirement as `settled_out`; the digest of the checks counts a withdrawn one under `withdrawn`, and the roll marks it. A finding raised because the check or the file that answered it was withdrawn says so in its evidence, and one on a split asks again when a piece goes. Where a withdrawal is why a requirement reads as it does, `delivery_standing` names both, and `closure_report`'s hole says it (built 2026-12-23). A design with nothing withdrawn answers as before | the owner's word of 2026-12-23: what an accepted decision has withdrawn no longer counts, in every report and check alike (section 11) |
| A requirement whose `status` reads `dropped` is left out of some reports and counted in others. `graph_report`'s delivery line and maturity, `closure_report`'s traceability and most gap checks leave it out; `encoding_undecided`, `prohibition_in_prose` and `published_surface_carries_no_intent` count it. It reads delivered or `outstanding` in `arrival_delta` and in its increment, by what was built for it, and a `required` one is a missed obligation; a requirement split into others waits on it; `decomposition_coverage` asks about its split and counts it as a piece; and `closure_report`'s decisions leg counts it among the scheduled | it reads as one an accepted decision has withdrawn (the row above), in every report and check, by its own word. It is not among those to be delivered. As a piece of a split it is not needed for the whole, and when no piece is left the requirement reads as one that was never split. Scheduled for an increment, it reads `discontinued` in `arrival_delta`, with `dropped: true` and a note naming it, and counts under `dropped` in the open increments, `close_increment` and `current_increment`: it is owed nothing, and the items left decide whether the increment is done. No check asks about it, `unresolved_setup` waits for it no more, a requirement it was split from or an idea that became it is not carried by it in `accepted_unscheduled`, and it is not crossed on the way from a decision to what stands behind it. Where its being dropped is why another requirement reads as it does, `delivery_standing` names both, and `closure_report`'s hole says it. One that is also withdrawn reads as withdrawn. Marked back to another status, it reads as it did (built 2026-12-23). A design with no dropped requirement answers as before, and `deferred` is as it was | the owner's word of 2026-12-23: a requirement marked `dropped` reads as a withdrawn one, in every report and check (section 11) |
| What is withdrawn, and a requirement marked `dropped`, still counts where a report is about something other than delivery. `unlinked_intent` and `unreviewed_ideas` list withdrawn records their own totals leave out, so a finding can name more than it says there are; `what_next` counts a withdrawn requirement, function, file or check as live design a decision shapes; the counts a gap check compares against ("0 Artifacts") hold every record; a function whose only requirement is withdrawn or dropped is one something asked for; a withdrawn ruling still parks, governs and answers; a withdrawn contributor still adds to a budget; and a withdrawn record is still broken, a duplicate, in a loop, or owed a re-run | none of it counts, in any report or check. **Lists and counts**: both are of the records that stand, so no list is longer than its total. How many requirements, functions, files and checks a gap check says there are is how many stand, and a design whose only one is withdrawn reads as one with none: `build_without_verification` is asked of it, not `unverified_capability`. `what_next` counts what is withdrawn under `governs_retired`, and nothing nobody wants raises an open decision; `loop_status` lists no withdrawn decision as one to settle. **What answers**: a decision that parks, governs, settles a contradiction or answers a finding does so while it stands, a file is an alternative, a kept record or the agent's instructions while it stands, and a finding that led only to what is no longer wanted has led nowhere. **What asks**: `unmotivated_capability`, and the line `built_with_no_requirement` of a write, name a function none of whose requirements is still wanted, the write that withdraws or drops the last one among them. **Numbers and breaches**: a budget is the sum of the contributors that are wanted, none of the others is asked a source or a unit, and what a withdrawn record violated or complied with, or a defect found in it, is no open breach and no answer to a rule. **Defects**: none is raised of a contradiction, a duplicate, a dependency loop, a report to triage or an expected follow-up where an end is not wanted, nor of an island of which nothing is. `choices_in_doubt` takes a withdrawn check, and news about a record nobody wants, for no news, walks through no such record and lists no withdrawn decision; the kept outputs owed a re-run, `graph_report`'s allocation and its surprising couplings leave out what is not wanted. A finding raised because what answered it is gone says so in its evidence (built 2026-12-24). A design with nothing withdrawn and nothing dropped answers as before | the owner's word of 2026-12-23: what an accepted decision has withdrawn no longer counts, in every report and check alike (section 11, choice 80) |
| The parts of a budget are added, and the total held against the limit, as the binary numbers they are kept as: 0.1 and 0.2 come to 0.30000000000000004, which reads as over a limit of 0.3 | they are added and compared as the decimals they were written as, in the sum, the heaviest path, the worst part and the margin, so 0.1 and 0.2 meet a limit of 0.3 (2026-12-31) | a budget that is exactly met must not read as crossed (the owner's word of 2026-12-31) |
| An answer to any question about a part, given with `acknowledge_gaps`, ends the question how records of its kind are encoded (`encoding_undecided`) for that part: the answer is kept as an accepted decision the part is governed by, and any accepted decision counts there | only the answer to that very question does, or a decision that is no answer (built 2027-01-01). A design whose parts were each answered about something else is asked again how they are recorded. What the finding says, and its id, are reflow2's | an answer is to the question that was asked, and to no other (the owner's word of 2027-01-01) |
| Whatever other type an accepted decision has withdrawn still counts: a component, an interface, a flow, a release, an environment, an increment, a finding, a divergence, a reading, a step of reasoning, a contributor. A function whose only component was withdrawn is one a component provides, and is built and checked by what that component's files and checks say; a withdrawn component or interface makes, or answers, a seam nobody declared, a level, a contract nobody provides, a dead end and a single point of failure; a withdrawn increment is open and can be the current one; a withdrawn deferral still sets its subject aside, and what a withdrawn change invalidated stays closed | none of it counts, in any report or check, by the rule of the two rows above. **A function whose only component or flow was withdrawn is one no module delivers**: `detect_gaps` lists it as `unallocated_capability`, the maturity's allocation band leaves it out, and the write that withdraws the module names it in `with_no_module`, with the module in `withdrawn_modules`; it is not built or checked by what the module's files and checks say, and where that is why a requirement does not read delivered, `delivery_standing` names the module in `withdrawn_parts`. A design whose only component was withdrawn reads as one with none, and `concept_without_design` is asked of it. Seams, levels, contracts, dead ends and single points of failure are of what stands, and a contract, a release or an increment is joined by what stands. A withdrawn increment is not open: `loop_status` does not list it, no write takes it for the current one, one a session names is said to be withdrawn, and what was scheduled only for it is scheduled for nothing. A withdrawn finding, deferral, follow-up or divergence is none, a divergence of which every record is gone asks nobody anything, and what a withdrawn record invalidated is open again. A withdrawn step concludes nothing, a withdrawn reading is in no trend, a number whose source was withdrawn has none, and a withdrawn contributor is no reader. A finding raised because what answered it is gone says so in its evidence. What a change reaches, what a release included, what was fixed and by whom are read as before, and so are the counts of records by type (built 2026-12-24). A design with nothing withdrawn answers as before | the owner's word of 2026-12-23: what an accepted decision has withdrawn no longer counts, in every report and check alike (section 11, choices 80 and 97) |
| An acknowledgement that an accepted decision has withdrawn still silences its finding, and `acknowledge_gaps` writes over it and answers that the finding is acknowledged | the finding is open again, in every report and check that sets acknowledged findings aside, and the write that withdraws the acknowledgement of a function built with nothing behind it names the function. A finding has one acknowledging id, so a second acknowledgement written there would be withdrawn as well: `acknowledge_gaps` refuses it, writes nothing, and names the decision to take back first (built 2026-12-24). Once that decision is moved from `accepted`, the finding is acknowledged as before. A design with no withdrawn acknowledgement answers as before | the owner's word of 2026-12-23: what an accepted decision has withdrawn no longer counts, in every report and check alike |
| A write takes what an accepted decision has withdrawn as if it stood. `release_includes_all` puts a withdrawn file or component in the manifest; a record is scheduled for a withdrawn increment or release, by a `schedule_for` item, `plan_epoch`, `close_increment` or `scheduled_for`; and `governed_by` with `ruling: parks` answers `in_force: true` for a withdrawn ruling | none does (built 2026-12-25). `release_includes_all` leaves it out, gives its entry the disposition `withdrawn`, and names it in `withdrawn`, a list the reply holds only when something was left out; what is in the manifest already stays there, and what the call excludes reads `excluded`. A claim on a withdrawn increment or release is refused, new or changed, by whatever tool draws it, with nothing written: the refusal names the decisions that withdrew it and what to do; a claim already there that is said again as it stands is left as it is. `parks` answers `in_force: false` with `ruling_status` `accepted`, the decisions in `withdrawn_by`, and a `note`; the link is drawn, and it takes effect once the withdrawal is taken back. A design with nothing withdrawn answers as before | the owner's word of 2026-12-25: what the reports leave out, a write does not ship, plan for or call in force |
| Where a text calls the program by its name, meaning the one the reader is talking to, it says reflow2: the opening text, the skills, the descriptions of the tools and of the schema, hints, refusals, notes and replies | it says flo2-core, in the same sentence (built 2026-12-23): 27 edits in 17 tools' descriptions (`OWN_NAME` of `crates/tools/src/list.rs`), 23 in 28 places of the schema's (`OWN_NAME` of `crates/schema/src/said_otherwise.rs`), 69 changes to the skill texts ([the skill text changes](../skill-text-changes.md), section 7), and the sentences of the replies, listed in `crates/tools/tests/shared/said_otherwise.json`. Where the words are of a design or of a file of either program's, both names are said: "a flo2-core or reflow2 export". A sentence about reflow2 itself keeps the name: the version that wrote a file, what was measured on its own design, what it does and flo2-core does not. So does every name another program reads: a folder, a file, a setting, a header, a key of the metadata, a field, an id. `get_instructions` still takes reflow2's names for the three sections whose headings name the program, and a question to `find_tools` that names the program finds the same tools by either name. Eleven changes to the skill texts and two descriptions, `external_dependency`'s `design_address` and `reconcile_artifacts`', stood in a sentence on what reflow2 does and flo2-core does not, and say what flo2-core does (the rows on `reconcile_artifacts` and on a design pinned at a server) | the owner's word of 2026-12-22, that flo2-core calls itself flo2-core once it is accepted, which it was on 2026-12-23 |
| A step that rests on a requirement as delivered takes reflow2's rule of delivery, in which a function that covers a part delivers the whole | it takes the rule every report here takes ("A SATISFIES link that does not say", above): what is delivered in part, or not said to be, is not delivered, and the step reads unknown and names what it waits on (2026-12-24, with the evaluator) | the owner's word of 2026-12-23: a part is never read as the whole |
| A step an accepted decision has withdrawn reads as one that fails, and a withdrawn objection is listed as answered | a withdrawn step concludes, takes up and discharges nothing (so `add_inference` refuses to discharge what only a withdrawn step took up), and a withdrawn objection, reply or ruling is neither counted nor listed. A withdrawn premise fails its step in both (2026-12-24, with the evaluator) | the owner's word of 2026-12-23: what is withdrawn counts in no report |
| A claim more than 64 steps above its ground reads unknown when it is asked alone, and holds when a claim nearer the ground was read before it: a reading kept at one depth answers an ask at another | it always reads unknown, whatever was asked first, in every reply | the owner's word of 2026-12-24: one question has one answer |
| A claim that rests on a lemma with two proofs reads `shown` while either proof holds a step nobody confirmed: a line is a step that concludes the claim with every step beneath it, whichever proof of a premise the step belongs to | it reads `proven` when one of its own steps is confirmed and every premise of that step is proven the same way or is what the reasoning starts from: a line takes one step for each statement on it, so a statement that two steps conclude counts by the one that is confirmed. The steps counted under the claim are the same, the unconfirmed ones of the other proof among them. A confirmed line that holds only under an assumption, an unverified citation, a bridge or evidence is no proof beside an unconfirmed one that holds outright, as it could be in reflow2 | the owner's word of 2027-01-01: a theorem reads proven when its own step is confirmed and everything it rests on reads proven |
| `loop_status`' `reasoning` counts what a proof owes by rules of its own. A premise that says a formal statement models a claim of another field (a bridge) and cites no source is one of its `uncited_premises`, where `reasoning_report` lists it under `bridges` and never as uncited; and a claim counts as `shown_not_proven` by its own rule and not by the claim's own record | it counts as the other reads do (built 2027-01-02). A bridge is counted in `bridges`, its first ids in `bridge_ids`, with what a bridge is in `bridges_mean`, whether it cites a source or not; it is no uncited premise and no stated foundation, and the three fields are left out where there is none. A claim is `shown_not_proven` when `get_node` reads it `shown`, so one with a confirmed proof beside an unconfirmed one is not among them. The line THE REASONING OWES and the finding `unconfirmed_reasoning` say the same counts | the owner's word of 2027-01-02: what a proof owes is read by the same rule as its report |
| `awaiting_word` says of a requirement that a step of reasoning delivers "satisfied by <the step>, realized with a passing check", which a step never is | it says the step and how its premises stand by its rule: "concluded by <the step>, every premise of which holds", or how many of them do where the rule needs fewer, or that it was grasped immediately (2026-12-24, with the evaluator) | a reply says only what is so |
| `add_verification` with a statistical test and a `null` beside it says, in `hypothesis_test_recorded`'s `reads`, what the check read before the `null` took the field away, so it can say `supported` where the next read says unknown | `reads` is worked out last, of the check as the call leaves it, and is what `get_node` says of it in the next call (`test_reading.why`) (2026-12-25) | the owner's word of 2026-12-25: a write's reply matches the next read |
| A statistical test whose record names a level an accepted decision has withdrawn is answered as spending it: `alpha_spent` with the Constraint and the test's share, as for one in force, and `get_node` says the same in `test_reading` | `alpha_spent` is left out of both, and the write's `alpha_note` says that the Constraint is withdrawn, by which decisions, that it counts for nothing, and that its CONSTRAINS link to the test was drawn, or was there already and is kept. The link is drawn as the call asked, since the record of the test names the Constraint, and what is withdrawn counts nowhere whether a link names it or not; it counts again when the withdrawal is taken back, with nothing written anew (2026-12-25) | the owner's word of 2026-12-25: a write's reply matches the next read |
| A write that is the first to rest a claim on a record of another design says that the record was not reached, and the next read reads it: `add_inference` of its step, and `create_edge`, `create_edges`, `draw_edges`, `review_relations` and `add_decision` of what they turned refuted | what the arguments of a write name in another design is read before the write, as what the design rested on already is ([interface 8](08-find-a-design-by-its-id.md), section 3), so the reply says what the next read says. A record that cannot be read, because its design is not served or the caller may not read it, is unknown in the words of the next read (2026-12-25) | the owner's word of 2026-12-25: a write's reply matches the next read |
| `add_inference` does not say which claims its step turned refuted; seven of reflow2's other writes do, each of what it draws an objection to itself, or what the record it writes objects to | every write says it in `now_refuted`, of every claim or step that reads refuted, defeated or conceded after the call and did not before it, however far it lies from what the call changed: when a reply that answered an objection is withdrawn or deleted, when a test begins to pass or a file is documented, when a decision is accepted and rules on a result, whose hypothesis is then named too. A write that turns none leaves the field out, and so does one that only checks (`check_only`), which writes nothing. `import_graph` says nothing of it: what it brings refuted was refuted where it came from (2026-12-25) | the owner's word of 2026-12-25: a write's reply matches the next read, and every write says what it refutes |
| `add_change_event` takes a commit id of 7 to 40 characters, so a full id of a SHA-256 repository, which has 64, is refused | it takes one of 7 to 64, and the refusal of anything else says so (built 2026-12-26). Every id reflow2 takes is taken, and stored as it was sent | the owner's word of 2026-12-26: a full commit id is one in either kind of repository |

## 9. Decided by the owner, and not decided

Decided on 2026-12-02:

- **How the 76 are listed.** All 76 are listed, with no second listing and no tool that calls another. reflow2
  lists 44 and hides the rest behind one tool, to keep the listing small for an agent; that tool is not among the
  66. The size of the listing is measured in step 4, and brought to the owner if it is too large for an agent's
  context.
- **Three of section 6's additions are kept**: the receipt, the limit on a reply's size (rule 5) and the
  cleaned-text note, because agents act on them.
- **The reply has one shape for every client**: data and one sentence of text. It is not shaped by the client's
  name.
- **Hints are kept.** At most three, in a block at the end of the reply, with their names in the notes beside the
  content, as in reflow2, read off the finished reply (interface 7, section 8). About 58 of reflow2's server
  tests of kept tools touch them.
- **Lessons are not added to tool descriptions, to start.** The tool list is fixed when the program is built
  (section 8), and a list fixed at build cannot carry text read from a design. About 11 reflow2 tests become
  named differences.
- **The notice of removal is not built until there is something to remove**, and it is built before the first
  removal, so that a removal is still announced by a release first. About 11 reflow2 tests are named differences
  until then.
- **The names under which notes are served are kept unchanged.** reflow2 serves the settling declaration and the
  hint names under names that begin with its own name. Keeping them lets flo2.io's gateway and any client
  written against reflow2 read flo2-core's replies without change.
- **Tool descriptions are taken word for word, to start**, apart from rule 4's edits. Shortening one where it
  tells the story of a past fault is a later, measured change, because the descriptions are what agents were
  proven on.

Decided on 2026-12-03:

- **A design's lessons are delivered where they are read for each call**: beside a skill's text in `get_skill`,
  and beside one tool's description when `describe_schema` is asked about that tool, as reflow2 does in both
  places. The tool list stays fixed and without lessons. This is weaker than reflow2: a lesson about a tool
  reaches an agent only when it asks about that tool. Of the about 11 reflow2 tests on lessons, those that look
  at the tool list stay named differences and the others are restated; which is which is read when they are
  brought over.
- **A line of reasoning is read by reflow2's rules** (since 2026-12-24; from 2026-12-03 until then it was stored and
  not evaluated, and a read said so). `get_node` and a full `scan_nodes` carry what a record says of its part in
  one; every write names what it turned refuted (`now_refuted`); `propagate_from`, `loop_status`, `detect_gaps`,
  `graph_report` and `closure_report` read it as [the reasoning rules](../reasoning-rules.md) say. Since 2026-12-25
  a premise that stands for a record of another design reads as it reads there, where the call may read that design,
  and is unknown with the reason where it may not ([interface 8](08-find-a-design-by-its-id.md), section 3).
  `add_verification` records a statistical test sent in one block, its `hypothesis_block`, and says what the check
  then reads (`hypothesis_test_recorded`). And `reasoning_report` reads a whole line of it back: each claim with its
  steps, its objections and its failed routes, what is owed, and a page at a time in the order of the argument.
  `add_inference` writes a step whole: its record, a link from each premise and the one to what it concludes, or
  nothing, and its reply says what the step then reads. What a write says of how a record reads is what the next
  read says of it (section 8; the owner's word of 2026-12-25).
- **The usage file is left out, to start.** Its reader, `usage_report`, is not one of the 76, and about 8 reflow2
  tests become named differences. reflow2 reads the file's tail on every write to hold back end-of-batch hints it
  has already offered this caller. Here that memory is kept in the running program, for each design and each
  caller's seat (interface 7, section 8). What a client can see of it: after a restart a hint may be offered a
  second time, and a caller that sends no seat is offered each hint each time. (Changed on 2026-12-05,
  [detailed design 12](../detailed-design/12-callpath.md), choice P3: a caller that sends no seat is remembered by its
  connection, as reflow2 remembers one session; only a caller that makes each call on a new connection is
  offered each hint each time.)
- **This interface asks for no proof of identity and no encryption of its own.** On a person's own machine the
  client speaks to flo2-core over stdio, and no port is opened. Hosted, the only caller is flo2.io's gateway,
  which has signed the person in ([interface 12](12-what-the-gateway-sends.md)). A requirement added the same
  day says that, hosted, nothing but the gateway can reach flo2-core's port.

Decided on 2026-12-05, with [detailed design 11](../detailed-design/11-tools.md):

- **Which refusals take which shape** is reflow2 0.105.0's, and section 3's table now says it as reflow2 does it.
- **Two fixed lists**, the hub's with `member` on every tool (rule 3; choice L2).

Decided on 2026-12-05, with [detailed design 12](../detailed-design/12-callpath.md):

- **Every refusal made before a handler runs is a reply marked as an error**, as in reflow2, and "busy" with
  them (section 3; choice P1).
- **The memory of hints offered** holds at most 4,096 callers, and a caller that sends no seat is remembered by
  its connection (choices P2 and P3; interface 7, section 8).

Decided on 2026-12-09:

- **A reply names no tool flo2-core does not keep** (rule 7), and one small change drops every such pointer, with a
  check that reads for reflow2's 200 tool names (section 10).
- **The descriptions are edited now** to name only the kept tools (section 8), in the same change.
- **`draw_edges` comes in two changes**, the first running 25 of the 30 typed link tools, the second the other
  five, and an item's arguments for a tool not served on its own are refused in words that say what they do not
  fit (section 8).
- **An increment was not closed without its arrival until `close_increment` was served.** reflow2 closes one as
  deferred, dropped or superseded only with `close_increment`, which flo2-core keeps since 2026-12-14. Until it
  was served, a status that would close one was refused in words that said plainly that flo2-core did not do
  that yet, naming no tool. It is served since 2026-12-16 (the first step after build 5): a status that would
  close one is still refused by `add_epoch` and `plan_epoch`, in reflow2's words again, which name
  `close_increment`.

Accepted by the owner for the increment "increments have teeth", and written here on 2026-12-16 with its second
step, the first step of the project to add an argument reflow2 does not take:

- **An increment's steps are records.** "When an increment is planned, its steps are given as records (or as the
  ids of records) and each is scheduled for it in the same call, so an increment cannot be planned as a loose
  list in prose. A named difference in plan_epoch's arguments from reflow2 0.105.0." It is named in section 8 and
  set out in section 11.
- **Every difference from reflow2 this increment makes is an addition**: an optional argument, a new reply field.
  Nothing reflow2 answers is changed or removed (rule 8).
- **A plan with no steps is allowed and said, never refused.** And on a design that holds no increment, nothing
  new appears anywhere.
- **Each write's reply says whether it touched the increment being worked on.** "The person can name the
  increment being worked on (or the agent proposes it and the person confirms). Each write's reply then says
  whether it touched that increment, and after a few writes outside it, the reply asks once whether to go back to
  the increment or whether this is new work (add it to the increment, start another, or set the increment aside).
  It never refuses a write and asks at most once per drift. Named differences in the write replies from reflow2
  0.105.0." It is named in section 8 and set out in section 11, with the increment's third step.
- **One write is refused since 2026-12-30**, on the owner's word of 2026-12-28 and for this act only: the one that goes on to
  another increment while the one it leaves is finished and not marked (section 11, "Every write: the argument
  `working_on`").
- **Settled by the owner on 2026-12-16 for that step.** The current increment is worked out: the first open
  increment in the line that still has unfinished work. A session may say it is on another one with an optional
  argument, which holds for that session. Nothing new is stored in the design: no property, no record, nothing in
  an export. Every difference is an addition. On a design with no increment the field is absent and nothing is
  asked. Nothing reads git.
- **Settled the same day, on the design of that step.** The line is the one drawn with PRECEDES, then
  `sequence`, then the order of making (section 11, "The line"). And the argument's description is short, since
  it is in every client's tool list once for each tool that writes.
- **A recorded change names the increments it touches.** "When a change is recorded, the reply names each open
  increment the change touches (it changed something scheduled for the increment, or something that delivers
  it), and when it touches none, says so in one line. It is never a refusal and is never counted against clean.
  This changes add_change_event's reply, a named difference from reflow2 0.105.0." It is named in section 8 and
  set out in section 11, "A recorded change", with the increment's fourth step.
- **The blast radius of a change names the open increments it reaches.** "propagate_from's reply, the walk the
  loop runs before a change, names each open increment its walk reaches through what is scheduled for it or what
  delivers that. This changes propagate_from's reply, a named difference from reflow2 0.105.0 beside the accepted
  requirement that each kept tool keeps its name, arguments and behaviour." It is named in section 8 and set out
  in section 11, "`propagate_from`: the reply field `increments_reached`", with the increment's fifth step, built
  on 2026-12-16.
- **Asking what is next answers inside the plan.** "what_next, and where-am-i, rank first what is scheduled for the
  increment being worked on (or, with none named, the first open increment in the owner's line that has unfinished
  work), so asking what is next answers inside the plan. A named difference in what_next from reflow2 0.105.0." The
  statement was revised on 2026-12-16 to the line the owner chose that day. It is named in section 8 and set out in
  section 11, "`what_next`: the reply field `current_increment`", with the increment's sixth step, built on
  2026-12-16. where-am-i is a skill: the sentences of its text that read the field back, the plan first and the
  decisions after, are written in [the skill text changes](../skill-text-changes.md) with the same step, and are
  served with the skill texts (build 6 of 8).
- **Accepting names the increment.** "When an idea (from a brainstorm) or a requirement is accepted in a design that
  has a plan, the act of accepting names the increment it goes to. When none is given, the person is asked once;
  nothing is guessed and nothing is placed by itself. A report lists everything accepted and scheduled for nothing,
  as the net behind it. A design with no increment gets no prompt and an empty report." Settled by the owner on
  2026-12-16 for its step: the writes that accept a requirement or an idea take an optional argument naming the
  increment it goes to; when none is named the reply says it is accepted and scheduled for nothing, and the
  open-increments reading counts what is accepted and scheduled for nothing. It is named in section 8 and set out in
  section 11, from "`set_requirement_status`: the argument `scheduled_for`" on, with the increment's seventh step,
  designed and built on 2026-12-17. The sentences of the skill texts that tell how to accept,
  and how to read the report back, are written in [the skill text changes](../skill-text-changes.md) with the same
  step.

Not decided: nothing on this interface's own list as it stood. The point interface 7 held about that memory was
decided on 2026-12-03 (interface 7, section 8). Section 11 lists the choices made in designing `plan_epoch`'s
`steps`, each open to the owner's objection: the first of them is that a step is given by the id of a record
that is already there, where the requirement also allows a record given whole. It ends with the choices made in
designing the current increment for step 3, a recorded change for step 4, what a change's radius reaches for
step 5, what is next in the current increment for step 6 and what accepting names for step 7, open in the same
way.

**Settled by the owner on 2026-12-16, for the eighth step of the same increment.** A function marked built with no
requirement behind it is named in the reply to the write, in one line, and the gap that already lists it keeps
listing it. The write is never refused; refusing it was weighed and not chosen. It is for the accepted requirement
"A build step is merged only when its capability satisfies a requirement." What holds across the increment holds
here: the difference is an addition, nothing new is stored, on a design with no open increment the line is absent
and nothing is asked, and nothing reads git. It is named in section 8 and set out in section 11, "Every write: what
`increment` says of a function built with no requirement", designed on 2026-12-17 and built with the step. The
choices made in designing it are numbered from 78 there, the seventh step's being 52 to 77, and each is open to the
owner's objection in the same way. The sentences of the skill texts that tell how to mark a function built are
written in [the skill text changes](../skill-text-changes.md) with the same step.

**Settled by the owner on 2026-12-16, for the seventh step of the increment "a change leaves something owed".**
When a function is added and no module delivers it, the reply says so in one line and names the question: a new
module, or which existing one. The gap that already lists such functions keeps listing it. The skill that walks the
steps, requirement, function, module, interface and check, comes back in build 6. Not chosen: the line with no
skill, and a skill only. It is named in section 8 and set out in section 11, "Every write: the reply field
`with_no_module`", built on 2026-12-18. The choices made in building it are numbered from 96 there, and each is open
to the owner's objection in the same way.

**Settled by the owner on 2026-12-17, for the fourth step of the increment "a change leaves something owed".**
`detect_gaps` and `loop_status` read what stands unanswered over the whole design and say it, each in one added
field, and an export that does not carry the two times says how many items it leaves out. While anything stands
unanswered, `loop_status`'s `clean` is false. Until 2026-12-24 it was left as reflow2 gives it, and only the added
field said that the design does not read clean: the owner had settled that it would wait until flo2-core was built,
and ended the wait that day. Each row carries the ids of the two answers in words, so a caller
answers from the list. It is named in section 8 and set out in section 11, "`detect_gaps` and `loop_status`:
the reply field `unanswered`", built on 2026-12-18.

**Settled by the owner on 2026-12-16, for the sixth step of the increment "a change leaves something owed"**, and in
item 9 of the increment's detailed design, which the owner accepted on 2026-12-17. Three carriers bring back what
the build found: the comparison of the registered files with the design, the feeding back of test results, and the
finding of files nobody registered. flo2-core runs none of them. The two that write leave a mark in the design's
`meta` of the commit at which each last ran a complete, recording sweep, an empty one included (settled in the
step's review on 2026-12-18: a look and a partial sweep do not mark), and the loop's reading says, for each, how
many change records were made since, and that it is overdue past a limit. `clean` is false while either is overdue
(since 2026-12-24; until then only the added field said so). The limit of 10 change records is the agent's, open to
the owner's objection. The third carrier is a read and leaves nothing: it is counted from build 6, where the push
recipe that runs all three is placed. It is named in section 8 and set out in section 11, "`loop_status`: the reply
field `carriers_overdue`", built on 2026-12-18. With the same step `loop_status` was given a time limit of 5
seconds, as `detect_gaps` has (docs/checks.md, section 5).

**The fifth step of the increment "a change leaves something owed", the closing audit, made on 2026-12-18.** Every
difference the increment made from reflow2 0.105.0 is a row of section 8: the two times kept beside a record and the
commit that writes only an answer time; the export's added argument; the two property names a write is refused; the
answers in words through `acknowledge_gaps`; a write's `left_unanswered` and `with_no_module`; `detect_gaps`' and
`loop_status`' `unanswered` and `export_graph`'s `unanswered_left_out`; and `loop_status`' `carriers_overdue`. Each
reply field is a row of crates/tools/tests/shared/added.json, from which every comparison takes it off by name and
takes nothing else off, and the test of each field asks, of a reply that holds it, that no top field beside it is
one nobody named (`added_one_place.rs`, `a_reply_field_nobody_named_is_found`, says where). **The skill texts.** The
sentences that tell a reader what these replies say belong to the skill texts, which are served from build 6 of 8
(`get_skill`, [interface 16](16-the-skill-texts.md)) and whose changes are written first, sentence by sentence, in
[the skill text changes](../skill-text-changes.md), section 5: that is where they will be read, and then in the
served texts. None was written with this increment. The skill texts written in build 6 must name each of its
additions where the skill reads the reply: `recorded_answers` and `unanswered` where detect-and-ask answers gaps;
`unanswered` and `carriers_overdue` where where-am-i reads the loop; `carriers_overdue` where adopt and
capture-session carry the build back; `left_unanswered` where revise-design and capture-intent change words;
`with_no_module` where capture-intent, adopt and genesis add a function, and in the skill that walks requirement,
function, module, interface and check, which the owner's choice for step 7 brings back in build 6; and
`unanswered_left_out` and `words_and_answer_stamps` wherever a text tells how to export a design. Four additions of
the increment "increments have teeth" have no sentence there either, `steps`, `plan`, `increments_reached` and
`working_on`, and the same texts name them. The guides that meet a number say
since the last step of the increment "a decision shows what it rests on and what undoing it costs" (2026-12-31) that it is
worked out in the call that saves it, and name `calculation`, `calculations`, `worked_out`, `worked_out_again`, `run_again`,
`each_budget`, `budgets_moved`, `origin_not_said`, `numbers_with_no_origin`, `rests_on_what_was_settled` and `if_undone` where
each is met ([the skill text changes](../skill-text-changes.md), section 34). `last_written` (2027-01-01) is named in no
text: no guide reads who changed a record last, and the argument's own words say when to ask. Nor are `format`, `sysml` and
`report` of `export_graph` (the same day): a person asks for the file by its name, and the argument's words say what to tell them. `added_one_place.rs` holds that every
added argument and reply field is named in the skill text changes or here.

**Written on 2026-12-18, with step 1 of build 6.** The sentences the paragraph above asks for are written, before
and after, in [the skill text changes](../skill-text-changes.md): thirteen changes in section 5, each in the skill the
paragraph names, and in section 6 the two skills the owner kept that day, where-does-it-go, whose walk reads
`with_no_module` and whose step 3 reads `increments_reached`, and build-gate, whose export carries
`words_and_answer_stamps` and reads `unanswered_left_out`. The owner read and agreed both texts on 2026-12-18.

## 10. What a check of this interface would show

For step 4.

- The list holds exactly the 76 names, and each tool's published arguments equal reflow2 0.105.0's (compared by
  program, tool by tool), apart from the arguments section 8 names and the ones section 11 adds, each of which is
  optional and is one reflow2's entry does not hold (section 11, "How an addition is held"). Build 6 served 70 of
  the 74, build 7, step 6, 72, and the 74 since build 8, step 2 (the owner's word of 2026-12-18; the bullets on
  those steps, below).
- For each tool's acceptance cases, the reply equals reflow2 0.105.0's on the same design, apart from the
  differences this document names. Built with step 7 of build 8, on 2026-12-22, and grown since: 8,860 calls that reflow2 0.105.0
  answered, of all 76 tools, are made on the program over its input and output and 8,845 of them hosted over HTTP
  (`crates/host/tests/the_acceptance_pass.rs`), and what may differ is read from one place,
  `crates/tools/tests/shared/as_here.rs`, whose every entry names its row here or the document that decided it and
  is met by a call. Every row of section 8 is on [the owner's list](../differences-from-reflow2.md)
  (`crates/host/tests/the_differences_are_listed.rs`).
- A call with an argument the tool does not declare is refused in reflow2's words; the list of what a tool
  that writes takes names `working_on` too (section 11).
- Each settling tool's declaration equals reflow2 0.105.0's, and flo2.io's gateway signs a settling call through
  flo2-core without a change to the gateway.
- No description, hint or skill text served names a tool that is not listed. Built on 2026-12-09
  (`tools/tests/names_only_served.rs`): every string in the crates' code is read for a name among reflow2's 200 tools
  that is not served, and every description for one flo2-core does not keep; each name found that is a word, an
  argument or said only while its tool is served is listed with why, and a place where reflow2's words wait for a
  tool to be served fails once it is, until they are put back. Since 2026-12-22 it also reads every text for a skill
  of reflow2's 36, or the slash command of one, that `get_skill` does not serve: each tool's entry and each
  `draw_edges` item as served, the skill texts, the opening instructions and the pointer, the schema as
  `describe_schema` gives it, and every string in the code. A name with a dash is held wherever it stands; one that
  is also a plain word (why, help, topic, feedback) only where the words around it name a skill, and what reads so
  and is none is listed with why. Since the same day every description `describe_schema` can send (a type's own
  words, each property's, a link's) is held to the tools served in the same way, each word that is no tool listed
  with its place and why. Checked as served on 2026-12-20: every call reflow2
  0.105.0 was captured answering is made again through the call path, stage 9 included, on the design it was
  answered on, and the calls each reply's notes and block of hints offer, and every tool a sentence under a hint
  field points to, are on the list a client is sent, each skill offered being one `get_skill` serves
  (`crates/host/tests/the_served_list.rs::the_hints_offered_as_served_name_only_tools_on_the_list`).
- Listing the tools reads no record (read counter), and its size is measured and recorded.
- The hub's list differs from the plain list only by `member` on every tool.
- The reply has one shape whatever name the client gives in `initialize` (sections 3 and 9). Built on 2026-12-20,
  over the program's input and output: sessions on one design giving `claude-code`, `grok-shell-flo2-core`,
  `opencode` and a name reflow2 has not measured, which reflow2 0.105.0 answers with one sentence, with the data
  again as text, with no text, and with the data again, are answered alike, the opening and the tool list too,
  and each reply with data carries one sentence beside it
  (`crates/host/tests/over_stdio.rs::the_reply_has_one_shape_whatever_name_the_client_gives`).
- Built with step 6 of build 6, on 2026-12-20: the list a client is sent holds exactly the tools built, 70 of the
  74, in reflow2's order, the four still to come named with their builds; each entry is compared, tool by tool and
  argument by argument, with reflow2 0.105.0's own published entry, copied from its tag, and every difference is
  named with its reason (`crates/tools/tests/the_served_list.rs`); and the list reads no record, its size in both
  forms is held, and the hub's form is the plain one with `member` on every tool
  (`crates/host/tests/the_served_list.rs`; the size is recorded in
  [detailed design 11](../detailed-design/11-tools.md), "The tool list").
- Built with step 4 of build 8, on 2026-12-22: 72 calls of `propagate_from` on a hub's address, or sent as if to
  one, are answered as reflow2 0.105.0 answered them, but for the differences section 8 names, each counted
  (`crates/host/tests/reflow2_hub_walk.rs`).
- Built with step 3 of build 8, on 2026-12-22: 157 calls on a hub's address, of 27 tools, or sent as if to one, are
  answered as reflow2 0.105.0 answered them, refusals included, but for the differences section 8 names, each
  counted (`crates/host/tests/reflow2_hub.rs`); and over HTTP a client on a hub's address is sent the hub's list,
  and any other the plain one (`crates/host/tests/over_http.rs`,
  `a_call_on_a_hub_is_aimed_and_a_read_runs_on_each_member_the_call_may_read`).
- Built with step 12 of build 8, on 2026-12-22: on a person's own machine, 214 calls on a design that pins others by their
  export files, of 27 tools, 41 of them refused, are answered as reflow2 0.105.0 answered them, refusals included, but for the differences
  section 8 names, each counted (`crates/host/tests/reflow2_local_pins.rs`); and so are 282 more
  on designs pinned by folders of one file for each record and link, and by the same designs in one file.
- Built with step 2 of build 8, on 2026-12-22: `external_dependency` and `upstream_status` are listed, so the list is
  the 74 names in reflow2's order (`crates/tools/tests/the_served_list.rs`, `crates/host/tests/the_served_list.rs`);
  and both, and `search_design` on a design with pins, answer as reflow2 0.105.0 answered 90 calls captured from it,
  refusals included, but for the differences section 8 names (`crates/tools/tests/reflow2_pins.rs`).
- Built on 2026-12-25: `reasoning_report` is listed, the 75th name, between those reflow2 has it between, without
  `map`; and it answers as reflow2 0.105.0 answered 545 calls on 61 made-up designs (the whole, a claim, pages,
  small sizes, a claim larger than the size, a missing claim, no reasoning), 14 of them refused, but for the
  differences section 8 names, each listed; and a reader who follows its offsets reads every claim whole at any size
  (`crates/tools/tests/reasoning_read_back.rs`). Every claim in it reads as `get_node` reads it
  (`crates/checks/src/reasoning/tests/read_back.rs`).
- Built with step 6 of build 7, on 2026-12-21: `claim_region` and `release_claim` are listed, 72 of the 74, the
  two then still to come named with build 8 (`crates/tools/tests/the_served_list.rs`,
  `crates/host/tests/the_served_list.rs`), and both answer as reflow2 0.105.0 answered the calls captured from it,
  but for the differences section 8 names (`crates/tools/tests/reflow2_claims.rs`). `mint_seat` names them in
  reflow2's words, and its reply offers `claim_region` as its next call, as reflow2's does.
- On a design with an open increment, every reply of a tool that writes holds `increment`, and the same call made
  with that stage left out is answered with the same reply less that one field; on a design with no open
  increment no reply holds it; and no refusal and no read ever does. Three writes in a row that touch no open
  increment are asked once, on the third, and no later write is asked until one has touched an open increment
  (section 11; designed 2026-12-16, built with the third step of the increment "increments have teeth").
- On such a design, `add_change_event`'s reply names in `increment` every open increment the change touches,
  on the call that first records the change and on a revise that sends none of what it changed; a change that
  touches none is answered with the one line; no other tool's reply holds either member; and `loop_status`
  and the export are the same on a design written with the stage and on one written without it (section 11;
  built 2026-12-16, with the fourth step of the same increment).
- On a design with an open increment, a write that leaves a function built (`realized` or `verified`) with no
  requirement behind it is answered as reflow2 answers it, is never refused, and holds `built_with_no_requirement`
  in its `increment`, which names the function: whichever served tool made it built, whichever took the last
  SATISFIES link out from behind it, and whichever took back what had set it aside. A function that is not built,
  one with a requirement behind it, one an accepted decision has withdrawn, one under an open deferral and one whose
  finding is acknowledged are not named. On a design that holds a requirement, every function a write names is one
  `detect_gaps` names in a finding `unmotivated_capability`: the two are made with one function, and a test holds
  them together id for id. A later write that changes nothing the reading reads of the function says nothing of it.
  The reply made with the stage left out is the same reply less the field, and `detect_gaps` and the export are the
  same either way. On a design with no open increment no reply holds the member, and each such write is answered
  byte for byte as with the stage left out (section 11; designed 2026-12-17 and built with the eighth step of the
  same increment).
- On a design with an open increment, every reply of `propagate_from` that holds a walk holds
  `increments_reached`, and it is the same field whether the reply is the summary, the whole radius, a page of
  it or held to a small size; the reply with that one field taken off is the reply reflow2 gives. On a design
  with no open increment no reply holds it, and no refusal ever does. And the field, which is read from the
  increments' side, names exactly the increments the one reading of what touches an increment names when it is
  asked of every record of the radius, at any depth and on a design with a link whose end no record holds
  (section 11; built 2026-12-16, with the fifth step of the same increment; the reading from the increments'
  side designed the same day and built on 2026-12-17).
- On a design with an open increment, every reply of `what_next` holds `current_increment`, first in the reply as
  written, and the reply with that one field taken off is the reply reflow2 gives, at every `limit`. The increment
  it names is the one a write's `increment` names in the same session on the same design. Its items are the ones
  `arrival_delta` reads outstanding for that increment, none is listed before an item it needs, and `scheduled` is
  `delivered`, `withdrawn`, `shown` and `not_shown` added up. A session whose increment is no longer open is told so
  in `no_longer`, on every read until its next write, in the sentence that write says. On a design with no open
  increment no reply holds the field, except the reply to such a session, which holds `no_longer` and `none_because`
  and nothing else (section 11; built 2026-12-16, with the sixth step of the same increment).
- A call of one of the four accepting tools that names an open increment in
  `scheduled_for` leaves the design as the same accept followed by a `schedule_for` item of `draw_edges` leaves it,
  export for export; one that names anything else is refused and writes nothing; and one that names nothing writes
  what reflow2 writes. On a design with an open increment, the reply of the write that leaves a requirement or an
  idea newly accepted and scheduled for nothing holds `accepted_unscheduled` in its `increment`, whichever tool
  accepted, and no later reply holds it for that record. Every record a write asks about is on `loop_status`'s
  `accepted_unscheduled` until it is placed, delivered or no longer accepted, and `graph_report` with
  `include_open_increments` lists the same records whole. The reply of either with that one field taken off is the
  reply reflow2 gives. On a design with no open increment no reply holds the member or the field (section 11;
  built 2026-12-17, with the seventh step of the same increment).
- Where a reply of one of the twelve tools of the table "The additions beside a writer shown" shows an author link or
  a question's answer and no agent was named for the act, it holds `who_acted`, naming each of reflow2's agent
  fields left empty with "unknown agent"; where the agent was named, where the writer is itself an agent, and where
  nothing shows a writer, it does not. The reply with the member taken off is the reply reflow2 gives, nothing
  stored is changed by it, and no write is refused for naming no agent (section 11; built 2026-12-21, build 7, step
  7: `crates/tools/tests/who_acted.rs`).

## 11. What flo2-core adds to reflow2 0.105.0's tools

Written on 2026-12-16 and built the same day, with the second step of the increment "increments have teeth": the
first step of the project that adds to a kept tool something a caller asks for, an argument reflow2 does not take
and a field that is on every reply. Until then a difference was a tool, an argument or a sentence left out or said
otherwise, or a field that says what flo2-core did differently on one answer (`index_rebuilt`, `not_computed` and
the like); those stay in section 8. An addition is held to rule 8, and this section is where each one is listed and
set out whole.

Designed on 2026-12-16, with the third step of the same increment: the first addition that is on every write, an
argument every tool that writes takes (`working_on`) and a field every write's reply holds (`increment`). It is
set out at the end of this section and was built with that step, on 2026-12-16.

Designed on 2026-12-16, with the fourth step of the same increment, and built with that step: on the reply of
`add_change_event`, that field also names every open increment the recorded change touches, or says in one line
that it is in none. It is two more members of the one field, no second field and no argument, and it is set out
with the field, under "A recorded change".

Designed on 2026-12-17, with the eighth step of the same increment, and built with that step: a write that leaves a
function built with no requirement behind it says so, in one line. It is one member more of that field,
`built_with_no_requirement`, no second field and no argument, on the reply of whichever tool wrote, and it is set
out under "Every write: what `increment` says of a function built with no requirement".

Designed on 2026-12-16, with the fifth step of the same increment, and built with that step: the first addition
to a tool that reads. The reply of `propagate_from` also names the open increments the change's radius reaches, in
one field, `increments_reached`. It is a row of the table "The additions", held as `plan_epoch`'s `plan` is,
and it is set out under "`propagate_from`: the reply field `increments_reached`".

Built on 2026-12-16, with the sixth step of the same increment: the second addition to a tool that reads. The reply
of `what_next` holds, before its ranked decisions, the current increment and what is scheduled for it and not yet
delivered, in one field, `current_increment`. It is a row of the table "The additions", held as `increments_reached`
is, and it is set out under "`what_next`: the reply field `current_increment`". It is the first read that is handed
what the session said it is working on.

Built on 2026-12-17, with the seventh step of the same increment. The act of
accepting names the increment the work goes to. The four tools that accept a requirement or a decision take an
optional argument, `scheduled_for`, which schedules the accepted record for an open increment in the same call. A
write that leaves a requirement or an idea newly accepted and scheduled for nothing says so once, in one member of
the field every write's reply holds (`increment`), and asks which increment it goes to. And `loop_status` and
`graph_report` list what is accepted and scheduled for nothing in one field, `accepted_unscheduled`: the net behind
the ask. They are six rows of the table "The additions" and one more member of the field of "The additions on every
write", and they are set out at the end of this section, from "`set_requirement_status`: the argument
`scheduled_for`" on.

Built on 2026-12-17, with the first step of the increment "a change leaves something owed": two times are kept
beside each record, when its words last changed and when it last answered
([interface 3](03-read-view-and-write-batch.md), rule 9), and `export_graph` takes one optional argument more,
`words_and_answer_stamps`, which with `stamps` carries them in the file under two names reflow2 0.105.0 does not
know. Without the argument every export is reflow2's, so the file handed to reflow2 never holds the names. It is
a row of the table "The additions", an argument and no reply field, and it is set out at the end of this section,
under "`export_graph`: the argument `words_and_answer_stamps`". The refusal of a write that sets a property under
either name is a row of section 8. What reads the times is `checks`' reading of what stands unanswered behind a
source ([interface 6](06-a-check.md), section 3), built with the second part of that step. A write's reply
says it since step 3 of the increment, and the gap list and the loop's reading say it with step 4.

With its second step (2026-12-17) a person answers what stands unanswered in words, through `acknowledge_gaps`
as it is: "looked at, no change needed" for one item, and "wording only" for every item behind one source. The
tool takes no argument more and writes what it writes for any acknowledgement. Its reply holds one field more,
`recorded_answers`, and only for such an answer. It is a row of the table "The additions", and it is set out at
the end of this section, under "`acknowledge_gaps`: the reply field `recorded_answers`".

With its third step (2026-12-17) a write that changed a source's words says, in its reply, what it left
unanswered behind that source: the second field on every write's reply, `left_unanswered`, beside `increment`.
It is read within an allowance of 96 stored items for the whole write, the owner's number, which stands beside the
bound of 48 on what a call reads outside its handler and apart from it. The field is absent when the write left
nothing unanswered, so every such reply is as it was. It is a row of the table "The additions on every write",
and it is set out at the end of this section, under "Every write: the reply field `left_unanswered`".

With its fourth step (2026-12-18) the gap list, the loop's reading and an export say what stands unanswered over the
whole design, a link drawn behind a source whose words did not change included: `detect_gaps` and `loop_status` in
one field each, `unanswered`, whose rows carry the ids of the two answers in words, and `export_graph`, when it does
not carry the two times, in `unanswered_left_out`, how many items its file cannot say stand unanswered.
`loop_status`'s `clean` is false while the field is there (since 2026-12-24; until then only the field said that the
design does not read clean). Each field is read inside the handler and is absent when nothing stands unanswered, so
the reply is then reflow2's. They are a row of the table "The additions" for `detect_gaps` and one more field in the
rows of `loop_status` and `export_graph`, a tool having one row, and they are set out at the end of this section,
under "`detect_gaps` and `loop_status`: the reply field `unanswered`" and "`export_graph`: the reply field
`unanswered_left_out`".

With its sixth step (2026-12-18) the loop's reading says when a carrier back from the build is overdue:
`loop_status` holds `carriers_overdue` when `reconcile_artifacts` or `reconcile_verification` has not run for more
than 10 change records. Each of the two marks a complete, recording run in the design's `meta`, an empty one
included; the field is read inside the handler, from one stored item and, for a carrier that never ran here, one
count, and is absent when neither is overdue, so the reply is then reflow2's. It is one more field in the row of
`loop_status` in the table "The additions", and it is set out at the end of this section, under "`loop_status`: the
reply field `carriers_overdue`".

Built on 2026-12-21, with step 7 of build 7: who acted is said where a reply shows who wrote something, the first
stage of the template item the owner chose on 2026-12-17. Where reflow2 0.105.0 would leave the agent of an act
blank, a member flo2-core adds beside reflow2's fields, `who_acted`, says "unknown agent", and reflow2's own fields
keep reflow2's words and values. It is neither a top field of one tool's reply nor a field on every write's reply:
it stands beside the fields that show a writer, at the top of a reply or inside it, wherever they are, in the
replies of twelve tools. So it is held in a third way, a list and a table of its own, "The additions beside a writer
shown", and it is set out at the end of this section, under "Beside a writer shown: the member `who_acted`".

### How an addition is held

| What is added | Where it is kept | What holds it |
|---|---|---|
| An argument | one table in `tools`, beside the table of edited words, each row a tool, an argument and the argument's published description. It is laid over reflow2's captured list when the list is read, so the captured list stays as captured ([detailed design 11](../detailed-design/11-tools.md), section 3) | the argument check accepts it and checks what is sent for it, because the check reads the same entry a client is shown (rule 2). `describe_schema` asked about the tool shows it, in its brief form with the words cut to their first sentence as every argument's are, and so does `find_tools` once it is served. A test holds that each row names an argument reflow2's entry does not hold, under that name or as another's alias, that it is optional, and that nothing else in the entry moved |
| A reply field | one list beside the tests, each row a tool and a field of its reply | a test that sets flo2-core's reply of that tool beside one reflow2 gave takes the listed fields off first, and so does a comparison script that compares the tool; one that did not would fail on the field. A test holds that no reply reflow2 gave for that tool holds a field of that name, so taking it off hides nothing reflow2 answers |
| A refusal | with the code that makes it | it is reached only by a call that sends an added argument. Its words are flo2-core's own, and say that nothing was written |
| An argument on every write | one row of a second table in `tools`, beside the first: the argument and its published description, and no tool. It is laid over the entry of every tool whose mark says it writes, after the first table ([detailed design 11](../detailed-design/11-tools.md), section 3) | the argument check accepts it and checks what is sent for it, on every tool that writes, as it does for a row of the first table. A test holds that every tool that writes shows it with the one description, that no tool that reads shows it, that no entry of reflow2's holds an argument or an alias of that name, that it is optional, and that nothing else in any entry moved |
| A reply field on every write | one row of a second list in the same file beside the tests: the field and why it is there, and no tool. `callpath` puts the field on in one stage of its own, after the write's commit ([detailed design 12](../detailed-design/12-callpath.md), stage 12), so no handler writes it | a test holds that the reply of each tool that writes, made through the call path, is the reply made with that stage left out and the one field more, so the stage changes nothing a handler answered. A test holds that no reply reflow2 gave, for any tool, holds a top field of that name. A comparison script that asks the program itself reads the list and takes the field off every reply before it compares |
| A member beside a writer shown | one row of a third list in the same file beside the tests: the member, the tools whose replies may hold it, and why. The handlers put it where a reply shows who wrote something, beside reflow2's fields, at the top of a reply or inside it | a test that sets flo2-core's reply of such a tool beside one reflow2 gave takes the member off at any depth, but never inside a `properties` object, which is a record's or a link's as stored. A test holds that no reply reflow2 gave, for any tool, holds a member of that name outside such an object, so taking it off hides nothing reflow2 answers, and that the table "The additions beside a writer shown" names exactly the list's rows |

The description of an added argument ends with one fixed sentence, so a client can tell it from reflow2's:
"flo2-core's own: reflow2 0.105.0 does not take it."

The table below is the list of additions. A test reads it and fails when it and the two lists in the code differ,
either way, so an addition cannot be made without being named here (`crates/tools/tests/added_one_place.rs`). The
same test reads the description set out below for each added argument and fails when it is not the one a client
is served; and the worked example below is called by a test, which fails when the answer differs from the one
written here in any field (`crates/tools/tests/plan_epoch_steps.rs`). So this section and the code cannot come to
differ without a test saying so.

The tests in `crates/tools/tests/` that set flo2-core's answers beside the ones captured from reflow2 call each
handler as the call path calls it, and not through the call path: `tools` may not use `callpath` (the module
list). A field the call path adds is therefore never in the replies they compare, and they stay as they are,
whichever increments the captured designs hold. What goes through the call path is `host`'s tests, the program
over its input and output, and the one comparison script that starts the program (`tools/compare-served.py`).

### The additions

| Tool | Added argument | Added reply field | What it does | Since |
|---|---|---|---|---|
| `plan_epoch` | `steps` | `plan` | the increment's steps are given as records of the design, each is scheduled for the increment in the same call, the needs between them are drawn, and the reply says what the increment holds and its longest chain of needs | 2026-12-16, increment "increments have teeth", step 2 |
| `propagate_from` | none | `increments_reached`, `works_within`, `did_not_look` | the reply names every open increment the change's radius reaches, each with its id and its name, and says how many records of the radius the field was made from: the whole walk, whatever the reply shows of it; and the part each function the change starts from is given to, what that part may use, and the specs of its interfaces (`works_within`); and what the call named and the walk could not set out from (`did_not_look`) | 2026-12-16, increment "increments have teeth", step 5; `works_within` on 2026-12-30, increment "a design stays modular", step 2; `did_not_look` on 2027-01-01, increment "the rules of the two templates not yet met" |
| `unclaimed_findings` | none | `did_not_look` | the reply names the changes that name nothing they changed, for which no record was read | 2027-01-01, increment "the rules of the two templates not yet met" |
| `what_next` | none | `current_increment` | the reply names the current increment, says how many items are scheduled for it and how many of them are delivered, and lists the ones not yet delivered in the order their needs give, the first `limit` of them. With open increments and none current it says so in one sentence, and a session whose increment is no longer open is told so | 2026-12-16, increment "increments have teeth", step 6 |
| `set_requirement_status` | `scheduled_for` | none | a requirement the call leaves at `accepted` is scheduled for the open increment named, in the same call; a call that names an increment and cannot be scheduled there is refused with nothing written | 2026-12-17, increment "increments have teeth", step 7 |
| `add_requirement` | `scheduled_for`, `rationale` | none | the same, on the call that makes a requirement at `accepted` (`scheduled_for`); and why the need exists is kept with it (`rationale`) | 2026-12-17, increment "increments have teeth", step 7; `rationale` on 2026-12-31, increment "what stops being true is seen", step 1 |
| `set_decision_status` | `scheduled_for` | none | the same, for a decision the call leaves at `accepted` | 2026-12-17, increment "increments have teeth", step 7 |
| `add_decision` | `scheduled_for`, `calculations`, `if_undone`, `moves_schema_to` | `worked_out` | the same, on the call that makes a decision at `accepted` (`scheduled_for`); and each number the decision rests on is worked out from a formula over named inputs, its calculation kept, and said in the reply (`calculations`, `worked_out`); and what the person said of undoing the decision is kept with it (`if_undone`) | 2026-12-17, increment "increments have teeth", step 7, and 2026-12-31, increment "a decision shows what it rests on and what undoing it costs" |
| `loop_status` | none | `accepted_unscheduled`, `unanswered`, `carriers_overdue`, `causes_not_looked_for`, `exported_file`, `delivery_standing`, `stands_to_others`, `open_now`, `one_box`, `work_elsewhere`, `numbers_with_no_origin`, `named_in_text`, `not_said_of_requirements`, `rests_on_what_ended`, `no_longer_shown`, `shown_or_claimed`, `risks`, `looked`, `designs_tied` | on a design with an open increment the reply says how many requirements and ideas are accepted and scheduled for nothing, and lists the first ten (`accepted_unscheduled`); and, in the field `detect_gaps` holds, what stands unanswered, and `clean` is then false (`unanswered`); and whether the comparison of the registered files or the feeding back of test results has not run for more than 10 change records, and `clean` is then false (`carriers_overdue`); and how the file the design was last exported to stands to it, and `clean` is then false while the file is behind (`exported_file`); and the same, the first five of each (`delivery_standing`); and which other designs name this one as a part or as used, and which designs of a hub none names, and `clean` is then false (`stands_to_others`); and what is open now in the design, or in each design of a hub (`open_now`); and which parts are given many functions with no parts inside them, as a question for the person (`one_box`); and which functions are carried out in other parts than their own, as a question too (`work_elsewhere`); and what the records name in their text and no link joins (`named_in_text`); and what the accepted requirements do not say, as a count with five named (`not_said_of_requirements`); and what still rests on a belief that is true no longer, and `clean` is then false (`rests_on_what_ended`); what a failed run took back, and `clean` is then false (`no_longer_shown`); and how many functions are shown by a check that can be run again and how many only claimed (`shown_or_claimed`); and what a risk that happened threatened, and `clean` is then false, and what the open ones lack (`risks`); and which of the gap checks looked, and why the others did not (`looked`); and, on a hub on a person's own machine, which two of its designs the records tie together, and by what (`designs_tied`) | 2026-12-17, increment "increments have teeth", step 7; `unanswered` on 2026-12-18, increment "a change leaves something owed", step 4; `carriers_overdue` on 2026-12-18, step 6; 2026-12-23, a part is never read as the whole; `stands_to_others` on 2026-12-27, a design in a hub says what it is a part of; `exported_file` on 2026-12-29, reported from use; `one_box` on 2026-12-30, increment "a design stays modular", step 1, and `work_elsewhere`, step 3; `looked` on 2027-01-01, the templates' rule on absence; `designs_tied` on 2027-01-01, the owner's word of 2026-12-31 |
| `get_node` | `last_written` | `named_in_text` | who the record, and each link it lists, was last written for and through which agent, "unknown" where nobody was named (`last_written`; 2027-01-01, increment "the rules of the two templates not yet met"); and, on a record read with its links, the records its text names by exact id and those whose text names it, where no link joins the two ("What a record's text names"). Absent when there is none | 2026-12-31, reported from use (F-007) |
| `graph_report` | `page` | `accepted_unscheduled`, `delivery_standing`, `no_longer_shown`, `shown_or_claimed`, `looked`, `page` | the same field; with the argument that lists every open increment set to true it lists every one; and the requirements the delivery line does not count because nothing says how much of them is covered or because a part is, the first five of each, and the checks behind the delivered that say what they did not show (`delivery_standing`); and, asked with `page`, one page file for a person who does not run flo2-core is written, and the reply is what is on it, in `page` alone; and what a failed run took back, with what is shown and what only claimed; and which of the gap checks looked, and why the others did not (`looked`) | 2026-12-17, increment "increments have teeth", step 7; 2026-12-23, a part is never read as the whole; `page` on 2026-12-28, increment "a hub on one machine is read whole, linked and seen", step 3; the last two on 2026-12-31, increment "what stops being true is seen", step 3; `looked` on 2027-01-01, the templates' rule on absence |
| `reconcile_artifacts` | `source` | `source` | which version of its source the design describes is said and kept; and, handed what changed since, the reply says which records those files stand behind and which files no record knows. The source is opened by nobody here. Asked so, the reply holds `source` alone | 2026-12-28, increment "a thing is written once in the design it is about", part 4 |
| `export_graph` | `words_and_answer_stamps`, `last_written`, `format` | `unanswered_left_out`, `sysml`, `report` | the design is answered or written as SysML version 2 text, with a report of what the text does not hold (`format`, `sysml`, `report`; 2027-01-01, increment "a design goes to and from SysML, and is shown by concern", step 2); the file also says who each record and link was last written for, outside its content hash (`last_written`; 2027-01-01, increment "the rules of the two templates not yet met"); with `stamps`, the file also carries when each record's words last changed and when it last answered, on each record that holds the time; without it, or without `stamps`, the export is reflow2's (`words_and_answer_stamps`); and an export that does not carry the two times says how many items, behind how many sources, stand unanswered that the file cannot say (`unanswered_left_out`) | 2026-12-17, increment "a change leaves something owed", step 1; `unanswered_left_out` on 2026-12-18, step 4 |
| `snapshot_before_change` | `rationale` | `absorbed_markup` | why the change is made, kept on the change event as `add_change_event` keeps it; nothing is written when it is left out (`rationale`). When the call's `name` swallowed it, as tool-call markup, the reply says so in reflow2's words (`absorbed_markup`) | 2026-12-23, the four faults copied from reflow2 |
| `import_graph` | none | `prior_state_preserved` | which records the import replaced something of, how many, and the snapshots that hold what each held; absent when it replaced nothing | 2026-12-23, the four faults copied from reflow2 |
| `acknowledge_gaps` | none | `recorded_answers` | an acknowledgement given under the id of an item that stands unanswered behind a source, or under the source's id for all of them, is one of the two answers a person gives in words; the reply names each such acknowledgement of the call, and holds the field only then | 2026-12-17, increment "a change leaves something owed", step 2 |
| `detect_gaps` | none | `unanswered`, `delivery_standing`, `one_box`, `work_elsewhere`, `looked` | the reply says what stands unanswered behind the design's sources, or behind those in scope: how many sources and items, and the first five sources, each with its first five items and the ids that answer them in words; and which requirements have something built and checked behind them and no link that says how much of them it covers, each once with the one question and how each answer is written, which are covered in part, and which passing checks say what they did not show (`delivery_standing`); and which parts are given many functions with no parts inside them (`one_box`); and which functions are carried out in other parts than their own, as a question too (`work_elsewhere`); and which checks looked, and why the others did not (`looked`) | 2026-12-18, increment "a change leaves something owed", step 4; 2026-12-23, a part is never read as the whole; `one_box` on 2026-12-30, increment "a design stays modular", step 1, and `work_elsewhere`, step 3; `looked` on 2027-01-01, the templates' rule on absence |
| `closure_report` | none | `delivery_standing`, `each_budget` | the same, the first five of each; and each budget of the design with its total, what is left of its limit, whether the margin asked for is kept, the parts that give no value, no source or another unit, and the decisions that rest on it ("How a budget stands") | 2026-12-23, a part is never read as the whole; 2026-12-31, increment "a decision shows what it rests on and what undoing it costs" |
| `arrival_delta` | none | `delivery_standing` | the same, for the requirements scheduled for the moment, every one | 2026-12-23, a part is never read as the whole |
| `add_capability` | `coverage` | `coverage_not_said` | how much of the requirement `satisfies` names the capability covers, kept on the link (`coverage`); and, when the link does not say, one line that it does not (`coverage_not_said`) | 2026-12-23, a part is never read as the whole |
| `draw_edges` | none | `coverage_not_said` | a link the call wrote that satisfies a requirement and does not say how much of it: how many, the first five, and one line | 2026-12-23, a part is never read as the whole |
| `create_edge` | none | `coverage_not_said` | a link the call wrote that satisfies a requirement and does not say how much of it: how many, the first five, and one line | 2026-12-23, a part is never read as the whole |
| `create_edges` | none | `coverage_not_said` | a link the call wrote that satisfies a requirement and does not say how much of it: how many, the first five, and one line | 2026-12-23, a part is never read as the whole |
| `add_verification` | `does_not_show` | `still_does_not_show` | what the check did not show, kept on it and said of every requirement that reads delivered on it (`does_not_show`); and, when a passing run is recorded that says nothing of it, that it still stands (`still_does_not_show`) | 2026-12-23, a part is never read as the whole |
| `set_verification_status` | `does_not_show` | `still_does_not_show` | what the check did not show, kept on it and said of every requirement that reads delivered on it (`does_not_show`); and, when a passing run is recorded that says nothing of it, that it still stands (`still_does_not_show`) | 2026-12-23, a part is never read as the whole |
| `add_change_event` | `finishes` | `finishes`, `steps_not_named` | the steps of an increment the change finishes; the reply says of each whether it now reads done and, if not, what is missing (`finishes`), and asks about the open steps the change touches and does not name (`steps_not_named`) | 2026-12-28, increment "several sessions work one plan without losing each other's work", step 2 |
| `add_constraint` | `calculation` | `worked_out` | the limit is worked out from a formula over named inputs, exactly and with units, in the call that saves it, and its calculation is kept; the reply gives the number, the formula and the working | 2026-12-31, increment "a decision shows what it rests on and what undoing it costs" |
| `record_finding` | `root_cause` | `cause_stated` | whether the cause of a defect was looked for, and, when it was, each candidate with the measurement that could have ruled it out and what came back; a defect is refused without it; and any other finding that states a cause is asked whether it was looked for | 2026-12-28, a cause is written only with its steps walked, and 2026-12-30 |
| `create_node` | none | `cause_stated` | a finding it writes that states a cause, and is no defect, is asked whether the cause was looked for | 2026-12-30, the same |
| `create_nodes` | none | `cause_stated` | a finding it writes that states a cause, and is no defect, is asked whether the cause was looked for | 2026-12-30, the same |

### The additions on every write

One row for each argument that every tool that writes takes and each field that every write's reply holds. No row
names a tool: the 53 of the 76 whose entry is not marked as reading take the argument, and their replies hold the
field. The program serves 66 of the 74 today, and 49 of those write. The test that reads the table above reads
this one too, against the second table in `tools` and the second list beside the tests, either way. The fourth
step of the increment adds no row: what it adds is inside the field `increment`, so the field's row names it, and
neither list holds a row for it. The seventh step adds no row either, for the same reason: what it adds to a write's
reply is one member more of the same field. Step 3 of the increment "a change leaves something owed" adds the
second row: a field and no argument. Step 7 of that increment adds the third, `with_no_module`, a field and no
argument too.

| Added argument | Added reply field | What it does | Since |
|---|---|---|---|
| `working_on` | `increment` | a session says which open increment it is working on, or leaves it to be worked out; every write's reply says which increment is current and whether the write touched it, and after three writes in a row that touched no open increment it asks once what to do. On the reply of `add_change_event` the field holds two members more, `change_touches` and `change_in_none`: every open increment the recorded change touches, or one line saying it is in none. On the reply of a write that leaves a requirement or an idea newly accepted and scheduled for nothing it holds one member more, `accepted_unscheduled`: the record, the open increments, and one ask | designed 2026-12-16, increment "increments have teeth", step 3; built with that step. The two members on `add_change_event`'s reply: 2026-12-16, increment "increments have teeth", step 4. The member `accepted_unscheduled`: 2026-12-17, increment "increments have teeth", step 7 |
| none | `left_unanswered` | a write that changed the words of a requirement, an accepted decision or an interface says which files and checks behind it have not answered since: for each such source the count, whether the reading went as far as it could (`or_more`), the first five by id, and the ids that answer them in words through `acknowledge_gaps`. Read within an allowance of 96 stored items for the whole write, beside the bound of 48 on what a call reads outside its handler and apart from it. Absent when the write left nothing unanswered; `not_read` alone, with the reason, for an import and a write of more than 10,000 changes, and when the reading failed. A link drawn behind a source whose words the write did not change is not in it: `unanswered_in_design` reads that, served by step 4 | 2026-12-17, increment "a change leaves something owed", step 3 |
| none | `with_no_module` | a write that made a function, or took the last module from one, and left no module delivering it says so: how many, the first five by id, and one sentence that asks whether a new module should deliver each or which existing one does, with the calls that answer it. It is read as the gap check `unallocated_capabilities` reads, with that check's own functions, on a design that holds a component or a flow, within the bound on what a call reads outside its handler. The field is absent when the write left no such function | 2026-12-18, increment "a change leaves something owed", step 7 |
| `as_read` | `records_written` | a write says what it read of the records it rests on, and is refused when one has changed since; every write's reply names the records it wrote, each with its mark now and when it had last changed before | 2026-12-28, increment "several sessions work one plan without losing each other's work", step 1 |
| none | `held_elsewhere` | a write that made a requirement, a decision or a function another design of the hub already holds names that design and the record there, and says how to refer to it instead of keeping a second copy; designs that were not asked are named with why. Read after the write, one design at a time, on a clock of its own of 3 seconds. Absent when nothing was found and every design was asked | 2026-12-28, increment "a thing is written once in the design it is about", part 2 |
| none | `may_belong_lower` | a write that made a requirement, a decision or a finding whose name names one design below this one, and nothing in it another, says so and what to do if the person agrees: a sign and not a proof. Absent otherwise, and in a design that has no part with a design of its own | 2026-12-28, increment "a thing is written once in the design it is about", part 3 |
| none | `worked_out_again` | a write that changed a quantity has worked out again every kept calculation that took it, in the same write, and says each number before and after and what rests on it. Absent when no number moved, and on an import | 2026-12-31, increment "a decision shows what it rests on and what undoing it costs" |
| none | `budgets_moved` | a write that moved a budget says how it stands now and what it was ("How a budget stands"). Absent when it moved none, and on an import | 2026-12-31, increment "a decision shows what it rests on and what undoing it costs" |
| none | `origin_not_said` | a write that touched a decision which states a number with no origin names the number, and says how it is given one ("Where a decision's number came from"). Absent when there is none, and on an import | 2026-12-31, increment "a decision shows what it rests on and what undoing it costs" |
| none | `rests_on_what_was_settled` | a write that settles a decision says how many built things and other decisions rest directly on it, and is refused where that is five or more and the decision holds no answer in `if_undone` ("What rests on a decision"). Absent when nothing rests on it, and on an import | 2026-12-31, increment "a decision shows what it rests on and what undoing it costs" |
| none | `rested_on_what_ended` | a write that says a belief is true no longer names everything that rested on it, directly or through another ("A belief that stops being true"). Absent when it ended none that something rested on, and on an import | 2026-12-31, increment "what stops being true is seen", step 2 |
| none | `names_not_linked` | a write that made a record, or changed its text, names the records that text names by exact id and no link joins ("What a record's text names"). Absent when there is none, and on an import | 2026-12-31, reported from use (F-007) |
| none | `a_risk_happened` | a write that says a risk happened names everything it threatened, directly or through another ("`loop_status`: the reply field `risks`"). Absent when it said that of none, and on an import | 2026-12-31, increment "what stops being true is seen", step 4 |

The eighth step of the increment adds no row either, for the reason the fourth adds none: what it adds is one member
more of the field `increment`, `built_with_no_requirement`, on the reply of a write that left a function built with
no requirement behind it. Neither list holds a row for it. The member is set out under "Every write: what
`increment` says of a function built with no requirement".

### The additions beside a writer shown

One row for each member flo2-core puts beside reflow2's fields wherever a reply shows who wrote something. A row
names the tools whose replies may hold it, and the test that reads the two tables above reads this one too, against
the list `beside_a_writer` in the same file beside the tests, either way.

| Added member | Tools | What it does | Since |
|---|---|---|---|
| `who_acted` | `get_node`, `scan_nodes`, `create_node`, `create_nodes`, `replace_text`, `create_edge`, `create_edges`, `authored_by`, `draw_edges`, `ask_question`, `answer_question`, `open_questions` | where a reply shows an author link or a question's answer and no agent was named for the act, it names each of reflow2's agent fields left empty and says "unknown agent" for it. Absent where every agent was named, where the writer is itself an agent, and where nothing shows a writer | 2026-12-21, build 7, step 7 |
| `run_again` | `get_node`, `scan_nodes` | on an Artifact that keeps a calculation, and on no other record: whether its text, run again now, gives what it says, and whether its number is still what the design gives ("What a kept calculation says when it is read") | 2026-12-31, increment "a decision shows what it rests on and what undoing it costs" |
| `as_read` | `get_node`, `scan_nodes` | the mark of a record given whole, beside its `properties`, for a write to send back ("Every write: the argument `as_read`") | 2026-12-28, increment "several sessions work one plan without losing each other's work", step 1 |

### `plan_epoch`: the argument `steps`

Optional. Left out, sent as null or sent empty, the increment is planned as reflow2 plans it. Its published
description, word for word:

```json
"steps": {
  "default": null,
  "description": "THE INCREMENT'S STEPS: each a record of this design that is already there (a Requirement, Capability, Question, Verification or Decision), given by its id with the steps it needs first. Each is scheduled for this increment in this call (SCHEDULED_FOR), and each need is drawn from the step to the step it needs first (DEPENDS_ON), so an increment is not planned as a list in prose. Every step is checked before anything is written, and one refusal names every problem. A step already scheduled here keeps its claim. The reply's `plan` says what was scheduled, the needs drawn, how many items the increment holds and its critical path, the longest chain of needs. Left out or empty, the increment is planned as before, and `plan` says what it holds. flo2-core's own: reflow2 0.105.0 does not take it.",
  "items": {
    "additionalProperties": false,
    "description": "One step of an increment, for `plan_epoch`'s `steps`.",
    "properties": {
      "item_id": {
        "description": "The record that is the step: a Requirement, Capability, Question, Verification or Decision that is already there. Make it with its own tool first.",
        "type": "string"
      },
      "item_type": {
        "default": null,
        "description": "The record's type. Optional: worked out from the id. Needed only when more than one type holds the id.",
        "type": ["string", "null"]
      },
      "modality": {
        "default": null,
        "description": "`expected` (a plan, the default) or `required` (an obligation whose miss at arrival is a violation). Left out for a step already scheduled here, the claim keeps the one it has.",
        "enum": ["expected", "required", null],
        "type": ["string", "null"]
      },
      "needs": {
        "default": null,
        "description": "The steps this one needs first, by id: each another step of this call, or an item already scheduled for this increment.",
        "items": {"type": "string"},
        "type": ["array", "null"]
      }
    },
    "required": ["item_id"],
    "type": "object"
  },
  "type": ["array", "null"]
}
```

A step's fields are named as `schedule_for`'s and as the items of `close_increment`'s `leftovers` are (`item_id`,
`item_type`, `modality`), so scheduling has one vocabulary. The five types a step may be are the ones the schema
lets a SCHEDULED_FOR link leave from, read from the schema and not kept as a second list.

What the call does with them, once every check has passed:

- **Each step is scheduled for the increment**: a SCHEDULED_FOR link from the step to the epoch, `expected` unless
  the step says `required`, written by the function a `draw_edges` item `schedule_for` runs, so every rule on
  that link applies. A step already scheduled for the increment keeps its link as it is and is reported as
  already there.
- **Each need is drawn**: a DEPENDS_ON link from the step to the step it needs first, written by the function a
  `draw_edges` item `depends_on` runs. DEPENDS_ON is the link the schema has for "the source needs the target";
  it may join any two record types, and never a record to itself. A need already drawn is left as it is and
  reported as already there.
- **Nothing is taken away.** Planning adds to a plan: no step is un-scheduled, no need is deleted and no claim's
  modality is changed, so the call never asks that the plan be on the record first.

### `plan_epoch`: the refusals `steps` can meet

The epoch's own checks run first, as before, and refuse in reflow2's words whatever `steps` holds; a null that
unsets nothing (one sent for `status`) is among them. Then the steps are checked, all of them, before anything is
written. Each refusal below is a protocol error of the kind "bad
arguments", as every refusal of a handler is (section 3), and after it nothing is written: neither the epoch nor a
link.

Steps given for an increment that is not open, as the call would leave it:

```text
Validation error on DesignEpoch.status: '{epoch}' reads `{status}`, and steps are planned only for an open increment (`planned`), so nothing was written. {how}
```

`{how}` is "It has happened: an item still owed there is scheduled with a `draw_edges` item `schedule_for`." for
an increment that arrived, and "Reopen it first with add_epoch (`status: planned`)." for one closed as deferred,
dropped or superseded.

An increment that reads `planned` and that an accepted decision has withdrawn takes no steps either (2026-12-25):

```text
Validation error on DesignEpoch.steps: '{epoch}' was withdrawn by the accepted decision(s) {by}, and steps are planned only for an increment that stands, so nothing was written. Plan them for another increment; or, if this one is wanted after all, take the withdrawal back first: record in a new decision whatever else {by} decided that still holds, and move {by} to `superseded` with set_decision_status.
```

Every other problem is named in one refusal, the problems in the order of the steps, each step's own before its
needs', and a circle last, joined by "; ":

```text
Validation error on DesignEpoch.steps: the steps given for '{epoch}' were not scheduled, and nothing was written, the increment's own fields included: {problems}.
```

| The problem | Its words |
|---|---|
| A step whose `item_id` is empty | "step {n} names no record: its `item_id` is empty", where {n} counts from 1 |
| The same step twice | "'{id}' is given as a step twice; give it once, with all it needs" |
| A type a schedule link may not leave from, given in `item_type` or worked out from the id | "'{id}' is a {type}, which cannot be scheduled for an increment; a step is a Requirement, Capability, Question, Verification or Decision" |
| An id that names no record | "'{id}' names no record of this design; a step is a record that is already there, so make it with its own tool first, or check the id". With `item_type` given it begins "'{id}' names no {type} of this design;" |
| An id more than one type holds, with no `item_type` | "'{id}' is held by more than one type ({types}); say which with `item_type`" |
| A modality that is neither of the two (met only by a call the argument check did not see) | "'{id}' has modality `{modality}`; a step is `expected` (a plan, the default) or `required` (an obligation)" |
| A step already scheduled here under the other modality | "'{id}' is already scheduled for '{epoch}' as `{had}`, and this call says `{asked}`; planning does not change a claim already made. Leave `modality` out to keep it, or change it with a `draw_edges` item `schedule_for`, which asks that the plan be on the record first" |
| A need whose id is empty | "'{id}' needs a record whose id is empty" |
| A need of itself | "'{id}' cannot need itself" |
| A need that is neither another step of this call nor already scheduled for this increment | "'{id}' needs '{need}', which is neither a step of this call nor scheduled for '{epoch}'; a need joins two steps of one increment, so give '{need}' as a step too, or leave the need out" |
| Two types the needs link may not join (none, by the schema as it stands) | "'{id}' ({type}) cannot need '{need}' ({need type}): the schema's DEPENDS_ON does not join a {type} to a {need type}" |
| A circle this call's needs would close, among themselves or with needs already drawn among the items scheduled for the increment | "the needs run in a circle ('{a}' needs '{b}', '{b}' needs '{a}'); no step of a circle can be the first, so leave one of these needs out", every hop of the circle named, from its least id |

A check that needs what an earlier problem left unknown is passed over: the pair of types of a step whose type
could not be worked out, and a circle through such a step. A need said twice for one step is read once and is no
problem. A step given more than once is read where it is given first, with the needs given there, and the problem
is said once. One problem cannot be reached by a call today and is held by a test of the unit alone: the pair of
types, since the schema's DEPENDS_ON joins any two. A modality that is neither of the two is refused by the
argument check before the call runs, in the check's own words, naming the step: "`steps[0].modality`: expected
one of `expected`, `required`, or null".

### `plan_epoch`: the reply field `plan`

The reply is reflow2's, the epoch as stored (with `unset` when a null unset a field), and one more field, `plan`,
an object. It is there on every reply of `plan_epoch`, with steps or without, because it says what the increment
holds. A write's receipt leaves it as it is.

| In `plan` | What it holds |
|---|---|
| `scheduled` | one entry for each step this call gave, in the order given: `item_id`, `item_type`, `modality` (the claim's, as it stands), and `already_scheduled`, true when the step was scheduled for the increment before this call and its link was left as it was. Empty when no step was given |
| `needs` | one entry for each need this call gave, in the order given: `item_id` (the step that needs), `needed_id` (the step it needs first), and `already_drawn`, true when the link was there before this call and was left as it was. Empty when no need was given |
| `items` | how many items are scheduled for the increment once the call is done: this call's, and every one scheduled before it by any tool |
| `critical_path` | the longest chain of needs among everything scheduled for the increment, as ids in the order the work can be done: first the item that needs nothing in the chain, last the item that waits on all of it. Empty when there is no chain |
| `no_steps` | present only when `items` is 0: one sentence saying the increment holds no steps |
| `no_critical_path` | present only when items are scheduled and no chain can be given: one sentence saying why |

**The chain.** For the chain, a need is any DEPENDS_ON link from one item scheduled for the increment to another
item scheduled for it, whichever tool drew it: a link does not say who drew it. A link to a record that is not
scheduled for the increment is not followed, so the reading never leaves the increment. A chain holds at least two
items, and its length is the number of items in it: no step holds a duration, so the path is counted in steps, not
in time. Among chains of equal length the answer is the one whose ids come first when the two lists are compared
id by id, so the same design always gives the same answer.

The three sentences, each the whole value of its field:

```text
'{epoch}' holds no steps: nothing is scheduled for it. Give `steps` to plan_epoch, each a record of this design with what it needs first, and each is scheduled for it in the same call.
No item scheduled for '{epoch}' needs another item scheduled for it, so there is no chain of needs.
The needs among the items scheduled for '{epoch}' run in a circle ('{a}' needs '{b}', '{b}' needs '{a}'), so there is no longest chain. Take one of those DEPENDS_ON links off with delete_edge.
```

The first ends after "nothing is scheduled for it." on an increment that does not read `planned`, since steps
would be refused there. The third is said of a circle that was in the design before the call and that none of the
call's needs is part of: the call did not make it and is not refused for it.

**A worked example.** The design holds three capabilities and a requirement. One call plans an increment and gives
them as its steps:

```json
{
  "id": "epoch:first-write",
  "name": "A first write and read",
  "epoch_type": "milestone",
  "sequence": 30,
  "steps": [
    {"item_id": "cap:store-opens"},
    {"item_id": "cap:record-is-written", "needs": ["cap:store-opens"]},
    {"item_id": "cap:record-is-read", "needs": ["cap:record-is-written"], "modality": "required"},
    {"item_id": "req:nothing-is-lost", "needs": ["cap:store-opens"]}
  ]
}
```

The reply:

```json
{
  "graph_id": "0123456789abcdef",
  "node_id": "epoch:first-write",
  "node_type": "DesignEpoch",
  "properties": {
    "epoch_type": "milestone",
    "name": "A first write and read",
    "sequence": 30,
    "status": "planned"
  },
  "plan": {
    "scheduled": [
      {"item_id": "cap:store-opens", "item_type": "Capability", "modality": "expected", "already_scheduled": false},
      {"item_id": "cap:record-is-written", "item_type": "Capability", "modality": "expected", "already_scheduled": false},
      {"item_id": "cap:record-is-read", "item_type": "Capability", "modality": "required", "already_scheduled": false},
      {"item_id": "req:nothing-is-lost", "item_type": "Requirement", "modality": "expected", "already_scheduled": false}
    ],
    "needs": [
      {"item_id": "cap:record-is-written", "needed_id": "cap:store-opens", "already_drawn": false},
      {"item_id": "cap:record-is-read", "needed_id": "cap:record-is-written", "already_drawn": false},
      {"item_id": "req:nothing-is-lost", "needed_id": "cap:store-opens", "already_drawn": false}
    ],
    "items": 4,
    "critical_path": ["cap:store-opens", "cap:record-is-written", "cap:record-is-read"]
  }
}
```

Two chains start at `cap:store-opens`: one of three items, to `cap:record-is-read`, and one of two, to
`req:nothing-is-lost`. The longer is the critical path. The same call sent again writes no link: every entry
then reads `already_scheduled` or `already_drawn` true, and `items` and `critical_path` are the same.

The same increment planned with no steps, on a design where nothing is scheduled for it, is answered with
reflow2's reply and:

```json
"plan": {
  "scheduled": [],
  "needs": [],
  "items": 0,
  "critical_path": [],
  "no_steps": "'epoch:first-write' holds no steps: nothing is scheduled for it. Give `steps` to plan_epoch, each a record of this design with what it needs first, and each is scheduled for it in the same call."
}
```

### Choices made in designing `steps`, each open to the owner's objection

The two requirements and the two settled points of section 9 are the owner's. These are the designer's, made on
2026-12-16 so that the step could be designed whole, and each can be changed by a word:

1. **A step is given by the id of a record that is already there**, not as a record made in the call. The
   requirement allows both ("as records (or as the ids of records)"). A record made here would need every check
   its own tool makes (the fields required to create it, the near-match check, the owner's word for a status that
   settles), said a second time inside `plan_epoch` for each of five types. The cost of the choice is one call
   more for a step that is not recorded yet.
2. **Planning does not change a claim already made.** A step already scheduled under the other modality is
   refused, and pointed to the `draw_edges` item `schedule_for`, which holds that change to the plan being on the
   record. So `plan_epoch` only ever adds to a plan.
3. **Steps are planned only for an open increment.** An increment that arrived or was closed is not given steps
   by this call. reflow2's own scheduling does not ask this, and still does not here.
4. **A need joins two items of one increment.** What one increment owes another is the order of the two
   increments, not a need between steps.
5. **A need is a DEPENDS_ON link**, and no new link type or property is added, so the schema files stay as copied
   from reflow2 and a design still exports as reflow2 reads it. The readings the design already has see a need as
   any other dependency: a change's walk follows it (`propagate_from`), a circle of them is the circular
   dependency the checks find, and between two capabilities that are each allocated to a part it counts in the
   coupling `graph_report` weighs.
6. **The critical path is counted in steps**, since the design holds no duration for one.
7. **A schedule link drawn here carries no `recorded_at`**, as a `schedule_for` item sent without one carries none.
8. **The tool's own description stays reflow2's.** The argument's description says what `steps` does.

### Every write: the argument `working_on`

Designed on 2026-12-16, with the third step of the increment "increments have teeth", and built with that step.
Optional, on every tool that writes. Its published description, word for word, the same on each. It is short
because every client's tool list holds it 52 times; what it does not say is said here:

```json
"working_on": {
  "default": null,
  "description": "THE INCREMENT THIS SESSION IS WORKING ON: an open DesignEpoch's id, kept for its later writes; empty clears it. flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["string", "null"]
}
```

| Sent | What it does |
|---|---|
| left out, or null | nothing is said on this call: what the session said before holds, and with nothing said the current increment is worked out |
| an id that names an open increment (a DesignEpoch whose `status` reads `planned`, and that no accepted decision has withdrawn, since 2026-12-24) | the session is working on that increment from this call on, on this design, whatever the increment holds. Spaces around the id are not part of it. Refused, since 2026-12-30, when the session leaves another that is finished and not marked (below) |
| an id that names no increment, or an increment that is not open | it is not taken: the write is made as sent, the session is as it was, and the reply's `increment` says why in `not_taken` |
| empty, or spaces only | what the session said is cleared, and from this call on the current increment is worked out again |

- **It is one of `callpath`'s general arguments, as `echo` is.** Stage 2 takes it out by its name once the
  arguments have been checked, so no handler sees it and no tool's own arguments change. Stage 3 never sees it, so
  it is not cleaned: an id that holds a hidden character names no increment, and is not taken.
- **A wrong id is said in the reply, never refused.** An argument of this name can meet two refusals: the argument check's,
  for a value that is neither text nor null, as for any argument that does not fit its published description (rule 2);
  and the next.
- **An increment that is finished is marked before the session goes on to another** (the owner's word of 2026-12-28; built
  2026-12-30). A write that says another open increment is refused, with nothing written, when every step of the one the
  session said before is done, at least one, and that one is still open. A step is done as the field `nothing_left` reads
  it. It is marked in one of two ways:

  1. *arrived*: `add_epoch` with its id and `status` `arrived`, on the owner's word that it is shown working;
  2. *finished, and waiting for the owner*: a question about it (`ask_question`, `about` the increment) put to a person and
     not answered. Nothing else is stored for the mark. The increment still reads `planned`, so nothing takes it for
     complete, and the question is listed for that person until they answer (`open_questions`, and `waits_for_a_person` of
     `loop_status`' `open_now`). Answered, it waits no longer, and is to be marked arrived or given the step that is
     missing. A question put to an agent marks nothing.

  It is asked of the design as the call will leave it, so the call that marks the one may say the other. A call that only
  checks, one that carries nothing out and `import_graph` are asked too, on the design as it stands. A session that clears
  what it said and then says another is asked about the one it cleared. Not held: a session that has said no increment, one that
  leaves an increment with a step still open, or with no step, and every write that says none or the same one. What a
  session said lasts as long as the session, and this with it. The refusal, word for word:

```text
Nothing was written. This session was working on '{from}' ({name}): every step of it is done ({n}), and it is not marked. Mark it before going on to '{to}', then send this call again: on the owner's word that it is shown working, add_epoch with the id '{from}' and `status` `arrived`; or, if it waits for the owner's own try or word, ask_question `about` '{from}', `asked_of` the owner, which lists it for them until they answer. To write this without going on, send it without `working_on`.
```

- **The refusal of an argument a tool does not take names it.** That refusal lists every argument the tool
  takes, so for a tool that writes the list holds `working_on`, at its place in the order, where reflow2's list
  for the same call does not. It is the one place the argument shows in words reflow2 also says, on every design,
  with an open increment or without. The tests that set such a refusal beside reflow2's say reflow2's list as
  flo2-core says it, from the table of what is added (found while building, 2026-12-16).
- **The session takes it only when the call is answered with a reply.** A call that is refused, at any stage,
  leaves the session as it was, and a refusal says nothing of the increment.
- **It is said to the session, and nothing is written for it**: no record, no property, no link, nothing in an
  export. The session is the connection ([interface 9](09-a-session.md)). Over stdio that is from the client's
  opening of the connection until the connection ends. Where a gateway sends several callers over one connection, each
  seat it names holds its own (since 2026-12-28). Through a hub what was said is held for each design apart. A call made from the shell with `--call` is a session of one call: what it says holds for that
  call. When the connection ends, what was said is gone, and the next session starts from the increment the
  design works out.
- **flo2-core takes what the call says.** Whether the person named the increment, or the agent proposed it and
  the person confirmed, happens before the call and is not something the program can tell.

### Every write: the argument `as_read`

Added on 2026-12-28, on the owner's word, as the first step of the increment "several sessions work one plan without losing
each other's work". Optional, on every tool that writes. Its published description, word for word, the same on each:

```json
"as_read": {
  "additionalProperties": {"type": "string"},
  "default": null,
  "description": "{id: the `as_read` a read gave}: refused if that record changed since, so nobody's work is overwritten unseen. flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["object", "null"]
}
```

**The mark.** `get_node`, and `scan_nodes` in full, give `as_read` beside a record's `properties`: the first 12 hex digits
of the hash of those properties. It is outside the size a reply is held to. A record given in brief and a search's hit do not
show the record whole, and have none.

**Sent back.** A write names each record it rests on and the mark it was read with, for one record or many:
`{"req:x": "3f9a1c2b4d5e"}`. A record may be one the write does not itself change. The whole hash is taken too, which is what
`prior_content_hash` gives.

1. *It is asked in the write's own batch, before the tool runs.* Nobody can write between the check and the write. An
   import asks the same in the batch it opens itself. A check only is asked too.
2. *When a record is not as it was read, the call is refused and nothing of it is written.* The refusal names every such
   record, says when it last changed and what its mark is now, and names the properties that differ from what was read, where
   a kept version of the record shows them. A record that is gone, and a value that is no mark, are refused in the same
   words.
3. *A record that reads as it was read passes*, whatever was written and taken back in between.
4. *A link is not part of the mark.* One drawn meanwhile refuses no write.
5. *Nobody has to send it.* A write that sends none is made as before.
6. *Through a hub*, an id may carry its design's id, as anywhere else.

The refusal:

```text
Nothing was written: what this call says it read (`as_read`) is not what the design holds now.
  · '{id}' has changed since you read it, last at {time}. What differs from what you read: `{property}`, `{property}`. Its mark is now "{mark}".
Read it again, put your change on top of what it says now, and send its new mark.
```

The server does not keep who read what. A caller is known by its door, its person and its app, so two sessions of one
person's app are one caller, and only the mark tells them apart.

### Every write: the reply field `records_written`

Added with the argument above. It is absent when the write made or changed no record, on a check only, and on
`import_graph`, whose changes are not listed.

| Member | What it holds |
|---|---|
| `records` | the first 20 records the write made or changed, in the order it did: each its `node_id`, its mark now (`as_read`) and, when it was there before, when it had last changed (`last_changed_before`) |
| `left_out` | how many more; absent when all are named. A read gives the mark of each |

The next write can send the mark given here, with nothing read again. `last_changed_before` is how a session that sent no
mark can see that somebody else had been there. The versions a write keeps by itself are not named.

### Every write: the reply field `held_elsewhere`

Built on 2026-12-28, with part 2 of the increment "a thing is written once in the design it is about". In a hub a thing is
written once, in the design it is about, and the others refer to it. When a write makes a requirement, a decision or a
function that another design of the hub already holds, the write goes through and its reply names the design and the record.
Nothing is refused and nothing is written in any other design.

**When it is there.** On the reply of a tool that writes, when the write made such a record and another design holds one that
reads like it, or a design that should have been asked was not. A record is looked for when it is new, says at least twelve
words in its name and main text, is not dropped or superseded, and is no statement in a line of reasoning and no
acknowledgement. One already linked to the other design's record is left out: whoever wrote it knows. A revision, a write that
made none of the three, a check only, a refusal, an import and a write of more than 10,000 changes hold no field, and neither
does a write in a design no other can be reached from.

**Which designs are asked** and how long it may take is [interface 8](08-find-a-design-by-its-id.md)'s (section 3, "What another design
holds already"); how close two
records must read is `kinds`' (`kinds::common::held_elsewhere::CLOSE`), and two with one name of at least five words are named
however they read.

| Member | What it holds |
|---|---|
| `count` | how many records of other designs read like one this write made |
| `records` | the first 6 of them, the closest first: the record written (`written`), the other design (`other_design`) and what it is called (`called`), the record there (`other_id`, `node_type`, `name`, `status`) |
| `note` | what to do, word for word below |
| `not_asked` | present only when a design was not asked: how many (`count`) and the first 5, each with why (`designs`) |
| `written_not_looked_for` | present only when the write made more than 20 such records: how many were not looked for |

`note` when a record was found:

```text
The write was made as sent. Another design of this hub already holds a record that reads like it. Open each with get_node, its `other_id` with `member` set to its `other_design`, and compare. Where both say one thing, tell the person which design it is about, keep it there, and have the other refer to it, not say it again: review_relations with `other_design` and `other_id`. Where they differ, nothing is owed.
```

and when none was, and a design was not asked:

```text
The write was made as sent. The designs in `not_asked` were not asked whether they hold it already, so nothing found here is not nothing there. search_design with `member` asks one.
```

### Every write: the reply field `may_belong_lower`

Built on 2026-12-28, with part 3 of the increment "a thing is written once in the design it is about", for the owner's accepted
requirement that what belongs wholly to one design below is put to a person as a candidate to move down, and their choice that
a new decision or finding is asked about where it is written, the old ones staying. It holds at every tier: in any design that
names others as its parts.

**When it is there.** On the reply of a tool that writes, when the write made a requirement, a decision or a finding whose name
names one design that is a part of this one, and neither its name nor its main text names another. A design is named by what its
pin calls it, up to the first comma, bracket or colon, as whole words, in any case. Not asked about: an acknowledgement, a statement
in a line of reasoning, and what is linked to a record of that design. The write is never refused, and `clean` is not touched.

| Member | What it holds |
|---|---|
| `count` | how many such records the write made, of the first 20 |
| `records` | the first 5: `node_id`, `node_type`, the design it names (`design`) and what its pin calls it (`called`) |
| `note` | what to do, word for word below |
| `not_read` | alone, when the reading failed: the failure, and that the write was made as sent |

```text
The write was made as sent. Each of these names one design below this one and no other, which is a sign and not a proof. Read it: where it is wholly about that design, say so to the person and ask to have it there and not here. On a yes, a requirement goes with receive_from_design there, then send_to_design here, kind `moved`; a decision or a finding made just now is written there, then delete_node takes it out here. Where it spans more than that design, it stays.
```

A requirement is asked about again in `loop_status`, in `stands_to_others`, until it goes or a person says it stays. A decision
or a finding is asked about here, once.

### Every write: the reply field `increment`

Designed on 2026-12-16, with the same step, and built with it. One object, on every write's reply.

**When it is there.** On the reply of every tool that writes, when the call is answered with a reply and the
design holds an open increment: a DesignEpoch whose `status` reads `planned` and that, since 2026-12-24, no accepted
decision has withdrawn (section 8). A check-only call and a write that
changed nothing hold it too. A refusal never holds it, in either shape, and a read's reply never does. On a design
that holds no open increment it is absent, and nothing is counted or asked: epochs that arrived or were closed
are not increments to work on. The one exception is a reply that has something to say about `working_on` on such
a design (`not_taken` or `no_longer`, below), which holds the field that once.

`callpath` puts it on in a stage of its own, after the write's commit and after the receipt
([detailed design 12](../detailed-design/12-callpath.md), stage 12): a receipt leaves it whole, `echo` does not
change it, and it is not counted in the size `budget_chars` holds a reply to. It is about 130 characters and the
increment's id as a rule, and about 390 and three times the id on the one reply that asks. On `add_change_event`'s
reply it holds about 20 characters more, then about 25 and an id and a name for each open increment the change
touches, or about 75 more in all when the change touches none.

| In `increment` | What it holds |
|---|---|
| `epoch_id` | the current increment's id, where one is named ("When it is named", below) |
| `name` | its name, cut to 76 characters as `loop_status` cuts it where it lists the open increments; `name_cut`, true, is beside it only when it was cut |
| `by` | `worked_out` when the design worked it out; `session` when the session said it with `working_on` |
| `touched` | true when this write touched the current increment; false when it did not, or when it changed nothing; null on `import_graph` and on a write of more than 10,000 changes, whose changes are not read (below) |
| `also_touched` | present only when it is not empty: the other open increments this write touched, by id, in order of id. Never present when `touched` is null |
| `change_touches` | on the reply of `add_change_event` only, when the call changed something and its changes were read: every open increment the recorded change touches, the current one included, in order of id, each an object with `epoch_id` and `name`; the name is cut as `name` above is, with `name_cut`, true, beside it only when it was cut. Empty when the change touches none. Never present when `touched` is null, on a call that changed nothing, or on another tool's reply ("A recorded change", below) |
| `change_in_none` | present only beside an empty `change_touches`: one line saying the change is in no open increment, the sentence below |
| `accepted_unscheduled` | present only when this write left a requirement or an idea newly accepted and scheduled for nothing, on a design with an open increment: those records, the open increments, and one ask ("Every write: what `increment` says of an accepted record", below) |
| `ask` | present only on the one reply that asks: the sentence below |
| `nothing_left` | present only when this write left an open increment it touched with every step done, once in a session for each such increment: its `epoch_id` and `name`, how many steps are done (`steps_done`), and an `ask` whether the owner closes it, or is asked in the design when it waits for them. The increment is not closed by it. Added 2026-12-28 |
| `sooner` | present only when this write put planned work before work it stood after: what that work needs first, what of it can start now, and which increments are pushed back ("Every write: what `increment` says of work that is moved sooner", below). Added 2026-12-30 |
| `not_taken` | present only when this call sent a `working_on` that was not taken: one sentence saying why |
| `no_longer` | present only on the one reply after the increment the session said stopped being open: one sentence saying so. When the session's own call is what closed it or marked it arrived, that reply is this call's own |
| `built_with_no_requirement` | Present only when this write left a function built with no requirement behind it, on a design with an open increment: those functions, and one line saying what to do ("Every write: what `increment` says of a function built with no requirement", at the end of this section). Added 2026-12-17, with the eighth step of the increment |
| `none_because` | present only when no increment is named: one sentence saying why, either that none is current or, since 2026-12-29, that several are open and nothing says which one the session is on. `epoch_id`, `name` and `by` are then absent, and `touched` is false, or null where it reads null in any case |
| `not_read` | present only when the reading failed after the write was made: one sentence with the failure. The field then holds nothing else but `touched`, which is null; the write stands, and the count is left as it was |

**The current increment.** It is worked out after the write's commit, from the design as it then stands. That is
the design as the write left it, unless another session's write was committed in the same moment:

1. **What the session said**, when it has said one and that increment still reads `planned`: `by` is `session`.
   It is taken as said, whether it holds steps or not and whether any of them is unfinished.
2. **Otherwise the first open increment in the line that still has unfinished work**: `by` is `worked_out`.
   The line is set out below. Unfinished work is `checks`' one reading of delivery, the reading
   `close_increment` asks an answer for and `arrival_delta` calls `outstanding`: an item still scheduled for the
   increment that is not delivered and was not withdrawn.
3. **No increment**, when no open one has unfinished work: the field holds `none_because`, and nothing is counted
   or asked.

**When it is named** (2026-12-29). An increment that was only worked out is the first in a line, which says what to do
next. It does not say what this session is doing: on a design with several open increments the first is often an old
one that nobody is on, and named on every write it teaches the reader to skip the field. So `epoch_id`, `name` and `by`
are there when one of these holds, and `none_because` is there otherwise:

- the session said the increment;
- this write touched it;
- the design leaves no other to be the one: every other open increment holds no unfinished work, or a chain of
  PRECEDES leads to it from this one and none leads back. `sequence` and the order of making do not count here, since
  they are numbers given as increments are planned and say nothing of who is on which.

`what_next` goes on naming the first in the line, since what to do next is what it is asked. The count of writes outside
the increments runs as it did, and the one ask then asks which increment the session is on.

**The line** is the one the design draws with PRECEDES (the owner's word, 2026-12-16: an increment made last
week may come before one made a month ago, so the order of making does not say which comes first):

1. An open increment comes before another when a chain of PRECEDES links leads from it to the other, through any
   epochs, open or not.
2. Where PRECEDES does not order two, the one with the lower `sequence` comes first, and one with no `sequence`
   comes after those that have one.
3. Where that does not order them either, they stand in the order `loop_status` lists the open increments in:
   oldest first by the time the store recorded each one's making, one with no such time before every one that
   has one, then by id.

It has one answer for one design. The increments are placed one at a time: each time, among those not yet
placed that no other unplaced open increment comes before by rule 1, the first by rules 2 and 3 is taken. If
PRECEDES runs in a circle among what is left, what is left is placed by rules 2 and 3, and nothing is refused.
`loop_status` and `graph_report` go on listing the open increments in their own order, which is reflow2's reply:
only the working-out of the current increment uses the line.

| The design | The field |
|---|---|
| holds no DesignEpoch, or none that reads `planned` | absent |
| holds open increments, and the first in the line holds no steps, or only steps that are delivered or withdrawn | that increment is passed over: the current one is the first that has unfinished work |
| holds open increments, and none has unfinished work | present, with `none_because` and `touched` false; `also_touched` still names the open increments the write touched |
| the session said an increment that is still open | that increment, whatever it holds |
| the session said an increment that has since been closed, has arrived or is gone | the reply says so once in `no_longer`, what the session said is cleared, and the current increment is worked out |

Two things follow from the reading of delivery. Since 2026-12-28 a scheduled Verification and a scheduled Decision
can read as delivered too ("`add_change_event`: the argument `finishes`", below), where reflow2 never reads one so;
an item that is not to be done is taken off the schedule, which is refused, as before, until the increment's plan has
been put on record (`snapshot_before_change`). And an increment whose work is all delivered and that was never marked
arrived stays open and is passed over: the write that leaves it so says it once (`nothing_left`), and `loop_status`
lists it as done but not closed.

**What a write touches.** It is read from the list of changes of the write's own commit
([interface 5](05-list-of-changes.md)): every record the write created, changed or deleted, and both ends of
every link it created, changed or deleted. No handler says what it touched, so a tool served later is read the
same way. A write touches an open increment when one of those ids is:

- the increment's own record;
- an item scheduled for the increment: a SCHEDULED_FOR link runs from it to the increment;
- a file that realizes an item scheduled for it (REALIZES), or a check that verifies one (VERIFIES);
- a capability that satisfies a requirement scheduled for it (SATISFIES), or a file that realizes or a check
  that verifies such a capability;
- a change event that is drawn CHANGED to any of the above (since 2026-12-16, step 4; below).

The third and the fourth are the records that deliver a scheduled item, as `checks` reads delivery: a capability is
delivered by the file that realizes it and the check that verifies it, and a requirement by the capabilities that
satisfy it. They hold every record `loop_status` already reads as moving an open increment (its
`changes_since_it_moved` counts the recorded changes since one named anything scheduled for the increment, or
something that delivers it), and the checks beside the files; a test holds that whatever is read as moving an
increment there is read as touching it here. Two links the reading of delivery also follows are not followed here:
the part a capability is allocated to, and the requirements a requirement was split into. A write to one of those
touches the increment only when the record is itself scheduled, or when the write draws its link to a record that
is.

A record the write deleted is read by the links the list says went with it. A schedule link that was taken off
has the increment as one of its ends, so taking an item off an increment's schedule touches that increment.
"Open" is open once the write is done: a write that closes an increment or marks it arrived is read by the next
row of the table below, not by this list.

**A change event reaches what it changed** (2026-12-16, with the fourth step of the increment). A recorded
change is about the records it is drawn CHANGED to, and those links are written once. `add_change_event` called
again with the event's id and only what is being corrected, which its own description offers, commits the
event's record alone; a CHANGED link sent again as it stands is not in the list of changes, and one not sent
again is not written at all. Read by the list alone, as step 3 was first built, such a call named the event's id
and nothing the event changed: a revise of a change that is in an open increment read `touched` false and was
counted as a write outside. So the reading follows the event:

- which of the ids are change events is told from the list itself, with no read: the id of every ChangeEvent
  record the write created or changed, and the `from` end of every CHANGED link it created or changed;
- for each of them, the CHANGED links out of the event are asked once, and every record one ends at is read as
  an id the write named, whether this call drew the link or an earlier one did.

This holds for every tool that writes a change event or one of its CHANGED links, since the reading is of the
list and not of the tool. It costs one narrow ask for each such event; on the call that first records a change
the records reached are already among the ids, and on a revise each is read as any id is. A change event the
write deleted has no links left to ask for; the links deleted with it are in the list. The findings a change
answers (INVALIDATES) are not followed from the event: a finding is among the ids on the call that draws the
link to it, as either end of any link is, and on no later call.

**A recorded change: `change_touches` and `change_in_none`.** Designed on 2026-12-16, with the fourth step of
the increment "increments have teeth", and built with that step. The owner's requirement (section 9): when a
change is recorded, the reply names each open increment the change touches, and when it touches none, says so
in one line. It is two more members of `increment`, on the reply of `add_change_event` only, made from what the
stage has read for `touched` and `also_touched`: no second field, no argument, and no second reading.

- **`change_touches`** is a list, in order of id, of every open increment the change touches, the current one
  included. Each entry is an object with `epoch_id` and `name`, the name cut as the field's own `name` is, with
  `name_cut`, true, beside it only when it was cut. It is empty when the change touches none.
- **`change_in_none`** is there only when `change_touches` is empty. It is one line, word for word:
  "This change is in no open increment." It gives no advice and names no tool.
- **When they are there.** On a reply of `add_change_event` that holds `increment`, when the call changed
  something and its list of changes was read. A call that changed nothing holds neither: an event sent again
  exactly as it stands writes nothing, so nothing is said of it. Neither is there when `touched` is null. On a
  design with no open increment the field is absent, and they with it; on the one reply that holds the field
  there because `not_taken` or `no_longer` is said, `change_touches` is empty and the line is said, which is
  true of such a design.
- **What "touches" reads** is the reading above and no other. The change touches an open increment when the
  event, or a record it is drawn CHANGED to, is the increment's own record, is scheduled for it, or delivers
  something scheduled for it. So a change that names a scheduled function touches that function's increment,
  and so does one that names a file that realizes it. Since the event's CHANGED links are followed, the answer
  is of the change as it stands and not of what one call sent: a revise that sends only a `rationale` names
  every increment the change touches, and a revise that adds one more `affected` record names them all, not
  only the one the new record brings.
- **It is never a refusal, and it is never counted against clean.** The change is recorded as sent whatever it
  touches. Nothing is stored for the two members, as nothing is for the field: a design that was written with
  the stage in the call path and one written by the same calls with the stage left out are the same design,
  with the same export, and `loop_status` answers the same on both. A test holds it.
- **The line is not the ask.** The ask comes once, after three writes in a row outside every open increment,
  and gives four answers. The line comes on every recorded change that is in no open increment, and gives
  none. A change in no open increment is one write outside like any other, so the reply that holds the line
  may also be the one that holds `ask`.
- **No other tool's reply holds either member.** `snapshot_before_change` and `set_artifact_checksums` write a
  change event too, and a generic write can; the requirement names `add_change_event`'s reply. Their writes are
  read the same way for `touched`, `also_touched` and the count.

**The count, and the one ask.** For each design, the session counts the writes in a row that touched no open
increment while one increment was current. On the third, the reply holds `ask`, once.

| The call | What it does to the count |
|---|---|
| a write that changed the design and touched an open increment, the current one or another | back to none, and the ask may be put again |
| a write that changed any DesignEpoch record, whatever its status once the write is done: an increment planned, closed, reopened, marked arrived or deleted | the same: back to none. Closing the current increment is one of the four answers to the ask, and it leaves that increment no longer open, so it is read by the record written and not by what is open. An epoch a tool makes on its own account is a DesignEpoch record like any other, so it does the same, once each: the epoch `genesis` starts a design with, and the epoch earlier versions are kept at, made by the first write that keeps one (as built, 2026-12-16) |
| a write that changed the design, touched no open increment and changed no DesignEpoch record, while an increment is current | one more. When that makes three, and the ask has not been put since the count was last at none, the reply holds `ask` |
| a write that changed nothing (its commit holds no change), and a check-only call | not counted, and nothing is reset; `touched` is false |
| a refusal, and a read | not counted: neither holds the field |
| a write while no increment is current | not counted, and the count goes back to none |
| a write after which the current increment is another than at the last counted write: the session said one or cleared it, or the earlier one was closed, arrived or was finished | the count starts again from none for that increment, and then this write is counted as above |
| `import_graph`, and any write whose list of changes holds more than 10,000 entries | not counted, and the count goes back to none. The list is not read: an import's commit is `exchange`'s own and its receipt does not reach `callpath`, and 10,000 entries is the size past which `graph` hands its own consumers "everything may have changed" in place of a list (interface 5). `touched` is null |

Once the ask has been put, later writes outside every open increment hold the field without it. It is put again
only after a write has brought the count back to none and three more in a row have then touched no open
increment. The count is the session's: it is kept for the connection and for each design apart, another session
on the same design has its own, and it ends with the connection (interface 9).

**The sentences**, each the whole value of its field. In `ask`:

```text
The last three writes touched no open increment: should the work go back to '{epoch}' (arrival_delta lists what it still owes), be added to it (plan_epoch with `steps`), start another increment (plan_epoch), or should '{epoch}' be set aside (close_increment)?
The last three writes touched no open increment, and nothing says which of the {n} open ones this session is on (loop_status lists them): should the session say it (`working_on`), should this work be added to one of them (plan_epoch with `steps`), or should it start another increment (plan_epoch)?
```

The second is said where no increment is named, with `{n}` the number that are open.

`{epoch}` is the current increment's id. Each of the four answers names the served tool that does it, and a test
holds that the sentence names no tool that is not served (rule 7). An answer needs no call of its own to stop the
asking: the next write that touches an open increment, or plans or closes one, is the answer.

In `not_taken`, for an id no DesignEpoch holds, for one an accepted decision has withdrawn, and for one that is not
open (`{status}` is `arrived` for an epoch that states none, as it is read everywhere):

```text
`working_on` was not taken, and the rest of the call was carried out as sent: '{id}' names no increment of this design.
`working_on` was not taken, and the rest of the call was carried out as sent: '{id}' was withdrawn by an accepted decision, and only an open increment is worked on.
`working_on` was not taken, and the rest of the call was carried out as sent: '{id}' reads `{status}`, and only an open increment (`planned`) is worked on.
```

In `no_longer`, for an increment that is gone, for one that was withdrawn, and for one that is no longer open:

```text
'{id}', which this session said it was working on, is no longer in the design, so the current increment is worked out again.
'{id}', which this session said it was working on, was withdrawn by an accepted decision, so the current increment is worked out again.
'{id}', which this session said it was working on, reads `{status}` now, so the current increment is worked out again.
```

In `none_because`, on a design whose open increments hold no unfinished work; on one with no open increment
(said only beside `not_taken` or `no_longer`, since the field is otherwise absent there); and where several are open and
nothing says which one the session is on:

```text
No increment is current, because none of the {n} open increment(s) holds unfinished work: give one its steps (plan_epoch with `steps`), or say which one this session is on (`working_on`).
No increment is current, because this design holds no open increment: plan one with plan_epoch.
No increment is named, because {n} are open and nothing says which one this session is on: say it with `working_on`.
```

In `not_read`:

```text
The call was carried out, and the increment could not be read after it: {failure}.
```

In `change_in_none`, on `add_change_event`'s reply:

```text
This change is in no open increment.
```

**A worked example.** The design is the one the worked example of `plan_epoch` left: `epoch:first-write` is open
and holds four steps, none delivered, and the design holds no other increment. One session makes eight writes and
says nothing with `working_on`. Each entry is a call and the `increment` its reply holds; the rest of each reply
is the tool's own.

```json
[
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:an-export-is-signed", "name": "An export is signed",
                  "statement": "Every export file carries the signature of the program that wrote it."},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false}
  },
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:a-report-is-dated", "name": "A report is dated",
                  "statement": "Each report names the day it was made."},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false}
  },
  {
    "tool": "add_capability",
    "arguments": {"id": "cap:exports-are-signed", "name": "Exports are signed",
                  "description": "Signs an export file as it is written.",
                  "satisfies": "req:an-export-is-signed"},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false,
                  "ask": "The last three writes touched no open increment: should the work go back to 'epoch:first-write' (arrival_delta lists what it still owes), be added to it (plan_epoch with `steps`), start another increment (plan_epoch), or should 'epoch:first-write' be set aside (close_increment)?"}
  },
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:a-name-is-unique", "name": "A name is unique",
                  "statement": "No two records of one type share a name."},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false}
  },
  {
    "tool": "plan_epoch",
    "arguments": {"id": "epoch:first-write", "steps": [{"item_id": "req:an-export-is-signed"}]},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": true}
  },
  {
    "tool": "add_change_event",
    "arguments": {"id": "chg:a-record-is-written-in-one-commit", "name": "A record is written in one commit",
                  "change_type": "new_feature", "detected_at": "2026-12-16",
                  "affected": [{"node_id": "cap:record-is-written"}]},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": true,
                  "change_touches": [{"epoch_id": "epoch:first-write", "name": "A first write and read"}]}
  },
  {
    "tool": "add_change_event",
    "arguments": {"id": "chg:the-date-of-a-report-is-reworded", "name": "The date of a report is reworded",
                  "change_type": "documentation", "detected_at": "2026-12-16",
                  "affected": [{"node_id": "req:a-report-is-dated"}]},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false, "change_touches": [],
                  "change_in_none": "This change is in no open increment."}
  },
  {
    "tool": "add_change_event",
    "arguments": {"id": "chg:a-record-is-written-in-one-commit",
                  "rationale": "A record written in two commits could be read half made."},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": true,
                  "change_touches": [{"epoch_id": "epoch:first-write", "name": "A first write and read"}]}
  }
]
```

The first three writes touch nothing scheduled for the increment, and the third is asked. The fourth is outside
it too and is not asked again. The fifth takes the second answer: it schedules the new requirement for the
increment, so it draws a link that ends at the increment's own record, and the count is back to none. Three more
writes in a row outside every open increment would be asked once more.

The last three record changes. The sixth names a capability that is a step of the increment, so the change
touches the increment and the reply names it. The seventh names a requirement that is scheduled nowhere: the
change is in no open increment, the reply says so in its one line, and the write is counted as one outside. The
eighth sends the sixth's change again with only its `rationale`. That call writes the event's record and no
link, and the reply still names the increment, read from the CHANGED link the sixth call drew; the count is
back to none.

A second session on the same design, after those eight writes. Its first call plans a second increment with no
steps; its second says the session is working on that one; its third names an increment the design does not
hold; its fourth clears what the session said and gives the second
increment a step, so two now hold unfinished work and none is named.

```json
[
  {
    "tool": "plan_epoch",
    "arguments": {"id": "epoch:second", "name": "Search", "epoch_type": "milestone", "sequence": 40},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false, "also_touched": ["epoch:second"]}
  },
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:an-answer-comes-within-a-second", "name": "An answer comes within a second",
                  "statement": "A read is answered within one second on the largest design.",
                  "working_on": "epoch:second"},
    "increment": {"epoch_id": "epoch:second", "name": "Search", "by": "session", "touched": false}
  },
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:a-failed-write-leaves-nothing", "name": "A failed write leaves nothing",
                  "statement": "A write that fails halfway changes no record.",
                  "working_on": "epoch:nowhere"},
    "increment": {"epoch_id": "epoch:second", "name": "Search", "by": "session", "touched": false,
                  "not_taken": "`working_on` was not taken, and the rest of the call was carried out as sent: 'epoch:nowhere' names no increment of this design."}
  },
  {
    "tool": "plan_epoch",
    "arguments": {"id": "epoch:second", "steps": [{"item_id": "req:an-answer-comes-within-a-second"}],
                  "working_on": ""},
    "increment": {"touched": false, "also_touched": ["epoch:second"],
                  "none_because": "No increment is named, because 2 are open and nothing says which one this session is on: say it with `working_on`."}
  }
]
```

`epoch:second` holds no steps when it is planned, so the increment worked out stays `epoch:first-write`. It
would stay so with steps too: no PRECEDES link orders the two, and `epoch:first-write` has the lower `sequence`,
30 against 40, so it is first in the line while it has unfinished work. The write is said to have touched the
other open increment. The
session's word then holds through the third write, whose wrong id changes nothing. Once it is cleared, the
current increment is worked out again. No reply here asks: the first and the fourth write touch an open
increment, and the current increment changes at the second and at the fourth, so no count reaches three.

### `propagate_from`: the reply field `increments_reached`

Designed and built on 2026-12-16, with the fifth step of the increment "increments have teeth". The owner's
requirement (section 9): the blast radius of a change names the open increments it reaches. It is one object
on the reply of `propagate_from`, a tool that reads. No argument is added, nothing is stored, nothing reads
git, and the stage that puts `increment` on a write's reply has no part in it.

How the field is worked out was designed again on 2026-12-16 and built again on 2026-12-17: it is read from
the increments' side, with no bound on the size of a walk. This part says the field as it is built. As the
step first built it, the reply of a walk with more than 10,000 records at its last depth held a fourth member,
`links_not_read`, which was removed (choices 32 and 33).

**What the walk hands back**, read from the code on 2026-12-16 before the field was designed, since the field
is made from it:

- **A seed is any record.** A seed no record holds is not refused: reflow2 names it in `unknown_seeds` and
  walks from the others, and so does flo2-core. The tool's three refusals are of its arguments (neither seeds
  nor `arriving_from`; both; `offset` without `full`), and a refused call is answered with reflow2's words
  and nothing of a walk.
- **The walk holds every record it reached**, each once, by its shortest path, with its distance, to
  `max_depth` links (5 unless asked). The seeds are not among the records reached. The walk is breadth first,
  so the distance a record is listed with is its nearest.
- **Past that depth the walk only counts.** A record one link past a record at the depth the walk was held to
  is counted in `truncated_beyond_depth`, whatever link leads to it, and nothing else about it leaves the walk.
- **The reply shows less than the walk holds.** Unless `full` is asked it is a summary: the counts by
  distance, the records one link out and the risk crossings. With `full` it lists the records from `offset`
  on. Either is then held to `budget_chars` by withholding whole rows. The count of the radius stays whole;
  its rows do not.
- **There are three ways in.** Seeds. One recorded change's id alone, which is walked from the records the
  change is drawn CHANGED to, so the change event itself is not a seed. And `arriving_from`, which is walked
  from where this design's pins say the change enters, or answered `arrived: false` with no walk when they
  name no way in.
- **The walk crosses the links an increment is read by.** A change travels along SCHEDULED_FOR, REALIZES,
  VERIFIES and SATISFIES, each in both directions. So from a record scheduled for an increment the walk
  reaches the increment's own record at the next link, and every other item scheduled for it one link
  further. None of the walk's three pruning rules stops it at one of those four links: they are about the
  links of a line of reasoning, DECOMPOSES and GOVERNED_BY. It does not cross CHANGED: among several seeds a
  change event is walked as a record, and the walk does not go on from it to what it changed.

**The radius** is every seed that a record holds and every record the walk reached. **It reaches an open
increment** when one of those records touches the increment, by the reading of "What a write touches" above
and no other: the record is the increment's own; or it is scheduled for the increment; or it realizes or
verifies an item scheduled for it; or it satisfies a requirement scheduled for it, or realizes or verifies a
capability that does. An open increment is a DesignEpoch whose `status` reads `planned`, as everywhere in this
section. A SCHEDULED_FOR link that ends at a Release, or at an epoch that arrived or was closed, names nothing.

**It is read from the increments' side** (designed 2026-12-16, built 2026-12-17). An open increment whose own
record is in the radius, as a seed or as a record the walk reached, is named with no read. For each other open
increment the ids that touch it are read from the increment: what is scheduled for it, what satisfies a
scheduled requirement, and what realizes or verifies either. The increment is named when one of those ids is a
record of the radius. Nothing is asked of the radius's own records. So how many records the walk reached, how
deep it went and where it stopped change neither the field nor what it costs.

**The ids that touch an open increment are kept** (since later on 2026-12-17). The first call that asks about an
increment reads its plan whole, and the ids are kept from then on and changed in place by every write, inside
the write's commit, until the increment closes. A later call reads none of the plan. The field is the same,
member for member, as when every call read the plans: a test holds every reply of a design that was asked after
each of a sequence of writes equal to the reply of a design given the same writes and never asked before.

That is the one reading and no second. What touches an increment is written once, as a table of four chains of
links, and both readings are driven from it: a write's from the record toward the increment, and this one from
the increment back ([detailed design 7](../detailed-design/07-checks.md), "The current increment, and what a
write touched"). A test holds the two equal, id for id, on generated designs that hold links with an end no
record holds, and over whole walks at each depth from 0 to 5. The field therefore rests on nothing about the
walk, and on nothing about the store but the links it reads.

| In `increments_reached` | What it holds |
|---|---|
| `count` | how many open increments the radius reaches |
| `items` | each of them, in order of id: an object with `epoch_id` and `name`, the name cut to 76 characters as the field `increment` cuts it, with `name_cut`, true, beside it only when it was cut. Empty when the radius reaches none |
| `records_in_radius` | how many records the radius holds: each seed that a record holds and every record the walk reached, each once. It is the whole radius the field was made from, whatever the reply shows of it |

**When it is there.** On every reply of `propagate_from` that holds a walk, on a design that holds an open
increment: a walk from seeds, from a recorded change, or carried on from another design when a way in was
found.

- **On a design with no open increment it is absent**, and the reply is reflow2's byte for byte: epochs that
  arrived or were closed are not increments a change can still reach into.
- **When the radius reaches none it is present, with `count` 0 and an empty `items`, and says nothing more.**
  An empty list says the radius was read and no open increment is in it, as the reply's own
  `interfaces_reached` and `unknown_seeds` are given empty. Absent and empty are therefore two answers: no
  open increment in the design, and none reached.
- **No refusal holds it**, and a reply that holds no walk does not: `arrived: false`, which says no way in
  was found and nothing was walked.
- **It is never a refusal and never a finding.** The walk is answered as asked whatever it reaches, nothing
  is counted against clean, and `loop_status` says nothing of it.

**It is made from the whole walk, whatever the reply shows.** The summary, the whole radius asked with
`full`, a page of it from an `offset`, and any of them held to a small `budget_chars` all hold the same
field for the same seeds and depth. The handler has the whole radius in hand before the reply is cut, and the
field is made from that. It is put on after the reply has been held to its size, and it is not counted in the
size `budget_chars` holds the reply to, so the rest of the reply, rows withheld and all, is what it is
without the field: on a design with open increments too, the reply with this one field taken off is
reflow2's. It is about 65 characters, and about 25 and an id and a name for each increment it names.

**Through a hub** the radius of each other design the change is carried into, under `across_designs`, holds the same
field on the same terms (2026-12-22, build 8, step 4): made from the whole of that design's walk, its open
increments named by ids that carry that design's mark, outside the size the reply is held to, and absent for a
design that holds no open increment. Without it a radius would read there as reaching none.

**The current increment is not marked.** The field says what the change reaches, and every increment in it is named
the same way. Which increment is current is said on a write's reply (above) and, since the increment's sixth step,
on `what_next`'s (below).

**A change event in the radius is read as any record is.** The reading of a write follows a change event to
the records it is drawn CHANGED to. Here it does not: the walk does not cross CHANGED, so what an event
changed is not in the radius, and naming an increment for it would name one the walk did not reach. A
recorded change asked alone loses nothing by this, since its walk starts from the very records it CHANGED:
the increments those records touch are named, as `change_touches` named them when the change was recorded,
together with those the spread reaches beyond them.

**What it costs.** One ask of the index for the open increments, on every call; on a design with none that is
the whole cost. An increment whose own record is in the radius is found with no read, and when every open
increment is found that way nothing more is asked. For each other open increment its plan is read from its
side the first time the increment is asked about: one ask for what is scheduled for it, three for each
scheduled item and two for each record that satisfies one. After that first time nothing of the plan is read,
by any call, while the increment stays open. So a call's cost does not grow with the radius, the depth or the
design, and after the first call not with the plans either. No walk is too large to be read, and no reply says
that links were not read.

Five open increments of 40 items each are 605 to about 1,005 asks the first time, each for the links of one
type into one record. What that is in time was measured on 2026-12-17, on the test machine with a release
build, on a made-up design of the everyday size given open increments of real size. The first ask about a plan
of 40 items took 0.002 to 0.004 s, and about one of 2,000 scheduled items 0.08 to 0.10 s, once, on a design
just opened. With the plans kept, a call that does not reach the plan of 2,000 took the same time, within
0.0004 s, as on the same design with that increment closed; before the ids were kept it took 0.083 to 0.085 s
longer at every call. A first call spends half a second on plans when the open increments hold 11,000 to
12,000 scheduled items between them. A write pays for what it schedules: 200 items scheduled in one call for
an increment whose ids are kept took 0.002 to 0.021 s longer than the same call with nothing kept
([detailed design 7](../detailed-design/07-checks.md), "The open increments a change's radius reaches",
"What it costs in time, with the ids kept", which has every figure).

A failure of the reading fails the call, as a failed read of the walk does: both read the same view, and a
radius answered without the increments it was asked to name would read as reaching none.

| The call | The field |
|---|---|
| any call, on a design that holds no DesignEpoch, or none that reads `planned` | absent |
| a call that is refused | none: the refusal is reflow2's, word for word |
| `arriving_from` a design this one's pins give no way in from | absent: the reply says `arrived: false`, and nothing was walked |
| a seed that is scheduled for an open increment | names that increment. Its own record is one link out, so it is in the radius too unless `max_depth` is 0 |
| a seed that is an open increment's own record | names it |
| a seed that delivers a scheduled item: a file that realizes it, a check that verifies it, a capability that satisfies a scheduled requirement | names the increment, at any depth |
| a radius whose records touch two open increments | names both, in order of id |
| a radius that touches none | present, `count` 0, `items` empty |
| a seed no record holds | it is no record of the radius and is not read; reflow2's `unknown_seeds` names it, as before. Asked alone, `records_in_radius` is 0 and `count` is 0 |
| one recorded change's id alone | read from the records the change is drawn CHANGED to, which are the walk's seeds. A change drawn to nothing has an empty radius |
| a change event among several seeds, or reached by the walk | read as any record: its CHANGED links are not followed |
| a record of the radius scheduled for an epoch that arrived or was closed, or for a Release | names nothing |
| the summary, `full`, a page from an `offset`, a reply held to a small `budget_chars` | the same field in each, made from the whole walk and outside the size |
| a record at the depth the walk was held to, scheduled for an increment whose own record is past it | names the increment |
| a file at that depth that realizes a scheduled capability the walk did not reach | names the increment |
| a walk that ends before the depth it was given | the same field as at any greater depth |
| a walk of any size, with any number of records at the depth it was held to | every open increment a record of it touches, as for a small one; the field holds its three members and no more |

**A worked example.** The design is the one the worked example of `plan_epoch` left: `epoch:first-write` is
open and holds four steps. Five writes are made first:

```json
[
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:an-answer-comes-within-a-second", "name": "An answer comes within a second",
                  "statement": "A read is answered within one second on the largest design."}
  },
  {
    "tool": "plan_epoch",
    "arguments": {"id": "epoch:second", "name": "Search", "epoch_type": "milestone", "sequence": 40,
                  "steps": [{"item_id": "req:an-answer-comes-within-a-second"}]}
  },
  {
    "tool": "add_capability",
    "arguments": {"id": "cap:a-write-is-one-commit", "name": "A write is one commit",
                  "description": "Writes a record and its links in one commit.",
                  "satisfies": "req:nothing-is-lost"}
  },
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:a-report-is-dated", "name": "A report is dated",
                  "statement": "Each report names the day it was made."}
  },
  {
    "tool": "add_change_event",
    "arguments": {"id": "chg:a-record-is-written-in-one-commit", "name": "A record is written in one commit",
                  "change_type": "new_feature", "detected_at": "2026-12-16",
                  "affected": [{"node_id": "cap:record-is-written"}]}
  }
]
```

The design then holds two open increments. `epoch:first-write` schedules the three capabilities and
`req:nothing-is-lost`, and `cap:a-write-is-one-commit` satisfies that requirement. `epoch:second` schedules
`req:an-answer-comes-within-a-second` and nothing else. `req:a-report-is-dated` is linked to nothing. The
recorded change is drawn CHANGED to `cap:record-is-written`. Seven calls of `propagate_from` follow; each
entry is a call's arguments and the `increments_reached` its reply holds, and the rest of each reply is
reflow2's.

```json
[
  {
    "arguments": {"seed_ids": ["cap:record-is-read"]},
    "increments_reached": {"count": 1,
                           "items": [{"epoch_id": "epoch:first-write", "name": "A first write and read"}],
                           "records_in_radius": 6}
  },
  {
    "arguments": {"seed_ids": ["cap:store-opens", "req:an-answer-comes-within-a-second"]},
    "increments_reached": {"count": 2,
                           "items": [{"epoch_id": "epoch:first-write", "name": "A first write and read"},
                                     {"epoch_id": "epoch:second", "name": "Search"}],
                           "records_in_radius": 8}
  },
  {
    "arguments": {"seed_ids": ["req:a-report-is-dated"]},
    "increments_reached": {"count": 0, "items": [], "records_in_radius": 1}
  },
  {
    "arguments": {"seed_ids": ["cap:a-write-is-one-commit"], "max_depth": 1},
    "increments_reached": {"count": 1,
                           "items": [{"epoch_id": "epoch:first-write", "name": "A first write and read"}],
                           "records_in_radius": 2}
  },
  {
    "arguments": {"seed_ids": ["chg:a-record-is-written-in-one-commit"]},
    "increments_reached": {"count": 1,
                           "items": [{"epoch_id": "epoch:first-write", "name": "A first write and read"}],
                           "records_in_radius": 6}
  },
  {
    "arguments": {"seed_ids": ["cap:nowhere"]},
    "increments_reached": {"count": 0, "items": [], "records_in_radius": 0}
  },
  {
    "arguments": {"seed_ids": ["cap:record-is-read"], "full": true, "budget_chars": 1000},
    "increments_reached": {"count": 1,
                           "items": [{"epoch_id": "epoch:first-write", "name": "A first write and read"}],
                           "records_in_radius": 6}
  }
]
```

The first seed is a step of `epoch:first-write`. The walk reaches five records: the capability it needs and
the increment's own record at one link, the other two steps at two, and at three the capability that
satisfies one of them. With the seed that is six. The increment's own record is among them, so it is named
with no read. `epoch:second`'s is not, so what is scheduled for it is read from its side, and none of that is
among the six.

The second call gives two seeds, one in each increment. Each increment's own record is one link from its
seed, so both are named, in order of id, with no link read for the field: every open increment is found by
its own record.

The third seed is linked to nothing. The radius is the seed alone, and the field is there with an empty
list: the design holds open increments and this change reaches none of them.

The fourth walk is held to one link. It reaches `req:nothing-is-lost`, which the seed satisfies, and stops
there: `epoch:first-write` is one link further, as is the capability the requirement needs, and the reply's
own `truncated_beyond_depth` counts the two. The increment is named all the same: read from its side, the
requirement is scheduled for it, and the requirement is in the radius.

The fifth call gives a recorded change alone. reflow2 walks it from `cap:record-is-written`, the record it
CHANGED, and says so in `seeded_by_change`; the six records are that seed and the five the walk reaches from
it, and the change event is not one of them.

The sixth seed is held by no record. The reply is reflow2's, with the seed in `unknown_seeds`; nothing is in
the radius, and the field says so.

The seventh is the first call again, asked whole and held to 1,000 characters. Rows of `impacted` are
withheld and the reply's `budget` says how many; the field is the first call's, made from all six records
and counted in no size.

On the design as `plan_epoch`'s example found it, before any increment was planned (three capabilities and a
requirement, and no epoch), the first call is answered as reflow2 answers it, and the reply holds no
`increments_reached`.

### `propagate_from`: the reply field `works_within`

Designed and built on 2026-12-30, on the owner's accepted requirement that before work on a function the agent is handed its part
and that part's interfaces. `propagate_from` is the call an agent makes before a change, so the field stands on its reply and no
tool is added.

**When it is there.** When the change starts from a function; from a part; or from a thing that carries out either, by what it
REALIZES: a drawing, a CAD part, a wiring plan, a chapter or a file of code. A recorded change alone starts from what it CHANGED.
Otherwise it is absent and the reply is as it was. It is made of what the change starts from and never of what the walk reaches.
A change that arrives from another design (`arriving_from`), and the walks under `across_designs`, hold none: nothing is built
there by this call.

| In `works_within` | What it holds |
|---|---|
| `function_count`, `functions` | how many functions the change starts from that are given to a part, and the first five by id, each with `node_id`, `name` and `given_to`, the ids of its parts. Absent when there is none |
| `no_part_count`, `given_to_no_part` | the same of those given to no part. Absent when there is none, and in a design that has no parts yet |
| `part_count`, `parts` | how many parts there are, and the first five by id: each with `node_id`, `name`, `may_use` (the parts it is said to depend on), `provides` and `uses` (its interfaces) |
| each interface | `node_id`, `name`, and `stored`: its description, its spec and the fields of its contract, leaving out what reads `unspecified`. One the part uses names the parts that provide it in `provided_by` |
| `how` | what to do with it, below |

In `how`, word for word, each sentence only where it applies:

```text
Keep the work inside `parts`, and reach another part only through the interfaces listed. When the work needs a part that neither is in `may_use` nor provides an interface listed, or an interface that is not here or does not fit, stop and ask the person: the design changes first, then what is built. Read an interface marked `spec_left_out` with `get_node` before building to it.
```

```text
The functions in `given_to_no_part` belong to no part yet: ask the person which part each is given to, and write it with `draw_edges` and `allocate`, before the work starts.
```

```text
The interfaces marked `nothing_said` hold no word of what crosses them: ask, and write it with `add_interface`, before building to them.
```

- **It judges nothing.** The walk is answered as asked, nothing is refused, and nothing is counted against `clean`. Stopping a
  build at a boundary stays an idea of its own.
- **What an accepted decision has withdrawn is left out**, a part, a function or an interface alike.
- **Its size.** It is put on after the reply was held to its size and is outside it, as `increments_reached` is, and takes at most a
  quarter of `budget_chars`. Over that, what is stored of the interfaces is left out, the last first, and each such row says
  `spec_left_out`; every interface shown keeps its id and name.

**What it costs.** The links of what the change starts from, of each function's parts and of each part's interfaces are read, and
nothing is read through: it does not grow with the design.

**How it is held.** A row of `fields` in `crates/tools/tests/shared/added.json` and the tool's row in the table "The additions".
What it holds by `crates/checks/tests/what_a_change_works_within.rs`, on a greenhouse of drawings and castings; its shape, its
sentences and its size by `crates/tools/tests/alone/replies_from_checks.rs`.

### `what_next`: the reply field `current_increment`

Built on 2026-12-16, with the sixth step of the increment "increments have teeth", on the owner's requirement
(section 9): `what_next` ranks first what is scheduled for the increment being worked on, so asking what is next
answers inside the plan. It is one object on the reply of `what_next`, a tool that reads. No argument is added,
nothing is stored, nothing reads git, and the ranking reflow2 gives is unchanged.

**What reflow2's reply holds**, since the field is put beside it:

- **The reply is reflow2's nine fields**: `marked`, `ranked`, `unexplored`, `open_total`, `not_shown`,
  `unranked_pool`, `rotation`, `note` and `shaping`. They are about open decisions, in four bands, and none names an
  increment. What is scheduled shows in one place: two more points in the score of a decision that governs a
  scheduled record.
- **Its one argument is `limit`**, 4 unless asked: how many of `ranked` and how many of `shaping` are given.
  `marked` is given whole and `unexplored` is one decision. `not_shown` counts the open decisions the answer leaves
  out. The tool takes no `budget_chars` and its reply is not held to a size, as reflow2's is not.
- **It refuses nothing of its own.** A call that passes the argument check is answered, or fails on a read that
  failed.
- **The reply is one JSON object, and the program writes an object's members in the order of their names.** A reply
  is kept as a map ordered by name from the handler on, so the order the code declares reflow2's fields in does not
  reach a client: `marked` is written first and `unranked_pool` last. The replies captured from reflow2 are in the
  same order.

**Which increment.** The current increment, by the one reading of it: the reading a write's `increment` is made from
("The current increment", above), and no second one.

1. **What the session said** with `working_on` on an earlier write, while that increment still reads `planned`: `by`
   is `session`. It is taken as said, whatever it holds.
2. **Otherwise the first open increment in the owner's line that has unfinished work**: `by` is `worked_out`. The
   line is PRECEDES, then `sequence`, then the order of making.
3. **No increment**, when no open one has unfinished work: the field holds `none_because`, and nothing else but
   `no_longer` when that is said (below).

**What the session said reaches this read.** `what_next` takes no `working_on`: a session names its increment on a
write, as before, and what it names holds for the session. So that a session which named one is answered inside the
same increment by its writes and by `what_next`, the call path hands every handler, with the caller's other facts,
the increment the session holds for this design, when it holds one ([interface 7](07-a-tool.md), section 3;
[interface 9](09-a-session.md), section 2). It is handed as it stands when the call arrives, and the read changes
none of it:

- an increment the session said that has since been closed, has arrived or is gone is not current. The read works
  the increment out, says `by: worked_out`, and says what became of the one that was said, in `no_longer`: the
  sentence a write's `increment` says there, made by the same function. A read lets go of nothing, so it is said on
  every read until the session's next write, whose reply says it once more and lets it go;
- no count is moved and nothing is asked on a read;
- a session of one call, such as a call made from the shell with `--call`, has said nothing, and is answered with
  the increment the design works out.

**What is scheduled for it and not yet delivered.** Every item scheduled for the current increment now is read by
`checks`' one reading of delivery, the reading `close_increment` asks an answer for and `arrival_delta` calls
`outstanding`. An item is a record a SCHEDULED_FOR link runs from to the increment; a link from an id no record
holds is passed over, as everywhere. The five types a schedule link may leave from read so:

| The item | It reads delivered when | Otherwise |
|---|---|---|
| a Requirement | a capability satisfies it that a passing check verifies and that is built; or it was split into requirements and each of those reads delivered | unfinished |
| a Capability | a passing check verifies it, or a part it is allocated to; and it is built: a file realizes it or such a part, or its `delivery` reads `model` | unfinished |
| a Question | its `status` reads `answered` | withdrawn, when its `status` reads `withdrawn`: it is owed nothing and is counted apart. Unfinished otherwise |
| any of these an accepted decision has withdrawn (2026-12-23) | never | withdrawn, whatever was built for it: it is owed nothing and is counted apart |
| a Requirement whose `status` reads `dropped`, and that no decision has withdrawn (2026-12-23) | never | dropped, whatever was built for it: it is owed nothing and is counted apart |
| a Verification, a Decision | never: the reading of delivery reads neither as delivered, whatever its `status` | unfinished for as long as it is scheduled for the increment |

Nothing here works delivery out a second time, and one reading of the increment serves both questions: the reading
that finds the current increment has unfinished work is the reading the list is made from
([detailed design 7](../detailed-design/07-checks.md), "What is next in the current increment").

| In `current_increment` | What it holds |
|---|---|
| `epoch_id` | the current increment's id |
| `name` | its name, cut to 76 characters as `increment` cuts it; `name_cut`, true, is beside it only when it was cut |
| `by` | `worked_out` when the design worked it out; `session` when the session said it with `working_on` on an earlier write |
| `scheduled` | how many items are scheduled for the increment now |
| `delivered` | how many of them read delivered |
| `withdrawn` | how many of them were withdrawn: a question by its status, and any item by an accepted decision |
| `dropped` | how many of them are requirements marked `dropped`, and not withdrawn; absent when none is (2026-12-23) |
| `shown` | how many items `items` holds |
| `not_shown` | how many unfinished items `items` does not hold. `scheduled` is always `delivered`, `withdrawn`, `dropped`, `shown` and `not_shown` added up |
| `items` | the unfinished items, the first `limit` of them in the order below: each an object with `item_id`, `item_type` and `name`. The name is the record's `name`; a Question holds none, and its `question` is given in its place. A record that holds neither, or holds it blank, is listed with no `name` member: an item is never given an empty name. Either is cut to 76 characters as an increment's name is, with `name_cut`, true, beside it only when it was cut. Empty when nothing is unfinished, and when `limit` is 0 |
| `needs_in_a_circle` | present only when the needs among the unfinished items run in a circle: the sentence below |
| `no_longer` | present only when the session holds an increment that is no longer open: one sentence saying what it reads now, the sentence a write's `increment` says in its `no_longer` ("The current increment", above). It is beside the increment worked out, or beside `none_because` |
| `none_because` | present only when no increment is current: the sentence a write's `increment` says there. The field then holds nothing else but `no_longer`, when that is said |

An item's members are named as a step of `plan_epoch` is (`item_id`, `item_type`), so scheduling keeps one
vocabulary. What an item is called is read from the two properties the schema names the five schedulable types by:
`name`, which a Requirement, a Capability, a Verification and a Decision must hold, and `question`, which a Question
must hold in its place. An ordinary write of a record without it is refused by the schema, so an item with no `name`
member is a record an import brought and kept with that fault, or one that holds it blank, which the schema does not
refuse. It is listed by its id and its type.

**The order the needs give.** A need is the link `plan_epoch` draws for a step's `needs`: a DEPENDS_ON link from an
item to the item it needs first, whichever tool drew it. For the order it counts when both its ends are unfinished
items of the current increment. A need of an item that is delivered or withdrawn is met, and orders nothing. A
DEPENDS_ON link to a record that is not scheduled for the increment orders nothing today: the order is made from the
needs among the increment's own unfinished items, and what such a record needs in turn is not read.

The unfinished items are placed one at a time: each time, among those not yet placed whose every need is placed, the
one whose id comes first. So, a circle apart (below), no item is listed before an item it needs, the first item
listed needs nothing that is unfinished, and the same design always gives the same list. With no need among them the
items are in order of id. It is the rule the line of increments is placed by, said of items.

A circle of needs is not refused. Once no item is free, what is left is the circle and what waits on it: those are
listed in order of id, after the items the needs do order, and `needs_in_a_circle` says so. `plan_epoch` refuses a
circle its own call would close, so this is met only when the links were drawn another way. The sentence, the whole
value of its field, with every hop of one circle named from its least id:

```text
The needs among the unfinished items of '{epoch}' run in a circle ('{a}' needs '{b}', '{b}' needs '{a}'), so they give no order for those items or for what waits on them: they are listed in order of id, after the items the needs do order. Take one of those DEPENDS_ON links off with delete_edge.
```

The order `plan_epoch` was given the steps in is not kept in the design: a schedule link holds its modality and
nothing of its place. So it cannot break a tie, and the id does.

**How it is bounded.**

- **The list follows `limit`**, the tool's one argument about size: `items` holds the first `limit` unfinished
  items, 4 unless asked, as `ranked` and `shaping` hold `limit` of theirs. With `limit` 0 it holds none.
- **The counts are whole whatever `limit` is**, so a cut list is never read as the whole: `not_shown` says how many
  unfinished items are left out, as the reply's own `not_shown` does for the open decisions. `arrival_delta` asked
  of the increment lists every one.
- **`budget_chars` has no part in it.** The tool takes none, so there is no size for the field to be inside or
  outside of. The field is about 120 characters and the increment's id and name, and about 50 and an id and a name
  for each item shown.
- **What is read does not follow `limit`.** The counts need every scheduled item read, so the reading grows with
  what is scheduled for the open increments up to and including the current one in the line, as the reading after
  every write does, and never with the size of the design. Only the names are read for the shown items alone.

**Where it is put.** At the top level of the reply, beside reflow2's nine fields, which are not touched: no band, no
count and not a word of `note` changes, and the reply with this one field taken off is reflow2's. Its name is chosen
to come before theirs in the order of names, so it is the first member of the reply as the program writes it, before
`marked` and `ranked`. That is what "before its ranked decisions" can honestly mean: the order of an object's
members says nothing in JSON, a client may show them in any order, and nothing depends on the place. A test holds
that the field is first in the text of the reply.

**When it is there.** On every reply of `what_next`, on a design that holds an open increment: a DesignEpoch whose
`status` reads `planned`. On a design that holds none it is absent, with the one exception a write's `increment` has
there too: a session that holds an increment which is no longer open is told so, in `no_longer` beside
`none_because`.

| The design, and the session | The field |
|---|---|
| the design holds no DesignEpoch, or none that reads `planned`, and the session holds no increment | absent: the reply is reflow2's byte for byte |
| the design holds no open increment, and the session holds one it said that has since been closed, has arrived or is gone | present, with `no_longer` and `none_because`, which says that the design holds no open increment, and nothing else. The rest of the reply is reflow2's byte for byte. It is said on every read until the session's next write |
| the session said nothing, and an open increment has unfinished work | the first such increment in the line, `by: worked_out`, with its counts and its items |
| the session said an increment that is still open | that increment, `by: session`, whatever it holds. With nothing scheduled for it `scheduled` is 0; with every item delivered `items` is empty and `delivered` says why |
| the session said an increment that has since been closed, has arrived or is gone, and another is open | the increment worked out, `by: worked_out`, or `none_because` when none has unfinished work; and `no_longer` says what became of the one that was said, on every read until the session's next write |
| open increments are there and none has unfinished work, and the session holds no increment | present, with `none_because` alone |
| `limit` is 0 | present, the counts whole, `items` empty and `shown` 0 |
| the current increment's unfinished items are more than `limit` | the first `limit` in the order of needs; `not_shown` counts the rest |
| the needs among the unfinished items run in a circle | every unfinished item is still listed or counted, and `needs_in_a_circle` says which circle |
| a call the argument check refuses (a `limit` that is not a whole number) | none: the refusal is reflow2's, word for word |

**Present, and saying so, when no increment is current.** Absent says one thing: the design holds no open increment,
and there is nothing to say of what the session said; the reply is then reflow2's. A design whose open increments
hold nothing unfinished is another case, and it is what a caller asking what is next most needs to be told: the plan
owes nothing more. So the field is there with the one sentence, as a write's `increment` is on such a design, and
the sentence is the same one, made by the same function, with `{n}` the number of open increments:

```text
No increment is current, because none of the {n} open increment(s) holds unfinished work: give one its steps (plan_epoch with `steps`), or say which one this session is on (`working_on`).
```

On a design with no open increment the field is there only to tell a session that the increment it said is no longer
open: `no_longer`, and beside it `none_because` in the words a write says on such a design, "No increment is
current, because this design holds no open increment: plan one with plan_epoch." A session that said nothing, or
whose increment was let go by a write, is answered there with reflow2's reply and no field.

**It is never a refusal and never a finding.** Nothing is counted against clean, `loop_status` says nothing of it,
and no write is asked for. A failure of the reading fails the call, as a failed read of the bands does: a read has
made nothing, and an answer to "what is next" without the increment would read as a design that holds none.

**The skill's part.** The requirement names `what_next` and where-am-i. where-am-i is a skill text: its sentences
that tell a reader how to read `what_next` back are changed so that it leads with this field, then the decision
bands as before, tells the reader to pass `no_longer` on, and says what to say when the field holds `none_because`
or is absent. The four changes are written, before and after, in [the skill text changes](../skill-text-changes.md)
(section 5, where-am-i; rule 5 of its section 3). `skills` holds the texts since step 2 of build 6, and they are
served from step 3, so the sentences are served with the texts.

**A worked example.** The design is the one the worked example of `plan_epoch` left: `epoch:first-write` is open and
holds four steps, named "The store opens", "A record is written", "A record is read" and "Nothing is lost", none of
them delivered. One session makes eight calls. Each entry is a call; for a call of `what_next` it also gives the
`current_increment` its reply holds, and the rest of each reply is reflow2's.

```json
[
  {
    "tool": "what_next",
    "arguments": {},
    "current_increment": {
      "epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
      "scheduled": 4, "delivered": 0, "withdrawn": 0, "shown": 4, "not_shown": 0,
      "items": [
        {"item_id": "cap:store-opens", "item_type": "Capability", "name": "The store opens"},
        {"item_id": "cap:record-is-written", "item_type": "Capability", "name": "A record is written"},
        {"item_id": "cap:record-is-read", "item_type": "Capability", "name": "A record is read"},
        {"item_id": "req:nothing-is-lost", "item_type": "Requirement", "name": "Nothing is lost"}
      ]
    }
  },
  {
    "tool": "what_next",
    "arguments": {"limit": 2},
    "current_increment": {
      "epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
      "scheduled": 4, "delivered": 0, "withdrawn": 0, "shown": 2, "not_shown": 2,
      "items": [
        {"item_id": "cap:store-opens", "item_type": "Capability", "name": "The store opens"},
        {"item_id": "cap:record-is-written", "item_type": "Capability", "name": "A record is written"}
      ]
    }
  },
  {
    "tool": "link_artifact",
    "arguments": {"artifact_id": "art:the-store", "target_id": "cap:store-opens", "name": "The store",
                  "location": "src/store.rs"}
  },
  {
    "tool": "add_verification",
    "arguments": {"id": "ver:the-store-opens", "name": "The store opens and closes", "status": "passing",
                  "verifies": [{"target_id": "cap:store-opens", "target_type": "Capability"}]}
  },
  {
    "tool": "what_next",
    "arguments": {},
    "current_increment": {
      "epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
      "scheduled": 4, "delivered": 1, "withdrawn": 0, "shown": 3, "not_shown": 0,
      "items": [
        {"item_id": "cap:record-is-written", "item_type": "Capability", "name": "A record is written"},
        {"item_id": "cap:record-is-read", "item_type": "Capability", "name": "A record is read"},
        {"item_id": "req:nothing-is-lost", "item_type": "Requirement", "name": "Nothing is lost"}
      ]
    }
  },
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:an-answer-comes-within-a-second", "name": "An answer comes within a second",
                  "statement": "A read is answered within one second on the largest design."}
  },
  {
    "tool": "plan_epoch",
    "arguments": {"id": "epoch:second", "name": "Search", "epoch_type": "milestone", "sequence": 40,
                  "steps": [{"item_id": "req:an-answer-comes-within-a-second"}], "working_on": "epoch:second"}
  },
  {
    "tool": "what_next",
    "arguments": {"limit": 0},
    "current_increment": {
      "epoch_id": "epoch:second", "name": "Search", "by": "session",
      "scheduled": 1, "delivered": 0, "withdrawn": 0, "shown": 0, "not_shown": 1,
      "items": []
    }
  }
]
```

The first call lists all four steps. `cap:store-opens` needs nothing, so it is first. Two items then need nothing
that is not placed, `cap:record-is-written` and `req:nothing-is-lost`, and the capability's id comes first;
`cap:record-is-read` needs it, and is free once it is placed, before the requirement by its id. The second call asks
for two: the same order, cut after two, and `not_shown` says two more are unfinished.

The third and the fourth call register a file that realizes `cap:store-opens` and record a passing check of it, so
it reads delivered. The fifth call counts it in `delivered` and lists the three that are left; the two that needed
it now need nothing unfinished.

The sixth and the seventh call plan a second increment with one step, and the seventh says the session is working on
it. The eighth call is answered inside that increment, because the session said so: worked out, it would be
`epoch:first-write`, which has the lower `sequence` and unfinished work. Asked with `limit` 0 it shows no item, and
the counts are whole.

A second session on the same design, which has said nothing, is answered by `what_next` with `epoch:first-write` and
its three unfinished items, `by: worked_out`: what the first session said is its own.

Had another session then marked `epoch:second` as arrived (`add_epoch` with `status: arrived`), the first session,
which still holds it, is answered by `what_next` with the increment worked out, and is told what became of the one
it named:

```json
"current_increment": {
  "epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
  "scheduled": 4, "delivered": 1, "withdrawn": 0, "shown": 3, "not_shown": 0,
  "items": [
    {"item_id": "cap:record-is-written", "item_type": "Capability", "name": "A record is written"},
    {"item_id": "cap:record-is-read", "item_type": "Capability", "name": "A record is read"},
    {"item_id": "req:nothing-is-lost", "item_type": "Requirement", "name": "Nothing is lost"}
  ],
  "no_longer": "'epoch:second', which this session said it was working on, reads `arrived` now, so the current increment is worked out again."
}
```

It is told so on every `what_next` until its next write, whose `increment` says the same sentence once more and lets
the increment go; a `what_next` after that write says nothing of it.

On a design whose two open increments hold only delivered steps, a session that has said nothing is answered with
reflow2's reply and:

```json
"current_increment": {
  "none_because": "No increment is current, because none of the 2 open increment(s) holds unfinished work: give one its steps (plan_epoch with `steps`), or say which one this session is on (`working_on`)."
}
```

On the design as `plan_epoch`'s example found it, before any increment was planned, `what_next` is answered as
reflow2 answers it, and the reply holds no `current_increment`.

### Choices made in designing the current increment, each open to the owner's objection

The requirement and the points settled on 2026-12-16 (section 9) are the owner's. These are the designer's, made
the same day so that the step could be designed whole, and each can be changed by a word:

1. **An increment is one that is open.** The field is absent on a design whose epochs have all arrived or been
   closed, as on a design with none: there is nothing there to work on or to go back to.
2. **When open increments are there and none has unfinished work, the field is present and says so**
   (`none_because`), and nothing is counted or asked. An open increment with no steps is passed over, not made
   current.
3. **The line is the owner's, changed on his word of 2026-12-16**: PRECEDES first, through any epochs; then
   `sequence`, one with none last; then the order the open increments are listed in, by when each was made and
   then by id. It was first designed as that last order alone, which named the wrong increment current on a
   design whose later increments were made first. The designer's part is what the word left open: an increment
   with no `sequence` comes after those that have one; a circle of PRECEDES is not refused, and what is in it
   is placed by `sequence` and making; and the lists of `loop_status` and `graph_report` keep their order.
4. **The argument is `working_on`; empty clears it and null says nothing.** A null is read as "not given" for
   every argument flo2-core adds ([detailed design 11](../detailed-design/11-tools.md), section 3), so it could
   not also mean "clear".
5. **A wrong id is not taken and the session stays as it was**; the reply says why. An increment the session
   said that later stops being open is dropped from the session, and the reply says so once.
6. **What the session says is taken as said**, even for an open increment with no steps or with nothing
   unfinished.
7. **Touching follows the records that deliver a scheduled item, not the schedule link alone**: a file that
   realizes it, a check that verifies it, a capability that satisfies a scheduled requirement, and that
   capability's files and checks; and, since step 4, a change event's own CHANGED links (choice 21). Without
   them, a session that registers the files of a scheduled capability,
   or records that its checks passed, writes only the file's or the check's record, and would be asked whether
   it had left the increment it is building. It costs four narrow asks for the links out of each id a write
   names, where the schedule link alone would cost one; two more for each record a written file realizes or a
   written check verifies; and one more for each requirement a capability satisfies, the written one or one
   reached that way. Two narrower readings are there to choose: the schedule link alone, or what `loop_status`
   reads as moving an increment, which is the same without the checks.
8. **The count is of writes outside every open increment, not outside the current one.** A write that touches
   another open increment is said in `also_touched` and is not drift.
9. **A write that changed nothing, and a check-only call, hold the field and are not counted.** A write of any
   DesignEpoch record brings the count back to none, whatever the record's status after it. When the current
   increment changes, the count starts again.
10. **The number is three, and it is fixed**: no argument and no setting changes it.
11. **`import_graph` holds the field with `touched` null** and is not counted, and so does a write of more than
    10,000 changes: past that size the list is not read, so the reading after a write is bounded by a number
    `graph` already uses for the same purpose.
12. **A session is a connection, as interface 9 has it, and not a seat.** Agents that share one connection share
    what it said. A client that makes each call on its own connection is told the current increment on every
    write and is never asked. The count does not follow the caller's seat, as the hints held back do: that
    would be a table in the running program, and the count is the session's. So hosted, where the gateway names
    a seat (build 7 of 8), a caller is asked only while its connection lasts.
13. **The ask is one sentence with the four answers and a tool for each**, and it says nothing of having been
    asked once.
14. **The field's name is `increment`**, its place is a stage of the call path, and it is outside the size
    `budget_chars` holds.
15. **The description is 162 characters, on each of the 52 tools that write**, cut from 359 on the owner's
    word of 2026-12-16 that every client's tool list pays for it: it says what the argument is and how it is
    cleared, and the rest is in this section. Counted in the list as served, the argument adds 12,168 bytes,
    234 to each of the 52 entries; a test of `tools` holds the number. Measured when it was built: the list a
    client is sent today, with 49 tools that write among the 66 served, is 11,466 bytes larger, and a test of
    `host` holds that number too; with 51 among the 72 served since build 7, step 6, it is 11,934 bytes larger.
    `as_read` is held to the same length: 154 characters, and 271 bytes on each of the 53 entries, 14,363 in all.
16. **When the increment cannot be read after a write, the write stands and the reply says so** (`not_read`):
    the reading is never a reason for a write to fail.

Made on 2026-12-16 in designing the fourth step, a recorded change, and open in the same way:

17. **What a recorded change touches is said inside `increment`, on `add_change_event`'s reply only**: two
    members of the field every write's reply already holds, made from what was read for `touched`. A second
    field would have been a second place to look, and a second reading could have disagreed with the first.
    Other tools that write a change event say nothing more than every write says.
18. **`change_touches` names the current increment too, each with its name**, where `also_touched` gives the
    other increments by id alone: the list answers "which increments is this change in" whole, for a reader
    who looks at nothing else.
19. **The line is one sentence and gives no advice.** What to do about work outside the increments is the
    ask's, after three writes; a line on every such change that named four tools would be the ask said every
    time.
20. **A call that changed nothing says nothing of the change**: an event sent again exactly as it stands holds
    the field as any write that changed nothing does, and neither member.
21. **A change event is read with the records it is drawn CHANGED to, on every call that writes the event or
    one of those links.** It costs one narrow ask for each such event. Without it a revise of a change, which
    writes the event's record alone, read as a write outside every increment, was counted toward the ask, and
    would have been answered "in no open increment" one call after the reply that named its increment.
22. **A finding is not followed to what it is about, and this is a known limit.** A finding recorded about a
    scheduled item touches the increment on the call that draws its link to the item, since both ends of a
    link the write drew are read. A later revise of the finding alone writes only the finding's record, and
    reads as a write outside. The same holds for the findings a change answers. Only what delivers a scheduled
    item, and a change event's own CHANGED links, are followed. Following more would be one more ask for each
    record a write names, on every write, for each further link type.

Made on 2026-12-16 in designing the fifth step, what a change's radius reaches, and open in the same way. The
step was built the same day:

23. **It is one field on the reply of `propagate_from`, and no argument.** It is held as an added reply field
    of one tool is: a row of the table "The additions" and a row of the list beside the tests. The tool reads,
    so the stage of the call path that says `increment` on every write is not used and no session is read.
24. **"Reaches" is the one reading of what touches an open increment**, the one a write's reply is made from.
    It is the requirement's "through what is scheduled for it or what delivers that". The increment's plan
    gives the step in narrower words, "those that schedule a record in the radius"; a second, narrower
    reading for reads could tell a caller that a change reaches no increment one call before the write that
    records the change says it touched one.
25. **The field is absent on a design with no open increment, and present with an empty list when the radius
    reaches none**, with no sentence. This is a read's answer, the requirement asks for no line, and the
    tool's own lists are given empty when they hold nothing. The line "This change is in no open increment."
    stays `add_change_event`'s.
26. **Each increment is named by its id and its name, in order of id, and the current one is not marked.** They are
    named as `change_touches` names them. Working out the current increment costs the reading of the line and of
    unfinished work on every call, and this field does not need it: a write's reply names the current increment, and
    since step 6 `what_next`'s does (choice 39).
27. **The field is an object, not a bare list**: `count` and `items`, as a reply gives a list, and
    `records_in_radius`, which says in a number that the field was made from the whole walk. A bare list
    could not say that.
28. **It is made from the whole walk and is outside `budget_chars`.** The summary, the whole radius, a page
    and a reply held to a small size hold the same field. Counted in the size, it would take room from
    reflow2's rows, and the reply less the field would no longer be reflow2's on a design with an open
    increment.
29. **A change event in the radius is read as a record, and its CHANGED links are not followed**, where a
    write's reading follows them (choice 21). The walk does not cross CHANGED, so following it here would
    name increments outside the radius. A recorded change asked alone is walked from what it CHANGED, so it
    is read whole.
30. **A seed no record holds is no record of the radius.** reflow2 does not refuse it, and neither does
    flo2-core: the reply names it in `unknown_seeds`, and the field is made from the other seeds.
31. **A reply that holds no walk holds no field**: `arrived: false`, and every refusal.
32. **The field is read from the increments' side.** For each open increment whose own record is not in the
    radius, the ids that touch it are read from the increment, by the one table of chains a write's reading
    is driven from, and the increment is named when one of them is a record of the radius. Nothing is asked
    of the radius's records, and the answer rests on nothing about the walk: not its depth, and not which
    links it crosses. A test holds this reading and the write's equal on generated designs, id for id and
    over whole walks at each depth from 0 to 5, with links whose end no record holds among them. The reading
    built on 2026-12-16 read only the records at the walk's last depth; it had a bound and a dependence, and
    it was replaced the day after, on the owner's word that a limit a design states is addressed and not
    accepted (designed 2026-12-16, built 2026-12-17). The ids the walk counts past its depth
    (`truncated_beyond_depth`) are not used in place of the reading: they are reached by any link the walk
    crosses, not by SCHEDULED_FOR alone, and the walk hands back their count and not their ids.
33. **The reading has no bound.** A walk of any size is read whole, and no reply says that links were not
    read: the field holds `count`, `items` and `records_in_radius`, and no fourth member. What the reading
    costs follows the plans of the open increments, three asks for each scheduled item and two for each
    record that satisfies one, and not the size of the walk; since later on 2026-12-17 it is paid the first
    time an increment is asked about and not at each call, the ids being kept ("What it costs", above, which
    has what that is in time as measured). The reading built on 2026-12-16 was held to 10,000
    records at the walk's last depth, and past that it named only the increments whose own record was in the
    radius and said so in a member `links_not_read`; the bound and the member went the day after with the
    reading they belonged to, on the same word of the owner (designed 2026-12-16, built 2026-12-17).
34. **A failure of the reading fails the call**, as a failed read of the walk does. A write's reply stands
    when its increment cannot be read (choice 16) because the write has been made; a read has made nothing,
    and a radius answered without its increments would read as reaching none.
35. **The field's name is `increments_reached`**, after the reply's own `interfaces_reached`. The tool's
    description stays reflow2's, as `plan_epoch`'s did (choice 8 of `steps`): the field is named here.

Made on 2026-12-16 in designing the sixth step, what is next in the current increment, and open in the same way:

36. **It is one field on the reply of `what_next`, and no argument.** It is held as `increments_reached` is: a row
    of the table "The additions" and a row of the list beside the tests. `checks`' ranking of the decisions is not
    touched, and the field is made by a reading of its own beside it.
37. **The field's name is `current_increment`, and its name is what puts it first.** The program writes a reply's
    members in the order of their names, and this name comes before each of reflow2's nine. Nothing reorders
    reflow2's fields, and `note`, which is reflow2's sentence about the bands, is left as it is and says nothing of
    the field. A client that shows the members in another order loses the place and nothing else.
38. **The increment is the one reading's.** With none named it is the first open increment in the owner's line that
    has unfinished work, as the requirement says and as for a write. A second reading for `what_next` could name one
    increment here and another on the next write's reply.
39. **What the session said reaches this read, through the call path, and the read changes none of it.** Step 5
    handed a read no word of the session (choice 26). Here the requirement begins with "the increment being worked
    on", and the owner settled that what a session says holds for that session: worked out alone, `what_next` would
    answer a session that named an increment inside another one, one call after a write's reply named the first. It
    costs one fact more handed to every handler, read from the connection's memory with no read of the store. The
    narrower design, the increment worked out and nothing else, changes nothing in the call path; it was weighed and
    not taken.
40. **`what_next` takes no `working_on`.** A session names its increment on a write. A client that makes each call
    on its own connection, and a call from the shell, can therefore name none for `what_next`, and are answered with
    the increment worked out. Naming one on this read would take one added argument on this one tool, for that call
    alone; none is added.
41. **A word of the session that no longer holds is said on the read, as a write says it.** The read works the
    increment out, says `by: worked_out`, and says what became of the one that was said in `no_longer`, the write's
    member and the write's sentence, made by one function. A read changes nothing of the session, so it does not let
    the word go: it is said on every read until the session's next write, which says it once and lets it go. Saying
    it once on a read would take a read that changes what the session holds.
42. **With open increments and none current, the field is present and says so**, in the sentence a write's
    `increment` says. Absent means a design with no open increment and nothing to say of the session's word, as on a
    write: on such a design a session that holds an increment which is no longer open is answered with `no_longer`
    and `none_because`, and every other reply is reflow2's.
43. **Unfinished is the one reading of delivery, as it stands today.** A withdrawn question is owed nothing and is
    counted apart in `withdrawn`. The reading reads no Verification and no Decision as delivered, so one that is
    scheduled is listed for as long as it is scheduled. This step reads delivery and does not change it.
44. **The order is the needs among the unfinished items, and the id where they do not say.** A need of a delivered
    item is met and orders nothing. Two other tie-breaks were weighed and not taken: `required` before `expected`,
    which would be a ranking the plan does not ask for; and the order the steps were given in, which the design does
    not keep.
45. **A circle of needs is listed, not refused**: by id, after what the needs do order, with one sentence that names
    the circle and the tool that takes a link off.
46. **An item is its id, its type and its name, and nothing more.** Its modality, and for each item the unfinished
    items it waits on, were weighed and left out: the first is on the schedule link and costs nothing more to read,
    the second makes the order legible, and either is one member more on each item. `arrival_delta` gives the
    modality and the outcome of every item.
47. **The list follows `limit`, and the counts are whole.** It is the tool's one argument about size, and each of
    its lists is already cut by it. A number of its own, or the whole list whatever `limit` says, are there to
    choose; the whole list would let one large increment make a short answer long.
48. **The reading has no limit of its own.** It reads what is scheduled for the open increments up to and including
    the current one, as the reading after every write does, and the current one whole where a write stops at its
    first unfinished item. Step 5's limit of 10,000 was on a reading that grew with a walk; that reading was
    replaced on 2026-12-17 and its limit went with it (choice 33). This one grows with a plan, as the one that
    replaced it does.
49. **A failure of the reading fails the call**, as for `increments_reached` (choice 34).
50. **The tool's description, and `limit`'s, stay reflow2's**, as `propagate_from`'s did (choice 35): the field is
    named here. `limit`'s words speak of the ranked band alone, as they do today while the handler also cuts
    `shaping` by it.
51. **where-am-i's sentences are written with this step, and served with the skill texts.** They are four changes to
    its text, in [the skill text changes](../skill-text-changes.md): its entry for `what_next`, its step on what is
    next, its closing step and its caution about the ranking. Their wording is open in the same way.

### `set_requirement_status`: the argument `scheduled_for`

Designed and built on 2026-12-17, with the seventh step of the increment "increments have teeth". The owner's
requirement (section 9): the act of accepting names the increment the work goes to. The argument is optional, and
four tools take it: the ones that accept a requirement or a decision through a tool of its own,
`set_requirement_status`, `add_requirement`, `set_decision_status` and `add_decision`. This part sets it out whole;
the three parts after it give the same description for the other three tools and say what differs. Its published
description, word for word, the same on each:

```json
"scheduled_for": {
  "default": null,
  "description": "THE OPEN INCREMENT THIS GOES TO, by its id: when the call leaves the record at status `accepted`, it is scheduled for that increment in the same call (SCHEDULED_FOR, `modality` `expected`). Left out or empty, nothing is scheduled, and on a design with an open increment the reply's `increment` says once that the record is accepted and scheduled for nothing. Refused, with nothing written, when the call leaves another status or the id is not an open DesignEpoch (`planned`). flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["string", "null"]
}
```

| Sent | What it does |
|---|---|
| left out, null, empty, or spaces only | nothing is scheduled, and the call writes what reflow2's writes. On a design with an open increment, the reply's `increment` says once that the record is accepted and scheduled for nothing, when it is ("Every write: what `increment` says of an accepted record", below) |
| the id of an open increment, on a call that leaves the record at `accepted` | the record is scheduled for that increment in the same call and the same commit: one SCHEDULED_FOR link from the record to the increment, with `modality` `expected`, the link a `schedule_for` item of `draw_edges` writes. Spaces around the id are not part of it |
| the same, and the record is already scheduled for that increment | nothing is written for it: the link stays as it is, its `modality` included |
| an id, on a call that leaves the record at any other status | refused, and nothing is written |
| an id that is not an open increment | refused, and nothing is written |

- **The handler takes it, and the rest of the call is reflow2's.** The handler takes it out of the arguments by its
  name before the tool's own arguments are read, as `plan_epoch`'s takes `steps`. The tool's own rules run first and
  refuse in reflow2's words: the owner's word (`approver`), the statuses a record may hold, the checks of its
  wording. Then the record is scheduled. Both are in one batch, so a refusal of either leaves nothing written.
- **The status the call leaves is what counts, not the status it moved from.** A record that already reads
  `accepted` is scheduled by sending the accept again with `scheduled_for`: the status is written as it stands, the
  approver signs as before, and the link is added. That is how the ask below is answered, whichever tool accepted
  the record: `set_requirement_status` and `set_decision_status` read the record by its id, so they place a record
  `create_node` or `create_nodes` accepted as they place one of their own.
- **Only an open increment**: a DesignEpoch whose `status` reads `planned`. An increment that arrived or was closed
  is not one to send work to, and one that states no status reads `arrived`, as everywhere. A Release is not an
  increment: a record is scheduled for a release with a `schedule_for` item of `draw_edges`, as before.
- **`modality` is `expected`**, a plan. `required` is an obligation whose miss at arrival is a violation, and
  accepting does not say that. A claim is made `required` as before: by a `schedule_for` item of `draw_edges` or a
  step of `plan_epoch` that says so.
- **A record scheduled for another increment keeps that claim** (choice 74). The call adds one link and removes
  none, so the record is then scheduled for both, and the first claim keeps its `modality`. Moving a record from one
  increment to another is a change of the plan, made as before, with the plan put on record first.
- **It writes what reflow2's tools write.** A design written with `scheduled_for`, and one written by the same
  accepts each followed by a `schedule_for` item of `draw_edges`, are the same design with the same export. Nothing
  new is stored: no property, no record, nothing in an export.
- **The argument is taken on any Decision the call leaves at `accepted`**, an idea or not, as reflow2's schema lets
  any Decision be scheduled; the ask and the report below speak only of ideas (choices 57 and 62).
- **An idea scheduled this way reads done by what it became**, since 2026-12-28 ("`add_change_event`: the argument
  `finishes`", below), and any other scheduled Decision once it is accepted. As first built, a scheduled Decision read
  as not delivered whatever its status, as in reflow2.
- **The refusal of an argument a tool does not take names it** on these four tools, at its place in the order, as
  that refusal names `working_on` on every tool that writes.
- **Nothing reads git, and nothing is asked of the session.** What the session said with `working_on` is not used as
  a default: an increment is named on the call or not at all.

### `set_requirement_status`: the refusals `scheduled_for` can meet

Each is reached only by a call that sends `scheduled_for` with an id in it, on any of the four tools. Each is
flo2-core's own words, and each says that nothing was written. The tool's own refusals come first: a call reflow2
refuses is refused in reflow2's words, whatever it sent for `scheduled_for`.

| When | The refusal |
|---|---|
| the call leaves the record at a status other than `accepted` | "`scheduled_for` goes with a record this call leaves at status `accepted`, and this call leaves '{id}' at `{status}`: nothing was written. Send it with `status` `accepted`, or leave `scheduled_for` out." |
| no record of the design holds the id | "`scheduled_for` names '{epoch}', which is no increment of this design: nothing was written. {open}" |
| the id is a DesignEpoch that does not read `planned` | "`scheduled_for` names '{epoch}', which reads `{status}`, and a record is scheduled this way only for an open increment (`planned`): nothing was written. {open}" |
| the id is a DesignEpoch an accepted decision has withdrawn (2026-12-25) | "`scheduled_for` names '{epoch}', which was withdrawn by the accepted decision(s) {by}, and a record is scheduled this way only for an open increment that stands: nothing was written. {open}" |
| the id is a record of another type | "`scheduled_for` names '{epoch}', which is a {type} and not an increment (a DesignEpoch): nothing was written. A release is scheduled for with a `schedule_for` item of draw_edges. {open}" |

`{open}` is one sentence that names the open increments by id, in order of id, the first ten: "The open increments:
'a', 'b'." When more than ten are open it ends ", and N more (loop_status lists them)." One an accepted decision has
withdrawn is not open and is not named. On a design with none it is
"This design holds no open increment: plan one with plan_epoch." So on a design with no open increment every call
that names an increment is refused, and every call that names none is reflow2's.

### `add_requirement`: the argument `scheduled_for`

As on `set_requirement_status`, above, with the same refusals. It is for the call that makes a requirement with the
owner's word already in hand: `status` `accepted`, `approver`, and the increment it goes to, in one call. A call
that leaves the requirement at `proposed`, which is where one lands when `status` is left out, is refused when it
names an increment. Its published description, word for word:

```json
"scheduled_for": {
  "default": null,
  "description": "THE OPEN INCREMENT THIS GOES TO, by its id: when the call leaves the record at status `accepted`, it is scheduled for that increment in the same call (SCHEDULED_FOR, `modality` `expected`). Left out or empty, nothing is scheduled, and on a design with an open increment the reply's `increment` says once that the record is accepted and scheduled for nothing. Refused, with nothing written, when the call leaves another status or the id is not an open DesignEpoch (`planned`). flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["string", "null"]
}
```

### `set_decision_status`: the argument `scheduled_for`

As on `set_requirement_status`, above, with the same refusals. It is for the call that settles an idea on the
owner's word: `status` `accepted`, `approver`, and the increment it goes to. Its published description, word for
word:

```json
"scheduled_for": {
  "default": null,
  "description": "THE OPEN INCREMENT THIS GOES TO, by its id: when the call leaves the record at status `accepted`, it is scheduled for that increment in the same call (SCHEDULED_FOR, `modality` `expected`). Left out or empty, nothing is scheduled, and on a design with an open increment the reply's `increment` says once that the record is accepted and scheduled for nothing. Refused, with nothing written, when the call leaves another status or the id is not an open DesignEpoch (`planned`). flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["string", "null"]
}
```

### `add_decision`: the argument `scheduled_for`

As on `set_requirement_status`, above, with the same refusals. A decision lands at `proposed` when `status` is left
out, and a call that leaves it there is refused when it names an increment. Its published description, word for
word:

```json
"scheduled_for": {
  "default": null,
  "description": "THE OPEN INCREMENT THIS GOES TO, by its id: when the call leaves the record at status `accepted`, it is scheduled for that increment in the same call (SCHEDULED_FOR, `modality` `expected`). Left out or empty, nothing is scheduled, and on a design with an open increment the reply's `increment` says once that the record is accepted and scheduled for nothing. Refused, with nothing written, when the call leaves another status or the id is not an open DesignEpoch (`planned`). flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["string", "null"]
}
```

### Every write: what `increment` says of an accepted record

Designed and built on 2026-12-17, with the same step. The owner's requirement (section 9): when no increment is
given, the person is asked once; nothing is guessed and nothing is placed by itself. It is one member more of the
field every write's reply holds, `accepted_unscheduled`, made by the stage that makes the field: no second field on
any reply, and no change to what a handler answers.

**When it is there.** On a reply that holds `increment`, on a design with an open increment, when the write left a
requirement or an idea newly accepted and that record is scheduled for nothing. All of these hold:

- the write's list of changes was read (`touched` is not null), and it shows the record made in this commit, or its
  `status` changed in this commit;
- the record is a Requirement, or a Decision whose `kind` reads `exploratory`, and after the commit its `status`
  reads `accepted`;
- the record is scheduled for nothing, by the reading set out under "What accepted and scheduled for nothing reads,
  and what it costs", below.

So it is said by whichever tool accepted: the four above, and `create_node` and `create_nodes`, which accept on the
owner's word too and take no `scheduled_for`. A record this write left accepted and also scheduled for an open
increment, by `scheduled_for` or by a link drawn in the same call, is not looked at. A call that named an increment
is not asked: its record is scheduled. A status sent again as it stands changes nothing and is not asked again. A
refusal holds no `increment`, so it asks nothing. On a design with no open increment the member is never there: not
on the reply that holds `increment` only to say `not_taken` or `no_longer`, and not on any other.

| In `accepted_unscheduled`, on a write | What it holds |
|---|---|
| `count` | how many records this write left newly accepted and scheduled for nothing |
| `items` | the first ten of them in order of id, each an object with `item_id`, `item_type` (`Requirement` or `Decision`) and `name`. The name is cut to 76 characters as an increment's `name` is, with `name_cut`, true, beside it only when it was cut, and is left out when the record holds none |
| `not_shown` | present only when above zero: how many of them `items` leaves out |
| `open` | the open increments the person can choose among, the first ten in order of id, each an object with `epoch_id` and `name`, cut the same way |
| `open_not_shown` | present only when above zero: how many open increments `open` leaves out |
| `ask` | the sentence below |

In `ask`, word for word:

```text
Accepted, and scheduled for nothing. Ask the person once which open increment each goes to. To place one, send set_requirement_status (for a Requirement) or set_decision_status (for a Decision) with `status` `accepted`, the `approver` and `scheduled_for`, whichever tool accepted it; if they name none, leave it. Nothing is placed by itself, and no later reply asks again: loop_status lists it under `accepted_unscheduled` until it is placed.
```

- **Once is the reply of the write that accepted.** No later write is asked about the same record, in this session
  or another. Nothing is counted for it and the session holds nothing for it: what makes it once is that a record is
  newly accepted once. A record moved away from `accepted` and accepted again is accepted anew, and is asked again.
- **Nothing is guessed.** The member names every open increment and recommends none. The current increment is in the
  same field and is not offered as the answer.
- **Nothing is placed by itself.** No link is written for a call that named no increment. The person's answer comes
  back as a call, and the ask names the one that works for every way a record was accepted: `set_requirement_status`
  or `set_decision_status` with `status` `accepted`, the `approver` and `scheduled_for`. A test holds the sentence
  to the words above, and holds that this call places a record `create_node` and `create_nodes` accepted. Two calls
  of reflow2's place a record too, as before: a `schedule_for` item of `draw_edges`, and `plan_epoch` on the open
  increment with the record among its `steps`.
- **"None" is an answer.** Not every accepted record is work for an increment. A record left where it is stays on
  the report below, which is the net and not a debt: it is not counted against `clean`.
- **It is not the ask about drift.** `ask`, at the top of `increment`, comes after three writes in a row outside
  every open increment. An accept that names no increment is one such write like any other, so one reply can hold
  both.
- **A write whose changes are not read asks nothing**: `import_graph`, and a write of more than 10,000 changes. What
  such a write accepted is on the report.
- **Nothing is stored for it**, as nothing is for the field: a design written with the stage in the call path and
  one written by the same calls with the stage left out are the same design.
- **Its size.** About 540 characters, the ask among them, and about 60 more with an id and a name for each record
  and each open increment it names, ten of each at most. It is outside the size `budget_chars` holds a reply to, as
  the field is.

### Every write: what `increment` says of work that is moved sooner

Designed and built on 2026-12-30. The owner's requirement: when the order of planned work is changed so that something
comes sooner, the reply says what it needs first and what is pushed back, and the change is carried out either way. It is
one member more of the field every write's reply holds, `sooner`, made by the stage that makes the field.

**When it is there.** The line of the open increments ("The line", above) is read as it was when the write began and as
the write left it. The member is there when a step that is not finished comes sooner by it:

- **an item** was scheduled for an open increment that stands before the first one it was scheduled for; or it was
  scheduled for none, and an increment with unfinished work stands after the one it was put in;
- **a whole increment** with unfinished work stands before one with unfinished work that it stood after, or was made
  open before one. Its `sequence`, a PRECEDES link, its reopening, or the closing of another can do that.

So whichever tool changed the order is answered the same, and nothing is said of a plan that is made in its order, of an
item put in a later increment, of one that is finished, or of an item that comes sooner only because its whole increment
does, which is said once for the increment. A write that schedules nothing and places no increment reads nothing for it.
`import_graph` and a write of more than 10,000 changes, whose changes are not listed, hold no such member.

| In `sooner` | What it holds |
|---|---|
| `items` | the items that come sooner by themselves, in order of id, each with `item_id`, `name` and `epoch_id`, the increment it comes in now. Present only when there is one |
| `increments` | the increments that come sooner whole, in the line, each with `epoch_id`, `name` and how many of its steps are not finished (`unfinished`). Present only when there is one |
| `needs_first` | every unfinished thing they need, each after all that it needs itself: `item_id`, `name`, and `epoch_id`, the first open increment it is scheduled for, or null when it is scheduled for none. `planned_later`, true, is there when that increment comes after the one that needs it, so the order cannot be carried out as it stands. Empty when nothing is needed first |
| `note` | present only beside an empty `needs_first`: one of the two sentences below |
| `can_start_now` | the ids, among what was moved and what it needs, that wait on nothing unfinished |
| `longest_chain` | the longest chain of needs among them, by id, from one that can start now to the last. Left out when nothing waits on anything, or when the needs run in a circle |
| `circle` | present only when the needs run in a circle: one such circle, by id, each needing the next and the last the first |
| `pushed_back` | the open increments with unfinished work that stood before what was moved and stand after it now, in the line, each with `epoch_id` and `name`. Empty when an item moved between two increments with none between them that waits |
| `steps` | how many things were read: what was moved and all it needs |
| `no_needs_recorded` | for how many of those no need is recorded. The answer is as true as the needs that were drawn, and this says how far that is |

In `note`, word for word, when no need is recorded for anything that was moved:

```text
No need is recorded for what was moved, so nothing here says what has to be finished before it: draw its needs (draw_edges with `depends_on`) and this answer has something to go by.
```

and when what it needs is finished:

```text
Everything that what was moved is recorded to need is finished.
```

- **What a need is.** A DEPENDS_ON link from the item, or from a function that satisfies it, to a requirement, a
  function, a check, a decision or a question. One to a part or a material is no work to finish and is not counted. A
  need that is finished, or wanted no more, is not named and not followed.
- **All of it is named.** No bound cuts `needs_first`: a list that left something out would say that the work can be done
  sooner than it can. The first 20 of a list have their names, cut to 76 characters as an increment's is, with `name_cut`
  beside a cut one; the rest are given by id.
- **It counts steps, and never time.** No duration, date or person is in it.
- **It informs.** No write is refused for it and nothing is moved by it: an item `planned_later` stays where it is until
  the person says otherwise.
- **It stays in one design.** A need drawn to a record of another design of a hub is not followed.
- **Nothing is stored for it.** What it reads grows with what the moved work needs and with the open increments, and not
  with the design. With one increment open there is no order to change, and nothing is read for it.

### `loop_status`: the reply field `accepted_unscheduled`

Designed and built on 2026-12-17, with the same step. The owner's requirement (section 9): a report lists everything
accepted and scheduled for nothing, as the net behind the ask. It is one field at the top level of `loop_status`'s
reply, beside reflow2's `open_increments`.

**When it is there.** On every reply of `loop_status`, whole or scoped, when the design holds an open increment. It
is the same whoever the call is scoped to with `contributor_id`: it is about the design. On a design with no open
increment it is absent, and the reply is reflow2's byte for byte. A refusal never holds it.

| In `accepted_unscheduled` | What it holds |
|---|---|
| `count` | how many records of the design are accepted and scheduled for nothing: whole, whatever the list shows. 0 when there is none |
| `items` | the first ten in order of id, each an object with `item_id`, `item_type` (`Requirement` or `Decision`) and `name`, cut and marked as in a write's member, above. Empty when there is none |
| `not_shown` | present only when above zero: how many `items` leaves out |
| `full_list` | present only beside `not_shown`: the first sentence below |
| `not_computed` | present only when the call's time was used up before the reading ended: the second sentence below. The field then holds nothing else |

In `full_list`, word for word:

```text
graph_report with `include_open_increments` set to true lists every one.
```

In `not_computed`, word for word:

```text
What is accepted and scheduled for nothing was not read: this call's time was used up. Ask again with a larger `time_budget_ms`.
```

A test holds each of the two, and the ask of a write's member, to the words given here.

- **It is reflow2's reply and one field more.** The handler makes reflow2's reply and holds it to its size first,
  then puts the field on. The reply with the field taken off is the reply the handler gave before this step, field
  for field, at every `budget_chars`. The field is not counted in that size: it is at most about 2,000 characters.
- **It is not counted against `clean`, and it adds no line to `next`** (choice 68). Both are reflow2's. A record on
  this list is owed nothing by the loop: the list says where to look, and the person may leave a record on it for
  good.
- **`open_increments` is as it was** (choice 67). The point settled for this step (section 9) says the
  open-increments reading counts what is accepted and scheduled for nothing. The count is a field at the top level,
  beside that reading and not inside it, so that reflow2's field stays reflow2's whole.
- **It honours the call's time.** The reading is made last, with what is left of `time_budget_ms`, and looks at the
  time before each record. When the time is used up it says so in `not_computed`, counts nothing, since a count of a
  part would read as the whole, and the rest of the reply stands.

### `graph_report`: the reply field `accepted_unscheduled`

The same field, on `graph_report`'s reply in its `json` form, when the design holds an open increment. With
`include_open_increments` left out it is as on `loop_status`: the count, the first ten, `not_shown` and `full_list`.
With `include_open_increments` set to true `items` holds every one, in order of id, and `not_shown` and `full_list`
are absent: the argument that lists every open increment lists everything scheduled for none of them. The reply in
its `markdown` form is reflow2's document and holds nothing of it. The field is put on after the reply is held to
its size and is not counted in it; `graph_report` takes no time of its own to hold a call to, so `not_computed` is
never there.

### What accepted and scheduled for nothing reads, and what it costs

One reading, in `checks`, for a write's member and for the two reports, so a record a write asks about is a record
the report lists ([detailed design 7](../detailed-design/07-checks.md), "What is accepted and scheduled for
nothing").

A record is **held** when a SCHEDULED_FOR link leaves it to a moment still to come: a DesignEpoch whose `status`
reads `planned` or `deferred`, or a Release whose `status` reads `planned`. A moment that arrived, was dropped or
was superseded holds nothing.

| The record | It is listed unless |
|---|---|
| a Requirement whose `status` reads `accepted` | it is held; or a capability that SATISFIES it is held and is not withdrawn; or a requirement it was split into (DECOMPOSES) is not withdrawn and is held, or is carried in one of these ways itself, as far down as the check for delivery follows a split; or it reads delivered, by the one reading of delivery; or it is one the check for requirements nothing satisfies leaves alone: an accepted ruling parks it, a step of reasoning concludes it, or it is a statement of a line of reasoning |
| an idea: a Decision whose `kind` reads `exploratory` and whose `status` reads `accepted` | it is held; or it reads delivered, by the same one reading of delivery; or a record it became (EVOLVES_INTO) that is not withdrawn is held, or has landed by the reading the check for an idea overtaken by what it became uses: it has arrived on its own type's terms, or it is a requirement that reads `accepted`; or an accepted ruling parks it |
| either of the two | an accepted decision has withdrawn it |
| any other record | it is never listed: a requirement at any other status, a decision whose `kind` is `choice` or is not set, and a record of any other type |

- **A requirement is scheduled through what carries it.** A plan often schedules the capability that delivers a
  requirement and not the requirement. Such a requirement is scheduled for something, and is not listed.
- **A withdrawn carrier carries nothing.** A capability an accepted decision has withdrawn, still scheduled for an
  open increment, does not hold the requirement it satisfied: that requirement is listed, unless something else
  carries it. The same holds for a withdrawn requirement another was split into, and, since 2026-12-23, for one
  marked `dropped`, which answers for no idea that became it either. Whether a carrier is withdrawn is
  asked only of one that would otherwise carry: one ask more for it.
- **An idea is answered for by what it became.** An accepted idea that became an accepted requirement is not listed:
  the requirement is, for as long as it is scheduled for nothing. So one intent is listed once, under the record
  that carries it now.
- **What is delivered is not listed.** A requirement accepted long ago and delivered, with no schedule link left, is
  not work waiting for an increment. Delivery is the one reading `arrival_delta` and every increment's count are
  made from, asked through one function for a requirement and for an idea alike; by it no Decision reads delivered
  today ("`set_requirement_status`: the argument `scheduled_for`", above).
- **A record whose increment has passed is listed.** A requirement scheduled only for an increment that arrived or
  was dropped, and still not delivered, is scheduled for nothing now. `arrival_delta` on that increment says what
  happened to it there; this list says it waits for a place.
- **A deferred increment holds what stays with it.** `close_increment` lets an item stay with an increment that is
  deferred: that is the owner's word on where it is, so it is not listed.

**What it costs**, in the asks the graph offers ([detailed design 7](../detailed-design/07-checks.md) has each ask;
[detailed design 12](../detailed-design/12-callpath.md), stage 12, has the write's):

| Where | What is read |
|---|---|
| a write, the argument `scheduled_for` | inside the handler: one record for the item's status as the batch holds it, one record by type and id for the increment, one ask for the link from the item to the increment, and the write of the link through the body of `schedule_for`. A refusal that names the open increments asks the index for them once. After the commit nothing more is read for a record the call scheduled: the list of changes shows the link |
| a write on a design with no open increment | nothing more than before: the stage's one ask of the index finds no open increment and the field is absent |
| a write that made no Requirement or Decision and changed the `status` of none | nothing more than before: the list of changes is in hand, and it shows none |
| a write that made a Requirement or a Decision, or changed the `status` of one, and did not leave it newly accepted work: a requirement that reads another status, a decision that reads another status or is not an idea | outside the handler, one record for each: what it reads now is not in the list of changes |
| a write that left a requirement newly accepted and named no increment | outside the handler, for each such record: the record itself; four narrow asks for its links (SCHEDULED_FOR out, SATISFIES in, DECOMPOSES in, GOVERNED_BY out); two narrow asks for the links into it of the types that conclude it and that withdraw it. That is seven asks for a requirement nothing carries yet. For each capability that satisfies it and each requirement it was split into, one more narrow ask for that record's SCHEDULED_FOR links; for a carrier that is held, one narrow ask that says whether it is withdrawn; for each moment a schedule link names that is not among the open increments in hand, one record; and the reading of delivery only when something satisfies it or it was split |
| a write that left an idea newly accepted and named no increment | outside the handler, for each such record: the record itself; three narrow asks for its links out (SCHEDULED_FOR, EVOLVES_INTO, GOVERNED_BY); one narrow ask for the links that withdraw it. That is five asks for an idea that has become nothing yet. For each record it became: its type and record, one narrow ask for its SCHEDULED_FOR links, the reading of whether it has landed, and, when it answers for the idea, one narrow ask that says whether it is withdrawn |
| `loop_status` and `graph_report`, on a design with no open increment | nothing: the handler has the count of open increments from reflow2's reading, and does not ask |
| `loop_status` and `graph_report`, on a design with an open increment | four asks of the index: the open increments, the Requirements whose `status` reads `accepted`, the Decisions whose `kind` reads `exploratory`, and, since 2026-12-23, the Requirements whose `status` reads `dropped`, once in a reply whoever asks. No type is read through. Then, for each accepted record among them, the asks of the two rows above, less the one that withdraws it: the reports read the withdrawn set the design keeps. The reading grows with the accepted requirements and the ideas of the design, as the rest of `loop_status` grows with the design, and never with its other records |

So a write reads nothing more unless it makes a requirement or a decision or moves the status of one, one record
more when it does and does not leave it newly accepted work, and when it accepts a fixed, small number of asks that
grows with what the write itself accepted and with what carries those records, never with the size of the design.
"Most read outside a handler" is held to 48 and stands at 40, by `replace_text`, which accepts nothing. The test
that holds the number makes three calls of this step on a design with open increments, at both sizes: an accept that
names the increment, an accept that names none, and an idea made accepted with none named. Measured on 2026-12-17,
the same at 1,000 and at 10,000 records: they read 34, 39 and 31 stored items outside the handler, and 45, 47 and 37
in all. In time, measured the same day with a release build on a made-up design of 9,636 records that holds 143
records accepted and scheduled for nothing: `loop_status` asked again takes about 0.015 s more than before the step,
`graph_report` about 0.02 s more, and an accept that names no increment 0.002 s more
([detailed design 7](../detailed-design/07-checks.md) has the runs).

### Accepting names the increment: a worked example

The design is the one the worked example of `plan_epoch` left: `epoch:first-write` is open and holds four steps,
none delivered, and the design holds no other increment. It also holds one Contributor, `who:planner`. One session
makes the calls below and says nothing with `working_on`. Each entry is a call and, of its reply, the `increment`
for a write, the refusal for a call refused, and `accepted_unscheduled` for `loop_status`; the rest of each reply is
the tool's own.

```json
[
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:a-report-is-dated", "name": "A report is dated",
                  "statement": "Each report names the day it was made."},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false}
  },
  {
    "tool": "set_requirement_status",
    "arguments": {"requirement_id": "req:a-report-is-dated", "status": "accepted", "approver": "who:planner"},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false,
                  "accepted_unscheduled": {
                    "count": 1,
                    "items": [{"item_id": "req:a-report-is-dated", "item_type": "Requirement",
                               "name": "A report is dated"}],
                    "open": [{"epoch_id": "epoch:first-write", "name": "A first write and read"}],
                    "ask": "Accepted, and scheduled for nothing. Ask the person once which open increment each goes to. To place one, send set_requirement_status (for a Requirement) or set_decision_status (for a Decision) with `status` `accepted`, the `approver` and `scheduled_for`, whichever tool accepted it; if they name none, leave it. Nothing is placed by itself, and no later reply asks again: loop_status lists it under `accepted_unscheduled` until it is placed."}}
  },
  {
    "tool": "set_requirement_status",
    "arguments": {"requirement_id": "req:a-report-is-dated", "status": "accepted", "approver": "who:planner",
                  "scheduled_for": "epoch:first-write"},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": true}
  },
  {
    "tool": "add_requirement",
    "arguments": {"id": "req:an-export-is-signed", "name": "An export is signed",
                  "statement": "Every export file carries the signature of the program that wrote it.",
                  "status": "accepted", "approver": "who:planner", "scheduled_for": "epoch:first-write"},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": true}
  },
  {
    "tool": "add_decision",
    "arguments": {"id": "dec:a-second-language", "name": "OPEN: whether messages come in a second language",
                  "decision": "Options, none chosen: add French messages, or stay with English only.",
                  "kind": "exploratory",
                  "no_relation_note": "Searched for language and messages: no record of the design is near."},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false}
  },
  {
    "tool": "set_decision_status",
    "arguments": {"decision_id": "dec:a-second-language", "status": "accepted", "approver": "who:planner",
                  "name": "Messages come in a second language"},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false,
                  "accepted_unscheduled": {
                    "count": 1,
                    "items": [{"item_id": "dec:a-second-language", "item_type": "Decision",
                               "name": "Messages come in a second language"}],
                    "open": [{"epoch_id": "epoch:first-write", "name": "A first write and read"}],
                    "ask": "Accepted, and scheduled for nothing. Ask the person once which open increment each goes to. To place one, send set_requirement_status (for a Requirement) or set_decision_status (for a Decision) with `status` `accepted`, the `approver` and `scheduled_for`, whichever tool accepted it; if they name none, leave it. Nothing is placed by itself, and no later reply asks again: loop_status lists it under `accepted_unscheduled` until it is placed."}}
  },
  {
    "tool": "set_decision_status",
    "arguments": {"decision_id": "dec:a-second-language", "status": "accepted", "approver": "who:planner",
                  "scheduled_for": "epoch:third"},
    "refused": "`scheduled_for` names 'epoch:third', which is no increment of this design: nothing was written. The open increments: 'epoch:first-write'."
  },
  {
    "tool": "loop_status",
    "arguments": {},
    "accepted_unscheduled": {
      "count": 1,
      "items": [{"item_id": "dec:a-second-language", "item_type": "Decision",
                 "name": "Messages come in a second language"}]}
  },
  {
    "tool": "set_decision_status",
    "arguments": {"decision_id": "dec:a-second-language", "status": "accepted", "approver": "who:planner",
                  "scheduled_for": "epoch:first-write"},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": true}
  },
  {
    "tool": "loop_status",
    "arguments": {},
    "accepted_unscheduled": {"count": 0, "items": []}
  }
]
```

The second call accepts and names no increment, so its reply asks. The third is the answer, the call the ask names:
the same call with the increment the person named. It changes no status, adds the one link, and its reply says the
write touched the increment. The fourth accepts and places in one call, and is asked nothing. The fifth records an
idea, and says in `no_relation_note` that no record near it was found. The sixth accepts the idea, gives it the name
it settles under, and is asked in the same words. The seventh names an increment the design does not hold: the whole
call is refused, and the idea stays as the sixth call left it. The first `loop_status` lists the idea, the one
record accepted and scheduled for nothing; the requirement of the second call is not on it, since the third call
placed it. After the ninth call nothing is on the list, and the field says so with a count of 0. No reply holds the
ask about drift: no three writes in a row were outside the increment. A test makes these calls on that design and
holds each answer to what is shown here.

Had the idea become the requirement instead (an EVOLVES_INTO link from `dec:a-second-language` to
`req:a-report-is-dated`), the first `loop_status` would list nothing: the requirement is accepted, so the idea is
answered for by it, and the requirement is scheduled.

On the same design with `epoch:first-write` marked arrived and no other increment planned, the second call's reply
holds no `increment`, the seventh call's refusal ends "This design holds no open increment: plan one with
plan_epoch.", and `loop_status` holds no `accepted_unscheduled`.

### Choices made in designing what accepting names, each open to the owner's objection

The requirement and the points settled on 2026-12-16 (section 9) are the owner's. These are the designer's, made on
2026-12-17 so that the step could be designed whole, and each can be changed by a word. They are numbered on from
the choices above.

52. **Four tools take the argument: the ones that accept a requirement or a decision through a tool of its own.**
    `create_node` and `create_nodes` accept on the owner's word too, and take no `scheduled_for`: their arguments
    are a record of any type, or a list of them, and an increment named once for a list would be a guess for each
    item. Their replies are asked all the same (choice 58). No other served tool accepts: `replace_text` refuses an
    edit that would settle, `receive_from_design` lands a record at `proposed`, `answer_question` closes a question
    and moves no requirement or decision, and what `import_graph` brings in is not read after the write and is on
    the report.
53. **The argument is named `scheduled_for`**, the name of the link it writes, as `plan_epoch`'s `steps` is named
    for what it holds. `epoch_id` was weighed and not taken: on `plan_epoch` and `close_increment` that name is the
    increment the call is about.
54. **A `scheduled_for` that cannot be taken refuses the whole call: a call does all it says or nothing.** It is
    this call's own argument, and a call that says "accept this into that increment" is one act: carried out by half
    it would leave a record accepted and scheduled for nothing, which is what the requirement is there to stop. The
    refusal lists the open increments. The other way was weighed: carry the accept out as sent and say in the reply
    that the increment was not taken, as `working_on` does. A `working_on` that names no open increment refuses nothing
    because it is a word of the session that the write is not about. A call without the argument is never refused for it: where reflow2 accepts
    a call, the same call is accepted here, and a test holds that for each of the four tools at every status.
55. **Only an open increment is named.** A Release, and an increment that arrived or was closed, are refused with
    words that say what is open. Scheduling for a release stays with `draw_edges`.
56. **The link's `modality` is `expected`**, and the argument has no second part to say `required`.
57. **It is taken on any call that leaves the record at `accepted`**, whether the call moved it there or found it
    there, and for a Decision whether it is an idea or not. So the answer to the ask is the accept sent again, and
    no tool of its own is needed to place an accepted record.
58. **The ask is a member of `increment`, made after the commit from the list of changes, and not a field of each
    accepting tool's reply.** One piece of code then says it for every tool that can accept, the generic writes
    included, and no handler's reply changes. On a design with no open increment the field is absent already, so
    nothing is said there with no rule of its own. What it costs is read outside the handler, and is set out above.
59. **Once is the write that accepted.** Nothing is kept in the session for it and nothing in the design. A count in
    the session's memory, beside the count of writes outside the increments, was weighed and not taken: it would ask
    again in every new session, and it would have to be told apart from the ask about drift.
60. **Newly accepted is read from the commit**: the record was made in it, or its `status` changed in it, and it
    reads `accepted` after. A status sent again as it stands is no change and asks nothing.
61. **The ask names every open increment and recommends none**, the current one included. Offering the current
    increment as the default was weighed and not taken: the requirement says nothing is guessed.
62. **An idea is a Decision whose `kind` reads `exploratory`**, the mark the brainstorm skill puts on an idea when
    it records one. A decision whose `kind` is `choice`, or is not set, is a ruling and not work for an increment:
    an acknowledged gap and a parked requirement are each recorded as an accepted decision. Asking about every
    accepted decision was weighed, and would ask on each of those. The ask and the report speak of ideas only; the
    argument itself is taken on any Decision the call leaves accepted (choice 57).
63. **Scheduled for nothing reads through what carries a record, and leaves out what is delivered.** Two narrower
    readings were weighed. "No SCHEDULED_FOR link leaves the record" lists every requirement whose plan schedules
    its capability, and every requirement delivered long ago. "A link to any moment counts" lets a record fall
    through when its increment arrived or was dropped without it.
64. **A moment still to come is a planned or deferred DesignEpoch, or a planned Release.** A deferred increment
    counts because the owner's word put the item there.
65. **A requirement the check for unsatisfied requirements leaves alone is left alone here**, by the same readings,
    and so is a record an accepted decision has withdrawn.
66. **An idea is answered for by what it became**, by the reading the check for an overtaken idea uses, so one
    intent is listed once.
67. **The report is one field at the top level of the reply, beside `open_increments`, not a count inside it.** A
    field at the top level is held by the one list of added fields, and reflow2's `open_increments` is compared
    whole.
68. **It is not counted against `clean` and adds no line to `next`, and the `markdown` form of `graph_report` holds
    nothing of it.** Each is reflow2's, and leaving a record on the list is an answer the person may give.
69. **`loop_status` shows the first ten, and `graph_report` with `include_open_increments` shows every one.** No
    argument is added for it. The `markdown` form of `graph_report` is reflow2's document and is not changed.
70. **On a design with an open increment the field is always there, with a count of 0 when nothing is listed**, so
    an absent field means a design with no open increment and never a reading that was not made.
71. **The reading honours `loop_status`'s time and says `not_computed`**, as a check that ran out of time does. It
    is outside `budget_chars`, as every added field is.
72. **The descriptions of the four tools, of `loop_status` and `graph_report`, and of `include_open_increments`,
    stay reflow2's.** The argument's own description says what it does, and the fields are named here.
73. **The skill texts' sentences are written with this step, and served with the skill texts.** They are five
    changes, in [the skill text changes](../skill-text-changes.md): capture-intent and brainstorm, where a
    requirement and an idea are accepted; plan-increments, where it tells the reader to look for work scheduled
    nowhere; and where-am-i twice, where it reads `loop_status` back. Their wording is open in the same way.
74. **A record already scheduled for one open increment, accepted with `scheduled_for` naming another, holds both
    claims.** The call writes the second link and leaves the first as it is, its `modality` included, and says
    nothing of it. That is what `schedule_for` does: it looks only at the link to the moment it is given. Refusing
    was weighed and not taken: a requirement may be work for two increments, and reflow2 lets a record be scheduled
    for more than one moment. Taking the first claim away was weighed and not taken: that is a change of the plan,
    which is made with the plan put on record first and not by an accept. Both increments then count the record, and
    `arrival_delta` on each says what became of it there.
75. **The ask names one call, the typed accept with `scheduled_for`**, for every way a record was accepted. A record
    `create_node` or `create_nodes` accepted is placed by `set_requirement_status` or `set_decision_status` sent
    with `status` `accepted`: the tool reads the record by its id, writes the status as it stands and adds the link.
    `plan_epoch` with `steps` and a `schedule_for` item of `draw_edges` place a record too and are named in this
    document; the ask names one call so that it stays one sentence.
76. **A carrier that is withdrawn carries nothing.** A requirement whose only scheduled capability an accepted
    decision has withdrawn is listed. A record an idea became answers for it in the same way only while it is not
    withdrawn. The reading asks once more for a carrier that would otherwise carry.
77. **Whether a record is withdrawn is one function, read two ways.** The reports ask the set the design keeps.
    After a write nothing may be scanned, and that set is built by a scan the first time it is asked for, so for the
    few records a write accepted the same definition is asked of each record's own links, by the function the set is
    moved forward with at each commit ([interface 14](14-derived-results.md), "The names in the code").

### Every write: what `increment` says of a function built with no requirement

Designed on 2026-12-17, with the eighth step of the increment "increments have teeth", and built with that step. The
owner's settled choice (section 9): a function marked built with no requirement behind it is named in the reply to
the write, in one line; the gap that already lists it keeps listing it; and the write is never refused. It is one
member more of the field every write's reply holds, `built_with_no_requirement`, made by the stage that makes the
field: no second field on any reply, no argument, and no change to what a handler answers.

**The words.** A function is a Capability record. It is built when its `status` reads `realized` or `verified`. A
requirement is behind it when a SATISFIES link runs from it. That is the reading of the gap check
`unmotivated_capabilities`, which `detect_gaps` runs and which names such a function in the finding
`unmotivated_capability`. The check and this member ask one function of `checks`
([detailed design 7](../detailed-design/07-checks.md), "A function built with no requirement behind it"), so what is
behind a function is read the same way by both. A link to a requirement that is dropped, or that an accepted
decision has withdrawn, is no requirement behind the function, there and here (since 2026-12-24, on the owner's word
of the day before; until then the link alone was read, as reflow2 0.105.0 reads it); one that is proposed is. It
reads the function's own links: a requirement that the function's parent satisfies is not behind the function, since
the DECOMPOSES link between the two is not followed. That is reflow2's reading, and it is as it was (choice 80). And
the check reads every function, built or not; this member names only the built ones.

**When it is there.** On a reply that holds `increment`, on a design with an open increment, when the write's list
of changes was read (`touched` is not null) and, once the write is done, at least one function reads as all of
these:

- the write changed something the reading reads of it ("Which writes say it", below);
- it is built;
- no SATISFIES link runs from it to a requirement still wanted;
- the design has not said that it is to be left alone. There are three ways, and each is one the gaps already
  read: an accepted decision has withdrawn it (an OBSOLETES link from a Decision that reads `accepted`); it is under
  an open deferral (a TemporalFact whose `fact_type` reads `deferred_derivation` names it in `subject_id`, holds no
  `valid_to`, and has no INVALIDATES link into it: the marker the adopt skill records for a system whose intent is
  recovered later); or its finding is acknowledged (`acknowledge_gaps`). `detect_gaps` leaves the first two out and
  sets the third apart from the open findings.

A refusal holds no `increment`, so it says nothing, and no write is refused for this: the handler has answered and
the commit is made before the stage reads anything. On a design with no open increment the member is never there:
not on the reply that holds `increment` only to say `not_taken` or `no_longer`, and not on any other.

| In `built_with_no_requirement` | What it holds |
|---|---|
| `count` | how many functions this write left built with no requirement behind it |
| `items` | the first ten of them in order of id, each an object with `item_id`, `item_type` (`Capability`), `name` and `status` (`realized` or `verified`). The name is cut to 76 characters as an increment's `name` is, with `name_cut`, true, beside it only when it was cut, and is left out when the record holds none |
| `not_shown` | present only when above zero: how many of them `items` leaves out |
| `line` | the sentence below |

In `line`, word for word:

```text
Built, with no requirement behind it: no SATISFIES link runs from it. Ask the person which need each one serves, or whether it should go. Draw the link with a `satisfies` item of draw_edges, after add_requirement when the design lacks the need; write no requirement from the function's own description. The write was made as sent.
```

- **The line is one fixed sentence** of 330 characters, the same for one function and for many, whichever tool
  wrote. Every tool it names is served today, and `satisfies` is named as an item of `draw_edges`, which is how
  flo2-core draws that link (section 8): the item takes `from_id`, the function, and `to_id`, the requirement. A
  unit test holds the sentence to the words above, as the other sentences of `increment` are held, and holds that
  the tools it names are served; and the test that no served text names a tool that is not served reads it as it
  reads every other string (rule 7).
- **What to do is the person's answer, and the line says both answers.** A function that serves a need gets its
  link, and the need is recorded first when the design does not hold it. A function that serves none is one to take
  out of the design, which is the person's to say. The line warns against the one wrong move, which the
  detect-and-ask skill warns against too: writing a requirement out of the function's own description, so that the
  link exists and says nothing.
- **The write is never refused.** A write reflow2 accepts is accepted, with the line or without it: the member is
  made after the handler has answered and the commit is on disk, by a stage that writes nothing. A test
  holds it for each tool that can leave a function so: the reply made through the call path is the reply made with
  that stage left out and the one field more, and the design is the same design either way.
- **The gap keeps listing it.** `detect_gaps` answers as it did, in reflow2's words, and the function stays in its
  list until its link is drawn or the design says to leave it alone. The check is silent on a design that holds no
  Requirement record at all, as reflow2's is, and lists every such function from the first requirement on. The line
  is said on that design too. The line does not say where the function is listed: it is one line, and it is true
  whether the design holds a requirement or not.
- **It is said by the write, and nothing is kept for it.** Nothing is counted and the session holds nothing. A later
  write that changes nothing the reading reads of the function says nothing of it: an edit of its description, a
  link drawn to another record, a status sent again as it stands, which moves no status. A function moved from
  `realized` to `verified` with still nothing behind it is marked built again, and is named again.
- **It is not the ask about drift.** `ask`, at the top of `increment`, comes after three writes in a row outside
  every open increment. A write that marks a function built is counted there like any other write, so one reply can
  hold both.
- **A write whose changes are not read says nothing**: `import_graph`, and a write of more than 10,000 changes.
  `touched` is null there. `detect_gaps` lists what such a write left, as it lists every function of the design.
- **Nothing is stored for it**, as nothing is for the field: a design written with the stage in the call path and
  one written by the same calls with the stage left out are the same design, with the same export.
- **Its size.** About 390 characters with the line and before any function, and about 110 more for each function it
  names when its id and its name are as long as the example's, ten at most. It is outside the size `budget_chars`
  holds a reply to, as the field is.

**Which writes say it.** The reading is of the write's list of changes and not of the tool, as the reading of
`touched` is, so a tool served later is read the same way and no handler knows of the line. A function is looked at
when the list shows that the write changed something the reading reads of it:

| What the list of changes shows | The function looked at | Which served writes that is |
|---|---|---|
| a Capability record made, or one whose `status` changed | that record | the write that marks a function built: `set_capability_status`; `add_capability`, making a function with a `status` or sent again with one; `create_node` and `create_nodes`; and `replace_text` on `status`, which the schema lets move from one allowed value to another |
| a SATISFIES link deleted | the record at its `from` end | the write that takes the requirement out from behind a function: `delete_edge`; `delete_node` of the requirement, whose links go with it and are in the list; and `add_capability` with `replaces`, which moves the replaced function's SATISFIES links to the new one |
| a Requirement whose `status` changed and reads `dropped`; an OBSOLETES link drawn to a requirement by an accepted decision; a Decision whose `status` changed to `accepted` and whose OBSOLETES links end at one | each record a SATISFIES link runs from into that requirement | the write that leaves a requirement wanted by nobody (since 2026-12-24) |
| an OBSOLETES link deleted, or a Decision whose `status` changed | the record at the link's `to` end; each record the decision's OBSOLETES links end at | the write that takes a withdrawal back: the link or the deciding record deleted, or the decision moved away from `accepted` |
| a HAS_TEMPORAL_FACT link deleted; a TemporalFact whose `valid_to` or `fact_type` changed; an INVALIDATES link drawn | the record at the link's `from` end; the record the fact names in `subject_id`; the record that the fact at the link's `to` end names in `subject_id` | the write that ends a deferral: the marker deleted or pointed at another record, closed with a `valid_to`, or invalidated by a link drawn to it |
| an OBSOLETES link drawn by an accepted decision to a deferral marker or to an acknowledgement, or a Decision whose `status` changed to `accepted` and whose OBSOLETES links end at one | the record the marker names in `subject_id`; each record the acknowledgement governs and whose finding it acknowledges | the write that withdraws what set a function aside (since 2026-12-24) |
| an OBSOLETES link deleted, or a Decision whose `status` changed, and the record at the link's `to` end stands again | the record named in `subject_id` by each fact that record INVALIDATES | the write that brings back what had ended a deferral (since 2026-12-24) |
| a Decision whose `status` changed and whose id is an acknowledgement's; a GOVERNED_BY link deleted that ran from a record to the decision acknowledging that record's finding | each record that decision governs and whose finding it acknowledges; the record at the link's `from` end | the write that takes an acknowledgement back: the acknowledging decision moved away from `accepted`, or deleted, its links going first |

Each function looked at is then read as "When it is there" says, and one that is not built, has a requirement
behind it or is left alone is not named. So:

- marking a function built that has a requirement behind it says nothing, and so does every write to a function
  that is `planned` or `in_progress`;
- deleting one of two SATISFIES links says nothing, and deleting the last one names the function;
- deleting a requirement names every built function that requirement alone stood behind, the first ten of them
  with the count;
- a requirement that is dropped, or withdrawn by an accepted decision, keeps its links and is behind nothing any
  more, so the write that drops or withdraws it names every built function that has no other, as `detect_gaps` lists
  them (choice 80);
- a function replaced with `replaces` keeps its stored status and loses its links, and replacing does not withdraw
  it, so the reply names the replaced function, beside what the tool's own `standing` says of it;
- a function made built in the same call that draws its link (`add_capability` with `status` and `satisfies`) has
  the requirement behind it when it is read, and nothing is said.

**Where the line and the gap read apart.** They are made with one function for what is behind a function, one for
what an open deferral is, one for what withdraws a record and one for the finding's id, and a test holds the two
together id for id. One case is outside that, and it is stated here as it is: a deferral marker whose stored
`subject_id` has spaces around the id of a function. The gap reads `subject_id` with the spaces taken off, as
reflow2 does, and leaves that function out. The line finds a function's markers by asking the index for the id as it
is stored, does not find that marker, and names the function. A served write stores such a value only where the
design holds a record whose own id is written with those spaces: `subject_id` must name a record, and a write whose
value names none is refused. An import keeps the value whatever it names, and its reply lists one that names no
record in `dangling_node_refs`. Finding such a marker from the function's side takes reading every marker of the
design, which a reading after a write does not do ([interface 7](07-a-tool.md), rule 10); and the link the store
keeps to a marker runs from the record the stored value names, when it names one, and never from the function, so
asking by that link finds no more. A function whose own id has a space at either end is read alike by both: the gap
never holds such an id as deferred, and neither does the line.

**What it reads, and what it costs**, in the asks the graph offers
([detailed design 12](../detailed-design/12-callpath.md), "Stage 12", has the table beside the stage's other reads):

| When | What more the stage reads |
|---|---|
| The design holds no open increment | nothing: the reading is not made |
| The list shows none of the entries above | nothing: the list is in hand. That is every write that makes no function, moves no function's status, deletes no SATISFIES, OBSOLETES or HAS_TEMPORAL_FACT link and no link to an acknowledgement, moves no decision's status and no requirement's, changes no deferral marker and draws no INVALIDATES or OBSOLETES link |
| For each function looked at | its record, by its id: one read. A record that is no Capability, or is not built, is read no further |
| It is built | the SATISFIES links out of it, until one ends at a requirement that is wanted: for each, one narrow ask for the OBSOLETES links into the requirement, with the record at the other end of each, and one ask of the index whether it is `dropped`. With one wanted it is read no further |
| None is found | one narrow ask for the OBSOLETES links into it and the record at the other end of each; one ask of the index for the TemporalFact records whose `subject_id` is its id, and for each that is an open marker one narrow ask for the INVALIDATES links into it, whether each comes from a record that was withdrawn, and one more for the OBSOLETES links into the marker; and one record by its id, the acknowledgement of its finding, with one narrow ask for the OBSOLETES links into it when it is there |
| For each Decision whose `status` the write changed | one narrow ask for the OBSOLETES links out of it, and for each record one ends at whether it is withdrawn, and the SATISFIES links into one that is; and, when its id is an acknowledgement's, one narrow ask for the GOVERNED_BY links into it |
| For each Requirement whose `status` the write changed, and each OBSOLETES link it drew | whether the requirement is dropped, or withdrawn; and only when it is, the SATISFIES links into it |
| For each TemporalFact whose `valid_to` or `fact_type` the write changed, and each INVALIDATES link it drew | one record by its id, the marker, to read its `subject_id` |

So marking one function built costs the write one record and one narrow ask when a requirement is behind it, and one
record, two narrow asks, one ask of the index and one more record when none is; a write that names no function costs
nothing. The reads grow with what the write itself named, and never with the size of the design. Nothing is scanned:
withdrawn is asked of the function's own links and not of the kept set, a deferral is asked of the index by the
function's id and not by reading every marker, and whether the design holds a requirement is not read at all. The
bound on what a call reads outside its handler stays at 48 stored items (`reads_do_not_grow.rs`): the call that
stands highest there, `replace_text` at 40, edits the statement of a record that is no function and reads nothing
more. The same test makes four calls more with this step, each at 1,000 and at 10,000 records: a function marked
built with a requirement behind it, the last SATISFIES link deleted from behind it, the same function marked built
again with none, and a function made built with `add_capability`. Measured on 2026-12-17, the same at both sizes:
they read 39, 30, 37 and 31 stored items outside the handler, and 43, 31, 41 and 31 in all. That is three more than
before the step for the first, the function's record and the link found, and one more for each of the others, the
function's record, since an ask that finds nothing reads no stored item. None of the other 94 calls the test makes
reads more than before the step. In time, measured the same day with a release build on a made-up design of 9,636
records: a function made built with no requirement named is answered in 0.026 to 0.031 s, where it took 0.025 to
0.029 s before the step ([detailed design 7](../detailed-design/07-checks.md) has the runs).

**A worked example.** The design is the one the worked example of `plan_epoch` left: `epoch:first-write` is open,
holds four steps, none delivered, and one of them is the requirement `req:nothing-is-lost`. One session makes five
writes and says nothing with `working_on`. Each entry is a call and the `increment` its reply holds; the rest of
each reply is the tool's own, as reflow2 gives it.

```json
[
  {
    "tool": "add_capability",
    "arguments": {"id": "cap:a-write-is-flushed", "name": "A write is flushed",
                  "description": "Flushes each write to disk before the call is answered.",
                  "status": "realized"},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false,
                  "built_with_no_requirement": {
                    "count": 1,
                    "items": [{"item_id": "cap:a-write-is-flushed", "item_type": "Capability",
                               "name": "A write is flushed", "status": "realized"}],
                    "line": "Built, with no requirement behind it: no SATISFIES link runs from it. Ask the person which need each one serves, or whether it should go. Draw the link with a `satisfies` item of draw_edges, after add_requirement when the design lacks the need; write no requirement from the function's own description. The write was made as sent."}}
  },
  {
    "tool": "draw_edges",
    "arguments": {"edges": [{"tool": "satisfies",
                             "arguments": {"from_id": "cap:a-write-is-flushed", "to_id": "req:nothing-is-lost"}}]},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": true}
  },
  {
    "tool": "set_capability_status",
    "arguments": {"capability_id": "cap:a-write-is-flushed", "status": "verified"},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": true}
  },
  {
    "tool": "delete_edge",
    "arguments": {"edge_type": "SATISFIES", "from_id": "cap:a-write-is-flushed", "to_id": "req:nothing-is-lost"},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": true,
                  "built_with_no_requirement": {
                    "count": 1,
                    "items": [{"item_id": "cap:a-write-is-flushed", "item_type": "Capability",
                               "name": "A write is flushed", "status": "verified"}],
                    "line": "Built, with no requirement behind it: no SATISFIES link runs from it. Ask the person which need each one serves, or whether it should go. Draw the link with a `satisfies` item of draw_edges, after add_requirement when the design lacks the need; write no requirement from the function's own description. The write was made as sent."}}
  },
  {
    "tool": "add_capability",
    "arguments": {"id": "cap:a-list-is-paged", "name": "A list is paged",
                  "description": "Answers a long list a page at a time."},
    "increment": {"epoch_id": "epoch:first-write", "name": "A first write and read", "by": "worked_out",
                  "touched": false}
  }
]
```

The first call records a function that is already built and names no requirement. It is made as sent, and its reply
names the function and says what to do. The second is the person's answer: the function serves the requirement that
nothing is lost, so the link is drawn with a `satisfies` item of `draw_edges`. That requirement is a step of the
increment, so the write touches the increment; the list of changes shows a link drawn and none deleted, no function
is looked at, and the reply holds no member. The third marks the function `verified`: it is looked at, the link is
found, and nothing is said. The fourth takes the link off again. No tool refuses that, and the reply names the
function once more, now `verified` with nothing behind it. The fifth records a function with no `status`, which
lands `planned`: it has no requirement either, and it is not built, so the reply says nothing of it. `detect_gaps`
asked after the fifth call names both functions in findings `unmotivated_capability`, as reflow2 does on the same
design, and with them the three functions the design started with, which satisfy no requirement either: the gap
reads every function, built or not, and the line is said for a built one by the write that leaves it so.

No reply here holds `ask`: the first and the fifth write touch no open increment, and the three between them touch
one, so no count reaches three.

### Choices made in designing what a write says of a built function, each open to the owner's objection

The settled choice of 2026-12-16 (section 9) is the owner's. These are the designer's, made on 2026-12-17 so that
the step could be designed whole, and each can be changed by a word. They are numbered from 78: the choices of the
increment's seventh step are 52 to 77.

78. **The line is one member of `increment`, named `built_with_no_requirement`.** It is no field of its own and no
    hint. So it holds what the owner settled for the whole increment with no rule of its own: on a design with no
    open increment the field is absent and the line with it, as `change_touches` is and as `increments_reached` and
    `current_increment` are on their tools. A field of its own on every design's replies was weighed: it would say
    the line on a design that plans nothing, at the price of a field on the replies of designs with no increment,
    which the settled rule excludes. The settled rule was followed.
79. **Built is `realized` or `verified`**, the two values the other checks read as built. `in_progress` and
    `planned` are not built, and a function with no stored status is not.
80. **"Behind it" is the gap's reading as it stands, and one function says it for both.** Any SATISFIES link out of
    the function is a requirement behind it, whatever the link ends at and whatever that record's status, and a
    requirement the function's parent satisfies is not behind the function. Reading what the link ends at, and
    following DECOMPOSES to the parent, were weighed. The gap is the net behind the line, so the gap would have to
    read them first, and that changes what `detect_gaps` answers against reflow2 0.105.0. They are one choice, and
    it is the owner's. This step is built to the reading reflow2 has, in the one function the gap and the line both
    ask, so a change there changes the finding and the line together and nothing built here is undone by it.
    **Half of it is answered by the owner's word of 2026-12-23**, that what an accepted decision has withdrawn no
    longer counts, in every report and check alike, and that a dropped requirement reads as a withdrawn one: since
    2026-12-24 a link to either is no requirement behind the function, in the gap and in the line. The other half,
    following DECOMPOSES to the parent, is as it was, and the owner's.
81. **The line is said by the write that leaves the function so, whichever tool that is.** Five served tools can
    mark a function built in a write whose changes are read, three of them generic. The reading is of the list of
    changes, so none of them is named in the code and a tool served later is covered.
82. **The write that takes the requirement out from behind a built function says it too**: the last SATISFIES link
    deleted, the requirement deleted, the function replaced. Said on the marking alone, a function could be marked
    built with a requirement behind it and lose it one call later with nothing said.
83. **So does the write that takes back what set the function aside**: a withdrawal taken back, a deferral ended, an
    acknowledgement taken back. With that write the function comes back into the gap's open list, built and with
    nothing behind it, and the line says so then. It costs one narrow ask for each decision whose status a write
    moves, one more when that decision is an acknowledgement, and one record for each deferral marker a write
    changes, and nothing on any other write.
84. **A function the design says to leave alone is not named**: withdrawn, under an open deferral, or with its
    finding acknowledged. The first two are the gap's own reading. The third is the owner's word that the finding is
    fine, which `detect_gaps` sets apart from the open findings, and a line that repeated the finding on each later
    write would not respect it.
85. **The line is said whatever the design's number of requirements.** The check answers nothing on a design that
    holds no Requirement record, which keeps a design that records no intent yet from one finding for each function.
    A write is one function, not a flood, and a function built on a design with a plan and no requirement at all is
    the case the line is for. The sentence does not say when the gap lists the function; this part does. So the line
    is true on both designs, and the stage reads nothing to choose between two sentences.
86. **It is said again when a function is marked built again, and by no other later write.** Nothing is counted and
    nothing is remembered. A line said once for each function for all time would need something stored, and the
    increment stores nothing.
87. **A replaced function is named.** `add_capability` with `replaces` leaves the old function with its stored
    status and no links, and the gap lists it from then on. The reply says so at the write that did it.
88. **One fixed sentence of 330 characters, that asks the person.** The owner asked for one line. In this order it
    holds the fact; the ask, with both answers; the call that draws the link, and the call that records the need
    first when the design lacks it; the warning against writing a requirement from the function's own description;
    and that the write was made as sent. It names no finding and no report: where the function is listed is said in
    this part and in the skill texts.
89. **An item is its id, its type, its name and its status; the first ten are shown, with the count.** A write that
    deletes a requirement many functions rest on names ten and counts the rest.
90. **The member is shaped so that another line about a function can sit beside it.** The increment "a change leaves
    something owed" is to say, in the reply to the write, that a function was added with no module to deliver it.
    That is a second member of `increment` beside this one, with the same four members (`count`, `items`,
    `not_shown`, `line`), made by the same unit of `tools` from the same list of changes, and its reading a second
    function beside this one in `checks`. Nothing of it is built with this step.
91. **A write whose list of changes is not read says nothing**, as it says nothing of what it touched (choice 11):
    `import_graph`, and a write of more than 10,000 changes.
92. **A failure of the reading is said in `not_read`**, the member and the sentence the field already holds for a
    reading that failed after the commit. That was read from the code before this was written: the function that
    makes the field says every failure of the stage in that one sentence, and this reading fails through it. The
    write stands.
93. **The descriptions of the tools that mark a function built stay reflow2's**, as `propagate_from`'s and
    `what_next`'s did (choices 35 and 50): the member is named here.
94. **The skill texts' sentences are written with this step, and served with the skill texts.** They are five
    changes, in [the skill text changes](../skill-text-changes.md): where the instructions and the adopt skill tell
    how to mark what is built, where detect-and-ask tells how to move an understated status, and where
    capture-intent and revise-design tell what replacing leaves. Their wording is open in the same way.
95. **A function's deferral is asked of the index, by the function's id as it is stored.** It is the one ask that
    finds a function's markers without reading every marker. Asking by the link the store keeps from a function to
    its marker was weighed against it, for the one case where the line and the gap read apart: it costs the same and
    finds no more, since the store draws that link from the record the stored value names and from no other.

### `snapshot_before_change`: the argument `rationale`

Added on 2026-12-23, on the owner's word. A change is recorded before it is made, and that is when its reason is
known; reflow2's tool takes none, so the reason was written by a second call or by nobody. The name, the property and
the meaning are `add_change_event`'s. A call that leaves it out, or sends null, writes nothing for it: no words stand
in for the ones nobody said, nothing is worked out from `change_type`, and a change event that is already there keeps
the reason it holds. Its published description, word for word:

```json
"rationale": {
  "default": null,
  "description": "WHY the change is made: the reasoning, the lesson, what guards against it happening again. Kept on the ChangeEvent as its `rationale`, as add_change_event keeps it. OPTIONAL, and leaving it out is a true answer: absent means nobody said, nothing is written in its place, and it is never inferred from `change_type`. A ChangeEvent that is already there keeps the one it holds when this is left out. flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["string", "null"]
}
```

The reply is reflow2's: `current` shows the reason among the event's properties. It holds one field more,
`absorbed_markup`, in one case: `rationale` did not arrive and `name` holds what looks like its opening, so the call
malformed its own markup. The field is `add_change_event`'s, word for word, and nothing is refused for it. Held by the
unit tests of `kinds`' `change_event.rs`, and with the recorded replies by `crates/tools/tests/the_faults_not_copied.rs`.

### `import_graph`: the reply field `prior_state_preserved`

Added on 2026-12-23, on the owner's word: an import keeps what it replaces, as every other write does
([interface 11](11-the-import-and-export-file.md), section 4, rule 11).

| Member | What it holds |
|---|---|
| `count` | how many records the design held had something replaced or removed, and what they held is kept |
| `nodes` | the first 10 of them, in the document's order, each with `node_id` and `preserved_in`, the snapshots that hold what it held: one that holds it whole, or, when snapshots already there hold every value replaced between them, those |
| `nodes_not_shown` | how many more; absent when all are shown |
| `not_preserved`, `not_preserved_nodes` | how many records' content could not be kept, and the first 10, each with `why`. An import stands there as any write does. Absent when every one is kept: since 2026-12-28 there is no limit to how many versions of one record writes keep |
| `note` | what it means and how to read one back, one paragraph |

It is on the reply of an import and of a check, whose note says "would", and absent when nothing was replaced. Its size
does not grow with the document.

### `export_graph`: the argument `words_and_answer_stamps`

Added on 2026-12-17, with the first step of the increment "a change leaves something owed". flo2-core keeps two
times beside each record that reflow2 0.105.0 does not: when its words last changed and when it last answered
([interface 3](03-read-view-and-write-batch.md), rule 9). A copy of a design that is to be read back by flo2-core
has to carry them, or what was owed in the design is owed by nothing in the copy. A file that reflow2 is to read
must not:
reflow2 0.105.0 imports such a file with no fault, keeps the two as properties the schema does not declare, shows
them in `get_node` and writes them into its own exports (measured 2026-12-17;
[interface 11](11-the-import-and-export-file.md), section 7). So they ride only when asked for by name.

| The call gives | The export |
|---|---|
| neither `stamps` nor `words_and_answer_stamps` | no time: reflow2's export, byte for byte |
| `stamps` | each record's created and changed time: reflow2's export with `stamps`, byte for byte, whatever other times the records hold |
| `stamps` and `words_and_answer_stamps` | those two, and on each record that holds it the time its words last changed (`server_words_changed_at`) and the time it last answered (`server_answered_at`), inside the record's properties and inside the content hash |
| `words_and_answer_stamps` without `stamps` | as with neither: the argument is read only with `stamps` |

Given without `stamps` it is not refused. The tool's other arguments treat each other so: `overwrite` and
`accept_divergence` are read only with `path`, and given without it they do nothing, in reflow2 and here. A
`false` and a null are the argument left out. The reply has no field more: with a `path` it is the receipt
reflow2 gives, and without one it is the document. `import_graph` takes no argument for it: a file that carries
the two names brings the times back, and a file that does not brings none
([interface 11](11-the-import-and-export-file.md), section 4, rule 9). Its published description, word for word:

```json
"words_and_answer_stamps": {
  "default": null,
  "description": "WITH `stamps`, ALSO CARRY THE TWO STAMPS reflow2 DOES NOT KEEP: when each node's words (its full-text fields) last changed, and when it last answered (a file's checksum accepted, a check's run recorded), as `server_words_changed_at` and `server_answered_at` beside the two `stamps` carries, on each node that holds them. For a backup or a move that flo2-core reads back: `import_graph` here restores them as stamps. Off by default, so an export with `stamps` alone is the file reflow2 0.105.0 writes; reflow2 reading a file made with this would keep the two as ordinary properties. It has meaning only with `stamps`: given without it, nothing more is carried. flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["boolean", "null"]
}
```

It is held as every added argument is: one row of `ADDED` in `tools`, read by the handler, with its description
checked against this section by `crates/tools/tests/added_one_place.rs`. A test of the handler holds the four
rows of the table above and the import of both files (`crates/tools/tests/exchange_handlers.rs`), and two tests
of `exchange` hold that an export without the argument has the content hash main gave the same records before
the times were kept, with `stamps` and without (`crates/exchange/tests/interface_11.rs`).

### `get_node`: the argument `last_written`

Added on 2027-01-01, on the owner's choice, with the increment "the rules of the two templates not yet met". Every write is made for
somebody and mostly through an agent, and until then that was kept on an author link, which says who a record is credited to, and on
a move of its status. Who changed a record's words last, or drew a link, could not be asked. flo2-core keeps it beside every
record and link ([interface 3](03-read-view-and-write-batch.md), rule 15), and this argument shows it.

With `last_written` true the reply's `node` holds a member `last_written` beside its `properties`, and so does each link that
`include_edges` lists:

| Member | Holds |
|---|---|
| `for` | the person the last change was for, or "unknown" where nobody was named |
| `through` | the agent it went through, or "unknown"; an agent that writes in its own name is that agent |
| `brought_in` | true where an imported file said it and it was not seen here; absent otherwise |

- **It is the last write that changed it**, by whatever tool, and a write that changes nothing is none. It is not who decided or
  who wrote the record first: the author link says that.
- **"unknown" is an answer.** It is what a record says that was written before 2027-01-01, or for nobody named, or changed since by
  an earlier flo2-core.
- It is outside every budget, as `who_acted` is, and the rest of the reply is what it is without the argument. Left out, false or
  null, nothing is said and nothing more is read. Where there is no such record there is no such member.

Its published description, word for word:

```json
"last_written": {
  "default": null,
  "description": "ALSO SAY WHO THE NODE WAS LAST WRITTEN FOR, and through which agent: `last_written`, `{for, through}`, beside its properties, and beside those of each edge `include_edges` lists. `unknown` where nobody was named; `brought_in` where an imported file said it. The last write that changed it, whatever tool made it: who a claim or a decision is credited to is its AUTHORED_BY edge. flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["boolean", "null"]
}
```

It is held as every added argument is (`crates/tools/tests/added_one_place.rs`). `crates/host/tests/a_status_says_how_it_moved.rs`
holds it through the program's own stages, a design moved by an export and an import included.

### `export_graph`: the argument `last_written`

Added on 2027-01-01 with the one above, so that a design that is moved or kept keeps who wrote it. With it true, each record and link
somebody is known for carries `last_written`, `{for, through}`, beside its properties ([interface 11](11-the-import-and-export-file.md),
section 3, rule 4); one nobody is known for carries nothing. It stands alone: it needs no `stamps`. The content hash is the one
the export has without it. `import_graph` takes no argument for it: it keeps what a file says, marked as brought in. Its
published description, word for word:

```json
"last_written": {
  "default": null,
  "description": "ALSO CARRY WHO EACH NODE AND EDGE WAS LAST WRITTEN FOR, and through which agent, as `last_written` beside its properties, where that is known. For a backup or a move that flo2-core reads back: `import_graph` here keeps it, marked as brought in. It names people, so leave it out of a file others will read. Outside `content_hash`, which stays the same, and left out by a program that does not know it. flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["boolean", "null"]
}
```

### `export_graph`: the argument `format`

Added on 2027-01-01, with step 2 of the increment "a design goes to and from SysML, and is shown by concern". SysML is the
language many engineers write a system in. With `format` `sysml` the reply holds the design as text of its second version, and
what the text does not hold; [interface 20](20-a-design-in-sysml.md) says which record and link becomes what.

| Member | Holds |
|---|---|
| `sysml` | the text, when no `path` was given |
| `path`, `bytes`, `wrote` | the file, when one was: where it is, its size, and `created`, `changed` or `unchanged` |
| `report` | `records` and `links`, each with how many the design holds (`held`), how many the text holds (`written`) and the rest by type and reason (`left_out`); `fields_left_out`; `in_another_form`; and `words_that_name_a_person`, null where no record's words name one |

- **It is a hand-over.** `import_graph` does not read the text, and the reply holds no content hash.
- **People's records are not in it.** The words of the records are, and the report says which of them name somebody.
- `path` and `overwrite` are as they are for the JSON document: refused where a design is served for others, and a file there is
  replaced only with `overwrite`. **A file that holds a design's own export is not replaced, whatever the call says.**
- `stamps`, `words_and_answer_stamps`, `last_written` and `accept_divergence` are about the JSON document, and a call that sets one
  of them true with `format` `sysml` is refused.
- A flo2-core built without the module `sysml` refuses the call, and says so.
- `unanswered_left_out` is not on this reply.

Its published description, word for word:

```json
"format": {
  "default": null,
  "description": "`sysml`: THE DESIGN AS SysML VERSION 2 TEXT, to hand to somebody who works in that language, with a `report` of everything left out or written in another form. Tell the person what it says. A hand-over and not a backup: `import_graph` does not read it. People's records stay out; the words of a record may still name somebody, and the report says which. With `path` the text goes to that file. Left out or `json`, the design's own document. flo2-core's own: reflow2 0.105.0 does not take it.",
  "enum": ["json", "sysml", null],
  "type": ["string", "null"]
}
```

### `acknowledge_gaps`: the reply field `recorded_answers`

Added on 2026-12-17, with step 2 of the increment "a change leaves something owed". When the words of a
requirement, an accepted decision or an interface change, the files and checks behind it stand unanswered until
each answers: a file by a checksum accepted, a check by a run recorded
([interface 6](06-a-check.md), section 3). Two more answers are a person's, given in words:

| The answer | What it clears | The id it is given under |
|---|---|---|
| "looked at, no change needed" | one item behind one source | the item's: made from the source, the item and the time the source's words last changed |
| "wording only" | every item behind one source | the source's: made from the source and the time its words last changed |

Both are given through `acknowledge_gaps`, which takes no argument more. The id is the answer: the reading of
what stands unanswered carries both ids on its rows, each `gap:` and 16 hex digits as a finding's id is, and
the caller hands one back as `gap_id` with a reason. Step 3 of the increment puts the rows in a write's reply,
and step 4 in the gap list and the loop's reading (the field `unanswered`, below); `checks`' two functions make
the ids (interface 6, section 10).

**What a caller sends.** For one item, both records are named, so that the acknowledgement is reached from
each; for a whole change, the source:

```json
{
  "gaps": [
    {
      "gap_id": "gap:5d0c1e8a2b7f4a31",
      "affected_ids": ["art:frame", "req:hive"],
      "reason": "Looked at, no change needed: the frame is as the requirement now says.",
      "approver": "who:keeper"
    },
    {
      "gap_id": "gap:9a3b6c2d1e0f7a58",
      "affected_ids": ["req:honey"],
      "reason": "Wording only: the sentence was made shorter and asks for nothing new.",
      "approver": "who:keeper"
    }
  ]
}
```

Since 2026-12-23 one more answer is kept the same way: that the functions of a requirement, each a part of it, are all
of it together (`delivery_standing`, below). It is given under the row's `together_gap_id`, and its row in
`recorded_answers` holds `decision_id`, `requirement_id` and `together_all_of_it`, the functions it was said of.

Since 2026-12-28 so is one more: that a function is still planned, though a part it is allocated to is built and checked
(`whether_built` of `delivery_standing`, below). It is given under the row's `still_planned_gap_id`, with the function in
`affected_ids`, and its row in `recorded_answers` holds `decision_id`, `capability_id` and `still_planned`. The id is made of
the function and of the parts that are built or checked, so another such part makes another id, and it is asked again.

Since 2026-12-27 so is one more: that a design of a hub belongs to nothing (`stands_to_others`, below). It is given in the
hub's own design under the row's `answer_under`, with the design's id in `affected_ids`; its row in `recorded_answers` holds
`decision_id`, `design` and `belongs_to_nothing`. And since 2026-12-28 that no part here is a design that is a part of this one
(`not_tied` of the same field): under that row's `answer_under`, in this design, and its row holds `no_part_is_it`.
Since 2026-12-30 so is one more: that a part given many functions is right as one box (`one_box`, below). It is given under the
row's `answer_under`, with the part's id in `affected_ids`; its row holds `decision_id`, `component_id` and `one_box_is_right`.
And that work of a function is meant to sit in a part it is not given to (`work_elsewhere`, below): under that part's
`answer_under`, with the function and the part in `affected_ids`; its row holds `decision_id`, `capability_id` and
`meant_to_be_in`, the part.
Since 2026-12-31 so is one more: that a number a decision states needs no origin, or whose word it is
(`numbers_with_no_origin`, below). It is given under that number's `answer_under`, with the decision's id in
`affected_ids`; its row holds `decision_id`, `of_decision`, `number` and `origin_is_answered`.
And two of requirements (`not_said_of_requirements`, below): that one needs no more said of its source, its reason, its check,
its need or, since 2027-01-01, its origin, given under the id beside that word with the requirement in `affected_ids`, whose row holds `decision_id`,
`requirement_id` and `needs_none`, the word; and that the design has no need of its own to state, whose row holds `decision_id`
and `states_no_need`.
And that a record stands without a belief that is true no longer (`rests_on_what_ended`, below): under its `answer_under`, with
the record and the belief in `affected_ids`; its row holds `decision_id`, `node_id` and `stands_without`, the belief.
Two more of risks (`risks`, below): that a record still stands after a risk that threatened it happened, whose row is that of a
belief with the risk in its place; and that a risk is taken as it stands, given under the id beside what it lacks with the risk in
`affected_ids`, whose row holds `decision_id`, `risk_id` and `needs_none`, the word, or, for an increment, with both in
`affected_ids`, whose row holds `taken_into`, the increment.

**What is written** is what reflow2 0.105.0 writes for any acknowledgement, and nothing else: the accepted
decision `decision:ack:` and the id's 16 digits, with reflow2's fixed words and the reason; a GOVERNED_BY link
to it from each record named that the design holds; and the approver's signature. No time is marked on the item
and no property is written on it or on the source. The reading looks the decision up, by the id it would make
for the item as the source's words now stand, and leaves the item out while the decision reads `accepted`.

**What the reply says.** The reply is the tool's reply, and when at least one acknowledgement of the call is
such an answer it holds `recorded_answers` at its top, one row for each, in the order of the call:

```json
"recorded_answers": [
  {
    "decision_id": "decision:ack:5d0c1e8a2b7f4a31",
    "source": "req:hive",
    "item": "art:frame",
    "words_changed_at": "2026-12-17T09:00:10.000000Z"
  },
  {
    "decision_id": "decision:ack:9a3b6c2d1e0f7a58",
    "source": "req:honey",
    "all": true,
    "words_changed_at": "2026-12-17T09:00:12.000000Z"
  }
]
```

| Member | What it holds |
|---|---|
| `decision_id` | the decision that records the answer, as in the row of `items` for the same acknowledgement |
| `source` | the requirement, decision or interface the answer was given behind |
| `item` | the one file or check it answers for; left out for "wording only" |
| `all` | `true` for "wording only", which answers for every item behind the source; left out for one item |
| `words_changed_at` | when the source's words last changed: the words the answer holds for |

**The rules.**

1. *An acknowledgement is an answer when its id is the one made for the source as its words now stand, and the
   source is among `affected_ids`*: the source's own id for "wording only", or its id for another record among
   `affected_ids` as the item. The source must stand as one: a requirement that is not dropped, a decision that
   is accepted, an interface.
2. *Every other acknowledgement is as it was.* A reply with no such answer holds no `recorded_answers`, so it is
   reflow2's reply, and its writes are reflow2's. A call that only checks holds none, and neither does a refusal.
3. *An answer holds for the words it was given on.* The time the words last changed is in the id. When the words
   change again the reading makes another id and finds no decision under it, so everything behind the source
   stands unanswered again. Nothing is deleted: the decision that recorded the earlier answer stays, as history.
   An id made for earlier words, handed in afterwards, is acknowledged as any id is, clears nothing, and gets no
   row: the missing row is how a caller sees it.
4. *"Wording only" covers every item behind the source until its words next change, a file drawn behind it
   afterwards included.*
5. *"Looked at" clears the item behind that source only.* The same file behind a second source whose words
   changed still stands unanswered there.
6. *The same answer given twice still clears.* It rewrites the one decision, as acknowledging any finding again
   does.
7. *An answer with no approver clears*, and the reply carries the note about nobody's name as for any
   acknowledgement that names none.
8. *A decision that recorded an answer and is no longer accepted stops clearing.*
9. *An acknowledging decision is never itself a source*, though it is an accepted decision that governs the
   records it names: the reading tells one by its id before it reads anything.

**What it reads.** The handler reads, after its writes and for each acknowledgement, the times of each record
among its `affected_ids` and the record of one that proves a source told apart by its status. That follows the
call's own list and never the design. The reading of what stands unanswered then reads one record for each
source with something to list and one for each item that would be listed
([detailed design 7](../detailed-design/07-checks.md), "Two answers given in words").

**How it is held.** One row of `fields` in `crates/tools/tests/shared/added.json`, and the row of the table "The
additions" above; the comparison of the tool beside reflow2's replies takes the field off by name
(`crates/tools/tests/reflow2_gaps.rs`). `crates/tools/tests/answers_in_words.rs` holds the rules on a real
design, through the served tool.

### Every write: the reply field `left_unanswered`

Built on 2026-12-17, with step 3 of the increment "a change leaves something owed". When a write changes the
words of a requirement, an accepted decision or an interface, the files and checks behind it on the direct thread
stand unanswered until each answers ([interface 6](06-a-check.md), section 3). The write's reply says which, in one
field, so the caller learns what the change left owed in the call that made the change. It is the second field on
every write's reply, beside `increment`, and its row is in the table "The additions on every write".

**When it is there.** On the reply of a tool that writes, when the call is answered with a reply and the write
left something unanswered behind a source it changed, or when what it left could not be read. Every other reply
is as it was: a write that changed no source, or changed one with nothing behind it or with everything behind it
answered since, a check-only call, a refusal, and every read. Whether the design holds an open increment makes no
difference to this field.

**Which writes are read.** Stage 12 is handed the commit's list of changes
([interface 5](05-list-of-changes.md)). A record on the list is a source to read when its type is a kind of source
of the direct thread and the write created it, changed one of its type's full-text properties (its words), or
changed the property its kind of source is told by: a decision made accepted becomes a source. An acknowledging
decision is never one. The sources changed are read first and then those created, each in the order of the list,
and a record is read once. Which properties are full text is `schema`'s, handed on by the view, and costs no read.
A link the write drew behind a source whose words it did not change is not in this field: it is read over the
whole design by `checks`' `unanswered_in_design`, which step 4 of the increment serves in the gap list and the
loop's reading (below, "`detect_gaps` and `loop_status`: the reply field `unanswered`").

**What it may read: one allowance of 96 stored items for the whole write.** Stored items are the values the store
copies out and the keys it passes over, the two counts the bound of 48 on what a call reads outside its handler is
held in (`crates/host/tests/reads_do_not_grow.rs`), 48 for a call's first record and 8 for each further one. The
allowance stands beside that bound and apart from it: what a call reads outside its handler is counted less this
reading, and this reading is held to 96. It is the owner's number (2026-12-17), one constant in `tools`
(`tools::left_unanswered::ALLOWANCE`), the same for every write and every size of design. Two of the 96 are kept
back for a read view's first looks: the first time a view is asked into a key space of the store it reads one key to
learn whether it holds anything there, and the reading asks into two, the records and the links into a record. The
walk is handed the other 94. Before each ask it reserves the most the ask can read, and afterwards takes off what it
did read: a record's times 1, a record 1 when it is there, each far end of a link 1, and nothing for a record or a
link that is not there; whether a requirement on the way to a decision is marked `dropped`, 1 when it is and nothing
when it is not. An ask it cannot afford is not made, even one that would find nothing. The links into a
record are asked through `graph`'s limited ask ([interface 3](03-read-view-and-write-batch.md), `Reader::ends_in`),
which passes over at most one key more than the number of ends asked for and copies no value. So the store reads no
more for the field than 96, however much stands behind the sources and however many the write changed. Where the
allowance ends the field says so, and never as an error: a source's count reads `or_more`, and the sources not come
to are counted and the first five named, from the list of changes and with no read.

**The field.** At the top of the reply, one object:

```json
"left_unanswered": {
  "sources": [
    {"source": "req:hive", "type": "Requirement", "words_changed_at": "2026-12-17T09:00:10.000000Z",
     "count": 3, "or_more": false, "wording_only_gap_id": "gap:b5e507ffbdfe1a27",
     "items": [{"id": "art:frame", "type": "Artifact", "answered_at": "2026-12-17T09:00:05.000000Z",
                "gap_id": "gap:3367d28cf17e4d40"}]}
  ],
  "sources_not_read": {"count": 2, "first": ["req:a", "req:b"]},
  "how": "Each item is a file or a check behind a source whose words changed, and it has not answered since. ..."
}
```

| Member | What it holds |
|---|---|
| `sources` | one row for each source read with something unanswered behind it, in the order the sources were read |
| `source`, `type` | the source's id and its record type: `Requirement`, `Decision` or `Interface` |
| `words_changed_at` | when the source's words last changed: the time no item has answered since |
| `count` | how many items the reading found unanswered behind the source |
| `or_more` | `true` when the allowance ended the reading of this source before it had read everything behind it, so there may be more than `count`. A source whose allowance was spent before any item stands with `count` 0, `or_more` true and no item |
| `wording_only_gap_id` | the id that records "wording only" for this source as its words now stand: handed to `acknowledge_gaps` with the source, it answers for every item behind it |
| `items` | the first five items by id, each with its `id`, its `type` (`Artifact` or `Verification`), `answered_at`, when it last answered or null for never, and `gap_id`, the id that records "looked at, no change needed" for it behind this source |
| `sources_not_read` | only when the allowance ended before every source was read: `count`, how many were not, and `first`, the first five of them, in the order they would have been read |
| `how` | one fixed paragraph: what answers an item, and how to answer in words through `acknowledge_gaps` |
| `not_read` | alone, in place of all the above, when nothing could be read; the write was carried out all the same. Its sentence says why: an import, whose changes are not listed; a write of more than 10,000 changes; or a reading that failed, with the failure's words |

The paragraph `how` holds, word for word:

> Each item is a file or a check behind a source whose words changed, and it has not answered since. A file has
> answered once a checksum is accepted for it (`set_artifact_checksums`), a check once a run's outcome, `passing` or
> `failing`, is recorded for it (`set_verification_status`). To answer in words, hand `acknowledge_gaps` an item's
> `gap_id`, with `affected_ids` naming the source and the item, to record that it was looked at and needs no change;
> or a source's `wording_only_gap_id`, with `affected_ids` naming the source, to record that the change was of
> wording only. A count with `or_more` true is as far as one write's reading went, and more may stand behind the
> source.

**The rules.**

1. *Nothing is refused, and no write fails for the field.* The commit is made before the field is read. A read
   that fails is said in `not_read`, with its words, and the reply is the write's.
2. *The ids are the answers.* Each `gap_id` and `wording_only_gap_id` is the id `acknowledge_gaps` takes for one
   of the two answers in words, made for the source's words as they now stand (the section "`acknowledge_gaps`:
   the reply field `recorded_answers`"). An item answered in words is not listed.
3. *An item is listed once behind a source*, however many rows of the thread reach it, and behind each source it
   has not answered.
4. *Stage 12 puts it on*, after the commit and after the receipt, beside `increment`, so no handler writes it, a
   receipt never holds it and `echo` leaves it whole. With the stage left out neither field is put on.
5. *Nothing is stored for it*: it is worked out from the two times `graph` keeps, on each write.

**A worked example.** The design holds the requirements `req:hive` and `req:honey`, each with the statement "The
hive holds ten frames.", delivered by the function `cap:keeps-bees`, which the files `art:frame` and `art:smoker`
build, and the check `ver:hive-inspected`, planned, drawn straight to `req:hive`. Every record was written at
09:00:00 on 2026-12-17, and a checksum was accepted for `art:frame` five seconds later. Two writes follow, at
09:00:10 and 09:00:20. Each entry is a call and the field its reply holds, null for none; the rest of each reply
is the tool's as it was:

```json
[
  {
    "tool": "replace_text",
    "arguments": {"node_id": "req:hive", "field": "statement", "old": "ten frames", "new": "twelve frames"},
    "left_unanswered": {
      "sources": [
        {"source": "req:hive", "type": "Requirement", "words_changed_at": "2026-12-17T09:00:10.000000Z",
         "count": 3, "or_more": false, "wording_only_gap_id": "gap:b5e507ffbdfe1a27",
         "items": [
           {"id": "art:frame", "type": "Artifact", "answered_at": "2026-12-17T09:00:05.000000Z",
            "gap_id": "gap:3367d28cf17e4d40"},
           {"id": "art:smoker", "type": "Artifact", "answered_at": null, "gap_id": "gap:05d967ec1e5d9410"},
           {"id": "ver:hive-inspected", "type": "Verification", "answered_at": null,
            "gap_id": "gap:ed642778ba2c7b19"}
         ]}
      ],
      "how": "Each item is a file or a check behind a source whose words changed, and it has not answered since. A file has answered once a checksum is accepted for it (`set_artifact_checksums`), a check once a run's outcome, `passing` or `failing`, is recorded for it (`set_verification_status`). To answer in words, hand `acknowledge_gaps` an item's `gap_id`, with `affected_ids` naming the source and the item, to record that it was looked at and needs no change; or a source's `wording_only_gap_id`, with `affected_ids` naming the source, to record that the change was of wording only. A count with `or_more` true is as far as one write's reading went, and more may stand behind the source."
    }
  },
  {
    "tool": "replace_text",
    "arguments": {"node_id": "cap:keeps-bees", "field": "description", "old": "Keeps bees.",
                  "new": "Keeps bees in a hive."},
    "left_unanswered": null
  }
]
```

The first changes the words of `req:hive`. Behind it stand the check drawn to it and the two files that build the
function that delivers it, and none has answered since: the frame's checksum was accepted before the words
changed, so its time is said and it is still listed. The second changes the words of a function, which is no
source, so its reply holds no field. `req:honey`'s words did not change, so nothing behind it is in either reply.
Handing `acknowledge_gaps` the smoker's `gap_id`, with `affected_ids` naming `art:smoker` and `req:hive`, answers
it, and the same reading then names the other two; handing it the `wording_only_gap_id` with `req:hive` answers
all three.

**What it reads, measured.** Measured on 2026-12-17, the same at 1,000 and at 10,000 records
(`crates/host/tests/reads_do_not_grow.rs`): what the reading took of its allowance is at most 12, by `create_nodes`
making five requirements, then 11 by `replace_text` on a requirement with one function and three files behind it;
`replace_text` on a requirement with nothing behind it takes 4, `add_requirement` 4, and each other write that
changed a source's words or standing 3 to 5. Less the reading, `replace_text` on a requirement with nothing behind
it reads 33 outside its handler and with three files behind it 35. In time, release build, two runs, on the made-up
design of the timing run: `replace_text` on a requirement 0.003 and 0.003 s, within its limit of 1 s, and
`add_requirement` making a requirement 0.024 and 0.021 s.

**The bound on what a call reads outside its handler, by the records it writes.** A call may read outside its
handler, less stage 12's reading, at most 48 stored items for the first record its commit makes, changes or deletes
and 8 more for each further one, the records counted from its list of changes. Reads still never grow with the
design, only with how many records the caller asked to write; lowering the cost of each further record belongs to
the planned limit fix on large writes. Measured on 2026-12-17, the same at 1,000 and at 10,000 records
(`crates/host/tests/reads_do_not_grow.rs`): `create_nodes` making 1, 2, 5 and 10 requirements reads 31, 36, 51 and
76 outside its handler, 5 for each further record; making a mix of a requirement, a function and files, 31, 36, 48
and 68, 4 to 5 for each; and `set_artifact_checksums` accepting 1, 2, 5 and 10 files, whose list of changes names
two records for each file, reads 43, 58, 103 and 178 for 2, 4, 10 and 20 records, 7.5 for each. So 8, the smallest
whole number that holds a write of any size at 7.5 for each further record: 7 holds every call measured, but not an
accept of 14 files or more.

**How it is held.** One row of `on_every_write` in `crates/tools/tests/shared/added.json` and the row of the
table "The additions on every write" above (`crates/tools/tests/added_one_place.rs`).
`crates/tools/tests/what_a_write_left_unanswered.rs` calls the worked example above and fails when a reply
differs from it in any field, and holds an exact count, a count that reads `or_more` with the first five, the ids
taken by `acknowledge_gaps` and clearing what they name, an allowance spent before the first item, many sources
in one write with those not read counted, the writes that get no field, `not_read`, and what the reading reads
counted at the store. `crates/host/tests/the_current_increment.rs` holds, through the program and on every tool
that writes, that a reply holding the field is the reply with stage 12 left out and the field more, and names the
writes of its script that hold it. `crates/host/tests/reads_do_not_grow.rs` holds the reading to the allowance and
the rest of every call to 48 for its first record and 8 for each further one, at 1,000 and at 10,000 records.

### Every write: the reply field `with_no_module`

Built on 2026-12-18, with step 7 of the increment "a change leaves something owed", for the owner's choice of
2026-12-16 on new functionality (section 9). When a write adds a function and no module delivers it, the reply says
so, names the function and asks the question: a new module, or which existing one. The gap that already lists such
a function, `unallocated_capability`, keeps listing it, unchanged. The skill that walks the steps from a requirement
to a function, a module, an interface and a check comes back in build 6, and not here. The field is the third on
every write's reply, beside `increment` and `left_unanswered`, and its row is in the table "The additions on every
write".

**When it is there.** On the reply of a tool that writes, when the call is answered with a reply and the write left
a function that no module delivers: it made the function with none, or it deleted the function's last ALLOCATED_TO
or PART_OF_FLOW link, its module deleted included. A function is named only where `detect_gaps` lists it open, read
with the gap check's own functions: no ALLOCATED_TO link and no PART_OF_FLOW link runs out of it to a component or a
flow that stands (since 2026-12-24 one that an accepted decision has withdrawn delivers nothing, so the write that
withdraws the last one names the function); no accepted decision has withdrawn it; its finding is not acknowledged;
and the design holds a component or a flow, the check's own condition for asking at all. An open deferral does not
set a function aside, as it does not in the check. Every other reply is as it was: a write that made a function with
its module (`add_capability` with `allocated_to`, or the link drawn in the same write), a write on a design that
holds no component and no flow, a check-only call, a refusal, and every read. Whether the design holds an open
increment makes no difference to this field. An import and a write of more than 10,000 changes are not read and hold
no field.

**What is read.** Stage 12 is handed the commit's list of changes ([interface 5](05-list-of-changes.md)). The
functions looked at come from it: a Capability record created; the `from` end of an ALLOCATED_TO or PART_OF_FLOW link
deleted; and, since 2026-12-24, the `from` end of each such link into a component or a flow that the write withdrew,
which is asked of the record at the `to` end of each OBSOLETES link drawn, and of each that a Decision whose `status`
changed is drawn to. A function the write made holds only the links the write drew, since a link is drawn only
between records that are there and a record's links go with it; so a part provides it only when the list draws such a
link from it, and it is withdrawn only when the list draws an OBSOLETES link to it. What is read for it is whether each
part the write drew it to stands, one narrow ask for a part however many functions it provides, and its
acknowledgement, one record by its id. A function that lost a link is read: whether it is still a function, two narrow
asks of its own links and one of each part until one that stands is found, and what withdraws it. Whether the design
holds a component or a flow is asked once, after the first function found, by reading the first record of each type,
and not at all when the write made a component or a flow. `checks` does the reading
(`checks::reports::functions::with_no_module`), with the gap check's functions, and `tools` makes the field
(`tools::with_no_module`).

**What it may read.** What the reading reads is held with the rest of what a call reads outside its handler, 48
stored items for the first record a commit makes, changes or deletes and 8 for each further one
(`crates/host/tests/reads_do_not_grow.rs`), and not apart. Measured on 2026-12-18. The reading itself reads 2 stored
items for a write that made one function with no module and 2 for one that made seven, counted at the store on the
small designs of `a_function_with_no_module.rs`: an acknowledgement that is not there costs nothing, and whether the
design holds a module costs two. Outside the handler, the same at 1,000 and at 10,000 records
(`reads_do_not_grow.rs`), `add_capability` making a function with no module reads 35, and with its module 35;
`delete_edge` taking a function's one module reads 35; `create_nodes` making 1, 2, 5 and 10 functions with none
reads 35, 40, 55 and 80, 5 for each further record, within 8; and a mix of a requirement, a function and files reads
31, 38, 50 and 70 where it read 31, 36, 48 and 68 before the field, two more wherever a function is made with no
module. Over the 128 calls measured, the call nearest its bound is still `set_capability_status`, 39 of 48. In time,
release build, one run on the made-up design of the timing run (9,636 records, `tool_timing.rs`): `add_capability`
making a function with no module, its reply naming it, 0.068 s, within the limit of 1 second the owner gave the tool
that day, as the other writes have (docs/checks.md, section 5).

**The field.** Absent when no function is named, so the reply is then what it was.

| Member | What it holds |
|---|---|
| `count` | how many functions the write left with no module delivering them |
| `ids` | the first five of them by id, in order of id |
| `withdrawn_modules` | present only when an accepted decision withdrew a module that delivered one of them: the first five of those modules by id |
| `question` | one fixed sentence, the same for one function and for many, whichever tool wrote (below) |
| `not_read` | alone, in place of the members above, when the reading failed: the failure, and that the write was made as sent |

The sentence of `question`, word for word:

```text
No module delivers these functions: no ALLOCATED_TO link to a component and no PART_OF_FLOW link to a flow runs from them. Ask the person, for each, whether a new module should deliver it or which existing one does. Draw the link with an `allocate` item of draw_edges, after add_component for a new module. The write was made as sent.
```

With `withdrawn_modules`, since 2026-12-24 (choice 97):

```text
No module delivers these functions: an accepted decision withdrew each module in `withdrawn_modules`, a withdrawn module delivers nothing, and no ALLOCATED_TO or PART_OF_FLOW link runs from them to one that stands. Ask the person, for each, whether a new module should deliver it, which existing one does, or whether it goes too. Draw the link with an `allocate` item of draw_edges, after add_component for a new module. The write was made as sent.
```

**A worked example.** A design holds the components `comp:frame` and `comp:pump`. `add_capability` is called with
`{"id": "cap:pressure-is-logged", "name": "Does cap:pressure-is-logged", "description": "It does
cap:pressure-is-logged."}`, and no `allocated_to`. The reply is reflow2's, with one field more:

```json
"with_no_module": {
  "count": 1,
  "ids": ["cap:pressure-is-logged"],
  "question": "No module delivers these functions: no ALLOCATED_TO link to a component and no PART_OF_FLOW link to a flow runs from them. Ask the person, for each, whether a new module should deliver it or which existing one does. Draw the link with an `allocate` item of draw_edges, after add_component for a new module. The write was made as sent."
}
```

`detect_gaps` then lists the function as `unallocated_capability`, in reflow2's words. Drawing an `allocate` item of
`draw_edges` from it to `comp:frame` writes a reply with no such field, and the gap no longer lists it.

**How it is held.** One row of `on_every_write` in `crates/tools/tests/shared/added.json` and the row in the table
"The additions on every write" name the field, so a comparison with reflow2 takes it off and `added_one_place.rs`
holds that no reply reflow2 gave holds it. `crates/tools/tests/a_function_with_no_module.rs` calls the worked
example above and fails when a reply differs from it, field for field; after every write it makes, it sets the field
beside what `detect_gaps` lists and fails when, of the functions the write touched, the two name different ones. It
holds a function made with its module, a design that holds no module, a function in a flow, a module link deleted
with another left and with none, a module deleted, an acknowledged finding, many functions in one write, and writes
that touch no function, which read nothing for the field. The unit tests of `tools::with_no_module` hold the
sentence to the one above, every tool it names to a served one, and the field's shape.
`crates/host/tests/the_current_increment.rs` holds the stage on every tool that writes, and
`crates/host/tests/reads_do_not_grow.rs` what it reads.

### Choices made in designing what a write says of a function no module delivers, each open to the owner's objection

The settled choice of 2026-12-16 (section 9) is the owner's. These are the designer's, made on 2026-12-18 so that
the step could be built whole, and each can be changed by a word. They are numbered from 96.

96. **The field is a top field of its own, `with_no_module`, on every write's reply.** Choice 90 planned it as a
    second member of `increment` beside `built_with_no_requirement`. That field is absent on a design with no open
    increment, and the owner's choice of 2026-12-16 asks the question whenever a function is added; the increment's
    detailed design, accepted on 2026-12-17, puts what a write left owed in a top field of its own for the same
    reason. So choice 90 is replaced, and the reading sits beside the first in the same unit of `checks`, as it
    planned. The owner ruled on 2026-12-18 that the field asks only where the gap asks, on a design that holds a
    component or a flow, so that the two never disagree (choice 98), and kept choice 99.
97. **"No module delivers it" is the gap's reading as it stands, and the same functions say it for both.** A module
    is a component the function is allocated to, or a flow it is a step of, whatever that record's status: the gap
    check `unallocated_capabilities` reads it so, and both now ask the one function that says it. Since 2026-12-24 a
    module that an accepted decision has withdrawn delivers nothing, in both, on the owner's word of 2026-12-23
    (section 8): the write that withdraws the last module of a function names the function, and names the module in
    `withdrawn_modules`.
98. **The field is said only where the gap asks: a design that holds a component or a flow.** The check answers
    nothing on a design that holds neither, so a design that records no module yet is not asked about each
    function. Choice 85 said the other line whatever the design held; here the reply and the gap never disagree,
    and on a design with no module the question is the walking skill's, which comes back in build 6.
99. **It is said by the write that made the function with no module, and by the write that took its last module.**
    A link deleted, a module deleted with its links, and a module withdrawn (since 2026-12-24) are read the same
    way. A write that takes back what set a function aside (a withdrawal or an acknowledgement taken back) does not
    say it, and `detect_gaps` lists the function again from then on: what the owner asked about is a function added.
100. **A withdrawn function and an acknowledged one are not named; one under an open deferral is**, as the gap
    check reads each.
101. **The field holds ids, the first five, and the count.** No name and no status: the question is about which
    module, and the id is what the link is drawn from.
102. **One fixed sentence of 334 characters, that asks the person.** It holds the fact, the question with both
    answers, the call that draws the link and the call that makes a new module first, and that the write was made
    as sent. It names no finding and no report.
103. **A function the write made is read from its list of changes**, so making many functions costs one ask for
    each, its acknowledgement, which reads nothing when there is none, and two stored items for whether the design
    holds a module: 2 in all, measured, for one function and for seven.
104. **An import and a write of more than 10,000 changes say nothing**, as choice 91 has it for the other line. A
    reading that fails is said in `not_read` alone, and the write stands.
105. **What it reads is held within the bound on what a call reads outside its handler**, and not apart as
    `left_unanswered` is: it reads a fixed number for each function a write touched.

### `detect_gaps` and `loop_status`: the reply field `unanswered`

Designed and built on 2026-12-18, with the fourth step of the increment "a change leaves something owed". The gap
list and the loop's reading say what stands unanswered in the whole design: the files and checks behind a
requirement, an accepted decision or an interface whose words changed that have not answered since. It is one
field at the top level of each reply, made from `checks`' one reading of the whole design (`unanswered_in_design`,
[interface 6](06-a-check.md), section 3), which is kept with the view for one commit, so `detect_gaps`,
`loop_status` and `export_graph` asked of one commit read it once. It is read inside each tool's handler. A link
drawn behind a source whose words did not change shows here, and not in a write's `left_unanswered`, which reads
only the sources the write changed.

**When it is there.** On a reply of `detect_gaps`, whole or scoped, and of `loop_status`, whoever the call is scoped
to with `contributor_id`, when something stands unanswered. When nothing does, it is absent and the reply is
reflow2's byte for byte. With `scope`, `detect_gaps` counts and lists only the sources that lie in the scope, or
that have an item in it. A refusal never holds it.

| In `unanswered` | What it holds |
|---|---|
| `source_count` | how many sources have something unanswered behind them: whole, whatever the list shows |
| `item_count` | how many items stand unanswered, over every source: an item behind two sources is counted for each |
| `reads_clean` | on `loop_status`'s reply only: false, since the design does not read clean while anything stands unanswered |
| `clean_note` | on `loop_status`'s reply only: the first sentence below |
| `sources` | the first five sources, in the reading's order (the direct thread's kinds of source, then id), each the row a write's `left_unanswered` gives: `source`, `type`, `words_changed_at`, `count`, `or_more` (false here: the whole-design reading has no allowance), `wording_only_gap_id` and the first five `items` by id, each with `id`, `type`, `answered_at` and `gap_id` |
| `not_shown` | present only when above zero: how many sources `sources` leaves out |
| `full_list` | present only beside `not_shown`: the second sentence below |
| `how` | the paragraph a write's `left_unanswered` holds, word for word: what answers an item, and how to answer in words |
| `not_computed` | present only on `loop_status`'s reply, when the call's time was used up before the reading ended: the third sentence below. The field then holds nothing else |

Each row carries the ids of the two answers a person gives in words: an item's `gap_id` for "looked at, no change
needed" and the source's `wording_only_gap_id` for "wording only". A caller answers from the list by handing one to
`acknowledge_gaps` as `gap_id`, as under "`acknowledge_gaps`: the reply field `recorded_answers`" above.

In `clean_note`, word for word:

```text
Something stands unanswered behind a source whose words changed, so the design does not read clean: `clean` is false, whatever `next` lists.
```

In `full_list`, word for word:

```text
Pass a larger `budget_chars` to list up to five sources, or call `detect_gaps` with `scope` set to a record's id to list the sources near it.
```

In `not_computed`, word for word:

```text
What stands unanswered behind the design's sources was not read: this call's time was used up. Ask again with a larger `time_budget_ms`.
```

A test holds each of the three to the words given here.

- **It is reflow2's reply and one field more.** Each handler makes reflow2's reply and holds it to its size first,
  then puts the field on, so the reply with the field taken off is the reply as it was, field for field, at every
  `budget_chars`.
- **How it is cut.** The field takes at most a quarter of the call's `budget_chars` (30,000 when none is given):
  the sources listed are cut, last first, until it fits, down to none. The counts, `how` and, when a source is not
  listed, `not_shown` and `full_list` are always given, so a cut list never reads as a shorter one. `detect_gaps`'
  own cuts of its findings, by prose, by rows and by its sections, are reflow2's and touch nothing of the field.
- **`clean` is false while the field is there** (the owner's settled choice of 2026-12-17, built on 2026-12-24), a
  reading the call's time did not reach included, as reflow2 has it for its own readings. That holds whoever the
  call is scoped to. The field adds no line to `next`: it says itself what is owed. `open_questions`, asked when no
  question is open, does not call it an all-clear either, and says "what a change of words left unanswered".
- **It honours the call's time.** On `loop_status` the reading is made last, with what is left of
  `time_budget_ms`, and looks at the time before each source; out of time it says so in `not_computed`, counts
  nothing, and the rest of the reply stands. `detect_gaps` takes no time of its own, so its field never holds
  `not_computed`.
- **What reads it.** No skill text and no session-end reminder is served by flo2-core yet: the kept skill texts,
  sixteen since 2026-12-18, come in build 6 ([interface 16](16-the-skill-texts.md)), and reflow2's reminder at a
  session's end is not carried ([detailed design 7](../detailed-design/07-checks.md), choice C4). When the skill
  texts come, `detect-and-ask` reads the field on `detect_gaps`, and `where-am-i` and `capture-session` read it on
  `loop_status`.

**A worked example.** The design of the worked example of "Every write: the reply field `left_unanswered`" above,
written at 09:00:00 on 2026-12-18 and the checksum of `art:frame` accepted at 09:00:05. Five calls follow, at
09:00:10, 09:00:20 and on, through the served tools. Each entry is a call and the added fields its reply holds, by
name, null for one it does not hold; the rest of each reply is the tool's as it was:

```json
[
  {
    "tool": "replace_text",
    "arguments": {"node_id": "req:hive", "field": "statement", "old": "ten", "new": "twelve"},
    "fields": {}
  },
  {
    "tool": "detect_gaps",
    "arguments": {},
    "fields": {
      "unanswered": {
        "source_count": 2,
        "item_count": 4,
        "sources": [
          {"source": "req:hive", "type": "Requirement", "words_changed_at": "2026-12-18T09:00:10.000000Z",
           "count": 3, "or_more": false, "wording_only_gap_id": "gap:89a0d2509575ec60",
           "items": [
             {"id": "art:frame", "type": "Artifact", "answered_at": "2026-12-18T09:00:05.000000Z",
              "gap_id": "gap:076f1cc582b44a07"},
             {"id": "art:smoker", "type": "Artifact", "answered_at": null, "gap_id": "gap:8f6b1f47fb56b917"},
             {"id": "ver:hive-inspected", "type": "Verification", "answered_at": null,
              "gap_id": "gap:0757d737aee5ba36"}
           ]},
          {"source": "req:honey", "type": "Requirement", "words_changed_at": "2026-12-18T09:00:00.000001Z",
           "count": 1, "or_more": false, "wording_only_gap_id": "gap:c2286ea88a2147d1",
           "items": [
             {"id": "art:smoker", "type": "Artifact", "answered_at": null, "gap_id": "gap:d21244e54336b6a0"}
           ]}
        ],
        "how": "Each item is a file or a check behind a source whose words changed, and it has not answered since. A file has answered once a checksum is accepted for it (`set_artifact_checksums`), a check once a run's outcome, `passing` or `failing`, is recorded for it (`set_verification_status`). To answer in words, hand `acknowledge_gaps` an item's `gap_id`, with `affected_ids` naming the source and the item, to record that it was looked at and needs no change; or a source's `wording_only_gap_id`, with `affected_ids` naming the source, to record that the change was of wording only. A count with `or_more` true is as far as one write's reading went, and more may stand behind the source."
      }
    }
  },
  {
    "tool": "loop_status",
    "arguments": {},
    "fields": {
      "unanswered": {
        "source_count": 2,
        "item_count": 4,
        "reads_clean": false,
        "clean_note": "Something stands unanswered behind a source whose words changed, so the design does not read clean: `clean` is false, whatever `next` lists.",
        "sources": [
          {"source": "req:hive", "type": "Requirement", "words_changed_at": "2026-12-18T09:00:10.000000Z",
           "count": 3, "or_more": false, "wording_only_gap_id": "gap:89a0d2509575ec60",
           "items": [
             {"id": "art:frame", "type": "Artifact", "answered_at": "2026-12-18T09:00:05.000000Z",
              "gap_id": "gap:076f1cc582b44a07"},
             {"id": "art:smoker", "type": "Artifact", "answered_at": null, "gap_id": "gap:8f6b1f47fb56b917"},
             {"id": "ver:hive-inspected", "type": "Verification", "answered_at": null,
              "gap_id": "gap:0757d737aee5ba36"}
           ]},
          {"source": "req:honey", "type": "Requirement", "words_changed_at": "2026-12-18T09:00:00.000001Z",
           "count": 1, "or_more": false, "wording_only_gap_id": "gap:c2286ea88a2147d1",
           "items": [
             {"id": "art:smoker", "type": "Artifact", "answered_at": null, "gap_id": "gap:d21244e54336b6a0"}
           ]}
        ],
        "how": "Each item is a file or a check behind a source whose words changed, and it has not answered since. A file has answered once a checksum is accepted for it (`set_artifact_checksums`), a check once a run's outcome, `passing` or `failing`, is recorded for it (`set_verification_status`). To answer in words, hand `acknowledge_gaps` an item's `gap_id`, with `affected_ids` naming the source and the item, to record that it was looked at and needs no change; or a source's `wording_only_gap_id`, with `affected_ids` naming the source, to record that the change was of wording only. A count with `or_more` true is as far as one write's reading went, and more may stand behind the source."
      }
    }
  },
  {
    "tool": "export_graph",
    "arguments": {},
    "fields": {
      "unanswered_left_out": {
        "source_count": 2,
        "item_count": 4,
        "how": "The export does not carry when each record's words last changed and when it last answered, so it cannot say that these items stand unanswered behind these sources. Export with `stamps` and `words_and_answer_stamps` set to true to carry the two times, or read the items with `detect_gaps`."
      }
    }
  },
  {
    "tool": "export_graph",
    "arguments": {"stamps": true, "words_and_answer_stamps": true},
    "fields": {"unanswered_left_out": null}
  }
]
```

The first call changes the words of `req:hive`. Behind it stand the check drawn to it and the two files that build
the function that delivers it, and none has answered since the words changed. Behind `req:honey`, whose words did
not change, the smoker has never answered; the frame answered after those words were written, so it is not listed
there. `loop_status` gives the same rows, and its `clean` is false.
The export without the times counts the same four items, and the export that carries them says nothing more.
Handing `acknowledge_gaps` the `wording_only_gap_id` of `req:honey`, with `affected_ids` naming it, takes its row
off; handing it the smoker's `gap_id` behind `req:hive`, with `affected_ids` naming `art:smoker` and `req:hive`,
leaves two items in the first row.

### `export_graph`: the reply field `unanswered_left_out`

Designed and built on 2026-12-18, with the same step. An export that does not carry the two times cannot say what
stands unanswered: its file holds no time for a record's words or its answer. Its reply says how many items that
leaves out, in one field at the top level, made from the same reading of the whole design and read inside the
handler.

**When it is there.** When the export does not carry the two times, that is, unless both `stamps` and
`words_and_answer_stamps` are true, and something stands unanswered. It is on the reply whether or not a file is
written: beside the document when the reply is the document, and on the receipt when `path` is given. A file
written never holds it, and an import reads no such field, so the document is what it was. An export that carries
the times, and one of a design with nothing unanswered, is answered as it was.

| In `unanswered_left_out` | What it holds |
|---|---|
| `source_count` | how many sources have something unanswered behind them |
| `item_count` | how many items stand unanswered, over every source |
| `how` | the sentence below |

In `how`, word for word:

```text
The export does not carry when each record's words last changed and when it last answered, so it cannot say that these items stand unanswered behind these sources. Export with `stamps` and `words_and_answer_stamps` set to true to carry the two times, or read the items with `detect_gaps`.
```

### What stands unanswered over the whole design reads, and what it costs

Measured on 2026-12-18 on the test machine, release build, store on disk, each call twice as a first ask at a
commit of its own, through the tool's handler as the call path calls it (`crates/tools/tests/unanswered_timing.rs`,
the second test, run by hand as its note says), on the made-up design of the everyday size, 9,636 records and
84,261 links, in three states: every requirement, decision and interface holds a words time and no file or check
ever answered (195 sources, 345 items stand unanswered); the same with 221 answers given in words through
`acknowledge_gaps`, "wording only" for a quarter of the sources and "looked at" for each item behind half of them
(49 sources, 87 items still stand); and every file and check answered later (nothing stands, so no field).

| The state | `detect_gaps` (limit 5 s) | `loop_status` (no limit of its own) | `export_graph` without the times | with them |
|---|---|---|---|---|
| nothing answered | 1.389 and 1.756 s | 2.230 and 2.061 s | 0.509 and 0.500 s, the count given | 0.464 and 0.445 s |
| many answers in words | 1.484 and 1.467 s | 2.176 and 2.335 s | 0.533 and 0.512 s, the count given | 0.479 and 0.476 s |
| everything answered | 1.345 and 1.375 s | 2.504 and 2.910 s | 0.552 and 0.511 s, no field | 0.593 and 0.504 s |

The reading itself took 0.07 s when step 1 timed it alone ([detailed design 7](../detailed-design/07-checks.md)).
`detect_gaps` stays well inside its limit in every state, and the field adds about 3 KB to a reply of 31 to 36
KB. `loop_status` has no limit of its own in docs/checks.md, section 5; asked there after `detect_gaps`, with what
that call kept, it measured 1.80 to 2.06 s, and here each ask is a first one with nothing kept. `replace_text` on
a requirement with two items unanswered behind it, in the first state: 0.005 and 0.008 s for the write and its
commit, and 0.0001 and 0.0002 s, 10 stored items, for stage 12's reading of what it left, within its limit of 1 s;
step 3's run through the program measured the whole call, on a requirement with nothing unanswered behind it, at
0.003 s.

**How it is held.** Three rows of `fields` in `crates/tools/tests/shared/added.json` and the rows of the table "The
additions" above (`crates/tools/tests/added_one_place.rs`), so each comparison with reflow2 takes the fields off by
name. `crates/tools/tests/what_stands_unanswered.rs`, through the served tools on a design in a store on disk when
built with the `rocksdb` feature, calls the worked example above and fails when a reply differs from it in any
field; and holds that each field is there while something stands unanswered and gone when nothing does, that an
answer in words given with a row's ids clears it, that `clean` is false while the field is there, the export's count
without the times and not with them, a link drawn behind a source whose words did not change, the cut to a quarter
of `budget_chars`, a scoped list, and a loop reading out of time. The sentences above are held by the tests of
`tools`' `unanswered.rs`. The three comparison scripts that ask reflow2 for `detect_gaps` or `export_graph` and set
an example's reading beside it, not the tool's reply (`tools/compare-findings.py`, `tools/compare-regions.py` and
`tools/compare-closure.py`), read the same list and stop if reflow2's reply holds one of its fields, and the designs
the captured files hold under `export` are read as reflow2's replies of `export_graph`, none of which holds
`unanswered_left_out`.

### `loop_status`: the reply field `carriers_overdue`

Designed and built on 2026-12-18, with the sixth step of the increment "a change leaves something owed". Three
carriers bring back what the build found: `reconcile_artifacts` compares the registered files with the design,
`reconcile_verification` feeds the test results back, and `coverage_report` finds the files nobody registered.
flo2-core runs none of them itself. The loop's reading says when either of the two that write is overdue, in one
field at the top level of its reply. `coverage_report` is a read and leaves nothing to count from: it is counted
from build 6, where the push recipe that runs all three is placed.

**The mark.** A run of `reconcile_artifacts` or of `reconcile_verification` is marked only when it carried the
build's state back into the design: a complete, recording sweep, with `record_events` and `exhaustive` both true, an
empty one included. It is marked in the design's `meta` under the tool's name: the commit at which it ran, with how
many records of each type the design's commits had made after it ([interface 3](03-read-view-and-write-batch.md),
rule 14). A complete recording run that records nothing commits its mark with a list of changes with no entry, which
no reply of reflow2's tells from a run that wrote nothing. A look (`record_events` not true) writes nothing of the
design, and a partial sweep covers only the files or checks it was handed, so neither is marked and either would
otherwise quiet the reading while the design learned nothing of the rest of the build; nor is a refused run, whose
batch is let go of. The reply of either tool is as it was.

**What is counted.** A recorded change is a record of type `ChangeEvent`, whichever tool made it. For a carrier that
ran on this design, the count is the change records the design's commits made after the commit it ran at, counted
from each commit's list of changes as it was committed; a change record deleted since is still counted, as it was
made. For a carrier that never ran on this design, the count is every change record the design holds. A carrier is
overdue when its count is more than 10 change records. The limit is one constant in `tools`
(`carriers::CHANGES_BEFORE_OVERDUE`), the agent's, open to the owner's objection.

**When it is there.** On `loop_status`' reply when either carrier is overdue. When neither is, it is absent and the
reply is reflow2's byte for byte.

| Member | What it holds |
|---|---|
| `limit` | 10: a carrier is overdue when more change records than this were made since it ran |
| `carriers` | one row for each of the two, `reconcile_artifacts` first, each: `tool`, its name; `changes_since`, the count; `overdue`, whether the count is more than `limit`; and `never_ran`, true, only when it never ran on this design |
| `reads_clean` | false: the design does not read clean while a carrier is overdue |
| `clean_note` | the first sentence below |
| `how` | the second sentence below |

Word for word, `clean_note`, then `how`:

```text
A tool that brings back what the build found is overdue, so the design does not read clean: `clean` is false, whatever `next` lists.
```

```text
Each row is a tool that brings back what the build found: `reconcile_artifacts` compares the registered files with the design, and `reconcile_verification` feeds the test results back. `changes_since` counts the change records made since the tool last ran on this design, or every change record the design holds when it never ran here (`never_ran`). It is overdue when `changes_since` is more than `limit`. Only a complete, recording run clears its row (`record_events` and `exhaustive` both true), one that finds nothing included; a look or a partial sweep does not.
```

- **`clean` is false while the field is there** (the owner's settled choice, built on 2026-12-24). No line of
  `next`, no count and no other member of reflow2's reply moves. `open_questions`, asked when no question is open,
  does not call it an all-clear either, and says "an overdue comparison with the build".
- **It is not cut.** It holds two rows at most, so it is put on after reflow2's reply is held to `budget_chars` and
  is outside it, as `increments_reached` is.
- **What it reads, inside the handler.** One stored item, the design's `meta` as the view's commit holds it; and,
  when a carrier never ran here, one count of the change records' keys, which passes over one key for each. It
  does not stop for the call's time.
- **An import clears the marks.** The files and checks of a design brought in were not compared or fed back here,
  so after an import's commit both carriers read as never run, counted against every change record the design then
  holds. An import that writes nothing changes nothing. The marks are flo2-core's own and are not in the file, so
  no export carries them and no import brings them.
- **What reads it.** No skill text is served yet ([interface 16](16-the-skill-texts.md)): the skills that read the
  loop's reading, where-am-i and capture-session, read the field once their texts come, with build 6, as does the
  push recipe placed there.

**A worked example.** A design holds one registered file and twelve change records. `reconcile_verification` ran,
complete and recording, with nothing in it, after the ninth was recorded; `reconcile_artifacts` never ran.
`loop_status` then holds:

```json
{
  "carriers": [
    {"changes_since": 12, "never_ran": true, "overdue": true, "tool": "reconcile_artifacts"},
    {"changes_since": 3, "overdue": false, "tool": "reconcile_verification"}
  ],
  "clean_note": "A tool that brings back what the build found is overdue, so the design does not read clean: `clean` is false, whatever `next` lists.",
  "how": "Each row is a tool that brings back what the build found: `reconcile_artifacts` compares the registered files with the design, and `reconcile_verification` feeds the test results back. `changes_since` counts the change records made since the tool last ran on this design, or every change record the design holds when it never ran here (`never_ran`). It is overdue when `changes_since` is more than `limit`. Only a complete, recording run clears its row (`record_events` and `exhaustive` both true), one that finds nothing included; a look or a partial sweep does not.",
  "limit": 10,
  "reads_clean": false
}
```

`reconcile_artifacts` never ran, so it is counted against all twelve change records, and is overdue. A complete,
recording sweep of it, even of a file that has not changed, marks it at that commit: its row then reads 0, and with
neither overdue the field is gone. A look at the file, or a recording sweep that is not complete, would leave it
overdue.

**What it costs, measured.** Measured on 2026-12-18 on the test machine, release build, store on disk, each ask a
first one at a commit of its own, through the handler as the call path calls it
(`crates/tools/tests/unanswered_timing.rs`, the third test), on the made-up design of the everyday size as imported:
9,636 records, 84,261 links and 387 change records. With neither carrier ever run, so the field is there and the
change records are counted: `loop_status` 1.982 and 1.926 s; once both had run, the field gone, 1.911 and 1.966 s;
within its limit of 5 s. The same test on the code before this step: 1.941 and 1.867 s, then 1.863 and 1.865 s. The
two runs were measured with nothing in them and not recording, before the review of the step settled that only a
complete, recording run marks; the test now runs each as a complete, recording sweep, which leaves the same two
marks for the reading to read. What a call reads outside its handler is unchanged
(`crates/host/tests/reads_do_not_grow.rs`, at 1,000 and at 10,000 records): `reconcile_artifacts` 26 and
`reconcile_verification` 37, as before, and `loop_status` 0. Inside its handler `loop_status` reads one stored item
more than before, the marks: 42,879 at 1,000 records and 416,379 at 10,000, where it read 42,878 and 416,378.

**How it is held.** One row of `fields` in `crates/tools/tests/shared/added.json` and the row of `loop_status` in
the table "The additions" above (`crates/tools/tests/added_one_place.rs`), so each comparison with reflow2 takes the
field off by name. `crates/tools/tests/carriers_overdue.rs`, through the served tools on a design in a store on disk
when built with the `rocksdb` feature, calls the worked example above and fails when the field differs from it; and
holds that each carrier marks a complete, recording run, an empty one included, and that a look, a partial sweep and
a refused run do not; that a carrier is overdue past 10 change records made since it ran and not at 10; that one
that never ran is counted against every change record held; that the reply holds no added field when neither is
overdue; that `clean` is false while the field is there; and that an import clears the marks. The two sentences and the limit above are held by the tests of `tools`' `carriers.rs`, and the marks by
the tests of `graph`'s `runs.rs`.

### `loop_status`: the reply field `stands_to_others`

Added on 2026-12-27, on the owner's accepted requirement that a design in a hub says what it is a part of, and that one
that has not said is owed. A design says that another is a part of it, or is used by it, with a pin
(`external_dependency`' `relation`). So what a design is a part of is written in the other design, and a design opened by
itself did not say it; and nothing named a design of a hub that nobody had placed. The field says both. Nothing in it is
inferred: a relation is what a pin says, and a design with none is a question for a person.

Since 2026-12-28 it says so on a person's own machine too, and asks one thing more: where a design is a part of this one, which
part drawn here it is. A part that is told in a design of its own holds that design's pin (a `CONTAINS` link from the part to
it), and that link alone says so. All that waits for an answer is put to the person together, each with what the agent proposes.

**Which designs are read** is [interface 8](08-find-a-design-by-its-id.md)'s, section 3, "How the designs a call may read
stand to one another". Behind a trusted gateway: at a hub's address, whatever design the call is aimed at, the hub and each
member the caller may read; at any other design's address, each design the caller may read. On a person's own machine no
other design is opened: the designs read are the one the call came to and each it pins, by the pins its export holds.

**When it is there.** On `loop_status`' reply when another design names this one, when a design of the hub has no place,
when one was not read, when a design that is a part of this one is not said to be any part here, or when a requirement may
belong to a design below. Otherwise it is absent.

| Member | What it holds |
|---|---|
| `named_by`, `named_by_count` | the designs that name the one the call ran on, each with its id (`design`), its name, and what it says that design is to it (`relation`: `part_of`, `uses` or both) |
| `not_placed`, `not_placed_count` | through a hub alone: the members no other design names either way, and that no person said belong to nothing. On the hub itself every one; on a member, that member. Each row holds `design`, `name`, and `answer_under`, the id the answer "it belongs to nothing" is given under. A design's own pins do not place it, and the hub is never a row. On a person's own machine the hub is the design the call came to, and its members the designs it pins |
| `answer_in` | beside `not_placed`: the hub's id, the design that answer is kept in |
| `may_not_read`, `may_not_read_count` | beside `not_placed`: the hub's members the caller may not read |
| `not_read`, `not_read_count` | each design that was not read, with why: on a person's own machine, one whose pin names no export among them |
| `not_tied`, `not_tied_count` | the designs this one says are a part of it, where this design has parts, none of them holds the pin, and no person said that none is it: each with `design`, `name`, `dependency` (the pin), and `answer_under`, the id that answer is given under. Read from this design's own records, so it is there wherever the call came from |
| `may_belong_lower`, `may_belong_lower_count` | the requirements of this design that may belong wholly to one design below (2026-12-28): each with `node_id`, `name`, the design it may belong to (`design`, `called`), `why`, the sign it goes by, and `answer_under`, the id the answer "it stays here" is given under. The sign is that its name names that design and nothing in it another, or that every function that satisfies it is allocated to the part that holds that design's pin or to parts inside it. Not asked about: what is withdrawn or dropped, a statement in a line of reasoning, and what is linked to a record of that design |
| `reads_clean`, `clean_note` | false, and why, when a design has no place, when one was not read and it could matter, or when one waits in `not_tied` |
| `how` | what to do with the rows that are there |

A list shows its first ten, and those that are put to a person, `not_placed`, `not_tied` and `may_belong_lower`, their first hundred; the
count beside it is the whole.

- **`clean` is false** while a member has no place, and while a design waits in `not_tied`. It is false too, through a hub, when
  a design was not read, unless it is known to have a place: on a member, the member the call ran on; on the hub, each that was
  not read. It has one when another names it, or when it was said to belong to nothing. What is not known is not clean.
- **Lines in `next`**, the last. One names the members with no place, "NO PLACE IN THE HUB YET: no other design names", and one the
  designs in `not_tied`, "A PART WITH A DESIGN OF ITS OWN: no part here is said to be"; each gives the first ten by name and id
  and, of more than one, how many there are, and says to put all of them to the person together with what the agent proposes.
  A pin with no relation whose design has no place is not asked about a second time in `members_unlinked`.
- **`open_questions`**, asked when no question is open, does not call it an all-clear, and says "a design of this hub with no
  place yet", "a design of this hub that was not read", or "a design that is a part of this one and not said to be any part here".
- **"It belongs to nothing" is an answer.** It is given once, in the hub's own design, with `acknowledge_gaps` under the
  row's `answer_under`, and is an accepted decision there with the person's words. The id is `gap:` and 16 digits made from
  the design's id, so it holds while the design is in the hub, and no finding has it. The reply's `recorded_answers` holds
  `decision_id`, `design` and `belongs_to_nothing`.
- **`may_belong_lower` owes nothing**: it is a question on a sign, so `clean` and `reads_clean` stay as they are. It has a line in
  `next`, the last, "MAY BELONG LOWER:", with how many there are. **"It stays here" is an answer**, given in this design with
  `acknowledge_gaps` under the row's `answer_under`; its row in `recorded_answers` holds `decision_id`, `node_id` and `belongs_here`.
- **"No part is it" is an answer** too, given in this design with `acknowledge_gaps` under the row's `answer_under`. Its row in
  `recorded_answers` holds `decision_id`, `design` and `no_part_is_it`. In a design with no parts it is not asked.
- **At a design's own address no place is owed**: which hub it is in is not known there. It is told who names it.
- **It is not cut** and is outside `budget_chars`, as `carriers_overdue` is.

Word for word, `clean_note` when a design has no place; when none is known to have none and one was not read; and when all that
waits is in `not_tied`; then what `how` holds, joined by a space: beside `not_placed`; beside `may_not_read`; beside `not_read`;
beside `not_tied`:

```text
A design of this hub has no place yet, so the design does not read clean: `clean` is false.
```

```text
Not every design of this hub was read, so whether one has no place is not known, and the design does not read clean: `clean` is false.
```

```text
A design that is a part of this one is not said to be any part here, so the design does not read clean: `clean` is false.
```

```text
Put the designs in `not_placed` to the person together, in one message: for each, say what you propose it is a part of, naming the designs of the hub it could belong to, or which design uses it, or that it belongs to nothing. Never infer it: record only what the person confirms. Record the answer in the design it is a part of, or that uses it: `external_dependency` there with the design's id as `graph_id` and `relation` `part_of` or `uses`, under the id of the pin that design already has of it, if any. If the person says it belongs to nothing, record that once in the hub's own design (`answer_in`): `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the design's id in `affected_ids`, the person as `approver`, and their words as `reason`.
```

```text
The designs in `may_not_read` are of this hub and you may not read them, so nothing is said of them, and one of them may name a design in `not_placed`.
```

```text
The designs in `not_read` were not read on this call, so what they say of the others is not known, and one of them may name a design this answer says none names.
```

```text
Each design in `not_tied` is a part of this one, and no part here is said to be that design. Put them to the person together: for each, propose the part it is, or that none is. A likeness of names is a reason to propose and never an answer. Where a part is it, record that with `create_edges`: one `CONTAINS` link from the part to the row's `dependency`. If the person says no part is it, `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the design's id in `affected_ids`, the person as `approver`, and their words as `reason`.
```

and beside `may_belong_lower`:

```text
Each requirement in `may_belong_lower` may belong wholly to the design its row names: `why` is a sign and not a proof. Read each, and put them to the person together, each with what you propose: that it goes there, or that it stays. On a yes, receive_from_design there, then send_to_design here, kind `moved`, so that it stands once; a function here that satisfies it goes there first, or the move is refused. Where it stays, `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the requirement's id in `affected_ids`, the person as `approver`, and their words as `reason`: it is not asked again.
```

**A worked example.** The hub "The mill" holds two members, "The dam" and "The farm". The mill pins the dam as a part of it;
the farm pins the mill as one it uses; nothing names the farm. The mill has parts, and none is said to be the
dam. On the hub `loop_status` holds:

```json
{
  "answer_in": "0123456789abcdef",
  "clean_note": "A design of this hub has no place yet, so the design does not read clean: `clean` is false.",
  "how": "Put the designs in `not_placed` to the person together, in one message: for each, say what you propose it is a part of, naming the designs of the hub it could belong to, or which design uses it, or that it belongs to nothing. Never infer it: record only what the person confirms. Record the answer in the design it is a part of, or that uses it: `external_dependency` there with the design's id as `graph_id` and `relation` `part_of` or `uses`, under the id of the pin that design already has of it, if any. If the person says it belongs to nothing, record that once in the hub's own design (`answer_in`): `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the design's id in `affected_ids`, the person as `approver`, and their words as `reason`. Each design in `not_tied` is a part of this one, and no part here is said to be that design. Put them to the person together: for each, propose the part it is, or that none is. A likeness of names is a reason to propose and never an answer. Where a part is it, record that with `create_edges`: one `CONTAINS` link from the part to the row's `dependency`. If the person says no part is it, `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the design's id in `affected_ids`, the person as `approver`, and their words as `reason`.",
  "named_by": [
    {
      "design": "1111111111111111",
      "name": "The farm",
      "relation": [
        "uses"
      ]
    }
  ],
  "named_by_count": 1,
  "not_placed": [
    {
      "answer_under": "gap:54d2d7718edd64ad",
      "design": "1111111111111111",
      "name": "The farm"
    }
  ],
  "not_placed_count": 1,
  "not_tied": [
    {
      "answer_under": "gap:8f6814cc9b80d1f7",
      "dependency": "dep:dam",
      "design": "fedcba9876543210",
      "name": "The dam"
    }
  ],
  "not_tied_count": 1,
  "reads_clean": false
}
```

Once the mill, or the dam, pins the farm as a part of it, `not_placed` and what stands beside it are gone; and once a part of the
mill holds `dep:dam`, `not_tied`.

**What it costs.** Each design is found once for a call, one held at a time, for at most 5 seconds in all
(`hub::place::PLACES_TIME`), and its pins are read by the index of their type. A call to every design of a hub reads them
once. A design closed since the program started is not opened for it: what it said as it was closed is kept, and holds
good until it is opened or its files are written. Any other that is not open is opened; one given up on goes on
opening, so the same call again reads it. On a person's own machine the exports are read, and no design is made of them.

**How it is held.** One row of `fields` in `crates/tools/tests/shared/added.json` and the row of `loop_status` in the table
"The additions". The sentences and the worked example by the unit tests of `tools`' `stands_to_others.rs`; what the reply
makes of it, `clean`, `next` and the all-clear in `crates/tools/tests/alone/replies_from_checks.rs`; who is named and who has
no place in `crates/hub/tests/alone/places.rs`; which part a design is in `crates/checks/tests/a_part_and_its_own_design.rs`; a
hub on a person's own machine, asked by the one-shot call alone, in `crates/host/tests/a_hub_on_one_machine.rs`; that
it is read once for a call in `crates/callpath/tests/alone/on_a_hub.rs`;
and the whole over HTTP, a hub of three designs, in `crates/host/tests/over_http.rs`,
`a_design_of_a_hub_with_no_place_is_named_until_its_place_is_recorded`.

### `detect_gaps` and `loop_status`: the reply field `one_box`

Designed and built on 2026-12-30, on the owner's accepted requirement that the agent asks about one black box that is given many
functions. Every other reading of how a design is divided needs several parts before it can speak, so a design that is one big
box got a clean report. This one names the box, in a design of anything: a building, a lamp, a story or a program.

**When it is there.** On a reply of `detect_gaps`, and of `loop_status` whoever the call is scoped to, when a part that holds no
parts of its own is given many functions. With `scope`, `detect_gaps` lists only the parts that lie in the scope. Otherwise it
is absent and the reply is as it was. A refusal never holds it.

- **How many are many.** Ten; or six, when they are three in four, or more, of all the functions the design has given to a
  part. The second is for a small design, or one just begun, where one box holds nearly everything. It was "more than half" at
  first, and then a design split in two as it was asked for was asked about again (found by trying it, 2026-12-30). Both are the
  agent's proposal, from a count over four designs, and open to the owner's objection.
- **What is not asked about.** A part with a part inside it; one that holds the pin of a design that is a part of this one, since
  its inside is told there; one that is withdrawn, deferred, or parked by an accepted ruling; and one a person said is right as
  one box. A function that is withdrawn does not count.

| In `one_box` | What it holds |
|---|---|
| `count` | how many parts are asked about: whole, whatever the list shows |
| `parts` | the first five, the one with the most functions first and then by id, each with `node_id`, `name`, `functions` (how many it is given) and `answer_under`, the id the answer "one box is right" is given under |
| `functions_given_to_parts` | how many functions of the design are given to a part at all |
| `how` | what to do with the rows, below |

In `how`, word for word:

```text
Each part in `parts` is given many functions, and no parts are defined inside it. Ask the person whether one box is what they want, or whether to define new parts and the interfaces between them, so that concerns are separated and a part can be replaced without the others. Propose a split along what the functions do, in the person's own words. One box can be right, so this is a question and not a defect. On a split: `add_component` for each new part, and for the part that will hold them with a `level` above theirs; `draw_edges` with `contain_component` from it to each, and `allocate` for each function that moves; `delete_edge` for the ALLOCATED_TO it leaves behind; and `add_interface` between the new parts. Where one box is right, `acknowledge_gaps` with the row's `answer_under` as `gap_id`, the part's id in `affected_ids`, the person as `approver`, and their words as `reason`: it is not asked again.
```

- **It is a question and never a defect.** One box can be right: a bracket, a casting, a short script. So `clean` and `next` stay
  as they are, no finding is made of it, and nothing is refused for it.
- **"One box is right" is an answer.** It is given once, with `acknowledge_gaps` under the row's `answer_under`, and is an accepted
  decision with the person's words. It holds while the part is given more functions: it is not asked again.
- **A reading that is stopped says so**: the field then holds `not_computed`, one sentence, and nothing else. `clean` stays.
- **It is not cut** and is outside `budget_chars`, as `carriers_overdue` is: at most five rows and one paragraph.

**What it costs.** The design's parts are read, and the links of each that say what functions it is given; what stands inside a
part is read only of one given six or more.

**How it is held.** Two rows of `fields` in `crates/tools/tests/shared/added.json` and the rows of the two tools in the table "The
additions". Which parts they are by `crates/checks/tests/one_part_with_many_functions.rs`, on a bridge and a lamp; the field, its
order, its count and the answer by `crates/tools/tests/alone/replies_from_checks.rs`.

### `detect_gaps`, `loop_status` and `graph_report`: the reply field `looked`

Designed and built on 2027-01-01, for the knowledge graph template's rule that no check reports "none found" when it did
not look, in the way the owner chose on 2026-12-17: every check answers one of three things, and each report says what
ran. About a third of the gap checks need something more than what they judge. Functions nobody asked for can be found
only where the design holds a requirement; before that the check raised nothing, and its silence read as "there are
none".

**When it is there.** On every reply of the three, also where every check looked, so that its absence is never one more
thing to read. With `scope` it is still of the whole design: what a check needs is asked of the design, never of a part
of it.

| In `looked` | What it holds |
|---|---|
| `checks` | how many gap checks were asked |
| `looked` | how many of them looked, whatever they found |
| `did_not_look` | the ones that did not, because something they need is not in the design: what is missing, in words, and under it the checks that need it, by name. Absent when there is none |
| `cannot_know` | the ones that looked and cannot say, because what the design holds does not say it, in the same form. Absent when there is none |
| `not_finished` | how many were stopped, ran out of the call's time or failed; `not_computed` names them. Absent when it is none |

The numbers add up: every check asked is counted once.

- **What "did not look" is.** The check passes over records it would otherwise judge. Where the design holds none of
  what a check judges, no budget for the check of budgets, it has looked and there is none.
- **It is no finding and nobody owes anything for it**: `clean`, `next` and `count` stay, and reflow2's sentences are as
  they were.
- **The report as a document** says it at its end, under "What the checks did not look at", where a check did not look.
- It is outside `budget_chars`, as `one_box` is, and a reading that is stopped says so in `not_computed`.

**What it costs.** Nothing more is read: the run keeps it with its findings, and the two other reports are answered from
the run the same commit keeps.

**How it is held.** Three rows of `fields` in `crates/tools/tests/shared/added.json`. Each check that needs something
more is run on a design that lacks it by `crates/checks/tests/whether_it_looked.rs`, which also fails on a check that
hands back an empty list and does not say that it looked. The field is held by
`crates/tools/tests/alone/replies_from_checks.rs`.

### `propagate_from` and `unclaimed_findings`: the reply field `did_not_look`

Designed and built on 2027-01-01, for the same rule on absence. These two set out from what the caller names, and both could
answer "none" where nobody could look. A reach of none is the one that does harm: a part whose links were never drawn read like
one that a change can be made to freely.

**When it is there.** When something the caller named gave the call nothing to look from. Otherwise it is absent and the reply is
as it was.

| In `did_not_look` | What it holds |
|---|---|
| `of` | the ids the caller named that nothing was read from |
| `because` | why, and what to do, one of the three sentences below |

- **A record nothing is linked to.** No link that a change is followed along joins it to another record. Who wrote a record and
  when it changed are no such links. A record whose links lead only to the others named is not one: it was looked from, and nothing
  more was reached.
- **A change that names nothing it CHANGED**, asked for alone of `propagate_from`, or among others of `unclaimed_findings`.
- A recorded change named beside other seeds is walked as a record, and `change_seeds_walked_as_nodes` says what to do instead: it is
  not named here.
- An id no record holds is none of these: `unknown_seeds` and `unknown_events` name it, as in reflow2.

```text
No link that a change is followed along joins these to another record, so what a change to them affects is not known: that nothing was reached from them does not say that nothing is affected. Ask what each one depends on and what it serves and draw the links, or name the parts it is made of, and ask again.
```

```text
This change names nothing that it changed, so there was nowhere to set out from. Send `add_change_event` again with its id and what it touched in `affected`, and ask again.
```

```text
These changes name nothing that they changed, so no record was read for them, and a finding one of them made untrue would not be listed here. Send `add_change_event` again with the change's id and what it touched in `affected`, and ask again.
```

It is outside `budget_chars`, and nothing more is read for it. The walks under `across_designs` hold none: each set out from a
reference that this design's walk reached. Its tests: `crates/checks/tests/whether_it_looked.rs`, and
`crates/tools/tests/alone/replies_from_checks.rs` and `asks_of_checks.rs`.

### `detect_gaps` and `loop_status`: the reply field `work_elsewhere`

Designed and built on 2026-12-30, on the owner's accepted requirement that a function whose work sits in parts other than its own
is found and asked about. It reads what the design has on record: what REALIZES a function, a drawing, a model, a document, a made
piece or a file of code, also REALIZES the part it belongs to, and that part is held beside the one the function is ALLOCATED_TO.
How the design learns what was really built is outside it.

**When it is there.** On the replies that hold `one_box`, when a function's work sits elsewhere, or when that cannot be told of a
function because nothing that carries it out is tied to a part. Otherwise it is absent. With `scope`, `detect_gaps` lists the
functions in the scope and does not say what could not be read, which is of the whole design.

- **What counts as elsewhere.** A part that is not the function's own, does not stand inside it and does not hold it. A thing that
  sits in the function's own part and in another beside it is at home.
- **What is not asked about.** A function given to no part, which is another question; one that is withdrawn, deferred or parked;
  and a part a person said the function's work is meant to sit in. Work in yet another part is asked about for itself.

| In `work_elsewhere` | What it holds |
|---|---|
| `count` | how many functions are asked about |
| `none_at_home` | how many of them have no work in their own part. With `functions`, absent when there is none to ask about |
| `functions` | the first five, those with none at home first and then by id: `node_id`, `name`, `given_to`, `some_at_home`, and `elsewhere`: each other part with how many `things` carry the function out there, the first five, `by` id, and `answer_under` |
| `read`, `not_readable` | how many functions could be read, and of how many it cannot be told. The second is absent when it is none |
| `how` | what to do, below |

In `how`, word for word, each only where it applies:

```text
Each function in `functions` is given to one part, and what carries it out sits in another: in `elsewhere`, by part. Where `some_at_home` is false none of it sits in its own part. It can be a sign that what is built drifts from the design, and some spread is meant, so ask the person, naming the function, its part and where the work sits. They say one of three things: the work moves to its part; the function is given to that part too (`draw_edges` with `allocate`); or it is meant, `acknowledge_gaps` with the `answer_under` of that part's row as `gap_id`, the ids of the function and the part in `affected_ids`, the person as `approver`, and their words as `reason`. Many are answered in one call. Work that turns up in yet another part is asked about for itself.
```

```text
For the functions counted in `not_readable` it is not known: something carries each out, and nothing says which part that thing belongs to. Link each such thing to its part (`link_artifact` with the part as `target_id`) as you come to it.
```

- **It is a question and never a defect**: `clean` and `next` stay, and no finding is made of it.
- **What was not read is never said to be fine.** Of three real designs read on 2026-12-30, one had files tied to parts for 10 of
  its functions and for 102 none, so an absent field would have read as no drift.
- **A reading that is stopped says so**, in `not_computed`, and it is outside `budget_chars`, as `one_box` is.

**What it costs.** The functions are read with the links that say their part and what carries each out, and the parts of each such
thing once.

**How it is held.** Two rows of `fields` in `crates/tools/tests/shared/added.json`. Which functions they are by
`crates/checks/tests/work_in_other_parts.rs`, on a sailing boat; the field, its counts and the answer by
`crates/tools/tests/alone/replies_from_checks.rs`. That what this field, `one_box` and `works_within` say to do can be done, call
by call, by `crates/tools/tests/what_is_said_about_parts_can_be_done.rs`.

### `loop_status`: the reply field `open_now`

Added on 2026-12-28, for a hub whose designs describe things that are being run: what is being worked on, what is broken and
whom it waits for is read in one call, and not design by design. `next` says what the agent owes the design; this says what
is open in it.

**Where it is asked.** Through a hub, of the hub itself (`member` the hub's own id) or of every design (no `member`), it holds
a row for each design of the hub with something open. In the reply of every design it stands once, beside `by_design`, and no
design's own reply holds it: on a hub of thirty designs their replies are held to so small a share that they say little else.
Of one design the reply holds that design's row.

| Member | What it holds |
|---|---|
| `designs` | the rows, the hub first and then its members in the host's order |
| `nothing_open_in` | how many of the designs read have nothing open; absent when none |
| `not_read` | each design that was not read, with why (`design`, `why`) |
| `not_shown` | the ids of the designs whose rows were left out for the size of the reply |
| `how` | what the parts of a row mean |

A row holds `design`, `name`, and each of these there is any of:

| Part | What it holds |
|---|---|
| `increment` | the increment being worked on, the one `what_next` answers: `id`, `name`, `steps_done`, `steps_left`, and the `next` of those left. Absent where no open increment has work left |
| `moved_last` | the open increment a recorded change touched last, and the day (`on`), when it is another one and it moved on a later day |
| `to_close` | the open increments with every step done |
| `broken` | the findings of a defect that read open and that no recorded change may have fixed |
| `cause_not_looked_for` | those the field of that name counts, whether or not they were mended |
| `fix_not_confirmed` | the findings of a defect that read open though a later recorded change may have fixed them: what the check `defect_overtaken_by_change` asks about |
| `waits_for_a_person` | the open questions, then the proposed decisions someone was asked to settle, each with whom it waits for (`contributor_id`) where that is recorded |
| `not_moved` | the increments that were begun, and the broken things, that nothing recorded has touched for 28 days, the longest ago first, each with the day it last moved (`since`) |

- **Every part but `increment` and `moved_last`** holds `count`, whole, and `first`, at most three. A broken thing or an
  unconfirmed fix is named newest first. An id of a member's is given with the member's own id in front, as the hub's caller
  passes it back.
- **An increment no change was ever recorded for** is not begun, and is not in `not_moved`. A broken thing moved when it was
  recorded, or when its record last changed.
- **It says nothing of `clean`**, and adds no line to `next`. Each thing owed is said by a field of its own, and an open
  increment owes nothing.
- **It is held to a third of `budget_chars`**, outside what the reply of one design is held to, and at least 600 characters. In
  the reply of every design it is part of what is held to `budget_chars`, and each design has a share of the rest. Over that, each part names one, then none; then `how` is left out; then the last rows,
  each named in `not_shown`. A count is always whole.
- **It is absent** when nothing is open and every design was read.
- **When the time of the call ran out** first, on one design, it holds `not_computed`, the second sentence below, and nothing
  else.

```text
What is open now, one row for each design with something open. `increment` is the one being worked on, worked out as `what_next` does; `moved_last` is another one a change was recorded for later. `to_close`: every step is done, and closing it is the owner's. `broken`: a defect that reads open and that no recorded change may have fixed. `cause_not_looked_for`: a defect nobody has looked for the cause of. `fix_not_confirmed`: a recorded change may have fixed the defect, and nothing says that it did; ask, then draw INVALIDATES from the change to the finding. `waits_for_a_person`: a question put to someone, or a decision they were asked to settle. `not_moved`: an increment that was begun, or a broken thing, that nothing recorded has touched for 28 days. A `count` is whole, and `first` names a few. To go on in one design, pass its id as `member`.
```

```text
The time of the call ran out before what is open was read. Call again with a larger `time_budget_ms`.
```

**A worked example.** The hub "The mill" has two members, "The dam", with a leak recorded on 2 November, and "The farm", with
nothing open. On 28 December `loop_status` on the hub holds:

```json
{
  "designs": [
    {
      "design": "0123456789abcdef",
      "increment": {
        "id": "epoch:wheel",
        "name": "The wheel turns",
        "next": [
          {
            "id": "cap:brake",
            "name": "A brake"
          }
        ],
        "steps_done": 2,
        "steps_left": 1
      },
      "name": "The mill",
      "waits_for_a_person": {
        "count": 1,
        "first": [
          {
            "contributor_id": "who:ann",
            "id": "q:wood",
            "name": "Oak or elm?"
          }
        ]
      }
    },
    {
      "broken": {
        "count": 1,
        "first": [
          {
            "id": "fedcba9876543210:fact:leak",
            "name": "It leaks at the gate"
          }
        ]
      },
      "design": "fedcba9876543210",
      "name": "The dam",
      "not_moved": {
        "count": 1,
        "first": [
          {
            "id": "fedcba9876543210:fact:leak",
            "name": "It leaks at the gate",
            "since": "2026-11-02"
          }
        ]
      }
    }
  ],
  "how": "What is open now, one row for each design with something open. `increment` is the one being worked on, worked out as `what_next` does; `moved_last` is another one a change was recorded for later. `to_close`: every step is done, and closing it is the owner's. `broken`: a defect that reads open and that no recorded change may have fixed. `cause_not_looked_for`: a defect nobody has looked for the cause of. `fix_not_confirmed`: a recorded change may have fixed the defect, and nothing says that it did; ask, then draw INVALIDATES from the change to the finding. `waits_for_a_person`: a question put to someone, or a decision they were asked to settle. `not_moved`: an increment that was begun, or a broken thing, that nothing recorded has touched for 28 days. A `count` is whole, and `first` names a few. To go on in one design, pass its id as `member`.",
  "nothing_open_in": 1
}
```

**What it costs.** On a hub each design is found once more, one held at a time, for at most 5 seconds in all
(`hub::place::OPEN_TIME`), a time of its own so that a slow reading never leaves `stands_to_others` partial. A design closed
since the program started is not opened for it: what was open in it as it was closed is kept, with the days, and how long ago
they are is worked out when it is asked.

**How it is held.** One row of `fields` in `crates/tools/tests/shared/added.json` and the row of `loop_status` in the table
"The additions". The reading by `crates/checks/tests/what_is_open_now.rs`; which designs are read by
`crates/hub/tests/alone/places.rs` and `crates/callpath/tests/alone/on_a_hub.rs`; the sentences, the worked example and what is
left out for size by the unit tests of `tools`' `open_now.rs` and by `crates/tools/tests/alone/replies_from_checks.rs`; and the
whole over HTTP in `crates/host/tests/over_http.rs`, `one_question_about_a_hub_says_what_is_open_in_each_of_its_designs`.

### `loop_status`: the reply field `designs_tied`

Added on 2027-01-01, on the owner's word of 2026-12-31 that the links between a hub's designs are made by flo2-core as the work is
recorded, and that nobody has to say that two projects belong together. Somebody reviews a pull request of one project and then
one of another that goes with it, and the records say so in their text. Here it is added up: which two designs of a hub are tied
together, by how many records, and by what.

**Where it is asked.** On a person's own machine, of a hub: the design that pins others, whose exports are read beside it. It
stands in the reply of `loop_status` on the hub itself and in no design's own. Behind a trusted gateway it is absent: there each
design would have to be opened for it.

**What ties two designs.** A record of one that names the other; and a record of the hub that names both. A tie to the hub itself is
none, since it pins them all. A record names a design by

- a pull request or an issue of its repository, as `named_in_text` reads one: the repository is the `source` of the hub's pin;
- the id of a record of it, where no other design the hub pins holds a record of that id, or where the id is written with the
  design's in front (`<design>:<id>`, or `xref:<design>:<id>`);
- a link to the pin or to a reference kept of it.

A person, a pin, a reference and an acknowledged finding are no work of a design: none ties anything, and none is tied to. What
could be meant of two designs ties neither. **A record that names more than five designs is a list**, of what was released or moved
together, and ties none; `lists_left_out` counts them.

| Member | What it holds |
|---|---|
| `count` | how many pairs of designs are tied |
| `no_design_says_so` | how many of them neither design pins the other in |
| `link` | that what is read from a text is not confirmed |
| `first` | the pairs, those with the most records first, as many as fit and at least one |
| `lists_left_out` | how many records named more than five designs; absent when none |
| `not_read` | each design that was not read, with why (`design`, `why`); absent when every one was |
| `how` | what the rows say, and what to do |

A row holds `designs`, the two with their ids and names; `records`, how many records tie them; `linked`, how many of those by a
link that is drawn; `first`, three of the records, those that name a pull request first, a member's with its design in front of
the id; `pull_requests`, how many of either's are named and the three named most often, absent when none is; and `said`, what
either design's pins say of the other (`by`, `relation`), absent when neither pins the other.

- **It is told and owes nothing**: `clean` and `next` stay. That two projects are worked on together is no statement of how they
  stand to one another, which a person makes.
- **Nothing is stored.** It is worked out each time from the records as they are, so a link drawn since, or a text put right, is
  in the next reply.
- **It is held to a sixth of `budget_chars`**, and at least 600 characters. The counts are always whole.
- **It is absent** when no two designs are tied and every one was read.

```text
Each row is two designs of this hub that records tie together: a record of one names the other, or a record here names both, by a pull request of its repository, by a record's id, or by a link. `linked` counts the records where the link is drawn; the rest name it in their text, and nobody has confirmed it. `said` is what either design's pins say of the other. A row without it is two projects that are worked on together and no design says so: where the person says that one needs the other, call `external_dependency` in the design that does, with `relation` `uses`. Read the rows before work in one of the two that may touch the other. A record that names more than five designs is a list and ties none (`lists_left_out`).
```

**A worked example.** The hub "The mill" pins "The farm" and "The dam". The dam recorded its new gate, which goes in after
valley/farm#7, and the mill a fact that is linked to both pins. Neither design pins the other.

```json
{
  "count": 1,
  "first": [
    {
      "designs": [
        {
          "design": "1111111111111111",
          "name": "The farm"
        },
        {
          "design": "fedcba9876543210",
          "name": "The dam"
        }
      ],
      "first": [
        {
          "id": "fact:sluice",
          "name": "The sluice opens before sowing"
        },
        {
          "id": "fedcba9876543210:chg:gate",
          "name": "The new gate"
        }
      ],
      "linked": 1,
      "pull_requests": {
        "count": 1,
        "first": [
          "valley/farm#7"
        ]
      },
      "records": 2
    }
  ],
  "how": "Each row is two designs of this hub that records tie together: a record of one names the other, or a record here names both, by a pull request of its repository, by a record's id, or by a link. `linked` counts the records where the link is drawn; the rest name it in their text, and nobody has confirmed it. `said` is what either design's pins say of the other. A row without it is two projects that are worked on together and no design says so: where the person says that one needs the other, call `external_dependency` in the design that does, with `relation` `uses`. Read the rows before work in one of the two that may touch the other. A record that names more than five designs is a list and ties none (`lists_left_out`).",
  "link": "from the text, not confirmed",
  "no_design_says_so": 1
}
```

**What it costs.** The hub's records are read once, and the export of each pinned design, which the call has read already for
`stands_to_others`, is not read again. It has 5 seconds at most, a time of its own (`hub::place::PLACES_TIME`); a design not read
by then is named in `not_read`. On a hub of 28 designs with 6 MB of exports the whole call took about 0.4 seconds (2027-01-01).

**How it is held.** One row of `fields` in `crates/tools/tests/shared/added.json` and the row of `loop_status` in the table
"The additions". What a record names, whose it is and the adding up are `hub`'s, held by `crates/hub/tests/alone/tied.rs` on
stand-ins for every other module; that it is asked once for a call by `crates/callpath/tests/alone/on_a_hub.rs`; the sentences, the
worked example and the size by the unit tests of `tools`' `designs_tied.rs`; and the whole, from records written to the reply, by
`crates/host/tests/a_hub_on_one_machine.rs`, `a_hub_shows_which_of_its_designs_the_records_tie_together`.

### `graph_report`: the argument `page`

Added on 2026-12-28, as the third step of the increment "a hub on one machine is read whole, linked and seen", on the owner's
word that the page of a hub is a plain one flo2-core writes itself. A person who runs no program and has no account is given one
file; it opens in any browser and fetches nothing. Its published description, word for word:

```json
"page": {
  "additionalProperties": false,
  "default": null,
  "description": "ONE PAGE FILE FOR A PERSON WHO DOES NOT RUN THIS: written on this machine, opened in any browser, fetching nothing. It shows this design and each design it pins, how they stand to one another, the parts of each, and which part is told in a design of its own; and, where `lists` asks, what is decided, required or ruled in each. The reply says what is on it. Whoever has the file reads all of it, so ask the person what goes on it first. The same call makes it again. Pass it alone. flo2-core's own: reflow2 0.105.0 does not take it.",
  "properties": {
    "path": {
      "description": "Where the page goes, as `hub.html`. An earlier page there is replaced; anything else there is not.",
      "type": "string"
    },
    "lists": {
      "default": [],
      "description": "What is listed of each design, in its own words: `decisions` in force, `requirements` a person accepted, `rules` and constraints; and `standing`, how each design stands: counts of what is open and owed in it, with no names. Left out, none: the picture and the parts alone.",
      "items": {
        "enum": [
          "decisions",
          "requirements",
          "rules",
          "standing"
        ],
        "type": "string"
      },
      "type": "array"
    },
    "leave_out": {
      "default": [],
      "description": "Ids to hold back: a design (all of it), a part (with what is in it), a decision, a requirement or a rule. One that is nothing on the page is refused, and nothing is written.",
      "items": {
        "type": "string"
      },
      "type": "array"
    }
  },
  "required": [
    "path"
  ],
  "type": [
    "object",
    "null"
  ]
}
```

**What is on the page.** The design the call runs on, each design it pins, and each that only one of those names. How they
stand to one another, from their pins: each design stands in a row below every design that names it `part_of` or `uses`, with a
line of its own kind for each of the two. A design nobody names either way stands apart, under words that say so, or that it
belongs to nothing where a person said that; one that names others itself stands in the first row, with the same words on it, so
that no line is missing. A design that could not be read is there by the name its pin gives it, says that it
was not read, and has the place its pin gives it. A dependency that is no design, a library or a contractor's catalogue, is
listed as what else they rest on. Opened, a design shows what it is about, its parts inside one another, and, on each part that
holds the pin of a design of its own (a `CONTAINS` link), the way into that design.

**Its rules.**

1. *The person says what goes on it.* Records can hold what is not meant for everybody. Left alone, the page holds the picture
   and the parts, and of decisions, requirements and rules it says nothing; `lists` names each kind that goes on. `leave_out`
   holds back a design, a part with the parts in it, a decision, a requirement, a rule, or a dependency that is no design, by
   its id, or by `<design>:<id>` for the one design. A design left out takes with it those only it named, and every line to it.
2. *A slip shows nothing.* An id in `leave_out` that is nothing that could be on the page is refused, and nothing is written.
   Where the page still names something left out in words of its own, the reply says where (`named_still`, the first ten). Where
   it shows more than the page it replaces, by a list or by fewer things left out, the reply says so (`shows_more_than_before`).
3. *Only what stands is on it.* A decision that is accepted and not withdrawn; a requirement a person accepted; a rule or a
   constraint in force. A record at `proposed` is on no list.
4. *Pass it alone.* No other argument shapes a page, so one beside it is refused.
5. *Where a path is served, a page is written*, as `export_graph`'s `path`: on a person's own machine, from the folder the
   program was started in. A hosted server refuses it, and so does one started read-only. A design
   another pins is read from its export there, on a call that may write nothing, so `member` gives no page of one: the page of
   the design that pins it shows it, and `leave_out` takes the others off. An earlier page at the path is
   replaced, and any other file there is refused and left as it is.
6. *What a design was not read for is said in the reply and not on the page*, since it can name a place on the machine.
7. *It is as old as the day it was made*, which it says. The same call makes it again.
8. *How a design stands is said in counts* (added 2026-12-29, on the owner's word), where `lists` asks for `standing`: the counts
   `loop_status` gives of the same design, from the same checks. They name no record, so nothing held back comes onto the page
   that way; what was left out is still counted. A design whose counts were not worked out in time is on the page all the same,
   and says so. How the exported file stands is said of the design the page is of and of no other: an export does not say which
   store it came from.

**The reply** holds `page` and nothing else of `graph_report`'s:

```json
{
  "page": {
    "path": "hub.html",
    "bytes": 28114,
    "replaced_a_page": false,
    "made_on": "2026-12-28",
    "lists": ["decisions"],
    "designs": [
      {"design": "0123456789abcdef", "name": "The mill", "parts": 6, "decisions": 2},
      {"design": "1111111111111111", "name": "The dam", "parts": 1, "decisions": 0}
    ],
    "not_read": [{"design": "2222222222222222", "name": "The lock", "why": "its pin names no export"}],
    "no_place": [],
    "left_out": 1,
    "next": "Tell the person what is on the page and what is not, and have them look at it before it goes to anybody: whoever has the file reads all of it. The same call makes it again, in place of this one."
  }
}
```

**What a page holds, for a program that draws it.** The words of the designs stand apart from the drawing, in one block of JSON
in the file, `<script type="application/json" id="designs">`, so another program's drawing can take them over. A page starts
with `<!doctype html>` and, on the next line, `<!-- flo2-core page 1 -->`; the number goes up when the shape below changes in a
way that a reader of it would get wrong, and a field may be added without that.

| Field | What it is |
|---|---|
| `version` | 1, the number the page starts with |
| `made_on`, `made_by` | the day, and the program with its version |
| `of` | the id of the design the page was asked of; it is the first of `designs` |
| `lists` | the lists that were asked for |
| `left_out` | how many things were held back. What they are is not said |
| `designs[].id`, `.name` | the design's id; and what its own project record calls it, or else what whoever serves it does, or else what a pin does |
| `designs[].row` | 0 for the design asked of, and for each other one more than the lowest that names it; null where none does. A link that closes a circle moves nothing |
| `designs[].belongs_to_nothing` | true where a person said so |
| `designs[].not_read` | true, and then none of the fields below |
| `designs[].about` | what it is about, or null |
| `designs[].parts[]` | `id`, `name`, `purpose`; `within`, the id of the part it is in, or null; and `told_in`, the ids of the designs that are its own |
| `designs[].names[]` | each pin: `name`; `design`, the id of the design it names, or null for what is no design; `part_of` and `uses`, what it says that design is to this one |
| `designs[].standing` | only where it was asked for, and only of a design that was read: null when it was not worked out in time, else the counts `broken`, `cause_not_looked_for`, `fix_not_confirmed`, `to_close`, `waits_for_a_person` and `not_moved`, as `loop_status` counts them in `open_now`, and `unproven_capabilities`, `unsurfaced_gaps` and `structural_defects`, as its fields of those names; each of the last two is null when it was not worked out |
| `designs[].exported_file` | only where `standing` was asked for, on the first of `designs`, and where it was exported to a file: the `standing` of `loop_status`' field `exported_file`, one of `current`, `behind`, `changed`, `changed_and_behind`, `missing`, `unreadable` |
| `designs[].decisions[]`, `.requirements[]`, `.rules[]` | each only where it was asked for: `id`, `name`, `words`, and `accepted_on`, the day, or null |

**What it costs.** Each design is read once more, one held at a time, within the time of a call; on a person's own machine a
pinned design is read from its export. None of it is read on any other call of `graph_report`. Where `standing` is asked for, each
design's checks run too, for the first half of that time at most, so that the counts never cost the page a design.

**How it is held.** The argument and the field are rows of `crates/tools/tests/shared/added.json`. What is drawn of one design by
`crates/checks/tests/what_is_drawn.rs`; which designs are read and where each stands by `crates/hub/tests/alone/picture.rs`;
what goes on the page, what is held back and which file is replaced by `crates/tools/tests/alone/pages.rs` and the unit tests of
`tools`' `on_checks/page.rs`; that it is read only when it is asked for by `crates/callpath/tests/alone/on_a_hub.rs`; and the
whole, by the one-shot call alone, by `crates/host/tests/a_hub_on_one_machine.rs`,
`a_page_shows_a_hub_of_four_with_the_way_from_a_part_into_its_own_design`.

### `add_capability`: the argument `coverage`

Added on 2026-12-23, on the owner's word that a part is never read as the whole. `satisfies` draws the link in this call,
and nothing in the call could say how much of the requirement it covers; a `satisfies` item of `draw_edges` could. Its
published description, word for word:

```json
"coverage": {
  "default": null,
  "description": "HOW MUCH of the requirement `satisfies` names this capability covers: `full` (all of it), `partial`, or `planned` (a promise). Kept on the SATISFIES link, whatever else it holds kept with it. Left out, the link does not say, and the requirement reads as not said, not as delivered, once this is built and checked: say it only as the person said it. Refused without `satisfies`. flo2-core's own: reflow2 0.105.0 does not take it.",
  "enum": ["full", "partial", "planned", null],
  "type": ["string", "null"]
}
```

It is put on the link, with whatever the link already holds kept, so sending `satisfies` and `coverage` for a link that is
there says it of that link. Sent without `satisfies` it is refused and nothing is written, since there is nothing it is
said of; a value that is none of the three is refused as any such value is.

### `add_verification`: the argument `does_not_show`

Added on 2026-12-23, on the owner's word. Its published description, word for word, the same on
`set_verification_status`:

```json
"does_not_show": {
  "default": null,
  "description": "WHAT THIS CHECK DID NOT SHOW, in words: the cases not tried, the parts left as they were. Put it here and not only in `findings`, which nothing reads: a requirement that reads delivered on this check then says so, in every report that says what is delivered. Left out, what stands stays, a later passing run included, and the reply says so. Send an empty string when a run has shown all of it. flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["string", "null"]
}
```

**Its rules.**

1. *What it holds is the check's, as `findings` is*: one text, kept on the Verification under the argument's name. It
   needs no `status`: what a check leaves out may be known before it runs.
2. *A call that says nothing of it leaves it standing*, a later passing run included. Clearing it on such a run would
   read silence as a showing, which is the fault this answers; leaving it costs one word from whoever saw it shown. The
   reply says that it stands, in `still_does_not_show`.
3. *Sent empty it is taken off.* On `add_verification` a null does the same, as a null does every field of that tool, and
   the reply's `unset` names it; on `set_verification_status` a null is a field left out, as it is for `findings`.
4. *Only a passing check on which a requirement reads delivered is spoken of.* A requirement rests on the passing checks of
   the functions that deliver it, or, for a function with none of its own, on those of the parts it is allocated to; and,
   split into others, on theirs. A check of the requirement itself makes nothing read delivered, so it is not among them.

reflow2 0.105.0's schema, which flo2-core's is a copy of, does not declare the property. Both programs name an undeclared
property and keep it: a file that holds one goes into reflow2 0.105.0 and comes back out with it
([interface 11](11-the-import-and-export-file.md), section 3). `reconcile_verification` does not take it: it compares a
run's outcomes with the design and never edits a check.

### `set_verification_status`: the argument `does_not_show`

The same argument, on the tool that records a run of a check that is there:

```json
"does_not_show": {
  "default": null,
  "description": "WHAT THIS CHECK DID NOT SHOW, in words: the cases not tried, the parts left as they were. Put it here and not only in `findings`, which nothing reads: a requirement that reads delivered on this check then says so, in every report that says what is delivered. Left out, what stands stays, a later passing run included, and the reply says so. Send an empty string when a run has shown all of it. flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": ["string", "null"]
}
```

### `reconcile_artifacts`: the argument `source`

Added on 2026-12-28, as the fourth part of the increment "a thing is written once in the design it is about", on the owner's
choice of 2026-12-27: a design keeps the version of its source it describes, the caller hands over the list of what changed
since, and flo2-core opens no repository. It serves a set of drawings or a supplier's document as well as a repository. Its
published description, word for word:

```json
"source": {
  "additionalProperties": false,
  "default": null,
  "description": "WHICH VERSION OF ITS SOURCE THIS DESIGN DESCRIBES, and what changed in the source since. The source is what the design was read from or is built into and that moves on without it: a repository, a set of drawings, a supplier's document. Nothing here opens it: you say what version it is at now and what changed. The reply says which version the design describes; with `changed`, which records those files stand behind, and which files no record knows. Use it before you rely on the design of something others change. Pass it alone. flo2-core's own: reflow2 0.105.0 does not take it.",
  "properties": {
    "version": {
      "description": "The version the source is at now, whole, as the source names it: a commit, an issue of a drawing set, the date of a document.",
      "type": "string"
    },
    "name": {
      "default": null,
      "description": "What the source is called. Needed the first time, and where the design describes several.",
      "type": [
        "string",
        "null"
      ]
    },
    "changed": {
      "default": null,
      "description": "Each file that changed from the version the design describes to this one, by the path or name the design registers it under: added, altered, taken away, and both names of one renamed. An empty list says nothing changed.",
      "items": {
        "type": "string"
      },
      "type": [
        "array",
        "null"
      ]
    },
    "describes": {
      "default": false,
      "description": "True once the design agrees with `version`: from now on it says it describes that one.",
      "type": "boolean"
    }
  },
  "required": [
    "version"
  ],
  "type": [
    "object",
    "null"
  ]
}
```

**What is kept.** One Resource for each source, of the `resource_type` `described-source`, with the source's `name` and, as its
`version`, the version described; the design's project contains it. No type and no property is new, so reflow2 0.105.0 reads such
a design as it reads any. It is no pin: `external_dependency` says which version of another design this one *depends on*.

**What the reply holds**, in `source` alone:

| Member | What it holds |
|---|---|
| `name`, `now` | the source, and the version the call said it is at |
| `describes` | the version the design describes, after this call; null when nothing says |
| `is_behind` | whether the two differ; null when nothing says which version is described |
| `described_before` | on the call that moved it: the version it described until then |
| `stands_behind`, `stands_behind_count` | with `changed`: each file the design knows, with the registered files that cover it (`artifacts`: at its own location, or else at the nearest folder above it) and what those stand behind (`records`: the far ends of their REALIZES, SPECIFIES, DOCUMENTS and IMPLEMENTS links) |
| `unknown`, `unknown_count` | with `changed`: the files no registered file covers. One a decision has withdrawn covers nothing |
| `propagation_seeds` | with `changed`: every record of `stands_behind`, for `propagate_from` |
| `next` | what to do, one of the four sentences below |

**Its rules.**

1. *It is sent alone*, but for `budget_chars`: it is another question than the comparison of checksums, and does not count as
   a run of that one.
2. *Two versions are the same when their texts are.* A shortened commit is another text than the whole one.
3. *A design says it describes a version only when told so* (`describes`), and moves from one to another only on a call that
   says what changed between them, if only that nothing did: a version left behind unsaid is how a design comes to claim what
   it does not hold. What it said before is kept, as every revise keeps it.
4. *A design of several sources* is asked about one at a time, by `name`.
5. *A version is said for the design it is of.* Through a hub, `member` aims the call at one of its designs.

Word for word, `next` when nothing says which version is described; when the design is behind and the call did not say what
changed; when it did; and when the design describes this version:

```text
Nothing says which version of this source the design describes, so how far behind it is cannot be said. Once the design agrees with a version, make this call with that `version`, `name` and `describes` true.
```

```text
The design is behind this source. List what changed in it from the version the design describes to this one, and make this call again with that list in `changed`: each file added, altered or taken away, and of one that was renamed both names.
```

```text
The design is behind this source. For each row of `stands_behind`, read the file and what its `records` say, and revise what no longer holds; read each file in `unknown`, and adopt from it what the design should know. Then make this call again with `changed` and `describes` true.
```

```text
The design describes this version of the source.
```

**How it is held.** A row of `ADDED` in `crates/tools/src/list.rs`, a row of `fields` in `crates/tools/tests/shared/added.json` and
the row of `reconcile_artifacts` in the table "The additions". What stands behind a file by `crates/reconcile/src/changed/tests.rs`,
what is kept by the unit tests of `kinds`' `common/described_source.rs`, the refusals and the sentences by
`crates/tools/tests/alone/the_asks.rs`, and all of it on a hub of three designs by `crates/host/tests/a_thing_is_written_once.rs`.

### `add_change_event`: the argument `finishes`

Added on 2026-12-28, as the second step of the increment "several sessions work one plan without losing each other's
work". Its published description, word for word:

```json
"finishes": {
  "default": null,
  "description": "THE STEPS THIS CHANGE FINISHES: items scheduled for an open increment, each by its id. The reply's `finishes` says whether each now reads done and, if not, what is missing. Nothing is marked: a step reads done by its evidence (a function built and checked, a check that passes, a decision accepted). An idea scheduled as a step reads done when what it `became`, scheduled with it, is delivered. Left out, the reply asks about the open steps this change touches. flo2-core's own: reflow2 0.105.0 does not take it.",
  "items": {
    "additionalProperties": false,
    "properties": {
      "item_id": {
        "description": "The step's id.",
        "type": "string"
      },
      "became": {
        "default": [],
        "description": "For an idea (a Decision): the functions or requirements that carry it out. Each is linked to it and scheduled with it.",
        "items": {
          "type": "string"
        },
        "type": "array"
      }
    },
    "required": [
      "item_id"
    ],
    "type": "object"
  },
  "type": [
    "array",
    "null"
  ]
}
```

**When a step reads done.** A step is an item scheduled for an increment. It is never marked: it reads done by its own
evidence, in every report that says what is delivered.

| The step | Reads done when |
|---|---|
| a Requirement, a Capability, a Question | as before: delivered; built and checked; answered |
| a Verification | it reads `passing` |
| a Decision that is no idea | it reads `accepted` |
| a Decision whose `kind` is `exploratory`: an idea | it reads `accepted`, and every requirement and function it became (EVOLVES_INTO) that is scheduled for the same moment is delivered, at least one. An idea is accepted before anything of it is built, so accepting it finishes nothing. What it became that is scheduled elsewhere or nowhere is not asked about |
| a Decision turned down or replaced (`rejected`, `superseded`) | it is owed nothing, and reads `discontinued` |

**What naming a step does.** The change is drawn CHANGED to it, if `affected` does not say so already. For an idea,
`became` draws an EVOLVES_INTO to each requirement or function named and schedules each for the open increments the idea
is scheduled for, with the idea's own claim; a link that is there is left as it is. Everything is refused, and nothing
written, when a step is scheduled for no open increment, is named twice, or is not there; when `became` stands beside a
step that is no Decision; and when what it names is no Requirement or Capability of the design.

**The reply field `finishes`** is there when the argument was sent: for each step and each open increment it is scheduled
for, its `item_id`, the `epoch_id`, `reads_done`, and, when it does not, `missing`: one sentence for each thing that is not
there, with the tool that brings it. Naming a step does not override its evidence.

**The reply field `steps_not_named`** is there when the change touches the work of a step that does not read done and was
not named: the step itself, a file or a check of it, or what satisfies it. It holds how many there are (`count`), the
first 10 (`items`), and one `ask`. It is a question and no debt: a change that is part of a step's work answers it by
going on. What a named idea became is not asked about.

**None of it needs git**, a merge or a commit: the wall that was built and looked at finishes its step as the program that
was built and tested does.

### `add_constraint`: the argument `calculation`

Added on 2026-12-31, as the first step of the increment "a decision shows what it rests on and what undoing it costs". Its
published description, word for word:

```json
"calculation": {
  "default": null,
  "description": "WORK THE LIMIT OUT, exactly and with units, in place of `limit`: the calculation is kept as an Artifact, which `limit_source` then names, and the number is worked out again, in the same write, whenever a quantity it takes changes. The reply's `worked_out` gives the number and the working. Refused, with nothing written, when units do not go together. Roots, statistics and lists are flo2-calc's. flo2-core's own: reflow2 0.105.0 does not take it.",
  "additionalProperties": false,
  "properties": {
    "formula": {
      "description": "Over the names of `inputs`: `capacity / draw`. Also ( ) + - * ^, `min`, `max`, `abs`, `round(x, 2)`, `convert(x, km)`. A number that has a unit or an origin is an input, not part of the formula.",
      "type": "string"
    },
    "result": {
      "default": null,
      "description": "What the answer is called.",
      "type": [
        "string",
        "null"
      ]
    },
    "unit": {
      "default": null,
      "description": "The unit the answer is wanted in.",
      "type": [
        "string",
        "null"
      ]
    },
    "inputs": {
      "items": {
        "additionalProperties": false,
        "properties": {
          "name": {
            "description": "What the formula calls it.",
            "type": "string"
          },
          "from": {
            "default": null,
            "description": "The id of the quantity (a Constraint with a `limit`) or kept calculation whose number it is; the answer then follows it when it changes. In place of `value`, `unit` and `source`.",
            "type": [
              "string",
              "null"
            ]
          },
          "value": {
            "default": null,
            "description": "`5200 mAh`, or a number with `unit` beside it.",
            "type": [
              "string",
              "number",
              "null"
            ]
          },
          "unit": {
            "default": null,
            "type": [
              "string",
              "null"
            ]
          },
          "source": {
            "default": null,
            "description": "Where the value came from: a data sheet, a measurement, who said it.",
            "type": [
              "string",
              "null"
            ]
          }
        },
        "required": [
          "name"
        ],
        "type": "object"
      },
      "type": "array"
    }
  },
  "required": [
    "formula"
  ],
  "type": [
    "object",
    "null"
  ]
}
```

- **It is in place of `limit`**, and says itself where the number came from, so `limit`, `limit_basis` and `limit_source`
  are refused beside it. The number goes in the quantity's `unit`, the one sent or the one it has.
- **The kept calculation** is the Artifact `art:calculation:<the quantity's id>`: its text can be run again by itself, it
  DEPENDS_ON each quantity it took, and it DOCUMENTS this one ([detailed design 6](../detailed-design/06-kinds.md),
  section 3, "A number worked out, and kept in step").
- **Sent again**, it works the number out anew under the same record; what it held is kept.
- **Refused, with nothing written:** a formula that does not read, a name with no input or an input not used, units that
  do not go together, an answer that is true or false, a number that would rest on itself, and what `calc` does not work
  out yet, where the refusal names the helper flo2-calc.
- **A `limit` or another `unit` sent later without a calculation** is refused while the number is worked out, unless
  `limit_source` says where it comes from now.

The reply holds `worked_out`, a list of one: `calculation` (the Artifact's id), `result`, `value`, `exact` where the value
is rounded, `formula`, `working`, and `inputs_without_source` where an input says nothing of where it came from.

### `add_decision`: the argument `calculations`

Added on 2026-12-31, with the last. Its published description, word for word:

```json
"calculations": {
  "default": null,
  "description": "THE NUMBERS THIS DECISION RESTS ON, worked out here, exactly and with units, instead of beforehand: each calculation is kept as an Artifact that DOCUMENTS the decision, and is worked out again whenever a quantity it takes changes. The reply's `worked_out` gives each number and its working. Refused, with nothing written, when units do not go together. Roots, statistics and lists are flo2-calc's. flo2-core's own: reflow2 0.105.0 does not take it.",
  "items": {
    "additionalProperties": false,
    "properties": {
      "formula": {
        "description": "Over the names of `inputs`: `capacity / draw`. Also ( ) + - * ^, `min`, `max`, `abs`, `round(x, 2)`, `convert(x, km)`. A number that has a unit or an origin is an input, not part of the formula.",
        "type": "string"
      },
      "result": {
        "default": null,
        "description": "What the number is called: `flight_time`. Sent again under this name, it is worked out anew.",
        "type": [
          "string",
          "null"
        ]
      },
      "unit": {
        "default": null,
        "description": "The unit the answer is wanted in.",
        "type": [
          "string",
          "null"
        ]
      },
      "inputs": {
        "items": {
          "additionalProperties": false,
          "properties": {
            "name": {
              "description": "What the formula calls it.",
              "type": "string"
            },
            "from": {
              "default": null,
              "description": "The id of the quantity (a Constraint with a `limit`) or kept calculation whose number it is; the answer then follows it when it changes. In place of `value`, `unit` and `source`.",
              "type": [
                "string",
                "null"
              ]
            },
            "value": {
              "default": null,
              "description": "`5200 mAh`, or a number with `unit` beside it.",
              "type": [
                "string",
                "number",
                "null"
              ]
            },
            "unit": {
              "default": null,
              "type": [
                "string",
                "null"
              ]
            },
            "source": {
              "default": null,
              "description": "Where the value came from: a data sheet, a measurement, who said it.",
              "type": [
                "string",
                "null"
              ]
            }
          },
          "required": [
            "name"
          ],
          "type": "object"
        },
        "type": "array"
      }
    },
    "required": [
      "formula",
      "result"
    ],
    "type": "object"
  },
  "type": [
    "array",
    "null"
  ]
}
```

Each is kept as `art:calculation:<the decision's id>:<result>`. A call that sends some leaves the others as they are. The
decision's own words are not changed: the number stands in the calculation that DOCUMENTS it. The reply's `worked_out` is
as above, one for each, in the order sent.

### Every write: the reply field `worked_out_again`

Added on 2026-12-31. A quantity that changes, whichever tool changes it, has every calculation that took it worked out
again in the same write, with the quantities those give and what took them in turn. The reply then lists each:

| Member | Holds |
|---|---|
| `calculation`, `result` | the kept calculation and what its number is called |
| `was`, `now` | the number before and after, with its unit |
| `rests_on_it` | the quantities and decisions that rest on it, by id |
| `not_worked_out` | in place of `now`: why it could not be. It stands as it was, and `loop_status` lists it as owed a re-run |

The field is absent when no number moved. An import sets nothing off.

### How a budget stands

Added on 2026-12-31. `closure_report` says of each budget whether it closes. The field `each_budget` beside its legs
gives the numbers, one entry for each quantity with parts that contribute to it. The reply of a write that moved a budget
holds `budgets_moved`, the same for the budgets it moved, whichever tool wrote.

| Member | Holds |
|---|---|
| `budget`, `name`, `unit`, `direction`, `limit` | the quantity whose limit is shared out |
| `judged_on`, `total` | what is held against the limit, and how it was made: the `sum`, the heaviest `path`, or the worst of `each` |
| `left` | how much of the limit is left; below zero when it is crossed |
| `margin`, `margin_is_kept` | the margin the owner asked for, and whether that much is left |
| `reads` | `within`, `exceeded`, `incomplete` (a part gives nothing that can be added) or `no_limit` |
| `parts` | how many parts it binds |
| `parts_with_no_value`, `parts_with_no_source`, `parts_in_another_unit` | the parts to go back to, by id. The last are left out of the total |
| `no_total_because` | why there is no total, when there is none |
| `rests_on_it` | the decisions that rest on it: those a link joins with it, and those a kept calculation that used it documents |
| `was` | on a write's reply: its `total`, `left` and `reads` before. Absent for a budget that is new |

What is missing is left out of an entry. A withdrawn part adds nothing and is not counted.

The numbers are added and compared as the decimals they were written as, here and in every check that reads a budget: parts
of 0.1 and 0.2 meet a limit of 0.3, and leave 0.

**A share that follows.** A contribution whose `source` is the id of a quantity of the design takes that quantity's number
when no `contribution` is given, told in the budget's unit. From then on it moves with the quantity in the same write, and
so does the budget. A contribution that says a number of its own stays as it was said, whatever its `source` names. When
the quantity holds no number any more, its parts are named as giving none.

### Where a decision's number came from

Added on 2026-12-31. A number a decision states with a unit is named until it says where it came from. The reply of a write
that touched such a decision holds `origin_not_said`, whichever tool wrote; `loop_status` holds `numbers_with_no_origin`,
the same for the whole design. The write is made all the same: a number is named and never refused.

| Member | Holds |
|---|---|
| `count`, `in_decisions` | how many such numbers there are, and in how many decisions |
| `decisions` | the first five: `decision`, `name` and `numbers`, each with the `number` as it is read ("12 ft") and the id a person's answer is given under, `answer_under` |
| `how` | what to do |
| `not_computed` | in place of the others on `loop_status`, when the call was stopped before every decision was read |

**Which numbers.** A length, a weight, a time, a current, a price: a number with a unit, or with the sign of a currency, in the
name, the words or the rationale of a decision that is accepted, or that is proposed and is no idea (`kind` `exploratory`).
Passed over are a date, a version, an id, a count of things, a share in per cent, a size in bytes, a span of days or more, and
what stands between quotation marks. A decision that is withdrawn is not asked, and neither is what a person said of a finding.

**What is an origin.** A record joined to the decision, whichever way the link runs, that gives the same number in the same unit,
to the places the decision states it to: "17.3 min" is given by a calculation that says 17.333 min. It may be a quantity (its
`limit` and `unit`), a kept calculation or another Artifact, a finding, a check, a resource, a piece of a source, a
requirement or a question. Another decision is none, since its number would need an origin too. Or a person's answer, through
`acknowledge_gaps`: it is about that one number, so another number in its place is asked about anew.

Its tests: `crates/checks/tests/a_number_with_no_origin.rs` on a small bridge, and `crates/host/tests/a_number_is_worked_out.rs`
over the program's own call path.

### What a record's text names

Added on 2026-12-31, reported from use (F-007). A record's text often names another record by its id, and nobody draws the
link. flo2-core shows the two as linked itself, marked `from the text, not confirmed`: in `named_in_text` on a
record read with its links and on `loop_status`, and in `names_not_linked` on the reply of the write that wrote the text. It is
worked out from the text each time and stored nowhere, on the owner's word: it holds for records already written, and stays
right when the text changes. It says that the one names the other and nothing more, so no report, count, delivery reading or
spread of a change reads it, and an export does not hold it. `clean`, `next` and the findings are left as they are.

| Where | Member | Holds |
|---|---|---|
| all three | `link` | the mark, in those words |
| a write's reply, `loop_status` | `count`, `in_records` | how many such names there are, and in how many records |
| | `records` | the first five, in order of id: `node_id`, `node_type`, `count`, and in `names` the first ten, each with its `node_id`, `node_type` and `name` |
| | `how` | what to do |
| | `not_computed` | in place of the others on `loop_status`, when the call was stopped before every record was read |
| `get_node` with `include_edges` | `names`, `named_by` | the records its text names, and the records whose text names it: each a `count` and the first ten `records` |
| | `may_be_more` | the text index, asked for the 50 records closest to the id, found as many, so more may name it. Never on the pin of a design, for which every record's text is read |

**What counts.** An id is a run of letters, digits and `-_.:/@+#%~` with a `:` inside it, in a property a search reads, and it
counts only when a record of the design has it. An id written with a space or another sign in it is not seen. A link of any
type, either way, ends it: whoever drew it said what the relation is. A snapshot and an acknowledgement name nothing. A write
is told of the records it made and of those whose text it changed, and an import of none.

**A pull request of another project** (added on 2026-12-31, on the owner's word) names the design pinned here that is of its
repository, so the record is shown with that pin. The row has two members more: `design`, the other design's id, which a link
into it is given as `other_design`; and `pull_requests`, those the text names, each as `owner/name#163`. Under `named_by` of a
pin, a record has `pull_requests` alone. An issue is read as a pull request is, since the two are written alike.

- **How it may be written:** `owner/name#163`, `name#163`, `name PR 163`, `name pull request 163`, the same with `!` or `MR`, or its
  web address. Upper and lower case are one.
- **Where it is read:** in every property written in words, and not only those a search reads, since what a review found names
  the pull request as its `source`.
- **Which pin:** the one whose `source` holds the address of that repository, with the same owner when the text says an owner. A
  pin of no design, a repository that more than one pin is of, and a name alone that could be of two owners, name none.
- **What ends it:** a link from the record to the pin, or to any record of that design (`xref:<design>:<record>`).
- **Not seen:** a number with no repository before it ("PR 163", "#163"), a repository no pin here is of, and another design's
  record named by its id.

Its tests: `crates/checks/tests/what_a_records_text_names.rs` on a small pump, and `crates/host/tests/a_record_names_another.rs`
over the program's own call path.

### What rests on a decision

Added on 2026-12-31. The reply of a write that settles a decision holds `rests_on_what_was_settled`, one entry for each,
whichever tool wrote. A write settles a decision when it reads `accepted` after it and did not before, or when an accepted one
newly replaces (OBSOLETES) another that was accepted.

| Member | Holds |
|---|---|
| `decision`, `name` | the decision |
| `built`, `checked` | how many built things rest directly on it, and how many of those a passing check covers |
| `decisions` | how many other decisions do |
| `first` | the first five of them, the decisions first: `node_id`, `node_type`, `name` |
| `replaces` | the accepted decisions it replaces. What rested on them is counted with it. Absent when it replaces none |

**What rests directly on it** is what it governs (GOVERNED_BY) and what depends on it (DEPENDS_ON), one link away. A file is
built; a function is as every report reads it; a requirement is when a function that satisfies it is; anything else when a file
that stands realizes it. What is planned is not counted, nor what was withdrawn, nor what a person said of a finding.

**With five or more the person is asked first.** The write is refused, and nothing of it is kept, unless the decision holds an
answer. The refusal says what rests on it, and the questions: if this is wrong, what does undoing it cost, and is that cost
capped; if it is right, how far does it go. The answer goes to `add_decision` for the same id, in `if_undone`, and the refused
call is then made again. A decision that holds an answer is not asked about again. An import settles nothing: what it brings
was settled where it came from.

### `add_requirement`: the argument `rationale`

Added on 2026-12-31. Optional text: why the need exists, in the words of whoever has it, so that somebody who later finds it in
the way of something can tell whether it may go. It is kept in the field `rationale` that a Requirement has in reflow2 0.105.0
too, where no argument reached it, and reads back wherever the record does. A second call for the same id replaces it, and the
earlier words are kept as those of any other field are; null takes it away. Left out, nothing is written and nothing is refused.
Its published description, word for word:

```json
"rationale": {
  "default": null,
  "description": "WHY THIS IS WANTED, in the words of whoever wants it: what goes wrong without it, or what it makes possible. Later, when it is in the way of something, this is what says whether it may go. Ask for it, and never make one up: left out, nothing is written and `loop_status` counts it once the requirement is accepted. flo2-core's own: reflow2 0.105.0 does not take it.",
  "type": [
    "string",
    "null"
  ]
}
```

### `loop_status`: the reply field `not_said_of_requirements`

Added on 2026-12-31. What the accepted requirements of the design leave unsaid. It is a count with the first few named. It
refuses nothing, `clean` and `next` are as they were, and it is absent where there is nothing to ask.

| Member | Holds |
|---|---|
| `of` | how many accepted requirements were read |
| `no_source`, `no_reason`, `no_check`, `no_need`, `no_origin` | how many of them do not say that (`no_origin` added 2027-01-01). Each absent when it is none |
| `first` | the first five: `requirement`, `name` and `not_said`, which holds `source`, `reason`, `check`, `need` or `origin`, each with the id a person's answer is given under that this one needs none. The weightiest come first (`priority`), then those that leave most unsaid |
| `how` | what to do |
| `states_no_need` | on a design whose requirements hold no need: `answer_under`, the id a person's answer is given under that it has none of its own, and `how` |
| `not_computed` | in place of the others, when the call was stopped before every requirement was read |

**Which requirements.** Those at `accepted`: a thought nobody has accepted stays cheap, and one that is met needs no plan. Not one
that is withdrawn or parked, nor a statement of an argument or a proof.

**What counts as said.** The requirement's own words, or what stands beside it:

| | Said by |
|---|---|
| source | its `source`; its author (AUTHORED_BY; who agreed to it is not who asked); a document or a piece of a source it came from |
| reason | its `rationale`; an accepted decision it is governed by; an idea or another record it grew out of (EVOLVES_INTO). A person's answer to a finding is kept as a decision, and is no reason |
| check | a check of it, planned or run; of something that satisfies it, or of the part that is given to; or of each of its pieces |
| need | being a piece, at any depth, of a requirement of `kind` `business` |
| origin | asked only of one whose `lineage` says that it came from something: the whole it is a piece of (DECOMPOSES), for `decomposed`; an accepted decision it is governed by, for `derived`. One that is `original` is somebody's own word |

**Where a requirement came from** (the owner's accepted requirement of 2026-12-14; asked since 2027-01-01). Requirements multiply in
two ways that behave differently, and a design tells them apart. An `original` one is somebody's own word. A `decomposed` one is a
piece of another and adds nothing new: the whole is met when every piece is, and goes when nobody wants the whole. A `derived` one
nobody asked for: a decision made it necessary, and with the decision it may lose its reason. So the last two name what they came from
with a link, and one that names nothing, or only what was withdrawn or not settled, is counted under `no_origin`.

A piece of another requirement (DECOMPOSES) has its source and its reason in the whole. One that a decision brought about
(`lineage` `derived`) has its source in that decision and is not asked for a need. A need is not asked for its reason: it is what
the others are for. What another design holds is said there, and cannot be read here: it is not asked about.

**A design that states no need** is asked one question and not one for each requirement: what is all of this for? Once it holds a
need, each requirement that leads up to none is counted.

Its tests: `crates/checks/tests/what_requirements_do_not_say.rs` on a school garden, and
`crates/host/tests/a_requirement_says_why.rs` over the program's own call path.

### A belief that stops being true

Added on 2026-12-31. A design rests on things nobody on it controls: the supplier stays in business, the rule stays as it is.
Such a belief is a finding (`record_finding`) whose `fact_type` is `belief`, about the project or the part it concerns, with who
or what it is from in `source` and since when in `valid_from`. What rests on it is joined to it with DEPENDS_ON (`depends_on` of
`draw_edges`). It ends when its `valid_to` holds the day it stopped being true, when something invalidates it, or when an accepted
decision replaces it. A person says so: nothing here looks at the world, and no day is compared with today's.

**The write that ends it** holds `rested_on_what_ended`, whichever tool wrote: `beliefs`, and `how`, what to do.

| Member of one belief | Holds |
|---|---|
| `belief`, `name`, `since` | the belief, and the day it ended where it says one |
| `rested_on_it`, `directly` | how many records rested on it, and how many of those directly |
| `or_more` | `true` when 500 were counted and there may be more. Absent otherwise |
| `first` | the first 25, the nearest first: `node_id`, `node_type`, `name`, and `through`, the record it rests on the belief by way of, absent on one that does so directly |

**What rested on it** is what depends on it, and then what depends on that, is governed by it or satisfies it, and so on, each once.
What is withdrawn is left out, and what a person said of a finding, and the records that tell what happened. The write is made as
it was sent.

**`loop_status` holds `rests_on_what_ended`** while something still rests on such a belief directly, and `clean` is then false: a
part of the design stands on what is known to be false. It holds `count`, `on_beliefs`, `beliefs`, the first five as above with
the first five on each and with `answer_under`, the id a person's answer is given under that this one stands without the belief,
and `how`; or `not_computed` in their place when the call was stopped. A record leaves it when it is answered for, when it is
replaced or withdrawn, or when the link was drawn in error and is taken away.

A finding of any other type that closes says nothing of this. A premise of an argument that no longer holds is said by
`now_refuted`, as before.

Its tests: `crates/checks/tests/what_rested_on_a_belief.rs` on a small bakery, and `crates/host/tests/a_belief_ends.rs` over the
program's own call path.

### What a failed run takes back

Added on 2026-12-31. A check's `status` is what somebody wrote, and a run is what was seen. So where a run fed back with
`reconcile_verification` failed, the check passes for nothing in any report or gap, whatever its status says, until a run passes.
A run that skipped it or was blocked is no pass, and neither is `passing` set by hand. No status is changed, neither the check's
nor that of what it covers: what was claimed stays to be read beside what was seen.

**`loop_status` and `graph_report` hold `no_longer_shown`** while a check that failed leaves something that no other check shows:
`checks`, how many such checks; `first`, the first five; and `how`, what to do. On `loop_status`, `clean` is then false. The
`markdown` form of `graph_report` says the same in a section of its own.

| Member of one check | Holds |
|---|---|
| `check`, `name` | the check |
| `failed_on` | the day its run failed, where the run or the check says one |
| `takes_back` | how much it covers that nothing else shows |
| `first` | the first five of it: `node_id`, `node_type`, `name` |

What a check covers is what it verifies, and the functions given to a part it verifies. A planned function with nothing of its own
was never shown, and is not named. A check whose own status is `failing` takes back only what still says `verified`; the rest is
the gap `failing_verification`'s.

**Both hold `shown_or_claimed`** while a function is covered only by the word of a check that nobody can run again from what the
design holds: `functions_checked`, how many functions a passing check covers; `shown`, how many of them one that can be run again;
`claimed`, the others; `first_claimed`, the first five with `function`, `name` and `check`; and `how`. A check can be run again
when a file that stands is it (IMPLEMENTS), when a run of it was fed back and passed, or when it was computed and its record is
kept. A thing somebody looked at is a fair check, so this is a count and never a defect, and `clean` does not turn on it.

Either is `not_computed` alone when the call was stopped before it was read. The gaps that say no passing check verifies a record
name each check that says it passes and failed, with the day, at the end of their `evidence`. In `verifications` such a check is
counted under `failing` and holds `failed_when_it_last_ran`. In `reasoning_report` it reads as a check that is failing does.

Its tests: `crates/checks/tests/what_a_failed_run_takes_back.rs` on a village hall, and `crates/host/tests/a_failed_run.rs` over the
program's own call path.

### How a record's status moved

Added on 2027-01-01. Each time a write moves the `status` of a record already there, whatever tool makes it and whatever type the
record is, one line is added to the record's property `status_moves`, oldest first:

```json
"status_moves": [
  {"from": "proposed", "to": "accepted", "written": "2027-01-04", "took_effect": "2026-12-30",
   "for": "who:owner", "through": "who:an-agent"},
  {"from": "accepted", "to": "met", "written": "2027-02-11", "for": "who:owner", "through": "unknown"}
]
```

- `written` is the day the write was made, in UTC. `took_effect` is the day the approver acted, and is there only where the call
  gave one (`acted_at` beside `approver`).
- `for` is the person the call was made for, else the `approver` it names. It and `through` are "unknown" where the call named
  nobody, or no agent.
- The status a record is made with is no move. A record without the property has not moved since 2027-01-01, and may have before.
- It is read with the record, by every tool that shows its `properties`, and goes with it in an export. No write changes a line or
  takes one away, `create_node` with other `props` included; an import stores what its file holds.
- It is in no `revision`: the moves are added to and never replaced.

Nothing more is read by a write that moves no status. Its tests: `crates/kinds/src/status_moves.rs`, and
`crates/host/tests/a_status_says_how_it_moved.rs` over the program's own call path.

### `add_decision`: the argument `if_undone`

Added on 2026-12-31, with the last. Its published description, word for word:

```json
"if_undone": {
  "additionalProperties": false,
  "default": null,
  "description": "WHAT THE PERSON SAID OF UNDOING IT, in their own words, kept with the decision. A write that settles a decision five or more built things or other decisions rest directly on is refused until this is asked: if it is wrong, what does undoing it cost, and is that capped; if it is right, how far does it go. Never answered for them. flo2-core's own: reflow2 0.105.0 does not take it.",
  "properties": {
    "undoing_costs": {
      "default": null,
      "type": [
        "string",
        "null"
      ]
    },
    "capped": {
      "default": null,
      "type": [
        "boolean",
        "null"
      ]
    },
    "if_right": {
      "default": null,
      "type": [
        "string",
        "null"
      ]
    },
    "rather_not_say": {
      "default": false,
      "description": "They were asked, and would rather not say.",
      "type": "boolean"
    }
  },
  "type": [
    "object",
    "null"
  ]
}
```

It is refused when it says nothing, or when it says that the person would rather not say and says something too. It is kept as
the decision's property `if_undone`, a JSON text, as `root_cause` is on a finding. The general record writes keep it too, and
one that cannot be read counts as none.

Their tests: `crates/checks/tests/what_rests_on_a_decision.rs` on a small house, `crates/tools/tests/alone/the_asks.rs` for the
question, and `crates/host/tests/a_decision_shows_what_rests_on_it.rs` over the program's own call path.

### A risk, and what it asks

Added on 2026-12-31, with the schema's second version. A `Risk` is a record of its own: what may go wrong, before it does. It is
written with `create_node` or `create_nodes`, as any type without a tool of its own is; no tool is added. `name` is the only
property it needs. `likelihood` (`low`, `medium`, `high`) and `consequence` (`low`, `medium`, `high`, `critical`) are a person's to
judge; `owner` is who watches it, or OWNED_BY to a Contributor; `status` is `open`, `happened` or `retired`, with `happened_at` and
`outcome`. RISKS runs from it to each record it threatens, and MITIGATES to it from what answers it.

**A design made before that version holds no risk until its owner says it may.** A write that makes one there is refused, and
the refusal gives the words to ask the owner. An import that brings one is refused the same way, unless the file or the design holds
the owner's word.

### `add_decision`: the argument `moves_schema_to`

Added on 2026-12-31, for that word. Its published description, word for word:

```json
"moves_schema_to": {
  "default": null,
  "description": "THE OWNER'S WORD THAT THIS DESIGN MAY HOLD WHAT A LATER VERSION OF THE SCHEMA BRINGS, by that version's number. Version 2 brings the Risk. Only for a design made before that version: a write it refuses names the version and what to ask the owner. With `status` `accepted` and the owner as `approver` the decision is the move; nothing already in the design changes, and it can be taken back until the first such record is written. Never said for them. flo2-core's own: reflow2 0.105.0 does not take it.",
  "format": "uint32",
  "minimum": 1,
  "type": [
    "integer",
    "null"
  ]
}
```

It is refused when the program knows no such version, when the design is under it already, and on a decision accepted without it:
that word is a decision of its own. It is kept as the decision's property of that name. Setting that decision to another status, or
deleting it, takes the move back, and is refused once the design holds a record of a type that came with the later version.
`export_graph` stamps the version the design is under. The design's store says that version too, from the write that gives the word
(2027-01-01), so a program that knows no such version refuses the design and does not leave out what it cannot read. Taken back,
such a program opens it again.

### `loop_status`: the reply field `risks`

Added on 2026-12-31, with the last. Absent when no risk is open and none that happened waits for an answer. It holds `open`, how
many risks are open, and any of:

- **`happened`**: risks that happened, while something they threatened directly is not answered for. `clean` is then false.
  `count`, how many such records; `of_risks`, by how many risks; `risks`, the first five as below, with the first five records of
  each and with `answer_under`, the id a person's answer is given under that this one still stands; and `how`, what to do. A record
  leaves it when it is answered for, when it is replaced or withdrawn, or when the RISKS link is taken away.
- **`to_ask`**: open risks with something to ask, the worse and likelier first. `count`; `first`, the first five; and `how`. It is a
  question and no defect, so `clean` stays.
- **`watched`**: the other open risks, in the same order: somebody owns each and something answers it, or a person said it needs
  none. They may happen still, so they are named as long as they are open. `count`; `first`, the first five, each with `risk`, `name`,
  `likelihood`, `consequence` and `owner`, who watches it; and `how`. Nothing is asked, and `clean` stays.

| Member of one in `to_ask` | Holds |
|---|---|
| `risk`, `name`, `likelihood`, `consequence` | the risk, and what a person said of it |
| `lacks` | which of `owner`, `answer` and `what_it_threatens` it has none of, each with the id a person's answer is given under that it needs none |
| `in_this_increment` | what it threatens that is scheduled for the current increment: `threatens`, the `increment`, and `answer_under`. Asked once for each increment, however well the risk is answered. Absent otherwise |

`watched` was added on 2027-01-01, after an agent that had not seen any of this was given a person's worry to keep: it wrote the
risk well, with its owner and its answer, and then no report named it again.

What answers a risk is what a MITIGATES link runs from and is neither withdrawn nor dropped. When the call was stopped the field
holds `not_computed` in their place, and `clean` is false.

**The write that says a risk happened** holds `a_risk_happened`, whichever tool wrote: `risks`, and `how`, what to do. One that may
happen again, as a river that rises each spring, is written anew: the record of what happened stays as it is.

| Member of one risk | Holds |
|---|---|
| `risk`, `name`, `happened_at` | the risk, and the day it happened where it says one |
| `threatened`, `directly` | how many records it threatened, and how many of those directly |
| `or_more` | `true` when 500 were counted and there may be more. Absent otherwise |
| `first` | the first 25, the nearest first: `node_id`, `node_type`, `name`, and `through`, the record it was threatened by way of, absent on one threatened directly |

**What it threatened** is what RISKS runs to, and then what rests on that, as what rested on a belief is found ("A belief that stops
being true"). The write is made as it was sent.

Its tests: `crates/checks/tests/what_may_go_wrong.rs` on a street festival, and `crates/host/tests/a_design_holds_risks.rs` over the
program's own call path.

### What a kept calculation says when it is read

Added on 2026-12-31, for a program that rests a drawing or a model on the number. `get_node`, and `scan_nodes` where it
gives records whole, put `run_again` beside the properties of an Artifact that keeps a calculation. No other record
holds it, so it is also how such a record is told from any other Artifact.

| Member | Holds |
|---|---|
| `reads` | `holds`: the text run again gives what it says, and the record's `checksum` is the text's own `content_hash`. `differs`: something it says is not what it gives. `cannot_be_run`, `cannot_be_read`: it gives nothing |
| `gives` | each answer worked out just now: `result`, `value` and `exactly` |
| `says` | what differs, or why it could not be run |
| `inputs_moved` | there only when the number is no longer what the design gives: a quantity it took, or one that a calculation it rests on took, has changed or left the design, and the number could not follow. A list, each saying what and why. Whatever `reads` says, such a number is not to be built by |

**Where the text is.** Whole in the record's `signature`, in the form of [interface 19](19-a-calculation.md). `run_again`
says that the arithmetic is right, and `inputs_moved` that its inputs are no longer the design's. `loop_status` lists every kept
calculation that is owed a re-run.

### `record_finding`: the argument `root_cause`

Added on 2026-12-28, on the owner's word that recording a defect is refused until it is said whether its cause was looked
for. Its published description, word for word:

```json
"root_cause": {
  "additionalProperties": false,
  "default": null,
  "description": "WHETHER THE CAUSE WAS LOOKED FOR. Asked of a finding whose `fact_type` is `defect`, which is refused without it: `{looked_for: false}` when nobody has looked yet (kept, and owed in loop_status until somebody does), or `{looked_for: true, candidates: [...]}` once the `root-cause` skill's steps are walked, three candidates at least, each with the measurement that could have ruled it out and what came back. Any other finding may carry it. flo2-core's own: reflow2 0.105.0 does not take it.",
  "properties": {
    "looked_for": {
      "type": "boolean"
    },
    "candidates": {
      "items": {
        "additionalProperties": false,
        "properties": {
          "candidate": {
            "description": "One possible cause, in a sentence.",
            "type": "string"
          },
          "would_refute": {
            "description": "The measurement that could have ruled it out, and the result that would have.",
            "type": "string"
          },
          "came_back": {
            "description": "What the measurement gave.",
            "type": "string"
          },
          "standing": {
            "description": "`refuted`, `kept`, or `not_told_apart` from another.",
            "enum": [
              "refuted",
              "kept",
              "not_told_apart"
            ],
            "type": "string"
          }
        },
        "required": [
          "candidate",
          "would_refute",
          "came_back",
          "standing"
        ],
        "type": "object"
      },
      "type": "array"
    }
  },
  "required": [
    "looked_for"
  ],
  "type": [
    "object",
    "null"
  ]
}
```

**Its rules** ([detailed design 6](../detailed-design/06-kinds.md), "Whether the cause of a defect was looked for").

1. *A finding that becomes a defect says one of the two*, whether it is made as one or revised into one. A refusal names
   the `root-cause` skill, and nothing is written.
2. *A walk holds three candidates at least*, each with its three texts. One in which every candidate was refuted is taken:
   that the cause was not found is an answer.
3. *`caused_by` is refused beside `looked_for: false`*, and so is a change with `repair` `corrected_cause` that answers such
   a finding; `contained_symptom` is open to it.
4. *`create_node` and `create_nodes` ask the same*, of the property `root_cause`, a JSON text of the same shape. The
   reply's `undeclared` does not name it, since the write asked for it.
5. *Nobody is asked twice.* A defect recorded before the argument was there is revised as before and owes nothing, and an
   import keeps what its file says.

The answer is kept as the finding's property `root_cause`, a JSON text, which the schema does not declare and both programs
keep ([interface 11](11-the-import-and-export-file.md), section 3).

### The three tools that write a finding: the reply field `cause_stated`

Built on 2026-12-30, on the owner's yes to asking "was the cause looked for" also of a finding that states a cause and is not
recorded as a defect. On `record_finding`, `create_node` and `create_nodes`: `count`, how many of the findings the call wrote do
so; `findings`, the first five, each a `node_id` and `stated`, its own words; and `how`:

```text
Written as sent. Each finding in `findings` says what the cause of something is, in the words in `stated`, and not whether that cause was looked for. When the steps of the `root-cause` skill were walked, say so on the same id: `record_finding` with `root_cause` {"looked_for": true, "candidates": [...]}, three at least, each with the measurement that could have ruled it out. When nobody has looked, it is a guess: walk the steps now (`get_skill` `root-cause`), or send {"looked_for": false}, which is kept, and owed in `loop_status` until somebody does. When the words only mention a cause, leave them.
```

- **It asks and never refuses.** Words are matched, and a finding may only mention a cause, so the finding is written as sent and
  `clean` stays. What is owed is owed once somebody says that nobody has looked, as for any finding.
- **What counts as stating one.** In the `name` or the `statement`, a clause with "the cause is" or "was", "root cause is" or
  "was", "caused by", or a heading "root cause:", with or without words in brackets before the colon. Not one that also says it
  is not known ("not", "no", "never", "whether", "until" and the like, in the clause or the five words after a heading). "Because",
  "is why" and "led to" are left out, since they mostly give the reason of a choice.
- **When it is absent.** On a defect, which is refused instead; on a finding that holds `root_cause`; and when the clause stood in
  the record before the call, so that nobody is asked twice for the same words.

**What it costs.** Nothing is read for it: it is told from the record the call writes and the one it replaces.

**How it is held.** Three rows of `fields` in `crates/tools/tests/shared/added.json`. What counts, by the tests beside the rule
(`crates/kinds/src/root_cause.rs`); the three tools, by `crates/tools/tests/a_defect_says_whether_its_cause_was_looked_for.rs`.

### `loop_status`: the reply field `causes_not_looked_for`

The findings that say `looked_for: false`: `count`, whole; `items`, the first five by id, each a `finding_id`, its `name` and
the `subject_id` it is about; `not_shown`; `reads_clean`, false; `clean_note`; and `how`. `clean` is false while it is there,
and it adds no line to `next`. One that has ended, or that an accepted decision has withdrawn, itself or by its subject, is
not listed; one a change has answered is. It is absent when none is owed, and is outside `budget_chars`. When the time of
the call ran out before the findings were read it holds `not_computed`, the third sentence below, and nothing else.

```text
A defect whose cause nobody has looked for is owed one, so the design does not read clean: `clean` is false, whatever `next` lists.
```

```text
Read `get_skill` `root-cause`, walk its steps, and call `record_finding` on the same id with `root_cause` {"looked_for": true, "candidates": [...]}. A repair does not clear it: it says what was done and not why it broke. A finding that has ended (`valid_to`) is not listed.
```

```text
The time of the call ran out before the findings were read, so it is not known whether a cause is owed. Call again with a larger `time_budget_ms`.
```

### `loop_status`: the reply field `exported_file`

Built on 2026-12-29, on the owner's word, for a design people share by an export kept with their project: after a write the
file is behind, and nothing said so (F-002). On a person's own machine, `export_graph` with a `path` leaves a note beside the
store, `<store>.export.json`: which file, and the fingerprint of what it held. `import_graph` with a `path`, when it took the
whole of the file in, leaves the same note when the file is the one followed, or when none is yet and the file is in the
design's own folder. The last file exported to is the one followed; one outside the design's own folder never takes the place
of one inside it. Nothing is exported by itself.

`loop_status` reads the file and works out its fingerprint and the design's as they are now, times left out, so a file made
with `stamps` is the same design. `path` is the file, from the design's own folder when it is in it; `standing` is one of the
six below; `says` is its sentence; and `reads_clean`, false, is there when `clean` is false for it.

| `standing` | When | `clean` |
|---|---|---|
| `current` | the file holds the design as it is | as it was |
| `behind` | the file is as it was noted, and the design is not | false |
| `changed` | the design is as it was noted, and the file is not | as it was |
| `changed_and_behind` | neither is as it was noted, and they differ | false |
| `missing` | no file is there | as it was |
| `unreadable` | what is there does not read as an export | false |

The six sentences, in that order:

```text
The file holds this design as it is now.
```

```text
The design has changed since this file was written, so whoever reads the file does not see it: `clean` is false. Call `export_graph` with this `path` and `overwrite` true.
```

```text
Something other than this design changed the file, a pull for example, and what it holds now is not in this design. Call `import_graph` with this `path` and `merge` true.
```

```text
Something other than this design changed the file, and the design has changed too, so each may hold what the other does not: `clean` is false. Call `import_graph` with this `path` and `merge` true, then `export_graph` with it and `overwrite` true.
```

```text
The file this design was last exported to is not there. If it was moved, export to its new place, and that one is followed.
```

```text
The file is there and does not read as an export: a merge left half done, for example. Whether it holds this design is not known, so `clean` is false.
```

It adds no line to `next`, is outside `budget_chars`, and is absent when the design was never exported to a file, and hosted,
where no path is served. `open_questions`, asked when no question is open, does not call it an all-clear while the file is
behind.

### The recording of a run: the reply field `still_does_not_show`

On `add_verification` and `set_verification_status`, when the call records `passing`, says nothing of `does_not_show`, and
the check holds one: `does_not_show`, the words that stand, and `line`:

```text
This run said nothing of what the check did not show, so that still stands. If the run showed it, send `does_not_show` empty; if it did not, nothing is owed.
```

### A write that draws a link: the reply field `coverage_not_said`

On `draw_edges`, `create_edge`, `create_edges` and `add_capability`, when a link the call wrote satisfies a requirement
and does not say how much of it: `count`, whole; `links`, the first five, each as `cap:a SATISFIES req:b`; and `line`. The
write is never refused for it. A link to a Constraint is not named: only a requirement reads delivered. A call that only
checks holds none.

```text
These links do not say how much of the requirement is covered, so it will read as not said, and not as delivered. Say it with `coverage`: `full`, `partial` or `planned`. The write was made as sent.
```

### The reports of what is delivered: the reply field `delivery_standing`

On `detect_gaps`, `loop_status`, `graph_report` (its `json` form), `closure_report` and `arrival_delta`, put on after the
reply is made and held to its size. It is absent when there is nothing to say of any of the nine:

| Member | What it holds |
|---|---|
| `not_said` | the requirements that would read delivered if what satisfies them were all of it, and nobody has said so: something that satisfies each is built and a passing check covers it, and its link says nothing |
| `in_part` | the requirements of which what is built and checked covers a part, by its own link, with no function said to cover all of it |
| `checks_that_show_less` | the passing checks a delivered requirement rests on that say what they did not show |
| `withdrawn` | the requirements that do not read delivered and rested on something an accepted decision has withdrawn: a function built and checked for them, whose link said it was all of the need or said nothing; the passing check, or the file, that made such a function so; or every requirement they were split into. Not one that is deferred, parked, withdrawn or dropped itself. One that waits on such a requirement it was split into is not an item: the piece is (added 2026-12-23, on the owner's word that what is withdrawn no longer counts) |
| `dropped` | the same requirements, where they were split, none of the pieces stands and some of them were marked `dropped`. One whose pieces were withdrawn and dropped is in both lists, each naming its own (added 2026-12-23, on the owner's word that a dropped requirement reads as a withdrawn one) |
| `delivered_without` | the requirements that were split and read delivered by the pieces that stand, where a withdrawn or a dropped piece is not delivered, so that the whole would wait if it were still needed (added 2026-12-23, on the same words) |
| `whether_built` | the functions marked `planned`, or with no status, that have no file and no passing check of their own, while the parts they are allocated to have both (a check alone, for one whose `delivery` is `model`): what the parts show is not counted for them, and it is asked whether they are built. Not one an accepted decision has withdrawn or parked, nor one of which it was said that it is still planned (added 2026-12-28, on the owner's word) |
| `which_function` | the requirements that are not delivered and that a part satisfies, or several, and nothing else: handed to the part, with no function named. Not one that is met, deferred, parked, withdrawn, dropped or split, nor one of which a part's link says `full` (added 2027-01-01, for the owner's accepted requirement of 2026-12-26) |
| `links_saying_nothing` | how many SATISFIES links into the requirements say nothing, and how many of those come from a function that is not built and checked yet. The answer changes nothing for these until then, so nothing is asked, and they are counted. Left out where the reply is about a part of the design |

`not_said` and `in_part` each hold `count`, whole; `items`, one for each requirement: `requirement_id`, its `name`,
`satisfied_by` (each function whose link says nothing or a part: its `id`, what it `says`, `nothing` or `partial`,
and whether it is `built_and_checked`) and `together_gap_id`; `ask`, below; and, when a requirement waits only on
one it was split into, `waiting_on_their_pieces`, how many and the first five: the question is the piece's, which is
an item of its own. The items come with a requirement that already reads `met` last, then by priority, then by id.
Each of `checks_that_show_less` holds `verification_id`, `does_not_show` (the first 240 characters),
`requirement_count` and the first five `requirement_ids`. Each of `withdrawn`, `dropped` and `delivered_without`
holds `requirement_id`, its `name`, and by id what no longer counts, each member only where there is one:
`withdrawn_functions`, `withdrawn_checks`, `withdrawn_files`, `withdrawn_parts`, `withdrawn_pieces`,
`dropped_pieces`. A function that
was withdrawn is named alone, and not with the checks and files that went with it. Each of `whether_built` holds
`capability_id`, its `name`, `parts` (those that are built or checked), `requirement_ids` (the needs it satisfies, when
there are any) and `still_planned_gap_id`. Each of `which_function` holds `requirement_id`, its `name` and `parts`, each with its
`component_id`, `function_count` and the first five `function_ids`: what is allocated to that part already.

**How many items.** Five of each on `loop_status`, `graph_report` and `closure_report`; every one on `arrival_delta`, which
is about one moment; and on `detect_gaps`, where the question is asked from, as many as fit. On the first two and on
`detect_gaps` the field takes at most a quarter of `budget_chars`. Every count is whole, `not_shown` says how many a list
leaves out, and with `scope` `detect_gaps` keeps what touches that part.

**What is asked, and how it is answered.** One question for each requirement, however many functions it names:

```text
What satisfies each of these is built and checked, and its link does not say how much of the need it covers, so the requirement reads as not said, and not as delivered. Ask the person once for each requirement, naming its functions: is that all of it? One of them is all of it: a `satisfies` item of draw_edges with `coverage` `full`. It is a part: `partial`, and ask what is left. No one of them is, and together they are: acknowledge_gaps with the row's `together_gap_id`, the requirement and its functions as `affected_ids`, and the person's words and name. A link drawn again keeps what it holds, and one draw_edges call takes many. Never answer it from the function's own description.
```

Of one covered in part:

```text
What is built covers a part of each of these, by its own link, and nothing is said to cover all of it. Ask what is left, and either draw the function that will do it, or split the requirement with `decomposes` items of draw_edges so that each piece is delivered on its own. If the functions named are all of it together, acknowledge_gaps with the row's `together_gap_id` says so, in the person's words and name.
```

Of a check that did not show something, nothing is asked:

```text
These checks pass and say what they did not show, and the requirements named read delivered on them. Say so wherever you say that one is delivered. When a later run shows it, record the run with `does_not_show` empty.
```

Of a requirement that rested on something withdrawn, on the owner's word already, what is said is why it does not read
delivered, and what is left to ask:

```text
Each of these rested on what the row names, and an accepted decision withdrew it: a built and checked function, the check, the file or the part that made a function so, or every requirement it was split into. What is withdrawn no longer counts, so the requirement does not read delivered. Say so. Where nothing is drawn in its place, ask what will deliver the need now, or whether the need goes too.
```

Of one whose pieces were marked `dropped`:

```text
Each of these was split, none of its pieces stands, and the ones the row names were marked `dropped`. What is dropped no longer counts, so the requirement does not read delivered by them. Say so. Where nothing is drawn in their place, ask what will deliver the need now, or whether the need goes too. A piece that is wanted after all counts again when it is marked back to another status.
```

Of one that reads delivered without a piece, nothing is asked:

```text
Each of these was split, and reads delivered by the pieces that stand: an accepted decision withdrew the pieces named, which are not delivered and are no longer needed for the whole. Say so wherever you say that one is delivered.
```

The same, when a row of the list holds `dropped_pieces`:

```text
Each of these was split, and reads delivered by the pieces that stand: an accepted decision withdrew the pieces under `withdrawn_pieces`, and the ones under `dropped_pieces` were marked `dropped`. None of them is delivered, and they are no longer needed for the whole. Say so wherever you say that one is delivered.
```

Of a function marked `planned` whose part is built and checked, one question for each:

```text
Each of these functions is marked `planned` and has no file and no passing check of its own. What is built and checked is a part it is allocated to, and that does not say that the function is, so it is not counted, and nothing reads delivered by it. Ask the person once for each: is it built? It is: move its status on with set_capability_status, and it counts by its part. It is not: acknowledge_gaps with the row's `still_planned_gap_id`, the function as `affected_ids`, and the person's words and name; it is asked again when another of its parts is built or checked. Never answer it from the function's own description.
```

Of a requirement handed to a part and to no function, one question for each. The check that says that nothing satisfies a
requirement is silent on it, as reflow2's is, since something does:

```text
Each of these requirements is handed to a part and to no function, so nothing says what in the part does the work. It is kept as handed to that part, and that does not deliver it. Ask the person once for each, naming the part and the functions it has: which function of that part meets it? One it has: a `satisfies` item of draw_edges from that function, with `coverage`. One it has not: add_capability, and draw `allocate` and `satisfies`. None, since the part itself meets it, as with a weight or a size: a `satisfies` item from the part with `coverage` `full`, and it reads delivered once the part is built and checked. Never pick the function from its name.
```

When a list leaves some out:

```text
detect_gaps lists more of them with a larger `budget_chars`.
```

When the call's time was used before it was read, on `loop_status`:

```text
Whether what is built covers the whole of each requirement was not read: this call's time was used up. Ask again with a larger `time_budget_ms`.
```

**Whether a planned function is built.** The answer that it is, is its status moved on with `set_capability_status`: from then it
reads by its own evidence or its part's, as before. `understated_status` asks the same of a function marked `planned` that
has a built file or a passing check of its own, so each such function is asked about in one place. On an increment,
`close_increment`'s refusal names the functions behind the items that have no answer, and says to ask this first.

**Together they are all of it.** Several functions, each a part, deliver the requirement once a person has said that
together they are all of it. The id is made of the requirement and of those functions, the ones whose links say `partial`
or nothing, so the answer is about them and no others: another drawn to the requirement, or one taken off, makes another
id, and the question is open again. All of them must be built and checked. The other way, where the need can be told
apart, is to split it with `decomposes` items, each piece with its own function: then a report says which piece is missing.

**What else says it.** `graph_report`'s `delivery` holds four counts, each absent when it is none: `not_said`, `in_part`,
`satisfied_not_said` (something satisfies it, and no link says how much) and `on_a_check_that_shows_less`; its document says
the first two and the last in the delivery paragraph. An open increment's row holds `not_said`, `in_part` and
`on_a_check_that_shows_less` beside `delivered`; an item of `what_next`'s `current_increment` holds `not_said: true`;
`loop_status`' `awaiting_word` says in a requirement's `evidence` what its checks did not show; `closure_report`'s hole says
which of the two it is; and `close_increment`, refusing for an item with no answer, says of one that is only not said that
the question comes first. A requirement that is not said to be covered is not listed in `accepted_unscheduled`: it owes an
answer, not a place in an increment.

**What says that something was withdrawn, beside the field** (2026-12-23). An item of `arrival_delta` that an
accepted decision has withdrawn holds `withdrawn: true`, and a note names every such item; when every `required`
item was withdrawn, another says so in place of the one that says nothing was scheduled. A row of `graph_report`'s
roll of checks (`include_verifications`) holds `withdrawn: true` beside the status the check holds, and the digest
of the checks counts it in `by_status` under `withdrawn`. `graph_report`'s `requirement_certainty` holds
`withdrawn`, how many of the `settled_out` were withdrawn. `closure_report`'s decisions leg says how many scheduled
items were withdrawn. Each is absent when nothing was. Of a requirement marked `dropped` the same is said by that
word: `dropped: true` on the item of `arrival_delta` and a note naming it; `dropped` on an open increment's row, in
`current_increment` and in `close_increment`'s reply; and the number of them in the decisions leg. In
`requirement_certainty` it is one of the `settled_out`, as before.

**It is not a finding.** It is in no `count` of `detect_gaps`, adds no line to `next`, and is not counted against `clean`:
nothing contradicts anything, a question waits. A design moved from reflow2 may hold hundreds of such links, and each count
says so whole.

**How it is held.** The rows of `crates/tools/tests/shared/added.json`; the rule "a part is not read as the whole"
of `crates/tools/tests/shared/as_here.rs`, which reads the other fields that change; and
`crates/checks/tests/a_part_is_never_read_as_the_whole.rs`,
`crates/checks/tests/what_is_withdrawn_no_longer_counts.rs`,
`crates/checks/tests/what_is_dropped_reads_as_withdrawn.rs` and `crates/tools/tests/a_part_and_the_whole.rs`, where
every report is asked of each case. The acceptance pass asks every recorded report of reflow2's a third time with
each silent link said to cover all, and there each must be reflow2's in every field, but where a function marked
`planned` is asked about, which has a rule of its own (`crates/host/tests/the_acceptance_pass.rs`).

### Beside a writer shown: the member `who_acted`

Built on 2026-12-21, with step 7 of build 7: flo2-core's side of the template item the owner chose on 2026-12-17,
"who acted is always said". The item's first stage is this member; its second, the gateway always sending the agent
it knows, is flo2.io's, and the owner split it off on 2026-12-20; its third, the agent stored on every write,
"unknown" included, comes after acceptance as a change of the schema's version, and is not part of this.

**What reflow2 0.105.0 does.** A write that names an agent, by the request's `_meta` key `reflow2/acting_agent`,
records it beside the person it acted for in two places: in each role of an author link, as a list of agents
(`authored_via`, `reviewed_via`, `approved_via`), and in a question's answer (`answered_via`). With no agent named,
nothing is recorded there; nor is anything when an agent acts in its own name. A reply that shows the writer then
shows the person and nothing beside them. Only the rows of decisions marked for an approver, in `what_next`'s
`marked` and `loop_status`' `assigned_decisions`, say so, as `acted_through_note`: "no agent known".

**What flo2-core adds.** Where a reply shows who wrote something and no agent was named for the act, one member
more, `who_acted`, says so beside reflow2's fields: an object whose keys are the names of reflow2's fields left
empty, each with the words "unknown agent". The member is read from what is stored, each time a reply shows it;
nothing stored changes, and reflow2's own fields keep reflow2's words and values. It is absent where every agent was
named, where the writer is itself a Contributor of kind `automated_agent` (it is then the agent who acted, and
reflow2 records none beside it), and where nothing shows a writer, so every such reply is reflow2's.

| Where a reply shows a writer | Where the member is | What it names |
|---|---|---|
| An author link: the reply of `authored_by` and `create_edge`, each item of `create_edges`, each item of `draw_edges`' `written` that drew one, and each row of `get_node`'s `edges` | beside the link's `properties` | `authored_via`, `reviewed_via` or `approved_via`, for each role of the link whose list is empty |
| A question read or written whole: the record of `get_node`, of `scan_nodes` in full (not in brief, which shows no answerer), of `create_node`, of each item of `create_nodes`, and the `node` of `replace_text` | beside the record's `properties` | `answered_via`, when the question shows an answer (it is answered, or holds an answer or an answerer) and records no agent for it |
| A question's answer field by field: the reply of `ask_question` (a question asked again keeps its answer) and of `answer_question`, and each answered row of `open_questions` | at the top of the reply, or of the row, beside `answered_by` | `answered_via`, as above |

The rows of decisions marked for an approver are not given the member: reflow2's own words already say it there.
An export is not given it either: the file is the design as stored, as reflow2's is. A record's other properties
that name a party (`created_by`, `confirmed_by`, `claimed_by`) are not acts reflow2 records an agent beside, and are
left as they are.

A reply of `get_node` with links, for a requirement a person wrote with no agent named and later approved through an
agent (made-up data):

```json
{
  "edge_type": "AUTHORED_BY",
  "direction": "out",
  "from_id": "req:valves-are-brass",
  "to_id": "who:ann",
  "other": {"node_id": "who:ann", "node_type": "Contributor", "name": "Ann"},
  "properties": {"roles": ["author", "approver"], "approved_via": ["who:bot"]},
  "who_acted": {"authored_via": "unknown agent"}
}
```

**What is taken on a hosted call, and what is never refused.** On a hosted call behind the trusted gateway, the
agent the call's metadata names is taken for every write the call makes: `callpath` hands it to the batch with the
writer's facts, for a tool's write and an import alike, and `kinds` records it wherever reflow2 records it. A write
is never refused for naming no agent: it is answered as reflow2 answers it, and a reply that shows its writer then
holds the member. Both held since step 4 of build 7, and shown over HTTP with step 7 (interface 12, section 10).

**Outside every budget.** Where a reply is fitted to a budget (`draw_edges`' items, `get_node`'s record and its
links, `scan_nodes`' records, `open_questions`' rows), the list is fitted, and its paging and budget fields worked
out, as reflow2 does without the member; the member is then put on the rows still shown. So the reply with the
member taken off is reflow2's, field for field, at any budget, as every field flo2-core adds is kept outside it.

**What it costs.** Nothing on a reply that shows no writer. Where one is shown, one read of the contributor for each
author link a write's reply gives, and for each question whose answerer it names; `get_node`'s rows read nothing
more, since the record at the other end is already read for its name.

**How it is held.** A row of the list `beside_a_writer` in `crates/tools/tests/shared/added.json`, naming the member
and the twelve tools, and the row of the table "The additions beside a writer shown" above, which
`crates/tools/tests/added_one_place.rs` holds to the list, either way; the same file holds that no reply reflow2
gave, for any tool, holds the member outside a `properties` object, so each comparison with reflow2's captured
replies takes it off by name at any depth and nothing else. `crates/tools/tests/who_acted.rs` calls each of the
twelve tools and holds where the member is and is not, that the links and records are stored as reflow2 stores
them, that an export holds no member, that no write is refused for naming no agent, and that a list fitted to a
budget shows the same rows and the same paging and budget fields with the member as without it; the tests of
`kinds::common::who_acted` hold what it says of each role and of an answer.
