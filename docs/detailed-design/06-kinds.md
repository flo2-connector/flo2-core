# Detailed design 6: `kinds`

**Status: agreed by the owner on 2026-12-05** ("yes, I agree with the eight choices and the six interface
changes", to every recommendation of section 4 and the changes of section 9). It is the sixth of the thirteen
detailed designs ([the order](README.md)). It says how `kinds` keeps [interface 13 (what a kind offers)](../interfaces/13-what-a-kind-offers.md)
and its half of [interface 4 (a kind's rules)](../interfaces/04-a-kinds-rules.md), on top of `graph`, `views` and
`search` as their detailed designs ([3](03-graph.md), [4](04-views.md), [5](05-search.md)) were agreed.

**Built:** `kinds` holds code, since build 1 of 8.

The checks that need a caller the gateway names, that an approver is the caller and that nothing is settled with
nobody established, came with build 7.

It is built on those documents; on the `kinds` entry of the [module list](../modules.md); on
[where reflow2's code goes](../where-reflow2s-code-goes.md) (the `kinds` rows) and
[the reasoning rules](../reasoning-rules.md); and on reflow2 0.105.0's source, read for this document: the
handlers of the 33 tools in `reflow2-mcp/src/tools/` (`capture.rs`, `exchange.rs`, `assure.rs`,
`temporal_tools.rs`, `built.rs`, `operate_tools.rs`, `ask.rs`, `query.rs` with `bulk_edges.rs`,
`claims_tools.rs`), the helpers they share (`service.rs`, `settles.rs`, `nulls.rs`, `prose_currency.rs`,
`drawn_edges.rs`), the library files they call (`supersede.rs`, `temporal.rs`, `intent.rs`, `relate.rs`,
`artifact.rs`, `budget.rs`, `balance.rs`, `operate.rs`, `claims.rs`, `genesis.rs`, `alternatives.rs`, `verify.rs`)
and the schema files.

**Changed on 2026-12-14.** The owner added four tools to this module's, which are 37: `close_increment`, and
`add_component`, `add_interface` and `set_interface_spec`, for which a part and an interface become two new units
(build 5 step 16). The module also gains four small functions a handler calls for `reconcile`
([interface 13](../interfaces/13-what-a-kind-offers.md), section 2). Where this document says 33 tools or thirteen
units it is as agreed on 2026-12-05; each addition is designed in detail when it is built. The part unit and the
interface unit were built on 2026-12-15 (build 5 step 16): section 3, "A part and an interface". `close_increment`
was built on 2026-12-16 (the first step after build 5, increment B step 1), in the epoch and release unit: section
3, "Closing an increment that will not be finished".

**Added on 2026-12-16.** `plan_epoch` takes an increment's steps (the increment "increments have teeth", step 2).
reflow2 0.105.0's `plan_epoch` takes no steps, so nothing of this is drawn from reflow2: section 3, "Planning an
increment with its steps". What a client sees of it is
[interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11.

## 1. What `kinds` is for

Everything that is particular to one kind of record or link: each kind's constructor and status moves, its
guards, the rules it registers with `graph`, and what is worked out when one of its records is read. `graph`
holds none of it (rule 3 of the module list).

It provides interface 13, and the rules side of interface 4. It uses `graph` (interfaces 3 and 4), `schema`
(interface 2, for a kind's list of statuses and the like), `views` (interface 14) and `search` (interface 15).

## 2. Its parts

One crate, `kinds`. One module per unit of the module list, and a shared part that several units call.

**What a unit writes and reads through (2026-12-23, on the owner's word).** No function of `kinds` names an open design, its
batch, a read view, the held results or the text index. A write takes `&mut dyn graph::Writer`, a check that only reads the
batch `&dyn graph::Writer`, a reading any `graph::Reader`; the near-match check takes `&dyn search::ReadsAlike`; a component's
built reading and "is this record withdrawn" take `&dyn views::Results` and the view they are of. The program hands in the real
ones, which answer those traits, so no caller changed. The rules a unit registers are functions of a `Writer` too, kept by
`graph` as a list of boxed functions, which is why the trait is taken as `dyn` and not as a type argument.

| Unit | Tools it does the work for | Rules it registers with `graph` (interface 4, section 7) |
|---|---|---|
| project start | `genesis`, `set_closure_criterion` | none |
| requirement | `add_requirement`, `set_requirement_status`, `set_requirement_lineage`; the writes of `receive_from_design` and of `send_to_design` with `moved` or `piece`, through `hub` (detailed design 9, choice H1; built 2026-12-11) | intent moves only on the owner's word (before a record is put), registered once for the four types reflow2 guards: requirement, decision, design rule and epoch |
| capability | `add_capability`, `set_capability_status` | none |
| part (added 2026-12-14, built 2026-12-15) | `add_component` | none |
| interface (added 2026-12-14, built 2026-12-15) | `add_interface`, `set_interface_spec` | none |
| decision | `add_decision`, `set_decision_status`, `set_quality_target`; the write of `send_to_design` with `derived`, through `hub` (the same) | the discontinued mark (read, every type) |
| constraint and targets | `add_constraint` | a budget summed down its parts (read) |
| verification | `add_verification`, `set_verification_status` | the kept-record rule (decided 2026-12-03), built with build 5's checks, its first readers (the owner's word of 2026-12-10) |
| finding | `record_finding` | none |
| artifact and checksums | `add_artifact`, `link_artifact`, `set_artifact_checksums`, `realizes` | a component's built reading (read) |
| change event and snapshot | `add_change_event`, `snapshot_before_change` | none |
| epoch and release | `add_epoch`, `plan_epoch` (with an increment's steps since 2026-12-16), `close_increment` (added 2026-12-14, built 2026-12-16), `add_release`, `release_includes_all` | none: a delete that would lose a plan is the typed links unit's, beside `schedule_for`; a close takes its items off past that rule, the plan put on the record first (section 3). Planning with steps registers no rule either: it only adds to a plan |
| question and answer | `ask_question`, `answer_question` | none |
| typed links and their review | `draw_edges`, `governed_by`, `authored_by`, `review_relations` | a signature in someone else's name, and the removal of one (before a link is put or deleted); a delete that would lose a plan not on the record (before a schedule link is deleted, and before a record of each type a schedule link joins is deleted); a claim on a moment that was withdrawn (before a schedule link is put); the acting agent beside the person (after a write); the guards on a reasoning link |
| claims and seats | `claim_region`, `release_claim`, `mint_seat` | none |

The shared part, `common`:

| File | Holds | Drawn from |
|---|---|---|
| `fields.rs` | a field required to create and optional to revise; a null that unsets a field, and the fields that cannot be unset; the optional-field setters; the revise-or-create write (decided 2026-12-08): in one batch, read the record, and if it is there keep its stored fields and lay the call's over them, else put it as new | `service.rs` `RequiredFields`, `nulls.rs`, `capture.rs` setters; `graph.rs` `upsert_node` |
| `owners_word.rs` | the table of which statuses settle intent; whether a write settles intent anew (added 2026-12-11, for `create_node` and `create_nodes`, and read by `replace_text`); whether a call can give the owner's word (moved here from the decision unit on 2026-12-11, for `replace_text`); an approver who must exist; signing as approver; the note when a status move carries nobody's name | `settles.rs`, `capture.rs` approver helpers, `intent.rs` (`newly_settles`), `service.rs` (`call_can_give_the_owners_word`) |
| `near_match.rs` | the near-match check: the four numbers, which hits may refuse, the three ways on (sharpen, `distinct_from`, `replaces`), and the refusal in reflow2's words (choice K2) | `capture.rs` `search_first`, `refuse_unless_deliberate`, `check_replaces`, `keep_the_choice`; `supersede.rs` |
| `held_elsewhere.rs` | the same question asked of another design of the hub, after the write and with no refusal: which records say a thing once for a hub, and how close two must read, each way (added 2026-12-28) | none: reflow2 0.105.0 has none of it |
| `keep_prior.rs` | keeping a revised record's earlier content as a snapshot, when no snapshot already holds it (choice K3); the same for what an import replaced, which `tools` hands to `exchange` (`BeforeAnImport`, added 2026-12-23; section 3); a record's snapshots, oldest first | `temporal.rs` `preserve_prior_state`, `prior_state_coverage`, `snapshots_of`; `capture.rs` `revision_of` |
| `prose.rs` | a status that has moved past its prose; a settled question whose prose still reads open; a name that still reads open | `prose_currency.rs` |
| `drawn.rs` | the reply's sentences for links drawn and already present | `drawn_edges.rs` |
| `bulk.rs` | a bulk write's words: an item that failed, the refusal of a batch with a failure in it, and what a check of the whole batch says; one copy for `set_artifact_checksums` and `create_nodes` (added 2026-12-11) | `bulk.rs` `BulkFailure`; `service.rs` `bulk_result_noting` |
| `resolve.rs` | the type of the record an id names, when a call leaves it out: given, it is used; held by one type, that type; held by several, refused in reflow2's words, naming the argument to pass; held by none, refused in reflow2's words, except for a link tool that names a usual type for that end, which takes it, so the missing record is refused by the link's own check as in reflow2 (`resolve_node_type_or`). Used by `kinds`' link tools and by `tools`' handlers, so there is one copy (added 2026-12-08, when `graph`'s link was given its end types). It also holds reflow2's typed-id convention, the type each id prefix names (`ID_PREFIXES`), which `delete_node` reads when no type is passed (added 2026-12-11) | `service.rs` `resolve_node_type`, `resolve_node_type_or`; `query.rs` `ID_PREFIXES` |
| `design_reference.rs` | the reference a design keeps for a record another design holds, `xref:<design>:<record>`, written or refreshed with the fingerprint of that design as this one last pinned it; one copy for `review_relations` and `add_decision` with `other_design`, and for `receive_from_design` and `send_to_design` (moved here from the typed links' review on 2026-12-11); and every reference read with its links, for `upstream_status`, or without them, for a change's spread carried into this design (both added 2026-12-22) | `crosslink.rs` `ensure_design_reference`, `reference_id`, `design_references` |
| `described_source.rs` | which version of its source a design describes (added 2026-12-28): a Resource of the `resource_type` `described-source`, read by the index of that property, written with what it said before kept, and contained by the design's project | none: reflow2 0.105.0 has none of it |
| `pin.rs` | the pin a design keeps of another design it depends on (added 2026-12-22, build 8, step 2): its shape, read whole and written whole, where it is watched, and what a declaration may not say; one copy for `hub`, which declares a pin and compares it, for `checks`, whose walk goes on into the pinned designs, and for `design_reference.rs` | `depends.rs` `DependencyDeclaration`, `declare_external_dependency`, `declared_dependencies` |
| `credit.rs` | the writer's credit, asked for by `callpath` once per batch; and the check of the writer, asked before a write's batch is opened (added 2026-12-05) | `attribution.rs`; `acting.rs` |
| `definitions.rs` | the definitions `views` and `search` are handed (decided 2026-12-05, choices V1 and T6); the table of four chains by which a record touches an open increment and the status an open increment reads, each written here once (`TOUCHING_CHAINS`, `OPEN_STATUS`; moved here from `checks` on 2026-12-17), read by `checks` as they are and handed to `views` as data with the rule's name and version (`chains_definition`; [detailed design 7](07-checks.md), "The four chains are one table, read from either end"); and the table of which stored values settle intent, from `owners_word.rs`, handed to `exchange` for an import (decided 2026-12-08: one copy, so the import's `proposals_only` fault and its count of records arriving settled without a signature read the same table as the rule that refuses intent settled with nobody established) | `detect.rs`, `structure.rs`, `search.rs` constants; `intent.rs` `SETTLING` |

The public types:

| Type | What it is |
|---|---|
| `Units` | every unit, with `register` (all rules, once, while a design is put together) and `definitions` |
| one arguments type per tool | the tool's arguments as the handler in `tools` read them (choice K1) |
| `Reply` | named fields for the reply, which the handler puts in its answer |
| `Refusal` | a refusal in the kind's own words, passed up unchanged (interface 13, rule 2) |
| `KindsError` | a refusal, or a failure met in `graph` or `search` (section 5) |

```mermaid
flowchart TB
  tools["tools: a handler"]
  callpath["callpath: credit the writer"]
  checks["checks and hub: ask a kind, make a record"]
  subgraph kd["kinds"]
    units["thirteen units: constructors, status moves, link tools"]
    common["common: fields, owner's word, near-match, keep prior, prose, credit"]
    rules["registered rules"]
    defs["definitions for views and search"]
  end
  gr["graph: the batch or view; registered rules run at their points"]
  vw["views: withdrawn set, counts"]
  sr["search: the near-match scores"]
  tools --> units
  checks --> units
  callpath --> common
  units --> common
  units --> gr
  common --> sr
  common --> vw
  rules -- "registered once" --> gr
  gr -- "runs at its point" --> rules
  defs -- "handed on by tools" --> tools
```

## 3. How each ask is carried out

### Registering, once

While a design is put together, `tools` asks `kinds::register_rules` (`Units::register` when this was agreed), and gives it
whatever takes and runs a kind's rules: the open design, or in a test its stand-in (2026-12-23). Each unit registers its
rules, in a fixed order
(interface 4, rule 6), and `tools` asks `Units::definitions` and hands them to `views` and `search` when it
attaches them. It hands the table of which stored values settle intent to `exchange` for each import (added
2026-12-08). After that the set never changes (interface 4, rule 1).

### A constructor (`add_requirement`, `add_capability`, `add_decision`, `add_constraint`, and the other `add_` tools)

reflow2's order of steps is kept, with three changes:

1. **Check the arguments before anything is written.** Statuses against the kind's list (read from `schema`); an
   approver who must exist when a status that settles intent is asked for (`common/owners_word.rs`); the fields
   required to create; the kind's own field rules (a failed route's fields, a proof hole's fields, a decision's
   `kind`, a constraint's margin and composition, a change event's commit ids and repair). reflow2 checks a
   decision's `kind` after the write and relies on the call being discarded; here it is checked first.
2. **The near-match check, before the write** (choice K2). For a new record of a type that is checked, with at
   least 12 words in its name and main text, the unit hands `search` the text and the record as it would be
   stored, as one of the batch's own records. `search` scores it with the committed records and the batch's
   records counted (decided 2026-12-05, choice T5). The unit keeps the hits scoring at least half the new
   record's own score, the first 6 of the 12 asked for, and refuses, in reflow2's words, if one of them may
   refuse (a record of the same type, not named in `distinct_from` or `replaces`, not a link target the call
   names, and not an exploratory decision when a decision is made). Nothing has been written, so a refusal
   needs no undo.
   *Changed on the owner's word of 2026-12-07:* the record handed to `search` holds only the fields reflow2
   0.105.0's constructor had written when it checked, not every field "as it would be stored". For a requirement
   these are its name and statement; `claimed_by` and a failed route's fields were written after the check, so
   they are searched once written but not scored for the new record. Each other kind's fields are read from
   reflow2 when its constructor is built: for a capability, its name, description, status and tier (its links are
   drawn after the check); for a constraint, every field the call gives, since reflow2 checked it after all of
   them were written.
   *Corrected on 2026-12-08, from reflow2 0.105.0's handlers:* "a type that is checked" is not every `add_`
   tool. Of the kept constructors, `add_requirement`, `add_capability` and `add_decision` run the check and may
   refuse; `add_constraint` runs it and only reports `search_first`, never refusing; `add_artifact`,
   `add_change_event`, `add_epoch`, `add_release` and `add_verification` run no near-match check. Steps 1 and 3
   apply to all of them.
3. **Write through the batch**, then the side writes. An existing id is revised and a new one created by
   `common/fields.rs`' revise-or-create write, as reflow2's `upsert_node` does; `graph`'s change of a record
   never creates one (decided 2026-12-08). The side writes: the approver's signature link, the links the call
   names, what `replaces` moves (the older record's ending as a change event with a snapshot, the satisfying link of a
   capability or the allocation of a component moved over, and the new record withdrawing the old), the
   record's earlier content when a revise loses it (choice K3), and the fields a null unsets.

The unit returns its named fields (`edges_drawn`, `replaced`, `judged_distinct`, `search_first`, `revision`,
`approver_not_drawn`, the kind's own hint, and the like). The handler in `tools` adds what is not the kind's: the
cue blocks and the hints already offered to this caller's seat (decided 2026-12-03, interface 7, section 8).

### A part and an interface (`add_component`, `add_interface`, `set_interface_spec`)

Designed in detail when built, on 2026-12-15 (build 5 step 16), as the note at the top says. Two units,
`component.rs` and `interface.rs`, each drawn from reflow2 0.105.0's handler in `capture.rs`, its request type in
`service.rs` and the functions of `graph.rs` it calls.

**A part** (`add_component`) is a constructor as above. A new one needs `name` and `description`; the
description is stored as the part's `purpose`, as in reflow2, so a null for `description` names no property and
unsets nothing. A new one without it is refused asking for `description`, the name the tool takes, where reflow2 asks for
`purpose` (2026-12-28). `level`, `kind`, `tier` and `status` are written when given; `graph` fills in a level of
`component` and a status of `planned`. A null unsets `kind` or `tier`, puts `level` back to its default, and is
refused for `name` and for `status`. The near-match check reads the name and the description together, and for a
part it may refuse: the three ways on are to sharpen the existing part, to judge the new one distinct
(`distinct_from`), or to say it takes the old one's place (`replaces`), which moves the functions allocated to the
old part (`ALLOCATED_TO`) to the new one, draws `OBSOLETES` and records the old part's ending. A part replaces
only a part. reflow2's reply ends with a hint to run its defect report; flo2-core does not keep that tool, so a
part is written with no hint (interface 10, section 8).

**An interface** (`add_interface`) needs `name`; `description` and `spec` are written when given. Its two sides
may be named in the same call. Each id in `provided_by` must be a part. Each id in `consumed_by` may be a record
of any type that is there (a part, a capability, a requirement, an actor), and is taken as a part when no record
holds it, so the refusal names a part. Every side is resolved and refused before anything is written, so an
interface is never left with half its sides. `PROVIDES` and `CONSUMES` are then drawn; a side already drawn is
reported as present and not drawn twice. A null for a side means none. The near-match check reads the name alone
and never refuses: what reads alike is reported in the reply and the interface is written. The hint says the
sides named are drawn, or to name them; it depends only on the sides named in this call. Where reflow2's refusal
of a missing side says to draw `provides` or `consumes` later, flo2-core names the `draw_edges` item, and where
its hint goes on to its defect report, flo2-core's ends (interface 10, section 8).

**What a consumer of an interface must agree with** (`set_interface_spec`) is not a constructor: the interface
must be there. Each field given (`medium`, `paradigm`, `payload_format`, `payload_schema`, `endpoint`,
`operations`, `auth`, `transport_security`, `error_model`) is written and every other property is kept, so a
contract can be filled in over time; a null leaves a field alone, as leaving it out does. `units` is stored as
the list given, each entry trimmed and an empty one dropped. No earlier copy is kept and the reply is the record
alone, as in reflow2. A value outside a field's list never reaches the unit: the tool's published arguments list
each field's values, so the call is refused before it runs, as it is in reflow2, whose own words for an `auth`
that names a role are therefore never said; the schema's check stands behind the argument check here.

The tests (`crates/tools/tests/reflow2_parts_and_interfaces.rs`) import five designs reflow2 made in memory and
make the 134 calls it answered, in order: 62 answers, 44 refusals and 28 reads back, each reflow2's field for
field but for the three differences above. Two things in that file are read as interface 15 already says they
are: records of equal score are compared as a group, because reflow2 lists them in the order its index holds
them and flo2-core by id; and the design whose calls depend on a near record's score is one where every record
was written once, because reflow2's scores on an index that has seen revisions differ from a fresh one's
(measured again on 2026-12-15: after 17 interface writes reflow2 named no near record for a long name, and with
the same records written once it named one, as flo2-core does).

### Closing an increment that will not be finished (`close_increment`)

Designed in detail when built, on 2026-12-16 (the first step after build 5), as the note at the top says. It is in
the epoch and release unit (`epoch/close.rs`), drawn from reflow2 0.105.0's `close_increment.rs`, its handler in
`temporal_tools.rs` and its request types in `service.rs`, in reflow2's order and words.

A planned increment is closed as `deferred` (still meant, later), `dropped` (no longer meant, with the reason) or
`superseded` (by the increment `superseded_by` names). The close is the owner's word, so `approver` is required and
must be a contributor of the design. Every item scheduled for the increment and not finished is answered for,
once: it `moves` to another open increment, it is `dropped` from this one with its reason, or, on a deferral only,
it `stays`. An item that is delivered, was withdrawn or is marked `dropped` needs no answer and is counted in the
reply. Several increments are folded into one by superseding each with it and moving their items there.

Every check runs before the first write, in this order: the way of closing and the approver; the increment (there,
and `planned`); the reason a drop needs; the successor (named only for a supersession, there, another increment,
not itself closed; one that arrived is allowed); every answer, with every problem named in one refusal (an item
answered twice, one not scheduled here, one that is not unfinished, staying on anything but a deferral, moving
nowhere, to the increment being closed, to one that is not there or is not `planned`, dropped with no reason, and
every unfinished item left unanswered); and the place the close is recorded. A refused close writes nothing.

**The plan is on the record before an item leaves.** When an item moves or is dropped and the increment's latest
snapshot does not hold its plan as it stands (`typed_links::schedule`'s reading, the one a delete is held to), the
close needs `recorded_in`, an epoch that arrived, and files the plan's snapshot there itself
(`keep_prior::snapshot_state`). `recorded_in` is checked whenever it is given, and the close's record is pinned to
it. The close then takes each leaving item's schedule link off. The registered rule on that delete asks that the
latest snapshot hold the plan as it stands, which is true for the first item and false for the second, the plan
having moved; so the close deletes through one function of the unit that owns the rule
(`typed_links::schedule::unschedule_on_the_record`, reflow2's `delete_schedule_edge_on_the_record`), which tells
the rule, for that one delete, that the caller has put the plan on the record. Nothing outside `kinds` can say so,
and every other rule on the link's delete still runs.

What is written: the snapshot, when one is needed; for an item that moves, a schedule link to where it goes with
the modality it had here and the day the close was made, unless it is already scheduled there, when that claim is
left as it is, and then its link here taken off; for an item dropped from the increment, its link here taken off
and nothing else, so the item keeps its own status; the increment's status, with `close_reason` and
`superseded_by` as this call gives them and never an earlier close's; the approver's signature on the increment;
and one change event of type `scope_change`, named `chg:<the increment's id without "epoch:">-closed-as-<how>`
(numbered `-2`, `-3` when the increment was reopened and closed the same way again), whose summary says how it
closed and what became of every unfinished item, with a `CHANGED` link to the increment, to each item that moved
or was dropped and to each increment that took one. The reply names the increment, its new status, the change
event, the snapshot when one was filed, how many scheduled items were delivered, withdrawn and marked `dropped`, and
each answer.

**Which items are unfinished is `checks`' reading.** Delivery is worked out in `checks`, which `kinds` may not
use (the module list). The handler in `tools` asks `checks` for the increment's unfinished items
(`reports::arrival::unfinished_items`, the reading `arrival_delta` makes) and hands the answer to the unit, as it
carries `reconcile`'s results to this module. So a close and `arrival_delta` cannot come to read delivery two
ways, and choice C1 of `checks` holds here too: a requirement a step of reasoning concludes is read as delivered
through its capabilities only.

Where reflow2's refusals point to a tool flo2-core does not keep, they point to what does the work here
(interface 10, rule 7 and section 8): an increment already closed is reopened with `add_epoch` and
`status: planned`, where reflow2 names `set_epoch_status`; an item still owed in an increment that arrived is
moved with a `draw_edges` item `schedule_for`, where reflow2 names the tool; and an approver who is not there is
recorded as a Contributor first, where reflow2 names `add_contributor`, as every approver check here says. With
the tool served, the three refusals of a closing status by `add_epoch` name `close_increment` again, in reflow2's
words.

The tests (`crates/tools/tests/reflow2_close_increment.rs`) import five designs reflow2 made in memory and make
the 237 calls it answered, in order: 30 closes answered, 104 refused and 100 reads back (the increment, the
close's record, the changes, the snapshots and `arrival_delta`), each reflow2's field for field but for the three
differences above; the three reopenings among them are made with `add_epoch`, and what the increment then holds
is compared.

### Planning an increment with its steps (`plan_epoch` with `steps`)

Built on 2026-12-16 (the increment "increments have teeth", step 2), as the note at the top says. It is in the
epoch and release unit, in a file of its own (`epoch/plan.rs`). reflow2 0.105.0's `plan_epoch` takes no steps, so
this part has no source in reflow2: its words and its order are flo2-core's own, written after
`close_increment`'s, whose way of checking it follows. The argument, every refusal's words and the reply's new
field are set out in [interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, and are not
said again here.

**One function does `plan_epoch`'s whole work**, `plan`. It is given the batch, the epoch's arguments as `add`
takes them (reflow2's `AddEpochReq`, unchanged, one type for `add_epoch` and `plan_epoch`), the arguments sent as
null, and the steps: a list, empty when the call gave none. It answers what `add` answers, the epoch as written,
and beside it the increment's plan. A step is an id, a type when the call gives one, a modality when it gives one,
and the ids it needs first. The handler in `tools` takes `steps` out of the call's arguments before it reads the
epoch's and before it reads which were sent as null, so the epoch's arguments type stays reflow2's and a null for
`steps` unsets nothing.

**Every check runs before the first write**, in this order:

1. **The epoch's own checks**, as `add` makes them, in reflow2's order and words: a status that would close the
   increment, a new epoch with no sequence, the fields required to create, the kind of epoch, a status `plan_epoch`
   would not leave, and the schema's check of each value. So a call that reflow2 refuses is refused in the same
   words whatever its steps hold. `add` checks and then writes; so that the steps can be checked between the two,
   its body is split inside the unit into its checks and its write. `add` itself runs one after the other and is the
   same for `add_epoch`, which still calls it. One refusal of `add`'s comes after its write, as reflow2 makes it: a
   null that unsets nothing (one sent for `status`, or for a property the schema keeps additive). It reads nothing
   of the design, so the shared parts offer it on its own (`common/fields.rs`, `refuse_what_a_null_cannot_unset`,
   which `unset_nulled` asks as before), and with a step given it is asked here, before the steps are read, so that
   the epoch's own refusals all come first. With no step it is asked where reflow2 asks it.
2. **The increment is open.** With at least one step, the status the call would leave on the increment must be
   `planned`: a new epoch lands so, and one that exists keeps the status it has. An increment that arrived or was
   closed is refused its steps, on its own, before a step is looked at.
3. **Each step, in the order given**: its id is not empty; it is not given twice (a step given again is read where
   it is given first, and the problem is said once); its type, given or worked out from the id by the key `graph`
   keeps (`common/resolve.rs`), is one a SCHEDULED_FOR link may leave from, read from the schema as the typed links
   unit reads it for its delete rule; a record of that type holds the id; its modality is one of the two; and, when
   the step is already scheduled for the increment, the modality given is the one the claim has. Which items are
   already scheduled is read once, before the first step, as the plan stands (`typed_links::schedule::live_plan`,
   the reading a delete is held to and `arrival_delta` makes).
4. **Each need of each step, in the order given**: its id is not empty; it is not the step itself; it is another
   step of this call or an item already scheduled for the increment; and the schema lets a DEPENDS_ON link join
   the two types, which it does for every pair today.
5. **No circle.** The needs already drawn are read: for each item that is scheduled for the increment or is a
   step of this call, its DEPENDS_ON links out, keeping those that end at another such item. With this call's
   needs laid over them, a circle that one of the call's new needs is part of is a problem. A circle that was
   there before, and that none of the call's needs touches, is not this call's to refuse: the reply says it.

Checks 3 to 5 gather every problem and refuse once, naming them all, as a close names every problem with its
answers. A refused call writes nothing, the epoch included.

**What is written, and through what.** The epoch, by `add`'s write, as before. Then, for each step not already
scheduled, the schedule link, through `typed_links::schedule::schedule_for`, the body a `draw_edges` item
`schedule_for` runs, handed both types so it works out nothing again, the step's modality or `expected`, and no
`recorded_at`. Then, for each need not already drawn, the DEPENDS_ON link from the step to what it needs, through
`typed_links::link_tools::depends_on`, the body a `draw_edges` item `depends_on` runs, handed both types and no
`argued_by`. So a link drawn here is the link those two draw, and every rule registered on a link's put runs on
it. A step already scheduled and a need already drawn are not written again, which also leaves a need's other
properties (a weight, a claim that argues for it) as they are. Nothing is deleted and no modality is changed:
adding to a plan is free of the rule that a plan be on the record (`schedule_for`'s own words), so the call needs
no snapshot. The writer's credit is the epoch's, as before: the call writes links to its steps, not the steps.

**The plan in the reply** is read last, through the batch, so it holds this call's writes: how many items are
scheduled for the increment (`live_plan` again), and the longest chain of needs among them, read from each item's
DEPENDS_ON links out again. For the chain a need is any DEPENDS_ON link between two items scheduled for the
increment, whoever drew it, since a link does not say who drew it; a link to a record outside the increment is not
followed. The chain is worked out on those items alone: the longest one, and among equals the one whose ids come
first, id by id. It is worked out item by item with no call inside a call, so a long chain costs no depth: an item
is placed once every item that needs it is placed, and keeps the length of the longest chain that goes on from it
and the item that follows; two chains of one length from one item differ first in the item that follows, so the
least id there settles a tie and no list is kept for each item. With nothing scheduled, with no need among what is
scheduled, or with a circle among the needs, no chain is given and one sentence says why. The reading is one
function over a reader. The increment's sixth step asks the same needs for another answer, the order they give
(below), and reads them through it; the chain itself stays private to the unit.

**The order the needs give** (built on 2026-12-16, with the sixth step of the increment). The step that puts the
current increment on `what_next`'s reply asks for the unfinished items of an increment in the order of their needs
([detailed design 7](07-checks.md), "What is next in the current increment"). The unit offers it as one more
function of this file, beside the plan's own reading (`order_of_needs`, answering `NeedsOrder`): handed a set of ids
and where the DEPENDS_ON links of each run (read by the caller since 2026-12-26, and by this function until then),
it counts a need by the rule the chain counts one by, and answers the ids in order with the circle that holds some
of them up, when there is one. An item is placed once every item it needs among the set is placed, and among those
free the least id is placed first; so no item comes before one it needs, and one set always gives one order. When
items are left and none is free, the needs run in a circle: what is left is placed in order of id, nothing is
refused, and one circle among them is answered, each item needing the next and the last the first, from its least
id. The chain's reading and this one find that circle by one function. It reads nothing itself: the caller makes one
ask for each id, its DEPENDS_ON links out, and reads no record. It writes nothing and words nothing: the sentence a
reply says of a circle is `tools`'. A test of the unit holds the order on the worked example's steps, with no need,
with a need whose other end is not handed in, and with a circle and an item that waits on it.

**Why DEPENDS_ON.** The schema's links were read for one that says "this one needs that one first" between two
records that can be scheduled (a requirement, a capability, a question, a check, a decision). PRECEDES joins two
epochs only. BLOCKS and CAUSES join any two records but say something else: that one stalls another, that one
brings another about. DEPENDS_ON says "the source needs the target", joins any two types, refuses a record to
itself, and is already what the design's other readings follow: a change's walk, the circular dependency the
checks find, a budget summed along a path. So no link type and no property is added, the schema files stay as
copied from reflow2, and a design with planned steps exports as one reflow2 reads. What follows from the choice:
a need between two capabilities that are each allocated to a part counts in the coupling `graph_report` weighs,
as any dependency between them does.

**No rule is registered.** The checks above are the call's own. A need drawn between two scheduled items by
`create_edge` or by a `draw_edges` item is not held to them: a circle made that way is not refused, as it is not
in reflow2, and is said by the reply's sentence and found by the circular-dependency check.

**What the call reads.** Nothing of a whole type, no search and no derived result. With no steps: the links
scheduled for the increment, one ask, as many links as it holds items; for each of those items its record by id
(`live_plan` reads it to pass over a link whose item is gone) and its DEPENDS_ON links out, one ask each. With
steps, beside that: each step's record, one read; each step's DEPENDS_ON links out, one ask, in which a need already
drawn is seen, so no need's link is read on its own; what the two link functions read to put a link; and, once the
writes are made, the plan and each item's links out again for the reply. So the reads grow with the steps given,
with the items scheduled for this increment and with the DEPENDS_ON links out of those items, and not with the size
of the design: a step in the middle of a long chain of dependencies costs its own links, and the chain is not
walked. A new increment with no steps reads one empty list more than before.

The tests. The unit's own (`epoch/plan.rs`, on the in-memory store): the worked example's plan; every problem a call
can hold named in one refusal, in its words, with the batch left as it was, the epoch's own fields included; one
wrong step among good ones; an increment that is not open; the epoch's own refusals first; a step and a need already
there left as they were, with their other properties; a circle the call would close and one that was there before;
the chain (the longest, each kind of tie, no need, a circle, a chain of twenty thousand); and the words for a pair
of types the link does not join, which no call reaches while the schema's DEPENDS_ON joins any two, read against a
link type that does hold its ends. In `tools` (`crates/tools/tests/plan_epoch_steps.rs`), each call made as the call
path makes it: the worked example of interface 10 read out of the document and answered field for field, and sent
again, when nothing is committed; a call with no steps, a null or an empty list answered as reflow2 answers it once
`plan` is taken off; the refusals a call can reach, with nothing committed after each; and a step that does not fit
its published description refused before the call runs. The calls reflow2 answered for `plan_epoch` are replayed as
before and compared with `plan` taken off ([detailed design 11](11-tools.md), "What flo2-core adds to a reflow2
tool"). `crates/host/tests/reads_do_not_grow.rs` holds a call with steps to the same reads on a design ten times
larger, and `crates/host/tests/over_stdio.rs` makes one through the whole program.

### A status move (`set_requirement_status`, `set_decision_status`, and the like)

Read the record (absent is refused); check the status; where the move settles intent and names no approver,
reflow2 records it with a note and does not refuse, and that is kept; write; sign as approver when one is named;
add the reply's prose fields (`prose_currency`, `settled_question_prose`, `name_still_reads_open`,
`carries_nobodys_name`). Every other property is kept.

### Accepting into an increment (`scheduled_for` on the four accepting tools)

Built on 2026-12-17, with the seventh step of the increment "increments have teeth"
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`set_requirement_status`: the
argument `scheduled_for`"). The four units that accept are as they were: `requirement::add` and
`requirement::set_status`, `decision::add` and `decision::set_status` take the arguments reflow2's take and write
what reflow2's write. The scheduling is one ask more of the schedule unit, made by the tool's handler in the same
batch after the unit has answered (`typed_links/schedule.rs`, `schedule_accepted`). It is handed the batch, the
record's type and id, and the increment's id.

1. Read the record as the batch holds it. When its `status` does not read `accepted`, refuse: the call leaves it at
   another status. A record that states none reads `proposed`.
2. Read the DesignEpoch of that id. When there is none, read whatever record holds the id, to say in the refusal
   that the design holds no such increment or what type the record is. When the epoch's `status` does not read
   `planned`, refuse with the status it reads; an epoch that states none reads `arrived`, as everywhere. Each of
   these refusals ends with the open increments, by one ask of the index for the DesignEpoch records whose `status`
   reads `planned`: the first ten in order of id, how many more there are, or that the design holds none.
3. Read the link from the record to the increment. When it is there, write nothing: the claim stands as it is, its
   `modality` included.
4. Otherwise write the link through `schedule_for`, with no `modality` stated, so it is `expected`, and no
   `recorded_at`: the one place a SCHEDULED_FOR link is written, so the link is the one a `schedule_for` item of
   `draw_edges` writes.

Every refusal is flo2-core's own words and says that nothing was written (interface 10 gives them); the handler
discards the batch on it, so the accept is not written either. The unit's own refusals have come first, since the
unit ran first. On the path that schedules it reads three stored items and writes one link; nothing is scanned.

The rule that only an open increment is named is this ask's, and `schedule_for` is not changed by it: a
`schedule_for` item of `draw_edges` still schedules for any DesignEpoch that stands, and for a Release, as reflow2's
does.

**A moment that was withdrawn takes no claim** (2026-12-25). A rule the unit registers, run before a SCHEDULED_FOR is
put, asks what withdraws the moment, by the links into it, when the claim is new or its modality is another, and
refuses with the decisions that did. So every route meets it, `create_edge` among them. The planning of steps, the
moving of an item by a close and `scheduled_for` ask first, so each refuses in its own words and names every other
problem beside it. A claim said again as it stands is written as before. An import is not asked: a design's own
history holds claims on moments withdrawn since, and must come back whole. The release's manifest leaves out what the
set of withdrawn ids holds, the set its status snapshot is marked from, read once for both.

**A claim on another moment is not looked at.** `schedule_for` reads only the link from the record to the moment it
is given, and so does this ask. A record already scheduled for one open increment and accepted with `scheduled_for`
naming another gains a second claim, and the first stays as it is
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, choice 74). A test holds it.

**Whether a record is withdrawn is not asked here.** `decision::discontinued` answers from the set `views` keeps, as
before, and nothing is added beside it. The reading `checks` makes after a write may not scan, and reads the one
record's own links, by the rule `views` offers (`views::Withdrawn::withdraws`), of the definition `kinds` hands
to `views` (`common::definitions::view_definitions`); it needs no function of `kinds`' own
([detailed design 4](04-views.md), section 3).

**What touches an open increment is written here, once** (2026-12-17). The table of four chains was `checks`'
own, and a second module now reads it: `views` keeps the ids that touch each open increment
([detailed design 4](04-views.md), "The ids chained to a record"). `views` may use only `graph` and names no
type of a design, and `checks` may use `kinds`, so the table is written where both are served from, the
definitions unit: `TOUCHING_CHAINS`, the rows; `OPEN_STATUS`, the status an open increment reads; and
`chains_definition`, which hands `views` the rows as data with the record type (DesignEpoch), the property
(`status`), that value, and the rule's name and version. The version is raised with any change that changes
what is kept for some design. A test of this unit holds that the definition is the table, row for row, and that
every link type, the record type, the property and the value it names are the schema's.

### A typed link (`governed_by`, `realizes`, `authored_by`, `review_relations`, and `draw_edges`)

Each link tool checks its own guard (a ruling that parks only from an accepted decision, and is said to be in force
only while no accepted decision has withdrawn it; a file that realizes only a capability, a component or an
interface; a review relation that needs its reason in one sentence and never revises one already stored), then draws
the link through the batch, keeping the properties of a link already there where reflow2 keeps them.

The typed-links unit also registers rules, so a link is guarded however it is written (`create_edge`, an import,
or a tool), as reflow2 guards it in its graph. Built on 2026-12-09, with `add_decision`, `governed_by`,
`authored_by` and `review_relations`:

- **A signature is the caller's own.** Where a trusted gateway named the caller, an author link naming anyone
  else is refused, and so is the removal of one, in reflow2's words. On a person's own machine, where the caller's
  word is taken, and when nobody is named, nothing is checked, as reflow2 checks nothing there. reflow2 also asks
  the same question before the write, in words that add the record's id; that early ask is not kept, and the
  rule refuses at the write. It runs on an import too (choice X2).
- **The acting agent is recorded beside the person.** When an agent is named, it is added beside each role the
  write added or re-dated (`authored_via`, `reviewed_via`, `approved_via`), and drawn once as acting for the
  person. It runs on an import too.
- **The guards on a link of a line of reasoning.** A premise or conclusion link that would close a circle is
  refused; a step concludes one record; a failed route is never a premise, a conclusion or an objection (it may
  corroborate). These run on an import too. When a premise is taken away, a step's name that was generated from
  its premises is written again with the new count; a name somebody wrote is kept.
- **How a line of reasoning reads is not a rule of a kind** (since 2026-12-24). `checks` works it out, and the
  handlers of the reads ask it. Until then a record that takes part in one read with `reasoning_note`, which said
  that the line was stored and not evaluated.
- **A read rule that fails** leaves its field out, and the reply names it in `readings_missing`.

Under interface 10's rule 7 the words name no tool flo2-core does not keep or does not serve yet: where reflow2
says to call `add_contributor`, they say to record the person as a contributor first (a failed route's refusal names
`reasoning_report` and that of a step's second conclusion `add_inference`, both served since 2026-12-25); `add_decision`'s
landing hint names `ask_question` once it is served; a link type is offered with the served tools that draw it.
`review_relations` writes a link to another design's record unchecked (K5). What a write newly refutes is asked of
`checks` by its handler, not here. `add_decision` makes every check before any write; a refused call writes
nothing, as before.

**A step of a line of reasoning written whole** (`add_inference`, `typed_links::step`, 2026-12-25). One call writes the
step's record, a link from each premise and the one to what it concludes, or nothing. The rules a link must hold to are
the ones above, asked of the one place that guards every other route (`typed_links::reasoning`): that a premise closes no
circle, that a step concludes one record, that a failed route takes no part. This call asks them first, before it writes,
so that it can refuse in the words of the step and not of the link; the guard at the write stays under it, and it is what
refuses a circle that only the record named in `cases_exhaustive` closes. What else is refused is the step's own: a rule or
a `k` that cannot be, a mark on a premise that carries no such reading, an assumption discharged that nothing beneath the
step took up, and a name that names nothing. Every refusal is reflow2's, and which of two comes first is too.

The same id again revises the step: what the call says overwrites, a premise it names is added, one already there keeps
what its link says but for what the call says of it, and its made name follows its premises. An empty list or an empty
reference takes away what stood; a null does too, and a null name puts the made one back. A step written so and the same
one written with `create_node` and links are the same records (`crates/tools/tests/a_step_written_whole.rs`). One
difference, by the owner's rule that what is withdrawn counts nowhere: a step an accepted decision has withdrawn took up
nothing, so it gives another nothing to discharge. What the step then reads is asked of `checks` by the handler, and is
what `get_node` says of it.

`draw_edges` runs one of reflow2's 30 link helpers for each item, each checked against that helper's own
arguments, in reflow2's order. The unit puts a mark in the batch first; if any item fails, it goes back to the
mark and answers `applied: false` with every failure listed, as reflow2 does (reflow2 answers that as a reply, not
an error, and that is kept).

Built on 2026-12-09 with 25 of the 30 (`typed_links::draw`, `typed_links::link_tools`): the three served on their
own (`governed_by`, `authored_by`, `realizes`, whose bodies the tool and the item share) and 22 that draw one link
behind their own guard, as reflow2's do (a decomposition that is not of itself and closes no circle, and marks the
smaller requirement decomposed; an owner who is a contributor, named by id; a file or component in a release; a
missing end named by type). Each item runs its tool's own body, so its checks, words and reply are the tool's; a
later item reads an earlier one's write; each item has a mark of its own, so a failed one leaves nothing behind
while the rest are tried; `check_only` and any failure go back to the first mark. `tools` checks an item's
arguments first, against the arguments reflow2's program checked it against (the aliases in, `echo` out).

The other five, which do more of their own, were added the same day, so `draw_edges` runs all 30:

- `constrains` (`typed_links::link_tools`) draws the link as `add_constraint` draws each of its targets, through
  the one function both use (`constraint::draw_constrains`): the stored link keeps what the call leaves out, a
  basis or source counts only with a contribution, and a contribution must be a finite number.
- `move_component` and `contain_component` (`typed_links::spine`) put a component under one parent on the
  containment spine, detaching every other parent it had (a Project included) and naming each, with a note that
  the old containment is design history when one came off. The note on the levels ranks both ends on the design's
  own ladder (the first Project by id that stands and declares `decomposition_levels`, or reflow2's five rungs), and
  says it, never refusing.
- `contains` with a Component in the holder's place is `contain_component` (2026-12-27; interface 10, section 8), so
  either name leaves the part in one place. A Component holding what is not one is refused, and told what to send.
- `part_of_flow` (`typed_links::flow_step`) makes a capability a step of a flow, with a link to each part it puts
  together and each join it makes. Every id is checked first and each wrong one named, with what it is, in one
  refusal; the reply names each link to a part or join, drawn or already there, and `draw_edges` counts them among
  what it drew.
- `schedule_for` (`typed_links::schedule`) schedules a requirement, capability or question for an epoch or release,
  `expected` unless the call says `required`. Changing a claim's modality is refused unless the moment's latest
  snapshot holds its plan as it stands (`keep_prior::snapshots_of`); adding to a plan is free. The same check guards
  a delete (built 2026-12-11): un-scheduling an item, deleting a scheduled item, and deleting a moment others are
  scheduled for are each refused while the moment's plan is not on the record, in reflow2's words. The rule is
  registered before a schedule link is deleted and before a record of each type a schedule link joins is deleted,
  because a record's links go with it without their own rules (interface 4, section 3).

Differences, each decided:

- A helper flo2-core does not serve on its own has no published arguments, so the refusal of an item's arguments
  says they do not fit the arguments `draw_edges` takes for it, without the advice about a client's tool list;
  the three served keep reflow2's words (the owner's word of 2026-12-09).
- An item names its tool as an item to send again, where reflow2 says to call it (rule 7).
- reflow2's refusal of a name it does not run lists all 30 and points to `create_edges`; here it lists the 30 too.
  The pointer waited for `create_edges` to be served (rule 7), and came back with it on 2026-12-11.
- A move's note on the levels does not name `hierarchy_issues`: where reflow2 says that tool will report the
  mismatch, a tool flo2-core does not keep, it says what the mismatch is (`level_mismatch`,
  `missing_intermediate_level`, `unknown_level`) (rule 7; the owner's word of 2026-12-09 that a refusal or note
  says what is true). reflow2's "Set the levels with add_component" was left out until that tool was served, and
  is back since 2026-12-15 (build 5 step 16). The two retired helpers reflow2 still answers for
  (`verifies`, `gate_on`) were never flo2-core's, and are names it does not run.
- A claim that argues for a link (`argued_by`) is stored and must name a record, and is not read beside the link
  (decided 2026-12-03).

### A check and a finding (`add_verification`, `set_verification_status`, `record_finding`)

Built on 2026-12-10 (`verification`, `finding`), from reflow2 0.105.0's `assure.rs` and `temporal_tools.rs`, with
every check made before anything is written. `add_verification` makes or revises a check: a run's `findings` and
`last_run_at` need its `status` in the same call, and the refusal names the verdict and run date the check already
holds; each thing it `verifies` is resolved first, and each VERIFIES link is drawn once and named; no near-match
check runs. `set_verification_status` records a run, keeping `last_run_at` and `findings` when not given, with
`prose_currency`. `record_finding` makes or revises a dated finding about a record that must be there; its defaults
(`finding`, `measured`) are a create's, never a revise's; the subject's link is the twin of `subject_id`, drawn and
moved by `graph`; a cause needs its evidence, is never the finding itself, and must be there. Differences, each
decided:

- `computed` is recorded here and nothing more: the kept-record rule is in `checks`, which reads it (the owner's word of
  2026-12-10).
- A `search_round` finding is refused (K7). A round brought in with a design may still be revised, but not its
  `value`, which is the round's reading.
- A cause that is not there is refused saying nothing was written (K8).
- What a check did not show has a property of its own, `does_not_show`, an argument of both tools (2026-12-23, the owner's
  word; interface 10, section 11). Left out it is kept, whatever run is recorded, and the unit answers it so that the
  reply can say it still stands; sent empty it is taken off. It is not declared by the schema, whose files are reflow2's,
  so `graph` names it as undeclared and keeps it.
- A finding's `steps` are checked by the handler in `tools` (detailed design 10, S4) against the fourteen kept
  skills and the 76 kept tools, served yet or not (the owner's word of 2026-12-10). The refusal leaves out reflow2's
  pointer to `list_skills`, which is not kept (rule 7).

**A statistical test in one block** (`add_verification`'s `hypothesis_block`, since 2026-12-25; from reflow2 0.105.0's
`hypothesis.rs`, in its words and its order). The block is the record flo2-calc keeps of the test. Two files hold it:
`verification/hypothesis_test.rs` reads a record and the lock of its criteria, from values alone, and `checks` reads
both there too, so a block that is taken is one that reads; `verification/record_test.rs` writes it.

- The block is read after the check's name and before anything else. One that lacks what a reading needs refuses the
  whole call, naming where in the block, and nothing is written.
- It is recorded last, once the call's status, date, place and VERIFIES links are in place. The check keeps the block
  as JSON text, the names in order at every depth, and is marked `computed`.
- Each assumption is a Constraint, `con:<the check's own part of its id>-assumption-<n>`, a proposition taken as given,
  and the check DEPENDS_ON it, so that an objection can attack it.
- The Constraint the record names for its level (`alpha.source.design_node`) CONSTRAINS the check. A link that is there
  is kept with its share. One that is not is drawn, with the level the test was run at as its share when the Constraint
  has a `limit`. With no such Constraint nothing is drawn, and the reply says why (`alpha_note`). One an accepted
  decision has withdrawn is linked all the same, since the record names it and the withdrawal may be taken back; the
  reply then says no share is spent and names the decision (`alpha_note`), as every read counts nothing of it.
- The first record takes the lock of the criteria (`criteria_at_data`): the date the call gave, the test's own criteria,
  and the deciding fields of what the level comes from, of what the check verifies and of the decisions that govern it.
- A second record of the same check replaces the block, writes its assumptions over those of the same number, and lets go
  of the ones the first had more of: they stay in the design, and the check no longer rests on them. The first lock
  stands, so a criterion changed since is reported and is not hidden by recording the test again.
- The reply's `hypothesis_test_recorded` says what was written and, in `reads`, what the check reads then. The unit
  asks that of its caller, since no unit here evaluates a line of reasoning. It is asked last, after a null in the
  same call has taken a field off the check, so that it is what the next read says (the owner's word of 2026-12-25;
  reflow2 asks before).


### Whether the cause of a defect was looked for (`root_cause`)

The owner's word of 2026-12-28: recording a defect is refused until it is said whether its cause was looked for. Words that
ask for the steps are read and do not hold; an answer that must be given cannot be forgotten.

**The answer** is one argument of `record_finding`, `root_cause`, an object of one of two shapes:

| Shape | Says |
|---|---|
| `{"looked_for": false}` | nobody has looked for the cause yet; the finding is owed one |
| `{"looked_for": true, "candidates": [...]}` | the steps were walked; each candidate cause holds `candidate`, `would_refute` (the measurement that could have ruled it out), `came_back` (what it gave) and `standing`: `refuted`, `kept` or `not_told_apart` |

**What is refused**, each before anything is written, and each naming the `root-cause` skill:

1. a finding that becomes a defect, made as one or revised into one, with no answer given and none kept;
2. a walk of fewer than three candidates, or one with an empty text or an unknown `standing`;
3. `caused_by` beside an answer that says the cause was not looked for: the two contradict each other;
4. a change with `repair` `corrected_cause` that answers a defect whose cause was not looked for. What nobody looked for
   cannot be said to be corrected; `contained_symptom` is open to it, and so is walking the steps first.

A walk in which every candidate was refuted is taken: that the cause was not found is an answer.

**What is not refused.** A defect recorded before the argument existed is revised as before, and nothing is owed for it:
nobody was asked. A file brought in keeps what it says. A finding of any other `fact_type` may carry the answer and is never
asked for it; the program does not guess from its words that it states a cause.

**The side doors.** `create_node` and `create_nodes` can write a finding too. They ask the same function, over the
properties the record would hold, so there is one rule and no way round it but a file.

**Kept** as the property `root_cause` of the finding, a JSON text as `value` is. The schema, whose files are reflow2's, does
not declare it, and both programs keep an undeclared property ([interface 11](../interfaces/11-the-import-and-export-file.md),
section 3), so no design's format changes.

**Owed.** `loop_status` lists, in `causes_not_looked_for`, each finding that says so, until its steps are walked, and is not
clean while there is one. A finding that has ended, or whose subject an accepted decision withdrew, is not listed.

Rejected: *a free text that says the steps were done*, which can be written without them; *asking of every finding that
sounds like a cause*, which guesses from words; *a new tool*, against the owner's word that the tools stop at 76.

### The steps a change finishes

Added on 2026-12-28. `add_change_event` takes `finishes` (`change_event.rs`, `Finishes`; [interface
10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11). The unit reads every step named before it writes
anything, and refuses the whole call when one is scheduled for no open increment (`typed_links/schedule.rs`, `open_claims`),
is named twice, or has a `became` it cannot have. Then it draws CHANGED to each step the call's `affected` does not name,
and for an idea an EVOLVES_INTO to each record it became, scheduled for the idea's own open increments with the idea's own
claim. It stores nothing that says the step is done: whether it is, `checks` reads ([detailed design 7](07-checks.md), "When
a step of an increment reads done").

### Marking a file or a check as having answered

Added on 2026-12-17, with the first part of step 1 of the increment "a change leaves something owed". The
increment reads, for each item, whether it has answered since the words of what it stands on last changed. `graph`
keeps the two times ([detailed design 3](03-graph.md), "When a record's words last changed, and when it last
answered") and moves the words time itself. The answer time it moves only when a kind asks, because what counts
as an answer is a kind's to say. Three units ask, each in one small function of its own beside the write, so each
place reads as what it is:

| Where | The function | When it asks |
|---|---|---|
| the artifact unit, `checksums.rs` | `answered`, private to `kinds` | at the end of `accept_checksum`, the one acceptance function `set_artifact_checksums` and a change event's checksums go through; and from `register.rs`, when `add_artifact` or `link_artifact` gives a file its first checksum |
| the verification unit, `verification.rs` | `ran`, private | in `add` and in `set_status`, when the status the call recorded is `passing` or `failing` |
| the verification unit, `reconciled.rs` | inside `stamp_compared` | when the outcome of the real run is `passed` or `failed` |

Each asks after its own write and whether or not that write changed anything, since `graph` writes the time on
every ask: a checksum accepted again as it stands, and a run recorded with the values the check holds, each move
it. Before this step such a call committed nothing; it now commits the time alone, with an empty list of changes.
A call that only checks goes back to its mark, and a rejected call goes back to its start, so neither leaves a
mark. No reply holds the time and no property moves, so every reply is reflow2 0.105.0's as before.

Three choices, each made to err towards "owed", and each open to the owner's objection:

1. **A first checksum is an answer.** A file registered with a checksum was read when it was registered. Without
   this, every file would read as never having answered until its checksum was next accepted.
2. **A re-link is not.** `link_artifact` sent again with the checksum the file holds says nothing new, and sent
   with another it writes over the old one without saying what the change meant; reflow2 answers that with
   `replaced_checksum` and points to `set_artifact_checksums`, which is the acceptance and marks the file.
3. **A file found unchanged by a comparing pass is not.** `mark_confirmed` records that the file is as the design
   holds it. A file nobody touched has not answered a change of the requirement it realizes, and marking it would
   clear what is owed by running a comparison. A check is different: a recorded run of it is the answer. Should
   the owner want a confirmed file to count, it is one line in `drift.rs`.

An acknowledgement marks nothing. Step 2 of the increment (2026-12-17) records the two answers a person gives
in words, "looked at, no change needed" and "wording only", as acknowledgements, and the decision unit writes
each as it writes any other (`decision/acknowledge.rs`, unchanged): no fourth place asks `graph` to move an
answer time. `checks` looks the acknowledgement up when it reads ([detailed design 7](07-checks.md), "Two
answers given in words"). The answer time is one time on an item, and an answer in words is given behind one
source: marked on the item, it would clear the item behind every other source whose words had changed.

### The direct thread

Added on 2026-12-17, with the second part of step 1 of the increment "a change leaves something owed". When the
words of a requirement, an accepted decision or an interface change, the files and checks behind it have not
answered that change until each answers again. Which records are "behind it" is the direct thread, and it is
written once, here, as data: `DIRECT_THREAD` in `common/definitions.rs`, beside the table of chains by which a
record touches an increment. `checks` is handed the table and reads what stands unanswered behind a source by it
([detailed design 7](07-checks.md), "What stands unanswered behind a source"); it names no record type and no
link type of its own.

**Its shape.** Three entries, one for each kind of source (`ThreadSource`). An entry names the source's record
type; the property that says a record's standing, with the values a source must read and the values with which
it is none; and its rows (`ThreadRow`). A row is one way from an item to the source: what the item is
(`ThreadItem`: its record type, and the values of the standing with which it is no item), and the steps from the
item to the source, each step the link types that may be crossed at it. A row is written from the item to the
source because that is the way every link on the thread is stored: a file REALIZES a function, a function
SATISFIES a requirement, a record is GOVERNED_BY a decision, a part PROVIDES or CONSUMES an interface. So a row
reads as a row of the chains table reads, and from a source it is crossed back, by the links into each id. Only
a row's first record answers. The records between two steps are the path.

| Behind | The item | The steps, from the item to the source | In words |
|---|---|---|---|
| a requirement, unless it reads `dropped` | a check | VERIFIES | a check drawn straight to the requirement |
| | a file | DOCUMENTS | a file that documents the requirement itself |
| | a file | REALIZES, SATISFIES | a file that builds a function that delivers it |
| | a check | VERIFIES, SATISFIES | a check on such a function |
| | a check | VERIFIES, REALIZES, SATISFIES | a check on such a file |
| a decision, while it reads `accepted` | a file | DOCUMENTS | a file that documents the decision itself |
| | a file, a check | GOVERNED_BY | a file or a check the decision governs |
| | a check | VERIFIES, GOVERNED_BY | a check on what it governs |
| | a file | REALIZES, GOVERNED_BY | a file that builds what it governs |
| | a check | VERIFIES, REALIZES, GOVERNED_BY | a check on such a file |
| | a file | REALIZES, SATISFIES, GOVERNED_BY | a file that builds a function that delivers a requirement it governs |
| | a check | VERIFIES, SATISFIES, GOVERNED_BY | a check on such a function |
| | a check | VERIFIES, REALIZES, SATISFIES, GOVERNED_BY | a check on such a file |
| an interface | a file | DOCUMENTS | a file that documents the interface itself |
| | a file | SPECIFIES | a file that specifies the interface itself |
| | a file | REALIZES | a file that builds the interface |
| | a check | VERIFIES | a check drawn straight to the interface |
| | a check | VERIFIES, REALIZES | a check on such a file |
| | a file | REALIZES, then PROVIDES or CONSUMES | a file that builds a part at either end |
| | a check | VERIFIES, then PROVIDES or CONSUMES | a check on such a part |
| | a check | VERIFIES, REALIZES, then PROVIDES or CONSUMES | a check on such a file |

A file is an Artifact record and a check a Verification record; a check that reads `superseded` is no item, since
a broader check replaced it and it will not run again.

**The standing of a source.** A decision is a source only while it reads `accepted`: a proposal, a decision set
aside, a contested one, a superseded one and a rejected one bind nothing behind them. A requirement is a source at
every standing but `dropped`: proposed, accepted, deferred and met. A met requirement whose words change is the
case the increment is for, and a proposed one with files behind it is rare and errs towards saying so. An
interface holds no standing and is always a source.

**Read by link type, not by record type.** reflow2's schema lets a SATISFIES link and a GOVERNED_BY link leave and
enter any record type, and a CONSUMES link leave any. So a row names link types, and whatever record stands
between two steps is crossed: a part that satisfies a requirement is crossed as a function is. A record a row
ends at is an item only when a record of the row's item type holds that id, which is how a governed requirement
is told from a governed file with no read of its type.

**A file that describes a source stands behind it** (the owner's choice of 2026-12-17). A document or a
specification drawn straight to a source says in its own words what the source says, so when the source's words
change it reads unanswered until its checksum is accepted again. The row is the one direct hop: DOCUMENTS into
each kind of source, and SPECIFIES into an interface, the one kind of source reflow2's schema lets that link
enter. A test reads the schema for this, so a schema that came to let SPECIFIES enter a requirement would fail it
until the row is written.

**What a decision governs is followed as a requirement is.** Behind a governed requirement stand the rows of a
requirement that build and check, each with the step to the decision after it, and a test holds that every one is
there. A governed function is reached by the same rows one step shorter, and a governed file or check is itself
the item. The parts at the ends of a governed interface are not followed, and neither is a file that documents a
governed requirement: from the decision that is a second hop.

**Three writers draw GOVERNED_BY to a decision**: `governed_by`, a requirement handed over as derived from a
decision, and an acknowledgement, which draws it from each record a finding is about to the accepted decision
that acknowledges the finding. An acknowledging decision must never be a source, or the answer step 2 records in
words, which is such a decision and governs the item and the source it names, would itself leave its item
unanswered. `checks` tells one by its id, with the test it already has, before
it reads anything; the table does not say it, because an id's form is no record type, link type or value.

**Considered, and not rows, because they are not direct.** The thread holds what builds a source, what checks
it, and what describes it directly. Four other hops put a file beside something on the thread and are left out:

- a file that DOCUMENTS or SPECIFIES a record on the path, a function, a part or a governed record: it describes
  that record, and stands behind the source at one remove;
- IMPLEMENTS, the file a check is written in: the check is the item and answers by its run;
- PRODUCES, a file a check's run leaves, the one link here that is stored from the check to the file: it is an
  output of the check, not something that answers;
- ALLOCATED_TO, the functions given to a part: the thread goes from an interface to the parts at its ends and to
  what builds and checks those parts, and following every function of both parts would put most of a design
  behind each interface.

The table is data, so a hop that comes to count is one entry more.

**Its tests**, beside the table: every name in it is in the schema; each value named is one the type's property
allows; a source told apart by a value has that property indexed, since the whole-design reading finds it
through the index; every row can be drawn, its item's type leaving its first link, each link leading to the next
through some record type, and its last link entering the source's type; no row is written twice; the sources
are the three the increment names and only a file and a check answer; a file that describes a source is behind
it by the direct hop only, in each kind the schema allows; and what a decision governs is followed as a
requirement is.

### A question and its answer (`ask_question`, `answer_question`)

Built on 2026-12-11 (`question`), from reflow2 0.105.0's `detect.rs` and `ask.rs`, with every check made before
anything is written. `ask_question` puts a question of the asker's own to a named contributor, about at least one
record that must be there; each is drawn as ASKS_ABOUT with reflow2's note. Its id is the one given, trimmed, or one
derived from the wording as reflow2 derives it (`question:asked-`, the first eight words, a short hash). A question's
wording never changes: asked again under its id in other words, it is refused, and so is an id a gap's question holds.
Asked again in the same words, it is put again: whom it is put to and when may change, an answer already given is
kept, and its number in a batch is kept while the batch is the same, else it is the next in the batch named, read by
`batch` (section 6). `answer_question` takes the question by `question_id` or `gap_id`, trying the id a gap's question
takes first; the records the answer became are typed first, then the question must be there (the refusal names every
question that is), then the answerer must be a contributor and the `record` must be there. An answer replaces what the
question held of an earlier one, so one that names nobody clears the earlier answerer. `answers` is drawn from the
`record` and from each of `also_records`, keeping what the link holds. An answer given through an acting agent records
the agent as `answered_via`, unless the agent answered in its own name, and draws the agent as acting for the answerer
(`typed_links::acting::draw_acts_for`, shared with the acting-agent rule). What the replies say of other tools is held
to rule 7 (section 10).

### Starting a design (`genesis`, `set_closure_criterion`)

Built on 2026-12-11 (`project_start`), from reflow2 0.105.0's `genesis.rs` and `closure.rs`, with every check made
before anything is written. `genesis` puts the Project, then the genesis epoch (`epoch:genesis`, a baseline at sequence
0, through the epoch unit's own constructor) when the design holds none, and leaves one already there as it is. It is
guarded: a design that already holds a Project is left as it is, and the reply says so with the mode of the first
Project in id order; it asks the store how many Projects there are, which reads no record, and then the first. Asked
to `rescan`, it puts the Project anew: under the same id, what the Project held and was not given again is not kept,
its mode included, as reflow2 put it. `set_closure_criterion` records on a Project which legs of closure count, in the
owner's order, and the share of each that must close; it refuses a Project that is not there, an empty list of legs, a
leg that is not one of the five or is named twice, and a share outside 0 to 100, each in reflow2's words, and keeps
everything else the Project holds. The checklist `genesis` hands back names other tools, so the handler in `tools`
writes it, held to rule 7 (section 10).

### The writer's credit, asked by `callpath`

Once per batch, before the commit: for each record the batch named (interface 3, decided 2026-12-05, choice
G8), except snapshots and contributors, an author link to the person the write is for, as reflow2 draws it. A
batch that only drew links credits nothing, as in reflow2. A failure fails the batch (interface 13, rule 4).

### The writer's check, asked by `callpath`

Added on 2026-12-05, with [detailed design 12](12-callpath.md) (interface 13, section 2). Before a write's batch
is opened, through a read view: the contributor by the id the write is for; if there is none, an actor by that
id, for reflow2's words that the id is of the wrong kind; if a name was given in place of an id, the
contributors by `name`, an indexed property, as the reads below list, for reflow2's hint; and the acting agent,
if one is named, a contributor of the kind "automated agent", by its id. reflow2's `require_writes_for` and
`require_acting_agent`, with their words. Nothing is scanned.

### A question from `checks`

Read only, through the view it is handed. The questions are listed when each check is brought over
(interface 13, section 7).

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| K1 | The shape in which a unit is asked | one shape for every unit (a tool's name and its arguments as JSON); a typed function for each tool, with an arguments type of its own | **A typed function for each tool, with its own arguments type, and one `register` and one `definitions` for all units.** The handler in `tools` reads the JSON into the arguments type, as the tool's published input schema says | The 33 tools share almost nothing in their arguments. A typed function lets the compiler hold each handler to what the unit takes, and keeps JSON in `tools`, which owns the published schemas (interface 7). It settles the open point of interface 13, section 7 |
| K2 | The order of the near-match check, and which records it searches | write the new record, search, and go back to a mark if refused (interface 4, section 8, as written); score before writing, with the new record given to `search` as a batch record; search records of the new record's type only, or of every type | **Score before writing, over records of every type, 12 asked**, as reflow2 asks its index | reflow2 wrote the record first only because its index had to hold it to score it; `search` now scores a batch's records without that (choice T5). reflow2 searches every type and only then sets aside the other types: a record of another type that scores high still takes one of the 12 places, so searching one type would change which records are named, and the acceptance check asks for the same ones |
| K3 | How keeping a revised record's earlier content finds what is already kept | scan every snapshot (reflow2: twice per revise); a derived result in `views` (the "snapshot map" of interface 14); read the record's snapshots by the snapshot's `target_id`, an indexed property | **Read them by `target_id`**, one indexed read per revise | reflow2 reads every snapshot and keeps those whose `target_id` is the record's, so an indexed read of `target_id` returns the same snapshots, with no scan and nothing kept in memory. The snapshot map is then not needed (section 9) |
| K4 | Reads of every record of one type, which interface 13 rule 8 forbids | a derived result for each; allow a short named list, each read counted against a limit | **Allow a short named list**: `release_includes_all` (every artifact, component and release, and the statuses of every capability, decision, requirement and verification), the epoch-sequence hint on a refused `add_epoch`, the questions named when `answer_question` is refused for one nobody recorded (added with build 5, step 11, when the check of this list found the read), every requirement when `upstream_status` is asked, for the ones another design sent here (added with build 8, step 2), and the project record (`genesis`, the owner's-word check, a pin's link). Every other whole-type read reflow2 makes here becomes a key, link or indexed read (section 6) | `release_includes_all` is about the whole design by its nature and is asked once per release; keeping it current as a derived result would cost memory in every open design for a rare call. The epoch hint and the questions named run only on a refusal, and a design holds one project record |
| K5 | A link to a record in another design (`add_decision` and `review_relations`, with `other_design`) | read the far design to check the record exists (reflow2 when it runs on one machine); write the reference record unchecked (reflow2 as it runs on flo2.io, which skips the check when served from its registry) | **Write the reference unchecked, as reflow2 does on flo2.io** | `kinds` may not reach another design, and `hub`, which can, uses `kinds` and not the other way. flo2.io's users already get the unchecked behaviour, so nothing they rely on changes |
| K6 | A registered file's checksum (`link_artifact`, `set_artifact_checksums`, `add_change_event` with checksums) | measure the file on disk, for the stdio way of running, as reflow2 does on one machine (and compares a given checksum with it); take the checksum from the caller only | **Take it from the caller only, to start**, on both ways of running, recorded as asserted. With none given, reflow2's own answers for a file it could not measure are kept: `link_artifact` registers the file with no baseline and says why; `set_artifact_checksums` refuses ("was not measured … pass `checksum` to assert one") | A hosted call never opens a file by a path (interface 12), and `kinds` may not reach the disk. The owner decided on 2026-12-03 that reflow2's other local-file code goes the same way, to start. A coding agent on its own machine can measure the file itself. Measuring can be added in `tools` later for the stdio way |
| K7 | A `search_round` finding, whose number reflow2 works out from the proof-search map | refuse it, saying the proof-search map is not carried; record it with no number | **Refuse it**, in words that say the proof-search map is not carried, to start | The map is not carried (decided 2026-12-03). A round recorded with no number would be wrong if the map is added later, and nothing in flo2-core reads it |
| K8 | reflow2 words or behaviour that say something false | keep every word as it is; correct the two found | **Correct the two**: `record_finding`'s "cause not found" says "the finding WAS written" when the call is discarded and nothing was; `set_artifact_checksums` promises that every item is tried so that every failure is named at once, and stops at the first bad item | A refusal that says something was written when nothing was misleads the caller about the design's state. Both are listed as differences from reflow2, and the tests that hold reflow2's words are changed for them only |

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| Refused by a kind's rule | any constructor, status move or link tool, or a registered rule | the kind's refusal, in reflow2's words, unchanged (interface 13, rule 2); nothing is written |
| A record named does not exist | a status move, a link, an answer, a claim | reflow2's words for it |
| The near-match check could not run | `search` failed, or the new record does not score on its own text | none to the caller as a refusal: `search_first` says the check was unavailable and claims nothing, as in reflow2 |
| Storage failed, or stopped | any read or write | the failure, unchanged |
| The credit failed | `callpath` asks for the writer's credit | the failure; the batch fails with it |
| Registered too late | a rule offered after the design was put together | which rule; a fault in the build |

## 6. Threads, memory and disk

- **Threads:** none of its own. Everything runs on the caller's thread, inside the caller's batch or view.
- **Memory:** the registered rules and the definitions, the same for every design. A unit keeps nothing between
  calls. One thing is held for the length of one delete and no longer: while a close takes an item off an
  increment, the typed links unit holds that increment's id, on the caller's thread, for its own rule to read
  (section 3, "Closing an increment that will not be finished"; added 2026-12-16).
- **Disk:** none. `kinds` opens no file (K6).
- **Reads:** each constructor of a checked type makes one near-match search. The whole-type reads reflow2 makes in
  these tools are replaced as follows:

| reflow2 reads | Here |
|---|---|
| every record of every type, to find an id's type (`node_type_index`) | the key `graph` keeps for it (decided 2026-12-02) |
| every decision and its withdrawing links (`discontinued_ids`) | the withdrawn set from `views` (decided 2026-12-05, choice V6) |
| every snapshot, twice per revise | the snapshots by `target_id` (K3) |
| every question, for a question's place in its batch | the questions by `batch`, an indexed property |
| every contributor, for a hint when a name is given in place of an id | the contributors by `name`, an indexed property |
| every artifact, component, release and status-bearing record, in `release_includes_all` | kept, counted (K4) |
| every epoch, when `add_epoch` is refused for want of a sequence | kept, counted (K4) |
| every question, when `answer_question` is refused for one nobody recorded, to name the ones that are | kept, counted (K4; added with build 5, step 11, when the check of this list found it) |
| every requirement, when `upstream_status` is asked, for the ones another design sent here (`received_intents`) | kept, counted (K4; added 2026-12-22): what marks one is no property the schema declares, so no index holds it |
| every project record | kept (K4); a design holds one |
| every resource, to find the pin of the design a link into another design names (`declared_dependencies`, in `ensure_design_reference`: `add_decision` and `review_relations` with `other_design`, `send_to_design`, `receive_from_design`), whose address or export hash is stamped on the reference as `design_fingerprint_at_link` | the pins, by `resource_type` `design-dependency`, an indexed property (K4; added 2026-12-08, when this read was found missing from this list) |

- **Planning an increment with its steps (added 2026-12-16):** no whole-type read. The call reads the links
  scheduled for its increment, each scheduled item's record and DEPENDS_ON links out, and each step and need it
  is given (section 3). It is held, with steps, by `crates/host/tests/reads_do_not_grow.rs`.

- **Set by measurement (build 5, step 11):** the K4 list is held file by file, with how many whole-type reads
  each file makes, by `crates/host/tests/whole_type_reads.rs`: a new one fails there until it is judged and named
  here. What each call of the list reads is printed by `crates/host/tests/reads_do_not_grow.rs` at 1,000 and at
  10,000 records: `release_includes_all` 2,016 and 20,016 stored items, the refused `add_epoch` 9 and 9, the refused
  `answer_question` 3 and 3. The time of `release_includes_all` on flo2.io's largest design is with the timings of
  docs/checks.md, section 5.

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| The handlers' bodies in `reflow2-mcp/src/tools/` for the 33 tools | the kind's work moves into its unit; reading the JSON, the cue blocks and the reply's envelope stay in `tools` (K1) |
| `service.rs` `RequiredFields`, `nulls.rs`, the optional-field setters | `common/fields.rs` |
| `settles.rs`, the approver helpers, `intent.rs` | `common/owners_word.rs`, and the registered rules of interface 4, section 7 |
| `capture.rs` near-match helpers, `supersede.rs` | `common/near_match.rs`, scored before the write (K2) |
| `temporal.rs` keeping earlier content, `capture.rs` `revision_of` | `common/keep_prior.rs`, reading by `target_id` (K3) |
| `prose_currency.rs`, `drawn_edges.rs` | `common/prose.rs`, `common/drawn.rs` |
| `attribution.rs` (the writer's credit, drawn when the call lets go of the design) | `common/credit.rs`, asked by `callpath` before the commit (interface 4, section 8) |
| `relate.rs`, `bulk_edges.rs` and the 30 link helpers, with `hierarchy.rs`'s move, `flow.rs`'s step and `temporal.rs`'s schedule and its guard | the typed links unit |
| `artifact.rs`, `budget.rs`, `balance.rs`, `operate.rs`, `claims.rs`, `genesis.rs`, `alternatives.rs`, `verify.rs`, the `temporal.rs` change-event and epoch parts | their units |
| `close_increment.rs` (added 2026-12-14, built 2026-12-16) | the epoch and release unit (`epoch/close.rs`); its `unfinished_items`, which reads delivery, is in `planning` (`arrival.rs`; in `checks` until 2026-12-30) and is asked by the handler |
| nothing: reflow2's `plan_epoch` takes no steps (added 2026-12-16) | `epoch/plan.rs` is flo2-core's own. It writes through two bodies that are reflow2's, `schedule_for`'s and `depends_on`'s, as the typed links unit carries them |
| `measure.rs` (a file's checksum from disk) | not carried, to start (K6) |
| the far design's export, read for a link to another design | not carried (K5) |
| the refutation watch and `now_refuted` | `callpath` has `tools` ask `checks` for it of every write since 2026-12-25; from 2026-12-24 the handlers of eight writes did ([detailed design 7](07-checks.md), "How a line of reasoning reads") |
| `hypothesis.rs`: the record of a statistical test, its lock, and writing both | the check unit (`verification/hypothesis_test.rs`, `verification/record_test.rs`), since 2026-12-25; what a test reads is in `checks` |
| the search-round number | not carried (decided 2026-12-03; K7) |
| the usage file read for the cue blocks | not here: the hints table is `callpath`'s (decided 2026-12-03) |
| `mint_seat`'s seat (machine, process and a short hash) and its liveness | kept in the claims unit; the machine name and process are handed in by the handler, and liveness is read from what the caller's facts say this way of running allows, as reflow2 reads a seat minted on a shared server. Built on 2026-12-18 (build 6 of 8, step 5) as `claims.rs`: `mint_seat` is handed the machine's name and the process's number, what to make the eight hexadecimal characters from (reflow2 hashes the time and a place in memory; here the handler hands when the call arrived and a count of the process's mints, so no clock is read below `callpath`), and whether the serving process serves other sessions too ([interface 9](../interfaces/09-a-session.md), section 2); it answers the seat and whether a claim carrying it can be followed |
| `claims.rs` (`Claim`, `claim_region`, `release_claim`) and `identity.rs` (`Liveness`, `seat_liveness`): a claim and whether the session that made it still runs | kept in the claims unit, built on 2026-12-21 (build 7 of 8, step 6). `claim_region` refuses a Contributor that is not there, in reflow2's words but for the pointer to `add_contributor`, not kept (the words say to record the Contributor), and a seed no record holds, as "Node not found: any"; it writes a CLAIMS link from the Contributor to the seed with the depth, the seat and, when given, the time and a note, which replaces the link's properties when the seed is claimed again, and answers reflow2's `Claim`. `release_claim` deletes the link and answers whether one was there. `seat_liveness` is reflow2's, handed what it asked of the system and of its register: the machine's name, the process's number, whether the process serves other sessions too, the session's own seat, the register of the seats the call path made for its connections, and how to ask whether another process of this machine runs, which the handler asks as reflow2 does (`crates/tools/tests/reflow2_claims.rs`) |

## 8. Tests

**With nothing real below it (2026-12-23).** The units' own tests, beside the code, run on the stand-ins the three modules
below ship: the stand-in design of `graph` and its batch, checked by the program's schema; the stand-in results of `views`; and
the stand-in for the one ask of `search`. `src/testing.rs` makes them. `tests/common/mod.rs` asks the functions the units'
own tests did not, twelve groups of checks written once over the traits: `tests/alone.rs` runs them on the stand-ins, with
what only a stand-in can be told (an index that fails, one that names a record no longer there, a read that fails), and
`tests/the_real_design.rs` runs them on an open design in memory with its results and its index as well, and holds the two
to the same records, times and links after each. So every function `kinds` offers is asked with nothing real below it, which
`crates/host/tests/tested_alone.rs` reads from these files.

The planned checks of interfaces 4 and 13 run in `tools` and `host` too, against `kinds` on the real `graph`, `views` and
`search`. Its own tests:

- reflow2 0.105.0's server tests that call only the 33 tools, restated against the units, with reflow2's
  refusal words (except the two of K8);
- the near-match check on a replay of real captures from flo2.io's exported designs names the same records as
  reflow2 did, scored before the write (K2);
- a revise keeps the same snapshots as reflow2, found by `target_id` (K3);
- a refused call leaves the commit number as it was; `draw_edges` with one bad item writes nothing and names
  every failure;
- each unit's read count, held to the limits of section 6;
- `plan_epoch` with steps (added 2026-12-16): every problem named in one refusal with nothing written, a step
  and a need already there left as they are, and the longest chain the same on every call (section 3);
- `schedule_accepted` (2026-12-17, four tests): a record that reads `accepted` scheduled for an open increment
  leaves the batch as `schedule_for` leaves it; a claim already there is left as it is, `required` included, and a
  record scheduled for another increment keeps that claim and gains one; each refusal, with nothing written, for a
  record at another status, an id no record holds, an epoch at each status that is not `planned`, a release and a
  record of another type; and the open increments a refusal names, none, a few and the first ten of twelve (section
  3);
- marking an answer (2026-12-17, four tests, one beside each place that asks): an accepted checksum marks the
  file and the same one accepted again moves the time, while a check of the call and a rejected call mark
  nothing; a file's first checksum marks it, at `add_artifact` and at `link_artifact`, and a re-link leaves the
  time; a run recorded as `passing` or `failing` marks the check, the same values again move the time with an
  empty list of changes, and `planned`, `blocked` and a revise with no status mark nothing; a check a real run
  passed or failed is marked on every pass, and one it skipped or was blocked on is not (section 3);
- the direct thread (2026-12-17, three tests beside the table): everything it names is in the schema and every
  row can be drawn; a file that describes a source is behind it by the direct hop only; and each row that builds
  or checks behind a requirement is a row behind a decision with the step to the decision after it (section 3,
  "The direct thread");
- the sources of `kinds` name no file, session, connection or gateway (read from the crate).

## 9. Changes this asks of interface documents

All six were made on the owner's word of 2026-12-05.

1. **Interface 13, section 7: whether every unit is asked in one shape.** Settled by K1. Made: listed as decided
   (section 6), and the open point removed from section 7.
2. **Interface 13, section 2: the definitions for `views` and `search`.** `kinds` writes them (decided 2026-12-05,
   choices V1 and T6), and interface 13 has no row for it. Made: an ask by `tools`, "the definitions", given
   nothing, answered with the definitions as data.
3. **Interface 13, rule 8: a unit does not scan.** Made: "except the reads listed in detailed design 6, each
   of one type and counted" (K4). Interface 4, rule 7, for registered rules, is not changed.
4. **Interface 15, section 2: the near-match ask.** It is given "the record type" today. Made: it searches
   records of every type, as many as the asker says (K2); the type is the asker's to filter by.
5. **Interface 4, section 8: the near-match check's order.** It says "the same order, with a mark in the batch in
   place of the delete". Made: "scored before the write, so a refused record is never written" (K2); the same
   row's partner on the discontinued mark and earlier content now says how each is read (K3).
6. **Interface 14, section 6, and interface 4, section 9: the snapshot map.** Both say a derived result for "which
   snapshot holds which earlier content" is added when its rule is brought over. Made: not needed, because
   the snapshots are read by `target_id` (K3). The agreed views design carries a dated note saying so.

None changes what an interface already promised to a caller.

**Step 7 of the increment "increments have teeth", 2026-12-17.** Interface 13 names the ask of "Accepting into an
increment", `kinds::typed_links::schedule::schedule_accepted`, in its sections 9 and 10, and says in its section 5
that the four accepting tools' handlers ask the schedule unit after the accepting unit. Interface 14 names
`views::Withdrawn::is_withdrawn_in`. Each is an ask more.

**What `checks` asks (2026-12-26).** `checks` reads a design itself and hands `kinds` what it read, so that each
module can be tested alone. For that, seven readings of `kinds` were each split in two: the reading, which `kinds`'
own tools still use, and the rule, a small function that is handed records, links or words and reads nothing. The
reading asks the rule, so the rule is written once. The rules are `ComponentBuild::of`,
`keep_prior::{keeps_earlier_content, oldest_first}`, `Pin::read`, `typed_links::{may_stand_for_another,
stands_for}`, `schedule::modality_of_claim` and `spine::ladder_of`; the seventh, `epoch::plan::order_of_needs`, is
handed the links it orders by, since `checks` alone asks it. How `checks` reads is in [detailed design
7](07-checks.md), section 3, "What is read for a rule of another module". Interface 13 names each.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **K1:** a typed function for each tool, with one `register` and one `definitions` for all units.
2. **K2:** the near-match check scored before the write, over records of every type, as reflow2 searches.
3. **K3:** a revised record's earlier snapshots read by `target_id`, with no snapshot map.
4. **K4:** a short named list of whole-type reads, counted; every other becomes a key, link or indexed read.
5. **K5:** a link to another design's record written unchecked, as reflow2 does on flo2.io.
6. **K6:** a file's checksum taken from the caller only, to start.
7. **K7:** a `search_round` finding refused, the proof-search map not being carried.
8. **K8:** the two false statements in reflow2's replies corrected.
9. **Section 9:** the six changes to interfaces 13, 15, 4 and 14, made.

On 2026-12-07 the owner took one more recommendation: the near-match check scores only the fields reflow2's
constructor had written before its check (section 3, step 2), for a requirement its name and statement.
The same day he ruled that the near-match refusal keeps reflow2's words, which name three ways on, while only
`distinct_from` is carried: a revise and `replaces` answer, until build 4 of 8 keeps a record's earlier content,
with a refusal saying so in plain words.

On 2026-12-08 the owner took three recommendations for the delivery-record tools, each a difference from reflow2
0.105.0 where reflow2 loses or misstates recorded data: `link_artifact`, re-linking a file with a different
checksum, writes it and its reply names the checksum it replaced and points to `set_artifact_checksums`; a re-link
keeps the completeness and conformance stored on the link unless the call gives new ones, the defaults applying
only to a first link; and a change's `CHANGED` link keeps its properties, `snapshot_before_change` and an
acceptance each setting only what they mean to, an acceptance leaving `added` as it is.

On 2026-12-23, after flo2-core was accepted, the owner settled two more. **An import keeps what it replaces.** The
keeping is the one a revise uses, with two things of its own: it is asked once the whole document is in the batch, and
the links kept are the ones the record had before the import, read from the view the batch writes over. One value lives
for one import, so a record many others link to has its type read once: on a made-up design of 10,018 records and
87,575 links, every record replaced, reading the types was most of what the keeping cost. **`snapshot_before_change`
takes the change's reason**, `rationale`, and writes nothing for one that is not given
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11).

The same day he settled that **a part is never read as the whole** (detailed design 7, "What a link covers"). Here it is
three things: `add_capability` takes `coverage` and puts it on the link `satisfies` draws, keeping what a link already
there holds; both tools of the verification unit take `does_not_show`; and `close_increment` is handed, with what is
unfinished, which of it only waits on an answer, and says so when it refuses for an item with none.

On 2026-12-09 he took three more: a snapshot past the 64 one record may have in one epoch is refused, as built
(since 2026-12-28 the epoch writes keep versions in by themselves has no limit, for it bounds no round of work);
`add_epoch` moving an existing epoch's status gets `set_epoch_status`'s checks (`arrived` refused on a dropped or
superseded epoch, a reopen clearing why it closed); and `plan_epoch` refuses a status it would not leave on the
epoch, where reflow2 ignored it. Later that day he ruled that a reply leaves out a tool flo2-core does not keep, as
interface 10's rule 7 leaves out one not served yet: the note on an undated change no longer names `changelog_view`,
and neither do `release_includes_all`'s notes on the status snapshot (which is still kept); where reflow2 says to
move an epoch's status with `set_epoch_status`, the words name `add_epoch`, which moves it here. `link_artifact`'s
loop hint, which names two kept tools not served yet, is left out until both are. (Both are served since build 5
step 10, 2026-12-15, and the hint is given.)

The same day he had the rest swept in one change, with a check that reads for every name among reflow2's 200 tools
(interface 10, section 10). In the kinds' words: a status that would close an increment without it arriving is still
refused, and the three refusals say plainly that flo2-core does not close an increment without its arrival yet,
where reflow2 names `close_increment`. The refusals of a person or an agent a write cannot be credited to name only
the request's `_meta` keys, not reflow2's `writes_for` tool. A `source` on a record in a line of reasoning says to
draw DOCUMENTS with `create_edge`, without `documents` (that `reasoning_report` lists it as uncited until then is
said again since 2026-12-25); a replaced requirement's satisfiers are drawn the same way, without `satisfies`; and
the capability hint says to wire SATISFIES. The hints of the requirement, capability and constraint units name
`detect_gaps` and `loop_status`, so, like `link_artifact`'s, they are given only once every tool they name is
served. Three places wait for a kept tool to be served before reflow2's words naming it come back: the note on an
accepted decision whose name still reads open (`what_next`, `replace_text`), the words when a null would unset a
check's status (`set_verification_status`), and the import's notes (`create_nodes`, `delete_edge`); the check fails
once one is served, until its words are back. The words on a check's status came back on 2026-12-10, when
`set_verification_status` was served, the import's offer to write the edits with `create_nodes` on 2026-12-11, when
it was, the import's pointer to `delete_edge` for a link from a record to itself later that day, when it was, and
the note's offer to rename the decision with `replace_text` the same day, when it was; the note waits now for
`what_next` alone. Whether a call can give the owner's word, which `add_decision`'s hint reads, moved into
`common/owners_word.rs` that day, where `replace_text`'s hint reads it too. The three refusals of a closing status
are reflow2's words again, naming `close_increment`, since 2026-12-16, when it was served.

The question tools, built on 2026-12-11, follow the same rule. `ask_question`'s refusal of a question in other words
says to withdraw the old one without naming `withdraw_question`, which is not kept. Where reflow2 says to draw
`answers`, a link tool flo2-core runs only as a `draw_edges` item, `answer_question`'s words add "with draw_edges".
`ask_question`'s `loop`, and the refusal of an answer that names no question, name `open_questions` and `loop_status`
each only once it is served; until then the `loop` says that `answer_question` closes the question, and the refusal
says only what to pass.

The project-start tools, built on 2026-12-11, follow the same rule in `genesis`'s checklist. Its first step says to
draw `satisfies` and `contains` with `draw_edges`, and its third says the same of `complies_with`, each a link tool
flo2-core runs only as a `draw_edges` item. Where reflow2 names `add_environment_rule`, which flo2-core does not keep,
the third step names `create_node` with type `EnvironmentRule`, as the kept skill texts do, once `create_node` is
served, and the record type alone until then. The fourth step leaves out its pointer to the establish-taxonomy skill,
which flo2-core does not keep, and keeps the advice, as the skill texts do. The last step, and the words to a design
already started, name `detect_gaps` and `gap_to_prompt` each only once it is served; until `detect_gaps` is, the last
step is left out and a design already started is told only to skip scaffolding.

On 2026-12-15, with build 5 step 10, the artifact unit gained the two writes a comparison of the registered files
asks for (interface 13, section 2; `artifact/drift.rs`): `record_drift_event`, which writes a drift event once and
draws its `DEPENDS_ON` link to the file, leaving an event already there as it is, resolved or not; and
`mark_confirmed`, which sets a file's `last_confirmed_at` to the caller's time and changes nothing else, where
reflow2 wrote the whole record again. The comparison is `reconcile`'s ([detailed design 14](14-reconcile.md)); the
handler of `reconcile_artifacts` asks these two for each item. The unit's two checksum functions (the one form of a
checksum; whether two agree) and reflow2's words for a server that holds no folder are public for that handler.

Also on 2026-12-15, with build 5 step 13, the verification unit gained the two writes a comparison of a test run
asks for (interface 13, section 2; `verification/reconciled.rs`): `stamp_compared`, which writes on a check the
outcome a real run reported, the caller's time when one was given, and a failed run's time apart, where a later
pass does not clear it, and never the check's status; and `mark_drift_resolved`, which sets a drift event's
`resolved` and nothing else. Neither writes what is already so. The artifact unit's `record_drift_event` draws
its link to a check as it does to a file. The comparison is `reconcile`'s; the handler of
`reconcile_verification` asks these for each item.
