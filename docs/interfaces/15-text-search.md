# Interface 15: text search

**Status: kept with its module since 2026-12-27.** `search` is a module other programs are built with too, so its
code, this interface and its detailed design are in the repository of shared modules.

**Built:** `search` holds code, since build 3 of 8.

**Kept with the module:** [docs/interfaces/15-text-search.md](https://github.com/flo2-connector/modules/blob/main/docs/interfaces/15-text-search.md)

flo2-core is built with the commit its `Cargo.toml` names, and the document that holds for flo2-core is the one at
that commit. flo2-core's tests read it there, beside the code. The rules keep the numbers they had here. The text as
it stood until then, with what each point was weighed against, is [the one before the
move](https://github.com/flo2-connector/flo2-core/blob/9e2b5c1bbc82cdf490b8bd33628ee89a5b74f6418471814cdff3b893ce542c46/docs/interfaces/15-text-search.md).

## Who asks, in flo2-core

| Module | What it does at this boundary |
|---|---|
| `tools` | attaches the index as a design is put together, and waits for it before it takes one apart (interface 7, section 3); the handler of `search_design` asks for hits and shapes the rest of what a hit shows |
| `kinds` | writes the definitions, as data; and its near-match check asks which records read like a new one (interface 4, section 7), and judges the scores ([interface 13](13-what-a-kind-offers.md), rule 7) |

A search across a hub's members is run on each member by `callpath`, and `hub` puts the hits in one list in order of
score (interface 8, section 3).

## The definitions flo2-core hands in

`kinds::common::definitions::search_definitions`:

| Definition | What flo2-core says |
|---|---|
| A hit's linked records | reflow2's review relations and DECOMPOSES, at most 8 for a hit |
| The records left out | none: a design holds no record that a reader of it may not read |

Until the move `kinds` handed in the record types too. The shared module reads them from the schema `graph` was
opened with, which is the same list.

## Decided by the owner

These are flo2-core's, and stay:

- 2026-12-02: the near-match check also compares against the batch's own records.
- 2026-12-05: the near-match ask searches records of every type, as reflow2's does (detailed design 6, choice K2);
  the hits of several members are put in one list by each design's own score, ties in the order the designs were
  asked (detailed design 9, choice H5).
- 2026-12-07, after `search_design` was compared with reflow2 0.105.0 on flo2.io's 82 designs: every document
  carries the design's id and every search asks for it, which is part of every score; among equal scores, hits are
  in order of record id, then type; and the index is kept beside the store, `host` handing the store's place to
  `tools`. A store opened for reading only keeps its index in memory.

## Different from reflow2 0.105.0

| In reflow2 | Here |
|---|---|
| The text index is committed on every write outside a batch, and before a search inside one | it follows behind, and catches up when a search needs it |
| The index is trusted at open only if a marker written at close matches; otherwise it is built again by scanning | the lists not yet confirmed are replayed; no marker |
| A hit's linked records cost about 27 link scans for each hit | asked of `views`, 28 reads each narrowed by its key |
| The near-match check commits the index so that a search sees the batch | the batch's own records are scored as if they were in the index |
| Among equal scores, hits come in the order their documents were written | in order of record id, then type |

## What a check in flo2-core shows

What the shared module's own checks cannot, since they know no design:

- For a real exported design, `search_design` returns the same hits with the same scores as reflow2 0.105.0, on an
  index built fresh in both, for a set of queries; in the same order but among equal scores.
- An index built again finds the same records for the same words, and may give them other scores, since the one
  before also weighed what was since reworded or deleted ([the checks](../checks.md), section 6).
- A new requirement that reads like a committed one is refused in reflow2's words, and the refusal names the same
  record.
