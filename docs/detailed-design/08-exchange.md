# Detailed design 8: `exchange`

**Status: agreed by the owner on 2026-12-05** ("Yes, I agree with the 3 choices and three interface changes",
to every recommendation of section 4 and the changes of section 9). It is the eighth of the thirteen detailed
designs ([the order](README.md)). It says how `exchange` keeps [interface 11 (the import and export file)](../interfaces/11-the-import-and-export-file.md),
on top of `graph` and `schema` as their detailed designs ([2](02-schema.md), [3](03-graph.md)) were agreed.

**Built:** `exchange` holds code, since build 2 of 8.

It is built on those documents; on the `exchange` entry of the [module list](../modules.md); on
[where reflow2's code goes](../where-reflow2s-code-goes.md) (the `exchange` rows); and on reflow2 0.105.0's
source, read for this document: the handlers of `import_graph` and `export_graph` (`reflow2-mcp/src/tools/exchange.rs`),
`export.rs`, `item_layout.rs`, `narrowing.rs`, `twins.rs`, `sync.rs`, `export_write.rs`, `saved_design.rs`,
`git.rs`, the `--import` entry of `main.rs`, and the link and record writes of `graph.rs` that an import goes
through.

## 1. What `exchange` is for

Bringing a whole design in from reflow2's export file, and writing one out, without losing anything. The one-time
conversions of old forms are done here. It holds no rule about any one kind of record.

It provides interface 11. It uses `graph` (a read view, and the import batch only it may open) and `schema`.

Since 2026-12-26 it names the real design in one function, `import`, which opens the batch, hands it to
`import_into_batch` with what the design held and its id, and commits it or lets it go. Everything else reads through
`graph`'s trait `Reader` and writes through its trait `ImportWriter`, and the function that keeps earlier content is
handed the batch as `&mut dyn Writer`. So the module is tested on `graph`'s stand-in design with nothing real below it
(`crates/host/tests/tested_alone.rs`).

## 2. Its parts

One crate, `exchange`.

| File | Holds | Drawn from |
|---|---|---|
| `document.rs` | the export document: its fields, reading it, writing it in reflow2's order (types by name, records by id, links by type and ends, every name sorted), pretty-printed with a closing newline, and its content hash (SHA-256 of the compact sorted JSON of the design's id, records and links) | `export.rs` types, `content_hash` |
| `export.rs` | writing the document from one view; leaving out an artifact's checksum when it equals its current acceptance, and saying so; and a design's content fingerprint, worked out through the same function (added 2026-12-22, for `hub`) | `export.rs` `export_graph_carrying`, `current_acceptances` |
| `import.rs` | reading a document into one import batch: every fault collected; `merge`, `add_only`, `proposals_only`, `check_only`, `accept_newer`; links with a missing end skipped and named; the report. The table of which stored values settle intent, which `proposals_only` and the report's count of records arriving settled without a signature need, is handed in by `tools` from `kinds`' definitions and never copied here (decided 2026-12-08) | `export.rs` `import_document`; `intent.rs` `SETTLING`, `newly_settles` |
| `clean.rs` | the hidden characters taken out of each text a record's or a link's properties hold, with `graph`'s function, and what was taken out and from where; the fault for an id that holds one (added 2026-12-23) | `write_sanitize.rs` `scan_export`, which only reports |
| `kept.rs` | what an import says of the content it replaced, and the shape of the function that keeps it, handed in by `tools` from `kinds` (added 2026-12-23) | none |
| `conversions.rs` | the one-time conversions: the older author link, the older link from an artifact to a verification, a whole number in a property declared as a fraction, an artifact's left-out checksum put back, and the paired property and link brought into step | `narrowing.rs` `EDGE_REWRITES`, `graph.rs` `normalize_authored_by_props`, `widen_ints_for_float_props`, `export.rs` `fill_accepted_checksum`, `twins.rs` `repair_stored_twins` |
| `merge.rs` | two exports of one design joined, each changed since the one both come from: what is taken, what is asked, and the document they make (added 2026-12-29; interface 11, section 6a) | `merge.rs`, `merge_designs` and `resolve_merge` |
| `layout.rs` | the document of a design laid out as one file for each record and link, made of the files as they are handed in; each fault in reflow2's words (added 2026-12-22, build 8, step 12, for a design pinned on a person's own machine). It opens no file, and nothing is imported from a folder or written to one (X3) | `item_layout.rs` `parse_item`, `assemble` |

The public types: `ExportDocument`, `ImportOptions` (reflow2's arguments, and since 2026-12-20 the call's stop
signal beside them), `ImportReport` (what was written,
converted, filled in, skipped, taken out and kept, and for a check what would have been written and refused), and
`ExchangeError`.

```mermaid
flowchart LR
  tools["tools: export_graph, import_graph"]
  shell["host: an import from the shell, by a path"]
  subgraph ex["exchange"]
    doc["document.rs: shape, order, hash"]
    out["export.rs"]
    inn["import.rs"]
    conv["conversions.rs"]
    lay["layout.rs: a folder of files"]
  end
  view["graph: one read view"]
  batch["graph: one import batch"]
  sch["schema"]
  tools --> out
  tools --> inn
  shell --> inn
  out --> doc
  inn --> doc
  lay --> doc
  inn --> conv
  out --> view
  inn --> batch
  inn --> sch
```

## 3. How each ask is carried out

### An export

Read every record of every type the schema declares, and each one's links, from one view; leave out the stamps
unless `stamps` is asked; leave out an artifact's checksum when it equals the one its current acceptance recorded
(the accepting change with the highest sequence), with reflow2's sentence in `reading_notes`; write the document;
work out its hash. The stamp names the program's version of the schema until the caller says which one the design is
under (`under_version`, 2026-12-31), since the version a store was made under is not in what a view reads; the hash covers no
stamp. The document is as of the view's commit and makes no writer wait (interface 11, section 3).

The two times `graph` keeps since 2026-12-17 ride only when they are asked for (interface 11, section 3, rule
4). `export` is as it was: with `stamps` it carries the created and changed times and no other, so its document is
the one main wrote of the same records, with `stamps` and without. A second function,
`export_with_words_and_answers`, is `export` with `stamps` that also puts each newer time a record holds into the
record's stamps under `graph`'s own name for it (`STAMP_WORDS`, `STAMP_ANSWERED`); the document writes a record's
stamps among its properties, in sorted order, before the hash is taken. The two functions are one private
function with a flag, so they cannot come to differ in anything else. The names are in `graph`'s list of reserved
names, which the document already read out of a record's properties and wrote back, so a document that carries
them is read and written by the code that carried the older two. The handler of `export_graph` in `tools` calls
the second when the call gives both `stamps` and flo2-core's own argument `words_and_answer_stamps`
([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11), and the first otherwise.

Who each record and link was last written for (2027-01-01; interface 11, section 3, rule 4) is put on a finished document by a
function of its own, `name_last_writers`, which asks the same view for each record and link the document holds. So it goes
with either export, and the export without it reads nothing more. It is a field of a record and of a link, not one of the stamps: a
link has no stamps, and the content hash is made of each record and link without it, so that an older program, which passes over a
member it does not know, finds the same hash. An import hands it to `graph` as the file's word. Rejected: *a reserved name
among the properties*, as the times have: reflow2 would keep the name of a person as a property of the design.

With no `path` the document is the reply. With a `path`, see choice X3.

### An import

reflow2's order of steps, in one import batch:

1. Read the document (inline, or the file a path names on the stdio way of running or from the shell). Refuse a
   document written by a later version unless `accept_newer`.
2. If the design is empty, take the document's id. In reflow2 this is written to a file before the batch and is
   not undone if the import then fails; here the id is written in the same batch, so it is.
3. Each record in the document's order: the fault for `add_only` if the design holds it; the fault for an id that holds
   a hidden character, and the hidden characters taken out of its texts (since 2026-12-23); the left-out checksum put
   back; with `merge`, the stored properties the document leaves out kept; the document's stamps kept, and none
   made up when it states none (since 2026-12-17 the two newer times among them, handed to `graph` in
   `ImportedTimes`; `graph` believes each only when it reads as a time, raises the design's newest to it, and
   says what a record keeps when the document brings neither: [detailed design 3](03-graph.md), "When a
   record's words last changed, and when it last answered"); checked against the schema, its defaults filled in
   and counted; the fault for `proposals_only`; the registered rules of choice X2. Every fault is collected; none
   stops the run.
4. Properties that name a record that is in neither the document nor the design are named in the report, not
   refused.
5. Each link: each end's type taken from the document's own record with that id (the last, in the document's
   order), else from the design (the first type by name holding it), as reflow2's import takes them, and handed
   to `graph` with the link (decided 2026-12-08); skipped and named if an end is in neither the document nor the
   design; its texts cleaned as a record's are, and an end that holds a hidden character a fault; the older author link and
   the older artifact link converted; the fault for `add_only`; checked against the schema; the registered rules
   of choice X2. A link from a record to itself that its type does not allow is kept, as the document holds it,
   and named.
6. The paired properties and links brought into step, inside the batch.
7. Any fault: a check reports, an import is refused, and nothing is written.
8. What each record of the design that lost something held before is kept, by the function handed in (since 2026-12-23;
   interface 11, section 4, rule 11). It is last, so that a snapshot the document brings counts and is not written over;
   the record as it was is read from the view the batch writes over. Then the batch commits; with `check_only` it is
   always let go of.

Steps 3, 5 and 8 on an import that replaces much: a made-up design of 10,018 records and 87,575 links, in release on the
test machine, 2026-12-23, in seconds, before the two changes of that day and after.

| The import | In memory, before | after | On disk, before | after |
|---|---|---|---|---|
| into an empty design | 1.19 | 1.23 | 1.31 | 1.35 |
| again, unchanged | 0.70 | 0.83 | 1.08 | 1.13 |
| one name in ten replaced (984 records kept) | 0.78 | 1.15 | 1.11 | 1.32 |
| every name replaced (9,827 records kept) | 0.98 | 2.20 | 1.58 | 3.70 |

The text is read for hidden characters inside the import now, where the handler read it afterwards, so a part of each
"after" is not new to a caller. The last row writes a snapshot, with its links, for almost every record of the design:
as many records again as the file holds (`crates/tools/tests/import_timing.rs`, run by hand).

The call's stop signal (interface 9, rule 7), handed in `ImportOptions::stop`, is put around the import batch
and the view it writes over, and is looked at before the walk begins and before each record and link of steps 3
to 5, as a record is read by its id and a point read does not look at it. Raised before the commit, an import or a check lets its batch go,
writes nothing and ends with `GraphError::Stopped`. Built on 2026-12-20, with build 6's checks; a signal never
raised changes nothing an import does.

The report is reflow2's, with the count of the steps of a line of reasoning the document holds and a sentence that
names the reads that say how they read (decided 2026-12-03; the sentence is of 2026-12-24).

## 4. Choices

Each recommendation below was taken by the owner on 2026-12-05, and is what is decided.

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| X1 | Whether an imported record is credited to the caller (interface 11, section 8, not decided) | credit every imported record to the caller; credit none | **Credit none, as reflow2 does**; where an acting agent is named, the author links the document holds get that agent beside them, as reflow2 does | reflow2's import writes past the list of touched records that its credit reads, so it credits nothing (read from the source). An imported record's authors are the ones the document states; crediting the person who moved the file would put their name on everyone's work |
| X2 | Which rules run in an import batch | none (interfaces 3 and 4 as written: "no kind's rules run"); the ones reflow2 runs on an import | **The ones reflow2 runs, registered as rules that also run on an import**: a signature in someone else's name is refused; intent settled with nobody established is refused; a link that would make a line of reasoning circular, or give a step a second conclusion, or make a failed route support something, is refused; the acting agent is recorded beside an author link. No other rule runs (no near-match check, no owner's word asked of a settled record made elsewhere) | reflow2 runs these four at its one link write and its one record write, which an import goes through too (read from the source). With none, a hosted caller could import an author link in someone else's name and forge their signature. Interfaces 3, 4 and 11 say no rule runs; that is changed (section 9) |
| X3 | `export_graph` to a `path` | carry reflow2's whole file side (the item layout of one file per record, reading git for the file's lineage and the moment, a file beside the store recording the last export, auto-export); the single file only; no `path` | **Hosted: refused, in the words `import_graph` uses (decided with interface 11). On the stdio way of running: the single file only, written by the handler in `tools`**, refusing an existing file without `overwrite`, and chaining `prev_content_hash` from the file it replaces. The item layout, git and the file beside the store are not carried, to start; an item-layout path is refused, saying so. `accept_divergence` refuses when the file there holds records or links this design does not, unless given | `exchange` may use only `graph` and `schema`, so the file is the handler's, as the files of K6 are. The owner decided on 2026-12-03 that the saved-copy comparisons are not carried; git and the record of the last export are the same family. Without that record a design's own deletions since the last export also count as the file holding more, so `accept_divergence` is asked for a little more often than in reflow2, a named difference |

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| Not an export document | the document or file cannot be read as one | reflow2's words, and where |
| Written by a later version | its stamp is newer and `accept_newer` was not given | reflow2's words, with both versions |
| Faults | any record or link refused by the schema, by a rule of X2, or by `add_only` or `proposals_only`; or, once the whole document is in, a record of a type the design's own version of the schema does not have (2026-12-31) | every fault, each naming its record or link; nothing written |
| A path is not served here | hosted, a `path` on either tool | reflow2's words for `import_graph` |
| A file would be replaced, or the file there holds more | X3 | which, and the argument that allows it |
| Storage failed, or busy | any read or write | the failure, unchanged (interface 3) |

## 6. Threads, memory and disk

- **Threads:** none of its own; the caller's thread.
- **Memory:** an export builds the whole document before it is sent or written, as reflow2 does; an import holds
  the document and the batch. flo2.io's largest export is about 51 MB (measured 2026-12-02); the import of 10,000
  records has time and memory limits set in step 4 (interface 11, section 9).
- **Disk:** none in `exchange`. The handler writes or reads the file on the stdio way of running and from the
  shell (X3).

## 7. What comes from reflow2 0.105.0

| From | What happens to it |
|---|---|
| `export.rs`: the document, its order, its hash, the export, the import with every option, the checksum left out and put back | kept |
| `narrowing.rs` `EDGE_REWRITES`, `graph.rs` `normalize_authored_by_props` and `widen_ints_for_float_props`, `twins.rs` `repair_stored_twins` | the one-time conversions, done as a file is read and never at open (interface 11, section 4) |
| `narrowing.rs`: the hints for retired types in a refusal | kept, in the fault's wording |
| the checks at `graph.rs`'s one record write and one link write | the rules of X2, registered to run on an import too |
| `identity::adopt_on_import` (an empty design takes the document's id, written before the batch) | kept, inside the batch |
| `item_layout.rs`: reading one item file, and the document made of them | kept since 2026-12-22 (build 8, step 12), for a design pinned on a person's own machine alone. Whether a file matches its own hash and sits where its content belongs is not worked out: reflow2 says it on an import and in its gate, and not of a pinned design |
| the rest of `item_layout.rs` (where an item's file belongs, writing a layout, its lineage), `git.rs`, `sync.rs`, `export_write.rs`, `auto_export.rs` | not carried, to start (X3; decided 2026-12-03 for the saved copy) |
| `saved_design.rs`: finding the files of a layout | `host`'s since 2026-12-22 (build 8, step 12), for a pinned design; writing one is not carried |
| the stamp's seal | not carried (decided 2026-12-02) |
| `record_sync` after an import from a path | not carried (no file beside the store) |
| the stale-program refusal before an export | `host`'s, if kept; not `exchange`'s |

## 8. Tests

Since 2026-12-26 every check of `exchange` but those of two files runs on `graph`'s stand-in design, through
`import_into_batch` (`tests/common/mod.rs`). `tests/the_real_design.rs` imports 480 made-up documents, sound and faulty,
with made-up options, into a real design by `import` and into a stand-in, and holds the two to the same report or
refusal, the same records, links and times, the same id and the same commit number; what only a real design does is
there too (opened again after an import, exported while another thread writes, busy). `tests/real_round_trip.rs` reads
real files by hand.

Its own tests:

- every flo2.io design exported by reflow2 0.105.0: imported here and exported again, the same content hash; and
  imported by reflow2 0.105.0 with no fault;
- reflow2's import tests, restated, with reflow2's fault words;
- an imported author link naming someone other than the hosted caller is refused; an imported circular line of
  reasoning is refused (X2);
- a failed import leaves the design's id as it was (section 3, step 2);
- an imported record carries no author link the document did not hold (X1);
- an export to an existing file without `overwrite` writes nothing (X3);
- hidden characters are taken out and named, an id that holds one is a fault, and the same document again changes
  nothing; what an import replaced is asked to be kept, all counted and ten named; and into an empty design nothing is
  asked, and what is stored is the document (2026-12-23, `interface_11.rs`; with `kinds`' own keeping,
  `crates/tools/tests/exchange_handlers.rs`);
- the two newer times (2026-12-17, two tests of `interface_11.rs`): `export`, of records that hold them, names
  neither and has the content hash main gave the same records before they were kept, without `stamps` and with
  `stamps` (on a design written with the clock standing still, so main's times are known), and each is byte for
  byte the export of the same records in a design that holds neither; `export_with_words_and_answers` carries
  both on a record that holds both and only the words time on one that never answered, inside the hash, and is
  `export` with `stamps` once the two names are taken out; an import of it into an empty design stores them as
  times and not as properties, exports again to the same hash, and gives its next answer a time one microsecond
  past the newest the file brought, with a clock decades behind the file's; a file made with `stamps` alone
  brings neither. The test that runs reflow2 0.105.0 on a flo2-core export is unchanged, and so is the file it
  hands over.

## 9. Changes this asks of interface documents

All three were made on the owner's word of 2026-12-05.

1. **Interface 11, section 8: "whether an imported record is credited to the caller".** Settled by X1. Made:
   listed as decided, with what reflow2 does.
2. **Interface 3, rule 6; interface 4, rule 3; interface 11, section 4, rule 3: "no kind's rules run in an
   import batch".** Made: "only the rules registered to run on an import do: the four reflow2 runs at its one
   record and link write (X2)". Interface 4, section 4 gains that a rule is registered for ordinary batches, or
   for imports too. The planned checks of interfaces 3 and 4 that said an import runs no rule, and the agreed
   graph design's paragraph on the import batch, carry the same change (the graph design as a dated note).
3. **Interface 11, section 3: `export_graph` with a `path`.** Made: what X3 says for each way of running.

The second changes what an interface promised, to match what reflow2 does and to close a way to forge a
signature.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **X1:** no imported record credited to the caller, as reflow2.
2. **X2:** an import runs the four rules reflow2 runs on it (signatures, intent with nobody established, the
   reasoning-link guards, the acting agent), and no other.
3. **X3:** hosted, no path; on the stdio way of running, a single file only, written by the handler; no item
   layout, git or record of the last export, to start. A pinned design's export may be such a layout since 2026-12-22,
   and is read (build 8, step 12); `import_graph` and `export_graph` still take a single file only.
4. **Section 9:** the three changes to interfaces 11, 3 and 4, made.
