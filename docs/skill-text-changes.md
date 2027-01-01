# The skill texts: every sentence that changes

**Status: agreed by the owner on 2026-12-05** ("go with your recommendations to the 5 questions"), the day it was
written, before the `skills` crate is built. It is
the document that choice S1 of [detailed design 10](detailed-design/10-skills.md) calls for: every sentence of the
kept skill texts and the opening instructions that changes, before and after. Interface
[16 (the skill texts)](interfaces/16-the-skill-texts.md), rule 3, says why: no served text may name a tool that
is not one of the kept tools, the 74 since 2026-12-14 (the 66 when this was written). The texts are in the code
since step 2 of build 6, in `crates/skills/texts`, and a test makes each from reflow2's by the changes below and
compares it with the file (`crates/skills/tests/the_documented_changes.rs`; how it reads this document is in
[detailed design 10](detailed-design/10-skills.md), section 2).

**To be looked at again, since 2026-12-14.** That day the owner added eight tools to the kept ones, which are now
74: `reconcile_verification`, `coverage_report`, `choices_in_doubt`, `repair_report`, `add_component`,
`add_interface`, `set_interface_spec` and `close_increment`. Every change below was made against the 66. Where a
change removed or reworded a sentence because one of the eight was not kept, the sentence is looked at
again and put back as reflow2 has it in the step that serves its tool (build 5, steps 13 to 16; decided by the
owner on 2026-12-14), as a reply's words are. By a count of the lines below that name each:
`coverage_report` 28, `add_component` 17, `reconcile_verification` 16, `add_interface` 13, `repair_report` 4,
`choices_in_doubt` 3, `set_interface_spec` 3. No skill text was changed with this note.

**Looked at again so far:** the changes that name `reconcile_verification`, on 2026-12-15, with build 5 step 13,
which serves it, those that name `coverage_report`, the same day, with step 14, those that name
`choices_in_doubt` or `repair_report`, the same day, with step 15, those that name `add_component`,
`add_interface` or `set_interface_spec`, the same day, with step 16, and those that name `close_increment`, on
2026-12-16, with the first step after build 5, which serves it (section 2, the second table; each is marked in
section 5). Every change that names one of the eight has now been looked at again.

**Added on 2026-12-16, for a field flo2-core adds to a kept tool's reply.** The sixth step of the increment
"increments have teeth" puts `current_increment` on `what_next`'s reply
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11), on the owner's requirement that
`what_next`, and where-am-i, rank first what is scheduled for the increment being worked on. where-am-i's half of
that is four changes to its text, set out in section 5 under where-am-i and counted in section 2. They are not among
the changes agreed on 2026-12-05: they were written with the step, and their wording is open to the owner's
objection. They are served with the texts, from build 6 of 8.

**Added on 2026-12-17, for an argument and two fields flo2-core adds.** The seventh step of the same increment lets
the act of accepting name the increment the work goes to: `scheduled_for` on the four tools that accept,
`accepted_unscheduled` in a write's `increment` when none was named, and `accepted_unscheduled` on `loop_status` and
`graph_report` ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11). The texts that tell
how to accept, and how to read the open increments back, are changed in five places, set out in section 5 under
capture-intent, brainstorm, plan-increments and where-am-i and counted in section 2. Like step 6's they are not
among the changes agreed on 2026-12-05, their wording is open to the owner's objection, and they are served with the
texts, from build 6 of 8.

**Added on 2026-12-17, for a member flo2-core adds to every write's reply.** The eighth step of the same increment
has a write that leaves a function built with no requirement behind it say so, in `built_with_no_requirement` under
the reply's `increment` ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11). The texts
that tell the reader to mark what is built, and what replacing a function leaves, are changed in five places, set
out in section 5 under AGENTS.md, adopt, capture-intent, detect-and-ask and revise-design and counted in section 2.
Like step 6's they are not among the changes agreed on 2026-12-05: they were written with the step, their wording is
open to the owner's objection, and they are served with the texts, from build 6 of 8.

**Added on 2026-12-18, with step 1 of build 6.** Two things are written here. First, the sentences the closing audit
of the increment "a change leaves something owed" left owed: interface 10, section 9, names each argument and reply
field flo2-core added that no sentence of the texts reads yet, and the skill that is to read it. They are thirteen
changes, set out in section 5 under adopt, capture-intent, capture-session, detect-and-ask, genesis,
plan-increments, revise-design and where-am-i and counted in section 2, written by rule 5 of section 3. Like steps 6
to 8 of the increment "increments have teeth" they are not among the changes agreed on 2026-12-05, their wording is
open to the owner's objection, and they are served with the texts. Second, the two skills the owner kept on
2026-12-18, which make the kept skills sixteen: where-does-it-go, from reflow2's onboarding, and build-gate, from
reflow2's ci-gate. Each was set out in section 6 as a proposal, and the owner read and agreed both on 2026-12-18.
Two of the added fields, `unanswered_left_out` and `words_and_answer_stamps`, belong where a text tells how to
export a design, and only build-gate does; they are read there.

**Added on 2026-12-25: four more skills, agreed by the owner that day.** design-an-argument, design-a-proof,
design-a-phenomenon and work-a-proof-hole are set out in section 11, 60 changes in all, three of them corrections he
agreed to with the texts.

**Added on 2026-12-27: what a design in a hub is a part of.** Three changes, to hub and genesis, set out in section 12.

## 1. What was read, and how far to trust it

- **The texts:** reflow2 0.105.0's fourteen kept skills, `getting-started/skills/<name>/SKILL.md`, and its
  `getting-started/AGENTS.md` and `getting-started/POINTER.md`. That is the folder reflow2's build embeds
  (`crates/reflow2-mcp/build.rs`, `kit_dir()`, lines 162-170). The copies under `.claude/skills` are
  byte-identical at that version. No line in the sixteen texts is marked as hosted-only or local-only, so every
  change below holds for both ways of running.
- **One sentence that is not in a text file:** the line that heads the list of skills every new connection is
  given is built in code (`skills.rs`, `catalogue()`). It names two tools that are not kept, so it is listed too.
- **The 66:** the 44 of reflow2's short list (`LITE_TOOLS`, `profile.rs`), without the tool that calls another
  by name, and the 22 added ([what the 66 kept tools reach](what-the-66-tools-reach.md), section 3). The kept
  tools are 74 since 2026-12-14; the changes were made against the 66, and section 2 says how each that names one of
  the eight was looked at again.
- **What counts as naming a tool:** one of reflow2 0.105.0's served tool names, backquoted, or bare where it is
  used as a tool. Left as they are: a link's name where the sentence is about the link in the design, not the
  tool (`a retargeted satisfies`); an argument's name (`verifies`, `answers`); and the slash commands of kept
  skills (`/req`, `/gaps`, `/where`, `/note`, `/log-issue`).
- **How the list was made:** a helper read every text and wrote each change as data, with its reason and the
  place in reflow2's source that supports it. A script matched every "before" against the texts at
  v0.105.0: all match. Read by hand: five samples spread across the texts, every change that touches a line of
  reasoning, and every change the helper marked uncertain. Seven were corrected (section 3). The others are the
  helper's reading, which is why every one is set out below for the owner.

## 2. The counts

| Text | Changes | Naming a tool not kept | Pointing at a skill not kept | A step of a line of reasoning | Removed outright |
|---|---:|---:|---:|---:|---:|
| AGENTS.md | 29 | 22 | 2 | 5 | 10 |
| POINTER.md | 1 | 1 | 0 | 0 | 1 |
| the skill list in the opening (code) | 1 | 1 | 0 | 0 | 0 |
| adopt | 22 | 20 | 2 | 0 | 5 |
| brainstorm | 10 | 3 | 0 | 7 | 5 |
| capture-intent | 27 | 19 | 1 | 7 | 7 |
| capture-session | 7 | 6 | 1 | 0 | 0 |
| detect-and-ask | 21 | 20 | 1 | 0 | 1 |
| genesis | 6 | 5 | 1 | 0 | 0 |
| hub | 4 | 2 | 2 | 0 | 2 |
| jot | 2 | 2 | 0 | 0 | 0 |
| link-artifacts | 5 | 4 | 1 | 0 | 0 |
| optimize | 1 | 1 | 0 | 0 | 0 |
| plan-increments | 6 | 4 | 2 | 0 | 1 |
| revise-design | 9 | 5 | 4 | 0 | 0 |
| root-cause | 12 | 10 | 1 | 1 | 5 |
| where-am-i | 6 | 6 | 0 | 0 | 5 |
| **All** | **169** | **131** | **18** | **20** | **42** |

A change is the smallest piece that reads on its own: a sentence, a list item or a table row. Where an item of a
numbered list is removed, the list is renumbered; that is not listed change by change.

**Since 2026-12-14, as the eight added tools are served.** The table above counts the changes as agreed on
2026-12-05. The step that serves one of the eight looks again at every change that names it. A change made only
because of that tool is withdrawn, and the text stays as reflow2 has it. A change that also names a tool that is
still not kept stays, with the served tool's words back in it. A change that also names another of the eight not
served yet waits for that tool's step.

| Step | Tool | Changes that name it | Withdrawn | Stay, with its words back | Wait for another tool |
|---|---|---:|---:|---:|---|
| 13 | `reconcile_verification` | 5 | 2 (AGENTS.md 490, adopt 185) | 2 (AGENTS.md 382 and 484) | 1 (root-cause 142, with `choices_in_doubt`, step 15) |
| 14 | `coverage_report` | 9 | 9 (AGENTS.md 390; adopt 227 and 303; link-artifacts 121 and 174; root-cause 138, 167 and 318; where-am-i 194) | 0 | 0 |
| 15 | `choices_in_doubt`, `repair_report` | 2 | 2 (root-cause 142, which waited from step 13, and 274) | 0 | 0 |
| 16 | `add_component`, `add_interface`, `set_interface_spec` | 13 | 7 (AGENTS.md 217; adopt 137; capture-intent 48, 92 and 93; detect-and-ask 169; revise-design 44) | 6 (AGENTS.md 435 and 462; capture-intent 49; detect-and-ask 162; genesis 41; revise-design 101) | 0 |
| The first after build 5 | `close_increment` | 2 | 1 (where-am-i 251) | 1 (plan-increments 131, the 16 lines of its section 4b) | 0 |

So 148 of the 169 changes stand, and the last of the eight is served: no change waits for a tool now.

**Since 2026-12-16, for what flo2-core adds to a kept tool's reply.** A sentence that tells the reader how to read a
tool's reply is changed when flo2-core adds a field to that reply which the sentence would otherwise leave out (rule
5 of section 3). These are counted apart from the 169, which were all made because a text named something that is
not kept.

| Step | Tool, and the field added | Text | Changes | Sentences reworded | Sentences added |
|---|---|---|---:|---:|---:|
| Increment "increments have teeth", step 6 | `what_next`, `current_increment` | where-am-i | 4 (lines 46, 217, 254 and 276) | 2 (46 and 217) | 2 (254 and 276) |
| Increment "increments have teeth", step 7 | the four accepting tools, `scheduled_for`; every write, `accepted_unscheduled` in `increment`; `loop_status` and `graph_report`, `accepted_unscheduled` | capture-intent, brainstorm, plan-increments, where-am-i | 5 (capture-intent 178; brainstorm 185; plan-increments 127; where-am-i 74 and 253) | 0 | 5 |
| Increment "increments have teeth", step 8 | every write, `built_with_no_requirement` in `increment` | AGENTS.md, adopt, capture-intent, detect-and-ask, revise-design | 5 (AGENTS.md 454; adopt 141; capture-intent 130; detect-and-ask 169; revise-design 111) | 0 | 5 |

So the texts as they are to be served differ from reflow2 0.105.0's by 152 changes: the 148 that stand and these 4.
The sixteen texts were read again for the step: every sentence that names `what_next` or says how to tell the person
what is next is in where-am-i, at the four lines above. plan-increments says when to use it ("what to do next, in
what order") and names no reply of `what_next`; `AGENTS.md` and `POINTER.md` do not name the tool.

With step 7's five the texts as they are to be served differ from reflow2 0.105.0's by 157 changes: the 148 that
stand, step 6's 4 and these 5. The sixteen texts were read again for the step, on 2026-12-17. A requirement is
accepted in capture-intent (line 174, and line 176 for `add_requirement`) and an idea in brainstorm (lines 78 and
183); work scheduled nowhere is looked for in plan-increments (line 127); and `loop_status`'s open increments are
read back in where-am-i (lines 66 and 242). Three more sentences name an accepting tool and are left as reflow2 has
them, since none tells how to accept: revise-design line 67 names the two status tools for any move of a status, hub
line 176 moves a decision to `superseded`, and `AGENTS.md` line 449 lists the statuses a requirement may hold. An
accept made by following any of them is still asked by the reply.

With step 8's five the texts as they are to be served differ from reflow2 0.105.0's by 162 changes: the 148 that
stand, step 6's 4, step 7's 5 and these 5. The sixteen texts were read again for this step too, on 2026-12-17, for
every sentence that tells the reader to mark a capability built, to replace one, or to read the finding
`unmotivated_capability`. A capability is marked built in `AGENTS.md` (lines 452 to 454) and in adopt (lines 135 to
141), and moved up to what the evidence shows in detect-and-ask (line 169); what replacing one leaves is told in
capture-intent (lines 129 and 130) and in revise-design (lines 109 to 111). Each of the five gets one sentence more.
The sentence of revise-design follows one that an earlier change reworded, the change at its line 109, which took a
skill pointer out; so it is set out as a change on top of that one, with the earlier change's words as its before.
Eight other places are left as they stand, since none tells how to mark a capability built or says more than the
reply now says: detect-and-ask line 160, the row for the finding itself, which already says what to do and what not
to; adopt lines 202 and 298, which name the finding as the engine of Phase 3 and say the deferral marker quiets it,
and the marker quiets the line the same way; and `AGENTS.md` lines 463 and 475, revise-design line 69,
capture-intent line 119 and capture-session line 148, which name `set_capability_status` or `replaces` in passing. A
write made by following any of them is answered by the reply all the same.

**Since 2026-12-18, for what the closing audit of the increment "a change leaves something owed" left owed.**
Interface 10, section 9, names the fields and arguments flo2-core added that no sentence of the texts reads yet, and
the skill each belongs in. Step 1 of build 6 writes them, by rule 5 of section 3: one sentence or a few added beside
the sentence that tells the reader to make the call, and nothing of reflow2's advice removed. They are counted apart
from the 169, as the steps above are.

| What is added | Where the paragraph puts it | Changes |
|---|---|---|
| `detect_gaps`, the field `unanswered`; `acknowledge_gaps`, the field `recorded_answers` | detect-and-ask, where it answers gaps | 2 (lines 52 and 227) |
| `loop_status`, the fields `unanswered` and `carriers_overdue` | where-am-i, where it reads the loop | 2 (lines 65 and 203) |
| `loop_status`, the field `carriers_overdue` (and `unanswered` in passing) | adopt and capture-session, where they carry the build back | 2 (adopt 193; capture-session 256) |
| every write, the field `left_unanswered` | revise-design and capture-intent, where they change words | 2 (revise-design 43; capture-intent 115) |
| every write, the field `with_no_module` | capture-intent, adopt and genesis, where they add a function; and where-does-it-go's walk (section 6) | 3 (capture-intent 91; adopt 141, on top of the change at that line; genesis 106) |
| `plan_epoch`, the argument `steps` and the field `plan`; every write, the argument `working_on` | plan-increments, where it builds the plan | 1 (line 99) |
| `propagate_from`, the field `increments_reached` | revise-design, where it runs the walk first; and where-does-it-go's step 3 (section 6) | 1 (line 23) |
| `export_graph`, the argument `words_and_answer_stamps` and the field `unanswered_left_out` | wherever a text tells how to export a design: only build-gate does (section 6) | 0 here |
| the member `who_acted`, beside reflow2's fields where a reply shows who wrote something with no agent named (build 7, step 7, 2026-12-21) | wherever a text tells the reader to read who wrote a record or through which agent: none does. The texts that name `answered_by` (detect-and-ask, lines 198 and 210; `AGENTS.md`, line 409) tell what to pass, and the reply says the rest | 0 here |

So with these 13 the texts as they are to be served differ from reflow2 0.105.0's by 175 changes: the 148 that
stand, the 4 of step 6, the 5 of step 7, the 5 of step 8 and these 13. The fourteen texts and `AGENTS.md` were read
again for each call, on 2026-12-18. The same calls are named in other places, and those are left as reflow2 has
them, because each names the call in passing or for another purpose and does not tell how to read its reply:
`propagate_from` in root-cause (lines 139 and 155), hub (lines 85 and 86), link-artifacts (line 81) and `AGENTS.md`
(lines 320 and 429); `loop_status` as the closing pulse-check in brainstorm, capture-intent, hub, jot, optimize,
plan-increments and root-cause; `acknowledge_gaps` in adopt (line 224), genesis (line 132) and `AGENTS.md` (lines
286 and 443); and `reconcile_artifacts` and `reconcile_verification` in `AGENTS.md` (line 382), as things to diff. A
reply holds the field whichever sentence led to the call. The two skills kept on 2026-12-18 are not counted here:
each is a text of its own, set out whole in section 6, with its own count there.

**Since 2026-12-22, for a sentence that pointed to a step these changes had removed** (build 8, step 12). One change, in
hub at line 48: it named "the composed check (section 2, step 5)", and that step went with `compose_and_analyse`. It is
counted apart from the 169 too, so the texts as they are served differ from reflow2 0.105.0's by 176 changes: the 175
above and this one.

**Since 2026-12-23, on the owner's word after the stand-in trial** (build 8, step 8). Four changes, three in genesis at
lines 24, 64 and 69 and one in detect-and-ask at line 86: the person is asked what worries them or what could go wrong,
and a round is at most three questions. They are advice of flo2-core's own, and are counted
apart from the 169. So the texts as they are served differ from reflow2 0.105.0's by 180 changes: the 176
above and these four.

**Since 2026-12-23, for the program's own name.** 69 changes in fourteen texts, set out in section 7 and counted
apart from the rest: flo2-core calls itself flo2-core. So the texts as they are served differ from reflow2 0.105.0's
by 249 changes: the 180 above and these 69.

**Since 2026-12-23, for the four faults no longer copied.** Three changes, one each in adopt, build-gate and
revise-design, set out in section 8. Build-gate's are counted apart (section 6), so the texts counted here differ from
reflow2 0.105.0's by 251 changes: the 249 above and the two in adopt and revise-design.

**Since 2026-12-23, for the question whether a need must hold no matter what.** Two changes, one each in genesis and
capture-intent, set out in section 9 and counted apart from the 169. So the texts counted here differ from reflow2
0.105.0's by 253 changes: the 251 above and these two.

**Since 2026-12-23, for what a link covers and what a check did not show.** 14 changes in eight texts, set out in
section 10. Where-does-it-go's two are counted apart (section 6), so the texts counted here differ from reflow2
0.105.0's by 265 changes: the 253 above and the other 12.

**Since 2026-12-25, for a step of a line of reasoning.** The 20 changes of 2026-12-03 that dropped such a step, or the
advice around it, were looked at again when `add_inference` was served, the last tool they waited for: 15 are withdrawn,
so the text stays as reflow2 has it (AGENTS.md 257, 277, 278 and 279; brainstorm 198, 207 and three at 208;
capture-intent three at 59, 84 and 180; root-cause 261), and five stay with reflow2's words back but for the program's
name (brainstorm 199, capture-intent 58) or for the two links named as items of `draw_edges` (AGENTS.md 280, brainstorm
209, capture-intent 59). So 133 of the 169 changes stand, and the texts counted here differ from reflow2 0.105.0's by 250
changes: the 265 above less these 15.

**Since 2026-12-25, for the four skills on arguments and proofs.** 60 changes, set out in section 11 and counted apart:
10 in design-an-argument, 13 in design-a-proof, 12 in design-a-phenomenon and 25 in work-a-proof-hole.

## 3. The rules applied

1. **A link tool that `draw_edges` also runs becomes a `draw_edges` item** (S1): "call `satisfies`" becomes
   "a `satisfies` item of `draw_edges`". An item names its helper by that tool's name (`DrawEdgeItem.tool`,
   `bulk_edges.rs` 150-157), and `draw_edges` runs 30 of them (`HELPERS`, `bulk_edges.rs` 60-91).
2. **A record with no kept tool of its own is made with `create_node` and its type** (S1): "`add_flow`"
   becomes "`create_node` with type `Flow`". (The example was `add_component` until 2026-12-15, when that tool was
   served and its changes were withdrawn.)
3. **A tool that is not kept and has no kept way is removed; where a kept report says the same, the text points
   at it** (S1). It points only where reflow2's source shows the kept report carries it; each change says where.
4. **A step that writes a line of reasoning is dropped** (the owner's ruling of 2026-12-03,
   [the reasoning rules](reasoning-rules.md), section 5): brainstorm and intent capture drop the step that records
   a consequential choice as a chain; root-cause keeps recording the cause as a dated finding with its cause link
   and evidence, and drops the chain. Sentences that read a requirement's reason to exist, or argue a link by a
   step, go too: interface 4 and detailed design 7 already say flo2-core does not work those out.
   Withdrawn on 2026-12-25, with the evaluator, `reasoning_report` and `add_inference` carried: each is back in
   reflow2's words (section 2, the last paragraph).
5. **A sentence that says how to read a kept tool's reply takes in a field flo2-core adds to that reply** (added
   2026-12-16, with the first such field a skill reads back). The sentence is reworded, or one is added beside it,
   so that the text tells the reader what the field holds, where it stands beside what reflow2 answers, and what to
   say when it is absent. Nothing of reflow2's advice is removed by this rule. Each such change names the step that
   added the field and is open to the owner's objection as that step's choices are.
   Since 2026-12-17 (step 7) the rule also covers a sentence that tells how to make a call, when
   flo2-core adds an argument to that call whose absence the reply then asks about: the sentence is told of the
   argument, so that a reader who follows the text is not asked by every reply.
   Since 2026-12-17 (step 8) the rule also covers a sentence that tells the reader to make a write
   whose reply may then hold such a field: one sentence is added beside it, which says what the reply may say and
   what to do then.

**Seven of the helper's changes were corrected.** Six (in brainstorm, intent capture and the opening
instructions, two each) kept a sentence reading a requirement's reason to exist and one arguing a link by a step;
both rest on the evaluator flo2-core does not carry, so both are removed. One (plan-increments, closing an
increment) used `add_epoch` without the name, type and sequence it needs.

## 4. The five questions put to the owner

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided. The changes in section 5
are written as decided; a change a question covers says so.

1. **The build check and the names of `draw_edges`'s items.** Choice S2 fails the build on "a backquoted tool name
   in any text that is not a served tool". A `draw_edges` item is named by a reflow2 tool name that is not served
   (`satisfies`, `deploy_to`, and 28 others), so rule 1 above writes names the check would refuse.
   **Recommendation: the check also accepts the 30 names `draw_edges` takes as items**, and still fails on every
   other reflow2 tool name that is not served. One sentence each in interface 16, rule 3, and in detailed
   design 10, choice S2. The other way, writing item names without backquotes, would make the texts harder to
   follow and leave the names unchecked. Made: interface 16, rule 3 and section 6; detailed design 10, choice S2.
2. **Pointers to a skill flo2-core does not serve** (23 changes). S1 decides tools, not skills. The
   skills named: report-friction and impact-check (4 each), establish-taxonomy and check-health (3 each), ci-gate,
   retire-from-design and link-projects (2 each), governance-proposal and kpp-proposal (1 each).
   **Recommendation: point at one of the fourteen where it does that job, otherwise remove the pointer and keep
   the advice where it stands on its own**, as written below.
3. **A kept tool does most of the job** (11 changes). For example, `loop_status` gives the two counts
   `repair_report` gave, but not its list (that change was withdrawn on 2026-12-15, when the tool was served);
   `graph_report` gives the five worst drifts `dimension_drifts` listed;
   `set_verification_status` writes a result but keeps no record of the difference `reconcile_verification` kept.
   **Recommendation: point at the kept tool, as written below.** Each change's note says what is lost.
4. **Nothing kept does it** (11 changes). The largest is section 4b of plan-increments, how to close an
   increment that will not arrive (16 lines, `close_increment`; the section is back since 2026-12-16, when the
   tool was served). The others: going back on an accepted choice
   (`fork_point`, `reopen_choice`; the new decision is kept, through `add_decision` with `replaces`), the region
   sweep (`coverage_report`), ranked link candidates (`relation_candidates`), the change log of a hosted member
   (`changelog_view`), findings a change has overtaken (`invalidated_findings`), the skill listing
   (`list_skills`), and the record of what a new component or design rule replaces (`create_node` takes no
   `replaces`). **Recommendation: removed, as S1 says.**
5. **Advice about a chain that names no tool** (4 changes, removed until 2026-12-25). A chain can still arrive in a
   design by import, so this advice could be kept. **Recommendation: removed**, because the step it advises on is
   no longer taught. (Back since 2026-12-25, when the step is taught again.)

## 5. Every change, text by text

### AGENTS.md (`texts/AGENTS.md`)

**Line 23** · `find_skills` · removed

```diff
- `find_tools`
- takes a job description in your own words — *"compose a prompt for a model that turns what a person
- said into design entries"*, *"the slice of the design relevant to this sentence"* — and
- `find_skills` does the same for skills.
+ `find_tools`
+ takes a job description in your own words — *"compose a prompt for a model that turns what a person
+ said into design entries"*, *"the slice of the design relevant to this sentence"*.
```

> find_skills (crates/reflow2-mcp/src/tools/skills_tools.rs:180) is not kept, and find_tools ranks tools only, not skills (crates/reflow2-mcp/src/tools/query.rs:1211-1228). The served instructions still carry a one-line trigger per skill (crates/reflow2-mcp/src/skills.rs:335-345).

**Line 119** · `list_skills` · removed · question 4

```diff
- - `list_skills` — the catalogue, with the trigger conditions that say when each one applies.
```

*Removed.*

> list_skills (crates/reflow2-mcp/src/tools/skills_tools.rs:119) is not kept. The handshake still names each skill with a short trigger (skills.rs:335-345, which itself says '`list_skills` has full triggers; `find_skills` finds one by its job' and needs the same change in flo2-core's code), and line 122 already says so; 'without listing' there then refers to nothing.

**Line 149** · `detect_defects`, `check-health` · removed + skill pointer · question 2

```diff
- One script, three events — at session start it prints the orientation reminder; after
-    each tool call it counts reflow2 graph writes (a `loop_status` / `detect_gaps` /
-    `detect_defects` call resets the count); and when a session tries to finish with writes
-    nobody checked, it blocks the stop **once** with what to do (`loop_status`, then
-    detect-and-ask / check-health if debt is named).
+ One script, three events — at session start it prints the orientation reminder; after
+    each tool call it counts reflow2 graph writes (a `loop_status` / `detect_gaps` call resets the count); and when a session tries to finish with writes
+    nobody checked, it blocks the stop **once** with what to do (`loop_status`, then
+    detect-and-ask if debt is named).
```

> Describes reflow2's kit hook script tools/loop_nudge.py: whether flo2-core ships it, and which calls it counts, is outside S1. detect_defects has no kept equivalent (only counted, crates/reflow2-core/src/report.rs:473); no one of the 14 checks structural health.

**Line 217** · `add_component`, `add_interface` · withdrawn on 2026-12-15 (build 5 step 16)

*No change: the text stays as reflow2 has it.*

```diff
  `add_requirement` (what must be true), `add_capability` (what the system does),
       `add_component` (what part owns it), `add_interface` (the contract where two components
       meet — an API, event, data feed, save format, physical or human connection point).
```

> As agreed on 2026-12-05 the two were named as `create_node` with a type, because add_component and add_interface (crates/reflow2-mcp/src/tools/capture.rs) were not kept. Both are kept since 2026-12-14 and served since build 5 step 16, so the text is not changed.

**Line 220** · `satisfies`, `allocate`, `contains`, `provides`, `consumes` · draw_edges item

```diff
- Link the golden thread: `satisfies` (Capability→Requirement), `allocate`
-      (Capability→Component), `contains` (Project→child), and `provides`/`consumes`
-      (Component→Interface) for **both** sides of every contract.
+ Link the golden thread with `draw_edges`, one item each: `satisfies` (Capability→Requirement), `allocate`
+      (Capability→Component), `contains` (Project→child), and `provides`/`consumes`
+      (Component→Interface) for **both** sides of every contract.
```

**Line 239** · `add_flow`, `part_of_flow` · create_node + draw_edges item

```diff
- model it as a `Flow`: `add_flow`, then `part_of_flow` for each step with
-      its `step_order`.
+ model it as a `Flow`: `create_node` with type `Flow`, then a `part_of_flow` item of `draw_edges` for each step with
+      its `step_order`.
```

> `step_order` is an argument of the part_of_flow helper (PartOfFlowReq: capability_id, flow_id, step_order, puts_together, closes; crates/reflow2-mcp/src/service.rs).

**Line 242** · `flow_report` · removed

```diff
- `flow_report` reads it back —
-      its cycles are the process's design, not defects, and anything it confesses (an unmatched
-      entry point, unordered steps, unroled transitions) is a gap in the model to fix.
```

*Removed.*

> flow_report (crates/reflow2-mcp/src/tools/capture.rs:3338) has no kept equivalent. The sentence before it (TRIGGERS edges with a `role`) stays.

**Line 252** · `constrains` · draw_edges item

```diff
- When that limit **is** a **numeric budget** — a mass budget, an end-to-end latency, a cost
-      cap — add `quantity` (unit-bearing: `mass_kg`, `latency_ms`), `limit` and `direction`, then
-      attach each spender with `constrains` (+ its `contribution` and `basis`).
+ When that limit **is** a **numeric budget** — a mass budget, an end-to-end latency, a cost
+      cap — add `quantity` (unit-bearing: `mass_kg`, `latency_ms`), `limit` and `direction`, then
+      attach each spender with a `constrains` item of `draw_edges` (+ its `contribution` and `basis`).
```

> `contribution` and `basis` are arguments of the constrains helper (ConstrainsReq: constraint_id, constraint_type, target_type, target_id, contribution, unit, source, basis, measured_at, note; crates/reflow2-mcp/src/service.rs).

**Line 254** · `budget_report` · removed · question 3

```diff
- `budget_report`
-      answers whether it fits — honestly: an unstated contribution makes the verdict
-      `incomplete`, never a quietly partial sum.
```

*Removed.*

> budget_report (crates/reflow2-mcp/src/tools/capture.rs:3869) is not kept. closure_report (kept) runs it inside its budgets leg (crates/reflow2-core/src/closure.rs:702-820) but reports only the leg's counts and worst offender, not one budget's total and `incomplete` verdict, so it is not pointed at.

**Line 257** · `add_inference`, `root-cause`, `brainstorm`, `capture-intent` · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  - **When you make a consequential recommendation** — a decision the person will act on, a
       cause you pin down, a choice you settle — record it as an inference chain (`add_inference`):
       the premises (each one a record the person can point at), the rule (all, any one, or k of
       n), and the conclusion. A Decision may be a chain's conclusion when its premises are
       checkable; once the owner accepts it, the acceptance and the chain's own verdict read side by
       side. A counter-argument is a statement of its own that CONTRADICTS the claim, never a
       ChangeEvent. Everything else stays prose — the chains that matter are not buried
       among chains that don't. The chain is your stated argument, made so that every step can be
       checked; it is not a transcript of how you reached it. Never say "this is how the AI
       thought" — say "every step can be checked." A short rationale paragraph may stay beside the
       chain for the reader. The three skills that produce the most consequential recommendations
       — **root-cause**, **brainstorm** and **capture-intent** — each name their own moment.
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 277** · no tool named · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  A requirement's reason to exist is the Decision it is GOVERNED_BY: record the choice as a Decision (concluded by its chain when its premises are checkable), draw `governed_by` from the requirement to it, and set the requirement's lineage `derived`, which covers both a technical necessity the Decision forced and the owner's words chosen through it.
```

> Reworded until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 278** · no tool named · reasoning (2026-12-03) · question 5 · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  Never make the requirement the chain's conclusion: why it exists and whether it is delivered stay two claims.
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 279** · `reasoning_report` · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  `get_node` and `reasoning_report` read it back as `reason_to_exist`, and a change that breaks the Decision's support names the requirement (`propagate_from`, `reasons_to_exist_lost`).
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 280** · `satisfies`, `depends_on` · reasoning (2026-12-03) · put back on 2026-12-25 · draw_edges item

```diff
- To argue for an edge, record the claim as a statement of its own ("X satisfies Y", `statement_kind: proposition`), conclude it with a step over what the claim rests on, and name it on the edge with `argued_by` (`satisfies` and `depends_on` take it; `satisfies` also takes `evidence`).
+ To argue for an edge, record the claim as a statement of its own ("X satisfies Y", `statement_kind: proposition`), conclude it with a step over what the claim rests on, and name it on the edge with `argued_by` (the `satisfies` and `depends_on` items of `draw_edges` take it; `satisfies` also takes `evidence`).
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are back, with the two links named as items of `draw_edges`.

**Line 285** · `reviewed_gaps` · removed

```diff
- If the user judges a
-    gap acceptable, record that with `acknowledge_gaps` (+ their reason) so it moves to
-    `reviewed_gaps` — the open list must keep meaning "still needs attention".
+ If the user judges a
+    gap acceptable, record that with `acknowledge_gaps` (+ their reason) so it leaves `detect_gaps` — the open list must keep meaning "still needs attention".
```

> reviewed_gaps (crates/reflow2-mcp/src/tools/coherence.rs:2032) has no kept equivalent; acknowledge_gaps still takes the gap off the open list.

**Line 324** · `check-health`, `detect_defects`, `propose_heal`, `apply_heal` · skill pointer + removed · question 2

```diff
- After any structural change, and before a build push, run the
-    **check-health** skill: `detect_defects` → `propose_heal` → `apply_heal`. It finds defects in
-    the design's *shape* rather than its meaning — circular dependencies, single points of
-    failure, disconnected clusters, duplicates. Only `duplicate` is machine-fixable; everything
-    else is a design decision `propose_heal` leaves in `generated_content` for the user, so read
-    `requires_human_review` and `skipped_operations` before acting.
```

*Removed.*

> No one of the 14 checks structural health, and none of detect_defects, propose_heal, apply_heal is kept or has a kept equivalent (defects are only counted: loop_status structural_defects, crates/reflow2-core/src/report.rs:473; graph_report defect_count :354). The step's heading '5. **Keep it healthy.**' and its last sentence (next unit) stay.

**Line 329** · `hierarchy_issues`, `dimension_drifts` · pointed at detect_gaps + pointed at graph_report · question 3

```diff
- `graph_report` answers "what
-    should I look at?"; `hierarchy_issues` and `dimension_drifts` surface decomposition and
-    quality drift.
+ `graph_report` answers "what
+    should I look at?" and lists the steepest quality drift (`declining`); `detect_gaps`
+    surfaces decomposition issues.
```

> hierarchy_issues: detect_gaps raises every hierarchy issue as a gap (crates/reflow2-core/src/detect.rs:6707-6760). for dimension_drifts: graph_report's `declining` carries only the top 5 drifts (TOP_N, crates/reflow2-core/src/report.rs:26, :2334-2340), and dimension_drifts could be asked for one node on one dimension.

**Line 360** · `report-friction` · skill pointer · question 2

```diff
- Run the **report-friction** skill. It writes a report redacted of the user's design content and
- offers to file it; it never files anything without asking, and it does not interrupt the work —
- note the friction, carry on, raise it at a natural break.
```

*Removed.*

> no one of the 14 writes and files a redacted report on the tool itself. capture-session records hand-rolled work against the tool as a finding (its manual-work section, lines 215-247: tool_missing / tool_not_found / tool_refused) but keeps it in the design and files nothing, so it is not proposed. The section's first paragraph (lines 355-358) and the sentence after (362-364) stay; the owner may want the section pointed at flo2-core's own channel.

**Line 382** · `compare_designs` · removed · `reconcile_verification` put back on 2026-12-15 (build 5 step 13)

```diff
- The graph against the committed export
-   (`compare_designs`), the design against the files on disk (`reconcile_artifacts`), what you
-   recorded against what a real run reported (`reconcile_verification`).
+ The design against the files on disk (`reconcile_artifacts`), what you
+   recorded against what a real run reported (`reconcile_verification`).
```

> compare_designs (crates/reflow2-mcp/src/tools/exchange.rs:670) is not kept, and no kept tool compares the graph with an export. As agreed on 2026-12-05 the clause on reconcile_verification (assure.rs:511) went too; it is kept since 2026-12-14 and served since build 5 step 13, so that clause is reflow2's again.

**Line 390** · `coverage_report` · withdrawn on 2026-12-15 (build 5 step 14)

*No change: the text stays as reflow2 has it.*

```diff
  `coverage_report` exists for exactly this question, and it only ever
    answers as wide as the sweep you hand it.
```

> As agreed on 2026-12-05 this was removed, because coverage_report (crates/reflow2-mcp/src/tools/assure.rs:815) was not kept and no kept tool takes a sweep of paths and names what no registered file claims. It is kept since 2026-12-14 and served since build 5 step 14, so the text is not changed.

**Line 395** · `report-friction` · skill pointer · question 2

```diff
- **reflow2 is still being built** — if you find it silent about
- something it should have caught, that is as worth reporting as anything that blocked you, and the
- same **report-friction** skill carries it.
+ **reflow2 is still being built** — if you find it silent about
+ something it should have caught, that is as worth reporting as anything that blocked you.
```

> No one of the 14 files friction; see line 360.

**Line 429** · `detect_defects`, `propose_heal`, `evaluate_allocation`, `propose_allocation`, `hierarchy_issues`, `dimension_drifts`, `flow_report`, `budget_report` · removed

```diff
- - **Detect / analyze:** `detect_gaps`, `propagate_from` (from seed ids, or one recorded change's
-   id), `graph_report` (`format` `markdown` for a document), `detect_defects`, `propose_heal`,
-   `evaluate_allocation`, `propose_allocation`, `hierarchy_issues`, `dimension_drifts` (the whole
-   design, or one node on one dimension), `flow_report` (a process read back as facts — steps, roled transitions,
-   cycles reported never judged), `budget_report` (a budget rolled up honestly — total, worst
-   dependency path, and `incomplete` when any contribution is unstated).
+ - **Detect / analyze:** `detect_gaps`, `propagate_from` (from seed ids, or one recorded change's
+   id), `graph_report` (`format` `markdown` for a document).
```

> None of the eight is kept. Not re-pointed in a list of tools: evaluate_allocation's summary already rides graph_report (`allocation`, crates/reflow2-core/src/report.rs:274-289, :2312), hierarchy_issues' findings ride detect_gaps, and dimension_drifts' top 5 ride graph_report (`declining`), and both kept tools are already in the list.

**Line 435** · `contain_component`, `hierarchy_issues` · draw_edges item + pointed at detect_gaps · `add_component` put back on 2026-12-15 (build 5 step 16)

```diff
- `contain_component` nests one Component inside another (the assembly
-   spine). Set `level` on `add_component` — `component` (default), `subsystem`, `system`,
-   `system_of_systems`, `enterprise` — and nest one level at a time; `hierarchy_issues` compares
-   the levels either side and will otherwise report every nesting as a mismatch.
+ A `contain_component` item of `draw_edges` nests one Component inside another (the assembly
+   spine). Set `level` on `add_component` — `component` (default), `subsystem`, `system`,
+   `system_of_systems`, `enterprise` — and nest one level at a time; `detect_gaps` compares
+   the levels either side and will otherwise report every nesting as a mismatch.
```

> `level` is a Component property (schema/structure.yaml:20). detect_gaps raises the level checks as gaps (level_mismatch, unknown_level…; crates/reflow2-core/src/detect.rs:6707-6760). As agreed on 2026-12-05 the level was set with `create_node`; add_component is kept since 2026-12-14 and served since build 5 step 16, so its clause is reflow2's again.

**Line 445** · `withdraw_question` · create_node · question 3

```diff
- `withdraw_question`
-   retires one overtaken by events.
+ `create_node` with type `Question`, its `question_id` as `id` and `status: withdrawn` in `props`
+   retires one overtaken by events.
```

> withdraw_question only rewrote the Question node's `status` to `withdrawn`, keeping its other properties (set_question_status, crates/reflow2-core/src/detect.rs:2727, 2771-2793); create_node merges the same way and Question.status allows `withdrawn` (schema/core.yaml:327). It took a `gap_id`; open_questions returns each question's `question_id` (AskedRecord, detect.rs:1404).

**Line 454** · `set_capability_status`, `add_capability` · a sentence added for `built_with_no_requirement` · added 2026-12-17 (increment "increments have teeth", step 8) · rule 5

```diff
  - **Capability lifecycle:** `set_capability_status` — `planned` / `in_progress` / `realized` /
    `verified`. `add_capability` also takes `status` directly, which is what you want when recording
-   something that already exists: leaving it at the default describes a running system as unbuilt.
+   something that already exists: leaving it at the default describes a running system as unbuilt.
+   On a design with an open increment, a write that leaves a capability `realized` or `verified`
+   with no requirement behind it (no SATISFIES link) says so in its reply: `increment` then holds
+   `built_with_no_requirement`, which names the capability. The write was made. Ask the person
+   which need it serves and draw the link (`draw_edges` with a `satisfies` item), or whether it
+   should go; never write a requirement from the capability's own description to quiet the line.
```

> The owner's settled choice of 2026-12-16: a function marked built with no requirement behind it is named in the reply to the write, in one line, and the write is never refused. flo2-core's reply to such a write holds `built_with_no_requirement` in `increment`, on a design with an open increment (interface 10, section 11, "Every write: what `increment` says of a function built with no requirement"). reflow2 0.105.0's replies say nothing of it; the function shows there only in `detect_gaps`, as `unmotivated_capability` (crates/reflow2-core/src/detect.rs, `detect_unmotivated_capabilities`). reflow2's sentences are unchanged.

**Line 455** · `set_provenance` · create_node

```diff
- - **Recording an existing system:** `set_provenance` on a `Requirement`, `Capability`, `Component`
-   or `Interface` — `authored` (someone stated it) / `inferred` (you read it out of the code) /
-   `planned` / `healed` / `reconciled` / `imported`.
+ - **Recording an existing system:** `create_node` with the node's type and id and `provenance` in `props`, on a `Requirement`, `Capability`, `Component`
+   or `Interface` — `authored` (someone stated it) / `inferred` (you read it out of the code) /
+   `planned` / `healed` / `reconciled` / `imported`.
```

> set_provenance only wrote the `provenance` property (crates/reflow2-mcp/src/tools/capture.rs:2832-2857); it is a property of all four types (schema/core.yaml:76, functional.yaml:23, structure.yaml:24, :114), and create_node merges.

**Line 462** · `add_project`, `contain_component`, `set_provenance`, `add_flow`, `part_of_flow`, `constrains`, `satisfies`, `allocate`, `contains`, `provides`, `consumes`, `apply_heal` · create_node + draw_edges item + removed · `add_component` and `add_interface` put back on 2026-12-15 (build 5 step 16)

```diff
- - **Build:** `add_project`, `add_requirement`, `add_capability`, `add_component`,
-   `contain_component`, `set_requirement_status`, `set_capability_status`, `set_provenance`,
-   `add_interface`, `add_flow`, `part_of_flow`, `add_constraint`, `constrains`, `satisfies`,
-   `allocate`, `contains`, `provides`, `consumes`, `create_node`, `create_edge`, `get_node`,
-   `scan_nodes`, `delete_node`, `delete_edge`, `apply_heal`.
+ - **Build:** `add_requirement`, `add_capability`, `add_component`, `set_requirement_status`,
+   `set_capability_status`, `add_interface`, `add_constraint`, `create_node` (a `Project` or `Flow`, and a node's
+   `provenance`), `draw_edges` (items `contain_component`, `part_of_flow`, `constrains`, `satisfies`,
+   `allocate`, `contains`, `provides`, `consumes`), `create_edge`, `get_node`, `scan_nodes`,
+   `delete_node`, `delete_edge`.
```

> The list is rebuilt rather than edited name by name: kept tools in their order, the four types without a kept constructor under create_node, the eight helpers under draw_edges, apply_heal removed. As agreed on 2026-12-05 a `Component` and an `Interface` were under create_node too; add_component and add_interface are kept since 2026-12-14 and served since build 5 step 16, so both are back in reflow2's order and two types are left under create_node.

**Line 484** · `add_environment`, `add_resource`, `deploy_to`, `require_resource`, `release_includes`, `release_report`, `reconcile_deployment` · create_node + draw_edges item + removed · `reconcile_verification` put back on 2026-12-15 (build 5 step 13)

```diff
- - **Verify & operate:** `add_verification` (its `verifies` says what it checks),
-   `set_verification_status`, `add_release`,
-   `add_environment`, `add_resource`, `deploy_to`, `require_resource`, `release_includes`,
-   `release_report`, `reconcile_verification`, `reconcile_deployment` — the last two feed
-   *reality* back in: what a real test run reported per check, and what you observed running per
-   environment, each compared against what the design records. A recorded divergence nags as a
-   gap until the record or the reality is fixed and a later observation agrees.
+ - **Verify & operate:** `add_verification` (its `verifies` says what it checks),
+   `set_verification_status`, `add_release`, `create_node` (an `Environment` or a `Resource`),
+   the `deploy_to`, `require_resource` and `release_includes` items of `draw_edges`, and
+   `reconcile_verification` — it feeds
+   *reality* back in: what a real test run reported per check, compared against what the design
+   records. A recorded divergence nags as a
+   gap until the record or the reality is fixed and a later observation agrees.
```

> release_report (crates/reflow2-mcp/src/tools/operate_tools.rs:428) and reconcile_deployment (operate_tools.rs:645) have no kept equivalent. As agreed on 2026-12-05 the clause about 'the last two' ('feed *reality* back in… a later observation agrees') went with reconcile_verification (assure.rs:511) and reconcile_deployment. **Put back on 2026-12-15 (build 5 step 13)** for reconcile_verification, which is served: the clause is reflow2's, said of the one tool, without the half about what was observed running per environment (reconcile_deployment's). `verifies` here is add_verification's argument (VerificationReq, service.rs:3498) and is unchanged.

**Line 490** · `reconcile_verification` · withdrawn on 2026-12-15 (build 5 step 13)

*No change: the text stays as reflow2 has it.*

```diff
  **After any real
    test run, call `reconcile_verification` with the outcomes** — a status written once and
    believed forever is how a design erodes into fiction.
```

> As agreed on 2026-12-05 (question 3) this pointed at set_verification_status, which writes one status and keeps no record of a divergence. reconcile_verification is kept since 2026-12-14 and served since build 5 step 13, so the sentence is not changed.

**Line 495** · `reviewed_gaps`, `withdraw_gap_acknowledgement` · removed + pointed at set_decision_status

```diff
- - **Ask the user:** `gap_to_prompt`, `acknowledge_gaps`, `reviewed_gaps`,
-   `withdraw_gap_acknowledgement`.
+ - **Ask the user:** `gap_to_prompt`, `acknowledge_gaps`, and `set_decision_status` `superseded` on a gap's
+   `decision:ack:…` Decision to withdraw its acknowledgement.
```

> withdraw_gap_acknowledgement only set the acknowledgement Decision `decision:ack:<gap id without gap:>` to `superseded` (crates/reflow2-core/src/detect.rs:2008-2013, :2324-2337); set_decision_status (kept; SetDecisionStatusReq: decision_id, status, approver, acted_at, chose, name) does the same, and Decision.status allows `superseded` (schema/structure.yaml:172). reviewed_gaps has no kept equivalent.

### POINTER.md (`texts/POINTER.md`)

**Line 24** · `list_skills` · removed · question 4

```diff
- 2. **`list_skills`** — the workflows available (capturing intent, surfacing gaps, checking health,
-    adopting an existing codebase, and more), each with the situation it applies to.
```

*Removed.*

> list_skills (crates/reflow2-mcp/src/tools/skills_tools.rs:119) is not kept; the handshake's one-line trigger per skill, which lines 28-29 already name, is what remains. Removing the item leaves the next one numbered 3 (line 26) and 'without listing' (line 29) pointing at nothing; 'checking health' in the removed text named check-health, not among the 14.

### The skill list in the opening instructions (code)

**Line 336** · `list_skills`, `find_skills` · removed

```diff
- SKILLS ARE SERVED, NOT INSTALLED, and NOT auto-loaded: read one with `get_skill` before its work (`list_skills` has full triggers; `find_skills` finds one by its job). Use when:
+ SKILLS ARE SERVED, NOT INSTALLED, and NOT auto-loaded: read one with `get_skill` before its work. Use when:
```

> Not in a text file: this sentence is built in code (catalogue(), skills.rs 335-347) and heads the list of skills every new connection is given. Neither tool is among the 66; get_skill's own reply, for a name that is not one of the fourteen, lists the fourteen.

### adopt (`texts/skills/adopt/SKILL.md`)

**Line 37** · `complies_with` · draw_edges item

```diff
- Record it
-   as an `EnvironmentRule` (`rule_type: standard`, with `authority`, `reference` and the `checker`
-   that validates a file) that the Project `complies_with`; if they follow no recognized standard,
-   say so by acknowledging `artifact_standard_undeclared` with that reason.
+ Record it
+   as an `EnvironmentRule` (`rule_type: standard`, with `authority`, `reference` and the `checker`
+   that validates a file) that the Project complies with (`draw_edges` with a `complies_with` item); if they follow no recognized standard,
+   say so by acknowledging `artifact_standard_undeclared` with that reason.
```

**Line 46** · `add_design_rule`, `ci-gate` · create_node + skill pointer · question 2

```diff
- How imports resolve, how tests run, what a commit must carry —
-   the per-repo procedural know-how reflow2 cannot hold because it does no file I/O — goes in as
-   `add_design_rule` with `category` `convention` and `steps` naming the served skills it bears
-   on (adopt, link-artifacts, root-cause, ci-gate); `get_skill` then hands the convention over
-   beside the skill, at the moment it matters, and a convention with no steps comes back as
-   `convention_delivered_nowhere`.
+ How imports resolve, how tests run, what a commit must carry —
+   the per-repo procedural know-how reflow2 cannot hold because it does no file I/O — goes in as
+   `create_node` with type `DesignRule` and props `category` `convention` and `steps` naming the served skills it bears
+   on (adopt, link-artifacts, root-cause, build-gate); `get_skill` then hands the convention over
+   beside the skill, at the moment it matters, and a convention with no steps comes back as
+   `convention_delivered_nowhere`.
```

> add_design_rule checks each name in `steps` against the served skills and tools and refuses an unknown one (DesignRuleReq.steps, crates/reflow2-mcp/src/service.rs:2396); create_node stores the list unchecked. ci-gate is not one of the 14 kept skills, so it leaves the example list (a skill pointer: not decided by S1, the owner's call). Kept on 2026-12-18 as build-gate, and served since step 9 of build 6 (2026-12-20): the pointer is back under that name, as section 6 says.

**Line 51** · `documents` · draw_edges item

```diff
- The instruction file itself (AGENTS.md, CLAUDE.md, a
-   project-local skill) is the thin adapter: register it with `add_artifact` (`document`) and
-   `documents` to the Project with `doc_kind` `agent_instructions`, so the design knows the
-   adapter exists and `reconcile_artifacts` notices when it goes stale; a design with a real
-   number of artifacts and no registered adapter comes back as `agent_instructions_unregistered`.
+ The instruction file itself (AGENTS.md, CLAUDE.md, a
+   project-local skill) is the thin adapter: register it with `add_artifact` (`document`) and
+   `draw_edges` with a `documents` item to the Project with `doc_kind` `agent_instructions`, so the design knows the
+   adapter exists and `reconcile_artifacts` notices when it goes stale; a design with a real
+   number of artifacts and no registered adapter comes back as `agent_instructions_unregistered`.
```

**Line 75** · `contain_component` · draw_edges item

```diff
- Nest what you record with `contain_component`, and give each part a `level`
-   naming a rung on the design's ladder (`Project.decomposition_levels`; absent means the default
-   `component ▸ subsystem ▸ system ▸ system_of_systems ▸ enterprise`).
+ Nest what you record with `draw_edges` `contain_component` items, and give each part a `level`
+   naming a rung on the design's ladder (`Project.decomposition_levels`; absent means the default
+   `component ▸ subsystem ▸ system ▸ system_of_systems ▸ enterprise`).
```

**Line 85** · `hierarchy_issues` · removed

```diff
- Re-run on reflow2 itself with only this
-   step added, the same artifact yielded four rungs, `hierarchy_issues` 0, and no parent over the
-   3–7 span-of-control bound, while the hand-built functional design of the same system exceeded
-   it in four places.
+ Re-run on reflow2 itself with only this
+   step added, the same artifact yielded four rungs, 0 hierarchy issues, and no parent over the
+   3–7 span-of-control bound, while the hand-built functional design of the same system exceeded
+   it in four places.
```

> A past measurement: only the tool's name goes, the figure stays in words. detect_gaps raises the same issues as gaps (crates/reflow2-core/src/detect.rs:6707-6760).

**Line 90** · `contains` · draw_edges item

```diff
- **Every root of the spine is contained by the Project** — `contains` from the Project to each
-   top-level part, including a part that is one indivisible thing with no children.
+ **Every root of the spine is contained by the Project** — `draw_edges` with a `contains` item from the Project to each
+   top-level part, including a part that is one indivisible thing with no children.
```

**Line 96** · `hierarchy_issues` · pointed at detect_gaps

```diff
- And check the result: `hierarchy_issues` reports a `level` that is not a rung
-   on the ladder, a parent that is not exactly one rung above its child, and a box in two boxes.
+ And check the result: `detect_gaps` reports a `level` that is not a rung
+   on the ladder, a parent that is not exactly one rung above its child, and a box in two boxes.
```

> detect_gaps raises every hierarchy issue as a gap of its own kind (unknown_level, level_mismatch, multiple_parents, missing_intermediate_level, orphan_level, level_spine_disagreement): crates/reflow2-core/src/detect.rs:6707-6760, run from all_gaps at detect.rs:3199. One difference: a gap the user acknowledged leaves detect_gaps.

**Line 124** · `provides`, `consumes` · draw_edges item

```diff
- - **Both sides of every contract** (`provides` / `consumes`) — this is where the structural
-   findings come from.
+ - **Both sides of every contract** (`draw_edges` with `provides` / `consumes` items) — this is where the structural
+   findings come from.
```

**Line 137** · `add_component` · withdrawn on 2026-12-15 (build 5 step 16)

*No change: the text stays as reflow2 has it.*

```diff
  A graph that calls a production system `planned` asserts it is
    unbuilt — so pass `status: "realized"` **in the constructor call** (`add_component`,
    `add_capability`, `add_release` all take it; every constructor of a type that carries a status
    does, and names what omitting it lands).
```

> As agreed on 2026-12-05 add_component was named as `create_node` with type `Component`, because it was not kept. It is kept since 2026-12-14 and served since build 5 step 16, so the text is not changed.

**Line 141** · `add_capability` · a sentence added for `built_with_no_requirement` · added 2026-12-17 (increment "increments have teeth", step 8) · rule 5

```diff
    `add_capability`, `add_release` all take it; every constructor of a type that carries a status
    does, and names what omitting it lands). Omitted, a part lands `planned`, and there is no
-   component status setter to fix it afterwards.
+   component status setter to fix it afterwards. On a design that already holds an open
+   increment, the reply to each such call for a capability then names it under `increment`, in
+   `built_with_no_requirement`: built, and no requirement behind it yet. During an adoption that
+   is expected, and it names what Phase 3 recovers intent for. Answer it there, with the person,
+   never by writing a requirement out of the capability's description; a part left under a
+   `deferred_derivation` marker is not named.
```

> The same member, where adopt tells the reader to record what ships as `realized`. An adoption records built capabilities before their requirements, so each such write would be answered with the line; the sentence says that this is the work of Phase 3 and not a fault, and that the deferral marker of the skill's region mode quiets the line as it quiets the finding (interface 10, section 11, "When it is there"). The bullet after this one sends the first pass through `import_graph`, whose changes are not read, so that pass is answered with no line. reflow2's sentences are unchanged.

**Line 141** · `add_capability` · a sentence added for `with_no_module`, on top of the change at the same line · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
    is expected, and it names what Phase 3 recovers intent for. Answer it there, with the person,
    never by writing a requirement out of the capability's description; a part left under a
-   `deferred_derivation` marker is not named.
+   `deferred_derivation` marker is not named. A capability written this way with no
+   `allocated_to`, on a design that already holds a component or a flow, is also named in the
+   reply's `with_no_module`: no module delivers it yet. Allocate it to the component whose code
+   does it, with an `allocate` item of `draw_edges`, once the recovery shows which; until then
+   it is one more question for Phase 3.
```

> Every write's reply holds `with_no_module` when the write left a function that no module delivers, on a design that holds a component or a flow (interface 10, section 11, "Every write: the reply field `with_no_module`"). An adoption records parts and what they do, often a function before the part it belongs to, so the line comes up; the sentence says what answers it and when. The bullet after this one sends the first pass through `import_graph`, which is not read for the field, so that pass is answered with none. The sentence follows the one step 8 added, so it is set out on top of that change. reflow2's sentences are unchanged.

**Line 162** · `establish-taxonomy` · skill pointer · question 2

```diff
- Before you
-   record them in bulk, decide ONCE how an instance of each is encoded (node type, the
-   discriminator it always carries, the edges every instance has, the name pattern) as an accepted
-   Decision the owner confirms, and govern every instance by it — the **establish-taxonomy**
-   skill.
+ Before you
+   record them in bulk, decide ONCE how an instance of each is encoded (node type, the
+   discriminator it always carries, the edges every instance has, the name pattern) as an accepted
+   Decision the owner confirms, and govern every instance by it.
```

> No one of the 14 decides an encoding per category before bulk capture, so the pointer is removed and the step stays. Not decided by S1.

**Line 173** · `reconcile_dependencies` · removed

```diff
- `reconcile_dependencies` then checks it against what the build resolves.
```

*Removed.*

> No kept tool compares a declared dependency with what the build resolves (crates/reflow2-mcp/src/tools/built.rs:348). upstream_status (kept) answers a different question: whether the other design moved (built.rs:314).

**Line 178** · `detect_defects`, `hierarchy_issues`, `evaluate_allocation` · removed + pointed at detect_gaps + pointed at graph_report · question 3

```diff
- - `detect_gaps` (expect `design_without_intent` first: structure exists, intent does not — that
-   is Phase 3's work, arriving as a question rather than a complaint), `detect_defects`,
-   `hierarchy_issues`, `possible_duplicate` (duplicate implementations are *the* characteristic
-   brownfield defect — confirm with the user before any merge), `evaluate_allocation`.
+ - `detect_gaps` (expect `design_without_intent` first: structure exists, intent does not — that
+   is Phase 3's work, arriving as a question rather than a complaint; it raises the hierarchy issues too),
+   `possible_duplicate` (duplicate implementations are *the* characteristic
+   brownfield defect — confirm with the user before any merge), `graph_report`'s `allocation` (modularity, misplaced capabilities, routing hubs).
```

> detect_defects: no kept tool lists the defects; loop_status and graph_report only count them (crates/reflow2-core/src/report.rs:473 structural_defects, :354 defect_count), so it is removed. hierarchy_issues: detect_gaps raises each issue as a gap (detect.rs:6707-6760). evaluate_allocation: graph_report holds a SUMMARY of the same evaluation (report.rs:2312 calls evaluate_allocation; AllocationSummary at report.rs:274: component_count, modularity, components_with_coupling, misplaced_count, god_components), not the per-component coupling. whether the owner counts that summary as the same report.

**Line 185** · `reconcile_verification` · withdrawn on 2026-12-15 (build 5 step 13)

*No change: the text stays as reflow2 has it.*

```diff
  - **Run the test suite** and feed the real outcomes to `reconcile_verification`
    (`record_events: true`). A recorded `passing` the run fails is the system telling you its own
    documentation lies — the highest-value finding this phase produces.
```

> As agreed on 2026-12-05 (question 3) this pointed at set_verification_status, which records one outcome and compares nothing. reconcile_verification compares the run with every recorded status, puts a recorded 'passing' the run failed first, and keeps each divergence as a DriftEvent (crates/reflow2-mcp/src/tools/assure.rs:511). It is kept since 2026-12-14 and served since build 5 step 13, so the item is not changed.

**Line 188** · `wall_check` · removed

```diff
- - **Hold the structure you recovered against the imports** with `wall_check` once the artifacts are
-   registered: it walks the registered files' imports and reports every coupling your recovered
-   decomposition did not declare, and every declared contract no import backs — at every level, with
-   what it could not read counted, never scored clean. Evidence for the next pass, never written back.
```

*Removed.*

> wall_check reads the registered files' imports (crates/reflow2-mcp/src/tools/built.rs:395); no kept tool does.

**Line 193** · `reconcile_artifacts`, `reconcile_verification` · sentences added for `carriers_overdue` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
  - **Hash what is on disk** and run `reconcile_artifacts` — everything should agree, since you
-   just recorded it; anything that does not is the model wrong on day one.
+   just recorded it; anything that does not is the model wrong on day one. Run it, and
+   `reconcile_verification` above, as complete, recording sweeps (`record_events` and
+   `exhaustive` both true), and after the import, not before: an import clears what each
+   carrier last marked. Until each has run so, `loop_status` holds `carriers_overdue`,
+   counting every recorded change against it, and says the design does not read clean; a
+   look, or a sweep of only some files or checks, leaves it so.
```

> flo2-core marks a complete, recording run of either carrier in the design's `meta`, and `loop_status` holds `carriers_overdue` when either has not run so for more than 10 change records, counting every change record when it never ran here; an import clears both marks (interface 10, section 11, "`loop_status`: the reply field `carriers_overdue`"). Adoption is where both carriers first run, right after the import of line 142, so the order matters here. The text at line 185 already passes `record_events: true` to `reconcile_verification`; `exhaustive` is the other half of what marks a run. reflow2's sentences are unchanged.

**Line 194** · `reconcile_deployment` · removed

```diff
- - **If it is deployed anywhere, observe what actually runs** and feed `reconcile_deployment`.
```

*Removed.*

> No kept tool compares what runs with DEPLOYED_TO (crates/reflow2-mcp/src/tools/operate_tools.rs:645). Phase 4 step 1 (line 221, 're-run the reconcile family — artifacts, verification, deployment') names no tool and is not listed, though two of its three members are gone.

**Line 199** · `satisfies` · draw_edges item

```diff
- Draw a `satisfies` edge only when you can point
-   at the code that satisfies it.
+ Draw a `satisfies` item with `draw_edges` only when you can point
+   at the code that satisfies it.
```

**Line 210** · `why` · skill pointer · question 2

```diff
- The **why** skill (`/why`) interviews them feature by feature and change by
-   change, with the git history setting the questions, and records each reason as recalled. It is
-   a separate skill because it is a different job — it can run without this one, and long after it.
```

*Removed.*

> No one of the 14 interviews the person who designed the system; the pointer is removed and the bold sentence before it stays. Not decided by S1.

**Line 213** · `constrains` · draw_edges item

```diff
- - Found numeric limits (a latency target in a config, a size cap in a comment backed by a
-   test) become budget `Constraint`s with `constrains` contributions.
+ - Found numeric limits (a latency target in a config, a size cap in a comment backed by a
+   test) become budget `Constraint`s with contributions drawn as `draw_edges` `constrains` items.
```

**Line 223** · `detect_defects` · removed

```diff
- Run `detect_gaps` and `detect_defects` and hold every finding to: **true of the system, or
-    an error in the model.**
+ Run `detect_gaps` and hold every finding to: **true of the system, or
+    an error in the model.**
```

> No kept tool lists the defects; loop_status and graph_report only count them (crates/reflow2-core/src/report.rs:473, :354).

**Line 227** · `coverage_report` · withdrawn on 2026-12-15 (build 5 step 14)

*No change: the text stays as reflow2 has it.*

```diff
  Sweep the tree yourself and hand the paths to
     `coverage_report` — reflow2 does no file I/O, so its answer is only as wide as your sweep.
```

> As agreed on 2026-12-05 (question 4) this was removed, because coverage_report (crates/reflow2-mcp/src/tools/assure.rs:815) was not kept and no kept tool takes a sweep of paths and names what no registered file claims. It is kept since 2026-12-14 and served since build 5 step 14, so the text is not changed.

**Line 303** · `coverage_report` · withdrawn on 2026-12-15 (build 5 step 14)

*No change: the text stays as reflow2 has it.*

```diff
  `loop_status` lists the deferrals (`deferrals`) as owed, and
     `coverage_report` with the sweep (`observed`, derived from `git ls-files`) lists what is NOT
     captured at all; without a sweep it says that is not known rather than reading clean.
```

> As agreed on 2026-12-05 this was removed, because coverage_report (crates/reflow2-mcp/src/tools/assure.rs:815) was not kept and no kept tool takes a sweep of paths and names what no registered file claims. It is kept since 2026-12-14 and served since build 5 step 14, so the text is not changed.

**Line 307** · `invalidates` · draw_edges item

```diff
- 5. **Settle a deferral** by recovering the intent (Phase 3) and closing the marker — `valid_to` on
-    the fact, or `invalidates` from the record that answered it — which brings the finding back if
-    the intent is still missing.
+ 5. **Settle a deferral** by recovering the intent (Phase 3) and closing the marker — `valid_to` on
+    the fact, or `draw_edges` with an `invalidates` item from the record that answered it — which brings the finding back if
+    the intent is still missing.
```

### brainstorm (`texts/skills/brainstorm/SKILL.md`)

**Line 45** · `reopen_choice` · removed

```diff
- If they do want to,
-   record it as reopening that node (`reopen_choice`, or a dated note on the node itself),
-   not as a fresh idea beside it.
+ If they do want to,
+   record it as reopening that node (a dated note on the node itself),
+   not as a fresh idea beside it.
```

> reopen_choice minted a new proposed Decision and kept the original accepted (crates/reflow2-mcp/src/tools/assure.rs:738); no kept tool does both. set_decision_status to `proposed` reopens the same node and loses the record that it was settled, so it is not offered. The dated note (replace_text, kept) is the sentence's other way already.

**Line 106** · `register_alternative` · pointed at add_artifact + governed_by · question 3

```diff
- So
- the loop says nothing while you are still thinking, and starts asking the moment the ideas stop
- being ideas: if a brainstormed option grows a design of its own, `register_alternative` makes it a
- fork, and *then* being nudged to choose is correct.
+ So
+ the loop says nothing while you are still thinking, and starts asking the moment the ideas stop
+ being ideas: if a brainstormed option grows a design of its own, an Artifact for it (`add_artifact`, its `location` where that design lives) drawn `governed_by` to the Decision makes it a
+ fork, and *then* being nudged to choose is correct.
```

> An alternative is any Artifact GOVERNED_BY the Decision (alternatives_for, crates/reflow2-core/src/alternatives.rs:253-266), which is what undecided_decision_point counts. register_alternative wrote that pair plus CONTRADICTS to each sibling alternative in one batch and refused a Decision not `proposed` (alternatives.rs:282-345); the two kept tools write the pair without that refusal or the sibling CONTRADICTS. The owner may prefer removing the clause.

**Line 185** · `set_decision_status` · sentences added for `scheduled_for` and `accepted_unscheduled` · added 2026-12-17 (increment "increments have teeth", step 7) · rule 5

```diff
  - **Promoted** → **capture-intent** takes over: Requirements at `proposed`, capabilities, the
    golden thread. The brainstorm Decision stays, now with the road that was taken recorded on it —
-   and **`EVOLVES_INTO`, drawn from the idea to what it became, is how you record that.**
+   and **`EVOLVES_INTO`, drawn from the idea to what it became, is how you record that.**
+   When the person's word settles the idea itself (`set_decision_status` to `accepted`) on a
+   design with an open increment, ask which increment it goes to and pass `scheduled_for` on
+   that call, as capture-intent does for a requirement; with none named, the reply's
+   `increment` asks once in `accepted_unscheduled`. An idea that became an accepted requirement
+   is answered for by that requirement: name the increment on the requirement's accept, and the
+   idea needs none of its own.
```

> The same requirement, for an idea from a brainstorm. flo2-core's `set_decision_status` takes `scheduled_for`, and an idea (a Decision whose `kind` reads `exploratory`) that a write leaves newly accepted and scheduled for nothing is asked about once (interface 10, section 11). The last sentence is the reading's rule that an idea is answered for by what it became: an accepted requirement drawn EVOLVES_INTO from it takes it off the list of what is accepted and scheduled for nothing ("What accepted and scheduled for nothing reads, and what it costs"). reflow2's sentences are unchanged.

**Line 198** · `add_inference` · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  - **A promoted "this follows from those"** — a claim the person says stands because other records hold — is recorded as an **Inference** step (`add_inference`: its premises, its conclusion, and whether all, any one or k of them must hold), not as prose in the idea. capture-intent's routing table has the row.
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 199** · `add_inference` · reasoning (2026-12-03) · put back on 2026-12-25 · its own name

```diff
- - **When the promotion is consequential** — a decision the person will act on now — and the
-   reasoning has premises worth checking, record it as an inference chain (`add_inference`): the
-   premises considered, the rule, and the chosen option as the conclusion.
-   A Decision may be a chain's conclusion when its premises are checkable; once the owner accepts
-   it, reflow2 reads the acceptance and the chain's own verdict side by side, so a first,
-   incomplete chain never makes the decision read unsupported. The chain is the
-   stated argument for the choice, not a summary of the brainstorm — every step can be checked.
-   Everything else from the thinking stays in the brainstorm's own record.
+ - **When the promotion is consequential** — a decision the person will act on now — and the
+   reasoning has premises worth checking, record it as an inference chain (`add_inference`): the
+   premises considered, the rule, and the chosen option as the conclusion.
+   A Decision may be a chain's conclusion when its premises are checkable; once the owner accepts
+   it, flo2-core reads the acceptance and the chain's own verdict side by side, so a first,
+   incomplete chain never makes the decision read unsupported. The chain is the
+   stated argument for the choice, not a summary of the brainstorm — every step can be checked.
+   Everything else from the thinking stays in the brainstorm's own record.
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are back, with the program called flo2-core.

**Line 207** · no tool named · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  - **A requirement the chosen option brings into being** — the owner's words, chosen through the
    Decision — is recorded the same way.
```

> Reworded until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 208** · no tool named · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  A requirement's reason to exist is the Decision it is GOVERNED_BY: record the choice as a Decision (concluded by its chain when its premises are checkable), draw `governed_by` from the requirement to it, and set the requirement's lineage `derived`, which covers both a technical necessity the Decision forced and the owner's words chosen through it.
```

> Reworded until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 208** · no tool named · reasoning (2026-12-03) · question 5 · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  Never make the requirement the chain's conclusion: why it exists and whether it is delivered stay two claims.
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 208** · `reasoning_report` · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  `get_node` and `reasoning_report` read it back as `reason_to_exist`, and a change that breaks the Decision's support names the requirement (`propagate_from`, `reasons_to_exist_lost`).
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 209** · `satisfies`, `depends_on` · reasoning (2026-12-03) · put back on 2026-12-25 · draw_edges item

```diff
- To argue for an edge, record the claim as a statement of its own ("X satisfies Y", `statement_kind: proposition`), conclude it with a step over what the claim rests on, and name it on the edge with `argued_by` (`satisfies` and `depends_on` take it; `satisfies` also takes `evidence`).
+ To argue for an edge, record the claim as a statement of its own ("X satisfies Y", `statement_kind: proposition`), conclude it with a step over what the claim rests on, and name it on the edge with `argued_by` (the `satisfies` and `depends_on` items of `draw_edges` take it; `satisfies` also takes `evidence`).
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are back, with the two links named as items of `draw_edges`.

**Line 228** · `documents` · draw_edges item

```diff
- When the choice rests on numbers, that rationale keeps its math: where each input came from
-   (the person, a cited document, a measured or reported value, never your memory), computed in a
-   calculator helper if one is connected (flo2-calc is one), its kept record registered
-   (`add_artifact`) with `documents` drawn from it to the decision — and if none is, the arithmetic
-   written out.
+ When the choice rests on numbers, that rationale keeps its math: where each input came from
+   (the person, a cited document, a measured or reported value, never your memory), computed in a
+   calculator helper if one is connected (flo2-calc is one), its kept record registered
+   (`add_artifact`) with a `documents` item of `draw_edges` drawn from it to the decision — and if none is, the arithmetic
+   written out.
```

### capture-intent (`texts/skills/capture-intent/SKILL.md`)

**Line 15** · `add_contributor` · create_node

```diff
- `add_contributor` for the person whose design this
- is (`kind: person`, their handle) — and, if you want the split on the record, `add_contributor`
- for yourself (`kind: automated_agent`).
+ `create_node` with type `Contributor` for the person whose design this
+ is (`kind: person`, their handle) — and, if you want the split on the record, `create_node` with type `Contributor`
+ for yourself (`kind: automated_agent`).
```

> `kind` and `handle` are Contributor properties (schema/core.yaml Contributor; ContributorReq, crates/reflow2-mcp/src/service.rs:5422), so they go in create_node's `props`.

**Line 48** · `add_component` · withdrawn on 2026-12-15 (build 5 step 16)

*No change: the text stays as reflow2 has it.*

```diff
  | "the X part", "the bit that does the…" | **Component** → `add_component` |
```

> As agreed on 2026-12-05 add_component was named as `create_node` with type `Component`, because it was not kept. It is kept since 2026-12-14 and served since build 5 step 16, so the text is not changed.

**Line 49** · `provides`, `consumes` · draw_edges item · `add_interface` put back on 2026-12-15 (build 5 step 16)

```diff
- | "where X meets Y", "what we hand over", "the format between us" | **Interface** → `add_interface`, plus `provides` / `consumes` on BOTH sides |
+ | "where X meets Y", "what we hand over", "the format between us" | **Interface** → `add_interface`, plus `draw_edges` with `provides` / `consumes` items on BOTH sides |
```

> add_interface could also draw the two sides in the same call (`provided_by` / `consumed_by`, IdName at crates/reflow2-mcp/src/service.rs:2136); create_node cannot, so the draw_edges items are the only way. add_interface is kept since 2026-12-14 and served since build 5 step 16, so it is named again; `provides` and `consumes` are still run only as draw_edges items.

**Line 50** · `add_flow`, `part_of_flow` · create_node + draw_edges item

```diff
- | "first this, then that", "the steps are…" — an ordered process | **Flow** → `add_flow`, then `part_of_flow` per step |
+ | "first this, then that", "the steps are…" — an ordered process | **Flow** → `create_node` with type `Flow`, then `draw_edges` with a `part_of_flow` item per step |
```

**Line 51** · `constrains` · draw_edges item

```diff
- | "it may only be A, B or C" — a closed set of permitted values, an enum, a status list | **Constraint** → `add_constraint` (`statement` carries the value set), then `constrains` what it binds |
+ | "it may only be A, B or C" — a closed set of permitted values, an enum, a status list | **Constraint** → `add_constraint` (`statement` carries the value set), then `draw_edges` with a `constrains` item for what it binds |
```

**Line 53** · `constrains` · draw_edges item

```diff
- **Constraint** → `add_constraint` with `quantity`/`unit`/`limit`/`direction`, then `constrains` each spender with its `contribution`, **its `unit` and its `source`** — the rollup adds only numbers in the constraint's own unit and reports the rest, and names a number nobody sourced.
+ **Constraint** → `add_constraint` with `quantity`/`unit`/`limit`/`direction`, then `draw_edges` with a `constrains` item for each spender, with its `contribution`, **its `unit` and its `source`** — the rollup adds only numbers in the constraint's own unit and reports the rest, and names a number nobody sourced.
```

**Line 55** · `governance-proposal` · skill pointer · question 2

```diff
- | "we always…", "we never…" — how the team works, not what the thing does | **DesignRule** — stop and use **governance-proposal**, which asks whether breaking it should fail a build |
+ | "we always…", "we never…" — how the team works, not what the thing does | **DesignRule** |
```

> No one of the 14 records a rule and asks whether breaking it should fail a build, so the pointer is removed. That leaves the row with no way: the owner may prefer '**DesignRule** → `create_node` with type `DesignRule`', which is S1's rule 2 for add_design_rule. Not decided by S1.

**Line 56** · `documents` · draw_edges item

```diff
- | "here's the drawing / the spec / the doc" | **Artifact** → `add_artifact`, then `documents` to what you read out of it |
+ | "here's the drawing / the spec / the doc" | **Artifact** → `add_artifact`, then `draw_edges` with a `documents` item to what you read out of it |
```

**Line 57** · `add_environment_rule` · create_node

```diff
- `add_environment_rule` is NOT this: it is for what cannot be negotiated (a code, a law), and a flag default can
+ `create_node` with type `EnvironmentRule` is NOT this: it is for what cannot be negotiated (a code, a law), and a flag default can
```

**Line 58** · `add_inference` · reasoning (2026-12-03) · put back on 2026-12-25 · its own name

```diff
- | "this follows from those", "it holds because A and B hold", "either one is enough", "two of the three must hold" — a claim whose truth rests on other records' truth | **Inference** → `add_inference`: the premises, the one conclusion, and the rule — all of them, any one, or k of n with its k (a named rule such as modus ponens is all, with its name). reflow2 then checks the conclusion follows, and says when a changed premise breaks or weakens it. A Decision may be a chain's conclusion: when a choice rests on premises reflow2 can read (a passing check, a measured finding, an accepted decision, a constraint, an accepted requirement), record the chain with the Decision as its conclusion; once the owner accepts it, the acceptance and the chain's own verdict read side by side. In a step that concludes a Decision, a requirement, capability or interface premise is read as its owner's INTENT (accepted holds, proposed is unknown, dropped fails); in every other step it is read by its DELIVERY (delivered or met). `as_intent` and `as_delivery` say it per premise: a release or go/no-go decision rests on delivery. A source is never a premise: it DOCUMENTS the claim. A computed result enters as a passing check marked `computed`, its kept calculator record (an Artifact with its checksum) named in the check's `location` and the result in its `findings`. A choice whose reasons cannot be read keeps them in the Decision's rationale |
+ | "this follows from those", "it holds because A and B hold", "either one is enough", "two of the three must hold" — a claim whose truth rests on other records' truth | **Inference** → `add_inference`: the premises, the one conclusion, and the rule — all of them, any one, or k of n with its k (a named rule such as modus ponens is all, with its name). flo2-core then checks the conclusion follows, and says when a changed premise breaks or weakens it. A Decision may be a chain's conclusion: when a choice rests on premises flo2-core can read (a passing check, a measured finding, an accepted decision, a constraint, an accepted requirement), record the chain with the Decision as its conclusion; once the owner accepts it, the acceptance and the chain's own verdict read side by side. In a step that concludes a Decision, a requirement, capability or interface premise is read as its owner's INTENT (accepted holds, proposed is unknown, dropped fails); in every other step it is read by its DELIVERY (delivered or met). `as_intent` and `as_delivery` say it per premise: a release or go/no-go decision rests on delivery. A source is never a premise: it DOCUMENTS the claim. A computed result enters as a passing check marked `computed`, its kept calculator record (an Artifact with its checksum) named in the check's `location` and the result in its `findings`. A choice whose reasons cannot be read keeps them in the Decision's rationale |
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are back, with the program called flo2-core.

**Line 59** · no tool named · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  A requirement's reason to exist is the Decision it is GOVERNED_BY: record the choice as a Decision (concluded by its chain when its premises are checkable), draw `governed_by` from the requirement to it, and set the requirement's lineage `derived`, which covers both a technical necessity the Decision forced and the owner's words chosen through it.
```

> Reworded until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 59** · no tool named · reasoning (2026-12-03) · question 5 · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  Never make the requirement the chain's conclusion: why it exists and whether it is delivered stay two claims.
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 59** · `reasoning_report` · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  `get_node` and `reasoning_report` read it back as `reason_to_exist`, and a change that breaks the Decision's support names the requirement (`propagate_from`, `reasons_to_exist_lost`).
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 59** · `satisfies`, `depends_on` · reasoning (2026-12-03) · put back on 2026-12-25 · draw_edges item

```diff
- To argue for an edge, record the claim as a statement of its own ("X satisfies Y", `statement_kind: proposition`), conclude it with a step over what the claim rests on, and name it on the edge with `argued_by` (`satisfies` and `depends_on` take it; `satisfies` also takes `evidence`).
+ To argue for an edge, record the claim as a statement of its own ("X satisfies Y", `statement_kind: proposition`), conclude it with a step over what the claim rests on, and name it on the edge with `argued_by` (the `satisfies` and `depends_on` items of `draw_edges` take it; `satisfies` also takes `evidence`).
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are back, with the two links named as items of `draw_edges`.

**Line 80** · `documents` · draw_edges item

```diff
- If a calculator helper is
- connected (flo2-calc is one), compute the numbers there, register its kept record (`add_artifact`)
- and draw `documents` from it to the decision; if none is, show the arithmetic in the rationale.
+ If a calculator helper is
+ connected (flo2-calc is one), compute the numbers there, register its kept record (`add_artifact`)
+ and draw a `documents` item with `draw_edges` from it to the decision; if none is, show the arithmetic in the rationale.
```

**Line 84** · no tool named · reasoning (2026-12-03) · question 5 · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  When the decision is also
  concluded by a step, the computation is a premise only as a passing check (`add_verification`,
  `computed: true`) whose `location` names that record and whose `findings` state the result; the
  record itself is never a premise, since a file carries no truth.
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 91** · `add_capability` · sentences added for `with_no_module` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
-    - **Capabilities** — what the system does. → `add_capability`
+    - **Capabilities** — what the system does. → `add_capability`. On a design that holds a
+      component or a flow, a capability written with no module (`allocated_to`) is named in the
+      reply's `with_no_module`, with the question to ask: a new module for it, or which existing
+      one delivers it. Ask it, and draw the answer as the `allocate` item of step 4; when the
+      person does not know yet, leave it, and `detect_gaps` keeps listing it as
+      `unallocated_capability`.
```

> The owner's settled choice of 2026-12-16: when a function is added and no module delivers it, the reply says so in one line and names the question, and the gap that lists such functions keeps listing it (interface 10, section 9, and section 11, "Every write: the reply field `with_no_module`"). This is the line of the text where a capability is first written; step 4 already tells the reader to draw the `allocate` link. reflow2's words are unchanged.

**Line 92** · `add_component` · withdrawn on 2026-12-15 (build 5 step 16)

*No change: the text stays as reflow2 has it.*

```diff
     - **Components** — the part that will own a capability. → `add_component`
```

> As agreed on 2026-12-05 add_component was named as `create_node` with type `Component`, because it was not kept. It is kept since 2026-12-14 and served since build 5 step 16, so the text is not changed.

**Line 93** · `add_interface` · withdrawn on 2026-12-15 (build 5 step 16)

*No change: the text stays as reflow2 has it.*

```diff
     - **Interfaces** — the contract where two Components meet: an API, an event, a data feed,
       a save-file format, a physical or human connection point. → `add_interface`
```

> As agreed on 2026-12-05 add_interface was named as `create_node` with type `Interface`, because it was not kept. It is kept since 2026-12-14 and served since build 5 step 16, so the text is not changed.

**Line 115** · `add_requirement`, `add_decision`, `add_interface` · sentences added for `left_unanswered` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
-    - **SHARPEN** — the new words belong on the existing node: call the same tool with ITS id.
+    - **SHARPEN** — the new words belong on the existing node: call the same tool with ITS id.
+      When that changes the words of a requirement, an accepted decision or an interface, the
+      reply may hold `left_unanswered`: for each, the files and checks behind it that have not
+      answered since, with a `count` and the first five `items`. Tell the person what the change
+      left owed. Each item answers as the field's `how` says: a file by an accepted checksum, a
+      check by a recorded run, or in words through `acknowledge_gaps`, as detect-and-ask's step 5
+      sets out.
```

> Every write that changes the words of a requirement, an accepted decision or an interface holds `left_unanswered` when something behind it on the direct thread has not answered since (interface 10, section 11, "Every write: the reply field `left_unanswered`"). SHARPEN is where capture-intent changes the words of a node that is already there; a new node has nothing behind it yet, so the field does not come up when a node is first written. The sentence names no tool the reply does not already name in `how`.

**Line 130** · `add_capability` · a sentence added for `built_with_no_requirement` · added 2026-12-17 (increment "increments have teeth", step 8) · rule 5

```diff
     could have said at the time. `replaces` leaves the old node's stored status alone — it records what was
-    built — so read the reply's `standing` for what, if anything, still withdraws it.
+    built — so read the reply's `standing` for what, if anything, still withdraws it. `replaces`
+    also moves a capability's SATISFIES links to the new node, so on a design with an open
+    increment a replaced capability that was built is named in the same reply, under `increment`,
+    in `built_with_no_requirement`: built, with nothing behind it any more. Tell the person, and
+    ask whether the replaced one is to be withdrawn; `standing` says what withdraws it.
```

> `add_capability` with `replaces` moves the replaced capability's SATISFIES links to the new one and leaves its stored status (crates/kinds/src/common/near_match.rs, `supersede`, as reflow2 0.105.0 does), and replacing does not withdraw it. So a replaced capability that reads `realized` or `verified` is left built with no requirement behind it, `detect_gaps` lists it from then on, and flo2-core's reply names it at the write (interface 10, section 11, choice 87). reflow2's sentences are unchanged. revise-design tells replacing in the same words (its lines 100 to 111) and gets the same sentence, at its line 111.

**Line 132** · `record_alias` · create_node · question 3

```diff
- `record_alias`
-    puts the user's own noun on the node — *"we call that a query"*, *"that's the sled"* —
-    so the next session, and the next reader, meets their vocabulary instead of
-    re-deriving it.
+ `create_node` on the node (its type and id, their word in `aliases`)
+    puts the user's own noun on it — *"we call that a query"*, *"that's the sled"* —
+    so the next session, and the next reader, meets their vocabulary instead of
+    re-deriving it.
```

> record_alias MERGED new terms into `aliases` (crates/reflow2-mcp/src/tools/capture.rs:2798, AliasReq service.rs:2678); create_node overwrites a property it is given, so the stored words must be sent again with the new one. Line 138's 'It merges rather than replaces, so a second word never costs the first' is then not true of create_node; it names no tool and is not listed.

**Line 163** · `relation_candidates` · removed · question 4

```diff
- Once the requirement is written, call
-    `relation_candidates` on it. With no `pool_type` it ranks requirements and ideas together, so
-    the idea it grew from and its siblings come back too.
```

*Removed.*

> relation_candidates ranked candidates by shared neighbours and rare shared terms (crates/reflow2-mcp/src/tools/exchange.rs:1338); no kept tool reports that (search_design is a text search, not the same). the next sentence ('Put the two or three real candidates to the person…') then rests on the near-matches the write returns (search_first.near_matches, line 112).

**Line 178** · `set_requirement_status`, `add_requirement` · sentences added for `scheduled_for` and `accepted_unscheduled` · added 2026-12-17 (increment "increments have teeth", step 7) · rule 5

```diff
     the approver is the signature on it. When the word is already in hand as you capture, pass
     `status: "accepted"` and `approver` to `add_requirement` itself: one call, and a settling
-    status without an approver is refused rather than recorded with nobody's name.
+    status without an approver is refused rather than recorded with nobody's name.
+
+    **Accepting names the increment.** On a design with an open increment, ask the person which
+    one the requirement goes to before you write the accept, and pass its id as `scheduled_for`
+    on that same call (`set_requirement_status` or `add_requirement`): it is scheduled there in
+    the one write. Never choose the increment yourself, and never take the current one as the
+    answer. If the accept went in with no `scheduled_for`, the reply's `increment` holds
+    `accepted_unscheduled`: the record, the open increments and one `ask`. Put that to the
+    person once. When they name an increment, send `set_requirement_status` with `status`
+    `accepted`, the `approver` and `scheduled_for`, as the `ask` says; when they say it goes to
+    none, leave it, and say that `loop_status` goes on listing it. A design with no open
+    increment asks nothing, and neither should you.
```

> The owner's requirement of 2026-12-16: the act of accepting names the increment the work goes to; when none is given the person is asked once, and nothing is guessed or placed by itself. flo2-core's `set_requirement_status` and `add_requirement` take `scheduled_for`, and a write that leaves a requirement newly accepted and scheduled for nothing says so in `increment`, under `accepted_unscheduled` (interface 10, section 11, "`set_requirement_status`: the argument `scheduled_for`" and "Every write: what `increment` says of an accepted record"). reflow2 0.105.0's tools take no such argument and say nothing of an increment on an accept (crates/reflow2-mcp/src/tools/capture.rs, `set_requirement_status`). The sentences above the added paragraph are reflow2's, unchanged.

**Line 180** · `add_inference` · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
  When a decision or requirement is consequential — the person will act on it now — and the
     reasoning has premises worth checking, record it as an inference chain (`add_inference`): the
     premises, the rule, and the conclusion. This is the capture-time instruction; **root-cause**
     and **brainstorm** add it at their own decision points.
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 185** · `documents` · draw_edges item

```diff
- When the intent came out of something you read (a brief, a feedback log, a handover note, a spec
-    someone sent), `add_artifact` with `artifact_type: document` and `location` set to the path, then
-    `documents` from it to every node that reading produced.
+ When the intent came out of something you read (a brief, a feedback log, a handover note, a spec
+    someone sent), `add_artifact` with `artifact_type: document` and `location` set to the path, then
+    `draw_edges` with a `documents` item from it to every node that reading produced.
```

**Line 197** · `satisfies` · draw_edges item

```diff
- `DOCUMENTS` means *"this text is where that came from"* and claims nothing about delivery — do
-    **not** reach for `satisfies` or `realizes` to express provenance.
+ `DOCUMENTS` means *"this text is where that came from"* and claims nothing about delivery — do
+    **not** reach for a `satisfies` item or `realizes` to express provenance.
```

**Line 203** · `satisfies` · draw_edges item

```diff
-    - `satisfies` — Capability → Requirement it fulfills.
+    - a `satisfies` item (`draw_edges`) — Capability → Requirement it fulfills.
```

**Line 204** · `allocate` · draw_edges item

```diff
-    - `allocate` — Capability → Component that implements it.
+    - an `allocate` item (`draw_edges`) — Capability → Component that implements it.
```

**Line 205** · `contains`, `add_project` · draw_edges item + create_node

```diff
-    - `contains` — Project → each child (`add_project` first if the project node is missing).
+    - a `contains` item (`draw_edges`) — Project → each child (`create_node` with type `Project` first if the project node is missing).
```

**Line 206** · `provides`, `consumes` · draw_edges item

```diff
-    - `provides` / `consumes` — Component → Interface, for **both** sides of every contract.
+    - `provides` / `consumes` items (`draw_edges`) — Component → Interface, for **both** sides of every contract.
```

### capture-session (`texts/skills/capture-session/SKILL.md`)

**Line 66** · `invalidates` · draw_edges item

```diff
- A defect fact the session FIXED owes an
- `INVALIDATES` from the fix (the `invalidates` tool), or `defect_overtaken_by_change` will ask
- whether the change was the fix; a fix the session recorded with no cause is what
- `fix_without_recorded_cause` counts — and the root-cause skill (`get_skill` root-cause) is where
- the cause gets written, before the fix rather than at session end.
+ A defect fact the session FIXED owes an
+ `INVALIDATES` from the fix (a `draw_edges` `invalidates` item), or `defect_overtaken_by_change` will ask
+ whether the change was the fix; a fix the session recorded with no cause is what
+ `fix_without_recorded_cause` counts — and the root-cause skill (`get_skill` root-cause) is where
+ the cause gets written, before the fix rather than at session end.
```

**Line 96** · `invalidates` · draw_edges item

```diff
- Work it, and close what your work actually made false with
- `invalidates`.
+ Work it, and close what your work actually made false with
+ `draw_edges` `invalidates` items.
```

**Line 161** · `documents` · draw_edges item

```diff
- | A choice that was made, with its reasoning | Decision, accepted; the rationale carries *why the alternatives lost* — and, when the choice rests on numbers, where each input came from (the person, a cited document, a measured or reported value, never your memory) and its math: computed in a calculator helper if one is connected (flo2-calc is one), its kept record registered (`add_artifact`) with `documents` drawn from it to the decision, else the arithmetic written out |
+ | A choice that was made, with its reasoning | Decision, accepted; the rationale carries *why the alternatives lost* — and, when the choice rests on numbers, where each input came from (the person, a cited document, a measured or reported value, never your memory) and its math: computed in a calculator helper if one is connected (flo2-calc is one), its kept record registered (`add_artifact`) with a `documents` item of `draw_edges` drawn from it to the decision, else the arithmetic written out |
```

**Line 200** · `report-friction` · skill pointer · question 2

```diff
- If you notice the user asking for this in their own
-   words session after session, that is worth reporting — the **report-friction** skill is for
-   exactly that.
+ If you notice the user asking for this in their own
+   words session after session, that is worth reporting.
```

> No one of the 14 reports friction with the tool itself; the pointer is removed. Not decided by S1.

**Line 211** · `report_manual_work` · pointed at record_finding · question 3

```diff
- **Ask yourself this before you finish, and record the answer with `report_manual_work`.**
+ **Ask yourself this before you finish, and record the answer with `record_finding` (`fact_type` `manual_work`).**
```

> in form. report_manual_work wrote a TemporalFact with fact_type `manual_work`, subject_id the Project, the work as `statement`, basis `measured`, and `value` holding the diagnosis and tool name (crates/reflow2-core/src/manual_work.rs:109-137); record_finding (kept) writes the same record when given those arguments (RecordFindingReq: id, subject_id, statement, fact_type, basis, value; crates/reflow2-mcp/src/service.rs:7148). Lost: the check that a named reflow2_tool is served (tools/temporal_tools.rs:395). The section's diagnosis table (lines 228-235) then describes the `value` field and names no tool.

**Line 222** · `compare_designs` · removed

```diff
- It has already produced two of this project's central findings, both times by an agent noticing
- unprompted: comparing the allocation layer against the artifact layer (no tool does it —
- `reconcile_artifacts` compares design against DISK, `compare_designs` compares design against
- DESIGN, and neither compares two layers of ONE design), and *"does my declared decomposition match
- the real coupling?"*.
+ It has already produced two of this project's central findings, both times by an agent noticing
+ unprompted: comparing the allocation layer against the artifact layer (no tool does it —
+ `reconcile_artifacts` compares design against DISK, and does not compare two layers of ONE design), and *"does my declared decomposition match
+ the real coupling?"*.
```

> History. compare_designs compared two design records (crates/reflow2-mcp/src/tools/exchange.rs:670); no kept tool does, so only the clause naming it goes.

**Line 247** · `manual_work_ledger` · removed

```diff
- Recording nothing is therefore never evidence that nothing was hand-rolled — and
- `manual_work_ledger` says so when it comes back empty.
+ Recording nothing is therefore never evidence that nothing was hand-rolled.
```

> manual_work_ledger read every manual_work TemporalFact (crates/reflow2-mcp/src/tools/temporal_tools.rs:419); no kept tool lists them by fact_type (scan_nodes lists every TemporalFact unfiltered, ScanReq at crates/reflow2-mcp/src/service.rs:5661), so the clause goes.

**Line 256** · `loop_status` · sentences added for `carriers_overdue` and `unanswered` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
  `loop_status`. Capturing is a real capture: new nodes owe the loop a gap pass, and a decision
  recorded here may have opened a question worth putting to the user while they are still around to
- answer it.
+ answer it. When the reply holds `carriers_overdue`, what the build found has not come back for
+ more than `limit` recorded changes: a session that built or tested something carries it back
+ before it ends, with `reconcile_artifacts` over the registered files and
+ `reconcile_verification` with the real test outcomes, each with `record_events` and `exhaustive`
+ set to true, since only a complete, recording run clears its row. When it holds `unanswered`,
+ say how many files and checks stand unanswered behind changed words, so the next session's
+ detect-and-ask starts there.
```

> `loop_status` holds `carriers_overdue` and `unanswered` as interface 10, section 11 sets them out. The end of a session is when the build's results are carried back before they are lost, which is why the paragraph of interface 10, section 9 puts `carriers_overdue` here; `unanswered` is read on the same reply, so it is named in a clause. reflow2's sentences are unchanged.

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 52** · `detect_gaps` · sentences added for `unanswered` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
-    If empty, the design is coherent for now — proceed to build.
+    If empty, the design is coherent for now — proceed to build.
+
+    **Read `unanswered` beside the list.** When the reply holds it, the words of a requirement,
+    an accepted decision or an interface changed, and a file or a check behind it has not
+    answered since. It is not a gap and is not in `count`, so an empty list with `unanswered`
+    beside it is not coherent yet. `source_count` and `item_count` say how much; `sources` lists
+    the first five, each with its first five `items`, and `not_shown` says how many sources it
+    leaves out. Put each item to the person: a file answers when its new checksum is accepted
+    (`set_artifact_checksums`), a check when a run's outcome is recorded
+    (`set_verification_status`), and one that needs no change is answered in words, as step 5
+    says. With `scope` it lists only the sources in that part, or with an item in it.
```

> `detect_gaps` holds `unanswered`, whole or scoped, when something stands unanswered, and is reflow2's reply byte for byte when nothing does (interface 10, section 11, "`detect_gaps` and `loop_status`: the reply field `unanswered`"). Without the sentence, "If empty" would send the reader to build while the field says something is owed. reflow2's sentence is unchanged and kept first.

**Line 86** · at most three questions a round · added 2026-12-23 (the owner's word, after the stand-in trial of build 8, step 8)

```diff
-    - **A round holds every question that is ready now** — one whose prerequisites are already
-      settled, so it can be answered without guessing at an answer nobody has given yet. Run the
-      handshake for each, send the whole round in one message, and wait for the reply.
+    - **A round holds questions that are ready now, at most three** — a ready question is one whose
+      prerequisites are already settled, so it can be answered without guessing at an answer nobody
+      has given yet. When more are ready, the first three go now, in the order below, and the rest in
+      the next round. Each asks one thing. Run the handshake for each, send the whole round in one
+      message, and wait for the reply.
```

> The same finding as genesis's at its line 69.

**Line 146** · `satisfies`, `allocate` · draw_edges item

```diff
-    | `unsatisfied_requirement` / `unallocated_capability` | `add_capability` + `satisfies`, `allocate` |
+    | `unsatisfied_requirement` / `unallocated_capability` | `add_capability` + `draw_edges` with `satisfies` and `allocate` items |
```

**Line 148** · `complies_with` · draw_edges item

```diff
- Ask what STANDARD the design's artifacts must be in — who issues it, what tool checks a file against it — and record it as an `EnvironmentRule` (`rule_type: standard`, with `authority`, `reference`, `checker`) that the Project `complies_with`.
+ Ask what STANDARD the design's artifacts must be in — who issues it, what tool checks a file against it — and record it as an `EnvironmentRule` (`rule_type: standard`, with `authority`, `reference`, `checker`) that the Project complies with (`draw_edges` with a `complies_with` item).
```

**Line 149** · `complies_with`, `violates_rule` · draw_edges item

```diff
- For each drawing or model it names: `complies_with` the declared standard (`verified: true`, with the checker's output as `evidence`, only when the checker actually ran), or `violates_rule` saying what format it is in instead and why.
+ For each drawing or model it names: a `complies_with` item of `draw_edges` to the declared standard (`verified: true`, with the checker's output as `evidence`, only when the checker actually ran), or a `violates_rule` item saying what format it is in instead and why.
```

**Line 151** · `constrains` · draw_edges item

```diff
- Each named budget or contribution carries a number and no unit: `add_constraint` again with `unit`, or `constrains` again with `unit`.
+ Each named budget or contribution carries a number and no unit: `add_constraint` again with `unit`, or a `constrains` item of `draw_edges` again with `unit`.
```

**Line 153** · `constrains` · draw_edges item

```diff
- `add_constraint` again with `limit_basis` and `limit_source`, or `constrains` again with `source` — a tool, an artifact, a check, or a person by id.
+ `add_constraint` again with `limit_basis` and `limit_source`, or a `constrains` item of `draw_edges` again with `source` — a tool, an artifact, a check, or a person by id.
```

**Line 155** · `establish-taxonomy` · skill pointer · question 2

```diff
- Run the **establish-taxonomy** skill: propose ONE encoding per category, ask, record it as an accepted Decision on their word, and govern every instance by it.
+ Propose ONE encoding per category, ask, record it as an accepted Decision on their word, and govern every instance by it.
```

> No one of the 14 does this job; the pointer is removed and the step it describes stays. Not decided by S1.

**Line 156** · `add_design_rule`, `ci-gate` · create_node + skill pointer · question 2

```diff
- For each convention it names: at which served step does it matter — adopt, link-artifacts, root-cause, ci-gate, a tool? `add_design_rule` again with the same id and `steps`; the skill then carries it.
+ For each convention it names: at which served step does it matter — adopt, link-artifacts, root-cause, build-gate, a tool? `create_node` with type `DesignRule`, the same id and `steps`; the skill then carries it.
```

> add_design_rule checked each name in `steps` against the served skills and tools (DesignRuleReq.steps, crates/reflow2-mcp/src/service.rs:2396); create_node stores the list unchecked. ci-gate is not one of the 14 kept skills, so it leaves the example list (skill pointer, the owner's call). Kept on 2026-12-18 as build-gate, and served since step 9 of build 6 (2026-12-20): the pointer is back under that name, as section 6 says.

**Line 157** · `documents` · draw_edges item

```diff
- `add_artifact` it (`document`) and `documents` the Project with `doc_kind` `agent_instructions`.
+ `add_artifact` it (`document`) and draw a `documents` item (`draw_edges`) to the Project with `doc_kind` `agent_instructions`.
```

**Line 159** · `allocate` · draw_edges item

```diff
- So: put that question to the user first, then allocate what they decide with `allocate` — **never apply a proposal yourself**.
+ So: put that question to the user first, then allocate what they decide with `draw_edges` `allocate` items — **never apply a proposal yourself**.
```

**Line 159** · `propose_allocation` · removed

```diff
- ⚠️ `propose_allocation` is the PERFORMANCE answer specifically, and it clusters `DEPENDS_ON` between capabilities, which most designs have never declared: on reflow2's own graph that is 1 edge across 210 capabilities, so it returns one cluster per capability and tells you nothing. Check before relying on it, and say so rather than presenting singletons as a proposal.
```

*Removed.*

> propose_allocation clustered capabilities into components (crates/reflow2-mcp/src/tools/coherence.rs:1688); no kept tool proposes an allocation. The second sentence ('Check before relying on it…') is about it and goes with it.

**Line 159** · `evaluate_allocation` · pointed at graph_report · question 3

```diff
- `evaluate_allocation` scores the result and reports `modularity: null` when it has nothing to run on.
+ `graph_report`'s `allocation` scores the result and reports `modularity: null` when it has nothing to run on.
```

> graph_report carries a summary of the same evaluation (crates/reflow2-core/src/report.rs:2312 calls evaluate_allocation; AllocationSummary report.rs:274-289, `modularity: Option<f64>`, None when there is no partition), not the full per-component report.

**Line 160** · `satisfies`, `retire-from-design` · draw_edges item + skill pointer · question 2

```diff
- `add_requirement` + `satisfies` if the user names the need it serves — **or**, if they confirm it is dead, hand off to the **retire-from-design** skill (which forces the "was this ever true?" question and retires-on-the-record vs. deletes-a-mistake, rather than a bare `delete_node` that erases the history and every attached edge with no undo).
+ `add_requirement` + `draw_edges` with a `satisfies` item if the user names the need it serves — **or**, if they confirm it is dead, retire it on the record (not a bare `delete_node`, which erases the history and every attached edge with no undo).
```

> (skill pointer, not decided by S1): no one of the 14 retires a node on the record; revise-design itself hands retirement to retire-from-design (its line 111). The pointer is removed and the warning against a bare delete_node kept.

**Line 161** · `propose_heal`, `apply_heal` · removed

```diff
- if the user confirms they are one thing, draw the `DUPLICATES` edge with `create_edge` — **do not merge them yourself**; HEAL's `propose_heal`/`apply_heal` does that safely once the edge asserts it.
+ if the user confirms they are one thing, draw the `DUPLICATES` edge with `create_edge` — **do not merge them yourself**.
```

> No kept tool proposes or applies a merge (propose_heal coherence.rs:1628, apply_heal :2466).

**Line 162** · `provides`, `consumes` · draw_edges item · `add_interface` put back on 2026-12-15 (build 5 step 16)

```diff
-    | `unprovided_interface` | `add_interface` + `provides` / `consumes` |
+    | `unprovided_interface` | `add_interface` + `draw_edges` with `provides` / `consumes` items |
```

> add_interface is kept since 2026-12-14 and served since build 5 step 16, so it is named again; `provides` and `consumes` are still run only as draw_edges items.

**Line 169** · `add_component` · withdrawn on 2026-12-15 (build 5 step 16)

*No change: the text stays as reflow2 has it.*

```diff
  Move the status to what the evidence shows (`set_capability_status`; `add_component` or `add_release` again with the id and `status`), or, if `planned` is deliberate, `acknowledge_gaps` with why.
```

> As agreed on 2026-12-05 add_component was named as `create_node` with type `Component`, because it was not kept. It is kept since 2026-12-14 and served since build 5 step 16, so the text is not changed.

**Line 169** · `set_capability_status` · a sentence added for `built_with_no_requirement` · added 2026-12-17 (increment "increments have teeth", step 8) · rule 5

```diff
- Move the status to what the evidence shows (`set_capability_status`; `add_component` or `add_release` again with the id and `status`), or, if `planned` is deliberate, `acknowledge_gaps` with why.
+ Move the status to what the evidence shows (`set_capability_status`; `add_component` or `add_release` again with the id and `status`), or, if `planned` is deliberate, `acknowledge_gaps` with why. On a design with an open increment, the reply to moving a capability up holds `built_with_no_requirement` under `increment` when no requirement is behind it: that is the row `unmotivated_capability` above, said at the write, and it is answered as that row says.
```

> Moving an understated capability to `realized` is a write that marks a function built, so flo2-core's reply names it when it satisfies no requirement (interface 10, section 11). The sentence ties the member to the row of the same table that already says what to do and what not to do (line 160). reflow2's sentence is unchanged, and the row stays one row of the table.

**Line 170** · `add_environment`, `deploy_to`, `add_resource`, `require_resource` · create_node + draw_edges item

```diff
-    | `no_deploy_operate` | `add_release`, `add_environment`, `deploy_to`, `add_resource`, `require_resource` |
+    | `no_deploy_operate` | `add_release`, `create_node` with type `Environment`, a `deploy_to` item of `draw_edges`, `create_node` with type `Resource`, a `require_resource` item |
```

**Line 182** · `documents` · draw_edges item

```diff
- If a calculator helper is connected (flo2-calc is one), compute the numbers there,
-    register its kept record (`add_artifact`) and draw `documents` from it to the decision; if none
-    is, show the arithmetic in the rationale.
+ If a calculator helper is connected (flo2-calc is one), compute the numbers there,
+    register its kept record (`add_artifact`) and draw a `documents` item with `draw_edges` from it to the decision; if none
+    is, show the arithmetic in the rationale.
```

**Line 192** · `gaps_to_prompts` · pointed at gap_to_prompt

```diff
- **When the person who decides is NOT in the chat** — an owner another agent stands in for, a
-    manager, a delegated owner — put the questions to them BY NAME instead of carrying them by
-    hand: `gaps_to_prompts` with `asked_of` (their Contributor) and `batch` (a name such as
-    `round-2`: one batch per round, the next sent once this one is answered), and per gap the
-    `evidence` the recommendation rests on (the finding, file or check ids).
+ **When the person who decides is NOT in the chat** — an owner another agent stands in for, a
+    manager, a delegated owner — put the questions to them BY NAME instead of carrying them by
+    hand: `gap_to_prompt` for each gap, with `asked_of` (their Contributor) and `batch` (a name such as
+    `round-2`: one batch per round, the next sent once this one is answered), and the
+    `evidence` the recommendation rests on (the finding, file or check ids).
```

> gaps_to_prompts was the bulk form of gap_to_prompt (crates/reflow2-mcp/src/tools/ask.rs:54); gap_to_prompt (kept) takes the same `asked_of`, `batch` and `evidence` (GapToPromptReq, crates/reflow2-mcp/src/service.rs:8079). Lost: the bulk call's all-or-none recording of the round.

**Line 208** · `answers` · draw_edges item

```diff
- ⭐ **AND NAME WHAT THE ANSWER BECAME: `record` on `answer_question`, which draws `answers`
-    from the node you just wrote to the Question in the same call** (or `answers` on its own, when
-    the record is written after the answer).
+ ⭐ **AND NAME WHAT THE ANSWER BECAME: `record` on `answer_question`, which draws `answers`
+    from the node you just wrote to the Question in the same call** (or a `draw_edges` `answers` item on its own, when
+    the record is written after the answer).
```

> The first `answers` in the sentence names the edge answer_question draws, not the tool, and is left as it is; so is the edge name at line 219.

**Line 224** · `reviewed_gaps` · removed

```diff
- It moves
-    into `reviewed_gaps` — recorded, not deleted — and the reason becomes a real Decision node
-    that outlives this session.
+ It leaves
+    `detect_gaps` — recorded, not deleted — and the reason becomes a real Decision node
+    that outlives this session.
```

> reviewed_gaps listed the acknowledged gaps with their reasons (crates/reflow2-mcp/src/tools/coherence.rs:2032); no kept tool lists them. The acknowledgement itself is still a Decision node (`decision:ack:…`, crates/reflow2-core/src/detect.rs:2008).

**Line 227** · `acknowledge_gaps` · sentences added for `recorded_answers` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
-    will not be met in v1", "hardware is out of scope"), never to tidy up a list you haven't discussed.
+    will not be met in v1", "hardware is out of scope"), never to tidy up a list you haven't discussed.
+
+    **The same call answers what stands `unanswered`, in words.** For an item the person looked at
+    and found needs no change, pass the item's `gap_id`, with `affected_ids` naming the source and
+    the item; for a change of wording only, pass the source's `wording_only_gap_id`, with the
+    source alone. Their reason goes with it, as for any acknowledgement. The reply then holds
+    `recorded_answers`, one row for each such answer: the `decision_id` that records it, the
+    `source`, the `item`, or `all` for wording only, and `words_changed_at`, the words it holds
+    for. The answer lapses when the source's words change again, and the item is listed again.
+    Ask the person each time; never answer in words to empty the list.
```

> The two answers a person gives in words, "looked at, no change needed" and "wording only", are given through `acknowledge_gaps` with no argument more, and its reply holds `recorded_answers` only for such an answer (interface 10, section 11, "`acknowledge_gaps`: the reply field `recorded_answers`"). That an answer lapses when the words change again is the increment's detailed design, accepted by the owner on 2026-12-17. The last sentence carries the step's own rule, "never to tidy up a list you haven't discussed", over to the new list. The change at line 224, which took `reviewed_gaps` out of the same paragraph, is not touched.

**Line 231** · `withdraw_gap_acknowledgement` · pointed at set_decision_status

```diff
- If a review turns out to be wrong, `withdraw_gap_acknowledgement` puts it back.
+ If a review turns out to be wrong, `set_decision_status` with `status` `superseded` on its acknowledgement Decision (`decision:ack:` and the gap id after `gap:`) puts it back.
```

> withdraw_gap_acknowledgement only set that Decision's status to `superseded` (crates/reflow2-core/src/detect.rs:2324-2337), and a gap counts as acknowledged only while its Decision is `accepted` (detect.rs:2959-2966); the id is `decision:ack:<gap id without gap:>` (detect.rs:2008). Not checked: whether set_decision_status asks an approver for `superseded`.

### genesis (`texts/skills/genesis/SKILL.md`)

**Line 24** · the question about worries, added · added 2026-12-23 (the owner's word, after the stand-in trial of build 8, step 8)

```diff
- as schemas and migrations.
+ as schemas and migrations.
+
+ **And ask what worries them**, in these words: *"What worries you about this, or what could go
+ wrong?"* It belongs in the first round or the one after. People name a danger in passing and do not
+ call it one: a blade in a yard where children play, water above somebody's ceiling. Keep what they
+ say as a need of its own, in their words (`add_requirement`), and before those rounds are over look
+ back through what they told you for a danger nobody has asked about.
```

> A stand-in for the person was led through two designs by these texts (the trial of 2026-12-23, `ver:the-stand-in-trial-2026-12-23` in the design). They had spoken of a hedge trimmer and of children playing in the same yard, were never asked what worried them, and the design was closed without it. No text had such a question.

**Line 28** · `complies_with` · draw_edges item

```diff
- Record the answer as
- an `EnvironmentRule` with `rule_type: standard` (its `authority`, `reference` and `checker`) that
- the Project `complies_with`, **before a single artifact exists**.
+ Record the answer as
+ an `EnvironmentRule` with `rule_type: standard` (its `authority`, `reference` and `checker`) that
+ the Project complies with (`draw_edges` with a `complies_with` item), **before a single artifact exists**.
```

**Line 41** · `constrains` · draw_edges item · `set_interface_spec` put back on 2026-12-15 (build 5 step 16)

```diff
- From then on every budget (`add_constraint … unit`), every
- contribution (`constrains … unit`) and every quantity crossing a boundary
- (`set_interface_spec … units`) is checked against it, and a quantity with no unit or a unit outside
- the system is reported.
+ From then on every budget (`add_constraint … unit`), every
+ contribution (a `constrains` item of `draw_edges` … `unit`) and every quantity crossing a boundary
+ (`set_interface_spec … units`) is checked against it, and a quantity with no unit or a unit outside
+ the system is reported.
```

> set_interface_spec wrote Interface properties (InterfaceSpecReq: interface_id, medium, …, units; crates/reflow2-mcp/src/service.rs:6558); `units` is an Interface property in schema/structure.yaml, and create_node on an existing id merges (CreateNodeReq, service.rs:3022). As agreed on 2026-12-05 the units were set with create_node; set_interface_spec is kept since 2026-12-14 and served since build 5 step 16, so its clause is reflow2's again.

**Line 64** · the first rounds · added 2026-12-23 (the owner's word, after the stand-in trial of build 8, step 8)

```diff
- So the first
- round is every question ready with nothing settled — what the thing is, what must be true of it,
- what gets handed over, how they would know it was done — and the standard, the units and the
- closure criterion come in a later round, once those answers are in.
+ So the first
+ rounds are the questions ready with nothing settled — what the thing is, what must be true of it,
+ what worries them, what gets handed over, how they would know it was done — and the standard, the
+ units and the closure criterion come in a later round, once those answers are in.
```

> The question on worries is one of them, and with three in a round they are more than one round.

**Line 69** · at most three questions a round · added 2026-12-23 (the owner's word, after the stand-in trial of build 8, step 8)

```diff
- Each round goes
- out whole, each question numbered,
+ A round is
+ at most three questions, each asking one thing. Each round goes
+ out whole, each question numbered,
```

> In the trial the first round was five questions with more inside some of them, and the person's answer was that it was a lot at once.

**Line 88** · `documents` · draw_edges item

```diff
- Either way register the file as the adapter (`add_artifact` as a `document`, then
-    `documents` to the Project with `doc_kind` `agent_instructions`).
+ Either way register the file as the adapter (`add_artifact` as a `document`, then
+    `draw_edges` with a `documents` item to the Project with `doc_kind` `agent_instructions`).
```

**Line 101** · `satisfies` · draw_edges item

```diff
-    - `add_capability` for each thing the system does (P1); link it with `satisfies` to the
-      requirement(s) it fulfills.
+    - `add_capability` for each thing the system does (P1); link it with a `draw_edges` `satisfies` item to the
+      requirement(s) it fulfills.
```

**Line 103** · `contains` · draw_edges item

```diff
-    - `contains` each new node under the Project.
+    - `draw_edges` with a `contains` item for each new node under the Project.
```

**Line 106** · `add_capability` · a sentence added for `with_no_module` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
- Answer it *with the user*, not by guessing.
+ Answer it *with the user*, not by guessing. Until a
+      component or a flow is recorded, no reply says anything of a capability's module. From the
+      first one on, a capability written with none is named in the write's `with_no_module`, and
+      `detect_gaps` lists it as `unallocated_capability`: the same question, asked at the write.
```

> The field is read only on a design that holds a component or a flow, the gap check's own condition (interface 10, section 11, "Every write: the reply field `with_no_module`"), and genesis tells the reader to make no component yet. So the capabilities of step 2 are answered with no field, and the sentence says when the question starts to be asked.

**Line 140** · `establish-taxonomy` · skill pointer · question 2

```diff
- The brief's plural nouns are
-      the categories the design will hold many of; decide ONCE how an instance of each is encoded
-      — node type, discriminator, edges, name pattern — as an accepted Decision the owner
-      confirms, and govern every instance by it (the **establish-taxonomy** skill).
+ The brief's plural nouns are
+      the categories the design will hold many of; decide ONCE how an instance of each is encoded
+      — node type, discriminator, edges, name pattern — as an accepted Decision the owner
+      confirms, and govern every instance by it.
```

> No one of the 14 does this job; the pointer is removed and the step stays. Not decided by S1.

### hub (`texts/skills/hub/SKILL.md`)

**Line 3** · `link-projects` · skill pointer · question 2

```diff
- Not for making two designs' interface real (link-projects), and not for a session that reaches only one design.
+ Not for making two designs' interface real, and not for a session that reaches only one design.
```

> Frontmatter description, which the server serves as the skill's description. No one of the 14 makes two designs' interface real; the parenthesised pointer goes and the exclusion stays. Not decided by S1.

**Line 42** · `link-projects` · skill pointer · question 2

```diff
- For each interface, run the link-projects skill so this design
- mirrors it.
```

*Removed.*

> No one of the 14 mirrors another design's interface (the tool that did, mirror_surface, is not among the 66 either), so the pointer sentence is removed. Not decided by S1. 'mirrored Interface' later in the paragraph (lines 45, 93) then has no way to be made in flo2-core.

**Line 45** · `depends_on` · draw_edges item

```diff
- **Then
- connect the pin to what uses it**: `depends_on` from the hub's component or capability that uses
- that design to the pin.
+ **Then
+ connect the pin to what uses it**: `draw_edges` with a `depends_on` item from the hub's component or capability that uses
+ that design to the pin.
```

**Line 48** · the composed check · reworded (2026-12-22, build 8, step 12)

```diff
- A pin nothing in the hub is wired to threads only itself to the member, so
- the composed check (section 2, step 5) reads that member as a cut-off cluster, and that finding is
- true.
+ A pin nothing in the hub is wired to threads only itself to the member, so
+ that member is a cut-off cluster of the whole.
```

> The step the sentence pointed to is removed (the change at line 94), and no tool here makes that check. What it would have found is so whoever looks, and is the reason to connect the pin.

**Line 94** · `compose_and_analyse` · removed

```diff
- 5. **Before work that several designs share, run one composed check over them.** When an effort
-    or a fix spans three or more designs, call `compose_and_analyse` from the hub with
-    `tracked_designs: true` (every design it pins; through a hub's address, every member), or with
-    `other_graph_ids` naming the designs the effort touches. It runs the ordinary checks over all
-    of them together, in memory, and writes nothing. Each finding comes back under `by_design`, or
-    `by_pair` for two designs, so a finding between two members shows even when neither is the
-    hub. Report the pairs, and name every design in `not_composed`. An empty `by_pair` is not
-    agreement: read `link_status`, which says for every pair whether it is `linked` (declared, or
-    computed on exact evidence: the same file, a pin naming the other), has only name
-    `candidates` for the person to confirm, `never_touch`es, or was `not_checked`. A member filed
-    as a cut-off cluster under its pair with the hub usually means the hub's pin of it is wired to
-    nothing: connect the pin to the component or capability that uses that design.
```

*Removed.*

> compose_and_analyse was left out of the 66 by the owner on 2026-12-02 (flo2-core docs/detailed-design/10-skills.md, S1 row). The whole step goes: every sentence after its first describes that tool's reply (by_design, by_pair, not_composed, link_status). Line 48 ('the composed check (section 2, step 5) reads that member as a cut-off cluster') refers to this step and names no tool; it was not listed until 2026-12-22, and is changed above.

### jot (`texts/skills/jot/SKILL.md`)

**Line 69** · `invalidates` · draw_edges item

```diff
- The
-   note is closed by drawing `invalidates` from that record to it.
+ The
+   note is closed by drawing a `draw_edges` `invalidates` item from that record to it.
```

**Line 72** · `invalidates` · draw_edges item

```diff
- Again `invalidates` from the thing it became.
+ Again a `draw_edges` `invalidates` item from the thing it became.
```

### link-artifacts (`texts/skills/link-artifacts/SKILL.md`)

**Line 97** · `impact-check` · skill pointer · question 2

```diff
- Update the design
-      *first* (run **capture-intent**, record it with `snapshot_before_change` — and **impact-check** if it
-      touches anything else), then accept passing that ChangeEvent's id as
-      `design_change_event_id`.
+ Update the design
+      *first* (run **capture-intent**, record it with `snapshot_before_change` — and `propagate_from` if it
+      touches anything else), then accept passing that ChangeEvent's id as
+      `design_change_event_id`.
```

> (skill pointer, not decided by S1): no one of the 14 does impact-check's job; its core call, propagate_from, is kept, and revise-design line 21 names it as that skill's call. The owner may prefer removing the clause.

**Line 110** · `set_artifact_intent` · create_node

```diff
- Declare them with `set_artifact_intent` and
- the reports stop asking:
+ Declare them with `create_node` on the Artifact (its id and type, `volatility` or `granularity` in `props`) and
+ the reports stop asking:
```

> set_artifact_intent wrote the Artifact properties granularity, volatility and audience (ArtifactIntentReq, crates/reflow2-mcp/src/service.rs:6836); all three are Artifact properties in schema/build.yaml, and create_node on an existing id merges (service.rs:3022). Lost: the tool's check that a value is one of its words.

**Line 121** · `coverage_report` · withdrawn on 2026-12-15 (build 5 step 14)

*No change: the text stays as reflow2 has it.*

```diff
  **A directory artifact claims
    everything beneath it**, so without this a registration check and `coverage_report` both go
    green over files nobody can reference — measured once at 359 of them.
```

> As agreed on 2026-12-05 this was removed, because coverage_report (crates/reflow2-mcp/src/tools/assure.rs:815) was not kept and no kept tool takes a sweep of paths and names what no registered file claims. It is kept since 2026-12-14 and served since build 5 step 14, so the text is not changed.

**Line 132** · `documents` · draw_edges item

```diff
- A design doc, ADR, README, runbook or agent-instruction
- file (AGENTS.md, CLAUDE.md) **describes** the design instead: register it with `add_artifact`
- (artifact_type `document`) and link it with `documents` (+ `doc_kind`), not `realizes` — and for
- the file an agent reads FIRST (AGENTS.md, CLAUDE.md, a project-local skill), `doc_kind`
- `agent_instructions` on the Project, which is how the design knows its thin adapter exists.
+ A design doc, ADR, README, runbook or agent-instruction
+ file (AGENTS.md, CLAUDE.md) **describes** the design instead: register it with `add_artifact`
+ (artifact_type `document`) and link it with a `draw_edges` `documents` item (+ `doc_kind`), not `realizes` — and for
+ the file an agent reads FIRST (AGENTS.md, CLAUDE.md, a project-local skill), `doc_kind`
+ `agent_instructions` on the Project, which is how the design knows its thin adapter exists.
```

**Line 174** · `coverage_report` · withdrawn on 2026-12-15 (build 5 step 14)

*No change: the text stays as reflow2 has it.*

```diff
  It does **not establish** that the build is correct: a file no Artifact
  points at is invisible, and `coverage_report` is the call that names those.
```

> As agreed on 2026-12-05 this was removed, because coverage_report (crates/reflow2-mcp/src/tools/assure.rs:815) was not kept and no kept tool takes a sweep of paths and names what no registered file claims. It is kept since 2026-12-14 and served since build 5 step 14, so the text is not changed.

### optimize (`texts/skills/optimize/SKILL.md`)

**Line 66** · `constrains`, `budget_report` · draw_edges item + removed

```diff
- Then `constrains` it to the thing it governs, and `budget_report` can roll it up later.
+ Then `draw_edges` with a `constrains` item to the thing it governs.
```

> budget_report (crates/reflow2-mcp/src/tools/capture.rs:3869) has no kept equivalent: closure_report runs it inside its budgets leg but reports only the leg's share and worst offender (crates/reflow2-core/src/closure.rs:702-820), and loop_status lists only open breaches. The next sentence's 'or the report counts only one side' (line 68) refers to it and names no tool; not listed.

### plan-increments (`texts/skills/plan-increments/SKILL.md`)

**Line 49** · `kpp-proposal` · skill pointer · question 2

```diff
- It is the scheduling face of a KPP, so treat it
- the way **kpp-proposal** treats inviolable intent — ask, never assume.
+ It is the scheduling face of a KPP, so treat it
+ as inviolable intent — ask, never assume.
```

> No one of the 14 records a KPP; the pointer is removed and the instruction kept. Not decided by S1.

**Line 95** · `schedule_for` · draw_edges item

```diff
- `schedule_for` each Requirement or Capability the user has
-    agreed belongs there.
+ `draw_edges` with a `schedule_for` item for each Requirement or Capability the user has
+    agreed belongs there.
```

**Line 98** · `precedes` · draw_edges item

```diff
- `precedes` between epochs.
+ `draw_edges` with `precedes` items between epochs.
```

**Line 99** · `plan_epoch` · sentences added for `steps`, `plan` and `working_on` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
-    items that are merely listed one after another; a list is not a dependency.
+    items that are merely listed one after another; a list is not a dependency.
+
+    Inside one increment, `plan_epoch` takes the work and its real order in one call: `steps`,
+    each a record already in the design (`item_id`) with the steps it `needs` first. Each step is
+    scheduled for the increment and each need drawn as a DEPENDS_ON link, and every step is
+    checked before anything is written. The reply's `plan` says what was scheduled and drawn, how
+    many `items` the increment now holds, and its `critical_path`, the longest chain of needs;
+    read it back to the person. Give a need only where a step cannot start until the other is
+    done, and only what the person agreed, as step 2 says.
+
+    When work on an increment starts, pass its id as `working_on` on the session's first write.
+    The session keeps it for its later writes, and `what_next` then leads with that increment as
+    the one being worked on; an empty `working_on` clears it. An id that names no open increment
+    is not taken, and the write's `increment` says why in `not_taken`.
```

> Three additions of the increment "increments have teeth" that no sentence read: `plan_epoch`'s argument `steps` and reply field `plan`, and the argument `working_on` on every write (interface 10, section 11). Step 3 of the skill is where the order of the work is recorded, so `steps` is told there, beside the `precedes` items that order the increments themselves; `working_on` is told beside it because it names the increment the plan has just made. where-am-i's sentences on `current_increment` (its lines 46 and 217) already say how `what_next` reads it back. The change at line 98 is not touched.

**Line 109** · `report-friction` · skill pointer · question 2

```diff
- The tools that recorded readiness gates and derived a delivery date from them were
- retired on 2026-10-30; if this plan needs them, say so to the person you work for and file a
- **report-friction**, because a retired tool somebody needed is restored at the December re-count.
+ The tools that recorded readiness gates and derived a delivery date from them were
+ retired on 2026-10-30; if this plan needs them, say so to the person you work for.
```

> No one of the 14 files friction with the tool itself; the pointer is removed, and with it the clause about reflow2's December re-count, which is reflow2's process, not flo2-core's. Not decided by S1.

**Line 115** · `set_epoch_status`, `release_includes` · pointed at add_epoch + draw_edges item · question 4

```diff
- 1. `set_epoch_status` to arrived, and `add_release` / `release_includes` for what actually
-    shipped.
+ 1. `add_epoch` with the epoch's id, its name, type and sequence as recorded, and `status` `arrived`, and `add_release` / a `release_includes` item of `draw_edges` for what actually
+    shipped.
```

> set_epoch_status is not kept. add_epoch writes the status it is given on an existing id (reflow2 0.105.0, tools/temporal_tools.rs 509-517; the store upserts, temporal.rs 690-697), and needs the name, type and sequence again. Lost: set_epoch_status's refusal to mark arrived an increment that was closed as dropped, deferred or superseded; close_increment was not kept either (open question 4). It is kept since 2026-12-14 and served since 2026-12-16, and `add_epoch` here refuses to mark arrived one closed as dropped or superseded, as set_epoch_status does (the owner's word of 2026-12-09).

**Line 127** · `loop_status`, `graph_report` · sentences added for `accepted_unscheduled` · added 2026-12-17 (increment "increments have teeth", step 7) · rule 5

```diff
  `planned` months after its release was `deployed`, while every new capability was scheduled into
  nothing at all. The plan looked present and was answering nobody, because arrival was never
  recorded and nothing new was ever scheduled. Check both directions: increments that arrived and
- were never closed, and work that exists and is scheduled nowhere.
+ were never closed, and work that exists and is scheduled nowhere. On a design with an open
+ increment `loop_status` counts the second direction: `accepted_unscheduled` holds how many
+ accepted requirements and ideas are scheduled for nothing and names the first ten, and
+ `graph_report` with `include_open_increments` set to true names every one. Put each to the
+ person: an increment for it, or their word that it goes to none.
```

> reflow2's text tells the reader to look for work that is scheduled nowhere and names no reply that lists it. flo2-core's `loop_status` and `graph_report` hold `accepted_unscheduled` on a design with an open increment (interface 10, section 11, "`loop_status`: the reply field `accepted_unscheduled`"). The field counts accepted requirements and ideas; capabilities scheduled nowhere are still found as the text says, by reading the plan.

**Line 131** · `set_epoch_status`, `retire-from-design` · pointed at add_epoch + skill pointer · questions 2 and 4 · `close_increment` put back on 2026-12-16 (the first step after build 5)

```diff
  An increment that is not going to arrive is **closed honestly**, never marked arrived to quiet the
  reminder, and never left `planned` for ever. `close_increment`, on the owner's word (`approver`):
  
- - **`deferred`** — still meant, later. It leaves the open-increments list and is counted apart;
-   `set_epoch_status` `planned` reopens it.
+ - **`deferred`** — still meant, later. It leaves the open-increments list and is counted apart;
+   `add_epoch` with the epoch's id, its name, type and sequence as recorded, and `status` `planned` reopens it.
  - **`dropped`** — no longer meant. `reason` says why, in their words.
  - **`superseded`** — another increment took its place, named in `superseded_by`.
  
  **Ask about every unfinished item; default none.** For each item scheduled for it and not
  delivered, the owner says whether it **moves** to another open increment (a recorded slip),
- is **dropped** from this one (with the reason; the requirement itself keeps its status, so
- retiring it is a separate **retire-from-design**), or, on a deferral only, **stays** with it. The
+ is **dropped** from this one (with the reason; the requirement itself keeps its status, so
+ retiring it is a separate step), or, on a deferral only, **stays** with it. The
  call refuses until every one has an answer. When an item leaves and the plan is not on the record
  yet, name an arrived epoch in `recorded_in`: the close snapshots the plan there first, so
  `arrival_delta` on the closed increment reads each item as moved or dropped rather than the plan
  as always smaller. The close writes one dated change with every fate and reason.
```

> As agreed on 2026-12-05 the whole of section 4b was removed, with its heading (line 129), because it describes close_increment (crates/reflow2-mcp/src/tools/temporal_tools.rs:611; CloseIncrementReq service.rs:7086: how, reason, superseded_by, leftovers, recorded_in, approver), which was not kept and had no kept equivalent. close_increment is kept since 2026-12-14 and served since the first step after build 5 (2026-12-16), so the section and its heading are reflow2's again, but for two places that still name what is not kept. `set_epoch_status` is not kept: `add_epoch` moves an epoch's status, written as line 115 above writes it, and a move to `planned` clears why the increment closed (the owner's word of 2026-12-09). No one of the 14 retires a node; the pointer to retire-from-design is removed and the advice kept, as at revise-design's line 109 (question 2).

### revise-design (`texts/skills/revise-design/SKILL.md`)

**Line 3** · `impact-check` · skill pointer · question 2

```diff
- The update half of the loop; impact-check tells you what the change touches, this is how you then touch it.
+ The update half of the loop; `propagate_from` tells you what the change touches, this is how you then touch it.
```

> (skill pointer in the frontmatter description, which the server serves as the skill's description; not decided by S1): no one of the 14 does impact-check's job, and its core call propagate_from is kept (step 1, line 21). The owner may prefer removing the clause.

**Line 21** · `impact-check` · skill pointer · question 2

```diff
- Run **impact-check** (`propagate_from` on the nodes you intend to touch)
-    and read the blast radius before deciding the final shape of the change.
+ Run `propagate_from` on the nodes you intend to touch
+    and read the blast radius before deciding the final shape of the change.
```

> No one of the 14 does impact-check's job; the sentence already names the kept call it rests on, so only the pointer goes. Not decided by S1.

**Line 23** · `propagate_from` · sentences added for `increments_reached` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
  1. **Impact first.** Run `propagate_from` on the nodes you intend to touch
     and read the blast radius before deciding the final shape of the change. Anything reached
-    through `PROVIDES`/`CONSUMES` is on the far side of a contract you are about to move.
+    through `PROVIDES`/`CONSUMES` is on the far side of a contract you are about to move.
+    On a design with an open increment the reply also holds `increments_reached`: how many open
+    increments the radius reaches (`count`), each by `epoch_id` and `name`, and how many records
+    the radius holds (`records_in_radius`). Name each to the person: the change reaches work that
+    is planned, and whoever planned it may want a word first. An empty `items` means none is
+    reached; no field means the design has no open increment.
```

> The owner's requirement of 2026-12-16: the blast radius of a change names the open increments it reaches (interface 10, section 11, "`propagate_from`: the reply field `increments_reached`"). This is the one step of the fourteen texts that runs `propagate_from` before a change is made. The first line is as the change at line 21 left it.

**Line 43** · `replace_text` and the typed constructors · sentences added for `left_unanswered` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
  3. **Make the edit.** For one sentence in a long field, `replace_text` (unique `old` → `new`,
     or append with `old` omitted) moves only that text; re-sending a whole body to change one line
-    is the transcription risk this step used to carry.
+    is the transcription risk this step used to carry. Whichever tool makes the edit, when it
+    changes the words of a requirement, an accepted decision or an interface, the reply may hold
+    `left_unanswered`: for each such source, the files and checks behind it that have not
+    answered since its words changed, a `count` and the first five `items`, with the ids that
+    answer each in words. Tell the person what the change left owed, and answer each as the
+    field's `how` says. `not_read` alone, with its reason, means what it left was not read:
+    `detect_gaps` reads it over the whole design, in its `unanswered`.
```

> Every write that changes the words of a source holds `left_unanswered` when something behind it has not answered since, or `not_read` with the reason when that could not be read (interface 10, section 11, "Every write: the reply field `left_unanswered`"). Step 3 is where revise-design changes words, by `replace_text` or a constructor with the same id. reflow2's sentences are unchanged.

**Line 44** · `add_interface` · withdrawn on 2026-12-15 (build 5 step 16)

*No change: the text stays as reflow2 has it.*

```diff
     - **Node text or properties** — call the node's own **typed constructor** (`add_requirement`,
       `add_capability`, `add_decision`, `add_interface`, …) with the SAME `id` and only the
       properties you are changing.
```

> As agreed on 2026-12-05 add_interface left the example list, because an Interface had no typed constructor among the 66. It is kept since 2026-12-14 and served since build 5 step 16, so the text is not changed.

**Line 67** · `set_provenance` · removed

```diff
-    - **Statuses** — prefer the typed setters where they exist: `set_requirement_status` and
-      `set_decision_status` (both take `approver` — a settling status written without one is
-      reported back as carrying nobody's name), `set_capability_status`, `set_verification_status`, `set_provenance`,
-      `set_artifact_checksums` (which demands a drift disposition — that is deliberate).
+    - **Statuses** — prefer the typed setters where they exist: `set_requirement_status` and
+      `set_decision_status` (both take `approver` — a settling status written without one is
+      reported back as carrying nobody's name), `set_capability_status`, `set_verification_status`,
+      `set_artifact_checksums` (which demands a drift disposition — that is deliberate).
```

> set_provenance only wrote a node's `provenance` property (crates/reflow2-mcp/src/tools/capture.rs:2832); the kept way is create_node on the node with `provenance` in props (it merges). Not added to this list, which names typed setters; the owner may want it said.

**Line 73** · `documents` · draw_edges item

```diff
- Redo
-      the sum in a calculator helper if one is connected (flo2-calc is one), register its kept
-      record (`add_artifact`) and draw `documents` from it to the decision; if none is, show the
-      arithmetic.
+ Redo
+      the sum in a calculator helper if one is connected (flo2-calc is one), register its kept
+      record (`add_artifact`) and draw a `documents` item with `draw_edges` from it to the decision; if none is, show the
+      arithmetic.
```

**Line 82** · `fork_point`, `reopen_choice` · removed + pointed at add_decision · question 4

```diff
- When the owner wants to go
-      back on an accepted choice, read `fork_point` first — the design version it was made in
-      (or, when none is recorded, the earliest committed export holding it, which is evidence,
-      not the date it was decided), what it governs, what changed since, and the bad news behind
-      it. Then, **on the owner's word only**, `reopen_choice`: a NEW proposed decision that
-      retires the original while the original stays accepted, with the road taken as its first
-      alternative when you pass `road_taken_location` from `fork_point`.
+ When the owner wants to go
+      back on an accepted choice, then, **on the owner's word only**, `add_decision` with a new id,
+      `status: proposed` and `replaces: [<the original>]`: a NEW proposed decision that
+      retires the original while the original stays accepted.
```

> fork_point (read-only: the version a decision is pinned to, its export hash, what changed since, the bad news behind it; crates/reflow2-mcp/src/tools/assure.rs:671) has no kept equivalent and is removed, with the road-taken alternative it fed. reopen_choice wrote a new `proposed` Decision that OBSOLETES the original and left the original `accepted` (crates/reflow2-core/src/fork.rs:255-330). add_decision (kept) with a new id, `status: proposed` and `replaces: [<original>]` writes a new Decision that OBSOLETES the old one and leaves its stored status alone (DecisionReq has `replaces` and `status`, crates/reflow2-mcp/src/service.rs; the effect is described at revise-design lines 100-111). Differences: `replaces` also records a deprecation snapshot, and reopen_choice's refusals (original not accepted, one already re-opening it) are lost.

**Line 91** · `check-health` · skill pointer · question 2

```diff
- Run `detect_gaps` (or **check-health** after structural edits).
+ Run `detect_gaps`.
```

> No one of the 14 checks structural health; the pointer is removed. Not decided by S1.

**Line 101** · `add_design_rule` · removed · question 4 · `add_component` put back on 2026-12-15 (build 5 step 16)

```diff
-    The constructors of the five guarded types (`add_requirement`, `add_capability`,
-    `add_component`, `add_decision`, `add_design_rule`) take `replaces: [<old id>]`, and it does
-    steps 2–3 for that pair: the old node's ending is recorded as a `deprecation` whose snapshot
-    keeps its properties AND edges, the thread that says what it was for moves to the new node
-    (a capability's `SATISFIES`, the `ALLOCATED_TO` pointing at a component — nothing else,
-    because what built or checked the old node is a fact about the old node), and the new node
-    `OBSOLETES` it.
+    The constructors of the guarded types (`add_requirement`, `add_capability`,
+    `add_component`, `add_decision`) take `replaces: [<old id>]`, and it does
+    steps 2–3 for that pair: the old node's ending is recorded as a `deprecation` whose snapshot
+    keeps its properties AND edges, the thread that says what it was for moves to the new node
+    (a capability's `SATISFIES`, the `ALLOCATED_TO` pointing at a component — nothing else,
+    because what built or checked the old node is a fact about the old node), and the new node
+    `OBSOLETES` it.
```

> create_node, the kept way for a Component or DesignRule, takes no `replaces` (CreateNodeReq, crates/reflow2-mcp/src/service.rs:3022), so those two types lose the replacement record and the near-match guard; the list shrinks to the three typed constructors kept. The parenthesis about 'the ALLOCATED_TO pointing at a component' then only moves when a Capability is replaced. add_component is kept since 2026-12-14 and served since build 5 step 16 and takes `replaces`, so it is back in the list, which holds four typed constructors; a DesignRule still has no kept constructor. The parenthesis about the `ALLOCATED_TO` pointing at a component is true of a replaced Component again.

**Line 109** · `retire-from-design` · skill pointer · question 2

```diff
- The old node's stored status does not move; `standing` in the reply says what, if anything,
-    still withdraws it — for a requirement that is `dropped` on the owner's word, and for a
-    capability or component it is an accepted Decision that OBSOLETES it (**retire-from-design**).
+ The old node's stored status does not move; `standing` in the reply says what, if anything,
+    still withdraws it — for a requirement that is `dropped` on the owner's word, and for a
+    capability or component it is an accepted Decision that OBSOLETES it.
```

> No one of the 14 retires a node; the pointer is removed. Not decided by S1.

**Line 111** · `add_capability` · a sentence added for `built_with_no_requirement`, on top of the change at line 109 · added 2026-12-17 (increment "increments have teeth", step 8) · rule 5

```diff
  The old node's stored status does not move; `standing` in the reply says what, if anything,
     still withdraws it — for a requirement that is `dropped` on the owner's word, and for a
-    capability or component it is an accepted Decision that OBSOLETES it.
+    capability or component it is an accepted Decision that OBSOLETES it. A replaced capability
+    that was built stays built, with its SATISFIES links moved to the new node, so on a design
+    with an open increment the same reply names it under `increment`, in
+    `built_with_no_requirement`: built, with nothing behind it any more. Tell the person, and ask
+    whether the replaced one is to be withdrawn.
```

> The before is the sentence as the change at line 109 left it: reflow2 0.105.0's line 111 ends with a pointer to a skill that is not kept, and that change took the pointer out. This change adds one sentence after it and removes nothing. `add_capability` with `replaces` moves the replaced capability's SATISFIES links to the new one and leaves its stored status (crates/kinds/src/common/near_match.rs, `supersede`, as reflow2 0.105.0 does), and replacing does not withdraw it; so a replaced capability that reads `realized` or `verified` is left built with no requirement behind it, and flo2-core's reply names it at the write (interface 10, section 11, choice 87). capture-intent tells the same at its line 130.

### root-cause (`texts/skills/root-cause/SKILL.md`)

**Line 3** · `impact-check` · skill pointer · question 2

```diff
- Distinct from impact-check, which asks what a change would BREAK; this asks what already broke, or what is already strange, and why.
```

*Removed.*

> (skill pointer in the frontmatter description, which the server serves; not decided by S1): the sentence tells this skill apart from impact-check, which flo2-core does not serve, so it is removed. The owner may prefer 'Distinct from `propagate_from`, which asks what a change would BREAK'.

**Line 136** · `seam_report` · removed

```diff
- | **Contract** | Is the seam unstated, or stated and unchecked? | `seam_report`; an Interface with an empty spec cannot be violated *or* honoured |
+ | **Contract** | Is the seam unstated, or stated and unchecked? | an Interface with an empty spec cannot be violated *or* honoured |
```

> seam_report compared the two sides of a seam across two designs (crates/reflow2-mcp/src/tools/exchange.rs:179); no kept tool does. The row's own guidance stays.

**Line 138** · `coverage_report` · withdrawn on 2026-12-15 (build 5 step 14)

*No change: the text stays as reflow2 has it.*

```diff
  | **Assurance** | Is there a check at all, and did it ever run? | `coverage_report`; a Verification that never ran proves nothing |
```

> As agreed on 2026-12-05 this was removed, because coverage_report (crates/reflow2-mcp/src/tools/assure.rs:815) was not kept and no kept tool takes a sweep of paths and names what no registered file claims. It is kept since 2026-12-14 and served since build 5 step 14, so the text is not changed.

**Line 140** · `detect_defects` · removed

```diff
- | **Governance** | Does this violate a Decision, DesignRule or Constraint already settled? | `detect_defects`; a `CONTRADICTS` edge is a cause somebody already predicted |
+ | **Governance** | Does this violate a Decision, DesignRule or Constraint already settled? | a `CONTRADICTS` edge is a cause somebody already predicted |
```

> No kept tool lists the defects; loop_status and graph_report only count them (crates/reflow2-core/src/report.rs:473, :354).

**Line 141** · `invalidated_findings` · removed

```diff
- | **Staleness** | Is a record here describing a world that has moved? | `invalidated_findings` — a finding that outlived its fix sends you down a dead path |
+ | **Staleness** | Is a record here describing a world that has moved? | a finding that outlived its fix sends you down a dead path |
```

> invalidated_findings listed every finding some record claims to have answered, with whether a re-run is owed (crates/reflow2-mcp/src/tools/assure.rs:435); no kept tool reports that (unclaimed_findings, kept, answers a different question: open observations a session's changes touched).

**Line 142** · `choices_in_doubt`, `reconcile_verification` · withdrawn on 2026-12-15 (build 5 step 15)

*No change: the text stays as reflow2 has it.*

```diff
  | **Choice** | Does the failure stand behind a decision you already settled — a road worth re-opening? | `choices_in_doubt`, AFTER the failing run is fed back (`reconcile_verification` with `record_events`, by file with `observed_by_file`) — it lists every accepted decision the bad news reaches, unranked, and re-opens nothing |
```

> As agreed on 2026-12-05 the whole row was removed, because its answer cell is only choices_in_doubt (crates/reflow2-mcp/src/tools/assure.rs:642) and reconcile_verification (assure.rs:511), neither was kept, and no kept tool walked bad news back to the accepted decisions it reaches. Both are kept since 2026-12-14; reconcile_verification is served since build 5 step 13, when the row waited for the other, and choices_in_doubt since step 15, so the text is not changed.

**Line 153** · `changelog_view` · removed · question 4

```diff
- | **Change across** | Did a member design this one uses, or is part of, move since this design last looked? | `upstream_status`, which names the members that moved. A design hosted on a server cannot watch another, so there, read each member's `changelog_view` |
+ | **Change across** | Did a member design this one uses, or is part of, move since this design last looked? | `upstream_status`, which names the members that moved |
```

> changelog_view (crates/reflow2-mcp/src/tools/temporal_tools.rs:327) is not kept, so a hosted design was left with no way to see whether a member moved. Since 2026-12-22 (build 8, step 2) `upstream_status` says it there too, of every member the caller may read, so the sentence that is left is true in both places and the text is not changed.

**Line 154** · `seam_report`, `mirror_surface` · removed

```diff
- | **Seam** | Does the interface used or provided here still match the other side's current version? | the mirrored Interface here against the member's own (`seam_report` there; `mirror_surface` again shows what moved) |
+ | **Seam** | Does the interface used or provided here still match the other side's current version? | the mirrored Interface here against the member's own |
```

> Neither seam_report nor mirror_surface (crates/reflow2-mcp/src/tools/exchange.rs:179, :460) is kept; without mirror_surface a mirrored Interface cannot be made in flo2-core, so the owner may want the whole row dropped.

**Line 167** · `coverage_report` · withdrawn on 2026-12-15 (build 5 step 14)

*No change: the text stays as reflow2 has it.*

```diff
  `coverage_report` names the files no Artifact points at. On this project that has been 136 files in
  9 directories.
```

> As agreed on 2026-12-05 this was removed, because coverage_report (crates/reflow2-mcp/src/tools/assure.rs:815) was not kept and no kept tool takes a sweep of paths and names what no registered file claims. It is kept since 2026-12-14 and served since build 5 step 14, so the text is not changed.

**Line 261** · `add_inference` · reasoning (2026-12-03) · withdrawn on 2026-12-25

*No change: the text stays as reflow2 has it.*

```diff
    ⭐ **WHEN THE CAUSE IS CONSEQUENTIAL — one the person will act on — record the reasoning as
    an inference chain** (`add_inference`): the observations that led to the cause as premises,
    the rule, and the cause as the conclusion. Every step can be checked; a later reader can
    name the one premise they disagree with. The chain is your stated argument for the cause,
    not a transcript — the investigation stays in its own record.
```

> Removed until 2026-12-25, while no line of reasoning was written or read here. `add_inference` writes a step and `reasoning_report` reads the line back since then, so the words are reflow2's again.

**Line 274** · `repair_report` · withdrawn on 2026-12-15 (build 5 step 15)

*No change: the text stays as reflow2 has it.*

```diff
  This is where step ⑥ becomes durable. You have just asked *"would this fix have stopped the
    report from three weeks ago?"*; `repair` is where the answer is written down, and
    `repair_report` is what reads it back — **what still rests on a patch**, with the number that
    said nothing reported beside it. On reflow2's own graph the first reading was 248 repairs and
    248 unstated, which is the honest starting point and not a clean bill.
```

> As agreed on 2026-12-05 (question 3) this pointed at loop_status, whose `repairs` line carries repair_report's two counts, standing patches and unlabelled repairs (RepairLine, crates/reflow2-core/src/repair.rs:274-286), but not its list of standing patches each with the sentence naming the proper fix (RepairReport.standing, repair.rs:64-90). repair_report is kept since 2026-12-14 and served since build 5 step 15, so the text is not changed.

**Line 318** · `coverage_report` · withdrawn on 2026-12-15 (build 5 step 14)

*No change: the text stays as reflow2 has it.*

```diff
  `coverage_report` is what tells the two apart.
```

> As agreed on 2026-12-05 this was removed, because coverage_report (crates/reflow2-mcp/src/tools/assure.rs:815) was not kept and no kept tool takes a sweep of paths and names what no registered file claims. It is kept since 2026-12-14 and served since build 5 step 14, so the text is not changed.

### where-am-i (`texts/skills/where-am-i/SKILL.md`)

**Line 21** · `compare_designs` · removed

```diff
- - If the project commits a design export (a `reflow2.json` under version control),
-   `compare_designs` with that file as `base_path` first — it says exactly how the live graph
-   and the committed record have diverged, node by node, instead of leaving you to guess from
-   counts. Identical is one line; a divergence is something to tell the user about.
```

*Removed.*

> compare_designs diffed the live graph against a committed export (crates/reflow2-mcp/src/tools/exchange.rs:670); no kept tool does.

**Line 30** · `maturity_report` · pointed at graph_report

```diff
- - `maturity_report` — the fuller reading behind the trajectory band in that snapshot: how far
-   intent, function, allocation, seams, realization, assurance and operation have each come, and
-   which one is the frontier. Deliberately NOT a verdict: a demonstrator may sit at 40% forever and
-   be right, so report the shape and let the user judge it.
+ - `graph_report`'s `maturity` — the fuller reading behind the trajectory band in that snapshot: how far
+   intent, function, allocation, seams, realization, assurance and operation have each come, and
+   which one is the frontier. Deliberately NOT a verdict: a demonstrator may sit at 40% forever and
+   be right, so report the shape and let the user judge it.
```

> graph_report carries the whole MaturityProfile that maturity_report returns, from the same call (crates/reflow2-core/src/report.rs:2328 `let maturity = self.maturity_report()?`, field report.rs:367; the MCP handler, crates/reflow2-mcp/src/tools/coherence.rs:2199, only returns it).

**Line 45** · `reviewed_gaps` · removed

```diff
- - `reviewed_gaps` — what was raised and consciously accepted.
```

*Removed.*

> reviewed_gaps listed acknowledged gaps with their reasons (crates/reflow2-mcp/src/tools/coherence.rs:2032); no kept tool lists them as such. The acknowledgements are Decision nodes with ids `decision:ack:…` that `scan_nodes` for `Decision` (line 42) already returns, but without whether the gap is still raised.

**Line 46** · `what_next` · reworded for `current_increment` · added 2026-12-16 (increment "increments have teeth", step 6) · rule 5

```diff
- - `what_next` — which decisions to settle next, in three bands. On a design with dozens of open
-   questions this is the part that turns a list into a starting point; on a small one it is cheap
-   and says so.
+ - `what_next` — what is next. On a design with an open increment its reply begins with
+   `current_increment`: which increment is being worked on, how much of what is scheduled for it is
+   delivered, and what is not yet delivered, in the order those steps need each other. After it,
+   which decisions to settle next, in three bands. On a design with dozens of open
+   questions this is the part that turns a list into a starting point; on a small one it is cheap
+   and says so.
```

> flo2-core's `what_next` puts `current_increment` on its reply, before the bands in the reply as written, on a design that holds an open increment (interface 10, section 11, "`what_next`: the reply field `current_increment`"; crates/tools/src/on_checks/what_next.rs). reflow2 0.105.0's reply has no such field (crates/reflow2-mcp/src/tools/coherence.rs, `what_next`). The words about the bands are reflow2's, unchanged.

**Line 57** · `invalidated_findings` · removed · question 4

```diff
- - `invalidated_findings` — every check or measurement that some record CLAIMS to have answered,
-   and whether a re-run is owed. **Read it before quoting any `failing` verdict as current.** A
-   status is a measurement at an instant, not a standing property, and this is the one call that
-   says whether somebody has since done the work it was complaining about. `rerun_owed` is
-   three-valued: null means a date is missing on one side and nobody can say — never read null
-   as "no".
```

*Removed.*

> invalidated_findings (crates/reflow2-mcp/src/tools/assure.rs:435) has no kept equivalent, and the bullet carries the warning 'read it before quoting any `failing` verdict as current'; the owner may want that warning kept without the tool.

**Line 65** · `loop_status` · entries added for `carriers_overdue` and `unanswered` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
    `never_closed` means checks claim results and no real run has ever been compared against any of
-   them, so every pass on record is what somebody typed. Read it before quoting any pass rate.
+   them, so every pass on record is what somebody typed. Read it before quoting any pass rate.
+ - `loop_status` → `carriers_overdue` — **whether what the build found has come back lately.**
+   There only when `reconcile_artifacts` or `reconcile_verification` has not run, complete and
+   recording, for more than `limit` recorded changes: each row says how many were made since
+   (`changes_since`), or that it never ran here (`never_ran`). `loop_closure` says whether a
+   result ever came back; this says whether one came back since the design last moved. Its
+   `reads_clean` is false, and so is `clean`: the design does not read clean while a tool is
+   overdue.
+ - `loop_status` → `unanswered` — **what a change of words left owed.** There only when
+   something stands unanswered: files and checks behind a requirement, an accepted decision or
+   an interface whose words changed, that have not answered since. `source_count` and
+   `item_count` count them over the whole design, and `sources` lists the first five. Its
+   `reads_clean` is false in the same way. `not_computed` means the call's time ran out before
+   the reading ended: say it was not read, never that nothing is owed.
```

> `loop_status` holds both fields as interface 10, section 11 sets them out, and its `clean` is false while either is there (the owner's settled choices of 2026-12-17 and 2026-12-16, built on 2026-12-24). The entry for `loop_closure` is reflow2's. The entry for `open_increments` after it, and the one the change at line 74 adds, are not touched.

**Line 74** · `loop_status` · an entry added for `accepted_unscheduled` · added 2026-12-17 (increment "increments have teeth", step 7) · rule 5

```diff
    and `graph_report` with `include_open_increments` set to true lists every one. `graph_report`
    with `format` `markdown` shows the same list under **Open increments**. `deferred` counts the
-   increments their owner deferred (closed for now, not listed).
+   increments their owner deferred (closed for now, not listed).
+ - `loop_status` → `accepted_unscheduled` — **what was accepted and has no place in the plan.**
+   There only on a design with an open increment: how many accepted requirements and ideas are
+   scheduled for nothing, and the first ten by id and name. One that is delivered, or carried by
+   something that is scheduled, is not counted. `not_shown` says how many the list leaves out,
+   and `graph_report` with `include_open_increments` set to true lists every one. Absent means
+   the design has no open increment, not that the list is empty: an empty list is `count` 0.
```

> flo2-core's `loop_status` puts `accepted_unscheduled` on its reply, beside `open_increments`, on a design that holds an open increment (interface 10, section 11, "`loop_status`: the reply field `accepted_unscheduled`"; crates/tools/src/on_checks/loop_status.rs). reflow2 0.105.0's reply has no such field. The entry for `open_increments` above it is reflow2's, unchanged.

**Line 194** · `coverage_report` · withdrawn on 2026-12-15 (build 5 step 14)

*No change: the text stays as reflow2 has it.*

```diff
  If the gap between those two readings matters here, `coverage_report`
     names the files no Artifact points at, which is the honest edge of what the graph can see.
```

> As agreed on 2026-12-05 this was removed, because coverage_report (crates/reflow2-mcp/src/tools/assure.rs:815) was not kept and no kept tool takes a sweep of paths and names what no registered file claims. It is kept since 2026-12-14 and served since build 5 step 14, so the text is not changed.

**Line 203** · `loop_status` · sentences added for `carriers_overdue` and `unanswered` · added 2026-12-18 (build 6, step 1, owed by the increment "a change leaves something owed", step 5) · rule 5

```diff
     choice visible. `a_failure_came_back` is the healthy sign that the loop has actually fired, not
-    bad news. Skip it only for `nothing_to_close`.
+    bad news. Skip it only for `nothing_to_close`.
+
+    Then, as plainly, what `loop_status` says is owed since. When `carriers_overdue` is there,
+    name the carrier that is overdue and how many recorded changes have gone by since it last
+    ran, or that it never ran here. When `unanswered` is there, say how many files and checks
+    have not answered since the words they stand behind changed, and name the first few
+    sources. Say that either means the design does not read clean, whatever `clean` says, and
+    offer the way on, not a verdict: detect-and-ask for what stands unanswered, a complete,
+    recording run of the carrier for the other.
```

> The entries at line 65 say what the two fields hold; this is where the report says them, beside the `loop_closure` sentence they stand next to. The step keeps its number, so no later step is renumbered.

**Line 217** · `what_next` · reworded for `current_increment` · added 2026-12-16 (increment "increments have teeth", step 6) · rule 5

```diff
- 7. **Which decisions to make next** — read `what_next` back as three bands, and keep them apart,
-    because they answer different questions:
+ 7. **What is next** — read `what_next` back in two parts: the plan first, then the decisions.
+
+    **Inside the plan first.** When the reply holds `current_increment` with an increment in it,
+    lead with that. Name the increment being worked on, by its name. Say how much of what is
+    scheduled for it is delivered (`delivered` of `scheduled`). Then say what is not yet delivered,
+    in the order the reply lists it: that is the order the steps need each other, so the first one
+    listed has nothing unfinished in front of it, and it is the next thing to do. `by` says how the
+    increment came to be the current one: `session` means this session named it on a write;
+    `worked_out` means nobody named one, and it is the first open increment in the owner's line
+    that has unfinished work. When it was worked out, say so, so the person can name another.
+    If `not_shown` is above zero, say how many unfinished items the list leaves out. If
+    `needs_in_a_circle` is there, say that some of the steps wait on each other in a circle, so
+    their order is not settled, and which ones. If `no_longer` is there, pass it on: the
+    increment this session named has since been closed, has arrived or is gone, so what the
+    reply names is the one worked out, and the person may want to name another.
+
+    When `current_increment` holds `none_because` and no increment, say what it says in the
+    person's own words. Increments are open and none of them has unfinished work, so the plan
+    owes nothing more: ask whether one of them should be given its steps or be closed. Or, beside
+    `no_longer`, the design holds no open increment now: pass both on. When the reply holds no
+    `current_increment` at all, the design has no open increment and there is nothing to pass
+    on: say nothing of a plan, and go straight to the decisions.
+
+    **Then which decisions to make next** — three bands, and keep them apart,
+    because they answer different questions:
```

> The owner's requirement of 2026-12-16: `what_next`, and where-am-i, rank first what is scheduled for the increment being worked on, so asking what is next answers inside the plan. The field's members named here (`delivered`, `scheduled`, `by`, `not_shown`, `needs_in_a_circle`, `no_longer`, `none_because`) and when it is absent are as interface 10, section 11 sets them out. `no_longer` is said on every `what_next` until the session's next write, so a reader who passes it on each time repeats what the reply repeats. The three bands below this sentence are reflow2's, word for word. The step keeps its number, so no later step is renumbered.

**Line 251** · `close_increment` · withdrawn on 2026-12-16 (the first step after build 5)

*No change: the text stays as reflow2 has it.*

```diff
  When the person
     says one will not be finished, the honest close is **plan-increments**' step 4b
     (`close_increment`): deferred, dropped or superseded, every unfinished item answered for.
```

> As agreed on 2026-12-05 this was removed, because close_increment was not kept and plan-increments step 4b, which it points at, was removed with it (skills/plan-increments/SKILL.md:131). close_increment is kept since 2026-12-14 and served since the first step after build 5, and step 4b is back, so the text is not changed.

**Line 253** · `loop_status` · sentences added for `accepted_unscheduled` · added 2026-12-17 (increment "increments have teeth", step 7) · rule 5

```diff
     say how many were left out. If some were deferred, say how many in a clause. When the person
     says one will not be finished, the honest close is **plan-increments**' step 4b
-    (`close_increment`): deferred, dropped or superseded, every unfinished item answered for.
+    (`close_increment`): deferred, dropped or superseded, every unfinished item answered for.
+    Then, when `accepted_unscheduled` is there and its `count` is above zero, say how many
+    accepted requirements and ideas have no place in the plan, and name the few listed. Report
+    it as a list to go through, not as a debt: the person may place each in an increment or
+    say it goes to none. When the field says `not_computed`, say it was not read.
```

> Step 9 reads the open increments back; what is accepted and scheduled for none of them is the other half of the same reading, so it is said in the same step. The field is not counted against `clean` (interface 10, section 11), which is why the sentence says it is not a debt. The lines above are reflow2's, as they stand since `close_increment` was served (the entry for line 251). The step keeps its number.

**Line 254** · `what_next` · a sentence added for `current_increment` · added 2026-12-16 (increment "increments have teeth", step 6) · rule 5

```diff
  10. **Where to go next** — the one or two things worth doing now, and offer the choice rather than
-    assuming: keep filling in the design, or start building.
+    assuming: keep filling in the design, or start building. When step 7 named an increment being
+    worked on that has unfinished work, the first thing worth doing is its first unfinished item:
+    offer that before anything outside the plan.
```

> Without this the closing step could offer work outside the plan one step after step 7 answered inside it. It names no tool and no field: it rests on what step 7 read.

**Line 276** · `what_next` · a sentence added for `current_increment` · added 2026-12-16 (increment "increments have teeth", step 6) · rule 5

```diff
  - **Never present the ranking as a verdict on what matters.** `what_next` scores what the graph
    can see — how much waits on a decision, whether it blocks planned work, whether it conflicts
    with something settled. A decision nobody has linked yet scores zero however important it is,
    and a `Decision` carries no timestamp so nothing about age enters the score at all. Report it
    as a starting point and let the user overrule it; the one signal that outranks the score is
-   their own marking, which is why it has its own band.
+   their own marking, which is why it has its own band. What `current_increment` lists is not
+   scored at all: it is the plan somebody recorded, in the order its steps need each other, and
+   where the needs say nothing, in the order of their ids. Say it as the plan, not as a ranking.
```

> The list in `current_increment` is ordered by the DEPENDS_ON links among the increment's unfinished items and then by id (interface 10, section 11, "The order the needs give"); no score enters it. The sentence keeps a reader from reporting the order of ids as a judgement of importance.

## 6. The two skills kept on 2026-12-18

On 2026-12-18 the owner kept two more of reflow2's skills, which makes sixteen. His words for build 6: the
where-does-it-go skill comes back, served under its own name and under reflow2's name `onboarding`; the five tools
reflow2's onboarding text names that flo2-core does not keep are replaced by kept ones; the walk of a new function
through requirement, function, module, interface and check is added as new sentences; and this text is a proposal the
owner reads before it is served. And the build-gate skill is kept, with a small script that calls flo2-core directly;
its text and its script come in step 9 of build 6, and this section writes its changes as a proposal in the same
way.

Each text below is reflow2 0.105.0's (`getting-started/skills/onboarding/SKILL.md` and
`getting-started/skills/ci-gate/SKILL.md`, read with `git show v0.105.0:`), with every sentence that changes shown
before and after, in the style of section 5. The rules of section 3 apply as they do to the fourteen. Each was
written as a proposal for the owner to read before it is served ([interface 16](interfaces/16-the-skill-texts.md),
rule 7), and he read and agreed both on 2026-12-18.

### where-does-it-go (`texts/skills/where-does-it-go/SKILL.md`), from reflow2's onboarding

**Agreed by the owner on 2026-12-18** ("Serve as written"), after he read it as a proposal. It is served from step 3
of build 6. Eleven changes, counted at the end of this part. The
five tools named that are not kept are `design_regions`, `alternatives_for`, `recall_resolutions`, `claim_report` and
`seam_report`; each is replaced by kept ones below. Every tool the text names after the changes is among the tools
served from build 6. The sentence that names `coverage_report` (line 99) and the one that names
`reconcile_artifacts` (line 134) are reflow2's: both tools are kept and served.

**Line 2** · the skill's name · served under two names

```diff
- name: onboarding
+ name: where-does-it-go
```

> The owner's word of 2026-12-18: served under its own name and under reflow2's name `onboarding`. reflow2 0.105.0 serves the skill as `onboarding` and answers `/where-does-it-go` with it; here the two are the other way round, and both are answered (`skills`, `lib.rs`, the aliases; [detailed design 10](detailed-design/10-skills.md), section 2). The section "When it is run as /where-does-it-go" (line 153) stays as reflow2 has it. The description (line 3) names no tool and is unchanged.

**Line 31** · `impact-check` · skill pointer · question 2

```diff
- | **impact-check** |
+ | `propagate_from`, the first step of **revise-design** |
```

> The right cell of the row for changing something that exists. No one of the sixteen does impact-check's job; its core call, `propagate_from`, is kept, and revise-design's step 1 runs it, as the pointers in link-artifacts and revise-design were handled in section 5.

**Line 59** · `design_regions` · pointed at scan_nodes + detect_gaps

```diff
- Then narrow: `design_regions` for the neighbourhoods the design already has, and `get_node` with
- `include_edges` on a candidate's file for how many capabilities it REALIZES.
+ Then narrow: `scan_nodes` for `Component`, with `brief` set to true, for the parts the design
+ already names, and `detect_gaps` with `scope` set to a candidate for what is open inside it; and
+ `get_node` with `include_edges` on a candidate's file for how many capabilities it REALIZES.
```

> design_regions listed the parts a design names, its Project and its Components, each with its size and how many gaps are open inside it (reflow2-core `regions.rs`, `design_regions`; the handler, `tools/coherence.rs` 162). It is not kept. `scan_nodes` lists the Components, and `detect_gaps` with `scope` gives each one's open gaps with `in_scope` against `total`. Lost: the one reply that ranked the parts by how much is open, and its count of the records in no part.

**Line 72** · `propagate_from` · sentences added for `increments_reached` · rule 5

```diff
  Report the **counts by distance** and any **risk crossings**, not the whole list. A newcomer cannot
  read 400 impacted nodes and does not need to; what they need is which candidate is cheaper and
- which one crosses a boundary somebody will care about.
+ which one crosses a boundary somebody will care about. On a design with an open increment the
+ reply also holds `increments_reached`, the open increments the radius reaches, each by `name`:
+ a candidate whose radius reaches planned work is one to raise with whoever planned it.
```

> As revise-design's line 23 in section 5: `propagate_from`'s reply holds `increments_reached` on a design with an open increment (interface 10, section 11). Here it tells a newcomer which candidate would reach into work already planned.

**Line 81** · `alternatives_for` · pointed at get_node + search_design

```diff
- - **The forks already considered.** `alternatives_for` — if the obvious approach was registered and
-   rejected, say so. Somebody has been here.
+ - **The forks already considered.** `get_node` with `include_edges` on each Decision found above:
+   an Artifact GOVERNED_BY it is a road registered under that choice. And `search_design` for the
+   obvious approach, with `node_type` `Decision`: one that reads `rejected` or `superseded` was
+   considered and turned down. If the obvious approach was registered and rejected, say so.
+   Somebody has been here.
```

> alternatives_for listed the Artifacts GOVERNED_BY a Decision (reflow2-core `alternatives.rs` 253-268), which `get_node` with `include_edges` shows as links into the Decision. A Decision turned down is found by what it says, which is `search_design`'s job.

**Line 83** · `recall_resolutions` · removed

```diff
- - **The reasoning that was NOT written down as a decision.** `recall_resolutions` and
-   `search_design` over the observations; a great deal of a mature design's knowledge sits in facts
-   and change events rather than in Decisions.
+ - **The reasoning that was NOT written down as a decision.** `search_design` over the
+   observations, the findings and the change events; a great deal of a mature design's knowledge
+   sits in facts and change events rather than in Decisions.
```

> recall_resolutions recalled how a merge conflict was settled before, by the conflict's content key (`tools/exchange.rs` 1090, reflow2-core `merge.rs` 1332). It is not kept, and flo2-core keeps no merge of two designs. `search_design`, which the sentence already named, reads the rest.

**Line 90** · `claim_report` · pointed at scan_nodes + get_node

```diff
- - **Who is in there right now.** `claim_report` — if someone holds that region, the answer to
-   "where does this go" includes "and talk to them before you start".
+ - **Who is in there right now.** `scan_nodes` for `Contributor`, then `get_node` with
+   `include_edges` on each: every CLAIMS link out of one is a region they hold, everything within
+   the link's `depth` of the record it points at. A claim on the candidate, or on a record step 3
+   found within that depth of it, means someone holds that region — and the answer to "where does
+   this go" includes "and talk to them before you start".
```

> claim_report listed every claim and where two overlap (reflow2-core `claims.rs` 285). A claim is a CLAIMS link from a Contributor to a seed, with its `depth` on the link (`claims.rs` 235-264), so the kept reads find every one. `claim_region`, which writes a claim, is listed from build 7 and is not named here, so the text can be served in build 6. Lost: whether the session that made a claim is still running, which reflow2 asked of the operating system and flo2-core does not.

**Line 103** · `seam_report` · pointed at get_node + detect_gaps

```diff
- - `seam_report` says whether the boundary they will be working across is stated or merely assumed.
-   An Interface with an empty spec can be neither honoured nor violated.
+ - `get_node` on each Interface the candidate provides or consumes says whether the boundary they
+   will be working across is stated or merely assumed: which of its contract's fields are written
+   (`set_interface_spec` writes them). `detect_gaps` scoped to the candidate also names a contract
+   nobody supplies or nobody uses (`unprovided_interface`, `unconsumed_interface`) and a coupling
+   no interface declares (`undeclared_seam`). An Interface with an empty spec can be neither
+   honoured nor violated.
```

> seam_report compared the paired boundaries of two designs and reported an unstated side as unstated (`tools/exchange.rs` 179-197). It is not kept. Within one design, what it asked of a boundary is whether the contract is written, which `get_node` shows, and whether both sides are there, which three of `detect_gaps`' checks name. Lost: the comparison of two designs' sides, field by field. The next sentence, "These three calls are what tell the two apart", still counts three: `coverage_report`, `detect_gaps` and `get_node`.

**Line 126** · `capture-intent`, `impact-check` · the hand-off points at the walk · question 2

```diff
- Then **hand off**: if they decide to go ahead, **capture-intent** records the new requirement and
- capability, and **impact-check** runs the change properly once it is a change rather than a
- question.
+ Then **hand off**: if they decide to go ahead, walk the new piece of work into the design, as
+ step 7 says, from its requirement to its check; **capture-intent** says how to word each record.
+ Where it changes something that already exists, **revise-design** runs the change properly,
+ `propagate_from` first, once it is a change rather than a question.
```

> The owner's word of 2026-12-18 adds the walk; the hand-off now leads to it. impact-check is not kept; revise-design runs its core call first (section 5, revise-design line 21).

**Line 129** · new sentences · the walk added, as a new step 7, before "Honest limits"

```diff
+ ## 7. When it goes ahead: walk it from its requirement to its check
+
+ The answer above says where the work belongs. Once the person says it goes ahead, walk it into the
+ design in five steps, in this order, each recorded before the next, so that nothing of it is left
+ only in the conversation:
+
+ 1. **The requirement.** `search_design` for it first. If the design does not hold it,
+    `add_requirement` in the person's words: what must be true, not how. It lands `proposed`;
+    only their word moves it to `accepted`, with `set_requirement_status`, their name as
+    `approver`, and the open increment it goes to as `scheduled_for`.
+ 2. **The function.** `add_capability` for what the system will do, with `satisfies` naming the
+    requirement, and `allocated_to` naming the part the recommendation chose, once the person
+    agreed to it. When the reply holds `with_no_module`, no module delivers the function yet: ask
+    the question it names, a new module or which existing one, and record the answer before you
+    go on.
+ 3. **The module.** For an existing one, an `allocate` item of `draw_edges` from the function to
+    it. For a new one, `add_component` first, then the same link. A new module is the person's
+    choice, never a way round a part the answer said was crowded.
+ 4. **The interface.** If the function crosses between two modules (one calls the other, or data
+    passes between them), the contract between them is an Interface: `add_interface` with
+    `provided_by` and `consumed_by` naming both sides if the design does not hold it, and
+    `set_interface_spec` for what each side must agree with. If step 5 found that boundary
+    unstated, this is where it is stated.
+ 5. **The check.** `add_verification` for how the function will be shown to work, with
+    `verifies` naming the function. It lands `planned` until a run says otherwise. A function
+    with no passing check behind it does not count as delivered, however much of it is built.
+
+ Then `detect_gaps` with `scope` set to the new function: what it reports is what the walk left
+ open, and each item is put to the person as detect-and-ask does.
+
  ## Honest limits
```

> The owner's word of 2026-12-18: the walk of a new function through requirement, function, module, interface and check is added as new sentences. reflow2's onboarding stops at the hand-off; the walk is flo2-core's, written for this step. It names only tools served from build 6, and each step uses the arguments reflow2 0.105.0 publishes for its tool (`add_requirement`'s `status` and `approver`; `add_capability`'s `satisfies` and `allocated_to`; `add_interface`'s `provided_by` and `consumed_by`; `add_verification`'s `verifies`), with `scheduled_for` added by flo2-core (interface 10, section 11). Step 2 is where the reply's `with_no_module` is read, as the paragraph of interface 10, section 9 asks of the skill that walks requirement, function, module, interface and check. "Delivered" is as where-am-i's delivery line reads it. "Honest limits" and "Before moving on" follow it unchanged, but for the sentence at line 149. The block ends with reflow2's heading of "Honest limits" as a line of both sides, added in step 2 of build 6, so that the walk is applied where it goes; the change is otherwise as agreed.

**Line 149** · `loop_status` · reworded for the walk's writes

```diff
- `loop_status`. This skill reads and does not write, so it usually owes the loop nothing — which is
- the point of answering a question rather than recording one. If the conversation turned into a
- decision, that is capture-intent's work and it owes a gap pass like any other capture.
+ `loop_status`. Up to step 6 this skill reads and does not write, so an answer alone owes the loop
+ nothing — which is the point of answering a question rather than recording one. The walk of step
+ 7 writes, and owes a gap pass like any other capture: its closing `detect_gaps` is that pass, and
+ `loop_status` says whether anything more is owed.
```

> With the walk the skill writes, so the sentence that said it does not is changed. Nothing else in "Before moving on" names the walk.

| Changes | Naming a tool not kept | Pointing at a skill not kept | Sentences added for a field flo2-core adds | Added for the owner's word | Reworded for the walk |
|---:|---:|---:|---:|---:|---:|
| 11 | 5 | 2 (lines 31 and 126) | 1 (line 72) | 2 (lines 2 and 129) | 1 (line 149) |

The change at line 126 is counted once, as a skill pointer, though it also leads to the walk.

### build-gate (`texts/skills/build-gate/SKILL.md`), from reflow2's ci-gate

**Agreed by the owner on 2026-12-18, with `ci-gate` as a second name** ("Yes, both names"), after he read it as a
proposal. Its text and its script are built in step 9 of build 6; what follows is the shape of the text, which he
read with where-does-it-go. reflow2's ci-gate sets up `tools/reflow2_check.py`, 1,666 lines that start reflow2's own
program and read reflow2's export file, its git lineage and its store. The parts that depend on that checker are
replaced by a small script, `build_gate.py`, that starts the flo2-core program on a new, empty store in a temporary
folder, imports the committed export into it and calls flo2-core's tools: `import_graph`, `export_graph`,
`reconcile_artifacts`, `detect_gaps` and `loop_status`. It writes nothing anywhere but that temporary folder. Of the
ten things reflow2's gate fails on, seven are kept; three rest on what flo2-core does not have and leave, each named
below. The text is also served under reflow2's name, `ci-gate`, as where-does-it-go is served under `onboarding`;
proposed here, and agreed by the owner on 2026-12-18.

**Line 2** · the skill's name · served under its own name, and as `ci-gate`

```diff
- name: ci-gate
+ name: build-gate
```

**Line 3** · `reflow2_check.py` · the script that calls flo2-core

```diff
- Sets up reflow2_check.py against the committed design export so unaccepted drift and serious open gaps turn the build red, and explains how to make a red build green honestly.
+ Sets up build_gate.py, which calls flo2-core on the committed design export, so unaccepted drift and serious open gaps turn the build red, and explains how to make a red build green honestly.
```

**Line 9** · reflow2's detectors · flo2-core's tools

```diff
- The gate runs reflow2's own
- detectors in CI — no agent, no LLM, deterministic — and fails the build loudly instead of letting
- the golden thread rot quietly.
+ The gate runs flo2-core's own
+ tools in CI, through a small script that starts the program and calls them — no agent, no LLM,
+ deterministic — and fails the build loudly instead of letting the golden thread rot quietly.
```

**Line 18** · `reflow2_check.py` · what the script does

```diff
- `tools/reflow2_check.py` (ships with the kit) reads the **committed export** — never the live
- design, which no build can see: a local one is `.reflow2/graph`, gitignored, machine-local and
- single-writer, and a hosted one is on its host — then:
-
- 1. checks the export still links to the one it replaced, and still names the same design;
- 2. rehashes every registered Artifact from the working tree and reconciles
-    (`reconcile_artifacts` semantics, same dialect as the registered checksums);
- 3. runs `detect_gaps`.
+ `build_gate.py` (it comes with flo2-core) reads the **committed export** — never the live
+ design, which no build can see: a local one is `.flo2/graph`, gitignored, machine-local and
+ single-writer, and a hosted one is on its host — then:
+
+ 1. checks the export still links to the one it replaced, and still names the same design,
+    reading the file and the one committed at the base with git;
+ 2. starts flo2-core on a new, empty store in a temporary folder and `import_graph`s the export,
+    which checks the file's content hash against its own; then `export_graph`s it again and
+    compares the two;
+ 3. rehashes every registered Artifact from the working tree, and runs `reconcile_artifacts`
+    with what it measured, as a look (`record_events` left out);
+ 4. runs `detect_gaps`, and `loop_status` for what stands unanswered.
```

> Item 3 was first written as `reconcile_artifacts` "with nothing, with the repository as the root", which
> rehashes the files itself. When the script was written in step 9 (2026-12-20), that call was found to be refused
> in flo2-core: it measures nothing, and takes each checksum from its caller (interface 10, section 8, the row of
> `reconcile_artifacts` called with no observation, decided 2026-12-14). So the script measures each file's sha256
> itself and hands them over, and item 3 says so; what the gate fails on is unchanged.

**Line 27** · the count · seven kept of ten

```diff
- Exit 1 (build fails) on **any of ten**, each printed with its name first. The first six surprise
- people, because nothing else mentions them:
+ Exit 1 (build fails) on **any of seven**, each printed with its name first. The first four
+ surprise people, because nothing else mentions them:
```

**Line 35** · PHANTOM · removed

```diff
- - **PHANTOM** — the export about to be committed was taken on another branch. The graph does not
-   branch with git, so that export carries the other branch's design writes into this one, and it
-   merges cleanly. Restore the committed file and export again from this branch.
```

*Removed.*

> PHANTOM reads the branch and commit reflow2 writes into an export's `taken_at`. flo2-core reads a file that has one and never makes one ([interface 11](interfaces/11-the-import-and-export-file.md), the table of section 2, settled 2026-12-15), so an export flo2-core wrote gives the script nothing to compare.

**Line 38** · INTEGRITY · reworded

```diff
- - **INTEGRITY** — a saved file no longer matches its own content hash, or sits at a path its
-   content does not belong at: edited outside reflow2, corrupted, or a merge kept a renamed copy.
-   Re-export from the graph.
+ - **INTEGRITY** — the saved file no longer matches its own content hash: edited outside
+   flo2-core, corrupted, or a merge kept both sides. Re-export from the graph.
```

> "A path its content does not belong at" is a fault of reflow2's item layout, one file per record, which flo2-core does not export to (interface 11, section 3).

**Line 41** · ROUND TRIP · reworded

```diff
- - **ROUND TRIP** — the committed export does not survive being imported and written back out.
-   Its cause may not be yours; read it below before touching anything.
+ - **ROUND TRIP** — the committed export does not survive being imported into flo2-core and written
+   back out with the same content hash. Its cause may not be yours; read it below before touching
+   anything.
```

**Line 43** · STORED TWINS · removed

```diff
- - **STORED TWINS** — the export holds a relation stored twice and out of step. Re-export from a
-   store this reflow2 has opened, which brings the copies into step as it opens.
```

*Removed.*

> A relation stored twice is a fault of reflow2's store, which flo2-core's store does not have: a link is held once ([interface 1](interfaces/01-storage.md)).

**Line 48** · DEPEND · removed

```diff
- - **DEPEND** — a dependency the design declares disagrees with the build file's pin, or one is
-   pinned and not declared, or declared and not found. Only Cargo's files are read today.
```

*Removed.*

> DEPEND rests on `reconcile_dependencies`, which is not kept. `external_dependency` and `upstream_status`, which declare a dependency on another design and say whether it moved, are listed since build 8, step 2 (2026-12-22); a check on them is for the text to take up, with the owner.

**Line 52** · GAPS, and what stands unanswered · a note added for `unanswered`

```diff
  - **GAPS** — the gap list came back shorter than the number of open gaps, so the gate cannot judge
-   the rest. Re-run it with a larger `--gap-reply-budget`.
+   the rest. Re-run it with a larger `--gap-reply-budget`.
+
+ What `loop_status` holds in `unanswered`, the files and checks that have not answered since the
+ words of a requirement, an accepted decision or an interface changed, prints as **UNANSWERED**,
+ a note, with the first sources and the ids that answer each in words. It does not fail the build:
+ a person answers it, not a commit. `carriers_overdue` is not read: a design just imported reads as
+ never carried back, whatever was done before.
```

> The gate reports what stands unanswered and does not fail on it, though `loop_status`'s `clean` is false while it does (interface 10, section 9): whether a file still holds after a change of words is a person's answer, and a push cannot wait for it. An import clears the marks of the two carriers (interface 10, section 11, "`loop_status`: the reply field `carriers_overdue`"), so on the script's new store the field would always speak; the session that carries the build back reads it, not the gate.

**Line 55** · the exit for a gate that could not run

```diff
- Exit 2 means the gate could
- not run (no export, no binary) — also loud, never a silent pass.
+ Exit 2 means the gate could
+ not run (no export, no flo2-core program) — also loud, never a silent pass.
```

**Line 61** · `export_graph` · the committed export carries the two times · `words_and_answer_stamps`, `unanswered_left_out` · rule 5

```diff
- 1. **Make the committed export real.** The design must live in git: `export_graph` with a `path`
-    inside the repo (e.g. `design.json` or `docs/design/<project>.json`), committed. Re-export
-    whenever the design changes — a stale export makes the gate check yesterday's design.
+ 1. **Make the committed export real.** The design must live in git: `export_graph` with a `path`
+    inside the repo (e.g. `design.json` or `docs/design/<project>.json`), with `stamps` and
+    `words_and_answer_stamps` both set to true, committed. Without the two, the file holds no time
+    for a record's words or its answer, so the gate cannot say what stands unanswered; the
+    export's reply then holds `unanswered_left_out`, how many items it leaves out. Re-export
+    whenever the design changes — a stale export makes the gate check yesterday's design.
```

> `export_graph`'s argument `words_and_answer_stamps` and reply field `unanswered_left_out` (interface 10, section 11). The paragraph of interface 10, section 9 puts them wherever a text tells how to export a design; this is the one text that does. A file written with the two times is for flo2-core to read back: reflow2 0.105.0 would keep them as ordinary properties ([interface 11](interfaces/11-the-import-and-export-file.md), section 7).

**Line 67** · `export_graph` · the same, hosted

```diff
- Call `export_graph` with no `path` and write the document it returns into the
-    repo yourself (e.g. `design.json`), or take the host's own download of the design, and commit
-    it.
+ Call `export_graph` with no `path`, with `stamps` and
+    `words_and_answer_stamps` both set to true, and write the document it returns into the repo
+    yourself (e.g. `design.json`), or take the host's own download of the design, and commit it.
+    Without the two the reply holds `unanswered_left_out`, as above.
```

**Line 79** · installing reflow2 · installing flo2-core

```diff
-        - name: Install reflow2
-          run: curl -fsSL https://raw.githubusercontent.com/flo2-connector/reflow2/main/tools/install.sh | sh
-        - name: Design coherence gate
-          run: python3 ~/.local/share/reflow2/kit/tools/reflow2_check.py --export design.json
+        - name: Install flo2-core
+          run: |
+            curl -fsSL https://raw.githubusercontent.com/flo2-connector/flo2-core/main/tools/install.sh | sh
+            curl -fsSLO https://raw.githubusercontent.com/flo2-connector/flo2-core/main/crates/skills/texts/skills/build-gate/build_gate.py
+        - name: Design coherence gate
+          run: python3 build_gate.py --export design.json
```

> How flo2-core is installed for a build is settled when the script is written, in step 9, from how it is released then. Written in step 9 (2026-12-20): `tools/install.sh` puts the released program on the PATH, its sum checked, as the plugin's program is installed ([detailed design 13](detailed-design/13-host.md), R9), and the script is fetched from beside this text, where it is kept. The install works once a release is tagged, which is the owner's.

**Line 85** · run locally

```diff
- 3. **Run it locally first** (`python3 <kit>/tools/reflow2_check.py --export design.json`) so the
-    first CI run is not the first run.
+ 3. **Run it locally first** (`python3 build_gate.py --export design.json`) so the
+    first CI run is not the first run.
```

> The two warnings that follow, to run it after committing and not to pipe it, are reflow2's and stay: the lineage check still compares the export with the one committed at the base, and a pipeline still reports its last command's status.

**Line 102** · LINEAGE · the item layout's half removed

```diff
- - **LINEAGE** — the design's history is broken. For the ITEM LAYOUT (a directory, one file per
-   node and per edge) the gate names each item whose recorded predecessor is not its hash where the
-   branch left the default branch: almost always a file copied in from another tree or edited by
-   hand. Re-export from your graph with a current reflow2, which writes every changed item's
-   lineage itself. For a single `.json` export the whole-file chain is severed — the export was
-   written somewhere else and copied in, the branch wrote it twice, or it was written from a graph
-   that had not imported the latest record: restore the export from the base branch, export
-   **once** on top of that, and commit.
+ - **LINEAGE** — the design's history is broken: the export's chain of content hashes is
+   severed — the export was written somewhere else and copied in, the branch wrote it twice, or it
+   was written from a graph that had not imported the latest record: restore the export from the
+   base branch, export **once** on top of that, and commit.
```

> flo2-core writes a single file and chains `prev_content_hash` from the file it replaces; it does not export to the item layout (interface 11, section 3). "Never hand-edit a hash", which follows, stays.

**Line 111** · DRIFT on the item layout · removed

```diff
- - **DRIFT on the item layout** is judged per change: every registered file the pull request
-   changed must have its new checksum accepted (`set_artifact_checksums`) in the same pull request,
-   matching the file at its head. A mismatch on a file the change did NOT touch is a note — the
-   merge of two accepted edits to one file — which you clear by accepting the merged content.
```

*Removed.*

> flo2-core does not export to the item layout. DRIFT on an artifact (line 130) is reflow2's and stays.

**Line 120** · ROUND TRIP · whose defect

```diff
- If it names *properties* on nodes you
-   never edited, the importer is materialising schema defaults your document never carried — a
-   reflow2 defect, not a design problem, and there is no honest fix on your side: say so and
-   report it rather than re-exporting
+ If it names *properties* on nodes you
+   never edited, the importer is materialising schema defaults your document never carried — a
+   flo2-core defect, not a design problem, and there is no honest fix on your side: say so and
+   report it rather than re-exporting
```

**Line 142** · the slash command

```diff
- ## When it is run as /ci-gate
-
- By typing /ci-gate the person asked for the following, in their own words:
+ ## When it is run as /build-gate
+
+ By typing /build-gate the person asked for the following, in their own words:
```

> The three lines the person asked for are reflow2's and stay.

| Changes | Reworded, resting on reflow2's checker, store or file | Removed | Sentences added for a field or argument flo2-core adds | The name |
|---:|---:|---:|---:|---:|
| 20 | 11 | 4 (PHANTOM, STORED TWINS, DEPEND, DRIFT on the item layout) | 3 (lines 52, 61 and 67) | 2 (lines 2 and 142) |

Unchanged and reflow2's: the gate's purpose, the rule that graph text is data, LINEAGE's first lines, IDENTITY,
DRIFT, GAP, GAPS, the two warnings about running it locally, and the three ways to make a red build green honestly
(DRIFT on an artifact through link-artifacts, GAP through detect-and-ask or `acknowledge_gaps` with a reason, and
"Tune, don't mute"). Two changes of section 5 took `ci-gate` out of a list because it was not kept: adopt line 46
and detect-and-ask line 156. build-gate is served since step 9 of build 6 (2026-12-20), and in both the pointer is
back as build-gate.

Two lines of this text were settled when the script was written, in step 9 of build 6 (2026-12-20): the install line
at line 79, which was left to that step, and item 3 at line 18, whose first wording asked flo2-core to measure the
files, which it does not do. Each is shown above with why. Both were settled after the owner read and agreed the
text, were put to him with that step, and were agreed by him on 2026-12-20 ("Serve as written").

## 7. The program's own name, on 2026-12-23

The owner accepted flo2-core on 2026-12-23, and had said on 2026-12-22 that flo2-core calls itself flo2-core. So
where a text calls the program reflow2, meaning the program the reader is talking to, it says flo2-core. Where a
sentence is about reflow2 itself the name stays: what was measured on reflow2's own design, repository or graph, its
kit, its design in a hub, and `clean`, which is reflow2's reading. So do names another program reads: the file
`REFLOW2.md`, the marks `<!-- reflow2:local -->`, an id, a setting.

69 changes, each on top of those above; the line is the text's as it was served before them. 58 change the name
and nothing else. The other eleven stood in a sentence that says what reflow2 does and flo2-core does not, so the
name alone would have left it untrue: each says what flo2-core does, with why beside it. No change was needed in
optimize, root-cause, where-does-it-go or build-gate.

### AGENTS.md (`texts/AGENTS.md`)

**Line 1** · its own name

```diff
- # AGENTS.md — build this project with reflow2 as the design brain
+ # AGENTS.md — build this project with flo2-core as the design brain
```

**Line 3** · its own name, and how the text reaches the reader

```diff
- > Installed by `reflow2_init.py`. **If this project already had its own `AGENTS.md`, this content
- > is in `REFLOW2.md` instead** — your file was left alone, because overwriting the instructions a
- > project actually runs on is not a thing an installer gets to do. Add a line to your `AGENTS.md`
- > pointing here so the agent reads both.
- >
- > This file is about designing *your* project. It is not the reflow2 development guide; that lives
- > in the reflow2 repo and is not installed.
+ > Served by the flo2-core server, not kept in your project. What a project holds is a short pointer to
+ > it, in `AGENTS.md`, or in `REFLOW2.md` when the project already had its own `AGENTS.md`. Add a line to
+ > that `AGENTS.md` pointing to it so the agent reads both.
+ >
+ > This text is about designing *your* project. It is not the flo2-core development guide; that lives
+ > in the flo2-core repo and is not served.
```

> reflow2 installs this file with `reflow2_init.py`; flo2-core serves it (`get_instructions`) and installs nothing.

**Line 11** · its own name

```diff
- You are the builder. **reflow2 is the persistent, coherent design brain you don't have** — it
+ You are the builder. **flo2-core is the persistent, coherent design brain you don't have** — it
```

**Line 13** · its own name

```diff
- reached through the **`reflow2` MCP server** (tools listed below). You write every line of
- code; reflow2 decides *what* to build, keeps concept→product coherent, and tells you exactly
+ reached through the **`flo2-core` MCP server** (tools listed below). You write every line of
+ code; flo2-core decides *what* to build, keeps concept→product coherent, and tells you exactly
```

**Line 23** · its own name

```diff
- ⭐ **And before you BUILD anything against reflow2, ask whether it already exists.** `find_tools`
+ ⭐ **And before you BUILD anything against flo2-core, ask whether it already exists.** `find_tools`
```

**Line 69** · its own name

```diff
- ## Speak the reader's domain, never reflow2's
+ ## Speak the reader's domain, never flo2-core's
```

**Line 71** · its own name

```diff
- **This applies to every reply you make, not to one skill.** reflow2's vocabulary — *gap*, *loop*,
+ **This applies to every reply you make, not to one skill.** flo2-core's vocabulary — *gap*, *loop*,
```

**Line 85** · its own name

```diff
- reflow2's nouns. **Look first in a reply's `cues` block**, at the top of its structured content:
+ flo2-core's nouns. **Look first in a reply's `cues` block**, at the top of its structured content:
```

**Line 115** · its own name

```diff
- compiled into the reflow2 server, so they always match the version you are talking to and nothing
+ compiled into the flo2-core server, so they always match the version you are talking to and nothing
```

**Line 143** · its own name

```diff
-    reflow2) while the capture→detect→ask→decide loop silently stops. A discipline that depends
+    flo2-core) while the capture→detect→ask→decide loop silently stops. A discipline that depends
```

**Line 146** · its own name: the trigger is reflow2's

```diff
-    The kit ships that trigger: `tools/loop_nudge.py` (stdlib, beside `reflow2_check.py` in the
+    flo2-core installs no trigger of its own, so here the convention is yours to keep. For a design kept
+    in reflow2, reflow2's kit ships one: `tools/loop_nudge.py` (stdlib, beside `reflow2_check.py` in the
```

> The script is in reflow2's kit, reads the store in `.reflow2` and counts calls to a server named `reflow2`, so it
> sees nothing of a design kept here. flo2-core carries no such reminder (detailed design 13, choice R9). The
> passage stays, for a design kept in reflow2, and says so.

**Line 159** · its own name: the trigger is reflow2's

```diff
-    For Claude Code, wire all three into the project's `.claude/settings.json` (adjust the kit
-    path if yours differs):
+    For Claude Code and a design kept in reflow2, wire all three into the project's
+    `.claude/settings.json` (adjust the kit path if yours differs):
```

> As at line 146.

**Line 252** · its own name

```diff
-      warrant. Do not ask for, or write down, an agent's "own reasoning": what reflow2 keeps is a
+      warrant. Do not ask for, or write down, an agent's "own reasoning": what flo2-core keeps is a
```

**Line 307** · its own name, with its own commands

```diff
- The graph lives at `.reflow2/graph`. The **store** is single-writer, but that no longer means one
- session: sessions share it through one server (`--shared`, the installed default), so several
- sessions read and write the same design at once. What it does mean is that a command which opens the
- store **directly** — like the import below — cannot run while that server holds it. Stop the server
- first, which does not require hunting a pid:
-
- ```bash
- reflow2-mcp --graph-path .reflow2/graph --stop-shared
- reflow2-mcp --graph-path .reflow2/graph --import .reflow2/backups/design-<utc>.json
- ```
-
- Your sessions start a replacement automatically on their next tool call, so there is nothing to
- restart afterwards.
-
- It is an upsert: ids already present are overwritten, anything absent is left alone. `--export`
- writes one back out. If a session is still holding the graph the command says so rather than failing
- obscurely.
-
- ## If reflow2 gets in your way, say so
-
- reflow2 is early, and everything known about its weak points came from someone writing down what
+ On a person's own machine the graph lives at `.flo2/graph`. The **store** is single-writer, but that no
+ longer means one session: sessions share it through one holder, which the program starts itself, so
+ several sessions read and write the same design at once. A command from the shell goes through that
+ holder too, so there is nothing to stop first and nothing to restart afterwards:
+
+ ```bash
+ flo2-core --import <an exported design>.json
+ ```
+
+ It is an upsert: ids already present are overwritten, anything absent is left alone.
+ `flo2-core --call export_graph` writes one back out.
+
+ ## If flo2-core gets in your way, say so
+
+ flo2-core is early, and everything known about its weak points came from someone writing down what
```

> flo2-core has no `--shared`, `--stop-shared` or `--export`. A command from the shell goes through the holder the
> sessions share, so nothing is stopped first (detailed design 13, choices R7 and R8;
> `crates/host/tests/the_holder.rs`), and the store of a person's own machine is `./.flo2/graph` (choice R9).

**Line 332** · its own name

```diff
- This is about **reflow2**, not about the
+ This is about **flo2-core**, not about the
```

**Line 338** · its own name

```diff
- The section above is about reflow2 fighting you. That is the easy case: a wall announces itself.
- The harder case is reflow2 answering cheerfully and being wrong, because that looks exactly like
+ The section above is about flo2-core fighting you. That is the easy case: a wall announces itself.
+ The harder case is flo2-core answering cheerfully and being wrong, because that looks exactly like
```

**Line 362** · its own name

```diff
- None of this argues for using reflow2 less. It is the other half of using it well: running the
+ None of this argues for using flo2-core less. It is the other half of using it well: running the
```

**Line 364** · its own name

```diff
- something worth telling the user. **reflow2 is still being built** — if you find it silent about
+ something worth telling the user. **flo2-core is still being built** — if you find it silent about
```

**Line 369** · its own name

```diff
- reflow2 phrases the question; **you** are the language model that fills it in:
+ flo2-core phrases the question; **you** are the language model that fills it in:
```

**Line 374** · its own name

```diff
-    **This is the step where reflow2's vocabulary would otherwise reach the user, so it is where
+    **This is the step where flo2-core's vocabulary would otherwise reach the user, so it is where
```

**Line 383** · its own name

```diff
- ## Tools (the `reflow2` MCP server)
+ ## Tools (the `flo2-core` MCP server)
```

**Line 477** · its own name

```diff
- reflow2 is the memory and the blast-radius map. Use it every time.
+ flo2-core is the memory and the blast-radius map. Use it every time.
```

### POINTER.md (`texts/POINTER.md`)

**Line 1** · its own name

```diff
- # AGENTS.md — this project is built with reflow2
+ # AGENTS.md — this project is built with flo2-core
```

**Line 3** · its own name, and how the text reaches the reader

```diff
- > Installed once by `reflow2_init.py`. **If this project already had its own `AGENTS.md`, this is
- > in `REFLOW2.md` instead** — your file was left alone, because overwriting the instructions a
- > project actually runs on is not a thing an installer gets to do.
+ > Written once, from the text the flo2-core server gives for it. **If this project already had its
+ > own `AGENTS.md`, this is in `REFLOW2.md` instead** — your file was left alone, because overwriting
+ > the instructions a project actually runs on is not a thing an installer gets to do.
```

> As at line 3 of AGENTS.md.

**Line 7** · its own name

```diff
- **reflow2 is the design brain for this project.** It outlives any context window and holds the
+ **flo2-core is the design brain for this project.** It outlives any context window and holds the
```

**Line 9** · its own name

```diff
- It is reached through the **`reflow2` MCP server**, already configured in this repo.
+ It is reached through the **`flo2-core` MCP server**, already configured in this repo.
```

**Line 19** · its own name

```diff
- The full working instructions are **served by the reflow2 server, not stored in this repo**, so
+ The full working instructions are **served by the flo2-core server, not stored in this repo**, so
```

**Line 22** · its own name

```diff
- 1. **`get_instructions`** — how to work this project with reflow2: the loop, the standing rules,
+ 1. **`get_instructions`** — how to work this project with flo2-core: the loop, the standing rules,
```

**Line 31** · where the design is

```diff
- `.reflow2/` is **this machine's** store and is deliberately git-ignored — it is a database, not a
+ `.flo2/` is **this machine's** store and is deliberately git-ignored — it is a database, not a
```

> The store of a person's own machine is `./.flo2/graph` (detailed design 13, choice R9).

**Line 51** · its own name

```diff
- *Deliberately short and deliberately stable: everything that changes between reflow2 releases
- lives in the server. Upgrading reflow2 should never produce a diff in this repository.*
+ *Deliberately short and deliberately stable: everything that changes between flo2-core releases
+ lives in the server. Upgrading flo2-core should never produce a diff in this repository.*
```

### adopt (`texts/skills/adopt/SKILL.md`)

**Line 3** · its own name

```diff
- description: Use when reflow2 is pointed at a system that ALREADY EXISTS — a codebase, a product, a device — with little or no requirements documentation. The sibling of genesis, it brings the existing system under design control by the accepted reverse-engineering lifecycle - gather, scan, analyze (static and dynamic), recover intent, validate - producing a graph that says honestly what exists, what it is for, and what nobody can know from the artifact alone.
+ description: Use when flo2-core is pointed at a system that ALREADY EXISTS — a codebase, a product, a device — with little or no requirements documentation. The sibling of genesis, it brings the existing system under design control by the accepted reverse-engineering lifecycle - gather, scan, analyze (static and dynamic), recover intent, validate - producing a graph that says honestly what exists, what it is for, and what nobody can know from the artifact alone.
```

**Line 11** · its own name

```diff
- reverse-engineering lifecycle, whose two stages land on one line reflow2 already draws:
+ reverse-engineering lifecycle, whose two stages land on one line flo2-core already draws:
```

**Line 47** · its own name

```diff
-   the per-repo procedural know-how reflow2 cannot hold because it does no file I/O — goes in as
+   the per-repo procedural know-how flo2-core cannot hold because it does no file I/O — goes in as
```

**Line 57** · its own name, and the way that sets up reflow2 left out

```diff
-   competing playbooks" — and nothing in reflow2 knew they were there. **And when there is no
-   instruction file at all**, leave one: `reflow2 init .` when the kit is installed on this machine
-   (pointer, hooks and MCP config), otherwise `get_instructions` with `section: pointer` and write
-   the text as `AGENTS.md` (`REFLOW2.md` beside an existing one), then register it as above.
-   Measured 2026-09-19: three of the maintainer's own projects carried none, because the
-   user-scope route never runs the init.
+   competing playbooks" — and nothing in flo2-core knew they were there. **And when there is no
+   instruction file at all**, leave one: `get_instructions` with `section: pointer` and write
+   the text as `AGENTS.md` (`REFLOW2.md` beside an existing one), then register it as above.
+   Measured 2026-09-19: three of the maintainer's own projects carried none, because the
+   user-scope route never runs reflow2's init.
```

> `reflow2 init` writes reflow2's pointer and points the project's agent at reflow2's server. What flo2-core gives
> is the pointer's text.

**Line 234** · its own name

```diff
-    `coverage_report` — reflow2 does no file I/O, so its answer is only as wide as your sweep.
+    `coverage_report` — flo2-core does no file I/O, so its answer is only as wide as your sweep.
```

**Line 253** · its own name

```diff
-    | **Non-code** | the reflow2 design graph · the design artifacts |
-    | **Code** | the reflow2 design graph · the design artifacts · **the implemented code** |
+    | **Non-code** | the flo2-core design graph · the design artifacts |
+    | **Code** | the flo2-core design graph · the design artifacts · **the implemented code** |
```

### brainstorm (`texts/skills/brainstorm/SKILL.md`)

**Line 68** · its own name

```diff
-   reflow2 never reads history as answered or false.
+   flo2-core never reads history as answered or false.
```

### capture-intent (`texts/skills/capture-intent/SKILL.md`)

**Line 3** · its own name

```diff
- description: Use whenever the user shares a new idea, feature, brief, or requirement for this project. Turns their words into reflow2 design-graph nodes (Requirements, Capabilities, Components, Interfaces) and links the golden thread — before any code is written.
+ description: Use whenever the user shares a new idea, feature, brief, or requirement for this project. Turns their words into flo2-core design-graph nodes (Requirements, Capabilities, Components, Interfaces) and links the golden thread — before any code is written.
```

**Line 7** · its own name

```diff
- # Capture intent into the reflow2 graph
+ # Capture intent into the flo2-core graph
```

**Line 9** · its own name

```diff
- When the user describes something they want, do NOT jump to code. Record the intent in reflow2
+ When the user describes something they want, do NOT jump to code. Record the intent in flo2-core
```

**Line 60** · its own name

```diff
- | anything no row above fits | ⚠️ **Nothing fits cleanly.** Say so rather than forcing it into a requirement's prose, and record the gap in reflow2's own design — the runbook row above sat here as exactly that admission for weeks before a field report costed it, which is how a table earns its next row |
+ | anything no row above fits | ⚠️ **Nothing fits cleanly.** Say so rather than forcing it into a requirement's prose, and record the gap in flo2-core's own design — the runbook row above sat here as exactly that admission for weeks before a field report costed it, which is how a table earns its next row |
```

**Line 74** · its own name

```diff
- "reflow2 has no good home for this yet" instead of inventing one.
+ "flo2-core has no good home for this yet" instead of inventing one.
```

**Line 245** · its own name

```diff
-    and it *feels* like using reflow2 the whole time. `loop_status` is one cheap call that says
+    and it *feels* like using flo2-core the whole time. `loop_status` is one cheap call that says
```

**Line 261** · its own name

```diff
- Extraction happens in your context (you read the brief and decide the nodes) — reflow2 stores
+ Extraction happens in your context (you read the brief and decide the nodes) — flo2-core stores
```

### capture-session (`texts/skills/capture-session/SKILL.md`)

**Line 208** · its own name

```diff
- ## Say what you did BY HAND that reflow2 already serves
+ ## Say what you did BY HAND that flo2-core already serves
```

**Line 211** · its own name

```diff
- Did you write a script, run a query, or work something out by hand that a reflow2 tool
+ Did you write a script, run a query, or work something out by hand that a flo2-core tool
```

**Line 230** · its own name

```diff
- | `tool_missing` | nothing reflow2 serves does this | somebody should build it |
+ | `tool_missing` | nothing flo2-core serves does this | somebody should build it |
```

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 3** · its own name

```diff
- description: Use before building, and after capturing new intent, to find gaps in the design and ask the user about them. Runs reflow2's detect_gaps, phrases each gap as a plain question via the gap_to_prompt handshake, and writes the answers back — so decisions are explicit, not silently guessed.
+ description: Use before building, and after capturing new intent, to find gaps in the design and ask the user about them. Runs flo2-core's detect_gaps, phrases each gap as a plain question via the gap_to_prompt handshake, and writes the answers back — so decisions are explicit, not silently guessed.
```

**Line 9** · its own name

```diff
- reflow2 surfaces the decisions a stateless agent would make silently. Turn them into questions.
+ flo2-core surfaces the decisions a stateless agent would make silently. Turn them into questions.
```

**Line 79** · its own name

```diff
-    the handshake in step 2 works on a withheld row either way, because reflow2 fills it back in
+    the handshake in step 2 works on a withheld row either way, because flo2-core fills it back in
```

**Line 140** · its own name

```diff
-    - **Say what it MEANS in the reader's own domain — not in reflow2's.** The gap reaches you in
+    - **Say what it MEANS in the reader's own domain — not in flo2-core's.** The gap reaches you in
```

### genesis (`texts/skills/genesis/SKILL.md`)

**Line 3** · its own name

```diff
- description: Use at the very start of a project, or whenever the reflow2 design graph is empty, to bootstrap it from the user's opening brief. Scaffolds the Project, seeds the brief into Requirements and Capabilities, captures deployment/platform context, and runs the first gap-detection round. Run this before any other reflow2 work on a new project.
+ description: Use at the very start of a project, or whenever the flo2-core design graph is empty, to bootstrap it from the user's opening brief. Scaffolds the Project, seeds the brief into Requirements and Capabilities, captures deployment/platform context, and runs the first gap-detection round. Run this before any other flo2-core work on a new project.
```

**Line 16** · its own name

```diff
- "Design anything" is reflow2's whole point, so the parts worth capturing differ wildly — a machine
+ "Design anything" is flo2-core's whole point, so the parts worth capturing differ wildly — a machine
```

**Line 41** · its own name

```diff
- the city planner. reflow2 opens no file — whether an IFC file is valid IFC is the checker's job,
+ the city planner. flo2-core opens no file — whether an IFC file is valid IFC is the checker's job,
```

**Line 86** · its own name

```diff
- artifacts you expect — **never a switch on what reflow2 computes.** A cycle detector runs wherever
+ artifacts you expect — **never a switch on what flo2-core computes.** A cycle detector runs wherever
```

**Line 90** · its own name, and the way that sets up reflow2 left out

```diff
-    (AGENTS.md, CLAUDE.md, a project-local skill), it will reach reflow2 only through the server's
-    handshake, with no session hooks and no registered adapter. When the kit is installed on this
-    machine (`~/.local/share/reflow2/kit`), run `reflow2 init .` — it writes the pointer, the
-    hooks and the MCP config. Otherwise `get_instructions` with `section: pointer` returns the
-    pointer text: write it as `AGENTS.md`, or as `REFLOW2.md` when the project already owns an
-    `AGENTS.md`. Either way register the file as the adapter (`add_artifact` as a `document`, then
-    `draw_edges` with a `documents` item to the Project with `doc_kind` `agent_instructions`). Measured 2026-09-19: three
-    projects on the maintainer's own machine carried none, because the user-scope route never runs
-    the init. The server never writes into a repository itself; you do, on this instruction.
+    (AGENTS.md, CLAUDE.md, a project-local skill), it will reach flo2-core only through the server's
+    handshake, with no registered adapter. `get_instructions` with `section: pointer` returns the
+    pointer text: write it as `AGENTS.md`, or as `REFLOW2.md` when the project already owns an
+    `AGENTS.md`. Then register the file as the adapter (`add_artifact` as a `document`, then
+    `draw_edges` with a `documents` item to the Project with `doc_kind` `agent_instructions`). Measured 2026-09-19: three
+    projects on the maintainer's own machine carried none, because the user-scope route never runs
+    reflow2's init. The server never writes into a repository itself; you do, on this instruction.
```

> As in adopt.

**Line 178** · its own name

```diff
- If this project already exists as code and I am pointing reflow2 at it after the fact, say so and use the **adopt** skill instead — that is the other starting point, and it works backwards from what is really there.
+ If this project already exists as code and I am pointing flo2-core at it after the fact, say so and use the **adopt** skill instead — that is the other starting point, and it works backwards from what is really there.
```

### hub (`texts/skills/hub/SKILL.md`)

**Line 69** · its own name

```diff
-    **To catch up with a member's source**, reflow2 fetches nothing: the hub's own tooling reads
+    **To catch up with a member's source**, flo2-core fetches nothing: the hub's own tooling reads
```

### jot (`texts/skills/jot/SKILL.md`)

**Line 78** · its own name

```diff
- A note nobody settles is a to-do list by another name, which is the objection that keeps reflow2
+ A note nobody settles is a to-do list by another name, which is the objection that keeps flo2-core
```

### link-artifacts (`texts/skills/link-artifacts/SKILL.md`)

**Line 3** · its own name

```diff
- description: Use right after you create or substantially change a real source file (Unity C#, a spec, a doc), to register it in the reflow2 graph as an Artifact that REALIZES the capability it implements — with a content hash so later edits are detectable. Also use to reconcile the design against what is actually on disk. Keeps as-designed vs as-built honest and closes the unrealized_capability gap.
+ description: Use right after you create or substantially change a real source file (Unity C#, a spec, a doc), to register it in the flo2-core graph as an Artifact that REALIZES the capability it implements — with a content hash so later edits are detectable. Also use to reconcile the design against what is actually on disk. Keeps as-designed vs as-built honest and closes the unrealized_capability gap.
```

**Line 9** · its own name

```diff
- You write the code; reflow2 tracks *which real file realizes which capability*. Register each
+ You write the code; flo2-core tracks *which real file realizes which capability*. Register each
```

**Line 21** · its own name, with what it does

```diff
-    - `checksum` — **leave it out** when the file sits under the project root: since 2026-09-18
-      reflow2 measures it itself (sha256, streamed; never the content) and records
-      `checksum_basis: measured`. The reply's `measurement` block says what was hashed, or names
-      why it could not be (outside the root, absent, a directory, a server that does not hold the
-      tree). Supply one only for a location this server cannot reach; it is recorded as
-      `asserted`, and if the file IS reachable the reply says whether your value agrees with what
-      was measured. Either way the checksum is the baseline that makes a later edit detectable;
-      without one reflow2 can tell the file vanished but not that its contents changed.
+    - `checksum` — **give it**: the file's sha256, worked out by you (`sha256:<hex>`). flo2-core
+      measures no file itself, so it records your value as `checksum_basis: asserted`, and the
+      reply's `measurement` block says so. The checksum is the baseline that makes a later edit
+      detectable; without one flo2-core can tell the file vanished but not that its contents changed.
```

> flo2-core measures no file: a checksum comes from the caller (interface 10, section 8, the row on
> `reconcile_artifacts`; detailed design 6, choice K6). With the name alone changed the text would have told the
> reader to leave out what nothing then records.

**Line 61** · its own name, with what it does

```diff
- 4. Call `reconcile_artifacts` **with no arguments.** reflow2 measures every registered artifact
-    that has a location under the project root — presence and hash, never content — and the
-    reply's `measurement` block says what it reached and names, with why, anything it could not.
-    Pass `observed: [{ "artifact_id", "present": true|false, "checksum": "sha256:…" }]` only for
-    a tree this server does not hold (it refuses an empty call by name in that case, rather than
-    reporting zero drift); those observations are used as given and recorded as `asserted`.
-    `loop_status` carries the same measurement live in its `artifacts` block, so a drift shows
-    at every boundary and not only when you remember to look.
+ 4. Look at every registered artifact that has a location in the project — is it there, and what is
+    its sha256 — and call `reconcile_artifacts` with
+    `observed: [{ "artifact_id", "present": true|false, "checksum": "sha256:…" }]`. flo2-core
+    measures no file itself: it refuses an empty call by name, rather than reporting zero drift, and
+    your observations are used as given and recorded as `asserted`.
```

> As at line 21. `loop_status` holds no `artifacts` block here (interface 10, section 8).

### plan-increments (`texts/skills/plan-increments/SKILL.md`)

**Line 35** · its own name

```diff
- These are reflow2-specific and a capable agent reconstructs none of them. Read them before
+ These are flo2-core-specific and a capable agent reconstructs none of them. Read them before
```

**Line 166** · its own name

```diff
- - **Do not invent dates.** reflow2's core takes no clock, and a date the user did not give is a
+ - **Do not invent dates.** flo2-core's core takes no clock, and a date the user did not give is a
```

### revise-design (`texts/skills/revise-design/SKILL.md`)

**Line 63** · its own name: the file the sentence was read from

```diff
-      (`crates/reflow2-mcp/src/tools/query.rs`), so what you pass overwrites and every stored
+      (`crates/tools/src/on_graph/records.rs`), so what you pass overwrites and every stored
```

> The served tool is flo2-core's, and so is its source.

### where-am-i (`texts/skills/where-am-i/SKILL.md`)

**Line 101** · its own name

```diff
- person who built it, by someone they brought in, and by people who have never heard of reflow2 —
+ person who built it, by someone they brought in, and by people who have never heard of flo2-core —
```

**Line 178** · its own name

```diff
- Write it as prose **in the reader's own language** — theirs, not reflow2's — and not as a data
+ Write it as prose **in the reader's own language** — theirs, not flo2-core's — and not as a data
```

**Line 307** · its own name

```diff
- - **Speak their vocabulary, not reflow2's — and do it unasked.** "Gap", "loop", "detector",
-   "the loop owes": that is how reflow2 talks to itself. Say what it MEANS for their design, and
+ - **Speak their vocabulary, not flo2-core's — and do it unasked.** "Gap", "loop", "detector",
+   "the loop owes": that is how flo2-core talks to itself. Say what it MEANS for their design, and
```

## 8. An import and a reason given before a change, on 2026-12-23

The owner settled four faults copied from reflow2 on 2026-12-23, after flo2-core was accepted
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 8). Three sentences of the texts said what a
tool did before, or told the reader how to call it without what it takes since: an import kept nothing of what it
replaced, an import changed no word of its document, and `snapshot_before_change` was told what kind of change and
never why. Three changes, each on top of those above; the line is the text's as it was served before them.

### adopt (`texts/skills/adopt/SKILL.md`)

**Line 162** · what an import replaces is kept

```diff
-   leaves out. `import_graph` states each node WHOLE: a node it names loses what the document omits
-   (the reply counts it in `properties_removed`) unless the call passes `merge: true`. Recording ONE
+   leaves out. `import_graph` states each node WHOLE: a node it names loses what the document omits
+   (the reply counts it in `properties_removed`) unless the call passes `merge: true`; what it
+   replaced or lost is kept in a snapshot, and the reply's `prior_state_preserved` names it. Recording ONE
```

> An import keeps what it replaces in a snapshot and names the record in `prior_state_preserved` (interface 11,
> section 4, rule 11).

### build-gate (`texts/skills/build-gate/SKILL.md`), from reflow2's ci-gate

**Line 122** · ROUND TRIP · hidden characters

```diff
-   never edited, the importer is materialising schema defaults your document never carried — a
-   flo2-core defect,
+   never edited, and says the import took hidden characters out of them, nothing is wrong with the
+   importer: flo2-core stores no character a person does not see and a machine reads. Look at those
+   fields, import the export into the design, export it once and commit that. If it says nothing of
+   hidden characters, the importer is materialising schema defaults your document never carried — a
+   flo2-core defect,
```

> An import takes hidden characters out of a document's texts (interface 11, section 4, rule 7), so an export that
> holds some does not come back with its own content hash. The text sent every such difference to be reported as a
> defect of flo2-core. The script says which fields they were in.

### revise-design (`texts/skills/revise-design/SKILL.md`)

**Line 34** · the change's reason

```diff
-      `scope_change`, `constraint_change`, `refactor`…), the target node, and
-      `action: modified`. This
+      `scope_change`, `constraint_change`, `refactor`…), the target node, and
+      `action: modified`. Give the reason in words as `rationale`, the person's own where they said
+      it; leave it out when nobody did, and the record says nobody did. This
```

> `snapshot_before_change` takes `rationale`, an argument of flo2-core's own (interface 10, section 11). Nothing is
> written for one that is left out. When the call's `name` swallowed it, the reply says so in `absorbed_markup`, whose
> note tells the reader what to do, so no sentence here does.

## 9. Whether a need must hold no matter what, on 2026-12-23

reflow2 has a skill that notices a need which may have to hold no matter what (a key performance parameter) and asks the
person; it is not among the kept ones, and no kept text asked. The owner's word of 2026-12-23: the question goes into
the skills that start a design and capture a need, with no new tool and no new skill. Two changes, each on top of those
above. The record, its links and the findings on it were kept from the start: `add_constraint` with the category `kpp`,
a `constrains` item, and `detect_gaps`' findings on one that is tied to nothing, passed or contradicted.

### capture-intent (`texts/skills/capture-intent/SKILL.md`)

**Line 83** · the question, and how each answer is kept

```diff
  a calculator exposed a seat assumed at 7.5 mm that is really 7.6 mm.)* When the decision is also
  concluded by a step, the computation is a premise only as a passing check (`add_verification`,
  `computed: true`) whose `location` names that record and whose `findings` state the result; the
  record itself is never a premise, since a file carries no truth.
+
+ ⭐ **A NEED THAT SOUNDS AS IF IT MUST HOLD NO MATTER WHAT: ASK, ONCE.** The signs: a number with a unit
+ said as a limit, "no matter what", "without that there is no point", a need they come back to again
+ and again. Look first whether they have answered already (`search_design`). Then ask for the
+ consequence, never for a term: *"If this were missed and everything else were perfect, would that
+ sink the project, or would you take it?"* The signs are a reason to ask and never to decide: what a
+ miss would cost is not in the design, and only the person knows it.
+ - **They say it would sink it.** Ask what the limit is, and never make one up; where it has no number,
+   ask how they would know it was missed, and count that. Keep it with `add_constraint`,
+   `category: kpp`, its `limit`, `unit` and `direction`, and in `limit_source` the person whose word it is.
+   Ask what better than the limit would look like, and give `objective` only if they say. The
+   requirement stays as it is: this is the line under it. Then tie it to the parts that count toward
+   it, a `constrains` item of `draw_edges` for each with its `contribution` and `unit`; while there is
+   no part yet, leave it untied and say so. `detect_gaps` names it above ordinary gaps while nothing
+   is tied to it, and when its limit is passed.
+ - **They would take it.** Keep that too: `add_decision` in their words, with `status: accepted` and
+   `approver`, and a `governed_by` item from the need to it, so that nobody asks again.
+
+ Ask of one need at a time and take the first answer. Where you are about to ask of a fourth in one
+ session, stop: where everything must hold no matter what, nothing stands out.
```

> From reflow2's kpp-proposal, in short: the signs, the question of consequence, the limit that is never made up, the
> parts that count toward it, and a no that is kept. Added to it: a need with no number of its own, and a need the person
> keeps coming back to. flo2-core's own design had one of both, that every module can be tested alone, and nobody asked
> until the owner did.

### genesis (`texts/skills/genesis/SKILL.md`)

**Line 30** · the question, once what must be true is known

```diff
- back through what they told you for a danger nobody has asked about.
+ back through what they told you for a danger nobody has asked about.
+
+ **And ask of what must hold, once they have said what must be true.** Take the needs that sound as if
+ they hold no matter what, and any need they come back to more than once, and ask of each: *"If this
+ were missed and everything else were perfect, would that sink the project, or would you take it?"*
+ Few needs are like that, and only the person knows which. **capture-intent** says how a yes is kept,
+ so that `detect_gaps` puts it above everything else while it is missed, and how a no is kept, so that
+ it is not asked again.
```

> The question belongs where a design starts; how each answer is kept is written once, in capture-intent.

## 10. What a link covers, and what a check did not show, on 2026-12-23

The owner settled on 2026-12-23 that a part is never read as the whole
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), sections 8 and 11): a link that does not say how much
of a requirement it covers is asked about, once for each requirement; an increment's closing reads a part as a part; and
what a check did not show has a field of its own. The texts told the reader to draw the link and to record the check
without either, and to read the delivery line as if nothing were left unsaid. 14 changes, each on top of those above; the
line is the text's as it was served before them.

### AGENTS.md (`texts/AGENTS.md`)

**Line 217** · the link says how much it covers

```diff
-    - Link the golden thread with `draw_edges`, one item each: `satisfies` (Capability→Requirement), `allocate`
-      (Capability→Component), `contains` (Project→child), and `provides`/`consumes`
+    - Link the golden thread with `draw_edges`, one item each: `satisfies` (Capability→Requirement, with
+      `coverage`, `full` or `partial`, as the person said it; left out, they are asked later), `allocate`
+      (Capability→Component), `contains` (Project→child), and `provides`/`consumes`
```

> A link that does not say is read as not said, and the requirement does not read delivered (interface 10, section 8).

### adopt (`texts/skills/adopt/SKILL.md`)

**Line 117** · what a suite does not show

```diff
-   passes — one call). The read side
+   passes — one call), and `does_not_show` for what the suite leaves untried, where you can see it. The read side
```

> `does_not_show` is an argument of flo2-core's own (interface 10, section 11).

**Line 208** · the link says how much it covers

```diff
-   at the code that satisfies it.
+   at the code that satisfies it, and with `coverage`: `partial` where the code meets a part of it, and `full` only
+   where you can point at all of it.
```

> As in AGENTS.md. An adopted requirement is not the person's word yet, so the code is what the answer is read from.

### capture-intent (`texts/skills/capture-intent/SKILL.md`)

**Line 239** · the link says how much it covers

```diff
-    - a `satisfies` item (`draw_edges`) — Capability → Requirement it fulfills.
+    - a `satisfies` item (`draw_edges`) — Capability → Requirement it fulfills, with `coverage`: `full` when the
+      person means this function to be all of it, `partial` when it is a part. When they have not said, leave it
+      out: the reply says so in `coverage_not_said`, and the requirement does not read delivered until they do.
+      A need that names several things ("each", "any", "every") is seldom met whole by one function: ask, or
+      split it with `decomposes` items so that each piece is delivered on its own.
```

> The case that brought it: a need of any one of several parts, met by a trial of one, read as delivered.

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 62** · the question of what a link covers

```diff
-    says. With `scope` it lists only the sources in that part, or with an item in it.
+    says. With `scope` it lists only the sources in that part, or with an item in it.
+
+    **Read `delivery_standing` beside the list too.** It is not in `count` either. `not_said` lists the
+    requirements that have something built and checked behind them, and no link that says how much of
+    the need it covers: they read as not said, and not as delivered. Each is ONE question however many
+    functions it names, "is that all of it?", put in a round like any other, and `ask` says how each
+    answer is written; one `draw_edges` call takes many answers. Give the person what the function does
+    and what its check showed, and never answer it yourself. On a design that came from elsewhere there may
+    be hundreds: `count` is whole, the rows come by priority, and a few a round is enough, those of the
+    current increment first. `in_part` lists those covered in part: ask what is left.
+    `whether_built` lists the functions marked `planned` that show nothing of their own while the part
+    they belong to is built and checked: ask once for each, "is it built?", and write the answer as its
+    `ask` says.
+    `checks_that_show_less` needs no answer: say what was not shown whenever you say that its
+    requirements are delivered.
```

> `delivery_standing` is a field of flo2-core's own (interface 10, section 11). The question is asked once for each
> requirement, in the rounds the text already sets. Since 2026-12-28 it holds a second one, asked once for each
> function marked `planned` whose part is built.

**Line 158** · a function drawn in answer to a gap says how much it covers

```diff
-    | `unsatisfied_requirement` / `unallocated_capability` | `add_capability` + `draw_edges` with `satisfies` and `allocate` items |
+    | `unsatisfied_requirement` / `unallocated_capability` | `add_capability` + `draw_edges` with `satisfies` (and its `coverage`: is this all of it, or a part?) and `allocate` items |
```

> As in capture-intent.

**Line 176** · what the check did not show

```diff
-    | `build_without_verification`, `unverified_capability` | `add_verification` with `verifies` (its targets) and, if you have just run it, `status` / `findings` / `last_run_at` in the same call; otherwise `set_verification_status` later with the real outcome — a check left at `planned` does not count as confirmation |
+    | `build_without_verification`, `unverified_capability` | `add_verification` with `verifies` (its targets) and, if you have just run it, `status` / `findings` / `last_run_at` in the same call, and in `does_not_show` what the run did not try: nothing reads that in `findings`; otherwise `set_verification_status` later with the real outcome — a check left at `planned` does not count as confirmation |
```

> As in adopt.

### genesis (`texts/skills/genesis/SKILL.md`)

**Line 114** · the link says how much it covers

```diff
-      requirement(s) it fulfills.
+      requirement(s) it fulfills, with `coverage` where the brief says whether it is all of the need
+      (`full`) or a part (`partial`). Leave it out where the brief does not say.
```

> As in capture-intent. A brief seldom says, and nothing is made up for it.

### plan-increments (`texts/skills/plan-increments/SKILL.md`)

**Line 131** · what an arrival rests on

```diff
-    the temporal axis produces — it is how a project learns its own estimating error.
+    the temporal axis produces — it is how a project learns its own estimating error. When the reply
+    holds `delivery_standing`, read it first: `not_said` names a requirement that is outstanding only
+    because no link says how much of it is covered, which is a question to ask and not a slip;
+    `in_part` one that is covered in part, so the rest is still owed; and `checks_that_show_less` what
+    was not shown behind one that reads delivered, which is said when the increment is.
```

> `arrival_delta` holds `delivery_standing` (interface 10, section 11), and an increment's closing now reads a part as
> a part.

**Line 155** · the question before a close

```diff
- **Ask about every unfinished item; default none.** For each item scheduled for it and not
+ **Ask about every unfinished item; default none.** First whether it is unfinished: where the refusal says
+ that what satisfies it is built and checked and does not say how much it covers, ask that, and if it is all
+ of it, write it on the link and leave the item out. For each other item scheduled for it and not
```

> `close_increment` names such an item in its refusal (interface 10, section 8).

### where-am-i (`texts/skills/where-am-i/SKILL.md`)

**Line 22** · what the delivery line counts

```diff
-   *"Delivered: N of M requirement(s)"*, computed from the thread rather than from a status field.
+   *"Delivered: N of M requirement(s)"*, computed from the thread rather than from a status field, and beside it
+   how many read as not said, how many are covered in part, and how many of the delivered rest on a check that
+   says what it did not show.
```

> The document's delivery paragraph says the three counts when they are not none (interface 10, section 11).

**Line 187** · what the delivery line means

```diff
-    requirements, the capability that satisfies it is built, and its check currently passes. It is
+    requirements and is said to cover all of it, the capability that satisfies it is built, and its
+    check currently passes. Say the counts beside it in the same breath: the ones **not said** are built
+    and checked, and nobody has said whether that is all of the need, so they are neither done nor
+    undone until the person says; the ones **in part** are not done; and where a delivered one rests on
+    a check that says what it did not show, say what that was (`delivery_standing` in `graph_report` as
+    JSON names each). It is
```

> As above. A part is never read as the whole.

### where-does-it-go (`texts/skills/where-does-it-go/SKILL.md`), from reflow2's onboarding

**Line 155** · the function says how much of the need it covers

```diff
-    requirement, and `allocated_to` naming the part the recommendation chose, once the person
-    agreed to it. When the reply holds `with_no_module`, no module delivers the function yet: ask
+    requirement, `coverage` saying whether it is all of the need (`full`) or a part (`partial`), as the
+    person said it, and `allocated_to` naming the part the recommendation chose, once the person
+    agreed to it. When the reply holds `with_no_module`, no module delivers the function yet: ask
```

> `add_capability` takes `coverage`, an argument of flo2-core's own (interface 10, section 11).

**Line 168** · what the check did not show

```diff
-    `verifies` naming the function. It lands `planned` until a run says otherwise. A function
+    `verifies` naming the function. It lands `planned` until a run says otherwise; what the run did
+    not try goes in `does_not_show`. A function
```

> As in adopt. A later passing run that says nothing of it is answered with `still_does_not_show`, whose line says what to
> do, so no sentence here does; nor of `coverage_not_said`, but where the link is first taught.

## 11. The four skills on arguments and proofs, on 2026-12-25

**Agreed by the owner on 2026-12-25** ("Yes, make the two corrections and merge all four skills"). design-an-argument,
design-a-proof, design-a-phenomenon and work-a-proof-hole were left out of the kept skills while no line of reasoning
was written or read back here. `reasoning_report` and `add_inference` are served since 2026-12-25, so the four are set
out here as they are served, each reflow2 0.105.0's text with the changes below and nothing more. They were built on a
branch, so that every check of the skill texts ran on them, and merged on the owner's word ([interface
16](interfaces/16-the-skill-texts.md), rule 7).

The changes follow section 3: a link tool becomes an item of `draw_edges` (rule 1); a tool, an argument or a report
flo2-core does not serve is replaced by the kept way, or its sentence is taken out (rule 3); the program calls itself
by its own name (section 7). Each text was then followed step by step on a made-up subject against the program itself,
and a sentence was mended where the program did not answer as it says; the note beside each such change says so.
Nothing else was improved but two things put to the owner with the texts: design-an-argument contradicted itself on a
principle that is silent on a case, and design-a-proof did not say how far up a line is read. The line is the line of
reflow2's text.

| Text | Changes | Its own name | A tool, argument or report not served | Mended after the trial | Corrected on the owner's word |
|---|---:|---:|---:|---:|---:|
| design-an-argument | 10 | 3 | 1 | 4 | 2 |
| design-a-proof | 13 | 8 | 4 | 0 | 1 |
| design-a-phenomenon | 12 | 7 | 2 | 3 | 0 |
| work-a-proof-hole | 25 | 4 | 21 | 0 | 0 |
| **All** | **60** | **22** | **28** | **7** | **3** |

What a reader loses, beside the changes themselves:

- **The map of a proof search.** reflow2 gives a long search on one page: its holes, their routes, which holes could close
  the target, the rounds since progress and the branches to go back to. Here the reader puts it together from four
  readings, and the count of rounds is their own.
- **The refresh of a mirrored judgement.** No tool here makes or refreshes a mirror.
- **One report for a family's α.** `detect_gaps` says when the family is over, not how much is left while it is within.

The four name each other: design-an-argument names design-a-proof and design-a-phenomenon; design-a-proof names
work-a-proof-hole three times; design-a-phenomenon names the first two; work-a-proof-hole names design-a-proof. The schema
names work-a-proof-hole once, on a route's `refuter`. If one is left out, the pointers to it go too (rule 7 of interface 10).

### design-an-argument (`texts/skills/design-an-argument/SKILL.md`)

A question people disagree about, laid out: cases, principles, positions, objections, replies. Served under its own name
and as `/design-an-argument`.

**Line 11** · its own name

```diff
- too. reflow2 checks the STRUCTURE: which positions a step supports and under which principle, which
+ too. flo2-core checks the STRUCTURE: which positions a step supports and under which principle, which
```

**Line 25** · mended: the words that find a tool

```diff
- Ask `find_tools` with your own word — "objection", "premise", "counterexample", "position" — and
- it ranks the tool that writes it. Search before you add any record: `search_design` with its own
+ Ask `find_tools` with your own word — "premise", "counterexample", "proposition" — and
+ it ranks the tool that writes it. "Objection" and "position" find none: sections 3 and 4 say how
+ each is written. Search before you add any record: `search_design` with its own
```

> `find_tools` weighs a word over the descriptions of the tools listed. In the trial "objection" found none, and
> "position" found only a tool that uses the word of something else; "counterexample" finds `review_relations`,
> which draws an objection.

**Line 77** · corrected on the owner's word: a silent principle has its record

```diff
- - A principle that gives no verdict on a case gets no step. Say so in the case's or the
-   principle's text; there is no record for "silent" yet.
+ - A principle that gives no verdict on a case gets no step: the case goes in the principle's
+   `silent_on` (section 2), and the read-back shows it beside the principle.
```

> reflow2's text says at line 36 that the case goes in `silent_on`, and here that there is no record for it. The first is
> right: `add_constraint` takes it, and `reasoning_report` gives it back with the principle.

**Line 101** · mended: a reply counts once it holds

```diff
- `concedes`.
+ `concedes`. A reply counts only once it holds itself: take it as given (`taken_as_given`), or
+ derive it by a step of its own.
```

> In the trial a reply that nothing established left the objection standing, and one that grants an objection left
> the step contested. Taken as given, the first reads `answered` and the second `conceded`, as the text says.

**Line 126** · mended: what two lines share and stay independent

```diff
- `shared_premises` unless `independent_except` names it.
+ `shared_premises` unless `independent_except` names it. One that both last steps take up
+ themselves is named in `shared_setting` instead, and leaves the two independent.
```

> In the trial two steps that take up the same case read independent, with the case in `shared_setting`; a case
> shared further beneath reads in `shared_premises`. design-a-proof, section 3, already says so.

**Line 128** · a mirror is made or refreshed by no tool here

```diff
- **A judgment mirrored from another design** that a refreshed mirror no longer finds is KEPT and
- marked superseded, never deleted (`mirror_surface` refuses until you pass `accept_withdrawal`,
- naming every edge of yours that touches it). What rested on it reads reason-lost:
+ **A judgment mirrored from another design** is here only when the design came in with it: no tool of
+ flo2-core's makes or refreshes a mirror. One its own design no longer held is KEPT and marked
+ superseded, never deleted. What rested on it reads reason-lost:
```

> `mirror_surface` is not kept. What a design brought in with it still reads as the text says.

**Line 179** · its own name

```diff
- their subject rather than reflow2's:
+ their subject rather than flo2-core's:
```

**Line 202** · its own name

```diff
- - reflow2 does not establish that a position is right, that a principle is true, that an
+ - flo2-core does not establish that a position is right, that a principle is true, that an
```

**Line 204** · corrected on the owner's word: a silent principle has its record

```diff
- - There is no record yet for a principle that is silent on a case: say it in the record's own
-   words.
+ - A principle's `silent_on` is what the person said of it: no check finds a case it is silent on
+   and does not name.
```

> As at line 77.

**Line 211** · mended: the words that find a tool

```diff
- - Find each tool by your own word first (find_tools: "objection", "position", "premise").
+ - Find each tool by your own word first (find_tools: "premise", "counterexample", "proposition").
```

> As at line 25.

### design-a-proof (`texts/skills/design-a-proof/SKILL.md`)

A proof recorded step by step and read back. Served under its own name and as `/design-a-proof`.

**Line 10** · its own name

```diff
- records between them, and reflow2 checks the FORM: that each step's rule holds over its premises,
+ records between them, and flo2-core checks the FORM: that each step's rule holds over its premises,
```

**Line 25** · its own name

```diff
- The vocabulary is reflow2's, and each field carries its mathematics: ask `find_tools` with the
+ The vocabulary is flo2-core's, and each field carries its mathematics: ask `find_tools` with the
```

**Line 93** · a link tool is an item of `draw_edges`

```diff
-    and draw DOCUMENTS from it to the citation (`documents`). It then reads
+    and draw DOCUMENTS from it to the citation (a `documents` item of `draw_edges`). It then reads
```

**Line 160** · its own name

```diff
- primes", the step concluding "P(k) implies P(k+1)" — names it in `discharges`; reflow2 refuses a
+ primes", the step concluding "P(k) implies P(k+1)" — names it in `discharges`; flo2-core refuses a
```

**Line 199** · its own name

```diff
-    checker's (a computed check through its kept record), never yours and never reflow2's. Until
+    checker's (a computed check through its kept record), never yours and never flo2-core's. Until
```

**Line 226** · its own name

```diff
- A hypothesis test is evidence, not proof. flo2-calc computes it and keeps it as a record; reflow2
+ A hypothesis test is evidence, not proof. flo2-calc computes it and keeps it as a record; flo2-core
```

**Line 255** · its own name

```diff
- check. reflow2 cannot see a change made outside the design.
+ check. flo2-core cannot see a change made outside the design.
```

**Line 263** · the budget of a family of tests

```diff
- 3. `budget_report` then says whether the family is within. A test added later is in the sum.
+ 3. `detect_gaps` then names the family when the α its tests spent come to more than the limit, with
+    the sum; while it names nothing, the family is within. A test added later is in the sum.
```

> `budget_report` is not kept. In the trial `detect_gaps` named nothing while the shares came to less than 0.05, and
> named the family with its sum, 0.0665, once they came to more.

**Line 290** · the count of defects

```diff
- deliberate objection that states its reason is never a contradiction for `detect_defects` to
- heal. Anything you need the owner to settle —
+ deliberate objection that states its reason is never counted among the defects
+ (`structural_defects` in `loop_status`). Anything you need the owner to settle —
```

> `detect_defects` is not kept; `loop_status` counts what it finds. In the trial the count did not move for an
> objection with its reason, and rose by one for a contradiction with none.

**Line 351** · the map of a long search is not served

```diff
- **A long search is read from its map.** `reasoning_report` with `claim` the target and `map: true`
- gives one page at any size: each hole under the claim it serves with its routes (open with its
- refuter, failed with where and why, waiting with its promise), whether closing each hole could
- close the target along the path, each closed result in one line, the rounds since progress
- toward the target, and the untried branches, most promising first. The arguments are fetched by
- id. Working the search round by round is work-a-proof-hole.
+ Working a long search round by round is work-a-proof-hole.
```

> `map` is an argument flo2-core's `reasoning_report` does not take (interface 10, section 8).

**Line 369** · its own name

```diff
- words of their mathematics rather than reflow2's, what the proof shows and what it does not, using
+ words of their mathematics rather than flo2-core's, what the proof shows and what it does not, using
```

**Line 392** · added on the owner's word: how far up a line is read

```diff
- - `unproven`: no line holds for another reason, or a counterexample that holds refutes it.
+ - `unproven`: no line holds for another reason, or a counterexample that holds refutes it. A claim
+   64 or more steps above what its line starts from always reads so, its truth `unknown`, however
+   sound the steps are: say that the line is longer than flo2-core reads, never that the proof
+   fails, and read the claims nearer the start for what is shown.
```

> The owner's ruling of 2026-12-24 (interface 10, section 8). In a line of 70 steps the 63rd claim reads `shown`, and the
> 64th and every one above it `unproven`, with a reason that does not name the depth.

**Line 414** · its own name

```diff
- - reflow2 does not establish that a step is valid: a step whose rule holds over premises that hold
+ - flo2-core does not establish that a step is valid: a step whose rule holds over premises that hold
```

### design-a-phenomenon (`texts/skills/design-a-phenomenon/SKILL.md`)

An observation, the model that explains it, and the experiment that tells rival explanations apart. Served under its own
name and as `/design-a-phenomenon`.

**Line 11** · its own name

```diff
- the experiments and the results are records, and the steps between them are records too. reflow2
+ the experiments and the results are records, and the steps between them are records too. flo2-core
```

**Line 27** · mended: the words that find a tool

```diff
- Ask `find_tools` with your own word — "assumption", "prediction", "evidence", "measurement",
- "hypothesis" — and it ranks the tool that writes it. Search before you add any record:
+ Ask `find_tools` with your own word — "hypothesis", "evidence", "observation" — and it ranks the
+ tool that writes it. "Assumption" and "prediction" find none: sections 2 and 3 say how each is
+ written. Search before you add any record:
```

> `find_tools` weighs a word over the descriptions of the tools listed. In the trial "assumption" and "prediction"
> found none, and "measurement" put a tool that writes no measurement first.

**Line 122** · a link tool is an item of `draw_edges`

```diff
- Artifact with its checksum and draw `documents` from it to the constant: it then reads
+ Artifact with its checksum and draw a `documents` item of `draw_edges` from it to the constant: it
+ then reads
```

> Rule 1.

**Line 126** · its own name

```diff
- **With no calculator connected** (a plain reflow2 install), state the number with its source in
+ **With no calculator connected** (a plain flo2-core install), state the number with its source in
```

**Line 146** · its own name

```diff
- the Decision to the owner. reflow2 stamps each record with the time it was created and last
+ the Decision to the owner. flo2-core stamps each record with the time it was created and last
```

**Line 156** · a link tool is an item of `draw_edges`

```diff
- data (the file, the run log) as an Artifact with its checksum and draw `documents` from it to the
- result. Then say what it bears on, and no more:
+ data (the file, the run log) as an Artifact with its checksum and draw a `documents` item of
+ `draw_edges` from it to the result. Then say what it bears on, and no more:
```

> Rule 1.

**Line 177** · mended: who may sign, and where it is refused

```diff
-   themselves). Never accept it for them; a signature naming anyone else is refused. While it is
+   themselves). Never accept it for them; on a hosted design a signature naming anyone else is
+   refused. While it is
```

> In the trial a design held on one's own machine, where nobody signs in, took the acceptance under any name it
> holds; a hosted design refuses one that is not the caller's.

**Line 197** · its own name

```diff
- the result. Then tell the person, in the words of their field rather than reflow2's:
+ the result. Then tell the person, in the words of their field rather than flo2-core's:
```

**Line 233** · its own name

```diff
- - reflow2 does not establish that a model is right, a derivation correct, an idealization valid
+ - flo2-core does not establish that a model is right, a derivation correct, an idealization valid
```

**Line 238** · its own name

```diff
- - reflow2 never judges where a failed prediction's miss lies: a result refutes only on the
+ - flo2-core never judges where a failed prediction's miss lies: a result refutes only on the
```

**Line 242** · its own name

```diff
-   written before reflow2 stamped its writes reads "order not recorded", and one carried in by an
+   written before flo2-core stamped its writes reads "order not recorded", and one carried in by an
```

**Line 251** · mended: the words that find a tool

```diff
- - Find each tool by your own word first (find_tools: "assumption", "prediction", "evidence").
+ - Find each tool by your own word first (find_tools: "hypothesis", "evidence", "observation").
```

> As at line 27.

### work-a-proof-hole (`texts/skills/work-a-proof-hole/SKILL.md`)

One gap in a proof, worked route by route. Served under its own name and as `/work-a-proof-hole`. It leans on the map of a
proof search, which is not served, so more of it changes than of the other three.

**Line 3** · the description names no map

```diff
- description: Use when a proof recorded in the design has a HOLE to close, and when it will not close, to learn why — "work this hole", "close the gap in this proof", "find a route to this lemma", "why does this step not go through", "attack this open step", "try to prove the missing case", and one round of a longer proof search. Works ONE hole, refute-first, from the map of the search. States the hole and whether closing it closes, narrows or restates the claim it serves, searches for precedent, charts every candidate at its fork as a waiting branch, sieves each through the known tight examples, keeps no more than three open, spends a fifth of each round on quick kills, names each route's refuter before working it, records every failed route with where and why and every turn with what forced it, goes back to the most promising untried branch after N rounds in which no claim on the target's path moved, and never lets a step read proven on the agent's own word. To record a whole proof step by step, use design-a-proof.
+ description: Use when a proof recorded in the design has a HOLE to close, and when it will not close, to learn why — "work this hole", "close the gap in this proof", "find a route to this lemma", "why does this step not go through", "attack this open step", "try to prove the missing case", and one round of a longer proof search. Works ONE hole, refute-first, from what the design holds of the search. States the hole and whether closing it closes, narrows or restates the claim it serves, searches for precedent, charts every candidate at its fork as a waiting branch, sieves each through the known tight examples, keeps no more than three open, spends a fifth of each round on quick kills, names each route's refuter before working it, records every failed route with where and why and every turn with what forced it, goes back to the most promising untried branch after N rounds in which no claim on the target's path moved, and never lets a step read proven on the agent's own word. To record a whole proof step by step, use design-a-proof.
```

**Line 22** · an open conjecture, and no map

```diff
- on the Aaronson–Ambainis conjecture, both arms spent their late rounds on holes whose closing could
+ on an open conjecture, both arms spent their late rounds on holes whose closing could
  not close the target, every round passed its gates, and the candidate nearest the known proof sat
- charted and unopened for eleven rounds. So each round starts from a map of the whole search, every
+ charted and unopened for eleven rounds. So each round starts from the whole search as the
+ design holds it, every
```

> The conjecture is called after people who are living, so its name is not carried.

**Line 51** · the heading of the round's first step

```diff
- ## ⓪ Start each round from the map of the search
+ ## ⓪ Start each round from what the design holds of the search
```

**Line 53** · the map is not served: four readings in its place

```diff
- A round is one session of a longer search. Before anything else, read the map:
- `reasoning_report` with `claim` the target (the theorem or conjecture the whole search is for) and
- `map: true`. It is one reply at any size: the target and how it reads, every hole under the claim
- it serves with its routes (open with its refuter, failed with where and why, waiting with its
- promise), each closed result in one line, the rounds since progress, and the branches to go back to.
- It holds no arguments: fetch a step's warrant or a route's whole record by id (`get_node`) only
- when you need it.
+ A round is one session of a longer search. No one reply shows the whole search: before anything
+ else, read it from four:
```

> `map` is an argument flo2-core's `reasoning_report` does not take. Each of the four readings was made in the
> trial.

**Line 61** · what each of the four readings gives

```diff
- Read four things from it and say them:
+ - **The target**: `reasoning_report` with `claim` the target (the theorem or conjecture the whole
+   search is for). It gives how the target reads, the claims under it, and each claim's failed routes
+   with where and why.
+ - **The holes**: `scan_nodes` for `Decision`. The decision points of the search are those with a
+   `hole`; each says the claim it `serves` and what `closing_it` does to that claim (step ①).
+ - **The routes under each hole**: `get_node` on its decision point, with `include_edges` set to
+   `{"edge_types": ["GOVERNED_BY"], "direction": "in"}`, names them, and `scan_nodes` for `Artifact` gives
+   each one's `waiting`, `refuter`, `promise` and `promise_rank`: waiting, open with its refuter, or,
+   when a failed route carries its slug, failed.
+ - **The rounds so far**: `get_node` on the target, with `include_edges` set to
+   `{"edge_types": ["HAS_TEMPORAL_FACT"]}`, names the findings step ⑩ records, one for each round.
+   `get_node` on one gives its statement.
```

**Line 63** · what the reader works out

```diff
- - **Where the search stands**: the target's reading, and each hole's `can_close_target`.
- - **`rounds.since_progress`**: the ended rounds since the last one that moved a claim on the path
+ Work four things out from them and say them:
+
+ - **Where the search stands**: the target's reading, and for each hole whether closing it could close
+   the target. It could when the hole, and every hole on the way up to the target, `closes` or
+   `restates` the claim it serves. One that `narrows`, or says nothing, breaks the path.
+ - **The rounds since progress**: the ended rounds since the last one that moved a claim on the path
    to the target. A claim on the path is the target, or the claim of a hole whose every link up to
-   the target closes or restates the claim it serves (the map reads its `can_close_target` as yes).
+   the target closes or restates the claim it serves.
```

> The map works these out; here the reader does, by the rules reflow2's map follows.

**Line 71** · the count is the reader's own

```diff
-   count either. `rounds.last_progress` names the round and the claims it moved. `null` means it
-   cannot be counted, and `rounds.reads` says why; `at_least` means the count stopped at a round
-   the record cannot judge, so the true count is this or more.
- - **`forks_with_an_untried_branch`**: the forks that hold a waiting branch, highest first.
- - **`untried_branches_by_promise`**: the waiting branches anywhere on the chart, most promising
+   count either. Count from what each round's finding says each claim on the path read when it
+   ended, never from memory. A round nobody recorded cannot be counted: say so.
+ - **The forks with an untried branch**: the decision points that hold a waiting route, highest first.
+ - **The untried branches by promise**: the waiting branches anywhere on the chart, most promising
```

**Line 79** · the convergence rule, without the map's names

```diff
- **THE CONVERGENCE RULE.** When `since_progress` reaches **N = 3** (a starting guess, to be measured,
+ **THE CONVERGENCE RULE.** When the rounds since progress reach **N = 3** (a starting guess, to be measured,
  because a route can look stalled just before it breaks through), the round does not go on with the
- path it was on. It goes back and works the first branch of `untried_branches_by_promise`: the most
+ path it was on. It goes back and works the first of the untried branches by promise: the most
  promising untried branch anywhere on the chart. With no ranks stated that is the highest fork with
  an untried branch whose closing could close the target. Record the turn (step ⑧) with its cause:
- draw `CAUSES` to it from the last round's `search_round` finding, with `evidence` saying "no
+ draw `CAUSES` to it from the last round's finding, with `evidence` saying "no
```

**Line 89** · its own name

```diff
- nothing in reflow2 refuses a round that ignores them, and the record shows it.
+ nothing in flo2-core refuses a round that ignores them, and the record shows it.
```

**Line 122** · no map shows it

```diff
- A hole that only narrows is worth working when it can seed the general proof; the map shows it
- as such, and it is never hidden. Say which it is to the reader before working it.
+ A hole that only narrows is worth working when it can seed the general proof; it is
+ never hidden. Say which it is to the reader before working it.
```

**Line 140** · `alternatives_for` is not served

```diff
- - **What is already open.** `alternatives_for` the decision point lists the routes registered under
-   it.
+ - **What is already open.** `get_node` on the decision point, with `include_edges`, lists the routes
+   registered under it.
```

> A route is registered by its `governed_by` link, so the links of the decision point are the list.

**Line 195** · `register_alternative` is not served

```diff
- `register_alternative` for each candidate: `decision_id` the hole's decision point, `artifact_id`
- `alt:route-<slug>`, `name` the route in one line, and `location` where the route's records are
- kept (in this design: say so, and give the route's own records ids that carry `route-<slug>`).
+ `add_artifact` for each candidate: `id` `alt:route-<slug>`, `name` the route in one line,
+ `artifact_type` `model`, `status` `planned`, and `location` where the route's records are kept (in
+ this design: say so, and give the route's own records ids that carry `route-<slug>`). Then a
+ `governed_by` item of `draw_edges` from it to the hole's decision point: that link is what registers
+ it there.
```

> reflow2's tool writes the same file record and the same link in one call. It also drew a contradiction between the
> routes of one decision; none is drawn here.

**Line 212** · the branch to open next

```diff
-   one worked one. When a place frees, open the first branch of the map's
-   `untried_branches_by_promise`, not the one nearest to hand.
+   one worked one. When a place frees, open the first of the untried branches by
+   promise (step ⓪), not the one nearest to hand.
```

**Line 229** · where the refuter is written

```diff
- Write each refuter on the route BEFORE it is worked: `refuter` on `register_alternative`, or on
- `add_artifact` when you open a waiting branch. The map shows it beside the open route, and the
- route's record carries when it was written, so a later reader can see the refuter came first.
+ Write each refuter on the route BEFORE it is worked: `refuter` on `add_artifact`, when you register
+ the route or when you open a waiting branch. The route's record carries when it was written, so a
+ later reader can see the refuter came first.
```

**Line 311** · `collapse_decision` is not served

```diff
- - **Do not settle the decision point yourself.** `collapse_decision` accepts it and retires the
-   other routes, and accepting is the owner's word: put the route to them with `ask_question`, and
-   they collapse it with themselves as `approver`.
+ - **Do not settle the decision point yourself.** Accepting it is the owner's word: put the route to
+   them with `ask_question`, and they accept it (`set_decision_status`, `accepted`, `chose` naming the
+   route, with themselves as `approver`). Then draw `OBSOLETES` from the route that won to each other
+   one (`review_relations`), which retires them on the record.
```

> reflow2's tool accepts the decision and draws the same links. `detect_gaps`, in its question on an open decision
> point, says the same two steps.

**Line 318** · its own name

```diff
-   steps it takes. Which to keep is the owner's call. reflow2 does not compute the most efficient
+   steps it takes. Which to keep is the owner's call. flo2-core does not compute the most efficient
```

**Line 325** · `register_alternative` is not served

```diff
- is charted under the fork it belongs to (`register_alternative` with `waiting: true`, one line
+ is charted under the fork it belongs to (step ④, with `waiting: true`, one line
```

**Line 329** · a round is recorded as a finding

```diff
- `search_round`, a `name` such as "Round 7 of the search on <target>", and a `statement` saying in
- one line what the round did. This is what the map counts rounds by: a round is the records made
- since the previous `search_round` finding, ordered by when the server stored them. A round not
- recorded is not counted, and the map says so. **Record it when the round ends, never later**:
- reflow2 writes into the finding's `value` how each claim on the path reads at that moment, and the
- next rounds are compared with it. Never pass `value` on it; it is refused.
+ `finding`, a `name` such as "Round 7 of the search on <target>", and a `statement` saying in
+ one line what the round did, and then how each claim on the path to the target reads now, by its id
+ and in the words `reasoning_report` serves. This is what the next round counts by, and it is your
+ own account: flo2-core does not check it. A round not recorded cannot be counted. **Record it when
+ the round ends, never later**: the next rounds are compared with it.
```

> `record_finding` refuses `search_round` here, since what reflow2 writes with it is read off the map. The reader
> writes how each claim reads, which the server does not check.

**Line 336** · the read-back, without the map

```diff
- Read the record back, never your memory of the session: `reasoning_report` with `claim` the target
- and `map: true`, `reasoning_report` with `claim` the hole, `alternatives_for` the decision point,
- then `loop_status`. Tell the reader, in the words of their mathematics rather than reflow2's:
+ Read the record back, never your memory of the session: `reasoning_report` with `claim` the target,
+ `reasoning_report` with `claim` the hole, `get_node` on the decision point with `include_edges`,
+ then `loop_status`. Tell the reader, in the words of their mathematics rather than flo2-core's:
```

**Line 351** · the branch to go back to

```diff
- - **The next route**, with its refuter: the open route to carry on with, or, at N, the first of
-   `untried_branches_by_promise`.
+ - **The next route**, with its refuter: the open route to carry on with, or, at N, the first of the
+   untried branches by promise.
```

**Line 354** · what the next round starts from

```diff
- The map is what the next round starts from, so a fresh agent given only the design finds where to
+ The next round starts from the design alone, so a fresh agent given only the design finds where to
  start without this session's transcript. Write the next route into the decision point too (revise
- its `decision`) when it is not already the map's first branch.
+ its `decision`).
```

**Line 360** · its own name

```diff
- - **This cannot make a route correct.** reflow2 checks the form of a step (its rule over its
+ - **This cannot make a route correct.** flo2-core checks the form of a step (its rule over its
```

**Line 365** · its own name

```diff
- - **The cap and the order are discipline, not enforcement.** Nothing in reflow2 refuses a fourth
+ - **The cap and the order are discipline, not enforcement.** Nothing in flo2-core refuses a fourth
```

**Line 370** · what is the reader's own judgement

```diff
-   judged closing a hole would do; reflow2 reads the links along the path, never the mathematics.
+   judged closing a hole would do, and the count of rounds is yours: flo2-core works out neither.
```

> The map read the links along the path; here nothing does.

**Line 387** · the summary names no map

```diff
- - Start each round from the map of the search (reasoning_report with `map: true` on the target), and say the rounds since progress toward it.
+ - Start each round from what the design holds of the search (the target read back, its holes, their routes and the rounds recorded), and say the rounds since progress toward it.
```

## 12. What a design in a hub is a part of, on 2026-12-27

The owner's accepted requirement: a design in a hub says what it is a part of, and one that has not said is owed. The skills
asked how a member stands to the hub alone, which leaves out the other designs of the hub it may belong to, and the skill
that starts a design did not ask at all. `loop_status` now names a member no other design names
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, `stands_to_others`). Three changes, each on top
of those above; their wording is open to the owner's objection.

### hub (`texts/skills/hub/SKILL.md`)

**Line 38** · which design it is a part of, and where that is written

```diff
- **When a member joins, ask how it stands to the hub, and record the answer on its pin.** Ask the
- person whether the member is **part of** the hub's design (a tier: intent flows down to it, status
- flows up) or a **peer it uses** across named interfaces, or both. Never infer it. Record it with
- `external_dependency` `relation` (`part_of` and/or `uses`) and, for a peer, `interfaces` (the
+ **When a member joins, ask what it is a part of, and record the answer.** Name the designs of the hub
+ it could belong to, not the hub's own alone, and ask the person which one it is **part of** (a tier:
+ intent flows down to it, status flows up), which **uses it** across named interfaces, or both. Never
+ infer it. Record it in the design it is part of, or that uses it, on that design's pin of it:
+ `external_dependency` `relation` (`part_of` and/or `uses`) and, for one it uses, `interfaces` (the
```

**Line 45** · what names one that has not said

```diff
- link with no mirrored Interface. Put those to the person as one question per member. **Then
+ link with no mirrored Interface. Put those to the person as one question per member. Through a hub's
+ address `loop_status` names, in `stands_to_others`, each member no other design names, until its
+ place is recorded or the person says it belongs to nothing; that field says how to keep either. **Then
```

> A relation is on the pin of the design that has the part, so a member of a member is placed there and not on the hub's pin.

### genesis (`texts/skills/genesis/SKILL.md`)

**Line 37** · the question, where a design starts in a hub

```diff
- it is not asked again.
+ it is not asked again.
+
+ **And where the design is one of a hub's, ask what it is a part of.** Look at which designs the hub holds
+ (**hub** says how), and name the ones it could belong to: *"Is this a part of one of these, does one of
+ them use it, or does it stand by itself?"* **hub** says where the answer is kept. Until it is,
+ `loop_status` through the hub's address names this design as having no place.
```

> How each answer is kept is written once, in hub.

## 13. Whether the cause of a defect was looked for, on 2026-12-28

The owner's word: recording a defect is refused until it is said whether its cause was looked for
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, `root_cause`). The skill said how to walk the
steps and not where what they left behind is kept. One change, open to the owner's objection.

### root-cause (`texts/skills/root-cause/SKILL.md`)

**Line 250** · what the steps left behind is part of the finding

```diff
-   that already exist.)
+   that already exist.)
+
+   **For a finding of a defect, pass `root_cause` too: the call is refused without it.** What steps ③
+   to ⑤ left behind goes in it as it is, `{looked_for: true, candidates: [...]}`: each candidate, the
+   measurement that could have ruled it out, what came back, and whether it was `refuted`, `kept` or
+   `not_told_apart`. When you are only writing down that something broke, say `{looked_for: false}`: it
+   is kept, and `loop_status` holds it in `causes_not_looked_for` until somebody walks these steps.
+   Never list candidates you did not measure; the record would then say something that was not done.
```

> A finding that only says something broke is taken, and owed.

## 14. A write says what it read, on 2026-12-28

The owner's word: several sessions work one plan, and none overwrites another's work unseen ([interface
10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, `as_read` and `records_written`). One change,
open to the owner's objection.

### revise-design (`texts/skills/revise-design/SKILL.md`)

**Line 44** · a write sends back the mark of what it read

```diff
-    `detect_gaps` reads it over the whole design, in its `unanswered`.
+    `detect_gaps` reads it over the whole design, in its `unanswered`.
+
+    **Send back the mark of what you read.** `get_node` gives a record's `as_read`; pass it on the
+    write as `as_read: {"<id>": "<mark>"}`. If somebody changed the record since you read it, nothing is
+    written and the refusal says what changed: read it again and put your change on top of what it says
+    now. Never send the new mark with a text made from the old one. The reply's `records_written` gives the
+    mark for your next change, and `last_changed_before`: a time you do not expect means somebody else
+    was there first.
```

> The tool's own description says what the argument is; when to send it, and what to do when it is refused, is said here.

## 15. A change names the step it finishes, on 2026-12-28

The owner's word: a finished step reads as done with nobody typing it, and closing the increment stays the owner's
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, `finishes`). One change, open to the
owner's objection.

### plan-increments (`texts/skills/plan-increments/SKILL.md`)

**Line 55** · how a finished step is said

```diff
- with the first. If you want to know what actually landed, compute it — do not write it down.
+ with the first. If you want to know what actually landed, compute it — do not write it down.
+
+ **A change that finishes a step says so.** `add_change_event` takes `finishes`: each step by its id,
+ and for an idea what it `became`. The reply says whether the step now reads done and, if not, what is
+ missing. It is never marked by hand, for the reason above. When the last step of an increment is done
+ the reply asks whether to close it: put that to the person, and do not close it yourself.
```

> The refusals and the reply's words are the tool's own, `steps_not_named` and `nothing_left` among them, each with its
> ask; that a step is never marked by hand is said here, beside why.

## 16. What is open now in all of a hub's designs, on 2026-12-28

The owner's word: a hub used to run something says what is open now ([interface
10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, `open_now`). One change, open to the owner's objection.

### hub (`texts/skills/hub/SKILL.md`)

**Line 71** · one call that says what is open in each design

```diff
-    moved" is worth saying too.
+    moved" is worth saying too.
+    **What is open in all of them** is one call, `loop_status` through the hub's address: `open_now` has a
+    row for each design, with the increment it is on and what is left of it, what is broken, which fix
+    nobody confirmed, whom it waits for, and what has not moved for weeks. Lead with it when the person
+    asks where things stand, above all when the designs describe something that is being run.
```

> What each part means is the reply's own `how`; when to ask, and to lead with it, is said here.

## 17. How a hub kept on one machine writes where its designs are, on 2026-12-28

The owner's accepted choice: a hub on a person's own machine reads all its designs, from any folder and on another
machine ([interface 8](interfaces/08-find-a-design-by-its-id.md), section 3, "Where a path is"). One change, open to
the owner's objection.

### hub (`texts/skills/hub/SKILL.md`)

**Line 31** · a path that a copy of the hub reads too

```diff
-   which of those designs this session can open, and a session driven through `--call` has none.
+   which of those designs this session can open, and a session driven through `--call` has none.
+   **Write an export's path from the hub's own folder**, the one that holds its `.flo2` or `.reflow2`
+   (`designs/valve/design.json`, not `/home/…`): it is then found from any folder, and in a copy of the
+   hub on another machine. Where `upstream_status` says `missing` and names such a path, write it with
+   `replace_text` on the pin's `design_export`, the path that is there as `old`: that keeps what the pin
+   last saw.
```

> A path from the root of the disk is still read; it names a place on one machine.

## 18. How the designs of a hub stand to one another, asked for all together, on 2026-12-28

The owner's accepted requirement: for any hub, with flo2-core alone, how its designs stand to one another is recorded as part of
the ordinary work, and what nobody has answered reads as owed ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md),
section 11, `stands_to_others`). Two changes, open to the owner's objection.

### hub (`texts/skills/hub/SKILL.md`)

**Line 50** · on a person's own machine too, and not one question per member

```diff
- link with no mirrored Interface. Put those to the person as one question per member. Through a hub's
- address `loop_status` names, in `stands_to_others`, each member no other design names, until its
- place is recorded or the person says it belongs to nothing; that field says how to keep either. **Then
+ link with no mirrored Interface. `loop_status` names, in `stands_to_others`, each member no other
+ design names, until its place is recorded or the person says it belongs to nothing; that field says
+ how to keep either. On a person's own machine it reads the members' exports, so export a design again
+ once its own pins change. **Then
```

**Line 58** · all of it in one message, the tie of a part to its own design among it

```diff
- that design to the pin. A pin nothing in the hub is wired to threads only itself to the member, so
- that member is a cut-off cluster of the whole.
+ that design to the pin. A pin nothing in the hub is wired to threads only itself to the member, so
+ that member is a cut-off cluster of the whole.
+
+ **Ask for all of them in one message, with what you propose.** Never one question at a time: list
+ every member with no relation or no place, and beside each what you propose it is a part of, or which
+ design uses it, and why. The person confirms or corrects the list, and only that is recorded.
+
+ - **A part with a design of its own.** `stands_to_others` names, in `not_tied`, each design that is a
+   part of this one and that no part here is said to be. In the same message propose which part it is,
+   or that none is. The part then holds the design's pin: `create_edges` with a `CONTAINS` link.
+ - **An entry that names a design by word only**, a dependency with no design id, written before that
+   design was in the hub. Where one is now, propose that they are the same; on a yes, give the entry its
+   id (`external_dependency` under the entry's own id, with `graph_id`), and it is asked about as any other.
+ - **An entry that is no design**, a library or a repository somebody else owns, is owed nothing.
```

> The agent proposes and the person confirms; a likeness of names is a reason to propose and never an answer.

## 19. A page that shows a hub, on 2026-12-28

The owner's words of 2026-12-27 and 2026-12-28: people who do not run flo2-core read a hub from one page, which flo2-core writes
itself, and the person says what goes on it ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11,
"`graph_report`: the argument `page`"). One change, open to the owner's objection.

### hub (`texts/skills/hub/SKILL.md`)

**Line 118** · the page, at the end of section 2

```diff
- ## 3. Where a fact goes — the lowest design that owns all of it
+ **To show a hub to somebody who does not run this**, `graph_report` on the hub with `page` (a `path`, on
+ a person's own machine) writes one file that opens in any browser: the designs, how they stand to one
+ another, their parts, and the way from a part into its own design. **Ask the person first what goes on
+ it**: `lists` adds what is decided, required or ruled in each design, and `leave_out` holds back a
+ design or a record by its id. Whoever has the file reads all of it, so say what the reply says is on
+ it, and have the person look before it goes to anybody. It shows the day it was made; the same call
+ makes it again.
+
+ ## 3. Where a fact goes — the lowest design that owns all of it
```

## 20. What another design of the hub holds already, on 2026-12-28

The owner's words of 2026-12-27: in a hub a thing is written once, in the design it is about. A write's reply names what another
design holds already ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the reply
field `held_elsewhere`"), and this says what to do with it. One change, open to the owner's objection.

### hub (`texts/skills/hub/SKILL.md`)

**Line 127** · what to do when a write's reply says it

```diff
-   Saying it is not there? Say which designs you searched.
+   Saying it is not there? Say which designs you searched.
+ - **A write may still tell you another design holds it already**, in `held_elsewhere` on its reply. The
+   write was made. Before the next one, open each record it names (`get_node` on its `other_id`, with
+   `member`) and compare. Where both say one thing, tell the person which design it is about; on their
+   yes keep it there, and have the other refer to it and not say it again (`review_relations` with
+   `other_design` and `other_id`). Where they differ, say so in one line and go on.
```

## 21. A new design in a hub first reads what the others ask of it, on 2026-12-28

The owner's words of 2026-12-27, from reflow2's accepted requirement: before a new design of a hub is started from its brief, the
other designs are searched for what the new one must meet, what conflicts with it and what it receives, and the owner is asked
about each. One change, open to the owner's objection.

### genesis (`texts/skills/genesis/SKILL.md`)

**Line 99** · the search, at the end of step 1

```diff
- 2. **Seed the brief into P0/P1 — and stop there.** Extract the user's brief in context:
+    **In a hub, read what its other designs ask of this one before you seed.** From the brief, take what
+    the new design makes, takes in, gives out and stands on, and search the hub for each: `search_design`
+    on the hub's address, or on the hub with `tracked_designs` on a person's own machine. Keep the
+    requirements that are accepted and the interfaces that cross to this design; start with the design it
+    is a part of and those that use it. Put them to the person in one list, each with the design it is
+    from and what you propose, one of four:
+    - **this design must meet it**: `receive_from_design` here, then `send_to_design` there, as **hub** says;
+    - **it conflicts with the brief**: the person settles it before either is written as decided. Until
+      then the new requirement says so, with `review_relations`: `CONTRADICTS`, `other_design`, `other_id`;
+    - **this design rests on it** and does not have to meet it: the same call with `DEPENDS_ON`;
+    - **it has nothing to do with this design**: nothing is written.
+
+    Never copy one in as if the brief had said it. Found nothing? Say which designs you searched.
+
+ 2. **Seed the brief into P0/P1 — and stop there.** Extract the user's brief in context:
```

## 22. What may belong to a design below, on 2026-12-28

The owner's accepted requirement of 2026-12-27: what belongs wholly to one design below is put to a person as a candidate to move
down, and a new decision or finding is asked about where it is written. The replies name them ([interface
10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, `may_belong_lower`), and this says what to do with them. One
change, open to the owner's objection.

### hub (`texts/skills/hub/SKILL.md`)

**Line 51** · what the replies name, and that each is read before the person is asked

```diff
- **When a requirement or decision of the whole belongs to a part, send it down; never copy it.** Ask
+ **Where one design below may be what a thing is about, the replies say so.** `loop_status` lists such
+ requirements in `stands_to_others`, as `may_belong_lower`, and a write that makes a requirement, a
+ decision or a finding says it at once. It goes by a name or by who delivers it, so read each first and
+ put to the person only those you would move, all in one message, with why. A yes is sent down as below;
+ a no is kept, so it is not asked again. A decision or a finding just written that is wholly the part's
+ is written there and taken out here. Older decisions and findings stay where they are.
+
+ **The two signs do not find them all.** The first time you work in a design that has parts, and again
+ once many requirements were added, read through its requirements (`scan_nodes`) and ask of each whether
+ it belongs wholly to one part. Put those that do in the same message, naming the part and why; one that
+ spans several parts stays. Where the person says one you found so stays, keep that as a decision with
+ their reason, and link the requirement to it (`governed_by`), so nobody asks again.
+
+ **When a requirement or decision of the whole belongs to a part, send it down; never copy it.** Ask
```

## 23. How far behind its source a design is, on 2026-12-28

The owner's choice of 2026-12-27: a design keeps the version of its source it describes, and the agent hands over what changed
since ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`reconcile_artifacts`: the argument
`source`"). Two changes, open to the owner's objection.

### hub (`texts/skills/hub/SKILL.md`)

**Line 71** · asked before a design of something others change is relied on

```diff
-    moved" is worth saying too.
+    moved" is worth saying too.
+    **Before you rely on a design of something others change**, ask how far behind it is:
+    `reconcile_artifacts` on that design with `source` and the `version` it is at now, alone. Where it
+    is behind, list what changed since the version it names (`git diff --name-only`, or the sheets
+    reissued) and call again with that list in `changed`. The reply names the records behind those files
+    and the files no record knows. Say how far behind it is before you quote it, and bring up to date
+    what your work rests on.
```

### adopt (`texts/skills/adopt/SKILL.md`)

**Line 196** · said once the system is read

```diff
-
- ## Phase 3 · Recover — intent, as questions, never as invention
+ - **Say which version you read**, where the system goes on changing without this design:
+   `reconcile_artifacts` with `source`: its `name`, the `version` you read (the whole commit, the issue
+   of the drawings) and `describes` true, alone, after the import. From then on anybody can ask how far
+   behind the design is.
+
+ ## Phase 3 · Recover — intent, as questions, never as invention
```

## 24. The parts a person knows already are recorded at once, on 2026-12-29

The owner's word of 2026-12-29. genesis told every chat to record no parts yet, and a guide for one kind of thing may say to
record them first: chats that had read both had to choose. What genesis warns against is a structure guessed at. One change; the
checklist the `genesis` tool answers with says the same ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md),
section 8).

### genesis (`texts/skills/genesis/SKILL.md`)

**Line 104** · the parts that are known, in step 2

```diff
-    - **Do NOT create Components (P2) yet.** Leaving structure unspecified is deliberate: the
+    - **Do NOT guess at Components (P2).** Where the person already knows the parts, or a guide for this
+      kind of thing says to record them first, record those now, with `add_component`. Otherwise leave
+      structure unspecified. That is deliberate: the
```

## 25. Whether the exported file is behind the design, on 2026-12-29

The owner's word of 2026-12-29, for a design people share by a file kept with their project
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`loop_status`: the reply field
`exported_file`"). One change.

### where-am-i (`texts/skills/where-am-i/SKILL.md`)

**Line 73** · the file others read

```diff
- - `loop_status` → `open_increments` — **what was started and never finished.** Every increment
+ - `loop_status` → `exported_file` — **whether the file others read this design from is behind it.**
+   There once the design was exported to a file on this machine. `standing` says how the two stand
+   and `says` what to do; `behind` means a colleague who reads the file does not see the latest
+   changes, and `clean` is false. Exporting is one call, and committing the file is theirs to ask for.
+ - `loop_status` → `open_increments` — **what was started and never finished.** Every increment
```

## 26. Where a report on flo2-core goes, on 2026-12-29

The owner's word of 2026-12-29, on a report from use (F-004). The texts asked for a report and named nowhere to send it: the
pointer to reflow2's report-friction skill was removed on 2026-12-05 (question 2) with nothing in its place. The opening
instructions now say where, and what a report leaves out; the other texts point there. `crates/skills/tests/where_a_report_goes.rs`
holds every text that calls something worth reporting to that. Four changes in three texts.

### the opening instructions (`texts/AGENTS.md`)

**Line 340** · where a report goes, and what it holds

```diff
  and you are the only one who saw it.

+ **Where it goes**, the first of these that is there:
+
+ 1. The place this project names for it, in its own `AGENTS.md` or the instructions you were given.
+ 2. A tool for feedback, if the server you reach flo2-core through has one.
+ 3. Otherwise write it for the person, and offer to open an issue at
+    <https://github.com/flo2-connector/flo2-core/issues>. Anyone can read it there, so send nothing
+    before they have read it and said yes.
+
+ Say which tool, the kind of arguments, what it answered in its own words, what you expected, and the
+ version (`flo2-core --version`, or `served_by` in `loop_status`). Leave out what the design says, its
+ ids, and the names of people, places and machines. Do not stop the work for it: note it, carry on, and
+ raise it at a natural break.
+
  This is about **flo2-core**, not about the
```

**Line 375** · the same place

```diff
- something it should have caught, that is as worth reporting as anything that blocked you.
+ something it should have caught, that is as worth reporting as anything that blocked you, and it goes
+ to the same place.
```

### capture-session (`texts/skills/capture-session/SKILL.md`)

**Line 201** · where a report goes

```diff
-   words session after session, that is worth reporting.
+   words session after session, that is worth reporting: `get_instructions`, "If flo2-core gets in your
+   way, say so", says where.
```

### build-gate (`texts/skills/build-gate/SKILL.md`)

**Line 130** · where a report goes, and no ids in it

```diff
-   and worth reporting with the ids it named. Only if it names something you genuinely changed is
+   and worth reporting, with their kinds and how many. `get_instructions`, "If flo2-core gets in your
+   way, say so", says where a report goes. Only if it names something you genuinely changed is
```

## 27. A number is worked out, and its calculation kept, while an idea is still an idea, on 2026-12-30

The owner's word of 2026-12-30, after an evening on a design of a glider: they had to tell the chat to calculate and to
record it. The guide asked for a calculation's record only when something is decided, so an idea was compared on numbers
nothing kept (flo2's design, `req:a-chat-is-told-to-keep-a-calculation-whose-result-it-saves`). One change.

### brainstorm (`texts/skills/brainstorm/SKILL.md`)

**Line 58** · a number, when the question comes up

```diff
  - **Do not start building or researching** the idea unless asked. The point is the thinking.
+ - **Do not work a number out in your head.** When an option turns on one (will it carry the load,
+   does it fit, what would it cost, how many does it take), compute it when the question comes up, in a
+   calculator helper if one is connected (flo2-calc is one), with where each input came from. That is
+   answering, not researching. When the result goes into an idea's record, keep the calculation too:
+   its kept record, drawn `documents` to the idea with `draw_edges`. A result with no record cannot be
+   checked, or worked out again when an input changes. With no calculator, write the arithmetic out
+   beside the idea.
```

## 28. An order that is changed is answered, and the person is told what it asks for, on 2026-12-30

The owner's word of 2026-12-28: the reply to a change of order says what the work that comes sooner needs first and what is
pushed back, and the guide for planning tells the agent to put it to the person
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every write: what `increment` says of work
that is moved sooner"). One change.

### plan-increments (`texts/skills/plan-increments/SKILL.md`)

**Line 117** · what to do with the answer

```diff
     is not taken, and the write's `increment` says why in `not_taken`.
+
+    When the order is changed so that work comes sooner, the write's `increment` holds `sooner`. Put it
+    to the person in plain words before you go on: what has to be finished first and in what order
+    (`needs_first`), what can start today (`can_start_now`), and which increments now come later
+    (`pushed_back`). An item `planned_later` stands after the work that needs it: ask whether it moves
+    up too. When needs are missing (`no_needs_recorded`), say for how many of the steps, ask what each
+    waits on, and draw it (`draw_edges` with `depends_on`, which also joins steps of two increments).
+    The change of order is made either way; it is theirs.
```

## 29. An increment that is finished is marked before the next one, on 2026-12-30

The owner's word of 2026-12-28: a session does not go on to another increment while the one it leaves is finished and not
marked, and one that waits for the owner is marked as waiting ([interface
10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "Every write: the argument `working_on`"). One change.

### plan-increments (`texts/skills/plan-increments/SKILL.md`)

**Line 118** · before the session goes on

```diff
     is not taken, and the write's `increment` says why in `not_taken`.
+
+    Mark a finished increment before you name the next: a `working_on` that goes on from one with every
+    step done and no mark is refused. On the person's word that it is shown working, it has arrived
+    (section 4). If it waits for their own try or word, put that question to them in the design
+    (`ask_question`, `about` the increment, `asked_of` them): it is listed for them until they answer,
+    and you may go on. Never mark it arrived only to be let through.
```

## 30. A part that is given many functions is asked about, on 2026-12-30

The owner's word of 2026-12-25: the agent asks about one black box that is given many functions, whether it is what the person
wants or whether to define new black boxes and interfaces ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md),
section 11, "`detect_gaps` and `loop_status`: the reply field `one_box`"). One change.

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 74** · beside what is not said of delivery

```diff
    `ask` says.
+
+    **Read `one_box` beside it too.** It names each part that is given many functions and has no parts
+    inside it. Ask the person whether one box is what they want, or whether to define new parts and the
+    interfaces between them, and propose a split along what the functions do. It is a question and never
+    a defect: one box can be right. Do not draw the split before they agree, and write "one box is
+    right" as its `how` says, with their reason: it is not asked again.
```

## 31. The part and its interfaces are handed over before the work, on 2026-12-30

The owner's word of 2026-12-25: before an agent works on a function it is handed the part the function is given to, what that part
may use, and the specs of its interfaces, so that the person need not remind it ([interface
10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`propagate_from`: the reply field `works_within`"). Two
changes.

### AGENTS.md (`texts/AGENTS.md`)

**Line 304** · before building

```diff
     after the first link, because that detector switches on once the build phase starts.
+    **Before you start on a function**, or change anything that carries one out (a drawing, a CAD
+    part, a chapter, code), call `propagate_from` with its id. The reply's `works_within` hands you
+    the part the function is given to, the parts that part `may_use`, and the specs of its
+    interfaces: keep to them without being reminded, and do as its `how` says when they do not fit.
```

### revise-design (`texts/skills/revise-design/SKILL.md`)

**Line 28** · what else the reply holds

```diff
     reached; no field means the design has no open increment.
+    Where the change starts from a function, a part, or what carries one out, it holds
+    `works_within`: the part the work belongs to, what that part may use, and its interfaces with
+    their specs. Whoever makes the change keeps to those; do as its `how` says when they do not fit.
```

## 32. A function whose work sits in other parts is asked about, on 2026-12-30

The owner's word of 2026-12-25: a function whose work sits in parts other than the one it was given to is found and asked about,
as a sign that what is built drifts from the design ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section
11, "`detect_gaps` and `loop_status`: the reply field `work_elsewhere`"). One change.

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 80** · after the part given many functions

```diff
     right" as its `how` says, with their reason: it is not asked again.
+
+    **And read `work_elsewhere`.** It names each function given to one part while what carries it out
+    sits in another. It can be a sign that what is built drifts from the design, and some spread is
+    meant: ask, naming the function, its part and where the work sits, those with none of it at home
+    first. The work moves, the function is given to that part too, or it is meant, which its `how`
+    says how to keep. `not_readable` counts the functions nothing can be said of, because what carries
+    them out is tied to no part: that is not known, and never "no drift".
```

## 33. A finding that states a cause is asked whether it was looked for, on 2026-12-30

The owner's yes of 2026-12-30: "was the cause looked for" is asked also of a finding that states a cause and is not recorded as a
defect ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "The three tools that write a finding: the
reply field `cause_stated`"). One change.

### root-cause (`texts/skills/root-cause/SKILL.md`)

**Line 257** · after what a finding of a defect passes

```diff
    Never list candidates you did not measure; the record would then say something that was not done.
+
+   **A finding that is no defect and says what a cause is, is asked the same**: it is written, and the
+   reply holds `cause_stated` with your own words. Do as its `how` says. A cause nobody looked for is
+   a guess, and it reads as a fact to everyone after you.
```

## 34. A number is worked out in the call that saves it, on 2026-12-31

The owner's word of 2026-12-30: the calculator is inside, so an agent does not go to a helper for what can be worked out where it is
saved, a number says where it came from, and settling a decision shows what rests on it ([interface
10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`add_constraint`: the argument `calculation`", "Where a
decision's number came from" and "What rests on a decision"). A helper is named only for what flo2-core refuses. Eight texts, 14 changes.

### brainstorm (`texts/skills/brainstorm/SKILL.md`)

**Line 59** · while the thinking goes on

```diff
  - **Do not work a number out in your head.** When an option turns on one (will it carry the load,
-   does it fit, what would it cost, how many does it take), compute it when the question comes up, in a
-   calculator helper if one is connected (flo2-calc is one), with where each input came from. That is
-   answering, not researching. When the result goes into an idea's record, keep the calculation too:
-   its kept record, drawn `documents` to the idea with `draw_edges`. A result with no record cannot be
-   checked, or worked out again when an input changes. With no calculator, write the arithmetic out
-   beside the idea.
+   does it fit, what would it cost, how many does it take), compute it when the question comes up,
+   with where each input came from. That is answering, not researching. When the result goes into an
+   idea's record, work it out in the call that saves it: `add_decision` with `calculations`, a formula
+   over named inputs. The calculation is kept with the idea, and is worked out again when an input
+   changes. What flo2-core refuses there (a root, a statistic, a list) goes to a calculator helper if
+   one is connected (flo2-calc is one): register the record it gives (`add_artifact`) and draw it
+   `documents` to the idea with `draw_edges`. With neither, write the arithmetic out beside the idea.
```

**Line 242** · a decision keeps its math

```diff
    When the choice rests on numbers, that rationale keeps its math: where each input came from
-   (the person, a cited document, a measured or reported value, never your memory), computed in a
-   calculator helper if one is connected (flo2-calc is one), its kept record registered
-   (`add_artifact`) with a `documents` item of `draw_edges` drawn from it to the decision — and if none is, the arithmetic
-   written out.
+   (the person, a cited document, a measured or reported value, never your memory), and the number
+   worked out in the call that saves the decision (`calculations` of `add_decision`). Only what
+   flo2-core refuses there goes to a calculator helper if one is connected (flo2-calc is one), its
+   kept record registered (`add_artifact`) with a `documents` item of `draw_edges` drawn from it to the
+   decision; with none, the arithmetic written out.
```

### capture-intent (`texts/skills/capture-intent/SKILL.md`)

**Line 79** · an answer that rests on numbers

```diff
  answer with `add_decision` and name in its rationale where each input came from: the person, a
- cited document, a measured or reported value, never your memory. If a calculator helper is
- connected (flo2-calc is one), compute the numbers there, register its kept record (`add_artifact`)
- and draw a `documents` item with `draw_edges` from it to the decision; if none is, show the arithmetic in the rationale.
+ cited document, a measured or reported value, never your memory. Work the number out in that same
+ call, with `calculations`: a formula over named inputs, each `from` the quantity of the design it is,
+ or with a `source`. The calculation is kept with the decision and is worked out again when an input
+ changes. A limit that is worked out from other quantities is saved the same way (`calculation` of
+ `add_constraint`). Only what flo2-core refuses there (a root, a statistic, a list) goes to a
+ calculator helper if one is connected (flo2-calc is one): register the record it gives
+ (`add_artifact`) and draw a `documents` item with `draw_edges` from it to the decision; if none is,
+ show the arithmetic in the rationale.
```

**Line 89** · what is said of a number with no origin

```diff
  concluded by a step, the computation is a premise only as a passing check (`add_verification`,
- `computed: true`) whose `location` names that record and whose `findings` state the result; the
- record itself is never a premise, since a file carries no truth.
+ `computed: true`) whose `location` names that kept calculation and whose `findings` state the result;
+ the record itself is never a premise, since a file carries no truth.
+
+ **A number in a decision with no such origin is named, and goes on being named**: on the write in
+ `origin_not_said`, and on `loop_status` in `numbers_with_no_origin`. Do as its `how` says: draw the
+ decision to the quantity or the file the number is from, or ask the person and keep their answer.
```

### capture-session (`texts/skills/capture-session/SKILL.md`)

**Line 161** · the row of a choice that rests on numbers

```diff
- | A choice that was made, with its reasoning | Decision, accepted; the rationale carries *why the alternatives lost* — and, when the choice rests on numbers, where each input came from (the person, a cited document, a measured or reported value, never your memory) and its math: computed in a calculator helper if one is connected (flo2-calc is one), its kept record registered (`add_artifact`) with a `documents` item of `draw_edges` drawn from it to the decision, else the arithmetic written out |
+ | A choice that was made, with its reasoning | Decision, accepted; the rationale carries *why the alternatives lost* — and, when the choice rests on numbers, where each input came from (the person, a cited document, a measured or reported value, never your memory) and its math: worked out in the call that saves it (`calculations` of `add_decision`); only what flo2-core refuses there computed in a calculator helper if one is connected (flo2-calc is one), its kept record registered (`add_artifact`) with a `documents` item of `draw_edges` drawn from it to the decision, else the arithmetic written out |
```

### design-a-phenomenon (`texts/skills/design-a-phenomenon/SKILL.md`)

**Line 103** · a value a prediction rests on

```diff
- sampling limit, an energy level) is computed in a calculator helper when one is connected
- (flo2-calc is one on flo2.io) and kept as its record:
+ sampling limit, an energy level) is worked out in the call that saves it, `add_constraint` with
+ `calculation`: a formula over named inputs, its record kept as an Artifact with its checksum. What
+ flo2-core refuses there (a root, a logarithm, a statistic, an interval) is computed in a calculator
+ helper when one is connected (flo2-calc is one on flo2.io) and kept as its record:
```

**Line 108** · only a helper's record is registered by hand

```diff
- 1. Register the record as an Artifact with its checksum (`add_artifact`).
+ 1. Register the helper's record as an Artifact with its checksum (`add_artifact`). One flo2-core
+    worked out is registered already: the reply's `worked_out` names it.
```

**Line 131** · with neither

```diff
- **With no calculator connected** (a plain flo2-core install), state the number with its source in
+ **When flo2-core refuses it and no calculator is connected**, state the number with its source in
```

### design-a-proof (`texts/skills/design-a-proof/SKILL.md`)

**Line 217** · a computed fact

```diff
  A calculation (a value, a factorization, a finite check) is a Verification with `computed` and its
- calculator record registered as an Artifact with a checksum (`add_artifact`, then
- `set_artifact_checksums`), named in the check's `location`. Without that record it reads asserted,
+ calculator record kept as an Artifact with a checksum, named in the check's `location`. Plain
+ arithmetic is worked out in the call that saves it (`calculation` of `add_constraint`, `calculations`
+ of `add_decision`), and the reply's `worked_out` names the record it keeps; any other record is
+ registered (`add_artifact`, then `set_artifact_checksums`). Without that record it reads asserted,
  not passing, and holds nothing up. A computation at one value fixes that value: list it in `fixes`.
```

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 91** · a decision's numbers with no origin

```diff
+    **And read `numbers_with_no_origin` on `loop_status`.** It names each number with a unit that a
+    decision states and nothing in the design gives. Ask where it came from, never guess it, and write
+    the answer as its `how` says: the link to the quantity or the file it is from, or the person's own
+    word for it. It is not a defect, and it is named until it is answered.
+
     **On a large design, ask for your part.** Pass `scope` (a node id — the Component your team
```

**Line 226** · an answer that rests on numbers

```diff
-    your memory. If a calculator helper is connected (flo2-calc is one), compute the numbers there,
-    register its kept record (`add_artifact`) and draw a `documents` item with `draw_edges` from it to the decision; if none
-    is, show the arithmetic in the rationale. The reading you offer in step 2 is held to the same.
+    your memory. Work the number out in the call that saves the decision (`calculations` of
+    `add_decision`). Only what flo2-core refuses there goes to a calculator helper if one is connected
+    (flo2-calc is one): register the record it gives (`add_artifact`) and draw a `documents` item with
+    `draw_edges` from it to the decision; if none is, show the arithmetic in the rationale. The reading
+    you offer in step 2 is held to the same.
```

### revise-design (`texts/skills/revise-design/SKILL.md`)

**Line 95** · a number that is changed

```diff
-      from (the person, a cited document, a measured or reported value, never your memory). Redo
-      the sum in a calculator helper if one is connected (flo2-calc is one), register its kept
-      record (`add_artifact`) and draw a `documents` item with `draw_edges` from it to the decision; if none is, show the
-      arithmetic.
+      from (the person, a cited document, a measured or reported value, never your memory). A number
+      flo2-core worked out is not typed over: change the quantity it came from, and the reply says what
+      followed (`worked_out_again`, and `budgets_moved` with the total and the margin of each budget).
+      Tell the person those, and look again at each decision named there. A new sum is worked out in the
+      call that saves it (`calculations` of `add_decision`, `calculation` of `add_constraint`). Only what
+      flo2-core refuses there is redone in a calculator helper if one is connected (flo2-calc is one),
+      its kept record registered (`add_artifact`) with a `documents` item of `draw_edges` drawn from it to
+      the decision; if none is, show the arithmetic.
+      A kept calculation says `run_again` when it is read: build nothing by one that does not hold, or
+      whose `inputs_moved` says that its number is no longer the design's.
```

**Line 112** · before a decision is settled

```diff
       instead erases the fact the question was ever settled (`dec:reopen-supersedes`).
+
+    - **BEFORE A DECISION IS SETTLED, SHOW WHAT RESTS ON IT.** Accepting one, or replacing an accepted
+      one, answers with `rests_on_what_was_settled`: the built things and other decisions directly on
+      it. Tell the person. Where that is five or more the write is refused first: ask them, in plain
+      words, what undoing it would cost if it is wrong and whether that is capped, and how far it goes
+      if it is right. Keep what they say in `if_undone` of `add_decision`, or that they would rather not
+      say, and make the call again. Never answer it for them.
```

### where-am-i (`texts/skills/where-am-i/SKILL.md`)

**Line 205** · after the closure line

```diff
     for this project; never pick a threshold for them.
+    Its `each_budget` holds every budget: say its total, what is left and which parts give no value,
+    those over their limit or inside it without their margin first.
```

## 35. A result still being searched for is worked in notes, and written into the graph once it holds, on 2026-12-31

The owner's word of 2026-12-31, of four ideas written after three proof attempts of 2026-12-30 ("Go with your
recommendation: 1, 2 and 4, and deciding 3 after seeing it done once", and, once the third had been done once, "go with
your 3 recommendations"): the order an attempt is run in, what a reviewer computed is kept as a file beside its verdict, a
number nobody can explain is run again exactly and recorded as an observation, and a result is written into the graph as
steps once it holds in the notes, and only then. No tool, argument or reply changes. One text, 2 changes.

### design-a-proof (`texts/skills/design-a-proof/SKILL.md`)

**Line 23** · before section 1: how an attempt is run, and when the graph is written

```diff
+ ## 0. A result still being searched for is worked in notes, and written here once it holds
+
+ Recording a proof you already have starts at section 1. Searching for one does not start in the
+ graph: a statement that is still moving costs a record at every change, and a chain that fails
+ leaves steps to take out. Written from three attempts at one bound (2026-12-30), each run this
+ way. Run an attempt in this order:
+
+ 1. **Think in one plain notes file, outside the graph.** The claim, the argument in full, and the
+    tests you think could break it.
+ 2. **Give the notes to one reviewer who has not seen your reasoning**, a person or a fresh agent,
+    told to find errors. Hand over the tests that could break the result, never your confidence in
+    it.
+ 3. **Work its corrections into the notes**, with a section saying what the review covered and what
+    it did not.
+ 4. **Keep the notes file and one finding in the design the result belongs to.** Register the file
+    as an Artifact with its checksum (`add_artifact`, then `set_artifact_checksums`). The finding
+    (`record_finding`, its `source` that Artifact, its `subject_id` the claim, or the Project while
+    the design holds no claim yet) says what is stated, how it is argued, what is not settled, the
+    tests with their numbers, what the review did not cover and what was not done.
+ 5. **Put the next step to the owner as a question in that design** (`ask_question`) before you ask
+    it in the chat.
+
+ **What a reviewer computed is kept beside its verdict.** When a reviewer (a person, an agent or a
+ program) checks a result by computing, its numbers are a file of their own in the design,
+ registered like the notes, and the finding names that file. The verdict alone is not enough: the
+ next idea can come from the numbers. This holds for a review of anything: a proof, a sizing, a
+ test of a part.
+
+ **A number nobody can explain is run again before the result is recorded.** An excess over a
+ bound, a value that should be zero and is not: run that kind of case again in a way that removes
+ the suspected source of error (exact arithmetic in place of floating point, a second method, a
+ second instrument). Whatever that shows, record the number as an observation in the finding, with
+ what was reproduced and what was not. Write no cause for it unless the root-cause skill's steps
+ were walked.
+
+ **The graph is written once the result holds in the notes, and only then**: the notes are
+ complete, and the reviewer found no error that stands. Then write the whole chain as sections 2
+ to 5 say: each statement, each step with its warrant, each cited result marked read or recalled
+ (section 2a), what is still open as a `conjecture`, each route that failed as a `failed_route`
+ (section 5a). Draw DOCUMENTS from the notes file to what it states (a `documents` item of
+ `draw_edges`), read the design back (section 6) and tell the person what it reads. A result that
+ did not hold is not written as steps: its notes and its finding are kept.
+
+ work-a-proof-hole registers the routes of a search and the routes that failed as it goes. That is
+ the record of the search, and it stands; what waits for the notes is the chain of a result nobody
+ has reviewed.
+
  ## 1. Find the tool by the mathematical word
```

**Line 439** · what the person asked for by typing the command

```diff
+ - When the result is still being searched for, work it in plain notes with a reviewer told to find errors, and write the graph only once it holds there.
  - Put anything only I can settle to me as a question of your own, and never confirm a step for me.
```

## 36. A pin is refreshed by its id, on 2026-12-31

Reported from use (F-006): after each write in a member an agent carried the hash of its export into the hub's pin by hand.
`external_dependency` now takes it again by the pin's `id` alone, and no generic writer changes it
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 8). One change, open to the owner's objection.

### hub (`texts/skills/hub/SKILL.md`)

**Line 116** · the call that is enough when only the member's record moved

```diff
-    and the new `version`, which also re-takes the baseline of the member's record.
+    and the new `version`, which also re-takes the baseline of the member's record. When only that
+    record moved, the `id` alone does it: whatever is left out is kept, and no other tool writes a baseline.
```

## 37. A requirement says why it is wanted, on 2026-12-31

The owner's accepted requirements that a requirement says why it exists and which need it leads up to, and their word of
2026-12-31 that it is asked as a count with a few named ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md),
section 11, "`add_requirement`: the argument `rationale`" and "`loop_status`: the reply field `not_said_of_requirements`").
Three texts, three changes.

### capture-intent (`texts/skills/capture-intent/SKILL.md`)

**Line 120** · a need that is written down

```diff
    - **Requirements** — what must be true (a constraint, a must-have). → `add_requirement`
+      Pass who asked for it (`source`) and why (`rationale`), in their words. When they did not say
+      why, ask once: *what goes wrong without it?* Never make a reason up. The answer is often what it
+      is all for: that is a requirement of its own, `kind` `business`, and this one a piece of it (a
+      `decomposes` item of `draw_edges`).
```

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 96** · after the numbers with no origin

```diff
    word for it. It is not a defect, and it is named until it is answered.

+    **And read `not_said_of_requirements` beside it.** It counts the accepted requirements that do not
+    say who asked for them, why, how anybody will know they are met, or which need they lead up to, and
+    names the first five. Ask about one or two in a round, in plain words (*why is this wanted? how
+    would you know?*), and write the answer as its `how` says. `states_no_need` is one question for the
+    whole design: what is all of this for?
+
```

### genesis (`texts/skills/genesis/SKILL.md`)

**Line 132** · the first requirements

```diff
    - `add_requirement` for each thing that must be true (P0).
+      Say who asked for it (`source`) and, where the brief says it, why (`rationale`). What it is all
+      for is a requirement too, `kind` `business`: the others lead up to it (`decomposes` items).
```

## 38. A belief that stops being true names what rested on it, on 2026-12-31

The owner's word of 2026-12-31 on how a belief about the world is kept ([interface
10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "A belief that stops being true"). Two texts, two changes.

### capture-intent (`texts/skills/capture-intent/SKILL.md`)

**Line 58** · where a belief goes

```diff
  | "this is how we do X here" — operational know-how attached to a part or a place (a flag to pin, a file that must sit beside its store, the backup command that actually works) | **DesignRule** with `category: "runbook"` (the category is free text), then `governed_by` from the Environment or Component it concerns. Until 2026-09-18 this row said "nothing fits cleanly", and a droplet's whole run configuration went into a Decision's prose because of it (flo2, F5) — the vocabulary always fit; the row was wrong. `create_node` with type `EnvironmentRule` is NOT this: it is for what cannot be negotiated (a code, a law), and a flag default can |
+ | "as long as…", "we are counting on…", "assuming the supplier / the rule / the price stays…" — something believed true of the world that nobody here controls | **A belief** → `record_finding` with `fact_type: "belief"`, about the project or the part it concerns, its `source` and `valid_from`, then `draw_edges` with a `depends_on` item from each thing that rests on it. When they say it is true no longer, the same call with `valid_to`: the reply's `rested_on_what_ended` names everything that rested on it. Tell them, and ask of each whether it still stands |
```

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 96** · before what the requirements do not say

```diff
     word for it. It is not a defect, and it is named until it is answered.

+    **And read `rests_on_what_ended`.** Each record it names depends on a belief about the world that is
+    true no longer, and the design is not clean while it does. Ask of each whether it still stands, and
+    keep the answer as its `how` says. Never answer it for them.
+
```

## 39. What a failed run takes back is said to the person, on 2026-12-31

The owner's word of 2026-12-31 that every report says when a function is no longer shown to work ([interface
10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "What a failed run takes back"). Two texts, two changes.

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 96** · before what rests on a belief that ended

```diff
     word for it. It is not a defect, and it is named until it is answered.

+    **And read `no_longer_shown`.** Each check it names failed when it last ran, and nothing else shows
+    that what it covers works. Say so in plain words, with the day. Mend the cause and feed back a run
+    that passes: never mark the check `passing` by hand instead.
+
```

### where-am-i (`texts/skills/where-am-i/SKILL.md`)

**Line 59** · after whether a real result ever came back

```diff
    them, so every pass on record is what somebody typed. Read it before quoting any pass rate.
+ - `loop_status` → `shown_or_claimed` — **which functions are shown to work, and which only said to.**
+   A function counts as shown when its check can be run again, and as claimed when nothing here says
+   how: `first_claimed` names some of those. Say "shown to work" of the first and "said to work" of
+   the second, and never the one for the other.
```

## 40. The other reasoning guides say what is kept of a review, and what is worked in notes before it is written, on 2026-12-31

The owner's word of 2026-12-31, asked whether the rules of section 35 go into the other reasoning guides ("yes, add the
same rules to the other reasoning guides"). Each of the three guides gets the rules in its own terms. What a reviewer
computed or checked is kept as a file beside its verdict, and that file is the review's working, never a number's
record. A number nobody can explain is taken a second time before anything rests on it, and what was seen is recorded
either way, with no cause written unless the root-cause steps were walked. A chain of one's own making that nobody has
reviewed is worked in plain notes with a reviewer told to find errors, as design-a-proof says in its section 0, and
written into the graph once no error found stands. Where a guide's own rule would be broken by waiting, the guide's rule
stands: a prediction is still written before the data, a route, its refuter and its failure are still recorded as they
happen, and a position somebody takes is recorded as given. work-a-proof-hole changes most: a route's chain was written
step by step as it was worked, and now waits for its review, with a finding on the route saying where the notes stand at
each round's end. A draft of this section's changes was read by one reviewer told to find errors, three times, and its
findings were worked in; what the third reading found was mended without a further reading. Two findings were not worked
in: nothing says yet what to do when no reviewer can be had, and design-a-phenomenon's opening still names sections 3
and 4a of design-a-proof and not its section 0. One finding, that nothing says what to do with no file to keep, held for
design-a-proof's section 0 as well, which gets one sentence. The rules were written from three proof attempts; they have
not been tried on an argument or on a phenomenon. No tool, argument or reply changes. Four texts, 7 changes.

### design-a-phenomenon (`texts/skills/design-a-phenomenon/SKILL.md`)

**Line 192** · in section 6: an unexplained result, what a reviewer computed, a derivation of one's own worked in notes

```diff
+ **A result nobody can explain bears on nothing until a second taking reproduces it.** A value
+ outside what every rival predicts, a signal where none should be: before any step or
+ contradiction is drawn from it, it is taken a second time in a way that removes the suspected
+ source of error (a second instrument, a second method, the raw data read again). Taking it is the
+ person's: put it to them (`ask_question`). The second taking is a result of its own, with its own
+ record, and under a test designed before the data it is a new check (design-a-proof, section 4a),
+ never a second try at the first. Say in each result's statement what was reproduced and what was
+ not. A first result the second does not reproduce, or one that cannot be taken again (a published
+ dataset, a single event), is recorded and nothing is drawn from it; whether it counts is the
+ owner's question. Write no cause for it as a fact. A cause is one more hypothesis: a supposition
+ with its own prediction (section 4). That prediction is written after the result it was made to
+ explain and reads post hoc against it, so say so, and name the experiment that would test it.
+ When the setup itself is suspected, the cause is found by the root-cause skill's steps.
+
+ **What a reviewer computed is kept beside its verdict.** When a person, a fresh agent or a
+ program checks a derivation, an analysis or a result by computing, its numbers are a file of
+ their own in the design, registered as an Artifact with its checksum (`add_artifact`, then
+ `set_artifact_checksums`). The finding that records its verdict (`record_finding`, its `source`
+ that Artifact, its `subject_id` what was reviewed) names that file and says what the review did
+ not cover. The file is the review's working, never a number's record: a value a prediction rests
+ on still goes through section 5. With no file to keep (numbers worked by hand, a chat that holds
+ no files), the finding's statement holds the numbers and nothing is registered.
+
+ **A derivation of your own that nobody has reviewed is worked in notes first**, as design-a-proof
+ says in its section 0: one notes file, one reviewer told to find errors, its corrections worked
+ in, then the notes file and one finding kept in the design (its `subject_id` the prediction). Its
+ steps are written here once the reviewer finds no error that stands; a derivation that fails
+ there is kept as its notes and its finding, never as steps. One taken from a source and only
+ written down here is recorded as section 3 says. The prediction does not wait for the notes: it
+ and the experiment's Decision are written before any data, as above. Until its steps are written
+ the prediction reads with nothing under it, and if the derivation changes its wording once a
+ result is in, it reads revised after the result. Both are the true reading: say them.
+
  Anything only the person can settle (which model to hold, whether an idealization holds in their
```

**Line 297** · what the person asked for by typing the command

```diff
+ - Have a result nobody can explain taken a second time before anything is drawn from it; keep what a reviewer computed as a file beside its verdict; and work a derivation of your own that nobody has reviewed in notes first, its prediction still written before the data.
  - Say whether each prediction was stated before its result, after it (post hoc), or revised after it, as `prediction_order` reads it.
```

### design-a-proof (`texts/skills/design-a-proof/SKILL.md`)

**Line 41** · in section 0, step 4: with no file to keep

```diff
-    tests with their numbers, what the review did not cover and what was not done.
+    tests with their numbers, what the review did not cover and what was not done. With no file to
+    keep (a chat that holds no files), the finding's statement carries the notes whole, no
+    Artifact is registered, and no DOCUMENTS is drawn from one later.
```

### design-an-argument (`texts/skills/design-an-argument/SKILL.md`)

**Line 171** · at the end of section 5: a reviewer's file, an unexplained figure, a reply of one's own making worked in notes

```diff
+ **When the argument is given to a reviewer, what it checked is kept beside its verdict.** A
+ person or a fresh agent asked to check a line of reasoning is told to find errors, and is given
+ the objections that could break it, never your confidence in it. What it read, counted or worked
+ out is a file of its own in the design, registered as an Artifact with its checksum
+ (`add_artifact`, then `set_artifact_checksums`). The finding that records its verdict
+ (`record_finding`, its `source` that Artifact, its `subject_id` the position or the step
+ reviewed) names that file and says what the review did not cover; with no file to keep, the
+ finding's statement holds what it checked and nothing is registered. A mistake it finds in how
+ something was recorded (a source misread, an objection aimed at the wrong record) is checked
+ against the source and corrected. What it finds against the reasoning itself is recorded as an
+ objection, aimed as section 4 says. Its verdict settles no dispute.
+
+ **A figure nobody can explain is looked at a second time before a premise rests on it.** A count
+ in a case that does not add up, a total that differs between two places of one source: read it
+ again in the source, or have it worked out a second way (design-a-proof or design-a-phenomenon).
+ Say in a finding (`record_finding`, its `subject_id` the record that carries the figure) what was
+ seen, what was reproduced and what was not, and write no cause for it unless the root-cause
+ skill's steps were walked. A figure that only lacks a second source is graded as section 2 grades
+ evidence; this is for one that does not make sense.
+
+ **A reply or an objection of your own making**, one neither the person nor a source has stated,
+ is worked in plain notes first, as design-a-proof says in its section 0: one notes file, one
+ reviewer told to find errors, its corrections worked in, then the notes file and one finding kept
+ in the design. It is written here once the mistakes found are mended, and what the reviewer still
+ has against it goes in with it, as objections. One that does not survive its mistakes is kept as
+ its notes and its finding, and is not written. Nothing else here waits for a review: a position
+ somebody takes, an objection somebody makes, a principle somebody chooses, and the step that
+ applies a chosen principle to a given case (section 3), are recorded as they are given.
+
  ## 6. Read each question back, in the reader's own words
```

**Line 248** · what the person asked for by typing the command

```diff
+ - When a reviewer checks the argument, keep what it checked as a file beside its verdict; look a second time at a figure nobody can explain before a premise rests on it; and work a reply or an objection of your own making in notes first.
  - Put anything only I can settle to me as a question of your own, and never settle a dispute for me.
```

### work-a-proof-hole (`texts/skills/work-a-proof-hole/SKILL.md`)

**Line 273** · in step ⑥: a route's chain waits for its review, where the notes stand, a reviewer's file, an unexplained number

```diff
+ - **"As design-a-proof records a proof" begins at its section 0.** The chain of a route you are
+   finding yourself is a result nobody has reviewed, however sure of it you are (an answer already
+   written down elsewhere is cited, step ②). So its argument is worked in one plain notes file and
+   given to one reviewer who has not seen your reasoning, told to find errors, and its corrections
+   are worked in (steps 1 to 3 there). The chain is written here once the reviewer finds no error
+   in it that stands, and only then. A lemma the notes prove on the way is written with its steps
+   as soon as it has passed that review, whether or not the route goes through, and a claim the
+   notes come to need becomes a fork when it is met (step ③). The route is registered before any
+   of this (step ④) and its refuter named (step ⑤) and run; when the argument fails in the notes
+   or under review, the route is a failed route like any other (step ⑦).
+ - **Where the notes stand is in the design when the round ends.** A finding on the route
+   (`record_finding`, its `subject_id` the route's `alt:route-<slug>`; in later rounds the same
+   finding, revised) says where the notes file is, what the review covered and did not, and how
+   far the argument got, in words enough to go on from without the file. Once the argument has
+   passed review or failed, register the notes file as an Artifact with its checksum
+   (`add_artifact`, then `set_artifact_checksums`) and name it as that finding's `source`; while
+   the file still changes it is not registered. With no file to keep, the finding's statement
+   holds the notes and nothing is registered. The next round starts from the design alone: the
+   round's record (step ⑩) says in its one line that the route's argument is in notes and names
+   this finding, so the next round finds it. Otherwise that record is written as before, and a
+   round whose only movement was in the notes moved no claim and counts so toward the convergence
+   rule (step ⓪).
+ - **What a reviewer computed is kept beside its verdict**: its numbers are a file of their own,
+   registered as an Artifact with its checksum and named in the statement of the finding on the
+   route. That file is the review's working: a computation that is to refute or support anything
+   on the record still goes through its kept record, as above.
+ - **A number nobody can explain decides nothing until it has been run a second time.** Most
+   numbers that kill a route are explained: a counterexample that can be checked by hand needs no
+   second run. This is for a number the computation itself may have made: an excess over a bound
+   that should not be there, a value that should be zero and is not. Wherever such a number would
+   call a route dead or surviving (the sieve of step ③, a quick kill, a refuter), run it a second
+   time in a way that removes the suspected source of error (exact arithmetic in place of floating
+   point, a second method). Say in the finding on the route what was seen, what was reproduced and
+   what was not, and write no cause for it unless the root-cause skill's steps were walked. A
+   quick kill that rests on such a number, and whose box runs out before the second run, has not
+   killed: say so in the candidate's `promise`.
  - **Read the result, not that the call finished.** After each step, `reasoning_report` on the hole:
```

**Line 443** · what the person asked for by typing the command

```diff
+ - Work a route's argument in plain notes with a reviewer told to find errors, and write its chain once no error found stands; keep on the route, in the design, where the notes stand at each round's end and what a reviewer computed; run a number nobody can explain a second time before it decides anything.
  - Record every route that fails as a failed route, with where it fails and why.
```

## 41. A risk is written down, owned and answered, on 2026-12-31

The owner's word of 2026-12-31 on how a design comes to hold risks ([interface
10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "A risk, and what it asks", "`add_decision`: the argument
`moves_schema_to`" and "`loop_status`: the reply field `risks`"). No tool is added: the general record writer makes one, and the
guides say how. Three texts, three changes.

### capture-intent (`texts/skills/capture-intent/SKILL.md`)

**Line 58** · where a risk goes

```diff
  | "as long as…", "we are counting on…", "assuming the supplier / the rule / the price stays…" — something believed true of the world that nobody here controls | **A belief** → `record_finding` with `fact_type: "belief"`, about the project or the part it concerns, its `source` and `valid_from`, then `draw_edges` with a `depends_on` item from each thing that rests on it. When they say it is true no longer, the same call with `valid_to`: the reply's `rested_on_what_ended` names everything that rested on it. Tell them, and ask of each whether it still stands |
+ | "what if…", "I am worried that…", "it could…", "there is a chance that…" — something that may happen and would do harm | **Risk** → `create_node` with `node_type: "Risk"`: `name`, `description`, and in the person's own judgment `likelihood`, `consequence` and `owner`, who watches it. Then `draw_edges` or `create_edge`: `RISKS` from it to each record it would harm, and `MITIGATES` to it from what makes it less likely or less bad. Ask who owns it and what answers it; never judge how likely it is for them. In a design made before risks were kept, the refusal says what to ask its owner first. `loop_status` names it in `risks` as long as it is open. When it happens, set `status` to `happened`: the reply's `a_risk_happened` names everything it threatened |
```

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 102** · after what rests on a belief that ended

```diff
     keep the answer as its `how` says. Never answer it for them.

+    **And read `risks`.** `happened` names what a risk that came true threatened, and the design is not
+    clean while any of it is unanswered: ask of each whether it still stands. `to_ask` names open risks
+    that nobody owns, that nothing answers, or that threaten something in the work of now. Ask about the
+    first one or two in plain words (*who keeps an eye on this? what would you do if it happened?*) and
+    keep the answer as `how` says. How likely and how bad are the person's to say. `watched` names the
+    other open ones: nothing is to be asked of them.
+
```

### where-am-i (`texts/skills/where-am-i/SKILL.md`)

**Line 63** · after what is shown and what only claimed

```diff
    the second, and never the one for the other.
+ - `loop_status` → `risks` — **what may still go wrong.** Say how many risks are open. Name any that
+   has happened, then the first that nobody owns or nothing answers (`to_ask`), then the first that
+   somebody watches (`watched`), with who does. No such field means that no risk on record is open,
+   and not that nothing can go wrong.
```

## 42. A budget that is worked out is worked out in the call that saves it, on 2026-12-31

Section 34 sent each guide that has a number worked out to the call that saves it. This one was left out: its numbers were held to be
measured only, and its step 4 has a limit derived. One text, one change.

### optimize (`texts/skills/optimize/SKILL.md`)

**Line 74** · where a budget is derived

```diff
  ought to be true.
+ When it falls out by arithmetic, send that with it: `calculation` of `add_constraint`, a formula over
+ named inputs, each with where it came from. The number is worked out in that call, how it was got is
+ kept with the budget, and it is worked out again when an input changes.
```

## 43. Work in two members is joined as it is recorded, on 2026-12-31

The owner's word of 2026-12-31, after two changes of two members that need each other were reviewed in one session and nothing
in either design said so (reported from use, F-007). The guide said where a fact goes, and no step said to join the two. It
says so now, and names the fields `names_not_linked` and `named_in_text` ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11,
"What a record's text names"). It has not been tried by an agent on a real hub yet. One text, 2 changes.

### hub (`texts/skills/hub/SKILL.md`)

**Line 172** · in section 3: the link between two members' work

```diff
    `other_design` and `other_id`). Where they differ, say so in one line and go on.
+ - **Work in one member that touches another is joined as you record it, and the person is not asked to
+   say that the two belong together.** You review a change in one member, and it makes that member work
+   with what another sets up, or has to go in before it: record each side in its own design, and in the
+   same turn draw the link from the one that needs the other: `review_relations` with `relation`
+   `DEPENDS_ON`, `other_design`, `other_id` and, as `evidence`, what it needs and in which order. "This
+   is merged before that is deployed" is such a link, never only a line in a task file. Say in one line
+   what you joined. On a person's own machine the other record has to be in its design's saved export:
+   export that design first, then refresh its pin where it is pinned.
+ - **A name in the text is not yet a relation.** A write's reply shows in `names_not_linked`, and
+   `loop_status` and a record read with its links in `named_in_text`, the records a text names by id and no
+   link joins. Draw the relation where you know it. A change that will answer a finding once it is merged
+   `MITIGATES` it until then.
  - **Run the skill the fact calls for** (brainstorm, capture-intent, root-cause, jot) against the
```

**Line 265** · what the person asked for by typing the command

```diff
  - Write each fact to the lowest design that owns all of it, and say which design before writing.
+ - When work in one member touches another, draw the link between the two as you record it, without my asking.
```

## 44. A check that did not look is not read as one that found none, on 2027-01-01

The knowledge graph template's rule on absence, kept the way the owner chose on 2026-12-17 ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md),
section 11, "`detect_gaps`, `loop_status` and `graph_report`: the reply field `looked`"). One text, one change.

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 54** · before what stands unanswered

```diff
     If empty, the design is coherent for now — proceed to build.
  
+    **Read `looked` before you say that there is none of something.** `did_not_look` names the checks
+    that raised nothing because the design does not hold what they need, each with what is missing, and
+    `cannot_know` those the design does not say enough for. Of these say "not looked at yet, because
+    ...", never "none found". It is not a gap and nobody owes an answer: what is missing is often the
+    next thing to ask about.
+
     **Read `unanswered` beside the list.** When the reply holds it, the words of a requirement,
```

## 45. A requirement handed to a part is asked which function meets it, and one that came from another which, on 2027-01-01

The owner's accepted requirement of 2026-12-26 ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "The
reports of what is delivered: the reply field `delivery_standing`", `which_function`), and the one of 2026-12-14 that a requirement knows where it came from (the same section,
"`loop_status`: the reply field `not_said_of_requirements`"). One text, two changes.

### detect-and-ask (`texts/skills/detect-and-ask/SKILL.md`)

**Line 81** · after the functions marked `planned`

```diff
     they belong to is built and checked: ask once for each, "is it built?", and write the answer as its
     `ask` says.
+    `which_function` lists the requirements handed to a part and to no function: ask once for each which
+    function of that part meets it, naming the ones it has. A weight or a size is the part's own, and
+    its `ask` says how that is written.
```

**Line 125** · after what the requirements do not say

```diff
     would you know?*), and write the answer as its `how` says. `states_no_need` is one question for the
     whole design: what is all of this for?
+    `no_origin` counts the ones that say they were split from another requirement, or that a decision
+    made them necessary, and name none: ask which.
```

## 46. A reach of none is not read as a change that affects nothing, on 2027-01-01

The same rule on absence as section 44 ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`propagate_from`
and `unclaimed_findings`: the reply field `did_not_look`"). One text, one change.

### revise-design (`texts/skills/revise-design/SKILL.md`)

**Line 31** · after the part the work belongs to

```diff
     their specs. Whoever makes the change keeps to those; do as its `how` says when they do not fit.
+    **Read `did_not_look` before you say that nothing is affected.** It names what you asked about that
+    nothing is linked to, so nobody knows what a change to it reaches: say that, and do as its
+    `because` says.
```

## 47. A pull request named in a text shows the member it is of, on 2026-12-31

The owner's word of 2026-12-31. A record that names a pull request of another member's repository is shown with that member's
pin ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "What a record's text names"), and the guide
says so where it says what is read from a text. It has not been tried by an agent on a real hub yet. One text, 1 change.

### hub (`texts/skills/hub/SKILL.md`)

**Line 182** · in section 3: a name in the text

```diff
-   link joins. Draw the relation where you know it. A change that will answer a finding once it is merged
-   `MITIGATES` it until then.
+   link joins. A pull request it names (`owner/name#163`) shows the member whose pin has that repository
+   as its source. Draw the relation where you know it. A change that will answer a finding once it is merged
+   `MITIGATES` it until then.
```

## 48. What `proven` means when a lemma has two proofs, on 2027-01-01

The owner's word of 2027-01-01: a claim reads proven when its own step is confirmed and everything it rests on reads
proven ([the list of differences](differences-from-reflow2.md), "A claim that rests on a lemma with two proofs"). The guide
says a second proof is a second step that concludes the statement; it now says what that does to the reading. One text,
1 change.

### design-a-proof (`texts/skills/design-a-proof/SKILL.md`)

**Line 419** · in section 6: under what `proven` means

```diff
  - `proven`: every step of one line under the claim is confirmed by a person or a checker.
+   A line takes one step for each statement on it: a lemma that two steps conclude counts by the
+   one that is confirmed. So a second proof of a lemma, confirmed step by step, makes what rests
+   on the lemma by confirmed steps proven too; the older proof nobody confirmed stays in the
+   design, and its steps are still counted as unconfirmed under the claim.
```

## 49. Which members the records tie together is read before work that may touch another, on 2027-01-01

The owner's word of 2026-12-31, that nobody has to say that two projects belong together when the recorded work says it
([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, "`loop_status`: the reply field `designs_tied`"). It
has not been tried by an agent on a real hub yet. One text, 1 change.

### hub (`texts/skills/hub/SKILL.md`)

**Line 185** · in section 3: what ties two members

```diff
    `MITIGATES` it until then.
+ - **Look at `designs_tied` before work that may touch another member.** On a hub on the person's own
+   machine, `loop_status` adds up which two members the records tie together, and by which pull requests.
+   Read the other member's records named there, and do not ask the person whether the two belong together.
+   A pair no design says anything of (`no_design_says_so`) is worth one question: does one need the other?
```
