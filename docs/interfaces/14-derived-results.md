# Interface 14: derived results

**Status: kept with its module since 2026-12-27.** `views` is a module other programs are built with too, so its
code, this interface and its detailed design are in the repository of shared modules.

**Built:** `views` holds code, since build 1 of 8.

**Kept with the module:** [docs/interfaces/14-derived-results.md](https://github.com/flo2-connector/modules/blob/main/docs/interfaces/14-derived-results.md)

flo2-core is built with the commit its `Cargo.toml` names, and the document that holds for flo2-core is the one at
that commit. flo2-core's tests read it there, beside the code. The rules keep the numbers they had here. The text as
it stood until then, with what each point was weighed against, is [the one before the
move](https://github.com/flo2-connector/flo2-core/blob/9e2b5c1bbc82cdf490b8bd33628ee89a5b74f6418471814cdff3b893ce542c46/docs/interfaces/14-derived-results.md).

## Who asks, in flo2-core

| Module | What it does at this boundary |
|---|---|
| `tools` | registers `views` with a design as it is put together, and hands in the definitions `kinds` wrote |
| `kinds` | writes the definitions, as data; and reads a result where reflow2 scans a whole type (interface 4, rule 7) |
| `checks` | reads the kept results of one view, and keeps its own finding sets with the view (interface 6, sections 3 and 8) |
| `planning` | reads the kept results of one view, the ids chained to an open increment among them (interface 18; added 2026-12-30) |
| `search` | reads the counts of its newest view, and a hit's linked records (interface 15, rule 4) |

## The definitions flo2-core hands in

The shared module names no type, and a program may leave a definition out. flo2-core hands in all three
(`kinds::common::definitions::view_definitions`), so no ask here fails as "not defined":

| Definition | What flo2-core says |
|---|---|
| What withdraws a record | a Decision whose `status` is `accepted`, by OBSOLETES |
| The design network | the links a change's spread walks, CONTAINS not one of them; every record type but reflow2's list of those left out; and no record whose id begins `decision:ack:` |
| The ids chained to a record | the rule "the ids that touch an open increment", version 1: DesignEpoch records whose `status` is `planned`, by four rows over SCHEDULED_FOR, SATISFIES, REALIZES and VERIFIES |

## Decided by the owner

These are flo2-core's, and stay:

- 2026-12-02: `views` does not follow behind, to start; the centrality measure is a derived result; a finding set is
  kept with its view.
- 2026-12-04, settled on 2026-12-05: `hub` asks nothing of `views`.
- 2026-12-05: who writes a result that only one kind needs (`kinds`, as data); which results there are to start;
  that a record's neighbours can be asked along chosen link types.
- 2026-12-15: a user of `views` can keep a result with the view it worked it out on.
- 2026-12-24: `search` asks `views` for a hit's linked records, 28 reads each narrowed by its key, where reflow2
  makes about 27 link scans.

## Different from reflow2 0.105.0

There, any write drops every derived result, one can be read while a batch is half written, and the discontinued
mark scans every decision. Here each result is moved forward by the list of changes, is as of a commit, and arrives
with the view (interface 5, section 7; interface 4, section 8).
