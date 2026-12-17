# Interface 16: the skill texts

**Status: proposed on 2026-12-03. On that day the owner agreed that this document be written. It settles nothing
new: each line is taken from the document it cites and is as agreed, or as little agreed, as it is there.** It is
one of the four interface documents added to section 4 of the [module list](../modules.md) when a count showed
that sixteen allowed uses between modules had no document. It says what `skills` offers `tools`, the one module
that may use it.

**Built:** `skills` holds code, since build 4 of 8. More of this document comes in build 6 of 8: the texts and the
opening instructions; so far `skills` holds the skills' names.

It is built on interfaces [7 (a tool)](07-a-tool.md), [9 (a session)](09-a-session.md) and
[10 (the tools as a client sees them)](10-the-tools-as-a-client-sees-them.md), on the `skills` and `tools`
entries of the module list, and on [the reasoning rules](../reasoning-rules.md), section 5.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `skills` | the fourteen kept skill texts and the opening instructions, as data fixed when the program is built |
| Uses | `tools` | the handlers of `get_skill` and `get_instructions` ask for a text; the handler of `get_skill` joins a design's lessons to it. `tools` also hands the opening instructions on to `callpath`, beside the tool list (decided on 2026-12-04) |

```mermaid
flowchart LR
  handler["tools: the handler of get_skill or get_instructions"]
  skills["skills: fixed texts"]
  view["a read view: the lessons a design holds"]
  handler -- "the text of this skill; the opening instructions" --> skills
  skills -- "the text, or no such skill" --> handler
  handler -- "reads the lessons for this skill" --> view
  beside["tools: beside the tool list"]
  callpath["callpath: a connection has opened"]
  callpath -- "the opening instructions" --> beside
  beside -- "the opening instructions" --> skills
```

## 2. What crosses

| Ask | Given | Answer |
|---|---|---|
| One skill's text | its name | the text, or "no such skill" |
| The opening instructions | nothing | the text |
| The names of the skills | nothing | the fourteen names, in a fixed order |

`skills` is handed no view and no batch. The lessons a design holds about a skill are read by the handler in
`tools`, through `graph`, and put beside the fixed text (the `tools` entry of the module list; interface 10,
section 9).

The opening instructions are asked for twice over: by the handler of `get_instructions`, and by `tools` for
`callpath`, which answers a new connection with them ([interface 9](09-a-session.md), section 3) and may not
use `skills`. `callpath` takes them from `tools` as it takes the tool list ([interface 7](07-a-tool.md),
section 3). Decided on 2026-12-04.

## 3. Rules that hold

1. **`skills` uses no other module and reads no design.** Its answers are the same for every design and every
   caller (the module list).
2. **The texts are fixed when the program is built**, as the tool list is (interface 10, section 8).
3. **No served text names a tool that is not listed.** Each text is edited to name only the 74, or the sentence
   is removed (interface 10, sections 8 and 10). The build checks it: a backquoted tool name in any text that is
   not a served tool fails the build (decided on 2026-12-05, [detailed design 10](../detailed-design/10-skills.md), choice S2).
   The 30 names `draw_edges` takes as items (`satisfies`, `deploy_to` and the rest) pass, because a text names an
   item by its helper's name; every other reflow2 tool name still fails (decided on 2026-12-05, [the skill text changes](../skill-text-changes.md),
   question 1).
4. **A design's lessons are joined by `tools`, never by `skills`** (decided on 2026-12-03; interface 10,
   section 9).
5. **`get_skill` and `get_instructions` never leave the hub's own design** when a call is aimed at a hub
   (interface 8, rule 8).
6. **`callpath` never asks `skills`.** The fixed text a new connection is answered with reaches it through
   `tools` (decided on 2026-12-04).

## 4. Failures

| Failure | When | What it carries |
|---|---|---|
| No such skill | a name that is not one of the fourteen | the name asked for; the handler answers in reflow2's words |

## 5. Different from reflow2 0.105.0

| In reflow2 | Here | Where it is said |
|---|---|---|
| The skill texts name tools from all 200 | each is edited to name only the 74 | interface 10, section 8 |
| More skills are served | fourteen are kept; the three proof and argument skills are among those left out | the module list; [the reasoning rules](../reasoning-rules.md), section 1 |
| Three kept skills have a step that writes a line of reasoning | that step is changed in each, when the skills are brought over | [the reasoning rules](../reasoning-rules.md), section 5 |
| where-am-i reads `what_next` back as three bands of decisions, and names no increment there | it reads the reply's `current_increment` back first, the plan and then the decisions: four changes to its text, added 2026-12-16 with the sixth step of the increment "increments have teeth" | [the skill text changes](../skill-text-changes.md), section 5; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11 |
| capture-intent and brainstorm tell how to accept a requirement and an idea, and name no increment; plan-increments tells the reader to look for work scheduled nowhere, and where-am-i reads `loop_status` back, and neither names a reply that lists it | the texts that accept tell the reader to ask which open increment the work goes to and to pass `scheduled_for` on the accept, and what to do when the reply asks; the texts that read the plan back name `accepted_unscheduled`: five changes, added 2026-12-17 with the seventh step of the increment "increments have teeth" | [the skill text changes](../skill-text-changes.md), sections 2 and 5; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11 |
| The opening instructions and adopt tell the reader to record what is built as `realized`, detect-and-ask to move an understated status up, and capture-intent and revise-design what replacing a capability leaves; none says what the reply says of a capability built with no requirement behind it | each says that the reply's `increment` then names it in `built_with_no_requirement`, and what to do: five changes, one sentence added in each. Added 2026-12-17 with the eighth step of the increment "increments have teeth" | [the skill text changes](../skill-text-changes.md), sections 2 and 5; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11 |

## 6. Decided by the owner

Decided on 2026-12-03:

- **That this document be written**, with interfaces 13, 14 and 15. No "may use" list is changed by it.

Decided on 2026-12-04. The owner was given a recommendation on each and took it:

- **`tools` hands the opening instructions on to `callpath`, beside the tool list** (section 2; rule 6). No
  "may use" list is changed by it.
- **Where a finding's `steps` are checked against the fixed list of names is left** until `record_finding` is
  brought over and reflow2's source is read (section 7).
- **`callpath` adds the lines of the opening text that are not fixed**, from the session's facts
  ([interface 9](09-a-session.md)). Read from reflow2 0.105.0's source on 2026-12-04: the text a new connection
  is answered with is put together from a fixed part and from lines that depend on how the program was started
  and on who is calling (a design held only in memory; a server behind a gateway). `callpath` already holds those
  facts, so no "may use" list is changed by it. Put to the owner on 2026-12-04 with this recommendation, and he
  took it.

Decided on 2026-12-05, with [detailed design 10](../detailed-design/10-skills.md):

- **A finding's `steps` are checked by the handler of `record_finding` in `tools`, before it calls the finding
  unit of `kinds`** (choice S4), in reflow2's words ("names {step}, which this server serves as neither a skill
  nor a tool"). Read from reflow2 0.105.0's source: the check reads the served skill and tool lists, which `tools`
  holds and `kinds` may not reach. This settles the point of 2026-12-04 above. No "may use" list is changed.
- **The build checks the texts against the served tools** (choice S2; rule 3).

Decided on 2026-12-05, with [the skill text changes](../skill-text-changes.md), on the owner's word ("go with your recommendations to the 5 questions"):

- **Every changed sentence of the texts, before and after**, as that document lists them (choice S1). A pointer
  to a skill that is not served points at one of the fourteen where it does that job, or is removed with its
  advice kept; where a kept tool does most of a job the text points at it; what nothing kept does is removed;
  advice about a chain that names no tool is removed.
- **The names `draw_edges` takes as items pass the build check** (rule 3).

Added on 2026-12-16, with the sixth step of the increment "increments have teeth", on the owner's requirement of
that day that `what_next`, and where-am-i, rank first what is scheduled for the increment being worked on
([interface 10](10-the-tools-as-a-client-sees-them.md), section 9):

- **where-am-i's sentences that read `what_next` back take in the field flo2-core adds to its reply**: four changes,
  before and after, in [the skill text changes](../skill-text-changes.md). The requirement is the owner's; the
  sentences were written with the step, and their wording is open to the owner's objection, as the step's choices
  are (interface 10, section 11).

Added on 2026-12-17, with the seventh step of the same increment, on the owner's requirement of 2026-12-16 that the
act of accepting names the increment the work goes to ([interface 10](10-the-tools-as-a-client-sees-them.md),
section 9):

- **The sentences that tell how to accept, and how to read the open increments back, take in the argument and the
  field flo2-core adds**: five changes, before and after, in [the skill text changes](../skill-text-changes.md):
  capture-intent and brainstorm for `scheduled_for` and what the reply asks, plan-increments and where-am-i, twice,
  for `accepted_unscheduled`. The requirement is the owner's; the sentences were written with the step, and their
  wording is open to the owner's objection, as the step's choices are (interface 10, section 11).

Added on 2026-12-17, with the eighth step of the same increment, on the owner's settled choice of 2026-12-16 that a
function marked built with no requirement behind it is named in the reply to the write
([interface 10](10-the-tools-as-a-client-sees-them.md), section 9):

- **The sentences that tell the reader to mark a capability built, and what replacing one leaves, take in the member
  flo2-core adds to the write's reply**: five changes, before and after, in
  [the skill text changes](../skill-text-changes.md): the opening instructions, adopt, detect-and-ask,
  capture-intent and revise-design, one sentence added in each. The one in revise-design is a change on top of an
  earlier change to the same sentence. The choice is the owner's; the sentences were written with the step, and
  their wording is open to the owner's objection, as the step's choices are (interface 10, section 11).

## 7. Not decided

Nothing. The last open point, where a finding's `steps` are checked against the fixed list of names, was
decided with `skills` (section 6).

## 8. What a check of this interface would show

For step 4.

- The skills served are exactly the fourteen names, and each text equals reflow2 0.105.0's apart from the edits
  named for it in [the skill text changes](../skill-text-changes.md) (compared by program).
- No skill text, and not the opening instructions, names a tool outside the 74, apart from the 30 names `draw_edges` takes
  as items (by program).
- `get_skill` on a design that holds a lesson for that skill returns the text and the lesson; on one that holds
  none, the text alone.
- The sources of `skills` name no other module (read from the crate).
- The sources of `callpath` do not name `skills`, and the fixed part of the text a new connection is answered
  with is the text `skills` holds (read from the crate, and compared by program).

## 9. The names in the code

Every name `skills` makes public, beside what it belongs to in this document. A test reads this section and fails
when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; added 2026-12-14).
A name that is not here is private to the module. Changing what `skills` offers means changing this table in the
same pull request.

| What it belongs to | Names in `skills` |
|---|---|
| The names of the skills, in the order they are listed (section 2) | `skills::NAMES` |

## 10. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request. The section above lists no function and no trait today, so the block is empty.

```text
```
