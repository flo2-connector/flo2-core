# Interface 16: the skill texts

**Status: proposed on 2026-12-03. On that day the owner agreed that this document be written. It settles nothing
new: each line is taken from the document it cites and is as agreed, or as little agreed, as it is there.** It is
one of the four interface documents added to section 4 of the [module list](../modules.md) when a count showed
that sixteen allowed uses between modules had no document. It says what `skills` offers `tools`, the one module
that may use it.

**Built:** `skills` holds code, since build 4 of 8.

Since step 2 of build 6 `skills` holds the sixteen texts, the opening instructions, the pointer and the build's
check of them; since step 3 `get_skill` and `get_instructions` serve them, which the text a new connection is given
lists; and since step 9 build-gate is served too, with its script. Since 2026-12-25 it holds twenty: the four on
arguments and proofs came in with the owner's word that day (rule 7; section 6). bring-in-a-sysml-model, the
twenty-first, is the first written for flo2-core itself, and show-a-design-to-a-reader, the twenty-second, the next.

It is built on interfaces [7 (a tool)](07-a-tool.md), [9 (a session)](09-a-session.md) and
[10 (the tools as a client sees them)](10-the-tools-as-a-client-sees-them.md), on the `skills` and `tools`
entries of the module list, and on [the reasoning rules](../reasoning-rules.md), section 5.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `skills` | the twenty kept skill texts, flo2-core's own, and the opening instructions, as data fixed when the program is built |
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
| One skill's text | its name | the text, or "no such skill"; for a slash command that is no skill, the sentence that names the tool to call |
| The opening instructions | nothing | the text |
| The names of the skills | nothing | the twenty-two names, in a fixed order |

A skill is asked for by its name, by one of its slash commands, or by its other name: where-does-it-go is also
answered as `onboarding`, reflow2's name for it, and build-gate as `ci-gate` (the owner's words of 2026-12-18;
[the skill text changes](../skill-text-changes.md), section 6). Sixteen of the twenty are the fourteen of 2026-12-05
and those two; the owner read and agreed the text of both on 2026-12-18 (rule 7). where-does-it-go is served from step 3 of
build 6, and build-gate from step 9, which builds its text and script. The other four are design-an-argument,
design-a-proof, design-a-phenomenon and work-a-proof-hole, each under reflow2's name for it, which is its slash command
too ([the skill text changes](../skill-text-changes.md), section 11).

bring-in-a-sysml-model is flo2-core's own: a SysML version 2 model is brought into a design by an agent that follows it,
with an account of every element ([detailed design 10](../detailed-design/10-skills.md), S9). No text of reflow2's
stands behind it, so the skill text changes say nothing of it. The owner read and agreed its text on 2027-01-02 (rule 7).

show-a-design-to-a-reader is flo2-core's own too, also answered as `reader`: when somebody else is to understand a
design, the agent asks who they are and what they want to know, and shows what answers it
([detailed design 10](../detailed-design/10-skills.md), S10). The owner read and agreed its text on 2027-01-02 (rule 7).

The sixteen are held from step 2 of build 6, each made from reflow2 0.105.0's text by the changes
[the skill text changes](../skill-text-changes.md) sets out, and a test holds them to that document
([detailed design 10](../detailed-design/10-skills.md), section 2). The other names are reflow2's for the skills
kept: `req`, `gaps`, `where`, `note` and `log-issue`, with `onboarding` and `ci-gate`, and `reader` is
flo2-core's own; `debt`, `decisions` and `next` answer no skill.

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
3. **No served text names a tool that is not listed.** Each text is edited to name only the 76, or the sentence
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
7. **A new skill text is served only after the owner has read it.** It is written first as a proposal in
   [the skill text changes](../skill-text-changes.md). Until the owner has read it, it is not among the skills
   served, not named in the skill list a new connection is given, and asking for it answers "no such skill"
   (decided on 2026-12-18). where-does-it-go and build-gate were the first: written as proposals in section 6 of that
   document, and read and agreed by the owner on 2026-12-18, build-gate with `ci-gate` as a second name. The rule
   stands for any later new skill text. The four of 2026-12-25 were built on a branch, so that every check ran on
   them, and merged once the owner had agreed to them.

## 4. Failures

| Failure | When | What it carries |
|---|---|---|
| No such skill | a name that is not one of the skills served, their slash commands or their other names | the name asked for; the handler answers in reflow2's words |

## 5. Different from reflow2 0.105.0

| In reflow2 | Here | Where it is said |
|---|---|---|
| The skill texts name tools from all 200 | each is edited to name only the 76 | interface 10, section 8 |
| The texts call the program reflow2 | each says flo2-core where it means the program the reader is talking to (2026-12-23); a section whose heading names the program is still given by reflow2's name for it | interface 10, section 8; [the skill text changes](../skill-text-changes.md), section 7 |
| More skills are served | twenty-two: fourteen kept on 2026-12-05, where-does-it-go and build-gate on 2026-12-18, the four on arguments and proofs on 2026-12-25, and bring-in-a-sysml-model and show-a-design-to-a-reader, which reflow2 never had | the module list; [the reasoning rules](../reasoning-rules.md), section 1; section 6 below |
| onboarding is served as `onboarding`, and answered as `/where-does-it-go` | served as where-does-it-go and answered as `onboarding` too; the five tools its text names that are not kept are replaced by kept ones, and a walk of a new function from its requirement to its check is added | [the skill text changes](../skill-text-changes.md), section 6 |
| ci-gate sets up `reflow2_check.py`, which starts reflow2 and reads its export, its lineage and its store | build-gate sets up a small script that starts flo2-core and calls its tools on the committed export; three of reflow2's ten reasons to fail rest on what flo2-core does not have and leave | [the skill text changes](../skill-text-changes.md), section 6 |
| Three kept skills, and the opening instructions, have a step that writes a line of reasoning | the same since 2026-12-25, when `add_inference` was served; until then the step was left out of each. The program's name is flo2-core's, and `satisfies` and `depends_on` are named as items of `draw_edges` | [the skill text changes](../skill-text-changes.md), section 2; [the reasoning rules](../reasoning-rules.md), section 5 |
| where-am-i reads `what_next` back as three bands of decisions, and names no increment there | it reads the reply's `current_increment` back first, the plan and then the decisions: four changes to its text, added 2026-12-16 with the sixth step of the increment "increments have teeth" | [the skill text changes](../skill-text-changes.md), section 5; [interface 10](10-the-tools-as-a-client-sees-them.md), section 11 |
| The opening instructions, capture-session and build-gate ask for a report on the program, and its report-friction skill writes and files one | that skill is not served. The opening instructions say where a report goes: the place the project names, a tool of the server, or an issue on GitHub once the person has said yes; the other two point there (2026-12-29) | [the skill text changes](../skill-text-changes.md), section 26 |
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
  advice about a chain that names no tool is removed (back since 2026-12-25, with the step it advises on).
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

Decided on 2026-12-18, on the owner's word for build 6 of 8:

- **The where-does-it-go skill comes back** (rule 7; section 5). It is served under its own name and under reflow2's
  name `onboarding`. The five tools reflow2's onboarding text names that flo2-core does not keep are replaced by kept
  ones, and the walk of a new function through requirement, function, module, interface and check is added as new
  sentences. The text was a proposal the owner read before it is served; he read it and agreed it the same day
  ("Serve as written"). It is served from step 3 of build 6.
- **The build-gate skill is kept**, a sixteenth skill, with a small script that calls flo2-core directly. Its text and
  script come in step 9 of build 6; its changes were written first as a proposal, like where-does-it-go's (rule 7).
  The owner read and agreed it the same day, and agreed that it is also answered as `ci-gate` ("Yes, both
  names"). Both were built in step 9 (2026-12-20): the script is `build_gate.py`, beside the text
  ([detailed design 10](../detailed-design/10-skills.md), section 8), and two lines of the text were settled with
  it, shown in section 6 of [the skill text changes](../skill-text-changes.md).
- **The tool list holds every tool that is built, and no other.** Build 6 lists 70: the 66 served before it, and
  `get_skill`, `get_instructions`, `find_tools` and `mint_seat`, each checked against reflow2 0.105.0's published
  arguments. `claim_region` and `release_claim` are listed in build 7, and `external_dependency` and
  `upstream_status` in build 8, which reaches the full 74. No tool is listed before it works. For this interface it
  means the build check of rule 3 reads the tools served, and a text served in build 6 names none of the four still
  to come: where-does-it-go's text names no `claim_region` for that reason.

Found in step 2 of build 6, when the texts were built:

- **Three texts name two of the four tools still to come**, as reflow2 has them: hub and root-cause name
  `upstream_status`, and hub and adopt `external_dependency`, both served in build 8. The build check reads the 76
  kept tools, since `skills` cannot see which are served; that a text names only what is served, or a kept tool by
  name with the step that serves it, is held by `crates/tools/tests/names_only_served.rs`. Whether those sentences
  stay as reflow2 has them until build 8 is put to the owner, with that recommendation
  ([detailed design 10](../detailed-design/10-skills.md), section 10). Both tools are served since build 8, step 2
  (2026-12-22), and the sentences stand in reflow2's words, so the texts now name only what is served.

Agreed by the owner on 2026-12-25 ("Yes, make the two corrections and merge all four skills"):

- **The four skills on arguments and proofs**: design-an-argument, design-a-proof, design-a-phenomenon and
  work-a-proof-hole. They were left out while no line of reasoning was written or read back here; `reasoning_report` and
  `add_inference` are served since 2026-12-25. Each is reflow2 0.105.0's text, changed only where flo2-core has no such
  tool or argument, answers otherwise or bears another name, set out before and after in section 11 of
  [the skill text changes](../skill-text-changes.md). work-a-proof-hole leans on the map of a proof search, which is not
  carried, so more of it changes; the owner agreed to serve it so.

## 7. Not decided

Nothing. The last open point, where a finding's `steps` are checked against the fixed list of names, was
decided with `skills` (section 6).

## 8. What a check of this interface would show

For step 4.

- The skills served are exactly the twenty-two names, each under its other name too where it has one: the fourteen of
  2026-12-05, the two texts of section 6 of [the skill text changes](../skill-text-changes.md), which the owner read
  on 2026-12-18 (rule 7), and the four of its section 11, which he agreed to on 2026-12-25; and each text but
  flo2-core's own, bring-in-a-sysml-model and show-a-design-to-a-reader, equals reflow2 0.105.0's apart from the edits named for it there (compared
  by program,
  `crates/skills/tests/the_documented_changes.rs`, from step 2 of build 6).
- No skill text, and not the opening instructions, names a tool outside the 76, apart from the 30 names
  `draw_edges` takes as items (by program).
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
| Which of them are flo2-core's own, with no text of reflow2's behind them (section 2) | `skills::OWN` |
| One skill's text, by its name, slash command or other name, as it reads where the program runs (section 2) | `skills::find`, `skills::Skill`, `skills::Skill::served_body`, `skills::Served` |
| The sentence for a slash command that is no skill, for the refusal (sections 2 and 4) | `skills::alias_hint` |
| The slash commands that mean a skill under another name, each with that skill's own name (added 2026-12-30, for a set-up's list of the skills) | `skills::commands` |
| The opening instructions, whole and by section, and the pointer beside them (section 2) | `skills::INSTRUCTIONS`, `skills::sections`, `skills::Section`, `skills::POINTER`, `skills::pointer_section` |

## 10. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
skills::Skill::served_body(&self, served: Served) -> Cow<'static, str>
skills::alias_hint(name: &str) -> Option<String>
skills::commands() -> Vec<(&'static str, &'static str)>
skills::find(name: &str) -> Option<&'static Skill>
skills::pointer_section() -> Section
skills::sections() -> Vec<Section>
```
