# Detailed design 10: `skills`

**Status: agreed by the owner on 2026-12-05** ("yes, I agree with the four skills choices and the two interface
changes", to every recommendation of section 4 and the changes of section 9). It is the tenth of the thirteen detailed designs
([the order](README.md)). It says how `skills` keeps [interface 16 (the skill texts)](../interfaces/16-the-skill-texts.md).
It uses no other module.

**Built:** `skills` holds code, since build 4 of 8. More of this document comes in build 6 of 8: the texts and the
opening instructions; so far `skills` holds the skills' names.

It is built on interface 16; on the `skills` entry of the [module list](../modules.md); on the decisions that keep
fourteen skills (the owner's thirteen of 2026-12-02 and the hub skill, with the three proof and argument skills
left out) and on [the reasoning rules](../reasoning-rules.md), section 5; and on reflow2 0.105.0's source, read
for this document: `reflow2-mcp/build.rs` (the texts embedded when the program is built), `skills.rs`,
`skill_variants.rs`, the handlers of `get_skill` and `get_instructions` (`tools/skills_tools.rs`), and the texts
themselves: `getting-started/skills/<name>/SKILL.md`, `getting-started/AGENTS.md` (the opening instructions) and
`getting-started/POINTER.md`.

## 1. What `skills` is for

The fourteen kept skill texts and the opening instructions, as data fixed when the program is built, the same for
every design and every caller. It provides interface 16 and uses no module.

## 2. Its parts

One crate, `skills`, and the texts beside it in the repository:

| Part | Holds | Drawn from |
|---|---|---|
| `texts/skills/<name>/SKILL.md` (14) | adopt, brainstorm, capture-intent, capture-session, detect-and-ask, genesis, hub, jot, link-artifacts, optimize, plan-increments, revise-design, root-cause, where-am-i | reflow2 0.105.0's kit, edited (choice S1) |
| `texts/AGENTS.md` | the opening instructions, about 36 KB, in sections | reflow2's `getting-started/AGENTS.md`, edited (S1) |
| `texts/POINTER.md` | the short file a project with no instruction file is given, served as its own section | reflow2's, edited (S1) |
| `build.rs` | embeds every text when the program is built; refuses to build if a skill folder has no text, or a text names a tool that is not listed, apart from the names `draw_edges` takes as items (S2) | reflow2's `build.rs`, with the check added |
| `lib.rs` | a skill by its name or its slash command (reflow2's aliases: `gaps` is detect-and-ask, `req` is capture-intent, and so on); the hosted or local version of a line that differs (reflow2's marking, kept); the opening instructions whole or by section; the names in a fixed order | `skills.rs`, `skill_variants.rs` |

## 3. How each ask is carried out

- **One skill's text:** the name or slash command is looked up; the hosted or local line is chosen by what the
  caller's facts say this way of running is, as reflow2 does; the text is returned with its name, summary and
  description. A name that is not one of the fourteen answers "no such skill", listing the fourteen, in reflow2's
  words. The handler in `tools` adds the design's lessons for the skill and holds the reply to its size, as
  reflow2 does (decided 2026-12-03).
- **The opening instructions:** the whole text and a list of its sections with their sizes, or one section, as
  reflow2's `get_instructions` does. `tools` also hands them to `callpath` for a new connection (decided
  2026-12-04).
- **The names:** the fourteen, in a fixed order.

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| S1 | How a text that names a tool not among the 74 is changed (interface 16, rule 3) | remove each sentence that names one; rewrite each to the kept way of doing the same thing, and remove only what has none | **Rewrite to the kept way, remove only what has none**, and put every changed sentence, before and after, in one document for the owner to read before the crate is built. A link tool reflow2 also runs inside `draw_edges` (`satisfies`, `documents`, `constrains` and the other 27) becomes a `draw_edges` item; a record with no kept constructor of its own (a component, an interface, a design rule) becomes `create_node` with its type; a report not kept (`coverage_report`, `detect_defects` and the like) is removed, or pointed at the kept report that says the same where there is one. The three steps that write a line of reasoning change as decided on 2026-12-03 | Measured on reflow2 0.105.0's texts: the fourteen skills name tools outside the 66 151 times (adopt 20 distinct names, detect-and-ask 24, capture-intent 19, root-cause 10, the hub skill 2), and the opening instructions name 42. (Corrected on 2026-12-05 from 150 and 1: the list of kept tools the count was first made against wrongly held `compose_and_analyse`, which the owner left out on 2026-12-02; the hub skill names it once. Nothing decided changes.) Most are link tools `draw_edges` still runs, so the step still works. Removing them would drop working steps. The texts are what an agent does, so the owner reads every change |
| S2 | Holding the texts to the tool list after they are edited | rely on the edit; a check when the program is built | **A check when the program is built**: a backquoted tool name in any text that is not a served tool fails the build. The 30 names `draw_edges` takes as items pass (added on the owner's word of 2026-12-05, [the skill text changes](../skill-text-changes.md), question 1) | reflow2 drifted to 106 names outside the starting set across 35 of its 36 skills (reflow2 as found, section 9), because nothing checked. A check at build costs nothing at run time |
| S3 | The extra sections `get_instructions` serves | keep both reflow2 has (the pointer file; the instructions for an agent that reaches reflow2 through a terminal command); keep the pointer only | **The pointer only** | The terminal section is for `reflow2 read` and `reflow2 write`, commands flo2-core does not have. The pointer is what genesis and adopt write into a project, on the stdio way of running |
| S4 | Where a finding's `steps` are checked against the names of skills and tools (interface 16, section 7, left until `record_finding` was read) | in the finding unit of `kinds`, which may use neither `skills` nor `tools`; in the handler of `record_finding` in `tools`, before it calls the unit | **In the handler, before it calls the finding unit**, in reflow2's words ("names {step}, which this server serves as neither a skill nor a tool") | Read from reflow2's source: the check reads the served skill and tool lists (`lessons.rs`), which `tools` holds and `kinds` may not reach |

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| No such skill | a name that is not one of the fourteen or their slash commands | reflow2's words, with the fourteen names |
| No such section | `get_instructions` with a section it does not have | reflow2's words, with the sections |
| The build fails | a skill folder with no text, or a text naming a tool not served, other than a `draw_edges` item (S2) | which text and which name |

## 6. Threads, memory and disk

No threads, no state, no disk at run time: the texts are in the program, about 285 KB in all (the fourteen skills
about 245 KB, the opening instructions about 37 KB, the pointer 3 KB, before editing).

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| `build.rs`, `skills.rs`, `skill_variants.rs` | kept, with the check of S2 |
| fourteen `SKILL.md` texts, `AGENTS.md`, `POINTER.md` | copied and edited (S1) |
| the other 22 skills | not carried (decided 2026-12-02 and 2026-12-03) |
| `reflow2.instructions.md` (the terminal route) | not carried (S3) |
| the lessons and the reply's size, in `get_skill`'s handler | `tools`' (decided 2026-12-03) |

## 8. Tests

- each of the fourteen is served under its name and its slash commands, hosted and local, with the right line of
  each marked pair;
- the build fails on a text naming a tool that is not served, and passes on the name of a `draw_edges` item (S2);
- `get_instructions` returns the whole text and each section, and its list of sections;
- `record_finding` with a step that is neither a skill nor a tool is refused in reflow2's words, and writes
  nothing (S4).

## 9. Changes this asks of interface documents

Both were made on the owner's word of 2026-12-05.

1. **Interface 16, section 7: where a finding's `steps` are checked.** Settled by S4. Made: listed as decided in
   section 6, with nothing left open in section 7. The module list's line for this point says the same.
2. **Interface 16, section 3: a rule that the build checks the texts against the tool list** (S2). Made: added to
   rule 3.
3. **Interface 16, section 3: the names `draw_edges` takes as items pass that check.** Found while writing [the skill text changes](../skill-text-changes.md);
   made on the owner's word of 2026-12-05 ("go with your recommendations to the 5 questions"): added to rule 3, and listed as decided in section 6.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **S1:** texts rewritten to the kept way of doing each step, and only what has none removed; every changed
   sentence put to the owner first: [the skill text changes](../skill-text-changes.md), written and agreed on 2026-12-05 ("go with your recommendations to the 5 questions").
2. **S2:** the build checks every text against the served tools; the names `draw_edges` takes as items pass
   (2026-12-05).
3. **S3:** `get_instructions` serves the pointer section and not the terminal one.
4. **S4:** a finding's steps checked by the `record_finding` handler in `tools`. On 2026-12-10, when it was built,
   the owner decided what they are checked against: the fourteen kept skills and the 74 kept tools, served yet or
   not, so a lesson filed before build 6 is kept. `skills` gives the fourteen names from then (`skills::NAMES`).
5. **Section 9:** the two changes to interface 16, made.
