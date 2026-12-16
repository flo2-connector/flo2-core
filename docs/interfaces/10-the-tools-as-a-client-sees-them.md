# Interface 10: the tools as a client sees them

**Status: proposed on 2026-12-02. On that day the owner agreed the points listed as decided in section 9; the rest
is not agreed yet.** It is one of the three outward interface documents that section 4 of the
[module list](../modules.md) calls for. It says what a client of flo2-core is given: the tool names, their
arguments, the shape of a reply and of a refusal, and what the tool list says about each tool.

**Built:** `tools`, `callpath` and `host` hold code, since build 1 of 8. More of this document comes in builds 6, 7
and 8 of 8: the lessons, the hints and the whole tool list (build 6); the two claim tools (build 7); the hub's two
remaining tools (build 8).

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
| `budget_chars` | tools whose reply can be long | the size the reply may be before it is cut, in a stated order | 30,000 |
| `check_only` | `import_graph`, `create_nodes`, `create_edges`, `acknowledge_gaps`, `set_artifact_checksums`, `draw_edges` | reports what the call would write, and writes nothing | off |
| `member` | every tool, in the list served for a hub (decided on 2026-12-05, [detailed design 11](../detailed-design/11-tools.md), choice L2) | which member of the hub the call is for (interface 8) | the hub, or all members for a read |
| `time_budget_ms` | `loop_status` | how long the report may take before it names what it did not work out | 20,000 |

## 3. The reply

| Part | What it holds |
|---|---|
| The content as data | the reply itself, as one object. A list is given as a count and its items; a single value is given under one name |
| The content as text | one sentence saying what the data holds, for a client that shows text |
| Notes beside the content | what is not the answer itself: which hints were attached (section 6) |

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
| Name, title, description | the description is reflow2 0.105.0's, edited only where it names a tool that is not among the 74 |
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
done.

## 6. What reflow2 adds around a reply

reflow2 0.105.0 adds each of these to a tool's reply or description. Each changes what a client sees, so each is
either part of "keeps its behaviour" or it is not, and that is settled in step 4 (question 6 of reflow2 as found).
Section 9 says which the owner has settled so far.

| What | Where a client sees it |
|---|---|
| Hints for what to call next: at most three, in a block at the end of the reply, with their names in the notes beside the content | the reply |
| A write's reply cut to a receipt, with a note saying how to get the record back | the reply |
| A note that hidden characters were cleaned out of the text sent | the reply |
| A notice that an argument or a tool is to be removed in a later release | the reply |
| The reply shaped differently for different clients: text and data both, text as a signpost only, or no text | the reply |
| Lessons a design has recorded about a tool or a skill, added to its description or text | the tool list; `describe_schema` asked about one tool; `get_skill` |
| A line about the call in a usage file beside the store | not seen by the client; read by `usage_report`, which is not one of the 74 |

## 7. Rules that hold

1. **A kept tool's name, arguments and behaviour are reflow2 0.105.0's.** A difference is a fault unless the
   owner agreed it and it is written in section 8, in section 11 or in a later decision.
2. **What the list says of a tool is what is enforced.** The arguments are checked against the published
   description and against nothing else (interface 7, rule 8).
3. **The tool list is one of two, both fixed when the program is built**: the plain list, and the list served for
   a hub, which adds `member` to every tool, as reflow2 does. Which one a caller is given depends only on whether
   the design called is a hub whose members the caller may read, and listing reads no design (decided on
   2026-12-05, [detailed design 11](../detailed-design/11-tools.md), choice L2; it said one list for every design until then).
4. **A tool that is not among the 74 is answered as not known**, with its name, as any unknown name is.
5. **Data is never cut silently.** A reply held to a size says what was withheld and how to get it; counts and ids
   are kept whole.
6. **A write says what it wrote**, and a refusal says that nothing was written.
7. **A reply never points to a tool that is not served.** While the 74 are brought over build by build, a kept tool
   not served yet is left out wherever reflow2 would name it: a refusal's pointer, `describe_schema`'s
   `written_by`, `drawn_by` and `no_typed_writer`, a hint (left out whole), a part of the sentence beside every
   reply, and the like. Once it is served it is named as reflow2 names it (decided by the owner on 2026-12-08;
   build 2's refusals already kept to it). A tool flo2-core does not keep is never named: reflow2's words are
   reworded or the part is removed (the owner's word of 2026-12-09). A check reads every string in the code and
   every description served for a name among reflow2's 200 tools (section 10).
8. **What flo2-core adds to a kept tool takes nothing away.** An added argument is optional, and a call that
   leaves it out is answered as reflow2 answers it, with at most an added field beside reflow2's. An added reply
   field has a name reflow2's reply does not hold: nothing reflow2 answers is changed or removed. Every addition
   is listed in section 11, in one table, and a test holds that table to the code (the owner's accepted
   requirement for the increment "increments have teeth", the first to add an argument reflow2 does not take;
   written here on 2026-12-16).

## 8. Different from reflow2 0.105.0

| In reflow2 | Here | Why |
|---|---|---|
| About 200 tools are served. A client is listed a short list of 44 and reaches the rest through one tool that calls another tool by name | 74 tools, all listed (section 9) | the 74 are the whole product; the tool that calls another is not among them |
| The tool list is rebuilt for each listing, reading the design for recorded lessons | fixed at build time, and without lessons. A design's lessons are delivered with `get_skill` and with `describe_schema` asked about one tool (section 9) | reflow2 as found, section 3 |
| Descriptions, hints and skill texts name tools from all 200 | each is edited to name only the 74, or the sentence is removed. The descriptions were edited on 2026-12-09: 51 places in 27 tools, kept as a table beside reflow2's captured list, so the list stays as captured. Where a description says a report reads a line of reasoning, the sentence is removed (the row on reasoning below); where it said only `close_increment` closes an increment, it said flo2-core does not close one without its arrival yet. `close_increment` and `repair_report` are kept since 2026-12-14 and were served later: three edits that left them out stayed until each was served, because their words open a field's description and a refusal quotes that opening, which is a reply (rule 7); a fourth, past what a refusal quotes, was taken out. All three are taken out now and reflow2's words stand: `repair_report`'s when it was served (build 5 step 15, 2026-12-15), and the two in the `status` of `add_epoch` and of `plan_epoch` when `close_increment` was (the first step after build 5, 2026-12-16). `close_increment`'s own description says `add_epoch` reopens a deferred increment, where reflow2 names `set_epoch_status`. The eight new descriptions were edited the same way (6 places in 5 tools). A kept tool not served yet stays named in a description, since all 74 are served by build 8 | a hint to call a tool that does not exist is a fault |
| The reply's text is shaped by which client is calling | one shape for every client (section 9) | reflow2 as found, section 3 |
| The sentence beside every reply of data names `list_skills`, and tells the reader to start the server with `--content-policy duplicate` | neither is said; every other word is reflow2's | `list_skills` is not one of the 74, and the flag shapes replies by client, which is not carried (confirmed 2026-12-15) |
| A read says how a record reads from the lines of reasoning it takes part in, a write's reply says what it has just refuted, and reports give reasoning figures, gaps and defects (a contradiction the evaluator reads as a standing refutation or an attack that does not stand is left out of reflow2's defect count, and counted here) | none of these. A record that takes part in a line of reasoning says, when read in full, that the line is stored and not evaluated (section 9) | the reasoning evaluator is not carried, to start: [the reasoning rules](../reasoning-rules.md) |
| `add_verification` takes a `hypothesis_block` | it does not: the argument is left out of the tool's arguments, so the argument check refuses it as one not offered (built 2026-12-10) | the same |
| `record_finding` takes a round of a proof search (`fact_type` `search_round`) and writes how each claim on the path reads when it ends | refused, saying the proof-search map is not carried (detailed design 6, choice K7) | a round recorded without its reading would be wrong if the map is added later |
| `record_finding` with a cause that is not there says "The finding WAS written", and nothing was | the refusal says nothing was written, neither the finding nor its CAUSES link (detailed design 6, choice K8) | a refusal that misstates what was written misleads the caller about the design |
| A finding's `steps` must name a skill or tool reflow2 serves (36 skills, 200 tools), and the refusal points to `list_skills` | they must name one of the fourteen kept skills or the 74 kept tools, served yet or not, so a lesson filed now is delivered once its skill or tool is served; the refusal names the nearest of those and no tool flo2-core does not keep (the owner's word of 2026-12-10) | skills come in build 6 of 8, and `root-cause` is the step most lessons name |
| `ask_question` asked again under its id in other words says to withdraw the old one with `withdraw_question`; `answer_question` says to draw `answers` from the record an answer became | the refusal says to withdraw the old one, naming no tool; the words say to draw `answers` with `draw_edges` (built 2026-12-11) | `withdraw_question` is not kept, and `answers` is run here only as a `draw_edges` item (rule 7) |
| `ask_question`'s `loop` says `open_questions` lists the question and `loop_status` counts it; an answer naming no question is told `open_questions` returns both ids | each tool is named only once it is served: until then the `loop` said `answer_question` closes it, and the refusal said only to pass `gap_id` or `question_id` (built 2026-12-11). Both are served since build 5 step 8 (2026-12-13), so reflow2's words are given, as are the hints of `add_requirement` and `replace_text` that name `loop_status` | a pointer to a tool that is not there sends an agent to a call that fails (rule 7) |
| `genesis`'s checklist says to link with `satisfies`, `contains` and `complies_with`, to record a standard with `add_environment_rule`, and to decide how a kind of record is encoded with the establish-taxonomy skill | the links are said to be drawn with `draw_edges`; the standard is recorded with `create_node` and type `EnvironmentRule` once `create_node` is served, and named by its record type until then; the advice stays without its pointer to the skill (built 2026-12-11) | the three link tools are run here only as `draw_edges` items, and `add_environment_rule` and the establish-taxonomy skill are not kept (rule 7, and the kept skill texts' own changes) |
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
| The finding on conventions delivered at no step says that `get_skill` and the tool list carry a rule where its `steps` name a step, to set the steps with `add_design_rule` again, and names `ci-gate` among the skills | it says `get_skill`, and `describe_schema` asked about one tool, carry it; the steps are set with `create_node` (type `DesignRule`, the same id); `ci-gate` is not named (the owner's word of 2026-12-12) | flo2-core carries a rule's lessons on those two (decided 2026-12-03), `add_design_rule` and the `ci-gate` skill are not kept (rule 7) |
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
| The findings on a part floating in the spine, or at its root below its top level, say to contain it under the Project with `contains` | they say a `draw_edges` item `contains` (built 2026-12-13, build 5) | `contains` is run here only as a `draw_edges` item (rule 7) |
| The finding on a decision with two or more alternatives says to compare them with `analyze_alternatives`, then settle it with `collapse_decision` | it says to compare them, then settle it: `set_decision_status` to accepted, and OBSOLETES drawn from the chosen alternative to each other one with `review_relations`, as `collapse_decision` records it (the owner's word of 2026-12-13) | neither tool is kept (rule 7) |
| The finding on intent linked to no other intent says to work it with the link-ideas skill (`relation_candidates`, then `review_relations`) | it says to work it with `review_relations` (the owner's word of 2026-12-13) | neither the skill nor `relation_candidates` is kept (rule 7) |
| The finding on a breached key performance parameter gives as its evidence what `budget_report` answers for it | it gives what the budget of the parameter reads (built 2026-12-13, build 5) | `budget_report` is not kept (rule 7) |
| The findings on a fix with no cause, on a defect a change may have fixed, and on a defect nothing has closed say to draw INVALIDATES with the `invalidates` tool | they say a `draw_edges` item `invalidates` (built 2026-12-13, build 5) | `invalidates` is run here only as a `draw_edges` item (rule 7) |
| The finding on a rule violation ruled must-fix and not recorded fixed says to record it fixed, or waived, with `set_violation_status` | it says to write the link again with `create_edge`, `status` and `resolved_at` beside every property it already has, since a link written again keeps none it is not given (the owner's word of 2026-12-13) | `set_violation_status` is not kept, and no kept tool sets one property of a link (rule 7) |
| The finding on settled decisions still named as open questions names `what_next` among what lists decisions by name | the same; `what_next` was left out until it was served, and was put back then, with the same words in an accepted decision's settle reply (build 5 step 8, 2026-12-13) | — |
| `what_next` reads every decision, those an accepted decision has withdrawn included: one can be ranked, marked, drawn as the unexplored one or listed as shaping the design, and counts toward the scores and the count that picks the unexplored one | a withdrawn decision is in no band and counts toward nothing (detailed design 7, choice C6, which the owner's choice of 2026-12-13 extended to every band; built in build 5 step 8) | recommending a withdrawn decision is wrong, and every other report already leaves them out |
| `loop_status` adds blocks that read outside the design or keep records beside it: `behind_record`, `repaired_on_open`, `identity_on_open`, `search_index_rebuilt_on_open`, `auto_export`, `artifacts` (the registered files measured on disk), `nudge` and `nudge_advisory`, the other designs' exports (`received_waiting`, `cross_design_links`, `members_unlinked`, `upstream_moved`, each finding of which is also appended to `next`), the saved copy (`sync`, `record_moved`, `unexported`, `unexported_unavailable`, `export_standing`, `ahead_of_export`), and with `since_export` what is owed beyond the committed export; each puts a line first in `next` when it is owed | none of these blocks or their lines. `since_export: true` answers `since_export_unavailable`, saying no committed export is kept to compare with (built 2026-12-13, build 5 step 8) | `checks` reads nothing outside the design; files are not measured, and the saved copy, the export files and the session-end nudge are not carried ([detailed design 7](../detailed-design/07-checks.md), choice C4, and choice K6) |
| `loop_status`' `served_by` gives `reflow2_version`, the program file's date (`binary_mtime_unix`) and whether the file was replaced, by the kernel's mark on `/proc/self/exe` or, failing that, by its size and date against those read at start; when it was replaced or that cannot be told, `stale_note` and a line first in `next` say so and to refresh with `--stop-shared` | `served_by` gives `flo2_core_version` and `stale`: whether the program file was replaced, by the kernel's mark alone, `null` where that cannot be read; the note and the line say to restart the server (built 2026-12-13, build 5 step 8; the owner's choice of that day) | the file's date and fingerprint are reads outside the design that the kernel's mark makes unneeded on Linux (choice C4); flo2-core has no shared server to stop |
| `loop_status`' `session.seat` is the server's own handle for the session, always present | the seat the host sent with the call, empty when none was | flo2-core names no seat of its own (interface 9) |
| `loop_status`' time is 20 seconds unless the call or the server's `REFLOW2_LOOP_STATUS_BUDGET_MS` sets another (`time_budget.set_by`: `argument`, `server` or `default`) | the call's `time_budget_ms` or 20 seconds: `set_by` is `argument` or `default` (built 2026-12-13, build 5 step 8) | a server-wide setting read from the environment is not carried; no other report reads one |
| `loop_status`' `reasoning` says what the reasoning owes (steps unconfirmed, premises uncited, claims shown but not proven, and the rest), and its line in `next` says so | on a design that holds steps of reasoning, `reasoning` is `{steps, note}`: how many steps the design holds, and that flo2-core stores a line of reasoning and does not evaluate it; on one that holds none, it is left out, as reflow2 leaves it out. It is counted in neither `clean` nor `next` (built 2026-12-13, build 5 step 8; the owner's choice of that day) | the reasoning evaluator is not carried ([detailed design 7](../detailed-design/07-checks.md), choice C5) |
| `loop_status`' lines in `next` point to `detect_defects` and the check-health skill for the defects, to `frontier` for where a deferral resumes, to `reconcile_verification` for feeding a real run back, to `repair_report` for the patches, to `reconcile_artifacts` for the claims never checked, and say to close a follow-up or a deferral with `invalidates` and to draw `answers`; a section's `not_computed` entry names `confirmation_ledger`, `reasoning_report` or `detect_defects` as its own call; the checks' digest and the open increments name `graph_report` for the full list | the defects line gives the count alone; the pointer to `frontier` is left out; the pointer to `repair_report` was left out until it was served and is reflow2's again since 2026-12-15 (build 5 step 15); the pointer to `reconcile_verification` was left out until it was served and is reflow2's again since 2026-12-15 (build 5 step 13); `invalidates` and `answers` are named as `draw_edges` items; a section whose call is not kept names `loop_status` with a larger `time_budget_ms`; the pointer to `reconcile_artifacts` was left out until it was served and is reflow2's again since 2026-12-15 (build 5 step 10); the two pointers to `graph_report` were put back when it was served (2026-12-14, build 5 step 9) | none of the five tools was kept when this was built; `reconcile_artifacts` was kept and not served until build 5 step 10; `invalidates` and `answers` are run here only as `draw_edges` items (rule 7). On the owner's word of 2026-12-14 `reconcile_verification` and `repair_report` are kept again: each pointer was put back when its tool was served (build 5, steps 13 and 15, both built) |
| `reconcile_artifacts` called with no observation measures every registered file itself, on a server that holds the project's folder, and says so under `measurement` (basis `measured`) | no observation is refused, in reflow2's own words for a server that holds no folder ("nothing to reconcile: this server does not hold the project tree …"), before the design is read; `measurement` always says the observations were the caller's (built 2026-12-15, build 5 step 10) | nothing is measured here: a checksum comes from the caller only, to start (detailed design 6, choice K6; interface 17, section 9; decided 2026-12-14) |
| `graph_report` adds, beside the report, `behind_record` (what the store holds that the saved record does not) and `export_standing` (whether a saved copy is current), and its document ends with a note when the shared record moved | neither block, and no such note; `served_by` is given as `loop_status` gives it (built 2026-12-14, build 5 step 9) | `checks` reads nothing outside the design, and the saved copy is not carried ([detailed design 7](../detailed-design/07-checks.md), choice C4) |
| `graph_report`'s trajectory says, on the band for seams, that `seam_coverage` with an `altitude` asks the question one level up, and on the band for what is built, that `coverage_report` names the files nothing points at; its document says `maturity_report` carries the full reading | the first and the third sentence are left out; the rest of each caveat is reflow2's (built 2026-12-14, build 5 step 9). The sentence on `coverage_report` is reflow2's again since 2026-12-15, when build 5 step 14 served the tool | `seam_coverage` and `maturity_report` are not kept (rule 7). On the owner's word of 2026-12-14 `coverage_report` is kept again |
| `graph_report` fails the whole call when one of the gap or defect checks behind its counts fails | it answers what ran and names each check that did not under `not_computed`, a field present only when one did not (built 2026-12-14, build 5 step 9) | a shorter list must never read as a quieter design (interface 6, rule 3), as `detect_gaps` has it |
| `graph_report`'s `allocation.modularity` differs in its last digit between reflow2's own calls on one design (measured 2026-12-14: two values in 18 calls on one real design) | one number, the same on every call, equal to one of reflow2's two (built 2026-12-14, build 5 step 9) | the weights are summed here in the order of the capabilities' ids; why reflow2's sum moves was not established |
| Any tool given an id that begins with the id of a design this one pins, then a colon, is read by reflow2 as a call aimed at that other design, whether or not this design holds a record under that id, and is refused when the pin names a server and no export file ("REFUSED, and nothing ran: … was aimed at design …"; measured 2026-12-14 with `arrival_delta` on one real design holding two such releases, and with `get_node` and `propagate_from`) | the call is answered on the record this design holds under that id (compared 2026-12-14, build 5 step 9) | reflow2's reading of a pinned design's export for a call is not carried (detailed design 12, section 7); how a call reaches another design is build 8 of 8's (many designs at once), through the finder (choice H4), and whether a design may then hold a record under such an id is to be settled there |
| `arrival_delta`'s note on outstanding items whose check passes with nothing on disk realizing them says to say so with `set_capability_delivery(<id>, "model")` | it says to say so with `create_node` (type `Capability`, that id, `props` `{"delivery": "model"}`); the rest of the note is reflow2's (built 2026-12-14, build 5 step 9) | `set_capability_delivery` is not kept, and `create_node` sets the same field (rule 7) |
| `closure_report`'s reason a budget judged by its heaviest path cannot be judged says to draw DEPENDS_ON among the contributors (`depends_on`) | it names `depends_on` as a `draw_edges` item; the rest of the reason is reflow2's (built 2026-12-14, build 5 step 9) | `depends_on` is run here only as a `draw_edges` item (rule 7) |
| On a design that holds steps of reasoning, `closure_report`'s traceability leg counts a requirement a step concludes as delivered when the step holds | the leg reads the records alone, so such a requirement is counted as its records read (built 2026-12-14, build 5 step 9) | what only the evaluator reads is not carried ([detailed design 7](../detailed-design/07-checks.md), choice C1) |
| The finding on prohibitions written only in prose says a Constraint can `constrains` what it binds, and to draw `constrains` to it | it says a Constraint can CONSTRAIN what it binds, and to join it with a `draw_edges` item `constrains` (built 2026-12-13, build 5) | `constrains` is run here only as a `draw_edges` item (rule 7) |
| The findings on a need delivered only by internal work, on published contracts nothing verifies, on a design that publishes no boundary, and on a published contract that does not say what two systems must agree on say to set the property with `set_artifact_intent`, `set_interface_designation` and `set_interface_spec` | the first three say to set it with `create_node` (type `Artifact` or `Interface`, its id, and the property), which keeps what it does not name (built 2026-12-13, build 5); the fourth said the same until `set_interface_spec` was served, and is reflow2's again since 2026-12-15 (build 5 step 16) | none of the three was kept when this was built (rule 7). On the owner's word of 2026-12-14 `set_interface_spec` is kept again, and its pointer was put back when it was served |
| The sentence on how to park a finding, given once in `detect_gaps`' reply, in the description `gap_to_prompt` phrases a parkable finding from, and in an orphan defect's repair (counted by `loop_status` and `graph_report`; build 5 step 7), says a parked record is counted in `swept.parked`, and that closure_report's traceability leg reads the same ruling | it says a parked record is no longer listed as open, and leaves out the first clause for good; the second was left out until `closure_report` was served, and is back (the owner's word of 2026-12-13; put back 2026-12-14, build 5 step 9) | `swept.parked` is a field of `detect_defects`, which is not kept (rule 7). The words a finding is phrased from change with it, so a prompt's id, a hash of its text, is not reflow2's for a parkable finding |
| `detect_gaps` fails the whole call when one of its checks fails or runs out of time | it answers what ran and names each check that did not under `not_computed`, a field present only when one did not (built 2026-12-13, build 5). When nothing is listed and a check did not run, `empty_because` says that checks did not run, in flo2-core's own words, never that no gap is open (2026-12-15) | a shorter list must never read as a quieter design (interface 6, rule 3) |
| `acknowledge_gaps`' refusal of an approver the design does not hold says to create them with `add_contributor`; its note on acknowledgements that name nobody says `check_intent_authority` will report them | the refusal says to record them as a Contributor first; the note leaves the clause out (built 2026-12-13, build 5) | neither tool is kept (rule 7) |
| `propagate_from`'s reply carries the steps a change breaks along the lines of reasoning it reaches, read by their rules (`inferences`), with what that costs: reasons to exist and arguments lost, objections returning, checks gone stale, rulings lost, equivalents reached. Its description of `budget_chars` says the steps are followed to the end of their reasoning however deep, and names `inferences` among the lists a reply held to its size shortens | none of these fields; the walk's own rules along a line of reasoning are kept, since they read links only. The description's sentence and the list's name are removed (built 2026-12-12, build 5) | the reasoning evaluator is not carried (the row on reasoning above) |
| `propagate_from` carried on from a design this one has as a part, where nothing here records what requires that part, says to record it with `require_resource` | it says to record it with a `draw_edges` item `require_resource` (built 2026-12-12, build 5) | `require_resource` is run here only as a `draw_edges` item (rule 7) |
| `propagate_from` asked through a hub's address carries the walk on into the member designs the change reaches | not yet: the walk names them in `continue_in`, as reflow2's does for a call not made through a hub, and carrying it on is `hub`'s, which a later build brings (interface 8) | the walk of this design and the carrying between designs are different modules |
| The note on the near-match check a generic write does not run ends by pointing to `relation_candidates` | the sentence is left out (built 2026-12-11) | `relation_candidates` is not kept, and no kept tool ranks the records one may duplicate (rule 7) |
| `search_design` with `tracked_designs`, where reflow2 serves many designs, says the server holds many designs and that `not_searched` names the pinned designs; on a person's own machine reflow2 searches the pins' exports | the note says the server does not read the export file a pin names, that the search covered this design only, and to search the pinned designs through a hub's address. It names `not_searched` again once build 7 of 8 serves it (decided 2026-12-07) | no way of running reads a pin's export (interface 8, section 8), and a reply names nothing it does not hold |
| The text index is rebuilt only at open, and `search_design`'s reply says nothing of it | an index rebuilt for an answer is reported beside it as `index_rebuilt`: one sentence for each rebuild, with why, present only on that answer (decided 2026-12-07) | the index is checked, and rebuilt if it cannot be trusted, during a call ([detailed design 5](../detailed-design/05-search.md), choice T7), and a rebuild is reported beside the answer (its section 5) |
| `scan_nodes` asked for a `node_type` the schema does not declare answers an empty list (`total` 0), though its own description of `node_type` says an unknown one "is refused rather than answered empty" | refused, in `get_node`'s words for an unknown type: that it is not a node type, the nearest names, every known type, and `describe_schema`. With `level`, reflow2's refusal of the level still comes first (decided 2026-12-07) | the description is served unchanged (rule 1), so the code keeps it; "no such type" and "none of that type" are different facts |
| Every tool reflow2 serves is there, so its replies name any of them: a refusal's pointer, the tools that write a record type (`written_by`, and `no_typed_writer` saying `create_node` does) or draw a link type (`drawn_by`) | until each kept tool is served, a reply names only the ones that are (rule 7). The writing tools come with build 4 of 8; until `create_node` was served (2026-12-11), a record type no served tool writes answered `written_by` empty with no `no_typed_writer`, and since, it says `create_node` does, as reflow2 says it (decided 2026-12-08). The import's pointer to `delete_edge` and `draw_edges`' to `create_edges` came back when each was served, later that day | a pointer to a tool that is not there sends an agent to a call that fails |
| `describe_schema` asked about one tool gives the lessons the design holds for it; with none, `none_because` says the design holds no lesson for the tool and how to record one | until build 6 of 8 brings the lessons, the block keeps reflow2's shape (`count` 0, `items` empty) and `none_because` says this build does not read a design's lessons yet, so none is listed whether or not the design holds one (decided 2026-12-08) | reflow2's sentence would be false on a design that holds lessons, and names tools not served yet (rule 7) |
| `draw_edges` runs 30 typed link tools as items, checks an item's arguments against that tool's own and refuses them in the tool's words, points to `create_edges` for a link no helper draws, and answers the two retired ones with a notice | it runs all 30 (detailed design 6). For the 27 not served on their own, a refusal of an item's arguments says they do not fit the arguments `draw_edges` takes for that tool, without the advice about a client's tool list; an item is to be sent again, not called; the pointer to `create_edges` waits for it to be served; the retired two are names it does not run; a move's note on the levels says what the mismatch is, where reflow2 points to `hierarchy_issues` (decided 2026-12-09); its pointer to `add_component` for setting the levels was left out until that tool was served and is back since 2026-12-15 (build 5 step 16) | no list publishes those arguments, so "its published input schema" would point to nothing; a pointer to a tool that is not there sends an agent to a call that fails (rule 7) |

## 9. Decided by the owner, and not decided

Decided on 2026-12-02:

- **How the 74 are listed.** All 74 are listed, with no second listing and no tool that calls another. reflow2
  lists 44 and hides the rest behind one tool, to keep the listing small for an agent; that tool is not among the
  66. The size of the listing is measured in step 4, and brought to the owner if it is too large for an agent's
  context.
- **Three of section 6's additions are kept**: the receipt, the limit on a reply's size (rule 5) and the
  cleaned-text note, because agents act on them.
- **The reply has one shape for every client**: data and one sentence of text. It is not shaped by the client's
  name.
- **Hints are kept.** At most three, in a block at the end of the reply, with their names in the notes beside the
  content, as in reflow2. A handler returns them as data (interface 7, section 8). About 58 of reflow2's server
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
- **No reply says how a line of reasoning reads.** The reasoning evaluator is not carried, to start
  ([the reasoning rules](../reasoning-rules.md), section 5). A record that takes part in a line of reasoning
  carries one note, when read in full, that flo2-core stores the line and does not evaluate it; an import's
  report counts the steps with the same note ([interface 11](11-the-import-and-export-file.md)).
  `add_verification` loses its `hypothesis_block`. About 59 reflow2 tests that could have been restated as they
  stand become named differences; that count is of words, and each test is read before it is named.
- **The usage file is left out, to start.** Its reader, `usage_report`, is not one of the 74, and about 8 reflow2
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

Not decided: nothing on this interface's own list as it stood. The point interface 7 held about that memory was
decided on 2026-12-03 (interface 7, section 8). Section 11 lists the choices made in designing `plan_epoch`'s
`steps`, each open to the owner's objection: the first of them is that a step is given by the id of a record
that is already there, where the requirement also allows a record given whole.

## 10. What a check of this interface would show

For step 4.

- The list holds exactly the 74 names, and each tool's published arguments equal reflow2 0.105.0's (compared by
  program, tool by tool), apart from the arguments section 8 names and the ones section 11 adds, each of which is
  optional and is one reflow2's entry does not hold (section 11, "How an addition is held").
- For each tool's acceptance cases, the reply equals reflow2 0.105.0's on the same design, apart from the
  differences this document names.
- A call with an argument the tool does not declare is refused in reflow2's words.
- Each settling tool's declaration equals reflow2 0.105.0's, and flo2.io's gateway signs a settling call through
  flo2-core without a change to the gateway.
- No description, hint or skill text served names a tool that is not listed. Built on 2026-12-09
  (`tools/tests/names_only_served.rs`): every string in the crates' code is read for a name among reflow2's 200 tools
  that is not served, and every description for one flo2-core does not keep; each name found that is a word, an
  argument or said only while its tool is served is listed with why, and a place where reflow2's words wait for a
  tool to be served fails once it is, until they are put back.
- Listing the tools reads no record (read counter), and its size is measured and recorded.
- The hub's list differs from the plain list only by `member` on every tool.

## 11. What flo2-core adds to reflow2 0.105.0's tools

Written on 2026-12-16 and built the same day, with the second step of the increment "increments have teeth": the
first step of the project that adds to a kept tool something a caller asks for, an argument reflow2 does not take
and a field that is on every reply. Until then a difference was a tool, an argument or a sentence left out or said
otherwise, or a field that says what flo2-core did differently on one answer (`index_rebuilt`, `not_computed` and
the like); those stay in section 8. An addition is held to rule 8, and this section is where each one is listed and
set out whole.

### How an addition is held

| What is added | Where it is kept | What holds it |
|---|---|---|
| An argument | one table in `tools`, beside the table of edited words, each row a tool, an argument and the argument's published description. It is laid over reflow2's captured list when the list is read, so the captured list stays as captured ([detailed design 11](../detailed-design/11-tools.md), section 3) | the argument check accepts it and checks what is sent for it, because the check reads the same entry a client is shown (rule 2). `describe_schema` asked about the tool shows it, in its brief form with the words cut to their first sentence as every argument's are, and so does `find_tools` once it is served. A test holds that each row names an argument reflow2's entry does not hold, under that name or as another's alias, that it is optional, and that nothing else in the entry moved |
| A reply field | one list beside the tests, each row a tool and a field of its reply | a test that sets flo2-core's reply of that tool beside one reflow2 gave takes the listed fields off first, and so does a comparison script that compares the tool; one that did not would fail on the field. A test holds that no reply reflow2 gave for that tool holds a field of that name, so taking it off hides nothing reflow2 answers |
| A refusal | with the code that makes it | it is reached only by a call that sends an added argument. Its words are flo2-core's own, and say that nothing was written |

The description of an added argument ends with one fixed sentence, so a client can tell it from reflow2's:
"flo2-core's own: reflow2 0.105.0 does not take it."

The table below is the list of additions. A test reads it and fails when it and the two lists in the code differ,
either way, so an addition cannot be made without being named here (`crates/tools/tests/added_one_place.rs`). The
same test reads the description set out below for each added argument and fails when it is not the one a client
is served; and the worked example below is called by a test, which fails when the answer differs from the one
written here in any field (`crates/tools/tests/plan_epoch_steps.rs`). So this section and the code cannot come to
differ without a test saying so.

### The additions

| Tool | Added argument | Added reply field | What it does | Since |
|---|---|---|---|---|
| `plan_epoch` | `steps` | `plan` | the increment's steps are given as records of the design, each is scheduled for the increment in the same call, the needs between them are drawn, and the reply says what the increment holds and its longest chain of needs | 2026-12-16, increment "increments have teeth", step 2 |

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
