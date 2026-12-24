# flo2-core on one page

**flo2-core is a program that keeps the design of a project, so that a person and the AI agents working with them can
find out what was wanted, why it was decided, what was built, and whether it works.**

## The problem

When an AI agent helps build something, the reasons live in a conversation. The conversation ends and they are gone.
The next session, or the next person, sees the files and not why they are so. Then something is changed, and nobody
can say what else it touches, or whether what was asked for was ever delivered.

## What it holds

By "the design" we mean the whole record of a project, not a drawing. It is made of short entries: what is needed,
what was decided and why, what the thing must be able to do, its parts, the checks, the files, the plan, and every
change with its reason. A need is what you want ("the fridge stays cold for two days"); an ability is what the thing
must do about it ("the battery runs the fridge for 48 hours"). The entries are linked, and each link means something:
this ability meets that need, this file builds that part, this check tests that ability. The project need not be
software: a house has needs, parts and checks too.

## The few things it does

1. **It remembers.** What was needed, decided and changed is kept with who said it and why, and can be searched. When
   an entry is changed, its earlier words are kept.
2. **It asks.** It finds what is missing: a need nothing meets, an ability nobody checked, a decision left open. Each
   can be put to the person as a plain question.
3. **It shows what a change touches.** Before something is changed it follows the links and names what depends on it.
4. **It works out what is done.** A need counts as met when something recorded as built meets all of it and its check
   passes. Nobody can just mark the need as done.
5. **It keeps the plan.** Work is put in steps, and it says what comes next and what was planned and not delivered.

It knows only what is recorded. Its guides tell the agent to record as it works, and it asks about what is missing,
but a link nobody drew is not followed, and a check reported wrongly is believed.

## An example

You are converting a van and want a bigger fridge. Your agent asks flo2-core what the fridge touches. It names the
battery, chosen for its weight, and the wiring, sized for the old fridge and never checked. You decide on a second
battery, because one big one would not fit under the seat. Next week, in a new conversation, that decision and its
reason are there, and so is the wiring check nobody has done yet.

## How it is used

You talk to your AI agent, one that can use outside programs, as Claude Code can. The agent does the recording and
the looking up; flo2-core gives it the commands for that and short guides for the common jobs. You answer questions
in plain words. The agent proposes and you decide, and what you decided is recorded as yours. It runs on your own
machine, or on a server that keeps many designs, and a design can be taken away whole as one file.

## What it does not do

It does not write code, draw parts or run tests: your agent and your own tools do, and what came of it is recorded.
It does not make your decisions. It has no accounts or passwords of its own; on a shared server another program signs
people in and says which designs each may open.
