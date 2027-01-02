# Detailed design 10: `skills`

**Status: agreed by the owner on 2026-12-05** ("yes, I agree with the four skills choices and the two interface
changes", to every recommendation of section 4 and the changes of section 9). It is the tenth of the thirteen detailed designs
([the order](README.md)). It says how `skills` keeps [interface 16 (the skill texts)](../interfaces/16-the-skill-texts.md).
It uses no other module.

**Built:** `skills` holds code, since build 4 of 8.

Since step 2 of build 6 `skills` holds the sixteen texts, the opening instructions, the pointer and the build's
check of them; since step 3 `tools` serves them with `get_skill` and `get_instructions`, with the line on each
served skill in the text a new connection is given; and since step 9 build-gate is served too, with its script
beside its text. On 2026-12-25 the four skills on arguments and proofs joined them, which makes twenty
(section 4, S8), and where this document says sixteen it speaks of the day it names. bring-in-a-sysml-model is the
first skill written for flo2-core itself, the twenty-first (section 4, S9), and show-a-design-to-a-reader the second
(S10).

It is built on interface 16; on the `skills` entry of the [module list](../modules.md); on the decisions that keep
fourteen skills (the owner's thirteen of 2026-12-02 and the hub skill, with the three proof and argument skills
left out), and on the owner's word of 2026-12-18 that keeps two more, where-does-it-go and build-gate, sixteen in all
(section 4); on [the reasoning rules](../reasoning-rules.md), section 5; and on reflow2 0.105.0's source, read
for this document: `reflow2-mcp/build.rs` (the texts embedded when the program is built), `skills.rs`,
`skill_variants.rs`, the handlers of `get_skill` and `get_instructions` (`tools/skills_tools.rs`), and the texts
themselves: `getting-started/skills/<name>/SKILL.md`, `getting-started/AGENTS.md` (the opening instructions) and
`getting-started/POINTER.md`. For the two kept on 2026-12-18, `getting-started/skills/onboarding/SKILL.md` and
`getting-started/skills/ci-gate/SKILL.md`, and reflow2's `tools/reflow2_check.py`, which ci-gate sets up.

## 1. What `skills` is for

The twenty kept skill texts, flo2-core's own, and the opening instructions, as data fixed when the program is built,
the same for every design and every caller. It provides interface 16 and uses no module.

## 2. Its parts

One crate, `skills`, and the texts beside it in the repository:

| Part | Holds | Drawn from |
|---|---|---|
| `texts/skills/bring-in-a-sysml-model/SKILL.md` | flo2-core's own skill: a SysML version 2 model brought into a design, and an account of every element (S9) | written for flo2-core; nothing of reflow2's stands behind it |
| `texts/skills/show-a-design-to-a-reader/SKILL.md` | flo2-core's own skill: a design shown to somebody by what that reader wants to know (S10) | written for flo2-core; nothing of reflow2's stands behind it |
| `texts/skills/<name>/SKILL.md` (20) | adopt, brainstorm, capture-intent, capture-session, detect-and-ask, genesis, hub, jot, link-artifacts, optimize, plan-increments, revise-design, root-cause, where-am-i; from 2026-12-18, where-does-it-go and build-gate; and, from 2026-12-25, design-an-argument, design-a-proof, design-a-phenomenon and work-a-proof-hole | reflow2 0.105.0's kit, edited (choice S1); where-does-it-go from reflow2's onboarding and build-gate from its ci-gate, each a proposal the owner read and agreed on 2026-12-18 (S5, S6); the last four each a proposal that waits for the owner (S8) |
| build-gate's script, beside its text | the small script build-gate sets up: it starts flo2-core on a new store, imports the committed export and calls flo2-core's tools (S6) | written for flo2-core in step 9 of build 6, in place of reflow2's `reflow2_check.py`: `texts/skills/build-gate/build_gate.py`, Python's standard library only, as built below |
| `texts/AGENTS.md` | the opening instructions, about 36 KB, in sections | reflow2's `getting-started/AGENTS.md`, edited (S1) |
| `texts/POINTER.md` | the short file a project with no instruction file is given, served as its own section | reflow2's, edited (S1) |
| `build.rs` | embeds every text when the program is built; refuses to build if a skill folder has no text, or a text names a tool that is not listed, apart from the names `draw_edges` takes as items (S2) | reflow2's `build.rs`, with the check added |
| `lib.rs` | a skill by its name or its slash command (reflow2's aliases: `gaps` is detect-and-ask, `req` is capture-intent, and so on; `onboarding` is where-does-it-go, S5, and `ci-gate` is build-gate, S6); the hosted or local version of a line that differs (reflow2's marking, kept); the opening instructions whole or by section; the names in a fixed order | `skills.rs`, `skill_variants.rs` |
| `src/variants.rs`, `src/check.rs` | the marking of hosted and local lines; the build's checks, of the marking and of S2. `build.rs` reads both files too, so the build and the program read them alike | `skill_variants.rs`; the check of S2 is new |
| `tests/reflow2-0.105.0/` | reflow2 0.105.0's twenty texts, its `AGENTS.md` and its `POINTER.md`, as `git show v0.105.0:getting-started/...` gives them, so that the test of section 8 needs no copy of reflow2 | reflow2's `getting-started/` |

### Settled when the texts were built (step 2 of build 6)

- **Where they are.** Every path in the table above is in `crates/skills`. The texts are files, read by a person as
  they are served, and embedded when the program is built.
- **How a text is made, and held to the document.** Each text is reflow2 0.105.0's with the changes of
  [the skill text changes](../skill-text-changes.md), sections 5 to 12, and nothing more. A test,
  `crates/skills/tests/the_documented_changes.rs`, makes every text from reflow2's by those changes and compares it
  with the file, so the document and the texts cannot drift apart. It reads the document as written: a heading
  names the text, "from reflow2's onboarding" names the skill it is made from, and in each change's block a line
  `- ` is reflow2's, a line `+ ` flo2-core's and a line of two spaces both. reflow2's lines must be found once,
  exactly, in the text as the changes before have left it, in the document's order. A withdrawn change, whose
  lines are all both, changes nothing and must still be found.
- **What a removal leaves.** Where flo2-core's side is empty, lines removed whole go with their line ends, and
  with one of the empty lines around them when they stood between two; a numbered item removed so renumbers the
  items after it, as section 2 of that document says; words removed at a line's end take the spaces before them, at
  its start the spaces after them, and in the middle of a line the two spaces around them become one.
- **One row of the document was changed to be applied as written.** where-does-it-go's change at line 129 adds the
  walk and had no line of reflow2's beside it, so it could stand anywhere. Its block now ends with reflow2's
  heading `## Honest limits` as a line of both sides, which says where the walk goes, as its heading says: before
  "Honest limits".
- **What the build check reads.** `build.rs` reads three files and uses no module: the 76 kept tools
  (`crates/tools/list.json`), the 30 names `draw_edges` takes as items (`crates/tools/link_tools.json`) and
  reflow2's 200 tool names (`crates/tools/tests/captured/reflow2_tool_names.json`). A word in backquotes, read
  within its line, that is one of the 200 and is not listed fails the build, with the text, the line and the name.
  Also listed: `verifies`, `add_verification`'s argument, which the document leaves as reflow2 has it (its section
  1). The check is held by its own tests on a text that names a tool not kept.
- **The served tools.** The build check reads the 76 kept tools, not the tools served: which tools are served is
  held by `tools`, which `skills` may not use, and the texts name tools served later in build 6 (`get_skill` and
  `get_instructions` from step 3, `find_tools` from step 5). What S7 asks, that a text names only the tools served,
  is held by `crates/tools/tests/names_only_served.rs`, which reads both: a backquoted tool name in a text is
  served, a `draw_edges` item, or listed there by name, a kept tool with the step that serves it or an argument's
  name, each with how many times each text names it. Since 2026-12-22 the same file holds that no text names a skill
  of reflow2's 36 that is not among the kept ones; none of these texts did.
- **The order of the names.** The fourteen of 2026-12-05 in the order of their names, then where-does-it-go and
  build-gate, then the four of 2026-12-25. Every text is embedded from step 2, build-gate's too; which are served, and
  from when, is the step that serves them (section 3).
- **The other names.** reflow2's for the skills kept: `req`, `gaps`, `where`, `note` and `log-issue`; `onboarding`
  and `ci-gate` (S5, S6); and `reader`, flo2-core's own, for show-a-design-to-a-reader (S10). `debt`, `decisions` and `next` answer no skill, and the sentence for their refusal names
  the kept tool to call, in reflow2's words. reflow2's other names for skills not kept are not carried.
- **The line that heads the skill list a new connection is given** is built in code, not held in a text (the skill
  text changes, section 5). It comes with step 3, which serves that list.

## 3. How each ask is carried out

- **One skill's text:** the name or slash command is looked up; the hosted or local line is chosen by what the
  caller's facts say this way of running is, as reflow2 does; the text is returned with its name, summary and
  description. A name that is not one of the skills served answers "no such skill", listing them, in reflow2's
  words. A new skill text is served only after the owner has read it (interface 16, rule 7); he read and agreed
  where-does-it-go's and build-gate's on 2026-12-18 (S5, S6), and each is served from the step that builds it. The handler in `tools` adds the design's lessons for the skill and holds the
  reply to its size, as reflow2 does (decided 2026-12-03).
- **The opening instructions:** the whole text and a list of its sections with their sizes, or one section, as
  reflow2's `get_instructions` does. `tools` also hands them to `callpath` for a new connection (decided
  2026-12-04).
- **The names:** the twenty, then flo2-core's own (`OWN`), in a fixed order, each from the step that builds its text.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| S1 | How a text that names a tool not among the 76 is changed (interface 16, rule 3) | remove each sentence that names one; rewrite each to the kept way of doing the same thing, and remove only what has none | **Rewrite to the kept way, remove only what has none**, and put every changed sentence, before and after, in one document for the owner to read before the crate is built. A link tool reflow2 also runs inside `draw_edges` (`satisfies`, `documents`, `constrains` and the other 27) becomes a `draw_edges` item; a record with no kept constructor of its own (a component, an interface, a design rule) becomes `create_node` with its type; a report not kept (`coverage_report`, `detect_defects` and the like) is removed, or pointed at the kept report that says the same where there is one. The three steps that write a line of reasoning change as decided on 2026-12-03 | Measured on reflow2 0.105.0's texts: the fourteen skills name tools outside the 66 151 times (adopt 20 distinct names, detect-and-ask 24, capture-intent 19, root-cause 10, the hub skill 2), and the opening instructions name 42. (Corrected on 2026-12-05 from 150 and 1: the list of kept tools the count was first made against wrongly held `compose_and_analyse`, which the owner left out on 2026-12-02; the hub skill names it once. Nothing decided changes.) Most are link tools `draw_edges` still runs, so the step still works. Removing them would drop working steps. The texts are what an agent does, so the owner reads every change |
| S2 | Holding the texts to the tool list after they are edited | rely on the edit; a check when the program is built | **A check when the program is built**: a backquoted tool name in any text that is not a served tool fails the build. The 30 names `draw_edges` takes as items pass (added on the owner's word of 2026-12-05, [the skill text changes](../skill-text-changes.md), question 1) | reflow2 drifted to 106 names outside the starting set across 35 of its 36 skills (reflow2 as found, section 9), because nothing checked. A check at build costs nothing at run time |
| S3 | The extra sections `get_instructions` serves | keep both reflow2 has (the pointer file; the instructions for an agent that reaches reflow2 through a terminal command); keep the pointer only | **The pointer only** | The terminal section is for `reflow2 read` and `reflow2 write`, commands flo2-core does not have. The pointer is what genesis and adopt write into a project, on the stdio way of running |
| S4 | Where a finding's `steps` are checked against the names of skills and tools (interface 16, section 7, left until `record_finding` was read) | in the finding unit of `kinds`, which may use neither `skills` nor `tools`; in the handler of `record_finding` in `tools`, before it calls the unit | **In the handler, before it calls the finding unit**, in reflow2's words ("names {step}, which this server serves as neither a skill nor a tool") | Read from reflow2's source: the check reads the served skill and tool lists (`lessons.rs`), which `tools` holds and `kinds` may not reach |

Decided by the owner on 2026-12-18, for build 6 of 8. These are his words, not recommendations taken:

| # | Choice | What was decided |
|---|---|---|
| S5 | Whether the where-does-it-go skill comes back | **It comes back**, served under its own name and under reflow2's name `onboarding`. The five tools reflow2's onboarding text names that flo2-core does not keep (`design_regions`, `alternatives_for`, `recall_resolutions`, `claim_report`, `seam_report`) are replaced by kept ones, and the walk of a new function through requirement, function, module, interface and check is added as new sentences. The text was a proposal the owner read before it is served ([the skill text changes](../skill-text-changes.md), section 6); he read and agreed it on 2026-12-18 ("Serve as written"), and it is served from step 3 of build 6. It was left out on 2026-12-02; the owner's choice of 2026-12-16 for step 7 of the increment "a change leaves something owed" said the skill that walks those steps comes back in build 6 |
| S6 | Whether a build gate is kept | **build-gate is kept**, a sixteenth skill, with a small script that calls flo2-core directly, in place of reflow2's checker. Its text and script come in step 9 of build 6; its changes were written first as a proposal ([the skill text changes](../skill-text-changes.md), section 6), and the owner read and agreed them on 2026-12-18, with `ci-gate` as a second name ("Yes, both names") |
| S7 | Which tools a served text may name | The tools listed, which are the tools built: 70 in build 6 (the 66 served before it, and `get_skill`, `get_instructions`, `find_tools` and `mint_seat`), each checked against reflow2 0.105.0's published arguments; `claim_region` and `release_claim` in build 7; `external_dependency` and `upstream_status` in build 8, the full 74. No tool is listed before it works, so the build check of S2 reads the tools served, and a text served in build 6 names none of the four still to come |

Decided on 2026-12-25, on the owner's word ("Yes, make the two corrections and merge all four skills"):

| # | Choice | Decided |
|---|---|---|
| S8 | Whether the four skills on arguments and proofs are served, and in what words | **All four are served**: design-an-argument, design-a-proof, design-a-phenomenon and work-a-proof-hole, each reflow2 0.105.0's text with the changes of [the skill text changes](../skill-text-changes.md), section 11. The corrections are two: a principle that is silent on a case has its record, and a claim 64 or more steps above the start of its line reads unproven. A text left out later goes with its folder, its name in `skills::NAMES`, and each pointer to it in the other three, which section 11 lists |

Decided by the owner on 2027-01-02, who read the text ("yes on the new skill"):

| # | Choice | Decided |
|---|---|---|
| S9 | How a SysML version 2 model comes into a design | **By a skill the agent follows, and no reader of SysML in the program.** The export's table ([interface 20](../interfaces/20-a-design-in-sysml.md), section 3) is turned round in the text, and `import_graph` with `check_only`, `add_only` and `proposals_only` does the writing, so nothing lands as settled and no tool is added. An agent reads a model for what it means (which of several wholes is the design, what a definition is folded into), which a translator would have to be told. What a translator would give for nothing, that no element is passed over, the skill asks for as an account held against a counted list. A reader in the program is built when a real model shows that this does not do |
| S10 | How a design is shown to somebody else | **By a skill the agent follows, with no new tool and no new record type.** The agent asks who the reader is and what they want to know, reads what answers it, and shows it in the form that answers it, with what the design does not say. There is no fixed list of views: the text gives the commonest questions, what to read for each and the form that usually answers it. Which question a reader has, and what answers it, is a judgement on words, so it is not worked out in the program. A view that is kept is a registered file whose description begins "For: <role>. Answers: <question>.", and names the reader's role and never the person. The text was tried on one made-up design by three agents that had only the text, one reader each, and mended after each; the owner read it and agreed to it ("add this guide to flo2-core with the corrected text") |

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| No such skill | a name that is not one of the skills served, their slash commands or their other names | reflow2's words, with the names served |
| No such section | `get_instructions` with a section it does not have | reflow2's words, with the sections |
| The build fails | a skill folder with no text, or a text naming a tool not served, other than a `draw_edges` item (S2) | which text and which name |

## 6. Threads, memory and disk

No threads, no state, no disk at run time: the texts are in the program, about 305 KB in all (the fourteen skills
about 245 KB, the two kept on 2026-12-18 about 20 KB, the opening instructions about 37 KB, the pointer 3 KB, before
editing). As built in step 2, after editing: about 312 KB, the sixteen skills 275 KB, the opening instructions 34 KB,
the pointer 3 KB. The four of 2026-12-25 add 95 KB. build-gate's script is not in the program: it is a file the skill
tells a project to run.

## 7. What comes from reflow2 0.105.0

bring-in-a-sysml-model and show-a-design-to-a-reader do not (S9, S10).

| From | What happens to it |
|---|---|
| `build.rs`, `skills.rs`, `skill_variants.rs` | kept, with the check of S2 |
| fourteen `SKILL.md` texts, `AGENTS.md`, `POINTER.md` | copied and edited (S1) |
| `onboarding` and `ci-gate` | copied and edited as where-does-it-go and build-gate, each a proposal first, agreed on 2026-12-18 (S5, S6) |
| `tools/reflow2_check.py`, which ci-gate sets up | not carried: build-gate's own small script takes its place (S6) |
| `design-an-argument`, `design-a-proof`, `design-a-phenomenon` and `work-a-proof-hole` | copied and edited (S8) |
| the other 16 skills | not carried (decided 2026-12-02 and 2026-12-03; 22 until 2026-12-18, 20 until 2026-12-25) |
| `reflow2.instructions.md` (the terminal route) | not carried (S3) |
| the lessons and the reply's size, in `get_skill`'s handler | `tools`' (decided 2026-12-03) |

## 8. Tests

- each is served under its name, its slash commands and its other name (`onboarding` for
  where-does-it-go, `ci-gate` for build-gate), hosted and local, with the right line of each marked pair;
- the build fails on a text naming a tool that is not served, and passes on the name of a `draw_edges` item (S2);
- `get_instructions` returns the whole text and each section, and its list of sections;
- `record_finding` with a step that is neither a skill nor a tool is refused in reflow2's words, and writes
  nothing (S4).

Built in step 2 of build 6 (the serving tests come with step 3):

- each text is reflow2's with the documented changes, and the embedded texts are the files
  (`crates/skills/tests/the_documented_changes.rs`, which also tests its reading of the document on a change whose
  lines are not found once, and what a removal leaves);
- every name, slash command and other name finds its skill, an unknown name finds none, and a command that is no
  skill has the sentence that names its tool (`crates/skills/src/lib.rs`);
- the build check fails on a text naming a tool that is not listed, and passes on a `draw_edges` item and on
  `verifies`, and a malformed marking is named by its line (`crates/skills/src/check.rs`); a marked line reads its
  own side (`crates/skills/src/variants.rs`);
- the sections of the opening instructions joined are the instructions, each with its own slug, and the pointer
  stands beside them;
- every backquoted tool name in the texts is served, a `draw_edges` item, or listed by name in
  `crates/tools/tests/names_only_served.rs` with the step that serves it or as an argument.

Built in step 3 of build 6 (`crates/tools/tests/reflow2_skills_and_instructions.rs`, on calls reflow2 0.105.0
answered on 2026-12-18 on two designs, one with no lessons and one with people and lessons):

- each served skill answers as reflow2 under its name, its slash commands and its other names, in reflow2's fields
  with flo2-core's texts, its lens and its lessons, and the lessons withheld from the end of their ranking at each
  size asked; a name refused by reflow2 and a skill flo2-core does not keep are refused in reflow2's words listing
  the skills served, before the design is read (build-gate, under both its names, was refused so until step 9,
  and is served since, as its other name `ci-gate` is);
- each served skill reads its hosted line hosted and its local line otherwise;
- `get_instructions` answers each captured call as reflow2 did: the whole text, each section, the pointer, a section
  that is not there, and the whole text held to five sizes, reading nothing of the design, with the differences of
  interface 10, section 8;
- `record_finding` takes each skill as a step, and refuses `onboarding` and a step that is no skill or tool
  in reflow2's words, writing nothing (S4); a lesson filed under every skill is given at each skill served;
- the fixed part of the text a new connection is given is reflow2's less what is not carried, and lists the skills
  served (`crates/tools/src/opening.rs`, and `crates/callpath/src/opening.rs` for the lines put in front of it).

## 9. Changes this asks of interface documents

The first three were made on the owner's word of 2026-12-05.

1. **Interface 16, section 7: where a finding's `steps` are checked.** Settled by S4. Made: listed as decided in
   section 6, with nothing left open in section 7. The module list's line for this point says the same.
2. **Interface 16, section 3: a rule that the build checks the texts against the tool list** (S2). Made: added to
   rule 3.
3. **Interface 16, section 3: the names `draw_edges` takes as items pass that check.** Found while writing [the skill text changes](../skill-text-changes.md);
   made on the owner's word of 2026-12-05 ("go with your recommendations to the 5 questions"): added to rule 3, and listed as decided in section 6.
4. **Interface 16, for S5, S6 and S7.** Made on 2026-12-18, with step 1 of build 6: the sixteen names in sections 1,
   2, 4 and 8; the other names in section 2; rule 7, that a new skill text is served only after the owner has read
   it; three rows of section 5; and the owner's words in section 6, with his agreement to both texts.

## 10. Left for the owner

Nothing to decide. The owner ruled on 2026-12-05 and took each recommendation:

1. **S1:** texts rewritten to the kept way of doing each step, and only what has none removed; every changed
   sentence put to the owner first: [the skill text changes](../skill-text-changes.md), written and agreed on 2026-12-05 ("go with your recommendations to the 5 questions").
2. **S2:** the build checks every text against the served tools; the names `draw_edges` takes as items pass
   (2026-12-05).
3. **S3:** `get_instructions` serves the pointer section and not the terminal one.
4. **S4:** a finding's steps checked by the `record_finding` handler in `tools`. On 2026-12-10, when it was built,
   the owner decided what they are checked against: the fourteen kept skills and the 76 kept tools, served yet or
   not, so a lesson filed before build 6 is kept. `skills` gives the fourteen names from then (`skills::NAMES`).
5. **Section 9:** the two changes to interface 16, made.
6. **S5, S6 and S7** (2026-12-18): the owner's words for build 6, recorded in section 4, with the changes of section
   9, item 4. With S5 and S6 the kept skills are sixteen, so the names a finding's `steps` are checked against grow by
   two when `skills::NAMES` does.

One point for the owner, found in step 2 of build 6. S7 says a text served in build 6 names none of the four tools
still to come. Three texts do, as reflow2 has them: hub names `upstream_status` five times and `external_dependency`
three times, root-cause `upstream_status` twice, and adopt `external_dependency` once, all kept tools served in
build 8. The recommendation is to leave reflow2's words, as the served descriptions do for a kept tool not served
yet (interface 10, rule 7), held by name in `crates/tools/tests/names_only_served.rs` until build 8 serves the two;
the other way is a change for each sentence in [the skill text changes](../skill-text-changes.md), put back in build
8. Closed on 2026-12-22 (build 8, step 2): both tools are served, the three texts keep reflow2's words, and the test
lists neither name any more.

On 2026-12-18 the owner read the texts of where-does-it-go and build-gate as
[the skill text changes](../skill-text-changes.md), section 6, proposed them, and agreed both: where-does-it-go
"Serve as written", served from step 3 of build 6; build-gate "Yes, both names", served also as `ci-gate`, its text
and script built in step 9 (S5, S6).

**build-gate's script, as built** (step 9 of build 6, 2026-12-20). `build_gate.py` runs on the commit being checked,
with `python3` and the standard library alone, and finds the program as `$FLO2_CORE_BIN` or `flo2-core` on the
PATH. It never writes into the repository: it makes a store of its own in a folder it removes, and calls flo2-core
one call at a time from the shell (`--graph-path` and `--call`), each call's arguments sent on its input. It holds
the gate reflow2's checker holds, in reflow2's order and with its exit codes (0 passed, 1 failed, 2 could not
check):

- LINEAGE and IDENTITY, read from git as reflow2's checker reads them: the committed export continues the one
  before it, and is the design the repository already holds;
- INTEGRITY, from what `import_graph` says of the file's own seal, and ROUND TRIP, by exporting what was imported
  and comparing the two, record by record;
- DRIFT: each Artifact the design registers is measured from the working tree (sha256 of its bytes, written
  `sha256:<hex>`) and handed to `reconcile_artifacts` as what was observed, as a look. flo2-core measures no file
  itself, and refuses `reconcile_artifacts` with nothing observed (interface 10, section 8), so the script
  measures; a file missing or changed fails the gate as in reflow2;
- GAP: `detect_gaps`, failing on an open gap anchored to a record whose severity is at or above `--gap-threshold`,
  and GAPS when the list comes back shorter than the count of open gaps;
- UNANSWERED: what `loop_status` says stands unanswered behind a source is printed, and fails nothing.

Two lines of the agreed text were settled with the script: the install line, left to this step, and item 3,
whose first words asked flo2-core to measure the files. Both are shown in section 6 of the skill text changes. The
script is held by `crates/host/tests/the_build_gate.rs`, which runs it on the built program in a repository made
for the test: it passes a coherent commit and writes nothing; it fails a gap over the threshold, a changed file, a
broken seal, a second export that does not continue the first, and an export of another design; and it cannot
check, with 2, when the export or the program is missing.
