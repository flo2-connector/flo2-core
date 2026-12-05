# Interface 13: what a kind offers

**Status: proposed on 2026-12-03. On that day the owner agreed that this document be written. It settles nothing
new: each line is taken from the document it cites and is as agreed, or as little agreed, as it is there.** It is
one of the four interface documents added to section 4 of the [module list](../modules.md) when a count showed
that sixteen allowed uses between modules had no document. It says what the modules that may use `kinds` ask of
it directly. No code exists.

It is built on interfaces [4 (a kind's rules)](04-a-kinds-rules.md), [6 (a check)](06-a-check.md),
[7 (a tool)](07-a-tool.md) and [8 (find a design by its id)](08-find-a-design-by-its-id.md), and on the `kinds`
entry of the module list.

**How it stands to interface 4.** Interface 4 is what `kinds` registers with `graph`, and when `graph` runs it.
This document is the other half: what another module asks of a kind by calling it.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `kinds` | each kind's constructor and status moves, the writer's credit, and what a kind says about one of its records |
| Uses | `tools` | its handlers call a kind's constructor or status move; it has every unit register its rules, once, when it puts a design together |
| Uses | `callpath` | asks for the writer's credit, once per batch, before the commit |
| Uses | `checks` | asks what a kind says about one of its records, and writes through a kind's constructor |
| Uses | `hub` | makes its own records through a kind's constructor, as `checks` does (decided on 2026-12-04; section 2) |

```mermaid
flowchart TB
  tools["tools: a handler"]
  callpath["callpath"]
  checks["checks"]
  hub["hub"]
  kinds["kinds: one unit per kind"]
  batch["a write batch or a read view (interface 3)"]
  tools -- "make this record; move this status; draw this link" --> kinds
  callpath -- "credit the writer of this batch" --> kinds
  checks -- "what does this kind say about this record" --> kinds
  hub -- "make this record" --> kinds
  kinds -- "reads and writes" --> batch
  kinds -- "fields for the reply, or a refusal in the kind's words" --> tools
```

## 2. What crosses

### Asked by a handler in `tools`

| Ask | Given | Answer |
|---|---|---|
| Register your rules | the open design being put together | done (interface 4, section 4). Asked once for each unit |
| The definitions | nothing | the definitions `views` and `search` need, as data: the withdrawn set and the design network for `views`, the link types of a hit's linked records for `search`. `tools` hands them on when it attaches each (added 2026-12-05) |
| Make a record of this kind | a write batch, which carries the writer's facts; the tool's arguments | the record, and named fields for the reply; or a refusal in the kind's own words |
| Move a status | a write batch; the record; the status asked for; the tool's arguments | the same |
| Draw a typed link | a write batch; both ends; the tool's arguments | the same. For `draw_edges`, every item is checked and nothing is written if one fails |

These are the 33 tools the module list gives to `kinds`. Which rules run in a constructor, and which are
registered with `graph` so that `create_node` meets them too, is the table in interface 4, section 7.

### Asked by `callpath`

| Ask | Given | Answer |
|---|---|---|
| Credit the writer | the batch; the records the batch touched; the writer's facts | done: `kinds` draws the author links through the batch, before the commit (interface 4, section 4) |

### Asked by `checks`

| Ask | Given | Answer |
|---|---|---|
| What does this kind say about this record | a read view; the record | the kind's answer, for example whether a decision has been discontinued (interface 6, section 1) |
| Does this computed check count | a read view; the verification | whether it has its kept record. `kinds` holds the rule, and the checks that use it read it (interface 6, section 8) |
| Make a record of this kind | as for a handler | as for a handler. The three report tools that write do it through a kind's constructor (interface 6, rule 2) |

### Asked by `hub`

| Ask | Given | Answer |
|---|---|---|
| Make a record of this kind | as for a handler | as for a handler. `receive_from_design` makes its proposed requirement this way, and `send_to_design` its record of where a requirement or decision went (interface 8, section 5). Decided on 2026-12-04 |

## 3. Rules that hold

1. **A unit reads and writes through the batch or view it is handed, and through nothing else** (interface 4,
   section 2).
2. **A refusal is passed up unchanged.** Its words are the tool's behaviour (interface 4, rule 4).
3. **A unit is handed the writer's facts, never the session** (interface 4, rule 9).
4. **The writer's credit is drawn inside the batch, before the commit, and its failure fails the batch**
   (interface 4, rule 10 and section 9).
5. **A question from `checks` writes nothing** (interface 6, rules 1 and 2).
6. **A write made for a report, or by `hub`, meets the same rules as any other write.** An acknowledgement
   recorded without the owner's signature is refused by the decision kind, in its own words (interface 6,
   section 6). A requirement `hub` makes meets the near-match check and the owner's-word rule (decided on
   2026-12-04).
7. **The near-match check is the constructor's.** It asks `search` ([interface 15](15-text-search.md)) and also
   compares against the records the batch has made so far (interface 4, section 9).
8. **A unit does not scan.** Where it needs more than a key, a record's links or an indexed property give, it
   reads a derived result ([interface 14](14-derived-results.md); interface 4, rule 7). The exceptions are the
   reads listed in [detailed design 6](../detailed-design/06-kinds.md), section 6, each of one type and counted against a limit (added
   2026-12-05). Interface 4, rule 7, for registered rules, has no exceptions.

## 4. Failures

| Failure | When | What it carries |
|---|---|---|
| Refused by a kind's rule | a constructor, a status move or a typed link | the kind's refusal, unchanged |
| The credit failed | `callpath` asks for the writer's credit | the failure met; the batch fails with it |
| Storage failed, or stopped | any read or write | the failure, unchanged |

## 5. Different from reflow2 0.105.0

| In reflow2 | Here | Where it is said |
|---|---|---|
| Rules for one kind sit inside the general create, link and read functions | each rule is a unit's own, in its constructor or registered at a point | interface 4, section 8 |
| Every handler is a method of the one service type, and is handed the whole of it | a handler is handed a view or a batch and the caller's facts, and calls the kind's unit | interface 7, section 7 |
| The writer's credit is drawn when the call lets go of the design, and a failure there is only printed | it is asked for by `callpath` before the commit, and fails the batch | interface 4, section 8 |

## 6. Decided by the owner

Decided on 2026-12-03:

- **That this document be written**, with interfaces 14, 15 and 16, so that every allowed use between two modules
  has a document. No "may use" list is changed by it.

Decided on 2026-12-04:

- **`hub` makes its records through the kind's own constructor**, as `checks` does, so the same rules apply to
  every write (section 2; rule 6). No "may use" list is changed by it.

Decided on 2026-12-05, with [detailed design 6](../detailed-design/06-kinds.md):

- **The shape in which a unit is asked** (choice K1): a typed function for each tool, with an arguments type of
  its own, and one "register your rules" and one "the definitions" for all units. The handler in `tools` reads
  the tool's JSON into the arguments type.
- **What `kinds` writes for `views` and `search`**: "the definitions" (section 2), as decided with detailed
  designs 4 and 5 (choices V1 and T6).
- **The reads of every record of one type that a unit may make** (choice K4), listed in rule 8.

## 7. Not decided

- **Whether reflow2 0.105.0 runs the same rules on the two writes `hub` makes.** It is read from reflow2's
  source when `receive_from_design` and `send_to_design` are brought over. If it does not, that is a difference
  from reflow2 and is listed in section 5 then.
- **Which questions `checks` asks of each kind.** Each is listed when the check that asks it is brought over
  (interface 6, section 8).

## 8. What a check of this interface would show

For step 4.

- Each of the 33 tools the module list gives to `kinds` reaches its record through a unit of `kinds`; no handler
  writes such a record straight through the batch (read from the crates' sources).
- `callpath` asks for the writer's credit exactly once for each batch it commits (counted).
- A question `checks` asks of a kind leaves the commit number as it was, and stays within a number of reads set
  for it (read counter).
- An acknowledgement recorded by a report tool without the owner's signature is refused in the same words
  `add_decision` gives.
- No source of `hub` writes a requirement, a decision or another kind's record straight through the batch (read
  from the crate).
- The sources of `kinds` name no session, connection or gateway (read from the crate).
