# Detailed design 10: `skills`

**Status: agreed by the owner on 2026-12-05** ("yes, I agree with the four skills choices and the two interface
changes", to every recommendation of section 4 and the changes of section 9). It is the tenth of the thirteen detailed designs
([the order](README.md)). It says how `skills` keeps [interface 16 (the skill texts)](../interfaces/16-the-skill-texts.md).
It uses no other module.

**Built:** `skills` holds code, since build 4 of 8. More of this document comes in build 6 of 8: the texts and the
opening instructions; so far `skills` holds the skills' names.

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

The sixteen kept skill texts and the opening instructions, as data fixed when the program is built, the same for
every design and every caller. It provides interface 16 and uses no module.

## 2. Its parts

One crate, `skills`, and the texts beside it in the repository:

| Part | Holds | Drawn from |
|---|---|---|
| `texts/skills/<name>/SKILL.md` (16) | adopt, brainstorm, capture-intent, capture-session, detect-and-ask, genesis, hub, jot, link-artifacts, optimize, plan-increments, revise-design, root-cause, where-am-i; and, from 2026-12-18, where-does-it-go and build-gate | reflow2 0.105.0's kit, edited (choice S1); where-does-it-go from reflow2's onboarding and build-gate from its ci-gate, each a proposal the owner read and agreed on 2026-12-18 (S5, S6) |
| build-gate's script, beside its text | the small script build-gate sets up: it starts flo2-core on a new store, imports the committed export and calls flo2-core's tools (S6) | written for flo2-core in step 9 of build 6, in place of reflow2's `reflow2_check.py` |
| `texts/AGENTS.md` | the opening instructions, about 36 KB, in sections | reflow2's `getting-started/AGENTS.md`, edited (S1) |
| `texts/POINTER.md` | the short file a project with no instruction file is given, served as its own section | reflow2's, edited (S1) |
| `build.rs` | embeds every text when the program is built; refuses to build if a skill folder has no text, or a text names a tool that is not listed, apart from the names `draw_edges` takes as items (S2) | reflow2's `build.rs`, with the check added |
| `lib.rs` | a skill by its name or its slash command (reflow2's aliases: `gaps` is detect-and-ask, `req` is capture-intent, and so on; `onboarding` is where-does-it-go, S5, and `ci-gate` is build-gate, S6); the hosted or local version of a line that differs (reflow2's marking, kept); the opening instructions whole or by section; the names in a fixed order | `skills.rs`, `skill_variants.rs` |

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
- **The names:** the sixteen, in a fixed order, each from the step that builds its text.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| S1 | How a text that names a tool not among the 74 is changed (interface 16, rule 3) | remove each sentence that names one; rewrite each to the kept way of doing the same thing, and remove only what has none | **Rewrite to the kept way, remove only what has none**, and put every changed sentence, before and after, in one document for the owner to read before the crate is built. A link tool reflow2 also runs inside `draw_edges` (`satisfies`, `documents`, `constrains` and the other 27) becomes a `draw_edges` item; a record with no kept constructor of its own (a component, an interface, a design rule) becomes `create_node` with its type; a report not kept (`coverage_report`, `detect_defects` and the like) is removed, or pointed at the kept report that says the same where there is one. The three steps that write a line of reasoning change as decided on 2026-12-03 | Measured on reflow2 0.105.0's texts: the fourteen skills name tools outside the 66 151 times (adopt 20 distinct names, detect-and-ask 24, capture-intent 19, root-cause 10, the hub skill 2), and the opening instructions name 42. (Corrected on 2026-12-05 from 150 and 1: the list of kept tools the count was first made against wrongly held `compose_and_analyse`, which the owner left out on 2026-12-02; the hub skill names it once. Nothing decided changes.) Most are link tools `draw_edges` still runs, so the step still works. Removing them would drop working steps. The texts are what an agent does, so the owner reads every change |
| S2 | Holding the texts to the tool list after they are edited | rely on the edit; a check when the program is built | **A check when the program is built**: a backquoted tool name in any text that is not a served tool fails the build. The 30 names `draw_edges` takes as items pass (added on the owner's word of 2026-12-05, [the skill text changes](../skill-text-changes.md), question 1) | reflow2 drifted to 106 names outside the starting set across 35 of its 36 skills (reflow2 as found, section 9), because nothing checked. A check at build costs nothing at run time |
| S3 | The extra sections `get_instructions` serves | keep both reflow2 has (the pointer file; the instructions for an agent that reaches reflow2 through a terminal command); keep the pointer only | **The pointer only** | The terminal section is for `reflow2 read` and `reflow2 write`, commands flo2-core does not have. The pointer is what genesis and adopt write into a project, on the stdio way of running |
| S4 | Where a finding's `steps` are checked against the names of skills and tools (interface 16, section 7, left until `record_finding` was read) | in the finding unit of `kinds`, which may use neither `skills` nor `tools`; in the handler of `record_finding` in `tools`, before it calls the unit | **In the handler, before it calls the finding unit**, in reflow2's words ("names {step}, which this server serves as neither a skill nor a tool") | Read from reflow2's source: the check reads the served skill and tool lists (`lessons.rs`), which `tools` holds and `kinds` may not reach |

Decided by the owner on 2026-12-18, for build 6 of 8. These are his words, not recommendations taken:

| # | Choice | What was decided |
|---|---|---|
| S5 | Whether the where-does-it-go skill comes back | **It comes back**, served under its own name and under reflow2's name `onboarding`. The five tools reflow2's onboarding text names that flo2-core does not keep (`design_regions`, `alternatives_for`, `recall_resolutions`, `claim_report`, `seam_report`) are replaced by kept ones, and the walk of a new function through requirement, function, module, interface and check is added as new sentences. The text was a proposal the owner read before it is served ([the skill text changes](../skill-text-changes.md), section 6); he read and agreed it on 2026-12-18 ("Serve as written"), and it is served from step 3 of build 6. It was left out on 2026-12-02; the owner's choice of 2026-12-16 for step 7 of the increment "a change leaves something owed" said the skill that walks those steps comes back in build 6 |
| S6 | Whether a build gate is kept | **build-gate is kept**, a sixteenth skill, with a small script that calls flo2-core directly, in place of reflow2's checker. Its text and script come in step 9 of build 6; its changes were written first as a proposal ([the skill text changes](../skill-text-changes.md), section 6), and the owner read and agreed them on 2026-12-18, with `ci-gate` as a second name ("Yes, both names") |
| S7 | Which tools a served text may name | The tools listed, which are the tools built: 70 in build 6 (the 66 served before it, and `get_skill`, `get_instructions`, `find_tools` and `mint_seat`), each checked against reflow2 0.105.0's published arguments; `claim_region` and `release_claim` in build 7; `external_dependency` and `upstream_status` in build 8, the full 74. No tool is listed before it works, so the build check of S2 reads the tools served, and a text served in build 6 names none of the four still to come |

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| No such skill | a name that is not one of the skills served, their slash commands or their other names | reflow2's words, with the names served |
| No such section | `get_instructions` with a section it does not have | reflow2's words, with the sections |
| The build fails | a skill folder with no text, or a text naming a tool not served, other than a `draw_edges` item (S2) | which text and which name |

## 6. Threads, memory and disk

No threads, no state, no disk at run time: the texts are in the program, about 305 KB in all (the fourteen skills
about 245 KB, the two kept on 2026-12-18 about 20 KB, the opening instructions about 37 KB, the pointer 3 KB, before
editing). build-gate's script is not in the program: it is a file the skill tells a project to run.

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| `build.rs`, `skills.rs`, `skill_variants.rs` | kept, with the check of S2 |
| fourteen `SKILL.md` texts, `AGENTS.md`, `POINTER.md` | copied and edited (S1) |
| `onboarding` and `ci-gate` | copied and edited as where-does-it-go and build-gate, each a proposal first, agreed on 2026-12-18 (S5, S6) |
| `tools/reflow2_check.py`, which ci-gate sets up | not carried: build-gate's own small script takes its place (S6) |
| the other 20 skills | not carried (decided 2026-12-02 and 2026-12-03; 22 until 2026-12-18) |
| `reflow2.instructions.md` (the terminal route) | not carried (S3) |
| the lessons and the reply's size, in `get_skill`'s handler | `tools`' (decided 2026-12-03) |

## 8. Tests

- each of the sixteen is served under its name, its slash commands and its other name (`onboarding` for
  where-does-it-go, `ci-gate` for build-gate), hosted and local, with the right line of each marked pair;
- the build fails on a text naming a tool that is not served, and passes on the name of a `draw_edges` item (S2);
- `get_instructions` returns the whole text and each section, and its list of sections;
- `record_finding` with a step that is neither a skill nor a tool is refused in reflow2's words, and writes
  nothing (S4).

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
   the owner decided what they are checked against: the fourteen kept skills and the 74 kept tools, served yet or
   not, so a lesson filed before build 6 is kept. `skills` gives the fourteen names from then (`skills::NAMES`).
5. **Section 9:** the two changes to interface 16, made.
6. **S5, S6 and S7** (2026-12-18): the owner's words for build 6, recorded in section 4, with the changes of section
   9, item 4. With S5 and S6 the kept skills are sixteen, so the names a finding's `steps` are checked against grow by
   two when `skills::NAMES` does.

On 2026-12-18 the owner read the texts of where-does-it-go and build-gate as
[the skill text changes](../skill-text-changes.md), section 6, proposed them, and agreed both: where-does-it-go
"Serve as written", served from step 3 of build 6; build-gate "Yes, both names", served also as `ci-gate`, its text
and script built in step 9 (S5, S6).
