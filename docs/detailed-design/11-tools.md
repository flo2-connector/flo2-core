# Detailed design 11: `tools`

**Status: agreed by the owner on 2026-12-05** ("yes, I agree with the seven choices and the six changes", to every
recommendation of section 4 and the changes of section 9). It is the eleventh of the thirteen detailed
designs ([the order](README.md)). It says how `tools` keeps [interface 7 (a tool)](../interfaces/07-a-tool.md),
and its part of [interface 10 (the tools as a client sees them)](../interfaces/10-the-tools-as-a-client-sees-them.md),
on top of the ten modules whose detailed designs were agreed ([1](01-store.md) to [10](10-skills.md)).

**Built:** `tools` holds code, since build 1 of 8.

The lessons and the list of the tools built, 70 of the 74, came with build 6; the two claim tools, which made 72,
with build 7, step 6; `external_dependency` and `upstream_status`, which make the 74, with build 8, step 2; and the
hub's form of the list, given to a client on a hub's address, with its step 3 (2026-12-22). `reasoning_report`, the
75th, came on 2026-12-25.

It is built on those documents; on the `tools` entry of the [module list](../modules.md); and on reflow2 0.105.0's
source, read for this document: in `reflow2-mcp/src`, `service.rs` (`call_tool`, the request types, the reply's
envelope, the owner check), `arguments.rs`, `settles.rs`, `lessons.rs`, `cues.rs`, `receipt.rs`, `profile.rs`,
`describe_tool.rs`, `find_relations.rs`, `field_terms.rs`, `content_policy.rs`, `enum_schema.rs`, `bulk_edges.rs`,
`reply_budget.rs`, `service/view.rs` (the hub's listing), `service/unit.rs` (the write unit of a call),
`registry_http.rs` (opening a design on flo2.io) and the handlers of the 66 in `tools/*.rs`; and reflow2-core's
`graph.rs` (what an open does).

## 1. What `tools` is for

One handler per tool, and what every handler shares: the tool list, the check of a call's arguments, the shape of
a reply, the hints a reply offers, a design's lessons, and the one function that puts a design together. Apart
from `find_tools`, a handler does no work of its own: it reads its arguments, asks the module that does the work,
and shapes what comes back.

It provides interface 7 to `callpath`, and with `callpath` and `host` it provides interface 10. It uses every
module except `host` and `callpath`: `schema`, `graph`, `views`, `search`, `kinds`, `checks`, `planning` (since
2026-12-30), `reconcile`, `exchange`, `hub` and `skills`. It touches `store` only to pass an opened store on to `graph` (detailed design 1).

## 2. Its parts

One crate, `tools`. The handlers are grouped by family, and each family is the module that does its work, so each
handler file uses one module below it.

| File | Holds | Drawn from |
|---|---|---|
| `list.json` | reflow2 0.105.0's served list for the 76 (66 captured at first, eight more the same way on 2026-12-14, and `reasoning_report` and `add_inference` on 2026-12-25): each tool's name, title, description, marks, its arguments in the form they are checked (aliases kept), and its settling declaration (choice L1) | reflow2's `tools/list` reply |
| `list.rs` | one entry per tool, built from `list.json` when the program is built: reads or writes, what it needs of the design, the general arguments it takes, whether it runs on any member of a hub, whether it opens a path, and its handler; the two served forms (choice L2). It also holds the three tables that are laid over the captured list as it is read: the arguments not taken, reflow2's words said otherwise, and, since 2026-12-16, the arguments flo2-core adds (section 3) | the `#[tool]` attributes; `profile.rs` (not carried) |
| `arguments.rs` | the check of a call's arguments: reflow2's walker over the fifteen keywords its schemas use, every fault listed in reflow2's words, the nearest legal name, the aliases; then decoding into the tool's arguments type | `arguments.rs` |
| `args.rs` | the arguments types of the 33 tools whose work is not `kinds`'. The 33 of `kinds` take `kinds`' own types (choice K1), which derive serde's `Deserialize`, a derive that names no format, so JSON stays in `tools` | the request types in `service.rs` |
| `answer.rs` | what a handler returns (section 3); the envelope reflow2 puts data in (a list as a count and its items, one value under one name); the one sentence of text; the reply-size helpers that handlers and `callpath`'s stage 10 share | `service.rs` `ok_json`, `envelope`, `json_result`; `reply_budget.rs` |
| `hints.rs` | each hint as one entry: its cue id, the call it names, the bound a read is given, its sentence; reflow2's measured ranks (choice L3) | `cues.rs` |
| `on_graph.rs` | the 10 handlers whose work is `graph`'s | `tools/query.rs`, `capture.rs`, `skills_tools.rs` |
| `on_kinds/` | the 36 handlers whose work is `kinds`' (33 until 2026-12-14, 38 until 2026-12-30, when two went to `on_planning/`), one file per unit of `kinds` (13, and two more with a part and an interface) | `tools/capture.rs`, `built.rs`, `assure.rs`, `ask.rs`, `temporal_tools.rs`, `operate_tools.rs`, `claims_tools.rs`, `exchange.rs` |
| `on_checks.rs` | the 13 handlers of `checks` (14 until 2026-12-30, when `arrival_delta` went to `on_planning/`; since 2026-12-14: `reconcile_artifacts` left, `choices_in_doubt` and `repair_report` joined; `reasoning_report` since 2026-12-25, in `on_checks/reasoning_report.rs`, with its page and what a page says once in two files beside it) | `tools/coherence.rs`, `ask.rs`, `assure.rs`, `built.rs` |
| `on_reconcile.rs` | the 3 handlers of `reconcile` (added 2026-12-14, [detailed design 14](14-reconcile.md)): each makes "what the kinds say", asks for the comparison, and has `kinds` write what is to be recorded; since 2026-12-18 the two that write mark each run they answer, for the loop's reading (`carriers.rs`) | `tools/built.rs`, `assure.rs` |
| `on_reconcile/source.rs` | `reconcile_artifacts`' argument `source` (added 2026-12-28): what it refuses, the version `kinds` keeps, `reconcile`'s answer for the files that changed, and the sentence that says what to do | none: reflow2 0.105.0 has none of it |
| `on_hub.rs` | the 4 handlers of `hub` | `tools/built.rs`, `capture.rs` |
| `on_exchange.rs` | `import_graph` and `export_graph`, with the file side of both on a person's own machine (choice X3). The only file in `tools` that touches a file | `tools/exchange.rs` |
| `on_the_rest.rs` | `search_design`, `describe_schema`, and in `on_the_rest/skill_texts.rs` (since build 6, step 3) `get_skill` and `get_instructions` | `tools/query.rs`, `skills_tools.rs`; `describe_tool.rs` |
| `opening.rs` | the fixed part of the text a new connection is given, which `callpath` puts the lines that vary in front of (since build 6, step 3) | `service.rs` `handshake_instructions` and `STANDING_RULES`; `cues.rs` `FIRST_READ_CUE`; `skills.rs` `catalogue` |
| `exported.rs` | the document of an export file: read from its text, what a watch or a link needs of it, and imported into a new design in memory (added 2026-12-22, build 8, step 12). It opens no file: `host` hands it the text, or the files of an export that is a folder one at a time, through `callpath` | `service/tracked.rs` `read`; `upstream.rs` `observe_one` |
| `find_tools.rs` | `find_tools`, the one tool whose work is `tools`' own (choice L5) | `tools/query.rs`, `find_relations.rs`, `field_terms.rs` |
| `lessons.rs` | a design's lessons for one tool or skill (choice L4) | `lessons.rs` |
| `assemble.rs` | putting a design together, and taking it apart | `registry_http.rs` `open_design`; reflow2-core `graph.rs` |
| `below.rs` | the trait `Below`: what the tools ask of the modules below, in one place (added 2026-12-27; section 3, "What the tools ask of the modules below") | none: reflow2's tools call its core themselves |
| `below/of_kinds.rs` | the trait `Kinds`, which `Below` includes: what the tools ask of `kinds` (added 2026-12-27, the same section) | none |
| `below/of_checks.rs` | the traits `Checks`, which `Below` includes, and `ReadsReasoning`: what the tools ask of `checks` (added 2026-12-27, the same section) | none |
| `below/of_planning.rs` | the trait `Plans`, which `Below` includes: what the tools ask of `planning` (added 2026-12-30, the same section) | none |
| `below/of_sysml.rs` | the trait `Translates`, which `Below` includes: what the tools ask of `sysml` (added 2027-01-01, the same section) | none |
| `as_it_runs.rs` | `AsItRuns`, which answers `Below` with the real modules, the list of tools over it, and what `callpath` hands `host` to open a design with (added 2026-12-27) | none |
| `increment.rs` | the argument `working_on`, the field `increment`, and what both sides of it hold: what a call said, what a write changed, and what a session holds for one design (section 3, "An addition on every write"). It is not a handler. `callpath`'s stage 12 asks its one function, which `on_planning` answers | nothing: reflow2 0.105.0 has none of it |
| `on_planning.rs`, `on_planning/` | everything the tools say and do about increments, over `planning` (gathered 2026-12-30; "What a build without `planning` says", below): the three handlers `plan_epoch`, `close_increment` (`epoch.rs`) and `arrival_delta` (`arrival.rs`); what a write's reply says of the increment (`after_a_write.rs`), of the steps a change finishes (`steps.rs`), of what is accepted and scheduled for nothing (`unscheduled.rs`) and of a function built with no requirement (`functions.rs`); and what is next in the current increment (`next.rs`) | the three handlers: `tools/temporal_tools.rs`, `operate_tools.rs`; the rest: none |
| `without_planning.rs` | what stands in the place of `on_planning.rs` in a build without `planning`: the same names, each answering that no increment is read (added 2026-12-30) | none |
| `on_sysml.rs`, `without_sysml.rs` | `export_graph` with `format` `sysml`, over `sysml`; and what stands in its place in a build without that module, which refuses (added 2027-01-01) | none: reflow2 has no SysML |
| `left_unanswered.rs` | what a write left unanswered: the one function `callpath`'s stage 12 asks for the field `left_unanswered`, the field's shape and every sentence in it, and the allowance its reading holds to, `ALLOWANCE` (section 3, "An addition on every write", "A second field on every write"). It is not a handler. Built on 2026-12-17 with step 3 of the increment "a change leaves something owed" | nothing: reflow2 0.105.0 has none of it |
| `what_checks_show.rs` | what a failed run took back, and what is shown and what only claimed: the fields `no_longer_shown` and `shown_or_claimed` of `loop_status` and `graph_report`, and the section of its document, their shape and what to do, each once, made of `checks`' `what_checks_show` (added 2026-12-31) | none: reflow2 0.105.0 has none of it |
| `worked_out.rs` | the numbers a call worked out (`worked_out`), the ones its writes set off (`worked_out_again`) and the budgets they moved (`budgets_moved`), said on its answer; the last two, `origin_not_said` of `numbers_with_no_origin.rs` and `rested_on_what_ended` of `beliefs.rs`, are asked by `callpath`'s stage 6 of every write, before the commit (since 2026-12-31) | none: reflow2 0.105.0 has none of it |
| `now_refuted.rs` | what a write turned refuted, said on its answer: the one function `callpath`'s stage 6 hands the answer of every write to, before the commit (since 2026-12-25) | `service.rs` `with_now_refuted`, `bulk_result_refuting` |
| `with_no_module.rs` | a function no module delivers: the one function `callpath`'s stage 12 asks for the field `with_no_module`, the field's shape and its sentence, with the one in its place where a module was withdrawn (added 2026-12-18, with step 7 of the increment "a change leaves something owed"; the second sentence 2026-12-24) | none: flo2-core's own |
| `held_elsewhere.rs` | what another design of the hub holds already of what a write made: what is looked for, and the field `held_elsewhere` with its two sentences, each once, worded from what `hub::twice` found. `callpath` asks for it once the design written to is let go (added 2026-12-28) | none: reflow2 0.105.0 has none of it |
| `may_belong_lower.rs` | what may belong to one design below: the field a write's reply holds, which `callpath`'s stage 12 asks for after `with_no_module`, and the rows and words of the same name in `stands_to_others`, made of `checks`' `lives_lower` (added 2026-12-28) | none: reflow2 0.105.0 has none of it |
| `carriers.rs` | whether a carrier back from the build is overdue: the names the two that write mark their runs under, the limit of 10 change records (`CHANGES_BEFORE_OVERDUE`), the field `carriers_overdue` of `loop_status`, its shape and its two sentences, each once. Built on 2026-12-18 with step 6 of the increment "a change leaves something owed" | none: reflow2 0.105.0 keeps no mark of a run |
| `causes_not_looked_for.rs` | a cause nobody has looked for: the field `causes_not_looked_for` of `loop_status`, its shape and its sentences, each once, made of what `checks` read (added 2026-12-28; [detailed design 6](06-kinds.md), "Whether the cause of a defect was looked for") | none: reflow2 0.105.0 has none of it |
| `cause_stated.rs` | a finding that is no defect and states a cause: the field `cause_stated` of the three tools that write a finding, its shape and what to do, each once, made of `kinds`' `cause_said` (added 2026-12-30) | none: reflow2 0.105.0 has none of it |
| `exported_file.rs` | how the file a design was last exported to stands to it: the note `export_graph` and `import_graph` leave beside the store, the field `exported_file` of `loop_status`, its shape and its sentences, each once (added 2026-12-29, reported from use as F-002) | none: reflow2 0.105.0 keeps the file current when started with a setting for it, and reports what the file lacks |
| `stands_to_others.rs` | how a design stands to the others: the field `stands_to_others` of `loop_status`, its shape, its sentences and its lines of `next`, each once, made of what `hub::place` read (added 2026-12-27) and of `checks`' `not_tied` (2026-12-28) | none: reflow2 0.105.0 has none of it |
| `one_box.rs` | a part given many functions with no parts inside it: the field `one_box` of `detect_gaps` and `loop_status`, its shape and what to do with it, each once, made of `checks`' `many_functions` (added 2026-12-30) | none: reflow2 0.105.0 has none of it |
| `rests_on.rs` | what rests on a decision a write settles: the field `rests_on_what_was_settled` and the question put first where much does, each once, made of `checks`' `rests_on` and the answer `kinds::undoing` keeps (added 2026-12-31) | none: reflow2 0.105.0 has none of it |
| `beliefs.rs` | what rested on a belief that stopped being true: the fields `rested_on_what_ended` of a write and `rests_on_what_ended` of `loop_status`, their shape and what to do, each once, made of `checks`' `beliefs` (added 2026-12-31) | none: reflow2 0.105.0 has none of it |
| `risks.rs` | what may go wrong and what did: the fields `a_risk_happened` of a write and `risks` of `loop_status`, their shape and what to do, each once, made of `checks`' `risks` (added 2026-12-31) | none: reflow2 0.105.0 has none of it |
| `not_said_of_requirements.rs` | what the accepted requirements do not say: the field `not_said_of_requirements` of `loop_status`, its shape and what to do, each once, made of `checks`' reading of that name (added 2026-12-31) | none: reflow2 0.105.0 has none of it |
| `numbers_with_no_origin.rs` | the numbers of decisions that no origin is given for: the fields `numbers_with_no_origin` of `loop_status` and `origin_not_said` of a write, their shape and what to do, each once, made of `checks`' reading of that name (added 2026-12-31) | none: reflow2 0.105.0 has none of it |
| `named_in_text.rs` | the records a record's text names and no link joins to it: the fields `names_not_linked` of a write and `named_in_text` of `get_node` and of `loop_status`, their shape and what to do, each once, made of `checks`' reading of that name (added 2026-12-31) | none: reflow2 0.105.0 has none of it |
| `looked.rs` | whether the gap checks looked: the field `looked` of `detect_gaps`, `loop_status` and `graph_report`, and the section of the document, each once, made of what `checks`' run says (added 2027-01-01) | none: reflow2 0.105.0 has none of it |
| `work_elsewhere.rs` | a function whose work sits in parts other than its own: the field `work_elsewhere` of `detect_gaps` and `loop_status`, its shape and its sentences, each once, made of `checks`' `work_elsewhere` (added 2026-12-30) | none: reflow2 0.105.0 has none of it |
| `works_within.rs` | what a change is to keep within: the field `works_within` of `propagate_from`, its shape, its sentences and how it is held to its size, each once, made of `checks`' `works_within` (added 2026-12-30) | none: reflow2 0.105.0 has none of it |
| `open_now.rs` | what is open now: the field `open_now` of `loop_status`, its rows, its sentences and how it is held to its size, each once, made of what `checks` read of one design or `hub::place` of a hub's (added 2026-12-28) | none: reflow2 0.105.0 has none of it |
| `designs_tied.rs` | which designs of a hub the records tie together: the field `designs_tied` of `loop_status`, its rows, its sentence and how it is held to its size, each once, made of what `hub::tied` worked out (added 2027-01-01) | none: reflow2 0.105.0 has none of it |
| `on_checks/page.rs`, `on_checks/page.html` | the page `graph_report` writes: what of a picture goes on it, the file, and the reply; and the template, which holds the drawing and fetches nothing (added 2026-12-28) | none: reflow2 0.105.0 has none of it |
| `unanswered.rs` | what stands unanswered in the whole design, as three replies say it: the field `unanswered` of `detect_gaps` and `loop_status`, the field `unanswered_left_out` of `export_graph`, their shapes, their cut and every sentence in them, each once | none: reflow2 0.105.0 has no such reading |
| `who_acted.rs` | who acted, said where a reply shows who wrote something: the member `who_acted` put beside a link's or a record's `properties`, or beside a question's answer field by field, read by `kinds::common::who_acted` (added 2026-12-21, with build 7, step 7) | none: reflow2 0.105.0 says nothing where the agent of an act is blank, but in the rows of marked decisions |

Ten, thirty-six, thirteen, three of `planning`, three, four, two, four and one: the 76. Until 2026-12-14 they were ten, thirty-three,
twelve, four, two, four and one: the 66.

```mermaid
flowchart TB
  cp["callpath: the stages around a call"]
  subgraph tl["tools"]
    list["list.rs and list.json"]
    args["arguments.rs"]
    handlers["the 76 handlers"]
    hints["hints.rs"]
    les["lessons.rs"]
    asm["assemble.rs"]
  end
  sc["schema"]
  gr["graph: views and batches"]
  kd["kinds"]
  ck["checks"]
  pl["planning"]
  ex["exchange"]
  hb["hub"]
  se["search"]
  vw["views"]
  sk["skills"]
  cp -- "the list; check these arguments" --> list
  cp --> args
  cp -- "arguments, a view or a batch, the caller's facts" --> handlers
  cp -- "put a design together" --> asm
  handlers --> hints
  handlers --> les
  handlers --> sc
  handlers --> gr
  handlers --> kd
  handlers --> ck
  handlers --> pl
  handlers --> ex
  handlers --> hb
  handlers --> se
  handlers --> sk
  asm --> gr
  asm --> kd
  asm --> vw
  asm --> se
```

## 3. How each ask is carried out

### The tool list

Read from `list.rs`, built once when the program is built, in reflow2's order (by name). Two forms are served
(choice L2): the plain form, and the hub's form, in which every tool also takes `member`. Each entry carries the
name, title, description, the marks (reads or writes, destroys or not), the arguments as served (aliases taken
out, `echo` on every write) and, on the eight kept tools that can settle intent, the settling declaration under
reflow2's name for it, in both of reflow2's forms (interface 10, section 4). The list reads no design.

Of the 76, 23 read and 53 write, as reflow2 marks them; one reading of the mark, and a tool with none does not
build (interface 7, rule 1). Three need nothing of the design: `get_instructions`, `find_tools` and `mint_seat`.
`import_graph` needs an import (interface 7, rule 4). The rest are handed a read view or a write batch. Where there
is no design yet, on a person's own machine, the three are refused as every read is, because reflow2 0.105.0
answers none of them there ([detailed design 13](13-host.md), choice R2).

**The list served is the tools built (build 6, step 6, 2026-12-20).** A tool is listed only once its handler is
built: 70 of the 74 in build 6, in reflow2's order, and 72 from build 7, step 6, which builds `claim_region` and
`release_claim` (2026-12-21). Build 8, step 2, builds `external_dependency` and `upstream_status` (2026-12-22), so
the 74 were listed by build 8, as the owner said on 2026-12-18, and `reasoning_report` is the 75th and `add_inference`
the 76th since 2026-12-25 (his word of the day before). The hub's form is made by `Entry::as_served_on_a_hub`: the plain entry with `member`
among its arguments, a tool that takes no argument included, as reflow2's `declare_member` makes it, with reflow2's
type, default and words, but for one tool its words name that flo2-core does not keep, `usage_report`, which is left
out (interface 10, section 8). `callpath` makes both forms once at start. Since 2026-12-22 (build 8, step 3) a
client is given the hub's form when the trusted gateway sent a hub's members with the asking
(`crates/host/src/door.rs`, `list_tools`); until then every client was given the plain form.

**Which tools stay on a hub** (built 2026-12-22, build 8, step 3). An entry says whether its tool stays on the hub's
own design unless the call names a member (`Entry::stays_on_the_hub`), which `callpath` hands `hub`. It is reflow2's
list (`NOT_VIEWED`) as far as the 76 go: `export_graph`, `import_graph`, `add_release`, `release_includes_all`,
`claim_region`, `release_claim`, `mint_seat`, `get_instructions`, `get_skill`, `find_tools`, `describe_schema`,
`send_to_design` and `receive_from_design`. Compared with every one of the 76: 17 of the 23 that read run on every
design of a hub, and the other six stay; of the 53 that write, the seven on the list say in the reply that they ran
on the hub alone and how to aim them, and the other 46 are answered as on any design. A test holds the list to
reflow2's, and holds that no tool that reads and takes another design as an argument is left off it.

Three tests hold it. `crates/tools/tests/the_served_list.rs` compares each of the 76 entries with reflow2 0.105.0's
own published entry, the file reflow2 keeps for each tool in `tools/toolsnaps/`, copied byte for byte from its tag
into `crates/tools/tests/reflow2-0.105.0/toolsnaps/`. Every difference is named there with its reason, tool by tool
and place by place: the one argument not taken, the six added to one tool, `working_on` on every tool that writes,
and the 65 places (descriptions, arguments, `$defs` and one reply shape) whose words are said otherwise because they
name a tool flo2-core does not keep, a link it draws only as a `draw_edges` item, or a reading of a line of
reasoning, or say what flo2-core does not do; and, since 2026-12-23, the places where the program's own name is all
that differs, read from `OWN_NAME`. The entry made again from reflow2's file with exactly those differences laid
over it is the entry served, whole. The comparison found one difference no document named: reflow2 publishes the
shape of `search_design`'s reply (`outputSchema`, about 4,750 bytes), which `list.json` holds and the list had
dropped since build 3. It is served now, as reflow2 has it (until `reasoning_report` was served, the sentence that
names it was left out). An entry of `list.json` with a key `list.rs` does not read fails to build, so nothing
reflow2 published is dropped unseen again. `crates/host/tests/the_served_list.rs` holds the list a client is sent to
the tools built, the hub's form to the plain form with `member` on every tool, and listing to reading no stored
record: the read counter stands still while both forms are made into the reply on a design of 1,000 records.
`names_only_served.rs` reads the hub's form, so the words of `member` are read for a tool that is not kept, as the
skill texts are.

**Its size, measured.** The list a client is sent, as the bytes of the protocol's reply in JSON, measured on
2027-01-01 with the 76 tools: 336,758 bytes in the plain form and 383,678 in a hub's, `member` adding 46,920
(336,170 and 383,090 earlier that day, before `export_graph` took `format`; 335,140 and 382,060 on 2026-12-31, before `get_node` and `export_graph` took `last_written`; 334,531 and 381,451 earlier that day, before `add_decision` took `moves_schema_to`; 334,095 and 381,015 earlier that day, before `add_requirement` took `rationale`; 333,961 and 380,881 earlier that day, before `external_dependency` said that a pin already here needs only its `id`; 333,192 and 380,112 earlier that day, before `add_decision` took `if_undone`; 329,582 and 376,502 on 2026-12-29, before `add_constraint` took `calculation` and `add_decision` `calculations`; 329,477 and 376,397 on 2026-12-28, before `page.lists` took `standing`; 327,973 and 374,893 earlier that day, before `reconcile_artifacts` took `source`; 326,610 and 373,530 before that, before `graph_report` took `page`; 326,475 and 373,395 before that, before `external_dependency` said how a path is written; 309,930 and 356,850 on
2026-12-27; 309,873 and 356,793 on 2026-12-25, before `add_component` and `draw_edges` named `contain_component`;
309,826 and
356,746 earlier that day, before `release_includes_all` named what it leaves out as withdrawn;
298,828 and 345,131 earlier that day, with 75, before `add_inference`; 295,225 and 340,911 earlier that day, with
74, before `reasoning_report`; 294,326 and 340,012 the day before, when `add_verification` did not take its
`hypothesis_block`; 293,942 and 339,628 on 2026-12-23, when the descriptions said nothing of what is read of a line
of reasoning; 292,219 and 337,905 earlier on 2026-12-23, before `add_capability` took `coverage` and the recording
of a check `does_not_show`; 291,874 and 337,560 earlier that day, before the descriptions said what flo2-core does
with a checksum and an import and `snapshot_before_change` took its `rationale`; 291,980 and 337,666 the day before,
when the descriptions still called the program reflow2; 292,136 and 337,822 earlier on 2026-12-22, when some
descriptions still named a skill that is not served; 283,891 and 328,328 with the 72 tools of build 7, step 6;
279,307 and 322,510 with the 70 tools of build 6). The design states no limit on it: interface 10, section 9, asks
that it be measured and brought to the owner if it is too large for an agent's context. The test of `host` holds
both numbers, so a change to the list moves them here too.

### What flo2-core adds to a reflow2 tool

Built on 2026-12-16, with the second step of the increment "increments have teeth", the first step that adds
an argument reflow2 does not take and a field that is on every reply of a tool. What may be added, and each
addition set out whole, is [interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), rule 8 and
section 11. This part says how an addition is held, so that the next ones are each one row in one place.

**An added argument is a row of one table.** `list.json` stays as captured from reflow2 (choice L1). `list.rs` holds
three tables beside it: reflow2's words said otherwise (`EDITS`), the sentences that call the program by its name
(`OWN_NAME`, since 2026-12-23, made with the edits and after them), and the arguments flo2-core adds (`ADDED`). A
row of `ADDED` is a tool, the argument's name, and the argument's published description as JSON text: its type, its
items, its allowed values and its words. When the list is read, each entry is made in that order: the edits are
made, and then the additions are put among the entry's arguments. (A fourth table names the arguments of reflow2's
that flo2-core does not take, which are left out first: `NOT_TAKEN`, whose one row is `reasoning_report`'s `map`.)
The additions go in last, so no edit of reflow2's words can touch
an added description. The entry's list of required arguments is never touched: an addition is optional. The sentence
that ends an added argument's words is kept once, beside the table (`ADDED_MARK`).

Everything that reads a tool's arguments reads that entry, and nothing reads `list.json` past it: the check of a
call's arguments, the list a client is served in both forms, `describe_schema` asked about one tool, and the
index of `find_tools` when it is built. So the one row is what makes the argument accepted and checked, with its
faults named as any argument's are, and what shows it to a client. The handler then reads it: it takes the added
argument out of the call's arguments before it decodes the rest, because the type the rest is decoded into is
reflow2's request type and refuses a name it does not know, and it reads a null as not given. This is choice L1's
cost as stated there, an argument written twice, once in the table and once in the type that decodes it.

The tests of `list.rs` hold the table:

- each row names one of the 76, once, and an argument reflow2's captured entry does not hold, under that name or
  as an alias of another argument, so an addition never takes over a name reflow2 reads;
- its JSON is the description of one argument, it is shown as written, it is not among the required ones, and
  its words end with the sentence that marks an addition ("flo2-core's own: reflow2 0.105.0 does not take it."),
  which no argument of reflow2's holds;
- with the three tables laid over it, an entry's arguments are reflow2's with exactly
  those added, each of reflow2's unchanged but for an edit, and its name, title, marks, required arguments and
  settling declaration are reflow2's. This widens the test that already holds the edits to changing nothing else;
- the test that every keyword of a served description is one the argument check reads already runs over the list
  as served, additions included, so an added argument cannot be published with a construct that goes unchecked.

**An added reply field is a row of one list.** The handler puts the field beside reflow2's fields. Nothing at run
time needs to know which fields are added, so the list is kept where it is used, beside the tests:
`crates/tools/tests/shared/added.json`, each row a tool, a top field of its reply, and why it is there.
`shared/added.rs` reads it and takes the listed fields off a reply of that tool. A test that sets flo2-core's
reply of such a tool beside one reflow2 gave passes flo2-core's through it at the place where it masks the
design's id, so reflow2's captured answers keep passing unchanged and nothing else is set aside. One that did not
would fail on the field, so none can be missed without a test saying so. Today one test does:
`reflow2_replies.rs`, which replays the only answers of `plan_epoch` that were captured from reflow2. A
comparison script (`tools/compare-*.py`) reads the same file when it compares a tool that has an added field, as
it reads `said_otherwise.json` for the words said otherwise; none of today's scripts compares `plan_epoch`.

One shape is ruled out for an added field: an object holding `node_id`, `node_type` and `properties` that is not
a record. A write's receipt knows a record by that shape ([detailed design 12](12-callpath.md), stage 8) and would
cut it as one. An added field is left whole by the receipt otherwise.

`crates/tools/tests/added_one_place.rs` holds the list:

- each row names one of the 76, once, and says why;
- no reply reflow2 gave for that tool, in any file under `tests/captured/`, holds a top field of that name, so
  taking the field off can never hide a difference in something reflow2 answers; a tool with no captured reply
  fails here, since nothing would hold the claim;
- the fields are taken off that tool's replies only, and only at the top;
- the table "The additions" of interface 10, section 11, names exactly the rows of `ADDED` and of `added.json`,
  either way, so an addition that is not named in the interface fails;
- the description interface 10 sets out for each added argument is the one a client is served, and the
  interface gives the sentence that marks an addition;
- no comparison script names an added field itself, and one that calls a tool with an added field reads
  `added.json`.

What an addition does is tested with the tool it is added to. For `plan_epoch`'s steps that is
`crates/tools/tests/plan_epoch_steps.rs`, which reads the worked example out of interface 10 and calls it
([detailed design 6](06-kinds.md), section 3).

So the next addition is: a row in interface 10's table; for an argument, a row of `ADDED` and the handler's read
of it; for a reply field, a row of `added.json` and the handler's write of it. Each of the tests above fails
until the three agree.

### What a write read, and what it wrote

`as_read.rs`, since 2026-12-28 ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11,
`as_read` and `records_written`). It holds the mark of a record, what a call sent, and two functions no handler
calls: `refused`, asked of the write's batch before the handler runs, and `written`, asked of it before the commit.
`callpath` asks both, through its own `Below`; `on_exchange.rs` asks the first in the import's batch, by the `first`
of `exchange`'s `Asks`. Which properties changed since a mark was taken is `kinds`' to say (`changed_since`,
`common/keep_prior.rs`), from the versions kept.

### What a build without `planning` says

Designed and built on 2026-12-30 (the increment "planning is one module", its first step; the owner's agreement of that
day). `tools` has a switch of its own, the cargo feature `planning`, on by default and handed on by `callpath` and
`host`. A flo2-core built without it holds no line of the module.

**One file stands for the other.** Everything the tools say and do about increments is under `on_planning.rs`, and the other
handlers ask it for eight things: its tools; which tools of the list are left out; the words said in place of the
increments; the field on a write; the fields on a recorded change; what is accepted and scheduled for nothing; what is
next; and which increments a change reaches. In a build without `planning` the module of that name is the file
`without_planning.rs`, which offers the same eight. So no other handler has a branch for the switch, but for the two
reports that put the words in, and a build with `planning` holds nothing of the other file.

The trait `Plans`, what the tools ask of `planning`, is empty there in the same way (`below/without_planning.rs`).

**What a client sees of it:**

- 73 tools are listed. `plan_epoch`, `close_increment` and `arrival_delta` are not, `find_tools` does not find them, and a
  call of one is refused with the reason: this flo2-core is built without planning.
- `loop_status` and `graph_report` say in `open_increments`, and `what_next` in `current_increment`, that no increment is read.
  A count of 0 would read as a design with nothing open.
- A write that sends `working_on`, and a change that sends `finishes`, are carried out and told that this was not read. A write
  that sends neither has no field.
- A design with a plan is opened, read and written as any other. The rule that a plan is not lost is `kinds`', so a delete
  that would lose one is refused here too, and `add_epoch` still marks an increment arrived.
- The texts a client is served (a tool's description, a skill) name the three tools as they do in every build.

**Its tests.** `crates/host/tests/without_planning.rs`, on the program's own stages, on a design with no plan and on one with a
plan, a greenhouse; it is compiled only without the switch, so the check on GitHub runs it by a step of its own. With the
switch on, every test of the replies passes as it did.

### An addition on every write

**Since 2026-12-30** the readings about increments are the module `planning`'s ([interface 18](../interfaces/18-increments.md)).
Where this section and those after it say that `checks` is asked which increment is current, what a write or a walk
touched, what is next, what a step is missing or what is scheduled for nothing, `planning` is asked, by the same call
with the same answer. `loop_status` and `graph_report` ask `checks` as before, and are handed `planning::AsItRuns`,
which answers them what they say of increments.

Designed on 2026-12-16, with the third step of the same increment, and built with that step. That step adds an
argument every tool that writes takes (`working_on`) and a field every write's reply holds (`increment`):
[interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11. Held as the part above holds an
addition, it would be 52 rows of `ADDED` with one description written 52 times, 52 rows of `added.json`, and a
read and a write in each of 52 handlers, and the next tool that writes could be served without it. So it is held
once, and no handler knows of it.

**The argument is one row of a second table**, `ADDED_ON_EVERY_WRITE` in `list.rs`: the argument's name and its
published description as JSON text, and no tool. When the list is read, the row is put among the arguments of
every entry whose mark says it writes, after `EDITS` and `ADDED`. Which tools write is the one
reading of the mark the list already makes (interface 7, rule 1), so a tool that writes cannot be served without
the argument and a tool that reads cannot be served with it. The argument is optional and its words end with
`ADDED_MARK`, as a row of `ADDED` does.

The check of a call's arguments, the list in both served forms and `describe_schema` asked about one tool read
the entry with the row in it, so the argument is accepted, checked and shown on every tool that writes. The
index of `find_tools`, when it is built, is made from the entries as they are before this second table is laid
over them: reflow2 counts the names of a tool's arguments, a name that 52 tools share says nothing about which
tool to pick, and leaving it out keeps the order reflow2 gives its own test questions.

No handler reads the argument. It is one of `callpath`'s general arguments: stage 2 takes it out by its name
once the arguments are checked, as it takes `echo` out ([detailed design 12](12-callpath.md)), so the type a
handler decodes its arguments into never meets it. The argument is therefore written once, in the table, where an
argument of `ADDED` is written twice.

The tests of `list.rs` hold the second table as they hold the first:

- no entry of reflow2's, of any of the 76, holds an argument of a row's name, under that name or as an alias,
  and no row of `ADDED` has it;
- its JSON is the description of one argument, optional, ending with the sentence that marks an addition;
- every entry that writes is served with it, word for word the same, and no entry that reads has it;
- with the four tables laid over it, an entry's arguments are reflow2's without those not taken, with those
  `ADDED` gives that tool and, on a tool that writes, with the rows of the second table, and nothing else moved.

**The reply field is one row of a second list** in `crates/tools/tests/shared/added.json`, `on_every_write`: the
field and why it is there, and no tool. `shared/added.rs` takes those fields off the top of a reply of any tool.
The field is put on by `callpath`'s stage 12, after the handler has answered, so no handler writes it.

What that means for the tests that set flo2-core's answers beside reflow2's: the replays in
`crates/tools/tests/` call a tool as the call path calls it, the argument check and then the handler, and not
through the call path, since `tools` may not use `callpath`. A field the call path adds is never in what they
compare, though several of the captured files hold designs with an open increment. The argument shows in one
place of what they compare, found while building (2026-12-16): the refusal of an argument a tool does not take
lists every argument it takes, so for a tool that writes the list holds `working_on` where reflow2's does not.
One function beside the replays (`with_what_every_write_takes`, in `tests/shared/replay.rs`) says reflow2's list
as flo2-core says it, from `ADDED_ON_EVERY_WRITE` and the mark that says a tool writes, and every test that sets
such a refusal beside reflow2's passes reflow2's words through it; nothing else of a captured answer is touched.
An item of `draw_edges` is checked against the arguments of its link, which hold nothing added, so its refusal
is not passed through. The field is in a reply only where the call
goes through the call path: in `host`'s tests, over the program's input and output, and in the one comparison
script that starts the program and calls tools that write (`tools/compare-served.py`), which reads the second
list and takes the fields off the reply of each tool it calls that writes before it compares, and off no read's
reply (since 2026-12-18, step 5 of the increment "a change leaves something owed").

`added_one_place.rs` holds the second list:

- no reply reflow2 gave, for any tool, in any file under `tests/captured/`, holds a top field of a row's name,
  so taking it off can never hide a difference in something reflow2 answers;
- the table "The additions on every write" of interface 10, section 11, names exactly the rows of
  `ADDED_ON_EVERY_WRITE` and of `on_every_write`, either way;
- the description interface 10 sets out under "Every write: the argument" is the one every tool that writes is
  served;
- a comparison script that starts the program reads `added.json`, and none names an added field itself.

And a test of `host` holds what the field may not do: for each tool that writes, the reply made through the call
path is the reply made with stage 12 left out and the one field more, so the stage changes nothing a handler
answered ([detailed design 12](12-callpath.md), section 8).

**What the field says is worked out by one function of `tools`**, asked in `increment.rs` and made in
`on_planning/after_a_write.rs`, which `callpath` asks after a
write's commit (interface 7, section 3). `callpath` may not use `checks`, where the readings of the open increments
and of delivery are, so it asks `tools`, as it asks `tools` to check a call's arguments and to put a design
together. The function is handed a read view, the name of the tool called (since 2026-12-16, step 4, below), what
the write changed, what the call sent for `working_on`, and what the session holds for this design. It asks `checks`
which increment is current and which open increments the write touched (interface 6, section 3), moves the count,
and answers the field and what the session holds from now on. It holds every sentence the field can carry, each
named once, and the test that no served text names a tool that is not served reads them as it reads every other
string. It keeps nothing between calls and writes nothing: what lasts between calls is the session's, kept by
`callpath`.

Since 2026-12-29 it names an increment that was only worked out where the write touched it or where `checks` says that
the design leaves no other to be the one (`increment_told_by_the_design`, asked only then), and otherwise says why it
names none (interface 10, section 11, "When it is named"). The count still runs against the increment worked out, so
the one ask comes when it did.

The function's own tests hand it a reader that fails, to hold that the reply then says so and the session is
left as it was; for that reader `tools` asks `graph` for its stand-ins in its tests only (the `stand-in` part of
`graph`, as `checks` and `search` ask for it), which is no new module in any "may use" list.

The worked example of interface 10 is run by a test of `tools` (`crates/tools/tests/increment_on_writes.rs`): it
reads the example out of the document, makes each write with its handler, hands each commit's list of changes to
the function with what the session held, and compares each `increment` with the one written there. So the
example, the sentences and the code cannot come to differ without a test saying so, as with `plan_epoch`'s.

**A recorded change names its increments** (built on 2026-12-16, with the fourth step of the same increment;
interface 10, section 11, "A recorded change"). On the reply of `add_change_event` the field holds two members
more: `change_touches`, every open increment the recorded change touches, and `change_in_none`, one line when
it touches none. They are not a second field, so neither list beside the tests holds a row for them and
interface 10's table names them in the field's own row; and they are not a second reading, so the function
makes them from the set of touched increments it already asked `checks` for, with each increment's name from
the open increments it already holds. Three things were needed for it:

- **The function is handed the tool's name**, one more argument, since the members are on one tool's reply and
  the list of changes does not say which tool made it: `snapshot_before_change`, `set_artifact_checksums` and a
  generic write commit a change event too. `callpath` passes the name of the tool it ran and still does not
  look inside. The tool's name is written once in `on_planning/after_a_write.rs`.
- **The function tells `checks` which ids are change events**, from the list of changes with no read: the id
  of each ChangeEvent record entry created or changed, and the `from` end of each CHANGED link entry created or
  changed. `checks` then reads each event with the records it is drawn CHANGED to
  ([detailed design 7](07-checks.md), "The current increment, and what a write touched"). This changes step 3's
  reading for every tool: a revise of a change event, which commits the event's record alone, is read as the
  change it is, where step 3 read it as a write outside every increment and counted it toward the ask.
- **The members are made only when the write changed something that was read.** A call that changed nothing
  and a list that was not read hold neither.

Nothing is stored for the members and the session holds nothing more for them. The tests are beside step 3's:
in `increment_on_writes.rs` the members on a first recording and on a revise, the exact line, a file that
realizes a scheduled function, and the worked example's three calls; in `host`'s `the_current_increment.rs`
that no other tool's reply holds either member, over the script that calls every served tool that writes, and
that a design written with the stage and one written without it answer `loop_status` the same and export the
same ([detailed design 12](12-callpath.md), section 8).

**A function built with no requirement is named.** Designed on 2026-12-17 and built with the eighth step of the
same increment (interface 10, section 11, "Every write: what `increment` says of a function built with
no requirement"). On the reply of a write that left a function built with no requirement behind it, the field holds
one member more, `built_with_no_requirement`: the functions, and one line. It is not a second field, so `ADDED`,
`ADDED_ON_EVERY_WRITE` and the two lists of `added.json` hold no row for it, as they hold none for a recorded
change's two members, and interface 10 names it under the field's own row. No handler changes and no handler knows
of it: whichever tool wrote, the member is made from the commit's list of changes.

- **A unit of its own, `on_planning/functions.rs`**, beside `after_a_write.rs` and private to the crate. It holds the member's name,
  how many functions it shows (ten), the line, named once, and one function: handed the read view and the write's
  list of changes, it hands the list's entries to `checks` ([detailed design 7](07-checks.md), "A function built
  with no requirement behind it") and makes the member from what it is answered, or nothing. `tools` reads no record
  for it: which entries matter, and what is read of each function, are `checks`'. It is a unit of its own, and not
  more lines of `increment.rs`, so that what a later increment says of a function added with no module to deliver it
  is a second member made in the same unit from the same list (interface 10, section 11, choice 90). Three unit
  tests sit in it: the line is the sentence interface 10 gives, one line of at most 350 characters; every tool the
  line names is served, and `satisfies` is an item of `draw_edges` that takes `from_id` and `to_id`; and the member
  holds its count, the first ten functions and the line.
- **`after_a_write.rs` asks it at one place**, in the reading after a write, after the members of a recorded change and
  what the write touched: when the design holds an open increment, the write changed something and its list was
  read. A member that is answered is put in the field under its name. A failure there is a failure of the reading,
  and the field says so in `not_read`, the member and the sentence it holds for every other read of the stage that
  fails after the commit: the reading fails through the one function that makes the field.

- **`callpath` hands nothing more.** The function stage 12 asks keeps its arguments: the list of changes has been
  among them since step 3. Nothing is stored for the member and the session holds nothing for it.
- **The line names `satisfies` as an item of `draw_edges`**, which is one of reflow2's 200 tool names and is not
  served as a tool. `names_only_served.rs` lists it for `functions.rs` with that reason, as it lists `allocate`
  for the note on findings with a shared cause.

What it means for the tests that set flo2-core beside reflow2: nothing. The replays call a handler and not the call
path, so the member is never in what they compare, and `compare-served.py` takes the whole field off every write's
reply by the row of `on_every_write` it already reads. No comparison script and no list of additions changes with this
step. That a write reflow2 accepts is accepted is what those replays already hold, tool by tool: no handler and no
unit of `kinds` is changed.

Its tests. `crates/tools/tests/a_built_function_is_named.rs`, twelve tests, each call made with its handler and each
commit's list of changes handed to the function stage 12 asks. It reads the worked example out of interface 10,
makes its five calls, and compares each `increment` with the one written there, field for field; and it holds the
line to the words of the document, at 300 to 350 characters. Then: every served tool that can mark a function built
says it (`set_capability_status`; `add_capability`; `create_node`; `create_nodes`; `replace_text` on `status`; and a
function marked built again), and so does each write that takes the requirement from behind one (`delete_edge` of
the last link and not of one of two; `add_capability` with `replaces`; `delete_node` of the requirement). Twelve
built functions that rest on one requirement, which is then deleted, are answered with `count` 12, ten `items` in
order of id and `not_shown` 2. A function made built in the call that draws its link, one marked built with a
requirement behind it, one that is not built, and for a function already named the same status sent again, an edit
of its description or a link drawn from it say nothing. A withdrawn function, one under an open deferral and one
whose finding is acknowledged are not named, and each is named by the write that takes that back: the OBSOLETES link
deleted, the marker deleted, the acknowledging decision deleted. On a design with no open increment no reply holds
the member, the one that says `not_taken` included. A write whose changes are not read says nothing. And a reader
that fails is said in `not_read`, with the write made. In `host`'s tests, through the call path
(`the_current_increment.rs`, two tests over one script of thirteen writes about functions, run on a design with an
open increment and on one with none): no write is refused; with an open increment each reply is the reply made with
the stage left out and the one field more, and the field names the functions the script says; with none each reply
is byte for byte the reply with the stage left out; either way the two designs export the same bytes and answer
`detect_gaps` the same, and `detect_gaps` keeps listing each function left so, on both designs.
`reads_do_not_grow.rs` makes four calls more ([detailed design 12](12-callpath.md), section 3).

So the next addition on every write is: a row in that table of interface 10; for an argument, a row of
`ADDED_ON_EVERY_WRITE` and `callpath`'s taking it out; for a reply field, a row of `on_every_write` and the
stage that puts it on.

**A second field on every write: `left_unanswered`** (built on 2026-12-17, with step 3 of the increment "a change
leaves something owed"; [interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every
write: the reply field `left_unanswered`"). It is the next addition the paragraph above foresaw, a reply field and
no argument: one row of `on_every_write` in `added.json`, and stage 12 puts it on beside `increment`. What it says
is worked out by one function of `tools`, `left_unanswered::after_a_write`, which `callpath` asks after the commit
with a view and what the write changed, since `callpath` may not use `checks`. It asks `checks` which records of
the list of changes are sources to read (`sources_changed`, which reads nothing) and what stands unanswered behind
each (`unanswered_behind`), handing one allowance (`Allowance`) from source to source, and makes the field. The
allowance is `left_unanswered::ALLOWANCE`, 96 stored items, the owner's number, written once. When it runs out the
sources left are counted and the first five named from the list, with no read. An import (`Wrote::NotRead`) and a
list of more than 10,000 changes are not read, and a reading that fails does not fail the write, which has
committed: the field then holds `not_read` alone, with the reason. The field's shape, its paragraph `how` and its
three reasons are in that file and nowhere else. A write that left nothing unanswered holds no field, so its reply
is the handler's.

Its tests: `crates/tools/tests/what_a_write_left_unanswered.rs`, ten tests, each write made as the call path makes
it and the field asked of the one function: the worked example of interface 10 read out of the document, field for
field; an exact count with the first five, and a count that reads `or_more`; that the ids are taken by
`acknowledge_gaps` and clear; an allowance spent before the first item; many sources in one write, with those not
read counted; the writes that get no field, their replies the handler's; `not_read` for an import, a long list and a
failed read; what the reading reads behind one function with one, five and twenty-five files, counted at the store;
and that the stand-in answers `graph`'s limited ask as a view does. In `host`'s tests: `the_current_increment.rs`
holds, through the program, that a reply holding the field is the reply with the stage left out and the field more,
and names the writes of its script that hold it; `reads_do_not_grow.rs` holds the reading to the allowance, apart
from the bound on what a call reads outside its handler ([detailed design 12](12-callpath.md), section 3, "Stage 12:
what a write left unanswered").

**A third field on every write: `with_no_module`** (built on 2026-12-18, with step 7 of the increment "a change
leaves something owed"; [interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every
write: the reply field `with_no_module`"). A reply field and no argument, as `left_unanswered` is: one row of
`on_every_write` in `added.json`, and stage 12 puts it on after `left_unanswered`. It was planned as a second member
of `increment`, beside `built_with_no_requirement` and made in `functions.rs`; it is a top field instead, so that it
is said on a design with no open increment (interface 10, choice 96), and so it is a unit of its own,
`with_no_module.rs`, public for `callpath` as `left_unanswered.rs` is. Its one function,
`with_no_module::after_a_write`, is handed a view and what the write changed and hands the list's entries to
`checks` (`checks::reports::functions::with_no_module`, beside `built_with_no_requirement`, as choice 90 planned),
which answers the ids of the functions the write left with no module, and since 2026-12-24 those of the modules that
delivered them and were withdrawn, read with the gap check's own functions
([detailed design 7](07-checks.md), "A function no module delivers"). It makes the field from them: the count, the
first five ids, the first five withdrawn modules when there are any, and the question. `tools` reads no record for
it. An import and a list of more than 10,000 changes are not read and hold no field; a reading that fails holds
`not_read` alone, and the write stands. Its reads are held within the bound on what a call reads outside its
handler, and not counted apart. Each sentence names `allocate` as an item of `draw_edges`, which
`names_only_served.rs` lists for `with_no_module.rs` with that reason, as it does for `functions.rs` and
`satisfies`.

Its tests: `crates/tools/tests/a_function_with_no_module.rs`, eight tests on a design in a store on disk when built
with the `rocksdb` feature, each write made as the call path makes it and the field asked of the one function: the
worked example of interface 10 read out of the document, field for field; after every write, the field set beside
what `detect_gaps` lists as `unallocated_capability`, so that of the functions the write touched the two name the
same; a function made with its module and one made on a design that holds no module, which get no field; a function
in a flow; a module link deleted with another left and with none, and a module deleted; a module withdrawn, by a
decision accepted when the link is drawn and by one accepted later, and the withdrawal taken back; an acknowledged
finding; seven functions in one write, counted, with the first five named and what the field read counted at the
store; and writes that touch no function, which hold no field and read nothing for it. Four unit tests in the unit
hold the sentence to interface 10's words, every tool it names to a served one, the field's shape, and that nothing
and an import hold no field. In `host`'s tests: `the_current_increment.rs` takes the field off with
`left_unanswered`, and `reads_do_not_grow.rs` makes calls that leave a function with no module and holds them to the
bound ([detailed design 12](12-callpath.md), section 3, "Stage 12: a function no module delivers").

### An added field on the reply of a tool that reads

Designed and built on 2026-12-16, with the fifth step of the same increment. `propagate_from`'s reply
names the open increments the change's radius reaches, in one field, `increments_reached`
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`propagate_from`: the reply
field `increments_reached`"). It is the first addition to a tool that reads. Nothing of the part above is
used: a read does not go through stage 12, takes no `working_on` and holds no `increment`.

**It is held as `plan` is**, by "What flo2-core adds to a reflow2 tool": one row of `fields` in
`crates/tools/tests/shared/added.json` (`propagate_from`, `increments_reached`, and why), and one row of the
table "The additions" of interface 10. It adds no argument, so `ADDED` holds no row for it and the tool's
entry in the served list is reflow2's, its description included.

**`acknowledge_gaps`' field `recorded_answers` is held the same way** (2026-12-17, step 2 of the increment "a
change leaves something owed"): one row of `fields` in `added.json` and one row of the table "The additions".
The handler (`on_checks/gaps.rs`) writes every acknowledgement of the call as it did, and then asks `checks`,
for each one written and through its batch, whether it is one of the two answers a person gives in words
([detailed design 7](07-checks.md), "Two answers given in words"). When at least one is, the field is put at the
top of the reply, one row for each; otherwise the reply is made as before, byte for byte. A call that only
checks and a rejected call return before that point. The rows of `items` are never touched, since the comparison
beside reflow2 takes an added field off at the top only.

**The handler makes it last.** `on_checks/propagate.rs` has three ways in that end in a walk: seeds, one
recorded change, and a change carried on from another design when a way in was found. Each makes the reply
from the walk's answer and holds it to its size, as before. Then, with the walk's whole answer still in hand,
it asks `checks` which open increments the radius reaches
([detailed design 7](07-checks.md), "The open increments a change's radius reaches"), and when the answer is
not nothing it puts the field at the top level of the reply (`with_increments`). Since 2026-12-17 it hands
`checks` the kept results of the call's view beside the view (`given.views.of(view)`), as the handlers of the
reports do: `checks` asks them for the ids that touch each open increment, which `views` keeps from one call to
the next and changes in place at each commit. The handler holds nothing of that and its reply is unchanged, byte
for byte. Three things follow from the order:

- the field is made from the whole walk, whatever the summary, a page or the size left of it in the reply;
- it is outside the size the reply is held to, so everything else in the reply, the rows withheld and the
  `budget` that names them included, is what the handler answered before this step, byte for byte;
- a call that is refused, and one answered `arrived: false`, has returned before it: neither holds the field,
  and neither pays for the reading.

On a design with no open increment `checks` answers nothing and the reply is as it was.

**The field's shape is `tools`'**, in the handler's file: `count`, `items` and `records_in_radius`, and no
other member. Each increment is named by the function of `increment.rs` that names one in `change_touches`
(`named`), opened to the rest of the crate, so the two fields cannot come to name an increment differently.

Designed on 2026-12-16 and built on 2026-12-17: the field has no fourth member and the handler no sentence. As
the step first built it on 2026-12-16, the handler also wrote `links_not_read`, one sentence, when `checks`
said that the records at the walk's last depth were more than 10,000 and were not read, and the file did not
compile if `graph`'s `LIST_LIMIT` was another number. `checks` now reads from the increments' side and has no
such answer ([detailed design 7](07-checks.md), "The open increments a change's radius reaches"), so the
member, the function that made the sentence, the test of its words and the assertion on `LIST_LIMIT` are
removed. The row of `added.json` names the field and not its members, and did not change.

**A failure of the reading fails the call**, as a failed read of the walk does: the handler answers a
failure in the store's words.

**What it means for the tests that set flo2-core beside reflow2:**

- `reflow2_propagate.rs` passes flo2-core's replies through `without_added` at the place where it masks the
  design's id. None of the five designs in `captured/propagate_from.json` holds an open increment (one holds an
  epoch that arrived), so no reply it compares holds the field, which the test holds by count: 54 replies, the
  field on none, each compared with reflow2's whole. The pass-through is what keeps the comparison standing
  when a design with an open increment is captured.
- `added_one_place.rs` holds that no reply reflow2 gave for the tool holds a field of that name, and fails a
  tool with no captured reply. Its reader knew a reply by the `tool` and `reply` it finds together.
  `captured/propagate_from.json` holds its 59 calls as `label`, `args` and `reply` or `refused`, and names the
  tool only in the file's name, so the reader found no reply of `propagate_from` anywhere under `captured/`.
  The reader now also takes a `reply` with no `tool` beside it, in a file named for a kept tool, as a reply
  of that tool: 54 of them, and none holds `increments_reached` at its top.
- No comparison script in `tools/` compares `propagate_from` today, so none changes. One that comes to call it
  without reading `added.json` fails in `added_one_place.rs`, as for any tool with an added field.

**Its tests.** `crates/tools/tests/propagate_increments.rs` reads the worked example out of interface 10,
makes its five writes on the design `plan_epoch`'s example left, asks its seven calls and compares each
`increments_reached` with the one written there; and it holds that the same first call on the design before
any increment was planned holds no such field. It holds what the order above promises by asking 52 calls
twice, on the example's design and on the same design with both increments read `arrived`: the second reply
holds no field, and the first with its field taken off is the second, field for field, with the summary, the
whole radius, a page from an `offset` and replies held to small sizes among them. It holds that each of those
shapes holds the same field for the same seeds. And it holds the other cases a client meets through the
handler: each refusal and `arrived: false`, with no field; a change carried on from another design; a record
and a file at the depth a walk was held to; and a name that was cut. The reading itself is tested in `checks`,
on stand-ins (detailed design 7).

What follows was designed on 2026-12-16 with the reading from the increments' side, and built with it.

- **Beside the handler one test is left, of the field's shape**: its members are exactly `count`, `items` and
  `records_in_radius`, for a radius of one record and of 10,003, and `items` is empty when none is reached.
  There was a second, which read the sentence of `links_not_read` out of interface 10 and held the handler's
  words to it; it went with the sentence.
- **`propagate_increments.rs` keeps every case.** The worked example of interface 10 is the same five writes,
  the same seven calls and the same seven fields: no call of it ever held the member removed, so a client
  sees the example unchanged. The record and the file at the depth a walk was held to name their increment as
  before. One thing is added: no reply of the 52 calls of every shape holds a member of the field beside the
  three.
- **A reading that fails is made to fail on both sides of the handler** (since 2026-12-27; when this was built no
  test of `tools` could, for the handler took a view of a real store). `checks` holds, on a stand-in, that a failed
  read of any kind fails the walk and the reading (`crates/checks/tests/runs_on_stand_ins.rs`), and `tools` holds, on
  its own, that a walk or a reading that fails is the answer of the call (`crates/tools/tests/alone/`). A walk too
  large to be read was the second thing not tested through the handler, and is no longer a case.
- **The timing run** (`crates/host/tests/tool_timing.rs`) keeps its made-up design, which holds 19 open
  increments that nothing is scheduled for, and its four timed walks: the run's own call, and three from a
  release, whole and cut at two links and at three. They are timed before the change and after. It has a
  second test, which gives the same design five open increments of 40 scheduled items each, then one more of
  2,000 that no walk reaches, read as arrived and then open, and times three walks on each. What the tool
  reads from the store (`crates/host/tests/reads_do_not_grow.rs`) is counted again, with a walk added that
  reads a plan to its end. Detailed design 7 has the figures ("What the reading cost while it kept nothing",
  and since the ids are kept, "What it costs in time, with the ids kept").

### A second added field on a read: `what_next`'s `current_increment`

Built on 2026-12-16, with the sixth step of the same increment. `what_next`'s reply holds, before its ranked
decisions, the current increment and what is scheduled for it and not yet delivered, in one field,
`current_increment` ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`what_next`:
the reply field `current_increment`"). It is the second addition to a tool that reads, and the first that needs a
word of the session.

**It is held as `increments_reached` is**: one row of `fields` in `crates/tools/tests/shared/added.json`
(`what_next`, `current_increment`, and why), and one row of the table "The additions" of interface 10. It adds no
argument, so `ADDED` holds no row for it, and the tool's entry in the served list is reflow2's, its description and
`limit`'s included. The test of the list needed nothing changed: it holds an entry to reflow2's, and this step moved
none.

**What the handler is handed.** A handler is handed its arguments, the design's identity, the kept results, the text
index, the size allowed, whether it may open a file, the day, the way the caller came, and a part of the session
(`Given`, `Session`). Before this step nothing of that said which increment the session is working on: `working_on`
is taken out of a write's arguments by `callpath`'s stage 2, kept in the connection's memory, and read by
`after_a_write`, which stage 12 asks for a write. Three small things were added, and no "may use" list changed:

- the part of the session a handler is handed holds one fact more, the increment the session holds for this design,
  if it holds one (`Session`'s `working_on`, beside the seat). It is handed to every handler, as the seat is, and
  `what_next`'s is the one that reads it;
- `increment.rs` offers what `Held` holds of it, the id the session said (`Held::said`), since `callpath` keeps a
  `Held` and does not look inside;
- `callpath` reads it from the connection's memory when it makes the caller's facts for the handler, and changes
  nothing there ([detailed design 12](12-callpath.md), "What a handler is handed of the session's increment").

**The handler makes the field last.** `on_checks/what_next.rs` asks `checks` for the bands and makes reflow2's reply
from them, as before. Then it asks `checks` what is next in the current increment, with the view, the increment the
session holds and `limit` ([detailed design 7](07-checks.md), "What is next in the current increment"), and when the
answer is not nothing it puts the field at the top level of the reply. Three things follow:

- the bands are made first and are not touched, so the reply with the field taken off is what the handler answered
  before this step, field for field, at every `limit`;
- a reply is a map ordered by name, and `current_increment` comes before each of reflow2's nine names, so it is the
  first member of the reply as written. A test holds that against the text of a reply, so a change to how a map is
  kept or written, which would move it, fails; a unit test holds the name against each of the nine;
- a call the argument check refuses never reaches the handler, and holds nothing.

On a design with no open increment `checks` answers nothing and the reply is as it was, unless the session holds an
increment, which is then no longer open: `checks` answers what it reads now, and the field holds `no_longer` and
`none_because` and nothing else, as a write's `increment` does on such a design.

**The field's shape and its sentences are `tools`'**, in the handler's file: the increment's `epoch_id`, `name` and
`name_cut`, made by the function of `increment.rs` that names an increment in `change_touches` and in
`increments_reached` (`named`); `by`, in the two words a write's `increment` uses; the five counts; `items`; and
`needs_in_a_circle`. `none_because` and `no_longer` are the sentences a write's `increment` says, each made by the
same function of `increment.rs` (`none_because`, `no_longer`), opened to the rest of the crate, so the two fields
cannot come to say either differently. `no_longer` is put on in every shape of the field when `checks` answers that
the id the session holds is not an open increment; the handler changes nothing of the session, so it is said on
every read until the session's next write, whose stage 12 says it once and lets the id go. An item's `name` is left
out when `checks` answers none for it. The sentence about a circle is new, and the test that no served text names a
tool that is not served reads it: it names `delete_edge`, which is served. A unit test reads both sentences out of
interface 10 and holds the handler's words to them; one holds `no_longer` in each shape, beside the increment worked
out, beside `none_because` with open increments and with none, to the write's function; and one holds an item with
no name to its id and its type.

**`limit` is read once.** The handler reads `limit` as before, 4 when it is left out, and hands the one number to
the bands and to the reading. It reads no `budget_chars`: the tool declares none, so `callpath` hands none.

**A failure of the reading fails the call**, as a failed read of the bands does: the handler answers a failure in
the store's words.

**What it means for the tests that set flo2-core beside reflow2:**

- `reflow2_next.rs` sets 26 replies of `what_next` beside the ones in `captured/next_and_questions.json` and
  compares each whole. None of that file's six designs holds an open increment (the one that holds an epoch holds
  one that arrived), so no reply it compares holds the field, which the test holds by count. It passes flo2-core's
  replies through `without_added` all the same, as `reflow2_propagate.rs` does: the pass-through is what keeps the
  comparison standing when a design with an open increment is captured.
- `added_one_place.rs` holds that no reply reflow2 gave for the tool holds a field of that name. Its reader finds
  these replies as it stood: each call in that file names its tool beside its reply. The 26 are held by count, as
  the other tools' are.
- `tools/compare-next.py` compares `what_next` on real designs, and `added_one_place.rs` holds every such script to
  reading `added.json`. The script's side of flo2-core is an example that asks `checks`' own function for the bands,
  which this step did not change, so its answers hold no field and its counts stand; the script reads the list and
  takes the listed fields off all the same, so that it stays right if the example comes to ask the handler. So the
  comparison on real designs does not make the field today.

**Its tests.** `crates/tools/tests/what_next_increment.rs` (7 tests) reads the worked example out of interface 10,
makes its eight calls on the design `plan_epoch`'s example left, and compares each `current_increment` with the one
written there, and the field the example gives once another session marked the named increment as arrived; the
session's word is handed as `callpath` hands it, since these tests call a handler as the call path calls it and not
through it. It holds what the order above promises, by asking the same calls on the example's design, with three
decisions for the bands to hold, and on the same design with its increments read `arrived`: the second reply holds
no field, and the first with its field taken off is the second, at `limit` left out, 0, 1, 2 and 10. It holds that
the field is first in the text of a reply, that the list follows `limit` with the counts whole, and the cases of
interface 10's table that a client meets through the handler: the session's increment; one that is no longer open,
said on every read in the sentence the next write says, and by no read after that write; a design with no open
increment, where a session that holds such an increment is answered with the two sentences and nothing else, and its
reply with the field taken off is, to the letter, the reply of a session that said nothing; none current; a refusal;
a circle; a name that was cut; and a record whose name is blank, listed with no `name` (one that holds no name at
all is held by `checks`' test on a stand-in and by the handler's unit test, since only an import brings one into a
store and only `exchange` opens an import). The reading itself is tested in `checks`, on stand-ins (detailed design
7). That what a session says on a write reaches `what_next` on the same connection and on no other, and that the
read leaves the session as it was, is `host`'s to hold, through the call path (detailed design 12).

What changed in tests already there: `reads_do_not_grow.rs` counts `what_next` on a design that holds an open
increment, so its count rose by what the reading reads, 59 stored items, the same at both sizes; and the timing
run's made-up design was given an open increment with unfinished items that need each other, so that it times the
reading at work. The figures are in detailed design 7.

### An argument on the tools that accept, a member of `increment`, and a third added field on a read

Built on 2026-12-17, with the seventh step of the increment "increments have teeth": the act of accepting names the
increment the work goes to ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, from
"`set_requirement_status`: the argument `scheduled_for`" on). It is three things in `tools`, each held as the
additions before it are.

**The argument `scheduled_for`** is four rows of `ADDED`: `set_requirement_status`, `add_requirement`,
`set_decision_status` and `add_decision`, each with the one description, held in one constant so the four cannot
come to differ. The test of the list holds each row as it holds `steps`: reflow2's entry holds no argument and no
alias of that name (read on 2026-12-17: none of the 74 entries holds `scheduled_for`), it is optional, and nothing
else in the entry moved. The four tools' settling declarations are reflow2's, unchanged.

**The handlers.** `on_kinds/requirement.rs` and `on_kinds/decision.rs` take the argument out of the arguments by its
name before reflow2's arguments type reads them, as `plan_epoch`'s handler takes `steps`: that type refuses a name
it does not know. One small function does the taking for the four (`on_kinds/scheduled_for.rs`): nothing for left
out, null, empty or spaces only, and otherwise the id with the spaces around it taken off. Then the handler runs the
unit of `kinds` as before. When an id was sent and the unit answered, it asks `kinds` to schedule the record
(`kinds::typed_links::schedule::schedule_accepted`; [detailed design 6](06-kinds.md), "Accepting into an increment")
in the same batch, and answers the unit's reply untouched. A refusal from that ask is the call's refusal, and
`callpath` discards the batch, so the accept is not written. The reply holds nothing new: what the call scheduled
shows in the field `increment`, where `touched` or `also_touched` names the increment. The same function hands the
refusal on (`place`), so the four handlers each add two lines.

**The member `accepted_unscheduled` of `increment`** is put in by `on_planning/after_a_write.rs`, the function
stage 12 asks, and made in `unscheduled.rs`, the one file that holds the shape of an item and every sentence of this
step. Its arguments and its answer are as they were, so `callpath` changes nothing
([detailed design 12](12-callpath.md) says what the stage reads now). It needs no row of either list beside the
tests: it is inside the field `increment`, which is listed, as `change_touches` is. After the field's other members
are made, on a design with an open increment and a list of changes that was read:

1. From the list, with no read: each Requirement and each Decision the commit made, or whose `status` it changed
   (`RecordCreated`, and `RecordChanged` with `status` among the names that changed). The list names only what
   really changed, so a status sent again as it stands is not among them.
2. Of those, with no read: one the list shows scheduled in the same commit for an open increment (`LinkCreated`,
   SCHEDULED_FOR, from the record to one of the open increments in hand) is set aside. That is every record a call
   placed with `scheduled_for`.
3. For the rest, `checks` is asked which are accepted and scheduled for nothing
   (`planning::unscheduled::unscheduled_among`; [detailed design 15](15-planning.md), "What is accepted and
   scheduled for nothing"), with the open increments the stage already read. `checks` reads each record once, and
   passes over one that does not read `accepted` or is a decision that is not an idea.
4. When the answer is not empty the member is put in: `count`, the first ten `items`, `not_shown` when above zero,
   the open increments as `named` names them (the function that names an increment in `change_touches`), the first
   ten in order of id, with `open_not_shown` when above zero, and `ask`, the one sentence, a constant.

Nothing of the session is read or changed for it: `Held` is as it was, and the count of writes outside the
increments goes on as before. A failure of the reading is the stage's failure, said in `not_read`. On a list that
was not read (`import_graph`, more than 10,000 changes) the member is not made.

**The member `sooner` of `increment`** (built 2026-12-30; interface 10, section 11, "Every write: what `increment` says of
work that is moved sooner") is put in by the same function and made in `on_planning/sooner.rs`, which holds its shape and
its two sentences. For it the function is handed one thing more, the design as the write found it (`before`): an order is
moved only against the order there was. `planning` compares the two and answers (`planning::sooner::sooner`). A caller
that has no such view hands none, and the member is not made. A failure of the reading is the stage's failure, said in
`not_read`. Its tests are `crates/host/tests/work_is_moved_sooner.rs`, through the program's own stages.

**The refusal of a session that goes on from a finished increment** (built 2026-12-30; interface 10, section 11, "Every
write: the argument `working_on`") is made in `on_planning/leaving.rs`, which holds its words and asks `planning`
(`planning::leaving::left_unmarked`). `callpath` asks for it through `increment::refused`, before the commit, with what the
session holds. `Held` keeps one thing more for it: the increment a session said last and then cleared, until it says one
again. A build without `planning` refuses nothing. A failure of the reading fails the call, and nothing is written.

**The field `accepted_unscheduled` on `loop_status` and `graph_report`** is two rows of `fields` in
`crates/tools/tests/shared/added.json`, and two rows of the table "The additions". Each handler makes reflow2's
reply and holds it to its size as before. Then, when reflow2's reading counted an open increment
(`open_increments.open` above zero), it asks `planning::unscheduled::accepted_unscheduled` and puts the field
at the top level, after the reply is held to its size and outside that size, as `propagate_from`'s handler puts
`increments_reached`. On a design with no open increment the handler asks nothing. `loop_status` hands it what is
left of the call's time and shows ten; `graph_report` hands it no limit of time, and shows ten, or every one when
`include_open_increments` is true. `graph_report` in its `markdown` form answers reflow2's document and asks
nothing. A read that fails fails the call, as a failed read of the open increments does. The field's shape and its
two sentences are in the file the member is made in (`unscheduled.rs`, `on_a_report`), so the two replies and a
write's member cannot come to name a record differently.

**What it means for the tests that set flo2-core beside reflow2:**

- The tests that compare `loop_status` and `graph_report` with reflow2's captured replies (`reflow2_loop_status.rs`,
  `reflow2_graph_report.rs`) pass flo2-core's replies through `without_added`, as `reflow2_next.rs` does for
  `what_next`. A captured design that holds an open increment now answers with the field, and it is taken off before
  the two are set side by side. Each test counts the replies that held the field, by the captured design they were
  made on, so a run in which none held it is not taken for a comparison.
- `added_one_place.rs` holds that no reply reflow2 gave for either tool holds a field of that name. Its reader finds
  30 captured replies of `loop_status` in `loop_status.json` and 36 of `graph_report` in `graph_report.json`, and
  holds each by count. No count the test held before moved.
- The four accepting tools get no added reply field, so that test asks no captured reply of them. That matters: no
  file under `tests/captured/` holds a reply of `set_requirement_status` or of `add_requirement` (read on
  2026-12-17), and a field on their replies would have had nothing to be held against.
- A refusal of an argument a tool does not take lists every argument the tool takes, so on the four tools it now
  names `scheduled_for`. The tests that set such a refusal beside reflow2's say reflow2's list as flo2-core says it,
  from the table of what is added: the one function that does so for `working_on` (`with_what_every_write_takes`, in
  `tests/shared/replay.rs`) now also puts in a tool's own rows of `ADDED`.
- `tools/compare-loop.py` and `tools/compare-graph.py` read `added.json` and take the listed fields off flo2-core's
  reply before it is set beside reflow2's, as `tools/compare-next.py` does, which `added_one_place.rs` holds every
  such script to. `tools/compare-served.py` asks the program itself and takes a tool's own listed fields off with
  the ones every write holds.

**Its tests.** `crates/tools/tests/accepting_names_the_increment.rs`, thirteen tests, each call made as the call
path makes it. It reads the worked example out of interface 10, makes its ten calls on the design `plan_epoch`'s
example left, with one Contributor more, and compares each `increment`, the refusal and each `accepted_unscheduled`
with the one written there; then what the document says under the example: the idea drawn to the requirement it
became, and the same calls on the design with its increment marked arrived. It holds that a call which names no
increment is never refused for it: each of the four tools, at every status a requirement and a decision may hold,
with the argument left out, null, empty and spaces only, on a design with an open increment and on one with none, is
answered with a reply, the four replies are the same bytes, the four designs export the same, and nothing is
scheduled. The one member left out of that comparison is `index_rebuilt`, the note a reply holds when the text index
was built again: whether the call or the worker that follows every commit built it first is a matter of timing, so
two designs made by the same calls can say it on different replies. It holds each of the four tools scheduling what
it accepts in the same call; that a design written with `scheduled_for` and one written by the same accepts each
followed by a `schedule_for` item export the same; each refusal in the words of interface 10's table, on each of the
four tools, with the export left as it was; the second claim of choice 74; a write asked once, by each of the four
tools, and not again when the status is sent as it stands or by a later write; a record moved away and accepted
again, asked again; a decision that is a choice and one with no kind, asked nothing; an accept through `create_node`
and through `create_nodes`, asked in the same words and placed by the typed accept, by `plan_epoch` with `steps` and
by a `schedule_for` item; `loop_status` and `graph_report` listing the first ten of twelve, whole and scoped, at a
small `budget_chars`, `graph_report` listing every one with `include_open_increments`, the `markdown` form holding
nothing of it, and `loop_status` with no time left saying `not_computed`; that the field moves neither `clean` nor
`next`; and a design with no open increment holding no field on either report in any form. Each sentence is read out
of interface 10. The unit tests hold the taking of the argument (`on_kinds/scheduled_for.rs`, one), and the
sentences against interface 10, the reading of the list of changes and the member's shape (`unscheduled.rs`, three).
The test that no served text names a tool that is not served reads the new sentences: they name
`set_requirement_status`, `set_decision_status`, `loop_status`, `graph_report`, `plan_epoch` and `draw_edges`, all
served; `kinds`' refusal for a record of another type names a `schedule_for` item of `draw_edges`, and that one
naming is listed as allowed. Through the call path, `host`'s tests hold the rest (detailed design 12).

What changed in tests already there: the timing run's made-up design (`crates/host/tests/tool_timing.rs`) is given
100 accepted requirements and 25 accepted ideas that nothing carries, so that `loop_status` and `graph_report` are
timed with the reading at work, and the run times two calls more: `loop_status` asked again, and
`set_requirement_status` accepting a requirement with no increment named. It prints how many records are accepted
and scheduled for nothing, 143 on that design. Measured on 2026-12-17, `loop_status` asked again takes about 0.015 s
more than before the step, `graph_report` about 0.02 s and the accepting write 0.002 s (detailed design 7 has the
table). `reads_do_not_grow.rs` makes three accepts more (detailed design 12 has what they read).

### An argument on `export_graph` that asks for two more times

Built on 2026-12-17, with the first step of the increment "a change leaves something owed"
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11,
"`export_graph`: the argument `words_and_answer_stamps`"). It is one row of `ADDED`, held as the rows before it
are: a boolean reflow2's captured entry does not hold, optional, its words ending with the sentence that marks an
addition. The handler in `on_exchange.rs` reads it by name, as it reads `stamps`, and there is no type to decode:
with `stamps` and the argument both true it asks `exchange` for the export that also carries the two times
([detailed design 8](08-exchange.md), section 3), and otherwise for the export as it was. Given without `stamps`
the argument does nothing, as `overwrite` and `accept_divergence` do nothing without `path`. No reply field is
added, so `added.json` holds no row for it, and the tests that set a reply of `export_graph` beside reflow2's
send no such argument and compare as before.

**Since step 4 (2026-12-18), the reply holds one field when the times are not carried.** An export that does not
carry the two times says how many items stand unanswered that its file cannot say, in `unanswered_left_out`
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11). It is a row of `added.json`, so
the comparisons take it off by name; reflow2's replies they hold are of designs with nothing unanswered, where it is
absent anyway. The handler asks `unanswered::left_out_of_an_export` before it answers, inside the handler, and puts
the field on the document when the reply is the document and on the receipt when a file is written; the file itself
never holds it.

### An argument that asks who wrote a record and its links last

Built on 2027-01-01 ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`get_node`: the argument
`last_written`"). Two rows of `ADDED`, on `get_node` and `export_graph`. `get_node` puts the member on once the reply is fitted to its
budget (`answered` in `on_graph.rs`), on the record and on the links still shown, and reads only then, so a reply that was not
asked for it is what it was and costs what it did. Both put nothing of their own together: the words are `kinds`'
(`common/last_written.rs`), the file is `exchange`'s. Rejected: *showing it on every read*, which names people in every reply; *a tool
of its own*, against the owner's word that the tools stop at 76.

### An argument that asks for the design in another language

Built on 2027-01-01 ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`export_graph`: the argument
`format`"). One row of `ADDED`. `export_graph` refuses what belongs to the JSON document alone and hands the call to `on_sysml.rs`,
which asks `sysml` through the trait `Translates` and gives the text or writes it; the file is written by `on_exchange.rs`, which
stays the only file of `tools` that touches one. In a build without `sysml`, `without_sysml.rs` stands in its place and refuses.
Rejected: *a tool of its own*, against the owner's word that the tools stop at 76.

### What stands unanswered, in three replies

Designed and built on 2026-12-18, with step 4 of the increment "a change leaves something owed"
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`detect_gaps` and `loop_status`:
the reply field `unanswered`" and "`export_graph`: the reply field `unanswered_left_out`"). Three reply fields, each
a row of `added.json` and named in the table "The additions" (a tool has one row there), made in one file of
`tools`, `unanswered.rs`, from `checks`' one reading of the whole design, `unanswered_in_design`, which `views`
keeps for one commit. Each is read inside the handler of the tool that answers it, so nothing of the call path
changed and every read is counted with the handler's.

**`detect_gaps` and `loop_status`.** Each handler makes reflow2's reply and holds it to its size as before, then
asks `unanswered::on_a_report` and puts the field on: `detect_gaps` with the region of its scope when one is given,
`loop_status` last, with what is left of the call's time. A source's row is made by the function that makes a
write's row in `left_unanswered.rs`, so a row carries the ids of the two answers in words and reads the same in all
three replies. Five sources are listed at most, each with its first five items, and the field takes at most a
quarter of `budget_chars`, its sources cut last first until it fits; the counts are whole. On `loop_status` `clean`
is false while the field is there (since 2026-12-24). When nothing stands unanswered the field is absent, so the
reply is reflow2's.

**What reads the field next.** No skill text and no session-end reminder is served yet: the skill texts come in
build 6, and the reminder is not carried (detailed design 7, choice C4). The skill texts that will read it are named
in interface 10.

Its tests: `crates/tools/tests/what_stands_unanswered.rs`, nine tests through the served tools, on a design in a
store on disk when built with the `rocksdb` feature: the worked example of interface 10 read out of the document,
field for field; each field there while something stands unanswered and gone when nothing does; an answer in words
given with a row's ids clearing it; `clean` false while the field is there; the export's count without the times, on
the document and on the receipt of a file written, and none with them; a link drawn behind a source whose words did
not change, absent from the write's own field and listed by the gap list; the cut to a quarter of `budget_chars`; a
scoped list; and a loop reading out of time. The unit test of `unanswered.rs` holds its four sentences to interface
10's words.

### What a link covers, and what a check did not show

Built on 2026-12-23 ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11;
[detailed design 7](07-checks.md), "What a link covers"). Three reply fields and three arguments, each a row of `added.json`
and, for an argument, of `list::ADDED`; the fields' shapes and sentences are in one file, `delivery_standing.rs`.

`delivery_standing` is put on by the handlers of the five reports that say what is delivered, after the reply is made and
held to its size, as `unanswered` is. On `detect_gaps`, where the question is asked from, it lists as many rows as a
quarter of `budget_chars` holds, and five of each on the others; `arrival_delta` lists every one of its moment. Rows are
taken off the longest list first and every count stays whole.

`coverage_not_said` is put on by the four handlers that draw a SATISFIES link, from the links they answer with, so nothing
is read again but whether the far end is a requirement. It is not a stage of the call path: what a call reads there is held
to the records it wrote (interface 7, rule 10), and a call may draw many links and write no record. `still_does_not_show`
is what the verification unit answers, put on by its two handlers.

`acknowledge_gaps` names in `recorded_answers` an acknowledgement that says several functions are all of a requirement.

### How a design stands to the others

Built on 2026-12-27 ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`loop_status`: the
reply field `stands_to_others`"). `loop_status` and `open_questions` are handed, beside the view, what the designs the call may
read say of one another (`Handler::ReadsPlaced`), or nothing; which are read, and what is made of their pins, is `hub`'s
(detailed design 9). `loop_status` puts reflow2's `members_unlinked` and its lines on the reply before it is held to its size, as
reflow2 does, leaving out a pin whose question another design has answered; then the lines of `next`; and, last, the field.
`acknowledge_gaps` names in `recorded_answers` an acknowledgement that says a design belongs to nothing: one given under the id
made from an id among its own `affected_ids`. Another says that no part here is a design that is a part of this one (2026-12-28).

### What is open now

Built on 2026-12-28 ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`loop_status`: the
reply field `open_now`"). The handler makes the row of the design it runs on from `checks`' reading, with what is left of the
call's time; where the call is of a hub itself, the rows are made of what `hub` read before the handler ran, the hub's own
among them, and nothing is read twice. How long ago something last moved is worked out here, from the day the call arrived.

**Why one table, and beside every design's reply.** First each design's own reply was to hold its row. Tried on 34 designs of
real size on 28 December 2026, the reply of every design had room for no field of any of them. So the hub's reply holds the
table, the members' hold nothing, and `callpath` takes it out of the hub's part to stand beside them all.

### The page of a hub

Built on 2026-12-28 ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`graph_report`: the
argument `page`"). `graph_report`'s handler is of a kind of its own (`Handler::ReadsPictured`): it is handed, beside the view, a
function that reads the picture (detailed design 9) when it is called. It looks at the arguments and at the file that is at the
path first, so a call that will be refused reads no design.

- **An argument and not a tool.** The owner's word is that further tools are kept to a minimum, and the page is a report on a
  design in another form, as Markdown is.
- **The designs' words are data to the end.** They stand in one block of JSON in which every `<` is written as its number, so
  none can end the block; the template puts each on the page as text and never as markup, and tells the browser to load nothing
  from anywhere. A unit test holds the template to all three.
- **The data and the drawing are two things in one file**, so that a program with a better drawing can take the data over and
  there is one page and not two. The rows are in the data; where a line runs is the drawing's own.
- **How a design stands is `loop_status`' own counts** (2026-12-29), asked for as `standing` in `lists`, and never worked out here a
  second time. They go on the page with no names, since a name would show what `leave_out` holds back.
- **How the lines run.** A line drawn straight from one design to another two rows below goes behind the cards between and reads
  as if it ended there. So none crosses a card: a line leaves its design into the space below its row, and one with rows to pass
  goes down beside them. What one design says of several in the same way shares a line. On a phone there is no room for lines,
  and each card says in words what it is a part of and what uses it, which it does at every width.

### Whether a carrier is overdue

Designed and built on 2026-12-18, with step 6 of the increment "a change leaves something owed"
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`loop_status`: the reply field
`carriers_overdue`"). One reply field, a row of `added.json` and named in the row of `loop_status` in the table "The
additions", made in one file of `tools`, `carriers.rs`.

**The mark is `graph`'s, the names are `tools`'.** `reconcile_artifacts` and `reconcile_verification` each tell
their batch, once the comparison's records are written and before the reply is made, that the run of the tool's
own name ran (`graph::Batch::mark_ran`; [interface 3](../interfaces/03-read-view-and-write-batch.md), rule 14),
but only for a complete, recording run, `record_events` and `exhaustive` both true (settled in the step's review on
2026-12-18): a look writes nothing of the design and a partial sweep covers only what it was handed, so neither
carried the build's state back, and neither marks. The commit writes the mark in `meta`, with the count of records
each type's commits have made, which `graph` keeps from every commit's list of changes; a complete recording run
that wrote nothing else commits for its mark, with an empty list. A refused run returns before it, and its batch
is let go of. `graph` names neither the runs nor the type counted: the names
are the tools', and the type counted, `ChangeEvent`, is named by `carriers.rs`.

**The reading.** `loop_status` reads `graph::View::runs` from its view, one stored item, and for each of the two
the change records made since the commit it ran at; for one that never ran here, one count of the change records
the design holds (`count_records`), made once for both. Past 10 a carrier is overdue. The field is put on last,
after `unanswered`, outside `budget_chars`, and is absent when neither is overdue. Its two sentences are constants
of `carriers.rs`, held to interface 10's words by its unit test.

**Choices.** (1) A field of its own, not a member of step 4's `unanswered`: what it says is not about a source, and
a member there would make `unanswered` present on a design where nothing stands unanswered. (2) A carrier that
never ran is overdue only once more than 10 change records are held in all, so a new design is not told to run a
comparison before anything has changed. (3) The count is of change records made, from the commits' lists, and not
of those held: one deleted since still counts, and none is read to count it. (4) An import clears the marks, since
the files and checks of what it brought were not compared here; the marks are not in the export file, so an export
neither carries nor brings them. (5) The mark is written by the commit, after the run's own records, so the change
records a run records itself are not counted against it.

Its tests: `crates/tools/tests/carriers_overdue.rs`, seven tests through the served tools, on a design in a store on
disk when built with the `rocksdb` feature: the worked example of interface 10 read out of the document, field for
field; a carrier that never ran, overdue at 11 change records held and not at 10; each carrier marking a complete,
recording run, an empty one included, and a look, a partial sweep and a refused run not; overdue past 10 change
records made since a run and not at 10, a run clearing only its own row; `clean` false while the field is there; no
open question, which is then not called an all-clear; and an import clearing the marks. The unit test of
`carriers.rs` holds its two sentences and its limit to interface 10's words, and the tests of `graph`'s `runs.rs`
the marks.

### Who acted, beside a writer shown

Designed and built on 2026-12-21, with step 7 of build 7: flo2-core's side of the template item the owner chose on
2026-12-17, "who acted is always said" ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section
11, "Beside a writer shown: the member `who_acted`"). One member, a row of the list `beside_a_writer` of
`added.json` and of the table "The additions beside a writer shown", made in one file of `tools`, `who_acted.rs`,
from what `kinds` reads.

**The reading is `kinds`', the placing `tools`'.** `kinds::common::who_acted` knows where reflow2 records the agent
of an act, the roles of an author link and a question's answer, as `owners_word` knows the roles: for each role of an
author link whose list of agents is empty, and for an answer shown with no `answered_via`, it names the field, with
"unknown agent", unless the writer is itself a Contributor of kind `automated_agent`. `who_acted.rs` puts that beside
reflow2's fields wherever a handler shows a writer: the link replies (`authored_by`, `create_edge`, `create_edges`,
`draw_edges`), the record replies of a question (`get_node`, `scan_nodes` in full, `create_node`, `create_nodes`,
`replace_text`), and the answer field by field (`ask_question`, `answer_question`, `open_questions`). `get_node`'s
rows of links are made in `links.rs`, which puts the member on the row itself, reading the contributor from the
record it already holds at either end.

**Outside the budget.** The member is never counted against a reply's budget: `links.rs` measures each row without
it, `get_node`, `draw_edges` and `open_questions` take it off the rows before the reply is bounded and put it back
on the rows still shown, by a key no bound cuts (a link's type and ends, an item's place, a question's id), and
`scan_nodes` puts it on a record after the record is measured. So the paging and budget fields stay reflow2's.

**Choices.** (1) One member with the names of reflow2's empty fields as its keys, not one string: an author link may
carry two roles, one with its agent named and one without, and the member must say which. (2) Only where reflow2
keeps an agent beside a person: a record's `created_by`, `confirmed_by` and `claimed_by` name a party with no agent
field beside them, so nothing is said there until the third stage stores an agent on every write. (3) Not on the
rows of decisions marked for an approver: reflow2's own `acted_through_note` already says "no agent known" there,
and a second member saying the same would be noise. (4) Not on an export, which is the design as stored. (5) Read on
each reply and never stored, so the files stay equal to reflow2's until acceptance, as the owner chose. (6) Outside
every budget, as every field flo2-core adds is: a budget that counted it would show fewer rows than reflow2 shows,
and change reflow2's own paging fields.

Its tests: `crates/tools/tests/who_acted.rs`, seven tests that call each of the twelve tools as the call path does;
`crates/tools/tests/added_one_place.rs`, four tests holding the list to the interface and to reflow2's captured
replies; the unit tests of `kinds::common::who_acted`; and, over HTTP behind the trusted gateway,
`crates/host/tests/over_http.rs`,
`behind_the_gateway_the_agent_it_names_is_taken_for_every_write_and_a_write_naming_none_is_not_refused`.

### Checking a call's arguments

reflow2's check, kept: a walker over the arguments as sent, against the tool's arguments in the form they are
checked, which is the served form with each argument's accepted aliases still in it. It checks the fifteen
keywords reflow2's schemas use, lists every fault in one answer, names the nearest legal name for an unknown one,
and words the answer in reflow2's template ("`{tool}` was refused before it ran: its arguments do not fit its
published input schema, so nothing was read or written ..."). A build test fails on any keyword the walker does
not check, as reflow2's does.

When nothing is at fault, the arguments are decoded into the tool's arguments type: aliases taken, a `null`
meaning "unset" where reflow2's arguments say so. A decode that fails after a check that passed is a fault in the
program, worded as reflow2 words it.

### Running a handler

A handler is handed what interface 7 lists: its decoded arguments; a read view or a write batch; the caller's
facts; the size allowed for the reply; and, for the four tools of `hub`, the finder (built on 2026-12-22, build 8,
step 1: those tools have a handler of their own kind, `Handler::ReadsAcross` or `Handler::WritesAcross`, handed the
finder last, whose found designs are read views); and, for `propagate_from` on a hub, its walk and what that was
carried into (built on 2026-12-22, build 8, step 4: `Handler::ReadsCarried`, with nothing by which to reach a design;
[detailed design 9](09-hub.md), "Carrying a change's spread into other members"). What the view, the batch, the kept
results and the text index are is said by the open design (`tools::served::Opened`, which `Assembled` answers; since
2026-12-26), so that `callpath` is tested with tools and a design of its tests' own. It answers one of four:

| Answer | Carries | Shown to the client as (reflow2 0.105.0, read from the source) |
|---|---|---|
| A reply | the data, its sentence, and the hints it offers, as data | the reply |
| A refusal | the tool's own words | a protocol error of the kind "bad arguments", as every refusal of a kept tool is in reflow2 |
| Bad arguments | the arguments passed the check and still make no sense together | the same |
| A failure | what failed below | a protocol error of the kind "internal failure" |

A write that settles intent with no approver, on a tool that records it with a note, is a reply carrying the note,
not a refusal (detailed design 6).

**Every handler holds one view or one batch for the whole call.** In reflow2 four handlers hold the design more
than once in one call: `external_dependency` (a read, then the network, then a write), `review_relations` (a
read and a file, then a write), `record_finding` (two writes) and `upstream_status` (two reads around the
network). Here none reads the network, and none opens a file (interface 8, rule 1; choice K5), so each becomes one hold:
the file `review_relations` reads there is looked at by `callpath`, before the batch. The two
of `hub` look at a pinned design inside it, through the finder, which on a person's own machine reads its export; the
declaration, whose batch keeps other writers of its design waiting, waits for the other design at most five seconds (built 2026-12-22, build 8, step 2; detailed
design 9, section 3). On a hub `propagate_from`'s walk is made on a view of its own, before the handler's: its design
is let go while the walk is carried into others.

**A handler calls no other handler** (interface 7, rule 6). Where reflow2's does, the shared work is asked of the
module below: `open_questions` with nothing to list asks `checks` for the loop's state, as `loop_status` does;
`add_change_event` with checksums asks `kinds` (choice K6), not `set_artifact_checksums`' handler.

**Nothing is undone by hand.** reflow2's `add_requirement`, `add_capability` and `add_decision` delete the record
they wrote when a later check refuses. Here the near-match check runs before the write (choice K2), and a refusal
discards the batch (interface 7, rule 3).

**What a handler reads of the call comes from the caller's facts** (interface 7, rule 7): the stop signal for
`detect_gaps`; the time allowed, the counts of the caller's reads and writes, and the program's version for
`loop_status` and `graph_report` (choice C4); the way of running for `get_skill` (the hosted or the local text)
and for `mint_seat` (whether a seat can be followed, read since 2026-12-18 from whether the serving process serves
other sessions too, and the machine's name, [interface 9](../interfaces/09-a-session.md), section 2); the seat for
`claim_region`; the design's owners, as the
host names them, for the wording of `add_decision`'s and `replace_text`'s hints. reflow2 reads the owners from
the call, or else from the project record; here the same, the project record being on `kinds`' short list
(choice K4). Section 9 asks for the lines interface 7 lacks.

### Hints

A handler returns its reply and, beside it, the hints it offers, as data (decided 2026-12-02): each with its cue
id, the call it names and the arguments that bound a read (`budget_chars` 4,000 or `limit` 5). The sentence in
the reply and the hint beside it come from one entry of `hints.rs`, so they cannot disagree. `callpath`'s stage 9
picks at most three, by reflow2's measured ranks, and attaches them (interface 10, section 6).

Six end-of-batch hints are held back once offered to a seat, for 25 calls or 15 minutes (`callpath` keeps that
table, decided 2026-12-03). reflow2 works out what is held back before the handler runs, and the handler words
its sentence from it: a write's `loop_hint` keeps or drops its end-of-batch clause, or says that the step was
named earlier in the batch. Here `callpath` hands what is held back on this call in the caller's facts, and the
handler words the sentence as reflow2 does (choice L3).

**Built in build 6, step 4** (`crates/tools/src/hints.rs`). The hints are read off the reply the handler built, as
reflow2's `cues.rs` reads them: one walk of the reply's hint fields (`loop_hint`, `hint`, `next`, `nudge`,
`next_step`, `carry_it`; `properties` and `describe_schema`'s own `hint` passed over), each tool or skill its words
name taken as reflow2 takes it, with the two hints reflow2 reads off a reply's records (a withheld lesson's id and
the nearest record a write's search found). The walk reads each reply once and reads nothing of the design.

**Decided while building it, on 2026-12-19** (under the owner's standing word of 2026-12-14 on the gaps found in
building). Planned on 2026-12-02: each handler hands its hints back as data beside its reply, from one entry of
`hints.rs` that also holds the sentence. Built: the walk of the finished reply above, so no handler hands back
hints and no entry of `hints.rs` holds a sentence. Why: no handler changes; a hint cannot disagree with its
sentence, since it is read off the sentence the client receives; and reflow2 finds its hints the same way.

The ranks are reflow2's measured rows for the
kept tools and skills; a row whose call is not kept is left out, since no reply here names it. Four of reflow2's six
end-of-batch hints are kept, `detect_defects` and the check-health skill not being kept. A hint to a skill says the
size of the skill's text here, which is not reflow2's text (interface 16), so the size differs from reflow2's: a
named difference of the text, not of the hint. Every reply reflow2 gave in the captures is held to this
(`crates/tools/tests/reflow2_hints.rs`, and each tool's own comparison).

reflow2 also gives a read a `loop_hint` (`get_node`, `scan_nodes`, `search_design` and three more). Read from the
source, that hint now says only one thing: that an export file beside the store has moved. No such file is
kept (decided 2026-12-03, and choice X3), so a read carries no `loop_hint`. reflow2 then needs no per-session
memory of read hints, and here none is kept.

### A design's lessons

For `get_skill`, and for `describe_schema` asked about one tool (decided 2026-12-03): the lessons are the
recorded facts and design rules whose `steps` name that tool or skill, still in force (no end date), newest
first, as reflow2's `lessons_by_step` finds them. They are read through the call's view (choice L4). `get_skill`
joins them to the fixed text from `skills`; `describe_schema` puts them beside the tool's description in its
brief or full form, as reflow2 does, as records in both, because the tool list carries none. A skill kept under
another name than reflow2 served it by is also given the lessons filed under reflow2's name: where-does-it-go those
under `onboarding`, build-gate those under `ci-gate`.

### `find_tools`

reflow2's scoring, kept: each word weighed by how rare it is among the tools' descriptions, a name matched whole,
in part or by its start weighed more than a description's word, arguments' names counted, longer descriptions
weighed down; a record type's name finds its constructors; the link types `schema` declares give the relations,
as reflow2 shows them. The documents are the tools listed, which are the tools built (70 from build 6, the 74 by
build 8, 76 now), and the index is built once (choice L5).
The reply keeps reflow2's fields.

**Built on 2026-12-18** (build 6 of 8, step 5; `find_tools.rs`). Decided while building:

- **What the index holds.** Each listed tool's entry as the list serves it: its edited words, and its arguments
  with those flo2-core adds to one tool (`plan_epoch`'s `steps`, `scheduled_for` on four tools, `export_graph`'s
  `words_and_answer_stamps`). As reflow2 weighs them, it leaves out the sentence the list adds to three link tools
  naming their bulk form, and `echo`; it also leaves out `working_on`, the argument flo2-core adds to every write.
- **The program's name is one word** (2026-12-23). The descriptions say flo2-core where reflow2's say reflow2, and a
  question may say either: both are read as one word, in the index and in the question, so the change of name moves
  no tool in any answer, and an agent that asks in reflow2's name finds what one that asks in flo2-core's does.
- **When it is made** (settled on 2026-12-18). The first time `find_tools` is asked, not when the program starts as
  L5 first said: from the list, which is fixed when the program is built, so it is the same index either way, and
  every design shares it. Made at start, it would cost every start, `--call` from the shell included, for a tool a
  session may never ask.
- **What is said otherwise.** `searched` counts the tools listed (70 since step 5, 72 since build 7, step 6, the 74
  since build 8, step 2, the 76 since 2026-12-25; reflow2 says 200). A relation's typed tools are the served ones,
  as `describe_schema`'s `drawn_by` names them: reflow2 names `constrains` for `CONSTRAINS`, which flo2-core runs
  only as an item of `draw_edges`. The reply's `describe` names `describe_schema` with `tool`, which every caller
  has, and neither of reflow2's two commands for a shell: until 2026-12-29 it named `--call`, and a chat that asked was
  sent to a shell it has not (`tests/shared/said_otherwise.json`, list `find_tools`).
- **The named differences of L5, measured** (`crates/tools/tests/find_tools.rs`, against reflow2 0.105.0's answers
  to the 297 questions its own tests of `find_tools` ask, captured into `tests/captured/find_tools.json`). The tool
  reflow2 put first among the tools listed is first here for 267; the 30 others are listed in the test, each with
  both tools (measured on 2026-12-25 with the 76 tools; 266 and 31 earlier that day, with 75; 268 and 29 with the 74
  tools of 2026-12-22; 269 and 28 earlier that day, when some descriptions still named a skill that is not served;
  270 and 27 with the 72 tools of build 7, step 6; 269 and 28 with the 70 tools of build 6). Reckoned again outside
  the build with those 70, reflow2's own words for the same tools moved the same 28, to the same tool in 26: the
  change comes from weighing the words over the tools listed instead of about 200, and in two the edited words move
  it again. The marks a field's word or a type's name puts on an item are reflow2's for every question. A tool found
  by its own name shows reflow2's summary and arguments but for twelve differences, each an edit or an argument
  flo2-core adds or does not take. Of reflow2's relation questions, every one finds an accepted relation; one of its
  six known misses now finds one. A plain tool search carries relations more often: 126 of the 185 questions
  reflow2's corpus asks for each tool, where reflow2 carried them for 75 and holds a ceiling of 0.430. A relation
  comes back when it scores close to the top tool, and over 70 descriptions the top tool scores lower against the
  relations. That share is held here as measured and is brought to the owner.

### `describe_schema`, `get_skill`, `get_instructions`

`describe_schema` answers from `schema` (interface 2), and asked about one tool, from the list's entry and the
lessons, in reflow2's brief and full forms. `get_skill` takes the text from `skills`, adds the lessons, and holds
the reply to its size. `get_instructions` serves the pointer section from `skills` (choice S3).

### Putting a design together, and taking it apart

Asked by `callpath` for `host`, with the store `host` has opened:

1. `graph` opens it: the design's identity from `meta`, a design under a schema version not known refused (choice G4),
   the current view.
2. `kinds` registers each unit's rules, in a fixed order (interface 4, rule 6).
3. `kinds` gives the definitions; `views` is attached with them as the consumer that keeps in step.
4. `search` is attached with its definitions and the place of the index, as the consumer that follows behind.
5. The rule set is sealed (interface 4, rule 1), and the open design is handed back.

Nothing is scanned and nothing is written (rule 6 of the module list). reflow2's open also rewrites old link
shapes, repairs links stored twice, writes a file beside the store and builds an index of every record's type;
the first two happen at import (detailed design 8), the file is not kept (detailed design 3), and the type of an
id is a key written with the record (detailed design 3).

Taking a design apart waits until `search` has confirmed the last commit, then hands the store back for `host`
to close.

### What the tools ask of the modules below

Added on 2026-12-27, so that `tools` is tested with nothing real below it (the owner's requirement of 2026-12-23). No
client sees a difference: every reply is as it was.

`below.rs` states each ask as one function of the trait `Below`, and says what a store, an open design, a view, a batch,
the derived results and the text index are. A view reads as `graph::CommitView` says, a batch writes as `graph::Writer`
says, the results answer `views::Results` and the index `search::ReadsAlike`, so what a tool reads or writes one item at a
time goes through those traits, and `Below` holds the rest: opening, sealing and taking apart; a batch opened, committed
or let go; a search; an export and an import; what `hub` declares, watches, sends and receives; and the three comparisons
of `reconcile`. A plain value, a constant and a small function of its arguments alone are used as they are, and so are the
texts of `skills`, which are fixed when the program is built.

No function of `Below` takes `self`. A served tool is a plain function in a list (choice L2) and has nowhere to hold what
it asks, so every handler is written over the type `B` that answers, `served::every_tool::<B>()` is the list over it, and
`Assembled<B>` the design it is handed. `Assembled` where nothing else is said is the design the program runs on, so
`callpath` and `host` write what they wrote. What asks only which tools there are, and what their entries say, reads the
entries (`list::captured`) and no handler.

`Kinds`, in `below/of_kinds.rs`, is the part of it that is asked of `kinds`: every function of `kinds` a tool calls that is
handed a reader or a batch, one for one and with the same arguments, which is each write of a kind and each reading of what
a record is (the type an id is held under, who acted, what a reference stands for, whether a decision withdrew it). A
design's views and its batch are handed on as `graph`'s traits, so these functions name no type of `Below`. What `kinds`
offers that reads no design is used as it is: an argument type a call is decoded into, what a write answers with, a
constant sentence, and the small rules of their arguments alone (`gate`, `newly_settles`, `landing_hint`, `route_to` and
the like), each listed as plain in `crates/host/tests/tested_alone.rs`. The keeping of earlier content during an import
remembers something from one record to the next, so what it remembers is a type of the trait (`Keeping`).

`as_it_runs.rs` is the joining file: each of its functions hands an ask on in one expression and decides nothing. The checks
over the real modules (section 8) hold the joining itself.

`Checks`, in `below/of_checks.rs`, is the part that is asked of `checks`: every report, run and reading of it that a tool
asks and that is handed a reader or the kept results, one for one. What reads a line of reasoning is made once for a call
and asked many times, so it is a type of the trait, and `ReadsReasoning` says what it is asked: of a record, a step, a
claim and a link. The reports are plain values, which a test writes out, and `tools` puts them in its replies as they
serialize; those that `checks` keeps to itself (what reads a step, a record or a link, what a write turned refuted, and
the reasoning read back) are types of the trait too, of which a reply needs only that they serialize. What `checks` offers
of its arguments alone, such as cutting findings to a size or a report as a document, is used as it is and listed as plain.

It was done in three parts on 2026-12-27, each its own change: what is asked of `graph`, `views`, `search`, `exchange`,
`hub`, `reconcile` and `store`; then of `kinds`; then of `checks`. With the third `tools` is tested alone, the last of the
fourteen modules to be.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| L1 | Where the list's words and each tool's arguments come from | reflow2's way: a Rust type per tool with a derive that writes its arguments' description, and reflow2's listing passes made again (allowed values filled in from the schema, aliases taken out, an empty object closed, `echo` added to every write, a sentence added to three descriptions, `member` on a hub's listing); reflow2 0.105.0's served list for the 66 captured once into `list.json`, in the form the check reads, and the Rust types kept beside it | **Capture the served list once**, in the form with aliases; serve it with the aliases taken out. A build test reads `list.json` and each arguments type and fails on any difference in names, kinds of value, required arguments or allowed values, and checks every list of allowed values against `schema`'s | Interface 10 asks that each tool's arguments equal reflow2's, compared by program. A copy is equal by construction. The passes exist only to make that fixed text: about 600 lines in reflow2 (`enum_schema.rs`, the listing half of `arguments.rs`, `receipt.rs`'s `echo`, `bulk_edges.rs`), plus a derive library that the monthly review of dependencies must then watch. The cost: a tool's arguments are written twice, held together by the test, so a new argument is two edits |
| L2 | How `member` reaches a client | `member` on every tool in every listing; two fixed forms, the second with `member` on every tool, given when the list is asked of a hub, as reflow2 does | **Two fixed forms**, both built with the program; `callpath` gives the hub's form when the design called is a hub whose members the caller may read | reflow2 adds `member` to every tool only when the list is asked through a hub (`service/view.rs`), and refuses it elsewhere. Declaring it everywhere would offer every caller of a plain design an argument that can only be refused, and make every tool's arguments differ from reflow2's listing of a plain design. Interface 10, rule 3, says one list for every design; that becomes one of two (section 9) |
| L3 | A hint whose words depend on what this seat was already offered | `callpath` hands what is held back on this call in the caller's facts, and the handler words its sentence as reflow2 does; the handler always writes the whole sentence and `callpath` cuts the clause out afterwards; the words never change | **What is held back, in the caller's facts** | It keeps reflow2's words exactly. The handler reads a short set of hint names and never the table. Cutting a sentence after it is written is the second pass over the reply that was turned down on 2026-12-02. Never changing the words changes what an agent reads on every write of a batch |
| L4 | Reads of every record of a type in `tools`' handlers | read the types, counted against a limit, on the same short list as choice K4; keep "lessons by step" as a derived result in `views`; index each item of a list-of-text property so `steps` can be read by its value | **Read them, counted, on the short list.** Two reads: the lessons (every recorded fact and design rule, on `get_skill` and on `describe_schema` asked about one tool) and `scan_nodes` with a filter, which reads its type through and keeps only the page asked for. The lessons read is measured on the owner's largest design and brought back if it is slow. `get_skill` reads one type more, every contributor, for the reader's lens, as reflow2 does (2026-12-18) | The tool list no longer reads lessons (decided 2026-12-03), so the read happens only on those two calls, a few times a session. reflow2 reads the same two types on every one of them. `scan_nodes` lists a type by its nature, and a filtered count needs every record of it; reflow2 reads the whole type into memory first. A derived result would cost memory in every open design for a rare call (the reasoning of K4), and indexing list items changes a decision of interface 2 that waits on a measurement |
| L5 | What `find_tools` searches (interface 7, section 8, not decided) | the tools listed, with reflow2's scoring, the index built once when the program starts; reflow2's about 200 descriptions kept as data, so each word's rarity is reflow2's, answering only from the tools listed | **The tools listed, built once** | Keeping 134 descriptions of tools that are not served, to keep a number no caller sees, is text that names left-out tools, which the build check of choice S2 refuses. Weighing words over the listed tools' descriptions instead of about 200 changes the scores, and the order can change for some questions. That is a named difference: for each question reflow2's own tests of `find_tools` ask, the tool reflow2 put first among the tools listed is checked to be first here, and any that is not is listed for the owner. The tools listed were the 66 when this was chosen; since the owner's word of 2026-12-18 they are the tools built, 70 from build 6 and the full 74 by build 8, and no tool is listed before it works |
| L6 | `design_identity` with `label` | add one ask to the write batch, "set the design's name", written into `meta` with the commit; refuse `label`, saying where the name is set; keep the label as the project record's name | **Add the ask** | reflow2 keeps a design's id and label in a file beside the store, and with `label` this tool writes the label there. Here the id and the name are in `meta` (detailed design 3), and interface 3 offers no write to them. One small ask keeps the tool's behaviour; refusing would change a kept tool; the project record's name is a different value reflow2 keeps apart. The tool is a write, as reflow2 marks it; without `label` its batch writes nothing and nothing is committed |
| L7 | Whether `tools` uses the protocol's SDK | reflow2's way: the SDK's tool macros on each handler, so the list, the arguments and the dispatch are the SDK's types; `tools` has its own entry and handler types, and `callpath` and `host` turn the list into the SDK's types once at start, and each reply into the SDK's reply | **Its own types; the SDK in `callpath` and `host` only** | The requirement to speak the protocol through the latest official Rust SDK, with dependencies reviewed monthly, then touches two crates, not the one holding 66 handlers. `tools` and its tests build without a server. With L1 the macros' main work, writing each tool's arguments from its type, is not needed. The cost: the fixed list is turned into the SDK's types once, and each reply once |

## 5. Failures

Interface 7, section 6, as written, with reflow2's words, and these of `tools`' own:

| Failure | When | What it carries |
|---|---|---|
| The list and a type disagree | building | the tool and the difference (L1) |
| A decode fails after the check passed | a call | reflow2's words for a fault in the program; an internal failure |
| A path is not served here | hosted, a tool given a path | reflow2's words (choice X3, interface 12) |
| The design cannot be put together | opening | the failure `graph`, `kinds`, `views` or `search` gave, unchanged |

## 6. Threads, memory and disk

- **Threads:** none of its own. A handler runs on the caller's thread.
- **Memory:** the list in its two forms and the index of `find_tools`, built once and shared by every open design.
  A handler holds its arguments, its view or batch, and its reply. No lessons are kept between calls (L4).
- **Disk:** none, apart from `on_exchange.rs` on a person's own machine (choice X3).
- **Set by measurement:** the size of the list, which interface 10 says is measured and brought to the owner if
  too large for an agent's context; the time of the lessons read on the owner's largest design (L4).

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| The `#[tool]` attributes (about 1,040 lines) and the listing passes (`enum_schema.rs`, `bulk_edges.rs`, `receipt.rs`' `echo`, the listing half of `arguments.rs`) | their output, captured into `list.json` (L1) |
| The request types in `service.rs` (about 2,950 lines, for about 200 tools) | the types of the 74: 37 in `kinds` (K1), 37 in `args.rs` (33 and 33 until 2026-12-14; one more with `reasoning_report`) |
| `arguments.rs`: the walker, its template, the nearest name, the aliases, the keyword test | kept |
| `nulls.rs`: `null` meaning "unset" | kept, in decoding |
| `settles.rs`: the twelve-row table | the eight rows of kept tools, in `list.json`; the rule it enforces is `kinds`' (detailed design 6), and a test holds the two to each other |
| `lessons.rs` | kept for `get_skill` and `describe_schema` (L4); not added to the list (decided 2026-12-03) |
| `profile.rs` (the 44-tool listing and the tool that calls another) | not carried (decided 2026-12-02) |
| `content_policy.rs` (a reply shaped by the client's name) | not carried (decided 2026-12-02) |
| `cues.rs` | the hint entries and ranks in `hints.rs`; choosing and the held-back table in `callpath` (decided 2026-12-02 and 2026-12-03) |
| `receipt.rs`: cutting a write's reply | `callpath`'s stage 8 |
| `reply_budget.rs` | kept in `answer.rs`, for handlers and stage 10 |
| `describe_tool.rs`, `find_relations.rs`, `field_terms.rs` | kept |
| The handlers' bodies (5,782 lines for the 66, with 1,087 lines of helpers) | the work moves to the module below (K1); reading the arguments, the hints and the reply's shape stay. Locks, undoing by hand, second holds, reads of the clock, files, settings and the connection are not carried (section 3) |
| `service.rs` `read_loop_hint` and its per-session memory | not carried: it reported only a moved export file (section 3) |
| `service.rs` the owner check | kept, reading the owners from the caller's facts or the project record |
| `registry_http.rs` `open_design`: waiting for an earlier copy, finding the design | `host`'s |
| reflow2-core `graph.rs` `open_rocksdb_stamping` | `graph`'s open, and `assemble.rs` (section 3) |
| The person's own description of themselves that flo2.io adds to replies | not reflow2's: read from the source, reflow2 only ever takes it out. Nothing here |
| `tools/query.rs` `TRACKED_ON_A_REGISTRY`: the note when `tracked_designs` is not served | reworded (decided 2026-12-07): it said "this server holds many designs", false on a person's own machine, and "`not_searched` names its pinned designs", which no reply holds until `hub` reads the pins in build 8 of 8 (build 7 until 2026-12-20). The note now says the server does not read the export file a pin names, that the search covered this design only, and to search the pinned designs through a hub's address. The `not_searched` sentence came back with build 8, step 2 (2026-12-22), when every search of a design with pins began to name the pinned designs it did not look in. Of a design that pins none the note is `NOTHING_PINNED`, reflow2's own words on a person's own machine (`service/tracked.rs`). Since 2026-12-22 (build 8, step 12) the note is hosted's alone: on a person's own machine `callpath` makes the search over the pinned designs, and one that reaches the handler all the same, aimed at this design by `member`, gets reflow2's `NOT_AT_THE_CALL_LAYER` |

## 8. Tests

The planned checks of interfaces 7 and 10 run against `tools` with `callpath`, over designs in the in-memory
store. Its own tests:

- every kept tool answers as reflow2 0.105.0 answered it: `tests/reflow2_*.rs` make the recorded calls on the
  handlers, and `host`'s acceptance pass makes all of them on the program (built 2026-12-22, build 8, step 7; [the
  checks](../checks.md), section 6). What may differ is read from one place, `tests/shared/as_here.rs`: the words of
  `said_otherwise.json`, the edits of the tools' and of the schema's descriptions (from the tables that make them),
  the additions of `added.json`, the single calls of `answered_otherwise.json`, and the rules written there, each
  with the row or document that decided it. The program's own name is one named difference there: each sentence that
  calls the program by it is held by its words, reflow2's and flo2-core's, which differ in the name alone, and
  `tests/its_own_name.rs` shows on the recorded answers that a name on the wrong side fails, and any other character
  too. `tests/shared/captures.rs` reads the recorded calls, and
  `tests/captured/setups.json` holds the calls that come before the first recorded one of a design;
- `list.json` and each arguments type agree, every list of allowed values equals `schema`'s, and the served form
  is the checked form with the aliases taken out (L1);
- the hub's form is the plain form with `member` on every tool, and nothing else differs (L2; built with build 6,
  step 6, in `list.rs`, `callpath`'s `listing.rs` and `crates/host/tests/the_served_list.rs`);
- the list served is exactly the tools built, each entry is reflow2 0.105.0's published entry with every difference
  named and its reason, listing reads no stored record, and its size is held (build 6, step 6, 2026-12-20;
  `crates/tools/tests/the_served_list.rs` and `crates/host/tests/the_served_list.rs`; section 3, "The tool list");
- an argument flo2-core adds is one reflow2's entry does not hold, is optional, and moves nothing else in the
  entry; a reply field flo2-core adds is one no captured reply of reflow2's holds, and is taken off before a
  reply is compared; and the additions are the ones interface 10 names (section 3; added 2026-12-16);
- the argument `scheduled_for` on the four accepting tools, the member `accepted_unscheduled` of a write's
  `increment`, and the field of that name on `loop_status` and `graph_report`, each against interface 10's worked
  example and tables (2026-12-17; `crates/tools/tests/accepting_names_the_increment.rs`; section 3);
- the argument `words_and_answer_stamps` of `export_graph`: the export with neither argument, with `stamps`
  alone, with both, and with the new one alone, and the import of the files made with both and with `stamps`
  alone (2026-12-17; `crates/tools/tests/exchange_handlers.rs`; section 3);
- the field `left_unanswered` on every write's reply, against interface 10's worked example, with its count, its
  "or more", its ids, its allowance and `not_read` (2026-12-17;
  `crates/tools/tests/what_a_write_left_unanswered.rs`; section 3);
- the fields `unanswered` of `detect_gaps` and `loop_status` and `unanswered_left_out` of `export_graph`, against
  interface 10's worked example, with their cut, their scope and their answers in words (2026-12-18;
  `crates/tools/tests/what_stands_unanswered.rs`; section 3);
- the field `carriers_overdue` of `loop_status`, against interface 10's worked example, with the marks of the two
  carriers by a complete recording run, an empty one included, and by no other, the limit, a carrier never run and
  an import (2026-12-18; `crates/tools/tests/carriers_overdue.rs`; section 3);
- the field `stands_to_others` of `loop_status`, with its line and `clean`, the all-clear of `open_questions`, and
  `members_unlinked` (2026-12-27; `crates/tools/tests/alone/replies_from_checks.rs`; section 3);
- the page `graph_report` writes: what is on it, what is held back, the file it replaces and each refusal (2026-12-28;
  `crates/tools/tests/alone/pages.rs`; section 3);
- each settling tool's declaration (refused, or recorded with a note) is what its unit of `kinds` does;
- a write whose end-of-batch hint was already offered to the seat words its `loop_hint` as reflow2 does (L3);
- on a design exported from reflow2, `get_skill` and `describe_schema` give reflow2's lessons in reflow2's order,
  and the read counter shows the type reads and no more (L4): two for `describe_schema` asked about one tool, the
  facts and the rules; three for `get_skill`, the third every contributor, for the reader's lens, which reflow2
  0.105.0 also reads beside a skill's text (built in step 3 of build 6,
  `crates/tools/tests/reflow2_skills_and_instructions.rs`; the reads at two sizes are printed by
  `crates/host/tests/reads_do_not_grow.rs`);
- `find_tools` puts first, for each question of reflow2's tests, the tool reflow2 put first among the tools listed,
  or the question is listed (L5);
- `design_identity` with `label` moves the commit number and is read back (L6);
- the crate names no protocol SDK and no file library outside `on_exchange.rs` (L7; read from the crate);
- a design exported from reflow2 is put together, and opening it reads no record (read counter);
- on stand-ins for the modules below (`crates/tools/tests/alone/`, 2026-12-27): a design put together in order, with each
  step's failure in its words, its index beside a store that is written and in memory otherwise, and taken apart once the
  index has confirmed; what an export and an import are asked, what a file is written with or refused for, and the reply
  made of an import's report; what each tool that asks `graph`, `views`, `search`, `hub` or `reconcile` asks of it,
  makes of its answer and says of its failure; and of `kinds` (the same day), that every write of a kind is asked once
  with what the call says and that its refusal leaves nothing written, the reply made of every part of its answer, and
  what each reading adds to a reply; and of `checks` (the same day), that every report is asked with what the call says,
  that one that fails is the answer of the call with nothing read after it, that one that is stopped is said not to be
  worked out, and what stands in a reply beside each (section 3, "What the tools ask of the modules below").

## 9. Changes this asks of interface documents

All six were made on the owner's word of 2026-12-05.

1. **Interface 10, section 3: which refusals take which shape.** The table says an argument that does not fit is a
   protocol error and a tool's own refusal is a reply marked as an error. reflow2 0.105.0 does the opposite, read
   from the source: arguments that do not fit come back as a reply marked as an error, listing every fault, and
   a handler refuses with a protocol error: of the kind "bad arguments" in about 126 places in reflow2's handler
   files, and "internal failure" in 12, for a failure below (the one reply marked as an error in those files is
   the tool that calls another, which is not kept). The sentence after the
   table, "Which refusals take which shape is reflow2 0.105.0's, tool by tool", is right and stays; the table is
   corrected to match it.
2. **Interface 10, rule 3 and sections 2 and 4: two fixed forms of the list** (L2). "The tool list is the same for
   every design and every caller" becomes "one of two lists, both fixed when the program is built: the hub's form
   adds `member` to every tool"; the `member` row of section 2 says so.
3. **Interface 7, section 3, and interface 9, section 2: what the caller's facts hold.** Added: the end-of-batch
   hints held back on this call (L3); the design's owners as the host names them (reflow2's owner wording, which
   interface 9 already holds and interface 7 does not hand on); the running program's version and whether a newer
   one is installed. The last was relied on when the checks design was agreed (choice C4) and never written into
   either interface.
4. **Interface 7, section 8: what `find_tools` searches** listed as decided by L5.
5. **Interface 3, section 3: one more ask of a write batch**, "set the design's name", written into `meta` with
   the commit (L6).
6. **The module list, the `tools` entry**: "Handlers are short and grouped by family (read, write, link, report,
   across designs)" becomes "grouped by the module that does their work", which is how section 2 groups them.

The first corrects a line that did not match reflow2. None of the others changes what a client is promised. With
the fifth, a dated note in the agreed [detailed design 3](03-graph.md) says that a commit writes a name a batch
set.

**Step 7 of the increment "increments have teeth", 2026-12-17.** The step asks these: interface 10, sections 8 to
11, name the argument `scheduled_for`, the member and the field `accepted_unscheduled`, and the choices made in
designing them; interfaces 6, 13 and 14 name the asks `tools` and `checks` make for them; and
[the skill text changes](../skill-text-changes.md) hold the five sentences of the skill texts that tell how to
accept and how to read the report back. Interface 7 and interface 9 are not changed: the function stage 12 asks is
called as before, and the session holds nothing new.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **L1:** the list captured once from reflow2's served list, held to the Rust types by a build test.
2. **L2:** two fixed forms of the list, the hub's with `member` on every tool.
3. **L3:** what is held back from this seat handed in the caller's facts, so the handler words its hint as
   reflow2 does.
4. **L4:** two counted reads of whole types, the lessons and a filtered `scan_nodes`, with the lessons read
   measured. `get_skill` reads one type more, every contributor, for the reader's lens beside a skill's text, as
   reflow2 0.105.0 does (kept so on 2026-12-18, while reflow2's answer wins until build 8).
5. **L5:** `find_tools` over the tools listed (the 66 then; the tools built since 2026-12-18), built once, with any
   change of first place listed.
6. **L6:** a write-batch ask to set the design's name, for `design_identity` with `label`.
7. **L7:** no protocol SDK in `tools`.
8. **Section 9:** the six changes, to interfaces 10, 7, 9 and 3 and the module list, made.

On 2026-12-07 the owner took one more recommendation: `search_design`'s note for `tracked_designs` is reworded from
reflow2's to be true in both ways of running, and names `not_searched` again only once build 8 of 8 serves it
(section 7; moved from build 7 to build 8 on 2026-12-20). It does since 2026-12-22 (build 8, step 2).

On 2026-12-07 the owner also took the recommendation that `scan_nodes` refuse a `node_type` the schema does not
declare, as reflow2 0.105.0's description of it says, in `get_node`'s words for an unknown type. reflow2's code
answers it empty; the difference is listed in interface 10, section 8.

On 2026-12-08 the owner settled that a reply never points to a tool that is not served (interface 10, rule 7):
`describe_schema` names in `written_by` and `drawn_by` only the served tools, and says `no_typed_writer` only while
`create_node` is served, as build 2's refusals already did. From build 4 of 8, which serves the writing tools, the
answers are reflow2's; the difference until then is listed in interface 10, section 8.

**Arguments no longer required** (2026-12-31): `list::NOT_REQUIRED` names what reflow2 requires and flo2-core does not,
taken out of an entry's `required` as the list is read. It holds three, `name`, `source` and `version` of
`external_dependency`, since a pin already here is declared again by its `id` alone; the tool itself names what a new pin
lacks.

On 2026-12-09 the owner extended it to tools flo2-core does not keep, and had every pointer swept in one change
(interface 10, rule 7 and section 10). In `tools`: a hint is put in a reply only when every kept tool it names is
served (`writers::names_only_served`); the sentence beside every reply (`answer::structured_only`, reflow2's
`STRUCTURED_ONLY`) names each prose tool and `loop_status` only once it is served; `export_graph`'s refusal to
overwrite no longer offers `compare_designs`; and the descriptions in the list are edited where they name a tool
flo2-core does not keep (`list::EDITS`, applied as the list is read, so `list.json` stays as captured; interface 10,
section 8). `tests/names_only_served.rs` holds it: every string in the crates' code is read for a name among
reflow2's 200 tools that is not served, and every description for one that is not kept.

Since 2026-12-22 the same is held for skills (interface 10, rule 7 and section 8): `EDITS` also says otherwise where
a description names a skill of reflow2's 36 that `get_skill` does not serve, and `names_only_served.rs` reads every
text for one. `skills_named` there tells a skill's name from a plain word, and `NOT_A_SKILL` lists each word that
reads as one and is none, with why. The schema's descriptions, which `describe_schema` sends, are held to the tools
served the same way, their edits being `schema`'s (detailed design 2, `said_otherwise.rs`).

Since 2026-12-23 flo2-core calls itself flo2-core (interface 10, section 8). `names_only_served.rs` reads every text
for the name reflow2 too, with the help of the command line, the plugins, the container's entry, the installer and
build-gate's script. Each place it stands is in a sentence about reflow2 itself, listed in `ABOUT_REFLOW2` with why,
or in a name another program reads, listed in `READ_BY_PROGRAMS`; an entry met nowhere fails.

On 2026-12-09 the owner settled how `draw_edges` comes: in two changes, the first running 25 of reflow2's 30 typed
link tools and refusing the other five as not run yet, the second running those five (detailed design 6). An item's arguments are checked before
its tool's body runs, as the call path checks a call's, against the arguments reflow2's program checked it against
(`link_tools.json`, captured with `list.json`'s rules: as found, edited where a description names a tool flo2-core
does not keep or says a line of reasoning is read, in `link_tools::EDITS`; until the second change a
description naming a helper `draw_edges` did not run yet was edited too, and is now reflow2's again). For the 27 not
served on their own the refusal says the arguments do not fit
the arguments `draw_edges` takes for that tool, since no list publishes them, and leaves out the advice about a
client's tool list; for the three served it is reflow2's, with that advice by the way the caller connected, which a
handler is now given (`Given::transport`). Each item's reply is shaped by the code that shapes the served tools'
(`on_kinds::typed_links`), and a refused link of a type that does not join its two ends names what does, as for
the served ones. The differences are listed in interface 10, section 8.

On 2026-12-10 the check and finding tools were served (`on_kinds::verification`, `on_kinds::finding`). Every
argument reflow2 offers is taken since 2026-12-25; until then `add_verification`'s `hypothesis_block` was left out of
the tool's arguments as they are listed and checked. Its handler hands the check unit a way to ask what a check reads
(`reports::reasoning::Readings`, asked of the batch), because `kinds` may not use `checks`, and puts what was written of
the test in the reply as `hypothesis_test_recorded`. What a write turned refuted no handler asks for itself:
`now_refuted::said` puts it on the answer of every write, asked by `callpath` once the handler is done (the owner's word
of 2026-12-25; from 2026-12-24 until then the handlers of eight writes asked it).
`record_finding`'s handler checks a finding's `steps` before it asks the finding unit (detailed design 10, choice
S4), against the kept skills (`skills::NAMES`, twenty since 2026-12-25) and the 76 kept tools, served yet or
not, as the owner decided that day; the refusal is reflow2's, naming the nearest of those names, without its pointer to `list_skills`
(rule 7).

On 2026-12-11 the question tools were served (`on_kinds::question`). `answer_question`'s handler refuses a call that
names neither `gap_id` nor `question_id` before it asks the question unit, since those words name `open_questions`
only once it is served; `ask_question`'s `loop` is built from reflow2's parts, each said only while its tool is
served, so it is reflow2's sentence once `open_questions` and `loop_status` are (`loop_sentence`). With these two,
`describe_schema` names both as the tools that write a question.

Also on 2026-12-11 the project-start tools were served (`on_kinds::project_start`). `genesis` answers reflow2's
report, and its checklist is built in the handler from reflow2's steps, each tool named only while it is served
(`next_steps`, `already_started`), so it is reflow2's checklist, apart from the words that name tools flo2-core does
not keep, once `create_node`, `detect_gaps` and `gap_to_prompt` are served. `set_closure_criterion` answers the
Project as stored. With these two, `describe_schema` names both as the tools that write a Project.

Also on 2026-12-11 the writes of a record of any type were served, `create_node` and `create_nodes`
(`on_graph::records`, the first of `on_graph.rs`'s writes; `create_edge`'s handler stays in `on_links.rs`, where
build 2 put it). Their work is `graph`'s: the record is read, revised or made in the call's batch and checked by the
schema, and a null unsets a property. What the owner's word asks of a settle among the properties is `kinds`',
asked of its one table before anything is written (`common/owners_word.rs`, `newly_settles` and `gate`), and the
signature is drawn once the record is written; `create_node` keeps what a revise replaced (`common/keep_prior.rs`)
and, with `expected_content_hash`, writes only over the record the caller read. `create_nodes` writes every item
in one batch, goes back to a mark taken before the first when any item fails, and names every failure in the words
`set_artifact_checksums` uses, now one copy in `kinds`' `common/bulk.rs`. The owner settled two differences from
reflow2 the same day: `create_nodes` reads a null as `create_node` does, and its refusal of items the owner's word
blocks loses reflow2's stray run of spaces and says "were refused" when an item names an approver the design does
not hold (interface 10, section 8). With `create_node` served, `describe_schema` says `no_typed_writer` as reflow2
does, `genesis`'s checklist names it, and the import's note on removed values offers `create_nodes` again.

Later on 2026-12-11 the writes of many links and the deletes were served: `create_edges` and `delete_edge`
(`on_graph::links`) and `delete_node` (beside `create_node` in `on_graph::records`). `create_edges` works out each
item's end types as `create_edge` does (its `resolve` is shared), refuses the call at the first it cannot, then names
every item that would put a paired property's copy out of step before writing any (the batch's new read, interface 3),
and writes the rest as `create_nodes` writes, every failure named in `common/bulk.rs`'s words. `delete_edge` deletes
one link by its type and ends; `delete_node` deletes a record of the type named, with its links, or, with no type,
the one record holding the id when its prefix names that record's type by reflow2's convention (`kinds`'
`common/resolve.rs`, `ID_PREFIXES`), refusing in reflow2's words otherwise. Both are guarded by the rules `kinds`
registers: a signature withdrawn only by its signer, and a plan that is not on the record not lost (detailed design
6). The owner settled three differences from reflow2 the same day: a record's links deleted with it are guarded by the
record's rules, not each link's, as reflow2 guards them (interface 4); `delete_node` with a type the id is not held
under deletes nothing, where reflow2 answered `deleted: false` and had deleted the record's links; and an unknown
link or record type is refused in reflow2's own words, where reflow2's deletes answered `deleted: false` (interface 10,
section 8). With `delete_edge` and `create_edges` served, the import's words on a link from a record to itself point
to `delete_edge` again, and `draw_edges`' refusal of a name it does not run points to `create_edges`.

Later still on 2026-12-11 `replace_text` (`on_graph::text`) and `design_identity` (`on_graph::identity`) were served,
the last of build 4's general tools. `replace_text` works out the record's type from its id as `create_edge` does,
refuses in reflow2's words a field that holds no text, an `old` that is empty or does not occur exactly once, and an
edit that would settle intent (`kinds`' `common/owners_word.rs`, `newly_settles`, the one table every writer asks),
and writes one property, the text it replaced kept (`common/keep_prior.rs`) and its `revision` given. Its hint is
worded by whether the call can give the owner's word (`owner_can_settle`, moved into `common/owners_word.rs` from the
decision unit) and is reflow2's whole hint; naming `loop_status`, it is given once that tool is served (interface 10,
rule 7). `design_identity` answers the design's id and name, read from the store's own record, and with `label` sets
the name in the call's batch (L6). The owner settled its difference from reflow2 the same day: the reply carries no
`origin` or `minted_by`, which reflow2 reads from the identity file beside the store; a design held in memory only,
for which reflow2 answers a note, is not carried (detailed design 13; interface 10, section 8). With `replace_text`
served, the note on an accepted decision whose name still reads open offers to rename it with `replace_text` again.

Last on 2026-12-11 `receive_from_design` and `send_to_design` were served (`on_hub.rs`), the last two of build 4's
38, as plain writes that read no other design (decided 2026-12-08). They are the first code of `hub`
(`hub::flowdown`), which sends a hand-off to the unit of the record it hands over, and the writes are those of the
requirement and decision units of `kinds` (detailed design 9, choice H1), in reflow2's words and order.
`receive_from_design` refuses a sender who is not a contributor and a requirement here already ruled on, writes
the reference to the record it came from (`kinds`' `common/design_reference.rs`, now one copy with the review
links'), then the requirement at `proposed`, imported, with where it came from, its link for a piece or a derived
requirement, and the sender's author link. `send_to_design` refuses a move with no approver, an approver who is not
a contributor, a record not of the type the hand-off sends, and a move of a requirement still satisfied here; it
writes the reference to the requirement there, marked with the hand-off, and its link: a move obsoletes the
requirement here, which is dropped and carries the approver's signature; a piece decomposes it; a decision governs
it. Each replies with what it recorded, as reflow2 does. No difference from reflow2 0.105.0 was found.

On 2026-12-08 the owner also settled what `describe_schema` asked about one tool says of lessons until build 6 of 8
brings them: reflow2's shape (`count` 0, `items` empty), with `none_because` saying this build does not read a
design's lessons yet, so none is listed whether or not the design holds one. The difference is listed in interface 10,
section 8.

On 2026-12-15 `reconcile_artifacts` was served (`on_reconcile.rs`), the first of `reconcile`'s three and the 58th
tool served ([detailed design 14](14-reconcile.md), section 3, "As built"). Its handler refuses a call with no
observation in reflow2's words before the design is read, asks `reconcile` for the comparison, has the artifact unit
of `kinds` write each drift event and each mark, adds the `measurement` block, and holds the reply to its size with
the cutting reflow2 uses for it. It answered as reflow2 0.105.0 did on every captured call. With it served, the two
sentences of `checks` that point to it and `link_artifact`'s loop hint are reflow2's again (interface 10, section 8).

Also on 2026-12-15 `reconcile_verification` was served (`on_reconcile.rs`), the second of `reconcile`'s three and
the 59th tool served ([detailed design 14](14-reconcile.md), section 3, "As built"). Its handler asks `reconcile`
for the comparison of a test run, has `kinds` write each stamp, each resolution and each drift event, and replies
with reflow2's fields, not cut to size. It answered as reflow2 0.105.0 did on every captured call. With it served,
the advice to run it again and `loop_status`' pointer to it are reflow2's again (interface 10, section 8).

Also on 2026-12-15 `coverage_report` was served (`on_reconcile.rs`), the third of `reconcile`'s three and the 60th
tool served ([detailed design 14](14-reconcile.md), section 3, "As built"). It is a reading tool: its handler is
handed a view, asks `reconcile` what the design claims of the paths a sweep saw, and replies with reflow2's fields,
not cut to size. Nothing is written and the sweep is not kept. It answered as reflow2 0.105.0 did on every captured
call. With it served, the sentence of `graph_report`'s trajectory that points to it is reflow2's again (interface
10, section 8).

Also on 2026-12-15 `choices_in_doubt` and `repair_report` were served (`on_checks/doubt.rs`, `on_checks/repair.rs`),
the 61st and 62nd tools served and the last two of `checks`' thirteen
([detailed design 7](07-checks.md), section 3, "As built"). Both are reading tools: each handler is handed a view,
asks `checks` for its report and replies with reflow2's fields. `choices_in_doubt` is held to the size asked, with
the cutting reflow2 uses for it; `repair_report` takes no argument and is not cut. Both answered as reflow2 0.105.0
did on every captured call. With `repair_report` served, `loop_status`' pointer to it and the sentence of
`add_change_event`'s `repair` that names it are reflow2's again (interface 10, section 8).

Also on 2026-12-15 `add_component`, `add_interface` and `set_interface_spec` were served
(`on_kinds/component.rs`, `on_kinds/interface.rs`), the 63rd, 64th and 65th tools served, from two new units of
`kinds`, a part and an interface ([detailed design 6](06-kinds.md), section 3, "A part and an interface"). All
three are writing tools: each handler decodes its arguments, hands the batch to the unit and replies with the
record and the unit's named fields in reflow2's order (`set_interface_spec` with the record alone). They answered
as reflow2 0.105.0 did on every captured call but for three named differences (interface 10, section 8): a part's
hint, the end of an interface's hint, and the words for drawing a side later. With them served, the modules of a
design and the interface specification between them can be stated with typed tools, and four sentences that
pointed to them are reflow2's again: the findings on parts built and still planned, on parts coupled with no
contract and on a published contract that says too little, and a move's note on the levels.

On 2026-12-16 `close_increment` was served (`on_kinds/epoch.rs`; in `on_planning/epoch.rs` since 2026-12-30), the 66th tool served and the first after build 5
([detailed design 6](06-kinds.md), section 3, "Closing an increment that will not be finished"). It is a writing
tool. Its handler decodes the arguments, asks `checks` which items scheduled for the increment are unfinished
(`reports::arrival::unfinished_items`, the reading `arrival_delta` makes, asked of the batch), hands that and the
batch to the epoch unit of `kinds`, and replies with what the close wrote, in reflow2's fields and order. It is
the one handler of `on_kinds/` that asks `checks` first: delivery is `checks`' to read, and `kinds` may not use
`checks`. It answered as reflow2 0.105.0 did on every captured call (30 closes, 104 refusals, 100 reads back) but
for three named differences (interface 10, section 8): to reopen an increment the words name `add_epoch`, an item
still owed in an arrived increment is moved with a `draw_edges` item `schedule_for`, and an approver who is not
there is recorded as a Contributor. With it served, the two sentences of `add_epoch`'s and `plan_epoch`'s
`status` edited while it was not kept are reflow2's again, and so are the three refusals of a closing status.

Also on 2026-12-16 `plan_epoch` was given an increment's steps (`on_planning/epoch.rs` since 2026-12-30; the increment "increments
have teeth", step 2; [detailed design 6](06-kinds.md), section 3, "Planning an increment with its steps"). It is
the first addition to a reflow2 tool, so the way an addition is held was designed with it (section 3, "What
flo2-core adds to a reflow2 tool"): the argument `steps` is the first row of `list::ADDED`, and the reply field
`plan` the first row of `tests/shared/added.json`. The handler of `plan_epoch` no longer shares `add_epoch`'s
body: it takes `steps` out of the arguments, decodes the epoch's as before, asks the epoch unit to plan the
increment with its steps, and replies with the epoch as reflow2 does and `plan` beside it. A call with no steps
is answered as reflow2 answered it, with `plan` saying what the increment holds.

On 2026-12-18 the owner gave his word for build 6: the tool list holds every tool that is built and no other. Build 6
lists 70, the 66 served before it and `get_skill`, `get_instructions`, `find_tools` and `mint_seat`, each checked
against reflow2 0.105.0's published arguments; `claim_region` and `release_claim` are listed in build 7, and
`external_dependency` and `upstream_status` in build 8, which reaches the full 74. No tool is listed before it works.
So `find_tools` searches the tools listed (L5), and a served skill text names only those (detailed design 10, S7).

On 2026-12-18, in step 3 of build 6, `get_skill` and `get_instructions` were served (`on_the_rest/skill_texts.rs`),
the 67th and 68th tools served, both reading; the lessons were read (`lessons.rs`); and the fixed part of the text a
new connection is given was made (`opening.rs`) and handed to `callpath`. `get_skill` finds the skill a name, slash
command or other name means among the fifteen served (the sixteen kept, less build-gate until step 9), gives its
text for the way of running, the reader's lens (`checks`' `lens_line`) and the design's lessons, and holds the reply
to its size with `answer::budget::keep_ranked_rows_whole`, the text whole and the lessons withheld from the end of
their ranking. `get_instructions` reads nothing of the design. `describe_schema` asked about one tool reads the
lessons through the call's view and gives them in both forms. On every captured call they answered as reflow2
0.105.0 did but for the differences named in interface 10, section 8. `get_skill` reads three whole types, the
facts, the rules and the contributors, the third for the reader's lens, as reflow2 0.105.0 does (section 8).

On 2026-12-18 step 5 of build 6 served `find_tools` (section 3, "`find_tools`") and `mint_seat`, the 69th and
70th tools served, both reading, so build 6 lists the 70. `mint_seat` (`on_kinds/claims.rs`) hands the claims unit
of `kinds` the machine's name and the process's number, and when the call arrived with a count of the process's
mints for the eight hexadecimal characters, so it reads no clock; its reply is reflow2's three fields
([detailed design 6](06-kinds.md), section 7). Whether a claim carrying the seat can be followed is read from
whether the serving process serves other sessions too, a fact of the session since that day ([interface
9](../interfaces/09-a-session.md), section 2): through the holder, which serves every session on a person's own
machine, and hosted, it cannot, and the reply says so in reflow2's words; a call from the shell that opened the
design itself can. Said otherwise: reflow2 names `claim_report`, which is not kept, as the report that reads the
seat's claim `unknown`; and `claim_region` and `release_claim`, served in build 7, are named only once each is
served (interface 10, rule 7), in reflow2's words then (`crates/tools/tests/mint_seat.rs`,
`crates/host/tests/the_holder.rs`).

On 2026-12-21 step 6 of build 7 served `claim_region` and `release_claim`, the 71st and 72nd tools served, both
writing, from the claims and seats unit of `kinds` ([detailed design 6](06-kinds.md), section 7). `claim_region`'s
handler settles the seat as reflow2's `seat_for_claim` does: the one the call passes; one passed empty is refused in
reflow2's words. Where the call passes none, the claim carries this session's own, which the call path makes once
for each connection from the machine's name, the process's number and the connection's number, as reflow2 makes one
for each session. The seat a gateway names for the caller names no claim's owner, as in reflow2 0.105.0
(`service.rs`, `SEAT_META`). A connection whose protocol version keeps no session has none, and its call is refused
in reflow2's words. The handler hands the unit the seat and how to read its liveness: a seat of another machine, or
one naming no process, reads `unknown`; this session's own reads `live`; another seat of this process reads
`unknown` where the process serves other sessions too; and any other process of this machine is asked of the system,
as reflow2 asks it (its entry under `/proc`, else `ps`). `release_claim` answers whether a claim was there to
release.
Both answer as reflow2 0.105.0 answered 32 calls on two designs captured on 2026-12-21, but for the refusal of a
Contributor that is not there, which says to record the Contributor where reflow2 names `add_contributor`, not kept
(`crates/tools/tests/reflow2_claims.rs`); a claim made on one connection is honoured on another that passes the same
seat (`crates/host/tests/the_stages.rs`). `mint_seat` now names `claim_region` and `release_claim` in reflow2's
words, and its reply offers `claim_region` as its next call, as reflow2's does.

On 2026-12-22, in step 2 of build 8, `external_dependency` and `upstream_status` were served (`on_hub.rs`), the 73rd
and 74th tools and the last of the list, one writing and one reading, each handed the finder. Their work is `hub`'s
(`pins.rs`; detailed design 9, section 3), and the pin is written by `kinds` (`common/pin.rs`). Since 2026-12-26 the
handlers of the four tools of `hub` hand it what it works with: what `kinds` reads of this design's pins and references,
and the functions of `kinds` and `exchange` that write and that work out a fingerprint (detailed design 9, section 1).
The handler of
`external_dependency` refuses a path where no file is served, in reflow2's words, before anything is looked at. With
them `search_design` names, on every search, the pinned designs it did not look in: `hub` answers which, and the
handler tells it whether an export file a pin names is there, where a tool may open a file. On every captured call
the three answered as reflow2 0.105.0 did (90 calls, 8 of them refused) but for the differences named in interface
10, section 8. (Since step 12 of the same day the file is read, by what `host` stands behind the finder.) With the two listed, `find_tools` puts another tool first than reflow2's for 28 of the 297 questions,
27 before, each named in `crates/tools/tests/find_tools.rs`.
